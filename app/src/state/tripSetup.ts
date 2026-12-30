// The fuel of the engine and its displacement, which the trip computer and
// the statistics use to estimate fuel use. They belong to the car, so they
// are kept with it in the garage: an adapter can move from one car to
// another, and a phone can be used with several cars. Earlier versions kept
// one pair for the whole app (localStorage "caruspex.bordcomputer", with the
// fuel price). That pair is copied once into every car of the garage, and
// stays the fallback while no car of the garage is connected.
import type { FuelType, GarageCar } from "../api";
import { activeCar, carValue, useActiveCar } from "./carAccess";
import { carKey, findCar, garageClosed, garageStore, saveGarageNow, setEngine } from "./garage";

const STORE_KEY = "caruspex.bordcomputer";
const MIGRATED_KEY = "caruspex.bordcomputer.perCar";

// What the trip computer used before anything was entered.
export const DEFAULT_FUEL: FuelType = 1;
export const DEFAULT_DISPLACEMENT = 1.4;

export interface EngineSetup {
  fuel: FuelType;
  displacement: number;
}

interface OldSetup {
  price?: number;
  displacement?: number;
  fuel?: number;
}

function readOld(): OldSetup {
  try {
    const text = localStorage.getItem(STORE_KEY);
    const value = text ? (JSON.parse(text) as unknown) : null;
    return value && typeof value === "object" ? (value as OldSetup) : {};
  } catch {
    return {};
  }
}

const validFuel = (v: unknown): v is 1 | 2 => v === 1 || v === 2;
const validDisplacement = (v: unknown): v is number =>
  typeof v === "number" && Number.isFinite(v) && v > 0 && v <= 8;

// The price typed on the trip page is one value for the app. It counts for
// cars without a price in their fuel log (state/fuelPrice.ts). 0 is no price:
// a cost is never worked out from one nobody typed.
export function loadPrice(): number {
  const price = readOld().price;
  return typeof price === "number" && Number.isFinite(price) && price >= 0 ? price : 0;
}

export function savePrice(price: number): void {
  try {
    localStorage.setItem(STORE_KEY, JSON.stringify({ ...readOld(), price }));
  } catch {
    // Without storage the price only lasts for this session.
  }
}

function migrated(): boolean {
  try {
    return localStorage.getItem(MIGRATED_KEY) === "1";
  } catch {
    return false;
  }
}

// The old pair, as the fallback for a connection without a car in the garage.
function oldEngine(): EngineSetup {
  const old = readOld();
  return {
    fuel: validFuel(old.fuel) ? old.fuel : DEFAULT_FUEL,
    displacement: validDisplacement(old.displacement) ? old.displacement : DEFAULT_DISPLACEMENT,
  };
}

function engineOf(car: GarageCar | undefined): EngineSetup {
  // Before the one-time copy, a car without its own values still goes by the
  // old pair, so nothing changes between the update and the copy.
  if (!car) return oldEngine();
  const before = migrated() ? { fuel: DEFAULT_FUEL, displacement: DEFAULT_DISPLACEMENT } : oldEngine();
  const fuel = carValue("FuelType", car);
  const displacement = carValue("Displacement", car);
  return {
    fuel: validFuel(fuel) ? fuel : before.fuel,
    displacement: validDisplacement(displacement) ? displacement : before.displacement,
  };
}

/** The engine values of a car shown in the Garage. */
export function engineOfCar(car: GarageCar): EngineSetup {
  return engineOf(car);
}

/** The engine values of the active vehicle, or the fallback without one. */
export function activeEngine(): EngineSetup {
  return engineOf(activeCar());
}

/** The engine values of the car with this key, or the fallback without one. */
export function engineFor(carId: string): EngineSetup {
  return engineOf(carId ? findCar(carId) : undefined);
}

/** The engine values of the active vehicle, following changes in the Garage. */
export function useEngineSetup(): EngineSetup {
  return engineOf(useActiveCar());
}

/**
 * Copies the old app-wide fuel and displacement into every car of the garage
 * that has none, once. Waits until the garage is loaded, and while the garage
 * is empty, so the first car seen later still gets them.
 */
/** Returns true when cars were changed and still have to be written. */
export function migrateTripSetup(): boolean {
  const { cars, loaded, locked } = garageStore.get();
  if (!loaded || locked || cars.length === 0 || migrated()) return false;
  const old = readOld();
  const fuel = validFuel(old.fuel) ? old.fuel : undefined;
  const litres = validDisplacement(old.displacement) ? old.displacement : undefined;
  if (fuel !== undefined || litres !== undefined) {
    let changed = false;
    const next = cars.map((car) => {
      const copy = { ...car };
      if (copy.engineFuel === undefined && fuel !== undefined) {
        copy.engineFuel = fuel;
        changed = true;
      }
      if (copy.displacementLitres === undefined && litres !== undefined) {
        copy.displacementLitres = litres;
        changed = true;
      }
      return copy;
    });
    if (changed) {
      garageStore.set({ cars: next });
      return true;
    }
  }
  markMigrated();
  return false;
}

export function markMigrated(): void {
  try {
    localStorage.setItem(MIGRATED_KEY, "1");
  } catch {
    // Without storage the copy runs again next time; it changes nothing then.
  }
}

let started = false;

/** Watches the garage and copies the old values once it is there. */
export function startTripSetupMigration(): void {
  if (started) return;
  started = true;
  let pending = false;
  let done = false;
  const run = () => {
    if (done || pending || migrated() || garageClosed()) return;
    // The copy itself notifies the subscribers; they must not run it again.
    pending = true;
    if (!migrateTripSetup()) {
      pending = false;
      return;
    }
    // Marked as done only once the cars are written. The garage itself says
    // when a write failed and tries again with what it holds then, keeping
    // the owner's edits; a migration not written runs again at the next start.
    saveGarageNow(() => {
      done = true;
      pending = false;
      markMigrated();
    });
  };
  garageStore.subscribe(run);
  run();
}

/**
 * Stores the engine values for the car with this key. Without a car in the
 * garage they go to the old app-wide place, which is the fallback then.
 */
export function saveEngine(carId: string, engine: Partial<EngineSetup>): void {
  const car = carId ? findCar(carId) : undefined;
  if (car) {
    setEngine(carKey(car), {
      ...("fuel" in engine ? { engineFuel: validFuel(engine.fuel) ? engine.fuel : undefined } : {}),
      ...("displacement" in engine
        ? { displacementLitres: validDisplacement(engine.displacement) ? engine.displacement : undefined }
        : {}),
    });
    return;
  }
  try {
    const old = readOld();
    localStorage.setItem(
      STORE_KEY,
      JSON.stringify({
        ...old,
        ...("fuel" in engine ? { fuel: engine.fuel } : {}),
        ...("displacement" in engine ? { displacement: engine.displacement } : {}),
      }),
    );
  } catch {
    // Without storage the values only last for this session.
  }
}
