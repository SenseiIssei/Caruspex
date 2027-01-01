// The control units of the X-ray view (from the UDS and K-line scans, the
// J1939 network and plain OBD) and the zones of the stored faults.
import { useEffect, useMemo, useRef, useState, type RefObject } from "react";
import { call } from "../../api";
import type { EcuScanRow, FaultUnit } from "../../api";
import { CarZone } from "../../api";
import { codeForHelp } from "../../lib/faultHelp";
import { useBackendEvent, useCarSwitch } from "../../lib/hooks";
import { hasFaults, scanState, unitName, unitOf, unitState } from "../../lib/unitFaults";
import { useSession, type SessionState } from "../../state/session";
import { EcuKind, type EcuInput } from "../../xray/layout";
import { J1939_KINDS, KKL_KINDS, unitKey } from "./names";
import { addObdUnits } from "./obdUnits";
import type { ZoneFinding } from "./support";

export function useXrayUnits({
  connected,
  protocol,
  faults,
  udsEcus,
  j1939Units,
  pendingPacket,
}: {
  connected: boolean;
  protocol: string;
  faults: SessionState["faults"];
  udsEcus: SessionState["udsEcus"];
  j1939Units: SessionState["j1939Units"];
  // The unit the next packet goes to, sent once the scene has it.
  pendingPacket: RefObject<string | null>;
}) {
  // --- Control units ------------------------------------------------------------------
  const [asking, setAsking] = useState<{ key: string; kind: number; name: string; source: "uds" | "kline"; bus?: string } | null>(null);
  const [scanning, setScanning] = useState<{ index: number; total: number; name: string } | null>(null);
  const [kklRows, setKklRows] = useState<EcuScanRow[]>([]);
  const [kklOpen, setKklOpen] = useState(false);
  const kline = /9141|14230|KWP/i.test(protocol) || kklOpen;

  // The bus the running scan asks on ("hs", "ms", "sw").
  const scanBus = useRef("hs");
  // Scans still to run one after the other (the dev option "xray-scan-all").
  const scanQueue = useRef<string[]>([]);
  useBackendEvent("uds_scan_started", ({ total, bus }) => {
    scanBus.current = bus ?? "hs";
    setScanning({ index: 0, total, name: "" });
  });
  // A sweep asks hundreds of addresses in a few seconds: the unit being
  // asked is shown at most every 150 ms, so the scene is not rebuilt for each.
  const nextAsk = useRef<{ scanning: { index: number; total: number; name: string }; asking: { key: string; kind: number; name: string; source: "uds"; bus: string } } | null>(null);
  const askTimer = useRef<number | null>(null);
  const flushAsk = () => {
    askTimer.current = null;
    const next = nextAsk.current;
    if (!next) return;
    setScanning(next.scanning);
    setAsking(next.asking);
    pendingPacket.current = next.asking.key;
  };
  useBackendEvent("uds_scan_progress", ({ name, index, total, request, kind, bus = scanBus.current }) => {
    const key = unitKey({ request, bus });
    nextAsk.current = { scanning: { index, total, name }, asking: { key, kind, name, source: "uds", bus } };
    askTimer.current ??= window.setTimeout(flushAsk, 150);
  });
  useBackendEvent("uds_scan_finished", () => {
    if (askTimer.current !== null) window.clearTimeout(askTimer.current);
    askTimer.current = null;
    nextAsk.current = null;
    setScanning(null);
    setAsking(null);
    const next = scanQueue.current.shift();
    if (next !== undefined) setTimeout(() => void call("scan_uds", { family: next }), 400);
  });
  useBackendEvent("scan_started", ({ total }) => {
    setKklRows([]);
    setScanning({ index: 0, total, name: "" });
  });
  useBackendEvent("scan_progress", ({ ecuName, index, total, address }) => {
    setScanning({ index, total, name: ecuName });
    setAsking({ key: `kkl-${address}`, kind: KKL_KINDS[address] ?? EcuKind.Other, name: ecuName, source: "kline" });
    pendingPacket.current = `kkl-${address}`;
  });
  useBackendEvent("scan_ecu_result", ({ row }) => setKklRows((rows) => [...rows.filter((r) => r.address !== row.address), row]));
  useBackendEvent("scan_finished", () => {
    setScanning(null);
    setAsking(null);
  });
  useBackendEvent("kkl_connected", ({ connected: on }) => setKklOpen(on));
  useEffect(() => {
    if (connected) return;
    setKklRows([]);
    setScanning(null);
    setAsking(null);
  }, [connected]);
  useCarSwitch(() => {
    if (askTimer.current !== null) window.clearTimeout(askTimer.current);
    askTimer.current = null;
    nextAsk.current = null;
    pendingPacket.current = null;
    scanQueue.current = [];
    setKklRows([]);
    setScanning(null);
    setAsking(null);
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
      const seen = found.get(code);
      if (!seen || (!seen.unit && unit)) found.set(code, { code, ask, unit });
    };
    for (const f of faults) add(f.code, f.code);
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
