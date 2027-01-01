// The issue of the KKL test is public: no VIN and no immobiliser id in it.
import { describe, expect, it } from "vitest";
import type { KklTestReport } from "../api";
import { maskPrivate, shortVin } from "../lib/vin";
import { issueText, issueUrl } from "./KklFirstTestPage";

describe("what goes to GitHub or into the QR code", () => {
  it("keeps maker, model and year of a VIN, in any spelling", () => {
    for (const [text, masked] of [
      ["WAUZZZ8Z01N000417", "WAUZZZ8Z01*******"],
      ["vin wauzzz8z01n000417.", "vin wauzzz8z01*******."],
      ["xWAUZZZ8Z01N000417", "xWAUZZZ8Z0********"],
      ["AUZ7Z0A0000417", "AUZ7Z0A*******"],
      ["8Z0920900F  KOMBI", "8Z0920900F  KOMBI"],
      ["SearchingForTheCar", "SearchingForTheCar"],
      ["9f86d081884c7d6592ad1234cafe0815", "9f86d081884c7d6592ad1234cafe0815"],
      // The workshop code behind the coding, in both lengths of the block.
      ["Coding 07008 [00 36 C0 18 BF]", "Coding 07008 [00 36 C0 ** **]"],
      ["Codierung 00031 [00 3E 04 D4]", "Codierung 00031 [00 3E ** **]"],
      ["[01 02 03 04 05]", "[01 02 03 04 05]"],
    ] as const) {
      expect(maskPrivate(text)).toBe(masked);
    }
    expect(shortVin("WAUZZZ8Z01N000417")).toBe("WAUZZZ8Z01*******");
    expect(shortVin("NHP10-1234567")).toBe("NHP10-*******");
    expect(shortVin("1184027")).toBe("*******");
    expect(shortVin("")).toBe("");
  });

  it("writes no VIN and no workshop code into the issue", () => {
    const report = {
      kind: "car",
      version: "0.0.0",
      platform: "test",
      cable: { description: "KKL", familyName: "FTDI", latencyMs: 1 },
      verdict: { kind: "ok", headline: "It works", advice: "", warnings: ["WAUZZZ8Z01N000417 seen"] },
      steps: [{ id: "unit-17", title: "17", state: "ok", summary: "WAUZZZ8Z01N000417", lines: ["WAUZZZ8Z01N000417", "Coding 07008 [00 36 C0 18 BF]"], log: [] }],
      wakes: [],
    } as unknown as KklTestReport;
    const url = decodeURIComponent(issueUrl(report, "a2-14", issueText(report, "")).url);
    expect(url).not.toContain("000417");
    expect(url).not.toContain("18 BF");
    expect(url).toContain("vin=WAUZZZ8Z01&");
  });
});
