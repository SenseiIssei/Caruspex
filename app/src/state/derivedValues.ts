// Key constants and helpers for BuiltInDerived in crates/caruspex-record
// (BUILTIN_DERIVED_KEY_BASE). The full row catalog lives in derivedCatalog.ts
// so it loads lazily instead of growing the entry chunk.

export const BUILTIN_DERIVED_KEY_BASE = 0x60000000;
export const FUEL_ECONOMY_TIME_WINDOW_KEY = BUILTIN_DERIVED_KEY_BASE + 9;
export const DERIVED_VALUE_COUNT = 54;
export const DISTANCE_TO_EMPTY_KEY = BUILTIN_DERIVED_KEY_BASE + 24;
export const FUEL_BELOW_EMPTY_KEY = BUILTIN_DERIVED_KEY_BASE + 48;
export const FUEL_BELOW_EMPTY_PERCENT_KEY = BUILTIN_DERIVED_KEY_BASE + 49;
export const DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY = BUILTIN_DERIVED_KEY_BASE + 53;

export const BATTERY_HEALTH_KEY = BUILTIN_DERIVED_KEY_BASE + 35;
export const BATTERY_POWER_KEY = BUILTIN_DERIVED_KEY_BASE + 36;
export const BATTERY_CELL_SPREAD_KEY = BUILTIN_DERIVED_KEY_BASE + 37;
export const BATTERY_CHARGE_KEY = BUILTIN_DERIVED_KEY_BASE + 38;
export const BATTERY_TEMPERATURE_KEY = BUILTIN_DERIVED_KEY_BASE + 39;

export function kmPerLToLitresPer100Km(kmPerL: number | null): number | null {
  if (kmPerL === null || !Number.isFinite(kmPerL) || kmPerL <= 0) return null;
  const l100 = 100 / kmPerL;
  return Number.isFinite(l100) ? l100 : null;
}

export interface DerivedRow {
  key: number;
  // The name inside val{...}.
  name: string;
  label: string;
  unit: string;
  note?: string;
}

export const isDerivedKey = (key: number): boolean =>
  key >= BUILTIN_DERIVED_KEY_BASE && key < BUILTIN_DERIVED_KEY_BASE + DERIVED_VALUE_COUNT;

const SPEED = [0x0d];
const RATE = [0x5e, 0x10, 0x0b, 0x9d];
const LEVEL = [0x2f];

/** Whether a car with these PIDs can have this calculated value at all. Price
 *  and fuel log come from the garage, not from the car. */
export function carCanHave(key: number, has: ReadonlySet<number>): boolean {
  const at = key - BUILTIN_DERIVED_KEY_BASE;
  // Saved trips, lifetime, truck check, battery page, trip: read elsewhere.
  // Below empty: only for who wants to know, and nothing to read above it.
  if (at > 24) return false;
  const needs =
    at === 16 || at === 19 ? [[]] : at >= 1 && at <= 3 ? [SPEED] : at === 0 || (at >= 4 && at <= 6) || at === 20 ? [RATE] : at === 23 ? [LEVEL] : at === 24 ? [SPEED, RATE, LEVEL] : [SPEED, RATE];
  return needs.every((any) => any.some((pid) => has.has(pid)));
}
