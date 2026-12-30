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
