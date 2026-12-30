use caruspex_record::{
    BuiltInDerived, compute_distance_to_empty, compute_fuel_remaining, normalize_distance_km,
    normalize_fuel_remaining_litres,
};

#[test]
fn fuel_remaining_validates_percent_without_clamping_and_requires_tank_capacity() {
    // Valid readings
    assert_eq!(compute_fuel_remaining(Some(50.0), Some(125.0)), Some(62.5));
    assert_eq!(compute_fuel_remaining(Some(0.0), Some(125.0)), Some(0.0));
    assert_eq!(
        compute_fuel_remaining(Some(100.0), Some(125.0)),
        Some(125.0)
    );

    // Out-of-range [012F] is never clamped
    assert_eq!(compute_fuel_remaining(Some(-0.1), Some(125.0)), None);
    assert_eq!(compute_fuel_remaining(Some(100.1), Some(125.0)), None);
    assert_eq!(compute_fuel_remaining(Some(f64::NAN), Some(125.0)), None);

    // Unset or non-positive tank capacity -> None
    assert_eq!(compute_fuel_remaining(Some(50.0), None), None);
    assert_eq!(compute_fuel_remaining(Some(50.0), Some(0.0)), None);
    assert_eq!(compute_fuel_remaining(Some(50.0), Some(-10.0)), None);
}

#[test]
fn distance_to_empty_handles_empty_tank_coasting_and_missing_inputs() {
    // Normal: 40 l * 10 km/l = 400 km
    assert_eq!(
        compute_distance_to_empty(Some(40.0), Some(10.0)),
        Some(400.0)
    );

    // Empty tank + valid economy (including +inf coasting) -> 0 km
    assert_eq!(compute_distance_to_empty(Some(0.0), Some(10.0)), Some(0.0));
    assert_eq!(
        compute_distance_to_empty(Some(0.0), Some(f64::INFINITY)),
        Some(0.0)
    );

    // Positive fuel + infinite economy (coasting) -> None (never infinite DTE)
    assert_eq!(
        compute_distance_to_empty(Some(40.0), Some(f64::INFINITY)),
        None
    );

    // Positive fuel + zero/negative/missing economy -> None
    assert_eq!(compute_distance_to_empty(Some(40.0), Some(0.0)), None);
    assert_eq!(compute_distance_to_empty(Some(40.0), Some(-5.0)), None);
    assert_eq!(compute_distance_to_empty(Some(40.0), None), None);
    assert_eq!(compute_distance_to_empty(None, Some(10.0)), None);

    // Built-in derived keys are distinct and in BUILTIN_DERIVED_KEY_BASE range
    assert_ne!(
        BuiltInDerived::FuelRemaining.key(),
        BuiltInDerived::DistanceToEmpty.key()
    );
    assert!(BuiltInDerived::FuelRemaining.key() >= caruspex_record::BUILTIN_DERIVED_KEY_BASE);
    assert!(BuiltInDerived::DistanceToEmpty.key() >= caruspex_record::BUILTIN_DERIVED_KEY_BASE);
}

#[test]
fn manufacturer_unit_conversions_for_fuel_remaining_and_distance() {
    assert!((normalize_fuel_remaining_litres(10.0, "l").unwrap() - 10.0).abs() < 1e-9);
    assert!((normalize_fuel_remaining_litres(10.0, "gal").unwrap() - 37.85411784).abs() < 1e-6);
    assert!((normalize_fuel_remaining_litres(10.0, "imp gal").unwrap() - 45.4609).abs() < 1e-6);
    assert_eq!(normalize_fuel_remaining_litres(-1.0, "l"), None);
    assert_eq!(normalize_fuel_remaining_litres(10.0, "%"), None);

    assert!((normalize_distance_km(100.0, "km").unwrap() - 100.0).abs() < 1e-9);
    assert!((normalize_distance_km(100.0, "mi").unwrap() - 160.9344).abs() < 1e-6);
    assert_eq!(normalize_distance_km(-5.0, "km"), None);
    assert_eq!(normalize_distance_km(100.0, "ft"), None);
}
