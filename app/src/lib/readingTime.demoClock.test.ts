import { describe, expect, it } from "vitest";
import { ReadingTime } from "./readingTime";
import { formatRunTime, parseRate } from "../shell/DemoClockControl";

describe("reading times with the demo clock", () => {
  it("keeps the distances of the core when the core runs ahead", () => {
    const time = new ReadingTime();
    time.of([{ time: 5 }], 9000, true);
    // An idle skip moved the core on by 30 s while the page clock stood.
    const at = time.of([{ time: 35 }, { time: 35.5 }], 9100, true);
    expect(Math.round(at({ time: 35 }))).toBe(39000);
    expect(Math.round(at({ time: 35.5 }))).toBe(39500);
  });

  it("anchors again when a reading is earlier than the one before", () => {
    const time = new ReadingTime();
    time.of([{ time: 50 }], 9000, true);
    const at = time.of([{ time: 2 }], 20000, true);
    expect(at({ time: 2 })).toBe(20000);
  });

  it("without the demo clock a jump of the page clock still anchors again", () => {
    const time = new ReadingTime();
    time.of([{ time: 5 }], 9000);
    expect(time.of([{ time: 6 }], 60000)({ time: 6 })).toBe(60000);
  });
});

describe("the rate typed in the clock panel", () => {
  it("takes finite numbers above 0", () => {
    expect(parseRate("0.5")).toBe(0.5);
    expect(parseRate("2,5")).toBe(2.5);
    expect(parseRate("100")).toBe(100);
  });

  it("rejects 0, negative, empty and nonfinite values", () => {
    for (const text of ["0", "-1", "", "abc", "Infinity"]) expect(parseRate(text)).toBeNull();
  });

  it("shows run time as h:mm:ss.s", () => {
    expect(formatRunTime(0)).toBe("0:00:00,0");
    expect(formatRunTime(3723.25)).toBe("1:02:03,3");
  });
});
