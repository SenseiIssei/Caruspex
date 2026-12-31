// What the scene highlights and the labels it shows: fault zones, live
// values, bus names and the part under the pointer.
import { useEffect, type RefObject } from "react";
import type { LiveRow } from "../../api";
import { CarZone } from "../../api";
import { quantity, useUnits } from "../../lib/units";
import { zoneAnchor, type CarLayout, type Layer, type Vec3 } from "../../xray/layout";
import type { XrayLabel, XrayScene } from "../../xray/scene";
import { LIVE_KEYS, busName, partName, zoneLabel } from "./names";
import type { Finding, PlacedFinding } from "./support";

export function useXrayLabels({
  sceneRef,
  layout,
  placed,
  liveRows,
  step,
  selected,
  hovered,
  mode,
  layers,
}: {
  sceneRef: RefObject<XrayScene | null>;
  layout: CarLayout | null;
  placed: PlacedFinding[];
  liveRows: LiveRow[];
  step: Finding | null;
  selected: string | null;
  hovered: string | null;
  mode: "idle" | "loading" | "3d" | "2d";
  layers: Record<Layer, boolean>;
}): string | null {
  const units = useUnits();
  const selectedEcu = selected?.startsWith("ecu:") ? selected.slice(4) : null;
  useEffect(() => {
    sceneRef.current?.setHighlight({
      zones: placed.filter((p) => !p.target).map((p) => p.zone),
      targets: placed.flatMap((p) => p.target ?? []),
      focusTarget: step?.target ?? null,
      focusZone: step?.target ? null : (step?.zone ?? null),
      focusEcu: step?.ecu ?? null,
      selectedEcu,
    });
  }, [placed, step?.id, step?.ecu, selectedEcu, mode]);

  useEffect(() => {
    const scene = sceneRef.current;
    if (!scene || !layout) return;
    const labels: XrayLabel[] = [];
    for (const p of placed) {
      labels.push({ id: `fault-${p.key}`, anchor: p.anchor, title: p.info.part?.name ?? zoneLabel(p.zone), value: p.codes.join(" · "), tone: "bad" });
    }
    for (const row of liveRows) {
      const key = LIVE_KEYS.find((k) => k.pid === row.pid)!;
      const anchor = key.anchor === "wheel" ? zoneAnchor(layout, CarZone.Wheels) : layout.anchors[key.anchor];
      if (!anchor) continue;
      const value = row.text ? row.text : quantity(row.value, row.unit, key.decimals, row.name);
      labels.push({ id: `live-${row.pid}`, anchor: [anchor[0], anchor[1] + 0.05, anchor[2]], title: row.name, value, tone: row.warn ? "warn" : "info" });
    }
    // The name of every bus on its line.
    if (layers.network) {
      for (const b of layout.busLabels) labels.push({ id: `bus-${b.bus}`, anchor: b.anchor, title: busName(b.bus), tone: "bus", bus: b.bus });
    }
    const pointed = hovered ?? selected;
    if (pointed) {
      if (pointed.startsWith("ecu:")) {
        const e = layout.ecus.find((n) => n.key === pointed.slice(4));
        if (e) labels.push({ id: "pointed", anchor: [e.position[0], e.position[1] + 0.06, e.position[2]], title: e.name, value: busName(e.bus), tone: e.faulty ? "bad" : "accent" });
      } else {
        const part = layout.parts.find((p) => p.id === pointed);
        const tube = layout.tubes.find((p) => p.id === pointed);
        const at = part
          ? ([part.center[0], part.center[1] + part.size[1] / 2 + 0.03, part.center[2]] as Vec3)
          : tube
            ? tube.points[Math.floor((tube.points.length - 1) / 2)]!
            : pointed.startsWith("obd")
              ? layout.adapter.socket
              : null;
        if (at && !placed.some((p) => (p.target ? p.target.parts.includes(pointed) : (part?.zones ?? tube?.zones ?? []).includes(p.zone)))) {
          labels.push({ id: "pointed", anchor: at, title: partName(pointed), tone: "accent" });
        }
      }
    }
    scene.setLabels(labels);
  }, [layout, placed, liveRows, hovered, selected, mode, layers.network, units]);

  return selectedEcu;
}
