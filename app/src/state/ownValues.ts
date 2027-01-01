// What the owner set for the imported values and the ones of the packs: which
// are never asked, which are read along with every measurement, and which
// stand in for a standard PID. Kept with the car in the garage; a car that is
// not in it has one set for this device. The backend gets it by the keys of
// this start (worker/own_values.rs).
import { carFormulaData, carValue, useCarValue } from "./carAccess";
import { useMemo } from "react";
import { call, on } from "../api";
import type { CustomRow, GarageChainStage, GarageOwnValues, PidInfo, PidPackInfo } from "../api";
import { toast } from "../components/Toast";
import { t } from "../i18n";
import { conversion } from "../lib/convertUnit";
import { createStore, useStore } from "../lib/store";
import { ownRef, packRef } from "./boards";
import { carKey, changeCar, cleanChains, garageStore, isMirroredStandIn, isStandInStage, pidOfTarget, setOwnValues, useGarage, withStandInMirrors } from "./garage";
import { readAlong } from "./liveRun";
import { session, useSession } from "./session";

export interface StandIn {
  // The standard PID, and the value read for it (ownRef or packRef).
  pid: number;
  value: string;
  // Also when the car has the PID.
  always: boolean;
}

export type ChainStage = GarageChainStage;

export interface OwnValues {
  // ownRef, packRef, or packOff for a whole pack.
  off: string[];
  along: string[];
  standIns: StandIn[];
  // Ordered override chains per target key (e.g. "pid:012F", "spn:185").
  chains: Record<string, ChainStage[]>;
  // Goes on with its total or mean at the next measurement.
  keep: string[];
  // Collect fuel and distance data in the background for this car.
  collectFuelData?: boolean;
  // The shared fuel and distance integrator is switched off for this car.
  integratorOff?: boolean;
}

const NONE: OwnValues = { off: [], along: [], standIns: [], chains: {}, keep: [] };

// A whole pack in one word: some have hundreds of values.
export const packOff = (pack: string): string => `pack|${pack}`;

/** The name a row is kept under: keys are given anew with every start. */
export const refOf = (row: CustomRow): string => (row.pack ? packRef(row.pack, row) : ownRef(row));

// From the garage file or the storage of the browser: whatever does not fit
// is left out.
export function cleanOwnValues(raw: unknown): OwnValues {
  const from = (raw ?? {}) as Partial<GarageOwnValues>;
  const refs = (list: unknown): string[] =>
    Array.isArray(list) ? [...new Set(list.filter((v): v is string => typeof v === "string" && /^(own|pack)\|/.test(v)))] : [];
  return {
    off: refs(from.off),
    along: refs(from.along),
    keep: refs(from.keep),
    chains: cleanChains(from.chains),
    standIns: pendingStandIns(from),
    ...(from.collectFuelData === true ? { collectFuelData: true } : {}),
    ...(from.integratorOff === true ? { integratorOff: true } : {}),
  };
}

// Compatibility copies of chain stages are for older apps; the stages themselves are what this app reads.
function pendingStandIns(from: Partial<GarageOwnValues>): StandIn[] {
  const pids = new Set<number>();
  const chains = cleanChains(from.chains);
  return (Array.isArray(from.standIns) ? from.standIns : []).flatMap((s) => {
    if (!Number.isInteger(s?.pid) || typeof s.value !== "string" || !/^(own|pack)\|/.test(s.value) || pids.has(s.pid) || isMirroredStandIn(s, chains)) return [];
    pids.add(s.pid);
    return [{ pid: s.pid, value: s.value, always: s.always === true }];
  });
}

export const isOff = (values: OwnValues, row: CustomRow): boolean =>
  values.off.includes(refOf(row)) || (row.pack !== "" && values.off.includes(packOff(row.pack)));

/** The values of a pack to choose from: one that a built-in pack has as well
 *  is only offered there, unless the owner has set something for it here. */
export function toOffer(values: OwnValues, rows: readonly CustomRow[]): CustomRow[] {
  const chainSources = Object.values(values.chains).flatMap((list) => list.flatMap((s) => (s.source ? [s.source] : [])));
  const set = new Set([...values.along, ...values.keep, ...values.standIns.map((s) => s.value), ...chainSources]);
  return rows.filter((r) => !r.twin || set.has(refOf(r)));
}

/** Switches one value; `pack` are all values of its pack. */
export function switchValue(values: OwnValues, row: CustomRow, on: boolean, pack: readonly CustomRow[] = []): OwnValues {
  const ref = refOf(row);
  let off = values.off.filter((r) => r !== ref);
  if (!on) off.push(ref);
  else if (row.pack && off.includes(packOff(row.pack))) {
    // One of a pack that was off as a whole: the others stay off.
    off = off.filter((r) => r !== packOff(row.pack));
    off.push(...pack.map(refOf).filter((r) => r !== ref && !off.includes(r)));
  }
  return { ...values, off };
}

/** Switches a whole pack, or everything that was imported. */
export function switchAll(values: OwnValues, rows: readonly CustomRow[], on: boolean): OwnValues {
  const refs = new Set(rows.map(refOf));
  const packs = new Set(rows.filter((r) => r.pack).map((r) => packOff(r.pack)));
  const off = values.off.filter((r) => !refs.has(r) && !packs.has(r));
  if (!on) off.push(...(packs.size > 0 ? packs : refs));
  return { ...values, off };
}

// --- Where it is kept ---------------------------------------------------------------

const KEY = "caruspex.ownValues";

function load(): OwnValues {
  try {
    return cleanOwnValues(JSON.parse(localStorage.getItem(KEY) ?? "null"));
  } catch {
    return NONE;
  }
}

const loose = createStore<{ values: OwnValues }>({ values: load() });

const storedOf = (carId: string) => (carId ? garageStore.get().cars.find((c) => carKey(c) === carId) : undefined);

function save(carId: string, values: OwnValues): void {
  if (storedOf(carId)) {
    setOwnValues(carId, values);
    return;
  }
  loose.set({ values });
  try {
    localStorage.setItem(KEY, JSON.stringify(withStandInMirrors(values)));
  } catch {
    // Without storage they only last for this session.
  }
}

/** Whether the connected car is in the garage: only then there is somewhere
 *  to keep what a value holds. */
export const useKeeps = (): boolean => {
  const carId = useSession((s) => s.carId || s.vin);
  return useGarage((s) => carId !== "" && s.cars.some((c) => carKey(c) === carId));
};

/** What is set for the connected car, and how to change it. */
export function useOwnValues(): [OwnValues, (values: OwnValues) => void] {
  const carId = useSession((s) => s.carId || s.vin);
  const stored = useGarage((s) => (carId ? s.cars.find((c) => carKey(c) === carId) : undefined));
  const here = useStore(loose, (s) => s.values);
  const own = useCarValue("OwnValues");
  const kept = useMemo(() => cleanOwnValues(own), [own]);
  return [stored ? kept : here, (values) => save(carId, values)];
}

// --- The imported values ------------------------------------------------------------

const imported = createStore<{ rows: CustomRow[] }>({ rows: [] });

export const useImported = (): CustomRow[] => useStore(imported, (s) => s.rows);

/** Reads the list again: after an import, a removal, or for another car,
 *  whose alarm others of them can set off. */
export async function loadImported(): Promise<void> {
  const generationId = session.get().identity?.generation?.id ?? null;
  const rows = await call("user_custom_pids", { generationId }).catch(() => null);
  if (rows) imported.set({ rows });
}

// --- For the backend ------------------------------------------------------------------

let table: Promise<PidInfo[]> | null = null;
let packs: { car: string; rows: Promise<CustomRow[]> } | null = null;

// The values of the packs, only fetched when something is set for one.
export function loadPackSources(): Promise<CustomRow[]> {
  return packRows();
}

function packRows(): Promise<CustomRow[]> {
  const { identity } = session.get();
  const generationId = identity?.generation?.id ?? null;
  const year = identity?.year ?? 0;
  const car = `${generationId} ${year}`;
  if (packs?.car !== car) {
    const none: PidPackInfo[] = [];
    const own = generationId === null ? none : call("obdb_packs", { generationId, year }).catch(() => none);
    packs = {
      car,
      rows: Promise.all([call("pid_packs").catch(() => none), own]).then((lists) => lists.flat().flatMap((p) => p.values)),
    };
  }
  return packs.rows;
}

// Automatic migration changes only the stand-ins and chains it touched.
// Other stored settings, including entries this version cannot read, remain.
function saveMigration(carId: string, before: OwnValues, after: OwnValues): void {
  if (!storedOf(carId)) {
    save(carId, after);
    return;
  }
  changeCar(carId, (car) => {
    const raw = carValue("OwnValues", car);
    const chains: Record<string, ChainStage[]> = { ...(raw?.chains ?? {}) };
    for (const target of new Set([...Object.keys(before.chains), ...Object.keys(after.chains)])) {
      if (before.chains[target] === after.chains[target]) continue;
      const original = Array.isArray(raw?.chains?.[target]) ? raw!.chains![target]! : [];
      const readable = cleanChains({ [target]: original })[target] ?? [];
      // Keep damaged stored stages as stored; the interface does not rewrite them.
      const damaged = original.filter((st, i) => {
        if (!st || typeof st.id !== "string" || !st.id) return true;
        return original.findIndex((other) => other?.id === st.id) !== i;
      });
      const next = [...(after.chains[target] ?? []), ...(readable.length < original.length ? damaged : [])];
      if (next.length > 0) chains[target] = next;
      else delete chains[target];
    }
    const removed = before.standIns.filter((s) => !after.standIns.includes(s));
    const standIns = (Array.isArray(raw?.standIns) ? raw!.standIns : []).filter((s) => {
      if (!s || s.mirrored) return true;
      const at = removed.findIndex((r) => r.pid === s.pid && r.value === s.value && r.always === (s.always === true));
      if (at < 0) return true;
      removed.splice(at, 1);
      return false;
    });
    const next = withStandInMirrors({ off: [], along: [], ...(raw ?? {}), standIns, chains });
    return { ...car, ownValues: next };
  });
}

let turn = 0;
let sent = "";

async function tellBackend(): Promise<void> {
  const mine = ++turn;
  const { carId, vin } = session.get();
  const car = storedOf(carId || vin);
  const initial = car ? cleanOwnValues(carValue("OwnValues", car)) : loose.get().values;
  let values = initial;
  const fuel = carValue("FuelSource", car);
  const activeFuel = !!(fuel && fuel.enabled && !fuel.needsConfirmation && !fuel.standard && fuel.pack);
  const chainSources = Object.values(values.chains).flatMap((list) => list.flatMap((s) => (s.source ? [s.source] : [])));
  const refs = [...values.off, ...values.along, ...values.keep, ...values.standIns.map((s) => s.value), ...chainSources];
  const rows = [...imported.get().rows, ...(refs.some((r) => r.startsWith("pack|")) || activeFuel ? await packRows() : [])];
  const pids = values.standIns.length > 0 ? await (table ??= call("pid_table")) : [];
  const fuelStandIn = activeFuel ? (await import("./fuelSourceState")).fuelStandIn : undefined;
  const hasFuelStage = !!values.chains["pid:012F"]?.some((st) => st.owner === "fuel_detect");
  const editing = values.standIns.length > 0 || (car && (activeFuel || hasFuelStage)) ? await import("./chainEditing") : undefined;
  // Nothing below may wait: a later turn would then speak first, and the
  // backend would keep the car from before.
  if (mine !== turn) return;
  const carPids = session.get().carPids;
  const fuelRow = fuel && fuel.pack
    ? rows.find(
        (r) =>
          r.pack === fuel.pack &&
          r.request.toUpperCase() === fuel.request.toUpperCase() &&
          (!fuel.header || r.header.toUpperCase() === fuel.header.toUpperCase()) &&
          (!fuel.name || r.name === fuel.name || (r.shortNameEn ?? r.shortName) === fuel.name),
      )
    : undefined;
  if (editing) {
    if (values.standIns.length > 0) values = editing.migrateStandInsToChains(values, rows, pids, carPids);
    if (car && (fuel || hasFuelStage)) {
      const existingFuel = values.chains["pid:012F"]?.find((st) => st.owner === "fuel_detect");
      const sourceRef = fuelRow
        ? refOf(fuelRow)
        : (!activeFuel && existingFuel?.source) || (fuel && fuel.pack && fuel.request ? ["pack", fuel.pack, fuel.header ?? "", fuel.request, fuel.name ?? ""].join("|") : "");
      values = editing.syncFuelSourceChain(values, fuel, sourceRef);
    }
    if (values !== initial && (!car || (!garageStore.get().locked && garageStore.get().loaded))) {
      const current = storedOf(carId || vin);
      const same = car
        ? current && carValue("OwnValues", current) === carValue("OwnValues", car) && carValue("FuelSource", current) === fuel
        : !current && loose.get().values === initial;
      if (!same) return;
      saveMigration(carId || vin, initial, values);
    }
  }
  const byRef = new Map(rows.map((r) => [refOf(r), r]));
  const free = (ref: string) => {
    const row = byRef.get(ref);
    return row && !row.alarm && !isOff(values, row) ? row : undefined;
  };
  const off = rows.filter((r) => isOff(values, r)).map((r) => r.key);
  let standIns = values.standIns.flatMap(({ pid, value, always }) => {
    const row = free(value);
    const info = pids.find((p) => p.key === pid);
    const by = row && info && !info.isText ? conversion(row.unit, info.unit) : null;
    return row && by ? [{ pid, key: row.key, always, ...by }] : [];
  });
  readAlong(values.along.flatMap((ref) => free(ref)?.key ?? []));
  const keep = car ? values.keep.flatMap((ref) => byRef.get(ref)?.key ?? []) : [];
  if (fuelStandIn && fuel) {
    // An unsupported or unresolved detected source keeps its previous runtime path only if no stage was saved.
    if (!values.chains["pid:012F"]?.some((st) => st.owner === "fuel_detect") && !values.chains["pid:012F"]?.some(isStandInStage)) {
      const standIn = fuelStandIn(fuel, carValue("TankCapacity", car), fuelRow?.key ?? 0);
      if (standIn && !standIns.some((s) => s.pid === 0x2f)) standIns.push(standIn);
    }
  }
  const lookupTables = carValue("LookupTables", car) ?? {};
  // The settings of the car, for car{TankCapacity} and the tiles that show
  // them. Only the car in the garage: another car has none stored.
  const settings = car
    ? {
        tankLitres: carValue("TankCapacity", car) ?? null,
        engineFuel: carValue("FuelType", car) ?? null,
        displacementLitres: carValue("Displacement", car) ?? null,
        fuelEmptyReadingPercent: carValue("FuelEmptyReading", car) ?? null,
        fuelReserveBelowEmptyLitres: carValue("FuelReserveBelowEmpty", car) ?? null,
      }
    : { tankLitres: null, engineFuel: null, displacementLitres: null, fuelEmptyReadingPercent: null, fuelReserveBelowEmptyLitres: null };
  const chains: Record<string, { id: string; owner: string; formula: string; key: number; factor: number; offset: number; enabled: boolean }[]> = {};
  for (const [target, list] of Object.entries(values.chains)) {
    chains[target] = list.map((st) => {
      const row = st.source ? free(st.source) : undefined;
      const pid = pidOfTarget(target);
      let enabled = st.enabled;
      if (st.standInMode === "missing" && Number.isInteger(pid) && carPids.length > 0) enabled = !carPids.includes(pid);
      let unresolved: { pack: string; header: string; request: string; name: string } | undefined;
      if (target === "pid:012F" && st.owner === "fuel_detect" && fuel) {
        const manual =
          list.some((s) => isStandInStage(s) && !!s.source && !!free(s.source)) ||
          standIns.some((s) => s.pid === 0x2f);
        enabled = activeFuel && !manual;
        // A pack of another model may only be known to the backend.
        if (activeFuel && !fuelRow) {
          const backendFuel = fuelStandIn?.(fuel, carValue("TankCapacity", car), 0);
          const offFuel = values.off.includes(packOff(fuel.pack ?? "")) || (!!st.source && values.off.includes(st.source));
          if (backendFuel && !offFuel) {
            unresolved = { pack: fuel.pack ?? "", header: fuel.header ?? "", request: fuel.request, name: fuel.name ?? "" };
          }
        }
        // Without a tank size the detected fuel level is unavailable.
        if (!fuelStandIn?.(fuel, carValue("TankCapacity", car), row?.key ?? 0)) enabled = false;
      }
      return {
        id: st.id,
        owner: st.owner,
        formula: st.formula ?? "",
        helpers: (st.helpers ?? []).map((h) => ({ name: h.name, equation: h.equation, keepState: !!h.keepState })),
        key: row?.key ?? 0,
        pack: row?.pack ?? unresolved?.pack ?? "",
        header: row?.header ?? unresolved?.header ?? "",
        request: row?.request ?? unresolved?.request ?? "",
        name: row?.name ?? unresolved?.name ?? "",
        factor: st.factor,
        offset: st.offset,
        enabled,
        keepState: !!st.keepState,
      };
    });
  }
  // Fuel and distance data of this car: background collection, the shared
  // integrator, and the mixed-tank price (or the typed trip price).
  const logged = (await import("./fuelPrice")).tankPrice(car);
  const typed = (await import("./tripSetup")).loadPrice();
  const derivedValues = car ? (await import("./garageTotals")).carDerivedValues(car) : {};
  const fuelPrice = logged?.perLitre ?? (typed > 0 ? typed : null);
  if (mine !== turn) return;
  const payload = {
    off,
    standIns,
    chains,
    keep,
    car: car ? carKey(car) : "",
    lookupTables,
    ...settings,
    carData: car ? carFormulaData(car) : {},
    derivedValues,
    collectFuelData: !!values.collectFuelData,
    integratorOn: !values.integratorOff,
    fuelPricePerLitre: fuelPrice,
  };
  const text = JSON.stringify(payload);
  if (text === sent) return;
  sent = text;
  await call("set_own_values", { values: payload }).catch(() => (sent = ""));
}

export function startOwnValues(): void {
  sent = JSON.stringify({ off: [], standIns: [], keep: [], car: "", lookupTables: {} });
  const tell = () => void tellBackend();
  let seen: unknown[] = [];
  const check = () => {
    const { carId, vin, identity } = session.get();
    const generation = identity?.generation?.id ?? null;
    const stored = storedOf(carId || vin);
    const now = [carId || vin, generation, identity?.year ?? 0, stored, loose.get().values, imported.get().rows, session.get().carPids];
    if (now.every((v, i) => v === seen[i])) return;
    const otherCar = seen.length > 0 && now[1] !== seen[1];
    seen = now;
    if (otherCar) void loadImported();
    tell();
  };
  session.subscribe(check);
  garageStore.subscribe(check);
  loose.subscribe(check);
  imported.subscribe(check);
  on("custom_imported", ({ rows }) => {
    if (rows.length > 0) void loadImported();
  });
  on("chain_warning", ({ path }) => toast(t("caruspex::GaragePage", "Ketten, die sich im Kreis lesen, ruhen: %1", path), "warning"));
  void loadImported();
}
