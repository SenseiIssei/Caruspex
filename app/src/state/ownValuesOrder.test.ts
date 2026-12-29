// Two cars in quick succession: what the backend holds is about the last one.
import { expect, it, vi } from "vitest";
import type { GarageFuelSource } from "../api";

const { load, sent } = vi.hoisted(() => {
  let open = () => {};
  const gate = new Promise<void>((resolve) => (open = resolve));
  return { load: { gate, open: () => open() }, sent: [] as { car: string }[] };
});

// The part with the fuel source is loaded the first time a car needs it.
vi.mock("./fuelSourceState", async (original) => {
  await load.gate;
  return original();
});
vi.mock("../api", async (original) => ({
  ...(await original<object>()),
  call: vi.fn(async (name: string, args?: { values: { car: string } }) => {
    if (name === "set_own_values") sent.push(args!.values);
    return name === "set_own_values" || name === "garage_save" ? undefined : [];
  }),
  on: () => () => undefined,
}));

const { changeCar, createManualCar, garageStore } = await import("./garage");
const { startOwnValues } = await import("./ownValues");
const { session } = await import("./session");

const FUEL: GarageFuelSource = { pack: "some-pack", name: "Fuel level", header: "7E0", request: "22002F", unit: "%", source: "", enabled: true };

it("does not hand over a car that is gone by the time its fuel source is loaded", async () => {
  garageStore.set({ cars: [], loaded: true, locked: false, fuelSearch: {} });
  const id = createManualCar("Van", "");
  changeCar(id, (car) => ({ ...car, fuelSource: FUEL }));
  startOwnValues();
  session.set({ connected: true, carId: id, vin: "" });
  await new Promise((resolve) => setTimeout(resolve, 20));
  session.set({ connected: false, carId: "", vin: "" });
  await new Promise((resolve) => setTimeout(resolve, 20));
  load.open();
  await new Promise((resolve) => setTimeout(resolve, 100));
  expect(sent.at(-1)?.car).toBe("");
});
