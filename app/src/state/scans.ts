// The scans of all control units a car keeps in the garage, and what changed
// between two of them. Only what a comparison needs is stored: a scan of
// thirty units takes a few kilobytes, and a car keeps the last ten.
import { carValue } from "./carAccess";
import type { GarageScan, GarageScanUnit, KnownUnit, UdsEcuRow } from "../api";
import { isActive, unitName } from "../lib/unitFaults";
import { MAX_SCANS, changeCar, isoNow, parseIso } from "./garage";

export function scanUnit(row: UdsEcuRow): GarageScanUnit {
  const active = row.dtcs.filter(isActive);
  const old = row.dtcs.filter((d) => !active.includes(d)).map((d) => d.code);
  return {
    // The BMW units share one request id, so the answer id belongs to it;
    // the same ids on another bus are another unit.
    id: `${row.request}:${row.response}${row.bus && row.bus !== "hs" ? `:${row.bus}` : ""}`,
    name: unitName(row),
    partNumber: row.partNumber,
    software: row.softwareVersion,
    read: row.dtcsRead,
    codes: active.map((d) => d.code),
    texts: active.map((d) => d.text),
    ...(old.length > 0 ? { old } : {}),
    ...(row.baud ? { baud: row.baud } : {}),
  };
}

// Every unit the stored scans of a car found, for an older VW, Audi, Seat or
// Skoda: a unit that is not fitted costs seconds there. On all other cars the
// whole list is quick, so nothing is left out.
export function knownUnits(scans: readonly GarageScan[]): KnownUnit[] {
  const units = new Map<string, KnownUnit>();
  for (const unit of scans.flatMap((s) => s.units)) {
    const [request, response, bus = "hs"] = unit.id.split(":");
    units.set(unit.id, {
      request: Number(request),
      response: Number(response),
      bus,
      baud: unit.baud ?? units.get(unit.id)?.baud ?? 0,
    });
  }
  const list = [...units.values()].filter((u) => Number.isInteger(u.request) && Number.isInteger(u.response));
  return list.some((u) => u.bus === "tp20" || u.bus === "kline") ? list : [];
}

// Adds a finished scan. The same result again within a quarter of an hour
// only moves the time, so pressing the button twice stays one entry; a scan
// after clearing differs and is kept, it is the "after" of the comparison.
export function addScan(vin: string, units: GarageScanUnit[], when = isoNow()): void {
  if (units.length === 0) return;
  changeCar(vin, (car) => {
    const scans = carValue("Scans", car) ?? [];
    const last = scans[scans.length - 1];
    const before = last ? parseIso(last.when) : null;
    const now = parseIso(when);
    const again =
      !!last && !!before && !!now && now.getTime() - before.getTime() < 15 * 60_000 && JSON.stringify(last.units) === JSON.stringify(units);
    return { ...car, scans: [...(again ? scans.slice(0, -1) : scans), { when, units }].slice(-MAX_SCANS) };
  });
}

export interface CodeChange {
  code: string;
  text: string;
  // Gone from the active codes, but still in the history of the unit.
  kept?: boolean;
}

export interface UnitChange {
  id: string;
  name: string;
  // Found by one of the scans only. That can also mean that the other one
  // asked other addresses.
  only?: "earlier" | "later";
  added: CodeChange[];
  gone: CodeChange[];
  software?: { from: string; to: string };
  partNumber?: { from: string; to: string };
  // One of the scans could not read the fault memory: nothing to compare.
  unread: boolean;
}

const codesOf = (unit: GarageScanUnit, except: GarageScanUnit): CodeChange[] =>
  unit.codes.flatMap((code, i) =>
    except.codes.includes(code) ? [] : [{ code, text: unit.texts[i] ?? "", ...(except.old?.includes(code) ? { kept: true } : {}) }],
  );

// The units that differ, in the order of the later scan, then those only the
// earlier one found.
export function compareScans(earlier: GarageScan, later: GarageScan): UnitChange[] {
  const before = new Map(earlier.units.map((u) => [u.id, u]));
  const out: UnitChange[] = [];
  for (const unit of later.units) {
    const old = before.get(unit.id);
    before.delete(unit.id);
    const change: UnitChange = { id: unit.id, name: unit.name, added: [], gone: [], unread: false };
    if (!old) {
      out.push({ ...change, only: "later" });
      continue;
    }
    change.unread = unit.read !== old.read;
    if (unit.read && old.read) {
      // New is new to the active codes, also when the history knew it.
      change.added = codesOf(unit, old).map(({ code, text }) => ({ code, text }));
      change.gone = codesOf(old, unit);
    }
    // A unit that kept an answer to itself did not change.
    if (unit.software && old.software && unit.software !== old.software) change.software = { from: old.software, to: unit.software };
    if (unit.partNumber && old.partNumber && unit.partNumber !== old.partNumber) {
      change.partNumber = { from: old.partNumber, to: unit.partNumber };
    }
    if (change.unread || change.added.length || change.gone.length || change.software || change.partNumber) out.push(change);
  }
  for (const unit of before.values()) out.push({ id: unit.id, name: unit.name, only: "earlier", added: [], gone: [], unread: false });
  return out;
}

export interface ScanNews {
  when: string;
  added: number;
  gone: number;
}

// What a scan just finished has new and no longer, against the last one that
// asked some of the same units (one of another bus has none in common). Null
// without such a scan: nothing was compared, which is not "nothing new".
export function scanNews(scans: GarageScan[], units: GarageScanUnit[]): ScanNews | null {
  const ids = new Set(units.map((u) => u.id));
  const last = [...scans].reverse().find((s) => s.units.some((u) => ids.has(u.id)));
  if (!last) return null;
  const news = { when: last.when, added: 0, gone: 0 };
  for (const change of compareScans(last, { when: "", units })) {
    // The codes of a unit that did not answer last time were not there.
    news.added += change.only === "later" ? units.find((u) => u.id === change.id)!.codes.length : change.added.length;
    news.gone += change.gone.length;
  }
  return news;
}

export function scanCodes(scan: GarageScan): number {
  return scan.units.reduce((sum, u) => sum + u.codes.length, 0);
}
