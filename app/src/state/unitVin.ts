// The VIN of a car whose engine tells none, read from another control unit
// during the scan (issue 427). Loaded when a scan finds one, not at start.
import type { GarageCar } from "../api/types";
import { toast } from "../components/Toast";
import { translator } from "../i18n";
import { isShortVin } from "../lib/vin";
import { changeCar, findCar, garageStore, setManualVin } from "./garage";
import { identifySaved, session, type UnitVin } from "./session";

const tr = translator("caruspex::DashboardPage");

type Told = Pick<UnitVin, "vin" | "unit" | "conflict">;
// Why the garage did not take it: the name of the car that has it already, or
// that this car has another one.
type Garage = { name: string } | "other" | undefined;

function unitVinText({ vin, unit, conflict }: Told, garage?: Garage): string {
  if (conflict) return tr("Zwei Steuergeräte nennen verschiedene Fahrgestellnummern. Caruspex übernimmt keine davon.");
  const text = tr("Fahrgestellnummer %1, gelesen aus: %2. Der Motor nennt keine.", vin, unit);
  if (!garage) return text;
  if (garage === "other") return `${text} ${tr("In der Garage steht bei diesem Auto eine andere. Sie bleibt dort.")}`;
  return `${text} ${tr("In der Garage steht sie schon bei: %1. Dort ändert sich nichts.", garage.name)}`;
}

// Stores the VIN a control unit told, for a car whose engine tells none. The
// unit can come from another car: it takes no VIN away, and none twice.
// Returns why nothing was stored: the car it stands at already, or "other"
// when this one has another VIN.
function setUnitVin(id: string, vin: string, unit: string): GarageCar | "other" | null {
  // The one of a shared recording names no car.
  if (isShortVin(vin)) return null;
  const mine = findCar(id);
  if (!mine || mine.vin.toUpperCase() === vin) return null;
  if (mine.vin) return "other";
  const taken = garageStore.get().cars.find((c) => c.vin.toUpperCase() === vin);
  if (taken) return taken;
  changeCar(id, (car) => ({ ...car, vin, vinSource: "manual", vinUnit: unit }));
  return null;
}

// told: what the scan just found; without it the owner has chosen the car of
// the garage after the scan.
export async function takeUnitVin(told: Told | null = session.get().unitVin): Promise<void> {
  const { connected, vin, carId, unitVin, identity } = session.get();
  if (!told || !connected || vin) return;
  const car = findCar(carId);
  let garage: Garage;
  if (told.conflict) {
    // What an earlier scan took is in doubt now.
    if (car?.vinUnit) setManualVin(carId, "");
  } else if (car) {
    const why = setUnitVin(carId, told.vin, told.unit);
    garage = why === "other" ? why : why ? { name: why.name || why.vin } : undefined;
  }
  const now: UnitVin = { vin: told.vin, unit: told.unit, conflict: told.conflict, text: unitVinText(told, garage) };
  session.set({ unitVin: now });
  if (!unitVin || unitVin.vin !== now.vin) toast(now.text, told.conflict ? "warning" : "info", 9000);
  if (now.vin && !identity?.known) await identifySaved(carId, now.vin);
}
