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
use std::time::{Duration, Instant};

use caruspex_analysis::curve_fit::observe::{SteadyStatus, check_steady};
use caruspex_i18n::l;
use caruspex_record::{CurveSample, CustomPid};
use serde::Serialize;

use crate::calibration::store::{self, CurveConfig, Observation, RawDriveSample, SensorRef};
use crate::rows::LiveRow;
use crate::texts::args;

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
const LIVE_HISTORY_S: f64 = 3.0 * MANUAL_STEADY_WINDOW_S;
/// No more than about five of them a second.
const MANUAL_SAMPLE_GAP_S: f64 = 0.18;
/// The analysis counts samples and expects about one a second; faster readings
/// only go into the integral.
const SAMPLE_GAP_S: f64 = 0.9;
/// About two hours. A longer drive is stored in parts, so that it neither
/// grows without end nor is lost as a whole.
const DRIVE_SAMPLES_MAX: usize = 7200;
/// So long after the tab last asked, its sensor is still read.
const WATCH_HOLDS: Duration = Duration::from_secs(5);

// What several of the manual recordings answer when they cannot go on. The
// page shows these texts as they are.

fn broken_inside() -> String {
    l(
        "Interner Fehler bei der Kalibrierung. Starte Caruspex neu.",
        "Internal error in the calibration. Restart Caruspex.",
    )
    .to_string()
}

fn simulated() -> String {
    l(
        "Demo- und Wiedergabe-Verbindungen schreiben keine Kalibrierdaten.",
        "Demo and replay connections cannot write calibration data.",
    )
    .to_string()
}

fn real_car_needed() -> String {
    l(
        "Dafür muss das echte Fahrzeug verbunden sein.",
        "Real vehicle connection required.",
    )
    .to_string()
}

fn not_steady(status: &SteadyStatus) -> String {
    args(
        l(
            "Der Wert ist noch nicht ruhig (noch %1 s warten).",
            "Reading is not steady yet (wait %1 s).",
        ),
        &[&format_args!("{:.0}", status.remaining_s.ceil())],
    )
}

fn no_reading() -> String {
    l(
        "Vom Sensor kommt gerade kein Messwert.",
        "No live reading available.",
    )
    .to_string()
}

fn no_step_session() -> String {
    l(
        "Es läuft keine Aufzeichnung gemessener Schritte.",
        "No active measured-steps session.",
    )
    .to_string()
}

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Observation>,
    pub session: StepSessionState,
}

/// The last readings of one sensor.
struct LiveSamples {
    values: VecDeque<(f64, f64)>,
    /// When the newest came: a sensor nobody reads any more has no value.
    at: Instant,
}

#[derive(Default)]
struct LiveTracker {
    connected_car: String,
    simulated: bool,
    collecting_curves: Vec<String>,
    samples: HashMap<i32, LiveSamples>,
    /// The curve the tab shows, and when it last asked.
    watched: Option<(String, Instant)>,
    step_session: Option<StepSessionState>,
}

/// State shared between the worker thread and Tauri commands.
pub(crate) struct SharedCalibration {
    config_generation: AtomicU64,
    live: Mutex<LiveTracker>,
    /// The gap limit a sensor reading is held for, in milliseconds (#681).
    fresh_ms: AtomicU64,
}

impl Default for SharedCalibration {
    fn default() -> Self {
        Self {
            config_generation: AtomicU64::new(0),
            live: Mutex::new(LiveTracker::default()),
            fresh_ms: AtomicU64::new((FRESH_S * 1000.0) as u64),
        }
    }
}

impl SharedCalibration {
    /// The gap limit a sensor reading is held for, in seconds.
    fn fresh_s(&self) -> f64 {
        self.fresh_ms.load(Ordering::Relaxed) as f64 / 1000.0
    }
}

fn steady_scatter_limit(cfg: &CurveConfig) -> f64 {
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

    /// Records a live pre-calibration sample from the worker loop.
    fn push_live(&self, key: i32, t_s: f64, raw_value: f64) {
        if !t_s.is_finite() || !raw_value.is_finite() {
            return;
        }
        let Ok(mut g) = self.live.lock() else {
            return;
        };
        let at = Instant::now();
        let sensor = g.samples.entry(key).or_insert_with(|| LiveSamples {
            values: VecDeque::new(),
            at,
        });
        sensor.at = at;
        let buf = &mut sensor.values;
        if buf
            .back()
            .is_some_and(|&(t, _)| t_s >= t && t_s - t < MANUAL_SAMPLE_GAP_S)
        {
            return;
        }
        buf.push_back((t_s, raw_value));
        while buf
            .front()
            .is_some_and(|&(t0, _)| t_s < t0 || t_s - t0 > LIVE_HISTORY_S)
        {
            buf.pop_front();
        }
    }

    /// The tab shows this curve, so its sensor is read. True when the worker
    /// has to hear of it.
    pub(crate) fn watch(&self, car: &str, curve_name: &str) -> bool {
        let Ok(mut g) = self.live.lock() else {
            return false;
        };
        if car.is_empty() || g.connected_car != car || g.simulated {
            return false;
        }
        let known = g
            .watched
            .as_ref()
            .is_some_and(|(name, at)| name == curve_name && at.elapsed() < WATCH_HOLDS);
        g.watched = Some((curve_name.to_string(), Instant::now()));
        !known
    }

    fn watched(&self) -> Option<String> {
        let g = self.live.lock().ok()?;
        let (name, at) = g.watched.as_ref()?;
        (at.elapsed() < WATCH_HOLDS).then(|| name.clone())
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
        g.watched = None;
    }

    fn steady_for_key(
        tracker: &LiveTracker,
        g_fresh: f64,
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
        let Some(sensor) = tracker
            .samples
            .get(&k)
            .filter(|s| s.at.elapsed().as_secs_f64() <= g_fresh)
        else {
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
        let current = sensor.values.back().map(|&(_, x)| x);
        let slice: Vec<(f64, f64)> = sensor.values.iter().copied().collect();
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
            Self::steady_for_key(&g, self.fresh_s(), key, &cfg)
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
            return Err(store::no_curve(curve_name));
        };
        if !cfg.collectors.measured_steps {
            return Err(args(
                l(
                    "Für die Kurve \"%1\" sind gemessene Schritte nicht eingeschaltet.",
                    "Measured steps mode is not enabled on curve '%1'.",
                ),
                &[&curve_name],
            ));
        }
        let mut g = self.live.lock().map_err(|_| broken_inside())?;
        if g.connected_car != car {
            return Err(l(
                "Verbinde dich mit diesem Fahrzeug, um gemessene Schritte aufzuzeichnen.",
                "Connect to this vehicle to record measured steps.",
            )
            .to_string());
        }
        if g.simulated {
            return Err(simulated());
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
            return Err(store::no_curve(curve_name));
        };
        let mut g = self.live.lock().map_err(|_| broken_inside())?;
        if g.connected_car != car || g.simulated {
            return Err(real_car_needed());
        }
        let (_, st) = Self::steady_for_key(&g, self.fresh_s(), key, &cfg);
        if !st.steady {
            return Err(not_steady(&st));
        }
        let x = st.median_x.ok_or_else(no_reading)?;
        let session = g
            .step_session
            .as_mut()
            .filter(|s| s.car == car && s.curve_name == curve_name)
            .ok_or_else(no_step_session)?;
        session.x_start = Some(x);
        session.x_start_sigma = st.sd_x;
        Ok(session.clone())
    }

    /// Records one measured step from `x_start` to the current steady reading
    /// as a relative record with default error data (and an optional absolute
    /// anchor when `full_y_obs` is given), then advances `x_start` to `x_end`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_record(
        &self,
        base: &Path,
        car: &str,
        curve_name: &str,
        delta_obs: f64,
        delta_unit: &str,
        full_y_obs: Option<f64>,
        key: Option<i32>,
    ) -> Result<StepRecordResult, String> {
        if !delta_obs.is_finite() || delta_obs == 0.0 {
            return Err(l(
                "Die zugegebene Menge muss eine Zahl ungleich 0 sein.",
                "Measured amount must be a non-zero finite number.",
            )
            .to_string());
        }
        if let Some(y) = full_y_obs
            && !y.is_finite()
        {
            return Err(l(
                "Der wahre Wert muss eine Zahl sein.",
                "Reference value must be a finite number.",
            )
            .to_string());
        }
        let (cfg_opt, _) = store::read_curve(base, car, curve_name);
        let Some(cfg) = cfg_opt else {
            return Err(store::no_curve(curve_name));
        };
        let mut g = self.live.lock().map_err(|_| broken_inside())?;
        if g.connected_car != car || g.simulated {
            return Err(real_car_needed());
        }
        let (_, st) = Self::steady_for_key(&g, self.fresh_s(), key, &cfg);
        if !st.steady {
            return Err(not_steady(&st));
        }
        let x_end = st.median_x.ok_or_else(no_reading)?;
        let session = g
            .step_session
            .as_mut()
            .filter(|s| s.car == car && s.curve_name == curve_name)
            .ok_or_else(no_step_session)?;
        let x_start = session.x_start.ok_or_else(|| {
            l(
                "Übernimm zuerst den Startwert.",
                "Record the starting steady reading first.",
            )
            .to_string()
        })?;
        let unit = if delta_unit.trim().is_empty() {
            cfg.capacity
                .as_ref()
                .map(|c| c.unit.clone())
                .or_else(|| cfg.rate.as_ref().map(|r| r.integrated_unit.clone()))
                .unwrap_or_else(|| cfg.output_unit.clone())
        } else {
            delta_unit.trim().to_string()
        };
        let obs = Observation::relative(x_start, x_end, delta_obs, None, &cfg.x.unit, &unit);
        let anchor = full_y_obs
            .map(|y_obs| Observation::absolute(x_end, y_obs, None, &cfg.x.unit, &cfg.output_unit));
        let mut to_add = vec![obs.clone()];
        if let Some(anc) = &anchor {
            to_add.push(anc.clone());
        }
        store::append_observations(base, car, curve_name, &to_add)?;
        session.x_start = Some(x_end);
        session.x_start_sigma = st.sd_x;
        session.steps_recorded += 1;
        Ok(StepRecordResult {
            observation: obs,
            anchor,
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
            return Err(l(
                "Der wahre Wert muss eine Zahl sein.",
                "Reference value must be a finite number.",
            )
            .to_string());
        }
        let (cfg_opt, _) = store::read_curve(base, car, curve_name);
        let Some(cfg) = cfg_opt else {
            return Err(store::no_curve(curve_name));
        };
        if !cfg.collectors.reference_points {
            return Err(args(
                l(
                    "Für die Kurve \"%1\" sind Referenzpunkte nicht eingeschaltet.",
                    "Reference points mode is not enabled on curve '%1'.",
                ),
                &[&curve_name],
            ));
        }
        let g = self.live.lock().map_err(|_| broken_inside())?;
        if g.connected_car != car {
            return Err(l(
                "Verbinde dich mit diesem Fahrzeug, um einen Referenzpunkt aufzuzeichnen.",
                "Connect to this vehicle to record a reference point.",
            )
            .to_string());
        }
        if g.simulated {
            return Err(simulated());
        }
        let (_, st) = Self::steady_for_key(&g, self.fresh_s(), key, &cfg);
        if !st.steady {
            return Err(not_steady(&st));
        }
        let x = st.median_x.ok_or_else(no_reading)?;
        let obs = Observation::absolute(x, y_obs, st.sd_x, &cfg.x.unit, &cfg.output_unit);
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
    fn fresh(&self, t: f64, fresh_s: f64) -> Option<f64> {
        (t - self.t <= fresh_s && self.value.is_finite()).then_some(self.value)
    }
}

struct ActiveCurveDrive {
    config: CurveConfig,
    x_key: Option<i32>,
    rate_key: Option<i32>,
    start_t: f64,
    prev_t: Option<f64>,
    prev_x: Option<f64>,
    prev_speed: Option<f64>,
    rate: Option<Held>,
    integrated_t: Option<f64>,
    window_integral: f64,
    window_integral_known: bool,
    samples: Vec<RawDriveSample>,
}

/// Multi-curve automatic driving collector owned by the worker thread.
pub(crate) struct Collector {
    dir: Option<PathBuf>,
    shared: Arc<SharedCalibration>,
    loaded_car: String,
    loaded_generation: u64,
    loaded_simulated: bool,
    speed: Option<Held>,
    /// The curves that collect while driving.
    curves: Vec<ActiveCurveDrive>,
    /// Name, sensor and key of every curve of the car.
    sensors: Vec<(String, SensorRef, i32)>,
    /// The tab shows a curve, and its sensor is polled for that.
    watching: bool,
}

impl Default for Collector {
    fn default() -> Self {
        Self {
            dir: None,
            shared: Arc::new(SharedCalibration::default()),
            loaded_car: String::new(),
            loaded_generation: u64::MAX,
            loaded_simulated: false,
            speed: None,
            curves: Vec::new(),
            sensors: Vec::new(),
            watching: false,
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

    fn reload_if_needed(&mut self, car: &str, simulated: bool, custom_pids: &[CustomPid]) {
        let generation = self.shared.generation();
        if self.loaded_car == car
            && self.loaded_generation == generation
            && self.loaded_simulated == simulated
        {
            return;
        }
        if !self.loaded_car.is_empty() {
            self.flush_drives();
        }
        self.loaded_car = car.to_string();
        self.loaded_generation = generation;
        self.loaded_simulated = simulated;
        self.curves.clear();
        self.sensors.clear();
        let Some(base) = self.dir.as_deref() else {
            return;
        };
        if car.is_empty() {
            return;
        }
        let (summaries, _) = store::list_curves(base, car);
        for s in summaries {
            let cfg = s.config;
            let x_key = resolve_sensor_key(&cfg.x, custom_pids);
            if let Some(key) = x_key {
                self.sensors.push((cfg.name.clone(), cfg.x.clone(), key));
            }
            if !simulated && cfg.collect && cfg.collectors.integrated_rate {
                let rate_key = cfg
                    .rate
                    .as_ref()
                    .and_then(|r| resolve_sensor_key(&r.sensor, custom_pids));
                self.curves.push(ActiveCurveDrive {
                    config: cfg,
                    x_key,
                    rate_key,
                    start_t: 0.0,
                    prev_t: None,
                    prev_x: None,
                    prev_speed: None,
                    rate: None,
                    integrated_t: None,
                    window_integral: 0.0,
                    window_integral_known: false,
                    samples: Vec::new(),
                });
            }
        }
    }

    /// Whether a curve collects while driving.
    #[cfg(any(target_os = "android", test))]
    pub(crate) fn collecting(&self) -> bool {
        !self.curves.is_empty()
    }

    /// The tab was closed, and what was read only for it can end.
    pub(crate) fn watch_over(&self) -> bool {
        self.watching && self.shared.watched().is_none()
    }

    /// Whether readings of this car are worth looking at: without a curve
    /// nothing of this costs anything.
    pub(crate) fn follows(&self, car: &str) -> bool {
        !self.sensors.is_empty() && self.loaded_car == car
    }

    /// Whether a curve of the car uses this value.
    pub(crate) fn uses(&self, key: i32) -> bool {
        self.sensors.iter().any(|(_, _, k)| *k == key)
            || (!self.curves.is_empty()
                && (key == PID_SPEED || self.curves.iter().any(|c| c.rate_key == Some(key))))
    }

    /// Sets the gap limit readings are held for, in seconds (#681).
    pub(crate) fn set_gap_limit(&mut self, secs: f64) {
        if secs.is_finite() && secs > 0.0 {
            self.shared
                .fresh_ms
                .store((secs * 1000.0).round() as u64, Ordering::Relaxed);
        }
    }

    /// The gap limit readings are held for, in seconds.
    pub(crate) fn gap_limit(&self) -> f64 {
        self.shared.fresh_s()
    }

    /// Returns `(standard_pids, custom_keys)` required by active automatic
    /// driving calibration curves for `car`, and by the curve the tab shows.
    /// Empty when simulated or when no car is selected.
    pub(crate) fn poll_needs(
        &mut self,
        car: &str,
        simulated: bool,
        custom_pids: &[CustomPid],
    ) -> (Vec<i32>, Vec<i32>) {
        self.watching = false;
        self.reload_if_needed(car, simulated, custom_pids);
        if car.is_empty() {
            return (Vec::new(), Vec::new());
        }
        let collecting_names: Vec<String> =
            self.curves.iter().map(|c| c.config.name.clone()).collect();
        self.shared
            .set_collecting(car, simulated, &collecting_names);
        if simulated {
            return (Vec::new(), Vec::new());
        }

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
        if let Some(name) = self.shared.watched()
            && let Some((_, sensor, key)) = self.sensors.iter().find(|(n, _, _)| *n == name)
        {
            self.watching = true;
            push_sensor(sensor, Some(*key), &mut pids, &mut custom);
        }
        (pids, custom)
    }

    /// What the worker does with a reading, for the tests in one call.
    #[cfg(test)]
    pub(crate) fn feed(
        &mut self,
        row: &LiveRow,
        raw_value: f64,
        car: &str,
        simulated: bool,
        custom_pids: &[CustomPid],
    ) {
        let _ = self.poll_needs(car, simulated, custom_pids);
        self.take(row, raw_value);
    }

    /// Takes one tick of live readings together with the curve hook inputs
    /// evaluated during that tick.
    pub(crate) fn take_tick(
        &mut self,
        rows: &[LiveRow],
        extra_rows: &[LiveRow],
        curve_samples: &[CurveSample],
        t: f64,
    ) {
        let all_rows = rows.iter().chain(extra_rows.iter());
        // First pass: update speed and rate from rows.
        for row in all_rows.clone() {
            if !row.reason.is_empty() {
                continue;
            }
            if row.pid == PID_SPEED {
                self.speed = Some(Held {
                    value: row.value,
                    t: row.time,
                });
            }
            for c in &mut self.curves {
                if c.rate_key == Some(row.pid) {
                    c.rate = Some(Held {
                        value: row.value,
                        t: row.time,
                    });
                }
            }
        }
        let gap_limit = self.gap_limit();
        let speed = self.speed.and_then(|h| h.fresh(t, gap_limit));
        let mut hooked_keys: Vec<i32> = Vec::new();
        let mut hooked_curves = vec![false; self.curves.len()];
        let base = self.dir.clone();
        let car = self.loaded_car.clone();
        // Second pass: feed x from curve hooks (named curves first, then inline).
        for sample in curve_samples {
            if !sample.x.is_finite() {
                continue;
            }
            if !sample.name.is_empty() {
                for (name, _, key) in &self.sensors {
                    if name == &sample.name {
                        self.shared.push_live(*key, t, sample.x);
                        if !hooked_keys.contains(key) {
                            hooked_keys.push(*key);
                        }
                    }
                }
                for (idx, c) in self.curves.iter_mut().enumerate() {
                    if c.config.name == sample.name && !hooked_curves[idx] {
                        Self::feed_drive_x(base.as_deref(), &car, c, t, sample.x, speed, gap_limit);
                        hooked_curves[idx] = true;
                    }
                }
            } else {
                for (_, _, key) in &self.sensors {
                    if *key == sample.owner || *key == sample.pid_key {
                        self.shared.push_live(*key, t, sample.x);
                        if !hooked_keys.contains(key) {
                            hooked_keys.push(*key);
                        }
                    }
                }
                for (idx, c) in self.curves.iter_mut().enumerate() {
                    if !hooked_curves[idx]
                        && (c.x_key == Some(sample.owner) || c.x_key == Some(sample.pid_key))
                    {
                        Self::feed_drive_x(base.as_deref(), &car, c, t, sample.x, speed, gap_limit);
                        hooked_curves[idx] = true;
                    }
                }
            }
        }
        // Third pass: for sensors/curves without a curve hook on this tick,
        // fall back to row.value.
        for row in all_rows {
            if !row.reason.is_empty() || !self.uses(row.pid) {
                continue;
            }
            if !hooked_keys.contains(&row.pid)
                && self.sensors.iter().any(|(_, _, key)| *key == row.pid)
            {
                self.shared.push_live(row.pid, row.time, row.value);
            }
            let row_speed = self.speed.and_then(|h| h.fresh(row.time, gap_limit));
            for (idx, c) in self.curves.iter_mut().enumerate() {
                if !hooked_curves[idx] && c.x_key == Some(row.pid) && row.value.is_finite() {
                    Self::feed_drive_x(
                        base.as_deref(),
                        &car,
                        c,
                        row.time,
                        row.value,
                        row_speed,
                        gap_limit,
                    );
                    hooked_curves[idx] = true;
                }
            }
        }
    }

    /// Takes one live reading (with its pre-calibration `raw_value`) of the
    /// car [`Self::poll_needs`] was last called for.
    #[cfg(test)]
    pub(crate) fn take(&mut self, row: &LiveRow, raw_value: f64) {
        if !row.reason.is_empty() {
            return;
        }
        if self.sensors.iter().any(|(_, _, key)| *key == row.pid) {
            self.shared.push_live(row.pid, row.time, raw_value);
        }
        let t = row.time;
        if row.pid == PID_SPEED {
            self.speed = Some(Held {
                value: row.value,
                t,
            });
        }
        let gap_limit = self.gap_limit();
        let speed = self.speed.and_then(|h| h.fresh(t, gap_limit));
        let base = self.dir.clone();
        let car = self.loaded_car.clone();
        for c in &mut self.curves {
            if c.rate_key == Some(row.pid) {
                c.rate = Some(Held {
                    value: raw_value,
                    t,
                });
            }
            if c.x_key == Some(row.pid) && raw_value.is_finite() {
                Self::feed_drive_x(base.as_deref(), &car, c, t, raw_value, speed, gap_limit);
            }
        }
    }

    fn feed_drive_x(
        base: Option<&Path>,
        car: &str,
        c: &mut ActiveCurveDrive,
        t: f64,
        x: f64,
        speed: Option<f64>,
        gap_limit: f64,
    ) {
        if !x.is_finite() {
            return;
        }
        let gap_ended = c.prev_t.is_some_and(|last| t - last > DRIVE_GAP_S);
        // What flowed during a pause is unknown: the part before it
        // ends here, or its amount would be too small.
        let paused = c.integrated_t.is_some_and(|t0| t - t0 > gap_limit)
            || (c.window_integral_known && c.rate.and_then(|h| h.fresh(t, gap_limit)).is_none());
        if gap_ended || (paused && c.config.rate.is_some()) || c.samples.len() >= DRIVE_SAMPLES_MAX
        {
            match base {
                Some(dir) => Self::flush_one(dir, car, c),
                None => Self::reset_drive(c),
            }
        }
        if let Some(rate_cfg) = &c.config.rate
            && let Some(t0) = c.integrated_t
            && t > t0
            && t - t0 <= gap_limit
            && let Some(r_val) = c.rate.and_then(|h| h.fresh(t, gap_limit))
        {
            let delta =
                r_val * (t - t0) * rate_cfg.per_second_factor * f64::from(rate_cfg.direction);
            if delta.is_finite() {
                c.window_integral += delta;
                c.window_integral_known = true;
            }
        }
        c.integrated_t = Some(t);
        let (Some(prev_t), Some(prev_x)) = (c.prev_t, c.prev_x) else {
            c.start_t = t;
            c.prev_t = Some(t);
            c.prev_x = Some(x);
            c.prev_speed = speed;
            c.window_integral = 0.0;
            c.window_integral_known = false;
            return;
        };
        let dt = t - prev_t;
        if dt >= SAMPLE_GAP_S {
            let a_mps2 = match (c.prev_speed, speed) {
                (Some(v0), Some(v1)) if dt > 0.0 => Some(((v1 - v0) / 3.6) / dt),
                _ => None,
            };
            c.samples.push(RawDriveSample {
                start_ts: (prev_t - c.start_t).max(0.0),
                end_ts: (t - c.start_t).max(0.0),
                x_start: prev_x,
                x_end: x,
                delta_indirect: c.window_integral_known.then_some(c.window_integral),
                speed_kmh: speed,
                a_mps2,
            });
            c.prev_t = Some(t);
            c.prev_x = Some(x);
            c.prev_speed = speed;
            c.window_integral = 0.0;
            c.window_integral_known = false;
        }
    }

    fn reset_drive(c: &mut ActiveCurveDrive) {
        c.samples.clear();
        c.prev_t = None;
        c.prev_x = None;
        c.prev_speed = None;
        c.integrated_t = None;
        c.window_integral = 0.0;
        c.window_integral_known = false;
    }

    fn flush_one(base: &Path, car: &str, c: &mut ActiveCurveDrive) {
        let samples = std::mem::take(&mut c.samples);
        Self::reset_drive(c);
        if samples.is_empty() || !store::has_curve(base, car, &c.config.name) {
            return;
        }
        let drive = store::next_drive_number(base, car, &c.config.name);
        let _ = store::write_raw_drive(base, car, &c.config.name, drive, &samples);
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
        self.sensors.clear();
        self.watching = false;
        self.loaded_car.clear();
        self.speed = None;
        self.shared.clear_live();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calibration::store::{CapacityConfig, CollectorModes, ObservationKind, RateConfig};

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
            collectors: CollectorModes {
                integrated_rate: true,
                measured_steps: true,
                reference_points: true,
            },
            output_unit: "%".to_string(),
            monotonic: "increasing".to_string(),
            collect,
            raw_capture,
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

        // integrated_rate writes raw sample windows to raw/drive-0001.jsonl
        // and does not build relative records in observations.jsonl.
        let (obs, warns) = store::read_observations(&base, car, "fuel_level");
        assert!(warns.is_empty());
        assert!(obs.is_empty());
        let raw_drives = store::read_raw_drives(&base, car, "fuel_level");
        assert_eq!(raw_drives.len(), 1);
        let (drive_no, samples) = &raw_drives[0];
        assert_eq!(*drive_no, 1);
        assert!(samples.len() >= 100, "got {} samples", samples.len());
        // Verify pre-curve x (~80 -> ~70) was stored, NOT interp_x (~65 -> ~55).
        assert!(samples[0].x_start > 75.0);
        assert!(samples[0].delta_indirect.unwrap() < 0.0);
        assert_eq!(samples[0].speed_kmh, Some(60.0));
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
            .step_record(&base, car, "fuel_level", 20.0, "L", None, Some(0x2F))
            .unwrap();
        assert_eq!(rec.session.steps_recorded, 1);
        assert!((rec.session.x_start.unwrap() - 48.0).abs() < 1e-6);
        assert!(rec.anchor.is_none());
        // A step marked full also writes one absolute anchor record.
        for s in 20..28 {
            col.feed(&row(0x2F, 95.0, s as f64), 95.0, car, false, &[]);
        }
        let full_rec = shared
            .step_record(&base, car, "fuel_level", 30.0, "L", Some(100.0), Some(0x2F))
            .unwrap();
        assert!(matches!(
            full_rec.anchor.as_ref().map(|a| &a.kind),
            Some(ObservationKind::Absolute { y_obs, .. }) if (*y_obs - 100.0).abs() < 1e-6
        ));
        shared.step_finish();

        // Also record a direct reference point while collect == false.
        let anc = shared
            .record_anchor(&base, car, "fuel_level", 50.0, Some(0x2F))
            .unwrap();
        if let ObservationKind::Absolute { x, y_obs, .. } = anc.kind {
            assert!((x - 95.0).abs() < 1e-6);
            assert!((y_obs - 50.0).abs() < 1e-6);
        } else {
            panic!("expected absolute anchor");
        }

        // Finishing the drive must NOT write any automatic driving data.
        col.finish();
        let (obs, _) = store::read_observations(&base, car, "fuel_level");
        assert_eq!(obs.len(), 4);
        assert_eq!(
            obs.iter()
                .filter(|o| matches!(o.kind, ObservationKind::Relative { .. }))
                .count(),
            2
        );
        assert_eq!(
            obs.iter()
                .filter(|o| matches!(o.kind, ObservationKind::Absolute { .. }))
                .count(),
            2
        );
        assert!(store::read_raw_drives(&base, car, "fuel_level").is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn refusals_come_in_the_language_of_the_interface() {
        use caruspex_i18n::{Language, languages, with_language};

        let base = temp_base("language");
        store::save_curve(&base, "van", fuel_cfg(false, false)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        let shared = col.shared();
        let start = |curve: &str| shared.step_start(&base, "van", curve).unwrap_err();
        let anchor = || {
            shared
                .record_anchor(&base, "van", "fuel_level", 50.0, Some(0x2F))
                .unwrap_err()
        };

        with_language(Language::French, || {
            assert_eq!(start("boost"), "La courbe \"boost\" n'existe pas.");
            assert_eq!(
                start("fuel_level"),
                "Connectez-vous à ce véhicule pour enregistrer des étapes mesurées."
            );
        });
        // No language is left with the English text.
        let english = with_language(Language::English, || start("fuel_level"));
        assert_eq!(english, "Connect to this vehicle to record measured steps.");
        for info in languages()
            .iter()
            .filter(|i| i.complete && i.id != Language::English)
        {
            let text = with_language(info.id, || start("fuel_level"));
            assert_ne!(text, english, "{}", info.code);
        }

        // Connected, one reading: the seconds stand in the sentence.
        col.feed(&row(0x2F, 25.0, 0.0), 25.0, "van", false, &[]);
        with_language(Language::French, || {
            assert_eq!(
                anchor(),
                "La valeur n'est pas encore stable (attendez encore 5 s)."
            );
        });
        // Once steady, readings are accepted without any trusted-range refusal.
        for s in 1..30 {
            col.feed(&row(0x2F, 97.0, f64::from(s)), 97.0, "van", false, &[]);
        }
        assert!(
            shared
                .record_anchor(&base, "van", "fuel_level", 100.0, Some(0x2F))
                .is_ok()
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A drive at 60 km/h with `per_second` readings a second.
    fn drive(col: &mut Collector, car: &str, from: f64, to: f64, per_second: u32) {
        let steps = ((to - from) * f64::from(per_second)) as usize;
        for i in 0..steps {
            let t = from + i as f64 / f64::from(per_second);
            let x = 80.0 - t * 0.02 + if i.is_multiple_of(2) { 0.1 } else { -0.1 };
            col.feed(&row(0x0D, 60.0, t), 60.0, car, false, &[]);
            col.feed(&row(0x5E, 18.0, t), 18.0, car, false, &[]);
            col.feed(&row(0x2F, x, t), x, car, false, &[]);
        }
    }

    fn raw_drive_totals(base: &Path, car: &str) -> Vec<(u64, f64, usize)> {
        store::read_raw_drives(base, car, "fuel_level")
            .into_iter()
            .map(|(drive, samples)| {
                let total: f64 = samples.iter().filter_map(|s| s.delta_indirect).sum();
                (drive, total, samples.len())
            })
            .collect()
    }

    #[test]
    fn a_pause_ends_the_part_before_it() {
        let base = temp_base("pause");
        store::save_curve(&base, "van", fuel_cfg(true, false)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        drive(&mut col, "van", 0.0, 200.0, 1);
        // Two minutes of something else, a scan for example.
        drive(&mut col, "van", 320.0, 520.0, 1);
        col.finish();
        let found = raw_drive_totals(&base, "van");
        assert_eq!(found.len(), 2, "{found:?}");
        assert_ne!(found[0].0, found[1].0);
        for (_, litres, _) in found {
            // 18 l/h for ~200 s with direction -1 -> about -1.0 L.
            assert!((-1.05..=-0.90).contains(&litres), "{litres}");
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fast_readings_are_kept_once_a_second_and_all_count() {
        let base = temp_base("fast");
        store::save_curve(&base, "van", fuel_cfg(true, false)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        drive(&mut col, "van", 0.0, 200.0, 20);
        assert!(col.curves[0].samples.len() <= 225);
        col.finish();
        let found = raw_drive_totals(&base, "van");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].2 <= 225);
        assert!((-1.05..=-0.95).contains(&found[0].1), "{found:?}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_deleted_curve_does_not_come_back() {
        let base = temp_base("deleted");
        store::save_curve(&base, "van", fuel_cfg(true, true)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        drive(&mut col, "van", 0.0, 200.0, 1);
        store::delete_curve(&base, "van", "fuel_level").unwrap();
        col.shared().bump_config();
        let _ = col.poll_needs("van", false, &[]);
        assert!(!store::curve_dir(&base, "van", "fuel_level").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_curve_on_the_screen_is_read_with_collecting_off() {
        let base = temp_base("watch");
        store::save_curve(&base, "van", fuel_cfg(false, false)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        let shared = col.shared();
        assert_eq!(col.poll_needs("van", false, &[]), (vec![], vec![]));
        assert!(!shared.watch("other", "fuel_level"));
        assert!(shared.watch("van", "fuel_level"));
        assert!(!shared.watch("van", "fuel_level"), "the worker knows it");
        // Only the sensor, no speed and no rate, and that is no collecting.
        assert_eq!(col.poll_needs("van", false, &[]), (vec![0x2F], vec![]));
        assert!(!col.collecting() && !col.watch_over());
        shared.live.lock().unwrap().watched = None;
        assert!(col.watch_over());
        assert_eq!(col.poll_needs("van", false, &[]), (vec![], vec![]));
        assert!(!col.watch_over());
        // The demo car is not read for it.
        let _ = col.poll_needs("van", true, &[]);
        assert!(!shared.watch("van", "fuel_level"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn an_old_reading_is_no_current_one() {
        let base = temp_base("old");
        store::save_curve(&base, "van", fuel_cfg(false, false)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        for s in 0..8 {
            col.feed(&row(0x2F, 25.0, s as f64), 25.0, "van", false, &[]);
        }
        let shared = col.shared();
        assert!(
            shared
                .live_status(&base, "van", "fuel_level", Some(0x2F))
                .steady
        );
        let Some(past) = Instant::now().checked_sub(Duration::from_secs(6)) else {
            return;
        };
        shared
            .live
            .lock()
            .unwrap()
            .samples
            .get_mut(&0x2F)
            .unwrap()
            .at = past;
        let status = shared.live_status(&base, "van", "fuel_level", Some(0x2F));
        assert!(!status.steady && status.current_x.is_none(), "{status:?}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_car_without_a_curve_is_not_followed() {
        let base = temp_base("none");
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        let _ = col.poll_needs("van", false, &[]);
        assert!(!col.follows("van") && !col.uses(0x0D));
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

        let raw_drives = store::read_raw_drives(&base, car, "fuel_level");
        assert!(!raw_drives.is_empty(), "expected raw drive samples");
        let mut xs = Vec::new();
        for (_, samples) in &raw_drives {
            for s in samples {
                xs.push(s.x_start);
                xs.push(s.x_end);
            }
        }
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
