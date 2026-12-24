// Which age band a car is in, and how its numbers are written.
import { expect, it, vi } from "vitest";

vi.mock("../api", async (original) => ({
  ...(await original<object>()),
  call: () => Promise.resolve(null),
  on: () => () => undefined,
}));

const { bandName, bandOfYear, percent } = await import("./defects");
const { setUnits } = await import("../lib/units");

const band = (from: number, end: number | null, mileage = false) => ({ mileage, from, end, tests: 900, failed: 20, failedAverage: 25, defects: [] });
const young = band(3, 5);
const older = band(9, 11);
const bands = [young, older, band(0, 50, true)];

it("takes the band of the age today", () => {
  expect(bandOfYear(bands, 2022, 2026)).toBe(young);
  expect(bandOfYear(bands, 2016, 2026)).toBe(older);
});

it("takes the nearest band when the age has none", () => {
  // Before the first test, in a gap, older than all.
  expect(bandOfYear(bands, 2026, 2026)).toBe(young);
  expect(bandOfYear(bands, 2018, 2026)).toBe(older);
  expect(bandOfYear(bands, 1998, 2026)).toBe(older);
  expect(bandOfYear([band(0, 50, true)], 2020, 2026)).toBeNull();
});

it("names a band with its last year, not the first year above it", () => {
  expect(bandName(young)).toContain("4");
  expect(bandName(young)).not.toContain("5");
  expect(bandName(band(250, null, true))).toMatch(/250.000/);
});

it("names the mileage in the unit of the user", () => {
  expect(bandName(band(50, 100, true))).toMatch(/50.000 .*100.000 km$/);
  setUnits({ units: "uk" });
  expect(bandName(band(50, 100, true))).toMatch(/31.000 .*62.000 mi$/);
  setUnits({ units: "metric" });
});

it("writes one decimal below ten percent only", () => {
  expect(percent(1.4)).toMatch(/1[.,]4/);
  expect(percent(31.4)).toMatch(/^31\s?%/);
});
