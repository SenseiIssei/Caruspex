//! How the demo truck drives: a loaded articulated truck of 32 t that pulls
//! away, keeps 80 km/h over gentle hills, brakes and stands, again and again.
//!
//! As in the demo car the road gives the power, the power gives the fuel, and
//! torque, load, boost and exhaust temperature follow from it. The counters
//! (distance, revolutions, fuel) only ever go up.

use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// Outside temperature the truck starts from.
pub(super) const AMBIENT: f64 = 18.0;

/// Seconds, speed at the end in km/h.
const LEGS: [(f64, f64); 5] = [
    (20.0, 0.0),
    (60.0, 80.0),
    (90.0, 80.0),
    (25.0, 0.0),
    (15.0, 0.0),
];
const ROUND: f64 = 210.0;
const BRAKING_LEG: usize = 3;

// Twelve gears, the last one direct. The gearbox skips gears when pulling away.
const RATIOS: [f64; 12] = [
    14.94, 11.73, 9.04, 7.09, 5.54, 4.35, 3.44, 2.70, 2.08, 1.63, 1.27, 1.00,
];
const UPSHIFTS: [u8; 8] = [2, 4, 6, 8, 9, 10, 11, 12];
const AXLE: f64 = 2.64;
const TYRE_CIRCUMFERENCE: f64 = 3.2; // m
const SHIFT_SECONDS: f64 = 1.0;

const MASS: f64 = 32_000.0; // kg
const ROLLING: f64 = 0.0055;
const DRAG_AREA: f64 = 5.5; // m2
const DRIVELINE: f64 = 0.95;
const DISPLACEMENT: f64 = 12.8; // l
const FRICTION_PRESSURE: f64 = 1.6e5; // Pa
const ACCESSORIES: f64 = 5_000.0; // W
const EFFICIENCY: f64 = 0.45;
const DIESEL_HEAT: f64 = 35.8e6; // J/l
const REFERENCE_TORQUE: f64 = 2_600.0; // Nm
const IDLE: f64 = 600.0;

/// The state of the truck at one moment.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TruckState {
    pub running: bool,
    pub run_time: f64,
    pub speed: f64,
    pub rpm: f64,
    pub braking: bool,
    /// Brake pedal, percent.
    pub brake: f64,
    pub gear: f64,
    /// Torque in the cylinders, percent of the reference torque.
    pub torque: f64,
    /// Share of the torque the engine can give at this speed, percent.
    pub load: f64,
    pub pedal: f64,
    pub fuel_rate: f64, // l/h
    pub boost: f64,     // kPa above the air outside
    pub coolant: f64,
    pub oil: f64,
    pub gearbox: f64,
    pub exhaust: f64,
    pub volts: f64,
    pub distance_km: f64,
    pub revolutions: f64,
}

struct Shift {
    tau: f64,
    /// 0 while the truck stands.
    gear: u8,
    km: f64,
    revolutions: f64,
}

struct Plan {
    shifts: Vec<Shift>,
    km: f64,
    revolutions: f64,
}

/// Speed (km/h), acceleration (m/s2), distance (km) and leg at a second of
/// the round.
fn road(tau: f64) -> (f64, f64, f64, usize) {
    let (mut s, mut from, mut km) = (tau, 0.0, 0.0);
    for (i, &(seconds, to)) in LEGS.iter().enumerate() {
        let change = to - from;
        let w = PI / seconds;
        let at = |s: f64| {
            (
                (from + change * (1.0 - (w * s).cos()) / 2.0).max(0.0),
                change * w * (w * s).sin() / 2.0 / 3.6,
                (from * s + change * (s / 2.0 - (w * s).sin() / (2.0 * w))) / 3600.0,
            )
        };
        if s <= seconds || i + 1 == LEGS.len() {
            let (v, a, part) = at(s.min(seconds));
            return (v, a, km + part, i);
        }
        km += at(seconds).2;
        s -= seconds;
        from = to;
    }
    (0.0, 0.0, km, 0)
}

/// Turns of the engine for one kilometre in a gear.
fn turns_per_km(gear: u8) -> f64 {
    1000.0 / TYRE_CIRCUMFERENCE * AXLE * RATIOS[usize::from(gear) - 1]
}

fn locked_rpm(speed: f64, gear: u8) -> f64 {
    speed / 60.0 * turns_per_km(gear)
}

fn full_torque(rpm: f64) -> f64 {
    let x = (rpm - 1150.0) / 1100.0;
    (2_400.0 * (1.0 - x * x)).max(300.0)
}

impl Plan {
    fn get() -> &'static Plan {
        static PLAN: OnceLock<Plan> = OnceLock::new();
        PLAN.get_or_init(Plan::new)
    }

    fn new() -> Plan {
        let mut shifts: Vec<Shift> = Vec::with_capacity(24);
        let mut gear = 0u8;
        for i in 0..(ROUND * 10.0) as usize {
            let tau = i as f64 / 10.0;
            let (speed, _, km, leg) = road(tau);
            let waited = shifts.last().is_none_or(|s| tau - s.tau > 2.0);
            let next = if speed < 0.2 {
                0
            } else if gear == 0 {
                UPSHIFTS[0]
            } else if leg == BRAKING_LEG {
                if waited && gear > 2 && locked_rpm(speed, gear) < 800.0 {
                    gear - 2
                } else {
                    gear
                }
            } else if waited && locked_rpm(speed, gear) > if gear < 10 { 1500.0 } else { 1300.0 } {
                // It cruises in the last gear, not in the one below.
                UPSHIFTS.iter().copied().find(|g| *g > gear).unwrap_or(gear)
            } else {
                gear
            };
            if next != gear || i == 0 {
                let revolutions = shifts.last().map_or(0.0, |s| s.turned(tau, km));
                shifts.push(Shift {
                    tau,
                    gear: next,
                    km,
                    revolutions,
                });
                gear = next;
            }
        }
        shifts.shrink_to_fit();
        let km = road(ROUND).2;
        let revolutions = shifts.last().map_or(0.0, |s| s.turned(ROUND, km));
        Plan {
            shifts,
            km,
            revolutions,
        }
    }
}

impl Shift {
    /// Turns of the engine in this round, up to `tau` in this gear.
    fn turned(&self, tau: f64, km: f64) -> f64 {
        self.revolutions
            + if self.gear == 0 {
                (tau - self.tau) * IDLE / 60.0
            } else {
                (km - self.km) * turns_per_km(self.gear)
            }
    }
}

/// The truck at time `t` (seconds since ignition on).
pub(crate) fn state_at(t: f64, engine_start: f64) -> TruckState {
    if t < engine_start {
        return TruckState {
            running: false,
            run_time: 0.0,
            speed: 0.0,
            rpm: 0.0,
            braking: false,
            brake: 0.0,
            gear: 0.0,
            torque: 0.0,
            load: 0.0,
            pedal: 0.0,
            fuel_rate: 0.0,
            boost: 0.0,
            coolant: AMBIENT,
            oil: AMBIENT,
            gearbox: AMBIENT,
            exhaust: AMBIENT,
            volts: 24.8,
            distance_km: 0.0,
            revolutions: 0.0,
        };
    }
    let plan = Plan::get();
    let run = t - engine_start;
    let round = (run / ROUND).floor();
    let tau = run - round * ROUND;
    let (speed, acceleration, km, leg) = road(tau);
    let index = plan
        .shifts
        .partition_point(|s| s.tau <= tau)
        .saturating_sub(1);
    let shift = &plan.shifts[index];
    let gear = shift.gear;

    // The clutch slips while pulling away, and a shift takes a second.
    let locked = |g: u8| if g == 0 { 0.0 } else { locked_rpm(speed, g) };
    let before = index.checked_sub(1).map_or(gear, |i| plan.shifts[i].gear);
    let x = ((tau - shift.tau) / SHIFT_SECONDS).clamp(0.0, 1.0);
    let engaged = locked(before) + (locked(gear) - locked(before)) * x * x * (3.0 - 2.0 * x);
    let near = (150.0 - (engaged - IDLE).abs()).max(0.0) / 150.0;
    let rpm = engaged.max(IDLE) + near * near * 150.0 / 4.0;

    let v = speed / 3.6;
    // Hills of about one percent, two on every cruise.
    let grade = 0.009 * (TAU * 4.0 * km / plan.km).sin();
    let force = MASS * (acceleration + 9.81 * ((ROLLING * (v / 3.0).min(1.0)) + grade))
        + 0.5 * 1.22 * DRAG_AREA * v * v;
    let wheel = force * v;
    let braking = leg == BRAKING_LEG && speed > 1.0;
    let friction = FRICTION_PRESSURE * DISPLACEMENT / 1000.0 * rpm / 120.0;
    let omega = rpm * PI / 30.0;
    let most = full_torque(rpm) * omega + friction;
    let inside = (wheel.max(wheel * DRIVELINE * DRIVELINE) / DRIVELINE + friction + ACCESSORIES)
        .clamp(0.0, most);
    let load = (100.0 * inside / most).min(100.0);
    let warm = |to: f64, seconds: f64| AMBIENT + (to - AMBIENT) * (1.0 - (-run / seconds).exp());
    TruckState {
        running: true,
        run_time: run,
        speed,
        rpm,
        braking,
        brake: if braking {
            (-acceleration * 30.0).clamp(0.0, 100.0)
        } else {
            0.0
        },
        gear: f64::from(gear),
        torque: 100.0 * inside / omega / REFERENCE_TORQUE,
        load,
        pedal: 100.0 * (wheel / most).clamp(0.0, 1.0).powf(0.8),
        fuel_rate: inside / EFFICIENCY / DIESEL_HEAT * 3.6e6 / 1000.0,
        boost: 230.0 * (load / 100.0).powf(1.3) * (rpm / 1300.0).min(1.0),
        coolant: warm(86.0, 240.0),
        oil: warm(98.0, 480.0),
        gearbox: warm(80.0, 900.0),
        exhaust: AMBIENT + (130.0 + 2.9 * load) * (1.0 - (-run / 40.0).exp()),
        volts: 28.0 - 0.8 * (-run / 20.0).exp(),
        distance_km: round * plan.km + km,
        revolutions: round * plan.revolutions + shift.turned(tau, km),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive() -> impl Iterator<Item = (f64, TruckState)> {
        (0..(ROUND * 30.0) as usize).map(|i| {
            let t = 2.0 + i as f64 / 10.0;
            (t, state_at(t, 2.0))
        })
    }

    #[test]
    fn the_counters_only_go_up() {
        let (mut km, mut turns) = (0.0, 0.0);
        for (t, s) in drive() {
            assert!(s.distance_km >= km && s.revolutions >= turns, "{t}");
            assert!(
                s.distance_km - km < 0.003 && s.revolutions - turns < 4.0,
                "{t}"
            );
            (km, turns) = (s.distance_km, s.revolutions);
        }
    }

    #[test]
    fn engine_speed_fits_gear_and_road_speed() {
        for (t, s) in drive() {
            assert!((590.0..1700.0).contains(&s.rpm), "{t}: {}", s.rpm);
            if s.speed >= 80.0 {
                assert_eq!(s.gear, 12.0, "{t}");
                assert!((s.rpm - locked_rpm(s.speed, 12)).abs() < 30.0, "{t}");
            }
            assert!((0.0..=100.0).contains(&s.load) && s.torque < 101.0, "{t}");
            assert!((0.0..240.0).contains(&s.boost) && s.exhaust < 460.0, "{t}");
        }
    }

    #[test]
    fn it_burns_what_a_loaded_truck_burns() {
        let (mut litres, mut km, mut most) = (0.0, 0.0, 0.0f64);
        for (_, s) in drive() {
            litres += s.fuel_rate / 36_000.0;
            km = s.distance_km;
            most = most.max(s.load);
        }
        let per_100 = 100.0 * litres / km;
        assert!((25.0..75.0).contains(&per_100), "{per_100}");
        assert!(most > 60.0, "{most}");
        // Steady on the flat it needs less than thirty.
        let steady: Vec<f64> = drive()
            .filter(|(_, s)| s.speed > 79.9)
            .map(|(_, s)| 100.0 * s.fuel_rate / s.speed)
            .collect();
        let mean = steady.iter().sum::<f64>() / steady.len() as f64;
        assert!((20.0..35.0).contains(&mean), "{mean}");
    }
}
