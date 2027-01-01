import { afterEach, describe, expect, it } from "vitest";
import { setLanguage } from "../i18n";
import {
  consumptionNumber,
  currencySign,
  distance,
  fromShown,
  limitQuantity,
  money,
  moneyNumber,
  priceFromShown,
  priceToShown,
  quantity,
  resolveUnits,
  setUnits,
  shownConsumption,
  shownDigits,
  shownRange,
  shownText,
  shownUnit,
  tooMuch, toShown,
  turned,
} from "./units";

afterEach(() => setUnits({ units: "metric", currency: "EUR" }));

describe("units", () => {
  it("goes by the time zone while the setting says so", () => {
    const auto = { units: "auto", currency: "auto" };
    expect(resolveUnits(auto, "Europe/Berlin")).toEqual({ system: "metric", currency: "EUR" });
    expect(resolveUnits(auto, "America/Chicago")).toEqual({ system: "us", currency: "USD" });
    expect(resolveUnits(auto, "America/Indiana/Knox")).toEqual({ system: "us", currency: "USD" });
    expect(resolveUnits(auto, "America/Toronto")).toEqual({ system: "metric", currency: "CAD" });
    expect(resolveUnits(auto, "Europe/London")).toEqual({ system: "uk", currency: "GBP" });
    expect(resolveUnits(auto, "Asia/Tokyo")).toEqual({ system: "metric", currency: "JPY" });
    // Dollars and gallons there, dollars and litres here.
    for (const zone of ["America/St_Thomas", "Pacific/Guam"]) expect(resolveUnits(auto, zone)).toEqual({ system: "us", currency: "USD" });
    expect(resolveUnits(auto, "America/Puerto_Rico")).toEqual({ system: "metric", currency: "USD" });
    expect(resolveUnits(auto, "")).toEqual({ system: "metric", currency: "EUR" });
    expect(resolveUnits({ units: "metric", currency: "PLN" }, "America/Chicago")).toEqual({ system: "metric", currency: "PLN" });
    expect(resolveUnits({ units: "nonsense", currency: "XX" }, "Europe/Zurich")).toEqual({ system: "metric", currency: "CHF" });
  });

  it("converts for the USA", () => {
    setUnits({ units: "us", currency: "USD" });
    expect(toShown(100, "°C")).toBeCloseTo(212);
    expect(toShown(100, "km/h")).toBeCloseTo(62.137, 3);
    expect(toShown(100, "kPa")).toBeCloseTo(14.504, 3);
    expect(toShown(2, "bar")).toBeCloseTo(29.008, 3);
    expect(toShown(1000, "mbar")).toBeCloseTo(toShown(1, "bar"));
    expect([shownDigits("mbar", 0), shownDigits("kPa", 0), shownDigits("km", 0)]).toEqual([2, 1, 0]);
    expect(toShown(3.785411784, "L/h")).toBeCloseTo(1);
    expect([shownUnit("°C"), shownUnit("L/h"), shownUnit("V"), shownUnit("mbar"), shownUnit("rpm"), shownUnit("toString")]).toEqual(["°F", "gal/h", "V", "psi", "rpm", "toString"]);
    expect(distance(16093.44)).toMatch(/^10.000 mi$/);
  });

  it("keeps litres and degrees Celsius in the United Kingdom", () => {
    setUnits({ units: "uk", currency: "GBP" });
    expect([shownUnit("km"), shownUnit("°C"), shownUnit("l"), shownUnit("°F"), shownUnit("psi")]).toEqual(["mi", "°C", "l", "°C", "psi"]);
    expect(shownConsumption(5)).toBeCloseTo(56.5, 1);
  });

  it("converts the American packs for everyone else", () => {
    expect(toShown(212, "°F")).toBeCloseTo(100);
    expect(toShown(32, "psi")).toBeCloseTo(2.206, 3);
    expect(toShown(90, "°C")).toBe(90);
  });

  it("gives a temperature difference no offset", () => {
    const name = "Coolant temperature difference between engine and radiator";
    setUnits({ units: "us" });
    expect(toShown(10, "°C", name)).toBeCloseTo(18);
    expect(fromShown(18, "°C", name)).toBeCloseTo(10);
    // This one is a temperature, whatever its name begins with.
    expect(toShown(10, "°C", "Diesel particulate filter differential pressure sensor temperature")).toBeCloseTo(50);
  });

  it("finds its way back", () => {
    for (const units of ["metric", "us", "uk"]) {
      setUnits({ units });
      for (const unit of ["°C", "°F", "km", "mi", "km/h", "mph", "kPa", "bar", "mbar", "psi", "l", "gal", "l/h", "Nm", "m", "V"])
        expect(fromShown(toShown(37.5, unit), unit)).toBeCloseTo(37.5);
    }
  });

  it("rounds the ends of a scale outwards", () => {
    expect(shownRange(0, 255, "km/h")).toEqual([0, 255]);
    setUnits({ units: "us" });
    expect(shownRange(0, 255, "km/h")).toEqual([0, 160]);
    expect(shownRange(-40, 130, "°C")).toEqual([-40, 270]);
    expect(shownRange(0, 1, "bar")).toEqual([0, 15]);
    expect(shownRange(0, 0, "km/h")).toEqual([0, 0]);
  });

  it("shows an economy in km/l as the user counts it", () => {
    setUnits({ units: "metric", currency: "EUR" });
    expect(quantity(20, "km/l", 1)).toBe("5,0 l/100 km");
    expect(fromShown(5, "km/l")).toBe(20);
    expect(shownText("∞", "km/l")).toBe("0");
    expect(tooMuch(0.08, "km/l")).toBe("> 100");
    expect(tooMuch(5, "km/l")).toBeNull();
    expect(tooMuch(0.08, "l")).toBeNull();
    expect(shownText("∞", "km")).toBe("∞");
    expect(turned("km/l")).toBe(true);
    setUnits({ units: "us", currency: "USD" });
    expect(toShown(10, "km/l")).toBeCloseTo(23.52, 2);
    expect(shownUnit("km/l")).toBe("mpg");
    expect(turned("km/l")).toBe(false);
    setUnits({ units: "uk", currency: "GBP" });
    expect(toShown(10, "km/l")).toBeCloseTo(28.25, 2);
  });

  it("turns consumption into miles per gallon", () => {
    expect(consumptionNumber(6.5)).toMatch(/^6.5$/);
    setUnits({ units: "us" });
    expect(shownConsumption(10)).toBeCloseTo(23.52, 2);
    expect(consumptionNumber(0)).toBe("--");
    expect(consumptionNumber(-1, "-")).toBe("-");
  });

  it("keeps a value and its unit in order in a text from right to left", async () => {
    expect(quantity(12, "°C")).toBe("12 °C");
    expect(limitQuantity(12.5, "V")).toBe("12,5 V");
    for (const code of ["ar", "he"]) {
      await setLanguage(code);
      expect(quantity(12, "°C")).toMatch(/^\u2066.*°C\u2069$/);
      expect(limitQuantity(12.5, "V")).toMatch(/^\u2066.* V\u2069$/);
    }
    await setLanguage("de");
  });

  it("says rpm where scan tools do", async () => {
    expect(shownUnit("1/min")).toBe("1/min");
    for (const code of ["zh", "zh-Hant", "ja", "ko"]) {
      await setLanguage(code);
      expect(quantity(850, "1/min")).toBe("850 rpm");
    }
    await setLanguage("de");
  });

  it("writes money without converting it", () => {
    expect(money(12.5)).toContain("€");
    setUnits({ units: "us", currency: "USD" });
    expect(currencySign()).toBe("$");
    expect(money(12.5)).toMatch(/12.50/);
    expect(priceToShown(1)).toBeCloseTo(3.785, 3);
    expect(priceFromShown(priceToShown(0.95))).toBeCloseTo(0.95);
    setUnits({ units: "metric", currency: "JPY" });
    expect(moneyNumber(1234)).not.toMatch(/\d\D\d\d$/);
  });
});
