// The page of all control units loads when it is opened. A search that ends
// before that, from "read all" or the automatic reading, is still saved to the
// Garage by recorded.ts, which is there from the start, and the page shows
// what it found when it opens later.
import { beforeAll, beforeEach, expect, it, vi } from "vitest";
import { call } from "../../api";
import type { UdsEcuRow } from "../../api";
import { emit } from "../../api/mock/runtime";
import { emitApp, onApp } from "../../lib/store";
import { garageStore, touchCar } from "../../state/garage";
import { session } from "../../state/session";
import { ecuRecord, setPageThere, unitKey } from "./recorded";

const VIN = "WVWZZZ1KZ6W000001";

const row = (request: number, name: string): UdsEcuRow => ({
  request,
  response: request + 8,
  extended29: false,
  kind: 0,
  name,
  present: true,
  dtcsRead: true,
  partNumber: "PN1",
  softwareVersion: "SW1",
  hardwareVersion: "",
  systemName: "",
  serial: "S1",
  dtcs: [],
  note: "",
});

const scans = () => garageStore.get().cars[0]!.scans ?? [];

beforeAll(async () => {
  // navigate() adds a history entry for the back gesture.
  vi.stubGlobal("history", { pushState: () => undefined, go: () => undefined });
  await call("list_serial_ports").catch(() => undefined);
});

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true });
  touchCar(VIN, "Golf", "", 0);
  session.set({ connected: true, vin: VIN, carId: VIN });
  setPageThere(false);
});

it("saves a finished search to the Garage while the page was never opened", () => {
  emit("uds_scan_started", { total: 2, generic: false });
  emit("uds_ecu_result", { row: row(0x7e0, "Engine") });
  emit("uds_ecu_result", { row: row(0x7e1, "Gearbox") });
  emit("uds_scan_finished", { present: 2, withFaults: 0, cancelled: false, note: "" });
  expect(scans().length).toBe(1);
  expect(scans()[0]!.units.map((u) => u.name)).toEqual(["Engine", "Gearbox"]);
  // The page shows the same list when it opens later.
  expect(ecuRecord.get().rows.map((r) => r.name)).toEqual(["Engine", "Gearbox"]);
  expect(ecuRecord.get().running).toBe(false);
});

it("does not save a cancelled search", () => {
  emit("uds_scan_started", { total: 2, generic: false });
  emit("uds_ecu_result", { row: row(0x7e0, "Engine") });
  emit("uds_scan_finished", { present: 1, withFaults: 0, cancelled: true, note: "" });
  expect(scans().length).toBe(0);
});

it("starts the search of ecus-run while the page is not there", () => {
  const pages: string[] = [];
  const off = onApp<string>("navigated", (page) => pages.push(page));
  setPageThere(false);
  emitApp("dev:page", "ecus-run");
  expect(pages).toEqual(["ecus"]);
  // Once the page is there, it does this itself.
  setPageThere(true);
  emitApp("dev:page", "ecus-run");
  expect(pages).toEqual(["ecus"]);
  setPageThere(false);
  off();
});

it("keeps the answer times of a search while the page was never opened", () => {
  const times = { request: 0x7e0, response: 0x7e8, answerMs: 25, silentMs: 0 };
  emit("uds_scan_started", { total: 1, generic: false });
  emit("uds_ecu_result", { row: row(0x7e0, "Engine") });
  emit("uds_unit_times", times);
  expect(ecuRecord.get().allTimes).toEqual({ [unitKey(times)]: times });
  emit("connected", { adapter: "", transport: "", protocol: "", again: true });
  expect(ecuRecord.get().allTimes).toEqual({ [unitKey(times)]: times });
  emit("connected", { adapter: "", transport: "", protocol: "", again: false });
  expect(ecuRecord.get().allTimes).toEqual({ [unitKey(times)]: times });
  emit("car_switched", { car: "other", previous: VIN, trip: null });
  expect(ecuRecord.get().allTimes).toEqual({});

  emit("uds_unit_times", times);
  expect(ecuRecord.get().allTimes).toEqual({ [unitKey(times)]: times });
  emit("uds_scan_started", { total: 1, generic: false });
  expect(ecuRecord.get().allTimes).toEqual({});
});

it("keeps the control units on a new connection and clears them when the car switches", () => {
  for (const next of [
    { car: "other", previous: VIN, trip: null },
    // An unrecognised car: the worker names the car before as both.
    { car: VIN, previous: VIN, trip: null },
  ]) {
    emit("uds_scan_started", { total: 1, generic: false });
    emit("uds_ecu_result", { row: row(0x7e0, "Engine") });
    emit("uds_scan_finished", { present: 1, withFaults: 0, cancelled: true, note: "" });
    const before = ecuRecord.get();
    expect(before.rows.length).toBe(1);

    emit("connected", { adapter: "", transport: "", protocol: "", again: false });
    const connected = ecuRecord.get();
    expect(connected.rows).toEqual(before.rows);
    expect(connected.selected).toEqual(before.selected);
    expect(connected.status).toEqual(before.status);
    expect(connected.connections).toBe(before.connections);

    emit("car_switched", next);
    expect(ecuRecord.get()).toMatchObject({ rows: [], selected: null, status: "", emptyText: "", left: "", allTimes: {}, connections: before.connections + 1 });
  }
});
