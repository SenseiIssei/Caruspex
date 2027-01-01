// A new car is read out without a press, with the demo car of the browser
// preview.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { call } from "../api";
import { navStore } from "../shell/nav";
import type { PageId } from "../shell/pages";
import { isNewCar, startAutoRead } from "./autoRead";
import { readAllStore, startReadAll } from "./readAll";
import { session, startSession } from "./session";

const open = (page: PageId) => navStore.set({ page });
const connect = async () => {
  await call("open_demo", { protocolOrder: "" });
  await vi.advanceTimersByTimeAsync(4000);
};

beforeAll(async () => {
  startSession();
  startReadAll();
  await call("list_serial_ports").catch(() => undefined);
  startAutoRead();
});

beforeEach(() => {
  vi.useFakeTimers();
  open("start");
});

afterEach(async () => {
  await call("close_adapter");
  await vi.runOnlyPendingTimersAsync();
  vi.useRealTimers();
});

// In this order: the last one is the only run that gets to its end.
describe("reading a new car by itself", () => {
  it("makes way for another page and goes on afterwards", async () => {
    await connect();
    expect(readAllStore.get()).toMatchObject({ running: true, byItself: true });
    open("values");
    await vi.advanceTimersByTimeAsync(10_000);
    expect(readAllStore.get()).toMatchObject({ running: false, madeWay: true, steps: { units: "stopped" } });
    open("start");
    await vi.advanceTimersByTimeAsync(120_000);
    expect(readAllStore.get()).toMatchObject({ running: false, madeWay: false, steps: { units: "done" } });
  });

  it("does it once for each car", async () => {
    await connect();
    await vi.advanceTimersByTimeAsync(20_000);
    expect(readAllStore.get().running).toBe(false);
    expect(readAllStore.get().steps).toBeNull();
  });
});

describe("a new car", () => {
  const car = () => ({
    ...session.get(), connected: true, port: "elm327", vin: "WVWZZZ1KZ6W000001", carId: "other", connectedAt: "2027-01-01T10:00:00",
    identity: { known: true, codeBrand: "Volkswagen" } as never,
  });
  it("needs a known brand, because of its alarm", () => {
    expect(isNewCar(car())).toBe(true);
    expect(isNewCar({ ...car(), identity: { known: false, codeBrand: "" } as never })).toBe(false);
    expect(isNewCar({ ...car(), identity: { known: true, codeBrand: "" } as never })).toBe(false);
    expect(isNewCar({ ...car(), vin: "" })).toBe(false);
  });
  it("is no truck and not on the slow K line", () => {
    expect(isNewCar({ ...car(), j1939: true })).toBe(false);
    expect(isNewCar({ ...car(), port: "kkl" })).toBe(false);
  });
});
