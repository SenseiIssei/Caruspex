// public/old-webview.js: the page for a system whose browser part is too old.
import { expect, it, vi } from "vitest";
import source from "../public/old-webview.js?raw";
import { LANGUAGES } from "./i18n";


/** What stands on the page after the start, null for nothing. */
function shown(language: string, agent: string, object: object = {}, filled = false): string | null {
  vi.useFakeTimers();
  let text: string | null = null;
  const root = { firstChild: filled ? {} : null, appendChild: (p: { text: string }) => (text = p.text) };
  const element = () => ({ style: {}, text: "", appendChild(node: string) { this.text = node; } });
  const document = { getElementById: () => root, createElement: element, createTextNode: (t: string) => t, documentElement: { style: {} }, body: { style: {} } };
  const window: { onload?: () => void } = {};
  new Function("window", "document", "navigator", "Object", source)(window, document, { language, userAgent: agent }, object);
  window.onload?.();
  vi.runAllTimers();
  vi.useRealTimers();
  return text;
}

it("says it in every language of the app", () => {
  const all = LANGUAGES.filter((l) => l.code !== "auto" && !l.extra).map((l) => shown(l.code, "Linux; Android 8.0.0")!);
  expect(all.every((t) => t.includes("WebView"))).toBe(true);
  expect(new Set(all).size).toBe(all.length);
  expect(shown("zh-TW", "Android")).toContain("較新");
  expect(shown("sv-SE", "Android")).toContain("needs a newer");
  expect(shown("de-DE", "iPhone")).toContain("zu alt");
});

it("stays away when the app runs", () => {
  expect(shown("en", "Android", { hasOwn: () => true })).toBeNull();
  expect(shown("en", "Android", {}, true)).toBeNull();
});

it("uses nothing an old browser cannot read", () => {
  const code = source.replace(/"[^"]*"/g, "").replace(/\/\/.*/g, "");
  expect(code).not.toMatch(/=>|\?\.|\?\?|`|\b(let|const|class|async)\b/);
});
