// Over a KKL cable the title bar says so and names the unit it talks to, and
// the pages that live from what the cable does not deliver say that.
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

// Rendering to text has no live store.
vi.mock("../lib/store", async (original) => ({
  ...(await original<typeof import("../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("../state/liveView", async (original) => ({
  ...(await original<object>()),
  useLiveValues: (pids: readonly number[]) => pids.map(() => undefined),
}));
vi.mock("../components/Term", async (original) => ({
  ...(await original<object>()),
  Term: () => null,
  TermStrip: () => null,
}));

import type { ConnectRoute } from "../api";
import { KklSource } from "../components/KklSource";
import { readableGauges, shownGauges } from "../pages/dashboard/GaugeCard";
import EvPage from "../pages/EvPage";
import KklToolsPage from "../pages/KklToolsPage";
import MonitorPage from "../pages/MonitorPage";
import ThrottlePage from "../pages/ThrottlePage";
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

it("names the measuring block of a value, and says when it is not quite the OBD one", () => {
  connect("kkl", "");
  session.set({ kklSources: { 0x0b: { block: 3, standard: true }, 0x04: { block: 5, standard: false } } });
  const note = (pid: number) => renderToStaticMarkup(<KklSource pid={pid} />);
  expect(note(0x0b)).toContain(">aus Messwertblock 003<");
  expect(note(0x04)).toContain(">aus Messwertblock 005, nicht der OBD-Wert<");
  expect(note(0x0c)).toBe("");
  session.set({ kklSources: {} });
  expect(note(0x0b)).toBe("");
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

it.each([
  ["throttle", ThrottlePage],
  ["output test", KklToolsPage],
])("does not call the %s page unconnected over the cable of the app", (_, Component) => {
  connect("kkl", "");
  const over = renderToStaticMarkup(<Component />);
  expect(over).toContain("Kabel verbunden, Steuergerät noch nicht geöffnet");
  expect(over).toContain("Steuergerät öffnen");
  expect(over).not.toContain("nicht verbunden<");
  expect(over).not.toContain("Anschluss:");
  connect("serial", "");
  const other = renderToStaticMarkup(<Component />);
  expect(other).toContain("nicht verbunden<");
  expect(other).toContain("Anschluss:");
});

it("leaves out the gauges the cable has no value for", () => {
  const sources = { 0x0c: {}, 0x05: {} };
  expect([0x0c, 0x11, 0x05].filter(readableGauges(true, sources))).toEqual([0x0c, 0x05]);
  expect([0x0c, 0x11].filter(readableGauges(false, sources))).toEqual([0x0c, 0x11]);
  expect([0x0c, 0x11].filter(readableGauges(true, {}))).toEqual([0x0c, 0x11]);
  // Never an empty card: the usual gauges it can fill, when no chosen one is.
  expect(shownGauges([0x11, 0x2f], readableGauges(true, sources))).toEqual(expect.arrayContaining([0x0c, 0x05]));
  expect(shownGauges([0x11, 0x05], readableGauges(true, sources))).toEqual([0x05]);
});
