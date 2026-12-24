// What the inspection report says about control units.
import { expect, it } from "vitest";
import type { UdsEcuRow, UsedCarRow, VehicleRecall } from "../api";
import { collectReportExtras, collectReportState, reportHtml, usedCarHtml } from "./report";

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

it("does not say that there is no recall when another country has some", () => {
  const row = { headline: "", summary: "", vin: "", papersVin: "", vehicle: "", items: [], questions: [], notChecked: [], mileage: [] } as unknown as UsedCarRow;
  const abroad = { country: "US", number: "20V001", part: "Airbag" } as VehicleRecall;
  const html = (recalls: VehicleRecall[]) => usedCarHtml(row, new Date(0), { recalls: { recalls, market: "NL", day: "2026-12-01" }, defects: null });
  expect(html([])).toContain("kein Rückruf verzeichnet");
  expect(html([abroad])).not.toContain("kein Rückruf verzeichnet");
  expect(html([abroad])).toContain("1 weitere zeigt Caruspex");
});
