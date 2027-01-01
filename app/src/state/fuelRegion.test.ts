// The average fuel price of a country: who is asked, when, and when it counts.
import { beforeEach, expect, it, vi } from "vitest";
import site from "../../../docs/site/fuel_prices.py?raw";
import type { FuelPrice } from "../api";
import { setUnits } from "../lib/units";

const DAY = 24 * 3600 * 1000;
const NOW = Date.parse("2027-01-01T12:00:00Z");
const germany: FuelPrice = { currency: "EUR", date: "2026-12-28", source: "EU", petrol: 1.919, diesel: 2.086, rates: { EUR: 1, CAD: 1.5, USD: 1.06 } };
const asked = vi.fn<(country: string) => Promise<FuelPrice | null>>();
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  call: (name: string, args: { country: string }) => (name === "fuel_price" ? asked(args.country) : Promise.resolve(undefined)),
}));

const kept = new Map<string, string>();
async function fresh() {
  vi.resetModules();
  return import("./fuelRegion");
}
const settle = () => vi.advanceTimersByTimeAsync(0);

beforeEach(() => {
  vi.useFakeTimers({ now: NOW });
  kept.clear();
  vi.stubGlobal("localStorage", { getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => void kept.set(k, v) });
  asked.mockReset().mockResolvedValue(germany);
  setUnits({ currency: "EUR" });
});

it("knows the countries the website has", async () => {
  const { FUEL_COUNTRIES } = await fresh();
  const eu = /^EU = \{([^}]*)\}/m.exec(site)![1]!;
  const there = [...eu.matchAll(/: "([A-Z]{2})"/g)].map((m) => m[1]!);
  expect([...FUEL_COUNTRIES].sort()).toEqual([...there, "GB", "US", "CA", "NO"].sort());
});

it("asks nobody without a country", async () => {
  const region = await fresh();
  await region.refreshFuelPrice();
  expect(asked).not.toHaveBeenCalled();
  expect(region.averagePrice(1)).toBeUndefined();
});

it("asks once a day, and keeps the price without internet", async () => {
  const region = await fresh();
  region.chooseFuelCountry("DE");
  await settle();
  expect([region.averagePrice(1), region.averagePrice(2)]).toEqual([1.919, 2.086]);
  await region.refreshFuelPrice(NOW + DAY / 2);
  expect(asked).toHaveBeenCalledTimes(1);

  // The next start reads it from the device.
  const later = await fresh();
  expect(later.averagePrice(1)).toBe(1.919);
  asked.mockResolvedValue(null);
  await later.refreshFuelPrice(NOW + 2 * DAY);
  await later.refreshFuelPrice(NOW + 2 * DAY + 60_000);
  expect(asked).toHaveBeenCalledTimes(2);
  expect(later.averagePrice(1)).toBe(1.919);
  expect(later.averagePrice(1, NOW + 200 * DAY)).toBeUndefined();
});

it("keeps countries apart and counts in the currency of the app", async () => {
  const region = await fresh();
  let answer: (price: FuelPrice) => void = () => undefined;
  asked.mockImplementationOnce(() => new Promise((r) => (answer = r)));
  region.chooseFuelCountry("DE");
  asked.mockResolvedValue({ ...germany, currency: "CAD", petrol: 1.55, diesel: null, date: "2026-11" });
  region.chooseFuelCountry("CA");
  await settle();
  answer(germany);
  await settle();
  expect(region.fuelRegionStore.get()).toMatchObject({ country: "CA", loading: false, price: { currency: "CAD" } });
  // At the pump in dollars, counted in euros like every other cost.
  expect(region.pumpPrice(1)).toBe(1.55);
  expect(region.averagePrice(1)).toBeCloseTo(1.55 / 1.5, 6);
  const { unitsStore } = await import("../lib/units");
  unitsStore.set({ currency: "CAD" });
  expect([region.averagePrice(1), region.averagePrice(2)]).toEqual([1.55, undefined]);
  // No bank has a rate for it here: the typed price counts.
  unitsStore.set({ currency: "UAH" });
  expect([region.pumpPrice(1), region.averagePrice(1)]).toEqual([1.55, undefined]);
  region.chooseFuelCountry("");
  expect(region.averagePrice(1)).toBeUndefined();
});

it("writes the price as the pumps of the country do", async () => {
  const { pumpPriceText } = await import("../lib/units");
  const plain = (text: string) => text.replace(/[\u200e\u2066-\u2069]/g, "");
  expect(plain(pumpPriceText(1.043, "USD", "US"))).toBe("3,948 $/gal");
  expect(plain(pumpPriceText(1.55, "CAD", "CA"))).toBe("1,550 $/l");
  expect(plain(pumpPriceText(5.808, "PLN", "PL"))).toMatch(/^5,808 (zł|PLN)\/l$/);
  expect(plain(pumpPriceText(573.1, "HUF", "HU"))).toMatch(/^573,1 (Ft|HUF)\/l$/);
});

it("finds the country of the clock where the system knows it", async () => {
  const { countryHere } = await fresh();
  expect(["DE", ""]).toContain(countryHere("Europe/Berlin"));
  expect(countryHere("Asia/Tokyo")).toBe("");
});
