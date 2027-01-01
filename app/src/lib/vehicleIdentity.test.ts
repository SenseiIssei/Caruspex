// What the app says about a VIN, here with the decoder of the browser preview.
import { describe, expect, it } from "vitest";
import catalog from "../api/mock/data/catalog.json";
import before from "./fixtures/models-0.31.0.txt?raw";
import { currentKey, identifyGeneration, identifyVin, modelKey, RENAMED, vinHits } from "./vehicleIdentity";

describe("the name of a car from its VIN", () => {
  it("names the sister brands of a shared code and leaves the brand open", async () => {
    const car = await identifyVin("VF7SA5FS0BW000001");
    expect(car.known).toBe(true);
    expect(car.title).toBe("Citroën / DS");
    expect(car.brand).toBe("");
    // Both use the same fault texts and control units.
    expect(car.codeBrand).toBe("Citroën");
  });

  it("looks up no brand codes for a car another maker builds", async () => {
    const [golf] = (await identifyVin("WVWZZZ1JZ2W000001")).choices;
    const car = await identifyGeneration({ ...golf!, brand: "Subaru", model: "Trezia", codeBrand: "" }, 2012);
    expect(car.brand).toBe("Subaru");
    expect(car.codeBrand).toBe("");
  });

  it("does not guess a maker it does not know", async () => {
    const car = await identifyVin("ZZZ00000000000001");
    expect(car.known).toBe(false);
    expect(car.brand).toBe("");
    expect(car.codeBrand).toBe("");
  });

  it("offers every model the VIN fits and takes the owner's word", async () => {
    // 1J is the Golf IV, the Bora and more.
    const vin = "WVWZZZ1JZ2W000001";
    const car = await identifyVin(vin);
    const names = car.choices.map((g) => g.displayName).join();
    expect(names).toContain("Golf");
    expect(names).toContain("Bora");
    const bora = car.choices.find((g) => g.model === "Bora")!;
    const picked = await identifyVin(vin, modelKey(bora));
    expect(picked.generation?.model).toBe("Bora");
    expect(picked.subtitle).not.toBe(car.subtitle);
    // It can still be changed.
    expect(picked.choices).toHaveLength(car.choices.length);
    // A choice this VIN does not fit does not count.
    expect((await identifyVin(vin, "Audi|A2|8Z")).title).toBe(car.title);
  });

  it("takes the owner's word under the name an older catalog had", async () => {
    const vin = "KPBXXXXXXPP000001";
    expect((await identifyVin(vin, "SsangYong|Torres|I")).generation?.generation).toBe("J100");
    expect(currentKey("Mazda|121|DW")).toBe("Mazda|121|Fiesta");
    expect(currentKey("Mazda|Demio|DW")).toBe("Mazda|Demio|DW");
    expect(currentKey("BYD|Seal 6 DM-i|I")).toBe("BYD|Seal 6|I");
    expect(currentKey("Nissan|Kicks|II")).toBe("Nissan|Kicks|P16");
  });

  it("asks nothing when only one model fits", async () => {
    expect((await identifyVin("WAUZZZ8Z02N000001")).choices).toEqual([]);
  });
});

describe("the list of the vehicle page for a VIN", () => {
  it("shows none of the models as the car when the VIN only narrows it down", async () => {
    const { choices } = await identifyVin("WVWZZZ1JZ2W000001");
    const match = { generation: null, brand: "Volkswagen", year: 2002, confidence: 40, alternatives: choices, narrowed: true, reason: "" };
    expect(vinHits(match)).toEqual({ list: choices, pick: null });
    // The best guess comes first, and once.
    const guess = vinHits({ ...match, generation: choices[1]!, narrowed: false })!;
    expect(guess.pick).toBe(choices[1]);
    expect(guess.list).toHaveLength(choices.length);
    expect(guess.list[0]).toBe(choices[1]);
    // Brand and year alone are no list.
    expect(vinHits({ ...match, narrowed: false })).toBeNull();
  });
});

// The garage keeps the model its owner picked by name. A new catalog must
// not lose it: what 0.31.0 could note is still there or stands in RENAMED.
describe("models a garage noted with 0.31.0", () => {
  const now = new Set((catalog.generations as unknown[][]).map((g) => g.slice(0, 3).join("|")));

  it("are all still found", () => {
    const keys = before.trim().split(/\r?\n/);
    expect(keys).toHaveLength(2530);
    expect(keys.filter((key) => !now.has(RENAMED[key] ?? key))).toEqual([]);
  });

  it("are renamed only where the old name is gone", () => {
    for (const [old, name] of Object.entries(RENAMED)) {
      expect(now.has(old), old).toBe(false);
      expect(now.has(name), name).toBe(true);
    }
  });
});
