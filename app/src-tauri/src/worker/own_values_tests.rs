// The own values of a car: switched off, read along as a source, and in place
// of a standard PID. Against the demo car.
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use caruspex_demo::{DemoOptions, DemoTransport};
use caruspex_record::{CustomPid, USER_KEY_BASE};

use super::own_values::{OwnValues, StandIn, WorkerChainStage};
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

fn stand_in(pid: i32, key: i32, always: bool) -> StandIn {
    StandIn {
        pid,
        key,
        always,
        factor: 1.0,
        offset: 0.0,
        ..StandIn::default()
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
        .map(|r| {
            (
                r["pid"].as_i64().unwrap(),
                r["value"].as_f64().unwrap(),
                r["reason"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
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
        stand_ins: vec![stand_in(0x2F, TWICE, false), stand_in(0x0C, OIL, false)],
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
    let mut warm = stand_in(0x0F, OIL, true);
    warm.factor = 0.0;
    warm.offset = 21.5;
    worker.handle(Job::SetOwnValues(OwnValues {
        stand_ins: vec![warm, stand_in(0x0C, SILENT, true)],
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
    assert_eq!(warnings[0]["kind"], "cycle");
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
        stand_ins: vec![stand_in(0x0D, GEAR, true)],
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
        stand_ins: vec![StandIn {
            pid: 0x2F,
            key: 0,
            pack: "ford-e-series-1999-pwm".into(),
            header: "C410F1".into(),
            request: "2216C1".into(),
            name: "Fuel level".into(),
            always: true,
            factor: 1.0,
            offset: 0.0,
        }],
        ..OwnValues::default()
    }));
    assert_eq!(worker.own.stand_ins.len(), 1);
    assert_eq!(
        Some(worker.own.stand_ins[0].key),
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
    w.car_settings.tank_litres = Some(125.0);

    // Without starting a trip, feed speed (72 km/h) and fuel rate (7.2 l/h) over 100 s.
    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    w.feed_fuel_economy(&[row(0x0D, 72.0, 0.0), row(0x5E, 7.2, 0.0)]);
    w.feed_fuel_economy(&[row(0x0D, 72.0, 100.0), row(0x5E, 7.2, 100.0)]);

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
    w.feed_fuel_economy(&[row(0x0D, 72.0, 1100.0), row(0x5E, 7.2, 1100.0)]);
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
    w.car_settings.tank_litres = Some(100.0);

    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    // Feed [012F] = 50% and speed/fuel for 10 km/l (72 km/h, 7.2 l/h).
    w.feed_fuel_economy(&[
        row(0x2F, 50.0, 0.0),
        row(0x0D, 72.0, 0.0),
        row(0x5E, 7.2, 0.0),
    ]);
    w.feed_fuel_economy(&[row(0x0D, 72.0, 100.0), row(0x5E, 7.2, 100.0)]);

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
    w.feed_fuel_economy(&[row(0x2F, 105.0, 110.0)]);
    assert_eq!(w.eval_built_in_derived(BuiltInDerived::FuelRemaining), None);
    assert_eq!(
        w.eval_built_in_derived(BuiltInDerived::DistanceToEmpty),
        None
    );

    // Empty tank (0%) with valid economy -> 0 km.
    w.feed_fuel_economy(&[row(0x2F, 0.0, 120.0)]);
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
    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };

    // Accumulate and save totals for car-a.
    let (mut w, _) = worker();
    w.fuel_totals.keep_in(Some(&folder.0));
    w.own.car = "car-a".to_string();
    w.feed_fuel_economy(&[row(0x0D, 72.0, 0.0), row(0x5E, 7.2, 0.0)]);
    w.feed_fuel_economy(&[row(0x0D, 72.0, 100.0), row(0x5E, 7.2, 100.0)]);
    w.save_fuel_totals();

    // Switch active car to car-b and accumulate its own totals.
    w.own.car = "car-b".to_string();
    w.feed_fuel_economy(&[row(0x0D, 36.0, 200.0), row(0x5E, 3.6, 200.0)]);
    w.feed_fuel_economy(&[row(0x0D, 36.0, 300.0), row(0x5E, 3.6, 300.0)]);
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
    use caruspex_record::{BuiltInDerived, ChainStage, ChainTarget};
    let (mut w, _) = worker();
    w.own.car = "car-dte-chain".to_string();
    w.car_settings.tank_litres = Some(100.0);

    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    // 50% of 100 l = 50 l remaining; 72 km/h and 7.2 l/h = 10 km/l base economy.
    w.feed_fuel_economy(&[
        row(0x2F, 50.0, 0.0),
        row(0x0D, 72.0, 0.0),
        row(0x5E, 7.2, 0.0),
    ]);
    w.feed_fuel_economy(&[row(0x0D, 72.0, 100.0), row(0x5E, 7.2, 100.0)]);

    // Override val{FuelEconomy} to double INPUT() -> 20 km/l, so DTE = 50 * 20 = 1000 km.
    w.active_chains.insert(
        ChainTarget::Named("FuelEconomy".to_string()),
        vec![ChainStage {
            id: "s1".into(),
            owner: "user".into(),
            formula: "INPUT() * 2".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
    let dte = w
        .eval_built_in_derived_with_chains(BuiltInDerived::DistanceToEmpty, &[], &[])
        .expect("DTE with chained FuelEconomy");
    assert!((dte - 1000.0).abs() < 1e-6, "got {dte}");

    // Also override val{FuelRemaining} to 30 l -> DTE = 30 * 20 = 600 km.
    w.active_chains.insert(
        ChainTarget::Named("FuelRemaining".to_string()),
        vec![ChainStage {
            id: "r1".into(),
            owner: "user".into(),
            formula: "30".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
    let dte = w
        .eval_built_in_derived_with_chains(BuiltInDerived::DistanceToEmpty, &[], &[])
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
    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    w.feed_fuel_economy(&[row(0x0D, 36.0, 0.0), row(0x5E, 3.6, 0.0)]);
    w.feed_fuel_economy(&[row(0x0D, 36.0, 100.0), row(0x5E, 3.6, 100.0)]);
    let dist_before = w
        .eval_built_in_derived(BuiltInDerived::DistanceAllTime)
        .unwrap();
    assert!((dist_before - 1.0).abs() < 1e-6);

    w.handle(Job::StartTiming(vec![0x0D]));
    // First reading after StartTiming must not bridge from t=100 to t=500.
    w.feed_fuel_economy(&[row(0x0D, 36.0, 500.0), row(0x5E, 3.6, 500.0)]);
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
    w.feed_fuel_economy(&[row(0x0D, 36.0, 510.0), row(0x5E, 3.6, 510.0)]);
    let dist_pre_quiet = w
        .eval_built_in_derived(BuiltInDerived::DistanceAllTime)
        .unwrap();
    w.poll_pids = vec![0x99];
    w.probe_quiet_car(); // unsupported probe -> 0 answered -> gap
    w.feed_fuel_economy(&[row(0x0D, 36.0, 900.0), row(0x5E, 3.6, 900.0)]);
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
    w.car_settings.tank_litres = Some(200.0);
    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    // Feed speed (72 km/h), SPN 183 (14.4 l/h), SPN 185 (6.0 km/l), and fuel level (50%).
    w.feed_fuel_economy(&[
        row(0x0D, 72.0, 0.0),
        row(key_183, 14.4, 0.0),
        row(key_185, 6.0, 0.0),
        row(0x2F, 50.0, 0.0),
    ]);
    w.feed_fuel_economy(&[row(0x0D, 72.0, 100.0), row(key_183, 14.4, 100.0)]);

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
    use caruspex_record::{ChainStage, ChainTarget, CustomPid, CustomReading};

    let (mut w, _) = worker();
    w.own.car = "car-mfr-spn".to_string();

    // Chain on a manufacturer value (val:FordFuelRaw): INPUT() * 2.
    w.active_chains.insert(
        ChainTarget::Named("FordFuelRaw".to_string()),
        vec![ChainStage {
            id: "m1".into(),
            owner: "user".into(),
            formula: "INPUT() * 2".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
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
    w.active_chains.insert(
        ChainTarget::J1939Spn(96),
        vec![ChainStage {
            id: "s96".into(),
            owner: "user".into(),
            formula: "INPUT() + 5".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
    assert_eq!(w.apply_spn_chain(96, Some(40.0)), Some(Some(45.0)));
    // No silent fallback when the chain produces no value.
    assert_eq!(w.apply_spn_chain(96, None), Some(None));
    // Unchained SPN returns None (native value passes through).
    assert_eq!(w.apply_spn_chain(110, Some(85.0)), None);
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
fn formula_sees_chained_built_in_value_and_chain_advances_once() {
    use caruspex_record::{BuiltInDerived, ChainStage, ChainTarget};
    let (mut worker, _) = worker();
    worker.own.car = "car-chain-formula".to_string();
    worker.car_settings.tank_litres = Some(100.0);
    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    worker.feed_fuel_economy(&[
        row(0x2F, 50.0, 0.0),
        row(0x0D, 72.0, 0.0),
        row(0x5E, 7.2, 0.0),
    ]);
    worker.feed_fuel_economy(&[row(0x0D, 72.0, 100.0), row(0x5E, 7.2, 100.0)]);

    // AVG(10, INPUT()) averages the base values seen by this stage. Each
    // evaluation adds one sample, so the stored sample count is the number
    // of times the chain ran.
    worker.active_chains.insert(
        ChainTarget::Named("FuelEconomy".to_string()),
        vec![ChainStage {
            id: "avg".into(),
            owner: "user".into(),
            formula: "AVG(10, INPUT())".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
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
    let samples = |worker: &Worker| format!("{:?}", worker.equation_state);
    assert_eq!(
        samples(&worker).matches("10.0").count(),
        1,
        "{}",
        samples(&worker)
    );

    worker.feed_fuel_economy(&[row(0x0D, 72.0, 200.0), row(0x5E, 3.6, 200.0)]);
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
    worker.car_settings.tank_litres = Some(100.0);
    let row = |pid: i32, value: f64, time: f64| crate::rows::LiveRow {
        pid,
        value,
        time,
        ..Default::default()
    };
    worker.feed_fuel_economy(&[
        row(0x2F, 50.0, 0.0),
        row(0x0D, 72.0, 0.0),
        row(0x5E, 7.2, 0.0),
    ]);
    worker.feed_fuel_economy(&[row(0x0D, 72.0, 100.0), row(0x5E, 7.2, 100.0)]);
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
    use caruspex_record::{BuiltInDerived, ChainStage, ChainTarget};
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

    worker.active_chains.insert(
        ChainTarget::Named("VehicleLifetimeEconomy".to_string()),
        vec![ChainStage {
            id: "life".into(),
            owner: "user".into(),
            formula: "INPUT() * 2".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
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
    use caruspex_record::{BuiltInDerived, ChainStage, ChainTarget};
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

    worker.active_chains.insert(
        ChainTarget::Named("BatteryHealth".to_string()),
        vec![ChainStage {
            id: "batt".into(),
            owner: "user".into(),
            formula: "INPUT() * 2".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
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
    let (mut worker, _) = worker();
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

    // No trip computer attached: the trip values have no data.
    let (_, before, _) = worker.ask_custom(&keys);
    assert!(before.iter().all(|r| !r.ok), "{before:?}");

    let trip = std::sync::Arc::new(std::sync::Mutex::new(crate::measure::Trip::default()));
    {
        let mut trip = trip.lock().unwrap();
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
    let expected = trip.lock().unwrap().metrics();
    worker.trip = Some(trip);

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
    use caruspex_record::{BuiltInDerived, ChainStage, ChainTarget};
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

    let (mut worker, _) = worker();
    let trip = std::sync::Arc::new(std::sync::Mutex::new(crate::measure::Trip::default()));
    {
        let mut trip = trip.lock().unwrap();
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
    worker.trip = Some(trip);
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

    worker.active_chains.insert(
        ChainTarget::Named("TripAvgSpeed".to_string()),
        vec![ChainStage {
            id: "spd".into(),
            owner: "user".into(),
            formula: "INPUT() * 2".into(),
            helpers: vec![],
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }],
    );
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
    let (mut worker, _) = worker();
    let own: OwnValues = serde_json::from_value(serde_json::json!({
        "car": "car-trip-off",
        "integratorOn": false
    }))
    .unwrap();
    worker.handle(Job::SetOwnValues(own));
    assert!(!worker.own.integrator_on);
    let trip = std::sync::Arc::new(std::sync::Mutex::new(crate::measure::Trip::default()));
    {
        let mut trip = trip.lock().unwrap();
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
    }
    let expected = trip.lock().unwrap().metrics();
    worker.trip = Some(trip);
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
