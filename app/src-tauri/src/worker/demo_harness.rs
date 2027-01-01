//! Test harness of the demo clock: the commands that control the clock and
//! the configured demo vehicle or recording, the harness script, the
//! `demo_clock` event, and recording of app-processing costs.
//!
//! Every command runs on the worker thread, so it happens between two
//! operations of the run and never inside a request.

use std::sync::mpsc::Sender;
use std::time::Instant;

use caruspex_demo::{AppProcessing, CostKind, DemoTiming, Pacing, secs_to_ns};
use serde_json::{Value, json};

use super::{Job, Worker};
use crate::demo_script::{ScriptAction, ScriptCommand, apply_timing};

/// A command of the harness or of the clock control, with the channel that
/// receives its result.
pub enum DemoClockRequest {
    State(Sender<Result<Value, String>>),
    /// Preset and optional overrides; answers with the effective settings.
    Timing {
        preset: Option<String>,
        sim_latency: Option<String>,
        group_latency_ms: Option<f64>,
        app_processing: Option<String>,
        idle: Option<String>,
        rate: Option<String>,
        reply: Sender<Result<Value, String>>,
    },
    /// A rate or `max`.
    Speed {
        rate: String,
        reply: Sender<Result<Value, String>>,
    },
    Pause {
        paused: bool,
        reply: Sender<Result<Value, String>>,
    },
    Jump {
        seconds: f64,
        reply: Sender<Result<Value, String>>,
    },
    /// Fast forward by seconds, or to a run time.
    FastForward {
        by_s: Option<f64>,
        to_s: Option<f64>,
        reply: Sender<Result<Value, String>>,
    },
    Step(Sender<Result<Value, String>>),
    /// Opens or closes the manual time control panel.
    Panel {
        open: bool,
        reply: Sender<Result<Value, String>>,
    },
    /// A button or rate choice inside the open panel.
    PanelPause {
        paused: bool,
        reply: Sender<Result<Value, String>>,
    },
    PanelRate {
        rate: String,
        reply: Sender<Result<Value, String>>,
    },
    Sim {
        control: SimControl,
        reply: Sender<Result<Value, String>>,
    },
}

/// Simulator controls of the harness.
#[derive(Clone, Debug)]
pub enum SimControl {
    Connect { real_time: bool },
    Disconnect,
    EngineOff(bool),
    Volts(Option<f64>),
    CableOff,
    PlugIn,
    SetSignal { name: String, value: f64 },
    Timestamp(f64),
    LatencyMs(f64),
    GroundTruth,
}

/// A script command waiting for its run time.
struct PendingScript {
    order: u64,
    at_ns: u64,
    command: ScriptCommand,
}

/// State of the harness on the worker.
#[derive(Default)]
pub(crate) struct HarnessState {
    script: Vec<PendingScript>,
    script_path: Option<String>,
    events: Vec<Value>,
    costs: CostRecorder,
    /// Something happened that the interface should hear about with a
    /// `demo_clock` event.
    pub(super) notify: bool,
    last_connected: Option<bool>,
}

#[derive(Default)]
struct CostRecorder {
    path: Option<String>,
    sums: [u128; 4],
    counts: [u64; 4],
    open: Option<(Instant, CostKind)>,
}

fn kind_index(kind: CostKind) -> usize {
    match kind {
        CostKind::DecodeResponse => 0,
        CostKind::ProcessReading => 1,
        CostKind::ProcessPollRound => 2,
        CostKind::HandleTimer => 3,
    }
}

fn rate_json(pacing: Pacing) -> Value {
    match pacing {
        Pacing::Rate(r) => json!(r),
        Pacing::Max => json!("max"),
    }
}

impl Worker {
    pub(crate) fn demo_connected(&self) -> bool {
        self.elm.connected() || self.truck_connected()
    }

    fn is_replay_vehicle(&self) -> bool {
        self.demo_replay.is_some()
    }

    /// The payload of the `demo_clock` event and of `demo_clock_state`.
    pub(crate) fn demo_clock_payload(&self) -> Option<Value> {
        let vc = self.demo_clock.as_ref()?;
        let snap = vc.snapshot();
        let timing = &snap.timing;
        let name = self
            .demo_config
            .as_ref()
            .map(|c| c.vehicle.display_name())
            .unwrap_or_default();
        let mut payload = json!({
            "preset": timing.preset.map(|p| p.as_str()),
            "sim_latency": timing.sim_latency.as_str(),
            "group_latency_ms": timing.group_latency_ms,
            "app_processing": timing.app_processing.as_str(),
            "idle": timing.idle.as_str(),
            "rate": rate_json(timing.pacing),
            "paused": snap.paused,
            "panel_open": snap.panel_open,
            "run_time": snap.run_time_s,
            "run_time_ns": snap.run_time_ns,
            "sample_seconds": snap.sample_seconds,
            "calendar_unix_secs": snap.calendar_unix_secs,
            "vehicle": name,
            "connected": self.demo_connected(),
            "recording": self.is_replay_vehicle(),
            "has_cost_profile": timing.cost_profile.is_some(),
        });
        if let Some(pass) = self.demo_replay_pass() {
            payload["pass"] = json!(pass);
        }
        Some(payload)
    }

    pub(crate) fn emit_demo_clock(&mut self) {
        self.harness.notify = false;
        let connected = self.demo_connected();
        self.harness.last_connected = Some(connected);
        // Clock events are a debugging aid and are off unless asked for.
        if !self
            .demo_config
            .as_ref()
            .is_some_and(|c| c.debug_clock_events)
        {
            return;
        }
        if let Some(payload) = self.demo_clock_payload() {
            self.emit("demo_clock", payload);
        }
    }

    /// Sends a `demo_clock` event when the clock changed or the connection
    /// changed since the last one.
    pub(crate) fn notify_demo_clock_if_changed(&mut self) {
        if self.demo_clock.is_none() {
            return;
        }
        let connected = self.demo_connected();
        if self.harness.notify || self.harness.last_connected != Some(connected) {
            self.emit_demo_clock();
        }
    }

    /// Loads the harness script and the cost recording of the startup
    /// configuration.
    pub(super) fn start_demo_harness(&mut self) {
        let _work_guard = self.demo_clock.as_ref().map(|c| c.enter_harness_step());
        let Some(cfg) = self.demo_config.clone() else {
            return;
        };
        self.harness.costs.path = cfg.record_costs.clone();
        if let Some(path) = cfg.script.clone() {
            match crate::demo_script::load_script(&path) {
                Ok(commands) => {
                    self.harness.script_path = Some(path.clone());
                    if cfg.debug_clock_events {
                        // Start this run's event log empty, then append each event.
                        match std::fs::write(format!("{path}.events.jsonl"), "") {
                            Ok(()) => {}
                            Err(error) => self.emit(
                                "demo_clock_error",
                                json!({ "error": format!("cannot write the script event log: {error}") }),
                            ),
                        }
                    }
                    for command in commands {
                        match command.at_ns {
                            None => {
                                let result = self.run_script_action(&command.action);
                                self.log_script_event(&command, result.err());
                            }
                            Some(at_ns) => {
                                let now_ns = self.demo_clock.as_ref().map_or(0, |c| c.now_ns());
                                let order = self.demo_scheduler.schedule_at_with_reason(
                                    now_ns,
                                    at_ns,
                                    caruspex_demo::EventSource::Harness,
                                    format!("script command {}", command.text),
                                );
                                self.script_pending(order, at_ns, command);
                            }
                        }
                    }
                }
                Err(error) => {
                    self.emit("demo_clock_error", json!({ "error": error }));
                }
            }
        }
        self.emit_demo_clock();
    }

    fn script_pending(&mut self, order: u64, at_ns: u64, command: ScriptCommand) {
        self.harness.script.push(PendingScript {
            order,
            at_ns,
            command,
        });
    }

    fn log_script_event(&mut self, command: &ScriptCommand, error: Option<String>) {
        let Some(vc) = self.demo_clock.clone() else {
            return;
        };
        let snap = vc.snapshot();
        let mut event = json!({
            "run_time": snap.run_time_s,
            "run_time_ns": snap.run_time_ns,
            "command": command.text,
            "preset": snap.timing.preset.map(|p| p.as_str()),
            "sim_latency": snap.timing.sim_latency.as_str(),
            "app_processing": snap.timing.app_processing.as_str(),
            "idle": snap.timing.idle.as_str(),
            "rate": rate_json(snap.timing.pacing),
            "paused": snap.paused,
            "connected": self.demo_connected(),
        });
        if let Some(error) = error {
            event["error"] = json!(error);
        }
        // The script event list and its file are detailed logs. They are kept
        // only in the clock debugging mode, and then they are not capped.
        if !self
            .demo_config
            .as_ref()
            .is_some_and(|c| c.debug_clock_events)
        {
            return;
        }
        self.emit("demo_script_event", event.clone());
        self.harness.events.push(event.clone());
        self.append_script_event(&event);
    }

    /// Appends one script event next to the script, in `<script>.events.jsonl`.
    fn append_script_event(&self, event: &Value) {
        let Some(path) = &self.harness.script_path else {
            return;
        };
        let result = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(format!("{path}.events.jsonl"))
            .and_then(|mut file| {
                use std::io::Write;
                writeln!(file, "{event}")
            });
        if let Err(error) = result {
            self.emit(
                "demo_clock_error",
                json!({ "error": format!("cannot write the script event log: {error}") }),
            );
        }
    }

    pub(super) fn demo_script_len(&self) -> usize {
        self.harness.script.len()
    }

    /// Runs every script command due at or before `limit_ns`, in order.
    pub(crate) fn run_due_script_commands(&mut self, limit_ns: u64) {
        loop {
            let Some(next) = self
                .harness
                .script
                .iter()
                .enumerate()
                .min_by_key(|(_, p)| (p.at_ns, p.order))
                .map(|(i, _)| i)
            else {
                return;
            };
            if self.harness.script[next].at_ns > limit_ns {
                return;
            }
            let pending = self.harness.script.remove(next);
            self.demo_scheduler.cancel(pending.order);
            let result = self.run_script_action(&pending.command.action);
            self.log_script_event(&pending.command, result.err());
            self.harness.notify = true;
        }
    }

    /// Drops script commands scheduled before `arrival_ns` (a jump skips
    /// them) and notes them in the event log.
    pub(super) fn drop_script_commands_before(&mut self, arrival_ns: u64) {
        let mut kept = Vec::new();
        let mut dropped = Vec::new();
        for pending in std::mem::take(&mut self.harness.script) {
            if pending.at_ns < arrival_ns {
                dropped.push(pending);
            } else {
                kept.push(pending);
            }
        }
        self.harness.script = kept;
        for pending in dropped {
            self.demo_scheduler.cancel(pending.order);
            let mut command = pending.command;
            command.text = json!({ "skipped_by_jump": command.text });
            self.log_script_event(&command, None);
        }
    }

    fn run_script_action(&mut self, action: &ScriptAction) -> Result<(), String> {
        match action {
            ScriptAction::Timing { .. } => {
                let vc = self.clock_or_err()?;
                let next = apply_timing(&vc.timing(), action)?;
                if self.is_replay_vehicle()
                    && matches!(
                        action,
                        ScriptAction::Timing {
                            sim_latency: Some(_),
                            ..
                        } | ScriptAction::Timing {
                            group_latency_ms: Some(_),
                            ..
                        }
                    )
                {
                    return Err("simulator latency does not apply to recordings".to_string());
                }
                vc.set_timing(next)
            }
            ScriptAction::SetRate(pacing) => self.clock_or_err()?.set_rate(*pacing),
            ScriptAction::Pause => self.clock_or_err()?.pause(),
            ScriptAction::Resume => self.clock_or_err()?.resume(),
            ScriptAction::Jump(seconds) => self.jump_demo_clock(*seconds).map(|_| ()),
            ScriptAction::FastForwardBy(seconds) => {
                let target = self.clock_or_err()?.fast_forward_by_target(*seconds)?;
                self.fast_forward_demo_clock_to(target).map(|_| ())
            }
            ScriptAction::FastForwardTo(seconds) => {
                let target = secs_to_ns(*seconds)?;
                self.fast_forward_demo_clock_to(target).map(|_| ())
            }
            ScriptAction::Step => self.step_demo_clock().map(|_| ()),
            ScriptAction::Connect => self.sim_control(SimControl::Connect { real_time: false }),
            ScriptAction::Disconnect => self.sim_control(SimControl::Disconnect),
            ScriptAction::StartLive(pids) => {
                self.handle(Job::StartLive(pids.clone()));
                Ok(())
            }
            ScriptAction::StopLive => {
                self.handle(Job::StopLive);
                Ok(())
            }
            ScriptAction::EngineOff(off) => self.sim_control(SimControl::EngineOff(*off)),
            ScriptAction::Volts(volts) => self.sim_control(SimControl::Volts(*volts)),
            ScriptAction::CableOff => self.sim_control(SimControl::CableOff),
            ScriptAction::PlugIn => self.sim_control(SimControl::PlugIn),
            ScriptAction::SetSignal { name, value } => self.sim_control(SimControl::SetSignal {
                name: name.clone(),
                value: *value,
            }),
            ScriptAction::Timestamp(t) => self.sim_control(SimControl::Timestamp(*t)),
            ScriptAction::LatencyMs(ms) => self.sim_control(SimControl::LatencyMs(*ms)),
        }
    }

    fn clock_or_err(&self) -> Result<caruspex_demo::DemoRunClock, String> {
        self.demo_clock
            .clone()
            .ok_or_else(|| "the demo clock is not active".to_string())
    }

    fn sim_control(&mut self, control: SimControl) -> Result<(), String> {
        self.clock_or_err()?;
        let changes_vehicle = !matches!(
            control,
            SimControl::Connect { .. } | SimControl::Disconnect | SimControl::GroundTruth
        );
        if changes_vehicle && self.is_replay_vehicle() {
            return Err(
                "simulator controls that change a simulated vehicle are rejected during playback"
                    .to_string(),
            );
        }
        match control {
            SimControl::Connect { .. } => {
                self.handle(Job::OpenDemo);
                if self.demo_connected() {
                    Ok(())
                } else {
                    Err("the configured vehicle or recording did not connect".to_string())
                }
            }
            SimControl::Disconnect => {
                self.handle(Job::Close);
                Ok(())
            }
            SimControl::EngineOff(off) => {
                self.demo_service.set_engine_off(off);
                Ok(())
            }
            SimControl::Volts(volts) => {
                self.demo_service.set_volts(volts);
                Ok(())
            }
            SimControl::CableOff => {
                self.demo_service.set_cable_off();
                Ok(())
            }
            SimControl::PlugIn => {
                self.demo_service.plug_in();
                Ok(())
            }
            SimControl::SetSignal { name, value } => {
                let veh = self
                    .demo_vehicle
                    .as_ref()
                    .ok_or_else(|| "no simulated vehicle".to_string())?;
                veh.set_signal_override(name, value);
                Ok(())
            }
            SimControl::Timestamp(t) => {
                let veh = self
                    .demo_vehicle
                    .as_ref()
                    .ok_or_else(|| "no simulated vehicle".to_string())?;
                veh.push_explicit_timestamp_s(t)
            }
            SimControl::LatencyMs(ms) => {
                let veh = self
                    .demo_vehicle
                    .as_ref()
                    .ok_or_else(|| "no simulated vehicle".to_string())?;
                veh.push_explicit_latency_ms(ms)
            }
            SimControl::GroundTruth => Ok(()),
        }
    }

    fn ground_truth(&self) -> Value {
        match (&self.demo_vehicle, &self.demo_clock) {
            (Some(veh), Some(vc)) => json!(veh.ground_truth(vc.run_seconds())),
            _ => Value::Null,
        }
    }

    /// A step runs exactly one event: run time moves to the next scheduled
    /// event, even while paused, and that event runs.
    pub(crate) fn step_demo_clock(&mut self) -> Result<u64, String> {
        let vc = self.clock_or_err()?;
        let _work_guard = vc.enter_harness_step();
        // A step is for a paused clock: it moves, and stays paused after it.
        let _move = vc.allow_move_while_paused();
        let Some(next) = self.next_demo_deadline_ns() else {
            vc.log_scheduling_empty(
                "step_demo_clock: no timers, scheduler entries, pack events, or replay events",
            );
            return Ok(vc.now_ns());
        };
        let now = vc.now_ns();
        if next > now {
            vc.reach_scheduled_ns(next)?;
        }
        if let Some(veh) = &self.demo_vehicle {
            veh.advance_time(vc.run_seconds());
        }
        self.run_due_script_commands(vc.now_ns());
        self.run_due_timers();
        self.send_waiting();
        self.harness.notify = true;
        let after = vc.now_ns();
        if after == now {
            vc.log_scheduling_no_progress(format!(
                "step_demo_clock: run time unchanged (next_before={next}, next_after={:?}, timer_deadline={:?}, sched_next={:?})",
                self.next_demo_deadline_ns(),
                self.next_deadline().and_then(super::clock::WorkerInstant::demo_ns),
                self.demo_scheduler.next_event(),
            ));
        }
        Ok(after)
    }

    pub(crate) fn carry_demo_clock_request(&mut self, request: DemoClockRequest) {
        if self.demo_clock.is_none() {
            let reply = match request {
                DemoClockRequest::State(r)
                | DemoClockRequest::Step(r)
                | DemoClockRequest::Timing { reply: r, .. }
                | DemoClockRequest::Speed { reply: r, .. }
                | DemoClockRequest::Pause { reply: r, .. }
                | DemoClockRequest::Jump { reply: r, .. }
                | DemoClockRequest::FastForward { reply: r, .. }
                | DemoClockRequest::Panel { reply: r, .. }
                | DemoClockRequest::PanelPause { reply: r, .. }
                | DemoClockRequest::PanelRate { reply: r, .. }
                | DemoClockRequest::Sim { reply: r, .. } => r,
            };
            let _ = reply.send(Err("the app was not started with --demo-clock".to_string()));
            return;
        }
        // Reading the state changes nothing and writes no clock event.
        let read_only = matches!(request, DemoClockRequest::State(_));
        let (reply, result) = match request {
            DemoClockRequest::State(reply) => (reply, Ok(())),
            DemoClockRequest::Timing {
                preset,
                sim_latency,
                group_latency_ms,
                app_processing,
                idle,
                rate,
                reply,
            } => {
                let result = self.apply_timing_request(
                    preset,
                    sim_latency,
                    group_latency_ms,
                    app_processing,
                    idle,
                    rate,
                );
                (reply, result)
            }
            DemoClockRequest::Speed { rate, reply } => {
                let result = Pacing::parse(&rate).and_then(|p| self.demo_clock_ref().set_rate(p));
                (reply, result)
            }
            DemoClockRequest::Pause { paused, reply } => {
                let vc = self.demo_clock_ref();
                let result = if paused { vc.pause() } else { vc.resume() };
                (reply, result)
            }
            DemoClockRequest::Jump { seconds, reply } => {
                (reply, self.jump_demo_clock(seconds).map(|_| ()))
            }
            DemoClockRequest::FastForward { by_s, to_s, reply } => {
                let result = (|| {
                    let vc = self.clock_or_err()?;
                    let target = match (by_s, to_s) {
                        (Some(by), None) => vc.fast_forward_by_target(by)?,
                        (None, Some(to)) => {
                            if !to.is_finite() || to < 0.0 {
                                return Err(
                                    "fast forward target must be a finite run time that is not negative"
                                        .to_string(),
                                );
                            }
                            secs_to_ns(to)?
                        }
                        _ => {
                            return Err(
                                "fast forward needs either \"by\" or \"to\" seconds".to_string()
                            );
                        }
                    };
                    self.fast_forward_demo_clock_to(target).map(|_| ())
                })();
                (reply, result)
            }
            DemoClockRequest::Step(reply) => (reply, self.step_demo_clock().map(|_| ())),
            DemoClockRequest::Panel { open, reply } => {
                let vc = self.demo_clock_ref();
                let result = if open {
                    vc.open_panel()
                } else {
                    vc.close_panel()
                };
                (reply, result)
            }
            DemoClockRequest::PanelPause { paused, reply } => {
                self.demo_clock_ref().panel_set_pause(paused);
                (reply, Ok(()))
            }
            DemoClockRequest::PanelRate { rate, reply } => {
                let result =
                    Pacing::parse(&rate).and_then(|p| self.demo_clock_ref().panel_set_rate(p));
                (reply, result)
            }
            DemoClockRequest::Sim { control, reply } => {
                if matches!(control, SimControl::GroundTruth) {
                    let truth = self.ground_truth();
                    let mut payload = self.demo_clock_payload().unwrap_or(Value::Null);
                    payload["ground_truth"] = truth;
                    let _ = reply.send(Ok(payload));
                    return;
                }
                (reply, self.sim_control(control))
            }
        };
        if !read_only {
            self.harness.notify = true;
        }
        let answer = result.and_then(|()| {
            self.demo_clock_payload()
                .ok_or_else(|| "the demo clock is not active".to_string())
        });
        let _ = reply.send(answer);
        if !read_only {
            self.emit_demo_clock();
        }
    }

    fn demo_clock_ref(&self) -> caruspex_demo::DemoRunClock {
        self.demo_clock.clone().expect("demo clock checked before")
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_timing_request(
        &mut self,
        preset: Option<String>,
        sim_latency: Option<String>,
        group_latency_ms: Option<f64>,
        app_processing: Option<String>,
        idle: Option<String>,
        rate: Option<String>,
    ) -> Result<(), String> {
        let vc = self.clock_or_err()?;
        if self.is_replay_vehicle() && (sim_latency.is_some() || group_latency_ms.is_some()) {
            return Err("simulator latency does not apply to recordings".to_string());
        }
        let action = ScriptAction::Timing {
            preset: preset
                .as_deref()
                .map(caruspex_demo::Preset::parse)
                .transpose()?,
            sim_latency: sim_latency
                .as_deref()
                .map(caruspex_demo::SimLatency::parse)
                .transpose()?,
            group_latency_ms,
            app_processing: app_processing
                .as_deref()
                .map(AppProcessing::parse)
                .transpose()?,
            idle: idle
                .as_deref()
                .map(caruspex_demo::IdleMode::parse)
                .transpose()?,
            rate: rate.as_deref().map(Pacing::parse).transpose()?,
        };
        let current: DemoTiming = vc.timing();
        let next = if preset.is_none()
            && sim_latency.is_none()
            && group_latency_ms.is_none()
            && app_processing.is_none()
            && idle.is_none()
            && rate.is_none()
        {
            current
        } else {
            apply_timing(&current, &action)?
        };
        vc.set_timing(next)
    }

    // --- App processing with `real`, and recording its costs ---------------

    /// Starts measuring app processing of the given kind, when app
    /// processing is `real`.
    pub(crate) fn begin_real_processing(&mut self, kind: CostKind) {
        let Some(vc) = &self.demo_clock else {
            return;
        };
        if vc.timing().app_processing != AppProcessing::Real {
            return;
        }
        self.finish_real_processing();
        self.harness.costs.open = Some((Instant::now(), kind));
    }

    /// Ends a measurement of app processing: records its wall-clock
    /// duration, and at rate `max` advances run time by that duration.
    pub(crate) fn finish_real_processing(&mut self) {
        let Some((started, kind)) = self.harness.costs.open.take() else {
            return;
        };
        let Some(vc) = self.demo_clock.clone() else {
            return;
        };
        let elapsed = started.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
        let i = kind_index(kind);
        self.harness.costs.sums[i] += u128::from(elapsed);
        self.harness.costs.counts[i] += 1;
        if vc.timing().pacing == Pacing::Max && !vc.is_paused() {
            let _ = vc.advance_by_ns(elapsed);
        }
        self.write_recorded_costs();
    }

    fn write_recorded_costs(&self) {
        let Some(path) = &self.harness.costs.path else {
            return;
        };
        let avg = |i: usize| -> u64 {
            let c = self.harness.costs.counts[i];
            if c == 0 {
                0
            } else {
                (self.harness.costs.sums[i] / u128::from(c)) as u64
            }
        };
        let reading = if self.harness.costs.counts[1] > 0 {
            avg(1)
        } else {
            avg(2)
        };
        let decode = if self.harness.costs.counts[0] > 0 {
            avg(0)
        } else {
            reading
        };
        let profile = json!({
            "decode_response_ns": decode,
            "process_reading_ns": reading,
            "process_poll_round_ns": if self.harness.costs.counts[2] > 0 { avg(2) } else { reading },
            "handle_timer_ns": avg(3),
        });
        if let Err(error) = std::fs::write(path, format!("{profile}\n")) {
            self.emit(
                "demo_clock_error",
                json!({ "error": format!("cannot write processing costs {path}: {error}") }),
            );
        }
    }
}
