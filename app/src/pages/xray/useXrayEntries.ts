// Entries into the X-ray view: a zone from another page, and the switches
// of the screenshot option and of --page (xray-generation, xray-scan, ...),
// which the command line and the picture tools use.
import { useEffect, useRef, type Dispatch, type RefObject, type SetStateAction } from "react";
import { useAppEvent } from "../../lib/hooks";
import { onApp } from "../../lib/store";
import { setViewThere, takeWaiting } from "./recorded";
import { navigate } from "../../shell/nav";
import type { FaultPlace } from "./arrival";

export function useXrayEntries({
  setTour,
  showZone,
  devFlags,
  setDevFlags,
  connected,
  scanQueue,
  startScan,
  showGeneration,
  setSessionModel,
  setDevView,
  startCheck,
  liveOn,
  toggleLive,
}: {
  setTour: Dispatch<SetStateAction<number | null>>;
  showZone: (place: FaultPlace) => void;
  devFlags: string[];
  setDevFlags: Dispatch<SetStateAction<string[]>>;
  connected: boolean;
  scanQueue: RefObject<string[]>;
  startScan: () => Promise<void>;
  showGeneration: (arg: string) => void;
  setSessionModel: (model: { path: string; turned: boolean }) => void;
  setDevView: (view: "side" | "rear" | "front") => void;
  startCheck: () => void;
  liveOn: boolean;
  toggleLive: () => void;
}) {
  // --- Entries from other pages ------------------------------------------------------------------
  useEffect(
    () =>
      onApp<FaultPlace>("xray:zone", (place) => {
        setTour(null);
        showZone(place);
      }),
    [setTour, showZone],
  );

  // The switches "scan" and "scan-all" of xray-generation: the units of the
  // connected (demo) car on the generation shown, once connected.
  const devScanned = useRef(false);
  useEffect(() => {
    const all = devFlags.includes("scan-all");
    if (devScanned.current || !connected || !(all || devFlags.includes("scan"))) return;
    devScanned.current = true;
    if (all) scanQueue.current = ["FORD@MS", "GM@SW"];
    setTimeout(() => void startScan(), 1500);
    // startScan only needs to exist; the scan runs once.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [devFlags, connected]);

  // "xray-scan", "xray-check" and "xray-live" of --page, for pictures.
  const devPage = (name: string) => {
    if (!name.startsWith("xray")) return;
    navigate("xray");
    if (name.startsWith("xray-generation:")) showGeneration(name.slice("xray-generation:".length));
    // A model file for pictures of the own-model view, without the dialog.
    if (name.startsWith("xray-model:")) {
      const [path, view] = name.slice("xray-model:".length).split("|");
      setSessionModel({ path: path ?? "", turned: false });
      if (view === "side" || view === "rear" || view === "front") setDevView(view);
    }
    if (name === "xray-scan") setTimeout(() => void startScan(), 600);
    // Every bus one after the other: the CAN of the socket, then the MS-CAN
    // and the SW-CAN (with CARUSPEX_DEMO_ADAPTER=obdlink-mx for the demo).
    if (name === "xray-scan-all") {
      scanQueue.current = ["FORD@MS", "GM@SW"];
      setTimeout(() => void startScan(), 600);
    }
    if (name === "xray-stats") setDevFlags((f) => [...f, "stats"]);
    if (name === "xray-check") setTimeout(startCheck, 1200);
    if (name === "xray-live") setTimeout(() => !liveOn && toggleLive(), 600);
  };
  useAppEvent<string>("dev:page", devPage);

  // What came in before this view was loaded (recorded.ts), once it is there.
  const latest = useRef({ showZone, devPage });
  latest.current = { showZone, devPage };
  useEffect(() => {
    setViewThere(true);
    const waiting = takeWaiting();
    if (waiting.zone) {
      setTour(null);
      latest.current.showZone(waiting.zone);
    }
    for (const name of waiting.devPages) latest.current.devPage(name);
    return () => setViewThere(false);
  }, [setTour]);
}
