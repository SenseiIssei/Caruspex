// Fills the look back (lib/lookBack.ts) from whatever page reads live values.
import { on } from "../api";
import { LookBack } from "../lib/lookBack";
import { createStore, useStore } from "../lib/store";
import { anyLive } from "./liveRun";

export const lookBack = new LookBack();
const state = createStore({ ready: false });

export function startLookBack(): void {
  on("live_values", ({ rows }) => {
    // Not the list of every value of a car, which is read once.
    if (!anyLive()) return;
    for (const row of rows) {
      if (!row.text) lookBack.push(row.time, row.pid, row.name, row.value, row.unit);
      // A text chain end is kept as its text.
      else if (row.chained) lookBack.push(row.time, row.pid, row.name, NaN, row.unit, row.text);
    }
    if (!state.get().ready && !lookBack.empty) state.set({ ready: true });
  });
  // Stays after the end of a drive, until the next car may be there.
  on("connected", ({ again }) => {
    if (again) return;
    lookBack.clear();
    state.set({ ready: false });
  });
}

// Whether there is something to save.
export const useLookBack = (): boolean => useStore(state, (s) => s.ready);
