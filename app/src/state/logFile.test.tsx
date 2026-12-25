// Issue 365: the box for the log file was ticked, no file was chosen, and
// nothing was written without a word about it.
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

// Rendering to text has no live store.
vi.mock("../lib/store", async (original) => ({
  ...(await original<typeof import("../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));

import { DEFAULT_SETTINGS } from "../api";
import SettingsPage from "../pages/SettingsPage";
import { tickLogFile } from "./logFile";
import { settingsStore } from "./session";

const none = { logToFile: false, logPath: "" };

it("asks for a file when none is chosen yet, and then writes to it", async () => {
  expect(await tickLogFile(true, none, async () => "/docs/caruspex.log")).toEqual({ logToFile: true, logPath: "/docs/caruspex.log" });
});

it("stays off when the choice is cancelled", async () => {
  expect(await tickLogFile(true, none, async () => null)).toBeNull();
});

it("asks nothing when a file is known, or when it is switched off", async () => {
  const pick = vi.fn(async () => "/other.log");
  expect(await tickLogFile(true, { logToFile: false, logPath: "/a.log" }, pick)).toEqual({ logToFile: true, logPath: "/a.log" });
  expect(await tickLogFile(false, { logToFile: true, logPath: "/a.log" }, pick)).toEqual({ logToFile: false, logPath: "/a.log" });
  expect(pick).not.toHaveBeenCalled();
});

const boxTicked = (logPath: string): boolean => {
  settingsStore.set({ values: { ...DEFAULT_SETTINGS, proMode: true, logRaw: false, logToFile: true, logPath } });
  const html = renderToStaticMarkup(<SettingsPage />);
  const label = html.slice(0, html.indexOf("Zusätzlich in eine Datei schreiben"));
  expect(label).not.toBe("");
  return /checked=""/.test(label.slice(label.lastIndexOf("<input")));
};

it("shows the box ticked only when there is a file to write to", () => {
  expect(boxTicked("/a.log")).toBe(true);
  // Settings saved by an older version.
  expect(boxTicked("")).toBe(false);
});
