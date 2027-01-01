// The optional fuel tile "Fuel level with below empty" (issue #542, PR #707).
// It sits next to the normal fuel level tile, which stays as it is.
//
// Terms:
// - Fuel sender points: the per-vehicle Garage values
//   `fuel_gauge_stops_at_percent:012F` ("the gauge stops at") and
//   `fuel_reliable_from_percent:012F` ("reliable from"), in the value the
//   fuel sensor reports before any calibration curve.
// - Forwarded points: the worker puts the fuel sender points forward through
//   the fuel curve and the chain stages after it, the same way the fuel level
//   is worked out, and puts them on the fuel level row [012F] as
//   `fuelGaugeStopsAtShown` and `fuelReliableFromShown`, in the unit of that
//   row. Without a curve they are the Garage values themselves. A point that
//   is not set, or cannot be worked out without live readings, is absent.
// - Below empty: val{FuelBelowEmptyPercent} is below 0, that is, fuel was
//   counted after the level reached the empty reading.
import type { LiveRow } from "../../api";
import { FUEL_BELOW_EMPTY_PERCENT_KEY } from "../../state/derivedValues";

export const COMBINED_FUEL_REF = "tile:fuel-below-empty";
export const FUEL_LEVEL_PID = 0x2f;

export type CombinedFuelState =
  | { kind: "below-empty"; row: LiveRow }
  | { kind: "above-stops"; top: number; unit: string }
  | { kind: "below-reliable"; row: LiveRow }
  | { kind: "normal"; row: LiveRow | undefined };

function numberOf(row: LiveRow | undefined): number | undefined {
  return row && !row.text && Number.isFinite(row.value) ? row.value : undefined;
}

/** Decides what the optional fuel tile shows.
 *  Precedence: red below empty always wins.
 *  Above the forwarded "gauge stops at" point: "> N", N being that point.
 *  Below the forwarded "reliable from" point (and not below empty): the level
 *  with "?" on yellow.
 *  Otherwise, and without forwarded points, the normal fuel level. When the
 *  fuel level read fails while fuel is counted below empty, the count is
 *  still shown, because it comes from the fuel used, not from the level. */
export function evalCombinedFuelState(
  levelRow: LiveRow | undefined,
  belowPctRow: LiveRow | undefined,
): CombinedFuelState {
  const below = numberOf(belowPctRow);
  if (belowPctRow && below !== undefined && below < 0) {
    return { kind: "below-empty", row: belowPctRow };
  }
  const level = numberOf(levelRow);
  if (levelRow && level !== undefined) {
    const stops = levelRow.fuelGaugeStopsAtShown;
    if (stops !== undefined && Number.isFinite(stops) && level > stops) {
      return { kind: "above-stops", top: stops, unit: levelRow.unit };
    }
    const from = levelRow.fuelReliableFromShown;
    if (from !== undefined && Number.isFinite(from) && level < from) {
      return { kind: "below-reliable", row: levelRow };
    }
  }
  return { kind: "normal", row: levelRow };
}

/** Asked for together with the tile, so val{FuelBelowEmptyPercent} is read
 *  and the worker puts the forwarded points on the fuel level row. */
export const BELOW_EMPTY_EXTRA_KEYS = {
  combinedFuel: [FUEL_BELOW_EMPTY_PERCENT_KEY],
} as const;
