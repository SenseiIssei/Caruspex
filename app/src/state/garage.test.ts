// The way a connection went, kept per car and tried first next time.
import { describe, expect, it } from "vitest";
import type { GarageCar } from "../api";
import { garageStore, importGarage, rememberConnection, rememberedRoute, serialiseGarage } from "./garage";

function car(vin: string, lastSeen: string, connection?: GarageCar["connection"]): GarageCar {
  return {
    vin,
    name: "",
    description: "",
    bodyStyle: 0,
    note: "",
    firstSeen: lastSeen,
    lastSeen,
    checks: [],
    trips: [],
    fuel: [],
    services: [],
    ...(connection ? { connection } : {}),
  };
}

describe("remembered connections", () => {
  it("picks the car seen last with a way of that kind", () => {
    const cars = [
      car("A", "2026-11-01T10:00:00", { kind: "serial", device: "COM4", baud: 38400, protocol: "6" }),
      car("B", "2026-11-10T10:00:00", { kind: "serial", device: "COM7", baud: 115200, protocol: "3" }),
      car("C", "2026-11-12T10:00:00", { kind: "ble", device: "AA:BB", name: "OBDLink CX" }),
      car("D", "2026-11-15T10:00:00"),
    ];
    expect(rememberedRoute(cars, "serial")?.device).toBe("COM7");
    expect(rememberedRoute(cars, "ble")?.name).toBe("OBDLink CX");
    expect(rememberedRoute(cars, "tcp")).toBeNull();
  });

  it("stores the way with the adapter, but never the demo car", () => {
    garageStore.set({ cars: [car("WVWZZZ1KZ6W000001", "2026-11-17T08:00:00")], loaded: true });
    rememberConnection("WVWZZZ1KZ6W000001", { kind: "demo", device: "" }, "ELM327 v1.5");
    expect(garageStore.get().cars[0]!.connection).toBeUndefined();
    rememberConnection("WVWZZZ1KZ6W000001", { kind: "serial", device: "COM7", baud: 38400, protocol: "6" }, "ELM327 v1.5");
    const stored = garageStore.get().cars[0]!.connection!;
    expect(stored.device).toBe("COM7");
    expect(stored.adapter).toBe("ELM327 v1.5");
    expect(stored.when).not.toBe("");
  });
});

describe("a backup of the garage", () => {
  const VIN = "WVWZZZ1JZ2W000001";
  const full: GarageCar = {
    ...car(VIN, "2026-12-01T10:00:00", { kind: "serial", device: "COM7", baud: 38400, protocol: "6", adapter: "ELM327 v1.5" }),
    model: "Volkswagen|Bora|I",
    xrayModel: "C:/models/bora.glb",
    xrayModelTurned: true,
    cleared: { when: "2026-12-01T09:00:00", codes: [{ code: "P0420", text: "Catalyst" }, { code: "P0171", text: "Too lean", back: "2026-12-01T10:00:00" }] },
  };

  it("brings a car back as it was", () => {
    const backup = serialiseGarage([full]);
    garageStore.set({ cars: [], loaded: true });
    expect(importGarage(backup)).toBe(1);
    expect(garageStore.get().cars).toEqual([full]);
    // Also into a car that was seen again in the meantime.
    garageStore.set({ cars: [car(VIN, "2026-12-20T10:00:00")] });
    importGarage(backup);
    expect(garageStore.get().cars).toEqual([{ ...full, firstSeen: "2026-12-20T10:00:00", lastSeen: "2026-12-20T10:00:00" }]);
  });

  it("changes nothing the owner has said since", () => {
    const now: GarageCar = { ...car(VIN, "2026-12-20T10:00:00", { kind: "ble", device: "AA:BB" }), model: "Volkswagen|Golf|IV", xrayModel: "C:/golf.glb",
      cleared: { when: "2026-12-19T10:00:00", codes: [{ code: "P0300", text: "Misfire" }] } };
    garageStore.set({ cars: [now], loaded: true });
    importGarage(serialiseGarage([full]));
    expect(garageStore.get().cars).toEqual([now]);
  });

  it("leaves out what is no model, no file of one and no way to connect", () => {
    garageStore.set({ cars: [], loaded: true });
    const odd = { vin: VIN, model: 5, xrayModel: "\\\\server\\share\\car.glb", connection: { kind: "serial", device: "COM7", baud: "fast", when: 3 } };
    importGarage(JSON.stringify({ cars: [odd, { vin: "X", xrayModel: "C:/a.txt", connection: { kind: "demo", device: "x" } }] }));
    const [first, second] = garageStore.get().cars;
    expect(first).not.toHaveProperty("model");
    expect(first).not.toHaveProperty("xrayModel");
    expect(first!.connection).toEqual({ kind: "serial", device: "COM7" });
    expect(second).not.toHaveProperty("xrayModel");
    expect(second).not.toHaveProperty("connection");
  });

  it("takes only a clearing the backend can read", () => {
    const codes = [null, { code: 7, text: "x" }, { code: "P0420", text: 5, back: 3 }];
    garageStore.set({ cars: [], loaded: true });
    importGarage(JSON.stringify({ cars: [{ vin: VIN, cleared: { when: "2026-12-01", codes } }, { vin: "X", cleared: { when: 1, codes } }, { vin: "Y", cleared: "no" }] }));
    const [first, ...others] = garageStore.get().cars;
    expect(first!.cleared).toEqual({ when: "2026-12-01", codes: [{ code: "P0420", text: "" }] });
    for (const c of others) expect(c).not.toHaveProperty("cleared");
  });
});
