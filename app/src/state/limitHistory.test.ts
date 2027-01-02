import { beforeEach, describe, expect, it } from "vitest";
import type { MonitorRow } from "../api";
import { addLimits, garageStore, touchCar } from "./garage";
import { importGarage, serialiseGarage } from "./garageBackup";
import { MAX_READINGS, headroom, limitTrends } from "./limitHistory";

const VIN = "WVWZZZ1KZ6W000001";

const row = (id: string, value: number, more: Partial<MonitorRow> = {}): MonitorRow => ({
  id,
  name: `test ${id}`,
  component: "Catalyst bank 1",
  value,
  minimum: 0,
  maximum: 1,
  unit: "",
  hasMinimum: true,
  hasMaximum: true,
  passed: true,
  ...more,
});

const day = (n: number) => `2026-12-${String(n).padStart(2, "0")}T10:00:00`;
const limits = () => garageStore.get().cars[0]!.limits;
// One reading a day with a single test.
const days = (...values: number[]) => values.forEach((v, i) => addLimits(VIN, [row("21:80", v)], day(i + 1)));
const first = () => limitTrends(limits())[0]!;

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true, locked: false });
  touchCar(VIN, "Golf", "", 0);
});

describe("the stored component tests", () => {
  it("keep one value per reading and a gap where a test had no result", () => {
    addLimits(VIN, [row("21:80", 0.2), row("01:05", 0.3)], day(1));
    addLimits(VIN, [row("21:80", 0.25), row("01:05", 0, { maximum: 0 }), row("31:87", -40, { minimum: -40, maximum: -40, unit: "°C" })], day(2));
    addLimits(VIN, [row("21:80", 0.25), row("41:80", 0.5)], day(3));
    expect(limits()!.times).toEqual([day(1), day(2), day(3)]);
    expect(limits()!.tests.map((x) => [x.id, x.values])).toEqual([
      ["21:80", [0.2, 0.25, 0.25]],
      ["01:05", [0.3, null, null]],
      ["41:80", [null, null, 0.5]],
    ]);
  });

  it("leave out misfire counters, empty results and a reading without news", () => {
    addLimits(VIN, [row("A2:0C", 12, { maximum: 65535 }), row("3C:80", 0, { maximum: 0 })], day(1));
    expect(limits()).toBeUndefined();
    days(0.2, 0.2, 0.2);
    expect(limits()!.times).toEqual([day(1)]);
  });

  it("leave out constants and a monitor that sent only zeros", () => {
    const zeros = [row("81:D1", 0, { maximum: 1.29 }), row("81:D3", 0, { minimum: 0.71, maximum: 1.999, passed: false })];
    addLimits(VIN, [row("02:03", 0.3, { minimum: 0.3, maximum: 0.3 }), ...zeros, row("21:80", 0)], day(1));
    expect(limits()!.tests.map((x) => x.id)).toEqual(["21:80"]);
  });

  it("lose nothing old to readings that brought only some of the tests", () => {
    const both = [row("21:80", 0.2), row("01:05", 0.3)];
    addLimits(VIN, both, day(1));
    for (let n = 2; n < 28; n += 2) {
      addLimits(VIN, [both[0]!], day(n));
      addLimits(VIN, both, day(n + 1));
    }
    expect(limits()!.times).toEqual([day(1)]);
  });

  it("start anew for a test with other limits", () => {
    days(0.2, 0.3);
    addLimits(VIN, [row("21:80", 0.3, { maximum: 0.8 })], day(3));
    expect(limits()!.tests[0]!.values).toEqual([null, null, 0.3]);
    expect(limits()!.tests[0]!.max).toBe(0.8);
  });

  it("stay bounded", () => {
    for (let i = 0; i < MAX_READINGS + 5; i++) addLimits(VIN, [row("21:80", i / 100)], `2026-12-01T10:00:${String(i).padStart(2, "0")}`);
    addLimits(VIN, [row("01:05", 0.5)], day(2));
    expect(limits()!.times).toHaveLength(MAX_READINGS);
    for (const test of limits()!.tests) expect(test.values).toHaveLength(MAX_READINGS);
  });

  it("come back from a backup, each reading once and in order", () => {
    days(0.2, 0.3, 0.4);
    const backup = serialiseGarage();
    const all = limits();
    garageStore.set({ cars: [] });
    importGarage(backup);
    expect(limits()).toEqual(all);
    importGarage(backup);
    expect(limits()).toEqual(all);
    garageStore.set({ cars: [] });
    touchCar(VIN, "Golf", "", 0);
    addLimits(VIN, [row("21:80", 0.45)], day(4));
    importGarage(backup);
    expect(limits()!.times).toEqual([day(1), day(2), day(3), day(4)]);
    expect(limits()!.tests[0]!.values).toEqual([0.2, 0.3, 0.4, 0.45]);
  });
});

describe("the way to the limit", () => {
  it("is measured against the nearer limit, and zero is none", () => {
    expect(headroom({ min: 0, max: 0.5 }, 0.1)).toBeCloseTo(0.8);
    expect(headroom({ min: 600, max: 1100 }, 812)).toBeCloseTo(212 / 250);
    expect(headroom({ min: 1, max: 327 }, 2)).toBeCloseTo(1);
    expect(headroom({ max: 0.5 }, 0.6)).toBeLessThan(0);
    expect(headroom({ min: 0, max: 0 }, 3)).toBeNull();
    expect(headroom({}, 3)).toBeNull();
  });

  it("is reported when it shrinks with each of three results", () => {
    days(0.5, 0.6, 0.72);
    expect(first()).toMatchObject({ shrinking: true, failed: false });
  });

  it("is not reported for two results, scatter, small steps or much room", () => {
    for (const values of [[0.5, 0.72], [0.72, 0.6, 0.7], [0.6, 0.61, 0.62], [0.1, 0.2, 0.4]]) {
      garageStore.set({ cars: [] });
      touchCar(VIN, "Golf", "", 0);
      days(...values);
      expect(first().shrinking, values.join()).toBe(false);
    }
  });

  it("starts again after a repair, and a repeated result is no new one", () => {
    days(0.5, 0.6, 0.72, 0.2);
    expect(first().shrinking).toBe(false);
    addLimits(VIN, [row("21:80", 0.2), row("01:05", 0.5)], day(5));
    expect(limitTrends(limits()).find((x) => x.test.id === "21:80")!.results).toHaveLength(4);
  });

  it("shows failed tests first", () => {
    addLimits(VIN, [row("01:05", 0.9), row("21:80", 1.2, { passed: false }), row("41:80", 0.1)], day(1));
    expect(limitTrends(limits()).map((x) => [x.test.id, x.failed])).toEqual([
      ["21:80", true],
      ["01:05", false],
      ["41:80", false],
    ]);
  });
});
