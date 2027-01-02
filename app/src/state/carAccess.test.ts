// Every value of a car is read through the access of the active vehicle.
import { beforeEach, describe, expect, it } from "vitest";
import type { GarageCar } from "../api";
import { CAR_FIELDS, carFormulaData, carValue } from "./carAccess";
import { fuelLogConsumption, garageStore } from "./garage";
import { session } from "./session";
import { activeEngine } from "./tripSetup";

const car = (id: string, extra: Partial<GarageCar> = {}): GarageCar => ({
  id, vin: "", name: id, description: "", bodyStyle: 0, note: "",
  firstSeen: "", lastSeen: "", checks: [], trips: [], fuel: [], services: [], ...extra,
});

const fills = (litres: number): GarageCar["fuel"] => [
  { date: "2026-12-01", odometerKm: 1000, litres: 40, pricePerLitre: 0, full: true },
  { date: "2026-12-02", odometerKm: 1500, litres, pricePerLitre: 0, full: true },
];

beforeEach(() => {
  garageStore.set({
    cars: [
      car("a", {
        tankLitres: 70, engineFuel: 1, displacementLitres: 2, fuel: fills(40),
        lookupTables: { fuel: [[0, 0], [100, 100]] }, model: "BMW|3 Series|G20",
        connection: { kind: "serial", device: "x", protocol: "6" },
        boards: [{ name: "Main", tiles: [] }],
      }),
      car("b", { tankLitres: 120, engineFuel: 2, fuel: fills(60) }),
    ],
    loaded: true, locked: false,
  });
  session.set({ carId: "a", vin: "" });
});

describe("values of the active vehicle", () => {
  it("reads every value of the active vehicle and follows a change of vehicle", () => {
    expect(carValue("TankCapacity")).toBe(70);
    expect(carValue("FuelType")).toBe(1);
    expect(carValue("FuelLogConsumption")).toBe(8);
    expect(fuelLogConsumption()).toBe(8);
    expect(carFormulaData(garageStore.get().cars[0]!)).toMatchObject({
      FuelLogConsumption: 8,
      Name: "a",
      Model: "BMW|3 Series|G20",
      ConnectionProtocol: "6",
      LookupTables: JSON.stringify({ fuel: [[0, 0], [100, 100]] }),
    });

    session.set({ carId: "b", vin: "" });
    expect(carValue("TankCapacity")).toBe(120);
    expect(carValue("FuelType")).toBe(2);
    expect(carValue("Displacement")).toBeUndefined();
    expect(carValue("FuelLogConsumption")).toBe(12);
    expect(activeEngine().fuel).toBe(2);
  });

  it("follows changes saved in the Garage", () => {
    const cars = garageStore.get().cars;
    garageStore.set({ cars: cars.map((c) => (c.id === "a" ? { ...c, tankLitres: 60, displacementLitres: 3 } : c)) });
    expect(carValue("TankCapacity")).toBe(60);
    expect(activeEngine().displacement).toBe(3);
  });

  it("gives no value without an active vehicle in the Garage", () => {
    session.set({ carId: "", vin: "UNKNOWN" });
    for (const name of Object.keys(CAR_FIELDS) as (keyof typeof CAR_FIELDS)[]) {
      expect(carValue(name)).toBeUndefined();
    }
    session.set({ carId: "", vin: "" });
    expect(carValue("FuelLogConsumption")).toBeUndefined();
  });

  it("reads a car chosen in the Garage only when that car is named", () => {
    const other = garageStore.get().cars[1]!;
    expect(carValue("TankCapacity", other)).toBe(120);
    expect(fuelLogConsumption(other)).toBe(12);
    expect(carValue("TankCapacity")).toBe(70);
  });

  it("keeps the settings of cars from being read directly by their consumers", () => {
    // The Garage keeps its cars in garage.ts; garageBackup.ts is the part of
    // that storage, split out to load later, that exports, restores and merges
    // the stored fields of any car, including those coming from a backup file.
    const storage = new Set(["state/carAccess.ts", "state/garage.ts", "state/garageBackup.ts"]);
    const direct = /\??\.(tankLitres|tankSizeSource|engineFuel|displacementLitres|fuelSource|lookupTables|xrayModel|xrayModelTurned|dedicatedAdapters)\b/;
    const found: string[] = [];
    const sources = import.meta.glob<string>("/src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    expect(Object.keys(sources).length).toBeGreaterThan(100);
    for (const [path, text] of Object.entries(sources)) {
      const rel = path.startsWith("/src/") ? path.slice(5) : path.startsWith("src/") ? path.slice(4) : path;
      if (storage.has(rel) || rel.startsWith("api/mock/") || rel.includes(".test.")) continue;
      text.split("\n").forEach((line, i) => {
        // The one-time copy fills missing values while the Garage is saved.
        if (rel === "state/tripSetup.ts" && line.includes("copy.")) return;
        if (direct.test(line)) found.push(rel + ":" + (i + 1) + ": " + line.trim());
      });
    }
    expect(found).toEqual([]);
  });
});
