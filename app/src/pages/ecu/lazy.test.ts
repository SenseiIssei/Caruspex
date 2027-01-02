// The page of all control units (EcuPage.tsx) loads when it is opened. Only
// EcuGate.tsx, which shows it then, loads it, and only with import().
import { describe, expect, it } from "vitest";

describe("loading the page of all control units", () => {
  it("loads it only when the page is opened", () => {
    const sources = import.meta.glob<string>("/src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const users: string[] = [];
    for (const [file, text] of Object.entries(sources)) {
      if (file.includes(".test.")) continue;
      for (const m of text.matchAll(/(?:^|\n)\s*(import|export)\s+(type\s+)?[^;]*?\bfrom\s+["'][^"']*(?:\/|\.)EcuPage["']|(?:^|\n)\s*import\s+["'][^"']*\/EcuPage["']|(?:\bimport)\s*\(\s*["'][^"']*\/EcuPage["']\s*\)/g)) {
        if (m[2]) continue;
        users.push(file + (m[0].includes("import(") ? " dynamic" : " static"));
      }
    }
    expect(users.sort()).toEqual(["/src/pages/EcuGate.tsx dynamic"]);
    expect(sources["/src/shell/pages.tsx"]).toMatch(/import EcuPage from "\.\.\/pages\/EcuGate"/);
  });

  it("keeps the part that saves searches from the start", () => {
    const sources = import.meta.glob<string>("/src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    expect(sources["/src/pages/EcuGate.tsx"]).toMatch(/import "\.\/ecu\/recorded"/);
    expect(sources["/src/pages/ecu/recorded.ts"]).toMatch(/addScan\(/);
    expect(sources["/src/pages/EcuPage.tsx"]).not.toMatch(/addScan\(/);
  });
});
