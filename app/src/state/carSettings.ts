// The settings of the car in the garage, shown as live values and read by
// equations as car{TankCapacity}, car{FuelType} and car{Displacement}. The
// keys are those of CarSetting in crates/caruspex-record (CAR_KEY_BASE).
import { t } from "../i18n";
import type { BoardValue } from "../pages/board/values";

export const CAR_KEY_BASE = 0x70000000;

export interface CarSettingRow {
  key: number;
  // The name inside car{...}.
  setting: string;
  name: string;
  unit: string;
}

export const isCarSettingKey = (key: number): boolean => key >= CAR_KEY_BASE && key < CAR_KEY_BASE + 17;

export function carSettingRows(): CarSettingRow[] {
  return [
    { key: CAR_KEY_BASE, setting: "TankCapacity", name: t("caruspex::GaragePage", "Tankgröße"), unit: "l" },
    { key: CAR_KEY_BASE + 1, setting: "FuelType", name: t("caruspex::Lifetime", "Kraftstoff"), unit: "" },
    { key: CAR_KEY_BASE + 2, setting: "Displacement", name: t("caruspex::Usability", "Hubraum"), unit: "l" },
    { key: CAR_KEY_BASE + 3, setting: "FuelLogConsumption", name: t("caruspex::GaragePage", "Verbrauch laut Tankbuch"), unit: "l/100 km" },
    { key: CAR_KEY_BASE + 4, setting: "TankSizeSource", name: t("caruspex::BoardPage", "Herkunft der Tankgröße"), unit: "" },
    { key: CAR_KEY_BASE + 5, setting: "Name", name: t("caruspex::GaragePage", "Name"), unit: "" },
    { key: CAR_KEY_BASE + 6, setting: "Description", name: t("caruspex::GaragePage", "Beschreibung"), unit: "" },
    { key: CAR_KEY_BASE + 7, setting: "Note", name: t("caruspex::GaragePage", "Notiz"), unit: "" },
    { key: CAR_KEY_BASE + 8, setting: "Model", name: t("caruspex::Usability", "Modell"), unit: "" },
    { key: CAR_KEY_BASE + 9, setting: "BodyStyle", name: t("caruspex::XrayPage", "Karosserie"), unit: "" },
    { key: CAR_KEY_BASE + 10, setting: "FuelSource", name: t("caruspex::BoardPage", "Quelle des Tankstands"), unit: "" },
    { key: CAR_KEY_BASE + 11, setting: "ConnectionProtocol", name: t("caruspex::BmwPage", "Protokoll"), unit: "" },
    { key: CAR_KEY_BASE + 12, setting: "LookupTables", name: t("caruspex::BoardPage", "Nachschlagetabellen"), unit: "" },
    { key: CAR_KEY_BASE + 13, setting: "Boards", name: t("caruspex::BoardPage", "Anzeigetafeln"), unit: "" },
    { key: CAR_KEY_BASE + 14, setting: "OwnValues", name: t("caruspex::BoardPage", "Auswahl der Werte"), unit: "" },
    { key: CAR_KEY_BASE + 15, setting: "DedicatedAdapters", name: t("caruspex::GaragePage", "Feste Adapter"), unit: "" },
    { key: CAR_KEY_BASE + 16, setting: "XrayModel", name: t("caruspex::BoardPage", "Eigenes 3D-Modell"), unit: "" },
  ];
}

// Boards keep a tile by its reference; these keys never change.
export const carSettingRef = (key: number): string => `pid:${key}`;

export function carSettingBoardValues(): BoardValue[] {
  const group = t("caruspex::BoardPage", "Einstellungen des Autos");
  return carSettingRows().map((r) => ({ ref: carSettingRef(r.key), key: r.key, name: r.name, unit: r.unit, group }));
}
