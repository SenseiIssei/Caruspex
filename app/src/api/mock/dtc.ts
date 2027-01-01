// Fault code knowledge for the demo backend: the generic SAE tables, the
// plain-language help and the zone ranges of the core data (data/dtc.json is
// written by tools/gen_dtc.py from the same tables as crates/caruspex-data).
// Manufacturer tables are left out; the real backend has them. Most codes
// come as phrase references, like in Rust, and are put together on load.
import type { CostClass, DtcInfo, DtcLexiconEntry, FaultPart, FaultUnit, Severity, ZoneInfo } from "../types";
import { CarZone } from "../types";
import { L, Llist } from "./core";
import { failureTypeText, Kind, kindName } from "./units";
import raw from "./data/dtc.json";
import rawHelp from "./data/dtc-help.json";

// code, German, English, severity, system, detail, throttle, single source
type CodeRecord = [string, string, string, number, number, number, boolean, boolean?];
// code, part, args, fault (-1 none), lead, single source, severity, system, detail
type ComposedRecord = [string, number, string, number, number, number, number, number, number];
type DetailRecord = [string, string, string[], string[], string[], string[], number];

const data = raw as unknown as {
  codes: CodeRecord[];
  composed: ComposedRecord[];
  phrases: [string, string][];
  details: DetailRecord[];
  systemNames: [string, string][];
  zoneRanges: [number, number, number, string, string][];
};

// dtc/help.rs: the usual causes by the kind of fault.
const help = rawHelp as unknown as {
  words: [string, string[]][];
  kinds: Record<string, [[string, string][], [string, string][]]>;
  seat: [string, string];
  handsOff: [string, string];
  // id, zone, German, English, words, weak words
  parts: [string, number, string, string, string[], string[]][];
};
const HYBRID = 17;

function kindOf(english: string): string {
  const text = english.toLowerCase().replaceAll("leak detection", "");
  return help.words.find(([, words]) => words.some((w) => text.includes(w)))?.[0] ?? "General";
}

function helpFor(kind: string, system: number): { causes: string[]; checks: string[] } {
  const [causes, checks] = help.kinds[kind]!;
  if (system !== AIRBAG && system !== HYBRID) return { causes: causes.map((c) => L(...c)), checks: checks.map((c) => L(...c)) };
  const electrical = ["General", "ShortToGround", "ShortToBattery", "Open", "Circuit", "NoSignal"].includes(kind);
  const list = system === AIRBAG && electrical ? [help.seat, ...causes] : causes;
  return { causes: list.map((c) => L(...c)), checks: [L(...help.handsOff)] };
}

// part_of() in dtc/part.rs: the part the words of a description name.
const ELECTRONIC_DRIVER =
  /^(?!.*driver side).*(led driver|motor driver|output driver|lighting driver|driver (supply|assistance|monitoring|steering|current))/;

function partOf(english: string, system: number): [FaultPart, CarZone] | null {
  const text = english.toLowerCase();
  const about = text.split(" - ")[0]!.split(/ \((?:documented for|so on |another meaning)/)[0]!;
  // Words of up to three letters have to end there too: "lin" is not in "line".
  const starts = (where: string, word: string) =>
    new RegExp(`(^|[^\\p{L}\\p{N}])${word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}${word.length > 3 ? "" : "s?($|[^\\p{L}\\p{N}])"}`, "u").test(where);
  const longest = (list: 4 | 5) => {
    let best: [number, (typeof help.parts)[number]] | null = null;
    for (const row of help.parts) {
      for (const word of row[list]) if (word.length > (best?.[0] ?? 0) && starts(about, word)) best = [word.length, row];
    }
    return best?.[1];
  };
  let row = longest(4) ?? longest(5);
  if (!row) return null;
  if (row[0] === "battery" && system === HYBRID && !about.includes("12 volt")) {
    if (!about.includes("battery") && !about.includes("high voltage")) return null;
    row = help.parts.find((p) => p[0] === "hv_battery")!;
  }
  const number = (word: string) => Number(new RegExp(`${word} (\\d+)`).exec(text)?.[1] ?? 0);
  const [front, rear, left, right] = ["front", "rear", "left", "right"].map((w) => starts(about, w));
  const end = front === rear ? "" : front ? "f" : "r";
  const side = left === right ? "" : left ? "l" : "r";
  let corner: FaultPart["corner"] = "";
  if (end && side) corner = `${end}${side}` as FaultPart["corner"];
  else if (side && !front && !rear) corner = left ? "left" : "right";
  else if (starts(about, "driver")) corner = "driver";
  else if (starts(about, "passenger")) corner = "passenger";
  else corner = end;
  // Elsewhere a driver is the output stage of a control unit.
  if ((corner === "driver" || corner === "passenger") && row[0] === "cluster") corner = "";
  if (corner === "driver" && (row[1] !== (CarZone.Cabin as number) || ELECTRONIC_DRIVER.test(about))) corner = "";
  const [cylinder, bank, sensor] = [number("cylinder"), number("bank"), number("sensor")];
  const names = [L(row[2], row[3])];
  if (corner) names.push(CORNERS[corner]!());
  if (cylinder) names.push(L("Zylinder %1", "cylinder %1").replace("%1", String(cylinder)));
  if (bank) names.push(L("Bank %1", "bank %1").replace("%1", String(bank)));
  if (sensor) names.push(L("Sensor %1", "sensor %1").replace("%1", String(sensor)));
  return [{ id: row[0], name: names.join(", "), cylinder, bank, sensor, corner }, row[1] as CarZone];
}

const CORNERS: Record<string, () => string> = {
  fl: () => L("vorne links", "front left"),
  fr: () => L("vorne rechts", "front right"),
  rl: () => L("hinten links", "rear left"),
  rr: () => L("hinten rechts", "rear right"),
  f: () => L("vorne", "front"),
  r: () => L("hinten", "rear"),
  left: () => L("links", "left"),
  right: () => L("rechts", "right"),
  driver: () => L("Fahrerseite", "driver side"),
  passenger: () => L("Beifahrerseite", "passenger side"),
};

// The English words of a code, for its kind.
function englishOf(r: CodeRecord): string {
  const parts = composedOf.get(r[0]);
  if (!parts) return r[2];
  const how = parts[3] < 0 ? "" : ` - ${data.phrases[parts[3]]![1]}`;
  return fill(data.phrases[parts[1]]![1], parts[2]) + how;
}

// Puts the letters and numbers of a code into %1 to %9 of a phrase.
function fill(phrase: string, args: string): string {
  if (!args) return phrase;
  const values = args.split("|");
  return phrase.replace(/%([1-9])/g, (all, d: string) => values[Number(d) - 1] ?? all);
}

function phrase(i: number): string {
  const p = data.phrases[i]!;
  return L(p[0], p[1]);
}

// Put together in the active language at lookup time, like Record::text()
// in Rust: the core catalogs translate the phrases with their %1, not every
// finished text, so a text composed once in English stayed English.
function compose(r: ComposedRecord): string {
  return composeText(r[1], r[2], r[3], r[4] === 1);
}

// Also used by the manufacturer tables (areas/knowledge.ts), whose composed
// codes point into the same phrase table.
export function composeText(what: number, args: string, how: number, lead: boolean): string {
  const part = fill(phrase(what), args);
  if (how < 0) return part;
  const fault = phrase(how);
  return lead ? `${fault}: ${part}` : `${part} - ${fault}`;
}

const composedOf = new Map<string, ComposedRecord>(data.composed.map((r) => [r[0], r]));

const allCodes: CodeRecord[] = [
  ...data.codes,
  ...data.composed.map((r): CodeRecord => [r[0], "", "", r[6], r[7], r[8], false, r[5] === 1]),
].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));

const byCode = new Map<string, CodeRecord>(allCodes.map((c) => [c[0], c]));

function textOf(r: CodeRecord): string {
  const parts = composedOf.get(r[0]);
  return parts ? compose(parts) : L(r[1], r[2]);
}

function sourceNote(r: CodeRecord | undefined): string {
  return sourceNoteFor(Boolean(r?.[7]));
}

export function sourceNoteFor(single: boolean, unconfirmed = false): string {
  if (unconfirmed) return L("Unbestätigt: keine Quelle gefunden", "Unconfirmed: no source found");
  return single ? L("Bedeutung aus einer Quelle", "Meaning from one source") : "";
}

export function severityLabel(s: Severity): string {
  switch (s) {
    case 0: return L("Hinweis", "Note");
    case 1: return L("Gering", "Low");
    case 2: return L("Mittel", "Medium");
    case 3: return L("Hoch", "High");
    case 4: return L("Kritisch", "Critical");
  }
}

function severityAdvice(s: Severity): string {
  switch (s) {
    case 0:
      return L("Kein Fehler im eigentlichen Sinn, Weiterfahren ist in Ordnung.",
        "Not a fault as such, it is fine to keep driving.");
    case 1:
      return L("Weiterfahren ist in Ordnung. Bei Gelegenheit prüfen lassen.",
        "It is fine to keep driving. Have it checked when convenient.");
    case 2:
      return L("Weiterfahren ist möglich, aber bald in die Werkstatt: Verbrauch, Abgaswerte oder Komfort können leiden.",
        "You can keep driving, but go to a workshop soon: consumption, emissions or comfort may suffer.");
    case 3:
      return L("Nur noch behutsam und auf kurzen Strecken fahren und in den nächsten Tagen prüfen lassen, sonst können Folgeschäden entstehen.",
        "Drive gently and only short distances, and have it checked within the next few days, otherwise further damage can follow.");
    case 4:
      return L("Nicht weiterfahren. Anhalten, sobald es sicher geht, Motor abstellen und Hilfe holen.",
        "Do not drive on. Stop as soon as it is safe, switch off the engine and get help.");
  }
}

// Brakes, steering and chassis (ABS valves and the brake booster are filed
// there), then the airbags: DtcSystem in the order of the enum.
const AIRBAG = 22;
export const isBrakesOrSteering = (system: number) => system >= 19 && system <= 21;

export function brakeStopSigns(): string {
  return L("Zieht das Auto schief, ist das Bremspedal weich oder die Lenkung schwer, nicht weiterfahren.",
    "If the car pulls to one side, the brake pedal is soft or the steering is heavy, do not drive on.");
}

// safety_advice() in crates/caruspex-data/src/dtc: null for the other parts.
export function safetyAdvice(system: number, severity: number, soon: boolean): string | null {
  if (severity === 4 || severity === 0) return null;
  if (isBrakesOrSteering(system)) {
    const first = soon
      ? L("Vorsichtig fahren und bald prüfen lassen.", "Drive carefully and have it checked soon.")
      : L("Kann warten, solange sich Bremse und Lenkung normal anfühlen.", "This can wait as long as the brakes and the steering feel normal.");
    return `${first} ${brakeStopSigns()}`;
  }
  return system === AIRBAG && soon
    ? L("Das Auto fährt, aber ein Airbag oder Gurtstraffer löst bei einem Unfall vielleicht nicht aus. Bald prüfen lassen.",
        "The car drives, but an airbag or seat belt pretensioner may not work in a crash. Have it checked soon.")
    : null;
}

// P0300 to P0314 and P0316, as in the core.
export const isMisfire = (code: string) => /^P03(0\d|1[0-46])$/.test(code);

// driving_advice() in crates/caruspex-data/src/dtc: misfires have their own,
// about the flashing lamp.
export function drivingAdvice(code: string, info: { system: number; severity: number; advice: string }, soon: boolean): string | null {
  return isMisfire(code) ? info.advice : safetyAdvice(info.system, info.severity, soon);
}

function generalAdvice(s: Severity, system: number): string {
  if (s === 3 && isBrakesOrSteering(system)) return `${severityAdvice(s)} ${brakeStopSigns()}`;
  return safetyAdvice(system, s, s >= 2) ?? severityAdvice(s);
}

function costLabel(c: CostClass): string {
  switch (c) {
    case 1: return L("günstig", "cheap");
    case 2: return L("mittel", "moderate");
    case 3: return L("teuer", "expensive");
    default: return "";
  }
}

function costHint(c: CostClass): string {
  switch (c) {
    case 1: return L("Reparatur in der Werkstatt grob unter 200 Euro", "Workshop repair roughly below 200 euros");
    case 2: return L("Reparatur in der Werkstatt grob 200 bis 800 Euro", "Workshop repair roughly 200 to 800 euros");
    case 3: return L("Reparatur in der Werkstatt grob über 800 Euro", "Workshop repair roughly above 800 euros");
    default: return "";
  }
}

export function systemName(system: number): string {
  const n = data.systemNames[system] ?? data.systemNames[0]!;
  return L(n[0], n[1]);
}

export function describeDtc(code: string): string {
  const r = byCode.get(code.toUpperCase());
  return r ? textOf(r) : unknownText("");
}

// dtc/unknown.rs: the unit, the kind of failure and that the rest is not known.
function unknownText(failure: string, unit?: FaultUnit): string {
  const secret = L(" - genaue Bedeutung nicht frei veröffentlicht", " - exact meaning not published freely");
  if (!unit || unit.kind === Kind.Other) return `${L("Fehlercode", "Trouble code")}${failure ? `: ${failure}` : ""}${secret}`;
  const text = failure
    ? L("Steuergerät %1 meldet: %2", "%1 control unit reports: %2").replace("%2", failure)
    : L("Steuergerät %1 meldet einen Fehler", "%1 control unit reports a fault");
  return `${text.replace("%1", kindName(unit.kind))}${secret}`;
}

export function lookupDtc(codeText: string, unit?: FaultUnit): DtcInfo {
  const [code = "", byte] = codeText.trim().toUpperCase().split("-");
  const r = byCode.get(code);
  const severity = (r ? r[3] : 2) as Severity;
  const detail = r && r[5] >= 0 ? data.details[r[5]] : undefined;
  const cost = (detail ? detail[6] : 0) as CostClass;
  const system = r ? r[4] : 0;
  const manufacturer = /^[PCBU][13]/.test(code);
  const fromKind = !detail && severity !== 0;
  const kind = r ? kindOf(englishOf(r)) : code.startsWith("U") ? "NoCommunication" : "General";
  const usual = fromKind ? helpFor(kind, system) : { causes: [], checks: [] };
  return {
    code,
    text: r ? textOf(r) : unknownText(byte ? failureTypeText(Number.parseInt(byte, 16)) : "", unit),
    severity,
    severityLabel: severityLabel(severity),
    system,
    systemName: systemName(system),
    advice: detail ? L(detail[0], detail[1]) : generalAdvice(severity, system),
    causes: detail ? Llist(detail[2], detail[3]) : usual.causes,
    checks: detail
      ? Llist(detail[4], detail[5])
      : r
        ? usual.checks
        : [
            ...usual.checks,
            L("In der Werkstatt nachschlagen lassen: Die Software des Herstellers kennt die genaue Bedeutung dieses Codes",
              "Have a workshop look it up: the maker's software knows the exact meaning of this code"),
          ],
    costClass: cost,
    costLabel: costLabel(cost),
    costHint: costHint(cost),
    manufacturerSpecific: manufacturer,
    known: !!r,
    sourceNote: sourceNote(r),
    hasDetails: !!detail,
    fromKind,
    throttleRelated: r ? r[6] : false,
    family: "",
    familyLabel: "",
  };
}

const ZONE_NAMES: [string, string][] = [
  ["nicht zugeordnet", "not assigned"],
  ["Ansaugtrakt", "Intake system"],
  ["Drosselklappe", "Throttle body"],
  ["Einspritzung", "Fuel injection"],
  ["Zündanlage", "Ignition system"],
  ["Motor und Steuertrieb", "Engine and timing drive"],
  ["Kühlung", "Cooling system"],
  ["Turbolader", "Turbocharger"],
  ["Abgasanlage", "Exhaust system"],
  ["Kraftstoffanlage", "Fuel system"],
  ["Getriebe", "Transmission"],
  ["Steuergerät", "Control unit"],
  ["Bordnetz", "Electrical system"],
  ["Datenbus", "Data bus"],
  ["Räder und Bremsen", "Wheels and brakes"],
  ["Innenraum", "Cabin"],
];

export function zoneName(zone: CarZone): string {
  const n = ZONE_NAMES[zone] ?? ZONE_NAMES[0]!;
  return L(n[0], n[1]);
}

// The zones of each area in the order of DtcSystem, as zones_of_system in
// dtc_location.rs: the usual one first.
const Z = CarZone;
const SYSTEM_ZONES: CarZone[][] = [
  [], [Z.Injection, Z.FuelTank, Z.Intake], [Z.Intake], [Z.Throttle], [Z.Ignition, Z.Cylinders], [Z.Cylinders, Z.Ignition],
  [Z.Injection], [Z.Turbo], [Z.Cooling], [Z.Cylinders], [Z.Exhaust], [Z.Exhaust], [Z.FuelTank], [Z.Exhaust], [Z.Electrics],
  [Z.Ecu, Z.Throttle, Z.Wheels, Z.Electrics], [Z.Gearbox], [Z.Electrics], [Z.Network], [Z.Wheels], [Z.Wheels], [Z.Wheels],
  [Z.Cabin], [Z.Cabin], [Z.Cabin], [Z.Cabin, Z.Cooling],
];

export function locateDtc(codeText: string): ZoneInfo {
  const code = codeText.trim().toUpperCase().split("-")[0]!;
  const letter = code[0] ?? "P";
  const number = Number.parseInt(code.slice(1), 16);
  let zone = CarZone.Unknown;
  let hint = L("keine Zuordnung hinterlegt", "no location on file");
  if (letter === "C") {
    zone = CarZone.Wheels;
    hint = L("Raddrehzahlfühler, ABS-Hydraulik und die Bremsen", "Wheel speed sensors, ABS hydraulics and the brakes");
  } else if (letter === "B") {
    zone = CarZone.Cabin;
    hint = L("Innenraum: Airbag, Gurtstraffer, Komfortelektronik", "Cabin: airbags, seat belt pretensioners, comfort electronics");
  } else if (letter === "U") {
    zone = CarZone.Network;
    hint = L("Datenbus zwischen den Steuergeräten, oft nur ein Steckerproblem", "Data bus between the control units, often just a connector problem");
  } else if (!Number.isNaN(number) && !(number >= 0x1000 && number < 0x1700)) {
    // P1000 to P16FF mean something else at every brand; the demo has no
    // manufacturer tables.
    for (const [lo, hi, z, de, en] of data.zoneRanges) {
      if (number >= lo && number <= hi) {
        zone = z as CarZone;
        hint = L(de, en);
        break;
      }
    }
  }
  // The area of the code decides, the number only narrows it down.
  const { system, systemName } = lookupDtc(code);
  const zones = SYSTEM_ZONES[system] ?? [];
  const hintFits = letter === "C" ? system === 19 : letter === "B" ? system === 22 || system === 23 : true;
  if (zones.length > 0 && !(zones.includes(zone) && hintFits)) {
    zone = zones[0]!;
    hint = systemName;
  }
  const record = byCode.get(code);
  const found = record ? partOf(englishOf(record), system) : null;
  if (found && letter !== "U" && found[1] !== zone) {
    zone = found[1];
    hint = L(...(help.parts.find((p) => p[0] === found[0].id)!.slice(2, 4) as [string, string]));
  }
  return { zone, name: zoneName(zone), hint, part: found?.[0] ?? null };
}

export function lexicon(): DtcLexiconEntry[] {
  const label = L("SAE/ISO (alle Marken)", "SAE/ISO (all brands)");
  return allCodes.map((r) => ({
    code: r[0],
    family: "",
    familyLabel: label,
    text: textOf(r),
    severity: r[3] as Severity,
    system: r[4],
    sourceNote: sourceNote(r),
  }));
}

export function genericCount(): number {
  return allCodes.length;
}
