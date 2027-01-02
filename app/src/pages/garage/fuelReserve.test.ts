// Fuel below empty in the Garage: what can be typed, what is learned, and how
// it goes through a backup.
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { GarageCar } from "../../api";
import { unitsStore } from "../../lib/units";
import { carValue } from "../../state/carAccess";
import { carKey, garageStore, learnFuelReserve, setFuelEmptyReading, setFuelGaugeStopsAt, setFuelReliableFrom, setFuelReserve } from "../../state/garage";
import { importGarage, serialiseGarage } from "../../state/garageBackup";
import { parseEmptyReading, parseReserve } from "./FuelReserve";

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
const car = () => garageStore.get().cars[0]!;
const reserve = () => carValue("FuelReserveBelowEmpty", car());

beforeEach(() => garageStore.set({ cars: [base()], loaded: true }));
afterEach(() => unitsStore.set({ system: "metric", currency: "EUR" }));

describe("fuel below empty", () => {
  it("takes 0 and a decimal comma, and no number out of range", () => {
    for (const parse of [parseEmptyReading, parseReserve]) {
      expect(parse("0")).toBe(0);
      expect(parse(" 2,5 ")).toBe(2.5);
      expect(parse("")).toBeUndefined();
      for (const text of ["-1", "abc", "1e3", "."]) expect(parse(text), text).toBeNull();
    }
    expect(parseEmptyReading("100")).toBeNull();
    unitsStore.set({ system: "us", currency: "USD" });
    expect(parseReserve("1")).toBeCloseTo(3.785411784, 6);
  });

  it("learns only more than before, and a reset starts anew", () => {
    learnFuelReserve(VIN, 3);
    learnFuelReserve(VIN, 2);
    learnFuelReserve("another car", 9);
    expect(reserve()).toBe(3);
    setFuelReserve(VIN, undefined);
    expect(serialiseGarage()).not.toContain("fuel_reserve_below_empty_litres");
    learnFuelReserve(VIN, 2);
    expect(reserve()).toBe(2);
  });

  it("goes into a backup and comes back, also as 0", () => {
    setFuelEmptyReading(VIN, 0);
    setFuelReserve(VIN, 4);
    const backup = serialiseGarage();
    garageStore.set({ cars: [], loaded: true });
    importGarage(backup);
    expect(car()).toMatchObject({ "fuel_empty_reading_percent:012F": 0, "fuel_reserve_below_empty_litres:012F": 4 });
  });

  it("leaves out what a damaged backup says", () => {
    const text = serialiseGarage().replace(/"vin"/, '"fuel_reserve_below_empty_litres:012F": -1, "fuel_empty_reading_percent:012F": "x", "vin"');
    garageStore.set({ cars: [], loaded: true });
    importGarage(text);
    expect(reserve()).toBeUndefined();
    expect(carValue("FuelEmptyReading", car())).toBeUndefined();
  });
});

describe("limits of the fuel gauge", () => {
  it("starts unset, and keeps each value of each car in a backup, also as 0", () => {
    expect(carValue("FuelGaugeStopsAt", car())).toBeUndefined();
    expect(carValue("FuelReliableFrom", car())).toBeUndefined();
    const other = "WVWZZZ1JZ2W000002";
    garageStore.set({ cars: [base(), { ...base(), vin: other }], loaded: true });
    setFuelGaugeStopsAt(VIN, 90);
    setFuelReliableFrom(VIN, 0);
    setFuelReliableFrom(other, 20.5);
    const backup = serialiseGarage();
    garageStore.set({ cars: [], loaded: true });
    importGarage(backup);
    expect(car()).toMatchObject({ "fuel_gauge_stops_at_percent:012F": 90, "fuel_reliable_from_percent:012F": 0 });
    const second = garageStore.get().cars[1]!;
    expect(carValue("FuelGaugeStopsAt", second)).toBeUndefined();
    expect(carValue("FuelReliableFrom", second)).toBe(20.5);

    setFuelGaugeStopsAt(carKey(car()), undefined);
    expect(carValue("FuelGaugeStopsAt", car())).toBeUndefined();
    expect(carValue("FuelReliableFrom", car())).toBe(0);
    setFuelReliableFrom(carKey(car()), 100);
    expect(serialiseGarage()).not.toContain("fuel_gauge_stops_at_percent");
    expect(carValue("FuelReliableFrom", car())).toBeUndefined();
  });

  it("leaves out values out of range from a backup", () => {
    const text = serialiseGarage().replace(/"vin"/, '"fuel_gauge_stops_at_percent:012F": 100, "fuel_reliable_from_percent:012F": -1, "vin"');
    garageStore.set({ cars: [], loaded: true });
    importGarage(text);
    expect(carValue("FuelGaugeStopsAt", car())).toBeUndefined();
    expect(carValue("FuelReliableFrom", car())).toBeUndefined();
  });
});
