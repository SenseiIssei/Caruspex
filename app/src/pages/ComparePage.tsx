// One saved drive over time, or two next to each other, lined up by engine speed, road speed
// or load: before and after a repair, or a car that drives differently than
// it used to. The backend reads both files line by line and hands over a few
// means per value, so the page stays small however long the drives were.
import { useRef, useState } from "react";
import { call } from "../api";
import type { DriveAxis, DriveComparison, DriveFile, DriveValue } from "../api";
import { Button, Card, EmptyState, Note, Page, PageHeader, Pill, Segmented, Spinner } from "../components/ui";
import { localeNumber, translator } from "../i18n";
import { shownUnit, toShown, useUnits } from "../lib/units";
import { DriveOverTime } from "./compare/DriveOverTime";
import { qtFilters } from "./measure";
import "./ComparePage.css";

const tr = translator("caruspex::ComparePage");

type Side = "a" | "b";
const WIDTH = 340;
const HEIGHT = 130;
const LEFT = 42;
const BOTTOM = 18;

const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path;

// Enough digits to see the difference, not more.
function digitsFor(values: number[]): number {
  const top = Math.max(...values.map(Math.abs));
  return top >= 100 ? 0 : top >= 10 ? 1 : 2;
}

// The curve is drawn from the numbers in the file, only its labels are converted.
function Lines({ value, axis, unit }: { value: DriveValue; axis: DriveAxis; unit: string }) {
  const { points } = value;
  const seen = points.flatMap((p) => [p.a, p.b]).filter((v): v is number => v !== null);
  const spare = Math.max(0, (value.leastSpan || 1) - (Math.max(...seen) - Math.min(...seen))) / 2;
  const low = Math.min(...seen) - spare;
  const high = Math.max(...seen) + spare;
  const first = points[0]!.at;
  const last = points[points.length - 1]!.at;
  const x = (at: number) => (last === first ? (LEFT + WIDTH) / 2 : LEFT + 6 + ((at - first) / (last - first)) * (WIDTH - LEFT - 14));
  const y = (v: number) => 8 + (1 - (v - low) / (high - low)) * (HEIGHT - BOTTOM - 16);
  const shown = (v: number) => toShown(v, value.unit, value.name);
  const along = (v: number) => localeNumber(axis === "speed" ? toShown(v, "km/h") : v, 0);
  const digits = digitsFor([shown(low), shown(high)]);
  // A gap stays a gap: the line starts anew after it.
  const line = (side: Side) => {
    let d = "";
    let open = false;
    for (const p of points) {
      const v = p[side];
      if (v !== null) d += `${open ? "L" : "M"}${x(p.at).toFixed(1)} ${y(v).toFixed(1)}`;
      open = v !== null;
    }
    return d;
  };
  return (
    <svg className="compare-chart" viewBox={`0 0 ${WIDTH} ${HEIGHT}`} aria-hidden>
      {[low, high].map((v) => (
        <g key={v}>
          <line className="grid" x1={LEFT} x2={WIDTH} y1={y(v)} y2={y(v)} />
          <text x={LEFT - 6} y={y(v) + 4} textAnchor="end">
            {localeNumber(shown(v), digits)}
          </text>
        </g>
      ))}
      <text x={x(first)} y={HEIGHT - 4}>
        {along(first)}
      </text>
      {last > first ? (
        <text x={WIDTH - 2} y={HEIGHT - 4} textAnchor="end">
          {`${along(last)} ${unit}`}
        </text>
      ) : null}
      {(["a", "b"] as const).map((side) => (
        <g key={side} className={`compare-${side}`}>
          <path d={line(side)} />
          {points.map((p) => (p[side] === null ? null : <circle key={p.at} cx={x(p.at)} cy={y(p[side])} r={2.4} />))}
        </g>
      ))}
    </svg>
  );
}

function ValueCard({ value, axis, unit }: { value: DriveValue; axis: DriveAxis; unit: string }) {
  const a = toShown(value.a, value.unit, value.name);
  const b = toShown(value.b, value.unit, value.name);
  const digits = digitsFor([a, b]);
  const change = b - a;
  const number = (v: number) => localeNumber(v, digits);
  return (
    <Card>
      <div className="compare-value-head">
        <strong>{value.name}</strong>
        {value.clear ? <Pill tone="var(--warn)">{tr("Unterschied")}</Pill> : null}
      </div>
      <div className="compare-means subtle">
        {`${number(a)} → ${number(b)} ${shownUnit(value.unit, value.name)} (${change > 0 ? "+" : ""}${number(change)})`}
      </div>
      <Lines value={value} axis={axis} unit={unit} />
    </Card>
  );
}

export default function ComparePage() {
  useUnits();
  const [paths, setPaths] = useState<Record<Side, string | null>>({ a: null, b: null });
  const [axis, setAxis] = useState<DriveAxis>("rpm");
  const [result, setResult] = useState<DriveComparison | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const newest = useRef(0);

  const compare = async (files: Record<Side, string | null>, by: DriveAxis) => {
    if (!files.a || !files.b) return;
    const mine = ++newest.current;
    setBusy(true);
    setError("");
    let next: DriveComparison | null = null;
    let problem = "";
    try {
      next = await call("compare_drives", { a: files.a, b: files.b, axis: by });
    } catch (e) {
      problem = String(e);
    }
    // A later choice has overtaken this one.
    if (mine !== newest.current) return;
    setResult(next);
    setError(problem);
    setBusy(false);
  };

  const pick = async (side: Side) => {
    const path = await call("pick_open_path", {
      title: tr("Fahrt öffnen"),
      filters: qtFilters(tr("Mitschnitt oder CSV (*.jsonl *.csv)")),
    });
    if (!path) return;
    const files = { ...paths, [side]: path };
    setPaths(files);
    void compare(files, axis);
  };
  // With a single file left the page shows that drive again.
  const drop = (side: Side) => {
    newest.current++;
    setPaths({ ...paths, [side]: null });
    setResult(null);
    setError("");
    setBusy(false);
  };
  const single = paths.a && paths.b ? null : (paths.a ?? paths.b);

  const units: Record<DriveAxis, string> = { rpm: tr("1/min"), speed: shownUnit("km/h") === "km/h" ? tr("km/h") : shownUnit("km/h"), load: tr("% Last") };
  const about = (file: DriveFile | undefined) =>
    file ? tr("%1 min, %2 Messrunden", localeNumber(file.seconds / 60, 1), localeNumber(file.rounds, 0)) : "";
  const clear = result?.values.filter((v) => v.clear) ?? [];
  const rest = result?.values.filter((v) => !v.clear) ?? [];

  const file = (side: Side, title: string) => (
    <div className="compare-file">
      <strong>
        <span className={`compare-key compare-${side}`} />
        {title}
      </strong>
      <Button icon="file" onClick={() => void pick(side)}>
        {tr("Datei wählen")}
      </Button>
      {paths[side] ? (
        <span className="subtle wrap">
          {fileName(paths[side])}
          <br />
          {about(result?.[side])}
        </span>
      ) : null}
      {paths[side] ? (
        <Button small icon="x" onClick={() => drop(side)}>
          {tr("Entfernen")}
        </Button>
      ) : null}
    </div>
  );

  return (
    <Page className="compare-page">
      <PageHeader
        eyebrow={tr("Messen")}
        title={tr("Fahrten vergleichen")}
        subtitle={`${tr("Wähle eine gespeicherte Fahrt zum Ansehen oder zwei zum Vergleichen.")} ${tr(
          "Zwei gespeicherte Fahrten desselben Autos übereinander, zum Beispiel vor und nach einer Reparatur. Caruspex vergleicht jeden Wert dort, wo beide Fahrten gleich schnell drehten, gleich schnell fuhren oder gleich viel Last hatten.",
        )}`}
      />
      <Card>
        <div className="compare-files">
          {file("a", tr("Erste Fahrt"))}
          {file("b", tr("Zweite Fahrt"))}
        </div>
        {single ? null : (
          <div className="row">
            <Segmented
              value={axis}
              onChange={(by) => {
                setAxis(by);
                void compare(paths, by);
              }}
              options={[
                { value: "rpm", label: tr("Nach Drehzahl") },
                { value: "speed", label: tr("Nach Tempo") },
                { value: "load", label: tr("Nach Last") },
              ]}
            />
            {busy ? <Spinner /> : null}
          </div>
        )}
      </Card>

      {error ? (
        <Note tone="var(--bad)" icon="alert">
          {error}
        </Note>
      ) : null}

      {single ? <DriveOverTime key={single} file={single} /> : null}

      {!result && !error && !single && !busy ? (
        <EmptyState
          icon="route"
          title={tr("Noch keine Fahrt gewählt")}
          text={tr("Es gehen Mitschnitte der Verbindung, die CSV der Live-Werte und die CSV von caruspex_cli log. Am meisten sagen zwei Fahrten auf derselben Strecke mit warmem Motor.")}
        />
      ) : null}

      {result ? (
        <>
          <Note
            tone={clear.length > 0 ? "var(--warn)" : "var(--good)"}
            icon={clear.length > 0 ? "info" : "check-circle"}
            title={
              result.values.length === 0
                ? tr("Die Fahrten haben keinen Wert im selben Bereich gemeinsam.")
                : clear.length > 0
                  ? tr("Deutlich anders: %1", clear.map((v) => v.name).join(", "))
                  : tr("Kein deutlicher Unterschied")
            }
          >
            {tr("Deutlich heißt: der Unterschied ist größer als das übliche Schwanken des Werts und geht fast überall in dieselbe Richtung. Wetter, Kraftstoff und Fahrweise machen auch Unterschiede. Ein Unterschied allein ist noch kein Fehler.")}
          </Note>
          <div className="compare-values">
            {[...clear, ...rest].map((v) => (
              <ValueCard key={v.key} value={v} axis={axis} unit={units[axis]} />
            ))}
          </div>
        </>
      ) : null}
    </Page>
  );
}
