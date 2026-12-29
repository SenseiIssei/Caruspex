// Every text the interface asks for is in the catalogs. gen-i18n.mjs only sees
// that the listed texts are translated: one that nobody listed, or listed
// under another context, stayed German in every language.
import { expect, it } from "vitest";

const CODE = import.meta.glob<string>(["../**/*.{ts,tsx}", "!../**/*.test.{ts,tsx}", "!./index.ts"], { query: "?raw", import: "default", eager: true });
const LISTS = import.meta.glob<string>(["./new-texts.json", "./new-texts/*.json", "../../../translations/source/ui_*.json"], { query: "?raw", import: "default", eager: true });

function listed(): Set<string> {
  const out = new Set<string>();
  for (const list of Object.values(LISTS)) {
    for (const e of JSON.parse(list) as { context: string; de: string }[]) out.add(`${e.context}|${e.de}`);
  }
  return out;
}

// "pages/garage/CarCard" for a path of the glob above, which starts here in
// src/i18n; `from` is the file that imports it.
function moduleName(path: string, from = "i18n/here"): string {
  const parts = from.split("/").slice(0, -1);
  for (const p of path.replace(/\.tsx?$/, "").split("/")) {
    if (p === "..") parts.pop();
    else if (p !== ".") parts.push(p);
  }
  return parts.join("/");
}

// The names a file gives to contexts ("caruspex::...") and to translators.
interface Names {
  contexts: Map<string, string>;
  translators: Map<string, string>;
}

function namesIn(code: string): Names {
  const contexts = new Map<string, string>();
  const translators = new Map<string, string>();
  for (const m of code.matchAll(/const (\w+)(?:: string)? = "(caruspex::\w+|Q[A-Z]\w+)"/g)) contexts.set(m[1]!, m[2]!);
  for (const m of code.matchAll(/const (\w+) = translator\((?:"([^"]+)"|(\w+))\)/g)) {
    const context = m[2] ?? contexts.get(m[3]!);
    if (context) translators.set(m[1]!, context);
  }
  return { contexts, translators };
}

// The arguments of a call, from behind its opening bracket.
function callArguments(code: string, from: number): string[] {
  const args: string[] = [];
  let start = from;
  let depth = 0;
  for (let i = from; i < code.length; i++) {
    const c = code[i]!;
    if (c === '"' || c === "'" || c === "`") {
      for (i++; i < code.length && code[i] !== c; i++) if (code[i] === "\\") i++;
    } else if ("([{".includes(c)) depth++;
    else if (depth > 0 && ")]}".includes(c)) depth--;
    else if (depth === 0 && (c === "," || c === ")")) {
      args.push(code.slice(start, i).trim());
      start = i + 1;
      if (c === ")") break;
    }
  }
  return args;
}

const STRING = '"(?:[^"\\\\\\n]|\\\\.)*"';
const JOINED = `${STRING}(?:\\s*\\+\\s*${STRING})*`;

// The German texts an argument can stand for: one text, also in pieces, or
// the two sides of a condition. A variable says nothing here.
function textsOf(argument: string): string[] {
  const whole = new RegExp(`^${JOINED}$`).test(argument);
  const parts = whole ? [argument] : [...argument.matchAll(new RegExp(`[?:]\\s*(${JOINED})`, "g"))].map((m) => m[1]!);
  return parts.map((p) => [...p.matchAll(new RegExp(STRING, "g"))].map((m) => JSON.parse(m[0]) as string).join("")).filter(Boolean);
}

it("every text the interface asks for is in the catalogs", () => {
  const known = listed();
  const code = new Map(Object.entries(CODE).map(([path, text]) => [moduleName(path), text]));
  const names = new Map([...code].map(([f, text]) => [f, namesIn(text)]));

  let texts = 0;
  const missing: string[] = [];
  for (const [file, text] of code) {
    const { contexts, translators } = names.get(file)!;
    for (const m of text.matchAll(/import \{([^}]*)\} from "(\.[^"]+)"/g)) {
      const path = moduleName(m[2]!, file);
      const from = names.get(path) ?? names.get(`${path}/index`);
      for (const name of m[1]!.split(",")) {
        const [theirs = "", mine = theirs] = name.trim().split(" as ");
        const context = from?.contexts.get(theirs);
        const translator = from?.translators.get(theirs);
        if (context) contexts.set(mine, context);
        if (translator) translators.set(mine, translator);
      }
    }
    const calls = new RegExp(`(?<![\\w.$])(${["t", "tn", ...translators.keys()].join("|")})(?:\\.n)?\\(`, "g");
    for (const m of text.matchAll(calls)) {
      const args = callArguments(text, m.index + m[0].length);
      let context = translators.get(m[1]!);
      if (!context) {
        const first = args.shift() ?? "";
        context = first.startsWith('"') ? first.slice(1, -1) : contexts.get(first);
      }
      if (!context) continue;
      for (const de of textsOf(args[0] ?? "")) {
        texts++;
        if (!known.has(`${context}|${de}`)) missing.push(`${file}: ${context}|${de}`);
      }
    }
  }
  expect(missing).toEqual([]);
  // The search itself still finds the calls.
  expect(texts).toBeGreaterThan(2000);
});
