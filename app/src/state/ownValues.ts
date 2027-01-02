// What the owner set for the imported values and the ones of the packs: which
// are never asked, which are read along with every measurement, and which
// stand in for a standard PID. Kept with the car in the garage; a car that is
// not in it has one set for this device. The backend gets it by the keys of
// this start (worker/own_values.rs).
import { carFormulaData, carValue, useCarValue } from "./carAccess";
import { useMemo } from "react";
import { call, on } from "../api";
import type { CustomRow, GarageChainStage, GarageOwnValues, PidPackInfo } from "../api";
import { toast } from "../components/Toast";
import { t } from "../i18n";
import { createStore, useStore } from "../lib/store";
import { unitsStore } from "../lib/units";
import { ownRef, packRef } from "./boards";
import { fuelRegionStore, priceWithoutLog, refreshFuelPrice } from "./fuelRegion";
import { carKey, changeCar, cleanChains, garageStore, isStandInStage, legacyStandIns, pidOfTarget, setOwnValues, useGarage, withStandInsAsStages } from "./garage";
import { readAlong } from "./liveRun";
import { session, useSession } from "./session";

// What the value dialog shows of a stand-in chain stage. Not stored itself.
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
  // Ordered override chains per target key (e.g. "pid:012F", "spn:185").
  chains: Record<string, ChainStage[]>;
  // Goes on with its total or mean at the next measurement.
  keep: string[];
  // Collect fuel and distance data in the background for this car.
  collectFuelData?: boolean;
  // The shared fuel and distance integrator is switched off for this car.
  integratorOff?: boolean;
}

const NONE: OwnValues = { off: [], along: [], chains: {}, keep: [] };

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
    chains: definitionsFirst(cleanChains(from.chains)),
    ...(from.collectFuelData === true ? { collectFuelData: true } : {}),
    ...(from.integratorOff === true ? { integratorOff: true } : {}),
  };
}

export const isOff = (values: OwnValues, row: CustomRow): boolean =>
  values.off.includes(refOf(row)) || (row.pack !== "" && values.off.includes(packOff(row.pack)));

/** The values of a pack to choose from: one that a built-in pack has as well
 *  is only offered there, unless the owner has set something for it here. */
export function toOffer(values: OwnValues, rows: readonly CustomRow[]): CustomRow[] {
  const chainSources = Object.values(values.chains).flatMap((list) => list.flatMap((s) => (s.source ? [s.source] : [])));
  const set = new Set([...values.along, ...values.keep, ...chainSources]);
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
    const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "null");
    const values = cleanOwnValues(raw);
    // A separate stand-in list saved by 0.42.0 or older becomes chain stages.
    const standIns = legacyStandIns(raw);
    if (standIns.length === 0) return values;
    const converted = withStandInsAsStages({ ...values, chains: values.chains }, standIns);
    try {
      localStorage.setItem(KEY, JSON.stringify(converted));
    } catch {
      // Without storage the stages only last for this session.
    }
    return cleanOwnValues(converted);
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
    localStorage.setItem(KEY, JSON.stringify(values));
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

// Synchronizing an existing detected fuel source stage changes only its chain.
// Other stored settings, including entries this version cannot read, remain.
function saveFuelChainSync(carId: string, before: OwnValues, after: OwnValues): void {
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
    return { ...car, ownValues: { off: [], along: [], ...(raw ?? {}), chains } };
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
  const refs = [...values.off, ...values.along, ...values.keep, ...chainSources];
  const rows = [...imported.get().rows, ...(refs.some((r) => r.startsWith("pack|")) || activeFuel ? await packRows() : [])];
  const fuelStandIn = activeFuel ? (await import("./fuelSourceState")).fuelStandIn : undefined;
  const hasFuelStage = !!values.chains["pid:012F"]?.some((st) => st.owner === "fuel_detect");
  const editing = car && hasFuelStage ? await import("./chainEditing") : undefined;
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
  if (editing && car) {
    const existingFuel = values.chains["pid:012F"]?.find((st) => st.owner === "fuel_detect");
    const sourceRef = fuelRow
      ? refOf(fuelRow)
      : (!activeFuel && existingFuel?.source) || (fuel && fuel.pack && fuel.request ? ["pack", fuel.pack, fuel.header ?? "", fuel.request, fuel.name ?? ""].join("|") : "");
    values = editing.syncFuelSourceChain(values, fuel, sourceRef);
    if (values !== initial && !garageStore.get().locked && garageStore.get().loaded) {
      const current = storedOf(carId || vin);
      const same = current && carValue("OwnValues", current) === carValue("OwnValues", car) && carValue("FuelSource", current) === fuel;
      if (!same) return;
      saveFuelChainSync(carId || vin, initial, values);
    }
  }
  const byRef = new Map(rows.map((r) => [refOf(r), r]));
  const free = (ref: string) => {
    const row = byRef.get(ref);
    return row && !row.alarm && !isOff(values, row) ? row : undefined;
  };
  const off = rows.filter((r) => isOff(values, r)).map((r) => r.key);
  readAlong(values.along.flatMap((ref) => free(ref)?.key ?? []));
  const keep = car ? values.keep.flatMap((ref) => byRef.get(ref)?.key ?? []) : [];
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
        const manual = list.some((s) => isStandInStage(s) && !!s.source && !!free(s.source));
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
  // integrator, and the mixed-tank price (or the average or typed one).
  const logged = (await import("./fuelPrice")).tankPrice(car);
  const other = priceWithoutLog((await import("./tripSetup")).activeEngine().fuel);
  const derivedValues = car ? (await import("./garageTotals")).carDerivedValues(car) : {};
  const fuelPrice = logged?.perLitre ?? (other > 0 ? other : null);
  if (mine !== turn) return;
  const payload = {
    off,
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
  sent = JSON.stringify({ off: [], keep: [], car: "", lookupTables: {} });
  const tell = () => void tellBackend();
  let seen: unknown[] = [];
  const check = () => {
    const { carId, vin, identity } = session.get();
    const generation = identity?.generation?.id ?? null;
    const stored = storedOf(carId || vin);
    const now = [carId || vin, generation, identity?.year ?? 0, stored, loose.get().values, imported.get().rows, session.get().carPids, fuelRegionStore.get().price, unitsStore.get().currency];
    if (now.every((v, i) => v === seen[i])) return;
    const otherCar = seen.length > 0 && now[1] !== seen[1];
    seen = now;
    if (otherCar) void loadImported();
    tell();
  };
  session.subscribe(check);
  garageStore.subscribe(check);
  loose.subscribe(check);
  unitsStore.subscribe(check);
  fuelRegionStore.subscribe(check);
  void refreshFuelPrice();
  imported.subscribe(check);
  on("custom_imported", ({ rows }) => {
    if (rows.length > 0) void loadImported();
  });
  on("chain_warning", ({ path }) => toast(t("caruspex::GaragePage", "Ketten, die sich im Kreis lesen, ruhen: %1", path), "warning"));
  void loadImported();
}

// --- Imported definitions that override a standard PID (#720) -------------------------

/** The standard Mode 01 PID a request names, as standard_pid reads a formula
 *  reference: "0C", "0c" or "010C". None for any other request. */
export function standardPidOfRequest(request: string): number | null {
  const text = request.trim();
  if (!/^[0-9A-Fa-f]+$/.test(text)) return null;
  if (text.length <= 2) return Number.parseInt(text, 16);
  if (text.length === 4 && text.startsWith("01")) return Number.parseInt(text.slice(2), 16);
  return null;
}

/** The owner of a chain stage derived from an imported definition. */
export const DEFINITION_OWNER = "definition";

/** Whether the header of a definition addresses another control unit than
 *  the one that answers the standard PID. An empty header, "Auto", and the
 *  engine (PCM, ECM) or the broadcast of standard OBD-II requests do not.
 *  Such a definition is not offered as the value of the PID; adding it by
 *  hand as a stage stays possible (#720). */
export function headerOfOtherUnit(header: string): boolean {
  let text = header.trim().toUpperCase();
  if (text.startsWith("0X")) text = text.slice(2);
  if (text === "" || text === "AUTO" || text === "PCM" || text === "ECM") return false;
  const sameUnit = [
    "7DF",
    "7E0",
    "18DB33F1",
    "18DA10F1",
    "DB33F1",
    "DA10F1",
    "616AF1",
    "686AF1",
    "C233F1",
    "C133F1",
    "C410F1",
    "6C10F1",
    "6810F1",
    "8110F1",
    "8010F1",
    "8210F1",
  ];
  return !sameUnit.includes(text);
}

export interface DefinitionOverride {
  /** The standard PID, as "pid:010C". */
  target: string;
  /** The imported definition offered as the first stage. */
  row: CustomRow;
}

/** The imported definitions offered as the first stage of a standard PID for
 *  this car. Only imported definitions count, none turned off for the car,
 *  and none whose header addresses another control unit. Several definitions
 *  of the same PID are all offered. They are switched off until the owner
 *  switches one on, which stores it as a stage of the chain. */
export function definitionOverrides(values: OwnValues, imported: readonly CustomRow[]): DefinitionOverride[] {
  const out: DefinitionOverride[] = [];
  for (const row of imported) {
    if (row.pack !== "" || isOff(values, row) || headerOfOtherUnit(row.header)) continue;
    const pid = standardPidOfRequest(row.request);
    if (pid === null) continue;
    out.push({ target: "pid:01" + pid.toString(16).toUpperCase().padStart(2, "0"), row });
  }
  return out;
}

/** The chain stage an offered definition is shown as. Switched off unless
 *  the owner stored it as a stage of the chain. */
export const definitionStage = (o: DefinitionOverride, stored?: ChainStage): ChainStage =>
  stored ?? {
    id: DEFINITION_OWNER + "-" + o.row.key,
    owner: DEFINITION_OWNER,
    source: refOf(o.row),
    factor: 1,
    offset: 0,
    enabled: false,
  };

/** The stored stage of an offered definition, if the owner switched it on. */
export const storedDefinitionStage = (stages: readonly ChainStage[], o: DefinitionOverride): ChainStage | undefined =>
  stages.find((s) => s.owner === DEFINITION_OWNER && s.source === refOf(o.row));

/** The definition stays first in storage (#720): the stages of imported
 *  definitions come before every other stage, each group in its stored
 *  order. A list that already keeps them first is returned as it is. */
export function definitionsFirst<T extends { owner: string }>(chains: Record<string, T[]>): Record<string, T[]> {
  const out: Record<string, T[]> = {};
  for (const [target, list] of Object.entries(chains)) {
    const defs = list.filter((s) => s.owner === DEFINITION_OWNER);
    const ordered = defs.length === 0 || list.slice(0, defs.length).every((s) => s.owner === DEFINITION_OWNER)
      ? list
      : [...defs, ...list.filter((s) => s.owner !== DEFINITION_OWNER)];
    out[target] = ordered;
  }
  return out;
}

/** The stages of a target as the chain editor shows them: the offered
 *  definitions that are not stored, switched off, then the stored stages in
 *  their stored order, which keeps the definitions first. */
export function shownChainStages(stored: readonly ChainStage[], offered: readonly DefinitionOverride[]): ChainStage[] {
  const unstored = offered.filter((o) => !storedDefinitionStage(stored, o)).map((o) => definitionStage(o));
  return [...unstored, ...stored];
}

/** Whether the worker leaves out a stored stage of an imported definition:
 *  its definition is gone, or turned off for this car. */
export function definitionStageSkipped(values: OwnValues, imported: readonly CustomRow[], stage: ChainStage): boolean {
  if (stage.owner !== DEFINITION_OWNER) return false;
  const row = imported.find((r) => r.pack === "" && refOf(r) === stage.source);
  return !row || isOff(values, row);
}
