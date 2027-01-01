//! The cases David Lang (davidelang) wrote for issues 421 and 422 in pull
//! requests 429 and 430, against the equations as they were merged. The small
//! part above the tests gives them the calls they were written for.

use std::collections::HashMap;

use caruspex_record::{EquationFault, EquationState, EquationValues, TorqueEquation};

/// A value without the number a looked-up text carries.
#[derive(Clone, Debug, PartialEq)]
enum EquationValue {
    Number(f64),
    Text(String),
}

impl EquationValue {
    fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            Self::Text(_) => None,
        }
    }
}

fn plain(value: caruspex_record::EquationValue) -> EquationValue {
    match value {
        caruspex_record::EquationValue::Number(n) => EquationValue::Number(n),
        caruspex_record::EquationValue::Text { text, .. } => EquationValue::Text(text),
    }
}

/// Values by name.
struct MapVals(HashMap<&'static str, EquationValue>);

impl EquationValues for MapVals {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, name: &str) -> Option<caruspex_record::EquationValue> {
        self.0.get(name).map(|v| match v {
            EquationValue::Number(n) => caruspex_record::EquationValue::Number(*n),
            EquationValue::Text(text) => caruspex_record::EquationValue::Text {
                text: text.clone(),
                number: None,
            },
        })
    }
    fn by_pid(&self, _pid: &str) -> Option<caruspex_record::EquationValue> {
        None
    }
    fn knows(&self, _reference: &str) -> bool {
        false
    }
}

type Outcome = Result<Option<EquationValue>, String>;

/// `None` is missing data, `Err` a result that is wrong.
fn outcome(value: Result<caruspex_record::EquationValue, EquationFault>) -> Outcome {
    match value {
        Ok(value) => Ok(Some(plain(value))),
        Err(EquationFault::Invalid(why)) => Err(why),
        Err(_) => Ok(None),
    }
}

trait Evaluate {
    fn evaluate_value(&self, data: &[u8]) -> Outcome;
    fn evaluate_value_with(&self, data: &[u8], values: &dyn EquationValues) -> Outcome;
    fn evaluate_value_with_state(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: &mut EquationState,
        key: i32,
        now: f64,
    ) -> Outcome;
}

impl Evaluate for TorqueEquation {
    fn evaluate_value(&self, data: &[u8]) -> Outcome {
        self.evaluate_value_with(data, &MapVals(HashMap::new()))
    }
    fn evaluate_value_with(&self, data: &[u8], values: &dyn EquationValues) -> Outcome {
        outcome(self.value(data, values, None, 1, 0.0))
    }
    fn evaluate_value_with_state(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: &mut EquationState,
        key: i32,
        now: f64,
    ) -> Outcome {
        outcome(self.value(data, values, Some(state), key, now))
    }
}

fn parses(equation: &str) -> bool {
    TorqueEquation::new(equation).ok()
}

#[test]
fn equations_conditionals_precedence_and_short_circuit() {
    let eval_v = |eq: &str, data: &[u8]| {
        let parsed = TorqueEquation::new(eq);
        assert!(parsed.ok(), "{eq}: {}", parsed.error());
        parsed.evaluate_value(data)
    };

    // Basic if/then/else, case-insensitive keywords, nested else if, and parens.
    let state_eq = "if A lt 1 then 'Off' else if B lt 5 then 'Idle' else 'Moving'";
    assert_eq!(
        eval_v(state_eq, &[0, 0]),
        Ok(Some(EquationValue::Text("Off".into())))
    );
    assert_eq!(
        eval_v(state_eq, &[10, 3]),
        Ok(Some(EquationValue::Text("Idle".into())))
    );
    assert_eq!(
        eval_v(state_eq, &[10, 20]),
        Ok(Some(EquationValue::Text("Moving".into())))
    );

    // Uppercase keywords and parenthesized if inside arithmetic.
    assert_eq!(
        eval_v("10 + (IF A GT 5 THEN 2 ELSE 3)", &[6]),
        Ok(Some(EquationValue::Number(12.0)))
    );
    assert_eq!(
        eval_v("10 + (IF A GT 5 THEN 2 ELSE 3)", &[4]),
        Ok(Some(EquationValue::Number(13.0)))
    );

    // Omitted else evaluates to missing (None), not empty string ''.
    assert_eq!(eval_v("if A gt 0 then B / A", &[0, 10]), Ok(None));
    assert_eq!(
        eval_v("if A gt 0 then B / A", &[2, 10]),
        Ok(Some(EquationValue::Number(5.0)))
    );
    // Explicit else '' returns empty text.
    assert_eq!(
        eval_v("if A gt 0 then 'On' else ''", &[0]),
        Ok(Some(EquationValue::Text(String::new())))
    );

    // Short-circuiting: untaken branch / RHS does not trigger division by zero.
    assert_eq!(
        eval_v("if A ne 0 then B / A else 0", &[0, 10]),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert_eq!(
        eval_v("(A ne 0) and ((B / A) gt 1)", &[0, 10]),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert_eq!(
        eval_v("(A eq 0) or ((B / A) gt 1)", &[0, 10]),
        Ok(Some(EquationValue::Number(1.0)))
    );

    // Precedence: if < or < and < not < comparisons < ^ < &/| < </> < +/- < *//
    assert_eq!(
        eval_v("A eq 1 or B eq 2 and C eq 3", &[1, 0, 0]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("not A lt B", &[5, 3]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("not A lt B", &[2, 3]),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert_eq!(
        eval_v("2 ^ 3 eq 8", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("((A < 8) + B) gt 256", &[1, 1]),
        Ok(Some(EquationValue::Number(1.0)))
    );

    // Chained comparisons are a parse error.
    assert!(!parses("A lt B lt C"));
    assert!(!parses("A lt B eq C"));
    assert!(parses("(A lt B) and (B lt C)"));
    assert_eq!(
        eval_v("if (A lt B) and (B lt C) then 1 else 0", &[1, 2, 3]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("if (A lt B) and (B lt C) then 1 else 0", &[1, 5, 3]),
        Ok(Some(EquationValue::Number(0.0)))
    );

    // Zero collision with 2-letter byte variables (LT, GT, OR, EQ, IF, etc.).
    let lt_idx = TorqueEquation::byte_index("LT").unwrap();
    let gt_idx = TorqueEquation::byte_index("GT").unwrap();
    let if_idx = TorqueEquation::byte_index("IF").unwrap();
    let mut big = vec![0u8; gt_idx.max(lt_idx).max(if_idx) + 1];
    big[lt_idx] = 4;
    big[gt_idx] = 9;
    big[if_idx] = 3;
    assert_eq!(
        eval_v("LT lt GT", &big),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("LT gt GT", &big),
        Ok(Some(EquationValue::Number(0.0)))
    );
    // Byte IF in real EV BMS answers (e.g. INT16(IE:IF)) and inside if expressions.
    assert_eq!(
        eval_v("if IF lt 5 then IF else 0", &big),
        Ok(Some(EquationValue::Number(3.0)))
    );
    assert_eq!(
        eval_v("MIN(INT16(IE:IF)/1000:65.53)", &big),
        Ok(Some(EquationValue::Number(0.003)))
    );

    // Broken if syntax is rejected.
    assert!(!parses("if A gt 0"));
    assert!(!parses("if A gt 0 then"));
    assert!(!parses("if A gt 0 then 1 else"));
    // As merged, a sign may stand before an if.
    assert_eq!(
        eval_v("-if A gt 0 then 1 else 2", &[0]),
        Ok(Some(EquationValue::Number(-2.0)))
    );
}

#[test]
fn equations_typed_comparisons_and_string_functions() {
    let eval_v = |eq: &str, data: &[u8]| {
        let parsed = TorqueEquation::new(eq);
        assert!(parsed.ok(), "{eq}: {}", parsed.error());
        parsed.evaluate_value(data)
    };

    // Numeric vs lexical string comparison: 2 lt 10, but '2' gt '10'.
    assert_eq!(eval_v("2 lt 10", &[]), Ok(Some(EquationValue::Number(1.0))));
    assert_eq!(
        eval_v("'2' gt '10'", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("'2' lt '10'", &[]),
        Ok(Some(EquationValue::Number(0.0)))
    );

    // Exact f64 equality and tolerance idiom.
    assert_eq!(
        eval_v("1.5 eq 1.5", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("1.5 ne 1.6", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("if ABS(A - B) lt 0.01 then 1 else 0", &[5, 5]),
        Ok(Some(EquationValue::Number(1.0)))
    );

    // Case-sensitive Unicode code-point comparison + LOWER / UPPER.
    assert_eq!(
        eval_v("'a' gt 'A'", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("LOWER('Park') eq 'park'", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("UPPER('park') eq 'PARK'", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );

    // Mixed number/string comparison is an explicit evaluation error.
    assert!(eval_v("'2' lt 10", &[]).is_err());
    assert!(eval_v("2 eq '2'", &[]).is_err());
    assert!(eval_v("if 'yes' then 1 else 0", &[]).is_err());

    // STR, NUM, CONCAT, CONTAINS, LEN.
    assert_eq!(
        eval_v("STR(42)", &[]),
        Ok(Some(EquationValue::Text("42".into())))
    );
    assert_eq!(
        eval_v("STR(3.5)", &[]),
        Ok(Some(EquationValue::Text("3.5".into())))
    );
    assert_eq!(
        eval_v("STR('ok')", &[]),
        Ok(Some(EquationValue::Text("ok".into())))
    );
    assert_eq!(
        eval_v("NUM('42.5')", &[]),
        Ok(Some(EquationValue::Number(42.5)))
    );
    assert_eq!(
        eval_v("NUM(' -3.5 ')", &[]),
        Ok(Some(EquationValue::Number(-3.5)))
    );
    assert_eq!(eval_v("NUM(7)", &[]), Ok(Some(EquationValue::Number(7.0))));
    assert!(eval_v("NUM('abc')", &[]).is_err());
    assert!(eval_v("NUM('NaN')", &[]).is_err());
    assert!(eval_v("NUM('')", &[]).is_err());

    assert_eq!(
        eval_v("CONCAT('Gear ':STR(A):'!')", &[3]),
        Ok(Some(EquationValue::Text("Gear 3!".into())))
    );
    // As merged, a number needs no STR() here.
    assert_eq!(
        eval_v("CONCAT('Gear ':A)", &[3]),
        Ok(Some(EquationValue::Text("Gear 3".into())))
    );
    assert_eq!(
        eval_v("CONTAINS('Closed loop':'loop')", &[]),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_v("CONTAINS('Closed loop':'Loop')", &[]),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert_eq!(
        eval_v("LEN('abc')", &[]),
        Ok(Some(EquationValue::Number(3.0)))
    );
    assert_eq!(
        eval_v("LEN('äöü')", &[]),
        Ok(Some(EquationValue::Number(3.0)))
    );
}

#[test]
fn equations_missing_values_has_coalesce_and_stateful() {
    let mut map = HashMap::new();
    map.insert("A", EquationValue::Number(10.0));
    map.insert("Gear", EquationValue::Text("Park".into()));
    let values = MapVals(map);

    let eval_with = |eq: &str| {
        let parsed = TorqueEquation::new(eq);
        assert!(parsed.ok(), "{eq}: {}", parsed.error());
        parsed.evaluate_value_with(&[], &values)
    };

    // HAS returns 1 when present, 0 when missing, and propagates errors.
    assert_eq!(
        eval_with("HAS(val{A})"),
        Ok(Some(EquationValue::Number(1.0)))
    );
    assert_eq!(
        eval_with("HAS(val{B})"),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert_eq!(
        eval_with("if HAS(val{A}) and HAS(val{B}) then val{A} - val{B} else 0"),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert!(eval_with("HAS(1 / 0)").is_err());

    // COALESCE picks first present argument, short-circuits, or returns None.
    assert_eq!(
        eval_with("COALESCE(val{B}:val{A}:0)"),
        Ok(Some(EquationValue::Number(10.0)))
    );
    assert_eq!(
        eval_with("COALESCE(val{B}:0)"),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert_eq!(eval_with("COALESCE(val{B}:val{C})"), Ok(None));
    assert_eq!(
        eval_with("COALESCE(val{A}:1 / 0)"),
        Ok(Some(EquationValue::Number(10.0)))
    );

    // Missing condition in if propagates missing.
    assert_eq!(eval_with("if val{B} gt 0 then 1 else 2"), Ok(None));

    // Text value from EquationValues can be used in LOWER / comparisons.
    assert_eq!(
        eval_with("if LOWER(val{Gear}) eq 'park' then 1 else 0"),
        Ok(Some(EquationValue::Number(1.0)))
    );

    // Stateful function skips updating state when its input is missing.
    let mut state = EquationState::new();
    let avg = TorqueEquation::new("AVG(2:val{A})");
    assert_eq!(
        avg.evaluate_value_with_state(&[], &values, &mut state, 77, 1.0),
        Ok(Some(EquationValue::Number(10.0)))
    );
    let empty = MapVals(HashMap::new());
    assert_eq!(
        avg.evaluate_value_with_state(&[], &empty, &mut state, 77, 2.0),
        Ok(None)
    );
    // Next real sample averages with 10.0 (not with 0.0).
    let mut map2 = HashMap::new();
    map2.insert("A", EquationValue::Number(20.0));
    let values2 = MapVals(map2);
    assert_eq!(
        avg.evaluate_value_with_state(&[], &values2, &mut state, 77, 3.0),
        Ok(Some(EquationValue::Number(15.0)))
    );
}

#[test]
fn reset_clears_stateful_subtree_and_ignores_missing_condition() {
    let eq = TorqueEquation::new("RESET(SLEW(0.05:TMED(30:val{Raw})):val{Cond1} or val{Cond2})");
    assert!(eq.ok(), "parse error: {}", eq.error());
    assert!(eq.uses_state());

    let mut state = EquationState::new();
    let mut vals = MapVals(HashMap::new());
    vals.0.insert("Raw", EquationValue::Number(50.0));
    vals.0.insert("Cond1", EquationValue::Number(0.0));
    vals.0.insert("Cond2", EquationValue::Number(0.0));

    // Tick 0: initializes both TMED and SLEW at 50.0.
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 10, 0.0),
        Ok(Some(EquationValue::Number(50.0)))
    );

    // Tick 1: Raw jumps to 90.0; TMED median of [50, 90] = 70.0; SLEW moves by at most 0.05 * 10 = 0.5 -> 50.5.
    vals.0.insert("Raw", EquationValue::Number(90.0));
    let v1 = eq
        .evaluate_value_with_state(&[], &vals, &mut state, 10, 10.0)
        .unwrap()
        .unwrap()
        .as_number()
        .unwrap();
    assert!((v1 - 50.5).abs() < 1e-9, "got {v1}");

    // Missing condition: MUST NOT reset! State keeps slewing from 50.5.
    vals.0.remove("Cond1");
    let v2 = eq
        .evaluate_value_with_state(&[], &vals, &mut state, 10, 20.0)
        .unwrap()
        .unwrap()
        .as_number()
        .unwrap();
    assert!(
        (v2 - 51.0).abs() < 1e-9,
        "missing cond should not reset, got {v2}"
    );

    // Trigger reset via Cond2 = 1: clears both TMED and SLEW, snapping immediately to Raw = 90.0.
    vals.0.insert("Cond1", EquationValue::Number(0.0));
    vals.0.insert("Cond2", EquationValue::Number(1.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 10, 30.0),
        Ok(Some(EquationValue::Number(90.0)))
    );

    // Condition back to 0: slews from 90.0.
    vals.0.insert("Cond2", EquationValue::Number(0.0));
    vals.0.insert("Raw", EquationValue::Number(80.0));
    let v4 = eq
        .evaluate_value_with_state(&[], &vals, &mut state, 10, 40.0)
        .unwrap()
        .unwrap()
        .as_number()
        .unwrap();
    assert!((v4 - 89.5).abs() < 1e-9, "got {v4}");

    // Resetting INTEGRAL restarts accumulator from 0.
    let int_eq = TorqueEquation::new("RESET(INTEGRAL(val{Flow}):val{Rst})");
    assert!(int_eq.ok());
    let mut istate = EquationState::new();
    let mut ivals = MapVals(HashMap::new());
    ivals.0.insert("Flow", EquationValue::Number(2.0));
    ivals.0.insert("Rst", EquationValue::Number(0.0));
    assert_eq!(
        int_eq.evaluate_value_with_state(&[], &ivals, &mut istate, 11, 0.0),
        Ok(Some(EquationValue::Number(0.0)))
    );
    assert_eq!(
        int_eq.evaluate_value_with_state(&[], &ivals, &mut istate, 11, 5.0),
        Ok(Some(EquationValue::Number(10.0)))
    );
    ivals.0.insert("Rst", EquationValue::Number(1.0));
    assert_eq!(
        int_eq.evaluate_value_with_state(&[], &ivals, &mut istate, 11, 6.0),
        Ok(Some(EquationValue::Number(0.0)))
    );
}

#[test]
fn hold_freezes_number_and_text_values() {
    let eq = TorqueEquation::new("HOLD(val{Fuel}:val{Glitch})");
    assert!(eq.ok(), "{}", eq.error());
    assert!(eq.uses_state());

    let mut state = EquationState::new();
    let mut vals = MapVals(HashMap::new());

    // Frozen before any valid value has been seen -> missing.
    vals.0.insert("Fuel", EquationValue::Number(75.0));
    vals.0.insert("Glitch", EquationValue::Number(1.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 20, 0.0),
        Ok(None)
    );

    // Unfrozen -> passes through and remembers 75.0.
    vals.0.insert("Glitch", EquationValue::Number(0.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 20, 1.0),
        Ok(Some(EquationValue::Number(75.0)))
    );

    // Frozen -> returns 75.0 even when Fuel changes (or disappears!).
    vals.0.remove("Fuel");
    vals.0.insert("Glitch", EquationValue::Number(1.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 20, 2.0),
        Ok(Some(EquationValue::Number(75.0)))
    );

    // Unfrozen with new value -> updates to 70.0.
    vals.0.insert("Fuel", EquationValue::Number(70.0));
    vals.0.insert("Glitch", EquationValue::Number(0.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 20, 3.0),
        Ok(Some(EquationValue::Number(70.0)))
    );

    // Text values are supported too.
    let teq = TorqueEquation::new("HOLD(val{Mode}:val{Glitch})");
    vals.0
        .insert("Mode", EquationValue::Text("Drive".to_string()));
    vals.0.insert("Glitch", EquationValue::Number(0.0));
    assert_eq!(
        teq.evaluate_value_with_state(&[], &vals, &mut state, 21, 0.0),
        Ok(Some(EquationValue::Text("Drive".to_string())))
    );
    vals.0
        .insert("Mode", EquationValue::Text("Err".to_string()));
    vals.0.insert("Glitch", EquationValue::Number(1.0));
    assert_eq!(
        teq.evaluate_value_with_state(&[], &vals, &mut state, 21, 1.0),
        Ok(Some(EquationValue::Text("Drive".to_string())))
    );
}

#[test]
fn latch_captures_number_and_text_without_stopping_source() {
    let eq = TorqueEquation::new("LATCH(val{Fuel}:val{Speed} lt 1)");
    assert!(eq.ok(), "{}", eq.error());
    assert!(eq.uses_state());

    let mut state = EquationState::new();
    let mut vals = MapVals(HashMap::new());

    // Before any trigger fires -> missing.
    vals.0.insert("Fuel", EquationValue::Number(60.0));
    vals.0.insert("Speed", EquationValue::Number(50.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 30, 0.0),
        Ok(None)
    );

    // Stopped (Speed = 0) -> captures 60.0.
    vals.0.insert("Speed", EquationValue::Number(0.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 30, 1.0),
        Ok(Some(EquationValue::Number(60.0)))
    );

    // Moving again (Speed = 40) while Fuel sloshes to 45 -> holds 60.0.
    vals.0.insert("Speed", EquationValue::Number(40.0));
    vals.0.insert("Fuel", EquationValue::Number(45.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 30, 2.0),
        Ok(Some(EquationValue::Number(60.0)))
    );

    // Transient missing trigger -> keeps captured 60.0.
    vals.0.remove("Speed");
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 30, 3.0),
        Ok(Some(EquationValue::Number(60.0)))
    );

    // Next stop -> captures new Fuel = 55.0.
    vals.0.insert("Speed", EquationValue::Number(0.0));
    vals.0.insert("Fuel", EquationValue::Number(55.0));
    assert_eq!(
        eq.evaluate_value_with_state(&[], &vals, &mut state, 30, 4.0),
        Ok(Some(EquationValue::Number(55.0)))
    );

    // Text value latching.
    let teq = TorqueEquation::new("LATCH(val{Gear}:val{Trig})");
    vals.0
        .insert("Gear", EquationValue::Text("Park".to_string()));
    vals.0.insert("Trig", EquationValue::Number(1.0));
    assert_eq!(
        teq.evaluate_value_with_state(&[], &vals, &mut state, 31, 0.0),
        Ok(Some(EquationValue::Text("Park".to_string())))
    );
    vals.0
        .insert("Gear", EquationValue::Text("Drive".to_string()));
    vals.0.insert("Trig", EquationValue::Number(0.0));
    assert_eq!(
        teq.evaluate_value_with_state(&[], &vals, &mut state, 31, 1.0),
        Ok(Some(EquationValue::Text("Park".to_string())))
    );
}

#[test]
fn tmed_windowed_session_bounded_and_rejects_negative() {
    let mut state = EquationState::new();
    let eq = TorqueEquation::new("TMED(10:A)");
    assert!(eq.ok(), "{}", eq.error());
    assert!(eq.uses_state());

    // Samples inside 10s window: [10, 100, 20] -> median 20 (rejects outlier 100).
    assert_eq!(eq.evaluate_at(&[10], &mut state, 40, 0.0), Ok(10.0));
    assert_eq!(eq.evaluate_at(&[100], &mut state, 40, 2.0), Ok(55.0));
    assert_eq!(eq.evaluate_at(&[20], &mut state, 40, 4.0), Ok(20.0));
    // Even count [10, 100, 20, 30] -> sorted [10, 20, 30, 100] -> median 25.0.
    assert_eq!(eq.evaluate_at(&[30], &mut state, 40, 6.0), Ok(25.0));

    // At t = 15.0, cutoff = 5.0 -> t=0,2,4 expire, leaving [30] + new sample [40] -> median 35.0.
    assert_eq!(eq.evaluate_at(&[40], &mut state, 40, 15.0), Ok(35.0));

    // Negative window is an error.
    let neg = TorqueEquation::new("TMED(-5:A)");
    assert!(neg.evaluate_at(&[10], &mut state, 41, 0.0).is_err());
}

// The worked examples of docs/equations.md for issue 437. The fuel example has
// three derived values that refer to each other; they are worked out in the
// order FuelReference, FuelFillTime, FuelSmooth, as a round does once the
// values referred to are there.

/// `[012F]` (also written `[2F]`) and values by name. `None` is missing.
struct ExampleValues {
    fuel: Option<f64>,
    named: HashMap<String, Option<f64>>,
    /// car{TankCapacity}
    tank: Option<f64>,
}

impl EquationValues for ExampleValues {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, name: &str) -> Option<caruspex_record::EquationValue> {
        self.named
            .get(name)
            .copied()
            .flatten()
            .map(caruspex_record::EquationValue::Number)
    }
    fn by_pid(&self, pid: &str) -> Option<caruspex_record::EquationValue> {
        match pid {
            "012F" | "2F" => self.fuel.map(caruspex_record::EquationValue::Number),
            _ => None,
        }
    }
    fn knows(&self, _reference: &str) -> bool {
        true
    }
    fn car_setting(&self, name: &str) -> Option<f64> {
        if name.eq_ignore_ascii_case("TankCapacity") {
            self.tank
        } else {
            None
        }
    }
}

const FUEL_REFERENCE: &str = "TMED(120:[012F])";
const FUEL_FILL_TIME: &str = "RESET(TOT(0:1):if HAS([012F]) then (if [012F] - val{FuelReference} gt 25 then 0 else 1) else 1)";
const FUEL_SMOOTH: &str = "RESET(SLEW(0.05:[012F]):val{FuelFillTime} gt 10)";
const FUEL_NAMES: [&str; 3] = ["FuelReference", "FuelFillTime", "FuelSmooth"];

/// One measurement of the fuel example.
struct FuelExample {
    eqs: Vec<TorqueEquation>,
    state: EquationState,
    named: HashMap<String, Option<f64>>,
}

/// What one round gave: FuelReference, FuelFillTime, FuelSmooth.
#[derive(Clone, Copy, Debug)]
struct FuelRound {
    reference: f64,
    fill_time: f64,
    smooth: f64,
}

impl FuelExample {
    fn new() -> Self {
        let eqs = [FUEL_REFERENCE, FUEL_FILL_TIME, FUEL_SMOOTH]
            .iter()
            .map(|e| {
                let eq = TorqueEquation::new(e);
                assert!(eq.ok(), "{e}: {}", eq.error());
                eq
            })
            .collect();
        Self {
            eqs,
            state: EquationState::new(),
            named: HashMap::new(),
        }
    }

    fn round(&mut self, now: f64, fuel: Option<f64>) -> FuelRound {
        let mut out = [f64::NAN; 3];
        for (i, name) in FUEL_NAMES.iter().enumerate() {
            let values = ExampleValues {
                fuel,
                named: self.named.clone(),
                tank: None,
            };
            out[i] =
                match self.eqs[i].value(&[], &values, Some(&mut self.state), 100 + i as i32, now) {
                    Ok(caruspex_record::EquationValue::Number(n)) => n,
                    Err(EquationFault::Missing(_)) => f64::NAN,
                    other => panic!("{name} at {now}: {other:?}"),
                };
            self.named
                .insert((*name).to_string(), (!out[i].is_nan()).then_some(out[i]));
        }
        FuelRound {
            reference: out[0],
            fill_time: out[1],
            smooth: out[2],
        }
    }

    /// Readings once a second, from `from` to `to` (both included).
    fn run(
        &mut self,
        from: f64,
        to: f64,
        fuel: impl Fn(f64) -> Option<f64>,
        mut each: impl FnMut(f64, FuelRound),
    ) {
        let mut t = from;
        while t <= to {
            let r = self.round(t, fuel(t));
            each(t, r);
            t += 1.0;
        }
    }

    /// What each of the three values holds, to keep it for the next time.
    fn save(&self, now: f64) -> Vec<Option<String>> {
        (0..3).map(|i| self.state.save(100 + i, now)).collect()
    }

    /// The next measurement, `gap` seconds after the last one was saved. A
    /// value goes on with what was kept only where `keep` is set for it.
    fn next_measurement(saved: &[Option<String>], keep: [bool; 3], gap: f64) -> Self {
        let mut next = Self::new();
        for (i, text) in saved.iter().enumerate() {
            if keep[i]
                && let Some(text) = text
            {
                assert!(next.state.restore(100 + i as i32, text, 0.0, gap));
            }
        }
        next
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn fuel_example_follows_a_slow_fill_with_the_engine_running() {
    let mut fuel = FuelExample::new();
    // Steady at 20 % for 400 s.
    fuel.run(
        0.0,
        399.0,
        |_| Some(20.0),
        |_, r| assert!(close(r.smooth, 20.0), "{r:?}"),
    );
    // A fill from 20 % to 80 % at 0.5 percentage points per second, 120 s.
    let start = 400.0;
    let level = |t: f64| (20.0 + 0.5 * (t - start)).min(80.0);
    let mut unlocked_at = None;
    fuel.run(
        start,
        start + 119.0,
        |t| Some(level(t)),
        |t, r| {
            if r.fill_time > 10.0 && unlocked_at.is_none() {
                unlocked_at = Some(t - start);
            }
            if r.fill_time > 10.0 {
                assert!(close(r.smooth, level(t)), "follows the fill at {t}: {r:?}");
            } else {
                // Before that it only creeps up by 0.05 per second.
                assert!(r.smooth <= 20.0 + 0.05 * (t - start) + 1e-9, "{t}: {r:?}");
            }
        },
    );
    let unlocked_at = unlocked_at.expect("the fill is detected");
    assert!(unlocked_at <= 70.0, "detected after {unlocked_at} s");

    // Pumping stops at 80 %. FuelReference catches up about a minute later,
    // and FuelSmooth stays at the new level.
    let stop = start + 120.0;
    let mut caught_up_at = None;
    fuel.run(
        stop,
        stop + 180.0,
        |_| Some(80.0),
        |t, r| {
            assert!(close(r.smooth, 80.0), "after the fill at {t}: {r:?}");
            if caught_up_at.is_none() && close(r.reference, 80.0) {
                caught_up_at = Some(t - stop);
            }
            if let Some(at) = caught_up_at
                && t - stop > at
            {
                assert!(close(r.fill_time, 0.0), "{t}: {r:?}");
            }
        },
    );
    let caught_up_at = caught_up_at.expect("FuelReference catches up");
    assert!(
        (55.0..=65.0).contains(&caught_up_at),
        "caught up after {caught_up_at} s"
    );

    // Then it smooths again: a jump to 90 % moves it by only 0.05 per second.
    let jump = stop + 181.0;
    let r = fuel.round(jump, Some(90.0));
    assert!(close(r.smooth, 80.05), "{r:?}");
}

#[test]
fn fuel_example_follows_a_fill_to_full() {
    let mut fuel = FuelExample::new();
    fuel.run(0.0, 399.0, |_| Some(60.0), |_, _| {});
    // From 60 % to 100 % at 1 percentage point per second.
    let start = 400.0;
    let mut unlocked = false;
    fuel.run(
        start,
        start + 40.0,
        |t| Some((60.0 + (t - start)).min(100.0)),
        |_, r| {
            if r.fill_time > 10.0 {
                unlocked = true;
            }
        },
    );
    assert!(unlocked, "the fill to full is detected");
    fuel.run(
        start + 41.0,
        start + 200.0,
        |_| Some(100.0),
        |t, r| {
            assert!(close(r.smooth, 100.0), "{t}: {r:?}");
        },
    );
}

#[test]
fn fuel_example_ignores_a_spike_of_a_few_seconds() {
    let mut fuel = FuelExample::new();
    fuel.run(0.0, 399.0, |_| Some(40.0), |_, _| {});
    let start = 400.0;
    // 40 % -> 75 % for 6 s, as from a bump, a corner or braking.
    fuel.run(
        start,
        start + 60.0,
        |t| {
            let d = t - start;
            Some(if (2.0..8.0).contains(&d) { 75.0 } else { 40.0 })
        },
        |t, r| {
            let d = t - start;
            assert!(r.fill_time <= 6.0, "{t}: {r:?}");
            assert!((r.smooth - 40.0).abs() <= 0.3 + 1e-9, "{t}: {r:?}");
            if d >= 8.0 {
                assert!(close(r.fill_time, 0.0), "{t}: {r:?}");
            }
        },
    );
}

#[test]
fn fuel_example_starts_at_the_new_level_after_a_fill_with_the_ignition_off() {
    let mut fuel = FuelExample::new();
    fuel.run(0.0, 399.0, |_| Some(20.0), |_, _| {});
    let saved = fuel.save(399.0);

    // Without "Go on from here next time" for FuelSmooth, it starts at the new
    // level, however long the stop was.
    for keep in [[false, false, false], [true, true, false]] {
        for gap in [30.0, 300.0, 3600.0] {
            let mut next = FuelExample::next_measurement(&saved, keep, gap);
            next.run(
                0.0,
                60.0,
                |_| Some(80.0),
                |t, r| {
                    assert!(close(r.smooth, 80.0), "{keep:?} gap {gap} at {t}: {r:?}");
                },
            );
        }
    }

    // With it, FuelSmooth starts at the old 20 %. When FuelReference starts at
    // the new level too, nothing starts FuelSmooth again, and it climbs by
    // 0.05 per second: about 20 minutes from 20 % to 80 %.
    for (keep, gap) in [
        ([false, false, true], 30.0),
        ([false, false, true], 300.0),
        ([true, true, true], 300.0),
    ] {
        let mut next = FuelExample::next_measurement(&saved, keep, gap);
        next.run(
            0.0,
            60.0,
            |_| Some(80.0),
            |t, r| {
                assert!(close(r.reference, 80.0), "{keep:?} gap {gap} at {t}: {r:?}");
                assert!(close(r.fill_time, 0.0), "{keep:?} gap {gap} at {t}: {r:?}");
                assert!(
                    close(r.smooth, 20.0 + 0.05 * t),
                    "{keep:?} gap {gap} at {t}: {r:?}"
                );
            },
        );
    }

    // With all three kept and a stop shorter than the window, FuelReference
    // still has the old readings, the fill is detected, and FuelSmooth
    // follows after about 10 s.
    let mut next = FuelExample::next_measurement(&saved, [true, true, true], 30.0);
    let mut reached = None;
    next.run(
        0.0,
        60.0,
        |_| Some(80.0),
        |t, r| {
            if reached.is_none() && close(r.smooth, 80.0) {
                reached = Some(t);
            }
        },
    );
    assert_eq!(reached, Some(11.0));
}

#[test]
fn reset_starts_again_only_what_is_written_inside_it() {
    // FuelMedian is a value of its own; FuelSmooth refers to it.
    let median = TorqueEquation::new("TMED(30:[012F])");
    let outside = TorqueEquation::new("RESET(SLEW(0.05:val{FuelMedian}):val{Again})");
    let inside = TorqueEquation::new("RESET(SLEW(0.05:TMED(30:[012F])):val{Again})");
    let mut state = EquationState::new();
    let mut median_value = None;
    let mut step = |t: f64, fuel: f64, again: f64| {
        let source = ExampleValues {
            fuel: Some(fuel),
            named: HashMap::new(),
            tank: None,
        };
        let m = median
            .value(&[], &source, Some(&mut state), 200, t)
            .unwrap()
            .number()
            .unwrap();
        median_value = Some(m);
        let mut named = HashMap::new();
        named.insert("Again".to_string(), Some(again));
        named.insert("FuelMedian".to_string(), median_value);
        let values = ExampleValues {
            fuel: Some(fuel),
            named,
            tank: None,
        };
        let eval = |eq: &TorqueEquation, state: &mut EquationState, key| {
            eq.value(&[], &values, Some(state), key, t)
                .unwrap()
                .number()
                .unwrap()
        };
        (
            m,
            eval(&outside, &mut state, 201),
            eval(&inside, &mut state, 202),
        )
    };
    for t in 0..60 {
        step(f64::from(t), 20.0, 0.0);
    }
    // The level jumps to 80 %, and both are started again.
    let (m, out, ins) = step(60.0, 80.0, 1.0);
    assert!(
        close(m, 20.0),
        "the median still holds the readings at 20: {m}"
    );
    assert!(close(out, 20.0), "follows the median that kept 20: {out}");
    assert!(close(ins, 80.0), "median inside started again: {ins}");
}

/// Values by `[pid]`, decoded as the reader decodes standard PIDs.
struct PidValues(HashMap<&'static str, f64>);

impl EquationValues for PidValues {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, _name: &str) -> Option<caruspex_record::EquationValue> {
        None
    }
    fn by_pid(&self, pid: &str) -> Option<caruspex_record::EquationValue> {
        self.0
            .get(pid)
            .map(|&n| caruspex_record::EquationValue::Number(n))
    }
    fn knows(&self, _reference: &str) -> bool {
        true
    }
}

fn number_at(
    eq: &TorqueEquation,
    pids: &[(&'static str, f64)],
    state: &mut EquationState,
    key: i32,
    now: f64,
) -> f64 {
    let values = PidValues(pids.iter().copied().collect());
    eq.value(&[], &values, Some(state), key, now)
        .unwrap()
        .number()
        .unwrap()
}

#[test]
fn going_on_from_here_next_time_for_tot_and_integral() {
    let engine_time = TorqueEquation::new("TOT(0:[0C] gt 0)");
    let fuel_used = TorqueEquation::new("INTEGRAL([015E] / 3600)");
    let mut state = EquationState::new();
    // A polling cycle of 6 s: the gap limit is 18 s, so the 10 s steps count.
    state.set_gap_limit(18.0);
    // Engine runs for 10 s, is off for 10 s, runs for 5 s.
    let rpm = [800.0, 800.0, 0.0, 0.0, 700.0, 700.0];
    let times: Vec<f64> = rpm
        .iter()
        .enumerate()
        .map(|(i, r)| number_at(&engine_time, &[("0C", *r)], &mut state, 300, (i * 5) as f64))
        .collect();
    assert_eq!(times, [0.0, 5.0, 5.0, 5.0, 10.0, 15.0]);
    // 3.6 l/h for 20 s is 0.02 l.
    assert_eq!(
        number_at(&fuel_used, &[("015E", 3.6)], &mut state, 301, 0.0),
        0.0
    );
    assert_eq!(
        number_at(&fuel_used, &[("015E", 3.6)], &mut state, 301, 10.0),
        0.01
    );
    let used = number_at(&fuel_used, &[("015E", 3.6)], &mut state, 301, 20.0);
    assert!(close(used, 0.02), "{used}");

    // Kept, an hour later: both go on where they were.
    let saved_time = state.save(300, 25.0).unwrap();
    let saved_used = state.save(301, 20.0).unwrap();
    let mut next = EquationState::new();
    next.set_gap_limit(18.0);
    assert!(next.restore(300, &saved_time, 0.0, 3600.0));
    assert!(next.restore(301, &saved_used, 0.0, 3600.0));
    assert_eq!(
        number_at(&engine_time, &[("0C", 800.0)], &mut next, 300, 0.0),
        15.0
    );
    assert_eq!(
        number_at(&engine_time, &[("0C", 800.0)], &mut next, 300, 5.0),
        20.0
    );
    let used = number_at(&fuel_used, &[("015E", 3.6)], &mut next, 301, 0.0);
    assert!(close(used, 0.02), "{used}");
    // 3.6 l/h for 10 s more.
    let used = number_at(&fuel_used, &[("015E", 3.6)], &mut next, 301, 10.0);
    assert!(close(used, 0.03), "{used}");

    // Not kept: both start at 0.
    let mut fresh = EquationState::new();
    assert_eq!(
        number_at(&engine_time, &[("0C", 800.0)], &mut fresh, 300, 0.0),
        0.0
    );
    assert_eq!(
        number_at(&fuel_used, &[("015E", 3.6)], &mut fresh, 301, 0.0),
        0.0
    );
}

#[test]
fn hold_and_latch_differ_as_in_the_table() {
    let steady = TorqueEquation::new("HOLD(val{Fuel level}:val{Sensor fault})");
    let at_stop = TorqueEquation::new("LATCH(val{Fuel level}:val{Speed} lt 1)");
    let rows = [
        (60.0, 0.0, 0.0, 60.0, 60.0),
        (58.0, 0.0, 40.0, 58.0, 60.0),
        (95.0, 1.0, 50.0, 58.0, 60.0),
        (57.0, 0.0, 0.0, 57.0, 57.0),
        (56.0, 0.0, 30.0, 56.0, 57.0),
    ];
    let mut state = EquationState::new();
    for (i, (level, fault, speed, want_steady, want_stop)) in rows.iter().enumerate() {
        let mut named = HashMap::new();
        named.insert("Fuel level".to_string(), Some(*level));
        named.insert("Sensor fault".to_string(), Some(*fault));
        named.insert("Speed".to_string(), Some(*speed));
        let values = ExampleValues {
            fuel: None,
            named,
            tank: None,
        };
        let t = i as f64;
        let got = |eq: &TorqueEquation, state: &mut EquationState, key| {
            eq.value(&[], &values, Some(state), key, t)
                .unwrap()
                .number()
                .unwrap()
        };
        assert_eq!(got(&steady, &mut state, 400), *want_steady, "row {i}");
        assert_eq!(got(&at_stop, &mut state, 401), *want_stop, "row {i}");
    }

    // A missing condition: HOLD is missing, LATCH counts it as not met.
    let mut named = HashMap::new();
    named.insert("Fuel level".to_string(), Some(50.0));
    let values = ExampleValues {
        fuel: None,
        named,
        tank: None,
    };
    assert!(matches!(
        steady.value(&[], &values, Some(&mut state), 400, 5.0),
        Err(EquationFault::Missing(_))
    ));
    assert_eq!(
        at_stop
            .value(&[], &values, Some(&mut state), 401, 5.0)
            .unwrap()
            .number(),
        Some(57.0)
    );
}

#[test]
fn tmed_with_0_seconds_keeps_all_readings() {
    let eq = TorqueEquation::new("TMED(0:[012F])");
    let mut state = EquationState::new();
    let at = |state: &mut EquationState, t: f64, level: f64| {
        let values = ExampleValues {
            fuel: Some(level),
            named: HashMap::new(),
            tank: None,
        };
        eq.value(&[], &values, Some(state), 500, t)
            .unwrap()
            .number()
            .unwrap()
    };
    // 300 readings at 20 %, then 80 %.
    for t in 0..300 {
        assert_eq!(at(&mut state, f64::from(t), 20.0), 20.0);
    }
    // An hour later the old readings are still there.
    for t in 3900..4100 {
        assert_eq!(at(&mut state, f64::from(t), 80.0), 20.0, "{t}");
    }
    // 300 readings at 80 %, as many as at 20 %: the median is between them.
    for t in 4100..4199 {
        assert_eq!(at(&mut state, f64::from(t), 80.0), 20.0, "{t}");
    }
    assert_eq!(at(&mut state, 4199.0, 80.0), 50.0);
    assert_eq!(at(&mut state, 4200.0, 80.0), 80.0);
}

#[test]
fn two_tanks_in_litres_give_one_overall_litres_and_percent() {
    let litres = TorqueEquation::new("val{TankLeft} + val{TankRight}");
    let percent = TorqueEquation::new("val{FuelLitres} * 100 / car{TankCapacity}");
    let eval = |eq: &TorqueEquation, named: &[(&str, Option<f64>)]| {
        let values = ExampleValues {
            fuel: None,
            named: named.iter().map(|(n, v)| (n.to_string(), *v)).collect(),
            // The tank size of the car, 70 l.
            tank: Some(70.0),
        };
        outcome(eq.value(&[], &values, None, 1, 0.0))
    };
    let num = |n: f64| Ok(Some(EquationValue::Number(n)));

    // 30 l on the left and 12 l on the right: 42 l, 60 % of 70 l.
    let total = eval(
        &litres,
        &[("TankLeft", Some(30.0)), ("TankRight", Some(12.0))],
    );
    assert_eq!(total, num(42.0));
    assert_eq!(eval(&percent, &[("FuelLitres", Some(42.0))]), num(60.0));
    // Both full, both empty.
    assert_eq!(
        eval(
            &litres,
            &[("TankLeft", Some(35.0)), ("TankRight", Some(35.0))]
        ),
        num(70.0)
    );
    assert_eq!(eval(&percent, &[("FuelLitres", Some(70.0))]), num(100.0));
    assert_eq!(
        eval(
            &litres,
            &[("TankLeft", Some(0.0)), ("TankRight", Some(0.0))]
        ),
        num(0.0)
    );

    // One side missing: the sum is missing, not the other side alone.
    for missing in [
        [("TankLeft", Some(30.0)), ("TankRight", None)],
        [("TankLeft", None), ("TankRight", Some(12.0))],
        [("TankLeft", None), ("TankRight", None)],
    ] {
        assert_eq!(eval(&litres, &missing), Ok(None), "{missing:?}");
    }
    // FuelLitres missing: FuelPercent is missing as well.
    assert_eq!(eval(&percent, &[("FuelLitres", None)]), Ok(None));
    assert_eq!(eval(&percent, &[]), Ok(None));

    // Without a tank size stored for the car, the percent has no value, not 0.
    let mut unset = ExampleValues {
        fuel: None,
        named: [("FuelLitres".to_string(), Some(42.0))]
            .into_iter()
            .collect(),
        tank: None,
    };
    assert_eq!(outcome(percent.value(&[], &unset, None, 1, 0.0)), Ok(None));
    // Another car with another tank size: 42 l of 60 l.
    unset.tank = Some(60.0);
    assert_eq!(outcome(percent.value(&[], &unset, None, 1, 0.0)), num(70.0));
}

#[test]
fn car_settings_are_read_by_name_and_missing_ones_give_no_value() {
    use caruspex_record::{CarSetting, CarSettings};
    let settings = CarSettings {
        tank_litres: Some(55.0),
        engine_fuel: Some(2.0),
        displacement_litres: None,
        ..CarSettings::default()
    };
    let values = SettingsOnly(settings);
    let eval = |text: &str| outcome(TorqueEquation::new(text).value(&[], &values, None, 1, 0.0));
    let num = |n: f64| Ok(Some(EquationValue::Number(n)));
    assert_eq!(eval("car{TankCapacity}"), num(55.0));
    assert_eq!(eval("car{tankcapacity} / 2"), num(27.5));
    assert_eq!(eval("car{FuelType}"), num(2.0));
    // Not stored: no value, not 0.
    assert_eq!(eval("car{Displacement}"), Ok(None));
    assert_eq!(eval("car{Displacement} * 0"), Ok(None));
    // A name that is no setting is refused when the equation is read.
    assert!(!TorqueEquation::new("car{Colour}").ok());
    assert!(!TorqueEquation::new("car{}").ok());
    // The same settings as values of their own.
    for setting in CarSetting::ALL {
        let pid = setting.pid();
        assert_eq!(pid.key, setting.key());
        assert!(pid.request.is_empty());
        assert_eq!(CarSetting::from_key(pid.key), Some(setting));
        assert_eq!(
            eval(&pid.equation),
            eval(&format!("car{{{}}}", setting.name()))
        );
    }
    assert_eq!(CarSetting::from_key(0x20_0000), None);
}

struct SettingsOnly(caruspex_record::CarSettings);

impl EquationValues for SettingsOnly {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, _name: &str) -> Option<caruspex_record::EquationValue> {
        None
    }
    fn by_pid(&self, _pid: &str) -> Option<caruspex_record::EquationValue> {
        None
    }
    fn car_setting(&self, name: &str) -> Option<f64> {
        caruspex_record::CarSetting::from_name(name).and_then(|s| s.value(&self.0))
    }
}

#[test]
fn two_tanks_in_percent_are_weighted_by_their_capacities() {
    let litres = TorqueEquation::new("(val{TankMain} * 60 + val{TankAux} * 40) / 100");
    let percent = TorqueEquation::new("(val{TankMain} * 60 + val{TankAux} * 40) / (60 + 40)");
    let eval = |eq: &TorqueEquation, named: &[(&str, Option<f64>)]| {
        let values = ExampleValues {
            fuel: None,
            named: named.iter().map(|(n, v)| (n.to_string(), *v)).collect(),
            tank: None,
        };
        outcome(eq.value(&[], &values, None, 1, 0.0))
    };
    let close_to = |got: Outcome, want: f64| match got {
        Ok(Some(EquationValue::Number(n))) => assert!(close(n, want), "{n} instead of {want}"),
        other => panic!("{other:?} instead of {want}"),
    };

    // Main tank at 50 %, auxiliary tank at 100 %: 30 l + 40 l = 70 l, 70 % of 100 l.
    let both = [("TankMain", Some(50.0)), ("TankAux", Some(100.0))];
    close_to(eval(&litres, &both), 70.0);
    close_to(eval(&percent, &both), 70.0);
    // The plain average of 50 % and 100 % would be 75 %.
    // Both full, both empty, and the other way round.
    close_to(
        eval(
            &percent,
            &[("TankMain", Some(100.0)), ("TankAux", Some(100.0))],
        ),
        100.0,
    );
    close_to(
        eval(&litres, &[("TankMain", Some(0.0)), ("TankAux", Some(0.0))]),
        0.0,
    );
    close_to(
        eval(
            &percent,
            &[("TankMain", Some(100.0)), ("TankAux", Some(50.0))],
        ),
        80.0,
    );
    close_to(
        eval(
            &litres,
            &[("TankMain", Some(100.0)), ("TankAux", Some(50.0))],
        ),
        80.0,
    );

    // One tank missing: both results are missing.
    for missing in [
        [("TankMain", Some(50.0)), ("TankAux", None)],
        [("TankMain", None), ("TankAux", Some(100.0))],
    ] {
        assert_eq!(eval(&litres, &missing), Ok(None), "{missing:?}");
        assert_eq!(eval(&percent, &missing), Ok(None), "{missing:?}");
    }
}

#[test]
fn integral_skips_gap_events_backwards_clock_and_long_intervals() {
    let eq = TorqueEquation::new("INTEGRAL(A)");
    let mut state = EquationState::new();
    // A 20-second interval at the start is longer than the gap limit of 5 s:
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 0.0).unwrap(), 0.0);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 20.0).unwrap(), 0.0);

    // Gap event (disconnect / pause / demo jump): adds nothing, even for 0.1 s.
    state.mark_gap_all();
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 20.1).unwrap(), 0.0);
    // Next good reading starts a new interval.
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 22.1).unwrap(), 20.0);

    // Single-PID gap event (failed reading of that input): adds nothing.
    state.mark_gap(1);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 23.1).unwrap(), 20.0);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 24.1).unwrap(), 30.0);

    // Backwards clock: adds nothing and opens a new interval from the reading.
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 20.0).unwrap(), 30.0);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 21.0).unwrap(), 40.0);

    // Failed/missing reading: closes the open interval so the following good
    // reading adds nothing across the failure.
    assert!(eq.evaluate_at(&[], &mut state, 1, 22.0).is_err());
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 23.0).unwrap(), 40.0);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, 24.0).unwrap(), 50.0);
}

#[test]
fn derived_fuel_car_settings_follow_fuel_type() {
    use caruspex_record::{CarSetting, CarSettings};
    let petrol = CarSettings {
        engine_fuel: Some(1.0),
        ..CarSettings::default()
    };
    let diesel = CarSettings {
        engine_fuel: Some(2.0),
        ..CarSettings::default()
    };
    let unset = CarSettings::default();

    assert_eq!(CarSetting::AirFuelRatio.value(&petrol), Some(14.7));
    assert_eq!(CarSetting::FuelDensity.value(&petrol), Some(0.745));
    assert_eq!(CarSetting::FuelCO2.value(&petrol), Some(2.37));

    assert_eq!(CarSetting::AirFuelRatio.value(&diesel), Some(14.5));
    assert_eq!(CarSetting::FuelDensity.value(&diesel), Some(0.832));
    assert_eq!(CarSetting::FuelCO2.value(&diesel), Some(2.65));

    assert_eq!(CarSetting::AirFuelRatio.value(&unset), None);
    assert_eq!(CarSetting::FuelDensity.value(&unset), None);
    assert_eq!(CarSetting::FuelCO2.value(&unset), None);
}

#[test]
fn integral_gap_limit_follows_the_polling_cycle() {
    let eq = TorqueEquation::new("INTEGRAL(A)");
    // A configured cycle of 6 s: the gap limit is 18 s from the first interval.
    let mut state = EquationState::new();
    state.set_gap_limit(caruspex_record::gap_limit::gap_limit_for_cycle(6.0));
    assert_eq!(state.gap_limit(), 18.0);
    let mut t = 0.0;
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, t).unwrap(), 0.0);
    t += 6.0;
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, t).unwrap(), 60.0);
    // One missed reply: 12 s, within 18 s.
    t += 12.0;
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, t).unwrap(), 180.0);
    // A pause of 40 s adds nothing.
    t += 40.0;
    assert_eq!(eq.evaluate_at(&[10], &mut state, 1, t).unwrap(), 180.0);

    // A fast cycle of 0.2 s keeps the 5 s floor: a 3 s Bluetooth hiccup counts,
    // a pause of 6 s does not.
    let mut state = EquationState::new();
    assert_eq!(state.gap_limit(), 5.0);
    let mut t = 0.0;
    for _ in 0..10 {
        eq.evaluate_at(&[10], &mut state, 2, t).unwrap();
        t += 0.2;
    }
    let before = eq.evaluate_at(&[10], &mut state, 2, t).unwrap();
    t += 3.0;
    let after = eq.evaluate_at(&[10], &mut state, 2, t).unwrap();
    assert!(after > before, "{before} {after}");
    t += 6.0;
    let later = eq.evaluate_at(&[10], &mut state, 2, t).unwrap();
    assert_eq!(later, after);

    // A configured cycle of 15 s is capped: the limit is 30 s, not 45 s.
    let mut state = EquationState::new();
    state.set_gap_limit(caruspex_record::gap_limit::gap_limit_for_cycle(15.0));
    assert_eq!(state.gap_limit(), 30.0);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 3, 0.0).unwrap(), 0.0);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 3, 30.0).unwrap(), 300.0);
    assert_eq!(eq.evaluate_at(&[10], &mut state, 3, 61.0).unwrap(), 300.0);
}
