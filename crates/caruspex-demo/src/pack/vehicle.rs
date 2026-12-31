//! The runtime of a vehicle pack: requests, signals and events.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::j1939::J1939Runtime;
use super::model::*;
use super::random::{derive, unit_at};
use super::schedule::{FuelScheduleRuntime, ScheduleGroundTruth};
use super::signal::{DiagClearState, SignalCtx, encode_fields, encode_value, eval_named};
use crate::codec::{put_dtc, range_reachable, support_mask};
use crate::sim::CRANK_SECONDS;
use crate::truck::TimedFrame;

#[derive(Clone, Debug)]
pub enum Source {
    Can11(u16),
    Can29(u32),
    Legacy([u8; 3]),
}

#[derive(Clone, Debug)]
pub struct BusReply {
    pub source: Source,
    pub payload: Vec<u8>,
    pub delay_ms: f64,
    pub collision: Option<Collision>,
    pub raw_lines: Option<Vec<String>>,
}

/// What a reply produces: payload bytes, or raw lines printed as written.
#[derive(Clone, Debug)]
enum Rendered {
    Payload(Vec<u8>),
    Lines(Vec<String>),
}

/// True when a reply is fixed bytes, also when a sequence picks fixed bytes.
fn fixed_bytes(reply: &Reply) -> bool {
    match reply {
        Reply::Bytes(_) => true,
        Reply::Sequence { replies, .. } => replies.iter().any(fixed_bytes),
        _ => false,
    }
}

#[derive(Clone, Debug)]
struct UnitState {
    stored: Vec<String>,
    pending: Vec<String>,
    permanent: Vec<String>,
    /// Codes of the diagnostics that an event took away.
    removed: Vec<String>,
    silent_until: f64,
    delay_ms: f64,
    uds_session: u8,
    uds_last_request: f64,
    uds_faults: Vec<UdsFaultDef>,
    written_dids: BTreeMap<u16, Vec<u8>>,
}

#[derive(Clone, Debug)]
struct EventState {
    fired: u32,
    last_fire: f64,
    done: bool,
    draws: u64,
    seed: u64,
    when_occurrences: u64,
    when_seed: u64,
    action_seed: u64,
    at_s: Option<f64>,
    reported_invalid: bool,
}

#[derive(Clone, Debug)]
pub struct PackRuntime {
    pub pack: Arc<VehiclePack>,
    pub seed: u64,
    pub request_count: u64,
    units: Vec<UnitState>,
    diag_clear: Vec<DiagClearState>,
    events: Vec<EventState>,
    overrides: BTreeMap<String, f64>,
    sequences: BTreeMap<String, usize>,
    /// How often each sequence signal was read, by signal name.
    signal_sequences: std::cell::RefCell<BTreeMap<String, usize>>,
    schedule: Option<std::cell::RefCell<FuelScheduleRuntime>>,
    processed_second: i64,
    formula_order: Vec<String>,
    formula_seeds: BTreeMap<String, u64>,
    formula_state: caruspex_equation::EquationState,
    formula_values: BTreeMap<String, Option<f64>>,
    formula_prev_values: BTreeMap<String, Option<f64>>,
    last_step: Option<i64>,
    pub disconnected_until: f64,
    pub cable_off: bool,
    /// The connection saw the pack disconnect, so the run may continue after
    /// the reconnect.
    pub ended_by_pack_disconnect: bool,
    pub pending_raw: Vec<String>,
    pub runtime_problems: Vec<String>,
    pub opened_protocol: Option<Protocol>,
    pub bus_init_sent: bool,
    held_extended: Vec<[u8; 8]>,
    j1939: Option<J1939Runtime>,
    pub service: Option<crate::DemoService>,
    engine_start: f64,
}

impl PackRuntime {
    pub fn new(pack: Arc<VehiclePack>, seed: u64, engine_start: f64) -> Self {
        let units = pack
            .units
            .iter()
            .map(|u| UnitState {
                stored: u.dtcs.stored.clone(),
                pending: u.dtcs.pending.clone(),
                permanent: u.dtcs.permanent.clone(),
                removed: Vec::new(),
                silent_until: f64::NEG_INFINITY,
                delay_ms: 0.0,
                uds_session: 0x01,
                uds_last_request: f64::NEG_INFINITY,
                uds_faults: u
                    .uds
                    .as_ref()
                    .map(|uds| uds.faults.clone())
                    .unwrap_or_default(),
                written_dids: u
                    .uds
                    .as_ref()
                    .map(|uds| {
                        uds.writes
                            .iter()
                            .map(|(&did, w)| (did, w.initial.clone()))
                            .collect()
                    })
                    .unwrap_or_default(),
            })
            .collect();
        let mut runtime_problems = Vec::new();
        let events = pack
            .events
            .iter()
            .enumerate()
            .map(|(i, ev)| {
                let at_s = match &ev.trigger {
                    Trigger::AtS(ValueOrFormula::Fixed(t)) => Some(*t),
                    Trigger::AtS(ValueOrFormula::Formula(eq)) => {
                        let at_seed = derive(seed, "event_at_s", &pack.id, i);
                        let res = eq.value_for_pack(
                            &caruspex_equation::NoValues,
                            None,
                            0,
                            0.0,
                            &pack.curves,
                            caruspex_equation::PackEvalContext {
                                stream_seed: at_seed,
                                counter: 0,
                            },
                        );
                        match res
                            .ok()
                            .and_then(|v| v.number())
                            .filter(|n| n.is_finite() && *n >= 0.0)
                        {
                            Some(t) => Some(t),
                            None => {
                                runtime_problems.push(format!(
                                    "events[{i}].at_s: formula produced no valid time"
                                ));
                                None
                            }
                        }
                    }
                    _ => None,
                };
                EventState {
                    fired: 0,
                    last_fire: f64::NEG_INFINITY,
                    done: false,
                    draws: 0,
                    seed: derive(seed, "event", &pack.id, i),
                    when_occurrences: 0,
                    when_seed: derive(seed, "event_when", &pack.id, i),
                    action_seed: derive(seed, "event_action", &pack.id, i),
                    at_s,
                    reported_invalid: at_s.is_none() && matches!(ev.trigger, Trigger::AtS(_)),
                }
            })
            .collect();
        let schedule = pack.fuel_schedule.as_ref().map(|cfg| {
            std::cell::RefCell::new(FuelScheduleRuntime::new(cfg.clone(), seed, &pack.id))
        });
        let diag_clear = vec![DiagClearState::default(); pack.units.len()];
        let j1939 = pack.j1939.as_ref().map(J1939Runtime::new);
        let formula_order = topological_formula_order(&pack.signals);
        let formula_seeds = formula_order
            .iter()
            .map(|name| {
                (
                    name.clone(),
                    derive(seed, "signal", &format!("{}:{}", pack.id, name), 0),
                )
            })
            .collect();
        PackRuntime {
            pack,
            seed,
            request_count: 0,
            units,
            diag_clear,
            events,
            overrides: BTreeMap::new(),
            sequences: BTreeMap::new(),
            signal_sequences: std::cell::RefCell::new(BTreeMap::new()),
            schedule,
            processed_second: 0,
            formula_order,
            formula_seeds,
            formula_state: caruspex_equation::EquationState::new(),
            formula_values: BTreeMap::new(),
            formula_prev_values: BTreeMap::new(),
            last_step: None,
            disconnected_until: f64::NEG_INFINITY,
            cable_off: false,
            ended_by_pack_disconnect: false,
            pending_raw: Vec::new(),
            runtime_problems,
            opened_protocol: None,
            bus_init_sent: false,
            held_extended: Vec::new(),
            j1939,
            service: None,
            engine_start,
        }
    }

    pub fn lost(&mut self, t: f64) -> bool {
        self.advance_time(t);
        if !self.cable_off && t < self.disconnected_until {
            self.ended_by_pack_disconnect = true;
        }
        self.cable_off || t < self.disconnected_until
    }

    /// The protocol the adapter opened, or the pack's first protocol.
    fn active_protocol(&self) -> Protocol {
        self.opened_protocol.unwrap_or_else(|| self.pack.protocol())
    }

    fn ctx(&self, t: f64) -> SignalCtx<'_> {
        SignalCtx {
            t,
            request_count: self.request_count,
            seed: self.seed,
            engine_start: self.engine_start,
            overrides: &self.overrides,
            formula_values: &self.formula_values,
            signals: &self.pack.signals,
            signal_sequences: &self.signal_sequences,
            schedule: self.schedule.as_ref(),
            units: &self.pack.units,
            diag_clear: &self.diag_clear,
            j1939: self.j1939.as_ref(),
            service: self.service.as_ref(),
            condition: self.pack.condition,
        }
    }

    pub fn j1939_bitrate(&self) -> Option<u32> {
        self.pack.j1939.as_ref().map(|j| j.bitrate_kbit)
    }

    fn render_j1939_reply(&self, reply: &Reply, t: f64) -> Option<Vec<u8>> {
        match reply {
            Reply::Bytes(b) | Reply::Negative(b) => Some(b.clone()),
            Reply::NoData | Reply::None | Reply::Lines(_) => None,
            Reply::Signal {
                prefix,
                signal,
                encode,
            } => {
                let value = self.signal(signal, t);
                if !value.is_finite() {
                    return None;
                }
                let mut out = prefix.clone();
                out.extend(encode_value(value, *encode));
                Some(out)
            }
            Reply::Fields { prefix, fields } => {
                let mut missing = false;
                let bytes = encode_fields(fields, |name| {
                    let v = self.signal(name, t);
                    if !v.is_finite() {
                        missing = true;
                    }
                    v
                });
                if missing {
                    return None;
                }
                let mut out = prefix.clone();
                out.extend(bytes);
                Some(out)
            }
            Reply::Sequence { replies, .. } => {
                replies.first().and_then(|r| self.render_j1939_reply(r, t))
            }
        }
    }

    pub fn j1939_broadcasts(&self, from_ms: u64, to_ms: u64) -> Vec<TimedFrame> {
        let (Some(cfg), Some(rt)) = (&self.pack.j1939, &self.j1939) else {
            return Vec::new();
        };
        rt.broadcasts(cfg, from_ms, to_ms, |reply, t| {
            self.render_j1939_reply(reply, t)
        })
    }

    pub fn j1939_on_frame(&mut self, frame_id: u32, data: &[u8], at_ms: u64) -> Vec<TimedFrame> {
        let pack = Arc::clone(&self.pack);
        let Some(cfg) = &pack.j1939 else {
            return Vec::new();
        };
        let Some(mut rt) = self.j1939.take() else {
            return Vec::new();
        };
        let dm_snap = rt.snapshot_dm();
        let frames = {
            let pack = &pack;
            let seed = self.seed;
            let request_count = self.request_count;
            let engine_start = self.engine_start;
            let overrides = &self.overrides;
            let formula_values = &self.formula_values;
            let signal_sequences = &self.signal_sequences;
            let diag_clear = &self.diag_clear;
            let schedule = self.schedule.as_ref();
            let service = self.service.as_ref();
            rt.on_frame(cfg, frame_id, data, at_ms, |reply, t| {
                let eval = |name: &str| {
                    let ctx = SignalCtx {
                        t,
                        request_count,
                        seed,
                        engine_start,
                        overrides,
                        formula_values,
                        signals: &pack.signals,
                        signal_sequences,
                        schedule,
                        units: &pack.units,
                        diag_clear,
                        j1939: Some(&dm_snap),
                        service,
                        condition: pack.condition,
                    };
                    eval_named(name, &ctx, 0)
                };
                fn render_j1939_with(
                    reply: &Reply,
                    eval: &impl Fn(&str) -> f64,
                ) -> Option<Vec<u8>> {
                    match reply {
                        Reply::Bytes(b) | Reply::Negative(b) => Some(b.clone()),
                        Reply::NoData | Reply::None | Reply::Lines(_) => None,
                        Reply::Signal {
                            prefix,
                            signal,
                            encode,
                        } => {
                            let value = eval(signal);
                            if !value.is_finite() {
                                return None;
                            }
                            let mut out = prefix.clone();
                            out.extend(encode_value(value, *encode));
                            Some(out)
                        }
                        Reply::Fields { prefix, fields } => {
                            let mut missing = false;
                            let bytes = encode_fields(fields, |name| {
                                let v = eval(name);
                                if !v.is_finite() {
                                    missing = true;
                                }
                                v
                            });
                            if missing {
                                return None;
                            }
                            let mut out = prefix.clone();
                            out.extend(bytes);
                            Some(out)
                        }
                        Reply::Sequence { replies, .. } => replies.first().and_then(|r| match r {
                            Reply::Bytes(b) | Reply::Negative(b) => Some(b.clone()),
                            Reply::Fields { prefix, fields } => {
                                let mut missing = false;
                                let bytes = encode_fields(fields, |name| {
                                    let v = eval(name);
                                    if !v.is_finite() {
                                        missing = true;
                                    }
                                    v
                                });
                                if missing {
                                    return None;
                                }
                                let mut out = prefix.clone();
                                out.extend(bytes);
                                Some(out)
                            }
                            _ => None,
                        }),
                    }
                }
                render_j1939_with(reply, &eval)
            })
        };
        self.j1939 = Some(rt);
        frames
    }

    fn diag_clock_at(&self, diag: &UnitDiagnostics, t: f64) -> f64 {
        match &diag.clock {
            Some(sig) => self.signal(sig, t),
            None => t,
        }
    }

    fn diag_run_since_clear(&self, index: usize, diag: &UnitDiagnostics, t: f64) -> f64 {
        let st = self.diag_clear[index];
        if !st.cleared {
            return 1e18;
        }
        let diff = self.diag_clock_at(diag, t) - st.clear_clock;
        if diff.is_finite() {
            diff.max(0.0)
        } else {
            f64::NAN
        }
    }

    pub(crate) fn clear_unit(&mut self, index: usize, t: f64) {
        self.units[index].stored.clear();
        self.units[index].pending.clear();
        if let Some(diag) = &self.pack.units[index].diagnostics {
            let clear_clock = self.diag_clock_at(diag, t);
            let clear_distance = match &diag.distance_signal {
                Some(sig) => self.signal(sig, t),
                None => 0.0,
            };
            let clear_fuel = match &diag.fuel_signal {
                Some(sig) => self.signal(sig, t),
                None => 0.0,
            };
            self.diag_clear[index] = DiagClearState {
                cleared: true,
                clear_clock,
                clear_distance,
                clear_fuel,
            };
        }
    }

    pub(crate) fn unit_stored_codes(&self, index: usize, t: f64) -> Vec<String> {
        let mut codes = Vec::new();
        if let Some(diag) = &self.pack.units[index].diagnostics {
            let cleared = self.diag_clear[index].cleared;
            let r = self.diag_run_since_clear(index, diag, t);
            for f in &diag.faults {
                let active = if !cleared {
                    f.before_clear == FaultBeforeClear::Stored
                } else {
                    f.stored_after_s.is_some_and(|at| r >= at)
                };
                if active
                    && !self.units[index].removed.contains(&f.code)
                    && !codes.contains(&f.code)
                {
                    codes.push(f.code.clone());
                }
            }
        }
        for c in &self.units[index].stored {
            if !codes.contains(c) {
                codes.push(c.clone());
            }
        }
        codes
    }

    pub(crate) fn unit_pending_codes(&self, index: usize, t: f64) -> Vec<String> {
        let mut codes = Vec::new();
        if let Some(diag) = &self.pack.units[index].diagnostics {
            let cleared = self.diag_clear[index].cleared;
            let r = self.diag_run_since_clear(index, diag, t);
            for f in &diag.faults {
                let active = if !cleared {
                    f.before_clear == FaultBeforeClear::Pending
                } else {
                    f.pending_after_s.is_some_and(|at| r >= at)
                };
                if active
                    && !self.units[index].removed.contains(&f.code)
                    && !codes.contains(&f.code)
                {
                    codes.push(f.code.clone());
                }
            }
        }
        for c in &self.units[index].pending {
            if !codes.contains(c) {
                codes.push(c.clone());
            }
        }
        codes
    }

    pub(crate) fn unit_permanent_codes(&self, index: usize) -> Vec<String> {
        let mut codes = Vec::new();
        if let Some(diag) = &self.pack.units[index].diagnostics {
            for f in &diag.faults {
                if f.permanent && !codes.contains(&f.code) {
                    codes.push(f.code.clone());
                }
            }
        }
        for c in &self.units[index].permanent {
            if !codes.contains(c) {
                codes.push(c.clone());
            }
        }
        codes
    }

    pub(crate) fn battery_volts(&self, t: f64) -> Option<f64> {
        match &self.pack.battery_volts {
            BatteryVolts::Fixed(v) => Some(*v),
            BatteryVolts::Signal { signal, offset } => {
                let v = self.signal(signal, t) + offset;
                v.is_finite().then(|| v.clamp(0.0, 100.0))
            }
        }
    }

    pub(crate) fn condition(&self) -> crate::sim::Condition {
        self.pack.condition
    }

    pub fn signal(&self, name: &str, t: f64) -> f64 {
        eval_named(name, &self.ctx(t), 0)
    }

    /// Ground truth of the pack's fuel schedule, kept separate from OBD bus replies.
    pub fn fuel_schedule_truth(&self) -> Option<ScheduleGroundTruth> {
        self.schedule.as_ref().map(|s| s.borrow().ground_truth())
    }

    /// Start time of the next scheduled drive strictly after t.
    pub fn next_drive_start_after(&self, t: f64) -> Option<f64> {
        self.schedule
            .as_ref()
            .map(|s| s.borrow_mut().next_drive_start_after(t))
    }

    fn unit_index(&self, name: &str) -> Option<usize> {
        self.pack.units.iter().position(|u| u.name == name)
    }

    fn eval_event_formula(
        &self,
        eq: &caruspex_equation::TorqueEquation,
        stream_seed: u64,
        counter: u64,
        t: f64,
    ) -> Option<f64> {
        let adapter = PackEquationValues {
            runtime: self,
            cur_t: t,
            prev_t: t,
            has_prev: false,
        };
        eq.value_for_pack(
            &adapter,
            None,
            0,
            t,
            &self.pack.curves,
            caruspex_equation::PackEvalContext {
                stream_seed,
                counter,
            },
        )
        .ok()
        .and_then(|v| v.number())
        .filter(|n| n.is_finite())
    }

    fn report_event_problem_once(&mut self, index: usize, field: &str) {
        if !self.events[index].reported_invalid {
            self.events[index].reported_invalid = true;
            self.runtime_problems.push(format!(
                "events[{index}].{field}: formula produced no valid result"
            ));
        }
    }

    /// Check optional "when" condition for a trigger occurrence. Always increments
    /// the occurrence counter (including skipped occurrences and cooldowns).
    fn check_when(&mut self, index: usize, t: f64) -> bool {
        let occ = self.events[index].when_occurrences;
        self.events[index].when_occurrences += 1;
        let Some(eq) = self.pack.events[index].when.clone() else {
            return true;
        };
        let seed = self.events[index].when_seed;
        match self.eval_event_formula(&eq, seed, occ, t) {
            Some(v) => v != 0.0,
            None => {
                self.report_event_problem_once(index, "when");
                false
            }
        }
    }

    fn resolve_action_value(
        &mut self,
        index: usize,
        field: &str,
        vof: &ValueOrFormula,
        t: f64,
    ) -> Option<f64> {
        match vof {
            ValueOrFormula::Fixed(v) => Some(*v),
            ValueOrFormula::Formula(eq) => {
                let seed = self.events[index].action_seed;
                let counter = self.events[index].fired as u64;
                match self.eval_event_formula(eq, seed, counter, t) {
                    Some(v) => Some(v),
                    None => {
                        self.report_event_problem_once(index, field);
                        None
                    }
                }
            }
        }
    }

    fn apply(&mut self, index: usize, t: f64) {
        let action = self.pack.events[index].action.clone();
        match action {
            Action::Disconnect { seconds } => {
                let Some(s) = self.resolve_action_value(index, "disconnect.seconds", &seconds, t)
                else {
                    return;
                };
                self.disconnected_until = t + s.max(0.0);
            }
            Action::CableOff => self.cable_off = true,
            Action::Dtc {
                unit,
                add_stored,
                add_pending,
                remove,
            } => {
                if let Some(i) = self.unit_index(&unit) {
                    let state = &mut self.units[i];
                    if let Some(code) = add_stored
                        && !state.stored.contains(&code)
                    {
                        state.stored.push(code);
                    }
                    if let Some(code) = add_pending
                        && !state.pending.contains(&code)
                    {
                        state.pending.push(code);
                    }
                    if let Some(code) = remove {
                        state.stored.retain(|c| c != &code);
                        state.pending.retain(|c| c != &code);
                        if !state.removed.contains(&code) {
                            state.removed.push(code);
                        }
                    }
                }
            }
            Action::Silence { unit, seconds } => {
                let Some(s) = self.resolve_action_value(index, "silence.seconds", &seconds, t)
                else {
                    return;
                };
                if let Some(i) = self.unit_index(&unit) {
                    self.units[i].silent_until = t + s.max(0.0);
                }
            }
            Action::Delay { unit, ms } => {
                let Some(m) = self.resolve_action_value(index, "delay.ms", &ms, t) else {
                    return;
                };
                if let Some(i) = self.unit_index(&unit) {
                    self.units[i].delay_ms = m.clamp(0.0, 60_000.0);
                }
            }
            Action::SetSignal { signal, value } => {
                if !self.pack.signals.contains_key(&signal) {
                    self.report_event_problem_once(index, "set_signal.signal");
                    return;
                }
                let Some(v) = self.resolve_action_value(index, "set_signal.value", &value, t)
                else {
                    return;
                };
                self.overrides.insert(signal, v);
            }
            Action::RawLine(line) => self.pending_raw.push(line),
        }
        let state = &mut self.events[index];
        state.fired += 1;
        state.last_fire = t;
        if let Some(max) = self.pack.events[index].max_times
            && state.fired >= max
        {
            state.done = true;
        }
    }

    fn eligible(&self, index: usize, t: f64) -> bool {
        let event = &self.pack.events[index];
        let state = &self.events[index];
        if state.done {
            return false;
        }
        if t < event.after_s || t >= event.before_s {
            return false;
        }
        if state.fired > 0 && t < state.last_fire + event.cooldown_s {
            return false;
        }
        true
    }

    fn draw(&mut self, index: usize) -> f64 {
        let state = &mut self.events[index];
        let value = unit_at(state.seed, state.draws);
        state.draws += 1;
        value
    }

    /// Process timed events (one-second RatePerMinute ticks and AtS events)
    /// in time order up to t, without advancing formula steps.
    fn advance_timed_events_to(&mut self, t: f64) {
        let target = t.floor() as i64;
        while self.processed_second < target {
            self.processed_second += 1;
            let tick_t = self.processed_second as f64;
            // Fire strictly earlier AtS events first.
            self.fire_deterministic_time_before(tick_t);
            // At tick_t, process AtS(at == tick_t) and RatePerMinute in pack order.
            for i in 0..self.pack.events.len() {
                match self.pack.events[i].trigger {
                    Trigger::AtS(_) => {
                        if !self.events[i].done
                            && let Some(at) = self.events[i].at_s
                            && at <= tick_t
                        {
                            self.events[i].done = true;
                            if self.check_when(i, at) {
                                self.apply(i, at);
                            }
                        }
                    }
                    Trigger::RatePerMinute(rate) => {
                        let p = 1.0 - (-rate / 60.0).exp();
                        let roll = self.draw(i);
                        if roll < p {
                            let ok = self.check_when(i, tick_t);
                            if ok && self.eligible(i, tick_t) {
                                self.apply(i, tick_t);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        self.fire_deterministic_time(t);
    }

    fn fire_deterministic_time_before(&mut self, limit_t: f64) {
        let mut due: Vec<(f64, usize)> = Vec::new();
        for i in 0..self.pack.events.len() {
            if matches!(self.pack.events[i].trigger, Trigger::AtS(_))
                && !self.events[i].done
                && let Some(at) = self.events[i].at_s
                && at < limit_t
            {
                due.push((at, i));
            }
        }
        due.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        for (at, i) in due {
            self.events[i].done = true;
            if self.check_when(i, at) {
                self.apply(i, at);
            }
        }
    }

    /// Evaluate every formula signal for simulation step k at step_t = k * step_s.
    fn eval_formula_step(&mut self, step: i64, step_t: f64) {
        self.formula_prev_values = self.formula_values.clone();
        let prev_t = ((step - 1).max(0) as f64) * self.pack.step_s;
        for idx in 0..self.formula_order.len() {
            let mut state = std::mem::take(&mut self.formula_state);
            let name = self.formula_order[idx].as_str();
            let Some(signal) = self.pack.signals.get(name) else {
                self.formula_state = state;
                continue;
            };
            let eq = match signal {
                Signal::Formula(eq) => eq,
                Signal::Chain { base, .. } => match base.as_ref() {
                    Signal::Formula(eq) => eq,
                    _ => {
                        self.formula_state = state;
                        continue;
                    }
                },
                _ => {
                    self.formula_state = state;
                    continue;
                }
            };
            let seed = self.formula_seeds.get(name).copied().unwrap_or(self.seed);
            let adapter = PackEquationValues {
                runtime: self,
                cur_t: step_t,
                prev_t,
                has_prev: step > 0,
            };
            let res = eq.value_for_pack(
                &adapter,
                Some(&mut state),
                (idx as i32) + 1,
                step_t,
                &self.pack.curves,
                caruspex_equation::PackEvalContext {
                    stream_seed: seed,
                    counter: step.max(0) as u64,
                },
            );
            self.formula_state = state;
            let val = res.ok().and_then(|v| v.number()).filter(|n| n.is_finite());
            let key = self.formula_order[idx].clone();
            self.formula_values.insert(key, val);
        }
    }

    /// Advance run time to t, interleaving timed events in time order between
    /// fixed simulation steps.
    pub fn advance_time(&mut self, t: f64) {
        if self.formula_order.is_empty() {
            self.advance_timed_events_to(t);
            return;
        }
        let target_step = ((t / self.pack.step_s) + 1e-9).floor().max(0.0) as i64;
        let start_step = self.last_step.map_or(0, |k| k + 1);
        for k in start_step..=target_step {
            let step_t = k as f64 * self.pack.step_s;
            self.advance_timed_events_to(step_t);
            self.eval_formula_step(k, step_t);
            self.last_step = Some(k);
        }
        self.advance_timed_events_to(t);
    }

    /// Advance run time across a demo-clock jump without firing events in the
    /// skipped span; formula steps in the span are still evaluated in order.
    pub fn advance_time_jump(&mut self, t: f64) {
        let target_sec = t.floor() as i64;
        if target_sec > self.processed_second {
            self.processed_second = target_sec;
        }
        if self.formula_order.is_empty() {
            return;
        }
        let target_step = ((t / self.pack.step_s) + 1e-9).floor().max(0.0) as i64;
        let start_step = self.last_step.map_or(0, |k| k + 1);
        for k in start_step..=target_step {
            let step_t = k as f64 * self.pack.step_s;
            self.eval_formula_step(k, step_t);
            self.last_step = Some(k);
        }
    }

    fn fire_deterministic_time(&mut self, t: f64) {
        let mut due: Vec<(f64, usize)> = Vec::new();
        for i in 0..self.pack.events.len() {
            if matches!(self.pack.events[i].trigger, Trigger::AtS(_))
                && !self.events[i].done
                && let Some(at) = self.events[i].at_s
                && t >= at
            {
                due.push((at, i));
            }
        }
        due.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        for (at, i) in due {
            self.events[i].done = true;
            if self.check_when(i, at) {
                self.apply(i, at);
            }
        }
    }

    fn on_request(&mut self, t: f64) {
        self.advance_time(t);
        self.request_count += 1;
        let count = self.request_count;
        for i in 0..self.pack.events.len() {
            if let Trigger::AtRequest(at) = self.pack.events[i].trigger
                && !self.events[i].done
                && count >= at
            {
                self.events[i].done = true;
                if self.check_when(i, t) {
                    self.apply(i, t);
                }
            }
        }
        for i in 0..self.pack.events.len() {
            if let Trigger::ChancePerRequest(p) = self.pack.events[i].trigger
                && !self.events[i].done
            {
                let roll = self.draw(i);
                if roll < p {
                    let ok = self.check_when(i, t);
                    if ok && self.eligible(i, t) {
                        self.apply(i, t);
                    }
                }
            }
        }
    }

    fn next_sequence(&mut self, key: &str, len: usize, repeat: bool) -> Option<usize> {
        if len == 0 {
            return None;
        }
        let slot = self.sequences.entry(key.to_string()).or_insert(0);
        let index = *slot;
        if index >= len {
            if repeat {
                *slot = 1;
                return Some(0);
            }
            return Some(len - 1);
        }
        *slot = index + 1;
        Some(index)
    }

    /// Renders a reply in the one form it produces: payload bytes, or raw
    /// lines. Raw lines come out of a sequence the same way as from a
    /// top-level rule. None means no answer (NO DATA).
    fn render_reply(&mut self, reply: &Reply, key: &str, t: f64) -> Option<Rendered> {
        self.render_reply_with_overrides(reply, key, t, None)
    }

    fn render_reply_with_overrides(
        &mut self,
        reply: &Reply,
        key: &str,
        t: f64,
        extra: Option<&BTreeMap<String, f64>>,
    ) -> Option<Rendered> {
        let eval_at = |this: &Self, name: &str| -> f64 {
            if !this.pack.signals.contains_key(name) {
                return f64::NAN;
            }
            if let Some(ov) = extra {
                if let Some(&v) = ov.get(name) {
                    return v;
                }
                let mut merged = this.overrides.clone();
                for (k, &v) in ov {
                    merged.insert(k.clone(), v);
                }
                let ctx = SignalCtx {
                    t,
                    request_count: this.request_count,
                    seed: this.seed,
                    engine_start: this.engine_start,
                    overrides: &merged,
                    formula_values: &this.formula_values,
                    signals: &this.pack.signals,
                    signal_sequences: &this.signal_sequences,
                    schedule: this.schedule.as_ref(),
                    units: &this.pack.units,
                    diag_clear: &this.diag_clear,
                    j1939: this.j1939.as_ref(),
                    service: this.service.as_ref(),
                    condition: this.pack.condition,
                };
                eval_named(name, &ctx, 0)
            } else {
                this.signal(name, t)
            }
        };
        match reply {
            Reply::Bytes(b) | Reply::Negative(b) => Some(Rendered::Payload(b.clone())),
            Reply::NoData | Reply::None => None,
            Reply::Lines(lines) => {
                if lines.is_empty() {
                    None
                } else {
                    Some(Rendered::Lines(lines.clone()))
                }
            }
            Reply::Signal {
                prefix,
                signal,
                encode,
            } => {
                let value = eval_at(self, signal);
                if !value.is_finite() {
                    return None;
                }
                let mut out = prefix.clone();
                out.extend(encode_value(value, *encode));
                Some(Rendered::Payload(out))
            }
            Reply::Fields { prefix, fields } => {
                let mut missing = false;
                let bytes = encode_fields(fields, |name| {
                    let v = eval_at(self, name);
                    if !v.is_finite() {
                        missing = true;
                    }
                    v
                });
                if missing {
                    return None;
                }
                let mut out = prefix.clone();
                out.extend(bytes);
                Some(Rendered::Payload(out))
            }
            Reply::Sequence { replies, repeat } => {
                let index = self.next_sequence(key, replies.len(), *repeat)?;
                let chosen = replies[index].clone();
                self.render_reply_with_overrides(&chosen, &format!("{key}/{index}"), t, extra)
            }
        }
    }

    fn source_of(&self, protocol: Protocol, unit: &Unit) -> Source {
        if protocol.is_legacy() {
            let mut h = [0u8; 3];
            for (i, b) in unit.response_header.iter().take(3).enumerate() {
                h[i] = *b;
            }
            Source::Legacy(h)
        } else if protocol.is_can29() {
            let mut id = 0u32;
            for b in &unit.response_header {
                id = (id << 8) | *b as u32;
            }
            Source::Can29(id)
        } else {
            let mut id = 0u16;
            for b in &unit.response_header {
                id = (id << 8) | *b as u16;
            }
            Source::Can11(id & 0x7FF)
        }
    }

    fn header_matches(stored: &[u8], wanted: &[u8]) -> bool {
        if stored == wanted {
            return true;
        }
        // CAN 11 bit headers are compared on the low 11 bits.
        if stored.len() == 2 && wanted.len() == 2 {
            let a = (((stored[0] as u16) << 8) | stored[1] as u16) & 0x7FF;
            let b = (((wanted[0] as u16) << 8) | wanted[1] as u16) & 0x7FF;
            return a == b;
        }
        false
    }

    fn is_functional(&self, protocol: Protocol, header: &[u8]) -> bool {
        let functional = protocol.functional_header();
        if Self::header_matches(header, &functional) {
            return true;
        }
        // The adapter starts with 7DF. On a legacy bus that still means the
        // functional request until ATSH selects something else.
        protocol.is_legacy() && header == [0x07, 0xDF]
    }

    /// Answer one diagnostic request.
    pub fn request(
        &mut self,
        protocol: Protocol,
        header: &[u8],
        data: &[u8],
        t: f64,
    ) -> Vec<BusReply> {
        self.request_on_bus(protocol, None, header, data, t)
    }

    fn unit_on_bus(&self, unit: &Unit, active_bus: Option<&str>) -> bool {
        match (active_bus, &unit.bus) {
            (None, _) => true,
            (Some(b), Some(ub)) => b == ub,
            (Some(b), None) => b == "high",
        }
    }

    pub fn has_extended_header(&self, header: &[u8]) -> bool {
        self.pack.units.iter().any(|u| {
            u.extended_address.is_some() && Self::header_matches(header, &u.request_header)
        })
    }

    /// Handles one raw `ATCAF0` CAN frame addressed to an extended-address unit.
    /// Returns `Some((response_can_id, frames, delay_ms))` or `None` for NO DATA.
    pub fn extended_request(
        &mut self,
        active_bus: Option<&str>,
        header: &[u8],
        frame: &[u8],
        t: f64,
    ) -> Option<(u16, Vec<[u8; 8]>, f64)> {
        self.on_request(t);
        if self.cable_off || t < self.disconnected_until {
            return None;
        }
        let held = std::mem::take(&mut self.held_extended);
        let &[target, pci, ref rest @ ..] = frame else {
            return None;
        };
        let index = self.pack.units.iter().position(|u| {
            u.extended_address.is_some_and(|e| e.target == target)
                && Self::header_matches(header, &u.request_header)
                && self.unit_on_bus(u, active_bus)
        })?;
        if t < self.units[index].silent_until {
            return None;
        }
        let pack = Arc::clone(&self.pack);
        let unit = &pack.units[index];
        let ext = unit.extended_address?;
        let mut resp_id = 0u16;
        for b in &unit.response_header {
            resp_id = (resp_id << 8) | *b as u16;
        }
        let frames = if pci >> 4 == 3 {
            held
        } else {
            let req = rest.get(..usize::from(pci)).unwrap_or(&[]);
            let replies = self.answer_unit(index, unit, Protocol::Can11_500, header, req, t);
            let payload = replies.into_iter().next().map(|r| r.payload)?;
            let mut frames = extended_iso_tp_frames(ext.tester, ext.pad, &payload);
            if frames.len() > 1 {
                self.held_extended = frames.split_off(1);
            }
            frames
        };
        if frames.is_empty() {
            return None;
        }
        let (base_ms, frame_ms) = active_bus
            .and_then(|b| self.pack.buses.get(b))
            .map(|bd| (bd.response_ms, bd.frame_ms))
            .unwrap_or((18.0, 1.0));
        let delay = base_ms + frame_ms * frames.len() as f64 + self.units[index].delay_ms;
        Some((resp_id, frames, delay))
    }

    pub fn request_on_bus(
        &mut self,
        protocol: Protocol,
        active_bus: Option<&str>,
        header: &[u8],
        data: &[u8],
        t: f64,
    ) -> Vec<BusReply> {
        self.on_request(t);
        if data.is_empty() {
            return Vec::new();
        }
        let functional = self.is_functional(protocol, header);
        let mut replies = Vec::new();
        let pack = Arc::clone(&self.pack);
        for (i, unit) in pack.units.iter().enumerate() {
            if t < self.units[i].silent_until {
                continue;
            }
            if unit.extended_address.is_some() {
                continue;
            }
            if !self.unit_on_bus(unit, active_bus) {
                continue;
            }
            let addressed = Self::header_matches(header, &unit.request_header);
            let rule_header = unit.requests.iter().any(|rule| {
                rule.header
                    .as_ref()
                    .is_some_and(|wanted| Self::header_matches(header, wanted))
            });
            let hears = addressed || rule_header || (functional && unit.functional);
            if !hears {
                continue;
            }
            replies.extend(self.answer_unit(i, unit, protocol, header, data, t));
        }
        replies
    }

    fn answer_unit(
        &mut self,
        index: usize,
        unit: &Unit,
        protocol: Protocol,
        header: &[u8],
        data: &[u8],
        t: f64,
    ) -> Vec<BusReply> {
        let physical = Self::header_matches(header, &unit.request_header);
        let delay = self.units[index].delay_ms;
        let source = self.source_of(protocol, unit);
        let collision = unit.collision;

        // A request that is defined only for another header is not answered
        // here, not even with a negative response.
        let defined_elsewhere = unit.requests.iter().any(|rule| {
            rule.request == data
                && rule
                    .header
                    .as_ref()
                    .is_some_and(|wanted| !Self::header_matches(header, wanted))
        });
        let defined_here = unit.requests.iter().any(|rule| {
            rule.request == data
                && rule
                    .header
                    .as_ref()
                    .is_none_or(|wanted| Self::header_matches(header, wanted))
        });
        if defined_elsewhere && !defined_here {
            return Vec::new();
        }

        // Explicit request rules first.
        for (ri, rule) in unit.requests.iter().enumerate() {
            if rule.request != data {
                continue;
            }
            if let Some(wanted) = &rule.header
                && !Self::header_matches(header, wanted)
            {
                continue;
            }
            if matches!(rule.reply, Reply::None) {
                return Vec::new();
            }
            let key = format!("{}:{ri}", unit.name);
            let Some(rendered) = self.render_reply(&rule.reply, &key, t) else {
                return Vec::new();
            };
            let (payload, raw_lines) = match rendered {
                Rendered::Payload(payload) => (payload, None),
                Rendered::Lines(lines) => (Vec::new(), Some(lines)),
            };
            return vec![BusReply {
                source,
                payload,
                delay_ms: delay,
                collision: rule.collision.or(collision),
                raw_lines,
            }];
        }

        // External service hook (e.g. DemoService) for writable test unit.
        if physical
            && unit.service_hook
            && !data.is_empty()
            && let Some(svc) = &self.service
        {
            return match svc.answer(data) {
                Some(payload) => vec![BusReply {
                    source,
                    payload,
                    delay_ms: delay,
                    collision,
                    raw_lines: None,
                }],
                None => Vec::new(),
            };
        }

        // Per-unit UDS services on physical requests.
        if physical
            && !data.is_empty()
            && let Some(uds) = &unit.uds
            && matches!(data[0], 0x10 | 0x14 | 0x19 | 0x22 | 0x2E | 0x3E)
        {
            return self
                .uds_service(index, unit, uds, data, t)
                .into_iter()
                .map(|(payload, extra_ms)| BusReply {
                    source: source.clone(),
                    payload,
                    delay_ms: delay + extra_ms,
                    collision,
                    raw_lines: None,
                })
                .collect();
        }

        if unit.extended_address.is_some() {
            return Vec::new();
        }

        // A unit that speaks only UDS refuses the OBD services and any
        // other service it does not know with "service not supported"
        // (7F <service> 11) on a physical request, as the built-in demo
        // car's UDS-only units do.
        if physical
            && !data.is_empty()
            && unit.uds.is_some()
            && unit.mode01.supported.is_empty()
            && unit.mode09.is_none()
            && unit.diagnostics.is_none()
        {
            return vec![BusReply {
                source,
                payload: vec![0x7F, data[0], 0x11],
                delay_ms: delay,
                collision,
                raw_lines: None,
            }];
        }

        match self.standard(index, unit, data, t, physical) {
            Some(payload) => vec![BusReply {
                source,
                payload,
                delay_ms: delay,
                collision,
                raw_lines: None,
            }],
            None => Vec::new(),
        }
    }

    fn uds_service(
        &mut self,
        index: usize,
        unit: &Unit,
        uds: &UnitUds,
        data: &[u8],
        t: f64,
    ) -> Vec<(Vec<u8>, f64)> {
        let sid = data[0];
        let neg = |nrc: u8| vec![(vec![0x7F, sid, nrc], 0.0)];
        // S3 server timer: return to default session after inactivity.
        if !uds.sessions.is_empty() {
            let st = &mut self.units[index];
            if st.uds_session != 0x01 && t - st.uds_last_request > uds.s3_seconds {
                st.uds_session = 0x01;
            }
            st.uds_last_request = t;
        }
        match sid {
            0x10 => {
                if uds.sessions.is_empty() {
                    return neg(0x11);
                }
                if data.len() != 2 {
                    return neg(0x13);
                }
                let sub = data[1];
                if uds.refuse_sessions.contains(&sub) {
                    return neg(0x22);
                }
                if !uds.sessions.contains(&sub) {
                    return neg(0x12);
                }
                self.units[index].uds_session = sub;
                let p2 = uds.p2_ms.to_be_bytes();
                let p2s = uds.p2_star_10ms.to_be_bytes();
                vec![(vec![0x50, sub, p2[0], p2[1], p2s[0], p2s[1]], 0.0)]
            }
            0x3E => {
                if data.len() != 2 {
                    return neg(0x13);
                }
                if data[1] == 0x80 {
                    return Vec::new();
                }
                if data[1] != 0x00 {
                    return neg(0x12);
                }
                vec![(vec![0x7E, 0x00], 0.0)]
            }
            0x22 => {
                if data.len() != 3 {
                    return neg(0x13);
                }
                let id = u16::from_be_bytes([data[1], data[2]]);
                if let Some(val) = self.units[index].written_dids.get(&id) {
                    let mut out = vec![0x62, data[1], data[2]];
                    out.extend_from_slice(val);
                    return vec![(out, 0.0)];
                }
                let Some(entry) = uds.dids.get(&id) else {
                    return neg(0x31);
                };
                if let Some(req_session) = entry.session
                    && self.units[index].uds_session != req_session
                {
                    return neg(0x31);
                }
                let key = format!("{}:22:{id:04X}", unit.name);
                let Some(Rendered::Payload(body)) = self.render_reply(&entry.reply, &key, t) else {
                    return neg(0x31);
                };
                let mut out = vec![0x62, data[1], data[2]];
                out.extend(body);
                vec![(out, 0.0)]
            }
            0x2E => {
                if data.len() < 3 {
                    return neg(0x13);
                }
                let id = u16::from_be_bytes([data[1], data[2]]);
                let Some(spec) = uds.writes.get(&id) else {
                    return neg(0x31);
                };
                let value = &data[3..];
                if value.len() != spec.bytes {
                    return neg(0x13);
                }
                self.units[index].written_dids.insert(id, value.to_vec());
                vec![(vec![0x6E, data[1], data[2]], 0.0)]
            }
            0x19 => {
                if data.len() < 2 {
                    return neg(0x13);
                }
                if data[1] != 0x02 {
                    return neg(0x12);
                }
                if data.len() != 3 {
                    return neg(0x13);
                }
                let mask = data[2];
                let faults: Vec<UdsFaultDef> = if uds.faults_from_diagnostics {
                    let mut list: Vec<UdsFaultDef> = Vec::new();
                    let mut add = |code: String, bits: u8| {
                        if let Some(existing) = list.iter_mut().find(|f| f.code == code) {
                            existing.status |= bits;
                        } else {
                            list.push(UdsFaultDef {
                                code,
                                failure_type: 0x00,
                                status: bits,
                            });
                        }
                    };
                    for c in self.unit_stored_codes(index, t) {
                        add(c, 0xA8);
                    }
                    for c in self.unit_pending_codes(index, t) {
                        add(c, 0x24);
                    }
                    list
                } else {
                    self.units[index].uds_faults.clone()
                };
                let mut out = vec![0x59, 0x02, 0xFF];
                for f in faults {
                    if (f.status & mask) == 0 {
                        continue;
                    }
                    put_dtc(&mut out, &f.code);
                    out.push(f.failure_type);
                    out.push(f.status);
                }
                if let Some(&pending_ms) = uds.pending_first.get(&0x19) {
                    vec![(vec![0x7F, 0x19, 0x78], pending_ms), (out, 0.0)]
                } else {
                    vec![(out, 0.0)]
                }
            }
            0x14 => {
                if data.len() != 4 {
                    return neg(0x13);
                }
                if data[1] != 0xFF || data[2] != 0xFF || data[3] != 0xFF {
                    return neg(0x31);
                }
                if uds.faults_from_diagnostics {
                    self.clear_unit(index, t);
                } else {
                    self.units[index].uds_faults.clear();
                }
                vec![(vec![0x54], 0.0)]
            }
            _ => neg(0x11),
        }
    }

    fn standard(
        &mut self,
        index: usize,
        unit: &Unit,
        data: &[u8],
        t: f64,
        physical: bool,
    ) -> Option<Vec<u8>> {
        match data[0] {
            0x01 => self.mode01(index, unit, data, t),
            0x02 => self.mode02(index, unit, data, t),
            0x03 => {
                let codes = self.unit_stored_codes(index, t);
                Some(code_list(0x43, &codes, !self.pack.protocol().is_legacy()))
            }
            0x07 => {
                let codes = self.unit_pending_codes(index, t);
                Some(code_list(0x47, &codes, !self.pack.protocol().is_legacy()))
            }
            0x0A => {
                let codes = self.unit_permanent_codes(index);
                Some(code_list(0x4A, &codes, !self.pack.protocol().is_legacy()))
            }
            0x04 => {
                self.clear_unit(index, t);
                Some(vec![0x44])
            }
            0x06 => self.mode06(index, unit, data, t),
            0x09 => self.mode09(unit, data, t),
            _ => {
                if physical {
                    Some(vec![0x7F, data[0], 0x11])
                } else {
                    None
                }
            }
        }
    }

    fn mode02(&mut self, index: usize, unit: &Unit, data: &[u8], t: f64) -> Option<Vec<u8>> {
        if data.len() < 2 {
            return None;
        }
        let diag = unit.diagnostics.as_ref()?;
        let ff = diag.freeze_frames.as_ref()?;
        let pid = data[1];
        let frame = if data.len() > 2 { data[2] } else { 0 };
        let spec = ff.frames.iter().find(|f| f.frame == frame)?;

        let cleared = self.diag_clear[index].cleared;
        let active: Option<(f64, String, BTreeMap<String, f64>)> = if !cleared {
            spec.before_clear.as_ref().map(|b| {
                (
                    self.engine_start + CRANK_SECONDS + b.at_run_s,
                    b.code.clone(),
                    b.set.clone(),
                )
            })
        } else if let Some(after) = &spec.after_clear {
            let trigger_s = after.after_s.or_else(|| {
                diag.faults
                    .iter()
                    .find(|f| f.code == after.when_fault)
                    .and_then(|f| f.pending_after_s.or(f.stored_after_s))
            });
            let r = self.diag_run_since_clear(index, diag, t);
            if !r.is_finite() {
                return None;
            }
            trigger_s.filter(|&at| r >= at).map(|at| {
                (
                    self.engine_start + CRANK_SECONDS + self.diag_clear[index].clear_clock + at,
                    after.code.clone(),
                    after.set.clone(),
                )
            })
        } else {
            None
        };

        // The freeze frame goes with its code.
        let active = active.filter(|(_, code, _)| {
            let state = &self.units[index];
            !state.removed.contains(code) || state.stored.contains(code)
        });

        let mut out = vec![0x42, pid, frame];
        let Some((t_frozen, code, overrides)) = active else {
            if pid == 0x02 {
                out.extend_from_slice(&[0x00, 0x00]);
                return Some(out);
            }
            return None;
        };
        if pid.is_multiple_of(0x20) {
            let ids: Vec<i32> = ff.pids.iter().map(|&p| p as i32).collect();
            if !range_reachable(&ids, pid as i32) {
                return None;
            }
            out.extend_from_slice(&support_mask(&ids, pid as i32));
            return Some(out);
        }
        if !ff.pids.contains(&pid) {
            return None;
        }
        if pid == 0x02 {
            put_dtc(&mut out, &code);
            return Some(out);
        }
        let reply = unit.mode01.values.get(&pid)?.clone();
        let key = format!("{}:02:{frame:02X}:{pid:02X}", unit.name);
        let extra = if overrides.is_empty() {
            None
        } else {
            Some(&overrides)
        };
        let Rendered::Payload(body) =
            self.render_reply_with_overrides(&reply, &key, t_frozen, extra)?
        else {
            return None;
        };
        out.extend(body);
        Some(out)
    }

    fn mode06(&self, index: usize, unit: &Unit, data: &[u8], t: f64) -> Option<Vec<u8>> {
        if data.len() != 2 {
            return None;
        }
        let diag = unit.diagnostics.as_ref()?;
        if diag.mode06.is_empty() {
            return None;
        }
        let mid = data[1];
        let mids: Vec<i32> = diag.mode06.iter().map(|m| m.mid as i32).collect();
        if mid.is_multiple_of(0x20) {
            if !range_reachable(&mids, mid as i32) {
                return None;
            }
            let mut out = vec![0x46, mid];
            out.extend_from_slice(&support_mask(&mids, mid as i32));
            return Some(out);
        }
        let entry = diag.mode06.iter().find(|m| m.mid == mid)?;
        let done = match (entry.monitor_bit, &diag.readiness) {
            (None, _) => true,
            (Some(bit), Some(rd)) => {
                if (rd.never_complete_mask & bit) != 0 {
                    false
                } else if !self.diag_clear[index].cleared {
                    true
                } else {
                    let r = self.diag_run_since_clear(index, diag, t);
                    if !r.is_finite() {
                        return None;
                    }
                    rd.complete_after_s
                        .iter()
                        .find(|&&(b, _)| b == bit)
                        .is_none_or(|&(_, at)| r >= at)
                }
            }
            (Some(_), None) => true,
        };
        let mut out = vec![0x46];
        for rec in &entry.records {
            out.push(mid);
            out.push(rec.tid);
            out.push(rec.uas);
            let (val, min, max) = if done {
                let raw = match &rec.value {
                    Mode06Value::Const(v) => *v,
                    Mode06Value::Signal(s) => {
                        let v = self.signal(s, t);
                        if !v.is_finite() {
                            return None;
                        }
                        v.clamp(0.0, 65535.0).round() as u16
                    }
                    Mode06Value::Sum(list) => {
                        let mut total = 0.0;
                        for s in list {
                            let v = self.signal(s, t);
                            if !v.is_finite() {
                                return None;
                            }
                            total += v.max(0.0);
                        }
                        total.clamp(0.0, 65535.0).round() as u16
                    }
                };
                (raw, rec.min, rec.max)
            } else {
                (0, 0, 0)
            };
            out.extend_from_slice(&val.to_be_bytes());
            out.extend_from_slice(&min.to_be_bytes());
            out.extend_from_slice(&max.to_be_bytes());
        }
        Some(out)
    }

    fn mode09(&mut self, unit: &Unit, data: &[u8], t: f64) -> Option<Vec<u8>> {
        if data.len() != 2 {
            return None;
        }
        let item = data[1];
        if let Some(table) = &unit.mode09 {
            if item.is_multiple_of(0x20) {
                let ids: Vec<i32> = table.keys().map(|&k| k as i32).collect();
                if item != 0 && !ids.iter().any(|&id| id > item as i32) {
                    return None;
                }
                let mut out = vec![0x49, item];
                out.extend(support_mask(&ids, item as i32));
                return Some(out);
            }
            let entry = table.get(&item)?;
            let key = format!("{}:09:{item:02X}", unit.name);
            let Rendered::Payload(body) = self.render_reply(&entry.reply, &key, t)? else {
                return None;
            };
            let mut out = vec![0x49, item];
            if let Some(c) = entry.count {
                out.push(c);
            }
            out.extend(body);
            return Some(out);
        }
        match item {
            0x00 => {
                let ids: Vec<i32> = if self.pack.vin.is_some() {
                    vec![0x02]
                } else {
                    Vec::new()
                };
                let mut out = vec![0x49, 0x00];
                out.extend(support_mask(&ids, 0));
                Some(out)
            }
            0x02 => {
                let vin = self.pack.vin.as_ref()?;
                let mut out = vec![0x49, 0x02, 0x01];
                out.extend(vin.as_bytes());
                Some(out)
            }
            _ => None,
        }
    }

    fn mode01(&mut self, index: usize, unit: &Unit, data: &[u8], t: f64) -> Option<Vec<u8>> {
        if data.len() < 2 {
            return None;
        }
        // CAN cars answer every PID of a request that names several, in
        // request order. Legacy cars answer only the first PID.
        if data.len() > 2 && !self.active_protocol().is_legacy() {
            let supported: Vec<i32> = unit.mode01.supported.iter().map(|p| *p as i32).collect();
            let mut out = vec![0x41];
            for &pid in &data[1..] {
                if let Some(one) = self.mode01_pid(index, unit, pid, &supported, t) {
                    out.extend(one);
                }
            }
            if out.len() == 1 {
                return None;
            }
            return Some(out);
        }
        let pid = data[1];
        let supported: Vec<i32> = unit.mode01.supported.iter().map(|p| *p as i32).collect();
        self.mode01_pid(index, unit, pid, &supported, t)
            .map(|body| {
                let mut out = vec![0x41];
                out.extend(body);
                out
            })
    }

    /// The answer to one mode 01 PID without the leading 41, or None.
    fn mode01_pid(
        &mut self,
        index: usize,
        unit: &Unit,
        pid: u8,
        supported: &[i32],
        t: f64,
    ) -> Option<Vec<u8>> {
        if pid.is_multiple_of(0x20) {
            if pid != 0 && !supported.iter().any(|p| *p > pid as i32) {
                return None;
            }
            let mut out = vec![pid];
            out.extend(support_mask(supported, pid as i32));
            return Some(out);
        }
        if !unit.mode01.supported.contains(&pid) || unit.mode01.no_data.contains(&pid) {
            return None;
        }
        if (pid == 0x01 || pid == 0x41) && !unit.mode01.values.contains_key(&pid) {
            if let Some(diag) = &unit.diagnostics
                && let Some(rd) = &diag.readiness
            {
                let cleared = self.diag_clear[index].cleared;
                let incomplete_at = |elapsed: f64| -> u8 {
                    let mut d = rd.never_complete_mask;
                    for &(bit, threshold) in &rd.complete_after_s {
                        if elapsed < threshold {
                            d |= bit;
                        }
                    }
                    d
                };
                if pid == 0x01 {
                    let d = if !cleared {
                        rd.incomplete_before_clear
                    } else {
                        let r = self.diag_run_since_clear(index, diag, t);
                        if !r.is_finite() {
                            return None;
                        }
                        incomplete_at(r)
                    };
                    let stored = self.unit_stored_codes(index, t);
                    let mil = if stored.is_empty() { 0 } else { 0x80 };
                    return Some(vec![
                        0x01,
                        mil | (stored.len().min(0x7F) as u8),
                        rd.byte_b,
                        rd.supported,
                        d,
                    ]);
                } else {
                    let run = self.diag_clock_at(diag, t);
                    if !run.is_finite() {
                        return None;
                    }
                    let phase_off_or_crank = match &diag.phase_signal {
                        Some(sig) => {
                            let p = self.signal(sig, t);
                            if !p.is_finite() {
                                return None;
                            }
                            p < 1.5
                        }
                        None => run <= 0.0,
                    };
                    let mut d = if phase_off_or_crank {
                        rd.drive_cycle_supported
                    } else {
                        incomplete_at(run)
                    };
                    if !cleared {
                        d |= rd.drive_cycle_incomplete_before_clear;
                    }
                    return Some(vec![
                        0x41,
                        0x00,
                        rd.byte_b,
                        rd.drive_cycle_supported,
                        d & rd.drive_cycle_supported,
                    ]);
                }
            }
            if pid == 0x01 {
                let stored = self.unit_stored_codes(index, t);
                let mil = if stored.is_empty() { 0 } else { 0x80 };
                return Some(vec![
                    0x01,
                    mil | (stored.len().min(0x7F) as u8),
                    0x07,
                    0xE5,
                    0x00,
                ]);
            }
        }
        let reply = unit.mode01.values.get(&pid)?.clone();
        let key = format!("{}:01:{pid:02X}", unit.name);
        // lines as a mode 01 value is refused by the loader.
        let mut body = match self.render_reply(&reply, &key, t)? {
            Rendered::Payload(body) => body,
            Rendered::Lines(_) => return None,
        };
        if pid == 0x01
            && fixed_bytes(&reply)
            && let Some(first) = body.first_mut()
        {
            // The MIL bit and the stored code count follow the stored codes
            // as they are now: after mode 04, after every event, and from the
            // start. The other bits (readiness) stay as the pack wrote them.
            let stored = self.unit_stored_codes(index, t).len().min(0x7F) as u8;
            let mil = if stored == 0 { 0 } else { 0x80 };
            *first = mil | stored;
        }
        let mut out = vec![pid];
        out.extend(body);
        Some(out)
    }
}

fn extended_iso_tp_frames(tester: u8, pad: u8, payload: &[u8]) -> Vec<[u8; 8]> {
    let make = |pci: &[u8], data: &[u8]| {
        let mut f = [pad; 8];
        f[0] = tester;
        f[1..1 + pci.len()].copy_from_slice(pci);
        f[1 + pci.len()..1 + pci.len() + data.len()].copy_from_slice(data);
        f
    };
    let length = payload.len();
    if length <= 6 {
        return vec![make(&[length as u8], payload)];
    }
    let (first, rest) = payload.split_at(5);
    let mut out = vec![make(&[0x10 | (length >> 8) as u8, length as u8], first)];
    for (i, part) in rest.chunks(6).enumerate() {
        out.push(make(&[0x20 | ((i + 1) & 0x0F) as u8], part));
    }
    out
}

fn code_list(sid: u8, codes: &[String], with_count: bool) -> Vec<u8> {
    let mut out = vec![sid];
    if with_count {
        out.push(codes.len() as u8);
    }
    for code in codes {
        put_dtc(&mut out, code);
    }
    if !with_count {
        while out.len() < 7 {
            out.push(0);
        }
    }
    out
}

#[cfg(test)]
mod chance_per_request_tests {
    use super::*;

    fn pack_with_chance(prob: f64) -> Arc<VehiclePack> {
        let json = format!(
            r#"{{
                "format": 1,
                "id": "chance-unit",
                "seed": 11,
                "protocol": "6",
                "units": [{{
                    "name": "ECM",
                    "request_header": "7E0",
                    "response_header": "7E8",
                    "functional": true,
                    "mode01": {{ "supported": ["00", "0C"], "values": {{ "0C": {{ "bytes": "0FA0" }} }} }}
                }}],
                "events": [
                    {{ "chance_per_request": {prob}, "raw_line": "EVT" }}
                ]
            }}"#
        );
        Arc::new(VehiclePack::from_json(&json).expect("valid pack"))
    }

    #[test]
    fn advancing_time_and_lost_checks_do_not_draw() {
        let mut rt = PackRuntime::new(pack_with_chance(1.0), 11, 0.0);
        rt.advance_time(5.0);
        rt.advance_time(12.5);
        assert!(!rt.lost(20.0));
        assert!(!rt.lost(45.0));
        assert_eq!(rt.events[0].draws, 0);
        assert_eq!(rt.events[0].fired, 0);
        assert!(rt.pending_raw.is_empty());
    }

    #[test]
    fn draws_exactly_once_per_request_regardless_of_time_span() {
        let mut rt = PackRuntime::new(pack_with_chance(0.5), 11, 0.0);
        // Same timestamp, multiple requests: one draw each.
        rt.on_request(1.0);
        rt.on_request(1.0);
        rt.on_request(1.0);
        assert_eq!(rt.events[0].draws, 3);
        // Jumping across many whole seconds in a single request: still one draw.
        rt.on_request(25.0);
        assert_eq!(rt.events[0].draws, 4);
        // Interleaved lost() checks still draw nothing.
        assert!(!rt.lost(40.0));
        assert_eq!(rt.events[0].draws, 4);
    }

    #[test]
    fn probability_zero_never_fires_and_one_fires_every_eligible_request() {
        let mut rt0 = PackRuntime::new(pack_with_chance(0.0), 11, 0.0);
        for k in 0..20 {
            rt0.on_request(k as f64);
        }
        assert_eq!(rt0.events[0].draws, 20);
        assert_eq!(rt0.events[0].fired, 0);

        let mut rt1 = PackRuntime::new(pack_with_chance(1.0), 11, 0.0);
        for k in 0..10 {
            rt1.on_request(k as f64 * 3.0);
        }
        assert_eq!(rt1.events[0].draws, 10);
        assert_eq!(rt1.events[0].fired, 10);
    }
}

struct PackEquationValues<'a> {
    runtime: &'a PackRuntime,
    cur_t: f64,
    prev_t: f64,
    has_prev: bool,
}

impl caruspex_equation::EquationValues for PackEquationValues<'_> {
    fn baro_psi(&self) -> Option<f64> {
        None
    }

    fn named(&self, name: &str) -> Option<caruspex_equation::EquationValue> {
        if !self.runtime.pack.signals.contains_key(name) {
            return None;
        }
        if let Some(&v) = self.runtime.overrides.get(name) {
            return v
                .is_finite()
                .then_some(caruspex_equation::EquationValue::Number(v));
        }
        if let Some(opt) = self.runtime.formula_values.get(name) {
            return opt.map(caruspex_equation::EquationValue::Number);
        }
        if self.runtime.pack.signals.contains_key(name) {
            let v = eval_named(name, &self.runtime.ctx(self.cur_t), 0);
            return v
                .is_finite()
                .then_some(caruspex_equation::EquationValue::Number(v));
        }
        None
    }

    fn previous_named(&self, name: &str) -> Option<caruspex_equation::EquationValue> {
        if !self.has_prev || !self.runtime.pack.signals.contains_key(name) {
            return None;
        }
        if let Some(&v) = self.runtime.overrides.get(name) {
            return v
                .is_finite()
                .then_some(caruspex_equation::EquationValue::Number(v));
        }
        if let Some(opt) = self.runtime.formula_prev_values.get(name) {
            return opt.map(caruspex_equation::EquationValue::Number);
        }
        if self.runtime.pack.signals.contains_key(name) {
            let v = eval_named(name, &self.runtime.ctx(self.prev_t), 0);
            return v
                .is_finite()
                .then_some(caruspex_equation::EquationValue::Number(v));
        }
        None
    }

    fn by_pid(&self, _pid: &str) -> Option<caruspex_equation::EquationValue> {
        None
    }

    fn knows(&self, name: &str) -> bool {
        self.runtime.pack.signals.contains_key(name)
    }
}

fn is_formula_signal(s: &Signal) -> Option<&caruspex_equation::TorqueEquation> {
    match s {
        Signal::Formula(eq) => Some(eq),
        Signal::Chain { base, .. } => is_formula_signal(base),
        _ => None,
    }
}

/// Topological order of formula signals by their current-step val{...}
/// dependencies (ignoring FEEDBACK previous-step references).
fn topological_formula_order(signals: &BTreeMap<String, Signal>) -> Vec<String> {
    let formula_names: Vec<String> = signals
        .iter()
        .filter_map(|(k, s)| is_formula_signal(s).map(|_| k.clone()))
        .collect();
    if formula_names.is_empty() {
        return Vec::new();
    }
    let mut visited = std::collections::BTreeSet::new();
    let mut order = Vec::with_capacity(formula_names.len());
    fn visit(
        name: &str,
        signals: &BTreeMap<String, Signal>,
        visited: &mut std::collections::BTreeSet<String>,
        order: &mut Vec<String>,
    ) {
        if !visited.insert(name.to_string()) {
            return;
        }
        fn signal_deps(sig: &Signal, out: &mut Vec<String>) {
            match sig {
                Signal::Formula(eq) => out.extend(eq.pack_signal_refs().0),
                Signal::Curve { input, .. } => out.push(input.clone()),
                Signal::Noise { input: Some(n), .. } | Signal::Slosh { input: Some(n), .. } => {
                    out.push(n.clone())
                }
                Signal::Hold { signal, .. } => out.push(signal.clone()),
                Signal::Steps {
                    base: Some(base), ..
                } => match base.as_ref() {
                    SignalOrName::Name(n) => out.push(n.clone()),
                    SignalOrName::Signal(s) => signal_deps(s, out),
                },
                Signal::If {
                    signal,
                    then,
                    otherwise,
                    ..
                } => {
                    out.push(signal.clone());
                    for branch in [then.as_ref(), otherwise.as_ref()] {
                        match branch {
                            SignalOrName::Name(n) => out.push(n.clone()),
                            SignalOrName::Signal(s) => signal_deps(s, out),
                        }
                    }
                }
                Signal::Math { args, .. } => {
                    for a in args {
                        match a {
                            SignalOrName::Name(n) => out.push(n.clone()),
                            SignalOrName::Signal(s) => signal_deps(s, out),
                        }
                    }
                }
                Signal::Chain { base, .. } => signal_deps(base, out),
                _ => {}
            }
        }
        if let Some(sig) = signals.get(name) {
            let mut deps = Vec::new();
            signal_deps(sig, &mut deps);
            for dep in deps {
                visit(&dep, signals, visited, order);
            }
            if is_formula_signal(sig).is_some() {
                order.push(name.to_string());
            }
        }
    }
    for name in &formula_names {
        visit(name, signals, &mut visited, &mut order);
    }
    order
}

#[cfg(test)]
mod formula_runtime_tests {
    use super::*;
    use crate::pack::load::parse_pack;

    #[test]
    fn formula_steps_are_independent_of_polling_rate() {
        let json = r#"{
            "format": 1,
            "id": "poll-indep",
            "protocol": 6,
            "step_s": 0.1,
            "signals": {
                "walk": { "formula": "FEEDBACK(val{walk}:10) + RANDOM('normal')" }
            },
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut fast = PackRuntime::new(pack.clone(), 42, 0.0);
        for i in 0..=10 {
            fast.advance_time(i as f64 * 0.1);
        }
        let mut slow = PackRuntime::new(pack, 42, 0.0);
        slow.advance_time(1.0);
        assert!((fast.signal("walk", 1.0) - slow.signal("walk", 1.0)).abs() < 1e-12);
    }

    #[test]
    fn timed_events_interleave_between_steps_and_invalid_gives_no_data() {
        let json = r#"{
            "format": 1,
            "id": "interleave",
            "protocol": 6,
            "step_s": 0.1,
            "signals": {
                "flag": 0,
                "sum": { "formula": "FEEDBACK(val{sum}:0) + val{flag}" },
                "bad": { "formula": "LN(-1)" }
            },
            "events": [
                { "at_s": 0.25, "set_signal": { "signal": "flag", "value": 1 } }
            ],
            "units": [
                {
                    "name": "ecm",
                    "request_header": "7E0",
                    "response_header": "7E8",
                    "mode01": {
                        "supported": ["00", "0C"],
                        "values": { "0C": { "signal": "bad", "encode": "u8" } }
                    }
                }
            ]
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 7, 0.0);
        rt.advance_time(0.4);
        assert_eq!(rt.signal("sum", 0.4), 2.0);
        let replies = rt.request(Protocol::Can11_500, &[0x07, 0xE0], &[0x01, 0x0C], 0.4);
        assert!(replies.is_empty(), "expected NO DATA, got {replies:?}");
    }
    #[test]
    fn transitive_formula_dependency_through_math_and_feedback_step0() {
        let json = r#"{
            "format": 1,
            "id": "topo-fb",
            "protocol": 6,
            "step_s": 0.1,
            "signals": {
                "c": 5,
                "z_first": { "formula": "val{mid} + 1" },
                "mid": { "math": { "op": "add", "args": ["a_leaf", 10] } },
                "a_leaf": { "formula": "FEEDBACK(val{a_leaf}:1) + 1" },
                "fb_const": { "formula": "FEEDBACK(val{c}:99)" }
            },
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 1, 0.0);
        rt.advance_time(0.0);
        // Step 0: a_leaf = 1 + 1 = 2, mid = 12, z_first = 13 (not stale!).
        assert_eq!(rt.signal("a_leaf", 0.0), 2.0);
        assert_eq!(rt.signal("z_first", 0.0), 13.0);
        // Step 0: FEEDBACK on non-formula signal c still uses start=99.
        assert_eq!(rt.signal("fb_const", 0.0), 99.0);
        rt.advance_time(0.1);
        // Step 1: a_leaf = 2 + 1 = 3, mid = 13, z_first = 14, fb_const = 5.
        assert_eq!(rt.signal("a_leaf", 0.1), 3.0);
        assert_eq!(rt.signal("z_first", 0.1), 14.0);
        assert_eq!(rt.signal("fb_const", 0.1), 5.0);
    }
}

#[cfg(test)]
mod event_formula_tests {
    use super::*;
    use crate::pack::load::parse_pack;

    #[test]
    fn event_when_skips_without_consuming_max_times_and_formula_action_evaluates() {
        let json = r#"{
            "format": 1,
            "id": "ev-when",
            "protocol": 6,
            "signals": {
                "gate": 0,
                "out": 0
            },
            "events": [
                {
                    "chance_per_request": 1.0,
                    "when": "val{gate} > 0",
                    "max_times": 1,
                    "set_signal": { "signal": "out", "value": "10 + RANDOM()" }
                },
                {
                    "at_s": "0.5 + 0.5",
                    "set_signal": { "signal": "gate", "value": 1 }
                }
            ],
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 123, 0.0);

        // Request at t=0.2: gate=0, so when is false; skipped and max_times not consumed.
        rt.on_request(0.2);
        assert_eq!(rt.signal("out", 0.2), 0.0);

        // Request at t=1.2: at_s="0.5 + 0.5" fired at 1.0 -> gate=1 -> when is true -> out in [10, 11).
        rt.on_request(1.2);
        let v = rt.signal("out", 1.2);
        assert!((10.0..11.0).contains(&v), "out={v}");
        assert!(rt.runtime_problems.is_empty());
    }

    #[test]
    fn invalid_event_formula_skips_action_and_reports_once() {
        let json = r#"{
            "format": 1,
            "id": "ev-invalid",
            "protocol": 6,
            "signals": { "out": 5 },
            "events": [
                {
                    "chance_per_request": 1.0,
                    "set_signal": { "signal": "out", "value": "LN(-1)" }
                }
            ],
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 1, 0.0);
        rt.on_request(0.1);
        rt.on_request(0.2);
        assert_eq!(rt.signal("out", 0.2), 5.0);
        assert_eq!(rt.runtime_problems.len(), 1);
    }

    #[test]
    fn at_s_events_fire_in_scheduled_time_order_and_keep_pack_order_on_ties() {
        let json = r#"{
            "format": 1,
            "id": "at-order",
            "protocol": 6,
            "step_s": 0.5,
            "signals": { "x": 0 },
            "events": [
                { "at_s": 0.3, "set_signal": { "signal": "x", "value": 2 } },
                { "at_s": 0.1, "set_signal": { "signal": "x", "value": 1 } }
            ],
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 1, 0.0);
        rt.advance_time(0.5);
        assert_eq!(rt.signal("x", 0.5), 2.0);
    }

    #[test]
    fn two_random_calls_in_same_formula_have_independent_streams_and_keep_until_works() {
        let json = r#"{
            "format": 1,
            "id": "streams-keep",
            "protocol": 6,
            "step_s": 0.1,
            "signals": {
                "trig": 0,
                "diff": { "formula": "RANDOM() - RANDOM()" },
                "held": { "formula": "KEEP(RANDOM():until=val{trig})" }
            },
            "events": [
                { "at_s": 0.25, "set_signal": { "signal": "trig", "value": 1 } }
            ],
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 99, 0.0);
        rt.advance_time(0.1);
        assert_ne!(rt.signal("diff", 0.1), 0.0);
        let h1 = rt.signal("held", 0.1);
        rt.advance_time(0.2);
        assert_eq!(rt.signal("held", 0.2), h1);
        rt.advance_time(0.3);
        let h3 = rt.signal("held", 0.3);
        assert_ne!(h3, h1);
    }

    #[test]
    fn rate_per_minute_with_when_and_disconnect_continuation() {
        let json = r#"{
            "format": 1,
            "id": "rpm-when",
            "protocol": 6,
            "step_s": 0.5,
            "signals": {
                "allow": 1,
                "walk": { "formula": "FEEDBACK(val{walk}:0) + 1" }
            },
            "events": [
                {
                    "rate_per_minute": 6000,
                    "when": "val{allow} > 0",
                    "max_times": 1,
                    "disconnect": { "seconds": "2 + RANDOM()" }
                }
            ],
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 7, 0.0);
        assert!(rt.lost(1.0));
        assert!(!rt.lost(5.0));
        assert_eq!(rt.signal("walk", 5.0), 11.0);
    }

    #[test]
    fn missing_signal_returns_no_value_across_runtime_call_sites() {
        let json = r#"{
            "format": 1,
            "id": "no-val-sites",
            "protocol": 6,
            "battery_volts": { "signal": "missing_batt", "offset": 0.0 },
            "signals": {
                "missing_batt": { "formula": "LN(-1)" },
                "missing_m06": { "formula": "LN(-1)" },
                "missing_phase": { "formula": "LN(-1)" },
                "missing_clock": { "formula": "LN(-1)" }
            },
            "units": [
                {
                    "name": "ECM",
                    "request_header": "7E0",
                    "response_header": "7E8",
                    "mode01": {
                        "supported": ["01", "41"],
                        "values": {}
                    },
                    "diagnostics": {
                        "clock": "missing_clock",
                        "phase_signal": "missing_phase",
                        "readiness": {
                            "supported": "07FF",
                            "incomplete_before_clear": "00",
                            "drive_cycle_supported": "FF",
                            "drive_cycle_incomplete_before_clear": "00",
                            "complete_after_s": { "catalyst": 10.0 }
                        },
                        "mode06": [
                            {
                                "mid": "01",
                                "records": [
                                    { "tid": "01", "uas": "01", "value": "missing_m06", "min": 0, "max": 100 }
                                ]
                            }
                        ]
                    }
                }
            ],
            "j1939": {
                "bitrate_kbit": 250,
                "nodes": [
                    {
                        "name": "ECU",
                        "address": "00",
                        "identity": "000000003E042000",
                        "pgns": {
                            "FEE5": {
                                "fields": [
                                    { "signal": "missing_m06", "bytes": 4, "scale": 0.05, "offset": 0.0, "endian": "little" }
                                ]
                            }
                        }
                    }
                ]
            }
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 1, 0.0);
        rt.advance_time(1.0);

        // Unknown signal returns NaN, never 0.
        assert!(rt.signal("does_not_exist", 1.0).is_nan());
        // Battery voltage with missing signal returns None (ATRV answers "?").
        assert_eq!(rt.battery_volts(1.0), None);
        // Mode 06 with missing signal returns no data.
        assert!(
            rt.request(Protocol::Can11_500, &[0x07, 0xE0], &[0x06, 0x01], 1.0)
                .is_empty()
        );
        // Mode 01 [0141] with missing clock/phase returns no data.
        assert!(
            rt.request(Protocol::Can11_500, &[0x07, 0xE0], &[0x01, 0x41], 1.0)
                .is_empty()
        );
        // After clear, Mode 01 [0101] with missing clock returns no data.
        rt.clear_unit(0, 1.0);
        assert!(
            rt.request(Protocol::Can11_500, &[0x07, 0xE0], &[0x01, 0x01], 2.0)
                .is_empty()
        );
        // J1939 request for PGN FEE5 whose field has no value is answered the
        // way a real ECU answers a PGN it cannot supply: one Acknowledgment
        // (PGN E800) with control byte 1 (NACK), group function 0xFF, the
        // requester address and the requested PGN (SAE J1939-21), and no data
        // frame carrying a made-up value.
        let req_id = 0x18EA00F9u32;
        let frames = rt.j1939_on_frame(req_id, &[0xE5, 0xFE, 0x00], 1000);
        assert_eq!(frames.len(), 1, "expected one NACK frame, got {frames:?}");
        assert_eq!(
            frames[0].id & 0x00FF_FF00,
            0x00E8_FF00,
            "not a global Acknowledgment: {frames:?}"
        );
        assert_eq!(
            frames[0].data,
            [0x01, 0xFF, 0xFF, 0xFF, 0xF9, 0xE5, 0xFE, 0x00]
        );
    }
}
