// "Prüfen und AU" (ToolsPage.cpp): readiness monitors for the emissions
// test, the VIN with the freeze frame data, and raw commands to the adapter.
import { useEffect, useRef, useState } from "react";
import { call, type LiveRow, type ReadinessDetail, type StatusRow } from "../api";
import { KklCannot } from "../components/KklInfo";
import { Term } from "../components/Term";
import { Button, Card, Page, PageHeader } from "../components/ui";
import { localeNumber, t, translator } from "../i18n";
import { useBackendEvent, useCarSwitch } from "../lib/hooks";
import { endsTyping, halfWidth } from "../lib/typing";
import { shownUnit, toShown, useUnits } from "../lib/units";
import { kkl, useOverKkl } from "../state/kLine";
import { useSession } from "../state/session";
import "./ToolsPage.css";

const tr = translator("caruspex::ToolsPage");
const tu = translator("caruspex::Usability");

interface Readiness {
  rows: { name: string; ready: boolean }[];
  summary: string;
}

interface VehicleInfo {
  vin: string;
  freezeCode: string;
  freezeRows: LiveRow[];
}

function readinessFrom(row: StatusRow): Readiness {
  const rows = row.monitorNames.map((name, i) => ({ name, ready: row.monitorReady[i] ?? false }));
  if (rows.length === 0) return { rows, summary: tr("Das Steuergerät meldet keine Bereitschaftstests.") };
  const total = rows.length;
  const ready = rows.filter((r) => r.ready).length;
  return {
    rows,
    summary:
      ready === total
        ? tr("Alle %1 Tests sind bereit. Für die Abgasuntersuchung passt das.", total)
        : tr(
            "%1 von %2 Tests sind bereit. Für die Abgasuntersuchung müssen alle " +
              "durchlaufen sein, dafür braucht das Auto ein paar vollständige " +
              "Fahrzyklen.",
            ready,
            total,
          ),
  };
}

// What PID 41 says about one monitor on this drive.
function CycleState({ m }: { m: { enabled: boolean; complete: boolean } }) {
  const [color, text] = !m.enabled
    ? ["var(--text-faint)", tr("abgeschaltet")]
    : m.complete
      ? ["var(--good)", tr("fertig")]
      : ["var(--warn)", tr("läuft noch")];
  return (
    <span className="tools-state">
      <span className="dot" style={{ background: color }} />
      {text}
    </span>
  );
}

// Puts the VIN into the translated sentence as its own left-to-right span,
// wherever the language places %1.
function withVin(template: string, vin: string) {
  const [before, after] = template.split("%1");
  return (
    <>
      {before}
      <span className="ltr mono">{vin}</span>
      {after}
    </>
  );
}

export default function ToolsPage() {
  useUnits();
  const connected = useSession((s) => s.connected);
  const overKkl = useOverKkl();
  const [readiness, setReadiness] = useState<Readiness | null>(null);
  const [detail, setDetail] = useState<ReadinessDetail | null>(null);
  const [info, setInfo] = useState<VehicleInfo | null>(null);
  const [command, setCommand] = useState("");
  const [replies, setReplies] = useState<string[]>([]);
  const repliesRef = useRef<HTMLTextAreaElement>(null);

  // setConnected(false) and another car empty what belonged to the last car.
  const forget = () => {
    setReadiness(null);
    setDetail(null);
    setInfo(null);
  };
  useEffect(() => {
    if (!connected) forget();
  }, [connected]);
  useCarSwitch(forget);

  useBackendEvent("status", ({ row }) => {
    setReadiness(readinessFrom(row));
    setDetail(null);
  });
  useBackendEvent("readiness_detail", (payload) => setDetail(payload));
  useBackendEvent("vehicle_info", (payload) => setInfo(payload));
  useBackendEvent("raw_reply", ({ reply }) => setReplies((r) => [...r, reply]));

  // Keep the newest reply in view, like appendPlainText does.
  useEffect(() => {
    const el = repliesRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [replies]);

  const sendRaw = () => {
    const text = halfWidth(command).trim();
    if (!text) return;
    setReplies((r) => [...r, `> ${text}`]);
    void call("send_raw", { command: text });
    setCommand("");
  };

  const cycle = detail?.cycle ?? [];
  const cycleOn = cycle.filter((m) => m.enabled);
  const cycleSummary =
    cycle.length === 0
      ? ""
      : tr(
          "Auf dieser Fahrt: %1 von %2 Tests fertig, %3 abgeschaltet. Abgeschaltet heißt, die Bedingungen passen gerade nicht (etwa Außentemperatur oder Tankfüllung), das ist kein Fehler.",
          cycleOn.filter((m) => m.complete).length,
          cycleOn.length,
          cycle.length - cycleOn.length,
        );

  const vinText = !info
    ? tr("Fahrgestellnummer: noch nicht gelesen")
    : info.vin
      ? tr("Fahrgestellnummer: %1", info.vin)
      : tr("Fahrgestellnummer: liefert das Steuergerät nicht " + "(bei Fahrzeugen vor etwa 2003 normal)");
  const freezeTitle = !info ? "" : info.freezeCode ? tr("Aufgezeichnet beim Auftreten von %1:", info.freezeCode) : tr("Kein Umgebungsdatensatz gespeichert.");

  const header = (
    <PageHeader
      eyebrow={t("caruspex::MainWindow", "Werkstatt")}
      title={tr("Prüfen und Werkzeuge")}
      actions={
        overKkl ? null : (
          <Button variant="primary" icon="download" className="tools-load" disabled={!connected} onClick={() => void call("read_details")}>
            {tr("Daten vom Fahrzeug holen")}
          </Button>
        )
      }
    />
  );
  if (overKkl) {
    return (
      <Page className="tools-page">
        {header}
        <KklCannot text={kkl("Abgastests, Umgebungsdaten beim Fehler und Bauteilüberwachung")} />
      </Page>
    );
  }

  return (
    <Page className="tools-page">
      {header}

      <Card title={<Term id="readiness">{tr("Bereitschaftstests (Abgasuntersuchung)")}</Term>} icon="shield">
        <div className="subtle">{readiness ? readiness.summary : tr("Noch nichts gelesen.")}</div>
        <div className="table-wrap tools-table">
          <table className="table">
            <thead>
              <tr>
                <th>{tr("Test")}</th>
                <th>{tr("Seit dem Löschen")}</th>
                {cycle.length > 0 ? <th>{tr("Diese Fahrt")}</th> : null}
              </tr>
            </thead>
            <tbody>
              {(readiness?.rows ?? []).map((r, i) => {
                const now = cycle.find((m) => m.name === r.name);
                return (
                  <tr key={`${r.name}-${i}`} className="fade-in">
                    <td>{r.name}</td>
                    <td className={r.ready ? "good" : "warn"}>
                      <span className="tools-state">
                        <span className="dot" style={{ background: r.ready ? "var(--good)" : "var(--warn)" }} />
                        {r.ready ? tr("bereit") : tr("noch nicht bereit")}
                      </span>
                    </td>
                    {cycle.length > 0 ? <td>{now ? <CycleState m={now} /> : null}</td> : null}
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
        {cycleSummary ? <div className="hint">{cycleSummary}</div> : null}
      </Card>

      {detail && detail.guides.length > 0 ? (
        <Card title={tr("So werden die offenen Tests fertig")} icon="route">
          <div className="subtle">{detail.basics}</div>
          <ol className="tools-guides">
            {detail.guides.map((g) => (
              <li key={g.name}>
                <strong>{g.name}</strong>
                {g.coldStart ? <span className="tools-cold">{tr("Kaltstart")}</span> : null}
                <span className="subtle"> ({g.typicalTime})</span>
                <div>{g.drivePattern}</div>
              </li>
            ))}
          </ol>
          <div className="hint">{detail.note}</div>
        </Card>
      ) : null}

      <Card title={<Term id="freeze-frame">{tr("Fahrzeug und Umgebungsdaten beim Fehler")}</Term>} icon="car">
        <div className="selectable">
          {info?.vin ? withVin(tr("Fahrgestellnummer: %1"), info.vin) : vinText}
        </div>
        {freezeTitle ? <div className="subtle">{freezeTitle}</div> : null}
        <div className="table-wrap tools-table">
          <table className="table">
            <thead>
              <tr>
                <th>{tr("Messwert")}</th>
                <th className="num">{tr("Wert")}</th>
                <th>{tr("Einheit")}</th>
              </tr>
            </thead>
            <tbody>
              {(info?.freezeRows ?? []).map((v, i) => (
                <tr key={`${v.pid}-${i}`} className="fade-in">
                  <td>{v.name}</td>
                  <td className="num">{v.text ? v.text : <span className="ltr">{localeNumber(toShown(v.value, v.unit, v.name), 2)}</span>}</td>
                  <td><span className="ltr">{shownUnit(v.unit, v.name)}</span></td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Card>

      <Card title={tr("Adapter direkt ansprechen")} icon="terminal">
        <div className="hint">{tr("Für Fortgeschrittene: ELM327-Befehle wie ATI, ATDP oder 0100 direkt senden. Erlaubt ist, was nur liest oder den Adapter einstellt.")}</div>
        <div className="tools-raw-line">
          <input
            className="input mono ltr grow"
            aria-label={t("caruspex::AdapterPage", "Befehl")}
            value={command}
            placeholder="ATI"
            onChange={(e) => setCommand(e.target.value)}
            onKeyDown={(e) => {
              if (endsTyping(e)) sendRaw();
            }}
          />
          <Button disabled={!connected} onClick={sendRaw}>
            {tr("Senden")}
          </Button>
        </div>
        <textarea ref={repliesRef} className="textarea tools-replies ltr" aria-label={tu("Antworten des Adapters")} readOnly value={replies.join("\n")} />
      </Card>
    </Page>
  );
}
