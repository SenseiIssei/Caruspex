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

export const isCarSettingKey = (key: number): boolean => key >= CAR_KEY_BASE && key < CAR_KEY_BASE + 3;

export function carSettingRows(): CarSettingRow[] {
  return [
    { key: CAR_KEY_BASE, setting: "TankCapacity", name: t("caruspex::GaragePage", "Tankgröße"), unit: "l" },
    { key: CAR_KEY_BASE + 1, setting: "FuelType", name: t("caruspex::Lifetime", "Kraftstoff"), unit: "" },
    { key: CAR_KEY_BASE + 2, setting: "Displacement", name: t("caruspex::Usability", "Hubraum"), unit: "l" },
  ];
}

// Boards keep a tile by its reference; these keys never change.
export const carSettingRef = (key: number): string => `pid:${key}`;

export function carSettingBoardValues(): BoardValue[] {
  const group = t("caruspex::BoardPage", "Einstellungen des Autos");
  return carSettingRows().map((r) => ({ ref: carSettingRef(r.key), key: r.key, name: r.name, unit: r.unit, group }));
}
