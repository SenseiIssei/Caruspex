import { expect, test } from "vitest";
import { findPages } from "./findPages";

const pages = [
  { name: "Live-Werte", group: "Messen" },
  { name: "Prüfen und AU", group: "Werkstatt" },
  { name: "Anpassung und Stellglieder", group: "K-Line" },
  { name: "Alle Steuergeräte", group: "Werkstatt" },
  { name: "Statistik", group: "Messen" },
];
const find = (text: string) => findPages(pages, text, (p) => p).map((p) => p.name);

test("nothing typed shows every page", () => expect(find("  ")).toHaveLength(pages.length));

test("the start of the name comes before the start of a word", () => {
  expect(find("st")).toEqual(["Statistik", "Anpassung und Stellglieder", "Alle Steuergeräte"]);
  expect(find("werte")).toEqual(["Live-Werte"]);
});

test("accents and capitals do not matter, a group finds its pages", () => {
  expect(find("PRUF")).toEqual(["Prüfen und AU"]);
  expect(find("messen")).toEqual(["Live-Werte", "Statistik"]);
  expect(find("xyz")).toEqual([]);
});
