// Over a KKL cable the title bar says so and names the unit it talks to, and
// the pages that live from what the cable does not deliver say that.
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

// Rendering to text has no live store.
vi.mock("../lib/store", async (original) => ({
  ...(await original<typeof import("../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("../components/Term", async (original) => ({
  ...(await original<object>()),
  Term: () => null,
  TermStrip: () => null,
}));

import type { ConnectRoute } from "../api";
import EvPage from "../pages/EvPage";
import MonitorPage from "../pages/MonitorPage";
import ToolsPage from "../pages/ToolsPage";
import UsedCarPage from "../pages/UsedCarPage";
import { session } from "../state/session";
import { TitleBar } from "./TitleBar";

const connect = (kind: string, linkText: string) =>
  session.set({ connected: true, link: "online", linkText, kklUnit: "01 Motor", route: { kind, device: "" } as ConnectRoute });

const none = () => undefined;
const bar = (phone = false) =>
  renderToStaticMarkup(
    <TitleBar version="1" update={null} onOpenUpdate={none} logOpen={false} onToggleLog={none} onToggleSidebar={phone ? undefined : none} onReport={none} />,
  );

it("names the cable and the unit in the title bar", () => {
  connect("kkl", "Verbunden · KKL / KWP1281");
  expect(bar()).toContain("Verbunden · KKL-Kabel · 01 Motor<");
  expect(bar(true)).toContain(">Verbunden<");
  session.set({ kklUnit: "" });
  expect(bar()).toContain("Verbunden · KKL-Kabel<");
});

it("leaves the title bar of other connections as it is", () => {
  connect("serial", "Verbunden · ISO 9141-2");
  expect(bar()).toContain("Verbunden · ISO 9141-2<");
});

it.each([
  ["tools", ToolsPage, "Über das KKL-Kabel nicht lesbar."],
  ["monitor", MonitorPage, "Über das KKL-Kabel nicht lesbar."],
  ["ev", EvPage, "Über das KKL-Kabel nicht lesbar."],
  ["used car", UsedCarPage, "Das liegt an der Verbindung und sagt nichts über das Auto."],
])("explains on the %s page what the cable does not deliver", (_, Component, text) => {
  connect("kkl", "");
  expect(renderToStaticMarkup(<Component />)).toContain(text);
  connect("serial", "");
  expect(renderToStaticMarkup(<Component />)).not.toContain(text);
});
