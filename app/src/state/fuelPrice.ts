// What a litre of the fuel in the tank cost, from the fuel log of the car. A
// fill does not empty the tank first: what was left keeps its old price, so
// after filling up in a dear place the tank holds a mixture of both.
import type { GarageCar, GarageFuel } from "../api";
import { carValue } from "./carAccess";

export interface TankPrice {
  /** Price of a litre in the tank. */
  perLitre: number;
  /** What was left before the last fill is counted in. */
  mixed: boolean;
}

/**
 * Goes through the log from the oldest fill. How much was left before a fill
 * is known in two ways:
 * - after a full fill, the tank size less the litres filled;
 * - after a partial one, what the tank held after the fill before, less what
 *   the car used since then by its odometer and its consumption.
 * Without either, the tank counts as filled with the new fuel alone.
 * undefined when no fill of the log has a price.
 */
export function tankPriceOf(
  fuel: readonly GarageFuel[],
  tankLitres: number | undefined,
  litresPer100Km: number | undefined,
): TankPrice | undefined {
  const tank = tankLitres !== undefined && tankLitres > 0 ? tankLitres : undefined;
  let price: TankPrice | undefined;
  // What the tank held after the fill before this one.
  let held: number | undefined;
  let heldAtKm = -1;
  for (const f of fuel) {
    if (!(f.litres > 0)) continue;
    let left: number | undefined;
    if (f.full && tank !== undefined) left = Math.max(0, tank - f.litres);
    else if (held !== undefined && heldAtKm >= 0 && f.odometerKm >= heldAtKm && litresPer100Km !== undefined && litresPer100Km > 0) {
      left = Math.max(0, held - ((f.odometerKm - heldAtKm) * litresPer100Km) / 100);
      if (tank !== undefined) left = Math.min(left, Math.max(0, tank - f.litres));
    }
    // A fill without a price says nothing about the cost: the last one stays.
    if (f.pricePerLitre > 0) {
      price =
        price && left !== undefined && left > 0
          ? { perLitre: (left * price.perLitre + f.litres * f.pricePerLitre) / (left + f.litres), mixed: true }
          : { perLitre: f.pricePerLitre, mixed: false };
    }
    held = left === undefined ? undefined : left + f.litres;
    heldAtKm = f.odometerKm;
  }
  return price;
}

/** The price of the fuel in the tank of this car, from its fuel log. */
export function tankPrice(car: GarageCar | undefined): TankPrice | undefined {
  if (!car) return undefined;
  return tankPriceOf(carValue("FuelLog", car), carValue("TankCapacity", car), carValue("FuelLogConsumption", car));
}

/** A price of the trip computer, and the car whose fuel log it is from. */
export interface TripPrice {
  perLitre: number;
  /** Empty for the price typed on the trip page. */
  logOf: string;
}

/**
 * What another price means for a trip that is open. undefined: nothing.
 * fromNow: filled up on the way, the fuel used so far keeps its price.
 * Anything else puts right a price that was wrong from the start.
 */
export function openTripPrice(counted: TripPrice, now: TripPrice, carId: string): { fromNow: boolean } | undefined {
  // While a broken off trip waits for its car there is no log to go by.
  if (!carId || counted.perLitre === now.perLitre) return undefined;
  return { fromNow: now.logOf !== "" && counted.logOf === now.logOf };
}

/** What the last fill with a price cost, to start the next entry from. */
export function lastFillPrice(car: GarageCar | undefined): number | undefined {
  return car ? carValue("FuelLog", car).filter((f) => f.pricePerLitre > 0).at(-1)?.pricePerLitre : undefined;
}
