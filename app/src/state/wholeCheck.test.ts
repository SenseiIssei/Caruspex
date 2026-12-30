// "Auto komplett prüfen" with the demo car of the browser preview: the order
// of the steps, the car that moves, and a connection that fails or breaks.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { backend, call, on } from "../api";
import { handlers } from "../api/mock";
import { emit } from "../api/mock/runtime";
import { outcome } from "../shell/WholeCheckDialog";
import { readAllStore, startReadAll } from "./readAll";
import { session, startSession } from "./session";
import { checkWholeCar, giveUp } from "./wholeCheck";
import { connectBy, forgetWay, wholeCheckStore } from "./wholeCheckOpen";

beforeAll(async () => {
  startSession();
  startReadAll();
  await call("list_serial_ports").catch(() => undefined);
});

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(async () => {
  vi.restoreAllMocks();
  forgetWay();
  wholeCheckStore.set({ open: false });
  await call("close_adapter");
  await vi.runOnlyPendingTimersAsync();
  vi.useRealTimers();
});

async function connected() {
  await call("open_demo", { protocolOrder: "" });
  await vi.advanceTimersByTimeAsync(10_000);
  expect(session.get().connected).toBe(true);
}

// The commands the interface sends from now on.
function commands(): string[] {
  const used: string[] = [];
  const real = backend.call.bind(backend);
  vi.spyOn(backend, "call").mockImplementation(((name: string, ...args: []) => {
    used.push(name);
    return (real as (name: string, ...args: unknown[]) => Promise<never>)(name, ...args);
  }) as typeof backend.call);
  return used;
}

async function finished() {
  const check = checkWholeCar();
  await vi.advanceTimersByTimeAsync(300_000);
  return check;
}

describe("the check of the whole car", () => {
  it("goes through everything and only reads", async () => {
    await connected();
    const used = commands();
    const search = vi.spyOn(handlers, "scan_uds");
    const result = await finished();
    // Every address, whatever an earlier search of this car found.
    expect(search.mock.calls.map(([args]) => args)).toMatchObject([{ full: true, known: [] }]);
    expect(result.run.steps).toEqual({ adapter: "done", car: "done", values: "done", faults: "done", units: "done" });
    expect(result).toMatchObject({ connected: true, moved: false });
    expect(result.units).toBeGreaterThan(1);
    expect(readAllStore.get().running).toBe(false);
    expect(used[0]).toBe("check_begin");
    expect(used.at(-1)).toBe("check_finish");
    expect(used.filter((name) => /clear|write|adaptation|actuator|raw/.test(name))).toEqual([]);
    for (const line of ["Adapter test: done", "Every control unit: done", "Control units that answered:", "Fault codes: "]) expect(result.file.report).toContain(line);
    expect(outcome(result)).toContain("Steuergeräte haben geantwortet. Alles ließ sich lesen.");
  });

  it("asks nothing more once the car moves", async () => {
    await connected();
    let asked = 0;
    vi.spyOn(handlers, "check_standing").mockImplementation(() => emit("check_standing", { moving: ++asked > 2, known: true }));
    let scans = 0;
    const off = on("uds_scan_started", () => scans++);
    const result = await finished();
    off();
    expect(result.run.steps).toEqual({ adapter: "done", car: "done", values: "stopped", faults: "stopped", units: "stopped" });
    expect(result.moved).toBe(true);
    expect([asked, scans]).toEqual([3, 0]);
    expect(result.file.report).toContain("Stopped because the car moved.");
    expect(outcome(result)).toContain("Das Auto fährt");
  });

  it("tries the last way once more and makes a file of a failure too", async () => {
    connectBy(() => void setTimeout(() => emit("failed", { error: "nobody there", link: "serial" }), 50));
    await vi.advanceTimersByTimeAsync(100);
    const result = await finished();
    expect(result.run.steps).toMatchObject({ connect: "failed", adapter: "stopped", units: "stopped" });
    expect(result.connected).toBe(false);
    expect(result.file.report).toContain("Connecting: failed");
    expect(outcome(result)).toContain("keine Verbindung");
  });

  it("connects first and keeps its steps when that works", async () => {
    connectBy(() => void call("open_demo", { protocolOrder: "" }));
    await vi.advanceTimersByTimeAsync(10_000);
    await call("close_adapter");
    await vi.advanceTimersByTimeAsync(1000);
    const result = await finished();
    expect(result.run.steps).toMatchObject({ connect: "done", adapter: "done", units: "done" });
  });

  it("keeps what was found when the connection breaks", async () => {
    await connected();
    let units = 0;
    const off = on("uds_ecu_result", () => {
      if (++units === 2) void call("close_adapter");
    });
    const result = await finished();
    off();
    expect(result.run.steps).toMatchObject({ faults: "done", units: "failed" });
    expect(result.units).toBeGreaterThan(0);
    // Nothing of it is left for the next car.
    expect(readAllStore.get()).toMatchObject({ steps: null, running: false });
  });

  it("ends when it is given up", async () => {
    await connected();
    const used = commands();
    const check = checkWholeCar();
    await vi.advanceTimersByTimeAsync(300);
    giveUp();
    await vi.advanceTimersByTimeAsync(300_000);
    const { run } = await check;
    expect(run.steps?.units).toBe("stopped");
    expect(used).toContain("check_forget");
  });
});
