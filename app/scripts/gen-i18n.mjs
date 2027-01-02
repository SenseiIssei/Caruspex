// Builds the interface catalogs from the shared translation files.
//
// translations/source/ui_*.json lists every interface text with its Qt
// context and the German source; translations/<code>/ui_*.json maps the id to
// the text in that language (a list of forms for plural texts). The output is
// one list of texts per language in src/i18n/generated/, all in the same
// order. en.json also has the keys in that order, a hash of "context|german
// source" each, so the frontend looks texts up exactly the way Qt's tr() did. English comes from the source files themselves. Texts that
// are new in this interface live in src/i18n/new-texts.json and are merged in
// with their English text until they get translated.
//
// Traditional Chinese (zh-Hant) has no folder: it is made here from the
// simplified texts with the words of translations/zh-Hant.txt, the way
// crates/caruspex-i18n/traditional.rs does it for the core.
import { readdirSync, readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const app = join(here, "..");
const root = join(app, "..", "translations");
const out = join(app, "src", "i18n", "generated");

const read = (path) => JSON.parse(readFileSync(path, "utf8"));
const uiFiles = (dir) =>
  readdirSync(dir)
    .filter((name) => /^ui_.*\.json$/.test(name))
    .sort()
    .map((name) => join(dir, name));

const source = [];
for (const file of uiFiles(join(root, "source"))) source.push(...read(file));

const languages = readdirSync(root, { withFileTypes: true })
  .filter((d) => d.isDirectory() && d.name !== "source")
  .map((d) => d.name)
  .sort();

// A catalog holds "context|german source" as a short hash, not as text: the
// full keys were about 100 kB of every catalog, and the interface already
// knows them, it writes both in the code. Same function as textKey() in
// src/i18n/index.ts: FNV-1a over the UTF-16 units, in base 36.
const textKey = (context, de) => {
  let h = 0x811c9dc5;
  const s = `${context}|${de}`;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h.toString(36);
};
const fullKey = (entry) => `${entry.context}|${entry.de}`;
const hashes = new Map();
const key = (entry) => {
  const k = textKey(entry.context, entry.de);
  const full = fullKey(entry);
  const seen = hashes.get(k);
  if (seen !== undefined && seen !== full) {
    // Two texts with the same hash would show each other's translation.
    console.error(`i18n: "${seen}" and "${full}" share the key ${k}; make textKey() longer.`);
    process.exit(1);
  }
  hashes.set(k, full);
  return k;
};

mkdirSync(out, { recursive: true });

// new-texts.json is the list for the translators: [{context, de, en}]. While
// several pages are being ported at once, each may keep its own list in
// new-texts/<area>.json; those are merged the same way.
const newTextsPath = join(app, "src", "i18n", "new-texts.json");
const newTexts = existsSync(newTextsPath) ? read(newTextsPath) : [];
const newTextsDir = join(app, "src", "i18n", "new-texts");
if (existsSync(newTextsDir)) {
  for (const name of readdirSync(newTextsDir).filter((n) => n.endsWith(".json")).sort()) {
    newTexts.push(...read(join(newTextsDir, name)));
  }
}

// English: straight from the source.
const english = {};
for (const entry of source) english[key(entry)] = entry.en;
for (const entry of newTexts) {
  const k = key(entry);
  if (!(k in english)) english[k] = entry.en;
}
// The keys are written once, here: every language that needs a catalog loads
// English as well, for the texts it does not have.
const order = Object.keys(english);
writeFileSync(join(out, "en.json"), JSON.stringify({ keys: order.join(" "), texts: Object.values(english) }));

// Arabic and Hebrew run from right to left and would turn "12 °C" into
// "C° 12"; the isolating marks keep the degrees and their number in order. A
// minus belongs to the number, the hyphen of a word does not. The core texts
// get the same in crates/caruspex-i18n/build.rs.
// Languages with a language.json came later: a text may be missing there and
// shows in English, so nobody has to know fifty languages to add a button.
const extras = languages.flatMap((code) => {
  const file = join(root, code, "language.json");
  return existsSync(file) ? [{ code, ...read(file) }] : [];
});
const isExtra = new Set(extras.map((l) => l.code));
const RIGHT_TO_LEFT = ["ar", "he", ...extras.filter((l) => l.rightToLeft).map((l) => l.code)];
const degreesInOrder = (text) => (Array.isArray(text) ? text.map(degreesInOrder) : text.replace(/((?:(?<![\p{L}\p{N}])-)?(?:%\d+|\d[\d.,]*) ?)?°[CF]/gu, "\u2066$&\u2069"));

const words = new Map();
for (const line of readFileSync(join(root, "zh-Hant.txt"), "utf8").split(/\r?\n/)) {
  if (!line || line.startsWith("#")) continue;
  const [from, to] = line.split("\t");
  if (!from || !to || words.has(from)) {
    console.error(`i18n: zh-Hant.txt: "${line}" is there twice or lacks its other side.`);
    process.exit(1);
  }
  words.set(from, to);
}
// The longest entry wins at every place, so a word beats its characters. An
// entry "=..." is for a text that has nothing else in it.
const anyWord = new RegExp([...words.keys()].sort((a, b) => b.length - a.length).map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|"), "g");
const traditional = (text) => (Array.isArray(text) ? text.map(traditional) : (text && (words.get(`=${text}`) ?? text.replace(anyWord, (w) => words.get(w)))));

let summary = `en ${Object.keys(english).length}`;
let totalMissing = 0;
for (const code of languages) {
  const byId = {};
  for (const file of uiFiles(join(root, code))) Object.assign(byId, read(file));
  const catalog = {};
  let missing = 0;
  for (const entry of source) {
    const text = byId[entry.id];
    if (text === undefined || text === "" || (Array.isArray(text) && text.length === 0)) {
      missing++;
      continue;
    }
    catalog[key(entry)] = text;
  }
  // New texts carry their translations along: {"context", "de", "en", "tr": {"es": ...}}.
  // The later languages keep them in new.json: {"context|de": "..."}.
  const ownNew = isExtra.has(code) && existsSync(join(root, code, "new.json")) ? read(join(root, code, "new.json")) : {};
  for (const entry of newTexts) {
    const k = key(entry);
    const text = entry.tr?.[code] ?? ownNew[fullKey(entry)];
    if (text && !(k in catalog)) catalog[k] = text;
    else if (!text && !(k in catalog)) missing++;
  }
  if (RIGHT_TO_LEFT.includes(code)) for (const k in catalog) catalog[k] = degreesInOrder(catalog[k]);
  // null where this language has no text, so the places stay the same.
  const texts = order.map((k) => catalog[k] ?? null);
  writeFileSync(join(out, `${code}.json`), JSON.stringify(texts));
  if (code === "zh") writeFileSync(join(out, "zh-Hant.json"), JSON.stringify(texts.map(traditional)));
  if (!isExtra.has(code)) totalMissing += missing;
  summary += `, ${code} ${Object.keys(catalog).length}${missing ? ` (${missing} missing)` : ""}`;
}

// Core texts (fault descriptions, value names, messages) by their English
// text, the way the Rust core looks them up. Only the demo car of the browser
// preview uses these; inside the app the backend translates them.
const coreFiles = (dir) =>
  readdirSync(dir)
    .filter((name) => /^core_.*\.json$/.test(name))
    .sort()
    .map((name) => join(dir, name));
const coreSource = [];
for (const file of coreFiles(join(root, "source"))) coreSource.push(...read(file));
// The English texts once, and per language a list in the same order, null where
// it has no text.
const coreEnglish = [...new Set(coreSource.map((entry) => entry.en))];
writeFileSync(join(out, "core-en.json"), JSON.stringify(coreEnglish));
for (const code of languages) {
  const byId = {};
  for (const file of coreFiles(join(root, code))) Object.assign(byId, read(file));
  const catalog = {};
  for (const entry of coreSource) {
    const text = byId[entry.id];
    if (typeof text === "string" && text !== "") catalog[entry.en] = RIGHT_TO_LEFT.includes(code) ? degreesInOrder(text) : text;
  }
  const texts = coreEnglish.map((en) => catalog[en] ?? null);
  writeFileSync(join(out, `core-${code}.json`), JSON.stringify(texts));
  if (code === "zh") writeFileSync(join(out, "core-zh-Hant.json"), JSON.stringify(texts.map(traditional)));
}

// The list of languages with a catalog, for the settings page and the loader.
writeFileSync(join(out, "languages.json"), JSON.stringify(["de", "en", ...languages, "zh-Hant"]));
writeFileSync(
  join(out, "extra-languages.json"),
  JSON.stringify(extras.map((l) => ({ code: l.code, nativeName: l.native, rightToLeft: l.rightToLeft === true, extra: true }))),
);
console.log(`i18n: ${source.length} texts, ${newTexts.length} new; ${summary}; core ${coreSource.length}`);

// In the CI (I18N_STRICT=1) a missing translation fails the build, so new
// interface texts get translated before they reach main.
const noEnglish = source.filter((e) => !e.plural && !e.en).map((e) => e.id);
if (process.env.I18N_STRICT === "1" && noEnglish.length > 0) {
  console.error(`i18n: interface texts without English: ${noEnglish.join(", ")} (translations/source/ui_*.json)`);
  process.exit(1);
}
if (process.env.I18N_STRICT === "1" && totalMissing > 0) {
  console.error(`i18n: ${totalMissing} interface translations are missing, see src/i18n/new-texts.json`);
  process.exit(1);
}
