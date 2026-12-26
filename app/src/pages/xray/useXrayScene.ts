// The three.js scene of the X-ray view: loaded on the first visit, then fed
// with the car, the network and the packets.
import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import type { CarZone } from "../../api";
import type { CarLayout } from "../../xray/layout";
import type { FrameStats, SectionAxis, XrayScene, XrayView } from "../../xray/scene";
import { Arrival } from "./arrival";
import { readPalette } from "./support";

// Left for this long, the scene gives its memory back. Coming back builds
// it again beside the page. Figures: docs/performance.md.
const KEEP_MS = 10_000;
// The page slides in first.
const FLY_AFTER_MS = 350;

export function useXrayScene({
  active,
  reduced,
  layout,
  carKey,
  devView,
  pendingPacket,
}: {
  active: boolean;
  reduced: boolean;
  layout: CarLayout | null;
  carKey: string;
  devView: "side" | "rear" | "front" | null;
  pendingPacket: RefObject<string | null>;
}) {
  const host = useRef<HTMLDivElement>(null);
  const sceneRef = useRef<XrayScene | null>(null);
  const [mode, setMode] = useState<"idle" | "loading" | "3d" | "2d">("idle");
  const [hovered, setHovered] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const lastCar = useRef("");
  const pickRef = useRef<(id: string | null) => void>(() => undefined);

  // The section plane (dragged in the view or with the slider) and the
  // exploded drivetrain.
  const [section, setSection] = useState<{ axis: SectionAxis; t: number } | null>(null);
  // The frame counter of the screenshot option ("stats").
  const [stats, setStats] = useState<FrameStats | null>(null);

  const started = useRef(false);
  const unmounted = useRef(false);
  useEffect(() => {
    if (!active || started.current) return;
    started.current = true;
    setMode("loading");
    void import("../../xray/scene").then(
      (mod) => {
        if (unmounted.current || !host.current || sceneRef.current) return;
        if (!mod.webglAvailable()) {
          setMode("2d");
          return;
        }
        try {
          sceneRef.current = new mod.XrayScene(host.current, readPalette(host.current), reduced, {
            onHover: (id) => setHovered(id),
            onPick: (id) => pickRef.current(id),
            onSection: (t) => setSection((s) => (s ? { ...s, t } : s)),
            onStats: (s) => setStats(s),
          });
          setMode("3d");
          // The development server lends the scene to the measurements in
          // docs/performance.md (renderer counts); a release has no such hook.
          if (import.meta.env.DEV) (window as { __caruspexXray?: XrayScene }).__caruspexXray = sceneRef.current;
        } catch {
          setMode("2d");
        }
      },
      () => !unmounted.current && setMode("2d"),
    );
    // The scene is made once; reduced motion is read at that moment.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [active]);

  useEffect(() => {
    unmounted.current = false;
    return () => {
      unmounted.current = true;
      started.current = false;
      lastCar.current = "";
      sceneRef.current?.dispose();
      sceneRef.current = null;
    };
  }, []);
  useEffect(() => sceneRef.current?.setActive(active), [active, mode]);

  // The view of the car that was given back, for its return.
  const kept = useRef<{ carKey: string; view: XrayView } | null>(null);
  useEffect(() => {
    if (active || mode !== "3d") return;
    const timer = setTimeout(() => {
      const scene = sceneRef.current;
      if (!scene) return;
      kept.current = { carKey: lastCar.current, view: scene.view() };
      scene.dispose();
      sceneRef.current = null;
      started.current = false;
      lastCar.current = "";
      setHovered(null);
      setMode("idle");
    }, KEEP_MS);
    return () => clearTimeout(timer);
  }, [active, mode]);

  const [arrival] = useState(() => new Arrival());
  useEffect(() => (active ? () => arrival.forget() : undefined), [active, arrival]);
  // Where the car already stands the view flies there, else as soon as it does.
  const shownCar = useRef({ layout, carKey });
  shownCar.current = { layout, carKey };
  const showZone = useCallback(
    (zone: CarZone) => {
      arrival.want(zone);
      setTimeout(() => {
        const { layout, carKey } = shownCar.current;
        if (sceneRef.current && layout && lastCar.current === carKey) arrival.look(sceneRef.current, layout);
      }, FLY_AFTER_MS);
    },
    [arrival],
  );

  useEffect(() => {
    const scene = sceneRef.current;
    if (!scene || !layout || mode !== "3d") return;
    if (carKey !== lastCar.current) {
      const sameCar = lastCar.current.split("|")[0] === carKey.split("|")[0];
      if (sameCar) scene.setPalette(readPalette(host.current));
      scene.setCar(layout, sameCar);
      lastCar.current = carKey;
      arrival.look(scene, layout, kept.current?.carKey === carKey ? kept.current.view : undefined);
      kept.current = null;
    } else {
      scene.setNetwork(layout);
    }
    if (pendingPacket.current) {
      scene.sendPacket(pendingPacket.current);
      pendingPacket.current = null;
    }
  }, [layout, carKey, mode]);

  // The straight view of the screenshot option, once the car is drawn.
  useEffect(() => {
    if (!devView || mode !== "3d" || !carKey) return;
    // Again a little later: the car may be redrawn once more while the demo
    // connection settles.
    const timers = [300, 2000, 5000].map((ms) => setTimeout(() => sceneRef.current?.viewFrom(devView), ms));
    return () => timers.forEach(clearTimeout);
  }, [devView, carKey, mode]);

  return { host, sceneRef, showZone, mode, hovered, selected, setSelected, pickRef, section, setSection, stats };
}
