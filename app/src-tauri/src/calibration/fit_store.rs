//! Curve fitting orchestration, proposal storage, `TripEnded` trigger action,
//! and safe apply/rollback of the `lookupTables` of a car.
//!
//! The interface holds the garage and writes `garage.json`, a moment after a
//! change. So the car comes from the interface here, and a new table goes back
//! to it: written into the file from this side, either the table or a change
//! that was not saved yet would be lost.

use std::fs;
use std::path::{Path, PathBuf};

use caruspex_analysis::curve_fit::fit::{
    AnchorObs, DrivingObs, FitInput, FitMethod, FitResult, Monotonic, StepObs, StopObs,
    available_methods, solve_curve,
};
use caruspex_analysis::curve_fit::observe::TrustedRange;
use caruspex_analysis::curve_fit::solver::Point;
use serde::{Deserialize, Serialize};

use crate::calibration::store::{
    CurveConfig, Observation, ObservationKind, curve_configs, curve_dir, folder, read_curve,
    read_observations,
};
use crate::garage::{self, GarageCar};
use crate::settings::write_atomically;
use crate::worker::triggers::{Source, TripEnded};

/// Serializable curve point for UI plotting.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredCurvePoint {
    pub x: f64,
    pub y: f64,
    pub sd_y: f64,
    pub visited: bool,
}

/// Serializable reliability breakdown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct StoredReliability {
    pub score: f64,
    pub coverage_factor: f64,
    pub precision_factor: f64,
    pub repeat_factor: f64,
    pub visited_fraction: f64,
    pub bottom_gap: f64,
    pub top_gap: f64,
    pub largest_interior_gap: f64,
    pub uncertainty: f64,
    pub repeated_fraction: f64,
    pub fill_chains: usize,
}

/// Proposed curve saved to `calibration/<car>/<curve>/proposal.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredProposal {
    pub method_used: String,
    pub table: Vec<[f64; 2]>,
    pub curve_points: Vec<StoredCurvePoint>,
    pub reliability: StoredReliability,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_capacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity_sd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity_disagreement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chi2_per_dof: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rms: Option<f64>,
    pub visited: Vec<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trusted_range: Option<[f64; 2]>,
    pub same_unit: bool,
    pub warnings: Vec<String>,
    pub observation_count: usize,
}

/// Backup of the car's `lookupTables[curve]` taken before applying a proposal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreviousTableBackup {
    pub had_table: bool,
    pub points: Vec<[f64; 2]>,
    /// The table that calibration wrote last. When the table in `garage.json`
    /// differs from it, the table was edited by hand after it was applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied: Option<Vec<[f64; 2]>>,
}

/// Full fit & apply status returned to the Calibration tab.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurveFitStatus {
    pub fit: bool,
    pub available_methods: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_table: Option<Vec<[f64; 2]>>,
    pub has_previous_table: bool,
    pub previous_had_table: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal: Option<StoredProposal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// Set when this curve was applied, is a fuel curve, and 012F is not read
    /// through it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_in_effect: Option<FuelCurveNotInEffect>,
}

/// Why an applied fuel curve does not feed the fuel level 012F.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FuelCurveNotInEffect {
    /// "standIn": a stand-in of the owner for 012F reads another value.
    /// "otherCurve": another applied fuel curve of the car feeds 012F.
    /// "noTable": the table of the curve is no longer in the Garage.
    /// "sensor": the sensor of the curve cannot be read as the source of 012F.
    /// "off": the sensor of the curve is switched off for this car.
    /// "unavailable": the sensor of the curve is not available to read.
    pub reason: String,
    /// The stand-in or the other curve, for the reasons that name one.
    pub detail: String,
}

impl FuelCurveNotInEffect {
    pub(crate) fn new(reason: &str, detail: impl Into<String>) -> Self {
        Self {
            reason: reason.to_string(),
            detail: detail.into(),
        }
    }
}

fn proposal_path(base: &Path, car: &str, curve_name: &str) -> PathBuf {
    curve_dir(base, car, curve_name).join("proposal.json")
}

fn previous_table_path(base: &Path, car: &str, curve_name: &str) -> PathBuf {
    curve_dir(base, car, curve_name).join("previous_table.json")
}

fn read_proposal(base: &Path, car: &str, curve_name: &str) -> Option<StoredProposal> {
    let text = fs::read_to_string(proposal_path(base, car, curve_name)).ok()?;
    serde_json::from_str(&text).ok()
}

fn read_previous_backup(base: &Path, car: &str, curve_name: &str) -> Option<PreviousTableBackup> {
    let text = fs::read_to_string(previous_table_path(base, car, curve_name)).ok()?;
    serde_json::from_str(&text).ok()
}

fn build_fit_input(
    cfg: &CurveConfig,
    observations: &[Observation],
    tank_litres: Option<f64>,
    method: FitMethod,
) -> FitInput {
    let same_unit =
        cfg.x.unit.is_empty() || cfg.output_unit.is_empty() || cfg.x.unit == cfg.output_unit;
    let sensor_limits = if cfg.x.unit == "%" || (cfg.x.unit.is_empty() && same_unit) {
        Some((0.0, 100.0))
    } else {
        None
    };
    let trusted_range = cfg
        .trusted_range
        .map(|[min, max]| TrustedRange { min, max });
    let monotonic = match cfg.monotonic.as_str() {
        "decreasing" => Monotonic::Decreasing,
        "none" => Monotonic::None,
        _ => Monotonic::Increasing,
    };
    let (capacity, capacity_fixed) = match &cfg.capacity {
        Some(c) if c.source == "tankLitres" => (tank_litres.or(c.value), c.fixed),
        Some(c) => (c.value, c.fixed),
        None => (None, false),
    };

    let mut anchors = Vec::new();
    let mut steps = Vec::new();
    let mut drives = Vec::new();
    let mut stops = Vec::new();

    for obs in observations {
        if obs.excluded {
            continue;
        }
        match &obs.kind {
            ObservationKind::Anchor {
                x, y_obs, sigma, ..
            } => anchors.push(AnchorObs {
                x: *x,
                y_obs: *y_obs,
                sigma: *sigma,
            }),
            ObservationKind::Step {
                x_start,
                x_end,
                delta_obs,
                sigma,
                ..
            } => steps.push(StepObs {
                x_start: *x_start,
                x_end: *x_end,
                delta_obs: *delta_obs,
                sigma: *sigma,
            }),
            ObservationKind::DrivingSnippet {
                starts_after_jump,
                gap,
                points,
                ..
            } => {
                let pts: Vec<Point> = points
                    .iter()
                    .map(|p| Point {
                        l: p.x,
                        f: p.integral,
                        sd: p.sd_x,
                    })
                    .collect();
                if !pts.is_empty() {
                    drives.push(DrivingObs {
                        id: obs.id.clone(),
                        starts_after_jump: *starts_after_jump,
                        gap: *gap,
                        points: pts,
                    });
                }
            }
            ObservationKind::SettledStop {
                drive,
                x,
                sd_x,
                integral,
                ..
            } => stops.push(StopObs {
                drive: *drive,
                x: *x,
                sd_x: *sd_x,
                integral: *integral,
            }),
        }
    }

    let output_is_percent = cfg.output_unit.trim() == "%";
    let rate_direction = cfg.rate.as_ref().map(|r| r.direction).unwrap_or(-1);
    FitInput {
        trusted_range,
        sensor_limits,
        same_unit,
        output_is_percent,
        rate_direction,
        monotonic,
        capacity,
        capacity_fixed,
        method,
        anchors,
        steps,
        drives,
        stops,
    }
}

fn to_stored_proposal(res: &FitResult, obs_count: usize) -> StoredProposal {
    StoredProposal {
        method_used: res.method_used.as_str().to_string(),
        table: res.table.iter().map(|&(x, y)| [x, y]).collect(),
        curve_points: res
            .curve_points
            .iter()
            .map(|p| StoredCurvePoint {
                x: p.x,
                y: p.y,
                sd_y: p.sd_y,
                visited: p.visited,
            })
            .collect(),
        reliability: StoredReliability {
            score: res.reliability.score,
            coverage_factor: res.reliability.coverage_factor,
            precision_factor: res.reliability.precision_factor,
            repeat_factor: res.reliability.repeat_factor,
            visited_fraction: res.reliability.visited_fraction,
            bottom_gap: res.reliability.bottom_gap,
            top_gap: res.reliability.top_gap,
            largest_interior_gap: res.reliability.largest_interior_gap,
            uncertainty: res.reliability.uncertainty,
            repeated_fraction: res.reliability.repeated_fraction,
            fill_chains: res.reliability.fill_chains,
        },
        estimated_capacity: res.estimated_capacity,
        capacity_sd: res.capacity_sd,
        capacity_disagreement: res.capacity_disagreement.clone(),
        chi2_per_dof: res.chi2_per_dof,
        rms: res.rms,
        visited: res.visited.iter().map(|&(a, b)| [a, b]).collect(),
        trusted_range: res.trusted_range.map(|r| [r.min, r.max]),
        same_unit: res.same_unit,
        warnings: res.warnings.clone(),
        observation_count: obs_count,
    }
}

/// The car as `garage.json` has it, for the worker. A command gets the car
/// from the interface instead.
pub(crate) fn stored_car(garage_path: &Path, car_id: &str) -> Option<GarageCar> {
    if car_id.is_empty() {
        return None;
    }
    let cars = garage::load(garage_path).ok()?;
    cars.into_iter().find(|c| c.id == car_id || c.vin == car_id)
}

/// Whether this curve was applied and not rolled back.
fn was_applied(base: &Path, car_id: &str, curve_name: &str) -> bool {
    previous_table_path(base, car_id, curve_name).exists()
}

/// Read the current fit status, active table, backup flag, and pending proposal.
pub(crate) fn fit_state(
    garage_path: &Path,
    car_id: &str,
    car: Option<&GarageCar>,
    curve_name: &str,
) -> Result<CurveFitStatus, String> {
    let base = folder(garage_path);
    let (cfg_opt, _) = read_curve(&base, car_id, curve_name);
    let cfg = cfg_opt.ok_or_else(|| format!("Curve '{curve_name}' not found."))?;
    let (observations, _) = read_observations(&base, car_id, curve_name);
    let tank_litres = car.and_then(|c| c.tank_litres);
    let active_table = car.and_then(|c| c.lookup_tables.get(curve_name).cloned());

    let input = build_fit_input(&cfg, &observations, tank_litres, FitMethod::Auto);
    let methods: Vec<String> = available_methods(&input)
        .into_iter()
        .map(|m| m.as_str().to_string())
        .collect();
    let backup = read_previous_backup(&base, car_id, curve_name);
    let proposal = read_proposal(&base, car_id, curve_name);
    let not_in_effect = stored_not_in_effect(&base, car_id, car, curve_name);

    Ok(CurveFitStatus {
        fit: cfg.fit,
        available_methods: methods,
        active_table,
        has_previous_table: backup.is_some(),
        previous_had_table: backup.as_ref().is_some_and(|b| b.had_table),
        proposal,
        last_error: None,
        not_in_effect,
    })
}

/// Why an applied fuel curve does not feed 012F, as far as the stored data
/// of the car shows it. The worker adds the reasons that only it knows
/// (calibration_fit_state in commands.rs).
pub(crate) fn stored_not_in_effect(
    base: &Path,
    car_id: &str,
    car: Option<&GarageCar>,
    curve_name: &str,
) -> Option<FuelCurveNotInEffect> {
    if !is_applied_fuel_curve(base, car_id, car, curve_name) {
        return None;
    }
    let car = car?;
    if !has_table(car, curve_name) {
        return Some(FuelCurveNotInEffect::new("noTable", ""));
    }
    let used = applied_fuel_curve(base, car_id, car)?;
    if used.name != curve_name {
        return Some(FuelCurveNotInEffect::new("otherCurve", used.name));
    }
    let stand_in = conflicting_user_stand_in(car, &used)?;
    Some(FuelCurveNotInEffect::new("standIn", stand_in))
}

/// Whether this curve is an applied fuel curve of the car: it was applied
/// and not rolled back, and it corrects the fuel level 012F.
pub(crate) fn is_applied_fuel_curve(
    base: &Path,
    car_id: &str,
    car: Option<&GarageCar>,
    curve_name: &str,
) -> bool {
    was_applied(base, car_id, curve_name)
        && read_curve(base, car_id, curve_name)
            .0
            .is_some_and(|cfg| is_fuel_curve(&cfg, car))
}

/// Run the pure-Rust solver on stored observations and persist `proposal.json`.
pub(crate) fn calculate_now(
    garage_path: &Path,
    car_id: &str,
    car: Option<&GarageCar>,
    curve_name: &str,
    method: Option<&str>,
) -> Result<CurveFitStatus, String> {
    let base = folder(garage_path);
    let (cfg_opt, _) = read_curve(&base, car_id, curve_name);
    let cfg = cfg_opt.ok_or_else(|| format!("Curve '{curve_name}' not found."))?;
    let (observations, _) = read_observations(&base, car_id, curve_name);
    let tank_litres = car.and_then(|c| c.tank_litres);

    let fit_method = match method {
        Some(m) if !m.is_empty() => {
            FitMethod::parse(m).ok_or_else(|| format!("Unknown calculation method: {m}"))?
        }
        _ => FitMethod::Auto,
    };
    let active_obs = observations.iter().filter(|o| !o.excluded).count();
    let input = build_fit_input(&cfg, &observations, tank_litres, fit_method);
    let fitted = solve_curve(&input)?;
    let proposal = to_stored_proposal(&fitted, active_obs);

    let changing = crate::calibration::store::changing();
    // Deleted while the curve was calculated: nothing of it comes back.
    if !crate::calibration::store::has_curve(&base, car_id, curve_name) {
        return Err(format!("Curve '{curve_name}' not found."));
    }
    let json = serde_json::to_string_pretty(&proposal)
        .map_err(|e| format!("Cannot serialize proposal: {e}"))?;
    write_atomically(&proposal_path(&base, car_id, curve_name), json.as_bytes())?;
    drop(changing);

    fit_state(garage_path, car_id, car, curve_name)
}

/// Key of the value that reads the standard fuel level 012F for an applied
/// fuel curve whose sensor is 012F itself. Outside the key ranges of the
/// packs, OBDb and imported values.
pub(crate) const FUEL_012F_READER_KEY: i32 = 0x0070_0000;

/// A fuel curve that was applied and not rolled back, and the sensor it reads.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AppliedFuelCurve {
    pub name: String,
    pub sensor: crate::calibration::store::SensorRef,
}

fn normalized_request(request: &str) -> String {
    let up = request.trim().to_ascii_uppercase();
    match up.strip_prefix("01") {
        Some(rest) if rest.len() == 2 => rest.to_string(),
        _ => up,
    }
}

fn is_standard_fuel_level(sensor: &crate::calibration::store::SensorRef) -> bool {
    sensor.pack.is_empty() && normalized_request(&sensor.request) == "2F"
}

/// Whether the curve corrects the fuel level that 012F shows: its output is a
/// percentage, and its sensor is the standard fuel level, the fuel source
/// stored for the car, or the curve is the fuel level preset.
fn is_fuel_curve(cfg: &CurveConfig, car: Option<&GarageCar>) -> bool {
    let out = cfg.output_unit.trim();
    if !out.is_empty() && out != "%" {
        return false;
    }
    if cfg.name == "fuel_level" || is_standard_fuel_level(&cfg.x) {
        return true;
    }
    car.and_then(|c| c.fuel_source.as_ref()).is_some_and(|fs| {
        !fs.request.trim().is_empty()
            && normalized_request(&fs.request) == normalized_request(&cfg.x.request)
            && (fs.header.is_empty()
                || cfg.x.header.is_empty()
                || fs.header.eq_ignore_ascii_case(&cfg.x.header))
            && (fs.pack.is_empty() || cfg.x.pack.is_empty() || fs.pack == cfg.x.pack)
    })
}

fn has_table(car: &GarageCar, curve_name: &str) -> bool {
    car.lookup_tables
        .get(curve_name)
        .is_some_and(|t| t.len() >= 2)
}

/// The applied fuel curve of a car, if one was applied and not rolled back
/// and the car still has its table.
pub(crate) fn applied_fuel_curve(
    base: &Path,
    car_id: &str,
    car: &GarageCar,
) -> Option<AppliedFuelCurve> {
    if car_id.is_empty() {
        return None;
    }
    curve_configs(base, car_id)
        .into_iter()
        .filter(|c| {
            is_fuel_curve(c, Some(car))
                && was_applied(base, car_id, &c.name)
                && has_table(car, &c.name)
        })
        .min_by(|a, b| {
            let order = |c: &CurveConfig| c.name != "fuel_level";
            order(a).cmp(&order(b)).then_with(|| a.name.cmp(&b.name))
        })
        .map(|c| AppliedFuelCurve {
            name: c.name,
            sensor: c.x,
        })
}

/// Whether a stored stand-in reference (`pack|...` or `own|...`) reads the
/// sensor of a curve.
fn stand_in_reads_sensor(value: &str, sensor: &crate::calibration::store::SensorRef) -> bool {
    let parts: Vec<&str> = value.split('|').collect();
    let (pack, header, request, name) = match parts.first().copied() {
        Some("pack") if parts.len() >= 5 => (parts[1], parts[2], parts[3], parts[4..].join("|")),
        Some("own") if parts.len() >= 4 => ("", parts[1], parts[2], parts[3..].join("|")),
        _ => return false,
    };
    if !request.trim().is_empty() || !sensor.request.trim().is_empty() {
        if normalized_request(request) != normalized_request(&sensor.request) {
            return false;
        }
        if !header.is_empty()
            && !sensor.header.is_empty()
            && !header.eq_ignore_ascii_case(&sensor.header)
        {
            return false;
        }
        if !pack.is_empty() && !sensor.pack.is_empty() && pack != sensor.pack {
            return false;
        }
        return true;
    }
    name.trim().eq_ignore_ascii_case(sensor.name.trim())
}

/// The stand-in for 012F that the owner made for this car, if it reads a
/// different value than the sensor of `curve`. Using the curve would replace
/// what that stand-in shows, so applying is refused instead.
pub(crate) fn conflicting_user_stand_in(
    car: &GarageCar,
    curve: &AppliedFuelCurve,
) -> Option<String> {
    let own = car.own_values.as_ref()?;
    own.stand_ins
        .iter()
        .find(|s| s.pid == 0x2F && !stand_in_reads_sensor(&s.value, &curve.sensor))
        .map(|s| s.value.clone())
}

/// Why applying `curve_name` to this car is refused, if it is.
pub(super) fn apply_refusal(
    base: &Path,
    car_id: &str,
    car: &GarageCar,
    curve_name: &str,
) -> Option<String> {
    let cfg = read_curve(base, car_id, curve_name).0?;
    if !is_fuel_curve(&cfg, Some(car)) {
        return None;
    }
    let curve = AppliedFuelCurve {
        name: cfg.name,
        sensor: cfg.x,
    };
    let value = conflicting_user_stand_in(car, &curve)?;
    Some(format!(
        "This car has its own stand-in for the fuel level (012F), '{value}', which reads a different value than the sensor of this curve. Using the curve would replace what that stand-in shows. Remove that stand-in first, or change it to read the curve's sensor."
    ))
}

/// The value of a sorted table at `x`, as `INTERP(x:'name')` gives it:
/// linear between the points around `x`, and the `y` of the nearest end
/// outside the table.
pub(crate) fn interpolate(points: &[[f64; 2]], x: f64) -> f64 {
    if points.is_empty() {
        return x;
    }
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let first = sorted[0];
    let last = sorted[sorted.len() - 1];
    if x <= first[0] {
        return first[1];
    }
    if x >= last[0] {
        return last[1];
    }
    let upper = sorted.partition_point(|p| p[0] < x);
    let [x0, y0] = sorted[upper - 1];
    let [x1, y1] = sorted[upper];
    if x == x0 {
        return y0;
    }
    y0 + (x - x0) * (y1 - y0) / (x1 - x0)
}

/// What the interface gets ready: the change waits for the garage to be saved.
#[cfg(test)]
pub(crate) fn apply_proposal(
    garage_path: &Path,
    car_id: &str,
    car: &mut GarageCar,
    curve_name: &str,
) -> Result<CurveFitStatus, String> {
    take_prepared(
        garage_path,
        car_id,
        car,
        curve_name,
        super::table_change::Action::Apply,
    )
}

#[cfg(test)]
fn take_prepared(
    garage_path: &Path,
    car_id: &str,
    car: &mut GarageCar,
    curve_name: &str,
    action: super::table_change::Action,
) -> Result<CurveFitStatus, String> {
    let p = super::table_change::prepare(garage_path, car_id, Some(car), curve_name, action, None)?;
    if p.conflict {
        return Err(format!("The table '{curve_name}' was edited by hand."));
    }
    match p.after {
        Some(table) => {
            car.lookup_tables.insert(curve_name.to_string(), table);
        }
        None => {
            car.lookup_tables.remove(curve_name);
        }
    }
    car.lookup_tables.extend(p.copies);
    fit_state(garage_path, car_id, Some(car), curve_name)
}

/// The interface saves the garage with the prepared change of this curve.
#[cfg(test)]
pub(crate) fn save_prepared(
    garage_path: &Path,
    cars: &[GarageCar],
    car_id: &str,
    curve_name: &str,
) -> Result<(), String> {
    let dir = curve_dir(&folder(garage_path), car_id, curve_name);
    let text =
        fs::read_to_string(dir.join(super::table_change::JOURNAL)).map_err(|e| e.to_string())?;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let change: super::table_change::ChangeRef =
        serde_json::from_value(value["change"].clone()).map_err(|e| e.to_string())?;
    super::table_change::save_garage(garage_path, cars, Some(&change))
}

/// Discard the pending proposal without touching the tables of the car.
pub(crate) fn discard_proposal(
    garage_path: &Path,
    car_id: &str,
    car: Option<&GarageCar>,
    curve_name: &str,
) -> Result<CurveFitStatus, String> {
    let base = folder(garage_path);
    let path = proposal_path(&base, car_id, curve_name);
    let changing = crate::calibration::store::changing();
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("Cannot remove proposal: {e}"))?;
    }
    drop(changing);
    fit_state(garage_path, car_id, car, curve_name)
}

/// Restore the table backed up before the last apply.
#[cfg(test)]
pub(crate) fn rollback_table(
    garage_path: &Path,
    car_id: &str,
    car: &mut GarageCar,
    curve_name: &str,
) -> Result<CurveFitStatus, String> {
    take_prepared(
        garage_path,
        car_id,
        car,
        curve_name,
        super::table_change::Action::Restore,
    )
}

/// Whether a trip has a curve to calculate at its end: one of a real car in
/// the garage, with a curve that has this switched on.
pub(crate) fn wants_fit(ended: &TripEnded, base: &Path) -> bool {
    ended.source == Source::Vehicle
        && !ended.car.is_empty()
        && curve_configs(base, &ended.car).iter().any(|c| c.fit)
}

/// The action registered in `worker::triggers` for the end of a trip. Runs on
/// a background thread.
pub(crate) fn on_trip_ended(car_id: &str, base: &Path) -> Result<(), String> {
    let garage_path = base.with_file_name("garage.json");
    let cars = garage::load(&garage_path)?;
    // Removed from the garage in the meantime.
    let Some(car) = cars.iter().find(|c| c.id == car_id || c.vin == car_id) else {
        return Ok(());
    };
    for curve in curve_configs(base, car_id) {
        if !curve.fit {
            continue;
        }
        // Best-effort per curve: insufficient data is expected on early trips.
        let _ = calculate_now(&garage_path, car_id, Some(car), &curve.name, None);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calibration::store::{
        CollectorModes, SensorRef, StoredBlockPoint, StoredSlosh, append_observations, save_curve,
    };
    use caruspex_record::{EquationValues, LookupTables, TorqueEquation};

    #[test]
    fn a_stand_in_added_after_apply_is_reported_as_not_in_effect() {
        let dir = temp_dir("not-in-effect");
        let gpath = dir.join("garage.json");
        let (cars, _) = garage::parse(r#"{"cars":[{"id":"VAN1","name":"Van"}]}"#);
        garage::save(&gpath, &cars).unwrap();
        let car = cars[0].id.clone();
        let base = folder(&gpath);
        save_curve(
            &base,
            &car,
            fuel_curve("fuel_level", "obdb-ford", "2216C1", "C410F1"),
        )
        .unwrap();
        assert!(not_in_effect(&gpath, &car, "fuel_level").is_none());
        write_proposal(&base, &car, "fuel_level");
        apply(&gpath, &car, "fuel_level").unwrap();
        assert_eq!(state(&gpath, &car, "fuel_level").not_in_effect, None);

        let tables = garage::load(&gpath).unwrap()[0].lookup_tables.clone();
        // The owner adds a stand-in for 012F that reads another value.
        let (mut cars, _) = garage::parse(
            r#"{"cars":[{"id":"VAN1","name":"Van","ownValues":{"standIns":[{"pid":47,"value":"own||2216C2|Smoothed fuel","always":true}]}}]}"#,
        );
        cars[0].lookup_tables = tables.clone();
        garage::save(&gpath, &cars).unwrap();
        let why = state(&gpath, &car, "fuel_level")
            .not_in_effect
            .expect("reported");
        assert_eq!(why.reason, "standIn");
        assert_eq!(why.detail, "own||2216C2|Smoothed fuel");

        // A stand-in that reads the curve's sensor does not take 012F away.
        let (mut cars, _) = garage::parse(
            r#"{"cars":[{"id":"VAN1","name":"Van","ownValues":{"standIns":[{"pid":47,"value":"pack|obdb-ford|C410F1|2216C1|Fuel","always":true}]}}]}"#,
        );
        cars[0].lookup_tables = tables.clone();
        garage::save(&gpath, &cars).unwrap();
        assert_eq!(not_in_effect(&gpath, &car, "fuel_level"), None);

        // The table removed from the Garage while the curve counts as applied.
        cars[0].lookup_tables.remove("fuel_level");
        garage::save(&gpath, &cars).unwrap();
        assert_eq!(
            not_in_effect(&gpath, &car, "fuel_level").map(|w| w.reason),
            Some("noTable".to_string())
        );

        rollback(&gpath, &car, "fuel_level").unwrap();
        assert_eq!(not_in_effect(&gpath, &car, "fuel_level"), None);
        let _ = fs::remove_dir_all(&dir);
    }

    /// What the interface does with a new table: it takes it into its garage
    /// and saves the garage.
    fn changed(
        gpath: &Path,
        car_id: &str,
        action: crate::calibration::table_change::Action,
        curve: &str,
    ) -> Result<CurveFitStatus, String> {
        let mut cars = garage::load(gpath)?;
        let at = cars.iter().position(|c| c.id == car_id).expect("car");
        let before = cars[at].lookup_tables.clone();
        take_prepared(gpath, car_id, &mut cars[at], curve, action)?;
        assert_eq!(
            garage::load(gpath)?[at].lookup_tables,
            before,
            "only the interface writes garage.json"
        );
        save_prepared(gpath, &cars, car_id, curve)?;
        fit_state(gpath, car_id, Some(&cars[at]), curve)
    }

    fn apply(gpath: &Path, car: &str, curve: &str) -> Result<CurveFitStatus, String> {
        changed(
            gpath,
            car,
            crate::calibration::table_change::Action::Apply,
            curve,
        )
    }

    fn rollback(gpath: &Path, car: &str, curve: &str) -> Result<CurveFitStatus, String> {
        changed(
            gpath,
            car,
            crate::calibration::table_change::Action::Restore,
            curve,
        )
    }

    fn state(gpath: &Path, car: &str, curve: &str) -> CurveFitStatus {
        fit_state(gpath, car, stored_car(gpath, car).as_ref(), curve).unwrap()
    }

    fn calculate(gpath: &Path, car: &str, curve: &str, method: Option<&str>) -> CurveFitStatus {
        calculate_now(gpath, car, stored_car(gpath, car).as_ref(), curve, method).unwrap()
    }

    fn applied(gpath: &Path, car: &str) -> Option<AppliedFuelCurve> {
        applied_fuel_curve(&folder(gpath), car, &stored_car(gpath, car)?)
    }

    fn not_in_effect(gpath: &Path, car: &str, curve: &str) -> Option<FuelCurveNotInEffect> {
        stored_not_in_effect(&folder(gpath), car, stored_car(gpath, car).as_ref(), curve)
    }

    struct EmptyVals;
    impl EquationValues for EmptyVals {
        fn baro_psi(&self) -> Option<f64> {
            None
        }
        fn named(&self, _: &str) -> Option<caruspex_record::EquationValue> {
            None
        }
        fn by_pid(&self, _: &str) -> Option<caruspex_record::EquationValue> {
            None
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("caruspex-cal-fit-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn calculate_apply_interp_passthrough_and_rollback() {
        let dir = temp_dir("apply-rollback");
        let gpath = dir.join("garage.json");
        let (cars, _) = garage::parse(
            r#"{"cars":[{"id":"VAN1","name":"Van","tankLitres":132.0,"lookupTables":{"fuel_level":[[0,0],[100,100]]}}]}"#,
        );
        garage::save(&gpath, &cars).unwrap();
        // The garage gives a car without a VIN its own car-<hex> id.
        let car_id = cars[0].id.as_str();

        let base = folder(&gpath);
        let cfg = CurveConfig {
            name: "fuel_level".to_string(),
            x: SensorRef {
                pack: String::new(),
                request: "012F".to_string(),
                header: String::new(),
                name: "Fuel".to_string(),
                unit: "%".to_string(),
            },
            rate: None,
            capacity: None,
            trusted_range: Some([0.0, 95.0]),
            collectors: CollectorModes {
                integrated_rate: true,
                measured_steps: false,
                reference_points: false,
            },
            output_unit: "%".to_string(),
            monotonic: "increasing".to_string(),
            collect: false,
            raw_capture: false,
            fit: true,
        };
        save_curve(&base, car_id, cfg).unwrap();

        // Add nonlinear synthetic driving observations: true = (L/100)^2 * 100, tank 100 L
        let true_pct = |l: f64| (l / 100.0).powi(2) * 100.0;
        for (i, &(start_l, end_l)) in [(92.0, 50.0), (88.0, 35.0), (65.0, 10.0)]
            .iter()
            .enumerate()
        {
            let mut pts = Vec::new();
            let f0 = true_pct(start_l);
            for k in 0..=10 {
                let l = start_l + (end_l - start_l) * (k as f64 / 10.0);
                pts.push(StoredBlockPoint {
                    t_s: (k * 30) as f64,
                    x: l,
                    integral: f0 - true_pct(l),
                    sd_x: 0.5,
                    n: 30,
                    dt_s: 30.0,
                    s_raw: 0.4,
                    mad: 0.3,
                    r1: Some(0.1),
                    s_sub: 0.2,
                    range: 1.0,
                    v_min: 40.0,
                    a_max: 0.2,
                });
            }
            let obs = Observation {
                id: format!("drv-{i}"),
                excluded: false,
                kind: ObservationKind::DrivingSnippet {
                    drive: (i + 1) as u64,
                    starts_after_jump: true,
                    gap: 0.0,
                    duration_s: 300.0,
                    n_trusted: pts.len(),
                    points: pts,
                    slosh: StoredSlosh::default(),
                    tau_int: 1.0,
                    x_unit: "%".to_string(),
                    integral_unit: "L".to_string(),
                },
            };
            append_observations(&base, car_id, "fuel_level", &[obs]).unwrap();
        }

        // Calculate proposal
        let st = calculate(&gpath, car_id, "fuel_level", None);
        let prop = st.proposal.expect("proposal must exist");
        assert_eq!(prop.table.first(), Some(&[0.0, 0.0]));
        assert_eq!(prop.table.last(), Some(&[100.0, 100.0]));

        // Apply proposal and verify INTERP evaluates below, inside, and above [0, 95]
        let st2 = apply(&gpath, car_id, "fuel_level").unwrap();
        assert!(st2.proposal.is_none());
        assert!(st2.has_previous_table);
        assert!(st2.previous_had_table);
        let active = st2.active_table.expect("active table");
        let mut lt = LookupTables::new();
        lt.insert("fuel_level".to_string(), active);
        let eq = TorqueEquation::new("INTERP(A:'fuel_level')");
        assert!(eq.ok(), "{}", eq.error());
        // The recorded data end at 92. Above them the fuel curve is the
        // identity up to (100, 100); inside the recorded data it is corrected.
        let v98 = eq
            .value_with_tables(&[98], &EmptyVals, None, 0, 0.0, &lt)
            .unwrap()
            .number()
            .unwrap();
        let v100 = eq
            .value_with_tables(&[100], &EmptyVals, None, 0, 0.0, &lt)
            .unwrap()
            .number()
            .unwrap();
        let v95 = eq
            .value_with_tables(&[95], &EmptyVals, None, 0, 0.0, &lt)
            .unwrap()
            .number()
            .unwrap();
        assert!(v95 < v98 && v98 < 100.0, "v95={v95} v98={v98}");
        assert!(
            (v98 - 98.0).abs() < 1e-3,
            "v98={v98} is outside the recorded data"
        );
        let v50 = eq
            .value_with_tables(&[50], &EmptyVals, None, 0, 0.0, &lt)
            .unwrap()
            .number()
            .unwrap();
        assert!(v50 < 48.0, "v50={v50} is not corrected");
        assert!((v100 - 100.0).abs() < 1e-3, "v100={v100}");

        // Applying a second proposal keeps the copy of the hand-entered table
        calculate(&gpath, car_id, "fuel_level", Some("integrated_rate"));
        let st_again = apply(&gpath, car_id, "fuel_level").unwrap();
        assert!(st_again.has_previous_table);
        assert!(st_again.previous_had_table);

        // Rollback restores the exact hand-entered table [[0,0],[100,100]]
        let st3 = rollback(&gpath, car_id, "fuel_level").unwrap();
        assert!(!st3.has_previous_table);
        assert_eq!(st3.active_table, Some(vec![[0.0, 0.0], [100.0, 100.0]]));

        // At the end of a trip the curve is calculated for a real car only.
        let trip = |car: &str, source: Source| TripEnded {
            car: car.to_string(),
            trip: 1,
            source,
            reason: "closedByUser",
            at_ms: 1000,
        };
        assert!(!wants_fit(&trip(car_id, Source::Demo), &base));
        assert!(!wants_fit(&trip(car_id, Source::Replay), &base));
        assert!(!wants_fit(&trip("", Source::Vehicle), &base));
        assert!(!wants_fit(&trip("car-other", Source::Vehicle), &base));
        assert!(wants_fit(&trip(car_id, Source::Vehicle), &base));
        assert!(read_proposal(&base, car_id, "fuel_level").is_none());
        on_trip_ended("car-other", &base).unwrap();
        assert!(read_proposal(&base, car_id, "fuel_level").is_none());
        on_trip_ended(car_id, &base).unwrap();
        assert!(read_proposal(&base, car_id, "fuel_level").is_some());

        let _ = fs::remove_dir_all(&dir);
    }

    fn fuel_curve(name: &str, pack: &str, request: &str, header: &str) -> CurveConfig {
        CurveConfig {
            name: name.to_string(),
            x: SensorRef {
                pack: pack.to_string(),
                request: request.to_string(),
                header: header.to_string(),
                name: "Fuel".to_string(),
                unit: "%".to_string(),
            },
            output_unit: "%".to_string(),
            monotonic: "increasing".to_string(),
            ..CurveConfig::default()
        }
    }

    fn write_proposal(base: &Path, car: &str, curve: &str) {
        let proposal = StoredProposal {
            method_used: "reference_line".to_string(),
            table: vec![[0.0, 0.0], [50.0, 30.0], [100.0, 100.0]],
            curve_points: Vec::new(),
            reliability: StoredReliability::default(),
            estimated_capacity: None,
            capacity_sd: None,
            capacity_disagreement: None,
            chi2_per_dof: None,
            rms: None,
            visited: Vec::new(),
            trusted_range: Some([0.0, 95.0]),
            same_unit: true,
            warnings: Vec::new(),
            observation_count: 3,
        };
        let dir = curve_dir(base, car, curve);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            proposal_path(base, car, curve),
            serde_json::to_string(&proposal).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn applied_fuel_curve_feeds_012f_until_rollback() {
        let dir = temp_dir("applied-fuel");
        let gpath = dir.join("garage.json");
        let (cars, _) = garage::parse(r#"{"cars":[{"id":"VAN1","name":"Van"}]}"#);
        garage::save(&gpath, &cars).unwrap();
        let car = cars[0].id.clone();
        let base = folder(&gpath);
        save_curve(&base, &car, fuel_curve("fuel_level", "", "012F", "")).unwrap();
        assert!(applied(&gpath, &car).is_none());

        write_proposal(&base, &car, "fuel_level");
        apply(&gpath, &car, "fuel_level").unwrap();
        let curve = applied(&gpath, &car).expect("applied");
        assert_eq!(curve.name, "fuel_level");
        assert_eq!(curve.sensor.request, "012F");

        rollback(&gpath, &car, "fuel_level").unwrap();
        assert!(applied(&gpath, &car).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_battery_curve_does_not_feed_012f() {
        let dir = temp_dir("applied-battery");
        let gpath = dir.join("garage.json");
        let (cars, _) = garage::parse(r#"{"cars":[{"id":"VAN1","name":"Van"}]}"#);
        garage::save(&gpath, &cars).unwrap();
        let car = cars[0].id.clone();
        let base = folder(&gpath);
        save_curve(&base, &car, fuel_curve("battery_soc", "", "0142", "")).unwrap();
        write_proposal(&base, &car, "battery_soc");
        apply(&gpath, &car, "battery_soc").unwrap();
        assert!(applied(&gpath, &car).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn apply_refuses_a_user_stand_in_that_reads_another_value() {
        let dir = temp_dir("stand-in-conflict");
        let gpath = dir.join("garage.json");
        let (cars, _) = garage::parse(
            r#"{"cars":[{"id":"VAN1","name":"Van","ownValues":{"standIns":[{"pid":47,"value":"own||2216C2|Smoothed fuel","always":true}]}}]}"#,
        );
        garage::save(&gpath, &cars).unwrap();
        let car = cars[0].id.clone();
        let base = folder(&gpath);
        save_curve(
            &base,
            &car,
            fuel_curve("fuel_level", "obdb-ford", "2216C1", "C410F1"),
        )
        .unwrap();
        write_proposal(&base, &car, "fuel_level");
        let err = apply(&gpath, &car, "fuel_level").unwrap_err();
        assert!(err.contains("stand-in for the fuel level"), "{err}");
        // Nothing was written.
        assert!(applied(&gpath, &car).is_none());
        assert!(read_proposal(&base, &car, "fuel_level").is_some());
        let loaded = garage::load(&gpath).unwrap();
        assert!(!loaded[0].lookup_tables.contains_key("fuel_level"));

        // A stand-in that reads the curve's own sensor does not block it.
        let (cars, _) = garage::parse(
            r#"{"cars":[{"id":"VAN1","name":"Van","ownValues":{"standIns":[{"pid":47,"value":"pack|obdb-ford|C410F1|2216C1|Fuel","always":true}]}}]}"#,
        );
        garage::save(&gpath, &cars).unwrap();
        let car = cars[0].id.clone();
        save_curve(
            &base,
            &car,
            fuel_curve("fuel_level", "obdb-ford", "2216C1", "C410F1"),
        )
        .unwrap();
        apply(&gpath, &car, "fuel_level").unwrap();
        assert!(applied(&gpath, &car).is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_car_without_a_vin_is_not_found_by_an_empty_id() {
        let dir = temp_dir("empty-car-id");
        let gpath = dir.join("garage.json");
        let (cars, _) = garage::parse(
            r#"{"cars":[{"id":"NO_VIN","name":"No VIN","vin":"","lookupTables":{"fuel_level":[[0,0],[100,100]]}}]}"#,
        );
        garage::save(&gpath, &cars).unwrap();
        assert!(stored_car(&gpath, "").is_none());
        assert!(stored_car(&gpath, &cars[0].id).is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn applied_fuel_curve_reads_only_curve_folder_and_curve_json() {
        let dir = temp_dir("applied-fast");
        let gpath = dir.join("garage.json");
        let base = folder(&gpath);
        let car = "VAN1";
        save_curve(&base, car, fuel_curve("fuel_level", "", "012F", "")).unwrap();
        let cdir = curve_dir(&base, car, "fuel_level");
        fs::write(cdir.join("previous_table.json"), "{}").unwrap();
        // Corrupt observations.jsonl and omit garage.json entirely; the car
        // comes from the caller.
        fs::write(cdir.join("observations.jsonl"), "not-json\n{{{{").unwrap();
        let (cars, _) = garage::parse(
            r#"{"cars":[{"id":"VAN1","name":"Van","lookupTables":{"fuel_level":[[0,0],[100,100]]}}]}"#,
        );
        let applied =
            applied_fuel_curve(&base, car, &cars[0]).expect("applied without garage.json");
        assert_eq!(applied.name, "fuel_level");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn interpolate_matches_interp_ends_and_middle() {
        let t = [[0.0, 0.0], [50.0, 30.0], [100.0, 100.0]];
        assert_eq!(interpolate(&t, -5.0), 0.0);
        assert_eq!(interpolate(&t, 25.0), 15.0);
        assert_eq!(interpolate(&t, 75.0), 65.0);
        assert_eq!(interpolate(&t, 120.0), 100.0);
    }
    #[test]
    fn amp_hour_curve_needs_no_capacity_and_stores_relative_warning() {
        let mut cfg = fuel_curve("battery_charge", "", "0142", "");
        cfg.x.unit = "V".to_string();
        cfg.output_unit = "Ah".to_string();
        cfg.capacity = None;
        let obs: Vec<Observation> = serde_json::from_str(
            r#"[{"id":"s1","type":"step","xStart":12.0,"xEnd":12.6,"deltaObs":120.0,"sigma":0.5}]"#,
        )
        .expect("step observation");
        let input = build_fit_input(&cfg, &obs, Some(132.0), FitMethod::Auto);
        assert!(!input.same_unit);
        assert!(!input.output_is_percent);
        assert_eq!(input.capacity, None);
        let res = solve_curve(&input).unwrap();
        let proposal = to_stored_proposal(&res, obs.len());
        assert_eq!(proposal.table, vec![[12.0, 0.0], [12.6, 120.0]]);
        assert!(
            proposal
                .warnings
                .iter()
                .any(|w| w.contains("relative to the lowest observed reading")),
            "{:?}",
            proposal.warnings
        );

        cfg.output_unit = "%".to_string();
        let pct = build_fit_input(&cfg, &obs, None, FitMethod::Auto);
        assert!(solve_curve(&pct).unwrap_err().contains("reference point"));

        cfg.trusted_range = Some([12.0, 12.6]);
        let endpoints = build_fit_input(&cfg, &obs, None, FitMethod::Auto);
        let res = solve_curve(&endpoints).unwrap();
        assert_eq!(res.table, vec![(12.0, 0.0), (12.6, 100.0)]);
    }

    struct Fixture {
        dir: PathBuf,
        gpath: PathBuf,
        car: String,
    }

    impl Fixture {
        fn new(tag: &str) -> Self {
            let dir = temp_dir(tag);
            let gpath = dir.join("garage.json");
            let (cars, _) = garage::parse(
                r#"{"cars":[{"id":"VAN1","name":"Van","lookupTables":{"fuel_level":[[0,0],[100,100]]}}]}"#,
            );
            garage::save(&gpath, &cars).unwrap();
            let car = cars[0].id.clone();
            save_curve(
                &folder(&gpath),
                &car,
                fuel_curve("fuel_level", "", "012F", ""),
            )
            .unwrap();
            let f = Self { dir, gpath, car };
            f.propose();
            f
        }

        fn cdir(&self) -> PathBuf {
            curve_dir(&folder(&self.gpath), &self.car, "fuel_level")
        }

        fn propose(&self) {
            write_proposal(&folder(&self.gpath), &self.car, "fuel_level");
        }

        fn car(&self) -> GarageCar {
            stored_car(&self.gpath, &self.car).unwrap()
        }

        fn table(&self) -> Option<Vec<[f64; 2]>> {
            self.car().lookup_tables.get("fuel_level").cloned()
        }

        fn set_table(&self, table: Option<Vec<[f64; 2]>>) {
            let mut cars = garage::load(&self.gpath).unwrap();
            match table {
                Some(t) => {
                    cars[0].lookup_tables.insert("fuel_level".into(), t);
                }
                None => {
                    cars[0].lookup_tables.remove("fuel_level");
                }
            }
            garage::save(&self.gpath, &cars).unwrap();
        }

        fn begin(
            &self,
            action: crate::calibration::table_change::Action,
            approved: Option<&crate::calibration::table_change::Approval>,
        ) -> Result<crate::calibration::table_change::Prepared, String> {
            crate::calibration::table_change::prepare(
                &self.gpath,
                &self.car,
                Some(&self.car()),
                "fuel_level",
                action,
                approved,
            )
        }

        fn reference(
            &self,
            p: &crate::calibration::table_change::Prepared,
        ) -> crate::calibration::table_change::ChangeRef {
            crate::calibration::table_change::ChangeRef {
                car_id: self.car.clone(),
                curve_name: "fuel_level".into(),
                id: p.id.clone().unwrap(),
            }
        }

        fn with(&self, p: &crate::calibration::table_change::Prepared) -> Vec<GarageCar> {
            let mut cars = garage::load(&self.gpath).unwrap();
            match &p.after {
                Some(t) => {
                    cars[0].lookup_tables.insert("fuel_level".into(), t.clone());
                }
                None => {
                    cars[0].lookup_tables.remove("fuel_level");
                }
            }
            cars[0].lookup_tables.extend(p.copies.clone());
            cars
        }

        fn cancel(&self, p: &crate::calibration::table_change::Prepared) {
            crate::calibration::table_change::cancel(&self.gpath, &self.reference(p)).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    const ACTIONS: [crate::calibration::table_change::Action; 3] = [
        crate::calibration::table_change::Action::Apply,
        crate::calibration::table_change::Action::Restore,
        crate::calibration::table_change::Action::Delete,
    ];

    #[test]
    fn a_table_edited_by_hand_is_replaced_only_with_approval_and_kept_as_a_copy() {
        use crate::calibration::table_change::{self, Action, Approval};
        let hand = vec![[0.0, 5.0], [100.0, 90.0]];
        for (i, action) in ACTIONS.into_iter().enumerate() {
            let f = Fixture::new(&format!("hand-edit-{i}"));
            apply(&f.gpath, &f.car, "fuel_level").unwrap();
            f.propose();
            f.set_table(Some(hand.clone()));
            let backup = fs::read(f.cdir().join("previous_table.json")).unwrap();

            let refused = f.begin(action, None).unwrap();
            assert!(refused.conflict && refused.id.is_none());
            // An approval of another table does not count.
            let stale = Approval {
                table: Some(vec![[0.0, 1.0], [100.0, 2.0]]),
            };
            assert!(f.begin(action, Some(&stale)).unwrap().conflict);
            assert!(!f.cdir().join(table_change::JOURNAL).exists());
            assert_eq!(f.table(), Some(hand.clone()));
            assert_eq!(
                fs::read(f.cdir().join("previous_table.json")).unwrap(),
                backup
            );

            let ok = Approval {
                table: Some(hand.clone()),
            };
            let p = f.begin(action, Some(&ok)).unwrap();
            assert!(!p.conflict);
            table_change::save_garage(&f.gpath, &f.with(&p), Some(&f.reference(&p))).unwrap();
            assert_eq!(f.car().lookup_tables.get("fuel_level_saved_1"), Some(&hand));
            if action == Action::Apply {
                // The table from before the first apply is still there too.
                let b = read_previous_backup(&folder(&f.gpath), &f.car, "fuel_level").unwrap();
                assert_eq!(b.points, vec![[0.0, 0.0], [100.0, 100.0]]);
            } else {
                assert_eq!(f.table(), Some(vec![[0.0, 0.0], [100.0, 100.0]]));
            }
        }

        // An older backup that does not say what was applied asks as well.
        let f = Fixture::new("hand-edit-legacy");
        apply(&f.gpath, &f.car, "fuel_level").unwrap();
        fs::write(
            f.cdir().join("previous_table.json"),
            r#"{"hadTable":true,"points":[[0,0],[100,100]]}"#,
        )
        .unwrap();
        assert!(f.begin(Action::Restore, None).unwrap().conflict);
    }

    #[test]
    fn deleting_an_applied_curve_restores_the_previous_table_first() {
        use crate::calibration::store::{delete_curve, has_curve};
        use crate::calibration::table_change::{self, Action};
        let f = Fixture::new("delete-applied");
        apply(&f.gpath, &f.car, "fuel_level").unwrap();
        let base = folder(&f.gpath);

        assert!(delete_curve(&base, &f.car, "fuel_level").is_err());
        assert!(
            table_change::prepare(&f.gpath, &f.car, None, "fuel_level", Action::Delete, None)
                .is_err()
        );
        assert!(has_curve(&base, &f.car, "fuel_level"));

        let p = f.begin(Action::Delete, None).unwrap();
        assert!(has_curve(&base, &f.car, "fuel_level"));
        table_change::save_garage(&f.gpath, &f.with(&p), Some(&f.reference(&p))).unwrap();
        assert!(!f.cdir().exists());
        assert_eq!(f.table(), Some(vec![[0.0, 0.0], [100.0, 100.0]]));

        // No table before the curve: the table goes with it.
        f.set_table(None);
        save_curve(&base, &f.car, fuel_curve("fuel_level", "", "012F", "")).unwrap();
        f.propose();
        apply(&f.gpath, &f.car, "fuel_level").unwrap();
        let p = f.begin(Action::Delete, None).unwrap();
        table_change::save_garage(&f.gpath, &f.with(&p), Some(&f.reference(&p))).unwrap();
        assert_eq!(f.table(), None);

        // Not applied: the garage is not touched.
        f.set_table(Some(vec![[0.0, 3.0], [100.0, 97.0]]));
        save_curve(&base, &f.car, fuel_curve("fuel_level", "", "012F", "")).unwrap();
        let p = f.begin(Action::Delete, None).unwrap();
        assert!(p.id.is_none());
        assert!(!f.cdir().exists());
        assert_eq!(f.table(), Some(vec![[0.0, 3.0], [100.0, 97.0]]));
    }

    #[test]
    fn a_damaged_backup_is_never_written_over_or_deleted() {
        let f = Fixture::new("damaged-backup");
        let path = f.cdir().join("previous_table.json");
        fs::write(&path, "{}").unwrap();
        for action in ACTIONS {
            assert!(f.begin(action, None).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), "{}");
        }
        assert_eq!(f.table(), Some(vec![[0.0, 0.0], [100.0, 100.0]]));
    }

    #[test]
    fn a_change_counts_only_after_the_garage_is_saved_and_a_failed_save_changes_nothing() {
        use crate::calibration::table_change::{self, Action};
        for (i, action) in ACTIONS.into_iter().enumerate() {
            let f = Fixture::new(&format!("failed-save-{i}"));
            if action != Action::Apply {
                apply(&f.gpath, &f.car, "fuel_level").unwrap();
                f.propose();
            }
            let before_table = f.table();
            let before_backup = fs::read(f.cdir().join("previous_table.json")).ok();
            let before_garage = fs::read(&f.gpath).unwrap();

            let p = f.begin(action, None).unwrap();
            assert_eq!(
                fs::read(f.cdir().join("previous_table.json")).ok(),
                before_backup
            );
            // A second change waits for the first.
            assert!(f.begin(action, None).is_err());

            // Saving a garage without the new table is refused.
            let unchanged = garage::load(&f.gpath).unwrap();
            assert!(
                table_change::save_garage(&f.gpath, &unchanged, Some(&f.reference(&p))).is_err()
            );

            let blocked = f.gpath.with_extension("tmp");
            fs::create_dir(&blocked).unwrap();
            let failed = table_change::save_garage(&f.gpath, &f.with(&p), Some(&f.reference(&p)));
            fs::remove_dir(&blocked).unwrap();
            assert!(failed.is_err());
            f.cancel(&p);

            assert_eq!(f.table(), before_table);
            assert_eq!(fs::read(&f.gpath).unwrap(), before_garage);
            assert_eq!(
                fs::read(f.cdir().join("previous_table.json")).ok(),
                before_backup
            );
            assert!(f.cdir().join("proposal.json").is_file());
            assert!(!f.cdir().join(table_change::JOURNAL).exists());

            // Trying again works.
            let p = f.begin(action, None).unwrap();
            table_change::save_garage(&f.gpath, &f.with(&p), Some(&f.reference(&p))).unwrap();
            assert_eq!(f.table(), p.after);
            assert!(!f.cdir().join(table_change::JOURNAL).exists());
            assert_eq!(
                f.cdir().join("previous_table.json").exists(),
                action == Action::Apply
            );
        }
    }

    #[test]
    fn when_the_curve_cannot_be_marked_the_saved_garage_is_put_back() {
        use crate::calibration::table_change::{self, Action};
        let f = Fixture::new("failed-mark");
        let before_garage = fs::read(&f.gpath).unwrap();
        let p = f.begin(Action::Apply, None).unwrap();
        let blocked = f.cdir().join("previous_table.tmp");
        fs::create_dir(&blocked).unwrap();
        let result = table_change::save_garage(&f.gpath, &f.with(&p), Some(&f.reference(&p)));
        fs::remove_dir(&blocked).unwrap();
        assert!(result.is_err());
        assert_eq!(fs::read(&f.gpath).unwrap(), before_garage);
        assert!(applied(&f.gpath, &f.car).is_none());
        assert!(f.cdir().join("proposal.json").is_file());
        assert!(!f.cdir().join(table_change::JOURNAL).exists());
    }

    #[test]
    fn after_a_restart_an_interrupted_change_is_finished_only_if_the_garage_holds_it() {
        use crate::calibration::table_change::{self, Action};
        for (i, action) in ACTIONS.into_iter().enumerate() {
            for saved in [false, true] {
                let f = Fixture::new(&format!("restart-{i}-{saved}"));
                if action != Action::Apply {
                    apply(&f.gpath, &f.car, "fuel_level").unwrap();
                    f.propose();
                }
                let before_backup = fs::read(f.cdir().join("previous_table.json")).ok();
                let p = f.begin(action, None).unwrap();
                if saved {
                    garage::save_with_receipts(&f.gpath, &f.with(&p), &[p.id.clone().unwrap()])
                        .unwrap();
                    // An ordinary save in between keeps the receipt.
                    let cars = garage::load(&f.gpath).unwrap();
                    table_change::save_garage(&f.gpath, &cars, None).unwrap();
                    assert_eq!(
                        garage::receipts(&f.gpath).unwrap(),
                        vec![p.id.clone().unwrap()]
                    );
                }
                table_change::recover(&f.gpath).unwrap();
                assert!(!f.cdir().join(table_change::JOURNAL).exists());
                if saved {
                    assert_eq!(f.table(), p.after);
                    assert_eq!(
                        f.cdir().join("previous_table.json").exists(),
                        action == Action::Apply
                    );
                    assert_eq!(f.cdir().exists(), action != Action::Delete);
                } else {
                    assert_eq!(
                        fs::read(f.cdir().join("previous_table.json")).ok(),
                        before_backup
                    );
                }
            }
        }
    }
}
