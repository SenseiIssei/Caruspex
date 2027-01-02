// The live gauges of the start page, with the menu to choose them.
import { useEffect, useRef, useState, type CSSProperties } from "react";
import { call } from "../../api";
import type { PidInfo } from "../../api";
import { Gauge } from "../../components/Gauge";
import { KklSource } from "../../components/KklSource";
import { Icon } from "../../components/Icon";
import { Button, Card } from "../../components/ui";
import { translator } from "../../i18n";
import { useAppEvent, useBackendEvent } from "../../lib/hooks";
import { shownRange, shownUnit, toShown, useUnits } from "../../lib/units";
import { batteriesInRow } from "../../lib/voltage";
import { navigate } from "../../shell/nav";
import { changeLive, startLive, stopLive, useLiveRun } from "../../state/liveRun";
import { useOverKkl } from "../../state/kLine";
import { useLiveRow } from "../../state/liveView";
import { useSession } from "../../state/session";

const tr = translator("caruspex::DashboardPage");

// What can be put on a gauge, in menu order. Names, units and ranges come
// from the PID table, so they follow the language and the standard.
const GAUGE_CHOICES = [0x0c, 0x0d, 0x05, 0x04, 0x11, 0x42, 0x0f, 0x10, 0x0b, 0x2f, 0x5c, 0x5e, 0x0e, 0x06, 0x07, 0x3c, 0x46, 0x49, 0x70, 0xa4];
const DEFAULT_GAUGES = [0x0c, 0x0d, 0x05, 0x04, 0x11, 0x42];
// The QSettings key of the Qt version.
const GAUGE_KEY = "start/anzeigen";

function loadGauges(): number[] {
  try {
    const stored = JSON.parse(localStorage.getItem(GAUGE_KEY) ?? "null") as unknown;
    if (Array.isArray(stored)) {
      const pids = stored.map((p) => Number(p)).filter((p) => Number.isInteger(p) && p > 0);
      if (pids.length > 0) return pids;
    }
  } catch {
    // No stored choice: the defaults.
  }
  return DEFAULT_GAUGES;
}

function saveGauges(pids: number[]): void {
  try {
    localStorage.setItem(GAUGE_KEY, JSON.stringify(pids.map(String)));
  } catch {
    // Not remembered; the choice still applies for this run.
  }
}

// Every value, except over a KKL cable once it is known what it reads.
export function readableGauges(overKkl: boolean, sources: Readonly<Record<number, unknown>>): (pid: number) => boolean {
  const all = !overKkl || Object.keys(sources).length === 0;
  return (pid) => all || pid in sources;
}

// The chosen gauges the connection has a value for. When it has none for any of
// them, the usual ones it can fill, so that the card is never empty.
export function shownGauges(chosen: number[], readable: (pid: number) => boolean): number[] {
  const shown = chosen.filter(readable);
  return shown.length > 0 ? shown : DEFAULT_GAUGES.filter(readable);
}

export function GaugeCard({ connected }: { connected: boolean }) {
  const [table, setTable] = useState<Map<number, PidInfo>>(new Map());
  const [pids, setPids] = useState<number[]>(loadGauges);
  const running = useLiveRun("gauges");
  const [menuOpen, setMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let cancelled = false;
    void call("pid_table")
      .then((rows) => {
        if (!cancelled) setTable(new Map(rows.map((r) => [r.key, r])));
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, []);

  // Only values the table knows; the defaults if none of the stored ones are.
  const chosenPids = (() => {
    if (table.size === 0) return pids;
    const known = pids.filter((p) => table.has(p));
    return known.length > 0 ? known : DEFAULT_GAUGES;
  })();
  // A KKL cable reads a few values only, and a gauge for another one would
  // stay empty. The stored choice keeps it for the next connection.
  const overKkl = useOverKkl();
  const sources = useSession((s) => s.kklSources);
  const readable = readableGauges(overKkl, sources);
  const shownPids = shownGauges(chosenPids, readable);

  useBackendEvent("closed", () => {
    setMenuOpen(false);
  });

  const toggle = () => {
    if (running) void stopLive("gauges");
    else void startLive("gauges", shownPids);
  };
  const toggleRef = useRef(toggle);
  toggleRef.current = toggle;
  const runningRef = useRef(running);
  runningRef.current = running;

  // --page start-live: open the start page and start the gauges as if the
  // button was pressed.
  useAppEvent<string>("dev:page", (name) => {
    if (name !== "start-live") return;
    navigate("start");
    if (connected && !runningRef.current) toggleRef.current();
  });

  useEffect(() => {
    if (!menuOpen) return;
    const away = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) setMenuOpen(false);
    };
    const key = (e: globalThis.KeyboardEvent) => e.key === "Escape" && setMenuOpen(false);
    window.addEventListener("mousedown", away);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("mousedown", away);
      window.removeEventListener("keydown", key);
    };
  }, [menuOpen]);

  const pick = (pid: number) => {
    let next = chosenPids;
    if (!chosenPids.includes(pid)) next = [...chosenPids, pid];
    else if (shownPids.length > 1) next = chosenPids.filter((p) => p !== pid);
    else return;
    setPids(next);
    saveGauges(next);
    void changeLive("gauges", shownGauges(next, readable));
  };

  const perRow = shownPids.length > 6 ? 4 : Math.max(1, shownPids.length);

  return (
    <Card className="dash-gauges">
      <div className="dash-gauges-head">
        <h2 className="section-title grow">{tr("Live")}</h2>
        <Button variant="ghost" small icon={running ? "pause" : "play"} disabled={!connected} onClick={toggle}>
          {running ? tr("Live anhalten") : tr("Live starten")}
        </Button>
        <div className="dash-menu-anchor" ref={menuRef}>
          <Button variant="ghost" small icon="sliders" aria-expanded={menuOpen} onClick={() => setMenuOpen((v) => !v)}>
            {tr("Anzeigen wählen")}
          </Button>
          {menuOpen ? (
            <div className="dash-menu fade-in" role="menu">
              {GAUGE_CHOICES.map((pid) => {
                const spec = table.get(pid);
                if (!spec || !readable(pid)) return null;
                const checked = shownPids.includes(pid);
                // At most eight, so the gauges stay readable.
                const enabled = checked || shownPids.length < 8;
                return (
                  <button
                    key={pid}
                    type="button"
                    role="menuitemcheckbox"
                    aria-checked={checked}
                    disabled={!enabled}
                    className={`dash-menu-item${checked ? " on" : ""}`}
                    onClick={() => {
                      pick(pid);
                      setMenuOpen(false);
                    }}
                  >
                    <span className="dash-menu-check">{checked ? <Icon name="check" size={14} /> : null}</span>
                    <span>{spec.name}</span>
                  </button>
                );
              })}
            </div>
          ) : null}
        </div>
      </div>
      <div className="dash-gauge-grid" style={{ "--per-row": perRow } as CSSProperties}>
        {shownPids.map((pid) => {
          const spec = table.get(pid);
          return spec ? <LiveGauge key={pid} spec={spec} /> : null;
        })}
      </div>
    </Card>
  );
}

// One gauge that follows its own value (cleared with the connection).
function LiveGauge({ spec }: { spec: PidInfo }) {
  useUnits();
  const row = useLiveRow(spec.key);
  // A row with text has no number, such as the blank marker of a value that
  // is not there any more; its 0 is never shown.
  const value = row && !row.text ? row.value : undefined;
  const times = spec.key === 0x42 ? batteriesInRow(value ?? 0) : 1;
  const shown = (v: number) => toShown(v, spec.unit, spec.name);

  let [low, high] = shownRange(spec.displayMin * times, spec.displayMax * times, spec.unit, spec.name);
  if (high <= low) {
    low = 0;
    high = 100;
  }
  const decimals = high - low <= 20 ? 1 : 0;
  const warn = spec.warnLow !== 0 || spec.warnHigh !== 0;
  return (
    <div className="dash-gauge">
      <Gauge
        title={spec.name}
        unit={shownUnit(spec.unit, spec.name)}
        min={low}
        max={high}
        value={value === undefined ? null : shown(value)}
        decimals={decimals}
        warnFrom={warn ? shown(spec.warnLow * times) : undefined}
        warnTo={warn ? shown(spec.warnHigh * times) : undefined}
        size={170}
      />
      <KklSource pid={spec.key} />
    </div>
  );
}
