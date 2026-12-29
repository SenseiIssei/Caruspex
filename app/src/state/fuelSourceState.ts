// The fuel level source chosen for a car, and the last search for one.
// Loaded with the Garage note tab and when a search answers, not at start.
import { carValue } from "./carAccess";
import type { FuelSearchOutcome, GarageFuelSource } from "../api";
import { carKey, changeCar, findCar, garageStore } from "./garage";

// Stores or clears the fuel level source of a car.
export function setFuelSource(id: string, source: GarageFuelSource | undefined): void {
  const fuelSearch = { ...garageStore.get().fuelSearch };
  delete fuelSearch[id];
  garageStore.set({ fuelSearch });
  changeCar(id, (car) => {
    const { fuelSource: _prev, ...rest } = car;
    if (!source) return rest;
    return { ...rest, fuelSource: source };
  });
}

export function setFuelSourceEnabled(id: string, enabled: boolean): void {
  changeCar(id, (car) => {
    const source = carValue("FuelSource", car);
    if (!source) return null;
    return { ...car, fuelSource: { ...source, enabled, needsConfirmation: enabled ? false : source.needsConfirmation } };
  });
}

export function confirmFuelSource(id: string): void {
  changeCar(id, (car) => {
    const source = carValue("FuelSource", car);
    if (!source) return null;
    return { ...car, fuelSource: { ...source, enabled: true, needsConfirmation: false } };
  });
}

function storedHit(hit: GarageFuelSource, enabled: boolean, needsConfirmation: boolean): GarageFuelSource {
  return {
    ...(hit.pack ? { pack: hit.pack } : {}),
    name: hit.name ?? "",
    ...(hit.header ? { header: hit.header } : {}),
    request: hit.request ?? "",
    ...(hit.response ? { response: hit.response } : {}),
    unit: hit.unit ?? "",
    source: hit.source ?? "",
    unconfirmed: hit.unconfirmed === true,
    otherModels: hit.otherModels === true,
    enabled,
    needsConfirmation,
    standard: hit.standard === true,
  };
}

// Keeps the last search result for the Garage, and stores a value of this
// model and year. A value from other models is stored only after the owner
// confirms it. A search does not replace a source the owner already has,
// unless the owner started it again.
export function startFuelSearch(id: string): void {
  const existing = findCar(id);
  if (!existing) return;
  garageStore.set({
    fuelSearch: { ...garageStore.get().fuelSearch, [carKey(existing)]: { searching: true } },
  });
}

export function failFuelSearch(id: string): void {
  const existing = findCar(id);
  if (!existing) return;
  const key = carKey(existing);
  const prev = garageStore.get().fuelSearch[key];
  garageStore.set({
    fuelSearch: { ...garageStore.get().fuelSearch, [key]: { ...prev, searching: false } },
  });
}

export function applyFuelSearch(id: string, outcome: FuelSearchOutcome): void {
  const existing = findCar(id);
  if (!existing) return;
  const key = carKey(existing);
  garageStore.set({
    fuelSearch: { ...garageStore.get().fuelSearch, [key]: { searching: false, outcome } },
  });
  if (outcome.kind !== "selected") return;
  if (outcome.needsConfirmation) return;
  changeCar(id, (car) => ({
    ...car,
    fuelSource: storedHit(outcome.hit, outcome.enabled, false),
  }));
}

// Picking a candidate or clicking confirm activates the fuel source in one step.
export function chooseFuelHit(id: string, hit: GarageFuelSource): void {
  setFuelSource(id, storedHit(hit, true, false));
}


// A value in litres or gallons only becomes a level with the size of the tank.
export function needsTankSize(fuel: GarageFuelSource, tankLitres: number | undefined): boolean {
  return /^(l|gal)$/i.test(fuel.unit ?? "") && !(tankLitres && tankLitres > 0);
}

// The stand-in that lets an enabled manufacturer fuel source answer for 012F.
// Uses the key resolved for this start when known; otherwise hands the pack
// reference to the backend to resolve (for example a pack of another model).
export function fuelStandIn(
  fuel: GarageFuelSource,
  tankLitres: number | undefined,
  key = 0,
): { pid: number; key: number; pack?: string; header?: string; request?: string; name?: string; always: boolean; factor: number; offset: number } | undefined {
  const unit = (fuel.unit ?? "").toLowerCase();
  let factor = 1;
  if (unit === "l" || unit === "gal") {
    if (!tankLitres || tankLitres <= 0) return undefined;
    factor = unit === "l" ? 100 / tankLitres : 100 / (tankLitres / 3.785411784);
  } else if (unit !== "%") {
    return undefined;
  }
  if (key > 0) return { pid: 0x2f, key, always: true, factor, offset: 0 };
  if (!fuel.pack || !fuel.request) return undefined;
  return {
    pid: 0x2f,
    key: 0,
    pack: fuel.pack,
    ...(fuel.header ? { header: fuel.header } : {}),
    request: fuel.request,
    name: fuel.name,
    always: true,
    factor,
    offset: 0,
  };
}
