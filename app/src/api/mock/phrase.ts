// The demo evaluates the same localized templates as the Rust backend.
import { coreLanguage, L } from "./core";

export interface Phrase {
  de: string;
  en: string;
  localized?: () => string;
}

export const same = (value: string): Phrase => ({ de: value, en: value });
export const EMPTY = same("");
export const text = (phrase: Phrase): string => phrase.localized?.() ?? L(phrase.de, phrase.en);

function fill(pattern: string, args: string[]): string {
  let index = 0;
  return pattern.replace(/\{\}/g, () => args[index++] ?? "");
}

export function format(de: string, en: string, args: Phrase[] = []): Phrase {
  return {
    de: fill(de, args.map((arg) => arg.de)),
    en: fill(en, args.map((arg) => arg.en)),
    localized: () => fill(L(de, en), args.map(text)),
  };
}

export function join(parts: Phrase[], separator: string): Phrase {
  const combine = (strings: string[]) => strings.filter((value) => value !== "").join(separator);
  return {
    de: combine(parts.map((part) => part.de)),
    en: combine(parts.map((part) => part.en)),
    localized: () => combine(parts.map(text)),
  };
}

export function plus(...parts: Phrase[]): Phrase {
  return join(parts, " ");
}

export function number(value: number, decimals: number): Phrase {
  let en = value.toFixed(Math.max(0, Math.min(6, decimals)));
  if (/^-[0.]+$/.test(en)) en = en.slice(1);
  const de = en.replace(".", ",");
  return { de, en, localized: () => coreLanguage() === "es" ? de : L(de, en) };
}

export function signedNumber(value: number, decimals: number): Phrase {
  const phrase = number(value, decimals);
  if (Math.round(value * 10 ** decimals) <= 0) return phrase;
  return { de: `+${phrase.de}`, en: `+${phrase.en}`, localized: () => `+${text(phrase)}` };
}
