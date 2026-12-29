// Core texts for the demo backend. The Rust core writes German and English
// next to each other (L(de, en)) and looks every other language up by the
// English text; the demo does the same with the catalogs that
// scripts/gen-i18n.mjs writes from translations/<code>/core_*.json: the
// English texts once, and for every language a list in the same order.

type CoreCatalog = readonly (string | null)[];

const loaders = import.meta.glob<{ default: CoreCatalog }>("../../i18n/generated/core-*.json");

let active = "de";
let catalog: CoreCatalog = [];
let places = new Map<string | null, number>();

async function load(code: string): Promise<CoreCatalog> {
  const loader = loaders[`../../i18n/generated/core-${code}.json`];
  return loader ? (await loader()).default : [];
}

function find(en: string): string | null {
  const place = places.get(en);
  return place === undefined ? null : (catalog[place] ?? null);
}

export async function setCoreLanguage(code: string): Promise<void> {
  active = code;
  catalog = [];
  if (code === "de" || code === "en") return;
  if (places.size === 0) places = new Map((await load("en")).map((en, place) => [en, place]));
  catalog = await load(code);
}

export function coreLanguage(): string {
  return active;
}

// Picks the text for the active language, like L() in core/Lang.h.
export function L(de: string, en: string): string {
  if (active === "de") return de;
  if (active === "en") return en;
  return find(en) ?? numbered(en) ?? en;
}

// Names that only differ in their numbers share one text: "bank %1 sensor %2".
function numbered(en: string): string | null {
  const numbers: string[] = [];
  const text = find(en.replace(/ (\d+)(?=,| |$)/g, (_, n: string) => ` %${numbers.push(n)}`));
  return numbers.length > 0 && text !== null ? text.replace(/%(\d)/g, (_, i) => numbers[Number(i) - 1] ?? "") : null;
}

// For lists of lines (causes, checks): the catalog holds the whole block,
// one line per entry, the way the C++ table keeps it.
export function Llist(de: string[], en: string[]): string[] {
  if (active === "de") return de;
  if (active === "en") return en;
  const block = find(en.join("\n"));
  return block ? block.split("\n") : en;
}
