// The readings a performance measurement keeps while it runs.
import { describe, expect, it } from "vitest";
import type { SpeedSample, TimedRun } from "../api";
import { betterRun, spentSamples } from "./speedRuns";

const run = (seconds: number, reliable = true, distanceMeters = 0): TimedRun => ({
  found: true,
  seconds,
  startTime: 0,
  endTime: seconds,
  distanceMeters,
  trapSpeedKmh: 0,
  reliable,
});

/** Feeds readings at 20 Hz and drops what is spent every 14 of them, like
 * the page does every 700 ms. Returns the most that were ever kept. */
function drive(speedAt: (t: number) => number, seconds: number): { most: number; left: SpeedSample[] } {
  const samples: SpeedSample[] = [];
  let most = 0;
  for (let i = 0; i < seconds * 20; i++) {
    samples.push({ t: i / 20, kmh: speedAt(i / 20) });
    if (i % 14 === 0) samples.splice(0, spentSamples(samples));
    most = Math.max(most, samples.length);
  }
  return { most, left: samples };
}

describe("spentSamples", () => {
  it("keeps the readings bounded over an hour, standing or driving", () => {
    expect(drive(() => 0, 3600).most).toBeLessThan(250);
    expect(drive(() => 100, 3600).most).toBeLessThan(3700);
    // Town traffic: a stop every minute.
    expect(drive((t) => (t % 60 < 10 ? 0 : 50), 3600).most).toBeLessThan(1500);
  });

  it("keeps an open run from its standing start", () => {
    const { left } = drive((t) => (t < 30 ? 0 : (t - 30) * 2), 70);
    expect(left[0]!.kmh).toBeLessThan(0.5);
    expect(left[0]!.t).toBeGreaterThan(29);
    expect(left[0]!.t).toBeLessThan(30.5);
  });

  it("does not take a single wrong 0 for a stop", () => {
    const { left } = drive((t) => (t < 30 ? 0 : t === 35 ? 0 : 50 + t - 30), 70);
    expect(left[0]!.t).toBeLessThan(30);
  });

  it("has nothing to drop at the start", () => {
    expect(spentSamples([])).toBe(0);
    expect(spentSamples([{ t: 1, kmh: 0 }])).toBe(0);
  });
});

describe("betterRun", () => {
  it("picks like the analysis", () => {
    const none = { ...run(0), found: false };
    expect(betterRun(undefined, run(9), false).seconds).toBe(9);
    expect(betterRun(run(9), none, false).seconds).toBe(9);
    expect(betterRun(run(9), run(8), false).seconds).toBe(8);
    expect(betterRun(run(9), run(8, false), false).seconds).toBe(9);
    expect(betterRun(run(9, false), run(10), false).seconds).toBe(10);
    expect(betterRun(run(3, true, 40), run(4, true, 38), true).distanceMeters).toBe(38);
  });
});
