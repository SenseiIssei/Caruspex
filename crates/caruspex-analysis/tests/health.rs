#![allow(clippy::field_reassign_with_default)]
//! Health check rules with concrete numbers: each test builds the input a car
//! would deliver and checks the finding that comes out.
//!
//! The test "Phrases format numbers per language" lives with the code it
//! tests, in `common.rs`.

use std::sync::Arc;

use caruspex_analysis::common::FuelType;
use caruspex_analysis::common::{Level, TrafficLight};
use caruspex_analysis::health_check::{HealthInput, HealthReport, run_health_check};
use caruspex_analysis::inputs::{Fault, MonitorResult};
use caruspex_analysis::readiness::decode_readiness;

fn is_skipped(r: &HealthReport, id: &str) -> bool {
    r.not_checked.iter().any(|s| s.id == id)
}

/// Steps `t` from `from` to `to` inclusive, like the C++ `for (t = from; t <= to; t += step)`.
fn times(from: f64, to: f64, step: f64) -> Vec<f64> {
    let mut v = Vec::new();
    let mut t = from;
    while t <= to {
        v.push(t);
        t += step;
    }
    v
}

/// Warm engine in closed loop at the given rpm, one reading per second.
fn warm_closed_loop(input: &mut HealthInput, from: f64, to: f64, rpm: f64) {
    for t in times(from, to, 1.0) {
        input.add_value(0x03, 2.0, t);
        input.add_value(0x05, 90.0, t);
        input.add_value(0x0C, rpm, t);
    }
}

fn trims(input: &mut HealthInput, from: f64, to: f64, st: f64, lt: f64) {
    for t in times(from, to, 1.0) {
        input.add_value(0x06, st, t);
        input.add_value(0x07, lt, t);
    }
}

#[test]
fn fuel_trims_lean_rich_and_fine() {
    // +8 and +7 make +15: lean warning
    {
        let mut input = HealthInput::default();
        warm_closed_loop(&mut input, 0.0, 30.0, 800.0);
        trims(&mut input, 0.0, 30.0, 8.0, 7.0);
        let r = run_health_check(&input);
        let f = r.find("fuel_trim_bank1").unwrap();
        assert_eq!(f.level, Level::Warning);
        assert!(f.title.de.contains("mager"));
        assert!(f.explanation.de.contains("+15,0 %"));
        assert!(f.explanation.en.contains("+15.0%"));
    }
    // -12 and -10 make -22: rich, critical
    {
        let mut input = HealthInput::default();
        warm_closed_loop(&mut input, 0.0, 30.0, 800.0);
        trims(&mut input, 0.0, 30.0, -12.0, -10.0);
        let report = run_health_check(&input);
        let f = report.find("fuel_trim_bank1").unwrap();
        assert_eq!(f.level, Level::Critical);
        assert!(f.title.en.contains("rich"));
    }
    // +3 and +1 is normal
    {
        let mut input = HealthInput::default();
        warm_closed_loop(&mut input, 0.0, 30.0, 800.0);
        trims(&mut input, 0.0, 30.0, 3.0, 1.0);
        let report = run_health_check(&input);
        let f = report.find("fuel_trim_bank1").unwrap();
        assert_eq!(f.level, Level::Good);
    }
    // lean at idle only points to an air leak
    {
        let mut input = HealthInput::default();
        warm_closed_loop(&mut input, 0.0, 19.0, 800.0); // 20 s idle
        trims(&mut input, 0.0, 19.0, 9.0, 7.0); // +16
        warm_closed_loop(&mut input, 20.0, 24.0, 2500.0); // 5 s at 2500
        trims(&mut input, 20.0, 24.0, 1.0, 1.0); // +2
        let report = run_health_check(&input);
        let f = report.find("fuel_trim_bank1").unwrap();
        assert_eq!(f.level, Level::Warning); // (20*16 + 5*2)/25 = 13.2
        assert!(f.explanation.de.contains("spricht stark für Falschluft"));
    }
    // open loop readings are not judged
    {
        let mut input = HealthInput::default();
        for t in times(0.0, 30.0, 1.0) {
            input.add_value(0x03, 1.0, t); // open loop, engine cold
            input.add_value(0x05, 30.0, t);
            input.add_value(0x0C, 1200.0, t);
        }
        trims(&mut input, 0.0, 30.0, 15.0, 10.0);
        let r = run_health_check(&input);
        assert!(r.find("fuel_trim_bank1").is_none());
        assert!(is_skipped(&r, "fuel_trim_bank1"));
    }
}

#[test]
fn charging_and_battery_voltage() {
    let run = |rpm: f64, volts: f64| {
        let mut input = HealthInput::default();
        for t in times(0.0, 9.0, 1.0) {
            input.add_value(0x0C, rpm, t);
            input.add_value(0x42, volts, t);
        }
        run_health_check(&input)
    };
    assert_eq!(
        run(800.0, 14.1).find("charging").unwrap().level,
        Level::Good
    );
    assert_eq!(
        run(800.0, 12.9).find("charging").unwrap().level,
        Level::Warning
    );
    assert_eq!(
        run(800.0, 12.3).find("charging").unwrap().level,
        Level::Critical
    );
    assert_eq!(
        run(800.0, 15.2).find("charging").unwrap().level,
        Level::Warning
    );
    assert_eq!(
        run(800.0, 15.8).find("charging").unwrap().level,
        Level::Critical
    );
    assert_eq!(
        run(0.0, 12.0).find("battery_rest").unwrap().level,
        Level::Warning
    );
    assert_eq!(
        run(0.0, 11.6).find("battery_rest").unwrap().level,
        Level::Critical
    );
    assert_eq!(
        run(0.0, 12.5).find("battery_rest").unwrap().level,
        Level::Good
    );

    let warn = run(800.0, 12.9);
    assert!(
        warn.find("charging")
            .unwrap()
            .explanation
            .de
            .contains("12,90 V")
    );
    // Smart charging is mentioned so nobody replaces a good alternator.
    assert!(
        warn.find("charging")
            .unwrap()
            .explanation
            .en
            .contains("smart charging")
    );

    // Without engine speed it is unclear whether the engine runs.
    let mut no_rpm = HealthInput::default();
    no_rpm.add_value(0x42, 14.0, 0.0);
    let r = run_health_check(&no_rpm);
    assert!(r.find("charging").is_none());
    assert!(is_skipped(&r, "charging"));
}

#[test]
fn thermostat_and_overheating() {
    // 20 minutes and only 68 C: stuck open
    {
        let mut input = HealthInput::default();
        input.add_value(0x1F, 1200.0, 0.0);
        for t in times(0.0, 59.0, 5.0) {
            input.add_value(0x05, 60.0 + t / 10.0, t); // up to 65.5
        }
        input.add_value(0x05, 68.0, 60.0);
        let report = run_health_check(&input);
        let f = report.find("thermostat").unwrap();
        assert_eq!(f.level, Level::Warning);
        assert!(f.explanation.de.contains("68 °C"));
        assert!(f.explanation.de.contains("20 Minuten"));
    }
    // 5 minutes and 60 C: too early to tell
    {
        let mut input = HealthInput::default();
        input.add_value(0x1F, 300.0, 0.0);
        input.add_value(0x05, 60.0, 0.0);
        let r = run_health_check(&input);
        assert!(r.find("thermostat").is_none());
        assert!(is_skipped(&r, "thermostat"));
    }
    // 90 C is fine, 117 C is overheating
    {
        let mut ok = HealthInput::default();
        ok.add_value(0x05, 90.0, 0.0);
        assert_eq!(
            run_health_check(&ok).find("thermostat").unwrap().level,
            Level::Good
        );

        let mut hot = HealthInput::default();
        hot.add_value(0x05, 117.0, 0.0);
        assert_eq!(
            run_health_check(&hot).find("overheating").unwrap().level,
            Level::Critical
        );
    }
    // -40 C means a broken sensor
    {
        let mut input = HealthInput::default();
        input.add_value(0x05, -40.0, 0.0);
        assert_eq!(
            run_health_check(&input)
                .find("sensor_coolant")
                .unwrap()
                .level,
            Level::Warning
        );
    }
}

#[test]
fn readiness_and_emissions_test_guidance() {
    // petrol with only EVAP open: info
    {
        let mut input = HealthInput {
            fuel: FuelType::Petrol,
            ..Default::default()
        };
        input.readiness = decode_readiness(0x00, 0x07, 0x65, 0x04).monitors;
        input.readiness_read = true;
        let report = run_health_check(&input);
        let f = report.find("readiness").unwrap();
        assert_eq!(f.level, Level::Info);
        assert!(f.explanation.de.contains("Tankentlüftung"));
        assert!(f.explanation.en.contains("one incomplete"));
    }
    // petrol with two open: still no defect
    {
        let mut input = HealthInput::default();
        input.readiness = decode_readiness(0x00, 0x07, 0x65, 0x05).monitors;
        input.readiness_read = true;
        assert_eq!(
            run_health_check(&input).find("readiness").unwrap().level,
            Level::Info
        );
    }
    // diesel with one open: the same
    {
        let mut input = HealthInput::default();
        input.readiness = decode_readiness(0x00, 0x0F, 0xE9, 0x40).monitors;
        input.readiness_read = true;
        let report = run_health_check(&input);
        let f = report.find("readiness").unwrap();
        assert_eq!(f.level, Level::Info);
        assert!(f.explanation.en.contains("Particulate filter"));
    }
    // all complete
    {
        let mut input = HealthInput::default();
        input.readiness = decode_readiness(0x00, 0x07, 0x65, 0x00).monitors;
        input.readiness_read = true;
        let report = run_health_check(&input);
        let f = report.find("readiness").unwrap();
        assert_eq!(f.level, Level::Good);
        assert!(f.explanation.de.contains("7 von 7"));
    }
}

#[test]
fn recently_cleared_codes() {
    let mut fresh = HealthInput::default();
    fresh.add_value(0x30, 2.0, 0.0);
    fresh.add_value(0x31, 12.0, 0.0);
    fresh.readiness = decode_readiness(0x00, 0x07, 0x65, 0x25).monitors;
    fresh.readiness_read = true;
    let report = run_health_check(&fresh);
    let f = report.find("cleared_recently").unwrap();
    assert_eq!(f.level, Level::Warning);
    assert!(f.explanation.de.contains("2 Warmläufe und 12 km"));
    assert!(f.explanation.en.contains("incomplete readiness monitors"));

    let mut old = HealthInput::default();
    old.add_value(0x30, 40.0, 0.0);
    old.add_value(0x31, 1500.0, 0.0);
    assert_eq!(
        run_health_check(&old)
            .find("cleared_recently")
            .unwrap()
            .level,
        Level::Good
    );

    let mut lamp = HealthInput::default();
    lamp.add_value(0x21, 230.0, 0.0);
    let lamp_report = run_health_check(&lamp);
    let d = lamp_report.find("mil_distance").unwrap();
    assert!(d.title.de.contains("230 km"));
}

#[test]
fn oxygen_sensors_and_catalyst() {
    let pi = std::f64::consts::PI;
    let base = |input: &mut HealthInput| {
        // 30 s warm closed loop at 4 readings per second.
        for t in times(0.0, 30.0, 0.25) {
            input.add_value(0x03, 2.0, t);
            input.add_value(0x05, 90.0, t);
            input.add_value(0x0C, 2000.0, t);
        }
    };
    // switching front sensor, calm rear sensor
    {
        let mut input = HealthInput::default();
        base(&mut input);
        for t in times(0.0, 30.0, 0.25) {
            input.add_value(0x14, 0.45 + 0.4 * (2.0 * pi * 0.5 * t + 0.3).sin(), t);
            input.add_value(0x15, 0.65, t);
        }
        let r = run_health_check(&input);
        assert_eq!(r.find("o2_switching_bank1").unwrap().level, Level::Good);
        assert_eq!(r.find("catalyst_bank1").unwrap().level, Level::Good);
    }
    // rear sensor copies the front one: worn catalyst
    {
        let mut input = HealthInput::default();
        base(&mut input);
        for t in times(0.0, 30.0, 0.25) {
            let v = 0.45 + 0.4 * (2.0 * pi * 0.5 * t + 0.3).sin();
            input.add_value(0x14, v, t);
            input.add_value(0x15, v, t);
        }
        let report = run_health_check(&input);
        let f = report.find("catalyst_bank1").unwrap();
        assert_eq!(f.level, Level::Warning);
    }
    // front sensor stuck lean
    {
        let mut input = HealthInput::default();
        base(&mut input);
        for t in times(0.0, 30.0, 0.25) {
            input.add_value(0x14, 0.06, t);
        }
        let report = run_health_check(&input);
        let f = report.find("o2_switching_bank1").unwrap();
        assert_eq!(f.level, Level::Warning);
        assert!(f.explanation.de.contains("dauernd mager"));
    }
}

#[test]
fn mode_06_limits_and_misfire_counters() {
    let result = |tid: i32, cid: i32, value: f64, min: f64, max: f64| MonitorResult {
        test_id: tid,
        component_id: cid,
        name: "Test".to_string(),
        value,
        minimum: min,
        maximum: max,
        has_minimum: true,
        has_maximum: true,
        passed: value >= min && value <= max,
        ..Default::default()
    };
    let input = HealthInput {
        monitor_results_read: true,
        monitor_results: vec![
            result(0x81, 0x21, 0.95, 0.0, 1.0), // 5 % below the limit: close
            result(0x82, 0x21, 0.50, 0.0, 1.0), // far away: fine
            result(0x85, 0x01, 1.30, 0.0, 1.2), // failed
            result(0x86, 0x01, 0.0, 0.0, 0.0),  // not run yet: ignored
            // The same for a temperature, whose scale starts at -40 C.
            result(0x87, 0x31, -40.0, -40.0, -40.0),
            result(0x0C, 0xA2, 2.0, 0.0, 65535.0), // cylinder 1
            result(0x0C, 0xA3, 1.0, 0.0, 65535.0), // cylinder 2
            result(0x0C, 0xA4, 40.0, 0.0, 65535.0), // cylinder 3
            result(0x0C, 0xA5, 0.0, 0.0, 65535.0), // cylinder 4
        ],
        ..Default::default()
    };
    let r = run_health_check(&input);
    assert_eq!(r.find("mode06:21:81").unwrap().level, Level::Info);
    assert!(r.find("mode06:21:82").is_none());
    // A value without a unit leaves no gap before the comma.
    let failed = &r.find("mode06:01:85").unwrap().explanation;
    assert!(
        failed
            .en
            .contains("measured 1.300, allowed 0.000 to 1.200."),
        "{}",
        failed.en
    );
    assert!(
        failed.de.contains("gemessen 1,300, erlaubt"),
        "{}",
        failed.de
    );
    assert_eq!(r.find("mode06:01:85").unwrap().level, Level::Warning);
    assert!(r.find("mode06:01:86").is_none());
    assert!(r.find("mode06:31:87").is_none());
    let m = r.find("misfire").unwrap();
    assert_eq!(m.level, Level::Warning);
    assert!(m.explanation.de.contains("Zylinder 3: 40"));
    assert!(m.explanation.en.contains("cylinder 3. That points"));

    let none = HealthInput {
        monitor_results_read: true,
        monitor_results: vec![
            result(0x0B, 0xA2, 0.0, 0.0, 65535.0),
            result(0x0B, 0xA3, 0.0, 0.0, 65535.0),
        ],
        ..Default::default()
    };
    assert_eq!(
        run_health_check(&none).find("misfire").unwrap().level,
        Level::Good
    );
}

/// The answers of a Changan (issue 463): two constants of the oxygen sensor
/// test, and a fuel system monitor with limits but nothing but zeros.
#[test]
fn constants_and_monitors_without_a_run_are_no_findings() {
    let result = |tid: i32, cid: i32, value: f64, min: f64, max: f64| MonitorResult {
        test_id: tid,
        component_id: cid,
        value,
        minimum: min,
        maximum: max,
        has_minimum: true,
        has_maximum: true,
        passed: value >= min && value <= max,
        ..Default::default()
    };
    let mut input = HealthInput {
        monitor_results_read: true,
        monitor_results: vec![
            result(0x03, 0x02, 0.3, 0.3, 0.3),
            result(0x04, 0x02, 0.549, 0.549, 0.549),
            result(0x05, 0x02, 0.02, 0.0, 0.2),
            result(0xD1, 0x81, 0.0, 0.0, 1.29),
            result(0xD2, 0x81, 0.0, 0.0, 1.29),
            result(0xD3, 0x81, 0.0, 0.71, 1.999),
            result(0xD4, 0x81, 0.0, 0.71, 1.999),
        ],
        ..Default::default()
    };
    let r = run_health_check(&input);
    assert_eq!(r.find("mode06").unwrap().level, Level::Good);
    assert!(!r.findings.iter().any(|f| f.id.starts_with("mode06:")));

    // One value that is there shows that the monitor ran: then zero counts.
    input.monitor_results[3].value = 0.4;
    let r = run_health_check(&input);
    assert_eq!(r.find("mode06:81:D3").unwrap().level, Level::Warning);
    // So does a zero of a part with only one test.
    input.monitor_results = vec![result(0x80, 0x21, 0.0, 0.5, 1.0)];
    let r = run_health_check(&input);
    assert_eq!(r.find("mode06:21:80").unwrap().level, Level::Warning);
}

#[test]
fn score_and_traffic_light() {
    // nothing read: everything is listed as not checked
    {
        let r = run_health_check(&HealthInput::default());
        assert!(r.findings.is_empty());
        assert_eq!((r.score, r.grade, r.checks_run), (None, None, 0));
        assert!(r.summary.en.contains("no rating"), "{}", r.summary.en);
        assert!(is_skipped(&r, "faults"));
        assert!(is_skipped(&r, "readiness"));
        assert!(is_skipped(&r, "charging"));
        assert!(is_skipped(&r, "mode06"));
    }
    // mode 06 answers, but no test has run yet: that is no green either
    {
        let input = HealthInput {
            monitor_results_read: true,
            ..Default::default()
        };
        let r = run_health_check(&input);
        assert_eq!((r.score, r.grade), (None, None));
        assert!(is_skipped(&r, "mode06"));
    }
    // clean car
    {
        let mut input = HealthInput {
            faults_read: true,
            mil_on: Some(false),
            ..Default::default()
        };
        input.readiness = decode_readiness(0x00, 0x07, 0x65, 0x00).monitors;
        input.readiness_read = true;
        let r = run_health_check(&input);
        assert_eq!(r.score, Some(100));
        assert_eq!(r.grade, Some(TrafficLight::Green));
        assert_eq!(r.checks_run, 3);
    }
    // lamp on: yellow and at most 84
    {
        let input = HealthInput {
            mil_on: Some(true),
            ..Default::default()
        };
        let r = run_health_check(&input);
        assert_eq!(r.grade, Some(TrafficLight::Yellow));
        assert!(r.score.unwrap() <= 84);
    }
    // the severity of a fault comes from the caller
    {
        let fault = |code: &str, kind: &str, text: &str| Fault {
            code: code.to_string(),
            kind: kind.to_string(),
            text: text.to_string(),
            throttle_related: false,
        };
        let input = HealthInput {
            faults_read: true,
            faults: vec![
                fault("P0301", "stored", "Cylinder 1 misfire"),
                fault("P0442", "pending", "EVAP small leak"),
            ],
            fault_level: Some(Arc::new(|f: &Fault| {
                if f.code == "P0301" {
                    Level::Critical
                } else {
                    Level::Info
                }
            })),
            ..Default::default()
        };
        let r = run_health_check(&input);
        assert_eq!(r.grade, Some(TrafficLight::Red));
        assert!(r.score.unwrap() <= 49);
        assert_eq!(r.findings[0].id, "fault:P0301"); // worst first
        assert_eq!(r.find("fault:P0442").unwrap().level, Level::Info);
        assert!(
            r.find("fault:P0442")
                .unwrap()
                .explanation
                .en
                .contains("pending")
        );
    }
}

/// The core names the kind of a fault in the active language.
#[test]
fn a_pending_or_permanent_fault_is_one_in_every_language() {
    use caruspex_i18n::{Language, l, with_language};
    for language in [
        Language::German,
        Language::English,
        Language::Turkish,
        Language::Russian,
        Language::Chinese,
    ] {
        with_language(language, || {
            let fault = |code: &str, kind: &str| Fault {
                code: code.to_string(),
                kind: kind.to_string(),
                text: String::new(),
                throttle_related: false,
            };
            let input = HealthInput {
                faults_read: true,
                faults: vec![
                    fault("P0301", l("gespeichert", "stored")),
                    fault("P0442", l("sporadisch", "intermittent")),
                    fault("P0420", l("dauerhaft", "permanent")),
                ],
                ..Default::default()
            };
            let r = run_health_check(&input);
            let said = |id: &str| r.find(id).unwrap().explanation.en.clone();
            assert_eq!(said("fault:P0301"), "This fault is stored.");
            assert!(said("fault:P0442").contains("only pending"), "{language:?}");
            assert!(said("fault:P0420").contains("permanent"), "{language:?}");
        });
    }
}

/// "0 of 0 self-tests are complete" is no good news for the emissions test.
#[test]
fn a_car_without_self_tests_is_not_ready_for_the_emissions_test() {
    let input = HealthInput {
        readiness_read: true,
        ..Default::default()
    };
    let r = run_health_check(&input);
    assert!(r.find("readiness").is_none());
    assert!(is_skipped(&r, "readiness"));
}

#[test]
fn no_em_dashes_in_health_check_texts() {
    let mut input = HealthInput {
        faults_read: true,
        mil_on: Some(true),
        ..Default::default()
    };
    input.readiness = decode_readiness(0x00, 0x07, 0x65, 0x25).monitors;
    input.readiness_read = true;
    input.add_value(0x30, 1.0, 0.0);
    input.add_value(0x42, 12.0, 0.0);
    input.add_value(0x0C, 0.0, 0.0);
    input.add_value(0x05, 120.0, 0.0);
    let r = run_health_check(&input);
    let em_dash = '\u{2014}';
    for f in &r.findings {
        for p in [&f.title, &f.explanation, &f.advice] {
            assert!(!p.de.contains(em_dash));
            assert!(!p.en.contains(em_dash));
        }
    }
    assert!(!r.summary.de.contains(em_dash));
}

// What is usual for one car: only the warm engine standing still counts.
#[test]
fn warm_idle_values_leave_out_the_drive_and_the_cold_engine() {
    use caruspex_analysis::health_check::warm_idle_values;
    let drive = |coolant: f64| {
        let mut input = HealthInput::default();
        for t in times(0.0, 40.0, 1.0) {
            let idle = t < 20.0;
            input.add_value(0x05, coolant, t);
            input.add_value(0x0C, if idle { 800.0 } else { 2500.0 }, t);
            input.add_value(0x0D, if idle { 0.0 } else { 50.0 }, t);
            input.add_value(0x07, if idle { 4.0 } else { -9.0 }, t);
            input.add_value(0x42, if idle { 14.1 } else { 14.6 }, t);
        }
        input
    };
    assert_eq!(
        warm_idle_values(&drive(90.0)),
        [(0x0C, 800.0), (0x07, 4.0), (0x42, 14.1)]
    );
    assert!(warm_idle_values(&drive(40.0)).is_empty());
    assert!(warm_idle_values(&HealthInput::default()).is_empty());
}

// Engine targets from the engine codes of the catalog: the warm idle speed
// standing still, and a later "very hot" for a map-controlled thermostat.
#[test]
fn engine_targets_judge_idle_and_coolant() {
    use caruspex_analysis::health_check::EngineLimits;
    let limits = |coolant_hot: f64| EngineLimits {
        codes: "N52B30".to_string(),
        idle_min: 600.0,
        idle_max: 950.0,
        coolant_hot,
    };
    let standing = |rpm: f64, coolant: f64| {
        let mut input = HealthInput::default();
        for t in times(0.0, 30.0, 1.0) {
            input.add_value(0x05, coolant, t);
            input.add_value(0x0C, rpm, t);
            input.add_value(0x0D, 0.0, t);
        }
        input
    };
    // Without engine targets the idle is not judged.
    assert!(
        run_health_check(&standing(1300.0, 90.0))
            .find("idle_speed")
            .is_none()
    );
    let mut high = standing(1300.0, 90.0);
    high.engine = Some(limits(108.0));
    let report = run_health_check(&high);
    let f = report.find("idle_speed").unwrap();
    assert_eq!(f.level, Level::Info);
    assert!(f.explanation.en.contains("1300") && f.explanation.en.contains("N52B30"));
    let mut low = standing(450.0, 90.0);
    low.engine = Some(limits(108.0));
    assert_eq!(
        run_health_check(&low).find("idle_speed").unwrap().level,
        Level::Warning
    );
    let mut fine = standing(750.0, 90.0);
    fine.engine = Some(limits(108.0));
    assert!(run_health_check(&fine).find("idle_speed").is_none());
    // Cold engine: no judgement.
    let mut cold = standing(1300.0, 40.0);
    cold.engine = Some(limits(108.0));
    assert!(run_health_check(&cold).find("idle_speed").is_none());

    // 110 °C is very hot in general, normal with a map-controlled thermostat.
    let general = standing(750.0, 110.0);
    assert!(run_health_check(&general).find("overheating").is_some());
    let mut map = standing(750.0, 110.0);
    map.engine = Some(limits(113.0));
    assert!(run_health_check(&map).find("overheating").is_none());
}

#[test]
fn a_fault_can_bring_its_own_advice() {
    let fault = |code: &str| Fault {
        code: code.to_string(),
        kind: "stored".to_string(),
        text: String::new(),
        throttle_related: false,
    };
    let mut input = HealthInput {
        faults_read: true,
        faults: vec![fault("C0044"), fault("P0171")],
        fault_advice: Some(Arc::new(|f: &Fault| {
            f.code
                .starts_with('C')
                .then(|| "Drive carefully.".to_string())
        })),
        ..Default::default()
    };
    let r = run_health_check(&input);
    let advice = |r: &HealthReport, id: &str| r.find(id).unwrap().advice.en.clone();
    assert_eq!(advice(&r, "fault:C0044"), "Drive carefully.");
    assert!(advice(&r, "fault:P0171").starts_with("You can keep driving"));
    let score = r.score;

    // The advice changes no level, and "do not drive on" stays.
    input.fault_level = Some(Arc::new(|_: &Fault| Level::Critical));
    assert!(advice(&run_health_check(&input), "fault:C0044").starts_with("Do not drive on"));
    input.fault_level = None;
    input.fault_advice = None;
    assert_eq!(run_health_check(&input).score, score);
}

#[test]
fn health_report_localizes_successful_and_skipped_checks() {
    use caruspex_i18n::{Language, with_language};

    with_language(Language::Spanish, || {
        let mut input = HealthInput::default();
        warm_closed_loop(&mut input, 0.0, 30.0, 800.0);
        trims(&mut input, 0.0, 30.0, 3.0, 1.0);
        let report = run_health_check(&input);
        let finding = report.find("fuel_trim_bank1").unwrap();
        assert_eq!(finding.level, Level::Good);
        assert!(
            finding
                .title
                .text()
                .contains("Regulación de la mezcla correcta")
        );
        assert!(finding.explanation.text().contains("+4,0 %"));
        let skipped = report
            .not_checked
            .iter()
            .find(|check| check.id == "charging")
            .unwrap();
        assert_eq!(
            skipped.reason.text(),
            "No se pudo leer la tensión (PID 42)."
        );
    });
}
