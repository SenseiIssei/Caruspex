// A demo-clock instance offers only the vehicle or recording it was started with.
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));

import { setDemoClockFlagForTest } from "../../lib/demoClockFlag";
import ConnectPage from "../ConnectPage";

it("offers no other adapter when the demo clock is on", () => {
  setDemoClockFlagForTest(false);
  const normal = renderToStaticMarkup(<ConnectPage />);
  expect(normal).toContain(">USB-Kabel</button>");
  expect(normal).toContain(">WLAN</button>");

  setDemoClockFlagForTest(true);
  const clock = renderToStaticMarkup(<ConnectPage />);
  expect(clock).not.toContain(">USB-Kabel</button>");
  expect(clock).not.toContain(">WLAN</button>");
  expect(clock).toContain("Demo-Auto");
  setDemoClockFlagForTest(false);
});
