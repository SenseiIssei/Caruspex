// A test report reaches GitHub on a computer through the form and on a phone,
// where the GitHub app knows no forms, through title and body.
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("./platform", async (original) => ({ ...(await original<typeof import("./platform")>()), isMobileApp: true }));
const { call } = vi.hoisted(() => ({ call: vi.fn(() => Promise.resolve()) }));
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), call }));

import type { KklTestReport } from "../api";
import { issueText, issueUrl } from "../pages/KklFirstTestPage";
import form from "../../../.github/ISSUE_TEMPLATE/test-report.yml?raw";
import { fitting, FORM_HEADINGS, ISSUE_LIMIT, mailTo, openIssue, testReportUrl } from "./issue";

const parts = (url: string) => new URL(url).searchParams;
const fields = { car: "VW Golf", adapter: "ELM327 v1.5", system: "1 on android" };

describe("a test report on a phone", () => {
  it("uses only title and body, which the GitHub app takes over", () => {
    const query = parts(testReportUrl("Test report: VW Golf", fields, "Readiness tests: 2", true, true).url);
    expect([...query.keys()]).toEqual(["title", "body"]);
    expect(query.get("body")).toBe(
      "### Car\n\nVW Golf\n\n### Year\n\n(please fill in)\n\n### Adapter or interface\n\n(please fill in)\n\n### Adapter model\n\nELM327 v1.5\n\n" +
        "### Caruspex version and system\n\n1 on android\n\n### What did not work, or anything else\n\nReadiness tests: 2",
    );
  });

  it("has the headings of the form", () => {
    const lines = form.split(/\r?\n/);
    for (const [id, heading] of Object.entries({ ...FORM_HEADINGS, details: "What did not work, or anything else" })) {
      const at = lines.indexOf(`    id: ${id}`);
      expect(lines.slice(at, at + 3), id).toContain(`      label: ${heading}`);
    }
  });

  it("still fills in the form on a computer", () => {
    const query = parts(testReportUrl("Test report: VW Golf", fields, "a", true, false).url);
    expect(Object.fromEntries(query)).toEqual({ template: "test-report.yml", title: "Test report: VW Golf", ...fields, details: "a" });
  });
});

describe("the address", () => {
  it("stays short enough for GitHub, in any script", () => {
    const long = Array<string>(300).fill("Блок управления: нет ответа").join("\n");
    for (const phone of [true, false]) {
      const { url, whole } = testReportUrl("Test report", fields, long, true, phone);
      expect(whole).toBe(false);
      expect(url.length).toBeLessThanOrEqual(ISSUE_LIMIT);
      // As the sign-in page of GitHub passes it on.
      expect(encodeURIComponent(url).length).toBeLessThan(7600);
      expect(() => decodeURIComponent(url)).not.toThrow();
    }
  });

  it("holds a long test of a KKL cable too", () => {
    const step = { id: "unit-1", title: "Türsteuergerät", state: "ok", summary: "gefunden, größer", lines: ["Prüfgröße für Überdruck"], log: [] };
    const report = {
      kind: "car", version: "1", platform: "android", steps: Array(80).fill(step), wakes: [], verdict: { kind: "ok", headline: "", warnings: [] },
      cable: { description: "FT232", familyName: "FTDI", latencyMs: null },
    } as unknown as KklTestReport;
    const { url, whole } = issueUrl(report, "a2-14", issueText(report, ""));
    expect(whole).toBe(false);
    expect(url.length).toBeLessThanOrEqual(ISSUE_LIMIT);
    expect(parts(url).get("body")).toMatch(/^### Car\n\nAudi A2 \(8Z\)[^]*\[OK\] Türsteuergerät[^]*\n\[Cut off\] \[Please paste the report here, it is copied already\]\n$/);
  });

  it("is cut at a line and says so", () => {
    expect(fitting("one\ntwo", 100, "...")).toBe("one\ntwo");
    expect(fitting(`one, two, three\n${"x".repeat(100)}`, 40, "...")).toBe("one, two, three\n...");
  });

  it("keeps the start of one long sentence, in any script", () => {
    for (const c of ["x", "点", "🚗", "Ы"]) {
      const { url } = testReportUrl("Test report", fields, `What did not work or was wrong:\n${c.repeat(3000)}\nmore`, true, true);
      expect(url.length, c).toBeLessThanOrEqual(ISSUE_LIMIT);
      expect(parts(url).get("body"), c).toContain(`wrong:\n${c.repeat(100)}`);
    }
  });
});

describe("opening it", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    call.mockClear();
  });
  const { url } = testReportUrl("Test report", fields, "It works & more", true, true);

  it("copies the text first", async () => {
    const steps: string[] = [];
    vi.stubGlobal("navigator", { clipboard: { writeText: (text: string) => Promise.resolve(steps.push(text)) } });
    call.mockImplementationOnce(() => Promise.resolve(steps.push("open")) as never);
    await openIssue(url);
    expect(steps).toEqual([parts(url).get("body"), "open"]);
    expect(steps[0]).toContain("It works & more");
  });

  it("goes on without a clipboard", async () => {
    vi.stubGlobal("navigator", {});
    await openIssue(url);
    expect(call).toHaveBeenCalledWith("open_url", { url });
  });
});

describe("a mail", () => {
  it("holds a short text and asks for a long one", () => {
    expect(parts(mailTo("s", "a\nb", true, 1900).url).get("body")).toBe("a\r\nb");
    const long = mailTo("s", "Проверка ".repeat(100), true, 1900);
    expect(long.whole).toBe(false);
    expect(parts(long.url).get("body")).toContain("paste the report here");
  });
});
