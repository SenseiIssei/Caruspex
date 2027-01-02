//! COALESCE and HAS, and the functions over time that keep their state, when
//! an input is missing or has no valid result.

use std::collections::HashMap;

use caruspex_record::{
    ChainTarget, EquationFault, EquationState, EquationValue, EquationValues, StageValues,
    TorqueEquation,
};

struct Car {
    baro: Option<f64>,
}

impl EquationValues for Car {
    fn baro_psi(&self) -> Option<f64> {
        self.baro
    }
    fn named(&self, name: &str) -> Option<EquationValue> {
        match name {
            "Zero" => Some(EquationValue::Number(0.0)),
            "NaN" => Some(EquationValue::Number(f64::NAN)),
            "Infinity" => Some(EquationValue::Number(f64::INFINITY)),
            "Negative infinity" => Some(EquationValue::Number(f64::NEG_INFINITY)),
            "Bad lookup" => Some(EquationValue::Text {
                text: "bad".into(),
                number: Some(f64::NAN),
            }),
            _ => None,
        }
    }
    fn by_pid(&self, _: &str) -> Option<EquationValue> {
        None
    }
}

fn run_on(car: &Car, equation: &str) -> Result<EquationValue, EquationFault> {
    let eq = TorqueEquation::new(equation);
    assert!(eq.ok(), "{equation}: {}", eq.error());
    eq.value(&[], car, None, 1, 0.0)
}

fn run(equation: &str) -> Result<EquationValue, EquationFault> {
    run_on(&Car { baro: None }, equation)
}

fn n(value: f64) -> Result<EquationValue, EquationFault> {
    Ok(EquationValue::Number(value))
}

#[test]
fn coalesce_skips_invalid_results_and_has_reports_none() {
    let unavailable = [
        "BARO()",
        "1/0",
        "NUM('abc')",
        "'text' + 1",
        "INTERP(1:'unknown')",
        "val{NaN}",
        "val{Infinity}",
        "val{Negative infinity}",
        "val{Bad lookup}",
        "(0-1)^0.5",
        "10^400",
        "val{Gone}",
    ];
    for x in unavailable {
        let coalesced = format!("COALESCE({x}:14.7)");
        assert_eq!(run(&coalesced), n(14.7), "{coalesced}");
        let has = format!("HAS({x})");
        assert_eq!(run(&has), n(0.0), "{has}");
        assert!(run(x).is_err(), "{x}");
    }
}

#[test]
fn valid_values_stay_and_later_arguments_are_not_worked_out() {
    for (x, expected) in [
        ("0", 0.0),
        ("val{Zero}", 0.0),
        ("0-3.5", -3.5),
        ("12.5", 12.5),
    ] {
        assert_eq!(run(&format!("COALESCE({x}:14.7)")), n(expected), "{x}");
        assert_eq!(run(&format!("HAS({x})")), n(1.0), "{x}");
    }
    for t in ["", "P", "#", "-"] {
        let expected = Ok(EquationValue::Text {
            text: t.into(),
            number: None,
        });
        assert_eq!(run(&format!("COALESCE('{t}':'other')")), expected);
        assert_eq!(run(&format!("HAS('{t}')")), n(1.0));
    }

    // The state of a skipped argument does not advance.
    let eq = TorqueEquation::new("COALESCE(1:TOT(0:1))");
    let mut state = EquationState::new();
    let car = Car { baro: None };
    assert_eq!(eq.value(&[], &car, Some(&mut state), 1, 0.0), n(1.0));
    assert!(state.is_empty());
}

#[test]
fn when_coalesce_finds_nothing_the_last_fault_remains() {
    assert!(matches!(
        run("COALESCE(BARO():val{Gone})"),
        Err(EquationFault::Missing(_))
    ));
    assert_eq!(run("COALESCE(val{Gone}:NUM('abc'))"), run("NUM('abc')"));
    assert_eq!(run("COALESCE(1/0:BARO())"), run("BARO()"));
    assert_eq!(run("COALESCE(val{Gone}:BARO():val{NaN}:1/0:3:9)"), n(3.0));
}

#[test]
fn a_chain_falls_back_when_the_pressure_is_not_available() {
    let target = ChainTarget::Named("Air pressure".into());
    let helpers = HashMap::new();
    for (baro, first, second, has) in [
        (None, 14.7, 14.7, 0.0),
        (Some(f64::NAN), 14.7, 14.7, 0.0),
        (Some(13.9), 13.9, 13.9, 1.0),
        (Some(0.0), 0.0, 0.0, 1.0),
    ] {
        let car = Car { baro };
        let evaluate = |input: Option<EquationValue>, equation: &str| {
            let stage = StageValues::new(&car, &target, input, &helpers);
            let eq = TorqueEquation::new(equation);
            assert!(eq.ok(), "{equation}: {}", eq.error());
            eq.value(&[], &stage, None, 1, 0.0)
        };

        let pressure = evaluate(None, "BARO()").ok();
        assert_eq!(evaluate(pressure.clone(), "HAS(INPUT())"), n(has));
        let fallback = evaluate(pressure.clone(), "COALESCE(INPUT():14.7)");
        assert_eq!(fallback, n(first));
        let repeated = evaluate(pressure, "COALESCE(INPUT() / 0:INPUT():14.7)");
        assert_eq!(repeated, n(second));
        assert_eq!(evaluate(fallback.ok(), "INPUT() * 2"), n(first * 2.0));
        assert_eq!(run_on(&car, "COALESCE(BARO():14.7)"), n(first));
    }
}

#[test]
fn coalesce_baro_falls_back_when_there_is_no_pressure() {
    // The equation sees no pressure when the car has not answered 0133.
    // On a reader this needs #722, which stops BARO() from giving the
    // sea level pressure in that case.
    let car = Car { baro: None };
    assert!(run_on(&car, "BARO()").is_err());
    assert_eq!(run_on(&car, "COALESCE(BARO():14.7)"), n(14.7));
    assert_eq!(run_on(&car, "HAS(BARO())"), n(0.0));
    let car = Car { baro: Some(13.9) };
    assert_eq!(run_on(&car, "COALESCE(BARO():14.7)"), n(13.9));
}

#[test]
fn reset_and_latch_keep_their_state_for_an_invalid_input() {
    let value = |eq: &TorqueEquation, state: &mut EquationState, baro: Option<f64>, t: f64| {
        eq.value(&[], &Car { baro }, Some(state), 1, t)
    };

    // The condition divides by B, so B = 0 makes it invalid.
    let reset = TorqueEquation::new("RESET(RAVG(A):1/B)");
    let mut state = EquationState::new();
    assert!(reset.ok(), "{}", reset.error());
    let car = Car { baro: None };
    assert_eq!(reset.value(&[2, 0], &car, Some(&mut state), 1, 0.0), n(2.0));
    assert_eq!(reset.value(&[4, 1], &car, Some(&mut state), 1, 1.0), n(4.0));
    assert_eq!(reset.value(&[6, 0], &car, Some(&mut state), 1, 2.0), n(5.0));

    let latch = TorqueEquation::new("LATCH(BARO():1)");
    let mut state = EquationState::new();
    assert_eq!(value(&latch, &mut state, Some(13.0), 0.0), n(13.0));
    assert_eq!(value(&latch, &mut state, None, 1.0), n(13.0));
    assert_eq!(value(&latch, &mut state, Some(f64::INFINITY), 2.0), n(13.0));
    for invalid in [f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(value(&latch, &mut state, Some(invalid), 2.0), n(13.0));
    }
    assert_eq!(value(&latch, &mut state, Some(14.0), 3.0), n(14.0));

    // With nothing taken yet, a number that is not finite is not stored.
    let mut state = EquationState::new();
    assert!(matches!(
        value(&latch, &mut state, Some(f64::INFINITY), 0.0),
        Err(EquationFault::Missing(_))
    ));
    assert_eq!(value(&latch, &mut state, Some(0.0), 1.0), n(0.0));

    // HOLD still gives no valid result for a number that is not finite.
    let hold = TorqueEquation::new("HOLD(BARO():0)");
    let mut state = EquationState::new();
    assert_eq!(value(&hold, &mut state, Some(13.0), 0.0), n(13.0));
    assert!(matches!(
        value(&hold, &mut state, Some(f64::INFINITY), 1.0),
        Err(EquationFault::Invalid(_))
    ));

    let latch = TorqueEquation::new("LATCH(7:1/0)");
    let mut state = EquationState::new();
    assert!(matches!(
        value(&latch, &mut state, None, 0.0),
        Err(EquationFault::Missing(_))
    ));
    let latch = TorqueEquation::new("LATCH(7:val{NaN})");
    assert!(matches!(
        value(&latch, &mut state, None, 1.0),
        Err(EquationFault::Missing(_))
    ));
}
