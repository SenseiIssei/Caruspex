// After "delete all data" nothing of the session may be written back.
import { expect, it, vi } from "vitest";
import type { GarageCar } from "../api";

const calls = vi.hoisted(() => [] as string[]);
vi.mock("../api", () => ({
  call: (command: string) => {
    calls.push(command);
    return Promise.resolve(command === "delete_all_data" ? ["garage.json"] : []);
  },
  on: () => () => undefined,
}));

const { loadGarage, touchCar } = await import("./garage");
const { deleteAllData } = await import("./deleteData");

it("closes the garage and the connection before it deletes", async () => {
  vi.useFakeTimers();
  const clear = vi.fn();
  vi.stubGlobal("localStorage", { clear });
  await loadGarage();
  // A change that is still waiting to be saved.
  touchCar("WVWZZZ1JZ3W000001" satisfies GarageCar["vin"], "Golf", "", 0);
  expect(await deleteAllData()).toEqual(["garage.json"]);
  // The car is seen once more before the interface has loaded itself anew.
  touchCar("WVWZZZ1JZ3W000002", "Polo", "", 0);
  await vi.advanceTimersByTimeAsync(3_600_000);
  expect(calls).toEqual(["garage_load", "close_adapter", "delete_all_data"]);
  expect(clear).toHaveBeenCalled();
});
