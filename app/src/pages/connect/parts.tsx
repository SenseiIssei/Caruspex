// Small pieces of the connection page: the permission note, a numbered
// step, the checklist of the connection assistant, the mode chips and the
// refresh button.
import { useEffect, useRef, useState, type CSSProperties } from "react";
import { call, type ConnectHelp } from "../../api";
import { Icon, type IconName } from "../../components/Icon";
import { Button, Chip, Note } from "../../components/ui";
import { t, translator } from "../../i18n";
import { navigate } from "../../shell/nav";
import { setProMode } from "../../state/session";
import type { Mode } from "./shared";

// Texts of the Android app.
const ta = translator("caruspex::Android");
// Texts of the iPhone and iPad app.
const ti = translator("caruspex::Iphone");
// Texts that are new in the connection assistant.
const tc = translator("caruspex::ConnectHelp");

// Android 12 and newer: why the system asks for "nearby devices", and after a
// refusal how to allow it. Up to Android 11 the same for the location, which
// only the Bluetooth LE search needs there. Refused for good, Android does not
// ask again: then the button opens the settings of the app.
export function BluetoothPermission({
  location,
  refusals,
  settingsOnly,
  onAllow,
  onSettings,
}: {
  location: boolean;
  refusals: number;
  settingsOnly: boolean;
  onAllow: () => void;
  onSettings: () => void;
}) {
  // On a phone the button that asked is far below: the answer comes into view.
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (refusals > 0) box.current?.scrollIntoView({ block: "center" });
  }, [refusals]);
  return (
    <div className="connect-permission" ref={box}>
      <div className="connect-permission-head">
        <Icon name="bluetooth" size={18} />
        <span>{location ? ta("Standort für Bluetooth LE") : ta("Zugriff auf Geräte in der Nähe")}</span>
      </div>
      <div className="subtle">
        {location
          ? ta(
              "Bis Android 11 findet die Suche Adapter mit Bluetooth LE nur, wenn Caruspex den Standort " +
                "verwenden darf. Caruspex liest ihn nicht und schickt nichts weg. Gekoppelte klassische " +
                "Adapter gehen auch ohne.",
            )
          : ta(
              "Damit Caruspex mit dem Bluetooth-Adapter sprechen kann, fragt Android einmal nach dem " +
                "Zugriff auf Geräte in der Nähe. Caruspex verbindet sich damit nur mit dem Adapter, es " +
                "liest keinen Standort und schickt nichts weg.",
            )}
      </div>
      {settingsOnly ? (
        <div className="hint" role="status">
          {ta(
            "Android fragt nicht noch einmal. In den App-Einstellungen auf Berechtigungen tippen und den " +
              "Zugriff erlauben. Zurück in Caruspex geht es von selbst weiter.",
          )}
        </div>
      ) : refusals > 0 ? (
        <div className="hint" role="status">
          {ta("Der Zugriff ist abgelehnt. Erlauben lässt er sich in den Android-Einstellungen unter Apps, Caruspex, Berechtigungen.")}
        </div>
      ) : null}
      {settingsOnly ? (
        <Button variant="primary" icon="settings" onClick={onSettings}>
          {ta("App-Einstellungen öffnen")}
        </Button>
      ) : (
        <Button variant="primary" icon="shield" onClick={onAllow}>
          {ta("Zugriff erlauben")}
        </Button>
      )}
    </div>
  );
}

// iPhone and iPad: whether this build may use the OBDLink MX+, null until the
// app has answered.
export function useAccessories(): boolean | null {
  const [allowed, setAllowed] = useState<boolean | null>(null);
  useEffect(() => {
    let gone = false;
    void call("app_info").then(
      (info) => gone || setAllowed(info.accessories),
      () => gone || setAllowed(false),
    );
    return () => {
      gone = true;
    };
  }, []);
  return allowed;
}

// iPhone and iPad: said before anybody plugs one in and looks for it. An app
// may only use classic Bluetooth when the maker of the adapter has Apple
// allow that app.
export function ObdlinkMxNote() {
  const allowed = useAccessories();
  if (allowed === null) return null;
  return allowed ? (
    <Note icon="info" title={ti("OBDLink MX+ zum Ausprobieren")}>
      {ti(
        "Den MX+ erst in den Einstellungen unter Bluetooth koppeln, dann hier suchen. Noch nicht mit einem echten MX+ getestet. Der OBDLink LX geht auf iPhone und iPad nicht.",
      )}
    </Note>
  ) : (
    <Note icon="info" tone="var(--warn)" title={ti("OBDLink MX+ und LX gehen hier noch nicht")}>
      {ti(
        "Beide nutzen klassisches Bluetooth. Das lässt Apple nur zu, wenn der Hersteller des Adapters die App dafür anmeldet. Auf iPhone und iPad einen Adapter mit Bluetooth LE oder WLAN nehmen. Den MX+ kann nur die Version aus TestFlight nutzen.",
      )}
    </Note>
  );
}

// One numbered step of the "how to" card, with the gradient circle.
export function Step({ n, icon, title, text }: { n: number; icon: IconName; title: string; text: string }) {
  return (
    <div className="connect-step">
      <div className="connect-step-number">{n}</div>
      <div className="connect-step-texts">
        <div className="connect-step-head">
          <Icon name={icon} size={16} className="muted" />
          <span>{title}</span>
        </div>
        <div className="subtle">{text}</div>
      </div>
    </div>
  );
}

// The connection assistant: the points to check, the likely reason first, then
// what the attempt found out.
const CHECK_LOOK: Record<string, { icon: IconName; tone: string }> = {
  problem: { icon: "x-circle", tone: "var(--bad)" },
  check: { icon: "info", tone: "var(--warn)" },
  fine: { icon: "check-circle", tone: "var(--good)" },
};

// Whether the adapter was there and only the car stayed silent.
export function adapterAnswered(help: ConnectHelp | null): boolean {
  return !!help?.items.some((item) => item.id === "power" && item.state === "fine");
}

// Whether the port only returned what was sent: a KKL cable, no adapter.
export function foundKklCable(help: ConnectHelp | null): boolean {
  return !!help?.items.some((item) => item.id === "kkl");
}

// To the page a KKL cable works on; it comes with pro mode.
export function KklPageButton({ primary }: { primary?: boolean }) {
  return (
    <Button
      variant={primary ? "primary" : "default"}
      icon="cable"
      onClick={() => {
        setProMode(true);
        navigate("scan");
      }}
    >
      {t("caruspex::Usability", "Zur KKL-Seite")}
    </Button>
  );
}

export function ConnectChecklist({ help }: { help: ConnectHelp }) {
  return (
    <div className="connect-help fade-in">
      <div className="connect-help-head">{tc("Das kannst du prüfen")}</div>
      <div className="connect-help-list">
        {help.items.map((item) => {
          const look = CHECK_LOOK[item.state] ?? CHECK_LOOK.check!;
          return (
            <div key={item.id} className={`connect-check ${item.state}`} style={{ "--tone": look.tone } as CSSProperties}>
              <Icon name={look.icon} size={18} className="connect-check-icon" />
              <div className="connect-check-texts">
                <div className="connect-check-title">{item.title}</div>
                {item.text ? <div className="subtle">{item.text}</div> : null}
              </div>
            </div>
          );
        })}
      </div>
      {help.found.length > 0 ? (
        <div className="connect-help-found">
          <div className="connect-help-head">{tc("Was Caruspex herausgefunden hat")}</div>
          <ul>
            {help.found.map((line) => (
              <li key={line} className="selectable">
                {line}
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </div>
  );
}

export function ModeChip({ mode, current, icon, label, onPick }: { mode: Mode; current: Mode; icon: IconName; label: string; onPick: (m: Mode) => void }) {
  return (
    <Chip on={mode === current} onClick={() => onPick(mode)}>
      <Icon name={icon} size={16} />
      {label}
    </Chip>
  );
}

// The square refresh button next to a list.
export function RefreshButton({ title, onClick, disabled }: { title?: string; onClick: () => void; disabled?: boolean }) {
  return <Button icon="refresh" className="connect-refresh" title={title} aria-label={title} onClick={onClick} disabled={disabled} />;
}
