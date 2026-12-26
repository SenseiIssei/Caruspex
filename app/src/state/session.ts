// Everything known about the car that is connected right now, collected from
// the backend events in one place (VehicleState.cpp), plus the connection
// state of the title bar, the log and the settings. The wiring MainWindow did
// between the worker and the garage lives here too.
import { call, on } from "../api";
import type {
  AppSettings,
  ConnectRoute,
  FaultRow,
  FreezeFrameRow,
  HealthFindingRow,
  J1939IdRow,
  J1939UnitRow,
  LeftOutRow,
  LiveRow,
  MonitorRow,
  ReportFinding,
  StatusRow,
  UdsEcuRow,
  VehicleGenerationInfo,
} from "../api";
import { DEFAULT_SETTINGS } from "../api";
import { confirm } from "../components/Modal";
import { toast } from "../components/Toast";
import { t, tn } from "../i18n";
import { paced } from "../lib/clock";
import { FrameNotifier } from "../lib/frames";
import { createStore, emitApp, useStore } from "../lib/store";
import { warningTone } from "../lib/tone";
import { withoutGone } from "../lib/unitFaults";
import { gradeCaption, type Grade } from "../lib/rating";
import { RENAMED, identifyVin, modelKey, type IdentifiedVehicle } from "../lib/vehicleIdentity";
import { addCheck, addLimits, findCar, garageStore, isoNow, latestOdometer, rememberConnection, serviceStatus, setModel, touchCar } from "./garage";
import { limitStore } from "./liveLimits";
import { noteCleared, noteReturned } from "./repairs";

const MW = "caruspex::MainWindow";

export type Link = "offline" | "connecting" | "online" | "error";

export interface ReadinessRow {
  name: string;
  ready: boolean;
}

// What the start page found, for the report (DashboardPage::findings()).
export interface DashboardFinding {
  icon: string;
  // "bad" | "warn" | "good" | "info": the colour of the finding.
  tone: "bad" | "warn" | "good" | "info";
  title: string;
  text: string;
  meta: string;
}

export interface SessionState {
  link: Link;
  linkText: string;
  connected: boolean;
  reconnecting: boolean;
  busy: boolean;
  adapter: string;
  transport: string;
  protocol: string;
  // Connected through a raw CAN interface: TP 2.0 for older VAG cars works.
  rawCan: boolean;
  // Connected to a truck over SAE J1939.
  j1939: boolean;
  // J1939: the control units with their lamps, and their identification.
  j1939Units: J1939UnitRow[];
  j1939Ids: J1939IdRow[];
  // The extra CAN buses the OBDLink of this connection can switch to:
  // "ms" (Ford MS-CAN), "sw" (GM single wire CAN). Empty for an ELM327.
  stnBuses: string[];
  // The way the connection went, remembered in the garage with the VIN.
  route: ConnectRoute | null;
  connectedAt: string;
  vin: string;
  identity: IdentifiedVehicle | null;
  haveFaults: boolean;
  faults: FaultRow[];
  // Codes that came up on this drive while values were read, as long as they
  // are in the fault memory (driving mode).
  newFaults: FaultRow[];
  // The last look for new codes got no whole answer: not "no faults".
  watchUnread: boolean;
  status: StatusRow | null;
  freezeCode: string;
  freezeRows: LiveRow[];
  freezeFrames: FreezeFrameRow[];
  monitors: MonitorRow[];
  calibration: string;
  ecuName: string;
  supportedPids: number[];
  // Score of the last health evaluation, -1 if none yet, with what the start
  // page shows for it.
  score: number;
  scoreCaption: string;
  findings: DashboardFinding[];
  // The findings of the last full health check, for "Was soll ich jetzt tun?".
  healthFindings: HealthFindingRow[];
  recording: boolean;
  // The file of the last recording of this run, for "Mitschnitt teilen".
  lastRecording: string;
  // Due and nearly due service items of the connected car (badge).
  servicesDue: number;
  // Control units of the last scan of all units (EcuPage::results()), for
  // the report.
  udsEcus: UdsEcuRow[];
  // Units an earlier scan found on another bus of the same connection (the
  // MS-CAN or SW-CAN of an OBDLink), for the X-ray view.
  udsOtherBuses: UdsEcuRow[];
  // Units the last scan did not ask because that can set off the alarm, and
  // that the user has not asked since.
  udsLeftOut: LeftOutRow[];
}

const initial: SessionState = {
  link: "offline",
  linkText: "",
  connected: false,
  reconnecting: false,
  busy: false,
  adapter: "",
  transport: "",
  protocol: "",
  rawCan: false,
  j1939: false,
  j1939Units: [],
  j1939Ids: [],
  stnBuses: [],
  route: null,
  connectedAt: "",
  vin: "",
  identity: null,
  haveFaults: false,
  faults: [],
  newFaults: [],
  watchUnread: false,
  status: null,
  freezeCode: "",
  freezeRows: [],
  freezeFrames: [],
  monitors: [],
  calibration: "",
  ecuName: "",
  supportedPids: [],
  score: -1,
  scoreCaption: "",
  findings: [],
  healthFindings: [],
  recording: false,
  lastRecording: "",
  servicesDue: 0,
  udsEcus: [],
  udsOtherBuses: [],
  udsLeftOut: [],
};

export const session = createStore<SessionState>(initial);

export function useSession<S>(selector: (s: SessionState) => S): S {
  return useStore(session, selector);
}

// Latest reading per live key, kept outside the store: it changes many times
// a second and only a few places read it directly.
export const live = new Map<number, LiveRow>();

// Which keys of `live` changed, for the pages that show them (useLiveRows in
// state/liveView.ts): told ten times a second at most, not once per reading.
// Nobody reads digits faster, and every picture costs the whole browser work.
export const liveFrames = new FrameNotifier<number>(paced(100));

export function liveValue(pid: number, fallback = 0): number {
  return live.get(pid)?.value ?? fallback;
}

export function readiness(status: StatusRow | null = session.get().status): ReadinessRow[] {
  if (!status) return [];
  const rows: ReadinessRow[] = [];
  for (let i = 0; i < status.monitorNames.length && i < status.monitorReady.length; i++) {
    rows.push({ name: status.monitorNames[i]!, ready: status.monitorReady[i]! });
  }
  return rows;
}

// --- Settings -------------------------------------------------------------------------

// modeOverride: the mode of --mode or ?mode= for this run only, null for the
// setting.
export const settingsStore = createStore<{ values: AppSettings; loaded: boolean; modeOverride: boolean | null }>({
  values: DEFAULT_SETTINGS,
  loaded: false,
  modeOverride: null,
});

export function useSettings(): AppSettings {
  return useStore(settingsStore, (s) => s.values);
}

// Profi mode: every page. Beginners see the everyday ones.
export function useProMode(): boolean {
  return useStore(settingsStore, (s) => s.modeOverride ?? s.values.proMode);
}

// Switches the mode for good (the settings switch and the hints on the pages).
export function setProMode(on: boolean): void {
  settingsStore.set({ modeOverride: null });
  void applySettings({ ...settingsStore.get().values, proMode: on });
}

// Saves, passes them on to the backend and to the pages (applySettings).
export async function applySettings(values: AppSettings): Promise<void> {
  const before = settingsStore.get().values;
  settingsStore.set({ values });
  await call("save_settings", { values });
  if (values.logToFile && values.logPath && (!before.logToFile || before.logPath !== values.logPath)) {
    appendLog(t(MW, "Protokoll wird zusätzlich nach %1 geschrieben.", values.logPath));
  }
}

// --- Log --------------------------------------------------------------------------------

// total: lines added so far, clears: how often the log was emptied; with both
// the log panel can tell which of `lines` are new and append only those.
export const logStore = createStore<{ lines: string[]; total: number; clears: number }>({ lines: [], total: 0, clears: 0 });

// A line the interface logs itself: shown and, like everything in
// MainWindow::appendLog, written to the log file when one is open.
export function appendLog(line: string): void {
  showLog(line);
  void call("write_log", { line }).catch(() => undefined);
}

// Only shows the line. The worker's own lines (log_line) are already in the
// log file when they arrive. A scan sends hundreds of lines a second: they
// reach the log panel together every 150 ms, so the page (and the X-ray
// view) is not drawn again for every single line.
let pendingLines: string[] = [];
let flushTimer: ReturnType<typeof setTimeout> | null = null;

function flushLog(): void {
  flushTimer = null;
  const add = pendingLines;
  pendingLines = [];
  if (!add.length) return;
  logStore.set((s) => {
    const lines = s.lines.concat(add);
    return { lines: lines.length > 5000 ? lines.slice(-5000) : lines, total: s.total + add.length };
  });
}

function showLog(line: string): void {
  const now = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  pendingLines.push(`${p(now.getHours())}:${p(now.getMinutes())}:${p(now.getSeconds())}  ${line}`);
  flushTimer ??= setTimeout(flushLog, 150);
}

export function clearLog(): void {
  pendingLines = [];
  logStore.set((s) => ({ lines: [], clears: s.clears + 1 }));
}

// --- Title bar ---------------------------------------------------------------------------

export function setLink(link: Link, text: string): void {
  session.set({ link, linkText: text });
}

// --- Garage hand-over ------------------------------------------------------------------

// The last full health check. A lost link ends it on the start page, but when
// the same car is back with the same codes, the simple rating of the start
// page does not take its place in the garage.
let fullCheck: { vin: string; score: number; codes: string; at: number } | null = null;

const codesNow = () => session.get().faults.map((f) => f.code).sort().join();

function scoreForGarage(): number {
  const { vin, score } = session.get();
  const full = fullCheck;
  if (!full || full.vin !== vin || full.codes !== codesNow() || Date.now() - full.at > 15 * 60_000) return score;
  return full.score;
}

// Stores the current check in the garage, once VIN and faults are known.
export function recordCheck(): void {
  const s = session.get();
  if (!s.vin || !s.haveFaults) return;
  noteReturned(s.vin, s.faults);
  addCheck(s.vin, {
    when: isoNow(),
    score: scoreForGarage(),
    mil: s.status?.mil ?? false,
    openMonitors: readiness(s.status).filter((r) => !r.ready).length,
    odometerKm: live.has(0xa6) ? liveValue(0xa6) : -1,
    codes: s.faults.map((f) => f.code),
    texts: s.faults.map((f) => f.text),
  });
}

// Due and nearly due service items of the connected car: badge and toast.
export function remindServices(withToast: boolean): void {
  const vin = session.get().vin;
  const car = vin ? findCar(vin) : undefined;
  if (!car) {
    session.set({ servicesDue: 0 });
    return;
  }
  const km = live.has(0xa6) ? liveValue(0xa6) : latestOdometer(vin);
  const lines: string[] = [];
  for (const st of serviceStatus(car, km)) {
    if (st.state === "due" || st.state === "soon") lines.push(`${st.service.title}: ${st.text}`);
  }
  session.set({ servicesDue: lines.length });
  if (withToast && lines.length > 0) toast(t(MW, "Wartung: %1", lines.join(", ")), "warning", 8000);
}

// --- Report -------------------------------------------------------------------------------

// The findings of the start page with their level (collectReportExtras).
export function reportFindings(): ReportFinding[] {
  return session.get().findings.map((f) => ({
    severity:
      f.tone === "bad" ? t(MW, "Hoch") : f.tone === "warn" ? t(MW, "Mittel") : f.tone === "good" ? t(MW, "In Ordnung") : t(MW, "Hinweis"),
    title: f.title,
    text: f.text,
  }));
}

// --- Wiring ---------------------------------------------------------------------------------

function resetVehicle(): Partial<SessionState> {
  live.clear();
  liveFrames.markAll();
  return {
    connected: false,
    reconnecting: false,
    adapter: "",
    transport: "",
    protocol: "",
    rawCan: false,
    j1939: false,
    j1939Units: [],
    j1939Ids: [],
    stnBuses: [],
    route: null,
    connectedAt: "",
    vin: "",
    identity: null,
    haveFaults: false,
    faults: [],
    newFaults: [],
    watchUnread: false,
    status: null,
    freezeCode: "",
    freezeRows: [],
    freezeFrames: [],
    monitors: [],
    calibration: "",
    ecuName: "",
    supportedPids: [],
    score: -1,
    healthFindings: [],
    udsEcus: [],
    udsOtherBuses: [],
    udsLeftOut: [],
  };
}

// Said once per connection, as soon as the car is known: reading a car of
// this brand can set off its alarm. Nothing for most brands.
async function sayAlarmNotice(brand: string): Promise<void> {
  const text = await call("alarm_notice", { brand }).catch(() => "");
  if (text) await confirm({ title: t(MW, "Vor dem Auslesen"), text, confirm: t(MW, "Verstanden"), icon: "alert" });
}

// The checks look up packs and target values for the model as well.
function tellModel(vin: string, model: string): void {
  void call("picked_model", { vin, model: RENAMED[model] ?? model }).catch(() => undefined);
}

async function onVin(vin: string): Promise<void> {
  const saved = findCar(vin)?.model;
  if (saved) tellModel(vin, saved);
  // Recognise the car: name, picture and the brand for maker codes.
  const car = await identifyVin(vin, saved);
  if (session.get().vin !== vin) return;
  session.set({ identity: car });
  void sayAlarmNotice(car.codeBrand || car.brand);
  if (car.known) toast(t(MW, "Erkannt: %1", car.title), "success");
  touchCar(vin, car.title, car.subtitle, car.body);
  rememberConnection(vin, session.get().route, session.get().adapter);
  setTimeout(() => remindServices(true), 1500);
  recordCheck();
}

// The owner says which of the models that fit the VIN it is. The garage keeps
// it, so the question comes once per car.
export async function chooseModel(g: VehicleGenerationInfo): Promise<void> {
  const { vin } = session.get();
  const car = await identifyVin(vin, modelKey(g));
  if (session.get().vin !== vin) return;
  session.set({ identity: car });
  touchCar(vin, car.title, car.subtitle, car.body);
  setModel(vin, modelKey(g));
  tellModel(vin, modelKey(g));
}

// The VIN of the car a lost connection belonged to, null without a break.
let vinBefore: string | null = null;

// The first word on the VIN after a break. Only the same VIN keeps the new
// codes: the adapter may sit in another car by now.
function afterBreak(raw: string): void {
  if (vinBefore === null) return;
  const vin = raw.trim().toUpperCase();
  if (!vin || vin !== vinBefore) session.set({ newFaults: [] });
  vinBefore = null;
}

function setVin(raw: string): void {
  const clean = raw.trim().toUpperCase();
  if (!clean || clean === session.get().vin) return;
  session.set({ vin: clean });
  void onVin(clean);
}

let started = false;

export function startSession(): void {
  if (started) return;
  started = true;

  // In the background the worker looks for no new connection, and a quiet
  // car is asked less and less often (worker/reconnect.rs).
  if (typeof document !== "undefined") {
    // Whether the worker was not told the last time: then it is told again
    // at the next change, or when the connection comes or goes.
    let untold = false;
    const tellForeground = () => {
      const foreground = document.visibilityState === "visible";
      call("set_foreground", { foreground }).then(
        () => {
          untold = false;
        },
        (error: unknown) => {
          untold = true;
          console.warn("set_foreground failed", error);
        },
      );
    };
    const tellAgain = () => {
      if (untold) tellForeground();
    };
    document.addEventListener("visibilitychange", tellForeground);
    on("connected", tellAgain);
    on("closed", tellAgain);
    tellForeground();
  }

  on("log_line", ({ line }) => showLog(line));
  on("log_lines", ({ lines }) => lines.forEach(showLog));
  on("busy", ({ active }) => session.set({ busy: active }));

  on("connected", ({ adapter, transport, protocol, rawCan, stnBuses, route, j1939, again }) => {
    const { newFaults } = session.get();
    if (!again) vinBefore = null;
    session.set({
      ...resetVehicle(),
      // Back by itself: what came up on this drive still counts.
      ...(again ? { newFaults } : {}),
      connected: true,
      adapter,
      transport,
      protocol,
      rawCan: rawCan === true,
      j1939: j1939 === true,
      stnBuses: stnBuses ?? [],
      route: route ?? null,
      connectedAt: isoNow(),
      link: "online",
      linkText: t(MW, "Verbunden · %1", protocol),
    });
    toast(t(MW, "Verbunden über %1. Protokoll: %2", transport, protocol), "success");
    // After connecting the start page is the natural place to go; whoever
    // lost the link for a moment stays where they are. The VIN comes right
    // after, so the garage recognises the car.
    if (!again) emitApp("navigate", "start");
    setTimeout(() => void call("read_details"), 0);
  });

  on("failed", ({ error }) => {
    if (!session.get().connected) setLink("error", t(MW, "Keine Verbindung"));
    appendLog(error);
  });

  on("closed", ({ lost, reconnecting }) => {
    const { newFaults, vin } = session.get();
    vinBefore = lost ? vin || vinBefore || "" : null;
    const retrying = Boolean(lost && reconnecting);
    session.set({
      ...resetVehicle(),
      ...(lost ? { newFaults } : {}),
      reconnecting: retrying,
      recording: false,
      link: lost ? "error" : "offline",
      linkText: lost
        ? retrying
          ? t(MW, "Verbindet erneut ...")
          : t(MW, "Verbindung verloren")
        : t(MW, "Nicht verbunden"),
      servicesDue: 0,
    });
    appendLog(t(MW, "Verbindung getrennt."));
  });

  on("reconnecting", ({ active }) => {
    session.set((s) => ({
      reconnecting: active,
      ...(active || s.link !== "error" ? {} : { linkText: t(MW, "Verbindung verloren") }),
    }));
  });

  on("j1939_units", ({ units }) => session.set({ j1939Units: units }));
  on("j1939_ids", ({ units }) => session.set({ j1939Ids: units }));

  on("faults", ({ rows }) => {
    session.set((s) => ({
      faults: rows,
      udsEcus: withoutGone(s.udsEcus, s.faults, rows),
      newFaults: s.newFaults.filter((f) => rows.some((r) => r.code === f.code && !r.permanent)),
      haveFaults: true,
    }));
    recordCheck();
  });

  // The list still shows what stood in the memory; the new one follows.
  on("memory_cleared", () => {
    const { vin, faults } = session.get();
    if (vin) noteCleared(vin, faults);
  });

  on("new_faults", ({ rows, before }) => {
    // Such a code may already be in the list as a permanent one.
    const codes = new Set(rows.map((r) => r.code));
    session.set((s) => ({
      faults: [...s.faults.filter((f) => !codes.has(f.code)), ...rows],
      newFaults: before ? s.newFaults : [...s.newFaults.filter((f) => !codes.has(f.code)), ...rows],
    }));
    recordCheck();
    if (before) return;
    for (const row of rows) toast(t(MW, "Neuer Fehlercode: %1", `${row.code}, ${row.text}`), "warning", 12000);
    if (limitStore.get().sound) warningTone();
  });

  on("fault_watch", ({ read }) => session.set({ watchUnread: !read }));

  on("status", ({ row }) => {
    if (row.valid) session.set({ status: row });
  });

  on("vehicle_info", ({ vin, freezeCode, freezeRows }) => {
    afterBreak(vin);
    session.set({ freezeCode, freezeRows });
    setVin(vin);
  });

  on("freeze_frames", ({ frames }) => session.set({ freezeFrames: frames }));

  on("identity", ({ vin, calibration, ecuName }) => {
    session.set({ calibration, ecuName });
    setVin(vin);
  });

  on("monitor_results", ({ rows }) => {
    session.set({ monitors: rows });
    const { vin } = session.get();
    if (vin) addLimits(vin, rows);
  });
  // A scan of another bus (MS-CAN, SW-CAN of an OBDLink) keeps the units
  // found on the others for the X-ray view.
  on("uds_scan_started", ({ bus, leftOut }) =>
    session.set((s) => {
      const scanned = bus ?? "hs";
      const kept = [...s.udsOtherBuses, ...s.udsEcus].filter((e) => (e.bus ?? "hs") !== scanned);
      return { udsEcus: [], udsOtherBuses: kept, udsLeftOut: leftOut ?? [] };
    }),
  );
  on("uds_ecu_result", ({ row }) =>
    session.set((s) => {
      const list = s.udsEcus.filter((e) => !(e.request === row.request && e.response === row.response));
      return { udsEcus: [...list, row] };
    }),
  );
  on("uds_left_out_result", ({ request }) =>
    session.set((s) => ({ udsLeftOut: s.udsLeftOut.filter((u) => u.request !== request) })),
  );
  on("supported_pids", ({ pids }) => session.set({ supportedPids: pids }));

  on("live_values", ({ rows }) => {
    for (const row of rows) {
      live.set(row.pid, row);
      liveFrames.mark(row.pid);
    }
    if (!rows.some((row) => row.pid === 0xa6)) return;
    // The odometer often arrives after the faults: store it with the check
    // of this session (it replaces the one from a minute ago).
    const vin = session.get().vin;
    const car = vin ? findCar(vin) : undefined;
    const last = car?.checks[car.checks.length - 1];
    if (last && last.odometerKm < 0 && Date.now() - new Date(last.when).getTime() < 15 * 60 * 1000) recordCheck();
  });

  on("kkl_message", ({ message }) => appendLog(message));

  on("adapter_found", ({ device }) => {
    const values = { ...settingsStore.get().values, lastPort: device };
    void applySettings(values);
    emitApp("connect:port-found", device);
    toast(t(MW, "Adapter an %1 gefunden.", device), "success");
  });

  on("recording_state", ({ active, path, exchanges, error }) => {
    session.set({ recording: active });
    if (!active && path && !error) session.set({ lastRecording: path });
    if (error) toast(error, "error");
    else if (active) toast(t(MW, "Zeichne auf nach %1", path), "info");
    else if (path) toast(tn(MW, "Aufzeichnung gespeichert: %1 (%n Anfragen)", exchanges, path), "success");
  });

  on("health_result", ({ row }) => {
    if (row.score < 0) {
      // Nothing was read: the start page keeps what it knows.
      toast(row.summary, "warning");
      return;
    }
    session.set({ healthFindings: row.findings });
    fullCheck = { vin: session.get().vin, score: row.score, codes: codesNow(), at: Date.now() };
    toast(t(MW, "Gesundheitscheck fertig: %1 Punkte.", row.score), row.grade === 0 ? "success" : "warning");
    emitApp("dashboard:health", { score: row.score, caption: gradeCaption(row.grade as Grade), findings: row.findings });
  });

  garageStore.subscribe(() => remindServices(false));
}

// Called by the connect page before every attempt (the log line and the
// capsule MainWindow set).
export function markConnecting(logLine: string): void {
  appendLog(logLine);
  setLink("connecting", t(MW, "Verbinde ..."));
}
