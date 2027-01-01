import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CustomRow, GarageFuelSource, PidInfo } from "../api";

vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  call: vi.fn(() => Promise.resolve()),
}));

const { createManualCar, findCar, garageStore, importGarage, serialiseGarage, setOwnValues } = await import("./garage");
const { cleanOwnValues, refOf } = await import("./ownValues");
const { migrateStandInsToChains, removeChainStage, setValueStandIn, syncFuelSourceChain, toggleChainStage, valueStandIn } = await import("./chainEditing");
const { changeFuelStage, confirmFuelSource, setFuelSource, setFuelSourceEnabled } = await import("./fuelSourceState");

const row = (key: number, name: string, unit = "%", pack = ""): CustomRow => ({
  key, name, shortName: name, unit, pack, source: "", request: "2216C1", header: "C410F1",
});
const fuelRow = row(1, "Fuel level", "%", "ford");
const litres = { ...row(2, "Fuel litres", "l", "ford"), request: "2216C2" };
const temp = { ...row(3, "Temperature", "°F"), request: "221003" };
const rows = [fuelRow, litres, temp];
const pids = [
  { key: 0x2f, pid: 0x2f, name: "Fuel level", unit: "%", isText: false },
  { key: 0x05, pid: 0x05, name: "Coolant", unit: "°C", isText: false },
  { key: 0x01, pid: 0x01, name: "Status", unit: "", isText: true },
] as unknown as PidInfo[];
const fuel: GarageFuelSource = {
  pack: "ford", name: "Fuel litres", header: "C410F1", request: "2216C2", unit: "l", source: "pack", enabled: true,
};

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true, locked: false, fuelSearch: {} });
});

describe("saving stand-ins as chain stages", () => {
  it("waits for the car's PIDs, preserves the original choice, and is idempotent", () => {
    const initial = cleanOwnValues({
      keep: [refOf(temp)],
      standIns: [{ pid: 0x2f, value: refOf(fuelRow), always: false }],
    });
    expect(migrateStandInsToChains(initial, rows, pids, [])).toBe(initial);

    const supported = migrateStandInsToChains(initial, rows, pids, [0x0d, 0x2f]);
    expect(supported.standIns).toEqual([]);
    expect(supported.keep).toEqual(initial.keep);
    expect(supported.chains["pid:012F"]).toEqual([
      { id: "stand-in", owner: "user", source: refOf(fuelRow), factor: 1, offset: 0, enabled: false, standInMode: "missing" },
    ]);
    expect(migrateStandInsToChains(supported, rows, pids, [0x0d, 0x2f])).toBe(supported);

    const missing = migrateStandInsToChains(initial, rows, pids, [0x0d]);
    expect(missing.chains["pid:012F"]![0]!.enabled).toBe(true);
  });

  it("leaves unavailable, incompatible and text entries unchanged", () => {
    const initial = cleanOwnValues({
      standIns: [
        { pid: 0x2f, value: refOf(temp), always: true },
        { pid: 0x05, value: "own|7E0|220000|Missing", always: true },
        { pid: 0x01, value: refOf(fuelRow), always: true },
      ],
    });
    expect(migrateStandInsToChains(initial, rows, pids, [0x0d])).toBe(initial);
  });

  it("does not overwrite existing stages when ids collide or a backup conflicts", () => {
    const existing = { id: "stand-in", owner: "calibration", formula: "INPUT() + 1", factor: 1, offset: 0, enabled: true };
    const initial = cleanOwnValues({
      standIns: [{ pid: 0x05, value: refOf(temp), always: true }],
      chains: { "pid:0105": [existing] },
    });
    const migrated = migrateStandInsToChains(initial, rows, pids, []);
    expect(migrated.chains["pid:0105"]![1]).toEqual(existing);
    expect(migrated.chains["pid:0105"]![0]).toMatchObject({ id: "stand-in-2", source: refOf(temp) });

    const conflict = { ...migrated, standIns: [{ pid: 0x05, value: refOf(fuelRow), always: true }] };
    expect(migrateStandInsToChains(conflict, rows, pids, [0x05, 0x2f])).toEqual({
      ...conflict,
    });
  });

  it("keeps a compatibility copy for older apps and removes it with the stage", () => {
    const id = createManualCar("Van");
    const initial = cleanOwnValues({
      standIns: [{ pid: 0x2f, value: refOf(fuelRow), always: false }],
      collectFuelData: true,
    });
    setOwnValues(id, migrateStandInsToChains(initial, rows, pids, [0x0d]));
    const stored = findCar(id)!.ownValues!;
    expect(stored.standIns).toEqual([{ pid: 0x2f, value: refOf(fuelRow), always: false, mirrored: true }]);
    expect(stored.collectFuelData).toBe(true);

    const restored = JSON.parse(serialiseGarage()) as { cars: { ownValues?: unknown }[] };
    garageStore.set({ cars: [] });
    importGarage(JSON.stringify(restored));
    expect(findCar(id)!.ownValues!.standIns).toEqual(stored.standIns);

    const current = cleanOwnValues(findCar(id)!.ownValues);
    expect(current.standIns).toEqual([]);
    expect(migrateStandInsToChains(current, rows, pids, [0x0d])).toBe(current);

    // An older release ignores chains and drops fields it does not know when saving.
    const older = cleanOwnValues({
      off: stored.off, along: stored.along,
      standIns: stored.standIns.map(({ pid, value, always }) => ({ pid, value, always })),
    });
    expect(migrateStandInsToChains(older, rows, pids, [0x0d]).chains).toEqual(current.chains);

    setOwnValues(id, removeChainStage(current, "pid:012F", "stand-in"));
    expect(findCar(id)!.ownValues!.standIns).toEqual([]);
    expect(findCar(id)!.ownValues!.chains ?? {}).toEqual({});
  });

  it("does not give older apps a stage that was switched off or scaled by hand", () => {
    const id = createManualCar("Van");
    const values = setValueStandIn(cleanOwnValues(null), refOf(fuelRow), 0x2f, true, [0x2f]);
    setOwnValues(id, values);
    expect(findCar(id)!.ownValues!.standIns).toHaveLength(1);
    setOwnValues(id, toggleChainStage(cleanOwnValues(findCar(id)!.ownValues), "pid:012F", "stand-in", false));
    expect(findCar(id)!.ownValues?.standIns ?? []).toEqual([]);

    const scaled = {
      ...values,
      chains: { "pid:012F": [{ ...values.chains["pid:012F"]![0]!, factor: 2 }] },
    };
    setOwnValues(id, scaled);
    expect(findCar(id)!.ownValues?.standIns ?? []).toEqual([]);
  });
});

describe("the value dialog", () => {
  it("writes, moves and removes chain stages while keeping other stages", () => {
    const smooth = { id: "smooth", owner: "user", formula: "INPUT() * 2", factor: 1, offset: 0, enabled: true };
    let values = cleanOwnValues({
      standIns: [{ pid: 0x2f, value: refOf(fuelRow), always: false }],
      chains: { "pid:012F": [smooth] },
    });
    values = setValueStandIn(values, refOf(fuelRow), 0x2f, false, []);
    expect(values.standIns).toEqual([]);
    expect(values.chains["pid:012F"]!.map((s) => s.id)).toEqual(["stand-in", "smooth"]);
    expect(valueStandIn(values, refOf(fuelRow))).toEqual({ pid: 0x2f, value: refOf(fuelRow), always: false });

    values = setValueStandIn(values, refOf(fuelRow), 0x2f, true, [0x2f]);
    expect(values.chains["pid:012F"]![0]).toMatchObject({ enabled: true, standInMode: "always" });

    values = setValueStandIn(values, refOf(temp), 0x05, true, []);
    values = setValueStandIn(values, refOf(fuelRow), -1, true, []);
    expect(values.chains["pid:012F"]).toEqual([smooth]);
    expect(valueStandIn(values, refOf(fuelRow))).toBeUndefined();
    expect(valueStandIn(values, refOf(temp))?.pid).toBe(0x05);
  });
});

describe("the detected fuel source", () => {
  it("is saved as a fuel_detect stage and follows confirmation, switching and removal", () => {
    const id = createManualCar("Van");
    setFuelSource(id, { ...fuel, enabled: false, needsConfirmation: true });
    expect(findCar(id)!.ownValues?.chains?.["pid:012F"]).toBeUndefined();

    confirmFuelSource(id);
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]).toEqual([
      expect.objectContaining({
        owner: "fuel_detect",
        source: refOf(litres),
        formula: "INPUT() * 100 / car{TankCapacity}",
        enabled: true,
      }),
    ]);
    // The stored source remains available to older apps and the Garage control.
    expect(findCar(id)!.fuelSource).toMatchObject({ request: "2216C2", enabled: true });

    const current = cleanOwnValues(findCar(id)!.ownValues);
    expect(syncFuelSourceChain(current, fuel, refOf(litres))).toBe(current);

    setFuelSourceEnabled(id, false);
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]![0]!.enabled).toBe(false);
    changeFuelStage(id, true);
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]![0]!.enabled).toBe(true);
    changeFuelStage(id, undefined);
    expect(findCar(id)!.fuelSource).toBeUndefined();
    expect(findCar(id)!.ownValues?.chains?.["pid:012F"] ?? []).toEqual([]);
  });

  it("lets a manual stand-in win and restores the detected source when that is removed", () => {
    const detected = syncFuelSourceChain(cleanOwnValues(null), fuel, refOf(litres));
    const manual = setValueStandIn(detected, refOf(fuelRow), 0x2f, true, []);
    const synced = syncFuelSourceChain(manual, fuel, refOf(litres));
    expect(synced.chains["pid:012F"]!.find((s) => s.owner === "fuel_detect")!.enabled).toBe(false);

    const removed = setValueStandIn(synced, refOf(fuelRow), -1, true, []);
    expect(syncFuelSourceChain(removed, fuel, refOf(litres)).chains["pid:012F"]![0]!.enabled).toBe(true);

    const gallons = syncFuelSourceChain(cleanOwnValues(null), { ...fuel, unit: "gal" }, refOf(litres));
    expect(gallons.chains["pid:012F"]![0]!.formula).toBe("INPUT() * 378.5411784 / car{TankCapacity}");
    expect(syncFuelSourceChain(cleanOwnValues(null), { ...fuel, unit: "" }, refOf(litres)).chains).toEqual({});
  });
});
