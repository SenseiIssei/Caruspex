//! Harness scripts of the demo clock (\`--demo-script\`).
//!
//! A script is a JSON array, or JSON Lines, of commands. A command with
//! \`"at_s"\` runs when run time reaches that second; a command without it at
//! the beginning of the script runs at once, at run time 0. Commands at the
//! same run time run in file order.
//!
//! Examples: \`{"at_s": 120, "set_rate": 0.5}\`, \`{"at_s": 5, "connect": true}\`,
//! \`{"preset": "sequencing-only", "idle": "paced"}\`.

use crate::{AppProcessing, DemoTiming, IdleMode, Pacing, Preset, SimLatency, secs_to_ns};
use serde_json::Value;

/// One harness command.
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptAction {
    /// Preset first, then the individual settings given with it.
    Timing {
        preset: Option<Preset>,
        sim_latency: Option<SimLatency>,
        group_latency_ms: Option<f64>,
        app_processing: Option<AppProcessing>,
        idle: Option<IdleMode>,
        rate: Option<Pacing>,
    },
    SetRate(Pacing),
    Pause,
    Resume,
    Jump(f64),
    FastForwardBy(f64),
    FastForwardTo(f64),
    Step,
    Connect,
    Disconnect,
    StartLive(Vec<i32>),
    StopLive,
    EngineOff(bool),
    Volts(Option<f64>),
    CableOff,
    PlugIn,
    SetSignal {
        name: String,
        value: f64,
    },
    /// Harness-supplied timestamp (run seconds) of the next answered item.
    Timestamp(f64),
    /// Harness-supplied latency (ms) of the next answered command line.
    LatencyMs(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScriptCommand {
    /// Run time of the command in nanoseconds; \`None\` for a command at the
    /// beginning, which runs at once.
    pub at_ns: Option<u64>,
    pub action: ScriptAction,
    /// The command as written, for the event log.
    pub text: Value,
}

const KEYS: &[&str] = &[
    "at_s",
    "preset",
    "sim_latency",
    "group_latency_ms",
    "app_processing",
    "idle",
    "rate",
    "set_rate",
    "pause",
    "resume",
    "jump",
    "fast_forward_by",
    "fast_forward_to",
    "step",
    "connect",
    "disconnect",
    "start_live",
    "stop_live",
    "set_engine_off",
    "set_volts",
    "cable_off",
    "plug_in",
    "set_signal",
    "timestamp",
    "latency_ms",
];

fn number(v: &Value, key: &str) -> Result<f64, String> {
    match v {
        Value::Number(n) => n
            .as_f64()
            .ok_or_else(|| format!("script: {key} is not a number")),
        Value::String(s) => s
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("script: {key} {s:?} is not a number")),
        other => Err(format!("script: {key} {other} is not a number")),
    }
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v.as_str()
        .ok_or_else(|| format!("script: {key} must be a string"))
}

fn flag(v: &Value, key: &str) -> Result<bool, String> {
    v.as_bool()
        .ok_or_else(|| format!("script: {key} must be true or false"))
}

fn rate(v: &Value, key: &str) -> Result<Pacing, String> {
    match v {
        Value::String(s) => Pacing::parse(s).map_err(|e| format!("script: {key}: {e}")),
        Value::Number(_) => {
            let r = number(v, key)?;
            Pacing::rate(r).map_err(|e| format!("script: {key}: {e}"))
        }
        other => Err(format!(
            "script: {key} {other}: expected a positive number or \"max\""
        )),
    }
}

fn nonnegative(v: f64, key: &str) -> Result<f64, String> {
    if !v.is_finite() || v < 0.0 {
        return Err(format!(
            "script: {key} must be a finite number that is not negative"
        ));
    }
    Ok(v)
}

fn parse_command(value: &Value, index: usize) -> Result<ScriptCommand, String> {
    let obj = value
        .as_object()
        .ok_or_else(|| format!("script command {} is not an object", index + 1))?;
    for key in obj.keys() {
        if !KEYS.contains(&key.as_str()) {
            return Err(format!("script command {}: unknown key {key:?}", index + 1));
        }
    }
    let at_ns = match obj.get("at_s") {
        Some(v) => {
            let s = nonnegative(number(v, "at_s")?, "at_s")?;
            Some(secs_to_ns(s).map_err(|e| format!("script: at_s: {e}"))?)
        }
        None => None,
    };

    let mut timing_given = false;
    let mut timing = ScriptAction::Timing {
        preset: None,
        sim_latency: None,
        group_latency_ms: None,
        app_processing: None,
        idle: None,
        rate: None,
    };
    if let ScriptAction::Timing {
        preset,
        sim_latency,
        group_latency_ms,
        app_processing,
        idle,
        rate: timing_rate,
    } = &mut timing
    {
        if let Some(v) = obj.get("preset") {
            *preset = Some(Preset::parse(text(v, "preset")?).map_err(|e| format!("script: {e}"))?);
            timing_given = true;
        }
        if let Some(v) = obj.get("sim_latency") {
            *sim_latency = Some(
                SimLatency::parse(text(v, "sim_latency")?).map_err(|e| format!("script: {e}"))?,
            );
            timing_given = true;
        }
        if let Some(v) = obj.get("group_latency_ms") {
            *group_latency_ms = Some(nonnegative(
                number(v, "group_latency_ms")?,
                "group_latency_ms",
            )?);
            timing_given = true;
        }
        if let Some(v) = obj.get("app_processing") {
            *app_processing = Some(
                AppProcessing::parse(text(v, "app_processing")?)
                    .map_err(|e| format!("script: {e}"))?,
            );
            timing_given = true;
        }
        if let Some(v) = obj.get("idle") {
            *idle = Some(IdleMode::parse(text(v, "idle")?).map_err(|e| format!("script: {e}"))?);
            timing_given = true;
        }
        if let Some(v) = obj.get("rate") {
            *timing_rate = Some(rate(v, "rate")?);
            timing_given = true;
        }
    }

    let mut actions: Vec<ScriptAction> = Vec::new();
    if timing_given {
        actions.push(timing);
    }
    if let Some(v) = obj.get("set_rate") {
        actions.push(ScriptAction::SetRate(rate(v, "set_rate")?));
    }
    if let Some(v) = obj.get("pause")
        && flag(v, "pause")?
    {
        actions.push(ScriptAction::Pause);
    }
    if let Some(v) = obj.get("resume")
        && flag(v, "resume")?
    {
        actions.push(ScriptAction::Resume);
    }
    if let Some(v) = obj.get("jump") {
        actions.push(ScriptAction::Jump(nonnegative(number(v, "jump")?, "jump")?));
    }
    if let Some(v) = obj.get("fast_forward_by") {
        actions.push(ScriptAction::FastForwardBy(nonnegative(
            number(v, "fast_forward_by")?,
            "fast_forward_by",
        )?));
    }
    if let Some(v) = obj.get("fast_forward_to") {
        actions.push(ScriptAction::FastForwardTo(nonnegative(
            number(v, "fast_forward_to")?,
            "fast_forward_to",
        )?));
    }
    if let Some(v) = obj.get("step")
        && flag(v, "step")?
    {
        actions.push(ScriptAction::Step);
    }
    if let Some(v) = obj.get("connect")
        && flag(v, "connect")?
    {
        actions.push(ScriptAction::Connect);
    }
    if let Some(v) = obj.get("disconnect")
        && flag(v, "disconnect")?
    {
        actions.push(ScriptAction::Disconnect);
    }
    if let Some(v) = obj.get("start_live") {
        let list = v
            .as_array()
            .ok_or_else(|| "script: start_live must be a list of PIDs".to_string())?;
        let mut pids = Vec::new();
        for p in list {
            let n = p
                .as_i64()
                .or_else(|| {
                    p.as_str()
                        .and_then(|s| i64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
                })
                .ok_or_else(|| format!("script: start_live PID {p} is not a number"))?;
            pids.push(n as i32);
        }
        actions.push(ScriptAction::StartLive(pids));
    }
    if let Some(v) = obj.get("stop_live")
        && flag(v, "stop_live")?
    {
        actions.push(ScriptAction::StopLive);
    }
    if let Some(v) = obj.get("set_engine_off") {
        actions.push(ScriptAction::EngineOff(flag(v, "set_engine_off")?));
    }
    if let Some(v) = obj.get("set_volts") {
        if v.is_null() {
            actions.push(ScriptAction::Volts(None));
        } else {
            actions.push(ScriptAction::Volts(Some(number(v, "set_volts")?)));
        }
    }
    if let Some(v) = obj.get("cable_off")
        && flag(v, "cable_off")?
    {
        actions.push(ScriptAction::CableOff);
    }
    if let Some(v) = obj.get("plug_in")
        && flag(v, "plug_in")?
    {
        actions.push(ScriptAction::PlugIn);
    }
    if let Some(v) = obj.get("set_signal") {
        let name = v
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| "script: set_signal needs \"name\"".to_string())?;
        let value = number(
            v.get("value")
                .ok_or_else(|| "script: set_signal needs \"value\"".to_string())?,
            "set_signal value",
        )?;
        actions.push(ScriptAction::SetSignal {
            name: name.to_string(),
            value,
        });
    }
    if let Some(v) = obj.get("timestamp") {
        actions.push(ScriptAction::Timestamp(nonnegative(
            number(v, "timestamp")?,
            "timestamp",
        )?));
    }
    if let Some(v) = obj.get("latency_ms") {
        actions.push(ScriptAction::LatencyMs(nonnegative(
            number(v, "latency_ms")?,
            "latency_ms",
        )?));
    }
    if actions.len() != 1 {
        return Err(format!(
            "script command {} must contain exactly one command, found {}",
            index + 1,
            actions.len()
        ));
    }
    Ok(ScriptCommand {
        at_ns,
        action: actions.remove(0),
        text: value.clone(),
    })
}

/// Parses a script file's text: a JSON array of commands or one command per
/// line.
pub fn parse_script(source: &str) -> Result<Vec<ScriptCommand>, String> {
    let trimmed = source.trim();
    let values: Vec<Value> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).map_err(|e| format!("invalid demo script: {e}"))?
    } else {
        let mut out = Vec::new();
        for (n, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            out.push(
                serde_json::from_str(line)
                    .map_err(|e| format!("invalid demo script line {}: {e}", n + 1))?,
            );
        }
        out
    };
    let mut commands = Vec::new();
    let mut last_at = 0u64;
    let mut timed_seen = false;
    for (i, v) in values.iter().enumerate() {
        let cmd = parse_command(v, i)?;
        match cmd.at_ns {
            None => {
                if timed_seen {
                    return Err(format!(
                        "script command {} has no at_s but follows a command with at_s",
                        i + 1
                    ));
                }
            }
            Some(at) => {
                if timed_seen && at < last_at {
                    return Err(format!(
                        "script command {} is earlier than the command before it",
                        i + 1
                    ));
                }
                timed_seen = true;
                last_at = at;
            }
        }
        commands.push(cmd);
    }
    Ok(commands)
}

pub fn load_script(path: &str) -> Result<Vec<ScriptCommand>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read --demo-script {path}: {e}"))?;
    parse_script(&text).map_err(|e| format!("{e} ({path})"))
}

/// Applies a timing command to the current settings: the preset first, then
/// the individual settings.
pub fn apply_timing(current: &DemoTiming, action: &ScriptAction) -> Result<DemoTiming, String> {
    let ScriptAction::Timing {
        preset,
        sim_latency,
        group_latency_ms,
        app_processing,
        idle,
        rate,
    } = action
    else {
        return Err("not a timing command".to_string());
    };
    let mut next = match preset {
        Some(p) => {
            let mut t = DemoTiming::preset(*p);
            if t.cost_profile.is_none() {
                t.cost_profile = current.cost_profile.clone();
            }
            t
        }
        None => {
            let mut t = current.clone();
            t.preset = None;
            t
        }
    };
    if let Some(v) = sim_latency {
        next.sim_latency = *v;
    }
    if let Some(v) = group_latency_ms {
        next.group_latency_ms = Some(*v);
    }
    if let Some(v) = app_processing {
        next.app_processing = *v;
    }
    if let Some(v) = rate {
        next.pacing = *v;
    }
    if let Some(v) = idle {
        next.idle = *v;
    }
    next.validate()?;
    Ok(next)
}

/// A script command waiting for its run time.
#[derive(Default, Debug)]
pub struct PendingScripts {
    commands: Vec<PendingScript>,
}

#[derive(Debug)]
struct PendingScript {
    order: u64,
    at_ns: u64,
    command: ScriptCommand,
}

impl PendingScripts {
    /// Adds a timed command whose scheduler entry is `order`.
    pub fn push(&mut self, order: u64, at_ns: u64, command: ScriptCommand) {
        self.commands.push(PendingScript {
            order,
            at_ns,
            command,
        });
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Run time of the earliest pending command.
    pub fn next_time_ns(&self) -> Option<u64> {
        self.commands.iter().map(|p| p.at_ns).min()
    }

    /// Takes the earliest command due at or before `limit_ns` and cancels its
    /// scheduler entry. Commands at the same time keep their scheduling order.
    pub fn pop_due(
        &mut self,
        limit_ns: u64,
        scheduler: &mut crate::DemoScheduler,
    ) -> Option<ScriptCommand> {
        let next = self
            .commands
            .iter()
            .enumerate()
            .min_by_key(|(_, p)| (p.at_ns, p.order))
            .map(|(i, _)| i)?;
        if self.commands[next].at_ns > limit_ns {
            return None;
        }
        let pending = self.commands.remove(next);
        scheduler.cancel(pending.order);
        Some(pending.command)
    }

    /// Removes commands scheduled before `arrival_ns`, which a jump skips.
    /// The returned commands are marked as skipped for the event log.
    pub fn drop_before(
        &mut self,
        arrival_ns: u64,
        scheduler: &mut crate::DemoScheduler,
    ) -> Vec<ScriptCommand> {
        let mut kept = Vec::new();
        let mut dropped = Vec::new();
        for pending in std::mem::take(&mut self.commands) {
            if pending.at_ns < arrival_ns {
                dropped.push(pending);
            } else {
                kept.push(pending);
            }
        }
        self.commands = kept;
        dropped
            .into_iter()
            .map(|pending| {
                scheduler.cancel(pending.order);
                let mut command = pending.command;
                command.text = serde_json::json!({ "skipped_by_jump": command.text });
                command
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arrays_and_lines() {
        let cmds = parse_script(
            r#"[{"preset": "sequencing-only"}, {"at_s": 120, "set_rate": 0.5}, {"at_s": 120, "set_rate": "max"}]"#,
        )
        .unwrap();
        assert_eq!(cmds.len(), 3);
        assert_eq!(cmds[0].at_ns, None);
        assert_eq!(cmds[1].at_ns, Some(120_000_000_000));
        assert_eq!(cmds[2].action, ScriptAction::SetRate(Pacing::Max));

        let lines =
            parse_script("{\"at_s\": 1, \"pause\": true}\n\n{\"at_s\": 2, \"resume\": true}\n")
                .unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].action, ScriptAction::Pause);
    }

    #[test]
    fn rejects_bad_scripts() {
        assert!(parse_script(r#"[{"at_s": 1, "set_rate": 0}]"#).is_err());
        assert!(parse_script(r#"[{"at_s": 1, "set_rate": -1}]"#).is_err());
        assert!(parse_script(r#"[{"at_s": 1, "jump": -2}]"#).is_err());
        assert!(parse_script(r#"[{"at_s": 1, "unknown": 2}]"#).is_err());
        assert!(parse_script(r#"[{"at_s": 1, "pause": true, "resume": true}]"#).is_err());
        assert!(
            parse_script(r#"[{"at_s": 5, "pause": true}, {"at_s": 2, "resume": true}]"#).is_err()
        );
        assert!(parse_script(r#"[{"at_s": 5, "pause": true}, {"resume": true}]"#).is_err());
    }

    #[test]
    fn timing_commands_apply_preset_then_overrides() {
        let cmds = parse_script(r#"[{"idle": "skip", "preset": "realistic"}]"#).unwrap();
        let next = apply_timing(&DemoTiming::default(), &cmds[0].action).unwrap();
        assert_eq!(next.sim_latency, SimLatency::PerItem);
        assert_eq!(next.idle, IdleMode::Skip);
        assert_eq!(next.pacing, Pacing::Rate(1.0));
    }

    #[test]
    fn pending_commands_run_in_time_order_and_jumps_drop_earlier_ones() {
        let commands = parse_script(
            r#"[{"at_s": 1, "set_engine_off": true}, {"at_s": 1, "set_engine_off": false}, {"at_s": 2, "pause": true}, {"at_s": 3, "resume": true}]"#,
        )
        .unwrap();
        let mut scheduler = crate::DemoScheduler::new();
        let mut pending = PendingScripts::default();
        for c in commands {
            let at = c.at_ns.unwrap();
            let order = scheduler.schedule(at, crate::EventSource::Harness);
            pending.push(order, at, c);
        }
        assert!(pending.pop_due(0, &mut scheduler).is_none());
        assert_eq!(
            pending
                .pop_due(1_000_000_000, &mut scheduler)
                .unwrap()
                .action,
            ScriptAction::EngineOff(true)
        );
        assert_eq!(
            pending
                .pop_due(1_000_000_000, &mut scheduler)
                .unwrap()
                .action,
            ScriptAction::EngineOff(false)
        );
        let dropped = pending.drop_before(3_000_000_000, &mut scheduler);
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].action, ScriptAction::Pause);
        assert_eq!(pending.next_time_ns(), Some(3_000_000_000));
        assert_eq!(
            pending
                .pop_due(3_000_000_000, &mut scheduler)
                .unwrap()
                .action,
            ScriptAction::Resume
        );
        assert!(pending.is_empty());
    }
}
