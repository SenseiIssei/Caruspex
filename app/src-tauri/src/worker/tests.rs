use std::sync::Mutex;

use caruspex_demo::{DemoOptions, DemoTransport};
use caruspex_link::timing::{clock_ms, sleep_ms, use_virtual_clock};
use caruspex_link::{IsoTpBatch, IsoTpRequest};
use caruspex_protocols::Ecu;
use caruspex_record::built_in_packs;

use super::watch::LOOK_EVERY;
use super::*;
use crate::texts::{args, w};

#[derive(Default)]
pub(crate) struct Collect(
    pub Mutex<Vec<(String, Value)>>,
    /// The trip computer, for the tests that need one.
    pub Mutex<crate::measure::Trip>,
);

impl Sink for Collect {
    fn emit(&self, event: &str, payload: Value) {
        self.0.lock().unwrap().push((event.to_string(), payload));
    }
    fn trip_metrics(&self) -> [Option<f64>; 8] {
        self.1.lock().unwrap().metrics()
    }
}

impl Collect {
    pub(crate) fn take(&self) -> Vec<(String, Value)> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
    pub(crate) fn named(events: &[(String, Value)], name: &str) -> Vec<Value> {
        events
            .iter()
            .filter(|(e, _)| e == name)
            .map(|(_, p)| p.clone())
            .collect()
    }
    /// The rows of every `live_values` event.
    pub(super) fn live_rows(events: &[(String, Value)]) -> Vec<Value> {
        Self::named(events, "live_values")
            .iter()
            .flat_map(|v| v["rows"].as_array().cloned().unwrap_or_default())
            .collect()
    }
}

fn demo_worker() -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    let options = DemoOptions {
        latency_scale: 0.0,
        // The engine runs from the start, so the live values move.
        engine_start_seconds: 0.0,
        ..DemoOptions::default()
    };
    worker.handle(Job::OpenTransport {
        transport: Box::new(DemoTransport::new(options)),
        protocol_order: "6".into(),
    });
    (worker, sink)
}

/// A recording started while connected, with live values only: the replay
/// does not say that the car went quiet.
#[test]
fn a_recording_without_fault_codes_replays_without_an_error() {
    let (mut worker, sink) = demo_worker();
    let path =
        std::env::temp_dir().join(format!("caruspex-no-faults-{}.jsonl", std::process::id()));
    worker.handle(Job::StartRecording(path.to_string_lossy().into_owned()));
    worker.handle(Job::StartLive(vec![0x0C]));
    for _ in 0..5 {
        worker.poll_tick();
    }
    worker.handle(Job::StopLive);
    worker.handle(Job::StopRecording);
    worker.handle(Job::Close);
    sink.take();
    worker.handle(Job::OpenReplay {
        path: path.to_string_lossy().into_owned(),
        real_time: false,
        protocol_order: String::new(),
    });
    let events = sink.take();
    let _ = std::fs::remove_file(&path);
    assert_eq!(Collect::named(&events, "connected").len(), 1, "{events:?}");
    assert!(Collect::named(&events, "failed").is_empty(), "{events:?}");
    assert!(Collect::named(&events, "faults").is_empty(), "{events:?}");
}

#[test]
fn connects_and_reads_status_and_faults() {
    let (_worker, sink) = demo_worker();
    let events = sink.take();
    let connected = Collect::named(&events, "connected");
    assert_eq!(connected.len(), 1, "{events:?}");
    assert!(!connected[0]["protocol"].as_str().unwrap().is_empty());
    let status = Collect::named(&events, "status");
    assert_eq!(status[0]["row"]["valid"], true);
    let faults = Collect::named(&events, "faults");
    let rows = faults[0]["rows"].as_array().unwrap();
    assert!(!rows.is_empty(), "the demo car has stored codes");
    assert!(rows.iter().any(|r| r["stored"] == true));
    assert!(
        !Collect::named(&events, "supported_pids")[0]["pids"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    // busy goes on and off in pairs.
    let busy = Collect::named(&events, "busy");
    assert_eq!(busy.last().unwrap()["active"], false);
}

pub(crate) fn quick_demo() -> Box<dyn Transport> {
    Box::new(DemoTransport::new(DemoOptions {
        latency_scale: 0.0,
        ..DemoOptions::default()
    }))
}

fn log_lines(events: &[(String, Value)]) -> Vec<String> {
    Collect::named(events, "log_line")
        .iter()
        .filter_map(|v| v["line"].as_str().map(str::to_string))
        .collect()
}

/// What the phone keeps its screen on for.
#[test]
fn measuring_is_reading_values_and_nothing_else() {
    let (mut worker, _sink) = demo_worker();
    assert!(!worker.measuring(), "connected alone does not count");
    worker.handle(Job::StartLive(vec![0x0D, 0x0C, 0x05, 0x42]));
    assert!(worker.measuring());
    worker.handle(Job::StopLive);
    assert!(!worker.measuring());
    worker.handle(Job::StartLive(vec![0x0D]));
    worker.handle(Job::Close);
    assert!(!worker.measuring());
    assert!(Job::HealthCheck(60).measures_long());
    let search = Job::DetectFuelSource {
        car_id: String::new(),
        brand: String::new(),
        model: String::new(),
        year: 0,
        year_from: 0,
        year_to: 0,
        family: false,
    };
    assert!(search.measures_long());
    assert!(!Job::ReadFaults.measures_long());
}

#[test]
fn connected_reports_the_way_it_went() {
    let (_worker, sink) = demo_worker();
    let events = sink.take();
    let route = &Collect::named(&events, "connected")[0]["route"];
    assert_eq!(route["kind"], "transport");
    assert_eq!(route["protocol"], "6");
}

#[test]
fn a_remembered_port_that_is_gone_falls_back_to_the_search() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    // A port that does not exist on any computer; the fallback is the
    // demo car, with the remembered protocol in front of the order.
    worker.handle(Job::OpenRemembered {
        route: ConnectRoute {
            kind: "serial".into(),
            device: "caruspex-no-such-port".into(),
            baud: 38400,
            protocol: "6".into(),
            ..ConnectRoute::default()
        },
        then: Box::new(Job::OpenTransport {
            transport: quick_demo(),
            protocol_order: "16".into(),
        }),
    });
    let events = sink.take();
    assert!(
        Collect::named(&events, "failed").is_empty(),
        "the quiet attempt reports nothing: {events:?}"
    );
    assert_eq!(Collect::named(&events, "connected").len(), 1);
    let lines = log_lines(&events);
    assert!(lines.iter().any(|l| l.contains("caruspex-no-such-port")));
    // Protocol 6 first: the K-line protocol 1 was never tried.
    assert!(!lines.iter().any(|l| l.contains(" 1 (")), "{lines:?}");
    assert!(worker.prefer_protocol.is_empty());
    assert!(worker.quiet.is_none());
}

#[test]
fn without_a_remembered_way_failures_are_reported_as_before() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::OpenRemembered {
        route: ConnectRoute {
            kind: "serial".into(),
            device: "caruspex-no-such-port".into(),
            ..ConnectRoute::default()
        },
        then: Box::new(Job::OpenSerial {
            device: "caruspex-no-such-port-either".into(),
            baud: 38400,
            protocol_order: "6".into(),
        }),
    });
    let events = sink.take();
    // Only the search the user asked for says it failed.
    let failed = Collect::named(&events, "failed");
    assert_eq!(failed.len(), 1, "{events:?}");
    assert!(failed[0]["help"].is_object() || failed[0]["help"].is_array());
}

#[test]
fn details_bring_vin_and_freeze_frames() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::ReadDetails);
    let events = sink.take();
    let info = &Collect::named(&events, "vehicle_info")[0];
    assert_eq!(info["vin"], DemoTransport::vin());
    assert!(
        !Collect::named(&events, "freeze_frames")[0]["frames"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(!Collect::live_rows(&events).is_empty());
}

/// The pages show whether the measurement runs. A scan or a check ends it
/// without any page having asked for that.
#[test]
fn the_pages_hear_when_the_measurement_ends() {
    let (mut worker, sink) = demo_worker();
    let states = |events: &[(String, Value)]| -> Vec<bool> {
        Collect::named(events, "live_state")
            .iter()
            .map(|e| e["running"].as_bool().unwrap())
            .collect()
    };
    sink.take();
    worker.handle(Job::LiveRun(7));
    worker.handle(Job::StartLive(vec![0x0C]));
    let events = sink.take();
    assert_eq!(states(&events), [true]);
    assert_eq!(Collect::named(&events, "live_state")[0]["run"], 7);
    worker.handle(Job::HealthCheck(0));
    let events = sink.take();
    assert_eq!(states(&events), [false]);
    assert_eq!(Collect::named(&events, "live_state")[0]["run"], 7);
    // Nothing runs any more, so nothing ends.
    worker.handle(Job::StopLive);
    assert!(states(&sink.take()).is_empty());
    // A lost link says so itself. If the measurement ended first, the pages
    // could not tell which values go on when the link is back.
    worker.handle(Job::StartLive(vec![0x0C]));
    sink.take();
    worker.lose_link("out of range");
    let events = sink.take();
    assert!(!worker.live_running());
    assert!(states(&events).is_empty(), "{events:?}");
    assert_eq!(Collect::named(&events, "closed").len(), 1);
}

#[test]
fn live_loop_reads_values_and_stops() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::StartLive(vec![0x0C, 0x0D, 0x05]));
    assert!(worker.live_running());
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(25));
        worker.run_due_timers();
    }
    worker.handle(Job::StopLive);
    assert!(!worker.live_running());
    let events = sink.take();
    // Whole ticks with all their values, not one event per value.
    let ticks = Collect::named(&events, "live_values");
    assert!((1..=3).contains(&ticks.len()), "{ticks:?}");
    assert!(
        ticks
            .iter()
            .all(|t| t["rows"].as_array().unwrap().len() % 3 == 0)
    );
    let values = Collect::live_rows(&events);
    assert!(values.iter().any(|v| v["pid"] == 0x0C), "{values:?}");
    assert!(values.iter().all(|v| v["time"].as_f64().unwrap() > 0.0));
}

/// The loop reads every 20 ms, the window hears of it ten times a second:
/// the first tick at once, what came in since then together, and the rest
/// with the stop. Every value arrives, with the time it was read at.
#[test]
fn the_live_loop_sends_ten_events_a_second_and_loses_nothing() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    let ticks = |worker: &mut Worker, job: Job| {
        worker.handle(job);
        // The window always sends the list of own values too, here an empty one.
        worker.handle(Job::StartCustomPoll(vec![]));
        for _ in 0..12 {
            std::thread::sleep(Duration::from_millis(5));
            worker.poll_tick();
        }
        let sent = Collect::named(&sink.take(), "live_values").len();
        worker.handle(Job::StopLive);
        (sent, sink.take())
    };
    worker.handle(Job::StartLive(vec![0x0C, 0x0D]));
    worker.poll_tick();
    let first = sink.take();
    assert_eq!(Collect::live_rows(&first).len(), 2, "{first:?}");
    worker.poll_tick();
    worker.poll_tick();
    worker.handle(Job::StopLive);
    let events = sink.take();
    let rows = Collect::live_rows(&events);
    assert_eq!(rows.len(), 4, "{events:?}");
    let time = |n: usize| rows[n]["time"].as_f64().unwrap();
    assert!(time(0) == time(1) && time(1) < time(2) && time(2) == time(3));
    // The values come before the word that the loop has ended.
    let at = |name: &str| events.iter().position(|(e, _)| e == name).unwrap();
    assert!(at("live_values") < at("live_state"));

    // An acceleration is timed with every value at once.
    let (sent, _) = ticks(&mut worker, Job::StartTiming(vec![0x0D]));
    assert_eq!(sent, 12);
    // Ticks further apart than the gap wait for nothing.
    let slow = AppSettings {
        poll_interval_ms: 500,
        ..AppSettings::default()
    };
    worker.apply_settings(slow);
    let (sent, _) = ticks(&mut worker, Job::StartLive(vec![0x0D]));
    assert_eq!(sent, 12);
}

/// The window's way of the log lines: held while the live loop reads.
#[derive(Default)]
struct HoldingSink {
    lines: crate::line_hold::LineHold,
    shown: Mutex<Vec<usize>>,
}

impl Sink for HoldingSink {
    fn emit(&self, event: &str, payload: Value) {
        if event == "log_line" {
            self.show(self.lines.add(payload["line"].as_str().unwrap()));
        }
    }
    fn hold_lines(&self, on: bool) {
        self.lines.set(on);
    }
    fn send_lines(&self) {
        self.show(self.lines.release());
    }
}

impl HoldingSink {
    fn show(&self, lines: Vec<String>) {
        if !lines.is_empty() {
            self.shown.lock().unwrap().push(lines.len());
        }
    }
    fn take(&self) -> Vec<usize> {
        std::mem::take(&mut *self.shown.lock().unwrap())
    }
}

/// The raw log writes a line for every request: those of the live loop
/// reach the window together, and none stays back.
#[test]
fn the_log_lines_of_the_live_loop_come_together() {
    let sink = Arc::new(HoldingSink::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: quick_demo(),
        protocol_order: "6".into(),
    });
    worker.handle(Job::StartLive(vec![0x0C, 0x0D]));
    worker.poll_tick();
    assert_eq!(sink.take().last(), Some(&1), "the first tick goes at once");
    // Within the gap, however slow the machine is.
    worker.live_sent = Some(clock::WorkerInstant::Real(
        Instant::now() + Duration::from_secs(60),
    ));
    worker.poll_tick();
    worker.poll_tick();
    assert!(sink.take().is_empty());
    worker.handle(Job::StopLive);
    // Both ticks, then the line that the measurement stopped.
    assert_eq!(sink.take(), [2, 1]);
}

/// The battery page keeps asking for the voltage and the EV page for its
/// values until somebody stops them: a new measurement ends both, so every
/// round of the adapter is its own.
#[test]
fn a_new_measurement_ends_the_one_before() {
    let (mut worker, _sink) = demo_worker();
    worker.handle(Job::StartVoltagePoll(400));
    assert!(worker.voltage_timer.active);
    worker.handle(Job::StartLive(vec![0x0c]));
    assert!(!worker.voltage_timer.active, "still asks for the voltage");
    assert!(worker.poll_timer.active);

    let key = built_in_packs()[0].key;
    worker.handle(Job::StartCustomPoll(vec![key]));
    assert_eq!(worker.custom_poll_keys, vec![key]);
    worker.handle(Job::StartLive(vec![0x0d]));
    assert!(worker.custom_poll_keys.is_empty(), "still polls old values");
    assert!(worker.poll_timer.active);
}

#[test]
fn clearing_empties_the_demo_memory() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::ClearFaults);
    let events = sink.take();
    let faults = Collect::named(&events, "faults");
    let stored = faults[0]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["stored"] == true)
        .count();
    assert_eq!(stored, 0);
}

// A misfire seen once is as urgent here as in the fault memory and in "what
// to do"; a medium code can wait until it is confirmed.
#[test]
fn a_fault_has_one_urgency() {
    use caruspex_analysis::common::Level;
    let level = |code, kind| super::health::dtc_level(code, "", kind);
    assert_eq!(level("P0300", "stored"), Level::Warning);
    assert_eq!(level("P0300", "intermittent"), Level::Warning);
    assert_eq!(level("P0171", "stored"), Level::Warning);
    assert_eq!(level("P0171", "permanent"), Level::Warning);
    assert_eq!(level("P0171", "intermittent"), Level::Info);
    assert_eq!(level("P0524", "intermittent"), Level::Critical);
}

// Nothing here may promise that the brakes, the steering or an airbag work.
#[test]
fn safety_parts_have_their_own_advice() {
    let advice = |code, kind| super::health::dtc_safety(code, "", kind);
    assert!(
        advice("C0044", "stored")
            .unwrap()
            .contains("nicht weiterfahren")
    );
    assert!(
        advice("C0051", "stored")
            .unwrap()
            .starts_with("Vorsichtig fahren")
    );
    assert!(
        advice("C0051", "intermittent")
            .unwrap()
            .starts_with("Kann warten, solange")
    );
    assert!(advice("B0001", "permanent").unwrap().contains("Unfall"));
    // With misfires a flashing lamp means: stop. Confirmed or not.
    for kind in ["stored", "intermittent"] {
        assert!(advice("P0300", kind).unwrap().starts_with("Blinkt die"));
    }
    assert_eq!(advice("P0171", "stored"), None);
}

#[test]
fn after_clearing_the_car_tells_what_it_has_tested() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::ClearFaults);
    let events = sink.take();
    // The window needs it before the new list: it notes the old codes.
    let place = |name| events.iter().position(|(n, _)| n == name).unwrap();
    assert!(place("memory_cleared") < place("faults"));

    worker.handle(Job::CheckRepairs(vec!["P0420".into(), "P0171".into()]));
    let events = sink.take();
    let row = &Collect::named(&events, "repair_check")[0]["row"];
    // The catalyst has a test of its own, the mixture is watched all along.
    let tests = row["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1, "{row}");
    assert_eq!(tests[0]["code"], "P0420");
    assert_eq!(tests[0]["complete"], false);
    assert!(row["distanceKm"].as_f64().unwrap() < 5.0, "{row}");
}

/// The demo car, only its answer about the self tests gets lost.
struct NoStatus(DemoTransport, bool);

impl Transport for NoStatus {
    fn write(&mut self, data: &[u8]) -> bool {
        self.1 = data.starts_with(b"0101");
        self.1 || self.0.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if std::mem::take(&mut self.1) {
            return b"NO DATA\r\r>".to_vec();
        }
        self.0.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.0.flush_input();
    }
    fn name(&self) -> String {
        "no status".into()
    }
}

/// A code with a self test of its own would pass for one that is watched all
/// the time, and the garage would note the repair as confirmed.
#[test]
fn without_the_self_tests_nothing_is_said_about_a_repair() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    let demo = DemoTransport::new(DemoOptions {
        latency_scale: 0.0,
        ..DemoOptions::default()
    });
    worker.handle(Job::OpenTransport {
        transport: Box::new(NoStatus(demo, false)),
        protocol_order: "6".into(),
    });
    sink.take();
    worker.handle(Job::CheckRepairs(vec!["P0420".into()]));
    let events = sink.take();
    let checks = Collect::named(&events, "repair_check");
    assert!(checks.is_empty(), "{checks:?}");
    let busy = Collect::named(&events, "busy");
    assert_eq!(busy.last().unwrap()["active"], false);
}

/// What the garage keeps to see later what is not as usual.
#[test]
fn a_health_check_tells_the_values_of_the_warm_idling_engine() {
    // At a traffic light in the second round.
    let clock = caruspex_demo::DemoClock::new(1311.0);
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(DemoTransport::new(DemoOptions {
            engine_start_seconds: 0.0,
            ..DemoOptions::with_clock(&clock)
        })),
        protocol_order: "6".into(),
    });
    let mut usual = || {
        sink.take();
        worker.handle(Job::HealthCheck(2));
        let row = &Collect::named(&sink.take(), "health_result")[0]["row"];
        row["usual"].as_array().unwrap().clone()
    };
    let warm = usual();
    let of = |pid: i32| warm.iter().find(|r| r["pid"] == pid).unwrap();
    assert!((600.0..1000.0).contains(&of(0x0C)["value"].as_f64().unwrap()));
    assert!((13.0..15.0).contains(&of(0x42)["value"].as_f64().unwrap()));
    assert_eq!(of(0x42)["unit"], "V");
    assert!(!of(0x07)["name"].as_str().unwrap().is_empty());
    // On the road at 50 km/h.
    clock.set(1006.0);
    assert!(usual().is_empty());
}

#[test]
fn health_check_reports_a_score() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::HealthCheck(1));
    let events = sink.take();
    let result = &Collect::named(&events, "health_result")[0]["row"];
    let score = result["score"].as_i64().unwrap();
    assert!((0..=100).contains(&score), "{result}");
    assert!(result["checksRun"].as_i64().unwrap() > 0);
    let progress = Collect::named(&events, "health_progress");
    assert_eq!(progress.last().unwrap()["percent"], 100);
    // The component tests go out as well, for the history of the garage.
    let tests = Collect::named(&events, "monitor_results");
    assert_eq!(tests.len(), 1);
    let rows = tests[0]["rows"].as_array().unwrap();
    assert!(rows.iter().any(|r| r["id"] == "21:80"), "{rows:?}");
}

#[test]
fn the_same_test_of_two_units_keeps_two_ids() {
    let test = |test_id, ecu: &str| caruspex_protocols::MonitorResult {
        component_id: 0x21,
        test_id,
        ecu_source: ecu.into(),
        ..Default::default()
    };
    let rows =
        super::convert::monitor_rows(&[test(0x80, "7E8"), test(0x80, "7E9"), test(0x81, "7E8")]);
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["21:80:7E8", "21:80:7E9", "21:81"]);
}

/// The adapter and the bus work, but the car answers no question.
struct Unanswered(Vec<u8>);

impl Transport for Unanswered {
    fn write(&mut self, data: &[u8]) -> bool {
        let answer = match String::from_utf8_lossy(data).trim() {
            "ATZ" | "ATI" => "ELM327 v1.5",
            "ATDPN" => "6",
            "ATDP" => "ISO 15765-4 (CAN 11/500)",
            "0100" => "410000000000",
            line if line.starts_with("AT") => "OK",
            _ => "NO DATA",
        };
        self.0 = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.0)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "unanswered".into()
    }
}

#[test]
fn a_car_that_answers_nothing_gets_no_points_and_no_colour() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.used_car_live_seconds = 1;
    worker.handle(Job::OpenTransport {
        transport: Box::new(Unanswered(Vec::new())),
        protocol_order: "6".into(),
    });
    sink.take();
    worker.handle(Job::HealthCheck(1));
    let events = sink.take();
    let row = &Collect::named(&events, "health_result")[0]["row"];
    assert_eq!(row["score"], -1, "{row}");
    assert_eq!(row["grade"], -1, "{row}");
    assert_eq!(row["checksRun"], 0, "{row}");
    assert!(row["findings"].as_array().unwrap().is_empty(), "{row}");
    worker.handle(Job::UsedCarCheck(String::new()));
    let events = sink.take();
    let row = &Collect::named(&events, "used_car_result")[0]["row"];
    assert_eq!(row["healthScore"], -1, "{row}");
    assert_eq!(row["light"], -1, "{row}");
}

/// Its list of values is empty, some answer all the same (#485).
struct ListsNothing(Vec<u8>);

impl Transport for ListsNothing {
    fn write(&mut self, data: &[u8]) -> bool {
        let answer = match String::from_utf8_lossy(data).trim() {
            "ATZ" | "ATI" => "ELM327 v1.5",
            "ATDPN" => "4",
            "ATDP" => "ISO 14230-4 (KWP 5BAUD)",
            "0100" => "410000000000",
            "0101" => "410100000000",
            "03" => "43000000000000",
            "07" => "47000000000000",
            "0105" => "410548",
            "010C" => "410C0C80",
            line if line.starts_with("AT") => "OK",
            _ => "7F0112",
        };
        self.0 = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.0)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "lists nothing".into()
    }
}

#[test]
fn a_car_that_lists_nothing_offers_the_values_that_answer() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(ListsNothing(Vec::new())),
        protocol_order: "4".into(),
    });
    let events = sink.take();
    let said = Collect::named(&events, "supported_pids");
    assert_eq!(said.last().unwrap()["pids"], json!([5, 12]), "{said:?}");
    worker.handle(Job::ReadDetails);
    let rows = Collect::live_rows(&sink.take());
    assert!(rows.iter().any(|r| r["pid"] == 5), "{rows:?}");
}

fn items(row: &Value) -> Vec<String> {
    row["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap().to_string())
        .collect()
}

/// The sentences of the checks name the units of the pages, and nothing
/// metric stays between them.
#[test]
fn the_checks_speak_in_miles() {
    use caruspex_i18n::{Language, Units, with_language, with_units};
    fn sentences(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::String(s) => out.push(s.clone()),
            Value::Array(list) => list.iter().for_each(|v| sentences(v, out)),
            Value::Object(map) => map.values().for_each(|v| sentences(v, out)),
            _ => {}
        }
    }
    let read = |units| {
        with_language(Language::English, || {
            with_units(units, || {
                let (mut worker, sink) = demo_worker();
                worker.used_car_live_seconds = 1;
                sink.take();
                worker.handle(Job::HealthCheck(1));
                worker.handle(Job::UsedCarCheck(String::new()));
                let events = sink.take();
                let mut out = Vec::new();
                for event in ["health_result", "used_car_result"] {
                    sentences(&Collect::named(&events, event)[0]["row"], &mut out);
                }
                out
            })
        })
    };
    let named = |texts: &[String], unit: &str| texts.iter().any(|t| t.contains(unit));
    let metric = read(Units::Metric);
    assert!(
        named(&metric, " km,") && !named(&metric, " mi,"),
        "{metric:?}"
    );
    let us = read(Units::Us);
    assert!(named(&us, " mi,") && named(&us, " mph "), "{us:?}");
    // The drive patterns name both: "50 to 90 km/h (30 to 55 mph)".
    for text in us.iter().filter(|t| !t.contains(" mph)")) {
        assert!(!text.contains(" km"), "{text}");
    }
}

#[test]
fn used_car_check_on_the_demo_car() {
    let (mut worker, sink) = demo_worker();
    worker.used_car_live_seconds = 1;
    sink.take();
    worker.handle(Job::UsedCarCheck("YCX DE15C7 MC048217".into()));
    let events = sink.take();
    let row = &Collect::named(&events, "used_car_result")[0]["row"];
    assert_eq!(row["vin"], DemoTransport::vin());
    assert_eq!(row["papersVin"], DemoTransport::vin());
    assert!(!row["vehicle"].as_str().unwrap().is_empty());
    assert_eq!(row["modelYear"], 2021);
    // PID A6, the cluster and the ABS, and they agree.
    let mileage = row["mileage"].as_array().unwrap();
    assert_eq!(mileage.len(), 3, "{row}");
    assert!(mileage[2]["km"].as_f64().unwrap() > 48_000.0);
    let ids = items(row);
    for id in [
        "vehicle",
        "vin_matches_papers",
        "mileage_consistent",
        "mileage_fits_age",
        "not_cleared_recently",
        "readiness_open",
        "faults_stored",
        "health",
    ] {
        assert!(ids.iter().any(|i| i == id), "{id} missing in {ids:?}");
    }
    assert!(ids.iter().any(|i| i == "lifetime_fits_odometer"), "{ids:?}");
    assert_eq!(row["lifetime"]["confirmed"], false);
    assert!(row["lifetime"]["distanceKm"].as_f64().unwrap() > 48_000.0);
    // Stored faults and open monitors, but nothing hidden: yellow.
    assert_eq!(row["light"], 1, "{ids:?}");
    assert_eq!(row["storedFaults"], 2);
    assert!(row["distanceSinceClearKm"].as_f64().unwrap() > 1800.0);
    assert!(row["healthScore"].as_i64().unwrap() >= 0);
    assert!(!row["electric"].as_bool().unwrap());
    assert!(!row["questions"].as_array().unwrap().is_empty());
    let progress = Collect::named(&events, "used_car_progress");
    assert_eq!(progress.last().unwrap()["percent"], 100);
}

/// A Fiat Doblo as in issue 427: 29-bit addresses, a VIN of spaces, and an
/// engine that lets the first two questions of a scan pass.
#[derive(Default)]
pub(crate) struct BlankVin {
    answer: Vec<u8>,
    header: String,
    senders: bool,
    asked: usize,
    /// Other units by their address and the VIN each of them tells.
    vins: Vec<(u8, &'static str)>,
}

/// 62 F1 90 and the VIN of a unit at a 29-bit address, as its frames.
fn vin_frames(unit: u8, vin: &str) -> String {
    let data: Vec<u8> = [0x62, 0xF1, 0x90].into_iter().chain(vin.bytes()).collect();
    let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02X}")).collect::<String>();
    let mut lines = vec![format!(
        "18DAF1{unit:02X}10{:02X}{}",
        data.len(),
        hex(&data[..6])
    )];
    for (i, part) in data[6..].chunks(7).enumerate() {
        lines.push(format!("18DAF1{unit:02X}2{:X}{}", i + 1, hex(part)));
    }
    lines.join("\r")
}

impl Transport for BlankVin {
    fn write(&mut self, data: &[u8]) -> bool {
        let line = String::from_utf8_lossy(data).trim().to_string();
        if let Some(header) = line.strip_prefix("ATSH") {
            self.header = header.to_string();
        }
        let engine = self.header == "DA10F1";
        self.asked += usize::from(engine && !line.starts_with("AT"));
        self.senders |= line == "ATH1";
        let unit = |(unit, _): &&(u8, &str)| self.header == format!("DA{unit:02X}F1");
        let other = self.vins.iter().find(unit);
        let answer = match line.as_str() {
            "ATZ" | "ATI" => "ELM327 v2.3".to_string(),
            "ATDPN" => "7".to_string(),
            "ATDP" => "ISO 15765-4 (CAN 29/500)".to_string(),
            l if l.starts_with("AT") => "OK".to_string(),
            l if other.is_some() => match (l, other) {
                ("3E00", Some((unit, _))) => format!("18DAF1{unit:02X}027E00"),
                ("22F190", Some((unit, vin))) => vin_frames(*unit, vin),
                _ => "NO DATA".to_string(),
            },
            "0100" if !self.senders => "4100983B0011".to_string(),
            "0100" if !engine => "18DAF110064100983B0011".to_string(),
            "0902" if !engine => [
                "18DAF1101014490201202020",
                "18DAF1102120202020202020",
                "18DAF1102220202020202020",
            ]
            .join("\r"),
            "3E00" if engine && self.asked > 2 => "18DAF110027E00".to_string(),
            l if l.starts_with("19") && engine => "18DAF1100759020D05046709".to_string(),
            _ => "NO DATA".to_string(),
        };
        self.answer = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.answer)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "blank vin".into()
    }
}

#[test]
fn a_car_with_a_blank_vin_and_29_bit_is_still_scanned() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(BlankVin::default()),
        protocol_order: "7".into(),
    });
    sink.take();
    worker.handle(Job::ScanUds("".into()));
    let events = sink.take();
    let found = Collect::named(&events, "uds_ecu_result");
    assert_eq!(found.len(), 1, "{found:?}");
    let row = &found[0]["row"];
    assert_eq!(row["request"], 0x18DA_10F1, "{row}");
    assert_eq!(row["dtcs"][0]["code"], "P0504", "{row}");
    let asked = Collect::named(&events, "uds_scan_progress");
    assert_eq!(asked[0]["request"], 0x18DA_10F1);
    // The usual addresses still follow.
    assert!(asked.iter().any(|p| p["request"] == 0x7E0));

    // The owner says which car it is, and that ends with the connection.
    worker.handle(Job::PickedModel {
        vin: String::new(),
        model: "Fiat|Doblò|II".into(),
    });
    assert_eq!(worker.car_family.as_deref(), Some("FIAT"));
    worker.handle(Job::OpenTransport {
        transport: Box::new(BlankVin::default()),
        protocol_order: "7".into(),
    });
    assert_eq!(worker.car_family, None);
    assert_eq!(worker.picked_for(""), "");
}

/// The engine tells a VIN of spaces: what the other units say about it.
fn unit_vin_of(vins: &[(u8, &'static str)]) -> (Worker, Vec<Value>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(BlankVin {
            vins: vins.to_vec(),
            ..BlankVin::default()
        }),
        protocol_order: "7".into(),
    });
    sink.take();
    worker.handle(Job::ScanUds("".into()));
    let events = sink.take();
    let units = Collect::named(&events, "uds_ecu_result");
    assert_eq!(units.len(), 1 + vins.len(), "{units:?}");
    let told = Collect::named(&events, "unit_vin")
        .into_iter()
        .map(|v| json!(v))
        .collect();
    (worker, told)
}

#[test]
fn the_vin_of_another_unit_counts_when_the_engine_tells_none() {
    let (mut worker, told) = unit_vin_of(&[(0x40, "ZFA26300009123456")]);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0]["vin"], "ZFA26300009123456");
    assert_eq!(told[0]["conflict"], false);
    assert_ne!(told[0]["unit"], "");
    assert_eq!(worker.car_family.as_deref(), Some("FIAT"));
    // It proves nothing about which car this is, and ends with the connection.
    assert_eq!(worker.car_vin, "");
    worker.handle(Job::OpenTransport {
        transport: Box::new(BlankVin::default()),
        protocol_order: "7".into(),
    });
    assert_eq!(worker.car_family, None);
}

/// The body computer names the brand in the middle of the first search: it
/// goes on with every 29-bit address, and no 11-bit one nobody knows. The unit
/// at 42 is in no list of any make.
#[test]
fn a_fiat_without_a_vin_is_searched_as_one_from_the_unit_that_tells_it() {
    const UNWRITTEN: &str = "00000000000000000";
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    let mut scan = |vin: &'static str, other: u8, family: &str| {
        worker.handle(Job::OpenTransport {
            transport: Box::new(BlankVin {
                vins: vec![(0x40, vin), (other, UNWRITTEN)],
                ..BlankVin::default()
            }),
            protocol_order: "7".into(),
        });
        sink.take();
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let units: Vec<(u64, String)> = Collect::named(&events, "uds_ecu_result")
            .iter()
            .map(|r| &r["row"])
            .map(|r| (r["request"].as_u64().unwrap(), r["name"].to_string()))
            .collect();
        let asked: Vec<u64> = Collect::named(&events, "uds_scan_progress")
            .iter()
            .map(|p| {
                assert!(p["index"].as_u64() < p["total"].as_u64(), "{p}");
                p["request"].as_u64().unwrap()
            })
            .collect();
        (units, asked)
    };
    let known = caruspex_data::ecu_addresses::ecu_names("FIAT");
    let body = known.iter().find(|d| d.request == 0x18DA_40F1).unwrap();
    for family in ["", "auto"] {
        let (units, asked) = scan("ZFA26300009123456", 0x42, family);
        let found: Vec<u64> = units.iter().map(|u| u.0).collect();
        // The engine lets the first questions pass and is asked again.
        assert_eq!(found, [0x18DA_40F1, 0x18DA_42F1, 0x18DA_10F1], "{family}");
        // The unit that told it has its name already.
        assert!(units[0].1.contains(&body.name), "{units:?}");
        for unit in 0x00..=0xEFu64 {
            let request = 0x18DA_00F1 | (unit << 8);
            // Once, and those silent soon after the OBD request once more.
            let times = asked.iter().filter(|a| **a == request).count();
            assert!((1..=2).contains(&times), "{unit:X} {times}");
        }
        // From F0 on they belong to testers and to all units at once.
        assert!((0xF0..=0xFFu64).all(|unit| !asked.contains(&(0x18DA_00F1 | (unit << 8)))));
        assert!(!asked.contains(&0x760));
        assert!(asked.contains(&0x7E1));
    }
    // Another make goes on as before: nobody asks 05, no list names it.
    let (units, asked) = scan("VF1AAAAA523456789", 0x05, "");
    assert_eq!(units.len(), 2, "{units:?}");
    assert!(asked.contains(&0x760));

    // Chosen by hand for a car where no unit tells a VIN.
    let (units, asked) = scan(UNWRITTEN, 0x02, "FIAT*");
    assert_eq!(units.len(), 3, "{units:?}");
    assert!(asked.contains(&0x18DA_EFF1) && !asked.contains(&0x760));
}

#[test]
fn units_that_tell_different_vins_or_none_settle_nothing() {
    let (worker, told) = unit_vin_of(&[(0x40, "ZFA26300009123456"), (0x60, "ZFA26300009123457")]);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0]["vin"], "");
    assert_eq!(told[0]["conflict"], true);
    assert_eq!(worker.car_family, None);

    // The same one twice is no conflict.
    let (_, told) = unit_vin_of(&[(0x40, "ZFA26300009123456"), (0x60, "ZFA26300009123456")]);
    assert_eq!(told[0]["conflict"], false);

    // Unwritten, with a letter no VIN has, and of a maker nobody knows.
    for vin in [
        "00000000000000000",
        "ZFA263O0009123456",
        "               ",
        "99999999999999999",
    ] {
        let (worker, told) = unit_vin_of(&[(0x40, vin)]);
        assert!(told.is_empty(), "{vin}: {told:?}");
        assert_eq!(worker.car_family, None);
    }
}

/// What [`QuietAfterObd`] was asked: the time in ms, the header ("" and
/// "DB33F1" reach all units) and the request.
type Asked = Arc<Mutex<Vec<(u64, String, String)>>>;

/// The simulated clock for `Elm327::since_broadcast`.
fn simulated_now() -> Instant {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *START.get_or_init(Instant::now) + Duration::from_millis(clock_ms())
}

fn to_all_units(header: &str) -> bool {
    matches!(header, "" | "DB33F1" | "7DF")
}

const QUIET_ENGINE: u32 = 0x18DA_10F1;
const QUIET_BODY: u32 = 0x18DA_40F1;
/// The longest quiet time measured on the Doblo.
const MEASURED_MS: u64 = 5600;
const WINDOW_MS: u64 = caruspex_link::QUIET_UNITS.as_millis() as u64;

/// A car whose engine answers OBD, but ignores what is sent to it alone
/// until `quiet_ms` after the last request to all units, as measured on a
/// Fiat Doblo 1.6 Multijet of 2013 (issue 427). What it ignores does not
/// start that time again. The body unit answers at any time.
#[derive(Clone)]
struct QuietAfterObd {
    quiet_ms: u64,
    /// 29 bit addresses, else 11 bit.
    wide: bool,
    /// A raw CAN interface, which asks many units at once.
    raw_can: bool,
    /// How long the adapter waits for an answer that does not come.
    wait_ms: u64,
    header: String,
    /// The adapter shows who answers (ATH1).
    senders: bool,
    answer: Vec<u8>,
    last_to_all: Option<u64>,
    /// The engine lets this many questions of its own pass first.
    misses: usize,
    /// The other unit, and how long it takes for an answer.
    body: &'static str,
    body_ms: u64,
    /// The cable is pulled.
    gone: Arc<AtomicBool>,
    asked: Asked,
}

impl QuietAfterObd {
    /// Through an ELM327 (ATST32).
    fn new(quiet_ms: u64) -> Self {
        Self {
            quiet_ms,
            wide: true,
            raw_can: false,
            wait_ms: 200,
            header: String::new(),
            senders: false,
            answer: Vec::new(),
            last_to_all: None,
            misses: 0,
            body: "DA40F1",
            body_ms: 0,
            gone: Arc::default(),
            asked: Asked::default(),
        }
    }

    fn over_raw_can(quiet_ms: u64) -> Self {
        Self {
            raw_can: true,
            wait_ms: 1,
            ..Self::new(quiet_ms)
        }
    }

    /// One frame as the adapter prints it, with or without its header.
    fn frame(&self, sender: &str, bytes: &str) -> String {
        if self.senders {
            format!("{sender}{:02X}{bytes}", bytes.len() / 2)
        } else {
            bytes.to_string()
        }
    }

    /// The answer of the one unit behind this address, without its length.
    fn one_unit(&mut self, header: &str, request: &str) -> Option<String> {
        let engine = matches!(header, "DA10F1" | "7E0");
        if !engine && header != self.body {
            return None;
        }
        if !engine {
            sleep_ms(self.body_ms);
        }
        let quiet = self
            .last_to_all
            .is_some_and(|at| clock_ms() < at.saturating_add(self.quiet_ms));
        if engine && quiet {
            return None;
        }
        if engine && self.misses > 0 {
            self.misses -= 1;
            return None;
        }
        Some(match &request[..2] {
            "3E" => "7E00".to_string(),
            "19" => "59020D05046709".to_string(),
            service => format!("7F{service}31"),
        })
    }

    fn note(&self, header: &str, request: &str) {
        let entry = (clock_ms(), header.to_string(), request.to_string());
        self.asked.lock().unwrap().push(entry);
    }
}

impl Transport for QuietAfterObd {
    fn write(&mut self, data: &[u8]) -> bool {
        let line = String::from_utf8_lossy(data).trim().to_string();
        let answer = if line.starts_with("AT") {
            if let Some(header) = line.strip_prefix("ATSH") {
                self.header = header.to_string();
            } else if line.starts_with("ATTP") || line.starts_with("ATSP") || line == "ATZ" {
                // The adapter goes back to the address of OBD.
                self.header.clear();
            } else if line == "ATH1" || line == "ATH0" {
                self.senders = line == "ATH1";
            }
            Some(match line.as_str() {
                "ATZ" | "ATI" => "ELM327 v2.3".to_string(),
                "ATDPN" => if self.wide { "7" } else { "6" }.to_string(),
                "ATDP" if self.wide => "ISO 15765-4 (CAN 29/500)".to_string(),
                "ATDP" => "ISO 15765-4 (CAN 11/500)".to_string(),
                _ => "OK".to_string(),
            })
        } else {
            self.note(&self.header, &line);
            let engine = if self.wide { "18DAF110" } else { "7E8" };
            if to_all_units(&self.header) {
                self.last_to_all = Some(clock_ms());
                (line == "0100").then(|| self.frame(engine, "4100983B0011"))
            } else {
                let body = match self.body {
                    // The body unit of an Opel with the electrics of GM.
                    "241" => "641".to_string(),
                    "6B4" => "694".to_string(),
                    wide => format!("18DAF1{}", &wide[2..4]),
                };
                let sender = if self.header == self.body {
                    &body
                } else {
                    engine
                };
                let header = self.header.clone();
                self.one_unit(&header, &line)
                    .map(|bytes| self.frame(sender, &bytes))
            }
        };
        let answer = answer.unwrap_or_else(|| {
            sleep_ms(self.wait_ms);
            "NO DATA".to_string()
        });
        self.answer = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.answer)
    }
    fn flush_input(&mut self) {}
    fn lost(&mut self) -> bool {
        self.gone.load(Ordering::SeqCst)
    }
    fn name(&self) -> String {
        "quiet after obd".into()
    }
    fn iso_tp_batch(&mut self) -> Option<&mut dyn IsoTpBatch> {
        self.raw_can.then_some(self)
    }
}

impl IsoTpBatch for QuietAfterObd {
    fn exchange_all(&mut self, requests: &[IsoTpRequest], _timeout_ms: u64) -> Vec<Vec<Vec<u8>>> {
        let answers = requests
            .iter()
            .map(|r| {
                let header = if r.extended {
                    format!("{:06X}", r.request & 0xFF_FFFF)
                } else {
                    format!("{:03X}", r.request)
                };
                let request: String = r.data.iter().map(|b| format!("{b:02X}")).collect();
                self.note(&header, &request);
                let answer = self.one_unit(&header, &request);
                answer
                    .iter()
                    .map(|hex| {
                        (0..hex.len())
                            .step_by(2)
                            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                            .collect()
                    })
                    .collect()
            })
            .collect();
        sleep_ms(self.wait_ms);
        answers
    }
}

/// One scan of a [`QuietAfterObd`] on the simulated clock.
struct QuietScan {
    events: Vec<(String, Value)>,
    asked: Vec<(u64, String, String)>,
    wait_ms: u64,
}

impl QuietScan {
    fn run(car: &QuietAfterObd, family: &str) -> Self {
        Self::run_at(car, family, None)
    }

    /// The same on a car of the brand with this list.
    fn run_at(car: &QuietAfterObd, family: &str, own: Option<&str>) -> Self {
        use_virtual_clock(true);
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings::default());
        worker.elm.set_clock(simulated_now);
        worker.handle(Job::OpenTransport {
            transport: Box::new(car.clone()),
            protocol_order: if car.wide { "7" } else { "6" }.into(),
        });
        sink.take();
        car.asked.lock().unwrap().clear();
        if let Some(own) = own {
            worker.car_family = Some(own.into());
        }
        worker.handle(Job::ScanUds(family.into()));
        use_virtual_clock(false);
        let asked = std::mem::take(&mut *car.asked.lock().unwrap());
        Self {
            events: sink.take(),
            asked,
            wait_ms: car.wait_ms,
        }
    }

    fn found(&self) -> Vec<u64> {
        let mut found: Vec<u64> = Collect::named(&self.events, "uds_ecu_result")
            .iter()
            .map(|r| r["row"]["request"].as_u64().unwrap())
            .collect();
        found.sort_unstable();
        found
    }

    /// When this address was asked whether somebody is there.
    fn asked(&self, address: &str) -> Vec<u64> {
        self.asked
            .iter()
            .filter(|(_, header, request)| header == address && request == "3E00")
            .map(|(at, _, _)| *at)
            .collect()
    }

    /// The last request to all units.
    fn last_to_all(&self) -> u64 {
        let all = self.asked.iter().filter(|(_, h, _)| to_all_units(h));
        all.map(|(at, _, _)| *at).max().expect("OBD was asked")
    }

    /// The pauses in which the scan asked nothing: when each began, how long.
    fn pauses(&self) -> Vec<(u64, u64)> {
        self.asked
            .windows(2)
            .map(|two| (two[0].0, two[1].0 - two[0].0))
            .filter(|(_, long)| *long > self.wait_ms)
            .collect()
    }
}

/// The sweep over every address and the list of the brand, through an ELM327
/// and a raw CAN interface.
fn quiet_scans(quiet_ms: u64) -> Vec<(QuietAfterObd, &'static str)> {
    let mut out = Vec::new();
    for family in ["", "FIAT"] {
        out.push((QuietAfterObd::new(quiet_ms), family));
        out.push((QuietAfterObd::over_raw_can(quiet_ms), family));
    }
    out
}

/// The first answer of an Opel tells whose electrics it has. Only then the scan
/// asks the rest of that range, by the list as well as over all addresses.
#[test]
fn an_opel_is_asked_where_its_other_units_are() {
    for raw_can in [false, true] {
        for family in ["OPEL", ""] {
            for (body, more, not) in [
                ("241", ["244", "24A", "25F"], ["6B6", "6BF"]),
                ("6B4", ["6A0", "6B6", "752"], ["244", "25F"]),
            ] {
                let mut car = QuietAfterObd::new(0);
                car.wide = false;
                car.body = body;
                car.raw_can = raw_can;
                let which = format!("{body} {family:?} raw CAN {raw_can}");
                let scan = QuietScan::run_at(&car, family, Some("OPEL"));
                let unit = u64::from_str_radix(body, 16).unwrap();
                assert_eq!(scan.found(), [unit, 0x7E0], "{which}");
                let asked = |header: &str| scan.asked.iter().any(|(_, h, _)| h == header);
                for header in more {
                    assert!(asked(header), "{which}: {header} not asked");
                }
                for header in not {
                    assert!(!asked(header), "{which}: {header} asked");
                }
                // The page counts them as well.
                let progress = Collect::named(&scan.events, "uds_scan_progress");
                assert!(
                    progress
                        .iter()
                        .all(|p| p["index"].as_u64() < p["total"].as_u64())
                );
            }
        }
    }
}

/// A Discovery 3 has its units on 29 bit, where the list of the brand knows
/// next to nothing. Every scan of it finds a unit that no list names, and asks
/// nothing on 11 bit. On another Jaguar or Land Rover it is the other way round.
#[test]
fn a_land_rover_is_asked_on_the_width_it_talks_with() {
    for raw_can in [false, true] {
        for family in ["JLR", "", "JLR*"] {
            for wide in [true, false] {
                let mut car = QuietAfterObd::new(0);
                car.wide = wide;
                car.raw_can = raw_can;
                car.body = "DAD5F1";
                let which = format!("{family:?} raw CAN {raw_can} wide {wide}");
                let scan = QuietScan::run_at(&car, family, Some("JLR"));
                let found: &[u64] = if wide {
                    &[0x18DA_10F1, 0x18DA_D5F1]
                } else {
                    &[0x7E0]
                };
                assert_eq!(scan.found(), found, "{which}");
                let units = scan.asked.iter().filter(|(_, h, _)| !to_all_units(h));
                for (_, header, _) in units {
                    assert_eq!(header.starts_with("DA"), wide, "{which}: {header}");
                }
                assert_eq!(scan.asked("726").is_empty(), wide, "{which}");
                let started = &Collect::named(&scan.events, "uds_scan_started")[0];
                let total = match (wide, family) {
                    (true, _) => 240,
                    (false, "JLR") => 43,
                    (false, _) => 128,
                };
                assert_eq!(started["total"], total, "{which}");
            }
        }
    }
}

/// The measured timing of issue 427.
#[test]
fn a_scan_finds_an_engine_that_is_quiet_for_five_seconds_after_obd() {
    for (car, family) in quiet_scans(MEASURED_MS) {
        let which = format!("{family:?} raw CAN {}", car.raw_can);
        let scan = QuietScan::run(&car, family);
        let both = [u64::from(QUIET_ENGINE), u64::from(QUIET_BODY)];
        assert_eq!(scan.found(), both, "{which}");
        for result in Collect::named(&scan.events, "uds_ecu_result") {
            assert_eq!(result["row"]["dtcs"][0]["code"], "P0504", "{which}");
        }
        // The progress counts on behind the list, up to its new end.
        let progress = Collect::named(&scan.events, "uds_scan_progress");
        for (at, event) in progress.iter().enumerate() {
            assert_eq!(event["index"], at, "{which}");
        }
        assert_eq!(progress.last().unwrap()["total"], progress.len(), "{which}");
        assert!(progress.iter().any(|p| p["request"] == QUIET_ENGINE));
    }
}

/// One wait for the whole scan, and nothing to all units after it began:
/// that would start the quiet time again.
#[test]
fn a_scan_waits_once_and_asks_nothing_of_all_units_after_its_first_round() {
    for quiet_ms in [MEASURED_MS, u64::MAX] {
        for (car, family) in quiet_scans(quiet_ms) {
            let which = format!("{family:?} raw CAN {} quiet {quiet_ms}", car.raw_can);
            let scan = QuietScan::run(&car, family);
            let pauses = scan.pauses();
            assert!(pauses.len() <= 1, "{which}: {pauses:?}");
            if car.raw_can {
                assert_eq!(pauses.len(), 1, "{which}");
                assert!(pauses[0].1 <= WINDOW_MS, "{which}: {pauses:?}");
            }
            let last = *scan.asked("DA10F1").last().unwrap();
            assert!(last >= scan.last_to_all() + WINDOW_MS, "{which}");
            let first = scan.asked.iter().position(|(_, h, _)| !to_all_units(h));
            let after = &scan.asked[first.unwrap()..];
            assert!(after.iter().all(|(_, h, _)| !to_all_units(h)), "{which}");
        }
    }
}

/// Only who said nothing within the quiet time is asked again: a unit that
/// has answered is not, and neither is one first asked after that time.
#[test]
fn a_second_round_asks_only_the_units_that_may_have_been_quiet() {
    for (car, family) in quiet_scans(MEASURED_MS) {
        let which = format!("{family:?} raw CAN {}", car.raw_can);
        let scan = QuietScan::run(&car, family);
        let awake = scan.last_to_all() + WINDOW_MS;
        let mut addresses: Vec<&str> = scan.asked.iter().map(|(_, h, _)| h.as_str()).collect();
        addresses.sort_unstable();
        addresses.dedup();
        for address in addresses {
            let asked = scan.asked(address);
            // The raw CAN check asks before the scan reads the unit.
            if asked.len() < 2 || address == "DA10F1" || car.raw_can {
                continue;
            }
            assert_eq!(asked.len(), 2, "{which} {address}");
            assert!(address.starts_with("DA"), "{which} {address}");
            assert!(asked[0] < awake && asked[1] >= awake, "{which} {address}");
        }
        if !car.raw_can {
            assert_eq!(scan.asked("DA40F1").len(), 1, "{which}");
        }
    }
}

/// A car with 11 bit addresses is scanned in one round without a wait, also
/// when its engine says nothing.
#[test]
fn a_scan_with_11_bit_addresses_has_no_second_round() {
    for quiet_ms in [0, MEASURED_MS] {
        for (mut car, family) in quiet_scans(quiet_ms) {
            car.wide = false;
            let scan = QuietScan::run(&car, family);
            assert_eq!(scan.pauses(), [], "{family:?} raw CAN {}", car.raw_can);
            let started = &Collect::named(&scan.events, "uds_scan_started")[0];
            let progress = Collect::named(&scan.events, "uds_scan_progress");
            assert_eq!(started["total"], progress.len(), "{family:?}");
        }
    }
}

/// An engine that has answered OBD and lets the first question of its own
/// pass, without being silent, is found in the second round.
#[test]
fn an_engine_that_lets_the_first_question_pass_is_found() {
    for family in ["", "FIAT"] {
        let mut car = QuietAfterObd::new(0);
        // One unit is asked with 3E00 and, when silent, with 22F187.
        car.misses = 2;
        let scan = QuietScan::run(&car, family);
        assert!(
            scan.found().contains(&u64::from(QUIET_ENGINE)),
            "{family:?}"
        );
    }
}

/// A unit that answered OBD gets its second round also when it was asked long
/// after that request, and only let its first questions pass.
#[test]
fn an_engine_asked_late_that_lets_questions_pass_is_found() {
    let mut car = QuietAfterObd::new(0);
    // Of this brand the engine stands behind the other units.
    car.body = "DA15F1";
    car.body_ms = 1500;
    // Two on its 11 bit address, which is asked first, and two on this one.
    car.misses = 4;
    let scan = QuietScan::run(&car, "RENAULT");
    let engine = scan.asked("DA10F1");
    assert!(engine[0] > scan.last_to_all() + WINDOW_MS, "{engine:?}");
    assert!(scan.found().contains(&u64::from(QUIET_ENGINE)));
}

/// A cable pulled in the wait ends the scan at once.
#[test]
fn a_pulled_cable_ends_the_wait_for_quiet_units() {
    let car = QuietAfterObd::over_raw_can(MEASURED_MS);
    let sink = Arc::new(Collect::default());
    let handle = spawn(sink.clone(), AppSettings::default(), None);
    handle.send(Job::OpenTransport {
        transport: Box::new(car.clone()),
        protocol_order: "7".into(),
    });
    assert!(wait_for(&sink, "connected", 1, Duration::from_secs(10)));
    sink.take();
    handle.send(Job::ScanUds("FIAT".into()));
    let ten = Duration::from_secs(10);
    assert!(wait_for(&sink, "uds_scan_started", 1, ten));
    std::thread::sleep(Duration::from_millis(700));
    let pulled = Instant::now();
    car.gone.store(true, Ordering::SeqCst);
    assert!(wait_for(&sink, "uds_scan_finished", 1, ten));
    assert!(pulled.elapsed() < Duration::from_secs(2));
    handle.shutdown(Duration::from_secs(4));
}

/// Cancel and disconnect end the wait at once, on the real clock and from
/// another thread like the buttons do.
#[test]
fn cancel_and_disconnect_end_the_wait_for_quiet_units() {
    for disconnect in [false, true] {
        let car = QuietAfterObd::over_raw_can(MEASURED_MS);
        let sink = Arc::new(Collect::default());
        let handle = spawn(sink.clone(), AppSettings::default(), None);
        handle.send(Job::OpenTransport {
            transport: Box::new(car.clone()),
            protocol_order: "7".into(),
        });
        assert!(wait_for(&sink, "connected", 1, Duration::from_secs(10)));
        sink.take();
        handle.send(Job::ScanUds("FIAT".into()));
        assert!(wait_for(
            &sink,
            "uds_scan_started",
            1,
            Duration::from_secs(10)
        ));
        let started = sink.0.lock().unwrap().clone();
        let total = Collect::named(&started, "uds_scan_started")[0]["total"]
            .as_u64()
            .unwrap() as usize;
        let at_the_end = wait_for(&sink, "uds_scan_progress", total, Duration::from_secs(4));
        assert!(at_the_end);
        std::thread::sleep(Duration::from_millis(300));
        let asked = car.asked.lock().unwrap().len();
        let pressed = Instant::now();
        if disconnect {
            handle.close();
        } else {
            handle.cancel_scan();
        }
        assert!(wait_for(
            &sink,
            "uds_scan_finished",
            1,
            Duration::from_secs(4)
        ));
        assert!(pressed.elapsed() < Duration::from_secs(1));
        let events = sink.0.lock().unwrap().clone();
        assert_eq!(
            Collect::named(&events, "uds_scan_finished")[0]["cancelled"],
            true
        );
        // Nobody was asked again.
        let progress = Collect::named(&events, "uds_scan_progress");
        assert_eq!(progress.len(), total);
        if disconnect {
            assert!(wait_for(&sink, "closed", 1, Duration::from_secs(4)));
        }
        assert!(
            car.asked.lock().unwrap()[asked..]
                .iter()
                .all(|(_, header, _)| to_all_units(header))
        );
        handle.shutdown(Duration::from_secs(4));
    }
}

/// The word of the owner counts for the car it was said about.
#[test]
fn a_picked_model_belongs_to_one_vin() {
    let (mut worker, _sink) = demo_worker();
    worker.handle(Job::PickedModel {
        vin: "WVWZZZ1JZ2W123456".into(),
        model: "Volkswagen|Bora|I".into(),
    });
    assert_eq!(worker.picked_for("WVWZZZ1JZ2W123456"), "Volkswagen|Bora|I");
    assert_eq!(worker.picked_for("WVWZZZ1JZ2W123457"), "");
}

#[test]
fn lifetime_values_of_the_demo_car() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::ReadLifetime);
    let events = sink.take();
    let row = &Collect::named(&events, "lifetime")[0]["row"];
    let near = |key: &str, value: f64, margin: f64| {
        let got = row[key].as_f64().unwrap();
        assert!((got - value).abs() < margin, "{key}: {got}");
    };
    near("consumption", 7.2, 0.1);
    near("recentConsumption", 6.8, 0.2);
    near("engineHours", 1148.0, 1.0);
    near("averageSpeed", 42.0, 0.5);
}

#[test]
fn lifetime_values_without_a_car_are_null() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::ReadLifetime);
    let events = sink.take();
    assert!(Collect::named(&events, "lifetime")[0]["row"].is_null());
}

#[test]
fn used_car_check_after_clearing_is_red() {
    let (mut worker, sink) = demo_worker();
    worker.used_car_live_seconds = 1;
    worker.handle(Job::ClearFaults);
    sink.take();
    worker.handle(Job::UsedCarCheck(String::new()));
    let events = sink.take();
    let row = &Collect::named(&events, "used_car_result")[0]["row"];
    let ids = items(row);
    assert!(ids.iter().any(|i| i == "cleared_recently"), "{ids:?}");
    // P0171 and P0420 are permanent: they survive mode 04.
    assert!(ids.iter().any(|i| i == "cleared_but_permanent"), "{ids:?}");
    assert_eq!(row["permanentFaults"], 2);
    assert_eq!(row["light"], 2);
    // No VIN from the papers, and the other units were not searched.
    assert_eq!(row["notChecked"].as_array().unwrap().len(), 2);

    // After a search their faults are in it.
    worker.handle(Job::ScanUds("".into()));
    sink.take();
    worker.handle(Job::UsedCarCheck(String::new()));
    let events = sink.take();
    let row = &Collect::named(&events, "used_car_result")[0]["row"];
    assert_eq!(row["notChecked"].as_array().unwrap().len(), 1);
    assert!(items(row).iter().any(|i| i.starts_with("units_")));
}

/// The electric cars whose battery values are only in OBDb get them too.
#[test]
fn the_used_car_check_knows_the_battery_of_obdb_cars() {
    use super::used_car::{battery_values, both};
    use caruspex_record::{obdb_packs_for, packs_for_model};
    for (brand, model, year, request) in [
        ("Kia", "EV3", 2025, "220105"),
        ("Kia", "EV6", 2022, "220105"),
        ("Kia", "EV9", 2024, "220105"),
        ("Genesis", "GV60", 2023, "220105"),
        ("Renault", "Zoe", 2021, "229003"),
    ] {
        let packs = packs_for_model(brand, model);
        let found = battery_values(&packs, &obdb_packs_for(brand, model, year));
        let health = found
            .iter()
            .flat_map(|(_, values)| values)
            .any(|(name, pid)| *name == "SOH" && pid.request == request);
        assert!(health, "{brand} {model} {year}: {found:?}");
    }
    // The first pack that answered counts, the next one fills the gaps.
    let facts = |pack: &str, read, soh, soc| caruspex_analysis::used_car::BatteryFacts {
        pack: pack.into(),
        read,
        soh,
        soc,
        ..Default::default()
    };
    let all = both(
        facts("A", true, None, Some(60.0)),
        facts("B", true, Some(91.0), Some(55.0)),
    );
    assert_eq!(
        (all.pack.as_str(), all.soh, all.soc),
        ("A, B", Some(91.0), Some(60.0))
    );
    let silent = facts("A", false, None, None);
    assert_eq!(
        both(silent.clone(), facts("B", true, Some(91.0), None)).pack,
        "B"
    );
    assert_eq!(both(silent, facts("B", false, None, None)).pack, "A");
    // A combustion car has none.
    assert!(battery_values(&[], &obdb_packs_for("Kia", "Picanto", 2020)).is_empty());
}

#[test]
fn used_car_check_needs_a_connection() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::UsedCarCheck(String::new()));
    let events = sink.take();
    assert_eq!(Collect::named(&events, "failed").len(), 1);
    assert!(Collect::named(&events, "used_car_result").is_empty());
}

#[test]
fn uds_scan_finds_the_demo_units() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    // The generic sweep asks the engine first; the demo answers on
    // 7E0, 7E1 and four body units.
    worker.handle(Job::ScanUds("".into()));
    let events = sink.take();
    let started = &Collect::named(&events, "uds_scan_started")[0];
    assert_eq!(started["generic"], true);
    let found = Collect::named(&events, "uds_ecu_result");
    assert!(found.len() >= 4, "{found:?}");
    assert!(found.iter().any(|r| r["row"]["request"] == 0x7E0));
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["present"].as_u64().unwrap() as usize, found.len());
    assert_eq!(finished["cancelled"], false);
}

/// A protocol typed by hand says nothing about the car: its faults can still
/// be read, and the scan asks for a new connection.
#[test]
fn a_protocol_typed_by_hand_is_not_blamed_on_the_car() {
    let (mut worker, sink) = demo_worker();
    worker.handle(Job::SendRaw("ATSP0".into()));
    sink.take();
    worker.handle(Job::ReadFaults);
    let events = sink.take();
    let faults = Collect::named(&events, "faults");
    assert!(!faults[0]["rows"].as_array().unwrap().is_empty());
    worker.handle(Job::ScanUds("".into()));
    let finished = &Collect::named(&sink.take(), "uds_scan_finished")[0];
    let note = finished["note"].as_str().unwrap();
    assert!(note.contains("neu verbinden"), "{note}");
}

/// The page cannot name an address of its own: only what the last scan found
/// is cleared.
#[test]
fn only_a_unit_of_the_last_scan_is_cleared() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    let clear = |worker: &mut Worker, request: u32, response: u32| {
        worker.handle(Job::ClearUdsEcu {
            request,
            response,
            extended29: false,
            bus: String::new(),
            name: "Engine".into(),
        });
        Collect::named(&sink.take(), "uds_clear_result")[0]["ok"] == true
    };
    assert!(!clear(&mut worker, 0x7E0, 0x7E8), "before any scan");
    worker.handle(Job::ScanUds("".into()));
    sink.take();
    assert!(!clear(&mut worker, 0x123, 0x12B));
    assert!(!clear(&mut worker, 0x7E0, 0x123));
    assert!(clear(&mut worker, 0x7E0, 0x7E8));
}

/// The list of Mercedes is a start: the addresses behind it are asked as well,
/// and a smart of 2014 on gets its units by name in front of them.
#[test]
fn a_mercedes_is_scanned_beyond_its_list() {
    let (mut worker, sink) = demo_worker();
    worker.car_family = Some("MERCEDES".into());
    let vin = worker.car_vin.trim().to_string();
    for (model, body) in [("", None), ("Smart|Fortwo|453", Some(0x745))] {
        worker.picked_model = Some((vin.clone(), model.into()));
        sink.take();
        worker.handle(Job::ScanUds("MERCEDES".into()));
        let events = sink.take();
        assert_eq!(
            Collect::named(&events, "uds_scan_started")[0]["generic"],
            true
        );
        let progress = Collect::named(&events, "uds_scan_progress");
        let of = |request: u32| -> Vec<&Value> {
            let same = |p: &&Value| p["request"] == request;
            progress.iter().filter(same).collect()
        };
        for request in [0x784, 0x788, 0x792, 0x796, 0x745] {
            assert_eq!(of(request).len(), 1, "{model} {request:X}");
        }
        // The id a known unit answers on is no address.
        assert_eq!(of(0x765).len(), usize::from(body.is_none()), "{model}");
        let named = of(0x745)[0]["kind"] != caruspex_data::ecu_addresses::EcuKind::Other as i32;
        assert_eq!(named, body.is_some(), "{model}");
        assert!(of(0x61A).is_empty() && of(0x662).is_empty(), "{model}");
    }
}

/// The unit that can set off the alarm of an MG is not asked by any scan, the
/// page learns that it was left out, and it is asked when the user picks it.
#[test]
fn a_scan_leaves_out_what_can_set_off_the_alarm() {
    let (mut worker, sink) = demo_worker();
    let asks_740 = |events: &[(String, Value)]| {
        Collect::named(events, "uds_scan_progress")
            .iter()
            .any(|p| p["request"] == 0x740)
    };
    let total = |events: &[(String, Value)]| {
        let started = &Collect::named(events, "uds_scan_started")[0];
        (
            started["total"].as_u64().unwrap(),
            started["leftOut"].as_array().unwrap().clone(),
        )
    };
    // The demo car is no MG: the sweep asks every address.
    sink.take();
    worker.handle(Job::ScanUds("".into()));
    let events = sink.take();
    assert!(asks_740(&events));
    let (all, left_out) = total(&events);
    assert!(left_out.is_empty());

    // An MG by its VIN: the sweep, its own list and the list of another
    // brand that holds the same address.
    worker.car_family = Some("MG".into());
    for family in ["", "MG", "HYUNDAI"] {
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        assert!(!asks_740(&events), "{family}");
        if family.is_empty() {
            let (asked, left_out) = total(&events);
            assert_eq!(asked, all - 1);
            assert_eq!(left_out.len(), 1);
            assert_eq!(left_out[0]["request"], 0x740);
        }
    }
    // Its VIN could not be read, but its list was chosen.
    worker.car_family = None;
    worker.handle(Job::ScanUds("MG".into()));
    let events = sink.take();
    assert!(!asks_740(&events));
    assert_eq!(total(&events).1.len(), 1);

    // Picked: asked once. The demo car has nothing there.
    worker.handle(Job::AskLeftOutUnit(0x740));
    let events = sink.take();
    let result = &Collect::named(&events, "uds_left_out_result")[0];
    assert_eq!(result["request"], 0x740);
    assert_eq!(result["present"], false);
    // Nothing the scan did not leave out is asked this way.
    worker.handle(Job::AskLeftOutUnit(0x740));
    worker.handle(Job::AskLeftOutUnit(0x760));
    assert!(Collect::named(&sink.take(), "uds_left_out_result").is_empty());
    // One that answers comes with its faults, like a unit of the scan.
    worker.left_out = vec![caruspex_data::ecu_addresses::ecu_from_ids(
        0x760, 0x768, false, "ABS",
    )];
    worker.handle(Job::AskLeftOutUnit(0x760));
    let events = sink.take();
    assert_eq!(
        Collect::named(&events, "uds_left_out_result")[0]["present"],
        true
    );
    assert_eq!(
        Collect::named(&events, "uds_ecu_result")[0]["row"]["request"],
        0x760
    );
    assert_eq!(
        Collect::named(&events, "busy").last().unwrap()["active"],
        false
    );
}

/// The search over all usual addresses is Renault's own when the car is one,
/// or when the user says so for a car that tells no VIN.
#[test]
fn the_search_over_all_addresses_knows_the_units_of_a_renault() {
    let (mut worker, sink) = demo_worker();
    let mut scan = |own: &str, family: &str| {
        sink.take();
        worker.car_family = Some(own.into());
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let started = &Collect::named(&events, "uds_scan_started")[0];
        assert_eq!(started["generic"], true, "{own} {family}");
        let asked: Vec<u64> = Collect::named(&events, "uds_scan_progress")
            .iter()
            .map(|p| p["request"].as_u64().unwrap())
            .collect();
        assert_eq!(started["total"], asked.len(), "{own} {family}");
        asked
    };
    let renault = scan("RENAULT", "");
    assert_eq!(scan("", "RENAULT*"), renault);
    // Nissan's units answer the same way. A Leaf may tell no VIN over OBD.
    let nissan = scan("NISSAN", "");
    assert_eq!(scan("", "NISSAN*"), nissan);
    for request in [0x797, 0x79B, 0x745, 0x73F, 0x7AA, 0x701] {
        assert!(nissan.contains(&request), "{request:X}");
    }
    for answer in [0x763, 0x765, 0x79A, 0x7BB] {
        assert!(!nissan.contains(&answer), "{answer:X}");
    }
    // A Honda talks with 29 bit: every unit address there, nothing at 700.
    let honda = scan("HONDA", "");
    assert_eq!(scan("", "HONDA*"), honda);
    for request in [0x18DA_10F1, 0x18DA_02F1, 0x18DA_B3F1, 0x18DA_99F1, 0x7E1] {
        assert!(honda.contains(&request), "{request:X}");
    }
    assert!(!honda.contains(&0x760));
    // The known units first, the pair of the charger among them, then the
    // unknown ones. Never where a unit answers.
    assert_eq!(renault[0], 0x7E0);
    for request in [0x752, 0x792, 0x7AA, 0x701, 0x79F] {
        assert!(renault.contains(&request), "{request:X}");
    }
    for answer in [0x734, 0x760, 0x793, 0x7BB] {
        assert!(!renault.contains(&answer), "{answer:X}");
    }
    // A Peugeot, a Citroën or a DS has its own as well, and nothing is sent
    // where the car sends its fault log.
    let psa = scan("PSA", "");
    assert_eq!(scan("", "PSA*"), psa);
    for request in [0x6A8, 0x6A0, 0x744, 0x752, 0x760, 0x755] {
        assert!(psa.contains(&request), "{request:X}");
    }
    for own in [0x652, 0x712, 0x768, 0x772, 0x788, 0x796] {
        assert!(!psa.contains(&own), "{own:X}");
    }
    // A Volvo: its list, then the rest, never where a unit of it answers.
    let volvo = scan("VOLVO", "");
    assert_eq!(scan("", "VOLVO*"), volvo);
    for request in [0x7E0, 0x1DD0_1A01, 0x726, 0x731] {
        assert!(volvo.contains(&request), "{request:X}");
    }
    assert!(!volvo.contains(&0x768) && !volvo.contains(&0x1DD0_1C01));
    // Every other car as before.
    assert!(scan("FORD", "").contains(&0x760));
}

/// The values of the app that ask the body control unit of an MG are marked,
/// so the pages do not read them by themselves; nothing else is marked.
#[test]
fn values_that_can_set_off_the_alarm_are_marked() {
    use caruspex_vehicles::catalog;
    let mut marked = 0;
    for (id, g) in catalog::all().iter().enumerate() {
        if !["MG", "Hyundai", "Subaru"].contains(&g.brand) {
            continue;
        }
        for pack in crate::knowledge::obdb_packs(Some(id), 0)
            .as_array()
            .unwrap()
        {
            for v in pack["values"].as_array().unwrap() {
                let alarm = v["alarm"] == true;
                if g.brand != "MG" {
                    assert!(!alarm, "{} {v}", g.brand);
                    continue;
                }
                if v["header"] == "740" {
                    assert!(alarm, "{v}");
                }
                marked += usize::from(alarm);
                // The battery, charger and motor values stay as they were.
                let name = v["name"].as_str().unwrap();
                assert!(!(alarm && name.contains("attery")), "{name}");
            }
        }
    }
    assert!(marked > 30, "{marked}");
    assert!(crate::knowledge::alarm_notice("MG").contains("MG"));
    assert!(crate::knowledge::alarm_notice("Hyundai").is_empty());
    assert!(crate::knowledge::alarm_notice("").is_empty());
}

fn demo_worker_with(adapter: caruspex_demo::DemoAdapter) -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    let options = DemoOptions {
        adapter,
        latency_scale: 0.0,
        engine_start_seconds: 0.0,
        ..DemoOptions::default()
    };
    worker.handle(Job::OpenTransport {
        transport: Box::new(DemoTransport::new(options)),
        protocol_order: "6".into(),
    });
    (worker, sink)
}

#[test]
fn an_obdlink_ex_reaches_the_body_unit_on_the_ms_can_and_comes_back() {
    use caruspex_demo::DemoAdapter;
    let (mut worker, sink) = demo_worker_with(DemoAdapter::ObdLinkEx);
    let events = sink.take();
    let connected = &Collect::named(&events, "connected")[0];
    assert_eq!(connected["stnBuses"], json!(["ms"]));

    worker.handle(Job::ScanUds("FORD@MS".into()));
    let events = sink.take();
    let found = Collect::named(&events, "uds_ecu_result");
    assert_eq!(found.len(), 1, "{events:?}");
    assert_eq!(found[0]["row"]["request"], 0x726);
    // The row and the start of the scan name the bus, for the X-ray view.
    assert_eq!(found[0]["row"]["bus"], "ms");
    assert_eq!(Collect::named(&events, "uds_scan_started")[0]["bus"], "ms");
    assert_eq!(worker.elm.stn_bus(), StnBus::HighSpeed);
    assert!(worker.elm.request("0100", 0x01, 2000).ok());

    // The SW-CAN is not there on the EX: the scan says why.
    worker.handle(Job::ScanUds("GM@SW".into()));
    let events = sink.take();
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["present"], 0);
    assert!(!finished["note"].as_str().unwrap().is_empty());

    // A plain ELM327 offers none, but it may have a switch HS/MS. An OBDLink
    // without the transceiver has no switch either.
    for (adapter, buses) in [
        (DemoAdapter::CloneV15, json!(["switch"])),
        (DemoAdapter::ObdLinkStn, json!([])),
    ] {
        let (_plain, sink) = demo_worker_with(adapter);
        let connected = &Collect::named(&sink.take(), "connected")[0];
        assert_eq!(connected["stnBuses"], buses);
    }
}

/// Cancels the scan once it reaches the sixth unit, from inside the
/// event stream, the way the interface's cancel button would.
struct CancelAt {
    events: Collect,
    cancel: Arc<AtomicBool>,
}

impl Sink for CancelAt {
    fn emit(&self, event: &str, payload: Value) {
        if event == "uds_scan_progress" && payload["index"] == 5 {
            self.cancel.store(true, Ordering::SeqCst);
        }
        self.events.emit(event, payload);
    }
}

#[test]
fn uds_scan_can_be_cancelled() {
    let cancel = Arc::new(AtomicBool::new(false));
    let sink = Arc::new(CancelAt {
        events: Collect::default(),
        cancel: cancel.clone(),
    });
    let mut worker = Worker::new(sink.clone(), cancel);
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(DemoTransport::new(DemoOptions {
            latency_scale: 0.0,
            ..DemoOptions::default()
        })),
        protocol_order: "6".into(),
    });
    worker.handle(Job::ScanUds("".into()));
    let events = sink.events.take();
    let progress = Collect::named(&events, "uds_scan_progress");
    assert_eq!(
        progress.len(),
        6,
        "stops right after the unit it was cancelled at"
    );
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["cancelled"], true);
}

#[test]
fn adapter_probe_and_raw_command() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::ProbeAdapter);
    worker.handle(Job::SendRaw("ATI".into()));
    let events = sink.take();
    let report = &Collect::named(&events, "adapter_report")[0]["row"];
    assert_eq!(report["reachable"], true);
    assert!(!report["verdict"].as_str().unwrap().is_empty());
    // Connecting leaves the headers on; the answers still count.
    assert!(report["roundTripMs"].as_f64().unwrap() > 0.0, "{report}");
    let reply = &Collect::named(&events, "raw_reply")[0]["reply"];
    assert!(reply.as_str().unwrap().contains("ELM327"), "{reply}");
}

// The field for raw commands reads. What writes, clears or hides something
// gets the reason as its answer, and the codes of the car stay.
#[test]
fn raw_commands_only_read() {
    let (mut worker, sink) = demo_worker();
    let mut ask = |command: &str| {
        sink.take();
        worker.handle(Job::SendRaw(command.into()));
        let events = sink.take();
        let replies = Collect::named(&events, "raw_reply");
        assert_eq!(replies.len(), 1, "{command:?}");
        replies[0]["reply"].as_str().unwrap().to_string()
    };
    let before = ask("03");
    // The adapter shows headers here: 7E8, the length, then the service.
    assert!(before.contains("7E80643"), "{before}");
    for refused in ["04", "0100\r04", "2EF19001", "3101FF00", "ATCAF0", ""] {
        let reply = ask(refused);
        assert!(reply.starts_with("Nicht gesendet"), "{refused:?}: {reply}");
    }
    assert_eq!(ask("03"), before);
}

#[test]
fn custom_values_of_the_demo_pack() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    let keys: Vec<i32> = built_in_packs()
        .iter()
        .filter(|p| p.pack == "caruspex-demo")
        .map(|p| p.key)
        .collect();
    assert!(!keys.is_empty());
    worker.handle(Job::ReadCustom(keys.clone()));
    let events = sink.take();
    let read = &Collect::named(&events, "custom_read")[0];
    assert!(read["ok"].as_u64().unwrap() > 0, "{read}");
    assert!(
        Collect::live_rows(&events)
            .iter()
            .any(|v| keys.contains(&(v["pid"].as_i64().unwrap() as i32)))
    );
}

// Everything known for a car: each control unit reports once, what it gave
// comes as live values, and the end comes also after a cancel.
#[test]
fn car_values_come_unit_by_unit() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    let demo: Vec<i32> = built_in_packs()
        .iter()
        .filter(|p| p.pack == "caruspex-demo")
        .map(|p| p.key)
        .collect();
    // A battery unit the demo car does not have.
    let leaf: Vec<i32> = built_in_packs()
        .iter()
        .filter(|p| p.pack == "nissan-leaf-ze0-aze0")
        .map(|p| p.key)
        .collect();
    assert!(leaf.len() > 1);
    let keys: Vec<i32> = leaf.iter().chain(&demo).copied().collect();
    worker.handle(Job::ReadCarValues(keys.clone()));
    let events = sink.take();
    let units = Collect::named(&events, "car_values_unit");
    let count = |field: &str| -> usize {
        units
            .iter()
            .map(|u| u[field].as_array().unwrap().len())
            .sum()
    };
    assert_eq!(count("read") + count("missing"), keys.len());
    assert!(units.iter().any(|u| u["answer"] == "silent"), "{units:?}");
    assert!(units.iter().any(|u| u["answer"] == "yes"), "{units:?}");
    assert_eq!(
        Collect::live_rows(&events)
            .iter()
            .filter(|r| r["text"] == "")
            .count(),
        count("read")
    );
    assert_eq!(
        Collect::named(&events, "car_values_finished"),
        [json!({ "cancelled": false })]
    );
    let busy = Collect::named(&events, "busy");
    assert_eq!(busy.last().unwrap()["active"], false);

    // Without a connection the page still gets its end.
    worker.handle(Job::Close);
    sink.take();
    worker.handle(Job::ReadCarValues(keys));
    let events = sink.take();
    assert_eq!(
        Collect::named(&events, "car_values_finished"),
        [json!({ "cancelled": true })]
    );
}

// The tire unit of a Toyota behind extended addressing: four pressures, and
// a spare wheel without one. That is neither a number nor a failure, the row
// says so with the reason.
#[test]
fn a_value_the_car_does_not_have_is_shown_as_such() {
    let tires: Vec<_> = caruspex_record::obdb_packs_for("Toyota", "Camry", 2020)
        .iter()
        .map(|p| caruspex_record::obdb_pack_pids(&p.id))
        .map(|pids| {
            let tires = pids.into_iter().filter(|p| p.request == "2130");
            tires.map(|p| p.key).collect::<Vec<i32>>()
        })
        .find(|keys| !keys.is_empty())
        .expect("OBDb has the tire pressures");
    assert_eq!(tires.len(), 5);
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::ReadCustom(tires));
    let events = sink.take();
    let read = &Collect::named(&events, "custom_read")[0];
    assert_eq!((&read["ok"], &read["failed"]), (&json!(4), &json!(0)));
    let rows = Collect::live_rows(&events);
    assert_eq!(rows.len(), 5);
    let missing: Vec<_> = rows.iter().filter(|r| r["text"] != "").collect();
    assert_eq!(missing.len(), 1, "{rows:?}");
    assert_eq!(missing[0]["text"], "kein Wert");
    assert!(!missing[0]["reason"].as_str().unwrap().is_empty());
}

// A VAG diesel value from OBDb that needs the extended session, read from
// the demo engine (which keeps 22 114E in that session): only in pro mode,
// marked as read in the session, and the session is left when the value is
// no longer polled.
#[test]
fn extended_session_values_in_pro_mode_only_and_left_afterwards() {
    let key = caruspex_record::obdb_packs()
        .iter()
        .flat_map(|p| caruspex_record::obdb_pack_pids(&p.id))
        .find(|p| p.session == 0x03 && p.request == "22114E" && p.header == "7E0")
        .expect("an OBDb soot mass value")
        .key;
    let (mut worker, sink) = demo_worker();
    sink.take();

    // Beginner mode (the default): shown as unavailable, with the reason.
    worker.handle(Job::ReadCustom(vec![key]));
    let rows = Collect::live_rows(&sink.take());
    assert_eq!(rows.len(), 1);
    assert!(rows[0].get("session").is_none());
    assert!(
        rows[0]["reason"].as_str().unwrap().contains("Profimodus"),
        "{}",
        rows[0]
    );
    assert!(!worker.sessions.any_active());

    // Pro mode: read in the session; read once only, so it is left again.
    worker.apply_settings(AppSettings {
        pro_mode: true,
        ..AppSettings::default()
    });
    worker.handle(Job::ReadCustom(vec![key]));
    let rows = Collect::live_rows(&sink.take());
    assert_eq!(rows[0]["session"], true, "{}", rows[0]);
    assert!(rows[0].get("reason").is_none());
    assert!(!worker.sessions.any_active());

    // Polled: the engine stays in the session between ticks ...
    worker.handle(Job::StartCustomPoll(vec![key]));
    worker.poll_tick();
    assert!(worker.sessions.any_active());
    // ... until the values change to ones without it, or the measurement stops.
    worker.handle(Job::StartCustomPoll(vec![]));
    assert!(!worker.sessions.any_active());
    worker.handle(Job::StartCustomPoll(vec![key]));
    worker.poll_tick();
    assert!(worker.sessions.any_active());
    worker.handle(Job::StopLive);
    assert!(!worker.sessions.any_active());

    // Switched off in the settings: left at once, then shown as unavailable.
    worker.handle(Job::StartCustomPoll(vec![key]));
    worker.poll_tick();
    assert!(worker.sessions.any_active());
    worker.apply_settings(AppSettings {
        pro_mode: true,
        extended_session_values: false,
        ..AppSettings::default()
    });
    assert!(!worker.sessions.any_active());
    sink.take();
    worker.handle(Job::ReadCustom(vec![key]));
    // What the loop still held back comes first.
    let rows = Collect::live_rows(&sink.take());
    let row = rows.last().unwrap();
    assert!(
        row["reason"].as_str().unwrap().contains("Einstellungen"),
        "{row}"
    );
}

/// An adapter that answers, in front of a car that does not.
#[derive(Default)]
struct SilentCar {
    reply: Vec<u8>,
}

impl Transport for SilentCar {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = String::from_utf8_lossy(data).trim().to_ascii_uppercase();
        let answer = match command.as_str() {
            "" => "",
            "ATZ" => "ELM327 v1.5",
            "STI" => "?",
            "0100" => "UNABLE TO CONNECT",
            _ => "OK",
        };
        self.reply = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.reply)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "silent".into()
    }
}

#[test]
fn a_failed_connect_comes_with_the_checklist() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::OpenTransport {
        transport: Box::new(SilentCar::default()),
        protocol_order: "3".into(),
    });
    let events = sink.take();
    let failed = Collect::named(&events, "failed");
    assert_eq!(failed.len(), 1);
    let help = &failed[0]["help"];
    let state = |id: &str| {
        help["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == id)
            .map(|i| i["state"].as_str().unwrap_or_default().to_string())
    };
    assert_eq!(state("bus").as_deref(), Some("problem"));
    assert_eq!(state("ignition").as_deref(), Some("problem"));
    assert_eq!(state("clone").as_deref(), Some("check"));
    assert_eq!(state("power").as_deref(), Some("fine"));
    assert!(
        help["found"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l.as_str().unwrap().contains("UNABLE TO CONNECT"))
    );
}

#[test]
fn not_connected_answers() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::ScanUds("VAG".into()));
    worker.handle(Job::BruteForceClear(3));
    worker.handle(Job::ReadMonitors);
    worker.handle(Job::StartRecording("x.jsonl".into()));
    let events = sink.take();
    assert_eq!(
        Collect::named(&events, "uds_scan_finished")[0]["present"],
        0
    );
    assert_eq!(
        Collect::named(&events, "clear_finished")[0]["everythingGone"],
        false
    );
    assert_eq!(
        Collect::named(&events, "monitor_results")[0]["rows"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        Collect::named(&events, "recording_state")[0]["active"],
        false
    );
}

#[test]
fn closing_reports_closed() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    worker.handle(Job::Close);
    let events = sink.take();
    assert_eq!(Collect::named(&events, "closed").len(), 1);
    worker.handle(Job::ReadFaults);
    assert!(Collect::named(&sink.take(), "faults").is_empty());
}

/// A VAG engine unit behind TP 2.0, just enough for the KKL pages: the
/// channel, short KWP2000 answers, the fault memory. Other units refuse
/// the channel at once, so the scan stays quick.
#[derive(Default)]
pub(super) struct Tp20Engine {
    out: std::collections::VecDeque<caruspex_net::CanFrame>,
    inbound: Vec<u8>,
    seq: u8,
    faults: bool,
}

impl Tp20Engine {
    pub(super) fn with_faults() -> Self {
        Self {
            faults: true,
            ..Self::default()
        }
    }

    fn say(&mut self, id: u32, data: Vec<u8>) {
        self.out.push_back(caruspex_net::CanFrame {
            id,
            extended: false,
            data,
        });
    }
}

impl caruspex_net::CanLink for Tp20Engine {
    fn send(&mut self, f: &caruspex_net::CanFrame) -> bool {
        let first = f.data[0];
        if f.id == 0x200 {
            let reply = if first == 0x01 {
                vec![0x00, 0xD0, 0x00, 0x03, 0x40, 0x07, 0x01]
            } else {
                vec![0x00, 0xD6, 0x00, 0x10, 0x00, 0x10, 0x01]
            };
            self.say(0x200 + u32::from(first), reply);
            return true;
        }
        match first {
            0xA0 | 0xA3 => self.say(0x300, vec![0xA1, 0x0F, 0x8A, 0xFF, 0x32, 0xFF]),
            0xA8 => self.say(0x300, vec![0xA8]),
            _ if first >> 4 <= 3 => {
                self.inbound.extend_from_slice(&f.data[1..]);
                self.say(0x300, vec![0xB0 | ((first + 1) & 0x0F)]);
                if first >> 4 == 1 {
                    let request = std::mem::take(&mut self.inbound);
                    let answer = match request[2] {
                        0x10 => vec![0x50, request[3]],
                        0x1A => [&[0x5A, 0x9B][..], b"1K0907115"].concat(),
                        0x18 if self.faults => vec![0x58, 0x01, 0x40, 0x66, 0xE0],
                        0x18 => vec![0x58, 0x00],
                        0x14 => {
                            self.faults = false;
                            vec![0x54, 0xFF, 0x00]
                        }
                        0x21 => vec![0x61, request[3], 0x01, 0xC8, 0x14],
                        service => vec![service + 0x40],
                    };
                    let mut data = (answer.len() as u16).to_be_bytes().to_vec();
                    data.extend_from_slice(&answer);
                    let chunks: Vec<Vec<u8>> = data.chunks(7).map(<[u8]>::to_vec).collect();
                    for (i, chunk) in chunks.iter().enumerate() {
                        let kind: u8 = if i + 1 == chunks.len() { 0x1 } else { 0x2 };
                        let mut packet = vec![(kind << 4) | self.seq];
                        self.seq = (self.seq + 1) & 0x0F;
                        packet.extend_from_slice(chunk);
                        self.say(0x300, packet);
                    }
                }
            }
            _ => {}
        }
        true
    }
    fn receive(&mut self, _timeout_ms: u64) -> Option<caruspex_net::CanFrame> {
        self.out.pop_front()
    }
    fn name(&self) -> String {
        "TP 2.0 test".into()
    }
}

#[test]
fn kkl_pages_use_tp20_on_the_can_interface() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));

    // Without a CAN connection TP 2.0 says what is missing.
    worker.handle(Job::OpenKkl {
        device: TP20_DEVICE.into(),
        ecu_address: 0x01,
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "kkl_message")[1]["isError"], true);

    worker.can_link = Some(SharedCanLink::new(Box::new(Tp20Engine {
        faults: true,
        ..Tp20Engine::default()
    })));
    worker.handle(Job::OpenKkl {
        device: TP20_DEVICE.into(),
        ecu_address: 0x01,
    });
    let events = sink.take();
    let connected = Collect::named(&events, "kkl_connected");
    assert_eq!(connected.last().unwrap()["connected"], true);
    assert_eq!(connected.last().unwrap()["identification"], "1K0907115");
    assert_eq!(
        Collect::named(&events, "kkl_protocol")[0]["protocolName"],
        "KWP2000 (TP 2.0)"
    );
    assert!(worker.kkl_keep_alive_timer.active);
    worker.kkl_keep_alive_tick();
    assert!(worker.kkl_connected());

    worker.handle(Job::StartBasicSetting(1));
    worker.basic_setting_tick();
    let events = sink.take();
    // Closed over KWP2000: nothing starts, and the page learns why.
    assert!(!worker.basic_setting_timer.active);
    assert!(Collect::named(&events, "basic_setting_values").is_empty());
    assert_eq!(Collect::named(&events, "kkl_message")[0]["isError"], true);
    worker.handle(Job::CloseKkl);
    assert!(!worker.kkl_connected());

    // The scan of all units: the engine with its fault, cleared.
    worker.handle(Job::ScanAllEcus {
        device: TP20_DEVICE.into(),
        clear_attempts: 2,
    });
    let events = sink.take();
    let finished = &Collect::named(&events, "scan_finished")[0];
    assert_eq!(finished["present"], 1);
    assert_eq!(finished["withFaults"], 0);
    let engine = &Collect::named(&events, "scan_ecu_result")[0]["row"];
    assert_eq!(engine["present"], true);
    assert!(
        engine["identification"]
            .as_str()
            .unwrap()
            .contains("TP 2.0")
    );

    // Closing the adapter lets go of the interface.
    worker.handle(Job::Close);
    assert!(worker.can_link.is_none());
}

fn bare_worker() -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    (worker, sink)
}

#[test]
fn the_bmw_scan_runs_on_the_simulated_e46_and_clears_only_when_asked() {
    let (mut worker, sink) = bare_worker();
    worker.handle(Job::ScanBmw {
        device: "sim:e46".into(),
        clear: false,
        all: false,
    });
    let events = sink.take();
    let finished = &Collect::named(&events, "bmw_scan_finished")[0];
    assert_eq!(finished["present"], 9, "{events:?}");
    assert_eq!(finished["withFaults"], 4);
    assert_eq!(finished["error"], "");
    let units = Collect::named(&events, "bmw_unit");
    let dme = units
        .iter()
        .map(|u| &u["row"])
        .find(|r| r["address"] == 0x12)
        .unwrap();
    assert_eq!(dme["protocol"], "ds2");
    assert_eq!(dme["protocolLabel"], "DS2");
    assert_eq!(dme["faults"][0]["code"], "0x2A");
    assert!(dme["faults"][0]["present"].is_null());
    assert!(Collect::named(&events, "bmw_clear_result").is_empty());
    assert!(Collect::named(&events, "bmw_scan_progress").len() >= 9);

    // One unit cleared: the airbag is empty afterwards.
    worker.handle(Job::ClearBmwUnit {
        device: "sim:e46".into(),
        address: 0xA4,
        protocol: "ds2".into(),
    });
    let events = sink.take();
    let result = &Collect::named(&events, "bmw_clear_result")[0];
    assert_eq!(result["ok"], true);
    assert_eq!(result["remaining"], 0);
    let row = &Collect::named(&events, "bmw_unit")[0]["row"];
    assert_eq!(row["faults"].as_array().unwrap().len(), 0);

    // The simulated car remembers it in the next scan.
    worker.handle(Job::ScanBmw {
        device: "sim:e46".into(),
        clear: false,
        all: false,
    });
    let events = sink.take();
    assert_eq!(
        Collect::named(&events, "bmw_scan_finished")[0]["withFaults"],
        3
    );
}

#[test]
fn the_bmw_scan_with_clearing_leaves_only_faults_with_a_cause() {
    let (mut worker, sink) = bare_worker();
    worker.handle(Job::ScanBmw {
        device: "sim:e60".into(),
        clear: true,
        all: false,
    });
    let events = sink.take();
    let finished = &Collect::named(&events, "bmw_scan_finished")[0];
    assert_eq!(finished["present"], 8);
    // The engine keeps the fault whose cause is still there.
    assert_eq!(finished["withFaults"], 1);
    let clears = Collect::named(&events, "bmw_clear_result");
    assert_eq!(clears.len(), 4);
    assert!(clears.iter().all(|c| c["ok"] == true));
    assert!(clears.iter().any(|c| c["remaining"] == 1));
}

/// Every address instead of the known ones: the same car, nothing twice.
#[test]
fn the_bmw_scan_of_every_address_finds_the_same_units() {
    let (mut worker, sink) = bare_worker();
    worker.handle(Job::ScanBmw {
        device: "sim:e46".into(),
        clear: false,
        all: true,
    });
    let events = sink.take();
    let finished = &Collect::named(&events, "bmw_scan_finished")[0];
    assert_eq!(finished["present"], 9, "{events:?}");
    let started = &Collect::named(&events, "bmw_scan_started")[0];
    assert!(started["total"].as_u64().unwrap() > 500, "{started}");
}

/// "stn:" is the OBDLink on a serial port: one that is not there says so,
/// and no cable is looked for under that name.
#[test]
fn the_bmw_page_takes_an_obdlink_on_a_serial_port() {
    let (mut worker, sink) = bare_worker();
    worker.handle(Job::ScanBmw {
        device: "stn:caruspex-no-such-port".into(),
        clear: false,
        all: false,
    });
    let events = sink.take();
    let finished = &Collect::named(&events, "bmw_scan_finished")[0];
    let error = finished["error"].as_str().unwrap();
    assert!(error.contains("caruspex-no-such-port"), "{error}");
    assert!(!error.contains("stn:"), "{error}");
}

#[test]
fn the_bmw_page_needs_a_serial_cable() {
    let (mut worker, sink) = bare_worker();
    worker.handle(Job::ScanBmw {
        device: TP20_DEVICE.into(),
        clear: false,
        all: false,
    });
    let events = sink.take();
    let finished = &Collect::named(&events, "bmw_scan_finished")[0];
    assert_eq!(finished["present"], 0);
    assert!(finished["error"].as_str().unwrap().contains("K+DCAN"));
    worker.handle(Job::ClearBmwUnit {
        device: "j2534:x.dll".into(),
        address: 0x12,
        protocol: "ds2".into(),
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "bmw_clear_result")[0]["ok"], false);
}

/// The cable went to another car of the same make after the scan: the same
/// address and protocol, but another unit answers there.
#[test]
fn a_bmw_unit_of_another_car_is_not_cleared() {
    let (mut worker, sink) = bare_worker();
    let scan = Job::ScanBmw {
        device: "sim:e46".into(),
        clear: false,
        all: false,
    };
    worker.handle(scan);
    for (_, address, identification) in &mut worker.bmw_found.1 {
        if *address == 0xA4 {
            identification.push('X');
        }
    }
    sink.take();
    worker.handle(Job::ClearBmwUnit {
        device: "sim:e46".into(),
        address: 0xA4,
        protocol: "ds2".into(),
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "bmw_clear_result")[0]["ok"], false);
    assert_eq!(worker.bmw_sims[0].1.clear_count(0xA4), 0);
}

#[test]
fn a_bmw_unit_is_only_cleared_when_the_last_scan_found_it() {
    let (mut worker, sink) = bare_worker();
    let clear = |worker: &mut Worker, device: &str, address: i32, protocol: &str| {
        worker.handle(Job::ClearBmwUnit {
            device: device.into(),
            address,
            protocol: protocol.into(),
        });
        let events = sink.take();
        // A refusal opens no cable: no line of the traffic, no unit read again.
        let result = Collect::named(&events, "bmw_clear_result")[0].clone();
        if result["ok"] == false {
            assert_eq!(events.len(), 1, "{events:?}");
        }
        result["ok"] == true
    };
    let scan = |worker: &mut Worker, device: &str| {
        worker.handle(Job::ScanBmw {
            device: device.into(),
            clear: false,
            all: false,
        });
        sink.take();
    };
    // The airbag of the E46 is there, but nobody has looked yet.
    assert!(!clear(&mut worker, "sim:e46", 0xA4, "ds2"));
    scan(&mut worker, "sim:e46");
    // Another protocol, no unit, no address, no protocol, another cable.
    assert!(!clear(&mut worker, "sim:e46", 0xA4, "kwp2000"));
    assert!(!clear(&mut worker, "sim:e46", 0xA5, "ds2"));
    assert!(!clear(&mut worker, "sim:e46", 0xA4 + 0x100, "ds2"));
    assert!(!clear(&mut worker, "sim:e46", 0xA4, "uds"));
    assert!(!clear(&mut worker, "sim:e60", 0xA4, "ds2"));
    assert!(clear(&mut worker, "sim:e46", 0xA4, "ds2"));
    // A new scan forgets the units of the one before.
    scan(&mut worker, "sim:e60");
    assert!(!clear(&mut worker, "sim:e46", 0xA4, "ds2"));
    scan(&mut worker, TP20_DEVICE);
    assert!(!clear(&mut worker, "sim:e46", 0xA4, "ds2"));
}

// --- Threads: closing and ending while something runs -----------------------------

/// The demo car behind an adapter that can fall silent, like a Bluetooth
/// adapter out of range or a cable pulled: writes vanish and every read
/// waits its whole time for nothing.
struct Muted {
    inner: DemoTransport,
    mute: Arc<AtomicBool>,
}

impl Transport for Muted {
    fn write(&mut self, data: &[u8]) -> bool {
        if self.mute.load(Ordering::SeqCst) {
            return true;
        }
        self.inner.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if self.mute.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(timeout_ms));
            return Vec::new();
        }
        self.inner.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.inner.flush_input();
    }
    fn name(&self) -> String {
        "muted".into()
    }
}

/// Waits up to `limit` until the sink has `count` events named `name`.
pub(crate) fn wait_for(sink: &Collect, name: &str, count: usize, limit: Duration) -> bool {
    let until = Instant::now() + limit;
    while Instant::now() < until {
        let seen = sink
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|(e, _)| e == name)
            .count();
        if seen >= count {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

fn spawned_demo(transport: Box<dyn Transport>) -> (WorkerHandle, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let handle = spawn(sink.clone(), AppSettings::default(), None);
    handle.send(Job::OpenTransport {
        transport,
        protocol_order: "6".into(),
    });
    assert!(wait_for(&sink, "connected", 1, Duration::from_secs(10)));
    (handle, sink)
}

#[test]
fn disconnect_on_a_silent_adapter_does_not_wait_for_the_live_round() {
    let mute = Arc::new(AtomicBool::new(false));
    let (handle, sink) = spawned_demo(Box::new(Muted {
        inner: DemoTransport::new(DemoOptions {
            latency_scale: 0.0,
            ..DemoOptions::default()
        }),
        mute: mute.clone(),
    }));
    handle.send(Job::StartLive(vec![0x0C, 0x0D, 0x05, 0x11, 0x04, 0x0F]));
    assert!(wait_for(&sink, "live_values", 3, Duration::from_secs(10)));
    // The adapter falls silent: the live request in flight waits for its
    // four seconds, and the next ones would wait as long.
    mute.store(true, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(300));
    let started = Instant::now();
    handle.close();
    assert!(wait_for(&sink, "closed", 1, Duration::from_secs(20)));
    let took = started.elapsed();
    // What is left is the adapter's ATPC (at most 2 s; whether the adapter
    // is gone or only had not answered yet is not known when the request
    // was cut short). Before, the close waited for the request in flight
    // (4 s), the six single requests the round fell back to (4 s each) and
    // then the ATPC: about 30 s.
    assert!(took < Duration::from_millis(2600), "took {took:?}");

    // The flags are down again: the next connection works as usual.
    sink.take();
    handle.send(Job::OpenTransport {
        transport: quick_demo(),
        protocol_order: "6".into(),
    });
    assert!(wait_for(&sink, "connected", 1, Duration::from_secs(10)));
    handle.send(Job::StartLive(vec![0x0C, 0x0D]));
    assert!(wait_for(&sink, "live_values", 4, Duration::from_secs(10)));
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn ending_the_program_during_a_health_check_frees_the_worker() {
    let (handle, sink) = spawned_demo(quick_demo());
    handle.send(Job::HealthCheck(60));
    assert!(wait_for(&sink, "live_values", 3, Duration::from_secs(10)));
    let started = Instant::now();
    assert!(handle.shutdown(Duration::from_secs(5)), "the worker ended");
    let took = started.elapsed();
    assert!(took < Duration::from_millis(1500), "took {took:?}");
    // A second caller does not wait again.
    assert!(!handle.shutdown(Duration::from_millis(10)));
}

#[test]
fn commands_from_many_threads_at_once_cannot_hang_the_worker() {
    let (handle, sink) = spawned_demo(quick_demo());
    let threads: Vec<_> = (0..4)
        .map(|n| {
            let handle = handle.clone();
            std::thread::spawn(move || {
                for i in 0..40 {
                    match (i + n) % 8 {
                        0 => handle.send(Job::StartLive(vec![0x0C, 0x0D, 0x05])),
                        1 => handle.send(Job::StopLive),
                        2 => handle.send(Job::ReadFaults),
                        3 => handle.close(),
                        4 => handle.cancel_scan(),
                        5 => handle.send(Job::OpenTransport {
                            transport: quick_demo(),
                            protocol_order: "6".into(),
                        }),
                        6 => handle.send(Job::SendRaw("ATI".into())),
                        _ => handle.send(Job::StartVoltagePoll(20)),
                    }
                    if i % 5 == 0 {
                        std::thread::sleep(Duration::from_millis(2));
                    }
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    // Everything queued gets through and the worker still answers.
    handle.close();
    assert!(wait_for(&sink, "closed", 21, Duration::from_secs(60)));
    assert!(handle.shutdown(Duration::from_secs(10)));
}

/// The demo car as an older one that has no VIN to give, and how often it
/// was asked for it.
struct WithoutVin {
    inner: DemoTransport,
    asked: Arc<std::sync::atomic::AtomicUsize>,
}

impl Transport for WithoutVin {
    fn write(&mut self, data: &[u8]) -> bool {
        if data.starts_with(b"0902") {
            self.asked.fetch_add(1, Ordering::SeqCst);
            // A vehicle information no car has: "NO DATA".
            return self.inner.write(b"09FE\r");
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
        "without VIN".into()
    }
}

/// Asking takes seconds on such a car, so the codes do not ask every time.
#[test]
fn a_car_without_vin_is_asked_once_per_connection() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    let asked = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let connect = |worker: &mut Worker| {
        worker.handle(Job::OpenTransport {
            transport: Box::new(WithoutVin {
                inner: DemoTransport::new(DemoOptions {
                    latency_scale: 0.0,
                    ..DemoOptions::default()
                }),
                asked: asked.clone(),
            }),
            protocol_order: "6".into(),
        });
    };
    connect(&mut worker);
    worker.handle(Job::ReadFaults);
    worker.handle(Job::ReadFaults);
    let read = Collect::named(&sink.take(), "faults");
    assert!(read.len() >= 2);
    assert!(!read[0]["rows"].as_array().unwrap().is_empty());
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    // The next car may have one.
    connect(&mut worker);
    worker.handle(Job::ReadFaults);
    assert_eq!(asked.load(Ordering::SeqCst), 2);
    // Whoever opens the page of the car wants to see it, so that one asks.
    worker.handle(Job::ReadDetails);
    assert_eq!(asked.load(Ordering::SeqCst), 3);
}

// --- The way to the adapter goes away ---------------------------------------------

/// The demo car on a cable that can be pulled: the transport says so, every
/// write fails and every read waits for nothing.
struct Pulled {
    inner: DemoTransport,
    gone: Arc<AtomicBool>,
}

impl Transport for Pulled {
    fn write(&mut self, data: &[u8]) -> bool {
        !self.gone.load(Ordering::SeqCst) && self.inner.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if self.gone.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(timeout_ms));
            return Vec::new();
        }
        self.inner.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.inner.flush_input();
    }
    fn name(&self) -> String {
        "pulled".into()
    }
    fn lost(&mut self) -> bool {
        self.gone.load(Ordering::SeqCst)
    }
}

fn pulled_demo() -> (Pulled, Arc<AtomicBool>) {
    let gone = Arc::new(AtomicBool::new(false));
    let cable = Pulled {
        inner: DemoTransport::new(DemoOptions {
            latency_scale: 0.0,
            ..DemoOptions::default()
        }),
        gone: gone.clone(),
    };
    (cable, gone)
}

fn lost_reason(sink: &Collect) -> String {
    let events = sink.0.lock().unwrap();
    let closed = Collect::named(&events, "closed");
    assert_eq!(closed.len(), 1, "{closed:?}");
    closed[0]["lost"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_pulled_cable_is_noticed_while_nothing_runs() {
    let (cable, gone) = pulled_demo();
    let (handle, sink) = spawned_demo(Box::new(cable));
    assert!(wait_for(
        &sink,
        "supported_pids",
        1,
        Duration::from_secs(10)
    ));
    gone.store(true, Ordering::SeqCst);
    let started = Instant::now();
    assert!(wait_for(&sink, "closed", 1, Duration::from_secs(10)));
    let took = started.elapsed();
    assert!(took < Duration::from_millis(3500), "took {took:?}");
    assert!(!lost_reason(&sink).is_empty());
    // It is reported once, and the next connection works as usual.
    std::thread::sleep(Duration::from_millis(300));
    lost_reason(&sink);
    sink.take();
    handle.send(Job::OpenTransport {
        transport: quick_demo(),
        protocol_order: "6".into(),
    });
    assert!(wait_for(&sink, "connected", 1, Duration::from_secs(10)));
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn a_pulled_cable_is_noticed_at_once_while_values_are_read() {
    let (cable, gone) = pulled_demo();
    let (handle, sink) = spawned_demo(Box::new(cable));
    handle.send(Job::StartLive(vec![0x0C, 0x0D, 0x05, 0x11, 0x04, 0x0F]));
    assert!(wait_for(&sink, "live_values", 3, Duration::from_secs(10)));
    gone.store(true, Ordering::SeqCst);
    let started = Instant::now();
    assert!(wait_for(&sink, "closed", 1, Duration::from_secs(10)));
    let took = started.elapsed();
    // Before: never. The live loop went on with a timeout per round.
    assert!(took < Duration::from_millis(1000), "took {took:?}");
    assert!(!lost_reason(&sink).is_empty());
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn an_adapter_that_fell_silent_is_noticed() {
    let mute = Arc::new(AtomicBool::new(false));
    let sink = Arc::new(Collect::default());
    let settings = AppSettings {
        timeout_percent: 10,
        ..AppSettings::default()
    };
    let handle = spawn(sink.clone(), settings, None);
    handle.send(Job::OpenTransport {
        transport: Box::new(Muted {
            inner: DemoTransport::new(DemoOptions {
                latency_scale: 0.0,
                ..DemoOptions::default()
            }),
            mute: mute.clone(),
        }),
        protocol_order: "6".into(),
    });
    assert!(wait_for(&sink, "connected", 1, Duration::from_secs(10)));
    handle.send(Job::StartLive(vec![0x0C, 0x0D]));
    assert!(wait_for(&sink, "live_values", 2, Duration::from_secs(10)));
    mute.store(true, Ordering::SeqCst);
    assert!(wait_for(&sink, "closed", 1, Duration::from_secs(10)));
    assert!(!lost_reason(&sink).is_empty());
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn a_link_lost_while_reading_faults_is_not_an_empty_fault_memory() {
    let (cable, gone) = pulled_demo();
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::OpenTransport {
        transport: Box::new(cable),
        protocol_order: "6".into(),
    });
    sink.take();
    gone.store(true, Ordering::SeqCst);
    worker.handle(Job::ReadFaults);
    let events = sink.take();
    // Before: "faults" with no rows, shown as "no entries".
    assert!(Collect::named(&events, "faults").is_empty(), "{events:?}");
    assert_eq!(Collect::named(&events, "closed").len(), 1);
    assert!(Collect::named(&events, "failed").is_empty());
}

#[test]
fn a_link_lost_while_clearing_is_not_an_empty_fault_memory() {
    let (cable, gone) = pulled_demo();
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::OpenTransport {
        transport: Box::new(cable),
        protocol_order: "6".into(),
    });
    sink.take();
    gone.store(true, Ordering::SeqCst);
    worker.handle(Job::BruteForceClear(5));
    let events = sink.take();
    // Before: "Memory is empty" and everythingGone true.
    let finished = Collect::named(&events, "clear_finished");
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0]["everythingGone"], false);
    // Nobody could look, so there is no number of entries left either.
    assert!(finished[0]["remaining"].is_null(), "{}", finished[0]);
    assert_eq!(Collect::named(&events, "closed").len(), 1);
}

#[test]
fn a_link_lost_in_a_check_gives_no_result() {
    let (cable, gone) = pulled_demo();
    let (handle, sink) = spawned_demo(Box::new(cable));
    handle.send(Job::HealthCheck(60));
    assert!(wait_for(&sink, "live_values", 3, Duration::from_secs(10)));
    gone.store(true, Ordering::SeqCst);
    assert!(wait_for(&sink, "closed", 1, Duration::from_secs(10)));
    assert!(!lost_reason(&sink).is_empty());
    let events = sink.take();
    assert!(Collect::named(&events, "health_result").is_empty());
    assert_eq!(
        Collect::named(&events, "busy").last().unwrap()["active"],
        false
    );
    assert!(handle.shutdown(Duration::from_secs(5)));
}

/// Mutes the adapter in the middle of a job: at the first event the check
/// picks. Nothing on the way says that the adapter is gone.
struct MuteAt {
    events: Collect,
    mute: Arc<AtomicBool>,
    at: fn(&str, &Value) -> bool,
}

impl Sink for MuteAt {
    fn emit(&self, event: &str, payload: Value) {
        if (self.at)(event, &payload) {
            self.mute.store(true, Ordering::SeqCst);
        }
        self.events.emit(event, payload);
    }
}

fn muted_during(
    job: Job,
    vehicle: caruspex_demo::DemoVehicle,
    at: fn(&str, &Value) -> bool,
) -> Vec<(String, Value)> {
    let mute = Arc::new(AtomicBool::new(false));
    let sink = Arc::new(MuteAt {
        events: Collect::default(),
        mute: mute.clone(),
        at,
    });
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings {
        timeout_percent: 10,
        ..AppSettings::default()
    });
    worker.used_car_live_seconds = 1;
    if vehicle == caruspex_demo::DemoVehicle::Truck {
        worker.handle(Job::SetTruck(Some(0)));
    }
    worker.handle(Job::OpenTransport {
        transport: Box::new(Muted {
            inner: DemoTransport::new(DemoOptions {
                latency_scale: 0.0,
                vehicle,
                ..DemoOptions::default()
            }),
            mute,
        }),
        protocol_order: "6".into(),
    });
    worker.truck_session.set_waits(300, 700);
    sink.events.take();
    worker.handle(job);
    let events = sink.events.take();
    assert_eq!(Collect::named(&events, "closed").len(), 1, "{events:?}");
    let busy = Collect::named(&events, "busy");
    assert_eq!(busy.last().unwrap()["active"], false);
    events
}

/// The garage keeps every scan that was not cancelled, and compares the next
/// one with it.
#[test]
fn a_scan_whose_adapter_fell_silent_is_no_whole_one() {
    let events = muted_during(
        Job::ScanUds("".into()),
        caruspex_demo::DemoVehicle::Car,
        |event, payload| event == "uds_scan_progress" && payload["index"] == 3,
    );
    assert!(!Collect::named(&events, "uds_ecu_result").is_empty());
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["cancelled"], true, "{finished}");
    // The other addresses are not waited for one by one.
    assert_eq!(Collect::named(&events, "uds_scan_progress").len(), 4);
}

#[test]
fn a_check_whose_adapter_fell_silent_gives_no_result() {
    use caruspex_demo::DemoVehicle::{Car, Truck};
    for vehicle in [Car, Truck] {
        let events = muted_during(Job::UsedCarCheck(String::new()), vehicle, |event, p| {
            event == "used_car_progress" && p["percent"].as_i64() >= Some(42)
        });
        let results = Collect::named(&events, "used_car_result");
        assert!(results.is_empty(), "{results:?}");
        let events = muted_during(Job::HealthCheck(1), vehicle, |event, p| {
            event == "health_progress" && p["percent"].as_i64() >= Some(15)
        });
        let results = Collect::named(&events, "health_result");
        assert!(results.is_empty(), "{results:?}");
    }
}

#[test]
fn a_recording_that_ends_with_the_link_is_kept() {
    let (cable, gone) = pulled_demo();
    let (handle, sink) = spawned_demo(Box::new(cable));
    let path =
        std::env::temp_dir().join(format!("caruspex-link-lost-{}.jsonl", std::process::id()));
    handle.send(Job::StartRecording(path.to_string_lossy().into_owned()));
    handle.send(Job::StartLive(vec![0x0C]));
    assert!(wait_for(&sink, "live_values", 3, Duration::from_secs(10)));
    gone.store(true, Ordering::SeqCst);
    assert!(wait_for(&sink, "closed", 1, Duration::from_secs(10)));
    let states = Collect::named(&sink.take(), "recording_state");
    let last = states.last().unwrap();
    assert_eq!(last["active"], false);
    assert!(last["exchanges"].as_u64().unwrap() > 0);
    assert!(std::fs::metadata(&path).unwrap().len() > 0);
    std::fs::remove_file(&path).ok();
    assert!(handle.shutdown(Duration::from_secs(5)));
}

/// A car that answers the adapter only, and slowly: every protocol search
/// takes its whole time.
struct Searching;

impl Transport for Searching {
    fn write(&mut self, _data: &[u8]) -> bool {
        true
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        std::thread::sleep(Duration::from_millis(timeout_ms));
        Vec::new()
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "searching".into()
    }
}

fn cancel_after(job: Job, wait: Duration, limit: Duration) -> Vec<(String, Value)> {
    let sink = Arc::new(Collect::default());
    let handle = spawn(sink.clone(), AppSettings::default(), None);
    handle.send(job);
    std::thread::sleep(wait);
    assert!(wait_for(&sink, "busy", 1, Duration::from_secs(5)));
    let started = Instant::now();
    handle.close();
    assert!(wait_for(&sink, "closed", 1, Duration::from_secs(30)));
    let took = started.elapsed();
    assert!(took < limit, "took {took:?}");
    let events = sink.take();
    // Cancelling is no failure, and it was asked for, so it is no lost link.
    assert!(Collect::named(&events, "failed").is_empty(), "{events:?}");
    assert!(Collect::named(&events, "closed")[0]["lost"].is_null());
    assert_eq!(
        Collect::named(&events, "busy").last().unwrap()["active"],
        false
    );
    // The flags are down again: the next connection works.
    handle.send(Job::OpenTransport {
        transport: quick_demo(),
        protocol_order: "6".into(),
    });
    assert!(wait_for(&sink, "connected", 1, Duration::from_secs(10)));
    assert!(handle.shutdown(Duration::from_secs(5)));
    events
}

#[test]
fn connecting_can_be_cancelled_while_the_adapter_is_silent() {
    cancel_after(
        Job::OpenTransport {
            transport: Box::new(Searching),
            protocol_order: "54312678".into(),
        },
        Duration::from_millis(400),
        Duration::from_millis(700),
    );
}

#[test]
fn connecting_can_be_cancelled_while_nobody_answers_on_the_network() {
    // TEST-NET-1 (RFC 5737): routed nowhere, five seconds until it gives up.
    cancel_after(
        Job::OpenTcp {
            host: "192.0.2.1".into(),
            port: 35000,
            protocol_order: "6".into(),
        },
        Duration::from_millis(300),
        Duration::from_millis(700),
    );
}

#[test]
fn cancelling_the_remembered_way_does_not_start_the_search() {
    let events = cancel_after(
        Job::OpenRemembered {
            route: ConnectRoute {
                kind: "tcp".into(),
                device: "192.0.2.1:35000".into(),
                ..ConnectRoute::default()
            },
            then: Box::new(Job::OpenTransport {
                transport: quick_demo(),
                protocol_order: "6".into(),
            }),
        },
        Duration::from_millis(300),
        Duration::from_millis(700),
    );
    assert!(Collect::named(&events, "connected").is_empty());
}

/// A car that answers no request and only broadcasts frames, like a Tesla.
#[derive(Default)]
struct Broadcasting {
    reply: Vec<u8>,
    monitoring: bool,
}

impl Transport for Broadcasting {
    fn write(&mut self, data: &[u8]) -> bool {
        if std::mem::take(&mut self.monitoring) {
            self.reply.extend_from_slice(b"STOPPED\r\r>");
            return true;
        }
        let command = String::from_utf8_lossy(data).trim().to_ascii_uppercase();
        let answer = match command.as_str() {
            "" => "",
            "ATZ" => "ELM327 v1.5",
            "ATMA" => {
                self.monitoring = true;
                self.reply = b"132 10 96 38 FF\r".repeat(12);
                return true;
            }
            c if c.starts_with("AT") => "OK",
            "STI" => "?",
            _ => "NO DATA",
        };
        self.reply = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.reply)
    }
    fn flush_input(&mut self) {
        self.reply.clear();
    }
    fn name(&self) -> String {
        "broadcasting".into()
    }
}

#[test]
fn a_car_that_only_broadcasts_is_no_failed_fault_memory() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(Broadcasting::default()),
        protocol_order: "6".into(),
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected").len(), 1, "{events:?}");
    assert!(worker.elm.listen_only());
    // Neither a failure (it has no fault memory over OBD) nor "no entries".
    assert!(Collect::named(&events, "failed").is_empty(), "{events:?}");
    assert!(Collect::named(&events, "faults").is_empty());
    assert_eq!(Collect::named(&events, "supported_pids").len(), 1);
    assert!(Collect::named(&events, "closed").is_empty());
}

/// An OBD-Diag AGV4000B on an Audi A4 B8 (issue 137): it refuses ATSP and
/// searches the protocol itself, and it knows no ATCRA.
#[derive(Default)]
struct PicksItself {
    pending: Vec<u8>,
    /// The engine answers UDS at its own address.
    engine: bool,
    address: String,
    headers: bool,
}

impl Transport for PicksItself {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = String::from_utf8_lossy(data).trim().replace(' ', "");
        if let Some(address) = command.strip_prefix("ATSH") {
            self.address = address.into();
        }
        if let Some(on) = command.strip_prefix("ATH") {
            self.headers = on == "1";
        }
        let line = match command.as_str() {
            "ATZ" => "OBD-Diag AGV4000B v1.3",
            "3E00" if self.engine && self.address == "7E0" => {
                assert!(self.headers, "nobody could tell who answers");
                "7E8 02 7E 00"
            }
            "ATDP" => "ISO 15765-4, CAN (11/500)",
            "0100" => "41 00 98 3B A0 11",
            c if c.starts_with("ATCRA") => "? WRONG HEXCHAR COUNT",
            c if ["ATE", "ATL", "ATH", "ATST", "ATSH"]
                .iter()
                .any(|known| c.starts_with(known)) =>
            {
                "OK"
            }
            c if c.starts_with("AT") || c.starts_with("ST") => "? UNKNOWN COMMAND",
            _ => "NO DATA",
        };
        self.pending = format!("{line}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.pending)
    }
    fn flush_input(&mut self) {
        self.pending.clear();
    }
    fn name(&self) -> String {
        "AGV4000B".into()
    }
}

#[test]
fn a_scan_blames_the_adapter_and_not_the_car() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(PicksItself::default()),
        protocol_order: "54312678".into(),
    });
    let events = sink.take();
    // The route remembers the protocol the adapter found, not the one that
    // would have been tried first.
    let connected = &Collect::named(&events, "connected")[0];
    assert_eq!(connected["route"]["protocol"], "6", "{connected}");
    worker.handle(Job::ScanUds("VAG".into()));
    let events = sink.take();
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["present"], 0);
    let note = finished["note"].as_str().unwrap();
    assert!(note.contains("ATSH/ATCRA"), "{note}");
}

#[test]
fn a_scan_says_how_many_units_the_adapter_could_not_ask() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(PicksItself {
            engine: true,
            ..PicksItself::default()
        }),
        protocol_order: "6".into(),
    });
    sink.take();
    worker.handle(Job::ScanUds("VAG".into()));
    let events = sink.take();
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["present"], 1, "{finished}");
    assert_eq!(finished["note"], "");
    assert!(finished["notAsked"].as_u64().unwrap() > 5, "{finished}");
    let reason = finished["reason"].as_str().unwrap();
    assert!(reason.contains("ATSH/ATCRA"), "{reason}");
}

/// A car for the KKL scan of all units: the units fitted, the ones that stay
/// silent at their first wake-up (issue 133) and whether the way has a baud
/// rate to choose (K-line) or not (TP 2.0).
struct ScanCar {
    present: Vec<u8>,
    deaf_once: Vec<u8>,
    kline: bool,
    /// Every wake-up, in order.
    tries: Vec<u8>,
    /// The units asked to wake again, with the baud rate.
    retried: Vec<(u8, u32)>,
    /// Answers the wake-up, then the start of the session fails.
    broken: Option<u8>,
    /// Hands out no fault memory.
    locked: Option<u8>,
    /// The cable comes off after so many wake-ups.
    cable_off: Option<usize>,
    /// Somebody presses stop during the n-th reading or clearing of a
    /// fault memory.
    stop_at: Option<(usize, Arc<AtomicBool>)>,
    memory_requests: usize,
    clears: usize,
    /// What each reading of the fault memory brings; nothing stored after.
    faults: std::collections::VecDeque<Result<Vec<caruspex_protocols::Kwp1281Fault>, String>>,
}

impl ScanCar {
    fn new(present: &[u8], deaf_once: &[u8], kline: bool) -> Self {
        Self {
            present: present.to_vec(),
            deaf_once: deaf_once.to_vec(),
            kline,
            tries: Vec::new(),
            retried: Vec::new(),
            broken: None,
            locked: None,
            cable_off: None,
            stop_at: None,
            memory_requests: 0,
            clears: 0,
            faults: Default::default(),
        }
    }

    fn count_memory_request(&mut self) {
        self.memory_requests += 1;
        if let Some((at, cancel)) = &self.stop_at
            && *at == self.memory_requests
        {
            cancel.store(true, Ordering::SeqCst);
        }
    }
}

impl caruspex_protocols::VagDiagnosis for ScanCar {
    fn lost(&mut self) -> bool {
        self.cable_off.is_some_and(|n| self.tries.len() >= n)
    }
    fn connect(&mut self, ecu: caruspex_protocols::Ecu) -> Result<(), String> {
        let address = ecu.address();
        self.tries.push(address);
        let first = self.tries.iter().filter(|&&a| a == address).count() == 1;
        if self.present.contains(&address) && !(first && self.deaf_once.contains(&address)) {
            Ok(())
        } else {
            Err("does not answer".into())
        }
    }
    fn disconnect(&mut self) {}
    fn connected(&self) -> bool {
        false
    }
    fn protocol(&self) -> caruspex_protocols::KLineProtocol {
        caruspex_protocols::KLineProtocol::Kwp1281
    }
    fn protocol_name(&self) -> &'static str {
        "KWP1281"
    }
    fn heard(&self) -> bool {
        let last = self.tries.last();
        last.is_some_and(|a| self.present.contains(a) || self.broken == Some(*a))
    }
    fn identification(&self) -> Vec<String> {
        vec!["8N0 000 000".into()]
    }
    fn read_faults(&mut self) -> Result<Vec<caruspex_protocols::Kwp1281Fault>, String> {
        if self.locked.is_some() && self.locked == self.tries.last().copied() {
            return Err("no fault memory".into());
        }
        self.count_memory_request();
        self.faults.pop_front().unwrap_or(Ok(Vec::new()))
    }
    fn clear_faults(&mut self) -> Result<(), String> {
        self.count_memory_request();
        self.clears += 1;
        Ok(())
    }
    fn read_group(&mut self, _: u8) -> Result<Vec<caruspex_protocols::MeasuringValue>, String> {
        Err("no".into())
    }
    fn basic_setting(&mut self, _: u8) -> Result<Vec<caruspex_protocols::MeasuringValue>, String> {
        Err("no".into())
    }
    fn keep_alive(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn read_adaptation(&mut self, _: u8) -> Result<i32, String> {
        Err("no".into())
    }
    fn actuator_test(&mut self) -> Result<String, String> {
        Err("no".into())
    }
    fn try_first_at(&mut self, ecu: caruspex_protocols::Ecu, baud: u32) -> bool {
        if self.kline {
            self.retried.push((ecu.address(), baud));
        }
        self.kline
    }
}

/// How many units answered, and how many of them with entries.
fn scanned(worker: &mut Worker, car: &mut ScanCar) -> (i32, i32) {
    let (present, with_faults, silence) = worker.scan_vag_units(car, 0);
    let nobody = present == 0 && !car.tries.is_empty();
    assert_eq!(silence, if nobody { "does not answer" } else { "" });
    (present, with_faults)
}

/// Issue 356: the cable cannot be opened. The page and the report learn why
/// from the end of the scan, not only the log.
#[test]
fn a_kkl_scan_without_a_cable_says_why() {
    let (mut worker, sink) = bare_worker();
    worker.handle(Job::ScanAllEcus {
        device: "no-such-port".into(),
        clear_attempts: 0,
    });
    let events = sink.take();
    let finished = &Collect::named(&events, "scan_finished")[0];
    assert_eq!(finished["present"], 0);
    assert_eq!(finished["cancelled"], false);
    let error = finished["error"].as_str().unwrap();
    assert!(!error.is_empty());
    assert_eq!(Collect::named(&events, "kkl_message")[0]["message"], error);
}

/// The addresses of the `scan_ecu_result` rows that answered, in order.
fn answered_rows(events: &[(String, Value)]) -> Vec<i64> {
    Collect::named(events, "scan_ecu_result")
        .iter()
        .filter(|r| r["row"]["present"] == true)
        .map(|r| r["row"]["address"].as_i64().unwrap())
        .collect()
}

/// Issues 133 and 69: engine, ABS and Climatronic silent at the first
/// wake-up, found in a second round after the others. Their rows come again
/// to replace the "does not respond" ones, and the progress counts on past
/// the list.
#[test]
fn the_kkl_scan_asks_silent_units_again_at_the_end() {
    let (mut worker, sink) = bare_worker();
    let total = caruspex_protocols::kwp1281::known_ecus().len();
    let mut car = ScanCar::new(&[0x01, 0x03, 0x08, 0x15], &[0x01, 0x03, 0x08], true);
    assert_eq!(scanned(&mut worker, &mut car), (4, 0));
    assert_eq!(car.retried, [(0x01, 10400), (0x03, 10400), (0x08, 4800)]);
    assert_eq!(car.tries.len(), total + 3);
    assert_eq!(car.tries[total..], [0x01, 0x03, 0x08]);

    let events = sink.take();
    assert_eq!(answered_rows(&events), vec![0x15, 0x01, 0x03, 0x08]);
    // One row per wake-up, the last three for units already listed.
    assert_eq!(Collect::named(&events, "scan_ecu_result").len(), total + 3);
    let progress = Collect::named(&events, "scan_progress");
    assert_eq!(progress.len(), total + 3);
    let last = &progress[total + 2];
    assert_eq!(last["index"], total + 3);
    assert_eq!(last["total"], total + 3);
    assert_eq!(last["again"], true);
    assert_eq!(progress[0]["again"], false);
    assert_eq!(progress[0]["total"], total);
}

/// A unit that is not fitted costs one wake-up: the other units get no
/// second try, these three only when the car answered at all, and a cancel
/// stops before the second round.
#[test]
fn the_kkl_scan_retries_nothing_when_nothing_answered() {
    let (mut worker, sink) = bare_worker();
    let total = caruspex_protocols::kwp1281::known_ecus().len();

    let mut silent_car = ScanCar::new(&[], &[], true);
    assert_eq!(scanned(&mut worker, &mut silent_car), (0, 0));
    assert!(silent_car.retried.is_empty());
    assert_eq!(silent_car.tries.len(), total);

    // None of the three there at all: one more try each, the seven other
    // absent units none.
    let mut no_engine = ScanCar::new(&[0x15], &[], true);
    assert_eq!(scanned(&mut worker, &mut no_engine), (1, 0));
    assert_eq!(no_engine.retried.len(), 3);
    assert_eq!(no_engine.tries.len(), total + 3);
    sink.take();

    let mut cancelled = ScanCar::new(&[0x01, 0x03, 0x15], &[0x01, 0x03], true);
    worker.cancel.store(true, Ordering::SeqCst);
    assert_eq!(scanned(&mut worker, &mut cancelled), (0, 0));
    assert!(cancelled.tries.is_empty());
    assert!(cancelled.retried.is_empty());
}

/// What a row says: no entries only when the fault memory was read, and
/// "probably not fitted" only for a unit that stayed silent and is not in
/// every car anyway (issue 133).
#[test]
fn the_kkl_scan_does_not_call_a_unit_fine_or_missing_without_knowing() {
    let (mut worker, sink) = bare_worker();
    let mut car = ScanCar::new(&[0x15, 0x17], &[], true);
    car.locked = Some(0x15);
    car.broken = Some(0x46);
    assert_eq!(scanned(&mut worker, &mut car), (2, 0));
    let events = sink.take();
    let rows = Collect::named(&events, "scan_ecu_result");
    let row = |address: i64| {
        let found = rows.iter().rev().find(|r| r["row"]["address"] == address);
        found.expect("a row")["row"].clone()
    };
    assert_eq!(row(0x15)["faultsRead"], false);
    assert_eq!(row(0x15)["note"], "no fault memory");
    assert_eq!(row(0x17)["faultsRead"], true);
    for there in [0x01, 0x03, 0x46] {
        assert_eq!(row(there)["present"], false);
        assert_eq!(row(there)["note"], "does not answer");
    }
    assert_ne!(row(0x56)["note"], "does not answer");
}

/// Units read on one model are asked at that model, by the VIN or by what the
/// owner picked, and in no other list.
#[test]
fn units_of_one_model_are_asked_only_there() {
    let (mut worker, _sink) = bare_worker();
    let count = |worker: &mut Worker, family: &str| worker.units_of_this_model(family).len();
    worker.apply_car_vin("5N1AT3AB0NC000001");
    assert_eq!(count(&mut worker, "NISSAN"), 5);
    assert_eq!(count(&mut worker, "VAG"), 0);
    worker.apply_car_vin("5N1AT2MT0GC000001");
    assert_eq!(count(&mut worker, "NISSAN"), 0);

    let (mut worker, _sink) = bare_worker();
    worker.pick_model(String::new(), "Nissan|Ariya|FE0".into());
    assert_eq!(count(&mut worker, "NISSAN"), 2);
}

/// The rest of the car was not asked then: the scan ends with the reason, and
/// the unit it was at is not called missing.
#[test]
fn a_kkl_scan_ends_when_the_cable_comes_off() {
    let (mut worker, sink) = bare_worker();
    let mut car = ScanCar::new(&[0x01], &[], true);
    car.cable_off = Some(4);
    let (present, with_faults, reason) =
        caruspex_i18n::with_language(caruspex_i18n::Language::German, || {
            worker.scan_vag_units(&mut car, 0)
        });
    assert_eq!((present, with_faults), (1, 0));
    assert_eq!(reason, "Die Verbindung zum Adapter ist weg.");
    assert_eq!(car.tries.len(), 4);
    let events = sink.take();
    let rows = Collect::named(&events, "scan_ecu_result");
    assert_eq!(rows.last().unwrap()["row"]["note"], reason);
}

/// Over TP 2.0 there is no baud rate to change, so a silent engine is not
/// asked the same thing again.
#[test]
fn the_kkl_scan_has_no_second_round_over_tp20() {
    let (mut worker, sink) = bare_worker();
    let total = caruspex_protocols::kwp1281::known_ecus().len();
    let mut car = ScanCar::new(&[0x01, 0x03, 0x15], &[0x01, 0x03], false);
    assert_eq!(scanned(&mut worker, &mut car), (1, 0));
    assert_eq!(car.tries.len(), total);
    let events = sink.take();
    assert_eq!(Collect::named(&events, "scan_progress").len(), total);
    assert!(
        Collect::named(&events, "scan_progress")
            .iter()
            .all(|p| p["again"] == false && p["total"] == total)
    );
}

/// An adapter whose driver panics on the first answer, as a decoder bug on
/// a malformed reply would.
struct PanicsOnRead;

impl Transport for PanicsOnRead {
    fn write(&mut self, _data: &[u8]) -> bool {
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        panic!("a decoder bug on a malformed reply");
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "panics".into()
    }
}

#[test]
fn a_panic_in_a_job_ends_the_job_but_not_the_worker() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(PanicsOnRead),
        protocol_order: "6".into(),
    });
    let events = sink.take();
    // The interface must not stay busy, and it hears that the adapter is
    // closed (the crash report itself comes from the panic hook).
    assert_eq!(
        Collect::named(&events, "busy").last().unwrap()["active"],
        false,
        "{events:?}"
    );
    assert!(!Collect::named(&events, "closed").is_empty(), "{events:?}");
    // The next job still runs.
    worker.handle(Job::OpenTransport {
        transport: quick_demo(),
        protocol_order: "6".into(),
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected").len(), 1, "{events:?}");
}

#[test]
fn a_panic_with_an_open_kline_session_ends_it_for_the_pages_too() {
    let (mut worker, sink) = demo_worker();
    worker.kwp = Some(Box::new(GroupUnit(Arc::default())));
    worker.kkl_keep_alive_timer.start();
    sink.take();
    worker.guarded(|_| panic!("a decoder bug on a malformed reply"));
    let events = sink.take();
    let told = Collect::named(&events, "kkl_connected");
    assert_eq!(told.len(), 1, "{events:?}");
    assert_eq!(told[0]["connected"], false);
    assert!(!worker.kkl_connected());
    assert!(!worker.kkl_keep_alive_timer.active);
}

#[test]
fn a_panic_in_a_scan_still_ends_the_scan() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    // The connection is gone under the scan, through a driver that panics.
    worker.elm.wrap_transport(|_| Some(Box::new(PanicsOnRead)));
    worker.handle(Job::ScanUds("vag".into()));
    let events = sink.take();
    let finished = Collect::named(&events, "uds_scan_finished");
    assert_eq!(finished.len(), 1, "{events:?}");
    assert_eq!(finished[0]["cancelled"], true);
    assert_eq!(
        Collect::named(&events, "busy").last().unwrap()["active"],
        false
    );
}

/// Counts which of the two ways a measuring block is asked for.
struct GroupUnit(Arc<Mutex<Vec<(&'static str, u8)>>>);

impl caruspex_protocols::VagDiagnosis for GroupUnit {
    fn connect(&mut self, _: caruspex_protocols::Ecu) -> Result<(), String> {
        Ok(())
    }
    fn disconnect(&mut self) {}
    fn connected(&self) -> bool {
        true
    }
    fn protocol(&self) -> caruspex_protocols::KLineProtocol {
        caruspex_protocols::KLineProtocol::Kwp1281
    }
    fn protocol_name(&self) -> &'static str {
        "KWP1281"
    }
    fn identification(&self) -> Vec<String> {
        Vec::new()
    }
    fn read_faults(&mut self) -> Result<Vec<caruspex_protocols::Kwp1281Fault>, String> {
        Ok(Vec::new())
    }
    fn clear_faults(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn read_group(&mut self, group: u8) -> Result<Vec<caruspex_protocols::MeasuringValue>, String> {
        self.0.lock().unwrap().push(("read", group));
        Ok(Vec::new())
    }
    fn basic_setting(
        &mut self,
        group: u8,
    ) -> Result<Vec<caruspex_protocols::MeasuringValue>, String> {
        self.0.lock().unwrap().push(("basic", group));
        Ok(Vec::new())
    }
    fn keep_alive(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn read_adaptation(&mut self, _: u8) -> Result<i32, String> {
        Err("no".into())
    }
    fn actuator_test(&mut self) -> Result<String, String> {
        Err("no".into())
    }
}

#[test]
fn watching_a_measuring_block_never_starts_basic_settings() {
    let (mut worker, sink) = demo_worker();
    sink.take();
    let asked = Arc::new(Mutex::new(Vec::new()));
    worker.kwp = Some(Box::new(GroupUnit(asked.clone())));
    worker.handle(Job::WatchGroup(115));
    worker.basic_setting_tick();
    assert_eq!(*asked.lock().unwrap(), [("read", 115)]);
    let events = sink.take();
    assert_eq!(
        Collect::named(&events, "basic_setting_values")[0]["watch"],
        true
    );
    worker.handle(Job::StopBasicSetting);
    assert!(!worker.basic_setting_timer.active);

    worker.handle(Job::StartBasicSetting(60));
    worker.basic_setting_tick();
    assert_eq!(asked.lock().unwrap().last(), Some(&("basic", 60)));
}

/// A demo car that stays the same car over several connections, on a clock
/// the test moves. `pending` answers mode 07 in its place while it is set,
/// `vin` the VIN.
#[derive(Clone)]
pub(crate) struct KeptCar {
    car: Arc<Mutex<DemoTransport>>,
    pending: Arc<Mutex<Option<&'static str>>>,
    vin: Arc<Mutex<Option<&'static str>>>,
    reply: Vec<u8>,
}

impl KeptCar {
    pub(crate) fn new(clock: &caruspex_demo::DemoClock) -> Self {
        Self {
            car: Arc::new(Mutex::new(DemoTransport::new(DemoOptions::with_clock(
                clock,
            )))),
            pending: Arc::default(),
            vin: Arc::default(),
            reply: Vec::new(),
        }
    }

    pub(crate) fn answers_07(&self, line: Option<&'static str>) {
        *self.pending.lock().unwrap() = line;
    }

    fn answers_vin(&self, line: Option<&'static str>) {
        *self.vin.lock().unwrap() = line;
    }
}

impl Transport for KeptCar {
    fn write(&mut self, data: &[u8]) -> bool {
        let set = match data {
            b"07\r" => *self.pending.lock().unwrap(),
            d if d.starts_with(b"0902") => *self.vin.lock().unwrap(),
            _ => None,
        };
        if let Some(line) = set {
            self.reply = format!("{line}\r\r>").into_bytes();
            return true;
        }
        self.car.lock().unwrap().write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if !self.reply.is_empty() {
            return std::mem::take(&mut self.reply);
        }
        self.car.lock().unwrap().read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.car.lock().unwrap().flush_input();
    }
    fn name(&self) -> String {
        "kept car".into()
    }
}

/// Connected to such a car with an empty fault memory, the watch switched on
/// and looking on every tick, one value running, the start already noted.
fn watching(clock: &caruspex_demo::DemoClock) -> (Worker, Arc<Collect>, KeptCar) {
    let car = KeptCar::new(clock);
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings {
        watch_faults: true,
        ..AppSettings::default()
    });
    worker.handle(Job::OpenTransport {
        transport: Box::new(car.clone()),
        protocol_order: "6".into(),
    });
    worker.handle(Job::ReadDetails);
    worker.handle(Job::ClearFaults);
    worker.watch.every = Duration::ZERO;
    worker.handle(Job::StartLive(vec![0x0C]));
    worker.poll_tick();
    (worker, sink, car)
}

pub(crate) fn new_codes(events: &[(String, Value)]) -> Vec<String> {
    Collect::named(events, "new_faults")
        .iter()
        .filter(|v| v["before"] != true)
        .flat_map(|v| v["rows"].as_array().cloned().unwrap_or_default())
        .map(|r| r["code"].as_str().unwrap().to_string())
        .collect()
}

/// How often mode 07 went out.
fn asked_07(sink: &Collect) -> usize {
    log_lines(&sink.take())
        .iter()
        .filter(|l| l.contains("> 07 "))
        .count()
}

#[test]
fn a_code_that_appears_while_measuring_is_reported_once() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, _car) = watching(&clock);
    assert!(new_codes(&sink.take()).is_empty());

    // The misfire is back after 180 s of running, the lean mixture after
    // 240 s: that one was still there as a permanent code, but its fault
    // coming back is news.
    clock.advance(200.0);
    worker.poll_tick();
    let events = sink.take();
    assert_eq!(new_codes(&events), ["P0300"]);
    let row = &Collect::named(&events, "new_faults")[0]["rows"][0];
    assert_eq!(row["stored"], false);
    assert!(!row["text"].as_str().unwrap().is_empty());
    assert_eq!(Collect::named(&events, "status").len(), 1);
    assert!(Collect::named(&events, "busy").is_empty());
    clock.advance(60.0);
    worker.poll_tick();
    assert_eq!(new_codes(&sink.take()), ["P0171"]);
    worker.poll_tick();
    // Read by hand in between, it is still the same fault.
    worker.handle(Job::ReadFaults);
    worker.poll_tick();
    assert!(new_codes(&sink.take()).is_empty(), "said once");
}

#[test]
fn a_new_code_has_the_meaning_of_the_brand() {
    use caruspex_data::dtc::lookup_dtc;
    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, car) = watching(&clock);
    // P1127 is another fault for each maker.
    worker.car_family = Some("TOYOTA".into());
    sink.take();
    car.answers_07(Some("7E80447011127"));
    worker.poll_tick();
    let events = sink.take();
    assert_eq!(new_codes(&events), ["P1127"]);
    let text = &Collect::named(&events, "new_faults")[0]["rows"][0]["text"];
    assert_eq!(*text, lookup_dtc("P1127", "TOYOTA").text);
    assert_ne!(*text, lookup_dtc("P1127", "").text);
}

#[test]
fn a_car_without_obd_is_not_asked_for_new_codes() {
    /// BMW ENET without OBD: the adapter side answers, no unit does.
    struct NoObd(Vec<u8>);
    impl Transport for NoObd {
        fn write(&mut self, data: &[u8]) -> bool {
            let answer = match String::from_utf8_lossy(data).trim() {
                "ATZ" | "ATI" => "ELM327 v1.5",
                "ATDPN" => "6",
                l if l.starts_with("AT") => "OK",
                _ => "NO DATA",
            };
            self.0 = format!("{answer}\r\r>").into_bytes();
            true
        }
        fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
            std::mem::take(&mut self.0)
        }
        fn flush_input(&mut self) {}
        fn name(&self) -> String {
            "no obd".into()
        }
        fn reaches_units_without_obd(&self) -> bool {
            true
        }
    }
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings {
        watch_faults: true,
        ..AppSettings::default()
    });
    worker.handle(Job::OpenTransport {
        transport: Box::new(NoObd(Vec::new())),
        protocol_order: "6".into(),
    });
    assert!(worker.elm.without_obd());
    worker.watch.every = Duration::ZERO;
    worker.watch.allowed = true;
    sink.take();
    assert!(!worker.look_for_new_faults());
    assert_eq!(asked_07(&sink), 0);
}

#[test]
fn a_code_a_check_has_shown_is_not_news() {
    for job in [Job::HealthCheck(0), Job::UsedCarCheck(String::new())] {
        let clock = caruspex_demo::DemoClock::new(20.0);
        let (mut worker, sink, _car) = watching(&clock);
        worker.used_car_live_seconds = 0;
        clock.advance(200.0);
        worker.handle(job);
        let events = sink.take();
        let shown = Collect::named(&events, "faults")[0].to_string();
        assert!(shown.contains("P0300"), "{shown}");
        worker.handle(Job::StartLive(vec![0x0C]));
        worker.poll_tick();
        let events = sink.take();
        assert!(new_codes(&events).is_empty(), "{events:?}");
    }
}

#[test]
fn a_code_that_comes_back_after_one_unit_was_cleared_is_news() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, car) = watching(&clock);
    car.answers_07(Some("7E80447010300"));
    worker.poll_tick();
    assert_eq!(new_codes(&sink.take()), ["P0300"]);
    worker.found_units = vec![(0x7E0, 0x7E8, false)];
    worker.handle(Job::ClearUdsEcu {
        request: 0x7E0,
        response: 0x7E8,
        extended29: false,
        bus: String::new(),
        name: "Engine".into(),
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "uds_clear_result")[0]["ok"], true);
    // Another unit still has a code: that is none of the news.
    car.answers_07(Some("7E90447010700"));
    worker.handle(Job::StartLive(vec![0x0C]));
    worker.poll_tick();
    assert!(new_codes(&sink.take()).is_empty());
    car.answers_07(Some("7E80647020300 0700"));
    worker.poll_tick();
    assert_eq!(new_codes(&sink.take()), ["P0300"]);
}

#[test]
fn a_pending_code_that_is_confirmed_later_is_no_second_one() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, car) = watching(&clock);
    sink.take();
    car.answers_07(Some("7E80447010300"));
    worker.poll_tick();
    assert_eq!(new_codes(&sink.take()), ["P0300"]);
    // Confirmed: it moved from the pending codes to the stored ones, and
    // later it is in both.
    car.answers_07(Some("7E8024700"));
    worker.poll_tick();
    car.answers_07(Some("7E80447010300"));
    worker.poll_tick();
    assert!(new_codes(&sink.take()).is_empty());
}

#[test]
fn codes_from_before_the_start_are_no_news() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let car = KeptCar::new(&clock);
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings {
        watch_faults: true,
        ..AppSettings::default()
    });
    // The first reading misses the pending codes.
    car.answers_07(Some("NO DATA"));
    worker.handle(Job::OpenTransport {
        transport: Box::new(car.clone()),
        protocol_order: "6".into(),
    });
    worker.handle(Job::StartLive(vec![0x0C]));
    car.answers_07(Some("7E80447010420"));
    sink.take();
    worker.poll_tick();
    let events = sink.take();
    assert!(new_codes(&events).is_empty(), "{events:?}");
    // The list still gets what it did not show yet, marked as such.
    for event in Collect::named(&events, "new_faults") {
        assert_eq!(event["before"], true);
    }
}

#[test]
fn an_answer_that_could_not_be_read_is_not_no_faults() {
    // Silence, a refusal, and four codes of which one frame arrived.
    for (line, seen) in [
        ("NO DATA", vec![]),
        ("7E8037F0722", vec![]),
        ("7E8100A470401710300", vec!["P0171", "P0300"]),
    ] {
        let clock = caruspex_demo::DemoClock::new(20.0);
        let (mut worker, sink, car) = watching(&clock);
        assert!(Collect::named(&sink.take(), "fault_watch").is_empty());
        car.answers_07(Some(line));
        worker.poll_tick();
        worker.poll_tick();
        let events = sink.take();
        let told = Collect::named(&events, "fault_watch");
        assert_eq!(told.len(), 1, "{line}: said once: {events:?}");
        assert_eq!(told[0]["read"], false, "{line}");
        // What stands in front of the gap is right and counts.
        assert_eq!(new_codes(&events), seen, "{line}");

        // Readable again: nothing is reported a second time.
        car.answers_07(None);
        worker.poll_tick();
        let events = sink.take();
        assert_eq!(Collect::named(&events, "fault_watch")[0]["read"], true);
        assert!(new_codes(&events).is_empty(), "{line}");
    }
}

#[test]
fn half_an_answer_is_no_start() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, car) = watching(&clock);
    // Off and on again: the start is noted anew.
    for watch_faults in [false, true] {
        worker.apply_settings(AppSettings {
            watch_faults,
            ..AppSettings::default()
        });
    }
    car.answers_07(Some("7E8100A470401710300"));
    worker.poll_tick();
    car.answers_07(Some("7E806470201710300"));
    sink.take();
    worker.poll_tick();
    assert!(new_codes(&sink.take()).is_empty(), "they were there before");
}

#[test]
fn the_watch_goes_on_after_a_break_without_old_codes() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, car) = watching(&clock);
    clock.advance(200.0);
    worker.poll_tick();
    assert_eq!(new_codes(&sink.take()), ["P0300"]);

    // The link breaks, the lean mixture comes back during the gap, and the
    // connection is back the way reconnect_tick does it.
    worker.end_connection();
    clock.advance(60.0);
    worker.coming_back = true;
    worker.carry_out(Job::OpenTransport {
        transport: Box::new(car),
        protocol_order: "6".into(),
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected")[0]["again"], true);
    assert_eq!(new_codes(&events), ["P0171"], "{events:?}");
    // The page starts its values again.
    worker.handle(Job::StartLive(vec![0x0C]));
    worker.poll_tick();
    worker.handle(Job::ReadFaults);
    worker.poll_tick();
    assert!(new_codes(&sink.take()).is_empty());
}

#[test]
fn without_the_same_vin_after_a_break_the_watch_starts_anew() {
    for other_vin in [true, false] {
        let clock = caruspex_demo::DemoClock::new(20.0);
        let (mut worker, sink, car) = watching(&clock);
        assert_eq!(worker.watch.vin, DemoTransport::vin());
        // Before the break the adapter sat in a car with another VIN, or the
        // car does not tell its VIN any more.
        if other_vin {
            worker.watch.vin = "WVWZZZ1KZ6W000001".into();
        } else {
            car.answers_vin(Some("NO DATA"));
        }
        worker.end_connection();
        clock.advance(200.0);
        sink.take();
        worker.coming_back = true;
        worker.carry_out(Job::OpenTransport {
            transport: Box::new(car),
            protocol_order: "6".into(),
        });
        worker.handle(Job::ReadDetails);
        worker.handle(Job::StartLive(vec![0x0C]));
        worker.poll_tick();
        assert!(
            new_codes(&sink.take()).is_empty(),
            "its codes were there before"
        );
        // From here on it is watched like any other.
        clock.advance(60.0);
        worker.poll_tick();
        assert_eq!(new_codes(&sink.take()), ["P0171"]);
    }
}

#[test]
fn the_watch_also_runs_beside_manufacturer_values_alone() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, _car) = watching(&clock);
    // The EV page: an empty list, then its own values.
    let key = built_in_packs()[0].key;
    worker.handle(Job::StopLive);
    worker.handle(Job::StartLive(Vec::new()));
    assert!(!worker.poll_timer.active);
    worker.handle(Job::StartCustomPoll(vec![key]));
    assert!(worker.poll_timer.active);
    clock.advance(200.0);
    worker.poll_tick();
    assert_eq!(new_codes(&sink.take()), ["P0300"]);
}

#[test]
fn a_silent_k_line_unit_has_no_codes_as_long_as_the_car_answers() {
    let (mut worker, sink) = {
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings {
            watch_faults: true,
            ..AppSettings::default()
        });
        (worker, sink)
    };
    // An ELM327 on ISO 9141-2: mode 07 stays without an answer, 0101 says
    // that there are no codes.
    struct KLine(Vec<u8>, Arc<AtomicBool>);
    impl Transport for KLine {
        fn write(&mut self, data: &[u8]) -> bool {
            let line = String::from_utf8_lossy(data);
            let answer = match line.trim() {
                "ATZ" | "ATI" => "ELM327 v1.4b",
                "ATDPN" => "3",
                l if l.starts_with("0100") && !self.1.load(Ordering::SeqCst) => "4100BE3EB811",
                l if l.starts_with("0101") && !self.1.load(Ordering::SeqCst) => "410100076500",
                l if l.starts_with("010C") => "410C0FA0",
                l if l.starts_with("AT") => "OK",
                _ => "NO DATA",
            };
            self.0 = format!("{answer}\r\r>").into_bytes();
            true
        }
        fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
            std::mem::take(&mut self.0)
        }
        fn flush_input(&mut self) {}
        fn name(&self) -> String {
            "k-line".into()
        }
    }
    let silent = Arc::new(AtomicBool::new(false));
    worker.handle(Job::OpenTransport {
        transport: Box::new(KLine(Vec::new(), silent.clone())),
        protocol_order: "3".into(),
    });
    assert!(worker.obd_ready && !worker.elm.is_can());
    // A scan of the units is not possible here, and that is no failure. The
    // cable is only named where it helps (issue 485).
    let mut scan = |family: Option<&str>, picked: &str| {
        worker.car_family = family.map(String::from);
        sink.take();
        worker.handle(Job::ScanUds(picked.into()));
        let end = Collect::named(&sink.take(), "uds_scan_finished")[0].clone();
        assert_eq!(
            (&end["impossible"], &end["present"]),
            (&json!(true), &json!(0))
        );
        end["note"].as_str().unwrap().to_string()
    };
    let renault = scan(Some("RENAULT"), "VAG");
    assert!(renault.contains("ABS"), "{renault}");
    assert!(!renault.contains("KKL") && !renault.contains("DCAN") && !renault.contains("VW"));
    assert_eq!(scan(None, ""), renault);
    assert!(scan(Some("VAG"), "").contains("KKL"));
    assert!(scan(Some("BMW"), "BMW*").contains("K+DCAN"));
    worker.car_family = None;
    worker.watch.every = Duration::ZERO;
    worker.handle(Job::StartLive(vec![0x0C]));
    sink.take();
    worker.poll_tick();
    assert!(Collect::named(&sink.take(), "fault_watch").is_empty());
    // Nothing answers any more: that is not an empty fault memory.
    silent.store(true, Ordering::SeqCst);
    worker.poll_tick();
    assert_eq!(
        Collect::named(&sink.take(), "fault_watch")[0]["read"],
        false
    );
}

#[test]
fn the_look_for_new_codes_comes_every_30_seconds_and_only_when_wanted() {
    // Off until somebody switches it on.
    let (mut worker, sink) = demo_worker();
    worker.handle(Job::StartLive(vec![0x0C]));
    sink.take();
    worker.poll_tick();
    assert_eq!(asked_07(&sink), 0);

    let clock = caruspex_demo::DemoClock::new(20.0);
    let (mut worker, sink, _car) = watching(&clock);
    worker.watch.every = LOOK_EVERY;
    assert_eq!(LOOK_EVERY, Duration::from_secs(30));
    sink.take();
    // It asked a moment ago: every tick reads values.
    for _ in 0..5 {
        worker.poll_tick();
    }
    assert_eq!(asked_07(&sink), 0);
    worker.watch.every = Duration::ZERO;
    worker.poll_tick();
    assert_eq!(asked_07(&sink), 1);

    // While the acceleration is timed nothing gets in between.
    worker.handle(Job::StartTiming(vec![0x0D]));
    worker.poll_tick();
    assert_eq!(asked_07(&sink), 0);

    // Without a measurement and without a car no timer is set for it.
    worker.handle(Job::StopLive);
    assert!(!worker.poll_timer.active);
}

/// The bit rates a board was opened at, with whether it only listened.
type OpenedAt = Vec<(u32, bool)>;

/// A GVRET board on the Wi-Fi, on the bus of a truck that runs at `bus`
/// kbit/s or is silent (0). Returns the interface for `Job::OpenCan` and
/// every bit rate the board was opened at, with whether it only listened.
fn board_on_a_truck(bus: u32) -> (String, Arc<Mutex<OpenedAt>>) {
    use std::io::Write;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let spec = format!("net:{}", listener.local_addr().unwrap());
    let opened = Arc::new(Mutex::new(Vec::new()));
    let log = opened.clone();
    std::thread::spawn(move || {
        // Both buses off, until somebody sets them up.
        let mut set = [0x8000_0000u32 | 250_000, 0x8000_0000 | 250_000];
        while let Ok((mut socket, _)) = listener.accept() {
            let mut input = Vec::new();
            let mut chunk = [0u8; 256];
            loop {
                // A read limit of the socket itself can lose a command on
                // Windows.
                match caruspex_link::socket_read::read_within(&mut socket, &mut chunk, 10) {
                    Ok(0) => break,
                    Ok(n) => input.extend_from_slice(&chunk[..n]),
                    // Nothing there yet. Any other error ends this
                    // connection, or the next one would wait for ever.
                    Err(e) => match e.kind() {
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => {}
                        _ => break,
                    },
                }
                let mut out = Vec::new();
                while let Some(at) = input.iter().position(|&b| b == 0xF1) {
                    let b = input.split_off(at);
                    let used = match b.get(1) {
                        Some(9) => {
                            out.extend([0xF1, 9, 0xDE, 0xAD]);
                            2
                        }
                        Some(6) => {
                            out.extend([0xF1, 6]);
                            for s in set {
                                out.push((s >> 30 & 1) as u8 | ((s >> 29 & 1) << 4) as u8);
                                out.extend((s & 0xF_FFFF).to_le_bytes());
                            }
                            2
                        }
                        Some(5) if b.len() >= 11 => {
                            for (n, s) in set.iter_mut().enumerate() {
                                *s =
                                    u32::from_le_bytes(b[2 + 4 * n..6 + 4 * n].try_into().unwrap());
                            }
                            if set[0] & 0x4000_0000 != 0 {
                                let listens = set[0] & 0x2000_0000 != 0;
                                log.lock().unwrap().push((set[0] & 0xF_FFFF, listens));
                            }
                            11
                        }
                        Some(0) if b.len() >= 8 && b.len() >= 9 + usize::from(b[7]) => {
                            9 + usize::from(b[7])
                        }
                        _ => {
                            input = b;
                            break;
                        }
                    };
                    input = b[used..].to_vec();
                }
                // The engine unit sends its speed all the time (EEC1).
                if bus != 0 && set[0] & 0x4000_0000 != 0 && set[0] & 0xF_FFFF == bus * 1000 {
                    out.extend([0xF1, 0, 1, 2, 3, 4]);
                    out.extend((0x8000_0000u32 | 0x0CF0_0400).to_le_bytes());
                    out.push(8);
                    out.extend([0xFF, 0x7D, 0x7D, 0x00, 0x19, 0xFF, 0xFF, 0xFF, 0]);
                }
                if !out.is_empty() && socket.write_all(&out).is_err() {
                    break;
                }
            }
        }
    });
    (spec, opened)
}

/// Connects to that truck with the bit rate of the option, 0 for automatic.
/// On a busy machine the board may miss the short time it has for an answer.
/// Such an attempt says nothing about the truck and is made again.
fn connect_truck_stick(kbit: u32, bus: u32) -> (Worker, Vec<(String, Value)>, OpenedAt) {
    for _ in 0..9 {
        let attempt = try_truck_stick(kbit, bus);
        let too_slow = Collect::named(&attempt.1, "failed").iter().any(|failed| {
            let error = failed["error"].as_str().unwrap_or_default();
            error.contains("antwortet kein CAN-Interface")
                || error.contains("GVRET-Interface antwortet nicht mehr")
        });
        if !too_slow {
            return attempt;
        }
    }
    try_truck_stick(kbit, bus)
}

fn try_truck_stick(kbit: u32, bus: u32) -> (Worker, Vec<(String, Value)>, OpenedAt) {
    let (spec, opened) = board_on_a_truck(bus);
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::SetTruck(Some(kbit)));
    worker.handle(Job::OpenCan {
        spec: format!("{spec}@{}", if kbit == 0 { 250 } else { kbit } * 1000),
    });
    let opened = opened.lock().unwrap().clone();
    (worker, sink.take(), opened)
}

fn took_part(opened: &[(u32, bool)]) -> Vec<u32> {
    let part = opened.iter().filter(|(_, listens)| !listens);
    part.map(|(rate, _)| *rate).collect()
}

/// A stick that takes part in a bus at the wrong bit rate destroys the
/// frames of everybody else.
#[test]
fn a_can_stick_on_a_truck_automatic_and_silent_only_listens() {
    let (_worker, events, opened) = connect_truck_stick(0, 0);
    for rate in [250_000, 500_000] {
        assert!(opened.contains(&(rate, true)), "{opened:?}");
    }
    assert!(took_part(&opened).is_empty(), "{opened:?}");
    let failed = Collect::named(&events, "failed");
    let error = failed[0]["error"].as_str().unwrap();
    assert!(error.contains("nur zugehört"), "{error}");
    // The button for a silent bus of a car has no place here.
    assert!(failed[0]["silentStick"].is_null());
}

#[test]
fn a_can_stick_on_a_truck_chosen_and_silent_listens_before_it_takes_part() {
    let (worker, events, opened) = connect_truck_stick(500, 0);
    assert!(!worker.truck_connected());
    assert_eq!(took_part(&opened), [500_000], "{opened:?}");
    let first = opened.iter().position(|(_, listens)| !listens).unwrap();
    for rate in [250_000, 500_000] {
        assert!(opened[..first].contains(&(rate, true)), "{opened:?}");
    }
    assert_eq!(Collect::named(&events, "failed").len(), 1);
}

#[test]
fn a_can_stick_on_a_truck_chosen_wrong_stays_off_the_bus() {
    let (worker, events, opened) = connect_truck_stick(250, 500);
    assert!(!worker.truck_connected());
    assert!(took_part(&opened).is_empty(), "{opened:?}");
    let failed = Collect::named(&events, "failed");
    let error = failed[0]["error"].as_str().unwrap();
    assert!(error.contains("läuft mit 500 kbit/s"), "{error}");
}

#[test]
fn a_can_stick_on_a_truck_takes_part_at_the_rate_it_heard() {
    for (kbit, bus) in [(0, 500), (0, 250), (500, 500)] {
        let (worker, events, opened) = connect_truck_stick(kbit, bus);
        assert!(worker.truck_connected(), "{events:?}");
        assert_eq!(took_part(&opened), [bus * 1000], "{opened:?}");
    }
}

#[test]
fn clearing_custom_only_poll_stops_the_timer_and_reports_stopped() {
    let (mut worker, sink) = demo_worker();
    let _ = sink.take();
    worker.handle(Job::StartLive(Vec::new()));
    worker.handle(Job::StartCustomPoll(vec![1000]));
    assert!(
        worker.measuring(),
        "custom-only polling should start the timer"
    );

    let _ = sink.take();
    worker.handle(Job::StartCustomPoll(Vec::new()));
    assert!(
        !worker.measuring(),
        "clearing custom keys with no standard PIDs must stop the timer"
    );
    let states = Collect::named(&sink.take(), "live_state");
    assert!(
        states.iter().any(|s| s["running"] == false),
        "expected live_state running=false, got {states:?}"
    );
}

/// The cable is pulled while the car is being recognised: no car of the
/// garage gets the blame, and with it the codes in its history.
#[test]
fn a_link_lost_while_recognising_the_car_names_none() {
    /// Pulls the cable when the VIN is asked for, once `armed`.
    struct PulledAtVin(Pulled, Arc<AtomicBool>);
    impl Transport for PulledAtVin {
        fn write(&mut self, data: &[u8]) -> bool {
            if data.starts_with(b"0902") && self.1.load(Ordering::SeqCst) {
                self.0.gone.store(true, Ordering::SeqCst);
            }
            self.0.write(data)
        }
        fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
            self.0.read(1)
        }
        fn flush_input(&mut self) {
            self.0.flush_input();
        }
        fn name(&self) -> String {
            self.0.name()
        }
        fn lost(&mut self) -> bool {
            self.0.lost()
        }
    }
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.garage_snapshot = vec![identify::GarageSnapshotCar {
        id: "car-000000000001".into(),
        name: "Another".into(),
        ..identify::GarageSnapshotCar::default()
    }];
    let (cable, gone) = pulled_demo();
    let armed = Arc::new(AtomicBool::new(false));
    worker.handle(Job::OpenTransport {
        transport: Box::new(PulledAtVin(cable, armed.clone())),
        protocol_order: "6".into(),
    });
    // Connected, and only now the car is asked who it is.
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected").len(), 1);
    assert_eq!(Collect::named(&events, "closed").len(), 0);
    armed.store(true, Ordering::SeqCst);
    worker.handle(Job::ReadDetails);
    assert!(gone.load(Ordering::SeqCst), "the VIN was asked for");
    let events = sink.take();
    let named = Collect::named(&events, "vehicle_identified");
    assert!(named.is_empty(), "{named:?}");
}

/// The disk is full while recording: that is no saved recording.
#[test]
fn a_recording_that_could_not_be_written_says_so() {
    let (mut worker, sink) = demo_worker();
    let path = std::env::temp_dir().join(format!("caruspex-full-{}.jsonl", std::process::id()));
    worker.handle(Job::StartRecording(path.to_string_lossy().into_owned()));
    caruspex_record::active_recording(&worker.elm)
        .expect("records")
        .fail_from_now();
    worker.handle(Job::ReadFaults);
    sink.take();
    worker.handle(Job::StopRecording);
    let states = Collect::named(&sink.take(), "recording_state");
    let error = states[0]["error"].as_str().unwrap();
    assert!(!error.is_empty());
    std::fs::remove_file(&path).ok();
}

/// After clearing, the row shows what is left in the memory now, and a memory
/// that could not be read is marked as such.
#[test]
fn the_kkl_scan_shows_what_is_left_after_clearing() {
    let fault = |code: i32| caruspex_protocols::Kwp1281Fault {
        code,
        ..Default::default()
    };
    let row = |reads: Vec<Result<Vec<i32>, String>>, attempts: i32| {
        let (mut worker, sink) = bare_worker();
        let mut car = ScanCar::new(&[0x15], &[], false);
        car.faults = reads
            .into_iter()
            .map(|read| read.map(|codes| codes.into_iter().map(fault).collect()))
            .collect();
        worker.scan_vag_units(&mut car, attempts);
        let rows = Collect::named(&sink.take(), "scan_ecu_result");
        let row = rows.iter().find(|r| r["row"]["present"] == true).unwrap();
        let faults = row["row"]["faults"].as_array().unwrap();
        let codes: Vec<String> = faults
            .iter()
            .map(|f| f["code"].as_str().unwrap().to_string())
            .collect();
        (codes, row["row"]["faultsRead"] == true)
    };
    let error = || Err("silent".to_string());
    assert_eq!(row(vec![Ok(vec![])], 0), (vec![], true));
    assert_eq!(row(vec![error()], 0), (vec![], false));
    // Two entries, one of them stays.
    let left = row(vec![Ok(vec![532, 588]), Ok(vec![588])], 1);
    assert_eq!(left, (vec!["00588".to_string()], true));
    // Cleared, but nobody could look.
    let unknown = row(vec![Ok(vec![532]), error()], 1);
    assert_eq!(unknown, (vec![], false));
    assert_eq!(row(vec![Ok(vec![532]), Ok(vec![])], 1), (vec![], true));
}

/// Stop is pressed while a unit is being cleared: no further clear goes out,
/// and the row does not claim that clearing had no effect.
#[test]
fn a_stopped_kkl_scan_clears_no_more() {
    // Stopped while the memory is read, and during the first clear.
    for (stop_at, clears) in [(1, 0), (2, 1)] {
        let (mut worker, sink) = bare_worker();
        let mut car = ScanCar::new(&[0x15], &[], false);
        let stored = caruspex_protocols::Kwp1281Fault {
            code: 532,
            ..Default::default()
        };
        car.faults = vec![Ok(vec![stored]); 6].into();
        car.stop_at = Some((stop_at, worker.cancel.clone()));
        worker.scan_vag_units(&mut car, 5);
        assert_eq!(car.clears, clears);
        let rows = Collect::named(&sink.take(), "scan_ecu_result");
        let row = &rows.iter().find(|r| r["row"]["present"] == true).unwrap()["row"];
        assert_eq!(row["faults"].as_array().unwrap().len(), 1);
        assert_eq!(
            row["note"],
            args(&w("%1 Einträge", "%1 entries"), &[&1]).as_str()
        );
    }
}

#[test]
fn calibration_polls_without_a_page_and_keeps_live_state_false() {
    use crate::calibration::store::{
        CollectorModes, CurveConfig, RateConfig, SensorRef, save_curve,
    };

    let dir = std::env::temp_dir().join(format!("caruspex-cal-poll-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut cfg = CurveConfig {
        name: "fuel".into(),
        x: SensorRef {
            pack: String::new(),
            header: String::new(),
            request: "012F".into(),
            name: "Fuel".into(),
            unit: "%".into(),
        },
        rate: Some(RateConfig {
            sensor: SensorRef {
                pack: String::new(),
                header: String::new(),
                request: "0110".into(),
                name: "MAF".into(),
                unit: "g/s".into(),
            },
            direction: -1,
            per_second_factor: 0.0001,
            integrated_unit: "gal".into(),
        }),
        output_unit: "gal".into(),
        trusted_range: Some([0.0, 95.0]),
        monotonic: "increasing".into(),
        capacity: None,
        collectors: CollectorModes {
            integrated_rate: true,
            ..CollectorModes::default()
        },
        collect: true,
        raw_capture: false,
    };
    save_curve(&dir, "car-a", cfg.clone()).unwrap();

    let (mut worker, sink) = demo_worker();
    worker.calibration.borrow_mut().keep_in(Some(dir.clone()));
    let _ = sink.take();

    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-a".into(),
        ..Default::default()
    }));
    assert!(
        worker.poll_timer.active,
        "calibration collection must start polling even with no page measuring"
    );
    assert!(
        !worker.live_running(),
        "calibration polling must not mark page_live"
    );
    assert!(
        !worker.measuring(),
        "calibration-only polling must not keep the screen on"
    );
    assert!(
        Collect::named(&sink.take(), "live_state").is_empty(),
        "calibration-only polling must not emit live_state"
    );
    assert!(worker.poll_pids.contains(&0x0D), "{:?}", worker.poll_pids);
    assert!(worker.poll_pids.contains(&0x2F), "{:?}", worker.poll_pids);
    assert!(worker.poll_pids.contains(&0x10), "{:?}", worker.poll_pids);

    worker.poll_tick();
    let status =
        worker
            .calibration
            .borrow()
            .shared()
            .live_status(&dir, "car-a", "fuel", Some(0x2F));
    assert!(status.collecting, "{status:?}");
    assert!(status.current_x.is_some(), "{status:?}");

    // A page starts and stops a measurement: live_state reports false to the
    // page while the poll timer stays active for calibration.
    worker.handle(Job::LiveRun(3));
    worker.handle(Job::StartLive(vec![0x0C]));
    assert!(worker.live_running());
    assert!(worker.measuring());
    assert!(worker.poll_pids.contains(&0x0C));
    assert!(worker.poll_pids.contains(&0x2F));
    let _ = sink.take();

    worker.handle(Job::StopLive);
    let states = Collect::named(&sink.take(), "live_state");
    assert_eq!(states.len(), 1, "{states:?}");
    assert_eq!(states[0]["running"], false);
    assert_eq!(states[0]["run"], 3);
    assert!(!worker.live_running());
    assert!(!worker.measuring());
    assert!(
        worker.poll_timer.active,
        "poll timer must stay active for calibration after page stops"
    );

    // Turning collection off stops the timer when no page is measuring.
    cfg.collect = false;
    save_curve(&dir, "car-a", cfg).unwrap();
    worker.calibration.borrow().shared().bump_config();
    worker.handle(Job::SyncCalibration);
    assert!(!worker.poll_timer.active);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn calibration_custom_key_stand_in_feeds_collector_under_custom_key() {
    use crate::calibration::store::{CollectorModes, CurveConfig, SensorRef, save_curve};
    use caruspex_record::{CustomPid, USER_KEY_BASE};

    let dir = std::env::temp_dir().join(format!("caruspex-cal-standin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let custom_key = USER_KEY_BASE + 1;
    let custom_pid = CustomPid {
        key: custom_key,
        pack: "user".into(),
        name: "Custom Fuel".into(),
        header: String::new(),
        request: "012F".into(),
        equation: "INTERP(A*100/255:'fuel')".into(),
        unit: "%".into(),
        ..CustomPid::default()
    };

    let cfg = CurveConfig {
        name: "fuel".into(),
        x: SensorRef {
            pack: "user".into(),
            header: String::new(),
            request: "012F".into(),
            name: "Custom Fuel".into(),
            unit: "%".into(),
        },
        rate: None,
        output_unit: "gal".into(),
        trusted_range: Some([0.0, 100.0]),
        monotonic: "increasing".into(),
        capacity: None,
        collectors: CollectorModes {
            integrated_rate: true,
            ..CollectorModes::default()
        },
        collect: true,
        raw_capture: false,
    };
    save_curve(&dir, "car-b", cfg).unwrap();

    let (mut worker, sink) = demo_worker();
    worker.calibration.borrow_mut().keep_in(Some(dir.clone()));
    worker.user_pids.lock().unwrap().push(custom_pid);

    let mut tables = std::collections::BTreeMap::new();
    // Map raw 0..100 -> 0..50 so raw and post-INTERP values differ by 2x.
    tables.insert("fuel".into(), vec![[0.0, 0.0], [100.0, 50.0]]);
    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-b".into(),
        stand_ins: vec![crate::worker::own_values::StandIn {
            pid: 0x2F,
            key: custom_key,
            always: true,
            factor: 1.0,
            offset: 0.0,
            ..Default::default()
        }],
        lookup_tables: tables,
        ..Default::default()
    }));

    // Page asks for standard 0x2F (stand-in emits 0x2F, not custom_key).
    worker.handle(Job::StartLive(vec![0x2F]));
    let _ = sink.take();
    worker.poll_tick();
    worker.poll_tick();

    let status =
        worker
            .calibration
            .borrow()
            .shared()
            .live_status(&dir, "car-b", "fuel", Some(custom_key));
    assert!(
        status.current_x.is_some(),
        "custom stand-in must still feed calibration under its custom key: {status:?}"
    );
    let raw_x = status.current_x.unwrap();
    // Demo car 012F returns a non-zero fuel level; verify pre-INTERP raw > post-INTERP 0x2F.
    let rows = Collect::live_rows(&sink.take());
    let fuel_row = rows
        .iter()
        .find(|r| r["pid"] == 0x2F)
        .expect("stand-in 0x2F row");
    let post_interp = fuel_row["value"].as_f64().unwrap();
    assert!(
        (raw_x - post_interp * 2.0).abs() < 1.0,
        "expected pre-INTERP raw (~2x post-INTERP), got raw={raw_x} post={post_interp}"
    );

    // Stop page live: calibration-only polling continues without emitting
    // unrequested custom_key rows to the pages.
    worker.handle(Job::StopLive);
    let _ = sink.take();
    worker.poll_tick();
    worker.poll_tick();
    let after_rows = Collect::live_rows(&sink.take());
    assert!(
        !after_rows.iter().any(|r| r["pid"] == custom_key),
        "calibration-only custom key must not leak into page live_values: {after_rows:?}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn calibration_poll_resumes_after_one_shot_scan() {
    use crate::calibration::store::{CollectorModes, CurveConfig, SensorRef, save_curve};

    let dir = std::env::temp_dir().join(format!("caruspex-cal-resume-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let cfg = CurveConfig {
        name: "fuel".into(),
        x: SensorRef {
            pack: String::new(),
            header: String::new(),
            request: "012F".into(),
            name: "Fuel".into(),
            unit: "%".into(),
        },
        rate: None,
        output_unit: "gal".into(),
        trusted_range: Some([0.0, 95.0]),
        monotonic: "increasing".into(),
        capacity: None,
        collectors: CollectorModes {
            integrated_rate: true,
            ..CollectorModes::default()
        },
        collect: true,
        raw_capture: false,
    };
    save_curve(&dir, "car-c", cfg).unwrap();

    let (mut worker, _sink) = demo_worker();
    worker.calibration.borrow_mut().keep_in(Some(dir.clone()));
    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-c".into(),
        ..Default::default()
    }));
    assert!(worker.poll_timer.active);

    worker.handle(Job::HealthCheck(0));
    assert!(
        worker.poll_timer.active,
        "calibration polling must resume after one-shot scan"
    );
    assert!(!worker.live_running());

    // A curve needs about one reading a second, a page as many as were set.
    assert!(worker.poll_timer.interval_ms >= 1000);
    worker.handle(Job::StartLive(vec![0x0C]));
    assert!(worker.poll_timer.interval_ms < 1000);
    worker.handle(Job::StopLive);
    assert!(worker.poll_timer.active && worker.poll_timer.interval_ms >= 1000);

    // Beside an open session nothing is read; after it, it goes on.
    worker.kwp = Some(Box::new(GroupUnit(Arc::default())));
    worker.handle(Job::SyncCalibration);
    assert!(!worker.poll_timer.active);
    worker.handle(Job::CloseKkl);
    assert!(worker.kwp.is_none() && worker.poll_timer.active);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn background_service_wanted_tracks_connection_and_active_collection() {
    use crate::calibration::store::{CollectorModes, CurveConfig, SensorRef, save_curve};

    let dir = std::env::temp_dir().join(format!("caruspex-bg-svc-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut cfg = CurveConfig {
        name: "fuel".into(),
        x: SensorRef {
            pack: String::new(),
            header: String::new(),
            request: "012F".into(),
            name: "Fuel".into(),
            unit: "%".into(),
        },
        rate: None,
        output_unit: "gal".into(),
        trusted_range: Some([0.0, 95.0]),
        monotonic: "increasing".into(),
        capacity: None,
        collectors: CollectorModes {
            integrated_rate: true,
            ..CollectorModes::default()
        },
        collect: true,
        raw_capture: false,
    };
    save_curve(&dir, "car-bg", cfg.clone()).unwrap();

    let (mut worker, _sink) = demo_worker();
    worker.calibration.borrow_mut().keep_in(Some(dir.clone()));
    assert!(!worker.background_service_wanted());

    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-bg".into(),
        ..Default::default()
    }));
    assert!(worker.background_service_wanted());

    // Stopping a page measurement keeps background collection active.
    worker.handle(Job::StartLive(vec![0x0C]));
    worker.handle(Job::StopLive);
    assert!(worker.background_service_wanted());

    // Turning collection off clears it.
    cfg.collect = false;
    save_curve(&dir, "car-bg", cfg.clone()).unwrap();
    worker.calibration.borrow().shared().bump_config();
    worker.handle(Job::SyncCalibration);
    assert!(!worker.background_service_wanted());

    // Re-enabling and then disconnecting clears it too.
    cfg.collect = true;
    save_curve(&dir, "car-bg", cfg).unwrap();
    worker.calibration.borrow().shared().bump_config();
    worker.handle(Job::SyncCalibration);
    assert!(worker.background_service_wanted());
    worker.handle(Job::Close);
    assert!(!worker.background_service_wanted());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn trip_computer_values_are_polled_while_a_trip_runs_without_its_page() {
    let (mut worker, sink) = demo_worker();
    assert!(!worker.poll_timer.active);
    assert!(worker.background_reasons().is_empty());

    // The trip starts; no page measures, as when the trip page is left.
    worker.handle(Job::SetTripRunning(true));
    assert!(
        worker.poll_timer.active,
        "trip polling starts without a page"
    );
    assert!(!worker.live_running());
    for pid in crate::worker::TRIP_PIDS {
        assert!(
            worker.poll_pids.contains(&pid),
            "{pid:02X} in {:?}",
            worker.poll_pids
        );
    }
    assert_eq!(
        worker.background_reasons(),
        vec![crate::worker::BackgroundReason::TripComputer]
    );
    assert!(worker.background_service_wanted());
    assert!(
        Collect::named(&sink.take(), "live_state").is_empty(),
        "trip-only polling must not show the pages as measuring"
    );

    // A page starts and stops a measurement: the trip values stay in the loop.
    worker.handle(Job::StartLive(vec![0x0C]));
    worker.handle(Job::StopLive);
    assert!(
        worker.poll_timer.active,
        "poll timer stays active for the trip"
    );
    assert!(worker.poll_pids.contains(&0x0D), "{:?}", worker.poll_pids);

    // The setting switches the service off, not the polling.
    worker.settings.keep_running_in_background = false;
    assert!(!worker.background_service_wanted());
    assert!(worker.poll_timer.active);
    worker.settings.keep_running_in_background = true;

    // The trip stops: nothing is read any more.
    worker.handle(Job::SetTripRunning(false));
    assert!(!worker.poll_timer.active);
    assert!(worker.background_reasons().is_empty());

    // Disconnecting ends the trip reason.
    worker.handle(Job::SetTripRunning(true));
    assert!(worker.background_service_wanted());
    worker.handle(Job::Close);
    assert!(!worker.background_service_wanted());
    // And the next connection reads nothing for a trip that is over.
    assert!(!worker.trip_running);
}

#[test]
fn background_service_stays_while_any_reason_is_active() {
    use crate::calibration::store::{CollectorModes, CurveConfig, SensorRef, save_curve};
    use crate::worker::BackgroundReason;

    let dir = std::env::temp_dir().join(format!("caruspex-bg-reasons-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = CurveConfig {
        name: "fuel".into(),
        x: SensorRef {
            pack: String::new(),
            header: String::new(),
            request: "012F".into(),
            name: "Fuel".into(),
            unit: "%".into(),
        },
        rate: None,
        output_unit: "gal".into(),
        trusted_range: Some([0.0, 95.0]),
        monotonic: "increasing".into(),
        capacity: None,
        collectors: CollectorModes {
            integrated_rate: true,
            ..CollectorModes::default()
        },
        collect: true,
        raw_capture: false,
    };
    save_curve(&dir, "car-bg", cfg).unwrap();

    let (mut worker, _sink) = demo_worker();
    worker.calibration.borrow_mut().keep_in(Some(dir.clone()));
    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-bg".into(),
        ..Default::default()
    }));
    assert_eq!(
        worker.background_reasons(),
        vec![BackgroundReason::Calibration]
    );

    worker.handle(Job::SetTripRunning(true));
    assert_eq!(
        worker.background_reasons(),
        vec![
            BackgroundReason::Calibration,
            BackgroundReason::TripComputer
        ]
    );
    assert!(worker.background_service_wanted());

    // Calibration ends, the trip still needs the service.
    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-none".into(),
        ..Default::default()
    }));
    assert_eq!(
        worker.background_reasons(),
        vec![BackgroundReason::TripComputer]
    );
    assert!(worker.background_service_wanted());
    assert!(worker.poll_timer.active);

    worker.handle(Job::SetTripRunning(false));
    assert!(worker.background_reasons().is_empty());
    assert!(!worker.background_service_wanted());

    let _ = std::fs::remove_dir_all(&dir);
}

/// A timed run reads the speed and nothing else. One that a check or a lost
/// link ended must not keep the values of the background out for good.
#[test]
fn background_values_are_read_again_after_an_interrupted_timed_run() {
    let (mut worker, _sink) = demo_worker();
    worker.handle(Job::SetTripRunning(true));
    let all = worker.poll_pids.clone();
    assert!(all.contains(&0x0C) && all.contains(&0x0D), "{all:?}");

    worker.handle(Job::StartTiming(vec![0x0D]));
    assert_eq!(worker.poll_pids, [0x0D]);
    worker.handle(Job::HealthCheck(0));
    assert!(worker.poll_timer.active);
    assert_eq!(worker.poll_pids, all, "after a check");

    worker.handle(Job::StartTiming(vec![0x0D]));
    worker.lose_link("out of range");
    assert!(!worker.live_timing, "after a lost link");
}

#[test]
fn trip_computer_polling_waits_while_a_session_is_open() {
    let (mut worker, _sink) = demo_worker();
    worker.handle(Job::SetTripRunning(true));
    assert!(worker.poll_timer.active);

    // Beside an open session nothing is read for the trip; after it, it goes on.
    worker.kwp = Some(Box::new(GroupUnit(Arc::default())));
    worker.handle(Job::SyncCalibration);
    assert!(
        !worker.poll_timer.active,
        "no trip polling beside an open KKL or TP 2.0 session"
    );
    worker.handle(Job::CloseKkl);
    assert!(worker.kwp.is_none() && worker.poll_timer.active);
    assert!(worker.poll_pids.contains(&0x0D), "{:?}", worker.poll_pids);
    worker.handle(Job::Close);
}

#[test]
fn watching_a_curve_in_the_tab_is_no_background_reason() {
    use crate::calibration::store::{CollectorModes, CurveConfig, SensorRef, save_curve};

    let dir = std::env::temp_dir().join(format!("caruspex-bg-watch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    save_curve(
        &dir,
        "car-watch",
        CurveConfig {
            name: "fuel".into(),
            x: SensorRef {
                pack: String::new(),
                header: String::new(),
                request: "012F".into(),
                name: "Fuel".into(),
                unit: "%".into(),
            },
            rate: None,
            output_unit: "gal".into(),
            trusted_range: Some([0.0, 95.0]),
            monotonic: "increasing".into(),
            capacity: None,
            collectors: CollectorModes::default(),
            collect: false,
            raw_capture: false,
        },
    )
    .unwrap();

    let (mut worker, _sink) = demo_worker();
    worker.calibration.borrow_mut().keep_in(Some(dir.clone()));
    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-watch".into(),
        ..Default::default()
    }));
    // The tab shows the curve: its sensor is read, the service is not started.
    worker
        .calibration
        .borrow()
        .shared()
        .watch("car-watch", "fuel");
    worker.handle(Job::SyncCalibration);
    assert!(worker.background_reasons().is_empty());
    assert!(!worker.background_service_wanted());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_worker_finds_the_curves_where_the_calibration_tab_stores_them() {
    use crate::calibration::store::{CollectorModes, CurveConfig, SensorRef, folder, save_curve};

    let dir = std::env::temp_dir().join(format!("caruspex-cal-folder-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let garage = dir.join("garage.json");
    let config = CurveConfig {
        name: "fuel".into(),
        x: SensorRef {
            request: "012F".into(),
            name: "Fuel".into(),
            unit: "%".into(),
            ..SensorRef::default()
        },
        output_unit: "gal".into(),
        monotonic: "increasing".into(),
        collectors: CollectorModes {
            integrated_rate: true,
            ..CollectorModes::default()
        },
        collect: true,
        ..CurveConfig::default()
    };
    save_curve(&folder(&garage), "car-1", config).unwrap();

    let (mut worker, _sink) = demo_worker();
    // As in lib.rs: both folders are next to the garage.
    worker.keep_calibration_next_to(Some(super::writes::folder(&garage)));
    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-1".into(),
        ..Default::default()
    }));
    assert!(worker.background_service_wanted());

    let _ = std::fs::remove_dir_all(&dir);
}

/// A Toyota through an ELM327 with two units behind 750, 40 and 2A.
#[derive(Clone, Default)]
struct Behind750 {
    header: String,
    /// ATH1: the sender in front of every answer.
    senders: bool,
    answer: Vec<u8>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Transport for Behind750 {
    fn write(&mut self, data: &[u8]) -> bool {
        let line = String::from_utf8_lossy(data).trim().to_string();
        if let Some(header) = line.strip_prefix("ATSH") {
            self.header = header.to_string();
        } else if line == "ATH1" || line == "ATH0" {
            self.senders = line == "ATH1";
        }
        let from = |id: &str| if self.senders { id } else { "" }.to_string();
        let raw = self.header == "750" && !line.starts_with("AT");
        if raw {
            self.asked.lock().unwrap().push(line.clone());
        }
        let answer = match line.as_str() {
            "ATZ" | "ATI" => "ELM327 v2.3".into(),
            "ATDPN" => "6".into(),
            "ATDP" => "ISO 15765-4 (CAN 11/500)".into(),
            at if at.starts_with("AT") => "OK".into(),
            "0100" => from("7E806") + "4100983B0011",
            frame if raw && (frame.starts_with("40") || frame.starts_with("2A")) => {
                let unit = &frame[..2];
                let bytes = match &frame[4..6] {
                    "3E" => "027E0000000000".to_string(),
                    "14" => "01540000000000".to_string(),
                    "19" => "035902FF000000".to_string(),
                    service => format!("037F{service}31000000"),
                };
                from("758") + unit + &bytes
            }
            _ => "NO DATA".into(),
        };
        self.answer = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.answer)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "behind 750".into()
    }
}

/// The units behind 750 share both ids. Each has a row of its own, and
/// clearing one leaves the other alone.
#[test]
fn units_behind_one_address_have_their_own_rows_and_are_cleared_alone() {
    let car = Behind750::default();
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(car.clone()),
        protocol_order: "6".into(),
    });
    worker.car_family = Some("TOYOTA".into());
    // The list of the brand, and the sweep over every address: 750 itself is
    // one of those, but behind it the sweep alone would find nobody.
    for family in ["TOYOTA", ""] {
        sink.take();
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let progress = Collect::named(&events, "uds_scan_progress");
        assert!(progress.iter().all(|p| p["request"] != 0x758), "{family:?}");
        let mut rows: Vec<(u64, u64)> = Collect::named(&events, "uds_ecu_result")
            .iter()
            .map(|r| &r["row"])
            .map(|r| {
                let id = |key: &str| r[key].as_u64().unwrap();
                (id("request"), id("response"))
            })
            .collect();
        rows.sort_unstable();
        assert_eq!(rows, [(0x2A750, 0x2A758), (0x40750, 0x40758)], "{family:?}");
    }

    car.asked.lock().unwrap().clear();
    worker.handle(Job::ClearUdsEcu {
        request: 0x40750,
        response: 0x40758,
        extended29: false,
        bus: String::new(),
        name: "Main body".into(),
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "uds_clear_result")[0]["ok"], true);
    let asked = car.asked.lock().unwrap();
    assert_eq!(asked[0], "400414FFFFFF0000");
    assert!(asked.iter().all(|frame| frame.starts_with("40")));
}

/// A Jeep Wrangler of 2020 through an ELM327: its units answer 0x280 below the
/// request, one of them (75C) in no list, and the gateway lets nobody clear.
#[derive(Clone, Default)]
struct SecuredJeep {
    /// A Panamera 970 instead: its units answer 0x6A above the request.
    panamera: bool,
    header: String,
    senders: bool,
    answer: Vec<u8>,
}

impl Transport for SecuredJeep {
    fn write(&mut self, data: &[u8]) -> bool {
        let line = String::from_utf8_lossy(data).trim().to_string();
        if let Some(header) = line.strip_prefix("ATSH") {
            self.header = header.to_string();
        } else if line == "ATH1" || line == "ATH0" {
            self.senders = line == "ATH1";
        }
        // Without the sender the adapter leaves out the length as well.
        let senders = self.senders;
        let from = |id: &str, bytes: &str| {
            let length = format!("{id}{:02X}", bytes.len() / 2);
            format!("{}{bytes}", if senders { &length } else { "" })
        };
        let unit = match (self.header.as_str(), self.panamera) {
            ("742", false) => Some("4C2"),
            ("75C", false) => Some("4DC"),
            ("713", true) => Some("77D"),
            ("73A", true) => Some("7A4"),
            ("754", true) => Some("7BE"),
            _ => None,
        };
        let answer = match (line.as_str(), unit) {
            ("ATZ" | "ATI", _) => "ELM327 v2.3".into(),
            ("ATDPN", _) => "6".into(),
            ("ATDP", _) => "ISO 15765-4 (CAN 11/500)".into(),
            (at, _) if at.starts_with("AT") => "OK".into(),
            (request, Some(id)) => match &request[..2] {
                "3E" => from(id, "7E00"),
                "19" => from(id, "5902FF"),
                "14" => from(id, "7F1433"),
                service => from(id, &format!("7F{service}31")),
            },
            ("0100", None) => from("7E8", "4100983B0011"),
            _ => "NO DATA".into(),
        };
        self.answer = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.answer)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "secured jeep".into()
    }
}

/// The list of a Panamera 970 asks the units read on this model. The full
/// search also finds one that is in no list (73A), and its name says so.
#[test]
fn a_panamera_is_heard_above_the_request() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(SecuredJeep {
            panamera: true,
            ..SecuredJeep::default()
        }),
        protocol_order: "6".into(),
    });
    worker.apply_car_vin("WP0ZZZ97ZAL000001");
    assert_eq!(worker.car_family.as_deref(), Some("PORSCHE"));
    for family in ["PORSCHE", "", "PORSCHE*"] {
        sink.take();
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let mut found: Vec<(u64, u64)> = Collect::named(&events, "uds_ecu_result")
            .iter()
            .map(|r| {
                let id = |key: &str| r["row"][key].as_u64().unwrap();
                (id("request"), id("response"))
            })
            .collect();
        found.sort_unstable();
        let mut expected = vec![(0x713, 0x77D), (0x73A, 0x7A4), (0x754, 0x7BE)];
        if family == "PORSCHE" {
            expected.remove(1);
        }
        assert_eq!(found, expected, "{family:?}");
    }
}

/// The search hears the units of a Jeep, and a unit that does not clear its
/// faults says that the gateway may be the reason.
#[test]
fn a_jeep_is_heard_below_the_request_and_tells_of_its_gateway() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(SecuredJeep::default()),
        protocol_order: "6".into(),
    });
    worker.apply_car_vin("1C4HJXDG0LW100001");
    assert_eq!(worker.car_family.as_deref(), Some("CHRYSLER"));
    for family in ["", "CHRYSLER*"] {
        sink.take();
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let found: Vec<(u64, u64)> = Collect::named(&events, "uds_ecu_result")
            .iter()
            .map(|r| &r["row"])
            .map(|r| {
                let id = |key: &str| r[key].as_u64().unwrap();
                (id("request"), id("response"))
            })
            .collect();
        assert_eq!(found, [(0x742, 0x4C2), (0x75C, 0x4DC)], "{family:?}");
    }
    let clear = |worker: &mut Worker| {
        sink.take();
        worker.handle(Job::ClearUdsEcu {
            request: 0x742,
            response: 0x4C2,
            extended29: false,
            bus: String::new(),
            name: "Instruments".into(),
        });
        let events = sink.take();
        let result = Collect::named(&events, "uds_clear_result")[0].clone();
        assert_eq!(result["ok"], false);
        result["message"].as_str().unwrap().to_string()
    };
    let gateway = |text: &str| text.contains("Gateway") || text.contains("gateway");
    let message = clear(&mut worker);
    assert!(message.contains("0x33") && gateway(&message), "{message}");
    // The same refusal on a Wrangler of 2012 has another reason.
    worker.apply_car_vin("1C4AJWAG0CL100001");
    let message = clear(&mut worker);
    assert!(message.contains("0x33") && !gateway(&message), "{message}");
}

/// An Outlander through an ELM327. It sends 7BC all the time, which every open
/// ear from 700 on hears, and its units answer one id above the request or on
/// 500 to 51F. Two of them, 650 and 7A4, are in no list.
#[derive(Clone, Default)]
struct NoisyOutlander {
    header: String,
    /// The one id that gets through, empty for all from 700 on.
    only: String,
    senders: bool,
    answer: Vec<u8>,
}

impl Transport for NoisyOutlander {
    fn write(&mut self, data: &[u8]) -> bool {
        let line = String::from_utf8_lossy(data).trim().to_string();
        if let Some(header) = line.strip_prefix("ATSH") {
            self.header = header.to_string();
        } else if let Some(id) = line.strip_prefix("ATCRA") {
            self.only = id.to_string();
        } else if line.starts_with("ATCF7") {
            self.only.clear();
        } else if line == "ATH1" || line == "ATH0" {
            self.senders = line == "ATH1";
        }
        let unit = match self.header.as_str() {
            "620" => Some("504"),
            "650" => Some("50A"),
            "784" => Some("785"),
            "7A4" => Some("7A5"),
            _ => None,
        };
        let from = |id: &str, length: &str, bytes: &str| {
            if self.senders {
                format!("{id}{length}{bytes}")
            } else {
                bytes.to_string()
            }
        };
        let answer = match line.as_str() {
            "ATZ" | "ATI" => "ELM327 v2.3".into(),
            "ATDPN" => "6".into(),
            "ATDP" => "ISO 15765-4 (CAN 11/500)".into(),
            at if at.starts_with("AT") => "OK".into(),
            "0100" => from("7E8", "06", "4100983B0011"),
            short if short.len() < 2 => "?".into(),
            frame => {
                let service = &frame[..2];
                let bytes = match service {
                    "3E" => ("02", "7E00".to_string()),
                    "19" => ("03", "5902FF".to_string()),
                    _ => ("03", format!("7F{service}31")),
                };
                let mut lines = Vec::new();
                if self.only.is_empty() {
                    lines.resize(5, "7BC0100000000000000".to_string());
                }
                if let Some(id) = unit
                    .filter(|id| self.only == *id || (self.only.is_empty() && id.starts_with('7')))
                {
                    lines.push(from(id, bytes.0, &bytes.1));
                }
                if lines.is_empty() {
                    "NO DATA".into()
                } else {
                    lines.join("\r\n")
                }
            }
        };
        self.answer = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.answer)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "noisy outlander".into()
    }
}

/// The usual scan finds the known units, both searches every unit, although 7BC
/// drowns the open ear.
#[test]
fn an_outlander_is_heard_over_its_own_messages() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(NoisyOutlander::default()),
        protocol_order: "6".into(),
    });
    worker.car_family = Some("MITSUBISHI".into());
    let known = [(0x620, 0x504), (0x784, 0x785)];
    let all = [known[0], (0x650, 0x50A), known[1], (0x7A4, 0x7A5)];
    for (family, found) in [
        ("MITSUBISHI", &known[..]),
        ("", &all),
        ("MITSUBISHI*", &all),
    ] {
        sink.take();
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let asked = Collect::named(&events, "uds_scan_progress");
        assert!(
            asked
                .iter()
                .all(|p| p["request"] != 0x7BC && p["request"] != 0x608)
        );
        let mut rows: Vec<(u64, u64)> = Collect::named(&events, "uds_ecu_result")
            .iter()
            .map(|r| {
                let id = |key: &str| r["row"][key].as_u64().unwrap();
                (id("request"), id("response"))
            })
            .collect();
        rows.sort_unstable();
        assert_eq!(rows, found, "{family:?}");
    }
}

/// A Solterra is a Toyota inside. Its VIN is enough for the units behind 750,
/// and every search asks each of them once.
#[test]
fn a_solterra_is_asked_for_its_units_behind_750() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(Behind750::default()),
        protocol_order: "6".into(),
    });
    worker.apply_car_vin("JTMABABA0PA000001");
    // The list leaves out the nine for headlights, cameras and radar.
    for (family, asked) in [("SUBARU", 13), ("", 22), ("SUBARU*", 22)] {
        sink.take();
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let mut behind: Vec<u64> = Collect::named(&events, "uds_scan_progress")
            .iter()
            .filter_map(|p| p["request"].as_u64())
            .filter(|id| *id > 0x7FF && id & 0x7FF == 0x750)
            .collect();
        assert_eq!(behind.len(), asked, "{family:?}");
        behind.sort_unstable();
        behind.dedup();
        assert_eq!(behind.len(), asked, "{family:?}");
        let mut rows: Vec<u64> = Collect::named(&events, "uds_ecu_result")
            .iter()
            .filter_map(|r| r["row"]["request"].as_u64())
            .collect();
        rows.sort_unstable();
        assert_eq!(rows, [0x2A750, 0x40750], "{family:?}");
    }
}

/// The five units of the GR Supra share the request 6F1 and are only told
/// apart by their answer. The list of the brand and the sweep ask all five.
#[test]
fn a_gr_supra_is_asked_for_the_units_read_on_it() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(Behind750::default()),
        protocol_order: "6".into(),
    });
    worker.apply_car_vin("WZ1DB4C00LW020001");
    for family in ["TOYOTA", ""] {
        sink.take();
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let asked = Collect::named(&events, "uds_scan_progress")
            .iter()
            .filter(|p| p["request"] == 0x6F1)
            .count();
        assert_eq!(asked, 5, "{family:?}");
    }
}

thread_local! {
    /// The counters of changing requests of every simulated A2 opened.
    pub(super) static A2_REQUESTS: std::cell::RefCell<Vec<Arc<std::sync::atomic::AtomicUsize>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn a2_changes() -> usize {
    A2_REQUESTS.with(|all| all.borrow().iter().map(|n| n.load(Ordering::SeqCst)).sum())
}

fn a2_worker() -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::OpenKklObd {
        device: "sim:a2".into(),
    });
    (worker, sink)
}

#[test]
fn a_kkl_cable_is_a_connection_for_all_pages() {
    let (mut worker, sink) = a2_worker();
    let events = sink.take();
    let connected = Collect::named(&events, "connected");
    assert_eq!(connected.len(), 1, "{events:?}");
    assert_eq!(
        connected[0]["adapter"],
        caruspex_i18n::l("KKL-Kabel", "KKL cable")
    );
    assert_eq!(connected[0]["transport"], "sim:a2");
    assert_eq!(connected[0]["port"], "kkl");
    assert_eq!(connected[0]["protocol"], "KKL / KWP1281");
    assert_eq!(connected[0]["route"]["kind"], "kkl");
    assert_eq!(connected[0]["route"]["device"], "sim:a2");
    // Not a car that must stay off CAN: this cable has none.
    assert!(!format!("{events:?}").contains("4Runner"));
    let faults = Collect::named(&events, "faults");
    assert_eq!(faults[0]["rows"][0]["code"], "P0300");
    let pids = Collect::named(&events, "supported_pids");
    assert_eq!(pids[0]["pids"], json!([0x05, 0x0C, 0x10]));
    // Every value names its measuring block.
    let sources = &Collect::named(&events, "kkl_sources")[0]["sources"];
    assert_eq!(
        sources[2],
        json!({ "pid": 0x10, "block": 3, "standard": true })
    );
    assert!(worker.kkl_obd_timer.active);

    // The throttle (0x11) is in no block: it is not asked over and over.
    worker.handle(Job::StartLive(vec![0x05, 0x0C, 0x11]));
    assert_eq!(worker.poll_pids, [0x05, 0x0C]);
    worker.poll_tick();
    worker.send_waiting();
    let events = sink.take();
    let rows = Collect::named(&events, "live_values");
    let rows = rows.last().expect("live values")["rows"]
        .as_array()
        .unwrap()
        .clone();
    let value = |pid: i32| rows.iter().find(|r| r["pid"] == pid).unwrap()["value"].as_f64();
    assert_eq!(value(0x0C), Some(800.0));
    assert_eq!(value(0x05), Some(90.0));

    // Clearing over this connection is refused before it reaches the car.
    worker.handle(Job::ClearFaults);
    assert_eq!(a2_changes(), 0);

    worker.handle(Job::Close);
    assert!(worker.kkl_obd.is_none());
    assert!(!worker.kkl_obd_timer.active);
}

#[test]
fn a_kkl_page_borrows_the_cable_of_the_connection() {
    let (mut worker, sink) = a2_worker();
    worker.handle(Job::StartLive(vec![0x0C]));
    sink.take();
    worker.handle(Job::OpenKkl {
        device: "sim:a2".into(),
        ecu_address: 0x03,
    });
    let events = sink.take();
    let kkl = Collect::named(&events, "kkl_connected");
    assert_eq!(kkl.last().unwrap()["connected"], true, "{events:?}");
    let unit = |events: &[(String, Value)]| {
        let units = Collect::named(events, "kkl_unit");
        units.last().expect("a unit")["name"].clone()
    };
    assert_eq!(
        unit(&events),
        caruspex_protocols::kwp1281::ecu_name(Ecu::Abs)
    );
    assert!(worker.kkl_cable_lent());
    // Meanwhile the measurement waits and the connection stays.
    for _ in 0..5 {
        worker.poll_tick();
        worker.send_waiting();
    }
    let events = sink.take();
    assert!(Collect::named(&events, "live_values").is_empty());
    assert!(Collect::named(&events, "closed").is_empty());

    worker.handle(Job::CloseKkl);
    assert!(!worker.kkl_cable_lent());
    worker.poll_tick();
    worker.send_waiting();
    let events = sink.take();
    let engine = caruspex_protocols::kwp1281::ecu_name(Ecu::Engine);
    assert_eq!(unit(&events), engine);
    assert!(!Collect::named(&events, "live_values").is_empty());

    worker.handle(Job::ScanAllEcus {
        device: "sim:a2".into(),
        clear_attempts: 0,
    });
    let events = sink.take();
    assert_eq!(Collect::named(&events, "scan_finished")[0]["present"], 5);
    assert!(!worker.kkl_cable_lent());
    assert!(worker.elm.connected());
}

#[test]
fn a_silent_engine_over_kkl_asks_for_the_ignition() {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.handle(Job::OpenKklObd {
        device: "sim:a2:no-answer".into(),
    });
    let events = sink.take();
    let failed = Collect::named(&events, "failed");
    assert_eq!(failed.len(), 1, "{events:?}");
    assert_eq!(failed[0]["help"]["items"][0]["id"], "ignition");
    assert!(Collect::named(&events, "connected").is_empty());
}

#[test]
fn all_units_over_the_kkl_connection_come_like_those_of_a_can_scan() {
    let (mut worker, sink) = a2_worker();
    worker.handle(Job::StartLive(vec![0x0C]));
    sink.take();
    worker.handle(Job::ScanUds("".into()));
    let events = sink.take();
    // What the units said is in the log, which a check of the whole car
    // takes over.
    let lines = Collect::named(&events, "log_line");
    assert!(
        lines
            .iter()
            .any(|e| e["line"].as_str().is_some_and(|l| l.contains("Block "))),
        "{lines:?}"
    );
    let started = Collect::named(&events, "uds_scan_started");
    assert_eq!(started[0]["bus"], "kline");
    assert_eq!(started[0]["total"], 11);
    let rows = Collect::named(&events, "uds_ecu_result");
    assert_eq!(rows.len(), 5, "{events:?}");
    let engine = &rows[0]["row"];
    assert_eq!(engine["request"], 0x01);
    assert_eq!(engine["partNumber"], "036906034AM");
    assert_eq!(engine["bus"], "kline");
    // The ids an OBDLink gives the same unit (worker/uds_vag.rs).
    assert_eq!(engine["response"], 0x201);
    assert_eq!(engine["way"], "kwp1281");
    // The same code as on the page of the engine faults.
    assert_eq!(engine["dtcs"][0]["code"], "P0300");
    let abs = rows.iter().find(|r| r["row"]["request"] == 0x03).unwrap();
    assert_eq!(
        abs["row"]["kind"],
        caruspex_data::ecu_addresses::EcuKind::Brakes as i32
    );
    let end = Collect::named(&events, "uds_scan_finished");
    assert_eq!(end[0]["present"], 5);
    assert_eq!(end[0]["note"], "");
    // The pages that listen to both kinds of scan get the units once.
    for name in ["scan_started", "scan_ecu_result", "scan_finished"] {
        assert!(Collect::named(&events, name).is_empty(), "{name}");
    }
    assert_eq!(a2_changes(), 0, "a scan only reads");

    // The engine has the cable again and its values go on.
    assert!(!worker.kkl_cable_lent());
    worker.poll_tick();
    worker.send_waiting();
    let events = sink.take();
    assert!(!Collect::named(&events, "live_values").is_empty());
}

#[test]
fn a_kkl_cable_asks_the_units_an_earlier_search_found() {
    let known = |address: u32, bus: &str| KnownUnit {
        request: address,
        response: 0x200 + address,
        bus: bus.into(),
        baud: 9600,
    };
    let scan = |known: Vec<KnownUnit>, full: bool| {
        let (mut worker, sink) = a2_worker();
        sink.take();
        worker.handle(Job::ScanUds(UdsScan {
            known,
            full,
            ..UdsScan::default()
        }));
        let events = sink.take();
        let totals: Vec<u64> = Collect::named(&events, "uds_scan_started")
            .iter()
            .map(|e| e["total"].as_u64().unwrap())
            .collect();
        let end = Collect::named(&events, "uds_scan_finished")[0].clone();
        (totals, end["present"].clone(), end["left"].clone())
    };
    // One of them on CAN: the cable does not reach it.
    let two = vec![
        known(0x01, "kline"),
        known(0x03, "kline"),
        known(0x02, "tp20"),
    ];
    assert_eq!(
        scan(two.clone(), false),
        (vec![2], json!(2), json!("known"))
    );
    assert_eq!(scan(two, true), (vec![11], json!(5), json!("")));
    // None answers, so all are asked after all.
    let gone = vec![known(0x56, "kline")];
    assert_eq!(scan(gone, false), (vec![1, 11], json!(5), json!("")));
}

#[test]
fn clearing_all_units_over_the_kkl_connection_reads_the_engine_again() {
    let (mut worker, sink) = a2_worker();
    sink.take();
    // The simulated car refuses to clear, and so the engine has its fault.
    worker.handle(Job::ScanAllEcus {
        device: KKL_CONNECTION.into(),
        clear_attempts: 1,
    });
    let events = sink.take();
    assert!(a2_changes() > 0);
    assert!(Collect::named(&events, "memory_cleared").is_empty());
    assert_eq!(Collect::named(&events, "uds_scan_finished").len(), 1);
    assert!(Collect::named(&events, "scan_finished").is_empty());
    // The used car check counts them, like those an adapter finds.
    let units = worker.unit_faults.as_ref().expect("a search ran");
    assert!(units.values().any(|faults| !faults.is_empty()));

    // This one clears.
    for (address, engine) in [(0x01, 1), (0x15, 0)] {
        let mut car = ScanCar::new(&[address], &[], false);
        let fault = caruspex_protocols::Kwp1281Fault {
            code: 532,
            ..Default::default()
        };
        car.faults = [Ok(vec![fault]), Ok(vec![])].into();
        worker.kkl_units = Some(Default::default());
        worker.scan_vag_units(&mut car, 1);
        worker.kkl_units_done("", false);
        let events = sink.take();
        assert_eq!(Collect::named(&events, "memory_cleared").len(), engine);
        assert_eq!(Collect::named(&events, "faults").len(), 1, "{events:?}");
        let end = Collect::named(&events, "uds_scan_finished");
        assert_eq!(
            (&end[0]["present"], &end[0]["withFaults"]),
            (&json!(1), &json!(0))
        );
    }
}

/// The fuel row of the demo car after a few ticks, with a fuel curve.
fn fuel_row_with_curve(
    tag: &str,
    equation: &str,
    tables: std::collections::BTreeMap<String, Vec<[f64; 2]>>,
    extra_stages: Vec<crate::worker::own_values::WorkerChainStage>,
    trusted: Option<[f64; 2]>,
) -> serde_json::Value {
    use crate::calibration::store::{CollectorModes, CurveConfig, SensorRef, save_curve};
    use caruspex_record::{CustomPid, USER_KEY_BASE};

    let dir = std::env::temp_dir().join(format!("caruspex-top-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let custom_key = USER_KEY_BASE + 1;
    let cfg = CurveConfig {
        name: "fuel_level".into(),
        x: SensorRef {
            pack: "user".into(),
            header: String::new(),
            request: "012F".into(),
            name: "Custom Fuel".into(),
            unit: "V".into(),
        },
        rate: None,
        output_unit: "%".into(),
        trusted_range: trusted,
        monotonic: "increasing".into(),
        capacity: None,
        collectors: CollectorModes::default(),
        collect: false,
        raw_capture: false,
    };
    save_curve(&dir, "car-top", cfg).unwrap();
    let (mut worker, sink) = demo_worker();
    worker.calibration.borrow_mut().keep_in(Some(dir.clone()));
    worker.user_pids.lock().unwrap().push(CustomPid {
        key: custom_key,
        pack: "user".into(),
        name: "Custom Fuel".into(),
        request: "012F".into(),
        equation: equation.into(),
        unit: "%".into(),
        ..CustomPid::default()
    });
    let mut chains = std::collections::BTreeMap::new();
    if !extra_stages.is_empty() {
        chains.insert("pid:012F".to_string(), extra_stages);
    }
    worker.handle(Job::SetOwnValues(crate::worker::OwnValues {
        car: "car-top".into(),
        stand_ins: vec![crate::worker::own_values::StandIn {
            pid: 0x2F,
            key: custom_key,
            always: true,
            factor: 1.0,
            offset: 0.0,
            ..Default::default()
        }],
        lookup_tables: tables,
        chains,
        ..Default::default()
    }));
    worker.handle(Job::StartLive(vec![0x2F]));
    let _ = sink.take();
    for _ in 0..6 {
        worker.poll_tick();
    }
    let rows = Collect::live_rows(&sink.take());
    let row = rows
        .iter()
        .rev()
        .find(|r| r["pid"] == 0x2F)
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let _ = std::fs::remove_dir_all(&dir);
    row
}

#[test]
fn fuel_trusted_top_goes_through_the_curve_of_the_reading() {
    let mut tables = std::collections::BTreeMap::new();
    // The table has another name than the curve: 0.5 V = 0 %, 4.5 V = 90 %.
    tables.insert("sender".into(), vec![[0.5, 0.0], [4.5, 90.0]]);
    let row = fuel_row_with_curve(
        "curve",
        "INTERP(A*5/255:'sender')",
        tables,
        vec![],
        Some([0.5, 4.5]),
    );
    assert_eq!(row["trustedTop"].as_f64(), Some(90.0), "{row}");
    assert!(row["uncalibrated"].is_number(), "{row}");
}

#[test]
fn fuel_trusted_top_goes_through_later_chain_stages() {
    let mut tables = std::collections::BTreeMap::new();
    tables.insert("sender".into(), vec![[0.5, 0.0], [4.5, 90.0]]);
    let half = crate::worker::own_values::WorkerChainStage {
        id: "half".into(),
        formula: "INPUT()/2".into(),
        ..Default::default()
    };
    let row = fuel_row_with_curve(
        "stage",
        "INTERP(A*5/255:'sender')",
        tables,
        vec![half],
        Some([0.5, 4.5]),
    );
    assert_eq!(row["trustedTop"].as_f64(), Some(45.0), "{row}");
}

#[test]
fn fuel_trusted_top_is_absent_when_the_path_cannot_be_worked_out_at_the_top() {
    let mut tables = std::collections::BTreeMap::new();
    tables.insert("sender".into(), vec![[0.5, 0.0], [4.5, 90.0]]);
    // An average over time after the curve: its result at the top depends on
    // the readings before, so no top is sent.
    let average = crate::worker::own_values::WorkerChainStage {
        id: "avg".into(),
        formula: "AVG(INPUT():5)".into(),
        ..Default::default()
    };
    let row = fuel_row_with_curve(
        "avg",
        "INTERP(A*5/255:'sender')",
        tables,
        vec![average],
        Some([0.5, 4.5]),
    );
    assert!(row["value"].is_number(), "{row}");
    assert!(row.get("trustedTop").is_none(), "{row}");

    // A missing table: the reading itself has no value, and no top is sent.
    let row = fuel_row_with_curve(
        "missing",
        "INTERP(A*5/255:'sender')",
        std::collections::BTreeMap::new(),
        vec![],
        Some([0.5, 4.5]),
    );
    assert!(row.is_null() || row.get("trustedTop").is_none(), "{row}");
}

#[test]
fn fuel_trusted_top_without_a_curve_is_the_top() {
    let row = fuel_row_with_curve(
        "plain",
        "A*100/255",
        std::collections::BTreeMap::new(),
        vec![],
        Some([5.0, 95.0]),
    );
    assert_eq!(row["trustedTop"].as_f64(), Some(95.0), "{row}");
}

#[test]
fn fuel_trusted_top_goes_through_an_equation_around_interp_and_an_inline_curve() {
    let mut tables = std::collections::BTreeMap::new();
    tables.insert("sender".into(), vec![[0.5, 0.0], [4.5, 90.0]]);
    // Before the curve: x + 10. At the top 4.5 that is x = -5.5? No: the
    // pre-curve value is the INTERP input plus 10, so top 14.5 means input 4.5.
    let row = fuel_row_with_curve(
        "around",
        "INTERP(A*5/255:'sender')+10",
        tables,
        vec![],
        Some([0.5, 14.5]),
    );
    let top = row["trustedTop"].as_f64().unwrap_or(f64::NAN);
    assert!((top - 100.0).abs() < 1e-6, "{row}");

    // Inline curve 0.5 V = 0 %, 4.5 V = 80 %.
    let row = fuel_row_with_curve(
        "inline",
        "INTERP(A*5/255:0.5=0:4.5=80)",
        std::collections::BTreeMap::new(),
        vec![],
        Some([0.5, 4.5]),
    );
    let top = row["trustedTop"].as_f64().unwrap_or(f64::NAN);
    assert!((top - 80.0).abs() < 1e-6, "{row}");
}
