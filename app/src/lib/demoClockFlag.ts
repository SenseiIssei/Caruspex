// Whether this app instance was started with --demo-clock. The answer comes
// once from the backend; without the flag nothing in the interface changes.
import { call, insideTauri } from "../api";

let enabled = false;
let asked: Promise<boolean> | null = null;
const listeners = new Set<() => void>();

// Asks the backend once. The browser preview has no demo clock.
export function loadDemoClockFlag(): Promise<boolean> {
  // Only the app has the backend that knows the start option; the browser
  // preview never runs with --demo-clock.
  if (!insideTauri) return Promise.resolve(false);
  asked ??= call("demo_clock_enabled").then((on) => {
      enabled = on === true;
      for (const fn of [...listeners]) fn();
      return enabled;
    });
  return asked;
}

export function demoClockOn(): boolean {
  return enabled;
}

export function onDemoClockFlag(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

// For tests.
export function setDemoClockFlagForTest(on: boolean): void {
  enabled = on;
  asked = Promise.resolve(on);
}
