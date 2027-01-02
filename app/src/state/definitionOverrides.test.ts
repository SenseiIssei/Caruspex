// Imported definitions that override a standard Mode 01 PID (#720).
import { describe, expect, it } from "vitest";
import type { CustomRow } from "../api";
import { cleanOwnValues, definitionOverrides, definitionStage, refOf, standardPidOfRequest, switchValue } from "./ownValues";

const row = (key: number, name: string, request: string, pack = ""): CustomRow => ({
  key,
  name,
  shortName: name,
  unit: "",
  pack,
  source: "",
  request,
  header: "",
});

describe("definitions that override a standard PID", () => {
  it("reads a standard Mode 01 request as its PID", () => {
    expect(standardPidOfRequest("010C")).toBe(0x0c);
    expect(standardPidOfRequest("0C")).toBe(0x0c);
    expect(standardPidOfRequest("2216C1")).toBeNull();
    expect(standardPidOfRequest("")).toBeNull();
  });

  it("uses the first imported definition, warns about others, and skips pack values and ones turned off", () => {
    const imported = [
      row(1, "Engine speed (OBD)", "010C"),
      row(2, "My rpm", "0C"),
      row(3, "Ford fuel", "2216C1"),
      row(4, "Pack rpm", "010C", "caruspex-demo"),
    ];
    let values = cleanOwnValues({});
    let found = definitionOverrides(values, imported);
    expect(found.map((o) => [o.target, o.row.name, o.others.map((r) => r.name)])).toEqual([["pid:010C", "Engine speed (OBD)", ["My rpm"]]]);
    expect(definitionStage(found[0])).toMatchObject({ id: "definition-1", owner: "definition", source: refOf(imported[0]) });
    // The derived stage is not part of what is stored.
    expect(values.chains).toEqual({});

    values = switchValue(values, imported[0], false, imported);
    found = definitionOverrides(values, imported);
    expect(found.map((o) => [o.row.name, o.others.map((r) => r.name)])).toEqual([["My rpm", ["Engine speed (OBD)"]]]);

    values = switchValue(values, imported[1], false, imported);
    expect(definitionOverrides(values, imported)).toEqual([]);
  });
});
