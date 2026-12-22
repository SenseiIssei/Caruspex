// Several pages read live values through one loop of the backend, here the
// one of the demo backend.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { call, on } from "../api";
import { link } from "../api/mock/runtime";
import { liveRunning, startLive, stopLive } from "./liveRun";

const ended: boolean[] = [];

beforeAll(() => void on("live_state", ({ running }) => ended.push(running)));

beforeEach(async () => {
  await call("open_demo", { protocolOrder: "6" });
  await vi.waitFor(() => expect(link.connected).toBe(true), 5000);
  ended.length = 0;
});

afterEach(() => call("close_adapter"));

describe("the live measurement of several pages", () => {
  it("goes on for the trip when the driving mode is left", async () => {
    await startLive("trip", [0x0d, 0x10]);
    await startLive("drive", [0x0d, 0x0c]);
    expect(link.livePids).toEqual([0x0d, 0x10, 0x0c]);
    await stopLive("drive");
    expect(link.livePids).toEqual([0x0d, 0x10]);
    expect(link.liveTimer).not.toBe(0);
    expect(liveRunning("trip")).toBe(true);
    await stopLive("trip");
    expect(link.liveTimer).toBe(0);
  });

  it("is over for every page when a check needed the adapter", async () => {
    await startLive("trip", [0x0d]);
    await startLive("ev", [], { custom: [0x100001] });
    void call("run_health_check", { seconds: 0 });
    await vi.waitFor(() => expect(ended).toContain(false), 2000);
    expect(liveRunning("trip")).toBe(false);
    expect(liveRunning("ev")).toBe(false);
  });

  it("reads the speed alone while a run is timed", async () => {
    await startLive("trip", [0x0d, 0x10]);
    await startLive("performance", [0x0d], { alone: true });
    expect(link.livePids).toEqual([0x0d]);
    await stopLive("performance");
    expect(link.livePids).toEqual([0x0d, 0x10]);
  });

  it("survives a stop right before the next start", async () => {
    await startLive("live", [0x0c]);
    await Promise.all([stopLive("live"), startLive("live", [0x0d])]);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(liveRunning("live")).toBe(true);
    expect(link.livePids).toEqual([0x0d]);
  });
});
