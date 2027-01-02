import { describe, expect, it } from "vitest";
import type { CalibrationObservation, GarageCar } from "../../api";
import { applyFuelCurveSetup, buildPresetCurve, formatBytes, groupObservations, isBatteryCurve } from "./calibrationPresets";

function makeCar(overrides: Partial<GarageCar> = {}): GarageCar {
  return {
    id: "car-1",
    vin: "1FBSS31S0XHA00001",
    name: "1999 Ford E-350",
    description: "",
    bodyStyle: 0,
    note: "",
    firstSeen: "2026-12-01",
    lastSeen: "2026-12-28",
    checks: [],
    trips: [],
    fuel: [],
    services: [],
    ...overrides,
  };
}

describe("calibrationPresets", () => {
  it("uses car fuelSource for the fuel preset when a manufacturer source is set", () => {
    const car = makeCar({
      tankLitres: 132,
      fuelSource: {
        pack: "ford",
        name: "Fuel Level",
        header: "C410F1",
        request: "2216C1",
        unit: "%",
        source: "pack",
        enabled: true,
        standard: false,
      },
    });
    const cfg = buildPresetCurve("fuel", car);
    expect(cfg.name).toBe("fuel_level");
    expect(cfg.x.pack).toBe("ford");
    expect(cfg.x.request).toBe("2216C1");
    expect(cfg.x.header).toBe("C410F1");
    expect(cfg.capacity?.source).toBe("tankLitres");
    expect(cfg.collect).toBe(false);
    expect(cfg.rawCapture).toBe(false);
  });

  it("falls back to standard 012F when no manufacturer fuelSource is set", () => {
    const cfg = buildPresetCurve("fuel", makeCar());
    expect(cfg.x.pack).toBe("");
    expect(cfg.x.request).toBe("012F");
  });

  it("builds battery and temp/pressure presets with switches off by default", () => {
    const batt = buildPresetCurve("battery", makeCar());
    expect(isBatteryCurve(batt)).toBe(true);
    expect(batt.collect).toBe(false);

    const temp = buildPresetCurve("temp_pressure", makeCar());
    expect(temp.collectors.integratedRate).toBe(false);
    expect(temp.collectors.referencePoints).toBe(true);
    expect(isBatteryCurve(temp)).toBe(false);
  });

  it("groups observations into absolute and relative records", () => {
    const list: CalibrationObservation[] = [
      { id: "abs-1", excluded: false, type: "absolute", x: 96, yObs: 100, xUnit: "%", yUnit: "%" },
      { id: "rel-1", excluded: false, type: "relative", xStart: 20, xEnd: 45, deltaObs: 20, xUnit: "%", deltaUnit: "L" },
    ];
    const grouped = groupObservations(list);
    expect(grouped.absolute).toHaveLength(1);
    expect(grouped.relative).toHaveLength(1);
  });

  it("adds [012F] override, named-curve chain stage, and lookup table for non-standard fuel sources", () => {
    const car = makeCar({
      tankLitres: 132,
      fuelSource: {
        pack: "ford",
        name: "Fuel Level",
        header: "C410F1",
        request: "2216C1",
        unit: "%",
        source: "pack",
        enabled: true,
        standard: false,
      },
    });
    const cfg = buildPresetCurve("fuel", car);
    const updated = applyFuelCurveSetup(car, cfg, true);
    expect(updated).not.toBeNull();
    expect(updated!.ownValues?.chains?.["pid:012F"]).toEqual([
      {
        id: "stand-in",
        owner: "user",
        source: "pack|ford|C410F1|2216C1|Fuel Level",
        factor: 1,
        offset: 0,
        enabled: true,
        standInMode: "always",
      },
      {
        id: "cal:fuel_level",
        owner: "calibration",
        formula: "INTERP(INPUT():'fuel_level')",
        factor: 1,
        offset: 0,
        enabled: true,
      },
    ]);
    expect(updated!.lookupTables?.fuel_level).toEqual([]);
  });

  it("does not add [012F] override for standard [012F] or non-fuel presets", () => {
    const car = makeCar();
    const stdFuel = buildPresetCurve("fuel", car);
    expect(applyFuelCurveSetup(car, stdFuel, true)).toBeNull();
    const batt = buildPresetCurve("battery", car);
    expect(applyFuelCurveSetup(car, batt, false)).toBeNull();
  });

  it("formats byte sizes cleanly", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KiB");
    expect(formatBytes(2 * 1024 * 1024)).toBe("2.00 MiB");
  });
});
