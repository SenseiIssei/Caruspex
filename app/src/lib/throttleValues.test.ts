// A percent value is only the throttle in the blocks of the basic setting.
import { expect, it } from "vitest";
import { throttleValues } from "./throttleValues";

const rows = [
  { unit: "1/min", value: 850 },
  { unit: "%", value: 95 },
];

it("takes the angle from the throttle blocks alone", () => {
  expect(throttleValues(60, rows)).toEqual({ angle: 95, rpm: 850 });
  expect(throttleValues(98, [{ unit: "°", value: 3 }])).toEqual({ angle: 3, rpm: null });
  // Boost control: 95 % is a duty cycle.
  expect(throttleValues(118, rows)).toEqual({ angle: null, rpm: 850 });
});
