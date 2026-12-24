import { describe, expect, it } from "vitest";
import { clockStep, SeriesStore } from "../../components/charts/TimeSeriesChart";
import { around, clock, moved, scaled, SHORTEST } from "./part";

describe("the part of a drive on screen", () => {
  it("zooms around the middle and never leaves the drive", () => {
    expect(scaled({ from: 100, to: 300 }, 0.5, 1000)).toEqual({ from: 150, to: 250 });
    expect(scaled({ from: 0, to: 300 }, 2, 1000)).toEqual({ from: 0, to: 600 });
    expect(scaled({ from: 700, to: 1000 }, 2, 1000)).toEqual({ from: 400, to: 1000 });
    expect(scaled({ from: 0, to: 1000 }, 2, 1000)).toEqual({ from: 0, to: 1000 });
  });

  it("stops at a few seconds, or at the whole of a very short drive", () => {
    const small = scaled({ from: 50, to: 62 }, 0.5, 1000);
    expect(small.to - small.from).toBe(SHORTEST);
    expect(scaled({ from: 0, to: 4 }, 0.5, 4)).toEqual({ from: 0, to: 4 });
  });

  it("moves by half and stops at both ends", () => {
    expect(moved({ from: 100, to: 300 }, 1, 1000)).toEqual({ from: 200, to: 400 });
    expect(moved({ from: 100, to: 300 }, -1, 1000)).toEqual({ from: 0, to: 200 });
    expect(moved({ from: 850, to: 1000 }, 1, 1000)).toEqual({ from: 850, to: 1000 });
  });

  it("shows the minute around a moment", () => {
    expect(around({ from: 0, to: 1000 }, 500, 1000)).toEqual({ from: 470, to: 530 });
    expect(around({ from: 0, to: 1000 }, 995, 1000)).toEqual({ from: 940, to: 1000 });
  });

  it("writes times as on a clock", () => {
    expect([0, 9.6, 75, 3675].map(clock)).toEqual(["0:00", "0:10", "1:15", "1:01:15"]);
  });
});

describe("a chart that stands still", () => {
  const value = (key: number, times: number[], values: number[]) => ({
    key,
    name: `v${key}`,
    unit: "",
    displayMin: 0,
    displayMax: 100,
    low: Math.min(...values),
    high: Math.max(...values),
    times,
    values,
  });

  it("spans the part and draws only the chosen values at first", () => {
    const store = new SeriesStore();
    store.showPart(120, 180, [value(1, [120, 180], [5, 130]), value(2, [130], [7])], new Set([1]));
    expect(store.range()).toEqual({ from: 120, to: 180 });
    expect(store.legendSnapshot().map((e) => [e.key, e.hidden, e.low, e.high])).toEqual([
      [1, false, 0, 130],
      [2, true, 0, 100],
    ]);
    store.toggle(2);
    expect(store.legendSnapshot()[1]!.hidden).toBe(false);
  });

  it("divides the time as a clock does", () => {
    expect([10, 60, 1260, 5400, 90000].map((span) => clockStep(span, 6))).toEqual([2, 10, 300, 900, 21600]);
  });

  it("remembers colour and choice of a value that is missing in a part", () => {
    const store = new SeriesStore();
    const all = [value(1, [0], [5]), value(2, [0], [7]), value(3, [0], [9])];
    const look = () => store.legendSnapshot().map((e) => [e.key, e.colour, e.hidden]);
    store.showPart(0, 100, all, new Set([1, 2]));
    store.toggle(3);
    store.showPart(40, 50, [all[0]!, all[2]!], new Set());
    expect(look()).toEqual([[1, 0, false], [3, 2, false]]);
    store.toggle(1);
    store.showPart(0, 100, all, new Set([1]));
    expect(look()).toEqual([[1, 0, true], [2, 1, false], [3, 2, false]]);
  });

  it("leaves the running window of the live values as it was", () => {
    const store = new SeriesStore();
    expect(store.range()).toEqual({ from: 0, to: 60 });
    store.now = 90;
    expect(store.range()).toEqual({ from: 30, to: 90 });
  });
});
