// The search over all control units, as the pages start it.
import { call } from "../api";
import { carValue } from "./carAccess";
import { findCar } from "./garage";
import { knownUnits } from "./scans";
import { session } from "./session";

// The address list of the brand the car turns out to be, for a search before
// the brand is known here.
export const AUTO_FAMILY = "auto";

// Starts the search over all control units, with what this car had before.
export function searchUnits(family: string, full = false): Promise<void> {
  const { carId, vin } = session.get();
  const known = full ? [] : knownUnits(carValue("Scans", findCar(carId || vin)) ?? []);
  return call("scan_uds", { family, known, full });
}
