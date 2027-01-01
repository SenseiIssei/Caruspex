//! Writing on the demo car, and everything that has to stop it.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use caruspex_demo::service::{PART_NUMBER, REQUEST, WriteTrouble};
use caruspex_demo::{DemoAdapter, DemoOptions, DemoService, DemoTransport};
use caruspex_i18n::Language;
use caruspex_link::timing::use_virtual_clock;
use caruspex_link::writes::{WRITES, WriteAnswer, WriteId, WriteValue};
use caruspex_link::{Elm327, Transport};
use caruspex_protocols::car_write::{
    CheckKind, PREVIEW_SECONDS, RecordFolder, Stopped, WriteRecord, WriteState, prepare,
    prepare_undo, settle_open,
};
use common::language;

const WRITE: WriteId = WriteId::DemoServiceReminder;
const VIN: &str = "YCXDE15C7MC048217";
const OLD: [u8; 4] = [0x04, 0xB0, 0x00, 0x15];
const NEW: [u8; 4] = [0x3A, 0x98, 0x01, 0x6D];

/// The demo car with the engine off, a folder of its own for the backups.
struct Rig {
    elm: Elm327,
    car: DemoService,
    folder: RecordFolder,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
        let _ = std::fs::remove_file(&self.dir);
    }
}

fn transport(car: &DemoService, adapter: DemoAdapter) -> DemoTransport {
    DemoTransport::new(DemoOptions {
        adapter,
        latency_scale: 0.0,
        engine_start_seconds: 0.0,
        service: car.clone(),
        ..DemoOptions::default()
    })
}

fn connect(transport: impl Transport + 'static) -> Elm327 {
    let mut elm = Elm327::new();
    elm.connect(Box::new(transport), "6").expect("connects");
    elm
}

fn rig(name: &str) -> Rig {
    let dir = std::env::temp_dir().join(format!("caruspex-write-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_file(&dir);
    let car = DemoService::default();
    car.set_engine_off(true);
    Rig {
        elm: connect(transport(&car, DemoAdapter::default())),
        folder: RecordFolder::new(&dir),
        car,
        dir,
    }
}

impl Rig {
    fn write(&mut self) -> Result<WriteRecord, Stopped> {
        prepare(&mut self.elm, WRITE)?.confirm(&mut self.elm, &self.folder, 1000, "test")
    }
    fn records(&self) -> Vec<WriteRecord> {
        self.folder.list(VIN).0
    }
}

fn failed(stopped: Stopped) -> Vec<CheckKind> {
    match stopped {
        Stopped::Checks(list) => list.iter().filter(|c| !c.ok).map(|c| c.kind).collect(),
        Stopped::Because(why) => panic!("{why}"),
    }
}

#[test]
fn written_saved_and_read_back() {
    let mut rig = rig("good");
    let preview = prepare(&mut rig.elm, WRITE).expect("all checks pass");
    assert_eq!((preview.before(), preview.target()), (OLD, NEW));
    assert_eq!(preview.checks().len(), 7);
    assert_eq!(rig.car.writes(), 0, "a preview writes nothing");
    assert!(rig.records().is_empty());

    let record = preview
        .confirm(&mut rig.elm, &rig.folder, 1000, "test")
        .expect("written");
    assert_eq!(record.state, WriteState::Done);
    assert_eq!((record.before, record.after), (OLD, Some(NEW)));
    assert_eq!(record.part_number, PART_NUMBER);
    assert_eq!((rig.car.writes(), rig.car.value()), (1, NEW));
    assert_eq!(rig.records(), [record]);
}

#[test]
fn undone_and_only_while_nobody_else_changed_it() {
    let mut rig = rig("undo");
    let first = rig.write().expect("written").time;
    let undo = prepare_undo(&mut rig.elm, &rig.folder, first).expect("can be undone");
    assert_eq!((undo.before(), undo.target()), (NEW, OLD));
    let record = undo
        .confirm(&mut rig.elm, &rig.folder, 1000, "test")
        .expect("put back");
    assert_eq!(
        (record.state, record.undoes),
        (WriteState::Done, Some(first))
    );
    assert_eq!(rig.car.value(), OLD);
    // The first one is over.
    assert_eq!(
        rig.folder.load(first).map(|r| r.state),
        Some(WriteState::PutBack)
    );
    assert!(prepare_undo(&mut rig.elm, &rig.folder, first).is_err());

    let second = rig.write().expect("written again").time;
    rig.car.set_value([0x10, 0x00, 0x00, 0x50]);
    let writes = rig.car.writes();
    assert!(prepare_undo(&mut rig.elm, &rig.folder, second).is_err());
    assert_eq!(rig.car.writes(), writes);
}

/// The cable comes off while an old value is put back. The next connection
/// finds it put back, and then the first write is over as well.
#[test]
fn an_undo_whose_end_was_not_seen_closes_the_first_write_later() {
    let mut rig = rig("undo-late");
    let first = rig.write().expect("written").time;
    let undo = prepare_undo(&mut rig.elm, &rig.folder, first).expect("can be undone");
    rig.car.set_trouble(WriteTrouble::WritesLate);
    let record = undo
        .confirm(&mut rig.elm, &rig.folder, 1000, "test")
        .expect("sent");
    assert_eq!(record.state, WriteState::Unknown);
    rig.car.finish_write();
    rig.car.set_trouble(WriteTrouble::None);

    rig.elm = connect(transport(&rig.car, DemoAdapter::default()));
    let settled = settle_open(&mut rig.elm, &rig.folder);
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0].state, WriteState::Done);
    assert_eq!(rig.car.value(), OLD);
    assert_eq!(
        rig.folder.load(first).map(|r| r.state),
        Some(WriteState::PutBack)
    );
}

#[test]
fn what_has_to_be_right_before_a_write() {
    let mut rig = rig("checks");
    let stopped = |rig: &mut Rig| failed(prepare(&mut rig.elm, WRITE).unwrap_err());
    rig.car.set_engine_off(false);
    assert!(stopped(&mut rig).contains(&CheckKind::Engine));
    rig.car.set_engine_off(true);
    rig.car.set_volts(Some(11.8));
    assert_eq!(stopped(&mut rig), [CheckKind::Battery]);
    rig.car.set_volts(None);

    // Everything was fine for the preview, and then it is not.
    type Change = fn(&DemoService);
    let late: [(&str, Change); 3] = [
        ("engine", |car| car.set_engine_off(false)),
        ("battery", |car| car.set_volts(Some(11.8))),
        ("value", |car| car.set_value([1, 1, 0, 1])),
    ];
    for (what, change) in late {
        let preview = prepare(&mut rig.elm, WRITE).expect("all checks pass");
        change(&rig.car);
        let result = preview.confirm(&mut rig.elm, &rig.folder, 1000, "test");
        assert!(result.is_err(), "{what}");
        rig.car.set_engine_off(true);
        rig.car.set_volts(None);
    }

    let preview = prepare(&mut rig.elm, WRITE).expect("all checks pass");
    let late = Instant::now() + Duration::from_secs(PREVIEW_SECONDS + 1);
    assert!(
        preview
            .confirm_at(late, &mut rig.elm, &rig.folder, 1000, "test")
            .is_err()
    );
    assert_eq!(rig.car.writes(), 0);
    assert!(rig.records().is_empty());
}

#[test]
fn an_adapter_that_says_ok_to_everything_is_not_used() {
    let mut rig = rig("clone");
    rig.elm = connect(transport(&rig.car, DemoAdapter::CloneOkToAll));
    let stopped = prepare(&mut rig.elm, WRITE).unwrap_err();
    assert_eq!(failed(stopped), [CheckKind::Adapter]);
}

#[test]
fn without_a_backup_nothing_is_sent() {
    let mut rig = rig("no-backup");
    // A file where the folder should be.
    std::fs::write(&rig.dir, "in the way").unwrap();
    assert!(matches!(rig.write(), Err(Stopped::Because(_))));
    assert_eq!((rig.car.writes(), rig.car.value()), (0, OLD));
}

#[test]
fn a_refusal_is_not_asked_again() {
    let mut rig = rig("refused");
    rig.car.set_trouble(WriteTrouble::Refuses);
    let record = rig.write().expect("sent");
    assert_eq!(record.state, WriteState::NotWritten);
    assert_eq!((record.refused, record.after), (Some(0x22), Some(OLD)));
    assert_eq!(rig.car.writes(), 1);
}

#[test]
fn without_an_answer_the_unit_is_read() {
    use_virtual_clock(true);
    for (trouble, state) in [
        (WriteTrouble::WrittenWithoutAnswer, WriteState::Done),
        // It may still come.
        (WriteTrouble::LostRequest, WriteState::Unknown),
        (WriteTrouble::StoresAnother, WriteState::Different),
    ] {
        let mut rig = rig(&format!("{trouble:?}"));
        rig.car.set_trouble(trouble);
        let record = rig.write().expect("sent");
        assert_eq!(record.state, state, "{trouble:?}");
        assert_eq!(record.after, Some(rig.car.value()), "{trouble:?}");
        assert_eq!(rig.car.writes(), 1, "{trouble:?}: once");
        assert_eq!(rig.records(), [record]);
    }
}

/// A unit that says "still working" and writes after the answer: as long as
/// the old value is there, nobody claims that nothing was written.
#[test]
fn a_write_that_comes_late_is_found() {
    use_virtual_clock(true);
    for written in [true, false] {
        let mut rig = rig(if written { "late" } else { "never" });
        rig.car.set_trouble(WriteTrouble::WritesLate);
        let record = rig.write().expect("sent");
        assert_eq!(
            (record.state, record.after),
            (WriteState::Unknown, Some(OLD))
        );
        assert!(rig.folder.any_open());

        if written {
            rig.car.finish_write();
        }
        rig.elm = connect(transport(&rig.car, DemoAdapter::default()));
        let settled = settle_open(&mut rig.elm, &rig.folder);
        let want = if written {
            WriteState::Done
        } else {
            WriteState::NotWritten
        };
        assert_eq!(settled[0].state, want);
        assert!(!rig.folder.any_open());
        assert_eq!(rig.car.writes(), 1);
        if written {
            // And it can be undone like any other.
            rig.car.set_trouble(WriteTrouble::None);
            assert!(prepare_undo(&mut rig.elm, &rig.folder, record.time).is_ok());
        }
    }
}

/// The unit refused, and the value to write was there before. That is no
/// write that worked.
#[test]
fn a_refusal_does_not_count_as_written_when_the_value_was_there_before() {
    let mut rig = rig("same");
    rig.car.set_value(NEW);
    rig.car.set_trouble(WriteTrouble::Refuses);
    let record = rig.write().expect("sent");
    assert!(record.refused.is_some());
    assert_eq!(record.state, WriteState::NotWritten);
}

/// The unit gets to it while it is still being read.
#[test]
fn a_write_that_comes_a_moment_later_is_seen_at_once() {
    let mut rig = rig("moment");
    rig.car.set_trouble(WriteTrouble::WritesLate);
    let car = rig.car.clone();
    let unit = std::thread::spawn(move || {
        while car.writes() == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(200));
        car.finish_write();
    });
    let record = rig.write().expect("sent");
    unit.join().unwrap();
    assert_eq!((record.state, record.after), (WriteState::Done, Some(NEW)));
}

/// What could not be put back is not replaced in the first place.
#[test]
fn an_old_value_out_of_range_stays() {
    let mut rig = rig("range");
    rig.car.set_value([0xFF; 4]);
    assert!(matches!(
        prepare(&mut rig.elm, WRITE),
        Err(Stopped::Because(_))
    ));
    assert_eq!((rig.car.writes(), rig.car.value()), (0, [0xFF; 4]));
    assert!(rig.records().is_empty());
}

#[test]
fn a_new_fault_code_is_seen() {
    let mut rig = rig("fault");
    rig.car.set_trouble(WriteTrouble::LeavesAFault);
    let record = rig.write().expect("sent");
    assert_eq!(record.state, WriteState::Done);
    assert!(record.faults_before.is_empty());
    assert_eq!(record.faults_after, ["U3000"]);
}

#[test]
fn the_cable_comes_off_while_writing() {
    use_virtual_clock(true);
    let mut rig = rig("cable");
    rig.car.set_trouble(WriteTrouble::CableOffAfter);
    let record = rig.write().expect("sent");
    assert_eq!((record.state, record.after), (WriteState::Unknown, None));
    assert!(rig.folder.any_open());

    // Connected again: read, not written.
    rig.car.plug_in();
    rig.car.set_trouble(WriteTrouble::None);
    rig.elm = connect(transport(&rig.car, DemoAdapter::default()));
    let settled = settle_open(&mut rig.elm, &rig.folder);
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0].state, WriteState::Done);
    assert_eq!(rig.car.writes(), 1);
    assert!(settle_open(&mut rig.elm, &rig.folder).is_empty());
    assert!(!rig.folder.any_open());

    // The program ended between the backup and the request.
    let mut ended = settled[0].clone();
    ended.time += 1;
    (ended.before, ended.target) = (NEW, OLD);
    (ended.state, ended.after) = (WriteState::Writing, None);
    rig.folder.save(&ended).unwrap();
    let settled = settle_open(&mut rig.elm, &rig.folder);
    assert_eq!(settled[0].state, WriteState::NotWritten);
}

/// An adapter that keeps its power, and with it its last command, while the
/// program connects again.
struct KeepsPower(Arc<Mutex<Box<dyn Transport>>>);

impl Transport for KeepsPower {
    fn write(&mut self, data: &[u8]) -> bool {
        self.0.lock().unwrap().write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.0.lock().unwrap().read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.0.lock().unwrap().flush_input();
    }
    fn name(&self) -> String {
        self.0.lock().unwrap().name()
    }
    fn is_demo_car(&self) -> bool {
        self.0.lock().unwrap().is_demo_car()
    }
    fn lost(&mut self) -> bool {
        self.0.lock().unwrap().lost()
    }
}

/// A lone carriage return makes an ELM327 repeat its last command. After a
/// write that ended in the middle, the next connection must not begin with
/// one; the first half shows that the demo adapter really does it.
#[test]
fn the_next_connection_does_not_repeat_the_write() {
    for (told, writes) in [(false, 2), (true, 1)] {
        let mut rig = rig(if told { "told" } else { "not-told" });
        let adapter: Arc<Mutex<Box<dyn Transport>>> = Arc::new(Mutex::new(Box::new(transport(
            &rig.car,
            DemoAdapter::default(),
        ))));
        rig.elm = connect(KeepsPower(adapter.clone()));
        rig.car.set_trouble(WriteTrouble::CableOffAfter);
        rig.write().expect("sent");
        assert_eq!(rig.car.writes(), 1);

        rig.car.plug_in();
        rig.car.set_trouble(WriteTrouble::None);
        let mut elm = Elm327::new();
        elm.set_unfinished_write(told && rig.folder.any_open());
        elm.connect(Box::new(KeepsPower(adapter)), "6").unwrap();
        assert_eq!(rig.car.writes(), writes, "told: {told}");
    }
}

#[test]
fn the_cable_comes_off_before_the_click() {
    let mut rig = rig("cable-before");
    let preview = prepare(&mut rig.elm, WRITE).expect("all checks pass");
    rig.elm.disconnect();
    assert!(
        preview
            .confirm(&mut rig.elm, &rig.folder, 1000, "test")
            .is_err()
    );
    assert_eq!(rig.car.writes(), 0);
}

#[test]
fn a_backup_from_elsewhere_is_not_put_back() {
    let mut rig = rig("foreign");
    let good = rig.write().expect("written");
    let file = rig.dir.join("write-1000.txt");

    // Changed by hand, so the checksum does not fit.
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("before=04B0", "before=04B1")).unwrap();
    assert!(prepare_undo(&mut rig.elm, &rig.folder, 1000).is_err());
    assert_eq!(rig.folder.list(VIN), (vec![], 1), "named as damaged");

    // Rewritten with a checksum that fits: another car, another unit, a
    // value no such unit has.
    let changes: [fn(&mut WriteRecord); 3] = [
        |r| r.vin = "WVWZZZ1JZ3W000001".into(),
        |r| r.part_number = "8Z0 920 900 F".into(),
        |r| r.before = [0xFF; 4],
    ];
    for change in changes {
        let mut record = good.clone();
        change(&mut record);
        rig.folder.save(&record).unwrap();
        assert!(prepare_undo(&mut rig.elm, &rig.folder, 1000).is_err());
    }
    // And the driver itself keeps to the range.
    assert!(matches!(
        rig.elm.write_to_car(WRITE, WriteValue::PutBack([0xFF; 4])),
        WriteAnswer::NotSent(_)
    ));
    assert_eq!(rig.car.writes(), 1);
}

/// The demo car behind a transport that does not say it is one: what every
/// real adapter looks like.
struct RealCar(DemoTransport);

impl Transport for RealCar {
    fn write(&mut self, data: &[u8]) -> bool {
        self.0.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.0.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.0.flush_input();
    }
    fn name(&self) -> String {
        "COM5".into()
    }
}

#[test]
fn nothing_is_written_to_a_real_car() {
    let mut rig = rig("real");
    rig.elm = connect(RealCar(transport(&rig.car, DemoAdapter::GenuineV14b)));
    assert!(!rig.elm.can_write());
    assert!(prepare(&mut rig.elm, WRITE).is_err());
    for value in [WriteValue::Reset, WriteValue::PutBack(OLD)] {
        assert!(matches!(
            rig.elm.write_to_car(WRITE, value),
            WriteAnswer::NotSent(_)
        ));
    }
    // A preview from the demo car does not help with another connection.
    let mut demo = connect(transport(&rig.car, DemoAdapter::default()));
    let preview = prepare(&mut demo, WRITE).expect("all checks pass");
    assert!(
        preview
            .confirm(&mut rig.elm, &rig.folder, 1000, "test")
            .is_err()
    );
    assert_eq!((rig.car.writes(), rig.car.value()), (0, OLD));
}

/// The list as it stands. Whoever adds an entry has to come here.
#[test]
fn the_list_holds_the_demo_car_only() {
    assert_eq!(WRITES.len(), 1);
    let entry = &WRITES[0];
    assert_eq!(entry.id.entry().key, entry.key);
    assert_eq!(WriteId::from_key(entry.key), Some(entry.id));
    assert_eq!(entry.vin, DemoTransport::vin());
    assert_eq!((entry.request, entry.response), (REQUEST, REQUEST + 8));
    assert_eq!(entry.part_number, PART_NUMBER);
    assert!(entry.in_range(entry.reset));
    assert!(!entry.source.is_empty());
    assert_eq!(entry.seen_on_a_car, None);
    // No control unit Caruspex knows of any maker listens at this address.
    for unit in every_known_unit() {
        assert_ne!(unit.request, entry.request, "{}", unit.name);
        assert_ne!(unit.response, entry.request, "{}", unit.name);
    }
}

fn every_known_unit() -> Vec<caruspex_data::ecu_addresses::EcuDefinition> {
    let mut all = caruspex_data::ecu_addresses::generic_ecu_sweep();
    for family in caruspex_data::ecu_addresses::ecu_families() {
        all.extend(caruspex_data::ecu_addresses::ecu_definitions(&family));
    }
    all
}

/// Whatever the interface asks for: at every control unit Caruspex knows,
/// airbag, brakes, steering, immobiliser, cluster and engine among them, no
/// service that could change something gets past the driver.
#[test]
fn no_known_control_unit_can_be_written() {
    let _lang = language(Language::English);
    let units = every_known_unit();
    assert!(units.len() > 300, "{}", units.len());
    // Mileage, keys, crash data, coding, routines, actuators, access codes,
    // flashing, memory, restart, silence on the bus, other sessions.
    let requests: [&[u8]; 18] = [
        &[0x2E, 0x22, 0x95, 0, 0, 1],
        &[0x2E, 0xF1, 0x90, 1],
        &[0x3B, 0x90, 1],
        &[0x2E, 0x06, 0x00, 1],
        &[0x31, 0x01, 0xFF, 0x00],
        &[0x31, 0x01, 0x02, 0x03],
        &[0x2F, 0x10, 0x01, 0x03],
        &[0x30, 0x01, 0x07],
        &[0x27, 0x01],
        &[0x29, 0x00],
        &[0x34, 0x00, 0x44],
        &[0x36, 0x01],
        &[0x3D, 0x14, 0, 0],
        &[0x11, 0x01],
        &[0x28, 0x03, 0x01],
        &[0x85, 0x02],
        &[0x10, 0x02],
        &[0x08, 0x01],
    ];
    let sent = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut elm = connect(Listening {
        inner: transport(&DemoService::default(), DemoAdapter::GenuineV14b),
        sent: sent.clone(),
    });
    let mut reached = 0;
    for unit in &units {
        let mut uds = caruspex_protocols::Uds::with_both_widths(&mut elm);
        if uds.select(unit).is_err() {
            continue;
        }
        reached += 1;
        sent.lock().unwrap().clear();
        for request in requests {
            assert!(uds.request(request, 100).is_err(), "{}", unit.name);
        }
        let lines = sent.lock().unwrap().clone();
        assert!(lines.is_empty(), "{}: {lines:?}", unit.name);
    }
    // Without this the test would also pass when no unit can be addressed.
    assert!(
        reached > units.len() / 2,
        "{reached} of {} units",
        units.len()
    );
}

/// Every source file of the program, with its path from the root.
fn sources() -> Vec<(String, String)> {
    fn look(dir: &std::path::Path, name: &str, found: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let file = entry.file_name().to_string_lossy().into_owned();
            let name = format!("{name}/{file}");
            if path.is_dir() {
                if !["target", "tests", "gen", "node_modules"].contains(&file.as_str()) {
                    look(&path, &name, found);
                }
            } else if file.ends_with(".rs") {
                found.push((name, std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    look(&root.join("crates"), "crates", &mut found);
    look(&root.join("app/src-tauri/src"), "app", &mut found);
    found.sort();
    found
}

/// Only these files lead to a write: the driver, the order of the checks,
/// and the worker of the app. Not the command line, the web version, MQTT,
/// recordings or anything else. The same for what a write could get past the
/// driver with: a transport that calls itself the demo car, and single bytes
/// or messages on a line of its own.
#[test]
fn only_the_app_leads_to_a_write() {
    let sources = sources();
    let with = |words: &[&str]| -> Vec<&str> {
        sources
            .iter()
            .filter(|(_, text)| words.iter().any(|word| text.contains(word)))
            .map(|(name, _)| name.as_str())
            .collect()
    };
    assert_eq!(
        with(&["write_to_car(", "car_write::{"]),
        [
            "app/worker/writes.rs",
            "crates/caruspex-link/src/elm327/write.rs",
            "crates/caruspex-protocols/src/car_write.rs",
        ]
    );
    assert_eq!(
        with(&["fn is_demo_car"]),
        [
            "crates/caruspex-demo/src/lib.rs",
            "crates/caruspex-demo/src/unplugged.rs",
            "crates/caruspex-link/src/transport.rs",
        ]
    );
    assert_eq!(
        with(&["write_byte(", "send_message("]),
        [
            "crates/caruspex-demo/src/a2.rs",
            "crates/caruspex-demo/src/bmw.rs",
            "crates/caruspex-link/src/kline_stream.rs",
            "crates/caruspex-link/src/kline_timed.rs",
            "crates/caruspex-link/src/transport.rs",
            "crates/caruspex-net/src/j2534.rs",
            "crates/caruspex-net/src/stn_bmw.rs",
            "crates/caruspex-net/src/stn_kline.rs",
            "crates/caruspex-net/src/tp20.rs",
            "crates/caruspex-protocols/src/bmw_kline.rs",
            "crates/caruspex-protocols/src/kwp1281.rs",
            "crates/caruspex-protocols/src/kwp2000.rs",
            "crates/caruspex-protocols/src/vag_tp20.rs",
        ]
    );
    // The K-line of a BMW through an OBDLink sends whatever it is given. The
    // app gives it to BmwKLine only, which checks every request.
    assert_eq!(
        with(&["StnBmwLine"]),
        [
            "app/worker/bmw.rs",
            "crates/caruspex-net/src/lib.rs",
            "crates/caruspex-net/src/stn_bmw.rs",
        ]
    );
}

/// Keeps what is not a command for the adapter itself.
struct Listening {
    inner: DemoTransport,
    sent: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl Transport for Listening {
    fn write(&mut self, data: &[u8]) -> bool {
        let line = String::from_utf8_lossy(data).trim().to_string();
        if !line.starts_with("AT") {
            self.sent.lock().unwrap().push(line);
        }
        self.inner.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.inner.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.inner.flush_input();
    }
    fn name(&self) -> String {
        "test".into()
    }
    // The strictest case: the driver takes it for the demo car.
    fn is_demo_car(&self) -> bool {
        true
    }
}
