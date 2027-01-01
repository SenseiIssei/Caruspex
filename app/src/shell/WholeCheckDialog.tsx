// "Auto komplett prüfen": one press reads the whole car, writes down all of
// it and ends with one file for somebody who can find out why something is
// missing (state/wholeCheck.ts). Nothing leaves the computer by itself.
import { useEffect, useRef, useState } from "react";
import { call } from "../api";
import { Icon } from "../components/Icon";
import { Modal } from "../components/Modal";
import { toast } from "../components/Toast";
import { Button, Note, Progress, Spinner } from "../components/ui";
import { translator } from "../i18n";
import { copyText } from "../lib/clipboard";
import { MAIL, mailTo } from "../lib/issue";
import { useStore } from "../lib/store";
import { driving, problemStore } from "../state/problem";
import { useReadAll, type AnyStep, type StepState } from "../state/readAll";
import { useSession } from "../state/session";
import { checkWholeCar, giveUp, type CheckResult } from "../state/wholeCheck";
import { lastWay, wholeCheckStore } from "../state/wholeCheckOpen";
import { navigate } from "./nav";
import "../components/ReadSteps.css";

const tr = translator("caruspex::WholeCheck");
const tp = translator("caruspex::Problem");
const ts = translator("caruspex::Share");
const td = translator("caruspex::DashboardPage");
const te = translator("caruspex::EcuPage");
const tu = translator("caruspex::Usability");
const tm = translator("caruspex::MainWindow");
const ta = translator("caruspex::Access");

const PAGE = 200;

const NAMES: Record<AnyStep, () => string> = {
  connect: () => tm("Verbinden"),
  adapter: () => tr("Adapter testen"),
  car: () => td("Auto erkennen"),
  values: () => tr("Alle Werte einmal lesen"),
  faults: () => td("Fehler und Bereitschaft"),
  units: () => td("Jedes Steuergerät einzeln"),
};

const MARK = {
  waiting: ["clock", "var(--text-faint)"],
  done: ["check-circle", "var(--good)"],
  failed: ["info", "var(--warn)"],
  impossible: ["info", "var(--text-faint)"],
  stopped: ["info", "var(--text-faint)"],
} as const;

function told(state: StepState): string {
  if (state === "failed") return tr("Keine Antwort");
  if (state === "impossible") return td("Bei diesem Auto nicht möglich");
  return state === "stopped" ? tr("Ausgelassen") : "";
}

function Steps({ steps }: { steps: Partial<Record<AnyStep, StepState>> }) {
  const unit = useReadAll((s) => s.unit);
  return (
    <ol className="read-all-steps">
      {(Object.entries(steps) as [AnyStep, StepState][]).map(([id, state]) => (
        <li key={id} className="read-all-step" aria-current={state === "running" ? "step" : undefined}>
          <span className="read-all-mark">
            {state === "running" ? <Spinner size={18} /> : <Icon name={MARK[state][0]} size={18} style={{ color: MARK[state][1] }} />}
          </span>
          <div className="read-all-texts">
            <div className="read-all-title">{NAMES[id]()}</div>
            <div className="subtle">
              {id === "units" && state === "running" && unit ? te("Frage %1 (%2 von %3)", unit.name, unit.index + 1, unit.total) : told(state)}
            </div>
            {id === "units" && state === "running" && unit ? <Progress value={(unit.index / unit.total) * 100} /> : null}
          </div>
        </li>
      ))}
    </ol>
  );
}

// The raw log in parts, read from the disk one at a time.
function RawLog({ lines }: { lines: number }) {
  const [from, setFrom] = useState(0);
  const [shown, setShown] = useState<string[] | null>(null);
  useEffect(() => {
    let current = true;
    setShown(null);
    void call("check_lines", { from }).then(
      (part) => current && setShown(part),
      () => current && setShown([]),
    );
    return () => void (current = false);
  }, [from]);
  return (
    <>
      <pre className="share-sample mono selectable ltr" aria-busy={shown === null}>
        {shown?.join("\n")}
      </pre>
      <div className="row">
        <Button small variant="ghost" disabled={from === 0} onClick={() => setFrom(from - PAGE)}>
          {ta("Zurück")}
        </Button>
        <span className="muted small">{tr("Zeile %1 bis %2 von %3", Math.min(from + 1, lines), Math.min(from + PAGE, lines), lines)}</span>
        <Button small variant="ghost" disabled={from + PAGE >= lines} onClick={() => setFrom(from + PAGE)}>
          {ta("Weiter")}
        </Button>
      </div>
    </>
  );
}

// What came out, in one or two sentences.
export function outcome({ connected, moved, run, units }: Pick<CheckResult, "connected" | "moved" | "run" | "units">): string {
  if (!connected) return tr("Es kam keine Verbindung zustande. Jeder Versuch steht in der Datei.");
  if (moved) return tr("Das Auto fährt, deshalb hat Caruspex aufgehört. Bitte im Stand noch einmal prüfen.");
  if (units === 0) return tr("Kein Steuergerät hat geantwortet. Wen Caruspex gefragt hat und wie lange es gewartet hat, steht in der Datei.");
  const found = units === 1 ? tr("1 Steuergerät hat geantwortet.") : tr("%1 Steuergeräte haben geantwortet.", units);
  const missing = Object.values(run.steps ?? {}).some((s) => s === "failed" || s === "stopped");
  return missing ? `${found} ${tr("Nicht alles ließ sich lesen.")}` : `${found} ${tr("Alles ließ sich lesen.")}`;
}

const kilobytes = (bytes: number): number => Math.max(1, Math.round(bytes / 1024));

export default function WholeCheckDialog() {
  const connected = useSession((s) => s.connected);
  const receiver = useStore(problemStore, (s) => s.receiver);
  const reading = useReadAll((s) => s.running);
  const steps = useReadAll((s) => s.steps);
  const [phase, setPhase] = useState<"ready" | "running" | "done">("ready");
  const [result, setResult] = useState<CheckResult | null>(null);
  const [rawOpen, setRawOpen] = useState(false);
  const [sending, setSending] = useState(false);
  const [number, setNumber] = useState("");
  const [refused, setRefused] = useState("");
  const here = useRef(true);
  useEffect(() => {
    here.current = true;
    return () => void (here.current = false);
  }, []);

  const close = () => {
    giveUp();
    wholeCheckStore.set({ open: false });
  };
  const start = async () => {
    setPhase("running");
    try {
      const made = await checkWholeCar();
      if (!here.current) {
        // Closed while the file was made: it goes, unless a new one is due.
        if (!wholeCheckStore.get().open) giveUp();
        return;
      }
      setResult(made);
      setPhase("done");
    } catch (e) {
      if (!here.current) return;
      toast(String(e), "warning");
      setPhase("ready");
    }
  };
  const save = async (): Promise<boolean> => {
    try {
      const where = await call("check_save", { title: tr("Auto komplett prüfen") });
      if (where) toast(ts("Gespeichert: %1", where), "success");
      return where !== null;
    } catch (e) {
      toast(String(e), "warning");
      return false;
    }
  };
  const mail = async () => {
    if (!result || !(await save())) return;
    const text = `${tr("Bitte hänge die Datei %1 an diese Mail an.", result.file.name)}\n\n${tr("Was hat nicht geklappt?")}\n`;
    try {
      await call("open_url", { url: mailTo(`Caruspex: ${result.file.name}`, text).url });
      toast(tr("Die Datei hängt noch nicht an der Mail. Bitte zieh sie aus dem Ordner hinein."), "info", 12000);
    } catch {
      toast(tr("Es ließ sich kein Mailprogramm öffnen. Bitte schick die Datei an %1.", MAIL), "warning", 12000);
    }
  };
  const send = async () => {
    setSending(true);
    setRefused("");
    const sent = await call("check_send").catch(() => ({ state: "refused" as const, number: "" }));
    setSending(false);
    if (sent.state === "sent") setNumber(sent.number);
    else setRefused(sent.state === "waiting" ? tr("Gerade kein Internet. Die Datei lässt sich trotzdem speichern.") : tr("Der Server hat die Datei nicht angenommen. Du kannst sie speichern und per Mail schicken."));
  };
  const copy = async () => {
    if (await copyText(number)) toast(tp("Kopiert."), "success");
    else toast(tu("Kopieren ging nicht, bitte den Text markieren."), "warning");
  };

  const way = connected || lastWay() !== null;
  const footer =
    phase === "running" ? (
      <Button icon="x" onClick={close}>
        {te("Abbrechen")}
      </Button>
    ) : phase === "done" && number ? (
      <Button variant="primary" onClick={close}>
        {ts("Schließen")}
      </Button>
    ) : phase === "done" ? (
      <div className="problem-foot">
        <Button variant="ghost" icon="download" onClick={() => void save()}>
          {ts("Datei speichern")}
        </Button>
        {/* The mail is for when there is nobody to send to, or it failed. */}
        {receiver && !refused ? null : (
          <Button variant={receiver ? "ghost" : "primary"} onClick={() => void mail()}>
            {tr("Speichern und Mail öffnen")}
          </Button>
        )}
        {receiver ? (
          <Button variant="primary" disabled={sending} onClick={() => void send()}>
            {sending ? <Spinner size={14} /> : null}
            {tr("Datei senden")}
          </Button>
        ) : null}
      </div>
    ) : way ? (
      <Button variant="primary" icon="search" disabled={reading || driving()} onClick={() => void start()}>
        {tr("Jetzt prüfen")}
      </Button>
    ) : (
      <Button
        variant="primary"
        icon="plug"
        onClick={() => {
          close();
          navigate("connect");
        }}
      >
        {tm("Verbinden")}
      </Button>
    );

  return (
    <Modal icon="search" title={tr("Auto komplett prüfen")} onClose={close} footer={footer}>
      <div className="problem-body">
        {phase === "ready" ? (
          <>
            <p>{tr("Findet Caruspex Steuergeräte nicht oder klappt die Verbindung nicht? Diese Prüfung liest alles einmal und schreibt mit, was Adapter und Auto sagen. Am Ende hast du eine Datei, mit der sich die Ursache finden lässt.")}</p>
            <p className="muted">{tr("Es wird nur gelesen, nichts gelöscht und nichts verstellt. Bitte Zündung an, im Stand. Das dauert ein paar Minuten.")}</p>
            {way ? null : <Note icon="plug">{tr("Dafür muss der Adapter verbunden sein. Klappt das Verbinden nicht, findest du diese Prüfung auch neben der Fehlermeldung.")}</Note>}
            {way && !connected ? <Note icon="plug">{tr("Caruspex versucht dabei noch einmal, so zu verbinden wie zuletzt.")}</Note> : null}
          </>
        ) : null}
        {phase === "running" ? (
          <>
            {steps ? <Steps steps={steps} /> : <Spinner />}
            <p className="muted small">{tr("Bitte Zündung an lassen und den Adapter nicht abziehen.")}</p>
          </>
        ) : null}
        {phase === "done" && result ? (
          <>
            {number ? (
              <Note tone="var(--good)" icon="check-circle" title={tr("Danke, die Datei ist angekommen.")}>
                <p>
                  {tr("Nummer der Datei:")} <strong className="mono selectable ltr">{number}</strong>{" "}
                  <Button small variant="ghost" onClick={() => void copy()}>
                    {tp("Text kopieren")}
                  </Button>
                </p>
                <p>{tr("Schreibst du dazu auf GitHub, nenn einfach diese Nummer. Dort ist alles öffentlich, die Datei selbst nicht.")}</p>
              </Note>
            ) : null}
            {refused ? (
              <Note tone="var(--warn)" icon="alert">
                {refused}
              </Note>
            ) : null}
            <p>{outcome(result)}</p>
            {result.file.early ? (
              <Note tone="var(--warn)" icon="alert">
                {result.file.early}
              </Note>
            ) : null}
            <Steps steps={result.run.steps ?? {}} />
            <p className="muted small">
              {tr(
                "Die Datei hat %1 KB. Darin stehen alle Anfragen an Adapter und Auto mit Antwort und Zeit, die Fehlercodes und dein System. Entfernt sind Seriennummern, Namen und Ordner, und von der Fahrgestellnummer bleiben nur Hersteller, Modell und Baujahr.",
                kilobytes(result.file.bytes),
              )}
            </p>
            {number ? null : (
              <p className="muted small">
                {receiver
                  ? tp("Beim Senden sieht der Server deine IP-Adresse, wie jede Website. In die Meldung kommt sie nicht.")
                  : tp("Nicht öffentlich, geht an %1. Deine Mailadresse steht dabei.", MAIL)}
              </p>
            )}
            <details className="problem-more">
              <summary>{tr("Zusammenfassung ansehen")}</summary>
              <pre className="share-sample mono selectable ltr">{result.file.report}</pre>
            </details>
            <details className="problem-more" onToggle={(e) => setRawOpen(e.currentTarget.open)}>
              <summary>{tr("Rohlog ansehen")}</summary>
              {rawOpen ? <RawLog lines={result.file.lines} /> : null}
            </details>
          </>
        ) : null}
      </div>
    </Modal>
  );
}
