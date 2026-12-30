// The way to "Auto komplett prüfen": whether its window is open, and how the
// adapter was to be reached last, so that a connection that did not come
// about can be tried again with everything written down. The check itself
// (state/wholeCheck.ts) is loaded with the window.
import { createStore } from "../lib/store";
import { driving, noteWholeCheck, playing } from "./problem";
import { session } from "./session";

export const wholeCheckStore = createStore<{ open: boolean }>({ open: false });

noteWholeCheck(() => wholeCheckStore.get().open);

let last: (() => void) | null = null;

// Connects, and remembers how. Not for the demo car and a recording.
export function connectBy(go: () => void): void {
  last = go;
  go();
}

export function forgetWay(): void {
  last = null;
}

export const lastWay = (): (() => void) | null => last;

// Not on the road, not for a truck, which has its own ways, and not where no
// real car is.
export function canCheck(): boolean {
  return !driving() && !playing() && !session.get().j1939;
}

export function openWholeCheck(): void {
  wholeCheckStore.set({ open: true });
}
