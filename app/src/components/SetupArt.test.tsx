// The sketch shows a car with the steering wheel on the left. The note about
// the other side belongs to places in the driver's footwell only.
import { expect, it } from "vitest";
import { inDriverFootwell } from "./SetupArt";

it("knows which marked places change with the steering wheel", () => {
  const places = (spot: number) => Array.from({ length: 11 }, (_, i) => i).filter((l) => inDriverFootwell(l, spot));
  // Without an exact spot: unknown, under the dashboard, column, footwell, fuse box.
  // Location 10 is a motorcycle, which has its own drawing.
  expect(places(0)).toEqual([0, 1, 2, 3, 4, 10]);
  // An exact spot decides alone, here the console and the passenger side.
  expect(places(7)).toEqual([]);
  expect(places(9)).toEqual([]);
  expect(places(5)).toHaveLength(11);
});
