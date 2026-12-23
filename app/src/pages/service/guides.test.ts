import { expect, test } from "vitest";
import catalog from "../../api/mock/data/catalog.json";
import { GUIDES, WORKSHOP_ONLY } from "./guides";
import { marketText, nameText, noteText, resetsText, stepText } from "./labels";
import { entriesFor, forCar, searchEntries, yearsText, type Car } from "./match";

const generations = (catalog as unknown as { generations: [string, string, string, number, number][] }).generations;
const all = [...GUIDES, ...WORKSHOP_ONLY];
const golf = (year: number, generation = "VII"): Car => ({ brand: "Volkswagen", model: "Golf", generation, year });

test("every entry names a car of the catalogue, and years it was built in", () => {
  for (const e of all) {
    const row = generations.find(([b, m, g]) => b === e.brand && m === e.model && g === e.generation);
    const name = `${e.brand} ${e.model} ${e.generation}`;
    expect(row, name).toBeDefined();
    const [, , , from, to] = row!;
    // A model year starts in the autumn before.
    if (e.years.length > 0) expect(e.years.some((y) => y >= from && y <= (to || 9999) + 1), name).toBe(true);
  }
});

test("every entry names its source, the document of a maker or of NHTSA", () => {
  const makers =
    /(^|\.)(nhtsa\.gov|seat\.com|seat\.co\.uk|vauxhall\.co\.uk|fordservicecontent\.com|renault\.com|dacia\.com|peugeot\.com|citroen\.com|nissan-cdn\.net|nissanusa\.com|mazda\.com|mazdausa\.com|hyundai\.com|kia\.com|honda\.com|mitsubishi-motors\.ca|mopar\.com|chevrolet\.com|gm\.com|fiat\.com|mercedes-benz\.com|mbusa\.com|mgmotor\.eu)$/;
  for (const e of all) {
    expect(e.sources.length).toBeGreaterThan(0);
    for (const url of e.sources) expect(new URL(url).hostname).toMatch(makers);
  }
});

test("every step, button and hint has its text", () => {
  for (const { way, market } of GUIDES) {
    const texts = [...way.steps.map(stepText), ...(way.notes ?? []).map(noteText), resetsText(way.resets), marketText(market), nameText(way.look ?? "x")];
    for (const text of texts) {
      expect(text).toBeTruthy();
      expect(text).not.toMatch(/undefined|@|%\d(?!\d)/);
    }
  }
});

test("no entry stands there twice", () => {
  const keys = GUIDES.map((g) => JSON.stringify(g));
  expect(new Set(keys).size).toBe(keys.length);
});

test("a car gets the instructions of its own generation and year only", () => {
  const sure = entriesFor(GUIDES, golf(2017));
  expect(sure.map((f) => [f.fit, f.entry.years])).toEqual([["sure", [2017]]]);
  // Between two sources with different buttons both are shown, as other years.
  const peugeot = entriesFor(GUIDES, { brand: "Peugeot", model: "3008", generation: "II", year: 2019 });
  expect(peugeot.map((f) => [f.fit, f.entry.years])).toEqual([["near", [2017]], ["near", [2022]]]);
  // With the same steps in both, one is enough.
  expect(entriesFor(GUIDES, golf(2018)).map((f) => [f.fit, f.entry.years])).toEqual([["near", [2017]]]);
  expect(entriesFor(GUIDES, golf(2015)).map((f) => [f.fit, f.entry.years])).toEqual([["near", [2016]]]);
  expect(entriesFor(GUIDES, golf(2017, "VIII"))).toEqual([]);
  expect(entriesFor(GUIDES, { ...golf(2017), brand: "Skoda" })).toEqual([]);
  // The Passat of the same year is another car.
  expect(entriesFor(GUIDES, { ...golf(2017), model: "Passat" })).toEqual([]);
});

test("without a year nothing is certain", () => {
  const found = entriesFor(GUIDES, golf(0, "VI"));
  expect(found.length).toBeGreaterThan(1);
  expect(found.every((f) => f.fit === "near")).toBe(true);
});

test("the nearest year counts per market, a source without a year stays", () => {
  const sportage = entriesFor(GUIDES, { brand: "Kia", model: "Sportage", generation: "NQ5", year: 2025 });
  expect(sportage.map((f) => [f.entry.market, f.fit])).toEqual([["usa", "sure"], ["europe", "near"]]);
  const mazda = entriesFor(GUIDES, { brand: "Mazda", model: "3", generation: "BM", year: 2014 });
  expect(mazda.map((f) => [f.entry.market, f.fit])).toEqual([["usa", "sure"], ["world", "near"]]);
});

test("where the maker says workshop for this year, no other year is offered", () => {
  const tiguan = (year: number) => forCar(GUIDES, WORKSHOP_ONLY, { brand: "Volkswagen", model: "Tiguan", generation: "I", year });
  expect([tiguan(2009).guides.length, tiguan(2009).only.length]).toEqual([0, 1]);
  expect(tiguan(2012).only).toEqual([]);
  expect(tiguan(2012).guides.length).toBe(2);
  const panda = forCar(GUIDES, WORKSHOP_ONLY, { brand: "Fiat", model: "Panda", generation: "III", year: 2015 });
  expect([panda.guides.length, panda.only.map((f) => f.fit)]).toEqual([0, ["near"]]);
});

test("the search finds brand, model and year in any order", () => {
  const names = (text: string) => [...new Set(searchEntries(GUIDES, text).map((g) => `${g.brand} ${g.model} ${g.generation}`))];
  expect(names("citroen c3 2022")).toEqual(["Citroën C3 III"]);
  expect(names("2015 megane")).toEqual(["Renault Mégane IV"]);
  expect(names("  ")).toEqual([]);
  expect(names("trabant")).toEqual([]);
});

test("years read as ranges", () => {
  expect(yearsText([2016, 2017, 2019, 2021])).toBe("2016-2017, 2019, 2021");
  expect(yearsText([2018])).toBe("2018");
});
