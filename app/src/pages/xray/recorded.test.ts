// The X-ray view loads when it is opened. What the hidden page recorded
// before (the rows of a K-line scan, a zone another page asked for, the
// commands of --page) is kept by recorded.ts from the start.
import { beforeAll, expect, it } from "vitest";
import { call } from "../../api";
import type { EcuScanRow } from "../../api";
import { emit } from "../../api/mock/runtime";
import { emitApp, onApp } from "../../lib/store";
import { session } from "../../state/session";
import { recorded, setViewThere, takeWaiting } from "./recorded";

const row = (address: number, name: string): EcuScanRow => ({
  address, way: "kwp1281", name, present: true, identification: "", faults: [], faultsRead: true, note: "",
});

beforeAll(async () => {
  await call("list_serial_ports").catch(() => undefined);
});

it("keeps the rows of a K-line scan while the view is not loaded", () => {
  session.set({ connected: true });
  emit("scan_started", { total: 2 });
  emit("scan_ecu_result", { row: row(1, "Engine") });
  emit("scan_ecu_result", { row: row(3, "Brakes") });
  emit("scan_ecu_result", { row: row(1, "Engine again") });
  emit("scan_finished", { present: 2, withFaults: 0, cancelled: false });
  expect(recorded.get().kklRows.map((r) => r.name)).toEqual(["Brakes", "Engine again"]);
  emit("kkl_connected", { connected: true, identification: "" });
  expect(recorded.get().kklOpen).toBe(true);
  // A new scan starts its own list over.
  emit("scan_started", { total: 1 });
  expect(recorded.get().kklRows).toEqual([]);
  emit("scan_ecu_result", { row: row(1, "Engine") });
  // A disconnect keeps the units found, so they can still be looked at.
  session.set({ connected: false });
  expect(recorded.get().kklRows.map((r) => r.name)).toEqual(["Engine"]);
  // Another car does not.
  emit("car_switched", { car: "other", previous: "", trip: null });
  expect(recorded.get().kklRows).toEqual([]);
  expect(recorded.get().scanning).toBeNull();
  expect(recorded.get().asking).toBeNull();
});

it("hands a zone and the commands of --page to the view once it is there", () => {
  const pages: string[] = [];
  const off = onApp<string>("navigate", (page) => pages.push(page));
  setViewThere(false);
  emitApp("xray:zone", { zone: 1 });
  emitApp("dev:page", "xray-scan");
  emitApp("dev:page", "health-run");
  expect(pages).toEqual(["xray"]);
  const first = takeWaiting();
  expect(first.zone).toEqual({ zone: 1 });
  expect(first.devPages).toEqual(["xray-scan"]);
  expect(takeWaiting()).toEqual({ zone: null, devPages: [] });
  // Once the view is there, it listens itself.
  setViewThere(true);
  emitApp("xray:zone", { zone: 2 });
  emitApp("dev:page", "xray-check");
  expect(takeWaiting()).toEqual({ zone: null, devPages: [] });
  expect(pages).toEqual(["xray"]);
  setViewThere(false);
  off();
});
