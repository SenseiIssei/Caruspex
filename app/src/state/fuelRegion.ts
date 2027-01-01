// The country whose average fuel price the trip computer counts with. It
// counts for cars without a price in their fuel log (state/fuelPrice.ts) and
// takes the place of the price typed on the trip page, which comes back where
// there is no average. The backend loads one file with all countries from the
// website of Caruspex (fuel_prices.rs): the country stays on this device. Only
// whoever picked a country ever asks.
import { call } from "../api";
import type { FuelPrice, FuelType } from "../api";
import { createStore, useStore } from "../lib/store";
import { unitsStore } from "../lib/units";
import { loadPrice } from "./tripSetup";

const STORE_KEY = "caruspex.fuelRegion";
const DAY = 24 * 3600 * 1000;
/** After a failed try. */
const AGAIN = 3600 * 1000;
/** An older average says nothing about today. */
const OLDEST = 150 * DAY;

// Those of docs/site/fuel_prices.py.
export const FUEL_COUNTRIES = [
  "AT", "BE", "BG", "CA", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GB", "GR", "HR", "HU",
  "IE", "IT", "LT", "LU", "LV", "MT", "NL", "NO", "PL", "PT", "RO", "SE", "SI", "SK", "US",
];

interface FuelRegion {
  /** Empty: the price is typed. */
  country: string;
  price: FuelPrice | null;
  /** When the price was loaded. */
  loadedAt: number;
  loading: boolean;
}

function load(): FuelRegion {
  const nothing = { country: "", price: null, loadedAt: 0, loading: false };
  try {
    const saved = JSON.parse(localStorage.getItem(STORE_KEY) ?? "null") as Partial<FuelRegion> | null;
    if (!saved || !FUEL_COUNTRIES.includes(saved.country ?? "")) return nothing;
    const loadedAt = Number.isFinite(saved.loadedAt) ? saved.loadedAt! : 0;
    return { ...nothing, country: saved.country!, price: saved.price?.rates ? saved.price : null, loadedAt: saved.price?.rates ? loadedAt : 0 };
  } catch {
    return nothing;
  }
}

export const fuelRegionStore = createStore<FuelRegion>(load());
export const useFuelRegion = (): FuelRegion => useStore(fuelRegionStore, (s) => s);

function save(): void {
  const { country, price, loadedAt } = fuelRegionStore.get();
  try {
    localStorage.setItem(STORE_KEY, JSON.stringify({ country, price, loadedAt }));
  } catch {
    // Without storage it lasts for this session.
  }
}

let triedAt = 0;

/** Loads the price when there is a country and the last one is a day old. */
export async function refreshFuelPrice(now = Date.now()): Promise<void> {
  const { country, loadedAt, loading } = fuelRegionStore.get();
  if (!country || loading || Math.abs(now - loadedAt) < DAY || Math.abs(now - triedAt) < AGAIN) return;
  triedAt = now;
  fuelRegionStore.set({ loading: true });
  const price = await call("fuel_price", { country }).catch(() => null);
  // Another country was picked meanwhile and is loading itself.
  if (fuelRegionStore.get().country !== country) return;
  // Without an answer the price from before stays, with its date.
  fuelRegionStore.set(price ? { price, loadedAt: now, loading: false } : { loading: false });
  save();
}

export function chooseFuelCountry(country: string): void {
  if (country === fuelRegionStore.get().country) return;
  triedAt = 0;
  fuelRegionStore.set({ country, price: null, loadedAt: 0, loading: false });
  save();
  void refreshFuelPrice();
}

/** The average of a litre of this fuel in the currency of the country, if it is recent. */
export function pumpPrice(fuel: FuelType, now = Date.now()): number | undefined {
  const { country, price } = fuelRegionStore.get();
  if (!country || !price || !(now - Date.parse(price.date) < OLDEST)) return undefined;
  return (fuel === 2 ? price.diesel : price.petrol) ?? undefined;
}

/**
 * The same in the currency the app shows, because all its costs are in that
 * one. undefined as well when there is no exchange rate.
 */
export function averagePrice(fuel: FuelType, now = Date.now()): number | undefined {
  const pump = pumpPrice(fuel, now);
  const { price } = fuelRegionStore.get();
  const { currency } = unitsStore.get();
  if (pump === undefined || !price || price.currency === currency) return pump;
  const rate = price.rates[currency]! / price.rates[price.currency]!;
  return Number.isFinite(rate) ? pump * rate : undefined;
}

/** The price for a car without one in its fuel log. 0 is no price. */
export const priceWithoutLog = (fuel: FuelType): number => averagePrice(fuel) ?? loadPrice();

/** The country the clock of this device is set to, if it has an average. */
export function countryHere(zone = Intl.DateTimeFormat().resolvedOptions().timeZone): string {
  return (
    FUEL_COUNTRIES.find((code) => {
      try {
        // Older web views do not know it; then no country stands first.
        const place = new Intl.Locale("und", { region: code }) as Intl.Locale & { getTimeZones?: () => string[]; timeZones?: string[] };
        return (place.getTimeZones?.() ?? place.timeZones ?? []).includes(zone);
      } catch {
        return false;
      }
    }) ?? ""
  );
}
