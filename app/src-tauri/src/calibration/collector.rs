//! Live calibration collectors:
//! - Automatic multi-curve driving collector (moving >= 5 km/h + settled stops,
//!   opt-in per curve, isolated from demo and replay).
//! - Guided incremental fill / measured-steps session (works even while
//!   automatic driving collection is off).
//! - Direct reference-point / 2-point anchor capture (works even while
//!   automatic driving collection is off).

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use caruspex_analysis::curve_fit::observe::{
    self, DriveSample, SteadyStatus, TrustedRange, check_steady,
};
use caruspex_record::CustomPid;
use serde::Serialize;

use crate::calibration::store::{
    self, CurveConfig, Observation, ObservationKind, SensorRef, StoredBlockPoint, StoredSlosh,
};
use crate::rows::LiveRow;

const PID_SPEED: i32 = 0x0D;
/// A pause this long between readings ends a driving collection session, seconds.
const DRIVE_GAP_S: f64 = 300.0;
/// Readings older than this are not used for speed or rate integration, seconds.
const FRESH_S: f64 = 5.0;
/// Quiet window length required for manual steady capture, seconds.
pub(crate) const MANUAL_STEADY_WINDOW_S: f64 = 5.0;
/// Minimum samples in the quiet window for manual steady capture.
pub(crate) const MANUAL_STEADY_MIN_SAMPLES: usize = 5;
/// Retention window for live manual-capture samples per sensor, seconds.
const LIVE_HISTORY_S: f64 = 60.0;
const LIVE_HISTORY_CAP: usize = 600;

/// Resolves a `SensorRef` to the runtime `LiveRow.pid` / `CustomPid.key`.
pub(crate) fn resolve_sensor_key(sensor: &SensorRef, custom_pids: &[CustomPid]) -> Option<i32> {
    if sensor.pack.is_empty() {
        let req = sensor.request.trim().to_ascii_uppercase();
        let hex = req.strip_prefix("01").unwrap_or(&req);
        if hex.len() == 2 {
            return i32::from_str_radix(hex, 16).ok();
        }
        return None;
    }
    if let Some(key) = caruspex_record::resolve_fuel_key(
        &sensor.pack,
        &sensor.header,
        &sensor.request,
        &sensor.name,
    ) {
        return Some(key);
    }
    let req_up = sensor.request.trim().to_ascii_uppercase();
    let hdr_up = sensor.header.trim().to_ascii_uppercase();
    custom_pids
        .iter()
        .find(|p| {
            p.pack == sensor.pack
                && p.request.trim().to_ascii_uppercase() == req_up
                && p.name == sensor.name
                && (hdr_up.is_empty() || p.header.trim().to_ascii_uppercase() == hdr_up)
        })
        .map(|p| p.key)
}

/// Active guided measured-steps session state.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StepSessionState {
    pub car: String,
    pub curve_name: String,
    pub x_start: Option<f64>,
    pub x_start_sigma: Option<f64>,
    pub steps_recorded: usize,
}

/// Live calibration status returned to the Garage Calibration tab.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalibrationLiveStatus {
    pub connected: bool,
    pub simulated: bool,
    pub collecting: bool,
    pub current_x: Option<f64>,
    pub steady: bool,
    pub remaining_s: f64,
    pub median_x: Option<f64>,
    pub sd_x: Option<f64>,
    pub sample_count: usize,
    pub step_session: Option<StepSessionState>,
}

/// Result of recording one measured step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StepRecordResult {
    pub observation: Observation,
    pub session: StepSessionState,
}

#[derive(Default)]
struct LiveTracker {
    connected_car: String,
    simulated: bool,
    collecting_curves: Vec<String>,
    samples: HashMap<i32, VecDeque<(f64, f64)>>,
    step_session: Option<StepSessionState>,
}

/// State shared between the worker thread and Tauri commands.
#[derive(Default)]
pub(crate) struct SharedCalibration {
    config_generation: AtomicU64,
    live: Mutex<LiveTracker>,
    /// Car, applied fuel curve and why 012F is not read through it, as the
    /// worker last saw it.
    fuel_not_in_effect: Mutex<
        Option<(
            String,
            String,
            crate::calibration::fit_store::FuelCurveNotInEffect,
        )>,
    >,
}

fn steady_scatter_limit(cfg: &CurveConfig) -> f64 {
    if let Some([lo, hi]) = cfg.trusted_range {
        let span = (hi - lo).abs();
        if span > 0.0 {
            return (0.01 * span).max(1e-4);
        }
    }
    match cfg.x.unit.trim() {
        "%" => 1.0,
        "V" => 0.05,
        _ => 0.5,
    }
}

impl SharedCalibration {
    /// Signals the worker collector to reload curve configs on the next tick.
    pub(crate) fn bump_config(&self) {
        self.config_generation.fetch_add(1, Ordering::SeqCst);
    }

    pub(crate) fn generation(&self) -> u64 {
        self.config_generation.load(Ordering::SeqCst)
    }

    /// Stores why the applied fuel curve of a car is not used for 012F.
    pub(crate) fn set_fuel_curve_not_in_effect(
        &self,
        report: Option<(
            String,
            String,
            crate::calibration::fit_store::FuelCurveNotInEffect,
        )>,
    ) {
        if let Ok(mut g) = self.fuel_not_in_effect.lock() {
            *g = report;
        }
    }

    /// Why the applied fuel curve `curve` of car `car` is not used for
    /// 012F, if the worker found such a reason.
    pub(crate) fn fuel_curve_not_in_effect(
        &self,
        car: &str,
        curve: &str,
    ) -> Option<crate::calibration::fit_store::FuelCurveNotInEffect> {
        let g = self.fuel_not_in_effect.lock().ok()?;
        let (c, name, why) = g.as_ref()?;
        (c == car && name == curve).then(|| why.clone())
    }

    /// Records a live pre-calibration sample from the worker loop.
    pub(crate) fn push_live(
        &self,
        car: &str,
        simulated: bool,
        key: i32,
        t_s: f64,
        raw_value: f64,
        collecting_curves: &[String],
    ) {
        let Ok(mut g) = self.live.lock() else {
            return;
        };
        if g.connected_car != car || g.simulated != simulated {
            g.connected_car = car.to_string();
            g.simulated = simulated;
            g.samples.clear();
            g.step_session = None;
        }
        g.collecting_curves.clear();
        g.collecting_curves
            .extend(collecting_curves.iter().cloned());
        if t_s.is_finite() && raw_value.is_finite() {
            let buf = g.samples.entry(key).or_default();
            buf.push_back((t_s, raw_value));
            while buf.len() > LIVE_HISTORY_CAP
                || buf
                    .front()
                    .is_some_and(|&(t0, _)| t_s - t0 > LIVE_HISTORY_S)
            {
                buf.pop_front();
            }
        }
    }

    /// Updates the connected car and active collecting curves without pushing
    /// a sample (used when syncing background polling before the first tick).
    pub(crate) fn set_collecting(&self, car: &str, simulated: bool, collecting_curves: &[String]) {
        let Ok(mut g) = self.live.lock() else {
            return;
        };
        if g.connected_car != car || g.simulated != simulated {
            g.connected_car = car.to_string();
            g.simulated = simulated;
            g.samples.clear();
            g.step_session = None;
        }
        g.collecting_curves.clear();
        g.collecting_curves
            .extend(collecting_curves.iter().cloned());
    }

    /// Clears live connection state on disconnect or shutdown.
    pub(crate) fn clear_live(&self) {
        let Ok(mut g) = self.live.lock() else {
            return;
        };
        g.connected_car.clear();
        g.simulated = false;
        g.collecting_curves.clear();
        g.samples.clear();
        g.step_session = None;
    }

    fn steady_for_key(
        tracker: &LiveTracker,
        key: Option<i32>,
        cfg: &CurveConfig,
    ) -> (Option<f64>, SteadyStatus) {
        let Some(k) = key else {
            return (
                None,
                SteadyStatus {
                    steady: false,
                    remaining_s: MANUAL_STEADY_WINDOW_S,
                    median_x: None,
                    sd_x: None,
                    n: 0,
                },
            );
        };
        let Some(buf) = tracker.samples.get(&k) else {
            return (
                None,
                SteadyStatus {
                    steady: false,
                    remaining_s: MANUAL_STEADY_WINDOW_S,
                    median_x: None,
                    sd_x: None,
                    n: 0,
                },
            );
        };
        let current = buf.back().map(|&(_, x)| x);
        let slice: Vec<(f64, f64)> = buf.iter().copied().collect();
        let status = check_steady(
            &slice,
            MANUAL_STEADY_WINDOW_S,
            MANUAL_STEADY_MIN_SAMPLES,
            steady_scatter_limit(cfg),
        );
        (current, status)
    }

    /// Returns live status and steady state for one curve of a car.
    pub(crate) fn live_status(
        &self,
        base: &Path,
        car: &str,
        curve_name: &str,
        key: Option<i32>,
    ) -> CalibrationLiveStatus {
        let (cfg_opt, _) = store::read_curve(base, car, curve_name);
        let cfg = cfg_opt.unwrap_or_default();
        let Ok(g) = self.live.lock() else {
            return CalibrationLiveStatus {
                connected: false,
                simulated: false,
                collecting: false,
                current_x: None,
                steady: false,
                remaining_s: MANUAL_STEADY_WINDOW_S,
                median_x: None,
                sd_x: None,
                sample_count: 0,
                step_session: None,
            };
        };
        let connected = !car.is_empty() && g.connected_car == car;
        let collecting =
            connected && !g.simulated && g.collecting_curves.iter().any(|c| c == curve_name);
        let (current_x, st) = if connected {
            Self::steady_for_key(&g, key, &cfg)
        } else {
            (
                None,
                SteadyStatus {
                    steady: false,
                    remaining_s: MANUAL_STEADY_WINDOW_S,
                    median_x: None,
                    sd_x: None,
                    n: 0,
                },
            )
        };
        let step_session = g
            .step_session
            .as_ref()
            .filter(|s| s.car == car && s.curve_name == curve_name)
            .cloned();
        CalibrationLiveStatus {
            connected,
            simulated: connected && g.simulated,
            collecting,
            current_x,
            steady: st.steady,
            remaining_s: st.remaining_s,
            median_x: st.median_x,
            sd_x: st.sd_x,
            sample_count: st.n,
            step_session,
        }
    }

    /// Starts a guided measured-steps session (works even when `collect` is off).
    pub(crate) fn step_start(
        &self,
        base: &Path,
        car: &str,
        curve_name: &str,
    ) -> Result<StepSessionState, String> {
        let (cfg_opt, _) = store::read_curve(base, car, curve_name);
        let Some(cfg) = cfg_opt else {
            return Err(format!("Curve '{curve_name}' not found."));
        };
        if !cfg.collectors.measured_steps {
            return Err(format!(
                "Measured steps mode is not enabled on curve '{curve_name}'."
            ));
        }
        let mut g = self.live.lock().map_err(|_| "Lock poisoned".to_string())?;
        if g.connected_car != car {
            return Err("Connect to this vehicle to record measured steps.".to_string());
        }
        if g.simulated {
            return Err("Demo and replay connections cannot write calibration data.".to_string());
        }
        let session = StepSessionState {
            car: car.to_string(),
            curve_name: curve_name.to_string(),
            x_start: None,
            x_start_sigma: None,
            steps_recorded: 0,
        };
        g.step_session = Some(session.clone());
        Ok(session)
    }

    /// Locks in the initial steady reading `x_start` for the active step session.
    pub(crate) fn step_capture_start(
        &self,
        base: &Path,
        car: &str,
        curve_name: &str,
        key: Option<i32>,
    ) -> Result<StepSessionState, String> {
        let (cfg_opt, _) = store::read_curve(base, car, curve_name);
        let Some(cfg) = cfg_opt else {
            return Err(format!("Curve '{curve_name}' not found."));
        };
        let mut g = self.live.lock().map_err(|_| "Lock poisoned".to_string())?;
        if g.connected_car != car || g.simulated {
            return Err("Real vehicle connection required.".to_string());
        }
        let (_, st) = Self::steady_for_key(&g, key, &cfg);
        if !st.steady {
            return Err(format!(
                "Reading is not steady yet (wait {:.0} s).",
                st.remaining_s.ceil()
            ));
        }
        let x = st
            .median_x
            .ok_or_else(|| "No live reading available.".to_string())?;
        if let Some([lo, hi]) = cfg.trusted_range
            && (x < lo || x > hi)
        {
            return Err(format!(
                "Reading ({x:.2}) is outside the trusted range [{lo}, {hi}]."
            ));
        }
        let session = g
            .step_session
            .as_mut()
            .filter(|s| s.car == car && s.curve_name == curve_name)
            .ok_or_else(|| "No active measured-steps session.".to_string())?;
        session.x_start = Some(x);
        session.x_start_sigma = st.sd_x;
        Ok(session.clone())
    }

    /// Records one measured step from `x_start` to the current steady reading,
    /// then advances `x_start` to `x_end` for the next step.
    pub(crate) fn step_record(
        &self,
        base: &Path,
        car: &str,
        curve_name: &str,
        delta_obs: f64,
        delta_unit: &str,
        key: Option<i32>,
    ) -> Result<StepRecordResult, String> {
        if !delta_obs.is_finite() || delta_obs == 0.0 {
            return Err("Measured amount must be a non-zero finite number.".to_string());
        }
        let (cfg_opt, _) = store::read_curve(base, car, curve_name);
        let Some(cfg) = cfg_opt else {
            return Err(format!("Curve '{curve_name}' not found."));
        };
        let mut g = self.live.lock().map_err(|_| "Lock poisoned".to_string())?;
        if g.connected_car != car || g.simulated {
            return Err("Real vehicle connection required.".to_string());
        }
        let (_, st) = Self::steady_for_key(&g, key, &cfg);
        if !st.steady {
            return Err(format!(
                "Reading is not steady yet (wait {:.0} s).",
                st.remaining_s.ceil()
            ));
        }
        let x_end = st
            .median_x
            .ok_or_else(|| "No live reading available.".to_string())?;
        if let Some([lo, hi]) = cfg.trusted_range
            && (x_end < lo || x_end > hi)
        {
            return Err(format!(
                "Reading ({x_end:.2}) is outside the trusted range [{lo}, {hi}]."
            ));
        }
        let session = g
            .step_session
            .as_mut()
            .filter(|s| s.car == car && s.curve_name == curve_name)
            .ok_or_else(|| "No active measured-steps session.".to_string())?;
        let x_start = session
            .x_start
            .ok_or_else(|| "Record the starting steady reading first.".to_string())?;
        let s1 = session.x_start_sigma.unwrap_or(0.1);
        let s2 = st.sd_x.unwrap_or(0.1);
        let sigma = (s1 * s1 + s2 * s2).sqrt();
        let unit = if delta_unit.trim().is_empty() {
            cfg.capacity
                .as_ref()
                .map(|c| c.unit.clone())
                .or_else(|| cfg.rate.as_ref().map(|r| r.integrated_unit.clone()))
                .unwrap_or_else(|| cfg.output_unit.clone())
        } else {
            delta_unit.trim().to_string()
        };
        let obs = Observation::new(
            "step",
            ObservationKind::Step {
                x_start,
                x_end,
                delta_obs,
                sigma,
                x_unit: cfg.x.unit.clone(),
                delta_unit: unit,
            },
        );
        store::append_observations(base, car, curve_name, std::slice::from_ref(&obs))?;
        session.x_start = Some(x_end);
        session.x_start_sigma = st.sd_x;
        session.steps_recorded += 1;
        Ok(StepRecordResult {
            observation: obs,
            session: session.clone(),
        })
    }

    /// Ends the active guided measured-steps session.
    pub(crate) fn step_finish(&self) {
        if let Ok(mut g) = self.live.lock() {
            g.step_session = None;
        }
    }

    /// Records one direct reference point `(x, y_obs, sigma)` using the
    /// current steady reading (works even when `collect` is off).
    pub(crate) fn record_anchor(
        &self,
        base: &Path,
        car: &str,
        curve_name: &str,
        y_obs: f64,
        key: Option<i32>,
    ) -> Result<Observation, String> {
        if !y_obs.is_finite() {
            return Err("Reference value must be a finite number.".to_string());
        }
        let (cfg_opt, _) = store::read_curve(base, car, curve_name);
        let Some(cfg) = cfg_opt else {
            return Err(format!("Curve '{curve_name}' not found."));
        };
        if !cfg.collectors.reference_points {
            return Err(format!(
                "Reference points mode is not enabled on curve '{curve_name}'."
            ));
        }
        let g = self.live.lock().map_err(|_| "Lock poisoned".to_string())?;
        if g.connected_car != car {
            return Err("Connect to this vehicle to record a reference point.".to_string());
        }
        if g.simulated {
            return Err("Demo and replay connections cannot write calibration data.".to_string());
        }
        let (_, st) = Self::steady_for_key(&g, key, &cfg);
        if !st.steady {
            return Err(format!(
                "Reading is not steady yet (wait {:.0} s).",
                st.remaining_s.ceil()
            ));
        }
        let x = st
            .median_x
            .ok_or_else(|| "No live reading available.".to_string())?;
        if let Some([lo, hi]) = cfg.trusted_range
            && (x < lo || x > hi)
        {
            return Err(format!(
                "Reading ({x:.2}) is outside the trusted range [{lo}, {hi}]."
            ));
        }
        let sigma = st.sd_x.unwrap_or(0.1);
        let obs = Observation::new(
            "anc",
            ObservationKind::Anchor {
                x,
                y_obs,
                sigma,
                x_unit: cfg.x.unit.clone(),
                y_unit: cfg.output_unit.clone(),
            },
        );
        store::append_observations(base, car, curve_name, std::slice::from_ref(&obs))?;
        Ok(obs)
    }
}

#[derive(Clone, Copy)]
struct Held {
    value: f64,
    t: f64,
}

impl Held {
    fn fresh(&self, t: f64) -> Option<f64> {
        (t - self.t <= FRESH_S && self.value.is_finite()).then_some(self.value)
    }
}

struct ActiveCurveDrive {
    config: CurveConfig,
    x_key: Option<i32>,
    rate_key: Option<i32>,
    start_t: f64,
    last_t: f64,
    rate: Option<Held>,
    integrated_t: Option<f64>,
    integral: f64,
    integral_known: bool,
    samples: Vec<DriveSample>,
}

/// Multi-curve automatic driving collector owned by the worker thread.
pub(crate) struct Collector {
    dir: Option<PathBuf>,
    shared: Arc<SharedCalibration>,
    loaded_car: String,
    loaded_generation: u64,
    speed: Option<Held>,
    curves: Vec<ActiveCurveDrive>,
}

impl Default for Collector {
    fn default() -> Self {
        Self {
            dir: None,
            shared: Arc::new(SharedCalibration::default()),
            loaded_car: String::new(),
            loaded_generation: u64::MAX,
            speed: None,
            curves: Vec::new(),
        }
    }
}

impl Collector {
    pub(crate) fn shared(&self) -> Arc<SharedCalibration> {
        Arc::clone(&self.shared)
    }

    pub(crate) fn keep_in(&mut self, dir: Option<PathBuf>) {
        self.dir = dir;
    }

    /// The `calibration` folder next to `garage.json`, if known.
    pub(crate) fn folder(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    fn reload_if_needed(&mut self, car: &str, custom_pids: &[CustomPid]) {
        let generation = self.shared.generation();
        if self.loaded_car == car && self.loaded_generation == generation {
            return;
        }
        if !self.loaded_car.is_empty() {
            self.flush_drives();
        }
        self.loaded_car = car.to_string();
        self.loaded_generation = generation;
        self.curves.clear();
        let Some(base) = self.dir.as_deref() else {
            return;
        };
        if car.is_empty() {
            return;
        }
        let (summaries, _) = store::list_curves(base, car);
        for s in summaries {
            let cfg = s.config;
            if cfg.collect && cfg.collectors.integrated_rate {
                let x_key = resolve_sensor_key(&cfg.x, custom_pids);
                let rate_key = cfg
                    .rate
                    .as_ref()
                    .and_then(|r| resolve_sensor_key(&r.sensor, custom_pids));
                self.curves.push(ActiveCurveDrive {
                    config: cfg,
                    x_key,
                    rate_key,
                    start_t: 0.0,
                    last_t: 0.0,
                    rate: None,
                    integrated_t: None,
                    integral: 0.0,
                    integral_known: false,
                    samples: Vec::new(),
                });
            }
        }
    }

    /// Returns `(standard_pids, custom_keys)` required by active automatic
    /// driving calibration curves for `car`. Empty when simulated, no car is
    /// selected, or no active curve has a resolvable x sensor.
    pub(crate) fn poll_needs(
        &mut self,
        car: &str,
        simulated: bool,
        custom_pids: &[CustomPid],
    ) -> (Vec<i32>, Vec<i32>) {
        if simulated || car.is_empty() {
            if !self.curves.is_empty() {
                self.flush_drives();
                self.curves.clear();
                self.loaded_car.clear();
            }
            if !car.is_empty() {
                self.shared.set_collecting(car, simulated, &[]);
            }
            return (Vec::new(), Vec::new());
        }
        self.reload_if_needed(car, custom_pids);
        let collecting_names: Vec<String> =
            self.curves.iter().map(|c| c.config.name.clone()).collect();
        self.shared.set_collecting(car, false, &collecting_names);

        let mut pids = Vec::new();
        let mut custom = Vec::new();
        let push_sensor =
            |sensor: &SensorRef, key: Option<i32>, pids: &mut Vec<i32>, custom: &mut Vec<i32>| {
                let Some(k) = key else {
                    return;
                };
                let target = if sensor.pack.is_empty() { pids } else { custom };
                if !target.contains(&k) {
                    target.push(k);
                }
            };
        for c in &self.curves {
            if c.x_key.is_none() {
                continue;
            }
            if !pids.contains(&PID_SPEED) {
                pids.push(PID_SPEED);
            }
            push_sensor(&c.config.x, c.x_key, &mut pids, &mut custom);
            if let Some(rate) = &c.config.rate {
                push_sensor(&rate.sensor, c.rate_key, &mut pids, &mut custom);
            }
        }
        (pids, custom)
    }

    /// Feeds one live reading (with its pre-calibration `raw_value`).
    pub(crate) fn feed(
        &mut self,
        row: &LiveRow,
        raw_value: f64,
        car: &str,
        simulated: bool,
        custom_pids: &[CustomPid],
    ) {
        if !row.reason.is_empty() {
            return;
        }
        if simulated || car.is_empty() {
            if !self.curves.is_empty() {
                self.flush_drives();
                self.curves.clear();
                self.loaded_car.clear();
            }
            self.shared
                .push_live(car, simulated, row.pid, row.time, raw_value, &[]);
            return;
        }
        self.reload_if_needed(car, custom_pids);
        let collecting_names: Vec<String> =
            self.curves.iter().map(|c| c.config.name.clone()).collect();
        self.shared
            .push_live(car, false, row.pid, row.time, raw_value, &collecting_names);

        let t = row.time;
        if row.pid == PID_SPEED {
            self.speed = Some(Held {
                value: row.value,
                t,
            });
        }
        let speed = self.speed.and_then(|h| h.fresh(t)).unwrap_or(f64::NAN);

        // Flush any curve whose last sample is older than DRIVE_GAP_S.
        let base = self.dir.clone();
        for c in &mut self.curves {
            if !c.samples.is_empty() && t - c.last_t > DRIVE_GAP_S {
                if let Some(ref base_dir) = base {
                    Self::flush_one(base_dir, &self.loaded_car, c);
                } else {
                    c.samples.clear();
                }
            }
            if c.rate_key == Some(row.pid) {
                c.rate = Some(Held {
                    value: raw_value,
                    t,
                });
            }
            if c.x_key == Some(row.pid) && raw_value.is_finite() {
                if let Some(rate_cfg) = &c.config.rate
                    && let Some(t0) = c.integrated_t
                    && t > t0
                    && t - t0 <= FRESH_S
                    && let Some(r_val) = c.rate.and_then(|h| h.fresh(t))
                {
                    let delta = r_val * (t - t0) * rate_cfg.per_second_factor;
                    if delta.is_finite() {
                        c.integral += delta;
                        c.integral_known = true;
                    }
                }
                c.integrated_t = Some(t);
                if c.samples.is_empty() {
                    c.start_t = t;
                    c.integral = 0.0;
                    c.integral_known = false;
                }
                c.last_t = t;
                let integral = if c.integral_known {
                    c.integral
                } else {
                    f64::NAN
                };
                c.samples.push(DriveSample {
                    t_s: (t - c.start_t).max(0.0),
                    x: raw_value,
                    speed_kmh: speed,
                    integral,
                });
            }
        }
    }

    fn flush_one(base: &Path, car: &str, c: &mut ActiveCurveDrive) {
        if c.samples.is_empty() {
            return;
        }
        let samples = std::mem::take(&mut c.samples);
        c.integral = 0.0;
        c.integral_known = false;
        c.integrated_t = None;

        let trusted = c
            .config
            .trusted_range
            .map(|[min, max]| TrustedRange { min, max });
        let col = observe::collect(std::slice::from_ref(&samples), trusted);
        if col.snippets.is_empty() && col.settled_stops.is_empty() && !c.config.raw_capture {
            return;
        }
        let drive = store::next_drive_number(base, car, &c.config.name);
        let x_unit = c.config.x.unit.as_str();
        let int_unit = c
            .config
            .rate
            .as_ref()
            .map(|r| r.integrated_unit.as_str())
            .unwrap_or("");
        let mut to_add = Vec::new();
        for sn in &col.snippets {
            to_add.push(Observation::new(
                "drv",
                ObservationKind::DrivingSnippet {
                    drive,
                    starts_after_jump: sn.starts_after_jump,
                    gap: sn.gap,
                    duration_s: sn.duration_s,
                    n_trusted: sn.n_trusted,
                    points: sn.points.iter().map(StoredBlockPoint::from).collect(),
                    slosh: StoredSlosh::from(col.slosh),
                    tau_int: col.tau_int,
                    x_unit: x_unit.to_string(),
                    integral_unit: int_unit.to_string(),
                },
            ));
        }
        for stop in &col.settled_stops {
            to_add.push(Observation::from_settled_stop(
                drive, stop, x_unit, int_unit,
            ));
        }
        let _ = store::append_observations(base, car, &c.config.name, &to_add);
        if c.config.raw_capture {
            let _ = store::write_raw_drive(base, car, &c.config.name, drive, &samples);
        }
    }

    fn flush_drives(&mut self) {
        let Some(base) = self.dir.clone() else {
            for c in &mut self.curves {
                c.samples.clear();
            }
            return;
        };
        let car = self.loaded_car.clone();
        for c in &mut self.curves {
            Self::flush_one(&base, &car, c);
        }
    }

    /// Ends all open driving sessions and clears live state (disconnect/shutdown).
    pub(crate) fn finish(&mut self) {
        self.flush_drives();
        self.curves.clear();
        self.loaded_car.clear();
        self.speed = None;
        self.shared.clear_live();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calibration::store::{CapacityConfig, CollectorModes, RateConfig};

    fn temp_base(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("caruspex-cal-col-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn row(pid: i32, value: f64, time: f64) -> LiveRow {
        LiveRow {
            pid,
            value,
            time,
            ..LiveRow::default()
        }
    }

    fn fuel_cfg(collect: bool, raw_capture: bool) -> CurveConfig {
        CurveConfig {
            name: "fuel_level".to_string(),
            x: SensorRef {
                pack: String::new(),
                request: "012F".to_string(),
                header: String::new(),
                name: "Fuel Level".to_string(),
                unit: "%".to_string(),
            },
            rate: Some(RateConfig {
                sensor: SensorRef {
                    pack: String::new(),
                    request: "015E".to_string(),
                    header: String::new(),
                    name: "Fuel Rate".to_string(),
                    unit: "L/h".to_string(),
                },
                integrated_unit: "L".to_string(),
                direction: -1,
                per_second_factor: 1.0 / 3600.0,
            }),
            capacity: Some(CapacityConfig {
                source: "tankLitres".to_string(),
                value: None,
                unit: "L".to_string(),
                fixed: false,
            }),
            trusted_range: Some([0.0, 95.0]),
            collectors: CollectorModes {
                integrated_rate: true,
                measured_steps: true,
                reference_points: true,
            },
            output_unit: "%".to_string(),
            monotonic: "increasing".to_string(),
            collect,
            raw_capture,
            fit: false,
        }
    }

    #[test]
    fn collects_moving_and_settled_stop_and_respects_demo_isolation() {
        let base = temp_base("moving");
        let car = "van-1999";
        store::save_curve(&base, car, fuel_cfg(true, true)).unwrap();

        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));

        // Demo connection must write nothing.
        for s in 0..100 {
            let t = s as f64;
            col.feed(&row(0x0D, 60.0, t), 60.0, car, true, &[]);
            col.feed(&row(0x5E, 18.0, t), 18.0, car, true, &[]);
            col.feed(
                &row(0x2F, 80.0 - t * 0.05, t),
                80.0 - t * 0.05,
                car,
                true,
                &[],
            );
        }
        col.finish();
        assert!(
            store::read_observations(&base, car, "fuel_level")
                .0
                .is_empty()
        );

        // Real connection: 120 s moving + 40 s settled stop.
        for s in 0..160 {
            let t = s as f64;
            let spd = if s < 120 { 60.0 } else { 0.0 };
            let jitter = if s % 2 == 0 { 0.1 } else { -0.1 };
            let raw_x = 80.0 - t.min(120.0) * 0.08 + jitter;
            let interp_x = raw_x - 15.0; // simulate active INTERP curve
            col.feed(&row(0x0D, spd, t), spd, car, false, &[]);
            col.feed(&row(0x5E, 18.0, t), 18.0, car, false, &[]);
            // Pass raw_x as uncalibrated value, interp_x as displayed row.value!
            col.feed(&row(0x2F, interp_x, t), raw_x, car, false, &[]);
        }
        col.finish();

        let (obs, warns) = store::read_observations(&base, car, "fuel_level");
        assert!(warns.is_empty());
        let snippets: Vec<_> = obs
            .iter()
            .filter(|o| matches!(o.kind, ObservationKind::DrivingSnippet { .. }))
            .collect();
        let stops: Vec<_> = obs
            .iter()
            .filter(|o| matches!(o.kind, ObservationKind::SettledStop { .. }))
            .collect();
        assert_eq!(snippets.len(), 1);
        assert_eq!(stops.len(), 1);
        // Verify uncalibrated x (~80 -> ~70) was stored, NOT interp_x (~65 -> ~55).
        if let ObservationKind::DrivingSnippet { points, .. } = &snippets[0].kind {
            assert!(points[0].x > 75.0);
        }
        assert!(
            store::curve_dir(&base, car, "fuel_level")
                .join("raw/drive-0001.jsonl")
                .is_file()
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn manual_steps_and_anchors_work_when_auto_collect_is_off() {
        let base = temp_base("manual");
        let car = "van-1999";
        // collect = false!
        store::save_curve(&base, car, fuel_cfg(false, false)).unwrap();

        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        let shared = col.shared();

        // Feed 8 seconds of steady reading at 25.0%.
        for s in 0..8 {
            col.feed(&row(0x2F, 25.0, s as f64), 25.0, car, false, &[]);
        }

        // Start guided steps and lock in start.
        let sess = shared.step_start(&base, car, "fuel_level").unwrap();
        assert!(sess.x_start.is_none());
        let sess = shared
            .step_capture_start(&base, car, "fuel_level", Some(0x2F))
            .unwrap();
        assert!((sess.x_start.unwrap() - 25.0).abs() < 1e-6);

        // Add 20 L, feed 8 seconds of steady reading at 48.0%.
        for s in 10..18 {
            col.feed(&row(0x2F, 48.0, s as f64), 48.0, car, false, &[]);
        }
        let rec = shared
            .step_record(&base, car, "fuel_level", 20.0, "L", Some(0x2F))
            .unwrap();
        assert_eq!(rec.session.steps_recorded, 1);
        assert!((rec.session.x_start.unwrap() - 48.0).abs() < 1e-6);
        shared.step_finish();

        // Also record a direct reference point while collect == false.
        let anc = shared
            .record_anchor(&base, car, "fuel_level", 50.0, Some(0x2F))
            .unwrap();
        if let ObservationKind::Anchor { x, y_obs, .. } = anc.kind {
            assert!((x - 48.0).abs() < 1e-6);
            assert!((y_obs - 50.0).abs() < 1e-6);
        } else {
            panic!("expected anchor");
        }

        // Finishing the drive must NOT write any automatic driving observations.
        col.finish();
        let (obs, _) = store::read_observations(&base, car, "fuel_level");
        assert_eq!(obs.len(), 2);
        assert!(
            obs.iter()
                .any(|o| matches!(o.kind, ObservationKind::Step { .. }))
        );
        assert!(
            obs.iter()
                .any(|o| matches!(o.kind, ObservationKind::Anchor { .. }))
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Known sender curve of the demo pack `wrong-fuel-sender`: true level -> sender reading.
    fn sender_of(level_true: f64) -> f64 {
        let points = [(0.0, 0.0), (10.0, 3.0), (50.0, 75.0), (100.0, 100.0)];
        for pair in points.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if level_true >= x0 && level_true <= x1 {
                return y0 + (y1 - y0) * (level_true - x0) / (x1 - x0);
            }
        }
        points[points.len() - 1].1
    }

    #[test]
    fn collects_from_the_demo_pack_with_a_known_wrong_fuel_sender() {
        let pack = caruspex_demo::builtin("wrong-fuel-sender").expect("pack wrong-fuel-sender");
        let runtime = caruspex_demo::pack::PackRuntime::new(pack, 11, 0.0);

        // The pack's sender is wrong in the known way: half a tank reads about 75 %.
        assert!((runtime.signal("level_true", 0.0) - 90.0).abs() < 1e-9);
        assert!((sender_of(50.0) - 75.0).abs() < 1e-9);
        let t_half = 5400.0 * (90.0 - 50.0) / (90.0 - 8.0);
        assert!((runtime.signal("level_true", t_half) - 50.0).abs() < 1e-6);
        let sender_half = runtime.signal("sender", t_half);
        assert!(
            (sender_half - 75.0).abs() <= 3.0 + 1e-6,
            "sender at half tank {sender_half}"
        );
        assert!(sender_half > 65.0, "sender at half tank {sender_half}");

        let base = temp_base("demo-pack");
        let car = "demo-pack-car";
        store::save_curve(&base, car, fuel_cfg(true, false)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));

        // Feed the pack's signals once per second for the whole ramp. The samples
        // are fed as a real connection would deliver them, into a temporary store;
        // a demo connection itself still writes no calibration data.
        for s in 0..=5400 {
            let t = s as f64;
            let speed = runtime.signal("speed", t);
            let rate = runtime.signal("fuel_rate", t);
            let sender = runtime.signal("sender", t);
            col.feed(&row(0x0D, speed, t), speed, car, false, &[]);
            col.feed(&row(0x5E, rate, t), rate, car, false, &[]);
            col.feed(&row(0x2F, sender, t), sender, car, false, &[]);
        }
        col.finish();

        let (obs, warns) = store::read_observations(&base, car, "fuel_level");
        assert!(warns.is_empty(), "{warns:?}");
        let mut xs = Vec::new();
        let mut snippets = 0;
        for o in &obs {
            if let ObservationKind::DrivingSnippet { points, .. } = &o.kind {
                snippets += 1;
                xs.extend(points.iter().map(|p| p.x));
            }
        }
        assert!(
            snippets >= 1,
            "snippets {snippets}, observations {}",
            obs.len()
        );
        let hi = xs.iter().cloned().fold(f64::MIN, f64::max);
        let lo = xs.iter().cloned().fold(f64::MAX, f64::min);
        // The stored x values are the sender readings, which start near 95 %
        // (true 90 %) and pass the sender's half-tank reading of about 75 %.
        assert!(hi > 85.0, "highest stored x {hi}");
        assert!(lo < 75.0, "lowest stored x {lo}");
        assert!(
            xs.iter().any(|x| (x - 75.0).abs() < 4.0),
            "no sample near sender 75"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
