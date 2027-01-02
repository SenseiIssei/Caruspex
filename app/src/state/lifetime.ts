// Distance, fuel and run time since the car was new, as the car itself has
// counted them (the "lifetime" event). Kept for the trip computer and the
// report until another car is connected.
import { on, type LifetimeRow } from "../api";
import { translator } from "../i18n";
import { createStore } from "../lib/store";
import { consumptionText, quantity } from "../lib/units";

export const lifetimeStore = createStore<{ row: LifetimeRow | null; asked: boolean }>({ row: null, asked: false });
on("car_switched", () => lifetimeStore.set({ row: null, asked: false }));

const tr = translator("caruspex::Lifetime");

export const lifetimeTitle = () => tr("Seit Neuwagen");

export const lifetimeUnconfirmed = () =>
  tr("Strecke und Kraftstoff sind unbestätigt: Der Aufbau dieser Antwort ist bisher nur an einem Auto nachgeprüft. Mit Tacho und Bordcomputer vergleichen.");

// Only a car that counts distance or fuel has something unconfirmed.
export const lifetimeNeedsNote = (row: LifetimeRow) => !row.confirmed && (row.distanceKm >= 0 || row.fuelLitres >= 0);

// Name and value of everything the car gave, for tables.
export function lifetimeFacts(row: LifetimeRow): [string, string][] {
  const facts: [string, number, (value: number) => string][] = [
    [tr("Strecke"), row.distanceKm, (v) => quantity(v, "km")],
    [tr("Kraftstoff"), row.fuelLitres, (v) => quantity(v, "l")],
    [tr("Verbrauch im Schnitt"), row.consumption, (v) => consumptionText(v)],
    [tr("Verbrauch zuletzt"), row.recentConsumption, (v) => consumptionText(v)],
    [tr("Motorlaufzeit"), row.engineHours, (v) => quantity(v, "h")],
    [tr("Durchschnittstempo"), row.averageSpeed, (v) => quantity(v, "km/h")],
  ];
  return facts.filter(([, value]) => value >= 0).map(([name, value, text]) => [name, text(value)]);
}
