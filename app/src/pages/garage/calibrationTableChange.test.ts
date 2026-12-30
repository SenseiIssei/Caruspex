// Applying, restoring and deleting a calibration curve save the garage first,
// and ask before a table edited by hand is replaced.
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageCar } from "../../api";

type Table = [number, number][];
const m = vi.hoisted(() => ({ call: vi.fn(), confirm: vi.fn() }));
vi.mock("../../api", () => ({ call: m.call, on: () => () => undefined }));
vi.mock("../../components/Modal", () => ({ confirm: m.confirm }));
vi.mock("../../components/Toast", () => ({ toast: vi.fn() }));

const { garageStore, setLookupTable, setNote } = await import("../../state/garage");
const { changeCalibrationTable } = await import("./calibrationTableChange");

const original: Table = [[0, 0], [100, 100]];
const fitted: Table = [[0, 0], [100, 50]];
const hand: Table = [[0, 5], [100, 90]];

let saved: GarageCar[];
let failSave = false;
let conflict = false;

const tables = () => garageStore.get().cars[0]!.lookupTables;
const commands = () => m.call.mock.calls.map((c) => c[0] as string);

beforeEach(() => {
  vi.useFakeTimers();
  failSave = false;
  conflict = false;
  const car: GarageCar = {
    id: "car-1",
    vin: "",
    name: "Van",
    description: "",
    bodyStyle: 0,
    note: "",
    firstSeen: "",
    lastSeen: "",
    checks: [],
    trips: [],
    fuel: [],
    services: [],
    lookupTables: { fuel_level: structuredClone(original) },
  };
  saved = [structuredClone(car)];
  garageStore.set({ cars: [car], loaded: true, locked: false });
  m.confirm.mockReset();
  m.call.mockReset();
  m.call.mockImplementation(async (command: string, args: any) => {
    if (command === "garage_save") {
      if (failSave && args.calibrationChange) throw new Error("No space left on device");
      saved = structuredClone(args.cars);
      return undefined;
    }
    if (
      command === "calibration_apply_proposal" ||
      command === "calibration_rollback_table" ||
      command === "calibration_delete_curve"
    ) {
      const before = args.car?.lookupTables?.fuel_level ?? null;
      const after = command === "calibration_apply_proposal" ? fitted : null;
      if (conflict && !args.approved) {
        return { id: null, conflict: true, before, after, copies: {} };
      }
      return {
        id: "change-1",
        conflict: false,
        before,
        after,
        copies: conflict ? { fuel_level_saved_1: before } : {},
      };
    }
    return undefined;
  });
});

const actions = [
  ["apply", "calibration_apply_proposal"],
  ["restore", "calibration_rollback_table"],
  ["delete", "calibration_delete_curve"],
] as const;

describe("changing the table of a calibration curve", () => {
  it("saves the new table together with a change that was not saved yet", async () => {
    setNote("car-1", "typed a moment ago");
    await expect(changeCalibrationTable("apply", "car-1", "fuel_level")).resolves.toBe(true);
    expect(saved[0]).toMatchObject({ note: "typed a moment ago", lookupTables: { fuel_level: fitted } });
    const save = m.call.mock.calls.find((c) => c[0] === "garage_save")!;
    expect(save[1].calibrationChange).toEqual({ carId: "car-1", curveName: "fuel_level", id: "change-1" });
    expect(commands()).not.toContain("calibration_cancel_table_change");
    await vi.advanceTimersByTimeAsync(1000);
  });

  it.each(actions)("%s goes back and keeps other changes when saving fails", async (action) => {
    failSave = true;
    setNote("car-1", "keep me");
    await expect(changeCalibrationTable(action, "car-1", "fuel_level")).rejects.toThrow("No space left on device");
    expect(tables()).toEqual({ fuel_level: original });
    expect(garageStore.get().cars[0]!.note).toBe("keep me");
    expect(commands()).toContain("calibration_cancel_table_change");
    await vi.advanceTimersByTimeAsync(1000);
    expect(saved[0]).toMatchObject({ note: "keep me", lookupTables: { fuel_level: original } });
  });

  it.each(actions)("%s asks before replacing a table edited by hand", async (action, command) => {
    setLookupTable("car-1", "fuel_level", hand);
    conflict = true;
    m.confirm.mockResolvedValueOnce(false);
    await expect(changeCalibrationTable(action, "car-1", "fuel_level")).resolves.toBe(false);
    expect(m.confirm).toHaveBeenCalledTimes(1);
    expect(tables()).toEqual({ fuel_level: hand });

    m.confirm.mockResolvedValueOnce(true);
    await expect(changeCalibrationTable(action, "car-1", "fuel_level")).resolves.toBe(true);
    const asked = m.call.mock.calls.filter((c) => c[0] === command);
    expect(asked[asked.length - 1]![1].approved).toEqual({ table: hand });
    expect(saved[0]!.lookupTables).toMatchObject({ fuel_level_saved_1: hand });
    await vi.advanceTimersByTimeAsync(1000);
  });

  it("does not replace a table that changed while the change was prepared", async () => {
    const implementation = m.call.getMockImplementation()!;
    m.call.mockImplementation(async (command: string, args: unknown) => {
      const result = await implementation(command, args);
      if (command === "calibration_apply_proposal") setLookupTable("car-1", "fuel_level", hand);
      return result;
    });
    await expect(changeCalibrationTable("apply", "car-1", "fuel_level")).rejects.toThrow("fuel_level");
    expect(tables()).toEqual({ fuel_level: hand });
    expect(commands()).toContain("calibration_cancel_table_change");
    await vi.advanceTimersByTimeAsync(1000);
  });

  it("writes an earlier save before the calibration change, and a later one after it", async () => {
    const order: string[] = [];
    let release: () => void = () => undefined;
    const implementation = m.call.getMockImplementation()!;
    let first = true;
    m.call.mockImplementation(async (command: string, args: any) => {
      if (command === "garage_save") {
        if (first) {
          first = false;
          order.push("earlier started");
          await new Promise<void>((resolve) => {
            release = resolve;
          });
          order.push("earlier ended");
        } else {
          order.push(args.calibrationChange ? "calibration" : "later");
        }
      }
      return implementation(command, args);
    });
    const { saveGarageNow } = await import("../../state/garage");
    saveGarageNow(() => undefined);
    const change = changeCalibrationTable("apply", "car-1", "fuel_level");
    await vi.advanceTimersByTimeAsync(10);
    setNote("car-1", "during the change");
    await vi.advanceTimersByTimeAsync(300);
    release();
    await change;
    await vi.advanceTimersByTimeAsync(1000);
    expect(order.slice(0, 3)).toEqual(["earlier started", "earlier ended", "calibration"]);
    expect(saved[0]).toMatchObject({ note: "during the change", lookupTables: { fuel_level: fitted } });
  });
});
