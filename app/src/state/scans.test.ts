import { beforeEach, describe, expect, it } from "vitest";
import type { GarageScanUnit, UdsDtcRow, UdsEcuRow } from "../api";
import { MAX_SCANS, garageStore, touchCar } from "./garage";
import { importGarage } from "./garageBackup";
import { addScan, compareScans, knownUnits, scanNews, scanUnit } from "./scans";

const VIN = "WVWZZZ1KZ6W000001";

const dtc = (code: string, active = true): UdsDtcRow => ({
  code,
  failureText: "",
  text: `text of ${code}`,
  testFailed: false,
  pending: false,
  confirmed: active,
  warningLamp: false,
});

const row = (request: number, dtcs: UdsDtcRow[], more: Partial<UdsEcuRow> = {}): UdsEcuRow => ({
  request,
  response: request + 8,
  extended29: false,
  kind: 0,
  name: `unit ${request}`,
  present: true,
  dtcsRead: true,
  partNumber: "PN1",
  softwareVersion: "SW1",
  hardwareVersion: "",
  systemName: "",
  serial: "S1",
  dtcs,
  note: "",
  ...more,
});

const unit = (id: string, codes: string[], more: Partial<GarageScanUnit> = {}): GarageScanUnit => ({
  id,
  name: id,
  partNumber: "PN1",
  software: "SW1",
  read: true,
  codes,
  texts: codes.map((c) => `text of ${c}`),
  ...more,
});

const scan = (...units: GarageScanUnit[]) => ({ when: "2026-12-20T10:00:00", units });

describe("the stored scan", () => {
  beforeEach(() => {
    garageStore.set({ cars: [], loaded: true });
    touchCar(VIN, "Golf", "", 0);
  });
  const scans = () => garageStore.get().cars[0]!.scans ?? [];

  it("keeps active and old codes apart and leaves the serial number out", () => {
    const u = scanUnit(row(0x7e0, [dtc("P0171"), dtc("P0300", false)]));
    expect(u).toEqual({
      id: "2016:2024",
      name: "unit 2016",
      partNumber: "PN1",
      software: "SW1",
      read: true,
      codes: ["P0171"],
      texts: ["text of P0171"],
      old: ["P0300"],
    });
    expect(scanUnit(row(0x7e0, [], { bus: "ms" })).id).toBe("2016:2024:ms");
  });

  it("merges the same result within a quarter of an hour, not a different one", () => {
    addScan(VIN, [unit("1", ["P0171"])], "2026-12-20T10:00:00");
    addScan(VIN, [unit("1", ["P0171"])], "2026-12-20T10:05:00");
    expect(scans().map((s) => s.when)).toEqual(["2026-12-20T10:05:00"]);
    addScan(VIN, [unit("1", [])], "2026-12-20T10:06:00");
    addScan(VIN, [unit("1", [])], "2026-12-20T11:00:00");
    expect(scans()).toHaveLength(3);
  });

  it("never grows past its limit and skips empty scans and unknown cars", () => {
    addScan(VIN, []);
    addScan("OTHER", [unit("1", [])]);
    expect(scans()).toHaveLength(0);
    for (let i = 0; i < MAX_SCANS + 5; i++) addScan(VIN, [unit("1", [`P${1000 + i}`])], `2026-12-20T10:00:${10 + i}`);
    expect(scans()).toHaveLength(MAX_SCANS);
    expect(scans()[MAX_SCANS - 1]!.units[0]!.codes).toEqual([`P${1000 + MAX_SCANS + 4}`]);
  });

  it("comes back from a backup without doubles", () => {
    addScan(VIN, [unit("1", [])], "2026-12-20T10:00:00");
    const text = JSON.stringify({
      cars: [{ vin: VIN, scans: [scan(unit("1", [])), { when: "2026-12-01T10:00:00", units: [unit("1", ["P0171"])] }] }],
    });
    expect(importGarage(text)).toBe(1);
    expect(scans().map((s) => s.when)).toEqual(["2026-12-01T10:00:00", "2026-12-20T10:00:00"]);
  });
});

describe("a backup with many scans", () => {
  beforeEach(() => {
    garageStore.set({ cars: [], loaded: true });
    touchCar(VIN, "Golf", "", 0);
  });
  // Newest first in the file, so the order of the file does not decide.
  const at = (day: number) => ({ when: `2026-11-${10 + day}T10:00:00`, units: [unit("1", [])] });
  const many = Array.from({ length: MAX_SCANS + 4 }, (_, i) => at(i)).reverse();
  const last = Array.from({ length: MAX_SCANS }, (_, i) => at(i + 4).when);
  const kept = (vin: string) => garageStore.get().cars.find((c) => c.vin === vin)?.scans?.map((s) => s.when);

  it("keeps the last ones of a car that is new here", () => {
    expect(importGarage(JSON.stringify({ cars: [{ vin: "NEWCAR", scans: many }] }))).toBe(1);
    expect(kept("NEWCAR")).toEqual(last);
  });

  it("keeps the last ones of both sides", () => {
    addScan(VIN, [unit("1", ["P0171"])], "2026-12-20T10:00:00");
    importGarage(JSON.stringify({ cars: [{ vin: VIN, scans: many }] }));
    expect(kept(VIN)).toEqual([...last.slice(1), "2026-12-20T10:00:00"]);
  });
});

describe("the comparison of two scans", () => {
  it("finds nothing between equal scans", () => {
    expect(compareScans(scan(unit("1", ["P0171"])), scan(unit("1", ["P0171"])))).toEqual([]);
  });

  it("names new and gone codes, and gone ones the unit still remembers", () => {
    const [change] = compareScans(scan(unit("1", ["P0171", "P0420"])), scan(unit("1", ["P0300"], { old: ["P0420"] })));
    expect(change!.added).toEqual([{ code: "P0300", text: "text of P0300" }]);
    expect(change!.gone).toEqual([
      { code: "P0171", text: "text of P0171" },
      { code: "P0420", text: "text of P0420", kept: true },
    ]);
  });

  it("sees another software and another unit, but not an answer that is missing", () => {
    const [change] = compareScans(scan(unit("1", [])), scan(unit("1", [], { software: "SW2", partNumber: "PN2" })));
    expect(change!.software).toEqual({ from: "SW1", to: "SW2" });
    expect(change!.partNumber).toEqual({ from: "PN1", to: "PN2" });
    expect(compareScans(scan(unit("1", [])), scan(unit("1", [], { software: "", partNumber: "" })))).toEqual([]);
  });

  it("does not call codes gone when the memory could not be read", () => {
    const [change] = compareScans(scan(unit("1", ["P0171"])), scan(unit("1", [], { read: false })));
    expect(change).toMatchObject({ unread: true, added: [], gone: [] });
  });

  it("lists units only one scan found", () => {
    const changes = compareScans(scan(unit("1", []), unit("2", [])), scan(unit("3", []), unit("1", [])));
    expect(changes.map((c) => [c.id, c.only])).toEqual([
      ["3", "later"],
      ["2", "earlier"],
    ]);
  });
});

describe("the news of a finished scan", () => {
  const scan = (when: string, units: GarageScanUnit[]) => ({ when, units });

  it("compares with the last scan of the same units, not with another bus", () => {
    const scans = [scan("1", [unit("a", ["P0300"])]), scan("2", [unit("b:ms", ["B1000"])])];
    expect(scanNews(scans, [unit("a", ["P0171"])])).toEqual({ when: "1", added: 1, gone: 1 });
  });

  it("says nothing without a scan to compare with", () => {
    expect(scanNews([], [unit("a", ["P0300"])])).toBeNull();
    expect(scanNews([scan("1", [unit("b:ms", [])])], [unit("a", ["P0300"])])).toBeNull();
  });

  it("counts the codes of a unit that did not answer last time", () => {
    const news = scanNews([scan("1", [unit("a", [])])], [unit("a", []), unit("c", ["U0100", "U0101"])]);
    expect(news).toEqual({ when: "1", added: 2, gone: 0 });
  });
});

describe("the units a car had before", () => {
  const scan = (...units: UdsEcuRow[]) => ({ when: "", units: units.map(scanUnit) });
  const engine = row(0x200, [], { response: 0x201, bus: "tp20" });
  const cluster = row(0x17, [], { response: 0x217, bus: "kline", baud: 10400 });

  it("are those of all its scans, with the rate they talk at", () => {
    expect(knownUnits([scan(engine), scan(engine, cluster)])).toEqual([
      { request: 0x200, response: 0x201, bus: "tp20", baud: 0 },
      { request: 0x17, response: 0x217, bus: "kline", baud: 10400 },
    ]);
  });

  it("shorten the search on older VW, Audi, Seat and Skoda only", () => {
    expect(knownUnits([])).toEqual([]);
    expect(knownUnits([scan(row(0x7e0, []), row(0x714, [], { bus: "ms" }))])).toEqual([]);
  });
});
