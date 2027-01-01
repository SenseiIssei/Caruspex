import { expect, test } from "vitest";
import { leaveOut } from "./navGroups";
import type { PageEntry } from "./pages";
import list from "./pages.tsx?raw";

const sources = import.meta.glob<string>("../pages/*Page.tsx", { query: "?raw", import: "default", eager: true });

// A page that is built when it is opened must not count on hearing what
// happened before. These events come from a page's own buttons, so nothing is
// lost; anything else needs the page from the start.
const OWN = {
  health: ["health_progress", "health_result"],
  "used-car": ["used_car_progress", "used_car_result", "failed"],
  battery: ["adapter_voltage"],
  drive: ["adapter_voltage"],
  performance: ["live_values"],
  ev: ["live_values", "custom_read"],
  "first-test": ["kkl_test_step", "kkl_test_finished"],
  bmw: ["bmw_scan_started", "bmw_scan_progress", "bmw_unit", "bmw_scan_finished", "bmw_clear_result"],
  adapter: ["adapter_report", "failed"],
  values: ["live_missing"],
  functions: ["uds_scan_started", "uds_scan_progress", "uds_scan_finished"],
} as Record<string, string[]>;

test("pages built on demand hear only what they started themselves", () => {
  const onDemand = [...list.matchAll(/\{ id: "([^"]+)".*component: (\w+), onDemand: true/g)];
  expect(onDemand.length).toBeGreaterThan(10);
  for (const [, id, component] of onDemand) {
    const page = sources[`../pages/${component}.tsx`]!;
    const heard = [...page.matchAll(/useBackendEvent\("([^"]+)"/g)].map((m) => m[1]!);
    expect(heard.filter((e) => !(OWN[id!] ?? []).includes(e)), id).toEqual([]);
  }
});

test("only pages built on demand load their code later, and those with own styles bring them at start", () => {
  const lazy = new Set([...list.matchAll(/^const (\w+) = onOpening\(/gm)].map((m) => m[1]!));
  const pages = [...list.matchAll(/^  \{ id: "[^"]+".*component: (\w+)(, onDemand: true)?/gm)];
  expect(pages.length).toBeGreaterThan(30);
  for (const [, component, onDemand] of pages) expect(lazy.has(component!), component).toBe(onDemand !== undefined);
  // These four were written with their sheet loaded later.
  const ownSheet = ["BoardPage", "ComparePage", "LexiconPage", "PerformancePage"];
  for (const component of lazy) {
    if (ownSheet.includes(component) || !sources[`../pages/${component}.tsx`]!.includes(`"./${component}.css"`)) continue;
    expect(list, component).toContain(`import "../pages/${component}.css";`);
  }
});

test("phones leave out the pages whose cable they cannot use, and no group loses its heading", () => {
  const lines = list.split("\n").filter((line) => /^  \{ id: "/.test(line));
  const id = (line: string) => /id: "([^"]+)"/.exec(line)![1]!;
  const cable = (line: string) => /cable: "(\w+)"/.exec(line)?.[1];
  expect(lines.filter((line) => cable(line) === "kkl").map(id)).toEqual(["scan", "first-test", "kkl"]);
  expect(lines.filter((line) => cable(line) === "kdcan").map(id)).toEqual(["bmw"]);
  const all = lines.map((line) => ({ id: id(line), cable: cable(line), bottom: /bottom: true/.test(line), section: /section: /.test(line) ? () => id(line) : undefined }) as unknown as PageEntry);
  expect(leaveOut(all, (p) => p.cable !== undefined).filter((p) => p.section).map((p) => [p.id, p.section!()])).toEqual([
    ["todo", "todo"],
    ["live", "live"],
    ["ecus", "ecus"],
    ["throttle", "scan"],
    ["vehicles", "vehicles"],
  ]);
});
