// Built-in calculated values of fuel economy, remaining fuel and distance to
// empty, shown in the live values list and offered to boards like any other
// value. The keys are those of BuiltInDerived in crates/caruspex-record
// (BUILTIN_DERIVED_KEY_BASE); the order is the enum order.
import { t } from "../i18n";
import type { BoardValue } from "../pages/board/values";

export const BUILTIN_DERIVED_KEY_BASE = 0x60000000;
export const FUEL_ECONOMY_TIME_WINDOW_KEY = BUILTIN_DERIVED_KEY_BASE + 9;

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
}

export const isDerivedKey = (key: number): boolean => key >= BUILTIN_DERIVED_KEY_BASE && key < BUILTIN_DERIVED_KEY_BASE + 25;

const SPEED = [0x0d];
const RATE = [0x5e, 0x10, 0x0b, 0x9d];
const LEVEL = [0x2f];

/** Whether a car with these PIDs can have this calculated value at all. Price
 *  and fuel log come from the garage, not from the car. */
export function carCanHave(key: number, has: ReadonlySet<number>): boolean {
  const at = key - BUILTIN_DERIVED_KEY_BASE;
  const needs =
    at === 16 || at === 19 ? [[]] : at >= 1 && at <= 3 ? [SPEED] : at === 0 || (at >= 4 && at <= 6) || at === 20 ? [RATE] : at === 23 ? [LEVEL] : at === 24 ? [SPEED, RATE, LEVEL] : [SPEED, RATE];
  return needs.every((any) => any.some((pid) => has.has(pid)));
}

export function derivedRows(): DerivedRow[] {
  const rows: [string, string, string][] = [
    ["FuelRate", t("caruspex::LivePage", "Kraftstoffdurchfluss"), "l/h"],
    ["DistanceTrip", t("caruspex::LivePage", "Strecke der Fahrt"), "km"],
    ["DistanceSinceReset", t("caruspex::LivePage", "Strecke seit dem Zurücksetzen"), "km"],
    ["DistanceAllTime", t("caruspex::LivePage", "Strecke insgesamt"), "km"],
    ["FuelUsedTrip", t("caruspex::LivePage", "Kraftstoff der Fahrt"), "l"],
    ["FuelUsedSinceReset", t("caruspex::LivePage", "Kraftstoff seit dem Zurücksetzen"), "l"],
    ["FuelUsedAllTime", t("caruspex::LivePage", "Kraftstoff insgesamt"), "l"],
    ["FuelEconomyInstantCalculated", t("caruspex::LivePage", "Berechneter Momentanverbrauch"), "km/l"],
    ["FuelEconomyRecentTime", t("caruspex::LivePage", "Verbrauch der letzten Sekunden"), "km/l"],
    ["FuelEconomyTimeWindow", t("caruspex::LivePage", "Verbrauch im Zeitfenster"), "km/l"],
    ["FuelEconomyRecentDistance", t("caruspex::LivePage", "Verbrauch der letzten Strecke"), "km/l"],
    ["FuelEconomyRecentFuel", t("caruspex::LivePage", "Verbrauch des letzten Kraftstoffs"), "km/l"],
    ["FuelEconomyRecent", t("caruspex::LivePage", "Verbrauch zuletzt"), "km/l"],
    ["FuelEconomyTrip", t("caruspex::LivePage", "Verbrauch der Fahrt"), "km/l"],
    ["FuelEconomySinceReset", t("caruspex::LivePage", "Verbrauch seit dem Zurücksetzen"), "km/l"],
    ["FuelEconomyAllTime", t("caruspex::LivePage", "Verbrauch insgesamt"), "km/l"],
    ["FuelEconomyFuelLog", t("caruspex::LivePage", "Verbrauch laut Tankbuch"), "km/l"],
    ["FuelEconomyInstant", t("caruspex::LivePage", "Momentanverbrauch"), "km/l"],
    ["FuelEconomy", t("caruspex::LivePage", "Durchschnittsverbrauch"), "km/l"],
    ["FuelPrice", t("caruspex::LivePage", "Kraftstoffpreis"), "/l"],
    ["TripFuelCost", t("caruspex::LivePage", "Kraftstoffkosten der Fahrt"), ""],
    ["FuelCostPerKmInstant", t("caruspex::LivePage", "Kraftstoffkosten je Strecke"), "/km"],
    ["TripFuelCostPerKm", t("caruspex::LivePage", "Kraftstoffkosten der Fahrt je Strecke"), "/km"],
    ["FuelRemaining", t("caruspex::LivePage", "Restkraftstoff"), "l"],
    ["DistanceToEmpty", t("caruspex::LivePage", "Reichweite"), "km"],
  ];
  return rows.map(([name, label, unit], i) => ({ key: BUILTIN_DERIVED_KEY_BASE + i, name, label, unit }));
}

export function derivedBoardValues(): BoardValue[] {
  const group = t("caruspex::LivePage", "Berechnete Werte");
  return derivedRows().map((r) => ({ ref: `pid:${r.key}`, key: r.key, name: r.label, unit: r.unit, group }));
}
