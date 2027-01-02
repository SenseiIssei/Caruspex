// The garage dialogs (a service item, a service done, a fill-up, a car without
// a VIN) load with the Garage page. The vehicle identification prompt, which
// can come up at any connection, is there from the start and does not bring
// the dialogs with it.
import { describe, expect, it } from "vitest";

describe("loading the garage dialogs", () => {
  it("loads them only with the Garage page", () => {
    const sources = import.meta.glob<string>("/src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const users: string[] = [];
    for (const [file, text] of Object.entries(sources)) {
      if (file.includes(".test.")) continue;
      for (const m of text.matchAll(/(?:^|\n)\s*(import|export)\s+(type\s+)?[^;]*?\bfrom\s+["'][^"']*(?:\.\/|garage\/)dialogs["']|(?:^|\n)\s*import\s+["'][^"']*dialogs["']|(?:\bimport)\s*\(\s*["'][^"']*dialogs["']\s*\)/g)) {
        if (m[2]) continue;
        users.push(file + (m[0].includes("import(") ? " dynamic" : " static"));
      }
    }
    expect(users.sort()).toEqual([
      "/src/pages/GaragePage.tsx static",
      "/src/pages/garage/FuelTab.tsx static",
      "/src/pages/garage/ServicesTab.tsx static",
    ]);
  });

  it("keeps the vehicle identification prompt apart from the dialogs", () => {
    const sources = import.meta.glob<string>("/src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const prompt = sources["/src/pages/garage/vehicleIdPrompt.tsx"];
    expect(prompt).toBeDefined();
    expect(prompt).not.toMatch(/from\s+["']\.\/dialogs["']/);
    expect(sources["/src/shell/App.tsx"]).toMatch(/import \{ VehicleIdPromptHost \} from "\.\.\/pages\/garage\/vehicleIdPrompt"/);
  });
});
