// A garage file that cannot be opened is never saved over.
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageCar } from "../api";

const calls = vi.hoisted(() => ({ load: vi.fn(), save: vi.fn() }));
vi.mock("../api", () => ({
  call: (command: string, args: unknown) => (command === "garage_load" ? calls.load() : calls.save(args)),
  on: () => () => undefined,
}));

const { garageStore, loadGarage, removeCar } = await import("./garage");

beforeEach(() => {
  vi.useFakeTimers();
  calls.load.mockReset();
  calls.save.mockReset();
});

describe("saving the garage", () => {
  it("writes nothing while the file cannot be opened, and again once it can", async () => {
    calls.load.mockRejectedValueOnce("Access is denied");
    await loadGarage();
    expect(garageStore.get().loaded).toBe(true);
    removeCar("A");
    vi.advanceTimersByTime(1000);
    expect(calls.save).not.toHaveBeenCalled();

    calls.load.mockResolvedValueOnce([{ vin: "A" } as GarageCar, { vin: "B" } as GarageCar]);
    await loadGarage();
    removeCar("A");
    vi.advanceTimersByTime(1000);
    expect(calls.save).toHaveBeenCalledTimes(1);
  });
});
