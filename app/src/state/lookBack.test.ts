// The look back listens to every page that measures, here with the rows of
// the demo backend replaced by known ones.
import { describe, expect, it, vi } from "vitest";
import { call } from "../api";
import { emit, link } from "../api/mock/runtime";
import type { LiveRow } from "../api";
import { startLive, stopLive } from "./liveRun";
import { lookBack, startLookBack } from "./lookBack";

const row = (time: number, value: number, text = ""): LiveRow => ({ pid: 0x6666, name: "Test", unit: "V", text, value, warn: false, time, displayMin: 0, displayMax: 0 });
const mine = () => {
  const last = lookBack.last();
  return Array.from({ length: last.length }, (_, i) => last.at(i)).filter((s) => s.pid === 0x6666).map((s) => s.value);
};

describe("the look back", () => {
  it("fills while a page measures, stays afterwards and ends with the next car", async () => {
    startLookBack();
    await call("open_demo", { protocolOrder: "6" });
    await vi.waitFor(() => expect(link.connected).toBe(true), 5000);
    emit("live_values", { rows: [row(1, 11)] });
    expect(mine()).toEqual([]);
    await startLive("drive", [0x0d]);
    // A status text has no number worth keeping.
    emit("live_values", { rows: [row(2, 12), row(2.1, 0, "closed loop")] });
    await stopLive("drive");
    emit("live_values", { rows: [row(3, 13)] });
    expect(mine()).toEqual([12]);
    await call("close_adapter");
    expect(mine()).toEqual([12]);
    await call("open_demo", { protocolOrder: "6" });
    // A new connection keeps the look back until another car is there.
    await new Promise((resolve) => setTimeout(resolve, 200));
    expect(lookBack.empty).toBe(false);
    emit("car_switched", { car: "other", previous: "", trip: null });
    expect(lookBack.empty).toBe(true);
    await call("close_adapter");
  }, 20_000);
});
