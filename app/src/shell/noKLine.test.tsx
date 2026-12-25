// What an Android phone shows of the cables for the K-line, which it cannot
// use: nothing to choose, nothing to find, and a hint where a text names one.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.hoisted(() => {
  vi.stubGlobal("navigator", { userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8)", maxTouchPoints: 5, language: "de" });
  vi.stubGlobal("document", { body: null, addEventListener: () => undefined });
});

// Rendering to text has no live store and no place outside of the page.
vi.mock("react-dom", async (original) => ({ ...(await original<object>()), createPortal: (node: unknown) => node }));
vi.mock("../state/liveView", async (original) => ({ ...(await original<object>()), useLiveValues: () => [] }));
vi.mock("../lib/store", async (original) => ({
  ...(await original<typeof import("../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));

import { glossaryEntry } from "../lib/glossary";
import { StepsCard } from "../pages/connect/StepsCard";
import ConnectPage from "../pages/ConnectPage";
import EcuPage from "../pages/EcuPage";
import SettingsPage from "../pages/SettingsPage";
import ThrottlePage from "../pages/ThrottlePage";
import { noWay } from "../pages/WorkshopShared";
import { session, setProMode } from "../state/session";
import { openSetup } from "../state/setup";
import { PageSearch } from "./PageSearch";
import { PAGES } from "./pages";
import { SetupAssistant } from "./SetupAssistant";
import { Sidebar } from "./Sidebar";

const NOTE = "gehen nur mit Caruspex am PC oder Mac, nicht am Handy.";
const html = (page: React.ReactElement) => renderToStaticMarkup(page);
const wifiCan = (on: boolean) => session.set({ connected: on, rawCan: on });

beforeEach(() => {
  setProMode(true);
  wifiCan(false);
});

it("has no K-line page in the menu and in the search", () => {
  for (const page of [html(<Sidebar compact={false} />), html(<PageSearch onClose={() => undefined} />)]) {
    expect(page).toContain("Drosselklappe");
    for (const gone of ["KKL", "BMW über K-Line", "Erster Test am Auto", "Anpassung und Stellglieder"]) expect(page).not.toContain(gone);
  }
});

it("keeps the pages that also work over TP 2.0 while a CAN interface is connected", () => {
  wifiCan(true);
  const page = html(<PageSearch onClose={() => undefined} />);
  expect(page).toContain("Steuergeräte über KKL");
  expect(page).toContain("Anpassung und Stellglieder");
  expect(page).not.toContain("BMW über K-Line");
  expect(PAGES.map((p) => p.id)).not.toContain("first-test");
  expect(html(<ThrottlePage />)).toContain("Grundeinstellung starten");
  expect(noWay()).not.toContain("KKL");
});

it("offers no such cable in the assistant, on the connection page and in the settings", () => {
  openSetup();
  for (const page of [html(<SetupAssistant />), html(<ConnectPage />), html(<SettingsPage />)]) {
    expect(page.length).toBeGreaterThan(500);
    expect(page).not.toMatch(/KKL|K\+DCAN/);
  }
  // The ELM327 cable on the USB socket stays.
  expect(html(<ConnectPage />)).toContain("USB-Kabel (OTG)");
});

it("leaves the throttle page what works without the cable", () => {
  const page = html(<ThrottlePage />);
  expect(page).toContain("Klappenwinkel");
  expect(page).toContain("Anlernversuch ohne Tester");
  expect(page).not.toContain("Grundeinstellung starten");
  expect(page).not.toContain("KKL-Kabel verbinden");
});

it("says where the cable works when a car needs one", () => {
  for (const kkl of ["only", "also"] as const) {
    expect(html(<StepsCard socketHint="" noSocket={null} truck={false} motoSteps={[]} pro kkl={kkl} />)).toContain(NOTE);
  }
  expect(html(<EcuPage />)).toContain(NOTE);
  expect(glossaryEntry("kkl")!.long()).toContain(NOTE);
});
