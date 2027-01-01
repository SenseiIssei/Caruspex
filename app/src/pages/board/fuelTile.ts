// Helpers for the combined fuel tile (normal [012F] + below-empty + calibration
// trusted range) and the DTE tile's below-empty reserve mode (issue #542).
import type { CalibrationCurveConfig, GarageFuelSource, LiveRow } from "../../api";
import {
  DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY,
  DISTANCE_TO_EMPTY_KEY,
  FUEL_BELOW_EMPTY_KEY,
  FUEL_BELOW_EMPTY_PERCENT_KEY,
} from "../../state/derivedValues";

export const COMBINED_FUEL_REF = "tile:fuel-below-empty";
export const FUEL_LEVEL_PID = 0x2f;

/** A trusted range `[min, max]` in the x units of the fuel-level sensor. */
export interface FuelTrustedRange {
  range: readonly [number, number];
}

/** The trusted range of a curve, in the sensor's x units: the value after the
 *  PID's own formula and chain, before the calibration curve. No conversion.
 *  Null when the curve has no trusted range: then everything is trusted. */
export function trustedRangeOf(config: CalibrationCurveConfig): FuelTrustedRange | null {
  const range = config.trustedRange;
  if (!range || range.length !== 2) return null;
  const [tmin, tmax] = range;
  if (!Number.isFinite(tmin) || !Number.isFinite(tmax) || tmin >= tmax) return null;
  return { range: [tmin, tmax] };
}

/** Finds the trusted range of the active fuel-level calibration curve. */
export function findFuelTrustedRange(
  curves: readonly CalibrationCurveConfig[],
  fuelSource?: GarageFuelSource,
): FuelTrustedRange | null {
  const wantedReq = (fuelSource && !fuelSource.standard && fuelSource.request ? fuelSource.request : "012F")
    .trim()
    .toUpperCase();
  const match =
    curves.find((c) => c.x.request.trim().toUpperCase() === wantedReq && c.trustedRange) ??
    curves.find((c) => c.name === "fuel_level" && c.trustedRange);
  return match ? trustedRangeOf(match) : null;
}

/** The value the calibration collector receives for a live row: the value
 *  before the calibration curve when the row carries it, else the shown value. */
export function beforeCurve(row: LiveRow): number {
  return row.uncalibrated !== undefined && Number.isFinite(row.uncalibrated) ? row.uncalibrated : row.value;
}

export type CombinedFuelState =
  | { kind: "below-empty"; row: LiveRow }
  | { kind: "above-trusted"; top: number | null; unit: string }
  | { kind: "below-trusted"; row: LiveRow }
  | { kind: "normal"; row: LiveRow | undefined };

/** Decides what the combined fuel tile shows.
 *  Precedence: red below-empty (< 0) always wins over yellow below-trusted.
 *  The trusted range is compared with the fuel level before the calibration
 *  curve, in the sensor's x units. Without a trusted range everything is
 *  trusted, except below 0. */
export function evalCombinedFuelState(
  levelRow: LiveRow | undefined,
  belowPctRow: LiveRow | undefined,
  trusted?: FuelTrustedRange | null,
): CombinedFuelState {
  if (belowPctRow && !belowPctRow.text && Number.isFinite(belowPctRow.value) && belowPctRow.value < 0) {
    return { kind: "below-empty", row: belowPctRow };
  }
  if (trusted && levelRow && !levelRow.text) {
    const x = beforeCurve(levelRow);
    if (Number.isFinite(x)) {
      const [lo, hi] = trusted.range;
      if (x > hi) {
        // The worker puts the top through the same curve and chain stages as
        // the reading and sends it in the unit of the row.
        const top = levelRow.trustedTop;
        return {
          kind: "above-trusted",
          top: top !== undefined && Number.isFinite(top) ? top : null,
          unit: levelRow.unit,
        };
      }
      if (x < lo) return { kind: "below-trusted", row: levelRow };
    }
  }
  return { kind: "normal", row: levelRow };
}

export const BELOW_EMPTY_EXTRA_KEYS = {
  combinedFuel: [FUEL_BELOW_EMPTY_PERCENT_KEY],
  dte: [FUEL_BELOW_EMPTY_KEY, DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY],
  dteKey: DISTANCE_TO_EMPTY_KEY,
} as const;
