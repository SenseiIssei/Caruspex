// The switches of the owner all the way to the demo backend.
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { call } from "../api";
import { link } from "../api/mock/runtime";
import { garageStore, setOwnValues } from "./garage";
import { startLive, stopLive } from "./liveRun";
import { cleanOwnValues, refOf, startOwnValues, switchValue } from "./ownValues";
import { live, session, startSession } from "./session";

const none = cleanOwnValues(null);
const car = () => session.get().carId || session.get().vin;

beforeAll(async () => {
  startSession();
  garageStore.set({ cars: [], loaded: true, locked: false });
  startOwnValues();
  await call("open_demo", { protocolOrder: "6" });
  await vi.waitFor(() => expect(garageStore.get().cars.length).toBe(1), 8000);
  await vi.waitFor(() => expect(session.get().carPids.length).toBeGreaterThan(5), 8000);
  await call("import_custom_csv", { path: "caruspex-demo.csv" });
});

afterAll(() => call("close_adapter"));

describe("what is set for a car reaches the backend", () => {
  it("switched off, read along and in place of a standard PID", async () => {
    const rows = await call("user_custom_pids", { generationId: null });
    const level = rows.find((r) => r.request === "221001")!;
    const [first, second] = rows.filter((r) => r !== level);
    setOwnValues(car(), {
      ...switchValue(none, first!, false),
      along: [refOf(first!), refOf(second!)],
      standIns: [{ pid: 0x2f, value: refOf(level), always: true }],
    });
    await vi.waitFor(() =>
      expect(link.chains).toEqual({
        "pid:012F": [expect.objectContaining({ id: "stand-in", owner: "user", formula: "", key: level.key, factor: 1, offset: 0, enabled: true })],
      }),
    );
    expect(link.standIns).toEqual([]);
    const saved = garageStore.get().cars[0]?.ownValues;
    expect(saved?.chains?.["pid:012F"]).toEqual([expect.objectContaining({ source: refOf(level), standInMode: "always", enabled: true })]);
    expect(saved?.standIns).toEqual([{ pid: 0x2f, value: refOf(level), always: true, mirrored: true }]);
    await startLive("trip", [0x2f]);
    // Read along with the trip, though the trip did not ask for it.
    expect(link.customKeys).toContain(second!.key);
    // The demo car says 64 to 74 for it.
    await vi.waitFor(() => expect(live.get(0x2f)?.value).toBeGreaterThan(63), 3000);
    expect(live.get(0x2f)!.value).toBeLessThan(75);
    await startLive("performance", [0x0d], { alone: true });
    expect(link.customKeys).toEqual([]);
    await stopLive("performance");
    await stopLive("trip");
    setOwnValues(car(), switchValue(none, second!, false));
    await vi.waitFor(() => expect(link.offKeys).toEqual([second!.key]));
    expect(link.standIns).toEqual([]);
    expect(link.chains).toEqual({});
  });
});
