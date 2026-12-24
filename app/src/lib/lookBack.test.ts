import { describe, expect, it } from "vitest";
import { LONGEST, LookBack, RING } from "./lookBack";

describe("the last minutes of live values", () => {
  it("gives back what was read, counted from its first reading", () => {
    const back = new LookBack();
    expect(back.empty).toBe(true);
    expect(back.last().length).toBe(0);
    back.push(1000, 0x0c, "Engine speed", 800, "1/min");
    back.push(1000.5, 0x05, "Coolant", 90, "°C");
    const last = back.last();
    expect(last.length).toBe(2);
    expect(last.at(0)).toEqual({ seconds: 0, pid: 0x0c, name: "Engine speed", value: 800, unit: "1/min" });
    expect(last.at(1)).toEqual({ seconds: 0.5, pid: 0x05, name: "Coolant", value: 90, unit: "°C" });
  });

  it("keeps the newest readings in order and never grows", () => {
    const back = new LookBack();
    back.push(0, 1, "a", 0, "");
    const bytes = back.bytes();
    const all = RING * 2 + 77;
    for (let i = 1; i < all; i++) back.push(i / 100, 1, "a", i, "");
    const last = back.last();
    expect(last.length).toBe(RING);
    expect(last.at(0).value).toBe(all - RING);
    expect(last.at(RING - 1).value).toBe(all - 1);
    expect(last.at(RING - 1).seconds).toBeCloseTo((RING - 1) / 100, 1);
    expect(back.bytes()).toBe(bytes);
    expect(bytes).toBeLessThanOrEqual(512 * 1024);
  });

  it("leaves out what is older than ten minutes", () => {
    const back = new LookBack();
    for (let t = 0; t <= LONGEST + 100; t += 10) back.push(t, 1, "a", t, "");
    expect(back.last().at(0)).toMatchObject({ seconds: 0, value: 100 });
  });

  it("forgets everything for another car", () => {
    const back = new LookBack();
    back.push(5, 1, "a", 1, "");
    back.clear();
    expect([back.empty, back.bytes(), back.last().length]).toEqual([true, 0, 0]);
  });
});
