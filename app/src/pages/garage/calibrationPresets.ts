// Presets and display helpers for the Garage Calibration tab.
import type { CalibrationCurveConfig, CalibrationObservation, GarageCar } from "../../api";
import { carValue } from "../../state/carAccess";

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
      trustedRange: [0, 95],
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
      trustedRange: null,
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
      trustedRange: null,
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
    trustedRange: null,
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
  driving: Extract<CalibrationObservation, { type: "driving_snippet" }>[];
  stops: Extract<CalibrationObservation, { type: "settled_stop" }>[];
  steps: Extract<CalibrationObservation, { type: "step" }>[];
  anchors: Extract<CalibrationObservation, { type: "anchor" }>[];
}

export function groupObservations(list: CalibrationObservation[]): GroupedObservations {
  const out: GroupedObservations = { driving: [], stops: [], steps: [], anchors: [] };
  for (const obs of list) {
    if (obs.type === "driving_snippet") out.driving.push(obs);
    else if (obs.type === "settled_stop") out.stops.push(obs);
    else if (obs.type === "step") out.steps.push(obs);
    else out.anchors.push(obs);
  }
  return out;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

export function formatNum(value: number, decimals = 2): string {
  return Number.isFinite(value) ? Number(value.toFixed(decimals)).toString() : "-";
}
