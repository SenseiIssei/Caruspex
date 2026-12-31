// Throttle body adaptation (ThrottlePage.cpp). Two ways, depending on which
// adapter is plugged in:
//  - KKL cable: real basic settings via KWP1281, measuring block
//    060 or 098
//  - ELM327: observe only, plus the adaptation attempt without a scan tool
import { useEffect, useRef, useState } from "react";
import { call } from "../api";
import type { LiveRow } from "../api";
import { Gauge } from "../components/Gauge";
import { confirm } from "../components/Modal";
import { Button, Card, NumberInput, Page, PageHeader, Progress, Select } from "../components/ui";
import { localeNumber, translator } from "../i18n";
import { useBackendEvent } from "../lib/hooks";
import { throttleValues } from "../lib/throttleValues";
import { throttleOnPhone, useAdapterForOlder, useBasicSettings, useOverKkl } from "../state/kLine";
import { useLiveValues } from "../state/liveView";
import { noteCable } from "../state/problem";
import { useSession } from "../state/session";
import { KklMessage, KklState, PortChoice, borrowsCable, cableButton, cableWaiting, noWay, readsOnly, useMessageBox, usePorts } from "./WorkshopShared";

const tr = translator("caruspex::ThrottlePage");
const tu = translator("caruspex::Usability");

// Absolute throttle position, relative throttle position, engine speed.
const EOBD_PIDS = [0x11, 0x45, 0x0c] as const;

// Address of the engine control unit (Ecu::Engine).
const ENGINE = 0x01;

const needsCable = () =>
  tr("Für die echte Grundeinstellung wird ein KKL-Kabel gebraucht. Ohne das Kabel bleibt nur der Anlernversuch weiter unten.");

export default function ThrottlePage() {
  const eobdConnected = useSession((s) => s.connected);
  // ThrottlePage::refreshPorts names the chip, or else the description.
  const ports = usePorts(tr, (device, description) => (description ? `${device}  ${description}` : device));
  const [messageBox, showMessage] = useMessageBox();
  // Without a way to the engine unit only watching and the last card are left.
  const adapter = useAdapterForOlder();
  const kLine = useBasicSettings() || adapter;
  const onlyReads = readsOnly(ports.port);
  const overKkl = useOverKkl();

  const [kklConnected, setKklConnected] = useState(false);
  const [identification, setIdentification] = useState("");
  const [protocol, setProtocol] = useState("");
  const [isKwp2000, setIsKwp2000] = useState(false);
  const [running, setRunning] = useState<"" | "basic" | "watch">("");
  const [group, setGroup] = useState(60);
  const [watched, setWatched] = useState(1);
  const [message, setMessage] = useState({ text: "", error: false });
  const [values, setValues] = useState<LiveRow[]>([]);
  const [angle, setAngle] = useState<number | null>(null);
  const [rpm, setRpm] = useState<number | null>(null);

  // The block that was asked for; null after a stop, when a last answer may
  // still be on its way.
  const asked = useRef<number | null>(null);

  // updateAvailability() after the OBD connection changed.
  useEffect(() => {
    if (!kklConnected) setMessage((m) => (m.error ? m : { text: "", error: false }));
    // Only the OBD side triggers this; the K-line events handle themselves
    // below, so kklConnected is left out of the dependencies on purpose.
  }, [eobdConnected]);

  useBackendEvent("kkl_connected", ({ connected, identification: id }) => {
    setKklConnected(connected);
    asked.current = null;
    // What the closed cable read is not what the car does now.
    setAngle(null);
    setRpm(null);
    if (!connected) setRunning("");
    setIdentification(id);
    setProtocol("");
    if (!connected) setMessage({ text: "", error: false });
  });

  useBackendEvent("kkl_protocol", ({ protocolName, isKwp2000: modern }) => {
    // The session type only matters for KWP2000.
    setIsKwp2000(modern);
    setProtocol(protocolName);
  });

  useBackendEvent("kkl_message", ({ message: text, isError }) => {
    setMessage({ text, error: isError });
    if (isError) setRunning("");
  });

  useBackendEvent("basic_setting_values", ({ values: rows, watch }) => {
    if (asked.current === null) return;
    setRunning(watch ? "watch" : "basic");
    setValues(rows);
    const seen = throttleValues(asked.current, rows);
    setAngle(seen.angle);
    if (seen.rpm !== null) setRpm(seen.rpm);
  });

  // As long as only EOBD is connected, the throttle can at least be observed.
  // Through useLiveValues: at most one render per frame and none while the
  // page is hidden (it used to render on every reading of every page).
  const [eobdThrottle, eobdRelative, eobdRpm] = useLiveValues(EOBD_PIDS);
  const shownAngle = kklConnected ? angle : (eobdThrottle ?? eobdRelative ?? angle);
  const shownRpm = kklConnected ? rpm : (eobdRpm ?? rpm);

  const connectOrClose = () => {
    if (kklConnected) {
      void call("close_kkl");
      return;
    }
    if (!ports.port) {
      showMessage(tr("Kein Anschluss"), noWay());
      return;
    }
    noteCable(ports.port);
    void call("open_kkl", { device: ports.port, ecuAddress: ENGINE });
  };

  const stop = () => {
    void call("stop_basic_setting");
    asked.current = null;
    setRunning("");
  };

  const runOrStop = async () => {
    if (running) {
      stop();
      return;
    }
    // The basic setting moves the throttle by itself: ask every time.
    const ok = await confirm({
      title: tr("Grundeinstellung starten?"),
      text: tr(
        "Die Drosselklappe fährt dabei von selbst ganz auf und zu, damit das Steuergerät ihre Anschläge lernt. Zündung an, Motor aus, das Gaspedal nicht treten und nichts in die Nähe der Klappe halten. Bricht der Vorgang ab, kann der Leerlauf bis zum nächsten Anlernen unruhig sein.",
      ),
      confirm: tr("Ja, starten"),
      cancel: tr("Abbrechen"),
      danger: true,
      icon: "alert",
    });
    if (!ok) return;
    asked.current = group;
    void call("start_basic_setting", { group });
  };

  const watchOrStop = () => {
    if (running === "watch") {
      stop();
      return;
    }
    asked.current = watched;
    void call("watch_measuring_group", { group: watched });
  };

  // What to do first, until the worker says something.
  const idle = kklConnected || overKkl ? "" : needsCable();
  const shownIdentification = protocol ? `${protocol}\n${identification}` : identification;

  const gauges = (
    <div className="throttle-gauges">
      {/* The connection over the cable has no throttle value of its own. */}
      {overKkl && !kklConnected ? null : <Gauge title={tr("Klappenwinkel")} unit={tr("%")} min={0} max={100} decimals={1} value={shownAngle} />}
      <Gauge title={tr("Leerlauf")} unit={tr("1/min")} min={0} max={3000} value={shownRpm} warnFrom={600} warnTo={1100} />
    </div>
  );

  return (
    <Page className="throttle-page">
      <PageHeader eyebrow={tr("Werkstatt")} title={tr("Drosselklappe anlernen")} />

      {kLine ? (
        <>
          <Card title={tr("Zwei Wege, je nach Adapter")} icon="info">
            <div className="ws-explain">
              {tr(
                "Die Grundeinstellung ist keine EOBD-Funktion. Über einen ELM327-Adapter kommt man nicht daran. Mit einem KKL-Kabel (VAG 409.1) geht es, Caruspex spricht die VAG-Protokolle selbst.\n\nWelches Protokoll das Steuergerät spricht, verrät es nach der Weckadresse selbst, und Caruspex richtet sich danach:\n  - KWP1281, das alte Blockprotokoll. Üblich beim 1.4 mit Saugrohreinspritzung. Dort gibt es einen eigenen Befehl für die Grundeinstellung.\n  - KWP2000, der Nachfolger. Üblich beim 1.6 FSI mit Bosch MED. Dort kann Caruspex die Drosselklappe noch nicht anlernen, weil kein sicherer Weg belegt ist.\n\nDer Messwertblock hängt am Motor: 060 bei Saugrohreinspritzung, 098 bei Direkteinspritzung. Meldet das Steuergerät, dass es den Block nicht kennt, nimm den anderen.",
              )}
            </div>
          </Card>

          <Card title={overKkl ? cableButton(false) : tr("KKL-Kabel verbinden")} icon="cable">
            <div className="ws-bar">
              {overKkl ? null : (
                <>
                  <PortChoice caption={tr("Anschluss:")} options={ports.options} value={ports.port} onChange={ports.setPort} disabled={kklConnected} />
                  <Button icon="refresh" onClick={() => void ports.refresh()}>
                    {tr("Suchen")}
                  </Button>
                </>
              )}
              <Button variant={kklConnected ? "default" : "primary"} icon={kklConnected ? "unplug" : "plug"} onClick={connectOrClose}>
                {overKkl ? cableButton(kklConnected) : kklConnected ? tr("Trennen") : tr("Verbinden")}
              </Button>
            </div>
            <KklState connected={kklConnected} text={kklConnected ? tr("verbunden mit dem Motorsteuergerät") : overKkl ? cableWaiting() : tr("nicht verbunden")} />
            {overKkl ? <div className="hint wrap">{borrowsCable()}</div> : null}
            <div className="ws-ident">{shownIdentification}</div>
          </Card>

          <Card title={tr("Vorher prüfen")} icon="check-circle">
            <div className="ws-explain">
              {tr(
                "Damit das Anlernen sauber durchläuft, müssen diese Punkte stimmen:\n  - Motor betriebswarm, mindestens 80 Grad Kühlmitteltemperatur\n  - Alle Verbraucher aus: Licht, Gebläse, Klima, Heckscheibe\n  - Lenkrad geradeaus, Getriebe in Leerlauf, Handbremse angezogen\n  - Gaspedal nicht antippen, während die Grundeinstellung läuft\n  - Fehlerspeicher vorher löschen, sonst bricht das Steuergerät ab",
              )}
            </div>
          </Card>

          <Card title={tr("Grundeinstellung starten")} icon="throttle">
            <div className="ws-bar">
              <Select
                className="ws-grow"
                aria-label={tu("Messwertblock")}
                value={group}
                onChange={setGroup}
                options={[
                  { value: 60, label: tr("Messwertblock 060 (Saugrohreinspritzung, z.B. 1.4 MPI)") },
                  { value: 98, label: tr("Messwertblock 098 (Direkteinspritzung, z.B. 1.6 FSI)") },
                ]}
              />
              <Button
                variant={running === "basic" ? "danger" : "primary"}
                icon={running === "basic" ? "stop" : "play"}
                disabled={!kklConnected || isKwp2000 || onlyReads !== "" || running === "watch"}
                onClick={() => void runOrStop()}
              >
                {running === "basic" ? tr("Grundeinstellung beenden") : tr("Grundeinstellung starten")}
              </Button>
            </div>

            <div className="ws-bar">
              <span className="ws-caption">{tr("Messwertblock nur ansehen:")}</span>
              <NumberInput label={tu("Messwertblock")} value={watched} min={1} max={255} disabled={running !== ""} onChange={(v) => setWatched(Math.min(255, Math.max(1, Math.round(v))))} />
              <Button
                icon={running === "watch" ? "stop" : "search"}
                disabled={!kklConnected || running === "basic"}
                onClick={watchOrStop}
              >
                {running === "watch" ? tr("Anhalten") : tr("Ansehen")}
              </Button>
            </div>
            <div className="hint wrap">{tr("Ansehen liest nur und verändert nichts am Auto. Beim 1.8T mit ME7 zeigen zum Beispiel 115 und 118 den Ladedruck.")}</div>

            {onlyReads ? <div className="hint wrap">{onlyReads}</div> : null}

            {/* KWP2000 has no command of its own for basic settings, and which
                session it needs is not known from a free source. The driver
                refuses it as well. */}
            {isKwp2000 ? <div className="hint wrap fade-in">{tr("Bei diesem Auto kann Caruspex die Drosselklappe noch nicht anlernen. Das Steuergerät spricht KWP2000, und dafür ist kein sicherer Weg belegt.")}</div> : null}

            {running ? <Progress indeterminate /> : null}
            <KklMessage text={message.text || idle} error={message.error} />

            {gauges}

            <div className="table-wrap" style={{ minHeight: 170 }}>
              <table className="table ws-values">
                <thead>
                  <tr>
                    <th>{tr("Feld")}</th>
                    <th className="value">{tr("Wert")}</th>
                    <th>{tr("Einheit")}</th>
                  </tr>
                </thead>
                <tbody>
                  {values.map((v, i) => (
                    <tr key={`${i}-${v.name}`}>
                      <td>{v.name}</td>
                      <td className="value ltr">{localeNumber(v.value, 2)}</td>
                      <td className="ltr">{v.unit}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Card>
        </>
      ) : (
        <Card title={tr("Drosselklappe anlernen")} icon="throttle">
          <div className="ws-explain">{throttleOnPhone()}</div>
          {gauges}
        </Card>
      )}

      <Card title={tr("Anlernversuch ohne Tester")} icon="wrench">
        <div className="ws-explain">
          {tr(
            "Wenn kein KKL-Kabel da ist, klappt das bei vielen VAG-Motoren auch so. Garantiert ist es nicht.\n\n  1. Fehlerspeicher löschen\n  2. Zündung aus, Batterie 30 Minuten abklemmen, wieder anklemmen\n  3. Zündung an, 30 Sekunden warten, Motor NICHT starten. Die Klappe fährt dabei hörbar ihre Endanschläge ab\n  4. Motor starten, 3 bis 5 Minuten im Leerlauf warm laufen lassen, Gaspedal nicht antippen\n  5. Fehlerspeicher erneut auslesen",
          )}
        </div>
      </Card>
      {messageBox}
    </Page>
  );
}
