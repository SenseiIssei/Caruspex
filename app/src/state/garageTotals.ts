// Shared Garage saved-trip and fuel-log totals for the Garage tabs, reports,
// and built-in derived values (val{DistanceSavedTrips}, val{FuelUsedSavedTrips},
// val{FuelCostSavedTrips}, val{FuelEconomySavedTrips}, val{FuelCostFuelLog}).
import type { GarageCar, GarageFuel, GarageTrip } from "../api";
import { carValue } from "./carAccess";

export interface SavedTripTotals {
  distanceKm: number;
  fuelLitres: number;
  cost: number;
  /** Economy in km/l once distance exceeds 1 km and fuel is positive. */
  economyKmPerL: number | undefined;
}

export function savedTripTotalsOf(trips: readonly GarageTrip[]): SavedTripTotals {
  let distanceKm = 0;
  let fuelLitres = 0;
  let cost = 0;
  for (const trip of trips) {
    distanceKm += trip.distanceKm;
    fuelLitres += trip.fuelLitres;
    cost += trip.cost;
  }
  const economyKmPerL = distanceKm > 1 && fuelLitres > 0 ? distanceKm / fuelLitres : undefined;
  return { distanceKm, fuelLitres, cost, economyKmPerL };
}

export function savedTripTotals(car: GarageCar): SavedTripTotals {
  return savedTripTotalsOf(carValue("Trips", car));
}

export function fuelLogCostOf(fuel: readonly GarageFuel[]): number {
  let total = 0;
  for (const f of fuel) {
    if (f.litres > 0 && f.pricePerLitre > 0) total += f.litres * f.pricePerLitre;
  }
  return total;
}

export function fuelLogCost(car: GarageCar): number {
  return fuelLogCostOf(carValue("FuelLog", car));
}

/** Built-in derived values calculated from the active car's Garage records. */
export function carDerivedValues(car: GarageCar): Record<string, number> {
  const out: Record<string, number> = {};
  const put = (name: string, value: number | undefined): void => {
    if (value !== undefined && Number.isFinite(value)) out[name] = value;
  };
  const trips = savedTripTotals(car);
  put("DistanceSavedTrips", trips.distanceKm);
  put("FuelUsedSavedTrips", trips.fuelLitres);
  put("FuelCostSavedTrips", trips.cost);
  put("FuelEconomySavedTrips", trips.economyKmPerL);
  put("FuelCostFuelLog", fuelLogCost(car));
  return out;
}
