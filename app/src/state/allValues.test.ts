// The page with every value: what is on it and what the car is asked for.
import { describe, expect, it } from "vitest";
import type { BoardValue } from "../pages/board/values";
import { UNTRIED, askFor, sectionsOf, withoutEmptyParts } from "./allValues";
import { pidRef } from "./boards";
import { derivedBoardValues } from "./derivedCatalog";
import { carSettingBoardValues } from "./carSettings";

const pid = (key: number, of = key): BoardValue => ({ ref: pidRef(key), key, pid: of, name: `P${key}`, unit: "", group: "Engine" });
const own = (key: number, more: Partial<BoardValue> = {}): BoardValue => ({ ref: `pack|made|7E0|22${key}|v`, key, name: `C${key}`, unit: "", group: "Made", ...more });
const names = (list: { values: BoardValue[] }[]) => list.map((s) => s.values.map((v) => v.name));
const NONE = new Set<never>();

describe("every value of the car", () => {
  it("has what the car lists, the usual ones first, and the packs made for it below", () => {
    const values = [pid(0x04), pid(0x05), pid(0x0c), pid(0x2f), own(900), own(901, { off: true }), own(904, { twin: true }), own(902, { ref: "pack|other|7E0|22|v", group: "Other" }), own(903, { ref: "own|7E0|22|v", group: "Own" })];
    const sections = sectionsOf(values, [0x05, 0x0c, 0x04], new Set(["made"]), NONE);
    expect(names(sections)).toEqual([["P12", "P5", "P4"], ["C900"], ["C903"]]);
    expect(sections.map((s) => s.title)).toEqual(["", "Made", "Own"]);
  });

  it("leaves out what the car did not deliver, with every part of that answer", () => {
    const values = [pid(0x0c), pid(0x67), pid(0x167, 0x67), own(900)];
    expect(names(sectionsOf(values, [0x0c, 0x67], new Set(["made"]), new Set([0x67, 900])))).toEqual([["P12"]]);
  });

  it("has no settings from the garage, the car does not deliver them", () => {
    expect(names(sectionsOf([pid(0x0c), ...carSettingBoardValues()], [0x0c], NONE, NONE))).toEqual([["P12"]]);
  });

  it("has only the calculated values the car can have, and none of the garage", () => {
    const keys = (has: number[]) => sectionsOf(derivedBoardValues(), has, NONE, NONE).flatMap((x) => x.values.map((v) => v.key - 0x60000000));
    expect(keys([0x0c])).toEqual([]);
    expect(keys([0x0d])).toEqual([1, 2, 3]);
    expect(keys([0x2f])).toEqual([23]);
    expect(keys([0x0d, 0x10])).not.toContain(24);
    expect(keys([0x0d, 0x10, 0x2f])).toHaveLength(23);
  });

  it("guesses no standard values without a list of the car", () => {
    expect(sectionsOf([pid(0x0c)], [], NONE, NONE)).toEqual([]);
  });

  it("shows the parts of an answer that came, before that only the first", () => {
    const sections = sectionsOf([pid(0x67), pid(0x167, 0x67), pid(0x0c)], [0x0c, 0x67], NONE, NONE);
    expect(names(withoutEmptyParts(sections, () => false))).toEqual([["P12", "P103"]]);
    expect(names(withoutEmptyParts(sections, (key) => key === 0x167))).toEqual([["P12", "P359"]]);
  });

  it("asks once per answer, and only a few manufacturer values that never came", () => {
    const list = [pid(0x67), pid(0x167, 0x67), ...Array.from({ length: 20 }, (_, i) => own(900 + i))];
    const ask = askFor(list, (key) => key === 919);
    expect(ask.pids).toEqual([0x67]);
    expect(ask.custom).toEqual([...Array.from({ length: UNTRIED }, (_, i) => 900 + i), 919]);
  });
});
