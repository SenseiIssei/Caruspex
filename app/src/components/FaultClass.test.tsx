import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { FaultRow } from "../api";
import { FaultClass, faultCode } from "./FaultClass";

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
    expect(renderToStaticMarkup(<FaultClass fault={plain} />)).toBe("");
  });

  it("shows both where the car sends them", () => {
    const fault = {
      ...plain,
      fullCode: "P2002-64",
      failureText: "signal plausibility failure",
      emissionClass: "Fault class A",
      emissionText: "Too high.",
    };
    expect(faultCode(fault)).toBe("P2002-64");
    const html = renderToStaticMarkup(<FaultClass fault={fault} />);
    expect(html).toContain("signal plausibility failure");
    expect(html).toContain("Fault class A: Too high.");
  });
});
