import { afterEach, expect, test, vi } from "vitest";
import { navGroups, readFolded, toggleFolded } from "./navGroups";
import type { PageEntry } from "./pages";

const entry = (id: string, more: Partial<PageEntry> = {}) => ({ id, icon: "home", label: () => id, component: () => null, ...more }) as unknown as PageEntry;
const pages = [
  entry("start"),
  entry("live", { section: () => "Measure", pro: true }),
  entry("drive"),
  entry("ecus", { section: () => "Workshop", pro: true }),
  entry("garage", { bottom: true }),
];

afterEach(() => vi.unstubAllGlobals());

test("a heading stays when the entry that carries it is hidden, an empty group goes", () => {
  const groups = navGroups(pages, (p) => !p.pro);
  expect(groups.map((g) => [g.key, g.heading?.(), g.entries.map((e) => e.id)])).toEqual([
    ["", undefined, ["start"]],
    ["live", "Measure", ["drive"]],
  ]);
  expect(navGroups(pages, () => true).map((g) => g.key)).toEqual(["", "live", "ecus"]);
});

test("folded groups are remembered", () => {
  const kept = new Map<string, string>();
  vi.stubGlobal("localStorage", { getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => kept.set(k, v) });
  expect(readFolded()).toEqual(["scan"]);
  toggleFolded(readFolded(), "scan");
  expect(readFolded()).toEqual([]);
  expect(toggleFolded(toggleFolded([], "live"), "ecus")).toEqual(["live", "ecus"]);
  expect(readFolded()).toEqual(["live", "ecus"]);
  toggleFolded(readFolded(), "live");
  expect(readFolded()).toEqual(["ecus"]);
});
