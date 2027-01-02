//! Harness scripts and cost recording of the command line tool's `log`.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use caruspex_demo::cost_recorder::CostRecorder;
use caruspex_demo::demo_script::{PendingScripts, ScriptAction, ScriptCommand, apply_timing};
use caruspex_demo::{
    AppProcessing, CostKind, DemoRunClock, DemoScheduler, DemoService, EventSource, Preset,
    SharedDemoTransport, secs_to_ns,
};
use caruspex_link::Transport;
use caruspex_protocols::Obd2;
use caruspex_record::SharedReplayTransport;
use serde_json::Value;

/// A transport that stays available when the script disconnects and connects
/// again. It wraps the whole transport, including a running recording.
#[derive(Clone)]
pub(crate) struct RetainedTransport(Arc<Mutex<Box<dyn Transport>>>);

impl RetainedTransport {
    pub(crate) fn new(transport: Box<dyn Transport>) -> Self {
        Self(Arc::new(Mutex::new(transport)))
    }

    fn lock(&self) -> MutexGuard<'_, Box<dyn Transport>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Transport for RetainedTransport {
    fn write(&mut self, data: &[u8]) -> bool {
        self.lock().write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.lock().read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.lock().flush_input();
    }
    fn name(&self) -> String {
        self.lock().name()
    }
    fn count_hint_allowed(&self) -> bool {
        self.lock().count_hint_allowed()
    }
    fn lost(&mut self) -> bool {
        self.lock().lost()
    }
    fn reaches_units_without_obd(&self) -> bool {
        self.lock().reaches_units_without_obd()
    }
    fn is_demo_car(&self) -> bool {
        self.lock().is_demo_car()
    }
    fn has_baud_rate(&self) -> bool {
        self.lock().has_baud_rate()
    }
    fn lost_reason(&self) -> Option<String> {
        self.lock().lost_reason()
    }
}

/// Loads a script for the command line tool, which has no window.
pub(crate) fn load_cli_script(path: &str) -> Result<Vec<ScriptCommand>, String> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read --demo-script {path}: {e}"))?;
    let trimmed = source.trim();
    let values: Vec<Value> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).map_err(|e| format!("invalid demo script: {e} ({path})"))?
    } else {
        let mut values = Vec::new();
        for (n, line) in source.lines().enumerate() {
            if !line.trim().is_empty() {
                values
                    .push(serde_json::from_str(line.trim()).map_err(|e| {
                        format!("invalid demo script line {}: {e} ({path})", n + 1)
                    })?);
            }
        }
        values
    };
    const WINDOW_ONLY: [&str; 8] = [
        "panel",
        "open_panel",
        "close_panel",
        "panel_open",
        "panel_close",
        "panel_pause",
        "panel_rate",
        "window",
    ];
    for (i, value) in values.iter().enumerate() {
        if let Some(obj) = value.as_object() {
            for key in obj.keys() {
                if WINDOW_ONLY.contains(&key.as_str()) {
                    return Err(format!(
                        "script command {}: {key:?} controls the app window and is not available in caruspex_cli; remove this command or run the script in the app ({path})",
                        i + 1
                    ));
                }
            }
        }
    }
    caruspex_demo::demo_script::parse_script(&source).map_err(|e| format!("{e} ({path})"))
}

/// The log of the command line, which a fast forward polls on its way.
pub(crate) trait LogPolls {
    /// Chooses the columns when a fast forward runs before the log starts.
    fn prepare(&mut self, obd: &mut Obd2<'_>, harness: &CliHarness) -> Result<(), String>;
    /// The next poll, or none when the log has ended.
    fn next_poll(&self) -> Option<u64>;
    fn poll(&mut self, obd: &mut Obd2<'_>, harness: &mut CliHarness) -> Result<(), String>;
}

#[derive(Default)]
pub(crate) struct PollContext<'a> {
    pub(crate) logger: Option<&'a mut (dyn LogPolls + 'a)>,
}

impl PollContext<'_> {
    fn next_poll(&self) -> Option<u64> {
        self.logger.as_ref().and_then(|l| l.next_poll())
    }
}

#[derive(Default)]
pub(crate) struct CliSimulation {
    pub vehicle: Option<SharedDemoTransport>,
    pub replay: Option<SharedReplayTransport>,
    pub service: DemoService,
}

pub(crate) struct CliHarness {
    clock: DemoRunClock,
    initial: Vec<ScriptCommand>,
    pending: PendingScripts,
    scheduler: DemoScheduler,
    has_script: bool,
    sim: CliSimulation,
    retained: Option<RetainedTransport>,
    protocol_order: String,
    costs: CostRecorder,
    record_costs: Option<String>,
    measurements: u64,
    live_pids: Vec<i32>,
    live: bool,
    pub(crate) active_pids: Option<Vec<i32>>,
    pub(crate) next_poll_ns: u64,
    disconnected: bool,
    cable_off: bool,
}

thread_local! {
    static CLI_HARNESS: RefCell<Option<CliHarness>> = const { RefCell::new(None) };
}

pub(crate) fn install(harness: CliHarness) {
    CLI_HARNESS.with(|h| *h.borrow_mut() = Some(harness));
}

pub(crate) fn take() -> Option<CliHarness> {
    CLI_HARNESS.with(|h| h.borrow_mut().take())
}

/// Whether the configured cost recording can measure anything in this run.
pub(crate) fn check_recording(
    clock: &DemoRunClock,
    commands: &[ScriptCommand],
) -> Result<(), String> {
    if clock.timing().app_processing == AppProcessing::Real {
        return Ok(());
    }
    let later_real = commands.iter().any(|c| match &c.action {
        ScriptAction::Timing {
            preset,
            app_processing,
            ..
        } => {
            *app_processing == Some(AppProcessing::Real)
                || matches!(preset, Some(Preset::Realistic | Preset::Measure))
        }
        _ => false,
    });
    if later_real {
        Ok(())
    } else {
        Err("--demo-record-costs needs real processing; use --demo-app-processing real".to_string())
    }
}

impl CliHarness {
    pub(crate) fn new(
        clock: DemoRunClock,
        commands: Option<Vec<ScriptCommand>>,
        sim: CliSimulation,
        retained: Option<RetainedTransport>,
        protocol_order: String,
        record_costs: Option<String>,
    ) -> Self {
        let mut scheduler = DemoScheduler::new();
        scheduler.attach_log(clock.schedule_log());
        let mut pending = PendingScripts::default();
        let mut initial = Vec::new();
        let has_script = commands.is_some();
        let mut live_pids = Vec::new();
        for command in commands.as_deref().unwrap_or(&[]) {
            if let ScriptAction::StartLive(pids) = &command.action {
                for &pid in pids {
                    if !live_pids.contains(&pid) {
                        live_pids.push(pid);
                    }
                }
            }
        }
        for command in commands.unwrap_or_default() {
            match command.at_ns {
                None => initial.push(command),
                Some(at) => {
                    let order = scheduler.schedule_at_with_reason(
                        clock.now_ns(),
                        at,
                        EventSource::Harness,
                        format!("script command {}", command.text),
                    );
                    pending.push(order, at, command);
                }
            }
        }
        Self {
            clock,
            initial,
            pending,
            scheduler,
            has_script,
            sim,
            retained,
            protocol_order,
            costs: CostRecorder::new(record_costs.clone()),
            record_costs,
            measurements: 0,
            live_pids,
            live: true,
            active_pids: None,
            next_poll_ns: 0,
            disconnected: false,
            cable_off: false,
        }
    }

    pub(crate) fn has_script(&self) -> bool {
        self.has_script
    }

    pub(crate) fn is_disconnected(&self) -> bool {
        self.disconnected || self.cable_off
    }

    pub(crate) fn script_live_pids(&self) -> &[i32] {
        &self.live_pids
    }

    pub(crate) fn can_poll(&self) -> bool {
        self.live && !self.disconnected && !self.cable_off
    }

    pub(crate) fn start(
        &mut self,
        obd: &mut Obd2<'_>,
        polls: &mut PollContext<'_>,
    ) -> Result<(), String> {
        for command in std::mem::take(&mut self.initial) {
            self.execute(&command, obd, polls)?;
        }
        // The connection itself may already have used some run time.
        let now = self.clock.now_ns_checked()?;
        self.run_due(obd, now, polls)
    }

    fn vehicle(&self) -> Result<&SharedDemoTransport, String> {
        self.sim
            .vehicle
            .as_ref()
            .ok_or_else(|| "no simulated vehicle".to_string())
    }

    fn advance_vehicle(&self) {
        if let Some(vehicle) = &self.sim.vehicle {
            vehicle.advance_time(self.clock.run_seconds());
        }
    }

    fn run_due(
        &mut self,
        obd: &mut Obd2<'_>,
        limit_ns: u64,
        polls: &mut PollContext<'_>,
    ) -> Result<(), String> {
        while let Some(command) = self.pending.pop_due(limit_ns, &mut self.scheduler) {
            self.execute(&command, obd, polls)?;
        }
        Ok(())
    }

    fn execute(
        &mut self,
        command: &ScriptCommand,
        obd: &mut Obd2<'_>,
        polls: &mut PollContext<'_>,
    ) -> Result<(), String> {
        self.action(&command.action, obd, polls).map_err(|error| {
            format!(
                "demo script command {} at {:.3} s: {error}",
                command.text,
                self.clock.run_seconds()
            )
        })
    }

    fn action(
        &mut self,
        action: &ScriptAction,
        obd: &mut Obd2<'_>,
        polls: &mut PollContext<'_>,
    ) -> Result<(), String> {
        let clock = self.clock.clone();
        let replay = self.sim.replay.is_some();
        match action {
            ScriptAction::Timing {
                sim_latency,
                group_latency_ms,
                ..
            } => {
                if replay && (sim_latency.is_some() || group_latency_ms.is_some()) {
                    return Err("simulator latency does not apply to recordings".to_string());
                }
                clock.set_timing(apply_timing(&clock.timing(), action)?)?;
            }
            ScriptAction::SetRate(pacing) => clock.set_rate(*pacing)?,
            ScriptAction::Pause => clock.pause()?,
            ScriptAction::Resume => clock.resume()?,
            ScriptAction::Jump(seconds) => {
                let _move = clock.allow_move_while_paused();
                let target = clock.jump_seconds(*seconds)?;
                let _skipped = self.pending.drop_before(target, &mut self.scheduler);
                self.advance_vehicle();
                self.run_due(obd, target, polls)?;
            }
            ScriptAction::FastForwardBy(seconds) => {
                let target = clock.fast_forward_by_target(*seconds)?;
                self.fast_forward(obd, target, polls)?;
            }
            ScriptAction::FastForwardTo(seconds) => {
                self.fast_forward(obd, secs_to_ns(*seconds)?, polls)?;
            }
            ScriptAction::Step => {
                let _guard = clock.enter_harness_step();
                let now = clock.now_ns_checked()?;
                let mut next = self.next_event()?;
                if self.next_poll_ns > now {
                    next = Some(next.map_or(self.next_poll_ns, |n| n.min(self.next_poll_ns)));
                }
                if let Some(next) = next {
                    if next > now {
                        clock.reach_scheduled_ns(next)?;
                    }
                    self.advance_vehicle();
                    self.run_due(obd, clock.now_ns(), polls)?;
                }
            }
            ScriptAction::Connect => {
                let retained = self
                    .retained
                    .clone()
                    .ok_or_else(|| "no demo transport to connect".to_string())?;
                if obd.elm().connected()
                    && !self.disconnected
                    && !self.cable_off
                    && obd.elm().lost_reason().is_none()
                {
                    return Ok(());
                }
                if obd.elm().connected() {
                    obd.elm().disconnect();
                }
                if let Some(vehicle) = &self.sim.vehicle {
                    vehicle.prepare_reconnect();
                    self.sim.service.plug_in();
                }
                if let Some(replay) = &self.sim.replay {
                    replay.prepare_reconnect();
                }
                self.cable_off = false;
                self.disconnected = true;
                obd.elm()
                    .connect(Box::new(retained), &self.protocol_order)
                    .map_err(|e| {
                        format!("the configured vehicle or recording did not connect: {e}")
                    })?;
                self.disconnected = false;
            }
            ScriptAction::Disconnect => {
                obd.elm().disconnect();
                self.disconnected = true;
            }
            ScriptAction::StartLive(pids) => {
                for &pid in pids {
                    if caruspex_data::pids::find_pid(pid).is_none() {
                        return Err(format!("start_live: unknown mode 01 value {pid}"));
                    }
                }
                self.live = !pids.is_empty();
                self.active_pids = Some(pids.clone());
            }
            ScriptAction::StopLive => self.live = false,
            change => {
                if replay {
                    return Err(
                        "simulator controls that change a simulated vehicle are rejected during playback"
                            .to_string(),
                    );
                }
                match change {
                    ScriptAction::EngineOff(off) => self.sim.service.set_engine_off(*off),
                    ScriptAction::Volts(volts) => self.sim.service.set_volts(*volts),
                    ScriptAction::CableOff => {
                        self.sim.service.set_cable_off();
                        self.cable_off = true;
                    }
                    ScriptAction::PlugIn => {
                        self.sim.service.plug_in();
                        self.cable_off = false;
                    }
                    ScriptAction::SetSignal { name, value } => {
                        let vehicle = self.vehicle()?;
                        if !vehicle.ground_truth(clock.run_seconds()).contains_key(name) {
                            return Err(format!(
                                "set_signal: the selected vehicle has no signal {name:?}"
                            ));
                        }
                        if !vehicle.accepts_signal_overrides() {
                            return Err(
                                "set_signal needs a vehicle pack (--demo-pack or --demo-vehicle)"
                                    .to_string(),
                            );
                        }
                        vehicle.set_signal_override(name.clone(), *value);
                    }
                    ScriptAction::Timestamp(t) => self.vehicle()?.push_explicit_timestamp_s(*t)?,
                    ScriptAction::LatencyMs(ms) => self.vehicle()?.push_explicit_latency_ms(*ms)?,
                    _ => return Err("unsupported demo script command".to_string()),
                }
            }
        }
        Ok(())
    }

    /// The next script command or simulator event.
    fn next_event(&self) -> Result<Option<u64>, String> {
        let mut next = self.pending.next_time_ns();
        let mut consider = |t: Option<u64>| {
            if let Some(t) = t {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        };
        if let Some(vehicle) = &self.sim.vehicle
            && let Some(t) = vehicle.next_event_after(self.clock.run_seconds())
        {
            consider(Some(secs_to_ns(t)?));
        }
        if let Some(replay) = &self.sim.replay {
            consider(replay.next_event_after(self.clock.now_ns()));
        }
        Ok(next)
    }

    fn fast_forward(
        &mut self,
        obd: &mut Obd2<'_>,
        target: u64,
        polls: &mut PollContext<'_>,
    ) -> Result<(), String> {
        let clock = self.clock.clone();
        let _move = clock.allow_move_while_paused();
        clock.begin_fast_forward(target)?;
        let result = (|| {
            if let Some(logger) = polls.logger.as_mut() {
                logger.prepare(obd, self)?;
            }
            let mut previous = None;
            loop {
                let next = self.next_event()?;
                let before = clock.now_ns_checked()?;
                let count = self.pending.len();
                // Script commands and simulator events of the same run time
                // run before the poll, as they do without a fast forward.
                let poll = polls
                    .next_poll()
                    .filter(|&p| p <= target && next.is_none_or(|event| p < event));
                if let Some(poll) = poll {
                    if poll > before {
                        clock.skip_to_ns(poll)?;
                    }
                    self.advance_vehicle();
                    if let Some(logger) = polls.logger.as_mut() {
                        logger.poll(obd, self)?;
                    }
                } else {
                    match next {
                        Some(event) if event <= target => {
                            if event > before {
                                clock.skip_to_ns(event)?;
                            }
                            self.advance_vehicle();
                            self.run_due(obd, event, polls)?;
                        }
                        _ => {
                            if before < target {
                                clock.skip_to_ns(target)?;
                                self.advance_vehicle();
                            }
                            break;
                        }
                    }
                }
                let state = (
                    clock.now_ns_checked()?,
                    self.next_event()?,
                    self.pending.len(),
                    polls.next_poll(),
                );
                if state.0 <= before && state.2 >= count && previous == Some(state) {
                    return Err(
                        "fast forward made no progress: run time and the next event did not change"
                            .to_string(),
                    );
                }
                previous = Some(state);
            }
            self.run_due(obd, clock.now_ns(), polls)
        })();
        let ended = clock.end_fast_forward();
        result?;
        ended.map(|_| ())
    }

    /// Waits for the next poll, stopping at every script command on the way.
    pub(crate) fn wait_until(
        &mut self,
        obd: &mut Obd2<'_>,
        target_ns: u64,
        polls: &mut PollContext<'_>,
    ) -> Result<(), String> {
        if !self.has_script {
            return crate::demo_clock::wait_until_run_ns(&self.clock, target_ns);
        }
        loop {
            let now = self.clock.now_ns_checked()?;
            if self.pending.next_time_ns().is_some_and(|t| t <= now) {
                self.advance_vehicle();
            }
            self.run_due(obd, now, polls)?;
            let now = self.clock.now_ns_checked()?;
            if now >= target_ns {
                return Ok(());
            }
            if self.clock.is_paused() {
                return Err(format!(
                    "demo script paused the clock at {:.3} s; caruspex_cli has no way to resume a paused clock at a later run time. Put resume, step, jump or fast forward at the same run time after the pause",
                    self.clock.run_seconds()
                ));
            }
            let next = self
                .pending
                .next_time_ns()
                .map_or(target_ns, |t| t.min(target_ns));
            match self.clock.wall_wait_for_idle(next) {
                None => std::thread::sleep(Duration::from_millis(5)),
                Some(Duration::ZERO) => {
                    self.clock.skip_to_ns(next)?;
                }
                Some(wait) => std::thread::sleep(wait.min(Duration::from_millis(20))),
            }
        }
    }

    pub(crate) fn start_processing(&mut self) -> Result<(), String> {
        if self.record_costs.is_none() {
            return Ok(());
        }
        let kind = if self.clock.timing().sim_latency.is_collapsed() {
            CostKind::ProcessPollRound
        } else {
            CostKind::ProcessReading
        };
        self.costs.begin(&self.clock, kind)
    }

    pub(crate) fn finish_processing(&mut self) -> Result<(), String> {
        self.costs.finish(Some(&self.clock))?;
        self.measurements = self.costs.measurements();
        Ok(())
    }

    pub(crate) fn finish(&self) -> Result<(), String> {
        if let Some(path) = &self.record_costs
            && self.measurements == 0
        {
            return Err(format!(
                "no processing costs were recorded to {path}: the log made no reading with real processing"
            ));
        }
        Ok(())
    }
}
