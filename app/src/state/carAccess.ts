// The one way to read what the Garage stores for a car. carValue("TankCapacity")
// reads the currently active vehicle, the same value as car{TankCapacity} in an
// equation. A Garage page that shows or edits another car of the Garage, and a
// report about a particular car, names that car as the second argument.
import { useSyncExternalStore } from "react";
import type { GarageCar, GarageFuel } from "../api";

export const CAR_FIELDS = {
  Name: "name",
  Description: "description",
  Note: "note",
  TankCapacity: "tankLitres",
  TankSizeSource: "tankSizeSource",
  FuelEmptyReading: "fuel_empty_reading_percent:012F",
  FuelGaugeStopsAt: "fuel_gauge_stops_at_percent:012F",
  FuelReliableFrom: "fuel_reliable_from_percent:012F",
  FuelReserveBelowEmpty: "fuel_reserve_below_empty_litres:012F",
  FuelType: "engineFuel",
  Displacement: "displacementLitres",
  FuelSource: "fuelSource",
  OwnValues: "ownValues",
  LookupTables: "lookupTables",
  Boards: "boards",
  Model: "model",
  BodyStyle: "bodyStyle",
  XrayModel: "xrayModel",
  XrayModelTurned: "xrayModelTurned",
  Connection: "connection",
  DedicatedAdapters: "dedicatedAdapters",
  Fingerprint: "fingerprint",
  FuelLog: "fuel",
  Trips: "trips",
  Services: "services",
  Checks: "checks",
  Scans: "scans",
  Limits: "limits",
  Usual: "usual",
  ClearedFaults: "cleared",
  Repairs: "repairs",
} as const satisfies Record<string, keyof GarageCar>;

type StoredName = keyof typeof CAR_FIELDS;
export type CarValueName = StoredName | "FuelLogConsumption";

export type CarValue<K extends CarValueName> = K extends StoredName
  ? GarageCar[(typeof CAR_FIELDS)[K]]
  : number | undefined;

interface GarageSource {
  cars(): GarageCar[];
  key(car: GarageCar): string;
  subscribe(changed: () => void): () => void;
}

interface SessionSource {
  activeId(): string;
  subscribe(changed: () => void): () => void;
}

let garage: GarageSource | undefined;
let current: SessionSource | undefined;

/** The Garage tells where its cars are kept. */
export function connectGarage(source: GarageSource): void {
  garage = source;
}

/** The session tells which vehicle is active. */
export function connectSession(source: SessionSource): void {
  current = source;
}

/** The key of the currently active vehicle, empty when there is none. */
export function activeCarKey(): string {
  if (!current) throw new Error("The session is not connected to the access of car values.");
  return current.activeId();
}

export function activeCar(): GarageCar | undefined {
  const id = activeCarKey();
  if (!id) return undefined;
  if (!garage) throw new Error("The Garage is not connected to the access of car values.");
  const g = garage;
  return g.cars().find((c) => g.key(c) === id);
}

// Consumption between full tanks: litres per 100 km, -1 if not enough data.
// Classic full-tank method: from the first full tank, add every litre until
// the last full tank and divide by the distance between them.
export function fuelLogConsumptionOf(fuel: readonly GarageFuel[]): number {
  let first = -1;
  let last = -1;
  fuel.forEach((f, i) => {
    if (!f.full || f.odometerKm < 0) return;
    if (first < 0) first = i;
    last = i;
  });
  if (first < 0 || last <= first) return -1;
  const distance = fuel[last]!.odometerKm - fuel[first]!.odometerKm;
  if (distance < 50) return -1;
  let litres = 0;
  for (let i = first + 1; i <= last; i++) litres += fuel[i]!.litres;
  return (litres / distance) * 100;
}

/** A stored value of the active vehicle. */
export function carValue<K extends CarValueName>(name: K): CarValue<K> | undefined;
/** A stored value of a particular car shown in the Garage or in a report. */
export function carValue<K extends CarValueName>(name: K, viewed: GarageCar): CarValue<K>;
export function carValue<K extends CarValueName>(name: K, viewed: GarageCar | null | undefined): CarValue<K> | undefined;
export function carValue<K extends CarValueName>(name: K, viewed?: GarageCar | null): CarValue<K> | undefined {
  const car = arguments.length > 1 ? viewed : activeCar();
  if (!car) return undefined;
  if (name === "FuelLogConsumption") {
    const consumption = fuelLogConsumptionOf(car.fuel);
    return (consumption >= 0 ? consumption : undefined) as CarValue<K> | undefined;
  }
  return car[CAR_FIELDS[name as StoredName]] as CarValue<K> | undefined;
}

const subscribe = (changed: () => void): (() => void) => {
  const a = current?.subscribe(changed);
  const b = garage?.subscribe(changed);
  return () => {
    a?.();
    b?.();
  };
};

/** Tells when the Garage changes and when another vehicle becomes active.
 *  Other changes of the session are not passed on. */
export function subscribeActiveCarChanges(garageChanged: () => void, vehicleChanged: () => void): () => void {
  let id = current?.activeId();
  const a = garage?.subscribe(garageChanged);
  const b = current?.subscribe(() => {
    const next = current?.activeId();
    if (next !== id) {
      id = next;
      vehicleChanged();
    }
  });
  return () => {
    a?.();
    b?.();
  };
}

/** The active vehicle, following connections and changes in the Garage. */
export function useActiveCar(): GarageCar | undefined {
  return useSyncExternalStore(subscribe, activeCar);
}

/** A value of the active vehicle, or of the viewed car when one is given. */
export function useCarValue<K extends CarValueName>(name: K): CarValue<K> | undefined;
export function useCarValue<K extends CarValueName>(name: K, viewed: GarageCar): CarValue<K>;
export function useCarValue<K extends CarValueName>(name: K, viewed: GarageCar | null | undefined): CarValue<K> | undefined;
export function useCarValue<K extends CarValueName>(name: K, viewed?: GarageCar | null): CarValue<K> | undefined {
  const active = useActiveCar();
  return arguments.length > 1 ? carValue(name, viewed) : active ? carValue(name, active) : undefined;
}

/** The other values of a car that equations read as car{Name}. Collections
 *  are given as JSON text. A value that is not stored is left out. */
export function carFormulaData(car: GarageCar): Record<string, number | string> {
  const out: Record<string, number | string> = {};
  const put = (name: string, value: number | string | undefined): void => {
    if (value === undefined || value === "") return;
    if (typeof value === "number" && !Number.isFinite(value)) return;
    out[name] = value;
  };
  const json = (name: string, value: unknown): void => {
    if (value === undefined || value === null) return;
    if (Array.isArray(value) ? value.length === 0 : Object.keys(value as object).length === 0) return;
    put(name, JSON.stringify(value));
  };
  put("FuelLogConsumption", carValue("FuelLogConsumption", car));
  const source = carValue("TankSizeSource", car);
  put("TankSizeSource", source === "user" ? 1 : source === "derived" ? 2 : undefined);
  put("Name", carValue("Name", car));
  put("Description", carValue("Description", car));
  put("Note", carValue("Note", car));
  put("Model", carValue("Model", car));
  put("BodyStyle", carValue("BodyStyle", car));
  const fuel = carValue("FuelSource", car);
  if (fuel && fuel.enabled && !fuel.needsConfirmation) put("FuelSource", fuel.standard ? "012F" : fuel.request.toUpperCase());
  put("ConnectionProtocol", carValue("Connection", car)?.protocol);
  json("LookupTables", carValue("LookupTables", car));
  json("Boards", carValue("Boards", car));
  json("OwnValues", carValue("OwnValues", car));
  json("DedicatedAdapters", carValue("DedicatedAdapters", car));
  put("XrayModel", carValue("XrayModel", car));
  return out;
}
