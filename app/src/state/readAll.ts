// "Alles auslesen": reads everything Caruspex can ask the connected car, one
// step after the other, with the jobs the pages use as well. Only reads.
// What was read stays where the pages keep it (state/session.ts); this file
// only knows which step runs, how far it is and why one was left out.
import { call, on } from "../api";
import type { EventName, Events } from "../api";
import { createStore, useStore } from "../lib/store";
import { session } from "./session";

export const STEPS = ["car", "faults", "units"] as const;
export type StepId = (typeof STEPS)[number];
// "failed": tried, and there is nothing to show for it.
export type StepState = "waiting" | "running" | "done" | "failed" | "stopped";

export interface ReadAllState {
  // Null before the first run of this connection.
  steps: Record<StepId, StepState> | null;
  running: boolean;
  // Cancel was pressed; the step that runs may take a moment to end.
  stopping: boolean;
  // The control unit asked right now.
  unit: { name: string; index: number; total: number } | null;
  // Why the control units could not be asked, in the words of the backend.
  unitsNote: string;
  // How long each finished step took.
  seconds: Partial<Record<StepId, number>>;
}

const initial: ReadAllState = { steps: null, running: false, stopping: false, unit: null, unitsNote: "", seconds: {} };

export const readAllStore = createStore<ReadAllState>(initial);

export function useReadAll<S>(selector: (s: ReadAllState) => S): S {
  return useStore(readAllStore, selector);
}

// Each run has its number: what a run still waits for when the connection
// ends must not write into the next one.
let run = 0;

// The first of these events after `start`. Null when the connection closed.
function answerOf<E extends EventName>(events: readonly E[], start: () => Promise<unknown>): Promise<{ event: E; payload: Events[E] } | null> {
  return new Promise((resolve) => {
    const off: (() => void)[] = [];
    const done = (result: { event: E; payload: Events[E] } | null) => {
      for (const stop of off) stop();
      resolve(result);
    };
    for (const event of events) off.push(on(event, (payload) => done({ event, payload })));
    off.push(on("closed", () => done(null)));
    start().catch(() => done(null));
  });
}

// The car behind the VIN is looked up a moment after the VIN came in.
function recognised(): Promise<void> {
  return new Promise((resolve) => {
    const known = () => {
      const s = session.get();
      return !s.connected || !s.vin || s.identity !== null;
    };
    if (known()) {
      resolve();
      return;
    }
    const stop = session.subscribe(() => {
      if (!known()) return;
      stop();
      resolve();
    });
  });
}

async function readCar(): Promise<StepState> {
  // Read right after connecting already, in most cases.
  if (!session.get().vin) await answerOf(["freeze_frames"], () => call("read_details"));
  await recognised();
  return session.get().vin ? "done" : "failed";
}

async function readFaults(): Promise<StepState> {
  const end = await answerOf(["supported_pids", "failed"], () => call("read_faults"));
  return end?.event === "supported_pids" && session.get().haveFaults ? "done" : "failed";
}

// The address list of the brand, or the usual addresses without one.
async function scanFamily(): Promise<string> {
  const brand = session.get().identity?.codeBrand ?? "";
  const [family, lists] = await Promise.all([call("brand_family", { brand }), call("ecu_families")]);
  return lists.some((f) => f.key === family) ? family : "";
}

async function readUnits(): Promise<StepState> {
  const family = await scanFamily().catch(() => "");
  const off = [
    // Cancel was pressed before the scan got its turn, which starts it anew.
    on("uds_scan_started", () => {
      if (readAllStore.get().stopping) void call("cancel_scan");
    }),
    on("uds_scan_progress", ({ name, index, total }) => readAllStore.set({ unit: { name, index, total } })),
  ];
  const end = await answerOf(["uds_scan_finished"], () => call("scan_uds", { family }));
  for (const stop of off) stop();
  const { present = 0, cancelled = false, note = "" } = end?.payload ?? {};
  readAllStore.set({ unit: null, unitsNote: note });
  if (cancelled) return "stopped";
  return present > 0 ? "done" : "failed";
}

const READ: Record<StepId, () => Promise<StepState>> = { car: readCar, faults: readFaults, units: readUnits };

export async function readEverything(): Promise<void> {
  if (readAllStore.get().running || !session.get().connected) return;
  const mine = ++run;
  const steps: Record<StepId, StepState> = { car: "waiting", faults: "waiting", units: "waiting" };
  const show = (id: StepId, state: StepState) => {
    steps[id] = state;
    readAllStore.set({ steps: { ...steps } });
  };
  readAllStore.set({ ...initial, running: true, steps: { ...steps } });
  for (const id of STEPS) {
    if (readAllStore.get().stopping) {
      show(id, "stopped");
      continue;
    }
    show(id, "running");
    const from = Date.now();
    const state = await READ[id]();
    if (mine !== run) return;
    readAllStore.set({ seconds: { ...readAllStore.get().seconds, [id]: Math.round((Date.now() - from) / 1000) } });
    show(id, state);
  }
  readAllStore.set({ running: false, stopping: false, unit: null });
}

// The step that runs ends as soon as the car has answered the question it was
// just asked; what was read stays.
export function stopReading(): void {
  if (!readAllStore.get().running) return;
  readAllStore.set({ stopping: true });
  void call("cancel_scan");
}

// Another car, or none: nothing of the last run counts any more.
function forget(): void {
  run++;
  readAllStore.set(initial);
}

let wired = false;

export function startReadAll(): void {
  if (wired) return;
  wired = true;
  on("closed", forget);
  on("connected", forget);
}
