// What the detailed parts are built from: the layout as plain data, without
// what they do not look at, so it can go to a worker.
import { makeHull, type CarLayout, type Wheel } from "../layout";
import { envelope } from "../moto";

type Needed = Pick<CarLayout, "vehicle" | "shape" | "frontAxle" | "rearAxle" | "wheels" | "parts" | "tubes" | "moto" | "heavy" | "size">;

export interface PartsInput extends Needed {
  hull: Pick<CarLayout["hull"], "length" | "width" | "height" | "profile">;
}

export function partsInput(layout: CarLayout): PartsInput {
  const { vehicle, shape, frontAxle, rearAxle, wheels, parts, tubes, moto, heavy, size, hull } = layout;
  return { vehicle, shape, frontAxle, rearAxle, wheels, parts, tubes, moto, heavy, size, hull: { length: hull.length, width: hull.width, height: hull.height, profile: hull.profile } };
}

// The layout the builders see: everything a part may ask for.
export type PartsLayout = Needed & { hull: CarLayout["hull"] };

export function partsLayout(input: PartsInput): PartsLayout {
  const { length, width, height, profile } = input.hull;
  return { ...input, hull: input.vehicle === "moto" ? envelope(length, width, height, profile) : makeHull(length, width, height, profile) };
}

// The wheels of an axle share their geometry, left and right mirrored.
export const wheelKey = (w: Wheel) => `${w.front}|${w.radius}|${w.width}|${w.dual ?? false}|${w.driven}|${Math.abs(w.center[2]).toFixed(3)}`;
