// The browser demo answers every command of the contract: one it does not know
// is a page that waits for nothing.
import { expect, it, vi } from "vitest";
import app from "../../../package.json";
import contract from "../contract.ts?raw";
import type { AdapterRow } from "../types";

vi.hoisted(() => {
  vi.stubGlobal("location", { search: "" });
  vi.stubGlobal("window", { location: { search: "" }, addEventListener: () => undefined });
});

import { setCoreLanguage } from "./core";
import { handlers } from "./index";
import { link, subscribe } from "./runtime";

it("answers every command of the contract", () => {
  const commands = [...contract.matchAll(/^ {2}([a-z0-9_]+): Cmd</gm)].map((m) => m[1]!);
  expect(commands.length).toBeGreaterThan(150);
  // Only an app built for developers has the demo clock, a browser never asks for it.
  const inTheApp = commands.filter((name) => !name.startsWith("demo_clock_"));
  expect(inTheApp.filter((name) => !(name in handlers))).toEqual([]);
});

it("says the version of the app", async () => {
  const info = await handlers.app_info!({});
  expect(info.version).toBe(app.version);
});

it("names the software of both control units on the self-tests page", async () => {
  vi.useFakeTimers();
  link.connected = true;
  let calibration = "";
  const off = subscribe("identity", (id) => (calibration = id.calibration));
  await handlers.read_monitors!({});
  await vi.runAllTimersAsync();
  off();
  link.connected = false;
  vi.useRealTimers();
  expect(calibration).toBe("CX5EM21A0417, CX6AT21B0203");
});

it("explains the adapter in the language of the reader", async () => {
  await setCoreLanguage("fr");
  vi.useFakeTimers();
  link.connected = true;
  let row: AdapterRow | undefined;
  const off = subscribe("adapter_report", (event) => (row = event.row));
  const done = handlers.probe_adapter!({});
  await vi.runAllTimersAsync();
  await done;
  off();
  link.connected = false;
  vi.useRealTimers();
  await setCoreLanguage("de");
  expect(row!.verdict).toMatch(/^Probablement un clone : .* ELM327 v1\.4\.$/);
  expect(row!.facts).toContain("ATI indique : ELM327 v1.5");
  expect([...row!.facts, ...row!.speedTips].filter((text) => /%\d|\b(the|reports|average)\b/i.test(text))).toEqual([]);
});
