// Battery and alternator (BatteryPage.cpp): four short guided measurements.
// The voltage comes from the adapter itself (pin 16 of the OBD socket), so
// it works on every car, old or new. analysis::evaluateBattery in the
// backend turns the readings into verdicts with plain explanations.
import { useEffect, useRef, useState } from "react";
import { call } from "../api";
import type { BatteryInput, BatteryReport, BatteryStepInfo, BatteryType, Level, VoltageSample } from "../api";
import { Sparkline } from "../components/charts/Mini";
import { Gauge } from "../components/Gauge";
import type { IconName } from "../components/Icon";
import { FindingRow } from "../components/Tiles";
import { KklNote } from "../components/KklInfo";
import { Button, Card, Check, Page, PageHeader, Progress, Select } from "../components/ui";
import { localeNumber, translator } from "../i18n";
import { useBackendEvent, useCarSwitch, useInterval, usePageActive } from "../lib/hooks";
import { batteriesInRow } from "../lib/voltage";
import { kkl, useOverKkl } from "../state/kLine";
import { anyLive } from "../state/liveRun";
import { useReadAll } from "../state/readAll";
import { useSession } from "../state/session";
import { demoClockOn } from "../lib/demoClockFlag";
import "./BatteryPage.css";

const tr = translator("caruspex::BatteryPage");
const tu = translator("caruspex::Usability");

// Recording: 1 resting, 2 cranking, 3 idle, 4 loaded (0 = none).
type Recording = 0 | 1 | 2 | 3 | 4;
const DURATIONS = [4, 12, 6, 6];

// levelIcon and levelColour of HealthPage.cpp.
function levelIcon(level: Level): IconName {
  return level === 0 ? "check-circle" : level === 1 ? "info" : level === 2 ? "alert" : "x-circle";
}
function levelColour(level: Level): string {
  return level === 0 ? "var(--good)" : level === 1 ? "var(--info)" : level === 2 ? "var(--warn)" : "var(--bad)";
}

// How often the gauge asks while nothing is measured. Enough for a needle,
// and the adapter has time for the rest.
const IDLE_MS = 1000;

// The cards number and name the steps already: "Step 1, resting voltage: ".
const withoutName = (instruction: string): string => instruction.replace(/^[^:：]{1,60}[:：]\s*/, "");

const EMPTY_INPUT: BatteryInput = {
  type: 0,
  startStop: false,
  restingVolts: null,
  minutesSinceEngineOff: null,
  cranking: [],
  crankingMinimumVolts: null,
  idleVolts: null,
  loadedVolts: null,
  ambientCelsius: null,
};

export default function BatteryPage() {
  const connected = useSession((s) => s.connected);
  const overKkl = useOverKkl();
  const active = usePageActive();
  const [steps, setSteps] = useState<BatteryStepInfo[]>([]);
  const [type, setType] = useState<BatteryType>(0);
  const [startStop, setStartStop] = useState(false);
  const [volts, setVolts] = useState<number | null>(null);
  const [history, setHistory] = useState<number[]>([]);
  const [recording, setRecording] = useState<Recording>(0);
  const [stepValues, setStepValues] = useState<string[]>(["", "", "", ""]);
  const [report, setReport] = useState<BatteryReport | null>(null);
  const [progress, setProgress] = useState(0);

  const recordingRef = useRef<Recording>(0);
  const recordStart = useRef(0);
  const recordUntil = useRef(0);
  // Demo clock: the stamp of the newest voltage, and the stamp the recording
  // ends at (start stamp plus its seconds); null until the first voltage.
  const stampUntil = useRef<number | null>(null);
  const lastVoltage = useRef<number | null>(null);
  const stampStart = useRef<number | null>(null);
  const recordSeconds = useRef(0);
  // The adapter is asked for the voltage since the last measurement.
  const watching = useRef(false);
  const buffer = useRef<VoltageSample[]>([]);
  const input = useRef<BatteryInput>({ ...EMPTY_INPUT });
  const options = useRef({ type, startStop });
  options.current = { type, startStop };

  useEffect(() => {
    void call("battery_test_steps").then(setSteps);
  }, []);

  const setStepValue = (index: number, text: string) =>
    setStepValues((prev) => {
      const next = prev.slice();
      next[index] = text;
      return next;
    });

  const evaluate = async () => {
    const i = input.current;
    if (i.restingVolts === null && i.crankingMinimumVolts === null && i.idleVolts === null && i.loadedVolts === null) return;
    i.type = options.current.type;
    i.startStop = options.current.startStop;
    setReport(await call("evaluate_battery", { input: i }));
  };

  // The battery kind and start-stop change the verdict at once.
  useEffect(() => {
    void evaluate();
  }, [type, startStop]);

  // The resting voltage of one car says nothing about the next. By its
  // identity and not by the connection: many adapters drop out when the
  // engine is cranked, and the steps before still count then.
  const carId = useSession((s) => s.carId || s.vin);
  const measured = useRef("");
  useEffect(() => {
    if (!carId) return;
    if (measured.current && measured.current !== carId) {
      input.current = { ...EMPTY_INPUT };
      setStepValues(["", "", "", ""]);
      setReport(null);
    }
    measured.current = carId;
  }, [carId]);

  // setConnected(false): stop recording, the gauge goes grey.
  useEffect(() => {
    if (connected) return;
    // The step that ran has no value; "start the engine now" must not stay.
    if (recordingRef.current !== 0) setStepValue(recordingRef.current - 1, "");
    recordingRef.current = 0;
    watching.current = false;
    setRecording(0);
  }, [connected]);

  useCarSwitch(() => {
    input.current = { ...EMPTY_INPUT };
    buffer.current = [];
    recordingRef.current = 0;
    setRecording(0);
    setProgress(0);
    setStepValues(["", "", "", ""]);
    setReport(null);
    setVolts(null);
    setHistory([]);
  });

  // Nobody looks at the gauge any more: the adapter is free for the other
  // pages again. A measurement still runs to its end.
  useEffect(() => {
    if (active || recording !== 0 || !watching.current) return;
    watching.current = false;
    void call("stop_voltage_poll");
    setVolts(null);
    setHistory([]);
  }, [active, recording]);

  // The gauge shows the voltage as soon as the page is open. It takes the
  // adapter for itself, so not while another page measures or a check runs.
  const reading = useReadAll((s) => s.running);
  useEffect(() => {
    if (!connected || !active || reading || recordingRef.current !== 0 || watching.current || anyLive()) return;
    watching.current = true;
    void call("start_voltage_poll", { intervalMs: IDLE_MS });
  }, [connected, active, reading]);

  const record = (what: Recording, seconds: number) => {
    recordingRef.current = what;
    setRecording(what);
    buffer.current = [];
    recordStart.current = performance.now() / 1000;
    recordUntil.current = recordStart.current + seconds;
    recordSeconds.current = seconds;
    stampStart.current = null;
    stampUntil.current = null;
    setProgress(0);
    setStepValue(what - 1, what === 2 ? tr("Nimmt %1 s auf. Jetzt den Motor starten.", seconds) : tr("Misst %1 s ...", seconds));
    watching.current = true;
    // Fast polling while cranking catches the lowest point.
    void call("start_voltage_poll", { intervalMs: what === 2 ? 40 : 200 });
  };

  const finishRecording = () => {
    const what = recordingRef.current;
    recordingRef.current = 0;
    setRecording(0);
    // Keep watching slowly, so the gauge stays alive.
    if (active) void call("start_voltage_poll", { intervalMs: IDLE_MS });
    const samples = buffer.current;
    if (samples.length === 0) {
      // The adapter gave no voltage: no value, and the button is free again.
      setStepValue(what - 1, "");
      return;
    }
    let sum = 0;
    let lowest = samples[0]!.volts;
    for (const s of samples) {
      sum += s.volts;
      lowest = Math.min(lowest, s.volts);
    }
    const mean = sum / samples.length;
    const i = input.current;
    switch (what) {
      case 1:
        i.restingVolts = mean;
        setStepValue(0, tr("gemessen: %1 V", localeNumber(mean, 2)));
        break;
      case 2:
        i.cranking = samples.slice();
        i.crankingMinimumVolts = lowest;
        setStepValue(1, tr("tiefster Wert: %1 V", localeNumber(lowest, 2)));
        break;
      case 3:
        i.idleVolts = mean;
        setStepValue(2, tr("gemessen: %1 V", localeNumber(mean, 2)));
        break;
      case 4:
        i.loadedVolts = mean;
        setStepValue(3, tr("gemessen: %1 V", localeNumber(mean, 2)));
        break;
      default:
        break;
    }
    void evaluate();
  };

  useBackendEvent("adapter_voltage", ({ volts: v, time }) => {
    lastVoltage.current = time;
    setVolts(v);
    setHistory((prev) => (prev.length >= 150 ? [...prev.slice(-149), v] : [...prev, v]));
    if (recordingRef.current === 0) return;
    buffer.current.push({ t: time, volts: v });
    if (demoClockOn()) {
      // With the demo clock the recording ends by the stamps of the voltages,
      // which follow run time.
      if (stampUntil.current === null) {
        stampStart.current = time;
        stampUntil.current = time + recordSeconds.current;
      }
      if (time >= stampUntil.current) finishRecording();
      return;
    }
    if (performance.now() / 1000 >= recordUntil.current) finishRecording();
  });

  useInterval(
    () => {
      if (demoClockOn()) {
        const total = recordSeconds.current;
        const done =
          stampStart.current === null || lastVoltage.current === null ? 0 : lastVoltage.current - stampStart.current;
        setProgress(total > 0 ? Math.min(100, (done / total) * 100) : 0);
        return;
      }
      const total = recordUntil.current - recordStart.current;
      const now = performance.now() / 1000;
      setProgress(total > 0 ? Math.min(100, ((now - recordStart.current) / total) * 100) : 0);
      // The time also ends a recording when no value comes in any more.
      if (now >= recordUntil.current) finishRecording();
    },
    recording !== 0 ? 100 : null,
  );

  const titles = [tr("Ruhespannung"), tr("Beim Anlassen"), tr("Laden im Leerlauf"), tr("Laden unter Last")];

  // A truck has two batteries in a row (24 V); battery_test.rs draws the same
  // line. By the highest value seen: cranking pulls 24 V below it.
  const batteries = batteriesInRow(Math.max(volts ?? 0, ...history));

  let summary = tr("Nach der ersten Messung steht hier, wie es um Batterie und Lichtmaschine steht.");
  if (report) {
    summary = report.summary;
    if (report.stateOfChargePercent !== null) summary += ` ${tr("Ladezustand etwa %1 %.", report.stateOfChargePercent)}`;
  }

  return (
    <Page className="battery-page">
      <PageHeader
        eyebrow={tr("Messen")}
        title={tr("Batterie und Lichtmaschine")}
        subtitle={overKkl ? undefined : tr("Vier kurze Messungen, Schritt für Schritt. Die Spannung misst der Adapter direkt an der Buchse, das klappt bei jedem Auto.")}
      />

      <KklNote>
        {kkl(
          "Über das KKL-Kabel kommt die Spannung vom Motorsteuergerät, nicht von der Buchse. Die Zündung muss an sein, und der kurze Einbruch beim Anlassen lässt sich so nicht messen.",
        )}
      </KklNote>

      <div className="battery-columns">
        <Card className="battery-gauge-card" title={tr("Spannung jetzt")}>
          <div className="battery-gauge">
            <Gauge title={tr("Bordnetz")} unit="V" min={6 * batteries} max={16 * batteries} decimals={2} warnFrom={12.2 * batteries} warnTo={14.9 * batteries} value={volts} size={240} />
          </div>
          {history.length > 1 && volts !== null ? (
            <div className="battery-history">
              <Sparkline values={history} width={260} height={34} colour="var(--sky)" />
            </div>
          ) : null}
          <Select<BatteryType>
            aria-label={tu("Batterieart")}
            value={type}
            onChange={setType}
            options={[
              { value: 0, label: tr("Batterieart unbekannt") },
              { value: 1, label: tr("Nassbatterie (Standard)") },
              { value: 2, label: tr("EFB (Start-Stopp)") },
              { value: 3, label: tr("AGM (Start-Stopp, Vlies)") },
            ]}
          />
          <Check checked={startStop} onChange={setStartStop}>
            {tr("Auto hat Start-Stopp")}
          </Check>
        </Card>

        <Card className="battery-steps-card" title={tr("So geht's")}>
          {steps.slice(0, 4).map((step, i) => {
            const what = (i + 1) as Recording;
            const active = recording === what;
            return (
              <div key={step.id} className={`battery-step${active ? " active" : ""}`}>
                <div className="battery-step-row">
                  <div className="battery-step-texts">
                    <div className="battery-step-title">{`${i + 1}. ${titles[i]}`}</div>
                    <div className="subtle">{withoutName(step.instruction)}</div>
                    {stepValues[i] ? <div className={`hint battery-step-value${active ? " live" : ""}`}>{stepValues[i]}</div> : null}
                    {active ? <Progress value={progress} /> : null}
                  </div>
                  <Button
                    icon="bolt-circle"
                    busy={active}
                    // Too slow for the drop, and the unit restarts with the engine.
                    disabled={!connected || recording !== 0 || (overKkl && what === 2)}
                    onClick={() => record(what, DURATIONS[i]!)}
                  >
                    {i === 1 ? tr("Aufnehmen, dann starten") : tr("Messen")}
                  </Button>
                </div>
                {i < 3 ? <hr className="divider" /> : null}
              </div>
            );
          })}
        </Card>
      </div>

      <Card title={tr("Ergebnis")}>
        <div className="subtle">{summary}</div>
        {report && report.steps.length > 0 ? (
          <div className="battery-results">
            {report.steps.map((step) => (
              <FindingRow
                  key={step.id}
                  icon={levelIcon(step.level)}
                  tint={levelColour(step.level)}
                  title={step.title}
                  text={<span className="wrap">{step.advice ? `${step.explanation}\n${tr("Was tun: %1", step.advice)}` : step.explanation}</span>}
                  meta={<span className="ltr">{`${localeNumber(step.volts, 2)} V`}</span>}
                />
            ))}
          </div>
        ) : null}
      </Card>
    </Page>
  );
}
