// "Find adapters": one button that looks for all of them at once, below the
// steps. The answer is one list of USB, paired and Bluetooth adapters, with
// the Wi-Fi adapter as an entry; a click on a row connects. Searching only
// lists what is there, nothing is sent to any device. The card next to it
// keeps every single way for those who know theirs.
import { useEffect, useRef, useState } from "react";
import { call, type SerialPortInfo } from "../../api";
import { Icon, type IconName } from "../../components/Icon";
import { Button, Spinner } from "../../components/ui";
import { translator } from "../../i18n";
import { useAppEvent } from "../../lib/hooks";
import { hasSettingsPages, isIos } from "../../lib/platform";
import { BluetoothPermission } from "./parts";
import { useProMode } from "../../state/session";
import type { AdapterChoice } from "./useAdapterChoice";
import { androidAsksForPin, type Bluetooth } from "./useBluetooth";
import type { BleChoice, CanChoice, ConnectOverride, Mode, StartConnect } from "./shared";

const tf = translator("caruspex::FindAdapters");
// Texts of the iPhone and iPad app, which has no USB.
const ti = translator("caruspex::Iphone");

export interface FoundRow {
  key: string;
  icon: IconName;
  name: string;
  about: string;
  // What a click connects with.
  choice: ConnectOverride & { mode: Mode };
}

// CAN interfaces that are plugged in for sure. A J2534 driver is there
// without its device as well, and a serial port may be anything.
const CAN_PLUGGED_IN = /^(gsusb|pcan|kvaser|socketcan):/;

// What a search offers: ports with an adapter's chip, Bluetooth devices
// recognised as an adapter, CAN interfaces, and always the Wi-Fi adapter last, which no
// search can see. Everything else stays in the choice next to the list.
// `plain`: without the figures only those need who know what they mean.
export function foundRows(ports: SerialPortInfo[], devices: BleChoice[], address: string, can: CanChoice[] = [], plain = false): FoundRow[] {
  const rows: FoundRow[] = [];
  for (const p of ports) {
    if (!p.likelyAdapter) continue;
    const bluetooth = /bluetooth/i.test(p.description);
    rows.push({
      key: `port:${p.device}`,
      icon: bluetooth ? "bluetooth" : "usb",
      name: p.device,
      about: [bluetooth ? tf("Bluetooth, gekoppelt") : tf("USB"), p.chipGuess || p.description].filter(Boolean).join(" · "),
      choice: { mode: "cable", port: p.device },
    });
  }
  for (const d of devices) {
    if (!d.id || !d.adapter) continue;
    rows.push({
      key: `ble:${d.id}`,
      icon: "bluetooth",
      name: d.name || d.id,
      about: [tf("Bluetooth"), !plain && d.rssi && `${d.rssi} dBm`, d.unpaired && androidAsksForPin()].filter(Boolean).join(" · "),
      choice: { mode: "ble", bleId: d.id },
    });
  }
  for (const c of can) {
    if (!CAN_PLUGGED_IN.test(c.spec)) continue;
    rows.push({
      key: `can:${c.spec}`,
      icon: "cpu",
      name: c.label,
      about: tf("CAN-Interface"),
      choice: { mode: "can", canSpec: c.spec },
    });
  }
  rows.push({
    key: "wifi",
    icon: "wifi",
    name: tf("WLAN-Adapter"),
    about: plain ? tf("Vorher mit seinem WLAN verbinden") : tf("%1, vorher mit seinem WLAN verbinden", address),
    choice: { mode: "wifi" },
  });
  return rows;
}

/** The one adapter a search found, if there is no other to choose from. Not a
 *  CAN interface: whoever has one wants to set it up. */
export function onlyAdapter(rows: readonly FoundRow[]): FoundRow | null {
  const found = rows.filter((r) => r.choice.mode !== "wifi");
  return found.length === 1 && found[0]!.choice.mode !== "can" ? found[0]! : null;
}

export function FindAdapters({
  adapter,
  bt,
  startConnect,
  disabled,
}: {
  adapter: AdapterChoice;
  bt: Bluetooth;
  startConnect: StartConnect;
  // While connecting or connected.
  disabled: boolean;
}) {
  const pro = useProMode();
  const [searched, setSearched] = useState(false);
  // The assistant ended with "search": a single adapter is the answer, and
  // nothing is left to click.
  const connectOne = useRef(false);
  const [listing, setListing] = useState(false);
  const { ports, hasBle, address, canDevices } = adapter;
  const { ble, bleScanning } = bt;
  const searching = listing || bleScanning;

  const search = () => {
    setSearched(true);
    if (!isIos) {
      setListing(true);
      void Promise.all([adapter.refreshPorts(), adapter.refreshCanDevices()]).finally(() => setListing(false));
    }
    if (hasBle && !bleScanning) bt.scanBle();
  };

  // From the assistant and from a failed attempt.
  useAppEvent<boolean | undefined>("connect:search", (connectIt) => {
    if (searching || disabled) return;
    connectOne.current = connectIt === true;
    search();
  });

  // Pairing and joining the Wi-Fi happen in the settings of the system. Back
  // in the window the search runs again by itself, once.
  const [away, setAway] = useState(false);
  const latestSearch = useRef(search);
  latestSearch.current = search;
  useEffect(() => {
    if (!away) return;
    const back = () => {
      setAway(false);
      latestSearch.current();
    };
    window.addEventListener("focus", back);
    return () => window.removeEventListener("focus", back);
  }, [away]);
  const openSettings = (page: "bluetooth" | "wifi") => {
    void call("open_system_settings", { page }).then(
      () => setAway(true),
      () => undefined,
    );
  };

  // The list grows below the steps; in a low window it comes into view, and
  // at the start already when the search was asked for elsewhere on the page.
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (searched) box.current?.scrollIntoView({ block: "nearest" });
  }, [searched, searching]);

  const rows = foundRows(ports, ble.items, address, canDevices, !pro);
  const found = rows.length - 1;
  const others = ble.items.filter((i) => i.id && !i.adapter).length;

  // The choice next to the list shows what was clicked here.
  const connect = ({ choice }: FoundRow) => {
    adapter.setMode(choice.mode);
    if (choice.port) adapter.setPort(choice.port);
    if (choice.bleId) bt.setBle((b) => ({ ...b, selected: choice.bleId! }));
    if (choice.canSpec) adapter.setCanIndex(Math.max(0, canDevices.findIndex((c) => c.spec === choice.canSpec)));
    startConnect(choice);
  };

  const latestConnect = useRef(connect);
  latestConnect.current = connect;
  useEffect(() => {
    if (!searched || searching || !connectOne.current) return;
    connectOne.current = false;
    const one = disabled ? null : onlyAdapter(rows);
    if (one) latestConnect.current(one);
    // Once, when the search is over.
  }, [searched, searching]);

  return (
    <div className="find-adapters" ref={box}>
      <Button icon="search" className="find-button" onClick={search} disabled={searching || disabled}>
        {searched && !searching ? tf("Noch einmal suchen") : tf("Adapter suchen")}
      </Button>
      {searched ? (
        <>
          <div className="find-state" role="status">
            {searching ? (
              <>
                <Spinner size={14} />
                {isIos ? ti("Suche Bluetooth-Adapter ...") : tf("Suche USB- und Bluetooth-Adapter ...")}
              </>
            ) : found > 0 ? (
              tf("Gefunden. Ein Klick verbindet.")
            ) : bt.btBlocked ? null : isIos ? (
              ti("Kein Bluetooth-Adapter gefunden. Steckt er, und ist die Zündung an?")
            ) : (
              tf("Kein USB- oder Bluetooth-Adapter gefunden. Steckt er, und ist die Zündung an?")
            )}
          </div>
          {/* The card next to it shows the same note when Bluetooth is chosen. */}
          {!searching && bt.btBlocked && bt.permission && adapter.mode !== "ble" ? <BluetoothPermission {...bt.permission} /> : null}
          <ul className="find-list">
            {rows.map((row) => (
              <li key={row.key}>
                <button type="button" className="find-row" onClick={() => connect(row)} disabled={disabled}>
                  <Icon name={row.icon} size={18} className="find-icon" />
                  <span className="find-texts">
                    <span className="find-name">{row.name}</span>
                    <span className="find-about">{row.about}</span>
                  </span>
                  <Icon name="chevron-right" size={16} className="muted find-go" />
                </button>
              </li>
            ))}
          </ul>
          {!searching && found === 0 && !isIos && !bt.btBlocked ? (
            <div className="find-next">
              <div className="subtle">
                {tf(
                  "Stecker ohne Kabel: einen Bluetooth-Adapter einmal koppeln (PIN meist 1234 oder 0000) oder Handy oder Rechner mit dem WLAN des Adapters verbinden. Dann noch einmal suchen.",
                )}
              </div>
              {hasSettingsPages ? (
                <div className="row wrap-row">
                  {hasBle ? (
                    <Button small icon="bluetooth" onClick={() => openSettings("bluetooth")}>
                      {tf("Bluetooth-Einstellungen öffnen")}
                    </Button>
                  ) : null}
                  <Button small icon="wifi" onClick={() => openSettings("wifi")}>
                    {tf("WLAN-Einstellungen öffnen")}
                  </Button>
                </div>
              ) : null}
            </div>
          ) : null}
          {!searching && others > 0 ? (
            <div className="hint">{tf("Andere Bluetooth-Geräte in der Nähe: %1. Ist der Adapter darunter, rechts unter Bluetooth wählen.", others)}</div>
          ) : null}
        </>
      ) : (
        <div className="hint">
          {isIos
            ? ti("Sucht Bluetooth-Adapter und schickt dabei nichts an die Geräte.")
            : tf("Sucht USB- und Bluetooth-Adapter auf einmal und schickt dabei nichts an die Geräte.")}
        </div>
      )}
    </div>
  );
}
