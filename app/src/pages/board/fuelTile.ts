// The optional fuel tile "Fuel level with below empty" (#542). It sits next
// to the normal fuel level tile, which stays as it is.
import type { GarageCar, LiveRow } from "../../api";
import { carValue } from "../../state/carAccess";

export const COMBINED_FUEL_REF = "tile:fuel-below-empty";
export const FUEL_LEVEL_PID = 0x2f;

export type CombinedFuelState =
  | { kind: "below-empty"; row: LiveRow }
  | { kind: "above-stops"; top: number }
  | { kind: "below-reliable"; row: LiveRow }
  | { kind: "normal"; row: LiveRow | undefined };

function numberOf(row: LiveRow | undefined): number | undefined {
  return row && !row.text && Number.isFinite(row.value) ? row.value : undefined;
}

function limitOf(value: unknown): number | undefined {
  return typeof value === "number" && value >= 0 && value < 100 ? value : undefined;
}

/** Compares the shown fuel level with the limits stored in the Garage of the
 *  car, in the same percent. Below empty (val{FuelBelowEmptyPercent} below 0)
 *  always wins and also shows when the fuel level read fails. A limit that is
 *  not set or not valid leaves its state out. */
export function evalCombinedFuelState(
  levelRow: LiveRow | undefined,
  belowPctRow: LiveRow | undefined,
  car: GarageCar | undefined,
): CombinedFuelState {
  const below = numberOf(belowPctRow);
  if (belowPctRow && below !== undefined && below < 0) {
    return { kind: "below-empty", row: belowPctRow };
  }
  const level = numberOf(levelRow);
  if (levelRow && level !== undefined && car) {
    const stops = limitOf(carValue("FuelGaugeStopsAt", car));
    if (stops !== undefined && level >= stops) {
      return { kind: "above-stops", top: stops };
    }
    const from = limitOf(carValue("FuelReliableFrom", car));
    if (from !== undefined && level < from) {
      return { kind: "below-reliable", row: levelRow };
    }
  }
  return { kind: "normal", row: levelRow };
}
