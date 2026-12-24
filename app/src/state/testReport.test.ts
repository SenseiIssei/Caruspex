// The test report: what is in it, what is not, and that it fits into the
// addresses it is handed over with.
import { beforeAll, describe, expect, it } from "vitest";
import { call } from "../api";
import type { FaultRow, UdsEcuRow } from "../api";
import { readAllStore } from "./readAll";
import { session, type SessionState } from "./session";
import { adapterKind, fitting, mailUrl, makeTestReport, reportText, testRun, type Answers } from "./testReport";
import form from "../../../.github/ISSUE_TEMPLATE/test-report.yml?raw";

const VIN = "WVWZZZ1KZ6W123456";
const NOTHING: Answers = { car: "", lamp: "", codes: false, words: "" };

const unit: UdsEcuRow = {
  request: 0x713, response: 0x77d, extended29: false, kind: 2, name: "ABS", present: true, dtcsRead: false,
  partNumber: "1K0907379", softwareVersion: "0101", hardwareVersion: "", systemName: "", serial: "SN8839921", dtcs: [], note: "",
};
const fault: FaultRow = { code: "P0171", kind: "", text: "", throttleRelated: false, stored: true, permanent: false, ecu: "" };

function state(part: Partial<SessionState> = {}): SessionState {
  return {
    ...session.get(),
    connected: true,
    vin: VIN,
    adapter: "ELM327 v1.5",
    protocol: "ISO 15765-4",
    route: { kind: "ble", device: "AA:BB:CC:DD:EE:FF", name: "My dongle" },
    haveFaults: true,
    faults: [fault],
    status: { valid: true, mil: false, faultCount: 1, monitorNames: ["a", "b"], monitorReady: [true, false] },
    udsEcus: [unit],
    ...part,
  };
}

const read = { ...readAllStore.get(), steps: { car: "done", faults: "done", units: "stopped" } as const, seconds: { car: 2, faults: 3, units: 41 } };
const make = (s: SessionState, answers: Partial<Answers> = {}) => {
  session.set(s);
  return makeTestReport(testRun(s, read), { ...NOTHING, ...answers });
};

beforeAll(async () => {
  await call("list_serial_ports").catch(() => undefined);
});

describe("the test report", () => {
  it("says what was read and how long it took", async () => {
    const { text } = await make(state());
    expect(text).toContain("Every control unit: stopped, 41 s");
    expect(text).toContain("- ABS (713): faults not readable");
    expect(text).toContain("Readiness tests: 2, open: 1");
    expect(text).toContain("Car: not recognised");
  });

  it("holds nothing that names the car or the adapter", async () => {
    const { text, form } = await make(state());
    for (const secret of [VIN, VIN.slice(-6), "AA:BB", "My dongle", unit.serial, unit.partNumber]) {
      expect(text).not.toContain(secret);
      expect(decodeURIComponent(form)).not.toContain(secret);
    }
  });

  it("has the fault codes and answers only when they are given", async () => {
    const without = await make(state());
    expect(without.text).not.toContain("P0171");
    expect(without.text).not.toContain("Engine light");
    const { text } = await make(state(), { codes: true, lamp: "no", car: "yes", words: "The odometer was wrong" });
    expect(text).toContain("Fault codes: P0171");
    expect(text).toContain("Engine light off, as in the car: no");
    expect(text).toContain("The right car: yes");
    expect(text).toContain("The odometer was wrong");
  });

  it("does not ask about a light the car said nothing about", () => {
    expect(testRun(state({ status: null }), read).lamp).toBeNull();
  });
});

describe("the way it is handed over", () => {
  it("names only adapters the form knows", () => {
    const can = (device: string) => adapterKind({ kind: "can", device }, "", "");
    const kinds = [
      adapterKind({ kind: "serial", device: "COM3" }, "STN2232 v5", ""),
      adapterKind({ kind: "ble", device: "" }, "ELM327 v1.5", ""),
      adapterKind({ kind: "tcp", device: "" }, "ELM327 v1.5", ""),
      adapterKind({ kind: "enet", device: "" }, "", "BMW"),
      adapterKind({ kind: "enet", device: "" }, "", "Volvo"),
      ...["j2534:C:\\x.dll@500000", "slcan:COM5", "socketcan:can0", "pcan:USB1", "kvaser:0", "gsusb:1", "stick:COM5", "net:192.168.4.1:23"].map(can),
    ];
    const choices = form.split(/\r?\n/);
    for (const kind of kinds) expect(choices).toContain(`        - ${kind}`);
    // A cable or Bluetooth: the user knows.
    expect(adapterKind({ kind: "serial", device: "COM3" }, "ELM327 v1.5", "")).toBe("");
  });

  it("stays short enough for GitHub, in any script", async () => {
    const units = Array.from({ length: 90 }, (_, i) => ({ ...unit, request: 0x700 + i, name: "Блок управления" }));
    const { text, form } = await make(state({ udsEcus: units }), { words: "Не читает ".repeat(50) });
    expect(form.length).toBeLessThan(7100);
    expect(() => decodeURIComponent(form)).not.toThrow();
    expect(text).toContain("(759)");
  });

  it("cuts at a line and says so", () => {
    expect(fitting("one\ntwo", 100)).toBe("one\ntwo");
    expect(fitting(`one\n${"x".repeat(100)}`, 50)).toBe("one\n...");
  });

  it("puts a short report into the mail and leaves a long one out", () => {
    const report = { app: "1", system: "windows", model: "VW Golf" };
    const short = mailUrl(reportText(report));
    expect(short.whole).toBe(true);
    expect(decodeURIComponent(short.url)).toContain("subject=Test report: VW Golf");
    const long = mailUrl(reportText({ ...report, details: Array<string>(200).fill("a control unit") }));
    expect(long.whole).toBe(false);
    expect(long.url).not.toContain("body=");
  });
});
