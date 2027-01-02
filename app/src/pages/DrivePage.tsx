// Driving mode: four values in large type for a laptop or tablet on the
// dashboard (speed, engine speed, coolant, battery voltage) and the
// warnings that matter while driving. Nothing to press while the car moves;
// the page says so at the top. It reads the values only while it is on
// screen and stops again when left. In full screen only the values and the
// warnings are left, each as large as its part of the screen allows, also on
// a phone held sideways. For the windscreen the picture is upside down: the
// device lies flat, its top edge towards the glass, and the reflection turns it
// the right way round.
import { useCallback, useEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { Icon, type IconName } from "../components/Icon";
import { Button, Check, EmptyState, Page } from "../components/ui";
import { localeNumber, t, translator } from "../i18n";
import { useBack } from "../lib/back";
import { fillScreen } from "../lib/fullScreen";
import { useBackendEvent, usePageActive } from "../lib/hooks";
import { say, useSpeech } from "../lib/speech";
import { shownUnit, toShown, useUnits } from "../lib/units";
import { perBattery } from "../lib/voltage";
import { WarningTalk, type Spoken } from "../lib/warningTalk";
import { navigate } from "../shell/nav";
import { startLive, stopLive } from "../state/liveRun";
import { useLiveRows } from "../state/liveView";
import { lookBack, useLookBack } from "../state/lookBack";
import { useAllFaults } from "../state/allFaults";
import { applySettings, useSession, useSettings } from "../state/session";
import { saveReadings } from "./measure";
import "./DrivePage.css";

const tu = translator("caruspex::Usability");
const tl = translator("caruspex::LookBack");

export const DRIVE_PIDS = [0x0d, 0x0c, 0x05, 0x42] as const;

// New fault codes in large type; the rest is counted and in the fault list.
const SHOWN = 3;

interface Reading {
  value: number;
  unit: string;
  warn: boolean;
}

// The coolant is too hot from 110 °C, the voltage is off below 12 V or
// above 15 V (a running engine charges with about 13.8 to 14.7 V).
export function driveWarnings(values: Map<number, Reading>, mil: boolean, faults: number, unread = false): { icon: IconName; text: string; tone: string }[] {
  const out: { icon: IconName; text: string; tone: string }[] = [];
  if (mil) out.push({ icon: "engine", text: tu("Motorkontrollleuchte an"), tone: "var(--warn)" });
  if (faults > 0) out.push({ icon: "alert", text: tu("Gespeicherte Fehler: %1", faults), tone: "var(--warn)" });
  const coolant = values.get(0x05);
  if (coolant && coolant.value >= 110) out.push({ icon: "thermometer", text: tu("Motor zu heiß, anhalten und abkühlen lassen"), tone: "var(--bad)" });
  const volts = values.get(0x42);
  if (volts && volts.value > 0 && perBattery(volts.value) < 12) out.push({ icon: "battery", text: tu("Spannung zu niedrig, die Lichtmaschine lädt nicht"), tone: "var(--bad)" });
  if (volts && perBattery(volts.value) > 15) out.push({ icon: "battery", text: tu("Spannung zu hoch, der Regler überlädt"), tone: "var(--bad)" });
  if (unread) out.push({ icon: "alert", text: tu("Neue Fehlercodes lassen sich gerade nicht abfragen, der letzte Stand gilt weiter."), tone: "var(--warn)" });
  const odd = [...values].some(([pid, r]) => r.warn && pid !== 0x05 && pid !== 0x42);
  if (odd) out.push({ icon: "alert", text: tu("Ein Wert liegt außerhalb des üblichen Bereichs"), tone: "var(--warn)" });
  return out;
}

// The ones a driver has to know without looking. A lamp and stored faults
// are on the dashboard anyway, "a value is unusual" helps nobody at the wheel.
export function spokenWarnings(values: Map<number, Reading>, mil: boolean, fresh: readonly { code: string; text: string }[]): Spoken[] {
  const out: Spoken[] = [];
  const coolant = values.get(0x05);
  if (coolant && coolant.value >= 110) out.push({ key: "hot", text: tu("Motor zu heiß, anhalten und abkühlen lassen"), measured: true, repeat: true });
  // With the engine off the battery is alone, that is no fault. Cars without
  // an engine speed (electric ones) always count as running.
  const speed = values.get(0x0c);
  const volts = values.get(0x42);
  if (volts && (!speed || speed.value >= 400)) {
    if (volts.value > 0 && perBattery(volts.value) < 12) out.push({ key: "low", text: tu("Spannung zu niedrig, die Lichtmaschine lädt nicht"), measured: true });
    if (perBattery(volts.value) > 15) out.push({ key: "high", text: tu("Spannung zu hoch, der Regler überlädt"), measured: true });
  }
  if (mil) out.push({ key: "mil", text: tu("Motorkontrollleuchte an") });
  // The code letter by letter, or P0300 becomes "p three hundred".
  for (const f of fresh) out.push({ key: f.code, text: t("caruspex::MainWindow", "Neuer Fehlercode: %1", `${[...f.code].join(" ")}, ${f.text}`) });
  return out;
}

function Big({ caption, reading, decimals, icon }: { caption: string; reading?: Reading; decimals: number; icon: IconName }) {
  useUnits();
  const text = reading ? localeNumber(toShown(reading.value, reading.unit), decimals) : "--";
  const unit = reading ? shownUnit(reading.unit) : "";
  return (
    <div className={`drive-value${reading?.warn ? " warn" : ""}`} role="group" aria-label={`${caption}: ${text} ${unit}`}>
      <div className="drive-caption">
        <Icon name={icon} size={22} />
        <span>{caption}</span>
      </div>
      <div className="drive-number num" aria-hidden>
        {text}
        <span className="drive-unit"><span className="ltr">{unit}</span></span>
      </div>
    </div>
  );
}

// Black does not show in the glass, so there is nothing but the figures. A tap
// anywhere leaves it: no button to be found in a mirrored picture.
function Glass({ values, warning, onLeave }: { values: Map<number, Reading>; warning?: string; onLeave: () => void }) {
  useUnits();
  const small = (pid: number, decimals: number) => {
    const r = values.get(pid);
    return (
      <span className={r?.warn ? "warn" : undefined}>
        {r ? localeNumber(toShown(r.value, r.unit), decimals) : "--"}
        <small><span className="ltr">{r ? shownUnit(r.unit) : ""}</span></small>
      </span>
    );
  };
  const speed = values.get(0x0d);
  return (
    <button type="button" className="drive-glass num" aria-label={tu("Scheibenanzeige beenden")} onClick={onLeave}>
      <span className="drive-glass-speed">
        {speed ? localeNumber(toShown(speed.value, speed.unit), 0) : "--"}
        <small><span className="ltr">{speed ? shownUnit(speed.unit) : ""}</span></small>
      </span>
      <span className="drive-glass-row">
        {small(0x0c, 0)}
        {small(0x05, 0)}
        {small(0x42, 1)}
      </span>
      {warning ? <span className="drive-glass-warning">{warning}</span> : null}
    </button>
  );
}

export default function DrivePage() {
  const active = usePageActive();
  const connected = useSession((s) => s.connected);
  const linkText = useSession((s) => s.linkText);
  const mil = useSession((s) => s.status?.mil ?? false);
  const faults = useAllFaults().filter((f) => f.stored).length;
  const fresh = useSession((s) => s.newFaults);
  const unread = useSession((s) => s.watchUnread);
  const settings = useSettings();
  const lastMinutes = useLookBack();
  // The newest reading of each of the four, while the page is on screen.
  // Without a car none: an old speed would look like the one of now.
  const rows = useLiveRows(DRIVE_PIDS);
  // Sent while the car itself does not tell its voltage.
  const [atSocket, setAtSocket] = useState<number>();
  useBackendEvent("adapter_voltage", ({ volts }) => setAtSocket(volts));
  const values = useMemo(() => {
    const m = new Map<number, Reading>();
    DRIVE_PIDS.forEach((pid, i) => {
      const row = rows[i];
      if (row && !row.text && connected) m.set(pid, { value: row.value, unit: row.unit, warn: row.warn });
    });
    if (connected && atSocket !== undefined && !m.has(0x42)) m.set(0x42, { value: atSocket, unit: "V", warn: false });
    return m;
  }, [rows, connected, atSocket]);

  // Reads the four values while the page is on screen.
  useEffect(() => {
    if (!active || !connected) return;
    void startLive("drive", DRIVE_PIDS);
    return () => void stopLive("drive");
  }, [active, connected]);

  // Stays while a lost connection is looked for again: nobody has a hand free
  // to switch it on a second time.
  const [full, setFull] = useState(false);
  const [glass, setGlass] = useState(false);
  const alone = full || glass;
  const leave = useCallback(() => {
    setFull(false);
    setGlass(false);
  }, []);
  useBack(alone, leave);
  useEffect(() => (alone ? fillScreen(leave) : undefined), [alone, leave]);
  useEffect(() => {
    if (!active) leave();
  }, [active, leave]);

  // Warnings read aloud, while the page is on screen.
  const link = useSession((s) => s.link);
  const speaking = active && settings.speakWarnings;
  const hasVoice = useSpeech(speaking);
  const talk = useRef<WarningTalk | null>(null);
  const wasConnected = useRef(false);
  useEffect(() => {
    if (!speaking) {
      talk.current = null;
      wasConnected.current = false;
      return;
    }
    if (connected) {
      talk.current ??= new WarningTalk();
      for (const text of talk.current.next(spokenWarnings(values, mil, fresh), Date.now())) say(text);
    } else if (wasConnected.current && link === "error") {
      say(linkText);
    }
    wasConnected.current = connected;
  }, [speaking, connected, link, linkText, values, mil, fresh]);

  const warnings = driveWarnings(values, mil, faults, unread && settings.watchFaults);

  if (glass) {
    const newest = fresh[fresh.length - 1];
    const warning = !connected
      ? linkText || t("caruspex::TitleBar", "Nicht verbunden")
      : newest
        ? t("caruspex::MainWindow", "Neuer Fehlercode: %1", newest.code)
        : (warnings.find((w) => w.tone === "var(--bad)") ?? warnings[0])?.text;
    return <Glass values={values} warning={warning} onLeave={leave} />;
  }

  return (
    <Page className={full ? "drive-page drive-full" : "drive-page"} wide>
      <div className="drive-top">
        <div className="drive-safety" role="note">
          <Icon name="alert" size={22} />
          <span>
            {tu(
              "Nicht während der Fahrt bedienen. Das Gerät sicher befestigen, so dass es nichts verdeckt; den Blick auf der Straße lassen. Bedienen darf nur der Beifahrer oder wer steht.",
            )}
          </span>
        </div>
        {connected && !full ? (
          <div className="drive-enter">
            <Button icon="maximise" onClick={() => setFull(true)}>
              {tu("Vollbild")}
            </Button>
            <Button icon="car" onClick={() => setGlass(true)}>
              {tu("Scheibenanzeige")}
            </Button>
          </div>
        ) : null}
      </div>

      {!connected && !full ? (
        <EmptyState icon="steering" title={tu("Fahrmodus")} text={tu("Erst verbinden, dann zeigt der Fahrmodus Tempo, Drehzahl, Temperatur und Spannung in großer Schrift.")}>
          <Button variant="primary" icon="plug" onClick={() => navigate("connect")}>
            {t("caruspex::MainWindow", "Verbinden")}
          </Button>
        </EmptyState>
      ) : (
        <>
          {/* Above the values, so it is on screen without scrolling. */}
          <div className="drive-warnings" role="alert">
            {fresh.slice(-SHOWN).reverse().map((f) => (
              <div key={f.code} className="drive-warning fresh" style={{ "--tone": "var(--bad)" } as CSSProperties}>
                <Icon name="alert" size={34} />
                <span>{t("caruspex::MainWindow", "Neuer Fehlercode: %1", `${f.code}, ${f.text}`)}</span>
              </div>
            ))}
            {fresh.length > SHOWN && <div className="drive-more num">+{fresh.length - SHOWN}</div>}
          </div>
          <div className="drive-grid">
            <Big caption={tu("Geschwindigkeit")} icon="gauge" reading={values.get(0x0d)} decimals={0} />
            <Big caption={tu("Drehzahl")} icon="activity" reading={values.get(0x0c)} decimals={0} />
            <Big caption={tu("Kühlmittel")} icon="thermometer" reading={values.get(0x05)} decimals={0} />
            <Big caption={tu("Bordspannung")} icon="battery" reading={values.get(0x42)} decimals={1} />
            {full ? (
              <button type="button" className="drive-leave" title={tu("Vollbild beenden")} aria-label={tu("Vollbild beenden")} onClick={leave}>
                <Icon name="x" size={28} />
              </button>
            ) : null}
          </div>
          <div className="drive-warnings" aria-live="polite">
            {!connected ? (
              <div className="drive-warning" style={{ "--tone": "var(--bad)" } as CSSProperties}>
                <Icon name="unplug" size={26} />
                <span>{linkText || t("caruspex::TitleBar", "Nicht verbunden")}</span>
              </div>
            ) : warnings.length === 0 && fresh.length === 0 ? (
              <div className="drive-warning ok" style={{ "--tone": "var(--good)" } as CSSProperties}>
                <Icon name="check-circle" size={26} />
                <span>{tu("Keine Warnung")}</span>
              </div>
            ) : (
              warnings.map((w, i) => (
                <div key={i} className="drive-warning" style={{ "--tone": w.tone } as CSSProperties}>
                  <Icon name={w.icon} size={26} />
                  <span>{w.text}</span>
                </div>
              ))
            )}
          </div>
          <Check checked={settings.watchFaults} onChange={(watchFaults) => void applySettings({ ...settings, watchFaults })}>
            {t("caruspex::SettingsPage", "Während der Messung auf neue Fehlercodes achten")}
          </Check>
          <Check
            checked={settings.speakWarnings}
            onChange={(speakWarnings) => {
              void applySettings({ ...settings, speakWarnings });
              // Lets one hear at once whether it works and how loud it is.
              if (speakWarnings) say(tu("Warnungen vorlesen"));
            }}
          >
            {tu("Warnungen vorlesen")}
          </Check>
          {full ? null : (
            <div className="hint">
              {tu("Scheibenanzeige: das Gerät flach auf das Armaturenbrett legen, die Oberkante zur Scheibe. Das Bild ist gespiegelt und steht in der Scheibe richtig herum. Tippen beendet sie.")}
            </div>
          )}
          {speaking && hasVoice === false ? (
            <div className="hint">{tu("Auf diesem Gerät ist keine Stimme für diese Sprache installiert, die ohne Internet auskommt.")}</div>
          ) : null}
        </>
      )}

      {/* Also without a car: the drive is over when the ignition is off. */}
      {lastMinutes && !full ? (
        <div className="drive-back">
          <Button icon="download" onClick={() => void saveReadings(lookBack.last())}>
            {tl("Letzte Minuten speichern")}
          </Button>
          <span className="hint">
            {tl("Hat das Auto gerade geruckelt? Caruspex merkt sich bei jeder Messung die letzten Minuten, höchstens zehn. Halte an und speichere sie, bevor du neu verbindest.")}
          </span>
        </div>
      ) : null}
    </Page>
  );
}
