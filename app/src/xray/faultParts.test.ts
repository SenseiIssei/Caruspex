// Every part a fault can name has a place in an ordinary car, inside or at
// the body, and the numbers and corners pick the right one of several.
import { describe, expect, it } from "vitest";
import help from "../api/mock/data/dtc-help.json";
import { anatomyOf } from "../api/mock/areas/xray";
import { BodyType, Powertrain } from "../api/types";
import { partTarget } from "./faultParts";
import { buildLayout, EcuKind, type CarLayout, type EcuInput } from "./layout";

const units: EcuInput[] = [EcuKind.Engine, EcuKind.Brakes].map((kind) => ({ key: `k${kind}`, kind, name: "", faulty: true, source: "uds" }));

function car(brand: string, model: string, year: number, body: BodyType): CarLayout {
  const anatomy = anatomyOf(body, brand, model, year, Powertrain.Petrol, Powertrain.Petrol);
  return buildLayout({ anatomy, body, ecus: units, kline: false, turbo: true });
}

const none = { cylinder: 0, bank: 0, sensor: 0, corner: "" } as const;

describe("the part of a fault in the drawn car", () => {
  const a4 = car("Audi", "A4", 2007, BodyType.Sedan);

  it("finds nearly all parts, at or in the body", () => {
    const missing: string[] = [];
    for (const [id] of help.parts as [string][]) {
      const t = partTarget(a4, { id, ...none });
      if (!t) {
        missing.push(id);
        continue;
      }
      expect(t.parts.length + t.wheels.length + (t.spot ? 1 : 0), id).toBeGreaterThan(0);
      const [x, y, z] = t.spot ?? t.anchor;
      expect(x, id).toBeGreaterThan(a4.hull.rear - 0.1);
      expect(x, id).toBeLessThan(a4.hull.front + 0.1);
      expect(y, id).toBeGreaterThan(0);
      expect(y, id).toBeLessThan(a4.hull.height + 0.1);
      expect(Math.abs(z), id).toBeLessThan(a4.hull.width / 2 + 0.1);
    }
    // A petrol car has no high voltage or 48 volts, and "lamp" alone says no place.
    expect(missing).toEqual(["battery_48v", "hv_battery", "inverter", "drive_motor", "charger", "lamp"]);
  });

  it("takes the wheel of the corner", () => {
    const one = partTarget(a4, { id: "wheel_speed", ...none, corner: "rl" })!;
    expect(one.wheels).toHaveLength(1);
    const w = a4.wheels[one.wheels[0]!]!;
    expect(w.front).toBe(false);
    expect(w.center[2]).toBeGreaterThan(0);
    expect(partTarget(a4, { id: "wheel_speed", ...none })!.wheels).toHaveLength(4);
    expect(partTarget(a4, { id: "parking_brake", ...none })!.wheels).toHaveLength(2);
  });

  it("counts the cylinders from the end away from the gearbox", () => {
    const golf = car("Volkswagen", "Golf", 2015, BodyType.Hatchback);
    const coil = (n: number) => golf.parts.find((p) => p.id === partTarget(golf, { id: "ignition_coil", ...none, cylinder: n })!.parts[0])!;
    const gearbox = golf.parts.find((p) => p.id === "gearbox")!;
    const far = (p: { center: number[] }) => Math.hypot(p.center[0]! - gearbox.center[0], p.center[2]! - gearbox.center[2]);
    expect(far(coil(1))).toBeGreaterThan(far(coil(4)));
    // Where a brand counts the other way round all of them light up.
    expect(partTarget(golf, { id: "ignition_coil", ...none, cylinder: 1 }, "Renault")!.parts.length).toBeGreaterThan(2);
    expect(partTarget(golf, { id: "ignition_coil", ...none })!.parts.length).toBeGreaterThan(2);
  });

  it("puts the second oxygen sensor behind the catalytic converter", () => {
    const first = partTarget(a4, { id: "oxygen_sensor", ...none, sensor: 1 })!.spot!;
    const second = partTarget(a4, { id: "oxygen_sensor", ...none, sensor: 2 })!.spot!;
    expect(first[0]).toBeGreaterThan(second[0]);
  });

  it("puts a control unit where the unit is", () => {
    expect(partTarget(a4, { id: "engine_unit", ...none })!.spot).toEqual(a4.ecus.find((e) => e.kind === EcuKind.Engine)!.position);
  });
});
