// The layout of a car of the catalogue, for the pages of this folder.
import catalog from "../src/api/mock/data/catalog.json";
import { anatomyOf } from "../src/api/mock/areas/xray";
import type { MeasuredRecord } from "../src/api/mock/areas/knowledge";
import type { BodyType, CarZone } from "../src/api/types";
import { VARIANT_NAMES } from "../src/pages/xray/support";
import type { HeavyKind } from "../src/xray/heavy";
import { buildLayout, type CarLayout, type Layer } from "../src/xray/layout";
import type { MotoStyle } from "../src/xray/moto";
import type { SectionAxis } from "../src/xray/scene";
import { SHAPES, type ShapeOverride } from "../src/xray/shape";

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

const data = catalog as unknown as { generations: (string | number)[][]; measured: Record<string, MeasuredRecord> };

export function layoutOf(shot: Pick<Shot, "car" | "powertrain" | "shape">): CarLayout {
  const [brand, model, generation, variant = ""] = shot.car.split("|");
  const i = data.generations.findIndex((g) => g[0] === brand && g[1] === model && g[2] === generation);
  if (i < 0) throw new Error(`${shot.car} is not in the catalog`);
  const g = data.generations[i]!;
  const body = g[5] as BodyType;
  const anatomy = anatomyOf(body, brand!, model!, g[3] as number, g[6] as number, shot.powertrain ?? 0, generation, data.measured[`${brand}|${model}|${generation}`] ?? null, { location: g[12] as number, spot: g[18] as number });
  if (shot.shape) SHAPES.unshift({ brand: brand!, model: model!, generations: [generation!], shape: shot.shape, note: "" });
  return buildLayout({ anatomy, body, variant: VARIANT_NAMES[variant] ?? body, ecus: [], kline: false, turbo: true, motoStyle: (variant || undefined) as MotoStyle | undefined, heavyKind: (variant || undefined) as HeavyKind | undefined });
}
