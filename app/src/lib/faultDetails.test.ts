import { describe, expect, it } from "vitest";
import type { FaultRow } from "../api";
import { faultCode, faultDetails } from "./faultDetails";

const plain: FaultRow = {
  code: "P2002",
  kind: "stored",
  text: "",
  throttleRelated: false,
  stored: true,
  permanent: false,
  ecu: "",
};

describe("failure type and fault class", () => {
  it("leaves the codes of other cars as they are", () => {
    expect(faultCode(plain)).toBe("P2002");
    expect(faultDetails(plain)).toEqual([]);
  });

  it("names both where the car sends them", () => {
    const fault = {
      ...plain,
      fullCode: "P2002-64",
      failureText: "signal plausibility failure",
      emissionClass: "A",
      emissionText: "Too high.",
    };
    expect(faultCode(fault)).toBe("P2002-64");
    expect(faultDetails(fault).map((d) => d.value)).toEqual(["signal plausibility failure", "A. Too high."]);
  });
});
