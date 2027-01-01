// Turns what the trip computer counted into a trip of the garage. Handing a
// trip over always starts the computer from zero: a connection that comes
// back would otherwise store the same kilometres a second time, or give them
// to the next car. The one exception is a connection that broke off: the trip
// goes into the garage at once, in case it stays away, and when the same car
// is back it goes on and takes its own place there.
import type { GarageTrip, TripSummary } from "../api";
import { isoNow } from "../state/garage";

export interface TripLogParts {
  summary: () => Promise<TripSummary>;
  reset: () => Promise<void>;
  // A trip with the start of one that is there takes its place.
  store: (vin: string, trip: GarageTrip) => void;
  // The calendar time of now. Left out: the clock of the computer. With the
  // demo clock it is the calendar date of process start plus run time.
  now?: () => Promise<Date>;
}

export class TripLog {
  // The car being driven, empty while it is unknown.
  vin = "";
  private started: Date | null = null;
  // The connection broke off during the trip of this car.
  private waiting: { vin: string; running: boolean } | null = null;

  constructor(private readonly parts: TripLogParts) {}

  // A trip has counted something that is not finished.
  get open(): boolean {
    return this.started !== null;
  }

  private async now(): Promise<Date> {
    return this.parts.now ? this.parts.now() : new Date();
  }

  // The trip starts, or goes on after a pause.
  async begin(): Promise<void> {
    if (this.waiting) await this.drop();
    this.started ??= await this.now();
  }

  // The connection broke off by itself; true when the trip went into the
  // garage. A trip of an unknown car ends here: nobody could say later
  // whether it is the same one.
  async breakOff(running: boolean): Promise<boolean> {
    if (!this.started || !this.vin) return this.finish(false);
    this.waiting = { vin: this.vin, running };
    return this.keep(this.vin, this.started, await this.now());
  }

  // The car of a new connection is known. The trip of the same car goes on,
  // as it was: running or paused. That of another one is over.
  async takeUp(vin: string): Promise<"running" | "paused" | null> {
    const before = this.waiting;
    if (!before) return null;
    if (before.vin !== vin) {
      await this.drop();
      return null;
    }
    this.waiting = null;
    return before.running ? "running" : "paused";
  }

  // The broken off trip does not go on; the garage has it already.
  async drop(): Promise<void> {
    if (!this.waiting) return;
    this.waiting = null;
    this.started = null;
    await this.parts.reset();
  }

  // The backend already ended the trip and reset its computer for another
  // car. Its last summary goes to the car that drove it.
  switchedCar(previous: string, next: string, summary: TripSummary): boolean {
    const started = this.started;
    this.started = null;
    this.waiting = null;
    this.vin = next;
    // A trip of a lost link is in the garage already.
    if (!started) return false;
    return this.storeSummary(previous, started, summary);
  }

  // Ends the trip; true when it went into the garage. With goesOn the next
  // trip starts right away (reset while driving).
  async finish(goesOn: boolean): Promise<boolean> {
    if (this.waiting) {
      await this.drop();
      return false;
    }
    // Taken first: a new connection can come in while the summary is read.
    const owner = this.vin;
    const started = this.started;
    const now = await this.now();
    this.started = goesOn ? now : null;
    const stored = await this.keep(owner, started ?? now, now);
    await this.parts.reset();
    return stored;
  }

  private async keep(owner: string, started: Date, ended: Date): Promise<boolean> {
    const end = isoNow(ended);
    const s = await this.parts.summary();
    return this.storeSummary(owner, started, s, end);
  }

  private storeSummary(owner: string, started: Date, s: TripSummary, end: string = isoNow()): boolean {
    // Short hops are not worth a line in the garage.
    if (!owner || s.distanceKm < 0.3) return false;
    this.parts.store(owner, {
      start: isoNow(started),
      end,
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
