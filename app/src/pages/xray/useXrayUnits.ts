// The control units of the X-ray view (from the UDS and K-line scans, the
// J1939 network and plain OBD) and the zones of the stored faults.
import { useEffect, useMemo, useRef, useState } from "react";
import { call } from "../../api";
import type { FaultUnit } from "../../api";
import { CarZone } from "../../api";
import { codeForHelp } from "../../lib/faultHelp";
import { useBackendEvent, useCarSwitch } from "../../lib/hooks";
import { useStore } from "../../lib/store";
import { recorded } from "./recorded";
import { faultKey, hasFaults, scanState, unitName, unitOf, unitState } from "../../lib/unitFaults";
import { useSession, type SessionState } from "../../state/session";
import { EcuKind, type EcuInput } from "../../xray/layout";
import { J1939_KINDS, KKL_KINDS, unitKey } from "./names";
import { addObdUnits } from "./obdUnits";
import type { ZoneFinding } from "./support";

type EcuInputAsked = { key: string; kind: number; name: string; source: "uds" | "kline"; bus?: string };

export function useXrayUnits({
  connected,
  protocol,
  faults,
  udsEcus,
  j1939Units,
}: {
  connected: boolean;
  protocol: string;
  faults: SessionState["faults"];
  udsEcus: SessionState["udsEcus"];
  j1939Units: SessionState["j1939Units"];
}) {
  // --- Control units ------------------------------------------------------------------
  // Recorded from the start by recorded.ts, also while this view was not loaded.
  const { scanning, asking: asked, kklRows, kklOpen } = useStore(recorded, (r) => r);
  const kline = /9141|14230|KWP/i.test(protocol) || kklOpen;
  const asking = useMemo<EcuInputAsked | null>(() => {
    if (!asked) return null;
    if (asked.source === "uds") return asked;
    return { key: asked.key, kind: KKL_KINDS[asked.address] ?? EcuKind.Other, name: asked.name, source: "kline" };
  }, [asked]);

  // Scans still to run one after the other (the dev option "xray-scan-all").
  const scanQueue = useRef<string[]>([]);
  useBackendEvent("uds_scan_finished", () => {
    const next = scanQueue.current.shift();
    if (next !== undefined) setTimeout(() => void call("scan_uds", { family: next }), 400);
  });
  // Another car does not continue the scans queued for the car before.
  useCarSwitch(() => {
    scanQueue.current = [];
  });

  const otherBuses = useSession((s) => s.udsOtherBuses);
  const ecuInputs = useMemo<EcuInput[]>(() => {
    const list: EcuInput[] = [];
    // The units of this scan and those an earlier scan found on another bus
    // (the MS-CAN or SW-CAN of an OBDLink).
    for (const r of [...otherBuses, ...udsEcus]) {
      if (!r.present) continue;
      const key = unitKey(r);
      if (list.some((e) => e.key === key)) continue;
      list.push({ key, kind: r.kind, name: unitName(r), faulty: hasFaults(r), source: "uds", bus: r.bus });
    }
    for (const r of kklRows) {
      if (!r.present) continue;
      list.push({ key: `kkl-${r.address}`, kind: KKL_KINDS[r.address] ?? EcuKind.Other, name: r.name, faulty: r.faults.length > 0, source: "kline" });
    }
    // The units of a truck's J1939 network, with their active faults (DM1).
    for (const u of j1939Units) {
      const name = u.address === 0xee ? `${u.label} (TCO)` : u.label;
      list.push({ key: `j1939-${u.address}`, kind: J1939_KINDS[u.address] ?? EcuKind.Other, name, faulty: u.active > 0, source: "uds" });
    }
    if (connected) {
      addObdUnits(list, faults, udsEcus, kline, j1939Units.length > 0);
    }
    if (asking && !list.some((e) => e.key === asking.key)) {
      list.push({ key: asking.key, kind: asking.kind, name: asking.name, faulty: false, source: asking.source, asking: true, bus: asking.bus });
    }
    return list;
  }, [udsEcus, otherBuses, kklRows, j1939Units, faults, connected, kline, asking]);

  const unread = useMemo(
    () => [
      ...[...otherBuses, ...udsEcus].filter((r) => r.present && unitState(r) === "unread").map(unitName),
      ...kklRows.filter((r) => r.present && scanState(r) === "unread").map((r) => r.name),
    ],
    [udsEcus, otherBuses, kklRows],
  );

  // --- Faults and their zones -----------------------------------------------------------
  const [zoneFindings, setZoneFindings] = useState<ZoneFinding[]>([]);
  const brand = useSession((s) => s.identity?.codeBrand ?? "");
  const codes = useMemo(() => {
    // The unit goes along: the same number means something else in another.
    const found = new Map<string, { code: string; ask: string; unit?: FaultUnit }>();
    const add = (code: string, ask: string, unit?: FaultUnit) => {
      const key = faultKey(code, unit);
      const seen = found.get(key);
      if (!seen || (!seen.unit && unit)) found.set(key, { code, ask, unit });
    };
    for (const f of faults) add(f.code, f.code, f.unit);
    for (const r of udsEcus) for (const d of r.dtcs) add(d.code, codeForHelp(d), unitOf(r));
    for (const r of kklRows) for (const f of r.faults) add(f.code, f.code, { kind: KKL_KINDS[r.address] ?? EcuKind.Other, vagAddress: r.address });
    return [...found.values()];
  }, [faults, udsEcus, kklRows]);
  useEffect(() => {
    let stale = false;
    void Promise.all(codes.map(({ ask, unit }) => call("locate_dtc", { code: ask, brand, unit }).catch(() => null))).then((found) => {
      if (stale) return;
      const byPart = new Map<string, ZoneFinding>();
      found.forEach((info, i) => {
        if (!info || info.zone === CarZone.Unknown) return;
        const p = info.part;
        const key = p ? [p.id, p.cylinder, p.bank, p.sensor, p.corner].join("-") : `zone-${info.zone}`;
        const entry = byPart.get(key) ?? { key, zone: info.zone, info, codes: [] };
        entry.codes.push(codes[i]!.code);
        byPart.set(key, entry);
      });
      setZoneFindings([...byPart.values()]);
    });
    return () => {
      stale = true;
    };
  }, [codes, brand]);
  const zones = useMemo(() => [...new Set(zoneFindings.map((z) => z.zone))], [zoneFindings]);

  return { scanning, kline, scanQueue, ecuInputs, unread, zoneFindings, zones };
}
