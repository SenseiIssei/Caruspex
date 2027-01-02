// Imported definitions offered as the first stage of a standard Mode 01 PID (#720).
import { describe, expect, it } from "vitest";
import type { CustomRow } from "../api";
import { cleanOwnValues, definitionOverrides, definitionStage, standardPidOfRequest, headerOfOtherUnit, refOf, storedDefinitionStage, switchValue } from "./ownValues";

const row = (key: number, name: string, request: string, header = "", pack = ""): CustomRow => ({
  key,
  name,
  shortName: name,
  unit: "",
  pack,
  source: "",
  request,
  header,
});

describe("definitions offered for a standard PID", () => {
  it("reads a standard Mode 01 request as its PID", () => {
    expect(standardPidOfRequest("010C")).toBe(0x0c);
    expect(standardPidOfRequest("0C")).toBe(0x0c);
    expect(standardPidOfRequest("2216C1")).toBeNull();
    expect(standardPidOfRequest("")).toBeNull();
  });

  it("offers an imported definition switched off, and stores nothing", () => {
    const imported = [row(1, "Engine speed (OBD)", "010C"), row(4, "Pack rpm", "010C", "", "caruspex-demo"), row(3, "Ford fuel", "2216C1")];
    const values = cleanOwnValues({});
    const found = definitionOverrides(values, imported);
    expect(found.map((o) => [o.target, o.row.name])).toEqual([["pid:010C", "Engine speed (OBD)"]]);
    expect(definitionStage(found[0])).toMatchObject({ id: "definition-1", owner: "definition", source: refOf(imported[0]), enabled: false });
    expect(values.chains).toEqual({});
    // Switched on, the stored stage is shown.
    const stored = { ...definitionStage(found[0]), enabled: true };
    expect(storedDefinitionStage([stored], found[0])).toBe(stored);
    expect(definitionStage(found[0], stored).enabled).toBe(true);
  });

  it("does not offer a definition whose header addresses another control unit", () => {
    for (const header of ["", "Auto", "PCM", "ECM", "7E0", "7DF", "18DA10F1", "C410F1", "616AF1"]) expect(headerOfOtherUnit(header), header).toBe(false);
    for (const header of ["7E1", "7E6", "TCM", "ABS", "18DA18F1", "C418F1"]) expect(headerOfOtherUnit(header), header).toBe(true);
    const imported = [row(1, "Gearbox rpm", "010C", "7E1"), row(2, "Named gearbox rpm", "010C", "TCM"), row(3, "Engine rpm", "010C", "7E0")];
    expect(definitionOverrides(cleanOwnValues({}), imported).map((o) => o.row.name)).toEqual(["Engine rpm"]);
  });

  it("offers both of two definitions of the same PID", () => {
    const imported = [row(1, "Engine speed (OBD)", "010C"), row(2, "My rpm", "0C")];
    let values = cleanOwnValues({});
    expect(definitionOverrides(values, imported).map((o) => o.row.name)).toEqual(["Engine speed (OBD)", "My rpm"]);
    // One turned off for the car is not offered, the other still is.
    values = switchValue(values, imported[0], false, imported);
    expect(definitionOverrides(values, imported).map((o) => o.row.name)).toEqual(["My rpm"]);
  });
});
