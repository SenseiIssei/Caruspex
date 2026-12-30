//! Per-car persistence for integrated fuel economy totals (`fuel_totals.json`).
//!
//! Totals accumulate continuously whenever speed or fuel-rate readings arrive
//! at the worker, independent of whether a trip is running. Each car has its
//! own entry keyed by garage car ID. Damaged files are preserved beside the
//! original via `garage::keep_damaged` before any overwrite.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use caruspex_record::{
    BuiltInDerived, ChainTarget, CustomPid, CustomReading, FuelEconomyIntegrator, FuelRateInputs,
    FuelTotalsSnapshot, compute_distance_to_empty, compute_fuel_rate, compute_fuel_remaining,
};
use serde::{Deserialize, Serialize};

use caruspex_protocols::j1939::params::J1939_KEY_BASE;

use super::Worker;
use crate::rows::LiveRow;
use crate::settings::write_atomically;

const FILE_NAME: &str = "fuel_totals.json";
const EVERY: Duration = Duration::from_secs(120);

static FILE: Mutex<()> = Mutex::new(());

/// Which fuel-economy accumulator to reset independently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuelResetScope {
    Trip,
    SinceReset,
    AllTime,
    Recent,
}

impl FuelResetScope {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "trip" => Some(Self::Trip),
            "since_reset" | "sincereset" => Some(Self::SinceReset),
            "all_time" | "alltime" => Some(Self::AllTime),
            "recent" => Some(Self::Recent),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct StoredTotals {
    distance_trip_km: f64,
    fuel_trip_l: f64,
    trip_cost_before: f64,
    trip_fuel_before: f64,
    distance_since_reset_km: f64,
    fuel_since_reset_l: f64,
    distance_all_time_km: f64,
    fuel_all_time_l: f64,
    counted_secs: f64,
    skipped_secs: f64,
}

impl From<FuelTotalsSnapshot> for StoredTotals {
    fn from(s: FuelTotalsSnapshot) -> Self {
        Self {
            distance_trip_km: s.distance_trip_km,
            fuel_trip_l: s.fuel_trip_l,
            trip_cost_before: s.trip_cost_before,
            trip_fuel_before: s.trip_fuel_before,
            distance_since_reset_km: s.distance_since_reset_km,
            fuel_since_reset_l: s.fuel_since_reset_l,
            distance_all_time_km: s.distance_all_time_km,
            fuel_all_time_l: s.fuel_all_time_l,
            counted_secs: s.counted_secs,
            skipped_secs: s.skipped_secs,
        }
    }
}

impl From<StoredTotals> for FuelTotalsSnapshot {
    fn from(s: StoredTotals) -> Self {
        Self {
            distance_trip_km: s.distance_trip_km,
            fuel_trip_l: s.fuel_trip_l,
            trip_cost_before: s.trip_cost_before,
            trip_fuel_before: s.trip_fuel_before,
            distance_since_reset_km: s.distance_since_reset_km,
            fuel_since_reset_l: s.fuel_since_reset_l,
            distance_all_time_km: s.distance_all_time_km,
            fuel_all_time_l: s.fuel_all_time_l,
            counted_secs: s.counted_secs,
            skipped_secs: s.skipped_secs,
        }
    }
}

type Cars = BTreeMap<String, StoredTotals>;

fn load_map(path: &Path) -> Option<Cars> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Cars::new()),
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return None;
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(cars) => Some(cars),
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            match crate::garage::keep_damaged(path) {
                Ok(_) => Some(Cars::new()),
                Err(copy) => {
                    eprintln!("{}: {copy}", crate::garage::damaged_copy(path).display());
                    None
                }
            }
        }
    }
}

fn store_map(path: &Path, cars: &Cars) {
    let done = if cars.is_empty() {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    } else {
        serde_json::to_vec(cars)
            .map_err(|e| e.to_string())
            .and_then(|text| write_atomically(path, &text))
    };
    if let Err(e) = done {
        eprintln!("{}: {e}", path.display());
    }
}

pub(crate) fn path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE_NAME)
}

pub(crate) fn only_cars(config_dir: &Path, is_there: impl Fn(&str) -> bool) {
    let p = path(config_dir);
    if !p.exists() {
        return;
    }
    let _one = FILE.lock();
    let Some(mut cars) = load_map(&p) else {
        return;
    };
    let before = cars.clone();
    cars.retain(|id, _| is_there(id));
    if cars != before {
        store_map(&p, &cars);
    }
}

pub(super) struct FuelTotalsStore {
    path: Option<PathBuf>,
    loaded_car: String,
    written: Option<Instant>,
    pub(super) integrator: FuelEconomyIntegrator,
    pub(super) round_inputs: FuelRateInputs,
    /// Fuel-log consumption in l/100 km for `val{FuelEconomyFuelLog}`.
    pub(super) fuel_log_l_per_100km: Option<f64>,
    /// Latest polled [012F] fuel tank level (%) for val{FuelRemaining} (zero extra requests).
    pub(super) last_fuel_level_pct: Option<f64>,
    /// Latest polled spn{185} average fuel economy (km/l) when present.
    pub(super) last_spn185_km_per_l: Option<f64>,
    /// Whether speed and a fuel-rate input were in the polling plan last time
    /// it was checked, to notice a value dropped from polling.
    speed_in_plan: bool,
    fuel_in_plan: bool,
    plan_known: bool,
}

impl Default for FuelTotalsStore {
    fn default() -> Self {
        Self {
            path: None,
            loaded_car: String::new(),
            written: None,
            integrator: FuelEconomyIntegrator::new(),
            round_inputs: FuelRateInputs::default(),
            fuel_log_l_per_100km: None,
            last_fuel_level_pct: None,
            last_spn185_km_per_l: None,
            speed_in_plan: false,
            fuel_in_plan: false,
            plan_known: false,
        }
    }
}

impl FuelTotalsStore {
    pub(super) fn keep_in(&mut self, config_dir: Option<&Path>) {
        self.path = config_dir.map(path);
    }
}

impl Worker {
    /// Ensures the active car's saved fuel totals are loaded before feeding or
    /// reading values. Switching cars saves the previous car first.
    pub(super) fn ensure_fuel_totals_loaded(&mut self) {
        if self.fuel_totals.loaded_car == self.own.car {
            return;
        }
        self.save_fuel_totals();
        self.fuel_totals.integrator = FuelEconomyIntegrator::new();
        self.fuel_totals.integrator.trip_running = self.trip_running;
        self.fuel_totals.loaded_car = self.own.car.clone();
        if self.own.car.is_empty() {
            return;
        }
        let Some(p) = self.fuel_totals.path.clone() else {
            return;
        };
        let _one = FILE.lock();
        if let Some(cars) = load_map(&p)
            && let Some(stored) = cars.get(&self.own.car)
        {
            let snap: FuelTotalsSnapshot = stored.clone().into();
            if let Err(err) = self.fuel_totals.integrator.restore(snap) {
                eprintln!("{}: {err}", p.display());
            }
        }
    }

    /// Saves the active car's fuel economy totals atomically.
    pub(super) fn save_fuel_totals(&mut self) {
        self.fuel_totals.written = Some(Instant::now());
        if self.fuel_totals.loaded_car.is_empty() {
            return;
        }
        if matches!(self.route.kind.as_str(), "demo" | "replay") {
            return;
        }
        let Some(p) = self.fuel_totals.path.clone() else {
            return;
        };
        let snap = self.fuel_totals.integrator.snapshot();
        if !snap.is_valid() {
            return;
        }
        let _one = FILE.lock();
        let Some(mut cars) = load_map(&p) else {
            return;
        };
        let stored: StoredTotals = snap.into();
        if cars.get(&self.fuel_totals.loaded_car) != Some(&stored) {
            cars.insert(self.fuel_totals.loaded_car.clone(), stored);
            store_map(&p, &cars);
        }
    }

    fn apply_reset(integrator: &mut FuelEconomyIntegrator, scope: FuelResetScope) {
        match scope {
            FuelResetScope::Trip => integrator.reset_trip(),
            FuelResetScope::SinceReset => integrator.reset_since_reset(),
            FuelResetScope::AllTime => integrator.reset_all_time(),
            FuelResetScope::Recent => integrator.reset_recent(),
        }
    }

    /// Resets fuel totals for the given car (or the active car when None).
    /// When the car is another garage car than the worker's active car, only
    /// that car's persisted entry is updated and the active integrator stays
    /// untouched.
    pub(super) fn reset_fuel_totals(&mut self, scope: FuelResetScope, car: Option<&str>) {
        let target = match car {
            Some("") => return,
            Some(c) => c,
            None => {
                self.ensure_fuel_totals_loaded();
                Self::apply_reset(&mut self.fuel_totals.integrator, scope);
                self.save_fuel_totals();
                return;
            }
        };
        if target == self.own.car {
            self.ensure_fuel_totals_loaded();
            Self::apply_reset(&mut self.fuel_totals.integrator, scope);
            self.save_fuel_totals();
            return;
        }
        let Some(p) = self.fuel_totals.path.clone() else {
            return;
        };
        let _one = FILE.lock();
        let Some(mut cars) = load_map(&p) else {
            return;
        };
        let Some(stored) = cars.get(target).cloned() else {
            return;
        };
        let mut temp = FuelEconomyIntegrator::new();
        let snap: FuelTotalsSnapshot = stored.into();
        if temp.restore(snap).is_err() {
            return;
        }
        Self::apply_reset(&mut temp, scope);
        let updated: StoredTotals = temp.snapshot().into();
        if cars.get(target) != Some(&updated) {
            cars.insert(target.to_string(), updated);
            store_map(&p, &cars);
        }
    }

    /// Periodic save every two minutes during measurement.
    pub(super) fn save_fuel_totals_when_due(&mut self) {
        if self
            .fuel_totals
            .written
            .is_some_and(|t| t.elapsed() < EVERY)
        {
            return;
        }
        self.save_fuel_totals();
    }

    /// Feeds polled live rows into the continuous `INTEGRAL(x)` fuel economy
    /// integrator, independent of whether a trip is running.
    /// Standard PIDs that can supply the fuel rate.
    const FUEL_INPUTS: [i32; 6] = [0x5E, 0x10, 0x0B, 0x0F, 0x0C, 0x9D];

    pub(super) fn fuel_input(pid: i32) -> bool {
        Self::FUEL_INPUTS.contains(&pid) || pid == J1939_KEY_BASE + 183
    }

    /// A failed or invalid reading of an input that was asked: the row is
    /// there but says the value is missing, or the value is not a number.
    fn row_failed(row: &LiveRow) -> bool {
        !row.reason.is_empty() || !row.value.is_finite()
    }

    /// Gap events of failed readings in one tick, and of inputs dropped from
    /// polling. Called for every tick of the live loop.
    pub(super) fn note_fuel_economy_gaps(&mut self, rows: &[LiveRow], asked_missing: &[i32]) {
        if !self.own.integrator_on {
            return;
        }
        for row in rows {
            if !Self::row_failed(row) {
                continue;
            }
            if row.pid == 0x0D {
                self.fuel_totals.integrator.on_speed_gap();
            } else if Self::fuel_input(row.pid) {
                self.fuel_totals.integrator.on_fuel_gap();
            } else if row.pid == 0x2F {
                self.fuel_totals.last_fuel_level_pct = None;
            }
        }
        for &pid in asked_missing {
            if pid == 0x0D {
                self.fuel_totals.integrator.on_speed_gap();
            } else if Self::fuel_input(pid) {
                self.fuel_totals.integrator.on_fuel_gap();
            }
        }
    }

    fn chain_delivers(&self, pid: i32) -> bool {
        self.enabled_pid_chain(pid).is_some()
    }

    /// A value dropped from polling is a gap event of that input. Checks the
    /// current polling plan against the previous one.
    pub(super) fn note_fuel_economy_plan(&mut self) {
        let planned = |pid: i32| {
            self.poll_pids.contains(&pid)
                || self.fuel_poll_pids.contains(&pid)
                || self.trip_poll_pids.contains(&pid)
                || self.cal_poll_pids.contains(&pid)
        };
        let speed = planned(0x0D) || self.chain_delivers(0x0D);
        let fuel = Self::FUEL_INPUTS.iter().any(|&p| planned(p))
            || self.truck_connected()
            || self.chain_delivers(0x5E);
        if self.fuel_totals.plan_known {
            if self.fuel_totals.speed_in_plan && !speed {
                self.fuel_totals.integrator.on_speed_gap();
            }
            if self.fuel_totals.fuel_in_plan && !fuel {
                self.fuel_totals.integrator.on_fuel_gap();
            }
        }
        self.fuel_totals.speed_in_plan = speed;
        self.fuel_totals.fuel_in_plan = fuel;
        self.fuel_totals.plan_known = true;
    }

    pub(super) fn feed_fuel_economy(&mut self, rows: &[LiveRow]) {
        if !self.own.integrator_on {
            return;
        }
        self.ensure_fuel_totals_loaded();
        let mut saw_speed: Option<(f64, f64)> = None;
        let mut saw_fuel_input = false;
        let mut fuel_time = 0.0_f64;

        for row in rows {
            let t = row.time;
            let v = row.value;
            if Self::row_failed(row) {
                if row.pid == 0x2F {
                    self.fuel_totals.last_fuel_level_pct = None;
                }
                continue;
            }
            match row.pid {
                0x0D => saw_speed = Some((v, t)),
                0x2F => self.fuel_totals.last_fuel_level_pct = Some(v),
                k if k == J1939_KEY_BASE + 185 => self.fuel_totals.last_spn185_km_per_l = Some(v),
                0x5E => {
                    self.fuel_totals.round_inputs.pid_015e_lph = Some(v);
                    saw_fuel_input = true;
                    fuel_time = t;
                }
                0x10 => {
                    self.fuel_totals.round_inputs.pid_0110_maf_gs = Some(v);
                    saw_fuel_input = true;
                    fuel_time = t;
                }
                0x44 => {
                    self.fuel_totals.round_inputs.pid_0144_equiv_ratio = Some(v);
                }
                0x0B => {
                    self.fuel_totals.round_inputs.pid_010b_map_kpa = Some(v);
                    saw_fuel_input = true;
                    fuel_time = t;
                }
                0x0F => {
                    self.fuel_totals.round_inputs.pid_010f_iat_c = Some(v);
                }
                0x0C => {
                    self.fuel_totals.round_inputs.pid_010c_rpm = Some(v);
                }
                0x9D => {
                    self.fuel_totals.round_inputs.pid_019d_gs = Some(v);
                    saw_fuel_input = true;
                    fuel_time = t;
                }
                // J1939 SPN 183 key encoding (J1939_KEY_BASE + spn)
                k if k == J1939_KEY_BASE + 183 => {
                    self.fuel_totals.round_inputs.spn_183_lph = Some(v);
                    saw_fuel_input = true;
                    fuel_time = t;
                }
                _ => {}
            }
        }

        if let Some((speed, t)) = saw_speed {
            self.fuel_totals.integrator.feed_speed(speed, t);
        }
        if saw_fuel_input {
            if let Some(reading) =
                compute_fuel_rate(&self.fuel_totals.round_inputs, &self.car_settings)
            {
                self.fuel_totals
                    .integrator
                    .feed_fuel_rate(reading.litres_per_hour, fuel_time);
            } else {
                self.fuel_totals.integrator.on_fuel_gap();
            }
        }
    }

    /// Evaluates one built-in derived value from the continuous integrator.
    pub(super) fn eval_built_in_derived(&self, derived: BuiltInDerived) -> Option<f64> {
        let ig = &self.fuel_totals.integrator;
        let snap = ig.snapshot();
        let tank = self.car_settings.tank_litres;
        match derived {
            BuiltInDerived::FuelRate => ig.last_fuel_rate_lph,
            BuiltInDerived::DistanceTrip => Some(snap.distance_trip_km),
            BuiltInDerived::DistanceSinceReset => Some(snap.distance_since_reset_km),
            BuiltInDerived::DistanceAllTime => Some(snap.distance_all_time_km),
            BuiltInDerived::FuelUsedTrip => Some(snap.fuel_trip_l),
            BuiltInDerived::FuelUsedSinceReset => Some(snap.fuel_since_reset_l),
            BuiltInDerived::FuelUsedAllTime => Some(snap.fuel_all_time_l),
            BuiltInDerived::FuelEconomyInstantCalculated | BuiltInDerived::FuelEconomyInstant => {
                ig.economy_instant()
            }
            BuiltInDerived::FuelEconomyRecentTime => ig.economy_recent_5s(),
            BuiltInDerived::FuelEconomyTimeWindow => ig.economy_time_window(),
            BuiltInDerived::FuelEconomyRecentDistance => ig.economy_recent_distance(),
            BuiltInDerived::FuelEconomyRecentFuel => ig.economy_recent_fuel(tank),
            BuiltInDerived::FuelEconomyRecent => ig.economy_recent(tank),
            BuiltInDerived::FuelEconomy => self
                .fuel_totals
                .last_spn185_km_per_l
                .or_else(|| ig.economy_recent(tank)),
            BuiltInDerived::FuelEconomyTrip => ig.economy_trip(),
            BuiltInDerived::FuelEconomySinceReset => ig.economy_since_reset(),
            BuiltInDerived::FuelEconomyAllTime => ig.economy_all_time(),
            BuiltInDerived::FuelEconomyFuelLog => {
                FuelEconomyIntegrator::economy_fuel_log(self.fuel_totals.fuel_log_l_per_100km)
            }
            BuiltInDerived::FuelPrice => ig.price_per_litre,
            BuiltInDerived::TripFuelCost => ig.trip_fuel_cost(),
            BuiltInDerived::FuelCostPerKmInstant => ig.instant_cost_per_km(),
            BuiltInDerived::TripFuelCostPerKm => ig.trip_cost_per_km(),
            BuiltInDerived::FuelRemaining => {
                compute_fuel_remaining(self.fuel_totals.last_fuel_level_pct, tank)
            }
            BuiltInDerived::DistanceToEmpty => {
                let rem = compute_fuel_remaining(self.fuel_totals.last_fuel_level_pct, tank);
                let econ = self
                    .fuel_totals
                    .last_spn185_km_per_l
                    .or_else(|| ig.economy_recent(tank));
                compute_distance_to_empty(rem, econ)
            }
            BuiltInDerived::DistanceSavedTrips
            | BuiltInDerived::FuelUsedSavedTrips
            | BuiltInDerived::FuelCostSavedTrips
            | BuiltInDerived::FuelEconomySavedTrips
            | BuiltInDerived::FuelCostFuelLog => {
                self.garage_derived_values.get(&derived.key()).copied()
            }
            BuiltInDerived::VehicleLifetimeDistance
            | BuiltInDerived::VehicleLifetimeFuel
            | BuiltInDerived::VehicleLifetimeEconomy
            | BuiltInDerived::VehicleRecentEconomy
            | BuiltInDerived::TruckFuelEconomy
            | BuiltInDerived::BatteryHealth
            | BuiltInDerived::BatteryPower
            | BuiltInDerived::BatteryCellSpread
            | BuiltInDerived::BatteryCharge
            | BuiltInDerived::BatteryTemperature => {
                self.runtime_derived_values.get(&derived.key()).copied()
            }
            BuiltInDerived::TripIdleTime => self.trip_metrics().map(|m| m[0]),
            BuiltInDerived::TripIdleFuel => self.trip_metrics().map(|m| m[1]),
            BuiltInDerived::TripIdleFuelRate => self.trip_metrics().map(|m| m[2]),
            BuiltInDerived::TripCO2 => self.trip_metrics().map(|m| m[3]),
            BuiltInDerived::TripCO2PerKm => self.trip_metrics().map(|m| m[4]),
            BuiltInDerived::TripAvgSpeed => self.trip_metrics().map(|m| m[5]),
            BuiltInDerived::TripMovingAvgSpeed => self.trip_metrics().map(|m| m[6]),
            BuiltInDerived::TripMaxSpeed => self.trip_metrics().map(|m| m[7]),
        }
    }

    /// Chain targets whose enabled chains govern this built-in derived value.
    pub(super) fn built_in_chain_targets(derived: BuiltInDerived) -> Vec<ChainTarget> {
        let mut targets = vec![ChainTarget::Named(derived.name().to_string())];
        match derived {
            BuiltInDerived::FuelEconomyInstant => {
                targets.push(ChainTarget::J1939Spn(184));
            }
            BuiltInDerived::FuelEconomy => {
                targets.push(ChainTarget::J1939Spn(185));
            }
            _ => {}
        }
        targets
    }

    /// Evaluates a built-in derived value with any enabled override chains
    /// applied, including upstream chains on val{FuelRemaining} and
    /// val{FuelEconomy} / spn{185} when evaluating val{DistanceToEmpty}.
    pub(super) fn eval_built_in_derived_with_chains(
        &mut self,
        derived: BuiltInDerived,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<f64> {
        let mut value = if derived == BuiltInDerived::DistanceToEmpty {
            let rem = self.eval_built_in_derived_with_chains(
                BuiltInDerived::FuelRemaining,
                list,
                readings,
            );
            let econ =
                self.eval_built_in_derived_with_chains(BuiltInDerived::FuelEconomy, list, readings);
            compute_distance_to_empty(rem, econ)
        } else {
            self.eval_built_in_derived(derived)
        };
        for target in Self::built_in_chain_targets(derived) {
            if self.chain_blocked.contains(&target) {
                return None;
            }
            if let Some(stages) = self.enabled_named_chain(&target) {
                value = self.evaluate_named_chain(&target, &stages, value, list, readings);
            }
        }
        value
    }
}
