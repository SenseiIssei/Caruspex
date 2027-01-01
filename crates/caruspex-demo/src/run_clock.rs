//! Controllable virtual clock for `--demo-clock` runs.
//!
//! Run time is stored as `u64` nanoseconds from process start. Rates are
//! applied from an anchor (`anchor_run_ns + round(elapsed_wall_ns * rate)`)
//! without accumulating floating-point error. Any forward movement that would
//! overflow `u64::MAX` is rejected with an error and leaves run time unchanged.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::ClockFn;
use crate::scheduler::{ClockMoveKind, EventSource, ScheduleLog, ScheduleLogEntry};

const NS_PER_SEC: f64 = 1_000_000_000.0;
const NS_PER_MS: f64 = 1_000_000.0;
const TWO_POW_64: f64 = 18_446_744_073_709_551_616.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SimLatency {
    None,
    Grouped,
    PerItem,
}

impl SimLatency {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "none" => Ok(Self::None),
            "grouped" => Ok(Self::Grouped),
            "per-item" => Ok(Self::PerItem),
            other => Err(format!(
                "unknown simulator latency {other:?}: expected none, grouped, or per-item"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Grouped => "grouped",
            Self::PerItem => "per-item",
        }
    }

    pub fn is_collapsed(self) -> bool {
        matches!(self, Self::None | Self::Grouped)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppProcessing {
    Real,
    Encoded,
    Zero,
}

impl AppProcessing {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "real" => Ok(Self::Real),
            "encoded" => Ok(Self::Encoded),
            "zero" => Ok(Self::Zero),
            other => Err(format!(
                "unknown app processing {other:?}: expected real, encoded, or zero"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Real => "real",
            Self::Encoded => "encoded",
            Self::Zero => "zero",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IdleMode {
    Paced,
    Skip,
}

impl IdleMode {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "paced" => Ok(Self::Paced),
            "skip" => Ok(Self::Skip),
            other => Err(format!(
                "unknown idle mode {other:?}: expected paced or skip"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Paced => "paced",
            Self::Skip => "skip",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Pacing {
    Rate(f64),
    Max,
}

impl Pacing {
    pub fn parse(s: &str) -> Result<Self, String> {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("max") {
            return Ok(Self::Max);
        }
        let r: f64 = trimmed.parse().map_err(|_| {
            format!("invalid demo rate {trimmed:?}: expected a positive number or \"max\"")
        })?;
        Self::rate(r)
    }

    pub fn rate(r: f64) -> Result<Self, String> {
        if !r.is_finite() || r <= 0.0 {
            return Err(format!(
                "invalid demo rate {r}: expected a finite number greater than 0 or \"max\""
            ));
        }
        Ok(Self::Rate(r))
    }

    pub fn validate(self) -> Result<(), String> {
        match self {
            Self::Max => Ok(()),
            Self::Rate(r) => Self::rate(r).map(|_| ()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Preset {
    Realistic,
    Measure,
    Deterministic,
    DetailedInstant,
    Collapsed,
    SequencingOnly,
}

impl Preset {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "realistic" => Ok(Self::Realistic),
            "measure" => Ok(Self::Measure),
            "deterministic" => Ok(Self::Deterministic),
            "detailed-instant" => Ok(Self::DetailedInstant),
            "collapsed" => Ok(Self::Collapsed),
            "sequencing-only" => Ok(Self::SequencingOnly),
            other => Err(format!(
                "unknown demo preset {other:?}: expected realistic, measure, deterministic, detailed-instant, collapsed, or sequencing-only"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Realistic => "realistic",
            Self::Measure => "measure",
            Self::Deterministic => "deterministic",
            Self::DetailedInstant => "detailed-instant",
            Self::Collapsed => "collapsed",
            Self::SequencingOnly => "sequencing-only",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CostKind {
    DecodeResponse,
    ProcessReading,
    ProcessPollRound,
    HandleTimer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CostProfile {
    Constant {
        constant_ns: u64,
    },
    Separate {
        decode_response_ns: u64,
        process_reading_ns: u64,
        #[serde(default)]
        process_poll_round_ns: Option<u64>,
        handle_timer_ns: u64,
    },
}

impl CostProfile {
    pub fn constant_ns(ns: u64) -> Self {
        Self::Constant { constant_ns: ns }
    }

    pub fn constant_ms(ms: f64) -> Result<Self, String> {
        Ok(Self::Constant {
            constant_ns: ms_to_ns(ms)?,
        })
    }

    pub fn cost_for(&self, kind: CostKind) -> Result<u64, String> {
        match self {
            Self::Constant { constant_ns } => Ok(*constant_ns),
            Self::Separate {
                decode_response_ns,
                process_reading_ns,
                process_poll_round_ns,
                handle_timer_ns,
            } => match kind {
                CostKind::DecodeResponse => Ok(*decode_response_ns),
                CostKind::ProcessReading => Ok(*process_reading_ns),
                CostKind::ProcessPollRound => process_poll_round_ns.ok_or_else(|| {
                    "cost profile has no process_poll_round_ns for collapsed timestamps".to_string()
                }),
                CostKind::HandleTimer => Ok(*handle_timer_ns),
            },
        }
    }

    pub fn has_poll_round_cost(&self) -> bool {
        match self {
            Self::Constant { .. } => true,
            Self::Separate {
                process_poll_round_ns,
                ..
            } => process_poll_round_ns.is_some(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DemoTiming {
    pub preset: Option<Preset>,
    pub sim_latency: SimLatency,
    pub group_latency_ms: Option<f64>,
    pub app_processing: AppProcessing,
    pub idle: IdleMode,
    pub pacing: Pacing,
    pub cost_profile: Option<CostProfile>,
}

impl DemoTiming {
    pub fn preset(preset: Preset) -> Self {
        match preset {
            Preset::Realistic => Self {
                preset: Some(preset),
                sim_latency: SimLatency::PerItem,
                group_latency_ms: None,
                app_processing: AppProcessing::Real,
                idle: IdleMode::Paced,
                pacing: Pacing::Rate(1.0),
                cost_profile: None,
            },
            Preset::Measure => Self {
                preset: Some(preset),
                sim_latency: SimLatency::PerItem,
                group_latency_ms: None,
                app_processing: AppProcessing::Real,
                idle: IdleMode::Skip,
                pacing: Pacing::Rate(1.0),
                cost_profile: None,
            },
            Preset::Deterministic => Self {
                preset: Some(preset),
                sim_latency: SimLatency::PerItem,
                group_latency_ms: None,
                app_processing: AppProcessing::Encoded,
                idle: IdleMode::Skip,
                pacing: Pacing::Max,
                cost_profile: None,
            },
            Preset::DetailedInstant => Self {
                preset: Some(preset),
                sim_latency: SimLatency::PerItem,
                group_latency_ms: None,
                app_processing: AppProcessing::Zero,
                idle: IdleMode::Skip,
                pacing: Pacing::Max,
                cost_profile: None,
            },
            Preset::Collapsed => Self {
                preset: Some(preset),
                sim_latency: SimLatency::Grouped,
                group_latency_ms: None,
                app_processing: AppProcessing::Zero,
                idle: IdleMode::Skip,
                pacing: Pacing::Max,
                cost_profile: None,
            },
            Preset::SequencingOnly => Self {
                preset: Some(preset),
                sim_latency: SimLatency::None,
                group_latency_ms: None,
                app_processing: AppProcessing::Zero,
                idle: IdleMode::Skip,
                pacing: Pacing::Max,
                cost_profile: None,
            },
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        self.pacing.validate()?;
        if matches!(self.pacing, Pacing::Max) && self.idle == IdleMode::Paced {
            return Err("demo rate 'max' cannot be combined with idle mode 'paced'".to_string());
        }
        if let Some(ms) = self.group_latency_ms
            && (!ms.is_finite() || ms < 0.0)
        {
            return Err(format!(
                "invalid group latency {ms}: expected a finite non-negative number of milliseconds"
            ));
        }
        if self.app_processing == AppProcessing::Encoded {
            let Some(profile) = &self.cost_profile else {
                return Err(
                    "app processing 'encoded' requires a cost profile or constant cost".to_string(),
                );
            };
            if self.sim_latency.is_collapsed() && !profile.has_poll_round_cost() {
                return Err(
                    "encoded app processing with collapsed timestamps requires process_poll_round_ns in the cost profile"
                        .to_string(),
                );
            }
        }
        Ok(())
    }

    pub fn effective_group_latency_ns(&self, default_round_trip_ms: f64) -> u64 {
        let ms = self.group_latency_ms.unwrap_or(default_round_trip_ms);
        ms_to_ns(ms).unwrap_or(0)
    }
}

impl Default for DemoTiming {
    fn default() -> Self {
        Self::preset(Preset::Realistic)
    }
}

pub fn secs_to_ns(seconds: f64) -> Result<u64, String> {
    if !seconds.is_finite() || seconds < 0.0 {
        return Err(format!(
            "invalid duration {seconds}: expected a finite non-negative number of seconds"
        ));
    }
    let ns = (seconds * NS_PER_SEC).round();
    if !ns.is_finite() || ns < 0.0 || ns >= TWO_POW_64 {
        return Err("demo clock overflow".to_string());
    }
    Ok(ns as u64)
}

pub fn ms_to_ns(ms: f64) -> Result<u64, String> {
    if !ms.is_finite() || ms < 0.0 {
        return Err(format!(
            "invalid duration {ms} ms: expected a finite non-negative number"
        ));
    }
    let ns = (ms * NS_PER_MS).round();
    if !ns.is_finite() || ns < 0.0 || ns >= TWO_POW_64 {
        return Err("demo clock overflow".to_string());
    }
    Ok(ns as u64)
}

/// Computes `anchor_run_ns + round(elapsed_wall_ns * rate)` without
/// accumulating floating-point error, rejecting any forward movement that
/// exceeds `u64::MAX`.
pub fn checked_add_rate_ns(
    anchor_run_ns: u64,
    elapsed_wall_ns: u128,
    rate: f64,
) -> Result<u64, String> {
    if elapsed_wall_ns == 0 {
        return Ok(anchor_run_ns);
    }
    if !rate.is_finite() || rate <= 0.0 {
        return Err(format!("invalid demo rate {rate}"));
    }
    if anchor_run_ns == u64::MAX {
        return Err("demo clock overflow".to_string());
    }
    let delta_f = (elapsed_wall_ns as f64) * rate;
    if !delta_f.is_finite() || delta_f < 0.0 {
        return Err("demo clock overflow".to_string());
    }
    let rounded = delta_f.round();
    if rounded >= TWO_POW_64 {
        return Err("demo clock overflow".to_string());
    }
    let delta = rounded as u64;
    anchor_run_ns
        .checked_add(delta)
        .ok_or_else(|| "demo clock overflow".to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComputationOutcome {
    /// Rate is `max`: run time moved straight to `scheduled_ns`.
    DeliveredMax { scheduled_ns: u64 },
    /// Finite rate and computation took longer than `allocated / rate`:
    /// run time caught up straight to `scheduled_ns`.
    CaughtUp { scheduled_ns: u64 },
    /// Finite rate and computation finished within budget: run time is now
    /// `current_ns` and advances toward `scheduled_ns` at the selected rate.
    Waiting { current_ns: u64, scheduled_ns: u64 },
}

#[derive(Clone, Debug)]
struct ProcessingHold {
    started_wall: Instant,
    start_run_ns: u64,
    scheduled_ns: u64,
}

#[derive(Clone, Debug)]
enum PendingChange {
    Pause,
    Resume,
    SetRate(Pacing),
    SetTiming(DemoTiming),
}

#[derive(Clone, Debug)]
struct FastForwardSaved {
    pacing: Pacing,
    idle: IdleMode,
    preset: Option<Preset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DemoClockSnapshot {
    pub run_time_ns: u64,
    pub run_time_s: f64,
    pub sample_seconds: f64,
    pub calendar_unix_secs: i64,
    pub paused: bool,
    pub user_paused: bool,
    pub panel_open: bool,
    pub timing: DemoTiming,
}

struct ClockInner {
    anchor_run_ns: u64,
    anchor_wall: Instant,
    base_app_secs: f64,
    start_date_unix_secs: i64,
    timing: DemoTiming,
    user_paused: bool,
    panel_open: bool,
    panel_pause_override: Option<bool>,
    panel_rate_override: Option<Pacing>,
    processing_hold: Option<ProcessingHold>,
    pending_changes: Vec<PendingChange>,
    /// Checks that are running. A check is part of the event, so the clock
    /// becomes paused only after the check finishes.
    check_depth: u32,
    pause_pending: bool,
    pause_effective_run_ns: Option<u64>,
    in_poll_round: bool,
    pending_sim_latency: Option<(SimLatency, Option<f64>)>,
    fast_forward_saved: Option<FastForwardSaved>,
    /// Lets fast forward or jump move a paused clock without changing the pause or the panel.
    allow_move_while_paused: bool,
    app_busy_depth: u32,
    schedule_log: ScheduleLog,
}

impl ClockInner {
    fn is_paused(&self) -> bool {
        if self.allow_move_while_paused {
            return false;
        }
        let paused = self.user_paused || self.panel_open;
        // A pause requested while a check or computation is running takes
        // effect only after that work finishes.
        if paused && self.pause_pending && (self.check_depth > 0 || self.processing_hold.is_some())
        {
            return false;
        }
        paused
    }

    fn current_ns_at(&self, wall_now: Instant) -> Result<u64, String> {
        if let Some(hold) = &self.processing_hold {
            return Ok(hold.start_run_ns);
        }
        if self.is_paused() {
            return Ok(self.anchor_run_ns);
        }
        if self.app_busy_depth > 0 && self.timing.app_processing != AppProcessing::Real {
            return Ok(self.anchor_run_ns);
        }
        match self.timing.pacing {
            Pacing::Max => Ok(self.anchor_run_ns),
            Pacing::Rate(r) => {
                let elapsed = wall_now
                    .saturating_duration_since(self.anchor_wall)
                    .as_nanos();
                checked_add_rate_ns(self.anchor_run_ns, elapsed, r)
            }
        }
    }

    fn set_anchor(&mut self, run_ns: u64, wall_now: Instant) {
        self.anchor_run_ns = run_ns;
        self.anchor_wall = wall_now;
    }

    fn log_move(&self, kind: ClockMoveKind, from_ns: u64, to_ns: u64, reason: impl Into<String>) {
        if self.schedule_log.is_enabled() {
            self.schedule_log.record(ScheduleLogEntry::ClockMove {
                kind,
                from_ns,
                to_ns,
                reason: reason.into(),
            });
        }
    }

    fn reanchor(&mut self, wall_now: Instant) -> Result<u64, String> {
        let prev = self.anchor_run_ns;
        let cur = self.current_ns_at(wall_now)?;
        self.set_anchor(cur, wall_now);
        if cur > prev {
            self.log_move(
                ClockMoveKind::NormalProgression,
                prev,
                cur,
                "wall-clock progression",
            );
        }
        Ok(cur)
    }

    fn apply_change_now(&mut self, change: PendingChange, wall_now: Instant) -> Result<(), String> {
        match change {
            PendingChange::Pause => {
                let _ = self.reanchor(wall_now)?;
                self.user_paused = true;
            }
            PendingChange::Resume => {
                let _ = self.reanchor(wall_now)?;
                self.user_paused = false;
            }
            PendingChange::SetRate(pacing) => {
                let mut next = self.timing.clone();
                next.pacing = pacing;
                if matches!(pacing, Pacing::Max) && next.idle == IdleMode::Paced {
                    return Err(
                        "demo rate 'max' cannot be combined with idle mode 'paced'".to_string()
                    );
                }
                next.validate()?;
                let _ = self.reanchor(wall_now)?;
                self.timing.pacing = pacing;
            }
            PendingChange::SetTiming(mut next) => {
                next.validate()?;
                let _ = self.reanchor(wall_now)?;
                if self.in_poll_round
                    && (next.sim_latency != self.timing.sim_latency
                        || next.group_latency_ms != self.timing.group_latency_ms)
                {
                    self.pending_sim_latency = Some((next.sim_latency, next.group_latency_ms));
                    next.sim_latency = self.timing.sim_latency;
                    next.group_latency_ms = self.timing.group_latency_ms;
                }
                self.timing = next;
            }
        }
        Ok(())
    }
}

/// Shared controllable virtual clock. All clones refer to the same clock.
struct ClockShared {
    inner: Mutex<ClockInner>,
    /// Held by a thread that is about to sleep until the clock changes.
    wake: Mutex<()>,
    changed: Condvar,
    /// Last connection and recording pass published by the worker, so the
    /// interface can read the clock state without sending the worker a job.
    published_connected: AtomicBool,
    published_pass: Mutex<Option<u64>>,
    published_vehicle: Mutex<String>,
    published_recording: AtomicBool,
}

#[derive(Clone)]
pub struct DemoRunClock(Arc<ClockShared>);

impl std::fmt::Debug for DemoRunClock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.snapshot();
        f.debug_struct("DemoRunClock")
            .field("run_time_ns", &s.run_time_ns)
            .field("paused", &s.paused)
            .field("pacing", &s.timing.pacing)
            .finish()
    }
}

impl DemoRunClock {
    pub fn new(
        timing: DemoTiming,
        base_app_secs: f64,
        start_date_unix_secs: i64,
    ) -> Result<Self, String> {
        timing.validate()?;
        Ok(Self(Arc::new(ClockShared {
            inner: Mutex::new(ClockInner {
                anchor_run_ns: 0,
                anchor_wall: Instant::now(),
                base_app_secs,
                start_date_unix_secs,
                timing,
                user_paused: false,
                panel_open: false,
                panel_pause_override: None,
                panel_rate_override: None,
                processing_hold: None,
                pending_changes: Vec::new(),
                check_depth: 0,
                pause_pending: false,
                pause_effective_run_ns: None,
                in_poll_round: false,
                pending_sim_latency: None,
                fast_forward_saved: None,
                allow_move_while_paused: false,
                app_busy_depth: 0,
                schedule_log: ScheduleLog::new(),
            }),
            wake: Mutex::new(()),
            changed: Condvar::new(),
            published_connected: AtomicBool::new(false),
            published_pass: Mutex::new(None),
            published_vehicle: Mutex::new(String::new()),
            published_recording: AtomicBool::new(false),
        })))
    }

    /// Current run time in nanoseconds, returning an error if normal
    /// progression would overflow `u64::MAX`.
    pub fn now_ns_checked(&self) -> Result<u64, String> {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.current_ns_at(Instant::now())
    }

    /// Current run time in nanoseconds (clamps only if an unchecked caller
    /// reads after an overflow was already rejected).
    pub fn now_ns(&self) -> u64 {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner
            .current_ns_at(Instant::now())
            .unwrap_or(inner.anchor_run_ns)
    }

    /// Current run time in seconds.
    pub fn run_seconds(&self) -> f64 {
        (self.now_ns() as f64) / NS_PER_SEC
    }

    /// The app-wide stamp at process start, the base of every stamp.
    pub fn base_app_secs(&self) -> f64 {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .base_app_secs
    }

    /// Stamp for a reading or adapter voltage: `base_app_secs + run_time`.
    pub fn sample_seconds(&self) -> f64 {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let ns = inner
            .current_ns_at(Instant::now())
            .unwrap_or(inner.anchor_run_ns);
        inner.base_app_secs + (ns as f64) / NS_PER_SEC
    }

    /// Calendar Unix timestamp in seconds: `start_date_unix_secs + run_time`.
    pub fn calendar_unix_secs(&self) -> i64 {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let ns = inner
            .current_ns_at(Instant::now())
            .unwrap_or(inner.anchor_run_ns);
        inner
            .start_date_unix_secs
            .saturating_add((ns / 1_000_000_000) as i64)
    }

    /// Clock function for `DemoOptions::clock`.
    pub fn source(&self) -> ClockFn {
        let clock = self.clone();
        Arc::new(move || clock.run_seconds())
    }

    pub fn timing(&self) -> DemoTiming {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .timing
            .clone()
    }

    pub fn is_paused(&self) -> bool {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_paused()
    }

    /// Whether run time goes by like the time on a wall, at whatever rate.
    pub fn is_paced(&self) -> bool {
        let timing = self.timing();
        timing.idle == IdleMode::Paced && matches!(timing.pacing, Pacing::Rate(_))
    }

    pub fn is_panel_open(&self) -> bool {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .panel_open
    }

    pub fn snapshot(&self) -> DemoClockSnapshot {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let ns = inner
            .current_ns_at(Instant::now())
            .unwrap_or(inner.anchor_run_ns);
        DemoClockSnapshot {
            run_time_ns: ns,
            run_time_s: (ns as f64) / NS_PER_SEC,
            sample_seconds: inner.base_app_secs + (ns as f64) / NS_PER_SEC,
            calendar_unix_secs: inner
                .start_date_unix_secs
                .saturating_add((ns / 1_000_000_000) as i64),
            paused: inner.is_paused(),
            user_paused: inner.user_paused,
            panel_open: inner.panel_open,
            timing: inner.timing.clone(),
        }
    }

    /// Returns the shared scheduling debug log handle.
    pub fn schedule_log(&self) -> ScheduleLog {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .schedule_log
            .clone()
    }

    /// Enables or disables the simulator scheduling debug log. Off by default.
    pub fn set_scheduling_log(&self, enabled: bool) {
        self.schedule_log().set_enabled(enabled);
    }

    pub fn is_scheduling_log_enabled(&self) -> bool {
        self.schedule_log().is_enabled()
    }

    pub fn set_scheduling_log_stderr(&self, emit: bool) {
        self.schedule_log().set_emit_stderr(emit);
    }

    pub fn scheduling_log(&self) -> Vec<ScheduleLogEntry> {
        self.schedule_log().entries()
    }

    pub fn format_scheduling_log(&self) -> String {
        self.schedule_log().format_all()
    }

    pub fn log_scheduled(
        &self,
        due_ns: u64,
        order: u64,
        source: EventSource,
        reason: impl Into<String>,
    ) {
        let log = self.schedule_log();
        if log.is_enabled() {
            log.record(ScheduleLogEntry::Scheduled {
                at_ns: self.now_ns(),
                due_ns,
                order,
                source,
                reason: reason.into(),
            });
        }
    }

    pub fn log_popped(
        &self,
        due_ns: u64,
        order: u64,
        source: EventSource,
        reason: impl Into<String>,
    ) {
        let log = self.schedule_log();
        if log.is_enabled() {
            log.record(ScheduleLogEntry::Popped {
                at_ns: self.now_ns(),
                due_ns,
                order,
                source,
                reason: reason.into(),
            });
        }
    }

    pub fn log_scheduling_empty(&self, reason: impl Into<String>) {
        let log = self.schedule_log();
        if log.is_enabled() {
            log.record(ScheduleLogEntry::Empty {
                at_ns: self.now_ns(),
                reason: reason.into(),
            });
        }
    }

    pub fn log_scheduling_no_progress(&self, reason: impl Into<String>) {
        let log = self.schedule_log();
        if log.is_enabled() {
            log.record(ScheduleLogEntry::NoProgress {
                at_ns: self.now_ns(),
                reason: reason.into(),
            });
        }
    }

    /// Normal progression check for a given elapsed wall time (primarily for
    /// unit tests verifying anchor math and `u64::MAX` boundaries).
    pub fn advance_normal_wall(&self, elapsed_wall_ns: u128) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.is_paused() || inner.processing_hold.is_some() {
            return Ok(inner.anchor_run_ns);
        }
        match inner.timing.pacing {
            Pacing::Max => Err("normal progression does not apply at rate max".to_string()),
            Pacing::Rate(r) => {
                let prev = inner.anchor_run_ns;
                let next = checked_add_rate_ns(prev, elapsed_wall_ns, r)?;
                inner.set_anchor(next, Instant::now());
                if next > prev {
                    inner.log_move(
                        ClockMoveKind::NormalProgression,
                        prev,
                        next,
                        "advance_normal_wall",
                    );
                }
                Ok(next)
            }
        }
    }

    /// Holds run time at the current moment while a computation runs whose
    /// allocated cost will only be known once it finishes.
    pub fn hold_for_computation(&self) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let start_run_ns = inner.reanchor(wall_now)?;
        inner.processing_hold = Some(ProcessingHold {
            started_wall: wall_now,
            start_run_ns,
            scheduled_ns: start_run_ns,
        });
        Ok(start_run_ns)
    }

    /// Finishes a computation started with `hold_for_computation`, supplying
    /// the allocated run-time cost in nanoseconds.
    pub fn finish_computation(&self, allocated_ns: u64) -> Result<ComputationOutcome, String> {
        let _wake = WakeOnDrop(self);
        {
            let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(hold) = &mut inner.processing_hold {
                hold.scheduled_ns = hold
                    .start_run_ns
                    .checked_add(allocated_ns)
                    .ok_or_else(|| "demo clock overflow".to_string())?;
            }
        }
        self.end_computation()
    }

    /// Whether the clock is currently inside a poll round (for collapsed
    /// timestamps).
    pub fn in_poll_round(&self) -> bool {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .in_poll_round
    }

    /// Begins a computation with an allocated run-time cost. Run time stands
    /// still until `end_computation` is called.
    pub fn begin_computation(&self, allocated_ns: u64) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let start_run_ns = inner.reanchor(wall_now)?;
        let scheduled_ns = start_run_ns
            .checked_add(allocated_ns)
            .ok_or_else(|| "demo clock overflow".to_string())?;
        inner.processing_hold = Some(ProcessingHold {
            started_wall: wall_now,
            start_run_ns,
            scheduled_ns,
        });
        Ok(scheduled_ns)
    }

    /// Ends a computation started with `begin_computation`, applying normal
    /// progression, catch-up on overrun, or rate `max`, and draining any
    /// changes requested during processing.
    pub fn end_computation(&self) -> Result<ComputationOutcome, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let Some(hold) = inner.processing_hold.take() else {
            let cur = inner.reanchor(wall_now)?;
            return Ok(ComputationOutcome::DeliveredMax { scheduled_ns: cur });
        };
        let outcome = match inner.timing.pacing {
            Pacing::Max => {
                inner.set_anchor(hold.scheduled_ns, wall_now);
                if hold.scheduled_ns > hold.start_run_ns {
                    let kind = if inner.fast_forward_saved.is_some() {
                        ClockMoveKind::FastForward
                    } else {
                        ClockMoveKind::RateMax
                    };
                    inner.log_move(
                        kind,
                        hold.start_run_ns,
                        hold.scheduled_ns,
                        "end_computation",
                    );
                }
                ComputationOutcome::DeliveredMax {
                    scheduled_ns: hold.scheduled_ns,
                }
            }
            Pacing::Rate(r) => {
                let elapsed = wall_now
                    .saturating_duration_since(hold.started_wall)
                    .as_nanos();
                match checked_add_rate_ns(hold.start_run_ns, elapsed, r) {
                    Ok(brought) if brought < hold.scheduled_ns => {
                        inner.set_anchor(brought, wall_now);
                        if brought > hold.start_run_ns {
                            inner.log_move(
                                ClockMoveKind::NormalProgression,
                                hold.start_run_ns,
                                brought,
                                "end_computation within budget",
                            );
                        }
                        ComputationOutcome::Waiting {
                            current_ns: brought,
                            scheduled_ns: hold.scheduled_ns,
                        }
                    }
                    _ => {
                        // Overrun (or brought >= scheduled_ns): catch up straight
                        // to the scheduled point.
                        inner.set_anchor(hold.scheduled_ns, wall_now);
                        if hold.scheduled_ns > hold.start_run_ns {
                            inner.log_move(
                                ClockMoveKind::CatchUp,
                                hold.start_run_ns,
                                hold.scheduled_ns,
                                "end_computation overrun catch-up",
                            );
                        }
                        ComputationOutcome::CaughtUp {
                            scheduled_ns: hold.scheduled_ns,
                        }
                    }
                }
            }
        };
        if inner.check_depth == 0 {
            let pending = std::mem::take(&mut inner.pending_changes);
            for change in pending {
                let pause = matches!(change, PendingChange::Pause);
                let _ = inner.apply_change_now(change, wall_now);
                if pause {
                    inner.pause_pending = false;
                    inner.pause_effective_run_ns = Some(inner.anchor_run_ns);
                }
            }
        }
        Ok(outcome)
    }

    /// Marks the start of a poll round so simulator latency changes wait until
    /// the round finishes.
    pub fn begin_poll_round(&self) {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((lat, group_ms)) = inner.pending_sim_latency.take() {
            inner.timing.sim_latency = lat;
            inner.timing.group_latency_ms = group_ms;
        }
        inner.in_poll_round = true;
    }

    /// Marks the end of a poll round and applies any pending simulator latency
    /// change.
    pub fn end_poll_round(&self) {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.in_poll_round = false;
        if let Some((lat, group_ms)) = inner.pending_sim_latency.take() {
            inner.timing.sim_latency = lat;
            inner.timing.group_latency_ms = group_ms;
        }
    }

    /// Holds wall-clock progression while the app is executing non-idle work
    /// under `encoded` or `zero` app processing, so host CPU jitter does not
    /// leak into run time. Under `real` app processing, wall time still
    /// advances normally.
    pub fn enter_app_work(&self) -> AppWorkGuard {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let _ = inner.reanchor(wall_now);
        inner.app_busy_depth = inner.app_busy_depth.saturating_add(1);
        drop(inner);
        AppWorkGuard(self.clone())
    }

    /// Enters a harness-driven step without charging stray host wall time
    /// elapsed between harness calls when app processing is `encoded` or
    /// `zero`.
    pub fn enter_harness_step(&self) -> AppWorkGuard {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        if inner.timing.app_processing == AppProcessing::Real {
            let _ = inner.reanchor(wall_now);
        } else {
            let cur = inner.anchor_run_ns;
            inner.set_anchor(cur, wall_now);
        }
        inner.app_busy_depth = inner.app_busy_depth.saturating_add(1);
        drop(inner);
        AppWorkGuard(self.clone())
    }

    /// Arrives at a scheduled point `target_ns` after waiting on the wall
    /// clock. Anchors run time at the exact `target_ns` even if OS sleep
    /// woke slightly late, while still rejecting any target earlier than
    /// the last committed anchor.
    pub fn arrive_at_scheduled_ns(&self, target_ns: u64) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let prev = inner.anchor_run_ns;
        if target_ns < prev {
            return Err("cannot move demo clock backwards".to_string());
        }
        inner.set_anchor(target_ns, wall_now);
        if target_ns > prev {
            let kind = if inner.fast_forward_saved.is_some() {
                ClockMoveKind::FastForward
            } else if matches!(inner.timing.pacing, Pacing::Max) {
                ClockMoveKind::RateMax
            } else {
                ClockMoveKind::NormalProgression
            };
            inner.log_move(kind, prev, target_ns, "arrive_at_scheduled_ns");
        }
        Ok(target_ns)
    }

    /// Advances run time to `target_ns` on catch-up or scheduled point
    /// arrival, setting a new anchor.
    pub fn reach_scheduled_ns(&self, target_ns: u64) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let prev = inner.anchor_run_ns;
        let cur = inner.current_ns_at(wall_now)?;
        if target_ns < cur {
            return Err("cannot move demo clock backwards".to_string());
        }
        inner.set_anchor(target_ns, wall_now);
        if target_ns > prev {
            let kind = if inner.fast_forward_saved.is_some() {
                ClockMoveKind::FastForward
            } else if matches!(inner.timing.pacing, Pacing::Max) {
                ClockMoveKind::RateMax
            } else {
                ClockMoveKind::NormalProgression
            };
            inner.log_move(kind, prev, target_ns, "reach_scheduled_ns");
        }
        Ok(target_ns)
    }

    /// Advances run time by `delta_ns` at rate `max` (or catch-up), rejecting
    /// overflow.
    pub fn advance_by_ns(&self, delta_ns: u64) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let cur = inner.reanchor(wall_now)?;
        let target = cur
            .checked_add(delta_ns)
            .ok_or_else(|| "demo clock overflow".to_string())?;
        inner.set_anchor(target, wall_now);
        if target > cur {
            let kind = if inner.fast_forward_saved.is_some() {
                ClockMoveKind::FastForward
            } else if matches!(inner.timing.pacing, Pacing::Max) {
                ClockMoveKind::RateMax
            } else {
                ClockMoveKind::NormalProgression
            };
            inner.log_move(kind, cur, target, "advance_by_ns");
        }
        Ok(target)
    }

    /// Idle skip: moves run time straight to `target_ns`, rejecting backward
    /// movement or overflow.
    pub fn skip_to_ns(&self, target_ns: u64) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.is_paused() {
            return Ok(inner.anchor_run_ns);
        }
        let wall_now = Instant::now();
        let cur = inner.reanchor(wall_now)?;
        if target_ns < cur {
            return Err("cannot skip demo clock backwards".to_string());
        }
        inner.set_anchor(target_ns, wall_now);
        if target_ns > cur {
            let kind = if inner.fast_forward_saved.is_some() {
                ClockMoveKind::FastForward
            } else {
                ClockMoveKind::IdleSkip
            };
            inner.log_move(kind, cur, target_ns, "skip_to_ns");
        }
        Ok(target_ns)
    }

    /// Jump forward by `delta_ns` nanoseconds. Rejects overflow.
    pub fn jump_ns(&self, delta_ns: u64) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let cur = inner.reanchor(wall_now)?;
        let target = cur
            .checked_add(delta_ns)
            .ok_or_else(|| "demo clock overflow".to_string())?;
        inner.set_anchor(target, wall_now);
        if target > cur {
            inner.log_move(ClockMoveKind::Jump, cur, target, "jump_ns");
        }
        Ok(target)
    }

    /// Jump forward by `delta_s` seconds. Rejects negative, nonfinite, or
    /// overflowing values.
    pub fn jump_seconds(&self, delta_s: f64) -> Result<u64, String> {
        let delta_ns = secs_to_ns(delta_s)?;
        self.jump_ns(delta_ns)
    }

    /// Begins a fast forward to `target_ns`: validates that `target_ns >= now`
    /// and switches to rate `max` and idle `skip`, saving the previous
    /// settings to restore on `end_fast_forward`.
    pub fn begin_fast_forward(&self, target_ns: u64) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let cur = inner.reanchor(wall_now)?;
        if target_ns < cur {
            return Err("cannot fast forward to an earlier time".to_string());
        }
        if inner.fast_forward_saved.is_none() {
            inner.fast_forward_saved = Some(FastForwardSaved {
                pacing: inner.timing.pacing,
                idle: inner.timing.idle,
                preset: inner.timing.preset,
            });
        }
        inner.timing.pacing = Pacing::Max;
        inner.timing.idle = IdleMode::Skip;
        Ok(cur)
    }

    /// Validates and computes target_ns for `fast_forward_by(delta_s)`.
    pub fn fast_forward_by_target(&self, delta_s: f64) -> Result<u64, String> {
        let delta_ns = secs_to_ns(delta_s)?;
        let cur = self.now_ns_checked()?;
        cur.checked_add(delta_ns)
            .ok_or_else(|| "demo clock overflow".to_string())
    }

    /// Ends a fast forward and restores the previous pacing and idle settings.
    pub fn end_fast_forward(&self) -> Result<u64, String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let cur = inner.reanchor(wall_now)?;
        if let Some(saved) = inner.fast_forward_saved.take() {
            inner.timing.pacing = saved.pacing;
            inner.timing.idle = saved.idle;
            inner.timing.preset = saved.preset;
        }
        Ok(cur)
    }

    pub fn pause(&self) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.processing_hold.is_some() || inner.check_depth > 0 {
            inner
                .pending_changes
                .retain(|c| !matches!(c, PendingChange::Pause | PendingChange::Resume));
            inner.pending_changes.push(PendingChange::Pause);
            inner.pause_pending = true;
            return Ok(());
        }
        inner.pause_pending = false;
        inner.apply_change_now(PendingChange::Pause, Instant::now())?;
        inner.pause_effective_run_ns = Some(inner.anchor_run_ns);
        Ok(())
    }

    pub fn resume(&self) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        // Resume restarts the clock now, including a pause that has not taken effect yet.
        inner
            .pending_changes
            .retain(|c| !matches!(c, PendingChange::Pause | PendingChange::Resume));
        inner.pause_pending = false;
        inner.apply_change_now(PendingChange::Resume, Instant::now())
    }

    /// A check is part of the current event. Pause waits until the check finishes.
    pub fn begin_check(&self) {
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.check_depth = inner.check_depth.saturating_add(1);
    }

    pub fn end_check(&self) {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.check_depth = inner.check_depth.saturating_sub(1);
        if inner.check_depth == 0 && inner.processing_hold.is_none() {
            let pending = std::mem::take(&mut inner.pending_changes);
            let wall_now = Instant::now();
            for change in pending {
                let pause = matches!(change, PendingChange::Pause);
                let _ = inner.apply_change_now(change, wall_now);
                if pause {
                    inner.pause_effective_run_ns = Some(inner.anchor_run_ns);
                }
            }
            if inner.pause_pending {
                inner.pause_pending = false;
                if inner.user_paused || inner.panel_open {
                    inner.pause_effective_run_ns = Some(inner.anchor_run_ns);
                }
            }
        }
    }

    pub fn pause_pending(&self) -> bool {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pause_pending
    }

    pub fn pause_effective_run_ns(&self) -> Option<u64> {
        self.0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pause_effective_run_ns
    }

    pub fn set_rate(&self, pacing: Pacing) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        pacing.validate()?;
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(pacing, Pacing::Max) && inner.timing.idle == IdleMode::Paced {
            return Err("demo rate 'max' cannot be combined with idle mode 'paced'".to_string());
        }
        if inner.processing_hold.is_some() {
            inner.pending_changes.push(PendingChange::SetRate(pacing));
            return Ok(());
        }
        inner.apply_change_now(PendingChange::SetRate(pacing), Instant::now())
    }

    pub fn set_timing(&self, timing: DemoTiming) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        timing.validate()?;
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.processing_hold.is_some() {
            inner.pending_changes.push(PendingChange::SetTiming(timing));
            return Ok(());
        }
        inner.apply_change_now(PendingChange::SetTiming(timing), Instant::now())
    }

    pub fn set_preset(&self, preset: Preset) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        let mut next = DemoTiming::preset(preset);
        let existing_profile = self
            .0
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .timing
            .cost_profile
            .clone();
        if next.app_processing == AppProcessing::Encoded {
            next.cost_profile = existing_profile;
        }
        self.set_timing(next)
    }

    /// Opens the manual time control panel, pausing the clock automatically.
    pub fn open_panel(&self) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let _ = inner.reanchor(wall_now)?;
        inner.panel_open = true;
        if inner.check_depth > 0 || inner.processing_hold.is_some() {
            inner.pause_pending = true;
        }
        inner.panel_pause_override = None;
        inner.panel_rate_override = None;
        Ok(())
    }

    /// Records a Pause or Resume button press inside the open panel.
    pub fn panel_set_pause(&self, paused: bool) {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.panel_pause_override = Some(paused);
    }

    /// Records a rate choice inside the open panel (applied on close).
    pub fn panel_set_rate(&self, pacing: Pacing) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        pacing.validate()?;
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.panel_rate_override = Some(pacing);
        Ok(())
    }

    /// Closes the manual time control panel, applying any rate or pause choice
    /// made in the panel and resuming if appropriate.
    pub fn close_panel(&self) -> Result<(), String> {
        let _wake = WakeOnDrop(self);
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        if let Some(pacing) = inner.panel_rate_override.take() {
            inner.timing.pacing = pacing;
            if matches!(pacing, Pacing::Max) {
                inner.timing.idle = IdleMode::Skip;
            }
        }
        if let Some(paused) = inner.panel_pause_override.take() {
            inner.user_paused = paused;
        }
        inner.panel_open = false;
        let cur = inner.anchor_run_ns;
        inner.set_anchor(cur, wall_now);
        Ok(())
    }

    /// While this guard lives, a paused clock may move for fast forward or jump.
    /// Dropping it pauses the clock again if it was paused, including on error or panic.
    pub fn allow_move_while_paused(&self) -> AllowMoveWhilePaused {
        let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let was_paused = inner.user_paused || inner.panel_open;
        if was_paused {
            inner.allow_move_while_paused = true;
        }
        drop(inner);
        self.wake_waiters();
        AllowMoveWhilePaused {
            clock: self.clone(),
            active: was_paused,
        }
    }

    /// Advances run time by a simulated wait, or waits while the clock is paused.
    /// At a fixed rate the wait follows wall time, scaled by the rate.
    pub fn sleep_run_ms(&self, milliseconds: u64) {
        let delta_ns = milliseconds.saturating_mul(1_000_000);
        loop {
            let paused = {
                let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.is_paused()
            };
            if paused {
                self.sleep_while_paused(None);
                continue;
            }
            let pacing = {
                let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.timing.pacing
            };
            match pacing {
                Pacing::Max => {
                    let _wake = WakeOnDrop(self);
                    let mut inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
                    if inner.is_paused() {
                        continue;
                    }
                    let cur = inner.anchor_run_ns;
                    let next = cur.saturating_add(delta_ns);
                    inner.set_anchor(next, Instant::now());
                    return;
                }
                Pacing::Rate(rate) => {
                    let wall_ms = if rate > 0.0 {
                        (milliseconds as f64 / rate).ceil() as u64
                    } else {
                        milliseconds
                    };
                    std::thread::sleep(std::time::Duration::from_millis(wall_ms));
                    return;
                }
            }
        }
    }

    /// Wakes threads that are sleeping until the clock changes.
    pub fn wake_waiters(&self) {
        let _wake = self.0.wake.lock().unwrap_or_else(|e| e.into_inner());
        self.0.changed.notify_all();
    }

    /// Sleeps until the clock changes or `cancel` is set. Does nothing when
    /// the clock is not paused. The caller re-checks afterwards.
    pub fn wait_while_paused(&self, cancel: &AtomicBool) {
        self.sleep_while_paused(Some(cancel));
    }

    fn sleep_while_paused(&self, cancel: Option<&AtomicBool>) {
        if cancel.is_some_and(|c| c.load(Ordering::SeqCst)) {
            return;
        }
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if !inner.is_paused() {
            return;
        }
        let wake = self.0.wake.lock().unwrap_or_else(|e| e.into_inner());
        if !inner.is_paused() || cancel.is_some_and(|c| c.load(Ordering::SeqCst)) {
            return;
        }
        drop(inner);
        let _wake = self.0.changed.wait(wake).unwrap_or_else(|e| e.into_inner());
    }

    /// Records the connection and recording pass the interface shows, so a
    /// state read does not have to ask the worker.
    pub fn publish_view(&self, connected: bool, pass: Option<u64>, vehicle: &str, recording: bool) {
        self.0
            .published_connected
            .store(connected, Ordering::SeqCst);
        *self
            .0
            .published_pass
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = pass;
        *self
            .0
            .published_vehicle
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = vehicle.to_string();
        self.0
            .published_recording
            .store(recording, Ordering::SeqCst);
    }

    pub fn published_connected(&self) -> bool {
        self.0.published_connected.load(Ordering::SeqCst)
    }

    pub fn published_pass(&self) -> Option<u64> {
        *self
            .0
            .published_pass
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    pub fn published_vehicle(&self) -> String {
        self.0
            .published_vehicle
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn published_recording(&self) -> bool {
        self.0.published_recording.load(Ordering::SeqCst)
    }

    /// Wall-clock duration to wait for a scheduled point (e.g. simulated
    /// latency or encoded app processing). Returns `None` when paused.
    pub fn wall_wait_for_scheduled(&self, target_ns: u64) -> Option<Duration> {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.is_paused() {
            return None;
        }
        let cur = inner
            .current_ns_at(Instant::now())
            .unwrap_or(inner.anchor_run_ns);
        if target_ns <= cur {
            return Some(Duration::ZERO);
        }
        match inner.timing.pacing {
            Pacing::Max => Some(Duration::ZERO),
            Pacing::Rate(r) => {
                let wait_ns = ((target_ns - cur) as f64 / r).max(0.0);
                if !wait_ns.is_finite() || wait_ns >= TWO_POW_64 {
                    Some(Duration::from_secs(u64::MAX / 2))
                } else {
                    Some(Duration::from_nanos(wait_ns.round() as u64))
                }
            }
        }
    }

    /// Wall-clock duration to wait while the worker is completely idle until
    /// `target_ns`. Returns `None` when paused, `Some(Duration::ZERO)` when
    /// idle mode is `Skip` or pacing is `Max`.
    pub fn wall_wait_for_idle(&self, target_ns: u64) -> Option<Duration> {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.is_paused() {
            return None;
        }
        if matches!(inner.timing.pacing, Pacing::Max) || inner.timing.idle == IdleMode::Skip {
            return Some(Duration::ZERO);
        }
        let cur = inner
            .current_ns_at(Instant::now())
            .unwrap_or(inner.anchor_run_ns);
        if target_ns <= cur {
            return Some(Duration::ZERO);
        }
        match inner.timing.pacing {
            Pacing::Max => Some(Duration::ZERO),
            Pacing::Rate(r) => {
                let wait_ns = ((target_ns - cur) as f64 / r).max(0.0);
                if !wait_ns.is_finite() || wait_ns >= TWO_POW_64 {
                    Some(Duration::from_secs(u64::MAX / 2))
                } else {
                    Some(Duration::from_nanos(wait_ns.round() as u64))
                }
            }
        }
    }

    /// Wall-clock duration remaining until `target_ns` from the current
    /// anchor (ignoring `app_busy_depth`, used by `wait_until_scheduled`).
    fn wall_wait_for_delivery(&self, target_ns: u64) -> Option<Duration> {
        let inner = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.is_paused() {
            return None;
        }
        let cur = match inner.timing.pacing {
            Pacing::Max => inner.anchor_run_ns,
            Pacing::Rate(r) => {
                let elapsed = Instant::now()
                    .saturating_duration_since(inner.anchor_wall)
                    .as_nanos();
                checked_add_rate_ns(inner.anchor_run_ns, elapsed, r).unwrap_or(inner.anchor_run_ns)
            }
        };
        if target_ns <= cur {
            return Some(Duration::ZERO);
        }
        match inner.timing.pacing {
            Pacing::Max => Some(Duration::ZERO),
            Pacing::Rate(r) => {
                let wait_ns = ((target_ns - cur) as f64 / r).max(0.0);
                if !wait_ns.is_finite() || wait_ns >= TWO_POW_64 {
                    Some(Duration::from_secs(u64::MAX / 2))
                } else {
                    Some(Duration::from_nanos(wait_ns.round() as u64))
                }
            }
        }
    }

    /// Waits on the wall clock until `target_ns` is reached for a scheduled
    /// operation, then anchors the clock at the exact `target_ns`. Used by
    /// the adapter and encoded app processing in virtual-clock mode.
    pub fn wait_until_scheduled(&self, target_ns: u64) -> Result<u64, String> {
        if self.now_ns() >= target_ns {
            return Ok(self.now_ns());
        }
        loop {
            match self.wall_wait_for_delivery(target_ns) {
                None => {
                    // Paused: sleep until resume, a jump, or another clock change.
                    self.sleep_while_paused(None);
                }
                Some(Duration::ZERO) => {
                    return self.arrive_at_scheduled_ns(target_ns);
                }
                Some(wait) => {
                    // Sleep in small slices if long so pause/rate changes can
                    // interrupt promptly.
                    let slice = wait.min(Duration::from_millis(20));
                    std::thread::sleep(slice);
                    if matches!(self.wall_wait_for_delivery(target_ns), Some(Duration::ZERO)) {
                        return self.arrive_at_scheduled_ns(target_ns);
                    }
                }
            }
        }
    }
}

pub struct AllowMoveWhilePaused {
    clock: DemoRunClock,
    active: bool,
}

impl Drop for AllowMoveWhilePaused {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let mut inner = self.clock.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.allow_move_while_paused = false;
        drop(inner);
        self.clock.wake_waiters();
    }
}

struct WakeOnDrop<'a>(&'a DemoRunClock);

impl Drop for WakeOnDrop<'_> {
    fn drop(&mut self) {
        self.0.wake_waiters();
    }
}

/// RAII guard returned by `DemoRunClock::enter_app_work`.
pub struct AppWorkGuard(DemoRunClock);

impl Drop for AppWorkGuard {
    fn drop(&mut self) {
        let _wake = WakeOnDrop(&self.0);
        let mut inner = self.0.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        let wall_now = Instant::now();
        let _ = inner.reanchor(wall_now);
        inner.app_busy_depth = inner.app_busy_depth.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_match_design() {
        let r = DemoTiming::preset(Preset::Realistic);
        assert_eq!(r.sim_latency, SimLatency::PerItem);
        assert_eq!(r.app_processing, AppProcessing::Real);
        assert_eq!(r.idle, IdleMode::Paced);
        assert_eq!(r.pacing, Pacing::Rate(1.0));
        assert!(r.validate().is_ok());

        let m = DemoTiming::preset(Preset::Measure);
        assert_eq!(m.sim_latency, SimLatency::PerItem);
        assert_eq!(m.app_processing, AppProcessing::Real);
        assert_eq!(m.idle, IdleMode::Skip);
        assert_eq!(m.pacing, Pacing::Rate(1.0));
        assert!(m.validate().is_ok());

        let mut d = DemoTiming::preset(Preset::Deterministic);
        assert_eq!(d.sim_latency, SimLatency::PerItem);
        assert_eq!(d.app_processing, AppProcessing::Encoded);
        assert_eq!(d.idle, IdleMode::Skip);
        assert_eq!(d.pacing, Pacing::Max);
        assert!(d.validate().is_err()); // requires cost profile
        d.cost_profile = Some(CostProfile::constant_ns(1_000_000));
        assert!(d.validate().is_ok());

        let di = DemoTiming::preset(Preset::DetailedInstant);
        assert_eq!(di.sim_latency, SimLatency::PerItem);
        assert_eq!(di.app_processing, AppProcessing::Zero);
        assert_eq!(di.idle, IdleMode::Skip);
        assert_eq!(di.pacing, Pacing::Max);
        assert!(di.validate().is_ok());

        let c = DemoTiming::preset(Preset::Collapsed);
        assert_eq!(c.sim_latency, SimLatency::Grouped);
        assert_eq!(c.app_processing, AppProcessing::Zero);
        assert_eq!(c.idle, IdleMode::Skip);
        assert_eq!(c.pacing, Pacing::Max);
        assert!(c.validate().is_ok());

        let s = DemoTiming::preset(Preset::SequencingOnly);
        assert_eq!(s.sim_latency, SimLatency::None);
        assert_eq!(s.app_processing, AppProcessing::Zero);
        assert_eq!(s.idle, IdleMode::Skip);
        assert_eq!(s.pacing, Pacing::Max);
        assert!(s.validate().is_ok());
    }

    #[test]
    fn invalid_rates_and_combinations_rejected() {
        assert!(Pacing::rate(0.0).is_err());
        assert!(Pacing::rate(-1.0).is_err());
        assert!(Pacing::rate(f64::NAN).is_err());
        assert!(Pacing::rate(f64::INFINITY).is_err());
        assert!(Pacing::parse("0").is_err());
        assert!(Pacing::parse("-0.5").is_err());

        let mut t = DemoTiming::preset(Preset::Realistic);
        t.pacing = Pacing::Max;
        t.idle = IdleMode::Paced;
        assert!(t.validate().is_err());

        // Separate cost profile without poll_round_ns rejected with collapsed timestamps.
        let mut c = DemoTiming::preset(Preset::Collapsed);
        c.app_processing = AppProcessing::Encoded;
        c.cost_profile = Some(CostProfile::Separate {
            decode_response_ns: 100,
            process_reading_ns: 100,
            process_poll_round_ns: None,
            handle_timer_ns: 100,
        });
        assert!(c.validate().is_err());
    }

    #[test]
    fn u64_storage_limits_exact_and_overflow_rejected() {
        let clock =
            DemoRunClock::new(DemoTiming::preset(Preset::Realistic), 10.0, 1_700_000_000).unwrap();
        // Pause so wall time doesn't interfere while testing exact u64::MAX edges.
        clock.pause().unwrap();

        // Jump to u64::MAX succeeds (accounting for any nanoseconds elapsed before pause).
        let remaining = u64::MAX - clock.now_ns();
        assert_eq!(clock.jump_ns(remaining).unwrap(), u64::MAX);
        assert_eq!(clock.now_ns(), u64::MAX);

        // 1. Jump past u64::MAX rejected, run time unchanged.
        assert!(clock.jump_ns(1).is_err());
        assert_eq!(clock.now_ns(), u64::MAX);

        // 2. Fast forward by > 0 past u64::MAX rejected, run time unchanged.
        assert!(clock.fast_forward_by_target(1.0).is_err());
        assert_eq!(clock.now_ns(), u64::MAX);

        // 3. Catch-up / computation allocation past u64::MAX rejected.
        assert!(clock.begin_computation(1).is_err());
        assert_eq!(clock.now_ns(), u64::MAX);

        // 4. Rate max advance_by_ns past u64::MAX rejected.
        assert!(clock.advance_by_ns(1).is_err());
        assert_eq!(clock.now_ns(), u64::MAX);

        // 5. Normal progression past u64::MAX rejected.
        clock.resume().unwrap();
        assert!(clock.advance_normal_wall(1).is_err());
        assert_eq!(clock.now_ns(), u64::MAX);

        // 6. Idle skip cannot move beyond u64::MAX (already at max, and checked_add rejects +1).
        assert!(checked_add_rate_ns(u64::MAX, 1, 1.0).is_err());
        assert!(u64::MAX.checked_add(1).is_none());
        assert_eq!(clock.now_ns(), u64::MAX);
    }

    #[test]
    fn long_run_past_60_days_no_wrap_and_exact_nanoseconds() {
        let base_app = 1.25;
        let clock = DemoRunClock::new(
            DemoTiming::preset(Preset::Realistic),
            base_app,
            1_700_000_000,
        )
        .unwrap();
        clock.pause().unwrap();
        let start_ns = clock.now_ns();
        let sixty_days_ns: u64 = 60 * 86_400 * 1_000_000_000;
        // Crosses 32-bit ms limit (~49.7 days).
        assert!(sixty_days_ns > (u32::MAX as u64) * 1_000_000);
        assert_eq!(
            clock.jump_ns(sixty_days_ns).unwrap(),
            start_ns + sixty_days_ns
        );

        // Run normally for 5 seconds at rate 2.0 (2.5 s wall-clock equivalent).
        clock.set_rate(Pacing::Rate(2.0)).unwrap();
        clock.resume().unwrap();
        let wall_ns: u128 = 2_500_000_000;
        let after = clock.advance_normal_wall(wall_ns).unwrap();
        clock.pause().unwrap();
        // Exact sum of jump and normal progression in nanoseconds (within the
        // few microseconds of real wall time between resume and pause).
        assert!(after >= start_ns + sixty_days_ns + 5_000_000_000);
        assert!(after - (start_ns + sixty_days_ns + 5_000_000_000) < 10_000_000);

        let expected_stamp = base_app + (clock.now_ns() as f64) * 1e-9;
        let actual_stamp = clock.sample_seconds();
        assert!((actual_stamp - expected_stamp).abs() < 1e-6);
    }

    #[test]
    fn panel_pause_and_resume_semantics() {
        let clock = DemoRunClock::new(DemoTiming::preset(Preset::Realistic), 0.0, 0).unwrap();
        assert!(!clock.is_paused());

        // Open panel while running -> paused; close without changes -> resumes.
        clock.open_panel().unwrap();
        assert!(clock.is_paused());
        clock.close_panel().unwrap();
        assert!(!clock.is_paused());

        // Open panel, set rate 0.5, close -> runs at 0.5.
        clock.open_panel().unwrap();
        clock.panel_set_rate(Pacing::Rate(0.5)).unwrap();
        clock.close_panel().unwrap();
        assert!(!clock.is_paused());
        assert_eq!(clock.timing().pacing, Pacing::Rate(0.5));

        // Open while paused, close -> stays paused.
        clock.pause().unwrap();
        clock.open_panel().unwrap();
        assert!(clock.is_paused());
        clock.close_panel().unwrap();
        assert!(clock.is_paused());

        // Press Resume in panel -> runs on close.
        clock.open_panel().unwrap();
        clock.panel_set_pause(false);
        clock.close_panel().unwrap();
        assert!(!clock.is_paused());

        // Press Pause in panel -> stays paused on close.
        clock.open_panel().unwrap();
        clock.panel_set_pause(true);
        clock.close_panel().unwrap();
        assert!(clock.is_paused());

        // Harness resume while panel is open does not start clock before panel closes.
        clock.open_panel().unwrap();
        clock.resume().unwrap();
        assert!(clock.is_paused());
        clock.close_panel().unwrap();
        assert!(!clock.is_paused());
    }

    #[test]
    fn computation_overrun_catches_up_and_drains_pending_changes() {
        let clock = DemoRunClock::new(DemoTiming::preset(Preset::Realistic), 0.0, 0).unwrap();
        clock.set_rate(Pacing::Rate(10.0)).unwrap();
        // Allocated 10 ms -> at rate 10, wall budget is 1 ms.
        let scheduled = clock.begin_computation(10_000_000).unwrap();
        let held = clock.now_ns();
        // Request pause during computation: must wait until end_computation.
        clock.pause().unwrap();
        assert!(!clock.is_paused());
        std::thread::sleep(Duration::from_millis(15));
        // Still held at start_run_ns!
        assert_eq!(clock.now_ns(), held);
        let outcome = clock.end_computation().unwrap();
        assert_eq!(
            outcome,
            ComputationOutcome::CaughtUp {
                scheduled_ns: scheduled
            }
        );
        assert_eq!(clock.now_ns(), scheduled);
        // Pending pause applied once processing finished.
        assert!(clock.is_paused());
    }

    #[test]
    fn scheduling_log_records_every_clock_move_kind() {
        let mut t = DemoTiming::preset(Preset::Realistic);
        t.pacing = Pacing::Rate(1.0);
        let clock = DemoRunClock::new(t, 0.0, 1_700_000_000).unwrap();
        assert!(!clock.is_scheduling_log_enabled());
        clock.set_scheduling_log_stderr(false);

        clock.jump_ns(1_000_000).unwrap();
        assert!(clock.scheduling_log().is_empty());

        clock.set_scheduling_log(true);
        clock.advance_normal_wall(5_000_000).unwrap();
        clock.begin_computation(1_000_000).unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let outcome = clock.end_computation().unwrap();
        assert!(matches!(outcome, ComputationOutcome::CaughtUp { .. }));
        let after_catch = clock.now_ns();
        clock.skip_to_ns(after_catch + 10_000_000).unwrap();
        let ff_target = clock.now_ns() + 20_000_000;
        clock.begin_fast_forward(ff_target).unwrap();
        clock.skip_to_ns(ff_target).unwrap();
        clock.end_fast_forward().unwrap();
        clock.jump_ns(50_000_000).unwrap();
        let mut t_max = DemoTiming::preset(Preset::SequencingOnly);
        t_max.pacing = Pacing::Max;
        t_max.idle = IdleMode::Skip;
        clock.set_timing(t_max).unwrap();
        let before_max = clock.now_ns();
        clock.reach_scheduled_ns(before_max + 3_000_000).unwrap();

        let kinds: Vec<ClockMoveKind> = clock
            .scheduling_log()
            .into_iter()
            .filter_map(|e| match e {
                ScheduleLogEntry::ClockMove {
                    kind,
                    from_ns,
                    to_ns,
                    ..
                } => {
                    assert!(to_ns > from_ns);
                    Some(kind)
                }
                _ => None,
            })
            .collect();
        for expected in [
            ClockMoveKind::NormalProgression,
            ClockMoveKind::CatchUp,
            ClockMoveKind::IdleSkip,
            ClockMoveKind::FastForward,
            ClockMoveKind::Jump,
            ClockMoveKind::RateMax,
        ] {
            assert!(
                kinds.contains(&expected),
                "missing {expected:?} in {kinds:?}"
            );
        }
    }

    #[cfg(target_os = "linux")]
    fn voluntary_switches(name: &str) -> u64 {
        let tasks = std::fs::read_dir("/proc/self/task").expect("task dir");
        for task in tasks {
            let task = task.expect("task").path();
            let comm = std::fs::read_to_string(task.join("comm")).unwrap_or_default();
            if comm.trim() == name {
                let status = std::fs::read_to_string(task.join("status")).expect("status");
                for line in status.lines() {
                    if let Some(value) = line.strip_prefix("voluntary_ctxt_switches:") {
                        return value.trim().parse().expect("switch count");
                    }
                }
            }
        }
        panic!("thread {name} not found");
    }

    #[test]
    fn paused_scheduled_wait_sleeps_until_the_clock_changes() {
        let clock = DemoRunClock::new(DemoTiming::preset(Preset::Realistic), 0.0, 0).unwrap();
        clock.pause().unwrap();
        let target = clock.now_ns() + 5_000_000_000;
        let waiter = clock.clone();
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("paused-wait".into())
            .spawn(move || {
                let result = waiter.wait_until_scheduled(target);
                done_tx.send(result).unwrap();
            })
            .unwrap();
        std::thread::sleep(Duration::from_millis(80));
        assert!(done_rx.try_recv().is_err(), "paused wait returned early");
        #[cfg(target_os = "linux")]
        let before = voluntary_switches("paused-wait");
        std::thread::sleep(Duration::from_millis(400));
        #[cfg(target_os = "linux")]
        {
            let after = voluntary_switches("paused-wait");
            // A 5 ms poll would wake about 80 times in 400 ms.
            assert!(
                after.saturating_sub(before) < 10,
                "paused wait kept waking: {} -> {after}",
                before
            );
        }
        assert!(
            done_rx.try_recv().is_err(),
            "paused wait returned while paused"
        );
        clock.resume().unwrap();
        let result = done_rx
            .recv_timeout(Duration::from_secs(8))
            .expect("resume wakes the paused wait");
        assert!(result.is_ok(), "{result:?}");
        thread.join().unwrap();
    }
}

#[cfg(test)]
mod pause_check_tests {
    use super::*;

    #[test]
    fn pause_during_a_check_waits_until_the_check_finishes() {
        let clock = DemoRunClock::new(DemoTiming::preset(Preset::SequencingOnly), 0.0, 0).unwrap();
        clock.begin_check();
        clock.pause().unwrap();
        assert!(clock.pause_pending());
        assert!(!clock.is_paused(), "pause waits until the check finishes");
        let before = clock.now_ns();
        clock.sleep_run_ms(100);
        assert!(clock.now_ns() >= before + 100_000_000);
        clock.end_check();
        assert!(!clock.pause_pending());
        assert!(clock.is_paused());
        assert_eq!(clock.pause_effective_run_ns(), Some(clock.now_ns()));
    }

    #[test]
    fn resume_during_a_check_restarts_the_clock_at_once() {
        let clock = DemoRunClock::new(DemoTiming::preset(Preset::SequencingOnly), 0.0, 0).unwrap();
        clock.pause().unwrap();
        assert!(clock.is_paused());
        clock.begin_check();
        clock.resume().unwrap();
        assert!(!clock.is_paused());
        clock.end_check();
        assert!(!clock.is_paused());
    }

    #[test]
    fn simulated_sleep_advances_run_time_when_it_does_not_follow_the_wall() {
        let clock = DemoRunClock::new(DemoTiming::preset(Preset::Collapsed), 0.0, 0).unwrap();
        let before = clock.now_ns();
        clock.sleep_run_ms(250);
        assert_eq!(clock.now_ns(), before + 250_000_000);
    }
}
