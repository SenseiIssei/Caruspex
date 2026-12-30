import { describe, expect, it } from "vitest";
import { carDerivedValues, fuelLogCostOf, savedTripTotalsOf } from "./garageTotals";
import { BUILTIN_DERIVED_KEY_BASE, isDerivedKey } from "./derivedValues";
import { derivedRows } from "./derivedCatalog";
import type { GarageCar } from "../api";

describe("garage totals derived values", () => {
  it("computes saved trip totals, economy threshold, and fuel log cost", () => {
    const empty = savedTripTotalsOf([]);
    expect(empty).toEqual({ distanceKm: 0, fuelLitres: 0, cost: 0, economyKmPerL: undefined });
    const short = savedTripTotalsOf([{ start: "", end: "", distanceKm: 0.8, fuelLitres: 0.1, cost: 0.2, averageL100: 12.5, maxSpeedKmh: 50, co2Kg: 0.2, ecoScore: 80 }]);
    expect(short.economyKmPerL).toBeUndefined();
    const full = savedTripTotalsOf([
      { start: "", end: "", distanceKm: 60, fuelLitres: 5, cost: 9, averageL100: 8.3, maxSpeedKmh: 100, co2Kg: 12, ecoScore: 80 },
      { start: "", end: "", distanceKm: 40, fuelLitres: 3, cost: 5, averageL100: 7.5, maxSpeedKmh: 90, co2Kg: 7, ecoScore: 85 },
    ]);
    expect(full).toEqual({ distanceKm: 100, fuelLitres: 8, cost: 14, economyKmPerL: 12.5 });
    expect(fuelLogCostOf([
      { date: "", odometerKm: 1000, litres: 40, pricePerLitre: 1.8, full: true },
      { date: "", odometerKm: 1500, litres: 30, pricePerLitre: 0, full: true },
    ])).toBeCloseTo(72);
    const car = {
      trips: [{ start: "", end: "", distanceKm: 100, fuelLitres: 8, cost: 14, averageL100: 8.0, maxSpeedKmh: 100, co2Kg: 19, ecoScore: 80 }],
      fuel: [{ date: "", odometerKm: 1000, litres: 40, pricePerLitre: 1.8, full: true }],
    } as unknown as GarageCar;
    expect(carDerivedValues(car)).toEqual({
      DistanceSavedTrips: 100,
      FuelUsedSavedTrips: 8,
      FuelCostSavedTrips: 14,
      FuelEconomySavedTrips: 12.5,
      FuelCostFuelLog: 72,
    });
  });

  it("lists the 5 garage totals in derivedRows with keys +25..+29", () => {
    const rows = derivedRows().slice(25, 30);
    expect(rows.map((r) => r.name)).toEqual(["DistanceSavedTrips", "FuelUsedSavedTrips", "FuelCostSavedTrips", "FuelEconomySavedTrips", "FuelCostFuelLog"]);
    expect(rows.map((r) => r.key)).toEqual([25, 26, 27, 28, 29].map((i) => BUILTIN_DERIVED_KEY_BASE + i));
    for (const r of rows) expect(isDerivedKey(r.key)).toBe(true);
  });
});
