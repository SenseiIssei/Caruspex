// What the body is built from, as plain numbers: they go to the worker that
// computes the mesh, so nothing in here may be a function.
import { makeHull, type CarLayout, type Hull } from "../layout";
import type { HeavyPlan, HeavySpec } from "../heavy";
import type { Scale } from "../scale";
import type { Profile, Shape } from "../shape";

export interface BodyInput {
  length: number;
  width: number;
  height: number;
  profile: Profile;
  shape: Shape;
  frontAxle: number;
  rearAxle: number;
  // The axles whose wheels have an opening in the side, front and rear: a
  // wheel in the middle of the body has none.
  arches: { front: number[]; rear: number[] };
  // Radius of the wheels.
  wheel: number;
  // A truck or bus (heavy/index.ts).
  heavy?: HeavyInput;
}

export interface HeavyInput {
  kind: HeavySpec["kind"];
  cab: HeavySpec["cab"];
  plan: HeavyPlan;
  // The wheels of the left side: where they stand, how wide they are.
  wheels: { x: number; z: number; width: number; front: boolean }[];
  // The box body of a rigid truck: from, to, bottom, top, half its width.
  cargo: [number, number, number, number, number] | null;
  // The left lamp block at the end of a truck's frame: middle and size.
  lamp: [number, number, number, number, number, number] | null;
  // Traction batteries on the roof of a bus: length and outer edge.
  packs: [number, number] | null;
  // A light truck is built in the size of a big one and brought to its own
  // at the end.
  scale?: Scale;
}

function heavyInput(layout: CarLayout): HeavyInput | undefined {
  const { heavy, parts } = layout;
  if (!heavy?.plan) return undefined;
  const box = parts.find((p) => p.id === "cargo-box");
  const pack = parts.find((p) => p.id === "hv-battery");
  const lamp = parts.find((p) => p.id === "tail-light-1");
  const bus = heavy.kind === "citybus" || heavy.kind === "coach";
  return {
    kind: heavy.kind,
    cab: heavy.cab,
    plan: heavy.plan,
    wheels: layout.wheels.filter((w) => w.center[2] > 0).map((w) => ({ x: w.center[0], z: w.center[2], width: w.width, front: w.front })),
    cargo: box ? [box.center[0] - box.size[0] / 2, box.center[0] + box.size[0] / 2, box.center[1] - box.size[1] / 2, box.center[1] + box.size[1] / 2, box.size[2] / 2] : null,
    lamp: lamp ? [...lamp.center, ...lamp.size] : null,
    packs: bus && pack ? [pack.size[0], Math.abs(pack.center[2]) + pack.size[2] / 2] : null,
  };
}

export function bodyInput(layout: CarLayout): BodyInput {
  if (layout.heavy?.body) return layout.heavy.body;
  const { hull, shape, frontAxle, rearAxle } = layout;
  const at = (front: boolean) => [...new Set(layout.wheels.filter((w) => w.front === front && !w.tucked).map((w) => w.center[0]))];
  return { length: hull.length, width: hull.width, height: hull.height, profile: hull.profile, shape, frontAxle, rearAxle, arches: { front: at(true), rear: at(false) }, wheel: layout.wheels[0]!.radius, heavy: heavyInput(layout) };
}

export const hullOf = (b: BodyInput): Hull => makeHull(b.length, b.width, b.height, b.profile);
