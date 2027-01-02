//! The runtime of a vehicle pack: requests, signals and events.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::j1939::J1939Runtime;
use super::model::*;

fn eq_cost_key(eq: &caruspex_equation::TorqueEquation) -> String {
    format!("formula {}", eq.text())
}

use super::random::{derive, unit_at};
use super::schedule::{FuelScheduleRuntime, ScheduleGroundTruth};
use super::signal::{
    DiagClearState, FormulaValues, SignalCtx, encode_fields, encode_value, eval_cmp, eval_named,
    nested_slot_name,
};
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
    /// Formula signals evaluated every step, each with the `pid_key` it has
    /// without folding, so over-time state and draws keep their keys.
    formula_steps: Vec<FormulaStep>,
    formula_index: HashMap<String, usize>,
    /// Formula signals folded into their readers. They are not evaluated every
    /// step; a direct read evaluates them for the last evaluated step.
    folded_formulas: BTreeMap<String, FoldedFormula>,
    formula_state: caruspex_equation::EquationState,
    formula_values: Vec<Option<f64>>,
    formula_prev_values: Vec<Option<f64>>,
    /// Text of a formula or chain end, with the number it carries. The numeric
    /// vectors above keep only that number for numeric consumers.
    formula_texts: Vec<Option<caruspex_equation::EquationValue>>,
    formula_prev_texts: Vec<Option<caruspex_equation::EquationValue>>,
    formula_changed: Vec<bool>,
    last_step: Option<i64>,
    /// Set when a simulation step starts, so readers during that step see
    /// its stored chain-end values, including missing values.
    chain_sample_step: Option<i64>,
    pub disconnected_until: f64,
    pub cable_off: bool,
    /// The connection saw the pack disconnect, so the run may continue after
    /// the reconnect.
    pub ended_by_pack_disconnect: bool,
    pub pending_raw: Vec<String>,
    pub runtime_problems: std::cell::RefCell<Vec<String>>,
    /// Formulas that already reported a costly distribution call at run time.
    cost_warned: std::cell::RefCell<std::collections::BTreeSet<String>>,
    pending_cost_warnings: std::cell::RefCell<Vec<String>>,
    pub opened_protocol: Option<Protocol>,
    pub bus_init_sent: bool,
    held_extended: Vec<[u8; 8]>,
    j1939: Option<J1939Runtime>,
    pub service: Option<crate::DemoService>,
    engine_start: f64,
}

/// When a formula signal can reuse its previous step value unchanged.
#[derive(Clone, Debug)]
enum SkipKind {
    Always,
    Pure { deps: Vec<usize> },
    KeepRun,
    KeepUntilSignals { conds: Vec<usize> },
    FeedbackSignal { src: usize },
}

/// An enclosing `if` signal condition guarding a nested inline formula.
#[derive(Clone, Debug)]
struct IfGuard {
    signal: String,
    op: CmpOp,
    value: f64,
    expect_true: bool,
}

/// Precomputed per-step evaluation entry for one active formula signal (named
/// or nested inside an inline signal).
/// One compiled chain stage owned by a stored `FormulaStep`.
#[derive(Clone, Debug)]
struct RuntimePackStage {
    spec: caruspex_equation::ChainStage,
    formula: caruspex_equation::chains::CompiledStageFormula,
    helpers: Vec<(String, caruspex_equation::chains::CompiledStageFormula)>,
    seed: u64,
}

#[derive(Clone, Debug)]
struct FormulaStep {
    name: String,
    pid_key: i32,
    seed: u64,
    eq: Option<caruspex_equation::TorqueEquation>,
    base_signal: Option<Signal>,
    stages: Vec<RuntimePackStage>,
    skip: SkipKind,
    guards: Vec<IfGuard>,
}

/// A formula signal folded into its single reader.
#[derive(Clone, Debug)]
struct FoldedFormula {
    eq: caruspex_equation::TorqueEquation,
    seed: u64,
    pid_key: i32,
}

/// Reads `CARUSPEX_DEMO_FOLDING`: unset, empty or `1` folds single-use
/// formula signals into their readers, `0` keeps every formula signal.
pub fn folding_enabled_from_env() -> Result<bool, String> {
    parse_folding_env(std::env::var("CARUSPEX_DEMO_FOLDING"))
}

/// Parses the value of `CARUSPEX_DEMO_FOLDING`.
fn parse_folding_env(val: Result<String, std::env::VarError>) -> Result<bool, String> {
    match val {
        Err(std::env::VarError::NotPresent) => Ok(true),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err("CARUSPEX_DEMO_FOLDING is not valid UTF-8; expected 0 or 1".to_string())
        }
        Ok(s) => match s.trim() {
            "" | "1" => Ok(true),
            "0" => Ok(false),
            other => Err(format!(
                "invalid CARUSPEX_DEMO_FOLDING value {other:?}; expected 0 or 1"
            )),
        },
    }
}

impl PackRuntime {
    pub fn new(pack: Arc<VehiclePack>, seed: u64, engine_start: f64) -> Self {
        let (fold, problem) = match folding_enabled_from_env() {
            Ok(fold) => (fold, None),
            Err(problem) => (true, Some(problem)),
        };
        let rt = Self::new_with_folding(pack, seed, engine_start, fold);
        if let Some(problem) = problem {
            rt.runtime_problems.borrow_mut().push(problem);
        }
        rt
    }

    /// Like [`PackRuntime::new`], with folding chosen by the caller instead of
    /// by `CARUSPEX_DEMO_FOLDING`.
    pub fn new_with_folding(
        pack: Arc<VehiclePack>,
        seed: u64,
        engine_start: f64,
        fold: bool,
    ) -> Self {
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
        let all_formulas = collect_all_formulas(&pack.signals);
        let unfolded_order = topological_formula_order(&pack.signals, &all_formulas);
        let formula_seeds: BTreeMap<String, u64> = unfolded_order
            .iter()
            .map(|name| {
                (
                    name.clone(),
                    derive(seed, "signal", &format!("{}:{}", pack.id, name), 0),
                )
            })
            .collect();
        let (formula_order, mut formula_eqs, folded_formulas) =
            build_formula_plan(&pack, &all_formulas, &unfolded_order, &formula_seeds, fold);
        let formula_index: HashMap<String, usize> = formula_order
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (name.clone(), i))
            .collect();
        let mut next_stage_key: i32 = 1_000_000;
        let formula_steps: Vec<FormulaStep> = formula_order
            .into_iter()
            .filter_map(|(name, pid_key)| {
                let collected = all_formulas.get(&name)?;
                let eq = formula_eqs.remove(&name);
                let base_signal = collected.base_signal.cloned();
                if eq.is_none() && base_signal.is_none() {
                    return None;
                }
                let step_seed = formula_seeds.get(&name).copied().unwrap_or(seed);
                let stages: Vec<RuntimePackStage> = collected
                    .stages
                    .iter()
                    .enumerate()
                    .map(|(s_idx, st)| {
                        let f_key = next_stage_key;
                        next_stage_key += 1;
                        let helpers = st
                            .helpers
                            .iter()
                            .map(|(h_name, h_eq)| {
                                let h_key = next_stage_key;
                                next_stage_key += 1;
                                (
                                    h_name.clone(),
                                    caruspex_equation::chains::CompiledStageFormula {
                                        equation: h_eq.clone(),
                                        state_key: h_key,
                                    },
                                )
                            })
                            .collect();
                        let st_seed = st.seed.unwrap_or_else(|| {
                            derive(
                                seed,
                                "signal_stage",
                                &format!("{}:{}:{}", pack.id, name, s_idx),
                                s_idx,
                            )
                        });
                        RuntimePackStage {
                            spec: st.spec.clone(),
                            formula: caruspex_equation::chains::CompiledStageFormula {
                                equation: st.equation.clone(),
                                state_key: f_key,
                            },
                            helpers,
                            seed: st_seed,
                        }
                    })
                    .collect();
                let guards = collected.guards.clone();
                let skip = if guards.is_empty() && stages.is_empty() {
                    eq.as_ref()
                        .map_or(SkipKind::Always, |e| classify_skip(e, &formula_index))
                } else {
                    SkipKind::Always
                };
                Some(FormulaStep {
                    name,
                    pid_key,
                    seed: step_seed,
                    eq,
                    base_signal,
                    stages,
                    skip,
                    guards,
                })
            })
            .collect();
        let n_steps = formula_steps.len();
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
            formula_steps,
            formula_index,
            folded_formulas,
            formula_state: caruspex_equation::EquationState::new(),
            formula_values: vec![None; n_steps],
            formula_prev_values: vec![None; n_steps],
            formula_texts: vec![None; n_steps],
            formula_prev_texts: vec![None; n_steps],
            formula_changed: vec![true; n_steps],
            last_step: None,
            chain_sample_step: None,
            disconnected_until: f64::NEG_INFINITY,
            cable_off: false,
            ended_by_pack_disconnect: false,
            pending_raw: Vec::new(),
            runtime_problems: std::cell::RefCell::new(runtime_problems),
            cost_warned: std::cell::RefCell::new(std::collections::BTreeSet::new()),
            pending_cost_warnings: std::cell::RefCell::new(Vec::new()),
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
            formula_values: FormulaValues {
                index: &self.formula_index,
                values: &self.formula_values,
                texts: &self.formula_texts,
                sampling: Some(super::signal::ChainSampling {
                    pack_id: &self.pack.id,
                    step_s: self.pack.step_s,
                    step: self.chain_sample_step,
                }),
            },
            curves: &self.pack.curves,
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
                encode: Encode::Ascii,
            } => {
                let mut out = prefix.clone();
                match self.signal_value(signal, t)? {
                    caruspex_equation::EquationValue::Text { text, .. } => {
                        out.extend(text.into_bytes())
                    }
                    caruspex_equation::EquationValue::Number(n) => {
                        out.extend(encode_value(n, Encode::Ascii))
                    }
                }
                Some(out)
            }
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
            let formula_values = FormulaValues {
                index: &self.formula_index,
                values: &self.formula_values,
                texts: &self.formula_texts,
                sampling: Some(super::signal::ChainSampling {
                    pack_id: &self.pack.id,
                    step_s: self.pack.step_s,
                    step: self.chain_sample_step,
                }),
            };
            let signal_sequences = &self.signal_sequences;
            let diag_clear = &self.diag_clear;
            let schedule = self.schedule.as_ref();
            let service = self.service.as_ref();
            rt.on_frame(cfg, frame_id, data, at_ms, |reply, t| {
                let ctx = SignalCtx {
                    t,
                    request_count,
                    seed,
                    engine_start,
                    overrides,
                    formula_values,
                    curves: &pack.curves,
                    signals: &pack.signals,
                    signal_sequences,
                    schedule,
                    units: &pack.units,
                    diag_clear,
                    j1939: Some(&dm_snap),
                    service,
                    condition: pack.condition,
                };
                let eval = |name: &str| eval_named(name, &ctx, 0);
                let eval_ascii = |name: &str| -> Option<Vec<u8>> {
                    match super::signal::eval_named_value(name, &ctx, 0)? {
                        caruspex_equation::EquationValue::Text { text, .. } => {
                            Some(text.into_bytes())
                        }
                        caruspex_equation::EquationValue::Number(n) => {
                            Some(encode_value(n, Encode::Ascii))
                        }
                    }
                };
                fn render_j1939_with(
                    reply: &Reply,
                    eval: &impl Fn(&str) -> f64,
                    eval_ascii: &impl Fn(&str) -> Option<Vec<u8>>,
                ) -> Option<Vec<u8>> {
                    match reply {
                        Reply::Bytes(b) | Reply::Negative(b) => Some(b.clone()),
                        Reply::NoData | Reply::None | Reply::Lines(_) => None,
                        Reply::Signal {
                            prefix,
                            signal,
                            encode: Encode::Ascii,
                        } => {
                            let mut out = prefix.clone();
                            out.extend(eval_ascii(signal)?);
                            Some(out)
                        }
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
                render_j1939_with(reply, &eval, &eval_ascii)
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

    /// Number of formula signals folded into their readers.
    pub fn folded_signal_count(&self) -> usize {
        self.folded_formulas.len()
    }

    /// Value of a folded formula signal for the last evaluated step, as if it
    /// had been stored then. `None` when it had no value, or before step 0.
    fn folded_value(&self, name: &str) -> Option<f64> {
        self.folded_carried_value(name)
            .and_then(|v| v.number())
            .filter(|n| n.is_finite())
    }

    fn folded_carried_value(&self, name: &str) -> Option<caruspex_equation::EquationValue> {
        let folded = self.folded_formulas.get(name)?;
        let step = self.last_step?;
        let step_t = step as f64 * self.pack.step_s;
        let prev_t = ((step - 1).max(0) as f64) * self.pack.step_s;
        let adapter = PackEquationValues {
            runtime: self,
            cur_t: step_t,
            prev_t,
            has_prev: step > 0,
        };
        let value = folded
            .eq
            .value_for_pack(
                &adapter,
                None,
                folded.pid_key,
                step_t,
                &self.pack.curves,
                caruspex_equation::PackEvalContext {
                    stream_seed: folded.seed,
                    counter: step.max(0) as u64,
                },
            )
            .ok()
            .and_then(super::signal::pack_value);
        self.note_cost_warnings(name);
        value
    }

    /// The number or text of a signal. A text keeps the number it carries.
    pub fn signal_value(&self, name: &str, t: f64) -> Option<caruspex_equation::EquationValue> {
        if self.folded_formulas.contains_key(name) && !self.overrides.contains_key(name) {
            return self.folded_carried_value(name);
        }
        super::signal::eval_named_value(name, &self.ctx(t), 0)
    }

    pub fn signal(&self, name: &str, t: f64) -> f64 {
        if self.folded_formulas.contains_key(name) && !self.overrides.contains_key(name) {
            return self.folded_value(name).unwrap_or(f64::NAN);
        }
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
        let value = eq
            .value_for_pack(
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
            .filter(|n| n.is_finite());
        self.note_cost_warnings(&eq_cost_key(eq));
        value
    }

    fn note_cost_warnings(&self, formula: &str) {
        let hits = caruspex_equation::take_pack_cost_warnings();
        if hits.is_empty() {
            return;
        }
        let mut warned = self.cost_warned.borrow_mut();
        if !warned.insert(formula.to_string()) {
            return;
        }
        let mut pending = self.pending_cost_warnings.borrow_mut();
        for hit in hits {
            pending.push(format!("{formula}: {hit}"));
        }
        drop(pending);
        drop(warned);
        self.flush_cost_warnings();
    }

    fn flush_cost_warnings(&self) {
        let pending = std::mem::take(&mut *self.pending_cost_warnings.borrow_mut());
        self.runtime_problems.borrow_mut().extend(pending);
    }

    fn report_event_problem_once(&mut self, index: usize, field: &str) {
        if !self.events[index].reported_invalid {
            self.events[index].reported_invalid = true;
            self.runtime_problems.borrow_mut().push(format!(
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
                    self.units[i].delay_ms = m.clamp(0.0, super::load::MAX_DELAY_MS);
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

    /// Returns the earliest scheduled simulator event strictly after `t`
    /// (or at `t` if an `AtS` event has not yet fired).
    pub fn next_event_after(&self, t: f64) -> Option<f64> {
        fn update_min(best: &mut Option<f64>, at: f64, t: f64, inclusive: bool) {
            if at.is_finite() && (if inclusive { at >= t } else { at > t }) {
                *best = Some(match *best {
                    Some(cur) => cur.min(at),
                    None => at,
                });
            }
        }
        let mut best: Option<f64> = None;

        for (i, event) in self.pack.events.iter().enumerate() {
            if self.events[i].done {
                continue;
            }
            match event.trigger {
                Trigger::AtS(_) => {
                    if let Some(at) = self.events[i].at_s {
                        update_min(&mut best, at, t, true);
                    }
                }
                Trigger::RatePerMinute(_) => {
                    let next_tick = ((self.processed_second + 1) as f64).max(event.after_s);
                    if next_tick < event.before_s {
                        update_min(&mut best, next_tick, t, false);
                    }
                }
                Trigger::AtRequest(_) | Trigger::ChancePerRequest(_) => {}
            }
        }

        if self.disconnected_until.is_finite() {
            update_min(&mut best, self.disconnected_until, t, false);
        }

        fn scan_steps(sig: &Signal, t: f64, best: &mut Option<f64>) {
            match sig {
                Signal::Steps { base, steps } => {
                    if let Some(b) = base
                        && let SignalOrName::Signal(inner) = b.as_ref()
                    {
                        scan_steps(inner, t, best);
                    }
                    for &(at_s, _) in steps {
                        update_min(best, at_s, t, false);
                    }
                }
                Signal::Chain {
                    base, step_times, ..
                } => {
                    scan_steps(base, t, best);
                    for &at_s in step_times {
                        update_min(best, at_s, t, false);
                    }
                }
                _ => {}
            }
        }
        for sig in self.pack.signals.values() {
            scan_steps(sig, t, &mut best);
        }

        best
    }

    /// Evaluates every signal in the pack at time `t` without incrementing
    /// `request_count`, for test assertions.
    pub fn ground_truth(&mut self, t: f64) -> BTreeMap<String, f64> {
        self.advance_time(t);
        let mut out = BTreeMap::new();
        let ctx = self.ctx(t);
        for name in self.pack.signals.keys() {
            out.insert(name.clone(), eval_named(name, &ctx, 0));
        }
        out
    }

    /// Sets a signal override directly (used by the test harness).
    pub fn set_signal_override(&mut self, signal: String, value: f64) {
        self.overrides.insert(signal, value);
    }

    /// Saves the over-time equation state of every active formula slot (named
    /// and nested), keyed by its stable slot name.
    pub fn save_formula_state(&self, now: f64) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for (name, &idx) in &self.formula_index {
            if let Some(saved) = self
                .formula_state
                .save(self.formula_steps[idx].pid_key, now)
            {
                out.insert(name.clone(), saved);
            }
        }
        out
    }

    /// Restores saved equation state produced by [`Self::save_formula_state`]
    /// into matching formula slots. Returns false if any entry fails to
    /// restore.
    pub fn restore_formula_state(
        &mut self,
        saved: &BTreeMap<String, String>,
        now: f64,
        gap: f64,
    ) -> bool {
        let mut ok = true;
        for (name, text) in saved {
            let Some(&idx) = self.formula_index.get(name) else {
                ok = false;
                continue;
            };
            if !self
                .formula_state
                .restore(self.formula_steps[idx].pid_key, text, now, gap)
            {
                ok = false;
            }
        }
        ok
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
    /// Signals whose inputs and trigger conditions are bit-identical to the
    /// previous step reuse their previous value without re-evaluating.
    fn eval_formula_step(&mut self, step: i64, step_t: f64) {
        self.chain_sample_step = Some(step);
        std::mem::swap(&mut self.formula_prev_values, &mut self.formula_values);
        std::mem::swap(&mut self.formula_prev_texts, &mut self.formula_texts);
        let prev_t = ((step - 1).max(0) as f64) * self.pack.step_s;
        let no_overrides = self.overrides.is_empty();
        for idx in 0..self.formula_steps.len() {
            let prev_val = self.formula_prev_values[idx];
            // J1 untaken-branch rule for nested formulas inside `if` signals:
            // when any enclosing `if` does not select this branch, do not
            // evaluate or advance the formula's state on this step.
            if !self.formula_steps[idx].guards.is_empty() {
                let ctx = self.ctx(step_t);
                let taken = self.formula_steps[idx].guards.iter().all(|g| {
                    let lhs = eval_named(&g.signal, &ctx, 0);
                    lhs.is_finite() && eval_cmp(lhs, g.op, g.value) == g.expect_true
                });
                if !taken {
                    self.formula_values[idx] = None;
                    self.formula_texts[idx] = None;
                    self.formula_changed[idx] =
                        prev_val.is_some() || self.formula_prev_texts[idx].is_some();
                    continue;
                }
            }
            let prev_text = self.formula_prev_texts[idx].clone();
            let prev_present = prev_val.is_some() || prev_text.is_some();
            let can_skip = no_overrides
                && match &self.formula_steps[idx].skip {
                    SkipKind::Always => false,
                    SkipKind::Pure { deps } => {
                        step >= 2 && !deps.iter().any(|&d| self.formula_changed[d])
                    }
                    SkipKind::KeepRun => step >= 1 && prev_present,
                    SkipKind::KeepUntilSignals { conds } => {
                        step >= 2
                            && prev_present
                            && conds.iter().all(|&c| {
                                self.formula_prev_values[c] == Some(0.0)
                                    && self.formula_values[c] == Some(0.0)
                            })
                    }
                    SkipKind::FeedbackSignal { src } => {
                        step >= 2
                            && (self.formula_prev_values[*src].is_some()
                                || self.formula_prev_texts[*src].is_some())
                            && prev_val.map(f64::to_bits)
                                == self.formula_prev_values[*src].map(f64::to_bits)
                            && prev_text == self.formula_prev_texts[*src]
                    }
                };
            if can_skip {
                self.formula_values[idx] = prev_val;
                self.formula_texts[idx] = prev_text;
                self.formula_changed[idx] = false;
                continue;
            }
            let mut state = std::mem::take(&mut self.formula_state);
            let pid_key = self.formula_steps[idx].pid_key;
            let seed = self.formula_steps[idx].seed;
            let counter = step.max(0) as u64;
            let mut result = if let Some(eq) = &self.formula_steps[idx].eq {
                let adapter = PackEquationValues {
                    runtime: self,
                    cur_t: step_t,
                    prev_t,
                    has_prev: step > 0,
                };
                let res = eq.value_for_pack(
                    &adapter,
                    Some(&mut state),
                    pid_key,
                    step_t,
                    &self.pack.curves,
                    caruspex_equation::PackEvalContext {
                        stream_seed: seed,
                        counter,
                    },
                );
                res.ok().and_then(super::signal::pack_value)
            } else if let Some(base_sig) = &self.formula_steps[idx].base_signal {
                let ctx = self.ctx(step_t);
                let name = &self.formula_steps[idx].name;
                super::signal::eval_signal_value_at(base_sig, name, name, 0, &ctx, 0)
            } else {
                None
            };
            if !self.formula_steps[idx].stages.is_empty() {
                let adapter = PackEquationValues {
                    runtime: self,
                    cur_t: step_t,
                    prev_t,
                    has_prev: step > 0,
                };
                let mut carried = match result.take() {
                    Some(v) => caruspex_equation::ChainValue::Value(v),
                    None => caruspex_equation::ChainValue::Missing,
                };
                for stage in &self.formula_steps[idx].stages {
                    if !stage.spec.enabled {
                        continue;
                    }
                    carried = caruspex_equation::chains::eval_pack_formula_stage(
                        &stage.spec,
                        &stage.formula,
                        &stage.helpers,
                        carried.input(),
                        &adapter,
                        Some(&mut state),
                        step_t,
                        &self.pack.curves,
                        caruspex_equation::PackEvalContext {
                            stream_seed: stage.seed,
                            counter,
                        },
                    );
                }
                result = carried.input().and_then(super::signal::pack_value);
            }
            let val = result
                .as_ref()
                .and_then(caruspex_equation::EquationValue::number)
                .filter(|n| n.is_finite());
            let text =
                result.filter(|v| matches!(v, caruspex_equation::EquationValue::Text { .. }));
            let formula_name = self.formula_steps[idx].name.clone();
            self.note_cost_warnings(&formula_name);
            self.formula_state = state;
            self.formula_values[idx] = val;
            self.formula_changed[idx] =
                val.map(f64::to_bits) != prev_val.map(f64::to_bits) || text != prev_text;
            self.formula_texts[idx] = text;
        }
    }

    /// Advance run time to t, interleaving timed events in time order between
    /// fixed simulation steps.
    pub fn advance_time(&mut self, t: f64) {
        if self.formula_steps.is_empty() {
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
        if self.formula_steps.is_empty() {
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
                    formula_values: FormulaValues {
                        index: &this.formula_index,
                        values: &this.formula_values,
                        texts: &this.formula_texts,
                        sampling: Some(super::signal::ChainSampling {
                            pack_id: &this.pack.id,
                            step_s: this.pack.step_s,
                            step: this.chain_sample_step,
                        }),
                    },
                    signals: &this.pack.signals,
                    curves: &self.pack.curves,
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
            Reply::Signal {
                prefix,
                signal,
                encode: Encode::Ascii,
            } => {
                if !self.pack.signals.contains_key(signal) {
                    return None;
                }
                let carried = if let Some(ov) = extra {
                    if let Some(&v) = ov.get(signal) {
                        super::signal::pack_value(caruspex_equation::EquationValue::Number(v))
                    } else {
                        let mut merged = self.overrides.clone();
                        for (k, &v) in ov {
                            merged.insert(k.clone(), v);
                        }
                        let mut ctx = self.ctx(t);
                        ctx.overrides = &merged;
                        super::signal::eval_named_value(signal, &ctx, 0)
                    }
                } else {
                    self.signal_value(signal, t)
                };
                let mut out = prefix.clone();
                match carried? {
                    caruspex_equation::EquationValue::Text { text, .. } => {
                        out.extend(text.into_bytes())
                    }
                    caruspex_equation::EquationValue::Number(n) => {
                        out.extend(encode_value(n, Encode::Ascii))
                    }
                }
                Some(Rendered::Payload(out))
            }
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

fn carried_value(
    number: Option<f64>,
    text: &Option<caruspex_equation::EquationValue>,
) -> Option<caruspex_equation::EquationValue> {
    text.clone()
        .or_else(|| number.map(caruspex_equation::EquationValue::Number))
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
        if let Some(&idx) = self.runtime.formula_index.get(name) {
            if let Some(sig) = self.runtime.pack.signals.get(name) {
                let ctx = self.runtime.ctx(self.cur_t);
                if super::signal::chain_reads_at_other_time(
                    ctx.formula_values.sampling,
                    self.cur_t,
                    sig,
                ) {
                    return super::signal::eval_named_value(name, &ctx, 0);
                }
            }
            return carried_value(
                self.runtime.formula_values[idx],
                &self.runtime.formula_texts[idx],
            );
        }
        if self.runtime.folded_formulas.contains_key(name) {
            return self.runtime.folded_carried_value(name);
        }
        if self.runtime.pack.signals.contains_key(name) {
            return super::signal::eval_named_value(name, &self.runtime.ctx(self.cur_t), 0);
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
        if let Some(&idx) = self.runtime.formula_index.get(name) {
            return carried_value(
                self.runtime.formula_prev_values[idx],
                &self.runtime.formula_prev_texts[idx],
            );
        }
        if self.runtime.pack.signals.contains_key(name) {
            return super::signal::eval_named_value(name, &self.runtime.ctx(self.prev_t), 0);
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

fn is_stored_signal(s: &Signal) -> bool {
    match s {
        Signal::Formula(_) => true,
        Signal::Chain { base, stages, .. } => {
            is_stored_signal(base) || stages.iter().any(PackChainStage::uses_state_or_random)
        }
        _ => false,
    }
}

struct CollectedFormula<'a> {
    eq: Option<&'a caruspex_equation::TorqueEquation>,
    base_signal: Option<&'a Signal>,
    stages: &'a [PackChainStage],
    guards: Vec<IfGuard>,
}

/// Collects every stored signal (named or nested inline formula, or chain
/// wrapping a formula / stateful-or-random stage), keyed by its deterministic
/// slot name.
fn collect_all_formulas(
    signals: &BTreeMap<String, Signal>,
) -> BTreeMap<String, CollectedFormula<'_>> {
    fn walk<'a>(
        sig: &'a Signal,
        slot: &str,
        guards: &mut Vec<IfGuard>,
        out: &mut BTreeMap<String, CollectedFormula<'a>>,
    ) {
        match sig {
            Signal::Formula(eq) => {
                out.insert(
                    slot.to_string(),
                    CollectedFormula {
                        eq: Some(eq),
                        base_signal: None,
                        stages: &[],
                        guards: guards.clone(),
                    },
                );
                return;
            }
            Signal::Chain { base, stages, .. } if is_stored_signal(sig) => {
                if let Some(eq) = is_formula_signal(base) {
                    out.insert(
                        slot.to_string(),
                        CollectedFormula {
                            eq: Some(eq),
                            base_signal: None,
                            stages: stages.as_slice(),
                            guards: guards.clone(),
                        },
                    );
                } else {
                    // Walk base first in case it contains nested inline formulas.
                    walk(base, slot, guards, out);
                    out.insert(
                        slot.to_string(),
                        CollectedFormula {
                            eq: None,
                            base_signal: Some(base.as_ref()),
                            stages: stages.as_slice(),
                            guards: guards.clone(),
                        },
                    );
                }
                return;
            }
            _ => {}
        }
        match sig {
            Signal::Chain { base, .. } => walk(base, slot, guards, out),
            Signal::Steps { base: Some(b), .. } => {
                if let SignalOrName::Signal(inner) = b.as_ref() {
                    let child = nested_slot_name(slot, "steps.base");
                    walk(inner, &child, guards, out);
                }
            }
            Signal::If {
                signal,
                op,
                value,
                then,
                otherwise,
            } => {
                if let SignalOrName::Signal(inner) = then.as_ref() {
                    guards.push(IfGuard {
                        signal: signal.clone(),
                        op: *op,
                        value: *value,
                        expect_true: true,
                    });
                    let child = nested_slot_name(slot, "if.then");
                    walk(inner, &child, guards, out);
                    guards.pop();
                }
                if let SignalOrName::Signal(inner) = otherwise.as_ref() {
                    guards.push(IfGuard {
                        signal: signal.clone(),
                        op: *op,
                        value: *value,
                        expect_true: false,
                    });
                    let child = nested_slot_name(slot, "if.else");
                    walk(inner, &child, guards, out);
                    guards.pop();
                }
            }
            Signal::Math { args, .. } => {
                for (i, arg) in args.iter().enumerate() {
                    if let SignalOrName::Signal(inner) = arg {
                        let child = nested_slot_name(slot, &format!("math.{i}"));
                        walk(inner, &child, guards, out);
                    }
                }
            }
            _ => {}
        }
    }
    let mut out = BTreeMap::new();
    let mut guards = Vec::new();
    for (name, sig) in signals {
        walk(sig, name, &mut guards, &mut out);
    }
    out
}

fn signal_deps(sig: &Signal, slot: &str, out: &mut Vec<String>) {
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
            SignalOrName::Signal(s) => {
                let child = nested_slot_name(slot, "steps.base");
                if is_stored_signal(s) {
                    out.push(child);
                } else {
                    signal_deps(s, &child, out);
                }
            }
        },
        Signal::If {
            signal,
            then,
            otherwise,
            ..
        } => {
            out.push(signal.clone());
            for (branch, seg) in [(then.as_ref(), "if.then"), (otherwise.as_ref(), "if.else")] {
                match branch {
                    SignalOrName::Name(n) => out.push(n.clone()),
                    SignalOrName::Signal(s) => {
                        let child = nested_slot_name(slot, seg);
                        if is_stored_signal(s) {
                            out.push(child);
                        } else {
                            signal_deps(s, &child, out);
                        }
                    }
                }
            }
        }
        Signal::Math { args, .. } => {
            for (i, a) in args.iter().enumerate() {
                match a {
                    SignalOrName::Name(n) => out.push(n.clone()),
                    SignalOrName::Signal(s) => {
                        let child = nested_slot_name(slot, &format!("math.{i}"));
                        if is_stored_signal(s) {
                            out.push(child);
                        } else {
                            signal_deps(s, &child, out);
                        }
                    }
                }
            }
        }
        Signal::Chain { base, stages, .. } => {
            signal_deps(base, slot, out);
            for st in stages {
                out.extend(st.external_signal_refs());
            }
        }
        _ => {}
    }
}

/// Topological order of formula signals (named and nested) by their
/// current-step val references and enclosing if guard dependencies (ignoring
/// FEEDBACK previous-step references). The walk is iterative, so a long
/// chain does not grow the call stack.
fn topological_formula_order(
    signals: &BTreeMap<String, Signal>,
    formulas: &BTreeMap<String, CollectedFormula<'_>>,
) -> Vec<String> {
    if formulas.is_empty() {
        return Vec::new();
    }
    fn deps_of(
        name: &str,
        signals: &BTreeMap<String, Signal>,
        formulas: &BTreeMap<String, CollectedFormula<'_>>,
    ) -> Vec<String> {
        let mut deps = Vec::new();
        if let Some(f) = formulas.get(name) {
            if let Some(eq) = f.eq {
                deps.extend(eq.pack_signal_refs().0);
            }
            if let Some(base_sig) = f.base_signal {
                signal_deps(base_sig, name, &mut deps);
            }
            for st in f.stages {
                deps.extend(st.external_signal_refs());
            }
            for g in &f.guards {
                deps.push(g.signal.clone());
            }
        } else if let Some(sig) = signals.get(name) {
            signal_deps(sig, name, &mut deps);
        }
        deps
    }
    let mut visited = std::collections::BTreeSet::new();
    let mut order = Vec::with_capacity(formulas.len());
    for start in formulas.keys() {
        if visited.contains(start) {
            continue;
        }
        let mut stack: Vec<(String, bool)> = vec![(start.clone(), false)];
        while let Some((name, expanded)) = stack.pop() {
            if expanded {
                if formulas.contains_key(&name) {
                    order.push(name);
                }
                continue;
            }
            if !visited.insert(name.clone()) {
                continue;
            }
            stack.push((name.clone(), true));
            let deps = deps_of(&name, signals, formulas);
            for dep in deps.into_iter().rev() {
                if !visited.contains(&dep) {
                    stack.push((dep, false));
                }
            }
        }
    }
    order
}

/// Signal names a reply reads.
fn reply_signal_names(reply: &Reply, out: &mut std::collections::BTreeSet<String>) {
    match reply {
        Reply::Signal { signal, .. } => {
            out.insert(signal.clone());
        }
        Reply::Fields { fields, .. } => {
            for field in fields {
                if let FieldSource::Signal(name) = &field.source {
                    out.insert(name.clone());
                }
            }
        }
        Reply::Sequence { replies, .. } => {
            for r in replies {
                reply_signal_names(r, out);
            }
        }
        Reply::Bytes(_) | Reply::Negative(_) | Reply::NoData | Reply::None | Reply::Lines(_) => {}
    }
}

/// Signal names that a signal which is not a formula reads directly. A chain
/// around a formula reads the stored formula value, so it is not followed.
fn direct_signal_refs(sig: &Signal, out: &mut std::collections::BTreeSet<String>) {
    fn arg(a: &SignalOrName, out: &mut std::collections::BTreeSet<String>) {
        match a {
            SignalOrName::Name(n) => {
                out.insert(n.clone());
            }
            SignalOrName::Signal(s) => direct_signal_refs(s, out),
        }
    }
    match sig {
        Signal::Curve { input, .. } | Signal::Hold { signal: input, .. } => {
            out.insert(input.clone());
        }
        Signal::Noise { input, .. } | Signal::Slosh { input, .. } => {
            out.extend(input.iter().cloned());
        }
        Signal::Steps {
            base: Some(base), ..
        } => arg(base, out),
        Signal::If {
            signal,
            then,
            otherwise,
            ..
        } => {
            out.insert(signal.clone());
            arg(then, out);
            arg(otherwise, out);
        }
        Signal::Math { args, .. } => {
            for a in args {
                arg(a, out);
            }
        }
        Signal::Chain { base, stages, .. } if !is_stored_signal(sig) => {
            direct_signal_refs(base, out);
            for st in stages {
                out.extend(st.external_signal_refs());
            }
        }
        _ => {}
    }
}

/// True when reading `name` can read a sequence signal, which counts its
/// reads. A formula signal (also under a chain) gives its stored value, so it
/// is not followed.
fn reads_sequence(
    name: &str,
    signals: &BTreeMap<String, Signal>,
    seen: &mut std::collections::BTreeSet<String>,
) -> bool {
    if !seen.insert(name.to_string()) {
        return false;
    }
    let Some(sig) = signals.get(name) else {
        return false;
    };
    if matches!(sig, Signal::Sequence { .. }) {
        return true;
    }
    if is_formula_signal(sig).is_some() {
        return false;
    }
    let mut refs = std::collections::BTreeSet::new();
    direct_signal_refs(sig, &mut refs);
    refs.iter().any(|r| reads_sequence(r, signals, seen))
}

/// Adds the signal names read by `eq` to `pinned`.
fn pin_formula_reads(
    eq: &caruspex_equation::TorqueEquation,
    pinned: &mut std::collections::BTreeSet<String>,
) {
    let (current, feedback) = eq.pack_signal_refs();
    pinned.extend(current);
    pinned.extend(feedback);
}

/// Signal names that something other than a plain formula signal reads, or
/// that an event can override. These stay evaluated every step.
fn pinned_signals(pack: &VehiclePack) -> std::collections::BTreeSet<String> {
    let mut pinned = std::collections::BTreeSet::new();
    if let BatteryVolts::Signal { signal, .. } = &pack.battery_volts {
        pinned.insert(signal.clone());
    }
    for unit in &pack.units {
        for reply in unit.mode01.values.values() {
            reply_signal_names(reply, &mut pinned);
        }
        for item in unit.mode09.iter().flat_map(|m| m.values()) {
            reply_signal_names(&item.reply, &mut pinned);
        }
        if let Some(diag) = &unit.diagnostics {
            for name in [
                &diag.clock,
                &diag.distance_signal,
                &diag.fuel_signal,
                &diag.phase_signal,
            ]
            .into_iter()
            .flatten()
            {
                pinned.insert(name.clone());
            }
            for record in diag.mode06.iter().flat_map(|mid| &mid.records) {
                match &record.value {
                    Mode06Value::Const(_) => {}
                    Mode06Value::Signal(s) => {
                        pinned.insert(s.clone());
                    }
                    Mode06Value::Sum(list) => pinned.extend(list.iter().cloned()),
                }
            }
            if let Some(frames) = &diag.freeze_frames {
                for frame in &frames.frames {
                    if let Some(before) = &frame.before_clear {
                        pinned.extend(before.set.keys().cloned());
                    }
                    if let Some(after) = &frame.after_clear {
                        pinned.extend(after.set.keys().cloned());
                    }
                }
            }
        }
        if let Some(uds) = &unit.uds {
            for did in uds.dids.values() {
                reply_signal_names(&did.reply, &mut pinned);
            }
        }
        for rule in &unit.requests {
            reply_signal_names(&rule.reply, &mut pinned);
        }
    }
    if let Some(j1939) = &pack.j1939 {
        for reply in j1939.nodes.iter().flat_map(|node| node.pgns.values()) {
            reply_signal_names(reply, &mut pinned);
        }
        for reply in j1939.broadcasts.iter().filter_map(|b| b.reply.as_ref()) {
            reply_signal_names(reply, &mut pinned);
        }
    }
    for event in &pack.events {
        if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &event.trigger {
            pin_formula_reads(eq, &mut pinned);
        }
        if let Some(eq) = &event.when {
            pin_formula_reads(eq, &mut pinned);
        }
        let action_value = match &event.action {
            Action::Disconnect { seconds }
            | Action::Silence { seconds, .. }
            | Action::Delay { ms: seconds, .. } => Some(seconds),
            Action::SetSignal { signal, value } => {
                pinned.insert(signal.clone());
                Some(value)
            }
            Action::CableOff | Action::Dtc { .. } | Action::RawLine(_) => None,
        };
        if let Some(ValueOrFormula::Formula(eq)) = action_value {
            pin_formula_reads(eq, &mut pinned);
        }
    }
    for (name, sig) in &pack.signals {
        if !matches!(sig, Signal::Formula(_)) {
            pinned.insert(name.clone());
            direct_signal_refs(sig, &mut pinned);
        }
    }
    pinned
}

/// The formula signals evaluated every step with their `pid_key`, their
/// equations, and the folded formula signals.
type FormulaPlan = (
    Vec<(String, i32)>,
    BTreeMap<String, caruspex_equation::TorqueEquation>,
    BTreeMap<String, FoldedFormula>,
);

fn classify_skip(
    eq: &caruspex_equation::TorqueEquation,
    formula_index: &HashMap<String, usize>,
) -> SkipKind {
    if eq.is_foldable_candidate() {
        let (cur_refs, fb_refs) = eq.pack_signal_refs();
        if fb_refs.is_empty() {
            let mut deps = Vec::with_capacity(cur_refs.len());
            let mut all_formula = true;
            for name in cur_refs {
                if let Some(&idx) = formula_index.get(&name) {
                    if !deps.contains(&idx) {
                        deps.push(idx);
                    }
                } else {
                    all_formula = false;
                    break;
                }
            }
            if all_formula {
                return SkipKind::Pure { deps };
            }
        }
    }
    if eq.is_top_level_keep_run() {
        return SkipKind::KeepRun;
    }
    if let Some(cond_names) = eq.top_level_keep_until_signals() {
        let mut conds = Vec::with_capacity(cond_names.len());
        let mut all_formula = true;
        for name in cond_names {
            if let Some(&idx) = formula_index.get(&name) {
                if !conds.contains(&idx) {
                    conds.push(idx);
                }
            } else {
                all_formula = false;
                break;
            }
        }
        if all_formula {
            return SkipKind::KeepUntilSignals { conds };
        }
    }
    if let Some(src_name) = eq.top_level_feedback_signal()
        && let Some(&src) = formula_index.get(src_name)
    {
        return SkipKind::FeedbackSignal { src };
    }
    SkipKind::Always
}

/// Plans formula evaluation. With `fold`, a plain formula signal is folded
/// into its reader when all of these hold:
/// - nothing outside formula signals reads it, and no event overrides it;
/// - exactly one formula signal reads it, once, in the current step, and
///   that read is always evaluated;
/// - it has no draws and no state over time;
/// - it does not read a sequence signal, whose reads are counted.
///
/// Folding repeats until nothing more can be folded, so chains of single-use
/// signals fold too. Each remaining signal keeps its `pid_key` from the
/// unfolded order.
fn build_formula_plan(
    pack: &VehiclePack,
    formulas: &BTreeMap<String, CollectedFormula<'_>>,
    unfolded_order: &[String],
    seeds: &BTreeMap<String, u64>,
    fold: bool,
) -> FormulaPlan {
    let mut active: Vec<(String, i32)> = unfolded_order
        .iter()
        .enumerate()
        .map(|(idx, name)| (name.clone(), idx as i32 + 1))
        .collect();
    let mut eqs: BTreeMap<String, caruspex_equation::TorqueEquation> = BTreeMap::new();
    for (name, _) in &active {
        if let Some(f) = formulas.get(name)
            && let Some(eq) = f.eq
        {
            eqs.insert(name.clone(), eq.clone());
        }
    }
    let mut folded: BTreeMap<String, FoldedFormula> = BTreeMap::new();
    if !fold || active.len() < 2 {
        return (active, eqs, folded);
    }
    let pinned = pinned_signals(pack);
    let plain_formula = |name: &str| matches!(pack.signals.get(name), Some(Signal::Formula(_)));

    let mut readers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut feedback_counts: BTreeMap<String, usize> = BTreeMap::new();
    for (reader, _) in &active {
        if let Some(eq) = eqs.get(reader) {
            let (current, feedback) = eq.pack_signal_refs();
            for r in current {
                readers.entry(r).or_default().push(reader.clone());
            }
            for r in feedback {
                *feedback_counts.entry(r).or_default() += 1;
            }
        }
    }
    loop {
        let mut folded_one = false;
        for idx in 0..active.len() {
            let (cand, cand_key) = active[idx].clone();
            if pinned.contains(&cand)
                || !plain_formula(&cand)
                || feedback_counts.get(&cand).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let Some(cand_readers) = readers.get(&cand) else {
                continue;
            };
            let [consumer] = cand_readers.as_slice() else {
                continue;
            };
            if *consumer == cand {
                continue;
            }
            let (Some(cand_eq), Some(cons_eq)) = (eqs.get(&cand), eqs.get(consumer)) else {
                continue;
            };
            if !cand_eq.is_foldable_candidate()
                || !cons_eq.unconditional_pack_reads().contains(&cand)
            {
                continue;
            }
            let (cand_refs, _) = cand_eq.pack_signal_refs();
            if cand_refs
                .iter()
                .any(|r| reads_sequence(r, &pack.signals, &mut std::collections::BTreeSet::new()))
            {
                continue;
            }
            let Some(inlined) = cons_eq.inline_pack_signal(&cand, cand_eq) else {
                continue;
            };
            let (old_current, old_feedback) = cons_eq.pack_signal_refs();
            let consumer = consumer.clone();
            eqs.insert(consumer.clone(), inlined);
            let (new_current, new_feedback) =
                eqs.get(&consumer).expect("consumer").pack_signal_refs();
            for r in old_current {
                if let Some(list) = readers.get_mut(&r)
                    && let Some(pos) = list.iter().position(|name| name == &consumer)
                {
                    list.remove(pos);
                }
            }
            for r in new_current {
                readers.entry(r).or_default().push(consumer.clone());
            }
            for r in old_feedback {
                if let Some(count) = feedback_counts.get_mut(&r) {
                    *count = count.saturating_sub(1);
                }
            }
            for r in new_feedback {
                *feedback_counts.entry(r).or_default() += 1;
            }
            if let Some(eq) = eqs.remove(&cand) {
                folded.insert(
                    cand.clone(),
                    FoldedFormula {
                        eq,
                        seed: seeds.get(&cand).copied().unwrap_or(0),
                        pid_key: cand_key,
                    },
                );
            }
            active.remove(idx);
            folded_one = true;
            break;
        }
        if !folded_one {
            return (active, eqs, folded);
        }
    }
}

#[cfg(test)]
mod formula_runtime_tests {
    use super::*;
    use crate::pack::load::parse_pack;

    #[test]
    fn old_format_pack_modifiers_and_top_level_clamp_quantize_load_as_chain_stages() {
        let json = r#"{
            "format": 1,
            "id": "compat-chain-pack",
            "name": { "en": "Compat Chain Pack" },
            "protocol": "6",
            "step_s": 0.5,
            "signals": {
                "s_curve": {
                    "const": 5.0,
                    "then": [{ "curve": { "points": [[0, 0], [10, 100]] } }]
                },
                "s_step_curve": {
                    "const": 7.0,
                    "then": [{ "curve": { "points": [[0, 10], [5, 20], [10, 30]], "interp": "step" } }]
                },
                "s_mod": {
                    "const": 23.0,
                    "then": [{ "modulo": 10 }]
                },
                "s_steps": {
                    "const": 1.0,
                    "then": [{ "steps": [{ "at_s": 1.0, "value": 42.0 }, { "at_s": 3.0, "value": 99.0 }] }]
                },
                "s_noise": {
                    "const": 50.0,
                    "then": [{ "noise": { "amplitude": 2.0, "seed": 7 } }]
                },
                "s_slosh": {
                    "const": 50.0,
                    "then": [{ "slosh": { "amplitude": 5.0, "period_s": 4.0, "damping": 0.1, "seed": 9 } }]
                },
                "s_top": {
                    "const": 105.4,
                    "then": [{ "clamp": [0, 100] }, { "quantize": 0.5 }],
                    "clamp": [10, 95],
                    "quantize": 5
                }
            },
            "units": []
        }"#;
        let pack = super::super::load::parse_pack(json).expect("old-format pack must load");
        let mut rt = PackRuntime::new(Arc::new(pack), 123, 0.0);
        rt.advance_time(0.0);
        assert!((rt.signal("s_curve", 0.0) - 50.0).abs() < 1e-9);
        assert!((rt.signal("s_step_curve", 0.0) - 20.0).abs() < 1e-9);
        assert!((rt.signal("s_mod", 0.0) - 3.0).abs() < 1e-9);
        assert!((rt.signal("s_steps", 0.0) - 1.0).abs() < 1e-9);
        assert!((rt.signal("s_top", 0.0) - 95.0).abs() < 1e-9);
        let n0 = rt.signal("s_noise", 0.0);
        assert!((48.0..=52.0).contains(&n0), "noise out of range: {n0}");
        // Noise advances once per simulation step, not per read.
        assert_eq!(rt.signal("s_noise", 0.0), n0);
        let sl0 = rt.signal("s_slosh", 0.0);
        assert!((45.0..=55.0).contains(&sl0), "slosh out of range: {sl0}");
        assert_eq!(rt.next_event_after(0.0), Some(1.0));
        rt.advance_time(2.0);
        assert!((rt.signal("s_steps", 2.0) - 42.0).abs() < 1e-9);
        assert_eq!(rt.next_event_after(2.0), Some(3.0));
    }

    #[test]
    fn direct_formula_stages_and_j8_chain_end_storage_match_across_all_readers() {
        let json = r#"{
            "format": 1,
            "id": "j8-chain-end-pack",
            "name": { "en": "J8 Chain End Pack" },
            "protocol": "6",
            "step_s": 1.0,
            "signals": {
                "raw": {
                    "formula": "TIME() * 30.3 + 20",
                    "then": [
                        {
                            "id": "boost",
                            "helpers": [{ "name": "bonus", "equation": "INPUT() * 0.1" }],
                            "formula": "INPUT() + val{bonus}",
                            "factor": 1.0,
                            "offset": 0.0
                        },
                        {
                            "id": "disabled-stage",
                            "formula": "9999",
                            "enabled": false
                        }
                    ],
                    "clamp": [0, 100],
                    "quantize": 5
                },
                "reader": {
                    "formula": "val{raw}"
                },
                "prev_reader": {
                    "formula": "FEEDBACK(val{raw}:-1)"
                }
            },
            "units": []
        }"#;
        let pack = super::super::load::parse_pack(json).expect("j8 pack");
        let mut rt = PackRuntime::new(Arc::new(pack), 42, 0.0);
        // t = 0: base = 20, boost = 22, clamp = 22, quantize(5) = 20.
        rt.advance_time(0.0);
        let gt0 = rt.ground_truth(0.0);
        assert_eq!(gt0["raw"], 20.0);
        assert_eq!(gt0["reader"], 20.0);
        assert_eq!(gt0["prev_reader"], -1.0);
        // t = 1: base = 50.3, boost = 55.33, clamp = 55.33, quantize(5) = 55.
        rt.advance_time(1.0);
        let gt1 = rt.ground_truth(1.0);
        assert_eq!(gt1["raw"], 55.0);
        assert_eq!(gt1["reader"], 55.0);
        assert_eq!(gt1["prev_reader"], 20.0);
        // t = 3: base = 110.9, boost = 121.99, clamp = 100, quantize(5) = 100.
        rt.advance_time(3.0);
        let gt3 = rt.ground_truth(3.0);
        assert_eq!(gt3["raw"], 100.0);
        assert_eq!(gt3["reader"], 100.0);
        assert_eq!(gt3["prev_reader"], 90.0);
    }

    #[test]
    fn non_formula_chains_can_be_read_before_start_and_at_other_times() {
        let json = r#"{
            "format": 1,
            "id": "unstarted-chain-pack",
            "name": { "en": "Unstarted Chain Pack" },
            "protocol": "6",
            "step_s": 1.0,
            "signals": {
                "level": { "ramp": { "from": 0, "to": 100, "seconds": 100 } },
                "noisy": {
                    "curve": { "input": "level", "points": [[0, 0], [100, 100]] },
                    "then": [{ "noise": { "amplitude": 2, "seed": 7 } }]
                },
                "sloshing": {
                    "curve": { "input": "level", "points": [[0, 0], [100, 100]] },
                    "then": [{ "slosh": { "amplitude": 3, "period_s": 4, "seed": 9 } }]
                },
                "kept": {
                    "const": 10,
                    "then": [{ "formula": "KEEP(INPUT() + TIME():'run')" }]
                },
                "held": {
                    "hold": { "signal": "noisy", "seconds": 5 }
                }
            },
            "units": []
        }"#;
        let pack = parse_pack(json).expect("unstarted chain pack");
        let mut rt = PackRuntime::new(Arc::new(pack), 11, 0.0);
        for t in [0.0, 10.0, 50.0, 80.0] {
            let noisy = rt.signal("noisy", t);
            let sloshing = rt.signal("sloshing", t);
            assert!((noisy - t).abs() <= 2.0 + 1e-9, "noisy at {t}: {noisy}");
            assert!(
                (sloshing - t).abs() <= 3.0 + 1e-9,
                "sloshing at {t}: {sloshing}"
            );
            assert_eq!(rt.signal("noisy", t), noisy);
            let held = rt.signal("held", t);
            assert!(
                held.is_finite() && (held - t).abs() <= 2.0 + 1e-9,
                "held at {t}: {held}"
            );
            let adapter = PackEquationValues {
                runtime: &rt,
                cur_t: t,
                prev_t: t,
                has_prev: false,
            };
            assert_eq!(
                caruspex_equation::EquationValues::named(&adapter, "noisy"),
                Some(caruspex_equation::EquationValue::Number(noisy))
            );
        }
        rt.advance_time(2.0);
        let current = rt.signal("noisy", 2.0);
        assert!((current - 2.0).abs() <= 2.0 + 1e-9);
        assert_eq!(rt.signal("noisy", 2.5), current);
        assert!((rt.signal("noisy", 50.0) - 50.0).abs() <= 2.0 + 1e-9);
        assert_eq!(rt.signal("noisy", 2.0), current);
        rt.advance_time(7.0);
        assert_eq!(rt.signal("held", 7.0), rt.signal("noisy", 5.0));
        // A pack-only KEEP stage on a non-formula signal is stored once per step.
        assert_eq!(rt.signal("kept", 7.0), 10.0);
    }

    #[test]
    fn nested_formulas_in_math_if_and_steps_are_evaluated_in_order() {
        let json = r#"{
            "format": 1,
            "id": "nested-formulas",
            "protocol": 6,
            "step_s": 0.1,
            "signals": {
                "base": { "formula": "10" },
                "flag": { "formula": "1" },
                "in_math": {
                    "math": {
                        "op": "add",
                        "args": [5, { "formula": "val{base} * 2" }]
                    }
                },
                "in_if": {
                    "if": {
                        "signal": "flag",
                        "gt": 0,
                        "then": { "formula": "val{in_math} + 1" },
                        "else": { "formula": "999" }
                    }
                },
                "in_steps": {
                    "base": { "formula": "val{base} + 3" },
                    "steps": [{ "at_s": 1.0, "value": 50 }]
                },
                "downstream": { "formula": "val{in_math} + val{in_if} + val{in_steps}" }
            },
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 42, 0.0);

        let gt0 = rt.ground_truth(0.0);
        assert_eq!(gt0["in_math"], 25.0);
        assert_eq!(gt0["in_if"], 26.0);
        assert_eq!(gt0["in_steps"], 13.0);
        assert_eq!(gt0["downstream"], 64.0);

        let gt1 = rt.ground_truth(1.0);
        assert_eq!(gt1["in_steps"], 50.0);
        assert_eq!(gt1["downstream"], 101.0);

        // Internal slot names are not readable via val{...}.
        let bad_ref = r#"{
            "format": 1,
            "id": "nested-private",
            "protocol": 6,
            "signals": {
                "in_math": { "math": { "op": "add", "args": [1, { "formula": "2" }] } },
                "sneaky": { "formula": "val{in_math#math.1}" }
            },
            "units": []
        }"#;
        let err = parse_pack(bad_ref).unwrap_err();
        assert!(err.contains("unknown signal"), "{err}");

        // A loop through a nested formula is rejected by the loader.
        let loop_json = r#"{
            "format": 1,
            "id": "nested-loop",
            "protocol": 6,
            "signals": {
                "a": { "math": { "op": "add", "args": [1, { "formula": "val{b}" }] } },
                "b": { "formula": "val{a} + 1" }
            },
            "units": []
        }"#;
        let err = parse_pack(loop_json).unwrap_err();
        assert!(err.contains("cycle"), "{err}");
    }

    #[test]
    fn nested_stateful_formula_respects_untaken_if_branch_and_survives_save_restore() {
        let json = r#"{
            "format": 1,
            "id": "nested-stateful",
            "protocol": 6,
            "step_s": 1.0,
            "signals": {
                "driving": { "steps": [{ "at_s": 0, "value": 0 }, { "at_s": 3, "value": 1 }] },
                "rate": { "steps": [{ "at_s": 0, "value": 1 }, { "at_s": 3, "value": 5 }] },
                "avg_driving": {
                    "if": {
                        "signal": "driving",
                        "gt": 0,
                        "then": { "formula": "RAVG(val{rate})" },
                        "else": 0
                    }
                },
                "math_avg": {
                    "math": {
                        "op": "add",
                        "args": [10, { "formula": "RAVG(val{rate})" }]
                    }
                }
            },
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(Arc::clone(&pack), 42, 0.0);

        // Steps t = 0, 1, 2: driving = 0, rate = 1. Untaken `then` branch must
        // not collect samples into RAVG(val{rate}).
        assert_eq!(rt.ground_truth(2.0)["avg_driving"], 0.0);
        // Steps t = 3, 4: driving = 1, rate = 5. Only driving samples (5, 5)
        // were collected, so RAVG is 5.0 (not diluted by the 3 idling steps).
        let gt4 = rt.ground_truth(4.0);
        assert!(
            (gt4["avg_driving"] - 5.0).abs() < 1e-12,
            "{}",
            gt4["avg_driving"]
        );
        // math_avg ran on all 5 steps: (1 + 1 + 1 + 5 + 5) / 5 = 2.6, plus 10 = 12.6.
        assert!(
            (gt4["math_avg"] - 12.6).abs() < 1e-12,
            "{}",
            gt4["math_avg"]
        );

        // Save state and restore into a fresh runtime: internal slot names keep
        // the RAVG state across restore.
        let saved = rt.save_formula_state(4.0);
        assert!(saved.contains_key("avg_driving#if.then"), "{saved:?}");
        assert!(saved.contains_key("math_avg#math.1"), "{saved:?}");

        let mut rt2 = PackRuntime::new(pack, 42, 0.0);
        assert!(rt2.restore_formula_state(&saved, 4.0, 0.0));
        // Advance rt2 from step 0 with rate overridden to 9 and driving = 1:
        // restored avg_driving#if.then had mean 5.0 over 2 samples, so adding
        // one sample of 9 gives (5 + 5 + 9) / 3 = 19/3.
        rt2.set_signal_override("driving".to_string(), 1.0);
        rt2.set_signal_override("rate".to_string(), 9.0);
        let gt_after = rt2.ground_truth(0.0);
        assert!(
            (gt_after["avg_driving"] - 19.0 / 3.0).abs() < 1e-9,
            "{}",
            gt_after["avg_driving"]
        );
    }

    #[test]
    fn pack_chain_ends_carry_text_and_its_number_to_every_reader() {
        use caruspex_equation::EquationValue;
        let json = r#"{
            "format": 1,
            "id": "text-chain-end-pack",
            "protocol": "6",
            "step_s": 1.0,
            "signals": {
                "status": {
                    "formula": "1",
                    "then": [{ "formula": "if TIME() lt 2 then LABEL(2:'closed') else LABEL(2:'open')" }]
                },
                "plain": {
                    "formula": "'ready'",
                    "then": [{ "formula": "INPUT()" }]
                },
                "lookup": {
                    "formula": "1",
                    "then": [{ "formula": "LOOKUP(INPUT()::1='warm')" }]
                },
                "direct": {
                    "const": 3,
                    "then": [{ "formula": "LABEL(INPUT():'direct')" }]
                },
                "copied": { "formula": "val{status}" },
                "single": { "formula": "'single'" },
                "reader": { "formula": "CONCAT(val{single}:'!')" },
                "length": { "formula": "LEN(val{plain})" },
                "previous": { "formula": "FEEDBACK(val{status}:'start')" },
                "kept": { "formula": "KEEP(val{plain}:'run')" },
                "invalid": {
                    "formula": "'text'",
                    "then": [{ "formula": "INPUT() + 1" }]
                },
                "number": { "formula": "4" }
            },
            "units": []
        }"#;
        let text = |s: &str, number: Option<f64>, from_label: bool| {
            Some(EquationValue::Text {
                text: s.to_string(),
                number,
                from_label,
            })
        };
        let pack = Arc::new(parse_pack(json).expect("text pack"));
        for fold in [true, false] {
            let mut rt = PackRuntime::new_with_folding(pack.clone(), 7, 0.0, fold);
            assert_eq!(
                rt.signal_value("direct", 50.0),
                text("direct", Some(3.0), true)
            );
            rt.advance_time(0.0);
            assert_eq!(
                rt.signal_value("status", 0.0),
                text("closed", Some(2.0), true)
            );
            assert_eq!(rt.signal("status", 0.0), 2.0);
            assert_eq!(rt.signal_value("plain", 0.0), text("ready", None, false));
            assert!(rt.signal("plain", 0.0).is_nan());
            assert_eq!(
                rt.signal_value("lookup", 0.0),
                text("warm", Some(1.0), false)
            );
            assert_eq!(rt.signal("length", 0.0), 5.0);
            assert_eq!(rt.signal_value("reader", 0.0), text("single!", None, false));
            assert_eq!(rt.signal_value("single", 0.0), text("single", None, false));
            assert_eq!(rt.signal_value("previous", 0.0), text("start", None, false));
            assert_eq!(rt.signal_value("invalid", 0.0), None);

            for t in 1..=4 {
                let t = f64::from(t);
                rt.advance_time(t);
                let now = if t < 2.0 { "closed" } else { "open" };
                let before = if t < 3.0 { "closed" } else { "open" };
                assert_eq!(rt.signal_value("copied", t), text(now, Some(2.0), true));
                assert_eq!(
                    rt.signal_value("previous", t),
                    text(before, Some(2.0), true)
                );
                assert_eq!(rt.signal_value("kept", t), text("ready", None, false));
            }

            let ascii = |name: &str| Reply::Signal {
                prefix: vec![0x41],
                signal: name.to_string(),
                encode: Encode::Ascii,
            };
            match rt.render_reply(&ascii("plain"), "plain", 4.0) {
                Some(Rendered::Payload(bytes)) => assert_eq!(bytes, b"\x41ready"),
                other => panic!("unexpected reply: {:?}", other),
            }
            match rt.render_j1939_reply(&ascii("plain"), 4.0) {
                Some(bytes) => assert_eq!(bytes, b"\x41ready"),
                None => panic!("no J1939 reply"),
            }
            match rt.render_reply(&ascii("number"), "number", 4.0) {
                Some(Rendered::Payload(bytes)) => assert_eq!(bytes, b"\x414"),
                other => panic!("unexpected reply: {:?}", other),
            }
            assert!(rt.render_reply(&ascii("invalid"), "invalid", 4.0).is_none());
            rt.set_signal_override("plain".to_string(), 8.0);
            assert_eq!(
                rt.signal_value("plain", 4.0),
                Some(EquationValue::Number(8.0))
            );
        }
    }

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
        assert!(rt.runtime_problems.borrow().is_empty());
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
        assert_eq!(rt.runtime_problems.borrow().len(), 1);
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

    fn mix_bits(h: &mut u64, v: f64) {
        let bits = if v.is_nan() {
            0x7ff8_0000_0000_0001
        } else {
            v.to_bits()
        };
        *h ^= bits;
        *h = h.wrapping_mul(0x100000001b3);
    }

    /// Checksum of every signal read through `PackRuntime::signal` and through
    /// bus replies at each step, and the number of folded signals.
    fn pack_checksum(pack: &Arc<VehiclePack>, seed: u64, steps: usize, fold: bool) -> (u64, usize) {
        let mut rt = PackRuntime::new_with_folding(Arc::clone(pack), seed, 0.0, fold);
        let mut h = 0xcbf29ce484222325u64;
        let names: Vec<String> = pack.signals.keys().cloned().collect();
        for k in 0..=steps {
            let t = k as f64 * pack.step_s;
            rt.advance_time(t);
            for name in &names {
                mix_bits(&mut h, rt.signal(name, t));
            }
        }
        (h, rt.folded_signal_count())
    }

    #[test]
    fn folding_preserves_boundary_draws_reset_conditional_and_sequences() {
        let json = r#"{
            "format": 1,
            "id": "fold-edge",
            "protocol": 6,
            "step_s": 0.5,
            "signals": {
                "zero": 0,
                "seq": { "sequence": [1, 2, 3], "repeat": true },
                "ov_target": { "formula": "10 + 5" },
                "ov_user": { "formula": "val{ov_target} * 2" },
                "div_zero": { "formula": "1 / val{zero}" },
                "catch_div": { "formula": "COALESCE(val{div_zero}:42)" },
                "div_zero_has": { "formula": "1 / val{zero}" },
                "has_div": { "formula": "HAS(val{div_zero_has})" },
                "txt_mid": { "formula": "'b'" },
                "txt_user": { "formula": "COALESCE(val{txt_mid}:7)" },
                "lookup_mid": { "formula": "LOOKUP(1:'a':1='b')" },
                "lookup_user": { "formula": "COALESCE(val{lookup_mid}:7)" },
                "a": { "formula": "2 + 3" },
                "b": { "formula": "val{a} * 4" },
                "c": { "formula": "val{b} + RANDOM()" },
                "cond_src": { "formula": "1 + 2" },
                "cond_user": { "formula": "if val{zero} then val{cond_src} else 9" },
                "seq_mid": { "formula": "val{seq} + 10" },
                "seq_user": { "formula": "val{seq_mid} * 2" },
                "reset_mid": { "formula": "3 + 4" },
                "reset_user": { "formula": "RESET(TOT(0:val{reset_mid}):val{zero})" }
            },
            "events": [
                { "at_s": 1.0, "set_signal": { "signal": "ov_target", "value": 99 } }
            ],
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let (h_off, f_off) = pack_checksum(&pack, 42, 10, false);
        let (h_on, f_on) = pack_checksum(&pack, 42, 10, true);
        assert_eq!(f_off, 0);
        assert!(f_on >= 5, "expected at least 5 folded signals, got {f_on}");
        assert_eq!(h_on, h_off, "folding changed simulation bits");

        let mut rt = PackRuntime::new_with_folding(Arc::clone(&pack), 42, 0.0, true);
        rt.advance_time(1.5);
        assert_eq!(rt.signal("catch_div", 1.5), 42.0);
        assert_eq!(rt.signal("has_div", 1.5), 0.0);
        assert!(rt.signal("txt_mid", 1.5).is_nan());
        // A text at the end of a chain is a value, so COALESCE keeps it, as in formula chains.
        assert!(matches!(
            rt.signal_value("txt_user", 1.5),
            Some(caruspex_equation::EquationValue::Text { ref text, .. }) if text == "b"
        ));
        // A quoted LOOKUP result keeps the input as its number, as in Torque.
        assert_eq!(rt.signal("lookup_user", 1.5), 1.0);
        for folded in ["div_zero", "div_zero_has", "txt_mid", "lookup_mid"] {
            assert!(
                rt.folded_formulas.contains_key(folded),
                "{folded} was not folded"
            );
        }
        assert_eq!(rt.signal("ov_user", 1.5), 198.0);
        assert!(rt.signal("div_zero", 1.5).is_nan());
    }

    #[test]
    fn folding_env_parser_accepts_0_1_and_unset_and_rejects_other() {
        assert_eq!(
            parse_folding_env(Err(std::env::VarError::NotPresent)),
            Ok(true)
        );
        assert_eq!(parse_folding_env(Ok("1".to_string())), Ok(true));
        assert_eq!(parse_folding_env(Ok("0".to_string())), Ok(false));
        assert!(parse_folding_env(Ok("maybe".to_string())).is_err());
    }

    #[test]
    fn all_shipped_packs_bit_identical_with_folding_on_and_off() {
        for bp in crate::pack::builtin_packs() {
            let pack = Arc::new(
                VehiclePack::from_json(bp.json)
                    .unwrap_or_else(|e| panic!("built-in pack {} failed: {e}", bp.id)),
            );
            let (h_off, _) = pack_checksum(&pack, 42, 20, false);
            let (h_on, _) = pack_checksum(&pack, 42, 20, true);
            assert_eq!(
                h_on, h_off,
                "built-in pack {} differed between folding on and off",
                bp.id
            );
        }
    }
}

#[cfg(test)]
mod delay_cap_tests {
    use super::*;
    use crate::pack::Protocol;
    use crate::pack::load::parse_pack;

    fn reply_delay(json: &str, t: f64) -> f64 {
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 1, 0.0);
        rt.advance_time(t);
        let replies = rt.request(Protocol::Can11_500, &[0x07, 0xE0], &[0x01, 0x00], t);
        assert!(!replies.is_empty(), "no reply");
        replies[0].delay_ms
    }

    const UNIT: &str = r#""units":[{"name":"ECM","request_header":"7E0","response_header":"7E8","mode01":{"supported":["00"],"values":{"00":{"bytes":"BE1FA813"}}}}]"#;

    #[test]
    fn delay_above_60_seconds_is_kept_up_to_one_hour() {
        let fixed = format!(
            r#"{{"format":1,"id":"delay-fixed","protocol":"6","signals":{{}},
            "events":[{{"at_s":0.1,"delay":{{"unit":"ECM","ms":120000}}}}],{UNIT}}}"#
        );
        let before = reply_delay(&fixed, 0.0);
        let after = reply_delay(&fixed, 0.2);
        assert!(
            (after - before - 120_000.0).abs() < 1.0,
            "fixed delay before {before} after {after}"
        );

        let formula = format!(
            r#"{{"format":1,"id":"delay-formula","protocol":"6","signals":{{}},
            "events":[{{"at_s":0.1,"delay":{{"unit":"ECM","ms":"7200000"}}}}],{UNIT}}}"#
        );
        let before = reply_delay(&formula, 0.0);
        let after = reply_delay(&formula, 0.2);
        assert!(
            (after - before - 3_600_000.0).abs() < 1.0,
            "formula delay before {before} after {after}"
        );
    }
}

#[cfg(test)]
mod costly_runtime_tests {
    use super::*;
    use crate::pack::load::parse_pack;

    #[test]
    fn variable_costly_distribution_warns_once_per_formula() {
        let json = r#"{
            "format": 1,
            "id": "cost-runtime",
            "protocol": "6",
            "step_s": 0.1,
            "signals": {
                "mean": 20000,
                "a": {"formula": "POISSON(val{mean})"},
                "b": {"formula": "POISSON(3)"}
            },
            "units": []
        }"#;
        let pack = Arc::new(parse_pack(json).expect("pack"));
        let mut rt = PackRuntime::new(pack, 1, 0.0);
        rt.advance_time(0.3);
        let problems = rt.runtime_problems.borrow().clone();
        let costly: Vec<_> = problems.iter().filter(|p| p.contains("costly")).collect();
        assert_eq!(costly.len(), 1, "{problems:?}");
        assert!(costly[0].contains("POISSON"), "{problems:?}");
        assert!(costly[0].starts_with("a:"), "{problems:?}");
    }
}

#[cfg(test)]
mod long_formula_chain_tests {
    use super::*;
    use crate::pack::load::parse_pack;

    #[test]
    fn a_chain_of_several_thousand_formula_signals_loads_and_runs() {
        let n = 4000;
        let mut signals = String::from("\"f0\": {\"formula\": \"1\"}");
        for i in 1..n {
            signals.push_str(&format!(
                ",\"f{i}\": {{\"formula\": \"val{{f{}}}\" }}",
                i - 1
            ));
        }
        let json = format!(
            "{{\"format\":1,\"id\":\"long-chain\",\"protocol\":\"6\",\"signals\":{{{signals}}},\"units\":[]}}"
        );
        let pack = Arc::new(parse_pack(&json).expect("long chain"));
        let mut rt = PackRuntime::new(pack, 1, 0.0);
        rt.advance_time(0.1);
        assert_eq!(rt.signal(&format!("f{}", n - 1), 0.1), 1.0);
    }
}
