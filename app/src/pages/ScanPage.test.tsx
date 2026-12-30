// What the pages say about units whose fault memory could not be read, and
// when the page for control units names TP 2.0 (issues 133 and 137).
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

vi.hoisted(() => {
  vi.stubGlobal("navigator", { userAgent: "Mozilla/5.0 (Windows NT 10.0)", maxTouchPoints: 0, language: "de" });
  vi.stubGlobal("document", { body: null, addEventListener: () => undefined });
});

import type { EcuScanRow } from "../api";
import { speaksTp20 } from "./EcuPage";
import { ScanRows } from "./ScanPage";

const shown = (more: Partial<EcuScanRow>) =>
  renderToStaticMarkup(
    <ScanRows rows={[{ address: 0x15, name: "15 Airbag", present: true, identification: "8N0959655B", faults: [], faultsRead: true, note: "", ...more }]} />,
  );

it("does not call a unit fine whose fault memory was not read", () => {
  const unread = shown({ faultsRead: false, note: "Dienst abgelehnt" });
  expect(unread).toContain("Fehlerspeicher nicht lesbar");
  expect(unread).toContain("Dienst abgelehnt");
  expect(unread).not.toContain("in Ordnung");
  expect(shown({ note: "kein Eintrag" })).toContain("in Ordnung");
});

it("says why a unit is missing", () => {
  const silent = shown({ present: false, faultsRead: false, note: "Steuergerät antwortet nicht" });
  expect(silent).toContain("Steuergerät antwortet nicht");
  expect(silent).not.toContain("nicht verbaut");
});

it("names TP 2.0 for a VW group car of those years only", () => {
  expect(speaksTp20("VAG", 2010)).toBe(true);
  expect(speaksTp20("VAG", 2015)).toBe(false);
  expect(speaksTp20("VAG", 0)).toBe(false);
  expect(speaksTp20("BMW", 2010)).toBe(false);
  expect(speaksTp20(null, 2010)).toBe(false);
});

it("shows the number behind the code of an older VAG unit", () => {
  const fault = { code: "01542", kind: "sporadisch", text: "", throttleRelated: false, stored: false, permanent: false, ecu: "" };
  expect(shown({ faults: [{ ...fault, fullCode: "01542-008" }] })).toContain("01542-008");
  expect(shown({ faults: [fault] })).toContain(">01542<");
});
