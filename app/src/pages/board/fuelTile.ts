// The optional fuel tile "Fuel level with below empty" (#542). It sits next
// to the normal fuel level tile, which stays as it is.
import { useSyncExternalStore } from "react";
import type { GarageCar, LiveRow } from "../../api";
import { activeCar, carValue, subscribeActiveCarChanges } from "../../state/carAccess";

export const COMBINED_FUEL_REF = "tile:fuel-below-empty";
export const FUEL_LEVEL_PID = 0x2f;

export type CombinedFuelState =
  | { kind: "below-empty"; row: LiveRow }
  | { kind: "above-stops"; top: number }
  | { kind: "below-reliable"; row: LiveRow }
  | { kind: "normal"; row: LiveRow | undefined };

export interface FuelLimits {
  readonly stopsAt: number | undefined;
  readonly reliableFrom: number | undefined;
}

function numberOf(row: LiveRow | undefined): number | undefined {
  return row && !row.text && Number.isFinite(row.value) ? row.value : undefined;
}

// Absent, null and anything that is not a valid percentage are unset.
function limitOf(value: unknown): number | undefined {
  return typeof value === "number" && Number.isFinite(value) && value >= 0 && value < 100 ? value : undefined;
}

// Read once from the Garage of the active car, then read again only when that
// car changes in the Garage or another car becomes active.
let cached: FuelLimits | undefined;
let cachedCar: GarageCar | undefined;
const listeners = new Set<() => void>();

function refresh(car: GarageCar | undefined): void {
  cachedCar = car;
  const stopsAt = car ? limitOf(carValue("FuelGaugeStopsAt", car)) : undefined;
  const reliableFrom = car ? limitOf(carValue("FuelReliableFrom", car)) : undefined;
  if (cached && cached.stopsAt === stopsAt && cached.reliableFrom === reliableFrom) return;
  const first = cached === undefined;
  cached = { stopsAt, reliableFrom };
  if (!first) for (const changed of listeners) changed();
}

export function fuelLimits(): FuelLimits {
  if (cached === undefined) {
    subscribeActiveCarChanges(
      () => {
        const car = activeCar();
        if (car !== cachedCar) refresh(car);
      },
      () => refresh(activeCar()),
    );
    refresh(activeCar());
  }
  return cached!;
}

function subscribeLimits(changed: () => void): () => void {
  fuelLimits();
  listeners.add(changed);
  return () => {
    listeners.delete(changed);
  };
}

export function useFuelLimits(): FuelLimits {
  return useSyncExternalStore(subscribeLimits, fuelLimits, fuelLimits);
}

/** Compares the shown fuel level with the limits stored in the Garage of the
 *  car, in the same percent. Below empty (val{FuelBelowEmptyPercent} below 0)
 *  always wins and also shows when the fuel level read fails. A limit that is
 *  not set or not valid leaves its state out. */
export function evalCombinedFuelState(
  levelRow: LiveRow | undefined,
  belowPctRow: LiveRow | undefined,
  limits: FuelLimits,
): CombinedFuelState {
  const below = numberOf(belowPctRow);
  if (belowPctRow && below !== undefined && below < 0) {
    return { kind: "below-empty", row: belowPctRow };
  }
  const level = numberOf(levelRow);
  if (levelRow && level !== undefined) {
    const stops = limits.stopsAt;
    if (stops !== undefined && level >= stops) {
      return { kind: "above-stops", top: stops };
    }
    const from = limits.reliableFrom;
    if (from !== undefined && level < from) {
      return { kind: "below-reliable", row: levelRow };
    }
  }
  return { kind: "normal", row: levelRow };
}
