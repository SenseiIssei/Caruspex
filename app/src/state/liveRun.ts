// Who reads live values right now. The backend has one loop with one list of
// values, but several pages use it: each says here what it wants, the loop
// reads all of it and ends when nobody wants anything. Without this a page
// that stopped its values stopped those of the others too.
import { useEffect, useRef } from "react";
import { call, on } from "../api";
import { createStore, useStore } from "../lib/store";

export type LiveUser = "live" | "gauges" | "drive" | "ev" | "trip" | "performance" | "xray" | "j1939";

interface Want {
  pids: readonly number[];
  // Keys of manufacturer and own values.
  custom: readonly number[];
  // Only these values are read, as fast as it goes; the others go on after.
  alone: boolean;
}

const wants = createStore<Partial<Record<LiveUser, Want>>>({});
// The backend has said that the loop of the last start runs. A stop that is
// reported before belongs to an older loop.
let confirmed = false;
let wired = false;
const ended = new Set<(users: LiveUser[]) => void>();

const users = () => (Object.keys(wants.get()) as LiveUser[]).filter((u) => wants.get()[u]);

function endAll(): void {
  confirmed = false;
  const all = users();
  if (all.length === 0) return;
  wants.set(Object.fromEntries(all.map((u) => [u, undefined])));
  for (const fn of [...ended]) fn(all);
}

function wire(): void {
  if (wired) return;
  wired = true;
  on("closed", endAll);
  on("live_state", ({ running }) => {
    // Ended without a page asking: a scan or a check needed the adapter.
    if (running) confirmed = true;
    else if (confirmed) endAll();
  });
}

async function apply(): Promise<void> {
  wire();
  confirmed = false;
  const all = users().map((u) => wants.get()[u]!);
  if (all.length === 0) {
    await call("stop_live");
    return;
  }
  const alone = all.filter((w) => w.alone);
  const read = alone.length > 0 ? alone : all;
  const custom = [...new Set(read.flatMap((w) => w.custom))];
  const start = call("start_live", { pids: [...new Set(read.flatMap((w) => w.pids))] });
  // Always sent: an empty list ends the values of a page that stopped.
  const more = call("start_custom_poll", { keys: custom });
  await Promise.all([start, more]);
}

export function startLive(user: LiveUser, pids: readonly number[], more: { custom?: readonly number[]; alone?: boolean } = {}): Promise<void> {
  wants.set({ [user]: { pids, custom: more.custom ?? [], alone: more.alone ?? false } });
  return apply();
}

export async function stopLive(user: LiveUser): Promise<void> {
  if (!wants.get()[user]) return;
  wants.set({ [user]: undefined });
  await apply();
}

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
