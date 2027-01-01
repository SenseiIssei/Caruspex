//! Startup configuration and validation for `--demo-clock`.

use std::path::Path;
use std::sync::Arc;

use caruspex_demo::{
    AppProcessing, CostProfile, DemoSeed, DemoTiming, IdleMode, Pacing, Preset, SimLatency,
    VehiclePack, resolve_seed,
};
use serde::Deserialize;

use crate::cli::Cli;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayPacingChoice {
    RealTime,
    Fast,
}

impl ReplayPacingChoice {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "realtime" => Ok(Self::RealTime),
            "fast" => Ok(Self::Fast),
            other => Err(format!(
                "unknown replay pacing {other:?}: expected realtime or fast"
            )),
        }
    }
}

#[derive(Clone, Debug)]
pub enum DemoVehicleChoice {
    Builtin,
    Truck,
    Pack {
        source: String,
        pack: Arc<VehiclePack>,
        seed: u64,
        display_name: String,
    },
    Replay {
        path: String,
        display_name: String,
    },
}

impl DemoVehicleChoice {
    pub fn is_replay(&self) -> bool {
        matches!(self, Self::Replay { .. })
    }

    pub fn display_name(&self) -> String {
        match self {
            Self::Builtin => {
                caruspex_i18n::l("Demo-Fahrzeug (eingebaut)", "Demo vehicle (built-in)").to_string()
            }
            Self::Truck => {
                caruspex_i18n::l("Demo-Lkw (eingebaut)", "Demo truck (built-in)").to_string()
            }
            Self::Pack { display_name, .. } => display_name.clone(),
            Self::Replay { display_name, .. } => display_name.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DemoStartupConfig {
    pub vehicle: DemoVehicleChoice,
    pub start_date_unix_secs: i64,
    pub timing: DemoTiming,
    pub replay_pacing: Option<ReplayPacingChoice>,
    pub script: Option<String>,
    pub record_costs: Option<String>,
    pub log_scheduling: bool,
    pub debug_clock_events: bool,
    pub connect_at_start: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfigFile {
    vehicle: Option<serde_json::Value>,
    seed: Option<String>,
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
    debug_clock_events: Option<bool>,
    replay_pacing: Option<String>,
    script: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVehicleObj {
    source: String,
    seed: Option<serde_json::Value>,
}

fn parse_seed_value(v: &serde_json::Value) -> Result<String, String> {
    match v {
        serde_json::Value::String(s) => Ok(s.clone()),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        other => Err(format!(
            "invalid vehicle seed {other}: expected a number or \"random\""
        )),
    }
}

fn parse_rate_value(v: &serde_json::Value) -> Result<String, String> {
    match v {
        serde_json::Value::String(s) => Ok(s.clone()),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        other => Err(format!(
            "invalid rate {other}: expected a positive number or \"max\""
        )),
    }
}

pub fn parse_start_date(text: &str) -> Result<i64, String> {
    let trimmed = text.trim();
    if let Ok(ts) = trimmed.parse::<jiff::Timestamp>() {
        return Ok(ts.as_second());
    }
    if let Ok(dt) = trimmed.parse::<jiff::civil::DateTime>() {
        let ts = jiff::tz::Offset::UTC
            .to_timestamp(dt)
            .map_err(|e| format!("invalid --demo-start-date {trimmed:?}: {e}"))?;
        return Ok(ts.as_second());
    }
    if let Ok(d) = trimmed.parse::<jiff::civil::Date>() {
        let ts = jiff::tz::Offset::UTC
            .to_timestamp(d.at(0, 0, 0, 0))
            .map_err(|e| format!("invalid --demo-start-date {trimmed:?}: {e}"))?;
        return Ok(ts.as_second());
    }
    Err(format!(
        "invalid --demo-start-date {trimmed:?}: expected YYYY-MM-DD or ISO-8601 timestamp"
    ))
}

fn split_vehicle_seed(spec: &str) -> (&str, Option<&str>) {
    if let Some((left, right)) = spec.rsplit_once('@')
        && !left.is_empty()
        && !right.is_empty()
    {
        return (left, Some(right));
    }
    (spec, None)
}

fn load_vehicle(
    source: &str,
    vehicle_seed: Option<&str>,
    global_seed: Option<&str>,
) -> Result<DemoVehicleChoice, String> {
    let trimmed = source.trim();
    if trimmed.eq_ignore_ascii_case("builtin") {
        return Ok(DemoVehicleChoice::Builtin);
    }
    if trimmed.eq_ignore_ascii_case("truck") {
        return Ok(DemoVehicleChoice::Truck);
    }
    if trimmed.ends_with(".jsonl") {
        let path = Path::new(trimmed);
        if !path.is_file() {
            return Err(format!("recording file cannot be read: {trimmed}"));
        }
        std::fs::File::open(path)
            .map_err(|e| format!("recording file cannot be read ({trimmed}): {e}"))?;
        let display_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(trimmed)
            .to_string();
        return Ok(DemoVehicleChoice::Replay {
            path: trimmed.to_string(),
            display_name,
        });
    }

    // Try shipped pack by id or pack file path via VehiclePack::load.
    let pack: Arc<VehiclePack> = VehiclePack::load(trimmed)
        .map_err(|e| format!("unknown or unreadable demo vehicle source {trimmed:?}: {e}"))?;

    let seed_override = match vehicle_seed.or(global_seed) {
        Some(text) => Some(DemoSeed::parse(text)?),
        None => None,
    };
    let resolved = resolve_seed(pack.as_ref(), seed_override, None)
        .map_err(|e| format!("cannot resolve seed for pack {}: {e}", pack.id))?;
    let display_name = pack.display_name("en");
    Ok(DemoVehicleChoice::Pack {
        source: trimmed.to_string(),
        pack,
        seed: resolved,
        display_name,
    })
}

fn load_cost_profile(path: &str) -> Result<CostProfile, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read cost profile {path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("invalid cost profile {path}: {e}"))
}

pub fn resolve(cli: &Cli) -> Result<Option<DemoStartupConfig>, String> {
    let any_demo_clock_opt = cli.demo_config.is_some()
        || cli.demo_vehicle.is_some()
        || cli.demo_seed.is_some()
        || cli.demo_start_date.is_some()
        || cli.demo_rate.is_some()
        || cli.demo_script.is_some()
        || cli.demo_preset.is_some()
        || cli.demo_sim_latency.is_some()
        || cli.demo_group_latency.is_some()
        || cli.demo_app_processing.is_some()
        || cli.demo_idle.is_some()
        || cli.demo_cost_profile.is_some()
        || cli.demo_record_costs.is_some()
        || cli.demo_log_scheduling
        || cli.demo_debug_clock_events
        || cli.replay_pacing.is_some()
        || cli.demo_pack.is_some();

    if !cli.demo_clock {
        if any_demo_clock_opt {
            return Err("demo clock options require --demo-clock".to_string());
        }
        return Ok(None);
    }
    if !cfg!(any(test, feature = "demo-clock")) {
        return Err("this build has no demo clock, see docs/demo-clock.md".to_string());
    }

    // Reject real hardware / network startup options.
    if cli.port.is_some()
        || cli.tcp.is_some()
        || cli.bluetooth.is_some()
        || cli.enet.is_some()
        || cli.can.is_some()
    {
        return Err(
            "--demo-clock cannot be used with real hardware or network options (--port, --tcp, --bluetooth, --enet, --can)"
                .to_string(),
        );
    }

    if cli.vehicle_cli_count > 1 {
        return Err(
            "at most one vehicle selection (--demo-vehicle, --demo, --demo-pack, --replay) may be given on the command line"
                .to_string(),
        );
    }

    let cfg: Option<RawConfigFile> = if let Some(path) = &cli.demo_config {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read --demo-config {path}: {e}"))?;
        let parsed: RawConfigFile = serde_json::from_str(&text)
            .map_err(|e| format!("invalid --demo-config {path}: {e}"))?;
        Some(parsed)
    } else {
        None
    };

    // Resolve vehicle: CLI overrides config file.
    let mut vehicle_source: Option<String> = None;
    let mut vehicle_seed: Option<String> = None;
    let mut connect_at_start = false;

    if let Some(raw_cfg) = &cfg
        && let Some(v_val) = &raw_cfg.vehicle
    {
        if !v_val.is_object() {
            return Err(
                "demo config \"vehicle\" must be an object with \"source\" (lists are not supported)"
                    .to_string(),
            );
        }
        let v_obj: RawVehicleObj = serde_json::from_value(v_val.clone())
            .map_err(|e| format!("invalid demo config \"vehicle\": {e}"))?;
        vehicle_source = Some(v_obj.source);
        if let Some(sv) = v_obj.seed {
            vehicle_seed = Some(parse_seed_value(&sv)?);
        }
    }

    if let Some(spec) = &cli.demo_vehicle {
        let (src, s) = split_vehicle_seed(spec);
        vehicle_source = Some(src.to_string());
        vehicle_seed = s.map(str::to_string);
    } else if cli.demo {
        vehicle_source = Some("builtin".to_string());
        vehicle_seed = None;
        connect_at_start = true;
    } else if let Some(pack) = &cli.demo_pack {
        vehicle_source = Some(pack.clone());
        vehicle_seed = None;
        connect_at_start = true;
    } else if let Some(replay) = &cli.replay {
        vehicle_source = Some(replay.clone());
        vehicle_seed = None;
        connect_at_start = true;
    }

    let global_seed = cli
        .demo_seed
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.seed.as_deref()));
    let source_str = vehicle_source.as_deref().unwrap_or("builtin");
    let vehicle = load_vehicle(source_str, vehicle_seed.as_deref(), global_seed)?;

    // Start date.
    let start_date_str = cli
        .demo_start_date
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.start_date.as_deref()));
    let start_date_unix_secs = match start_date_str {
        Some(s) => parse_start_date(s)?,
        None => jiff::Timestamp::now().as_second(),
    };

    // Merge timing options (CLI overrides config; preset applied first, then
    // individual overrides regardless of argument order).
    let preset_str = cli
        .demo_preset
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.preset.as_deref()));
    let replay_pacing_str = cli
        .replay_pacing
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.replay_pacing.as_deref()));
    let sim_latency_str = cli
        .demo_sim_latency
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.sim_latency.as_deref()));
    let group_latency_opt = cli
        .demo_group_latency
        .or_else(|| cfg.as_ref().and_then(|c| c.group_latency));
    let app_proc_str = cli
        .demo_app_processing
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.app_processing.as_deref()));
    let idle_str = cli
        .demo_idle
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.idle.as_deref()));
    let cfg_rate_str = match cfg.as_ref().and_then(|c| c.rate.as_ref()) {
        Some(v) => Some(parse_rate_value(v)?),
        None => None,
    };
    let rate_str = cli.demo_rate.as_deref().or(cfg_rate_str.as_deref());
    let cost_profile_path = cli
        .demo_cost_profile
        .as_deref()
        .or_else(|| cfg.as_ref().and_then(|c| c.cost_profile.as_deref()));

    let replay_pacing = match replay_pacing_str {
        Some(s) => Some(ReplayPacingChoice::parse(s)?),
        None => None,
    };

    if replay_pacing.is_some() && !vehicle.is_replay() {
        return Err("--replay-pacing can only be used with a recording".to_string());
    }
    if replay_pacing.is_some() && preset_str.is_some() {
        return Err("--replay-pacing cannot be combined with --demo-preset".to_string());
    }
    if vehicle.is_replay() && (sim_latency_str.is_some() || group_latency_opt.is_some()) {
        return Err(
            "--demo-sim-latency and --demo-group-latency do not apply to recordings".to_string(),
        );
    }

    let mut timing = if let Some(p_str) = preset_str {
        DemoTiming::preset(Preset::parse(p_str)?)
    } else if vehicle.is_replay() {
        match replay_pacing.unwrap_or(ReplayPacingChoice::Fast) {
            ReplayPacingChoice::Fast => DemoTiming {
                preset: None,
                sim_latency: SimLatency::None,
                group_latency_ms: None,
                app_processing: AppProcessing::Zero,
                idle: IdleMode::Skip,
                pacing: Pacing::Max,
                cost_profile: None,
            },
            ReplayPacingChoice::RealTime => DemoTiming {
                preset: None,
                sim_latency: SimLatency::None,
                group_latency_ms: None,
                app_processing: AppProcessing::Zero,
                idle: IdleMode::Paced,
                pacing: Pacing::Rate(1.0),
                cost_profile: None,
            },
        }
    } else {
        DemoTiming::preset(Preset::Realistic)
    };

    if let Some(s) = sim_latency_str {
        timing.sim_latency = SimLatency::parse(s)?;
    }
    if let Some(ms) = group_latency_opt {
        timing.group_latency_ms = Some(ms);
    }
    if let Some(s) = app_proc_str {
        timing.app_processing = AppProcessing::parse(s)?;
    }
    if let Some(s) = rate_str {
        let p = Pacing::parse(s)?;
        timing.pacing = p;
        // For recordings, finite rate selects paced idle and max selects skip
        // unless --demo-idle overrides it explicitly.
        if vehicle.is_replay() && idle_str.is_none() {
            timing.idle = match p {
                Pacing::Rate(_) => IdleMode::Paced,
                Pacing::Max => IdleMode::Skip,
            };
        }
    }
    if let Some(s) = idle_str {
        timing.idle = IdleMode::parse(s)?;
    }
    if let Some(path) = cost_profile_path {
        timing.cost_profile = Some(load_cost_profile(path)?);
    }

    timing.validate()?;

    let script = cli
        .demo_script
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.script.clone()));
    if let Some(path) = &script {
        crate::demo_script::load_script(path)?;
    }
    let record_costs = cli
        .demo_record_costs
        .clone()
        .or_else(|| cfg.as_ref().and_then(|c| c.record_costs.clone()));
    let log_scheduling =
        cli.demo_log_scheduling || cfg.as_ref().and_then(|c| c.log_scheduling).unwrap_or(false);

    let debug_clock_events = cli.demo_debug_clock_events
        || cfg
            .as_ref()
            .and_then(|c| c.debug_clock_events)
            .unwrap_or(false);

    Ok(Some(DemoStartupConfig {
        vehicle,
        start_date_unix_secs,
        timing,
        replay_pacing,
        script,
        record_costs,
        log_scheduling,
        debug_clock_events,
        connect_at_start,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli;

    fn parse_args(args: &[&str]) -> Result<Cli, String> {
        cli::parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn demo_clock_options_without_flag_are_rejected() {
        for args in [
            &["--demo-rate", "2"][..],
            &["--demo-preset", "realistic"][..],
            &["--demo-vehicle", "builtin"][..],
            &["--replay-pacing", "fast"][..],
            &["--demo-log-scheduling"][..],
            &["--demo-debug-clock-events"][..],
        ] {
            assert!(parse_args(args).is_err(), "expected error for {args:?}");
        }
    }

    #[test]
    fn real_hardware_options_rejected_with_demo_clock() {
        for args in [
            &["--demo-clock", "--port", "/dev/ttyUSB0"][..],
            &["--demo-clock", "--tcp", "127.0.0.1:35000"][..],
            &["--demo-clock", "--bluetooth", "auto"][..],
            &["--demo-clock", "--enet", "auto"][..],
            &["--demo-clock", "--can", "socketcan:can0"][..],
        ] {
            assert!(parse_args(args).is_err(), "expected error for {args:?}");
        }
    }

    #[test]
    fn multiple_or_repeated_vehicle_selection_rejected() {
        assert!(
            parse_args(&[
                "--demo-clock",
                "--demo-vehicle",
                "builtin",
                "--demo-vehicle",
                "truck"
            ])
            .is_err()
        );
        assert!(parse_args(&["--demo-clock", "--demo", "--demo-vehicle", "truck"]).is_err());
        assert!(
            parse_args(&[
                "--demo-clock",
                "--demo",
                "--demo-pack",
                "refuel-and-disconnect"
            ])
            .is_err()
        );
    }

    #[test]
    fn default_vehicle_and_preset_and_override_order() {
        let c = parse_args(&["--demo-clock"]).unwrap();
        let cfg = resolve(&c).unwrap().unwrap();
        assert!(matches!(cfg.vehicle, DemoVehicleChoice::Builtin));
        assert_eq!(cfg.timing, DemoTiming::preset(Preset::Realistic));
        assert!(!cfg.log_scheduling);
        assert!(!cfg.debug_clock_events);
        assert!(!cfg.connect_at_start);

        let c_log = parse_args(&["--demo-clock", "--demo-log-scheduling"]).unwrap();
        let cfg_log = resolve(&c_log).unwrap().unwrap();
        assert!(cfg_log.log_scheduling);
        assert!(!cfg_log.debug_clock_events);

        let c_debug = parse_args(&["--demo-clock", "--demo-debug-clock-events"]).unwrap();
        let cfg_debug = resolve(&c_debug).unwrap().unwrap();
        assert!(cfg_debug.debug_clock_events);
        assert!(!cfg_debug.log_scheduling);

        // Override before preset still applies after preset.
        let c2 = parse_args(&[
            "--demo-clock",
            "--demo-rate",
            "0.5",
            "--demo-idle",
            "paced",
            "--demo-preset",
            "sequencing-only",
        ])
        .unwrap();
        let cfg2 = resolve(&c2).unwrap().unwrap();
        assert_eq!(cfg2.timing.sim_latency, SimLatency::None);
        assert_eq!(cfg2.timing.app_processing, AppProcessing::Zero);
        assert_eq!(cfg2.timing.idle, IdleMode::Paced);
        assert_eq!(cfg2.timing.pacing, Pacing::Rate(0.5));
    }

    #[test]
    fn pack_selection_and_seed_precedence() {
        let c = parse_args(&[
            "--demo-clock",
            "--demo-vehicle",
            "refuel-and-disconnect@42",
            "--demo-seed",
            "99",
        ])
        .unwrap();
        let cfg = resolve(&c).unwrap().unwrap();
        match cfg.vehicle {
            DemoVehicleChoice::Pack { pack, seed, .. } => {
                assert_eq!(pack.id, "refuel-and-disconnect");
                assert_eq!(seed, 42);
            }
            other => panic!("expected pack, got {other:?}"),
        }
    }

    #[test]
    fn invalid_rates_and_combinations_stopped_at_start() {
        assert!(parse_args(&["--demo-clock", "--demo-rate", "0"]).is_err());
        assert!(parse_args(&["--demo-clock", "--demo-rate", "-2"]).is_err());
        assert!(
            parse_args(&["--demo-clock", "--demo-rate", "max", "--demo-idle", "paced"]).is_err()
        );
        assert!(parse_args(&["--demo-clock", "--demo-preset", "deterministic"]).is_err());
        assert!(parse_args(&["--demo-clock", "--demo-vehicle", "does-not-exist"]).is_err());
    }
}

#[cfg(test)]
mod replay_startup_tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Cli, String> {
        crate::cli::parse(args.iter().map(|s| s.to_string()))
    }

    fn fixture() -> String {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../crates/caruspex-cli/tests/data/demo.jsonl"
        )
        .to_string()
    }

    #[test]
    fn a_recording_starts_fast_unless_real_time_is_selected() {
        let file = fixture();
        assert!(std::path::Path::new(&file).is_file(), "{file}");
        for select in [
            vec!["--demo-clock", "--replay", &file],
            vec!["--demo-clock", "--demo-vehicle", &file],
        ] {
            let cfg = resolve(&parse_args(&select).unwrap()).unwrap().unwrap();
            assert!(cfg.vehicle.is_replay());
            assert_eq!(cfg.timing.pacing, Pacing::Max, "{select:?}");
            assert_eq!(cfg.timing.idle, IdleMode::Skip, "{select:?}");
            assert_eq!(cfg.timing.app_processing, AppProcessing::Zero, "{select:?}");

            let mut fast = select.clone();
            fast.extend(["--replay-pacing", "fast"]);
            let cfg = resolve(&parse_args(&fast).unwrap()).unwrap().unwrap();
            assert_eq!(cfg.timing.pacing, Pacing::Max, "{fast:?}");
            assert_eq!(cfg.timing.idle, IdleMode::Skip, "{fast:?}");

            let mut real = select.clone();
            real.extend(["--replay-pacing", "realtime"]);
            let cfg = resolve(&parse_args(&real).unwrap()).unwrap().unwrap();
            assert_eq!(cfg.timing.pacing, Pacing::Rate(1.0), "{real:?}");
            assert_eq!(cfg.timing.idle, IdleMode::Paced, "{real:?}");
            assert_eq!(cfg.timing.app_processing, AppProcessing::Zero, "{real:?}");
        }
    }
}
