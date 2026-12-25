// The urgency the pages show next to a fault has to be the one "what to do"
// gives it, for every severity and for confirmed and pending faults.
import { describe, expect, it } from "vitest";
import { whatToDo } from "../api/mock/advice";
import { lookupDtc } from "../api/mock/dtc";
import { NO_OBSERVATIONS, faultUrgency } from "./advice";

const CODES = ["P0171", "P0300", "P0420", "P0442", "P0128", "P0217", "P0524", "C0035", "B0001", "U0100", "P1234"];
const KINDS = [
  { stored: true, permanent: false },
  { stored: false, permanent: false },
  { stored: false, permanent: true },
];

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

  it("leaves the other parts and stop as they are", () => {
    expect(report(["P0171", true]).summary).toMatch(/^Weiterfahren geht/);
    expect(report(["P0524", true], ["C0044", true]).summary).toContain("keine Weiterfahrt");
  });
});
