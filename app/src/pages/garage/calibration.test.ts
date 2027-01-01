import { describe, expect, it } from "vitest";
import type { CalibrationObservation, GarageCar } from "../../api";
import { buildPresetCurve, formatBytes, groupObservations, isBatteryCurve } from "./calibrationPresets";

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
    expect(isBatteryCurve(temp)).toBe(false);
    expect(temp.collectors.referencePoints).toBe(true);
    expect(temp.collectors.integratedRate).toBe(false);
  });

  it("groups observations by type and formats byte sizes", () => {
    const obs: CalibrationObservation[] = [
      { id: "a1", excluded: false, type: "absolute", x: 0.5, yObs: 0, sigma: 0.05 },
      { id: "s1", excluded: false, type: "relative", xStart: 20, xEnd: 40, deltaObs: 15, sigma: 0.1 },
      {
        id: "d1",
        excluded: false,
        type: "relative",
        drive: 1,
        xStart: 60,
        xEnd: 55,
        deltaObs: -1.5,
      },
    ];
    const g = groupObservations(obs);
    expect(g.anchors).toHaveLength(1);
    expect(g.steps).toHaveLength(1);
    expect(g.driving).toHaveLength(1);
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KiB");
    expect(formatBytes(2 * 1024 * 1024)).toBe("2.00 MiB");
  });
});
