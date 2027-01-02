// The session store follows the events of the backend, here the demo
// backend of the browser preview.
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { call, CarZone, on } from "../api";
import type { FaultRow, LiveRow, UdsEcuRow, VehicleIdentifiedEvent } from "../api";
import { emit } from "../api/mock/runtime";
import { searchText } from "../pages/LexiconPage";
import { onApp } from "../lib/store";
import { DEMO_VIN, unknownTitle } from "../lib/vehicleIdentity";
import { driveWarnings, spokenWarnings } from "../pages/DrivePage";
import { collectReportExtras, collectReportState, reportHtml } from "../report/report";
import { carKey, createManualCar, garageStore, touchCar } from "./garage";
import { liveRunning, startLive } from "./liveRun";
import { chooseModel, live, liveFrames, liveValue, recordCheck, selectGarageCar, session, startSession } from "./session";
import { adviceInput, NO_OBSERVATIONS } from "./advice";
import { usedCarStore } from "./usedCar";

function row(pid: number, value: number): LiveRow {
  return { pid, name: "", unit: "", text: "", value, warn: false, time: 0, displayMin: 0, displayMax: 0 };
}

beforeAll(async () => {
  startSession();
  // The demo backend loads on first use; its events arrive from then on.
  await call("list_serial_ports").catch(() => undefined);
});

beforeEach(() => emit("closed", {}));

it("forgets the measuring blocks of a KKL cable with its connection", () => {
  emit("connected", { adapter: "KKL", transport: "COM5", protocol: "KWP1281" });
  emit("kkl_unit", { name: "01 Motor" });
  emit("kkl_sources", { sources: [{ pid: 0x0b, block: 3, standard: true }] });
  expect(session.get().kklSources[0x0b]?.block).toBe(3);
  // The next adapter reads the same value by OBD, and no block is behind it.
  emit("connected", { adapter: "STN2120", transport: "COM6", protocol: "ISO 9141-2" });
  expect(session.get().kklSources).toEqual({});
  expect(session.get().kklUnit).toBe("");
});

it("keeps the component tests with the car, and with none before it is known", () => {
  const rows = [
    { id: "21:80", name: "Test 80", component: "Catalyst", value: 0.2, minimum: 0, maximum: 0.5, unit: "", hasMinimum: false, hasMaximum: true, passed: true },
  ];
  garageStore.set({ cars: [] });
  emit("monitor_results", { rows, note: "" });
  expect(session.get().monitors).toEqual(rows);
  expect(garageStore.get().cars).toEqual([]);
  session.set({ vin: "WVWZZZ1KZ6W000001" });
  touchCar("WVWZZZ1KZ6W000001", "Golf", "", 0);
  emit("monitor_results", { rows, note: "" });
  expect(garageStore.get().cars.map((c) => [c.vin, c.limits?.tests.length])).toEqual([["WVWZZZ1KZ6W000001", 1]]);
});

it("keeps two units with the same ids on two buses apart", () => {
  // 245 of a Saab 9-3 is the column module on the fast bus and the climate
  // control on pin 1.
  const unit = (bus: string, name: string): UdsEcuRow => ({
    request: 0x245, response: 0x645, extended29: false, kind: 0, name, present: true, dtcsRead: true,
    partNumber: "", softwareVersion: "", hardwareVersion: "", systemName: "", serial: "", dtcs: [], note: "", bus,
  });
  for (const row of [unit("hs", "column"), unit("sw", "climate"), unit("sw", "climate again")]) emit("uds_ecu_result", { row });
  expect(session.get().udsEcus.map((u) => u.name)).toEqual(["column", "climate again"]);
});

it("keeps with what a unit of an older car was found", () => {
  const row = { address: 1, way: "kwp1281" as const, name: "Engine", present: true, identification: "", faults: [], faultsRead: true, note: "" };
  const ports = () => session.get().lineUnits.map((u) => u.port);
  emit("connected", { adapter: "STN1170", transport: "COM5", protocol: "ISO 9141-2", port: "obdlink-no-can" });
  emit("scan_started", { total: 1, adapter: true });
  emit("scan_ecu_result", { row });
  expect(ports()).toEqual(["obdlink-no-can"]);
  emit("scan_started", { total: 1 });
  emit("scan_ecu_result", { row });
  expect(ports()).toEqual(["kkl"]);
});

it("notes the codes of a clearing with the car, and when one is back", () => {
  const fault = { code: "P0171", kind: "", text: "lean", throttleRelated: false, stored: true, permanent: false, ecu: "" };
  garageStore.set({ cars: [] });
  session.set({ vin: "WVWZZZ1KZ6W000001" });
  touchCar("WVWZZZ1KZ6W000001", "Golf", "", 0);
  const codes = () => garageStore.get().cars[0]!.cleared?.codes;
  emit("faults", { rows: [fault] });
  expect(codes()).toBeUndefined();
  emit("memory_cleared", {});
  emit("faults", { rows: [] });
  expect(codes()).toEqual([{ code: "P0171", text: "lean" }]);
  emit("faults", { rows: [fault] });
  expect(codes()![0]!.back).toBeTruthy();
});

it("drops the last health check once the memory is cleared", () => {
  const finding = { id: "fault", level: 2, title: "P0300", explanation: "", advice: "" };
  emit("health_result", { row: { score: 50, grade: 1, summary: "", findings: [finding], checksRun: 1 } } as never);
  expect(session.get().healthFindings).toHaveLength(1);
  emit("memory_cleared", {});
  expect(session.get().healthFindings).toEqual([]);
});

describe("the state of the connection", () => {
  const connect = () => emit("connected", { adapter: "ELM327 v1.5", transport: "COM5", protocol: "CAN" });

  it("shows a lost link as an error and forgets the car", () => {
    connect();
    expect(session.get().link).toBe("online");
    emit("live_values", { rows: [row(0x0c, 800)] });
    emit("closed", { lost: "The connection to the adapter broke off." });
    expect(session.get().link).toBe("error");
    expect(session.get().connected).toBe(false);
    expect(session.get().linkText).not.toBe("");
    expect(live.size).toBe(0);
  });

  it("goes to the start page, but not when a lost link came back by itself", () => {
    const pages: unknown[] = [];
    const stop = onApp("navigate", (page) => pages.push(page));
    connect();
    expect(pages).toEqual(["start"]);
    emit("closed", { lost: "The connection to the adapter broke off." });
    emit("connected", { adapter: "ELM327 v1.5", transport: "Wi-Fi", protocol: "CAN", again: true });
    stop();
    expect(session.get().connected).toBe(true);
    expect(pages).toEqual(["start"]);
  });

  it("shows a disconnect somebody asked for as offline", () => {
    connect();
    emit("closed", {});
    expect(session.get().link).toBe("offline");
  });
});

describe("the check in the garage after a lost link", () => {
  const VIN = "WVWZZZ1KZ6W000001";
  const fault = (code: string) => ({ code, text: "", kind: "", stored: true, permanent: false }) as unknown as FaultRow;
  const last = () => garageStore.get().cars[0]!.checks.at(-1)!;
  const read = (codes: string[], score: number) => {
    emit("connected", { adapter: "", transport: "", protocol: "", again: true });
    emit("vehicle_info", { vin: VIN, freezeCode: "", freezeRows: [] });
    emit("faults", { rows: codes.map(fault) });
    // The start page rates what was read.
    session.set({ score });
    recordCheck();
  };

  beforeEach(() => {
    emit("car_switched", { car: "", previous: "", trip: null });
    garageStore.set({ cars: [], loaded: true, locked: false });
    touchCar(VIN, "Golf", "", 0);
  });

  it("keeps the points of the full check, not those of the start page", () => {
    read(["P0300"], 75);
    expect(last().score).toBe(75);
    emit("health_result", { row: { score: 62, grade: 1, findings: [] } as never });
    session.set({ score: 62 });
    recordCheck();
    emit("closed", { lost: "out of range" });
    read(["P0300"], 75);
    expect(last().score).toBe(62);
    // Another code: the full check is out of date.
    emit("closed", { lost: "out of range" });
    read(["P0300", "P0171"], 70);
    expect(last().score).toBe(70);
    expect(garageStore.get().cars[0]!.checks).toHaveLength(1);
  });

  it("does not lose the points while the car is read again", () => {
    read(["P0420"], 75);
    emit("closed", { lost: "out of range" });
    emit("connected", { adapter: "", transport: "", protocol: "", again: true });
    emit("vehicle_info", { vin: VIN, freezeCode: "", freezeRows: [] });
    emit("faults", { rows: [fault("P0420")] });
    // The score stays on screen through the break, as the other results.
    expect(session.get().score).toBe(75);
    expect(last().score).toBe(75);
  });
});

describe("the odometer kept with a check", () => {
  const VIN = "WVWZZZ1KZ6W000001";
  it("stays unknown for the blank marker and keeps a real 0", () => {
    garageStore.set({ cars: [], loaded: true, locked: false });
    touchCar(VIN, "Golf", "", 0);
    emit("connected", { adapter: "", transport: "", protocol: "", again: true });
    session.set({ vin: VIN });
    emit("faults", { rows: [] });
    // An automatic reconnection stores nothing until the car is identified.
    recordCheck();
    expect(garageStore.get().cars[0]!.checks ?? []).toHaveLength(0);
    emit("vehicle_info", { vin: VIN, freezeCode: "", freezeRows: [] });
    emit("faults", { rows: [] });
    recordCheck();
    const last = () => garageStore.get().cars[0]!.checks.at(-1)!;
    expect(last().odometerKm).toBe(-1);
    const before = last();
    emit("live_values", { rows: [{ ...row(0xa6, 0), text: "\u00a0", reason: "no value" }] });
    expect(last()).toBe(before);
    recordCheck();
    expect(last().odometerKm).toBe(-1);
    emit("live_values", { rows: [row(0xa6, 0)] });
    expect(last().odometerKm).toBe(0);
  });
});

describe("the blank marker of a value that nothing delivers any more", () => {
  const marker = (pid: number): LiveRow => ({ ...row(pid, 0), text: "\u00a0", reason: "no value" });

  it("is no number for the report and the advice, unlike a real 0", async () => {
    emit("live_values", { rows: [row(0xa6, 1234), row(0x05, 80), row(0x0c, 0)] });
    expect((await collectReportState()).odometerKm).toBe(1234);
    emit("live_values", { rows: [marker(0xa6), marker(0x05)] });
    expect(liveValue(0xa6, -1)).toBe(-1);
    expect((await collectReportState()).odometerKm).toBeNull();
    expect(adviceInput(NO_OBSERVATIONS).live).toEqual([{ pid: 0x0c, value: 0 }]);

    emit("live_values", { rows: [row(0xa6, 0)] });
    expect(liveValue(0xa6, -1)).toBe(0);
    expect((await collectReportState()).odometerKm).toBe(0);
  });
});

describe("live values", () => {
  it("takes every value of a tick and tells the pages once", () => {
    const marked = vi.spyOn(liveFrames, "mark");
    emit("live_values", { rows: [row(0x0c, 800), row(0x0d, 50), row(0x0c, 810)] });
    expect(live.get(0x0c)?.value).toBe(810);
    expect(live.get(0x0d)?.value).toBe(50);
    expect(marked).toHaveBeenCalledTimes(3);
    marked.mockRestore();
  });

  it("come as one event per tick from the demo car", async () => {
    const ticks: number[] = [];
    const stop = on("live_values", ({ rows }) => ticks.push(rows.length));
    await call("open_demo", { protocolOrder: "6" });
    await vi.waitFor(() => expect(session.get().connected).toBe(true), 5000);
    ticks.length = 0;
    await call("start_live", { pids: [0x0c, 0x0d, 0x05, 0x11, 0x04, 0x0f] });
    await vi.waitFor(() => expect(ticks.filter((n) => n >= 6).length).toBeGreaterThan(2), 5000);
    await call("close_adapter");
    stop();
    expect(session.get().connected).toBe(false);
  });
});

describe("a new fault code while values are read", () => {
  const fault = (code: string, permanent = false): FaultRow => ({
    code, kind: "", text: `text of ${code}`, throttleRelated: false, stored: false, permanent, ecu: "",
  });

  it("joins the list and stands out as long as it is in the memory", () => {
    emit("faults", { rows: [fault("P0171", true), fault("P0420", true)] });
    emit("new_faults", { rows: [fault("P0171")] });
    emit("new_faults", { rows: [fault("P0300")] });
    // The returned fault takes the place of its permanent entry.
    expect(session.get().faults.map((f) => [f.code, f.permanent])).toEqual([["P0420", true], ["P0171", false], ["P0300", false]]);
    expect(session.get().newFaults.map((f) => f.code)).toEqual(["P0171", "P0300"]);
    // Still in the memory: it goes on standing out. Gone: it does not.
    emit("faults", { rows: [fault("P0300"), fault("P0171", true)] });
    expect(session.get().newFaults.map((f) => f.code)).toEqual(["P0300"]);
    emit("faults", { rows: [] });
    expect(session.get().newFaults).toEqual([]);
  });

  it("takes codes from before the start into the list only", () => {
    emit("faults", { rows: [] });
    emit("new_faults", { rows: [fault("P0420")], before: true });
    expect(session.get().faults.map((f) => f.code)).toEqual(["P0420"]);
    expect(session.get().newFaults).toEqual([]);
  });

  it("survives a break and a new connection, until another car is there", () => {
    const link = { adapter: "", transport: "", protocol: "" };
    emit("new_faults", { rows: [fault("P0300")] });
    emit("closed", { lost: "out of range" });
    emit("connected", { ...link, again: true });
    expect(session.get().newFaults.map((f) => f.code)).toEqual(["P0300"]);
    emit("closed", { lost: "out of range" });
    emit("connected", link);
    expect(session.get().newFaults.map((f) => f.code)).toEqual(["P0300"]);
    emit("car_switched", { car: "other", previous: "", trip: null });
    expect(session.get().newFaults).toEqual([]);
    emit("closed", {});
  });

  it("lets go of the codes when it is not the same VIN after the break", () => {
    const link = { adapter: "", transport: "", protocol: "" };
    const car = (vin: string) => emit("vehicle_info", { vin, freezeCode: "", freezeRows: [] });
    emit("connected", link);
    car("WVWZZZ1KZ6W000001");
    emit("new_faults", { rows: [fault("P0300")] });
    for (const [vin, left] of [["WVWZZZ1KZ6W000001", 1], ["WVWZZZ1KZ6W000002", 0], ["", 0]] as const) {
      emit("closed", { lost: "out of range" });
      emit("connected", { ...link, again: true });
      car(vin);
      expect(session.get().newFaults).toHaveLength(left);
      emit("new_faults", { rows: [fault("P0300")] });
    }
    emit("closed", {});
  });

  it("keeps them while the live values go on after the break", async () => {
    const link = { adapter: "", transport: "", protocol: "" };
    emit("connected", link);
    emit("vehicle_info", { vin: "WVWZZZ1KZ6W000001", freezeCode: "", freezeRows: [] });
    emit("new_faults", { rows: [fault("P0300")] });
    await startLive("live", [0x0c]);
    emit("closed", { lost: "out of range" });
    emit("connected", { ...link, again: true });
    emit("faults", { rows: [fault("P0300")] });
    emit("vehicle_info", { vin: "WVWZZZ1KZ6W000001", freezeCode: "", freezeRows: [] });
    expect(liveRunning("live")).toBe(true);
    expect(session.get().newFaults.map((f) => f.code)).toEqual(["P0300"]);
    emit("closed", {});
  });

  it("does not call it no warning when the codes could not be read", () => {
    emit("fault_watch", { read: false });
    expect(driveWarnings(new Map(), false, 0, session.get().watchUnread)).toHaveLength(1);
    emit("fault_watch", { read: true });
    expect(driveWarnings(new Map(), false, 0, session.get().watchUnread)).toEqual([]);
  });
});

describe("cancelling a connection attempt", () => {
  it("reports closed and no failure", async () => {
    const failures: string[] = [];
    let closed = 0;
    const stops = [on("failed", ({ error }) => failures.push(error)), on("closed", () => closed++)];
    void call("open_tcp", { host: "192.168.0.10", port: 35000, protocolOrder: "6" });
    await new Promise((resolve) => setTimeout(resolve, 200));
    await call("close_adapter");
    // The attempt would have failed after 0.9 s.
    await new Promise((resolve) => setTimeout(resolve, 1200));
    expect(failures).toEqual([]);
    expect(closed).toBe(1);
    stops.forEach((stop) => stop());
  });
});

describe("a unit that can set off the alarm", () => {
  const unit = { request: 0x740, response: 0x748, kind: 7 as const, name: "BCM" };

  it("stays named as not asked until it was asked, and goes with the car", () => {
    emit("connected", { adapter: "ELM327 v1.5", transport: "COM5", protocol: "CAN" });
    emit("uds_scan_started", { total: 13, generic: false, leftOut: [unit] });
    emit("uds_scan_finished", { present: 0, withFaults: 0, cancelled: false, note: "" });
    expect(session.get().udsLeftOut).toEqual([unit]);
    // The report names it, also when no other unit answered.
    expect(collectReportExtras().leftOut).toEqual([unit]);
    emit("uds_left_out_result", { request: 0x740, name: "BCM", present: false });
    expect(session.get().udsLeftOut).toEqual([]);

    emit("uds_scan_started", { total: 13, generic: false, leftOut: [unit] });
    emit("closed", {});
    expect(session.get().udsLeftOut).toEqual([unit]);
    emit("car_switched", { car: "other", previous: "", trip: null });
    expect(session.get().udsLeftOut).toEqual([]);
  });

  it("is in the printed report", async () => {
    const html = reportHtml(await collectReportState(), { score: -1, scoreCaption: "", findings: [], ecus: [], leftOut: [unit] });
    expect(html).toContain("BCM");
    const without = reportHtml(await collectReportState(), { score: -1, scoreCaption: "", findings: [], ecus: [] });
    expect(without).not.toContain("BCM");
  });

  it("the place of a fault follows the area of its code", async () => {
    expect((await call("locate_dtc", { code: "P0087", brand: "" })).zone).toBe(CarZone.FuelTank);
    expect((await call("locate_dtc", { code: "P0217", brand: "" })).zone).toBe(CarZone.Cooling);
    expect((await call("locate_dtc", { code: "P0299", brand: "" })).zone).toBe(CarZone.Turbo);
  });

  it("a code typed with failure byte or 0x is searched without", () => {
    expect(searchText(" P1B0F-00 ")).toBe("p1b0f");
    expect(searchText("C160449")).toBe("c1604");
    expect(searchText("0x480A10")).toBe("480a10");
    expect(searchText("P1B0F")).toBe("p1b0f");
    expect(searchText("Lambdasonde")).toBe("lambdasonde");
  });

  it("prints the meaning for the brand, and the text of the car where there is none", async () => {
    const fault = { code: "P1127", kind: "stored", text: "raw", throttleRelated: false, stored: true, permanent: false, ecu: "" };
    const state = { ...(await collectReportState()), haveFaults: true, faults: [fault] };
    const extras = { score: -1, scoreCaption: "", findings: [], ecus: [] };
    const html = reportHtml({ ...state, faultTexts: { P1127: "ETCS actuator" } }, extras);
    expect(html).toContain("ETCS actuator");
    expect(html).not.toContain("raw");
    expect(reportHtml({ ...state, faultTexts: {} }, extras)).toContain("raw");
    // A unit of the scan has its own text: the same number may mean something else there.
    const scanned = { request: 0x760, response: 0x768, name: "ABS", partNumber: "", dtcsRead: true, dtcs: [{ code: "P1127", text: "raw" }] };
    const both = reportHtml(
      { ...state, faultTexts: { P1127: "ETCS actuator", [`${0x768}|P1127`]: "what the brakes say" } },
      { ...extras, ecus: [scanned] } as never,
    );
    expect(both).toContain("ETCS actuator");
    expect(both).toContain("what the brakes say");
  });

  it("only brands with such a unit get the notice", async () => {
    expect(await call("alarm_notice", { brand: "MG" })).not.toBe("");
    expect(await call("alarm_notice", { brand: "VW" })).toBe("");
  });
});

describe("the result of a health check", () => {
  const result = (score: number, grade: -1 | 0) => {
    const seen: unknown[] = [];
    const stop = onApp("dashboard:health", (health) => seen.push(health));
    emit("health_result", {
      row: { score, grade, summary: "", findings: [], notChecked: [], monitors: [], checksRun: score < 0 ? 0 : 3, diesel: false },
    });
    stop();
    return seen;
  };

  it("rates the car on the start page, unless nothing was read", () => {
    expect(result(100, 0)).toHaveLength(1);
    expect(result(-1, -1)).toHaveLength(0);
  });
});

describe("warnings read aloud", () => {
  const values = (...list: [number, number][]) => new Map(list.map(([pid, value]) => [pid, { value, unit: "", warn: false }]));
  const keys = (v: ReturnType<typeof values>) => spokenWarnings(v, false, []).map((w) => w.key);

  it("does not take a low voltage with the engine off for a broken alternator", () => {
    expect(keys(values([0x0c, 0], [0x42, 11.8]))).toEqual([]);
    expect(keys(values([0x0c, 850], [0x42, 11.8]))).toEqual(["low"]);
    expect(keys(values([0x42, 15.4]))).toEqual(["high"]);
    expect(keys(values([0x0c, 850], [0x42, 14.1], [0x05, 112]))).toEqual(["hot"]);
  });

  it("takes the 24 V of a truck as two batteries in a row", () => {
    expect(keys(values([0x0c, 600], [0x42, 27.8]))).toEqual([]);
    expect(driveWarnings(values([0x0c, 600], [0x42, 27.8]), false, 0)).toEqual([]);
    expect(keys(values([0x0c, 600], [0x42, 23.4]))).toEqual(["low"]);
    expect(keys(values([0x0c, 600], [0x42, 31]))).toEqual(["high"]);
  });

  it("spells a new code", () => {
    expect(spokenWarnings(new Map(), true, [{ code: "P0300", text: "misfire" }]).map((w) => w.text)).toEqual([
      expect.any(String),
      expect.stringContaining("P 0 3 0 0, misfire"),
    ]);
  });
});

describe("reconnecting state", () => {
  it("tracks reconnecting after a lost link until stopped or closed", () => {
    emit("closed", { lost: "Connection broke off.", reconnecting: true });
    expect(session.get().reconnecting).toBe(true);
    expect(session.get().link).toBe("error");

    emit("reconnecting", { active: false });
    expect(session.get().reconnecting).toBe(false);
    expect(session.get().link).toBe("error");

    emit("closed", { lost: "Connection broke off.", reconnecting: true });
    expect(session.get().reconnecting).toBe(true);
    emit("closed", {});
    expect(session.get().reconnecting).toBe(false);
    expect(session.get().link).toBe("offline");
  });
});

describe("the search for the fuel level", () => {
  const none = { carId: "", family: false, outcome: { kind: "noneFound" as const } };
  const search = (id: string) => garageStore.get().fuelSearch[id];
  const connect = () => emit("connected", { adapter: "ELM327", transport: "Wi-Fi", protocol: "CAN", again: true });
  const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

  it("says nothing about the car when the link was lost meanwhile", async () => {
    const { startFuelSearch } = await import("./fuelSourceState");
    const id = createManualCar("Van", "");
    connect();
    startFuelSearch(id);
    // Without the adapter no value answers.
    emit("fuel_source_detected", { ...none, carId: id });
    await settle();
    expect(search(id)?.outcome?.kind).toBe("noneFound");
    emit("closed", { lost: "out of range" });
    connect();
    expect(search(id)).toBeUndefined();

    // The adapter was gone before the search had its turn.
    startFuelSearch(id);
    emit("closed", { lost: "out of range" });
    emit("fuel_source_detected", { ...none, carId: id, outcome: { kind: "notConnected" } });
    await settle();
    connect();
    expect(search(id)).toBeUndefined();
  });

  it("keeps what the car has answered over a lost link", async () => {
    const { startFuelSearch } = await import("./fuelSourceState");
    const id = createManualCar("Van", "");
    connect();
    startFuelSearch(id);
    emit("fuel_source_detected", { ...none, carId: id, outcome: { kind: "choose", choices: [] } });
    await settle();
    emit("closed", { lost: "out of range" });
    expect(search(id)?.outcome?.kind).toBe("choose");
  });
});

describe("connect-time vehicle_identified handling", () => {
  function reportedVin(carId: string) {
    emit("connected", { adapter: "ELM327", transport: "COM7", protocol: "CAN", route: { kind: "serial", device: "COM7" } });
    emit("vehicle_identified", {
      outcome: "selected", carId, vin: DEMO_VIN, fingerprint: { protocol: "6" }, candidates: [], adapterMismatch: false,
    });
    emit("vehicle_info", { vin: DEMO_VIN, freezeCode: "", freezeRows: [] });
  }

  it("restores the identity when the worker selects a saved car by VIN", async () => {
    garageStore.set({ cars: [], loaded: true });
    touchCar(DEMO_VIN, "Demo", "", 0);
    const id = garageStore.get().cars[0]!.id!;
    reportedVin(id);
    await vi.waitFor(() => expect(session.get().identity?.known).toBe(true));
    expect(session.get().carId).toBe(id);
    expect(garageStore.get().cars).toHaveLength(1);
  });

  it("keeps a dedicated car with a manually entered VIN under its original id", async () => {
    garageStore.set({ cars: [], loaded: true });
    const id = createManualCar("My car", "", undefined, { kind: "serial", device: "COM7" }, DEMO_VIN);
    reportedVin(id);
    await vi.waitFor(() => expect(session.get().identity?.known).toBe(true));
    expect(garageStore.get().cars).toMatchObject([{ id, name: "My car", vinSource: "manual" }]);
  });

  it("ignores a pending VIN lookup after disconnect", async () => {
    garageStore.set({ cars: [], loaded: true });
    reportedVin(DEMO_VIN);
    emit("closed", {});
    await Promise.resolve();
    // A new connection by hand forgets the identity of the car before, and
    // the lookup that finished after the disconnect does not bring one back.
    expect(session.get().identity).toBeNull();
    expect(garageStore.get().cars).toEqual([]);
  });

  it("keeps the first fingerprint when the reported VIN is new", async () => {
    garageStore.set({ cars: [], loaded: true });
    reportedVin(DEMO_VIN);
    await vi.waitFor(() => expect(session.get().identity?.known).toBe(true));
    expect(garageStore.get().cars[0]?.fingerprint?.protocol).toBe("6");
  });

  it("selects a VIN-less car on vehicle_identified selected and records checks under its id", () => {
    garageStore.set({
      cars: [
        {
          id: "e350-uuid",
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
        },
      ],
      loaded: true,
    });
    emit("connected", { adapter: "ELM327", transport: "Bluetooth", protocol: "SAE J1850 PWM", route: { kind: "ble", device: "66:1E:11:F3:40:B6", protocol: "1" } });
    emit("vehicle_identified", {
      outcome: "selected",
      carId: "e350-uuid",
      vin: "",
      fingerprint: { protocol: "1", pidBitmaps: ["BF9FB910"] },
      candidates: ["e350-uuid"],
      adapterMismatch: false,
      adapter: { kind: "ble", device: "66:1E:11:F3:40:B6" },
    });
    expect(session.get().carId).toBe("e350-uuid");
    expect(session.get().pendingIdPrompt).toBeNull();
    emit("faults", { rows: [] });
    expect(garageStore.get().cars[0]!.checks).toHaveLength(1);
    expect(garageStore.get().cars[0]!.fingerprint?.protocol).toBe("1");
  });

  it("opens pendingIdPrompt without writing when unmatched or dedicated adapter contradicts", () => {
    garageStore.set({ cars: [], loaded: true });
    emit("connected", { adapter: "ELM327", transport: "Bluetooth", protocol: "SAE J1850 PWM" });
    emit("vehicle_identified", {
      outcome: "chooseNewOrLink",
      carId: "",
      vin: "",
      fingerprint: { protocol: "1", pidBitmaps: ["BF9FB910"] },
      candidates: [],
      adapterMismatch: true,
      adapter: { kind: "ble", device: "66:1E:11:F3:40:B6" },
    });
    expect(session.get().carId).toBe("");
    expect(session.get().adapterMismatch).toBe(true);
    expect(session.get().pendingIdPrompt?.outcome).toBe("chooseNewOrLink");
  });

  // Issue 427: a Doblò that answers the question for its VIN with spaces.
  it("takes the brand of a car without a VIN from the model its owner picked", async () => {
    const blank: VehicleIdentifiedEvent = { outcome: "selected", carId: "doblo", vin: "", fingerprint: { protocol: "7" }, candidates: ["doblo"], adapterMismatch: false };
    const connect = () => {
      emit("connected", { adapter: "ELM327", transport: "Bluetooth", protocol: "ISO 15765-4 (CAN 29/500)" });
      emit("vehicle_identified", { ...blank });
    };
    garageStore.set({
      cars: [{ id: "doblo", vin: "", name: "Doblò", description: "", bodyStyle: 0, note: "", firstSeen: "", lastSeen: "", checks: [], trips: [], fuel: [], services: [] }],
      loaded: true,
    });
    connect();
    expect(session.get().identity).toBeNull();
    const second = (await call("catalog_generations", { brand: "Fiat", model: "Doblò" })).find((g) => g.generation === "II")!;
    await chooseModel(second);
    expect(session.get()).toMatchObject({ vin: "", identity: { known: true, codeBrand: "Fiat" } });
    expect(garageStore.get().cars[0]!.model).toBe("Fiat|Doblò|II");
    // The next time the garage knows it.
    connect();
    await vi.waitFor(() => expect(session.get().identity?.generation?.id).toBe(second.id));
  });

  // Issue 485: met by a version that did not know the maker code yet.
  it("gives a car the garage calls unknown its name once the VIN tells it, and leaves the owner's names", async () => {
    const entry = (name: string) => ({ id: "car", vin: DEMO_VIN, vinSource: "obd", name, description: "", bodyStyle: 0, note: "", firstSeen: "", lastSeen: "", checks: [], trips: [], fuel: [], services: [] });
    const event: VehicleIdentifiedEvent = { outcome: "selected", carId: "", vin: DEMO_VIN, fingerprint: { protocol: "6" }, candidates: [], adapterMismatch: false };
    const nameAfter = async (name: string) => {
      emit("closed", {});
      garageStore.set({ cars: [entry(name)], loaded: true });
      const id = carKey(garageStore.get().cars[0]!);
      emit("connected", { adapter: "ELM327", transport: "Bluetooth", protocol: "ISO 14230-4 (KWP 5BAUD)" });
      emit("vehicle_identified", { ...event, carId: id, candidates: [id] });
      await vi.waitFor(() => expect(session.get().identity?.known).toBe(true));
      await new Promise((r) => setTimeout(r, 20));
      expect(garageStore.get().cars).toHaveLength(1);
      return garageStore.get().cars[0]!.name;
    };
    const named = await nameAfter(unknownTitle());
    expect(named).toBe(session.get().identity!.title);
    expect(await nameAfter("Mein Auto")).toBe("Mein Auto");
  });
});

describe("displayed faults and checks when switching cars", () => {
  const fault = (code: string) => ({ code, kind: "", text: "", stored: true, permanent: false, ecu: "" }) as FaultRow;
  const status = { valid: true, mil: true, faultCount: 1, monitorNames: ["Catalyst"], monitorReady: [false] };
  const monitor = { id: "21:80", name: "", component: "", value: 1, minimum: 0, maximum: 2, unit: "", hasMinimum: true, hasMaximum: true, passed: true };

  const unit = (request: number, bus: string): UdsEcuRow => ({
    request, response: request + 8, extended29: false, kind: 0, name: "", present: true, dtcsRead: true,
    partNumber: "", softwareVersion: "", hardwareVersion: "", systemName: "", serial: "", dtcs: [], note: "", bus,
  });

  function readCar(select: boolean) {
    garageStore.set({ cars: [], loaded: true, locked: false });
    const a = createManualCar("First car");
    const b = createManualCar("Second car");
    emit("connected", { adapter: "ELM327", transport: "COM5", protocol: "CAN" });
    if (select) selectGarageCar(a);
    emit("faults", { rows: [fault("P0171")] });
    emit("new_faults", { rows: [fault("P0300")], before: false });
    emit("fault_watch", { read: false });
    emit("status", { row: status });
    emit("vehicle_info", { vin: "", freezeCode: "P0171", freezeRows: [row(0x0c, 800)] });
    emit("freeze_frames", { frames: [{ frame: 0, dtc: "P0171", ecu: "", values: [] }] });
    emit("monitor_results", { rows: [monitor], note: "" });
    emit("health_result", { row: { score: 50, grade: 1, summary: "", findings: [{ id: "fault", level: 2, title: "P0300", explanation: "", advice: "" }], checksRun: 1 } } as never);
    session.set({
      score: 50,
      scoreCaption: "50",
      findings: [{ icon: "warn", tone: "warn", title: "P0300", text: "", meta: "" }],
      udsEcus: [unit(0x7e0, "hs")],
      udsOtherBuses: [unit(0x7e1, "ms")],
    });
    usedCarStore.set({ result: {} as never, when: 1 });
    live.set(0x0c, row(0x0c, 800));
    return { a, b };
  }

  function cleared() {
    expect(session.get()).toMatchObject({
      connected: true,
      link: "online",
      adapter: "ELM327",
      haveFaults: false,
      faults: [],
      newFaults: [],
      watchUnread: false,
      status: null,
      freezeCode: "",
      freezeRows: [],
      freezeFrames: [],
      monitors: [],
      score: -1,
      scoreCaption: "",
      findings: [],
      healthFindings: [],
      udsEcus: [],
      udsOtherBuses: [],
      udsLeftOut: [],
    });
    expect(usedCarStore.get()).toEqual({ result: null, when: 0 });
    expect(live.size).toBe(0);
  }

  it("clears them when the worker reports another car during one connection", () => {
    const { a, b } = readCar(true);
    expect(session.get().faults).toHaveLength(2);
    expect(session.get().healthFindings).toHaveLength(1);
    emit("car_switched", { car: b, previous: a, trip: null });
    cleared();
    emit("faults", { rows: [fault("P0420")] });
    expect(session.get().faults.map((f) => f.code)).toEqual(["P0420"]);
    expect(session.get().haveFaults).toBe(true);
  });

  it("does not store the previous car's check under the newly selected car", () => {
    const { b } = readCar(true);
    const a = session.get().carId;
    selectGarageCar(b);
    // Nothing is cleared until the worker confirms the switch.
    expect(session.get().faults).toHaveLength(2);
    expect(session.get().carId).toBe(b);
    // A late answer of the previous car is not stored for the new one.
    emit("faults", { rows: [fault("P0171")] });
    emit("monitor_results", { rows: [monitor], note: "" });
    expect(garageStore.get().cars.find((c) => carKey(c) === b)!.checks).toEqual([]);
    expect(garageStore.get().cars.find((c) => carKey(c) === b)!.limits).toBeUndefined();
    emit("car_switched", { car: b, previous: a, trip: null });
    cleared();
    emit("faults", { rows: [fault("P0420")] });
    expect(garageStore.get().cars.find((c) => carKey(c) === b)!.checks.map((c) => c.codes)).toEqual([["P0420"]]);
  });

  it("keeps them when the same car is selected again or first identified", () => {
    const { a } = readCar(false);
    selectGarageCar(a);
    expect(session.get().faults.map((f) => f.code)).toEqual(["P0171", "P0300"]);
    selectGarageCar(a);
    expect(session.get().haveFaults).toBe(true);
    expect(session.get().healthFindings).toHaveLength(1);
  });
});

describe("storing results after an automatic reconnection", () => {
  const A = "WVWZZZ1KZ6W000001";
  const B = "WVWZZZ1KZ6W000002";
  const link = { adapter: "ELM327", transport: "Wi-Fi", protocol: "CAN" };
  const fault = (code: string) => ({ code, kind: "", text: "", stored: true, permanent: false, ecu: "" }) as FaultRow;
  const monitor = { id: "21:80", name: "", component: "", value: 1, minimum: 0, maximum: 2, unit: "", hasMinimum: true, hasMaximum: true, passed: true };
  const saved = () => structuredClone(garageStore.get().cars.map((c) => ({ checks: c.checks, limits: c.limits, cleared: c.cleared })));
  const car = (vin: string) => garageStore.get().cars.find((c) => c.vin === vin)!;

  beforeEach(() => {
    emit("car_switched", { car: "", previous: "", trip: null });
    garageStore.set({ cars: [], loaded: true, locked: false });
    touchCar(A, "First car", "", 0);
    touchCar(B, "Second car", "", 0);
    emit("connected", link);
    selectGarageCar(carKey(car(A)));
    emit("vehicle_info", { vin: A, freezeCode: "", freezeRows: [] });
    emit("faults", { rows: [fault("P0171")] });
    emit("closed", { lost: "out of range", reconnecting: true });
  });

  function arriveEarly() {
    emit("connected", { ...link, again: true });
    expect(session.get().faults.map((f) => f.code)).toEqual(["P0171"]);
    const before = saved();
    emit("faults", { rows: [fault("P0420")] });
    emit("new_faults", { rows: [fault("P0300")], before: true });
    emit("monitor_results", { rows: [monitor], note: "" });
    emit("memory_cleared", {});
    recordCheck();
    // No VIN tells nothing about which car is there.
    emit("vehicle_info", { vin: "", freezeCode: "", freezeRows: [] });
    recordCheck();
    expect(saved()).toEqual(before);
    expect(session.get().carId).toBe(carKey(car(A)));
  }

  it("stores nothing until the same car is identified, then continues with it", () => {
    arriveEarly();
    emit("vehicle_info", { vin: A, freezeCode: "", freezeRows: [] });
    emit("faults", { rows: [fault("P0420")] });
    emit("monitor_results", { rows: [monitor], note: "" });
    expect(car(A).checks.at(-1)!.codes).toEqual(["P0420"]);
    expect(car(A).limits?.tests).toHaveLength(1);
    expect(car(B).checks).toEqual([]);
  });

  it("keeps the results on screen until the reconnection identifies another car", () => {
    arriveEarly();
    const before = saved();
    const shown = session.get().faults.map((f) => f.code);
    emit("vehicle_info", { vin: B, freezeCode: "", freezeRows: [] });
    expect(session.get().faults.map((f) => f.code)).toEqual(shown);
    emit("faults", { rows: [fault("P0171")] });
    emit("monitor_results", { rows: [monitor], note: "" });
    expect(saved()).toEqual(before);
    emit("car_switched", { car: carKey(car(B)), previous: carKey(car(A)), trip: null });
    expect(session.get().faults).toEqual([]);
    emit("faults", { rows: [fault("P0100")] });
    expect(car(B).checks.at(-1)!.codes).toEqual(["P0100"]);
    expect(saved()[0]).toEqual(before[0]);
  });
});

describe("a new connection to a car that is not recognised", () => {
  const link = { adapter: "ELM327", transport: "COM5", protocol: "CAN" };
  const fault = (code: string) => ({ code, kind: "", text: "", stored: true, permanent: false, ecu: "" }) as FaultRow;
  // As the worker reports a car it asked and did not recognise.
  const unrecognised = {
    outcome: "chooseNewOrLink", carId: "", vin: "", fingerprint: {}, candidates: [], adapterMismatch: false,
  } as VehicleIdentifiedEvent;

  async function golfThenUnknownCar() {
    garageStore.set({ cars: [], loaded: true, locked: false });
    emit("connected", link);
    emit("vehicle_info", { vin: "WVWZZZ1KZ6W000001", freezeCode: "", freezeRows: [] });
    await vi.waitFor(() => expect(session.get().identity?.known).toBe(true));
    emit("faults", { rows: [fault("P0300")] });
    expect(session.get().faults.map((f) => f.code)).toEqual(["P0300"]);
    emit("closed", {});
    emit("connected", link);
    // A new connection by hand forgets the identity right away.
    expect(session.get().identity).toBeNull();
    emit("vehicle_identified", unrecognised);
  }

  it("clears the identity and the faults of the car before", async () => {
    await golfThenUnknownCar();
    expect(session.get().vin).toBe("");
    expect(session.get().carId).toBe("");
    expect(session.get().identity).toBeNull();
    expect(session.get().faults).toEqual([]);
    expect(session.get().haveFaults).toBe(false);
    expect(session.get().pendingIdPrompt?.outcome).toBe("chooseNewOrLink");
  });

  it("takes the old car back when the owner picks it in the prompt", async () => {
    await golfThenUnknownCar();
    const golf = garageStore.get().cars.find((c) => c.vin === "WVWZZZ1KZ6W000001")!;
    selectGarageCar(carKey(golf));
    expect(session.get().carId).toBe(carKey(golf));
    expect(session.get().pendingIdPrompt).toBeNull();
    await vi.waitFor(() => expect(session.get().identity?.known).toBe(true));
    expect(session.get().identity?.codeBrand).toBe("Volkswagen");
    // What was cleared stays cleared until it is read again.
    expect(session.get().faults).toEqual([]);
  });

  it("keeps the identity over an automatic reconnection until the car is asked", async () => {
    garageStore.set({ cars: [], loaded: true, locked: false });
    emit("connected", link);
    emit("vehicle_info", { vin: "WVWZZZ1KZ6W000001", freezeCode: "", freezeRows: [] });
    await vi.waitFor(() => expect(session.get().identity?.known).toBe(true));
    emit("closed", { lost: "out of range", reconnecting: true });
    emit("connected", { ...link, again: true });
    expect(session.get().identity?.known).toBe(true);
  });
});
