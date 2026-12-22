// A trip goes into the garage once, for the car that drove it.
import { describe, expect, it } from "vitest";
import type { GarageTrip, TripSummary } from "../api";
import { TripLog } from "./tripLog";

// A trip computer that only counts kilometres.
function setup() {
  let km = 0;
  const stored: { vin: string; trip: GarageTrip }[] = [];
  const log = new TripLog({
    summary: async () => ({ distanceKm: km, eco: { total: 80 } }) as TripSummary,
    reset: async () => {
      km = 0;
    },
    store: (vin, trip) => stored.push({ vin, trip }),
  });
  return { log, stored, drive: (more: number) => (km += more) };
}

describe("trips for the garage", () => {
  it("counts no kilometre twice after the connection came back", async () => {
    const { log, stored, drive } = setup();
    log.vin = "A";
    log.begin();
    drive(10);
    expect(await log.finish(false)).toBe(true);
    // Connected again and gone again without driving.
    expect(await log.finish(false)).toBe(false);
    log.begin();
    drive(5);
    await log.finish(false);
    expect(stored.map((s) => s.trip.distanceKm)).toEqual([10, 5]);
  });

  it("keeps the kilometres of an unknown car away from the next one", async () => {
    const { log, stored, drive } = setup();
    log.begin();
    drive(10);
    expect(await log.finish(false)).toBe(false);
    log.vin = "B";
    await log.finish(false);
    expect(stored).toEqual([]);
  });

  it("starts the next trip at a reset while driving", async () => {
    const { log, stored, drive } = setup();
    log.vin = "A";
    log.begin();
    drive(10);
    await log.finish(true);
    await new Promise((done) => setTimeout(done, 1100));
    drive(5);
    await log.finish(false);
    const second = stored[1]!.trip;
    expect(second.start < second.end).toBe(true);
  });
});
