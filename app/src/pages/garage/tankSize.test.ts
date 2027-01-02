// The fuel tank size in the Garage: typed in the volume unit of the user,
// kept in litres, and allowed to stay undefined.
import { afterEach, describe, expect, it } from "vitest";
import type { GarageCar } from "../../api";
import { unitsStore } from "../../lib/units";
import { garageStore, setTankLitres } from "../../state/garage";
import { importGarage, serialiseGarage } from "../../state/garageBackup";
import { parseTankSize } from "./NoteTab";

const VIN = "WVWZZZ1JZ2W000001";
const base = (): GarageCar => ({
  vin: VIN,
  name: "",
  description: "",
  bodyStyle: 0,
  note: "",
  firstSeen: "2026-12-01T10:00:00",
  lastSeen: "2026-12-01T10:00:00",
  checks: [],
  trips: [],
  fuel: [],
  services: [],
});

afterEach(() => unitsStore.set({ system: "metric", currency: "EUR" }));

describe("the tank size field", () => {
  it("reads a size, a decimal comma and an empty field", () => {
    expect(parseTankSize("60")).toBe(60);
    expect(parseTankSize(" 55,5 ")).toBe(55.5);
    expect(parseTankSize("")).toBeUndefined();
    expect(parseTankSize("   ")).toBeUndefined();
  });

  it("rejects what is no tank size", () => {
    for (const text of ["0", "-3", "abc", "12 l", "1e3", "."]) expect(parseTankSize(text), text).toBeNull();
  });

  it("turns US gallons into litres", () => {
    unitsStore.set({ system: "us", currency: "USD" });
    expect(parseTankSize("10")).toBeCloseTo(37.85411784, 6);
  });
});

describe("the tank size of a car", () => {
  it("is entered by the owner, and cleared back to undefined", () => {
    garageStore.set({ cars: [base()], loaded: true });
    setTankLitres(VIN, 60);
    expect(garageStore.get().cars[0]).toMatchObject({ tankLitres: 60, tankSizeSource: "user" });
    setTankLitres(VIN, undefined);
    expect(garageStore.get().cars[0]).not.toHaveProperty("tankLitres");
    expect(garageStore.get().cars[0]).not.toHaveProperty("tankSizeSource");
    expect(serialiseGarage()).not.toContain("tankLitres");
  });

  it("stays an estimate until the owner changes it", () => {
    garageStore.set({ cars: [{ ...base(), tankLitres: 60, tankSizeSource: "derived" }], loaded: true });
    setTankLitres(VIN, 60);
    expect(garageStore.get().cars[0]!.tankSizeSource).toBe("derived");
    setTankLitres(VIN, 62);
    expect(garageStore.get().cars[0]).toMatchObject({ tankLitres: 62, tankSizeSource: "user" });
  });

  it("comes back from a backup into a new car, without an invalid size", () => {
    const backup = serialiseGarage([{ ...base(), tankLitres: 70, tankSizeSource: "derived" }]);
    garageStore.set({ cars: [], loaded: true });
    importGarage(backup);
    expect(garageStore.get().cars[0]).toMatchObject({ tankLitres: 70, tankSizeSource: "derived" });
    garageStore.set({ cars: [], loaded: true });
    importGarage(JSON.stringify({ cars: [{ vin: VIN, tankLitres: -4, tankSizeSource: "user" }] }));
    expect(garageStore.get().cars[0]).not.toHaveProperty("tankLitres");
  });
});
