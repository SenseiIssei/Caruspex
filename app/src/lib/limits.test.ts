import { describe, expect, it } from "vitest";
import { LimitWatch, REPEAT_MS } from "./limits";
import { LiveStats } from "./liveStats";

describe("LimitWatch", () => {
  const hot = { high: 100 };

  it("warns on the second reading outside, not on a single odd one", () => {
    const w = new LimitWatch();
    expect(w.check(5, 215, hot, 0)).toBeNull();
    expect(w.check(5, 90, hot, 100)).toBeNull();
    expect(w.check(5, 101, hot, 200)).toBeNull();
    expect(w.check(5, 102, hot, 300)).toEqual({ kind: "start", side: "high", limit: 100 });
  });

  it("reminds after a pause instead of beeping all the time", () => {
    const w = new LimitWatch();
    w.check(5, 101, hot, 0);
    expect(w.check(5, 101, hot, 0)?.kind).toBe("start");
    expect(w.check(5, 103, hot, REPEAT_MS - 1)).toBeNull();
    expect(w.check(5, 103, hot, REPEAT_MS)?.kind).toBe("again");
    expect(w.check(5, 103, hot, REPEAT_MS + 1)).toBeNull();
  });

  it("a value hovering around the limit warns once, one that was back warns again", () => {
    const w = new LimitWatch();
    w.check(5, 101, hot, 0);
    w.check(5, 101, hot, 1);
    for (let t = 2; t < 200; t++) expect(w.check(5, t % 2 ? 100.5 : 99.5, hot, t)).toBeNull();
    expect(w.check(5, 97, hot, 200)).toBeNull();
    w.check(5, 101, hot, 201);
    expect(w.check(5, 101, hot, 202)?.kind).toBe("start");
  });

  it("knows both sides, values below zero and a jump from one side to the other", () => {
    const w = new LimitWatch();
    const both = { low: -10, high: 10 };
    w.check(6, -11, both, 0);
    expect(w.check(6, -12, both, 1)).toEqual({ kind: "start", side: "low", limit: -10 });
    w.check(6, 11, both, 2);
    expect(w.check(6, 11, both, 3)).toEqual({ kind: "start", side: "high", limit: 10 });
  });

  it("keeps the values apart and ignores readings that are no number", () => {
    const w = new LimitWatch();
    w.check(1, 101, hot, 0);
    expect(w.check(2, 101, hot, 1)).toBeNull();
    expect(w.check(1, Number.NaN, hot, 2)).toBeNull();
    expect(w.check(1, 101, hot, 3)?.kind).toBe("start");
  });
});

describe("LiveStats", () => {
  it("keeps the smallest, the largest and the average", () => {
    const s = new LiveStats();
    for (const v of [3, -1, 10, 4]) s.add(12, v);
    s.add(12, Number.NaN);
    s.add(13, 7);
    expect(s.get(12)).toEqual({ min: -1, max: 10, mean: 4, count: 4 });
    expect(s.get(13)?.mean).toBe(7);
    s.clear();
    expect(s.get(12)).toBeUndefined();
  });
});
