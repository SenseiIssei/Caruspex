// Key constants and helpers for BuiltInDerived in crates/caruspex-record
// (BUILTIN_DERIVED_KEY_BASE). The full row catalog lives in derivedCatalog.ts
// so it loads lazily instead of growing the entry chunk.

export const BUILTIN_DERIVED_KEY_BASE = 0x60000000;
export const FUEL_ECONOMY_TIME_WINDOW_KEY = BUILTIN_DERIVED_KEY_BASE + 9;
export const DERIVED_VALUE_COUNT = 35;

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
