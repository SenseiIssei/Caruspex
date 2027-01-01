import { demoPackArgs } from "./demoPackChoice";
// Connecting: the attempt for the chosen way, and the state of the
// connection from the backend events.
import { confirm } from "../../components/Modal";
import { isIos } from "../../lib/platform";
import { useState, type RefObject } from "react";
import { call, type ConnectHelp, type ConnectRoute } from "../../api";
import { t, translator } from "../../i18n";
import { useBackendEvent } from "../../lib/hooks";
import { halfWidth } from "../../lib/typing";
import { navigate } from "../../shell/nav";
import { garageStore, rememberedRoute } from "../../state/garage";
import { connectBy, forgetWay } from "../../state/wholeCheckOpen";
import { applySettings, markConnecting, setProMode, settingsStore, useSession } from "../../state/session";
import { type BleChoice, autoBle, CAN_WIFI, canFdPossible, protocolOrderFor, rememberMode, wifiAddress, type ConnectLatest, type ConnectOverride } from "./shared";
import type { Bluetooth } from "./useBluetooth";

const tr = translator("caruspex::ConnectPage");
// Texts of the truck option (SAE J1939).
const tk = translator("caruspex::Truck");
const MW = "caruspex::MainWindow";
// Texts of a Bluetooth device with an unknown name.
const tb = translator("caruspex::Bluetooth");

const chosenBle = (s: ConnectLatest, override?: ConnectOverride): BleChoice =>
  s.ble.items.find((i) => i.id === (override?.bleId ?? s.ble.selected)) ?? autoBle();

// A name nobody knows: lamps and printers have the same serial modules as
// cheap adapters, so nothing goes out before the user said yes.
const isTheAdapter = (item: BleChoice) =>
  confirm({
    title: tb("Ist das dein OBD-Adapter?"),
    icon: "bluetooth",
    text: tb(
      "Caruspex kennt den Namen %1 nicht. In der Liste stehen auch Lampen, Drucker und andere Geräte aus der Nähe. Nur verbinden, wenn es wirklich der Adapter an der OBD-Buchse ist. Caruspex fragt das Gerät dann zuerst nur, wer es ist, und trennt sofort, wenn es nicht wie ein Adapter antwortet.",
      item.name || item.id,
    ),
    confirm: tb("Ja, verbinden"),
    cancel: tr("Abbrechen"),
  });

export function useConnection(latest: RefObject<ConnectLatest>, withBluetooth: Bluetooth["withBluetooth"]) {
  // Connection state
  const [connected, setConnected] = useState(false);
  const reconnecting = useSession((s) => s.reconnecting);
  const [connecting, setConnecting] = useState(false);
  // Cancel was pressed; the backend answers with "closed".
  const [cancelling, setCancelling] = useState(false);
  // The error is that a connection broke off, not that none came about.
  const [lost, setLost] = useState(false);
  const [stateTone, setStateTone] = useState<"muted" | "warn" | "good" | "bad">("muted");
  const [details, setDetails] = useState("");
  const [error, setError] = useState<string | null>(null);
  // The checklist of the connection assistant for the last failed attempt.
  const [help, setHelp] = useState<ConnectHelp | null>(null);
  // The CAN stick that was found on a silent bus.
  const [silentStick, setSilentStick] = useState("");

  // --- Connecting ----------------------------------------------------------------------------

  const showError = (text: string, checklist: ConnectHelp | null = null) => {
    setLost(false);
    setError(text);
    setHelp(checklist && checklist.items.length > 0 ? checklist : null);
    setSilentStick("");
  };

  const onConnecting = () => {
    setConnecting(true);
    setStateTone("warn");
  };

  const startConnect = (override?: ConnectOverride) => {
    const s = latest.current;
    if (s.connected) {
      void call("close_adapter");
      return;
    }
    if (s.connecting) return;
    setError(null);
    if ((override?.mode ?? s.mode) !== "ble") {
      attempt(override);
      return;
    }
    // Without a chosen adapter it searches first.
    const item = chosenBle(s, override);
    const go = () => withBluetooth(!item.id, () => attempt(override));
    if (!item.id || item.adapter) go();
    else void isTheAdapter(item).then((yes) => yes && go());
  };

  const attempt = (override?: ConnectOverride) => {
    const s = latest.current;
    // The question of Android may have taken a while.
    if (s.connected || s.connecting) return;
    const values = settingsStore.get().values;
    const order = protocolOrderFor(s, values.protocolOrder, garageStore.get().cars);
    // The J1939 bit rate when connecting to a truck, else left out.
    const truckRateArg = s.truck ? s.truckRate : undefined;
    // The way that worked last time, when it fits what is chosen now: the
    // backend tries it first and searches as usual only if it fails.
    const remembered = (kind: string, fits: (r: ConnectRoute) => boolean): ConnectRoute | undefined => {
      const route = rememberedRoute(garageStore.get().cars, kind);
      return route && fits(route) ? route : undefined;
    };
    // How to connect, which "Auto komplett prüfen" can do once more.
    let way: (() => void) | undefined;
    switch (override?.mode ?? s.mode) {
      case "kkl": {
        // No ELM327 in the cable and only one protocol, so no order. The port
        // is not kept as lastPort: auto-connect looks for an ELM327 there.
        const device = override?.port ?? s.port;
        markConnecting(device ? t(MW, "Verbinde über %1 ...", device) : t(MW, "Suche den Adapter an allen Anschlüssen ..."));
        const route = remembered("kkl", (r) => !device || r.device === device);
        way = () => void call("open_kkl_obd", { device, remembered: route });
        break;
      }
      case "bmw":
        // The K+DCAN and KKL cable talk to the units on the BMW page.
        setProMode(true);
        navigate("bmw");
        return;
      case "cable": {
        const device = override?.port ?? s.port;
        markConnecting(device ? t(MW, "Verbinde über %1 ...", device) : t(MW, "Suche den Adapter an allen Anschlüssen ..."));
        // Remember the port so auto-connect knows where to go next time.
        if (device && values.lastPort !== device) void applySettings({ ...values, lastPort: device });
        const route = remembered("serial", (r) => !device || r.device === device);
        way = () => void call("open_serial", { device, baud: values.baudOverride, protocolOrder: order, remembered: route, truck: truckRateArg });
        break;
      }
      case "wifi": {
        const address = wifiAddress(s.address);
        if (!address) {
          showError(tr("Bitte die Adresse des Adapters eingeben. Falls du einen Port angibst, muss er zwischen 1 und 65535 liegen."));
          return;
        }
        const { host, port } = address;
        markConnecting(t(MW, "Verbinde mit %1:%2 ...", host, port));
        const route = remembered("tcp", (r) => r.device === `${host}:${port}`);
        way = () => void call("open_tcp", { host, port, protocolOrder: order, remembered: route, truck: truckRateArg });
        break;
      }
      case "demo":
        markConnecting(s.truck ? tk("Starte den Demo-Lkw ...") : t(MW, "Starte das Demo-Auto ..."));
        void call("open_demo", { protocolOrder: order, truck: truckRateArg, ...demoPackArgs(Boolean(s.truck)) });
        break;
      case "can": {
        const chosen = override?.canSpec ?? s.canDevices[s.canIndex]?.spec ?? "";
        const device = chosen === CAN_WIFI ? CAN_WIFI + halfWidth(s.canAddress).trim() : chosen;
        if (!device) {
          showError(tr("Kein CAN-Interface gefunden. Treiber installiert und Gerät eingesteckt?"));
          return;
        }
        // "+fd" right before the bit rate switches CAN FD on.
        const fd = s.canFd && canFdPossible(device) && !s.truck ? "+fd" : "";
        // A truck: the bit rate of the J1939 choice (the backend tries both
        // with automatic).
        const rate = s.truck ? (s.truckRate || 250) * 1000 : (override?.canRate ?? s.canRate);
        const spec = `${device}${fd}@${rate}`;
        markConnecting(t(MW, "Verbinde über das CAN-Interface %1 ...", spec));
        const route = remembered("can", (r) => r.device.split("@")[0] === device);
        way = () => void call("open_can", { spec, protocolOrder: order, remembered: route, truck: truckRateArg });
        break;
      }
      case "enet": {
        const host = halfWidth(s.enetHost).trim();
        // iOS lets an app search a network only with a permission of Apple's.
        if (isIos && !host) {
          showError(tr("Am iPhone kann Caruspex das Auto nicht selbst suchen. Bitte die Adresse des Autos eingeben."));
          return;
        }
        markConnecting(host ? t(MW, "Verbinde über ENET mit %1 ...", host) : t(MW, "Suche den BMW über ENET ..."));
        const route = remembered("enet", (r) => !host || r.device === host);
        way = () => void call("open_enet", { host, protocolOrder: order, remembered: route });
        break;
      }
      case "ble": {
        const item = chosenBle(s, override);
        markConnecting(
          item.id ? t(MW, "Verbinde über Bluetooth mit %1 ...", item.name || item.id) : t(MW, "Suche einen Bluetooth-Adapter ..."),
        );
        const route = remembered("ble", (r) => !item.id || r.device === item.id);
        way = () => void call("open_ble", { id: item.id, name: item.name, kinds: item.kinds, confirmed: !!item.id, protocolOrder: order, remembered: route, truck: truckRateArg });
        break;
      }
      case "replay": {
        const path = s.replayPath.trim();
        if (!path) {
          showError(tr("Erst eine Aufnahme wählen."));
          return;
        }
        markConnecting(t(MW, "Spiele die Aufnahme %1 ab ...", path));
        void call("open_replay", { path, realTime: s.replayRealTime, protocolOrder: order });
        break;
      }
    }
    if (way) connectBy(way);
    else forgetWay();
    onConnecting();
  };

  const cancelConnect = () => {
    if (!latest.current.connecting || cancelling) return;
    setCancelling(true);
    void call("close_adapter");
  };

  const stopReconnect = () => {
    if (!reconnecting) return;
    void call("close_adapter");
  };

  // --- Backend events -------------------------------------------------------------------------

  useBackendEvent("connected", ({ adapter, transport, protocol }) => {
    setConnected(true);
    rememberMode(latest.current.mode);
    setConnecting(false);
    setCancelling(false);
    setStateTone("good");
    setDetails(tr("Adapter: %1\nWeg: %2\nProtokoll: %3", adapter, transport, protocol));
    setError(null);
  });

  useBackendEvent("failed", ({ error: text, help: checklist, silentStick: stick }) => {
    setConnecting(false);
    setCancelling(false);
    if (!latest.current.connected) setStateTone("bad");
    showError(text, checklist ?? null);
    setSilentStick(stick ?? "");
  });

  useBackendEvent("closed", ({ lost: reason }) => {
    setConnected(false);
    setConnecting(false);
    setCancelling(false);
    setStateTone(reason ? "bad" : "muted");
    setDetails("");
    if (reason) {
      showError(reason);
      setLost(true);
    }
  });

  return { connected, connecting, cancelling, reconnecting, lost, stateTone, details, error, help, silentStick, startConnect, cancelConnect, stopReconnect };
}
