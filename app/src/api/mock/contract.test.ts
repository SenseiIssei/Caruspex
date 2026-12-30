// The browser demo answers every command of the contract: one it does not know
// is a page that waits for nothing.
import { expect, it, vi } from "vitest";
import app from "../../../package.json";
import contract from "../contract.ts?raw";

vi.hoisted(() => {
  vi.stubGlobal("location", { search: "" });
  vi.stubGlobal("window", { location: { search: "" }, addEventListener: () => undefined });
});

import { handlers } from "./index";
import { link, subscribe } from "./runtime";

it("answers every command of the contract", () => {
  const commands = [...contract.matchAll(/^ {2}([a-z0-9_]+): Cmd</gm)].map((m) => m[1]!);
  expect(commands.length).toBeGreaterThan(150);
  expect(commands.filter((name) => !(name in handlers))).toEqual([]);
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
