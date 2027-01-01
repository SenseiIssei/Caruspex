import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CustomRow, GarageFuelSource } from "../api";

vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  call: vi.fn(() => Promise.resolve()),
}));

const { createManualCar, findCar, garageStore, importGarage, serialiseGarage, setOwnValues } = await import("./garage");
const { cleanOwnValues, refOf } = await import("./ownValues");
const { removeChainStage, setValueStandIn, syncFuelSourceChain, toggleChainStage, valueStandIn } = await import("./chainEditing");
const { changeFuelStage, confirmFuelSource, setFuelSource, setFuelSourceEnabled } = await import("./fuelSourceState");

const row = (key: number, name: string, unit = "%", pack = ""): CustomRow => ({
  key, name, shortName: name, unit, pack, source: "", request: "2216C1", header: "C410F1",
});
const fuelRow = row(1, "Fuel level", "%", "ford");
const litres = { ...row(2, "Fuel litres", "l", "ford"), request: "2216C2" };
const temp = { ...row(3, "Temperature", "°F"), request: "221003" };
const fuel: GarageFuelSource = {
  pack: "ford", name: "Fuel litres", header: "C410F1", request: "2216C2", unit: "l", source: "pack", enabled: true,
};

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true, locked: false, fuelSearch: {} });
});

describe("saving stand-ins as chain stages", () => {
  it("saves only the chain stage, keeps other stages and ids, and restores from a backup", () => {
    const id = createManualCar("Van");
    const existing = { id: "stand-in", owner: "calibration", formula: "INPUT() + 1", factor: 1, offset: 0, enabled: true };
    const initial = cleanOwnValues({
      keep: [refOf(temp)],
      chains: { "pid:012F": [existing] },
      collectFuelData: true,
    });
    const values = setValueStandIn(initial, refOf(fuelRow), 0x2f, false, [0x0d]);
    expect(values.keep).toEqual(initial.keep);
    expect(values.chains["pid:012F"]![1]).toEqual(existing);
    expect(values.chains["pid:012F"]![0]).toEqual(
      { id: "stand-in-2", owner: "user", source: refOf(fuelRow), factor: 1, offset: 0, enabled: true, standInMode: "missing" },
    );
    expect(setValueStandIn(initial, refOf(fuelRow), 0x2f, false, [0x2f]).chains["pid:012F"]![0]!.enabled).toBe(false);

    setOwnValues(id, values);
    const stored = findCar(id)!.ownValues!;
    expect(stored).not.toHaveProperty("standIns");
    expect(stored.collectFuelData).toBe(true);

    const backup = serialiseGarage();
    expect(backup).not.toContain('"standIns"');
    garageStore.set({ cars: [] });
    importGarage(backup);
    const current = cleanOwnValues(findCar(id)!.ownValues);
    expect(current.chains).toEqual(values.chains);

    setOwnValues(id, removeChainStage(current, "pid:012F", "stand-in-2"));
    expect(findCar(id)!.ownValues!.chains).toEqual({ "pid:012F": [existing] });
  });

  it("saves stages that were switched off or scaled as chain stages only", () => {
    const id = createManualCar("Van");
    const values = setValueStandIn(cleanOwnValues(null), refOf(fuelRow), 0x2f, true, [0x2f]);
    setOwnValues(id, values);
    setOwnValues(id, toggleChainStage(cleanOwnValues(findCar(id)!.ownValues), "pid:012F", "stand-in", false));
    expect(findCar(id)!.ownValues).not.toHaveProperty("standIns");
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]![0]!.enabled).toBe(false);

    const scaled = {
      ...values,
      chains: { "pid:012F": [{ ...values.chains["pid:012F"]![0]!, factor: 2 }] },
    };
    setOwnValues(id, scaled);
    expect(findCar(id)!.ownValues).not.toHaveProperty("standIns");
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]![0]!.factor).toBe(2);
  });

  it("does not convert stand-ins of the earlier separate list", () => {
    const earlier = { chains: {}, standIns: [{ pid: 0x2f, value: refOf(fuelRow), always: true }] };
    expect(cleanOwnValues(earlier)).toEqual({ off: [], along: [], chains: {}, keep: [] });
  });
});

describe("the value dialog", () => {
  it("writes, moves and removes chain stages while keeping other stages", () => {
    const smooth = { id: "smooth", owner: "user", formula: "INPUT() * 2", factor: 1, offset: 0, enabled: true };
    let values = cleanOwnValues({
      chains: { "pid:012F": [smooth] },
    });
    values = setValueStandIn(values, refOf(fuelRow), 0x2f, false, []);
    expect(values).not.toHaveProperty("standIns");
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
    // The Garage control keeps the details of the detected source.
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
