// Fault code texts of the demo backend in a language other than German and
// English: the core catalog of the language is loaded on demand, and generic
// codes put together from phrases read in that language too.
import { afterAll, describe, expect, it } from "vitest";
import { setCoreLanguage } from "./core";
import { knowledgeHandlers } from "./areas/knowledge";
import { describeDtc, locateDtc, lookupDtc } from "./dtc";

describe("demo fault code texts", () => {
  afterAll(() => setCoreLanguage("de"));

  it("written out codes follow the language", async () => {
    await setCoreLanguage("en");
    const english = lookupDtc("P0420").text;
    await setCoreLanguage("fr");
    const french = lookupDtc("P0420");
    expect(french.text).not.toBe(english);
    expect(french.text.length).toBeGreaterThan(0);
    expect(french.severityLabel).not.toBe("High");
  });

  it("codes put together from phrases follow the language", async () => {
    await setCoreLanguage("en");
    // B0003 is "Driver frontal stage ... deployment control - ..." from two
    // phrases of the generic table, not a written out text.
    const english = describeDtc("B0003");
    expect(english).not.toMatch(/%\d/);
    for (const code of ["fr", "hi", "ja"]) {
      await setCoreLanguage(code);
      const text = describeDtc("B0003");
      expect(text, code).not.toBe(english);
      expect(text, code).not.toMatch(/%\d/);
    }
  });

  it("the single source note is translated", async () => {
    await setCoreLanguage("en");
    expect(lookupDtc("U0177").sourceNote).toBe("Meaning from one source");
    await setCoreLanguage("ko");
    const note = lookupDtc("U0177").sourceNote;
    expect(note).not.toBe("");
    expect(note).not.toBe("Meaning from one source");
  });

  it("composed manufacturer codes read like in the app", async () => {
    await setCoreLanguage("en");
    const lexicon = await knowledgeHandlers.dtc_lexicon!(undefined as never);
    const fiat = lexicon.find((e) => e.family === "FIAT" && e.code === "P1046");
    expect(fiat?.text).toBe("Cylinder 1 oil supply solenoid valve (variable valve lift) - overcurrent");
    expect(fiat?.sourceNote).toBe("");
    const single = lexicon.find((e) => e.family === "MERCEDES" && e.code === "C1140");
    expect(single?.sourceNote).toBe("Meaning from one source");
    await setCoreLanguage("fr");
    const french = (await knowledgeHandlers.dtc_lexicon!(undefined as never)).find((e) => e.family === "FIAT" && e.code === "P1046");
    expect(french?.text).not.toBe(fiat?.text);
    expect(french?.text).not.toMatch(/%\d/);
  });

  it("a code without a meaning says what is known", async () => {
    await setCoreLanguage("en");
    const info = lookupDtc("B3FFF-1A", { kind: 3 });
    expect(info.known).toBe(false);
    expect(info.text).toBe("Airbag control unit reports: circuit resistance below threshold - exact meaning not published freely");
    expect(info.checks.at(-1)).toContain("workshop");
  });

  it("finds the part of a code that came with its failure type", () => {
    expect(locateDtc("C0035-1C").part).toMatchObject({ id: "wheel_speed", corner: "fl" });
  });
});
