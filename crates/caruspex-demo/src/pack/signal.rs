//! Evaluating pack signals as functions of time, request count and seed.

use std::collections::{BTreeMap, HashMap};

use super::model::*;
use super::random::{derive, unit_at};
use super::schedule::FuelScheduleRuntime;
use crate::sim::{CRANK_SECONDS, Condition, Phase, simulate, warm_up_run_time};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DiagClearState {
    pub cleared: bool,
    pub clear_clock: f64,
    pub clear_distance: f64,
    pub clear_fuel: f64,
}

#[derive(Clone, Copy)]
pub(super) struct ChainSampling<'a> {
    pub pack_id: &'a str,
    pub step_s: f64,
    /// The simulation step whose chain-end values are stored, once evaluation
    /// of the first step has begun.
    pub step: Option<i64>,
}

#[derive(Clone, Copy)]
pub(super) struct FormulaValues<'a> {
    pub index: &'a HashMap<String, usize>,
    pub values: &'a [Option<f64>],
    /// Texts kept beside the numeric values of the same slots.
    pub texts: &'a [Option<caruspex_equation::EquationValue>],
    pub sampling: Option<ChainSampling<'a>>,
}

impl<'a> FormulaValues<'a> {
    #[cfg(test)]
    pub(super) fn empty() -> Self {
        static EMPTY: std::sync::LazyLock<HashMap<String, usize>> =
            std::sync::LazyLock::new(HashMap::new);
        Self {
            index: &EMPTY,
            values: &[],
            texts: &[],
            sampling: None,
        }
    }

    pub(super) fn get(&self, name: &str) -> Option<Option<f64>> {
        self.index.get(name).map(|&i| self.values[i])
    }

    pub(super) fn text(&self, name: &str) -> Option<caruspex_equation::EquationValue> {
        self.index
            .get(name)
            .and_then(|&i| self.texts.get(i))
            .and_then(|v| v.clone())
    }

    pub(super) fn value(&self, name: &str) -> Option<caruspex_equation::EquationValue> {
        self.text(name).or_else(|| {
            self.get(name)
                .flatten()
                .filter(|v| v.is_finite())
                .map(caruspex_equation::EquationValue::Number)
        })
    }
}

pub(super) struct SignalCtx<'a> {
    pub t: f64,
    pub request_count: u64,
    pub seed: u64,
    pub engine_start: f64,
    pub overrides: &'a BTreeMap<String, f64>,
    pub formula_values: FormulaValues<'a>,
    pub curves: &'a caruspex_equation::LookupTables,
    pub signals: &'a BTreeMap<String, Signal>,
    /// How often each sequence signal was read, by signal name.
    pub signal_sequences: &'a std::cell::RefCell<BTreeMap<String, usize>>,
    pub schedule: Option<&'a std::cell::RefCell<FuelScheduleRuntime>>,
    pub units: &'a [Unit],
    pub diag_clear: &'a [DiagClearState],
    pub j1939: Option<&'a super::j1939::J1939Runtime>,
    pub service: Option<&'a crate::DemoService>,
    pub condition: Condition,
}

fn eval_schedule_builtin(key: &str, ctx: &SignalCtx) -> f64 {
    let Some(cell) = ctx.schedule else {
        return 0.0;
    };
    let s = cell.borrow_mut().sample(ctx.t, ctx.request_count);
    match key {
        "speed" => s.speed_kmh,
        "rpm" => s.rpm,
        "fuel_rate" => s.fuel_rate_lph,
        "maf" => s.maf_gps,
        "fuel_level" => s.fuel_level_pct,
        "odometer" => s.odometer_km,
        "distance_km" => s.distance_km,
        "engine_running" => f64::from(u8::from(s.engine_running)),
        _ => 0.0,
    }
}

fn builtin(name: &str, ctx: &SignalCtx) -> f64 {
    let t = ctx.t;
    if name == "time" {
        return t;
    }
    if let Some(truck_key) = name.strip_prefix("truck.") {
        let ts = crate::truck::state_at(t, 2.0);
        return match truck_key {
            "running" => f64::from(u8::from(ts.running)),
            "run_time" => ts.run_time,
            "speed" => ts.speed,
            "rpm" => ts.rpm,
            "braking" => f64::from(u8::from(ts.braking)),
            "brake" => ts.brake,
            "gear" => ts.gear,
            "torque" => ts.torque,
            "load" => ts.load,
            "pedal" => ts.pedal,
            "fuel_rate" => ts.fuel_rate,
            "boost" => ts.boost,
            "coolant" => ts.coolant,
            "oil" => ts.oil,
            "gearbox" => ts.gearbox,
            "exhaust" => ts.exhaust,
            "volts" => ts.volts,
            "distance_km" => ts.distance_km,
            "revolutions" => ts.revolutions,
            _ => 0.0,
        };
    }
    let s = match ctx.service {
        Some(svc) => svc.sample(t, ctx.engine_start, ctx.condition),
        None => simulate(t, ctx.engine_start, ctx.condition),
    };
    let key = name.strip_prefix("drive_cycle.").unwrap_or(name);
    match key {
        "phase" => match s.phase {
            Phase::Off => 0.0,
            Phase::Crank => 1.0,
            Phase::Idle => 2.0,
            Phase::Accelerate => 3.0,
            Phase::Cruise => 4.0,
            Phase::Brake => 5.0,
        },
        "running" => f64::from(u8::from(s.engine_on)),
        "run_time" => s.run_time,
        "elapsed" => s.elapsed,
        "starts" => s.starts,
        "rpm" => s.rpm,
        "speed" => s.speed,
        "distance_km" => s.distance_km,
        "gear" => f64::from(s.gear),
        "gear_ratio" => s.gear_ratio,
        "load" => s.load,
        "load_abs" => s.load_abs,
        "height" => s.height,
        "throttle" | "throttle_abs" => s.throttle_abs,
        "throttle_rel" => s.throttle_rel,
        "throttle_cmd" => s.throttle_cmd,
        "pedal_d" => s.pedal_d,
        "pedal_e" => s.pedal_e,
        "pedal_rel" => s.pedal_rel,
        "map" => s.map,
        "baro" => s.baro,
        "maf" => s.maf,
        "fuel_rate" => s.fuel_rate,
        "fuel_mass" => s.fuel_mass,
        "exhaust_flow" => s.exhaust_flow,
        "timing" => s.timing,
        "ambient" => s.ambient,
        "iat" => s.iat,
        "coolant" => s.coolant,
        "radiator" => s.radiator,
        "oil" => s.oil,
        "oil_level" => {
            if s.engine_on {
                66.0 + 2.0 * (t * 0.3).sin()
            } else {
                74.0
            }
        }
        "cat_temp" => s.cat_temp,
        "rail" => s.rail,
        "purge" => s.purge,
        "stft" => s.stft,
        "ltft" => s.ltft,
        "o2up" => s.o2up,
        "o2down" => s.o2down,
        "lambda" => s.lambda,
        "fuel_status" => f64::from(s.fuel_status),
        "battery" => s.battery,
        "fuel_level" => s.fuel_level,
        "litres_used" => s.litres_used,
        "odometer" => s.odometer,
        "torque_demand" => s.torque_demand,
        "torque_actual" => s.torque_actual,
        "torque_friction" => s.torque_friction,
        _ => 0.0,
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_diag(
    unit_name: &str,
    metric: DiagMetric,
    before_clear_offset: f64,
    warmup_s: Option<f64>,
    rate: f64,
    divisor: f64,
    max: Option<f64>,
    ctx: &SignalCtx,
    depth: usize,
) -> f64 {
    let Some(idx) = ctx.units.iter().position(|u| u.name == unit_name) else {
        return 0.0;
    };
    let Some(diag) = ctx.units[idx].diagnostics.as_ref() else {
        return 0.0;
    };
    let clear = ctx.diag_clear.get(idx).copied().unwrap_or_default();
    let clock_now = match &diag.clock {
        Some(sig) => eval_named(sig, ctx, depth),
        None => ctx.t,
    };
    let run_since_clear = if clear.cleared {
        let diff = clock_now - clear.clear_clock;
        if diff.is_finite() {
            diff.max(0.0)
        } else {
            f64::NAN
        }
    } else {
        1e18
    };
    let first_stored_after = diag
        .faults
        .iter()
        .filter_map(|f| f.stored_after_s)
        .reduce(f64::min);
    let mil_before_clear = diag
        .faults
        .iter()
        .any(|f| f.before_clear == FaultBeforeClear::Stored);

    match metric {
        DiagMetric::TimeSinceClear => {
            if clear.cleared {
                run_since_clear
            } else {
                before_clear_offset + clock_now
            }
        }
        DiagMetric::TimeMilOn => {
            if !clear.cleared {
                if mil_before_clear {
                    before_clear_offset + clock_now
                } else {
                    0.0
                }
            } else if !run_since_clear.is_finite() {
                f64::NAN
            } else if let Some(at) = first_stored_after
                && run_since_clear >= at
            {
                run_since_clear - at
            } else {
                0.0
            }
        }
        DiagMetric::DistanceSinceClear => {
            let dist_now = match &diag.distance_signal {
                Some(sig) => eval_named(sig, ctx, depth),
                None => 0.0,
            };
            if !dist_now.is_finite() {
                return f64::NAN;
            }
            if clear.cleared {
                let diff = dist_now - clear.clear_distance;
                if diff.is_finite() {
                    diff.max(0.0)
                } else {
                    f64::NAN
                }
            } else {
                before_clear_offset + dist_now
            }
        }
        DiagMetric::DistanceMilOn => {
            let dist_now = match &diag.distance_signal {
                Some(sig) => eval_named(sig, ctx, depth),
                None => 0.0,
            };
            if !clear.cleared {
                if mil_before_clear {
                    before_clear_offset + dist_now
                } else {
                    0.0
                }
            } else if !run_since_clear.is_finite() {
                f64::NAN
            } else if let Some(at) = first_stored_after
                && run_since_clear >= at
            {
                if !dist_now.is_finite() {
                    return f64::NAN;
                }
                let t_on = ctx.engine_start + CRANK_SECONDS + clear.clear_clock + at;
                let on_ctx = SignalCtx { t: t_on, ..*ctx };
                let dist_on = match &diag.distance_signal {
                    Some(sig) => eval_named(sig, &on_ctx, depth),
                    None => 0.0,
                };
                let diff = dist_now - dist_on;
                if diff.is_finite() {
                    diff.max(0.0)
                } else {
                    f64::NAN
                }
            } else {
                0.0
            }
        }
        DiagMetric::FuelSinceClear => {
            let fuel_now = match &diag.fuel_signal {
                Some(sig) => eval_named(sig, ctx, depth),
                None => 0.0,
            };
            if !fuel_now.is_finite() {
                return f64::NAN;
            }
            if clear.cleared {
                let diff = fuel_now - clear.clear_fuel;
                if diff.is_finite() {
                    diff.max(0.0)
                } else {
                    f64::NAN
                }
            } else {
                before_clear_offset + fuel_now
            }
        }
        DiagMetric::WarmupsSinceClear => {
            if !clock_now.is_finite() || (clear.cleared && !clear.clear_clock.is_finite()) {
                return f64::NAN;
            }
            let warm_at = warmup_s.unwrap_or_else(|| warm_up_run_time(ctx.condition));
            let warmed_now = clock_now >= warm_at;
            let mut count = if clear.cleared {
                0.0
            } else {
                before_clear_offset
            };
            if warmed_now && (!clear.cleared || clear.clear_clock < warm_at) {
                count += 1.0;
            }
            count
        }
        DiagMetric::CycleRun => {
            if !clock_now.is_finite() || !run_since_clear.is_finite() {
                f64::NAN
            } else {
                clock_now.min(run_since_clear)
            }
        }
        DiagMetric::MisfireCurrent => {
            if !clock_now.is_finite() || !run_since_clear.is_finite() {
                return f64::NAN;
            }
            let cycle_run = clock_now.min(run_since_clear);
            let v = ((cycle_run * rate) / divisor).floor();
            if !v.is_finite() {
                return f64::NAN;
            }
            match max {
                Some(m) => v.min(m),
                None => v,
            }
        }
        DiagMetric::MisfireAverage => {
            if !clear.cleared {
                before_clear_offset
            } else if !run_since_clear.is_finite() {
                f64::NAN
            } else {
                let v = ((run_since_clear * rate) / divisor).floor();
                if !v.is_finite() {
                    return f64::NAN;
                }
                match max {
                    Some(m) => v.min(m),
                    None => v,
                }
            }
        }
    }
}

/// Clamps only when the bounds are usable: lo <= hi and neither is NaN.
/// Otherwise the value stays as it is, so a bad pack cannot panic here.
fn interp(points: &[(f64, f64)], x: f64, step: bool) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    if x <= points[0].0 {
        return points[0].1;
    }
    if x >= points[points.len() - 1].0 {
        return points[points.len() - 1].1;
    }
    for pair in points.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        if x >= x0 && x <= x1 {
            if step || (x1 - x0).abs() < f64::EPSILON {
                return y0;
            }
            let f = (x - x0) / (x1 - x0);
            return finite(y0 + (y1 - y0) * f);
        }
    }
    points[points.len() - 1].1
}

/// Noise for one request. The counter is the request count, so the same
/// seed and the same requests give the same noise, whatever the wall clock
/// reads. (The demo clock follows real time unless a test sets it.)
fn noise_value(amplitude: f64, seed: u64, request_count: u64) -> f64 {
    (unit_at(seed, request_count) * 2.0 - 1.0) * amplitude
}

fn slosh_value(amplitude: f64, period_s: f64, damping: f64, seed: u64, t: f64) -> f64 {
    let phase = unit_at(seed, 0) * std::f64::consts::TAU;
    let period = if period_s.abs() < 1e-9 { 1.0 } else { period_s };
    let decay = if damping > 0.0 {
        (-damping * t.max(0.0)).exp()
    } else {
        1.0
    };
    amplitude * decay * (std::f64::consts::TAU * t / period + phase).sin()
}

fn stream_seed(ctx: &SignalCtx, name: &str, position: usize, explicit: Option<u64>) -> u64 {
    explicit.unwrap_or_else(|| derive(ctx.seed, "signal", name, position))
}

/// Longest chain of named signals the loader accepts, counted in named
/// signals. Only a named signal adds to the depth, so a chain of this many
/// named signals is evaluated completely.
pub(super) const MAX_SIGNAL_DEPTH: usize = 16;

pub(super) fn eval_named(name: &str, ctx: &SignalCtx, depth: usize) -> f64 {
    // The loader refuses cycles and chains deeper than MAX_SIGNAL_DEPTH, so
    // this guard only stops a pack that was never loaded through it.
    if depth >= MAX_SIGNAL_DEPTH {
        return f64::NAN;
    }
    let Some(signal) = ctx.signals.get(name) else {
        return f64::NAN;
    };
    if let Some(v) = ctx.overrides.get(name) {
        return *v;
    }
    eval_signal(signal, name, 0, ctx, depth + 1)
}

/// `depth` is the number of named signals entered so far. Inline parts of a
/// signal (the base of a chain) do not add to it.
fn eval_input(input: &Option<String>, ctx: &SignalCtx, depth: usize, current: f64) -> f64 {
    match input {
        Some(other) => eval_named(other, ctx, depth),
        None => current,
    }
}

/// Deterministic internal slot name for a formula nested inside another signal
/// (for example `outer#math.1`, `outer#if.then`, `outer#steps.base`).
/// Authors cannot read it with `val{...}` because it is not in `pack.signals`.
pub(super) fn nested_slot_name(parent: &str, segment: &str) -> String {
    if parent.contains('#') {
        format!("{parent}.{segment}")
    } else {
        format!("{parent}#{segment}")
    }
}

pub(super) fn eval_cmp(lhs: f64, op: CmpOp, value: f64) -> bool {
    match op {
        CmpOp::Eq => (lhs - value).abs() < 1e-12,
        CmpOp::Ne => (lhs - value).abs() >= 1e-12,
        CmpOp::Lt => lhs < value,
        CmpOp::Lte => lhs <= value,
        CmpOp::Gt => lhs > value,
        CmpOp::Gte => lhs >= value,
    }
}

pub(super) fn eval_signal(
    signal: &Signal,
    name: &str,
    position: usize,
    ctx: &SignalCtx,
    depth: usize,
) -> f64 {
    eval_signal_at(signal, name, name, position, ctx, depth)
}

pub(super) fn eval_signal_at(
    signal: &Signal,
    name: &str,
    slot: &str,
    position: usize,
    ctx: &SignalCtx,
    depth: usize,
) -> f64 {
    match signal {
        Signal::Const(v) => *v,
        Signal::Builtin(b) => {
            if let Some(key) = b.strip_prefix("schedule.") {
                eval_schedule_builtin(key, ctx)
            } else {
                builtin(b, ctx)
            }
        }
        Signal::Ramp {
            from,
            to,
            seconds,
            repeat,
        } => {
            if *seconds <= 0.0 {
                return *to;
            }
            let mut x = ctx.t / seconds;
            if *repeat {
                x = x.rem_euclid(1.0);
            } else {
                x = x.clamp(0.0, 1.0);
            }
            finite(from + (to - from) * x)
        }
        Signal::Curve {
            input,
            points,
            step,
        } => {
            let x = eval_named(input, ctx, depth);
            interp(points, x, *step)
        }
        Signal::Noise {
            input,
            amplitude,
            seed,
        } => {
            let base = eval_input(input, ctx, depth, 0.0);
            base + noise_value(
                *amplitude,
                stream_seed(ctx, name, position, *seed),
                ctx.request_count,
            )
        }
        Signal::Slosh {
            input,
            amplitude,
            period_s,
            seed,
            damping,
        } => {
            let base = eval_input(input, ctx, depth, 0.0);
            base + slosh_value(
                *amplitude,
                *period_s,
                *damping,
                stream_seed(ctx, name, position, *seed),
                ctx.t,
            )
        }
        Signal::Steps { base, steps } => {
            let mut value = match base {
                Some(b) => match b.as_ref() {
                    SignalOrName::Name(n) => eval_named(n, ctx, depth),
                    SignalOrName::Signal(s) => {
                        let child_slot = nested_slot_name(slot, "steps.base");
                        eval_signal_at(s, name, &child_slot, position, ctx, depth)
                    }
                },
                None => 0.0,
            };
            if !value.is_finite() {
                return f64::NAN;
            }
            for (at, v) in steps {
                if ctx.t >= *at {
                    value = *v;
                }
            }
            value
        }
        Signal::Sequence { values, repeat } => {
            if values.is_empty() {
                return 0.0;
            }
            // Each sequence signal counts its own reads, like a reply
            // sequence counts the requests for that reply: the first read
            // gives values[0], and other requests do not move it on.
            let len = values.len();
            let mut counters = ctx.signal_sequences.borrow_mut();
            let slot = counters.entry(name.to_string()).or_insert(0);
            let index = *slot;
            if index >= len {
                if *repeat {
                    *slot = 1;
                    values[0]
                } else {
                    values[len - 1]
                }
            } else {
                *slot = index + 1;
                values[index]
            }
        }
        Signal::Hold { signal, seconds } => {
            let period = if *seconds <= 0.0 { 1.0 } else { *seconds };
            let held_t = (ctx.t / period).floor() * period;
            let held = SignalCtx { t: held_t, ..*ctx };
            eval_named(signal, &held, depth)
        }
        Signal::Diag {
            unit,
            metric,
            before_clear_offset,
            warmup_s,
            rate,
            divisor,
            max,
        } => eval_diag(
            unit,
            *metric,
            *before_clear_offset,
            *warmup_s,
            *rate,
            *divisor,
            *max,
            ctx,
            depth,
        ),
        Signal::If {
            signal,
            op,
            value,
            then,
            otherwise,
        } => {
            let lhs = eval_named(signal, ctx, depth);
            if !lhs.is_finite() {
                return f64::NAN;
            }
            let cond = eval_cmp(lhs, *op, *value);
            let (branch, seg) = if cond {
                (then, "if.then")
            } else {
                (otherwise, "if.else")
            };
            match branch.as_ref() {
                SignalOrName::Name(n) => eval_named(n, ctx, depth),
                SignalOrName::Signal(s) => {
                    let child_slot = nested_slot_name(slot, seg);
                    eval_signal_at(s, name, &child_slot, position + 1, ctx, depth)
                }
            }
        }
        Signal::Math { op, args } => {
            if args.is_empty() {
                return 0.0;
            }
            let eval_arg = |arg: &SignalOrName, i: usize| -> f64 {
                match arg {
                    SignalOrName::Name(n) => eval_named(n, ctx, depth),
                    SignalOrName::Signal(s) => {
                        let child_slot = nested_slot_name(slot, &format!("math.{i}"));
                        eval_signal_at(s, name, &child_slot, position + i + 1, ctx, depth)
                    }
                }
            };
            let mut acc = eval_arg(&args[0], 0);
            if !acc.is_finite() {
                return f64::NAN;
            }
            for (i, arg) in args.iter().enumerate().skip(1) {
                let rhs = eval_arg(arg, i);
                if !rhs.is_finite() {
                    return f64::NAN;
                }
                acc = match op {
                    MathOp::Add => acc + rhs,
                    MathOp::Sub => acc - rhs,
                    MathOp::Mul => acc * rhs,
                    MathOp::Div => {
                        if rhs.abs() < 1e-15 {
                            0.0
                        } else {
                            acc / rhs
                        }
                    }
                    MathOp::Min => acc.min(rhs),
                    MathOp::Max => acc.max(rhs),
                };
            }
            finite(acc)
        }
        Signal::J1939Dm { node, metric } => {
            if ctx.j1939.is_some_and(|j| j.dm_flag(node, *metric)) {
                1.0
            } else {
                0.0
            }
        }
        Signal::Formula(_) => ctx.formula_values.get(slot).flatten().unwrap_or(f64::NAN),
        Signal::Chain { .. } => eval_chain_value(signal, name, slot, position, ctx, depth)
            .number()
            .unwrap_or(f64::NAN),
    }
}

/// A pack signal keeps a finite number or a text with whatever number the text
/// carries. A number that is not finite is no value.
pub(super) fn pack_value(
    value: caruspex_equation::EquationValue,
) -> Option<caruspex_equation::EquationValue> {
    match value {
        caruspex_equation::EquationValue::Number(n) => n
            .is_finite()
            .then_some(caruspex_equation::EquationValue::Number(n)),
        text @ caruspex_equation::EquationValue::Text { .. } => Some(text),
    }
}

fn carried_stored(ctx: &SignalCtx, slot: &str) -> caruspex_equation::ChainValue {
    match ctx.formula_values.value(slot) {
        Some(v) => caruspex_equation::ChainValue::Value(v),
        None => caruspex_equation::ChainValue::Missing,
    }
}

fn eval_chain_value(
    signal: &Signal,
    name: &str,
    slot: &str,
    position: usize,
    ctx: &SignalCtx,
    depth: usize,
) -> caruspex_equation::ChainValue {
    let Signal::Chain { base, stages, .. } = signal else {
        return caruspex_equation::ChainValue::Missing;
    };
    // 642-J8: stored chains (formula base or stateful/random stages)
    // already hold their chain-end value in formula_values.
    if ctx.formula_values.get(slot).is_some()
        && !chain_reads_at_other_time(ctx.formula_values.sampling, ctx.t, signal)
    {
        return carried_stored(ctx, slot);
    }
    let mut current = match eval_signal_value_at(base, name, slot, position, ctx, depth) {
        Some(v) => caruspex_equation::ChainValue::Value(v),
        None => caruspex_equation::ChainValue::Missing,
    };
    let values = SignalCtxValues {
        ctx,
        depth: depth + 1,
    };
    for (i, stage) in stages.iter().enumerate() {
        if !stage.spec.enabled {
            continue;
        }
        let draw = direct_stage_draw(stage, slot, i, ctx);
        let formula = caruspex_equation::chains::CompiledStageFormula {
            equation: stage.equation.clone(),
            state_key: 0,
        };
        let helpers: Vec<(String, caruspex_equation::chains::CompiledStageFormula)> = stage
            .helpers
            .iter()
            .map(|(n, eq)| {
                (
                    n.clone(),
                    caruspex_equation::chains::CompiledStageFormula {
                        equation: eq.clone(),
                        state_key: 0,
                    },
                )
            })
            .collect();
        current = caruspex_equation::chains::eval_pack_formula_stage(
            &stage.spec,
            &formula,
            &helpers,
            current.input(),
            &values,
            None,
            ctx.t,
            ctx.curves,
            draw,
        );
    }
    current
}

pub(super) fn eval_named_value(
    name: &str,
    ctx: &SignalCtx,
    depth: usize,
) -> Option<caruspex_equation::EquationValue> {
    if depth >= MAX_SIGNAL_DEPTH {
        return None;
    }
    let signal = ctx.signals.get(name)?;
    if let Some(&v) = ctx.overrides.get(name) {
        return pack_value(caruspex_equation::EquationValue::Number(v));
    }
    eval_signal_value_at(signal, name, name, 0, ctx, depth + 1)
}

/// Like ~eval_signal_at~, but keeps a text result with its carried number.
pub(super) fn eval_signal_value_at(
    signal: &Signal,
    name: &str,
    slot: &str,
    position: usize,
    ctx: &SignalCtx,
    depth: usize,
) -> Option<caruspex_equation::EquationValue> {
    match signal {
        Signal::Formula(_) => ctx.formula_values.value(slot),
        Signal::Chain { .. } => eval_chain_value(signal, name, slot, position, ctx, depth)
            .input()
            .and_then(pack_value),
        Signal::Hold { signal, seconds } => {
            let held = if *seconds <= 0.0 { 1.0 } else { *seconds };
            let held_t = (ctx.t / held).floor() * held;
            let held_ctx = SignalCtx { t: held_t, ..*ctx };
            eval_named_value(signal, &held_ctx, depth)
        }
        Signal::If {
            signal: condition,
            op,
            value,
            then,
            otherwise,
        } => {
            let lhs = eval_named(condition, ctx, depth);
            if !lhs.is_finite() {
                return None;
            }
            let (branch, seg) = if eval_cmp(lhs, *op, *value) {
                (then, "if.then")
            } else {
                (otherwise, "if.else")
            };
            match branch.as_ref() {
                SignalOrName::Name(n) => eval_named_value(n, ctx, depth),
                SignalOrName::Signal(inner) => {
                    let child = nested_slot_name(slot, seg);
                    eval_signal_value_at(inner, name, &child, position + 1, ctx, depth)
                }
            }
        }
        _ => pack_value(caruspex_equation::EquationValue::Number(eval_signal_at(
            signal, name, slot, position, ctx, depth,
        ))),
    }
}

fn chain_has_formula(signal: &Signal) -> bool {
    match signal {
        Signal::Formula(_) => true,
        Signal::Chain { base, .. } => chain_has_formula(base),
        _ => false,
    }
}

/// Non-formula chains remain functions of time outside the stored simulation
/// step: before the first step, or when a reader asks for another time (for
/// example a held historical value). Formula chains keep their stored values.
pub(super) fn chain_reads_at_other_time(
    sampling: Option<ChainSampling<'_>>,
    t: f64,
    signal: &Signal,
) -> bool {
    let Some(sampling) = sampling else {
        return false;
    };
    if !matches!(signal, Signal::Chain { .. }) || chain_has_formula(signal) {
        return false;
    }
    match sampling.step {
        None => true,
        Some(step) => requested_step(sampling.step_s, t) != step,
    }
}

fn requested_step(step_s: f64, t: f64) -> i64 {
    ((t / step_s) + 1e-9).floor().max(0.0) as i64
}

/// Deterministic draws for a direct read, using the same stage seed as the
/// simulation without changing the simulation's state.
fn direct_stage_draw(
    stage: &PackChainStage,
    slot: &str,
    i: usize,
    ctx: &SignalCtx,
) -> caruspex_equation::PackEvalContext {
    let Some(sampling) = ctx.formula_values.sampling else {
        return caruspex_equation::PackEvalContext::default();
    };
    let stream_seed = stage.seed.unwrap_or_else(|| {
        derive(
            ctx.seed,
            "signal_stage",
            &format!("{}:{}:{}", sampling.pack_id, slot, i),
            i,
        )
    });
    let mut run_keep = false;
    stage.visit_equations(&mut |eq| run_keep |= eq.uses_run_keep());
    let counter = if run_keep {
        0
    } else {
        requested_step(sampling.step_s, ctx.t) as u64
    };
    caruspex_equation::PackEvalContext {
        stream_seed,
        counter,
    }
}

struct SignalCtxValues<'a> {
    ctx: &'a SignalCtx<'a>,
    depth: usize,
}

impl caruspex_equation::EquationValues for SignalCtxValues<'_> {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, name: &str) -> Option<caruspex_equation::EquationValue> {
        eval_named_value(name, self.ctx, self.depth)
    }
    fn by_pid(&self, _pid: &str) -> Option<caruspex_equation::EquationValue> {
        None
    }
    fn knows(&self, reference: &str) -> bool {
        self.ctx.signals.contains_key(reference) || self.ctx.overrides.contains_key(reference)
    }
}

/// A value that overflowed to infinity or NaN is sent as 0.
fn finite(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

pub(super) fn encode_value(value: f64, encode: Encode) -> Vec<u8> {
    let value = finite(value);
    let round = |v: f64| finite(v.round());
    match encode {
        Encode::U8 => vec![round(value).clamp(0.0, 255.0) as u8],
        Encode::U16 => {
            let v = round(value).clamp(0.0, 65535.0) as u32;
            vec![(v >> 8) as u8, v as u8]
        }
        Encode::U16Times4 => {
            let v = round(value * 4.0).clamp(0.0, 65535.0) as u32;
            vec![(v >> 8) as u8, v as u8]
        }
        Encode::Percent => vec![round(value * 255.0 / 100.0).clamp(0.0, 255.0) as u8],
        Encode::I16 => {
            let v = round(value).clamp(-32768.0, 32767.0) as i32 as u16;
            vec![(v >> 8) as u8, v as u8]
        }
        Encode::U32 => {
            let v = round(value).clamp(0.0, 4_294_967_295.0) as u64;
            vec![(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]
        }
        Encode::Ascii => round(value).to_string().into_bytes(),
    }
}

/// Encodes a sequence of bit/byte fields into a byte vector.
/// Numeric fields follow `raw = (value - offset) / scale` (matching DBC / OBD / J1939).
pub(super) fn encode_fields(fields: &[Field], mut eval_signal: impl FnMut(&str) -> f64) -> Vec<u8> {
    let total_bits: usize = fields.iter().map(Field::bit_len).sum();
    let mut out = vec![0u8; total_bits.div_ceil(8)];
    let mut bit_pos: usize = 0;

    for field in fields {
        match &field.source {
            FieldSource::Bytes(bytes) => {
                let byte_pos = bit_pos / 8;
                out[byte_pos..byte_pos + bytes.len()].copy_from_slice(bytes);
                bit_pos += bytes.len() * 8;
            }
            FieldSource::Text { text, pad } => {
                let byte_pos = bit_pos / 8;
                let width = field.bit_len() / 8;
                let src = text.as_bytes();
                let copy_len = src.len().min(width);
                out[byte_pos..byte_pos + copy_len].copy_from_slice(&src[..copy_len]);
                for b in &mut out[byte_pos + copy_len..byte_pos + width] {
                    *b = *pad;
                }
                bit_pos += width * 8;
            }
            FieldSource::Signal(_) | FieldSource::Const(_) => {
                let value = match &field.source {
                    FieldSource::Signal(name) => eval_signal(name),
                    FieldSource::Const(v) => *v,
                    _ => unreachable!(),
                };
                let bits = usize::from(field.bits);
                let raw = finite((finite(value) - field.offset) / field.scale);
                let rounded = finite(match field.round {
                    Round::Nearest => raw.round(),
                    Round::Floor => raw.floor(),
                    Round::Ceil => raw.ceil(),
                    Round::Trunc => raw.trunc(),
                });
                let encoded: u64 = if field.signed {
                    let min = -(1i64 << (bits - 1));
                    let max = (1i64 << (bits - 1)) - 1;
                    let clamped = rounded.clamp(min as f64, max as f64) as i64;
                    let mask = if bits == 64 {
                        u64::MAX
                    } else {
                        (1u64 << bits) - 1
                    };
                    (clamped as u64) & mask
                } else {
                    let max = (1u64 << bits) - 1;
                    rounded.clamp(0.0, max as f64) as u64
                };
                match field.endian {
                    Endian::Little => {
                        let byte_pos = bit_pos / 8;
                        let nbytes = bits / 8;
                        for i in 0..nbytes {
                            out[byte_pos + i] = ((encoded >> (8 * i)) & 0xFF) as u8;
                        }
                        bit_pos += bits;
                    }
                    Endian::Big => {
                        for i in (0..bits).rev() {
                            let bit = ((encoded >> i) & 1) as u8;
                            if bit != 0 {
                                out[bit_pos / 8] |= 1 << (7 - (bit_pos % 8));
                            }
                            bit_pos += 1;
                        }
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::VehiclePack;

    #[test]
    fn chains_of_up_to_16_named_signals_keep_their_value() {
        for n in [8usize, 12, 16] {
            let mut signals = Vec::new();
            for i in 0..n {
                if i + 1 < n {
                    // Every other step goes through a chain, whose inline base
                    // must not count as a named signal.
                    let then = if i % 2 == 0 {
                        r#","then":[{"clamp":[0,1000]}]"#
                    } else {
                        ""
                    };
                    signals.push(format!(
                        r#""s{i}":{{"curve":{{"input":"s{}","points":[[0,0],[1000,1000]]}}{then}}}"#,
                        i + 1
                    ));
                } else {
                    signals.push(format!(r#""s{i}":{{"const":42}}"#));
                }
            }
            let text = format!(
                r#"{{"format":1,"id":"x","protocol":"6","units":[],"signals":{{{}}}}}"#,
                signals.join(",")
            );
            let pack = VehiclePack::from_json(&text).unwrap_or_else(|e| panic!("{n}: {e}"));
            let overrides = BTreeMap::new();
            let formula_values = FormulaValues::empty();
            let sequences = std::cell::RefCell::new(BTreeMap::new());
            let ctx = SignalCtx {
                t: 0.0,
                request_count: 0,
                seed: 0,
                engine_start: 0.0,
                overrides: &overrides,
                formula_values,
                curves: &caruspex_equation::LookupTables::default(),
                signals: &pack.signals,
                signal_sequences: &sequences,
                schedule: None,
                units: &pack.units,
                diag_clear: &[],
                j1939: None,
                service: None,
                condition: pack.condition,
            };
            assert_eq!(eval_named("s0", &ctx, 0), 42.0, "chain of {n}");
        }
    }

    #[test]
    fn unknown_signal_and_depth_guard_return_nan_and_propagate() {
        let mut signals = BTreeMap::new();
        signals.insert("known".to_string(), Signal::Const(5.0));
        signals.insert(
            "curve_missing".to_string(),
            Signal::Curve {
                input: "nope".to_string(),
                points: vec![(0.0, 1.0), (10.0, 2.0)],
                step: false,
            },
        );
        signals.insert(
            "noise_missing".to_string(),
            Signal::Noise {
                input: Some("nope".to_string()),
                amplitude: 1.0,
                seed: Some(1),
            },
        );
        signals.insert(
            "slosh_missing".to_string(),
            Signal::Slosh {
                input: Some("nope".to_string()),
                amplitude: 1.0,
                period_s: 2.0,
                seed: Some(1),
                damping: 0.0,
            },
        );
        signals.insert(
            "steps_missing".to_string(),
            Signal::Steps {
                base: Some(Box::new(SignalOrName::Name("nope".to_string()))),
                steps: vec![(0.0, 99.0)],
            },
        );
        signals.insert(
            "hold_missing".to_string(),
            Signal::Hold {
                signal: "nope".to_string(),
                seconds: 1.0,
            },
        );
        signals.insert(
            "if_missing".to_string(),
            Signal::If {
                signal: "nope".to_string(),
                op: CmpOp::Ne,
                value: 1.0,
                then: Box::new(SignalOrName::Name("known".to_string())),
                otherwise: Box::new(SignalOrName::Name("known".to_string())),
            },
        );
        signals.insert(
            "math_min_missing".to_string(),
            Signal::Math {
                op: MathOp::Min,
                args: vec![
                    SignalOrName::Name("known".to_string()),
                    SignalOrName::Name("nope".to_string()),
                ],
            },
        );
        signals.insert(
            "chain_missing".to_string(),
            Signal::Chain {
                base: Box::new(Signal::Hold {
                    signal: "nope".to_string(),
                    seconds: 1.0,
                }),
                stages: vec![
                    PackChainStage::from_formula(
                        "quantize",
                        "ROUND(INPUT() / 1.0) * 1.0".to_string(),
                        None,
                    ),
                    PackChainStage::from_formula(
                        "clamp",
                        "CLAMP(INPUT():0.0:100.0)".to_string(),
                        None,
                    ),
                ],
                step_times: Vec::new(),
            },
        );

        let mut overrides = BTreeMap::new();
        overrides.insert("nope".to_string(), 77.0);
        let formula_values = FormulaValues::empty();
        let sequences = std::cell::RefCell::new(BTreeMap::new());
        let ctx = SignalCtx {
            t: 10.0,
            request_count: 1,
            seed: 1,
            engine_start: 0.0,
            overrides: &overrides,
            formula_values,
            curves: &caruspex_equation::LookupTables::default(),
            signals: &signals,
            signal_sequences: &sequences,
            schedule: None,
            units: &[],
            diag_clear: &[],
            j1939: None,
            service: None,
            condition: Condition::default(),
        };

        assert!(eval_named("nope", &ctx, 0).is_nan());
        assert!(eval_named("known", &ctx, MAX_SIGNAL_DEPTH).is_nan());
        for name in [
            "curve_missing",
            "noise_missing",
            "slosh_missing",
            "steps_missing",
            "hold_missing",
            "if_missing",
            "math_min_missing",
            "chain_missing",
        ] {
            assert!(eval_named(name, &ctx, 0).is_nan(), "{name} should be NaN");
        }
    }
}
