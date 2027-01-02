// The page "Functions" against the table of the backend, as the demo has it.
import { expect, test } from "vitest";
import type { FunctionRow, FunctionUnit, FunctionWay } from "../../api";
import table from "../../api/mock/data/functions.json";
import { expectedUnits, functionRows } from "../../api/mock/functions";
import page from "../FunctionsPage.tsx?raw";
import list from "../../shell/pages.tsx?raw";
import { pageFor } from "./pageFor";

const cells = Object.keys(table)
  .filter((key) => !key.startsWith("expected/"))
  .map((key) => {
    const [way, at, port] = key.split("/") as [FunctionWay, string, string];
    const address = /^[0-9A-F]{2}$/.test(at) ? parseInt(at, 16) : at === "measures" ? 0x17 : null;
    const unit: FunctionUnit = { way, address, engine: at === "01" };
    return { key, unit, port, rows: functionRows(unit, port) };
  });

test("whatever works now has a page that opens it", () => {
  const pages = [...list.matchAll(/\{ id: "([^"]+)"/g)].map((m) => m[1]);
  expect(cells.length).toBeGreaterThan(100);
  for (const { key, unit, port, rows } of cells) {
    for (const row of rows.filter((r) => r.state === "now")) {
      expect(pages, `${key} ${row.function}`).toContain(pageFor(unit, row, port));
    }
  }
});

test("a connection over a KKL cable leads to the page of all units", () => {
  const unit: FunctionUnit = { way: "kwp1281", address: 0x01, engine: true };
  const pages = (overKkl: boolean) => functionRows(unit, "kkl").map((r) => [r.function, pageFor(unit, r, "kkl", overKkl)]);
  expect(Object.fromEntries(pages(true))).toEqual({ identify: "ecus", faults: "ecus", clear: "ecus", measure: "live", basic: "throttle", output: "kkl" });
  expect(Object.fromEntries(pages(false))).toMatchObject({ faults: "scan", clear: "scan" });
});

test("the measuring blocks of the other units are on the page of all units", () => {
  const climate: FunctionUnit = { way: "kwp1281", address: 0x08, engine: false };
  const measure = (port: string) => functionRows(climate, port).find((r) => r.function === "measure")!;
  expect(measure("kkl").state).toBe("now");
  expect(pageFor(climate, measure("kkl"), "kkl", true)).toBe("ecus");
  expect(pageFor(climate, measure("kkl"), "kkl")).toBe("connect");
  expect(measure("obdlink")).toMatchObject({ state: "other-adapter", why: "needs-kkl" });
});

test("every reason has its words, and nothing without a reason is refused", () => {
  const worded = page.slice(page.indexOf("const REASONS"), page.indexOf("const WAYS"));
  for (const { key, rows } of cells) {
    for (const { state, why } of rows as FunctionRow[]) {
      expect(why !== "", key).toBe(state !== "now");
      if (why) expect(worded, key).toContain(`"${why}": `);
    }
  }
});

test("an ELM327 on an Audi of 2001 is told what it cannot reach, and why", () => {
  const units = expectedUnits("Audi", 2001, "elm327");
  const line = units.filter((u) => u.way === "kwp1281");
  expect(line.length).toBeGreaterThan(0);
  for (const unit of line) {
    expect(functionRows(unit, unit.port).find((r) => r.function === "faults")).toMatchObject({ state: "other-adapter", why: "single-bytes" });
  }
});

test("a car is only named where its report says so", () => {
  const faults = (address: number) =>
    functionRows({ way: "tp20", address, engine: address === 1 }, "obdlink").find((r) => r.function === "faults")!.confirmed.map((c) => c.car);
  expect(faults(0x03).some((car) => car.startsWith("Audi A4 B7"))).toBe(true);
  expect(faults(0x44)).toEqual([]);
});
