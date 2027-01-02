import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CustomRow, GarageFuelSource } from "../api";

vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  call: vi.fn(() => Promise.resolve()),
}));

const { createManualCar, findCar, garageStore, setOwnValues } = await import("./garage");
const { importGarage, importGarageWithReport, previewGarageImport, serialiseGarage } = await import("./garageBackup");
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

  it("turns the stand-ins of a garage file from 0.41.0 into chain stages on restore", () => {
    // A small backup as 0.41.0 wrote it: stand-ins in the separate list, no chains.
    const backup = JSON.stringify({
      version: 2,
      cars: [{
        id: "car-000000000001", vin: "", name: "Van",
        ownValues: {
          off: [refOf(temp)], along: [],
          standIns: [
            { pid: 0x2f, value: refOf(fuelRow), always: false },
            { pid: 0x0c, value: "pack|ford|C410F1|221003|RPM", always: true },
          ],
        },
      }],
    });
    importGarage(backup);
    const stored = findCar("car-000000000001")!.ownValues!;
    expect(stored).not.toHaveProperty("standIns");
    expect(stored.off).toEqual([refOf(temp)]);
    expect(stored.chains).toEqual({
      "pid:012F": [{ id: "stand-in", owner: "user", source: refOf(fuelRow), factor: 1, offset: 0, enabled: false, standInMode: "missing" }],
      "pid:010C": [{ id: "stand-in", owner: "user", source: "pack|ford|C410F1|221003|RPM", factor: 1, offset: 0, enabled: true, standInMode: "always" }],
    });
  });

  it("puts a stand-in before the chain of its PID, unless the chain reads its value already", () => {
    const smooth = { id: "smooth", owner: "user", formula: "INPUT()", factor: 1, offset: 0, enabled: true };
    const rpm = { id: "rpm", owner: "user", source: "own|C410F1|221003|RPM", factor: 1, offset: 0, enabled: false };
    const backup = JSON.stringify({
      version: 2,
      cars: [{
        id: "car-000000000001", vin: "", name: "Van",
        ownValues: {
          standIns: [
            { pid: 0x2f, value: refOf(fuelRow), always: true },
            { pid: 0x0c, value: "own|C410F1|221003|RPM", always: true },
          ],
          chains: { "pid:012F": [smooth], "pid:010C": [rpm] },
        },
      }],
    });
    importGarage(backup);
    const chains = findCar("car-000000000001")!.ownValues!.chains!;
    expect(chains["pid:012F"]).toEqual([
      { id: "stand-in", owner: "user", source: refOf(fuelRow), factor: 1, offset: 0, enabled: true, standInMode: "always" },
      smooth,
    ]);
    // 0.42.0 did not add a stand-in whose value a stage of the chain already read.
    expect(chains["pid:010C"]).toEqual([rpm]);
  });

  it("adds a stand-in of an old backup before the chain the car has, when merged", () => {
    const id = createManualCar("Van");
    const smooth = { id: "smooth", owner: "user", formula: "INPUT()", factor: 1, offset: 0, enabled: true };
    setOwnValues(id, cleanOwnValues({ chains: { "pid:012F": [smooth] } }));
    const backup = JSON.stringify({
      version: 2,
      cars: [{ id, vin: "", name: "Van", ownValues: { standIns: [{ pid: 0x2f, value: refOf(fuelRow), always: true }] } }],
    });
    importGarage(backup);
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]).toEqual([
      { id: "stand-in", owner: "user", source: refOf(fuelRow), factor: 1, offset: 0, enabled: true, standInMode: "always" },
      smooth,
    ]);
    expect(findCar(id)!.ownValues).not.toHaveProperty("standIns");
  });

  it("converts a stand-in of an old backup when the car has no own values yet", () => {
    const id = createManualCar("Van");
    importGarage(JSON.stringify({
      version: 2,
      cars: [{ id, vin: "", name: "Van", ownValues: { standIns: [{ pid: 0x2f, value: refOf(fuelRow), always: true }] } }],
    }));
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]).toEqual([
      { id: "stand-in", owner: "user", source: refOf(fuelRow), factor: 1, offset: 0, enabled: true, standInMode: "always" },
    ]);
  });

  it("keeps the stand-in of the car when a chain of an old backup replaces its chain", () => {
    const id = createManualCar("Van");
    setOwnValues(id, setValueStandIn(cleanOwnValues(null), refOf(fuelRow), 0x2f, true, []));
    const before = findCar(id)!.ownValues!.chains!["pid:012F"]!;
    const smooth = { id: "smooth", owner: "user", formula: "INPUT()", factor: 1, offset: 0, enabled: true };
    const text = JSON.stringify({ version: 2, cars: [{ id, vin: "", name: "Van", ownValues: { standIns: [], chains: { "pid:012F": [smooth] } } }] });
    importGarageWithReport(text, previewGarageImport(text).changes);
    expect(findCar(id)!.ownValues!.chains!["pid:012F"]).toEqual([...before, smooth]);
  });

  it("saves a detected fuel source of an old backup as its stage", () => {
    const backup = JSON.stringify({
      version: 2,
      cars: [{
        id: "car-000000000001", vin: "", name: "Van",
        fuelSource: { pack: "ford", name: "Fuel litres", header: "C410F1", request: "2216C2", unit: "l", source: "pack", enabled: true },
      }],
    });
    importGarage(backup);
    expect(findCar("car-000000000001")!.ownValues!.chains!["pid:012F"]).toEqual([
      expect.objectContaining({ owner: "fuel_detect", source: refOf(litres), formula: "INPUT() * 100 / car{TankCapacity}", enabled: true }),
    ]);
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
