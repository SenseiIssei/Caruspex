//! Shared per-car fuel rate, integrated distance/fuel totals, fuel economy
//! variants, and fuel cost built on `INTEGRAL(x)` with the gap rule.
//!
//! Totals accumulate continuously whenever speed or fuel-rate readings arrive
//! at the worker, independent of whether a trip is defined or started.

use std::collections::VecDeque;

use crate::custom_pids::{
    CarSetting, CarSettings, CustomPid, EquationState, EquationValue, EquationValues,
    TorqueEquation,
};

/// Dedicated key range for built-in derived values, well above imported user
/// PIDs (`USER_KEY_BASE = 0x20_0000`) and below `CAR_KEY_BASE = 0x7000_0000`.
pub const BUILTIN_DERIVED_KEY_BASE: i32 = 0x6000_0000;

/// Internal state keys inside `FuelEconomyIntegrator`'s `EquationState`.
const DIST_STATE_KEY: i32 = 1;
const FUEL_STATE_KEY: i32 = 2;

/// The longest time between two readings of an input that still counts, in
/// seconds. Same limit as the trip computer (`max_gap_seconds`), so both show
/// the same after the computer slept with the connection open.
pub const MAX_GAP_SECS: f64 = 5.0;

/// The most segments a recent window keeps. About 25 KB.
const MAX_RECENT_SEGMENTS: usize = 1024;
/// The newest segments that are never merged: 85 minutes, longer than the
/// time window.
const FINE_SEGMENTS: usize = 512;
/// Measured time in one segment of the long windows, in seconds.
const RECENT_BUCKET_SECS: f64 = 10.0;
/// Span and segment length of the five second window.
const SHORT_WINDOW_SECS: f64 = 5.0;
const SHORT_BUCKET_SECS: f64 = 0.1;

/// Distance a long-term average needs before it says something, in km.
const MIN_AVERAGE_KM: f64 = 5.0;
/// From here on the saved total counts before the fuel log, in km.
const GOOD_AVERAGE_KM: f64 = 50.0;
/// Distance over which the recent economy takes over from the average.
const TAKE_OVER_KM: f64 = 50.0;

/// Shared economy calculation in km/l from distance (km) and fuel (l).
///
/// - Stopped while using fuel (`distance == 0`, `fuel > 0`): `Some(0.0)`.
/// - Moving with zero fuel (`distance > 0`, `fuel == 0`): `Some(f64::INFINITY)`.
/// - Both zero, negative, or non-finite: `None`.
pub fn economy_km_per_l(distance_km: f64, fuel_litres: f64) -> Option<f64> {
    if !distance_km.is_finite()
        || !fuel_litres.is_finite()
        || distance_km < 0.0
        || fuel_litres < 0.0
    {
        return None;
    }
    if fuel_litres > 0.0 {
        Some(distance_km / fuel_litres)
    } else if distance_km > 0.0 {
        Some(f64::INFINITY)
    } else {
        None
    }
}

/// Instantaneous cost per km from speed (km/h), fuel rate (l/h), and price
/// per litre.
///
/// - Stopped while using fuel: `Some(f64::INFINITY)`.
/// - Moving with zero fuel: `Some(0.0)`.
/// - Missing/invalid price, negative/non-finite input, or both zero: `None`.
pub fn instant_cost_per_km(
    speed_kmh: Option<f64>,
    fuel_rate_lph: Option<f64>,
    price_per_litre: Option<f64>,
) -> Option<f64> {
    let price = price_per_litre.filter(|p| p.is_finite() && *p > 0.0)?;
    let speed = speed_kmh.filter(|v| v.is_finite() && *v >= 0.0)?;
    let rate = fuel_rate_lph.filter(|v| v.is_finite() && *v >= 0.0)?;
    if speed > 0.0 {
        Some((rate / speed) * price)
    } else if rate > 0.0 {
        Some(f64::INFINITY)
    } else {
        None
    }
}

/// Trip cost per km from accumulated trip cost and trip distance.
pub fn trip_cost_per_km(trip_cost: Option<f64>, distance_km: Option<f64>) -> Option<f64> {
    let cost = trip_cost.filter(|c| c.is_finite() && *c >= 0.0)?;
    let dist = distance_km.filter(|d| d.is_finite() && *d > 0.0)?;
    Some(cost / dist)
}

/// Which fuel-rate input produced `val{FuelRate}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuelRateSource {
    /// Standard Mode 01 `[015E]` (l/h).
    EngineFuelRate,
    /// Standard Mode 01 `[0110]` MAF (g/s) with AFR and fuel density.
    Maf,
    /// Speed density from `[010B]`, `[010F]`, `[010C]`, and `car{Displacement}`.
    SpeedDensity,
    /// J1939 `spn{183}` (l/h).
    J1939Spn183,
    /// Standard Mode 01 `[019D]` (g/s) with fuel density.
    EngineFuelMassRate,
}

/// Inputs available for computing `val{FuelRate}` in one round.
#[derive(Clone, Copy, Debug, Default)]
pub struct FuelRateInputs {
    pub pid_015e_lph: Option<f64>,
    pub pid_0110_maf_gs: Option<f64>,
    pub pid_0144_equiv_ratio: Option<f64>,
    pub pid_010b_map_kpa: Option<f64>,
    pub pid_010f_iat_c: Option<f64>,
    pub pid_010c_rpm: Option<f64>,
    pub spn_183_lph: Option<f64>,
    pub pid_019d_gs: Option<f64>,
}

/// Computed fuel rate in l/h along with source and roughness metadata.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FuelRateReading {
    pub litres_per_hour: f64,
    pub source: FuelRateSource,
    /// True for MAF on a diesel and speed density on any car.
    pub rough: bool,
}

/// Computes `val{FuelRate}` in default source priority order:
/// `[015E]`, `[0110]`, speed density, `spn{183}` / `[019D]`.
///
/// A fresh engine speed below 300 rpm means zero fuel use.
pub fn compute_fuel_rate(inputs: &FuelRateInputs, car: &CarSettings) -> Option<FuelRateReading> {
    let valid_rate = |v: Option<f64>| v.filter(|x| x.is_finite() && *x >= 0.0);
    let is_diesel = car.engine_fuel == Some(2.0);
    let afr = CarSetting::AirFuelRatio.value(car).unwrap_or(14.7);
    let density = CarSetting::FuelDensity.value(car).unwrap_or(0.745);

    // Determine which source is present (order: [015E], [0110], speed density, spn{183}, [019D]).
    let reading = if let Some(lph) = valid_rate(inputs.pid_015e_lph) {
        Some(FuelRateReading {
            litres_per_hour: lph,
            source: FuelRateSource::EngineFuelRate,
            rough: false,
        })
    } else if let Some(maf) = valid_rate(inputs.pid_0110_maf_gs) {
        let eq = inputs
            .pid_0144_equiv_ratio
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(1.0);
        let lph = maf * 3.6 / (afr * eq * density);
        lph.is_finite().then_some(FuelRateReading {
            litres_per_hour: lph.max(0.0),
            source: FuelRateSource::Maf,
            rough: is_diesel,
        })
    } else if let (Some(map), Some(iat), Some(rpm), Some(disp)) = (
        inputs
            .pid_010b_map_kpa
            .filter(|v| v.is_finite() && *v > 0.0),
        inputs
            .pid_010f_iat_c
            .filter(|v| v.is_finite() && *v > -200.0),
        inputs.pid_010c_rpm.filter(|v| v.is_finite() && *v >= 0.0),
        car.displacement_litres
            .filter(|v| v.is_finite() && *v > 0.0),
    ) {
        // Ideal gas speed-density estimate (4-stroke, VE = 0.85, M_air = 28.97 g/mol, R = 8.3145).
        let temp_k = iat + 273.15;
        let ve = 0.85;
        let maf_gs = (rpm / 120.0) * disp * ve * (map * 28.97) / (8.3145 * temp_k);
        let lph = (maf_gs * 3.6 / (afr * density)).max(0.0);
        lph.is_finite().then_some(FuelRateReading {
            litres_per_hour: lph,
            source: FuelRateSource::SpeedDensity,
            rough: true,
        })
    } else if let Some(lph) = valid_rate(inputs.spn_183_lph) {
        Some(FuelRateReading {
            litres_per_hour: lph,
            source: FuelRateSource::J1939Spn183,
            rough: false,
        })
    } else if let Some(gs) = valid_rate(inputs.pid_019d_gs) {
        let lph = (gs * 3.6 / density).max(0.0);
        lph.is_finite().then_some(FuelRateReading {
            litres_per_hour: lph,
            source: FuelRateSource::EngineFuelMassRate,
            rough: false,
        })
    } else {
        None
    }?;

    // Fresh engine speed below 300 rpm means zero fuel use.
    if inputs
        .pid_010c_rpm
        .is_some_and(|rpm| rpm.is_finite() && (0.0..300.0).contains(&rpm))
    {
        return Some(FuelRateReading {
            litres_per_hour: 0.0,
            ..reading
        });
    }
    Some(reading)
}

/// Some integrated intervals in a row, for the recent windows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct RecentSegment {
    dt_secs: f64,
    distance_km: f64,
    fuel_litres: f64,
}

impl RecentSegment {
    fn add(&mut self, other: RecentSegment) {
        self.dt_secs += other.dt_secs;
        self.distance_km += other.distance_km;
        self.fuel_litres += other.fuel_litres;
    }
}

/// Distance and fuel counted while both were being read. An economy is only
/// worked out from these: a board that shows nothing but the speed must not
/// make the car look thriftier than it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairedTotals {
    pub distance_km: f64,
    pub fuel_l: f64,
}

impl PairedTotals {
    fn economy(self) -> Option<f64> {
        economy_km_per_l(self.distance_km, self.fuel_l)
    }
}

/// Configurable recent-window spans (per car).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecentWindowConfig {
    /// Time window in seconds (default 30 min = 1800 s of measured time).
    pub time_secs: f64,
    /// Distance window in km (default 100 km).
    pub distance_km: f64,
    /// Fuel window multiplier of `car{TankCapacity}` (default 2.0).
    pub tank_multiplier: f64,
    /// Fallback distance window in km when `car{TankCapacity}` is unset (default 500 km).
    pub fallback_distance_km: f64,
}

impl Default for RecentWindowConfig {
    fn default() -> Self {
        Self {
            time_secs: 1800.0,
            distance_km: 100.0,
            tank_multiplier: 2.0,
            fallback_distance_km: 500.0,
        }
    }
}

/// Snapshot of persisted per-car distance, fuel, and cost totals.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FuelTotalsSnapshot {
    pub distance_trip_km: f64,
    pub fuel_trip_l: f64,
    pub trip_cost_before: f64,
    pub trip_fuel_before: f64,
    pub distance_since_reset_km: f64,
    pub fuel_since_reset_l: f64,
    pub distance_all_time_km: f64,
    pub fuel_all_time_l: f64,
    pub counted_secs: f64,
    pub skipped_secs: f64,
    pub paired_trip: PairedTotals,
    pub paired_since_reset: PairedTotals,
    pub paired_all_time: PairedTotals,
    /// Price of the trip's fuel since `trip_fuel_before`, None without one.
    pub trip_price: Option<f64>,
}

impl FuelTotalsSnapshot {
    /// Validates that no field is negative or non-finite.
    pub fn is_valid(&self) -> bool {
        let vals = [
            self.distance_trip_km,
            self.fuel_trip_l,
            self.trip_cost_before,
            self.trip_fuel_before,
            self.distance_since_reset_km,
            self.fuel_since_reset_l,
            self.distance_all_time_km,
            self.fuel_all_time_l,
            self.counted_secs,
            self.skipped_secs,
            self.paired_trip.distance_km,
            self.paired_trip.fuel_l,
            self.paired_since_reset.distance_km,
            self.paired_since_reset.fuel_l,
            self.paired_all_time.distance_km,
            self.paired_all_time.fuel_l,
            self.trip_price.unwrap_or_default(),
        ];
        vals.iter().all(|v| v.is_finite() && *v >= 0.0)
    }
}

/// One interval of recent fuel economy, or several combined ones.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SavedFuelInterval {
    pub seconds: f64,
    pub distance_km: f64,
    pub fuel_litres: f64,
}

/// Recent fuel economy windows as they are kept for a car. Oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SavedFuelWindows {
    /// The five second window.
    pub short: Vec<SavedFuelInterval>,
    /// The time, distance and fuel windows.
    pub recent: Vec<SavedFuelInterval>,
}

/// Saves and restores recent fuel economy windows independently of how they
/// are stored. A replacement window buffer implements this trait instead.
pub trait RecentFuelWindows {
    fn save_recent_windows(&self) -> SavedFuelWindows;
    /// Replaces the windows in memory. On an error nothing is changed.
    fn restore_recent_windows(&mut self, saved: SavedFuelWindows) -> Result<(), &'static str>;
}

impl RecentFuelWindows for FuelEconomyIntegrator {
    fn save_recent_windows(&self) -> SavedFuelWindows {
        let out = |buf: &VecDeque<RecentSegment>| {
            buf.iter()
                .map(|s| SavedFuelInterval {
                    seconds: s.dt_secs,
                    distance_km: s.distance_km,
                    fuel_litres: s.fuel_litres,
                })
                .collect()
        };
        SavedFuelWindows {
            short: out(&self.recent_5s),
            recent: out(&self.recent),
        }
    }

    fn restore_recent_windows(&mut self, saved: SavedFuelWindows) -> Result<(), &'static str> {
        let valid = |s: &SavedFuelInterval| {
            [s.seconds, s.distance_km, s.fuel_litres]
                .iter()
                .all(|v| v.is_finite() && *v >= 0.0)
        };
        if saved.recent.len() > MAX_RECENT_SEGMENTS
            || !saved.short.iter().chain(&saved.recent).all(valid)
        {
            return Err("damaged recent fuel economy windows");
        }
        let back = |list: Vec<SavedFuelInterval>| -> VecDeque<RecentSegment> {
            list.into_iter()
                .map(|s| RecentSegment {
                    dt_secs: s.seconds,
                    distance_km: s.distance_km,
                    fuel_litres: s.fuel_litres,
                })
                .collect()
        };
        self.recent_5s = back(saved.short);
        self.recent = back(saved.recent);
        Self::trim_by_time(&mut self.recent_5s, SHORT_WINDOW_SECS);
        self.on_disconnect();
        Ok(())
    }
}

/// Single-value adapter for evaluating `INTEGRAL(val{x})`.
struct SingleRate(f64);

impl EquationValues for SingleRate {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, _name: &str) -> Option<EquationValue> {
        Some(EquationValue::Number(self.0))
    }
    fn by_pid(&self, _pid: &str) -> Option<EquationValue> {
        None
    }
}

/// Shared per-car integrator built on `INTEGRAL(x)` with the gap rule.
///
/// Distance and fuel are two independent `INTEGRAL(x)` accumulators. Each
/// counts only intervals between consecutive good readings of its own input
/// and skips its own gap events (disconnect, pause, exclusive scan, failed or
/// invalid reading, backwards clock) and every interval
/// longer than [`MAX_GAP_SECS`].
/// Totals accumulate continuously independent of whether a trip is running.
pub struct FuelEconomyIntegrator {
    eq_integral: TorqueEquation,
    state: EquationState,
    last_dist_acc: f64,
    last_fuel_acc: f64,
    last_speed_time: Option<f64>,
    last_fuel_time: Option<f64>,
    speed_open: bool,
    fuel_open: bool,
    pub last_speed_kmh: Option<f64>,
    pub last_fuel_rate_lph: Option<f64>,
    pub trip_running: bool,
    pub price_per_litre: Option<f64>,
    pub config: RecentWindowConfig,
    totals: FuelTotalsSnapshot,
    recent_5s: VecDeque<RecentSegment>,
    recent: VecDeque<RecentSegment>,
    /// What the last speed and the last fuel reading added, until taken.
    added_distance: Option<Increment>,
    added_fuel: Option<Increment>,
}

impl Default for FuelEconomyIntegrator {
    fn default() -> Self {
        Self::new()
    }
}

impl FuelEconomyIntegrator {
    pub fn new() -> Self {
        Self {
            eq_integral: TorqueEquation::new("INTEGRAL(val{x})"),
            state: EquationState::new(),
            last_dist_acc: 0.0,
            last_fuel_acc: 0.0,
            last_speed_time: None,
            last_fuel_time: None,
            speed_open: false,
            fuel_open: false,
            last_speed_kmh: None,
            last_fuel_rate_lph: None,
            trip_running: false,
            price_per_litre: None,
            config: RecentWindowConfig::default(),
            totals: FuelTotalsSnapshot::default(),
            recent_5s: VecDeque::new(),
            recent: VecDeque::new(),
            added_distance: None,
            added_fuel: None,
        }
    }

    /// The distance (km) the last speed reading added, once.
    pub fn take_added_distance(&mut self) -> Option<Increment> {
        self.added_distance.take()
    }

    /// The fuel (l) the last fuel reading added, once.
    pub fn take_added_fuel(&mut self) -> Option<Increment> {
        self.added_fuel.take()
    }

    /// Whether the distance is counted without a gap right now.
    pub fn counts_distance(&self) -> bool {
        self.speed_open
    }

    /// Whether the fuel is counted without a gap right now.
    pub fn counts_fuel(&self) -> bool {
        self.fuel_open
    }

    pub fn restore(&mut self, snap: FuelTotalsSnapshot) -> Result<(), &'static str> {
        if !snap.is_valid() {
            return Err("damaged fuel economy totals");
        }
        self.price_per_litre = snap.trip_price;
        self.totals = snap;
        self.on_disconnect();
        Ok(())
    }

    pub fn snapshot(&self) -> FuelTotalsSnapshot {
        FuelTotalsSnapshot {
            trip_price: self.price_per_litre,
            ..self.totals.clone()
        }
    }

    /// Updates the active mixed-tank price per litre (reusing PR #578 semantics).
    pub fn set_price(&mut self, per_litre: Option<f64>, from_now: bool) {
        let valid = per_litre.filter(|p| p.is_finite() && *p > 0.0);
        if from_now {
            if let Some(cost) = self.trip_fuel_cost() {
                self.totals.trip_cost_before = cost;
                self.totals.trip_fuel_before = self.totals.fuel_trip_l;
            }
        } else {
            self.totals.trip_cost_before = 0.0;
            self.totals.trip_fuel_before = 0.0;
        }
        self.price_per_litre = valid;
    }

    /// Goes on with the trip of `other`: it began before the car was known.
    pub fn take_trip_from(&mut self, other: &Self) {
        self.totals.distance_trip_km = other.totals.distance_trip_km;
        self.totals.fuel_trip_l = other.totals.fuel_trip_l;
        self.totals.trip_cost_before = other.totals.trip_cost_before;
        self.totals.trip_fuel_before = other.totals.trip_fuel_before;
        self.totals.paired_trip = other.totals.paired_trip;
    }

    pub fn start_trip(&mut self) {
        self.trip_running = true;
    }

    pub fn pause_trip(&mut self) {
        self.trip_running = false;
    }

    pub fn reset_trip(&mut self) {
        self.totals.distance_trip_km = 0.0;
        self.totals.fuel_trip_l = 0.0;
        self.totals.trip_cost_before = 0.0;
        self.totals.trip_fuel_before = 0.0;
        self.totals.paired_trip = PairedTotals::default();
    }

    pub fn reset_since_reset(&mut self) {
        self.totals.distance_since_reset_km = 0.0;
        self.totals.fuel_since_reset_l = 0.0;
        self.totals.paired_since_reset = PairedTotals::default();
    }

    pub fn reset_all_time(&mut self) {
        self.totals.distance_all_time_km = 0.0;
        self.totals.fuel_all_time_l = 0.0;
        self.totals.paired_all_time = PairedTotals::default();
        self.totals.counted_secs = 0.0;
        self.totals.skipped_secs = 0.0;
    }

    pub fn reset_recent(&mut self) {
        self.recent_5s.clear();
        self.recent.clear();
    }

    /// Gap event affecting all inputs (disconnect, pause, exclusive scan).
    pub fn on_gap_all(&mut self) {
        self.state.mark_gap_all();
        self.speed_open = false;
        self.fuel_open = false;
    }

    pub fn on_disconnect(&mut self) {
        self.on_gap_all();
        self.last_speed_kmh = None;
        self.last_fuel_rate_lph = None;
    }

    pub fn on_pause(&mut self) {
        self.on_gap_all();
    }

    pub fn on_exclusive_scan(&mut self) {
        self.on_gap_all();
    }

    /// Gap event affecting only speed (failed/invalid reading).
    pub fn on_speed_gap(&mut self) {
        self.state.mark_gap(DIST_STATE_KEY);
        self.speed_open = false;
        self.last_speed_kmh = None;
    }

    /// Gap event affecting only fuel rate (failed/invalid reading).
    pub fn on_fuel_gap(&mut self) {
        self.state.mark_gap(FUEL_STATE_KEY);
        self.fuel_open = false;
        self.last_fuel_rate_lph = None;
    }

    /// Speed is no longer requested, which is not a gap: closes the open
    /// distance interval and forgets the last speed, so nothing is added
    /// across the time it was not requested.
    pub fn on_speed_not_requested(&mut self) {
        self.state.mark_not_requested(DIST_STATE_KEY);
        self.speed_open = false;
        self.last_speed_kmh = None;
    }

    /// Fuel is no longer requested, which is not a gap: closes the open fuel
    /// interval and forgets the last fuel rate, so nothing is added across
    /// the time it was not requested and `val{FuelRate}` has no value.
    pub fn on_fuel_not_requested(&mut self) {
        self.state.mark_not_requested(FUEL_STATE_KEY);
        self.fuel_open = false;
        self.last_fuel_rate_lph = None;
    }

    /// Feeds one speed reading (km/h) at `now_secs`. Rejects negative,
    /// non-finite, or implausible (> 400 km/h) speeds as a gap event.
    pub fn feed_speed(&mut self, speed_kmh: f64, now_secs: f64) {
        if !speed_kmh.is_finite() || !(0.0..=400.0).contains(&speed_kmh) || !now_secs.is_finite() {
            self.on_speed_gap();
            return;
        }
        self.last_speed_kmh = Some(speed_kmh);
        let dt = match self.last_speed_time {
            Some(prev) if now_secs > prev => now_secs - prev,
            _ => 0.0,
        };
        if dt > MAX_GAP_SECS {
            self.state.mark_gap(DIST_STATE_KEY);
            self.speed_open = false;
        }
        if !self.speed_open && dt > 0.0 {
            self.totals.skipped_secs += dt;
        }
        let rate_km_per_sec = speed_kmh / 3600.0;
        let acc = self
            .eq_integral
            .value(
                &[],
                &SingleRate(rate_km_per_sec),
                Some(&mut self.state),
                DIST_STATE_KEY,
                now_secs,
            )
            .ok()
            .and_then(|v| v.number())
            .unwrap_or(self.last_dist_acc);
        let delta_km = (acc - self.last_dist_acc).max(0.0);
        self.last_dist_acc = acc;
        if self.speed_open && dt > 0.0 {
            self.totals.counted_secs += dt;
            self.added_distance = Some(Increment {
                from: now_secs - dt,
                to: now_secs,
                amount: delta_km,
            });
            self.totals.distance_since_reset_km += delta_km;
            self.totals.distance_all_time_km += delta_km;
            if self.trip_running {
                self.totals.distance_trip_km += delta_km;
            }
            if self.fuel_open && Self::fresh(self.last_fuel_time, now_secs) {
                self.add_paired(RecentSegment {
                    dt_secs: dt,
                    distance_km: delta_km,
                    fuel_litres: 0.0,
                });
            }
        }
        self.last_speed_time = Some(now_secs);
        self.speed_open = true;
    }

    /// Feeds one fuel-rate reading (l/h) at `now_secs`. Rejects negative or
    /// non-finite rates as a gap event.
    pub fn feed_fuel_rate(&mut self, fuel_rate_lph: f64, now_secs: f64) {
        if !fuel_rate_lph.is_finite() || fuel_rate_lph < 0.0 || !now_secs.is_finite() {
            self.on_fuel_gap();
            return;
        }
        self.last_fuel_rate_lph = Some(fuel_rate_lph);
        let dt = match self.last_fuel_time {
            Some(prev) if now_secs > prev => now_secs - prev,
            _ => 0.0,
        };
        if dt > MAX_GAP_SECS {
            self.state.mark_gap(FUEL_STATE_KEY);
            self.fuel_open = false;
        }
        let rate_l_per_sec = fuel_rate_lph / 3600.0;
        let acc = self
            .eq_integral
            .value(
                &[],
                &SingleRate(rate_l_per_sec),
                Some(&mut self.state),
                FUEL_STATE_KEY,
                now_secs,
            )
            .ok()
            .and_then(|v| v.number())
            .unwrap_or(self.last_fuel_acc);
        let delta_l = (acc - self.last_fuel_acc).max(0.0);
        self.last_fuel_acc = acc;
        if self.fuel_open && dt > 0.0 {
            self.added_fuel = Some(Increment {
                from: now_secs - dt,
                to: now_secs,
                amount: delta_l,
            });
            self.totals.fuel_since_reset_l += delta_l;
            self.totals.fuel_all_time_l += delta_l;
            if self.trip_running {
                self.totals.fuel_trip_l += delta_l;
            }
            if self.speed_open && Self::fresh(self.last_speed_time, now_secs) {
                self.add_paired(RecentSegment {
                    dt_secs: 0.0,
                    distance_km: 0.0,
                    fuel_litres: delta_l,
                });
            }
        }
        self.last_fuel_time = Some(now_secs);
        self.fuel_open = true;
    }

    /// Whether the other input was read at most [`MAX_GAP_SECS`] ago.
    fn fresh(last: Option<f64>, now_secs: f64) -> bool {
        last.is_some_and(|t| (now_secs - t).abs() <= MAX_GAP_SECS)
    }

    /// Counts an interval of one input while the other one is read as well.
    fn add_paired(&mut self, seg: RecentSegment) {
        let add = |to: &mut PairedTotals| {
            to.distance_km += seg.distance_km;
            to.fuel_l += seg.fuel_litres;
        };
        add(&mut self.totals.paired_all_time);
        add(&mut self.totals.paired_since_reset);
        if self.trip_running {
            add(&mut self.totals.paired_trip);
        }
        Self::push_segment(&mut self.recent_5s, seg, SHORT_BUCKET_SECS);
        Self::trim_by_time(&mut self.recent_5s, SHORT_WINDOW_SECS);
        Self::push_segment(&mut self.recent, seg, RECENT_BUCKET_SECS);
        if self.recent.len() > MAX_RECENT_SEGMENTS {
            Self::merge_shortest(&mut self.recent);
        }
    }

    /// Adds to the newest segment until that one is long enough. Fuel has no
    /// time of its own, so it never opens one and the list stays short.
    fn push_segment(buf: &mut VecDeque<RecentSegment>, seg: RecentSegment, bucket_secs: f64) {
        match buf.back_mut() {
            Some(last) if seg.dt_secs <= 0.0 || last.dt_secs < bucket_secs => last.add(seg),
            _ => buf.push_back(seg),
        }
    }

    /// Makes room by merging the two neighbours with the least time in them,
    /// but none of the newest [`FINE_SEGMENTS`]. What is old gets coarser
    /// evenly that way instead of ending in one big block.
    fn merge_shortest(buf: &mut VecDeque<RecentSegment>) {
        let old = buf.len() - FINE_SEGMENTS;
        let Some(at) = (1..old).min_by(|&a, &b| {
            let time = |i: usize| buf[i - 1].dt_secs + buf[i].dt_secs;
            time(a).total_cmp(&time(b))
        }) else {
            return;
        };
        if let Some(gone) = buf.remove(at) {
            buf[at - 1].add(gone);
        }
    }

    fn trim_by_time(buf: &mut VecDeque<RecentSegment>, max_secs: f64) {
        let mut total_t: f64 = buf.iter().map(|s| s.dt_secs).sum();
        while total_t > max_secs && buf.len() > 1 {
            let Some(front) = buf.front_mut() else {
                break;
            };
            let excess = total_t - max_secs;
            if front.dt_secs <= excess {
                total_t -= front.dt_secs;
                buf.pop_front();
            } else if front.dt_secs > 0.0 {
                let keep = (front.dt_secs - excess) / front.dt_secs;
                front.dt_secs *= keep;
                front.distance_km *= keep;
                front.fuel_litres *= keep;
                break;
            } else {
                buf.pop_front();
            }
        }
    }

    fn window_economy(&self, kind: WindowKind, limit: f64) -> Option<f64> {
        if limit <= 0.0 {
            return None;
        }
        let mut span = 0.0;
        let mut dist = 0.0;
        let mut fuel = 0.0;
        for seg in self.recent.iter().rev() {
            let seg_span = match kind {
                WindowKind::Time => seg.dt_secs,
                WindowKind::Distance => seg.distance_km,
                WindowKind::Fuel => seg.fuel_litres,
            };
            if span + seg_span <= limit || seg_span <= 0.0 {
                span += seg_span;
                dist += seg.distance_km;
                fuel += seg.fuel_litres;
            } else {
                let frac = ((limit - span) / seg_span).clamp(0.0, 1.0);
                dist += seg.distance_km * frac;
                fuel += seg.fuel_litres * frac;
                break;
            }
        }
        economy_km_per_l(dist, fuel)
    }

    pub fn economy_instant(&self) -> Option<f64> {
        economy_km_per_l(self.last_speed_kmh?, self.last_fuel_rate_lph?)
    }

    pub fn economy_recent_5s(&self) -> Option<f64> {
        let dist: f64 = self.recent_5s.iter().map(|s| s.distance_km).sum();
        let fuel: f64 = self.recent_5s.iter().map(|s| s.fuel_litres).sum();
        economy_km_per_l(dist, fuel)
    }

    pub fn economy_time_window(&self) -> Option<f64> {
        self.window_economy(WindowKind::Time, self.config.time_secs)
    }

    pub fn economy_recent_distance(&self) -> Option<f64> {
        self.window_economy(WindowKind::Distance, self.config.distance_km)
    }

    pub fn economy_recent_fuel(&self, tank_litres: Option<f64>) -> Option<f64> {
        let tank = tank_litres.filter(|t| t.is_finite() && *t > 0.0)?;
        self.window_economy(WindowKind::Fuel, tank * self.config.tank_multiplier)
    }

    /// Default recent economy: fuel-consumed window (`2 * TankCapacity`) when
    /// tank capacity is set, falling back to `fallback_distance_km` (500 km).
    pub fn economy_recent(&self, tank_litres: Option<f64>) -> Option<f64> {
        if tank_litres.is_some_and(|t| t.is_finite() && t > 0.0) {
            self.economy_recent_fuel(tank_litres)
        } else {
            self.window_economy(WindowKind::Distance, self.config.fallback_distance_km)
        }
    }

    /// The best guess for the kilometres ahead. The recent windows are empty
    /// after every start, and the first minutes of a cold engine would say
    /// far too little, so the long-term average fills them up until the car
    /// has driven [`TAKE_OVER_KM`]. Without an average there is no value
    /// before [`MIN_AVERAGE_KM`].
    pub fn economy_expected(
        &self,
        tank_litres: Option<f64>,
        litres_per_100km: Option<f64>,
    ) -> Option<f64> {
        let saved = self.totals.paired_all_time;
        let saved_after = |km: f64| {
            (saved.distance_km >= km)
                .then(|| saved.economy())
                .flatten()
                .filter(|e| e.is_finite() && *e > 0.0)
        };
        let average = saved_after(GOOD_AVERAGE_KM)
            .or_else(|| Self::economy_fuel_log(litres_per_100km))
            .or_else(|| saved_after(MIN_AVERAGE_KM));
        let driven: f64 = self.recent.iter().map(|s| s.distance_km).sum();
        if driven >= TAKE_OVER_KM {
            return self.economy_recent(tank_litres);
        }
        let average = average?;
        let fuel: f64 = self.recent.iter().map(|s| s.fuel_litres).sum();
        economy_km_per_l(TAKE_OVER_KM, fuel + (TAKE_OVER_KM - driven) / average)
    }

    pub fn economy_trip(&self) -> Option<f64> {
        self.totals.paired_trip.economy()
    }

    pub fn economy_since_reset(&self) -> Option<f64> {
        self.totals.paired_since_reset.economy()
    }

    pub fn economy_all_time(&self) -> Option<f64> {
        self.totals.paired_all_time.economy()
    }

    pub fn economy_fuel_log(litres_per_100km: Option<f64>) -> Option<f64> {
        let l100 = litres_per_100km.filter(|v| v.is_finite() && *v > 0.0)?;
        Some(100.0 / l100)
    }

    pub fn trip_fuel_cost(&self) -> Option<f64> {
        let price = self.price_per_litre.filter(|p| p.is_finite() && *p > 0.0)?;
        let cost = self.totals.trip_cost_before
            + (self.totals.fuel_trip_l - self.totals.trip_fuel_before) * price;
        cost.is_finite().then_some(cost.max(0.0))
    }

    pub fn instant_cost_per_km(&self) -> Option<f64> {
        instant_cost_per_km(
            self.last_speed_kmh,
            self.last_fuel_rate_lph,
            self.price_per_litre,
        )
    }

    pub fn trip_cost_per_km(&self) -> Option<f64> {
        trip_cost_per_km(self.trip_fuel_cost(), Some(self.totals.distance_trip_km))
    }
}

#[derive(Clone, Copy)]
enum WindowKind {
    Time,
    Distance,
    Fuel,
}

/// What one reading added to the distance or the fuel, and the time it covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Increment {
    pub from: f64,
    pub to: f64,
    pub amount: f64,
}

/// Built-in derived value identifiers (dedicated key range `BUILTIN_DERIVED_KEY_BASE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BuiltInDerived {
    FuelRate,
    DistanceTrip,
    DistanceSinceReset,
    DistanceAllTime,
    FuelUsedTrip,
    FuelUsedSinceReset,
    FuelUsedAllTime,
    FuelEconomyInstantCalculated,
    FuelEconomyRecentTime,
    FuelEconomyTimeWindow,
    FuelEconomyRecentDistance,
    FuelEconomyRecentFuel,
    FuelEconomyRecent,
    FuelEconomyTrip,
    FuelEconomySinceReset,
    FuelEconomyAllTime,
    FuelEconomyFuelLog,
    FuelEconomyInstant,
    FuelEconomy,
    FuelPrice,
    TripFuelCost,
    FuelCostPerKmInstant,
    TripFuelCostPerKm,
    FuelRemaining,
    DistanceToEmpty,
    DistanceSavedTrips,
    FuelUsedSavedTrips,
    FuelCostSavedTrips,
    FuelEconomySavedTrips,
    FuelCostFuelLog,
    /// Distance since the vehicle was new, published after read_lifetime or used_car_check.
    VehicleLifetimeDistance,
    /// Fuel consumed since the vehicle was new, published after read_lifetime or used_car_check.
    VehicleLifetimeFuel,
    /// Lifetime average fuel economy (km/l), published after read_lifetime or used_car_check.
    VehicleLifetimeEconomy,
    /// Recent fuel economy reported by the vehicle (km/l), published after read_lifetime or used_car_check.
    VehicleRecentEconomy,
    /// Average fuel economy from the used-truck check (km/l), published after used_truck_check.
    TruckFuelEconomy,
    /// Traction battery state of health (%), worked out from battery pack readings.
    BatteryHealth,
    /// Traction battery power (kW), worked out from battery pack readings.
    BatteryPower,
    /// Difference between highest and lowest cell voltage (V), worked out from battery pack readings.
    BatteryCellSpread,
    /// Traction battery state of charge (%), worked out from battery pack readings.
    BatteryCharge,
    /// Traction battery temperature (°C), worked out from battery pack readings.
    BatteryTemperature,
    /// Time spent idling during the current trip (s).
    TripIdleTime,
    /// Fuel used while idling during the current trip (l).
    TripIdleFuel,
    /// Average fuel rate while idling during the current trip (l/h).
    TripIdleFuelRate,
    /// Total CO2 emitted during the current trip (kg).
    TripCO2,
    /// Average CO2 emitted per kilometre during the current trip (g/km).
    TripCO2PerKm,
    /// Average speed over the current trip (km/h).
    TripAvgSpeed,
    /// Average speed while moving during the current trip (km/h).
    TripMovingAvgSpeed,
    /// Maximum speed reached during the current trip (km/h).
    TripMaxSpeed,
    /// Fuel used since the fuel level reached empty, as a negative number (l).
    FuelBelowEmpty,
    /// The same as a part of the tank (%).
    FuelBelowEmptyPercent,
    /// Distance since the fuel level reached empty (km).
    DistanceBelowEmpty,
    /// The most fuel this car ever used below empty, or what the owner entered (l).
    FuelReserveBelowEmpty,
    /// Estimate of what is left of that reserve (l).
    FuelReserveRemainingBelowEmpty,
    /// Estimate of how far that reserve goes (km).
    DistanceReserveRemainingBelowEmpty,
}

impl BuiltInDerived {
    pub const ALL: [BuiltInDerived; 54] = [
        Self::FuelRate,
        Self::DistanceTrip,
        Self::DistanceSinceReset,
        Self::DistanceAllTime,
        Self::FuelUsedTrip,
        Self::FuelUsedSinceReset,
        Self::FuelUsedAllTime,
        Self::FuelEconomyInstantCalculated,
        Self::FuelEconomyRecentTime,
        Self::FuelEconomyTimeWindow,
        Self::FuelEconomyRecentDistance,
        Self::FuelEconomyRecentFuel,
        Self::FuelEconomyRecent,
        Self::FuelEconomyTrip,
        Self::FuelEconomySinceReset,
        Self::FuelEconomyAllTime,
        Self::FuelEconomyFuelLog,
        Self::FuelEconomyInstant,
        Self::FuelEconomy,
        Self::FuelPrice,
        Self::TripFuelCost,
        Self::FuelCostPerKmInstant,
        Self::TripFuelCostPerKm,
        Self::FuelRemaining,
        Self::DistanceToEmpty,
        Self::DistanceSavedTrips,
        Self::FuelUsedSavedTrips,
        Self::FuelCostSavedTrips,
        Self::FuelEconomySavedTrips,
        Self::FuelCostFuelLog,
        Self::VehicleLifetimeDistance,
        Self::VehicleLifetimeFuel,
        Self::VehicleLifetimeEconomy,
        Self::VehicleRecentEconomy,
        Self::TruckFuelEconomy,
        Self::BatteryHealth,
        Self::BatteryPower,
        Self::BatteryCellSpread,
        Self::BatteryCharge,
        Self::BatteryTemperature,
        Self::TripIdleTime,
        Self::TripIdleFuel,
        Self::TripIdleFuelRate,
        Self::TripCO2,
        Self::TripCO2PerKm,
        Self::TripAvgSpeed,
        Self::TripMovingAvgSpeed,
        Self::TripMaxSpeed,
        Self::FuelBelowEmpty,
        Self::FuelBelowEmptyPercent,
        Self::DistanceBelowEmpty,
        Self::FuelReserveBelowEmpty,
        Self::FuelReserveRemainingBelowEmpty,
        Self::DistanceReserveRemainingBelowEmpty,
    ];

    pub const fn key(self) -> i32 {
        BUILTIN_DERIVED_KEY_BASE + self as i32
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::FuelRate => "FuelRate",
            Self::DistanceTrip => "DistanceTrip",
            Self::DistanceSinceReset => "DistanceSinceReset",
            Self::DistanceAllTime => "DistanceAllTime",
            Self::FuelUsedTrip => "FuelUsedTrip",
            Self::FuelUsedSinceReset => "FuelUsedSinceReset",
            Self::FuelUsedAllTime => "FuelUsedAllTime",
            Self::FuelEconomyInstantCalculated => "FuelEconomyInstantCalculated",
            Self::FuelEconomyRecentTime => "FuelEconomyRecentTime",
            Self::FuelEconomyTimeWindow => "FuelEconomyTimeWindow",
            Self::FuelEconomyRecentDistance => "FuelEconomyRecentDistance",
            Self::FuelEconomyRecentFuel => "FuelEconomyRecentFuel",
            Self::FuelEconomyRecent => "FuelEconomyRecent",
            Self::FuelEconomyTrip => "FuelEconomyTrip",
            Self::FuelEconomySinceReset => "FuelEconomySinceReset",
            Self::FuelEconomyAllTime => "FuelEconomyAllTime",
            Self::FuelEconomyFuelLog => "FuelEconomyFuelLog",
            Self::FuelEconomyInstant => "FuelEconomyInstant",
            Self::FuelEconomy => "FuelEconomy",
            Self::FuelPrice => "FuelPrice",
            Self::TripFuelCost => "TripFuelCost",
            Self::FuelCostPerKmInstant => "FuelCostPerKmInstant",
            Self::TripFuelCostPerKm => "TripFuelCostPerKm",
            Self::FuelRemaining => "FuelRemaining",
            Self::DistanceToEmpty => "DistanceToEmpty",
            Self::DistanceSavedTrips => "DistanceSavedTrips",
            Self::FuelUsedSavedTrips => "FuelUsedSavedTrips",
            Self::FuelCostSavedTrips => "FuelCostSavedTrips",
            Self::FuelEconomySavedTrips => "FuelEconomySavedTrips",
            Self::FuelCostFuelLog => "FuelCostFuelLog",
            Self::VehicleLifetimeDistance => "VehicleLifetimeDistance",
            Self::VehicleLifetimeFuel => "VehicleLifetimeFuel",
            Self::VehicleLifetimeEconomy => "VehicleLifetimeEconomy",
            Self::VehicleRecentEconomy => "VehicleRecentEconomy",
            Self::TruckFuelEconomy => "TruckFuelEconomy",
            Self::BatteryHealth => "BatteryHealth",
            Self::BatteryPower => "BatteryPower",
            Self::BatteryCellSpread => "BatteryCellSpread",
            Self::BatteryCharge => "BatteryCharge",
            Self::BatteryTemperature => "BatteryTemperature",
            Self::TripIdleTime => "TripIdleTime",
            Self::TripIdleFuel => "TripIdleFuel",
            Self::TripIdleFuelRate => "TripIdleFuelRate",
            Self::TripCO2 => "TripCO2",
            Self::TripCO2PerKm => "TripCO2PerKm",
            Self::TripAvgSpeed => "TripAvgSpeed",
            Self::TripMovingAvgSpeed => "TripMovingAvgSpeed",
            Self::TripMaxSpeed => "TripMaxSpeed",
            Self::FuelBelowEmpty => "FuelBelowEmpty",
            Self::FuelBelowEmptyPercent => "FuelBelowEmptyPercent",
            Self::DistanceBelowEmpty => "DistanceBelowEmpty",
            Self::FuelReserveBelowEmpty => "FuelReserveBelowEmpty",
            Self::FuelReserveRemainingBelowEmpty => "FuelReserveRemainingBelowEmpty",
            Self::DistanceReserveRemainingBelowEmpty => "DistanceReserveRemainingBelowEmpty",
        }
    }

    pub const fn unit(self) -> &'static str {
        match self {
            Self::FuelRate | Self::TripIdleFuelRate => "l/h",
            Self::DistanceTrip
            | Self::DistanceSinceReset
            | Self::DistanceAllTime
            | Self::DistanceToEmpty
            | Self::DistanceSavedTrips
            | Self::VehicleLifetimeDistance
            | Self::DistanceBelowEmpty
            | Self::DistanceReserveRemainingBelowEmpty => "km",
            Self::FuelUsedTrip
            | Self::FuelUsedSinceReset
            | Self::FuelUsedAllTime
            | Self::FuelRemaining
            | Self::FuelUsedSavedTrips
            | Self::VehicleLifetimeFuel
            | Self::TripIdleFuel
            | Self::FuelBelowEmpty
            | Self::FuelReserveBelowEmpty
            | Self::FuelReserveRemainingBelowEmpty => "l",
            Self::BatteryHealth | Self::BatteryCharge | Self::FuelBelowEmptyPercent => "%",
            Self::BatteryPower => "kW",
            Self::BatteryCellSpread => "V",
            Self::BatteryTemperature => "°C",
            Self::TripIdleTime => "s",
            Self::TripCO2 => "kg",
            Self::TripCO2PerKm => "g/km",
            Self::TripAvgSpeed | Self::TripMovingAvgSpeed | Self::TripMaxSpeed => "km/h",
            Self::FuelPrice => "/l",
            Self::TripFuelCost | Self::FuelCostSavedTrips | Self::FuelCostFuelLog => "",
            Self::FuelCostPerKmInstant | Self::TripFuelCostPerKm => "/km",
            _ => "km/l",
        }
    }

    /// What it is worked out from: speed, fuel rate and fuel level.
    pub const fn inputs(self) -> [bool; 3] {
        match self {
            Self::DistanceTrip | Self::DistanceSinceReset | Self::DistanceAllTime => {
                [true, false, false]
            }
            Self::FuelRate
            | Self::FuelUsedTrip
            | Self::FuelUsedSinceReset
            | Self::FuelUsedAllTime
            | Self::TripFuelCost => [false, true, false],
            Self::FuelEconomyFuelLog | Self::FuelPrice => [false; 3],
            Self::FuelBelowEmpty
            | Self::FuelBelowEmptyPercent
            | Self::FuelReserveRemainingBelowEmpty => [false, true, true],
            Self::DistanceBelowEmpty => [true, false, true],
            Self::DistanceReserveRemainingBelowEmpty => [true; 3],
            // Read elsewhere: the garage, a check, the battery page, the trip.
            _ if self as i32 >= Self::DistanceSavedTrips as i32 => [false; 3],
            Self::FuelRemaining => [false, false, true],
            Self::DistanceToEmpty => [true; 3],
            _ => [true, true, false],
        }
    }

    /// Whether this value comes from Garage records or car settings and must
    /// therefore be withheld from the AI server.
    ///
    /// The values from #597 stay withheld, as they were there. Garage saved-trip
    /// and fuel-log totals are Garage records, so they are withheld too.
    /// Lifetime counters and the truck check economy are vehicle readings, so
    /// they stay available to the AI server unless an override chain governs them.
    /// Battery values are vehicle readings, so they stay available too.
    /// Trip idle fuel, idle fuel rate, CO2 and CO2 per km depend on fuel settings,
    /// so they are withheld. Trip idle time and the trip speeds are not.
    pub const fn from_garage(self) -> bool {
        !matches!(
            self,
            Self::VehicleLifetimeDistance
                | Self::VehicleLifetimeFuel
                | Self::VehicleLifetimeEconomy
                | Self::VehicleRecentEconomy
                | Self::TruckFuelEconomy
                | Self::BatteryHealth
                | Self::BatteryPower
                | Self::BatteryCellSpread
                | Self::BatteryCharge
                | Self::BatteryTemperature
                | Self::TripIdleTime
                | Self::TripAvgSpeed
                | Self::TripMovingAvgSpeed
                | Self::TripMaxSpeed
        )
    }

    /// Whether this value has to stand out: fuel was used below empty, or it
    /// is a guess of what is left there.
    pub fn warns(self, value: f64) -> bool {
        match self {
            Self::FuelBelowEmpty | Self::FuelBelowEmptyPercent | Self::DistanceBelowEmpty => {
                value != 0.0
            }
            Self::FuelReserveRemainingBelowEmpty | Self::DistanceReserveRemainingBelowEmpty => true,
            _ => false,
        }
    }

    pub fn all_pids() -> Vec<CustomPid> {
        Self::ALL.iter().map(|v| v.pid()).collect()
    }

    pub fn from_name(name: &str) -> Option<Self> {
        let wanted = name.trim();
        Self::ALL
            .iter()
            .copied()
            .find(|v| v.name().eq_ignore_ascii_case(wanted))
    }

    pub fn from_key(key: i32) -> Option<Self> {
        Self::ALL.iter().copied().find(|v| v.key() == key)
    }

    pub fn pid(self) -> CustomPid {
        CustomPid {
            name: self.name().to_string(),
            short_name: format!("val{{{}}}", self.name()),
            unit: self.unit().to_string(),
            key: self.key(),
            ..CustomPid::default()
        }
    }

    pub fn live_value(self, value: f64) -> caruspex_protocols::LiveValue {
        caruspex_protocols::LiveValue {
            key: self.key(),
            name: self.name().to_string(),
            unit: self.unit().to_string(),
            value,
            ..caruspex_protocols::LiveValue::default()
        }
    }
}

/// Remaining fuel in litres from `[012F]` (%) and `car{TankCapacity}` (l).
///
/// Never clamps out-of-range `[012F]` readings: anything outside `0.0..=100.0`
/// or non-finite returns `None`. Requires a positive finite tank capacity.
pub fn compute_fuel_remaining(
    fuel_level_pct: Option<f64>,
    tank_capacity_l: Option<f64>,
) -> Option<f64> {
    let pct = fuel_level_pct.filter(|v| v.is_finite() && (0.0..=100.0).contains(v))?;
    let tank = tank_capacity_l.filter(|t| t.is_finite() && *t > 0.0)?;
    Some(pct * tank / 100.0)
}

/// Distance to empty in km from remaining fuel (l) and economy (km/l).
///
/// - Empty tank (`fuel == 0`) with valid economy (`> 0` or `+inf`): `Some(0.0)`.
/// - Positive fuel with infinite economy (coasting): `None`.
/// - Missing, negative, NaN, or zero economy with positive fuel: `None`.
pub fn compute_distance_to_empty(
    fuel_remaining_l: Option<f64>,
    economy_km_per_l: Option<f64>,
) -> Option<f64> {
    let fuel = fuel_remaining_l.filter(|f| f.is_finite() && *f >= 0.0)?;
    let econ = economy_km_per_l.filter(|e| !e.is_nan() && *e > 0.0)?;
    if fuel == 0.0 {
        return Some(0.0);
    }
    if econ.is_infinite() {
        return None;
    }
    let dte = fuel * econ;
    dte.is_finite().then_some(dte)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The windows hold a bounded list whatever is read and however long.
    #[test]
    fn the_windows_stay_small() {
        let mut ig = FuelEconomyIntegrator::new();
        let at = |k: i32| f64::from(k) * 0.1;
        // Two hours of fuel rates without a speed.
        for k in 0..72_000 {
            ig.feed_fuel_rate(6.0, at(k));
        }
        assert!(ig.recent_5s.len() <= 1 && ig.recent.len() <= 1);
        // Six hours of both.
        for k in 72_000..288_000 {
            ig.feed_speed(80.0, at(k));
            ig.feed_fuel_rate(6.0, at(k));
        }
        assert!(ig.recent_5s.len() <= 102, "{}", ig.recent_5s.len());
        assert!(ig.recent.len() <= MAX_RECENT_SEGMENTS);
        assert!(ig.recent.capacity() <= 2 * MAX_RECENT_SEGMENTS);
        let all: f64 = ig.recent.iter().map(|s| s.distance_km).sum();
        assert!((all - ig.totals.paired_all_time.distance_km).abs() < 1e-6);
    }
}

/// Health, power, cell spread, charge and temperature of the traction battery
/// from the readings of its pack, by their English short names and with the
/// cells in volts. The battery page, the used car check and formulas all take
/// them from here.
///
/// A battery computer that has not measured yet says 0: no battery that lets
/// itself be asked has no capacity left or a cell without voltage.
pub fn battery_values(get: impl Fn(&str) -> Option<f64>) -> [Option<f64>; 5] {
    let first = |names: &[&str]| names.iter().find_map(|name| get(name));
    let measured = |name: &str| get(name).filter(|v| *v > 0.0);
    let health = measured("SOH").or_else(|| measured("SOH LBC")).or_else(|| {
        let full = measured("Full kWh")?;
        let new = get("BOL kWh")?;
        (new > 1.0).then_some(full / new * 100.0)
    });
    let power = get("Batt kW").or_else(|| Some(get("Batt V")? * get("Batt A")? / 1000.0));
    let spread =
        get("Cell V diff").or_else(|| Some(measured("Cell V max")? - measured("Cell V min")?));
    let charge = first(&["SOC display", "SOC", "SOC BMS", "SOC LBC"]);
    let temperature = first(&["Batt T max", "Batt T", "Batt T avg"]);
    [health, power, spread, charge, temperature]
}

#[cfg(test)]
mod battery_values_tests {
    use super::*;

    fn of<'a>(values: &'a [(&'a str, f64)]) -> impl Fn(&str) -> Option<f64> + 'a {
        move |name| values.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }

    #[test]
    fn battery_values_follow_the_order_of_the_battery_page() {
        let v = battery_values(of(&[
            ("SOH LBC", 88.0),
            ("Full kWh", 30.0),
            ("BOL kWh", 40.0),
            ("Batt V", 360.0),
            ("Batt A", -50.0),
            ("Cell V diff", 0.02),
            ("SOC LBC", 64.0),
            ("Batt T avg", 21.0),
        ]));
        assert_eq!(
            v,
            [Some(88.0), Some(-18.0), Some(0.02), Some(64.0), Some(21.0)]
        );

        let v = battery_values(of(&[
            ("SOH", 91.0),
            ("SOH LBC", 88.0),
            ("Batt kW", 12.0),
            ("Batt V", 360.0),
            ("Batt A", -50.0),
            ("Cell V max", 4.0),
            ("Cell V min", 3.5),
            ("SOC display", 0.0),
            ("SOC", 5.0),
            ("Batt T max", 30.0),
            ("Batt T", 25.0),
        ]));
        assert_eq!(
            v,
            [Some(91.0), Some(12.0), Some(0.5), Some(0.0), Some(30.0)]
        );

        let v = battery_values(of(&[
            ("Full kWh", 30.0),
            ("BOL kWh", 40.0),
            ("Cell V max", 4.0),
        ]));
        assert_eq!(v, [Some(75.0), None, None, None, None]);
        assert_eq!(
            battery_values(of(&[("Full kWh", 30.0), ("BOL kWh", 0.5)])),
            [None; 5]
        );
        assert_eq!(battery_values(of(&[])), [None; 5]);

        // Not measured yet: neither worn out nor a cell without voltage.
        let v = battery_values(of(&[
            ("SOH", 0.0),
            ("SOH LBC", 91.0),
            ("Cell V max", 4.0),
            ("Cell V min", 0.0),
        ]));
        assert_eq!(v, [Some(91.0), None, None, None, None]);
    }
}

#[cfg(test)]
mod not_requested_tests {
    use super::*;

    /// An input that is no longer requested adds nothing across the time it
    /// was not requested, and has no last value while it is not requested.
    #[test]
    fn an_input_no_longer_requested_adds_nothing_and_has_no_value() {
        let mut ig = FuelEconomyIntegrator::new();
        ig.feed_speed(36.0, 0.0);
        ig.feed_fuel_rate(6.0, 0.0);
        ig.feed_speed(36.0, 1.0);
        ig.feed_fuel_rate(6.0, 1.0);
        let before = ig.snapshot();
        assert!(before.distance_all_time_km > 0.0 && before.fuel_all_time_l > 0.0);

        ig.on_speed_not_requested();
        ig.on_fuel_not_requested();
        assert_eq!(ig.last_speed_kmh, None);
        assert_eq!(ig.last_fuel_rate_lph, None);

        // Back after 10 s: the first readings open new intervals.
        ig.feed_speed(36.0, 11.0);
        ig.feed_fuel_rate(6.0, 11.0);
        let back = ig.snapshot();
        assert_eq!(back.distance_all_time_km, before.distance_all_time_km);
        assert_eq!(back.fuel_all_time_l, before.fuel_all_time_l);
        ig.feed_speed(36.0, 12.0);
        ig.feed_fuel_rate(6.0, 12.0);
        let later = ig.snapshot();
        assert!(later.distance_all_time_km > back.distance_all_time_km);
        assert!(later.fuel_all_time_l > back.fuel_all_time_l);
    }
}
