// Every later language (translations/<code>/language.json) can be chosen and
// falls back to English where it has no text.
import { afterAll, expect, it } from "vitest";
import extras from "./generated/extra-languages.json";
import { effectiveLanguage, isRightToLeft, LANGUAGES, setLanguage, t } from "./index";

afterAll(() => setLanguage("de"));

it("knows each later language and shows English for a missing text", async () => {
  for (const info of extras as { code: string; rightToLeft: boolean }[]) {
    expect(LANGUAGES.filter((l) => l.code === info.code)).toHaveLength(1);
    expect(effectiveLanguage(info.code)).toBe(info.code);
    expect(new Intl.PluralRules(info.code).resolvedOptions().locale.split("-")[0]).toBe(info.code.split("-")[0]);
    await setLanguage(info.code);
    expect(isRightToLeft()).toBe(info.rightToLeft);
    expect(t("QObject", "Unbekanntes Fahrzeug")).not.toBe("Unbekanntes Fahrzeug");
  }
});
