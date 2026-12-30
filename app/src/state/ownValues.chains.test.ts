import { describe, expect, it } from "vitest";
import { cleanOwnValues } from "./ownValues";
import { detectLegacySelfRefInFormula, moveChainStage, removeChainStage, toggleChainStage, upsertChainStage } from "./chainEditing";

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
