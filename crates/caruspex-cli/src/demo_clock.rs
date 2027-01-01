//! The demo clock in the command line tool (`--demo-clock`).
//!
//! The same startup options as the app select one demo vehicle or recording
//! and the timing settings. The tool connects to it on one shared run time,
//! and `log` paces its lines and counts `--seconds` and silence in run time.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use caruspex_demo::{
    AppProcessing, CostProfile, DemoRunClock, DemoSeed, DemoTiming, IdleMode, Pacing, Preset,
    SimLatency, VehiclePack, resolve_seed,
};
use caruspex_record::ReplayClock;

use crate::args::Options;

/// The demo clock options of the command line, as given.
#[derive(Clone, Debug, Default)]
pub(crate) struct DemoClockArgs {
    pub demo_clock: bool,
    pub demo_config: Option<String>,
    pub demo_vehicle: Option<String>,
    pub demo_vehicle_count: u32,
    pub demo_count: u32,
    pub demo_pack_count: u32,
    pub replay_count: u32,
    pub demo_start_date: Option<String>,
    pub demo_rate: Option<String>,
    pub demo_script: Option<String>,
    pub demo_preset: Option<String>,
    pub demo_sim_latency: Option<String>,
    pub demo_group_latency: Option<String>,
    pub demo_app_processing: Option<String>,
    pub demo_idle: Option<String>,
    pub demo_cost_profile: Option<String>,
    pub demo_record_costs: Option<String>,
    pub demo_log_scheduling: bool,
    pub replay_pacing: Option<String>,
}

impl DemoClockArgs {
    fn any_option(&self) -> bool {
        self.demo_config.is_some()
            || self.demo_vehicle.is_some()
            || self.demo_start_date.is_some()
            || self.demo_rate.is_some()
            || self.demo_script.is_some()
            || self.demo_preset.is_some()
            || self.demo_sim_latency.is_some()
            || self.demo_group_latency.is_some()
            || self.demo_app_processing.is_some()
            || self.demo_idle.is_some()
            || self.demo_cost_profile.is_some()
            || self.demo_record_costs.is_some()
            || self.demo_log_scheduling
            || self.replay_pacing.is_some()
    }
}

#[derive(Clone, Debug)]
pub(crate) enum CliVehicle {
    Builtin,
    Truck,
    Pack { pack: Arc<VehiclePack>, seed: u64 },
    Replay { path: String },
}

#[derive(Clone, Debug)]
pub(crate) struct CliDemoClock {
    pub vehicle: CliVehicle,
    pub clock: DemoRunClock,
    pub script: Option<Vec<caruspex_demo::demo_script::ScriptCommand>>,
    pub record_costs: Option<String>,
}

struct RawConfig {
    vehicle: Option<serde_json::Value>,
    seed: Option<serde_json::Value>,
    start_date: Option<String>,
    rate: Option<serde_json::Value>,
    preset: Option<String>,
    sim_latency: Option<String>,
    group_latency: Option<f64>,
    app_processing: Option<String>,
    idle: Option<String>,
    cost_profile: Option<String>,
    record_costs: Option<String>,
    log_scheduling: Option<bool>,
    // Only the app writes clock events; the shared file may still name them.
    #[allow(dead_code)]
    debug_clock_events: Option<bool>,
    replay_pacing: Option<String>,
    script: Option<String>,
}

fn opt_string(
    obj: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<Option<String>, String> {
    match obj.get(key) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(s)) => Ok(Some(s.clone())),
        Some(other) => Err(format!(
            "invalid --demo-config {key}: {other}, expected a string"
        )),
    }
}

impl RawConfig {
    fn parse(text: &str) -> Result<Self, String> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let obj = v
            .as_object()
            .ok_or_else(|| "expected a JSON object".to_string())?;
        for key in obj.keys() {
            if !matches!(
                key.as_str(),
                "vehicle"
                    | "seed"
                    | "start_date"
                    | "rate"
                    | "preset"
                    | "sim_latency"
                    | "group_latency"
                    | "app_processing"
                    | "idle"
                    | "cost_profile"
                    | "record_costs"
                    | "log_scheduling"
                    | "debug_clock_events"
                    | "replay_pacing"
                    | "script"
            ) {
                return Err(format!("unknown key {key:?}"));
            }
        }
        let group_latency = match obj.get("group_latency") {
            None | Some(serde_json::Value::Null) => None,
            Some(v) => Some(
                v.as_f64()
                    .ok_or_else(|| format!("invalid group_latency {v}"))?,
            ),
        };
        Ok(Self {
            vehicle: obj.get("vehicle").cloned(),
            seed: obj.get("seed").cloned(),
            start_date: opt_string(obj, "start_date")?,
            rate: obj.get("rate").cloned(),
            preset: opt_string(obj, "preset")?,
            sim_latency: opt_string(obj, "sim_latency")?,
            group_latency,
            app_processing: opt_string(obj, "app_processing")?,
            idle: opt_string(obj, "idle")?,
            cost_profile: opt_string(obj, "cost_profile")?,
            record_costs: opt_string(obj, "record_costs")?,
            log_scheduling: match obj.get("log_scheduling") {
                None | Some(serde_json::Value::Null) => None,
                Some(serde_json::Value::Bool(b)) => Some(*b),
                Some(other) => {
                    return Err(format!(
                        "invalid --demo-config log_scheduling: {other}, expected a boolean"
                    ));
                }
            },
            debug_clock_events: match obj.get("debug_clock_events") {
                None | Some(serde_json::Value::Null) => None,
                Some(serde_json::Value::Bool(b)) => Some(*b),
                Some(other) => {
                    return Err(format!(
                        "invalid --demo-config debug_clock_events: {other}, expected a boolean"
                    ));
                }
            },
            replay_pacing: opt_string(obj, "replay_pacing")?,
            script: opt_string(obj, "script")?,
        })
    }
}

fn value_text(v: &serde_json::Value, what: &str) -> Result<String, String> {
    match v {
        serde_json::Value::String(s) => Ok(s.clone()),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        other => Err(format!("invalid {what} {other}")),
    }
}

fn parse_start_date(text: &str) -> Result<i64, String> {
    let trimmed = text.trim();
    if let Ok(ts) = trimmed.parse::<jiff::Timestamp>() {
        return Ok(ts.as_second());
    }
    if let Ok(dt) = trimmed.parse::<jiff::civil::DateTime>() {
        return jiff::tz::Offset::UTC
            .to_timestamp(dt)
            .map(|t| t.as_second())
            .map_err(|e| format!("invalid --demo-start-date {trimmed:?}: {e}"));
    }
    if let Ok(d) = trimmed.parse::<jiff::civil::Date>() {
        return jiff::tz::Offset::UTC
            .to_timestamp(d.at(0, 0, 0, 0))
            .map(|t| t.as_second())
            .map_err(|e| format!("invalid --demo-start-date {trimmed:?}: {e}"));
    }
    Err(format!(
        "invalid --demo-start-date {trimmed:?}: expected YYYY-MM-DD or ISO-8601 timestamp"
    ))
}

/// Resolves the demo clock of this run. `Ok(None)` without `--demo-clock`.
pub(crate) fn resolve(opt: &Options, truck: bool) -> Result<Option<CliDemoClock>, String> {
    let a = &opt.demo_clock_args;
    if !a.demo_clock {
        if a.any_option() {
            return Err("demo clock options require --demo-clock".to_string());
        }
        return Ok(None);
    }
    if !cfg!(any(test, feature = "demo-clock")) {
        return Err("this build has no demo clock, see docs/demo-clock.md".to_string());
    }
    if opt.port_given || !opt.tcp.is_empty() || !opt.enet.is_empty() || !opt.can_spec.is_empty() {
        return Err(
            "--demo-clock cannot be used with real hardware or network options (--port, --tcp, --enet, --can)"
                .to_string(),
        );
    }
    let selections = a.demo_vehicle_count + a.demo_count + a.demo_pack_count + a.replay_count;
    if selections > 1 {
        return Err(
            "at most one vehicle selection (--demo-vehicle, --demo, --demo-pack, --replay) may be given on the command line"
                .to_string(),
        );
    }
    let cfg: Option<RawConfig> = match &a.demo_config {
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read --demo-config {path}: {e}"))?;
            Some(
                RawConfig::parse(&text)
                    .map_err(|e| format!("invalid --demo-config {path}: {e}"))?,
            )
        }
        None => None,
    };

    let mut source: Option<String> = None;
    let mut vehicle_seed: Option<String> = None;
    if let Some(c) = &cfg
        && let Some(v) = &c.vehicle
    {
        if !v.is_object() {
            return Err(
                "demo config \"vehicle\" must be an object with \"source\" (lists are not supported)"
                    .to_string(),
            );
        }
        let src = v
            .get("source")
            .ok_or_else(|| "demo config \"vehicle\" needs \"source\"".to_string())?;
        source = Some(value_text(src, "vehicle source")?);
        if let Some(seed) = v.get("seed") {
            vehicle_seed = Some(value_text(seed, "vehicle seed")?);
        }
    }
    if let Some(spec) = &a.demo_vehicle {
        match spec.rsplit_once('@') {
            Some((left, right)) if !left.is_empty() && !right.is_empty() => {
                source = Some(left.to_string());
                vehicle_seed = Some(right.to_string());
            }
            _ => source = Some(spec.clone()),
        }
    } else if a.demo_count > 0 && opt.demo_pack.is_empty() {
        source = Some(if truck { "truck" } else { "builtin" }.to_string());
    } else if !opt.demo_pack.is_empty() && a.demo_pack_count > 0 {
        source = Some(opt.demo_pack.clone());
    } else if !opt.replay_path.is_empty() && a.replay_count > 0 {
        source = Some(opt.replay_path.clone());
    }
    let global_seed = if !opt.demo_seed.is_empty() {
        Some(opt.demo_seed.clone())
    } else if let Some(c) = &cfg
        && let Some(s) = &c.seed
    {
        Some(value_text(s, "seed")?)
    } else {
        None
    };
    let source = source.unwrap_or_else(|| if truck { "truck" } else { "builtin" }.to_string());
    let vehicle = load_vehicle(&source, vehicle_seed.as_deref(), global_seed.as_deref())?;
    let is_replay = matches!(vehicle, CliVehicle::Replay { .. });

    let start_date = a
        .demo_start_date
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.start_date.clone()));
    let start_date_unix_secs = match start_date {
        Some(s) => parse_start_date(&s)?,
        None => jiff::Timestamp::now().as_second(),
    };

    let preset = a
        .demo_preset
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.preset.clone()));
    let replay_pacing = a
        .replay_pacing
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.replay_pacing.clone()));
    let sim_latency = a
        .demo_sim_latency
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.sim_latency.clone()));
    let group_latency = match &a.demo_group_latency {
        Some(s) => Some(
            s.parse::<f64>()
                .map_err(|_| format!("invalid --demo-group-latency {s:?}"))?,
        ),
        None => cfg.as_ref().and_then(|c| c.group_latency),
    };
    let app_processing = a
        .demo_app_processing
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.app_processing.clone()));
    let idle = a
        .demo_idle
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.idle.clone()));
    let cfg_rate = match cfg.as_ref().and_then(|c| c.rate.as_ref()) {
        Some(v) => Some(value_text(v, "rate")?),
        None => None,
    };
    let rate = a.demo_rate.clone().or(cfg_rate);

    if let Some(p) = &replay_pacing {
        if !is_replay {
            return Err("--replay-pacing can only be used with a recording".to_string());
        }
        if preset.is_some() {
            return Err("--replay-pacing cannot be combined with --demo-preset".to_string());
        }
        if !matches!(p.as_str(), "realtime" | "fast") {
            return Err(format!(
                "unknown replay pacing {p:?}: expected realtime or fast"
            ));
        }
    }
    if is_replay && (sim_latency.is_some() || group_latency.is_some()) {
        return Err(
            "--demo-sim-latency and --demo-group-latency do not apply to recordings".to_string(),
        );
    }

    let mut timing = if let Some(p) = &preset {
        DemoTiming::preset(Preset::parse(p)?)
    } else if is_replay {
        let fast = replay_pacing.as_deref().unwrap_or("fast") == "fast";
        DemoTiming {
            preset: None,
            sim_latency: SimLatency::None,
            group_latency_ms: None,
            app_processing: AppProcessing::Zero,
            idle: if fast {
                IdleMode::Skip
            } else {
                IdleMode::Paced
            },
            pacing: if fast { Pacing::Max } else { Pacing::Rate(1.0) },
            cost_profile: None,
        }
    } else {
        DemoTiming::preset(Preset::Realistic)
    };
    if let Some(s) = &sim_latency {
        timing.sim_latency = SimLatency::parse(s)?;
    }
    if let Some(ms) = group_latency {
        timing.group_latency_ms = Some(ms);
    }
    if let Some(s) = &app_processing {
        timing.app_processing = AppProcessing::parse(s)?;
    }
    if let Some(s) = &rate {
        let p = Pacing::parse(s)?;
        timing.pacing = p;
        if is_replay && idle.is_none() {
            timing.idle = match p {
                Pacing::Rate(_) => IdleMode::Paced,
                Pacing::Max => IdleMode::Skip,
            };
        }
    }
    if let Some(s) = &idle {
        timing.idle = IdleMode::parse(s)?;
    }
    let profile = a
        .demo_cost_profile
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.cost_profile.clone()));
    if let Some(path) = profile {
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("cannot read cost profile {path}: {e}"))?;
        let p: CostProfile =
            serde_json::from_str(&text).map_err(|e| format!("invalid cost profile {path}: {e}"))?;
        timing.cost_profile = Some(p);
    }
    timing.validate()?;

    let script_path = a
        .demo_script
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.script.clone()));
    let script = script_path
        .as_deref()
        .map(crate::demo_script::load_cli_script)
        .transpose()?;
    let record_costs = a
        .demo_record_costs
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.record_costs.clone()));
    if let Some(path) = &record_costs {
        let output = crate::resolved_path(path);
        let inputs = [
            script_path.as_deref(),
            a.demo_config.as_deref(),
            a.demo_cost_profile.as_deref(),
            cfg.as_ref().and_then(|c| c.cost_profile.as_deref()),
            match &vehicle {
                CliVehicle::Replay { path } => Some(path.as_str()),
                _ => None,
            },
            (!opt.output.is_empty()).then_some(opt.output.as_str()),
            (!opt.record_path.is_empty()).then_some(opt.record_path.as_str()),
        ];
        for input in inputs.into_iter().flatten() {
            if output == crate::resolved_path(input) {
                return Err(format!(
                    "--demo-record-costs {path} names the same file as another input or output of this run"
                ));
            }
        }
    }

    let clock = DemoRunClock::new(timing, 0.0, start_date_unix_secs)?;
    let log_scheduling =
        a.demo_log_scheduling || cfg.as_ref().and_then(|c| c.log_scheduling).unwrap_or(false);
    clock.set_scheduling_log(log_scheduling);
    if record_costs.is_some() {
        crate::demo_script::check_recording(&clock, script.as_deref().unwrap_or(&[]))?;
    }
    Ok(Some(CliDemoClock {
        vehicle,
        clock,
        script,
        record_costs,
    }))
}

/// Scripts and cost recording run only in the polling loop of `log`.
pub(crate) fn check_command(command: &str, opt: &Options) -> Result<(), String> {
    let a = &opt.demo_clock_args;
    if command == "log" || !a.demo_clock || matches!(command, "help" | "--help" | "-h") {
        return Ok(());
    }
    let cfg = match &a.demo_config {
        Some(path) => std::fs::read_to_string(path)
            .ok()
            .and_then(|text| RawConfig::parse(&text).ok()),
        None => None,
    };
    if a.demo_script.is_some() || cfg.as_ref().is_some_and(|c| c.script.is_some()) {
        return Err(format!(
            "--demo-script (or script in --demo-config) runs only with the log command, not with {command}"
        ));
    }
    if a.demo_record_costs.is_some() || cfg.as_ref().is_some_and(|c| c.record_costs.is_some()) {
        return Err(format!(
            "--demo-record-costs (or record_costs in --demo-config) runs only with the log command, not with {command}"
        ));
    }
    Ok(())
}

fn load_vehicle(
    source: &str,
    vehicle_seed: Option<&str>,
    global_seed: Option<&str>,
) -> Result<CliVehicle, String> {
    let trimmed = source.trim();
    if trimmed.eq_ignore_ascii_case("builtin") {
        return Ok(CliVehicle::Builtin);
    }
    if trimmed.eq_ignore_ascii_case("truck") {
        return Ok(CliVehicle::Truck);
    }
    if trimmed.ends_with(".jsonl") {
        if !std::path::Path::new(trimmed).is_file() {
            return Err(format!("recording file cannot be read: {trimmed}"));
        }
        return Ok(CliVehicle::Replay {
            path: trimmed.to_string(),
        });
    }
    let pack = VehiclePack::load(trimmed)
        .map_err(|e| format!("unknown or unreadable demo vehicle source {trimmed:?}: {e}"))?;
    let seed_override = match vehicle_seed.or(global_seed) {
        Some(text) => Some(DemoSeed::parse(text)?),
        None => None,
    };
    let seed = resolve_seed(&pack, seed_override, None)
        .map_err(|e| format!("cannot resolve seed for pack {}: {e}", pack.id))?;
    Ok(CliVehicle::Pack { pack, seed })
}

/// The replay clock of a recording played on the demo clock.
pub(crate) struct CliReplayClock(pub DemoRunClock);

impl ReplayClock for CliReplayClock {
    fn now_ns(&self) -> u64 {
        self.0.now_ns()
    }
    fn is_paused(&self) -> bool {
        self.0.is_paused()
    }
    fn wait_until_ns(&self, target_ns: u64, cancel: &AtomicBool) -> bool {
        loop {
            if cancel.load(std::sync::atomic::Ordering::SeqCst) {
                return false;
            }
            if self.0.now_ns() >= target_ns {
                return true;
            }
            match self.0.wall_wait_for_scheduled(target_ns) {
                None => std::thread::sleep(std::time::Duration::from_millis(5)),
                Some(std::time::Duration::ZERO) => {
                    let _ = self.0.reach_scheduled_ns(target_ns);
                    return true;
                }
                Some(wait) => {
                    std::thread::sleep(wait.min(std::time::Duration::from_millis(20)));
                }
            }
        }
    }
    fn hold_computation(&self) {
        let _ = self.0.hold_for_computation();
    }
    fn finish_computation(&self) {
        let _ = self.0.finish_computation(0);
    }
}

/// Waits until run time reaches `target_ns`, following the rate and idle
/// setting: with idle `skip` or rate `max` it moves straight there.
pub(crate) fn wait_until_run_ns(clock: &DemoRunClock, target_ns: u64) -> Result<(), String> {
    loop {
        if clock.now_ns_checked()? >= target_ns {
            return Ok(());
        }
        match clock.wall_wait_for_idle(target_ns) {
            None => std::thread::sleep(std::time::Duration::from_millis(5)),
            Some(std::time::Duration::ZERO) => {
                clock.skip_to_ns(target_ns)?;
                return Ok(());
            }
            Some(wait) => std::thread::sleep(wait.min(std::time::Duration::from_millis(20))),
        }
    }
}

std::thread_local! {
    static CLI_CLOCK: std::cell::RefCell<Option<DemoRunClock>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn set_cli_clock(clock: Option<DemoRunClock>) {
    CLI_CLOCK.with(|c| *c.borrow_mut() = clock);
}

pub(crate) fn cli_clock() -> Option<DemoRunClock> {
    CLI_CLOCK.with(|c| c.borrow().clone())
}
