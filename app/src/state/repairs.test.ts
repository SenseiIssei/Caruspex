import { beforeEach, describe, expect, it } from "vitest";
import type { FaultRow, RepairCheckRow } from "../api";
import { findCar, garageStore, importGarage, serialiseGarage, touchCar } from "./garage";
import { forgetCleared, noteCleared, noteReturned, repairRows } from "./repairs";

const VIN = "WVWZZZ1KZ6W000001";

const fault = (code: string, permanent = false): FaultRow => ({
  code,
  kind: "",
  text: `text ${code}`,
  throttleRelated: false,
  stored: !permanent,
  permanent,
  ecu: "",
});
const day = (n: number) => `2026-12-0${n}T10:00:00`;
const cleared = () => findCar(VIN)!.cleared!;
const check = (more: Partial<RepairCheckRow> = {}): RepairCheckRow => ({ distanceKm: 80, warmUps: 0, tests: [], ...more });
const states = (faults: FaultRow[], more: Partial<RepairCheckRow> = {}) =>
  repairRows(cleared(), faults, check(more)).map((r) => [r.code, r.state]);

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true, locked: false });
  touchCar(VIN, "Golf", "", 0);
});

describe("the codes of the last clearing", () => {
  it("stay with the car, each once, and clearing nothing notes nothing", () => {
    noteCleared(VIN, [], day(1));
    expect(findCar(VIN)!.cleared).toBeUndefined();
    noteCleared(VIN, [fault("P0420"), fault("P0420", true)], day(1));
    expect(cleared()).toEqual({ when: day(1), codes: [{ code: "P0420", text: "text P0420" }] });
  });

  it("note the first return, but a permanent code only outlived the clearing", () => {
    noteCleared(VIN, [fault("P0420"), fault("P0171")], day(1));
    noteReturned(VIN, [fault("P0420", true), fault("P0300")], day(2));
    expect(cleared().codes.some((c) => c.back)).toBe(false);
    noteReturned(VIN, [fault("P0171")], day(3));
    noteReturned(VIN, [fault("P0171")], day(4));
    expect(cleared().codes.map((c) => c.back)).toEqual([undefined, day(3)]);
  });

  it("start anew with the next clearing, those of the one before stay", () => {
    noteCleared(VIN, [fault("P0420"), fault("P0171")], day(1));
    noteReturned(VIN, [fault("P0171")], day(2));
    noteCleared(VIN, [fault("P0171")], day(3));
    expect(cleared()).toEqual({
      when: day(3),
      codes: [
        { code: "P0420", text: "text P0420" },
        { code: "P0171", text: "text P0171" },
      ],
    });
  });

  it("go when the owner says so, and come back with a backup", () => {
    noteCleared(VIN, [fault("P0420")], day(1));
    const backup = serialiseGarage();
    forgetCleared(VIN);
    expect(findCar(VIN)).not.toHaveProperty("cleared");
    importGarage(backup);
    expect(cleared().when).toBe(day(1));
    // The newer clearing wins.
    noteCleared(VIN, [fault("P0171")], day(2));
    importGarage(backup);
    expect(cleared().when).toBe(day(2));
  });
});

describe("the judgement", () => {
  beforeEach(() => noteCleared(VIN, [fault("P0420"), fault("P0171")], day(1)));

  it("waits for the self test of a code, driving alone does not count", () => {
    const test = { code: "P0420", test: "Catalyst", complete: false };
    expect(states([], { warmUps: 9, tests: [test] })).toEqual([["P0420", "open"], ["P0171", "holds"]]);
    expect(states([], { warmUps: 0, tests: [{ ...test, complete: true }] })).toEqual([["P0420", "holds"], ["P0171", "early"]]);
  });

  it("asks for three warm-ups where a code is watched all the time", () => {
    expect(states([], { warmUps: 2 })[1]).toEqual(["P0171", "early"]);
    expect(states([], { warmUps: 3 })[1]).toEqual(["P0171", "holds"]);
    expect(states([], { warmUps: null })[1]).toEqual(["P0171", "unknown"]);
  });

  it("never calls a code repaired that is back or still permanent", () => {
    noteReturned(VIN, [fault("P0171")], day(2));
    const tests = [{ code: "P0420", test: "Catalyst", complete: true }];
    // Gone again by itself: it did come back.
    expect(states([fault("P0420", true)], { warmUps: 40, tests })).toEqual([["P0420", "permanent"], ["P0171", "back"]]);
  });
});
