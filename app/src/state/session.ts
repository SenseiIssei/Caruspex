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
  FunctionUnit,
  HealthFindingRow,
  J1939IdRow,
  J1939UnitRow,
  LeftOutRow,
  LiveRow,
  MonitorRow,
  ReportFinding,
  StatusRow,
  UdsEcuRow,
  AdapterKey,
  CarFingerprint,
  VehicleGenerationInfo,
  VehicleIdentifiedEvent,
} from "../api";
import { DEFAULT_SETTINGS } from "../api";
import { confirm } from "../components/Modal";
import { toast } from "../components/Toast";
import { t, tn } from "../i18n";
import { paced } from "../lib/clock";
import { FrameNotifier } from "../lib/frames";
import { kklOnlyReads } from "../lib/platform";
import { createStore, emitApp, useStore } from "../lib/store";
import { warningTone } from "../lib/tone";
import { scanBus, withoutGone } from "../lib/unitFaults";
import { gradeCaption, type Grade } from "../lib/rating";
import { RENAMED, generationOf, identifyGeneration, identifyVin, modelKey, unknownTitle, type IdentifiedVehicle } from "../lib/vehicleIdentity";
import { addCheck, addLimits, addUsual, carKey, dropFuelSearches, findCar, garageStore, isoNow, latestOdometer, learnFuelReserve, rememberConnection, serviceStatus, setDedicatedAdapter, setModel, touchCar, updateCarFingerprint } from "./garage";
import { carValue, connectSession } from "./carAccess";
import { limitStore } from "./liveLimits";
import { noteCleared, noteReturned } from "./repairs";
import { usedCarStore } from "./usedCar";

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

export interface UnitVin {
  vin: string;
  unit: string;
  // Two units tell different ones: vin is empty.
  conflict: boolean;
  // The sentence about it for the start page.
  text: string;
}

export interface SessionState {
  link: Link;
  linkText: string;
  // The unit a KKL cable talks to right now, "01 Motor"; "" while a page has
  // the cable and has not said which.
  kklUnit: string;
  // Which measuring block the values of that connection come from, by PID.
  // standard: quite the value OBD means by it.
  kklSources: Readonly<Record<number, { block: number; standard: boolean }>>;
  connected: boolean;
  reconnecting: boolean;
  busy: boolean;
  adapter: string;
  transport: string;
  protocol: string;
  // Connected through a raw CAN interface: TP 2.0 for older VAG cars works.
  rawCan: boolean;
  // The adapter reaches the units of older VW, Audi, Seat and Skoda.
  olderVag: boolean;
  // Connected to a truck over SAE J1939.
  j1939: boolean;
  // J1939: the control units with their lamps, and their identification.
  j1939Units: J1939UnitRow[];
  j1939Ids: J1939IdRow[];
  // The extra CAN buses the OBDLink of this connection can switch to:
  // "ms" (Ford MS-CAN), "sw" (GM single wire CAN). Empty for an ELM327.
  stnBuses: string[];
  // The way the connection went, remembered in the garage with the car id.
  route: ConnectRoute | null;
  connectedAt: string;
  // Stable key of the selected Garage car (equals vin for VIN cars, or a
  // generated id for cars without a VIN).
  carId: string;
  vin: string;
  // The VIN a scan read from another control unit when the car told none
  // (state/unitVin.ts). Never a proof of which car this is.
  unitVin: UnitVin | null;
  // Connect-time identification prompt when a VIN-less car is unmatched, tied,
  // or its Dedicated adapter contradicts the connected vehicle.
  pendingIdPrompt: VehicleIdentifiedEvent | null;
  lastFingerprint: CarFingerprint | null;
  adapterMismatch: boolean;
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
  // The standard PIDs there are values for: the ones of the car, and the ones
  // an own value stands in for. Empty while the car has not said.
  supportedPids: number[];
  carPids: number[];
  standIns: number[];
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
  // What the connection goes through ("elm327", "obdlink" ...), and the units
  // the pages of the K-line found over a cable of their own.
  port: string;
  lineUnits: LineUnit[];
}

export interface LineUnit extends FunctionUnit {
  name: string;
  port: string;
}

const initial: SessionState = {
  link: "offline",
  linkText: "",
  kklUnit: "",
  kklSources: {},
  connected: false,
  reconnecting: false,
  busy: false,
  adapter: "",
  transport: "",
  protocol: "",
  rawCan: false,
  olderVag: false,
  j1939: false,
  j1939Units: [],
  j1939Ids: [],
  stnBuses: [],
  route: null,
  connectedAt: "",
  carId: "",
  vin: "",
  unitVin: null,
  pendingIdPrompt: null,
  lastFingerprint: null,
  adapterMismatch: false,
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
  carPids: [],
  standIns: [],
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
  port: "elm327",
  lineUnits: [],
};

export const session = createStore<SessionState>(initial);
connectSession({
  activeId: () => session.get().carId || session.get().vin,
  subscribe: (changed) => session.subscribe(changed),
});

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
  const row = live.get(pid);
  return row && !row.text ? row.value : fallback;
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
  // They apply now, but would be gone after the next start.
  await call("save_settings", { values }).catch(() => toast(t("caruspex::GaragePage", "Speichern hat nicht geklappt."), "error"));
  if (values.logToFile && values.logPath && (!before.logToFile || before.logPath !== values.logPath)) {
    appendLog(t(MW, "Protokoll wird zusätzlich nach %1 geschrieben.", values.logPath));
  }
}

// --- Log --------------------------------------------------------------------------------

// Lines the log window keeps; a log file has all of them.
const LOG_LINES = 2000;

// total: lines added so far, clears: how often the log was emptied; with both
// the log panel can tell which of `lines` are new and append only those.
export const logStore = createStore<{ lines: string[]; total: number; clears: number }>({ lines: [], total: 0, clears: 0 });

// A line the interface logs itself: shown and, like everything in
// MainWindow::appendLog, written to the log file when one is open.
export function appendLog(line: string): void {
  void call("write_log", { line }).then(showLog, () => undefined);
}

// Only shows the line, which the backend has cleaned (LogView). The worker's
// own lines (log_line) are already in the log file when they arrive. A scan sends hundreds of lines a second: they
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
    return { lines: lines.length > LOG_LINES ? lines.slice(-LOG_LINES) : lines, total: s.total + add.length };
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
let fullCheck: { carId: string; score: number; codes: string; at: number } | null = null;

// Which codes the fault memory holds, to see whether a result still fits.
export const codesOf = (faults: readonly { code: string }[]): string => faults.map((f) => f.code).sort().join();
const codesNow = () => codesOf(session.get().faults);
const activeCarId = (s = session.get()): string => s.carId || s.vin;

function scoreForGarage(): number {
  const s = session.get();
  const carId = activeCarId(s);
  const full = fullCheck;
  if (!full || full.carId !== carId || full.codes !== codesNow() || Date.now() - full.at > 15 * 60_000) return s.score;
  return full.score;
}

// Stores the current check in the garage, once the car and faults are known.
export function recordCheck(): void {
  const s = session.get();
  const carId = settledCarId();
  if (!carId || !s.haveFaults) return;
  noteReturned(carId, s.faults);
  addCheck(carId, {
    when: isoNow(),
    score: scoreForGarage(),
    mil: s.status?.mil ?? false,
    openMonitors: readiness(s.status).filter((r) => !r.ready).length,
    odometerKm: liveValue(0xa6, -1),
    codes: s.faults.map((f) => f.code),
    texts: s.faults.map((f) => f.text),
  });
}

// Due and nearly due service items of the connected car: badge and toast.
export function remindServices(withToast: boolean): void {
  const carId = activeCarId();
  const car = carId ? findCar(carId) : undefined;
  if (!car) {
    session.set({ servicesDue: 0 });
    return;
  }
  const odometer = live.get(0xa6);
  const km = odometer && !odometer.text ? odometer.value : latestOdometer(carId);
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

// The connection and what belongs to it. The car's results, and which car
// they are of, stay until another car is there.
function resetConnection(): Partial<SessionState> {
  const { carId, vin, unitVin, identity, calibration, ecuName, j1939Units, j1939Ids, haveFaults, faults, newFaults,
    watchUnread, status, freezeCode, freezeRows, freezeFrames, monitors, score, scoreCaption, findings, healthFindings, udsEcus,
    udsOtherBuses, udsLeftOut, lineUnits } = session.get();
  return {
    ...resetVehicle(),
    carId, vin, unitVin, identity, calibration, ecuName, j1939Units, j1939Ids, haveFaults, faults, newFaults,
    watchUnread, status, freezeCode, freezeRows, freezeFrames, monitors, score, scoreCaption, findings, healthFindings, udsEcus,
    udsOtherBuses, udsLeftOut, lineUnits,
  };
}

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
    olderVag: false,
    kklUnit: "",
    kklSources: {},
    j1939: false,
    j1939Units: [],
    j1939Ids: [],
    stnBuses: [],
    route: null,
    connectedAt: "",
    carId: "",
    vin: "",
    unitVin: null,
    pendingIdPrompt: null,
    lastFingerprint: null,
    adapterMismatch: false,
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
    carPids: [],
    score: -1,
    healthFindings: [],
    udsEcus: [],
    udsOtherBuses: [],
    udsLeftOut: [],
    port: "elm327",
    lineUnits: [],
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

async function onVin(vin: string, { selectedId, fingerprint }: { selectedId?: string; fingerprint?: CarFingerprint }): Promise<void> {
  const saved = carValue("Model", findCar(selectedId || vin));
  if (saved) tellModel(vin, saved);
  // Recognise the car: name, picture and the brand for maker codes.
  const ended = connectionsEnded;
  const car = await identifyVin(vin, saved);
  const { vin: now, carId } = session.get();
  // The connection ended meanwhile: the lookup says nothing about a car now.
  if (ended !== connectionsEnded) return;
  if (now !== vin) return;
  // The owner chose another car of the garage meanwhile: its model counts.
  if (selectedId && carId && carId !== selectedId) return onVin(vin, { selectedId: carId });
  session.set({ identity: car });
  void sayAlarmNotice(car.codeBrand || car.brand);
  // A worker-selected car already went through selectGarageCar. Looking it
  // up again by VIN could create a second entry for a dedicated adapter.
  if (selectedId) {
    // First met by a version that did not know the maker yet: the garage
    // still calls it unknown. A name the owner gave stays.
    const name = findCar(selectedId)?.name;
    if (car.known && (name === "" || name === unknownTitle())) touchCar(selectedId, car.title, car.subtitle, car.body);
    return;
  }
  if (car.known) toast(t(MW, "Erkannt: %1", car.title), "success");
  touchCar(vin, car.title, car.subtitle, car.body);
  const savedCar = findCar(vin);
  if (savedCar && fingerprint) updateCarFingerprint(carKey(savedCar), fingerprint);
  if (savedCar && session.get().vin === vin) session.set({ carId: carKey(savedCar) });
  rememberConnection(savedCar ? carKey(savedCar) : vin, session.get().route, session.get().adapter);
  setTimeout(() => remindServices(true), 1500);
  recordCheck();
}

// A car that tells no VIN is what the garage knows of it: the number its owner
// typed, or the model its owner picked. That one also counts more than a
// number (told) from a control unit that may come from another car.
export async function identifySaved(id: string, told = ""): Promise<void> {
  const saved = findCar(id);
  const number = saved?.vin || told;
  const typed = saved?.vin && !saved.vinUnit;
  const picked = typed ? null : await generationOf(carValue("Model", saved) ?? "").catch(() => null);
  const car = picked ? await identifyGeneration(picked, 0) : number ? await identifyVin(number, carValue("Model", saved)) : null;
  const { vin, carId } = session.get();
  if (!car?.known || vin || carId !== id) return;
  session.set({ identity: car });
  if (car.generation) tellModel("", modelKey(car.generation));
  void sayAlarmNotice(car.codeBrand || car.brand);
}

// The owner says which model it is: one of those that fit the VIN, or any for
// a car that tells none. The garage keeps it, so the question comes once per
// car.
export async function chooseModel(g: VehicleGenerationInfo): Promise<void> {
  const { vin, carId } = session.get();
  if (!vin) {
    const car = await identifyGeneration(g, 0);
    const now = session.get();
    if (!now.connected || now.vin || now.carId !== carId) return;
    session.set({ identity: car });
    if (carId) setModel(carId, modelKey(g));
    tellModel("", modelKey(g));
    void sayAlarmNotice(car.codeBrand || car.brand);
    return;
  }
  const car = await identifyVin(vin, modelKey(g));
  if (session.get().vin !== vin) return;
  session.set({ identity: car });
  touchCar(vin, car.title, car.subtitle, car.body);
  setModel(vin, modelKey(g));
  tellModel(vin, modelKey(g));
}

// The car id a lost connection belonged to, null without a break.
let carBefore: string | null = null;

// The first word on the car after a break. Only the same car keeps the new
// codes: the adapter may sit in another car by now.
function afterBreak(carId: string): void {
  if (carBefore === null) return;
  const clean = carId.trim();
  if (!clean || clean !== carBefore) session.set({ newFaults: [] });
  carBefore = null;
}

// Results read from one car. The connection, its supported values and the
// identity of the newly selected car stay.
function resetCarResults(): Partial<SessionState> {
  fullCheck = null;
  usedCarStore.set({ result: null, when: 0 });
  live.clear();
  liveFrames.markAll();
  return {
    unitVin: null,
    j1939Units: [],
    j1939Ids: [],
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
    score: -1,
    scoreCaption: "",
    findings: [],
    healthFindings: [],
    udsEcus: [],
    udsOtherBuses: [],
    udsLeftOut: [],
    lineUnits: [],
  };
}

// The interface knows of another car before the worker does. Nothing of the
// previous car is cleared yet: the worker saves it, resets and confirms with
// car_switched. Until then nothing is stored for a car, because a late answer
// of the previous car would land in the history of the new one.
function leaveCar(next: string): void {
  if (!next) return;
  const before = shownCar ? garageStore.get().cars.find((c) => carKey(c) === shownCar) : undefined;
  if (!before) {
    // No car of the Garage before: the first car known.
    settleCar(next);
    return;
  }
  if (shownCar === next || findCar(next) === before) {
    // The same car again.
    settleCar(next);
    return;
  }
  // Another car. Nothing is stored for a car until the worker confirms it.
  unsettled = true;
  emitApp("car:left");
}

// A new connection started and its car is not known yet.
// Nothing is stored for a car until the car is known.
let unsettled = false;
// How often a connection ended, to drop a VIN lookup that finishes after it.
let connectionsEnded = 0;

// The Garage car whose results are shown. It stays when a disconnect or a
// new connection forgets the selected car, so another car can be told apart.
let shownCar = "";

// The car whose results may be stored now, empty while it is not known.
function settledCarId(): string {
  // Without a car before, what is read is the first car known.
  return unsettled && shownCar ? "" : activeCarId();
}

// The car is known again, and it is the one whose results are shown.
function settleCar(car: string): void {
  unsettled = false;
  const known = findCar(car);
  shownCar = known ? carKey(known) : car;
}

function setVin(raw: string, fingerprint?: CarFingerprint): void {
  const clean = raw.trim().toUpperCase();
  if (!clean) return;
  const known = findCar(clean);
  const next = known ? carKey(known) : clean;
  if (clean === session.get().vin) {
    // The same VIN again, as after a reconnect: the car is known again.
    leaveCar(next);
    if (known && !session.get().carId) session.set({ carId: next });
    if (known && fingerprint) updateCarFingerprint(next, fingerprint);
    if (!known && !findCar(session.get().carId)) void onVin(clean, { fingerprint });
    return;
  }
  leaveCar(next);
  session.set({ vin: clean, carId: known ? carKey(known) : "", pendingIdPrompt: null });
  void onVin(clean, { fingerprint });
}

// Selects a Garage car (typically one without a VIN) for the active session,
// saves newly observed fingerprint fields, and optionally binds the adapter.
export function selectGarageCar(
  id: string,
  fingerprint?: CarFingerprint,
  dedicatedAdapter?: AdapterKey,
): void {
  if (!id) return;
  afterBreak(id);
  const car = findCar(id);
  const { vin, carId } = session.get();
  // Without a VIN the model hangs on the garage car.
  leaveCar(id);
  session.set({ carId: id, pendingIdPrompt: null, ...(vin || carId === id ? {} : { identity: null }) });
  if (!vin) void identifySaved(id);
  if (!vin && session.get().unitVin) void import("./unitVin").then((m) => m.takeUnitVin());
  if (fingerprint) updateCarFingerprint(id, fingerprint);
  if (dedicatedAdapter && dedicatedAdapter.kind && dedicatedAdapter.device) {
    setDedicatedAdapter(id, dedicatedAdapter);
  }
  rememberConnection(id, session.get().route, session.get().adapter);
  const recognized = carValue("Name", car);
  if (recognized) toast(t(MW, "Erkannt: %1", recognized), "success");
  setTimeout(() => remindServices(true), 1500);
  recordCheck();
}

export function dismissIdPrompt(): void {
  session.set({ pendingIdPrompt: null });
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

  on("connected", ({ adapter, transport, protocol, rawCan, olderVag, port, stnBuses, route, j1939, again }) => {
    const { newFaults } = session.get();
    if (!again) carBefore = null;
    // The car of every connection is not known yet, also when a lost link
    // came back by itself: nothing is stored for a car until it is known.
    // What was read from the car before stays on screen.
    unsettled = true;
    session.set({
      ...resetConnection(),
      // The car of a new connection is not known yet. A new connection by
      // hand also forgets the identity of the car before; an automatic one
      // keeps it until the car is asked.
      ...(again ? {} : { carId: "", vin: "", identity: null }),
      // Back by itself: what came up on this drive still counts.
      ...(again ? { newFaults } : {}),
      connected: true,
      adapter,
      transport,
      protocol,
      rawCan: rawCan === true,
      olderVag: olderVag === true,
      j1939: j1939 === true,
      port: port ?? "elm327",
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

  on("car_switched", ({ car }) => {
    session.set(resetCarResults());
    settleCar(car);
    remindServices(false);
  });

  on("closed", ({ lost, reconnecting }) => {
    const s = session.get();
    const carId = activeCarId(s);
    const { newFaults } = s;
    carBefore = lost ? carId || carBefore || "" : null;
    const retrying = Boolean(lost && reconnecting);
    dropFuelSearches();
    // Nothing is reset: the results stay until another car is there.
    connectionsEnded++;
    session.set({
      ...resetConnection(),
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
    const { faults } = session.get();
    const carId = settledCarId();
    if (carId) noteCleared(carId, faults);
    // The check from before names faults that are gone now.
    fullCheck = null;
    session.set({ healthFindings: [] });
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
    const clean = vin.trim().toUpperCase();
    const known = findCar(clean);
    afterBreak(known ? carKey(known) : clean);
    setVin(vin);
    session.set({ freezeCode, freezeRows });
  });

  on("vehicle_identified", (ev) => {
    session.set({ adapterMismatch: ev.adapterMismatch, lastFingerprint: ev.fingerprint });
    if (ev.outcome === "selected") {
      const matched = ev.carId ? findCar(ev.carId) : undefined;
      const vin = ev.vin.trim().toUpperCase();
      if (matched && carKey(matched) === ev.carId) {
        if (vin) session.set({ vin });
        selectGarageCar(ev.carId, ev.fingerprint);
        if (vin) void onVin(vin, { selectedId: ev.carId });
      } else if (vin) {
        setVin(vin, ev.fingerprint);
      } else if (ev.carId) {
        selectGarageCar(ev.carId, ev.fingerprint);
      }
      return;
    }
    // Unmatched, tied, or moved dedicated adapter: do not write to any car
    // until the owner decides.
    // The car was asked and not recognised: it counts as another car. The
    // results of the car before are cleared, with its identity, VIN and id,
    // so the interface names no car until the owner decides. They are saved
    // with that car. The worker clears its own memory and reports it with
    // car_switched, which clears what the pages keep.
    session.set({
      ...resetCarResults(),
      identity: null,
      vin: "",
      carId: "",
      pendingIdPrompt: ev,
    });
  });

  on("fuel_source_detected", (ev) => {
    // Asked after the link was lost, it says nothing about the car.
    if (ev.carId && session.get().connected) void import("./fuelSourceState").then((m) => m.applyFuelSearch(ev.carId, ev.outcome));
  });

  on("fuel_reserve_learned", ({ carId, litres, demo }) => {
    // The demo car teaches only its own record.
    if (!demo || findCar(carId)?.vin === session.get().vin) learnFuelReserve(carId, litres);
  });

  on("freeze_frames", ({ frames }) => session.set({ freezeFrames: frames }));

  on("identity", ({ vin, calibration, ecuName }) => {
    setVin(vin);
    session.set({ calibration, ecuName });
  });

  on("monitor_results", ({ rows }) => {
    session.set({ monitors: rows });
    const carId = settledCarId();
    if (carId) addLimits(carId, rows);
  });
  // A scan of another bus (MS-CAN, SW-CAN of an OBDLink) keeps the units
  // found on the others for the X-ray view.
  on("uds_scan_started", ({ bus, leftOut }) =>
    session.set((s) => {
      const scanned = scanBus({ bus });
      const kept = [...s.udsOtherBuses, ...s.udsEcus].filter((e) => scanBus(e) !== scanned);
      return { udsEcus: [], udsOtherBuses: kept, udsLeftOut: leftOut ?? [] };
    }),
  );
  on("uds_ecu_result", ({ row }) =>
    session.set((s) => {
      const list = s.udsEcus.filter((e) => !(e.request === row.request && e.response === row.response && scanBus(e) === scanBus(row)));
      return { udsEcus: [...list, row] };
    }),
  );
  // The K-line pages: a scan starts its own list over, not the other one.
  const lineUnit = (unit: LineUnit) =>
    session.set((s) => ({
      lineUnits: [...s.lineUnits.filter((u) => !(u.port === unit.port && u.address === unit.address)), unit],
    }));
  const forgetLine = (bmw: boolean) => session.set((s) => ({ lineUnits: s.lineUnits.filter((u) => (u.way === "bmw") !== bmw) }));
  let overAdapter = false;
  on("scan_started", ({ adapter }) => {
    overAdapter = adapter === true;
    forgetLine(false);
  });
  on("scan_ecu_result", ({ row }) => {
    if (!row.present || !row.way) return;
    const port = overAdapter ? session.get().port : row.way === "tp20" ? "can" : kklOnlyReads ? "kkl-phone" : "kkl";
    lineUnit({ way: row.way, address: row.address, engine: row.address === 1, name: row.name, port });
  });
  on("bmw_scan_started", () => forgetLine(true));
  on("bmw_unit", ({ row }) => lineUnit({ way: "bmw", address: row.address, engine: false, name: row.name, port: "kdcan" }));
  on("unit_vin", (told) => void import("./unitVin").then((m) => m.takeUnitVin(told)));
  on("uds_left_out_result", ({ request }) =>
    session.set((s) => ({ udsLeftOut: s.udsLeftOut.filter((u) => u.request !== request) })),
  );
  const offered = (car: number[], standIns: number[]) => (car.length > 0 ? [...new Set([...car, ...standIns])] : car);
  for (const event of ["supported_pids", "car_pids"] as const) {
    on(event, ({ pids }) => session.set((s) => ({ carPids: pids, supportedPids: offered(pids, s.standIns) })));
  }
  on("stand_ins", ({ pids }) => session.set((s) => ({ standIns: pids, supportedPids: offered(s.carPids, pids) })));

  on("live_values", ({ rows }) => {
    for (const row of rows) {
      live.set(row.pid, row);
      liveFrames.mark(row.pid);
    }
    if (!rows.some((row) => row.pid === 0xa6 && !row.text)) return;
    // The odometer often arrives after the faults: store it with the check
    // of this session (it replaces the one from a minute ago).
    const carId = activeCarId();
    const car = carId ? findCar(carId) : undefined;
    const checks = car ? carValue("Checks", car) : undefined;
  const last = checks?.[checks.length - 1];
    if (last && last.odometerKm < 0 && Date.now() - new Date(last.when).getTime() < 15 * 60 * 1000) recordCheck();
  });

  on("kkl_message", ({ message }) => appendLog(message));
  on("kkl_unit", ({ name }) => session.set({ kklUnit: name }));
  on("kkl_sources", ({ sources }) => session.set({ kklSources: Object.fromEntries(sources.map(({ pid, ...source }) => [pid, source])) }));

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
    else if (path) toast(tn(MW, "Aufzeichnung gespeichert: %1 (%n {Anfrage|Anfragen})", exchanges, path), "success");
  });

  on("health_result", ({ row }) => {
    if (row.score < 0) {
      // Nothing was read: the start page keeps what it knows.
      toast(row.summary, "warning");
      return;
    }
    session.set({ healthFindings: row.findings });
    const carId = settledCarId();
    if (carId && row.usual) addUsual(carId, row.usual);
    fullCheck = { carId: activeCarId(), score: row.score, codes: codesNow(), at: Date.now() };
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
