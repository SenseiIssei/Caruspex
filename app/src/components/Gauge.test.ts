import { describe, expect, it } from "vitest";
import { gaugeFraction, gaugeTarget } from "./Gauge";

describe("round gauge", () => {
  it("tells a value past the end of the scale as it is", () => {
    // The 27.8 V of a truck on a scale from 8 to 16 V.
    expect(gaugeTarget(27.8, 8)).toBe(27.8);
    expect(gaugeTarget(-3, 0)).toBe(-3);
  });

  it("ends the arc at the end of the scale", () => {
    expect(gaugeFraction(27.8, 8, 16)).toBe(1);
    expect(gaugeFraction(-3, 0, 100)).toBe(0);
    expect(gaugeFraction(12, 8, 16)).toBe(0.5);
  });

  it("rests at the start while nothing is measured", () => {
    expect(gaugeTarget(null, 8)).toBe(8);
    expect(gaugeTarget(Number.NaN, 8)).toBe(8);
  });
});
