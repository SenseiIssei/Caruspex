// The chart draws after changes only: an empty chart that asked for every
// frame cost a few percent of a core on the live values page.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SeriesStore } from "./TimeSeriesChart";

const INFO = { name: "Speed", unit: "km/h", displayMin: 0, displayMax: 200 };
let frames: Map<number, () => void>;
let id: number;

const nextFrame = () => {
  const due = [...frames.values()];
  frames.clear();
  for (const run of due) run();
};

beforeEach(() => {
  frames = new Map();
  id = 0;
  vi.stubGlobal("requestAnimationFrame", (run: () => void) => {
    frames.set(++id, run);
    return id;
  });
  vi.stubGlobal("cancelAnimationFrame", (which: number) => frames.delete(which));
});
afterEach(() => vi.unstubAllGlobals());

describe("drawing the live chart", () => {
  it("draws once and then asks for no frame while nothing changes", () => {
    const paint = vi.fn();
    new SeriesStore().paintWith(paint);
    nextFrame();
    expect(paint).toHaveBeenCalledTimes(1);
    expect(frames.size).toBe(0);
  });

  it("draws many changes in one frame", () => {
    const store = new SeriesStore();
    const paint = vi.fn();
    store.paintWith(paint);
    nextFrame();
    for (let i = 0; i < 20; i++) store.add(0x0d, i, i, INFO);
    store.toggle(0x0d);
    store.setWindow(30);
    expect(frames.size).toBe(1);
    nextFrame();
    expect(paint).toHaveBeenCalledTimes(2);
    store.clear();
    nextFrame();
    expect(paint).toHaveBeenCalledTimes(3);
  });

  it("asks for nothing off screen and draws what came meanwhile on return", () => {
    const store = new SeriesStore();
    const paint = vi.fn();
    const leave = store.paintWith(paint);
    leave();
    store.add(0x0d, 1, 50, INFO);
    expect(frames.size).toBe(0);
    store.paintWith(paint);
    nextFrame();
    expect(paint).toHaveBeenCalledTimes(1);
  });
});
