// The adapter choice of the connection page: the kinds as chips, the
// settings of the chosen one and the truck option.
import { lazy, Suspense, useEffect, useState } from "react";
import { Button, Check, Select, TextInput } from "../../components/ui";
import { translator } from "../../i18n";
import { isAndroid, isIos, isMobileApp, noKklCable, noKLineCable } from "../../lib/platform";
import { call } from "../../api";
import { demoClockOn, onDemoClockFlag } from "../../lib/demoClockFlag";
import { endsTyping } from "../../lib/typing";
import { cableNote } from "../../state/kLine";
import { BluetoothPermission, KklConnectButton, ModeChip, ObdlinkMxNote, RefreshButton } from "./parts";
import { CAN_RATES, CAN_WIFI, canFdPossible, maybeKklCable, portLabel, type Mode, type StartConnect } from "./shared";
import type { AdapterChoice } from "./useAdapterChoice";
import type { Bluetooth } from "./useBluetooth";

const DemoPackPicker = lazy(() => import("./DemoPackPicker"));

const tr = translator("caruspex::ConnectPage");
const tu = translator("caruspex::Usability");
// Texts of the Android app.
const ta = translator("caruspex::Android");
// Texts of the truck option (SAE J1939).
const tk = translator("caruspex::Truck");
const tbmw = translator("caruspex::BmwPage");

// The ways few people need. They wait behind "more", in Profi mode
// they are simply there.
const RARE: readonly Mode[] = ["enet", "can", "replay", "bmw"];

export function AdapterOptions({
  adapter,
  bt,
  startConnect,
  connectKkl,
  pro,
}: {
  adapter: AdapterChoice;
  bt: Bluetooth;
  startConnect: StartConnect;
  connectKkl: () => void;
  pro: boolean;
}) {
  const {
    mode,
    setMode,
    hasBle,
    ports,
    port,
    setPort,
    address,
    setAddress,
    replayPath,
    setReplayPath,
    replayRealTime,
    setReplayRealTime,
    enetHost,
    setEnetHost,
    canDevices,
    canIndex,
    setCanIndex,
    canAddress,
    setCanAddress,
    canRate,
    setCanRate,
    canFd,
    setCanFd,
    truck,
    setTruck,
    truckRate,
    setTruckRate,
    refreshPorts,
    refreshCanDevices,
    pickReplay,
  } = adapter;
  const { ble, setBle, bleScanning, bleNote, pinHint, scanBle, btBlocked, permission } = bt;

  const portOptions = [{ value: "", label: tr("Automatisch suchen") }, ...ports.map((p) => ({ value: p.device, label: portLabel(p) }))];
  const bleOptions = ble.items.map((i) => ({ value: i.id, label: i.label }));
  const canOptions = canDevices.map((d, i) => ({ value: i, label: d.label }));
  const canSpec = canDevices[canIndex]?.spec ?? "";
  const fdPossible = canFdPossible(canSpec);
  const rateOptions = CAN_RATES.map((r) => ({ value: r, label: `${r / 1000} kbit/s` }));
  const truckRateOptions = [
    { value: 0, label: tk("Automatisch (250, dann 500 kbit/s)") },
    { value: 250, label: tk("250 kbit/s (schwarze Buchse, Typ 1)") },
    { value: 500, label: tk("500 kbit/s (grüne Buchse, Typ 2)") },
  ];
  const bleChip = hasBle ? <ModeChip mode="ble" current={mode} icon="bluetooth" label={tr("Bluetooth")} onPick={setMode} /> : null;
  // Opens by itself when something in it is chosen, here or by a hand-over
  // (the assistant, the last adapter, a truck from the catalog).
  const inUse = truck || RARE.includes(mode);
  const [more, setMore] = useState(inUse);
  useEffect(() => {
    if (inUse) setMore(true);
  }, [inUse]);
  const truckPossible = mode !== "enet" && mode !== "replay" && mode !== "kkl" && mode !== "bmw";
  const [clockOn, setClockOn] = useState(demoClockOn);
  const [clockVehicle, setClockVehicle] = useState("");
  const [clockRecording, setClockRecording] = useState(false);
  useEffect(() => onDemoClockFlag(() => setClockOn(demoClockOn())), []);
  useEffect(() => {
    if (!clockOn) return;
    setMode("demo");
    setTruck(false);
    let left = false;
    void call("demo_clock_state").then((state) => {
      if (left) return;
      setClockVehicle(state.vehicle);
      setClockRecording(state.recording);
      if (state.recording) {
        setMode("replay");
        setReplayPath("");
      } else {
        setMode("demo");
        setTruck(false);
      }
    });
    return () => {
      left = true;
    };
  }, [clockOn, setMode, setReplayPath, setTruck]);
  const rareChips = (
    <>
      {/* On a phone: the network of the car and the CAN interfaces that come over Wi-Fi. */}
      <ModeChip mode="enet" current={mode} icon="ethernet" label={isMobileApp ? tr("ENET über WLAN") : tr("Netzwerkkabel")} onPick={setMode} />
      <ModeChip mode="can" current={mode} icon="cpu" label={tr("CAN-Interface")} onPick={setMode} />
      <ModeChip mode="replay" current={mode} icon="play" label={tr("Aufnahme")} onPick={setMode} />
      {noKLineCable ? null : <ModeChip mode="bmw" current={mode} icon="car" label={tbmw("BMW E-Reihe")} onPick={setMode} />}
    </>
  );
  const truckOption = truckPossible ? (
    <div className="connect-truck">
      <Check checked={truck} onChange={setTruck}>
        {tk("Lkw oder Bus (SAE J1939)")}
      </Check>
      {truck ? (
        <>
          <div className="connect-line">
            <span className="subtle">{tk("Bitrate")}</span>
            <Select className="grow" aria-label={tk("Bitrate")} value={truckRate} options={truckRateOptions} onChange={setTruckRate} />
          </div>
          <div className="hint">
            {tk(
              "Caruspex hört zuerst nur zu, J1939 sendet fast alles von selbst. Transporter wie Sprinter, Transit oder Crafter sprechen normales OBD-II, für sie das Häkchen auslassen.",
            )}
          </div>
          {mode === "can" && truckRate !== 0 ? (
            <div className="hint">
              {tk(
                "Mit selbst gewählter Bitrate nimmt ein CAN-Stick auch an einem stillen Bus teil. Ist sie falsch und wacht der Bus gerade auf, kann er ihn stören. Mit Automatisch hört er dort nur zu.",
              )}
            </div>
          ) : null}
        </>
      ) : null}
    </div>
  ) : null;

  return (
    <>
      {clockOn ? (
        <div className="connect-chips">
          {clockRecording ? (
            <ModeChip mode="replay" current={mode} icon="play" label={tr("Aufnahme")} onPick={setMode} />
          ) : (
            <ModeChip mode="demo" current={mode} icon="sparkles" label={tr("Demo-Auto")} onPick={setMode} />
          )}
        </div>
      ) : (
      <div className="connect-chips">
        {isMobileApp ? bleChip : null}
        {isIos ? null : (
          <ModeChip
            mode="cable"
            current={mode}
            icon="usb"
            label={isAndroid ? ta("USB-Kabel (OTG)") : pro ? tr("USB oder COM-Port") : tr("USB-Kabel")}
            onPick={setMode}
          />
        )}
        {isMobileApp ? null : bleChip}
        <ModeChip mode="wifi" current={mode} icon="wifi" label={tr("WLAN")} onPick={setMode} />
        {noKklCable ? null : <ModeChip mode="kkl" current={mode} icon="cable" label={tu("KKL-Kabel")} onPick={setMode} />}
        <ModeChip mode="demo" current={mode} icon="sparkles" label={tr("Demo-Auto")} onPick={setMode} />
        {pro ? rareChips : null}
      </div>
      )}
      {clockOn ? null : pro ? (
        truckOption
      ) : (
        <details className="fold" open={more} onToggle={(e) => setMore(e.currentTarget.open)}>
          <summary>{tr("Lkw, Bus und weitere Möglichkeiten")}</summary>
          <div className="fold-body">
            <div className="connect-chips">{rareChips}</div>
            {truckOption}
          </div>
        </details>
      )}

      <div className="connect-mode fade-in" key={mode}>
        {mode === "cable" ? (
          <>
            <div className="connect-line">
              <Select className="grow" aria-label={tu("Anschluss")} value={port} options={portOptions} onChange={setPort} />
              <RefreshButton title={tr("Anschlüsse neu suchen")} onClick={() => void refreshPorts()} />
            </div>
            <div className="hint">
              {isAndroid
                ? ta(
                    "Ein USB-Adapter braucht ein OTG-Kabel am Handy. Android fragt beim ersten " +
                      "Verbinden, ob Caruspex ihn benutzen darf.",
                  )
                : tr(
                    "Bluetooth-Adapter erscheinen nach dem Koppeln in Windows als " +
                      "eigener COM-Anschluss. Bei Automatisch probiert Caruspex alle " +
                      "Anschlüsse der Reihe nach.",
                  )}
            </div>
            {!noKklCable && maybeKklCable(ports.find((p) => p.device === port)) ? (
              <div className="connect-silent">
                <div className="hint">
                  {tr(
                    "Ist das ein KKL-Kabel (VAG 409.1)? Darin steckt kein ELM327, es spricht direkt mit den Steuergeräten.",
                  )}
                </div>
                <KklConnectButton onConnect={connectKkl} />
              </div>
            ) : null}
          </>
        ) : null}

        {mode === "wifi" ? (
          <>
            <TextInput className="connect-field ltr" aria-label={tu("Adresse und Port")} value={address} onChange={setAddress} onKeyDown={(e) => endsTyping(e) && startConnect()} />
            <div className="hint">
              {tr(
                "Erst mit dem WLAN des Adapters verbinden. Die meisten nutzen 192.168.0.10, Port 35000. Bleibt das stehen, probiert Caruspex auch andere bekannte Adressen.",
              )}
            </div>
          </>
        ) : null}

        {mode === "demo" && !truck && !clockOn ? <Suspense fallback={null}><DemoPackPicker /></Suspense> : null}
        {clockOn && clockVehicle ? <div className="subtle connect-demo-text">{clockVehicle}</div> : null}

        {mode === "demo" ? (
          <div className="subtle connect-demo-text">
            {truck
              ? tk(
                  "Ein nachgebauter Lkw im Programm: Motor, Getriebe, Bremsen, Kombiinstrument und Tachograph am J1939-Bus, mit zwei aktiven und zwei früheren Fehlern.",
                )
              : tr(
                  "Ein nachgebautes Auto im Programm: es fährt, wärmt sich auf, " +
                    "hat ein paar Fehler gespeichert. Ideal zum Ausprobieren, ganz " +
                    "ohne Adapter.",
                )}
          </div>
        ) : null}

        {mode === "replay" ? (
          <>
            {clockOn ? null : (
            <div className="connect-line">
              <TextInput
                className="grow connect-field"
                aria-label={tr("Aufnahme wählen (.jsonl)")}
                value={replayPath}
                onChange={setReplayPath}
                placeholder={tr("Aufnahme wählen (.jsonl)")}
              />
              <Button className="connect-tall" onClick={() => void pickReplay()}>
                {tr("Wählen")}
              </Button>
            </div>
            )}
            <Check checked={replayRealTime} onChange={setReplayRealTime}>
              {tr("Im ursprünglichen Tempo abspielen")}
            </Check>
            <div className="hint">
              {tr(
                "Spielt eine aufgezeichnete Sitzung ab, als wäre das Auto da. Gut für " +
                  "die Fehlersuche, oder wenn jemand eine Aufnahme schickt.",
              )}
            </div>
          </>
        ) : null}

        {mode === "ble" && permission ? <BluetoothPermission {...permission} /> : null}

        {mode === "ble" && !btBlocked ? (
          <>
            <div className="connect-line">
              <Select
                className="grow"
                aria-label={tr("Bluetooth")}
                value={ble.selected}
                options={bleOptions}
                onChange={(id) => setBle((b) => ({ ...b, selected: id }))}
              />
              <RefreshButton title={tr("Nach Bluetooth-Geräten suchen")} onClick={scanBle} disabled={bleScanning} />
            </div>
            <div className="hint">{bleNote}</div>
            {pinHint ? <div className="hint">{pinHint}</div> : null}
            {isIos ? <ObdlinkMxNote /> : null}
          </>
        ) : null}

        {mode === "enet" ? (
          <>
            <TextInput
              className="connect-field"
              aria-label={tu("Netzwerkadresse")}
              value={enetHost}
              onChange={setEnetHost}
              placeholder={
                isIos ? tr("Adresse des Autos, zum Beispiel 169.254.1.1") : tr("Automatisch suchen, oder die Adresse des Autos (169.254.x.x)")
              }
              onKeyDown={(e) => endsTyping(e) && startConnect()}
            />
            <div className="hint">
              {isMobileApp
                ? tr(
                    "Für einen ENET-Adapter mit eigenem WLAN (BMW und Mini ab der F-Baureihe). Erst mit seinem WLAN verbinden, Zündung an. Caruspex liest nur, Codieren und Flashen gehören in die Werkstattsoftware.",
                  )
                : tr(
                    "Für ein ENET-Kabel (BMW und Mini ab der F-Baureihe) oder ein DoIP-Kabel " +
                      "(viele neuere Autos) zwischen OBD-Buchse und Netzwerkanschluss. " +
                      "Caruspex erkennt selbst, was das Auto spricht. Zündung an; nach dem " +
                      "Einstecken braucht der Rechner bis zu einer Minute für seine " +
                      "automatische Adresse. Caruspex liest nur, Codieren und Flashen gehören " +
                      "in die Werkstattsoftware.",
                  )}
            </div>
          </>
        ) : null}

        {mode === "kkl" ? (
          <>
            <div className="connect-line">
              <Select className="grow" aria-label={tu("Anschluss")} value={port} options={portOptions} onChange={setPort} />
              <RefreshButton title={tr("Anschlüsse neu suchen")} onClick={() => void refreshPorts()} />
            </div>
            <div className="hint">{tu("USB-Kabel ohne ELM327, für ältere VW, Audi, Seat und Skoda.")}</div>
            <div className="hint">
              {tu("Caruspex liest damit die Messwerte und Fehler des Motors auf allen Seiten, nur lesend. Abgastests (Readiness) und Freeze Frames liefert dieses Kabel nicht. Die anderen Steuergeräte wie ABS und Airbag stehen im Profimodus auf der Seite Alle Steuergeräte.")}
              {cableNote()}
            </div>
          </>
        ) : null}

        {mode === "bmw" ? (
          <>
            <div className="hint">
              {tbmw(
                "Für BMW der E-Reihe von etwa 1995 bis 2007 (E36, E38, E39, E46, E53, E83, E85, dazu E60, E87 und E90 bis 03/2007): ein K+DCAN-Kabel mit dem Schalter auf K-Line oder ein KKL-Kabel. Caruspex fragt damit jedes Steuergerät über DS2 oder KWP2000.",
              )}
            </div>
            <div className="hint">
              {tbmw(
                "Den Schalter vor dem Einstecken umlegen; K-Line ist bei den meisten Kabeln die linke Stellung und verbindet Pin 7 und 8. BMW ab 03/2007 und die F- und G-Reihe sprechen D-CAN oder Ethernet: dafür USB, WLAN oder Netzwerkkabel wählen.",
              )}
            </div>
          </>
        ) : null}

        {mode === "can" ? (
          <>
            <div className="connect-line">
              <Select className="grow" aria-label={tu("CAN-Adapter")} value={canIndex} options={canOptions} onChange={setCanIndex} disabled={canOptions.length === 0} />
              <Select className="connect-rate" aria-label={tk("Bitrate")} value={canRate} options={rateOptions} onChange={setCanRate} />
              <RefreshButton title={tr("Anschlüsse neu suchen")} onClick={() => void refreshCanDevices()} />
            </div>
            {canSpec === CAN_WIFI ? (
              <>
                <TextInput
                  className="connect-field ltr"
                  value={canAddress}
                  onChange={setCanAddress}
                  onKeyDown={(e) => endsTyping(e) && startConnect()}
                />
                <div className="hint">
                  {tr(
                    "Für Platinen mit GVRET oder SLCAN über WLAN (Macchina A0, ESP32RET). Erst mit ihrem WLAN verbinden; die meisten nutzen 192.168.4.1, Port 23.",
                  )}
                </div>
              </>
            ) : null}
            {isMobileApp ? null : (
              <>
                <Check checked={canFd && fdPossible} disabled={!fdPossible} onChange={setCanFd}>
                  {tr("CAN FD (neueste Autos; nur SocketCAN, J2534-Geräte und candleLight-Sticks, die es können)")}
                </Check>
                <div className="hint">
                  {tr(
                    "Für Geräte, die rohe CAN-Nachrichten liefern: CAN-Sticks (CANable, CANtact, USBtin, CANUSB) und Macchina-Platinen ohne eigenen Treiber, J2534-PassThru (Tactrix OpenPort, Mongoose, VCX Nano, Scanmatik und viele mehr, auch mit alten 32-Bit-Treibern), PEAK PCAN und Kvaser mit dem Treiber des Herstellers und unter Linux SocketCAN.",
                  )}
                </div>
              </>
            )}
            <div className="hint">
              {tr(
                "Fast alle Autos: 500 kbit/s. CAN-Sticks hören erst zu und nehmen die Bitrate, die sie auf dem Bus hören.",
              )}
            </div>
          </>
        ) : null}
      </div>
    </>
  );
}

