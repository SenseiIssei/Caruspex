// What a bit rate of one's own means for a CAN stick on a truck stands next
// to the choice, before anybody connects.
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

const now = vi.hoisted(() => ({ mode: "can", truckRate: 0 }));

// Rendering to text has no live store.
vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("./useAdapterChoice", async (original) => {
  const real = await original<typeof import("./useAdapterChoice")>();
  return { ...real, useAdapterChoice: (latest: never) => ({ ...real.useAdapterChoice(latest), truck: true, ...now }) };
});

import ConnectPage from "../ConnectPage";

const HINT = "nimmt ein CAN-Stick auch an einem stillen Bus teil";
const says = (mode: string, truckRate: number) => {
  Object.assign(now, { mode, truckRate });
  return renderToStaticMarkup(<ConnectPage />).includes(HINT);
};

it("says what a chosen bit rate means, only for a CAN interface", () => {
  expect(says("can", 250)).toBe(true);
  expect(says("can", 500)).toBe(true);
  expect(says("can", 0)).toBe(false);
  expect(says("cable", 250)).toBe(false);
});
