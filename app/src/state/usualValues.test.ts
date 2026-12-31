import { beforeEach, expect, it } from "vitest";
import type { UsualRow } from "../api";
import { addUsual, garageStore, touchCar } from "./garage";
import { importGarage, serialiseGarage } from "./garageBackup";
import { FIRST, MAX_USUAL, compareUsual } from "./usualValues";

const VIN = "WVWZZZ1KZ6W000001";
const NAMES: Record<number, [string, string]> = { 0x0c: ["Engine speed", "1/min"], 0x07: ["Long term trim", "%"], 0x42: ["Voltage", "V"] };
const rows = (values: Record<number, number>): UsualRow[] =>
  Object.entries(values).map(([pid, value]) => ({ pid: Number(pid), name: NAMES[Number(pid)]![0], unit: NAMES[Number(pid)]![1], value }));

const day = (n: number) => `2026-${String(1 + Math.floor(n / 28)).padStart(2, "0")}-${String(1 + (n % 28)).padStart(2, "0")}T10:00:00`;
const kept = () => garageStore.get().cars[0]!.usual;
// A check a day with this long term trim.
const trims = (...values: number[]) => values.forEach((v, i) => addUsual(VIN, rows({ 0x07: v }), day(i)));
const last = (v: number) => compareUsual(kept(), rows({ 0x07: v }))[0]!;

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true, locked: false });
  touchCar(VIN, "Golf", "", 0);
});

it("says nothing about what is usual before three checks", () => {
  trims(1, 2, 14);
  expect(last(14)).toMatchObject({ value: 14, different: false });
  expect(last(14).usual).toBeUndefined();
});

it("sees a value that crept away from the first checks", () => {
  // Half a point a check: against the ones just before never worth a word.
  const creeping = Array.from({ length: 30 }, (_, i) => 1 + i / 2);
  trims(...creeping);
  expect(kept()).toHaveLength(MAX_USUAL);
  expect(kept()!.slice(0, FIRST).map((x) => x.values[0x07])).toEqual([1, 1.5, 2, 2.5, 3]);
  expect(last(creeping.at(-1)!)).toMatchObject({ usual: 2, different: true });
});

it("leaves alone what moves anyway", () => {
  const seen = (now: Record<number, number>) => {
    for (let i = 0; i < 4; i++) addUsual(VIN, rows({ 0x0c: 780 + i * 10, 0x42: 14.1 }), day(i));
    addUsual(VIN, rows(now), day(4));
    return compareUsual(kept(), rows(now)).map((x) => x.different);
  };
  expect(seen({ 0x0c: 870, 0x42: 13.8 })).toEqual([false, false]);
  expect(seen({ 0x0c: 990, 0x42: 13.1 })).toEqual([true, true]);
  // A value that scattered by twelve points from the start.
  trims(-6, 6, 0, 1, 11);
  expect(last(11).different).toBe(false);
});

it("keeps one entry for a check that was repeated, and none without a warm idling engine", () => {
  addUsual(VIN, rows({ 0x07: 1 }), "2026-01-01T10:00:00");
  addUsual(VIN, rows({ 0x07: 2 }), "2026-01-01T10:05:00");
  addUsual(VIN, [], "2026-01-02T10:00:00");
  expect(kept()).toEqual([{ when: "2026-01-01T10:05:00", values: { 7: 2 } }]);
});

it("comes back with a backup, each check once", () => {
  trims(1, 2, 3);
  const backup = serialiseGarage();
  const before = kept();
  importGarage(backup);
  expect(kept()).toEqual(before);
  garageStore.set({ cars: [], loaded: true, locked: false });
  importGarage(backup);
  expect(kept()).toEqual(before);
});
