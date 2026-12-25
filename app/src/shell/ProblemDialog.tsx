// "Report a problem": one window, one button. The report is ready when it
// opens; the only question is optional. "What is sent" shows the text of the
// backend, and exactly that text is sent, copied, saved or put on GitHub.
import { useEffect, useRef, useState } from "react";
import { call, type ProblemReports } from "../api";
import { Modal } from "../components/Modal";
import { toast } from "../components/Toast";
import { Button, Chip, Note, Spinner, TextInput } from "../components/ui";
import { translator } from "../i18n";
import { isMobileApp } from "../lib/platform";
import { useStore } from "../lib/store";
import { shortDateTime } from "../pages/garage/shared";
import { closeProblem, crashTitle, problemInput, problemStore, reportProblem, saysNothing, type Problem } from "../state/problem";
import { applySettings, settingsStore, useSettings } from "../state/session";
import { ISSUE_PAGE, SecurityLink } from "./ShareRecording";

const tr = translator("caruspex::Problem");
const tc = translator("caruspex::Crash");
const ts = translator("caruspex::Share");

const MAIL = "dev@senseiissei.dev";

// GitHub takes about 8000 characters in the address of a new issue. They
// count as written in the address, where a Chinese character has nine.
const ISSUE_LIMIT = 7000;

// What of `chars` fits into `most` characters of an address.
function fitting(chars: string[], most: number): string[] {
  let used = 0;
  const end = chars.findIndex((c) => (used += encodeURIComponent(c).length) > most);
  return end < 0 ? chars : chars.slice(0, end);
}

// The start says what it is about, the end has the last exchanges.
function shortened(text: string, most: number): string {
  if (encodeURIComponent(text).length <= most) return text;
  const chars = Array.from(text);
  const start = fitting(chars, most * 0.4);
  const end = fitting(chars.reverse(), most * 0.55).reverse();
  return `${start.join("")}\n...\n${end.join("")}`;
}

// The title comes from the cleaned report too: the error on screen may name a
// port or an address.
function reportTitle(text: string): string {
  const { kind, error = "" } = JSON.parse(text) as { kind?: string; error?: string };
  const first = Array.from(error.split("\n")[0]!).slice(0, 80).join("");
  return `${kind === "crash" ? "Crash" : "Problem"}: ${first}`.replace(/: $/, "");
}

// What the user wrote, out of the cleaned report as well.
function reportWords(text: string): string {
  return (JSON.parse(text) as { words?: string }).words ?? "";
}

// A report that says nothing by itself does not leave without a sentence.
export function needsWords(text: string): boolean {
  return saysNothing(text) && !reportWords(text).trim();
}

export function problemIssueUrl(text: string): string {
  const make = (words: string, report: string) => {
    const body = ["What I was doing:", words, "", "Report (without vehicle data):", "", "```json", report, "```"].join("\n");
    return `${ISSUE_PAGE}?title=${encodeURIComponent(reportTitle(text))}&body=${encodeURIComponent(body)}`;
  };
  const words = shortened(reportWords(text), ISSUE_LIMIT / 3);
  return make(words, shortened(text, ISSUE_LIMIT - make(words, "").length));
}

// Windows hands about 2000 characters of an address to the mail program and
// cuts off the rest without a word; phones take much more.
const MAIL_LIMIT = isMobileApp ? 30_000 : 1900;

// A mail with the whole report, or, when that is too long, one with a place
// to paste it.
export function problemMail(text: string, limit = MAIL_LIMIT): { url: string; whole: boolean } {
  const make = (words: string, report: string) => {
    const body = `What I was doing:\n${words}\n\nReport (without vehicle data):\n\n${report}\n`.replace(/\n/g, "\r\n");
    return `mailto:${MAIL}?subject=${encodeURIComponent(`Caruspex: ${reportTitle(text)}`)}&body=${encodeURIComponent(body)}`;
  };
  const url = make(reportWords(text), text);
  return url.length <= limit ? { url, whole: true } : { url: make("", "[Please paste the report here]"), whole: false };
}

// The small button at an error message.
export function ReportButton({ error, kind = "error", failed }: { error: string; kind?: string; failed?: boolean }) {
  return (
    <Button small variant="ghost" icon="message" className="report-button" onClick={() => reportProblem({ kind, error, failed })}>
      {tr("Problem melden")}
    </Button>
  );
}

export function ProblemHost() {
  const open = useStore(problemStore, (s) => s.open);
  return open ? <ProblemDialog problem={open} /> : null;
}

// A sentence to tap stands on a line of its own; the second tap takes it out.
export function toggleLine(words: string, line: string): string {
  const lines = words.split("\n");
  if (lines.includes(line)) return lines.filter((l) => l !== line).join("\n");
  return words.trim() ? `${words.trimEnd()}\n${line}` : line;
}

type Sent = { state: "sent" | "waiting" | "busy" | "refused"; number: string };

function ProblemDialog({ problem }: { problem: Problem }) {
  const receiver = useStore(problemStore, (s) => s.receiver);
  const [words, setWords] = useState("");
  const [answer, setAnswer] = useState(false);
  const [contact, setContact] = useState("");
  // The report for what is typed now; null while it is made anew, so nothing
  // can be sent that is not on screen.
  const [text, setText] = useState<string | null>(null);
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
    setText(null);
    const make = () =>
      void call("problem_draft", { input: problemInput(problem, words, mail) })
        .then((report) => {
          if (!current) return;
          setText(report);
          setShown(report);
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
    try {
      await navigator.clipboard.writeText(text);
      toast(tr("Kopiert."), "success");
    } catch (e) {
      toast(String(e), "warning");
    }
  };
  const save = async () => {
    if (text === null) return;
    const where = await call("save_text_file", {
      title: tr("Problem melden"),
      suggestedName: "caruspex-report.json",
      filters: [{ name: "JSON (*.json)", extensions: ["json"] }],
      content: text,
    });
    if (where) toast(ts("Gespeichert: %1", where), "success");
  };
  const github = () => {
    if (text !== null) void call("open_url", { url: problemIssueUrl(text) });
  };

  const email = async () => {
    if (text === null) return;
    const { url, whole } = problemMail(text);
    if (!whole) {
      try {
        await navigator.clipboard.writeText(text);
        toast(tr("Der ganze Bericht ist kopiert. Bitte füge ihn in die Mail ein."), "info", 12000);
      } catch (e) {
        toast(String(e), "warning");
        return;
      }
    }
    void call("open_url", { url }).catch((e: unknown) => toast(String(e), "warning"));
  };

  if (sent && sent.state !== "refused") return <Thanks sent={sent} />;

  return (
    <Modal
      icon={problem.crash ? "alert" : "message"}
      title={problem.crash ? crashTitle(problem.live ?? false) : tr("Problem melden")}
      onClose={closeProblem}
      footer={
        <div className="problem-foot">
          <Button variant="ghost" disabled={!ready} onClick={() => void copy()}>
            {tr("Text kopieren")}
          </Button>
          <Button variant="ghost" icon="download" disabled={!ready} onClick={() => void save()}>
            {ts("Datei speichern")}
          </Button>
          <Button variant={receiver ? "ghost" : "primary"} disabled={!ready} onClick={whenItSays(github)}>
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
            "Im Bericht steht nichts über dich: kein Name, kein Kennzeichen, keine Fahrgestellnummer. Drin sind der Fehler, das System und ob Bluetooth erlaubt ist, die Art von Adapter und Auto und die letzten Anfragen ans Auto.",
          )}
        </p>
        {receiver ? (
          <p className="muted small">{tr("Beim Senden sieht der Server deine IP-Adresse, wie jede Website. In die Meldung kommt sie nicht.")}</p>
        ) : (
          <p className="muted small">{tr("Auf GitHub ist die Meldung öffentlich und braucht ein Konto.")}</p>
        )}
        <p className="muted small">{tr("Per E-Mail ist die Meldung nicht anonym: Deine Mailadresse steht dann dabei.")}</p>
        <button type="button" className="problem-link" disabled={!ready} onClick={whenItSays(() => void email())}>
          {tr("Per E-Mail schicken")}
        </button>
        <details className="problem-more">
          <summary>{tr("Was wird gesendet?")}</summary>
          <pre className="share-sample mono selectable ltr" aria-busy={text === null}>
            {shown}
          </pre>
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

// "My reports" in the settings: what waits and the numbers of what was sent.
export function MyReports() {
  const open = useStore(problemStore, (s) => s.open);
  const [reports, setReports] = useState<ProblemReports | null>(null);
  const load = () => void call("problem_reports").then(setReports).catch(() => undefined);
  // Again after the window was closed.
  useEffect(load, [open]);
  if (!reports || reports.waiting.length + reports.sent.length === 0) return null;
  const forget = (id: string) => void call("problem_forget", { id }).then(load);
  const when = (seconds: number) => shortDateTime(new Date(seconds * 1000).toISOString());
  return (
    <div className="problem-list">
      <h3 className="section-title">{tr("Meine Meldungen")}</h3>
      <ul>
        {reports.waiting.map((r) => (
          <li key={r.id}>
            <span className="muted">{when(r.when)}</span>
            <span className="grow">{tr("Wird später gesendet")}</span>
            <Button small variant="ghost" icon="trash" title={tr("Löschen")} onClick={() => forget(r.id)} />
          </li>
        ))}
        {reports.sent.map((r) => (
          <li key={`${r.number}${r.when}`}>
            <span className="muted">{when(r.when)}</span>
            <strong className="mono selectable ltr">{r.number}</strong>
            <span className="grow problem-title">{r.title}</span>
          </li>
        ))}
      </ul>
      <div className="row">
        <span className="hint grow">{tr("Diese Liste liegt nur auf diesem Gerät.")}</span>
        {reports.sent.length > 0 ? (
          <Button small variant="ghost" onClick={() => forget("")}>
            {tr("Liste leeren")}
          </Button>
        ) : null}
      </div>
    </div>
  );
}
