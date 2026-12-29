// Statistics (StatsPage.cpp): minimum, mean and maximum per quantity of the
// running measurement, plus derived figures such as the fuel used and the
// distance. On top of the Qt page each row carries a small trend line, and
// a click on a row shows how its values are spread.
import { useEffect, useRef, useState } from "react";
import { call } from "../api";
import type { LiveRow } from "../api";
import { Histogram, RangeBar, Sparkline } from "../components/charts/Mini";
import { toast } from "../components/Toast";
import type { IconName } from "../components/Icon";
import { StatTile } from "../components/Tiles";
import { Button, Card, EmptyState, Page, PageHeader, cx } from "../components/ui";
import { leftToRight, localeNumber, t, translator } from "../i18n";
import { useBackendEvent, usePageActive } from "../lib/hooks";
import { ReadingTime } from "../lib/readingTime";
import { demoClockOn } from "../lib/demoClockFlag";
import { consumptionText, distance, quantity, shownUnit, toShown, useUnits } from "../lib/units";
import { useSession } from "../state/session";
import { useEngineSetup } from "../state/tripSetup";
import { qtFilters, stamp } from "./measure";
import { navigate } from "../shell/nav";
import { Totals } from "./stats/totals";
import "./StatsPage.css";

const tr = translator("caruspex::StatsPage");

// Values kept per quantity for the trend line and the spread.
const KEEP = 600;

interface Series {
  pid: number;
  name: string;
  unit: string;
  minimum: number;
  maximum: number;
  sum: number;
  last: number;
  count: number;
  displayMin: number;
  displayMax: number;
  recent: number[];
}

function formatDuration(milliseconds: number): string {
  const seconds = Math.floor(milliseconds / 1000);
  return `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}

export default function StatsPage() {
  const connected = useSession((s) => s.connected);
  // The fuel of the connected car.
  const { fuel } = useEngineSetup();
  const active = usePageActive();
  useUnits();
  const series = useRef(new Map<number, Series>());
  const clockStart = useRef<number | null>(null);
  // The mapped time of the newest reading, for the duration with the demo clock.
  const newestTaken = useRef<number | null>(null);
  const readingTime = useRef(new ReadingTime()).current;
  // Null until the first reading and after a reset.
  const totals = useRef<Totals | null>(null);
  const dirty = useRef(false);
  const [, setVersion] = useState(0);
  const [selected, setSelected] = useState<number | null>(null);

  const reset = () => {
    series.current.clear();
    clockStart.current = null;
    newestTaken.current = null;
    totals.current = null;
    setSelected(null);
    setVersion((v) => v + 1);
  };

  useEffect(() => {
    if (!connected) reset();
  }, [connected]);

  useBackendEvent("live_values", ({ rows }) => {
    const takenAt = readingTime.of(rows, undefined, demoClockOn());
    for (const row of rows) {
      addReading(row, takenAt(row));
      if (!row.text) newestTaken.current = takenAt(row);
    }
  });

  function addReading(row: LiveRow, takenAt: number): void {
    if (row.text) return; // status values cannot be averaged
    if (clockStart.current === null) clockStart.current = takenAt;

    let s = series.current.get(row.pid);
    if (!s) {
      s = {
        pid: row.pid,
        name: row.name,
        unit: row.unit,
        minimum: row.value,
        maximum: row.value,
        sum: 0,
        last: row.value,
        count: 0,
        displayMin: row.displayMin,
        displayMax: row.displayMax,
        recent: [],
      };
      series.current.set(row.pid, s);
    }
    s.minimum = Math.min(s.minimum, row.value);
    s.maximum = Math.max(s.maximum, row.value);
    s.sum += row.value;
    s.last = row.value;
    s.count++;
    s.recent.push(row.value);
    if (s.recent.length > KEEP) s.recent.splice(0, s.recent.length - KEEP);

    (totals.current ??= new Totals()).add(row.pid, row.value, takenAt - clockStart.current);
    dirty.current = true;
  }

  // The figures follow a few times a second while the page is on screen.
  useEffect(() => {
    if (!active) return;
    setVersion((v) => v + 1);
    const id = setInterval(() => {
      if (!dirty.current) return;
      dirty.current = false;
      setVersion((v) => v + 1);
    }, 250);
    return () => clearInterval(id);
  }, [active]);

  const list = [...series.current.values()];
  // With the demo clock the duration follows the readings, whose stamps come
  // from run time, not the real time of the page.
  const elapsed =
    clockStart.current === null
      ? 0
      : demoClockOn() && newestTaken.current !== null
        ? newestTaken.current - clockStart.current
        : performance.now() - clockStart.current;
  const distanceKm = totals.current?.distanceKm ?? 0;
  let samples = 0;
  for (const s of list) samples += s.count;
  const rpm = series.current.get(0x0c);
  const speed = series.current.get(0x0d);
  let consumption = "--";
  const fuelLitres = totals.current?.litres(fuel) ?? 0;
  if (fuelLitres > 0) {
    if (distanceKm > 0.1) {
      consumption = consumptionText((fuelLitres / distanceKm) * 100);
    } else {
      // When stationary there is no distance, so the flow rate is what matters.
      const hours = elapsed / 3600000;
      consumption = hours > 0 ? quantity(fuelLitres / hours, "l/h", 2) : "--";
    }
  }
  const empty = list.length === 0;
  const cards: [IconName, string, string][] = [
    ["clock", tr("Messdauer"), empty ? "--" : formatDuration(elapsed)],
    ["activity", tr("Messpunkte"), empty ? "--" : String(samples)],
    ["gauge", tr("Höchste Drehzahl"), rpm ? localeNumber(rpm.maximum) : "--"],
    ["zap", tr("Höchste Geschwindigkeit"), speed ? quantity(speed.maximum, "km/h") : "--"],
    ["fuel", tr("Verbrauch geschätzt"), consumption],
    ["route", tr("Strecke seit Start"), distanceKm > 0 ? distance(distanceKm, 2) : "--"],
  ];

  const exportCsv = async () => {
    if (series.current.size === 0) return;
    const lines = [tr("Messwert;Kleinster;Mittel;Größter;Aktuell;Einheit;Messpunkte")];
    for (const s of series.current.values()) {
      lines.push(
        `${s.name};${s.minimum.toFixed(3)};${(s.sum / s.count).toFixed(3)};${s.maximum.toFixed(3)};${s.last.toFixed(3)};${s.unit};${s.count}`,
      );
    }
    try {
      await call("save_text_file", {
        title: tr("Speichern"),
        suggestedName: tr("statistik_%1.csv", stamp()),
        filters: qtFilters(tr("CSV (*.csv)")),
        content: `${lines.join("\n")}\n`,
      });
    } catch {
      toast(`${tr("Fehler")}: ${tr("Datei lässt sich nicht schreiben.")}`, "error", 6000);
    }
  };

  const chosen = selected !== null ? series.current.get(selected) : undefined;
  const fmt = (v: number) => localeNumber(chosen ? toShown(v, chosen.unit, chosen.name) : v, 2);

  return (
    <Page className="stats-page">
      <PageHeader eyebrow={tr("Messen")} title={tr("Statistik")} />

      <div className="row wrap-row">
        <Button icon="refresh" onClick={reset}>
          {tr("Zurücksetzen")}
        </Button>
        <Button icon="download" disabled={empty} onClick={() => void exportCsv()}>
          {tr("Als CSV speichern")}
        </Button>
      </div>

      <div className="stats-cards">
        {cards.map(([icon, caption, value]) => (
          <StatTile key={caption} icon={icon} caption={caption} value={value} />
        ))}
      </div>

      {empty ? (
        <EmptyState card icon="chart" title={tr("Noch keine Messwerte")} text={tr("Eine Messung auf der Seite Live-Werte füllt diese Statistik.")}>
          <Button icon="activity" onClick={() => navigate("live")}>
            {t("caruspex::MainWindow", "Live-Werte")}
          </Button>
        </EmptyState>
      ) : (
        <div className="table-wrap stats-table">
          <table className="table">
            <thead>
              <tr>
                <th>{tr("Messwert")}</th>
                <th className="stats-trend-head" aria-hidden />
                <th className="num">{tr("Kleinster")}</th>
                <th className="num">{tr("Mittel")}</th>
                <th className="num">{tr("Größter")}</th>
                <th className="num">{tr("Aktuell")}</th>
                <th>{tr("Einheit")}</th>
              </tr>
            </thead>
            <tbody>
              {list.map((s, i) => {
                const mean = s.sum / s.count;
                const fmt = (v: number) => localeNumber(toShown(v, s.unit, s.name), 2);
                const low = s.displayMax > s.displayMin ? Math.min(s.displayMin, s.minimum) : s.minimum;
                const high = s.displayMax > s.displayMin ? Math.max(s.displayMax, s.maximum) : s.maximum;
                return (
                  <tr
                    key={s.pid}
                    className={cx("fade-in", "stats-row", selected === s.pid && "selected")}
                    onClick={() => setSelected(selected === s.pid ? null : s.pid)}
                  >
                    <td>{s.name}</td>
                    <td className="stats-trend">
                      <Sparkline values={s.recent.slice(-80)} width={110} height={22} colour={`var(--series-${(i % 8) + 1})`} />
                      <RangeBar low={low} high={high} min={s.minimum} max={s.maximum} mean={mean} current={s.last} width={110} height={10} />
                    </td>
                    <td className="num">{fmt(s.minimum)}</td>
                    <td className="num">{fmt(mean)}</td>
                    <td className="num">{fmt(s.maximum)}</td>
                    <td className="num strong">{fmt(s.last)}</td>
                    <td className="muted"><span className="ltr">{shownUnit(s.unit, s.name)}</span></td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      {chosen ? (
        <Card
          className="fade-in"
          title={`${chosen.name}${chosen.unit ? ` (${leftToRight(shownUnit(chosen.unit, chosen.name))})` : ""}`}
          icon="chart"
          actions={<Button variant="ghost" small icon="x" title={t("caruspex::TitleBar", "Schließen")} onClick={() => setSelected(null)} />}
        >
          <Histogram
            label={chosen.name}
            values={chosen.recent}
            height={150}
            format={fmt}
            markers={[
              { value: chosen.minimum, label: tr("Kleinster"), colour: "var(--info)" },
              { value: chosen.sum / chosen.count, label: tr("Mittel"), colour: "var(--text-muted)" },
              { value: chosen.maximum, label: tr("Größter"), colour: "var(--warn)" },
            ]}
          />
        </Card>
      ) : null}

      <div className="hint">
        {fuel === 2
            ? tr(
                "Der Verbrauch wird aus der Luftmasse gerechnet (Luftverhältnis 14,5 zu 1, Dichte 832 Gramm je Liter, für Diesel). Die Strecke ergibt sich aus dem Geschwindigkeitssignal. Beides sind Schätzungen aus den Messwerten, keine Werte vom Bordcomputer.",
              )
            : tr(
                "Der Verbrauch wird aus der Luftmasse gerechnet (Luftverhältnis 14,7 zu 1, Dichte 745 Gramm je Liter) und gilt so nur für Benziner. Die Strecke ergibt sich aus dem Geschwindigkeitssignal. Beides sind Schätzungen aus den Messwerten, keine Werte vom Bordcomputer.",
              )
        }
      </div>
    </Page>
  );
}
