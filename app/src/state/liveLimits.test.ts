// The limits listen to the live values only while there are some, and warn
// once with the name, the value and the limit.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { call } from "../api";
import type { LiveRow } from "../api";
import { emit } from "../api/mock/runtime";
import { shallowEqual } from "../lib/store";

const { toast, warningTone } = vi.hoisted(() => ({ toast: vi.fn(), warningTone: vi.fn() }));
vi.mock("../components/Toast", () => ({ toast }));
vi.mock("../lib/tone", () => ({ warningTone }));

import { hasLimits, limitStore, setLimit, setLimitSound } from "./liveLimits";

const row = (pid: number, value: number, text = ""): LiveRow => ({
  pid, name: "Coolant", unit: "°C", text, value, warn: false, time: 0, displayMin: 0, displayMax: 0,
});
const send = (...rows: LiveRow[]) => emit("live_values", { rows });

beforeEach(async () => {
  // The demo backend loads on first use; its events arrive from then on.
  await call("list_serial_ports").catch(() => undefined);
  setLimit(5, null);
  setLimitSound(true);
  vi.clearAllMocks();
});

describe("limits of live values", () => {
  it("warns with toast and tone, and stays quiet without a limit", () => {
    send(row(5, 120), row(5, 120));
    expect(toast).not.toHaveBeenCalled();
    setLimit(5, { high: 105 });
    send(row(5, 120));
    send(row(5, 121), row(6, 500));
    expect(toast).toHaveBeenCalledTimes(1);
    expect(toast.mock.calls[0]![0]).toMatch(/Coolant: 121,0 °C.*105 °C/);
    expect(warningTone).toHaveBeenCalledTimes(1);
    setLimit(5, null);
    send(row(5, 130), row(5, 130));
    expect(toast).toHaveBeenCalledTimes(1);
  });

  it("without sound only the message comes, and texts are no numbers", () => {
    setLimitSound(false);
    setLimit(5, { low: 10 });
    send(row(5, 0, "off"), row(5, 0, "off"));
    expect(toast).not.toHaveBeenCalled();
    send(row(5, 1), row(5, 1));
    expect(toast).toHaveBeenCalledTimes(1);
    expect(warningTone).not.toHaveBeenCalled();
  });

  it("a new limit is a change the pages see", () => {
    const before = limitStore.get().limits;
    setLimit(5, { high: 90 });
    const after = limitStore.get().limits;
    expect(shallowEqual(before, after)).toBe(false);
    expect(hasLimits(before)).toBe(false);
    expect(hasLimits(after)).toBe(true);
    setLimit(5, { high: 91 });
    expect(shallowEqual(after, limitStore.get().limits)).toBe(false);
  });

  // 0 l/100 km are endless km/l, and JSON keeps that as null.
  it("a limit that is no number warns neither now nor after the next start", async () => {
    const consumption = (value: number): LiveRow => ({ ...row(0x1f0009, value), unit: "km/l", name: "Consumption" });
    setLimit(5, { low: 10, high: Infinity });
    expect(limitStore.get().limits[5]).toEqual({ low: 10 });
    setLimit(5, { high: Infinity });
    expect(hasLimits(limitStore.get().limits)).toBe(false);
    setLimit(0x1f0009, { low: Infinity });
    send(consumption(12), consumption(12));
    expect(toast).not.toHaveBeenCalled();
    setLimit(0x1f0009, null);

    // What an earlier version has saved.
    const saved = JSON.stringify({ limits: [[5, { low: 10, high: null }], [6, { high: null }]], sound: true });
    vi.stubGlobal("localStorage", { getItem: () => saved, setItem: () => undefined });
    vi.resetModules();
    const fresh = await import("./liveLimits");
    vi.unstubAllGlobals();
    expect(fresh.limitStore.get().limits).toEqual({ 5: { low: 10 } });
  });
});
