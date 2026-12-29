// Recalls of a model generation: the look-up by VIN and the wording the
// vehicle page, the used car check and the PDF share. The data is official
// (RDW, NHTSA) and knows generations and years, never a single car, so every
// text says that only the maker can tell from the VIN.
import { carValue } from "./carAccess";
import { call } from "../api";
import type { VehicleRecall, VehicleRecalls } from "../api";
import { locale, translator } from "../i18n";
import { currentKey, identifyVin, modelKey } from "../lib/vehicleIdentity";
import { findCar } from "./garage";

const tr = translator("caruspex::Recalls");

// The generation a VIN stands for and the year of the car, null when it fits
// none. When it fits several, the model the owner picked: what is known of a
// guess would be that of another car. Without an answer there is none.
export async function generationOfVin(vin: string, modelYear: number): Promise<{ id: number; year: number } | null> {
  if (!vin) return null;
  const saved = carValue("Model", findCar(vin)) ?? "";
  const { generation, choices, year } = await identifyVin(vin, saved);
  if (!generation) return null;
  if (choices.length > 0 && modelKey(generation) !== currentKey(saved)) return null;
  return { id: generation.id, year: modelYear > 0 ? modelYear : year };
}

export async function recallsOfVin(vin: string, modelYear: number): Promise<VehicleRecalls | null> {
  const found = await generationOfVin(vin, modelYear);
  return found && call("vehicle_recalls", { generationId: found.id, year: found.year });
}

// The recalls of the car's own market and those of the other country.
export function byMarket(data: VehicleRecalls): { own: VehicleRecall[]; others: VehicleRecall[] } {
  return {
    own: data.recalls.filter((r) => r.country === data.market),
    others: data.recalls.filter((r) => r.country !== data.market),
  };
}

function day(iso: string): string {
  const [y, m, d] = iso.split("-").map(Number);
  if (!y || !m || !d) return "";
  return new Intl.DateTimeFormat(locale(), { dateStyle: "medium" }).format(new Date(y, m - 1, d));
}

export function recallDate(r: VehicleRecall): string {
  return day(r.date);
}

// "Nicht fahren, sagt die Behörde. Brandgefahr"
export function recallDanger(r: VehicleRecall): string {
  const parts: string[] = [];
  if (r.doNotDrive) parts.push(tr("Die Behörde rät: nicht mehr fahren"));
  if (r.parkOutside) parts.push(tr("Die Behörde rät: im Freien parken"));
  if (r.risk) parts.push(r.risk);
  return parts.join(". ");
}

// `count` with those of the other country: "none" above a list of them would
// contradict it.
export function recallsNotice(count: number): string {
  return count > 0
    ? tr(
        "Oft ist nur ein Teil der Autos betroffen, und bei vielen ist die Arbeit längst erledigt. Gewissheit gibt nur die Abfrage der Fahrgestellnummer beim Hersteller oder in einer Werkstatt der Marke.",
      )
    : tr(
        "Zu dieser Baureihe und diesem Baujahr ist hier kein Rückruf verzeichnet. Das heißt nicht, dass es keinen gibt: Gewissheit gibt nur die Abfrage der Fahrgestellnummer beim Hersteller oder in einer Werkstatt der Marke.",
      );
}

export function recallsSource(fetched: string): string {
  return tr("Quellen: RDW (Niederlande) und NHTSA (USA), Stand %1. Andere Länder können weitere Rückrufe haben.", day(fetched));
}
