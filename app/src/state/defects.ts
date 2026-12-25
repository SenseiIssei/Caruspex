// Defects found at the British roadworthiness test, by age and mileage: the
// look-up by VIN and the wording the vehicle page, the used car check and the
// PDF share. The numbers are about other cars of the generation, never about
// one car, and every place that shows them says so.
import { call } from "../api";
import type { DefectBand, VehicleDefects } from "../api";
import { locale, localeNumber, translator } from "../i18n";
import { shownUnit, toShown } from "../lib/units";
import { generationOfVin } from "./recalls";

const tr = translator("caruspex::Defects");

// The sentence the licence asks for, word for word, so it is not translated.
export const DEFECTS_LICENCE = "Contains public sector information licensed under the Open Government Licence v3.0.";
export const DEFECTS_LICENCE_URL = "https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/";

export interface DefectsOfCar {
  data: VehicleDefects;
  // Year the car was built, 0 when not known.
  year: number;
}

// The numbers of the car a VIN stands for, null when it fits no generation.
export async function defectsOfVin(vin: string, modelYear: number): Promise<DefectsOfCar | null> {
  const found = await generationOfVin(vin, modelYear);
  if (!found) return null;
  return { data: await call("vehicle_defects", { generationId: found.id }), year: found.year };
}

// The band a car of that year is in today, else the nearest one there is.
export function bandOfYear(bands: DefectBand[], year: number, today = new Date().getFullYear()): DefectBand | null {
  const ages = bands.filter((b) => !b.mileage);
  const age = today - year;
  const away = (b: DefectBand) => (age < b.from ? b.from - age : b.end !== null && age >= b.end ? age - b.end + 1 : 0);
  return ages.reduce<DefectBand | null>((best, b) => (best === null || away(b) < away(best) ? b : best), null);
}

// The bands are counted in kilometres. In miles their ends are rounded to
// thousands: 31,000 instead of 31,069.
function mileage(thousands: number): string {
  return localeNumber(Math.round(toShown(thousands, "km")) * 1000);
}

// "5 bis 6 Jahre", "50.000 bis 100.000 km", "über 250.000 km"
export function bandName(b: DefectBand): string {
  if (!b.mileage) return tr("%1 bis %2 Jahre", b.from, (b.end ?? b.from + 1) - 1);
  if (b.end === null) return tr("über %1", `${mileage(b.from)} ${shownUnit("km")}`);
  return tr("%1 bis %2", mileage(b.from), `${mileage(b.end)} ${shownUnit("km")}`);
}

// One decimal below ten percent: 1.4 and 2.4 are far apart, 31.4 and 32.4 are not.
export function percent(value: number): string {
  const digits = value < 9.95 ? 1 : 0;
  return new Intl.NumberFormat(locale(), { style: "percent", minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value / 100);
}

export function averageText(value: number): string {
  return tr("alle Autos: %1", percent(value));
}

export function defectsNotice(year: string): string {
  return tr(
    "So oft fanden Prüfer bei der Hauptuntersuchung in Großbritannien im Jahr %1 Mängel an Autos dieser Baureihe. Das ist eine Statistik über andere Autos und sagt nichts über den Zustand dieses Autos.",
    year,
  );
}

export function failedText(b: DefectBand): string {
  const own = percent(b.failed);
  const all = percent(b.failedAverage);
  return b.mileage
    ? tr("Beim ersten Anlauf durchgefallen: %1. Bei allen Autos mit diesem Kilometerstand: %2.", own, all)
    : tr("Beim ersten Anlauf durchgefallen: %1. Bei allen Autos dieses Alters: %2.", own, all);
}

export function defectsLimits(b: DefectBand): string {
  return tr(
    "Gezählt sind %1 Prüfungen und nur Mängel, mit denen ein Auto durchfällt. In anderen Ländern können wegen Wetter, Streusalz und Straßen andere Mängel häufiger sein.",
    localeNumber(b.tests),
  );
}

export function defectsSource(year: string): string {
  return tr("Quelle: DVSA, Prüfbehörde in Großbritannien, Prüfungen aus %1.", year);
}
