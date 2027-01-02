// The own values of a car: switched off, read along as a source, and in place
// of a standard PID. Against the demo car.
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use caruspex_demo::{DemoOptions, DemoTransport};
use caruspex_record::{CustomPid, USER_KEY_BASE};

use super::own_values::{OwnValues, WorkerChainStage};
use super::tests::Collect;
use super::*;

const OIL: i32 = USER_KEY_BASE;
const TWICE: i32 = USER_KEY_BASE + 1;
const DEEPER: i32 = USER_KEY_BASE + 2;
const SILENT: i32 = USER_KEY_BASE + 3;

fn pid(key: i32, name: &str, request: &str, equation: &str) -> CustomPid {
    CustomPid {
        key,
        name: name.into(),
        request: request.into(),
        header: if request.is_empty() { "" } else { "7E0" }.into(),
        equation: equation.into(),
        unit: "%".into(),
        ..CustomPid::default()
    }
}

fn worker() -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    *worker.user_pids.lock().unwrap() = vec![
        pid(OIL, "Oil level", "221001", "A*100/255"),
        pid(TWICE, "Twice", "", "2*val{Oil level}"),
        pid(DEEPER, "Deeper", "", "val{Twice}+1"),
        pid(SILENT, "Silent", "22FFF1", "A"),
    ];
    worker.handle(Job::OpenTransport {
        transport: Box::new(DemoTransport::new(DemoOptions {
            latency_scale: 0.0,
            engine_start_seconds: 0.0,
            ..DemoOptions::default()
        })),
        protocol_order: "6".into(),
    });
    sink.take();
    (worker, sink)
}

fn stand_in(key: i32, enabled: bool) -> WorkerChainStage {
    WorkerChainStage {
        id: "stand-in".into(),
        key,
        enabled,
        ..WorkerChainStage::default()
    }
}

fn off(keys: &[i32]) -> OwnValues {
    OwnValues {
        off: keys.iter().copied().collect(),
        ..OwnValues::default()
    }
}

/// The rows of `ticks` rounds, by key.
fn rows(worker: &mut Worker, sink: &Collect, ticks: usize) -> Vec<(i64, f64, String)> {
    for _ in 0..ticks {
        worker.poll_tick();
    }
    worker.send_waiting();
    Collect::live_rows(&sink.take())
        .iter()
        .filter(|r| {
            // Rows that say a standard PID is gone (the blank marker) are no
            // readings. Every numeric row stays, a real 0 too.
            let gone = r["text"].as_str() == Some("\u{a0}")
                && r["reason"]
                    .as_str()
                    .is_some_and(|reason| !reason.is_empty())
                && r["pid"]
                    .as_i64()
                    .is_some_and(|pid| (0..0x100).contains(&pid));
            !gone
        })
        .map(|r| {
            (
                r["pid"].as_i64().unwrap(),
                r["value"].as_f64().unwrap(),
                r["reason"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

/// What the car sends over this time, once a second as a real one would: a
/// longer gap than the trip computer allows is not counted.
fn drive(worker: &mut Worker, readings: &[(i32, f64)], from: f64, to: f64) {
    let mut time = from;
    while time <= to {
        let rows: Vec<crate::rows::LiveRow> = readings
            .iter()
            .map(|&(pid, value)| crate::rows::LiveRow {
                pid,
                value,
                time,
                ..Default::default()
            })
            .collect();
        worker.feed_fuel_economy(&rows);
        time += 1.0;
    }
}

/// Puts these formulas in place as the chain of a target, one stage each.
fn set_chain(worker: &mut Worker, target: &str, formulas: &[&str]) {
    let stages = formulas
        .iter()
        .enumerate()
        .map(|(i, formula)| stage(i, formula));
    let mut own = worker.own.clone();
    own.chains.insert(target.to_string(), stages.collect());
    worker.handle(Job::SetOwnValues(own));
}

fn stage(number: usize, formula: &str) -> WorkerChainStage {
    WorkerChainStage {
        id: format!("s{number}"),
        owner: "user".into(),
        formula: formula.into(),
        enabled: true,
        ..WorkerChainStage::default()
    }
}

fn of(rows: &[(i64, f64, String)], key: i32) -> Option<&(i64, f64, String)> {
    rows.iter().find(|r| r.0 == i64::from(key))
}

#[test]
fn a_derived_value_brings_its_sources_along() {
    let (mut worker, sink) = worker();
    worker.handle(Job::StartLive(Vec::new()));
    worker.handle(Job::StartCustomPoll(vec![DEEPER]));
    let seen = rows(&mut worker, &sink, 1);
    let value = of(&seen, DEEPER).expect("worked out").1;
    assert!(value > 1.0, "{seen:?}");
    // The sources were not asked for, so they are not shown.
    assert!(of(&seen, OIL).is_none() && of(&seen, TWICE).is_none());
    // The single question of a quiet car brings them along as well.
    worker.probe_quiet_car();
    worker.send_waiting();
    let events = sink.take();
    assert!(
        Collect::live_rows(&events)
            .iter()
            .any(|r| r["pid"] == DEEPER)
    );
}

#[test]
fn a_value_that_is_off_is_not_asked_and_its_derived_value_says_so() {
    let (mut worker, sink) = worker();
    worker.handle(Job::SetOwnValues(off(&[OIL])));
    worker.handle(Job::StartLive(Vec::new()));
    worker.handle(Job::StartCustomPoll(vec![OIL, DEEPER]));
    let seen = rows(&mut worker, &sink, 1);
    assert!(of(&seen, OIL).is_none(), "{seen:?}");
    let reason = &of(&seen, DEEPER).expect("shown as missing").2;
    assert!(reason.contains("Oil level"), "{reason}");
    // Switched on again it goes on by itself.
    worker.handle(Job::SetOwnValues(OwnValues::default()));
    let seen = rows(&mut worker, &sink, 1);
    assert!(of(&seen, OIL).is_some());
    assert!(of(&seen, DEEPER).unwrap().2.is_empty());
}

#[test]
fn with_everything_off_the_car_does_not_count_as_quiet() {
    let (mut worker, sink) = worker();
    worker.handle(Job::SetOwnValues(off(&[OIL])));
    worker.handle(Job::StartLive(Vec::new()));
    worker.handle(Job::StartCustomPoll(vec![OIL]));
    assert!(rows(&mut worker, &sink, 30).is_empty());
    assert!(!worker.car_is_quiet());
}

#[test]
fn an_own_value_stands_in_for_a_missing_standard_pid() {
    let (mut worker, sink) = worker();
    worker.supported.remove(&0x2F);
    assert!(!worker.supported.is_empty());
    worker.handle(Job::SetOwnValues(OwnValues {
        chains: [
            ("pid:012F".into(), vec![stand_in(TWICE, true)]),
            ("pid:010C".into(), vec![stand_in(OIL, false)]),
        ]
        .into(),
        ..OwnValues::default()
    }));
    let events = sink.take();
    // Only the missing one is new to the pages, and its tile is filled.
    let told = Collect::named(&events, "stand_ins");
    assert_eq!(told[0]["pids"], json!([0x2F]));
    let tile = &Collect::live_rows(&events)[0];
    assert_eq!(tile["pid"], 0x2F);
    assert_eq!(tile["unit"], "%");

    worker.handle(Job::StartLive(vec![0x0C, 0x2F]));
    worker.handle(Job::StartCustomPoll(Vec::new()));
    let seen = rows(&mut worker, &sink, 2);
    assert!(of(&seen, 0x2F).is_some(), "{seen:?}");
    // The engine speed is there, so it stays the one of the car.
    assert!(of(&seen, 0x0C).unwrap().1 > 100.0, "{seen:?}");
    assert!(of(&seen, TWICE).is_none());
}

#[test]
fn enabled_override_does_not_fall_back_to_car_and_converts_the_unit() {
    let (mut worker, sink) = worker();
    let mut warm = stand_in(OIL, true);
    warm.factor = 0.0;
    warm.offset = 21.5;
    worker.handle(Job::SetOwnValues(OwnValues {
        chains: [
            ("pid:010F".into(), vec![warm]),
            ("pid:010C".into(), vec![stand_in(SILENT, true)]),
        ]
        .into(),
        ..OwnValues::default()
    }));
    worker.handle(Job::StartLive(vec![0x0C, 0x0F]));
    let seen = rows(&mut worker, &sink, 1);
    assert_eq!(of(&seen, 0x0F).unwrap().1, 21.5);
    // An enabled override that produces no value must NOT silently fall back
    // to the car's native PID.
    assert!(of(&seen, 0x0C).is_none(), "{seen:?}");
}

#[test]
fn ordered_chain_evaluates_reorders_bypasses_and_feeds_formulas() {
    let (mut worker, sink) = worker();
    worker.supported.remove(&0x2F);
    let mut chains = std::collections::BTreeMap::new();
    chains.insert(
        "pid:012F".to_string(),
        vec![
            WorkerChainStage {
                id: "src".into(),
                owner: "fuel_detect".into(),
                key: OIL,
                factor: 1.0,
                offset: 0.0,
                enabled: true,
                ..WorkerChainStage::default()
            },
            WorkerChainStage {
                id: "add10".into(),
                owner: "user".into(),
                formula: "INPUT() + 10".into(),
                enabled: true,
                ..WorkerChainStage::default()
            },
            WorkerChainStage {
                id: "double".into(),
                owner: "user".into(),
                formula: "INPUT() * 2".into(),
                enabled: true,
                ..WorkerChainStage::default()
            },
        ],
    );
    worker.handle(Job::SetOwnValues(OwnValues {
        chains: chains.clone(),
        ..OwnValues::default()
    }));
    worker.handle(Job::StartLive(vec![0x2F]));
    let seen = rows(&mut worker, &sink, 1);
    let first_val = of(&seen, 0x2F).expect("chain delivered [012F]").1;

    // Reorder: double BEFORE add10 changes (x + 10) * 2 to (x * 2) + 10 (diff = 10).
    let stages = chains.get_mut("pid:012F").unwrap();
    stages.swap(1, 2);
    worker.handle(Job::SetOwnValues(OwnValues {
        chains: chains.clone(),
        ..OwnValues::default()
    }));
    let seen2 = rows(&mut worker, &sink, 1);
    let swapped_val = of(&seen2, 0x2F)
        .expect("reordered chain delivered [012F]")
        .1;
    assert!(
        ((first_val - swapped_val) - 10.0).abs() < 1e-6,
        "first={first_val} swapped={swapped_val}"
    );

    // Disabling the middle stage (double) bypasses it, leaving x + 10.
    chains.get_mut("pid:012F").unwrap()[1].enabled = false;
    worker.handle(Job::SetOwnValues(OwnValues {
        chains,
        ..OwnValues::default()
    }));
    let seen3 = rows(&mut worker, &sink, 1);
    let bypassed_val = of(&seen3, 0x2F).expect("bypassed chain delivered [012F]").1;
    assert!(
        ((bypassed_val * 2.0) - first_val).abs() < 1e-6,
        "bypassed={bypassed_val} first={first_val}"
    );
}

#[test]
fn chain_cycle_emits_warning_and_blocks_target() {
    let (mut worker, sink) = worker();
    let mut chains = std::collections::BTreeMap::new();
    chains.insert(
        "pid:012F".to_string(),
        vec![WorkerChainStage {
            id: "a".into(),
            formula: "val{FuelRemaining}".into(),
            enabled: true,
            ..WorkerChainStage::default()
        }],
    );
    chains.insert(
        "val:FuelRemaining".to_string(),
        vec![WorkerChainStage {
            id: "b".into(),
            formula: "[012F]".into(),
            enabled: true,
            ..WorkerChainStage::default()
        }],
    );
    worker.handle(Job::SetOwnValues(OwnValues {
        chains,
        ..OwnValues::default()
    }));
    let events = sink.take();
    let warnings = Collect::named(&events, "chain_warning");
    assert_eq!(warnings.len(), 1, "{events:?}");
    let path = warnings[0]["path"].as_str().unwrap();
    assert!(path.contains("FuelRemaining"), "{path}");
}

const STATUS: i32 = USER_KEY_BASE + 4;
const NOTHING: i32 = USER_KEY_BASE + 5;
const BROKEN: i32 = USER_KEY_BASE + 6;
const FALLBACK: i32 = USER_KEY_BASE + 7;

fn more_values(worker: &Worker) {
    worker.user_pids.lock().unwrap().extend([
        pid(
            STATUS,
            "Status",
            "",
            "if val{Oil level} ge 0 then 'OK' else 'LOW'",
        ),
        pid(NOTHING, "Nothing", "", "if val{Oil level} lt 0 then 1"),
        pid(BROKEN, "Broken", "", "val{Oil level}/0"),
        pid(FALLBACK, "Fallback", "", "COALESCE(val{Silent}:7)"),
    ]);
}

#[test]
fn a_text_and_what_is_missing_or_wrong_are_never_a_zero() {
    let (mut worker, sink) = worker();
    more_values(&worker);
    let keys = [STATUS, NOTHING, BROKEN, FALLBACK];
    let (list, readings, _) = worker.ask_custom(&keys);
    let (rows, ok, bad, _) = Worker::reading_rows(&list, readings);
    assert_eq!((ok, bad), (2, 1));
    let shown: Vec<(&str, f64, bool)> = rows
        .iter()
        .map(|r| (r.text.as_str(), r.value, r.reason.is_empty()))
        .collect();
    assert_eq!(
        shown,
        [
            ("OK", 0.0, true),
            ("-", 0.0, false),
            ("#", 0.0, false),
            ("", 7.0, true),
        ]
    );
    // A value that is there without the car says nothing about the car.
    let (_, readings, answered) = worker.ask_custom(&[FALLBACK]);
    assert!(readings[0].ok);
    assert_eq!(answered, 0);
    sink.take();
}

/// A case of David Lang (pull request 429): an empty text is a text, also for
/// the value that reads it, and a text does not stand in for a number.
#[test]
fn an_empty_text_is_no_zero_and_no_text_stands_in() {
    const GEAR: i32 = USER_KEY_BASE + 10;
    const EMPTY: i32 = USER_KEY_BASE + 11;
    const IS_EMPTY: i32 = USER_KEY_BASE + 12;
    let (mut worker, sink) = worker();
    worker.user_pids.lock().unwrap().extend([
        pid(
            GEAR,
            "Gear",
            "",
            "if val{Oil level} ge 0 then 'Drive' else 'Park'",
        ),
        pid(
            EMPTY,
            "Empty",
            "",
            "if val{Oil level} lt 0 then 'X' else ''",
        ),
        pid(IS_EMPTY, "Is empty", "", "val{Empty} eq ''"),
    ]);
    worker.handle(Job::SetOwnValues(OwnValues {
        chains: [("pid:010D".into(), vec![stand_in(GEAR, true)])].into(),
        ..OwnValues::default()
    }));
    worker.handle(Job::StartCustomPoll(vec![GEAR, EMPTY, IS_EMPTY]));
    sink.take();
    worker.poll_tick();
    worker.send_waiting();
    let got = Collect::live_rows(&sink.take());
    let find = |k: i32| got.iter().find(|r| r["pid"].as_i64() == Some(i64::from(k)));
    assert_eq!(find(GEAR).unwrap()["text"], "Drive");
    let empty = find(EMPTY).unwrap()["text"].as_str().unwrap();
    assert!(!empty.is_empty() && empty.trim().is_empty(), "{empty:?}");
    assert_eq!(find(IS_EMPTY).unwrap()["value"], 1.0);
    if let Some(speed) = find(0x0D) {
        assert!(speed["text"].as_str().unwrap_or_default().is_empty());
    }
}

/// A folder of its own for the file of the kept values.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("caruspex-kept-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.0.join("kept_values.json")).unwrap_or_default()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const COUNT: i32 = USER_KEY_BASE + 8;

/// A start of the app with one value over time.
fn started(folder: &Folder, car: &str, keep: bool, equation: &str) -> (Worker, Arc<Collect>) {
    let (mut worker, sink) = worker();
    worker.kept.keep_in(Some(&folder.0));
    worker
        .user_pids
        .lock()
        .unwrap()
        .push(pid(COUNT, "Count", "", equation));
    worker.handle(Job::SetOwnValues(OwnValues {
        keep: keep.then_some(COUNT).into_iter().collect(),
        car: car.into(),
        ..OwnValues::default()
    }));
    (worker, sink)
}

/// The highest value so far.
const HIGHEST: &str = "RMAX(val{Oil level}*0+3)";
/// The same value read as something smaller: a state that went on still says 3.
const SMALLER: &str = "RMAX(val{Oil level}*0+1)";

fn read(worker: &mut Worker) -> f64 {
    worker.handle(Job::StartLive(Vec::new()));
    worker.handle(Job::StartCustomPoll(vec![COUNT]));
    let (_, readings, _) = worker.ask_custom(&[COUNT]);
    assert!(readings[0].ok, "{}", readings[0].error);
    readings[0].value.value
}

/// The file says 3 for the equation that gives 1: as if the car had had the
/// higher value the day before.
fn as_if_read_before(folder: &Folder) {
    let text = folder.text().replace(HIGHEST, SMALLER);
    std::fs::write(folder.0.join("kept_values.json"), text).unwrap();
}

#[test]
fn what_a_value_holds_goes_on_for_the_same_car_only() {
    let folder = Folder::new("car");
    let (mut worker, _sink) = started(&folder, "car-a", true, HIGHEST);
    assert_eq!(read(&mut worker), 3.0);
    worker.handle(Job::StopLive);
    assert!(worker.equation_state.is_empty());
    assert!(folder.text().contains("car-a"));
    as_if_read_before(&folder);
    drop(worker);

    // Another start of the app.
    let (mut again, _sink) = started(&folder, "car-a", true, SMALLER);
    assert_eq!(read(&mut again), 3.0);
    // Another page does not forget it either.
    again.handle(Job::StartCustomPoll(vec![OIL]));
    assert!(!again.equation_state.has(COUNT));
    assert_eq!(read(&mut again), 3.0);

    let (mut other, _sink) = started(&folder, "car-b", true, SMALLER);
    assert_eq!(read(&mut other), 1.0);
    let (mut unknown, _sink) = started(&folder, "", true, SMALLER);
    assert_eq!(read(&mut unknown), 1.0);
    let (mut unwanted, _sink) = started(&folder, "car-a", false, SMALLER);
    assert_eq!(read(&mut unwanted), 1.0);
    let (mut changed, _sink) = started(&folder, "car-a", true, "RMAX(val{Oil level}*0+2)");
    assert_eq!(read(&mut changed), 2.0);
}

#[test]
fn a_car_that_is_known_late_takes_its_state_up() {
    let folder = Folder::new("late");
    let (mut worker, _sink) = started(&folder, "car-a", true, HIGHEST);
    read(&mut worker);
    worker.handle(Job::StopLive);
    as_if_read_before(&folder);
    let (mut again, _sink) = started(&folder, "", false, SMALLER);
    assert_eq!(read(&mut again), 1.0);
    again.handle(Job::SetOwnValues(OwnValues {
        keep: [COUNT].into(),
        car: "car-a".into(),
        ..OwnValues::default()
    }));
    assert_eq!(read(&mut again), 3.0);
}

#[test]
fn switched_off_or_out_of_the_garage_nothing_stays() {
    let folder = Folder::new("gone");
    let (mut worker, _sink) = started(&folder, "car-a", true, HIGHEST);
    read(&mut worker);
    worker.handle(Job::StopLive);
    only_cars(&folder.0, |id| id == "car-a");
    assert!(folder.text().contains("car-a"));
    worker.handle(Job::SetOwnValues(OwnValues {
        car: "car-a".into(),
        ..OwnValues::default()
    }));
    assert_eq!(folder.text(), "");

    worker.handle(Job::SetOwnValues(OwnValues {
        keep: [COUNT].into(),
        car: "car-a".into(),
        ..OwnValues::default()
    }));
    // Switched on while it runs, it keeps what it holds.
    assert_eq!(read(&mut worker), 3.0);
    worker.put_by();
    assert!(folder.text().contains("car-a"));
    only_cars(&folder.0, |_| false);
    assert_eq!(folder.text(), "");
    // A damaged file is no reason to stop.
    std::fs::write(folder.0.join("kept_values.json"), "{").unwrap();
    worker.handle(Job::StopLive);
    assert_eq!(read(&mut worker), 3.0);
}

#[test]
fn own_values_delivers_and_updates_lookup_tables_without_reading_garage() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
    worker.handle(Job::SetOwnValues(OwnValues {
        car: "car-a".into(),
        lookup_tables: [(
            "fuel_level".to_string(),
            vec![[255.0, 100.0], [0.0, 0.0], [64.0, 40.0]],
        )]
        .into_iter()
        .collect(),
        ..OwnValues::default()
    }));
    assert_eq!(
        worker.lookup_tables.points("fuel_level"),
        Some(&[[0.0, 0.0], [64.0, 40.0], [255.0, 100.0]][..])
    );
    worker.handle(Job::SetOwnValues(OwnValues {
        car: "car-a".into(),
        lookup_tables: [("fuel_level".to_string(), vec![[0.0, 0.0], [100.0, 50.0]])]
            .into_iter()
            .collect(),
        ..OwnValues::default()
    }));
    assert_eq!(
        worker.lookup_tables.points("fuel_level"),
        Some(&[[0.0, 0.0], [100.0, 50.0]][..])
    );
}

#[test]
fn stand_in_resolves_pack_reference_to_current_key() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
    worker.handle(Job::SetOwnValues(OwnValues {
        car: "van".into(),
        chains: [(
            "pid:012F".into(),
            vec![WorkerChainStage {
                id: "stand-in".into(),
                pack: "ford-e-series-1999-pwm".into(),
                header: "C410F1".into(),
                request: "2216C1".into(),
                name: "Fuel level".into(),
                ..WorkerChainStage::default()
            }],
        )]
        .into(),
        ..OwnValues::default()
    }));
    assert_eq!(worker.own.chains["pid:012F"].len(), 1);
    assert_eq!(
        Some(worker.own.chains["pid:012F"][0].key),
        caruspex_record::resolve_fuel_key(
            "ford-e-series-1999-pwm",
            "C410F1",
            "2216C1",
            "Fuel level"
        )
    );
}

#[test]
fn a_ticked_pack_value_does_not_take_the_place_of_a_source() {
    const CLUSTER: i32 = USER_KEY_BASE + 20;
    const BY_ADDRESS: i32 = USER_KEY_BASE + 21;
    let (mut worker, sink) = worker();
    let own = CustomPid {
        header: "720".into(),
        ..pid(CLUSTER, "Mine", "221011", "INT32(A:B:C:D)")
    };
    let formula = pid(BY_ADDRESS, "By address", "", "[221011]");
    worker.user_pids.lock().unwrap().extend([own, formula]);
    // The demo pack has another odometer at the same address, in the ABS unit.
    let abs = caruspex_record::pack_values_en("caruspex-demo")
        .into_iter()
        .find(|v| v.name_en == "Odometer (ABS)")
        .unwrap()
        .pid
        .key;
    worker.handle(Job::StartLive(Vec::new()));
    worker.handle(Job::StartCustomPoll(vec![abs, BY_ADDRESS, CLUSTER]));
    let seen = rows(&mut worker, &sink, 1);
    let value = |key: i32| of(&seen, key).unwrap().1;
    assert_ne!(value(abs), value(CLUSTER), "{seen:?}");
    assert_eq!(value(BY_ADDRESS), value(CLUSTER), "{seen:?}");
    // Switched off, the formula says so instead of reading the other one.
    worker.handle(Job::SetOwnValues(off(&[CLUSTER])));
    let seen = rows(&mut worker, &sink, 1);
    let reason = &of(&seen, BY_ADDRESS).unwrap().2;
    assert!(reason.contains("Mine"), "{seen:?}");
}

#[test]
fn car_settings_of_the_connected_garage_car_are_read_and_shown() {
    use caruspex_record::{CAR_KEY_BASE, CarSetting};
    let (mut worker, _sink) = worker();
    let tank = CarSetting::TankCapacity.key();
    let fuel = CarSetting::FuelType.key();
    let engine = CarSetting::Displacement.key();
    let keys = [tank, fuel, engine, TWICE];
    let shown = |worker: &mut Worker, keys: &[i32]| -> Vec<(i32, Option<f64>)> {
        let (_, readings, _) = worker.ask_custom(keys);
        readings
            .iter()
            .map(|r| (r.value.key, r.ok.then_some(r.value.value)))
            .collect()
    };
    // A car in the garage with a tank size and diesel, no displacement.
    worker.handle(Job::SetOwnValues(OwnValues {
        car: "car-a".into(),
        tank_litres: Some(70.0),
        engine_fuel: Some(2.0),
        displacement_litres: None,
        ..OwnValues::default()
    }));
    assert_eq!(
        shown(&mut worker, &keys),
        [
            (tank, Some(70.0)),
            (fuel, Some(2.0)),
            (engine, None),
            (TWICE, Some(2.0 * worker_oil(&mut worker))),
        ]
    );
    // An equation of the imported list uses the tank size.
    worker.user_pids.lock().unwrap().push(pid(
        TWICE + 100,
        "Half tank",
        "",
        "car{TankCapacity} / 2",
    ));
    assert_eq!(
        shown(&mut worker, &[TWICE + 100]),
        [(TWICE + 100, Some(35.0))]
    );
    // Another car with another tank size.
    worker.handle(Job::SetOwnValues(OwnValues {
        car: "car-b".into(),
        tank_litres: Some(50.0),
        engine_fuel: Some(1.0),
        displacement_litres: Some(2.0),
        ..OwnValues::default()
    }));
    assert_eq!(
        shown(&mut worker, &[tank, fuel, engine, TWICE + 100]),
        [
            (tank, Some(50.0)),
            (fuel, Some(1.0)),
            (engine, Some(2.0)),
            (TWICE + 100, Some(25.0)),
        ]
    );
    // A car that is not in the garage has no settings, whatever is sent.
    worker.handle(Job::SetOwnValues(OwnValues {
        car: String::new(),
        tank_litres: Some(50.0),
        engine_fuel: Some(1.0),
        displacement_litres: Some(2.0),
        ..OwnValues::default()
    }));
    assert_eq!(
        shown(&mut worker, &[tank, fuel, engine, TWICE + 100]),
        [
            (tank, None),
            (fuel, None),
            (engine, None),
            (TWICE + 100, None)
        ]
    );
    assert_eq!(tank, CAR_KEY_BASE);
}

fn worker_oil(worker: &mut Worker) -> f64 {
    let (_, readings, _) = worker.ask_custom(&[OIL]);
    readings[0].value.value
}

#[test]
fn additional_values_of_the_active_car_reach_equations_and_follow_the_car() {
    use caruspex_record::{CarSetting, CarValue};
    let (mut worker, _sink) = worker();
    let first: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-a",
        "carData": {
            "FuelLogConsumption": 8.0,
            "Name": "Van",
            "Note": "",
            "Unknown": 1.0
        }
    }))
    .unwrap();
    let data = first.car_data.clone();
    worker.handle(Job::SetOwnValues(first));
    worker.user_pids.lock().unwrap().push(pid(
        TWICE + 200,
        "Computed",
        "",
        "car{FuelLogConsumption} * 2",
    ));
    let keys = [
        CarSetting::FuelLogConsumption.key(),
        CarSetting::Name.key(),
        CarSetting::Note.key(),
        TWICE + 200,
    ];
    let (_, readings, _) = worker.ask_custom(&keys);
    assert_eq!(readings.len(), 4);
    assert!(readings[0].ok);
    assert_eq!(readings[0].value.value, 8.0);
    assert!(readings[1].ok);
    assert_eq!(readings[1].value.text, "Van");
    assert!(!readings[2].ok);
    assert!(readings[3].ok);
    assert_eq!(readings[3].value.value, 16.0);
    assert!(!worker.active_car_settings().other.contains_key("Unknown"));
    assert_eq!(
        worker.active_car_value(CarSetting::Name),
        Some(CarValue::Text("Van".into()))
    );

    worker.handle(Job::SetOwnValues(OwnValues {
        car: String::new(),
        car_data: data,
        ..OwnValues::default()
    }));
    let (_, readings, _) = worker.ask_custom(&keys);
    assert!(readings.iter().all(|r| !r.ok));
}

/// "The garage is never read": what the owner wrote about the car stays in
/// the app, and so does what is worked out with it.
#[cfg(desktop)]
#[test]
fn settings_of_the_garage_do_not_reach_an_ai() {
    use caruspex_record::CarSetting;
    let (mut worker, sink) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-a",
        "tankLitres": 50.0,
        "carData": { "Note": "bought from Anna" }
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));
    worker.along.on.store(true, Ordering::Relaxed);
    let half = TWICE + 300;
    worker
        .user_pids
        .lock()
        .unwrap()
        .push(pid(half, "Half a tank", "", "car{TankCapacity} / 2"));
    let note = CarSetting::Note.key();
    worker.custom_poll_keys = vec![OIL, note, half];
    let shown = rows(&mut worker, &sink, 3);
    assert!(of(&shown, note).is_some());
    assert_eq!(of(&shown, half).map(|r| r.1), Some(25.0));
    assert!(worker.measured.iter().any(|m| m.key == OIL));
    assert!(
        worker.measured.iter().all(|m| m.key == OIL),
        "{:?}",
        worker.measured
    );
}

#[test]
fn fuel_economy_accumulates_continuously_persists_per_car_and_excludes_ai() {
    use caruspex_record::BuiltInDerived;
    let folder = Folder::new("fuel-econ-worker");
    let (mut w, _) = worker();
    w.fuel_totals.keep_in(Some(&folder.0));
    w.own.car = "car-van".to_string();
    w.own.tank_litres = Some(125.0);
    w.car_settings = w.own.car_settings();

    // Without starting a trip, feed speed (72 km/h) and fuel rate (7.2 l/h) over 100 s.
    drive(&mut w, &[(0x0D, 72.0), (0x5E, 7.2)], 0.0, 100.0);

    let all_time = w
        .eval_built_in_derived(BuiltInDerived::DistanceAllTime)
        .unwrap();
    let trip_dist = w
        .eval_built_in_derived(BuiltInDerived::DistanceTrip)
        .unwrap();
    assert!((all_time - 2.0).abs() < 1e-6);
    assert_eq!(trip_dist, 0.0);

    // Start trip and set mixed-tank fuel price; feed 1000 s (20 km, 2 l at 1.50/l = 3.00).
    w.handle(Job::SetTripRunning(true));
    w.handle(Job::SetFuelPrice {
        per_litre: Some(1.50),
        from_now: false,
    });
    drive(&mut w, &[(0x0D, 72.0), (0x5E, 7.2)], 101.0, 1100.0);
    assert!(
        (w.eval_built_in_derived(BuiltInDerived::TripFuelCost)
            .unwrap()
            - 3.0)
            .abs()
            < 1e-6
    );

    // Save and restore in a fresh worker for the same car.
    w.save_fuel_totals();
    let (mut w2, _) = worker();
    w2.fuel_totals.keep_in(Some(&folder.0));
    w2.own.car = "car-van".to_string();
    w2.ensure_fuel_totals_loaded();
    assert!(
        (w2.eval_built_in_derived(BuiltInDerived::DistanceAllTime)
            .unwrap()
            - 22.0)
            .abs()
            < 1e-6
    );

    // Deleting the car from the garage cleans up fuel_totals.json.
    crate::worker::fuel_totals_only_cars(&folder.0, |_| false);
    assert!(!crate::worker::fuel_totals::path(&folder.0).exists());

    // Built-in derived PID is found by find_custom and lives in BUILTIN_DERIVED_KEY_BASE range.
    let pid = w
        .find_custom(BuiltInDerived::FuelEconomyAllTime.key())
        .expect("built-in derived found");
    assert_eq!(pid.name, "FuelEconomyAllTime");
}

#[test]
fn fuel_remaining_and_distance_to_empty_use_polled_values_with_no_extra_requests() {
    use caruspex_record::BuiltInDerived;
    let (mut w, _) = worker();
    w.own.car = "car-dte".to_string();
    w.own.tank_litres = Some(100.0);
    w.car_settings = w.own.car_settings();

    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    // Feed [012F] = 50% and speed/fuel for 10 km/l (72 km/h, 7.2 l/h).
    let sent = [(0x2F, 50.0), (0x0D, 72.0), (0x5E, 7.2)];
    drive(&mut w, &sent, 0.0, 300.0);

    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::FuelRemaining),
        Some(50.0)
    );
    assert!(
        (w.eval_built_in_derived(BuiltInDerived::DistanceToEmpty)
            .unwrap()
            - 500.0)
            .abs()
            < 1e-6
    );

    // Out-of-range [012F] (> 100%) is rejected, never clamped.
    w.feed_fuel_economy(&[row(0x2F, 105.0, 310.0)]);
    assert_eq!(w.eval_built_in_derived(BuiltInDerived::FuelRemaining), None);
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::DistanceToEmpty),
        None
    );

    // Empty tank (0%) with valid economy -> 0 km.
    w.feed_fuel_economy(&[row(0x2F, 0.0, 320.0)]);
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::FuelRemaining),
        Some(0.0)
    );
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::DistanceToEmpty),
        Some(0.0)
    );
}

#[test]
fn fuel_economy_reset_targets_only_the_requested_car() {
    use caruspex_record::BuiltInDerived;
    let folder = Folder::new("fuel-econ-reset-car");

    // Accumulate and save totals for car-a.
    let (mut w, _) = worker();
    w.fuel_totals.keep_in(Some(&folder.0));
    w.own.car = "car-a".to_string();
    drive(&mut w, &[(0x0D, 72.0), (0x5E, 7.2)], 0.0, 100.0);
    w.save_fuel_totals();

    // Switch active car to car-b and accumulate its own totals.
    w.own.car = "car-b".to_string();
    drive(&mut w, &[(0x0D, 36.0), (0x5E, 3.6)], 200.0, 300.0);
    w.save_fuel_totals();

    // Resetting car-a since-reset must leave active car-b completely untouched.
    w.handle(Job::ResetFuelTotals {
        scope: crate::worker::FuelResetScope::SinceReset,
        car: Some("car-a".to_string()),
    });
    assert!(
        (w.eval_built_in_derived(BuiltInDerived::DistanceSinceReset)
            .unwrap()
            - 1.0)
            .abs()
            < 1e-6
    );
    assert!(
        (w.eval_built_in_derived(BuiltInDerived::DistanceAllTime)
            .unwrap()
            - 1.0)
            .abs()
            < 1e-6
    );

    // Loading car-a shows its since-reset total was zeroed while all-time stayed.
    let (mut w_a, _) = worker();
    w_a.fuel_totals.keep_in(Some(&folder.0));
    w_a.own.car = "car-a".to_string();
    w_a.ensure_fuel_totals_loaded();
    assert_eq!(
        w_a.eval_built_in_derived(BuiltInDerived::DistanceSinceReset),
        Some(0.0)
    );
    assert!(
        (w_a.eval_built_in_derived(BuiltInDerived::DistanceAllTime)
            .unwrap()
            - 2.0)
            .abs()
            < 1e-6
    );

    // Resetting the active car (car-b) zeros its live total and persists it.
    w.handle(Job::ResetFuelTotals {
        scope: crate::worker::FuelResetScope::AllTime,
        car: Some("car-b".to_string()),
    });
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::DistanceAllTime),
        Some(0.0)
    );
}

#[test]
fn distance_to_empty_respects_chains_on_fuel_economy_and_fuel_remaining() {
    use caruspex_record::BuiltInDerived;
    let (mut w, _) = worker();
    w.own.car = "car-dte-chain".to_string();
    w.own.tank_litres = Some(100.0);
    w.car_settings = w.own.car_settings();

    // The inputs stay requested, so setting a chain keeps their readings.
    w.handle(Job::StartLive(vec![0x2F, 0x0D, 0x5E]));
    // 50% of 100 l = 50 l remaining; 72 km/h and 7.2 l/h = 10 km/l base economy.
    let sent = [(0x2F, 50.0), (0x0D, 72.0), (0x5E, 7.2)];
    drive(&mut w, &sent, 0.0, 300.0);

    // Override val{FuelEconomy} to double INPUT() -> 20 km/l, so DTE = 50 * 20 = 1000 km.
    set_chain(&mut w, "val:FuelEconomy", &["INPUT() * 2"]);
    let dte = w
        .derived_with_chains(BuiltInDerived::DistanceToEmpty, &[], &[])
        .expect("DTE with chained FuelEconomy");
    assert!((dte - 1000.0).abs() < 1e-3, "got {dte}");

    // Also override val{FuelRemaining} to 30 l -> DTE = 30 * 20 = 600 km.
    set_chain(&mut w, "val:FuelRemaining", &["30"]);
    let dte = w
        .derived_with_chains(BuiltInDerived::DistanceToEmpty, &[], &[])
        .expect("DTE with chained FuelRemaining and FuelEconomy");
    assert!((dte - 600.0).abs() < 1e-6, "got {dte}");
}

#[test]
fn integral_gap_events_fire_on_pause_drop_timing_and_quiet_probe() {
    use caruspex_record::{
        BuiltInDerived, EquationValue, EquationValues, LookupTables, TorqueEquation,
    };
    struct EmptyVals;
    impl EquationValues for EmptyVals {
        fn baro_psi(&self) -> Option<f64> {
            None
        }
        fn named(&self, _: &str) -> Option<EquationValue> {
            None
        }
        fn by_pid(&self, _: &str) -> Option<EquationValue> {
            None
        }
    }
    let (mut w, _) = worker();
    w.own.car = "car-gaps".to_string();
    w.obd_ready = true;
    w.cal_poll_pids = vec![0x0D];

    // Seed a custom INTEGRAL(x) slot at t=0 -> t=10 (value 10.0 => area 100.0).
    let eq = TorqueEquation::new("INTEGRAL(A)");
    let k = 10_001;
    let tables = LookupTables::default();
    let eval_at = |st: &mut caruspex_record::EquationState, t: f64| {
        eq.value_with_tables(&[10], &EmptyVals, Some(st), k, t, &tables)
            .unwrap()
            .number()
            .unwrap()
    };
    let _ = eval_at(&mut w.equation_state, 0.0);
    let v1 = eval_at(&mut w.equation_state, 10.0);
    assert!((v1 - 100.0).abs() < 1e-6);

    // Pause (stop_page_live) while background polling stays active must close
    // the custom INTEGRAL(x) slot so the next reading at t=100 adds nothing.
    w.page_live = true;
    w.stop_page_live();
    let v2 = eval_at(&mut w.equation_state, 100.0);
    assert!((v2 - 100.0).abs() < 1e-6, "pause added across gap: {v2}");

    // Next consecutive good reading at t=110 adds 10 * 10 = 100 -> 200.0.
    let v3 = eval_at(&mut w.equation_state, 110.0);
    assert!((v3 - 200.0).abs() < 1e-6);

    // Starting an exclusive performance run (StartTiming) marks a gap on both
    // the shared integrator and custom INTEGRAL(x).
    drive(&mut w, &[(0x0D, 36.0), (0x5E, 3.6)], 0.0, 100.0);
    let dist_before = w
        .eval_built_in_derived(BuiltInDerived::DistanceAllTime)
        .unwrap();
    assert!((dist_before - 1.0).abs() < 1e-6);

    w.handle(Job::StartTiming(vec![0x0D]));
    // First reading after StartTiming must not bridge from t=100 to t=500.
    drive(&mut w, &[(0x0D, 36.0), (0x5E, 3.6)], 500.0, 500.0);
    let dist_after = w
        .eval_built_in_derived(BuiltInDerived::DistanceAllTime)
        .unwrap();
    assert!(
        (dist_after - dist_before).abs() < 1e-6,
        "StartTiming bridged gap: {dist_after}"
    );
    let v4 = eval_at(&mut w.equation_state, 500.0);
    assert!(
        (v4 - 200.0).abs() < 1e-6,
        "StartTiming bridged custom INTEGRAL gap: {v4}"
    );

    // A missing probe while the car is quiet must also mark a gap.
    drive(&mut w, &[(0x0D, 36.0), (0x5E, 3.6)], 501.0, 510.0);
    let dist_pre_quiet = w
        .eval_built_in_derived(BuiltInDerived::DistanceAllTime)
        .unwrap();
    w.poll_pids = vec![0x99];
    w.probe_quiet_car(); // unsupported probe -> 0 answered -> gap
    drive(&mut w, &[(0x0D, 36.0), (0x5E, 3.6)], 900.0, 900.0);
    let dist_post_quiet = w
        .eval_built_in_derived(BuiltInDerived::DistanceAllTime)
        .unwrap();
    assert!(
        (dist_post_quiet - dist_pre_quiet).abs() < 1e-6,
        "quiet probe miss bridged gap: {dist_post_quiet} vs {dist_pre_quiet}"
    );
}

#[test]
fn j1939_spn_183_and_185_use_decoder_key_base_and_feed_integrator() {
    use caruspex_protocols::j1939::params::{J1939_KEY_BASE, find_param};
    use caruspex_record::BuiltInDerived;

    let key_183 = find_param(183).expect("SPN 183").key();
    let key_185 = find_param(185).expect("SPN 185").key();
    assert_eq!(key_183, J1939_KEY_BASE + 183);
    assert_eq!(key_185, J1939_KEY_BASE + 185);
    assert!(Worker::fuel_input(key_183));

    let (mut w, _) = worker();
    w.own.car = "truck-1".to_string();
    w.own.tank_litres = Some(200.0);
    w.car_settings = w.own.car_settings();
    // Feed speed (72 km/h), SPN 183 (14.4 l/h), SPN 185 (6.0 km/l), and fuel level (50%).
    let sent = [(0x0D, 72.0), (key_183, 14.4), (key_185, 6.0), (0x2F, 50.0)];
    drive(&mut w, &sent, 0.0, 100.0);

    let fuel_used = w
        .eval_built_in_derived(BuiltInDerived::FuelUsedAllTime)
        .expect("SPN 183 integrated");
    assert!((fuel_used - 0.4).abs() < 1e-6, "got {fuel_used}");
    let dte = w
        .eval_built_in_derived(BuiltInDerived::DistanceToEmpty)
        .expect("DTE from SPN 185");
    assert!((dte - 600.0).abs() < 1e-6, "got {dte}");
}

#[test]
fn chains_apply_to_manufacturer_values_and_arbitrary_j1939_spns() {
    use caruspex_record::CustomReading;

    let (mut w, _) = worker();
    w.own.car = "car-mfr-spn".to_string();

    // Chain on a manufacturer value (val:FordFuelRaw): INPUT() * 2.
    set_chain(&mut w, "val:FordFuelRaw", &["INPUT() * 2"]);
    let mfr_pid = CustomPid {
        key: 0x10_0001,
        name: "FordFuelRaw".into(),
        unit: "%".into(),
        ..CustomPid::default()
    };
    let mut reading = CustomReading {
        ok: true,
        ..CustomReading::default()
    };
    reading.value.value = 25.0;
    let res = w
        .apply_custom_value_chain(
            &mfr_pid,
            Some(25.0),
            std::slice::from_ref(&mfr_pid),
            &[reading],
        )
        .expect("chain active");
    assert_eq!(res, Some(50.0));

    // Chain on an arbitrary J1939 SPN other than 184/185 (SPN 96 fuel level): INPUT() + 5.
    set_chain(&mut w, "spn:96", &["INPUT() + 5"]);
    // SPN 110 has no chain: what the truck says goes through.
    let out = w.run_spn_chains([(96, 40.0), (110, 85.0)].into(), &[96, 110]);
    assert_eq!(out, [(96, Some(45.0))].into());
    // No silent fallback when the chain produces no value.
    let out = w.run_spn_chains([(110, 85.0)].into(), &[96, 110]);
    assert_eq!(out, [(96, None)].into());
}
#[test]
fn formula_sees_chained_built_in_value_and_chain_advances_once() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    worker.own.car = "car-chain-formula".to_string();
    worker.own.tank_litres = Some(100.0);
    worker.car_settings = worker.own.car_settings();
    let sent = [(0x2F, 50.0), (0x0D, 72.0), (0x5E, 7.2)];
    drive(&mut worker, &sent, 0.0, 300.0);

    // AVG(10, INPUT()) averages the base values seen by this stage. Each
    // evaluation adds one sample, so the stored sample count is the number
    // of times the chain ran.
    set_chain(&mut worker, "val:FuelEconomy", &["AVG(10, INPUT())"]);
    let formula = TWICE + 510;
    worker
        .user_pids
        .lock()
        .unwrap()
        .push(pid(formula, "Reads economy", "", "val{FuelEconomy}"));
    let econ = BuiltInDerived::FuelEconomy.key();
    let (_, readings, _) = worker.ask_custom(&[econ, formula]);
    assert!(readings[0].ok, "{:?}", readings[0]);
    assert!(readings[1].ok, "{:?}", readings[1]);
    assert_eq!(readings[0].value.value, readings[1].value.value);
    let first = readings[0].value.value;
    assert!(readings[0].from_garage);
    assert!(
        readings[1].from_garage,
        "formula reading a chained value must be withheld"
    );
    assert!((first - 10.0).abs() < 1e-6, "first {first}");
    let state = format!("{:?}", worker.equation_state);
    let samples = state
        .split("Avg([")
        .nth(1)
        .and_then(|s| s.split(']').next());
    assert_eq!(samples.map(|s| s.split(", ").count()), Some(1), "{state}");

    drive(&mut worker, &[(0x0D, 72.0), (0x5E, 3.6)], 301.0, 600.0);
    let base = worker
        .eval_built_in_derived(BuiltInDerived::FuelEconomy)
        .expect("economy after the second feed");
    let (_, again, _) = worker.ask_custom(&[econ, formula]);
    assert_eq!(again[0].value.value, again[1].value.value);
    let once = (10.0 + base) / 2.0;
    let twice = (10.0 + base + base) / 3.0;
    assert!(
        (again[0].value.value - once).abs() < 1e-6,
        "expected one chain evaluation {once}, double evaluation would be {twice}, got {}",
        again[0].value.value
    );
    assert!(
        (once - twice).abs() > 0.1,
        "base did not change enough to tell: {base}"
    );

    // Asking only the formula still evaluates the chain once.
    let (_, formula_only, _) = worker.ask_custom(&[formula]);
    assert!(formula_only[0].ok, "{:?}", formula_only[0]);
    let third = (10.0 + base + base) / 3.0;
    assert!(
        (formula_only[0].value.value - third).abs() < 1e-6,
        "formula-only round advanced the chain more than once: {} expected {third}",
        formula_only[0].value.value
    );
}

#[test]
fn formula_reading_a_built_in_value_gets_the_same_value_as_a_direct_read() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    worker.own.car = "car-formula-builtin".to_string();
    worker.own.tank_litres = Some(100.0);
    worker.car_settings = worker.own.car_settings();
    let sent = [(0x2F, 50.0), (0x0D, 72.0), (0x5E, 7.2)];
    drive(&mut worker, &sent, 0.0, 300.0);
    let formula = TWICE + 510;
    worker
        .user_pids
        .lock()
        .unwrap()
        .push(pid(formula, "Reads economy", "", "val{FuelEconomy}"));
    let econ = BuiltInDerived::FuelEconomy.key();
    let (_, readings, _) = worker.ask_custom(&[econ, formula]);
    assert!(readings[0].ok, "{:?}", readings[0]);
    assert!(readings[1].ok, "{:?}", readings[1]);
    assert_eq!(readings[0].value.value, readings[1].value.value);
    assert!(
        (readings[0].value.value - 10.0).abs() < 1e-6,
        "{readings:?}"
    );
    assert!(readings[0].from_garage);
    assert!(
        readings[1].from_garage,
        "formula reading a withheld built-in value must be withheld: {readings:?}"
    );
}

#[test]
fn user_own_value_overrides_built_in_derived_and_warns() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    let user_key = TWICE + 501;
    let reader_key = TWICE + 502;
    {
        let mut list = worker.user_pids.lock().unwrap();
        list.push(pid(user_key, "FuelEconomy", "", "42"));
        list.push(pid(reader_key, "Read economy", "", "val{FuelEconomy}"));
    }
    let (_, readings, _) = worker.ask_custom(&[reader_key]);
    assert!(readings[0].ok, "{readings:?}");
    assert_eq!(readings[0].value.value, 42.0);

    let user_list = worker.user_pids.lock().unwrap().clone();
    let rows = crate::custom_pids::to_rows(&user_list, &user_list, None);
    let row = rows
        .iter()
        .find(|r| r.key == reader_key)
        .expect("reader row");
    assert_eq!(row.unclear.len(), 1, "{:?}", row.unclear);
    assert_eq!(row.unclear[0].used, "FuelEconomy");
    assert_eq!(
        row.unclear[0].others,
        vec![BuiltInDerived::FuelEconomy.pid().name]
    );
}

/// The values of one key, rounded to two places.
fn only(seen: &[(i64, f64, String)], key: i32) -> Vec<f64> {
    seen.iter()
        .filter(|r| r.0 == i64::from(key))
        .map(|r| (r.1 * 100.0).round() / 100.0)
        .collect()
}

/// A stage that delivers an own value.
fn source(number: usize, key: i32) -> WorkerChainStage {
    WorkerChainStage {
        key,
        ..stage(number, "")
    }
}

fn with_chain(target: &str, stages: Vec<WorkerChainStage>) -> OwnValues {
    OwnValues {
        chains: [(target.to_string(), stages)].into(),
        ..OwnValues::default()
    }
}

fn of_car(car: &str) -> OwnValues {
    OwnValues {
        car: car.into(),
        ..OwnValues::default()
    }
}

fn derived(worker: &Worker, value: caruspex_record::BuiltInDerived) -> f64 {
    worker.eval_built_in_derived(value).unwrap_or(f64::NAN)
}

#[track_caller]
fn near(value: f64, wanted: f64) {
    assert!((value - wanted).abs() < 1e-6, "{value}, not {wanted}");
}

/// How many requests with this text went out since the last look.
fn asked(sink: &Collect, text: &str) -> usize {
    let events = sink.take();
    let lines = events
        .iter()
        .filter(|(name, _)| name.starts_with("log_line"));
    lines
        .map(|(_, v)| v.to_string().matches(text).count())
        .sum()
}

#[test]
fn a_chain_of_formulas_alone_decides_every_reading() {
    for formula in [
        "INPUT() * 0 + 7",
        "[012F] * 0 + 7",
        "RAW(012F) * 0 + 7",
        "7",
    ] {
        let (mut worker, sink) = worker();
        worker.handle(Job::SetOwnValues(with_chain(
            "pid:012F",
            vec![stage(0, formula)],
        )));
        worker.handle(Job::StartLive(vec![0x2F]));
        let alone = only(&rows(&mut worker, &sink, 6), 0x2F);
        assert!(!alone.is_empty(), "{formula}");
        assert!(alone.iter().all(|&v| v == 7.0), "{formula}: {alone:?}");
        // The same beside another own value, never in turn with the raw one.
        worker.handle(Job::StartCustomPoll(vec![OIL]));
        let beside = rows(&mut worker, &sink, 6);
        assert!(of(&beside, OIL).is_some());
        let beside = only(&beside, 0x2F);
        assert!(!beside.is_empty(), "{formula}");
        assert!(beside.iter().all(|&v| v == 7.0), "{formula}: {beside:?}");
    }
}

#[test]
fn the_native_value_of_a_chain_is_asked_once() {
    let count = |chained: bool| {
        let (mut worker, sink) = worker();
        if chained {
            let stages = vec![stage(0, "INPUT() + RAW(012F)"), stage(1, "INPUT() / 2")];
            worker.handle(Job::SetOwnValues(with_chain("pid:012F", stages)));
        }
        worker.handle(Job::StartLive(vec![0x2F]));
        worker.handle(Job::StartCustomPoll(vec![OIL]));
        worker.send_waiting();
        sink.take();
        (0..10).for_each(|_| worker.poll_tick());
        worker.send_waiting();
        asked(&sink, "012F")
    };
    let plain = count(false);
    assert!(plain > 0);
    assert_eq!(count(true), plain);
}

#[test]
fn a_stage_reads_an_own_value_by_its_name() {
    let (mut worker, sink) = worker();
    let chain = with_chain("pid:012F", vec![stage(0, "val{Oil level} + 0")]);
    worker.handle(Job::SetOwnValues(chain));
    worker.handle(Job::StartCustomPoll(vec![OIL]));
    let oil = only(&rows(&mut worker, &sink, 2), OIL)[0];
    worker.handle(Job::StartCustomPoll(Vec::new()));
    worker.handle(Job::StartLive(vec![0x2F]));
    let seen = rows(&mut worker, &sink, 4);
    assert_eq!(only(&seen, 0x2F)[0], oil);
    // It was read for the chain, no page asked for it.
    assert!(of(&seen, OIL).is_none());
}

#[test]
fn an_own_value_that_works_over_the_native_one_can_be_a_stage() {
    let (mut worker, sink) = worker();
    let over = USER_KEY_BASE + 20;
    let list = Arc::clone(&worker.user_pids);
    list.lock()
        .unwrap()
        .push(pid(over, "Scaled level", "", "[012F] * 0 + 3"));
    let chain = with_chain("pid:012F", vec![source(0, over), stage(1, "INPUT() * 2")]);
    worker.handle(Job::SetOwnValues(chain));
    worker.handle(Job::StartLive(vec![0x2F]));
    let seen = only(&rows(&mut worker, &sink, 6), 0x2F);
    assert!(
        !seen.is_empty() && seen.iter().all(|&v| v == 6.0),
        "{seen:?}"
    );
}

#[test]
fn a_new_stage_goes_on_from_the_stand_in_stage() {
    let (mut worker, sink) = worker();
    worker.supported.remove(&0x2F);
    worker.handle(Job::SetOwnValues(with_chain(
        "pid:012F",
        vec![stand_in(OIL, true)],
    )));
    worker.handle(Job::StartLive(vec![0x2F]));
    let before = only(&rows(&mut worker, &sink, 4), 0x2F);
    assert!(before[0] > 0.0);
    worker.handle(Job::SetOwnValues(with_chain(
        "pid:012F",
        vec![stand_in(OIL, true), stage(1, "INPUT() + 100")],
    )));
    let after = only(&rows(&mut worker, &sink, 4), 0x2F);
    assert_eq!(after[0], before[0] + 100.0);
    let mut taken = vec![source(0, OIL), stage(1, "INPUT() + 200")];
    worker.handle(Job::SetOwnValues(with_chain("pid:012F", taken.clone())));
    let after = only(&rows(&mut worker, &sink, 4), 0x2F);
    assert_eq!(after[0], before[0] + 200.0);
    taken[0].enabled = false;
    worker.handle(Job::SetOwnValues(with_chain("pid:012F", taken)));
    assert!(only(&rows(&mut worker, &sink, 4), 0x2F).is_empty());
}

#[test]
fn a_chain_reads_another_chain_and_the_value_behind_it() {
    let (mut worker, sink) = worker();
    let mut own = with_chain("pid:012F", vec![stage(0, "[0105] + RAW(0105) * 0 + 1")]);
    own.chains.insert("pid:0105".into(), vec![stage(0, "41")]);
    worker.handle(Job::SetOwnValues(own));
    worker.handle(Job::StartLive(vec![0x2F]));
    let seen = rows(&mut worker, &sink, 4);
    assert_eq!(only(&seen, 0x2F).last(), Some(&42.0), "{seen:?}");
}

#[test]
fn a_chain_without_a_value_hides_the_native_one() {
    let (mut worker, sink) = worker();
    let chain = with_chain("pid:012F", vec![source(0, SILENT)]);
    worker.handle(Job::SetOwnValues(chain));
    worker.handle(Job::StartLive(vec![0x2F]));
    assert!(only(&rows(&mut worker, &sink, 6), 0x2F).is_empty());
}

#[test]
fn another_car_starts_without_the_readings_of_the_last_one() {
    use caruspex_protocols::j1939::params::J1939_KEY_BASE;
    use caruspex_record::BuiltInDerived as D;
    for closed in [true, false] {
        let (mut worker, _) = worker();
        worker.handle(Job::SetOwnValues(OwnValues {
            tank_litres: Some(60.0),
            ..of_car("a")
        }));
        let sent = [
            (0x2F, 80.0),
            (0x0D, 72.0),
            (0x5E, 7.2),
            (J1939_KEY_BASE + 185, 6.0),
        ];
        drive(&mut worker, &sent, 0.0, 3.0);
        near(derived(&worker, D::DistanceToEmpty), 288.0);
        if closed {
            worker.handle(Job::Close);
        }
        worker.handle(Job::SetOwnValues(OwnValues {
            tank_litres: Some(100.0),
            ..of_car("b")
        }));
        for value in [D::FuelRemaining, D::FuelEconomy, D::DistanceToEmpty] {
            assert_eq!(worker.eval_built_in_derived(value), None, "{value:?}");
        }
        // This one has an air mass sensor and no [015E]: about 4.8 l/h.
        drive(&mut worker, &[(0x10, 14.6), (0x0D, 50.0)], 4.0, 4.0);
        let rate = derived(&worker, D::FuelRate);
        assert!((4.5..5.1).contains(&rate), "{rate}");
    }
}

#[test]
fn an_old_engine_speed_does_not_turn_the_fuel_off() {
    use caruspex_record::BuiltInDerived as D;
    let (mut worker, _) = worker();
    // Ignition on, one look at the engine speed. Then only speed and flow.
    let start = [(0x0C, 0.0), (0x0D, 0.0), (0x5E, 0.0)];
    drive(&mut worker, &start, 0.0, 0.0);
    drive(&mut worker, &[(0x0D, 72.0), (0x5E, 7.2)], 10.0, 110.0);
    near(derived(&worker, D::DistanceAllTime), 2.0);
    near(derived(&worker, D::FuelUsedAllTime), 0.2);
}

#[test]
fn a_pause_without_readings_counts_as_in_the_trip_computer() {
    use caruspex_record::BuiltInDerived as D;
    let (mut worker, _) = worker();
    let mut trip = caruspex_analysis::trip_computer::TripComputer::new(Default::default());
    let sent = [(0x0C, 2000.0), (0x0D, 50.0), (0x5E, 6.0)];
    // Ten minutes, the computer sleeps for an hour, and ten seconds more.
    for (from, to) in [(0, 600), (4200, 4210)] {
        for time in from..=to {
            let time = f64::from(time);
            drive(&mut worker, &sent, time, time);
            for (pid, value) in sent {
                trip.add_sample(pid, value, time);
            }
        }
    }
    let trip = trip.summary();
    let distance = derived(&worker, D::DistanceAllTime);
    let fuel = derived(&worker, D::FuelUsedAllTime);
    assert!((distance - trip.distance_km).abs() < 0.1, "{distance}");
    assert!((fuel - trip.fuel_litres).abs() < 0.02, "{fuel}");
}

#[test]
fn a_car_taken_out_of_the_garage_is_not_written_again() {
    let folder = Folder::new("fuel-deleted");
    let file = crate::worker::fuel_totals_path(&folder.0);
    let (mut worker, _) = worker();
    worker.route.kind = "serial".into();
    worker.fuel_totals.keep_in(Some(&folder.0));
    worker.handle(Job::SetOwnValues(of_car("car-a")));
    drive(&mut worker, &[(0x0D, 72.0)], 0.0, 100.0);
    worker.save_fuel_totals();
    assert!(file.exists());
    crate::worker::fuel_totals_only_cars(&folder.0, |_| false);
    worker.handle(Job::GarageCars(vec!["car-b".into()]));
    worker.save_fuel_totals();
    worker.handle(Job::SetOwnValues(OwnValues::default()));
    assert!(!file.exists());
    // The others go on.
    worker.handle(Job::SetOwnValues(of_car("car-b")));
    drive(&mut worker, &[(0x0D, 72.0)], 200.0, 300.0);
    worker.save_fuel_totals();
    assert!(std::fs::read_to_string(&file).unwrap().contains("car-b"));
}

#[test]
fn a_demo_never_counts_for_a_car_of_the_garage() {
    use caruspex_record::BuiltInDerived as D;
    let folder = Folder::new("fuel-demo");
    let (mut worker, _) = worker();
    worker.fuel_totals.keep_in(Some(&folder.0));
    worker.route.kind = "demo".into();
    worker.handle(Job::SetOwnValues(of_car("car-a")));
    drive(&mut worker, &[(0x0D, 72.0)], 0.0, 100.0);
    near(derived(&worker, D::DistanceAllTime), 2.0);
    worker.route.kind = "serial".into();
    worker.forget_chain_inputs();
    drive(&mut worker, &[(0x0D, 36.0)], 200.0, 300.0);
    near(derived(&worker, D::DistanceAllTime), 1.0);
}

#[test]
fn values_of_the_garage_stay_away_from_the_ai_on_every_way() {
    const RAW: i32 = USER_KEY_BASE + 50;
    const VIA: i32 = USER_KEY_BASE + 51;
    const AGAIN: i32 = USER_KEY_BASE + 52;
    let (mut worker, sink) = worker();
    worker.user_pids.lock().unwrap().extend([
        pid(RAW, "Raw rest", "", "RAW(val{FuelRemaining})"),
        pid(VIA, "Via chain", "", "[0105]"),
        pid(AGAIN, "Via both", "", "RAW(val{Via chain})"),
    ]);
    worker.handle(Job::SetOwnValues(OwnValues {
        tank_litres: Some(60.0),
        chains: with_chain("pid:0105", vec![stage(0, "car{TankCapacity}")]).chains,
        ..of_car("a")
    }));
    worker.along.on.store(true, Ordering::Relaxed);
    worker.handle(Job::StartLive(vec![0x2F, 0x05]));
    worker.handle(Job::StartCustomPoll(vec![OIL, RAW, VIA, AGAIN]));
    let seen = rows(&mut worker, &sink, 12);
    assert_eq!(only(&seen, VIA).last(), Some(&60.0), "{seen:?}");
    assert!(only(&seen, RAW).last().is_some_and(|&v| v > 0.0));
    let kept: Vec<i32> = worker.measured.iter().map(|m| m.key).collect();
    assert!(kept.contains(&OIL) && kept.contains(&0x2F), "{kept:?}");
    for key in [RAW, VIA, AGAIN, 0x05] {
        assert!(!kept.contains(&key), "{key}: {kept:?}");
    }
}

#[test]
fn a_chain_never_asks_a_unit_that_can_set_off_the_alarm() {
    const BODY: i32 = USER_KEY_BASE + 40;
    for family_first in [true, false] {
        for stages in [
            vec![source(0, BODY)],
            vec![stage(0, "val{Body}")],
            vec![stage(0, "INPUT() + [221234]")],
        ] {
            let (mut worker, sink) = worker();
            worker.user_pids.lock().unwrap().push(CustomPid {
                header: "740".into(),
                ..pid(BODY, "Body", "221234", "A")
            });
            // The family can also come to light later.
            if family_first {
                worker.car_family = Some("MG".into());
            }
            worker.handle(Job::SetOwnValues(with_chain("pid:012F", stages)));
            worker.car_family = Some("MG".into());
            worker.handle(Job::StartLive(vec![0x2F]));
            sink.take();
            (0..6).for_each(|_| worker.poll_tick());
            worker.send_waiting();
            assert_eq!(asked(&sink, "221234"), 0);
        }
    }
}

#[test]
fn a_new_trip_does_not_go_on_with_the_one_of_yesterday() {
    use caruspex_record::BuiltInDerived as D;
    let folder = Folder::new("fuel-trip");
    let started = || {
        let (mut worker, _) = worker();
        worker.route.kind = "serial".into();
        worker.fuel_totals.keep_in(Some(&folder.0));
        worker
    };
    let mut yesterday = started();
    yesterday.handle(Job::SetOwnValues(of_car("a")));
    yesterday.handle(Job::SetTripRunning(true));
    drive(&mut yesterday, &[(0x0D, 72.0)], 0.0, 500.0);
    yesterday.save_fuel_totals();
    // The trip is set to zero before the car is known.
    let mut today = started();
    today.handle(Job::ResetFuelTotals {
        scope: FuelResetScope::Trip,
        car: None,
    });
    today.handle(Job::SetTripRunning(true));
    drive(&mut today, &[(0x0D, 72.0)], 0.0, 50.0);
    today.handle(Job::SetOwnValues(of_car("a")));
    drive(&mut today, &[(0x0D, 72.0)], 51.0, 101.0);
    let trip = derived(&today, D::DistanceTrip);
    assert!((1.9..2.1).contains(&trip), "{trip}");
    let all = derived(&today, D::DistanceAllTime);
    assert!((10.9..11.1).contains(&all), "{all}");
    // Without that, a trip goes on after a new start of the app.
    let mut today = started();
    today.handle(Job::SetOwnValues(of_car("a")));
    near(derived(&today, D::DistanceTrip), 10.0);
}

#[test]
fn what_a_trip_cost_so_far_keeps_its_price_over_a_new_start() {
    use caruspex_record::BuiltInDerived as D;
    let folder = Folder::new("fuel-price");
    let at = |price: f64| OwnValues {
        fuel_price_per_litre: Some(price),
        ..of_car("a")
    };
    let (mut first, _) = worker();
    first.route.kind = "serial".into();
    first.fuel_totals.keep_in(Some(&folder.0));
    first.handle(Job::SetOwnValues(at(2.0)));
    first.handle(Job::SetTripRunning(true));
    drive(&mut first, &[(0x5E, 36.0)], 0.0, 1000.0);
    first.handle(Job::SetOwnValues(at(1.0)));
    drive(&mut first, &[(0x5E, 36.0)], 1001.0, 2000.0);
    near(derived(&first, D::TripFuelCost), 30.0);
    first.save_fuel_totals();
    for price in [1.0, 5.0] {
        let (mut second, _) = worker();
        second.route.kind = "serial".into();
        second.fuel_totals.keep_in(Some(&folder.0));
        second.handle(Job::SetOwnValues(at(price)));
        near(derived(&second, D::TripFuelCost), 30.0);
    }
}

#[test]
fn a_fuel_level_that_is_not_read_any_more_expires() {
    use caruspex_record::BuiltInDerived as D;
    let (mut worker, _) = worker();
    worker.handle(Job::SetOwnValues(OwnValues {
        tank_litres: Some(50.0),
        ..of_car("a")
    }));
    drive(&mut worker, &[(0x2F, 90.0)], 0.0, 0.0);
    drive(&mut worker, &[(0x0D, 72.0), (0x5E, 7.2)], 0.0, 299.0);
    near(derived(&worker, D::FuelRemaining), 45.0);
    drive(&mut worker, &[(0x0D, 72.0), (0x5E, 7.2)], 300.0, 310.0);
    assert_eq!(worker.eval_built_in_derived(D::FuelRemaining), None);
    assert_eq!(worker.eval_built_in_derived(D::DistanceToEmpty), None);
}

#[test]
fn the_range_after_a_start_comes_from_the_long_term_average() {
    use caruspex_record::BuiltInDerived as D;
    let (mut worker, _) = worker();
    worker.handle(Job::SetOwnValues(OwnValues {
        tank_litres: Some(50.0),
        ..of_car("a")
    }));
    worker.fuel_totals.fuel_log_l_per_100km = Some(8.0);
    // A minute of idling and ten slow seconds: 40 l are not 66 km.
    drive(
        &mut worker,
        &[(0x2F, 80.0), (0x0D, 0.0), (0x5E, 1.0)],
        0.0,
        60.0,
    );
    drive(
        &mut worker,
        &[(0x2F, 80.0), (0x0D, 20.0), (0x5E, 6.0)],
        61.0,
        70.0,
    );
    let range = derived(&worker, D::DistanceToEmpty);
    assert!((480.0..=500.0).contains(&range), "{range}");
}

#[test]
fn only_the_chains_of_a_circle_stop() {
    const AA: i32 = USER_KEY_BASE + 70;
    let (mut worker, sink) = worker();
    worker.user_pids.lock().unwrap().extend([
        pid(AA, "Aa", "", "val{Bb}+1"),
        pid(AA + 1, "Bb", "", "val{Aa}+1"),
    ]);
    let mut own = with_chain("pid:012F", vec![stage(0, "7")]);
    worker.handle(Job::SetOwnValues(own.clone()));
    assert!(Collect::named(&sink.take(), "chain_warning").is_empty());
    worker.handle(Job::StartLive(vec![0x2F, 0x05]));
    assert_eq!(only(&rows(&mut worker, &sink, 2), 0x2F)[0], 7.0);
    // Two chains that read each other, and the one beside them goes on.
    own.chains
        .insert("pid:0105".into(), vec![stage(0, "[010F]")]);
    own.chains
        .insert("pid:010F".into(), vec![stage(0, "[0105]")]);
    worker.handle(Job::SetOwnValues(own));
    assert_eq!(Collect::named(&sink.take(), "chain_warning").len(), 1);
    let seen = rows(&mut worker, &sink, 4);
    assert_eq!(only(&seen, 0x2F)[0], 7.0);
    assert!(only(&seen, 0x05).is_empty(), "{seen:?}");
}

#[test]
fn the_garage_hears_of_the_stages_now_and_then() {
    let (mut worker, sink) = worker();
    let chain = with_chain("pid:010D", vec![stage(0, "TOT(0:1) + 1")]);
    worker.handle(Job::SetOwnValues(chain));
    worker.handle(Job::StartLive(vec![0x0D]));
    sink.take();
    let start = Instant::now();
    let mut ticks = 0;
    while start.elapsed() < Duration::from_millis(1200) {
        worker.poll_tick();
        ticks += 1;
        std::thread::sleep(Duration::from_millis(10));
    }
    let told = Collect::named(&sink.take(), "chain_stages").len();
    assert!(ticks > 20 && (1..=3).contains(&told), "{told} in {ticks}");
}

#[test]
fn a_stage_that_keeps_its_state_goes_on_after_a_new_start() {
    let folder = Folder::new("chain-stage");
    let run = |keep_state: bool, formula: &str| {
        let (mut worker, sink) = worker();
        worker.kept.keep_in(Some(&folder.0));
        let chain = vec![WorkerChainStage {
            keep_state,
            ..stage(0, formula)
        }];
        worker.handle(Job::SetOwnValues(OwnValues {
            car: "a".into(),
            ..with_chain("pid:012F", chain)
        }));
        worker.handle(Job::StartLive(vec![0x2F]));
        let seen = only(&rows(&mut worker, &sink, 5), 0x2F);
        worker.handle(Job::StopLive);
        *seen.last().expect("a value")
    };
    const COUNTS: &str = "TOT(1:1) * 0 + AVG(100, INPUT() * 0 + 1)";
    let first = run(true, COUNTS);
    assert!(folder.text().contains("pid:012F"), "{}", folder.text());
    run(true, COUNTS);
    assert!(first > 0.0);
    // Ticked off, the file forgets it.
    let (mut worker, _) = worker();
    worker.kept.keep_in(Some(&folder.0));
    let chain = |keep_state| OwnValues {
        car: "a".into(),
        ..with_chain(
            "pid:012F",
            vec![WorkerChainStage {
                keep_state,
                ..stage(0, COUNTS)
            }],
        )
    };
    worker.handle(Job::SetOwnValues(chain(true)));
    worker.handle(Job::SetOwnValues(chain(false)));
    assert!(!folder.text().contains("pid:012F"), "{}", folder.text());
}

#[test]
fn a_chain_of_a_truck_value_reads_other_spns() {
    let (mut worker, _) = worker();
    let mut own = with_chain(
        "spn:96",
        vec![stage(0, "spn{110} + RAW(spn{110}) + INPUT()")],
    );
    own.chains
        .insert("spn:110".into(), vec![stage(0, "INPUT() * 2")]);
    worker.handle(Job::SetOwnValues(own));
    let out = worker.run_spn_chains([(96, 1.0), (110, 10.0)].into(), &[96, 110]);
    assert_eq!(out, [(96, Some(31.0)), (110, Some(20.0))].into());
}

#[test]
fn a_calculated_value_gets_its_chain_from_an_own_formula() {
    use caruspex_record::BuiltInDerived as D;
    let (mut worker, _) = worker();
    // The value is in percent, so the stage says how it becomes litres.
    let half = WorkerChainStage {
        factor: 0.5,
        ..source(0, TWICE)
    };
    let chain = with_chain("val:FuelRemaining", vec![half]);
    worker.handle(Job::SetOwnValues(chain));
    let (_, readings, _) = worker.ask_custom(&[D::FuelRemaining.key(), TWICE]);
    assert!(readings[0].ok && readings[1].ok, "{readings:?}");
    near(readings[0].value.value, readings[1].value.value / 2.0);
}

#[test]
fn the_trip_computer_gets_the_fuel_rate_of_a_chain() {
    let (mut worker, _) = worker();
    worker.supported.remove(&0x5E);
    worker.handle(Job::SetTripRunning(true));
    assert!(!worker.trip_poll_needs().contains(&0x5E));
    worker.handle(Job::SetOwnValues(with_chain(
        "pid:015E",
        vec![source(0, OIL)],
    )));
    assert!(worker.trip_poll_needs().contains(&0x5E));
}

#[test]
fn a_chain_holds_still_while_its_input_is_missing() {
    let (mut worker, _) = worker();
    set_chain(&mut worker, "spn:96", &["INTEGRAL(INPUT())"]);
    let total = |worker: &mut Worker, value: Option<f64>| {
        let sent = value.map(|v| (96, v)).into_iter().collect();
        worker.run_spn_chains(sent, &[96])[&96]
    };
    total(&mut worker, Some(1000.0));
    assert_eq!(total(&mut worker, None), None);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(total(&mut worker, Some(1000.0)), Some(0.0));
    std::thread::sleep(Duration::from_millis(20));
    assert!(total(&mut worker, Some(1000.0)).unwrap() > 0.0);
}

#[test]
fn raw_means_a_calculated_value_without_its_chain() {
    use caruspex_record::BuiltInDerived as D;
    const BOTH: i32 = USER_KEY_BASE + 60;
    let (mut worker, _) = worker();
    let list = Arc::clone(&worker.user_pids);
    list.lock().unwrap().push(pid(
        BOTH,
        "Both",
        "",
        "RAW(val{FuelRemaining}) + 1000 * val{FuelRemaining}",
    ));
    worker.handle(Job::SetOwnValues(OwnValues {
        tank_litres: Some(50.0),
        chains: with_chain("val:FuelRemaining", vec![stage(0, "INPUT() * 0 + 7")]).chains,
        ..of_car("a")
    }));
    drive(&mut worker, &[(0x2F, 50.0)], 0.0, 0.0);
    let (_, readings, _) = worker.ask_custom(&[D::FuelRemaining.key(), BOTH]);
    near(readings[0].value.value, 7.0);
    near(readings[1].value.value, 7025.0);
}

#[test]
fn a_shown_calculated_value_asks_for_what_it_is_worked_out_from() {
    use caruspex_record::BuiltInDerived;
    let (mut w, _) = worker();
    w.obd_ready = true;
    w.supported = [0x0C, 0x0D, 0x10, 0x2F].into();

    // Nobody shows one: nothing is asked for them.
    w.start_live(vec![0x0C]);
    assert_eq!(w.poll_pids, [0x0C]);

    w.start_custom_poll(vec![BuiltInDerived::FuelRate.key()]);
    assert_eq!(w.poll_pids, [0x0C, 0x10]);
    w.start_custom_poll(vec![BuiltInDerived::DistanceTrip.key()]);
    assert_eq!(w.poll_pids, [0x0C, 0x0D]);
    w.start_custom_poll(vec![BuiltInDerived::DistanceToEmpty.key()]);
    assert_eq!(w.poll_pids, [0x0C, 0x0D, 0x10, 0x2F]);

    // Never what the car does not have.
    w.supported = [0x0C, 0x0D].into();
    w.start_custom_poll(vec![BuiltInDerived::FuelRemaining.key()]);
    assert_eq!(w.poll_pids, [0x0C]);

    // The page is closed: nothing goes on behind it.
    w.stop_page_live();
    assert!(w.fuel_poll_pids.is_empty() && !w.poll_timer.active);
}

#[test]
fn garage_derived_values_work_in_formulas_and_stay_out_of_ai() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, sink) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-garage",
        "derivedValues": {
            "DistanceSavedTrips": 100.0,
            "FuelUsedSavedTrips": 8.0,
            "FuelCostSavedTrips": 14.0,
            "FuelEconomySavedTrips": 12.5,
            "FuelCostFuelLog": 72.0
        }
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));
    #[cfg(desktop)]
    worker.along.on.store(true, Ordering::Relaxed);

    let derived = TWICE + 500;
    worker.user_pids.lock().unwrap().push(pid(
        derived,
        "Double saved distance",
        "",
        "val{DistanceSavedTrips} * 2",
    ));
    let keys = [
        BuiltInDerived::DistanceSavedTrips.key(),
        BuiltInDerived::FuelUsedSavedTrips.key(),
        BuiltInDerived::FuelCostSavedTrips.key(),
        BuiltInDerived::FuelEconomySavedTrips.key(),
        BuiltInDerived::FuelCostFuelLog.key(),
        derived,
    ];
    let (_, readings, _) = worker.ask_custom(&keys);
    assert!(readings.iter().all(|r| r.ok), "{readings:?}");
    assert_eq!(readings[0].value.value, 100.0);
    assert_eq!(readings[1].value.value, 8.0);
    assert_eq!(readings[2].value.value, 14.0);
    assert_eq!(readings[3].value.value, 12.5);
    assert_eq!(readings[4].value.value, 72.0);
    assert_eq!(readings[5].value.value, 200.0);
    assert!(readings.iter().all(|r| r.from_garage), "{readings:?}");

    #[cfg(desktop)]
    {
        worker.custom_poll_keys = vec![OIL, BuiltInDerived::DistanceSavedTrips.key(), derived];
        let shown = rows(&mut worker, &sink, 3);
        assert!(of(&shown, BuiltInDerived::DistanceSavedTrips.key()).is_some());
        assert_eq!(of(&shown, derived).map(|r| r.1), Some(200.0));
        assert!(worker.measured.iter().any(|m| m.key == OIL));
        assert!(
            worker.measured.iter().all(|m| m.key == OIL),
            "{:?}",
            worker.measured
        );
    }
    let _ = sink;
}

#[test]
fn user_own_value_overrides_garage_derived_and_warns() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-override",
        "derivedValues": {
            "DistanceSavedTrips": 100.0
        }
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));

    let user_key = TWICE + 501;
    let reader_key = TWICE + 502;
    {
        let mut list = worker.user_pids.lock().unwrap();
        list.push(pid(user_key, "DistanceSavedTrips", "", "42"));
        list.push(pid(
            reader_key,
            "Read distance",
            "",
            "val{DistanceSavedTrips}",
        ));
    }
    let (_, readings, _) = worker.ask_custom(&[reader_key]);
    assert!(readings[0].ok, "{readings:?}");
    assert_eq!(readings[0].value.value, 42.0);

    let mut pool = worker.user_pids.lock().unwrap().clone();
    pool.extend(BuiltInDerived::all_pids());
    let warns = caruspex_record::ambiguities("val{DistanceSavedTrips}", &pool);
    assert_eq!(warns.len(), 1, "{warns:?}");
}

#[test]
fn garage_totals_work_when_the_integrator_is_off() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-garage-off",
        "integratorOn": false,
        "derivedValues": {
            "DistanceSavedTrips": 100.0,
            "FuelUsedSavedTrips": 8.0,
            "FuelCostSavedTrips": 14.0,
            "FuelEconomySavedTrips": 12.5,
            "FuelCostFuelLog": 72.0
        }
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));
    assert!(!worker.own.integrator_on);
    let formula = TWICE + 520;
    worker.user_pids.lock().unwrap().push(pid(
        formula,
        "Double saved distance",
        "",
        "val{DistanceSavedTrips} * 2",
    ));
    let (_, readings, _) = worker.ask_custom(&[BuiltInDerived::DistanceSavedTrips.key(), formula]);
    assert!(readings.iter().all(|r| r.ok), "{readings:?}");
    assert_eq!(readings[0].value.value, 100.0);
    assert_eq!(readings[1].value.value, 200.0);
}

#[test]
fn built_in_values_of_597_stay_withheld_from_ai() {
    use caruspex_record::BuiltInDerived;
    assert!(BuiltInDerived::FuelEconomy.from_garage());
    assert!(BuiltInDerived::DistanceTrip.from_garage());
    assert!(BuiltInDerived::FuelEconomyFuelLog.from_garage());
    assert!(BuiltInDerived::DistanceSavedTrips.from_garage());
}

#[test]
fn lifetime_and_truck_derived_values_have_no_data_until_read_and_work_in_formulas() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, sink) = worker();

    let dist = BuiltInDerived::VehicleLifetimeDistance.key();
    let fuel = BuiltInDerived::VehicleLifetimeFuel.key();
    let econ = BuiltInDerived::VehicleLifetimeEconomy.key();
    let recent = BuiltInDerived::VehicleRecentEconomy.key();
    let truck = BuiltInDerived::TruckFuelEconomy.key();

    let derived = TWICE + 420;
    worker.user_pids.lock().unwrap().push(pid(
        derived,
        "Lifetime L per 100",
        "",
        "100 / val{VehicleLifetimeEconomy}",
    ));

    // Before the user presses read_lifetime or runs a truck check, none have data.
    let (_, before, _) = worker.ask_custom(&[dist, fuel, econ, recent, truck, derived]);
    assert!(before.iter().all(|r| !r.ok));

    // Publishing a LifetimeRow exposes all four values and emits live rows.
    sink.take();
    let sample = crate::rows::LifetimeRow {
        confirmed: false,
        distance_km: 50_000.0,
        fuel_litres: 4_000.0,
        consumption: 8.0,
        recent_distance_km: 200.0,
        recent_consumption: 10.0,
        engine_hours: 1_200.0,
        average_speed: 41.7,
    };
    worker.publish_lifetime_values(Some(&sample));
    worker.publish_derived_values(&[(BuiltInDerived::TruckFuelEconomy, Some(100.0 / 32.0))]);

    let (_, after, _) = worker.ask_custom(&[dist, fuel, econ, recent, truck, derived]);
    assert!(after.iter().all(|r| r.ok));
    assert_eq!(after[0].value.value, 50_000.0);
    assert_eq!(after[1].value.value, 4_000.0);
    assert_eq!(after[2].value.value, 12.5);
    assert_eq!(after[3].value.value, 10.0);
    assert_eq!(after[4].value.value, 3.125);
    assert_eq!(after[5].value.value, 8.0);
}

#[test]
fn user_own_value_overrides_lifetime_derived_value_and_warns() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    worker.publish_derived_values(&[(BuiltInDerived::TruckFuelEconomy, Some(3.125))]);

    let custom_override = TWICE + 430;
    let reader_formula = TWICE + 431;
    let user_list = vec![
        pid(custom_override, "TruckFuelEconomy", "", "4.5"),
        pid(
            reader_formula,
            "Reads truck econ",
            "",
            "val{TruckFuelEconomy}",
        ),
    ];
    *worker.user_pids.lock().unwrap() = user_list.clone();

    let (_, readings, _) = worker.ask_custom(&[reader_formula]);
    assert_eq!(readings.len(), 1);
    assert!(readings[0].ok);
    assert_eq!(readings[0].value.value, 4.5);

    let rows = crate::custom_pids::to_rows(&user_list, &user_list, None);
    assert_eq!(rows[1].unclear.len(), 1);
    assert_eq!(rows[1].unclear[0].used, "TruckFuelEconomy");
    assert_eq!(
        rows[1].unclear[0].others,
        vec![BuiltInDerived::TruckFuelEconomy.pid().name]
    );
}

#[test]
fn lifetime_and_truck_values_stay_available_to_ai_unless_a_chain_governs_them() {
    use caruspex_record::BuiltInDerived;
    for derived in [
        BuiltInDerived::VehicleLifetimeDistance,
        BuiltInDerived::VehicleLifetimeFuel,
        BuiltInDerived::VehicleLifetimeEconomy,
        BuiltInDerived::VehicleRecentEconomy,
        BuiltInDerived::TruckFuelEconomy,
    ] {
        assert!(!derived.from_garage(), "{derived:?}");
    }
    assert!(BuiltInDerived::FuelEconomy.from_garage());
    assert!(BuiltInDerived::DistanceSavedTrips.from_garage());

    let (mut worker, _) = worker();
    let sample = crate::rows::LifetimeRow {
        confirmed: false,
        distance_km: 50_000.0,
        fuel_litres: 4_000.0,
        consumption: 8.0,
        recent_distance_km: 200.0,
        recent_consumption: 10.0,
        engine_hours: 1_200.0,
        average_speed: 41.7,
    };
    worker.publish_lifetime_values(Some(&sample));
    worker.publish_derived_values(&[(BuiltInDerived::TruckFuelEconomy, Some(3.125))]);
    let formula = TWICE + 530;
    worker.user_pids.lock().unwrap().push(pid(
        formula,
        "Reads lifetime economy",
        "",
        "val{VehicleLifetimeEconomy}",
    ));
    let econ = BuiltInDerived::VehicleLifetimeEconomy.key();
    let (_, readings, _) =
        worker.ask_custom(&[econ, formula, BuiltInDerived::TruckFuelEconomy.key()]);
    assert!(readings.iter().all(|r| r.ok), "{readings:?}");
    assert!(
        readings.iter().all(|r| !r.from_garage),
        "unchained lifetime readings are vehicle data: {readings:?}"
    );

    set_chain(&mut worker, "val:VehicleLifetimeEconomy", &["INPUT() * 2"]);
    let (_, chained, _) = worker.ask_custom(&[econ, formula]);
    assert!(chained.iter().all(|r| r.ok), "{chained:?}");
    assert_eq!(chained[0].value.value, chained[1].value.value);
    assert_eq!(chained[0].value.value, 25.0);
    assert!(chained[0].from_garage, "{chained:?}");
    assert!(
        chained[1].from_garage,
        "formula reading a chained lifetime value must be withheld: {chained:?}"
    );
}

#[test]
fn lifetime_and_truck_values_work_when_the_integrator_is_off() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-lifetime-off",
        "integratorOn": false
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));
    assert!(!worker.own.integrator_on);
    let sample = crate::rows::LifetimeRow {
        confirmed: false,
        distance_km: 50_000.0,
        fuel_litres: 4_000.0,
        consumption: 8.0,
        recent_distance_km: 200.0,
        recent_consumption: 10.0,
        engine_hours: 1_200.0,
        average_speed: 41.7,
    };
    worker.publish_lifetime_values(Some(&sample));
    worker.publish_derived_values(&[(BuiltInDerived::TruckFuelEconomy, Some(3.125))]);
    let formula = TWICE + 531;
    worker.user_pids.lock().unwrap().push(pid(
        formula,
        "Lifetime L per 100 off",
        "",
        "100 / val{VehicleLifetimeEconomy}",
    ));
    let (_, readings, _) = worker.ask_custom(&[
        BuiltInDerived::VehicleLifetimeDistance.key(),
        BuiltInDerived::VehicleLifetimeFuel.key(),
        BuiltInDerived::VehicleLifetimeEconomy.key(),
        BuiltInDerived::VehicleRecentEconomy.key(),
        BuiltInDerived::TruckFuelEconomy.key(),
        formula,
    ]);
    assert!(readings.iter().all(|r| r.ok), "{readings:?}");
    assert_eq!(readings[0].value.value, 50_000.0);
    assert_eq!(readings[2].value.value, 12.5);
    assert_eq!(readings[4].value.value, 3.125);
    assert_eq!(readings[5].value.value, 8.0);
}

fn battery_round(
    pack: &str,
    values: &[(&str, f64)],
) -> (Vec<CustomPid>, Vec<caruspex_record::CustomReading>) {
    let named = caruspex_record::pack_values_en(pack);
    let mut list = Vec::new();
    let mut readings = Vec::new();
    for (name, value) in values {
        let pid = named
            .iter()
            .find(|v| v.short_en == *name)
            .unwrap_or_else(|| panic!("{pack} has no {name}"))
            .pid
            .clone();
        let mut reading = caruspex_record::CustomReading {
            ok: true,
            answered: true,
            ..Default::default()
        };
        reading.value.key = pid.key;
        reading.value.value = *value;
        list.push(pid);
        readings.push(reading);
    }
    (list, readings)
}

#[test]
fn battery_app_values_follow_the_pack_readings_and_work_in_formulas() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    let keys: Vec<i32> = [
        BuiltInDerived::BatteryHealth,
        BuiltInDerived::BatteryPower,
        BuiltInDerived::BatteryCellSpread,
        BuiltInDerived::BatteryCharge,
        BuiltInDerived::BatteryTemperature,
    ]
    .iter()
    .map(|v| v.key())
    .collect();
    let derived = TWICE + 440;
    worker.user_pids.lock().unwrap().push(pid(
        derived,
        "Spread in mV",
        "",
        "val{BatteryCellSpread} * 1000",
    ));

    // Nothing read from a battery pack yet.
    let (_, before, _) = worker.ask_custom(&keys);
    assert!(before.iter().all(|r| !r.ok));

    let pack = "hyundai-kona-niro-ev";
    let (list, readings) = battery_round(
        pack,
        &[
            ("SOH", 88.0),
            ("Batt V", 360.0),
            ("Batt A", -50.0),
            ("Cell V max", 3.72),
            ("Cell V min", 3.70),
            ("SOC display", 64.0),
            ("Batt T max", 25.0),
        ],
    );
    let rows = worker.battery_rows_after(&list, &readings);
    assert_eq!(rows.len(), 5);
    let (_, after, _) = worker.ask_custom(&[keys[0], keys[1], keys[2], keys[3], keys[4], derived]);
    assert!(after.iter().all(|r| r.ok), "{after:?}");
    assert_eq!(after[0].value.value, 88.0);
    assert_eq!(after[1].value.value, -18.0);
    assert!((after[2].value.value - 0.02).abs() < 1e-9);
    assert_eq!(after[3].value.value, 64.0);
    assert_eq!(after[4].value.value, 25.0);
    assert!((after[5].value.value - 20.0).abs() < 1e-6);

    // A round of other values leaves them as they are.
    let (oil, oil_readings, _) = worker.ask_custom(&[OIL]);
    assert!(worker.battery_rows_after(&oil, &oil_readings).is_empty());
    let (_, still, _) = worker.ask_custom(&keys);
    assert!(still.iter().all(|r| r.ok));
}

#[test]
fn battery_values_stay_available_to_ai_unless_a_chain_governs_them() {
    use caruspex_record::BuiltInDerived;
    for derived in [
        BuiltInDerived::BatteryHealth,
        BuiltInDerived::BatteryPower,
        BuiltInDerived::BatteryCellSpread,
        BuiltInDerived::BatteryCharge,
        BuiltInDerived::BatteryTemperature,
    ] {
        assert!(!derived.from_garage(), "{derived:?}");
    }
    assert!(!BuiltInDerived::VehicleLifetimeEconomy.from_garage());
    assert!(BuiltInDerived::FuelEconomy.from_garage());

    let (mut worker, _) = worker();
    let (list, readings) = battery_round(
        "hyundai-kona-niro-ev",
        &[
            ("SOH", 88.0),
            ("Batt V", 360.0),
            ("Batt A", -50.0),
            ("Cell V max", 3.72),
            ("Cell V min", 3.70),
            ("SOC display", 64.0),
            ("Batt T max", 25.0),
        ],
    );
    worker.battery_rows_after(&list, &readings);
    let formula = TWICE + 540;
    worker.user_pids.lock().unwrap().push(pid(
        formula,
        "Reads battery health",
        "",
        "val{BatteryHealth}",
    ));
    let health = BuiltInDerived::BatteryHealth.key();
    let (_, plain, _) = worker.ask_custom(&[health, formula]);
    assert!(plain.iter().all(|r| r.ok), "{plain:?}");
    assert_eq!(plain[0].value.value, plain[1].value.value);
    assert!(
        plain.iter().all(|r| !r.from_garage),
        "unchained battery readings are vehicle data: {plain:?}"
    );

    set_chain(&mut worker, "val:BatteryHealth", &["INPUT() * 2"]);
    let (_, chained, _) = worker.ask_custom(&[health, formula]);
    assert!(chained.iter().all(|r| r.ok), "{chained:?}");
    assert_eq!(chained[0].value.value, chained[1].value.value);
    assert_eq!(chained[0].value.value, 176.0);
    assert!(chained[0].from_garage, "{chained:?}");
    assert!(
        chained[1].from_garage,
        "formula reading a chained battery value must be withheld: {chained:?}"
    );
}

#[test]
fn battery_values_work_when_the_integrator_is_off() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-battery-off",
        "integratorOn": false
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));
    assert!(!worker.own.integrator_on);
    let (list, readings) = battery_round(
        "hyundai-kona-niro-ev",
        &[
            ("SOH", 88.0),
            ("Batt V", 360.0),
            ("Batt A", -50.0),
            ("Cell V max", 3.72),
            ("Cell V min", 3.70),
            ("SOC display", 64.0),
            ("Batt T max", 25.0),
        ],
    );
    worker.battery_rows_after(&list, &readings);
    let formula = TWICE + 541;
    worker.user_pids.lock().unwrap().push(pid(
        formula,
        "Spread in mV off",
        "",
        "val{BatteryCellSpread} * 1000",
    ));
    let (_, after, _) = worker.ask_custom(&[
        BuiltInDerived::BatteryHealth.key(),
        BuiltInDerived::BatteryPower.key(),
        BuiltInDerived::BatteryCellSpread.key(),
        BuiltInDerived::BatteryCharge.key(),
        BuiltInDerived::BatteryTemperature.key(),
        formula,
    ]);
    assert!(after.iter().all(|r| r.ok), "{after:?}");
    assert_eq!(after[0].value.value, 88.0);
    assert_eq!(after[1].value.value, -18.0);
    assert!((after[2].value.value - 0.02).abs() < 1e-9);
    assert_eq!(after[3].value.value, 64.0);
    assert_eq!(after[4].value.value, 25.0);
    assert!((after[5].value.value - 20.0).abs() < 1e-6);
}

#[test]
fn trip_derived_values_follow_the_trip_computer_and_work_in_formulas() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, sink) = worker();
    let keys: Vec<i32> = [
        BuiltInDerived::TripIdleTime,
        BuiltInDerived::TripIdleFuel,
        BuiltInDerived::TripIdleFuelRate,
        BuiltInDerived::TripCO2,
        BuiltInDerived::TripCO2PerKm,
        BuiltInDerived::TripAvgSpeed,
        BuiltInDerived::TripMovingAvgSpeed,
        BuiltInDerived::TripMaxSpeed,
    ]
    .iter()
    .map(|v| v.key())
    .collect();
    let derived = TWICE + 440;
    worker.user_pids.lock().unwrap().push(pid(
        derived,
        "Idle fuel in ml",
        "",
        "val{TripIdleFuel} * 1000",
    ));

    // No trip yet: the trip values have no data, not 0.
    let (_, before, _) = worker.ask_custom(&keys);
    assert!(before.iter().all(|r| !r.ok), "{before:?}");

    let mut trip = crate::measure::Trip::default();
    {
        trip.start();
        for t in 0..=600 {
            let t = f64::from(t);
            for (pid, value) in [(0x0D, 0.0), (0x0C, 800.0), (0x5E, 0.8)] {
                trip.feed(&crate::rows::LiveRow {
                    pid,
                    value,
                    time: t,
                    ..Default::default()
                });
            }
        }
        for t in 601..=1200 {
            let t = f64::from(t);
            for (pid, value) in [(0x0D, 100.0), (0x0C, 2200.0), (0x5E, 6.0)] {
                trip.feed(&crate::rows::LiveRow {
                    pid,
                    value,
                    time: t,
                    ..Default::default()
                });
            }
        }
    }
    let expected = trip.metrics().map(|v| v.expect("the trip has it"));
    *sink.1.lock().unwrap() = trip;

    let mut asked = keys.clone();
    asked.push(derived);
    let (_, after, _) = worker.ask_custom(&asked);
    assert!(after.iter().all(|r| r.ok), "{after:?}");
    for (reading, value) in after.iter().zip(expected) {
        assert!(
            (reading.value.value - value).abs() < 1e-6,
            "{reading:?} {value}"
        );
    }
    assert!(expected[0] > 500.0, "{expected:?}");
    assert!(expected[1] > 0.1, "{expected:?}");
    assert!((expected[2] - 0.8).abs() < 0.05, "{expected:?}");
    assert!(expected[7] >= 100.0, "{expected:?}");
    assert!((after[8].value.value - expected[1] * 1000.0).abs() < 1e-3);
}

#[test]
fn trip_values_follow_the_original_garage_classification() {
    use caruspex_record::BuiltInDerived;
    for derived in [
        BuiltInDerived::TripIdleFuel,
        BuiltInDerived::TripIdleFuelRate,
        BuiltInDerived::TripCO2,
        BuiltInDerived::TripCO2PerKm,
    ] {
        assert!(derived.from_garage(), "{derived:?}");
    }
    for derived in [
        BuiltInDerived::TripIdleTime,
        BuiltInDerived::TripAvgSpeed,
        BuiltInDerived::TripMovingAvgSpeed,
        BuiltInDerived::TripMaxSpeed,
    ] {
        assert!(!derived.from_garage(), "{derived:?}");
    }
    assert!(!BuiltInDerived::BatteryHealth.from_garage());
    assert!(!BuiltInDerived::TruckFuelEconomy.from_garage());
    assert!(BuiltInDerived::DistanceSavedTrips.from_garage());
    assert!(BuiltInDerived::FuelEconomy.from_garage());

    let (mut worker, sink) = worker();
    let mut trip = crate::measure::Trip::default();
    {
        trip.start();
        for t in 0..=600 {
            let t = f64::from(t);
            for (pid, value) in [(0x0D, 0.0), (0x0C, 800.0), (0x5E, 0.8)] {
                trip.feed(&crate::rows::LiveRow {
                    pid,
                    value,
                    time: t,
                    ..Default::default()
                });
            }
        }
        for t in 601..=1200 {
            let t = f64::from(t);
            for (pid, value) in [(0x0D, 100.0), (0x0C, 2200.0), (0x5E, 6.0)] {
                trip.feed(&crate::rows::LiveRow {
                    pid,
                    value,
                    time: t,
                    ..Default::default()
                });
            }
        }
    }
    *sink.1.lock().unwrap() = trip;
    let idle_formula = TWICE + 550;
    let speed_formula = TWICE + 551;
    worker.user_pids.lock().unwrap().extend([
        pid(idle_formula, "Reads idle fuel", "", "val{TripIdleFuel}"),
        pid(
            speed_formula,
            "Reads average speed",
            "",
            "val{TripAvgSpeed}",
        ),
    ]);
    let idle = BuiltInDerived::TripIdleFuel.key();
    let speed = BuiltInDerived::TripAvgSpeed.key();
    let (_, readings, _) = worker.ask_custom(&[
        idle,
        idle_formula,
        speed,
        speed_formula,
        BuiltInDerived::TripIdleTime.key(),
    ]);
    assert!(readings.iter().all(|r| r.ok), "{readings:?}");
    assert_eq!(readings[0].value.value, readings[1].value.value);
    assert_eq!(readings[2].value.value, readings[3].value.value);
    assert!(readings[0].from_garage, "{readings:?}");
    assert!(
        readings[1].from_garage,
        "formula reading withheld trip fuel must be withheld: {readings:?}"
    );
    assert!(!readings[2].from_garage, "{readings:?}");
    assert!(!readings[3].from_garage, "{readings:?}");
    assert!(!readings[4].from_garage, "{readings:?}");

    set_chain(&mut worker, "val:TripAvgSpeed", &["INPUT() * 2"]);
    let (_, chained, _) = worker.ask_custom(&[speed, speed_formula]);
    assert!(chained.iter().all(|r| r.ok), "{chained:?}");
    assert_eq!(chained[0].value.value, chained[1].value.value);
    assert!(chained[0].from_garage, "{chained:?}");
    assert!(
        chained[1].from_garage,
        "formula reading a chained trip speed must be withheld: {chained:?}"
    );
}

#[test]
fn trip_values_work_when_the_integrator_is_off() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, sink) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-trip-off",
        "integratorOn": false
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));
    assert!(!worker.own.integrator_on);
    let mut trip = crate::measure::Trip::default();
    {
        trip.start();
        for t in 0..=1200 {
            let moving = t > 600;
            let speed = if moving { 50.0 } else { 0.0 };
            for (pid, value) in [(0x0D, speed), (0x0C, 1200.0), (0x5E, 1.8)] {
                trip.feed(&crate::rows::LiveRow {
                    pid,
                    value,
                    time: f64::from(t),
                    ..Default::default()
                });
            }
        }
    }
    let expected = trip.metrics().map(|v| v.expect("the trip has it"));
    *sink.1.lock().unwrap() = trip;
    let formula = TWICE + 552;
    worker.user_pids.lock().unwrap().push(pid(
        formula,
        "Idle fuel in ml off",
        "",
        "val{TripIdleFuel} * 1000",
    ));
    let keys: Vec<i32> = [
        BuiltInDerived::TripIdleTime,
        BuiltInDerived::TripIdleFuel,
        BuiltInDerived::TripIdleFuelRate,
        BuiltInDerived::TripCO2,
        BuiltInDerived::TripCO2PerKm,
        BuiltInDerived::TripAvgSpeed,
        BuiltInDerived::TripMovingAvgSpeed,
        BuiltInDerived::TripMaxSpeed,
    ]
    .iter()
    .map(|v| v.key())
    .collect();
    let mut asked = keys.clone();
    asked.push(formula);
    let (_, after, _) = worker.ask_custom(&asked);
    assert!(after.iter().all(|r| r.ok), "{after:?}");
    for (reading, value) in after.iter().zip(expected) {
        assert!(
            (reading.value.value - value).abs() < 1e-6,
            "{reading:?} {value}"
        );
    }
    assert!((after[8].value.value - expected[1] * 1000.0).abs() < 1e-3);
}

/// The interface has its own list of the calculated values. Keys, names and
/// units must be the same, or a distance is shown as an economy.
#[test]
fn the_list_of_the_interface_has_the_same_names_and_units() {
    use caruspex_record::BuiltInDerived;
    let source = include_str!("../../../src/state/derivedCatalog.ts");
    let seen: Vec<(&str, &str)> = source
        .lines()
        .filter_map(|l| l.trim().strip_prefix("[\""))
        .filter_map(|l| {
            let (name, rest) = l.split_once('"')?;
            let unit = rest.split("\"), \"").nth(1)?;
            Some((name, unit.split('"').next()?))
        })
        .collect();
    let ours: Vec<(&str, &str)> = BuiltInDerived::ALL
        .iter()
        .map(|v| (v.name(), v.unit()))
        .collect();
    assert_eq!(seen, ours);
}

/// What the battery page sends goes through the chain as well. Otherwise the
/// tile jumps between the two values.
#[test]
fn a_battery_value_with_a_chain_is_sent_once_and_from_the_chain() {
    use caruspex_record::BuiltInDerived;
    let (mut worker, _) = worker();
    let health = BuiltInDerived::BatteryHealth.key();
    set_chain(&mut worker, "val:BatteryHealth", &["INPUT() - 8"]);
    let pack = "hyundai-kona-niro-ev";
    let (list, readings) = battery_round(pack, &[("SOH", 88.0), ("SOC display", 64.0)]);
    let rows = worker.battery_rows_after(&list, &readings);
    let seen: Vec<_> = rows.iter().map(|r| (r.pid, r.value, &*r.unit)).collect();
    let charge = BuiltInDerived::BatteryCharge.key();
    assert_eq!(seen, [(health, 80.0, "%"), (charge, 64.0, "%")]);

    // Not measured any more: the tile is empty, it does not keep the 88.
    let (list, mut readings) = battery_round(pack, &[("SOH", 0.0)]);
    readings[0].value.value = 0.0;
    set_chain(&mut worker, "val:BatteryHealth", &[]);
    let rows = worker.battery_rows_after(&list, &readings);
    assert_eq!((rows[0].pid, &*rows[0].text), (health, "\u{a0}"));
}

/// Other packs use the same short name for the 12 V battery.
#[test]
fn only_a_pack_of_a_traction_battery_gives_battery_values() {
    use caruspex_data::pids::PidCategory;
    let (mut worker, _) = worker();
    let other: Vec<CustomPid> = caruspex_record::pack_names()
        .into_iter()
        .filter(|p| caruspex_record::pack_category(p) != PidCategory::HybridEv)
        .flat_map(caruspex_record::pack_values_en)
        .filter(|v| v.short_en == "Batt V" || v.short_en == "SOC")
        .map(|v| v.pid)
        .collect();
    assert!(!other.is_empty());
    let mut reading = caruspex_record::CustomReading {
        ok: true,
        answered: true,
        ..Default::default()
    };
    reading.value.value = 12.6;
    let readings = vec![reading; other.len()];
    assert!(worker.battery_rows_after(&other, &readings).is_empty());
}

fn fuel_row(pid: i32, value: f64, time: f64) -> crate::rows::LiveRow {
    crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    }
}

#[test]
fn fuel_counts_as_requested_only_when_the_cars_fuel_source_is_requested() {
    use caruspex_record::BuiltInDerived;
    let (mut w, _) = worker();
    // The car has [015E], so that is its fuel source.
    w.supported = [0x0C, 0x0D, 0x5E, 0x9D].into();
    w.handle(Job::StartLive(vec![0x0C]));
    assert!(w.poll_pids.contains(&0x0C), "{:?}", w.poll_pids);
    assert!(
        !w.fuel_totals.fuel_in_plan,
        "[010C] alone is not the fuel source"
    );

    w.handle(Job::StartLive(vec![0x0C, 0x9D]));
    assert!(
        !w.fuel_totals.fuel_in_plan,
        "[019D] is not the fuel source of a car that has [015E]"
    );

    w.handle(Job::StartLive(vec![0x0D, 0x5E]));
    assert!(w.fuel_totals.fuel_in_plan);
    assert!(w.fuel_totals.speed_in_plan);
    w.feed_fuel_economy(&[fuel_row(0x0D, 60.0, 0.0), fuel_row(0x5E, 4.0, 0.0)]);
    w.feed_fuel_economy(&[fuel_row(0x0D, 60.0, 1.0), fuel_row(0x5E, 4.0, 1.0)]);
    assert_eq!(w.eval_built_in_derived(BuiltInDerived::FuelRate), Some(4.0));
    let fuel_before = w.fuel_totals.integrator.snapshot().fuel_all_time_l;
    assert!(fuel_before > 0.0);

    // The fuel source leaves the plan, [010C] stays: fuel is not requested,
    // and val{FuelRate} is invalid while it is not.
    w.handle(Job::StartLive(vec![0x0C]));
    assert!(!w.fuel_totals.fuel_in_plan);
    assert_eq!(w.eval_built_in_derived(BuiltInDerived::FuelRate), None);

    // Back after 2 s: the time fuel was not requested adds nothing.
    w.handle(Job::StartLive(vec![0x0D, 0x5E]));
    w.feed_fuel_economy(&[fuel_row(0x5E, 4.0, 3.0)]);
    let fuel_back = w.fuel_totals.integrator.snapshot().fuel_all_time_l;
    assert_eq!(fuel_back, fuel_before);
    w.feed_fuel_economy(&[fuel_row(0x5E, 4.0, 4.0)]);
    assert!(w.fuel_totals.integrator.snapshot().fuel_all_time_l > fuel_back);
}

#[test]
fn a_chain_on_the_fuel_source_counts_only_while_its_inputs_are_requested() {
    let (mut w, _) = worker();
    w.supported = [0x0C, 0x0D, 0x5E].into();
    w.handle(Job::SetOwnValues(with_chain(
        "pid:015E",
        vec![source(0, OIL)],
    )));
    // Nothing asks for [015E]: the chain exists but does not run.
    w.handle(Job::StartLive(vec![0x0C]));
    assert!(!w.fuel_totals.fuel_in_plan, "{:?}", w.poll_pids);

    w.handle(Job::StartLive(vec![0x0D, 0x5E]));
    assert!(w.poll_pids.contains(&OIL) || w.polled_custom().contains(&OIL));
    assert!(w.fuel_totals.fuel_in_plan, "{:?}", w.poll_pids);
}

#[test]
fn a_running_trip_polls_019d_when_it_is_the_cars_fuel_source() {
    let (mut w, _) = worker();
    w.supported = [0x04, 0x0C, 0x0D, 0x2F, 0x9D].into();
    assert_eq!(w.chosen_fuel_source_pids(), vec![0x9D]);
    w.handle(Job::SetTripRunning(true));
    assert!(w.trip_poll_pids.contains(&0x9D), "{:?}", w.trip_poll_pids);
    assert!(w.poll_pids.contains(&0x9D), "{:?}", w.poll_pids);
    assert!(w.poll_pids.contains(&0x0D), "{:?}", w.poll_pids);
    assert!(w.fuel_totals.fuel_in_plan);
}

#[test]
fn a_user_formula_that_reads_the_fuel_source_makes_fuel_requested() {
    let (mut w, _) = worker();
    // The car has [015E], so that is its fuel source.
    w.supported = [0x0C, 0x0D, 0x5E].into();
    let rate = USER_KEY_BASE + 40;
    w.user_pids
        .lock()
        .unwrap()
        .push(pid(rate, "Rate", "", "[015E]*2"));
    w.handle(Job::StartLive(vec![0x0C]));
    assert!(!w.fuel_totals.fuel_in_plan);

    // The formula asks the car for [015E] in its own round.
    w.handle(Job::StartCustomPoll(vec![rate]));
    assert!(w.data_wanted().contains(&0x5E), "{:?}", w.data_wanted());
    assert!(w.fuel_totals.fuel_in_plan);

    w.handle(Job::StartCustomPoll(Vec::new()));
    assert!(!w.fuel_totals.fuel_in_plan);
}

#[test]
fn the_data_wanted_lookup_lists_what_the_plan_polls_and_chains_deliver() {
    let (mut w, _) = worker();
    w.supported = [0x0C, 0x0D, 0x5E, 0x9D].into();
    w.handle(Job::StartLive(vec![0x0D, 0x5E]));
    let wanted = w.data_wanted();
    assert!(
        wanted.contains(&0x0D) && wanted.contains(&0x5E),
        "{wanted:?}"
    );
    assert!(!wanted.contains(&0x9D), "{wanted:?}");
    for &pid in &w.poll_pids {
        assert!(wanted.contains(&pid), "{wanted:?}");
    }
}

#[test]
fn the_fuel_plan_changes_with_the_formulas_and_not_on_every_tick() {
    let (mut w, _) = worker();
    w.supported = [0x0C, 0x0D, 0x5E].into();
    let rate = USER_KEY_BASE + 40;
    w.user_pids
        .lock()
        .unwrap()
        .push(pid(rate, "Rate", "", "[015E]*2+[010D]"));
    w.handle(Job::StartLive(vec![0x0C]));
    w.handle(Job::StartCustomPoll(vec![rate]));
    assert!(w.fuel_totals.fuel_in_plan);
    assert!(w.fuel_totals.speed_in_plan);
    w.poll_tick();
    w.poll_tick();
    assert!(w.fuel_totals.fuel_in_plan);
    assert!(w.fuel_totals.speed_in_plan);

    // A change that was not announced shows that ticks do not look again.
    {
        let mut list = w.user_pids.lock().unwrap();
        let formula = list.iter_mut().find(|p| p.key == rate).unwrap();
        formula.equation = "[010C]*2".into();
    }
    w.poll_tick();
    w.poll_tick();
    assert!(!w.data_wanted().contains(&0x5E));
    assert!(w.fuel_totals.fuel_in_plan);
    assert!(w.fuel_totals.speed_in_plan);

    let file = std::env::temp_dir().join(format!(
        "caruspex-fuel-plan-import-{}.csv",
        std::process::id()
    ));
    let import = |w: &mut Worker, equation: &str| {
        let mut text =
            String::from("Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header");
        text.push('\n');
        text.push_str(&format!("Rate,,,{equation},0,100,%,"));
        text.push('\n');
        std::fs::write(&file, text).unwrap();
        w.handle(Job::ImportCustomCsv(file.to_str().unwrap().to_string()));
    };
    import(&mut w, "[015E]*2");
    let fuel_after_import = w.fuel_totals.fuel_in_plan;
    let speed_after_import = w.fuel_totals.speed_in_plan;
    import(&mut w, "[010D]*2");
    let fuel_after_second = w.fuel_totals.fuel_in_plan;
    let speed_after_second = w.fuel_totals.speed_in_plan;
    std::fs::remove_file(&file).unwrap();
    assert!(fuel_after_import);
    assert!(!speed_after_import);
    assert!(!fuel_after_second);
    assert!(speed_after_second);

    crate::custom_pids::remove(&mut w.user_pids.lock().unwrap(), rate);
    // Removing an imported value only notes down the plan: the AI keeps reading.
    #[cfg(desktop)]
    assert!(!Job::CustomPidsRemoved.goes_before_ai());
    w.handle(Job::CustomPidsRemoved);
    assert!(!w.fuel_totals.fuel_in_plan);
    assert!(!w.fuel_totals.speed_in_plan);
}

/// A car of the garage at a real connection, with 60 l of tank.
fn with_tank(reserve: Option<f64>) -> OwnValues {
    OwnValues {
        tank_litres: Some(60.0),
        fuel_reserve_below_empty_litres: reserve,
        ..of_car("car-a")
    }
}

/// Down to empty 100 s after `from`, and `seconds` more at 72 km/h and 7.2 l/h:
/// 20 m and 2 ml each second.
fn run_below_empty(worker: &mut Worker, from: f64, seconds: f64) {
    let running = [(0x0C, 2000.0), (0x0D, 72.0), (0x5E, 7.2)];
    let level = |pct: f64| [&running[..], &[(0x2F, pct)]].concat();
    drive(worker, &level(1.0), from, from + 99.0);
    drive(worker, &level(0.0), from + 100.0, from + 100.0 + seconds);
}

#[test]
fn below_empty_fuel_and_distance_are_counted_and_the_reserve_is_learned() {
    use caruspex_record::BuiltInDerived as D;
    let (mut worker, sink) = worker();
    worker.route.kind = "serial".into();
    worker.handle(Job::SetOwnValues(with_tank(Some(0.5))));
    worker.fuel_totals.fuel_log_l_per_100km = Some(10.0);
    let learned = |sink: &Collect| Collect::named(&sink.take(), "fuel_reserve_learned");
    // Above empty nothing is used yet, and nothing is said about what is left.
    drive(&mut worker, &[(0x2F, 1.0), (0x0D, 72.0)], -2.0, -1.0);
    near(derived(&worker, D::FuelBelowEmpty), 0.0);
    near(derived(&worker, D::FuelReserveBelowEmpty), 0.5);
    for left in [
        D::FuelReserveRemainingBelowEmpty,
        D::DistanceReserveRemainingBelowEmpty,
    ] {
        assert_eq!(worker.eval_built_in_derived(left), None, "{left:?}");
    }
    run_below_empty(&mut worker, 0.0, 100.0);
    near(derived(&worker, D::FuelBelowEmpty), -0.2);
    near(
        derived(&worker, D::FuelBelowEmptyPercent),
        -0.2 * 100.0 / 60.0,
    );
    near(derived(&worker, D::DistanceBelowEmpty), 2.0);
    near(derived(&worker, D::FuelReserveRemainingBelowEmpty), 0.3);
    // The average of the car comes from its fuel log: 10 km/l.
    near(derived(&worker, D::DistanceReserveRemainingBelowEmpty), 3.0);
    let shown = [D::FuelBelowEmpty, D::FuelReserveBelowEmpty].map(D::key);
    let (_, readings, _) = worker.ask_custom(&shown);
    assert_eq!([true, false], [0, 1].map(|i| readings[i].value.warn));
    // Less than the tank gave before teaches nothing.
    let filled = [(0x0C, 0.0), (0x0D, 0.0), (0x5E, 0.0), (0x2F, 60.0)];
    drive(&mut worker, &filled, 201.0, 205.0);
    assert!(learned(&sink).is_empty());
    near(derived(&worker, D::FuelBelowEmpty), 0.0);
    // More does, once.
    worker.handle(Job::Close);
    worker.route.kind = "serial".into();
    run_below_empty(&mut worker, 1000.0, 400.0);
    assert!(learned(&sink).is_empty());
    worker.handle(Job::Close);
    let events = learned(&sink);
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0]["carId"], "car-a");
    near(events[0]["litres"].as_f64().unwrap(), 0.8);
    worker.handle(Job::Close);
    assert!(learned(&sink).is_empty());
}

#[test]
fn a_reserve_the_owner_sets_stays_and_another_source_starts_anew() {
    use caruspex_record::BuiltInDerived as D;
    let (mut worker, sink) = worker();
    worker.route.kind = "serial".into();
    worker.handle(Job::SetOwnValues(with_tank(None)));
    run_below_empty(&mut worker, 0.0, 100.0);
    // Corrected meanwhile: what runs on does not overwrite it.
    worker.handle(Job::SetOwnValues(with_tank(Some(0.1))));
    near(derived(&worker, D::FuelBelowEmpty), -0.2);
    near(derived(&worker, D::FuelReserveRemainingBelowEmpty), 0.0);
    worker.handle(Job::Close);
    assert!(Collect::named(&sink.take(), "fuel_reserve_learned").is_empty());
    // Another way to read the level, and another end of the sender.
    for (round, other) in [
        OwnValues {
            chains: [("pid:012F".into(), vec![stage(0, "[012F]*2")])].into(),
            ..with_tank(Some(0.1))
        },
        OwnValues {
            fuel_empty_reading_percent: Some(4.0),
            ..with_tank(Some(0.1))
        },
    ]
    .into_iter()
    .enumerate()
    {
        worker.handle(Job::SetOwnValues(with_tank(Some(0.1))));
        worker.route.kind = "serial".into();
        run_below_empty(&mut worker, 1000.0 * (round + 1) as f64, 100.0);
        near(derived(&worker, D::FuelBelowEmpty), -0.2);
        worker.handle(Job::SetOwnValues(other));
        assert_eq!(worker.eval_built_in_derived(D::FuelBelowEmpty), None);
        worker.handle(Job::Close);
        assert!(Collect::named(&sink.take(), "fuel_reserve_learned").is_empty());
    }
}

#[test]
fn a_reserve_of_the_last_moment_is_kept_and_a_demo_teaches_nothing() {
    const ID: &str = "car-0123456789ab";
    let folder = Folder::new("reserve-shutdown");
    std::fs::create_dir_all(&folder.0).unwrap();
    let file = folder.0.join("garage.json");
    let car: crate::garage::GarageCar =
        serde_json::from_value(serde_json::json!({ "id": ID, "name": "A" })).unwrap();
    crate::garage::save(&file, &[car]).unwrap();
    let kept = || crate::garage::load(&file).unwrap()[0].fuel_reserve_below_empty_litres;
    let (mut worker, sink) = worker();
    worker.fuel_totals.learn_into(Some(file.clone()));
    worker.handle(Job::SetOwnValues(OwnValues {
        car: ID.into(),
        ..with_tank(None)
    }));
    for (from, kind, wanted) in [
        (0.0, "demo", None),
        (1000.0, "replay", None),
        (2000.0, "serial", Some(0.2)),
    ] {
        worker.route.kind = kind.into();
        run_below_empty(&mut worker, from, 100.0);
        worker.end_below_empty(true);
        assert_eq!(kept(), wanted, "{kind}");
    }
    // Less does not replace it, and a car that is gone is not made anew.
    crate::garage::learn_reserve(&file, ID, 0.1).unwrap();
    crate::garage::learn_reserve(&file, "car-b", 9.0).unwrap();
    assert_eq!(kept(), Some(0.2));
    assert_eq!(crate::garage::load(&file).unwrap().len(), 1);
    assert!(Collect::named(&sink.take(), "fuel_reserve_learned").is_empty());
    // While the window is there it hears of the demo car, and decides.
    for (from, kind, told) in [(3000.0, "demo", 1), (4000.0, "replay", 0)] {
        worker.route.kind = kind.into();
        run_below_empty(&mut worker, from, 200.0);
        worker.end_below_empty(false);
        let events = Collect::named(&sink.take(), "fuel_reserve_learned");
        assert_eq!(events.len(), told, "{kind}");
        assert!(events.iter().all(|e| e["demo"] == true));
    }
}

#[test]
fn a_level_cannot_be_worked_out_from_what_it_starts() {
    for value in [
        "FuelBelowEmpty",
        "FuelBelowEmptyPercent",
        "DistanceBelowEmpty",
        "FuelReserveRemainingBelowEmpty",
        "DistanceReserveRemainingBelowEmpty",
    ] {
        let (mut worker, sink) = worker();
        let formula = format!("[012F]+val{{{value}}}");
        worker.handle(Job::SetOwnValues(with_chain(
            "pid:012F",
            vec![stage(0, &formula)],
        )));
        worker.handle(Job::StartLive(vec![0x2F]));
        let warned = Collect::named(&sink.take(), "chain_warning");
        assert_eq!(warned.len(), 1, "{value}");
    }
    // The reserve itself does not depend on the level.
    let (mut worker, sink) = worker();
    let fine = vec![stage(0, "[012F]+val{FuelReserveBelowEmpty}*0")];
    worker.handle(Job::SetOwnValues(with_chain("pid:012F", fine)));
    assert!(Collect::named(&sink.take(), "chain_warning").is_empty());
}

#[test]
fn a_chain_on_a_text_valued_standard_pid_is_left_out() {
    let (mut worker, _) = worker();
    // [0103] fuel system status answers with text, [012F] with a number.
    let mut chains = with_chain("pid:0103", vec![stage(0, "7")]).chains;
    chains.extend(with_chain("pid:012F", vec![stage(0, "7")]).chains);
    worker.handle(Job::SetOwnValues(OwnValues {
        chains,
        ..OwnValues::default()
    }));
    assert!(!worker.own.chains.contains_key("pid:0103"));
    assert!(worker.own.chains.contains_key("pid:012F"));
    assert!(!worker.is_chained(0x03));
    assert!(worker.is_chained(0x2F));
}

#[test]
fn detected_fuel_stage_converts_its_source_with_the_cars_tank_size() {
    let (mut worker, sink) = worker();
    worker.supported.remove(&0x2F);
    let key = USER_KEY_BASE + 40;
    let mut source = pid(key, "Fuel litres", "", "25");
    source.unit = "l".into();
    worker.user_pids.lock().unwrap().push(source);

    let mut own = with_chain(
        "pid:012F",
        vec![WorkerChainStage {
            id: "fuel-source-012F".into(),
            owner: "fuel_detect".into(),
            key,
            formula: "INPUT() * 100 / car{TankCapacity}".into(),
            enabled: true,
            ..WorkerChainStage::default()
        }],
    );
    // Tank size is read only for a car in the Garage.
    own.car = "van".into();
    own.tank_litres = Some(100.0);
    worker.handle(Job::SetOwnValues(own.clone()));
    worker.handle(Job::StartLive(vec![0x2F]));
    let seen = only(&rows(&mut worker, &sink, 6), 0x2F);
    assert!(
        !seen.is_empty() && seen.iter().all(|&v| v == 25.0),
        "{seen:?}"
    );

    own.tank_litres = Some(50.0);
    worker.handle(Job::SetOwnValues(own.clone()));
    let seen = only(&rows(&mut worker, &sink, 6), 0x2F);
    assert!(
        !seen.is_empty() && seen.iter().all(|&v| v == 50.0),
        "{seen:?}"
    );

    own.off.insert(key);
    worker.handle(Job::SetOwnValues(own));
    let seen = only(&rows(&mut worker, &sink, 6), 0x2F);
    assert!(seen.is_empty(), "{seen:?}");
}

/// The demo vehicle "J1850 PWM without VIN", which does not answer [012F].
fn pwm_worker() -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    let mut fuel = pid(OIL, "Fuel level", "2216C1", "A*100/255");
    fuel.header = "C410F1".into();
    *worker.user_pids.lock().unwrap() = vec![fuel];
    worker.handle(Job::OpenTransport {
        transport: Box::new(DemoTransport::new(DemoOptions {
            latency_scale: 0.0,
            engine_start_seconds: 0.0,
            pack: caruspex_demo::builtin("j1850-pwm-no-vin"),
            ..DemoOptions::default()
        })),
        protocol_order: "1".into(),
    });
    sink.take();
    (worker, sink)
}

fn fuel_chain(enabled: bool) -> OwnValues {
    with_chain(
        "pid:012F",
        vec![WorkerChainStage {
            id: "fuel-source-012F".into(),
            owner: "fuel_detect".into(),
            key: OIL,
            enabled,
            ..WorkerChainStage::default()
        }],
    )
}

/// The last [012F] row told to the pages, as (value, text).
fn last_fuel(sink: &Collect) -> Option<(f64, String)> {
    Collect::live_rows(&sink.take())
        .iter()
        .filter(|r| r["pid"].as_i64() == Some(0x2F))
        .map(|r| {
            (
                r["value"].as_f64().unwrap(),
                r["text"].as_str().unwrap_or_default().to_string(),
            )
        })
        .next_back()
}

#[test]
fn a_detected_fuel_source_switched_off_or_removed_leaves_no_old_fuel_level() {
    for remove in [false, true] {
        let (mut worker, sink) = pwm_worker();
        assert!(!worker.supported.contains(&0x2F), "{:?}", worker.supported);
        worker.handle(Job::SetOwnValues(fuel_chain(true)));
        worker.handle(Job::StartLive(vec![0x2F]));
        for _ in 0..6 {
            worker.poll_tick();
        }
        worker.send_waiting();
        let shown = last_fuel(&sink).expect("the fuel source delivered [012F]");
        assert!(shown.1.is_empty(), "{shown:?}");

        let next = if remove {
            OwnValues::default()
        } else {
            fuel_chain(false)
        };
        worker.handle(Job::SetOwnValues(next));
        worker.send_waiting();
        let after = last_fuel(&sink);
        assert_eq!(
            after.as_ref().map(|r| r.1.as_str()),
            Some("\u{a0}"),
            "remove={remove}: {after:?}"
        );
    }
}

#[test]
fn a_fuel_level_that_did_not_come_back_three_times_is_not_used_again() {
    use caruspex_record::BuiltInDerived;
    let (mut w, _) = worker();
    w.own.car = "car-level-gap".to_string();
    w.own.tank_litres = Some(100.0);
    w.car_settings = w.own.car_settings();
    w.handle(Job::StartLive(vec![0x2F]));
    w.feed_fuel_economy(&[fuel_row(0x2F, 50.0, 0.0)]);
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::FuelRemaining),
        Some(50.0)
    );
    // [012F] was asked and did not come back, three times in a row.
    for _ in 0..2 {
        w.note_fuel_economy_gaps(&[], &[0x2F]);
        assert_eq!(
            w.eval_built_in_derived(BuiltInDerived::FuelRemaining),
            Some(50.0)
        );
    }
    w.note_fuel_economy_gaps(&[], &[0x2F]);
    assert_eq!(w.eval_built_in_derived(BuiltInDerived::FuelRemaining), None);
}

#[test]
fn a_fuel_input_that_left_the_plan_is_not_used_again() {
    use caruspex_record::BuiltInDerived;
    let (mut w, _) = worker();
    w.own.car = "car-level-plan".to_string();
    w.own.tank_litres = Some(100.0);
    w.car_settings = w.own.car_settings();
    w.handle(Job::StartLive(vec![0x2F]));
    w.feed_fuel_economy(&[fuel_row(0x2F, 50.0, 0.0)]);
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::FuelRemaining),
        Some(50.0)
    );
    // [012F] is no longer asked: its last reading says nothing now.
    w.handle(Job::StartLive(vec![0x0D]));
    assert_eq!(w.eval_built_in_derived(BuiltInDerived::FuelRemaining), None);
    // Asked again, it counts again only with a new reading.
    w.handle(Job::StartLive(vec![0x2F]));
    assert_eq!(w.eval_built_in_derived(BuiltInDerived::FuelRemaining), None);
    w.feed_fuel_economy(&[fuel_row(0x2F, 40.0, 2.0)]);
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::FuelRemaining),
        Some(40.0)
    );
}

/// A demo car whose fuel answers the test chooses. Every answer is a whole
/// ELM327 line, as the adapter gives it: CAN [012F], or Ford Mode 22 2216C1
/// on J1850 PWM, which only answers at header C410F1.
#[derive(Default)]
struct FuelAnswers {
    active: bool,
    /// The fuel byte, or None for NO DATA.
    level: Option<u8>,
    header: String,
    headers: bool,
    asked: usize,
    wrong_header: usize,
}

struct FuelCar {
    inner: DemoTransport,
    ford: bool,
    state: Arc<std::sync::Mutex<FuelAnswers>>,
    reply: Vec<u8>,
}

fn j1850_line(payload: &[u8]) -> String {
    let mut frame = vec![0xC4, 0xF1, 0x10];
    frame.extend_from_slice(payload);
    let mut crc = 0xFFu8;
    for &b in &frame {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x1D
            } else {
                crc << 1
            };
        }
    }
    frame.push(crc ^ 0xFF);
    frame
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

impl caruspex_link::Transport for FuelCar {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = String::from_utf8_lossy(data)
            .trim()
            .replace(' ', "")
            .to_ascii_uppercase();
        let mut s = self.state.lock().unwrap();
        if let Some(header) = command.strip_prefix("ATSH") {
            s.header = header.to_string();
        }
        match command.as_str() {
            "ATH1" => s.headers = true,
            "ATH0" => s.headers = false,
            "ATZ" | "ATD" | "ATWS" => {
                s.header.clear();
                s.headers = false;
            }
            _ => {}
        }
        let request = if self.ford { "2216C1" } else { "012F" };
        let fuel = command == request
            || (command.len() == request.len() + 1 && command.starts_with(request));
        if !s.active || !fuel {
            return caruspex_link::Transport::write(&mut self.inner, data);
        }
        let right_header = !self.ford || s.header == "C410F1";
        if right_header {
            s.asked += 1;
        } else {
            s.wrong_header += 1;
        }
        let line = match s.level.filter(|_| right_header) {
            None => "NO DATA".to_string(),
            Some(level) if self.ford => {
                if s.headers {
                    j1850_line(&[0x62, 0x16, 0xC1, level])
                } else {
                    format!("62 16 C1 {level:02X}")
                }
            }
            Some(level) => {
                if s.headers {
                    format!("7E8 03 41 2F {level:02X} AA AA AA AA")
                } else {
                    format!("41 2F {level:02X}")
                }
            }
        };
        self.reply = format!("{line}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if !self.reply.is_empty() {
            return std::mem::take(&mut self.reply);
        }
        caruspex_link::Transport::read(&mut self.inner, timeout_ms)
    }
    fn flush_input(&mut self) {
        self.reply.clear();
        caruspex_link::Transport::flush_input(&mut self.inner);
    }
    fn name(&self) -> String {
        "fuel level answers".into()
    }
}

struct FuelRun {
    w: Worker,
    ford: bool,
    state: Arc<std::sync::Mutex<FuelAnswers>>,
}

impl FuelRun {
    fn new(ford: bool) -> Self {
        let state = Arc::new(std::sync::Mutex::new(FuelAnswers::default()));
        let sink = Arc::new(Collect::default());
        let mut w = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        w.apply_settings(AppSettings::default());
        let mut own = OwnValues {
            car: "car-fuel-answers".into(),
            // With 255 l, each step of the fuel byte is one litre.
            tank_litres: Some(255.0),
            ..OwnValues::default()
        };
        let pack = if ford {
            let mut fuel = pid(OIL, "Fuel level", "2216C1", "A*100/255");
            fuel.header = "C410F1".into();
            *w.user_pids.lock().unwrap() = vec![fuel];
            own.chains = fuel_chain(true).chains;
            caruspex_demo::builtin("j1850-pwm-no-vin")
        } else {
            None
        };
        w.handle(Job::OpenTransport {
            transport: Box::new(FuelCar {
                inner: DemoTransport::new(DemoOptions {
                    latency_scale: 0.0,
                    engine_start_seconds: 0.0,
                    pack,
                    ..DemoOptions::default()
                }),
                ford,
                state: state.clone(),
                reply: Vec::new(),
            }),
            protocol_order: if ford { "1" } else { "6" }.into(),
        });
        assert_eq!(w.supported.contains(&0x2F), !ford, "{:?}", w.supported);
        w.handle(Job::SetOwnValues(own));
        w.handle(Job::StartLive(vec![0x2F]));
        state.lock().unwrap().active = true;
        Self { w, ford, state }
    }

    /// Polls until the car was asked for the fuel level, and gives the fuel
    /// remaining.
    fn poll(&mut self, level: Option<u8>) -> Option<f64> {
        let before = {
            let mut s = self.state.lock().unwrap();
            s.level = level;
            s.asked
        };
        for _ in 0..8 {
            self.w.poll_tick();
            if self.state.lock().unwrap().asked > before {
                assert_eq!(self.state.lock().unwrap().wrong_header, 0);
                return self.remaining();
            }
        }
        panic!(
            "the car was not asked for the fuel level (Ford: {})",
            self.ford
        );
    }

    fn remaining(&self) -> Option<f64> {
        self.w
            .eval_built_in_derived(caruspex_record::BuiltInDerived::FuelRemaining)
    }

    fn check(&self, actual: Option<f64>, expected: Option<u8>) {
        match (actual, expected) {
            (Some(a), Some(e)) => assert!(
                (a - f64::from(e)).abs() < 1e-6,
                "{a} != {e} (Ford: {})",
                self.ford
            ),
            (None, None) => {}
            _ => panic!("{actual:?} != {expected:?} (Ford: {})", self.ford),
        }
    }

    fn step(&mut self, level: Option<u8>, expected: Option<u8>) {
        let actual = self.poll(level);
        self.check(actual, expected);
    }
}

#[test]
fn one_and_two_missed_fuel_answers_keep_the_level_and_the_third_clears_it() {
    for ford in [false, true] {
        let mut run = FuelRun::new(ford);
        run.step(Some(0xA4), Some(0xA4));
        run.step(None, Some(0xA4));
        run.step(None, Some(0xA4));
        run.step(None, None);
        run.step(None, None);
        // A real answer after that counts again, a real empty tank too.
        run.step(Some(0x00), Some(0x00));
        run.step(None, Some(0x00));
    }
}

#[test]
fn a_fuel_answer_between_missed_ones_starts_the_count_again() {
    for ford in [false, true] {
        let mut run = FuelRun::new(ford);
        run.step(Some(0xA4), Some(0xA4));
        run.step(None, Some(0xA4));
        run.step(None, Some(0xA4));
        run.step(Some(0x9F), Some(0x9F));
        run.step(None, Some(0x9F));
        run.step(None, Some(0x9F));
        // The same answer again is a real answer too.
        run.step(Some(0x9F), Some(0x9F));
        run.step(None, Some(0x9F));
        run.step(None, Some(0x9F));
        run.step(None, None);
    }
}

#[test]
fn failed_fuel_level_rows_count_once_each() {
    let (mut w, _) = worker();
    w.own.car = "car-level-rows".into();
    w.own.tank_litres = Some(100.0);
    w.car_settings = w.own.car_settings();
    w.handle(Job::StartLive(vec![0x2F]));
    let remaining =
        |w: &Worker| w.eval_built_in_derived(caruspex_record::BuiltInDerived::FuelRemaining);
    w.feed_fuel_economy(&[fuel_row(0x2F, 50.0, 0.0)]);
    for (time, expected) in [(1.0, Some(50.0)), (2.0, Some(50.0)), (3.0, None)] {
        let failed = crate::rows::LiveRow {
            pid: 0x2F,
            value: f64::NAN,
            time,
            reason: "NO DATA".into(),
            ..Default::default()
        };
        w.note_fuel_economy_gaps(std::slice::from_ref(&failed), &[]);
        w.feed_fuel_economy(&[failed]);
        assert_eq!(remaining(&w), expected);
    }
    // A missed answer does not renew the time of the last reading.
    w.feed_fuel_economy(&[fuel_row(0x2F, 40.0, 4.0)]);
    w.note_fuel_economy_gaps(&[], &[0x2F]);
    assert_eq!(remaining(&w), Some(40.0));
    w.feed_fuel_economy(&[fuel_row(0x0D, 10.0, 305.0)]);
    assert_eq!(remaining(&w), None);
}

#[test]
fn a_fuel_chain_keeps_its_level_over_missed_answers_but_not_when_it_gives_none() {
    for ford in [false, true] {
        let mut run = FuelRun::new(ford);
        let mut own = run.w.own.clone();
        // 50 % for every answer but an empty tank, where the chain has none.
        let formula = stage(1, "INPUT() / INPUT() * 50");
        let mut stages = if ford {
            fuel_chain(true).chains["pid:012F"].clone()
        } else {
            Vec::new()
        };
        stages.push(formula);
        own.chains.insert("pid:012F".into(), stages);
        run.w.handle(Job::SetOwnValues(own));
        run.w.handle(Job::StartLive(vec![0x2F]));

        let check = |actual: Option<f64>, some: bool| {
            if some {
                assert!(
                    actual.is_some_and(|v| (v - 127.5).abs() < 1e-6),
                    "{actual:?}"
                );
            } else {
                assert_eq!(actual, None);
            }
        };
        check(run.poll(Some(0xA4)), true);
        check(run.poll(None), true);
        check(run.poll(None), true);
        check(run.poll(None), false);
        check(run.poll(Some(0xA4)), true);
        check(run.poll(None), true);
        // The car answered, and the chain gives no value from that answer.
        check(run.poll(Some(0x00)), false);
    }
}

#[test]
fn demo_car_pages_switch_between_missing_fuel_answers() {
    for ford in [false, true] {
        let mut run = FuelRun::new(ford);
        run.step(Some(0xA4), Some(0xA4));
        run.step(None, Some(0xA4));

        // Another page asks only for speed.
        run.w.handle(Job::StartLive(vec![0x0D]));
        assert_eq!(run.remaining(), None);
        run.w.poll_tick();
        run.w.poll_tick();
        assert_eq!(run.remaining(), None);

        // Back to the fuel page: a missed answer brings nothing back.
        run.w.handle(Job::StartLive(vec![0x2F]));
        assert_eq!(run.remaining(), None);
        run.step(None, None);
        run.step(Some(0x80), Some(0x80));
        run.step(None, Some(0x80));
        run.step(None, Some(0x80));

        // Leaving the page after two misses and coming back starts anew.
        run.w.handle(Job::StopLive);
        assert_eq!(run.remaining(), None);
        run.w.handle(Job::StartLive(vec![0x2F]));
        assert_eq!(run.remaining(), None);
        run.step(Some(0x70), Some(0x70));
        run.step(None, Some(0x70));
        run.step(None, Some(0x70));
        run.step(None, None);
    }
}

/// A CAN car that answers scripted fuel-rate inputs one PID at a time. A
/// group request gets NO DATA, so the worker asks each PID on its own.
#[derive(Default)]
struct RateAnswers {
    active: bool,
    headers: bool,
    /// Data bytes of each PID, or None for NO DATA.
    answers: std::collections::BTreeMap<u8, Option<Vec<u8>>>,
    asked: std::collections::BTreeSet<u8>,
}

struct RateCar {
    inner: DemoTransport,
    state: Arc<std::sync::Mutex<RateAnswers>>,
    reply: Vec<u8>,
}

const RATE_PIDS: [u8; 7] = [0x5E, 0x10, 0x44, 0x0B, 0x0F, 0x0C, 0x9D];

fn rate_data(pid: u8) -> Vec<u8> {
    match pid {
        0x5E => vec![0x00, 0x50],
        0x10 => vec![0x0F, 0xA0],
        0x44 => vec![0x40, 0x00],
        0x0B => vec![0x64],
        0x0F => vec![0x3C],
        0x0C => vec![0x1F, 0x40],
        0x9D => vec![0x00, 0x64, 0x00, 0x32],
        0x2F => vec![0xA4],
        _ => panic!("no scripted answer for {pid:02X}"),
    }
}

impl caruspex_link::Transport for RateCar {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = String::from_utf8_lossy(data)
            .trim()
            .replace(' ', "")
            .to_ascii_uppercase();
        let mut s = self.state.lock().unwrap();
        match command.as_str() {
            "ATH1" => s.headers = true,
            "ATH0" => s.headers = false,
            "ATZ" | "ATD" | "ATWS" => s.headers = false,
            _ => {}
        }
        if !s.active
            || command.len() < 4
            || !command.starts_with("01")
            || !command.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return caruspex_link::Transport::write(&mut self.inner, data);
        }
        // An odd last digit asks for a number of answers.
        let request = if command.len() % 2 == 1 {
            &command[..command.len() - 1]
        } else {
            command.as_str()
        };
        let pids: Vec<u8> = (2..request.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&request[i..i + 2], 16).unwrap())
            .collect();
        if !pids.iter().any(|p| s.answers.contains_key(p)) {
            return caruspex_link::Transport::write(&mut self.inner, data);
        }
        let line = if pids.len() == 1 {
            let pid = pids[0];
            s.asked.insert(pid);
            match &s.answers[&pid] {
                None => "NO DATA".to_string(),
                Some(bytes) => {
                    let body = bytes
                        .iter()
                        .map(|b| format!(" {b:02X}"))
                        .collect::<String>();
                    if s.headers {
                        format!("7E8 {:02X} 41 {pid:02X}{body}", 2 + bytes.len())
                    } else {
                        format!("41 {pid:02X}{body}")
                    }
                }
            }
        } else {
            "NO DATA".to_string()
        };
        self.reply = format!("{line}\r\r>").into_bytes();
        true
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if !self.reply.is_empty() {
            return std::mem::take(&mut self.reply);
        }
        caruspex_link::Transport::read(&mut self.inner, timeout_ms)
    }

    fn flush_input(&mut self) {
        self.reply.clear();
        caruspex_link::Transport::flush_input(&mut self.inner);
    }

    fn name(&self) -> String {
        "fuel rate answers".into()
    }
}

struct RateRun {
    w: Worker,
    state: Arc<std::sync::Mutex<RateAnswers>>,
    plan: Vec<i32>,
}

impl RateRun {
    fn new() -> Self {
        let mut answers = std::collections::BTreeMap::new();
        for pid in RATE_PIDS.into_iter().chain([0x2F]) {
            answers.insert(pid, Some(rate_data(pid)));
        }
        let state = Arc::new(std::sync::Mutex::new(RateAnswers {
            answers,
            ..RateAnswers::default()
        }));
        let sink = Arc::new(Collect::default());
        let mut w = Worker::new(sink, Arc::new(AtomicBool::new(false)));
        w.apply_settings(AppSettings::default());
        w.handle(Job::OpenTransport {
            transport: Box::new(RateCar {
                inner: DemoTransport::new(DemoOptions {
                    latency_scale: 0.0,
                    engine_start_seconds: 0.0,
                    ..DemoOptions::default()
                }),
                state: state.clone(),
                reply: Vec::new(),
            }),
            protocol_order: "6".into(),
        });
        // The coolant keeps answering when every scripted input is missing.
        w.supported = RATE_PIDS
            .into_iter()
            .map(i32::from)
            .chain([0x05, 0x2F])
            .collect();
        w.handle(Job::SetOwnValues(OwnValues {
            car: "car-rate-answers".into(),
            tank_litres: Some(255.0),
            displacement_litres: Some(2.0),
            ..OwnValues::default()
        }));
        state.lock().unwrap().active = true;
        let mut run = Self {
            w,
            state,
            plan: Vec::new(),
        };
        let all: Vec<i32> = RATE_PIDS.into_iter().map(i32::from).chain([0x2F]).collect();
        run.show(&all);
        run
    }

    fn show(&mut self, pids: &[i32]) {
        self.plan = pids.to_vec();
        let mut page = pids.to_vec();
        page.push(0x05);
        self.w.handle(Job::StartLive(page));
    }

    fn poll(&mut self) {
        self.state.lock().unwrap().asked.clear();
        for _ in 0..12 {
            self.w.poll_tick();
            let s = self.state.lock().unwrap();
            if self.plan.iter().all(|&p| s.asked.contains(&(p as u8))) {
                return;
            }
        }
        panic!(
            "the car was not asked for all of {:?}: {:?}",
            self.plan,
            self.state.lock().unwrap().asked
        );
    }

    fn set(&self, pid: u8, answer: Option<Vec<u8>>) {
        self.state.lock().unwrap().answers.insert(pid, answer);
    }

    fn cached(&self, pid: u8) -> Option<f64> {
        self.w.fuel_totals.cached_input(i32::from(pid))
    }

    fn value(&self, derived: caruspex_record::BuiltInDerived) -> Option<f64> {
        self.w.eval_built_in_derived(derived)
    }
}

#[test]
fn failed_fuel_rate_answers_forget_only_that_input() {
    use caruspex_record::BuiltInDerived;
    for integrator_on in [true, false] {
        let mut run = RateRun::new();
        for pid in RATE_PIDS {
            run.poll();
            for other in RATE_PIDS {
                assert!(
                    run.cached(other).is_some(),
                    "input {other:02X} was not cached"
                );
            }
            assert_eq!(run.value(BuiltInDerived::FuelRate), Some(4.0));
            let mut own = run.w.own.clone();
            own.integrator_on = integrator_on;
            run.w.handle(Job::SetOwnValues(own));

            run.set(pid, None);
            run.poll();
            assert_eq!(
                run.cached(pid),
                None,
                "input {pid:02X}, integrator on: {integrator_on}"
            );
            if pid == 0x5E {
                let rate = run.value(BuiltInDerived::FuelRate);
                if integrator_on {
                    // [0110] and [0144] still answer: 40 g/s of air at an
                    // equivalence ratio of 0.5 gives the next fuel source.
                    let maf = 40.0 * 3.6 / (14.7 * 0.5 * 0.745);
                    assert!(
                        rate.is_some_and(|v| (v - maf).abs() < 1e-6),
                        "fuel rate from [0110]: {rate:?}, expected {maf}"
                    );
                } else {
                    // While the integrator is off no other reading is fed.
                    assert_eq!(rate, None);
                }
            }
            run.set(pid, Some(rate_data(pid)));
            let mut own = run.w.own.clone();
            own.integrator_on = true;
            run.w.handle(Job::SetOwnValues(own));
        }

        // With no fuel source left, there is no fuel rate.
        run.poll();
        assert_eq!(run.value(BuiltInDerived::FuelRate), Some(4.0));
        let mut own = run.w.own.clone();
        own.integrator_on = integrator_on;
        run.w.handle(Job::SetOwnValues(own));
        for pid in [0x5E, 0x10, 0x0B, 0x9D] {
            run.set(pid, None);
        }
        run.poll();
        for pid in [0x5E, 0x10, 0x0B, 0x9D] {
            assert_eq!(run.cached(pid), None, "input {pid:02X}");
        }
        assert_eq!(
            run.value(BuiltInDerived::FuelRate),
            None,
            "all fuel sources failed, integrator on: {integrator_on}"
        );
    }
}

#[test]
fn fuel_rate_inputs_that_leave_the_plan_are_forgotten() {
    use caruspex_record::BuiltInDerived;
    let mut run = RateRun::new();
    let all = run.plan.clone();
    for pid in RATE_PIDS {
        run.poll();
        assert!(run.cached(pid).is_some(), "input {pid:02X}");
        let rest: Vec<i32> = all
            .iter()
            .copied()
            .filter(|&p| p != i32::from(pid))
            .collect();
        run.show(&rest);
        assert_eq!(run.cached(pid), None, "input {pid:02X} left the plan");
        for other in RATE_PIDS.into_iter().filter(|&p| p != pid) {
            assert!(
                run.cached(other).is_some(),
                "input {other:02X} stayed in the plan without {pid:02X}"
            );
        }
        if pid == 0x5E {
            assert_eq!(run.value(BuiltInDerived::FuelRate), None);
        }
        run.show(&all);
        assert_eq!(
            run.cached(pid),
            None,
            "input {pid:02X} is back in the plan before a new reading"
        );
        run.set(pid, None);
        run.poll();
        assert_eq!(run.cached(pid), None);
        run.set(pid, Some(rate_data(pid)));
        run.poll();
        assert!(run.cached(pid).is_some(), "input {pid:02X} was read again");
    }
}

#[test]
fn failed_fuel_levels_are_forgotten_while_the_integrator_is_off() {
    use caruspex_record::BuiltInDerived;
    for ford in [false, true] {
        let mut run = FuelRun::new(ford);
        run.step(Some(0xA4), Some(0xA4));
        let mut own = run.w.own.clone();
        own.integrator_on = false;
        run.w.handle(Job::SetOwnValues(own));
        // The calculated value is still shown after switching off.
        assert_eq!(run.remaining(), Some(164.0), "Ford: {ford}");
        let (_, readings, _) = run.w.ask_custom(&[BuiltInDerived::FuelRemaining.key()]);
        assert!(readings[0].ok, "{readings:?}");

        run.step(None, Some(0xA4));
        run.step(None, Some(0xA4));
        run.step(None, None);
        let (_, readings, _) = run.w.ask_custom(&[
            BuiltInDerived::FuelRemaining.key(),
            BuiltInDerived::DistanceToEmpty.key(),
        ]);
        assert!(readings.iter().all(|r| !r.ok), "{readings:?}");

        // Switching on again does not bring the forgotten level back.
        let mut own = run.w.own.clone();
        own.integrator_on = true;
        run.w.handle(Job::SetOwnValues(own));
        assert_eq!(run.remaining(), None);
        run.step(Some(0x80), Some(0x80));
    }
}

#[derive(Default)]
struct TruckAnswers {
    frames: Option<Vec<String>>,
    heard: usize,
}

/// A truck on an ELM327 adapter. Once the test sets frames, monitoring the
/// bus gives those J1939 frames.
struct TruckBus {
    inner: DemoTransport,
    state: Arc<std::sync::Mutex<TruckAnswers>>,
    reply: Vec<u8>,
    monitoring: bool,
}

impl caruspex_link::Transport for TruckBus {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = String::from_utf8_lossy(data).trim().to_ascii_uppercase();
        let mut s = self.state.lock().unwrap();
        if let Some(frames) = s.frames.clone()
            && command == "ATMA"
        {
            s.heard += 1;
            self.monitoring = true;
            self.reply = frames
                .iter()
                .map(|f| format!("{f}\r"))
                .collect::<String>()
                .into_bytes();
            return true;
        }
        if self.monitoring && command.is_empty() {
            self.monitoring = false;
            self.reply = b"STOPPED\r\r>".to_vec();
            return true;
        }
        caruspex_link::Transport::write(&mut self.inner, data)
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if !self.reply.is_empty() {
            return std::mem::take(&mut self.reply);
        }
        if self.monitoring {
            std::thread::sleep(std::time::Duration::from_millis(timeout_ms.max(1)));
            return Vec::new();
        }
        caruspex_link::Transport::read(&mut self.inner, timeout_ms)
    }

    fn flush_input(&mut self) {
        self.reply.clear();
        caruspex_link::Transport::flush_input(&mut self.inner);
    }

    fn name(&self) -> String {
        "truck fuel answers".into()
    }
}

/// J1939 PGN 65266 (fuel economy): fuel rate spn{183} and average economy
/// spn{185}; and PGN 65276 with the fuel level spn{96}.
fn truck_frames(rate: &str, economy: &str, level: &str) -> Vec<String> {
    vec![
        format!("18FEF200 {rate} 00 08 {economy} FF FF"),
        format!("18FEFC00 FF {level} FF FF FF FF FF FF"),
    ]
}

struct TruckRun {
    w: Worker,
    state: Arc<std::sync::Mutex<TruckAnswers>>,
}

impl TruckRun {
    fn new() -> Self {
        let state = Arc::new(std::sync::Mutex::new(TruckAnswers::default()));
        let sink = Arc::new(Collect::default());
        let mut w = Worker::new(sink, Arc::new(AtomicBool::new(false)));
        w.apply_settings(AppSettings::default());
        w.handle(Job::SetTruck(Some(0)));
        w.try_connect(
            Box::new(TruckBus {
                inner: DemoTransport::new(DemoOptions {
                    clock: Some(caruspex_demo::DemoClock::new(600.0).source()),
                    latency_scale: 0.0,
                    vehicle: caruspex_demo::DemoVehicle::Truck,
                    ..DemoOptions::default()
                }),
                state: state.clone(),
                reply: Vec::new(),
                monitoring: false,
            }),
            "",
        )
        .expect("the truck answers");
        assert!(w.truck_connected());
        w.handle(Job::SetOwnValues(OwnValues {
            car: "truck-fuel-answers".into(),
            tank_litres: Some(100.0),
            ..OwnValues::default()
        }));
        w.fuel_totals.forget_inputs();
        w.handle(Job::StartLive(vec![0x2F]));
        let mut run = Self { w, state };
        run.send("64 00", "00 08", "C8");
        run
    }

    fn send(&mut self, rate: &str, economy: &str, level: &str) {
        let before = {
            let mut s = self.state.lock().unwrap();
            s.frames = Some(truck_frames(rate, economy, level));
            s.heard
        };
        self.w.poll_tick();
        assert!(
            self.state.lock().unwrap().heard > before,
            "the truck bus was not heard"
        );
    }

    fn cached(&self, spn: u32) -> Option<f64> {
        self.w
            .fuel_totals
            .cached_input(caruspex_protocols::j1939::params::J1939_KEY_BASE + spn as i32)
    }

    fn economy(&self) -> f64 {
        self.w
            .eval_built_in_derived(caruspex_record::BuiltInDerived::FuelEconomy)
            .unwrap_or(f64::NAN)
    }
}

#[test]
fn truck_error_frames_forget_the_fuel_values_it_sent() {
    let mut run = TruckRun::new();
    assert_eq!(run.cached(183), Some(5.0));
    assert_eq!(run.cached(185), Some(4.0));
    assert_eq!(run.economy(), 4.0);
    let level = run.w.fuel_totals.cached_input(0x2F);
    assert!(level.is_some_and(|v| (v - 80.0).abs() < 1e-6), "{level:?}");

    // The truck broadcasts all its values: changing or clearing the page
    // does not stop listening or forget any of them.
    run.w.handle(Job::StartLive(vec![0x2F, 0x05]));
    run.w.handle(Job::StartLive(Vec::new()));
    assert_eq!(run.cached(183), Some(5.0));
    assert_eq!(run.cached(185), Some(4.0));
    assert_eq!(run.w.fuel_totals.cached_input(0x2F), level);
    run.w.handle(Job::StartLive(vec![0x2F]));

    run.send("00 FE", "00 08", "C8");
    assert_eq!(run.cached(183), None);
    assert_eq!(run.cached(185), Some(4.0));
    assert_eq!(
        run.w
            .eval_built_in_derived(caruspex_record::BuiltInDerived::FuelRate),
        None
    );

    run.send("C8 00", "00 FE", "C8");
    assert_eq!(run.cached(183), Some(10.0));
    assert_eq!(run.cached(185), None);

    // The truck sends an error for the fuel level (spn{96}): the third in
    // a row forgets it.
    for _ in 0..2 {
        run.send("C8 00", "00 08", "FE");
        assert_eq!(run.w.fuel_totals.cached_input(0x2F), level);
    }
    run.send("C8 00", "00 08", "FE");
    assert_eq!(run.w.fuel_totals.cached_input(0x2F), None);
    run.send("C8 00", "00 08", "C8");
    assert_eq!(run.w.fuel_totals.cached_input(0x2F), level);

    // Disconnected, nothing of the truck is kept.
    run.w.handle(Job::Close);
    assert_eq!(run.cached(183), None);
    assert_eq!(run.cached(185), None);
    assert_eq!(run.w.fuel_totals.cached_input(0x2F), None);
}

#[test]
fn truck_error_frames_forget_the_fuel_values_while_the_integrator_is_off() {
    let mut run = TruckRun::new();
    assert_eq!(run.cached(183), Some(5.0));
    assert_eq!(run.cached(185), Some(4.0));
    let mut own = run.w.own.clone();
    own.integrator_on = false;
    run.w.handle(Job::SetOwnValues(own));
    assert_eq!(run.economy(), 4.0);

    run.send("00 FE", "00 FE", "C8");
    assert_eq!(run.cached(183), None);
    assert_eq!(run.cached(185), None);
    assert_ne!(run.economy(), 4.0);
    assert_eq!(
        run.w
            .eval_built_in_derived(caruspex_record::BuiltInDerived::FuelRate),
        None
    );
}
