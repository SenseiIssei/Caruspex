import { beforeEach, describe, expect, it } from "vitest";
import type { FaultRow, RepairCheckRow } from "../api";
import { findCar, garageStore, touchCar } from "./garage";
import { importGarage, serialiseGarage } from "./garageBackup";
import { answerFor, forgetCleared, forgetRepair, noteCleared, noteHolds, noteRepair, noteReturned, noteShared, repairRows } from "./repairs";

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

describe("what a fault was in the end", () => {
  const repairs = () => findCar(VIN)!.repairs ?? [];
  beforeEach(() => noteCleared(VIN, [fault("P0171"), fault("P0420")], day(1)));

  it("is kept once per clearing, and a later one gets its own", () => {
    noteRepair(VIN, { code: "P0171", part: "sensor" }, day(2));
    noteRepair(VIN, { code: "P0171", part: "hose", note: "Riss" }, day(3));
    expect(repairs()).toEqual([{ when: day(3), code: "P0171", part: "hose", note: "Riss" }]);
    noteCleared(VIN, [fault("P0171")], day(4));
    expect(answerFor(findCar(VIN), "P0171")).toBeUndefined();
    noteRepair(VIN, { code: "P0171", part: "air_mass" }, day(5));
    expect(repairs().map((r) => r.part)).toEqual(["hose", "air_mass"]);
  });

  it("notes that it holds, or that the code came back all the same", () => {
    noteRepair(VIN, { code: "P0171", part: "hose" }, day(2));
    noteRepair(VIN, { code: "P0420", part: "catalyst" }, day(2));
    noteHolds(VIN, ["P0171", "P0300"]);
    expect(repairs().map((r) => [r.code, r.holds])).toEqual([["P0171", true], ["P0420", undefined]]);
    forgetCleared(VIN);
    noteReturned(VIN, [fault("P0420")], day(6));
    expect(repairs().map((r) => [r.code, r.back])).toEqual([["P0171", undefined], ["P0420", day(6)]]);
  });

  it("comes through a backup, without what is damaged, and can be deleted", () => {
    noteRepair(VIN, { code: "P0171", part: "hose", brand: "VW", model: "Golf", year: 2006 }, day(2));
    const file = JSON.parse(serialiseGarage()) as { cars: { repairs: unknown[] }[] };
    file.cars[0]!.repairs.push({ when: day(3), code: 7, part: "hose" }, null, { when: day(3), code: "P0420", part: "catalyst", year: "x", holds: 1 });
    importGarage(JSON.stringify(file));
    expect(repairs()).toEqual([
      { when: day(2), code: "P0171", part: "hose", brand: "VW", model: "Golf", year: 2006 },
      { when: day(3), code: "P0420", part: "catalyst" },
    ]);
    noteShared(VIN, repairs()[0]!);
    expect(repairs()[0]!.shared).toBe(true);
    for (const r of repairs()) forgetRepair(VIN, r);
    expect(findCar(VIN)!.repairs).toBeUndefined();
  });
});

it("nothing is said about a repair while the fault memory is unread", () => {
  noteCleared(VIN, [fault("P0420")], day(1));
  const done = check({ distanceKm: 500, warmUps: 20 });
  expect(repairRows(cleared(), [], done)).toHaveLength(1);
  expect(repairRows(cleared(), null, done)).toEqual([]);
});
