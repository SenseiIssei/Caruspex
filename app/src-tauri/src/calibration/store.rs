//! Storage for calibration curves and observations under
//! `calibration/<car>/<curve>/`.

use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use caruspex_analysis::curve_fit::observe::DriveSample;
use caruspex_i18n::l;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::garage::keep_damaged;
use crate::settings::write_atomically;
use crate::texts::args;

/// Maximum size of one car's calibration folder, in bytes (8 MiB).
pub(crate) const STORE_LIMIT_BYTES: u64 = 8 * 1024 * 1024;

/// The answer to everything that names a curve the car does not have.
pub(crate) fn no_curve(name: &str) -> String {
    args(
        l("Die Kurve \"%1\" gibt es nicht.", "Curve '%1' not found."),
        &[&name],
    )
}

static NEXT_OBS_SEQ: AtomicU64 = AtomicU64::new(1);

/// The worker stores drives while the interface excludes and deletes: one
/// change of the files at a time.
fn changing() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// The calibration folder next to `garage.json`.
pub(crate) fn folder(garage: &Path) -> PathBuf {
    garage.with_file_name("calibration")
}

/// Safe folder name for a Garage car id: ASCII letters, digits, `-` and `_`
/// stay, anything else becomes `_`.
pub(crate) fn car_folder(car: &str) -> String {
    let s: String = car
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() || s == "." || s == ".." {
        "unassigned".to_string()
    } else {
        s
    }
}

/// Deterministic FNV-1a 32-bit hash for collision-safe curve folder slugs.
fn fnv1a_32(text: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in text.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Safe, collision-free folder name for a curve name.
///
/// Ordinary lowercase ASCII names (`[a-z0-9_-]+`, not `.` or `..`) stay
/// readable as-is. Any name containing other characters, uppercase letters,
/// path separators or empty string gets a `~<8-hex>` suffix so two distinct
/// names cannot collide and no name can escape the car folder.
pub(crate) fn curve_folder(name: &str) -> String {
    let plain = !name.is_empty()
        && name != "."
        && name != ".."
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if plain {
        return name.to_string();
    }
    let mut slug: String = name
        .chars()
        .map(|c| {
            let low = c.to_ascii_lowercase();
            if low.is_ascii_lowercase() || low.is_ascii_digit() || low == '-' || low == '_' {
                low
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    if slug.is_empty() || slug == "." || slug == ".." {
        slug = "curve".to_string();
    }
    format!("{slug}~{:08x}", fnv1a_32(name))
}

/// Path to one curve's folder: `<base>/<car>/<curve>`.
pub(crate) fn curve_dir(base: &Path, car: &str, curve_name: &str) -> PathBuf {
    base.join(car_folder(car)).join(curve_folder(curve_name))
}

/// Stable reference to a live sensor (by pack, request, optional header, and
/// name, never by list position).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SensorRef {
    /// Empty for standard OBD-II PIDs; pack id for manufacturer/own values.
    pub pack: String,
    /// Hex request, e.g. "012F" or "2216C1".
    pub request: String,
    /// Optional ECU header for manufacturer values, e.g. "C410F1".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub header: String,
    /// Stable sensor name.
    pub name: String,
    /// Native unit of the sensor, e.g. "%", "V", "L/h", "A".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub unit: String,
}

/// Optional integrated-rate sensor configuration.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct RateConfig {
    pub sensor: SensorRef,
    /// Unit of the integrated amount, e.g. "L" or "Ah".
    pub integrated_unit: String,
    /// +1 if positive rate increases the quantity (charging), -1 if positive
    /// rate consumes it (fuel flow).
    pub direction: i8,
    /// Factor from (sensor_value * seconds) to integrated_unit, e.g. 1/3600
    /// for L/h -> L or A -> Ah.
    pub per_second_factor: f64,
}

/// Optional capacity or scale configuration.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct CapacityConfig {
    /// "tankLitres" (refers to the car's Garage tankLitres) or "custom".
    pub source: String,
    /// Value in `unit` when source is "custom".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    pub unit: String,
    /// True when the capacity is fixed, false when a later solver may refine it.
    pub fixed: bool,
}

/// Collector modes enabled for a curve.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct CollectorModes {
    pub integrated_rate: bool,
    pub measured_steps: bool,
    pub reference_points: bool,
}

/// Configuration of one calibration curve (`curve.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct CurveConfig {
    /// Exact table name read by `INTERP(expr:'name')`.
    pub name: String,
    /// Primary x-axis sensor.
    pub x: SensorRef,
    /// Optional integrated-rate sensor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<RateConfig>,
    /// Optional capacity/scale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity: Option<CapacityConfig>,
    pub collectors: CollectorModes,
    /// Unit of the corrected output value.
    pub output_unit: String,
    /// "increasing", "decreasing" or "none".
    pub monotonic: String,
    /// Opt-in automatic driving collection (off by default).
    pub collect: bool,
    /// Opt-in raw drive sample capture (off by default; only active when
    /// `collect` is true).
    pub raw_capture: bool,
}

impl CurveConfig {
    /// Validates and normalizes the curve configuration.
    pub(crate) fn validate(&mut self) -> Result<(), String> {
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            return Err(l(
                "Die Kurve braucht einen Namen.",
                "Curve name must not be empty.",
            )
            .to_string());
        }
        if self.x.request.trim().is_empty() && self.x.name.trim().is_empty() {
            return Err(l(
                "Der Sensor (x-Achse) fehlt.",
                "Primary sensor (x) must be set.",
            )
            .to_string());
        }
        if let Some(rate) = &mut self.rate {
            if rate.direction != 1 && rate.direction != -1 {
                rate.direction = -1;
            }
            if !(rate.per_second_factor.is_finite() && rate.per_second_factor > 0.0) {
                return Err(l(
                    "Der Umrechnungsfaktor des Fluss-Sensors muss eine Zahl größer als 0 sein.",
                    "Rate conversion factor must be a positive finite number.",
                )
                .to_string());
            }
        }
        if let Some(cap) = &self.capacity
            && let Some(v) = cap.value
            && !(v.is_finite() && v > 0.0)
        {
            return Err(l(
                "Die Kapazität muss eine Zahl größer als 0 sein.",
                "Capacity value must be a positive finite number.",
            )
            .to_string());
        }
        if !matches!(
            self.monotonic.as_str(),
            "increasing" | "decreasing" | "none"
        ) {
            self.monotonic = "increasing".to_string();
        }
        if !self.collect {
            self.raw_capture = false;
        }
        Ok(())
    }

    /// True if changing from `self` to `other` alters the sensors or units
    /// in a way that would mix incompatible observations.
    pub(crate) fn sensor_or_unit_changed(&self, other: &CurveConfig) -> bool {
        self.x != other.x
            || self.output_unit != other.output_unit
            || self
                .rate
                .as_ref()
                .map(|r| (&r.sensor, &r.integrated_unit, r.direction))
                != other
                    .rate
                    .as_ref()
                    .map(|r| (&r.sensor, &r.integrated_unit, r.direction))
    }
}

/// The error-feeding fields of a record. Each is optional: the collector
/// leaves out a field it did not measure, and a reader uses the default of
/// the field table for an absent one ([`RecordDefaults`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct RecordStats {
    /// Standard uncertainty of the sensor reading, x units. Absolute: of x.
    /// Relative: the square root of the sum of squares of the two endpoint
    /// uncertainties.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sigma: Option<f64>,
    /// Unit of x, xStart, xEnd, sigma, sdXStart and sdXEnd.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_unit: Option<String>,
    /// Drive number within the curve, starting at 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive: Option<u64>,
    /// Seconds since the drive started, to the start of the record.
    #[serde(rename = "startTS", skip_serializing_if = "Option::is_none")]
    pub start_ts: Option<f64>,
    /// Median vehicle speed over the collected samples, km/h.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// Largest absolute longitudinal acceleration, m/s^2.
    #[serde(rename = "aMax", skip_serializing_if = "Option::is_none")]
    pub a_max: Option<f64>,
    /// Scatter of x during steady-speed driving, x units.
    #[serde(rename = "sigmaQ", skip_serializing_if = "Option::is_none")]
    pub sigma_q: Option<f64>,
    /// Acceleration threshold that starts a slosh rejection window, m/s^2.
    #[serde(rename = "tAuto", skip_serializing_if = "Option::is_none")]
    pub t_auto: Option<f64>,
    /// Samples rejected after the sample that crossed tAuto.
    #[serde(rename = "kAuto", skip_serializing_if = "Option::is_none")]
    pub k_auto: Option<usize>,
    /// Integrated autocorrelation time, in samples.
    #[serde(rename = "tauInt", skip_serializing_if = "Option::is_none")]
    pub tau_int: Option<f64>,
    /// Kept samples between the start and end, inclusive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<usize>,
}

/// One line of `observations.jsonl`: exactly one of two record types.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum ObservationKind {
    /// An anchor: a settled reading x with its known calibrated value yObs.
    Absolute {
        x: f64,
        #[serde(rename = "yObs")]
        y_obs: f64,
        /// Unit of yObs.
        #[serde(default, rename = "yUnit", skip_serializing_if = "Option::is_none")]
        y_unit: Option<String>,
        #[serde(flatten)]
        stats: RecordStats,
    },
    /// A start and end reading with the signed change deltaObs of the
    /// calibrated quantity between them: positive for an addition, negative
    /// for consumption.
    Relative {
        #[serde(rename = "xStart")]
        x_start: f64,
        #[serde(rename = "xEnd")]
        x_end: f64,
        #[serde(rename = "deltaObs")]
        delta_obs: f64,
        /// Unit of deltaObs.
        #[serde(default, rename = "deltaUnit", skip_serializing_if = "Option::is_none")]
        delta_unit: Option<String>,
        /// Seconds since the drive started, to the end of the record.
        #[serde(default, rename = "endTS", skip_serializing_if = "Option::is_none")]
        end_ts: Option<f64>,
        /// Uncertainty of the start reading alone, x units.
        #[serde(default, rename = "sdXStart", skip_serializing_if = "Option::is_none")]
        sd_x_start: Option<f64>,
        /// Uncertainty of the end reading alone, x units.
        #[serde(default, rename = "sdXEnd", skip_serializing_if = "Option::is_none")]
        sd_x_end: Option<f64>,
        #[serde(flatten)]
        stats: RecordStats,
    },
}

impl ObservationKind {
    /// The drive number of the record, if it belongs to a drive.
    pub(crate) fn drive(&self) -> Option<u64> {
        match self {
            ObservationKind::Absolute { stats, .. } | ObservationKind::Relative { stats, .. } => {
                stats.drive.filter(|d| *d > 0)
            }
        }
    }

    /// The sensor readings the record holds.
    #[cfg_attr(not(test), allow(dead_code))]
    fn readings(&self) -> Vec<f64> {
        match self {
            ObservationKind::Absolute { x, .. } => vec![*x],
            ObservationKind::Relative { x_start, x_end, .. } => vec![*x_start, *x_end],
        }
    }

    /// Whether every required value is finite and every uncertainty that is
    /// present is finite and greater than 0.
    fn valid(&self) -> bool {
        let positive = |v: Option<f64>| v.is_none_or(|v| v.is_finite() && v > 0.0);
        let finite = |v: Option<f64>| v.is_none_or(f64::is_finite);
        let stats_ok = |s: &RecordStats| {
            positive(s.sigma)
                && positive(s.sigma_q)
                && finite(s.start_ts)
                && finite(s.speed)
                && finite(s.a_max)
                && finite(s.t_auto)
                && finite(s.tau_int)
        };
        match self {
            ObservationKind::Absolute {
                x, y_obs, stats, ..
            } => x.is_finite() && y_obs.is_finite() && stats_ok(stats),
            ObservationKind::Relative {
                x_start,
                x_end,
                delta_obs,
                end_ts,
                sd_x_start,
                sd_x_end,
                stats,
                ..
            } => {
                x_start.is_finite()
                    && x_end.is_finite()
                    && delta_obs.is_finite()
                    && finite(*end_ts)
                    && positive(*sd_x_start)
                    && positive(*sd_x_end)
                    && stats_ok(stats)
            }
        }
    }
}

/// One stored observation line in `observations.jsonl`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Observation {
    pub id: String,
    #[serde(default)]
    pub excluded: bool,
    #[serde(flatten)]
    pub kind: ObservationKind,
}

impl Observation {
    pub(crate) fn new(prefix: &str, kind: ObservationKind) -> Self {
        let seq = NEXT_OBS_SEQ.fetch_add(1, Ordering::Relaxed);
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        Self {
            id: format!("{prefix}-{now_ms:x}-{seq}"),
            excluded: false,
            kind,
        }
    }
}

/// Share of the sensor span that is the smallest uncertainty of a reading.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const SD_FLOOR_FRAC: f64 = 0.005;

/// The values a reader uses for the optional fields a record leaves out.
/// The curve fit that reads the records is not in the app yet, so only the
/// tests use this until then.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RecordDefaults {
    /// Smallest uncertainty, x units: [`SD_FLOOR_FRAC`] of the sensor span.
    pub error_floor: f64,
}

#[cfg_attr(not(test), allow(dead_code))]
impl RecordDefaults {
    /// The defaults for the records of one curve. The sensor span is the
    /// width between the fuel sender points of the Garage
    /// (`fuel_reliable_from_percent:012F` and `fuel_gauge_stops_at_percent:012F`,
    /// in the value before the curve) when both are set for the fuel curve;
    /// otherwise it is the observed span, the difference between the highest
    /// and lowest sensor reading of the stored records. Without a nonzero
    /// span it is 100. The floor is at least 0.000001 x units.
    pub(crate) fn for_records(records: &[Observation], fuel_points: Option<(f64, f64)>) -> Self {
        let span = match fuel_points {
            Some((lo, hi)) if lo.is_finite() && hi.is_finite() && (hi - lo).abs() > 0.0 => {
                (hi - lo).abs()
            }
            _ => {
                let xs: Vec<f64> = records
                    .iter()
                    .flat_map(|o| o.kind.readings())
                    .filter(|x| x.is_finite())
                    .collect();
                let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
                let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                if hi > lo && (hi - lo).is_finite() {
                    hi - lo
                } else {
                    100.0
                }
            }
        };
        Self {
            error_floor: (SD_FLOOR_FRAC * span).max(1e-6),
        }
    }
}

/// Summary of one curve for the Garage Calibration tab.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurveSummary {
    pub config: CurveConfig,
    pub drive_count: usize,
    pub observation_count: usize,
    pub active_count: usize,
    pub bytes_used: u64,
    pub store_full: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// Total size in bytes of a directory tree.
fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                total = total.saturating_add(dir_size(&p));
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

/// Total bytes stored for one car under `<base>/<car>/`.
pub(crate) fn car_store_bytes(base: &Path, car: &str) -> u64 {
    dir_size(&base.join(car_folder(car)))
}

/// Reads one curve's `curve.json` leniently. If damaged, keeps a backup copy
/// via `keep_damaged` and returns a warning naming the folder/curve.
pub(crate) fn read_curve_from_dir(dir: &Path) -> (Option<CurveConfig>, Vec<String>) {
    let path = dir.join("curve.json");
    let Ok(text) = fs::read_to_string(&path) else {
        return (None, Vec::new());
    };
    let folder_label = dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("curve")
        .to_string();
    match serde_json::from_str::<CurveConfig>(&text) {
        Ok(mut cfg) => {
            if cfg.name.trim().is_empty() {
                cfg.name = folder_label;
            }
            if !cfg.collect {
                cfg.raw_capture = false;
            }
            (Some(cfg), Vec::new())
        }
        Err(e) => {
            let _ = keep_damaged(&path);
            let warn = args(
                l(
                    "Kurve \"%1\": curve.json ist beschädigt (%2)",
                    "Curve '%1': damaged curve.json (%2)",
                ),
                &[&folder_label, &e],
            );
            (None, vec![warn])
        }
    }
}

/// Reads all valid curves of a car, returning summaries and any folder-level
/// warnings for damaged `curve.json` files.
pub(crate) fn list_curves(base: &Path, car: &str) -> (Vec<CurveSummary>, Vec<String>) {
    let car_dir = base.join(car_folder(car));
    let Ok(entries) = fs::read_dir(&car_dir) else {
        return (Vec::new(), Vec::new());
    };
    let car_bytes = dir_size(&car_dir);
    let store_full = car_bytes >= STORE_LIMIT_BYTES;
    let mut curves = Vec::new();
    let mut top_warnings = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let (cfg_opt, warns) = read_curve_from_dir(&p);
        top_warnings.extend(warns);
        let Some(cfg) = cfg_opt else {
            continue;
        };
        let (obs, obs_warns) = read_observations_from_dir(&p, &cfg.name);
        let mut drives = BTreeSet::new();
        for o in &obs {
            if let Some(drive) = o.kind.drive() {
                drives.insert(drive);
            }
        }
        let active_count = obs.iter().filter(|o| !o.excluded).count();
        curves.push(CurveSummary {
            config: cfg,
            drive_count: drives.len(),
            observation_count: obs.len(),
            active_count,
            bytes_used: dir_size(&p),
            store_full,
            warnings: obs_warns,
        });
    }
    curves.sort_by(|a, b| a.config.name.cmp(&b.config.name));
    (curves, top_warnings)
}

/// Reads one curve configuration by name.
pub(crate) fn read_curve(base: &Path, car: &str, name: &str) -> (Option<CurveConfig>, Vec<String>) {
    read_curve_from_dir(&curve_dir(base, car, name))
}

/// Creates or updates a curve configuration atomically.
///
/// Refuses to change the x sensor, rate sensor, or units when observations
/// already exist for this curve so incompatible data is never mixed.
pub(crate) fn save_curve(
    base: &Path,
    car: &str,
    mut config: CurveConfig,
) -> Result<CurveConfig, String> {
    config.validate()?;
    let _changing = changing();
    let dir = curve_dir(base, car, &config.name);
    // Without a readable description nobody knows what was measured there.
    if read_curve_from_dir(&dir)
        .0
        .is_none_or(|existing| existing.sensor_or_unit_changed(&config))
    {
        let obs = read_lines(&dir)?;
        if !obs.is_empty() {
            return Err(args(
                l(
                    "Die Kurve \"%1\" hat schon Messungen (%2). Mit einem anderen Sensor oder einer anderen Einheit passen die Daten nicht mehr zusammen. Lege dafür eine eigene Kurve an.",
                    "Curve '%1' already has observations (%2): changing the sensor or unit would mix incompatible data. Create a separate curve instead.",
                ),
                &[&config.name, &obs.len()],
            ));
        }
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec_pretty(&config).map_err(|e| e.to_string())?;
    write_atomically(&dir.join("curve.json"), &bytes)?;
    Ok(config)
}

/// Deletes a curve's calibration folder (config, observations and raw captures),
/// leaving the car's Garage `lookupTables` untouched.
pub(crate) fn delete_curve(base: &Path, car: &str, name: &str) -> Result<(), String> {
    let _changing = changing();
    let dir = curve_dir(base, car, name);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Whether the curve is still there.
pub(crate) fn has_curve(base: &Path, car: &str, name: &str) -> bool {
    curve_dir(base, car, name).join("curve.json").is_file()
}

/// One line of `observations.jsonl`. A damaged one keeps its bytes, so that a
/// change of another line does not remove it.
enum Line {
    Good(Box<Observation>),
    Damaged {
        number: usize,
        bytes: Vec<u8>,
        error: String,
    },
}

/// The lines of a curve; none without a file. An error when the file is there
/// and cannot be read: nothing may be written over it then.
fn read_lines(dir: &Path) -> Result<Vec<Line>, String> {
    let bytes = match fs::read(dir.join("observations.jsonl")) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    Ok(bytes
        .split(|&b| b == b'\n')
        .enumerate()
        .map(|(i, line)| (i + 1, line.trim_ascii()))
        .filter(|(_, line)| !line.is_empty())
        .map(
            |(number, line)| match serde_json::from_slice::<Observation>(line) {
                // A record of an older type, without a required value, or with a
                // value that is not finite is damaged and is not used.
                Ok(obs) if obs.kind.valid() && !obs.id.is_empty() => Line::Good(Box::new(obs)),
                Ok(_) => Line::Damaged {
                    number,
                    bytes: line.to_vec(),
                    error: "not a valid absolute or relative record".to_string(),
                },
                Err(e) => Line::Damaged {
                    number,
                    bytes: line.to_vec(),
                    error: e.to_string(),
                },
            },
        )
        .collect())
}

fn read_observations_from_dir(dir: &Path, curve_name: &str) -> (Vec<Observation>, Vec<String>) {
    let lines = match read_lines(dir) {
        Ok(lines) => lines,
        Err(e) => {
            let warning = args(
                l(
                    "Kurve \"%1\": Die Messdaten sind nicht lesbar (%2)",
                    "Curve '%1': observations cannot be read (%2)",
                ),
                &[&curve_name, &e],
            );
            return (Vec::new(), vec![warning]);
        }
    };
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    for line in lines {
        match line {
            Line::Good(obs) => out.push(*obs),
            Line::Damaged { number, error, .. } => warnings.push(args(
                l(
                    "Kurve \"%1\": beschädigte Messung in Zeile %2 übersprungen (%3)",
                    "Curve '%1': skipped damaged observation on line %2 (%3)",
                ),
                &[&curve_name, &number, &error],
            )),
        }
    }
    (out, warnings)
}

/// Reads all observations of a curve, skipping damaged lines with warnings.
pub(crate) fn read_observations(
    base: &Path,
    car: &str,
    name: &str,
) -> (Vec<Observation>, Vec<String>) {
    read_observations_from_dir(&curve_dir(base, car, name), name)
}

fn write_lines(dir: &Path, lines: &[Line]) -> Result<(), String> {
    let mut buf = Vec::new();
    for line in lines {
        match line {
            Line::Good(obs) => serde_json::to_writer(&mut buf, obs).map_err(|e| e.to_string())?,
            Line::Damaged { bytes, .. } => buf.extend_from_slice(bytes),
        }
        buf.push(b'\n');
    }
    write_atomically(&dir.join("observations.jsonl"), &buf)
}

/// Appends observations to a curve, respecting `STORE_LIMIT_BYTES`. What is
/// in the file already is not touched.
pub(crate) fn append_observations(
    base: &Path,
    car: &str,
    name: &str,
    added: &[Observation],
) -> Result<(), String> {
    if added.is_empty() {
        return Ok(());
    }
    let _changing = changing();
    let dir = curve_dir(base, car, name);
    let mut lines = Vec::new();
    for obs in added {
        serde_json::to_writer(&mut lines, obs).map_err(|e| e.to_string())?;
        lines.push(b'\n');
    }
    let current = car_store_bytes(base, car);
    if current.saturating_add(lines.len() as u64) > STORE_LIMIT_BYTES {
        return Err(args(
            l(
                "Speicherlimit für Kalibrierdaten (%1 MiB) erreicht. Die Sammlung ist pausiert, gelöscht wurde nichts.",
                "Calibration storage limit (%1 MiB) reached; collection paused without deleting data.",
            ),
            &[&(STORE_LIMIT_BYTES / (1024 * 1024))],
        ));
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    append_lines(&dir.join("observations.jsonl"), lines).map_err(|e| e.to_string())
}

fn append_lines(path: &Path, mut lines: Vec<u8>) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)?;
    // A line cut off by a crash or a full disk does not swallow the next one.
    if file.metadata()?.len() > 0 {
        let mut last = [0u8];
        file.seek(SeekFrom::End(-1))?;
        file.read_exact(&mut last)?;
        if last != *b"\n" {
            lines.insert(0, b'\n');
        }
    }
    file.write_all(&lines)?;
    file.sync_data()
}

/// Next sequential drive number for a curve (starts at 1).
pub(crate) fn next_drive_number(base: &Path, car: &str, name: &str) -> u64 {
    let (obs, _) = read_observations(base, car, name);
    let max_obs = obs.iter().filter_map(|o| o.kind.drive()).max().unwrap_or(0);
    let raw_dir = curve_dir(base, car, name).join("raw");
    let max_raw = fs::read_dir(&raw_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let s = e.file_name();
            let s = s.to_str()?;
            let stem = s.strip_prefix("drive-")?.strip_suffix(".jsonl")?;
            stem.parse::<u64>().ok()
        })
        .max()
        .unwrap_or(0);
    max_obs.max(max_raw) + 1
}

/// Writes raw drive samples to `raw/drive-NNNN.jsonl` atomically.
pub(crate) fn write_raw_drive(
    base: &Path,
    car: &str,
    name: &str,
    drive: u64,
    samples: &[DriveSample],
) -> Result<(), String> {
    if samples.is_empty() {
        return Ok(());
    }
    let mut buf = Vec::new();
    for s in samples {
        let line = json!({
            "tS": s.t_s,
            "x": s.x,
            "speedKmh": s.speed_kmh.is_finite().then_some(s.speed_kmh),
            "integral": s.integral.is_finite().then_some(s.integral),
        })
        .to_string();
        buf.extend_from_slice(line.as_bytes());
        buf.push(b'\n');
    }
    let current = car_store_bytes(base, car);
    if current.saturating_add(buf.len() as u64) > STORE_LIMIT_BYTES {
        return Err(format!(
            "Calibration storage limit ({} MiB) reached; raw capture skipped.",
            STORE_LIMIT_BYTES / (1024 * 1024)
        ));
    }
    let raw_dir = curve_dir(base, car, name).join("raw");
    fs::create_dir_all(&raw_dir).map_err(|e| e.to_string())?;
    write_atomically(&raw_dir.join(format!("drive-{drive:04}.jsonl")), &buf)
}

/// Toggles `excluded` on one observation by stable id.
pub(crate) fn set_observation_excluded(
    base: &Path,
    car: &str,
    name: &str,
    id: &str,
    excluded: bool,
) -> Result<bool, String> {
    let _changing = changing();
    let dir = curve_dir(base, car, name);
    let mut lines = read_lines(&dir)?;
    let found = lines.iter_mut().find_map(|line| match line {
        Line::Good(obs) if obs.id == id => Some(obs),
        _ => None,
    });
    let Some(obs) = found else {
        return Ok(false);
    };
    obs.excluded = excluded;
    write_lines(&dir, &lines)?;
    Ok(true)
}

/// Deletes one observation by stable id.
pub(crate) fn delete_observation(
    base: &Path,
    car: &str,
    name: &str,
    id: &str,
) -> Result<bool, String> {
    let _changing = changing();
    let dir = curve_dir(base, car, name);
    let mut lines = read_lines(&dir)?;
    let before = lines.len();
    lines.retain(|line| !matches!(line, Line::Good(obs) if obs.id == id));
    let removed = lines.len() != before;
    if removed {
        write_lines(&dir, &lines)?;
    }
    Ok(removed)
}

/// Deletes all observations and raw captures of a curve, keeping its config.
pub(crate) fn clear_observations(base: &Path, car: &str, name: &str) -> Result<(), String> {
    let _changing = changing();
    let dir = curve_dir(base, car, name);
    let obs_path = dir.join("observations.jsonl");
    if obs_path.exists() {
        fs::remove_file(&obs_path).map_err(|e| e.to_string())?;
    }
    let raw_dir = dir.join("raw");
    if raw_dir.exists() {
        fs::remove_dir_all(&raw_dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Exports one curve's configuration and observations as JSON.
///
/// The car folder name (which may be a VIN) is never included in the export.
pub(crate) fn export_curve_json(
    base: &Path,
    car: &str,
    name: &str,
    include_raw: bool,
) -> Result<String, String> {
    let dir = curve_dir(base, car, name);
    let (cfg_opt, _) = read_curve_from_dir(&dir);
    let config = cfg_opt.ok_or_else(|| no_curve(name))?;
    let (observations, _) = read_observations_from_dir(&dir, name);
    let mut doc = json!({
        "format": "caruspex-calibration-v1",
        "curve": config,
        "observations": observations,
    });
    if include_raw {
        let raw_dir = dir.join("raw");
        let mut raw_drives = Vec::new();
        if let Ok(entries) = fs::read_dir(&raw_dir) {
            let mut files: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
                .collect();
            files.sort();
            for f in files {
                let file_name = f
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("drive.jsonl")
                    .to_string();
                if let Ok(text) = fs::read_to_string(&f) {
                    let samples: Vec<Value> = text
                        .lines()
                        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                        .collect();
                    raw_drives.push(json!({ "file": file_name, "samples": samples }));
                }
            }
        }
        doc["rawDrives"] = Value::Array(raw_drives);
    }
    serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())
}

/// Exports one curve's observations as JSONL (one JSON object per line).
///
/// The car folder name (which may be a VIN) is never included in the export.
pub(crate) fn export_curve_jsonl(base: &Path, car: &str, name: &str) -> Result<String, String> {
    let dir = curve_dir(base, car, name);
    let (cfg_opt, _) = read_curve_from_dir(&dir);
    if cfg_opt.is_none() {
        return Err(no_curve(name));
    }
    let (observations, _) = read_observations_from_dir(&dir, name);
    let mut out = String::new();
    for obs in &observations {
        let line = serde_json::to_string(obs).map_err(|e| e.to_string())?;
        out.push_str(&line);
        out.push('\n');
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_base(tag: &str) -> PathBuf {
        let seq = NEXT_OBS_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "caruspex-cal-store-{tag}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fuel_config() -> CurveConfig {
        CurveConfig {
            name: "fuel_level".to_string(),
            x: SensorRef {
                pack: "ford".to_string(),
                request: "2216C1".to_string(),
                header: "C410F1".to_string(),
                name: "Fuel Level".to_string(),
                unit: "%".to_string(),
            },
            rate: Some(RateConfig {
                sensor: SensorRef {
                    pack: String::new(),
                    request: "0110".to_string(),
                    header: String::new(),
                    name: "MAF".to_string(),
                    unit: "g/s".to_string(),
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
            collect: false,
            raw_capture: false,
        }
    }

    fn anchor(x: f64) -> Observation {
        Observation::new(
            "anc",
            ObservationKind::Absolute {
                x,
                y_obs: x,
                y_unit: Some("%".into()),
                stats: RecordStats {
                    sigma: Some(0.1),
                    x_unit: Some("%".into()),
                    ..RecordStats::default()
                },
            },
        )
    }

    #[test]
    fn damaged_lines_survive_every_change() {
        let base = temp_base("kept-lines");
        let dir = curve_dir(&base, "van", "fuel");
        fs::create_dir_all(&dir).unwrap();
        // Not UTF-8, and cut off without an end of line.
        fs::write(
            dir.join("observations.jsonl"),
            b"\xff{broken\n{\"id\":\"cut",
        )
        .unwrap();
        let (one, two) = (anchor(1.0), anchor(2.0));
        append_observations(&base, "van", "fuel", &[one.clone(), two.clone()]).unwrap();
        assert!(set_observation_excluded(&base, "van", "fuel", &one.id, true).unwrap());
        assert!(delete_observation(&base, "van", "fuel", &two.id).unwrap());
        assert!(!delete_observation(&base, "van", "fuel", "nothing").unwrap());
        let (left, warnings) = read_observations(&base, "van", "fuel");
        assert_eq!(left.len(), 1);
        assert!(left[0].excluded);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        let bytes = fs::read(dir.join("observations.jsonl")).unwrap();
        assert!(bytes.starts_with(b"\xff{broken\n{\"id\":\"cut\n"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn observations_that_cannot_be_read_are_not_written_over() {
        let base = temp_base("unreadable");
        let dir = curve_dir(&base, "van", "fuel");
        // A folder in place of the file: reading it fails on every system.
        fs::create_dir_all(dir.join("observations.jsonl")).unwrap();
        assert!(append_observations(&base, "van", "fuel", &[anchor(1.0)]).is_err());
        assert!(set_observation_excluded(&base, "van", "fuel", "x", true).is_err());
        assert_eq!(read_observations(&base, "van", "fuel").1.len(), 1);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn curve_folder_is_collision_safe_and_traversal_safe() {
        assert_eq!(curve_folder("fuel_level"), "fuel_level");
        assert_ne!(curve_folder("Fuel/Level"), curve_folder("Fuel_Level"));
        assert_ne!(curve_folder("a/b"), curve_folder("a_b"));
        let esc = curve_folder("../etc/passwd");
        assert!(!esc.contains('/'));
        assert!(!esc.contains(".."));
    }

    #[test]
    fn switches_default_off_and_raw_requires_collect() {
        let mut cfg = fuel_config();
        cfg.collect = false;
        cfg.raw_capture = true;
        cfg.validate().unwrap();
        assert!(!cfg.collect);
        assert!(!cfg.raw_capture);
    }

    #[test]
    fn save_read_list_and_refuse_incompatible_sensor_change() {
        let base = temp_base("save");
        let car = "1FBSS31S0XHA00001";
        let cfg = save_curve(&base, car, fuel_config()).unwrap();
        assert_eq!(cfg.name, "fuel_level");

        // Append an anchor observation.
        let obs = Observation::new(
            "anc",
            ObservationKind::Absolute {
                x: 75.0,
                y_obs: 50.0,
                y_unit: Some("%".to_string()),
                stats: RecordStats {
                    sigma: Some(0.5),
                    x_unit: Some("%".to_string()),
                    ..RecordStats::default()
                },
            },
        );
        append_observations(&base, car, "fuel_level", &[obs]).unwrap();

        // Changing capacity is allowed.
        let mut allowed = cfg.clone();
        allowed.capacity.as_mut().unwrap().fixed = true;
        save_curve(&base, car, allowed).unwrap();

        // Changing x sensor when observations exist is refused.
        let mut bad = cfg.clone();
        bad.x.request = "012F".to_string();
        assert!(save_curve(&base, car, bad).is_err());

        let (curves, warns) = list_curves(&base, car);
        assert!(warns.is_empty());
        assert_eq!(curves.len(), 1);
        assert_eq!(curves[0].observation_count, 1);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn damaged_curve_json_and_damaged_jsonl_line_are_handled_leniently() {
        let base = temp_base("damaged");
        let car = "car-1";
        save_curve(&base, car, fuel_config()).unwrap();
        let bad_dir = curve_dir(&base, car, "broken_curve");
        fs::create_dir_all(&bad_dir).unwrap();
        fs::write(bad_dir.join("curve.json"), "{ not valid json").unwrap();

        let good_dir = curve_dir(&base, car, "fuel_level");
        let good_obs = Observation::new(
            "step",
            ObservationKind::Relative {
                x_start: 20.0,
                x_end: 45.0,
                delta_obs: 20.0,
                delta_unit: Some("L".to_string()),
                end_ts: None,
                sd_x_start: None,
                sd_x_end: None,
                stats: RecordStats {
                    sigma: Some(0.3),
                    x_unit: Some("%".to_string()),
                    ..RecordStats::default()
                },
            },
        );
        let line = serde_json::to_string(&good_obs).unwrap();
        fs::write(
            good_dir.join("observations.jsonl"),
            format!("{line}\n{{corrupt line\n"),
        )
        .unwrap();

        let (curves, top_warns) = list_curves(&base, car);
        assert_eq!(top_warns.len(), 1);
        assert!(top_warns[0].contains("broken_curve"));
        assert!(crate::garage::damaged_copy(&bad_dir.join("curve.json")).is_file());
        assert_eq!(curves.len(), 1);
        assert_eq!(curves[0].observation_count, 1);
        assert_eq!(curves[0].warnings.len(), 1);
        assert!(curves[0].warnings[0].contains("fuel_level"));
        // The page shows the warnings as they are, so they follow its language.
        let french = caruspex_i18n::with_language(caruspex_i18n::Language::French, || {
            read_observations(&base, car, "fuel_level").1
        });
        let start = "Courbe \"fuel_level\" : mesure endommagée ignorée à la ligne 2 (";
        assert!(french[0].starts_with(start), "{french:?}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn exclude_delete_export_never_leaks_car_id() {
        let base = temp_base("export");
        let vin = "1FBSS31S9XHA99999";
        save_curve(&base, vin, fuel_config()).unwrap();
        let o1 = Observation::new(
            "anc",
            ObservationKind::Absolute {
                x: 0.5,
                y_obs: 0.0,
                y_unit: Some("C".to_string()),
                stats: RecordStats {
                    sigma: Some(0.05),
                    x_unit: Some("V".to_string()),
                    ..RecordStats::default()
                },
            },
        );
        let o2 = Observation::new(
            "anc",
            ObservationKind::Absolute {
                x: 4.5,
                y_obs: 100.0,
                y_unit: Some("C".to_string()),
                stats: RecordStats {
                    sigma: Some(0.05),
                    x_unit: Some("V".to_string()),
                    ..RecordStats::default()
                },
            },
        );
        append_observations(&base, vin, "fuel_level", &[o1.clone(), o2.clone()]).unwrap();
        write_raw_drive(
            &base,
            vin,
            "fuel_level",
            1,
            &[DriveSample {
                t_s: 0.0,
                x: 50.0,
                speed_kmh: 40.0,
                integral: 0.0,
            }],
        )
        .unwrap();

        assert!(set_observation_excluded(&base, vin, "fuel_level", &o1.id, true).unwrap());
        let (obs, _) = read_observations(&base, vin, "fuel_level");
        assert!(obs[0].excluded);
        assert!(!obs[1].excluded);

        let exported = export_curve_json(&base, vin, "fuel_level", true).unwrap();
        assert!(!exported.contains(vin));
        assert!(exported.contains("rawDrives"));
        let jsonl = export_curve_jsonl(&base, vin, "fuel_level").unwrap();
        assert!(!jsonl.contains(vin));
        assert_eq!(jsonl.lines().count(), 2);

        assert!(delete_observation(&base, vin, "fuel_level", &o1.id).unwrap());
        let (obs2, _) = read_observations(&base, vin, "fuel_level");
        assert_eq!(obs2.len(), 1);
        assert_eq!(obs2[0].id, o2.id);

        clear_observations(&base, vin, "fuel_level").unwrap();
        let (obs3, _) = read_observations(&base, vin, "fuel_level");
        assert!(obs3.is_empty());
        assert!(!curve_dir(&base, vin, "fuel_level").join("raw").exists());

        delete_curve(&base, vin, "fuel_level").unwrap();
        assert!(list_curves(&base, vin).0.is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn only_absolute_and_relative_records_are_read() {
        let base = temp_base("two-types");
        let car = "van";
        save_curve(&base, car, fuel_config()).unwrap();
        let dir = curve_dir(&base, car, "fuel_level");
        let lines = [
            r#"{"id":"a","type":"absolute","x":40.0,"yObs":50.0}"#,
            r#"{"id":"r","type":"relative","xStart":40.0,"xEnd":60.0,"deltaObs":12.0,"drive":2}"#,
            // Older types are not read and not converted.
            r#"{"id":"o1","type":"anchor","x":40.0,"yObs":50.0,"sigma":0.1}"#,
            r#"{"id":"o2","type":"step","xStart":1.0,"xEnd":2.0,"deltaObs":3.0,"sigma":0.1}"#,
            r#"{"id":"o3","type":"settled_stop","drive":1,"tS":1.0,"x":1.0,"sdX":0.1,"n":5,"durationS":10.0,"sRaw":0.1,"mad":0.1,"range":0.1}"#,
            r#"{"id":"o4","type":"driving_snippet","drive":1,"startsAfterJump":false,"gap":0.0,"durationS":1.0,"nTrusted":1,"points":[]}"#,
            // A required value is missing.
            r#"{"id":"m","type":"relative","xStart":40.0,"xEnd":60.0}"#,
        ];
        fs::write(
            dir.join("observations.jsonl"),
            lines.join(
                "
",
            ) + "
",
        )
        .unwrap();
        let (obs, warnings) = read_observations(&base, car, "fuel_level");
        assert_eq!(obs.len(), 2, "{obs:?}");
        assert_eq!(warnings.len(), 5, "{warnings:?}");
        assert!(matches!(obs[0].kind, ObservationKind::Absolute { x, .. } if x == 40.0));
        assert_eq!(obs[1].kind.drive(), Some(2));
        // Changing another record keeps the lines that are not read as they are.
        assert!(set_observation_excluded(&base, car, "fuel_level", "a", true).unwrap());
        let text = fs::read_to_string(dir.join("observations.jsonl")).unwrap();
        for line in &lines[2..] {
            assert!(text.contains(line), "{text}");
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn defaults_use_the_garage_fuel_sender_points_for_the_span() {
        let rec = |x: f64| {
            Observation::new(
                "anc",
                ObservationKind::Absolute {
                    x,
                    y_obs: x,
                    y_unit: None,
                    stats: RecordStats::default(),
                },
            )
        };
        let records = vec![rec(20.0), rec(60.0)];
        // Observed span 40.
        let d = RecordDefaults::for_records(&records, None);
        assert!((d.error_floor - 0.2).abs() < 1e-12, "{}", d.error_floor);
        // Both Garage points: span 90.
        let d = RecordDefaults::for_records(&records, Some((5.0, 95.0)));
        assert!((d.error_floor - 0.45).abs() < 1e-12, "{}", d.error_floor);
        // No span: 100.
        let d = RecordDefaults::for_records(&[rec(20.0)], None);
        assert!((d.error_floor - 0.5).abs() < 1e-12, "{}", d.error_floor);
    }

    #[test]
    fn store_limit_stops_growth_without_deleting_data() {
        let base = temp_base("limit");
        let car = "big-car";
        save_curve(&base, car, fuel_config()).unwrap();
        // Pre-fill just under 8 MiB with a dummy file inside the car folder.
        let filler = curve_dir(&base, car, "fuel_level").join("raw");
        fs::create_dir_all(&filler).unwrap();
        let big = vec![b'x'; (STORE_LIMIT_BYTES - 10) as usize];
        fs::write(filler.join("drive-0001.jsonl"), &big).unwrap();

        let obs = Observation::new(
            "anc",
            ObservationKind::Absolute {
                x: 50.0,
                y_obs: 50.0,
                y_unit: Some("%".to_string()),
                stats: RecordStats {
                    sigma: Some(0.5),
                    x_unit: Some("%".to_string()),
                    ..RecordStats::default()
                },
            },
        );
        let err = append_observations(&base, car, "fuel_level", &[obs]).unwrap_err();
        assert!(err.contains("limit"));
        assert!(filler.join("drive-0001.jsonl").exists());
        let _ = fs::remove_dir_all(&base);
    }
}
