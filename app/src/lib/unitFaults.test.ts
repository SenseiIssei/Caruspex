import { describe, expect, it } from "vitest";
import type { DtcInfo, EcuScanRow, FaultRow, UdsDtcRow, UdsEcuRow } from "../api";
import { faultText } from "./faultHelp";
import { hasFaults, isOlderVag, scanBus, scanState, unitFaults, unitName, unitOf, unitState, withoutGone } from "./unitFaults";

const dtc = (code: string, more: Partial<UdsDtcRow> = {}): UdsDtcRow => ({
  code,
  failureText: "",
  text: `text of ${code}`,
  testFailed: false,
  pending: false,
  confirmed: false,
  warningLamp: false,
  ...more,
});

const unit = (request: number, systemName: string, dtcs: UdsDtcRow[], kind = 17): UdsEcuRow => ({
  request,
  response: request + 8,
  extended29: false,
  kind,
  name: `Control unit 0x${request.toString(16)}`,
  present: true,
  dtcsRead: true,
  partNumber: "",
  softwareVersion: "",
  hardwareVersion: "",
  systemName,
  serial: "",
  dtcs,
  note: "",
});

const obd = (code: string, ecu = "Engine (7E8)"): FaultRow => ({
  code,
  kind: "stored",
  text: "",
  throttleRelated: false,
  stored: true,
  permanent: false,
  ecu,
});

describe("the units of an older VW or Audi", () => {
  it("keep the name of their address and belong to the usual bus", () => {
    // The immobilizer of an A4 B7 calls itself like the cluster it sits in.
    const immobilizer = { ...unit(0x25, "KOMBI+WFS 4 H14", []), name: "Immobilizer", bus: "kline" };
    expect(isOlderVag(immobilizer)).toBe(true);
    expect(unitName(immobilizer)).toBe("Immobilizer");
    expect(scanBus(immobilizer)).toBe("hs");
    expect(isOlderVag(unit(0x737, "AIRBAG 8CH", []))).toBe(false);
  });
});

describe("the faults of the single units", () => {
  it("adds what the OBD fault memory does not have, with the unit's own name", () => {
    const units = [
      unit(0x7e0, "ECM", [dtc("P0171", { confirmed: true })], 0),
      unit(0x760, "ABS/ESP 9.3", [dtc("C0035", { testFailed: true, confirmed: true })]),
      unit(0x737, "AIRBAG 8CH", [dtc("B0001", { pending: true })]),
    ];
    expect(unitFaults([obd("P0171")], units).map((f) => [f.code, f.stored, f.ecu])).toEqual([
      ["C0035", true, "ABS/ESP 9.3"],
      ["B0001", false, "AIRBAG 8CH"],
    ]);
  });

  it("leaves old entries out", () => {
    const old = unit(0x760, "ABS", [dtc("C0035")]);
    expect(hasFaults(old)).toBe(false);
    expect(unitFaults([], [old])).toEqual([]);
  });

  it("names every unit that reports the same code once", () => {
    const found = unitFaults([], [
      unit(0x760, "ABS", [dtc("U0100", { pending: true })]),
      unit(0x744, "CLIMATE", [dtc("U0100", { confirmed: true })]),
    ]);
    expect(found).toHaveLength(1);
    expect(found[0]).toMatchObject({ ecu: "ABS, CLIMATE", stored: true });
    const pending = unitFaults([], [unit(0x760, "ABS", [dtc("U0100", { pending: true })])])[0]!;
    expect(found[0]!.kind).not.toBe(pending.kind);
  });

  it("keeps the name of the lists where there is one", () => {
    expect(unitName(unit(0x7e0, "ECM", [], 0))).toBe("Control unit 0x7e0");
    expect(unitName(unit(0x737, "", []))).toBe("Control unit 0x737");
  });

  it("drops a cleared engine code from the older scan, and only there", () => {
    const code = dtc("U0100", { confirmed: true });
    const units = [unit(0x7e0, "ECM", [code], 0), unit(0x744, "CLIMATE", [code])];
    const after = withoutGone(units, [obd("U0100")], []);
    expect(after.map((u) => u.dtcs.length)).toEqual([0, 1]);
    expect(withoutGone(units, [obd("U0100")], [obd("U0100")])).toBe(units);
  });
});

// A unit that kept its fault memory to itself is not "in order".
describe("what the lists say about a unit", () => {
  it("tells unread from in order (CAN)", () => {
    expect(unitState({ ...unit(0x760, "ABS", []), dtcsRead: false })).toBe("unread");
    expect(unitState(unit(0x760, "ABS", []))).toBe("clean");
    expect(unitState(unit(0x760, "ABS", [dtc("C1234")]))).toBe("history");
    expect(unitState(unit(0x760, "ABS", [dtc("C1234", { confirmed: true })]))).toBe("active");
  });

  it("tells unread from in order (K-line)", () => {
    const row = (faultsRead: boolean, faults: object[] = []) => ({ present: true, faultsRead, faults }) as unknown as EcuScanRow;
    expect(scanState(row(false))).toBe("unread");
    expect(scanState(row(true))).toBe("clean");
    expect(scanState(row(true, [{ code: "00532" }]))).toBe("faults");
  });
});

it("names the unit of a fault for the lookup of its code", () => {
  const cluster = { ...unit(0x200, "", [dtc("00532", { confirmed: true, failureText: "00532-002" })], 5), response: 0x217, bus: "tp20" };
  expect(unitOf(cluster)).toEqual({ kind: 5, vagAddress: 0x17 });
  expect(unitOf(unit(0x737, "", [], 3))).toEqual({ kind: 3 });
  const [row] = unitFaults([], [cluster]);
  expect(row?.unit).toEqual({ kind: 5, vagAddress: 0x17 });
  expect(row?.fullCode).toBeUndefined();
  const [typed] = unitFaults([], [unit(0x737, "", [dtc("B1234", { confirmed: true, fullCode: "B1234-13", failureText: "circuit open" })], 3)]);
  expect(typed).toMatchObject({ fullCode: "B1234-13", failureText: "circuit open", unit: { kind: 3 } });
});

it("keeps the same five digit number of two units apart", () => {
  const older = (address: number, kind: number) => ({
    ...unit(0x200, "", [dtc("01314", { confirmed: true })], kind),
    response: 0x200 + address,
    bus: "tp20",
  });
  const rows = unitFaults([], [older(0x03, 2), older(0x17, 5)]);
  expect(rows.map((r) => r.unit?.vagAddress)).toEqual([0x03, 0x17]);
  // Any other code means the same in every unit: one entry names both.
  const shared = [unit(0x760, "", [dtc("U0100", { confirmed: true })]), unit(0x737, "", [dtc("U0100", { confirmed: true })])];
  expect(unitFaults([], shared)).toHaveLength(1);
});

it("calls a fault what the lookup says, not the text that came with it", () => {
  const info = (known: boolean) => ({ known, text: "from the lookup" }) as DtcInfo;
  expect(faultText(info(true), { code: "P0420", text: "raw" })).toBe("from the lookup");
  expect(faultText(info(false), { code: "B1234", text: "raw" })).toBe("from the lookup");
  expect(faultText(undefined, { code: "B1234", text: "raw" })).toBe("raw");
  // A number of Volkswagen without its unit: only the unit knew what it means.
  expect(faultText(info(false), { code: "01314", text: "raw" })).toBe("raw");
  expect(faultText(info(false), { code: "01314", text: "raw", unit: { kind: 2, vagAddress: 3 } })).toBe("from the lookup");
});
