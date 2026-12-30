import { describe, expect, it } from "vitest";
import { mostUrgentFirst } from "./findings";

describe("findings of the start page", () => {
  it("puts the most severe fault of the same urgency first", () => {
    // Two confirmed faults of medium weight, a misfire, the lamp, open tests.
    const list = ["P0171", "P0420", "P0300", "lamp", "tests"];
    expect(mostUrgentFirst(list, [2, 2, 2, 2, 1], [2, 2, 3])).toEqual(["P0300", "P0171", "P0420", "lamp", "tests"]);
    expect(mostUrgentFirst(["a", "b"], [1, 2], [3, 1])).toEqual(["b", "a"]);
  });
});
