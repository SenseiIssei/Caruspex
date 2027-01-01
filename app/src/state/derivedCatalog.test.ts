import { describe, expect, it } from "vitest";
import { BUILTIN_DERIVED_KEY_BASE, DERIVED_VALUE_COUNT, isDerivedKey } from "./derivedValues";
import { derivedBoardValues, derivedRows } from "./derivedCatalog";

describe("lifetime and truck derived catalog entries", () => {
  it("lists the 5 lifetime and truck values at keys +30..+34", () => {
    const rows = derivedRows().slice(30, 35);
    expect(rows.map((r) => r.name)).toEqual([
      "VehicleLifetimeDistance",
      "VehicleLifetimeFuel",
      "VehicleLifetimeEconomy",
      "VehicleRecentEconomy",
      "TruckFuelEconomy",
    ]);
    expect(rows.map((r) => r.key)).toEqual([30, 31, 32, 33, 34].map((i) => BUILTIN_DERIVED_KEY_BASE + i));
    for (const r of rows) expect(isDerivedKey(r.key)).toBe(true);
    expect(rows[0].note).toBeTruthy();
    expect(rows[3].note).toBeTruthy();
    expect(rows[4].note).toBeUndefined();
    expect(derivedBoardValues().slice(30, 35).map((b) => b.ref)).toEqual(
      rows.map((r) => "pid:" + r.key),
    );
  });
});

describe("fuel below empty", () => {
  it("lists the 6 values last, each with the note that it is an estimate", () => {
    const rows = derivedRows();
    expect(rows).toHaveLength(DERIVED_VALUE_COUNT);
    expect(rows.slice(48).map((r) => [r.name, r.unit])).toEqual([
      ["FuelBelowEmpty", "l"],
      ["FuelBelowEmptyPercent", "%"],
      ["DistanceBelowEmpty", "km"],
      ["FuelReserveBelowEmpty", "l"],
      ["FuelReserveRemainingBelowEmpty", "l"],
      ["DistanceReserveRemainingBelowEmpty", "km"],
    ]);
    for (const r of rows.slice(48)) {
      expect(isDerivedKey(r.key)).toBe(true);
      expect(r.note).toBeTruthy();
    }
  });
});

describe("EV battery derived catalog entries", () => {
  it("lists the 5 battery values at keys +35..+39", () => {
    const rows = derivedRows().slice(35, 40);
    expect(rows.map((r) => r.name)).toEqual([
      "BatteryHealth",
      "BatteryPower",
      "BatteryCellSpread",
      "BatteryCharge",
      "BatteryTemperature",
    ]);
    expect(rows.map((r) => r.key)).toEqual([35, 36, 37, 38, 39].map((i) => BUILTIN_DERIVED_KEY_BASE + i));
    for (const r of rows) expect(isDerivedKey(r.key)).toBe(true);
  });
});

describe("trip metrics derived catalog entries", () => {
  it("lists the 8 trip metrics at keys +40..+47", () => {
    const rows = derivedRows().slice(40, 48);
    expect(rows.map((r) => r.name)).toEqual([
      "TripIdleTime",
      "TripIdleFuel",
      "TripIdleFuelRate",
      "TripCO2",
      "TripCO2PerKm",
      "TripAvgSpeed",
      "TripMovingAvgSpeed",
      "TripMaxSpeed",
    ]);
    expect(rows.map((r) => r.key)).toEqual([40, 41, 42, 43, 44, 45, 46, 47].map((i) => BUILTIN_DERIVED_KEY_BASE + i));
    for (const r of rows) expect(isDerivedKey(r.key)).toBe(true);
  });
});
