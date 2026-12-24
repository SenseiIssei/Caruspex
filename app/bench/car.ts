// The layout of a car of the catalogue, for the pages of this folder.
import catalog from "../src/api/mock/data/catalog.json";
import { anatomyOf } from "../src/api/mock/areas/xray";
import type { MeasuredRecord } from "../src/api/mock/areas/knowledge";
import { bodyShapes, type ShapeData } from "../src/api/mock/shapes";
import type { BodyShape, BodyType, CarZone, VehicleAnatomy } from "../src/api/types";
import { VARIANT_NAMES } from "../src/pages/xray/support";
import type { HeavyKind } from "../src/xray/heavy";
import { buildLayout, type CarLayout, type Layer } from "../src/xray/layout";
import type { MotoStyle } from "../src/xray/moto";
import type { SectionAxis } from "../src/xray/scene";
import type { ShapeOverride } from "../src/xray/shape";

export interface Shot {
  // "Brand|Model|Generation[|variant]" as in tools/xray_shots.py.
  car: string;
  theme?: "dark" | "light";
  // Camera: degrees round the car (0 the front, 90 the left side) and up,
  // the distance (car lengths; metres on the parts and clay pages), the
  // point looked at in metres.
  az?: number;
  el?: number;
  dist?: number;
  at?: [number, number, number];
  hide?: Layer[];
  only?: Layer[];
  explode?: boolean;
  section?: [SectionAxis, number];
  zones?: CarZone[];
  powertrain?: number;
  // Tries out other values of its shape.
  shape?: ShapeOverride;
}

const data = catalog as unknown as { generations: (string | number)[][]; measured: Record<string, MeasuredRecord> } & ShapeData;

// The anatomy and the body type of a car by its place in the catalog.
export function anatomyAt(i: number, powertrain: number): { anatomy: VehicleAnatomy; body: BodyType } {
  const g = data.generations[i]!;
  const [brand, model, generation] = g as string[];
  const body = g[5] as BodyType;
  const socket = { location: g[12] as number, spot: g[18] as number };
  return { body, anatomy: anatomyOf(body, brand!, model!, g[3] as number, g[6] as number, powertrain, generation, data.measured[`${brand}|${model}|${generation}`] ?? null, socket, bodyShapes(data, `${brand}|${model}|${generation}`)) };
}

// Values as the rows of data/shapes/ name them ("headlight.width").
function valuesOf(shape: ShapeOverride): BodyShape["values"] {
  const out: BodyShape["values"] = {};
  const add = (name: string, value: unknown) => {
    if (value !== undefined) out[name] = typeof value === "boolean" ? (value ? "yes" : "no") : (value as number | string);
  };
  for (const [name, value] of Object.entries(shape)) {
    if (value && typeof value === "object") for (const [field, v] of Object.entries(value)) add(`${name}.${field}`, v);
    else add(name, value);
  }
  return out;
}

export function layoutOf(shot: Pick<Shot, "car" | "powertrain" | "shape">): CarLayout {
  const [brand, model, generation, variant = ""] = shot.car.split("|");
  const i = data.generations.findIndex((g) => g[0] === brand && g[1] === model && g[2] === generation);
  if (i < 0) throw new Error(`${shot.car} is not in the catalog`);
  const { anatomy, body } = anatomyAt(i, shot.powertrain ?? 0);
  if (shot.shape) {
    const at = (VARIANT_NAMES[variant] ?? body) as BodyType;
    const row = anatomy.shapes.find((s) => s.body === at);
    anatomy.shapes = [{ body: at, values: { ...row?.values, ...valuesOf(shot.shape) } }, ...anatomy.shapes.filter((s) => s !== row)];
  }
  return buildLayout({ anatomy, body, variant: VARIANT_NAMES[variant] ?? body, ecus: [], kline: false, turbo: true, motoStyle: (variant || undefined) as MotoStyle | undefined, heavyKind: (variant || undefined) as HeavyKind | undefined });
}
