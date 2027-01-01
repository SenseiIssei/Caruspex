use caruspex_record::{
    BuiltInDerived, CarSettings, FuelEconomyIntegrator, FuelRateInputs, FuelRateSource,
    FuelTotalsSnapshot, PairedTotals, compute_fuel_rate, economy_km_per_l, instant_cost_per_km,
    trip_cost_per_km,
};

#[test]
fn economy_and_cost_edge_cases() {
    // Stopped while burning fuel -> 0 km/l, +inf cost/km
    assert_eq!(economy_km_per_l(0.0, 1.5), Some(0.0));
    assert_eq!(
        instant_cost_per_km(Some(0.0), Some(2.0), Some(1.5)),
        Some(f64::INFINITY)
    );
    // Moving with zero fuel -> +inf km/l, 0 cost/km
    assert_eq!(economy_km_per_l(10.0, 0.0), Some(f64::INFINITY));
    assert_eq!(
        instant_cost_per_km(Some(60.0), Some(0.0), Some(1.5)),
        Some(0.0)
    );
    // Both zero -> None
    assert_eq!(economy_km_per_l(0.0, 0.0), None);
    assert_eq!(instant_cost_per_km(Some(0.0), Some(0.0), Some(1.5)), None);
    // Missing price -> None
    assert_eq!(instant_cost_per_km(Some(60.0), Some(6.0), None), None);
    assert_eq!(trip_cost_per_km(Some(10.0), Some(0.0)), None);
    assert_eq!(trip_cost_per_km(Some(10.0), Some(50.0)), Some(0.2));
}

#[test]
fn fuel_rate_source_priority_and_engine_off_cutoff() {
    let petrol = CarSettings {
        engine_fuel: Some(1.0),
        displacement_litres: Some(2.0),
        ..CarSettings::default()
    };
    let diesel = CarSettings {
        engine_fuel: Some(2.0),
        displacement_litres: Some(2.0),
        ..CarSettings::default()
    };

    // [015E] wins over MAF, speed density, and SPN 183.
    let r = compute_fuel_rate(
        &FuelRateInputs {
            pid_015e_lph: Some(7.5),
            pid_0110_maf_gs: Some(10.0),
            spn_183_lph: Some(9.0),
            pid_010c_rpm: Some(1500.0),
            ..Default::default()
        },
        &petrol,
    )
    .unwrap();
    assert_eq!(r.source, FuelRateSource::EngineFuelRate);
    assert!(!r.rough);
    assert!((r.litres_per_hour - 7.5).abs() < 1e-9);

    // MAF on diesel is marked rough; SPN 183 does not override MAF.
    let r_diesel = compute_fuel_rate(
        &FuelRateInputs {
            pid_0110_maf_gs: Some(10.0),
            spn_183_lph: Some(9.0),
            pid_010c_rpm: Some(1500.0),
            ..Default::default()
        },
        &diesel,
    )
    .unwrap();
    assert_eq!(r_diesel.source, FuelRateSource::Maf);
    assert!(r_diesel.rough);

    // Fresh RPM < 300 means 0 fuel use.
    let r_off = compute_fuel_rate(
        &FuelRateInputs {
            pid_015e_lph: Some(2.0),
            pid_010c_rpm: Some(250.0),
            ..Default::default()
        },
        &petrol,
    )
    .unwrap();
    assert_eq!(r_off.litres_per_hour, 0.0);

    // SPN 183 used when none of [015E], [0110], speed density is present.
    let r_spn = compute_fuel_rate(
        &FuelRateInputs {
            spn_183_lph: Some(18.0),
            ..Default::default()
        },
        &diesel,
    )
    .unwrap();
    assert_eq!(r_spn.source, FuelRateSource::J1939Spn183);
    assert!((r_spn.litres_per_hour - 18.0).abs() < 1e-9);
}

/// Reads speed (km/h) and fuel rate (l/h) every second after `from` up to
/// and including `to`.
fn drive(ig: &mut FuelEconomyIntegrator, from: u32, to: u32, speed: f64, rate: f64) {
    for t in from + 1..=to {
        ig.feed_speed(speed, f64::from(t));
        ig.feed_fuel_rate(rate, f64::from(t));
    }
}

fn near(a: Option<f64>, b: f64) {
    assert!(a.is_some_and(|a| (a - b).abs() < 1e-6), "{a:?}, not {b}");
}

#[test]
fn integrator_accumulates_without_trip_skips_gaps_and_mixes_trip_price() {
    let mut ig = FuelEconomyIntegrator::new();
    // Drive at 72 km/h (0.02 km/s) and 7.2 l/h (0.002 l/s) = 10 km/l, WITHOUT starting a trip.
    ig.feed_speed(72.0, 0.0);
    ig.feed_fuel_rate(7.2, 0.0);
    drive(&mut ig, 0, 100, 72.0, 7.2);
    let s = ig.snapshot();
    near(Some(s.distance_all_time_km), 2.0);
    near(Some(s.fuel_all_time_l), 0.2);
    assert_eq!(s.distance_trip_km, 0.0);
    near(ig.economy_all_time(), 10.0);

    // A gap event adds nothing, even for a second.
    ig.on_gap_all();
    drive(&mut ig, 100, 101, 72.0, 7.2);
    near(Some(ig.snapshot().distance_all_time_km), 2.0);
    near(Some(ig.snapshot().fuel_all_time_l), 0.2);

    // Start a trip with mixed-tank price 1.50/l, burn 2 l, then mid-trip fill -> 1.60/l, burn 3 l.
    ig.start_trip();
    ig.set_price(Some(1.50), false);
    drive(&mut ig, 101, 1101, 72.0, 7.2); // +2.0 l at 1.50 = 3.00
    near(ig.trip_fuel_cost(), 3.00);
    ig.set_price(Some(1.60), true); // from_now = true preserves 3.00!
    drive(&mut ig, 1101, 2601, 72.0, 7.2); // +3.0 l at 1.60 = 4.80 -> total 7.80
    near(ig.trip_fuel_cost(), 7.80);

    // Single-input gap in fuel rate does not stop distance integral.
    ig.on_fuel_gap();
    drive(&mut ig, 2601, 2602, 72.0, 7.2);
    near(Some(ig.snapshot().distance_trip_km), 50.02);
    near(Some(ig.snapshot().fuel_trip_l), 5.0);

    // Tank capacity unset -> FuelEconomyRecentFuel is None, FuelEconomyRecent falls back to 500 km.
    assert!(ig.economy_recent_fuel(None).is_none());
    assert!(ig.economy_recent(None).is_some());
    assert!(ig.economy_recent_fuel(Some(40.0)).is_some());

    // Independent resets.
    ig.reset_since_reset();
    assert_eq!(ig.snapshot().distance_since_reset_km, 0.0);
    assert_eq!(ig.economy_since_reset(), None);
    assert!(ig.snapshot().distance_all_time_km > 50.0);
    assert!(ig.snapshot().distance_trip_km > 50.0);

    // Key range check.
    assert!(BuiltInDerived::FuelRate.key() >= caruspex_record::BUILTIN_DERIVED_KEY_BASE);
}

#[test]
fn a_pause_without_readings_counts_up_to_the_limit_of_the_trip_computer() {
    let mut ig = FuelEconomyIntegrator::new();
    drive(&mut ig, 0, 11, 72.0, 7.2);
    // Exactly the limit still counts.
    drive(&mut ig, 15, 16, 72.0, 7.2);
    near(Some(ig.snapshot().distance_all_time_km), 0.3);
    near(Some(ig.snapshot().fuel_all_time_l), 0.03);
    // An hour asleep with the connection open does not.
    drive(&mut ig, 3615, 3616, 72.0, 7.2);
    let s = ig.snapshot();
    near(Some(s.distance_all_time_km), 0.3);
    near(Some(s.fuel_all_time_l), 0.03);
    near(Some(s.counted_secs), 15.0);
    near(Some(s.skipped_secs), 3600.0);
    // The next reading opens a new interval.
    drive(&mut ig, 3616, 3617, 72.0, 7.2);
    near(Some(ig.snapshot().distance_all_time_km), 0.32);
}

#[test]
fn windows_split_at_their_edge_after_a_long_drive() {
    let mut ig = FuelEconomyIntegrator::new();
    let mut tick = 0_u32;
    let mut go = |ig: &mut FuelEconomyIntegrator, secs: u32, speed: f64| {
        for _ in 0..secs * 5 {
            let t = f64::from(tick) * 0.2;
            ig.feed_speed(speed, t);
            ig.feed_fuel_rate(6.0, t);
            tick += 1;
        }
    };
    // Two hours of town at 5 km/l, then 30 minutes of motorway at 20 km/l.
    go(&mut ig, 7200, 30.0);
    go(&mut ig, 1800, 120.0);
    let window = ig.economy_time_window().unwrap();
    assert!((window - 20.0).abs() < 0.2, "30 min: {window}");
    // 60 km at 20 km/l and 40 km at 5 km/l are 11 l.
    let window = ig.economy_recent_distance().unwrap();
    assert!((window - 100.0 / 11.0).abs() < 0.1, "100 km: {window}");

    // Twelve more hours: what is old gets coarser, but evenly. Two tanks of
    // 30 l are ten hours at 6 l/h: 9.5 h at 15 km/l and half an hour at 5.
    go(&mut ig, 1800, 30.0);
    go(&mut ig, 34_200, 90.0);
    let window = ig.economy_recent_fuel(Some(30.0)).unwrap();
    let want = (9.5 * 90.0 + 0.5 * 30.0) / 60.0;
    assert!(
        (window - want).abs() < 0.1,
        "two tanks: {window}, not {want}"
    );
}

#[test]
fn distance_without_a_fuel_rate_does_not_count_for_the_economy() {
    // 100 km/h and 8 l/h are 12.5 km/l. The second half only the speed is
    // read, as with a board that shows nothing else.
    let mut ig = FuelEconomyIntegrator::new();
    ig.start_trip();
    drive(&mut ig, 0, 1800, 100.0, 8.0);
    ig.on_fuel_gap();
    for t in 1801..=3600 {
        ig.feed_speed(100.0, f64::from(t));
    }
    assert!((ig.snapshot().distance_all_time_km - 100.0).abs() < 0.1);
    for economy in [
        ig.economy_all_time(),
        ig.economy_since_reset(),
        ig.economy_trip(),
        ig.economy_recent(None),
    ] {
        assert!(
            economy.is_some_and(|e| (e - 12.5).abs() < 0.05),
            "{economy:?}"
        );
    }
    // The other way round as well: fuel without a speed.
    let mut ig = FuelEconomyIntegrator::new();
    drive(&mut ig, 0, 1800, 100.0, 8.0);
    ig.on_speed_gap();
    for t in 1801..=3600 {
        ig.feed_fuel_rate(8.0, f64::from(t));
    }
    let all = ig.economy_all_time().unwrap();
    assert!((all - 12.5).abs() < 0.05, "{all}");
}

#[test]
fn a_saved_trip_keeps_its_cost_with_two_prices() {
    let mut ig = FuelEconomyIntegrator::new();
    ig.start_trip();
    ig.set_price(Some(2.0), false);
    ig.feed_fuel_rate(36.0, 0.0);
    let burn = |ig: &mut FuelEconomyIntegrator, from: u32, to: u32| {
        for t in from + 1..=to {
            ig.feed_fuel_rate(36.0, f64::from(t));
        }
    };
    burn(&mut ig, 0, 1000); // 10 l
    ig.set_price(Some(1.0), true);
    burn(&mut ig, 1000, 2000); // 10 l more
    near(ig.trip_fuel_cost(), 30.0);
    let mut again = FuelEconomyIntegrator::new();
    again.restore(ig.snapshot()).unwrap();
    near(again.trip_fuel_cost(), 30.0);
}

#[test]
fn the_expected_economy_starts_at_the_long_term_average() {
    // Saved: 1000 km with 80 l, 12.5 km/l.
    let saved = PairedTotals {
        distance_km: 1000.0,
        fuel_l: 80.0,
    };
    let mut ig = FuelEconomyIntegrator::new();
    ig.restore(FuelTotalsSnapshot {
        paired_all_time: saved,
        ..FuelTotalsSnapshot::default()
    })
    .unwrap();
    near(ig.economy_expected(Some(50.0), None), 12.5);
    // A minute idling, then ten seconds at 20 km/h and 6 l/h.
    drive(&mut ig, 0, 60, 0.0, 1.0);
    drive(&mut ig, 60, 70, 20.0, 6.0);
    assert!(ig.economy_recent(Some(50.0)).unwrap() < 3.0);
    let expected = ig.economy_expected(Some(50.0), None).unwrap();
    assert!((11.5..12.5).contains(&expected), "{expected}");
    // After 50 km it is the recent economy alone.
    drive(&mut ig, 70, 70 + 3600, 60.0, 6.0);
    assert_eq!(
        ig.economy_expected(Some(50.0), None),
        ig.economy_recent(Some(50.0))
    );

    // A new car: the fuel log, or nothing before the first five kilometres.
    let mut new = FuelEconomyIntegrator::new();
    near(new.economy_expected(None, Some(8.0)), 12.5);
    drive(&mut new, 0, 120, 60.0, 6.0);
    assert_eq!(new.economy_expected(None, None), None);
    drive(&mut new, 120, 400, 60.0, 6.0);
    near(new.economy_expected(None, None), 10.0);
}
