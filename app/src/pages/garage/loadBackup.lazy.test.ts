// The Garage backup code loads only when the owner saves or loads a backup.
// Recording cars in the Garage does not need it.
import { beforeEach, describe, expect, it, vi } from "vitest";

const loaded = vi.hoisted(() => ({ count: 0 }));

vi.mock("../../state/garageBackup", async (original) => {
  loaded.count++;
  return await original<typeof import("../../state/garageBackup")>();
});
vi.mock("../../api", async (original) => {
  const api = await original<typeof import("../../api")>();
  return { ...api, call: vi.fn(async () => null) };
});
vi.mock("../../components/Modal", () => ({ confirm: vi.fn(async () => true) }));
vi.mock("../../components/Toast", () => ({ toast: vi.fn() }));

import { garageStore, touchCar } from "../../state/garage";
import { loadGarageBackup } from "./loadBackup";

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true, locked: false });
});

describe("loading the Garage backup code", () => {
  it("is loaded only when the owner uses a backup", () => {
    const sources = import.meta.glob<string>("/src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const users: string[] = [];
    for (const [file, text] of Object.entries(sources)) {
      if (file.includes(".test.")) continue;
      for (const m of text.matchAll(/(?:^|\n)\s*(import|export)\s+(type\s+)?[^;]*?\bfrom\s+["'][^"']*\/garageBackup["']|(?:^|\n)\s*import\s+["'][^"']*\/garageBackup["']|(?:\bimport)\s*\(\s*["'][^"']*\/garageBackup["']\s*\)/g)) {
        if (m[2]) continue;
        users.push(file + (m[0].includes("import(") ? " dynamic" : " static"));
      }
    }
    expect(users.sort()).toEqual(["/src/pages/GaragePage.tsx dynamic", "/src/pages/garage/loadBackup.ts dynamic"]);
  });

  it("keeps recording cars before the backup code is loaded, and loads it for a backup", async () => {
    touchCar("WVWZZZ1KZ6W000001", "Van", "", 0);
    expect(garageStore.get().cars.map((c) => c.name)).toEqual(["Van"]);
    expect(loaded.count).toBe(0);

    await loadGarageBackup(JSON.stringify({ version: 2, cars: [] }));
    expect(loaded.count).toBe(1);
    expect(garageStore.get().cars.map((c) => c.name)).toEqual(["Van"]);

    touchCar("WAUZZZ8V0JA000001", "Car", "", 0);
    expect(garageStore.get().cars.map((c) => c.name).sort()).toEqual(["Car", "Van"]);
  });

  it("leaves a locked Garage unchanged", async () => {
    garageStore.set({ locked: true });
    await expect(loadGarageBackup(JSON.stringify({ version: 2, cars: [] }))).rejects.toThrow();
    expect(garageStore.get().cars).toEqual([]);
  });
});
