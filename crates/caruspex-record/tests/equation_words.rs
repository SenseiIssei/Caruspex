//! Conditions, comparisons, texts and missing values in equations, and the
//! functions over time that hold, capture, start again and go on after a break.

use caruspex_record::{
    EquationFault, EquationState, EquationValue, EquationValues, TorqueEquation, parse_torque_csv,
};

/// `Speed` is 0, `RPM` 800, `Gear` "P", `Gone` has nothing in this round.
struct Car;

impl EquationValues for Car {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, name: &str) -> Option<EquationValue> {
        match name {
            "Speed" => Some(EquationValue::Number(0.0)),
            "RPM" => Some(EquationValue::Number(800.0)),
            "Gear" | "then" => Some(EquationValue::Text {
                text: "P".into(),
                number: None,
                from_label: false,
            }),
            _ => None,
        }
    }
    fn by_pid(&self, pid: &str) -> Option<EquationValue> {
        (pid == "2F").then_some(EquationValue::Number(40.0))
    }
    fn knows(&self, reference: &str) -> bool {
        reference == "Gone"
    }
}

fn run(equation: &str, data: &[u8]) -> Result<EquationValue, EquationFault> {
    let eq = TorqueEquation::new(equation);
    assert!(eq.ok(), "{equation}: {}", eq.error());
    eq.value(data, &Car, None, 1, 0.0)
}

#[track_caller]
fn number(equation: &str, data: &[u8], expected: f64) {
    assert_eq!(
        run(equation, data),
        Ok(EquationValue::Number(expected)),
        "{equation}"
    );
}

#[track_caller]
fn text(equation: &str, expected: &str) {
    match run(equation, &[1, 2, 3]) {
        Ok(EquationValue::Text { text, .. }) => assert_eq!(text, expected, "{equation}"),
        other => panic!("{equation}: {other:?}"),
    }
}

#[track_caller]
fn missing(equation: &str) {
    let got = run(equation, &[1, 2, 3]);
    assert!(
        matches!(got, Err(EquationFault::Missing(_))),
        "{equation}: {got:?}"
    );
}

#[track_caller]
fn invalid(equation: &str) {
    let got = run(equation, &[1, 2, 3]);
    assert!(
        matches!(got, Err(EquationFault::Invalid(_))),
        "{equation}: {got:?}"
    );
}

#[test]
fn comparisons_and_their_order_of_precedence() {
    for (equation, expected) in [
        ("A lt B", 1.0),
        ("A LE 1", 1.0),
        ("A gt B", 0.0),
        ("B Ge 3", 0.0),
        ("A eq 1", 1.0),
        ("A ne 1", 0.0),
        ("0.1+0.2 eq 0.3", 0.0), // exact, no tolerance
        ("2 lt 10", 1.0),
        ("A + 1 lt B and not C gt 0", 0.0),
        ("A + 1 eq B and not C lt 0", 1.0),
        ("1 or 0 and 0", 1.0), // and before or
        ("(1 or 0) and 0", 0.0),
        ("not 0 and 0", 0.0),
        ("not not 5", 1.0),
        ("not A eq 1", 0.0), // not (A eq 1)
        ("A<1 eq 2", 1.0),   // < stays the shift
        ("C&1 eq 1", 1.0),
        ("2^2 eq 4", 1.0),
        ("(1 lt 2) lt 3", 1.0),
    ] {
        number(equation, &[1, 2, 3], expected);
    }
    for broken in ["A lt B lt C", "A eq", "A and", "or A", "A not B", "not"] {
        assert!(!TorqueEquation::new(broken).ok(), "{broken}");
    }
}

#[test]
fn an_if_takes_one_branch() {
    number("if A gt 0 then 5 else 6", &[1], 5.0);
    number("IF A GT 0 THEN 5 ELSE 6", &[0], 6.0);
    number("if A then 1 else 2 + 3", &[0], 5.0);
    number("1 + if A then 1 else 2", &[0], 3.0);
    number("(if A then 1 else 2) + 3", &[1], 4.0);
    // The branch that is not taken is not worked out.
    number("if A gt 0 then B/A else 0", &[0, 4], 0.0);
    number("0 and 1/0", &[], 0.0);
    number("1 or 1/0", &[], 1.0);
    let nested = "if val{RPM} lt 1 then 'Off' else if val{Speed} lt 5 then 'Idle' else 'Moving'";
    text(nested, "Idle");
    text("if A then if B lt 0 then 'a' else 'b' else 'c'", "b");
    // Without else and not met there is nothing, not an empty text.
    missing("if val{Speed} gt 0 then 5/val{Speed}");
    text("if 0 then 'x' else ''", "");
    // As an argument, and with a name that looks like a word.
    number("MAX(if A then 7 else 1:3)", &[1], 7.0);
    text("if val{then} eq 'P' then 'park' else 'then'", "park");
    for broken in ["if A", "if A then", "if (A gt 0)", "if A then 1 else"] {
        assert!(!TorqueEquation::new(broken).ok(), "{broken}");
    }
}

#[test]
fn the_words_stay_byte_names_where_an_operand_is_due() {
    // IF is byte 26 + 8*26 + 5, LT 26 + 11*26 + 19 and so on.
    let mut data = vec![0u8; 26 + 26 * 26];
    for name in ["IF", "LT", "GT", "OR", "EQ", "NE", "LE", "GE"] {
        let at = TorqueEquation::byte_index(name).unwrap();
        data[at] = 9;
        number(name, &data, 9.0);
        number(&format!("{name}+1"), &data, 10.0);
        data[at] = 0;
    }
    data[TorqueEquation::byte_index("LT").unwrap()] = 4;
    number("LT lt 5", &data, 1.0);
    number("LT LT LT", &data, 0.0);
    data[TorqueEquation::byte_index("IF").unwrap()] = 3;
    number("if IF gt 2 then IF else 0", &data, 3.0);
    number("if LT eq 4 then IF else if A then 1 else 2", &data, 3.0);
    number(
        "if 0 then IF gt 2 else if IF lt 5 then 6 else 2",
        &data,
        6.0,
    );
    number("if if IF gt 2 then 1 else 0 then 8 else 9", &data, 8.0);
    number("if LT gt 3 then 8 else 9", &data, 8.0);
    number("MAX(IF:if A then 1 else 2)", &data, 3.0);
}

#[test]
fn texts() {
    text("'OK'", "OK");
    text("LOOKUP(A:'???':1='ON':2='OFF')", "ON");
    text("LOOKUP(C:'???':1='ON':2='OFF')", "???");
    number("LOOKUP(A::1='ON') eq 'ON'", &[1], 1.0);
    number("LOOKUP(val{Gear}:0:'P'=1:'R'=2)", &[], 1.0);
    // The number of a quoted result stays the input, as in Torque.
    number("LOOKUP(A::1='ON')*2", &[1], 2.0);
    number("'2' gt '10'", &[], 1.0);
    number("'a' eq 'A'", &[], 0.0);
    number("LOWER(val{Gear}) eq 'p'", &[], 1.0);
    text("UPPER('grün')", "GRÜN");
    number("LEN('grün')", &[], 4.0);
    text("CONCAT('Gear ':val{Gear})", "Gear P");
    text("CONCAT(A:STR(0.5))", "10.5");
    text("CONCAT('Gear ':val{Gear}:' of ':B)", "Gear P of 2");
    assert!(!TorqueEquation::new("CONCAT('a')").ok());
    number("CONTAINS('abc':'bc')", &[], 1.0);
    number("CONTAINS('abc':'x')", &[], 0.0);
    number("NUM('-1.5')+1", &[], -0.5);
    text("' [2F] val{x} '", " [2F] val{x} ");
    for wrong in [
        "1 lt '2'",
        "'a'+1",
        "NUM('a')",
        "LEN(5)",
        "LOWER(5)",
        "if 'a' then 1 else 2",
        "not 'a'",
        "1/0",
        "INT16('a':1)",
    ] {
        invalid(wrong);
    }
    assert!(!TorqueEquation::new("'open").ok());
    // It cannot grow without end.
    let long = "x".repeat(600);
    invalid(&format!("CONCAT('{long}':'{long}')"));
    // The number alone, for whoever asks only for that.
    assert!(TorqueEquation::new("'a'").evaluate(&[]).is_err());
}

#[test]
fn missing_values() {
    missing("val{Gone}");
    missing("val{Gone} lt 5");
    missing("val{Gone} and 1");
    missing("not val{Gone}");
    missing("if val{Gone} gt 1 then 1 else 2");
    number("0 and val{Gone}", &[], 0.0);
    number("COALESCE(val{Gone}:[2F])", &[], 40.0);
    number("COALESCE([2F]:1/0)", &[], 40.0); // the second only when needed
    number("COALESCE(val{Gone}:val{Never}:3:1/0)", &[], 3.0);
    missing("COALESCE(val{Gone}:val{Never})");
    number("HAS(val{Gone})", &[], 0.0);
    number("HAS(val{Speed})", &[], 1.0);
    number("COALESCE(C:7)", &[1], 7.0); // a byte the answer does not have
    number("COALESCE(if 0 then 1:8)", &[], 8.0);
    invalid("COALESCE(1/0:3)"); // wrong is not missing
    // The message tells a wrong name from a value without an answer.
    let why = |e: &str| run(e, &[]).unwrap_err().into_reason();
    assert!(why("val{Gone}").contains("Gone"));
    assert_ne!(
        why("val{Gone}").split(':').next(),
        why("val{Never}").split(':').next()
    );
}

/// Runs the equation over these bytes, a second apart.
fn over_time(equation: &str, rows: &[&[u8]]) -> Vec<f64> {
    let eq = TorqueEquation::new(equation);
    assert!(eq.ok(), "{equation}: {}", eq.error());
    let mut state = EquationState::new();
    rows.iter()
        .enumerate()
        .map(|(i, data)| eq.evaluate_at(data, &mut state, 1, i as f64).unwrap())
        .collect()
}

#[test]
fn the_median_ignores_a_spike() {
    let rows: [&[u8]; 6] = [&[10], &[10], &[200], &[12], &[14], &[14]];
    assert_eq!(
        over_time("TMED(0:A)", &rows),
        [10.0, 10.0, 10.0, 11.0, 12.0, 13.0]
    );
    // The last two seconds, both ends included.
    assert_eq!(
        over_time("TMED(2:A)", &rows),
        [10.0, 10.0, 10.0, 12.0, 14.0, 14.0]
    );
}

#[test]
fn hold_latch_and_reset() {
    let rows: [&[u8]; 6] = [&[5, 0], &[6, 0], &[99, 1], &[98, 1], &[7, 0], &[8, 0]];
    assert_eq!(
        over_time("HOLD(A:B)", &rows),
        [5.0, 6.0, 6.0, 6.0, 7.0, 8.0]
    );
    assert_eq!(
        over_time("LATCH(A:B)", &rows[2..]),
        [99.0, 98.0, 98.0, 98.0]
    );
    // As long as there is nothing to give back, there is no value.
    for (equation, data) in [("LATCH(A:B)", [5, 0]), ("HOLD(A:B)", [5, 1])] {
        let mut state = EquationState::new();
        let got = TorqueEquation::new(equation).value(&data, &Car, Some(&mut state), 1, 0.0);
        assert!(matches!(got, Err(EquationFault::Missing(_))), "{equation}");
        assert!(state.is_empty());
    }
    assert_eq!(
        over_time("RESET(TOT(0:1):B)", &rows),
        [0.0, 1.0, 0.0, 0.0, 1.0, 2.0]
    );
    // The jump of a smoothed value, and only what is wrapped starts again.
    assert_eq!(
        over_time("RESET(SLEW(1:A):B)+TOT(0:1)*1000", &rows[..4]),
        [5.0, 1006.0, 2099.0, 3098.0]
    );
    // A held expression stands still inside as well.
    assert_eq!(
        over_time("HOLD(TOT(0:1):B)", &rows),
        [0.0, 1.0, 1.0, 1.0, 4.0, 5.0]
    );
    // A bad reading is bridged.
    let eq = TorqueEquation::new("HOLD(B:not HAS(B))");
    let mut state = EquationState::new();
    assert_eq!(eq.evaluate_at(&[0, 7], &mut state, 1, 0.0), Ok(7.0));
    assert_eq!(eq.evaluate_at(&[0], &mut state, 1, 1.0), Ok(7.0));
}

const OVER_TIME: &[&str] = &[
    "AVG(3:A)",
    "RAVG(A)",
    "TAVG(10:A)",
    "EWMAF(0.3:A)",
    "RDLY(2:A)",
    "TDLY(2:A)",
    "TOT(0:A)",
    "TOT(4:A)",
    "INTEGRAL(A)",
    "RATE(A)",
    "RMIN(A)",
    "RMIN(3:A)",
    "RMAX(A)",
    "RMAX(3:A)",
    "SLEW(2:A)",
    "TMED(3:A)",
    "TMED(0:A)",
    "HOLD(A:B)",
    "LATCH(A:B lt 1)",
];

#[test]
fn kept_state_goes_on_where_it_was() {
    let rows: [[u8; 2]; 6] = [[3, 0], [0, 0], [9, 1], [4, 0], [0, 0], [6, 1]];
    for equation in OVER_TIME {
        let eq = TorqueEquation::new(equation);
        let mut whole = EquationState::new();
        for (i, row) in rows[..3].iter().enumerate() {
            eq.evaluate_at(row, &mut whole, 1, i as f64).unwrap();
        }
        let kept = whole.save(1, 2.0).unwrap();
        // Another start of the app: another clock, another key.
        let mut again = EquationState::new();
        assert!(again.restore(77, &kept, 1002.0, 0.0), "{equation}: {kept}");
        assert_eq!(again.save(77, 1002.0).unwrap(), kept, "{equation}");
        for (i, row) in rows.iter().enumerate().skip(3) {
            let a = eq.evaluate_at(row, &mut whole, 1, i as f64).unwrap();
            let b = eq
                .evaluate_at(row, &mut again, 77, 1000.0 + i as f64)
                .unwrap();
            assert!((a - b).abs() < 1e-6, "{equation} row {i}: {a} and {b}");
        }
    }
}

#[test]
fn a_break_is_no_time_that_counts() {
    // An hour without the car: the total, the integral and the smoothed
    // value stand where they were, a window is empty.
    for (equation, expected) in [
        ("TOT(0:A)", 2.0),
        ("INTEGRAL(A)", 4.0),
        ("SLEW(0.5:A)", 2.0),
        ("TMED(60:A)", 50.0),
        ("TMED(0:A)", 2.0),
        ("RMAX(60:A)", 50.0),
        ("RMIN(A)", 2.0),
        ("LATCH(A:A lt 9)", 2.0),
    ] {
        let eq = TorqueEquation::new(equation);
        let mut state = EquationState::new();
        for t in 0..3 {
            eq.evaluate_at(&[2], &mut state, 1, f64::from(t)).unwrap();
        }
        let kept = state.save(1, 2.0).unwrap();
        let mut later = EquationState::new();
        assert!(later.restore(1, &kept, 5.0, 3600.0));
        let got = eq.evaluate_at(&[50], &mut later, 1, 5.0).unwrap();
        assert_eq!(got, expected, "{equation}");
    }
}

#[test]
fn a_kept_text_survives_and_a_damaged_line_is_refused() {
    let eq = TorqueEquation::new("LATCH(LOOKUP(A::1='läuft; ja'):A)");
    let mut state = EquationState::new();
    let value = |state: &mut EquationState, data: &[u8]| eq.value(data, &Car, Some(state), 1, 0.0);
    let first = value(&mut state, &[1]);
    let kept = state.save(1, 0.0).unwrap();
    let mut again = EquationState::new();
    assert!(again.restore(1, &kept, 0.0, 0.0));
    assert_eq!(value(&mut again, &[0]), first);

    for damaged in [
        "",
        "x",
        "0",
        "0 Z 1",
        "0 S",
        "0 S 1 2",
        "0 S inf",
        "0 S NaN",
        "0 C 1",
        "0 O 1 2",
        "0 L",
        "0 L zz",
        "0 L xf",
        "0 L xff",
        "0 L xäöü",
        "0 K 1\nrubbish",
        "-1 K 1",
        "0 D",
    ] {
        let mut state = EquationState::new();
        assert!(!state.restore(1, damaged, 0.0, 0.0), "{damaged:?}");
        assert!(state.is_empty());
    }
    // A state of another equation at the same node does no harm.
    let mut other = EquationState::new();
    assert!(other.restore(1, "1 S 5", 0.0, 0.0));
    let eq = TorqueEquation::new("RAVG(A)");
    assert_eq!(eq.evaluate_at(&[4], &mut other, 1, 0.0), Ok(4.0));
}

#[test]
fn deep_nesting_ends_with_a_message() {
    let chain = format!("{}0", "if A then 1 else ".repeat(500));
    assert!(!TorqueEquation::new(&chain).ok());
    assert!(!TorqueEquation::new(&format!("{}A", "not ".repeat(5000))).ok());
    let fits = format!("{}7", "if A then 1 else ".repeat(20));
    number(&fits, &[0], 7.0);
}

#[test]
fn a_derived_value_may_be_a_status() {
    let csv = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
        State,S,,if val{RPM} lt 1 then 'Off' else 'On',0,1,,\n\
        Fixed,F,,if 1 then 'a' else 'b',0,1,,\n";
    let (pids, errors) = parse_torque_csv(csv, 0);
    // Without another value it has nothing to be worked out from.
    assert_eq!(pids.len(), 1, "{errors:?}");
    assert_eq!(errors.len(), 1);
}

/// The examples of the wish itself (issue 421), as they are written there.
#[test]
fn the_examples_of_the_wish() {
    struct Moving(f64);
    impl EquationValues for Moving {
        fn baro_psi(&self) -> Option<f64> {
            None
        }
        fn named(&self, name: &str) -> Option<EquationValue> {
            let value = match name {
                "Oil pressure" => 0.3,
                "Fuel rate" => 6.0,
                "Speed" => self.0,
                _ => return None,
            };
            Some(EquationValue::Number(value))
        }
        fn by_pid(&self, pid: &str) -> Option<EquationValue> {
            let value = match pid {
                "0C" => 900.0,
                "0D" => self.0,
                "2F" => 40.0,
                _ => return None,
            };
            Some(EquationValue::Number(value))
        }
        fn knows(&self, reference: &str) -> bool {
            reference == "Fuel level"
        }
    }
    let at = |speed: f64, equation: &str| {
        let eq = TorqueEquation::new(equation);
        assert!(eq.ok(), "{equation}: {}", eq.error());
        eq.value(&[], &Moving(speed), None, 1, 0.0).unwrap()
    };
    let number = EquationValue::Number;
    let low = "if val{Oil pressure} lt 0.5 and [0C] gt 500 then";
    assert_eq!(at(0.0, &format!("{low} 1 else 0")), number(1.0));
    assert!(matches!(
        at(0.0, &format!("{low} 'LOW' else 'OK'")),
        EquationValue::Text { text, .. } if text == "LOW"
    ));
    let guard = "if [0D] gt 0 then val{Fuel rate}/[0D] else 0";
    assert_eq!(at(0.0, guard), number(0.0));
    assert_eq!(at(3.0, guard), number(2.0));
    assert_eq!(at(0.0, "COALESCE(val{Fuel level}:[2F])"), number(40.0));

    let rate = TorqueEquation::new("SLEW(if val{Speed} lt 1 then 0 else 0.05:A)");
    assert!(rate.ok(), "{}", rate.error());
    let mut state = EquationState::new();
    let mut reading = |level: u8, speed: f64, now: f64| match rate.value(
        &[level],
        &Moving(speed),
        Some(&mut state),
        1,
        now,
    ) {
        Ok(EquationValue::Number(n)) => n,
        other => panic!("{other:?}"),
    };
    assert_eq!(reading(50, 0.0, 0.0), 50.0);
    assert_eq!(reading(60, 0.0, 10.0), 50.0); // standing: it stays
    assert!((reading(60, 30.0, 20.0) - 50.5).abs() < 1e-9);
}
