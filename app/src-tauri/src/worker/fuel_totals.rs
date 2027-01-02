//! Per-car persistence for integrated fuel economy totals (`fuel_totals.json`).
//!
//! Totals accumulate continuously whenever speed or fuel-rate readings arrive
//! at the worker, independent of whether a trip is running. Each car has its
//! own entry keyed by garage car ID. Damaged files are preserved beside the
//! original via `garage::keep_damaged` before any overwrite.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use caruspex_record::{
    BelowEmpty, BuiltInDerived, ChainTarget, FuelEconomyIntegrator, FuelRateInputs, FuelRateSource,
    FuelTotalsSnapshot, MAX_GAP_SECS, PairedTotals, compute_distance_to_empty, compute_fuel_rate,
    compute_fuel_remaining, compute_reserve_remaining, learned_reserve,
};
use serde::{Deserialize, Serialize};

use caruspex_protocols::j1939::params::J1939_KEY_BASE;

use super::Worker;
use super::own_values::OwnValues;
use crate::rows::LiveRow;
use crate::settings::write_atomically;

const FILE_NAME: &str = "fuel_totals.json";
const EVERY: Duration = Duration::from_secs(120);

/// How long a fuel level counts that is not read any more, in seconds. A car
/// burns less than a percent of its tank in that time.
const LEVEL_SECS: f64 = 300.0;
/// Consecutive missed answers after which the last fuel level is forgotten.
const LEVEL_MISSES: u8 = 3;
/// The same for the economy a truck sends, ten times a second.
const TRUCK_ECONOMY_SECS: f64 = 10.0;
/// Below this the engine stands, as in the trip computer.
const ENGINE_ON_RPM: f64 = 300.0;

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

/// Distance and fuel counted while both were read, [`PairedTotals`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct StoredPair {
    km: f64,
    l: f64,
}

impl From<PairedTotals> for StoredPair {
    fn from(p: PairedTotals) -> Self {
        Self {
            km: p.distance_km,
            l: p.fuel_l,
        }
    }
}

impl From<StoredPair> for PairedTotals {
    fn from(p: StoredPair) -> Self {
        Self {
            distance_km: p.km,
            fuel_l: p.l,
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
    #[serde(default)]
    paired_trip: StoredPair,
    #[serde(default)]
    paired_since_reset: StoredPair,
    #[serde(default)]
    paired_all_time: StoredPair,
    /// Price per litre of the trip's fuel since `trip_fuel_before`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trip_price: Option<f64>,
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
            paired_trip: s.paired_trip.into(),
            paired_since_reset: s.paired_since_reset.into(),
            paired_all_time: s.paired_all_time.into(),
            trip_price: s.trip_price,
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
            paired_trip: s.paired_trip.into(),
            paired_since_reset: s.paired_since_reset.into(),
            paired_all_time: s.paired_all_time.into(),
            trip_price: s.trip_price,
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

/// The last readings that fuel rate, range and remaining fuel are worked out
/// from, with the time of each. All of one car.
#[derive(Default)]
struct Inputs {
    /// By PID or SPN key, only the ones `FUEL_INPUTS` and `feed_fuel_economy`
    /// name.
    rate: HashMap<i32, (f64, f64)>,
    level_pct: Option<(f64, f64)>,
    /// Missed answers for the fuel level since its last real answer.
    level_misses: u8,
    truck_km_per_l: Option<(f64, f64)>,
}

#[derive(Default)]
pub(super) struct FuelTotalsStore {
    path: Option<PathBuf>,
    loaded_car: String,
    /// The totals are the ones of the demo car or of a recording. They are
    /// never written, whatever car is chosen in the garage.
    pretend: bool,
    written: Option<Instant>,
    pub(super) integrator: FuelEconomyIntegrator,
    inputs: Inputs,
    /// The newest time a reading or a round had, in seconds.
    now: f64,
    /// The trip was set to zero while no car was known. It goes along to the
    /// car that is found then, in place of the trip saved for that one.
    new_trip: bool,
    /// Fuel-log consumption in l/100 km for `val{FuelEconomyFuelLog}`.
    pub(super) fuel_log_l_per_100km: Option<f64>,
    /// Whether speed and a fuel-rate input were in the polling plan last time
    /// it was checked, to notice an input that is no longer requested.
    pub(super) speed_in_plan: bool,
    pub(super) fuel_in_plan: bool,
    plan_known: bool,
    /// Fuel and distance since the level reached empty, for this connection.
    below_empty: BelowEmpty,
    /// Where the fuel rate came from last. Another source is a gap.
    rate_source: Option<FuelRateSource>,
    /// Learned or entered reserve and tank size of `loaded_car`, in litres.
    reserve_l: Option<f64>,
    tank_l: Option<f64>,
    /// `garage.json`, for what is learned when the window is gone already.
    garage: Option<PathBuf>,
}

impl FuelTotalsStore {
    pub(super) fn keep_in(&mut self, config_dir: Option<&Path>) {
        self.path = config_dir.map(path);
    }

    pub(super) fn learn_into(&mut self, garage: Option<PathBuf>) {
        self.garage = garage;
    }

    /// The measurement stops, the connection stays.
    pub(super) fn below_empty_pause(&mut self) {
        self.below_empty.pause();
        self.rate_source = None;
    }

    /// Whether nothing moves and the engine is off, as far as it is read.
    fn stands_still(&self) -> bool {
        let rpm = self.fresh(self.inputs.rate.get(&0x0C).copied(), MAX_GAP_SECS);
        rpm.is_some_and(|rpm| rpm < ENGINE_ON_RPM)
            && self.integrator.last_speed_kmh.is_none_or(|v| v < 1.0)
    }

    pub(super) fn note_time(&mut self, now: f64) {
        self.now = self.now.max(now);
    }

    /// Readings of before a disconnect say nothing about the next connection,
    /// which can be another car.
    pub(super) fn forget_inputs(&mut self) {
        self.inputs = Inputs::default();
    }

    /// Forgets the last reading of one input, so a later calculation does not
    /// use it after it failed or after nobody asks for it any more.
    fn forget_input(&mut self, pid: i32) {
        if pid == 0x2F {
            self.inputs.level_pct = None;
            self.inputs.level_misses = 0;
        } else if pid == J1939_KEY_BASE + 185 {
            self.inputs.truck_km_per_l = None;
        } else {
            self.inputs.rate.remove(&pid);
        }
    }

    /// A missed answer keeps the last fuel level, with the time it was read,
    /// until too many in a row are missing.
    fn miss_level(&mut self) {
        self.inputs.level_misses = self.inputs.level_misses.saturating_add(1);
        if self.inputs.level_misses >= LEVEL_MISSES {
            self.inputs.level_pct = None;
        }
    }

    fn fresh(&self, held: Option<(f64, f64)>, secs: f64) -> Option<f64> {
        held.filter(|(_, at)| self.now - at <= secs).map(|(v, _)| v)
    }

    fn level_pct(&self) -> Option<f64> {
        self.fresh(self.inputs.level_pct, LEVEL_SECS)
    }

    fn truck_km_per_l(&self) -> Option<f64> {
        self.fresh(self.inputs.truck_km_per_l, TRUCK_ECONOMY_SECS)
    }

    /// The last reading of one input that is kept.
    #[cfg(test)]
    pub(super) fn cached_input(&self, pid: i32) -> Option<f64> {
        if pid == 0x2F {
            self.inputs.level_pct.map(|(v, _)| v)
        } else if pid == J1939_KEY_BASE + 185 {
            self.inputs.truck_km_per_l.map(|(v, _)| v)
        } else {
            self.inputs.rate.get(&pid).map(|(v, _)| *v)
        }
    }

    /// What the fuel rate is worked out from. A reading that is older than
    /// the longest gap does not count: an engine speed of 0 from before the
    /// start must not turn the fuel off for the whole drive.
    fn rate_inputs(&self) -> FuelRateInputs {
        let held = |key: i32| self.fresh(self.inputs.rate.get(&key).copied(), MAX_GAP_SECS);
        FuelRateInputs {
            pid_015e_lph: held(0x5E),
            pid_0110_maf_gs: held(0x10),
            pid_0144_equiv_ratio: held(0x44),
            pid_010b_map_kpa: held(0x0B),
            pid_010f_iat_c: held(0x0F),
            pid_010c_rpm: held(0x0C),
            spn_183_lph: held(J1939_KEY_BASE + 183),
            pid_019d_gs: held(0x9D),
        }
    }
}

impl Worker {
    /// Ensures the active car's saved fuel totals are loaded before feeding or
    /// reading values. Switching cars saves the previous car first.
    pub(super) fn ensure_fuel_totals_loaded(&mut self) {
        let pretend = matches!(self.route.kind.as_str(), "demo" | "replay");
        if self.fuel_totals.loaded_car == self.own.car && self.fuel_totals.pretend == pretend {
            return;
        }
        if !self.fuel_totals.loaded_car.is_empty() || self.fuel_totals.pretend != pretend {
            self.end_below_empty(false);
        }
        self.save_fuel_totals();
        let mut integrator = FuelEconomyIntegrator::new();
        if !self.own.car.is_empty()
            && !pretend
            && let Some(p) = &self.fuel_totals.path
        {
            let _one = FILE.lock();
            if let Some(stored) = load_map(p).and_then(|mut cars| cars.remove(&self.own.car))
                && let Err(err) = integrator.restore(stored.into())
            {
                eprintln!("{}: {err}", p.display());
            }
        }
        if self.fuel_totals.loaded_car.is_empty() && self.fuel_totals.new_trip {
            integrator.take_trip_from(&self.fuel_totals.integrator);
        }
        integrator.trip_running = self.trip_running;
        // What the trip burned keeps the price it had.
        if integrator.price_per_litre != self.own.fuel_price_per_litre {
            integrator.set_price(self.own.fuel_price_per_litre, true);
        }
        // The first seconds of a connection belong to the car that is known
        // only now; what came from another car does not.
        if !self.fuel_totals.loaded_car.is_empty() || self.fuel_totals.pretend != pretend {
            self.fuel_totals.forget_inputs();
        }
        self.fuel_totals.new_trip = false;
        self.fuel_totals.integrator = integrator;
        self.fuel_totals.loaded_car.clone_from(&self.own.car);
        self.fuel_totals.pretend = pretend;
    }

    /// Takes over what the garage says about the tank of the car.
    pub(super) fn take_tank_settings(&mut self, was: &OwnValues) {
        let own = &self.own;
        let fuel = &mut self.fuel_totals;
        fuel.below_empty
            .set_empty_reading(own.fuel_empty_reading_percent.unwrap_or(0.0));
        let reserve = own
            .fuel_reserve_below_empty_litres
            .filter(|l| l.is_finite() && *l >= 0.0);
        if was.car == own.car {
            const LEVEL: &str = "pid:012F";
            if was.chains.get(LEVEL) != own.chains.get(LEVEL) {
                fuel.below_empty.discard();
            }
            // What was learned here comes back from the garage and is no
            // correction.
            if reserve != fuel.reserve_l {
                fuel.below_empty.keep_reserve();
            }
        }
        fuel.reserve_l = reserve;
        fuel.tank_l = self.car_settings.tank_litres;
    }

    /// The connection ends, and with it what was counted below empty.
    pub(super) fn end_below_empty(&mut self, closing: bool) {
        self.fuel_totals.rate_source = None;
        if let Some(litres) = self.fuel_totals.below_empty.end() {
            self.learn_reserve(litres, closing);
        }
    }

    /// Keeps the most the tank ever gave below empty, never from a recording.
    /// The window writes the garage, and takes what the demo car gave only for
    /// the demo car; while the program closes there is no window any more.
    fn learn_reserve(&mut self, litres: f64, closing: bool) {
        let fuel = &mut self.fuel_totals;
        let litres = (litres * 1000.0).round() / 1000.0;
        let demo = fuel.pretend && self.route.kind == "demo";
        if fuel.loaded_car.is_empty() || fuel.pretend && (!demo || closing) {
            return;
        }
        let Some(litres) = learned_reserve(fuel.reserve_l, litres, fuel.tank_l) else {
            return;
        };
        fuel.reserve_l = Some(litres);
        let car = fuel.loaded_car.clone();
        if closing {
            if let Some(path) = &fuel.garage
                && let Err(err) = crate::garage::learn_reserve(path, &car, litres)
            {
                eprintln!("{}: {err}", path.display());
            }
            return;
        }
        self.emit(
            "fuel_reserve_learned",
            serde_json::json!({ "carId": car, "litres": litres, "demo": demo }),
        );
    }

    /// Saves the active car's fuel economy totals atomically.
    pub(super) fn save_fuel_totals(&mut self) {
        self.fuel_totals.written = Some(Instant::now());
        let car = &self.fuel_totals.loaded_car;
        if car.is_empty() || self.fuel_totals.pretend || self.is_deleted(car) {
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

    /// The garage was saved with these cars. The totals of a car that is gone
    /// go as well, and it is not written down again.
    pub(super) fn set_garage_cars(&mut self, ids: Vec<String>) {
        self.garage_cars = Some(ids);
        if self.is_deleted(&self.fuel_totals.loaded_car) {
            self.fuel_totals.integrator = FuelEconomyIntegrator::new();
            self.fuel_totals.integrator.trip_running = self.trip_running;
        }
    }

    /// Whether this car is not in the garage any more. Until the garage was
    /// saved once nobody knows, so then it is there.
    pub(super) fn is_deleted(&self, car: &str) -> bool {
        (self.garage_cars.as_ref())
            .is_some_and(|ids| !car.is_empty() && !ids.iter().any(|id| id == car))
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
                if scope == FuelResetScope::Trip && self.own.car.is_empty() {
                    self.fuel_totals.new_trip = true;
                }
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

    /// Gap events of failed readings in one tick. Called for every tick of
    /// the live loop.
    pub(super) fn note_fuel_economy_gaps(&mut self, rows: &[LiveRow], asked_missing: &[i32]) {
        // Also while the integrator is off: calculated values worked out
        // before it was switched off are still shown.
        for row in rows {
            if !Self::row_failed(row) {
                continue;
            }
            if row.pid == 0x0D {
                self.fuel_totals.integrator.on_speed_gap();
            } else if Self::fuel_input(row.pid) {
                self.fuel_totals.integrator.on_fuel_gap();
                self.fuel_totals.forget_input(row.pid);
            } else if row.pid == 0x44 {
                // [0144] changes the rate worked out from [0110].
                self.fuel_totals.forget_input(row.pid);
            } else if row.pid == J1939_KEY_BASE + 185 {
                // Truck economy fails on its own and is forgotten whether
                // the integrator is on or off.
                self.fuel_totals.forget_input(row.pid);
            } else if row.pid == 0x2F {
                self.fuel_totals.miss_level();
            }
        }
        for &pid in asked_missing {
            if pid == 0x0D {
                self.fuel_totals.integrator.on_speed_gap();
            } else if Self::fuel_input(pid) {
                self.fuel_totals.integrator.on_fuel_gap();
            }
            if pid == 0x2F {
                self.fuel_totals.miss_level();
            } else {
                // An asked input that did not come back is no longer known.
                self.fuel_totals.forget_input(pid);
            }
        }
    }

    /// The chain of a standard PID was worked out and has no value. That is a
    /// failed reading of the input, and the last fuel level is no longer true,
    /// unless the answer the chain needs is only missing (unanswered): then
    /// it is a missed answer like one of [012F] itself.
    pub(super) fn note_chain_without_value(&mut self, pid: i32, unanswered: bool) {
        if pid == 0x2F {
            if unanswered {
                self.fuel_totals.miss_level();
                return;
            }
            self.fuel_totals.forget_input(pid);
            return;
        }
        self.note_fuel_economy_gaps(&[], &[pid]);
    }

    /// Whether fuel is requested now: the car's fuel source is requested, all
    /// of its inputs for speed density. A truck sends spn{183} by itself.
    fn fuel_requested(&self, wanted: &[i32]) -> bool {
        if self.truck_connected() {
            return true;
        }
        let source = self.chosen_fuel_source_pids();
        !source.is_empty() && source.iter().all(|pid| wanted.contains(pid))
    }

    /// An input that is no longer requested is not a gap: nobody asks for it
    /// any more. Its open interval is closed all the same, so the time it was
    /// not requested adds nothing, and its last value is cleared, so values
    /// that depend on it are invalid while it is not requested. Checks the
    /// current polling plan against the previous one.
    pub(super) fn note_fuel_economy_plan(&mut self) {
        let wanted = self.data_wanted();
        // A cached input that nobody asks for any more is not used again,
        // even while it is still fresh.
        let truck = self.truck_connected();
        let cached: Vec<i32> = self
            .fuel_totals
            .inputs
            .rate
            .keys()
            .copied()
            .chain(self.fuel_totals.inputs.level_pct.map(|_| 0x2F))
            .chain(
                self.fuel_totals
                    .inputs
                    .truck_km_per_l
                    .map(|_| J1939_KEY_BASE + 185),
            )
            .collect();
        for pid in cached {
            let asked = wanted.contains(&pid)
                || (truck && (pid == J1939_KEY_BASE + 183 || pid == J1939_KEY_BASE + 185));
            if !asked {
                self.fuel_totals.forget_input(pid);
            }
        }
        let speed = wanted.contains(&0x0D);
        let fuel = self.fuel_requested(&wanted);
        if self.fuel_totals.plan_known {
            if self.fuel_totals.speed_in_plan && !speed {
                self.fuel_totals.integrator.on_speed_not_requested();
            }
            if self.fuel_totals.fuel_in_plan && !fuel {
                self.fuel_totals.integrator.on_fuel_not_requested();
            }
        }
        if self.fuel_totals.plan_known || speed || fuel {
            self.fuel_totals.speed_in_plan = speed;
            self.fuel_totals.fuel_in_plan = fuel;
            self.fuel_totals.plan_known = true;
        }
    }

    /// Feeds live rows into the integrator of distance and fuel, whether a
    /// trip is running or not.
    pub(super) fn feed_fuel_economy(&mut self, rows: &[LiveRow]) {
        if !self.own.integrator_on {
            return;
        }
        self.ensure_fuel_totals_loaded();
        let mut speed: Option<(f64, f64)> = None;
        let mut level: Option<(f64, f64)> = None;
        // The time of a reading that says anew how much fuel flows.
        let mut fuel_time = None;
        for row in rows {
            let read = (!Self::row_failed(row)).then_some((row.value, row.time));
            match row.pid {
                0x0D => speed = read.or(speed),
                0x2F => {
                    // A failed row was counted by note_fuel_economy_gaps.
                    if let Some(read) = read {
                        self.fuel_totals.inputs.level_pct = Some(read);
                        self.fuel_totals.inputs.level_misses = 0;
                    }
                    level = read.or(level);
                }
                pid if pid == J1939_KEY_BASE + 185 => {
                    self.fuel_totals.inputs.truck_km_per_l = read;
                }
                pid if pid == 0x44 || Self::fuel_input(pid) => {
                    let held = &mut self.fuel_totals.inputs.rate;
                    match read {
                        Some(read) => held.insert(pid, read),
                        None => held.remove(&pid),
                    };
                    // These three change the rate of another one, they do not
                    // say one.
                    if !matches!(pid, 0x44 | 0x0C | 0x0F) && read.is_some() {
                        fuel_time = Some(row.time);
                    }
                }
                _ => continue,
            }
            self.fuel_totals.note_time(row.time);
        }
        if let Some((pct, t)) = level {
            let stands = self.fuel_totals.stands_still();
            if let Some(litres) = self.fuel_totals.below_empty.level(pct, t, stands) {
                self.learn_reserve(litres, false);
            }
        }
        if let Some((speed, t)) = speed {
            self.fuel_totals.integrator.feed_speed(speed, t);
        }
        // While the fuel source is not requested, a reading of some other
        // fuel input (for example [010B] shown on its own) says nothing about
        // a requested fuel source: it is neither fed nor a gap.
        if let Some(t) = fuel_time
            && (!self.fuel_totals.plan_known || self.fuel_totals.fuel_in_plan)
        {
            match compute_fuel_rate(&self.fuel_totals.rate_inputs(), &self.car_settings) {
                Some(rate) => {
                    let fuel = &mut self.fuel_totals;
                    if fuel.rate_source.replace(rate.source) != Some(rate.source) {
                        fuel.below_empty.fuel_gap();
                    }
                    fuel.integrator.feed_fuel_rate(rate.litres_per_hour, t);
                }
                None => self.fuel_totals.integrator.on_fuel_gap(),
            }
        }
        self.count_below_empty();
    }

    /// Passes on what the readings of this round added, and the gaps.
    fn count_below_empty(&mut self) {
        let fuel = &mut self.fuel_totals;
        match fuel.integrator.take_added_fuel() {
            Some(added) => fuel.below_empty.fuel(added),
            None if !fuel.integrator.counts_fuel() => fuel.below_empty.fuel_gap(),
            None => {}
        }
        match fuel.integrator.take_added_distance() {
            Some(added) => fuel.below_empty.distance(added),
            None if !fuel.integrator.counts_distance() => fuel.below_empty.distance_gap(),
            None => {}
        }
    }

    /// Whether the two estimates of what is left mean something: only after
    /// the level reached empty.
    pub(super) fn below_empty_counts(&self) -> bool {
        self.own.integrator_on && self.fuel_totals.below_empty.counting()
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
                .truck_km_per_l()
                .or_else(|| ig.economy_expected(tank, self.fuel_totals.fuel_log_l_per_100km)),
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
                compute_fuel_remaining(self.fuel_totals.level_pct(), tank)
            }
            BuiltInDerived::DistanceToEmpty => {
                self.worked_out(derived, |d| self.eval_built_in_derived(d))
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
            BuiltInDerived::TripIdleTime => self.sink.trip_metrics()[0],
            BuiltInDerived::TripIdleFuel => self.sink.trip_metrics()[1],
            BuiltInDerived::TripIdleFuelRate => self.sink.trip_metrics()[2],
            BuiltInDerived::TripCO2 => self.sink.trip_metrics()[3],
            BuiltInDerived::TripCO2PerKm => self.sink.trip_metrics()[4],
            BuiltInDerived::TripAvgSpeed => self.sink.trip_metrics()[5],
            BuiltInDerived::TripMovingAvgSpeed => self.sink.trip_metrics()[6],
            BuiltInDerived::TripMaxSpeed => self.sink.trip_metrics()[7],
            BuiltInDerived::FuelBelowEmpty => (self.own.integrator_on)
                .then(|| self.fuel_totals.below_empty.fuel_below_empty())
                .flatten(),
            BuiltInDerived::DistanceBelowEmpty => (self.own.integrator_on)
                .then(|| self.fuel_totals.below_empty.distance_below_empty())
                .flatten(),
            BuiltInDerived::FuelReserveBelowEmpty => self
                .own
                .fuel_reserve_below_empty_litres
                .filter(|l| !self.own.car.is_empty() && l.is_finite() && *l >= 0.0),
            // Worked out from the values above with their chains.
            BuiltInDerived::FuelBelowEmptyPercent
            | BuiltInDerived::FuelReserveRemainingBelowEmpty
            | BuiltInDerived::DistanceReserveRemainingBelowEmpty => {
                self.worked_out(derived, |d| self.eval_built_in_derived(d))
            }
        }
    }

    /// The calculated values this one is worked out from.
    pub(super) fn derived_sources(derived: BuiltInDerived) -> &'static [BuiltInDerived] {
        use BuiltInDerived as D;
        match derived {
            D::DistanceToEmpty => &[D::FuelRemaining, D::FuelEconomy],
            D::FuelBelowEmptyPercent => &[D::FuelBelowEmpty],
            D::FuelReserveRemainingBelowEmpty => &[D::FuelReserveBelowEmpty, D::FuelBelowEmpty],
            D::DistanceReserveRemainingBelowEmpty => {
                &[D::FuelReserveRemainingBelowEmpty, D::FuelEconomy]
            }
            _ => &[],
        }
    }

    /// A value of [`Self::derived_sources`], from its sources.
    fn worked_out(
        &self,
        derived: BuiltInDerived,
        value: impl Fn(BuiltInDerived) -> Option<f64>,
    ) -> Option<f64> {
        let sources: Vec<Option<f64>> = (Self::derived_sources(derived).iter())
            .map(|&d| value(d))
            .collect();
        self.combine_derived(derived, &sources)
    }

    pub(super) fn combine_derived(
        &self,
        derived: BuiltInDerived,
        sources: &[Option<f64>],
    ) -> Option<f64> {
        match (derived, sources) {
            (
                BuiltInDerived::DistanceToEmpty
                | BuiltInDerived::DistanceReserveRemainingBelowEmpty,
                &[fuel, economy],
            ) => compute_distance_to_empty(fuel, economy),
            (BuiltInDerived::FuelBelowEmptyPercent, &[Some(fuel)]) => self
                .car_settings
                .tank_litres
                .map(|tank| fuel * 100.0 / tank),
            (BuiltInDerived::FuelReserveRemainingBelowEmpty, &[reserve, used]) => self
                .below_empty_counts()
                .then(|| compute_reserve_remaining(reserve, used))
                .flatten(),
            _ => None,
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
}
