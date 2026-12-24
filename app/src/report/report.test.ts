// What the inspection report says about control units.
import { expect, it } from "vitest";
import type { UdsEcuRow } from "../api";
import { collectReportExtras, collectReportState, reportHtml } from "./report";

const unit = (name: string, dtcsRead: boolean): UdsEcuRow => ({
  request: 0x713, response: 0x77d, extended29: false, kind: 2, name, present: true, dtcsRead,
  partNumber: "", softwareVersion: "", hardwareVersion: "", systemName: "", serial: "", dtcs: [], note: "",
});

it("does not call a fault memory empty that could not be read", async () => {
  const extras = { ...collectReportExtras(), ecus: [unit("ABS", true), unit("Airbag", false)] };
  const html = reportHtml(await collectReportState(), extras);
  const row = (name: string) => html.split("<tr>").find((r) => r.startsWith(`<td>${name}</td>`))?.split("</tr>")[0];
  expect(row("ABS")).toContain("keine");
  expect(row("Airbag")).toContain("Fehler nicht lesbar");
  expect(row("Airbag")).not.toContain("keine");
});
