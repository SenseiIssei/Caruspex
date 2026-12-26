// A garage file that cannot be opened is never saved over, and it is opened
// again later.
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageCar, GarageScanUnit } from "../api";

const calls = vi.hoisted(() => ({ load: vi.fn(), save: vi.fn() }));
vi.mock("../api", () => ({
  call: (command: string, args: unknown) => (command === "garage_load" ? calls.load() : command === "garage_save" ? calls.save(args) : Promise.resolve()),
  on: () => () => undefined,
}));

const { garageStore, loadGarage, removeCar, setNote, touchCar } = await import("./garage");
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
