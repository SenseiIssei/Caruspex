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

it("answers every command of the contract", () => {
  const commands = [...contract.matchAll(/^ {2}([a-z0-9_]+): Cmd</gm)].map((m) => m[1]!);
  expect(commands.length).toBeGreaterThan(150);
  expect(commands.filter((name) => !(name in handlers))).toEqual([]);
});

it("says the version of the app", async () => {
  const info = await handlers.app_info!({});
  expect(info.version).toBe(app.version);
});
