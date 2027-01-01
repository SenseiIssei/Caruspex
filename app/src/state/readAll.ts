// "Alles auslesen": reads everything Caruspex can ask the connected car, one
// step after the other, with the jobs the pages use as well. Only reads.
// What was read stays where the pages keep it (state/session.ts); this file
// only knows which step runs, how far it is and why one was left out.
import { call, on } from "../api";
import type { EventName, Events } from "../api";
import { t } from "../i18n";
import { createStore, useStore } from "../lib/store";
import { noteStep } from "./noteStep";
import { session } from "./session";
import { AUTO_FAMILY, searchUnits } from "./unitSearch";

export const STEPS = ["car", "faults", "units"] as const;
export type StepId = (typeof STEPS)[number];
// The steps only "Auto komplett prüfen" has (state/wholeCheck.ts).
export type AnyStep = StepId | "connect" | "adapter" | "values";
// "failed": tried, and there is nothing to show for it.
// "impossible": this car has nothing to ask there, which is no failure.
export type StepState = "waiting" | "running" | "done" | "failed" | "impossible" | "stopped";

export interface ReadAllState {
  // Null before the first run of this connection.
  steps: Partial<Record<AnyStep, StepState>> | null;
  running: boolean;
  // Started without a press, for a car met for the first time (autoRead.ts).
  byItself: boolean;
  // Cancel was pressed; the step that runs may take a moment to end.
  stopping: boolean;
  // Stopped for a page that needs the adapter, not by the person: it goes on
  // afterwards (autoRead.ts).
  madeWay: boolean;
  // The control unit asked right now.
  unit: { name: string; index: number; total: number } | null;
  // Why control units could not be asked, all of them or some.
  unitsNote: string;
  // How long each finished step took.
  seconds: Partial<Record<AnyStep, number>>;
}

const initial: ReadAllState = { steps: null, running: false, byItself: false, stopping: false, madeWay: false, unit: null, unitsNote: "", seconds: {} };

export const readAllStore = createStore<ReadAllState>(initial);

export function useReadAll<S>(selector: (s: ReadAllState) => S): S {
  return useStore(readAllStore, selector);
}

// Each run has its number: what a run still waits for when the connection
// ends must not write into the next one.
let run = 0;

// No step waits forever. An idle worker that says nothing has no answer to
// give; one at work may ask an old car many slow questions in a row.
const IDLE_MS = 15_000;
const WORKING_MS = 180_000;
// Looking up the car behind a VIN asks nothing of the car.
const LOOKUP_MS = 10_000;

// Calls `quiet` once nothing was heard from the worker for too long. Returns
// what ends the watch.
function whenQuiet(quiet: () => void): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const heard = (busy = session.get().busy) => {
    clearTimeout(timer);
    const wait = busy ? WORKING_MS : IDLE_MS;
    timer = setTimeout(() => {
      noteStep(`read all gives up on this step: ${wait / 1000} s without a word from ${busy ? "a busy" : "an idle"} connection`);
      quiet();
    }, wait);
  };
  const off = [
    on("busy", ({ active }) => heard(active)),
    on("log_line", () => heard()),
    on("log_lines", () => heard()),
    on("uds_scan_progress", () => heard()),
    () => clearTimeout(timer),
  ];
  heard();
  return () => off.forEach((stop) => stop());
}

// The first of these events after `start`. Null when the connection closed
// or no answer came.
export function answerOf<E extends EventName>(events: readonly E[], start: () => Promise<unknown>): Promise<{ event: E; payload: Events[E] } | null> {
  return new Promise((resolve) => {
    const off: (() => void)[] = [];
    const done = (result: { event: E; payload: Events[E] } | null) => {
      for (const stop of off) stop();
      resolve(result);
    };
    for (const event of events) off.push(on(event, (payload) => done({ event, payload })));
    off.push(on("closed", () => done(null)));
    off.push(on("car_switched", () => done(null)));
    off.push(whenQuiet(() => done(null)));
    start().catch(() => done(null));
  });
}

// The car behind the VIN is looked up a moment after the VIN came in. Without
// a result the next steps do without the name of the car.
export function recognised(): Promise<void> {
  return new Promise((resolve) => {
    const known = () => {
      const s = session.get();
      return !s.connected || !s.vin || s.identity !== null;
    };
    if (known()) {
      resolve();
      return;
    }
    const end = () => {
      clearTimeout(timer);
      stop();
      resolve();
    };
    const timer = setTimeout(() => {
      noteStep(`read all goes on without the car: not found behind the VIN in ${LOOKUP_MS / 1000} s`);
      end();
    }, LOOKUP_MS);
    const stop = session.subscribe(() => {
      if (known()) end();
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
  if (!brand) return AUTO_FAMILY;
  const [family, lists] = await Promise.all([call("brand_family", { brand }), call("ecu_families")]);
  return lists.some((f) => f.key === family) ? family : "";
}

export async function readUnits(full = false): Promise<StepState> {
  const family = await scanFamily().catch(() => "");
  const off = [
    // Cancel was pressed before the scan got its turn, which starts it anew.
    on("uds_scan_started", () => {
      if (readAllStore.get().stopping) void call("cancel_scan");
    }),
    on("uds_scan_progress", ({ name, index, total }) => readAllStore.set({ unit: { name, index, total } })),
  ];
  const end = await answerOf(["uds_scan_finished"], () => searchUnits(family, full));
  for (const stop of off) stop();
  // Given up on, and it may still wait for its turn.
  if (!end && session.get().connected) void call("cancel_scan");
  const { present = 0, cancelled = false, note = "", notAsked = 0, reason = "", impossible = false, otherBus = "" } = end?.payload ?? {};
  readAllStore.set({ unit: null, unitsNote: note || (notAsked ? t("caruspex::EcuPage", "Nicht gefragte Steuergeräte: %1. %2", notAsked, reason) : present ? otherBus : "") });
  if (cancelled) return "stopped";
  if (impossible) return "impossible";
  return present > 0 ? "done" : "failed";
}

export type Step = readonly [AnyStep, () => Promise<StepState>];

export const READ: Record<StepId, () => Promise<StepState>> = { car: readCar, faults: readFaults, units: () => readUnits() };

// Returns what became of it, also when the connection ended on the way and
// nothing of it is shown any more.
export async function readEverything(list: readonly Step[] = STEPS.map((id) => [id, READ[id]]), byItself = false): Promise<ReadAllState> {
  if (readAllStore.get().running || (list[0]?.[0] !== "connect" && !session.get().connected)) return initial;
  const mine = ++run;
  let mineNow: ReadAllState = { ...initial, running: true, byItself, steps: Object.fromEntries(list.map(([id]) => [id, "waiting"])) };
  const show = (id: AnyStep, state: StepState, part: Partial<ReadAllState> = {}) => {
    const { unitsNote } = readAllStore.get();
    mineNow = { ...mineNow, unitsNote, ...part, steps: { ...mineNow.steps, [id]: state } };
    if (mine === run) readAllStore.set({ steps: mineNow.steps, seconds: mineNow.seconds });
  };
  readAllStore.set(mineNow);
  for (const [id, read] of list) {
    if (mine !== run || readAllStore.get().stopping) {
      show(id, "stopped");
      continue;
    }
    show(id, "running");
    connecting = id === "connect";
    const from = Date.now();
    const state = await read();
    connecting = false;
    show(id, state, { seconds: { ...mineNow.seconds, [id]: Math.round((Date.now() - from) / 1000) } });
  }
  if (mine === run) readAllStore.set({ running: false, stopping: false, unit: null });
  return { ...mineNow, running: false };
}

// The step that runs ends as soon as the car has answered the question it was
// just asked; what was read stays.
export function stopReading(madeWay = false): void {
  if (!readAllStore.get().running) return;
  readAllStore.set({ stopping: true, madeWay });
  void call("cancel_scan");
}

// The run connects by itself just now.
let connecting = false;

// Another car, or none: nothing of the last run counts any more.
function forget(): void {
  if (connecting) return;
  run++;
  readAllStore.set(initial);
}

let wired = false;

export function startReadAll(): void {
  if (wired) return;
  wired = true;
  on("closed", forget);
  on("connected", forget);
  on("car_switched", forget);
}
