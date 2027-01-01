// The faults the scan found in the single control units (airbag, ABS ...),
// beside those of the OBD fault memory in session.faults. One place decides
// what counts as a fault and what a unit is called.
import type { EcuScanRow, FaultRow, FaultUnit, UdsDtcRow, UdsEcuRow } from "../api";
import { t } from "../i18n";

// EcuKind.Other of data/EcuAddresses.h.
const OTHER = 17;

// A BMW keeps hundreds of old entries: only codes failing now, confirmed or
// pending count as faults.
export const isActive = (d: UdsDtcRow): boolean => d.testFailed || d.confirmed || d.pending;

// Units of an older VW, Audi, Seat or Skoda, found over TP 2.0 or on the
// K-line. There an OBDLink and a KKL cable find the same ones.
export const isOlderVag = (unit: Pick<UdsEcuRow, "bus">): boolean => unit.bus === "tp20" || unit.bus === "kline";

// The answer to a unit of an older VW, Audi, Seat or Skoda comes on 0x200
// plus its address (worker/uds_vag.rs).
const VAG_ANSWERS = 0x200;

// The unit as the lookup wants it: its kind gives a code without a meaning a
// place, and the five digit numbers of Volkswagen mean something else in
// every unit.
export function unitOf(unit: Pick<UdsEcuRow, "kind" | "response" | "bus">): FaultUnit {
  return isOlderVag(unit) ? { kind: unit.kind, vagAddress: unit.response - VAG_ANSWERS } : { kind: unit.kind };
}

// The five digit numbers of Volkswagen ("01276", "00955-008"). Each unit
// counts its own faults with them, so the same number in the engine and in
// the brakes is two faults. Every other code means the same everywhere.
export const isVagNumber = (code: string): boolean => /^\d{5}(-|$)/.test(code);

// What tells one fault of the car from another.
export const faultKey = (code: string, unit?: FaultUnit): string => (isVagNumber(code) ? `${unit?.vagAddress ?? 1}|${code}` : code);

// They belong to the search over the usual bus.
export const scanBus = (unit: Pick<UdsEcuRow, "bus">): string => (isOlderVag(unit) ? "hs" : (unit.bus ?? "hs"));

export const hasFaults = (unit: UdsEcuRow): boolean => unit.dtcs.some(isActive);

// What the list says about a unit. One that kept its fault memory to itself is
// not in order, only unread.
export type UnitState = "unread" | "active" | "history" | "clean";

export function unitState(unit: UdsEcuRow): UnitState {
  if (hasFaults(unit)) return "active";
  if (unit.dtcs.length > 0) return "history";
  return unit.dtcsRead ? "clean" : "unread";
}

// The same for a unit of the K-line scan.
export function scanState(row: EcuScanRow): "unread" | "faults" | "clean" {
  if (row.faults.length > 0) return "faults";
  return row.faultsRead ? "clean" : "unread";
}

// The units that answered but did not hand out their fault memory, as one
// sentence: "no fault stored" must not speak for them. "" when there is none.
export function unreadText(names: string[]): string {
  return names.length === 0 ? "" : `${t("caruspex::EcuPage", "Fehlerspeicher nicht lesbar")}: ${names.join(", ")}.`;
}

export const unreadUnits = (units: UdsEcuRow[]): string[] => units.filter((u) => u.present && !u.dtcsRead).map(unitName);

// A unit found by its address alone has no name in the lists; what it calls
// itself says more than "Steuergerät 0x737".
export function unitName(unit: UdsEcuRow): string {
  return unit.kind === OTHER && unit.systemName && !isOlderVag(unit) ? unit.systemName : unit.name;
}

// The active codes of the units that the OBD fault memory does not have.
// A code several units report is one entry that names them all.
export function unitFaults(obd: FaultRow[], units: UdsEcuRow[]): FaultRow[] {
  const known = new Set(obd.map((f) => faultKey(f.code, f.unit)));
  const out = new Map<string, FaultRow>();
  for (const unit of units) {
    for (const d of unit.dtcs) {
      const key = faultKey(d.code, unitOf(unit));
      if (known.has(key) || !isActive(d)) continue;
      const stored = d.confirmed || d.testFailed;
      const before = out.get(key);
      const kind = d.confirmed
        ? t("caruspex::Worker", "gespeichert")
        : d.testFailed
          ? t("caruspex::EcuPage", "gerade aktiv")
          : t("caruspex::Worker", "sporadisch");
      out.set(key, {
        code: d.code,
        kind: before?.stored || !stored ? (before?.kind ?? kind) : kind,
        text: d.text,
        throttleRelated: false,
        stored: stored || (before?.stored ?? false),
        permanent: false,
        ecu: before ? `${before.ecu}, ${unitName(unit)}` : unitName(unit),
        unit: before?.unit ?? unitOf(unit),
        ...(d.fullCode ? { fullCode: d.fullCode, failureText: d.failureText } : {}),
      });
    }
  }
  return [...out.values()];
}

// A code the OBD fault memory no longer has (cleared, or gone by itself) is
// gone from the older scan of the same control unit too.
export function withoutGone(units: UdsEcuRow[], before: FaultRow[], now: FaultRow[]): UdsEcuRow[] {
  const gone = before.filter((f) => !now.some((n) => n.code === f.code));
  if (gone.length === 0) return units;
  return units.map((unit) => {
    const id = `(${unit.response.toString(16).toUpperCase()})`;
    const dtcs = unit.dtcs.filter((d) => !gone.some((f) => f.code === d.code && f.ecu.toUpperCase().includes(id)));
    return dtcs.length === unit.dtcs.length ? unit : { ...unit, dtcs };
  });
}
