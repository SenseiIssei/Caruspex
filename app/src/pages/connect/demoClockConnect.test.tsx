// A demo-clock instance offers only the vehicle or recording it was started with.
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { setDemoClockFlagForTest } from "../../lib/demoClockFlag";
import ConnectPage from "../ConnectPage";

it("offers no other adapter when the demo clock is on", () => {
  setDemoClockFlagForTest(false);
  const normal = renderToStaticMarkup(<ConnectPage />);
  expect(normal).toContain("USB-Kabel");
  expect(normal).toContain("WLAN");

  setDemoClockFlagForTest(true);
  const clock = renderToStaticMarkup(<ConnectPage />);
  expect(clock).not.toContain("USB-Kabel");
  expect(clock).not.toContain("WLAN");
  expect(clock).toContain("Demo-Auto");
  setDemoClockFlagForTest(false);
});
