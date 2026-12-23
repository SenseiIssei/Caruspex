import { expect, test } from "vitest";
import type { LifetimeRow } from "../api";
import { lifetimeFacts, lifetimeNeedsNote } from "./lifetime";

const EMPTY: LifetimeRow = {
  confirmed: false,
  distanceKm: -1,
  fuelLitres: -1,
  consumption: -1,
  recentDistanceKm: -1,
  recentConsumption: -1,
  engineHours: -1,
  averageSpeed: -1,
};

test("only what the car gave is listed", () => {
  expect(lifetimeFacts(EMPTY)).toEqual([]);
  const facts = lifetimeFacts({ ...EMPTY, distanceKm: 48207.4, fuelLitres: 3485.6, consumption: 7.23 });
  expect(facts).toHaveLength(3);
  expect(facts[2]![1]).toContain("7,2 l/100 km");
});

test("the run time alone is not unconfirmed", () => {
  expect(lifetimeNeedsNote({ ...EMPTY, engineHours: 1148 })).toBe(false);
  expect(lifetimeNeedsNote({ ...EMPTY, distanceKm: 48207 })).toBe(true);
  expect(lifetimeNeedsNote({ ...EMPTY, distanceKm: 48207, confirmed: true })).toBe(false);
});
