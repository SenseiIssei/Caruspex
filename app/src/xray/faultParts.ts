// Where the part of a fault sits in the drawn car: the parts and wheels that
// light up, or a glowing spot where the part itself is not drawn (a sensor,
// a valve). The names come from crates/caruspex-data/src/dtc/part.rs.
import type { FaultPart } from "../api/types";
import { EcuKind, type CarLayout, type Vec3, type Wheel } from "./layout";

export interface PartTarget {
  // Ids of drawn parts and tubes.
  parts: string[];
  // Places in layout.wheels.
  wheels: number[];
  // Where a part that is not drawn sits.
  spot: Vec3 | null;
  // The drawn part the spot belongs to; it moves along in the exploded view.
  near: string | null;
  // Where the label points.
  anchor: Vec3;
}

type Which = Pick<FaultPart, "id" | "cylinder" | "bank" | "sensor" | "corner">;

// The parts that are drawn, the first line of ids the car has.
const DRAWN: Record<string, RegExp[]> = {
  air_filter: [/^airbox$/],
  intake_flap: [/^intake-manifold$/],
  throttle: [/^throttle$/],
  fan: [/^fan$/],
  radiator: [/^radiator$/],
  catalyst: [/^catalyst/],
  particulate_filter: [/^catalyst/],
  exhaust: [/^(exhaust|middle-silencer|rear-silencer)/],
  turbo: [/^turbo/],
  injector: [/^fuel-rail/],
  fuel_tank: [/^fuel-tank/],
  fuel_cap: [/^filler-neck$/],
  ignition_coil: [/^coil-\d+$/],
  glow_plug: [/^coil-\d+$/],
  cylinder: [/^cylinder-head/, /^engine$/],
  crankcase: [/^engine$/],
  starter: [/^starter$/],
  alternator: [/^alternator$/],
  battery: [/^battery12$/],
  relay: [/^(fuse-box|main-fuses)$/],
  hv_battery: [/^hv-battery/],
  inverter: [/^inverter/],
  drive_motor: [/^motor-/],
  gearbox_valve: [/^gearbox/],
  gearbox_fluid: [/^gearbox/],
  gearbox_unit: [/^gearbox/],
  clutch: [/^gearbox/],
  gearbox: [/^gearbox/],
  transfer_case: [/^(front-diff|rear-diff|prop-shaft)$/, /^gearbox/],
  steering_angle: [/^steering-wheel$/],
  steering: [/^steering-wheel$/],
  occupant: [/^seat/],
  seat: [/^seat/],
  belt: [/^seat/],
  climate: [/^dashboard$/],
};

// The parts at the wheels: all of them, an axle or one.
const AT_WHEELS = new Set(["wheel_speed", "brake", "parking_brake", "suspension", "tyre_pressure"]);

// The control units among the parts: the unit in the car says where it is.
const UNITS: Record<string, number> = {
  engine_unit: EcuKind.Engine,
  abs_unit: EcuKind.Brakes,
  body_unit: EcuKind.Body,
  gateway: EcuKind.Gateway,
  cluster: EcuKind.Instruments,
  parking_aid: EcuKind.Parking,
};

const left = (corner: string) => corner === "fl" || corner === "rl" || corner === "left";
const right = (corner: string) => corner === "fr" || corner === "rr" || corner === "right";
const front = (corner: string) => corner === "fl" || corner === "fr" || corner === "f";
const rear = (corner: string) => corner === "rl" || corner === "rr" || corner === "r";

// +1 the left side of the car, -1 the right, 0 not said.
function sideOf(corner: string, driver: number): number {
  if (left(corner)) return 1;
  if (right(corner)) return -1;
  return corner === "driver" ? driver : corner === "passenger" ? -driver : 0;
}

function wheelsOf(wheels: Wheel[], corner: string, id: string): number[] {
  const all = wheels.map((_, i) => i);
  const some = all.filter((i) => {
    const w = wheels[i]!;
    if (front(corner) && !w.front) return false;
    if (rear(corner) && w.front) return false;
    if (left(corner) && w.center[2] < 0) return false;
    if (right(corner) && w.center[2] > 0) return false;
    // Without a place the parking brake is one of the rear wheels.
    return id !== "parking_brake" || corner !== "" || !w.front;
  });
  return some.length > 0 ? some : all;
}

// The coil of a cylinder. They count from the free end of the engine, away
// from the gearbox. In a V or flat engine the count differs by brand, and at
// Renault, Dacia, Peugeot and Citroën it begins at the gearbox: there all of
// them light up and the label has the number.
const COUNTED_OTHERWISE = /renault|dacia|alpine|peugeot|citro|^ds$/i;

function coilOf(layout: CarLayout, cylinder: number, brand: string): string | null {
  const heads = layout.parts.filter((p) => p.id.startsWith("cylinder-head"));
  const coils = layout.parts.filter((p) => /^coil-\d+$/.test(p.id));
  const gearbox = layout.parts.find((p) => p.id.startsWith("gearbox"));
  if (cylinder < 1 || cylinder > coils.length || heads.length !== 1 || !gearbox || COUNTED_OTHERWISE.test(brand)) return null;
  const away = (c: Vec3) => Math.hypot(c[0] - gearbox.center[0], c[2] - gearbox.center[2]);
  return [...coils].sort((a, b) => away(b.center) - away(a.center))[cylinder - 1]!.id;
}

// Where a part that is not drawn sits, with the drawn part next to it.
function spotOf(layout: CarLayout, part: Which, driver: number): [Vec3, string | null] | null {
  const { hull } = layout;
  const at = (id: string) => layout.parts.find((p) => p.id === id);
  const by = (id: string, x: number, y: number, z: number): [Vec3, string] | null => {
    // Shares of its size from the middle of the part.
    const p = at(id);
    if (!p) return null;
    const half: Vec3 = p.shape === "cylinder" && p.axis !== "x"
      ? p.axis === "y" ? [p.size[1] / 2, p.size[0] / 2, p.size[2] / 2] : [p.size[1] / 2, p.size[2] / 2, p.size[0] / 2]
      : [p.size[0] / 2, p.size[1] / 2, p.size[2] / 2];
    return [[p.center[0] + x * half[0], p.center[1] + y * half[1], p.center[2] + z * half[2]], id];
  };
  const end = (id: string, last: boolean): [Vec3, string] | null => {
    const t = layout.tubes.find((x) => x.id === id);
    return t ? [t.points[last ? t.points.length - 1 : 0]!, id] : null;
  };
  const head = layout.parts.find((p) => p.id.startsWith("cylinder-head"))?.id ?? "engine";
  const cat = layout.parts.find((p) => p.id.startsWith("catalyst"));
  const exhaust = (dx: number): [Vec3, string | null] | null =>
    cat ? [[cat.center[0] + dx, cat.center[1] + 0.05, cat.center[2]], cat.id] : layout.anchors.exhaust ? [layout.anchors.exhaust, null] : null;
  const side = sideOf(part.corner, driver);
  const skin = (x: number, y: number, z: number): Vec3 => [x, y, z * (hull.halfWidth(hull.station(x), y) - 0.05)];
  const dash = at("dashboard");
  const wheel = at("steering-wheel");
  const seat = layout.parts.find((p) => p.id.startsWith("seat-front"));

  switch (part.id) {
    case "air_mass":
    case "intake_temperature":
      return by("airbox", -1, 0.3, 0);
    case "intake_pressure":
    case "charge_cooler":
      return part.id === "charge_cooler" ? by("radiator", 1.4, -0.6, 0) : by("intake-manifold", 0, 1, 0.5);
    case "coolant_temperature":
      return by(head, 0.6, 0.4, 0.8);
    case "thermostat":
      return end("hose-upper", true);
    case "coolant_pump":
      return end("hose-lower", true);
    case "grille_shutter":
      return by("radiator", 2, 0, 0);
    case "oxygen_sensor":
    case "nox_sensor":
      // Sensor 1 sits before the catalytic converter, the next behind it.
      return exhaust(part.sensor > 1 || part.id === "nox_sensor" ? -0.24 : 0.24);
    case "exhaust_temperature":
    case "exhaust_pressure":
      return exhaust(0.12);
    case "egr":
      return by(head, 0, 0.2, -1) ?? exhaust(0.3);
    case "secondary_air":
      return by("engine", 0.8, 0.8, 0.8);
    case "turbo":
      return exhaust(0.3);
    case "fuel_pressure":
      return by("fuel-rail", 0, 0.5, 1) ?? by(head, 0, 1, 0.7);
    case "high_pressure_pump":
      return by("fuel-rail", 0, 0, -1) ?? by(head, 0, 1, -0.8);
    case "fuel_pump":
    case "fuel_level":
      return by("fuel-tank", 0, 0.8, part.id === "fuel_pump" ? 0.2 : -0.2);
    case "fuel_filter":
      return by("fuel-tank", 1.1, 0.1, 0.4);
    case "evap":
      return by("fuel-tank", -0.6, 1, -0.6);
    case "adblue":
      return by("fuel-tank", -1.3, 0, 0.5);
    case "knock_sensor":
      return by("engine", 0, 0.2, 1);
    case "crank_sensor":
      return by("engine", 0, -0.6, 0.9);
    case "cam_sensor":
      return by(head, 0, 1, 0.9);
    case "cam_adjuster":
      return by(head, 0, 0.6, -1);
    case "oil_sensor":
      return by("engine", 0, -1, 0);
    case "engine_mount":
      return by("engine", 0, -0.5, side || 1);
    case "gearbox_speed":
      return by("gearbox", 0, 0.8, 0.3);
    case "compressor":
      return by("engine", 0.7, -0.5, -0.9);
    case "charger":
      return by("inverter-0", 0, 1, 0) ?? by("hv-battery", 0.8, 1, 0);
    case "abs_unit":
    case "brake_booster":
      return dash ? [[dash.center[0] + 0.35, dash.center[1] + (part.id === "abs_unit" ? -0.05 : 0.08), driver * (part.id === "abs_unit" ? 0.55 : 0.38)], null] : null;
    case "pedal":
    case "brake_switch":
      return wheel ? [[wheel.center[0] + 0.35, wheel.center[1] - 0.42, wheel.center[2] + (part.id === "pedal" ? -0.12 : 0)], null] : null;
    case "cluster":
      return wheel ? [[wheel.center[0] + 0.2, wheel.center[1] + 0.03, wheel.center[2]], null] : null;
    case "key":
      return wheel ? [[wheel.center[0] + 0.12, wheel.center[1] - 0.08, wheel.center[2] - 0.08], null] : null;
    case "range_selector":
    case "motion_sensor":
      return seat ? [[seat.center[0] + (part.id === "range_selector" ? 0.35 : 0.05), seat.center[1] + 0.05, 0], null] : null;
    case "airbag":
      if (part.corner === "passenger") return dash ? [[dash.center[0] - 0.05, dash.center[1] + 0.1, -driver * 0.4], null] : null;
      return wheel ? [[...wheel.center], wheel.id] : null;
    case "gateway":
    case "data_bus":
      return [layout.hub, null];
    case "body_unit":
      return dash ? [[dash.center[0], dash.center[1] - 0.2, driver * 0.5], null] : null;
    case "infotainment":
      return dash ? [[dash.center[0] - 0.12, dash.center[1] + 0.05, 0], null] : null;
    case "camera":
      return part.corner === "r" ? [[hull.rear + 0.08, hull.height * 0.55, 0], null] : dash ? [[dash.center[0] - 0.2, hull.top(hull.station(dash.center[0] - 0.2)) - 0.08, 0], null] : null;
    case "wiper":
      return part.corner === "r" ? [[hull.rear + 0.12, hull.height * 0.62, 0], null] : dash ? [[dash.center[0] + 0.28, dash.center[1] + 0.12, 0], null] : null;
    case "radar":
    case "outside_temperature":
    case "crash_sensor":
      return [[rear(part.corner) ? hull.rear + 0.08 : hull.front - 0.08, 0.42, side * hull.width * 0.32], null];
    case "parking_aid":
      return [[front(part.corner) ? hull.front - 0.06 : hull.rear + 0.06, 0.45, side * hull.width * 0.3], null];
    case "lamp": {
      if (part.corner === "") return null;
      const x = rear(part.corner) ? hull.rear + 0.14 : hull.front - 0.22;
      const y = hull.top(hull.station(x)) - 0.14;
      return [side === 0 ? [x, y, 0] : skin(x, y, side), null];
    }
    case "tailgate":
      return [[hull.rear + 0.1, hull.height * 0.5, 0], null];
    case "mirror":
      return dash ? [skin(dash.center[0] - 0.1, hull.belt + 0.05, side || driver), null] : null;
    case "door":
    case "window": {
      if (!seat) return null;
      const x = seat.center[0] + (rear(part.corner) ? -0.75 : 0.1);
      return [skin(x, part.id === "door" ? hull.belt - 0.25 : hull.belt + 0.05, side || driver), null];
    }
  }
  return null;
}

// Null when the car has no such part drawn and no place for it: then the
// whole area lights up, as for a fault that names no part.
export function partTarget(layout: CarLayout, part: Which, brand = ""): PartTarget | null {
  const drawn = (ids: string[]): PartTarget | null => {
    const of = ids.map((id) => layout.parts.find((p) => p.id === id)).filter((p) => p !== undefined);
    const main = of[0];
    const tube = layout.tubes.find((t) => t.id === ids[0]);
    const anchor: Vec3 | null = main
      ? [main.center[0], main.center[1] + (main.shape === "cylinder" && main.axis === "y" ? main.size[0] : main.size[1]) / 2 + 0.02, main.center[2]]
      : tube ? tube.points[tube.points.length - 1]! : null;
    return anchor && { parts: ids, wheels: [], spot: null, near: null, anchor };
  };
  if (AT_WHEELS.has(part.id)) {
    const wheels = wheelsOf(layout.wheels, part.corner, part.id);
    const w = layout.wheels[wheels[0]!];
    return w ? { parts: [], wheels, spot: null, near: null, anchor: [w.center[0], w.center[1] + w.radius, w.center[2]] } : null;
  }
  const kind = UNITS[part.id];
  const unit = kind === undefined ? undefined : layout.ecus.find((e) => e.kind === kind && !e.asking);
  if (unit) return { parts: [], wheels: [], spot: unit.position, near: null, anchor: [unit.position[0], unit.position[1] + 0.05, unit.position[2]] };

  const driver = Math.sign(layout.parts.find((p) => p.id === "steering-wheel")?.center[2] ?? 1) || 1;
  if (part.cylinder > 0 && ["ignition_coil", "glow_plug", "cylinder", "injector"].includes(part.id)) {
    const coil = coilOf(layout, part.cylinder, brand);
    if (coil) return drawn([coil]);
  }
  const all = [...layout.parts.map((p) => p.id), ...layout.tubes.map((t) => t.id)];
  for (const ids of DRAWN[part.id] ?? []) {
    let found = all.filter((id) => ids.test(id));
    if (found.length > 1 && found[0]!.startsWith("seat")) {
      const side = sideOf(part.corner, driver);
      const some = found.filter((id) => {
        const z = layout.parts.find((p) => p.id === id)?.center[2] ?? 0;
        if (rear(part.corner) === id.startsWith("seat-front") && part.corner !== "" && (front(part.corner) || rear(part.corner))) return false;
        return side === 0 || z === 0 || Math.sign(z) === side;
      });
      if (some.length > 0) found = some;
    }
    if (found.length > 0) return drawn(found);
  }
  // A motorcycle or truck has its parts elsewhere; only what is drawn counts.
  if (layout.vehicle !== "car" || layout.heavy) return null;
  const spot = spotOf(layout, part, driver);
  return spot && { parts: [], wheels: [], spot: spot[0], near: spot[1], anchor: spot[0] };
}
