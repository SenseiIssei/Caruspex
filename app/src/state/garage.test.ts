// The way a connection went, kept per car and tried first next time.
import { describe, expect, it } from "vitest";
import type { GarageCar } from "../api";
import { addCheck, addFuel, assignIds, addTrip, createManualCar, findCar, findDedicatedCar, garageStore, importGarage, latestOdometer, rememberConnection, rememberedRoute, removeCar, removeDedicatedAdapter, serialiseGarage, setDedicatedAdapter, setManualVin, setNote, updateCarFingerprint, legacyCarId } from "./garage";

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
    const migrated = { ...full, id: legacyCarId(VIN), vinSource: "obd" };
    expect(garageStore.get().cars).toEqual([migrated]);
    // Also into a car that was seen again in the meantime.
    garageStore.set({ cars: [car(VIN, "2026-12-20T10:00:00")], loaded: true });
    importGarage(backup);
    expect(garageStore.get().cars).toEqual([{ ...migrated, firstSeen: "2026-12-20T10:00:00", lastSeen: "2026-12-20T10:00:00" }]);
  });

  it("changes nothing the owner has said since", () => {
    const now: GarageCar = { ...car(VIN, "2026-12-20T10:00:00", { kind: "ble", device: "AA:BB" }), model: "Volkswagen|Golf|IV", xrayModel: "C:/golf.glb",
      cleared: { when: "2026-12-19T10:00:00", codes: [{ code: "P0300", text: "Misfire" }] } };
    garageStore.set({ cars: [now], loaded: true });
    importGarage(serialiseGarage([full]));
    expect(garageStore.get().cars).toEqual([{ ...now, id: legacyCarId(VIN), vinSource: "obd" }]);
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

  it("imports and round-trips a car without a VIN using its stable id, fingerprint, and dedicated adapter", () => {
    const van: GarageCar = {
      id: "e350-1999",
      vin: "",
      name: "1999 E-350",
      description: "Ford E-350 V10",
      bodyStyle: 0,
      note: "",
      firstSeen: "2026-12-24T10:00:00",
      lastSeen: "2026-12-24T10:00:00",
      checks: [],
      trips: [],
      fuel: [],
      services: [],
      fingerprint: {
        protocol: "1",
        pidBitmaps: ["BF9FB910"],
        supportedMonitors: ["Misfire"],
        compressionIgnition: false,
        o2Layout: "13:03",
        obdStandard: 1,
      },
      dedicatedAdapters: [{ kind: "ble", device: "66:1E:11:F3:40:B6" }],
    };
    const backup = serialiseGarage([van]);
    garageStore.set({ cars: [], loaded: true });
    expect(importGarage(backup)).toBe(1);
    const migratedVan = garageStore.get().cars[0]!;
    expect(migratedVan.id).toMatch(/^car-[0-9a-f]{12}$/);
    expect(migratedVan.id).not.toBe("e350-1999");
    expect({ ...migratedVan, id: "e350-1999" }).toEqual(van);
    // Re-importing merges by id rather than duplicating.
    expect(importGarage(backup)).toBe(1);
    expect(garageStore.get().cars).toHaveLength(1);
  });
});

describe("garage operations keyed by stable id", () => {
  it("supports find, note, check, trip, fuel, odometer, connection, and remove on a VIN-less car", () => {
    const van: GarageCar = {
      id: "van-id-1",
      vin: "",
      name: "1999 E-350",
      description: "",
      bodyStyle: 0,
      note: "",
      firstSeen: "2026-12-24T10:00:00",
      lastSeen: "2026-12-24T10:00:00",
      checks: [],
      trips: [],
      fuel: [],
      services: [],
    };
    garageStore.set({ cars: [van], loaded: true });
    expect(findCar("van-id-1")?.name).toBe("1999 E-350");
    setNote("van-id-1", "J1850 PWM");
    addCheck("van-id-1", { when: "2026-12-25T08:00:00", score: 85, mil: false, openMonitors: 0, odometerKm: 200000, codes: [], texts: [] });
    addTrip("van-id-1", { start: "2026-12-25T08:00:00", end: "2026-12-25T08:20:00", distanceKm: 15, fuelLitres: 3, averageL100: 20, cost: 3, co2Kg: 7, maxSpeedKmh: 90, ecoScore: 70 });
    addFuel("van-id-1", { date: "2026-12-25", odometerKm: 200100, litres: 80, pricePerLitre: 1.0, full: true });
    rememberConnection("van-id-1", { kind: "ble", device: "66:1E:11:F3:40:B6", protocol: "1" }, "ELM327 v1.5");
    const updated = findCar("van-id-1")!;
    expect(updated.note).toBe("J1850 PWM");
    expect(updated.checks).toHaveLength(1);
    expect(updated.trips).toHaveLength(1);
    expect(updated.fuel).toHaveLength(1);
    expect(latestOdometer("van-id-1")).toBe(200100);
    expect(updated.connection?.device).toBe("66:1E:11:F3:40:B6");
    removeCar("van-id-1");
    expect(findCar("van-id-1")).toBeUndefined();
  });
});

describe("manual cars, fingerprints, and dedicated adapters", () => {
  it("creates a VIN-less car, updates its fingerprint, and keeps dedicated adapter bindings unique", () => {
    garageStore.set({ cars: [], loaded: true });
    const adapter = { kind: "ble", device: "66:1E:11:F3:40:B6" };
    const id1 = createManualCar("1999 E-350", "Ford V10", { protocol: "1", pidBitmaps: ["BF9FB910"] }, adapter);
    const id2 = createManualCar("Backup Van", "Ford V10");
    expect(findCar(id1)?.vin).toBe("");
    expect(findDedicatedCar(adapter)?.id).toBe(id1);

    updateCarFingerprint(id1, { obdStandard: 1, o2Layout: "13:33" });
    expect(findCar(id1)?.fingerprint).toEqual({
      protocol: "1",
      pidBitmaps: ["BF9FB910"],
      obdStandard: 1,
      o2Layout: "13:33",
    });

    // Moving the dedicated binding to id2 unbinds id1 automatically.
    setDedicatedAdapter(id2, adapter);
    expect(findDedicatedCar(adapter)?.id).toBe(id2);
    expect(findCar(id1)?.dedicatedAdapters).toBeUndefined();

    removeDedicatedAdapter(id2, adapter);
    expect(findDedicatedCar(adapter)).toBeUndefined();
  });
});

describe("uniform car ids and manual VINs", () => {
  it("gives two identical VIN-less cars with the same fingerprint distinct ids", () => {
    garageStore.set({ cars: [], loaded: true });
    const fp = { protocol: "1", pidBitmaps: ["BF9FB910"] };
    const id1 = createManualCar("E-350 A", "Ford V10", fp);
    const id2 = createManualCar("E-350 B", "Ford V10", fp);
    expect(id1).toMatch(/^car-[0-9a-f]{12}$/);
    expect(id2).toMatch(/^car-[0-9a-f]{12}$/);
    expect(id1).not.toBe(id2);
    expect(garageStore.get().cars).toHaveLength(2);
  });

  it("stores a typed VIN without changing the car id and does not match it as an OBD VIN", () => {
    garageStore.set({ cars: [], loaded: true });
    const id = createManualCar("Van", "", undefined, undefined, "1FTNE24W99HA00001");
    const car = findCar(id)!;
    expect(car.id).toBe(id);
    expect(car.vin).toBe("1FTNE24W99HA00001");
    expect(car.vinSource).toBe("manual");
    expect(findCar("1FTNE24W99HA00001")).toBeUndefined();
    setManualVin(id, "1FTNE24W99HA00002");
    expect(findCar(id)?.id).toBe(id);
    expect(findCar(id)?.vin).toBe("1FTNE24W99HA00002");
    expect(findCar(id)?.vinSource).toBe("manual");
  });

  it("does not merge imported cars that share an id but have contradicting detected VINs", () => {
    const id = "car-aaaaaaaaaaaa";
    garageStore.set({
      cars: [{
        id,
        vin: "WVWZZZ1JZ2W000001",
        vinSource: "obd",
        name: "Golf",
        description: "",
        bodyStyle: 0,
        note: "",
        firstSeen: "",
        lastSeen: "",
        checks: [],
        trips: [],
        fuel: [],
        services: [],
      }],
      loaded: true,
    });
    importGarage(JSON.stringify({
      cars: [{
        id,
        vin: "1HGCM56896A000001",
        vinSource: "obd",
        name: "Honda",
        description: "",
        bodyStyle: 0,
        note: "",
        firstSeen: "",
        lastSeen: "",
        checks: [],
        trips: [],
        fuel: [],
        services: [],
      }],
    }));
    const cars = garageStore.get().cars;
    expect(cars).toHaveLength(2);
    expect(cars[0]!.id).toBe(id);
    expect(cars[0]!.vin).toBe("WVWZZZ1JZ2W000001");
    expect(cars[1]!.id).not.toBe(id);
    expect(cars[1]!.id).toMatch(/^car-[0-9a-f]{12}$/);
    expect(cars[1]!.vin).toBe("1HGCM56896A000001");
  });

  it("does not merge two cars just because both have the same manually typed VIN", () => {
    garageStore.set({ cars: [], loaded: true });
    const id1 = createManualCar("Van A", "", undefined, undefined, "1FTNE24W99HA00001");
    importGarage(JSON.stringify({
      cars: [{
        id: "car-bbbbbbbbbbbb",
        vin: "1FTNE24W99HA00001",
        vinSource: "manual",
        name: "Van B",
        description: "",
        bodyStyle: 0,
        note: "",
        firstSeen: "",
        lastSeen: "",
        checks: [],
        trips: [],
        fuel: [],
        services: [],
      }],
    }));
    expect(garageStore.get().cars).toHaveLength(2);
    expect(findCar(id1)?.name).toBe("Van A");
  });

  it("matches the shared Rust SHA-256 test vector for legacyCarId", () => {
    expect(legacyCarId("WVWZZZ1JZ3W000001")).toBe("car-54c477b3a4d5");
    expect(legacyCarId(" wvwzzz1jz3w000001 ")).toBe("car-54c477b3a4d5");
  });

  it("assigns the same collision ids regardless of file order", () => {
    const base = {
      vin: "",
      description: "",
      bodyStyle: 0,
      note: "",
      lastSeen: "",
      checks: [],
      trips: [],
      fuel: [],
      services: [],
      fingerprint: { protocol: "1", pidBitmaps: ["BF9FB910"] },
    };
    const early = { ...base, id: "van-early", name: "E-350 B", firstSeen: "2026-01-10T08:00:00Z" };
    const late = { ...base, id: "van-late", name: "E-350 A", firstSeen: "2026-02-15T08:00:00Z" };
    const order1 = assignIds([early, late]);
    const order2 = assignIds([late, early]);
    const idEarly1 = order1.find((c) => c.name === "E-350 B")!.id;
    const idLate1 = order1.find((c) => c.name === "E-350 A")!.id;
    const idEarly2 = order2.find((c) => c.name === "E-350 B")!.id;
    const idLate2 = order2.find((c) => c.name === "E-350 A")!.id;
    expect(idEarly1).toBe(idEarly2);
    expect(idLate1).toBe(idLate2);
    expect(idEarly1).not.toBe(idLate1);
  });

  it("preserves stronger existing fingerprint fields when a partial read arrives", () => {
    garageStore.set({ cars: [], loaded: true });
    const id = createManualCar("Golf", "", {
      ecuSerial: "SER-1234",
      calid: "CAL-99",
      protocol: "6",
      pidBitmaps: ["BE3FB813", "80018001"],
      ecuAddresses: ["7E8", "7E9"],
    });
    updateCarFingerprint(id, {
      protocol: "6",
      pidBitmaps: ["BE3FB813"],
      ecuAddresses: ["7E8"],
      ecuName: "ECM-EngineControl",
    });
    const fp = findCar(id)?.fingerprint;
    expect(fp?.ecuSerial).toBe("SER-1234");
    expect(fp?.calid).toBe("CAL-99");
    expect(fp?.pidBitmaps).toEqual(["BE3FB813", "80018001"]);
    expect(fp?.ecuAddresses).toEqual(["7E8", "7E9"]);
    expect(fp?.ecuName).toBe("ECM-EngineControl");
  });
});
