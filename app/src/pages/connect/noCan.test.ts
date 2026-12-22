// A Toyota 4Runner of 2003 or 2004 must never be asked over CAN: which
// protocols the connection page hands over.
import { beforeAll, describe, expect, it } from "vitest";
import { call, type VehicleGenerationInfo } from "../../api";
import { ORDER_CAN_FIRST, ORDER_KLINE_FIRST, ORDER_WITHOUT_CAN, protocolOrderFor, startYear } from "./shared";

const overCan = (order: string) => /[6-9]/.test(order);
const FOUR_RUNNER = [{ vin: "WVWZZZ1JZ3W000001" }, { vin: "JTEBU14R030000001" }];
const nobody = { generation: null, year: 2010, truck: false };

describe("a car that must never be asked over CAN", () => {
  let g: VehicleGenerationInfo;
  beforeAll(async () => {
    const list = await call("catalog_generations", { brand: "Toyota", model: "4Runner" });
    g = list.find((x) => x.generation === "N210")!;
  });

  it("is not, whatever the setting says", () => {
    for (const setting of ["can", "kline"]) {
      for (const year of [2002, 2003, 2004]) {
        expect(protocolOrderFor({ generation: g, year, truck: false }, setting, [])).toBe(ORDER_WITHOUT_CAN);
      }
    }
    expect(overCan(protocolOrderFor({ generation: g, year: 2006, truck: false }, "kline", []))).toBe(true);
  });

  it("starts with a year that keeps CAN out, until somebody sets a later one", () => {
    expect(startYear(g, 2009)).toBe(2004);
    expect(startYear({ ...g, noCanUntil: 0 }, 2009)).toBe(2009);
  });

  it("is known from the garage while no car is chosen", () => {
    expect(protocolOrderFor(nobody, "can", FOUR_RUNNER)).toBe(ORDER_WITHOUT_CAN);
    // Another car was chosen, or a truck is at the cable.
    expect(overCan(protocolOrderFor({ ...nobody, generation: { ...g, noCanUntil: 0 } }, "can", FOUR_RUNNER))).toBe(true);
    expect(protocolOrderFor({ ...nobody, truck: true }, "can", FOUR_RUNNER)).toBe(ORDER_CAN_FIRST);
    // A 4Runner of 2005 and other cars change nothing.
    expect(protocolOrderFor(nobody, "kline", [{ vin: "JTEBU14R050000001" }])).toBe(ORDER_KLINE_FIRST);
  });
});
