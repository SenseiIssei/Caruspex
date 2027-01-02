// Every page of the sidebar, in the order and sections of
// MainWindow::buildSidebar(). The ids are the names of the --page option.
import { lazy, type ComponentType } from "react";
import type { IconName } from "../components/Icon";
import { t } from "../i18n";
import { leaveOut } from "./navGroups";
import { noKLineCable, noKklCable } from "../lib/platform";
// The styles of every page stay in the one sheet of the start, in the order of
// the sidebar: the shared styles come after them and win where both say
// something. A sheet loaded later would come last and change the look.
import DashboardPage from "../pages/DashboardPage";
import ConnectPage from "../pages/ConnectPage";
import "../pages/HealthPage.css";
import "../components/Defects.css";
import "../components/Recalls.css";
import "../pages/WhatToDoPage.css";
import "../pages/UsedCarPage.css";
import FaultsPage from "../pages/FaultsPage";
import XrayGate from "../pages/XrayGate";
import "../pages/XrayPage.css";
import ToolsPage from "../pages/ToolsPage";
import MonitorPage from "../pages/MonitorPage";
import "../pages/ServicePage.css";
import "../pages/FunctionsPage.css";
import LivePage from "../pages/LivePage";
import TripPage from "../pages/TripPage";
import "../pages/TunePage.css";
import "../pages/BatteryPage.css";
import "../pages/EvPage.css";
import StatsPage from "../pages/StatsPage";
import EcuPage from "../pages/EcuGate";
import ScanPage from "../pages/ScanPage";
import ThrottlePage from "../pages/ThrottlePage";
import KklToolsPage from "../pages/KklToolsPage";
import "../pages/KklFirstTestPage.css";
import "../pages/VehiclesPage.css";
import "../pages/GlossaryPage.css";
import "../pages/DrivePage.css";
import "../pages/GaragePage.css";
import "../pages/AdapterPage.css";
import "../pages/SettingsPage.css";

// The pages built when they are opened (`onDemand`) also load their code then:
// they hear no event that could come before they are there. PageHost keeps the
// page before on screen until the code has arrived. By then `lazy` gets it at
// once and never shows its empty stand-in, which React would keep for a while.
const loaders = new Map<ComponentType, () => Promise<unknown>>();
const loaded = new Set<ComponentType>();

function onOpening(load: () => Promise<{ default: ComponentType }>): ComponentType {
  let page: { default: ComponentType } | undefined;
  const Page: ComponentType = lazy(() => (page ? ({ then: (done: (m: typeof page) => void) => done(page) } as Promise<{ default: ComponentType }>) : load()));
  loaders.set(Page, () =>
    load().then((module) => {
      page = module;
      loaded.add(Page);
    }),
  );
  return Page;
}

const AdapterPage = onOpening(() => import("../pages/AdapterPage"));
const BatteryPage = onOpening(() => import("../pages/BatteryPage"));
const BmwPage = onOpening(() => import("../pages/BmwPage"));
const BoardPage = onOpening(() => import("../pages/BoardPage"));
const ComparePage = onOpening(() => import("../pages/ComparePage"));
const DrivePage = onOpening(() => import("../pages/DrivePage"));
const EvPage = onOpening(() => import("../pages/EvPage"));
const FunctionsPage = onOpening(() => import("../pages/FunctionsPage"));
const GaragePage = onOpening(() => import("../pages/GaragePage"));
const GlossaryPage = onOpening(() => import("../pages/GlossaryPage"));
const HealthPage = onOpening(() => import("../pages/HealthPage"));
const KklFirstTestPage = onOpening(() => import("../pages/KklFirstTestPage"));
const LexiconPage = onOpening(() => import("../pages/LexiconPage"));
const PerformancePage = onOpening(() => import("../pages/PerformancePage"));
const ServicePage = onOpening(() => import("../pages/ServicePage"));
const SettingsPage = onOpening(() => import("../pages/SettingsPage"));
const TunePage = onOpening(() => import("../pages/TunePage"));
const UsedCarPage = onOpening(() => import("../pages/UsedCarPage"));
const ValuesPage = onOpening(() => import("../pages/ValuesPage"));
const VehiclesPage = onOpening(() => import("../pages/VehiclesPage"));
const WhatToDoPage = onOpening(() => import("../pages/WhatToDoPage"));

const MW = "caruspex::MainWindow";
const US = "caruspex::Usability";

export type PageId =
  | "start"
  | "connect"
  | "todo"
  | "health"
  | "used-car"
  | "faults"
  | "xray"
  | "tools"
  | "monitor"
  | "service"
  | "live"
  | "values"
  | "board"
  | "drive"
  | "trip"
  | "performance"
  | "tune"
  | "compare"
  | "battery"
  | "ev"
  | "stats"
  | "ecus"
  | "functions"
  | "scan"
  | "first-test"
  | "throttle"
  | "kkl"
  | "bmw"
  | "vehicles"
  | "lexicon"
  | "glossary"
  | "garage"
  | "adapter"
  | "settings";

export interface PageEntry {
  id: PageId;
  icon: IconName;
  label: () => string;
  // Section heading above the entry, if it starts one.
  section?: () => string;
  // Garage, Adapter and Settings sit below the divider.
  bottom?: boolean;
  // Only in Profi mode; beginners see the everyday pages.
  pro?: boolean;
  // Loaded and built when it is opened for the first time, and kept from then on. Only
  // for a page that misses nothing before that: what it shows comes from the
  // stores or from what it started itself. All others are built at start,
  // because they collect while nobody looks at them.
  onDemand?: boolean;
  // Talks over a KKL cable, or over K+DCAN: left out where the cable has no
  // way to the car (platform.ts).
  cable?: "kkl" | "kdcan";
  component: ComponentType;
}

const ALL_PAGES: PageEntry[] = [
  { id: "start", icon: "home", label: () => t(MW, "Start"), component: DashboardPage },
  { id: "connect", icon: "plug", label: () => t(MW, "Verbinden"), component: ConnectPage },
  { id: "todo", icon: "lightbulb", label: () => t(MW, "Was tun?"), section: () => t(MW, "Diagnose"), component: WhatToDoPage, onDemand: true },
  { id: "health", icon: "heart", label: () => t(MW, "Gesundheitscheck"), component: HealthPage, onDemand: true },
  { id: "used-car", icon: "tag", label: () => t("caruspex::UsedCarPage", "Gebrauchtwagen"), component: UsedCarPage, onDemand: true },
  { id: "faults", icon: "alert", label: () => t(MW, "Fehlerspeicher"), component: FaultsPage },
  { id: "xray", icon: "cube", label: () => t(MW, "Röntgenansicht"), component: XrayGate },
  { id: "live", icon: "activity", label: () => t(MW, "Live-Werte"), section: () => t(MW, "Messen"), component: LivePage, pro: true },
  { id: "values", icon: "list", label: () => t("caruspex::ValuesPage", "Alle Werte"), component: ValuesPage, onDemand: true },
  { id: "board", icon: "gauge", label: () => t("caruspex::BoardPage", "Anzeigetafeln"), component: BoardPage, onDemand: true },
  { id: "drive", icon: "steering", label: () => t(US, "Fahrmodus"), component: DrivePage, onDemand: true },
  { id: "trip", icon: "fuel", label: () => t(MW, "Bordcomputer"), component: TripPage, pro: true },
  { id: "performance", icon: "timer", label: () => t(MW, "Leistung"), component: PerformancePage, onDemand: true, pro: true },
  { id: "tune", icon: "gauge", label: () => t(MW, "Tuning-Simulator"), component: TunePage, onDemand: true, pro: true },
  { id: "compare", icon: "route", label: () => t(MW, "Fahrten vergleichen"), component: ComparePage, onDemand: true, pro: true },
  { id: "battery", icon: "battery", label: () => t(MW, "Batterie"), component: BatteryPage, onDemand: true },
  { id: "ev", icon: "bolt-circle", label: () => t(MW, "E-Auto-Akku"), component: EvPage, onDemand: true },
  { id: "stats", icon: "chart", label: () => t(MW, "Statistik"), component: StatsPage, pro: true },
  { id: "ecus", icon: "cpu", label: () => t(MW, "Alle Steuergeräte"), section: () => t(MW, "Werkstatt"), component: EcuPage, pro: true },
  { id: "functions", icon: "list", label: () => t("caruspex::FunctionsPage", "Funktionen"), component: FunctionsPage, onDemand: true, pro: true },
  { id: "tools", icon: "shield", label: () => t(MW, "Prüfen und AU"), component: ToolsPage, pro: true },
  { id: "monitor", icon: "stethoscope", label: () => t(MW, "Bauteilprüfung"), component: MonitorPage, pro: true },
  { id: "service", icon: "wrench", label: () => t("caruspex::ServicePage", "Service"), component: ServicePage, onDemand: true },
  { id: "scan", icon: "cable", label: () => t(MW, "Steuergeräte über KKL"), section: () => t(MW, "Ältere Autos (K-Line)"), component: ScanPage, pro: true, cable: "kkl" },
  { id: "first-test", icon: "check-circle", label: () => t(MW, "Erster Test am Auto"), component: KklFirstTestPage, onDemand: true, pro: true, cable: "kkl" },
  { id: "throttle", icon: "throttle", label: () => t(MW, "Drosselklappe"), component: ThrottlePage, pro: true },
  { id: "kkl", icon: "sliders", label: () => t(MW, "Anpassung und Stellglieder"), component: KklToolsPage, pro: true, cable: "kkl" },
  { id: "bmw", icon: "car", label: () => t(MW, "BMW über K-Line"), component: BmwPage, onDemand: true, pro: true, cable: "kdcan" },
  { id: "vehicles", icon: "car", label: () => t(MW, "Fahrzeuge"), section: () => t(MW, "Wissen"), component: VehiclesPage, onDemand: true, pro: true },
  { id: "lexicon", icon: "book", label: () => t(MW, "Fehlercode-Lexikon"), component: LexiconPage, onDemand: true, pro: true },
  { id: "glossary", icon: "help", label: () => t(US, "Glossar"), component: GlossaryPage, onDemand: true },
  { id: "garage", icon: "garage", label: () => t(MW, "Garage"), bottom: true, component: GaragePage, onDemand: true },
  { id: "adapter", icon: "cable", label: () => t(MW, "Adapter"), bottom: true, component: AdapterPage, onDemand: true, pro: true },
  { id: "settings", icon: "settings", label: () => t(MW, "Einstellungen"), bottom: true, component: SettingsPage, onDemand: true },
];

export const PAGES: PageEntry[] = noKLineCable ? leaveOut(ALL_PAGES, (p) => p.cable === "kdcan" || (noKklCable && p.cable === "kkl")) : ALL_PAGES;

const componentOf = (id: PageId) => ALL_PAGES.find((p) => p.id === id)!.component;

export function pageLoaded(id: PageId): boolean {
  const page = componentOf(id);
  return loaded.has(page) || !loaders.has(page);
}

export async function loadPage(id: PageId): Promise<void> {
  await loaders.get(componentOf(id))?.();
}

export async function loadEveryPage(): Promise<void> {
  await Promise.all([...loaders.values()].map((load) => load()));
}

export function isPageId(name: string): name is PageId {
  return PAGES.some((p) => p.id === name);
}
