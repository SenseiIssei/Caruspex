// "Testbericht": a few questions only the driver can answer, the whole
// report word for word, and the ways to send it. Built when it is opened.
import { useEffect, useRef, useState } from "react";
import { call } from "../api";
import { Modal } from "../components/Modal";
import { toast } from "../components/Toast";
import { Button, Check, Segmented } from "../components/ui";
import { translator } from "../i18n";
import { copyText } from "../lib/clipboard";
import { openIssue } from "../lib/issue";
import { PasteNote, SecurityLink } from "./ShareRecording";
import { closeTestReport, mailUrl, makeTestReport, type Answer, type Answers, type TestReport, type TestRun } from "../state/testReport";

const tr = translator("caruspex::TestReport");
const tp = translator("caruspex::Problem");
const ts = translator("caruspex::Share");
const tu = translator("caruspex::Usability");

function Question({ text, value, onChange }: { text: string; value: Answer; onChange: (value: Answer) => void }) {
  return (
    <div className="problem-field test-question">
      <span>{text}</span>
      <Segmented<Answer>
        value={value}
        onChange={onChange}
        options={[
          { value: "yes", label: tr("Ja") },
          { value: "no", label: tr("Nein") },
          { value: "", label: tr("Weiß nicht") },
        ]}
      />
    </div>
  );
}

export default function TestReportDialog({ run }: { run: TestRun }) {
  const [answers, setAnswers] = useState<Answers>({ car: "", lamp: "", codes: false, words: "" });
  // Null while it is made anew, so nothing goes out that is not on screen.
  const [report, setReport] = useState<TestReport | null>(null);
  const [shown, setShown] = useState("");
  const change = (part: Partial<Answers>) => {
    setReport(null);
    setAnswers((a) => ({ ...a, ...part }));
  };

  const first = useRef(true);
  useEffect(() => {
    let current = true;
    const make = () =>
      void makeTestReport(run, answers)
        .then((made) => {
          if (!current) return;
          setReport(made);
          setShown(made.text);
        })
        .catch((e: unknown) => toast(String(e), "warning"));
    const timer = setTimeout(make, first.current ? 0 : 250);
    first.current = false;
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [run, answers]);

  const copy = async (text: string, said: string, failed: string) => {
    const copied = await copyText(text);
    if (copied) toast(said, "success");
    else toast(failed, "warning", 12000);
  };
  const save = async (text: string) => {
    try {
      const where = await call("save_text_file", {
        title: tr("Testbericht"),
        suggestedName: "caruspex-test-report.txt",
        filters: [{ name: "Text (*.txt)", extensions: ["txt"] }],
        content: text,
      });
      if (where) toast(ts("Gespeichert: %1", where), "success");
    } catch (e) {
      toast(String(e), "warning");
    }
  };
  const open = (opening: Promise<unknown>) => void opening.catch((e: unknown) => toast(String(e), "warning"));
  const mail = async (text: string) => {
    const { url, whole } = mailUrl(text);
    // The mail opens all the same, with a place to paste the report.
    if (!whole) await copy(text, tr("Der Bericht ist kopiert. Bitte in die Mail einfügen."), tp("Das Kopieren ging nicht. Bitte drück hier auf „Text kopieren“ und füge den Bericht dort ein."));
    open(call("open_url", { url }));
  };

  return (
    <Modal
      icon="message"
      title={tr("Testbericht")}
      onClose={closeTestReport}
      footer={
        <div className="problem-foot">
          <Button variant="ghost" disabled={!report} onClick={() => report && void copy(report.text, tp("Kopiert."), tu("Kopieren ging nicht, bitte den Text markieren."))}>
            {tp("Text kopieren")}
          </Button>
          <Button variant="ghost" icon="download" disabled={!report} onClick={() => report && void save(report.text)}>
            {ts("Datei speichern")}
          </Button>
          <Button disabled={!report} onClick={() => report && void mail(report.text)}>
            {tr("Per E-Mail schicken")}
          </Button>
          <Button variant="primary" disabled={!report} onClick={() => report && open(openIssue(report.form))}>
            {tr("Auf GitHub öffnen")}
          </Button>
        </div>
      }
    >
      <div className="problem-body">
        {run.known ? <Question text={tr("Ist das Auto richtig erkannt?")} value={answers.car} onChange={(car) => change({ car })} /> : null}
        {run.lamp !== null ? (
          <Question
            text={run.lamp ? tr("Caruspex sagt: Die Motorlampe ist an. Stimmt das?") : tr("Caruspex sagt: Die Motorlampe ist aus. Stimmt das?")}
            value={answers.lamp}
            onChange={(lamp) => change({ lamp })}
          />
        ) : null}
        <label className="problem-field">
          <span>{tr("Was ging nicht oder war falsch? (freiwillig)")}</span>
          <textarea
            className="textarea problem-words"
            rows={3}
            maxLength={500}
            value={answers.words}
            onChange={(e) => change({ words: e.target.value })}
          />
        </label>
        {run.codes.length > 0 ? (
          <Check checked={answers.codes} onChange={(codes) => change({ codes })}>
            {tr("Fehlercodes in den Bericht aufnehmen")}
          </Check>
        ) : null}
        <h3 className="section-title">{tr("Das steht im Bericht")}</h3>
        <pre className="share-sample test-report mono selectable ltr" aria-busy={!report}>
          {shown}
        </pre>
        <p className="muted small">
          {tr("Caruspex schreibt weder Fahrgestellnummer noch Kennzeichen hinein. Hinaus geht der Bericht erst, wenn du ihn abschickst.")}
        </p>
        <p className="muted small">{tr("Auf GitHub ist der Bericht öffentlich und braucht ein Konto. Bei einer Mail ist deine Mailadresse für den Empfänger sichtbar.")}</p>
        <PasteNote />
        <SecurityLink />
      </div>
    </Modal>
  );
}
