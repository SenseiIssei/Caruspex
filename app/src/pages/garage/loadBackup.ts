// Loading a Garage backup: asks before replacing single values or items of a car
// that is already in the Garage, and tells which values the backup did not give.
import { createElement, type ReactNode } from "react";
import { call } from "../../api";
import { confirm } from "../../components/Modal";
import { toast } from "../../components/Toast";
import { locale, t, tn } from "../../i18n";
import { shownUnit, toShown } from "../../lib/units";
import type { CarValueName } from "../../state/carAccess";
import { garageStore, MAX_BOARDS } from "../../state/garage";
import type { GarageRecordChange, GarageRecordNotice, GarageRecordValue } from "../../state/garageBackup";
import { cancelText } from "./shared";

const G = "caruspex::GaragePage";

function fieldName(field: CarValueName): string {
  switch (field) {
    case "TankCapacity":
      return t("caruspex::GaragePage", "Tankgröße");
    case "TankSizeSource":
      return t("caruspex::BoardPage", "Herkunft der Tankgröße");
    case "FuelEmptyReading":
      return t("caruspex::GaragePage", "Tankanzeige bei leer");
    case "FuelGaugeStopsAt":
      return t("caruspex::GaragePage", "Die Anzeige bleibt stehen bei … %");
    case "FuelReliableFrom":
      return t("caruspex::GaragePage", "Zuverlässig ab … %");
    case "FuelReserveBelowEmpty":
      return t("caruspex::GaragePage", "Reserve unter leer");
    case "FuelType":
      return t("caruspex::Lifetime", "Kraftstoff");
    case "Displacement":
      return t("caruspex::Usability", "Hubraum");
    case "Name":
      return t("caruspex::GaragePage", "Name");
    case "Description":
      return t("caruspex::GaragePage", "Beschreibung");
    case "Note":
      return t("caruspex::GaragePage", "Notiz");
    case "Model":
      return t("caruspex::Usability", "Modell");
    case "BodyStyle":
      return t("caruspex::XrayPage", "Karosserie");
    case "XrayModel":
      return t("caruspex::BoardPage", "Eigenes 3D-Modell");
    case "FuelSource":
      return t("caruspex::BoardPage", "Quelle des Tankstands");
    case "Boards":
      return t("caruspex::BoardPage", "Anzeigetafeln");
    case "LookupTables":
      return t("caruspex::BoardPage", "Nachschlagetabellen");
    case "OwnValues":
      return t("caruspex::BoardPage", "Auswahl der Werte");
    default:
      return field;
  }
}

function shownValue(field: CarValueName, value: GarageRecordValue): string {
  if (value === undefined) return t("caruspex::GaragePage", "nicht angegeben");
  const number = (n: number) => new Intl.NumberFormat(locale(), { maximumFractionDigits: 20 }).format(n);
  if (field === "TankSizeSource") {
    if (value === "user") return t(G, "selbst eingetragen");
    if (value === "derived") return t("caruspex::GaragePage", "Aus Litern und Prozent geschätzt");
  }
  if (field === "FuelType") {
    if (value === 1) return t("caruspex::TripPage", "Benzin");
    if (value === 2) return t("caruspex::TripPage", "Diesel");
  }
  if (typeof value === "number" && (field === "FuelEmptyReading" || field === "FuelGaugeStopsAt" || field === "FuelReliableFrom")) return number(value) + " %";
  if (typeof value === "number" && (field === "TankCapacity" || field === "FuelReserveBelowEmpty")) return number(toShown(value, "l")) + " " + shownUnit("l");
  if (typeof value === "number" && field === "Displacement") return number(value) + " l";
  return String(value);
}

function changeText(c: GarageRecordChange): string {
  const item = c.item === undefined ? "" : " \"" + c.item + "\"";
  return c.carName + ": " + fieldName(c.field) + item + ": " + shownValue(c.field, c.before) + " \u2192 " + shownValue(c.field, c.after);
}

function noticeText(n: GarageRecordNotice): string {
  const field = fieldName(n.field);
  if (n.reason === "full") {
    return t(G, "%1: Ein Auto hat höchstens %2 Anzeigetafeln. Nicht übernommen: %3", n.carName, MAX_BOARDS, (n.items ?? []).join(", "));
  }
  if (n.result === "kept") {
    return n.reason === "missing"
      ? t(G, "%1: %2 fehlt in der Sicherung. Der bisherige Wert bleibt erhalten.", n.carName, field)
      : t(G, "%1: %2 ist in der Sicherung ungültig. Der bisherige Wert bleibt erhalten.", n.carName, field);
  }
  if (n.result === "cleared") {
    return n.reason === "missing"
      ? t(G, "%1: %2 fehlt in der Sicherung. Die wiederhergestellte Tankgröße hat keine angegebene Herkunft.", n.carName, field)
      : t(G, "%1: %2 ist in der Sicherung ungültig. Die wiederhergestellte Tankgröße hat keine angegebene Herkunft.", n.carName, field);
  }
  return t(G, "%1: %2 ist in der Sicherung ungültig und wurde nicht übernommen.", n.carName, field);
}

function dialogText(intro: string, lines: string[], end?: string): ReactNode {
  return createElement(
    "div",
    null,
    createElement("p", null, intro),
    createElement(
      "ul",
      null,
      lines.map((line, i) => createElement("li", { key: i }, line)),
    ),
    end ? createElement("p", null, end) : null,
  );
}

export async function loadGarageBackup(text: string): Promise<void> {
  // Without the file nobody can say what the backup would replace.
  if (garageStore.get().locked) throw new Error(t(G, "Die gespeicherte Garage lässt sich gerade nicht öffnen"));
  const { GarageImportChanged, importGarageWithReport, previewGarageImport } = await import("../../state/garageBackup");
  let preview = previewGarageImport(text);
  for (;;) {
    // One value of a wrong kind, and the garage could not be saved any more.
    await call("garage_check", { cars: preview.cars ?? [] });
    let approved: GarageRecordChange[] = [];
    if (preview.changes.length > 0) {
      const ok = await confirm({
        title: t(G, "Werte der Autos wiederherstellen?"),
        text: dialogText(
          t(G, "Die Sicherung ersetzt diese Werte der Autos in der Garage:"),
          preview.changes.map(changeText),
          t(G, "Abbrechen lädt nichts aus dieser Sicherung."),
        ),
        confirm: t(G, "Werte ersetzen"),
        cancel: cancelText(),
      });
      if (!ok) return;
      approved = preview.changes;
    }
    let loaded: ReturnType<typeof importGarageWithReport>;
    try {
      loaded = importGarageWithReport(text, approved);
    } catch (error) {
      if (!(error instanceof GarageImportChanged)) throw error;
      // The Garage changed while the question was open: ask about the values now.
      preview = previewGarageImport(text);
      continue;
    }
    toast(
      approved.length > 0
        ? t(G, "Die Sicherung wurde geladen, die bestätigten Werte wurden ersetzt.")
        : tn(G, "%n Auto(s) übernommen, nichts wurde gelöscht.", loaded.count),
      "success",
    );
    const notices = loaded.report.notices;
    if (notices.length > 0) {
      await confirm({
        title: t(G, "Nicht alle Werte der Autos kamen aus der Sicherung"),
        text: dialogText(t(G, "Die Sicherung wurde geladen. Diese Werte waren darin nicht verwendbar:"), notices.map(noticeText)),
        confirm: t("caruspex::DeleteData", "Verstanden"),
        icon: "alert",
      });
    }
    return;
  }
}
