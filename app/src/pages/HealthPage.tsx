// The health check (HealthPage.cpp): one button, about half a minute of
// reading, then a score with every finding explained in plain words, plus
// what is still missing for the emissions test and how to drive to finish it.
// Connected to a truck over SAE J1939 the same page runs the truck check:
// lamps and faults of every unit, then the broadcast values, and the units
// with their lamps take the place of the emissions test card.
import { useEffect, useState, type ReactNode } from "react";
import { call, type HealthFindingRow, type HealthRow } from "../api";
import { J1939UnitsCard } from "../components/J1939";
import { LimitDrift } from "../components/LimitDrift";
import { ScoreRing } from "../components/ScoreRing";
import { Term, TermStrip } from "../components/Term";
import { FindingRow } from "../components/Tiles";
import { UsualValues } from "../components/UsualValues";
import { KklNote } from "../components/KklInfo";
import { Button, Card, Page, PageHeader, Progress, Select } from "../components/ui";
import { t, translator } from "../i18n";
import { useAppEvent, useBackendEvent, useNewConnection } from "../lib/hooks";
import { gradeCaption, type Grade } from "../lib/rating";
import { navigate } from "../shell/nav";
import { kkl, notOverKkl, useOverKkl } from "../state/kLine";
import { useProMode, useSession } from "../state/session";
import { levelColour, levelIcon, stepLabel } from "./dashboard/findings";
import "./HealthPage.css";

const tr = translator("caruspex::HealthPage");
const tc = translator("caruspex::TruckCheck");
const tw = translator("caruspex::WhatToDoPage");
const MW = "caruspex::MainWindow";

// One finding: how urgent it is and what to do, the reason behind a tap.
function Finding({ f, open }: { f: HealthFindingRow; open: boolean }) {
  const row = (
    <FindingRow
      icon={levelIcon(f.level)}
      tint={levelColour(f.level)}
      title={f.title}
      text={
        <>
          {f.level > 0 ? <span className="health-step">{stepLabel(f)}</span> : null}
          <span className="wrap">{f.advice || f.explanation}</span>
        </>
      }
    />
  );
  return f.advice ? (
    <More row={row} open={open}>
      {f.explanation}
    </More>
  ) : (
    row
  );
}

function More({ row, open, children }: { row: ReactNode; open?: boolean; children: ReactNode }) {
  return (
    <details className="health-more" open={open}>
      <summary>{row}</summary>
      <div className="health-why wrap">{children}</div>
    </details>
  );
}

export default function HealthPage() {
  const connected = useSession((s) => s.connected);
  const overKkl = useOverKkl();
  const truck = useSession((s) => s.j1939);
  const pro = useProMode();
  const [running, setRunningState] = useState(false);
  const [duration, setDuration] = useState(30);
  const [percent, setPercent] = useState(0);
  const [step, setStep] = useState("");
  const [headline, setHeadline] = useState(() => tr("Bereit für den Check"));
  const [result, setResult] = useState<HealthRow | null>(null);
  // Bumped with every result, so the new rows fade in again.
  const [generation, setGeneration] = useState(0);

  const setRunning = (value: boolean) => {
    setRunningState(value);
    if (value) {
      setPercent(0);
      setHeadline(tr("Prüfe ..."));
    }
  };

  // setConnected(false) ends a running check.
  useEffect(() => {
    if (!connected) setRunningState(false);
  }, [connected]);

  useNewConnection(() => {
    setResult(null);
    setStep("");
    setHeadline(tr("Bereit für den Check"));
  });

  useBackendEvent("health_progress", ({ step: text, percent: value }) => {
    if (!running) setRunning(true);
    setPercent(value);
    setStep(text);
  });

  useBackendEvent("health_result", ({ row }) => {
    setRunningState(false);
    setStep(tr.n("%n {Prüfung|Prüfungen} ausgeführt.", row.checksRun));
    setHeadline(row.grade < 0 ? tr("Noch offen") : gradeCaption(row.grade as Grade));
    setResult(row);
    setGeneration((g) => g + 1);
  });

  // Developer aid for screenshots: open the page and start a short check.
  useAppEvent<string>("dev:page", (name) => {
    if (name !== "health-run") return;
    navigate("health");
    setRunning(true);
    setStep(t(MW, "Starte ..."));
    void call("run_health_check", { seconds: 12 });
  });

  const start = () => {
    setRunning(true);
    void call("run_health_check", { seconds: duration });
  };

  const durations = [
    { value: 15, label: tr("Kurz, 15 Sekunden") },
    { value: 30, label: tr("Normal, 30 Sekunden") },
    { value: 90, label: tr("Gründlich, 90 Sekunden") },
  ];

  const monitors = result?.monitors ?? [];
  const open = monitors.filter((m) => !m.complete).length;
  let monitorSummary = "";
  if (result) {
    if (monitors.length === 0) monitorSummary = overKkl ? notOverKkl() : tr("Das Auto hat keine Bereitschaftstests gemeldet.");
    else if (open === 0) monitorSummary = tr("Alle Tests abgeschlossen. Von dieser Seite steht der AU " + "nichts im Weg.");
    else
      monitorSummary = result.diesel
        ? tr.n(
            "%n Test(s) noch offen. Beim Diesel sollten für die AU möglichst " + "alle abgeschlossen sein. Unten steht, wie man sie fährt.",
            open,
          )
        : tr.n(
            "%n Test(s) noch offen. Beim Benziner wird ein offener Test oft " +
              "akzeptiert, sicherer ist es, vorher die Prüfstelle zu fragen. " +
              "Unten steht, wie man sie fährt.",
            open,
          );
  }
  const problems = result?.findings.filter((f) => f.level > 0) ?? [];
  const good = result?.findings.filter((f) => f.level === 0) ?? [];
  const complete = monitors.filter((m) => m.complete);
  // After a check with something to do, that is the next step. A truck has
  // its units with their lamps on this page instead.
  const todo = connected && !running && !truck && problems.length > 0;

  return (
    <Page className="health-page">
      <PageHeader
        eyebrow={truck ? tc("Lkw") : tr("Diagnose")}
        title={tr("Gesundheitscheck")}
        subtitle={
          truck
            ? tc(
                "Liest Warnlampen und Fehler jedes Steuergeräts und hört dann mit: Kühlmittel, Öl, Bordspannung, AdBlue, Partikelfilter und Ladeluft. Jeder Wert bekommt eine Ampel mit einem kurzen Grund.",
              )
            : tr(
                "Liest Fehler und Messwerte. Danach steht hier, was in Ordnung ist und was nicht.",
              )
        }
      />

      <KklNote>{kkl("Über das KKL-Kabel sendet der Motor nur einen Teil der Werte. Was sich damit nicht prüfen lässt, steht unter Nicht geprüft.")}</KklNote>

      <Card className="health-hero">
        <div className="health-hero-row">
          <ScoreRing
            size={230}
            score={result ? result.score : -1}
            caption={result ? tr("Gesundheit") : tr("Noch offen")}
            subcaption={result ? undefined : tr("Gesundheit")}
            busy={running}
          />
          <div className="health-hero-texts">
            <h2 className="headline health-headline">{headline}</h2>
            <p className="subtle health-summary">
              {result
                ? result.summary
                : truck
                  ? tc(
                      "Am besten mit warmem Motor im Leerlauf. Die Steuergeräte senden ihre Werte von selbst, Caruspex hört nur zu und ändert nichts am Fahrzeug.",
                    )
                  : tr(
                      "Am besten im Freien, mit warmem, laufendem Motor im Stand. Zwischendurch ein paar Sekunden leicht Gas geben, bis der Drehzahlmesser etwa 2500 zeigt: So wird das Ergebnis genauer.",
                    )}
            </p>
            {result?.truck && result.systemVolts ? (
              <div className="hint">{tc("Bordnetz: %1-V-Anlage, an der Batteriespannung erkannt.", result.systemVolts)}</div>
            ) : null}
            <div className="health-controls">
              {todo ? (
                <Button variant="primary" icon="lightbulb" className="health-start" onClick={() => navigate("todo")}>
                  {tw("Was soll ich jetzt tun?")}
                </Button>
              ) : null}
              {connected ? (
                <>
                  <Button variant={todo ? undefined : "primary"} icon="sparkles" className="health-start" disabled={running} onClick={start}>
                    {tr("Check starten")}
                  </Button>
                  <Select className="health-duration" aria-label={tr("Dauer der Messung")} value={duration} options={durations} onChange={setDuration} disabled={running} />
                </>
              ) : (
                <Button variant={todo ? undefined : "primary"} icon="plug" className="health-start" onClick={() => navigate("connect")}>
                  {t(MW, "Verbinden")}
                </Button>
              )}
              {running ? (
                <Button variant="ghost" onClick={() => void call("cancel_scan")}>
                  {tr("Abbrechen")}
                </Button>
              ) : null}
            </div>
            {running ? <Progress value={percent} /> : null}
            {step ? <div className="hint">{step}</div> : null}
          </div>
        </div>
      </Card>

      {result && !truck ? <LimitDrift /> : null}
      {result?.usual ? <UsualValues rows={result.usual} /> : null}

      {result || truck ? (
        <div className="health-columns">
          {result ? (
            <Card className="health-findings" title={tr("Befunde")}>
              {problems.length > 1 ? <div className="subtle">{tw("Das Dringendste steht oben.")}</div> : null}
              <div className="health-list" key={generation}>
                {problems.length === 0 ? (
                  <FindingRow
                    icon="check-circle"
                    tint="var(--good)"
                    title={tr("Nichts gefunden")}
                    text={tr("Alle Prüfungen, die dieses Auto zulässt, sind " + "unauffällig.")}
                  />
                ) : (
                  problems.map((f, i) => (
                    <div key={i} className="fade-in" style={{ animationDelay: `${i * 50}ms` }}>
                      <Finding f={f} open={pro} />
                    </div>
                  ))
                )}
              </div>
              {good.length > 0 ? (
                <details className="fold" open={pro}>
                  <summary>{`${tr("In Ordnung")} (${good.length})`}</summary>
                  <div className="health-list">
                    {good.map((f, i) => (
                      <div key={i}>
                        <Finding f={f} open={pro} />
                      </div>
                    ))}
                  </div>
                </details>
              ) : null}
              {result.notChecked.length > 0 ? (
                <details className="fold" open={pro}>
                  <summary>{`${tr("Nicht geprüft")} (${result.notChecked.length})`}</summary>
                  <div className="fold-body">
                    <div className="subtle">{tr("Was dieses Auto nicht meldet oder was die Messung " + "nicht hergab.")}</div>
                    <ul className="health-skipped hint">
                      {result.notChecked.map((s, i) => (
                        <li key={i}>{s}</li>
                      ))}
                    </ul>
                  </div>
                </details>
              ) : null}
            </Card>
          ) : null}

          <div className="health-side">
            {truck ? (
              <J1939UnitsCard />
            ) : (
              <Card title={<Term id="readiness">{tr("Bereit für die AU?")}</Term>}>
                <div>{monitorSummary}</div>
                <div className="subtle">
                  {tr("Die Bereitschaftstests zeigen, ob das Auto seine " + "Selbstprüfungen seit dem letzten Löschen abgeschlossen hat.")}
                </div>
                <div className="health-list" key={generation}>
                  {monitors
                    .filter((m) => !m.complete)
                    .map((m, i) => (
                      <div key={i}>
                        <More
                          open={pro}
                          row={<FindingRow icon="clock" tint="var(--warn)" title={m.name} text={m.typicalTime || undefined} meta={tr("offen")} />}
                        >
                          {`${m.explanation}\n${tr("So fahren: %1", m.drivePattern)}`}
                          {m.coldStart ? `\n${tr("Braucht einen Kaltstart, also " + "erst nach einigen Stunden " + "Standzeit beginnen.")}` : ""}
                        </More>
                      </div>
                    ))}
                </div>
                {complete.length > 0 ? (
                  <details className="fold" open={pro}>
                    <summary>{`${tr("Abgeschlossene Tests")} (${complete.length})`}</summary>
                    <ul className="health-skipped hint">
                      {complete.map((m, i) => (
                        <li key={i}>{m.name}</li>
                      ))}
                    </ul>
                  </details>
                ) : null}
              </Card>
            )}
          </div>
        </div>
      ) : null}

      {truck ? null : <TermStrip end ids={["dtc", "readiness", "mil", "ltft"]} />}
    </Page>
  );
}
