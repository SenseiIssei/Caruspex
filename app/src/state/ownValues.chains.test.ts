import { describe, expect, it } from "vitest";
import type { CustomRow } from "../api";
import { cleanOwnValues } from "./ownValues";
import { adoptStandIn, chainSources, detectLegacySelfRefInFormula, moveChainStage, removeChainStage, standInOf, toggleChainStage, upsertChainStage } from "./chainEditing";

describe("override chains state", () => {
  it("cleans, inserts, updates in place, reorders, toggles, and removes stages", () => {
    let v = cleanOwnValues({});
    v = upsertChainStage(
      v,
      "pid:012F",
      { id: "smooth", owner: "user", formula: "SLEW(0.05:INPUT())", factor: 1, offset: 0, enabled: true },
      "end",
    );
    v = upsertChainStage(
      v,
      "pid:012F",
      { id: "src", owner: "fuel_detect", source: "pack|ford|C410F1|2216C1|Fuel", factor: 1, offset: 0, enabled: true },
      "start",
    );
    expect(v.chains["pid:012F"].map((s) => s.id)).toEqual(["src", "smooth"]);

    // Updating an existing stage keeps its position.
    v = upsertChainStage(
      v,
      "pid:012F",
      { id: "src", owner: "fuel_detect", source: "pack|ford|C410F1|2216C1|Fuel", factor: 0.5, offset: 0, enabled: true },
      "end",
    );
    expect(v.chains["pid:012F"].map((s) => s.id)).toEqual(["src", "smooth"]);
    expect(v.chains["pid:012F"][0].factor).toBe(0.5);

    v = moveChainStage(v, "pid:012F", "smooth", -1);
    expect(v.chains["pid:012F"].map((s) => s.id)).toEqual(["smooth", "src"]);

    v = toggleChainStage(v, "pid:012F", "smooth", false);
    expect(v.chains["pid:012F"][0].enabled).toBe(false);

    v = removeChainStage(v, "pid:012F", "smooth");
    expect(v.chains["pid:012F"].map((s) => s.id)).toEqual(["src"]);
  });

  it("detects legacy direct self-references while ignoring quotes and RAW()", () => {
    expect(detectLegacySelfRefInFormula("pid:012F", "SLEW(0.05:[012F])")).toBe(true);
    expect(detectLegacySelfRefInFormula("pid:012F", "SLEW(0.05:[2F])")).toBe(true);
    expect(detectLegacySelfRefInFormula("pid:012F", "SLEW(0.05:INPUT())")).toBe(false);
    expect(detectLegacySelfRefInFormula("pid:012F", "RAW(012F) - RAW([012F])")).toBe(false);
    expect(detectLegacySelfRefInFormula("pid:012F", "if(INPUT() gt 0, '[012F]', 'none')")).toBe(false);
    expect(detectLegacySelfRefInFormula("spn:185", "spn{185} * 1.1")).toBe(true);
    expect(detectLegacySelfRefInFormula("spn:185", "RAW(spn{185}) * 1.1")).toBe(false);
    expect(detectLegacySelfRefInFormula("val:FuelRemaining", "val{FuelRemaining} + 1")).toBe(true);
  });
});

import { FUEL_ECONOMY_TIME_WINDOW_KEY, kmPerLToLitresPer100Km } from "./derivedValues";
import { derivedRows } from "./derivedCatalog";

describe("FuelEconomyTimeWindow helper for TripPage", () => {
  it("matches the built-in derived key and converts km/l to l/100 km", () => {
    const row = derivedRows().find((r) => r.name === "FuelEconomyTimeWindow");
    expect(row?.key).toBe(FUEL_ECONOMY_TIME_WINDOW_KEY);
    expect(kmPerLToLitresPer100Km(10)).toBeCloseTo(10, 6);
    expect(kmPerLToLitresPer100Km(20)).toBeCloseTo(5, 6);
    expect(kmPerLToLitresPer100Km(0)).toBeNull();
    expect(kmPerLToLitresPer100Km(-5)).toBeNull();
    expect(kmPerLToLitresPer100Km(null)).toBeNull();
  });
});

describe("chain stage editor fields for documented smoothing example", () => {
  it("preserves pack source, local helpers, factor, offset, and keepState through cleanOwnValues and upsertChainStage", () => {
    const empty = cleanOwnValues(undefined);
    const withPack = upsertChainStage(
      empty,
      "pid:012F",
      {
        id: "pack-src",
        owner: "user",
        source: "pack|ford|C410F1|2216C1|Fuel level",
        factor: 1.05,
        offset: -2.5,
        enabled: true,
      },
      "start",
    );
    const withSmooth = upsertChainStage(
      withPack,
      "pid:012F",
      {
        id: "smooth-1",
        owner: "user",
        formula: "IF(ABS(INPUT()-val{smoothed})>15:INPUT():val{smoothed})",
        helpers: [{ name: "smoothed", equation: "EWMAF(0.05:INPUT())", keepState: true }],
        factor: 1,
        offset: 0,
        enabled: true,
        keepState: true,
      },
      "end",
    );
    const cleaned = cleanOwnValues(withSmooth);
    const stages = cleaned.chains["pid:012F"]!;
    expect(stages).toHaveLength(2);
    expect(stages[0]!.source).toBe("pack|ford|C410F1|2216C1|Fuel level");
    expect(stages[0]!.factor).toBeCloseTo(1.05);
    expect(stages[0]!.offset).toBeCloseTo(-2.5);
    expect(stages[1]!.keepState).toBe(true);
    expect(stages[1]!.helpers).toEqual([{ name: "smoothed", equation: "EWMAF(0.05:INPUT())", keepState: true }]);
  });
});

describe("the old stand-in of a chained PID", () => {
  const before = (always: boolean) => cleanOwnValues({ standIns: [{ pid: 0x2f, value: "own|22F1|Fuel", always }] });
  const smooth = { id: "s", owner: "user", formula: "INPUT() * 2", factor: 1, offset: 0, enabled: true };

  it("becomes the first stage and does not come back when that is removed", () => {
    const both = upsertChainStage(adoptStandIn(before(true), "pid:012F", true), "pid:012F", smooth);
    expect(both.chains["pid:012F"].map((s) => s.source ?? s.formula)).toEqual(["own|22F1|Fuel", "INPUT() * 2"]);
    expect(both.chains["pid:012F"][0].enabled).toBe(true);
    expect(both.standIns).toEqual([]);
    const gone = removeChainStage(both, "pid:012F", both.chains["pid:012F"][0].id);
    expect(standInOf(gone, "pid:012F")).toBeUndefined();
  });

  it("stays out of the way where it was only for a car without the PID", () => {
    expect(adoptStandIn(before(false), "pid:012F", true).chains["pid:012F"][0].enabled).toBe(false);
    expect(adoptStandIn(before(false), "pid:012F", false).chains["pid:012F"][0].enabled).toBe(true);
  });

  it("is only the one of this PID", () => {
    for (const target of ["pid:0105", "spn:47", "val:FuelRemaining"]) expect(standInOf(before(true), target)).toBeUndefined();
  });
});

describe("the source of a stage", () => {
  it("is an own or a pack value", () => {
    const stage = (source: string) => ({ id: source, owner: "user", source, factor: 1, offset: 0, enabled: true });
    const { chains } = cleanOwnValues({ chains: { "pid:012F": [stage("own|a"), stage("pack|b"), stage("other|c")] } });
    expect(chains["pid:012F"].map((s) => s.source)).toEqual(["own|a", "pack|b", undefined]);
  });
});

describe("the choice of sources", () => {
  it("has each value once and none of a unit that can set off the alarm", () => {
    const row = (name: string, alarm = false) => ({ name, request: "22F1", header: "7E0", alarm }) as CustomRow;
    expect(chainSources([row("a"), row("a"), row("b", true), row("c")]).map((r) => r.name)).toEqual(["a", "c"]);
  });
});
