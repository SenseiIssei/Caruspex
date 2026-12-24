// The checks of the backend learn which of the models its VIN fits the car is.
import { expect, it, vi } from "vitest";

const told = vi.hoisted(() => [] as unknown[]);
vi.mock("../api", async (original) => {
  const api = await original<typeof import("../api")>();
  return {
    ...api,
    call: (command: "picked_model", args: { vin: string; model: string }) => {
      if (command === "picked_model") told.push(args);
      return api.call(command, args);
    },
  };
});

const { call } = await import("../api");
const { emit } = await import("../api/mock/runtime");
const { identifyVin, modelKey } = await import("../lib/vehicleIdentity");
const { garageStore, setModel, touchCar } = await import("./garage");
const { chooseModel, session, startSession } = await import("./session");

it("passes on the model the owner picks, and the one the garage keeps", async () => {
  const vin = "WVWZZZ1JZ2W000001";
  garageStore.set({ cars: [], loaded: true });
  startSession();
  // The demo backend loads on first use; its events arrive from then on.
  await call("list_serial_ports");
  emit("vehicle_info", { vin, freezeCode: "", freezeRows: [] });
  await vi.waitFor(() => expect(session.get().identity).not.toBeNull());
  // Nobody has said which one it is.
  expect(told).toEqual([]);
  const bora = (await identifyVin(vin)).choices.find((g) => g.model === "Bora")!;
  await chooseModel(bora);
  expect(told).toEqual([{ vin, model: modelKey(bora) }]);

  // The next connection to a car of the garage.
  const other = "WVWZZZ1JZ2W000002";
  touchCar(other, "Golf", "", 0);
  setModel(other, "SsangYong|Torres|I");
  emit("vehicle_info", { vin: other, freezeCode: "", freezeRows: [] });
  // Under the name the catalog has now.
  expect(told[1]).toEqual({ vin: other, model: "SsangYong|Torres|J100" });
});
