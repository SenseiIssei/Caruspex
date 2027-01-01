// Several pages read live values through one loop of the backend, here the
// one of the demo backend.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { call, on } from "../api";
import { emit, link } from "../api/mock/runtime";
import { startTripValues } from "../pages/TripPage";
import { FUEL_ECONOMY_TIME_WINDOW_KEY } from "./derivedValues";
import { changeLive, liveRunning, readAlong, startLive, stopLive } from "./liveRun";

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

  it("keeps the own values of every page when a trip starts", async () => {
    readAlong([0x100002]);
    await startLive("ev", [0x0d], { custom: [0x100001] });
    await startTripValues();
    expect([...link.customKeys].sort()).toEqual([0x100001, 0x100002, FUEL_ECONOMY_TIME_WINDOW_KEY].sort());
    await stopLive("ev");
    expect([...link.customKeys].sort()).toEqual([0x100002, FUEL_ECONOMY_TIME_WINDOW_KEY].sort());
    readAlong([]);
    await stopLive("trip");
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

  it("leaves no own values running when it is stopped while it starts", async () => {
    await Promise.all([startLive("ev", [0x0d], { custom: [0x100001] }), stopLive("ev")]);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(link.liveTimer).toBe(0);
    expect(link.customKeys).toEqual([]);
  });

  it("survives a stop right before the next start", async () => {
    await startLive("live", [0x0c]);
    await Promise.all([stopLive("live"), startLive("live", [0x0d])]);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(liveRunning("live")).toBe(true);
    expect(link.livePids).toEqual([0x0d]);
  });
});

describe("a busy backend that reports late", () => {
  it("does not take the measurement away from the page that started last", async () => {
    // Start, stop, start while a job runs: the reports of all three come
    // after the last one was asked for.
    const late: { running: boolean; run: number }[] = [];
    let hold = true;
    const stop = on("live_state", (state) => {
      if (hold) late.push({ ...state });
    });
    await startLive("drive", [0x0c]);
    await stopLive("drive");
    await startLive("trip", [0x0d]);
    hold = false;
    stop();
    expect(late.map((s) => s.running)).toContain(false);
    for (const state of late) emit("live_state", state);
    expect(liveRunning("trip")).toBe(true);
    await stopLive("trip");
    expect(link.liveTimer).toBe(0);
  });
});

describe("the live measurement after a lost link that came back by itself", () => {
  const lose = () => {
    emit("closed", { lost: "out of range" });
    link.livePids = [];
    link.customKeys = [];
  };
  const back = (again: boolean) => emit("connected", { adapter: "", transport: "", protocol: "", again });

  it("goes on with the same values for every page that read them", async () => {
    await startLive("live", [0x0c], { custom: [0x100001] });
    await startLive("xray", [0x05]);
    lose();
    expect(liveRunning("live")).toBe(false);
    back(true);
    expect(liveRunning("live")).toBe(true);
    expect(liveRunning("xray")).toBe(true);
    await vi.waitFor(() => expect(link.livePids).toEqual([0x0c, 0x05]));
    await vi.waitFor(() => expect(link.customKeys).toEqual([0x100001]));
    // Only once: the next connection starts nothing.
    await stopLive("live");
    await stopLive("xray");
    back(true);
    expect(liveRunning("live")).toBe(false);
  });

  it("does not take up a trip or a timed run again", async () => {
    await startLive("trip", [0x0d]);
    await startLive("performance", [0x0d], { alone: true });
    expect(link.watchAllowed).toBe(false);
    await startLive("live", [0x0c]);
    lose();
    back(true);
    expect(liveRunning("trip")).toBe(false);
    expect(liveRunning("performance")).toBe(false);
    await vi.waitFor(() => expect(link.livePids).toEqual([0x0c]));
    expect(link.watchAllowed).toBe(true);
  });

  it("follows what the page was told while the link was gone", async () => {
    await startLive("gauges", [0x0c]);
    await startLive("xray", [0x05]);
    lose();
    await changeLive("gauges", [0x0d]);
    await stopLive("xray");
    back(true);
    expect(liveRunning("xray")).toBe(false);
    await vi.waitFor(() => expect(link.livePids).toEqual([0x0d]));
  });

  it("stays off after a stop, a disconnect and a connection by hand", async () => {
    await startLive("live", [0x0c]);
    await stopLive("live");
    lose();
    back(true);
    expect(liveRunning("live")).toBe(false);

    await startLive("live", [0x0c]);
    emit("closed", {});
    back(true);
    expect(liveRunning("live")).toBe(false);

    await startLive("live", [0x0c]);
    lose();
    back(false);
    expect(liveRunning("live")).toBe(false);
  });

  it("preserves custom keys and alone mode when changeLive updates standard PIDs", async () => {
    await startLive("live", [0x0c], { custom: [0x100001], alone: true });
    await changeLive("live", [0x0d]);
    expect(link.livePids).toEqual([0x0d]);
    expect(link.customKeys).toEqual([0x100001]);
    expect(link.watchAllowed).toBe(false);
    await stopLive("live");
  });
});
