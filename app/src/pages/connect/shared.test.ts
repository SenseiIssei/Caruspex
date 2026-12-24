import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { initialMode, rememberMode } from "./shared";

beforeEach(() => {
  const stored = new Map<string, string>();
  vi.stubGlobal("localStorage", { getItem: (k: string) => stored.get(k) ?? null, setItem: (k: string, v: string) => stored.set(k, v) });
});
afterEach(() => vi.unstubAllGlobals());

test("a remembered way wins only where the system has it", () => {
  expect([initialMode("desktop"), initialMode("android"), initialMode("ios")]).toEqual(["cable", "ble", "ble"]);
  rememberMode("wifi");
  expect([initialMode("desktop"), initialMode("android"), initialMode("ios")]).toEqual(["wifi", "wifi", "wifi"]);
  rememberMode("cable");
  expect(initialMode("ios")).toBe("ble");
  expect(initialMode("android")).toBe("cable");
  rememberMode("enet");
  expect([initialMode("desktop"), initialMode("android"), initialMode("ios")]).toEqual(["enet", "ble", "ble"]);
  // A CAN interface on the Wi-Fi works from a phone as well.
  rememberMode("can");
  expect([initialMode("desktop"), initialMode("android"), initialMode("ios")]).toEqual(["can", "can", "can"]);
});
