//! Tests for commit 3: the test harness, scripts, the \`demo_clock\` event,
//! processing-cost recording, and reproducibility.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use caruspex_demo::{
    AppProcessing, CostKind, CostProfile, DemoRunClock, DemoTiming, IdleMode, Pacing, Preset,
    SimLatency,
};
use serde_json::Value;

use super::demo_harness::{DemoClockRequest, SimControl};
use super::{Job, Sink, Worker, app_seconds};
use crate::demo_config::{DemoStartupConfig, DemoVehicleChoice};
use crate::rows::LiveRow;

#[derive(Default)]
struct CaptureSink {
    events: Mutex<Vec<(String, Value)>>,
    live_batches: Mutex<Vec<Vec<LiveRow>>>,
}

impl Sink for CaptureSink {
    fn emit(&self, event: &str, payload: Value) {
        self.events
            .lock()
            .unwrap()
            .push((event.to_string(), payload));
    }

    fn live_values(&self, rows: &[LiveRow]) {
        self.live_batches.lock().unwrap().push(rows.to_vec());
    }
}

/// The Rust harness in process: owns the worker, the clock and the
/// configured vehicle, and drives them directly.
struct DemoHarness {
    worker: Worker,
    sink: Arc<CaptureSink>,
    clock: DemoRunClock,
}

impl DemoHarness {
    fn new(vehicle: DemoVehicleChoice, timing: DemoTiming, script: Option<String>) -> Self {
        Self::with_debug(vehicle, timing, script, false)
    }

    fn with_debug(
        vehicle: DemoVehicleChoice,
        timing: DemoTiming,
        script: Option<String>,
        debug_clock_events: bool,
    ) -> Self {
        let sink = Arc::new(CaptureSink::default());
        let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        let clock = DemoRunClock::new(timing.clone(), app_seconds(), 1_700_000_000).unwrap();
        let cfg = DemoStartupConfig {
            vehicle,
            start_date_unix_secs: 1_700_000_000,
            timing,
            replay_pacing: None,
            script,
            record_costs: None,
            log_scheduling: false,
            debug_clock_events,
            connect_at_start: false,
        };
        worker.install_demo_clock(clock.clone(), cfg);
        Self {
            worker,
            sink,
            clock,
        }
    }

    fn request(
        &mut self,
        make: impl FnOnce(
            std::sync::mpsc::Sender<std::result::Result<Value, String>>,
        ) -> DemoClockRequest,
    ) -> std::result::Result<Value, String> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.worker.handle(Job::DemoClock(make(tx)));
        rx.recv().unwrap()
    }

    fn sim(&mut self, control: SimControl) -> std::result::Result<Value, String> {
        self.request(|reply| DemoClockRequest::Sim { control, reply })
    }

    fn events(&self, name: &str) -> Vec<Value> {
        self.sink
            .events
            .lock()
            .unwrap()
            .iter()
            .filter(|(e, _)| e == name)
            .map(|(_, v)| v.clone())
            .collect()
    }

    /// Readings as (stamp, pid, value), the sequence a reproducibility test
    /// compares.
    /// Readings as (run time, pid, value): the stamp minus the app-wide
    /// stamp at process start, rounded to microseconds.
    fn readings(&self) -> Vec<(i64, i32, f64)> {
        // The base itself, not sample minus run time: that subtraction rounds
        // differently depending on the run time at which it is computed.
        let base = self.clock.base_app_secs();
        self.sink
            .live_batches
            .lock()
            .unwrap()
            .iter()
            .flat_map(|b| {
                b.iter()
                    .map(|r| (((r.time - base) * 1e6).round() as i64, r.pid, r.value))
            })
            .collect()
    }
}

/// A file in the temporary directory of the system, which is the one given by
/// the environment of this computer. Removed when the test ends, together
/// with the event log that a script writes beside it.
struct TestFile(std::path::PathBuf);

impl TestFile {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        Self(std::env::temp_dir().join(format!("caruspex-{}-{n}-{name}", std::process::id())))
    }

    fn text(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TestFile {
    fn drop(&mut self) {
        let events = std::path::PathBuf::from(format!("{}.events.jsonl", self.0.display()));
        for path in [&self.0, &events] {
            match std::fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) if std::thread::panicking() => {
                    eprintln!("could not remove {}: {e}", path.display());
                }
                Err(e) => panic!("could not remove {}: {e}", path.display()),
            }
        }
    }
}

fn script_file(name: &str, text: &str) -> TestFile {
    let file = TestFile::new(name);
    std::fs::write(&file.0, text).unwrap();
    file
}

#[test]
fn harness_controls_clock_and_reports_state() {
    let mut h = DemoHarness::new(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::Realistic),
        None,
    );
    let state = h.request(DemoClockRequest::State).unwrap();
    assert_eq!(state["preset"], "realistic");
    assert_eq!(state["connected"], false);
    assert_eq!(state["rate"], 1.0);

    h.sim(SimControl::Connect { real_time: false }).unwrap();
    let state = h.request(DemoClockRequest::State).unwrap();
    assert_eq!(state["connected"], true);

    let state = h
        .request(|reply| DemoClockRequest::Speed {
            rate: "0.5".into(),
            reply,
        })
        .unwrap();
    assert_eq!(state["rate"], 0.5);
    for bad in ["0", "-1", "nan", "inf"] {
        let err = h
            .request(|reply| DemoClockRequest::Speed {
                rate: bad.into(),
                reply,
            })
            .unwrap_err();
        assert!(err.contains("rate"), "{bad}: {err}");
        assert_eq!(h.clock.timing().pacing, Pacing::Rate(0.5));
    }

    h.request(|reply| DemoClockRequest::Pause {
        paused: true,
        reply,
    })
    .unwrap();
    assert!(h.clock.is_paused());
    let before = h.clock.now_ns();
    h.request(DemoClockRequest::Step).unwrap();
    assert!(h.clock.now_ns() >= before);
    assert!(h.clock.is_paused(), "a step leaves the clock paused");
    h.request(|reply| DemoClockRequest::Pause {
        paused: false,
        reply,
    })
    .unwrap();
    assert!(!h.clock.is_paused());

    let before = h.clock.run_seconds();
    let jumped = h
        .request(|reply| DemoClockRequest::Jump {
            seconds: 30.0,
            reply,
        })
        .unwrap();
    assert!(jumped["run_time"].as_f64().unwrap() >= before + 30.0 - 1e-6);
    assert!(
        h.request(|reply| DemoClockRequest::Jump {
            seconds: -1.0,
            reply,
        })
        .is_err()
    );

    let target = h.clock.run_seconds() + 5.0;
    h.request(|reply| DemoClockRequest::FastForward {
        by_s: Some(5.0),
        to_s: None,
        reply,
    })
    .unwrap();
    assert!(h.clock.run_seconds() >= target - 1e-6);
    assert_eq!(h.clock.timing().pacing, Pacing::Rate(0.5));

    // Timing: preset first, then overrides.
    let state = h
        .request(|reply| DemoClockRequest::Timing {
            preset: Some("sequencing-only".into()),
            sim_latency: None,
            group_latency_ms: None,
            app_processing: None,
            idle: Some("skip".into()),
            rate: None,
            reply,
        })
        .unwrap();
    assert_eq!(state["sim_latency"], "none");
    assert_eq!(state["idle"], "skip");
    h.request(|reply| DemoClockRequest::Timing {
        preset: None,
        sim_latency: None,
        group_latency_ms: None,
        app_processing: None,
        idle: Some("paced".into()),
        rate: Some("1".into()),
        reply,
    })
    .unwrap();
    assert!(
        h.request(|reply| DemoClockRequest::Timing {
            preset: None,
            sim_latency: None,
            group_latency_ms: None,
            app_processing: None,
            idle: None,
            rate: Some("max".into()),
            reply,
        })
        .is_err(),
        "rate max with idle paced is rejected"
    );

    // Simulator controls.
    h.sim(SimControl::EngineOff(true)).unwrap();
    h.sim(SimControl::Volts(Some(12.2))).unwrap();
    let truth = h.sim(SimControl::GroundTruth).unwrap();
    assert!(truth.get("ground_truth").is_some());
    h.sim(SimControl::Disconnect).unwrap();
    assert_eq!(
        h.request(DemoClockRequest::State).unwrap()["connected"],
        false
    );
    // The clock stays controllable while disconnected.
    h.request(|reply| DemoClockRequest::Jump {
        seconds: 2.0,
        reply,
    })
    .unwrap();
    h.sim(SimControl::Connect { real_time: false }).unwrap();
    assert_eq!(
        h.request(DemoClockRequest::State).unwrap()["connected"],
        true
    );

    assert!(
        h.events("demo_clock").is_empty(),
        "demo_clock events are off by default"
    );
}

#[test]
fn panel_commands_pause_and_resume() {
    let mut h = DemoHarness::new(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::Realistic),
        None,
    );
    let s = h
        .request(|reply| DemoClockRequest::Panel { open: true, reply })
        .unwrap();
    assert_eq!(s["panel_open"], true);
    assert_eq!(s["paused"], true);
    // A harness resume while the panel is open does not start the clock.
    h.request(|reply| DemoClockRequest::Pause {
        paused: false,
        reply,
    })
    .unwrap();
    assert!(h.clock.is_paused());
    let s = h
        .request(|reply| DemoClockRequest::Panel { open: false, reply })
        .unwrap();
    assert_eq!(s["panel_open"], false);
    assert_eq!(s["paused"], false);
}

fn run_scripted(rate: Pacing, idle: IdleMode, name: &str) -> Vec<(i64, i32, f64)> {
    let script = script_file(
        name,
        r#"[
          {"connect": true},
          {"start_live": [12, 13, 5]},
          {"at_s": 4, "set_rate": 2},
          {"at_s": 6, "set_engine_off": true},
          {"at_s": 8, "fast_forward_by": 3},
          {"at_s": 12, "disconnect": true}
        ]"#,
    );
    let timing = DemoTiming {
        preset: None,
        sim_latency: SimLatency::PerItem,
        group_latency_ms: None,
        app_processing: AppProcessing::Encoded,
        idle,
        pacing: rate,
        cost_profile: Some(CostProfile::constant_ms(2.0).unwrap()),
    };
    let mut h = DemoHarness::with_debug(
        DemoVehicleChoice::Builtin,
        timing,
        Some(script.text()),
        true,
    );
    h.clock.set_scheduling_log(true);
    h.clock.set_scheduling_log_stderr(false);
    // Drive the run: step from event to event until nothing is scheduled or past 13 s.
    let mut guard = 0;
    while h.clock.run_seconds() < 13.0 && guard < 5000 {
        if h.worker.next_demo_deadline_ns().is_none() {
            break;
        }
        h.worker.step_demo_clock().unwrap();
        guard += 1;
    }
    assert!(
        !h.clock.scheduling_log().is_empty(),
        "scheduling log recorded entries"
    );
    assert!(guard < 5000, "script run did not finish");
    let script_events = h.events("demo_script_event");
    assert!(
        script_events.len() >= 6,
        "script commands are logged: {script_events:?}"
    );
    for e in &script_events {
        assert!(e.get("error").is_none(), "script error: {e}");
    }
    h.readings()
}

#[test]
fn same_script_gives_identical_events_at_every_rate_and_idle() {
    let a = run_scripted(Pacing::Max, IdleMode::Skip, "demo-clock-c3-script-a.json");
    let b = run_scripted(
        Pacing::Rate(1.0),
        IdleMode::Skip,
        "demo-clock-c3-script-b.json",
    );
    let c = run_scripted(
        Pacing::Rate(1.0),
        IdleMode::Paced,
        "demo-clock-c3-script-c.json",
    );
    assert!(!a.is_empty(), "the scripted run produced readings");
    assert_eq!(a, b, "rate max and rate 1 give the same readings");
    assert_eq!(a, c, "idle skip and idle paced give the same readings");
}

#[test]
fn jump_skips_script_commands_inside_the_span() {
    let script = script_file(
        "demo-clock-c3-jump.json",
        r#"[{"at_s": 5, "set_engine_off": true}, {"at_s": 20, "set_engine_off": false}]"#,
    );
    let mut h = DemoHarness::with_debug(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::SequencingOnly),
        Some(script.text()),
        true,
    );
    h.worker.jump_demo_clock(10.0).unwrap();
    let events = h.events("demo_script_event");
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(events[0]["command"].get("skipped_by_jump").is_some());
}

#[test]
fn recorded_costs_can_be_reused_as_a_profile() {
    let file = TestFile::new("demo-clock-c3-costs.json");
    let path = file.0.clone();
    let sink = Arc::new(CaptureSink::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    let mut timing = DemoTiming::preset(Preset::Measure);
    timing.pacing = Pacing::Max;
    let clock = DemoRunClock::new(timing.clone(), app_seconds(), 1_700_000_000).unwrap();
    let cfg = DemoStartupConfig {
        vehicle: DemoVehicleChoice::Builtin,
        start_date_unix_secs: 1_700_000_000,
        timing,
        replay_pacing: None,
        script: None,
        record_costs: Some(path.to_string_lossy().into_owned()),
        log_scheduling: false,
        debug_clock_events: false,
        connect_at_start: false,
    };
    worker.install_demo_clock(clock.clone(), cfg);
    worker.handle(Job::OpenDemo);
    worker.handle(Job::StartLive(vec![0x0C, 0x0D]));
    for _ in 0..3 {
        worker.step_demo_clock().unwrap();
    }
    worker.finish_real_processing();
    let text = std::fs::read_to_string(&path).expect("cost file written");
    let profile: caruspex_demo::CostProfile = serde_json::from_str(&text).unwrap();
    assert!(profile.cost_for(CostKind::ProcessPollRound).is_ok());
    let _ = SimLatency::PerItem;
}

#[test]
fn test_files_are_separate_and_removed_afterwards() {
    let a = script_file("demo-clock-same-name.json", "a");
    let b = script_file("demo-clock-same-name.json", "b");
    assert_ne!(a.0, b.0);
    assert_eq!(a.0.parent(), Some(std::env::temp_dir().as_path()));
    assert_eq!(std::fs::read_to_string(&a.0).unwrap(), "a");
    assert_eq!(std::fs::read_to_string(&b.0).unwrap(), "b");
    let path = a.0.clone();
    let events = std::path::PathBuf::from(format!("{}.events.jsonl", path.display()));
    std::fs::write(&events, "events").unwrap();
    drop(a);
    assert!(!path.exists());
    assert!(!events.exists());
    assert!(b.0.exists());
}

/// Runs the worker loop through an idle stretch of three scheduled times and
/// returns the clock events written during it.
fn clock_events_of_idle_stretch(debug: bool) -> Vec<Value> {
    let file = script_file(
        "demo-clock-idle-events.json",
        r#"[
          {"at_s": 1, "set_rate": 1},
          {"at_s": 2, "set_rate": 1},
          {"at_s": 3, "pause": true}
        ]"#,
    );
    let mut timing = DemoTiming::preset(Preset::Measure);
    timing.app_processing = AppProcessing::Zero;
    let mut h = DemoHarness::with_debug(
        DemoVehicleChoice::Builtin,
        timing,
        Some(file.text()),
        debug,
    );
    if debug {
        h.worker.demo_config.as_mut().unwrap().debug_clock_events = true;
    } else {
        assert!(!h.worker.demo_config.as_ref().unwrap().debug_clock_events);
    }
    assert!(h.events("demo_clock_error").is_empty());
    h.sink.events.lock().unwrap().clear();

    let sink = h.sink.clone();
    let clock = h.clock.clone();
    let script_events = || {
        sink.events
            .lock()
            .unwrap()
            .iter()
            .filter(|(e, _)| e == "demo_script_event")
            .count()
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = h.worker;
    let thread = std::thread::spawn(move || worker.run(rx));
    let started = std::time::Instant::now();
    while !clock.is_paused()
        && started.elapsed() < std::time::Duration::from_secs(10)
    {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // Ask for the state: a barrier after the last idle skip, and a read that
    // must return the current state in either mode.
    let (reply, answer) = std::sync::mpsc::channel();
    tx.send(Job::DemoClock(DemoClockRequest::State(reply)))
        .unwrap();
    let state = answer
        .recv_timeout(std::time::Duration::from_secs(10))
        .unwrap()
        .unwrap();
    tx.send(Job::Shutdown).unwrap();
    thread.join().unwrap();

    if debug {
        assert_eq!(script_events(), 3, "the idle stretch reached every time");
    } else {
        assert_eq!(
            script_events(),
            0,
            "script events are a detailed log and stay off outside debugging mode"
        );
    }
    assert_eq!(state["paused"], true);
    assert!(state["run_time"].as_f64().unwrap() >= 3.0);
    sink.events
        .lock()
        .unwrap()
        .iter()
        .filter(|(e, _)| e == "demo_clock")
        .map(|(_, v)| v.clone())
        .collect()
}

#[test]
fn idle_stretch_writes_no_clock_events_by_default() {
    let events = clock_events_of_idle_stretch(false);
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn idle_stretch_writes_clock_events_in_clock_debugging_mode() {
    let events = clock_events_of_idle_stretch(true);
    let times: Vec<f64> = events
        .iter()
        .map(|e| e["run_time"].as_f64().expect("run_time"))
        .collect();
    assert!(times.len() >= 3, "{events:?}");
    // A real clock does not report a scheduled point before its run time,
    // and the reported time can be a little after it.
    assert!(times.iter().all(|t| *t >= 1.0), "{events:?}");
    assert!(times.windows(2).all(|w| w[0] <= w[1]), "{events:?}");
    for mark in [1.0, 2.0, 3.0] {
        assert!(
            times.iter().any(|t| *t >= mark && *t < mark + 0.5),
            "no clock event at or just after {mark}: {events:?}"
        );
    }
    assert!(times.iter().any(|t| *t >= 3.0), "{events:?}");
}

#[test]
fn script_event_log_is_appended_only_in_debugging_mode() {
    let file = script_file(
        "demo-clock-script-event-log.json",
        r#"[
          {"at_s": 1, "set_rate": 1},
          {"at_s": 2, "set_rate": 1}
        ]"#,
    );
    let events_path = std::path::PathBuf::from(format!("{}.events.jsonl", file.0.display()));
    std::fs::write(&events_path, "old run\n").unwrap();
    let timing = DemoTiming::preset(Preset::Measure);
    let mut off = DemoHarness::new(
        DemoVehicleChoice::Builtin,
        timing.clone(),
        Some(file.text()),
    );
    off.worker.jump_demo_clock(3.0).unwrap();
    assert!(off.events("demo_script_event").is_empty());
    assert_eq!(std::fs::read_to_string(&events_path).unwrap(), "old run\n");

    let mut on = DemoHarness::with_debug(
        DemoVehicleChoice::Builtin,
        timing,
        Some(file.text()),
        true,
    );
    on.worker.jump_demo_clock(3.0).unwrap();
    let logged = on.events("demo_script_event");
    assert_eq!(logged.len(), 2, "{logged:?}");
    let text = std::fs::read_to_string(&events_path).unwrap();
    assert!(!text.contains("old run"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}
