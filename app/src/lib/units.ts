// Units and currency as the user knows them. Only what is on screen or on
// paper is converted: the car, the core, the garage file and every CSV keep
// the units they have, so nothing is lost by switching back and forth.
//
// "auto" goes by the time zone, not by the language: an English window on a
// German desk is common, and so is a Spanish one in Texas.
import { call } from "../api";
import { leftToRight, locale, localeNumber } from "../i18n";
import { createStore, useStore } from "./store";

export type UnitSystem = "metric" | "us" | "uk";
interface Units {
  system: UnitSystem;
  currency: string;
}

// shown = value * factor + offset
type Conversion = readonly [unit: string, factor: number, offset?: number];

const MILE = 1.609344;
const GALLON = 3.785411784;
const PSI_IN_KPA = 6.894757293;
const FOOT = 0.3048;
const LBFT = 1.3558179483;

const CELSIUS: Conversion = ["°C", 5 / 9, -160 / 9];
const US_VOLUME_TO_METRIC = { gal: ["l", GALLON], "gal/h": ["l/h", GALLON], "lb·ft": ["Nm", LBFT], ft: ["m", FOOT] } as const;

const TABLES: Record<UnitSystem, Readonly<Record<string, Conversion>>> = {
  // Some packs come from the USA: their values are converted the other way.
  metric: { "°F": CELSIUS, mi: ["km", MILE], mph: ["km/h", MILE], psi: ["bar", PSI_IN_KPA / 100], ...US_VOLUME_TO_METRIC },
  us: {
    "°C": ["°F", 9 / 5, 32],
    km: ["mi", 1 / MILE],
    "km/h": ["mph", 1 / MILE],
    "g/km": ["g/mi", MILE],
    kPa: ["psi", 1 / PSI_IN_KPA],
    bar: ["psi", 100 / PSI_IN_KPA],
    mbar: ["psi", 0.1 / PSI_IN_KPA],
    l: ["gal", 1 / GALLON],
    "l/h": ["gal/h", 1 / GALLON],
    Nm: ["lb·ft", 1 / LBFT],
    m: ["ft", 1 / FOOT],
    "km/l": ["mpg", GALLON / MILE],
  },
  // Miles on the road, litres at the pump.
  uk: { "°F": CELSIUS, km: ["mi", 1 / MILE], "km/l": ["mpg", 4.54609 / MILE], "km/h": ["mph", 1 / MILE], ...US_VOLUME_TO_METRIC },
};
// Litres per 100 km and miles per gallon: one divided by the other.
const MPG = { us: (100 * GALLON) / MILE, uk: (100 * 4.54609) / MILE };

// Metric until the settings are read, and in tests.
export const unitsStore = createStore<Units>({ system: "metric", currency: "EUR" });
const system = () => unitsStore.get().system;

// A component that shows units asks for this, so it follows the setting.
export const useUnits = (): Units => useStore(unitsStore, (s) => s);

const US_ZONES =
  /^(America\/(New_York|Detroit|Chicago|Denver|Phoenix|Los_Angeles|Anchorage|Juneau|Sitka|Metlakatla|Yakutat|Nome|Adak|Menominee|Boise|Indianapolis|Louisville|Indiana\/.+|Kentucky\/.+|North_Dakota\/.+)|America\/St_Thomas|Pacific\/(Honolulu|Guam)|US\/.+)$/;
// Pay in dollars, but fill up in litres and count the road in kilometres.
const DOLLAR_ZONES = /^America\/Puerto_Rico$/;
const UK_ZONES = /^(Europe\/(London|Jersey|Guernsey|Isle_of_Man|Belfast)|GB)$/;

// Everywhere else, and where nothing is known: euro.
const CURRENCY_ZONES: Record<string, RegExp> = {
  USD: US_ZONES,
  GBP: UK_ZONES,
  CHF: /^Europe\/(Zurich|Vaduz|Busingen)$/,
  PLN: /^Europe\/Warsaw$/,
  CZK: /^Europe\/Prague$/,
  HUF: /^Europe\/Budapest$/,
  RON: /^Europe\/Bucharest$/,
  SEK: /^Europe\/Stockholm$/,
  NOK: /^Europe\/Oslo$/,
  DKK: /^Europe\/Copenhagen$/,
  TRY: /^(Europe|Asia)\/Istanbul$/,
  UAH: /^Europe\/(Kyiv|Kiev|Uzhgorod|Zaporozhye)$/,
  RUB: /^(Europe\/(Moscow|Kaliningrad|Samara|Volgograd|Saratov|Ulyanovsk|Astrakhan|Kirov)|Asia\/(Yekaterinburg|Omsk|Novosibirsk|Barnaul|Tomsk|Novokuznetsk|Krasnoyarsk|Irkutsk|Chita|Yakutsk|Khandyga|Vladivostok|Ust-Nera|Magadan|Sakhalin|Srednekolymsk|Kamchatka|Anadyr))$/,
  JPY: /^Asia\/Tokyo$/,
  KRW: /^Asia\/Seoul$/,
  CNY: /^Asia\/(Shanghai|Urumqi|Chongqing|Harbin)$/,
  HKD: /^Asia\/Hong_Kong$/,
  TWD: /^Asia\/Taipei$/,
  SGD: /^Asia\/Singapore$/,
  INR: /^Asia\/(Kolkata|Calcutta)$/,
  IDR: /^Asia\/(Jakarta|Pontianak|Makassar|Jayapura)$/,
  AED: /^Asia\/Dubai$/,
  SAR: /^Asia\/Riyadh$/,
  EGP: /^Africa\/Cairo$/,
  MAD: /^Africa\/(Casablanca|El_Aaiun)$/,
  ZAR: /^Africa\/Johannesburg$/,
  AUD: /^Australia\//,
  NZD: /^Pacific\/(Auckland|Chatham)$/,
  CAD: /^America\/(Toronto|Montreal|Vancouver|Edmonton|Winnipeg|Halifax|Regina|St_Johns|Moncton|Whitehorse|Yellowknife|Iqaluit)$/,
  MXN: /^America\/(Mexico_City|Monterrey|Tijuana|Cancun|Merida|Chihuahua|Ciudad_Juarez|Hermosillo|Mazatlan|Matamoros)$/,
  BRL: /^America\/(Sao_Paulo|Bahia|Fortaleza|Recife|Maceio|Belem|Santarem|Araguaina|Manaus|Cuiaba|Campo_Grande|Porto_Velho|Boa_Vista|Rio_Branco|Noronha)$/,
};
export const CURRENCIES = ["EUR", ...Object.keys(CURRENCY_ZONES)];

function timeZone(): string {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone ?? "";
  } catch {
    return "";
  }
}

export function resolveUnits(settings: { units?: string; currency?: string }, zone = timeZone()): Units {
  const { units, currency } = settings;
  return {
    system: units === "metric" || units === "us" || units === "uk" ? units : US_ZONES.test(zone) ? "us" : UK_ZONES.test(zone) ? "uk" : "metric",
    currency:
      currency && CURRENCIES.includes(currency) ? currency : (Object.keys(CURRENCY_ZONES).find((code) => CURRENCY_ZONES[code]!.test(zone)) ?? (DOLLAR_ZONES.test(zone) ? "USD" : "EUR")),
  };
}

export function setUnits(settings: { units?: string; currency?: string }): void {
  const units = resolveUnits(settings);
  unitsStore.set(units);
  // The core writes whole sentences ("The coolant reached 212 °F") and has to
  // know as well.
  void call("set_units", { system: units.system }).catch(() => undefined);
}

// --- Values ---------------------------------------------------------------------

// Ten degrees warmer are eighteen degrees Fahrenheit warmer, not fifty: a
// difference must not get the offset. The packs name them in English.
const DIFFERENCE = /temperature difference|model error/i;

function conversion(unit: string, name?: string): Conversion | undefined {
  const table = TABLES[system()];
  const found = Object.hasOwn(table, unit) ? table[unit] : unit === "L/h" ? table["l/h"] : unit === "L" ? table["l"] : undefined;
  return found?.[2] !== undefined && name && DIFFERENCE.test(name) ? [found[0], found[1]] : found;
}

// Scan tools and instrument clusters in China, Japan and Korea say rpm.
const SAYS_RPM = ["zh", "zh-Hant", "ja", "ko"];

// Economy is kept in km/l and shown in l/100 km, where less is better: the
// lower end of a range is the upper one on screen.
export const turned = (unit: string): boolean => unit === "km/l" && system() === "metric";

export const shownUnit = (unit: string, name?: string): string =>
  turned(unit) ? "l/100 km" : conversion(unit, name)?.[0] ?? (unit === "1/min" && SAYS_RPM.includes(locale()) ? "rpm" : unit);

export function toShown(value: number, unit: string, name?: string): number {
  if (turned(unit)) return 100 / value;
  const c = conversion(unit, name);
  return c ? value * c[1] + (c[2] ?? 0) : value;
}

// What the user typed, back in the unit it is kept in.
export function fromShown(value: number, unit: string, name?: string): number {
  if (turned(unit)) return 100 / value;
  const c = conversion(unit, name);
  return c ? (value - (c[2] ?? 0)) / c[1] : value;
}

// Rolling without using fuel is endless in km/l and nothing in l/100 km.
export const shownText = (text: string, unit: string): string => (text === "∞" && turned(unit) ? "0" : text);

// The first metres after the engine start make four digits of it, and they
// tell nobody anything.
const MUCH = 100;
export const tooMuch = (value: number, unit: string): string | null => (turned(unit) && value < 100 / MUCH ? `> ${localeNumber(MUCH, 0)}` : null);

// A gallon is a lot: without another digit the consumption at idle is 0.2 all
// day. A millibar is tiny in psi and needs two.
export function shownDigits(unit: string, decimals: number): number {
  const factor = conversion(unit)?.[1] ?? 1;
  return decimals + (factor < 0.05 ? 2 : factor < 0.5 ? 1 : 0);
}

export const amount = (value: number, unit: string, decimals = 0): string => localeNumber(toShown(value, unit), shownDigits(unit, decimals));

export function quantity(value: number, unit: string, decimals = 0, name?: string): string {
  return leftToRight(`${localeNumber(toShown(value, unit, name), decimals)} ${shownUnit(unit, name)}`.trim());
}
// A limit as it was typed: no digits that say nothing.
export function limitQuantity(limit: number, unit: string, name?: string): string {
  const shown = Number(toShown(limit, unit, name).toFixed(2));
  return leftToRight(`${localeNumber(shown, String(shown).split(".")[1]?.length ?? 0)} ${shownUnit(unit, name)}`.trim());
}
export const distance = (km: number, decimals = 0): string => quantity(km, "km", decimals);

// The ends of a scale, rounded outwards: 0 to 255 km/h are 0 to 160 mph.
export function shownRange(low: number, high: number, unit: string, name?: string): [number, number] {
  // 0 km/l would be an endless scale.
  if (turned(unit)) return [0, 30];
  if (!conversion(unit, name) || high <= low) return [low, high];
  const a = toShown(low, unit, name);
  const b = toShown(high, unit, name);
  const step = 10 ** Math.floor(Math.log10((b - a) / 10));
  // The tiny part keeps 160.00000000000003 from becoming 170.
  const places = Math.max(0, -Math.log10(step));
  const round = (v: number) => Number(v.toFixed(places));
  return [round(Math.floor(a / step + 1e-9) * step), round(Math.ceil(b / step - 1e-9) * step)];
}

// --- Consumption ------------------------------------------------------------------

export const consumptionUnit = (): string => (system() === "metric" ? "l/100 km" : "mpg");

// Null where there is nothing to say: no consumption is no miles per gallon either.
export function shownConsumption(litresPer100Km: number): number | null {
  if (!(litresPer100Km > 0)) return null;
  const s = system();
  return s === "metric" ? litresPer100Km : MPG[s] / litresPer100Km;
}
export function consumptionNumber(litresPer100Km: number, none = "--"): string {
  const v = shownConsumption(litresPer100Km);
  return v === null ? none : localeNumber(v, 1);
}
export const consumptionText = (litresPer100Km: number, none = "--"): string => `${consumptionNumber(litresPer100Km, none)} ${consumptionUnit()}`;

// --- Money ------------------------------------------------------------------------

// Amounts are never converted, only written with the chosen currency.
const moneyFormats = new Map<string, Intl.NumberFormat>();

function moneyFormat(currency = unitsStore.get().currency): Intl.NumberFormat {
  const key = `${locale()}|${currency}`;
  let format = moneyFormats.get(key);
  if (!format) {
    const options = { style: "currency", currency } as const;
    try {
      format = new Intl.NumberFormat(locale(), { ...options, currencyDisplay: "narrowSymbol" });
    } catch {
      // Older web views only know the long sign (US$).
      format = new Intl.NumberFormat(locale(), options);
    }
    moneyFormats.set(key, format);
  }
  return format;
}

export const money = (value: number): string => moneyFormat().format(value);
export const moneyNumber = (value: number): string => localeNumber(value, moneyFormat().resolvedOptions().maximumFractionDigits ?? 2);
export const currencySign = (currency = unitsStore.get().currency): string => moneyFormat(currency).formatToParts(0).find((p) => p.type === "currency")?.value ?? currency;

// Fuel is paid per litre, in the USA per gallon; kept per litre.
export const priceUnit = (): string => `${currencySign()}/${shownUnit("l")}`;
export const priceToShown = (perLitre: number): number => perLitre / toShown(1, "l");
export const priceFromShown = (price: number): number => price * toShown(1, "l");
export const priceText = (perLitre: number): string => leftToRight(`${localeNumber(priceToShown(perLitre), 3)} ${priceUnit()}`);
// The price as the signs at the pumps of a country say it, whatever this app
// shows: dollars a gallon in the USA, zloty a litre in Poland.
export function pumpPriceText(perLitre: number, currency: string, country: string): string {
  const [price, unit] = country === "US" ? [perLitre * GALLON, "gal"] : [perLitre, "l"];
  return leftToRight(`${localeNumber(price, price >= 100 ? 1 : price >= 10 ? 2 : 3)} ${currencySign(currency)}/${unit}`);
}
// Rupiah and yen have large numbers for a litre.
export const MAX_PRICE = 100_000;
