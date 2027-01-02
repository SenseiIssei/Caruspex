// The garage (Garage.cpp): every car Caruspex has seen, recognised by its
// VIN, with the history of its checks, its trips, a fuel log and its service
// plan. The backend only stores the file; the rules live here.
import { call } from "../api";
import type { AdapterKey, CarFingerprint, ConnectRoute, FuelSearchOutcome, GarageBoard, GarageCar, GarageChainStage, GarageCheck, GarageCleared, GarageFuel, GarageFuelSource, GarageOwnValues, GarageRepair, GarageScan, GarageService, GarageSnapshotCar, GarageTrip, MonitorRow, UsualRow } from "../api";
import { t, tn } from "../i18n";
import { toast } from "../components/Toast";
import { createStore, useStore } from "../lib/store";
import { distance } from "../lib/units";
import { isShortVin } from "../lib/vin";
import { isModelHere, isWayHere } from "./backupPlaces";
import { joinLimits, withReading } from "./limitHistory";
import { joinUsual, withUsual } from "./usualValues";
import { carValue, connectGarage, fuelLogConsumptionOf, type CarValueName } from "./carAccess";

const G = "caruspex::Garage";

export interface FuelSearchState {
  searching?: boolean;
  outcome?: FuelSearchOutcome;
}

// locked: there is a garage file, but it could not be opened. Saving then
// would replace every car in it with the few of this session.

interface GarageState {
  cars: GarageCar[];
  loaded: boolean;
  locked: boolean;
  fuelSearch: Record<string, FuelSearchState>;
}

export const garageStore = createStore<GarageState>({ cars: [], loaded: false, locked: false, fuelSearch: {} });

export function useGarage<S>(selector: (s: GarageState) => S): S {
  return useStore(garageStore, selector);
}

// Local time as ISO 8601 without zone, like QDateTime::toString(Qt::ISODate).
export function isoNow(date = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${p(date.getMonth() + 1)}-${p(date.getDate())}T${p(date.getHours())}:${p(date.getMinutes())}:${p(date.getSeconds())}`;
}

export function isoDate(date = new Date()): string {
  return isoNow(date).slice(0, 10);
}

export function parseIso(text: string): Date | null {
  if (!text) return null;
  const d = new Date(text.length === 10 ? `${text}T00:00:00` : text);
  return Number.isNaN(d.getTime()) ? null : d;
}


function newCarId(): string {
  const bytes = new Uint8Array(6);
  if (typeof crypto !== "undefined" && "getRandomValues" in crypto) crypto.getRandomValues(bytes);
  else for (let i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256);
  return "car-" + Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

// SHA-256 so a legacy VIN car gets the same car-<12 hex> id as the Rust reader.
function sha256Hex(text: string): string {
  const K = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
  ];
  const bytes = new TextEncoder().encode(text);
  const bitLen = bytes.length * 8;
  const withPad = new Uint8Array(((bytes.length + 9 + 63) >> 6) << 6);
  withPad.set(bytes);
  withPad[bytes.length] = 0x80;
  const view = new DataView(withPad.buffer);
  view.setUint32(withPad.length - 4, bitLen >>> 0);
  view.setUint32(withPad.length - 8, Math.floor(bitLen / 0x100000000));
  let h0 = 0x6a09e667, h1 = 0xbb67ae85, h2 = 0x3c6ef372, h3 = 0xa54ff53a;
  let h4 = 0x510e527f, h5 = 0x9b05688c, h6 = 0x1f83d9ab, h7 = 0x5be0cd19;
  const w = new Uint32Array(64);
  const rotr = (x: number, n: number) => (x >>> n) | (x << (32 - n));
  for (let off = 0; off < withPad.length; off += 64) {
    for (let i = 0; i < 16; i++) w[i] = view.getUint32(off + i * 4);
    for (let i = 16; i < 64; i++) {
      const s0 = rotr(w[i - 15]!, 7) ^ rotr(w[i - 15]!, 18) ^ (w[i - 15]! >>> 3);
      const s1 = rotr(w[i - 2]!, 17) ^ rotr(w[i - 2]!, 19) ^ (w[i - 2]! >>> 10);
      w[i] = (w[i - 16]! + s0 + w[i - 7]! + s1) >>> 0;
    }
    let a = h0, b = h1, c = h2, d = h3, e = h4, f = h5, g = h6, h = h7;
    for (let i = 0; i < 64; i++) {
      const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
      const ch = (e & f) ^ (~e & g);
      const t1 = (h + S1 + ch + K[i]! + w[i]!) >>> 0;
      const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
      const maj = (a & b) ^ (a & c) ^ (b & c);
      const t2 = (S0 + maj) >>> 0;
      h = g; g = f; f = e; e = (d + t1) >>> 0;
      d = c; c = b; b = a; a = (t1 + t2) >>> 0;
    }
    h0 = (h0 + a) >>> 0; h1 = (h1 + b) >>> 0; h2 = (h2 + c) >>> 0; h3 = (h3 + d) >>> 0;
    h4 = (h4 + e) >>> 0; h5 = (h5 + f) >>> 0; h6 = (h6 + g) >>> 0; h7 = (h7 + h) >>> 0;
  }
  return [h0, h1, h2, h3, h4, h5, h6, h7].map((x) => x.toString(16).padStart(8, "0")).join("");
}

export function legacyCarId(vin: string): string {
  return "car-" + sha256Hex("caruspex-vin:" + vin.trim().toUpperCase()).slice(0, 12);
}

function idFromSeed(seed: string, n: number): string {
  const text = n <= 1 ? seed : seed + "#" + n;
  return "car-" + sha256Hex(text).slice(0, 12);
}

function norm(v: string | undefined): string {
  return (v ?? "").trim().toUpperCase();
}

function sortedJoin(v: string[] | undefined): string {
  return [...(v ?? [])].map((x) => x.trim().toUpperCase()).filter(Boolean).sort().join(",");
}

// Strongest identifying data first. A VIN typed by the owner is not used.
export function identitySeed(vin: string, vinSource: string | undefined, fp?: CarFingerprint): string | null {
  if (vin.trim() && vinSource !== "manual") return "caruspex-vin:" + vin.trim().toUpperCase();
  if (!fp) return null;
  if (fp.ecuSerial) return "caruspex-serial:" + norm(fp.ecuSerial);
  if (fp.calid || fp.cvn) return "caruspex-cal:" + norm(fp.calid) + "|" + norm(fp.cvn);
  if (fp.partNumber || fp.softwareVersion || fp.hardwareVersion) {
    return "caruspex-build:" + norm(fp.partNumber) + "|" + norm(fp.softwareVersion) + "|" + norm(fp.hardwareVersion);
  }
  const composite = [
    norm(fp.protocol),
    sortedJoin(fp.pidBitmaps),
    sortedJoin(fp.ecuAddresses),
    sortedJoin(fp.supportedMonitors),
    fp.compressionIgnition === undefined ? "" : fp.compressionIgnition ? "1" : "0",
    norm(fp.o2Layout),
    fp.obdStandard === undefined ? "" : String(fp.obdStandard),
    fp.fuelType === undefined ? "" : String(fp.fuelType),
  ];
  if (composite.some((x) => x !== "")) return "caruspex-fp:" + composite.join("|");
  return null;
}

function isUniformId(id: string): boolean {
  return /^car-[0-9a-f]{12}$/.test(id);
}

function allocateId(seed: string | null, used: Set<string>): string {
  if (seed) {
    for (let n = 1; n < 10000; n++) {
      const id = idFromSeed(seed, n);
      if (!used.has(id)) return id;
    }
  }
  for (;;) {
    const id = newCarId();
    if (!used.has(id)) return id;
  }
}

function carDisambiguationCompare(a: GarageCar, b: GarageCar): number {
  const key = (c: GarageCar): [string, string, string, string] => [
    c.firstSeen || "\uffff",
    c.name || "",
    c.vin || "",
    c.id || "",
  ];
  const ka = key(a);
  const kb = key(b);
  for (let i = 0; i < ka.length; i++) {
    if (ka[i]! < kb[i]!) return -1;
    if (ka[i]! > kb[i]!) return 1;
  }
  return 0;
}

export function assignIds(cars: GarageCar[]): GarageCar[] {
  const prepped = cars.map((c) => {
    const vin = c.vin || "";
    let vinSource = c.vinSource || "";
    const id = c.id || "";
    const legacyVin = vin !== "" && (!id || id.toUpperCase() === vin.toUpperCase());
    if (legacyVin && !vinSource) vinSource = "obd";
    return { car: { ...c, id, vin, ...(vinSource ? { vinSource } : {}) }, legacyVin };
  });

  // Disambiguate collisions by stable per-car metadata (firstSeen, name, vin, id)
  // rather than array position so reordered files produce the same ids.
  const order = prepped.map((_, i) => i).sort((a, b) => carDisambiguationCompare(prepped[a]!.car, prepped[b]!.car));
  const used = new Set<string>();
  const kept = new Array<boolean>(prepped.length).fill(false);

  // Pass 1: preserve already-assigned uniform ids.
  for (const i of order) {
    const id = prepped[i]!.car.id;
    if (isUniformId(id) && !used.has(id)) {
      used.add(id);
      kept[i] = true;
    }
  }

  // Pass 2: allocate deterministic ids for migrated or colliding entries.
  for (const i of order) {
    if (kept[i]) continue;
    const { car, legacyVin } = prepped[i]!;
    const seed =
      identitySeed(car.vin, car.vinSource, car.fingerprint) ??
      (car.id && !legacyVin ? "caruspex-id:" + car.id : null);
    const next = allocateId(seed, used);
    used.add(next);
    prepped[i]!.car = { ...car, id: next };
  }

  return prepped.map((p) => p.car);
}

function contradicts(a: GarageCar, b: GarageCar): boolean {
  const detected = (c: GarageCar) => (c.vin && c.vinSource !== "manual" ? c.vin.toUpperCase() : "");
  const va = detected(a);
  const vb = detected(b);
  if (va && vb && va !== vb) return true;
  const fa = a.fingerprint;
  const fb = b.fingerprint;
  if (!fa || !fb) return false;
  const strs: (keyof CarFingerprint)[] = ["ecuSerial", "calid", "cvn", "partNumber", "softwareVersion", "hardwareVersion", "o2Layout", "protocol", "ecuName"];
  for (const k of strs) {
    const x = fa[k];
    const y = fb[k];
    if (typeof x === "string" && typeof y === "string" && x && y && x !== y) return true;
  }
  for (const k of ["pidBitmaps", "supportedMonitors"] as const) {
    const x = fa[k];
    const y = fb[k];
    if (x?.length && y?.length && x.join(",") !== y.join(",")) return true;
  }
  // Joined visits keep the control units in the order they were seen.
  const ecusA = sortedJoin(fa.ecuAddresses);
  const ecusB = sortedJoin(fb.ecuAddresses);
  if (ecusA && ecusB && ecusA !== ecusB) return true;
  if (fa.compressionIgnition !== undefined && fb.compressionIgnition !== undefined && fa.compressionIgnition !== fb.compressionIgnition) return true;
  if (fa.obdStandard !== undefined && fb.obdStandard !== undefined && fa.obdStandard !== fb.obdStandard) return true;
  if (fa.fuelType !== undefined && fb.fuelType !== undefined && fa.fuelType !== fb.fuelType) return true;
  return false;
}

function isManualVin(car: Pick<GarageCar, "vinSource">): boolean {
  return car.vinSource === "manual";
}

function sameObdVin(a: Pick<GarageCar, "vin" | "vinSource">, b: Pick<GarageCar, "vin" | "vinSource">): boolean {
  return a.vin !== "" && a.vin === b.vin && !isManualVin(a) && !isManualVin(b);
}

function indexOfCar(cars: GarageCar[], key: string): number {
  const byId = cars.findIndex((c) => carKey(c) === key);
  if (byId >= 0) return byId;
  if (!key) return -1;
  return cars.findIndex((c) => c.vin !== "" && c.vin.toUpperCase() === key.toUpperCase() && !isManualVin(c));
}

function uuid(): string {
  return typeof crypto !== "undefined" && "randomUUID" in crypto
    ? crypto.randomUUID()
    : `${Date.now().toString(16)}-${Math.random().toString(16).slice(2)}`;
}

let saveTimer: ReturnType<typeof setTimeout> | null = null;
let closed = false;

export function garageClosed(): boolean {
  return closed;
}

// All data is being deleted: nothing of this session is written any more,
// until the interface has loaded itself anew.
export function closeGarage(): void {
  closed = true;
  if (saveTimer) clearTimeout(saveTimer);
  if (retryTimer) clearTimeout(retryTimer);
  if (saveRetry) clearTimeout(saveRetry);
  saveTimer = retryTimer = saveRetry = null;
}

function pushSnapshot(cars: GarageCar[]): void {
  if (closed) return;
  const snapshot: GarageSnapshotCar[] = cars.map((c) => ({
    id: carKey(c),
    vin: c.vin,
    name: c.name,
    ...(c.vinSource ? { vinSource: c.vinSource } : {}),
    ...(c.fingerprint ? { fingerprint: c.fingerprint } : {}),
    ...(c.dedicatedAdapters?.length ? { dedicatedAdapters: c.dedicatedAdapters } : {}),
  }));
  void Promise.resolve(call("garage_snapshot", { cars: snapshot })).catch(() => undefined);
}

function commit(cars: GarageCar[]): void {
  garageStore.set({ cars });
  pushSnapshot(cars);
  if (closed) return;
  // Bundles quick successive changes into one write.
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    saveTimer = null;
    if (garageStore.get().locked) void loadGarage();
    else save();
  }, 150);
}

// Saving failed, on a full disk for example: said once, then tried again
// with what the garage holds by then. After the last try the next change
// starts over.
let saveRetry: ReturnType<typeof setTimeout> | null = null;
let saveFailures = 0;
let saveSequence = 0;
let saveWaiters: { sequence: number; saved: () => void }[] = [];

// Writes the garage now, through the same notice and retries as every other
// change. saved runs once this write, or a later one, has stored the garage.
export function saveGarageNow(saved: () => void): void {
  if (closed) return;
  saveWaiters.push({ sequence: saveSequence + 1, saved });
  save();
}

function save(): void {
  if (saveRetry) clearTimeout(saveRetry);
  saveRetry = null;
  const sequence = ++saveSequence;
  Promise.resolve(call("garage_save", { cars: garageStore.get().cars })).then(
    () => {
      saveFailures = 0;
      const done = saveWaiters.filter((w) => w.sequence <= sequence);
      saveWaiters = saveWaiters.filter((w) => w.sequence > sequence);
      for (const w of done) w.saved();
    },
    () => {
      if (closed) return;
      if (saveFailures === 0) toast(t(G, "Die Garage lässt sich gerade nicht speichern. Caruspex versucht es wieder."), "error", 8000);
      if (saveFailures === RETRY_MS.length) {
        saveFailures = 0;
        return;
      }
      if (saveRetry) clearTimeout(saveRetry);
      saveRetry = setTimeout(save, RETRY_MS[saveFailures++]);
    },
  );
}

export function changeCar(id: string, change: (car: GarageCar) => GarageCar | null): void {
  if (!id) return;
  const cars = garageStore.get().cars;
  const i = indexOfCar(cars, id);
  if (i < 0) return;
  const next = change(structuredClone(cars[i]!));
  if (!next) return;
  const copy = [...cars];
  copy[i] = next;
  commit(copy);
}

// A backup or a virus scanner holds the file for seconds, seldom longer.
// After these tries only the next change of the garage tries again.
const RETRY_MS = [5_000, 30_000, 120_000, 600_000];
let retryTimer: ReturnType<typeof setTimeout> | null = null;
let retries = 0;

// One reading at a time: of two that overlap, the later one would put the
// file in place of what the first has just added to it.
let loading: Promise<void> | null = null;

export function loadGarage(): Promise<void> {
  loading ??= readGarage().finally(() => {
    loading = null;
  });
  return loading;
}

// Stable key of a garage car: `id`, falling back to `vin` for older entries.
export function carKey(car: Pick<GarageCar, "id" | "vin">): string {
  return car.id || car.vin;
}

connectGarage({
  cars: () => garageStore.get().cars,
  key: (car) => carKey(car),
  subscribe: (changed) => garageStore.subscribe(changed),
});

async function readGarage(): Promise<void> {
  let stored: GarageCar[];
  try {
    stored = assignIds(((await call("garage_load")) ?? []).filter((c) => c.id || c.vin));
  } catch {
    garageStore.set({ loaded: true, locked: true });
    // A try that a change set off leaves the planned one as it is.
    if (!retryTimer && retries < RETRY_MS.length) {
      retryTimer = setTimeout(() => {
        retryTimer = null;
        void loadGarage();
      }, RETRY_MS[retries++]);
    }
    return;
  }
  if (retryTimer) clearTimeout(retryTimer);
  retryTimer = null;
  retries = 0;
  const { cars, locked } = garageStore.get();
  // What this session noted while the file was locked goes into it now. Both
  // go into the store at once: a subscriber may change the cars right away,
  // and that must not be put back by a second list.
  const noted = locked && cars.length > 0;
  garageStore.set({ cars: noted ? addSession(stored, cars) : stored, loaded: true, locked: false });
  if (noted) commit(garageStore.get().cars);
  else pushSnapshot(garageStore.get().cars);
}

// The cars of the file with what a session without it has noted.
function addSession(stored: GarageCar[], session: GarageCar[]): GarageCar[] {
  const cars = [...stored];
  for (const now of session) {
    const i = cars.findIndex((c) => carKey(c) === carKey(now));
    if (i < 0) {
      cars.push(now);
      continue;
    }
    const before = cars[i]!;
    // Every list of the session goes behind the stored one. The service
    // plan of a car that looked new is only the usual start.
    const joined = { ...before, ...now, firstSeen: before.firstSeen, name: now.name || before.name, note: now.note || before.note };
    joined.description = now.description || before.description;
    joined.checks = [...before.checks, ...now.checks];
    joined.trips = [...before.trips, ...now.trips];
    joined.fuel = [...before.fuel, ...now.fuel].sort(fuelOrder);
    joined.services = [...before.services, ...now.services.filter((s) => !before.services.some((b) => b.title === s.title))];
    if (before.scans && now.scans) joined.scans = joinScans(before.scans, now.scans);
    if (before.limits && now.limits) joined.limits = joinLimits(before.limits, now.limits);
    if (before.usual && now.usual) joined.usual = joinUsual(before.usual, now.usual);
    if (before.repairs && now.repairs) joined.repairs = joinRepairs(before.repairs, now.repairs);
    if (before.fingerprint && now.fingerprint) joined.fingerprint = mergeFingerprint(before.fingerprint, now.fingerprint);
    cars[i] = joined;
  }
  return cars;
}

// The connection is gone: a search still running never ends, and one that
// found nothing may have asked an adapter that was no longer there. Only what
// the car did answer stays.
export function dropFuelSearches(): void {
  const { fuelSearch } = garageStore.get();
  const answered = Object.entries(fuelSearch).filter(([, s]) => !s.searching && (s.outcome?.kind === "choose" || s.outcome?.kind === "selected"));
  if (answered.length < Object.keys(fuelSearch).length) garageStore.set({ fuelSearch: Object.fromEntries(answered) });
}

export function findCar(id: string): GarageCar | undefined {
  if (!id) return undefined;
  const cars = garageStore.get().cars;
  const i = indexOfCar(cars, id);
  return i < 0 ? undefined : cars[i];
}

// Templates for the "add service" dialog. Common intervals; the owner's
// manual knows the exact ones.
export function serviceTemplates(): GarageService[] {
  const make = (title: string, km: number, months: number): GarageService => ({
    id: "",
    title,
    intervalKm: km,
    intervalMonths: months,
    lastDate: "",
    lastKm: -1,
    note: "",
  });
  return [
    make(t(G, "Ölwechsel"), 15000, 12),
    make(t(G, "Inspektion"), 30000, 24),
    make(t(G, "Hauptuntersuchung (HU/AU)"), 0, 24),
    make(t(G, "Zahnriemen"), 120000, 72),
    make(t(G, "Bremsflüssigkeit"), 0, 24),
    make(t(G, "Innenraumfilter"), 15000, 12),
    make(t(G, "Luftfilter"), 30000, 24),
    make(t(G, "Zündkerzen"), 60000, 48),
    make(t(G, "Kühlmittel"), 0, 60),
    make(t(G, "Reifen wechseln (Sommer/Winter)"), 0, 6),
  ];
}

// Creates or updates the entry and marks it as seen now.
export function touchCar(id: string, name: string, description: string, bodyStyle: number): void {
  // The VIN of a shared recording names no car.
  if (!id || isShortVin(id)) return;
  const now = isoNow();
  const cars = [...garageStore.get().cars];
  let i = indexOfCar(cars, id);
  if (i < 0) {
    // A new car starts with the items almost everybody needs.
    const services = serviceTemplates()
      .filter((s) => s.title === t(G, "Ölwechsel") || s.title === t(G, "Hauptuntersuchung (HU/AU)"))
      .map((s) => ({ ...s, id: uuid() }));
    const used = new Set(cars.map((c) => carKey(c)));
    cars.push({
      id: allocateId(identitySeed(id, "obd", undefined), used),
      vin: id,
      vinSource: "obd",
      name: "",
      description: "",
      bodyStyle: 0,
      note: "",
      firstSeen: now,
      lastSeen: now,
      checks: [],
      trips: [],
      fuel: [],
      services,
    });
    i = cars.length - 1;
  }
  const car = { ...cars[i]! };
  if (name) car.name = name;
  if (description) car.description = description;
  car.bodyStyle = bodyStyle;
  car.lastSeen = now;
  cars[i] = car;
  commit(cars);
}

// Adds a check. A second check within fifteen minutes replaces the first, so
// reading the faults three times in a row stays one entry. One that has no
// rating yet (the link was lost and came back) leaves the one that was there.
export function addCheck(vin: string, check: GarageCheck): void {
  changeCar(vin, (car) => {
    const last = car.checks[car.checks.length - 1];
    const lastWhen = last ? parseIso(last.when) : null;
    const when = parseIso(check.when);
    if (last && lastWhen && when && (when.getTime() - lastWhen.getTime()) / 1000 < 15 * 60) {
      car.checks[car.checks.length - 1] = check.score < 0 ? { ...check, score: last.score } : check;
    } else {
      car.checks.push(check);
    }
    car.lastSeen = check.when;
    return car;
  });
}

// The component tests (mode 06) of a reading, for their way to the limit.
export function addLimits(vin: string, rows: MonitorRow[], when = isoNow()): void {
  changeCar(vin, (car) => {
    const limits = withReading(car.limits, rows, when);
    return limits && { ...car, limits };
  });
}

// The warm idle values of a health check, for what is usual for this car.
export function addUsual(vin: string, rows: UsualRow[], when = isoNow()): void {
  changeCar(vin, (car) => {
    const usual = withUsual(car.usual, rows, when);
    return usual && { ...car, usual };
  });
}

export function setNote(vin: string, note: string): void {
  changeCar(vin, (car) => ({ ...car, note }));
}

// The fuel tank size in litres, as the owner entered it; undefined (and its
// source) removes it, so the tank size can stay undefined.
export function setTankLitres(id: string, litres: number | undefined): void {
  changeCar(id, (car) => {
    const { tankLitres: _litres, tankSizeSource: _source, ...rest } = car;
    if (litres === undefined || !Number.isFinite(litres) || litres <= 0) return rest;
    // Typing the same size again leaves an estimate as it is.
    if (car.tankLitres === litres) return car;
    return { ...rest, tankLitres: litres, tankSizeSource: "user" };
  });
}

/** What counts as the level at which the fuel sender ends, in percent. */
export const isEmptyReading = (v: unknown): v is number => typeof v === "number" && v >= 0 && v < 100;
/** What counts as fuel below empty, in litres. */
export const isReserve = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v) && v >= 0;

// The level at which the fuel sender ends. Undefined removes it, and 0 counts.
export function setFuelEmptyReading(id: string, percent: number | undefined): void {
  changeCar(id, (car) => {
    const { "fuel_empty_reading_percent:012F": _old, ...rest } = car;
    return isEmptyReading(percent) ? { ...rest, "fuel_empty_reading_percent:012F": percent } : rest;
  });
}

// The reserve below empty as the owner entered it. Undefined forgets it.
export function setFuelReserve(id: string, litres: number | undefined): void {
  changeCar(id, (car) => {
    const { "fuel_reserve_below_empty_litres:012F": _old, ...rest } = car;
    return isReserve(litres) ? { ...rest, "fuel_reserve_below_empty_litres:012F": litres } : rest;
  });
}

// The tank gave this much below empty. Only more than before changes it.
export function learnFuelReserve(id: string, litres: number): void {
  const known = findCar(id)?.["fuel_reserve_below_empty_litres:012F"];
  if (isReserve(litres) && litres > (known ?? 0)) setFuelReserve(id, litres);
}

// The fuel of the engine (1 petrol, 2 diesel) and its displacement in litres,
// for the trip computer and the statistics. Undefined removes the value, so
// the car goes back to the usual default.
export function setEngine(
  id: string,
  engine: { engineFuel?: 1 | 2; displacementLitres?: number },
): void {
  changeCar(id, (car) => {
    const { engineFuel: _fuel, displacementLitres: _litres, ...rest } = car;
    const next: GarageCar = { ...rest };
    const fuel = "engineFuel" in engine ? engine.engineFuel : car.engineFuel;
    const litres = "displacementLitres" in engine ? engine.displacementLitres : car.displacementLitres;
    if (fuel === 1 || fuel === 2) next.engineFuel = fuel;
    if (typeof litres === "number" && Number.isFinite(litres) && litres > 0 && litres <= 8) {
      next.displacementLitres = litres;
    }
    return next;
  });
}

// The model the owner picked, see modelKey() in lib/vehicleIdentity.ts.
export function setModel(vin: string, model: string): void {
  changeCar(vin, (car) => ({ ...car, model }));
}

// The owner's 3D model for the X-ray view; an empty path removes it.
export function setXrayModel(vin: string, path: string, turned: boolean): void {
  changeCar(vin, (car) => {
    const { xrayModel: _model, xrayModelTurned: _turned, ...rest } = car;
    return path ? { ...rest, xrayModel: path, xrayModelTurned: turned } : rest;
  });
}

// The owner's switches for imported and pack values (state/ownValues.ts).
/** Canonical chain target of a standard Mode 01 PID. */
export const pidTargetKey = (pid: number): string => "pid:01" + pid.toString(16).toUpperCase().padStart(2, "0");

export const pidOfTarget = (target: string): number =>
  /^pid:01[0-9A-Fa-f]{2}$/.test(target) ? Number.parseInt(target.slice(6), 16) : Number.NaN;

/** A stage that stands in for a standard PID. */
export const isStandInStage = (st: GarageChainStage): boolean =>
  !!st && !!st.source && !st.formula && (!!st.standInMode || st.owner === "stand_in" || (st.owner === "user" && (st.id === "stand-in" || st.id.startsWith("stand-in-"))));

/** A stand-in of the separate list that 0.38.0 to 0.42.0 saved. */
export interface LegacyStandIn {
  pid: number;
  value: string;
  always: boolean;
}

/** The usable stand-ins of an old separate list, as 0.42.0 read it: the first
 *  usable entry of a PID counts. */
export function legacyStandIns(raw: unknown): LegacyStandIn[] {
  const list = raw && typeof raw === "object" ? (raw as { standIns?: unknown }).standIns : undefined;
  if (!Array.isArray(list)) return [];
  const pids = new Set<number>();
  return (list as Partial<LegacyStandIn>[]).flatMap((s) => {
    if (!s || !Number.isInteger(s.pid) || s.pid! < 0 || s.pid! > 0xff || typeof s.value !== "string" || !/^(own|pack)\|/.test(s.value) || pids.has(s.pid!)) return [];
    pids.add(s.pid!);
    return [{ pid: s.pid!, value: s.value, always: s.always === true }];
  });
}

function uniqueStageId(list: readonly GarageChainStage[], base: string): string {
  let id = base;
  for (let n = 2; list.some((st) => st.id === id); n++) id = base + "-" + n;
  return id;
}

/** The chain stage a stand-in of the old list becomes. */
export function legacyStandInStage(s: LegacyStandIn, list: readonly GarageChainStage[]): GarageChainStage {
  return {
    id: uniqueStageId(list, "stand-in"),
    owner: "user",
    source: s.value,
    factor: 1,
    offset: 0,
    enabled: s.always,
    standInMode: s.always ? "always" : "missing",
  };
}

/** Turns old stand-ins into chain stages, as 0.42.0 ran them: a stand-in was
 *  the first stage of the chain of its PID, unless a stage of that chain
 *  already read the same value. */
export function withStandInsAsStages(own: GarageOwnValues, standIns: readonly LegacyStandIn[]): GarageOwnValues {
  if (standIns.length === 0) return own;
  const chains = { ...(own.chains ?? {}) };
  for (const s of standIns) {
    const target = pidTargetKey(s.pid);
    const list = chains[target] ?? [];
    if (list.some((st) => st.source === s.value)) continue;
    chains[target] = [legacyStandInStage(s, list), ...list];
  }
  return { ...own, chains };
}

/** Saves an active detected fuel source as its fuel_detect stage when the car
 *  has none yet. A detected fuel source was a stand-in for [012F] too, used
 *  only while no stand-in of the owner was set for [012F]. */
export function withFuelSourceStage(car: GarageCar): GarageCar {
  const fuel = carValue("FuelSource", car);
  const unit = (fuel?.unit ?? "").toLowerCase();
  if (!fuel || fuel.enabled === false || fuel.needsConfirmation || fuel.standard || !fuel.pack || !fuel.request || !["%", "l", "gal"].includes(unit)) return car;
  const raw = carValue("OwnValues", car);
  const own: GarageOwnValues = { off: [], along: [], ...(raw ?? {}) };
  const target = "pid:012F";
  const list = own.chains?.[target] ?? [];
  if (list.some((st) => st.owner === "fuel_detect")) return car;
  const formula = unit === "l" ? "INPUT() * 100 / car{TankCapacity}" : unit === "gal" ? "INPUT() * 378.5411784 / car{TankCapacity}" : undefined;
  const stage: GarageChainStage = {
    id: uniqueStageId(list, "fuel-source-012F"),
    owner: "fuel_detect",
    source: ["pack", fuel.pack, fuel.header ?? "", fuel.request, fuel.name ?? ""].join("|"),
    ...(formula ? { formula } : {}),
    factor: 1,
    offset: 0,
    enabled: !list.some(isStandInStage),
  };
  return { ...car, ownValues: { ...own, chains: { ...(own.chains ?? {}), [target]: [stage, ...list] } } };
}

export function setOwnValues(vin: string, values: GarageOwnValues): void {
  changeCar(vin, (car) => {
    const { ownValues: _values, ...rest } = car;
    return values.off.length + values.along.length + (values.keep?.length ?? 0) > 0 || Object.keys(values.chains ?? {}).length > 0 || values.collectFuelData === true || values.integratorOff === true ? { ...rest, ownValues: values } : rest;
  });
}

// Per car: background collection of fuel and distance data, and whether the
// shared integrator runs. Kept with the car's own values.
export function setFuelData(vin: string, change: { collectFuelData?: boolean; integratorOff?: boolean }): void {
  changeCar(vin, (car) => {
    const { ownValues, ...rest } = car;
    const next: GarageOwnValues = { off: [], along: [], ...(ownValues ?? {}), ...change };
    if (!next.collectFuelData) delete next.collectFuelData;
    if (!next.integratorOff) delete next.integratorOff;
    const empty = next.off.length + next.along.length + (next.keep?.length ?? 0) === 0 && Object.keys(next.chains ?? {}).length === 0 && !next.collectFuelData && !next.integratorOff;
    return empty ? rest : { ...rest, ownValues: next };
  });
}

// More would neither be read at a useful pace nor fit on a screen.
export const MAX_BOARDS = 6;

// The owner's boards of live values (state/boards.ts); none removes them.
export function setBoards(vin: string, boards: GarageBoard[]): void {
  changeCar(vin, (car) => {
    const { boards: _boards, ...rest } = car;
    return boards.length > 0 ? { ...rest, boards } : rest;
  });
}

// The kinds of connection worth remembering; the demo car and recordings
// need no search.
export const REMEMBERED_KINDS = ["serial", "tcp", "ble", "can", "enet", "kkl"];

// Notes the way the connection to this car went, for the next connect.
export function rememberConnection(vin: string, route: ConnectRoute | null, adapter: string): void {
  if (!route || !REMEMBERED_KINDS.includes(route.kind) || !route.device) return;
  changeCar(vin, (car) => {
    const before = car.connection;
    const next: ConnectRoute = { ...route, adapter, when: isoNow() };
    // Unchanged apart from the time: no write for every connect.
    if (before && before.kind === next.kind && before.device === next.device && before.baud === next.baud && before.protocol === next.protocol && before.adapter === next.adapter) return null;
    return { ...car, connection: next };
  });
}

// The way to try first for a connection of this kind: the one of the car
// seen last that has one. The VIN only comes after connecting, so the car
// that was there last time is the best guess; a wrong guess costs one
// quiet attempt before the usual search.
export function rememberedRoute(cars: GarageCar[], kind: string): ConnectRoute | null {
  let best: GarageCar | null = null;
  for (const car of cars) {
    if (carValue("Connection", car)?.kind !== kind) continue;
    if (!best || car.lastSeen > best.lastSeen) best = car;
  }
  return best ? carValue("Connection", best) ?? null : null;
}

export function removeCar(id: string): void {
  const cars = garageStore.get().cars;
  const i = indexOfCar(cars, id);
  if (i < 0) return;
  commit(cars.filter((_, j) => j !== i));
}

// Creates a new car without a VIN and returns its generated stable id.
export function createManualCar(
  name: string,
  description = "",
  fingerprint?: CarFingerprint,
  dedicatedAdapter?: AdapterKey,
  manualVin = "",
): string {
  const now = isoNow();
  const used = new Set(garageStore.get().cars.map((c) => carKey(c)));
  const id = allocateId(identitySeed("", "manual", fingerprint), used);
  const typedVin = isShortVin(manualVin) ? "" : manualVin.trim().toUpperCase();
  const services = serviceTemplates()
    .filter((s) => s.title === t(G, "Ölwechsel") || s.title === t(G, "Hauptuntersuchung (HU/AU)"))
    .map((s) => ({ ...s, id: uuid() }));
  const cleanFp = fingerprint ? cleanFingerprint(fingerprint) : undefined;
  const base = garageStore.get().cars.map((c) =>
    dedicatedAdapter
      ? {
          ...c,
          dedicatedAdapters: (c.dedicatedAdapters ?? []).filter(
            (a) => !(a.kind === dedicatedAdapter.kind && a.device === dedicatedAdapter.device),
          ),
        }
      : c,
  );
  base.push({
    id,
    vin: typedVin,
    ...(typedVin ? { vinSource: "manual" } : {}),
    name: name.trim(),
    description: description.trim(),
    bodyStyle: 0,
    note: "",
    firstSeen: now,
    lastSeen: now,
    checks: [],
    trips: [],
    fuel: [],
    services,
    ...(cleanFp ? { fingerprint: cleanFp } : {}),
    ...(dedicatedAdapter && dedicatedAdapter.kind && dedicatedAdapter.device
      ? { dedicatedAdapters: [{ kind: dedicatedAdapter.kind, device: dedicatedAdapter.device }] }
      : {}),
  });
  commit(base);
  return id;
}

// Stores a VIN the owner typed. The car id stays the same, and this VIN is
// not used to recognise the car on connect.
export function setManualVin(id: string, vin: string): void {
  const clean = vin.trim().toUpperCase();
  if (isShortVin(clean)) return;
  changeCar(id, (car) => {
    if (car.vinSource && car.vinSource !== "manual" && car.vin) return null;
    // Leaving the field as it was types nothing.
    if (clean === car.vin) return null;
    const { vinSource: _s, vinUnit: _u, ...rest } = car;
    return clean ? { ...rest, vin: clean, vinSource: "manual" } : { ...rest, vin: "" };
  });
}

// Merges non-empty identification fields without letting a partial read
// (e.g. key-on/cranking or fast-path connect) overwrite stronger existing fields
// or truncate previously recorded bitmap / ECU / monitor lists. When the owner
// said that this is the car, what it answers now replaces what it answered
// before: a control unit with new software has other numbers, and with the old
// ones the car would not be recognised the next time either.
export function mergeFingerprint(
  existing: CarFingerprint | undefined,
  incoming: CarFingerprint | undefined,
  confirmed = false,
): CarFingerprint | undefined {
  const base = existing ? cleanFingerprint(existing) : undefined;
  const next = incoming ? cleanFingerprint(incoming) : undefined;
  if (!base) return next;
  if (!next) return base;
  if (confirmed) return { ...base, ...next };
  const out: CarFingerprint = { ...base };
  const fillStr = (k: "vinSource" | "ecuSerial" | "calid" | "cvn" | "partNumber" | "softwareVersion" | "hardwareVersion" | "o2Layout" | "protocol" | "ecuName") => {
    if (!out[k] && next[k]) out[k] = next[k];
  };
  fillStr("vinSource");
  fillStr("ecuSerial");
  fillStr("calid");
  fillStr("cvn");
  fillStr("partNumber");
  fillStr("softwareVersion");
  fillStr("hardwareVersion");
  fillStr("o2Layout");
  fillStr("protocol");
  fillStr("ecuName");
  if (out.compressionIgnition === undefined && next.compressionIgnition !== undefined) {
    out.compressionIgnition = next.compressionIgnition;
  }
  if (out.obdStandard === undefined && next.obdStandard !== undefined) {
    out.obdStandard = next.obdStandard;
  }
  if (out.fuelType === undefined && next.fuelType !== undefined) {
    out.fuelType = next.fuelType;
  }
  if (next.pidBitmaps?.length) {
    const cur = out.pidBitmaps ?? [];
    const len = Math.max(cur.length, next.pidBitmaps.length);
    const mergedBitmaps: string[] = [];
    for (let i = 0; i < len; i++) {
      mergedBitmaps.push(cur[i] || next.pidBitmaps[i] || "");
    }
    while (mergedBitmaps.length > 0 && !mergedBitmaps[mergedBitmaps.length - 1]) {
      mergedBitmaps.pop();
    }
    if (mergedBitmaps.length > 0) out.pidBitmaps = mergedBitmaps;
  }
  const unionList = (a: string[] | undefined, b: string[] | undefined): string[] | undefined => {
    if (!a?.length && !b?.length) return undefined;
    const set = new Set<string>(a ?? []);
    for (const item of b ?? []) if (item) set.add(item);
    return set.size > 0 ? [...set] : undefined;
  };
  const addrs = unionList(out.ecuAddresses, next.ecuAddresses);
  if (addrs) out.ecuAddresses = addrs;
  const mons = unionList(out.supportedMonitors, next.supportedMonitors);
  if (mons) out.supportedMonitors = mons;
  return cleanFingerprint(out);
}

// Merges newly observed identification fields into a car's stored fingerprint.
// `confirmed`: the owner chose this car for the connected one.
export function updateCarFingerprint(id: string, fingerprint: CarFingerprint, confirmed = false): void {
  const clean = cleanFingerprint(fingerprint);
  if (!clean) return;
  changeCar(id, (car) => {
    const merged = mergeFingerprint(car.fingerprint, clean, confirmed);
    if (!merged) return null;
    return { ...car, fingerprint: merged, lastSeen: isoNow() };
  });
}

// Marks an adapter as Dedicated to this car (removing it from any other car).
export function setDedicatedAdapter(id: string, adapter: AdapterKey): void {
  if (!id || !adapter.kind || !adapter.device) return;
  const cars = garageStore.get().cars.map((car) => {
    const others = (car.dedicatedAdapters ?? []).filter(
      (a) => !(a.kind === adapter.kind && a.device === adapter.device),
    );
    if (carKey(car) === id) {
      return {
        ...car,
        dedicatedAdapters: [...others, { kind: adapter.kind, device: adapter.device }],
      };
    }
    if (others.length === (car.dedicatedAdapters ?? []).length) return car;
    const { dedicatedAdapters: _old, ...rest } = car;
    return others.length > 0 ? { ...rest, dedicatedAdapters: others } : rest;
  });
  commit(cars);
}

// Unbinds a Dedicated adapter from a car (returns it to Roaming).
export function removeDedicatedAdapter(id: string, adapter: AdapterKey): void {
  changeCar(id, (car) => {
    const next = (car.dedicatedAdapters ?? []).filter(
      (a) => !(a.kind === adapter.kind && a.device === adapter.device),
    );
    const { dedicatedAdapters: _old, ...rest } = car;
    return next.length > 0 ? { ...rest, dedicatedAdapters: next } : rest;
  });
}

// Replaces the dedicated adapters of a car with the given adapter, for when a
// dedicated adapter failed and a new one takes its place. The car and its
// history stay; the adapter is removed from any other car.
export function replaceDedicatedAdapters(id: string, adapter: AdapterKey): void {
  if (!id || !adapter.kind || !adapter.device) return;
  const cars = garageStore.get().cars;
  if (indexOfCar(cars, id) < 0) return;
  commit(
    cars.map((car) => {
      if (carKey(car) === id) {
        return { ...car, dedicatedAdapters: [{ kind: adapter.kind, device: adapter.device }] };
      }
      const others = (car.dedicatedAdapters ?? []).filter(
        (a) => !(a.kind === adapter.kind && a.device === adapter.device),
      );
      if (others.length === (car.dedicatedAdapters ?? []).length) return car;
      const { dedicatedAdapters: _old, ...rest } = car;
      return others.length > 0 ? { ...rest, dedicatedAdapters: others } : rest;
    }),
  );
}

// Whether the Garage offers "Not this vehicle, save as new car" for the car
// shown: the app is connected, the shown car is the one the session stores
// under, and the connected vehicle reported no VIN. A car confirmed by a VIN
// the ECU reported needs no such correction; a car without a VIN was picked by
// its fingerprint, its dedicated adapter, the one-saved-car rule or the owner.
export function canSaveConnectedAsNewCar(connected: boolean, isCurrent: boolean, detectedVin: string): boolean {
  return connected && isCurrent && detectedVin.trim() === "";
}

// A car that reports no VIN and has no fingerprint cannot be recognised again
// from what the vehicle answers. Only a dedicated adapter can then point to it.
export function cannotConfirmAutomatically(car: Pick<GarageCar, "vin" | "vinSource" | "fingerprint">): boolean {
  if (car.vin && car.vinSource !== "manual") return false;
  return identitySeed("", "manual", car.fingerprint) === null;
}

export function findDedicatedCar(adapter: AdapterKey | null | undefined): GarageCar | undefined {
  if (!adapter || !adapter.kind || !adapter.device) return undefined;
  return garageStore
    .get()
    .cars.find((c) => carValue("DedicatedAdapters", c)?.some((a) => a.kind === adapter.kind && a.device === adapter.device));
}

// A trip that went on after a break comes a second time, with the same start:
// it takes the place of its first part.
export function addTrip(vin: string, trip: GarageTrip): void {
  changeCar(vin, (car) => ({ ...car, trips: [...car.trips.filter((t) => t.start !== trip.start), trip] }));
}

// Consumption counts every fill between the first and last full tanks.
function fuelOrder(a: GarageFuel, b: GarageFuel): number {
  return a.date !== b.date ? (a.date < b.date ? -1 : 1) : a.odometerKm - b.odometerKm;
}

export function addFuel(vin: string, fuel: GarageFuel): void {
  changeCar(vin, (car) => ({ ...car, fuel: [...car.fuel, fuel].sort(fuelOrder) }));
}

export function removeFuel(vin: string, index: number): void {
  changeCar(vin, (car) => {
    if (index < 0 || index >= car.fuel.length) return null;
    return { ...car, fuel: car.fuel.filter((_, i) => i !== index) };
  });
}

// Adds or replaces (same id) a service item.
export function setService(vin: string, service: GarageService): void {
  changeCar(vin, (car) => {
    const copy = { ...service, id: service.id || uuid() };
    const i = car.services.findIndex((s) => s.id === copy.id);
    const services = [...car.services];
    if (i >= 0) services[i] = copy;
    else services.push(copy);
    return { ...car, services };
  });
}

export function removeService(vin: string, id: string): void {
  changeCar(vin, (car) => ({ ...car, services: car.services.filter((s) => s.id !== id) }));
}

export function markServiceDone(vin: string, id: string, date: string, km: number): void {
  changeCar(vin, (car) => ({
    ...car,
    services: car.services.map((s) => (s.id === id ? { ...s, lastDate: date, lastKm: km } : s)),
  }));
}

// Latest known odometer reading of a car: last check or fuel entry.
export function latestOdometer(vin: string): number {
  const car = findCar(vin);
  if (!car) return -1;
  let best = -1;
  for (const c of carValue("Checks", car)) best = Math.max(best, c.odometerKm);
  for (const f of carValue("FuelLog", car)) best = Math.max(best, f.odometerKm);
  return best;
}

export type ServiceState = "ok" | "soon" | "due" | "unknown";

export interface ServiceStatus {
  service: GarageService;
  state: ServiceState;
  kmLeft: number;
  daysLeft: number;
  byKm: boolean;
  text: string;
}

function addMonths(date: Date, months: number): Date {
  const d = new Date(date.getTime());
  const day = d.getDate();
  d.setDate(1);
  d.setMonth(d.getMonth() + months);
  const last = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate();
  d.setDate(Math.min(day, last));
  return d;
}

function daysBetween(a: Date, b: Date): number {
  const ua = Date.UTC(a.getFullYear(), a.getMonth(), a.getDate());
  const ub = Date.UTC(b.getFullYear(), b.getMonth(), b.getDate());
  return Math.round((ub - ua) / 86400000);
}

// Every service item with its state, most urgent first. currentKm < 0 means
// unknown.
export function serviceStatus(car: GarageCar, currentKm: number, today = new Date()): ServiceStatus[] {
  const out: ServiceStatus[] = [];
  for (const s of carValue("Services", car)) {
    const st: ServiceStatus = { service: s, state: "unknown", kmLeft: 0, daysLeft: 0, byKm: false, text: "" };
    let haveKm = false;
    let haveDays = false;
    const last = parseIso(s.lastDate);
    if (s.intervalKm > 0 && s.lastKm >= 0 && currentKm >= 0) {
      st.kmLeft = Math.round(s.lastKm + s.intervalKm - currentKm);
      haveKm = true;
    }
    if (s.intervalMonths > 0 && last) {
      st.daysLeft = daysBetween(today, addMonths(last, s.intervalMonths));
      haveDays = true;
    }
    if (!haveKm && !haveDays) {
      st.text =
        last || s.lastKm >= 0
          ? t(G, "Kilometerstand unbekannt, beim nächsten Verbinden berechnet")
          : t(G, "Noch nicht eingetragen, wann es zuletzt gemacht wurde");
      out.push(st);
      continue;
    }
    // Whichever limit comes first decides. A kilometre is roughly worth a
    // day here; good enough to pick the closer one.
    st.byKm = haveKm && (!haveDays || Math.trunc(st.kmLeft / 40) < st.daysLeft);
    const over = (haveKm && st.kmLeft < 0) || (haveDays && st.daysLeft < 0);
    const soon = (haveKm && st.kmLeft < 1500) || (haveDays && st.daysLeft < 30);
    st.state = over ? "due" : soon ? "soon" : "ok";
    if (st.byKm) {
      st.text = st.kmLeft >= 0 ? t(G, "noch %1", distance(st.kmLeft)) : t(G, "seit %1 überfällig", distance(-st.kmLeft));
    } else if (st.daysLeft >= 60) {
      st.text = tn(G, "noch etwa %n Monat(e)", Math.trunc(st.daysLeft / 30));
    } else if (st.daysLeft >= 0) {
      st.text = tn(G, "noch %n Tag(e)", st.daysLeft);
    } else {
      st.text = tn(G, "seit %n Tag(en) überfällig", -st.daysLeft);
    }
    out.push(st);
  }
  const rank: Record<ServiceState, number> = { due: 0, soon: 1, ok: 2, unknown: 3 };
  return out
    .map((s, i) => ({ s, i }))
    .sort((a, b) => rank[a.s.state] - rank[b.s.state] || a.i - b.i)
    .map((x) => x.s);
}

export interface OdometerJump {
  earlier: string;
  earlierKm: number;
  later: string;
  laterKm: number;
}

// Odometer readings that went down between two checks: a hint, not proof.
export function odometerJumps(car: GarageCar): OdometerJump[] {
  const jumps: OdometerJump[] = [];
  let previous: GarageCheck | null = null;
  for (const c of carValue("Checks", car)) {
    if (c.odometerKm < 0) continue;
    // More than a kilometre back cannot be rounding.
    if (previous && c.odometerKm + 1 < previous.odometerKm) {
      jumps.push({ earlier: previous.when, earlierKm: previous.odometerKm, later: c.when, laterKm: c.odometerKm });
    }
    previous = c;
  }
  return jumps;
}

// Consumption between full tanks: litres per 100 km, -1 if not enough data.
export function fuelLogConsumption(car?: GarageCar): number {
  const fuel = car === undefined ? carValue("FuelLog") : carValue("FuelLog", car);
  return fuel ? fuelLogConsumptionOf(fuel) : -1;
}

// The whole garage as the JSON file of the Qt version, and back.
export function serialiseGarage(cars: GarageCar[] = garageStore.get().cars): string {
  const onDisk = assignIds(cars);
  return JSON.stringify({ version: 2, cars: onDisk }, null, 4);
}

// A car keeps its last ten scans of all control units.
export const MAX_SCANS = 10;

// The scans of a car and of a backup together: each time once, oldest first,
// and only the last ones, however many the file brings.
function joinScans(mine: GarageScan[], more: GarageScan[]): GarageScan[] {
  const times = new Set(mine.map((s) => s.when));
  return [...mine, ...more.filter((s) => !times.has(s.when))]
    .sort((a, b) => (a.when < b.when ? -1 : a.when > b.when ? 1 : 0))
    .slice(-MAX_SCANS);
}

// The override chains of a car as they are stored: a stage that does not fit
// is left out. The backend reads the file strictly, and one bad stage must not
// keep a whole backup from being read.
export function cleanChains(raw: unknown): Record<string, GarageChainStage[]> {
  const chains: Record<string, GarageChainStage[]> = {};
  if (!raw || typeof raw !== "object") return chains;
  const finite = (v: unknown, otherwise: number) => (typeof v === "number" && Number.isFinite(v) ? v : otherwise);
  for (const [target, list] of Object.entries(raw)) {
    if (!/^(pid|spn|val):./.test(target) || !Array.isArray(list)) continue;
    const ids = new Set<string>();
    const stages = (list as Partial<GarageChainStage>[]).flatMap((st): GarageChainStage[] => {
      if (!st || typeof st.id !== "string" || !st.id || ids.has(st.id)) return [];
      ids.add(st.id);
      const helpers = (Array.isArray(st.helpers) ? st.helpers : [])
        .filter((h) => typeof h?.name === "string" && h.name.trim() !== "" && typeof h.equation === "string")
        .map((h) => ({ name: h.name, equation: h.equation, ...(h.keepState === true ? { keepState: true } : {}) }));
      return [
        {
          id: st.id,
          owner: typeof st.owner === "string" && st.owner ? st.owner : "user",
          ...(typeof st.formula === "string" && st.formula ? { formula: st.formula } : {}),
          ...(helpers.length > 0 ? { helpers } : {}),
          ...(typeof st.source === "string" && /^(own|pack)\|/.test(st.source) ? { source: st.source } : {}),
          factor: finite(st.factor, 1),
          offset: finite(st.offset, 0),
          enabled: st.enabled !== false,
          ...(st.keepState === true ? { keepState: true } : {}),
          ...(st.standInMode === "always" || st.standInMode === "missing" ? { standInMode: st.standInMode } : {}),
        },
      ];
    });
    if (stages.length > 0) chains[target] = stages;
  }
  return chains;
}

// The backend reads the garage file strictly, so nothing of another kind may
// get into it from a backup.
function joinOwnValues(v: Partial<GarageOwnValues>): GarageOwnValues {
  const texts = (list: unknown): string[] => (Array.isArray(list) ? list.filter((x) => typeof x === "string") : []);
  const chains = cleanChains(v.chains);
  return {
    off: texts(v.off),
    along: texts(v.along),
    keep: texts(v.keep),
    ...(Object.keys(chains).length > 0 ? { chains } : {}),
    ...(v.collectFuelData === true ? { collectFuelData: true } : {}),
    ...(v.integratorOff === true ? { integratorOff: true } : {}),
  };
}

// The named lookup tables of a car, out of a backup: only tables of points
// [x, y] with finite numbers, as the backend reads them.
function lookupTables(v: unknown): Record<string, [number, number][]> | undefined {
  if (!v || typeof v !== "object" || Array.isArray(v)) return undefined;
  const out: Record<string, [number, number][]> = {};
  for (const [name, points] of Object.entries(v as Record<string, unknown>)) {
    if (!Array.isArray(points)) continue;
    const table: [number, number][] = [];
    for (const p of points) {
      if (!Array.isArray(p) || p.length !== 2 || !p.every((n) => typeof n === "number" && Number.isFinite(n))) break;
      table.push([p[0] as number, p[1] as number]);
    }
    if (table.length === points.length) out[name] = table;
  }
  return Object.keys(out).length > 0 ? out : undefined;
}

// How loading a backup treats each field of a car that is in the Garage
// already. One value of the car is restored: the backup value replaces the
// current one. Lists of records are joined: entries only in the backup are
// added. Lists of items the owner made are merged by the name or id of each
// item: items only in the backup are added, items only on the car stay, and an
// item in both comes from the backup. Identity and connection history keep
// what the car has.
type BackupLoading = "restore" | "union" | "merge" | "keep";

const BACKUP_LOADING = {
  name: "restore",
  description: "restore",
  note: "restore",
  bodyStyle: "restore",
  model: "restore",
  xrayModel: "restore",
  xrayModelTurned: "restore",
  tankLitres: "restore",
  tankSizeSource: "restore",
  "fuel_empty_reading_percent:012F": "restore",
  "fuel_reserve_below_empty_litres:012F": "restore",
  engineFuel: "restore",
  displacementLitres: "restore",
  fuelSource: "restore",
  boards: "merge",
  ownValues: "merge",
  lookupTables: "merge",
  fuel: "union",
  trips: "union",
  services: "union",
  checks: "union",
  scans: "union",
  limits: "union",
  usual: "union",
  repairs: "union",
  dedicatedAdapters: "union",
  cleared: "keep",
  connection: "keep",
  fingerprint: "keep",
  id: "keep",
  vin: "keep",
  vinSource: "keep",
  vinUnit: "keep",
  firstSeen: "keep",
  lastSeen: "keep",
} as const satisfies Record<keyof GarageCar, BackupLoading>;

type CarField = keyof typeof BACKUP_LOADING;
type FieldsLoadedAs<L extends BackupLoading> = { [F in CarField]: (typeof BACKUP_LOADING)[F] extends L ? F : never }[CarField];
type RestoreField = FieldsLoadedAs<"restore">;
type MergeField = FieldsLoadedAs<"merge">;

const fieldsLoadedAs = <L extends BackupLoading>(how: L): FieldsLoadedAs<L>[] =>
  (Object.keys(BACKUP_LOADING) as CarField[]).filter((f) => BACKUP_LOADING[f] === how) as FieldsLoadedAs<L>[];

const isFilledText = (v: unknown): boolean => typeof v === "string" && v !== "";

// The single values of a car that a backup restores, with the name each has
// in the access of car values and what counts as a valid value. A backup always
// writes the texts, also those that were empty when it was made: an empty one
// says nothing, and what the car has stays.
const RESTORE_FIELDS: Record<RestoreField, { name: CarValueName; valid: (v: unknown) => boolean }> = {
  name: { name: "Name", valid: isFilledText },
  description: { name: "Description", valid: isFilledText },
  note: { name: "Note", valid: isFilledText },
  bodyStyle: { name: "BodyStyle", valid: (v) => Number.isInteger(v) && (v as number) >= 0 },
  model: { name: "Model", valid: isFilledText },
  xrayModel: { name: "XrayModel", valid: isModelHere },
  xrayModelTurned: { name: "XrayModel", valid: (v) => typeof v === "boolean" },
  tankLitres: { name: "TankCapacity", valid: (v) => typeof v === "number" && Number.isFinite(v) && v > 0 },
  tankSizeSource: { name: "TankSizeSource", valid: (v) => v === "user" || v === "derived" },
  "fuel_empty_reading_percent:012F": { name: "FuelEmptyReading", valid: isEmptyReading },
  "fuel_reserve_below_empty_litres:012F": { name: "FuelReserveBelowEmpty", valid: isReserve },
  engineFuel: { name: "FuelType", valid: (v) => v === 1 || v === 2 },
  displacementLitres: { name: "Displacement", valid: (v) => typeof v === "number" && Number.isFinite(v) && v > 0 && v <= 8 },
  fuelSource: { name: "FuelSource", valid: (v) => cleanFuelSource(v) !== undefined },
};

const RESTORE_ORDER = fieldsLoadedAs("restore");
const MERGE_ORDER = fieldsLoadedAs("merge");

const MERGE_NAMES: Record<MergeField, CarValueName> = { boards: "Boards", ownValues: "OwnValues", lookupTables: "LookupTables" };

export type GarageRecordValue = number | string | boolean | undefined;

export interface GarageRecordChange {
  entry: number;
  car: string;
  carName: string;
  field: CarValueName;
  // The board, own value or lookup table that is replaced; absent for a single value.
  item?: string;
  before: GarageRecordValue;
  after: GarageRecordValue;
}

export interface GarageRecordNotice {
  carName: string;
  field: CarValueName;
  // full: the car has as many as it can hold.
  reason: "missing" | "invalid" | "full";
  // kept: the car keeps its value; unspecified: no usable value is left;
  // cleared: the source of the replaced tank size was removed.
  result: "kept" | "unspecified" | "cleared";
  // The boards that did not fit any more.
  items?: string[];
}

export interface GarageImportReport {
  changes: GarageRecordChange[];
  notices: GarageRecordNotice[];
  // The garage as it would be with the backup.
  cars?: GarageCar[];
}

// The valid single values of a car out of a backup, as the backup gives them.
function restoredValues(c: Partial<GarageCar>): Partial<GarageCar> {
  const out: Record<string, unknown> = {};
  for (const field of RESTORE_ORDER) {
    const value: unknown = c[field];
    if (!RESTORE_FIELDS[field].valid(value)) continue;
    if (field === "tankSizeSource" && !RESTORE_FIELDS.tankLitres.valid(c.tankLitres)) continue;
    if (field === "xrayModelTurned" && !RESTORE_FIELDS.xrayModel.valid(c.xrayModel)) continue;
    out[field] = field === "fuelSource" ? cleanFuelSource(value) : value;
  }
  return out as Partial<GarageCar>;
}

const sameChange = (a: GarageRecordChange, b: GarageRecordChange): boolean =>
  a.entry === b.entry &&
  a.car === b.car &&
  a.field === b.field &&
  a.item === b.item &&
  Object.is(a.before, b.before) &&
  Object.is(a.after, b.after);

function recordLabel(car: Partial<GarageCar>): string {
  if (typeof car.name === "string" && car.name !== "") return car.name;
  if (typeof car.description === "string" && car.description !== "") return car.description;
  if (typeof car.vin === "string" && car.vin !== "") return car.vin;
  return typeof car.id === "string" ? car.id : "";
}

function shownRecordValue(v: unknown): GarageRecordValue {
  if (v === undefined || v === null) return undefined;
  if (typeof v === "number" || typeof v === "string" || typeof v === "boolean") return v;
  return JSON.stringify(v);
}

// JSON with the keys of every object in one order, to compare stored values.
function stableJson(v: unknown): string {
  if (Array.isArray(v)) return "[" + v.map(stableJson).join(",") + "]";
  if (v && typeof v === "object") {
    const o = v as Record<string, unknown>;
    return (
      "{" +
      Object.keys(o)
        .filter((k) => o[k] !== undefined)
        .sort()
        .map((k) => JSON.stringify(k) + ":" + stableJson(o[k]))
        .join(",") +
      "}"
    );
  }
  return JSON.stringify(v) ?? "undefined";
}

const absent = (v: unknown): boolean => v === undefined || v === null || v === "";

// Reports values that a backup cannot restore.
function recordNotices(raw: Partial<GarageCar>, mine: GarageCar | null, carLabel: string, report: GarageImportReport): void {
  for (const field of RESTORE_ORDER) {
    // The turn belongs to the 3D model and is reported with it.
    if (field === "xrayModelTurned") continue;
    const value: unknown = raw[field];
    const def = RESTORE_FIELDS[field];
    const missing = absent(value);
    const validTank = RESTORE_FIELDS.tankLitres.valid(raw.tankLitres);
    if (def.valid(value) && (field !== "tankSizeSource" || validTank)) continue;
    const current: unknown = mine ? mine[field] : undefined;
    const hasCurrent = !absent(current);
    if (field === "tankSizeSource") {
      // Without a tank size in the backup, a missing source is the same gap.
      if (!validTank && missing) continue;
      const result = validTank ? sourceResult(raw, mine) : hasCurrent && mine?.tankLitres != null ? "kept" : "unspecified";
      if (missing && result === "unspecified") continue;
      report.notices.push({ carName: carLabel, field: def.name, reason: missing ? "missing" : "invalid", result });
      continue;
    }
    if (missing && !hasCurrent) continue;
    report.notices.push({ carName: carLabel, field: def.name, reason: missing ? "missing" : "invalid", result: hasCurrent ? "kept" : "unspecified" });
  }
  // Lists of items that the backup gives in a form that cannot be read.
  for (const field of MERGE_ORDER) {
    const value: unknown = raw[field];
    if (value === undefined || value === null) continue;
    if (mergeItems(field, value) !== undefined) continue;
    const hasCurrent = mine ? !absent(mine[field]) : false;
    report.notices.push({ carName: carLabel, field: MERGE_NAMES[field], reason: "invalid", result: hasCurrent ? "kept" : "unspecified" });
  }
}

// The source belongs to the tank size it describes.
function sourceResult(raw: Partial<GarageCar>, mine: GarageCar | null): GarageRecordNotice["result"] {
  if (!mine || mine.tankLitres == null || mine.tankSizeSource == null) return "unspecified";
  return mine.tankLitres === raw.tankLitres ? "kept" : "cleared";
}

interface MergeItem {
  key: string;
  label: string;
  value: unknown;
}

// The items of a merged list, each with its stable name or id; undefined when
// the list is given in a form that cannot be read.
function mergeItems(field: MergeField, value: unknown): MergeItem[] | undefined {
  if (field === "boards") {
    if (!Array.isArray(value)) return undefined;
    return value
      .filter((b): b is GarageBoard => !!b && typeof b === "object" && Array.isArray(b.tiles))
      .map((b, i, all) => {
        // A new board has no name, and two may have the same one: the first of
        // that name in the backup is the first on the car, and so on.
        const name = boardName(b);
        const nth = all.slice(0, i).filter((other) => boardName(other) === name).length;
        return { key: nth + ":" + name, label: name || t("caruspex::BoardPage", "Tafel %1", i + 1), value: b };
      });
  }
  if (field === "lookupTables") {
    if (!value || typeof value !== "object" || Array.isArray(value)) return undefined;
    const tables = lookupTables(value) ?? {};
    return Object.entries(tables).map(([name, points]) => ({ key: name, label: name, value: points }));
  }
  if (!value || typeof value !== "object" || Array.isArray(value)) return undefined;
  const own = joinOwnValues(value as Partial<GarageOwnValues>);
  const items: MergeItem[] = [];
  for (const ref of ownRefs(own)) {
    items.push({
      key: "ref:" + ref,
      label: ref,
      value: { off: own.off.includes(ref), along: own.along.includes(ref), keep: (own.keep ?? []).includes(ref) },
    });
  }
  for (const [target, stages] of Object.entries(own.chains ?? {})) items.push({ key: "chain:" + target, label: target, value: stages });
  // Older backups do not know these two, so only what is set counts.
  for (const key of FUEL_SWITCHES) if (own[key]) items.push({ key, label: key, value: true });
  return items;
}

const FUEL_SWITCHES = ["collectFuelData", "integratorOff"] as const;

const boardName = (b: GarageBoard): string => (typeof b.name === "string" ? b.name : "");

function ownRefs(own: GarageOwnValues): string[] {
  const refs: string[] = [];
  for (const ref of [...own.off, ...own.along, ...(own.keep ?? [])]) if (!refs.includes(ref)) refs.push(ref);
  return refs;
}

function hasItems(field: MergeField, current: unknown): boolean {
  if (current === undefined || current === null) return false;
  if (field === "ownValues") return true;
  return Object.keys(current as object).length > 0;
}

// The items of the backup for a merged list, cleaned; undefined when the
// backup has none or gives them in a form that cannot be read.
function backupItems(field: MergeField, raw: Partial<GarageCar>): MergeItem[] | undefined {
  const value: unknown = raw[field];
  if (value === undefined || value === null) return undefined;
  return mergeItems(field, value);
}

// The list of the car with the items of the backup merged in. With replace,
// an item in both comes from the backup; without it, such an item stays as
// the car has it. Items only in the backup are added either way. The items
// replaced from the backup are listed in changes.
function mergeList(
  entry: number,
  field: MergeField,
  raw: Partial<GarageCar>,
  mine: GarageCar,
  carName: string,
  changes: GarageRecordChange[] | null,
  replace: boolean,
  leftOut: string[] = [],
): unknown {
  const backup = backupItems(field, raw);
  const current: unknown = mine[field];
  if (!backup) return current;
  if (!hasItems(field, current)) {
    if (field === "boards") return backup.length > 0 ? backup.map((b) => b.value) : current;
    if (field === "lookupTables") return backup.length > 0 ? Object.fromEntries(backup.map((b) => [b.key, b.value])) : current;
    return withStandInsAsStages(joinOwnValues(raw.ownValues as Partial<GarageOwnValues>), legacyStandIns(raw.ownValues));
  }
  const mineItems = mergeItems(field, current) ?? [];
  const replaced = new Map<string, MergeItem>();
  const added: MergeItem[] = [];
  for (const item of backup) {
    const before = mineItems.find((m) => m.key === item.key);
    if (!before) {
      added.push(item);
      continue;
    }
    if (!replace || stableJson(before.value) === stableJson(item.value)) continue;
    replaced.set(item.key, item);
    changes?.push({
      entry,
      car: carKey(mine),
      carName,
      field: MERGE_NAMES[field],
      item: item.label,
      before: shownRecordValue(before.value),
      after: shownRecordValue(item.value),
    });
  }
  if (field === "boards") {
    // Boards past the last one that is shown would be gone with the next edit.
    const room = Math.max(0, MAX_BOARDS - mineItems.length);
    leftOut.push(...added.slice(room).map((a) => a.label));
    return [...mineItems.map((m) => replaced.get(m.key) ?? m), ...added.slice(0, room)].map((m) => m.value as GarageBoard);
  }
  if (field === "lookupTables") {
    const out: Record<string, [number, number][]> = { ...(current as Record<string, [number, number][]>) };
    for (const [key, item] of replaced) out[key] = item.value as [number, number][];
    for (const a of added) out[a.key] = a.value as [number, number][];
    return out;
  }
  const own = joinOwnValues(current as Partial<GarageOwnValues>);
  const out: GarageOwnValues = { off: [], along: [], keep: [] };
  const backupOwn = new Map(backup.filter((b) => b.key.startsWith("ref:")).map((b) => [b.key.slice(4), b.value as { off: boolean; along: boolean; keep: boolean }]));
  const refs = ownRefs(own);
  for (const a of added) if (a.key.startsWith("ref:")) refs.push(a.key.slice(4));
  for (const ref of refs) {
    const onCar = ownRefs(own).includes(ref);
    const fromBackup = replace || !onCar ? backupOwn.get(ref) : undefined;
    const flags = (onCar ? fromBackup : backupOwn.get(ref)) ?? { off: own.off.includes(ref), along: own.along.includes(ref), keep: (own.keep ?? []).includes(ref) };
    if (flags.off) out.off.push(ref);
    if (flags.along) out.along.push(ref);
    if (flags.keep) out.keep!.push(ref);
  }
  if (out.keep!.length === 0) delete out.keep;
  const chains = { ...own.chains };
  for (const item of [...replaced.values(), ...added]) if (item.key.startsWith("chain:")) chains[item.key.slice(6)] = item.value as GarageChainStage[];
  if (Object.keys(chains).length > 0) out.chains = chains;
  for (const key of FUEL_SWITCHES) if (own[key] || added.some((a) => a.key === key)) out[key] = true;
  if (field === "ownValues") return mergeLegacyStandIns(raw, mine, out, replace);
  return out;
}

/** A stand-in stage that came from the separate list of 0.42.0 or older, or
 *  was saved as a stand-in since: it keeps the original choice. */
const isListedStandInStage = (st: GarageChainStage): boolean => isStandInStage(st) && !!st.standInMode;

/** Merges the stand-ins of an old backup as 0.42.0 merged its separate list:
 *  a stand-in of the car stays unless the backup replaces it with one for the
 *  same PID, and a stand-in only in the backup is added. The result is then
 *  put into the merged chains as 0.42.0 ran it, as the first stage. */
function mergeLegacyStandIns(raw: Partial<GarageCar>, mine: GarageCar, merged: GarageOwnValues, replace: boolean): GarageOwnValues {
  // A backup in the current format keeps all its stand-ins in its chains, so
  // merging the chains is all there is: a chain of the car that the owner
  // replaced with the one of the backup does not bring its stand-in back.
  const backupOwn = raw.ownValues as { standIns?: unknown } | undefined;
  if (!backupOwn || !Array.isArray(backupOwn.standIns)) return merged;
  const backup = legacyStandIns(raw.ownValues);
  const localOwn = mine.ownValues;
  const local: LegacyStandIn[] = [];
  for (const [target, list] of Object.entries(localOwn?.chains ?? {})) {
    const pid = pidOfTarget(target);
    const st = Array.isArray(list) ? list.find(isListedStandInStage) : undefined;
    if (Number.isInteger(pid) && st?.source) local.push({ pid, value: st.source, always: st.standInMode === "always" });
  }
  if (backup.length === 0 && local.length === 0) return merged;
  const chains = { ...(merged.chains ?? {}) };
  const result: LegacyStandIn[] = [];
  for (const s of local) {
    const b = backup.find((x) => x.pid === s.pid);
    if (b && replace && (b.value !== s.value || b.always !== s.always)) {
      // The replaced stand-in of the car goes, unless the merged chain still
      // holds it from the backup's own chain.
      const target = pidTargetKey(s.pid);
      const backupChain = cleanChains((raw.ownValues as Partial<GarageOwnValues> | undefined)?.chains)[target];
      const keptByBackup = replace && !!backupChain && stableJson(chains[target]) === stableJson(backupChain);
      if (!keptByBackup && chains[target]) {
        const rest = chains[target]!.filter((st) => !(isListedStandInStage(st) && st.source === s.value));
        if (rest.length > 0) chains[target] = rest;
        else delete chains[target];
      }
      result.push(b);
    } else result.push(s);
  }
  for (const b of backup) if (!local.some((s) => s.pid === b.pid)) result.push(b);
  const out = withStandInsAsStages({ ...merged, chains }, result);
  if (out.chains && Object.keys(out.chains).length === 0) {
    const { chains: _chains, ...rest } = out;
    return rest;
  }
  return out;
}

function restoreCarSettings(
  entry: number,
  raw: Partial<GarageCar>,
  car: GarageCar,
  mine: GarageCar,
  report: GarageImportReport,
  mode: GarageImportMode,
): void {
  const carName = recordLabel(mine) || recordLabel(car);
  recordNotices(raw, mine, carName, report);
  const target = mine as unknown as Record<string, unknown>;
  const desired = restoredValues(raw) as Record<string, unknown>;
  if (desired.tankLitres !== undefined && desired.tankSizeSource === undefined) {
    if (mine.tankLitres === desired.tankLitres) {
      if (mine.tankSizeSource !== undefined) desired.tankSizeSource = mine.tankSizeSource;
    } else if (mine.tankSizeSource !== undefined) {
      desired.tankSizeSource = undefined;
    }
  }
  // The turn of the 3D model comes with the model.
  if (desired.xrayModel !== undefined && desired.xrayModelTurned === undefined) desired.xrayModelTurned = false;
  const changes: GarageRecordChange[] = [];
  const writes: RestoreField[] = [];
  for (const field of RESTORE_ORDER) {
    if (!Object.hasOwn(desired, field)) continue;
    const before: unknown = mine[field];
    const after = desired[field];
    const same =
      field === "fuelSource"
        ? stableJson(before) === stableJson(after)
        : Object.is(absent(before) ? undefined : before, absent(after) ? undefined : after);
    if (same) continue;
    if (field === "xrayModelTurned" && desired.xrayModel === undefined) continue;
    writes.push(field);
    // The turn is listed with its model when the model changes too.
    if (field === "xrayModelTurned" && mine.xrayModel !== desired.xrayModel) continue;
    // Filling a value that the car does not have replaces nothing. A source
    // without a tank size is not a value of its own.
    const sourceOnly = field === "tankSizeSource" && mine.tankLitres == null;
    const turnedOnly = field === "xrayModelTurned" && mine.xrayModel == null;
    const fills = absent(before) || sourceOnly || turnedOnly;
    if (!fills || (field === "tankSizeSource" && before == null && mine.tankLitres != null)) {
      changes.push({ entry, car: carKey(mine), carName, field: RESTORE_FIELDS[field].name, before: shownRecordValue(before), after: shownRecordValue(after) });
    }
  }
  for (const field of MERGE_ORDER) mergeList(entry, field, raw, mine, carName, changes, true);
  report.changes.push(...changes);
  const tankChanges = changes.filter((c) => c.field === "TankCapacity" || c.field === "TankSizeSource");
  const xrayChanges = changes.filter((c) => c.field === "XrayModel");
  const approved = (list: GarageRecordChange[]): boolean =>
    mode.preview === true || list.every((c) => mode.approved?.some((a) => sameChange(a, c)) ?? false);
  for (const field of writes) {
    const name = RESTORE_FIELDS[field].name;
    const relevant =
      field === "tankLitres" || field === "tankSizeSource"
        ? tankChanges
        : field === "xrayModel" || field === "xrayModelTurned"
          ? xrayChanges
          : changes.filter((c) => c.field === name && c.item === undefined);
    if (!approved(relevant)) continue;
    if (desired[field] === undefined || (field === "xrayModelTurned" && desired[field] === false)) delete target[field];
    else target[field] = desired[field];
  }
  for (const field of MERGE_ORDER) {
    const conflicts = changes.filter((c) => c.field === MERGE_NAMES[field] && c.item !== undefined);
    const leftOut: string[] = [];
    const next = mergeList(entry, field, raw, mine, carName, null, approved(conflicts), leftOut);
    if (leftOut.length > 0) report.notices.push({ carName, field: MERGE_NAMES[field], reason: "full", result: "kept", items: leftOut });
    if (next === undefined) delete target[field];
    else target[field] = next;
  }
}

interface GarageImportMode {
  preview?: boolean;
  approved?: readonly GarageRecordChange[];
  report?: GarageImportReport;
}

export function previewGarageImport(text: string): GarageImportReport {
  const report: GarageImportReport = { changes: [], notices: [] };
  readGarageImport(text, { preview: true, report });
  return report;
}

// What the owner loaded may replace values only as far as the owner confirmed
// exactly these changes.
export function importGarageWithReport(text: string, approved: readonly GarageRecordChange[] = []): { count: number; report: GarageImportReport } {
  // Check before writing: values that changed while the question was open
  // were not confirmed, and nothing of the file is loaded then.
  const current = previewGarageImport(text).changes;
  if (current.some((c) => !approved.some((a) => sameChange(a, c)))) {
    throw new GarageImportChanged();
  }
  const report: GarageImportReport = { changes: [], notices: [] };
  const count = readGarageImport(text, { approved, report });
  return { count, report };
}

export class GarageImportChanged extends Error {
  constructor() {
    super("The Garage changed while the backup was being loaded.");
  }
}

// The fuel level source of a backup, without positional keys.
function cleanFuelSource(raw: unknown): GarageFuelSource | undefined {
  if (!raw || typeof raw !== "object") return undefined;
  const s = raw as Partial<GarageFuelSource>;
  if (typeof s.request !== "string" || s.request === "") return undefined;
  const text = (v: unknown) => (typeof v === "string" ? v : "");
  const out: GarageFuelSource = {
    name: text(s.name),
    request: s.request,
    unit: text(s.unit),
    source: text(s.source),
    unconfirmed: s.unconfirmed === true,
    otherModels: s.otherModels === true,
    enabled: s.enabled !== false,
    needsConfirmation: s.needsConfirmation === true,
    standard: s.standard === true,
  };
  if (text(s.pack)) out.pack = s.pack;
  if (text(s.header)) out.header = s.header;
  if (text(s.response)) out.response = s.response;
  return out;
}

// What the owner said about a car and how it was connected, out of a backup.
// The file may come from anywhere: a wrong type would make the backend refuse
// the whole garage, and a path on another computer would be asked for.
function ownWords(c: Partial<GarageCar>): Partial<GarageCar> {
  const out: Partial<GarageCar> = {};
  const text = (v: unknown): v is string => typeof v === "string" && v !== "";
  if (text(c.model)) out.model = c.model;
  if (text(c.vinUnit)) out.vinUnit = c.vinUnit;
  if (isModelHere(c.xrayModel)) {
    out.xrayModel = c.xrayModel;
    if (c.xrayModelTurned === true) out.xrayModelTurned = true;
  }
  const way = c.connection;
  if (way && REMEMBERED_KINDS.includes(way.kind) && text(way.device) && isWayHere(way)) {
    const count = (v: unknown): v is number => Number.isInteger(v) && (v as number) > 0;
    out.connection = {
      kind: way.kind,
      device: way.device,
      ...(count(way.baud) ? { baud: way.baud } : {}),
      ...(count(way.kinds) ? { kinds: way.kinds } : {}),
      ...(text(way.protocol) ? { protocol: way.protocol } : {}),
      ...(text(way.name) ? { name: way.name } : {}),
      ...(text(way.adapter) ? { adapter: way.adapter } : {}),
      ...(text(way.when) ? { when: way.when } : {}),
    };
  }
  if (c.fingerprint && typeof c.fingerprint === "object") {
    const fp = cleanFingerprint(c.fingerprint);
    if (fp) out.fingerprint = fp;
  }
  const tables = lookupTables(c.lookupTables);
  if (tables) out.lookupTables = tables;
  const fs = cleanFuelSource(c.fuelSource);
  if (fs) out.fuelSource = fs;
  if (Array.isArray(c.dedicatedAdapters)) {
    const adapters: AdapterKey[] = c.dedicatedAdapters
      .filter((a): a is AdapterKey => !!a && text(a.kind) && text(a.device))
      .map((a) => ({ kind: a.kind, device: a.device }));
    if (adapters.length > 0) out.dedicatedAdapters = adapters;
  }
  return out;
}

// What faults were in the end, out of a backup.
function answers(list: Partial<GarageRepair>[] | undefined): Pick<GarageCar, "repairs"> {
  const text = (v: unknown): v is string => typeof v === "string" && v !== "";
  if (!Array.isArray(list)) return {};
  const repairs = list.flatMap((r): GarageRepair[] => {
    if (!r || !text(r.when) || !text(r.code) || !text(r.part)) return [];
    const { when, code, part, note, brand, model, year, back } = r;
    return [
      {
        when,
        code,
        part,
        ...(text(note) ? { note } : {}),
        ...(text(brand) ? { brand } : {}),
        ...(text(model) ? { model } : {}),
        ...(Number.isInteger(year) ? { year } : {}),
        ...(r.holds === true ? { holds: true } : {}),
        ...(text(back) ? { back } : {}),
        ...(r.shared === true ? { shared: true } : {}),
      },
    ];
  });
  return repairs.length > 0 ? { repairs: joinRepairs([], repairs) } : {};
}

const MAX_REPAIRS = 100;

// Oldest first, each once, never more than a file should hold.
export function joinRepairs(mine: GarageRepair[] = [], more: GarageRepair[] = []): GarageRepair[] {
  const all = [...mine];
  for (const r of more) if (!all.some((m) => m.when === r.when && m.code === r.code)) all.push(r);
  return all.sort((a, b) => (a.when < b.when ? -1 : a.when > b.when ? 1 : 0)).slice(-MAX_REPAIRS);
}

// The last clearing out of a backup, with the same care.
function clearing(c: Partial<GarageCleared> | undefined): Pick<GarageCar, "cleared"> {
  const text = (v: unknown): v is string => typeof v === "string" && v !== "";
  if (!c || !text(c.when) || !Array.isArray(c.codes)) return {};
  const codes = c.codes
    .filter((x) => x && text(x.code))
    .map((x) => ({ code: x.code, text: text(x.text) ? x.text : "", ...(text(x.back) ? { back: x.back } : {}) }));
  return codes.length > 0 ? { cleared: { when: c.when, codes } } : {};
}

// The monitors by their English names (monitor_key in caruspex-data). Older
// versions saved them in the language the app had then, and after a change of
// it no car without a VIN was recognised any more.
const MONITOR_KEYS: Record<string, string> = {
  Verbrennungsaussetzer: "Misfire",
  Kraftstoffsystem: "Fuel system",
  Bauteilüberwachung: "Comprehensive components",
  Katalysator: "Catalyst",
  Katalysatorheizung: "Heated catalyst",
  Tankentlüftung: "Evaporative system",
  Sekundärluft: "Secondary air system",
  Klimaanlage: "A/C refrigerant",
  Lambdasonde: "Oxygen sensor",
  Lambdasondenheizung: "Oxygen sensor heater",
  Abgasrückführung: "EGR system",
  "EGR and VVT system": "EGR system",
  "Oxidationskatalysator (NMHC)": "NMHC catalyst",
  "Stickoxid-Nachbehandlung (SCR)": "NOx aftertreatment (SCR)",
  Ladedruck: "Boost pressure",
  Abgassensor: "Exhaust gas sensor",
  Partikelfilter: "Particulate filter",
};

function cleanFingerprint(raw: CarFingerprint): CarFingerprint | undefined {
  const out: CarFingerprint = {};
  const str = (v: unknown): v is string => typeof v === "string" && v !== "";
  const strList = (v: unknown): string[] | undefined => {
    if (!Array.isArray(v)) return undefined;
    const clean = v.filter(str);
    return clean.length > 0 ? clean : undefined;
  };
  if (str(raw.vinSource)) out.vinSource = raw.vinSource;
  if (str(raw.ecuSerial)) out.ecuSerial = raw.ecuSerial;
  if (str(raw.calid)) out.calid = raw.calid;
  if (str(raw.cvn)) out.cvn = raw.cvn;
  if (str(raw.partNumber)) out.partNumber = raw.partNumber;
  if (str(raw.softwareVersion)) out.softwareVersion = raw.softwareVersion;
  if (str(raw.hardwareVersion)) out.hardwareVersion = raw.hardwareVersion;
  const bitmaps = strList(raw.pidBitmaps);
  if (bitmaps) out.pidBitmaps = bitmaps;
  const addrs = strList(raw.ecuAddresses);
  if (addrs) out.ecuAddresses = addrs;
  const mons = strList(raw.supportedMonitors);
  if (mons) out.supportedMonitors = [...new Set(mons.map((m) => MONITOR_KEYS[m] ?? m))].sort();
  if (typeof raw.compressionIgnition === "boolean") out.compressionIgnition = raw.compressionIgnition;
  if (str(raw.o2Layout)) out.o2Layout = raw.o2Layout;
  if (str(raw.protocol)) out.protocol = raw.protocol;
  if (Number.isInteger(raw.obdStandard) && (raw.obdStandard as number) >= 0 && (raw.obdStandard as number) <= 255) {
    out.obdStandard = raw.obdStandard;
  }
  if (Number.isInteger(raw.fuelType) && (raw.fuelType as number) >= 0 && (raw.fuelType as number) <= 255) {
    out.fuelType = raw.fuelType;
  }
  if (str(raw.ecuName)) out.ecuName = raw.ecuName;
  return Object.keys(out).length > 0 ? out : undefined;
}

// Merges by id (or VIN for legacy backups). For a car that exists already,
// BACKUP_LOADING says how each field is loaded: single values are restored,
// lists are joined or merged by item, and identity and connection history keep
// what the car has. A value or item of the car is replaced only when the owner
// confirmed it. Nothing is removed but scans past the last ten.
// Returns the number of cars, or throws with the parse error.
export function importGarage(text: string): number {
  return readGarageImport(text, {});
}

function readGarageImport(text: string, mode: GarageImportMode): number {
  const doc = JSON.parse(text) as { cars?: Partial<GarageCar>[] };
  const report = mode.report ?? { changes: [], notices: [] };
  const rawCars = (doc.cars ?? []).filter((c) => (typeof c.id === "string" && c.id !== "") || (typeof c.vin === "string" && c.vin !== ""));
  const incoming: GarageCar[] = rawCars
    .map((c) => {
      const vin = typeof c.vin === "string" ? c.vin : "";
      const rawId = typeof c.id === "string" ? c.id : "";
      const legacy = vin !== "" && (rawId === "" || rawId.toUpperCase() === vin.toUpperCase());
      const vinSource = typeof c.vinSource === "string" && c.vinSource !== "" ? c.vinSource : legacy ? "obd" : "";
      return {
        id: rawId,
        vin,
        ...(vinSource ? { vinSource } : {}),
        name: c.name ?? "",
        description: c.description ?? "",
        bodyStyle: c.bodyStyle ?? 0,
        note: c.note ?? "",
        firstSeen: c.firstSeen ?? "",
        lastSeen: c.lastSeen ?? "",
        checks: c.checks ?? [],
        trips: c.trips ?? [],
        fuel: (c.fuel ?? []).sort(fuelOrder),
        services: (c.services ?? []).map((s) => ({ ...s, id: s.id || uuid() })),
        ...(c.scans?.length ? { scans: joinScans([], c.scans) } : {}),
        ...(Array.isArray(c.boards) && c.boards.length ? { boards: c.boards } : {}),
        ...(c.ownValues && typeof c.ownValues === "object" ? { ownValues: withStandInsAsStages(joinOwnValues(c.ownValues), legacyStandIns(c.ownValues)) } : {}),
        ...(c.limits?.times?.length ? { limits: joinLimits({ times: [], tests: [] }, c.limits) } : {}),
        ...(Array.isArray(c.usual) && c.usual.length ? { usual: joinUsual([], c.usual) } : {}),
        ...ownWords(c),
        ...restoredValues(c),
        ...clearing(c.cleared),
        ...answers(c.repairs),
      };
    });
  const assigned = assignIds(incoming);
  const cars = assignIds(structuredClone(garageStore.get().cars));
  let count = 0;
  const claimed = new Set<GarageCar>();
  for (const [entry, car] of assigned.entries()) {
    const raw = rawCars[entry]!;
    let mine = cars.find((c) => (carKey(c) === carKey(car) || sameObdVin(c, car)) && !contradicts(c, car));
    if (!mine) {
      // Two devices can give the same car different ids: a car created blank
      // gets a random id, and keeps it after it learns its fingerprint. When
      // the car has a deterministic identity (a detected VIN or a fingerprint),
      // merge it with the one local car of that identity, unless either side
      // holds two cars of that identity (then the ids tell them apart).
      const seed = identitySeed(car.vin, car.vinSource, car.fingerprint);
      if (seed) {
        const sameIdentity = (c: GarageCar) =>
          identitySeed(c.vin, c.vinSource, c.fingerprint) === seed && !contradicts(c, car);
        const local = cars.filter((c) => !claimed.has(c) && sameIdentity(c));
        const incomingSame = assigned.filter(sameIdentity);
        if (local.length === 1 && incomingSame.length === 1) mine = local[0];
      }
    }
    if (mine) claimed.add(mine);
    if (!mine) {
      const used = new Set(cars.map((c) => carKey(c)));
      if (used.has(carKey(car))) {
        const seed = identitySeed(car.vin, car.vinSource, car.fingerprint) ?? "caruspex-id:" + carKey(car);
        car.id = allocateId(seed, used);
      }
      recordNotices(raw, null, recordLabel(car) || carKey(car), report);
      cars.push(withFuelSourceStage(car));
      count++;
      continue;
    }
    for (const c of car.checks) if (!mine.checks.some((m) => m.when === c.when)) mine.checks.push(c);
    mine.checks.sort((a, b) => (a.when < b.when ? -1 : a.when > b.when ? 1 : 0));
    for (const tr of car.trips) if (!mine.trips.some((m) => m.start === tr.start)) mine.trips.push(tr);
    for (const f of car.fuel)
      if (!mine.fuel.some((m) => m.date === f.date && Math.abs(m.odometerKm - f.odometerKm) < 0.5)) mine.fuel.push(f);
    mine.fuel.sort(fuelOrder);
    // Every car starts with the same plan under ids of its own: the same
    // title is the same service.
    for (const s of car.services) {
      const same = mine.services.find((m) => m.id === s.id || m.title === s.title);
      if (!same) mine.services.push(s);
      else if (!same.lastDate && same.lastKm < 0) {
        same.lastDate = s.lastDate;
        same.lastKm = s.lastKm;
      }
    }
    if (car.scans) mine.scans = joinScans(mine.scans ?? [], car.scans);
    if (car.limits) mine.limits = joinLimits(mine.limits, car.limits);
    if (car.usual) mine.usual = joinUsual(mine.usual, car.usual);
    if (car.cleared && car.cleared.when > (mine.cleared?.when ?? "")) mine.cleared = car.cleared;
    if (car.repairs) mine.repairs = joinRepairs(mine.repairs, car.repairs);
    restoreCarSettings(entry, raw, car, mine, report, mode);
    Object.assign(mine, withFuelSourceStage(mine));
    if (car.connection) mine.connection ??= car.connection;
    if (car.fingerprint) mine.fingerprint = mergeFingerprint(mine.fingerprint, car.fingerprint);
    if (car.dedicatedAdapters?.length) {
      const existing = mine.dedicatedAdapters ?? [];
      for (const a of car.dedicatedAdapters) {
        if (!existing.some((e) => e.kind === a.kind && e.device === a.device)) existing.push(a);
      }
      mine.dedicatedAdapters = existing;
    }
    count++;
  }
  if (mode.preview) report.cars = cars;
  else commit(cars);
  return count;
}
