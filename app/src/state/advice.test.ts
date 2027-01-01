// The urgency the pages show next to a fault has to be the one "what to do"
// gives it, for every severity and for confirmed and pending faults.
import { describe, expect, it } from "vitest";
import type { AdviceReport } from "../api";
import { whatToDo } from "../api/mock/advice";
import { drivingAdvice, lookupDtc } from "../api/mock/dtc";
import { NO_OBSERVATIONS, faultUrgency, isUnconfirmed, withUnread, withCar } from "./advice";

const CODES = ["P0171", "P0300", "P0420", "P0442", "P0128", "P0217", "P0524", "C0035", "B0001", "U0100", "P1234"];
const KINDS = [
  { stored: true, permanent: false },
  { stored: false, permanent: false },
  { stored: false, permanent: true },
];

describe("a car without a fault", () => {
  const answer = (faultsRead: boolean) =>
    whatToDo({ brand: "", faultsRead, faults: [], milOn: false, readiness: [], findings: [], live: [], ...NO_OBSERVATIONS });

  it("is not all good while a unit kept its fault memory to itself", () => {
    const good = answer(true);
    expect(good.items).toEqual([]);
    expect(withUnread(good, true, "")).toBe(good);
    const told = withUnread(good, true, "Fehlerspeicher nicht lesbar: PCM.");
    expect(told.headline).not.toBe(good.headline);
    expect(told.summary).toBe("Fehlerspeicher nicht lesbar: PCM.");
  });

  it("keeps saying that nothing was read", () => {
    const open = answer(false);
    expect(withUnread(open, false, "Fehlerspeicher nicht lesbar: PCM.")).toBe(open);
  });
});

describe("the urgency of a fault", () => {
  it("is the same on the fault page and in what to do", () => {
    const severities = new Set<number>();
    for (const code of CODES) {
      const { severity } = lookupDtc(code);
      severities.add(severity);
      for (const kind of KINDS) {
        const report = whatToDo({
          brand: "",
          faultsRead: true,
          faults: [{ code, kind: "", stored: kind.stored, pending: !kind.stored && !kind.permanent, ecu: "", text: "" }],
          milOn: null,
          readiness: [],
          findings: [],
          live: [],
          ...NO_OBSERVATIONS,
        });
        expect([code, kind, report.items[0]!.urgency]).toEqual([code, kind, faultUrgency(severity, kind)]);
      }
    }
    // The codes above cover the rule, not one severity only.
    expect(severities.size).toBeGreaterThanOrEqual(3);
    expect(severities).toContain(4);
  });

  it("lists a code once after a health check, which has a finding for each", () => {
    const report = whatToDo({
      brand: "",
      faultsRead: true,
      faults: [{ code: "P0171", kind: "", stored: true, pending: false, ecu: "", text: "" }],
      milOn: null,
      readiness: [],
      findings: [{ id: "fault:P0171", level: 2, title: "P0171", explanation: "" }],
      live: [],
      ...NO_OBSERVATIONS,
    });
    expect(report.items).toHaveLength(1);
  });

  it("does not call a fault of a truck that was active before unconfirmed", () => {
    const before = { stored: false, permanent: false };
    expect(isUnconfirmed({ code: "SPN 1761 FMI 18", ...before })).toBe(false);
    expect(isUnconfirmed({ code: "P0171", ...before })).toBe(true);
  });

  it("does not take the 24 V of a truck for an overcharged battery", () => {
    const live = (volts: number) => ({ live: [{ pid: 0x0c, value: 600 }, { pid: 0x42, value: volts }] });
    const input = { brand: "", faultsRead: true, faults: [], milOn: null, readiness: [], findings: [], ...NO_OBSERVATIONS };
    expect(whatToDo({ ...input, ...live(27.8) }).items).toEqual([]);
    expect(whatToDo({ ...input, ...live(15.9) }).items).toHaveLength(1);
  });

  it("does not call an unread fault memory an empty one", () => {
    const input = {
      brand: "", faults: [], milOn: null, readiness: [], findings: [],
      live: [{ pid: 0x05, value: 90 }], ...NO_OBSERVATIONS,
    };
    expect(whatToDo({ ...input, faultsRead: false }).nothingRead).toBe(true);
    expect(whatToDo({ ...input, faultsRead: true }).headline).not.toBe(whatToDo({ ...input, faultsRead: false }).headline);
  });

  it("puts a confirmed misfire and one seen once on the same step", () => {
    const { severity } = lookupDtc("P0300");
    expect(faultUrgency(severity, KINDS[0]!)).toBe(1);
    expect(faultUrgency(severity, KINDS[1]!)).toBe(1);
  });
});

// The demo backend follows safety_advice() and driving_summary() of the core.
describe("the advice for brakes, steering and airbags", () => {
  const report = (...codes: [string, boolean][]) =>
    whatToDo({
      brand: "",
      faultsRead: true,
      faults: codes.map(([code, stored]) => ({ code, kind: "", stored, pending: !stored, ecu: "", text: "" })),
      milOn: null,
      readiness: [],
      findings: [],
      live: [],
      ...NO_OBSERVATIONS,
    });

  it("never says that driving on is fine", () => {
    for (const code of ["C0044", "C0051", "C0001"]) {
      expect(report(["P0171", true], [code, true]).summary).toMatch(/^Vorsichtig fahren.*nicht weiterfahren\.$/);
    }
    expect(report(["B0001", true]).summary).toContain("Unfall");
    expect(report(["C0051", false]).summary).toMatch(/^Kann warten, solange.*nicht weiterfahren\.$/);
    expect(report(["C0051", false]).items[0]!.why).toMatch(/^Noch nicht bestätigt.*nicht weiterfahren\.$/);
  });

  it("says when to stop with a misfire, after the brakes", () => {
    for (const stored of [true, false]) expect(report(["P0171", true], ["P0300", stored]).summary).toMatch(/^Blinkt die.*bald anhalten/);
    expect(report(["B0001", true], ["P0316", true]).summary).toMatch(/^Blinkt die/);
    expect(report(["P0300", true], ["C0044", true]).summary).toMatch(/nicht weiterfahren\.$/);
  });

  it("leaves the other parts and stop as they are", () => {
    expect(report(["P0171", true]).summary).toMatch(/^Weiterfahren geht/);
    expect(report(["P0524", true], ["C0044", true]).summary).toContain("keine Weiterfahrt");
  });
});

// The demo backend follows driving_advice() of the core.
it("tells when to stop with misfires, and only there", () => {
  const advice = (code: string) => drivingAdvice(code, lookupDtc(code), true);
  for (const code of ["P0300", "P0304", "P0312", "P0316"]) expect(advice(code)).toBe(lookupDtc(code).advice);
  expect(advice("P0300")).toContain("bald anhalten");
  for (const code of ["P0315", "P0171", "P0420"]) expect(advice(code)).toBeNull();
});

describe("a connected car whose faults are not read", () => {
  const nothing = { nothingRead: true, headline: "Noch nichts gelesen", summary: "Verbinden", items: [] } as unknown as AdviceReport;
  it("is not told to connect", () => {
    expect(withCar(nothing, true, true).headline).toBe("Das Auto wird gerade gelesen");
    expect(withCar(nothing, true, false).headline).toBe("Fehlerspeicher noch nicht gelesen");
  });
  it("leaves every other report as it is", () => {
    expect(withCar(nothing, false, false)).toBe(nothing);
    const read = { ...nothing, nothingRead: false };
    expect(withCar(read, true, false)).toBe(read);
  });
});
