// A short text left in English stands out in a language with its own script,
// and between right-to-left texts its numbers even change places ("0 to 100").
import { expect, it } from "vitest";

const FILES = import.meta.glob<string>(["./generated/*.json", "!./generated/languages.json"], { query: "?raw", import: "default", eager: true });
const read = (name: string) => JSON.parse(FILES[`./generated/${name}.json`]!) as Record<string, unknown>;
const texts = (name: string) => Object.entries(read(name)).filter((e): e is [string, string] => typeof e[1] === "string");

// Words that are never part of a technical name.
const ENGLISH = /(^|[ ,(])(yes|no|or|and|to|at|on|off|via|from|now|ago|the|low|not|file|files|recording|new|tip|car|log)(?=$|[ ,.:)])/i;

it.each(["ar", "he", "hi", "ja", "ko", "ru", "uk", "zh"])("leaves no plain English text in %s", (language) => {
  const left: string[] = [];
  for (const prefix of ["", "core-"]) {
    const own = read(`${prefix}${language}`);
    for (const [key, english] of texts(`${prefix}en`)) if (own[key] === english && ENGLISH.test(english)) left.push(english);
  }
  expect(left).toEqual([]);
});
