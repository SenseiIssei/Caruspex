//! Vehicle-agnostic multi-drive fuel tank simulation capability.
//!
//! This module implements the simulation engine independently of any specific
//! vehicle, driving pattern, or refuel pattern. Every vehicle property (tank
//! capacity, overfill headroom, nonlinear sender curve including any top dead
//! zone, base consumption), driving profile (distance classes, speeds, stop
//! counts, road-trip chaining), fill profile (weights, thresholds, partial
//! fill sizes), and noise knob is supplied as data via [`FuelScheduleConfig`].
//!
//! Ground truth (the true sender curve, true tank level, and per-drive/fill
//! diagnostics) is kept in [`ScheduleGroundTruth`] and never exposed through
//! the observable [`ScheduleSample`] signals sent over the simulated OBD bus.

use super::random::{Rng, derive, unit_at};

const KM_PER_MILE: f64 = 1.609_344;
const LITRES_PER_GAL: f64 = 3.785_411_784;
/// Stoichiometric petrol MAF (g/s) per L/h of fuel flow:
/// 745 g/L * 14.7 g_air/g_fuel / 3600 s/h.
const MAF_GPS_PER_LPH: f64 = 745.0 * 14.7 / 3600.0;

/// Independent knobs scaling each noise and realism source.
///
/// `0.0` turns a source completely off; `1.0` is the realistic baseline;
/// values above `1.0` stress-test harsher conditions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseKnobs {
    /// Random per-request sensor bounce (base +/- 2.0 % pts at 1.0).
    pub sensor_noise: f64,
    /// Per-drive periodic and acceleration-coupled slosh (base ~3.5 % pts at 1.0).
    pub slosh: f64,
    /// Per-drive systematic grade/slope offset (base +/- 3.5 % pts at 1.0).
    pub slope: f64,
    /// Unrecorded fuel burned between recorded drives (idling, unrecorded trips).
    pub gap_consumption: f64,
    /// Scales the weight of small/odd partial fills.
    pub partial_fills: f64,
    /// Scales per-drive consumption scatter and mid-drive step changes.
    pub consumption_variation: f64,
}

impl NoiseKnobs {
    /// All noise sources turned off, for clean baseline convergence checks.
    pub fn clean() -> Self {
        Self {
            sensor_noise: 0.0,
            slosh: 0.0,
            slope: 0.0,
            gap_consumption: 0.0,
            partial_fills: 0.0,
            consumption_variation: 0.0,
        }
    }

    /// Realistic baseline noise across all sources.
    pub fn realistic() -> Self {
        Self {
            sensor_noise: 1.0,
            slosh: 1.0,
            slope: 1.0,
            gap_consumption: 1.0,
            partial_fills: 1.0,
            consumption_variation: 1.0,
        }
    }

    /// Elevated noise for stress testing convergence with worse data.
    pub fn harsh() -> Self {
        Self {
            sensor_noise: 1.8,
            slosh: 1.6,
            slope: 1.5,
            gap_consumption: 1.5,
            partial_fills: 2.0,
            consumption_variation: 1.5,
        }
    }
}

impl Default for NoiseKnobs {
    fn default() -> Self {
        Self::realistic()
    }
}

/// Vehicle-specific physical fuel parameters plugged into the simulator.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleFuelProfile {
    /// Usable tank capacity in litres.
    pub tank_litres: f64,
    /// Maximum physical fill capacity in litres (>= tank_litres, for overfills).
    pub max_overfill_litres: f64,
    /// Starting true fuel level as a percentage of usable capacity (0..=100).
    pub initial_level_pct: f64,
    /// Starting odometer reading in kilometres.
    pub initial_odometer_km: f64,
    /// Base fuel consumption in L/100 km.
    pub base_l_per_100km: f64,
    /// True sender curve: (true_level_pct, displayed_sender_pct) with ascending x.
    /// y need not be monotonic so a top dead zone (e.g. peak at 97% then dip)
    /// can be modeled directly in data.
    pub sender_curve: Vec<(f64, f64)>,
}

/// One configurable class of drive length and speed profile.
#[derive(Clone, Debug, PartialEq)]
pub struct DriveClassSpec {
    pub name: String,
    pub min_km: f64,
    pub max_km: f64,
    pub min_cruise_kmh: f64,
    pub max_cruise_kmh: f64,
    pub min_legs: usize,
    pub max_legs: usize,
    pub weight: f64,
    /// Probability that a drive in this class chains into follow-up legs
    /// separated by short fuel/rest stops (e.g. multi-leg road trips).
    pub chain_chance: f64,
    /// Maximum number of additional chained legs when chaining triggers.
    pub max_chain_legs: u32,
    /// Whether mid-drive consumption step changes (city/highway, empty/towing)
    /// can occur in this drive class.
    pub allow_consumption_step: bool,
}

/// Driving-pattern parameters plugged into the simulator.
#[derive(Clone, Debug, PartialEq)]
pub struct DrivingProfile {
    pub classes: Vec<DriveClassSpec>,
    /// Minimum and maximum normal parked gap between drives, in seconds.
    pub gap_min_s: f64,
    pub gap_max_s: f64,
    /// Minimum and maximum short stop between chained legs, in seconds.
    pub chain_gap_min_s: f64,
    pub chain_gap_max_s: f64,
}

impl Default for DrivingProfile {
    fn default() -> Self {
        Self {
            classes: vec![
                DriveClassSpec {
                    name: "short".into(),
                    min_km: 1.0 * KM_PER_MILE,
                    max_km: 4.0 * KM_PER_MILE,
                    min_cruise_kmh: 38.0,
                    max_cruise_kmh: 56.0,
                    min_legs: 2,
                    max_legs: 4,
                    weight: 0.35,
                    chain_chance: 0.0,
                    max_chain_legs: 0,
                    allow_consumption_step: false,
                },
                DriveClassSpec {
                    name: "medium".into(),
                    min_km: 8.0 * KM_PER_MILE,
                    max_km: 15.0 * KM_PER_MILE,
                    min_cruise_kmh: 55.0,
                    max_cruise_kmh: 82.0,
                    min_legs: 3,
                    max_legs: 6,
                    weight: 0.32,
                    chain_chance: 0.0,
                    max_chain_legs: 0,
                    allow_consumption_step: true,
                },
                DriveClassSpec {
                    name: "long".into(),
                    min_km: 20.0 * KM_PER_MILE,
                    max_km: 40.0 * KM_PER_MILE,
                    min_cruise_kmh: 75.0,
                    max_cruise_kmh: 102.0,
                    min_legs: 3,
                    max_legs: 5,
                    weight: 0.23,
                    chain_chance: 0.0,
                    max_chain_legs: 0,
                    allow_consumption_step: true,
                },
                DriveClassSpec {
                    name: "road_trip".into(),
                    min_km: 100.0 * KM_PER_MILE,
                    max_km: 300.0 * KM_PER_MILE,
                    min_cruise_kmh: 96.0,
                    max_cruise_kmh: 114.0,
                    min_legs: 4,
                    max_legs: 7,
                    weight: 0.10,
                    chain_chance: 0.45,
                    max_chain_legs: 2,
                    allow_consumption_step: true,
                },
            ],
            gap_min_s: 1800.0,
            gap_max_s: 108_000.0,
            chain_gap_min_s: 900.0,
            chain_gap_max_s: 2700.0,
        }
    }
}

/// Refuel pattern classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillKind {
    /// Top-off from > high_threshold_pct to full.
    TopOffHigh,
    /// Fill from mid range to full.
    MidToFull,
    /// Fill from < low_threshold_pct to full.
    LowToFull,
    /// Partial fill from < low_threshold_pct adding < 25% of tank capacity.
    LowSplash,
    /// Small partial fill ("just a few gallons so I don't run out").
    EmergencyFewGal,
}

/// Refuel-pattern parameters plugged into the simulator.
#[derive(Clone, Debug, PartialEq)]
pub struct FillProfile {
    pub top_off_high: f64,
    pub mid_to_full: f64,
    pub low_to_full: f64,
    pub low_splash: f64,
    pub emergency_few_gal: f64,
    /// Below this true level %, a fill is triggered.
    pub low_threshold_pct: f64,
    /// Below this true level %, a mid-tank fill may occur.
    pub mid_threshold_pct: f64,
    /// Above this true level %, an occasional top-off may occur.
    pub high_threshold_pct: f64,
    /// Minimum and maximum litres added for an emergency small fill.
    pub emergency_min_litres: f64,
    pub emergency_max_litres: f64,
    /// Probability that a full fill overfills into tank_litres..=max_overfill_litres.
    pub overfill_chance: f64,
}

impl Default for FillProfile {
    fn default() -> Self {
        Self {
            top_off_high: 0.10,
            mid_to_full: 0.24,
            low_to_full: 0.41,
            low_splash: 0.10,
            emergency_few_gal: 0.15,
            low_threshold_pct: 25.0,
            mid_threshold_pct: 67.0,
            high_threshold_pct: 75.0,
            emergency_min_litres: 2.0 * LITRES_PER_GAL,
            emergency_max_litres: 5.0 * LITRES_PER_GAL,
            overfill_chance: 0.20,
        }
    }
}

/// Full data-driven configuration of a pack's multi-drive fuel schedule.
#[derive(Clone, Debug, PartialEq)]
pub struct FuelScheduleConfig {
    pub vehicle: VehicleFuelProfile,
    pub driving: DrivingProfile,
    pub fills: FillProfile,
    pub noise: NoiseKnobs,
}

/// Observable signals at one instant, exposed to the simulated OBD bus.
///
/// Deliberately omits true tank level, true curve, slope, and slosh breakdown
/// so ground truth cannot leak into calibration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScheduleSample {
    pub speed_kmh: f64,
    pub rpm: f64,
    pub fuel_rate_lph: f64,
    pub maf_gps: f64,
    pub fuel_level_pct: f64,
    pub odometer_km: f64,
    pub distance_km: f64,
    pub engine_running: bool,
}

/// One consumption regime step inside a drive (ground-truth diagnostic).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConsumptionStep {
    pub at_s: f64,
    pub l_per_100km: f64,
}

/// Ground-truth summary of one simulated drive.
#[derive(Clone, Debug, PartialEq)]
pub struct DriveTruth {
    pub index: usize,
    pub class_name: String,
    pub start_s: f64,
    pub end_s: f64,
    pub distance_km: f64,
    pub fuel_burned_litres: f64,
    pub true_level_start_pct: f64,
    pub true_level_end_pct: f64,
    pub slope_bias_pct: f64,
    pub slosh_amplitude_pct: f64,
    pub consumption_steps: Vec<ConsumptionStep>,
}

/// Ground-truth and observable summary of one simulated refuel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FillTruth {
    pub at_s: f64,
    pub kind: FillKind,
    pub litres_added: f64,
    pub full_tank: bool,
    pub true_level_before_pct: f64,
    pub true_level_after_pct: f64,
    pub settled_sender_before_pct: f64,
    pub settled_sender_after_pct: f64,
}

/// Ground-truth summary of one between-drive gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GapTruth {
    pub start_s: f64,
    pub end_s: f64,
    pub unrecorded_burn_litres: f64,
    pub unrecorded_distance_km: f64,
    pub fill: Option<FillTruth>,
}

/// Full ground truth accumulated so far, kept strictly separate from OBD
/// outputs so only the final animation and error evaluator see the true curve.
#[derive(Clone, Debug, PartialEq)]
pub struct ScheduleGroundTruth {
    pub tank_litres: f64,
    pub max_overfill_litres: f64,
    pub sender_curve: Vec<(f64, f64)>,
    pub drives: Vec<DriveTruth>,
    pub gaps: Vec<GapTruth>,
}

#[derive(Clone, Debug)]
struct DrivePhase {
    start_s: f64,
    end_s: f64,
    v0_kmh: f64,
    v1_kmh: f64,
    fuel_rate_lph: f64,
    cum_burned_before_l: f64,
    cum_dist_before_km: f64,
    stopped_since_s: Option<f64>,
}

#[derive(Clone, Debug)]
struct DriveSegment {
    truth: DriveTruth,
    start_litres: f64,
    start_odo_km: f64,
    slosh_period_1: f64,
    slosh_period_2: f64,
    slosh_phase_1: f64,
    slosh_phase_2: f64,
    slosh_accel_gain: f64,
    phases: Vec<DrivePhase>,
}

#[derive(Clone, Debug)]
struct GapSegment {
    truth: GapTruth,
    litres_after_burn: f64,
    litres_after_fill: f64,
    odo_after_km: f64,
}

#[derive(Clone, Debug)]
enum Segment {
    Drive(DriveSegment),
    Gap(GapSegment),
}

impl Segment {
    fn start_s(&self) -> f64 {
        match self {
            Segment::Drive(d) => d.truth.start_s,
            Segment::Gap(g) => g.truth.start_s,
        }
    }

    fn end_s(&self) -> f64 {
        match self {
            Segment::Drive(d) => d.truth.end_s,
            Segment::Gap(g) => g.truth.end_s,
        }
    }
}

/// Evaluates a piecewise-linear sender curve at `true_pct`.
pub fn eval_sender_curve(points: &[(f64, f64)], true_pct: f64) -> f64 {
    if points.is_empty() {
        return true_pct.clamp(0.0, 100.0);
    }
    if true_pct <= points[0].0 {
        return points[0].1;
    }
    if true_pct >= points[points.len() - 1].0 {
        return points[points.len() - 1].1;
    }
    for pair in points.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        if true_pct >= x0 && true_pct <= x1 {
            if (x1 - x0).abs() < f64::EPSILON {
                return y0;
            }
            let f = (true_pct - x0) / (x1 - x0);
            return y0 + (y1 - y0) * f;
        }
    }
    points[points.len() - 1].1
}

/// Lazy, deterministic multi-drive runtime owned by [`super::PackRuntime`].
#[derive(Clone, Debug)]
pub struct FuelScheduleRuntime {
    config: FuelScheduleConfig,
    rng: Rng,
    noise_seed: u64,
    segments: Vec<Segment>,
    cursor_s: f64,
    tank_litres: f64,
    odo_km: f64,
    base_odo_km: f64,
    drive_count: usize,
    chained_class_idx: Option<usize>,
    chained_legs_remaining: u32,
}

impl FuelScheduleRuntime {
    pub fn new(config: FuelScheduleConfig, seed: u64, pack_id: &str) -> Self {
        let sched_seed = derive(seed, "fuel_schedule", pack_id, 0);
        let noise_seed = derive(seed, "fuel_schedule_noise", pack_id, 0);
        let tank_cap = config.vehicle.tank_litres.max(1.0);
        let initial_litres =
            (config.vehicle.initial_level_pct.clamp(0.0, 100.0) / 100.0) * tank_cap;
        let base_odo_km = config.vehicle.initial_odometer_km.max(0.0);
        Self {
            config,
            rng: Rng::new(sched_seed),
            noise_seed,
            segments: Vec::new(),
            cursor_s: 0.0,
            tank_litres: initial_litres,
            odo_km: base_odo_km,
            base_odo_km,
            drive_count: 0,
            chained_class_idx: None,
            chained_legs_remaining: 0,
        }
    }

    /// Generates segments lazily until the timeline covers `t`.
    pub fn advance_to(&mut self, t: f64) {
        let target = t.max(0.0);
        while self.segments.is_empty() || self.cursor_s <= target {
            if self
                .segments
                .last()
                .is_none_or(|s| matches!(s, Segment::Gap(_)))
            {
                self.push_next_drive();
            } else {
                self.push_next_gap();
            }
        }
    }

    /// Evaluates the observable signals at demo time `t` and `request_count`.
    pub fn sample(&mut self, t: f64, request_count: u64) -> ScheduleSample {
        let t = t.max(0.0);
        self.advance_to(t);
        let idx = self.find_segment(t);
        let noise_amp = 2.0 * self.config.noise.sensor_noise.max(0.0);
        let sensor_noise = if noise_amp > 0.0 {
            (unit_at(self.noise_seed, request_count) * 2.0 - 1.0) * noise_amp
        } else {
            0.0
        };

        match &self.segments[idx] {
            Segment::Drive(drive) => self.eval_drive(drive, t, sensor_noise),
            Segment::Gap(gap) => self.eval_gap(gap, t, sensor_noise),
        }
    }

    /// Returns the start time of the next drive strictly after `t`, generating
    /// ahead if needed. Useful for jumping a controllable demo clock over
    /// parked hours.
    pub fn next_drive_start_after(&mut self, t: f64) -> f64 {
        let t = t.max(0.0);
        self.advance_to(t);
        loop {
            for seg in &self.segments {
                if let Segment::Drive(d) = seg
                    && d.truth.start_s > t
                {
                    return d.truth.start_s;
                }
            }
            if self
                .segments
                .last()
                .is_none_or(|s| matches!(s, Segment::Gap(_)))
            {
                self.push_next_drive();
            } else {
                self.push_next_gap();
            }
        }
    }

    /// Returns the accumulated ground truth for all segments generated so far.
    pub fn ground_truth(&self) -> ScheduleGroundTruth {
        let mut drives = Vec::new();
        let mut gaps = Vec::new();
        for seg in &self.segments {
            match seg {
                Segment::Drive(d) => drives.push(d.truth.clone()),
                Segment::Gap(g) => gaps.push(g.truth),
            }
        }
        ScheduleGroundTruth {
            tank_litres: self.config.vehicle.tank_litres,
            max_overfill_litres: self.config.vehicle.max_overfill_litres,
            sender_curve: self.config.vehicle.sender_curve.clone(),
            drives,
            gaps,
        }
    }

    fn find_segment(&self, t: f64) -> usize {
        match self
            .segments
            .binary_search_by(|s| s.start_s().total_cmp(&t))
        {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) => {
                let prev = i - 1;
                if t < self.segments[prev].end_s() {
                    prev
                } else {
                    i.min(self.segments.len() - 1)
                }
            }
        }
    }

    fn eval_drive(&self, d: &DriveSegment, t: f64, sensor_noise: f64) -> ScheduleSample {
        let phase_idx = match d.phases.binary_search_by(|p| p.start_s.total_cmp(&t)) {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) => (i - 1).min(d.phases.len() - 1),
        };
        let p = &d.phases[phase_idx];
        let dt_total = (p.end_s - p.start_s).max(1e-6);
        let dt = (t - p.start_s).clamp(0.0, dt_total);
        let frac = dt / dt_total;
        let speed_kmh = p.v0_kmh + (p.v1_kmh - p.v0_kmh) * frac;
        let accel_mps2 = (p.v1_kmh - p.v0_kmh) / 3.6 / dt_total;
        let burned = p.cum_burned_before_l + p.fuel_rate_lph * dt / 3600.0;
        let dist_in_drive = p.cum_dist_before_km + 0.5 * (p.v0_kmh + speed_kmh) * dt / 3600.0;
        let cur_litres = (d.start_litres - burned).max(0.0);
        let true_pct = (cur_litres / self.config.vehicle.tank_litres.max(1.0)) * 100.0;
        let curve_pct = eval_sender_curve(&self.config.vehicle.sender_curve, true_pct);

        let slosh_damp = match p.stopped_since_s {
            Some(stop_t) => (-(t - stop_t).max(0.0) / 2.5).exp(),
            None => 1.0,
        };
        let wave = d.truth.slosh_amplitude_pct
            * slosh_damp
            * (0.65 * (std::f64::consts::TAU * t / d.slosh_period_1 + d.slosh_phase_1).sin()
                + 0.35 * (std::f64::consts::TAU * t / d.slosh_period_2 + d.slosh_phase_2).sin());
        let accel_slosh = -d.slosh_accel_gain * accel_mps2 * slosh_damp;
        let raw_pct = (curve_pct + d.truth.slope_bias_pct + wave + accel_slosh + sensor_noise)
            .clamp(0.0, 100.0);

        let rpm = if speed_kmh < 0.5 {
            720.0 + 30.0 * (t * 0.7).sin()
        } else {
            (1100.0 + speed_kmh * 21.0 + accel_mps2.max(0.0) * 350.0).clamp(720.0, 5200.0)
        };
        let odo = d.start_odo_km + dist_in_drive;
        ScheduleSample {
            speed_kmh,
            rpm,
            fuel_rate_lph: p.fuel_rate_lph,
            maf_gps: p.fuel_rate_lph * MAF_GPS_PER_LPH,
            fuel_level_pct: raw_pct,
            odometer_km: odo,
            distance_km: odo - self.base_odo_km,
            engine_running: true,
        }
    }

    fn eval_gap(&self, g: &GapSegment, t: f64, sensor_noise: f64) -> ScheduleSample {
        let litres = match g.truth.fill {
            Some(fill) if t >= fill.at_s => g.litres_after_fill,
            _ => g.litres_after_burn,
        };
        let true_pct = (litres / self.config.vehicle.tank_litres.max(1.0)) * 100.0;
        let curve_pct = eval_sender_curve(&self.config.vehicle.sender_curve, true_pct);
        ScheduleSample {
            speed_kmh: 0.0,
            rpm: 0.0,
            fuel_rate_lph: 0.0,
            maf_gps: 0.0,
            fuel_level_pct: (curve_pct + sensor_noise).clamp(0.0, 100.0),
            odometer_km: g.odo_after_km,
            distance_km: g.odo_after_km - self.base_odo_km,
            engine_running: false,
        }
    }

    fn pick_drive_class(&mut self) -> DriveClassSpec {
        if self.chained_legs_remaining > 0
            && let Some(idx) = self.chained_class_idx
            && let Some(spec) = self.config.driving.classes.get(idx)
        {
            self.chained_legs_remaining -= 1;
            if self.chained_legs_remaining == 0 {
                self.chained_class_idx = None;
            }
            return spec.clone();
        }
        let classes = &self.config.driving.classes;
        if classes.is_empty() {
            return DrivingProfile::default().classes[1].clone();
        }
        let total: f64 = classes.iter().map(|c| c.weight.max(0.0)).sum();
        let chosen_idx = if total <= 0.0 {
            0
        } else {
            let mut u = self.rng.next_f64() * total;
            let mut idx = classes.len() - 1;
            for (i, c) in classes.iter().enumerate() {
                let w = c.weight.max(0.0);
                if u < w {
                    idx = i;
                    break;
                }
                u -= w;
            }
            idx
        };
        let spec = classes[chosen_idx].clone();
        if spec.chain_chance > 0.0
            && spec.max_chain_legs > 0
            && self.rng.next_f64() < spec.chain_chance
        {
            self.chained_class_idx = Some(chosen_idx);
            self.chained_legs_remaining =
                1 + (self.rng.next_u64() % u64::from(spec.max_chain_legs)) as u32;
        }
        spec
    }

    fn rand_range(&mut self, lo: f64, hi: f64) -> f64 {
        if hi <= lo {
            lo
        } else {
            lo + self.rng.next_f64() * (hi - lo)
        }
    }

    fn push_next_drive(&mut self) {
        let spec = self.pick_drive_class();
        let target_km =
            self.rand_range(spec.min_km.max(0.5), spec.max_km.max(spec.min_km.max(0.5)));

        let cv = self.config.noise.consumption_variation.max(0.0);
        let base_rate = self.config.vehicle.base_l_per_100km.max(1.0);
        let base_mult = (1.0 + cv * self.rand_range(-0.22, 0.28)).max(0.45);
        let rate_1 = base_rate * base_mult;

        let has_step = cv > 0.0 && spec.allow_consumption_step && self.rng.next_f64() < 0.65;
        let step_frac = if has_step {
            self.rand_range(0.30, 0.70)
        } else {
            1.1
        };
        let rate_2 = if has_step {
            let delta = if self.rng.next_f64() < 0.5 {
                self.rand_range(-0.25, -0.14)
            } else {
                self.rand_range(0.22, 0.45)
            };
            (rate_1 * (1.0 + cv * delta)).max(base_rate * 0.4)
        } else {
            rate_1
        };

        // Keep very long legs from running the tank completely dry when a
        // previous partial fill left the tank low.
        let est_litres = (target_km / 100.0) * rate_1.max(rate_2) * 1.15;
        let safe_litres = (self.tank_litres - self.config.vehicle.tank_litres * 0.04).max(1.0);
        let target_km = if est_litres > safe_litres && target_km > spec.min_km {
            (safe_litres / (rate_1.max(rate_2) * 1.15) * 100.0).max(spec.min_km)
        } else {
            target_km
        };

        let cruise_kmh = self.rand_range(
            spec.min_cruise_kmh.max(15.0),
            spec.max_cruise_kmh.max(spec.min_cruise_kmh),
        );
        let min_legs = spec.min_legs.max(1);
        let max_legs = spec.max_legs.max(min_legs);
        let n_legs = min_legs + (self.rng.next_u64() as usize % (max_legs - min_legs + 1));

        let start_s = self.cursor_s;
        let start_litres = self.tank_litres;
        let start_odo_km = self.odo_km;
        let idle_lph = (base_rate * 0.12).clamp(0.6, 5.0);

        let mut phases = Vec::new();
        let mut cur_t = start_s;
        let mut cum_burned = 0.0;
        let mut cum_dist = 0.0;
        let mut steps = vec![ConsumptionStep {
            at_s: start_s,
            l_per_100km: rate_1,
        }];
        let mut step_recorded = false;

        let push_phase = |phases: &mut Vec<DrivePhase>,
                          cur_t: &mut f64,
                          cum_burned: &mut f64,
                          cum_dist: &mut f64,
                          dt: f64,
                          v0: f64,
                          v1: f64,
                          fuel_rate: f64,
                          stopped_since: Option<f64>| {
            if dt <= 0.0 {
                return;
            }
            let end_s = *cur_t + dt;
            phases.push(DrivePhase {
                start_s: *cur_t,
                end_s,
                v0_kmh: v0,
                v1_kmh: v1,
                fuel_rate_lph: fuel_rate,
                cum_burned_before_l: *cum_burned,
                cum_dist_before_km: *cum_dist,
                stopped_since_s: stopped_since,
            });
            *cum_burned += fuel_rate * dt / 3600.0;
            *cum_dist += 0.5 * (v0 + v1) * dt / 3600.0;
            *cur_t = end_s;
        };

        let warmup_s = self.rand_range(15.0, 30.0);
        push_phase(
            &mut phases,
            &mut cur_t,
            &mut cum_burned,
            &mut cum_dist,
            warmup_s,
            0.0,
            0.0,
            idle_lph,
            Some(start_s),
        );

        let leg_km = target_km / (n_legs as f64);
        for leg in 0..n_legs {
            let progress = (leg as f64) / (n_legs as f64);
            let active_rate = if progress >= step_frac {
                if !step_recorded {
                    steps.push(ConsumptionStep {
                        at_s: cur_t,
                        l_per_100km: rate_2,
                    });
                    step_recorded = true;
                }
                rate_2
            } else {
                rate_1
            };

            let leg_cruise = (cruise_kmh * self.rand_range(0.88, 1.12)).clamp(20.0, 140.0);
            let accel_s = (leg_cruise / 3.6 / self.rand_range(1.4, 2.4)).clamp(5.0, 22.0);
            let brake_s = (leg_cruise / 3.6 / self.rand_range(1.8, 3.2)).clamp(4.0, 18.0);
            let ramp_km = 0.5 * leg_cruise * (accel_s + brake_s) / 3600.0;
            let cruise_km = (leg_km - ramp_km).max(0.15);
            let cruise_s = (cruise_km / leg_cruise * 3600.0).max(10.0);

            let accel_mps2 = leg_cruise / 3.6 / accel_s;
            let accel_rate = ((0.5 * leg_cruise / 100.0) * active_rate * (1.0 + 0.35 * accel_mps2))
                .max(idle_lph);
            let cruise_rate = ((leg_cruise / 100.0) * active_rate).max(idle_lph);
            let brake_rate = (cruise_rate * 0.35).max(idle_lph * 0.7);

            push_phase(
                &mut phases,
                &mut cur_t,
                &mut cum_burned,
                &mut cum_dist,
                accel_s,
                0.0,
                leg_cruise,
                accel_rate,
                None,
            );
            push_phase(
                &mut phases,
                &mut cur_t,
                &mut cum_burned,
                &mut cum_dist,
                cruise_s,
                leg_cruise,
                leg_cruise,
                cruise_rate,
                None,
            );
            push_phase(
                &mut phases,
                &mut cur_t,
                &mut cum_burned,
                &mut cum_dist,
                brake_s,
                leg_cruise,
                0.0,
                brake_rate,
                None,
            );

            let stop_s = self.rand_range(18.0, 38.0);
            let stop_start = cur_t;
            push_phase(
                &mut phases,
                &mut cur_t,
                &mut cum_burned,
                &mut cum_dist,
                stop_s,
                0.0,
                0.0,
                idle_lph,
                Some(stop_start),
            );
        }

        let actual_burned = cum_burned.min(start_litres);
        self.tank_litres = (start_litres - actual_burned).max(0.0);
        self.odo_km = start_odo_km + cum_dist;
        self.cursor_s = cur_t;

        let slosh_scale = self.config.noise.slosh.max(0.0);
        let drive_slosh_mult = self.rand_range(0.25, 1.80);
        let slosh_amplitude_pct = 3.5 * slosh_scale * drive_slosh_mult;
        let slosh_accel_gain = 1.8 * slosh_scale * drive_slosh_mult;
        let slosh_period_1 = self.rand_range(2.0, 3.6);
        let slosh_period_2 = self.rand_range(5.0, 9.0);
        let slosh_phase_1 = self.rng.next_f64() * std::f64::consts::TAU;
        let slosh_phase_2 = self.rng.next_f64() * std::f64::consts::TAU;

        let slope_scale = self.config.noise.slope.max(0.0);
        let slope_bias_pct = if slope_scale > 0.0 {
            self.rand_range(-3.5, 3.5) * slope_scale
        } else {
            0.0
        };

        let index = self.drive_count;
        self.drive_count += 1;
        let tank_cap = self.config.vehicle.tank_litres.max(1.0);

        let truth = DriveTruth {
            index,
            class_name: spec.name,
            start_s,
            end_s: cur_t,
            distance_km: cum_dist,
            fuel_burned_litres: actual_burned,
            true_level_start_pct: (start_litres / tank_cap) * 100.0,
            true_level_end_pct: (self.tank_litres / tank_cap) * 100.0,
            slope_bias_pct,
            slosh_amplitude_pct,
            consumption_steps: steps,
        };

        self.segments.push(Segment::Drive(DriveSegment {
            truth,
            start_litres,
            start_odo_km,
            slosh_period_1,
            slosh_period_2,
            slosh_phase_1,
            slosh_phase_2,
            slosh_accel_gain,
            phases,
        }));
    }

    fn push_next_gap(&mut self) {
        let start_s = self.cursor_s;
        let gap_s = if self.chained_legs_remaining > 0 {
            self.rand_range(
                self.config.driving.chain_gap_min_s.max(60.0),
                self.config
                    .driving
                    .chain_gap_max_s
                    .max(self.config.driving.chain_gap_min_s),
            )
        } else {
            self.rand_range(
                self.config.driving.gap_min_s.max(60.0),
                self.config
                    .driving
                    .gap_max_s
                    .max(self.config.driving.gap_min_s),
            )
        };
        let end_s = start_s + gap_s;

        let gap_scale = self.config.noise.gap_consumption.max(0.0);
        let tank_cap = self.config.vehicle.tank_litres.max(1.0);
        let base_rate = self.config.vehicle.base_l_per_100km.max(1.0);

        let (unrecorded_burn, unrecorded_dist) = if gap_scale > 0.0 && self.rng.next_f64() < 0.55 {
            let tank_ratio = tank_cap / 125.0;
            let raw_burn = if self.rng.next_f64() < 0.45 {
                (self.rand_range(0.3, 2.2) * tank_ratio * gap_scale, 0.0)
            } else {
                let burn = self.rand_range(1.2, 10.0) * tank_ratio * gap_scale;
                let dist = (burn / base_rate) * 100.0;
                (burn, dist)
            };
            let max_burn = (self.tank_litres - tank_cap * 0.05).max(0.0);
            let burn = raw_burn.0.min(max_burn);
            let dist = if raw_burn.0 > 0.0 {
                raw_burn.1 * (burn / raw_burn.0)
            } else {
                0.0
            };
            (burn, dist)
        } else {
            (0.0, 0.0)
        };

        self.tank_litres = (self.tank_litres - unrecorded_burn).max(0.0);
        self.odo_km += unrecorded_dist;
        let litres_after_burn = self.tank_litres;

        let fill = self.maybe_fill(start_s + gap_s * 0.5);
        let litres_after_fill = self.tank_litres;

        self.cursor_s = end_s;
        self.segments.push(Segment::Gap(GapSegment {
            truth: GapTruth {
                start_s,
                end_s,
                unrecorded_burn_litres: unrecorded_burn,
                unrecorded_distance_km: unrecorded_dist,
                fill,
            },
            litres_after_burn,
            litres_after_fill,
            odo_after_km: self.odo_km,
        }));
    }

    fn maybe_fill(&mut self, at_s: f64) -> Option<FillTruth> {
        let tank_cap = self.config.vehicle.tank_litres.max(1.0);
        let max_overfill = self.config.vehicle.max_overfill_litres.max(tank_cap);
        let level_pct = (self.tank_litres / tank_cap) * 100.0;
        let fp = &self.config.fills;
        let pf = self.config.noise.partial_fills.max(0.0);

        let kind = if level_pct < fp.low_threshold_pct
            || (self.chained_legs_remaining > 0 && level_pct < 45.0)
        {
            let w_full = fp.low_to_full.max(0.0);
            let w_splash = fp.low_splash.max(0.0) * pf;
            let w_emerg = fp.emergency_few_gal.max(0.0) * pf;
            let total = w_full + w_splash + w_emerg;
            if total <= 0.0 {
                FillKind::LowToFull
            } else {
                let u = self.rng.next_f64() * total;
                if u < w_full {
                    FillKind::LowToFull
                } else if u < w_full + w_splash {
                    FillKind::LowSplash
                } else {
                    FillKind::EmergencyFewGal
                }
            }
        } else if level_pct <= fp.mid_threshold_pct {
            let prob = (0.35 * (fp.mid_to_full / 0.24).clamp(0.0, 2.0)).clamp(0.0, 0.9);
            if self.rng.next_f64() < prob {
                if pf > 0.0 && self.rng.next_f64() < (0.12 * pf).min(0.4) {
                    FillKind::EmergencyFewGal
                } else {
                    FillKind::MidToFull
                }
            } else {
                return None;
            }
        } else if level_pct > fp.high_threshold_pct && level_pct < 96.0 {
            let prob = (0.12 * (fp.top_off_high / 0.10).clamp(0.0, 2.0)).clamp(0.0, 0.5);
            if self.rng.next_f64() < prob {
                FillKind::TopOffHigh
            } else {
                return None;
            }
        } else {
            return None;
        };

        let before_litres = self.tank_litres;
        let before_pct = (before_litres / tank_cap) * 100.0;
        let settled_before = eval_sender_curve(&self.config.vehicle.sender_curve, before_pct);

        let (target_litres, full_tank) = match kind {
            FillKind::TopOffHigh | FillKind::MidToFull | FillKind::LowToFull => {
                let target = if max_overfill > tank_cap
                    && self.rng.next_f64() < fp.overfill_chance.clamp(0.0, 1.0)
                {
                    self.rand_range(tank_cap, max_overfill)
                } else {
                    tank_cap * self.rand_range(0.985, 1.0)
                };
                (target.max(before_litres + 1.0), true)
            }
            FillKind::LowSplash => {
                let add = tank_cap * self.rand_range(0.08, 0.24);
                ((before_litres + add).min(tank_cap * 0.95), false)
            }
            FillKind::EmergencyFewGal => {
                let max_add = fp.emergency_max_litres.min(tank_cap * 0.24).max(1.0);
                let min_add = fp.emergency_min_litres.min(max_add * 0.5).max(0.5);
                let add = self.rand_range(min_add, max_add);
                ((before_litres + add).min(tank_cap * 0.95), false)
            }
        };

        let target_litres = target_litres.min(max_overfill);
        let litres_added = (target_litres - before_litres).max(0.0);
        self.tank_litres = before_litres + litres_added;
        let after_pct = (self.tank_litres / tank_cap) * 100.0;
        let settled_after = eval_sender_curve(&self.config.vehicle.sender_curve, after_pct);

        Some(FillTruth {
            at_s,
            kind,
            litres_added,
            full_tank,
            true_level_before_pct: before_pct,
            true_level_after_pct: after_pct,
            settled_sender_before_pct: settled_before,
            settled_sender_after_pct: settled_after,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_van_profile() -> VehicleFuelProfile {
        VehicleFuelProfile {
            tank_litres: 125.0,
            max_overfill_litres: 138.0,
            initial_level_pct: 82.0,
            initial_odometer_km: 320_000.0,
            base_l_per_100km: 21.6,
            sender_curve: vec![
                (0.0, 0.0),
                (10.0, 3.0),
                (25.0, 28.0),
                (50.0, 75.0),
                (75.0, 92.0),
                (95.0, 97.0),
                (97.0, 100.0),
                (100.0, 96.0),
            ],
        }
    }

    fn sample_compact_profile() -> VehicleFuelProfile {
        VehicleFuelProfile {
            tank_litres: 58.7,
            max_overfill_litres: 61.5,
            initial_level_pct: 78.0,
            initial_odometer_km: 140_000.0,
            base_l_per_100km: 8.9,
            sender_curve: vec![
                (0.0, 0.0),
                (10.0, 6.0),
                (25.0, 24.0),
                (50.0, 60.0),
                (75.0, 84.0),
                (94.0, 99.0),
                (100.0, 100.0),
            ],
        }
    }

    fn cfg_for(vehicle: VehicleFuelProfile, noise: NoiseKnobs) -> FuelScheduleConfig {
        FuelScheduleConfig {
            vehicle,
            driving: DrivingProfile::default(),
            fills: FillProfile::default(),
            noise,
        }
    }

    #[test]
    fn nonlinear_curve_supports_steep_low_end_and_top_dead_zone() {
        let profile = sample_van_profile();
        assert!((eval_sender_curve(&profile.sender_curve, 50.0) - 75.0).abs() < 1e-9);
        assert!((eval_sender_curve(&profile.sender_curve, 95.0) - 97.0).abs() < 1e-9);
        assert!((eval_sender_curve(&profile.sender_curve, 97.0) - 100.0).abs() < 1e-9);
        assert!(
            eval_sender_curve(&profile.sender_curve, 100.0)
                < eval_sender_curve(&profile.sender_curve, 97.0)
        );
        let low_slope = (eval_sender_curve(&profile.sender_curve, 25.0)
            - eval_sender_curve(&profile.sender_curve, 10.0))
            / 15.0;
        let high_slope = (eval_sender_curve(&profile.sender_curve, 95.0)
            - eval_sender_curve(&profile.sender_curve, 75.0))
            / 20.0;
        assert!(low_slope > high_slope * 3.0);
    }

    #[test]
    fn same_seed_is_deterministic_and_different_seeds_diverge() {
        let cfg = cfg_for(sample_van_profile(), NoiseKnobs::realistic());
        let mut a = FuelScheduleRuntime::new(cfg.clone(), 12345, "test");
        let mut b = FuelScheduleRuntime::new(cfg.clone(), 12345, "test");
        let mut c = FuelScheduleRuntime::new(cfg, 99999, "test");

        for step in 0..50 {
            let t = (step as f64) * 1800.0;
            assert_eq!(a.sample(t, step), b.sample(t, step));
        }
        assert!((0..20).any(|step| {
            let t = (step as f64) * 1800.0;
            a.sample(t, step) != c.sample(t, step)
        }));
    }

    #[test]
    fn clean_mode_has_zero_noise_and_full_fills_only() {
        let cfg = cfg_for(sample_van_profile(), NoiseKnobs::clean());
        let mut rt = FuelScheduleRuntime::new(cfg, 42, "clean");
        let mut t = 0.0;
        for _ in 0..10 {
            t = rt.next_drive_start_after(t) + 120.0;
            assert_eq!(
                rt.sample(t, 1).fuel_level_pct,
                rt.sample(t, 999).fuel_level_pct
            );
        }
        let truth = rt.ground_truth();
        assert!(truth.drives.len() >= 10);
        for d in &truth.drives {
            assert_eq!(d.slope_bias_pct, 0.0);
            assert_eq!(d.slosh_amplitude_pct, 0.0);
            assert_eq!(d.consumption_steps.len(), 1);
        }
        for g in &truth.gaps {
            assert_eq!(g.unrecorded_burn_litres, 0.0);
            if let Some(f) = g.fill {
                assert!(f.full_tank);
            }
        }
    }

    #[test]
    fn independent_noise_knobs_only_activate_their_own_source() {
        let mut knobs = NoiseKnobs::clean();
        knobs.slope = 1.0;
        let mut rt = FuelScheduleRuntime::new(cfg_for(sample_van_profile(), knobs), 7, "slope");
        rt.advance_to(200_000.0);
        let truth = rt.ground_truth();
        assert!(truth.drives.iter().any(|d| d.slope_bias_pct.abs() > 0.1));
        assert!(truth.drives.iter().all(|d| d.slosh_amplitude_pct == 0.0));
        assert!(truth.gaps.iter().all(|g| g.unrecorded_burn_litres == 0.0));

        let mut knobs = NoiseKnobs::clean();
        knobs.gap_consumption = 1.0;
        let mut rt = FuelScheduleRuntime::new(cfg_for(sample_van_profile(), knobs), 7, "gap");
        rt.advance_to(400_000.0);
        let truth = rt.ground_truth();
        assert!(truth.gaps.iter().any(|g| g.unrecorded_burn_litres > 0.1));
        assert!(truth.drives.iter().all(|d| d.slope_bias_pct == 0.0));
        assert!(truth.drives.iter().all(|d| d.slosh_amplitude_pct == 0.0));

        let mut knobs = NoiseKnobs::clean();
        knobs.sensor_noise = 1.0;
        let mut rt = FuelScheduleRuntime::new(cfg_for(sample_van_profile(), knobs), 7, "noise");
        assert_ne!(
            rt.sample(50.0, 1).fuel_level_pct,
            rt.sample(50.0, 2).fuel_level_pct
        );
    }

    #[test]
    fn realistic_long_run_covers_all_drive_classes_and_fill_kinds() {
        let cfg = cfg_for(sample_van_profile(), NoiseKnobs::realistic());
        let mut rt = FuelScheduleRuntime::new(cfg, 2026, "long");
        rt.advance_to(60.0 * 86_400.0);
        let truth = rt.ground_truth();
        assert!(truth.drives.len() >= 50, "drives={}", truth.drives.len());

        for name in ["short", "medium", "long", "road_trip"] {
            assert!(
                truth.drives.iter().any(|d| d.class_name == name),
                "missing class {name}"
            );
        }

        for d in &truth.drives {
            let miles = d.distance_km / KM_PER_MILE;
            match d.class_name.as_str() {
                "short" => assert!((0.8..=4.5).contains(&miles), "short {miles}"),
                "medium" => assert!((7.5..=16.0).contains(&miles), "medium {miles}"),
                "long" => assert!((19.0..=42.0).contains(&miles), "long {miles}"),
                "road_trip" => assert!((95.0..=310.0).contains(&miles), "road_trip {miles}"),
                other => panic!("unexpected class {other}"),
            }
            assert!(d.true_level_end_pct >= 0.0);
        }

        let fills: Vec<FillTruth> = truth.gaps.iter().filter_map(|g| g.fill).collect();
        assert!(fills.len() >= 10, "fills={}", fills.len());
        assert!(fills.iter().any(|f| f.kind == FillKind::LowToFull));
        assert!(fills.iter().any(|f| f.kind == FillKind::MidToFull));
        assert!(
            fills
                .iter()
                .any(|f| matches!(f.kind, FillKind::LowSplash | FillKind::EmergencyFewGal))
        );
        assert!(truth.drives.iter().any(|d| d.consumption_steps.len() > 1));
    }

    #[test]
    fn time_jump_matches_step_by_step_evaluation_and_custom_profile() {
        let cfg = cfg_for(sample_compact_profile(), NoiseKnobs::realistic());
        let mut stepped = FuelScheduleRuntime::new(cfg.clone(), 555, "jump");
        let mut jumped = FuelScheduleRuntime::new(cfg, 555, "jump");

        for sec in (0..=50_000).step_by(60) {
            let _ = stepped.sample(sec as f64, sec as u64);
        }
        assert_eq!(
            stepped.sample(50_000.0, 9999),
            jumped.sample(50_000.0, 9999)
        );
    }
}
