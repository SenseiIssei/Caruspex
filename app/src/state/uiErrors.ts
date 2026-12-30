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

export function describeError(error: unknown): string {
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
