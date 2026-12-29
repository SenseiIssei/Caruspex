// "What was it in the end?": after a repair the owner picks the part out of
// a fixed list, so answers of many cars can be counted. It stays with the
// car; passing it on is a second, voluntary step that shows every word first.
import { useEffect, useState } from "react";
import { call, type GarageRepair, type ProblemInput, type RepairParts } from "../../api";
import { Modal } from "../../components/Modal";
import { toast } from "../../components/Toast";
import { Button, Chip, Note, Spinner } from "../../components/ui";
import { translator } from "../../i18n";
import { copyText } from "../../lib/clipboard";
import { ISSUE_PAGE, mailTo, openIssue } from "../../lib/issue";
import { useStore } from "../../lib/store";
import { PasteNote, SecurityLink } from "../../shell/ShareRecording";
import { findCar, useGarage } from "../../state/garage";
import { problemStore } from "../../state/problem";
import { answerFor, noteRepair, noteShared } from "../../state/repairs";
import { session, useSession } from "../../state/session";

const tr = translator("caruspex::Repairs");
const tp = translator("caruspex::Problem");
const tu = translator("caruspex::Usability");

const NOTHING = "nothing";

export function useRepairParts(code: string, brand: string): RepairParts | null {
  const [parts, setParts] = useState<RepairParts | null>(null);
  useEffect(() => {
    let current = true;
    void call("repair_parts", { code, brand })
      .then((p) => current && setParts(p))
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, [code, brand]);
  return parts;
}

export const partName = (parts: RepairParts | null, id: string): string => parts?.parts.find((p) => p.id === id)?.name ?? id;

// Below a cleared code: the question, or the answer and what can be done
// with it. sure: the car says the repair holds.
export function RepairAnswer({ carId, code, text, sure }: { carId: string; code: string; text: string; sure: boolean }) {
  const answer = useGarage(() => answerFor(findCar(carId), code));
  const brand = useSession((s) => (s.identity?.known ? s.identity.brand : ""));
  const parts = useRepairParts(code, brand);
  const [asking, setAsking] = useState(false);
  const [sharing, setSharing] = useState(false);
  return (
    <div className="repair-answer">
      {answer ? (
        <>
          <span className="grow">{tr("Es war: %1", partName(parts, answer.part))}</span>
          <Button small variant="ghost" onClick={() => setAsking(true)}>
            {tr("Ändern")}
          </Button>
          <ShareButton repair={answer} onClick={() => setSharing(true)} />
        </>
      ) : (
        <Button small variant={sure ? "primary" : undefined} icon="wrench" onClick={() => setAsking(true)}>
          {tr("Was war es am Ende?")}
        </Button>
      )}
      {asking && parts ? (
        <AnswerDialog
          carId={carId}
          code={code}
          text={text}
          sure={sure}
          parts={parts}
          answer={answer}
          onClose={(saved) => {
            setAsking(false);
            setSharing(saved);
          }}
        />
      ) : null}
      {sharing && answer ? <ShareRepair carId={carId} repair={answer} parts={parts} onClose={() => setSharing(false)} /> : null}
    </div>
  );
}

// Clearing alone tells nobody anything, a code that came back tells that it
// was something else, and without the kind of car it helps nobody. The demo
// car has none (save below), in the browser it has no brand.
const worthSharing = (r: Pick<GarageRepair, "part" | "back" | "model">) => r.part !== NOTHING && !r.back && !!r.model;

export function ShareButton({ repair, onClick }: { repair: GarageRepair; onClick: () => void }) {
  if (!worthSharing(repair)) return null;
  return repair.shared ? (
    <span className="subtle">{tr("Geteilt, danke!")}</span>
  ) : (
    <Button small onClick={onClick}>
      {tr("Teilen")}
    </Button>
  );
}

function AnswerDialog({
  carId,
  code,
  text,
  sure,
  parts,
  answer,
  onClose,
}: {
  carId: string;
  code: string;
  text: string;
  sure: boolean;
  parts: RepairParts;
  answer?: GarageRepair;
  // saved: there is an answer worth passing on.
  onClose: (saved: boolean) => void;
}) {
  const [part, setPart] = useState(answer?.part ?? "");
  const [note, setNote] = useState(answer?.note ?? "");
  const likely = parts.likely.flatMap((id) => parts.parts.find((p) => p.id === id) ?? []);
  const others = parts.parts.filter((p) => !parts.likely.includes(p.id));
  const save = () => {
    const { identity: car, route } = session.get();
    const real = car?.known && car.brand && route?.kind !== "demo" && route?.kind !== "replay";
    const repair = {
      code,
      part,
      ...(note.trim() ? { note: note.trim() } : {}),
      ...(real ? { brand: car.brand, model: car.title, year: car.year } : {}),
      ...(sure ? { holds: true } : {}),
    };
    noteRepair(carId, repair);
    onClose(worthSharing(repair));
  };
  const chips = (list: RepairParts["parts"]) => (
    <div className="problem-chips">
      {list.map((p) => (
        <Chip key={p.id} on={part === p.id} onClick={() => setPart(p.id)}>
          {p.name}
        </Chip>
      ))}
    </div>
  );
  return (
    <Modal
      icon="wrench"
      title={tr("Was war es am Ende?")}
      onClose={() => onClose(false)}
      footer={
        <>
          <Button variant="ghost" onClick={() => onClose(false)}>
            {tr("Abbrechen")}
          </Button>
          <Button variant="primary" disabled={!part} onClick={save}>
            {tr("Speichern")}
          </Button>
        </>
      }
    >
      <div className="problem-body">
        <p>
          <strong className="ltr">{code}</strong> {text}
        </p>
        {likely.length > 0 ? (
          <>
            <div className="eyebrow">{tr("Bei diesem Code häufig")}</div>
            {chips(likely)}
            <div className="eyebrow">{tr("Oder")}</div>
          </>
        ) : null}
        {chips(others)}
        <label className="problem-field">
          <span>{tr("Was genau? (freiwillig)")}</span>
          <textarea
            className="textarea problem-words"
            rows={2}
            maxLength={300}
            placeholder={tr("Zum Beispiel: Riss im Unterdruckschlauch hinter dem Luftfilter.")}
            value={note}
            onChange={(e) => setNote(e.target.value)}
          />
        </label>
        <p className="muted small">{tr("Die Antwort bleibt auf deinem Gerät, beim Auto in der Garage. Taucht der Code wieder auf, steht sie dabei.")}</p>
      </div>
    </Modal>
  );
}

// What goes out: the code, the kind of car and the answer. The backend cleans
// it like every report (problem.rs).
export function repairInput(repair: GarageRepair, vin: string): ProblemInput {
  return {
    kind: "repair",
    failed: false,
    language: "",
    page: "",
    error: "",
    words: repair.note ?? "",
    contact: "",
    details: [`code: ${repair.code}`, `part: ${repair.part}`, `holds: ${repair.holds ? "yes" : "no"}`].join("\n"),
    link: "",
    connected: "",
    found: "",
    adapter: "",
    protocol: "",
    brand: repair.brand ?? "",
    model: repair.model ?? "",
    year: repair.year ?? 0,
    vin,
    recognised: "",
    waits: "",
    values: 0,
    units: 0,
  };
}

const heading = (repair: GarageRepair) => `Repair: ${repair.code}, ${repair.part}`;

export function repairIssueUrl(repair: GarageRepair, text: string): string {
  const body = ["What it was in the end:", "", "```json", text, "```"].join("\n");
  return `${ISSUE_PAGE}?title=${encodeURIComponent(heading(repair))}&body=${encodeURIComponent(body)}`;
}

const mailText = (text: string) => `What it was in the end:\n\n${text}\n`;

export function ShareRepair({
  carId,
  repair,
  parts,
  onClose,
}: {
  carId: string;
  repair: GarageRepair;
  parts: RepairParts | null;
  onClose: () => void;
}) {
  const receiver = useStore(problemStore, (s) => s.receiver);
  const [text, setText] = useState<string | null>(null);
  const [sending, setSending] = useState(false);
  const [refused, setRefused] = useState(false);
  // Marking it as shared must not make a new text.
  const [mine] = useState(repair);
  useEffect(() => {
    void call("problem_draft", { input: repairInput(mine, findCar(carId)?.vin ?? "") })
      .then(setText)
      .catch((e: unknown) => toast(String(e), "warning"));
  }, [carId, mine]);

  // Whether it is posted there in the end, nobody here knows.
  const open = (opening: Promise<unknown>) => void opening.then(onClose, (e: unknown) => toast(String(e), "warning"));
  const mail = async (report: string) => {
    const { url, whole } = mailTo(`Caruspex: ${heading(mine)}`, mailText(report));
    if (!whole) {
      if (await copyText(mailText(report))) toast(tp("Der ganze Bericht ist kopiert. Bitte füge ihn in die Mail ein."), "info", 12000);
      else toast(tu("Kopieren ging nicht, bitte den Text markieren."), "warning", 12000);
    }
    await call("open_url", { url });
  };
  const send = async () => {
    if (text === null) return;
    setSending(true);
    const answer = await call("problem_send", { text, automatic: false }).catch(() => null);
    setSending(false);
    if (!answer || answer.state === "refused") {
      setRefused(true);
      return;
    }
    noteShared(carId, mine);
    toast(tr("Geteilt, danke!"), "success");
    onClose();
  };
  const ready = text !== null && !sending;
  return (
    <Modal
      icon="message"
      title={tr("Magst du das teilen?")}
      onClose={onClose}
      footer={
        <div className="problem-foot">
          <Button variant="ghost" onClick={onClose}>
            {tr("Nein danke")}
          </Button>
          <Button variant={receiver ? "ghost" : "primary"} disabled={!ready} onClick={() => open(openIssue(repairIssueUrl(mine, text ?? "")))}>
            {tr("Auf GitHub teilen")}
          </Button>
          {receiver ? (
            <Button variant="primary" disabled={!ready} onClick={() => void send()}>
              {sending ? <Spinner size={14} /> : null}
              {tp("Anonym senden")}
            </Button>
          ) : null}
        </div>
      }
    >
      <div className="problem-body">
        <p>{tr("%1 war bei deinem Auto: %2. Erzählen das genug Leute, kann Caruspex anderen mit diesem Code sagen, was es meistens ist.", mine.code, partName(parts, mine.part))}</p>
        {refused ? (
          <Note tone="var(--warn)" icon="alert">
            {tr("Das wurde gerade nicht angenommen. Auf GitHub geht es trotzdem.")}
          </Note>
        ) : null}
        <pre className="share-sample mono selectable ltr" aria-busy={text === null}>
          {text ?? ""}
        </pre>
        <p className="muted small">{tr("Genau das geht raus und sonst nichts: keine Fahrgestellnummer, kein Name.")}</p>
        {receiver ? (
          <p className="muted small">{tp("Beim Senden sieht der Server deine IP-Adresse, wie jede Website. In die Meldung kommt sie nicht.")}</p>
        ) : (
          <p className="muted small">{tr("Auf GitHub ist es öffentlich, steht unter deinem Konto und geht erst raus, wenn du dort auf Absenden drückst.")}</p>
        )}
        <button type="button" className="problem-link" disabled={!ready} onClick={() => open(mail(text ?? ""))}>
          {tp("Per E-Mail schicken")}
        </button>
        <p className="muted small">{tp("Per E-Mail ist die Meldung nicht anonym: Deine Mailadresse steht dann dabei.")}</p>
        <PasteNote />
        <SecurityLink />
      </div>
    </Modal>
  );
}
