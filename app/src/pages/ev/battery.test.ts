import { expect, it } from "vitest";
import { inVolts } from "./battery";

it("reads cells in millivolts as volts", () => {
  expect(inVolts(3712, "mV")).toBe(3.712);
  expect(inVolts(3.7, "V")).toBe(3.7);
});
