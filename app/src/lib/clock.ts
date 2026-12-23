// One clock for everything on the screen that follows live values: the needles
// gliding to a new value and the digits. All of it changes in the same step, so
// ten gauges and twenty numbers cost one picture, not thirty. It runs only
// while something is on it: at rest, and while nobody sees the window, there is
// no timer and no frame. A timer instead of animation frames, which would wake
// the browser with every picture of a 165 Hz monitor.
export const STEP_MS = 40;

// Takes the time, says whether it wants the next step too.
export type Step = (now: number) => boolean;

const steps = new Set<Step>();
let timer: ReturnType<typeof setTimeout> | undefined;
const hidden = () => typeof document !== "undefined" && document.hidden;

function tick(): void {
  timer = undefined;
  if (hidden()) return; // goes on in visibilitychange
  const now = performance.now();
  for (const step of [...steps]) if (steps.has(step) && !step(now)) steps.delete(step);
  if (steps.size > 0) timer ??= setTimeout(tick, STEP_MS);
}

if (typeof document !== "undefined") {
  document.addEventListener("visibilitychange", () => {
    if (!hidden() && steps.size > 0) timer ??= setTimeout(tick, 0);
  });
}

// On the clock until it says that it is done; the result takes it off. After a
// rest the first step comes at once.
export function onClock(step: Step): () => void {
  steps.add(step);
  if (!hidden()) timer ??= setTimeout(tick, 0);
  return () => {
    steps.delete(step);
    if (steps.size > 0 || timer === undefined) return;
    clearTimeout(timer);
    timer = undefined;
  };
}

// Runs what is asked for with a step of the clock, at most once in `gap`
// milliseconds. After a pause that is at once: only a stream is held back.
export function paced(gap: number): (run: () => void) => void {
  let last = -Infinity;
  return (run) =>
    void onClock((now) => {
      if (now - last < gap) return true;
      last = now;
      run();
      return false;
    });
}
