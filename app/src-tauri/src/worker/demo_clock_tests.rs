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
