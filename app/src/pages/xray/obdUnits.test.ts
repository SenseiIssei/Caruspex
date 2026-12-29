// The fault of one unit must not light up another.
import { describe, expect, it } from "vitest";
import type { FaultRow, UdsEcuRow } from "../../api";
import { EcuKind, type EcuInput } from "../../xray/layout";
import { addObdUnits, senderOf } from "./obdUnits";

const fault = (ecu: string) => ({ code: "P0700", ecu }) as FaultRow;
function units(ecus: string[], list: EcuInput[] = [], scanned: Partial<UdsEcuRow>[] = [], truck = false) {
  addObdUnits(list, ecus.map(fault), scanned as UdsEcuRow[], false, truck);
  return list.map((e) => [e.key, e.kind, e.faulty]);
}
const engine = (faulty: boolean) => ["obd-engine", EcuKind.Engine, faulty];

describe("the units plain OBD knows", () => {
  it("are told apart like in the core", () => {
    const kinds = ["Motor (7E8)", "Getriebe (7E9)", "Steuergerät (7EA)", "Motor (18DAF110)", "Getriebe (18DAF118)", "Motor (10)", "Getriebe (18)", "Steuergerät (28)", ""];
    expect(kinds.map((k) => senderOf(k).kind)).toEqual(["engine", "gearbox", "other", "engine", "gearbox", "engine", "gearbox", "other", "engine"]);
  });

  it("leave the engine alone when another unit has the fault", () => {
    expect(units([])).toEqual([engine(false)]);
    expect(units([""])).toEqual([engine(true)]);
    for (const ecu of ["Getriebe (7E9)", "Getriebe (18DAF118)", "Getriebe (18)"]) {
      expect(units([ecu, ecu])).toEqual([engine(false), ["obd-gearbox", EcuKind.Gearbox, true]]);
    }
    expect(units(["Steuergerät (7EA)"])).toEqual([engine(false), ["obd-7EA", EcuKind.Other, true]]);
  });

  it("are the scanned unit where a scan found it", () => {
    const abs: EcuInput = { key: "uds-7e2", kind: EcuKind.Brakes, name: "ABS", faulty: false, source: "uds" };
    const scanned = [{ present: true, request: 0x7e2, response: 0x7ea }];
    expect(units(["Steuergerät (7EA)"], [abs], scanned)).toEqual([["uds-7e2", EcuKind.Brakes, true], engine(false)]);
  });

  it("carry their own faults on a truck", () => {
    expect(units(["Bremse (0B)"], [], [], true)).toEqual([engine(false)]);
  });
});
