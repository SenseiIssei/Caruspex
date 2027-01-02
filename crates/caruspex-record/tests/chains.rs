use std::collections::{BTreeMap, HashMap};

use caruspex_record::{
    ChainStage, ChainTarget, CustomPid, EquationState, EquationValue, EquationValues, LocalHelper,
    OutsideConsumer, StageValues, TorqueEquation, USER_KEY_BASE, chains_in_cycles, check_cycles,
    dependency_cycle, detect_legacy_self_refs, imported_formulas_in_or_reading_loops,
};

#[derive(Default)]
struct TestValues {
    pids: HashMap<String, f64>,
    raw_pids: HashMap<String, f64>,
    spns: HashMap<u32, f64>,
    raw_spns: HashMap<u32, f64>,
    named: HashMap<String, f64>,
    raw_named: HashMap<String, f64>,
}

impl EquationValues for TestValues {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, name: &str) -> Option<EquationValue> {
        self.named.get(name).copied().map(EquationValue::Number)
    }
    fn by_pid(&self, pid: &str) -> Option<EquationValue> {
        self.pids
            .get(&pid.to_ascii_uppercase())
            .copied()
            .map(EquationValue::Number)
    }
    fn spn(&self, spn: u32) -> Option<EquationValue> {
        self.spns.get(&spn).copied().map(EquationValue::Number)
    }
    fn raw_pid(&self, pid: &str) -> Option<EquationValue> {
        self.raw_pids
            .get(&pid.to_ascii_uppercase())
            .copied()
            .map(EquationValue::Number)
    }
    fn raw_spn(&self, spn: u32) -> Option<EquationValue> {
        self.raw_spns.get(&spn).copied().map(EquationValue::Number)
    }
    fn raw_named(&self, name: &str) -> Option<EquationValue> {
        self.raw_named.get(name).copied().map(EquationValue::Number)
    }
}

fn custom(key: i32, name: &str, equation: &str) -> CustomPid {
    CustomPid {
        key,
        name: name.to_string(),
        short_name: name.to_string(),
        equation: equation.to_string(),
        ..CustomPid::default()
    }
}

#[test]
fn input_raw_and_spn_parse_and_evaluate() {
    let mut vals = TestValues::default();
    vals.raw_pids.insert("012F".into(), 42.0);
    vals.spns.insert(185, 8.5);
    vals.raw_spns.insert(185, 7.25);
    vals.raw_named.insert("Fuel level".into(), 39.0);

    let target = ChainTarget::StandardPid(0x2F);
    let helpers = HashMap::new();
    let stage_vals = StageValues::new(&vals, &target, Some(EquationValue::Number(50.0)), &helpers);

    let eq_input = TorqueEquation::new("INPUT() + 5");
    assert!(eq_input.ok());
    assert!(eq_input.uses_input());
    assert_eq!(eq_input.evaluate_with(&[], &stage_vals).unwrap(), 55.0);
    assert!(!stage_vals.substituted());

    let eq_raw_pid = TorqueEquation::new("RAW(012F) + RAW([012F])");
    assert!(eq_raw_pid.ok());
    assert_eq!(eq_raw_pid.raw_pid_refs(), vec!["012F".to_string()]);
    assert_eq!(eq_raw_pid.evaluate_with(&[], &stage_vals).unwrap(), 84.0);

    let eq_spn = TorqueEquation::new("spn{185} - RAW(spn{185})");
    assert!(eq_spn.ok());
    assert_eq!(eq_spn.spn_refs(), vec![185]);
    assert_eq!(eq_spn.raw_spn_refs(), vec![185]);
    assert!((eq_spn.evaluate_with(&[], &stage_vals).unwrap() - 1.25).abs() < 1e-9);

    let eq_raw_named = TorqueEquation::new("RAW(val{Fuel level})");
    assert!(eq_raw_named.ok());
    assert_eq!(eq_raw_named.evaluate_with(&[], &stage_vals).unwrap(), 39.0);
}

#[test]
fn legacy_self_ref_substitutes_input_without_touching_quotes_or_raw() {
    let mut vals = TestValues::default();
    vals.raw_pids.insert("012F".into(), 10.0);
    let target = ChainTarget::StandardPid(0x2F);
    let helpers = HashMap::new();
    let stage_vals = StageValues::new(&vals, &target, Some(EquationValue::Number(60.0)), &helpers);

    let eq = TorqueEquation::new("[012F] - RAW(012F)");
    assert_eq!(eq.evaluate_with(&[], &stage_vals).unwrap(), 50.0);
    assert!(stage_vals.substituted());

    let stage_quoted = ChainStage {
        id: "s1".into(),
        formula: "if(INPUT() gt 0, INPUT(), 0)".into(),
        ..ChainStage::default()
    };
    assert!(detect_legacy_self_refs(&target, &stage_quoted, &Default::default(), &[]).is_empty());

    let stage_text = ChainStage {
        id: "s2".into(),
        formula: "if(HAS(RAW(012F)), RAW(012F), 0)".into(),
        ..ChainStage::default()
    };
    assert!(detect_legacy_self_refs(&target, &stage_text, &Default::default(), &[]).is_empty());

    let stage_legacy = ChainStage {
        id: "s3".into(),
        formula: "SLEW(0.05:[2F])".into(),
        ..ChainStage::default()
    };
    let refs = detect_legacy_self_refs(&target, &stage_legacy, &Default::default(), &[]);
    assert_eq!(refs.len(), 1);
}

#[test]
fn exclusive_helper_allowed_but_outside_consumer_triggers_cycle() {
    let target = ChainTarget::StandardPid(0x2F);
    let helper = custom(USER_KEY_BASE, "FuelReference", "TMED(120:[012F])");
    let stage = ChainStage {
        id: "smooth".into(),
        formula: "INPUT() - val{FuelReference}".into(),
        ..ChainStage::default()
    };
    let mut chains = BTreeMap::new();
    chains.insert(target.clone(), vec![stage]);

    // Exclusive helper: no cycle, helper is in exclusive closure.
    let excl = check_cycles(&chains, std::slice::from_ref(&helper), &[]).unwrap();
    assert!(excl[&(target.key(), "smooth".into())].contains(&helper.key));

    // Outside consumer uses the helper: rejected as a cycle naming the outside user.
    let outside = vec![OutsideConsumer {
        key: helper.key,
        label: "Board tile".into(),
    }];
    let err = check_cycles(&chains, &[helper], &outside).unwrap_err();
    assert_eq!(err.outside_user.as_deref(), Some("Board tile"));
    assert!(err.path.iter().any(|p| p.contains("[012F]")));
    assert!(err.path.iter().any(|p| p.contains("FuelReference")));
}

#[test]
fn cross_pid_cycle_rejected_with_full_path_and_raw_does_not_cycle() {
    let mut chains = BTreeMap::new();
    chains.insert(
        ChainTarget::StandardPid(0x2F),
        vec![ChainStage {
            id: "a".into(),
            formula: "val{FuelRemaining} * 2".into(),
            ..ChainStage::default()
        }],
    );
    chains.insert(
        ChainTarget::Named("FuelRemaining".into()),
        vec![ChainStage {
            id: "b".into(),
            formula: "[012F] * 0.5".into(),
            ..ChainStage::default()
        }],
    );
    let err = check_cycles(&chains, &[], &[]).unwrap_err();
    assert!(err.path.len() >= 3);
    assert!(err.path.iter().any(|p| p.contains("[012F]")));
    assert!(err.path.iter().any(|p| p.contains("FuelRemaining")));

    // Using RAW(012F) breaks the cycle.
    chains.insert(
        ChainTarget::Named("FuelRemaining".into()),
        vec![ChainStage {
            id: "b".into(),
            formula: "RAW(012F) * 0.5".into(),
            ..ChainStage::default()
        }],
    );
    assert!(check_cycles(&chains, &[], &[]).is_ok());
}

#[test]
fn rewritten_smoothing_example_with_local_helpers_follows_fill() {
    let target = ChainTarget::StandardPid(0x2F);
    let stage = ChainStage {
        id: "smooth".into(),
        formula: "RESET(SLEW(0.05:INPUT()):val{FuelFillTime} gt 10)".into(),
        helpers: vec![
            LocalHelper {
                name: "FuelReference".into(),
                equation: "TMED(120:INPUT())".into(),
                keep_state: false,
            },
            LocalHelper {
                name: "FuelFillTime".into(),
                equation: "RESET(TOT(0:1):if HAS(INPUT()) then (if INPUT() - val{FuelReference} gt 25 then 0 else 1) else 1)".into(),
                keep_state: false,
            },
        ],
        ..ChainStage::default()
    };
    assert!(detect_legacy_self_refs(&target, &stage, &Default::default(), &[]).is_empty());

    let eq_ref = TorqueEquation::new(&stage.helpers[0].equation);
    let eq_fill = TorqueEquation::new(&stage.helpers[1].equation);
    let eq_smooth = TorqueEquation::new(&stage.formula);
    assert!(eq_ref.ok() && eq_fill.ok() && eq_smooth.ok());

    let empty = TestValues::default();
    let mut state = EquationState::new();
    let mut last_smooth = 0.0;
    // Steady at 20% for 30 seconds, then jump to 80% (fill) for 15 seconds.
    for sec in 0..=45 {
        let input = if sec < 30 { 20.0 } else { 80.0 };
        let mut locals = HashMap::new();
        let r = {
            let sv0 =
                StageValues::new(&empty, &target, Some(EquationValue::Number(input)), &locals);
            let v = eq_ref
                .value(&[], &sv0, Some(&mut state), 1001, sec as f64)
                .unwrap();
            assert!(!sv0.substituted());
            v
        };
        locals.insert("fuelreference".into(), r);
        let f = {
            let sv1 =
                StageValues::new(&empty, &target, Some(EquationValue::Number(input)), &locals);
            let v = eq_fill
                .value(&[], &sv1, Some(&mut state), 1002, sec as f64)
                .unwrap();
            assert!(!sv1.substituted());
            v
        };
        locals.insert("fuelfilltime".into(), f);
        let s = {
            let sv2 =
                StageValues::new(&empty, &target, Some(EquationValue::Number(input)), &locals);
            let v = eq_smooth
                .value(&[], &sv2, Some(&mut state), 1003, sec as f64)
                .unwrap();
            assert!(!sv2.substituted());
            v
        };
        last_smooth = s.number().unwrap();
    }
    assert!((last_smooth - 80.0).abs() < 1e-6, "got {last_smooth}");
}

#[test]
fn source_stage_unit_conversion_handles_volume_distance_temp_economy_and_rejects_mismatch() {
    use caruspex_record::convert_stage_unit;

    let litres = convert_stage_unit(10.0, "gal", "l").unwrap();
    assert!((litres - 37.854_117_84).abs() < 1e-6);

    let km = convert_stage_unit(100.0, "mi", "km").unwrap();
    assert!((km - 160.9344).abs() < 1e-6);

    let celsius = convert_stage_unit(212.0, "°F", "°C").unwrap();
    assert!((celsius - 100.0).abs() < 1e-6);

    let kml = convert_stage_unit(10.0, "l/100 km", "km/l").unwrap();
    assert!((kml - 10.0).abs() < 1e-6);

    let kml_mpg = convert_stage_unit(23.521_458, "mpg", "km/l").unwrap();
    assert!((kml_mpg - 10.0).abs() < 1e-3);

    // Same or empty unit passes through unchanged.
    assert_eq!(convert_stage_unit(42.0, "", "l"), Some(42.0));
    assert_eq!(convert_stage_unit(42.0, "km", "km"), Some(42.0));

    // Incompatible units return None.
    assert_eq!(convert_stage_unit(10.0, "°C", "km"), None);
}

fn formula_chain(formula: &str) -> Vec<ChainStage> {
    vec![ChainStage {
        id: "a".into(),
        formula: formula.into(),
        ..ChainStage::default()
    }]
}

#[test]
fn formulas_that_name_each_other_do_not_block_a_chain_without_them() {
    let pool = [
        custom(USER_KEY_BASE, "Aa", "val{Bb}+1"),
        custom(USER_KEY_BASE + 1, "Bb", "val{Aa}+1"),
        custom(USER_KEY_BASE + 2, "Oil", "val{Oil}*2"),
    ];
    let mut chains = BTreeMap::new();
    assert!(check_cycles(&chains, &pool, &[]).is_ok());
    let level = ChainTarget::StandardPid(0x2F);
    chains.insert(level.clone(), formula_chain("INPUT() * 2"));
    assert!(check_cycles(&chains, &pool, &[]).is_ok());

    // A chain that does use them hears of it, but it is not what goes round.
    let speed = ChainTarget::StandardPid(0x0D);
    chains.insert(speed.clone(), formula_chain("INPUT() + val{Aa}"));
    let err = check_cycles(&chains, &pool, &[]).unwrap_err();
    assert_eq!(err.to_string(), "val{Aa} -> val{Bb} -> val{Aa}");
    assert!(chains_in_cycles(&chains, &pool).0.is_empty());

    // Two cycles of chains: all four stop, the first chain goes on.
    for (target, formula) in [
        (0x0C, "[0104]"),
        (0x04, "[010C]"),
        (0x05, "[010F]"),
        (0x0F, "[0105]"),
    ] {
        chains.insert(ChainTarget::StandardPid(target), formula_chain(formula));
    }
    let (blocked, first) = chains_in_cycles(&chains, &pool);
    assert_eq!(blocked.len(), 4);
    assert!(!blocked.contains(&level) && !blocked.contains(&speed));
    assert!(first.is_some());
}

#[test]
fn a_long_row_of_formulas_does_not_use_up_the_stack() {
    let n = 20_000;
    let pool: Vec<CustomPid> = (0..n)
        .map(|k| {
            custom(
                USER_KEY_BASE + k,
                &format!("v{k}"),
                &format!("val{{v{}}}", k + 1),
            )
        })
        .collect();
    let mut chains = BTreeMap::new();
    chains.insert(ChainTarget::StandardPid(0x2F), formula_chain("val{v0}"));
    assert!(check_cycles(&chains, &pool, &[]).is_ok());
}

#[test]
fn two_imported_formulas_that_name_each_other_are_a_loop() {
    let pool = [
        custom(USER_KEY_BASE, "Loop A", "val{Loop B}+1"),
        custom(USER_KEY_BASE + 1, "Loop B", "val{Loop A}+1"),
    ];
    let chains = BTreeMap::new();
    let cycle = dependency_cycle(&chains, &pool).expect("loop");
    assert_eq!(
        cycle.to_string(),
        "val{Loop A} -> val{Loop B} -> val{Loop A}"
    );
    assert!(check_cycles(&chains, &pool, &[]).is_ok());
}

#[test]
fn formulas_that_do_not_loop_are_accepted() {
    let pool = [
        custom(USER_KEY_BASE, "A", "val{B}+1"),
        custom(USER_KEY_BASE + 1, "B", "[010C]"),
    ];
    assert!(dependency_cycle(&BTreeMap::new(), &pool).is_none());
}

#[test]
fn an_unrelated_formula_loop_does_not_hide_a_loop_that_a_chain_uses() {
    let pool = [
        custom(USER_KEY_BASE, "A", "val{B}+1"),
        custom(USER_KEY_BASE + 1, "B", "val{A}+1"),
        custom(USER_KEY_BASE + 2, "C", "val{D}+1"),
        custom(USER_KEY_BASE + 3, "D", "val{C}+1"),
    ];
    let mut chains = BTreeMap::new();
    chains.insert(ChainTarget::StandardPid(0x2F), formula_chain("7"));
    assert!(check_cycles(&chains, &pool, &[]).is_ok());
    let (blocked, warning) = chains_in_cycles(&chains, &pool);
    assert!(blocked.is_empty());
    assert!(warning.is_none());
    assert!(dependency_cycle(&chains, &pool).is_some());

    // A chain that reads a formula loop still hears of it.
    let speed = ChainTarget::StandardPid(0x0D);
    chains.insert(speed.clone(), formula_chain("val{C}"));
    let err = check_cycles(&chains, &pool, &[]).unwrap_err();
    assert_eq!(err.to_string(), "val{C} -> val{D} -> val{C}");
    let warning = chains_in_cycles(&chains, &pool).1.expect("chain warning");
    assert_eq!(warning.to_string(), "val{C} -> val{D} -> val{C}");

    let low = ChainTarget::StandardPid(0x05);
    let high = ChainTarget::StandardPid(0x0F);
    chains.insert(low.clone(), formula_chain("[010F]"));
    chains.insert(high.clone(), formula_chain("[0105]"));
    let (blocked, warning) = chains_in_cycles(&chains, &pool);
    assert_eq!(blocked.into_iter().collect::<Vec<_>>(), vec![low, high]);
    let warning = warning.expect("chain warning").to_string();
    assert!(
        !warning.contains("val{A}") && !warning.contains("val{B}"),
        "{warning}"
    );
}

#[test]
fn imported_loop_members_and_their_readers_are_left_out() {
    let mut pool = Vec::new();
    for k in 0..200 {
        pool.push(custom(USER_KEY_BASE + k, &format!("Good {k}"), "[010C]"));
    }
    pool.push(custom(USER_KEY_BASE + 200, "Loop A", "val{Loop B}+1"));
    pool.push(custom(USER_KEY_BASE + 201, "Loop B", "val{Loop A}+1"));
    pool.push(custom(USER_KEY_BASE + 202, "Reads Loop", "val{Loop A}+2"));
    let imported: std::collections::BTreeSet<i32> = pool.iter().map(|p| p.key).collect();
    let skipped = imported_formulas_in_or_reading_loops(&BTreeMap::new(), &pool, &imported);
    let names: Vec<&str> = skipped.iter().map(|(_, name, _)| name.as_str()).collect();
    assert_eq!(names, vec!["Loop A", "Loop B", "Reads Loop"], "{skipped:?}");
    assert!(
        skipped.iter().all(|(_, _, path)| !path.is_empty()),
        "{skipped:?}"
    );
}
