import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { KEEP_LAYOUT_MS, dropLayoutLater } from "./keptLayout";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

it("gives the layout of a hidden page back after a minute", () => {
  const drop = vi.fn();
  dropLayoutLater(false, true, drop);
  vi.advanceTimersByTime(KEEP_LAYOUT_MS - 1);
  expect(drop).not.toHaveBeenCalled();
  vi.advanceTimersByTime(1);
  expect(drop).toHaveBeenCalledOnce();
});

it("keeps it while the page is on screen or comes back in time", () => {
  const drop = vi.fn();
  expect(dropLayoutLater(true, true, drop)).toBeUndefined();
  dropLayoutLater(false, true, drop)?.();
  vi.advanceTimersByTime(2 * KEEP_LAYOUT_MS);
  expect(drop).not.toHaveBeenCalled();
});
