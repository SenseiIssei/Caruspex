// Which of the instructions fit a car. A brand alone is never enough: the
// buttons differ from one model to the next, and within a model from one
// generation to the next.
import type { CarOfSource } from "./guides";

export interface Car {
  brand: string;
  model: string;
  generation: string;
  // 0 when the year is not known.
  year: number;
}

// "sure": the source names this year of the car. "near": the same generation,
// but another year than the source names, or the year is not known.
export type Fit = "sure" | "near";

export interface Found<T> {
  entry: T;
  fit: Fit;
}

export const plain = (s: string) =>
  s
    .toLocaleLowerCase("en")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .trim();

const same = (a: string, b: string) => plain(a) === plain(b);

export function fitOf(entry: CarOfSource, car: Car): Fit | null {
  if (!same(entry.brand, car.brand) || !same(entry.model, car.model) || !same(entry.generation, car.generation)) return null;
  return entry.years.includes(car.year) ? "sure" : "near";
}

// The years of the sources next to the car: its own if they have it, else the
// nearest one before and the nearest one after. Which of the two dashboards
// the car has cannot be told, so both are shown.
function neighbours(entries: readonly CarOfSource[], year: number): number[] {
  const years = entries.flatMap((e) => e.years);
  if (years.includes(year)) return [year];
  const before = Math.max(...years.filter((y) => y < year));
  const after = Math.min(...years.filter((y) => y > year));
  return [before, after].filter(Number.isFinite);
}

// What fits this car, the certain ones first, looked at per market: a source
// from the USA must not hide the European one. A source without a year always
// stays, and the same steps for the same market are shown once.
export function entriesFor<T extends CarOfSource>(entries: readonly T[], car: Car): Found<T>[] {
  const found = entries.map((entry) => ({ entry, fit: fitOf(entry, car) })).filter((f): f is Found<T> => f.fit !== null);
  const wanted = (entry: T): boolean => {
    if (car.year <= 0 || entry.years.length === 0) return true;
    const market = found.filter((f) => f.entry.market === entry.market).map((f) => f.entry);
    return neighbours(market, car.year).some((y) => entry.years.includes(y));
  };
  const seen = new Set<string>();
  return found
    .filter((f) => wanted(f.entry))
    .sort((a, b) => Number(a.fit === "near") - Number(b.fit === "near"))
    .filter(({ entry }) => {
      const key = JSON.stringify([entry.market, "way" in entry ? entry.way : ""]);
      return !seen.has(key) && seen.add(key);
    });
}

// The instructions and the makers' word that only the workshop does it. Where
// both exist for one car, the one that names its year counts.
export function forCar<G extends CarOfSource, W extends CarOfSource>(guides: readonly G[], workshop: readonly W[], car: Car): { guides: Found<G>[]; only: Found<W>[] } {
  const own = entriesFor(guides, car);
  const only = entriesFor(workshop, car);
  const sureOnly = only.filter((f) => f.fit === "sure");
  if (sureOnly.length > 0) return { guides: own.filter((f) => f.fit === "sure"), only: sureOnly };
  return { guides: own, only: own.length > 0 ? [] : only };
}

// Every word of the search has to appear in brand, model, generation or years.
export function searchEntries<T extends CarOfSource>(entries: readonly T[], text: string): T[] {
  const words = plain(text).split(/\s+/).filter(Boolean);
  if (words.length === 0) return [];
  return entries.filter((e) => {
    const name = plain(`${e.brand} ${e.model} ${e.generation}`);
    return words.every((w) => name.includes(w) || e.years.some((y) => String(y) === w));
  });
}

// 2016, 2017, 2018, 2020 as "2016-2018, 2020".
export function yearsText(years: readonly number[]): string {
  const parts: string[] = [];
  const list = [...years].sort((a, b) => a - b);
  for (let i = 0; i < list.length; i++) {
    const from = list[i]!;
    while (list[i + 1] === list[i]! + 1) i++;
    parts.push(list[i] === from ? String(from) : `${from}-${list[i]}`);
  }
  return parts.join(", ");
}
