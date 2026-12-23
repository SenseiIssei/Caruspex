// The sequence behind "Alles auslesen", with the demo car of the browser
// preview.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { call, on } from "../api";
import { emit } from "../api/mock/runtime";
import { NO_OBSERVATIONS, adviceInput } from "./advice";
import { readAllStore, readEverything, startReadAll, stopReading } from "./readAll";
import { session, startSession } from "./session";

const steps = () => readAllStore.get().steps;

beforeAll(async () => {
  startSession();
  startReadAll();
  await call("list_serial_ports").catch(() => undefined);
});

beforeEach(async () => {
  vi.useFakeTimers();
  await call("open_demo", { protocolOrder: "" });
  await vi.advanceTimersByTimeAsync(10_000);
  expect(session.get().connected).toBe(true);
});

afterEach(async () => {
  await call("close_adapter");
  await vi.runOnlyPendingTimersAsync();
  vi.useRealTimers();
});

describe("reading everything", () => {
  it("fills in the car, the faults and every unit in order", async () => {
    const order: string[] = [];
    const stop = readAllStore.subscribe(() => {
      const now = steps() && Object.entries(steps()!).find(([, state]) => state === "running");
      if (now && order.at(-1) !== now[0]) order.push(now[0]);
    });
    const reading = readEverything();
    await vi.advanceTimersByTimeAsync(120_000);
    await reading;
    stop();
    expect(order).toEqual(["car", "faults", "units"]);
    expect(steps()).toEqual({ car: "done", faults: "done", units: "done" });
    expect(readAllStore.get()).toMatchObject({ running: false, unit: null });
    expect(session.get().identity).not.toBeNull();
    expect(session.get().haveFaults).toBe(true);
    expect(session.get().udsEcus.length).toBeGreaterThan(1);
    // Airbag and ABS reach "what to do", not only the engine.
    const advice = await call("what_to_do", { input: adviceInput(NO_OBSERVATIONS) });
    expect(advice.items.map((i) => i.code)).toEqual(expect.arrayContaining(["P0171", "C0035", "B0001"]));
  });

  it("stops between two units and keeps what was read", async () => {
    let units = 0;
    const off = on("uds_ecu_result", () => {
      if (++units === 1) stopReading();
    });
    const reading = readEverything();
    await vi.advanceTimersByTimeAsync(120_000);
    await reading;
    off();
    expect(steps()).toEqual({ car: "done", faults: "done", units: "stopped" });
    expect(readAllStore.get()).toMatchObject({ running: false, stopping: false });
    expect(session.get().udsEcus).toHaveLength(1);
  });

  it("asks nothing more when cancel comes before the units", async () => {
    let scans = 0;
    const off = [on("uds_scan_started", () => scans++), on("faults", () => stopReading())];
    const reading = readEverything();
    await vi.advanceTimersByTimeAsync(120_000);
    await reading;
    for (const stop of off) stop();
    expect(scans).toBe(0);
    expect(steps()?.units).toBe("stopped");
  });

  it("forgets the run when the connection ends", async () => {
    const off = on("uds_scan_started", () => void call("close_adapter"));
    const reading = readEverything();
    await vi.advanceTimersByTimeAsync(120_000);
    await reading;
    off();
    expect(readAllStore.get()).toMatchObject({ steps: null, running: false });
    // The next car can be read.
    await call("open_demo", { protocolOrder: "" });
    await vi.advanceTimersByTimeAsync(10_000);
    const again = readEverything();
    await vi.advanceTimersByTimeAsync(120_000);
    await again;
    expect(steps()?.units).toBe("done");
  });

  it("says why the units of a car without CAN cannot be asked", async () => {
    const note = "This car does not speak CAN.";
    const off = on("uds_scan_started", () => {
      emit("uds_scan_finished", { present: 0, withFaults: 0, cancelled: false, note });
    });
    const reading = readEverything();
    await vi.advanceTimersByTimeAsync(120_000);
    await reading;
    off();
    expect(steps()).toEqual({ car: "done", faults: "done", units: "failed" });
    expect(readAllStore.get().unitsNote).toBe(note);
  });
});
