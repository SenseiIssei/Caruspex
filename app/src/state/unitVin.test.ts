// The VIN another control unit tells for a car whose engine tells none.
import { beforeAll, beforeEach, expect, it, vi } from "vitest";
import { call } from "../api";
import { emit } from "../api/mock/runtime";
import { createManualCar, findCar, garageStore, identitySeed, setManualVin } from "./garage";
import { importGarage, serialiseGarage } from "./garageBackup";
import { selectGarageCar, session, startSession } from "./session";

const VIN = "ZFA26300009123456";
const told = { vin: VIN, unit: "Body computer", conflict: false };

beforeAll(async () => {
  startSession();
  await call("list_serial_ports").catch(() => undefined);
});

beforeEach(() => {
  emit("closed", {});
  // Another car: what the unit told for the car before goes.
  emit("car_switched", { car: "", previous: "", trip: null });
  garageStore.set({ cars: [] });
  emit("connected", { adapter: "ELM327 v1.5", transport: "COM5", protocol: "CAN" });
});

// The first look into the catalog takes its time on a busy computer.
const soon = (check: () => void) => vi.waitFor(check, 4000);
const taken = () => soon(() => expect(session.get().unitVin).not.toBeNull());

it("goes to the car of the garage without a VIN, and names the unit", async () => {
  const id = createManualCar("Van");
  selectGarageCar(id);
  emit("unit_vin", told);
  await taken();
  expect(findCar(id)).toMatchObject({ vin: VIN, vinSource: "manual", vinUnit: "Body computer" });
  await soon(() => expect(session.get().identity?.title).toContain("Fiat"));
  expect(session.get().unitVin!.text).toContain("Body computer");
  // The car has not told it: no key to recognise a car by, and no second entry.
  expect(session.get().vin).toBe("");
  expect(garageStore.get().cars).toHaveLength(1);
  const car = findCar(id)!;
  expect(identitySeed(car.vin, car.vinSource)).toBeNull();
  // It survives a backup, and an untouched field does not make it a typed one.
  setManualVin(id, VIN);
  expect(findCar(id)!.vinUnit).toBe("Body computer");
  const backup = serialiseGarage();
  garageStore.set({ cars: [] });
  importGarage(backup);
  expect(garageStore.get().cars[0]!.vinUnit).toBe("Body computer");
  setManualVin(id, "ZFA26300009123457");
  expect(findCar(id)!.vinUnit).toBeUndefined();
});

it("changes nothing when another car of the garage has this VIN", async () => {
  const other = createManualCar("Old van", "", undefined, undefined, VIN);
  const id = createManualCar("Van");
  selectGarageCar(id);
  const before = structuredClone(garageStore.get().cars.map((c) => [c.id, c.vin, c.vinSource]));
  emit("unit_vin", told);
  await taken();
  expect(garageStore.get().cars.map((c) => [c.id, c.vin, c.vinSource])).toEqual(before);
  expect(session.get().carId).toBe(id);
  expect(findCar(other)!.vin).toBe(VIN);
  expect(session.get().unitVin!.text).toContain("Old van");
});

it("keeps the VIN the owner typed", async () => {
  const id = createManualCar("Van", "", undefined, undefined, "ZFA26300009123457");
  selectGarageCar(id);
  emit("unit_vin", told);
  await taken();
  expect(findCar(id)!.vin).toBe("ZFA26300009123457");
  expect(session.get().unitVin!.text).toMatch(/eine andere|a different|another/);
});

it("stores none out of a shared recording, whose last digits are gone", async () => {
  const id = createManualCar("Van");
  selectGarageCar(id);
  emit("unit_vin", { ...told, vin: "ZFA26300000000000" });
  await taken();
  expect(findCar(id)!.vin).toBe("");
  expect(findCar(id)!.vinUnit).toBeUndefined();
});

it("waits for the owner to choose the car, and creates none", async () => {
  emit("unit_vin", told);
  await taken();
  await soon(() => expect(session.get().identity?.title).toContain("Fiat"));
  expect(garageStore.get().cars).toEqual([]);
  const id = createManualCar("Van");
  selectGarageCar(id);
  await soon(() => expect(findCar(id)!.vin).toBe(VIN));
});

it("takes none of two different ones, and gives up the one it took before", async () => {
  const id = createManualCar("Van");
  selectGarageCar(id);
  emit("unit_vin", told);
  await soon(() => expect(findCar(id)!.vin).toBe(VIN));
  emit("unit_vin", { vin: "", unit: "Body computer", conflict: true });
  await soon(() => expect(session.get().unitVin!.conflict).toBe(true));
  expect(findCar(id)!.vin).toBe("");
});

it("leaves a car that tells its VIN alone", async () => {
  emit("vehicle_info", { vin: "WVWZZZ1KZ6W000001", freezeCode: "", freezeRows: [] });
  emit("unit_vin", told);
  await soon(() => expect(session.get().carId).not.toBe(""));
  expect(session.get().unitVin).toBeNull();
});
