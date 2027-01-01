// The card of "Alles auslesen" on the start page: the steps with what each
// one found, filled in while the car answers (state/readAll.ts).
import type { ReactNode } from "react";
import { Icon } from "../../components/Icon";
import { Button, Card, Progress, Spinner } from "../../components/ui";
import { translator } from "../../i18n";
import { navigate } from "../../shell/nav";
import { WholeCheckButton } from "../../shell/WholeCheckHost";
import type { PageId } from "../../shell/pages";
import { useAllFaults } from "../../state/allFaults";
import { driving, playing } from "../../state/problem";
import { stopReading, useReadAll, type StepId, type StepState } from "../../state/readAll";
import { useSession } from "../../state/session";
import { openTestReport } from "../../state/testReport";
import { hasFaults, isActive, unitName } from "../../lib/unitFaults";

const tr = translator("caruspex::DashboardPage");
const te = translator("caruspex::EcuPage");
const tt = translator("caruspex::TestReport");

const MARK = {
  waiting: { icon: "clock", tone: "var(--text-faint)" },
  done: { icon: "check-circle", tone: "var(--good)" },
  failed: { icon: "info", tone: "var(--warn)" },
  impossible: { icon: "info", tone: "var(--text-faint)" },
  stopped: { icon: "info", tone: "var(--text-faint)" },
} as const;

function Step({ state, title, page, children }: { state: StepState; title: string; page?: PageId; children: ReactNode }) {
  const goesOn = useReadAll((s) => s.madeWay);
  const open = page && state === "done";
  return (
    <li className="read-all-step" aria-current={state === "running" ? "step" : undefined}>
      <span className="read-all-mark">
        {state === "running" ? <Spinner size={18} /> : <Icon name={MARK[state].icon} size={18} style={{ color: MARK[state].tone }} />}
      </span>
      <div className="read-all-texts">
        <div className="read-all-title">{title}</div>
        <div className="subtle">{state === "waiting" ? tr("Kommt noch") : state === "stopped" ? (goesOn ? te("Geht von selbst weiter.") : te("Abgebrochen.")) : state === "impossible" ? tr("Bei diesem Auto nicht möglich") : null}</div>
        {children}
      </div>
      {open ? (
        <Button variant="ghost" icon="chevron-right" aria-label={title} onClick={() => navigate(page)} />
      ) : null}
    </li>
  );
}

function CarStep({ state: told }: { state: StepState }) {
  // The scan of the last step can still find a VIN (state/unitVin.ts).
  const vin = useSession((s) => s.vin || (s.unitVin?.vin ?? ""));
  const state = told === "failed" && vin ? "done" : told;
  const identity = useSession((s) => s.identity);
  let text = "";
  if (state === "failed") text = tr("Das Auto hat keine Fahrgestellnummer gemeldet.");
  else if (identity) text = identity.known ? [identity.title, identity.subtitle].filter(Boolean).join(" · ") : vin;
  else if (state === "done") text = vin;
  return (
    <Step state={state} title={tr("Auto erkennen")}>
      <div className="subtle">{text}</div>
    </Step>
  );
}

function FaultsStep({ state }: { state: StepState }) {
  // With those of the units, so that the page names one number only.
  const faults = useAllFaults();
  const status = useSession((s) => s.status);
  const parts: string[] = [];
  if (state === "failed") parts.push(tr("Der Fehlerspeicher ließ sich nicht lesen."));
  else if (state === "done") {
    const n = faults.length;
    parts.push(n === 0 ? tr("Kein Fehler gespeichert.") : n === 1 ? tr("1 Eintrag im Fehlerspeicher.") : tr("%1 Einträge im Fehlerspeicher.", n));
    const open = status?.monitorReady.filter((ready) => !ready).length ?? 0;
    if (open > 0) parts.push(`${open === 1 ? tr("1 Bereitschaftstest noch offen") : tr("%1 Bereitschaftstests noch offen", open)}.`);
  }
  return (
    <Step state={state} title={tr("Fehler und Bereitschaft")} page="faults">
      <div className="subtle">{parts.join(" ")}</div>
    </Step>
  );
}

function UnitsStep({ state }: { state: StepState }) {
  const { unit, note } = useReadAll((s) => ({ unit: s.unit, note: s.unitsNote }));
  const units = useSession((s) => s.udsEcus);
  const leftOut = useSession((s) => s.udsLeftOut);
  const started = state !== "waiting";
  let text = "";
  if (state === "running" && unit) text = te("Frage %1 (%2 von %3)", unit.name, unit.index + 1, unit.total);
  else if (state === "done") {
    text = te("%1 Steuergeräte gefunden, %2 davon mit Fehlern.", units.length, units.filter(hasFaults).length);
    if (note) text += ` ${note}`;
  } else if (state === "impossible") text = note;
  else if (state === "failed") {
    text =
      note ||
      te("Kein Steuergerät hat geantwortet. Manche Autos lassen über die Buchse nur das Motorsteuergerät antworten, dann hilft nur die Werkstatt.");
  }
  return (
    <Step state={state} title={tr("Jedes Steuergerät einzeln")} page="ecus">
      <div className="subtle">{text}</div>
      {state === "running" && unit ? <Progress value={(unit.index / unit.total) * 100} /> : null}
      {started && units.length > 0 ? (
        <ul className="read-all-units">
          {units.map((u) => (
            <li key={`${u.request}-${u.response}-${u.bus ?? ""}`} className={hasFaults(u) ? "bad" : undefined}>
              {unitName(u)}
              {hasFaults(u) ? <strong>{u.dtcs.filter(isActive).length}</strong> : null}
              {!u.dtcsRead ? <span className="faint">{tr("Fehler nicht lesbar")}</span> : null}
            </li>
          ))}
        </ul>
      ) : null}
      {/* The count alone would read as if every unit had been asked. */}
      {started && leftOut.length > 0 ? (
        <div className="subtle">
          {tr("Nicht gefragt, weil das die Alarmanlage auslösen kann: %1", leftOut.map((u) => u.name).join(", "))}
        </div>
      ) : null}
    </Step>
  );
}

const STEP: Record<StepId, (props: { state: StepState }) => ReactNode> = { car: CarStep, faults: FaultsStep, units: UnitsStep };

export function ReadAllCard() {
  const { steps, running, stopping, byItself } = useReadAll((s) => ({ steps: s.steps, running: s.running, stopping: s.stopping, byItself: s.byItself }));
  if (!steps) return null;
  return (
    <Card
      className="read-all fade-in"
      title={tr("Alles auslesen")}
      icon="sparkles"
      actions={
        running ? (
          <Button icon="x" disabled={stopping} onClick={() => stopReading()}>
            {stopping ? tr("Wird abgebrochen ...") : te("Abbrechen")}
          </Button>
        ) : undefined
      }
    >
      <div className="subtle">
        {running && byItself ? `${tr("Caruspex sieht dieses Auto zum ersten Mal und liest es deshalb einmal ganz aus.")} ` : ""}
        {tr("Es wird nur gelesen, nichts gelöscht oder verstellt.")}
      </div>
      <ol className="read-all-steps">
        {(Object.keys(STEP) as StepId[]).map((id) => {
          const One = STEP[id];
          return steps[id] ? <One key={id} state={steps[id]} /> : null;
        })}
      </ol>
      {/* Units that are missing: the file of the check says why. */}
      {!running && (steps.units === "failed" || steps.car === "failed") ? <WholeCheckButton /> : null}
      {/* The demo car and a recording prove nothing about a car. */}
      {!running && !playing() && !driving() ? (
        <div className="read-all-report">
          <span className="subtle">{tt("Hat alles gestimmt? Dein Bericht zeigt anderen, ob Caruspex an diesem Auto funktioniert.")}</span>
          <Button icon="message" onClick={openTestReport}>
            {tt("Testbericht erstellen")}
          </Button>
        </div>
      ) : null}
    </Card>
  );
}
