// What the body is built from, as plain numbers: they go to the worker that
// computes the mesh, so nothing in here may be a function.
import { makeHull, type CarLayout, type Hull } from "../layout";
import type { Profile, Shape } from "../shape";

export interface BodyInput {
  length: number;
  width: number;
  height: number;
  profile: Profile;
  shape: Shape;
  frontAxle: number;
  rearAxle: number;
  // Radius of the wheels.
  wheel: number;
}

export function bodyInput(layout: CarLayout): BodyInput {
  const { hull, shape, frontAxle, rearAxle } = layout;
  return { length: hull.length, width: hull.width, height: hull.height, profile: hull.profile, shape, frontAxle, rearAxle, wheel: layout.wheels[0]!.radius };
}

export const hullOf = (b: BodyInput): Hull => makeHull(b.length, b.width, b.height, b.profile);
