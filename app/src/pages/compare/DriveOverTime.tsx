// One saved drive over time: the chart of the live values, standing still,
// and below it the smallest, mean and largest reading of every value. A
// click on one of them shows that moment. The backend thins the drive and
// reads the file again for every part, so zooming in brings back the detail.
import { useEffect, useRef, useState } from "react";
import { call } from "../../api";
import type { DriveTrace, DriveView } from "../../api";
import { SeriesStore, TimeSeriesChart } from "../../components/charts/TimeSeriesChart";
import { Button, Card, Note, Spinner } from "../../components/ui";
import { localeNumber, translator } from "../../i18n";
import { quantity, toShown, useUnits } from "../../lib/units";
import { around, clock, moved, scaled, SHORTEST, type Part } from "./part";

const tr = translator("caruspex::ComparePage");

// Drawn at first, as far as the drive has them: engine and road speed,
// coolant, load.
const FIRST = [0x0c, 0x0d, 0x05, 0x04];

function firstDrawn(values: readonly DriveTrace[]): Set<number> {
  const known = FIRST.filter((key) => values.some((v) => v.key === key));
  return new Set(known.length > 0 ? known : values.slice(0, 4).map((v) => v.key));
}

function decimals(v: DriveTrace): number {
  const top = Math.max(Math.abs(toShown(v.low, v.unit, v.name)), Math.abs(toShown(v.high, v.unit, v.name)));
  return top >= 100 ? 0 : top >= 10 ? 1 : 2;
}

export function DriveOverTime({ file }: { file: string }) {
  useUnits();
  const store = useRef<SeriesStore | null>(null);
  store.current ??= new SeriesStore();
  const chart = store.current;
  const [part, setPart] = useState<Part | null>(null);
  const [view, setView] = useState<DriveView | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(true);

  useEffect(() => {
    let gone = false;
    setBusy(true);
    call("view_drive", { file, from: part?.from ?? null, to: part?.to ?? null })
      .then((next) => {
        if (gone) return;
        // What the user switched on or off stays that way.
        const before = chart.legendSnapshot();
        const drawn = before.length > 0 ? new Set(before.filter((e) => !e.hidden).map((e) => e.key)) : firstDrawn(next.values);
        chart.showPart(next.from, next.to, next.values, drawn);
        setView(next);
        setError("");
      })
      .catch((e: unknown) => {
        if (!gone) setError(String(e));
      })
      .finally(() => {
        if (!gone) setBusy(false);
      });
    return () => {
      gone = true;
    };
  }, [chart, file, part]);

  if (error)
    return (
      <Note tone="var(--bad)" icon="alert">
        {error}
      </Note>
    );
  if (!view) return <Spinner />;
  if (view.values.length === 0 && !part)
    return (
      <Note tone="var(--warn)" icon="info">
        {tr("In dieser Datei stehen keine Messwerte, die Caruspex zeichnen kann.")}
      </Note>
    );

  const now: Part = { from: view.from, to: view.to };
  const whole = now.from <= 0 && now.to >= view.seconds;
  const moment = (v: DriveTrace, value: number, at: number) => (
    <button type="button" className="drive-moment" title={tr("Diese Stelle zeigen")} onClick={() => setPart(around(now, at, view.seconds))}>
      {quantity(value, v.unit, decimals(v), v.name)}
      <span className="subtle ltr">{clock(at)}</span>
    </button>
  );

  return (
    <Card>
      <div className="drive-tools">
        <span className="subtle">
          {whole
            ? tr("%1 min, %2 Messrunden", localeNumber(view.seconds / 60, 1), localeNumber(view.rounds, 0))
            : tr("%1 bis %2 von %3", clock(now.from), clock(now.to), clock(view.seconds))}
        </span>
        <span className="row">
          {busy ? <Spinner /> : null}
          <Button small disabled={now.from <= 0} onClick={() => setPart(moved(now, -1, view.seconds))}>
            {tr("Früher")}
          </Button>
          <Button small disabled={now.to >= view.seconds} onClick={() => setPart(moved(now, 1, view.seconds))}>
            {tr("Später")}
          </Button>
          <Button small disabled={now.to - now.from <= SHORTEST} onClick={() => setPart(scaled(now, 0.5, view.seconds))}>
            {tr("Näher heran")}
          </Button>
          <Button small disabled={whole} onClick={() => setPart(null)}>
            {tr("Ganze Fahrt")}
          </Button>
        </span>
      </div>
      <TimeSeriesChart store={chart} xTitle={tr("Zeit seit Beginn")} yTitle={tr("% Bereich")} formatTime={clock} />
      <p className="subtle">{tr("Ein Klick auf einen Namen blendet die Linie ein oder aus. Ein Klick auf einen Wert in der Tabelle zeigt die Stelle, an der er gemessen wurde.")}</p>
      <div className="table-wrap">
        <table className="table drive-table">
          <thead>
            <tr>
              <th>{tr("Messwert")}</th>
              <th>{tr("Kleinster")}</th>
              <th>{tr("Mittel")}</th>
              <th>{tr("Größter")}</th>
            </tr>
          </thead>
          <tbody>
            {view.values.map((v) => (
              <tr key={v.key}>
                <td>{v.name}</td>
                <td>{moment(v, v.low, v.lowAt)}</td>
                <td>{quantity(v.mean, v.unit, decimals(v), v.name)}</td>
                <td>{moment(v, v.high, v.highAt)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {view.unnamed > 0 ? <p className="subtle">{tr("Dazu enthält die Datei %1 eigene Werte oder Herstellerwerte. Die zeigt diese Ansicht noch nicht.", view.unnamed)}</p> : null}
    </Card>
  );
}
