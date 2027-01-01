// Pieces the K-line pages share (ScanPage, ThrottlePage, KklToolsPage): the
// port choice that each Qt page filled from enumeratePorts(), and the
// one-button message box (QMessageBox::information / warning).
import { useCallback, useEffect, useState, type ReactNode } from "react";
import { call } from "../api";
import { Modal, confirm } from "../components/Modal";
import { Button, Select, type Option } from "../components/ui";
import { t, translator, type Translator } from "../i18n";
import { kklOnlyReads, noKLineCable, noKklCable } from "../lib/platform";
import { ReportButton } from "../shell/ProblemHost";
import { ADAPTER_DEVICE, adapterOnlyReadsNote, kkl, noWayOnPhone, onlyReadsNote, useAdapterForOlder } from "../state/kLine";
import { lastCable, noteChips } from "../state/problem";
import { useSession } from "../state/session";
import "./Workshop.css";

const ways = translator("caruspex::KklWays");
const ts = translator("caruspex::ScanPage");

// The port choice for VAG TP 2.0 on the CAN interface of the connection
// (worker.rs TP20_DEVICE), and the prefix for the K-line of a J2534 device
// (J2534_DEVICE_PREFIX).
export const TP20_DEVICE = "tp20";
export const J2534_DEVICE_PREFIX = "j2534:";
// All units over the KKL cable of the connection (worker.rs KKL_CONNECTION).
export const KKL_CONNECTION = "kkl";

// Why nothing is cleared, tested or set over this port; "" where it is.
export function readsOnly(port: string): string {
  if (port === ADAPTER_DEVICE) return adapterOnlyReadsNote();
  return kklOnlyReads && port !== TP20_DEVICE ? onlyReadsNote() : "";
}

// Why the list is empty and what helps.
export const noWay = () =>
  `${
    noKLineCable
      ? noWayOnPhone()
      : ways(
          "Erst ein KKL-Kabel anstecken und auf Suchen drücken. VW, Audi, Seat und Skoda von etwa 2004 bis 2012 gehen auch ohne: über eine CAN-Schnittstelle (J2534, SLCAN, SocketCAN) mit dem Auto verbinden, dann steht TP 2.0 in der Liste.",
        )
  } ${ways("Mit einem OBDLink geht es ohne weiteres Kabel: erst mit dem Auto verbinden, dann steht der Adapter in der Liste.")}`;

// The serial ports, then the K-line of every usable J2534 device.
async function cablePorts(label: (device: string, description: string) => string): Promise<Option<string>[]> {
  let list: Option<string>[] = [];
  try {
    const ports = await call("list_serial_ports");
    noteChips(ports);
    list = ports.map((p) => ({ value: p.device, label: label(p.device, p.description) }));
  } catch {
    // No ports is the same as no answer.
  }
  try {
    const devices = await call("list_j2534_devices");
    for (const d of devices.filter((x) => x.usable)) {
      list.push({ value: J2534_DEVICE_PREFIX + d.library, label: ways("K-Line über J2534: %1", d.name) });
    }
  } catch {
    // No PassThru drivers, or not on Windows.
  }
  return list;
}

// Whether the connected car can be one with such units: a brand nobody knows
// yet may be.
async function mayBeVag(brand: string): Promise<boolean> {
  return !brand || (await call("brand_family", { brand }).catch(() => "")) === "VAG";
}

// The serial ports as choices, with the ways that need no KKL cable in front:
// the adapter that is connected if it reaches these units,
// TP 2.0 while the car is connected through a raw CAN interface (VW, Audi,
// Seat, Skoda of about 2004 to 2012), then the K-line of every usable J2534
// device. With nothing at all the list holds one entry with an empty device,
// which the pages answer with the "Kein Anschluss" message.
// label: how a port is shown; the Qt pages differ a little in this.
export function usePorts(tr: Translator, label: (device: string, description: string) => string) {
  const rawCan = useSession((s) => s.connected && s.rawCan);
  const adapter = useAdapterForOlder();
  const brand = useSession((s) => (s.connected ? (s.identity?.codeBrand ?? "") : ""));
  // The cable the app is connected with; the worker lends it to these pages.
  const cable = useSession((s) => (s.connected && s.route?.kind === "kkl" ? s.route.device : ""));
  const [options, setOptions] = useState<Option<string>[]>([{ value: "", label: tr("kein Anschluss gefunden") }]);
  const [port, setPort] = useState("");
  const refresh = useCallback(async () => {
    let list: Option<string>[] = [];
    if (!noKklCable) list = await cablePorts(label);
    if (rawCan) list.unshift({ value: TP20_DEVICE, label: ways("TP 2.0 über die CAN-Schnittstelle (VAG etwa 2004 bis 2012)") });
    if (adapter && (await mayBeVag(brand))) list.unshift({ value: ADAPTER_DEVICE, label: ways("Verbundener Adapter (liest nur)") });
    if (cable && !list.some((o) => o.value === cable)) list.unshift({ value: cable, label: label(cable, "") });
    if (list.length === 0) list = [{ value: "", label: tr("kein Anschluss gefunden") }];
    setOptions(list);
    // The cable of the connection first: no other port reaches the car then.
    // Else what was picked stays while it is still there, or the first entry.
    setPort((picked) => cable || (picked && list.some((o) => o.value === picked) ? picked : list[0]!.value));
    // The label function and the translator are fixed per page; the list is
    // built again when the connection changes.
  }, [rawCan, adapter, brand, cable]);
  useEffect(() => {
    void refresh();
  }, [refresh]);
  return { options, port, setPort, refresh };
}

// "Anschluss:" and the port choice, as the Qt rows have them.
export function PortChoice({
  caption,
  options,
  value,
  onChange,
  disabled,
}: {
  caption: string;
  options: readonly Option<string>[];
  value: string;
  onChange: (value: string) => void;
  disabled?: boolean;
}) {
  return (
    <label className="ws-field ws-port">
      <span className="ws-caption">{caption}</span>
      <Select className="grow" value={value} options={options} onChange={onChange} disabled={disabled} />
    </label>
  );
}

// A message with a single OK button. show() opens it; the element goes
// somewhere into the page.
export function useMessageBox(): [ReactNode, (title: string, text: ReactNode) => void] {
  const [box, setBox] = useState<{ title: string; text: ReactNode } | null>(null);
  const close = useCallback(() => setBox(null), []);
  const element = box ? (
    <Modal
      small
      title={box.title}
      icon="info"
      onClose={close}
      footer={
        <Button variant="primary" onClick={close} autoFocus>
          {t("QPlatformTheme", "OK")}
        </Button>
      }
    >
      <div className="wrap">{box.text}</div>
    </Modal>
  ) : null;
  const show = useCallback((title: string, text: ReactNode) => setBox({ title, text }), []);
  return [element, show];
}

// Where a K-line page stands: muted when idle, green when connected.
export function KklState({ connected, text }: { connected: boolean; text: string }) {
  return (
    <div className={connected ? "ws-state on" : "ws-state"}>
      <span className="ws-state-dot" />
      {text}
    </div>
  );
}

// Over the KKL cable the app is connected with, these pages open a unit on
// that same cable: there is no port to choose and nothing to plug in.
export const borrowsCable = () =>
  kkl(
    "Caruspex ist schon über das KKL-Kabel verbunden. Diese Seite spricht über dasselbe Kabel direkt mit dem Steuergerät. Solange es geöffnet ist, pausieren die anderen Seiten, danach geht es dort weiter.",
  );
export const cableButton = (open: boolean) => (open ? kkl("Steuergerät schließen") : kkl("Steuergerät öffnen"));
export const cableWaiting = () => kkl("Kabel verbunden, Steuergerät noch nicht geöffnet");

// The last message of the K-line Worker under a card, red for errors.
export function KklMessage({ text, error }: { text: string; error: boolean }) {
  if (!text) return null;
  return (
    <div className={error ? "ws-message error fade-in" : "ws-message fade-in"} key={text}>
      {text}
      {error ? <ReportButton error={text} cable={lastCable} /> : null}
    </div>
  );
}

// Clearing in every unit of the K-line is asked for, wherever it starts.
export function askClearEverywhere(clearAttempts: number): Promise<boolean> {
  return confirm({
    title: ts("Überall löschen"),
    icon: "alert",
    danger: true,
    text: (
      <>
        <div className="strong">{ts("In jedem gefundenen Steuergerät den Fehlerspeicher löschen?")}</div>
        <div className="subtle" style={{ marginTop: 8 }}>
          {ts(
            "Jedes Steuergerät wird angefunkt, ausgelesen und gelöscht. Klappt das Löschen nicht, wird es bis zu %1-mal wiederholt und jedes Mal nachgeprüft.\n\nWas das nicht kann: einen Fehler beseitigen, dessen Ursache noch besteht. Der steht sofort wieder drin. Löschen ersetzt keine Reparatur.\n\nZündung an, Motor aus. Der Durchlauf dauert einige Minuten.",
            clearAttempts,
          )}
        </div>
      </>
    ),
    confirm: ts("Ja, überall löschen"),
    cancel: ts("Abbrechen"),
  });
}
