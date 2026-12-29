// The startup copy of the old app-wide trip computer setting is marked as
// done only after the garage has been written.
import { expect, it, vi } from "vitest";
import type { GarageCar } from "../api";

const calls = vi.hoisted(() => ({ save: vi.fn() }));
vi.mock("../api", async (original) => ({
  ...(await original<object>()),
  call: (command: string, args: unknown) => (command === "garage_save" ? calls.save(args) : Promise.resolve()),
  on: () => () => undefined,
}));

const toasts = vi.hoisted(() => vi.fn());
vi.mock("../components/Toast", () => ({ toast: toasts }));

const items = new Map<string, string>();
vi.stubGlobal("localStorage", {
  getItem: (k: string) => items.get(k) ?? null,
  setItem: (k: string, v: string) => void items.set(k, String(v)),
  removeItem: (k: string) => void items.delete(k),
  clear: () => items.clear(),
});

const { garageStore, setEngine } = await import("./garage");
const { engineFor, startTripSetupMigration } = await import("./tripSetup");

const car = (id: string, extra: Partial<GarageCar> = {}): GarageCar => ({
  id,
  vin: "",
  name: id,
  description: "",
  bodyStyle: 0,
  note: "",
  firstSeen: "2026-12-01T10:00:00",
  lastSeen: "2026-12-01T10:00:00",
  checks: [],
  trips: [],
  fuel: [],
  services: [],
  ...extra,
});

const A = "car-00000000000a";
const B = "car-00000000000b";


it("marks the copy as done only after a successful write, and the garage retries a failed one", async () => {
  vi.useFakeTimers();
  try {
    localStorage.setItem("caruspex.bordcomputer", JSON.stringify({ price: 1.5, displacement: 6.8, fuel: 2 }));
    garageStore.set({ cars: [car(A), car(B)], loaded: true, locked: false });
    let fail: (reason: unknown) => void = () => undefined;
    calls.save.mockImplementationOnce(() => new Promise((_, reject) => { fail = reject; }));
    startTripSetupMigration();
    expect(calls.save).toHaveBeenCalledTimes(1);
    expect(localStorage.getItem("caruspex.bordcomputer.perCar")).toBeNull();

    calls.save.mockRejectedValue(new Error("disk full"));
    fail(new Error("disk full"));
    await vi.advanceTimersByTimeAsync(0);
    expect(toasts).toHaveBeenCalledTimes(1);
    expect(localStorage.getItem("caruspex.bordcomputer.perCar")).toBeNull();

    // The owner changes a car meanwhile; until a write started after the copy
    // succeeds, the copy stays open, and what the owner changed is kept.
    setEngine(A, { displacementLitres: undefined });
    await vi.advanceTimersByTimeAsync(150);
    expect(localStorage.getItem("caruspex.bordcomputer.perCar")).toBeNull();

    let finish: () => void = () => undefined;
    calls.save.mockImplementation(() => new Promise<void>((resolve) => { finish = resolve; }));
    const before = calls.save.mock.calls.length;
    await vi.advanceTimersByTimeAsync(30_000);
    expect(calls.save.mock.calls.length).toBe(before + 1);
    expect(localStorage.getItem("caruspex.bordcomputer.perCar")).toBeNull();
    const written = (calls.save.mock.lastCall![0] as { cars: GarageCar[] }).cars;
    expect(written[0]!.displacementLitres).toBeUndefined();
    expect(written[1]).toMatchObject({ engineFuel: 2, displacementLitres: 6.8 });
    finish();
    await vi.advanceTimersByTimeAsync(0);
    expect(localStorage.getItem("caruspex.bordcomputer.perCar")).toBe("1");
    expect(engineFor(B)).toEqual({ fuel: 2, displacement: 6.8 });

    const after = calls.save.mock.calls.length;
    garageStore.set({ cars: [...garageStore.get().cars] });
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(calls.save).toHaveBeenCalledTimes(after);
  } finally {
    vi.clearAllTimers();
    vi.useRealTimers();
  }
});
