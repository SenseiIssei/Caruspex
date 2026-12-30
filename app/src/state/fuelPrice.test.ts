import { describe, expect, it } from "vitest";
import type { GarageFuel } from "../api";
import { openTripPrice, tankPriceOf } from "./fuelPrice";

const fill = (odometerKm: number, litres: number, pricePerLitre: number, full = true): GarageFuel => ({
  date: "2026-12-01",
  odometerKm,
  litres,
  pricePerLitre,
  full,
});

describe("the price of the fuel in the tank", () => {
  it("is unknown without a fill that has a price", () => {
    expect(tankPriceOf([], 60, 7)).toBeUndefined();
    expect(tankPriceOf([fill(1000, 40, 0)], 60, 7)).toBeUndefined();
  });

  it("is that of the only fill, also when the tank was not empty before", () => {
    expect(tankPriceOf([fill(1000, 20, 1.5)], 60, undefined)).toEqual({ perLitre: 1.5, mixed: false });
  });

  it("counts in what was left before a full fill", () => {
    // 20 of 60 litres stay at 1.00, 40 come at 1.60.
    const price = tankPriceOf([fill(1000, 60, 1), fill(1500, 40, 1.6)], 60, undefined)!;
    expect(price.perLitre).toBeCloseTo((20 * 1 + 40 * 1.6) / 60, 9);
    expect(price.mixed).toBe(true);
  });

  it("weights by the volume: a splash of dear fuel changes little", () => {
    const price = tankPriceOf([fill(1000, 60, 1), fill(1060, 5, 2)], 60, undefined)!;
    expect(price.perLitre).toBeCloseTo((55 * 1 + 5 * 2) / 60, 9);
  });

  it("goes by odometer and consumption after a partial fill", () => {
    // Full at 1000 km, 300 km at 10 l/100 km leave 30 of 60, then 10 are added.
    const price = tankPriceOf([fill(1000, 60, 1), fill(1300, 10, 2, false)], 60, 10)!;
    expect(price.perLitre).toBeCloseTo((30 * 1 + 10 * 2) / 40, 9);
    expect(price.mixed).toBe(true);
  });

  it("goes on from a partial fill to the next one", () => {
    const log = [fill(1000, 60, 1), fill(1300, 10, 2, false), fill(1400, 10, 3, false)];
    const second = (30 * 1 + 10 * 2) / 40;
    // 40 litres after the second fill, 10 used since.
    expect(tankPriceOf(log, 60, 10)!.perLitre).toBeCloseTo((30 * second + 10 * 3) / 40, 9);
  });

  it("takes the last price when nobody can say what was left", () => {
    const last = { perLitre: 2, mixed: false };
    // No tank size.
    expect(tankPriceOf([fill(1000, 40, 1), fill(1500, 40, 2)], undefined, 8)).toEqual(last);
    // A partial fill without an odometer or a consumption.
    expect(tankPriceOf([fill(1000, 60, 1), fill(-1, 10, 2, false)], 60, 10)).toEqual(last);
    expect(tankPriceOf([fill(1000, 60, 1), fill(1300, 10, 2, false)], 60, undefined)).toEqual(last);
    // An odometer that runs backwards.
    expect(tankPriceOf([fill(1000, 60, 1), fill(900, 10, 2, false)], 60, 10)).toEqual(last);
  });

  it("keeps the price over a fill without one, and counts its litres", () => {
    expect(tankPriceOf([fill(1000, 60, 1.4), fill(1500, 30, 0)], 60, 10)).toEqual({ perLitre: 1.4, mixed: false });
  });

  it("takes only the new price when more was filled than the tank is said to hold", () => {
    expect(tankPriceOf([fill(1000, 60, 1), fill(1800, 65, 2)], 60, 10)).toEqual({ perLitre: 2, mixed: false });
  });
});

describe("another price during a trip", () => {
  const typed = { perLitre: 1.8, logOf: "" };
  const log = (perLitre: number, logOf = "car-1") => ({ perLitre, logOf });

  it("counts from now on after filling up on the way", () => {
    expect(openTripPrice(log(1.5), log(1.7), "car-1")).toEqual({ fromNow: true });
  });

  it("counts for the whole trip when the price was wrong before", () => {
    expect(openTripPrice(typed, { ...typed, perLitre: 1.6 }, "car-1")).toEqual({ fromNow: false });
    expect(openTripPrice(typed, log(1.6), "car-1")).toEqual({ fromNow: false });
    expect(openTripPrice(log(1.5), typed, "car-1")).toEqual({ fromNow: false });
  });

  it("leaves a trip alone whose car is away, or whose price is the same", () => {
    expect(openTripPrice(log(1.5), typed, "")).toBeUndefined();
    expect(openTripPrice(log(1.5), log(1.5), "car-1")).toBeUndefined();
  });
});
