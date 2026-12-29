// Distance and fuel are only counted while values come in.
import { expect, it } from "vitest";
import { areaBetween } from "./readingTime";

it("counts between readings, but not over a pause", () => {
  // 100 km/h for half a second, in km/h times seconds.
  expect(areaBetween(100, 0, 100, 500)).toBeCloseTo(50);
  expect(areaBetween(0, 1000, 100, 2000)).toBeCloseTo(50);
  // Measuring stopped for ten minutes.
  expect(areaBetween(100, 1000, 100, 601_000)).toBe(0);
  // Nothing before the first reading.
  expect(areaBetween(0, -1, 100, 200)).toBe(0);
});
