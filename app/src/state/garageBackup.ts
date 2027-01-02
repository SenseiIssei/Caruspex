// Backup export, restore and merge of the Garage. Loaded when the owner saves
// or loads a backup, not at start.
import type { AdapterKey, GarageBoard, GarageCar, GarageChainStage, GarageCleared, GarageFuelSource, GarageOwnValues, GarageRepair, LookupTableEntry } from "../api";
import { t } from "../i18n";
import { isModelHere, isWayHere } from "./backupPlaces";
import { joinLimits } from "./limitHistory";
import { joinUsual } from "./usualValues";
import { type CarValueName } from "./carAccess";
import { type LegacyStandIn, MAX_BOARDS, REMEMBERED_KINDS, allocateId, assignIds, carKey, cleanChains, cleanFingerprint, commit, contradicts, fuelOrder, garageStore, identitySeed, isEmptyReading, isReserve, isStandInStage, joinRepairs, joinScans, legacyStandIns, mergeFingerprint, pidOfTarget, pidTargetKey, sameObdVin, uuid, withFuelSourceStage, withStandInsAsStages } from "./garage";

// The whole garage as the JSON file of the Qt version, and back.
export function serialiseGarage(cars: GarageCar[] = garageStore.get().cars): string {
  const onDisk = assignIds(cars);
  return JSON.stringify({ version: 2, cars: onDisk }, null, 4);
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
function parsePointPairs(points: unknown): [number, number][] | undefined {
  if (!Array.isArray(points)) return undefined;
  const table: [number, number][] = [];
  for (const p of points) {
    if (!Array.isArray(p) || p.length !== 2 || !p.every((n) => typeof n === "number" && Number.isFinite(n))) return undefined;
    table.push([p[0] as number, p[1] as number]);
  }
  return table;
}

function lookupTables(v: unknown): Record<string, LookupTableEntry> | undefined {
  if (!v || typeof v !== "object" || Array.isArray(v)) return undefined;
  const out: Record<string, LookupTableEntry> = {};
  for (const [name, entry] of Object.entries(v as Record<string, unknown>)) {
    const list = parsePointPairs(entry);
    if (list) {
      out[name] = list;
      continue;
    }
    if (entry && typeof entry === "object" && !Array.isArray(entry)) {
      const obj = entry as Record<string, unknown>;
      const pts = parsePointPairs(obj.points);
      if (!pts) continue;
      if (obj.interp === undefined) {
        out[name] = { points: pts };
      } else if (obj.interp === "linear" || obj.interp === "step") {
        out[name] = { points: pts, interp: obj.interp };
      }
    }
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
  "fuel_gauge_stops_at_percent:012F": "restore",
  "fuel_reliable_from_percent:012F": "restore",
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
  "fuel_gauge_stops_at_percent:012F": { name: "FuelGaugeStopsAt", valid: isEmptyReading },
  "fuel_reliable_from_percent:012F": { name: "FuelReliableFrom", valid: isEmptyReading },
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

// The last clearing out of a backup, with the same care.
function clearing(c: Partial<GarageCleared> | undefined): Pick<GarageCar, "cleared"> {
  const text = (v: unknown): v is string => typeof v === "string" && v !== "";
  if (!c || !text(c.when) || !Array.isArray(c.codes)) return {};
  const codes = c.codes
    .filter((x) => x && text(x.code))
    .map((x) => ({ code: x.code, text: text(x.text) ? x.text : "", ...(text(x.back) ? { back: x.back } : {}) }));
  return codes.length > 0 ? { cleared: { when: c.when, codes } } : {};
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
