// A garage file that cannot be opened is never saved over, and it is opened
// again later.
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageCar, GarageScanUnit } from "../api";

const calls = vi.hoisted(() => ({ load: vi.fn(), save: vi.fn() }));
vi.mock("../api", () => ({
  call: (command: string, args: unknown) => (command === "garage_load" ? calls.load() : command === "garage_save" ? calls.save(args) : Promise.resolve()),
  on: () => () => undefined,
}));

const toasts = vi.hoisted(() => vi.fn());
vi.mock("../components/Toast", () => ({ toast: toasts }));

const { calibrationCar, garageStore, loadGarage, removeCar, setLookupTable, setNote, touchCar, updateCarFingerprint } = await import("./garage");
const { noteRepair } = await import("./repairs");
const { addScan } = await import("./scans");

const car = (vin: string, more: Partial<GarageCar> = {}): GarageCar => ({
  vin,
  name: vin,
  description: "",
  bodyStyle: 0,
  note: "",
  firstSeen: "2025-01-01T00:00:00",
  lastSeen: "2025-01-01T00:00:00",
  checks: [],
  trips: [],
  fuel: [],
  services: [],
  ...more,
});

beforeEach(async () => {
  vi.useFakeTimers();
  calls.load.mockReset();
  calls.save.mockReset();
  // An open garage without cars to start from.
  calls.load.mockResolvedValueOnce([]);
  await loadGarage();
  await vi.advanceTimersByTimeAsync(1000);
  calls.save.mockReset();
  calls.load.mockRejectedValue("Access is denied");
});

describe("a garage file that cannot be opened", () => {
  it("is not written, and the page can say so", async () => {
    await loadGarage();
    expect(garageStore.get()).toMatchObject({ loaded: true, locked: true });
    touchCar("A", "Golf", "", 0);
    removeCar("A");
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(calls.save).not.toHaveBeenCalled();
  });

  it("keeps what a subscriber changes in the moment the file opens", async () => {
    await loadGarage();
    touchCar("A", "Golf", "", 0);
    calls.load.mockReset();
    calls.load.mockResolvedValue([car("B")]);
    // Like the one-time copy of the fuel into every car.
    let copied = false;
    const stop = garageStore.subscribe(() => {
      const { cars, locked } = garageStore.get();
      if (copied || locked) return;
      copied = true;
      garageStore.set({ cars: cars.map((c) => ({ ...c, engineFuel: 2 as const })) });
    });
    await loadGarage();
    await vi.advanceTimersByTimeAsync(1000);
    stop();
    const written = (calls.save.mock.lastCall![0] as { cars: GarageCar[] }).cars;
    expect(written.map((c) => [c.name, c.engineFuel])).toEqual([["B", 2], ["Golf", 2]]);
  });

  it("is tried again a few times, then only when something changes", async () => {
    await loadGarage();
    await vi.advanceTimersByTimeAsync(3_600_000);
    const tries = calls.load.mock.calls.length;
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(calls.load.mock.calls.length).toBe(tries);
    touchCar("A", "Golf", "", 0);
    await vi.advanceTimersByTimeAsync(1000);
    expect(calls.load.mock.calls.length).toBe(tries + 1);
  });

  it("keeps what the session noted when two readings overlap", async () => {
    await loadGarage();
    touchCar("A", "Golf", "", 0);
    setNote("A", "new tyres");
    await vi.advanceTimersByTimeAsync(1000);
    // The file opens, slowly: the planned try and one more at the same time.
    calls.load.mockImplementation(() => new Promise((resolve) => setTimeout(() => resolve([car("B")]), 50)));
    const first = loadGarage();
    await vi.advanceTimersByTimeAsync(20);
    const second = loadGarage();
    await vi.advanceTimersByTimeAsync(1000);
    await Promise.all([first, second]);
    expect(garageStore.get().cars.map((c) => c.vin)).toEqual(["B", "A"]);
    const saved = (calls.save.mock.lastCall![0] as { cars: GarageCar[] }).cars;
    expect(saved.find((c) => c.vin === "A")?.note).toBe("new tyres");
  });

  it("keeps stored repairs and identification details when the file opens again", async () => {
    await loadGarage();
    touchCar("A", "Golf", "", 0);
    updateCarFingerprint("A", { protocol: "6" });
    const earlier = { when: "2025-01-02T10:00:00", code: "P0300", part: "plugs", holds: true };
    const recent = { when: "2025-03-03T10:00:00", code: "P0171", part: "hose" };
    noteRepair("A", recent, recent.when);
    await vi.advanceTimersByTimeAsync(1000);
    expect(calls.save).not.toHaveBeenCalled();

    calls.load.mockResolvedValue([car("A", { repairs: [earlier], fingerprint: { ecuName: "Engine" } })]);
    await vi.advanceTimersByTimeAsync(5_000);
    expect(calls.save).toHaveBeenCalledTimes(1);
    const saved = (calls.save.mock.calls[0]![0] as { cars: GarageCar[] }).cars;
    expect(saved).toMatchObject([{
      repairs: [earlier, recent],
      fingerprint: { ecuName: "Engine", protocol: "6" },
    }]);
  });

  it("gets what the session noted once it opens", async () => {
    await loadGarage();
    touchCar("A", "Golf", "", 0);
    setNote("A", "new tyres");
    addScan("A", [{ id: "7E0:7E8" } as GarageScanUnit], "2025-03-03T10:00:00");
    touchCar("C", "Polo", "", 0);
    await vi.advanceTimersByTimeAsync(1000);
    expect(calls.save).not.toHaveBeenCalled();

    const check = { when: "2025-02-02T10:00:00" } as GarageCar["checks"][number];
    calls.load.mockResolvedValue([car("A", { checks: [check], scans: [{ when: "2025-02-02T10:00:00", units: [] }] }), car("B")]);
    await vi.advanceTimersByTimeAsync(5_000);
    expect(garageStore.get().locked).toBe(false);
    expect(calls.save).toHaveBeenCalledTimes(1);
    const saved = (calls.save.mock.calls[0]![0] as { cars: GarageCar[] }).cars;
    expect(saved.map((c) => c.vin)).toEqual(["A", "B", "C"]);
    expect(saved[0]).toMatchObject({ name: "Golf", note: "new tyres", firstSeen: "2025-01-01T00:00:00", checks: [check] });
    // The scans of the file and the one of this session.
    expect(saved[0]!.scans?.length).toBe(2);
  });
});

describe("a garage that cannot be saved", () => {
  beforeEach(() => toasts.mockReset());

  it("says so once and is saved as soon as that works again", async () => {
    calls.save.mockRejectedValue("No space left on device");
    touchCar("A", "Golf", "", 0);
    await vi.advanceTimersByTimeAsync(1000);
    expect(toasts).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(5_000);
    expect(calls.save).toHaveBeenCalledTimes(2);
    expect(toasts).toHaveBeenCalledTimes(1);

    // Space again: the next try takes along what came in between.
    setNote("A", "new tyres");
    await vi.advanceTimersByTimeAsync(1000);
    calls.save.mockReset();
    calls.save.mockResolvedValue(undefined);
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(calls.save).toHaveBeenCalledTimes(1);
    const saved = (calls.save.mock.calls[0]![0] as { cars: GarageCar[] }).cars;
    expect(saved[0]).toMatchObject({ vin: "A", note: "new tyres" });
  });

  it("is not tried for ever, but again with the next change", async () => {
    calls.save.mockRejectedValue("No space left on device");
    touchCar("A", "Golf", "", 0);
    await vi.advanceTimersByTimeAsync(7_200_000);
    const tries = calls.save.mock.calls.length;
    await vi.advanceTimersByTimeAsync(7_200_000);
    expect(calls.save.mock.calls.length).toBe(tries);
    setNote("A", "new tyres");
    await vi.advanceTimersByTimeAsync(1000);
    expect(calls.save.mock.calls.length).toBe(tries + 1);
    expect(toasts).toHaveBeenCalledTimes(2);
  });
});

describe("the table of a calibration curve", () => {
  it("goes into the garage next to a change that is not saved yet", async () => {
    calls.save.mockResolvedValue(undefined);
    garageStore.set({ cars: [car("VAN1", { id: "car-1", lookupTables: { other: [[0, 0], [1, 1]] } })], loaded: true, locked: false });
    setNote("car-1", "typed a moment ago");
    setLookupTable("car-1", "fuel_level", [[0, 0], [100, 50]]);
    // Known at once, also before the file is written.
    expect(calibrationCar("car-1")?.lookupTables).toEqual({ other: [[0, 0], [1, 1]], fuel_level: [[0, 0], [100, 50]] });
    expect(calls.save).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1000);
    expect(calls.save).toHaveBeenCalledTimes(1);
    expect(calls.save.mock.calls[0]![0].cars[0]).toMatchObject({
      note: "typed a moment ago",
      lookupTables: { other: [[0, 0], [1, 1]], fuel_level: [[0, 0], [100, 50]] },
    });
  });

  it("is removed again, and with the last one the list", () => {
    garageStore.set({ cars: [car("VAN1", { id: "car-1", lookupTables: { fuel_level: [[0, 0], [1, 1]] } })], loaded: true, locked: false });
    setLookupTable("car-1", "fuel_level", null);
    expect(garageStore.get().cars[0]).not.toHaveProperty("lookupTables");
  });
});
