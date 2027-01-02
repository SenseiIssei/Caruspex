// Presets and display helpers for the Garage Calibration tab.
import type { CalibrationCurveConfig, CalibrationObservation, GarageCar } from "../../api";
import { carValue } from "../../state/carAccess";
import { setValueStandIn, upsertChainStage } from "../../state/chainEditing";
import { cleanOwnValues } from "../../state/ownValues";

export type CalibrationPresetId = "fuel" | "battery" | "temp_pressure" | "custom";

// Air mass (g/s) of a petrol engine to litres per second. A diesel runs with
// a lot of excess air, so there it says nothing about the fuel.
export const MAF_GS_TO_LITRES_PER_SEC = 1 / (14.7 * 0.745 * 1000);
export const PER_HOUR_TO_PER_SEC = 1 / 3600;

export function buildPresetCurve(preset: CalibrationPresetId, car: GarageCar): CalibrationCurveConfig {
  if (preset === "fuel") {
    const fs = carValue("FuelSource", car);
    const x =
      fs && !fs.standard && fs.request
        ? {
            pack: fs.pack ?? "",
            request: fs.request,
            header: fs.header ?? "",
            name: fs.name || "Fuel Level",
            unit: fs.unit || "%",
          }
        : {
            pack: "",
            request: "012F",
            header: "",
            name: "Fuel Tank Level Input",
            unit: "%",
          };
    return {
      name: "fuel_level",
      x,
      rate: {
        sensor: {
          pack: "",
          request: "015E",
          header: "",
          name: "Engine Fuel Rate",
          unit: "L/h",
        },
        integratedUnit: "L",
        direction: -1,
        perSecondFactor: PER_HOUR_TO_PER_SEC,
      },
      capacity: {
        source: "tankLitres",
        value: carValue("TankCapacity", car) ?? null,
        unit: "L",
        fixed: false,
      },
      collectors: {
        integratedRate: true,
        measuredSteps: true,
        referencePoints: true,
      },
      outputUnit: "%",
      monotonic: "increasing",
      collect: false,
      rawCapture: false,
    };
  }

  if (preset === "battery") {
    return {
      name: "battery_soc",
      x: {
        pack: "",
        request: "0142",
        header: "",
        name: "Control Module Voltage",
        unit: "V",
      },
      rate: {
        sensor: {
          pack: "",
          request: "",
          header: "",
          name: "Battery Current",
          unit: "A",
        },
        integratedUnit: "Ah",
        direction: 1,
        perSecondFactor: PER_HOUR_TO_PER_SEC,
      },
      capacity: {
        source: "custom",
        value: 100,
        unit: "Ah",
        fixed: false,
      },
      collectors: {
        integratedRate: true,
        measuredSteps: true,
        referencePoints: true,
      },
      outputUnit: "%",
      monotonic: "increasing",
      collect: false,
      rawCapture: false,
    };
  }

  if (preset === "temp_pressure") {
    return {
      name: "sensor_linear",
      x: {
        pack: "",
        request: "0105",
        header: "",
        name: "Coolant Temperature",
        unit: "°C",
      },
      rate: null,
      capacity: null,
      collectors: {
        integratedRate: false,
        measuredSteps: false,
        referencePoints: true,
      },
      outputUnit: "C",
      monotonic: "increasing",
      collect: false,
      rawCapture: false,
    };
  }

  return {
    name: "custom_curve",
    x: {
      pack: "",
      request: "",
      header: "",
      name: "",
      unit: "",
    },
    rate: null,
    capacity: null,
    collectors: {
      integratedRate: false,
      measuredSteps: true,
      referencePoints: true,
    },
    outputUnit: "",
    monotonic: "increasing",
    collect: false,
    rawCapture: false,
  };
}

export function isBatteryCurve(config: CalibrationCurveConfig): boolean {
  const name = config.name.toLowerCase();
  const unit = (config.x.unit ?? "").trim().toLowerCase();
  return name.includes("batt") || name.includes("soc") || (unit === "v" && config.capacity?.unit.toLowerCase() === "ah");
}

export interface GroupedObservations {
  relative: Extract<CalibrationObservation, { type: "relative" }>[];
  absolute: Extract<CalibrationObservation, { type: "absolute" }>[];
}

export function groupObservations(list: CalibrationObservation[]): GroupedObservations {
  const out: GroupedObservations = { relative: [], absolute: [] };
  for (const obs of list) {
    if (obs.type === "relative") out.relative.push(obs);
    else out.absolute.push(obs);
  }
  return out;
}

// When curve setup configures a fuel source other than standard [012F],
// adds a [012F] stand-in override and a chain stage on pid:012F using the
// same named curve (and ensures the lookup table entry exists).
export function applyFuelCurveSetup(
  car: GarageCar,
  config: CalibrationCurveConfig,
  isFuelPreset: boolean,
): GarageCar | null {
  const isFuelCurve = isFuelPreset || config.capacity?.source === "tankLitres";
  if (!isFuelCurve) return null;
  const req = config.x.request.trim();
  const pack = (config.x.pack ?? "").trim();
  const header = (config.x.header ?? "").trim();
  if (!req) return null;
  const isStandard012F = pack === "" && /^(?:01)?2F$/i.test(req);
  if (isStandard012F) return null;
  const curveName = config.name.trim();
  if (!curveName) return null;

  const sourceRef = pack
    ? ["pack", pack, header, req, config.x.name.trim()].join("|")
    : ["own", header, req, config.x.name.trim()].join("|");

  const own = cleanOwnValues(carValue("OwnValues", car));
  // The source of the curve stands in for [012F]; a detected fuel source
  // rests then, as behind every stand-in the owner sets.
  const withStandIn = setValueStandIn(own, sourceRef, 0x2f, true, []);
  const stages = withStandIn.chains["pid:012F"] ?? [];
  withStandIn.chains["pid:012F"] = stages.map((s) => (s.owner === "fuel_detect" ? { ...s, enabled: false } : s));
  const nextOwn = upsertChainStage(withStandIn, "pid:012F", {
    id: `cal:${curveName}`,
    owner: "calibration",
    formula: `INTERP(INPUT():'${curveName}')`,
    factor: 1,
    offset: 0,
    enabled: true,
  });
  const existingTables = carValue("LookupTables", car) ?? {};
  const lookupTables =
    curveName in existingTables ? existingTables : { ...existingTables, [curveName]: [] };
  return {
    ...car,
    ownValues: nextOwn,
    lookupTables,
  };
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

export function formatNum(value: number, decimals = 2): string {
  return Number.isFinite(value) ? Number(value.toFixed(decimals)).toString() : "-";
}
