// The battery page and the used car check show the same number.
import { expect, it } from "vitest";
import { batteryCharge, batteryHealth, cellSpread, inVolts } from "./battery";

const of = (values: Record<string, number>) => new Map(Object.entries(values));

it("takes the health the battery computer names before one worked out", () => {
  expect(batteryHealth(of({ SOH: 91, "SOH LBC": 88, "Full kWh": 30, "BOL kWh": 40 }))).toBe(91);
  expect(batteryHealth(of({ "SOH LBC": 88, "Full kWh": 30, "BOL kWh": 40 }))).toBe(88);
  expect(batteryHealth(of({ "Full kWh": 30, "BOL kWh": 40 }))).toBe(75);
  expect(batteryHealth(of({ "Full kWh": 30, "BOL kWh": 0 }))).toBeUndefined();
  expect(batteryHealth(of({ "Full kWh": 30 }))).toBeUndefined();
});

it("shows a charge that only the battery computer gives", () => {
  expect(batteryCharge(of({ "SOC LBC": 64 }))).toBe(64);
  expect(batteryCharge(of({ "SOC BMS": 70, "SOC LBC": 64 }))).toBe(70);
  expect(batteryCharge(of({ "SOC display": 0, SOC: 5 }))).toBe(0);
  expect(batteryCharge(of({}))).toBeUndefined();
});

it("knows the spread of the cells without the highest and the lowest", () => {
  expect(cellSpread(of({ "Cell V diff": 0.02 }))).toBe(0.02);
  expect(cellSpread(of({ "Cell V diff": 0.02, "Cell V max": 4, "Cell V min": 3 }))).toBe(0.02);
  expect(cellSpread(of({ "Cell V max": 4, "Cell V min": 3.5 }))).toBe(0.5);
  expect(cellSpread(of({ "Cell V max": 4 }))).toBeUndefined();
});

it("takes a zero of a battery computer that has not measured yet for no value", () => {
  expect(batteryHealth(of({ SOH: 0 }))).toBeUndefined();
  expect(batteryHealth(of({ SOH: 0, "SOH LBC": 88 }))).toBe(88);
  expect(batteryHealth(of({ "Full kWh": 0, "BOL kWh": 40 }))).toBeUndefined();
  expect(cellSpread(of({ "Cell V max": 3.9, "Cell V min": 0 }))).toBeUndefined();
  expect(cellSpread(of({ "Cell V diff": 0 }))).toBe(0);
});

it("reads cells in millivolts as volts", () => {
  expect(inVolts(3712, "mV")).toBe(3.712);
  expect(inVolts(3.7, "V")).toBe(3.7);
});
