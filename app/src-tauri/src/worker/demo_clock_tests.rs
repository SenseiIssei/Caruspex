//! Tests for Commit 1: virtual clock core, scheduler, startup, connections,
//! timing settings, presets, fast forward, jump, and pause.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use caruspex_demo::{
    AppProcessing, CostProfile, DemoRunClock, DemoTiming, IdleMode, Pacing, Preset, VehiclePack,
};
use serde_json::Value;

use super::{Job, Sink, Worker, app_seconds};
use crate::demo_config::{DemoStartupConfig, DemoVehicleChoice};
use crate::rows::LiveRow;

#[derive(Default)]
struct CaptureSink {
    events: Mutex<Vec<(String, Value)>>,
    live_batches: Mutex<Vec<Vec<LiveRow>>>,
}

impl CaptureSink {
    fn take_batches(&self) -> Vec<Vec<LiveRow>> {
        std::mem::take(&mut *self.live_batches.lock().unwrap())
    }

    fn has_event(&self, name: &str) -> bool {
        self.events.lock().unwrap().iter().any(|(e, _)| e == name)
    }

    fn last_error(&self) -> Option<String> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|(e, _)| e == "connect_failed" || e == "error" || e == "failed")
            .and_then(|(_, v)| {
                v.get("error")
                    .or_else(|| v.get("message"))
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    }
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

fn demo_worker(
    vehicle: DemoVehicleChoice,
    timing: DemoTiming,
) -> (Worker, Arc<CaptureSink>, DemoRunClock) {
    let sink = Arc::new(CaptureSink::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    let clock = DemoRunClock::new(timing.clone(), app_seconds(), 1_700_000_000).unwrap();
    let cfg = DemoStartupConfig {
        vehicle,
        start_date_unix_secs: 1_700_000_000,
        timing,
        replay_pacing: None,
        script: None,
        record_costs: None,
        log_scheduling: false,
        debug_clock_events: false,
        connect_at_start: false,
    };
    worker.install_demo_clock(clock.clone(), cfg);
    (worker, sink, clock)
}

#[test]
fn real_hardware_jobs_are_rejected_under_demo_clock() {
    let (mut worker, sink, _clock) = demo_worker(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::SequencingOnly),
    );
    for job in [
        Job::OpenSerial {
            device: "/dev/ttyUSB0".into(),
            baud: 0,
            protocol_order: "6".into(),
        },
        Job::OpenTcp {
            host: "127.0.0.1".into(),
            port: 35000,
            protocol_order: "6".into(),
        },
        Job::OpenEnet {
            host: "169.254.0.1".into(),
        },
        Job::OpenCan {
            spec: "socketcan:can0".into(),
        },
        Job::OpenBle {
            id: "00:11:22:33:44:55".into(),
            name: String::new(),
            kinds: 3,
            confirmed: true,
            protocol_order: "6".into(),
        },
    ] {
        sink.events.lock().unwrap().clear();
        worker.handle(job);
        let msg = sink.last_error().expect("expected connect_failed error");
        assert!(
            msg.contains("--demo-clock"),
            "unexpected error message: {msg}"
        );
    }
}

#[test]
fn collapsed_timestamps_none_and_grouped_emit_one_batch_with_shared_stamp() {
    // 1. SimLatency::None: 0 run time per poll round, one live_values event.
    let (mut worker, sink, clock) = demo_worker(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::SequencingOnly),
    );
    worker.handle(Job::OpenDemo);
    assert!(sink.has_event("connected"));
    worker.handle(Job::StartLive(vec![0x0C, 0x0D, 0x05]));
    let before_ns = clock.now_ns();
    sink.take_batches();
    worker.poll_tick();
    let after_ns = clock.now_ns();
    assert_eq!(after_ns, before_ns, "SimLatency::None adds no run time");
    let batches = sink.take_batches();
    assert_eq!(
        batches.len(),
        1,
        "one live_values event per collapsed round"
    );
    assert!(batches[0].len() >= 2, "multiple readings in the round");
    let first_t = batches[0][0].time;
    assert!(
        batches[0].iter().all(|r| r.time == first_t),
        "all readings in collapsed round share one timestamp"
    );

    // 2. SimLatency::Grouped with explicit group_latency_ms = 25 ms.
    let mut grouped = DemoTiming::preset(Preset::Collapsed);
    grouped.group_latency_ms = Some(25.0);
    let (mut worker2, sink2, clock2) = demo_worker(DemoVehicleChoice::Builtin, grouped);
    worker2.handle(Job::OpenDemo);
    worker2.handle(Job::StartLive(vec![0x0C, 0x0D, 0x05]));
    let before2 = clock2.now_ns();
    sink2.take_batches();
    worker2.poll_tick();
    let after2 = clock2.now_ns();
    assert_eq!(
        after2 - before2,
        25_000_000,
        "SimLatency::Grouped charges one group latency per poll round"
    );
    let batches2 = sink2.take_batches();
    assert_eq!(batches2.len(), 1);
    let first_t2 = batches2[0][0].time;
    assert!(batches2[0].iter().all(|r| r.time == first_t2));
}

#[test]
fn encoded_app_processing_charges_once_per_collapsed_round() {
    let mut timing = DemoTiming::preset(Preset::Collapsed);
    timing.group_latency_ms = Some(10.0);
    timing.app_processing = AppProcessing::Encoded;
    timing.cost_profile = Some(CostProfile::Separate {
        decode_response_ns: 1_000_000,
        process_reading_ns: 2_000_000,
        process_poll_round_ns: Some(5_000_000),
        handle_timer_ns: 500_000,
    });
    let (mut worker, sink, clock) = demo_worker(DemoVehicleChoice::Builtin, timing);
    worker.handle(Job::OpenDemo);
    worker.handle(Job::StartLive(vec![0x0C, 0x0D, 0x05]));
    sink.take_batches();
    let before = clock.now_ns();
    worker.poll_tick();
    let after = clock.now_ns();
    // 10 ms group latency + 5 ms poll-round processing = 15 ms total.
    assert_eq!(after - before, 15_000_000);
    let batches = sink.take_batches();
    assert_eq!(batches.len(), 1);
    // Readings keep the poll round timestamp (before processing cost).
    let expected_round_s = clock.snapshot().sample_seconds - 0.005;
    assert!((batches[0][0].time - expected_round_s).abs() < 1e-6);
}

#[test]
fn per_item_latency_advances_run_time_and_rejects_backwards_explicit_timestamp() {
    let (mut worker, _sink, clock) = demo_worker(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::DetailedInstant),
    );
    worker.handle(Job::OpenDemo);
    let before = clock.now_ns();
    worker.handle(Job::StartLive(vec![0x0C, 0x0D]));
    worker.poll_tick();
    let after = clock.now_ns();
    assert!(
        after > before,
        "SimLatency::PerItem advances run time by simulated adapter latency"
    );

    // Backwards explicit timestamp is rejected.
    let veh = worker.demo_vehicle.as_ref().unwrap();
    let cur_s = clock.run_seconds();
    assert!(veh.push_explicit_timestamp_s(cur_s - 0.001).is_err());
    assert!(veh.push_explicit_timestamp_s(f64::NAN).is_err());
}

#[test]
fn refuel_and_disconnect_retains_vehicle_state_across_disconnect() {
    let pack = VehiclePack::load("refuel-and-disconnect").unwrap();
    let (mut worker, sink, clock) = demo_worker(
        DemoVehicleChoice::Pack {
            source: "refuel-and-disconnect".into(),
            pack,
            seed: 7,
            display_name: "Refuel and disconnect".into(),
        },
        DemoTiming::preset(Preset::SequencingOnly),
    );
    worker.handle(Job::OpenDemo);
    assert!(sink.has_event("connected"));
    worker.handle(Job::StartLive(vec![0x2F]));
    let req_before = worker.demo_vehicle.as_ref().unwrap().request_count();
    assert!(req_before > 0);

    // Fast forward to 299 s: still connected, fuel below 50%.
    worker.fast_forward_demo_clock_to(299_000_000_000).unwrap();
    assert!(worker.elm.connected());
    let fuel_before = worker
        .demo_vehicle
        .as_ref()
        .unwrap()
        .ground_truth(clock.run_seconds())["fuel"];
    assert!(
        fuel_before < 50.0,
        "expected fuel < 50 before refuel, got {fuel_before}"
    );

    // Fast forward to 301 s: pack disconnects at 300 s!
    worker.fast_forward_demo_clock_to(301_000_000_000).unwrap();
    assert!(!worker.elm.connected(), "pack should disconnect at 300 s");

    // While disconnected, fast forward past 600 s (refuel step at 600 s).
    worker.fast_forward_demo_clock_to(610_000_000_000).unwrap();
    assert!(!worker.elm.connected());

    // Reconnect: attaches to retained vehicle (request_count preserved, fuel ~95%).
    let req_at_reconn = worker.demo_vehicle.as_ref().unwrap().request_count();
    assert!(req_at_reconn >= req_before);
    worker.handle(Job::OpenDemo);
    assert!(worker.elm.connected());
    assert!(worker.demo_vehicle.as_ref().unwrap().request_count() > req_at_reconn);
    let fuel_after = worker
        .demo_vehicle
        .as_ref()
        .unwrap()
        .ground_truth(clock.run_seconds())["fuel"];
    assert!(
        fuel_after > 90.0,
        "expected refueled ~95% after 600 s, got {fuel_after}"
    );
}

#[test]
fn pause_while_connected_and_while_disconnected_keeps_clock_still() {
    let pack = VehiclePack::load("refuel-and-disconnect").unwrap();
    let (mut worker, _sink, clock) = demo_worker(
        DemoVehicleChoice::Pack {
            source: "refuel-and-disconnect".into(),
            pack,
            seed: 7,
            display_name: "Refuel and disconnect".into(),
        },
        DemoTiming::preset(Preset::Realistic),
    );
    worker.handle(Job::OpenDemo);
    worker.jump_demo_clock(299.0).unwrap();
    clock.pause().unwrap();
    let paused_at = clock.now_ns();
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(clock.now_ns(), paused_at);
    assert!(worker.elm.connected());

    // User disconnects while paused: clock stays paused while disconnected and
    // after connecting again until resumed.
    worker.handle(Job::Close);
    assert!(!worker.elm.connected());
    assert!(clock.is_paused());
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(clock.now_ns(), paused_at);

    worker.handle(Job::OpenDemo);
    assert!(worker.elm.connected());
    assert!(clock.is_paused());

    clock.resume().unwrap();
    assert!(!clock.is_paused());
}

#[test]
fn jump_fires_expired_timers_and_fast_forward_restores_settings() {
    let mut timing = DemoTiming::preset(Preset::Realistic);
    timing.pacing = Pacing::Rate(0.5);
    timing.idle = IdleMode::Paced;
    let (mut worker, sink, clock) = demo_worker(DemoVehicleChoice::Builtin, timing);
    worker.handle(Job::OpenDemo);
    worker.handle(Job::StartLive(vec![0x0C]));
    sink.take_batches();

    // Jump 10 s: poll timer expires and fires on arrival.
    worker.jump_demo_clock(10.0).unwrap();
    assert!(clock.run_seconds() >= 10.0);
    assert!(!sink.take_batches().is_empty());

    // Fast forward by 5 s: restores previous rate (0.5) and idle (paced).
    let target = clock.fast_forward_by_target(5.0).unwrap();
    worker.fast_forward_demo_clock_to(target).unwrap();
    assert_eq!(clock.timing().pacing, Pacing::Rate(0.5));
    assert_eq!(clock.timing().idle, IdleMode::Paced);
}

fn write_test_recording(
    name: &str,
    events: &[caruspex_record::RecordedEvent],
) -> std::path::PathBuf {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "caruspex-demo-clock-{name}-{}.jsonl",
        std::process::id()
    ));
    let rec = caruspex_record::Recording {
        events: events.to_vec(),
        ..caruspex_record::Recording::default()
    };
    std::fs::write(&path, caruspex_record::write_recording(&rec)).unwrap();
    path
}

fn obd_replay_events() -> Vec<caruspex_record::RecordedEvent> {
    use caruspex_record::{RecordedDirection as D, RecordedEvent as E};
    vec![
        E {
            t: 0.0,
            direction: D::Tx,
            data: b"ATZ\r".to_vec(),
        },
        E {
            t: 0.0,
            direction: D::Rx,
            data: b"ELM327 v1.5\r\r>".to_vec(),
        },
        E {
            t: 0.0,
            direction: D::Tx,
            data: b"0100\r".to_vec(),
        },
        E {
            t: 0.0,
            direction: D::Rx,
            data: b"41 00 BE 1F A8 13\r\r>".to_vec(),
        },
        E {
            t: 0.0,
            direction: D::Tx,
            data: b"010C\r".to_vec(),
        },
        E {
            t: 0.5,
            direction: D::Rx,
            data: b"41 0C 0B B8\r\r>".to_vec(),
        }, // 750 rpm
        E {
            t: 1.5,
            direction: D::Tx,
            data: b"010C\r".to_vec(),
        },
        E {
            t: 2.0,
            direction: D::Rx,
            data: b"41 0C 17 70\r\r>".to_vec(),
        }, // 1500 rpm
    ]
}

fn replay_timing(real_time: bool) -> DemoTiming {
    DemoTiming {
        preset: None,
        sim_latency: caruspex_demo::SimLatency::None,
        group_latency_ms: None,
        app_processing: AppProcessing::Zero,
        idle: if real_time {
            IdleMode::Paced
        } else {
            IdleMode::Skip
        },
        pacing: if real_time {
            Pacing::Rate(1.0)
        } else {
            Pacing::Max
        },
        cost_profile: None,
    }
}

#[test]
fn recording_playback_fast_forward_jump_looping_and_rejections() {
    let path = write_test_recording("ff-jump", &obd_replay_events());
    let path_str = path.to_str().unwrap().to_string();
    let (mut worker, sink, clock) = demo_worker(
        DemoVehicleChoice::Replay {
            path: path_str.clone(),
            display_name: "ff-jump.jsonl".into(),
        },
        replay_timing(false),
    );
    worker.handle(Job::OpenDemo);
    assert!(worker.elm.connected());
    assert_eq!(worker.demo_replay_pass(), Some(1));

    // Reject opening a different recording in --demo-clock mode.
    worker.handle(Job::OpenReplay {
        path: "/nonexistent/other.jsonl".into(),
        real_time: false,
        protocol_order: "6".into(),
    });
    assert!(sink.last_error().is_some());

    // Start polling RPM (0x0C).
    worker.handle(Job::StartLive(vec![0x0C]));
    sink.take_batches();

    // Fast forward to 2.5 s: runs polls in order and enters pass 2.
    let target = caruspex_demo::secs_to_ns(2.5).unwrap();
    worker.fast_forward_demo_clock_to(target).unwrap();
    assert_eq!(clock.now_ns(), target);
    assert_eq!(worker.demo_replay_pass(), Some(2));
    let batches = sink.take_batches();
    assert!(!batches.is_empty());
    let rpms: Vec<f64> = batches
        .iter()
        .flatten()
        .filter(|r| r.pid == 0x0C)
        .map(|r| r.value)
        .collect();
    assert!(rpms.contains(&750.0) || rpms.contains(&1500.0));
    // Timestamps are non-decreasing across pass wrap.
    let times: Vec<f64> = batches.iter().flatten().map(|r| r.time).collect();
    assert!(times.windows(2).all(|w| w[1] >= w[0]));

    // Fast forward to an earlier time and negative jump are rejected without
    // changing the clock or pass.
    let before_ns = clock.now_ns();
    assert!(worker.fast_forward_demo_clock_to(before_ns - 1).is_err());
    assert!(worker.jump_demo_clock(-1.0).is_err());
    assert!(clock.set_rate(Pacing::Rate(0.0)).is_err());
    assert!(clock.set_rate(Pacing::Rate(-2.0)).is_err());
    assert_eq!(clock.now_ns(), before_ns);
    assert_eq!(worker.demo_replay_pass(), Some(2));

    // Jump forward by 2.0 s (to 4.5 s, pass 3): no readings from the skipped
    // span, and the arrival poll gets the latest answer at arrival time.
    sink.take_batches();
    worker.jump_demo_clock(2.0).unwrap();
    assert_eq!(worker.demo_replay_pass(), Some(3));
    let jump_batches = sink.take_batches();
    assert_eq!(jump_batches.len(), 1);

    let _ = std::fs::remove_file(&path);
}

#[test]
fn recording_playback_disconnect_while_running_and_while_paused() {
    let path = write_test_recording("disconnect", &obd_replay_events());
    let path_str = path.to_str().unwrap().to_string();
    let (mut worker, _sink, clock) = demo_worker(
        DemoVehicleChoice::Replay {
            path: path_str,
            display_name: "disconnect.jsonl".into(),
        },
        replay_timing(true),
    );
    worker.handle(Job::OpenDemo);
    assert!(worker.elm.connected());

    // Disconnect while running: clock keeps running and recording keeps
    // moving along its timeline; reconnecting attaches at current position.
    worker.handle(Job::Close);
    assert!(!worker.elm.connected());
    worker.jump_demo_clock(2.5).unwrap();
    assert_eq!(worker.demo_replay_pass(), Some(2));

    // Changing rate preserves run time, pass and pause state.
    let at_ns = clock.now_ns();
    clock.set_rate(Pacing::Rate(0.5)).unwrap();
    assert_eq!(worker.demo_replay_pass(), Some(2));
    assert!(clock.now_ns() >= at_ns);

    worker.handle(Job::OpenDemo);
    assert!(worker.elm.connected());
    assert_eq!(worker.demo_replay_pass(), Some(2));

    // Pause and disconnect: clock stays paused while disconnected and after
    // connecting again.
    clock.pause().unwrap();
    let paused_ns = clock.now_ns();
    worker.handle(Job::Close);
    assert!(!worker.elm.connected());
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(clock.now_ns(), paused_ns);

    worker.handle(Job::OpenDemo);
    assert!(worker.elm.connected());
    assert!(clock.is_paused());
    assert_eq!(clock.now_ns(), paused_ns);

    let _ = std::fs::remove_file(&path);
}

fn rpm_series(batches: &[Vec<LiveRow>]) -> Vec<(f64, f64)> {
    batches
        .iter()
        .flatten()
        .filter(|r| r.pid == 0x0C)
        .map(|r| (r.time, r.value))
        .collect()
}

fn replay_worker(
    name: &str,
    real_time: bool,
) -> (Worker, Arc<CaptureSink>, DemoRunClock, std::path::PathBuf) {
    let path = write_test_recording(name, &obd_replay_events());
    let (worker, sink, clock) = demo_worker(
        DemoVehicleChoice::Replay {
            path: path.to_str().unwrap().to_string(),
            display_name: format!("{name}.jsonl"),
        },
        replay_timing(real_time),
    );
    (worker, sink, clock, path)
}

/// Polls every 20 ms from just after `from_s` up to and including `to_s` by
/// fast forward, and returns the RPM readings with their run time in seconds.
fn replay_polls_between(
    worker: &mut Worker,
    sink: &CaptureSink,
    clock: &DemoRunClock,
    from_s: f64,
    to_s: f64,
) -> Vec<(f64, f64)> {
    let base = clock.snapshot().sample_seconds - clock.run_seconds();
    sink.take_batches();
    let mut t = from_s;
    while t < to_s - 1e-9 {
        t = (t + 0.02).min(to_s);
        worker
            .fast_forward_demo_clock_to(caruspex_demo::secs_to_ns(t).unwrap())
            .unwrap();
    }
    rpm_series(&sink.take_batches())
        .into_iter()
        .map(|(time, v)| (((time - base) * 1000.0).round() / 1000.0, v))
        .collect()
}

#[test]
fn recording_playback_fast_forward_runs_polls_in_recorded_order_across_passes() {
    let (mut worker, sink, clock, path) = replay_worker("order", false);
    worker.handle(Job::OpenDemo);
    assert!(worker.elm.connected());
    worker.handle(Job::StartLive(vec![0x0C]));
    let polls = replay_polls_between(&mut worker, &sink, &clock, 0.5, 4.6);
    assert!(!polls.is_empty());
    assert!(polls.windows(2).all(|w| w[1].0 >= w[0].0), "{polls:?}");
    // Duration 2 s. Latest answer reached: 750 rpm from 0.5 s to 2 s, the
    // previous pass's 1500 rpm from 2 s until 2.5 s, then 750 rpm again.
    for (t, rpm) in &polls {
        let pos = t % 2.0;
        let expected = if *t >= 2.0 && pos < 0.5 - 1e-9 {
            1500.0
        } else {
            750.0
        };
        // A poll exactly at an answer time may fall on either side by rounding.
        if (pos - 0.5).abs() > 1e-6 && pos > 1e-6 {
            assert_eq!(*rpm, expected, "at run time {t}: {polls:?}");
        }
    }
    assert!(polls.iter().any(|(_, r)| *r == 1500.0), "{polls:?}");
    assert!(polls.iter().any(|(t, _)| *t > 2.0), "{polls:?}");
    assert_eq!(worker.demo_replay_pass(), Some(3));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn recording_playback_jump_delivers_nothing_from_the_skipped_span() {
    let (mut worker, sink, clock, path) = replay_worker("jump", false);
    worker.handle(Job::OpenDemo);
    worker.handle(Job::StartLive(vec![0x0C]));
    let before = replay_polls_between(&mut worker, &sink, &clock, 0.5, 1.0);
    assert!(before.iter().all(|(_, r)| *r == 750.0), "{before:?}");

    // Jump from 1.0 s to 2.2 s: nothing is polled during the span, and the
    // poll on arrival gets the latest answer there (1500 rpm, pass 2).
    sink.take_batches();
    worker.jump_demo_clock(1.2).unwrap();
    assert!((clock.run_seconds() - 2.2).abs() < 1e-6);
    let arrived = rpm_series(&sink.take_batches());
    assert!(!arrived.is_empty());
    assert!(arrived.iter().all(|(_, r)| *r == 1500.0), "{arrived:?}");
    assert_eq!(worker.demo_replay_pass(), Some(2));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn recording_playback_rates_keep_position_and_pause_delivers_nothing() {
    let (mut worker, sink, clock, path) = replay_worker("rates", true);
    worker.handle(Job::OpenDemo);
    worker.handle(Job::StartLive(vec![0x0C]));
    worker
        .fast_forward_demo_clock_to(caruspex_demo::secs_to_ns(2.2).unwrap())
        .unwrap();
    let at = clock.now_ns();
    let pass = worker.demo_replay_pass();
    assert_eq!(pass, Some(2));
    for rate in [0.25, 0.5, 1.0, 10.0] {
        clock.set_rate(Pacing::Rate(rate)).unwrap();
        assert_eq!(clock.timing().pacing, Pacing::Rate(rate));
        assert!(clock.now_ns() >= at);
        assert_eq!(worker.demo_replay_pass(), pass);
        assert!(!clock.is_paused());
    }
    clock.set_rate(Pacing::Rate(1.0)).unwrap();
    assert!(clock.set_rate(Pacing::Rate(f64::NAN)).is_err());
    assert!(clock.set_rate(Pacing::Rate(f64::INFINITY)).is_err());
    assert_eq!(clock.timing().pacing, Pacing::Rate(1.0));

    // Paused playback delivers no answers and fires no poll timer.
    clock.pause().unwrap();
    let paused_at = clock.now_ns();
    sink.take_batches();
    std::thread::sleep(Duration::from_millis(60));
    worker.run_due_timers();
    assert!(sink.take_batches().is_empty());
    assert_eq!(clock.now_ns(), paused_at);
    assert!(clock.is_paused());
    clock.set_rate(Pacing::Rate(2.0)).unwrap();
    assert!(clock.is_paused(), "a rate change keeps the pause");
    clock.resume().unwrap();
    assert_eq!(worker.demo_replay_pass(), pass);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn fast_forward_while_paused_moves_and_stays_paused() {
    let timing = DemoTiming::preset(Preset::Measure);
    let (mut worker, _sink, clock) = demo_worker(DemoVehicleChoice::Builtin, timing);
    worker.handle(Job::OpenDemo);
    worker.handle(Job::StartLive(vec![0x0C]));
    clock.pause().unwrap();
    assert!(clock.is_paused());
    let before = clock.now_ns();
    let target = before + 10_000_000_000;
    worker.fast_forward_demo_clock_to(target).unwrap();
    assert!(
        clock.now_ns() >= target,
        "fast forward did not reach the target"
    );
    assert!(clock.is_paused(), "fast forward left the clock running");
}

#[test]
fn fast_forward_while_panel_open_keeps_the_panel_open_and_paused() {
    let timing = DemoTiming::preset(Preset::Measure);
    let (mut worker, _sink, clock) = demo_worker(DemoVehicleChoice::Builtin, timing);
    worker.handle(Job::OpenDemo);
    clock.open_panel().unwrap();
    assert!(clock.is_paused());
    assert!(clock.is_panel_open());
    let target = clock.now_ns() + 5_000_000_000;
    worker.fast_forward_demo_clock_to(target).unwrap();
    assert!(clock.now_ns() >= target);
    assert!(clock.is_panel_open(), "fast forward closed the panel");
    assert!(
        clock.is_paused(),
        "fast forward resumed the clock while the panel was open"
    );
}

#[test]
fn jump_while_paused_moves_and_stays_paused() {
    let timing = DemoTiming::preset(Preset::Measure);
    let (mut worker, _sink, clock) = demo_worker(DemoVehicleChoice::Builtin, timing);
    worker.handle(Job::OpenDemo);
    worker.handle(Job::StartLive(vec![0x0C]));
    clock.pause().unwrap();
    let before = clock.run_seconds();
    worker.jump_demo_clock(10.0).unwrap();
    assert!(clock.run_seconds() >= before + 10.0);
    assert!(clock.is_paused(), "jump left the clock running");
}

#[test]
fn fast_forward_while_running_still_reaches_the_target() {
    let timing = DemoTiming::preset(Preset::Measure);
    let (mut worker, _sink, clock) = demo_worker(DemoVehicleChoice::Builtin, timing);
    worker.handle(Job::OpenDemo);
    let target = clock.now_ns() + 3_000_000_000;
    worker.fast_forward_demo_clock_to(target).unwrap();
    assert!(clock.now_ns() >= target);
    assert!(!clock.is_paused());
}

#[test]
fn kkl_and_bmw_opens_are_refused_under_demo_clock() {
    let (mut worker, sink, _clock) = demo_worker(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::SequencingOnly),
    );
    sink.events.lock().unwrap().clear();
    worker.handle(Job::OpenKkl {
        device: "/dev/ttyUSB0".into(),
        ecu_address: 1,
    });
    let kkl: Vec<String> = sink
        .events
        .lock()
        .unwrap()
        .iter()
        .map(|(_, v)| v.to_string())
        .collect();
    assert!(
        kkl.iter().any(|m| m.contains("--demo-clock")),
        "KKL open was not refused: {kkl:?}"
    );

    sink.events.lock().unwrap().clear();
    worker.handle(Job::ScanBmw {
        device: "/dev/ttyUSB0".into(),
        clear: false,
        all: false,
    });
    let bmw: Vec<String> = sink
        .events
        .lock()
        .unwrap()
        .iter()
        .map(|(_, v)| v.to_string())
        .collect();
    assert!(
        bmw.iter().any(|m| m.contains("--demo-clock")),
        "BMW open was not refused: {bmw:?}"
    );
}

#[test]
fn lowest_serial_open_is_refused_under_demo_clock() {
    let (_worker, _sink, _clock) = demo_worker(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::SequencingOnly),
    );
    let mut serial = caruspex_link::serial::Serial::new();
    let error = serial
        .open("/dev/ttyUSB0", 9600)
        .expect_err("real serial port opened while the demo clock is active");
    assert!(error.contains("--demo-clock"), "{error}");
}

#[test]
fn without_demo_clock_an_earlier_timer_stops_a_later_one_before_it_runs() {
    // Before the demo clock, timers were checked again just before each ran,
    // in a fixed order: basic setting, then the KKL keep-alive.
    // If the keep-alive is due earlier, collecting the due timers first and
    // sorting them by due time would run the keep-alive while the basic
    // setting is still active, so the keep-alive would stay on after the
    // basic setting stops because the KKL cable is not connected.
    let sink = Arc::new(CaptureSink::default());
    let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
    assert!(worker.demo_clock.is_none());
    let now = super::clock::worker_now();
    let earlier = match now {
        super::clock::WorkerInstant::Real(t) => {
            super::clock::WorkerInstant::Real(t - Duration::from_secs(2))
        }
        super::clock::WorkerInstant::Demo(ns) => {
            super::clock::WorkerInstant::Demo(ns.saturating_sub(2_000_000_000))
        }
    };
    let later = match now {
        super::clock::WorkerInstant::Real(t) => {
            super::clock::WorkerInstant::Real(t - Duration::from_secs(1))
        }
        super::clock::WorkerInstant::Demo(ns) => {
            super::clock::WorkerInstant::Demo(ns.saturating_sub(1_000_000_000))
        }
    };
    worker.basic_setting_timer.active = true;
    worker.basic_setting_timer.next = Some(later);
    worker.kkl_keep_alive_timer.active = true;
    worker.kkl_keep_alive_timer.next = Some(earlier);
    worker.run_due_timers();
    assert!(
        !worker.basic_setting_timer.active,
        "basic setting stops when the KKL cable is not connected"
    );
    assert!(
        !worker.kkl_keep_alive_timer.active,
        "keep-alive runs after the basic setting and stops too, as before the demo clock"
    );
}

/// Runs `work` on a thread of its own: what waits for a clock that stands
/// still would otherwise hang the whole test run.
fn within<T: Send + 'static>(seconds: u64, work: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(work()));
    rx.recv_timeout(Duration::from_secs(seconds))
        .expect("the work ends in time")
}

/// The real loop of a worker, until `seconds` have passed.
fn run_for(worker: Worker, jobs: Vec<Job>, seconds: f64) {
    let (tx, rx) = std::sync::mpsc::channel();
    for job in jobs {
        tx.send(job).unwrap();
    }
    let loop_ends = std::thread::spawn(move || worker.run(rx));
    std::thread::sleep(Duration::from_secs_f64(seconds));
    tx.send(Job::Shutdown).unwrap();
    within(10, move || loop_ends.join().unwrap());
}

fn count(sink: &CaptureSink, name: &str) -> usize {
    let events = sink.events.lock().unwrap();
    events.iter().filter(|(e, _)| e == name).count()
}

#[test]
fn a_recording_at_full_speed_sleeps_while_nobody_measures() {
    let (worker, sink, clock, path) = replay_worker("idle", false);
    run_for(worker, vec![Job::OpenDemo], 1.5);
    assert!(count(&sink, "demo_clock") < 20);
    assert!(
        clock.run_seconds() < 60.0,
        "run time raced on to {} s",
        clock.run_seconds()
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_measurement_at_full_speed_does_not_flood_the_window() {
    let (worker, sink, clock) = demo_worker(
        DemoVehicleChoice::Builtin,
        DemoTiming::preset(Preset::DetailedInstant),
    );
    run_for(
        worker,
        vec![Job::OpenDemo, Job::StartLive(vec![0x0C, 0x0D])],
        2.0,
    );
    assert!(clock.run_seconds() > 10.0, "it is still faster than life");
    // Five and ten a second, with room for a slow computer.
    assert!(count(&sink, "demo_clock") < 30);
    let batches = sink.take_batches();
    assert!((5..40).contains(&batches.len()), "{} events", batches.len());
    assert!(batches.iter().all(|b| b.len() < 1500));
}

#[test]
fn a_recording_at_full_speed_does_not_flood_the_window() {
    let (worker, sink, clock, path) = replay_worker("caruspex-flood", false);
    run_for(worker, vec![Job::OpenDemo, Job::StartLive(vec![0x0C])], 2.0);
    assert!(clock.run_seconds() > 10.0, "it is still faster than life");
    let batches = sink.take_batches();
    assert!((5..40).contains(&batches.len()), "{} events", batches.len());
    std::fs::remove_file(path).ok();
}

#[test]
fn a_fast_forward_and_a_jump_work_while_the_clock_is_paused() {
    let mut encoded = DemoTiming::preset(Preset::Realistic);
    encoded.app_processing = AppProcessing::Encoded;
    encoded.cost_profile = Some(CostProfile::constant_ns(1_000_000));
    for (vehicle, timing, job) in [
        (
            DemoVehicleChoice::Builtin,
            DemoTiming::preset(Preset::Realistic),
            Job::StartLive(vec![0x0C]),
        ),
        (
            DemoVehicleChoice::Builtin,
            encoded,
            Job::StartLive(vec![0x0C]),
        ),
        (
            DemoVehicleChoice::Truck,
            DemoTiming::preset(Preset::Realistic),
            Job::StartLive(vec![190]),
        ),
    ] {
        let (moved, paused) = within(20, move || {
            let (mut worker, _sink, clock) = demo_worker(vehicle, timing);
            worker.handle(Job::OpenDemo);
            worker.handle(job);
            clock.open_panel().unwrap();
            let start = clock.run_seconds();
            let target = clock.fast_forward_by_target(10.0).unwrap();
            worker.fast_forward_demo_clock_to(target).unwrap();
            let forwarded = clock.run_seconds();
            worker.jump_demo_clock(10.0).unwrap();
            worker.step_demo_clock().unwrap();
            (
                (forwarded - start, clock.run_seconds() - forwarded),
                clock.is_paused(),
            )
        });
        assert!(moved.0 >= 10.0 && moved.1 >= 10.0, "{moved:?}");
        assert!(paused);
    }
}

#[test]
fn a_health_check_ends_although_reading_takes_no_run_time() {
    for preset in [Preset::SequencingOnly, Preset::Collapsed] {
        let ran = within(60, move || {
            let (mut worker, sink, clock) =
                demo_worker(DemoVehicleChoice::Builtin, DemoTiming::preset(preset));
            worker.handle(Job::OpenDemo);
            let start = clock.run_seconds();
            worker.handle(Job::HealthCheck(3));
            assert_eq!(sink.last_error(), None);
            clock.run_seconds() - start
        });
        assert!(ran >= 3.0, "{preset:?}: {ran}");
    }
}
