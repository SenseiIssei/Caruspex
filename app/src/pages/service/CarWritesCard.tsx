// Writing the service reminder on the demo car: unlock, check, look at the
// preview, confirm, and take back. The page only names the operation; what it
// writes is fixed in the driver, which refuses every real car.
import { useEffect, useState } from "react";
import { call } from "../../api";
import type { CarWriteRecord, CarWrites, ServiceValue } from "../../api/types";
import { Button, Card, Check, Note } from "../../components/ui";
import { t, translator } from "../../i18n";
import { useBackendEvent } from "../../lib/hooks";
import { useStore } from "../../lib/store";
import { applySettings, session, settingsStore, useSettings } from "../../state/session";

const tr = translator("caruspex::CarWrites");
const OPERATION = "demo-service-reminder";

const CHECKS: Record<CarWrites["checks"][number]["kind"], () => string> = {
  car: () => tr("Das richtige Auto"),
  unit: () => tr("Das richtige Steuergerät, Zündung an"),
  adapter: () => tr("Adapter"),
  engine: () => tr("Motor aus"),
  standing: () => tr("Auto steht"),
  battery: () => tr("Batterie mindestens 12,2 V"),
  link: () => tr("Verbindung stabil"),
};

const STATES: Record<CarWriteRecord["state"], () => string> = {
  writing: () => tr("Noch nicht nachgelesen"),
  done: () => tr("Geschrieben und zurückgelesen"),
  "not-written": () => tr("Nicht geschrieben"),
  different: () => tr("Anderer Wert im Steuergerät"),
  unknown: () => tr("Noch nicht nachgelesen"),
  "put-back": () => tr("Zurückgenommen"),
};

function show(value: ServiceValue | null): string {
  return value ? tr("%1 km oder %2 Tage", value.km.toLocaleString(), value.days) : "?";
}

export default function CarWritesCard() {
  const settings = useSettings();
  const busy = useStore(session, (s) => s.busy);
  const online = useStore(session, (s) => s.link === "online");
  const [state, setState] = useState<CarWrites | null>(null);
  useBackendEvent("car_writes", setState);
  useEffect(() => {
    void call("write_state");
  }, [online]);

  // The preview is only good for a short time; then the button goes.
  const [over, setOver] = useState(false);
  const preview = state?.preview ?? null;
  const number = preview?.number;
  const seconds = preview?.seconds ?? 0;
  useEffect(() => {
    setOver(false);
    if (number === undefined) return;
    const timer = setTimeout(() => setOver(true), seconds * 1000);
    return () => clearTimeout(timer);
  }, [number, seconds]);

  if (!online || !state?.available) return null;
  const unlocked = settings.unlockedWrites.includes(OPERATION);
  const unlock = (on: boolean) => {
    const values = settingsStore.get().values;
    const others = values.unlockedWrites.filter((key) => key !== OPERATION);
    void applySettings({ ...values, unlockedWrites: on ? [...others, OPERATION] : others });
    void call("write_state");
  };

  return (
    <Card className="service-write" icon="alert" title={tr("Service am Demo-Auto zurückstellen")}>
      <Note tone="var(--warn)" icon="alert" title={tr("An keinem echten Auto geprüft")}>
        {tr("Hier schreibt Caruspex einen Wert ins Steuergerät, bisher nur am Demo-Auto. An einem echten Auto lehnt Caruspex das ab.")}
      </Note>
      <Check checked={unlocked} onChange={unlock}>
        {tr("Diese Funktion freischalten")}
      </Check>
      {unlocked ? (
        <>
          <Check checked={state.engineOff} disabled={busy} onChange={(off) => void call("write_demo_engine", { off })}>
            {tr("Demo-Auto: Motor aus, Zündung an")}
          </Check>
          <div>
            <Button disabled={busy} onClick={() => void call("write_prepare", { operation: OPERATION })}>
              {tr("Prüfen und Vorschau zeigen")}
            </Button>
          </div>
          {state.checks.length > 0 ? (
            <ul className="service-write-checks">
              {state.checks.map((c) => (
                <li key={c.kind} className={c.ok ? "ok" : "bad"}>
                  <span aria-label={c.ok ? tr("bestanden") : tr("nicht bestanden")}>{c.ok ? "\u2713" : "\u2717"}</span>
                  <b>{CHECKS[c.kind]()}</b>
                  <span>{c.text}</span>
                </li>
              ))}
            </ul>
          ) : null}
          {preview ? (
            <div className="service-write-preview">
              <dl>
                <dt>{tr("Jetzt im Steuergerät")}</dt>
                <dd>{show(preview.before)}</dd>
                <dt>{tr("Danach")}</dt>
                <dd>{show(preview.target)}</dd>
              </dl>
              <p>
                {tr("Es ändert sich nur, wann das Auto an den nächsten Service erinnert. Bricht das Schreiben ab, kann der alte oder der neue Wert im Steuergerät stehen. Caruspex liest dann nach und sagt es dir.")}
              </p>
              <p>{tr("Der alte Wert wird vorher gespeichert. Damit kannst du die Änderung unten zurücknehmen.")}</p>
              <div className="row">
                <Button variant="primary" disabled={busy || over} onClick={() => void call("write_confirm", { preview: preview.number })}>
                  {preview.undoes === null ? tr("Service jetzt zurückstellen") : tr("Alten Wert jetzt zurückschreiben")}
                </Button>
                <Button onClick={() => void call("write_state")}>{t("caruspex::FaultsPage", "Abbrechen")}</Button>
              </div>
              {over ? <p>{tr("Die Vorschau ist abgelaufen. Bitte neu prüfen.")}</p> : null}
            </div>
          ) : null}
        </>
      ) : null}
      {state.message ? (
        <p className="service-write-message" role="status">
          {state.message}
        </p>
      ) : null}
      {state.damaged > 0 ? <p>{tr("Beschädigte Sicherungen, die nicht verwendet werden: %1", state.damaged)}</p> : null}
      {state.records.length > 0 ? (
        <>
          <h3>{tr("Was Caruspex geschrieben hat")}</h3>
          <ul className="service-write-records">
            {state.records.map((r) => (
              <li key={r.id}>
                <span>{new Date(r.id * 1000).toLocaleString()}</span>
                <span>
                  {show(r.before)} {"\u2192"} {show(r.after)}
                </span>
                <b>{STATES[r.state]()}</b>
                {r.newFaults.length > 0 ? <span>{tr("Neue Fehlercodes: %1", r.newFaults.join(", "))}</span> : null}
                {unlocked && (r.state === "done" || r.state === "different") ? (
                  <Button small disabled={busy} onClick={() => void call("write_undo", { record: r.id })}>
                    {tr("Zurücknehmen")}
                  </Button>
                ) : null}
              </li>
            ))}
          </ul>
        </>
      ) : null}
    </Card>
  );
}
