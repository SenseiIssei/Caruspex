import { describe, expect, it } from "vitest";
import type { CustomRow, PidInfo } from "../../api";
import { canStandIn } from "./ValueDialog";

const row = (flags: Partial<CustomRow> = {}): CustomRow => ({
  key: 0x100007,
  name: "Fuel Mode",
  shortName: "FM",
  unit: "",
  pack: "",
  source: "",
  request: "2216C2",
  header: "C410F1",
  ...flags,
});

const pid = (isText: boolean, unit = ""): PidInfo =>
  ({ key: 3, pid: 3, sub: 0, name: "Status", unit, isText }) as PidInfo;

describe("value dialog stand-ins", () => {
  it("offers a text standard PID for a custom text value before any live reading", () => {
    expect(canStandIn(row({ isText: true }), pid(true), undefined)).toBe(true);
    expect(canStandIn(row(), pid(true), undefined)).toBe(false);
  });

  it("keeps recognising text from a live reading of an older custom value", () => {
    expect(canStandIn(row(), pid(true), "open")).toBe(true);
    expect(canStandIn(row({ unit: "%" }), pid(false, "%"), "open")).toBe(true);
  });

  it("still offers numeric standard PIDs by compatible units", () => {
    expect(canStandIn(row({ unit: "%" }), pid(false, "%"), undefined)).toBe(true);
  });
});
