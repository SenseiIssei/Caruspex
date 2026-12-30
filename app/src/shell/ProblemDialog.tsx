// "Report a problem": the report is ready when the window opens, and the only
// question is optional. The text of the backend stands there, and exactly
// that text is sent, copied, saved, put on GitHub or into a mail. Loaded when
// it opens (ProblemHost).
import { useEffect, useRef, useState } from "react";
import { call } from "../api";
import { Modal } from "../components/Modal";
import { toast } from "../components/Toast";
import { Button, Chip, Note, Spinner, TextInput } from "../components/ui";
import { translator } from "../i18n";
import { copyText } from "../lib/clipboard";
import { MAIL } from "../lib/issue";
import { makeDraft, needsWords, problemIssue, problemMail, type Draft } from "../lib/reportText";
import { useStore } from "../lib/store";
import { closeProblem, crashTitle, problemInput, problemStore, saysNothing, type Problem } from "../state/problem";
import { applySettings, settingsStore, useSettings } from "../state/session";
import { sendReport } from "./sendReport";
import { PasteNote, SecurityLink } from "./ShareRecording";
import { canCheck, openWholeCheck } from "../state/wholeCheckOpen";

const tr = translator("caruspex::Problem");
const tc = translator("caruspex::Crash");
const ts = translator("caruspex::Share");
const tu = translator("caruspex::Usability");
const tw = translator("caruspex::WholeCheck");

// A sentence to tap stands on a line of its own; the second tap takes it out.
export function toggleLine(words: string, line: string): string {
  const lines = words.split("\n");
  if (lines.includes(line)) return lines.filter((l) => l !== line).join("\n");
  return words.trim() ? `${words.trimEnd()}\n${line}` : line;
}

type Sent = { state: "sent" | "waiting" | "busy" | "refused"; number: string };

export default function ProblemDialog({ problem }: { problem: Problem }) {
  const receiver = useStore(problemStore, (s) => s.receiver);
  const [words, setWords] = useState("");
  const [answer, setAnswer] = useState(false);
  const [contact, setContact] = useState("");
  // The report for what is typed now; null while it is made anew, so nothing
  // can be sent that is not on screen.
  const [draft, setDraft] = useState<Draft | null>(null);
  const text = draft?.text ?? null;
  const [shown, setShown] = useState("");
  const [sending, setSending] = useState(false);
  const [sent, setSent] = useState<Sent | null>(null);
  const field = useRef<HTMLTextAreaElement>(null);
  const [missing, setMissing] = useState(false);
  const alone = shown !== "" && saysNothing(shown);

  // What helps most to find a cause, for whoever does not like to type.
  const sentences = [tr("Es war das erste Mal"), tr("Früher ging es"), tr("Es passiert jedes Mal")];
  const example =
    problem.kind === "connect" || problem.kind === "lost"
      ? tr("Zum Beispiel: Ich wollte den Adapter verbinden.")
      : tr("Zum Beispiel: Ich wollte den Fehlerspeicher lesen.");

  const mail = answer ? contact.trim() : "";
  const first = useRef(true);
  useEffect(() => {
    let current = true;
    setDraft(null);
    const make = () =>
      void makeDraft(problemInput(problem, words, mail))
        .then((made) => {
          if (!current) return;
          setDraft(made);
          setShown(made.text);
        })
        .catch((e: unknown) => toast(String(e), "warning"));
    const timer = setTimeout(make, first.current ? 0 : 250);
    first.current = false;
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [problem, words, mail]);

  const ready = text !== null && !sending;
  const whenItSays = (go: () => void) => () => {
    const empty = text !== null && needsWords(text);
    setMissing(empty);
    if (empty) field.current?.focus();
    else go();
  };
  const send = async () => {
    if (text === null) return;
    setSending(true);
    try {
      setSent(await call("problem_send", { text, automatic: false }));
    } catch {
      setSent({ state: "refused", number: "" });
    }
    setSending(false);
  };
  const copy = async () => {
    if (text === null) return;
    if (await copyText(text)) toast(tr("Kopiert."), "success");
    else toast(tu("Kopieren ging nicht, bitte den Text markieren."), "warning");
  };
  const save = async () => {
    if (text === null) return;
    try {
      const where = await call("save_text_file", {
        title: tr("Problem melden"),
        suggestedName: "caruspex-report.json",
        filters: [{ name: "JSON (*.json)", extensions: ["json"] }],
        content: text,
      });
      if (where) toast(ts("Gespeichert: %1", where), "success");
    } catch (e) {
      toast(String(e), "warning");
    }
  };
  const take = (to: "github" | "mail") => {
    if (draft === null) return;
    const write = to === "github" ? problemIssue : problemMail;
    void sendReport(to, (copied) => write(draft, copied), draft.text);
  };

  if (sent && sent.state !== "refused") return <Thanks sent={sent} />;

  return (
    <Modal
      icon={problem.crash ? "alert" : "message"}
      className="writing"
      title={problem.crash ? crashTitle(problem.live ?? false) : tr("Problem melden")}
      onClose={closeProblem}
      footer={
        <div className="problem-foot">
          <Button variant={receiver ? "ghost" : undefined} disabled={!ready} onClick={whenItSays(() => take("mail"))}>
            {tr("Per E-Mail schicken")}
          </Button>
          <Button variant={receiver ? "ghost" : "primary"} disabled={!ready} onClick={whenItSays(() => take("github"))}>
            {tc("Auf GitHub melden")}
          </Button>
          {receiver ? (
            <Button variant="primary" disabled={!ready} onClick={whenItSays(() => void send())}>
              {sending ? <Spinner size={14} /> : null}
              {mail ? tr("Senden") : tr("Anonym senden")}
            </Button>
          ) : null}
        </div>
      }
    >
      <div className="problem-body">
        {problem.live ? <p>{tc("Die Verbindung zum Auto ist ab jetzt gestört. Bitte Caruspex neu starten.")}</p> : null}
        {problem.error && !problem.crash ? <Note tone="var(--bad)" icon="alert" title={problem.error} /> : null}
        {sent ? (
          <Note tone="var(--warn)" icon="alert">
            {tr("Die Meldung wurde nicht angenommen. Du kannst sie kopieren oder auf GitHub melden.")}
          </Note>
        ) : null}
        {/* These need more than the last exchanges to be understood. */}
        {["connect", "lost", "scan"].includes(problem.kind) && canCheck() ? (
          <div className="problem-link-row">
            <p className="muted small">{tw("Fehlen Steuergeräte oder klappt die Verbindung nicht, hilft die komplette Prüfung am meisten.")}</p>
            <Button
              small
              icon="search"
              onClick={() => {
                closeProblem();
                openWholeCheck();
              }}
            >
              {tw("Auto komplett prüfen")}
            </Button>
          </div>
        ) : null}
        <label className="problem-field">
          <span>{alone ? tr("Was ist passiert?") : tr("Was wolltest du tun? (freiwillig)")}</span>
          {alone && missing && !words.trim() ? (
            <span className="warn" role="alert">
              {tr("Im Bericht steht noch nichts über den Fehler. Bitte schreib kurz, was passiert ist.")}
            </span>
          ) : (
            <span className="muted small">{tr("Ein kurzer Satz hilft sehr beim Suchen.")}</span>
          )}
          <textarea
            ref={field}
            className="textarea problem-words"
            rows={3}
            maxLength={1000}
            placeholder={example}
            value={words}
            onChange={(e) => setWords(e.target.value)}
          />
        </label>
        <div className="problem-chips">
          {sentences.map((s) => (
            <Chip key={s} on={words.split("\n").includes(s)} onClick={() => setWords(toggleLine(words, s))}>
              {s}
            </Chip>
          ))}
        </div>
        <p className="muted small">
          {tr(
            "Im Bericht steht nicht, wer du bist: kein Name, kein Kennzeichen, von der Fahrgestellnummer nur Hersteller, Modell und Baujahr. Drin sind der Fehler, das System und ob Bluetooth erlaubt ist, die Art von Adapter und Auto, die letzten Anfragen ans Auto und die letzten Seiten und Knöpfe.",
          )}
        </p>
        <ul className="problem-ways muted small">
          {receiver ? (
            <li>
              <strong>{tr("Anonym senden")}:</strong> {tr("Beim Senden sieht der Server deine IP-Adresse, wie jede Website. In die Meldung kommt sie nicht.")}
            </li>
          ) : null}
          <li>
            <strong>GitHub:</strong> {tr("Öffentlich, und dein GitHub-Name steht dabei. Du brauchst ein Konto.")}
          </li>
          <li>
            <strong>{tr("E-Mail")}:</strong> {tr("Nicht öffentlich, geht an %1. Deine Mailadresse steht dabei.", MAIL)}
          </li>
        </ul>
        <details className="problem-more" open>
          <summary>{tr("Was wird gesendet?")}</summary>
          <pre className="share-sample mono selectable ltr" aria-busy={text === null}>
            {shown}
          </pre>
          <div className="row">
            <Button small variant="ghost" disabled={!ready} onClick={() => void copy()}>
              {tr("Text kopieren")}
            </Button>
            <Button small variant="ghost" icon="download" disabled={!ready} onClick={() => void save()}>
              {ts("Datei speichern")}
            </Button>
          </div>
        </details>
        {receiver ? (
          <details className="problem-more" onToggle={(e) => setAnswer(e.currentTarget.open)}>
            <summary>{tr("Ich möchte eine Antwort")}</summary>
            <label className="problem-field">
              <span>{tr("Deine Mailadresse (freiwillig)")}</span>
              <TextInput value={contact} onChange={setContact} />
            </label>
            <p className="muted small">{tr("Die Adresse steht dann im Bericht. Er ist damit nicht mehr anonym.")}</p>
          </details>
        ) : null}
        <PasteNote />
        <SecurityLink />
      </div>
    </Modal>
  );
}

function Thanks({ sent }: { sent: Sent }) {
  const { autoReport, autoReportAsked } = useSettings();
  // Offered once, after the first report.
  const [offer] = useState(!autoReport && !autoReportAsked);
  const answer = (autoReport: boolean) => {
    void applySettings({ ...settingsStore.get().values, autoReport, autoReportAsked: true });
    closeProblem();
  };
  return (
    <Modal
      small
      icon="check-circle"
      title={tr("Danke für deine Meldung!")}
      onClose={() => (offer ? answer(false) : closeProblem())}
      footer={
        offer ? (
          <>
            <Button onClick={() => answer(false)}>{tr("Nein")}</Button>
            <Button variant="primary" onClick={() => answer(true)}>
              {tr("Einschalten")}
            </Button>
          </>
        ) : (
          <Button variant="primary" onClick={closeProblem}>
            {ts("Schließen")}
          </Button>
        )
      }
    >
      <div className="problem-body">
        {sent.state === "sent" ? (
          <p>
            {tr("Nummer deiner Meldung:")} <strong className="mono selectable ltr">{sent.number}</strong>
          </p>
        ) : (
          <p>
            {sent.state === "busy"
              ? tr("Der Server nimmt gerade keine Meldungen an. Caruspex versucht es später von selbst noch einmal.")
              : tr("Gerade kein Internet. Caruspex sendet die Meldung, sobald es wieder geht.")}
          </p>
        )}
        {offer ? (
          <>
            <h3 className="section-title">{tr("Probleme künftig von selbst anonym melden")}</h3>
            <p className="muted">
              {tr("Klappt etwas nicht, geht der Bericht ohne Nachfrage raus. In den Einstellungen lässt sich das jederzeit abschalten.")}
            </p>
          </>
        ) : null}
      </div>
    </Modal>
  );
}
