import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { SerialPortInfo } from "../../api";
import { initialMode, rememberMode, takeFoundPort, type Mode } from "./shared";

beforeEach(() => {
  const kept = new Map<string, string>();
  vi.stubGlobal("localStorage", { getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => kept.set(k, v) });
});
afterEach(() => vi.unstubAllGlobals());

const ports = [{ device: "COM5" }] as SerialPortInfo[];

test("an adapter found on a port switches from the remembered Bluetooth to the cable", () => {
  rememberMode("ble");
  let mode: Mode = initialMode(false);
  let port = "";
  const set = { mode: (m: Mode) => (mode = m), port: (d: string) => (port = d) };
  expect(mode).toBe("ble");

  // Unplugged again before the list was read: nothing changes.
  takeFoundPort(ports, "COM9", set);
  expect([mode, port, initialMode(false)]).toEqual(["ble", "", "ble"]);

  takeFoundPort(ports, "COM5", set);
  expect([mode, port, initialMode(false)]).toEqual(["cable", "COM5", "cable"]);
});
