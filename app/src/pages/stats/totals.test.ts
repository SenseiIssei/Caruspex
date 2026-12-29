import { expect, it } from "vitest";
import { Totals } from "./totals";

const PETROL = 1;
const DIESEL = 2;

// One reading a second.
function drive(t: Totals, from: number, to: number, values: Record<number, number>) {
  for (let s = from; s <= to; s++) for (const [pid, value] of Object.entries(values)) t.add(Number(pid), value, s * 1000);
}

it("adds up the distance", () => {
  const t = new Totals();
  drive(t, 0, 3600, { 0x0d: 90 });
  expect(t.distanceKm).toBeCloseTo(90, 6);
  expect(t.litres(PETROL)).toBeUndefined();
});

it("takes the fuel rate of the engine and not the air mass of a diesel", () => {
  const t = new Totals();
  drive(t, 0, 3600, { 0x5e: 5, 0x10: 40 });
  // From the air mass alone it would be about 12 litres.
  expect(t.litres(DIESEL)).toBeCloseTo(5, 6);
});

it("works it out from the air mass when the car names no rate", () => {
  const t = new Totals();
  drive(t, 0, 3600, { 0x10: 3 });
  expect(t.litres(PETROL)).toBeCloseTo((3 * 3600) / 14.7 / 745, 6);
  expect(t.litres(DIESEL)).toBeCloseTo((3 * 3600) / 14.5 / 832, 6);
});

it("goes on with the air mass when the rate stops", () => {
  const t = new Totals();
  drive(t, 0, 10, { 0x5e: 3.6, 0x10: 3 });
  drive(t, 11, 20, { 0x10: 3 });
  // 10 s of rate, then the air mass from 6 s after the last rate on.
  expect(t.litres(PETROL)).toBeCloseTo(0.01 + (3 * 5) / 14.7 / 745, 9);
});

it("counts nothing over a pause", () => {
  const t = new Totals();
  t.add(0x5e, 5, 0);
  t.add(0x5e, 5, 60_000);
  expect(t.litres(PETROL)).toBe(0);
});

it("takes only the measured time for the flow per hour and the duration", () => {
  const t = new Totals();
  drive(t, 0, 60, { 0x5e: 0.8 });
  // Ten minutes without a measurement, then another minute.
  drive(t, 660, 720, { 0x5e: 0.8 });
  expect(t.measuredMs).toBe(120_000);
  expect(t.litresPerHour(PETROL)).toBeCloseTo(0.8, 6);
});
