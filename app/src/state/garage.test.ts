import { session, selectGarageCar } from "./session";
// The way a connection went, kept per car and tried first next time.
import { describe, expect, it } from "vitest";
import type { GarageCar } from "../api";
import { addCheck, addFuel, assignIds, addTrip, createManualCar, findCar, findDedicatedCar, fuelLogConsumption, garageStore, latestOdometer, rememberConnection, rememberedRoute, removeCar, removeDedicatedAdapter, replaceDedicatedAdapters, cannotConfirmAutomatically, canSaveConnectedAsNewCar, setDedicatedAdapter, setManualVin, setNote, touchCar, updateCarFingerprint, legacyCarId } from "./garage";
import { importGarage, serialiseGarage } from "./garageBackup";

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

  it("counts a partial fill from a backup between two full tanks, even on the same day", () => {
    const first = { date: "2026-12-01", odometerKm: 1000, litres: 40, pricePerLitre: 1, full: true };
    const last = { ...first, date: "2026-12-05", odometerKm: 1500, litres: 30 };
    const partial = { ...last, odometerKm: 1300, litres: 10, full: false };
    garageStore.set({ cars: [{ ...full, fuel: [first, last] }], loaded: true });
    const backup = serialiseGarage([{ ...full, fuel: [first, partial] }]);
    importGarage(backup);
    importGarage(backup);
    const restored = findCar(VIN)!;
    expect(fuelLogConsumption(restored)).toBeCloseTo(8);
    expect(restored.fuel).toEqual([first, partial, last]);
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

  it("takes over a file and a way to connect only when they can be on this device", () => {
    const taken = (extra: object) => {
      garageStore.set({ cars: [], loaded: true });
      importGarage(JSON.stringify({ cars: [{ vin: VIN, ...extra }] }));
      return garageStore.get().cars[0]!;
    };
    for (const path of ["C:/golf.glb", "d:\\models\\golf.gltf", "/home/me/golf.glb"]) expect(taken({ xrayModel: path }).xrayModel).toBe(path);
    for (const path of ["\\\\host\\s\\a.glb", "//host/s/a.glb", "\\??\\UNC\\host\\s\\a.glb", "/??/UNC/host/s/a.glb", "UNC/host/s/a.glb"]) {
      expect(taken({ xrayModel: path }), path).not.toHaveProperty("xrayModel");
    }
    const way = (kind: string, device: string) => taken({ connection: { kind, device } }).connection?.device;
    for (const [kind, device] of [
      ["serial", "COM12"],
      ["serial", "/dev/cu.usbserial-1130"],
      ["serial", "/dev/bus/usb/001/002"],
      ["tcp", "192.168.0.10:35000"],
      ["tcp", "wican.local:3333"],
      ["enet", "169.254.12.34"],
      ["can", "slcan:COM5@500000"],
      ["can", "socketcan:can0+fd@500000"],
      ["ble", "66:1E:11:F3:40:B6"],
    ] as const)
      expect(way(kind, device), device).toBe(device);
    for (const [kind, device] of [
      ["serial", "\\\\host\\pipe\\a"],
      ["serial", "UNC/host/pipe/a"],
      ["serial", "/dev/../tmp/a"],
      ["tcp", "example.com:35000"],
      ["tcp", "10.example.com:35000"],
      ["enet", "203.0.113.7"],
      ["enet", "172.32.0.1"],
      ["can", "j2534:C:/a.dll@/../b.dll@500000"],
    ] as const)
      expect(way(kind, device), device).toBeUndefined();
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

  it("keeps the monitors of a fingerprint by names that no language changes", () => {
    const car = {
      id: "van", vin: "", name: "Van", description: "", bodyStyle: 0, note: "",
      firstSeen: "2026-12-24T10:00:00", lastSeen: "2026-12-24T10:00:00",
      checks: [], trips: [], fuel: [], services: [],
      fingerprint: { protocol: "1", supportedMonitors: ["Verbrennungsaussetzer", "Abgasrückführung", "Misfire"] },
    };
    garageStore.set({ cars: [], loaded: true });
    importGarage(JSON.stringify({ version: 2, cars: [car] }));
    expect(garageStore.get().cars[0]!.fingerprint!.supportedMonitors).toEqual(["EGR system", "Misfire"]);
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

describe("the owner says which car this is", () => {
  const before = { protocol: "1", calid: "CAL-1", cvn: "11111111", pidBitmaps: ["BF9FB910"], ecuAddresses: ["10"], ecuName: "ECM" };
  const after = { protocol: "1", calid: "CAL-2", cvn: "22222222", pidBitmaps: ["BF9FB911", "80000000"], ecuAddresses: ["10", "18"] };

  // A control unit with new software answers with other numbers. Keeping the
  // old ones would ask the owner again at every connection.
  it("takes over what the car answers now", () => {
    garageStore.set({ cars: [], loaded: true });
    const id = createManualCar("Van", "", before);
    updateCarFingerprint(id, after, true);
    expect(findCar(id)?.fingerprint).toEqual({ ...after, ecuName: "ECM" });
  });

  it("keeps the stored values when nobody confirmed the car", () => {
    garageStore.set({ cars: [], loaded: true });
    const id = createManualCar("Van", "", before);
    updateCarFingerprint(id, after);
    expect(findCar(id)?.fingerprint?.calid).toBe("CAL-1");
  });

  // Joined visits keep the control units in the order they were seen.
  it("joins the same car of two devices that saw its control units in another order", () => {
    garageStore.set({ cars: [], loaded: true });
    const id = createManualCar("Van", "", { ...before, ecuAddresses: ["18", "10"] });
    const mine = findCar(id)!;
    importGarage(JSON.stringify({ cars: [{ ...mine, fingerprint: { ...before, ecuAddresses: ["10", "18"] } }] }));
    expect(garageStore.get().cars).toHaveLength(1);
  });
});

describe("two devices, blank manual cars, and adapter replacement", () => {
  const blank = (id: string, name: string, extra: Partial<GarageCar> = {}): GarageCar => ({
    id,
    vin: "",
    name,
    description: "",
    bodyStyle: 0,
    note: "",
    firstSeen: "2026-12-20T10:00:00",
    lastSeen: "2026-12-20T10:00:00",
    checks: [],
    trips: [],
    fuel: [],
    services: [],
    ...extra,
  });
  const fp = { protocol: "1", pidBitmaps: ["BF9FB910"], o2Layout: "13:33", obdStandard: 1 };

  it("gives the same fingerprint car the same id on two devices", () => {
    garageStore.set({ cars: [], loaded: true });
    const a = createManualCar("E-350", "", fp);
    garageStore.set({ cars: [], loaded: true });
    const b = createManualCar("Van", "", fp);
    expect(a).toBe(b);
  });

  it("merges a car created blank on one device with the same fingerprinted car from another device", () => {
    // Device A created the car blank (random id) and learned the fingerprint later.
    garageStore.set({ cars: [blank("car-0123456789ab", "E-350", { fingerprint: fp, note: "A" })], loaded: true });
    // Device B created it from the connect prompt, so its id comes from the fingerprint.
    garageStore.set({ cars: [], loaded: true });
    const bId = createManualCar("Van", "", fp);
    const backup = serialiseGarage();
    expect(bId).not.toBe("car-0123456789ab");
    garageStore.set({ cars: [blank("car-0123456789ab", "E-350", { fingerprint: fp, note: "A" })], loaded: true });
    importGarage(backup);
    const cars = garageStore.get().cars;
    expect(cars).toHaveLength(1);
    expect(cars[0]!.id).toBe("car-0123456789ab");
    expect(cars[0]!.note).toBe("A");
  });

  it("does not merge by fingerprint when one side has two cars with that fingerprint", () => {
    garageStore.set({ cars: [], loaded: true });
    createManualCar("E-350 A", "", fp);
    createManualCar("E-350 B", "", fp);
    const backup = serialiseGarage();
    garageStore.set({ cars: [blank("car-0123456789ab", "Blank", { fingerprint: fp })], loaded: true });
    importGarage(backup);
    expect(garageStore.get().cars).toHaveLength(3);
  });

  it("does not merge two blank cars that have no fingerprint", () => {
    garageStore.set({ cars: [blank("car-aaaaaaaaaaa1", "One")], loaded: true });
    importGarage(JSON.stringify({ cars: [blank("car-bbbbbbbbbbb2", "Two")] }));
    expect(garageStore.get().cars).toHaveLength(2);
  });

  it("flags a car without a detected VIN and without a fingerprint as not automatically confirmable", () => {
    expect(cannotConfirmAutomatically({ vin: "" })).toBe(true);
    expect(cannotConfirmAutomatically({ vin: "1FTNE24W99HA00001", vinSource: "manual" })).toBe(true);
    expect(cannotConfirmAutomatically({ vin: "1FTNE24W99HA00001", vinSource: "obd" })).toBe(false);
    expect(cannotConfirmAutomatically({ vin: "", fingerprint: fp })).toBe(false);
  });

  it("replaces a failed dedicated adapter and keeps the car and its history", () => {
    garageStore.set({ cars: [], loaded: true });
    const oldAdapter = { kind: "ble", device: "AA:AA" };
    const newAdapter = { kind: "ble", device: "BB:BB" };
    const id = createManualCar("E-350", "", undefined, oldAdapter);
    setNote(id, "history");
    replaceDedicatedAdapters(id, newAdapter);
    const car = findCar(id)!;
    expect(car.dedicatedAdapters).toEqual([newAdapter]);
    expect(car.note).toBe("history");
    expect(findDedicatedCar(oldAdapter)).toBeUndefined();
    expect(findDedicatedCar(newAdapter)?.id).toBe(id);
  });
});

describe("not this vehicle, save as new car", () => {
  const fp = { protocol: "1", pidBitmaps: ["BF9FB910"], o2Layout: "13:33", obdStandard: 1 };
  const adapter = { kind: "ble", device: "AA:AA" };

  it("is offered only for the connected car when the vehicle reported no VIN", () => {
    expect(canSaveConnectedAsNewCar(true, true, "")).toBe(true);
    expect(canSaveConnectedAsNewCar(true, true, "1FTNE24W99HA00001")).toBe(false);
    expect(canSaveConnectedAsNewCar(true, false, "")).toBe(false);
    expect(canSaveConnectedAsNewCar(false, true, "")).toBe(false);
  });

  it("creates the new car with the connected fingerprint, keeps the old car and its adapter, and switches the session", () => {
    garageStore.set({ cars: [], loaded: true });
    // The van was auto-selected (fingerprint or one-saved-car rule) as "E-350 A".
    const oldId = createManualCar("E-350 A", "", fp, adapter);
    session.set({ connected: true, carId: oldId, vin: "", lastFingerprint: fp });

    // What ManualCarDialog does for this action: the fingerprint, no adapter.
    const newId = createManualCar("E-350 B", "", fp, undefined, "");
    selectGarageCar(newId);

    expect(newId).not.toBe(oldId);
    expect(session.get().carId).toBe(newId);
    expect(garageStore.get().cars).toHaveLength(2);
    const oldCar = findCar(oldId)!;
    const newCar = findCar(newId)!;
    expect(oldCar.name).toBe("E-350 A");
    expect(oldCar.dedicatedAdapters).toEqual([adapter]);
    expect(oldCar.fingerprint?.protocol).toBe("1");
    expect(newCar.fingerprint).toMatchObject(fp);
    expect(newCar.dedicatedAdapters ?? []).toEqual([]);
    expect(findDedicatedCar(adapter)?.id).toBe(oldId);
  });
});

describe("the VIN of something shared", () => {
  const whole = "WVWZZZ1KZ6W123456";
  const short = ["WVWZZZ1KZ6*******", "wvwzzz1kz6*******", "WVWZZZ1KZ60000000", "NHP10-*******"];

  it("makes no car and changes none", () => {
    garageStore.set({ cars: [{ ...car(whole, "2026-11-17T08:00:00"), vinSource: "obd", name: "Golf" }], loaded: true });
    const before = structuredClone(garageStore.get().cars);
    for (const vin of short) touchCar(vin, "VW Golf V", "2006", 1);
    expect(garageStore.get().cars).toEqual(before);
    touchCar("WVWZZZ1KZ6W654321", "VW Golf V", "2006", 1);
    expect(garageStore.get().cars).toHaveLength(2);
  });

  it("does not replace the one the owner typed", () => {
    garageStore.set({ cars: [], loaded: true });
    const id = createManualCar("Golf", "", undefined, undefined, whole);
    for (const vin of short) setManualVin(id, vin);
    expect(findCar(id)?.vin).toBe(whole);
    expect(findCar(createManualCar("Polo", "", undefined, undefined, short[0]))?.vin).toBe("");
  });
});

describe("a backup loaded into a car that is there already", () => {
  const plan = (id: string, lastKm: number) => ({ id, title: "Ölwechsel", intervalKm: 15000, intervalMonths: 12, lastDate: lastKm > 0 ? "2026-05-01" : "", lastKm });
  const load = (more: object) => importGarage(JSON.stringify({ cars: [{ vin: "WVWZZZ1KZ6W000001", ...more }] }));

  it("fills in the name and the note, but never writes over them", () => {
    garageStore.set({ cars: [], loaded: true, locked: false });
    load({});
    load({ name: "Golf", note: "belt at 180000" });
    expect(garageStore.get().cars).toHaveLength(1);
    expect(garageStore.get().cars[0]).toMatchObject({ name: "Golf", note: "belt at 180000" });
    load({ name: "Other", note: "other" });
    expect(garageStore.get().cars[0]).toMatchObject({ name: "Golf", note: "belt at 180000" });
  });

  it("knows a service again by its title", () => {
    garageStore.set({ cars: [], loaded: true, locked: false });
    load({ services: [plan("a", -1)] });
    load({ services: [plan("b", 120000)] });
    const services = garageStore.get().cars[0]!.services;
    expect(services).toHaveLength(1);
    expect(services[0]).toMatchObject({ id: "a", lastKm: 120000, lastDate: "2026-05-01" });
    load({ services: [plan("c", 90000)] });
    expect(garageStore.get().cars[0]!.services[0]!.lastKm).toBe(120000);
  });
});
