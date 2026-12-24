import { describe, expect, it } from "vitest";
import type { Level } from "../api/types";
import { gradeOf, rate } from "./rating";

const times = (n: number, level: Level) => Array<Level>(n).fill(level);

describe("rate", () => {
  // The same cases as each_colour_has_its_own_range in common.rs.
  it("gives each colour its own range", () => {
    const of = (levels: Level[]) => {
      const { score, grade } = rate(levels);
      return [score, grade];
    };
    expect(of([])).toEqual([100, 0]);
    expect(of([0, 1])).toEqual([97, 0]);
    expect(of(times(9, 1))).toEqual([85, 0]);
    expect(of([2])).toEqual([84, 1]);
    expect(of([2, 2, 1])).toEqual([73, 1]);
    expect(of(times(7, 2))).toEqual([50, 1]);
    expect(of([3])).toEqual([49, 2]);
    expect(of([3, 3, 2])).toEqual([28, 2]);
    expect(of(times(5, 3))).toEqual([0, 2]);
  });

  it("finds the colour again from a stored score", () => {
    expect([100, 85, 84, 50, 49, 0].map(gradeOf)).toEqual([0, 0, 1, 1, 2, 2]);
  });
});
