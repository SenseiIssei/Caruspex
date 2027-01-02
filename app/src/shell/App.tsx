// The main window (MainWindow.cpp): title bar, sidebar, the page stack with a
// soft transition, the log drawer, toasts and the report preview. All pages
// stay mounted, the way the Qt stack kept its widgets, so every page keeps
// listening to the backend while another one is on screen.
import { Suspense, lazy, memo, startTransition, useEffect, useRef, useState, type ComponentType } from "react";
import { call, insideTauri, type UpdateInfo } from "../api";
import { confirm } from "../components/Modal";
import { Toaster } from "../components/Toast";
import { t, tn } from "../i18n";
import { useBack } from "../lib/back";
import { PageActiveContext } from "../lib/hooks";
import { emitApp, onApp, useStore } from "../lib/store";
// The styles of what loads later stay in the sheet of the start (pages.tsx).
import "../report/ShareDialog.css";
import "../report/ReportPreview.css";
import { setFontScale, setHighContrast } from "../lib/access";
import { isMac, isMobileApp, usePhoneLayout } from "../lib/platform";
import { useOverKkl } from "../state/kLine";
import { appendLog, applySettings, settingsStore, useProMode } from "../state/session";
import { reportAction, reportProblem, startProblems } from "../state/problem";
import { startSteps } from "../state/steps";
import { startAi } from "../state/aiAlong";
import { openSetup, setupStore } from "../state/setup";
import { askStore } from "../state/fromStore";
import "./SetupAssistant.css";
import { SetupHost } from "./SetupHost";
import { dropLayoutLater } from "./keptLayout";
import { tellDamagedSettings } from "./settingsNotice";
import { LogDrawer } from "./LogDrawer";
import { markEveryPageMounted, markPagesMounted, navigate, navStore, onEveryPage, openDevPage, pagesMounted, useCurrentPage } from "./nav";
import { pageShown } from "./navGroups";
import { PAGES, isPageId, loadEveryPage, loadPage, pageLoaded, type PageId } from "./pages";
import { AiCallsHost } from "./AiAlong";
import { BottomBar } from "./BottomBar";
import { PageGuard } from "./PageGuard";
import { Sidebar } from "./Sidebar";
import { TitleBar } from "./TitleBar";
import { loadDemoClockFlag } from "../lib/demoClockFlag";

// The clock control exists only in an instance started with --demo-clock and
// is loaded as its own chunk then.
const DemoClockControl = lazy(() => import("./DemoClockControl"));
import { UpdateDialog } from "./UpdateDialog";
import { ProblemHost } from "./ProblemHost";
import { TestReportHost } from "./TestReportHost";
import { WholeCheckHost } from "./WholeCheckHost";
import { VehicleIdPromptHost } from "../pages/garage/vehicleIdPrompt";

// Page search is needed only once it is opened.
const PageSearch = lazy(() => import("./PageSearch").then((m) => ({ default: m.PageSearch })));
const ReportPreview = lazy(() => import("../report/ReportPreview").then((m) => ({ default: m.ReportPreview })));

const tu = (de: string) => t("caruspex::UpdateConsent", de);
const MW = "caruspex::MainWindow";

// One page in its slot. Memoised, so a change of page renders the two pages
// whose visibility changed, not all of them.
// A page that was on screen once keeps its layout while hidden (shell.css,
// .page-slot.kept): showing it again skips laying it out anew, which took
// the fault code lexicon about a quarter of a second each time. Pages never
// shown or left for a while are display: none, so nothing measures them and
// their layout takes no memory.
const PageSlot = memo(function PageSlot({ id, active, Component }: { id: PageId; active: boolean; Component: ComponentType }) {
  const [kept, setKept] = useState(active);
  if (active && !kept) setKept(true);
  useEffect(() => dropLayoutLater(active, kept, () => setKept(false)), [active, kept]);
  return (
    <div className={`page-slot${active ? " active" : ""}${kept ? " kept" : ""}`} hidden={!active} inert={!active} data-page={id}>
      <PageActiveContext.Provider value={active}>
        <PageGuard>
          <Suspense fallback={null}>
            <Component />
          </Suspense>
        </PageGuard>
      </PageActiveContext.Provider>
    </div>
  );
});

function PageHost() {
  const wanted = useCurrentPage();
  // A page whose code is still loading waits; the one before stays on screen.
  const [current, setCurrent] = useState(wanted);
  if (current !== wanted && pageLoaded(wanted)) setCurrent(wanted);
  useEffect(() => {
    if (pageLoaded(wanted)) return;
    let left = false;
    void loadPage(wanted).then(() => left || setCurrent(wanted));
    return () => {
      left = true;
    };
  }, [wanted]);
  const scroller = useRef<HTMLDivElement>(null);
  // The page on screen first, so the window shows it before any other is
  // built. The pages that listen while hidden follow right after in a
  // transition, which React builds in small slices; once they are mounted,
  // pagesMounted() resolves and the start-up (app_info, the command line
  // tasks, auto-connect) goes on, so they listen before anything is
  // connected. The rest (`onDemand`) is built when it is opened.
  const [built, setBuilt] = useState<"first" | "listening" | "every">("first");
  const [seen] = useState(() => new Set<PageId>());
  seen.add(current);
  useEffect(() => {
    if (built === "first") startTransition(() => setBuilt("listening"));
    else if (built === "listening") {
      onEveryPage(() => void loadEveryPage().then(() => setBuilt("every")));
      markPagesMounted();
    } else markEveryPageMounted();
  }, [built]);
  return (
    <div className="pages" ref={scroller}>
      {PAGES.filter(({ id, onDemand }) => seen.has(id) || built === "every" || (built === "listening" && !onDemand)).map(({ id, component }) => (
        <PageSlot key={id} id={id} active={id === current} Component={component} />
      ))}
    </div>
  );
}

export function App({ startPage }: { startPage: string | null }) {
  const [compact, setCompact] = useState(false);
  // Phone width: the sidebar is a menu that slides in over the page.
  const phone = usePhoneLayout();
  const [menuOpen, setMenuOpen] = useState(false);
  const [logOpen, setLogOpen] = useState(false);
  const [demoClock, setDemoClock] = useState(false);
  useEffect(() => {
    let left = false;
    void loadDemoClockFlag().then((on) => {
      if (!left) setDemoClock(on);
    });
    return () => {
      left = true;
    };
  }, []);
  // Going back closes them on a phone, the menu on Escape as well: the focus
  // is still on the button that opened it, outside the menu.
  useBack(phone && menuOpen, () => setMenuOpen(false));
  useBack(phone && logOpen, () => setLogOpen(false));
  useEffect(() => {
    if (!phone || !menuOpen) return;
    const key = (e: KeyboardEvent) => e.key === "Escape" && setMenuOpen(false);
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [phone, menuOpen]);
  // Ctrl+K searches the pages; not while a dialog waits for an answer.
  const [searching, setSearching] = useState(false);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey || e.key.toLowerCase() !== "k") return;
      e.preventDefault();
      if (!document.querySelector('[role="dialog"][aria-modal]')) setSearching(true);
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);
  // The menu bar of macOS has the pages of the sidebar, so it follows the mode.
  const pro = useProMode();
  const overKkl = useOverKkl();
  useEffect(() => {
    if (!insideTauri || !isMac) return;
    void import("./macMenu").then((m) =>
      m.showMacMenu(pageShown(pro, overKkl), {
        search: () => setSearching(true),
        toggleSidebar: () => setCompact((v) => !v),
        toggleLog: () => setLogOpen((v) => !v),
      }),
    );
  }, [pro, overKkl]);
  const [version, setVersion] = useState("");
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  // The dialog, and whether it installs without asking (only the one
  // opened at start with "Updates automatisch installieren").
  const [updateDialog, setUpdateDialog] = useState<{ autoStart: boolean } | null>(null);

  // Failures and crashes: the hint, the window to report them, the queue.
  useEffect(startProblems, []);
  useEffect(startSteps, []);
  useEffect(startAi, []);
  const reportOpen = useStore(navStore, (s) => s.reportOpen);

  useEffect(() => onApp<PageId>("navigate", (page) => navigate(page)), []);
  useEffect(() => onApp("log:open", () => setLogOpen(true)), []);

  // The first start of a new install opens the assistant; runs from the
  // command line (a page, the demo car) go straight to their page.
  useEffect(() => {
    const automated = startPage !== null || new URLSearchParams(location.search).has("demo");
    if (!settingsStore.get().values.setupDone && !automated) openSetup();
    if (!automated) void import("../state/autoRead").then((m) => m.startAutoRead());
  }, [startPage]);

  // --page setup, setup-socket, setup-ignition, setup-connect: the
  // assistant at one of its steps. --page contrast: the settings in high
  // contrast and larger type, for this run only.
  useEffect(
    () =>
      onApp<string>("dev:page", (name) => {
        if (name === "setup") openSetup();
        else if (name === "setup-socket") openSetup({ step: 1, query: "Golf IV" });
        else if (name === "setup-ignition") openSetup({ step: 2 });
        else if (name === "setup-connect") openSetup({ step: 3 });
        else if (name === "term-hint") {
          // The faults page with the hint of its first word open.
          navigate("faults");
          // A pointer over it: an unfocused window gets no focus events.
          setTimeout(() => {
            const word = document.querySelectorAll<HTMLElement>('[data-page="faults"] .term')[1];
            word?.dispatchEvent(new MouseEvent("mouseover", { bubbles: true }));
          }, 400);
        } else if (name === "contrast") {
          navigate("settings");
          setHighContrast(true);
          setFontScale(115);
        }
      }),
    [],
  );

  // A window that stays open for days still hears about a new release: the
  // check repeats every six hours and only lights the title bar button; it
  // never opens the dialog in the middle of a diagnosis. A phone stops the
  // timer while the app is away, so it also looks when the app comes back.
  useEffect(() => {
    const every = 6 * 60 * 60 * 1000;
    let last = Date.now();
    const look = () => {
      last = Date.now();
      const values = settingsStore.get().values;
      if (!values.checkUpdates || !values.updateChoiceMade) return;
      void call("check_for_update")
        .then((found) => {
          if (found) setUpdate((current) => (current?.version === found.version ? current : found));
        })
        .catch(() => undefined);
    };
    const timer = window.setInterval(look, every);
    const back = () => {
      if (!document.hidden && Date.now() - last >= every) look();
    };
    document.addEventListener("visibilitychange", back);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", back);
    };
  }, []);

  // Start-up of MainWindow: ports, settings, the ready line, auto-connect
  // and the update check.
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      // app_info starts the tasks of the command line in the backend (a
      // connection 300 ms later), so every page has to listen first.
      await pagesMounted();
      if (cancelled) return;
      try {
        const info = await call("app_info");
        if (!cancelled) setVersion(info.version);
      } catch {
        setVersion("");
      }
      // A phone has no COM ports; its USB adapters are listed on the
      // connection page.
      if (!isMobileApp) {
        try {
          const ports = await call("list_serial_ports");
          appendLog(
            ports.length === 0
              ? t(MW, "Kein COM-Anschluss gefunden. Steckt der Adapter am Rechner?")
              : tn(MW, "%n {Anschluss|Anschlüsse} gefunden.", ports.length),
          );
        } catch {
          // Listing ports is best effort.
        }
      }
      appendLog(t(MW, "Caruspex bereit. Adapter einstecken, Zündung an, dann verbinden."));
      let settings = settingsStore.get().values;
      if (settings.autoConnect && settings.lastPort) emitApp("connect:auto", settings.lastPort);
      // Asked once, on every installation, also after an update from a
      // version without the question: nothing goes to GitHub before a yes.
      // Runs from the command line (a page, the demo car) are not asked, and
      // nobody whose updates come from a store.
      const store = await askStore();
      const automated = startPage !== null || new URLSearchParams(location.search).has("demo");
      // Not on the first start either: there the assistant leads to the
      // adapter, and the question would lie over the search for it. Until it
      // is answered at the next start, nothing is looked up.
      const firstStart = setupStore.get().open;
      if (!automated && !cancelled) await tellDamagedSettings();
      if (!settings.updateChoiceMade && !automated && !store && !cancelled && !firstStart) {
        const yes = await confirm({
          title: tu("Nach Updates suchen?"),
          text: isMobileApp
            ? tu(
                "Caruspex kann beim Start und alle sechs Stunden bei GitHub nachsehen, ob es eine neue Version gibt. GitHub sieht dabei die IP-Adresse dieses Geräts und die Version von Caruspex, sonst nichts. In den Einstellungen lässt sich das jederzeit ändern.",
              )
            : tu(
                "Caruspex kann beim Start und alle sechs Stunden bei GitHub nachsehen, ob es eine neue Version gibt. Dabei sieht GitHub wie bei jedem Download die IP-Adresse dieses Rechners; Caruspex selbst sendet und speichert dabei nichts weiter. Ohne die Suche ab und zu auf der Release-Seite nachsehen. In den Einstellungen lässt sich das jederzeit ändern.",
              ),
          confirm: tu("Ja, nach Updates suchen"),
          cancel: tu("Nein"),
          icon: "download",
        });
        settings = { ...settingsStore.get().values, checkUpdates: yes, updateChoiceMade: true };
        await applySettings(settings);
      }
      if (settings.checkUpdates && settings.updateChoiceMade) {
        try {
          const found = await call("check_for_update");
          if (found && !cancelled) {
            setUpdate(found);
            appendLog(t(MW, "Neue Version verfügbar: %1", found.version));
            // Asks at start; with the setting on it installs right away.
            const latest = settingsStore.get().values;
            setUpdateDialog({ autoStart: latest.autoInstallUpdates && found.canInstall });
          }
        } catch {
          // Offline: say nothing.
        }
      }
      if (startPage) {
        if (isPageId(startPage)) navigate(startPage);
        else void openDevPage(startPage);
        if (startPage === "log") setLogOpen(true);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [startPage]);

  return (
    <div className="window">
      <TitleBar
        version={version}
        update={update}
        onOpenUpdate={() => setUpdateDialog({ autoStart: false })}
        logOpen={logOpen}
        onToggleLog={() => setLogOpen((v) => !v)}
        onReport={() => reportProblem()}
        onSearch={phone ? undefined : () => setSearching(true)}
        onToggleSidebar={phone ? undefined : () => setCompact((v) => !v)}
        demoClock={
          demoClock ? (
            <Suspense fallback={null}>
              <DemoClockControl />
            </Suspense>
          ) : null
        }
      />
      <div className="window-body">
        <Sidebar compact={compact && !phone} menuOpen={phone && menuOpen} onNavigate={() => setMenuOpen(false)} />
        {phone && menuOpen ? <div className="menu-backdrop" onClick={() => setMenuOpen(false)} /> : null}
        <main className="content">
          <PageHost />
          <LogDrawer open={logOpen} onClose={() => setLogOpen(false)} />
        </main>
      </div>
      {phone ? (
        <BottomBar menuOpen={menuOpen} onToggleMenu={() => setMenuOpen((v) => !v)} onNavigate={() => setMenuOpen(false)} />
      ) : null}
      {searching ? (
        <Suspense fallback={null}>
          <PageSearch onClose={() => setSearching(false)} />
        </Suspense>
      ) : null}
      <Toaster onError={reportAction} />
      {update && updateDialog ? (
        <UpdateDialog update={update} autoStart={updateDialog.autoStart} onClose={() => setUpdateDialog(null)} />
      ) : null}
      {reportOpen ? (
        <Suspense>
          <ReportPreview />
        </Suspense>
      ) : null}
      <ProblemHost />
      <AiCallsHost />
      <TestReportHost />
      <WholeCheckHost />
      <VehicleIdPromptHost />
      <SetupHost />
    </div>
  );
}
