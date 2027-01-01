// A trip goes into the garage once, for the car that drove it.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageTrip, TripSummary } from "../api";
import { TripLog } from "./tripLog";

// Only the clock stands still: every kilometre takes a minute.
beforeEach(() => void vi.useFakeTimers({ toFake: ["Date"], now: new Date(2026, 5, 1, 8) }));
afterEach(() => void vi.useRealTimers());

// A trip computer that only counts kilometres.
function setup() {
  let km = 0;
  const stored: { vin: string; trip: GarageTrip }[] = [];
  const log = new TripLog({
    summary: async () => ({ distanceKm: km, eco: { total: 80 } }) as TripSummary,
    reset: async () => {
      km = 0;
    },
    // Like the garage: the same start takes the place of the entry there.
    store: (vin, trip) => {
      const at = stored.findIndex((s) => s.vin === vin && s.trip.start === trip.start);
      if (at < 0) stored.push({ vin, trip });
      else stored[at] = { vin, trip };
    },
  });
  const drive = (more: number) => {
    km += more;
    vi.setSystemTime(Date.now() + more * 60_000);
  };
  return { log, stored, drive };
}

describe("trips for the garage", () => {
  it("counts no kilometre twice after the connection came back", async () => {
    const { log, stored, drive } = setup();
    log.vin = "A";
    await log.begin();
    drive(10);
    expect(await log.finish(false)).toBe(true);
    // Connected again and gone again without driving.
    expect(await log.finish(false)).toBe(false);
    await log.begin();
    drive(5);
    await log.finish(false);
    expect(stored.map((s) => s.trip.distanceKm)).toEqual([10, 5]);
  });

  it("keeps the kilometres of an unknown car away from the next one", async () => {
    const { log, stored, drive } = setup();
    await log.begin();
    drive(10);
    expect(await log.finish(false)).toBe(false);
    log.vin = "B";
    await log.finish(false);
    expect(stored).toEqual([]);
  });

  it("starts the next trip at a reset while driving", async () => {
    const { log, stored, drive } = setup();
    log.vin = "A";
    await log.begin();
    drive(10);
    await log.finish(true);
    drive(5);
    await log.finish(false);
    const second = stored[1]!.trip;
    expect(second.start < second.end).toBe(true);
  });
});

describe("a trip whose connection broke off", () => {
  const broken = async (running = true) => {
    const all = setup();
    all.log.vin = "A";
    await all.log.begin();
    all.drive(10);
    expect(await all.log.breakOff(running)).toBe(true);
    all.log.vin = "";
    return all;
  };
  const kilometres = (stored: { vin: string; trip: GarageTrip }[]) => stored.map((s) => `${s.vin} ${s.trip.distanceKm}`);

  it("is in the garage at once and stays one trip when the same car is back", async () => {
    const { log, stored, drive } = await broken();
    expect(kilometres(stored)).toEqual(["A 10"]);
    log.vin = "A";
    expect(await log.takeUp("A")).toBe("running");
    drive(5);
    expect(await log.finish(false)).toBe(true);
    expect(kilometres(stored)).toEqual(["A 15"]);
  });

  it("stays paused when it was", async () => {
    const { log } = await broken(false);
    expect(await log.takeUp("A")).toBe("paused");
    expect(await log.takeUp("A")).toBe(null);
  });

  it("goes on over a second break", async () => {
    const { log, stored, drive } = await broken();
    log.vin = "A";
    await log.takeUp("A");
    drive(5);
    await log.breakOff(true);
    await log.takeUp("A");
    drive(1);
    await log.finish(false);
    expect(kilometres(stored)).toEqual(["A 16"]);
  });

  it("gives nothing to another car", async () => {
    const { log, stored, drive } = await broken();
    log.vin = "B";
    expect(await log.takeUp("B")).toBe(null);
    await log.begin();
    drive(3);
    await log.finish(false);
    expect(kilometres(stored)).toEqual(["A 10", "B 3"]);
  });

  it("is over after a new connection, a reset or a new start by hand", async () => {
    for (const end of ["drop", "finish", "begin"] as const) {
      const { log, stored, drive } = await broken();
      await (end === "finish" ? log.finish(false) : log[end]());
      expect(await log.takeUp("A")).toBe(null);
      log.vin = "A";
        await log.begin();
      drive(2);
      await log.finish(false);
      expect(kilometres(stored)).toEqual(["A 10", "A 2"]);
    }
  });

  it("of an unknown car ends there", async () => {
    const { log, stored, drive } = setup();
    await log.begin();
    drive(10);
    expect(await log.breakOff(true)).toBe(false);
    expect(log.open).toBe(false);
    expect(await log.takeUp("A")).toBe(null);
    expect(stored).toEqual([]);
  });
});


describe("a trip when another car is chosen", () => {
  it("goes to the previous car without resetting the new car's computer", async () => {
    const stored: { vin: string; trip: GarageTrip }[] = [];
    const reset = vi.fn(async () => {});
    const log = new TripLog({
      summary: async () => ({ distanceKm: 0, eco: { total: 0 } }) as TripSummary,
      reset,
      store: (vin, trip) => stored.push({ vin, trip }),
    });
    log.vin = "B";
    await log.begin();
    const last = { distanceKm: 3, eco: { total: 70 } } as TripSummary;
    expect(log.switchedCar("A", "B", last)).toBe(true);
    expect(stored.map((s) => [s.vin, s.trip.distanceKm])).toEqual([["A", 3]]);
    expect(reset).not.toHaveBeenCalled();
    expect(log.open).toBe(false);
    expect(log.vin).toBe("B");
    expect(log.switchedCar("B", "C", last)).toBe(false);
    expect(stored.length).toBe(1);
  });
});

