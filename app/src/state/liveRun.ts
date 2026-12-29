// Who reads live values right now. The backend has one loop with one list of
// values, but several pages use it: each says here what it wants, the loop
// reads all of it and ends when nobody wants anything. Without this a page
// that stopped its values stopped those of the others too. When a lost
// connection comes back by itself, the same values go on.
import { useCallback, useEffect, useRef, useState } from "react";
import { call, on } from "../api";
import { createStore, useStore } from "../lib/store";

export type LiveUser = "live" | "gauges" | "board" | "drive" | "ev" | "trip" | "performance" | "xray" | "j1939" | "values";

interface Want {
  pids: readonly number[];
  // Keys of manufacturer and own values.
  custom: readonly number[];
  // Only these values are read, as fast as it goes; the others go on after.
  alone: boolean;
}

// These go on after a break. Not the trip, which waits until the VIN says that
// it is the same car (TripPage.tsx), and not
// the timed run: with a gap it has no time worth showing. The driving mode
// starts by itself as soon as a car is there.
const GO_ON: readonly LiveUser[] = ["live", "gauges", "ev", "xray", "j1939"];

const wants = createStore<Partial<Record<LiveUser, Want>>>({});
// Counts every start and stop. A busy backend reports an older one long after
// the next was asked for, and that says nothing about who reads now.
let run = 0;
let wired = false;
// What was read when the link was lost, until it is back.
let waiting: Partial<Record<LiveUser, Want>> = {};
const ended = new Set<(users: LiveUser[]) => void>();

// Values the owner wants in every measurement, whatever page runs it.
let along: readonly number[] = [];

const users = () => (Object.keys(wants.get()) as LiveUser[]).filter((u) => wants.get()[u]);

function endAll(): void {
  const all = users();
  if (all.length === 0) return;
  wants.set(Object.fromEntries(all.map((u) => [u, undefined])));
  for (const fn of [...ended]) fn(all);
}

function wire(): void {
  if (wired) return;
  wired = true;
  on("closed", ({ lost }) => {
    const before = wants.get();
    waiting = lost ? Object.fromEntries(GO_ON.filter((u) => before[u]).map((u) => [u, before[u]])) : {};
    endAll();
  });
  on("connected", ({ again }) => {
    const back = waiting;
    waiting = {};
    if (!again || Object.keys(back).length === 0) return;
    wants.set(back);
    void apply();
  });
  on("live_state", (state) => {
    // Ended without a page asking: a scan or a check needed the adapter.
    if (!state.running && state.run === run) endAll();
  });
}

async function apply(): Promise<void> {
  wire();
  const mine = ++run;
  const all = users().map((u) => wants.get()[u]!);
  if (all.length === 0) {
    await call("stop_live", { run: mine });
    return;
  }
  const alone = all.filter((w) => w.alone);
  const read = alone.length > 0 ? alone : all;
  const custom = [...new Set([...read.flatMap((w) => w.custom), ...(alone.length > 0 ? [] : along)])];
  const pids = [...new Set(read.flatMap((w) => w.pids))];
  // Beside a timed run the backend does not look for new fault codes either.
  // start_live clears custom_poll_keys on the worker, so it must finish before
  // start_custom_poll installs the new custom keys.
  await call("start_live", { pids, timing: alone.length > 0, run: mine });
  // Stopped or started anew meanwhile: these keys are no longer wanted, and
  // after a stop nobody would end their reading.
  if (mine !== run) return;
  // Always sent: an empty list ends the values of a page that stopped.
  await call("start_custom_poll", { keys: custom });
}

export function startLive(user: LiveUser, pids: readonly number[], more: { custom?: readonly number[]; alone?: boolean } = {}): Promise<void> {
  wants.set({ [user]: { pids, custom: more.custom ?? [], alone: more.alone ?? false } });
  return apply();
}

export function readAlong(keys: readonly number[]): void {
  if (JSON.stringify(keys) === JSON.stringify(along)) return;
  along = keys;
  if (anyLive()) void apply();
}

export const readsAlong = (): readonly number[] => along;

// Other values for a page whose measurement runs or waits for the link.
export async function changeLive(user: LiveUser, pids: readonly number[]): Promise<void> {
  if (waiting[user]) {
    waiting[user] = { ...waiting[user], pids };
  } else {
    const current = wants.get()[user];
    if (current) await startLive(user, pids, { custom: current.custom, alone: current.alone });
  }
}

export async function stopLive(user: LiveUser): Promise<void> {
  delete waiting[user];
  if (!wants.get()[user]) return;
  wants.set({ [user]: undefined });
  await apply();
}

// Whether any page measures.
export const anyLive = (): boolean => users().length > 0;

export const liveRunning = (user: LiveUser): boolean => !!wants.get()[user];

// Whether the measurement of this page runs. `onEnded`: something else has
// ended it, not the page itself.
export function useLiveRun(user: LiveUser, onEnded?: () => void): boolean {
  const latest = useRef(onEnded);
  latest.current = onEnded;
  useEffect(() => {
    const fn = (list: LiveUser[]) => {
      if (list.includes(user)) latest.current?.();
    };
    ended.add(fn);
    return () => void ended.delete(fn);
  }, [user]);
  return useStore(wants, (s) => !!s[user]);
}

export interface Ask {
  pids: readonly number[];
  custom: readonly number[];
}

/** Reads these values for a page as long as `reading` is set. Says whether
 *  something else, a scan or a check, needed the adapter and ended that, and
 *  how to go on. */
export function useReading(user: LiveUser, reading: boolean, ask: Ask): [boolean, () => void] {
  const sorted = (list: readonly number[]) => [...list].sort((a, b) => a - b);
  const wanted = JSON.stringify([sorted(ask.pids), sorted(ask.custom)]);
  const [again, setAgain] = useState(0);
  useEffect(() => {
    if (!reading) return;
    const [pids, custom] = JSON.parse(wanted) as [number[], number[]];
    if (pids.length + custom.length > 0) void startLive(user, pids, { custom });
    else void stopLive(user);
  }, [user, reading, wanted, again]);
  useEffect(() => (reading ? () => void stopLive(user) : undefined), [user, reading]);
  const [ended, setEnded] = useState(false);
  const running = useLiveRun(user, () => setEnded(true));
  useEffect(() => {
    if (running || !reading) setEnded(false);
  }, [running, reading]);
  return [ended, useCallback(() => setAgain((n) => n + 1), [])];
}
