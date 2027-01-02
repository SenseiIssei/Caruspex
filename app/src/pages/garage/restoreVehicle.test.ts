// Restoring and merging the settings of a car from a Garage backup.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { call, type GarageCar } from "../../api";
import { confirm } from "../../components/Modal";
import { toast } from "../../components/Toast";
import { setLanguage } from "../../i18n";
import { unitsStore } from "../../lib/units";
import { garageStore, setEngine, setTankLitres } from "../../state/garage";
import { importGarage, previewGarageImport, serialiseGarage } from "../../state/garageBackup";
import { loadGarageBackup } from "./loadBackup";

vi.mock("../../api", async (original) => {
  const api = await original<typeof import("../../api")>();
  return { ...api, call: vi.fn(api.call) };
});
vi.mock("../../components/Modal", () => ({ confirm: vi.fn() }));
vi.mock("../../components/Toast", () => ({ toast: vi.fn() }));

const asked = vi.mocked(confirm);
const told = vi.mocked(toast);

const A = "car-00000000000a";
const B = "car-00000000000b";
const C = "car-00000000000c";

const car = (id: string, extra: Partial<GarageCar> = {}): GarageCar => ({
  id,
  vin: "",
  name: id === A ? "Van" : id === B ? "Car" : "New",
  description: "",
  bodyStyle: 0,
  note: "",
  firstSeen: "2026-12-01T10:00:00",
  lastSeen: "2026-12-01T10:00:00",
  checks: [],
  trips: [],
  fuel: [],
  services: [],
  ...extra,
});

const before = { tankLitres: 55, tankSizeSource: "user", engineFuel: 1, displacementLitres: 2 } as const;
const saved = { tankLitres: 70, tankSizeSource: "derived", engineFuel: 2, displacementLitres: 3 } as const;
const backup = (...cars: object[]) => JSON.stringify({ version: 2, cars });
const get = (id: string) => garageStore.get().cars.find((c) => c.id === id)!;

// The text of a dialog, as the list of its parts.
function dialogText(node: unknown): string {
  if (node == null || typeof node === "boolean") return "";
  if (Array.isArray(node)) return node.map(dialogText).join("\n");
  if (typeof node === "object" && "props" in node) return dialogText((node as { props: { children?: unknown } }).props.children);
  return String(node);
}

beforeEach(async () => {
  await setLanguage("en");
  unitsStore.set({ system: "metric", currency: "EUR" });
  asked.mockReset();
  told.mockReset();
  asked.mockResolvedValue(true);
  garageStore.set({ cars: [car(A, before), car(B, before)], loaded: true, locked: false });
});

describe("restoring the vehicle record from a backup", () => {
  it("loads nothing from a backup the garage file could not hold", async () => {
    const cars = garageStore.get().cars;
    vi.mocked(call).mockRejectedValueOnce(new Error("invalid type"));
    await expect(loadGarageBackup(backup({ ...car(C), name: 5 }))).rejects.toThrow("invalid type");
    expect(vi.mocked(call)).toHaveBeenCalledWith("garage_check", { cars: [...cars, expect.objectContaining({ id: C, name: 5 })] });
    expect(garageStore.get().cars).toBe(cars);
    expect(asked).not.toHaveBeenCalled();
  });

  it("replaces the values of an existing car after the owner confirms", async () => {
    let whileAsking: GarageCar[] = [];
    asked.mockImplementation(async () => {
      whileAsking = structuredClone(garageStore.get().cars);
      return true;
    });
    await loadGarageBackup(serialiseGarage([car(A, saved), car(C, saved)]));
    expect(asked).toHaveBeenCalledTimes(1);
    const question = asked.mock.calls[0]![0];
    expect(dialogText(question.text)).toContain("Van: Fuel tank size: 55 l \u2192 70 l");
    expect(dialogText(question.text)).toContain("Fuel: Petrol \u2192 Diesel");
    expect(dialogText(question.text)).toContain("Engine size: 2 l \u2192 3 l");
    expect(dialogText(question.text)).toContain("Source of the fuel tank size");
    expect(whileAsking.map((c) => c.id)).toEqual([A, B]);
    expect(whileAsking[0]).toMatchObject(before);
    expect(get(A)).toMatchObject(saved);
    expect(get(B)).toMatchObject(before);
    expect(get(C)).toMatchObject(saved);
  });

  it("loads nothing and keeps the current values when the owner declines", async () => {
    asked.mockResolvedValue(false);
    const start = structuredClone(garageStore.get().cars);
    await loadGarageBackup(serialiseGarage([car(A, { ...saved, fuel: [{ date: "2026-12-02", odometerKm: 10, litres: 20, pricePerLitre: 1.5, full: false }] }), car(C, saved)]));
    expect(asked).toHaveBeenCalledTimes(1);
    expect(garageStore.get().cars).toEqual(start);
    expect(told).not.toHaveBeenCalled();

    // Without a confirmation the import itself replaces nothing either.
    importGarage(serialiseGarage([car(A, saved)]));
    expect(get(A)).toMatchObject(before);
  });

  it("keeps current values that the backup does not give or gives invalid, and says so", async () => {
    const bad = [
      { tankLitres: -4, tankSizeSource: "user", engineFuel: 7, displacementLitres: 9 },
      { tankLitres: "70", tankSizeSource: "derived", engineFuel: "2", displacementLitres: 0 },
      { tankLitres: 0, engineFuel: null, displacementLitres: -1 },
    ];
    await loadGarageBackup(backup({ id: A }));
    expect(get(A)).toMatchObject(before);
    expect(asked).toHaveBeenCalledTimes(1);
    let text = dialogText(asked.mock.calls[0]![0].text);
    expect(text).toContain("Van: Fuel tank size is missing from the backup. The current value was kept.");
    expect(text).toContain("Van: Fuel is missing from the backup. The current value was kept.");
    expect(text).toContain("Van: Engine size is missing from the backup. The current value was kept.");

    for (const values of bad) {
      asked.mockClear();
      await loadGarageBackup(backup({ id: A, ...values }));
      expect(get(A)).toMatchObject(before);
      expect(asked).toHaveBeenCalledTimes(1);
      expect(asked.mock.calls[0]![0].cancel).toBeUndefined();
      text = dialogText(asked.mock.calls[0]![0].text);
      expect(text).toContain("Van: Fuel tank size in the backup is invalid. The current value was kept.");
      expect(text).toContain("Van: Engine size in the backup is invalid. The current value was kept.");
    }
  });

  it("restores valid values beside invalid ones", async () => {
    await loadGarageBackup(backup({ id: A, tankLitres: -1, tankSizeSource: "derived", engineFuel: 2, displacementLitres: 2 }));
    expect(get(A)).toMatchObject({ tankLitres: 55, tankSizeSource: "user", engineFuel: 2, displacementLitres: 2 });
    expect(asked).toHaveBeenCalledTimes(2);
  });

  it("keeps the tank size and its source together", async () => {
    await loadGarageBackup(backup({ id: A, ...before, tankSizeSource: "guessed" }));
    expect(get(A)).toMatchObject(before);
    expect(dialogText(asked.mock.calls[0]![0].text)).toContain(
      "Van: Source of the fuel tank size in the backup is invalid. The current value was kept.",
    );

    asked.mockClear();
    await loadGarageBackup(backup({ id: A, ...saved, tankSizeSource: undefined }));
    expect(get(A)).toMatchObject({ tankLitres: 70, engineFuel: 2, displacementLitres: 3 });
    expect(get(A)).not.toHaveProperty("tankSizeSource");
    expect(dialogText(asked.mock.calls[0]![0].text)).toContain("Source of the fuel tank size");
    expect(dialogText(asked.mock.calls[1]![0].text)).toContain("The restored fuel tank size has no specified source.");

    asked.mockClear();
    await loadGarageBackup(backup(car(B, { ...before, tankSizeSource: "derived" })));
    expect(asked).toHaveBeenCalledTimes(1);
    expect(get(B)).toMatchObject({ tankLitres: 55, tankSizeSource: "derived" });
  });

  it("copies all values into a new car and fills values a car does not have, without asking", async () => {
    garageStore.set({ cars: [car(A)], loaded: true });
    await loadGarageBackup(serialiseGarage([car(A, saved), car(C, { ...saved, displacementLitres: 6.8 })]));
    expect(asked).not.toHaveBeenCalled();
    expect(get(A)).toMatchObject(saved);
    expect(get(C)).toMatchObject({ ...saved, displacementLitres: 6.8 });

    asked.mockClear();
    await loadGarageBackup(serialiseGarage(garageStore.get().cars));
    expect(asked).not.toHaveBeenCalled();

    garageStore.set({ cars: [], loaded: true });
    await loadGarageBackup(backup(car(C, { tankLitres: -4, tankSizeSource: "user", engineFuel: 2, displacementLitres: 12 })));
    expect(get(C).id).toBe(C);
    expect(get(C)).not.toHaveProperty("tankLitres");
    expect(get(C)).not.toHaveProperty("tankSizeSource");
    expect(get(C)).not.toHaveProperty("displacementLitres");
    expect(get(C)).toMatchObject({ engineFuel: 2 });
    expect(dialogText(asked.mock.calls[0]![0].text)).toContain("New: Fuel tank size in the backup is invalid and was not loaded.");
  });

  it("asks again when a value changes while the question is open", async () => {
    let first = true;
    asked.mockImplementation(async () => {
      if (!first) return false;
      first = false;
      setTankLitres(A, 60);
      setEngine(A, { displacementLitres: 2.5 });
      return true;
    });
    await loadGarageBackup(serialiseGarage([car(A, saved)]));
    expect(asked).toHaveBeenCalledTimes(2);
    expect(dialogText(asked.mock.calls[1]![0].text)).toContain("60 l \u2192 70 l");
    expect(get(A)).toMatchObject({ tankLitres: 60, displacementLitres: 2.5, engineFuel: 1 });
  });

  it("restores the name, note, model, 3D model and fuel level source of an existing car", async () => {
    const source = (request: string) => ({ name: request, request, unit: "%", source: "", unconfirmed: false, otherModels: false, enabled: true, needsConfirmation: false, standard: request === "012F" });
    garageStore.set({
      cars: [car(A, { ...before, name: "Changed", note: "new note", model: "Ford|E|II", xrayModel: "C:/new.glb", fuelSource: source("012F") })],
      loaded: true,
    });
    const text = serialiseGarage([car(A, { ...before, note: "saved note", model: "Ford|E|I", xrayModel: "C:/saved.glb", xrayModelTurned: true, fuelSource: source("2216C1") })]);
    await loadGarageBackup(text);
    expect(asked).toHaveBeenCalledTimes(1);
    const question = dialogText(asked.mock.calls[0]![0].text);
    for (const part of ["Van", "Note", "Model", "Own 3D model", "Fuel level source", "2216C1"]) expect(question).toContain(part);
    expect(get(A)).toMatchObject({ name: "Van", note: "saved note", model: "Ford|E|I", xrayModel: "C:/saved.glb", xrayModelTurned: true });
    expect(get(A).fuelSource?.request).toBe("2216C1");
  });

  it("merges boards, own values and lookup tables by name, and restores an item that both have", async () => {
    const mine = {
      boards: [{ name: "Mine", tiles: [] }, { name: "Shared", tiles: [{ value: "pid:13", form: "round", size: "large" }] }],
      ownValues: { off: ["own|a"], along: ["own|b"], keep: [], chains: { "pid:012F": [{ id: "stand-in", owner: "user", source: "own|a", factor: 1, offset: 0, enabled: true, standInMode: "always" as const }] } },
      lookupTables: { fuel: [[0, 0], [100, 50]], only: [[0, 1]] } as Record<string, [number, number][]>,
    };
    const saved = {
      boards: [{ name: "Shared", tiles: [] }, { name: "Saved", tiles: [] }],
      ownValues: { off: [], along: ["own|a", "own|c"], keep: [], chains: { "pid:012F": [{ id: "stand-in", owner: "user", source: "own|b", factor: 1, offset: 0, enabled: false, standInMode: "missing" as const }] } },
      lookupTables: { fuel: [[0, 0], [100, 70]], added: [[1, 2]] } as Record<string, [number, number][]>,
    };
    garageStore.set({ cars: [car(A, { ...before, ...mine })], loaded: true });
    const text = serialiseGarage([car(A, { ...before, ...saved })]);
    const changes = previewGarageImport(text).changes;
    expect(changes.map((c) => c.field + ":" + c.item).sort()).toEqual(["Boards:Shared", "LookupTables:fuel", "OwnValues:own|a", "OwnValues:pid:012F"]);
    await loadGarageBackup(text);
    expect(asked).toHaveBeenCalledTimes(1);
    const question = dialogText(asked.mock.calls[0]![0].text);
    expect(question).toContain('Boards "Shared"');
    expect(question).toContain('Lookup tables "fuel"');
    expect(get(A).boards).toEqual([mine.boards[0], saved.boards[0], saved.boards[1]]);
    expect(get(A).lookupTables).toEqual({ fuel: [[0, 0], [100, 70]], only: [[0, 1]], added: [[1, 2]] });
    expect(get(A).ownValues).toEqual({ off: [], along: ["own|a", "own|b", "own|c"], chains: { "pid:012F": [{ id: "stand-in", owner: "user", source: "own|b", factor: 1, offset: 0, enabled: false, standInMode: "missing" as const }] } });
  });

  it("keeps the chains and the fuel data of the car, and adds those of the backup", () => {
    const stage = (id: string, factor = 1) => ({ id, owner: "user", formula: "INPUT()", factor, offset: 0, enabled: true });
    const none = { off: [], along: [] };
    const mine = { ...none, chains: { "pid:012F": [stage("a")], "pid:0105": [stage("b")] }, collectFuelData: true, integratorOff: true };
    garageStore.set({ cars: [car(A, { ownValues: mine })], loaded: true, locked: false });
    // An older backup knows nothing of them.
    importGarage(serialiseGarage([car(A, { ownValues: { ...none, off: ["own|x"] } })]));
    expect(get(A).ownValues).toMatchObject({ ...mine, off: ["own|x"] });
    // A newer one brings more of them.
    const more = { "pid:012F": [stage("a", 2)], "spn:96": [stage("c")] };
    importGarage(serialiseGarage([car(A, { ownValues: { ...none, chains: more } })]));
    const now = get(A).ownValues!;
    expect(Object.keys(now.chains!).sort()).toEqual(["pid:0105", "pid:012F", "spn:96"]);
    expect(now.collectFuelData).toBe(true);
  });

  it("leaves out a broken stage instead of the whole backup", () => {
    const good = { id: "a", owner: "user", formula: "INPUT()", factor: 1, offset: 0, enabled: true };
    const chains = { "pid:012F": [{ ...good, factor: null }, { id: "b", helpers: "x" }, 7, { formula: "1" }], "pid:0105": "x", "spn:96": [] };
    garageStore.set({ cars: [], loaded: true, locked: false });
    importGarage(JSON.stringify({ version: 2, cars: [{ id: A, ownValues: { off: [], along: [], chains } }] }));
    expect(get(A).ownValues?.chains).toEqual({ "pid:012F": [good, { id: "b", owner: "user", factor: 1, offset: 0, enabled: true }] });
    importGarage(JSON.stringify({ version: 2, cars: [{ id: B, ownValues: { off: [], along: [], chains: [] } }] }));
    expect(get(B).ownValues?.chains).toBeUndefined();
  });

  it("adds items only in the backup without asking, and keeps items only on the car", async () => {
    garageStore.set({ cars: [car(A, { ...before, boards: [{ name: "Mine", tiles: [] }] })], loaded: true });
    await loadGarageBackup(serialiseGarage([car(A, { ...before, boards: [{ name: "Mine", tiles: [] }, { name: "Saved", tiles: [] }] })]));
    expect(asked).not.toHaveBeenCalled();
    expect(get(A).boards?.map((b) => b.name)).toEqual(["Mine", "Saved"]);
    await loadGarageBackup(serialiseGarage([car(A, { ...before, boards: [{ name: "Saved", tiles: [] }] })]));
    expect(asked).not.toHaveBeenCalled();
    expect(get(A).boards?.map((b) => b.name)).toEqual(["Mine", "Saved"]);
  });

  it("joins records and keeps identity and the remembered connection", async () => {
    const fill = (date: string, odometerKm: number) => ({ date, odometerKm, litres: 20, pricePerLitre: 1.5, full: true });
    garageStore.set({
      cars: [car(A, { ...before, fuel: [fill("2026-12-01", 100)], trips: [], connection: { kind: "ble", device: "AA" }, lastSeen: "2026-12-20T10:00:00" })],
      loaded: true,
    });
    await loadGarageBackup(
      serialiseGarage([car(A, { ...before, fuel: [fill("2026-12-01", 100), fill("2026-12-05", 400)], connection: { kind: "serial", device: "COM3" }, lastSeen: "2026-12-02T10:00:00" })]),
    );
    expect(asked).not.toHaveBeenCalled();
    expect(get(A).fuel.map((f) => f.date)).toEqual(["2026-12-01", "2026-12-05"]);
    expect(get(A).connection).toEqual({ kind: "ble", device: "AA" });
    expect(get(A).lastSeen).toBe("2026-12-20T10:00:00");
  });

  it("loads nothing when the owner declines a change of an item", async () => {
    asked.mockResolvedValue(false);
    garageStore.set({ cars: [car(A, { ...before, lookupTables: { fuel: [[0, 1]] } })], loaded: true });
    const start = structuredClone(garageStore.get().cars);
    await loadGarageBackup(serialiseGarage([car(A, { ...before, lookupTables: { fuel: [[0, 2]], more: [[1, 1]] } })]));
    expect(asked).toHaveBeenCalledTimes(1);
    expect(garageStore.get().cars).toEqual(start);
  });

  it("keeps the items of a list that the backup gives in a form that cannot be read, and says so", async () => {
    garageStore.set({ cars: [car(A, { ...before, boards: [{ name: "Mine", tiles: [] }], lookupTables: { fuel: [[0, 1]] } })], loaded: true });
    await loadGarageBackup(backup(car(A, { ...before, boards: "broken" as unknown as GarageCar["boards"], lookupTables: [] as unknown as GarageCar["lookupTables"] })));
    expect(get(A).boards).toEqual([{ name: "Mine", tiles: [] }]);
    expect(get(A).lookupTables).toEqual({ fuel: [[0, 1]] });
    const text = dialogText(asked.mock.calls[0]![0].text);
    expect(text).toContain("Boards in the backup is invalid. The current value was kept.");
    expect(text).toContain("Lookup tables in the backup is invalid. The current value was kept.");
  });

  it("keeps object-form lookupTables with interp step and drops invalid interp", async () => {
    garageStore.set({ cars: [car(A, { ...before })], loaded: true });
    await loadGarageBackup(
      backup(
        car(A, {
          ...before,
          lookupTables: {
            steps: { points: [[0, 1], [0.7, 2]], interp: "step" },
            bad: { points: [[0, 1]], interp: "cubic" } as unknown as [number, number][],
          },
        }),
      ),
    );
    expect(get(A).lookupTables).toEqual({
      steps: { points: [[0, 1], [0.7, 2]], interp: "step" },
    });
  });

  const tile = (pid: number) => ({ value: "pid:" + pid, form: "round", size: "large" }) as const;

  it("tells boards without a name and boards of the same name apart by their order", async () => {
    const boards = [{ name: "", tiles: [tile(12)] }, { name: "", tiles: [tile(13)] }, { name: "Trip", tiles: [tile(4)] }, { name: "Trip", tiles: [tile(5)] }];
    garageStore.set({ cars: [car(A, { ...before, boards })], loaded: true });
    // Its own backup changes nothing.
    await loadGarageBackup(serialiseGarage());
    expect(asked).not.toHaveBeenCalled();
    expect(get(A).boards).toEqual(boards);
    // One changed board without a name: the question names it as the page does.
    await loadGarageBackup(serialiseGarage([car(A, { ...before, boards: [boards[0]!, { name: "", tiles: [tile(66)] }] })]));
    expect(asked).toHaveBeenCalledTimes(1);
    const question = dialogText(asked.mock.calls[0]![0].text);
    expect(question).toContain('Boards "Board 2"');
    expect(question).not.toContain('"Board 1"');
    expect(get(A).boards).toEqual([boards[0], { name: "", tiles: [tile(66)] }, boards[2], boards[3]]);
  });

  it("adds boards only up to the limit and names the others", async () => {
    const board = (name: string) => ({ name, tiles: [tile(13)] });
    garageStore.set({ cars: [car(A, { ...before, boards: ["a", "b", "c", "d"].map(board) })], loaded: true });
    await loadGarageBackup(serialiseGarage([car(A, { ...before, boards: ["e", "f", "g", "h"].map(board) })]));
    expect(get(A).boards?.map((b) => b.name)).toEqual(["a", "b", "c", "d", "e", "f"]);
    expect(asked).toHaveBeenCalledTimes(1);
    expect(dialogText(asked.mock.calls[0]![0].text)).toContain("Van: A car has at most 6 boards. Not loaded: g, h");
  });

  it("keeps a note that was written after the backup", async () => {
    garageStore.set({ cars: [car(A, { ...before, note: "timing belt done", description: "blue" })], loaded: true });
    await loadGarageBackup(serialiseGarage([car(A, before)]));
    expect(get(A)).toMatchObject({ note: "timing belt done", description: "blue" });
    expect(asked).toHaveBeenCalledTimes(1);
    expect(dialogText(asked.mock.calls[0]![0].text)).toContain("Van: Note is missing from the backup. The current value was kept.");
    expect(told).toHaveBeenCalledWith("1 car taken over, nothing was deleted.", "success");
  });

  it("does not say that nothing was deleted when values were replaced", async () => {
    await loadGarageBackup(serialiseGarage([car(A, saved)]));
    expect(told).toHaveBeenCalledWith("The backup was loaded, and the values you confirmed were replaced.", "success");
  });

  it("loads nothing while the garage file is locked", async () => {
    garageStore.set({ cars: [], loaded: true, locked: true });
    await expect(loadGarageBackup(serialiseGarage([car(A, saved)]))).rejects.toThrow("cannot be opened right now");
    expect(garageStore.get().cars).toEqual([]);
    garageStore.set({ locked: false });
  });

  it("refuses a file that is no backup and changes nothing", async () => {
    const start = structuredClone(garageStore.get().cars);
    await expect(loadGarageBackup("{")).rejects.toThrow();
    expect(garageStore.get().cars).toEqual(start);
    expect(asked).not.toHaveBeenCalled();
  });
});
