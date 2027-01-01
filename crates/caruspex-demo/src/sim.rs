//! The simulated car: its state is a pure function of the time since
//! "ignition on", so any moment can be looked at again.
//!
//! The values hang together the way they do in a car. The road (see
//! [`crate::route`]) gives the power the engine has to deliver, the power
//! gives the fuel, the fuel gives the air at lambda 1, and air and fuel give
//! load, manifold pressure, temperatures and torque. Fuel over power is a
//! straight line (Willans line), and the mass air flow and the two fuel trims
//! give back the fuel rate: `fuel = MAF * (1 + STFT + LTFT) / (14.7 lambda)`.
//!
//! Temperatures and the fuel used depend on everything before them. They are
//! integrated once over two rounds and kept every 16 seconds (a few
//! kilobytes, built when the first value is asked for); a sample walks on from
//! the entry before it. From the third round on the car repeats itself.
//!
//! Where the numbers come from: warm-up times and catalyst light-off from Li
//! and others, SAE 2005-01-3896 (coolant warm after five to nine minutes, oil
//! after ten to sixteen, light-off after three to six); the trim equation from
//! the VED data set (arXiv 1905.02081). Only measured facts are used, no text
//! or data of those works.

use std::cell::Cell;
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

pub(crate) use crate::route::Phase;
use crate::route::{FIRST_IDLE, PARKED_SECONDS, Point, Route, full_torque, rpm_at};

pub(crate) const AMBIENT: f64 = 12.0; // deg C
pub(crate) const BARO: f64 = 99.0; // kPa
pub(crate) const ODOMETER_START: f64 = 48213.4;
pub(crate) const FUEL_START: f64 = 64.3; // percent
pub(crate) const TANK_LITRES: f64 = 50.0;
pub(crate) const CRANK_SECONDS: f64 = 1.0;

const DISPLACEMENT: f64 = 1.4; // litres
const AIR_PER_LITRE: f64 = 1.184; // g, at 25 deg C and sea level
const AIR_PER_FUEL: f64 = 14.7;
const PETROL_HEAT: f64 = 42_700.0; // J/g
const PETROL_DENSITY: f64 = 745.0; // g/l
const INDICATED_EFFICIENCY: f64 = 0.38;
const FRICTION_PRESSURE: f64 = 1.5e5; // Pa, warm engine, pumping included
const ACCESSORIES: f64 = 900.0; // W
const REFERENCE_TORQUE: f64 = 150.0; // Nm, PID 63 of the pack
/// Air through the leak behind the air mass meter, at full vacuum, in g/s.
const LEAK: f64 = 0.36;

/// What is wrong with the car. The measured values follow it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Condition(u8);

impl Condition {
    pub(crate) const VACUUM_LEAK: Condition = Condition(1);
    pub(crate) const MISFIRE: Condition = Condition(2);
    pub(crate) const WORN_CATALYST: Condition = Condition(4);
    pub(crate) const WEAK_BATTERY: Condition = Condition(8);
    pub(crate) const STUCK_THERMOSTAT: Condition = Condition(16);

    /// The names a pack uses under `condition`.
    pub(crate) const NAMES: [(&'static str, Condition); 5] = [
        ("vacuum_leak", Condition::VACUUM_LEAK),
        ("misfire", Condition::MISFIRE),
        ("worn_catalyst", Condition::WORN_CATALYST),
        ("weak_battery", Condition::WEAK_BATTERY),
        ("stuck_thermostat", Condition::STUCK_THERMOSTAT),
    ];

    pub(crate) fn with(self, other: Condition) -> Condition {
        Condition(self.0 | other.0)
    }

    pub(crate) fn has(self, other: Condition) -> bool {
        self.0 & other.0 != 0
    }
}

/// Everything a sensor could report at one moment.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sample {
    pub phase: Phase,
    pub engine_on: bool,
    pub run_time: f64, // s since the last engine start
    pub elapsed: f64,  // s since the first engine start, parking included
    pub starts: f64,
    pub speed: f64,
    pub rpm: f64,
    pub distance_km: f64,
    pub height: f64,
    pub gear: i32,
    pub gear_ratio: f64,
    pub load: f64,
    pub load_abs: f64,
    pub throttle_rel: f64,
    pub throttle_abs: f64,
    pub throttle_cmd: f64,
    pub pedal_d: f64,
    pub pedal_e: f64,
    pub pedal_rel: f64,
    pub map: f64,
    pub baro: f64,
    pub maf: f64,
    pub fuel_rate: f64, // l/h
    pub fuel_mass: f64, // g/s
    pub exhaust_flow: f64,
    pub timing: f64,
    pub ambient: f64,
    pub iat: f64,
    pub coolant: f64,
    pub radiator: f64,
    pub oil: f64,
    pub cat_temp: f64,
    pub rail: f64, // kPa
    pub purge: f64,
    pub stft: f64,
    pub ltft: f64,
    pub o2up: f64,
    pub o2down: f64,
    pub lambda: f64,
    pub fuel_status: i32,
    pub battery: f64,
    pub fuel_level: f64,
    pub litres_used: f64,
    pub odometer: f64,
    pub torque_demand: f64,
    pub torque_actual: f64,
    pub torque_friction: f64,
}

impl Default for Sample {
    fn default() -> Self {
        Sample {
            phase: Phase::Off,
            engine_on: false,
            run_time: 0.0,
            elapsed: 0.0,
            starts: 0.0,
            speed: 0.0,
            rpm: 0.0,
            distance_km: 0.0,
            height: 0.0,
            gear: 0,
            gear_ratio: 0.0,
            load: 0.0,
            load_abs: 0.0,
            throttle_rel: 0.0,
            throttle_abs: 14.5,
            throttle_cmd: 0.0,
            pedal_d: 14.9,
            pedal_e: 7.45,
            pedal_rel: 0.0,
            map: BARO,
            baro: BARO,
            maf: 0.0,
            fuel_rate: 0.0,
            fuel_mass: 0.0,
            exhaust_flow: 0.0,
            timing: 0.0,
            ambient: AMBIENT,
            iat: AMBIENT + 2.0,
            coolant: AMBIENT,
            radiator: AMBIENT,
            oil: AMBIENT,
            cat_temp: AMBIENT,
            rail: 0.0,
            purge: 0.0,
            stft: 0.0,
            ltft: 0.0,
            o2up: 0.45,
            o2down: 0.45,
            lambda: 1.0,
            fuel_status: 0x00,
            battery: 12.6,
            fuel_level: FUEL_START,
            litres_used: 0.0,
            odometer: ODOMETER_START,
            torque_demand: 0.0,
            torque_actual: 0.0,
            torque_friction: 0.0,
        }
    }
}

/// What builds up over the drive.
#[derive(Clone, Copy, Debug)]
struct Slow {
    coolant: f64,
    oil: f64,
    catalyst: f64,
    intake: f64,
    litres: f64,
    /// The air flow the long term trim has got used to, in g/s.
    trim_air: f64,
}

const COLD: Slow = Slow {
    coolant: AMBIENT,
    oil: AMBIENT,
    catalyst: AMBIENT,
    intake: AMBIENT + 2.0,
    litres: 0.0,
    trim_air: 2.0,
};

/// The engine at one moment.
struct Engine {
    on: bool,
    ambient: f64,
    rpm: f64,
    power: f64,    // W at the gearbox
    friction: f64, // W
    cut: bool,
    closed_loop: bool,
    lambda: f64, // commanded
    air: f64,    // g/s into the cylinders
    air_full: f64,
    fuel: f64, // g/s
    load: f64,
    load_abs: f64,
    map: f64,
    baro: f64,
    leak: f64,
}

/// Rises smoothly from 0 to 1 between `from` and `to`.
fn ramp(x: f64, from: f64, to: f64) -> f64 {
    let x = ((x - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn smooth_max(a: f64, b: f64, width: f64) -> f64 {
    let h = (width - (a - b).abs()).max(0.0) / width;
    a.max(b) + h * h * width / 4.0
}

/// Mass flow through an opening, as a share of the choked flow.
fn flow_share(pressure_ratio: f64) -> f64 {
    let r = pressure_ratio.clamp(0.0, 0.999);
    if r <= 0.528 {
        return 1.0;
    }
    ((r.powf(1.4286) - r.powf(1.7143)) * 7.0).sqrt() / 0.6847
}

fn engine(p: &Point, route: &Route, slow: &Slow) -> Engine {
    let baro = BARO * (-p.height / 8400.0).exp();
    let ambient = AMBIENT - 0.0065 * p.height;
    // 1 at ambient, 0 from 65 deg C.
    let cold = ((65.0 - slow.coolant) / 53.0).clamp(0.0, 1.0);
    let mut e = Engine {
        on: false,
        ambient,
        rpm: 0.0,
        power: 0.0,
        friction: 0.0,
        cut: false,
        closed_loop: false,
        lambda: 1.0,
        air: 0.0,
        air_full: 1.0,
        fuel: 0.0,
        load: 0.0,
        load_abs: 0.0,
        map: baro,
        baro,
        leak: 0.0,
    };
    if matches!(p.phase, Phase::Off | Phase::Crank) {
        return e;
    }
    e.on = true;

    // Below about 25 km/h the torque converter slips.
    let idle = 760.0 + 340.0 * cold + 450.0 * (-p.run_time).exp() * ramp(p.run_time, 0.0, 0.4);
    let launch = 280.0 * p.acceleration.max(0.0) * (1.0 - p.speed / 40.0).max(0.0);
    e.rpm = smooth_max(rpm_at(p.speed, p.shift_rpm_ratio), idle + launch, 180.0);

    let turns = e.rpm / 120.0; // intake strokes of all cylinders per second
    e.power = route.engine_power(p);
    e.friction = FRICTION_PRESSURE * (1.0 + 0.6 * cold) * DISPLACEMENT / 1000.0 * turns;
    let to_fuel = |watts: f64| watts / INDICATED_EFFICIENCY / PETROL_HEAT;
    let full = to_fuel(full_torque(e.rpm) * e.rpm * PI / 30.0 + e.friction);
    let wanted = e.power + e.friction + ACCESSORIES;
    e.cut = wanted <= 0.0 && e.rpm > 1200.0 && slow.coolant > 30.0;
    e.closed_loop = if slow.coolant >= 60.0 {
        p.run_time > 6.0
    } else {
        p.run_time > 25.0 && slow.coolant > 24.0
    };
    if !e.closed_loop {
        e.lambda = 0.9 + 0.06 * (1.0 - cold);
    }
    // The least the engine burns without stumbling, and the most it can.
    let least = to_fuel(0.65 * (e.friction + ACCESSORIES));
    e.air_full = full * AIR_PER_FUEL;
    if e.cut {
        e.air = 0.11 * e.air_full;
    } else {
        let burnt = to_fuel(wanted).max(least).min(full);
        e.air = burnt * AIR_PER_FUEL;
        e.fuel = burnt / e.lambda;
    }
    e.load = 100.0 * e.air / e.air_full;
    let swept = AIR_PER_LITRE * DISPLACEMENT * turns;
    e.load_abs = 100.0 * e.air / swept;
    e.map = (7.0 + e.load_abs).min(baro - 1.0);
    e.leak = LEAK * flow_share(e.map / baro);
    e
}

impl Slow {
    /// One step of `seconds`, with everything taken from its middle.
    fn step(&mut self, elapsed: f64, seconds: f64, whole: f64, stuck: bool) {
        let route = Route::get();
        let p = route.at(elapsed + whole / 2.0);
        let e = engine(&p, route, self);
        let above = self.coolant - e.ambient;
        let heat = e.fuel * PETROL_HEAT; // W

        // A third of the heat goes into the coolant. The thermostat opens
        // from 86 deg C; behind it the wind or the fan cools the radiator.
        let thermostat = ((self.coolant - 86.0) / 8.0).clamp(0.0, 1.0);
        let fan = if e.on {
            500.0 * ((self.coolant - 96.0) / 3.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let radiator = if stuck {
            110.0 + 2.6 * p.speed
        } else {
            thermostat * (40.0 + 14.0 * p.speed + fan)
        };
        let pump = if e.on { 300.0 } else { 0.0 };
        let to_oil = 60.0 * (self.coolant - self.oil);
        let coolant =
            (0.30 * heat + pump - (14.0 + 0.25 * p.speed + radiator) * above - to_oil) / 40e3;
        let oil = (to_oil + 0.048 * heat - (4.0 + 0.15 * p.speed) * (self.oil - e.ambient)) / 12e3;

        let (exhaust, lag) = if !e.on {
            (e.ambient, 900.0)
        } else if e.cut {
            (330.0, 60.0)
        } else {
            let burning = 60.0 * ramp(self.catalyst, 200.0, 300.0);
            (
                430.0 + 430.0 * (e.air / 35.0).min(1.0).powf(0.6) + burning,
                12.0 + 70.0 * (-e.air / 6.0).exp(),
            )
        };
        let soaked = 24.0 * (-p.speed / 22.0).exp() * (above / 78.0).clamp(0.0, 1.0);
        let intake =
            (e.ambient + 4.0 + soaked - self.intake) / (20.0 + 60.0 * (-p.speed / 25.0).exp());

        self.catalyst += seconds * (exhaust - self.catalyst) / lag;
        self.coolant += seconds * coolant;
        self.oil += seconds * oil;
        self.intake += seconds * intake;
        self.litres += seconds * e.fuel / PETROL_DENSITY;
        if e.on && !e.cut {
            self.trim_air += seconds * (e.air - self.trim_air) / 10.0;
        }
    }
}

const KEEP_EVERY: usize = 16; // s

/// The slow values of the first two rounds.
struct Track {
    kept: Vec<[f32; 6]>,
    /// Litres burnt in the second round, and in every one after it.
    litres_per_round: f64,
    /// When the coolant first reaches 70 deg C.
    warm_at: f64,
}

impl Track {
    fn get(stuck: bool) -> &'static Track {
        static TRACKS: [OnceLock<Track>; 2] = [const { OnceLock::new() }; 2];
        TRACKS[usize::from(stuck)].get_or_init(|| Track::new(stuck))
    }

    fn new(stuck: bool) -> Track {
        let round = Route::get().seconds;
        let end = (FIRST_IDLE + 2.0 * round) as usize;
        let mut kept = Vec::with_capacity(end / KEEP_EVERY + 1);
        let mut slow = COLD;
        let mut warm_at = f64::INFINITY;
        let mut first_round = 0.0;
        for second in 0..=end {
            if second % KEEP_EVERY == 0 {
                kept.push([
                    slow.coolant as f32,
                    slow.oil as f32,
                    slow.catalyst as f32,
                    slow.intake as f32,
                    slow.litres as f32,
                    slow.trim_air as f32,
                ]);
            }
            if second == (FIRST_IDLE + round) as usize {
                first_round = slow.litres;
            }
            if second == end {
                break;
            }
            let before = slow.coolant;
            slow.step(second as f64, 1.0, 1.0, stuck);
            if warm_at.is_infinite() && slow.coolant >= 70.0 {
                warm_at = second as f64 + (70.0 - before) / (slow.coolant - before);
            }
        }
        Track {
            kept,
            litres_per_round: slow.litres - first_round,
            warm_at,
        }
    }

    fn at(&self, elapsed: f64, stuck: bool) -> Slow {
        let round = Route::get().seconds;
        // From the third round on the second one is played again.
        let again = ((elapsed - FIRST_IDLE) / round - 1.0).floor().max(0.0);
        let within = (elapsed - again * round).max(0.0);
        let index = (within as usize / KEEP_EVERY).min(self.kept.len() - 1);
        let k = self.kept[index].map(f64::from);
        let mut slow = Slow {
            coolant: k[0],
            oil: k[1],
            catalyst: k[2],
            intake: k[3],
            litres: k[4],
            trim_air: k[5],
        };
        let mut second = (index * KEEP_EVERY) as f64;
        while within > second {
            slow.step(second, (within - second).min(1.0), 1.0, stuck);
            second += 1.0;
        }
        slow.litres += again * self.litres_per_round;
        slow
    }
}

/// Litres in the tank. While the car is parked it is filled up again when
/// less than eight litres are left.
fn tank(route: &Route, p: &Point, used: f64, per_round: f64) -> f64 {
    const FULL: f64 = 47.0;
    const LOW: f64 = 8.0;
    let start = FUEL_START / 100.0 * TANK_LITRES;
    // Rounds until the first filling, and from one to the next.
    let first = ((start - LOW) / per_round).floor().max(1.0);
    let every = ((FULL - LOW) / per_round).floor().max(1.0);
    let filling = ramp(
        p.tau,
        route.parked_from() + 10.0,
        route.parked_from() + 40.0,
    );
    let done = p.round + 1.0; // this round counts from its parking on
    let level = start - used;
    // What the fillings before this moment have put in, each back to FULL.
    let filled = |rounds: f64| {
        if rounds < first {
            0.0
        } else {
            let count = ((rounds - first) / every).floor() + 1.0;
            FULL - start + first * per_round + (count - 1.0) * every * per_round
        }
    };
    let before = filled(p.round);
    let after = filled(done);
    (level + before + (after - before) * filling).clamp(0.0, TANK_LITRES)
}

/// The whole car as a pure function of time.
pub(crate) fn simulate(t: f64, start: f64, condition: Condition) -> Sample {
    // One request often reads several values of the same moment.
    thread_local! {
        static LAST: Cell<Option<(f64, f64, Condition, Sample)>> = const { Cell::new(None) };
    }
    if let Some((at, from, with, sample)) = LAST.get()
        && at.to_bits() == t.to_bits()
        && from.to_bits() == start.to_bits()
        && with == condition
    {
        return sample;
    }
    let sample = work_out(t, start, condition);
    LAST.set(Some((t, start, condition, sample)));
    sample
}

fn work_out(t: f64, start: f64, condition: Condition) -> Sample {
    let leak = condition.has(Condition::VACUUM_LEAK);
    let weak = condition.has(Condition::WEAK_BATTERY);
    let stuck = condition.has(Condition::STUCK_THERMOSTAT);
    let resting = resting_volts(weak);
    let trim_at_rest = long_term_trim(2.0, leak);
    if t < start + CRANK_SECONDS {
        let mut s = Sample {
            ltft: trim_at_rest,
            // A battery at rest, sagging a little with the ignition on.
            battery: (resting - 0.0004 * t.max(0.0)).max(resting - 0.17),
            ..Sample::default()
        };
        if t >= start {
            crank(&mut s, t - start, weak);
            s.starts = 1.0;
        }
        return s;
    }

    let elapsed = t - start - CRANK_SECONDS;
    let route = Route::get();
    let track = Track::get(stuck);
    let p = route.at(elapsed);
    let slow = track.at(elapsed, stuck);
    let e = engine(&p, route, &slow);

    let used = slow.litres;
    let thermostat = if stuck {
        1.0
    } else {
        ramp(slow.coolant, 85.0, 94.0)
    };
    let mut s = Sample {
        phase: p.phase,
        engine_on: e.on,
        run_time: p.run_time,
        elapsed,
        starts: route.starts(&p),
        speed: p.speed,
        distance_km: p.distance_km,
        height: p.height,
        gear: p.gear,
        gear_ratio: p.gear_ratio,
        map: e.map,
        baro: e.baro,
        ambient: e.ambient,
        iat: slow.intake,
        coolant: slow.coolant,
        // Behind the radiator it stays cold until the thermostat opens.
        radiator: e.ambient + (slow.coolant - e.ambient) * (0.12 + 0.6 * thermostat),
        oil: slow.oil,
        // What a missing cylinder leaves unburnt burns in the catalyst.
        cat_temp: slow.catalyst
            + if condition.has(Condition::MISFIRE) {
                45.0 * ramp(slow.catalyst, 250.0, 450.0)
            } else {
                0.0
            },
        ltft: long_term_trim(slow.trim_air, leak),
        fuel_level: tank(route, &p, used, track.litres_per_round) / TANK_LITRES * 100.0,
        litres_used: used,
        odometer: ODOMETER_START + p.distance_km,
        ..Sample::default()
    };
    if !e.on {
        // The surface charge fades after the engine stops.
        let fades = if weak { 5.0 } else { 20.0 };
        s.battery = resting - 0.1 + 0.6 * (-p.parked / fades).exp();
        // It takes a moment until the engine stands still.
        s.rpm = 760.0 * (1.0 - ramp(p.parked, 0.0, 0.8));
        if p.phase == Phase::Crank {
            crank(&mut s, p.parked - PARKED_SECONDS, weak);
        }
        return s;
    }
    let idling = 1.0 - ramp(p.speed, 0.0, 6.0);

    // A cylinder that does not fire makes the engine shake at idle.
    let missing = if condition.has(Condition::MISFIRE) {
        let burst = (TAU * 0.23 * t).sin() * (TAU * 0.071 * t + 1.0).sin();
        ((burst - 0.35) / 0.65).max(0.0)
    } else {
        0.0
    };
    s.rpm = e.rpm + idling * (8.0 * (t * 7.3).sin() - 90.0 * missing);
    if p.run_time < 0.5 {
        // It runs up from the speed of the starter.
        s.rpm = 240.0 + (s.rpm - 240.0) * ramp(p.run_time, 0.0, 0.5);
    }
    s.load = e.load;
    s.load_abs = e.load_abs;

    // Torque inside the cylinders in percent of the reference torque.
    let omega = e.rpm * PI / 30.0;
    let percent = |watts: f64| 100.0 * watts / omega / REFERENCE_TORQUE;
    s.torque_friction = percent(e.friction);
    if !e.cut {
        s.torque_demand = percent(e.fuel * e.lambda * PETROL_HEAT * INDICATED_EFFICIENCY);
        s.torque_actual = s.torque_demand * (0.985 - 0.05 * missing);
    }

    // The driver, and the opening of the throttle that lets this air through:
    // a disc of 54 mm, closed at five degrees.
    let wish = (e.power / omega / full_torque(e.rpm)).clamp(0.0, 1.0);
    s.pedal_rel = 80.0 * wish.powf(0.75);
    s.pedal_d = 14.9 + 0.8 * s.pedal_rel;
    s.pedal_e = s.pedal_d / 2.0;
    let choked = 0.8 * 2.29e-3 * 0.6847 * e.baro * 1000.0 / (287.0 * (s.iat + 273.0)).sqrt();
    let share = (e.air / 1000.0 / (choked * flow_share(e.map / e.baro))).clamp(0.0, 1.0);
    let angle = (1.0 - share).acos().to_degrees();
    s.throttle_rel = ((angle - 2.5) / 0.875).clamp(0.0, 100.0);
    s.throttle_abs = 14.5 + 0.82 * s.throttle_rel;
    s.throttle_cmd = s.throttle_rel;

    // Ignition: late while the catalyst heats up, early at part load, late
    // again at full load. At idle it steadies the engine speed.
    let heating = 1.0 - ramp(slow.catalyst, 200.0, 330.0);
    let driving = 38.0 - 0.27 * e.load + (e.rpm - 2000.0) / 250.0;
    let standing = 9.0 + 1.5 * (t * 2.1).sin();
    s.timing = idling * standing + (1.0 - idling) * driving - 12.0 * heating;
    s.rail = 3600.0 + 100.0 * e.load + 0.6 * e.rpm;

    // The mixture. The upstream sensor switches around lambda 1, the short
    // term trim follows it, the long term trim holds what stays.
    let phase = TAU * 1.1 * t;
    let swing = if e.closed_loop && !e.cut {
        2.5 * (3.0 * (phase - 0.5).sin()).tanh()
    } else {
        0.0
    };
    let through_meter = e.air - if leak { e.leak } else { 0.0 };
    let meter = 1.0 / (1.0 + BASE_TRIM / 100.0);
    s.maf = through_meter * meter;
    if e.cut {
        s.fuel_status = 0x04;
        s.lambda = 1.99;
        s.o2up = 0.04;
        s.o2down = 0.08;
    } else if !e.closed_loop {
        s.fuel_status = 0x01;
        s.lambda = e.lambda;
        let sensor_warm = ramp(p.run_time, 8.0, 20.0);
        s.o2up = 0.45 + 0.33 * sensor_warm;
        s.o2down = 0.45 + 0.2 * ramp(slow.catalyst, 250.0, 330.0);
    } else {
        s.fuel_status = 0x02;
        let needed = (e.air / s.maf - 1.0) * 100.0;
        s.stft = (needed - s.ltft + swing + 4.0 * missing).clamp(-25.0, 25.0);
        let rich = (3.0 * phase.sin()).tanh() - 1.2 * missing;
        s.o2up = (0.45 + 0.38 * rich).clamp(0.05, 0.9);
        let works = ramp(slow.catalyst, 250.0, 330.0);
        s.o2down = if condition.has(Condition::WORN_CATALYST) {
            // It stores little oxygen, so the sensor behind it follows the
            // one in front (P0420).
            0.47 + 0.24 * (2.0 * (phase - 1.1).sin()).tanh()
        } else {
            0.45 + works * (0.23 + 0.03 * (t * 0.21).sin())
        };
    }
    if !e.cut {
        s.fuel_mass = s.maf * (1.0 + (s.stft + s.ltft) / 100.0) / (AIR_PER_FUEL * s.lambda);
        s.fuel_rate = s.fuel_mass * 3600.0 / PETROL_DENSITY;
        s.purge = if e.closed_loop {
            ramp(slow.coolant, 60.0, 68.0) * (6.0 + 0.45 * e.load).min(40.0)
        } else {
            0.0
        };
    }
    s.exhaust_flow = (e.air + s.fuel_mass) * 3.6;

    // The alternator holds more voltage in the cold and on the overrun.
    s.battery = 14.36 - 0.0035 * (slow.coolant - AMBIENT) - 0.12 * idling - 0.15 * e.load / 100.0
        + if e.cut { 0.2 } else { 0.0 }
        + 0.03 * (t * 0.9).sin()
        - below_charging(p.run_time, weak);
    s
}

/// Percent the mixture is off without any fault.
const BASE_TRIM: f64 = 1.6;

/// The air through a leak is the same at every speed, so the correction is
/// large at idle and hardly there on the motorway.
fn long_term_trim(air: f64, leak: bool) -> f64 {
    let leaking = if leak {
        LEAK / (air - LEAK).max(0.5)
    } else {
        0.0
    };
    let total = (1.0 + BASE_TRIM / 100.0) * (1.0 + leaking) - 1.0;
    (total * 100.0).clamp(-25.0, 25.0)
}

fn resting_volts(weak: bool) -> f64 {
    if weak { 11.92 } else { 12.62 }
}

/// The voltage drops with the inrush and recovers while the starter turns.
fn crank_volts(since: f64, weak: bool) -> f64 {
    let (deep, turned) = if weak { (7.4, 8.6) } else { (9.8, 10.7) };
    turned - (turned - deep) * (-since / 0.2).exp() + 0.2 * (since * 25.0).sin()
}

/// What is missing to the charging voltage while the alternator takes over.
fn below_charging(run_time: f64, weak: bool) -> f64 {
    let (volts, seconds) = if weak { (1.5, 60.0) } else { (0.7, 12.0) };
    volts * (-run_time / seconds).exp() + 2.5 * (-run_time / 0.3).exp()
}

/// The voltage of a car that is started for the battery test, `since` seconds
/// after the key turned (negative before that). `running` is what the car
/// shows with the engine on; a truck has two batteries in a row.
pub(crate) fn volts_of_a_start(running: f64, since: f64, condition: Condition) -> f64 {
    let weak = condition.has(Condition::WEAK_BATTERY);
    let batteries = if running > 19.0 { 2.0 } else { 1.0 };
    if since < 0.0 {
        running.min(batteries * resting_volts(weak))
    } else if since < CRANK_SECONDS {
        batteries * crank_volts(since, weak)
    } else {
        running - batteries * below_charging(since - CRANK_SECONDS, weak)
    }
}

/// The starter turns the engine.
fn crank(s: &mut Sample, since: f64, weak: bool) {
    s.phase = Phase::Crank;
    let turning = 0.5 + 0.5 * ramp(since, 0.0, 0.25);
    s.rpm = turning * (if weak { 165.0 } else { 240.0 } + 30.0 * (since * 40.0).sin());
    s.battery = crank_volts(since, weak);
    s.fuel_status = 0x01;
    s.lambda = 0.9;
    s.rail = 3000.0;
}

/// Seconds after the first engine start at which the coolant reaches 70 deg
/// C, which counts as a warm-up cycle. Never with a thermostat stuck open.
pub(crate) fn warm_up_run_time(condition: Condition) -> f64 {
    Track::get(condition.has(Condition::STUCK_THERMOSTAT)).warm_at
}

#[cfg(test)]
mod tests;
