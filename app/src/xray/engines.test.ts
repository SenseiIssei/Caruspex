// The engine table: every row names lines of the catalog, and the answers
// for a few cars everybody knows.
import { describe, expect, it } from "vitest";
import catalog from "../api/mock/data/catalog.json";
import { EngineLayout } from "../api/types";
import { ENGINE_ROWS, engineOf, rowMatches } from "./engines";

const cars = (catalog.generations as unknown as [string, string, string][]).map(([brand, model, generation]) => ({ brand, model, generation }));

const at = (brand: string, model: string, generation: string, engine: EngineLayout) => {
  const e = engineOf({ brand, model, generation, engine });
  return `${e.kind} ${e.cylinders} ${e.bankAngle}${e.across ? " across" : ""}${e.air ? " air" : ""}`;
};

describe("engines", () => {
  it("names a catalog generation in every row, with every name in it", () => {
    const wrong: string[] = [];
    for (const row of ENGINE_ROWS) {
      const [brand, models, , generations] = row;
      if (!cars.some((c) => rowMatches(row, c))) wrong.push(`${brand} ${models} ${generations ?? ""}`);
      for (const model of models.split("|")) if (model !== "*" && !cars.some((c) => c.brand === brand && c.model === model)) wrong.push(`${brand} ${model}`);
      for (const g of generations?.split("|") ?? []) if (!cars.some((c) => rowMatches(row, c) && c.generation === g)) wrong.push(`${brand} ${models} ${g}`);
    }
    expect(wrong).toEqual([]);
  });

  it("reaches every row: none is hidden behind an earlier one", () => {
    const first = new Set(cars.map((c) => ENGINE_ROWS.findIndex((r) => rowMatches(r, c))));
    expect(ENGINE_ROWS.filter((_, i) => !first.has(i)).map((r) => `${r[0]} ${r[1]} ${r[3] ?? ""}`)).toEqual([]);
  });

  it("knows the engines of well-known lines", () => {
    const { FrontLongitudinal, Mid, Rear } = EngineLayout;
    expect(at("Porsche", "911", "992", Rear)).toBe("flat 6 180");
    expect(at("Porsche", "911", "964", Rear)).toBe("flat 6 180 air");
    expect(at("Porsche", "718 Boxster", "982", Mid)).toBe("flat 4 180");
    expect(at("Volkswagen", "Käfer", "Typ 1", Rear)).toBe("flat 4 180 air");
    expect(at("Subaru", "Forester", "SK", FrontLongitudinal)).toBe("flat 4 180");
    expect(at("Chevrolet", "Silverado", "T1XX", FrontLongitudinal)).toBe("v 8 90");
    expect(at("BMW", "5er", "E39", FrontLongitudinal)).toBe("inline 6 0");
    expect(at("Lotus", "Evora", "I", Mid)).toBe("v 6 60 across");
  });

  it("keeps the four in line for everything else", () => {
    const { FrontTransverse, FrontLongitudinal, Mid } = EngineLayout;
    expect(at("Volkswagen", "Golf", "VII", FrontTransverse)).toBe("inline 4 0 across");
    expect(at("", "", "", FrontLongitudinal)).toBe("inline 4 0");
    expect(at("Toyota", "MR2", "W20", Mid)).toBe("inline 4 0 across");
    // The anatomy has this one across, where a V8 has no room.
    expect(at("Ford", "Crown Victoria", "I", FrontTransverse)).toBe("inline 4 0 across");
  });
});
