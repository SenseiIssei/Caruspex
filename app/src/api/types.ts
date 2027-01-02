// Data the backend hands to the interface. Each type mirrors a struct of the
// backend (app/src-tauri/src: worker, settings, garage, report; ported from
// the Qt version) or of the crates they use. Field names follow the Rust
// names in camelCase; the backend serialises with
// #[serde(rename_all = "camelCase")]. Texts arrive in the active language.

// --- Session.h ----------------------------------------------------------------

export interface FaultRow {
  code: string;
  // Display text of the kind ("gespeichert", "sporadisch", "permanent").
  kind: string;
  text: string;
  throttleRelated: boolean;
  // Confirmed (stored) fault, as opposed to pending or permanent.
  stored: boolean;
  // A permanent code (service 0A): only the car itself clears it.
  permanent: boolean;
  // Which control unit reported it, e.g. "Motor (7E8)". Empty on the K-line.
  ecu: string;
  // Only from cars with OBD over UDS: "P2002-64" and what the last two digits
  // mean, and the fault class of WWH-OBD ("B1") with a sentence. Older VAG
  // units fill only fullCode ("01542-008").
  fullCode?: string;
  failureText?: string;
  emissionClass?: string;
  emissionText?: string;
  // The unit from the scan that reported it (lib/unitFaults.ts).
  unit?: FaultUnit;
}

// SAE J1939 (trucks): one control unit with the lamps of its DM1 and the
// number of active (DM1) and previously active (DM2) faults.
export interface J1939UnitRow {
  address: number;
  label: string;
  mil: boolean;
  redStop: boolean;
  amberWarning: boolean;
  protect: boolean;
  active: number;
  previous: number;
}

// Identification of one J1939 control unit (PGN 65259 and 65242).
export interface J1939IdRow {
  address: number;
  label: string;
  make: string;
  model: string;
  serial: string;
  unit: string;
  software: string[];
}

// One broadcast value of a truck. state "error": the unit reports its own
// measurement as faulty (value is then 0).
export interface J1939ValueRow {
  key: number;
  spn: number;
  name: string;
  about: string;
  unit: string;
  value: number;
  state: "value" | "error";
  source: number;
  sourceName: string;
  min: number;
  max: number;
  time: number;
}

export interface LiveRow {
  // The live key: pid | (sub << 8). Equals the PID for single values.
  pid: number;
  name: string;
  unit: string;
  // Set for status values ("geschlossener Regelkreis").
  text: string;
  value: number;
  warn: boolean;
  // Seconds since the program started, taken right after the reply.
  time: number;
  // Sensible scale for charts and gauges, 0/0 when the table has none.
  displayMin: number;
  displayMax: number;
  // Read with the control unit in the extended diagnostic session.
  session?: boolean;
  // Why the value is missing (its text then says "unavailable" or "no value").
  reason?: string;
  // The row is the end of an override chain.
  chained?: boolean;
}

export interface FreezeFrameRow {
  frame: number;
  dtc: string;
  // See FaultRow.
  fullCode?: string;
  ecu: string;
  values: LiveRow[];
}

export interface UdsDtcRow {
  code: string;
  // "B1234-13", missing without a failure type.
  fullCode?: string;
  failureText: string;
  text: string;
  testFailed: boolean;
  pending: boolean;
  confirmed: boolean;
  warningLamp: boolean;
}

// EcuKind of core/Uds.h.
export type EcuKind = number;

// The keys of caruspex_protocols::functions: how a unit is spoken to.
export type FunctionWay = "obd" | "uds" | "tp20" | "kwp1281" | "kwp2000" | "bmw" | "j1939";

// A control unit as far as that table has to know it.
export interface FunctionUnit {
  way: FunctionWay;
  // The address of a VW, Audi, Seat or Skoda, null for all others.
  address: number | null;
  engine: boolean;
  // EcuKind of a unit from the scan over UDS.
  kind?: number;
}

// What one function of a unit is like through the adapter that was named.
export interface FunctionRow {
  function: "identify" | "faults" | "clear" | "measure" | "basic" | "output";
  state: "now" | "not-yet" | "other-adapter";
  why:
    | ""
    | "single-bytes"
    | "needs-kkl"
    | "needs-adapter"
    | "no-obd"
    | "obdlink-reads"
    | "tp20-reads"
    | "phone-reads"
    | "bmw-cable"
    | "engine-values-only"
    | "values-unknown"
    | "no-safe-way";
  // The real cars it was done on (data/tested.json); empty: simulated only.
  confirmed: { car: string; adapter: string }[];
}

export interface ExpectedUnit extends FunctionUnit {
  // "" when it stands for all others.
  name: string;
  functions: FunctionRow[];
}

export interface UdsEcuRow {
  request: number;
  response: number;
  extended29: boolean;
  kind: EcuKind;
  name: string;
  present: boolean;
  dtcsRead: boolean;
  partNumber: string;
  softwareVersion: string;
  hardwareVersion: string;
  systemName: string;
  serial: string;
  dtcs: UdsDtcRow[];
  note: string;
  // The CAN the unit answered on: "hs" (the CAN of the OBD socket), "ms"
  // (Ford MS-CAN), "sw" (GM single wire CAN), and for older VW, Audi, Seat
  // and Skoda "tp20" or "kline"; absent from older answers.
  bus?: string;
  // What it answered in; "" when it was only heard.
  way?: FunctionWay | "";
  // The rate the unit talks at on the K-line.
  baud?: number;
}

// A control unit an earlier search found in this car.
export interface KnownUnit {
  request: number;
  response: number;
  bus: string;
  baud: number;
}

// A control unit a scan did not ask because asking it can set off the alarm
// of this car (the alarm column in data/ecus).
export interface LeftOutRow {
  request: number;
  response: number;
  kind: EcuKind;
  name: string;
}

export interface CustomRow {
  key: number;
  name: string;
  shortName: string;
  unit: string;
  // Empty for imported values.
  pack: string;
  source: string;
  request: string;
  header: string;
  // The English short name, the same in every language; the EV page finds
  // its values ("SOH", "Batt V") by it. Falls back to shortName when absent.
  shortNameEn?: string;
  // Asks a control unit that can set off the alarm of this car: never read
  // unless the user picks it.
  alarm?: boolean;
  // An OBDb value that one of the built-in packs for this car has as well.
  twin?: boolean;
  // The scale the file gives an imported value.
  range?: readonly [number, number];
  // The value gives a text, known from its definition before any live reading.
  isText?: boolean;
  // Its equation goes on from reading to reading: a total, a mean.
  overTime?: boolean;
  // References in its equation that fit several different values.
  unclear?: readonly { reference: string; used: string; others: readonly string[] }[];
}

// analysis::Level: 0 good, 1 info, 2 warning, 3 critical.
export type Level = 0 | 1 | 2 | 3;

export interface HealthFindingRow {
  // The stable rule id of the health check, e.g. "fuel_trim_bank1".
  id: string;
  level: Level;
  area: string;
  title: string;
  explanation: string;
  advice: string;
}

export interface MonitorGuideRow {
  name: string;
  complete: boolean;
  explanation: string;
  drivePattern: string;
  typicalTime: string;
  coldStart: boolean;
}

export interface AdapterCheckRow {
  command: string;
  // The ELM version that introduced the command.
  version: string;
  supported: boolean;
  purpose: string;
}

export interface AdapterRow {
  reachable: boolean;
  version: string;
  description: string;
  isStn: boolean;
  stnId: string;
  voltage: number;
  hasVoltage: boolean;
  roundTripMs: number;
  roundTripWithHintMs: number;
  behavesLike: string;
  acceptsUnknown: boolean;
  verdict: string;
  facts: string[];
  speedTips: string[];
  checks: AdapterCheckRow[];
}

export interface HealthRow {
  // -1 when not a single check could be made, the grade as well.
  score: number;
  // analysis::TrafficLight: 0 green, 1 yellow, 2 red.
  grade: -1 | 0 | 1 | 2;
  summary: string;
  findings: HealthFindingRow[];
  // "title: reason"
  notChecked: string[];
  monitors: MonitorGuideRow[];
  checksRun: number;
  diesel: boolean;
  // Empty unless the engine was warm and idling.
  usual?: UsualRow[];
  // The check ran on a truck over SAE J1939 (analysis::truck_health).
  truck?: boolean;
  // 12 or 24 on a truck, from its battery voltage; 0 if unknown.
  systemVolts?: number;
}

// The used car check (analysis::used_car through Worker::runUsedCarCheck).
export type UsedCarSection = "identity" | "units" | "mileage" | "usage" | "clearing" | "readiness" | "faults" | "health" | "battery";

// The key numbers of a used truck check (analysis::truck_used). -1 where the
// truck said nothing.
export interface TruckUsedFacts {
  engineHours: number;
  // Share of the engine hours at idle, %.
  idleShare: number;
  // km per engine hour.
  averageSpeed: number;
  // l/100 km over the whole life.
  fuelPer100km: number;
  activeFaults: number;
  previousFaults: number;
  // How many units keep a VIN, and whether they all agree.
  vinSources: number;
  vinsAgree: boolean;
  units: number;
}

export interface UsedCarItemRow {
  // Stable rule id, e.g. "mileage_mismatch".
  id: string;
  section: UsedCarSection;
  level: Level;
  title: string;
  explanation: string;
  // What to ask the seller, empty if nothing.
  ask: string;
}

export interface UsedCarMileageRow {
  source: string;
  km: number;
}

// What the car has counted since it was new. Numbers are -1 where the car
// said nothing.
export interface LifetimeRow {
  // Whether the layout of distance and fuel was seen on enough cars.
  confirmed: boolean;
  distanceKm: number;
  fuelLitres: number;
  // l/100 km.
  consumption: number;
  // At most 50 hours of driving, or since the faults were cleared.
  recentDistanceKm: number;
  recentConsumption: number;
  engineHours: number;
  // km per hour with the engine running.
  averageSpeed: number;
}

// Numbers are -1 where the car said nothing.
export interface UsedCarRow {
  // 0 green, 1 yellow, 2 red.
  // -1 when nothing about the state of the car could be read.
  light: -1 | 0 | 1 | 2;
  headline: string;
  summary: string;
  vin: string;
  papersVin: string;
  vehicle: string;
  modelYear: number;
  // Engine (PID A6) first, then the other control units.
  mileage: UsedCarMileageRow[];
  lifetime?: LifetimeRow | null;
  distanceSinceClearKm: number;
  minutesSinceClear: number;
  warmUps: number;
  readinessComplete: number;
  readinessTotal: number;
  storedFaults: number;
  pendingFaults: number;
  permanentFaults: number;
  healthScore: number;
  electric: boolean;
  batteryPack: string;
  batterySoh: number;
  batterySoc: number;
  // In the order of the sections.
  items: UsedCarItemRow[];
  // The most serious first.
  questions: string[];
  // "title: reason"
  notChecked: string[];
  // Set when the check ran on a truck.
  truck?: TruckUsedFacts | null;
}

export interface EcuScanRow {
  address: number;
  // What it answered in; "" when it did not.
  way?: FunctionWay | "";
  name: string;
  present: boolean;
  identification: string;
  faults: FaultRow[];
  // False: the unit did not hand out its fault memory. No entries then does
  // not mean no faults.
  faultsRead: boolean;
  note: string;
}

// BMW E series on the K-line (worker/bmw.rs).
export interface BmwFaultRow {
  // "0x2A" (DS2) or "0x2A82" (KWP2000); BMW has no public text table.
  code: string;
  // Present right now; null when the unit does not say (DS2).
  present: boolean | null;
  // The other bytes of the entry as hex.
  detail: string;
  text: string;
}

export interface BmwUnitRow {
  address: number;
  // EcuKind.
  kind: number;
  // "ds2", "kwp2000", "bmw-fast": what clear_bmw_unit gets back.
  protocol: string;
  protocolLabel: string;
  name: string;
  identification: string;
  faultsRead: boolean;
  faults: BmwFaultRow[];
  note: string;
}

export interface MonitorRow {
  // Component and test number ("21:80"), the same in every reading.
  id: string;
  name: string;
  component: string;
  value: number;
  minimum: number;
  maximum: number;
  unit: string;
  hasMinimum: boolean;
  hasMaximum: boolean;
  passed: boolean;
}

export interface OxygenRow {
  name: string;
  sensor: number;
  value: number;
  unit: string;
}

// One readiness monitor on the current drive (PID 41), named like its
// StatusRow entry.
export interface CycleMonitorRow {
  name: string;
  enabled: boolean;
  complete: boolean;
}

// What goes with the readiness: this drive (empty when the car does not tell)
// and how to finish the open monitors, with the general conditions and the
// maker note (both empty when nothing is open).
export interface ReadinessDetail {
  cycle: CycleMonitorRow[];
  guides: MonitorGuideRow[];
  basics: string;
  note: string;
}

export interface StatusRow {
  valid: boolean;
  mil: boolean;
  faultCount: number;
  monitorNames: string[];
  monitorReady: boolean[];
  // The engine tells that it ignites by compression.
  diesel?: boolean;
}

// What the car counted since the clearing and the self tests that judge the
// cleared codes; null where the car does not say.
export interface RepairCheckRow {
  distanceKm: number | null;
  warmUps: number | null;
  tests: { code: string; test: string; complete: boolean }[];
}

// --- Settings.h -----------------------------------------------------------------

export interface AppSettings {
  // Connection. 0 means: try the usual baud rates.
  baudOverride: number;
  // Order in which the protocols are tried: "kline" suits the A2, "can" the A4 B7.
  protocolOrder: string;
  // All timeouts are multiplied by this factor (percent).
  timeoutPercent: number;
  // 0 standard (ATAT1), 1 faster on STN adapters only, 2 always ATAT2.
  adaptiveTiming: number;
  lastPort: string;
  autoConnect: boolean;
  // Live values. Zero means: as fast as possible.
  pollIntervalMs: number;
  chartWindowSeconds: number;
  // Manufacturer values that need the extended diagnostic session may switch
  // the engine control unit into it while they are read (pro mode only).
  extendedSessionValues: boolean;
  // Ask for new fault codes every 30 seconds while values are read.
  watchFaults: boolean;
  // The driving mode reads new warnings aloud.
  speakWarnings: boolean;
  // Android: a foreground service keeps the app running while it is not on
  // the screen and calibration collection or the trip computer needs it.
  keepRunningInBackground: boolean;
  // Clearing.
  clearAttempts: number;
  confirmClear: boolean;
  // K-Line.
  basicSettingIntervalMs: number;
  kklEcuAddress: number;
  // Log.
  logRaw: boolean;
  logToFile: boolean;
  logPath: string;
  // Window.
  rememberGeometry: boolean;
  checkUpdates: boolean;
  // The question whether to look for updates was answered; until then no
  // request goes to GitHub.
  updateChoiceMade: boolean;
  // Installs a newer version found at start without asking first.
  autoInstallUpdates: boolean;
  // Sends a report by itself when something fails; and whether that was
  // offered, after the first sent report.
  autoReport: boolean;
  autoReportAsked: boolean;
  // "auto" or a language code.
  language: string;
  // "auto" goes by the region, otherwise "metric", "us" or "uk".
  units: string;
  // "auto" or an ISO code such as "USD".
  currency: string;
  // "auto", "dark" or "light".
  appearance: string;
  // Profi mode shows every page, beginners the everyday ones. New installs
  // start as beginners, settings from before the switch as Profi.
  proMode: boolean;
  // The first-start assistant was shown (finished or skipped).
  setupDone: boolean;
  // What may be written to a car, unlocked one by one; empty at first.
  unlockedWrites: string[];
  // Stronger colours and borders.
  highContrast: boolean;
  // Size of everything on screen in percent, 100 is normal (80 to 160).
  fontScale: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  baudOverride: 0,
  protocolOrder: "kline",
  timeoutPercent: 100,
  adaptiveTiming: 0,
  lastPort: "",
  autoConnect: false,
  pollIntervalMs: 20,
  chartWindowSeconds: 60,
  extendedSessionValues: true,
  watchFaults: false,
  speakWarnings: true,
  keepRunningInBackground: true,
  clearAttempts: 5,
  confirmClear: true,
  basicSettingIntervalMs: 180,
  kklEcuAddress: 0x01,
  logRaw: true,
  logToFile: false,
  logPath: "",
  rememberGeometry: true,
  checkUpdates: true,
  updateChoiceMade: false,
  autoInstallUpdates: false,
  autoReport: false,
  autoReportAsked: false,
  language: "auto",
  units: "auto",
  currency: "auto",
  appearance: "auto",
  proMode: false,
  setupDone: false,
  unlockedWrites: [],
  highContrast: false,
  fontScale: 100,
};

// --- Writing to the car (worker/writes.rs) --------------------------------------
export interface ServiceValue {
  km: number;
  days: number;
}

export type WriteStateKey = "writing" | "done" | "not-written" | "different" | "unknown" | "put-back";

export interface CarWriteRecord {
  id: number; // seconds since 1970
  operation: string;
  before: ServiceValue;
  target: ServiceValue;
  // What was read afterwards.
  after: ServiceValue | null;
  newFaults: string[];
  state: WriteStateKey;
  // The write this one took back.
  undoes: number | null;
}

export interface CarWrites {
  // The demo car is connected; on a real car nothing is written.
  available: boolean;
  engineOff: boolean;
  checks: { kind: "car" | "unit" | "adapter" | "engine" | "standing" | "battery" | "link"; ok: boolean; text: string }[];
  preview: { number: number; operation: string; before: ServiceValue; target: ServiceValue; undoes: number | null; seconds: number } | null;
  message: string;
  records: CarWriteRecord[];
  // Saved writes that could not be read.
  damaged: number;
}

// --- Garage.h -------------------------------------------------------------------
// Dates travel as ISO 8601 strings: date-times as "2026-11-10T21:04:00",
// plain dates as "2026-11-10", empty for "not set".

export interface GarageCheck {
  when: string;
  score: number;
  mil: boolean;
  openMonitors: number;
  odometerKm: number;
  codes: string[];
  texts: string[];
}

export interface GarageTrip {
  start: string;
  end: string;
  distanceKm: number;
  fuelLitres: number;
  averageL100: number;
  cost: number;
  co2Kg: number;
  maxSpeedKmh: number;
  ecoScore: number;
}

export interface GarageFuel {
  date: string;
  odometerKm: number;
  litres: number;
  pricePerLitre: number;
  full: boolean;
}

export interface GarageService {
  id: string;
  title: string;
  intervalKm: number;
  intervalMonths: number;
  lastDate: string;
  lastKm: number;
  note: string;
}

// A finished scan of all control units, as far as a comparison needs it.
export interface GarageScanUnit {
  // Request and answer id, plus the bus when it is not the usual one.
  id: string;
  name: string;
  partNumber: string;
  software: string;
  // The fault memory could be read.
  read: boolean;
  // Active, confirmed or pending codes with their texts.
  codes: string[];
  texts: string[];
  // Codes only the history of the unit still knows; absent without any.
  old?: string[];
  // The rate it talks at on the K-line, so the next search wakes it right
  // the first time.
  baud?: number;
}

export interface GarageScan {
  when: string;
  units: GarageScanUnit[];
}

// The component tests (mode 06) over the stored readings: the limits of each
// test and one value per time, null where it had no result.
export interface GarageLimitTest {
  id: string;
  component: string;
  name: string;
  unit: string;
  min?: number;
  max?: number;
  values: (number | null)[];
}

export interface GarageLimits {
  times: string[];
  tests: GarageLimitTest[];
}

// One value of a warm engine at idle, the middle of a health check.
export interface UsualRow {
  pid: number;
  name: string;
  unit: string;
  value: number;
}

// Those values of one check, by PID (state/usualValues.ts).
export interface GarageUsual {
  when: string;
  values: Record<string, number>;
}

export interface GarageBoardTile {
  value: string;
  form: string;
  size: string;
}

export interface GarageBoard {
  name: string;
  tiles: GarageBoardTile[];
}

// state/ownValues.ts: which of the imported and pack values are off, which are
// read along with every measurement, and which stand in for a standard PID.
export interface GarageLocalHelper {
  name: string;
  equation: string;
  keepState?: boolean;
}

export interface GarageChainStage {
  id: string;
  owner: string;
  formula?: string;
  helpers?: GarageLocalHelper[];
  source?: string;
  factor: number;
  offset: number;
  enabled: boolean;
  keepState?: boolean;
  // The original choice of a stand-in saved as this stage.
  standInMode?: "always" | "missing";
}

export interface GarageOwnValues {
  off: string[];
  along: string[];
  // Ordered override chains per target key (e.g. "pid:012F", "spn:185").
  chains?: Record<string, GarageChainStage[]>;
  // What they hold over time goes on at the next measurement.
  keep?: string[];
  // Collect fuel and distance data in the background for this car.
  collectFuelData?: boolean;
  // The shared fuel and distance integrator is switched off for this car.
  integratorOff?: boolean;
}

// The codes of the last clearing. back: when a code came back, absent while
// it has not.
export interface GarageCleared {
  when: string;
  codes: { code: string; text: string; back?: string }[];
}

// What a fault was in the end, as the owner answered. part: an id of
// RepairParts. holds: the car's own tests found nothing afterwards. back:
// when the code came back all the same. shared: the answer was passed on.
export interface GarageRepair {
  when: string;
  code: string;
  part: string;
  note?: string;
  brand?: string;
  model?: string;
  year?: number;
  holds?: boolean;
  back?: string;
  shared?: boolean;
}

// All parts to choose from, the ids the known causes of a code speak of, and
// what it was on other cars; null while too few told.
export interface RepairParts {
  parts: { id: string; name: string }[];
  likely: string[];
  shared: { cars: number; sameBrand: boolean; parts: { id: string; cars: number }[] } | null;
}

export interface AdapterKey {
  kind: string;
  device: string;
}

export interface GarageSnapshotCar {
  id: string;
  vin: string;
  vinSource?: string;
  name: string;
  fingerprint?: CarFingerprint;
  dedicatedAdapters?: AdapterKey[];
}

export interface VehicleIdentifiedEvent {
  outcome: "selected" | "chooseNewOrLink" | "chooseAmong" | "confirmMovedAdapter";
  carId: string;
  vin: string;
  fingerprint: CarFingerprint;
  candidates: string[];
  adapterMismatch: boolean;
  adapter?: AdapterKey | null;
}

export interface CarFingerprint {
  vinSource?: string;
  ecuSerial?: string;
  calid?: string;
  cvn?: string;
  partNumber?: string;
  softwareVersion?: string;
  hardwareVersion?: string;
  pidBitmaps?: string[];
  ecuAddresses?: string[];
  supportedMonitors?: string[];
  compressionIgnition?: boolean;
  o2Layout?: string;
  protocol?: string;
  obdStandard?: number;
  fuelType?: number;
  ecuName?: string;
}

export type LookupTableEntry =
  | [number, number][]
  | { points: [number, number][]; interp?: "linear" | "step" };

export interface GarageCar {
  // Stable key of the car: equal to `vin` for VIN cars, or a generated UUID
  // for cars without a VIN.
  id?: string;
  vin: string;
  // Where vin came from: "obd" or an OBD source when the car reported it,
  // "manual" when the owner typed it. A manual VIN is not used to recognise the car.
  vinSource?: string;
  // The control unit that told this VIN because the engine tells none. It can
  // come from another car, so such a VIN counts like a typed one ("manual").
  vinUnit?: string;
  name: string;
  description: string;
  bodyStyle: number;
  note: string;
  firstSeen: string;
  lastSeen: string;
  checks: GarageCheck[];
  trips: GarageTrip[];
  fuel: GarageFuel[];
  services: GarageService[];
  // The last scans of all control units, oldest first; absent without any.
  scans?: GarageScan[];
  // The component tests of the last readings; absent without any.
  limits?: GarageLimits;
  // Warm idle values of the first and the last health checks, oldest first;
  // absent without any.
  usual?: GarageUsual[];
  // The last clearing of the fault memory; absent without one.
  cleared?: GarageCleared;
  // What faults were in the end, oldest first; absent without an answer.
  repairs?: GarageRepair[];
  // The model the owner picked where the VIN fits several ("brand|model|
  // generation"); absent without a choice.
  model?: string;
  // The owner's 3D model for the X-ray view (path of a .glb or .gltf) and
  // whether it had to be turned around; absent without one.
  xrayModel?: string;
  xrayModelTurned?: boolean;
  // The owner's own boards of live values (state/boards.ts); absent without any.
  boards?: GarageBoard[];
  // What the owner set for imported and pack values; absent without any.
  ownValues?: GarageOwnValues;
  // The last way the connection to this car worked; the next connect
  // tries it first.
  connection?: ConnectRoute;
  // Observed identification signals for recognising cars without a VIN.
  fingerprint?: CarFingerprint;
  // Named tables of points [x, y] of this car, looked up by an equation
  // with INTERP(expr:'name'); absent without any.
  lookupTables?: Record<string, LookupTableEntry>;
  // Adapters bound as Dedicated ("stays in this vehicle") to this car.
  dedicatedAdapters?: AdapterKey[];
  // The fuel tank size in litres; absent while the owner left it undefined.
  tankLitres?: number;
  // Where tankLitres came from: entered by the owner, or estimated from
  // litres and percentage readings; absent without a tank size.
  tankSizeSource?: "user" | "derived";
  // The level in percent at which the fuel sender of the only tank reaches its
  // end; absent means 0.
  "fuel_empty_reading_percent:012F"?: number;
  // The shown fuel level in percent at and above which the gauge has stopped
  // rising; absent while the owner left it undefined.
  "fuel_gauge_stops_at_percent:012F"?: number;
  // The shown fuel level in percent from which the gauge is reliable; absent
  // while the owner left it undefined.
  "fuel_reliable_from_percent:012F"?: number;
  // The most fuel in litres this tank gave below empty, learned or entered;
  // absent while not known.
  "fuel_reserve_below_empty_litres:012F"?: number;
  // Fuel level source found for this car, or chosen by the owner.
  fuelSource?: GarageFuelSource;
  // Fuel of the engine for the trip computer and the statistics: 1 petrol,
  // 2 diesel; absent while not known for this car.
  engineFuel?: 1 | 2;
  // Engine displacement in litres; absent while not entered.
  displacementLitres?: number;
}

export interface GarageFuelSource {
  pack?: string;
  key?: number;
  name: string;
  header?: string;
  request: string;
  response?: string;
  unit: string;
  source: string;
  unconfirmed?: boolean;
  otherModels?: boolean;
  enabled: boolean;
  needsConfirmation?: boolean;
  standard?: boolean;
  reading?: number | null;
}

export type FuelSearchOutcome =
  | {
      kind: "selected";
      hit: GarageFuelSource;
      enabled: boolean;
      needsConfirmation: boolean;
    }
  | { kind: "choose"; choices: GarageFuelSource[] }
  | { kind: "offerFamily" }
  | { kind: "noneFound" }
  | { kind: "needModel" }
  | { kind: "notConnected" };

export interface FuelSourceDetectedEvent {
  carId: string;
  family: boolean;
  outcome: FuelSearchOutcome;
}

// How a connection went (rows.rs ConnectRoute). kind: "serial", "tcp",
// "ble", "can", "enet", "kkl"; "demo", "replay" and "transport" are only reported.
// device: port, "host:port", Bluetooth id, CAN spec with "@bitrate" or ENET
// host. protocol: the protocol number the adapter answered on ("6").
export interface ConnectRoute {
  kind: string;
  device: string;
  baud?: number;
  protocol?: string;
  name?: string;
  kinds?: number;
  // Only in the garage: the adapter and when it last worked.
  adapter?: string;
  when?: string;
}

// --- Report.h -------------------------------------------------------------------

export interface ReportFinding {
  severity: string;
  title: string;
  text: string;
}

export interface ReportExtras {
  // Units the scan did not ask, so the list of units is not complete.
  leftOut?: LeftOutRow[];
  score: number;
  scoreCaption: string;
  findings: ReportFinding[];
  ecus: UdsEcuRow[];
}

// --- Knowledge from the core (data/*.h) ---------------------------------------

// data/Severity.h: 0 Info, 1 Low, 2 Medium, 3 High, 4 Critical.
export type Severity = 0 | 1 | 2 | 3 | 4;
// data/DtcDatabase.h CostClass: 0 Unknown, 1 Cheap, 2 Medium, 3 Expensive.
export type CostClass = 0 | 1 | 2 | 3;

// The control unit that reported a fault, for the lookup of its code.
export interface FaultUnit {
  // EcuKind; without meaning next to vagAddress.
  kind: number;
  // The address of a unit of an older VW, Audi, Seat or Skoda.
  vagAddress?: number;
}

export interface DtcInfo {
  code: string;
  text: string;
  severity: Severity;
  // Short label of the severity in the active language ("Mittel").
  severityLabel: string;
  // DtcSystem as a number, plus its name.
  system: number;
  systemName: string;
  advice: string;
  causes: string[];
  checks: string[];
  costClass: CostClass;
  // costClassLabel() and costClassHint(), empty for Unknown.
  costLabel: string;
  costHint: string;
  manufacturerSpecific: boolean;
  known: boolean;
  // "Meaning from one source" in the active language when only one source
  // defines the meaning, empty otherwise.
  sourceNote: string;
  hasDetails: boolean;
  // The causes are those of the kind of fault, not of this very code.
  fromKind: boolean;
  throttleRelated: boolean;
  family: string;
  familyLabel: string;
}

// data/DtcLocation.h CarZone, in the order of the enum.
export enum CarZone {
  Unknown,
  Intake,
  Throttle,
  Injection,
  Ignition,
  Cylinders,
  Cooling,
  Turbo,
  Exhaust,
  FuelTank,
  Gearbox,
  Ecu,
  Electrics,
  Network,
  Wheels,
  Cabin,
}

export interface ZoneInfo {
  zone: CarZone;
  name: string;
  hint: string;
  // The part the fault speaks of, null where its description names none.
  part: FaultPart | null;
}

// A part by its id in crates/caruspex-data/src/dtc/part.rs. The numbers are
// 0 where the description has none.
export interface FaultPart {
  id: string;
  // "Ignition coil, cylinder 3", active language.
  name: string;
  cylinder: number;
  bank: number;
  sensor: number;
  corner: "" | "fl" | "fr" | "rl" | "rr" | "f" | "r" | "left" | "right" | "driver" | "passenger";
}

export interface DtcLexiconEntry {
  code: string;
  family: string;
  familyLabel: string;
  text: string;
  severity: Severity;
  system: number;
  // dtcSystemName(system) and severityLabel(severity) in the active
  // language, for the lexicon columns.
  systemName?: string;
  severityLabel?: string;
  // Same as DtcInfo.sourceNote.
  sourceNote?: string;
}

export interface BrandFamily {
  key: string;
  label: string;
  count: number;
}

// One K-line control unit of core/Kwp1281.h: the VCDS address and its name
// ("01 Motor").
export interface KklEcuInfo {
  address: number;
  name: string;
  // The driver lets the output test run there.
  outputTest: boolean;
}

// One value of the PID table (data/Pids.h PidValueSpec plus its PID).
export interface PidInfo {
  key: number;
  pid: number;
  sub: number;
  name: string;
  unit: string;
  // PidCategory as a number, plus its name in the active language.
  category: number;
  categoryName: string;
  displayMin: number;
  displayMax: number;
  warnLow: number;
  warnHigh: number;
  // True for status values that come with a text.
  isText: boolean;
  // Name of the PID as a whole (PidSpec::title), for PIDs with several
  // values; the live list shows one entry per PID under this name.
  title?: string;
}

// data/PidPacks.h: one pack of manufacturer values.
export interface PidPackInfo {
  id: string;
  title: string;
  brand: string;
  description: string;
  values: CustomRow[];
  // packCategory(): PidCategory as a number, 8 (HybridEv) for the electric
  // cars, 10 (Custom) for the demo pack. The EV page lists the first kind.
  category: number;
  // True for a pack imported from OBDb (obdb_packs); its value names are
  // OBDb's own and stay English.
  obdb?: boolean;
  // For an OBDb pack without any recorded answer of a car in its model
  // years: the note that says so, in the active language.
  unconfirmed?: string;
  // True for a pack that only listens to broadcast values; the description
  // then says why they may stay empty.
  listen?: boolean;
}

// --- core/analysis (the measure pages) -------------------------------------------

// FuelType of analysis/Common.h: 0 unknown, 1 petrol, 2 diesel.
export type FuelType = 0 | 1 | 2;

// analysis/TripComputer.h
export interface TripConfig {
  fuel: FuelType;
  // Needed for speed density only.
  displacementLitres: number;
  volumetricEfficiency: number;
  // 0 = no cost.
  fuelPricePerLitre: number;
  maxGapSeconds: number;
  liveWindowSeconds: number;
}

export interface EcoScore {
  total: number;
  smoothness: number;
  // -1 = not known.
  engineSpeed: number;
  idling: number;
  harshAccelerations: number;
  harshBrakings: number;
  explanation: string;
}

// FuelSource: 0 none, 1 fuel rate, 2 mass air flow, 3 speed density.
export interface TripSummary {
  distanceKm: number;
  fuelLitres: number;
  drivingSeconds: number;
  movingSeconds: number;
  idleSeconds: number;
  gapSeconds: number;
  averageLitresPer100Km: number;
  liveLitresPer100Km: number;
  liveLitresPerHour: number;
  idleLitresPerHour: number;
  co2GramsPerKm: number;
  co2Kg: number;
  cost: number;
  averageSpeedKmh: number;
  averageMovingSpeedKmh: number;
  maxSpeedKmh: number;
  idleShare: number;
  fuelSource: 0 | 1 | 2 | 3;
  fuelIsRough: boolean;
  fuelNote: string;
  eco: EcoScore;
}

// 0 where nothing is known yet. litresPerHour is over the time with the engine
// running.
export interface StatsSummary {
  distanceKm: number;
  fuelLitres: number;
  averageLitresPer100Km: number;
  litresPerHour: number;
}

// analysis/PerformanceTimer.h
export interface SpeedSample {
  t: number;
  kmh: number;
}

export interface TimedRun {
  found: boolean;
  seconds: number;
  startTime: number;
  endTime: number;
  distanceMeters: number;
  trapSpeedKmh: number;
  reliable: boolean;
}

export interface PerformanceReport {
  zeroTo100: TimedRun;
  eightyTo120: TimedRun;
  zeroTo60mph: TimedRun;
  quarterMile: TimedRun;
  brake100To0: TimedRun;
  sampleRateHz: number;
  accuracySeconds: number;
  samplesUsed: number;
  samplesDropped: number;
  accuracyHint: string;
}

// analysis/BatteryTest.h. BatteryType: 0 unknown, 1 flooded, 2 EFB, 3 AGM.
export type BatteryType = 0 | 1 | 2 | 3;

export interface VoltageSample {
  t: number;
  volts: number;
}

// The optionals of the C++ struct are null when not measured.
export interface BatteryInput {
  type: BatteryType;
  startStop: boolean;
  restingVolts: number | null;
  minutesSinceEngineOff: number | null;
  cranking: VoltageSample[];
  crankingMinimumVolts: number | null;
  idleVolts: number | null;
  loadedVolts: number | null;
  ambientCelsius: number | null;
}

export interface BatteryStepResult {
  // "resting", "cranking", "charging_idle", "charging_load"
  id: string;
  level: Level;
  volts: number;
  title: string;
  explanation: string;
  advice: string;
}

export interface BatteryReport {
  overall: Level;
  stateOfChargePercent: number | null;
  steps: BatteryStepResult[];
  missingSteps: string[];
  summary: string;
  crankingSampleRateHz: number;
}

// batteryTestSteps(): the instruction of each step, in order.
export interface BatteryStepInfo {
  id: string;
  instruction: string;
}

// data/VehicleCatalog.h, flattened for the interface.
export enum BodyType {
  Hatchback,
  Sedan,
  Estate,
  Suv,
  Van,
  Coupe,
  Convertible,
  Pickup,
  Mpv,
  Microcar,
  Roadster,
  Motorcycle,
  // Trucks and buses: diagnosis over SAE J1939.
  Truck,
}

export interface VehicleGenerationInfo {
  // Stable index into the catalog, for passing a generation back.
  id: number;
  brand: string;
  // The brand to look codes and control units up with, empty when another
  // maker builds the car.
  codeBrand: string;
  model: string;
  generation: string;
  yearFrom: number;
  yearTo: number;
  body: BodyType;
  bodyName: string;
  powertrains: number;
  powertrainText: string;
  displayName: string;
  // The other name a search asked for ("Tourneo"), "" or left out for none.
  askedName?: string;
  yearsText: string;
  protocolOrder: string;
  // Up to this year the car must never be asked over CAN, 0 = no limit.
  noCanUntil: number;
  note: string;
  usMarket: boolean;
}

// PT_* flags of data/VehicleCatalog.h (VehicleGenerationInfo.powertrains).
export const Powertrain = {
  Petrol: 1 << 0,
  Diesel: 1 << 1,
  Hybrid: 1 << 2,
  PlugIn: 1 << 3,
  Electric: 1 << 4,
  Gas: 1 << 5,
} as const;

// vehicles::anatomy, in the order of the enums.
export enum EngineLayout {
  None,
  FrontTransverse,
  FrontLongitudinal,
  Mid,
  Rear,
}

export enum DrivenAxles {
  Front,
  Rear,
  All,
}

export enum TractionBattery {
  None,
  Hybrid,
  PlugIn,
  Floor,
}

// The shape of one body of a generation (data/shapes/): only the values its
// row sets, by their names there ("cowl", "headlight.width"); yes and no are
// words. What they mean stands at ShapeSpec in src/xray/shape.ts.
export interface BodyShape {
  body: BodyType;
  values: Record<string, number | string>;
}

// Shape of a car for the X-ray view: outer dimensions in millimetres and
// where engine, motors and batteries sit.
export interface VehicleAnatomy {
  // The catalog generation (brand and model also for the demo car; generation
  // is empty without a catalog entry) and the year shown.
  brand: string;
  model: string;
  generation: string;
  year: number;
  lengthMm: number;
  widthMm: number;
  heightMm: number;
  wheelbaseMm: number;
  trackMm: number;
  wheelMm: number;
  // True when length or wheelbase come from Wikidata (CC0).
  measured: boolean;
  dimensionSource: "wikidata" | "manufacturer" | "register" | "estimate" | "typical";
  // The maker's document the values come from (name and year) or the register
  // that filled in values, "" without.
  dimensionDocument: string;
  // Bits of the real values: 1 length, 2 width, 4 height, 8 wheelbase, 16 track.
  measuredFields: number;
  // The Wikidata item ("Q62362"), "" without.
  wikidataId: string;
  // Empty weight from Wikidata, 0 without.
  massKg: number;
  // The name of every body type (BodyType order), for the body variants.
  bodyNames: string[];
  dimensionsText: string;
  powertrain: number;
  powertrainChoices: { flag: number; name: string }[];
  engine: EngineLayout;
  engineName: string;
  driven: DrivenAxles;
  drivenName: string;
  frontMotor: boolean;
  rearMotor: boolean;
  battery: TractionBattery;
  fuelTank: boolean;
  reason: string;
  // Where the diagnostic socket sits: SocketLocation and SocketSpot (see
  // VehicleDiagnosisInfo), 0 when not known.
  socketLocation: number;
  socketSpot: number;
  // The body of the generation first, then its variants; empty without a row.
  shapes: BodyShape[];
}

// One recall of the Dutch (RDW) or the US (NHTSA) authority that concerns
// cars of a generation (caruspex_vehicles::recalls).
export interface VehicleRecall {
  // "nl", "us"
  country: string;
  countryName: string;
  // Language of the official text: "nl", "en".
  language: string;
  number: string;
  // Day the authority was told, "2025-06-20", "" if not known.
  date: string;
  // The parts concerned and what can happen, translated.
  part: string;
  risk: string;
  doNotDrive: boolean;
  parkOutside: boolean;
  // Built from and to.
  yearFrom: number;
  yearTo: number;
  // The official page, and the official text, shortened.
  url: string;
  text: string;
}

export interface VehicleRecalls {
  // Day the data was fetched, "2026-12-23".
  day: string;
  // Country whose recalls speak for the car's own market.
  market: string;
  // Those of the own market first, in each part the urgent ones first, then the newest.
  recalls: VehicleRecall[];
}

// How often a kind of defect was found at the British roadworthiness test, in
// percent of the tests (caruspex_vehicles::defects).
export interface DefectRow {
  // Translated.
  name: string;
  share: number;
  // The same for all cars of that age or mileage.
  average: number;
  // Clearly more often than at other cars, by more than chance.
  moreOften: boolean;
}

export interface DefectBand {
  // Thousands of kilometres instead of years.
  mileage: boolean;
  from: number;
  // First value above the band, null when it is open.
  end: number | null;
  tests: number;
  // Did not pass at the first go, percent.
  failed: number;
  failedAverage: number;
  // Those found more often than at other cars first.
  defects: DefectRow[];
}

export interface VehicleDefects {
  // Year of the tests, "2024".
  year: string;
  // Age bands, then mileage bands; only those with enough tests.
  bands: DefectBand[];
}

// What diagnosis is possible for a generation in a given year.
export interface VehicleDiagnosisInfo {
  generation: VehicleGenerationInfo;
  year: number;
  // ObdSupport: 0 None, 1 Manufacturer, 2 Kkl, 3 Partial, 4 Full.
  support: number;
  supportName: string;
  connector: number;
  connectorName: string;
  locationText: string;
  // SocketLocation for the sketch: 0 unknown, 1 under the dash on the
  // driver side, 2 under the steering column, 3 footwell cover, 4 fuse box,
  // 5 centre console, 6 behind the ashtray, 7 passenger side, 8 engine bay,
  // 9 rear console, 10 under the seat (motorcycles).
  location: number;
  // SocketSpot of data/obd_sockets.csv, finer than location: 0 not known,
  // 1 left of the steering column, 2 right of it, 3 above the pedals, 4 below
  // the column, 5 footwell side panel, 6 behind the fuse box lid, 7 console
  // in front of the gear lever, 8 side of the console, 9 passenger side,
  // 10 rear console, 11 engine bay, 12 under the seat.
  spot: number;
  // A flap or cover hides the socket.
  spotCover: boolean;
  motorcycle: boolean;
  // Motorcycles: the steps of the connect help (cable, kill switch, Euro 5).
  connectSteps: string[];
  // Engine codes from Wikipedia (data/engines), null without them.
  engineCodes: { petrol: string[]; diesel: string[]; source: string } | null;
  diagnosisText: string;
  kklPossible: boolean;
  // An E-series BMW on the K-line (DS2, KWP2000): the BMW page.
  bmwKlinePossible: boolean;
  protocolOrder: string;
}

export interface VinInfo {
  valid: boolean;
  vin: string;
  wmi: string;
  manufacturer: string;
  brand: string;
  brandCandidates: string[];
  // The brand to look codes up with: also set when several brands of one
  // family share the maker code (VF1: Renault, Dacia, Alpine).
  codeBrand: string;
  country: string;
  region: string;
  northAmerica: boolean;
  modelYears: number[];
  modelYear: number;
  modelYearCertain: boolean;
  yearCode: string;
  checkDigitApplies: boolean;
  checkDigitOk: boolean;
  checkDigit: string;
  expectedCheckDigit: string;
  plant: string;
  serial: string;
  modelCode: string;
  problems: string[];
  notes: string[];
}

export interface CatalogMatch {
  generation: VehicleGenerationInfo | null;
  brand: string;
  year: number;
  confidence: number;
  alternatives: VehicleGenerationInfo[];
  // Without a generation: the VIN leaves only these few models open.
  narrowed: boolean;
  reason: string;
}

// app/VehicleDiagram.h BodyStyle, in the order of the enum.
export type BodyStyle = number;

// app/VehicleIdentity.h
export interface IdentifiedVehicle {
  known: boolean;
  title: string;
  subtitle: string;
  brand: string;
  year: number;
  confidence: number;
  body: BodyStyle;
  generationId: number | null;
  socketHint: string;
}

// --- Ports and adapters ------------------------------------------------------

export interface SerialPortInfo {
  device: string;
  description: string;
  // True for ports that look like an OBD adapter (USB serial chips, Bluetooth SPP).
  likelyAdapter: boolean;
  // The chip the USB ids point to ("CH340", "FTDI FT232R"), empty if unknown (PortInfo::chipGuess).
  chipGuess?: string;
}

export interface BleDeviceRow {
  id: string;
  name: string;
  score: number;
  // 1 = Bluetooth LE, 2 = classic, 3 = both.
  kinds: number;
  // Signal strength in dBm, 0 when unknown (paired classic devices).
  rssi: number;
  // The known adapter profile the device advertised ("FFF0", "18F0"), empty if none.
  profile: string;
  // Has to be paired first: Android asks for the PIN when it connects.
  unpaired?: boolean;
}

export interface J2534DeviceRow {
  name: string;
  vendor: string;
  library: string;
  // False when only a 32 bit driver is installed and the helper program for
  // it is missing.
  usable: boolean;
  // A 32 bit driver, loaded by the helper program caruspex-j2534-bridge.
  bridged: boolean;
}

// A channel of a maker's CAN library: "PCAN · USB1" with spec "pcan:USB1".
export interface VendorCanRow {
  label: string;
  spec: string;
}

// --- App ---------------------------------------------------------------------

export interface AppInfo {
  version: string;
  // True when the BLE support is compiled in.
  hasBle: boolean;
  // iPhone and iPad: this build may use the OBDLink MX+.
  accessories: boolean;
  platform: "windows" | "macos" | "linux" | "android" | "ios" | "browser";
  documentsDir: string;
}

// Whether Bluetooth may be used. Android 12 and newer ask at run time;
// elsewhere everything is true and needsPermission false.
export interface BluetoothAccess {
  available: boolean;
  needsPermission: boolean;
  granted: boolean;
  enabled: boolean;
  // Android up to 11: the Bluetooth LE search needs the location, which is not allowed yet.
  locationNeeded: boolean;
  // Refused for good: Android does not ask again, only its settings help.
  settingsOnly: boolean;
}

export interface UpdateInfo {
  version: string;
  // The release page, or where this copy gets its update by hand when
  // canInstall is false: the download page, the dmg, TestFlight. On Android
  // always the APK.
  url: string;
  // The change list in the interface language (German or English part).
  notes: string;
  // ISO date of the release, may be empty.
  date: string;
  // This copy can download, verify and install the update itself.
  canInstall: boolean;
}

// What install_update did: "quit" (the app ends, the new version starts) or
// "page" (this copy cannot be replaced, the download is open in the browser).
// Android: "asked" (its installer is open and asks) or "notAllowed" (Caruspex
// may not open it yet, nothing was loaded).
export type UpdateOutcome = "quit" | "page" | "asked" | "notAllowed";

export interface FileFilter {
  name: string;
  extensions: string[];
}

export interface OpenedTextFile {
  path: string;
  content: string;
}

// --- caruspex-advice: "Was soll ich jetzt tun?" --------------------------------------

export interface AdviceInput {
  brand: string;
  // The fault memory has been read; tells "no faults" from "not read".
  faultsRead: boolean;
  // pending says it apart from the wording of kind, which is translated.
  faults: { code: string; kind: string; stored: boolean; pending?: boolean; ecu: string; text: string; unit?: FaultUnit }[];
  // null when PID 01 has not been read.
  milOn: boolean | null;
  readiness: { name: string; ready: boolean }[];
  findings: { id: string; level: Level; title: string; explanation: string }[];
  // The latest value per PID.
  live: { pid: number; value: number }[];
  // What the driver sees; OBD cannot tell a flashing lamp from a steady one.
  milFlashing: boolean;
  redWarningLamp: boolean;
}

// 0 stop now, 1 workshop soon, 2 can wait.
export type Urgency = 0 | 1 | 2;
// 0 unknown, 1 free, 2 below about 200 euros, 3 about 200 to 800, 4 above.
export type AdviceCost = 0 | 1 | 2 | 3 | 4;

export interface AdviceItem {
  urgency: Urgency;
  source: "observation" | "fault" | "finding" | "live" | "lamp" | "readiness";
  // The fault code, empty for other items.
  code: string;
  title: string;
  // One plain sentence: why it is in this step.
  why: string;
  cost: AdviceCost;
  costText: string;
  // What to tell the workshop.
  workshop: string;
  // Measured values that back the item up.
  evidence: string[];
  // The page with the details, empty for none.
  page: "" | "faults" | "health" | "battery";
}

export interface AdviceReport {
  headline: string;
  summary: string;
  nothingRead: boolean;
  // Most urgent first.
  items: AdviceItem[];
}

// --- caruspex-advice: the connection assistant ---------------------------------------

export interface ConnectCheck {
  id: string;
  // problem: most likely the reason; check: worth a look; fine: known good.
  state: "problem" | "check" | "fine";
  title: string;
  text: string;
}

export interface ConnectHelp {
  // What the attempt found out, one line each.
  found: string[];
  items: ConnectCheck[];
}

// --- Mitschnitt teilen (caruspex_record::share) ----------------------------------

// --- Problem melden (problem.rs) ---------------------------------------------------

// What the interface knows about a problem; the backend cleans it.
export interface ProblemInput {
  kind: string;
  failed: boolean;
  language: string;
  page: string;
  error: string;
  words: string;
  contact: string;
  details: string;
  link: string;
  // "yes" or "no".
  connected: string;
  // Numbers only: "0 of 17 control units".
  found: string;
  adapter: string;
  protocol: string;
  brand: string;
  model: string;
  year: number;
  vin: string;
  // Whether the car was recognised and what a page waits for, in English.
  recognised: string;
  waits: string;
  // How many values the car offers and how many control units answered.
  values: number;
  units: number;
}

// What a litre costs on average in a country, in its own currency.
export interface FuelPrice {
  currency: string;
  // A day, or only a month ("2026-11").
  date: string;
  // Who says so, by name.
  source: string;
  petrol: number | null;
  diesel: number | null;
  // What a euro is worth, by currency (European Central Bank).
  rates: Record<string, number>;
}

// The file of "Auto komplett prüfen" (problem/check.rs).
export interface CheckFile {
  name: string;
  bytes: number;
  // The part of it for people, word for word.
  report: string;
  // Lines of the raw log.
  lines: number;
  // Why the raw log ends before the check did, empty if it does not.
  early: string;
}

export interface ProblemReports {
  // Whether there is anybody to send to; without, nothing offers it.
  receiver: boolean;
  // `when` in seconds since 1970.
  waiting: { id: string; when: number; automatic: boolean }[];
  sent: { number: string; when: number; title: string }[];
}

// "An AI may read along" (share.rs).
export interface AiCall {
  // Milliseconds since 1970.
  time: number;
  // The name the program gives itself, may be empty.
  program: string;
  tool: string;
  state: "running" | "answered" | "failed" | "stopped";
}

export interface AiState {
  on: boolean;
  // The newest first, 20 at most.
  calls: AiCall[];
}

export interface SharePreview {
  durationSeconds: number;
  exchanges: number;
  adapter: string;
  protocol: string;
  // Only the date, the time of day is removed.
  created: string;
  // Every VIN found, as it now reads, the last hiddenDigits characters 0.
  vins: string[];
  vinPlaces: number;
  // Answers with a serial number, a workshop code or an id that were blanked.
  idsHidden: number;
  hiddenDigits: number;
  // The port, Bluetooth or network name was removed.
  transportRemoved: boolean;
  // Requests by kind, in the active language, most first.
  requests: { kind: string; count: number }[];
  // The first lines of the file to share.
  sample: string[];
  bytes: number;
}

export interface SharedRecording {
  // The file to share, in the recording format.
  file: string;
  preview: SharePreview;
}

// A crash report on this computer (crash.rs): version, system, place and
// call chain, without vehicle data. Never sent by itself.
export interface CrashReport {
  path: string;
  text: string;
}

// --- KKL first test (worker/kkl_test.rs) -------------------------------------------

// The cable as the port list knows it, nothing opened.
export interface KklCableRow {
  device: string;
  description: string;
  vid: number;
  pid: number;
  chip: string;
  // "ftdi", "ch340", "prolific", "cp210x", "other", "none".
  family: string;
  familyName: string;
  // The latency timer of an FTDI driver, when it could be read.
  latencyMs: number | null;
  chipAdvice: string;
  latencyAdvice: string;
  simulated: boolean;
}

export interface KklEchoRow {
  sent: string;
  received: string;
  state: "clean" | "none" | "broken";
  roundTripMs: number | null;
}

// A stretch of the 5-baud address with one level.
export interface KklPhaseRow {
  one: boolean;
  bits: number;
  measuredMs: number;
  targetMs: number;
  callMs: number;
}

// One wake-up attempt with everything measured.
export interface KklWakeRow {
  address: number;
  unit: string;
  attempt: number;
  strategy: string;
  baud: number;
  phases: KklPhaseRow[];
  worstErrorMs: number;
  addressMs: number;
  onCallMs: number;
  offCallMs: number;
  addressEcho: number;
  firstByte: string;
  firstByteAfterMs: number | null;
  keyBytes: string;
  replyAfterMs: number | null;
  replyEcho: boolean | null;
  replyRoundTripMs: number | null;
  verdict: string;
  headline: string;
  error: string;
}

export interface KklVerdictRow {
  // WakeVerdict::key: "connected", "no-echo", "timing-unstable", ...
  kind: string;
  ok: boolean;
  headline: string;
  advice: string;
  warnings: string[];
}

export type KklStepState = "pending" | "running" | "ok" | "warn" | "fail" | "skip";

export interface KklTestStep {
  id: string;
  title: string;
  state: KklStepState;
  summary: string;
  lines: string[];
  log: string[];
}

export interface KklTestReport {
  kind: "cable" | "car";
  version: string;
  platform: string;
  date: string;
  device: string;
  cable: KklCableRow;
  echo: KklEchoRow | null;
  wakes: KklWakeRow[];
  steps: KklTestStep[];
  verdict: KklVerdictRow;
  cancelled: boolean;
}

// Where kkl_test_save_report put the two files.
export interface KklSavedReport {
  folder: string;
  json: string;
  text: string;
}

// caruspex-tune: the tuning simulator (simulation only, see tune.rs).
export interface TuneBand {
  fromRpm: number;
  toRpm: number;
  boostBar: number;
  ignitionDeg: number;
  lambda: number;
}

export interface TuneInput {
  bands: TuneBand[];
  ambientC: number;
  ambientHpa: number;
  octane: number;
  gearbox: "automatic" | "manual";
}

export interface TunePoint {
  rpm: number;
  torqueNm: number;
  powerKw: number;
  powerPs: number;
  boostTargetBar: number;
  boostBar: number;
  manifoldKpa: number;
  boostCap: "none" | "spool" | "pressure" | "flow";
  chargeAirC: number;
  airKgH: number;
  pressureRatio: number;
  turboLoad: number;
  lambda: number;
  timingRequestedDeg: number;
  timingDeg: number;
  knockMarginDeg: number;
  egtC: number;
  fuelKgH: number;
  pumpLoad: number;
  injectorLoad: number;
  bmepBar: number;
  gearboxLoad: number;
}

export interface TuneWarning {
  kind: string;
  severity: "note" | "warning" | "limit";
  title: string;
  reason: string;
  fromRpm: number;
  toRpm: number;
}

export interface TuneCurve {
  points: TunePoint[];
  warnings: TuneWarning[];
  peakTorque: { rpm: number; nm: number };
  peakPower: { rpm: number; kw: number; ps: number };
}

export interface TuneResult {
  stock: TuneCurve;
  changed: TuneCurve;
  // Time for both curves in the backend.
  micros: number;
  uncertainty: { torqueShare: number; boostBar: number; chargeAirK: number; knockDeg: number; egtK: number };
}

export interface TunePair {
  measured: number | null;
  simulated: number | null;
  difference: number | null;
  deviationPct: number | null;
}

export interface TuneCompareBand {
  fromRpm: number;
  toRpm: number;
  samples: number;
  manifoldKpa: TunePair;
  chargeAirC: TunePair;
  airGs: TunePair;
  timingDeg: TunePair;
  lambda: TunePair;
}

// Two saved drives lined up by engine speed, road speed or load.
export type DriveAxis = "rpm" | "speed" | "load";

export interface DriveFile {
  file: string;
  seconds: number;
  rounds: number;
}

export interface DriveValue {
  key: number;
  name: string;
  unit: string;
  // Means over the part of the axis both drives reached.
  a: number;
  b: number;
  // More than the value moves anyway, and nearly everywhere the same way.
  clear: boolean;
  // The chart shows at least this much, so that a small difference looks small.
  leastSpan: number;
  points: { at: number; a: number | null; b: number | null }[];
}

export interface DriveComparison {
  a: DriveFile;
  b: DriveFile;
  // The clearest difference first.
  values: DriveValue[];
}

// One value of a single drive over time, thinned to what a screen can show.
export interface DriveTrace {
  key: number;
  name: string;
  unit: string;
  displayMin: number;
  displayMax: number;
  // Over the part shown, the times in seconds since the start of the drive.
  low: number;
  lowAt: number;
  mean: number;
  high: number;
  highAt: number;
  times: number[];
  values: number[];
}

export interface DriveView extends DriveFile {
  // The part shown; seconds is the length of the whole drive.
  from: number;
  to: number;
  // Values of the user's own packs, which the file holds without a name.
  unnamed: number;
  values: DriveTrace[];
}

export interface TuneComparison {
  file: string;
  total: number;
  used: number;
  partLoad: number;
  outOfRange: number;
  bands: TuneCompareBand[];
}


// --- Calibration (per-car, per-curve data collection) -------------------------------

export interface CalibrationSensorRef {
  pack: string;
  request: string;
  header?: string;
  name: string;
  unit?: string;
}

export interface CalibrationRateConfig {
  sensor: CalibrationSensorRef;
  integratedUnit: string;
  direction: number;
  perSecondFactor: number;
}

export interface CalibrationCapacityConfig {
  source: "tankLitres" | "custom" | string;
  value?: number | null;
  unit: string;
  fixed: boolean;
}

export interface CalibrationCollectorModes {
  integratedRate: boolean;
  measuredSteps: boolean;
  referencePoints: boolean;
}

export interface CalibrationCurveConfig {
  name: string;
  x: CalibrationSensorRef;
  rate?: CalibrationRateConfig | null;
  capacity?: CalibrationCapacityConfig | null;
  collectors: CalibrationCollectorModes;
  outputUnit: string;
  monotonic: "increasing" | "decreasing" | "none" | string;
  collect: boolean;
  rawCapture: boolean;
}

export interface CalibrationCurveSummary {
  config: CalibrationCurveConfig;
  driveCount: number;
  observationCount: number;
  activeCount: number;
  bytesUsed: number;
  storeFull: boolean;
  warnings?: string[];
  /** The file holds lines of the old observation types. */
  olderMeasurements?: boolean;
}

export interface CalibrationCurveList {
  curves: CalibrationCurveSummary[];
  warnings: string[];
  carBytesUsed: number;
  storeLimitBytes: number;
  storeFull: boolean;
}

export type CalibrationObservation =
  | {
      id: string;
      excluded: boolean;
      type: "absolute";
      x: number;
      yObs: number;
      sigma?: number;
      xUnit?: string;
      yUnit?: string;
      drive?: number;
      startTS?: number;
      speed?: number;
      aMax?: number;
      sigmaQ?: number;
      tAuto?: number;
      kAuto?: number;
      tauInt?: number;
      n?: number;
    }
  | {
      id: string;
      excluded: boolean;
      type: "relative";
      xStart: number;
      xEnd: number;
      deltaObs: number;
      sigma?: number;
      xUnit?: string;
      deltaUnit?: string;
      drive?: number;
      startTS?: number;
      endTS?: number;
      sdXStart?: number;
      sdXEnd?: number;
      speed?: number;
      aMax?: number;
      sigmaQ?: number;
      tAuto?: number;
      kAuto?: number;
      tauInt?: number;
      n?: number;
    };

export interface CalibrationObservationList {
  observations: CalibrationObservation[];
  warnings: string[];
}

export interface CalibrationStepSession {
  car: string;
  curveName: string;
  xStart: number | null;
  xStartSigma: number | null;
  stepsRecorded: number;
}

export interface CalibrationLiveStatus {
  connected: boolean;
  simulated: boolean;
  collecting: boolean;
  currentX: number | null;
  steady: boolean;
  remainingS: number;
  medianX: number | null;
  sdX: number | null;
  sampleCount: number;
  stepSession: CalibrationStepSession | null;
}

export interface CalibrationStepRecordResult {
  observation: CalibrationObservation;
  anchor?: CalibrationObservation;
  session: CalibrationStepSession;
}
