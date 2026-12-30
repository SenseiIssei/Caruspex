// The interface catalogs are keyed by textKey(); the generator and the
// lookup must agree on it, or every text would fall back to German.
import { afterAll, describe, expect, it, vi } from "vitest";
import languageCodes from "./generated/languages.json";
import { effectiveLanguage, LANGUAGES, localeDate, localeDateTime, localeNumber, setLanguage, t, textKey, tn } from "./index";

describe("interface catalogs", () => {
  afterAll(() => setLanguage("de"));

  it("keys are short and stable", () => {
    expect(textKey("caruspex::FaultsPage", "Fehler lesen")).toMatch(/^[0-9a-z]{1,7}$/);
    expect(textKey("a", "b")).toBe(textKey("a", "b"));
    expect(textKey("a", "b")).not.toBe(textKey("a", "c"));
  });

  it("finds texts in English and in another language", async () => {
    const context = "caruspex::MainWindow";
    const de = "Einstellungen";
    await setLanguage("de");
    expect(t(context, de)).toBe(de);
    await setLanguage("en");
    const english = t(context, de);
    expect(english).not.toBe(de);
    await setLanguage("ja");
    const japanese = t(context, de);
    expect(japanese).not.toBe(de);
    expect(japanese).not.toBe(english);
  });

  it("lists every language that has a catalog", () => {
    expect(LANGUAGES.map((l) => l.code).sort()).toEqual([...languageCodes].sort());
  });

  it("makes traditional Chinese from the simplified texts, for Taiwan, Hong Kong and Macau", async () => {
    const text = async (code: string) => (await setLanguage(code), t("caruspex::MainWindow", "Einstellungen"));
    expect(await text("zh")).toBe("设置");
    expect(await text("zh-Hant")).toBe("設定");
    const system = vi.spyOn(navigator, "language", "get");
    for (const tag of ["zh-TW", "zh-HK", "zh-Hant-MO", "zh-Hant"]) expect(effectiveLanguage((system.mockReturnValue(tag), "auto"))).toBe("zh-Hant");
    for (const tag of ["zh", "zh-CN", "zh-SG", "zh-Hans-HK"]) expect(effectiveLanguage((system.mockReturnValue(tag), "auto"))).toBe("zh");
    system.mockRestore();
  });

  it("forms singular and plural in German, which has no catalog", async () => {
    const page = "caruspex::GaragePage";
    const tests = "%n Bereitschaftstest(s) offen.";
    const entries = "%n {Eintrag|Einträge}";
    await setLanguage("de");
    expect(tn(page, tests, 1)).toBe("1 Bereitschaftstest offen.");
    expect(tn(page, tests, 2)).toBe("2 Bereitschaftstests offen.");
    expect(tn("caruspex::Garage", "seit %n Tag(en) überfällig", 1)).toBe("seit 1 Tag überfällig");
    expect(tn("caruspex::Garage", "seit %n Tag(en) überfällig", 3)).toBe("seit 3 Tagen überfällig");
    expect(tn("caruspex::FaultsPage", entries, 1)).toBe("1 Eintrag");
    expect(tn("caruspex::FaultsPage", entries, 4)).toBe("4 Einträge");
    // An argument in brackets is not an ending and stays as it is.
    expect(tn("caruspex::LivePage", "%n Zeile(n) übersprungen: %1", 1, "Zeile(n)")).toBe("1 Zeile übersprungen: Zeile(n)");
    await setLanguage("en");
    expect(tn("caruspex::FaultsPage", entries, 1)).not.toMatch(/[{}|]/);
    expect(tn(page, tests, 2)).toMatch(/^2 .*s incomplete\.$/);
  });

  it("formats numbers and dates in the active language with the kept formatters", async () => {
    await setLanguage("de");
    expect(localeNumber(1234.5, 1)).toBe("1.234,5");
    expect(localeNumber(1234.5, 0)).toBe("1.235");
    const when = new Date(2026, 10, 22, 14, 5);
    const germanDate = localeDateTime(when);
    await setLanguage("en");
    // A formatter of the language before must not be reused.
    expect(localeNumber(1234.5, 1)).toBe("1,234.5");
    expect(localeNumber(1234.5, 2)).toBe("1,234.50");
    expect(localeDateTime(when)).not.toBe(germanDate);
    expect(localeDate(when, { year: "numeric" })).toBe("2026");
  });
});
