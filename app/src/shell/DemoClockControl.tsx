// The clock control of an app instance started with --demo-clock: shows the
// run time and opens the manual time control panel. Loaded as a lazy chunk
// only in such an instance.
import { useEffect, useRef, useState } from "react";
import { call, on, type DemoClockState } from "../api";
import { Modal } from "../components/Modal";
import { Icon } from "../components/Icon";
import { Button, Select, TextInput } from "../components/ui";
import { localeNumber, t, translator } from "../i18n";

const tr = translator("caruspex::DemoClock");

const PRESETS = ["realistic", "measure", "deterministic", "detailed-instant", "collapsed", "sequencing-only"];
const RATES = [0.25, 0.5, 1, 2, 10];

type Rate = number | "max";

function presetLabel(preset: string): string {
  switch (preset) {
    case "realistic":
      return tr("realistisch");
    case "measure":
      return tr("messen");
    case "deterministic":
      return tr("deterministisch");
    case "detailed-instant":
      return tr("detailliert, sofort");
    case "collapsed":
      return tr("zusammengefasst");
    case "sequencing-only":
      return tr("nur Reihenfolge");
    default:
      return preset;
  }
}

function latencyLabel(value: string): string {
  switch (value) {
    case "none":
      return tr("keine");
    case "grouped":
      return tr("gruppiert");
    case "per-item":
      return tr("je Antwort");
    default:
      return value;
  }
}

function processingLabel(value: string): string {
  switch (value) {
    case "real":
      return tr("gemessen");
    case "encoded":
      return tr("fest zugeordnet");
    case "zero":
      return tr("keine");
    default:
      return value;
  }
}

function idleLabel(value: string): string {
  return value === "paced" ? tr("im Takt") : value === "skip" ? tr("überspringen") : value;
}

// Run time as h:mm:ss.s.
export function formatRunTime(seconds: number): string {
  const s = Math.max(0, seconds);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const rest = s % 60;
  return `${h}:${String(m).padStart(2, "0")}:${rest < 10 ? "0" : ""}${localeNumber(rest, 1)}`;
}

// A rate typed in the panel: a finite number above 0, or null when it is not
// allowed (0 is not a rate, stopping the clock is pause).
export function parseRate(text: string): number | null {
  const v = Number(text.trim().replace(",", "."));
  return text.trim() === "" || !Number.isFinite(v) || v <= 0 ? null : v;
}

function rateText(rate: Rate): string {
  return rate === "max" ? tr("So schnell wie möglich") : `×${localeNumber(rate, 2)}`;
}

export default function DemoClockControl() {
  const [state, setState] = useState<DemoClockState | null>(null);
  const [open, setOpen] = useState(false);
  const [shown, setShown] = useState(0);
  const received = useRef(performance.now());

  // Changes made by an event or by the panel make an earlier read outdated.
  const revision = useRef(0);

  useEffect(() => {
    let active = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const take = (s: DemoClockState) => {
      received.current = performance.now();
      setState(s);
      setShown(s.run_time);
    };
    const stop = on("demo_clock", (s) => {
      revision.current++;
      take(s);
    });
    // The interface reads the clock itself; clock events are only sent in
    // clock debugging mode. One read at a time, five times a second at most.
    let lastError = "";
    const read = () => {
      const started = revision.current;
      void call("demo_clock_state")
        .then((s) => {
          lastError = "";
          if (active && started === revision.current) take(s);
        })
        .catch((e: unknown) => {
          const message = String(e);
          if (active && message !== lastError) console.error("demo clock state:", message);
          lastError = message;
        })
        .finally(() => {
          if (active) timer = setTimeout(read, 200);
        });
    };
    read();
    return () => {
      active = false;
      if (timer !== undefined) clearTimeout(timer);
      stop();
    };
  }, []);

  // Between two reads of the state the run time goes on with the wall clock at the rate.
  useEffect(() => {
    if (!state || state.paused || state.rate === "max") return;
    const rate = state.rate;
    const id = setInterval(() => {
      setShown(state.run_time + ((performance.now() - received.current) / 1000) * rate);
    }, 200);
    return () => clearInterval(id);
  }, [state]);

  if (!state) return null;

  const openPanel = async () => {
    const s = await call("demo_clock_panel", { open: true });
    revision.current++;
    setState(s);
    setOpen(true);
  };

  return (
    <>
      <button
        type="button"
        className={`tool-button demo-clock-button${state.paused ? " on" : ""}`}
        title={tr("Uhr des Demo-Fahrzeugs")}
        aria-label={tr("Uhr des Demo-Fahrzeugs")}
        onClick={() => void openPanel()}
      >
        <Icon name={state.paused ? "pause" : "clock"} size={16} />
        <span className="ltr">{formatRunTime(shown)}</span>
      </button>
      {open ? (
        <DemoClockPanel
          state={state}
          onState={(s) => {
            revision.current++;
            setState(s);
          }}
          onClosed={() => setOpen(false)}
        />
      ) : null}
    </>
  );
}

function DemoClockPanel({
  state,
  onState,
  onClosed,
}: {
  state: DemoClockState;
  onState: (s: DemoClockState) => void;
  onClosed: () => void;
}) {
  const openedRate = useRef<Rate>(state.rate);
  const [rateDraft, setRateDraft] = useState(state.rate === "max" ? "" : String(state.rate));
  const [chosenMax, setChosenMax] = useState(state.rate === "max");
  const [rateError, setRateError] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ffBy, setFfBy] = useState("10");
  const [ffTo, setFfTo] = useState("");
  const [jumpBy, setJumpBy] = useState("10");
  // Whether the user pressed Pause or Resume in the panel.
  const [panelPaused, setPanelPaused] = useState<boolean | null>(null);

  // Follow the clock while the panel is open, unless the user is choosing.
  const rateChanged = useRef(false);

  const run = async (action: () => Promise<DemoClockState>) => {
    try {
      onState(await action());
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  };

  const chooseRate = (rate: Rate) => {
    rateChanged.current = true;
    setChosenMax(rate === "max");
    setRateDraft(rate === "max" ? "" : String(rate));
    setRateError(null);
    void run(() => call("demo_clock_panel", { rate }));
  };

  const typedRate = () => {
    rateChanged.current = true;
    setChosenMax(false);
    const v = parseRate(rateDraft);
    if (v === null) {
      setRateError(tr("Das Tempo muss eine Zahl größer als 0 sein."));
      return;
    }
    setRateError(null);
    void run(() => call("demo_clock_panel", { rate: v }));
  };

  const restoreRate = () => {
    rateChanged.current = false;
    const r = openedRate.current;
    setChosenMax(r === "max");
    setRateDraft(r === "max" ? "" : String(r));
    setRateError(null);
    void run(() => call("demo_clock_panel", { rate: r }));
  };

  const close = async () => {
    if (rateError !== null) return;
    if (rateChanged.current && !chosenMax) {
      const v = parseRate(rateDraft);
      if (v === null) {
        setRateError(tr("Das Tempo muss eine Zahl größer als 0 sein."));
        return;
      }
      // A typed rate that was not left yet is taken now.
      try {
        await call("demo_clock_panel", { rate: v });
      } catch (e) {
        setError(String(e));
        return;
      }
    }
    try {
      let s = await call("demo_clock_panel", { open: false });
      // During playback a finite rate plays in real pace and "as fast as
      // possible" plays fast.
      if (s.recording && rateChanged.current) {
        const idle = s.rate === "max" ? "skip" : "paced";
        if (s.idle !== idle) s = await call("demo_clock_timing", { idle });
      }
      onState(s);
      onClosed();
    } catch (e) {
      setError(String(e));
    }
  };

  const seconds = (text: string): number | null => {
    const v = Number(text.trim().replace(",", "."));
    return text.trim() === "" || !Number.isFinite(v) ? null : v;
  };

  const presets = PRESETS.filter((p) => p !== "deterministic" || state.has_cost_profile || state.preset === p);
  const pausedShown = panelPaused ?? false;

  return (
    <Modal
      title={tr("Zeitsteuerung")}
      icon="clock"
      onClose={() => void close()}
      footer={
        <Button variant="primary" onClick={() => void close()} disabled={rateError !== null}>
          {t("caruspex::TitleBar", "Schließen")}
        </Button>
      }
    >
      <div className="demo-clock-panel">
        <div className="row">
          <span className="muted">{tr("Laufzeit")}</span>
          <strong className="ltr">{formatRunTime(state.run_time)}</strong>
          <span className="muted ltr">{new Date(state.calendar_unix_secs * 1000).toLocaleString()}</span>
        </div>
        <div className="row">
          <span className="muted">{state.vehicle}</span>
          <span>{state.connected ? tr("verbunden") : tr("nicht verbunden")}</span>
          {state.recording && state.pass !== undefined ? (
            <span>
              {tr("Durchgang")} {state.pass}
            </span>
          ) : null}
        </div>

        {!state.recording ? (
          <label className="row">
            <span>{tr("Voreinstellung")}</span>
            <Select
              value={state.preset ?? ""}
              options={[
                ...(state.preset ? [] : [{ value: "", label: tr("eigene Einstellungen") }]),
                ...presets.map((p) => ({ value: p, label: presetLabel(p) })),
              ]}
              onChange={(p) => p && void run(() => call("demo_clock_timing", { preset: p }))}
            />
          </label>
        ) : null}
        {!state.recording ? (
          <label className="row">
            <span>{tr("Antwortzeit des Simulators")}</span>
            <Select
              value={state.sim_latency}
              options={["none", "grouped", "per-item"].map((v) => ({ value: v, label: latencyLabel(v) }))}
              onChange={(v) => void run(() => call("demo_clock_timing", { simLatency: v }))}
            />
          </label>
        ) : null}
        <label className="row">
          <span>{tr("Verarbeitung in der App")}</span>
          <Select
            value={state.app_processing}
            options={["real", "encoded", "zero"]
              .filter((v) => v !== "encoded" || state.has_cost_profile || state.app_processing === "encoded")
              .map((v) => ({ value: v, label: processingLabel(v) }))}
            onChange={(v) => void run(() => call("demo_clock_timing", { appProcessing: v }))}
          />
        </label>
        {!state.recording ? (
          <label className="row">
            <span>{tr("Leerlauf")}</span>
            <Select
              value={state.idle}
              options={["paced", "skip"].map((v) => ({ value: v, label: idleLabel(v) }))}
              onChange={(v) => void run(() => call("demo_clock_timing", { idle: v }))}
            />
          </label>
        ) : null}

        <div className="row">
          <span>{tr("Tempo")}</span>
          <TextInput
            value={chosenMax ? "" : rateDraft}
            placeholder={chosenMax ? tr("So schnell wie möglich") : undefined}
            aria-label={tr("Tempo")}
            inputMode="decimal"
            onChange={(v) => {
              rateChanged.current = true;
              setChosenMax(false);
              setRateDraft(v);
              setRateError(parseRate(v) === null ? tr("Das Tempo muss eine Zahl größer als 0 sein.") : null);
            }}
            onBlur={typedRate}
          />
          {RATES.map((r) => (
            <Button key={r} small onClick={() => chooseRate(r)} variant={!chosenMax && Number(rateDraft) === r ? "primary" : "default"}>
              {`×${localeNumber(r, 2)}`}
            </Button>
          ))}
          <Button small onClick={() => chooseRate("max")} variant={chosenMax ? "primary" : "default"}>
            {tr("So schnell wie möglich")}
          </Button>
        </div>
        {rateError !== null ? (
          <div className="row">
            <span className="bad">{rateError}</span>
            <Button small onClick={restoreRate}>
              {tr("Vorheriges Tempo wiederherstellen")}
            </Button>
          </div>
        ) : null}
        <div className="muted">
          {tr("Gewähltes Tempo")}: {rateText(state.rate)}
        </div>

        <div className="row">
          <Button
            icon="pause"
            onClick={() => {
              setPanelPaused(true);
              void run(() => call("demo_clock_panel", { paused: true }));
            }}
            variant={pausedShown ? "primary" : "default"}
          >
            {tr("Anhalten")}
          </Button>
          <Button
            icon="play"
            onClick={() => {
              setPanelPaused(false);
              void run(() => call("demo_clock_panel", { paused: false }));
            }}
          >
            {tr("Fortsetzen")}
          </Button>
        </div>

        <div className="row">
          <span>{tr("Vorspulen um (Sekunden)")}</span>
          <TextInput value={ffBy} onChange={setFfBy} aria-label={tr("Vorspulen um (Sekunden)")} inputMode="decimal" />
          <Button
            small
            onClick={() => {
              const v = seconds(ffBy);
              if (v === null) setError(tr("Bitte eine Zahl von Sekunden eingeben."));
              else void run(() => call("demo_clock_fast_forward", { by: v }));
            }}
          >
            {tr("Vorspulen")}
          </Button>
        </div>
        <div className="row">
          <span>{tr("Vorspulen bis Laufzeit (Sekunden)")}</span>
          <TextInput value={ffTo} onChange={setFfTo} aria-label={tr("Vorspulen bis Laufzeit (Sekunden)")} inputMode="decimal" />
          <Button
            small
            onClick={() => {
              const v = seconds(ffTo);
              if (v === null) setError(tr("Bitte eine Zahl von Sekunden eingeben."));
              else void run(() => call("demo_clock_fast_forward", { to: v }));
            }}
          >
            {tr("Vorspulen")}
          </Button>
        </div>
        <div className="row">
          <span>{tr("Springen um (Sekunden)")}</span>
          <TextInput value={jumpBy} onChange={setJumpBy} aria-label={tr("Springen um (Sekunden)")} inputMode="decimal" />
          <Button
            small
            onClick={() => {
              const v = seconds(jumpBy);
              if (v === null) setError(tr("Bitte eine Zahl von Sekunden eingeben."));
              else void run(() => call("demo_clock_jump", { seconds: v }));
            }}
          >
            {tr("Springen")}
          </Button>
        </div>
        <div className="muted">{tr("Ein Sprung verfälscht die Simulation.")}</div>
        {error !== null ? <div className="bad">{error}</div> : null}
      </div>
    </Modal>
  );
}
