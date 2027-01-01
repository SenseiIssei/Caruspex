// Errors of the interface itself, for the history in a problem report.
// Without this a page that broke left no trace anywhere.
import type { RootOptions } from "react-dom/client";
import { noteStep } from "./noteStep";

// So many different ones in a run. An error in a loop comes again and again
// and must not push the exchanges with the car out of the history.
const MOST = 20;
const told = new Set<string>();

// Where it happened: the first places of the call chain, without the address
// the interface is loaded from. The interface is built into few lines, so the
// column says where; in groups, or it would be cut out as a serial number.
function places(stack: string): string {
  const found = [...stack.matchAll(/([\w.-]+\.(?:js|tsx?|mjs))(?:\?[^:\s)]*)?:(\d+):(\d+)/g)].slice(0, 4);
  return found.map(([, file, line, column]) => `${file}:${line}:${column.replace(/\B(?=(\d{3})+$)/g, "_")}`).join(" < ");
}

// Something thrown that is no error would only read "[object Object]". Its kind,
// its message and the names of its fields say what it was; the other values stay
// out, nobody knows what is in them.
function describeThing(thing: object): string {
  const { constructor, message } = thing as { constructor?: { name?: unknown }; message?: unknown };
  const kind = typeof constructor?.name === "string" && constructor.name ? constructor.name : "Object";
  const said = typeof message === "string" && message ? `: ${message.slice(0, 200)}` : "";
  return `${kind}${said} {${Object.keys(thing).slice(0, 10).join(", ").slice(0, 200)}}`;
}

export function describeError(error: unknown): string {
  if (typeof error === "object" && error !== null && !(error instanceof Error)) return describeThing(error);
  if (!(error instanceof Error)) return String(error).slice(0, 300);
  const at = places(error.stack ?? "");
  return `${error.name}: ${error.message.slice(0, 300)}${at ? ` at ${at}` : ""}`;
}

export function noteError(error: unknown): void {
  const text = describeError(error);
  if (told.has(text) || told.size >= MOST) return;
  told.add(text);
  noteStep(`interface error: ${text}`);
}

// React tells its own errors only here.
export const rootOptions: RootOptions = {
  onCaughtError: noteError,
  onUncaughtError: (error) => {
    console.error(error);
    noteError(error);
  },
};

// Before anything else of the interface.
export function startUiErrors(): void {
  // Without an error it is one of a resource or of a script elsewhere.
  window.addEventListener("error", ({ error, message }) => noteError(error ?? message));
  window.addEventListener("unhandledrejection", ({ reason }) => noteError(reason));
}
