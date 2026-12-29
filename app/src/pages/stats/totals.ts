// Fuel and distance of the running measurement, added up reading by reading.
// The fuel comes from the same sources in the same order as in the trip
// computer (crates/caruspex-analysis/src/trip_computer.rs): the fuel rate the
// engine names, else the air mass. Diesels run with a lot of excess air, so
// there the air mass gives far too much.
import type { FuelType } from "../../api";
import { areaBetween, measuredBetween } from "../../lib/readingTime";

const SPEED = 0x0d;
const AIR_MASS = 0x10;
const FUEL_RATE = 0x5e;

// So long after the last fuel rate the air mass is not counted.
const RATE_HOLDS_MS = 5000;

// Air-fuel ratio and density: petrol 14.7 to 1 and 745 grams per litre,
// diesel 14.5 to 1 and 832 grams per litre.
const fuelFactors = (fuel: FuelType) => (fuel === 2 ? { ratio: 14.5, density: 832 } : { ratio: 14.7, density: 745 });

interface Last {
  value: number;
  ms: number;
}

export class Totals {
  distanceKm = 0;
  // Time with readings, without the pauses.
  measuredMs = 0;
  // Of that the time the fuel was added up over.
  private fuelMs = 0;
  private latestMs = -1;
  // Kept as air, so a change of the fuel counts for the whole measurement.
  private airGrams = 0;
  private ratedLitres = 0;
  private sawFuel = false;
  private readonly last = new Map<number, Last>();

  add(pid: number, value: number, ms: number): void {
    if (ms > this.latestMs) {
      this.measuredMs += measuredBetween(this.latestMs, ms);
      this.latestMs = ms;
    }
    if (pid !== SPEED && pid !== AIR_MASS && pid !== FUEL_RATE) return;
    const before = this.last.get(pid);
    const area = before ? areaBetween(before.value, before.ms, value, ms) : 0;
    const span = before ? measuredBetween(before.ms, ms) : 0;
    this.last.set(pid, { value, ms });
    if (pid === SPEED) {
      this.distanceKm += area / 3600;
      return;
    }
    this.sawFuel = true;
    if (pid === FUEL_RATE) {
      this.ratedLitres += area / 3600;
      this.fuelMs += span;
      return;
    }
    const rate = this.last.get(FUEL_RATE);
    if (!rate || ms - rate.ms > RATE_HOLDS_MS) {
      this.airGrams += area;
      this.fuelMs += span;
    }
  }

  // Undefined as long as the car told nothing about its fuel.
  litres(fuel: FuelType): number | undefined {
    if (!this.sawFuel) return undefined;
    const { ratio, density } = fuelFactors(fuel);
    return this.ratedLitres + this.airGrams / ratio / density;
  }

  // Undefined until there was time to add something up.
  litresPerHour(fuel: FuelType): number | undefined {
    const litres = this.litres(fuel);
    return litres === undefined || this.fuelMs === 0 ? undefined : litres / (this.fuelMs / 3_600_000);
  }
}
