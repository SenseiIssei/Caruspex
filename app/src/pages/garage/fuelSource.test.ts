import { beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageFuelSource } from "../../api";

// Only the commands are replaced; the modules below also read the constants of the API.
vi.mock("../../api", async (original) => ({
  ...(await original<typeof import("../../api")>()),
  call: vi.fn(() => Promise.resolve()),
}));

const { createManualCar, findCar, garageStore } = await import("../../state/garage");
const { importGarage, serialiseGarage } = await import("../../state/garageBackup");
const { applyFuelSearch, chooseFuelHit, confirmFuelSource, failFuelSearch, fuelStandIn, setFuelSource, setFuelSourceEnabled, startFuelSearch } = await import("../../state/fuelSourceState");

const E350: GarageFuelSource = {
  pack: "ford-e-series-1999-pwm",
  name: "Fuel level",
  header: "C410F1",
  request: "2216C1",
  unit: "%",
  source: "David Lang, measurement on his own 1999 Ford E-350 V10 (J1850 PWM, C410F1)",
  enabled: true,
};

describe("garage fuelSource", () => {
  beforeEach(() => {
    garageStore.set({ cars: [], loaded: true, locked: false, fuelSearch: {} });
  });

  it("stores a value of this model with its source and lets the owner switch it off", () => {
    const id = createManualCar("Van", "");
    applyFuelSearch(id, { kind: "selected", hit: E350, enabled: true, needsConfirmation: false });
    expect(findCar(id)?.fuelSource?.request).toBe("2216C1");
    expect(findCar(id)?.fuelSource?.source).toContain("David Lang");
    expect(findCar(id)?.fuelSource?.enabled).toBe(true);
    setFuelSourceEnabled(id, false);
    expect(findCar(id)?.fuelSource?.enabled).toBe(false);
  });

  it("does not store a value from other models until the owner confirms it in one click", () => {
    const id = createManualCar("Truck", "");
    const family = { ...E350, otherModels: true, request: "22002F", header: "7E0", reading: 43 };
    applyFuelSearch(id, { kind: "selected", hit: family, enabled: false, needsConfirmation: true });
    expect(findCar(id)?.fuelSource).toBeUndefined();
    chooseFuelHit(id, family);
    expect(findCar(id)?.fuelSource?.enabled).toBe(true);
    expect(findCar(id)?.fuelSource?.needsConfirmation).toBe(false);
    expect(findCar(id)?.fuelSource?.key).toBeUndefined();
  });

  it("keeps searching active until fuel_source_detected arrives or fails", () => {
    const id = createManualCar("Coupe", "");
    startFuelSearch(id);
    expect(garageStore.get().fuelSearch[id]?.searching).toBe(true);
    applyFuelSearch(id, { kind: "offerFamily" });
    expect(garageStore.get().fuelSearch[id]?.searching).toBe(false);
    expect(garageStore.get().fuelSearch[id]?.outcome?.kind).toBe("offerFamily");

    startFuelSearch(id);
    applyFuelSearch(id, { kind: "notConnected" });
    expect(garageStore.get().fuelSearch[id]).toEqual({ searching: false, outcome: { kind: "notConnected" } });

    startFuelSearch(id);
    failFuelSearch(id);
    expect(garageStore.get().fuelSearch[id]?.searching).toBe(false);
  });

  it("confirmFuelSource activates a legacy unconfirmed source", () => {
    const id = createManualCar("Wagon", "");
    setFuelSource(id, { ...E350, enabled: false, needsConfirmation: true });
    confirmFuelSource(id);
    expect(findCar(id)?.fuelSource?.enabled).toBe(true);
    expect(findCar(id)?.fuelSource?.needsConfirmation).toBe(false);
  });

  it("round-trips fuelSource through serialiseGarage and importGarage", () => {
    const id = createManualCar("Tourer", "");
    setFuelSource(id, E350);
    const backup = serialiseGarage();
    expect(backup).toContain("fuelSource");
    garageStore.set({ cars: [], loaded: true, locked: false, fuelSearch: {} });
    expect(importGarage(backup)).toBe(1);
    expect(findCar(id)?.fuelSource?.request).toBe("2216C1");
    expect(findCar(id)?.fuelSource?.header).toBe("C410F1");
  });

  it("rejects unitless fuel sources and uses resolved key or pack reference in fuelStandIn", () => {
    expect(fuelStandIn({ ...E350, unit: "" }, 60, 42)).toBeUndefined();
    expect(fuelStandIn({ ...E350, unit: "%" }, undefined, 42)).toEqual({ pid: 0x2f, key: 42, always: true, factor: 1, offset: 0 });
    expect(fuelStandIn({ ...E350, unit: "l" }, 50, 42)?.factor).toBe(2);
    expect(fuelStandIn({ ...E350, unit: "l" }, undefined, 42)).toBeUndefined();
    expect(fuelStandIn({ ...E350, unit: "%" }, undefined, 0)).toEqual({
      pid: 0x2f,
      key: 0,
      pack: "ford-e-series-1999-pwm",
      header: "C410F1",
      request: "2216C1",
      name: "Fuel level",
      always: true,
      factor: 1,
      offset: 0,
    });
  });
});
