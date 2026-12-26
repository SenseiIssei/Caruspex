// The owner's own 3D model is kept with the car in the garage, which is found
// by its id. A car that has only its VIN so far is found by that.
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));

import type { GarageCar } from "../../api";
import { findCar, garageStore, setXrayModel } from "../../state/garage";
import { useOwnModel } from "./useOwnModel";

const ID = "car-0123456789ab";
const VIN = "WAUZZZ8Z01N000001";

function Probe({ carId }: { carId: string }) {
  const { garageCar, ownModel } = useOwnModel({ carId, shown: null, sceneRef: { current: null }, mode: "idle", layout: null });
  return <p>{`${garageCar?.id ?? "none"} ${ownModel?.path ?? "none"}`}</p>;
}
const seen = (carId: string) => renderToStaticMarkup(<Probe carId={carId} />);

it("finds the model of the connected car by its id and by its VIN", () => {
  const [first] = garageStore.get().cars;
  garageStore.set({ cars: [{ ...first, id: ID, vin: VIN, name: "A2" } as GarageCar] });
  setXrayModel(ID, "C:/a2.glb", false);
  expect(findCar(ID)?.xrayModel).toBe("C:/a2.glb");
  expect(seen(ID)).toBe(`<p>${ID} C:/a2.glb</p>`);
  expect(seen(VIN)).toBe(`<p>${ID} C:/a2.glb</p>`);
  expect(seen("")).toBe("<p>none none</p>");
});
