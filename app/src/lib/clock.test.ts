// The clock of the live display: one step for all, and still at rest.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { STEP_MS, onClock, paced } from "./clock";

describe("the clock of the live display", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.unstubAllGlobals();
    vi.useRealTimers();
  });

  it("moves everything in the same step and stops when all have arrived", () => {
    const seen: string[] = [];
    let a = 0;
    let b = 0;
    onClock((now) => (seen.push(`a${now}`), ++a < 3));
    onClock((now) => (seen.push(`b${now}`), ++b < 2));
    vi.advanceTimersByTime(0);
    const start = seen[0]!.slice(1);
    expect(seen).toEqual([`a${start}`, `b${start}`]);
    vi.advanceTimersByTime(10 * STEP_MS);
    expect([a, b]).toEqual([3, 2]);
    expect(vi.getTimerCount()).toBe(0);
  });

  it("taking the last one off stops it", () => {
    const off = onClock(() => true);
    vi.advanceTimersByTime(3 * STEP_MS);
    expect(vi.getTimerCount()).toBe(1);
    off();
    expect(vi.getTimerCount()).toBe(0);
  });

  it("a value after a pause shows at once, a stream ten times a second", () => {
    const schedule = paced(100);
    let shown = 0;
    let waiting = false;
    const mark = () => {
      if (waiting) return;
      waiting = true;
      schedule(() => {
        waiting = false;
        shown++;
      });
    };
    mark();
    vi.advanceTimersByTime(0);
    expect(shown).toBe(1);
    for (let ms = 0; ms < 2000; ms += 5) {
      mark();
      vi.advanceTimersByTime(5);
    }
    expect(shown).toBeGreaterThan(14);
    expect(shown).toBeLessThanOrEqual(21);
    vi.advanceTimersByTime(1000);
    expect(vi.getTimerCount()).toBe(0);
  });

  it("stands still while the window is hidden and goes on after", async () => {
    const heard: (() => void)[] = [];
    const page = { hidden: true, addEventListener: (_: string, fn: () => void) => heard.push(fn) };
    vi.stubGlobal("document", page);
    vi.resetModules();
    const clock = await import("./clock");
    const step = vi.fn(() => false);
    clock.onClock(step);
    vi.advanceTimersByTime(5000);
    expect(step).not.toHaveBeenCalled();
    expect(vi.getTimerCount()).toBe(0);
    page.hidden = false;
    heard.forEach((fn) => fn());
    vi.advanceTimersByTime(0);
    expect(step).toHaveBeenCalledOnce();
  });
});
