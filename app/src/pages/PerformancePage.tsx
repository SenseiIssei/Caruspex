// Performance measurement (PerformancePage.cpp): a stopwatch for 0 to 100,
// 80 to 120, 0 to 60 mph, the quarter mile and braking, from the speed
// signal alone. While it runs only the speed is polled, as fast as the
// adapter allows; analysis::analyzePerformance in the backend turns the
// samples into times.
import { useRef, useState } from "react";
import { call } from "../api";
import type { PerformanceReport, SpeedSample, TimedRun } from "../api";
import { Icon } from "../components/Icon";
import { StatTile } from "../components/Tiles";
import { Button, Card, Page, PageHeader, Value } from "../components/ui";
import { localeNumber, translator } from "../i18n";
import { useBackendEvent, useInterval, usePageActive } from "../lib/hooks";
import { betterRun, spentSamples } from "../lib/speedRuns";
import { quantity, shownUnit, toShown, useUnits } from "../lib/units";
import { startLive, stopLive, useLiveRun } from "../state/liveRun";
import { useLiveValues } from "../state/liveView";
import { useSession } from "../state/session";
import "./PerformancePage.css";

const tr = translator("caruspex::PerformancePage");
const SPEED_PID = [0x0d];

interface Shown {
  value: string;
  unit: string;
  state: string;
  note?: string;
}

function showRun(run: TimedRun, distance: boolean): Shown | null {
  if (!run.found) return null;
  const state = run.reliable ? "var(--good)" : "var(--warn)";
  if (distance && run.trapSpeedKmh <= 0) {
    return {
      value: localeNumber(toShown(run.distanceMeters, "m"), 1),
      unit: shownUnit("m"),
      state,
      note: tr("in %1 s", localeNumber(run.seconds, 2)),
    };
  }
  return {
    value: localeNumber(run.seconds, 2),
    unit: "s",
    state,
    note:
      run.trapSpeedKmh > 0
        ? tr("Ziel mit %1", quantity(run.trapSpeedKmh, "km/h"))
        : !run.reliable
          ? tr("Lücken in der Messung, ungenau")
          : undefined,
  };
}

type RunKey = "zeroTo100" | "eightyTo120" | "zeroTo60mph" | "quarterMile" | "brake100To0";

export default function PerformancePage() {
  const connected = useSession((s) => s.connected);
  const active = usePageActive();
  useUnits();
  // The speed on screen; the timing below takes every reading.
  const speedNow = useLiveValues(SPEED_PID)[0];
  const speed = speedNow !== undefined ? toShown(speedNow, "km/h").toFixed(0) : "--";
  const [state, setState] = useState(tr("Bereit machen: anhalten, dann auf Messen drücken."));
  const [accuracy, setAccuracy] = useState("");
  const [runs, setRuns] = useState<Partial<Record<RunKey, Shown>>>({});
  const samples = useRef<SpeedSample[]>([]);
  // The best runs of this measurement; their readings may be gone already.
  const best = useRef<Partial<Record<RunKey, TimedRun>>>({});
  const analysed = useRef(0);
  const runningRef = useRef(false);

  const evaluate = async () => {
    const list = samples.current;
    const newest = list[list.length - 1]?.t ?? 0;
    // Nothing new since the last look: the answer would be the same.
    if (list.length < 3 || newest === analysed.current) return;
    analysed.current = newest;
    const keepFrom = list[spentSamples(list)]!.t;
    const report: PerformanceReport = await call("analyze_performance", { samples: list });
    // A new measurement started meanwhile: this answer is not about it.
    if (samples.current !== list) return;
    // By time, not by count: two answers may cross.
    while (list.length > 0 && list[0]!.t < keepFrom) list.shift();
    const find = (key: RunKey, distance: boolean) => (best.current[key] = betterRun(best.current[key], report[key], distance));
    const found = {
      zeroTo100: find("zeroTo100", false),
      eightyTo120: find("eightyTo120", false),
      zeroTo60mph: find("zeroTo60mph", false),
      quarterMile: find("quarterMile", false),
      brake100To0: find("brake100To0", true),
    };
    // A run that was found stays on its tile until the next measurement.
    setRuns((prev) => {
      const next = { ...prev };
      for (const key of Object.keys(found) as RunKey[]) {
        const shown = showRun(found[key], key === "brake100To0");
        if (shown) next[key] = shown;
      }
      return next;
    });
    setAccuracy(
      tr(
        "%1 Messungen pro Sekunde, Genauigkeit etwa ±%2 s. %3",
        localeNumber(report.sampleRateHz, 1),
        localeNumber(report.accuracySeconds, 2),
        report.accuracyHint,
      ),
    );
  };

  const finish = async () => {
    runningRef.current = false;
    setState(tr("Messung beendet. Die Zeiten bleiben stehen, bis neu gemessen wird."));
    await evaluate();
  };
  // A scan or a disconnect ends a running measurement as well.
  const running = useLiveRun("performance", () => void finish());

  const toggle = async () => {
    if (!running) {
      runningRef.current = true;
      samples.current = [];
      best.current = {};
      analysed.current = 0;
      setRuns({});
      setState(tr("Misst. Aus dem Stand losfahren oder bei 80 km/h durchbeschleunigen."));
      // Nothing else is read meanwhile: every other value costs accuracy.
      await startLive("performance", [0x0d], { alone: true });
    } else {
      await stopLive("performance");
      await finish();
    }
  };

  useInterval(() => void evaluate(), running ? (active ? 700 : 5000) : null);

  useBackendEvent("live_values", ({ rows }) => {
    if (!runningRef.current) return;
    for (const row of rows) if (row.pid === 0x0d) samples.current.push({ t: row.time, kmh: row.value });
  });

  const tile = (key: RunKey, icon: "timer" | "route" | "stop", caption: string) => {
    const shown = runs[key];
    return <StatTile icon={icon} caption={caption} value={shown?.value} unit={shown?.unit} state={shown?.state} note={shown?.note} />;
  };

  return (
    <Page className="performance-page">
      <PageHeader
        eyebrow={tr("Messen")}
        title={tr("Leistungsmessung")}
        subtitle={tr(
          "Stoppuhr aus dem Tachosignal: 0 bis 100, 80 bis 120, Viertelmeile und Bremsweg. Während der Messung fragt Caruspex nur das Tempo ab, so oft der Adapter kann.",
        )}
      />

      {/* Safety first, and plainly. */}
      <div className="performance-warning">
        <Icon name="alert" size={20} />
        <span>
          {tr("Nur auf abgesperrter Strecke oder Rennstrecke messen, nie im Straßenverkehr. Das Gerät bedient der Beifahrer, nicht wer fährt.")}
        </span>
      </div>

      <Card className="performance-hero">
        <div className="eyebrow">{tr("Tempo")}</div>
        <div className="performance-speed-row">
          <span className={`performance-speed num ltr${running ? " live" : ""}`}><Value text={speed} /></span>
          <span className="performance-unit ltr">{shownUnit("km/h")}</span>
        </div>
        <div className="subtle">{state}</div>
        {accuracy ? <div className="hint performance-accuracy">{accuracy}</div> : null}
        <Button
          variant="primary"
          className="performance-start"
          icon={running ? "stop" : "timer"}
          disabled={!connected}
          onClick={() => void toggle()}
        >
          {running ? tr("Messung beenden") : tr("Messen")}
        </Button>
      </Card>

      <div className="performance-tiles">
        {tile("zeroTo100", "timer", tr("0 bis 100 km/h"))}
        {tile("eightyTo120", "timer", tr("80 bis 120 km/h"))}
        {tile("zeroTo60mph", "timer", tr("0 bis 60 mph"))}
        {tile("quarterMile", "route", tr("Viertelmeile (402 m)"))}
        {tile("brake100To0", "stop", tr("Bremsen 100 bis 0"))}
      </div>
    </Page>
  );
}
