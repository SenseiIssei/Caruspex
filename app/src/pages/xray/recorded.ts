// What the X-ray view keeps from the scans over K-line and from the entries
// of other pages, also while its code is not loaded: the view loads when it
// is opened (XrayGate.tsx), this small part is there from the start.
import type { EcuScanRow } from "../../api";
import { on } from "../../api";
import { createStore, onApp } from "../../lib/store";
import { emitApp } from "../../lib/store";
import { session } from "../../state/session";
import type { FaultPlace } from "./arrival";

// The unit a running scan asks right now, as the view draws it.
export type Asking =
  | { key: string; kind: number; name: string; source: "uds"; bus: string }
  | { key: string; address: number; name: string; source: "kline" };

export interface XrayRecord {
  // The rows of the K-line scan, with their faults.
  kklRows: EcuScanRow[];
  kklOpen: boolean;
  scanning: { index: number; total: number; name: string } | null;
  asking: Asking | null;
  // A zone another page asked to look at before the view was there.
  zone: FaultPlace | null;
  // Commands of --page ("xray-scan", ...) that came before the view was there.
  devPages: string[];
}

export const recorded = createStore<XrayRecord>({
  kklRows: [],
  kklOpen: false,
  scanning: null,
  asking: null,
  zone: null,
  devPages: [],
});

// The unit the next packet goes to: set by a scan, sent once the scene has
// the unit drawn.
export const pendingPacket: { current: string | null } = { current: null };

// Whether the view itself listens (it is loaded and built).
let viewThere = false;

export function setViewThere(there: boolean): void {
  viewThere = there;
}

// The bus the running scan asks on ("hs", "ms", "sw").
let scanBus = "hs";
// A sweep asks hundreds of addresses in a few seconds: the unit being
// asked is shown at most every 150 ms, so the scene is not rebuilt for each.
let nextAsk: { scanning: { index: number; total: number; name: string }; asking: Asking } | null = null;
let askTimer: number | null = null;

function flushAsk(): void {
  askTimer = null;
  const next = nextAsk;
  if (!next) return;
  recorded.set({ scanning: next.scanning, asking: next.asking });
  pendingPacket.current = next.asking.key;
}

on("uds_scan_started", ({ total, bus }) => {
  scanBus = bus ?? "hs";
  recorded.set({ scanning: { index: 0, total, name: "" } });
});
on("uds_scan_progress", ({ name, index, total, request, kind, bus = scanBus }) => {
  const key = `uds-${request.toString(16)}${bus && bus !== "hs" ? `-${bus}` : ""}`;
  nextAsk = { scanning: { index, total, name }, asking: { key, kind, name, source: "uds", bus } };
  askTimer ??= window.setTimeout(flushAsk, 150);
});
on("uds_scan_finished", () => {
  if (askTimer !== null) window.clearTimeout(askTimer);
  askTimer = null;
  nextAsk = null;
  recorded.set({ scanning: null, asking: null });
});
on("scan_started", ({ total }) => {
  recorded.set({ kklRows: [], scanning: { index: 0, total, name: "" } });
});
on("scan_progress", ({ ecuName, index, total, address }) => {
  recorded.set({
    scanning: { index, total, name: ecuName },
    asking: { key: `kkl-${address}`, address, name: ecuName, source: "kline" },
  });
  pendingPacket.current = `kkl-${address}`;
});
on("scan_ecu_result", ({ row }) => {
  recorded.set((r) => ({ kklRows: [...r.kklRows.filter((x) => x.address !== row.address), row] }));
});
on("scan_finished", () => {
  recorded.set({ scanning: null, asking: null });
});
on("kkl_connected", ({ connected: open }) => {
  recorded.set({ kklOpen: open });
});

let wasConnected = session.get().connected;
session.subscribe(() => {
  const connected = session.get().connected;
  if (wasConnected && !connected) recorded.set({ kklRows: [], scanning: null, asking: null });
  wasConnected = connected;
});

onApp<FaultPlace>("xray:zone", (place) => {
  if (!viewThere) {
    recorded.set({ zone: place });
    zoneTaken = false;
  }
});
onApp<string>("dev:page", (name) => {
  if (viewThere || !name.startsWith("xray")) return;
  recorded.set((r) => ({ devPages: [...r.devPages, name] }));
  // The view opens the page itself for these; until it is there, this does.
  emitApp("navigate", "xray");
});

// What waited for the view. It stays here, marked as handed over, so that a
// view built twice in a row (React StrictMode) still gets it, and gets it once.
let zoneTaken = true;
let devPagesTaken = 0;

export function takeWaiting(): { zone: FaultPlace | null; devPages: string[] } {
  const { zone, devPages } = recorded.get();
  const out = { zone: zoneTaken ? null : zone, devPages: devPages.slice(devPagesTaken) };
  zoneTaken = true;
  devPagesTaken = devPages.length;
  return out;
}
