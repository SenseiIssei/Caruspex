// The sign in the title bar while an AI may read along, and the window with
// what it read. The sign is there without a car, too: it says that the way
// is open, not only that somebody uses it.
import type { AiCall } from "../api";
import { Icon } from "../components/Icon";
import { Modal } from "../components/Modal";
import { Button } from "../components/ui";
import { localeDate, translator } from "../i18n";
import { useStore } from "../lib/store";
import { aiStore, showAiCalls, switchAi } from "../state/aiAlong";

const tr = translator("caruspex::AiAlong");

// What a call reads, in words. The names come from a list in the backend;
// one that is missing here is shown as it is.
function what(tool: string): string {
  switch (tool) {
    case "connect":
      return tr("Verbindung");
    case "identify_car":
      return tr("Welches Auto es ist");
    case "read_fault_codes":
      return tr("Fehlercodes");
    case "read_live_values":
      return tr("Messwerte");
    case "check_readiness":
      return tr("Bereitschaftstests");
    case "scan_control_units":
      return tr("Alle Steuergeräte");
    case "get_control_unit":
      return tr("Ein Steuergerät");
    case "check_health":
      return tr("Gesundheitscheck");
    default:
      return tool;
  }
}

function outcome(state: AiCall["state"]): string {
  switch (state) {
    case "running":
      return tr("läuft");
    case "answered":
      return tr("beantwortet");
    case "failed":
      return tr("nicht beantwortet");
    case "stopped":
      return tr("abgebrochen");
  }
}

export function AiSign() {
  const on = useStore(aiStore, (s) => s.on);
  const newest = useStore(aiStore, (s) => s.calls[0]);
  if (!on) return null;
  const reads = newest?.state === "running";
  const text = reads ? tr("KI liest: %1", what(newest.tool)) : tr("KI liest mit");
  return (
    <button type="button" className={`ai-sign${reads ? " reads" : ""}`} title={text} aria-label={text} onClick={() => showAiCalls(true)}>
      <Icon name="sparkles" size={16} />
      <span className="ai-sign-text">{text}</span>
    </button>
  );
}

export function AiCallsHost() {
  const { open, on, calls } = useStore(aiStore, (s) => s);
  if (!open) return null;
  const close = () => showAiCalls(false);
  return (
    <Modal
      title={tr("Was die KI gelesen hat")}
      icon="sparkles"
      onClose={close}
      footer={
        on ? (
          <Button
            variant="primary"
            onClick={() => {
              void switchAi(false);
              close();
            }}
          >
            {tr("Ausschalten")}
          </Button>
        ) : null
      }
    >
      {calls.length === 0 ? (
        <p className="muted">{tr("Noch hat keine KI etwas gelesen.")}</p>
      ) : (
        <ul className="ai-calls">
          {calls.map((c, i) => (
            <li key={`${c.time}-${i}`}>
              <span className="muted">{localeDate(c.time, { timeStyle: "medium" })}</span>
              <span className="grow">{what(c.tool)}</span>
              {/* The program names itself, in whatever script. */}
              <bdi className="muted">{c.program || tr("Unbekanntes Programm")}</bdi>
              <span>{outcome(c.state)}</span>
            </li>
          ))}
        </ul>
      )}
      <p className="hint">{tr("Die letzten 20 Abfragen. Caruspex speichert sie nicht.")}</p>
    </Modal>
  );
}
