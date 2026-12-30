// Key constants and helpers for BuiltInDerived in crates/caruspex-record
// (BUILTIN_DERIVED_KEY_BASE). The full row catalog lives in derivedCatalog.ts
// so it loads lazily instead of growing the entry chunk.

export const BUILTIN_DERIVED_KEY_BASE = 0x60000000;
export const FUEL_ECONOMY_TIME_WINDOW_KEY = BUILTIN_DERIVED_KEY_BASE + 9;
export const DERIVED_VALUE_COUNT = 40;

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
