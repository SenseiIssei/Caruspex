// The session store follows the events of the backend, here the demo
// backend of the browser preview.
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { call, CarZone, on } from "../api";
import type { LiveRow } from "../api";
import { emit } from "../api/mock/runtime";
import { searchText } from "../pages/LexiconPage";
import { onApp } from "../lib/store";
import { collectReportExtras, collectReportState, reportHtml } from "../report/report";
import { live, liveFrames, session, startSession } from "./session";

function row(pid: number, value: number): LiveRow {
  return { pid, name: "", unit: "", text: "", value, warn: false, time: 0, displayMin: 0, displayMax: 0 };
}

beforeAll(async () => {
  startSession();
  // The demo backend loads on first use; its events arrive from then on.
  await call("list_serial_ports").catch(() => undefined);
});

beforeEach(() => emit("closed", {}));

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
  });

  it("only brands with such a unit get the notice", async () => {
    expect(await call("alarm_notice", { brand: "MG" })).not.toBe("");
    expect(await call("alarm_notice", { brand: "VW" })).toBe("");
  });
});
