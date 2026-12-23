// "Find adapters": one button that looks for all of them at once, below the
// steps. The answer is one list of USB, paired and Bluetooth adapters, with
// the Wi-Fi adapter as an entry; a click on a row connects. Searching only
// lists what is there, nothing is sent to any device. The card next to it
// keeps every single way for those who know theirs.
import { useEffect, useRef, useState } from "react";
import type { SerialPortInfo } from "../../api";
import { Icon, type IconName } from "../../components/Icon";
import { Button, Spinner } from "../../components/ui";
import { translator } from "../../i18n";
import { isIos } from "../../lib/platform";
import type { AdapterChoice } from "./useAdapterChoice";
import { androidAsksForPin, type Bluetooth } from "./useBluetooth";
import type { BleChoice, ConnectOverride, Mode, StartConnect } from "./shared";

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

// What a search offers: ports with an adapter's chip, Bluetooth devices
// recognised as an adapter, and always the Wi-Fi adapter last, which no
// search can see. Everything else stays in the choice next to the list.
export function foundRows(ports: SerialPortInfo[], devices: BleChoice[], address: string): FoundRow[] {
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
      about: [tf("Bluetooth"), d.rssi && `${d.rssi} dBm`, d.unpaired && androidAsksForPin()].filter(Boolean).join(" · "),
      choice: { mode: "ble", bleId: d.id },
    });
  }
  rows.push({
    key: "wifi",
    icon: "wifi",
    name: tf("WLAN-Adapter"),
    about: tf("%1, vorher mit seinem WLAN verbinden", address),
    choice: { mode: "wifi" },
  });
  return rows;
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
  const [searched, setSearched] = useState(false);
  const [listing, setListing] = useState(false);
  const { ports, hasBle, address } = adapter;
  const { ble, bleScanning } = bt;
  const searching = listing || bleScanning;

  const search = () => {
    setSearched(true);
    if (!isIos) {
      setListing(true);
      void adapter.refreshPorts().finally(() => setListing(false));
    }
    if (hasBle && !bleScanning) bt.scanBle();
  };

  // The list grows below the steps; in a low window it comes into view.
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (searched && !searching) box.current?.scrollIntoView({ block: "nearest" });
  }, [searched, searching]);

  const rows = foundRows(ports, ble.items, address);
  const found = rows.length - 1;
  const others = ble.items.filter((i) => i.id && !i.adapter).length;

  // The choice next to the list shows what was clicked here.
  const connect = ({ choice }: FoundRow) => {
    adapter.setMode(choice.mode);
    if (choice.port) adapter.setPort(choice.port);
    if (choice.bleId) bt.setBle((b) => ({ ...b, selected: choice.bleId! }));
    startConnect(choice);
  };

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
            ) : isIos ? (
              ti("Kein Bluetooth-Adapter gefunden. Steckt er, und ist die Zündung an?")
            ) : (
              tf("Kein USB- oder Bluetooth-Adapter gefunden. Steckt er, und ist die Zündung an?")
            )}
          </div>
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
