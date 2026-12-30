use caruspex_record::{
    BuiltInDerived, CarSettings, FuelEconomyIntegrator, FuelRateInputs, FuelRateSource,
    compute_fuel_rate, economy_km_per_l, instant_cost_per_km, trip_cost_per_km,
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

#[test]
fn integrator_accumulates_without_trip_skips_gaps_and_mixes_trip_price() {
    let mut ig = FuelEconomyIntegrator::new();
    // Drive at 72 km/h (0.02 km/s) and 7.2 l/h (0.002 l/s) = 10 km/l, WITHOUT starting a trip.
    ig.feed_speed(72.0, 0.0);
    ig.feed_fuel_rate(7.2, 0.0);
    ig.feed_speed(72.0, 100.0);
    ig.feed_fuel_rate(7.2, 100.0);
    let s = ig.snapshot();
    assert!((s.distance_all_time_km - 2.0).abs() < 1e-6);
    assert!((s.fuel_all_time_l - 0.2).abs() < 1e-6);
    assert_eq!(s.distance_trip_km, 0.0);
    assert!((ig.economy_all_time().unwrap() - 10.0).abs() < 1e-6);

    // Explicit demo-clock jump (gap event): 3600s later adds nothing!
    ig.on_demo_jump();
    ig.feed_speed(72.0, 3700.0);
    ig.feed_fuel_rate(7.2, 3700.0);
    assert!((ig.snapshot().distance_all_time_km - 2.0).abs() < 1e-6);
    assert!((ig.snapshot().fuel_all_time_l - 0.2).abs() < 1e-6);

    // Start a trip with mixed-tank price 1.50/l, burn 2 l over 1000s, then mid-trip fill -> 1.60/l, burn 3 l.
    ig.start_trip();
    ig.set_price(Some(1.50), false);
    ig.feed_speed(72.0, 4700.0);
    ig.feed_fuel_rate(7.2, 4700.0); // +2.0 l at 1.50 = 3.00
    assert!((ig.trip_fuel_cost().unwrap() - 3.00).abs() < 1e-6);
    ig.set_price(Some(1.60), true); // from_now = true preserves 3.00!
    ig.feed_speed(72.0, 6200.0);
    ig.feed_fuel_rate(7.2, 6200.0); // +3.0 l at 1.60 = 4.80 -> total 7.80
    assert!((ig.trip_fuel_cost().unwrap() - 7.80).abs() < 1e-6);

    // Single-input gap in fuel rate does not stop distance integral.
    ig.on_fuel_gap();
    ig.feed_speed(72.0, 6300.0); // +2.0 km
    ig.feed_fuel_rate(7.2, 6300.0); // opens new fuel interval, adds 0 l
    assert!((ig.snapshot().distance_trip_km - 52.0).abs() < 1e-6);
    assert!((ig.snapshot().fuel_trip_l - 5.0).abs() < 1e-6);

    // Tank capacity unset -> FuelEconomyRecentFuel is None, FuelEconomyRecent falls back to 500 km.
    assert!(ig.economy_recent_fuel(None).is_none());
    assert!(ig.economy_recent(None).is_some());
    assert!(ig.economy_recent_fuel(Some(40.0)).is_some());

    // Independent resets.
    ig.reset_since_reset();
    assert_eq!(ig.snapshot().distance_since_reset_km, 0.0);
    assert!(ig.snapshot().distance_all_time_km > 50.0);
    assert!(ig.snapshot().distance_trip_km > 50.0);

    // Key range check.
    assert!(BuiltInDerived::FuelRate.key() >= caruspex_record::BUILTIN_DERIVED_KEY_BASE);
}
