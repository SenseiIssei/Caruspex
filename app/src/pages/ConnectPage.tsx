// Connecting, step by step: where the socket is, which adapter, then one
// button (ConnectPage.cpp). The page keeps its own picture of the
// connection from the backend events, like the Qt page did with the
// Worker signals MainWindow connected to it, and writes the log lines
// MainWindow wrote before each attempt.
import { useEffect, useRef } from "react";
import { TermStrip } from "../components/Term";
import { Button, Card, Page, PageHeader, Spinner, cx } from "../components/ui";
import { t, translator } from "../i18n";
import { noKklCable, usePhoneLayout } from "../lib/platform";
import { emitApp } from "../lib/store";
import { ReportButton } from "../shell/ProblemHost";
import { WholeCheckButton } from "../shell/WholeCheckHost";
import { useProMode } from "../state/session";
import { openSetup } from "../state/setup";
import { AdapterOptions } from "./connect/AdapterOptions";
import { FindAdapters } from "./connect/FindAdapters";
import { NoSocketNote } from "./connect/NoSocketNote";
import { ConnectChecklist, KklConnectButton, adapterAnswered, foundKklCable } from "./connect/parts";
import { SILENT_BUS_RATE, silentStickChoice, type ConnectLatest } from "./connect/shared";
import { StepsCard } from "./connect/StepsCard";
import { useAdapterChoice } from "./connect/useAdapterChoice";
import { useBluetooth } from "./connect/useBluetooth";
import { useConnectHandovers } from "./connect/useConnectHandovers";
import { useConnection } from "./connect/useConnection";
import { useVehicleChoice } from "./connect/useVehicleChoice";
import { VehiclePicker } from "./connect/VehiclePicker";
import "./ConnectPage.css";
import "../components/J1939.css";

const tr = translator("caruspex::ConnectPage");
const tbmw = translator("caruspex::BmwPage");
const tf = translator("caruspex::FindAdapters");

export default function ConnectPage() {
  const pro = useProMode();
  // The latest values for the handlers that run outside a render (app events
  // that connect right after changing the mode or the port).
  const latest = useRef({} as ConnectLatest);
  const adapter = useAdapterChoice(latest);
  const { mode, setMode, port, address, replayPath, replayRealTime, enetHost, canDevices, canIndex, canAddress, canRate, canFd, truck, truckRate } = adapter;
  const bt = useBluetooth(mode);
  const { ble } = bt;
  const vehicle = useVehicleChoice(adapter.setTruck);
  const { generation, year, noSocket } = vehicle;
  const { connected, connecting, cancelling, reconnecting, lost, stateTone, details, error, help, silentStick: foundStick, startConnect, cancelConnect, stopReconnect } = useConnection(latest, bt.withBluetooth);
  // Not for a truck: there the stick only listens for J1939, at the bit rates
  // of the truck option, and asks nothing. That way stays in the options.
  const silentStick = truck ? "" : foundStick;
  latest.current = { mode, port, address, replayPath, replayRealTime, ble, enetHost, canDevices, canIndex, canAddress, canRate, canFd, truck, truckRate, generation, year, connected, connecting };

  // There is no adapter to search for; the cable is a connection itself.
  const kklCable = foundKklCable(help);
  const connectKkl = () => {
    setMode("kkl");
    startConnect({ mode: "kkl" });
  };

  // The hand-overs from other pages and the command line (connect:demo of
  // ?demo among them): registered when the page mounts.
  useConnectHandovers({
    latest,
    refreshPorts: adapter.refreshPorts,
    setPort: adapter.setPort,
    setMode,
    setAddress: adapter.setAddress,
    setTruck: adapter.setTruck,
    setGeneration: vehicle.setGeneration,
    startConnect,
  });

  // The stick of the search on a silent bus: from now on it is the chosen
  // adapter, so the next time leads there at once.
  const askSilentBus = () => {
    const { spec, address: canPlace } = silentStickChoice(silentStick);
    if (canPlace) adapter.setCanAddress(canPlace);
    const index = canDevices.findIndex((c) => c.spec === spec);
    if (index >= 0) adapter.setCanIndex(index);
    adapter.setCanRate(SILENT_BUS_RATE);
    setMode("can");
    startConnect({ mode: "can", canSpec: silentStick, canRate: SILENT_BUS_RATE });
  };

  const stateText = cancelling ? tr("Wird abgebrochen ...") : connecting ? tr("Verbinde ...") : reconnecting ? tr("Versucht erneut zu verbinden ...") : tr("Verbunden");

  // A phone shows the button in a bar at the bottom of the screen, always in
  // reach of the thumb; the card with everything else is longer than the
  // screen. An answer the bar has no room for comes into view.
  const phone = usePhoneLayout();
  const errorBox = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (phone && error !== null) errorBox.current?.scrollIntoView({ block: "start" });
  }, [phone, error]);

  // No diagnostic socket known for this car: the note above the button says
  // so, and the button stays for whoever chose the wrong car or found one.
  const anyway = !connected && mode !== "demo" && mode !== "replay" ? noSocket : null;

  const action = (
    <>
      {connecting ? (
        <Button icon="x" className="connect-button" disabled={cancelling} onClick={cancelConnect}>
          {tr("Abbrechen")}
        </Button>
      ) : (
        <>
          <Button
            variant={connected ? "danger" : anyway ? "default" : "primary"}
            icon={connected ? "unplug" : "plug"}
            className="connect-button"
            onClick={() => startConnect()}
          >
            {connected ? tr("Trennen") : mode === "bmw" ? tbmw("Zur BMW-Seite") : anyway ? tr("Trotzdem verbinden") : tr("Verbinden")}
          </Button>
          {!connected && reconnecting ? (
            <Button variant="danger" icon="x" className="connect-button" onClick={stopReconnect}>
              {tr("Nicht weiter versuchen")}
            </Button>
          ) : null}
        </>
      )}

      {/* "Not connected" stands in the title bar already. */}
      {connecting || connected || reconnecting ? (
        <div className="connect-state">
          {connecting || reconnecting ? <Spinner size={16} /> : null}
          <span className={cx("connect-state-label", reconnecting && !connecting && !connected ? "warn" : stateTone)}>{stateText}</span>
        </div>
      ) : null}
    </>
  );

  return (
    <Page className="connect-page">
      <PageHeader
        eyebrow={tr("Verbindung")}
        title={tr("Mit dem Auto verbinden")}
        subtitle={tr("Adapter in die OBD-Buchse stecken, Zündung an, verbinden. Den Rest findet Caruspex selbst heraus.")}
        actions={
          <Button icon="sparkles" onClick={() => openSetup()}>
            {t("caruspex::Usability", "Einrichtungs-Assistent")}
          </Button>
        }
      />
      {pro ? <TermStrip ids={noKklCable ? ["obd", "elm327", "can", "vin"] : ["obd", "elm327", "kkl", "can", "vin"]} /> : null}

      <div className="connect-columns">
        <StepsCard socketHint={vehicle.socketHint} noSocket={noSocket} truck={truck} motoSteps={vehicle.motoSteps} pro={pro} kkl={vehicle.kkl}>
          {phone ? null : <FindAdapters adapter={adapter} bt={bt} startConnect={startConnect} disabled={connecting || connected} />}
        </StepsCard>

        <Card className="connect-adapter" title={tr("Adapter")}>
          <AdapterOptions adapter={adapter} bt={bt} startConnect={startConnect} connectKkl={connectKkl} pro={pro} />

          <hr className="divider" />

          <VehiclePicker vehicle={vehicle} mode={mode} setMode={setMode} pro={pro} />

          {phone ? null : (
            <>
              <hr className="divider" />
              {anyway && !connecting ? <NoSocketNote gap={anyway} phone={phone} /> : null}
              {action}
            </>
          )}
          {details ? <div className="hint wrap selectable connect-details">{details}</div> : null}

          {error !== null ? (
            <div className="connect-error fade-in" role="alert" ref={errorBox}>
              <div className="connect-error-head">{lost ? tr("Die Verbindung ist abgerissen") : tr("Das hat nicht geklappt")}</div>
              <div className="wrap selectable">{silentStick && !pro ? tr("Der Adapter ist da, aber vom Auto ist noch nichts zu hören.") : error}</div>
              {help || lost || silentStick ? null : (
                <div className="subtle">
                  {tr(
                    "Häufige Gründe: Zündung aus, Adapter nicht ganz eingesteckt, falscher " +
                      "Anschluss gewählt, oder ein anderes Programm hält den Anschluss " +
                      "offen. Bei Bluetooth hilft oft, den Adapter neu zu koppeln.",
                  )}
                </div>
              )}
            </div>
          ) : null}
          {error !== null && silentStick && !connecting ? (
            <div className="connect-silent">
              <div className="subtle">
                {pro
                  ? tr(
                      "Viele neuere Autos sind an der Buchse still, bis man sie fragt. Bei eingeschalteter Zündung hört Caruspex noch einmal zu und fragt dann mit 500 kbit/s, der Bitrate fast aller Autos.",
                    )
                  : tr("Sitzt der Stecker fest, und ist die Zündung an? Viele neuere Autos melden sich erst, wenn man sie fragt.")}
              </div>
              <Button variant="primary" onClick={askSilentBus}>
                {pro ? tr("Mit 500 kbit/s verbinden") : tr("Auto fragen")}
              </Button>
            </div>
          ) : null}
          {error !== null && !connecting && kklCable ? <KklConnectButton primary onConnect={connectKkl} /> : null}
          {/* The adapter itself did not answer: the way on is to look for all
              of them, not to press the same button again. */}
          {error !== null && !lost && !connecting && !phone && mode !== "replay" && !silentStick && !kklCable && !adapterAnswered(help) ? (
            <Button icon="search" className="connect-all" onClick={() => emitApp("connect:search")}>
              {tf("Alle Adapter suchen")}
            </Button>
          ) : null}
          {error !== null && help && !silentStick ? <ConnectChecklist help={help} /> : null}
          {error !== null ? <ReportButton kind={lost ? "lost" : "connect"} error={error} failed /> : null}
          {error !== null && !connecting ? <WholeCheckButton small /> : null}
          {phone && anyway && !connecting ? <NoSocketNote gap={anyway} phone={phone} /> : null}
        </Card>
      </div>
      {phone ? <div className="connect-bar">{action}</div> : null}
    </Page>
  );
}
