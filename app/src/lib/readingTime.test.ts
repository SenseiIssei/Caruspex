import { describe, expect, it } from "vitest";
import { ReadingTime } from "./readingTime";

describe("the time of a reading", () => {
  it("rounds sent together keep their distance", () => {
    const time = new ReadingTime();
    const rows = [{ time: 5 }, { time: 5.02 }, { time: 5.04 }];
    const at = time.of(rows, 9000);
    expect(rows.map((r) => Math.round(at(r)))).toEqual([8960, 8980, 9000]);
  });

  it("an event that arrives late or early does not move the readings", () => {
    const time = new ReadingTime();
    time.of([{ time: 5 }], 9000);
    const at = time.of([{ time: 5.08 }, { time: 5.1 }], 9400);
    expect(Math.round(at({ time: 5.1 }))).toBe(9100);
  });

  it("starts anew after a jump of the clock", () => {
    const time = new ReadingTime();
    time.of([{ time: 5 }], 9000);
    expect(time.of([{ time: 6 }], 60000)({ time: 6 })).toBe(60000);
  });
});
