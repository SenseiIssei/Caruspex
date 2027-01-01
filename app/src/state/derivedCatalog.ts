// Built-in calculated values shown in the live values list and offered to
// boards. The keys are those of BuiltInDerived in crates/caruspex-record
// (BUILTIN_DERIVED_KEY_BASE); the order is the enum order.
import { t } from "../i18n";
import type { BoardValue } from "../pages/board/values";
import { BUILTIN_DERIVED_KEY_BASE, type DerivedRow } from "./derivedValues";
import { lifetimeUnconfirmed } from "./lifetime";

export function derivedRows(): DerivedRow[] {
  const unconfirmed = lifetimeUnconfirmed();
  const estimate = t("caruspex::LivePage", "Nur eine Schätzung. Das Auto kann früher stehen bleiben, als die Zahl sagt, und eine trocken laufende Kraftstoffpumpe geht kaputt. Rechtzeitig tanken.");
  const rows: [string, string, string, string?][] = [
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
    ["DistanceSavedTrips", t("caruspex::LivePage", "Strecke (gespeicherte Fahrten)"), "km"],
    ["FuelUsedSavedTrips", t("caruspex::LivePage", "Kraftstoff (gespeicherte Fahrten)"), "l"],
    ["FuelCostSavedTrips", t("caruspex::LivePage", "Kosten (gespeicherte Fahrten)"), ""],
    ["FuelEconomySavedTrips", t("caruspex::LivePage", "Verbrauch (gespeicherte Fahrten)"), "km/l"],
    ["FuelCostFuelLog", t("caruspex::LivePage", "Kraftstoffkosten (Tankbuch)"), ""],
    ["VehicleLifetimeDistance", t("caruspex::LivePage", "Strecke seit Neuwagen"), "km", unconfirmed],
    ["VehicleLifetimeFuel", t("caruspex::LivePage", "Kraftstoff seit Neuwagen"), "l", unconfirmed],
    ["VehicleLifetimeEconomy", t("caruspex::LivePage", "Verbrauch seit Neuwagen"), "km/l", unconfirmed],
    ["VehicleRecentEconomy", t("caruspex::LivePage", "Verbrauch zuletzt (Fahrzeug)"), "km/l", unconfirmed],
    ["TruckFuelEconomy", t("caruspex::LivePage", "Verbrauch (Lkw-Check)"), "km/l"],
    ["BatteryHealth", t("caruspex::EvPage", "Akkugesundheit"), "%"],
    ["BatteryPower", t("caruspex::LivePage", "Akkuleistung"), "kW"],
    ["BatteryCellSpread", t("caruspex::EvPage", "Zellspreizung"), "V"],
    ["BatteryCharge", t("caruspex::LivePage", "Ladestand des Akkus"), "%"],
    ["BatteryTemperature", t("caruspex::EvPage", "Akkutemperatur"), "°C"],
    ["TripIdleTime", t("caruspex::LivePage", "Leerlaufzeit der Fahrt"), "s"],
    ["TripIdleFuel", t("caruspex::LivePage", "Kraftstoff im Leerlauf"), "l"],
    ["TripIdleFuelRate", t("caruspex::LivePage", "Verbrauch im Leerlauf"), "l/h"],
    ["TripCO2", t("caruspex::LivePage", "CO₂ der Fahrt"), "kg"],
    ["TripCO2PerKm", t("caruspex::LivePage", "CO₂ der Fahrt je km"), "g/km"],
    ["TripAvgSpeed", t("caruspex::TripPage", "Tempo im Schnitt"), "km/h"],
    ["TripMovingAvgSpeed", t("caruspex::LivePage", "Tempo im Schnitt in Fahrt"), "km/h"],
    ["TripMaxSpeed", t("caruspex::TripPage", "Höchsttempo"), "km/h"],
    ["FuelBelowEmpty", t("caruspex::LivePage", "Verbraucht unter leer"), "l", estimate],
    ["FuelBelowEmptyPercent", t("caruspex::LivePage", "Verbraucht unter leer, Anteil am Tank"), "%", estimate],
    ["DistanceBelowEmpty", t("caruspex::LivePage", "Strecke unter leer"), "km", estimate],
    ["FuelReserveBelowEmpty", t("caruspex::LivePage", "Reserve unter leer"), "l", estimate],
    ["FuelReserveRemainingBelowEmpty", t("caruspex::LivePage", "Reserve unter leer, Rest"), "l", estimate],
    ["DistanceReserveRemainingBelowEmpty", t("caruspex::LivePage", "Reichweite unter leer"), "km", estimate],
  ];
  return rows.map(([name, label, unit, note], i) => ({ key: BUILTIN_DERIVED_KEY_BASE + i, name, label, unit, note }));
}

export function derivedBoardValues(): BoardValue[] {
  const group = t("caruspex::LivePage", "Berechnete Werte");
  return derivedRows().map((r) => ({ ref: "pid:" + r.key, key: r.key, name: r.label, unit: r.unit, group, note: r.note }));
}
