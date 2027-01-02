// The fuel of the engine and its displacement belong to the car: kept in the
// garage, copied once from the old app-wide trip computer setting.
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageCar } from "../api";
import { parseDisplacement } from "../pages/garage/NoteTab";
import { garageStore, setEngine } from "./garage";
import { importGarageWithReport, previewGarageImport, serialiseGarage } from "./garageBackup";
import {
  DEFAULT_DISPLACEMENT,
  engineFor,
  loadPrice,
  markMigrated,
  migrateTripSetup,
  saveEngine,
  savePrice,
} from "./tripSetup";

const car = (id: string, extra: Partial<GarageCar> = {}): GarageCar => ({
  id,
  vin: "",
  name: id,
  description: "",
  bodyStyle: 0,
  note: "",
  firstSeen: "2026-12-01T10:00:00",
  lastSeen: "2026-12-01T10:00:00",
  checks: [],
  trips: [],
  fuel: [],
  services: [],
  ...extra,
});

const A = "car-00000000000a";
const B = "car-00000000000b";

// The tests run without a browser, so the storage is a small map.
const items = new Map<string, string>();
vi.stubGlobal("localStorage", {
  getItem: (k: string) => items.get(k) ?? null,
  setItem: (k: string, v: string) => void items.set(k, String(v)),
  removeItem: (k: string) => void items.delete(k),
  clear: () => items.clear(),
});

beforeEach(() => {
  items.clear();
  garageStore.set({ cars: [car(A), car(B)], loaded: true, locked: false });
});

describe("the engine of a car", () => {
  it("is stored with the car and cleared back to undefined", () => {
    setEngine(A, { engineFuel: 2, displacementLitres: 6.8 });
    expect(engineFor(A)).toEqual({ fuel: 2, displacement: 6.8 });
    // The other car keeps the defaults.
    expect(engineFor(B)).toEqual({ fuel: 1, displacement: DEFAULT_DISPLACEMENT });
    setEngine(A, { displacementLitres: undefined });
    expect(engineFor(A)).toEqual({ fuel: 2, displacement: DEFAULT_DISPLACEMENT });
  });

  it("refuses what is no displacement", () => {
    setEngine(A, { displacementLitres: 9 });
    expect(engineFor(A).displacement).toBe(DEFAULT_DISPLACEMENT);
    expect(parseDisplacement("6,8")).toBe(6.8);
    expect(parseDisplacement("")).toBeUndefined();
    for (const text of ["0", "-1", "8.5", "abc"]) expect(parseDisplacement(text), text).toBeNull();
  });

  it("comes back from a backup, and replaces one already stored after confirmation", () => {
    setEngine(A, { engineFuel: 1 });
    const backup = JSON.stringify({
      version: 2,
      cars: [car(A, { engineFuel: 2, displacementLitres: 3 }), car(B, { engineFuel: 2 }), { ...car("car-00000000000c"), engineFuel: 7 }],
    });
    importGarageWithReport(backup, previewGarageImport(backup).changes);
    expect(engineFor(A)).toEqual({ fuel: 2, displacement: 3 });
    expect(engineFor(B).fuel).toBe(2);
    expect(serialiseGarage()).not.toContain('"engineFuel": 7');
  });

  it("without a car in the garage goes to the app-wide fallback", () => {
    saveEngine("", { fuel: 2, displacement: 2.0 });
    expect(engineFor("")).toEqual({ fuel: 2, displacement: 2 });
    expect(engineFor("not-in-garage")).toEqual({ fuel: 2, displacement: 2 });
  });
});

describe("the old app-wide trip computer setting", () => {
  it("is copied once into every car, and the price stays", () => {
    localStorage.setItem("caruspex.bordcomputer", JSON.stringify({ price: 1.5, displacement: 6.8, fuel: 2 }));
    if (migrateTripSetup()) markMigrated();
    expect(engineFor(A)).toEqual({ fuel: 2, displacement: 6.8 });
    expect(engineFor(B)).toEqual({ fuel: 2, displacement: 6.8 });
    expect(loadPrice()).toBe(1.5);
    // A car added later starts from the defaults, not from the old pair.
    garageStore.set({ cars: [...garageStore.get().cars, car("car-00000000000d")] });
    if (migrateTripSetup()) markMigrated();
    expect(engineFor("car-00000000000d")).toEqual({ fuel: 1, displacement: DEFAULT_DISPLACEMENT });
  });

  it("does not replace what a car already has", () => {
    localStorage.setItem("caruspex.bordcomputer", JSON.stringify({ displacement: 6.8, fuel: 2 }));
    garageStore.set({ cars: [car(A, { engineFuel: 1 }), car(B)] });
    if (migrateTripSetup()) markMigrated();
    expect(engineFor(A)).toEqual({ fuel: 1, displacement: 6.8 });
    expect(engineFor(B)).toEqual({ fuel: 2, displacement: 6.8 });
  });

  it("waits for the garage, and for a first car", () => {
    localStorage.setItem("caruspex.bordcomputer", JSON.stringify({ displacement: 2, fuel: 2 }));
    garageStore.set({ cars: [], loaded: true, locked: false });
    if (migrateTripSetup()) markMigrated();
    garageStore.set({ cars: [car(A)], loaded: true, locked: false });
    if (migrateTripSetup()) markMigrated();
    expect(engineFor(A)).toEqual({ fuel: 2, displacement: 2 });
  });

  it("keeps the price when it is changed", () => {
    savePrice(1.9);
    expect(loadPrice()).toBe(1.9);
  });
});

it("has no price until one was typed", () => {
  localStorage.clear();
  expect(loadPrice()).toBe(0);
});
