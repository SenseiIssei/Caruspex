// Turns what the trip computer counted into a trip of the garage. Handing a
// trip over always starts the computer from zero: a connection that comes
// back would otherwise store the same kilometres a second time, or give them
// to the next car.
import type { GarageTrip, TripSummary } from "../api";
import { isoNow } from "../state/garage";

export interface TripLogParts {
  summary: () => Promise<TripSummary>;
  reset: () => Promise<void>;
  store: (vin: string, trip: GarageTrip) => void;
}

export class TripLog {
  // The car being driven, empty while it is unknown.
  vin = "";
  private started: Date | null = null;

  constructor(private readonly parts: TripLogParts) {}

  // The trip starts, or goes on after a pause.
  begin(): void {
    this.started ??= new Date();
  }

  // Ends the trip; true when it went into the garage. With goesOn the next
  // trip starts right away (reset while driving).
  async finish(goesOn: boolean): Promise<boolean> {
    // Taken first: a new connection can come in while the summary is read.
    const owner = this.vin;
    const started = this.started;
    this.started = goesOn ? new Date() : null;
    const s = await this.parts.summary();
    await this.parts.reset();
    // Short hops are not worth a line in the garage.
    if (!owner || s.distanceKm < 0.3) return false;
    this.parts.store(owner, {
      start: isoNow(started ?? new Date()),
      end: isoNow(),
      distanceKm: s.distanceKm,
      fuelLitres: s.fuelLitres,
      averageL100: s.averageLitresPer100Km,
      cost: s.cost,
      co2Kg: s.co2Kg,
      maxSpeedKmh: s.maxSpeedKmh,
      ecoScore: s.eco.total,
    });
    return true;
  }
}
