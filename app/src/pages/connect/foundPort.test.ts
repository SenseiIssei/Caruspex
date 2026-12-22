import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { SerialPortInfo } from "../../api";
import { rememberMode, takeFoundPort, type Mode } from "./shared";

const kept = new Map<string, string>();
const remembered = () => kept.get("caruspex.connect.mode");

beforeEach(() => {
  kept.clear();
  vi.stubGlobal("localStorage", { getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => kept.set(k, v) });
});
afterEach(() => vi.unstubAllGlobals());

const ports = [{ device: "COM5" }] as SerialPortInfo[];

test("an adapter found on a port switches from the remembered Bluetooth to the cable", () => {
  rememberMode("ble");
  let mode: Mode = "ble";
  let port = "";
  const set = { mode: (m: Mode) => (mode = m), port: (d: string) => (port = d) };

  // Unplugged again before the list was read: nothing changes.
  takeFoundPort(ports, "COM9", set);
  expect([mode, port, remembered()]).toEqual(["ble", "", "ble"]);

  takeFoundPort(ports, "COM5", set);
  expect([mode, port, remembered()]).toEqual(["cable", "COM5", "cable"]);
});
