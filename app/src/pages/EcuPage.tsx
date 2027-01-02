// All control units over CAN (EcuPage.cpp): asks each one through UDS
// whether it is there, what it is and what it has stored. Works with a plain
// ELM327 on most cars from about 2008. Older VW and Audi go through the KKL
// page instead.
import { carValue } from "../state/carAccess";
import { Suspense, lazy, useEffect, useMemo, useRef, useState } from "react";
import { call } from "../api";
import type { BrandFamily, Events, UdsEcuRow } from "../api";
import { FaultCauses } from "../components/FaultCauses";
import { Icon, type IconName } from "../components/Icon";
import { confirm } from "../components/Modal";
import { FindingRow } from "../components/Tiles";
import { toast } from "../components/Toast";
import { TermStrip } from "../components/Term";
import { Button, Card, EmptyState, Page, PageHeader, Progress, Select, cx, type Option } from "../components/ui";
import { localeNumber, t, translator } from "../i18n";
import { codeForHelp, faultHelp, faultText, type FaultHelp } from "../lib/faultHelp";
import { useAppEvent, useBackendEvent, useNewConnection } from "../lib/hooks";
import { kklOnlyReads, noKklCable } from "../lib/platform";
import { isActive, isOlderVag, scanBus, unitName, unitOf, unitState, unreadText, unreadUnits } from "../lib/unitFaults";
import { navigate } from "../shell/nav";
import { findCar } from "../state/garage";
import { cableNote, kkl, onlyReadsNote, useOverKkl } from "../state/kLine";
import { addScan, scanNews, scanUnit } from "../state/scans";
import { readAllStore } from "../state/readAll";
import { session, useSession, useSettings } from "../state/session";
import { AUTO_FAMILY, searchUnits } from "../state/unitSearch";
import { shortDateTime } from "./garage/shared";
import { KKL_CONNECTION, askClearEverywhere } from "./WorkshopShared";
import "./EcuPage.css";

// Only over a KKL cable, and only once a unit was found.
const KklBlocks = lazy(() => import("./ecu/KklBlocks"));
const KklMore = lazy(() => import("./ecu/KklMore"));

const tr = translator("caruspex::EcuPage");
const tu = translator("caruspex::Usability");

// EcuKind of data/EcuAddresses.h.
const Kind = {
  Engine: 0, Gearbox: 1, Brakes: 2, Airbag: 3, Steering: 4, Instruments: 5, Gateway: 6,
  Body: 7, Climate: 8, Parking: 9, Lighting: 10, Doors: 11, Seats: 12, Infotainment: 13,
  Battery: 14, Charger: 15, Hybrid: 16, Other: 17,
} as const;

function hexId(id: number, extended: boolean): string {
  return id.toString(16).toUpperCase().padStart(extended ? 8 : 3, "0");
}

// The K-line has one address per unit, which its name begins with.
const unitId = (r: UdsEcuRow) => (r.bus === "kline" ? r.request.toString(16).toUpperCase().padStart(2, "0") : hexId(r.request, r.extended29));

function kindIcon(kind: number): IconName {
  switch (kind) {
    case Kind.Engine: return "engine";
    case Kind.Gearbox: return "sliders";
    case Kind.Brakes: return "stop";
    case Kind.Airbag: return "shield";
    case Kind.Steering: return "steering";
    case Kind.Instruments: return "gauge";
    case Kind.Gateway: return "cpu";
    case Kind.Climate: return "thermometer";
    case Kind.Battery:
    case Kind.Charger:
    case Kind.Hybrid: return "battery";
    case Kind.Lighting: return "lightbulb";
    default: return "cpu";
  }
}

// What a scan asks, as a quiet row of icons while the list is empty.
const EMPTY_KINDS = [Kind.Engine, Kind.Gearbox, Kind.Airbag, Kind.Steering, Kind.Instruments, Kind.Climate, Kind.Lighting];

// The name from the address list, or, for the generic sweep where the list
// only knows the address, the name the unit reports itself (DID F197).
// severityColour() of FaultsPage.cpp; critical is a brighter red there.
function severityTone(severity: number): string {
  switch (severity) {
    case 0: return "var(--info)";
    case 1: return "var(--good)";
    case 2: return "var(--warn)";
    case 3: return "var(--bad)";
    case 4: return "color-mix(in srgb, var(--bad) 78%, var(--text))";
    default: return "var(--text-muted)";
  }
}

// words: the value is a text of the page, not a number of the unit.
function Fact({ label, value, words }: { label: string; value: string; words?: boolean }) {
  return (
    <>
      <span className="hint ecu-fact-key">{label}</span>
      <span className={cx("ecu-fact-value", !words && "mono ltr")}>{value}</span>
    </>
  );
}

/** Whether the car is a VW, Audi, Seat or Skoda of the years in which most
 *  units answer over TP 2.0 and not over UDS (issue 137). */
export const speaksTp20 = (family: string | null, year: number): boolean => family === "VAG" && year >= 2004 && year <= 2012;

type UnitTimes = Events["uds_unit_times"];

/** A unit of the list: request and answer id (the BMW units share 6F1) and the
 *  bus, because at a Saab the same ids are another unit on each. */
function unitKey(r: Pick<UdsEcuRow, "request" | "response" | "bus">): string {
  return `${r.request}:${r.response}:${scanBus(r)}`;
}

/** The same number means something else in another unit. */
const helpKey = (brand: string, unit: UdsEcuRow, code: string): string => `${brand}|${unit.kind}|${unit.response}|${code}`;

/** The selected unit; a unit asked by its request alone (left out of the
 *  scan) is found by the request. */
function isUnit(r: UdsEcuRow, selected: string | null): boolean {
  return selected === unitKey(r) || selected === String(r.request);
}

export default function EcuPage() {
  const connected = useSession((s) => s.connected);
  const overKkl = useOverKkl();
  const settings = useSettings();
  const brand = useSession((s) => s.identity?.codeBrand ?? "");
  const vin = useSession((s) => s.vin);
  const year = useSession((s) => s.identity?.year ?? 0);
  const carId = useSession((s) => s.carId || s.vin);
  const stnBuses = useSession((s) => s.stnBuses);
  const leftOut = useSession((s) => s.udsLeftOut);

  const [families, setFamilies] = useState<BrandFamily[]>([]);
  // Until the car has said its brand, the search finds that out first.
  const [family, setFamily] = useState(AUTO_FAMILY);
  // A list picked by hand stays when the brand becomes known.
  const picked = useRef(false);
  // The last search left something out: which button asks the rest.
  const [left, setLeft] = useState<"" | "uds" | "known">("");
  const [brandFamily, setBrandFamily] = useState<string | null>(null);
  const [running, setRunning] = useState(false);
  // By unitKey(). Kept when a unit is read again, that does not measure anew.
  const [allTimes, setAllTimes] = useState<Record<string, UnitTimes>>({});
  const [progress, setProgress] = useState<{ value: number; total: number } | null>(null);
  const [status, setStatus] = useState("");
  // Why there is nothing to show after a scan; before the first one "".
  const [emptyText, setEmptyText] = useState("");
  // In the order they answered. A unit is its request and its answer id:
  // the BMW units all share the request 6F1.
  const [rows, setRows] = useState<UdsEcuRow[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [infos, setInfos] = useState<Record<string, FaultHelp>>({});
  // The lines of "clear everywhere" over a KKL cable; null without one.
  const [clearLog, setClearLog] = useState<string[] | null>(null);
  const asked = useRef(new Set<string>());
  // The units of the scan that runs, for the garage.
  const found = useRef(new Map<string, UdsEcuRow>());

  useEffect(() => {
    void call("ecu_families").then(setFamilies, () => setFamilies([]));
  }, []);

  const options = useMemo<Option<string>[]>(() => {
    const out: Option<string>[] = [{ value: "", label: tr("Alle üblichen Adressen durchsuchen (langsamer)") }];
    if (brandFamily === null) out.unshift({ value: AUTO_FAMILY, label: tr("Automatisch nach der Marke des Autos") });
    // The brands with a sweep of their own over all usual addresses. Except at
    // BMW it asks the known units first and never where one of them answers.
    // The usual sweep does so by itself once the VIN is read; an older car, a
    // Nissan Leaf for one, may tell none.
    const sweeps: Record<string, string> = {
      BMW: tr("BMW und Mini: alle 160 Adressen (langsamer, findet alles)"),
      RENAULT: tr("Renault und Dacia: alle üblichen Adressen (langsamer, findet mehr)"),
      NISSAN: tr("Nissan und Infiniti: alle üblichen Adressen (langsamer, findet mehr)"),
      PSA: tr("Peugeot, Citroën und DS: alle üblichen Adressen (langsamer, findet mehr)"),
      FIAT: tr("Fiat, Alfa Romeo und Lancia: alle üblichen Adressen (langsamer, findet mehr)"),
      CHRYSLER: tr("Chrysler, Dodge, Jeep und Ram: alle üblichen Adressen (langsamer, findet mehr)"),
      HONDA: tr("Honda und Acura: alle üblichen Adressen (langsamer, findet mehr)"),
      VOLVO: tr("Volvo und Polestar: alle üblichen Adressen (langsamer, findet mehr)"),
      SUBARU: tr("Subaru: alle üblichen Adressen (langsamer, findet mehr)"),
      JLR: tr("Jaguar und Land Rover: alle üblichen Adressen (langsamer, findet mehr)"),
      PORSCHE: tr("Porsche: alle üblichen Adressen (langsamer, findet mehr)"),
      MITSUBISHI: tr("Mitsubishi: alle üblichen Adressen (langsamer, findet mehr)"),
    };
    for (const f of families) {
      out.push({ value: f.key, label: tr("Adressliste %1", f.label) });
      const sweep = sweeps[f.key];
      if (sweep) out.push({ value: `${f.key}*`, label: sweep });
      // The other buses of Ford and GM alone, only with an OBDLink that has the
      // transceiver and only for a car of that brand. The scan of a Ford goes
      // on there by itself.
      if (f.key === "FORD" && brandFamily === "FORD" && stnBuses.includes("ms")) {
        out.push({ value: "FORD@MS", label: tr("Ford: nur der zweite CAN-Bus, Pins 3 und 11 (über OBDLink)") });
      }
      // An adapter that may have a switch HS/MS. Nothing tells whether it has.
      if (f.key === "FORD" && brandFamily === "FORD" && stnBuses.includes("switch")) {
        out.push({ value: "FORD@SWITCH", label: tr("Ford: zweiter CAN-Bus, Schalter am Adapter auf MS") });
      }
      if (f.key === "MAZDA" && brandFamily === "MAZDA" && stnBuses.includes("switch")) {
        out.push({ value: "MAZDA@SWITCH", label: tr("Mazda: zweiter CAN-Bus, Schalter am Adapter auf MS") });
      }
      if (f.key === "GM" && brandFamily === "GM" && stnBuses.includes("sw")) {
        out.push({ value: "GM@SW", label: tr("GM: Karosseriegeräte am Single-Wire-CAN (über OBDLink)") });
      }
    }
    return out;
  }, [families, brandFamily, stnBuses]);
  const otherBus = family.includes("@");

  // setBrand(): every recognised car preselects its address list, or the
  // generic sweep when its brand has none.
  useEffect(() => {
    if (!vin && !brand) return;
    let stale = false;
    void call("brand_family", { brand }).then(
      (key) => !stale && setBrandFamily(key),
      () => !stale && setBrandFamily(""),
    );
    return () => {
      stale = true;
    };
  }, [vin, brand]);
  useEffect(() => {
    if (brandFamily === null) return;
    const list = options.some((o) => o.value === brandFamily) ? brandFamily : "";
    setFamily((current) => (picked.current && current !== AUTO_FAMILY ? current : list));
  }, [brandFamily, options]);

  // setConnected(false): whatever ran is over.
  useEffect(() => {
    if (connected) return;
    setRunning(false);
    setProgress(null);
  }, [connected]);

  // What each fault is and can be, for this brand and in this unit.
  useEffect(() => {
    for (const r of rows) {
      for (const d of r.dtcs) {
        const code = codeForHelp(d);
        const key = helpKey(brand, r, code);
        if (asked.current.has(key)) continue;
        asked.current.add(key);
        void faultHelp(code, brand, unitOf(r)).then((help) => setInfos((m) => ({ ...m, [key]: help })));
      }
    }
  }, [rows, brand]);

  useNewConnection(() => {
    setRows([]);
    setAllTimes({});
    setSelected(null);
    setStatus("");
    setEmptyText("");
    setLeft("");
    setBrandFamily(null);
    setFamily(AUTO_FAMILY);
    picked.current = false;
    setClearLog(null);
  });

  useBackendEvent("clear_progress", ({ line }) => setClearLog((log) => (log === null ? null : [...log, line])));

  useBackendEvent("uds_scan_started", ({ total, generic }) => {
    setRunning(true);
    setLeft("");
    found.current.clear();
    setRows([]);
    setAllTimes({});
    setSelected(null);
    setEmptyText(tr("Suche läuft ..."));
    setProgress({ value: 0, total });
    setStatus(generic ? tr("Durchsucht %1 Adressen. Das dauert ein, zwei Minuten.", total) : tr("Fragt %1 bekannte Steuergeräte.", total));
  });

  useBackendEvent("uds_scan_progress", ({ name, index, total }) => {
    setProgress({ value: index, total });
    setStatus(tr("Frage %1 (%2 von %3)", name, index + 1, total));
  });

  useBackendEvent("uds_ecu_result", ({ row }) => {
    found.current.set(unitKey(row), row);
    setRows((list) => {
      const at = list.findIndex((r) => unitKey(r) === unitKey(row));
      if (at < 0) return [...list, row];
      const next = list.slice();
      next[at] = row;
      return next;
    });
    // The first unit that answers is shown; later ones only join the list.
    setSelected((current) => (current === null ? unitKey(row) : current));
  });

  useBackendEvent("uds_unit_times", (times) => setAllTimes((all) => ({ ...all, [unitKey(times)]: times })));

  useBackendEvent("uds_scan_finished", ({ present, withFaults, cancelled, note, notAsked, reason, otherBus: rest, left: leftOutNow }) => {
    setRunning(false);
    setLeft(leftOutNow ?? "");
    setProgress(null);
    if (note) {
      setStatus(note);
      setEmptyText(note);
      return;
    }
    let text = tr("%1 Steuergeräte gefunden, %2 davon mit Fehlern.", present, withFaults);
    // A new car read by itself makes way for another page: nobody cancelled it.
    const goesOn = cancelled && readAllStore.get().madeWay;
    if (cancelled) text += ` ${goesOn ? tr("Geht von selbst weiter.") : tr("Abgebrochen.")}`;
    if (present === 0) {
      text = tr(
        "Kein Steuergerät hat geantwortet. Manche Autos lassen über die Buchse nur das Motorsteuergerät antworten, dann hilft nur die Werkstatt.",
      );
      setEmptyText(text);
    }
    // "0 with faults" must not speak for a unit that kept its memory to itself.
    const unread = unreadText(unreadUnits([...found.current.values()]));
    if (unread) text += ` ${unread}`;
    // The count alone would read as if every unit had been asked.
    if (notAsked) text += ` ${tr("Nicht gefragte Steuergeräte: %1. %2", notAsked, reason ?? "")}`;
    for (const u of session.get().udsLeftOut) text += ` ${tr("Nicht abgefragt: %1 (%2)", u.name, hexId(u.request, false))}.`;
    if (!cancelled) {
      const units = [...found.current.values()].map(scanUnit);
      const news = scanNews(carValue("Scans", findCar(carId)) ?? [], units);
      if (news) {
        text += ` ${tr("Seit dem Suchlauf vom %1: %2 Fehlercodes neu, %3 weg. Der Vergleich steht in der Garage.", shortDateTime(news.when), news.added, news.gone)}`;
      }
      addScan(carId, units);
    }
    found.current.clear();
    setStatus(rest ? `${text} ${rest}` : text);
    if (!goesOn) toast(text, withFaults > 0 || unread || notAsked ? "warning" : "success");
  });

  useBackendEvent("uds_left_out_result", ({ request, name, present }) => {
    // The line under the bar still says that it was not asked.
    setStatus("");
    if (present) setSelected(String(request));
    else toast(tr("%1 hat nicht geantwortet.", name), "info");
  });

  useBackendEvent("uds_clear_result", ({ ok, message }) => {
    toast(message, ok ? "success" : "error");
  });

  // "ecus-run" and "ecus-run:<family>" of MainWindow::showPageByName.
  useAppEvent<string>("dev:page", (name) => {
    if (!name.startsWith("ecus-run")) return;
    navigate("ecus");
    void searchUnits(name.slice(9));
  });

  const current = selected === null ? undefined : rows.find((r) => isUnit(r, selected));
  const times = current && allTimes[unitKey(current)];

  const clearUnit = async (r: UdsEcuRow) => {
    const ok = await confirm({
      title: tr("Fehler löschen"),
      text: tr(
        "Den Fehlerspeicher von %1 löschen? Ein Fehler, dessen Ursache noch besteht, kommt wieder. Bei Airbag und ABS erst die Ursache beheben.",
        r.name,
      ),
      confirm: tr("Fehler löschen"),
      cancel: tr("Abbrechen"),
      danger: true,
      icon: "trash",
    });
    if (ok) void call("clear_uds_ecu", { request: r.request, response: r.response, extended29: r.extended29, bus: r.bus, name: r.name });
  };

  const clearEverywhere = async () => {
    const clearAttempts = settings.clearAttempts > 0 ? settings.clearAttempts : 1;
    if (!(await askClearEverywhere(clearAttempts))) return;
    setClearLog([]);
    void call("scan_all_ecus", { device: KKL_CONNECTION, clearAttempts });
  };

  return (
    <Page className="ecu-page">
      <PageHeader
        eyebrow={tr("Werkstatt")}
        title={tr("Alle Steuergeräte")}
        subtitle={overKkl ? kkl("Fragt über das KKL-Kabel jedes bekannte Steuergerät nacheinander: Motor, ABS, Airbag, Klima, Kombi und mehr. Das dauert ein bis zwei Minuten. Solange pausieren die Werte des Motors, danach laufen sie von selbst weiter.") : tr(
          "Fragt über CAN jedes Steuergerät einzeln: Motor, Getriebe, ABS, Airbag, Kombi, Klima und mehr. Mit einem normalen ELM327, bei den meisten Autos ab etwa 2008. Ältere VW und Audi gehen über einen OBDLink oder das KKL-Kabel.",
        ) + cableNote()}
      />
      <TermStrip ids={noKklCable ? ["ecu", "uds", "can", "elm327"] : ["ecu", "uds", "can", "kwp", "elm327", "kkl"]} />

      <div className="ecu-bar">
        {overKkl ? null : <Select className="ecu-family" aria-label={tu("Marke")} value={family} options={options} onChange={(key) => { picked.current = true; setFamily(key); }} />}
        <Button
          variant="primary"
          icon="search"
          disabled={!connected || running}
          busy={running}
          onClick={() => {
            setClearLog(null);
            void searchUnits(family);
          }}
        >
          {tr("Steuergeräte suchen")}
        </Button>
        {running ? (
          <Button variant="ghost" onClick={() => void call("cancel_scan")}>
            {tr("Abbrechen")}
          </Button>
        ) : null}
        {overKkl && !kklOnlyReads ? (
          <Button variant="danger" icon="trash" disabled={running} onClick={() => void clearEverywhere()}>
            {t("caruspex::ScanPage", "Überall löschen")}
          </Button>
        ) : null}
      </div>
      {overKkl && kklOnlyReads ? <div className="hint wrap">{onlyReadsNote()}</div> : null}
      {otherBus && !running ? (
        <div className="subtle ecu-status">
          {family.endsWith("@SWITCH")
            ? tr(
                "Nur für Adapter mit einem Schalter HS/MS: vor der Suche auf MS stellen, danach wieder auf HS. Caruspex kann ihn nicht selbst umlegen.",
              )
            : tr(
                "Der OBDLink schaltet für die Suche auf den anderen CAN-Bus der Buchse um und danach zurück. Live-Werte pausieren so lange.",
              )}
        </div>
      ) : null}
      {progress ? <Progress value={progress.total > 0 ? (100 * progress.value) / progress.total : 0} /> : null}
      {status && !(rows.length === 0 && status === emptyText) ? <div className="subtle ecu-status">{status}</div> : null}

      {clearLog && clearLog.length > 0 ? <div className="ws-log fade-in">{clearLog.join("\n")}</div> : null}

      {!running && left ? (
        <div className="ecu-bar fade-in">
          <div className="hint wrap grow">
            {left === "known"
              ? tr("Gefragt wurden nur die Steuergeräte, die dieses Auto bei früheren Suchen hatte. So geht es schneller.")
              : tr("Der Motor dieses Autos spricht TP 2.0 und kein UDS. Die Adressen für neuere Autos hat Caruspex deshalb ausgelassen.")}
          </div>
          <Button
            icon="search"
            disabled={!connected}
            onClick={() => {
              setClearLog(null);
              void searchUnits(family, true);
            }}
          >
            {tr("Vollständig suchen")}
          </Button>
        </div>
      ) : null}

      {!overKkl && !running && (rows.length > 0 || emptyText) && !noKklCable && speaksTp20(brandFamily, year) ? (
        <div className="hint wrap fade-in">
          {tr(
            'VW, Audi, Seat und Skoda bis etwa 2012: Caruspex fragt hier auch über TP 2.0. Manche Steuergeräte hängen nur an der K-Leitung. Mit einem OBDLink liest Caruspex sie gleich mit, sonst mit einem KKL-Kabel auf der Seite "%1".',
            t("caruspex::MainWindow", "Steuergeräte über KKL"),
          )}
        </div>
      ) : null}

      {leftOut.map((unit) => (
        <Card className="ecu-left-out fade-in" key={unit.request}>
          <Icon name="alert" size={20} className="ecu-left-out-icon" />
          <div className="grow">
            <div className="ecu-left-out-title">{tr("Nicht abgefragt: %1 (%2)", unit.name, hexId(unit.request, false))}</div>
            <div className="hint wrap">
              {tr("Das Abfragen kann bei manchen Autos dieser Marke die Alarmanlage auslösen. Fehler in diesem Gerät fehlen deshalb in der Liste.")}
            </div>
          </div>
          <Button disabled={!connected || running} onClick={() => void call("ask_left_out_unit", { request: unit.request })}>
            {tr("Trotzdem abfragen")}
          </Button>
        </Card>
      ))}

      {rows.length === 0 ? (
        <EmptyState
          card
          icon="cpu"
          title={emptyText ? undefined : t("caruspex::BmwPage", "Noch keine Steuergeräte.")}
          text={emptyText || (connected ? undefined : tr("Noch nicht gesucht. Verbinden, dann auf Steuergeräte suchen."))}
        >
          {connected ? null : (
            <Button variant="primary" icon="plug" onClick={() => navigate("connect")}>
              {t("caruspex::MainWindow", "Verbinden")}
            </Button>
          )}
          <div className="ecu-kinds" aria-hidden="true">
            {EMPTY_KINDS.map((kind) => (
              <Icon key={kind} name={kindIcon(kind)} size={18} />
            ))}
          </div>
        </EmptyState>
      ) : (
        <div className="ecu-columns">
          <Card className="ecu-list-card">
            <ul className="ecu-list" role="listbox">
              {rows.map((r) => {
                const count = r.dtcs.length;
                // A BMW keeps hundreds of old entries: only codes failing
                // now, confirmed or pending count as faults.
                // An older VW or Audi says itself which ones are there now.
                const active = r.dtcs.filter(isOlderVag(r) ? (d) => d.testFailed : isActive).length;
                const { tone, summary } = {
                  active: { tone: active > 0 ? "var(--bad)" : "var(--warn)", summary: active === 0 ? tr("nur Verlauf: %1", count) : tr("%1 aktiv, %2 im Verlauf", active, count - active) },
                  history: { tone: "var(--warn)", summary: tr("nur Verlauf: %1", count) },
                  clean: { tone: "var(--good)", summary: tr("in Ordnung") },
                  unread: { tone: "var(--text-muted)", summary: t("caruspex::DashboardPage", "Fehler nicht lesbar") },
                }[unitState(r)];
                return (
                  <li key={unitKey(r)} className="fade-in">
                    <button
                      type="button"
                      role="option"
                      aria-selected={isUnit(r, selected)}
                      className={cx("ecu-item", isUnit(r, selected) && "on")}
                      onClick={() => setSelected(unitKey(r))}
                    >
                      <span className="ecu-item-icon" style={{ color: tone }}>
                        <Icon name={kindIcon(r.kind)} size={18} />
                      </span>
                      <span className="ecu-item-text">
                        <span className="ecu-item-name">{unitName(r)}</span>
                        <span className="ecu-item-sub">
                          <span className="mono ltr">{unitId(r)}</span>
                          {"  ·  "}
                          <span style={{ color: tone }}>{summary}</span>
                        </span>
                      </span>
                    </button>
                  </li>
                );
              })}
            </ul>
          </Card>

          {current ? (
            <Card className="ecu-detail fade-in" key={current.request}>
              <div>
                <h2 className="page-title ecu-name">{unitName(current)}</h2>
                <div className="hint">
                  {current.bus === "kline" ? null : tr("Anfrage %1, Antwort %2", hexId(current.request, current.extended29), hexId(current.response, current.extended29))}
                </div>
              </div>
              <div className="ecu-facts">
                {current.systemName ? <Fact label={tr("Bezeichnung")} value={current.systemName} /> : null}
                {current.partNumber ? <Fact label={tr("Teilenummer")} value={current.partNumber} /> : null}
                {current.softwareVersion ? <Fact label={tr("Software")} value={current.softwareVersion} /> : null}
                {current.hardwareVersion ? <Fact label={tr("Hardware")} value={current.hardwareVersion} /> : null}
                {current.serial ? <Fact label={tr("Seriennummer")} value={current.serial} /> : null}
                {times?.answerMs != null ? (
                  <Fact words label={tr("Antwortzeit mit Adapter")} value={tr("etwa %1 ms", times.answerMs)} />
                ) : null}
                {times?.silentMs != null ? (
                  <Fact
                    words
                    label={tr("Schweigen nach Standardabfragen")}
                    value={times.silentMs > 0 ? tr("etwa %1 s", localeNumber(times.silentMs / 1000, 1)) : tr("keines")}
                  />
                ) : null}
              </div>
              {times?.silentMs ? (
                <div className="hint wrap">
                  {tr("Dieses Steuergerät antwortet nach jeder Standardabfrage, zum Beispiel der Drehzahl, eine Weile nicht. Das ist kein Fehler.")}
                </div>
              ) : null}
              {current.note ? <div className="hint wrap">{current.note}</div> : null}
              <hr className="divider" />
              <h3 className="section-title">{tr("Fehlerspeicher")}</h3>
              <div className="ecu-faults">
                {!current.dtcsRead ? (
                  <FindingRow
                    icon="info"
                    tint="var(--info)"
                    title={tr("Fehlerspeicher nicht lesbar")}
                    text={tr("Das Steuergerät hat geantwortet, gibt seinen Fehlerspeicher aber nicht heraus.")}
                  />
                ) : current.dtcs.length === 0 ? (
                  <FindingRow icon="check-circle" tint="var(--good)" title={tr("Kein Fehler gespeichert")} />
                ) : null}
                {current.dtcs.map((d) => {
                  const help = infos[helpKey(brand, current, codeForHelp(d))];
                  const info = help?.info;
                  const text = faultText(info, { code: d.code, text: d.text, unit: unitOf(current) });
                  const state: string[] = [];
                  if (d.testFailed) state.push(tr("gerade aktiv"));
                  if (d.confirmed) state.push(tr("gespeichert"));
                  else if (d.pending) state.push(tr("vorläufig"));
                  if (d.warningLamp) state.push(tr("Warnlampe an"));
                  let detail = state.join(" · ");
                  // The text of a code without a meaning has it already.
                  if (d.failureText && info?.known !== false) detail = `${d.failureText} · ${detail}`;
                  if (info?.known && info.sourceNote) detail += ` · ${info.sourceNote}`;
                  if (info?.advice) detail += `\n${info.advice}`;
                  return (
                    <FindingRow
                      key={d.code}
                      icon="alert"
                      tint={severityTone(info ? info.severity : 2)}
                      title={
                        <>
                          <span className="mono ltr">{d.code}</span>
                          {"  "}
                          {text}
                        </>
                      }
                      text={
                        <>
                          <span className="wrap">{detail}</span>
                          <FaultCauses help={help} />
                        </>
                      }
                      meta={info?.severityLabel}
                    />
                  );
                })}
              </div>
              {current.dtcsRead && current.dtcs.length > 0 && !isOlderVag(current) ? (
                <div>
                  <Button variant="danger" icon="trash" className="ecu-clear" onClick={() => void clearUnit(current)}>
                    {tr("Fehler dieses Steuergeräts löschen")}
                  </Button>
                </div>
              ) : null}
              {current.bus === "kline" && overKkl ? (
                <>
                  <hr className="divider" />
                  <h3 className="section-title">{t("caruspex::SettingsPage", "Messwerte")}</h3>
                  <Suspense fallback={null}>
                    <KklBlocks key={current.request} unit={current} disabled={running} />
                    <KklMore unit={current} />
                  </Suspense>
                </>
              ) : null}
            </Card>
          ) : null}
        </div>
      )}
    </Page>
  );
}
