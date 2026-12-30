//! The values of the car have to agree with each other at every moment.

use super::*;
use crate::route::{Phase, Route};

const START: f64 = 4.0;
const FAULTS: Condition = Condition(1 | 2 | 4);

/// Every condition the packs use, one after the other.
fn conditions() -> Vec<Condition> {
    let mut all = vec![Condition::default(), FAULTS];
    all.extend(Condition::NAMES.map(|(_, c)| c));
    all
}

/// Two rounds in steps of `step` seconds.
fn drive(condition: Condition, step: f64) -> impl Iterator<Item = (f64, Sample)> {
    let end = 5.0 + FIRST_IDLE + 2.0 * Route::get().seconds;
    (0..(end / step) as usize).map(move |i| {
        let t = i as f64 * step;
        (t, simulate(t, START, condition))
    })
}

#[test]
fn engine_speed_fits_gear_and_road_speed() {
    let mut last_shift = 0.0;
    let mut gear = 1;
    for (t, s) in drive(Condition::default(), 0.25) {
        if s.gear != gear {
            gear = s.gear;
            last_shift = t;
        }
        // Below 25 km/h the converter slips, and a shift takes a moment.
        if s.engine_on && s.speed > 40.0 && t - last_shift > 1.0 {
            let locked = rpm_at(s.speed, s.gear_ratio);
            assert!((s.rpm - locked).abs() < 40.0, "{t}: {} {locked}", s.rpm);
        }
        assert!((0..=6).contains(&s.gear));
    }
}

#[test]
fn fuel_follows_air_and_trims() {
    for condition in conditions() {
        for (t, s) in drive(condition, 0.5) {
            if !s.engine_on || s.fuel_status == 0x04 {
                assert_eq!(s.fuel_mass, 0.0, "{t}");
                continue;
            }
            let trims = 1.0 + (s.stft + s.ltft) / 100.0;
            let fuel = s.maf * trims / (14.7 * s.lambda);
            assert!((s.fuel_mass - fuel).abs() < 1e-9, "{t}");
            assert!((s.fuel_rate - s.fuel_mass * 3600.0 / 745.0).abs() < 1e-9);
            assert!(s.maf > 0.8 && s.maf < 60.0, "{t}: {}", s.maf);
        }
    }
}

#[test]
fn the_fuel_rate_adds_up_to_the_fuel_used() {
    for condition in [Condition::default(), FAULTS] {
        let mut litres = 0.0;
        let mut last = Sample::default();
        for (_, s) in drive(condition, 0.1) {
            litres += s.fuel_rate / 36_000.0;
            last = s;
        }
        let off = (litres - last.litres_used).abs() / last.litres_used;
        assert!(off < 0.03, "{litres} {}", last.litres_used);
        // Six to seven and a half litres for 100 km, cold start included.
        let per_100 = 100.0 * last.litres_used / last.distance_km;
        assert!((6.0..7.5).contains(&per_100), "{per_100}");
    }
}

#[test]
fn everything_stays_in_a_range_a_real_car_has() {
    for condition in conditions() {
        for (t, s) in drive(condition, 0.5) {
            let within = |name: &str, v: f64, low: f64, high: f64| {
                assert!(v >= low && v <= high, "{name} is {v} at {t} s");
            };
            within("speed", s.speed, 0.0, 133.0);
            within("rpm", s.rpm, 0.0, 5000.0);
            within("load", s.load, 0.0, 100.0);
            within("absolute load", s.load_abs, 0.0, 105.0);
            within("pedal", s.pedal_rel, 0.0, 100.0);
            within("throttle", s.throttle_abs, 14.0, 97.0);
            within("manifold pressure", s.map, 14.0, s.baro);
            within("barometer", s.baro, 97.5, 99.0);
            within("coolant", s.coolant, 11.0, 100.0);
            within("oil", s.oil, 11.0, 122.0);
            within("intake air", s.iat, 11.0, 45.0);
            within("catalyst", s.cat_temp, 11.0, 950.0);
            within("ignition", s.timing, -12.0, 45.0);
            within("short trim", s.stft, -25.0, 25.0);
            within("long trim", s.ltft, -25.0, 25.0);
            within("voltage", s.battery, 7.0, 14.9);
            within("fuel level", s.fuel_level, 10.0, 100.0);
            within("torque", s.torque_actual, 0.0, 101.0);
            within("purge", s.purge, 0.0, 100.0);
            within("height", s.height, -0.1, 80.0);
        }
    }
}

#[test]
fn nothing_jumps() {
    // The most a value may change in a tenth of a second.
    type Limit = (&'static str, f64, fn(&Sample) -> f64);
    let limits: [Limit; 9] = [
        ("speed", 1.0, |s| s.speed),
        ("rpm", 480.0, |s| s.rpm),
        ("coolant", 0.1, |s| s.coolant),
        ("oil", 0.1, |s| s.oil),
        ("catalyst", 8.0, |s| s.cat_temp),
        ("intake air", 0.2, |s| s.iat),
        ("long trim", 1.0, |s| s.ltft),
        ("odometer", 0.004, |s| s.odometer),
        ("barometer", 0.05, |s| s.baro),
    ];
    for condition in conditions() {
        let mut before: Option<Sample> = None;
        for (t, s) in drive(condition, 0.1) {
            if let Some(b) = &before {
                for (name, limit, value) in &limits {
                    let change = (value(&s) - value(b)).abs();
                    assert!(change <= *limit, "{name} jumps by {change} at {t} s");
                }
            }
            before = Some(s);
        }
    }
}

#[test]
fn the_engine_warms_up_like_a_real_one() {
    let reaches = |condition: Condition, value: fn(&Sample) -> f64, target: f64| {
        drive(condition, 1.0)
            .find(|(_, s)| value(s) >= target)
            .map(|(t, _)| t / 60.0)
    };
    let healthy = Condition::default();
    // Coolant after five to nine minutes, oil after ten to sixteen, the
    // catalyst burns after one to six.
    let coolant = reaches(healthy, |s| s.coolant, 85.0).expect("warm");
    assert!((5.0..9.0).contains(&coolant), "{coolant}");
    let oil = reaches(healthy, |s| s.oil, 90.0).expect("warm");
    assert!((8.0..16.0).contains(&oil), "{oil}");
    let catalyst = reaches(healthy, |s| s.cat_temp, 300.0).expect("hot");
    assert!((0.5..6.0).contains(&catalyst), "{catalyst}");
    let warm = warm_up_run_time(healthy);
    let s = simulate(START + CRANK_SECONDS + warm, START, healthy);
    assert!((s.coolant - 70.0).abs() < 0.2, "{}", s.coolant);
    // Cold, the engine idles faster.
    let cold_idle = simulate(START + 30.0, START, healthy).rpm;
    assert!((1000.0..1200.0).contains(&cold_idle), "{cold_idle}");
}

#[test]
fn a_stuck_thermostat_keeps_the_engine_cool() {
    let stuck = Condition::STUCK_THERMOSTAT;
    let warmest = drive(stuck, 5.0)
        .map(|(_, s)| s.coolant)
        .fold(0.0, f64::max);
    assert!((50.0..84.0).contains(&warmest), "{warmest}");
    // Water flows through the radiator from the first minute on.
    let t = START + 200.0;
    let open = simulate(t, START, stuck);
    let closed = simulate(t, START, Condition::default());
    assert!(open.radiator - AMBIENT > 2.0 * (closed.radiator - AMBIENT));
    assert!(open.coolant < closed.coolant);
}

/// The mean of a value over all moments that `pick` chooses.
fn mean(condition: Condition, pick: fn(&Sample) -> bool, value: fn(&Sample) -> f64) -> f64 {
    let (mut sum, mut n) = (0.0, 0.0);
    for (_, s) in drive(condition, 0.5).filter(|(_, s)| pick(s)) {
        sum += value(&s);
        n += 1.0;
    }
    assert!(n > 20.0);
    sum / n
}

#[test]
fn a_vacuum_leak_shows_at_idle_and_hardly_on_the_motorway() {
    let idle = |s: &Sample| s.fuel_status == 0x02 && s.speed < 1.0 && s.coolant > 80.0;
    let fast = |s: &Sample| s.fuel_status == 0x02 && s.speed > 110.0;
    let trims = |s: &Sample| s.stft + s.ltft;
    let leak = Condition::VACUUM_LEAK;
    assert!(mean(leak, idle, trims) > 18.0);
    assert!(mean(leak, fast, trims) < 6.0);
    assert!(mean(Condition::default(), idle, trims).abs() < 4.0);
    assert!(mean(Condition::default(), fast, trims).abs() < 4.0);
    // The meter sees less air than the engine burns.
    assert!(mean(leak, idle, |s| s.maf) < 0.9 * mean(Condition::default(), idle, |s| s.maf));
}

#[test]
fn a_worn_catalyst_lets_the_rear_sensor_swing() {
    let hot = |s: &Sample| s.fuel_status == 0x02 && s.cat_temp > 450.0;
    let away = |s: &Sample| (s.o2down - 0.55).abs();
    let swing = |c: Condition| {
        let (mut low, mut high) = (1.0f64, 0.0f64);
        for (_, s) in drive(c, 0.13).filter(|(_, s)| hot(s)) {
            low = low.min(s.o2down);
            high = high.max(s.o2down);
        }
        high - low
    };
    assert!(swing(Condition::WORN_CATALYST) > 0.4);
    assert!(swing(Condition::default()) < 0.1);
    assert!(mean(Condition::default(), hot, away) > 0.05);
}

#[test]
fn a_weak_battery_drops_low_while_cranking() {
    let lowest = |c: Condition| {
        (0..100)
            .map(|i| simulate(START + f64::from(i) / 100.0, START, c).battery)
            .fold(20.0, f64::min)
    };
    assert!(lowest(Condition::default()) > 9.6);
    assert!(lowest(Condition::WEAK_BATTERY) < 8.5);
    let charging = |c: Condition| simulate(START + 300.0, START, c).battery;
    assert!((13.7..14.7).contains(&charging(Condition::default())));
    assert!((13.7..14.7).contains(&charging(Condition::WEAK_BATTERY)));
}

#[test]
fn a_misfire_shakes_the_idle() {
    let idle = |c: Condition| {
        drive(c, 0.25)
            .filter(|(_, s)| s.engine_on && s.speed == 0.0 && s.coolant > 80.0 && s.run_time > 8.0)
            .map(|(_, s)| s.rpm)
            .fold((9999.0f64, 0.0f64), |(l, h), r| (l.min(r), h.max(r)))
    };
    let (low, high) = idle(Condition::default());
    assert!(high - low < 30.0, "{low} {high}");
    let (low, high) = idle(Condition::MISFIRE);
    assert!(high - low > 50.0, "{low} {high}");
}

#[test]
fn the_overrun_cuts_the_fuel() {
    let cut: Vec<Sample> = drive(Condition::default(), 0.5)
        .map(|(_, s)| s)
        .filter(|s| s.fuel_status == 0x04)
        .collect();
    assert!(cut.len() > 40);
    for s in &cut {
        assert!(s.rpm > 1150.0 && s.speed > 10.0 && s.pedal_rel == 0.0);
        assert!(s.o2up < 0.1 && s.torque_actual == 0.0);
    }
}

#[test]
fn the_engine_is_switched_off_and_started_again() {
    let route = Route::get();
    let first = START + CRANK_SECONDS;
    let parked = first + FIRST_IDLE + route.parked_from();
    let healthy = Condition::default();
    let off = simulate(parked + 20.0, START, healthy);
    assert_eq!(
        (off.phase, off.engine_on, off.rpm),
        (Phase::Off, false, 0.0)
    );
    assert!((12.4..13.2).contains(&off.battery));
    assert!(off.coolant > 80.0);
    assert_eq!(off.starts, 1.0);
    let again = simulate(parked + 50.0, START, healthy);
    assert!(again.engine_on && again.run_time < 10.0 && again.starts == 2.0);
    // The time since the first start goes on without a break.
    assert!((again.elapsed - off.elapsed - 30.0).abs() < 1e-9);
}

#[test]
fn the_same_moment_always_gives_the_same_values() {
    for t in [0.0, 4.5, 77.7, 1234.5, 2500.0, 98_765.4] {
        let first = format!("{:?}", simulate(t, START, FAULTS));
        simulate(t + 1.0, START, FAULTS);
        simulate(t, START, Condition::default());
        assert_eq!(first, format!("{:?}", simulate(t, START, FAULTS)));
    }
}

#[test]
fn a_long_drive_goes_on_without_a_break() {
    let route = Route::get();
    let first = START + CRANK_SECONDS + FIRST_IDLE;
    let mut filled = 0;
    let mut level = FUEL_START;
    for round in 1..60 {
        let t = first + f64::from(round) * route.seconds;
        let before = simulate(t - 0.05, START, FAULTS);
        let after = simulate(t + 0.05, START, FAULTS);
        assert!((after.coolant - before.coolant).abs() < 0.3, "{round}");
        assert!((after.oil - before.oil).abs() < 0.6, "{round}");
        assert!((after.litres_used - before.litres_used).abs() < 1e-3);
        assert!((after.odometer - before.odometer).abs() < 0.01);
        assert!((after.fuel_level - before.fuel_level).abs() < 0.1);
        assert!(after.fuel_level > 10.0, "{round}: {}", after.fuel_level);
        if after.fuel_level > level + 5.0 {
            filled += 1;
        }
        level = after.fuel_level;
    }
    assert!((1..=3).contains(&filled), "{filled}");
}

#[test]
fn the_kept_values_stay_small() {
    let track = Track::get(false);
    assert!(track.kept.len() * std::mem::size_of::<[f32; 6]>() < 4096);
    assert!(std::mem::size_of::<Sample>() < 512);
}
