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

use caruspex_analysis::curve_fit::observe::{
    self, DriveSample, SteadyStatus, TrustedRange, check_steady,
};
use caruspex_i18n::l;
use caruspex_record::CustomPid;
use serde::Serialize;

use crate::calibration::store::{
    self, CurveConfig, Observation, ObservationKind, RecordStats, SensorRef,
};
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

/// The fuel sender points of the Garage, in the value before the curve:
/// `reliable_from` (fuel_reliable_from_percent:012F) and `stops_at`
/// (fuel_gauge_stops_at_percent:012F). A point that is not known is None
/// and bounds nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FuelSenderPoints {
    pub reliable_from: Option<f64>,
    pub stops_at: Option<f64>,
}

impl FuelSenderPoints {
    /// Whether the sensor reading `x` is outside the points that are known.
    fn excludes(&self, x: f64) -> bool {
        self.reliable_from.is_some_and(|lo| x < lo) || self.stops_at.is_some_and(|hi| x > hi)
    }

    fn refusal(&self, x: f64) -> String {
        let bound = |v: Option<f64>| v.map_or_else(|| "?".to_string(), |v| v.to_string());
        args(
            l(
                "Der Wert (%1) liegt außerhalb des Vertrauensbereichs [%2, %3].",
                "Reading (%1) is outside the trusted range [%2, %3].",
            ),
            &[
                &format_args!("{x:.2}"),
                &bound(self.reliable_from),
                &bound(self.stops_at),
            ],
        )
    }
}

/// Whether a curve is the curve of the fuel level of the only tank, whose
/// sender points the Garage holds.
fn is_fuel_curve(name: &str, sensor: &SensorRef) -> bool {
    name.trim() == "fuel_level"
        || (sensor.pack.is_empty()
            && matches!(
                sensor.request.trim().to_ascii_uppercase().as_str(),
                "012F" | "2F"
            ))
}

/// The input x the curve hook noted for the curve `name` of the sensor
/// `key`: by the table name for a named curve, by the sensor or the chain
/// of [012F] for an inline curve.
fn noted_x(samples: &[caruspex_record::CurveSample], name: &str, key: Option<i32>) -> Option<f64> {
    samples
        .iter()
        .rev()
        .find(|s| {
            s.x.is_finite()
                && if s.name.is_empty() {
                    key.is_some_and(|k| s.pid_key == k || s.owner == k)
                } else {
                    s.name == name
                }
        })
        .map(|s| s.x)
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
    /// The fuel sender points of the connected car, from the Garage.
    fuel_points: FuelSenderPoints,
}

/// State shared between the worker thread and Tauri commands.
#[derive(Default)]
pub(crate) struct SharedCalibration {
    config_generation: AtomicU64,
    live: Mutex<LiveTracker>,
}

fn steady_scatter_limit(cfg: &CurveConfig) -> f64 {
    match cfg.x.unit.trim() {
        "%" => 1.0,
        "V" => 0.05,
        _ => 0.5,
    }
}

impl SharedCalibration {
    /// The fuel sender points of the car, as the Garage holds them.
    pub(crate) fn set_fuel_points(&self, points: FuelSenderPoints) {
        if let Ok(mut g) = self.live.lock() {
            g.fuel_points = points;
        }
    }

    fn fuel_points(&self) -> FuelSenderPoints {
        self.live.lock().map(|g| g.fuel_points).unwrap_or_default()
    }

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
            .filter(|s| s.at.elapsed().as_secs_f64() <= FRESH_S)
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
        let (_, st) = Self::steady_for_key(&g, key, &cfg);
        if !st.steady {
            return Err(not_steady(&st));
        }
        let x = st.median_x.ok_or_else(no_reading)?;
        let points = g.fuel_points;
        if is_fuel_curve(&cfg.name, &cfg.x) && points.excludes(x) {
            return Err(points.refusal(x));
        }
        let session = g
            .step_session
            .as_mut()
            .filter(|s| s.car == car && s.curve_name == curve_name)
            .ok_or_else(no_step_session)?;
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
            return Err(l(
                "Die zugegebene Menge muss eine Zahl ungleich 0 sein.",
                "Measured amount must be a non-zero finite number.",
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
        let (_, st) = Self::steady_for_key(&g, key, &cfg);
        if !st.steady {
            return Err(not_steady(&st));
        }
        let x_end = st.median_x.ok_or_else(no_reading)?;
        let points = g.fuel_points;
        if is_fuel_curve(&cfg.name, &cfg.x) && points.excludes(x_end) {
            return Err(points.refusal(x_end));
        }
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
        // An uncertainty that was not measured is left out, not guessed.
        let measured = |v: Option<f64>| v.filter(|v| v.is_finite() && *v > 0.0);
        let s1 = measured(session.x_start_sigma);
        let s2 = measured(st.sd_x);
        let sigma = match (s1, s2) {
            (Some(a), Some(b)) => Some((a * a + b * b).sqrt()),
            _ => None,
        };
        let unit = if delta_unit.trim().is_empty() {
            cfg.capacity
                .as_ref()
                .map(|c| c.unit.clone())
                .or_else(|| cfg.rate.as_ref().map(|r| r.integrated_unit.clone()))
                .unwrap_or_else(|| cfg.output_unit.clone())
        } else {
            delta_unit.trim().to_string()
        };
        if !(x_start.is_finite() && x_end.is_finite()) {
            return Err(no_reading());
        }
        let obs = Observation::new(
            "step",
            ObservationKind::Relative {
                x_start,
                x_end,
                delta_obs,
                delta_unit: Some(unit),
                end_ts: None,
                sd_x_start: s1,
                sd_x_end: s2,
                stats: RecordStats {
                    sigma,
                    x_unit: Some(cfg.x.unit.clone()),
                    ..RecordStats::default()
                },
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
        let (_, st) = Self::steady_for_key(&g, key, &cfg);
        if !st.steady {
            return Err(not_steady(&st));
        }
        let x = st.median_x.ok_or_else(no_reading)?;
        let points = g.fuel_points;
        if is_fuel_curve(&cfg.name, &cfg.x) && points.excludes(x) {
            return Err(points.refusal(x));
        }
        let sigma = st.sd_x.filter(|v| v.is_finite() && *v > 0.0);
        let obs = Observation::new(
            "anc",
            ObservationKind::Absolute {
                x,
                y_obs,
                y_unit: Some(cfg.output_unit.clone()),
                stats: RecordStats {
                    sigma,
                    x_unit: Some(cfg.x.unit.clone()),
                    ..RecordStats::default()
                },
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

/// One endpoint of a relative record of a drive: a moving block or a settled stop.
#[derive(Clone, Copy, Debug)]
struct Endpoint {
    t_s: f64,
    x: f64,
    integral: f64,
    sd_x: f64,
}

fn median_of(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let m = values.len() / 2;
    Some(if values.len() % 2 == 1 {
        values[m]
    } else {
        (values[m - 1] + values[m]) / 2.0
    })
}

/// The relative records of one finished drive.
///
/// The existing filtering and splitting of [`observe::collect`] gives the
/// moving blocks, in parts between jumps, and the settled stops. Within each
/// part the blocks and the settled stops are ordered by time, and each pair of
/// consecutive entries gives one relative record. A pair whose entry has no
/// integral gives no record, and no record crosses a jump. A settled stop is
/// never stored by itself.
fn drive_records(
    samples: &[DriveSample],
    col: &observe::Collection,
    drive: u64,
    cfg: &CurveConfig,
    trusted: Option<TrustedRange>,
) -> Vec<Observation> {
    let mut sorted: Vec<DriveSample> = samples
        .iter()
        .copied()
        .filter(|s| s.t_s.is_finite() && s.x.is_finite())
        .collect();
    sorted.sort_by(|a, b| a.t_s.total_cmp(&b.t_s));
    // The sensor span, as in the collection: the width between the fuel sender
    // points when both are set, otherwise the observed span, otherwise 100.
    let span = match trusted {
        Some(tr) if tr.span() > 0.0 => tr.span(),
        _ => {
            let lo = sorted.iter().map(|s| s.x).fold(f64::INFINITY, f64::min);
            let hi = sorted.iter().map(|s| s.x).fold(f64::NEG_INFINITY, f64::max);
            if hi > lo && (hi - lo).is_finite() {
                hi - lo
            } else {
                100.0
            }
        }
    };
    // The smallest rise that counts as a jump, as in the collection.
    let jump_rise = 0.03 * span;
    let direction = cfg.rate.as_ref().map_or(1.0, |r| f64::from(r.direction));
    let x_unit = cfg.x.unit.clone();
    let delta_unit = cfg.rate.as_ref().map(|r| r.integrated_unit.clone());
    let positive = |v: f64| (v.is_finite() && v > 0.0).then_some(v);

    // Parts between jumps, each a list of endpoints ordered by time.
    let mut parts: Vec<Vec<Endpoint>> = Vec::new();
    let mut stops: Vec<&observe::SettledStop> = col.settled_stops.iter().collect();
    stops.sort_by(|a, b| a.t_s.total_cmp(&b.t_s));
    let mut used = vec![false; stops.len()];
    for sn in &col.snippets {
        if sn.points.is_empty() {
            continue;
        }
        let first_t = sn.points[0].t_s;
        let last_t = sn.points[sn.points.len() - 1].t_s;
        let mut part: Vec<Endpoint> = sn
            .points
            .iter()
            .map(|p| Endpoint {
                t_s: p.t_s,
                x: p.x,
                integral: p.integral,
                sd_x: p.sd_x,
            })
            .collect();
        for (i, st) in stops.iter().enumerate() {
            if used[i] || st.t_s < first_t || st.t_s > last_t {
                continue;
            }
            used[i] = true;
            part.push(Endpoint {
                t_s: st.t_s,
                x: st.x,
                integral: st.integral,
                sd_x: st.sd_x,
            });
        }
        part.sort_by(|a, b| a.t_s.total_cmp(&b.t_s));
        parts.push(part);
    }
    // Settled stops before the first part, after the last, or between two
    // parts. A stop joins the part next to it only when the reading did not
    // jump (rise by the jump size) between them; otherwise it stays unused.
    let rise = |from: f64, to: f64| to - from >= jump_rise;
    let mut leading: Vec<Endpoint> = Vec::new();
    let mut trailing: Vec<Vec<Endpoint>> = vec![Vec::new(); parts.len()];
    let mut before: Vec<Vec<Endpoint>> = vec![Vec::new(); parts.len()];
    for (i, st) in stops.iter().enumerate() {
        if used[i] {
            continue;
        }
        let e = Endpoint {
            t_s: st.t_s,
            x: st.x,
            integral: st.integral,
            sd_x: st.sd_x,
        };
        let next = parts.iter().position(|p| p[0].t_s > st.t_s);
        match next {
            None => {
                if let Some(last) = parts.last()
                    && !rise(last[last.len() - 1].x, st.x)
                {
                    trailing[parts.len() - 1].push(e);
                }
            }
            Some(0) => {
                if !rise(st.x, parts[0][0].x) {
                    leading.push(e);
                }
            }
            Some(k) => {
                let prev = &parts[k - 1];
                let joins_prev = !rise(prev[prev.len() - 1].x, st.x);
                let joins_next = !rise(st.x, parts[k][0].x);
                if joins_prev {
                    trailing[k - 1].push(e);
                } else if joins_next {
                    before[k].push(e);
                }
            }
        }
    }

    let mut out = Vec::new();
    for (k, part) in parts.iter().enumerate() {
        let mut entries: Vec<Endpoint> = Vec::new();
        if k == 0 {
            entries.extend(leading.iter().copied());
        }
        entries.extend(before[k].iter().copied());
        entries.extend(part.iter().copied());
        entries.extend(trailing[k].iter().copied());
        entries.sort_by(|a, b| a.t_s.total_cmp(&b.t_s));
        for w in entries.windows(2) {
            let (a, b) = (w[0], w[1]);
            if !(a.integral.is_finite() && b.integral.is_finite()) {
                continue;
            }
            if !(a.x.is_finite() && b.x.is_finite()) {
                continue;
            }
            let delta = (b.integral - a.integral) * direction;
            if !delta.is_finite() {
                continue;
            }
            let inside: Vec<&DriveSample> = sorted
                .iter()
                .filter(|s| s.t_s >= a.t_s && s.t_s <= b.t_s)
                .filter(|s| trusted.is_none_or(|tr| tr.contains(s.x)))
                .collect();
            let mut speeds: Vec<f64> = inside
                .iter()
                .map(|s| s.speed_kmh)
                .filter(|v| v.is_finite())
                .collect();
            let speed = median_of(&mut speeds);
            let mut a_max: Option<f64> = None;
            for pair in inside.windows(2) {
                let dt = pair[1].t_s - pair[0].t_s;
                if dt > 0.0 && pair[0].speed_kmh.is_finite() && pair[1].speed_kmh.is_finite() {
                    let acc = ((pair[1].speed_kmh - pair[0].speed_kmh) / 3.6 / dt).abs();
                    a_max = Some(a_max.map_or(acc, |m: f64| m.max(acc)));
                }
            }
            let sd_a = positive(a.sd_x);
            let sd_b = positive(b.sd_x);
            let sigma = match (sd_a, sd_b) {
                (Some(p), Some(q)) => Some((p * p + q * q).sqrt()),
                _ => None,
            };
            out.push(Observation::new(
                "drv",
                ObservationKind::Relative {
                    x_start: a.x,
                    x_end: b.x,
                    delta_obs: delta,
                    delta_unit: delta_unit.clone(),
                    end_ts: Some(b.t_s),
                    sd_x_start: sd_a,
                    sd_x_end: sd_b,
                    stats: RecordStats {
                        sigma,
                        x_unit: Some(x_unit.clone()),
                        drive: Some(drive),
                        start_ts: Some(a.t_s),
                        speed,
                        a_max,
                        sigma_q: col.slosh.sigma_q.filter(|v| v.is_finite() && *v > 0.0),
                        t_auto: col.slosh.t_auto.filter(|v| v.is_finite()),
                        k_auto: col.slosh.k_auto,
                        tau_int: col.tau_int.is_finite().then_some(col.tau_int),
                        n: Some(inside.len()),
                    },
                },
            ));
        }
    }
    // A drive with settled stops but no moving part writes nothing: a settled
    // reading is held only as an endpoint of a record with another entry.
    out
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
        self.take(row, raw_value, &[]);
    }

    /// Takes one live reading (with its pre-calibration `raw_value`) of the
    /// car [`Self::poll_needs`] was last called for.
    /// `samples`: the named curves evaluated for the new readings of this
    /// round. When the curve of a sensor was evaluated there, its input x is
    /// the sensor reading before the curve, whatever math is around the call.
    pub(crate) fn take(
        &mut self,
        row: &LiveRow,
        raw_value: f64,
        samples: &[caruspex_record::CurveSample],
    ) {
        if !row.reason.is_empty() {
            return;
        }
        if self.sensors.iter().any(|(_, _, key)| *key == row.pid) {
            let x = self
                .sensors
                .iter()
                .filter(|(_, _, key)| *key == row.pid)
                .find_map(|(name, _, key)| noted_x(samples, name, Some(*key)))
                .unwrap_or(raw_value);
            self.shared.push_live(row.pid, row.time, x);
        }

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
                    Self::flush_one(base_dir, &self.loaded_car, c, self.shared.fuel_points());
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
            let raw_value = noted_x(samples, &c.config.name, c.x_key).unwrap_or(raw_value);
            if c.x_key == Some(row.pid) && raw_value.is_finite() {
                // What flowed during a pause is unknown: the part before it
                // ends here, or its amount would be too small.
                let paused = c.integrated_t.is_some_and(|t0| t - t0 > FRESH_S)
                    || (c.integral_known && c.rate.and_then(|h| h.fresh(t)).is_none());
                if (paused && c.config.rate.is_some()) || c.samples.len() >= DRIVE_SAMPLES_MAX {
                    match base.as_deref() {
                        Some(dir) => {
                            Self::flush_one(dir, &self.loaded_car, c, self.shared.fuel_points())
                        }
                        None => c.samples.clear(),
                    }
                    c.integrated_t = None;
                    c.integral_known = false;
                }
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
                let t_s = (t - c.start_t).max(0.0);
                if c.samples.last().is_none_or(|s| t_s - s.t_s >= SAMPLE_GAP_S) {
                    c.samples.push(DriveSample {
                        t_s,
                        x: raw_value,
                        speed_kmh: speed,
                        integral,
                    });
                }
            }
        }
    }

    fn flush_one(base: &Path, car: &str, c: &mut ActiveCurveDrive, points: FuelSenderPoints) {
        if c.samples.is_empty() {
            return;
        }
        let samples = std::mem::take(&mut c.samples);
        c.integral = 0.0;
        c.integral_known = false;
        c.integrated_t = None;
        // Deleted in the meantime: nothing of it comes back.
        if !store::has_curve(base, car, &c.config.name) {
            return;
        }

        // Readings outside the fuel sender points of the Garage are left out.
        let trusted = if is_fuel_curve(&c.config.name, &c.config.x)
            && (points.reliable_from.is_some() || points.stops_at.is_some())
        {
            Some(TrustedRange {
                min: points.reliable_from.unwrap_or(f64::NEG_INFINITY),
                max: points.stops_at.unwrap_or(f64::INFINITY),
            })
        } else {
            None
        };
        let col = observe::collect(std::slice::from_ref(&samples), trusted);
        if col.snippets.is_empty() && col.settled_stops.is_empty() && !c.config.raw_capture {
            return;
        }
        let drive = store::next_drive_number(base, car, &c.config.name);
        let to_add = drive_records(&samples, &col, drive, &c.config, trusted);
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
            Self::flush_one(&base, &car, c, self.shared.fuel_points());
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

        let (obs, warns) = store::read_observations(&base, car, "fuel_level");
        assert!(warns.is_empty());
        // The drive is stored as relative records between its blocks and its
        // settled stop; no point series and no settled stop by itself.
        assert!(!obs.is_empty());
        let mut drives = std::collections::BTreeSet::new();
        let mut ends_at_stop = false;
        for o in &obs {
            match &o.kind {
                ObservationKind::Relative {
                    x_start,
                    x_end,
                    delta_obs,
                    stats,
                    end_ts,
                    ..
                } => {
                    drives.insert(stats.drive);
                    // Verify uncalibrated x (~80 -> ~70) was stored, NOT interp_x (~65 -> ~55).
                    assert!(*x_start > 65.0, "{x_start}");
                    // Fuel is consumed: the change is negative.
                    assert!(*delta_obs <= 0.0, "{delta_obs}");
                    // The settled stop at the end (about 70.4 %) ends the last record.
                    if end_ts.is_some_and(|t| t > 140.0) {
                        ends_at_stop = true;
                        assert!((*x_end - 70.4).abs() < 0.5, "{x_end}");
                    }
                }
                other => panic!("unexpected record {other:?}"),
            }
        }
        assert_eq!(drives.len(), 1);
        assert!(ends_at_stop, "{obs:?}");
        // Three blocks and one settled stop: three records.
        assert_eq!(obs.len(), 3, "{obs:?}");
        let text = std::fs::read_to_string(
            store::curve_dir(&base, car, "fuel_level").join("observations.jsonl"),
        )
        .unwrap();
        assert!(!text.contains("points"), "{text}");
        assert!(!text.contains("settled_stop"), "{text}");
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
        if let ObservationKind::Absolute { x, y_obs, .. } = anc.kind {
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
                .any(|o| matches!(o.kind, ObservationKind::Relative { .. }))
        );
        assert!(
            obs.iter()
                .any(|o| matches!(o.kind, ObservationKind::Absolute { .. }))
        );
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
        for info in languages().iter().filter(|i| i.id != Language::English) {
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
        // Steady: a reading is recorded. The trusted range of the curve is
        // gone; the fuel sender points of the Garage do not refuse readings.
        for s in 1..30 {
            col.feed(&row(0x2F, 97.0, f64::from(s)), 97.0, "van", false, &[]);
        }
        let recorded = shared
            .record_anchor(&base, "van", "fuel_level", 50.0, Some(0x2F))
            .unwrap();
        assert!(matches!(recorded.kind, ObservationKind::Absolute { x, .. } if x == 97.0));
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

    fn snippets(base: &Path, car: &str) -> Vec<(u64, f64, usize)> {
        store::read_observations(base, car, "fuel_level")
            .0
            .iter()
            .filter_map(|o| match &o.kind {
                ObservationKind::Relative {
                    delta_obs, stats, ..
                } => stats.drive.map(|d| (d, *delta_obs, stats.n.unwrap_or(0))),
                _ => None,
            })
            .fold(Vec::<(u64, f64, usize)>::new(), |mut acc, (d, delta, n)| {
                // One entry per drive: the fuel used (litres) and the largest
                // sample count of its records.
                match acc.iter_mut().find(|e| e.0 == d) {
                    Some(e) => {
                        e.1 -= delta;
                        e.2 = e.2.max(n);
                    }
                    None => acc.push((d, -delta, n)),
                }
                acc
            })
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
        let found = snippets(&base, "van");
        assert_eq!(found.len(), 2, "{found:?}");
        assert_ne!(found[0].0, found[1].0);
        for (_, litres, _) in found {
            // 18 l/h for a bit less than 200 s, not a hole in one long part.
            assert!((0.7..=1.0).contains(&litres), "{litres}");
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
        assert!((col.curves[0].integral - 1.0).abs() < 0.01);
        col.finish();
        let found = snippets(&base, "van");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].2 <= 225);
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

        let (obs, warns) = store::read_observations(&base, car, "fuel_level");
        assert!(warns.is_empty(), "{warns:?}");
        let mut xs = Vec::new();
        let mut records = 0;
        for o in &obs {
            if let ObservationKind::Relative { x_start, x_end, .. } = &o.kind {
                records += 1;
                xs.push(*x_start);
                xs.push(*x_end);
            }
        }
        assert!(
            records >= 1,
            "records {records}, observations {}",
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

    #[test]
    fn anchor_outside_the_garage_fuel_sender_points_is_refused() {
        let base = temp_base("sender-points");
        store::save_curve(&base, "van", fuel_cfg(false, false)).unwrap();
        let mut col = Collector::default();
        col.keep_in(Some(base.clone()));
        let shared = col.shared();
        shared.set_fuel_points(FuelSenderPoints {
            reliable_from: Some(5.0),
            stops_at: Some(95.0),
        });
        for s in 0..30 {
            col.feed(&row(0x2F, 97.0, f64::from(s)), 97.0, "van", false, &[]);
        }
        let refused = shared.record_anchor(&base, "van", "fuel_level", 50.0, Some(0x2F));
        assert!(refused.is_err(), "{refused:?}");
        // The noted curve input is what is compared: shown 97, noted 50.
        let noted = [caruspex_record::CurveSample {
            name: "fuel_level".into(),
            x: 50.0,
            y: 97.0,
            pid_key: 0x2F,
            owner: 0x2F,
        }];
        for s in 30..60 {
            col.poll_needs("van", false, &[]);
            col.take(&row(0x2F, 97.0, f64::from(s)), 97.0, &noted);
        }
        let recorded = shared
            .record_anchor(&base, "van", "fuel_level", 50.0, Some(0x2F))
            .unwrap();
        assert!(matches!(recorded.kind, ObservationKind::Absolute { x, .. } if x == 50.0));
        let _ = std::fs::remove_dir_all(&base);
    }
}
