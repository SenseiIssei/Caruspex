// Distance, fuel and run time since the car was new, as the car itself has
// counted them (the "lifetime" event). Kept for the trip computer and the
// report until another car is connected.
import type { LifetimeRow } from "../api";
import { localeNumber, translator } from "../i18n";
import { createStore } from "../lib/store";

export const lifetimeStore = createStore<{ row: LifetimeRow | null; asked: boolean }>({ row: null, asked: false });

const tr = translator("caruspex::Lifetime");

export const lifetimeTitle = () => tr("Seit Neuwagen");

export const lifetimeUnconfirmed = () =>
  tr("Strecke und Kraftstoff sind unbestätigt: Der Aufbau dieser Antwort ist bisher nur an einem Auto nachgeprüft. Mit Tacho und Bordcomputer vergleichen.");

// Only a car that counts distance or fuel has something unconfirmed.
export const lifetimeNeedsNote = (row: LifetimeRow) => !row.confirmed && (row.distanceKm >= 0 || row.fuelLitres >= 0);

// Name and value of everything the car gave, for tables.
export function lifetimeFacts(row: LifetimeRow): [string, string][] {
  const facts: [string, number, number, string][] = [
    [tr("Strecke"), row.distanceKm, 0, "km"],
    [tr("Kraftstoff"), row.fuelLitres, 0, "l"],
    [tr("Verbrauch im Schnitt"), row.consumption, 1, "l/100 km"],
    [tr("Verbrauch zuletzt"), row.recentConsumption, 1, "l/100 km"],
    [tr("Motorlaufzeit"), row.engineHours, 0, "h"],
    [tr("Durchschnittstempo"), row.averageSpeed, 0, "km/h"],
  ];
  return facts.filter(([, value]) => value >= 0).map(([name, value, digits, unit]) => [name, `${localeNumber(value, digits)} ${unit}`]);
}
