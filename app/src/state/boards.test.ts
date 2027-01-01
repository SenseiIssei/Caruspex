// What a board keeps, what it leaves out, and the line of the last minute.
import { describe, expect, it } from "vitest";
import type { CustomRow, GarageCar } from "../api";
import { History, MAX_TILES, cleanBoards, firstBoard, packRef, pidRef, refName } from "./boards";
import { garageStore, importGarage, setBoards } from "./garage";

const custom = { key: 0x100007, header: "7E0", request: "22F40C", shortName: "Öl | Druck", shortNameEn: "Oil | pressure" } as unknown as CustomRow;

describe("boards", () => {
  it("a manufacturer value is kept by what it asks, not by its key of today", () => {
    const ref = packRef("vag", custom);
    expect(packRef("vag", { ...custom, key: 0x100099, shortName: "Oil" })).toBe(ref);
    expect(packRef("vag", { ...custom, request: "22F40D" })).not.toBe(ref);
    expect(refName(ref)).toBe("Oil | pressure");
    expect(refName(pidRef(12))).toBe("");
  });

  it("leaves out what is damaged or too much", () => {
    const tile = { value: "pid:12", form: "round", size: "large" };
    expect(cleanBoards("no")).toEqual([]);
    expect(cleanBoards([null, { name: "x" }])).toEqual([]);
    const [board] = cleanBoards([{ name: 5, tiles: [null, { value: "rm -r" }, { value: "pid:5", form: "cube" }, ...Array(20).fill(tile)] }]);
    expect(board!.name).toBe("");
    expect(board!.tiles).toHaveLength(MAX_TILES);
    expect(board!.tiles[0]).toEqual({ value: "pid:5", form: "number", size: "small" });
    expect(board!.tiles[1]).toEqual(tile);
  });

  it("the first board only has what the car answers", () => {
    expect(firstBoard([0x0c, 0x05]).tiles.map((x) => x.value)).toEqual(["pid:12", "pid:5"]);
    expect(firstBoard([]).tiles.length).toBeGreaterThan(5);
  });

  it("stay with the car, and a backup brings them back", () => {
    const boards = [{ name: "Motorway", tiles: [{ value: "pid:13", form: "round", size: "large" }] }];
    const car = { vin: "WVWZZZ1JZ3W000001", name: "Golf", description: "", note: "", firstSeen: "", lastSeen: "", checks: [], fuel: [], trips: [], services: [] } as unknown as GarageCar;
    garageStore.set({ cars: [car], loaded: true, locked: false });
    setBoards(car.vin, boards);
    expect(garageStore.get().cars[0]!.boards).toEqual(boards);
    const backup = JSON.stringify({ version: 2, cars: garageStore.get().cars });
    setBoards(car.vin, []);
    expect("boards" in garageStore.get().cars[0]!).toBe(false);
    importGarage(backup);
    expect(garageStore.get().cars[0]!.boards).toEqual(boards);
    // Those of this device win over the ones of the backup.
    setBoards(car.vin, [{ name: "Mine", tiles: [] }]);
    importGarage(backup);
    expect(garageStore.get().cars[0]!.boards![0]!.name).toBe("Mine");
  });
});

describe("the last minute", () => {
  it("keeps two points a second and sixty seconds", () => {
    const h = new History();
    for (let i = 0; i <= 1000; i++) h.add(i / 10, i);
    expect(h.times.length).toBeLessThanOrEqual(121);
    expect(h.times[h.times.length - 1]! - h.times[0]!).toBeLessThanOrEqual(60);
  });

  it("starts anew after a break or a new clock", () => {
    const h = new History();
    h.add(1, 1);
    h.add(2, 1);
    h.add(30, 1);
    expect(h.times).toEqual([30]);
    h.add(0, 1);
    expect(h.times).toEqual([0]);
  });

  it("asks for no new picture while a full line is flat", () => {
    const h = new History();
    for (let i = 0; i < 60; i++) expect(h.add(i, 5)).toBe(true);
    h.add(60, 5);
    expect(h.add(61, 5)).toBe(false);
    expect(h.add(62, 6)).toBe(true);
    expect(h.add(63, 6)).toBe(true);
  });
});

it("keeps the optional fuel and distance tiles next to the normal ones and leaves out unknown tiles", () => {
  const tile = (value: string) => ({ value, form: "number", size: "small" });
  const kept = ["pid:47", "tile:fuel-below-empty", "pid:1610612760", "tile:dte-below-empty"].map(tile);
  const [board] = cleanBoards([{ name: "", tiles: [...kept, tile("tile:unknown"), tile("tile:dte-below-empty-x")] }]);
  expect(board!.tiles).toEqual(kept);
});
