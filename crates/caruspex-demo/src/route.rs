//! The road the demo car drives: one round of about 17 km that starts cold
//! in a side street, goes through town, over a country road, onto the
//! motorway, into a traffic jam and home again, where the engine is switched
//! off for a while. Then the next round begins with the warm engine.
//!
//! Speed, distance and height are plain functions of the time in the round.
//! The gear follows from a shift plan that is worked out once, with the
//! hysteresis a real gearbox has.

use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Ignition on, engine off.
    Off,
    Crank,
    Idle,
    Accelerate,
    Cruise,
    Brake,
}

use Phase::{Accelerate, Brake, Crank, Cruise, Idle, Off};

/// Seconds, speed at the end in km/h, what happens.
type Leg = (f64, f64, Phase);

const LEGS: [Leg; 53] = [
    // side street, then the first traffic light
    (8.0, 30.0, Accelerate),
    (22.0, 30.0, Cruise),
    (6.0, 50.0, Accelerate),
    (35.0, 50.0, Cruise),
    (9.0, 0.0, Brake),
    (18.0, 0.0, Idle),
    // town
    (13.0, 50.0, Accelerate),
    (40.0, 50.0, Cruise),
    (6.0, 22.0, Brake),
    (9.0, 50.0, Accelerate),
    (25.0, 50.0, Cruise),
    (9.0, 0.0, Brake),
    (24.0, 0.0, Idle),
    (13.0, 50.0, Accelerate),
    (20.0, 50.0, Cruise),
    // country road
    (18.0, 80.0, Accelerate),
    (45.0, 80.0, Cruise),
    (16.0, 100.0, Accelerate),
    (60.0, 100.0, Cruise),
    (8.0, 70.0, Brake),
    (20.0, 70.0, Cruise),
    (19.0, 100.0, Accelerate),
    (40.0, 100.0, Cruise),
    (9.0, 60.0, Brake),
    // motorway
    (32.0, 120.0, Accelerate),
    (70.0, 120.0, Cruise),
    (16.0, 130.0, Accelerate),
    (50.0, 130.0, Cruise),
    // traffic jam
    (20.0, 25.0, Brake),
    (12.0, 25.0, Cruise),
    (6.0, 0.0, Brake),
    (14.0, 0.0, Idle),
    (6.0, 15.0, Accelerate),
    (8.0, 15.0, Cruise),
    (5.0, 0.0, Brake),
    (11.0, 0.0, Idle),
    (8.0, 30.0, Accelerate),
    (9.0, 30.0, Cruise),
    (8.0, 0.0, Brake),
    (16.0, 0.0, Idle),
    // the jam clears, off the motorway and home
    (36.0, 100.0, Accelerate),
    (40.0, 100.0, Cruise),
    (14.0, 50.0, Brake),
    (30.0, 50.0, Cruise),
    (9.0, 0.0, Brake),
    (20.0, 0.0, Idle),
    (13.0, 50.0, Accelerate),
    (30.0, 50.0, Cruise),
    (10.0, 0.0, Brake),
    (8.0, 0.0, Idle),
    // parked, started again
    (PARKED_SECONDS, 0.0, Off),
    (1.0, 0.0, Crank),
    (14.0, 0.0, Idle),
];

/// How long the car stands with the engine off.
pub(crate) const PARKED_SECONDS: f64 = 45.0;
/// Idling after the first start, before the first round.
pub(crate) const FIRST_IDLE: f64 = 45.0;

// Six-speed automatic.
const RATIOS: [f64; 6] = [4.20, 2.50, 1.65, 1.25, 1.00, 0.82];
const FINAL_DRIVE: f64 = 3.2;
const TYRE_CIRCUMFERENCE: f64 = 1.94; // metres
const SHIFT_SECONDS: f64 = 0.6;

// The car on the road.
const MASS: f64 = 1250.0; // kg
const ROLLING: f64 = 0.011;
const DRAG_AREA: f64 = 0.66; // cw times frontal area, m2
const AIR_DENSITY: f64 = 1.22; // kg/m3
const GRAVITY: f64 = 9.81;
const DRIVELINE: f64 = 0.92;

/// Where the car is and how it moves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Point {
    pub phase: Phase,
    /// Seconds into the round.
    pub tau: f64,
    /// Rounds finished before this one.
    pub round: f64,
    /// Seconds since the engine last started; it stands still while parked.
    pub run_time: f64,
    /// Seconds since the engine was switched off, 0 while it runs.
    pub parked: f64,
    pub speed: f64,        // km/h
    pub acceleration: f64, // m/s2
    pub distance_km: f64,
    pub height: f64, // metres above the start
    pub gear: i32,
    pub gear_ratio: f64,
    pub shift_rpm_ratio: f64,
}

struct LegStart {
    tau: f64,
    km: f64,
    speed: f64,
}

pub(crate) struct Route {
    starts: [LegStart; LEGS.len()],
    pub seconds: f64,
    pub km: f64,
    /// Second of the round and the gear engaged there.
    shifts: Vec<(f32, u8)>,
}

/// Speed (km/h), acceleration (m/s2) and distance (km) `s` seconds into a leg.
/// Every leg begins and ends without acceleration, so the force on the wheels
/// never jumps.
fn within(start_speed: f64, leg: &Leg, s: f64) -> (f64, f64, f64) {
    let (seconds, end_speed, phase) = *leg;
    if phase == Cruise {
        // Nobody holds the speed exactly: two slow waves on top of it.
        let w1 = TAU * (seconds / 24.0).round().max(1.0) / seconds;
        let w2 = TAU * (seconds / 10.0).round().max(2.0) / seconds;
        let (a1, a2) = (0.7, 0.5);
        return (
            end_speed + a1 * (1.0 - (w1 * s).cos()) - a2 * (1.0 - (w2 * s).cos()),
            (a1 * w1 * (w1 * s).sin() - a2 * w2 * (w2 * s).sin()) / 3.6,
            (end_speed * s + a1 * (s - (w1 * s).sin() / w1) - a2 * (s - (w2 * s).sin() / w2))
                / 3600.0,
        );
    }
    let change = end_speed - start_speed;
    let w = PI / seconds;
    (
        (start_speed + change * (1.0 - (w * s).cos()) / 2.0).max(0.0),
        change * w * (w * s).sin() / 2.0 / 3.6,
        (start_speed * s + change * (s / 2.0 - (w * s).sin() / (2.0 * w))) / 3600.0,
    )
}

/// Engine speed without slip.
pub(crate) fn rpm_at(kmh: f64, ratio: f64) -> f64 {
    kmh / 3.6 / TYRE_CIRCUMFERENCE * 60.0 * ratio * FINAL_DRIVE
}

/// The torque the engine can give, in Nm.
pub(crate) fn full_torque(rpm: f64) -> f64 {
    let x = (rpm - 3800.0) / 5200.0;
    (132.0 * (1.0 - x * x)).max(20.0)
}

fn full_power(rpm: f64) -> f64 {
    full_torque(rpm) * rpm * PI / 30.0
}

impl Route {
    pub(crate) fn get() -> &'static Route {
        static ROUTE: OnceLock<Route> = OnceLock::new();
        ROUTE.get_or_init(Route::new)
    }

    fn new() -> Route {
        let (mut tau, mut km, mut speed) = (0.0, 0.0, 0.0);
        let starts = std::array::from_fn(|i| {
            let start = LegStart { tau, km, speed };
            let leg = &LEGS[i];
            km += within(speed, leg, leg.0).2;
            tau += leg.0;
            speed = leg.1;
            start
        });
        let mut route = Route {
            starts,
            seconds: tau,
            km,
            shifts: Vec::new(),
        };
        route.shifts = route.plan_shifts();
        route.shifts.shrink_to_fit();
        route
    }

    /// Drives the round once in steps of a tenth of a second and notes when
    /// the gearbox shifts: up as soon as the next gear pulls the car easily,
    /// down when the engine turns too slowly or has no reserve left.
    fn plan_shifts(&self) -> Vec<(f32, u8)> {
        let mut plan = Vec::with_capacity(96);
        let mut gear = 1usize;
        let mut last = -9.0;
        for i in 0..(self.seconds * 10.0) as usize {
            let tau = i as f64 / 10.0;
            let (leg, speed, acceleration, km) = self.drive(tau);
            let power = self.wheel_power(speed, acceleration, km).max(0.0) / DRIVELINE;
            let rpm = |g: usize| rpm_at(speed, RATIOS[g - 1]);
            let share = |g: usize| power / full_power(rpm(g).max(900.0));
            let mut next = gear;
            if speed < 2.0 {
                next = 1;
            } else if tau - last > 1.2 {
                if LEGS[leg].2 == Brake {
                    if gear > 1 && rpm(gear) < 1130.0 {
                        next = gear - 1;
                    }
                } else if gear < 6
                    && rpm(gear + 1) > 1330.0
                    && (share(gear + 1) < 0.78 || rpm(gear) > 4300.0)
                {
                    next = gear + 1;
                } else if gear > 1 && (rpm(gear) < 1130.0 || share(gear) > 0.92) {
                    next = gear - 1;
                    if next > 1 && share(next) > 0.88 && rpm(next - 1) < 3900.0 {
                        next -= 1;
                    }
                }
            }
            if next != gear {
                plan.push((tau as f32, next as u8));
                gear = next;
                last = tau;
            }
        }
        plan
    }

    /// Leg, speed, acceleration and distance at a second of the round.
    fn drive(&self, tau: f64) -> (usize, f64, f64, f64) {
        let leg = self
            .starts
            .partition_point(|s| s.tau <= tau)
            .saturating_sub(1);
        let start = &self.starts[leg];
        let (speed, acceleration, km) = within(start.speed, &LEGS[leg], tau - start.tau);
        (leg, speed, acceleration, start.km + km)
    }

    /// The road climbs 78 metres on the way out and comes back down.
    fn height(&self, km: f64) -> f64 {
        let x = TAU * km / self.km;
        35.0 * (1.0 - x.cos()) + 4.0 * (1.0 - (5.0 * x).cos())
    }

    fn grade(&self, km: f64) -> f64 {
        let w = TAU / (self.km * 1000.0);
        let x = TAU * km / self.km;
        w * (35.0 * x.sin() + 20.0 * (5.0 * x).sin())
    }

    /// Power at the wheels in watts: inertia, rolling, climbing and air.
    fn wheel_power(&self, speed: f64, acceleration: f64, km: f64) -> f64 {
        let v = speed / 3.6;
        let rolling = MASS * GRAVITY * (ROLLING * (v / 5.0).min(1.0) + self.grade(km));
        (MASS * acceleration + rolling + 0.5 * AIR_DENSITY * DRAG_AREA * v * v) * v
    }

    /// Power the gearbox takes from the engine in watts, negative when the
    /// car pushes the engine.
    pub(crate) fn engine_power(&self, p: &Point) -> f64 {
        let km = p.distance_km - p.round * self.km;
        let wheel = self.wheel_power(p.speed, p.acceleration, km);
        if wheel > 0.0 {
            wheel / DRIVELINE
        } else {
            wheel * DRIVELINE
        }
    }

    /// The gear at a second of the round, its ratio, and the ratio the engine
    /// speed follows while the clutches change over.
    fn gear(&self, tau: f64) -> (i32, f64, f64) {
        let next = self.shifts.partition_point(|s| f64::from(s.0) <= tau);
        let Some(&(at, gear)) = next.checked_sub(1).and_then(|i| self.shifts.get(i)) else {
            return (1, RATIOS[0], RATIOS[0]);
        };
        let before = match next.checked_sub(2) {
            Some(i) => self.shifts[i].1,
            None => 1,
        };
        let ratio = RATIOS[usize::from(gear) - 1];
        let old = RATIOS[usize::from(before) - 1];
        let x = ((tau - f64::from(at)) / SHIFT_SECONDS).clamp(0.0, 1.0);
        let engaged = old + (ratio - old) * x * x * (3.0 - 2.0 * x);
        (i32::from(gear), ratio, engaged)
    }

    /// The car `elapsed` seconds after the engine first ran on its own.
    pub(crate) fn at(&self, elapsed: f64) -> Point {
        let driving = elapsed - FIRST_IDLE;
        if driving <= 0.0 {
            return Point {
                phase: Idle,
                tau: 0.0,
                round: 0.0,
                run_time: elapsed,
                parked: 0.0,
                speed: 0.0,
                acceleration: 0.0,
                distance_km: 0.0,
                height: 0.0,
                gear: 1,
                gear_ratio: RATIOS[0],
                shift_rpm_ratio: RATIOS[0],
            };
        }
        let round = (driving / self.seconds).floor();
        let tau = (driving - round * self.seconds).clamp(0.0, self.seconds);
        let (leg, speed, acceleration, km) = self.drive(tau);
        let last = LEGS.len() - 1;
        let parked_at = self.starts[last - 2].tau;
        let restarted_at = self.starts[last].tau;
        // The idling between the last start and the beginning of the round.
        let idled = if round > 0.0 {
            self.seconds - restarted_at
        } else {
            FIRST_IDLE
        };
        let (run_time, parked) = if leg == last {
            (tau - restarted_at, 0.0)
        } else if tau >= parked_at {
            (idled + parked_at, tau - parked_at)
        } else {
            (idled + tau, 0.0)
        };
        let (gear, gear_ratio, shift_rpm_ratio) = self.gear(tau);
        Point {
            phase: LEGS[leg].2,
            tau,
            round,
            run_time,
            parked,
            speed,
            acceleration,
            distance_km: round * self.km + km,
            height: self.height(km),
            gear,
            gear_ratio,
            shift_rpm_ratio,
        }
    }

    /// Engine starts up to this moment, the first one included.
    pub(crate) fn starts(&self, p: &Point) -> f64 {
        let last = LEGS.len() - 1;
        1.0 + p.round + f64::from(u8::from(p.tau >= self.starts[last].tau))
    }

    /// The second of the round at which the engine is switched off.
    pub(crate) fn parked_from(&self) -> f64 {
        self.starts[LEGS.len() - 3].tau
    }
}
