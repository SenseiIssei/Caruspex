// The fault memory (FaultsPage.cpp): every code with how urgent it is, and
// for the selected one what it means, whether the car may still be driven,
// where on the car to look, the usual causes and what one can check without
// a workshop. The most urgent one comes first, in the words of "what to do".
// Clearing sits below the faults, with what it does; the Profi mode has all
// buttons at the top.
import { lazy, Suspense, useEffect, useMemo, useRef, useState, type CSSProperties, type KeyboardEvent, type ReactNode } from "react";
import { call } from "../api";
import type { DtcInfo, FaultRow, FreezeFrameRow, ZoneInfo } from "../api";
import { CarZone } from "../api";
import { Icon } from "../components/Icon";
import { ProHint } from "../components/ProHint";
import { confirm } from "../components/Modal";
import { toast } from "../components/Toast";
import { Term, TermStrip } from "../components/Term";
import { Button, Card, Page, PageHeader, Pill } from "../components/ui";
import { kindNote } from "../components/FaultCauses";
import { VehicleDiagram } from "../components/VehicleDiagram";
import { J1939UnitsCard } from "../components/J1939";
import { t, translator } from "../i18n";
import { faultCode, faultDetails } from "../lib/faultDetails";
import { codeForHelp, faultHelp } from "../lib/faultHelp";
import type { TermId } from "../lib/glossary";
import { emitApp } from "../lib/store";
import { quantity } from "../lib/units";
import { navigate } from "../shell/nav";
import { useAppEvent, useBackendEvent, useNewConnection } from "../lib/hooks";
import { unreadText, unreadUnits } from "../lib/unitFaults";
import { usePhoneLayout } from "../lib/platform";
import { useAllFaults } from "../state/allFaults";
import { faultUrgency, isUnconfirmed } from "../state/advice";
import { noClearingNote, useOverKkl } from "../state/kLine";
import type { DashboardFinding } from "../state/session";
import { useProMode, useSession, useSettings } from "../state/session";
import { ClearCard } from "./faults/ClearCard";
import { tierTitle } from "./dashboard/tiers";
import "./FaultsPage.css";

// Only a car with a cleared or repaired fault needs them.
const RepairHoldsCard = lazy(() => import("./faults/RepairHoldsCard"));
const PastRepairs = lazy(() => import("./faults/PastRepairs"));

const tr = translator("caruspex::FaultsPage");
const tw = translator("caruspex::WhatToDoPage");
const tt = translator("caruspex::Truck");

// Colour for a Severity value (severityColour in FaultsPage.cpp): Info, Low,
// Medium, High, Critical.
export function severityColor(severity: number): string {
  switch (severity) {
    case 0: return "var(--info)";
    case 1: return "var(--good)";
    case 2: return "var(--warn)";
    case 3: return "var(--bad)";
    case 4: return "var(--critical)";
  }
  return "var(--text-muted)";
}

// The same as one of the four tones the start page and the report know.
export function severityTone(severity: number): DashboardFinding["tone"] {
  switch (severity) {
    case 0: return "info";
    case 1: return "good";
    case 2: return "warn";
  }
  return "bad";
}

interface Entry {
  fault: FaultRow;
  info: DtcInfo;
  where: ZoneInfo;
}

// The most urgent first, as on "what to do"; the car's own order inside.
function byUrgency(a: Entry, b: Entry): number {
  return faultUrgency(a.info.severity, a.fault) - faultUrgency(b.info.severity, b.fault) || b.info.severity - a.info.severity;
}

function pad(n: number): string {
  return String(n).padStart(2, "0");
}

export default function FaultsPage() {
  const connected = useSession((s) => s.connected);
  // With those of the airbag, the ABS ... once the units were scanned.
  const faults = useAllFaults();
  const obd = useSession((s) => s.faults.length);
  const scanned = useSession((s) => s.udsEcus.length > 0);
  const haveFaults = useSession((s) => s.haveFaults);
  const unread = useSession((s) => unreadText(unreadUnits(s.udsEcus)));
  const frames = useSession((s) => s.freezeFrames);
  const brand = useSession((s) => s.identity?.codeBrand ?? "");
  const body = useSession((s) => s.identity?.body ?? 0);
  // A truck over SAE J1939: faults from DM1 and DM2, cleared with DM11 and DM3.
  const truck = useSession((s) => s.j1939);
  const overKkl = useOverKkl();
  const settings = useSettings();
  const pro = useProMode();
  const phone = usePhoneLayout();

  const [entries, setEntries] = useState<Entry[]>([]);
  const [selected, setSelected] = useState(-1);
  const [clearLog, setClearLog] = useState<string[]>([]);
  const [clearLogVisible, setClearLogVisible] = useState(false);
  const logRef = useRef<HTMLPreElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const detailRef = useRef<HTMLDivElement>(null);

  // onFaults: every code with the meaning for this brand. A new list keeps
  // the selected code if it still has it, else the first entry is selected.
  const selectedCode = useRef("");
  useEffect(() => {
    if (faults.length === 0) {
      setEntries([]);
      setSelected(-1);
      return;
    }
    let cancelled = false;
    void Promise.all(faults.map((f) => faultHelp(codeForHelp(f), brand, f.unit))).then((found) => {
      if (cancelled) return;
      const sorted = faults.map((fault, i) => ({ fault, info: found[i]!.info, where: found[i]!.where })).sort(byUrgency);
      setEntries(sorted);
      setSelected(Math.max(0, sorted.findIndex((e) => faultCode(e.fault) === selectedCode.current)));
    });
    return () => {
      cancelled = true;
    };
  }, [faults, brand]);

  useEffect(() => {
    const el = logRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [clearLog]);

  useNewConnection(() => {
    setClearLog([]);
    setClearLogVisible(false);
  });

  useBackendEvent("clear_progress", ({ line }) => {
    setClearLogVisible(true);
    setClearLog((lines) => [...lines, line]);
  });

  useBackendEvent("clear_finished", ({ everythingGone, remaining }) => {
    setClearLog((lines) => [
      ...lines,
      everythingGone
        ? tr("Fertig: der Speicher ist leer.")
        : remaining === null
          ? t("caruspex::DashboardPage", "Der Fehlerspeicher ließ sich nicht lesen.")
          : tr(
            "Fertig: %1 Einträge bleiben stehen. Das heißt, die Ursache besteht noch. Der Reiter Fehlerspeicher zeigt oben rechts am Fahrzeug, wo zu suchen ist.",
            remaining,
          ),
    ]);
  });

  const throttle = entries.some((e) => e.fault.throttleRelated || e.info.throttleRelated);
  const zones = useMemo(() => {
    const set = new Set<CarZone>();
    for (const e of entries) if (e.where.zone !== CarZone.Unknown) set.add(e.where.zone);
    return [...set];
  }, [entries]);
  const current = selected >= 0 && selected < entries.length ? entries[selected]! : null;
  selectedCode.current = current ? faultCode(current.fault) : "";
  const clearAttempts = settings.clearAttempts > 0 ? settings.clearAttempts : 1;

  const askAndClear = async () => {
    if (settings.confirmClear) {
      const ok = await confirm({
        title: tr("Fehlerspeicher löschen"),
        text: (
          <>
            <div className="strong">{tr("Fehlerspeicher wirklich löschen?")}</div>
            <div className="subtle" style={{ marginTop: 8 }}>
              {truck
                ? tt(
                    "Gelöscht werden die aktiven Fehler (DM11) und die früheren Fehler (DM3) aller Steuergeräte am J1939-Bus. Manche Steuergeräte setzen dabei auch Zähler und gelernte Werte zurück, die die Werkstatt noch braucht.\n\nLöschen ersetzt keine Reparatur.",
                  )
                : tr(
                    "Die Motorkontrollleuchte geht aus, und das Auto muss seine Selbsttests neu machen. Direkt danach fällt es durch die Abgasuntersuchung, bis es damit nach ein paar normalen Fahrten fertig ist.\n\nLöschen ersetzt keine Reparatur.",
                  )}
            </div>
          </>
        ),
        confirm: tr("Ja, löschen"),
        cancel: tr("Abbrechen"),
        danger: true,
        icon: "alert",
      });
      if (!ok) return;
    }
    void call("clear_faults");
  };

  const askAndBruteForce = async () => {
    if (settings.confirmClear) {
      const ok = await confirm({
        title: tr("Hartnäckig löschen"),
        text: (
          <>
            <div className="strong">{tr("Mehrfach löschen und jedes Mal nachprüfen?")}</div>
            <div className="subtle" style={{ marginTop: 8 }}>
              {tr(
                "Es wird bis zu %1-mal gelöscht. Nach jedem Versuch wird nachgelesen, ob der Speicher wirklich leer ist. Bleibt etwas stehen, wird zwischendurch die Verbindung neu aufgebaut, weil manche Steuergeräte den Löschbefehl nur direkt nach dem Wecken annehmen.\n\nWas das nicht kann: einen Fehler beseitigen, dessen Ursache noch besteht. Der steht sofort wieder drin, egal wie oft gelöscht wird. Löschen ersetzt keine Reparatur.\n\nDie Bereitschaftstests werden dabei ebenfalls zurückgesetzt.",
                clearAttempts,
              )}
            </div>
          </>
        ),
        confirm: tr("Ja, hartnäckig löschen"),
        cancel: tr("Abbrechen"),
        danger: true,
        icon: "alert",
      });
      if (!ok) return;
    }
    setClearLog([]);
    setClearLogVisible(true);
    void call("bruteforce_clear", { attempts: clearAttempts });
  };

  const exportCsv = async () => {
    if (faults.length === 0) return;
    const now = new Date();
    const stamp = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}_${pad(now.getHours())}-${pad(now.getMinutes())}`;
    const lines = [tr("Code;Art;Bedeutung")];
    // The meaning for the brand of the car, as the list shows it.
    for (const f of faults) {
      const info = entries.find((e) => e.fault === f)?.info;
      const text = info?.known && !truck ? info.text : f.text;
      lines.push(`${faultCode(f)};${f.kind};${text.replaceAll(";", ",")}`);
    }
    const filter = tr("CSV (*.csv)");
    try {
      await call("save_text_file", {
        title: tr("Speichern"),
        suggestedName: tr("fehlerspeicher_%1.csv", stamp),
        filters: [{ name: filter.replace(/\s*\(.*\)\s*$/, "") || "CSV", extensions: ["csv"] }],
        content: `${lines.join("\n")}\n`,
      });
    } catch {
      toast(`${tr("Fehler")}: ${tr("Datei lässt sich nicht schreiben.")}`, "error", 6000);
    }
  };

  // Arrow keys move through the list like they did in the QListWidget.
  const onListKey = (e: KeyboardEvent<HTMLDivElement>) => {
    if (entries.length === 0) return;
    let next = selected;
    if (e.key === "ArrowDown") next = Math.min(entries.length - 1, selected + 1);
    else if (e.key === "ArrowUp") next = Math.max(0, selected - 1);
    else if (e.key === "Home") next = 0;
    else if (e.key === "End") next = entries.length - 1;
    else return;
    e.preventDefault();
    setSelected(next);
    listRef.current?.querySelectorAll<HTMLElement>(".fault-item")[next]?.focus();
  };

  // On a phone the explanation is below the list, often out of sight.
  const select = (index: number) => {
    setSelected(index);
    if (phone) detailRef.current?.scrollIntoView({ block: "start" });
  };

  // "What to do" opens the page at one fault.
  useAppEvent<string>("faults:show", (code) => {
    const index = entries.findIndex((e) => e.fault.code === code);
    // The page has to be on screen first.
    if (index >= 0) setTimeout(() => select(index));
  });

  // A click on a lit part of the car picks the first entry that sits there.
  const onZoneClick = (zone: CarZone) => {
    const index = entries.findIndex((e) => e.where.zone === zone);
    if (index >= 0) setSelected(index);
  };

  const emptyText =
    haveFaults && faults.length === 0
      ? unread
        ? `${t("caruspex::DashboardPage", "Kein Fehler gespeichert.")} ${unread}`
        : tr("Kein Fehler gespeichert. Gut so.")
      : tr("Noch nichts gelesen. Nach dem Verbinden stehen hier die Einträge, mit Erklärung.");

  const clearLimits = overKkl ? (
    <div className="hint">{noClearingNote()}</div>
  ) : connected && faults.length > obd ? (
    <div className="hint">
      {tr("Löschen wirkt hier meist nur auf Motor und Getriebe. Die Einträge anderer Steuergeräte bleiben stehen.")}
    </div>
  ) : null;
  const clearProgress = clearLogVisible ? (
    <pre ref={logRef} className="faults-clear-log mono selectable fade-in">
      {clearLog.join("\n")}
    </pre>
  ) : null;

  return (
    <Page className="faults-page">
      <PageHeader
        eyebrow={tr("Diagnose")}
        title={tr("Fehlerspeicher")}
        subtitle={tr("Was das Auto gemeldet hat und ob du weiterfahren darfst.")}
      />

      <div className="faults-actions">
        {connected ? (
          <Button variant="primary" icon="refresh" onClick={() => void call("read_faults")}>
            {tr("Neu einlesen")}
          </Button>
        ) : (
          <Button variant="primary" icon="plug" onClick={() => navigate("connect")}>
            {tw("Verbinden")}
          </Button>
        )}
        {pro ? (
          <>
            {overKkl ? null : (
              <Button variant="danger" icon="trash" disabled={!connected} onClick={() => void askAndClear()}>
                {tr("Fehler löschen")}
              </Button>
            )}
            {truck || overKkl ? null : (
              <Button variant="danger" disabled={!connected} onClick={() => void askAndBruteForce()}>
                {tr("Hartnäckig löschen")}
              </Button>
            )}
            <Button icon="download" disabled={!connected || faults.length === 0} onClick={() => void exportCsv()}>
              {tr("Als CSV speichern")}
            </Button>
          </>
        ) : null}
        <span className="spacer" />
        {connected && haveFaults ? (
          <span className="subtle faults-summary">
            {faults.length === 0 ? tr("Kein Eintrag im Speicher") : tr.n("%n {Eintrag|Einträge}", faults.length)}
          </span>
        ) : null}
      </div>

      {pro ? clearLimits : null}

      {connected && truck ? <J1939UnitsCard /> : null}

      {connected && throttle ? (
        <div className="faults-throttle fade-in">
          {tr("Mindestens ein Code betrifft die Drosselklappe. Löschen allein reicht da erfahrungsgemäß nicht, die Klappe muss angelernt werden.")}
        </div>
      ) : null}
      {connected && throttle ? <ProHint text={tw("Die Drosselklappe anlernen kann der Profimodus.")} page="throttle" /> : null}

      {pro ? clearProgress : null}

      <div className="faults-columns">
        {entries.length > 0 ? (
          <Card className="faults-list-card">
            <div className="faults-list" ref={listRef} role="listbox" aria-label={tr("Fehlerspeicher")} onKeyDown={onListKey}>
              {entries.map((e, i) => {
                const tone = severityColor(e.info.severity);
                const meta: string[] = [];
                if (pro) meta.push(e.fault.kind);
                else if (isUnconfirmed(e.fault)) meta.push(tr("noch nicht bestätigt"));
                if (e.fault.ecu) meta.push(e.fault.ecu);
                if (pro && e.info.systemName) meta.push(e.info.systemName);
                return (
                  <button
                    key={`${e.fault.code}-${i}`}
                    type="button"
                    role="option"
                    aria-selected={i === selected}
                    tabIndex={i === selected || (selected < 0 && i === 0) ? 0 : -1}
                    className={`fault-item fade-in${i === selected ? " selected" : ""}`}
                    style={{ "--tone": tone, animationDelay: `${Math.min(i, 12) * 40}ms` } as CSSProperties}
                    onClick={() => select(i)}
                  >
                    <span className="fault-bar" />
                    <span className="fault-main">
                      <span className="fault-top">
                        <span className="fault-code mono ltr">{faultCode(e.fault)}</span>
                        <span className="fault-text">{e.info.known && !truck ? e.info.text : e.fault.text}</span>
                        <span className="fault-pill">{tierTitle(faultUrgency(e.info.severity, e.fault))}</span>
                      </span>
                      {e.where.part ? (
                        <span className="fault-could">
                          {t("caruspex::FaultCauses", "Betroffenes Teil")}: {e.where.part.name}
                        </span>
                      ) : null}
                      {e.info.causes.length > 0 ? (
                        <span className="fault-could">
                          {t("caruspex::FaultCauses", "Was es sein kann")}: {e.info.causes.slice(0, 3).join(" · ")}
                        </span>
                      ) : null}
                      <span className="fault-meta">{meta.join("  ·  ")}</span>
                    </span>
                  </button>
                );
              })}
            </div>
          </Card>
        ) : null}

        {current ? (
          <div className="faults-detail-place" ref={detailRef}>
            <FaultDetail entry={current} frames={frames} zones={zones} body={body} pro={pro} onZoneClick={onZoneClick} brand={brand} />
          </div>
        ) : (
          <Card className="faults-empty">
            <div className="faults-empty-inner fade-in" key={emptyText}>
              <Icon name="check-circle" size={46} stroke={1.4} className="faint" />
              <div className="subtle">{emptyText}</div>
            </div>
          </Card>
        )}
      </div>

      {scanned ? null : (
        <ProHint
          text={tw("Hier steht der Fehlerspeicher des Motors. Airbag, ABS, Getriebe und alle anderen Steuergeräte liest der Profimodus.")}
          page="ecus"
        />
      )}

      {pro && !overKkl ? (
        <div className="hint faults-footer">
          {tr(
            "Löschen setzt auch die Bereitschaftstests zurück. Direkt danach fällt eine Abgasuntersuchung durch, bis das Auto wieder ein paar vollständige Fahrzyklen gelaufen ist. Ein Fehler, dessen Ursache noch da ist, kommt nach kurzer Fahrt zurück.",
          )}
        </div>
      ) : !pro && connected && (faults.length > 0 || clearLogVisible) ? (
        <ClearCard
          onClear={overKkl ? null : () => void askAndClear()}
          onClearRepeatedly={truck || overKkl ? null : () => void askAndBruteForce()}
          onExport={faults.length > 0 ? () => void exportCsv() : null}
        >
          {clearLimits}
          {clearProgress}
        </ClearCard>
      ) : null}

      <Suspense>
        <RepairHoldsCard />
      </Suspense>

      <TermStrip end ids={["dtc", "dtc-stored", "dtc-pending", "dtc-permanent", "mil", "freeze-frame"]} />
    </Page>
  );
}

function FaultDetail({
  entry,
  frames,
  zones,
  body,
  pro,
  onZoneClick,
  brand,
}: {
  entry: Entry;
  frames: FreezeFrameRow[];
  zones: CarZone[];
  body: number;
  pro: boolean;
  onZoneClick: (zone: CarZone) => void;
  brand: string;
}) {
  const { fault, info, where } = entry;
  const tone = severityColor(info.severity);
  const kindTerm: TermId = fault.stored ? "dtc-stored" : fault.permanent ? "dtc-permanent" : "dtc-pending";
  // The technical side of the entry, name and value.
  const facts: { name: string; value: ReactNode }[] = [];
  if (fault.kind) facts.push({ name: tr("Art"), value: <Term id={kindTerm}>{fault.kind}</Term> });
  if (fault.ecu) facts.push({ name: tr("Steuergerät"), value: fault.ecu });
  facts.push(...faultDetails(fault));
  if (info.systemName) facts.push({ name: tr("System"), value: info.systemName });
  if (info.severityLabel) facts.push({ name: tr("Schwere des Codes"), value: info.severityLabel });
  if (info.manufacturerSpecific && info.familyLabel) facts.push({ name: tr("Herstellercode"), value: info.familyLabel });
  if (info.sourceNote) facts.push({ name: tr("Quelle"), value: info.sourceNote });

  // The freeze frame the control unit stored together with this code.
  const match = frames.find((f) => (f.fullCode ?? f.dtc) === faultCode(fault)) ?? null;
  const frameRows = match ? match.values.filter((v) => v.pid !== 0x02) : [];

  return (
    <Card className="faults-detail" style={{ "--tone": tone } as CSSProperties}>
      <div className="fade-in faults-detail-inner" key={faultCode(fault)}>
        <div className="faults-detail-head">
          <span className="faults-detail-code mono ltr">{faultCode(fault)}</span>
          <Pill tone={tone}>{tierTitle(faultUrgency(info.severity, fault))}</Pill>
        </div>
        <h2 className="section-title">{info.known ? info.text : fault.text}</h2>
        {info.known ? null : <div className="hint">{tr("genaue Bedeutung unbekannt, das ist die Gruppe")}</div>}

        <div className="faults-advice">
          <div className="strong">{tr("Darf ich weiterfahren?")}</div>
          <div>{info.advice}</div>
          {isUnconfirmed(fault) ? (
            <div className="subtle">
              {tr("Noch nicht bestätigt: das Steuergerät hat den Fehler einmal bemerkt und prüft bei den nächsten Fahrten weiter.")}
            </div>
          ) : null}
        </div>

        <VehicleDiagram
          className="faults-diagram"
          body={body}
          anatomy
          affected={zones}
          focus={where.zone}
          onZoneClick={onZoneClick}
        />
        <div className="faults-where">
          {where.zone !== CarZone.Unknown ? (
            <div className="subtle grow">
              {where.part ? <div className="strong">{t("caruspex::FaultCauses", "Betroffenes Teil")}: {where.part.name}</div> : null}
              {tr("Wo nachsehen: %1. %2", where.name, where.hint)}
            </div>
          ) : (
            <span className="grow" />
          )}
          <Button
            small
            icon="cube"
            onClick={() => {
              navigate("xray");
              if (where.zone !== CarZone.Unknown) emitApp("xray:zone", { zone: where.zone, part: where.part, brand });
            }}
          >
            {t("caruspex::XrayPage", "In 3D ansehen")}
          </Button>
        </div>

        {info.causes.length > 0 ? (
          <section className="faults-section">
            <div className="eyebrow">{tr("Häufige Ursachen")}</div>
            {info.causes.map((c, i) => (
              <div key={i} className="faults-cause">
                <span>{`${i + 1}.`}</span>
                <span>{c}</span>
              </div>
            ))}
            {info.fromKind ? <div className="hint">{kindNote()}</div> : null}
          </section>
        ) : null}

        <Suspense>
          <PastRepairs code={info.code} />
        </Suspense>

        {info.checks.length > 0 ? (
          <section className="faults-section">
            <div className="eyebrow">{tr("Selbst nachsehen")}</div>
            {info.checks.map((c, i) => (
              <div key={i} className="faults-check">
                <Icon name="check" size={14} className="faults-check-icon" />
                <span>{c}</span>
              </div>
            ))}
          </section>
        ) : null}

        {info.costClass !== 0 ? (
          <div className="hint">{tr("Kosten in der Werkstatt: %1. %2", info.costLabel, info.costHint)}</div>
        ) : null}

        <details className="fold" open={pro}>
          <summary>{tr("Technische Angaben")}</summary>
          <div className="fold-body">
            <div className="faults-section">
              {facts.map((f) => (
                <div key={f.name} className="faults-frame-row">
                  <span className="subtle grow">{f.name}</span>
                  <span className="strong">{f.value}</span>
                </div>
              ))}
            </div>
            {match && match.values.length > 0 ? (
              <section className="faults-section">
                <div className="eyebrow">
                  <Term id="freeze-frame">{tr("Was im Moment des Fehlers los war")}</Term>
                </div>
                {frameRows.map((v) => (
                  <div key={v.pid} className="faults-frame-row">
                    <span className="subtle grow">{v.name}</span>
                    <span className="strong num">{v.text ? v.text : quantity(v.value, v.unit, 1, v.name)}</span>
                  </div>
                ))}
              </section>
            ) : null}
          </div>
        </details>
      </div>
    </Card>
  );
}
