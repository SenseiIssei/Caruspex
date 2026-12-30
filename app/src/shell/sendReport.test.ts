// The buttons of the windows with a report: a long one is never cut off
// without a word, and without a mail program the user hears what to do.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { call, toast } = vi.hoisted(() => ({ call: vi.fn((_name: string, _args: { url: string }) => Promise.resolve()), toast: vi.fn() }));
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), call }));
vi.mock("../components/Toast", () => ({ toast }));

import { ISSUE_LIMIT, mailTo, testReportUrl } from "../lib/issue";
import { repairIssueUrl } from "../pages/faults/RepairAnswer";
import { sendReport } from "./sendReport";

const writeText = vi.fn((_: string) => Promise.resolve());
const said = () => toast.mock.calls.map(([text]) => text as string).join("\n");
const opened = () => new URLSearchParams(call.mock.calls[0]![1].url.replace(/^[^?]*/, ""));

beforeEach(() => vi.stubGlobal("navigator", { clipboard: { writeText } }));
afterEach(() => {
  vi.unstubAllGlobals();
  for (const mock of [call, toast, writeText]) mock.mockReset();
});

describe("a long test report on GitHub", () => {
  // A Russian interface reaches the limit with 29 control units.
  const units = Array.from({ length: 40 }, (_, i) => `- Блок управления (${700 + i}): faults read`);
  const text = [...units, "Fault codes: P0171"].join("\n");
  const write = (copied: boolean) => testReportUrl("Test report", {}, text, copied);

  it("is copied whole, and both the page and the user are told", async () => {
    expect(await sendReport("github", write, text)).toBe(true);
    expect(writeText).toHaveBeenCalledExactlyOnceWith(text);
    expect(opened().get("details")).toContain("it is copied already");
    expect(said()).toContain("Bitte füge ihn auf GitHub ein.");
  });

  it("asks for the button when copying fails", async () => {
    writeText.mockRejectedValue(new Error("NotAllowedError"));
    expect(await sendReport("github", write, text)).toBe(true);
    expect(opened().get("details")).toContain('Please press "Copy text"');
    expect(said()).toContain("„Text kopieren“");
  });
});

describe("a mail", () => {
  const write = (copied: boolean) => mailTo("s", "It hangs", copied);

  it("says where the text can go when no program opens without a word", async () => {
    expect(await sendReport("mail", write, "It hangs")).toBe(true);
    expect(writeText).not.toHaveBeenCalled();
    expect(said()).toContain("schick ihn an dev@senseiissei.dev");
  });

  it("copies the text when there is no program, and hides the words of the system", async () => {
    call.mockRejectedValueOnce(new Error("No Activity found to handle Intent { act=android.intent.action.VIEW }"));
    expect(await sendReport("mail", write, "It hangs")).toBe(false);
    expect(writeText).toHaveBeenCalledExactlyOnceWith("It hangs");
    expect(said()).toContain("Der Bericht ist kopiert, schick ihn bitte an dev@senseiissei.dev.");
    expect(said()).not.toContain("Intent");
  });

  it("does not claim a copy that failed", async () => {
    call.mockRejectedValueOnce(new Error("No Activity"));
    writeText.mockRejectedValue(new Error("NotAllowedError"));
    await sendReport("mail", write, "It hangs");
    expect(said()).not.toContain("ist kopiert");
    expect(said()).toContain("dev@senseiissei.dev");
  });
});

it("the answer after a repair always fits into an address", () => {
  const report = JSON.stringify({ format: "caruspex-report", version: 2, kind: "repair", app: "0.39.0", system: "windows 10.0.26300 x86_64", language: "ja", words: "点".repeat(300), brand: "Volkswagen", model: "Volkswagen Golf VIII", vin: "WVWZZZ1KZ6", year: 2021, details: ["code: P0171", "part: intake-manifold-gasket", "holds: yes"] }, null, 2);
  expect(repairIssueUrl({ code: "P0171", part: "intake-manifold-gasket" } as never, report).length).toBeLessThanOrEqual(ISSUE_LIMIT);
});
