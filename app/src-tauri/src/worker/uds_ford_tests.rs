//! The second pair of the OBD socket in the scan of a Ford or a Mazda.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use caruspex_demo::{DemoAdapter, DemoOptions, DemoTransport};
use caruspex_link::StnBus;
use serde_json::{Value, json};

use super::tests::Collect;
use super::uds_ford::SecondPair;
use super::{Job, Worker};
use crate::settings::AppSettings;

fn worker(adapter: DemoAdapter, second_pair_kbit: Option<u32>) -> (Worker, Arc<Collect>) {
    with_switch(adapter, second_pair_kbit, None)
}

fn with_switch(
    adapter: DemoAdapter,
    second_pair_kbit: Option<u32>,
    hand_switch: Option<Arc<AtomicBool>>,
) -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    let options = DemoOptions {
        adapter,
        latency_scale: 0.0,
        engine_start_seconds: 0.0,
        second_pair_kbit,
        hand_switch,
        ..DemoOptions::default()
    };
    worker.handle(Job::OpenTransport {
        transport: Box::new(DemoTransport::new(options)),
        protocol_order: "6".into(),
    });
    sink.take();
    (worker, sink)
}

/// The request ids of the units found, with the bus of each.
fn found(events: &[(String, Value)]) -> Vec<(u64, String)> {
    Collect::named(events, "uds_ecu_result")
        .iter()
        .map(|e| {
            let row = &e["row"];
            let bus = row["bus"].as_str().unwrap().to_string();
            (row["request"].as_u64().unwrap(), bus)
        })
        .collect()
}

#[test]
fn the_scan_of_a_ford_goes_on_at_the_second_pair_at_the_speed_of_the_car() {
    // Quiet at 125, heard at 125, heard at 500 kbit/s.
    for kbit in [None, Some(125), Some(500)] {
        let (mut worker, sink) = worker(DemoAdapter::ObdLinkEx, kbit);
        worker.handle(Job::ScanUds("FORD".into()));
        let events = sink.take();
        let units = found(&events);
        assert!(units.contains(&(0x7E0, "hs".into())), "{kbit:?} {units:?}");
        assert!(units.contains(&(0x726, "ms".into())), "{kbit:?} {units:?}");
        let end = &Collect::named(&events, "uds_scan_finished")[0];
        assert_eq!(end["present"], units.len(), "{kbit:?}");
        assert_eq!(end["otherBus"], "");
        // Back where OBD works.
        assert_eq!(worker.elm.stn_bus(), StnBus::HighSpeed);
        assert!(worker.elm.request("0100", 0x01, 2000).ok());

        // Each unit is cleared on the bus it was found on.
        for (request, bus) in [(0x726, "ms"), (0x7E0, "hs")] {
            worker.handle(Job::ClearUdsEcu {
                request,
                response: request + 8,
                extended29: false,
                bus: String::new(),
                name: "unit".into(),
            });
            let events = sink.take();
            let result = &Collect::named(&events, "uds_clear_result")[0];
            assert_eq!(result["ok"], true, "{kbit:?} {request:X}");
            assert_eq!(found(&events), [(u64::from(request), bus.to_string())]);
        }
    }
}

#[test]
fn an_adapter_with_one_pair_says_that_the_other_was_not_asked() {
    let (mut worker, sink) = worker(DemoAdapter::CloneV15, None);
    worker.handle(Job::ScanUds("FORD".into()));
    let end = &Collect::named(&sink.take(), "uds_scan_finished")[0];
    let hint = end["otherBus"].as_str().unwrap();
    assert!(hint.contains("OBDLink") && hint.contains("HS/MS"), "{hint}");
    // That is only known of a Ford.
    for family in ["TOYOTA", "MAZDA"] {
        worker.handle(Job::ScanUds(family.into()));
        let end = &Collect::named(&sink.take(), "uds_scan_finished")[0];
        assert_eq!(end["otherBus"], "", "{family}");
    }
}

#[test]
fn a_mazda_is_asked_on_the_second_pair_only_when_it_talks_there() {
    for (kbit, there) in [(None, false), (Some(125), true), (Some(500), true)] {
        let (mut worker, sink) = worker(DemoAdapter::ObdLinkEx, kbit);
        worker.handle(Job::ScanUds("MAZDA".into()));
        let units = found(&sink.take());
        assert!(units.contains(&(0x7E0, "hs".into())), "{kbit:?} {units:?}");
        let on_second = units.contains(&(0x726, "ms".into()));
        assert_eq!(on_second, there, "{kbit:?} {units:?}");
        assert_eq!(worker.elm.stn_bus(), StnBus::HighSpeed);
        assert!(worker.elm.request("0100", 0x01, 2000).ok());
    }
    // The same through a switch.
    for (kbit, there) in [(None, false), (Some(125), true), (Some(500), true)] {
        let on_ms = Arc::new(AtomicBool::new(false));
        let (mut worker, sink) = with_switch(DemoAdapter::CloneV15, kbit, Some(on_ms.clone()));
        on_ms.store(true, Ordering::SeqCst);
        worker.handle(Job::ScanUds("MAZDA@SWITCH".into()));
        let events = sink.take();
        assert_eq!(!found(&events).is_empty(), there, "{kbit:?}");
        let end = &Collect::named(&events, "uds_scan_finished")[0];
        assert_eq!(end["note"].as_str().unwrap().contains("Mazda"), !there);
    }
}

#[test]
fn an_adapter_with_a_switch_reaches_the_second_pair_once_it_is_turned() {
    for kbit in [125, 500] {
        let on_ms = Arc::new(AtomicBool::new(false));
        let adapter = DemoAdapter::CloneV15;
        let (mut worker, sink) = with_switch(adapter, Some(kbit), Some(on_ms.clone()));
        let scan = |worker: &mut Worker| {
            worker.handle(Job::ScanUds("FORD@SWITCH".into()));
            let events = sink.take();
            let end = Collect::named(&events, "uds_scan_finished")[0].clone();
            (found(&events), end)
        };
        // Still on HS: said, and no unit is asked.
        let (units, end) = scan(&mut worker);
        assert_eq!(units, []);
        assert!(end["note"].as_str().unwrap().contains("HS"), "{end}");
        assert!(worker.elm.request("0100", 0x01, 2000).ok());

        on_ms.store(true, Ordering::SeqCst);
        let (units, end) = scan(&mut worker);
        assert_eq!(units, [(0x726, "ms".to_string())], "{kbit}");
        assert_eq!(end["present"], 1);
        assert_eq!(end["note"], "");
        assert!(end["otherBus"].as_str().unwrap().contains("HS"), "{end}");

        // Cleared there, and only while the switch is on MS.
        for turned in [false, true] {
            on_ms.store(turned, Ordering::SeqCst);
            worker.handle(Job::ClearUdsEcu {
                request: 0x726,
                response: 0x72E,
                extended29: false,
                bus: String::new(),
                name: "unit".into(),
            });
            let events = sink.take();
            let result = &Collect::named(&events, "uds_clear_result")[0];
            assert_eq!(result["ok"], turned, "{kbit} {result}");
            assert_eq!(found(&events).len(), usize::from(turned));
            if !turned {
                // Refused before anything went to the unit.
                assert!(result["message"].as_str().unwrap().contains("MS"));
                let lines = Collect::named(&events, "log_line");
                assert!(!lines.iter().any(|l| l.to_string().contains("> 14")));
            }
        }
        // Back on HS the engine answers without a new connection.
        on_ms.store(false, Ordering::SeqCst);
        assert!(worker.elm.request("0100", 0x01, 2000).ok(), "{kbit}");
    }
}

#[test]
fn a_quiet_second_pair_is_not_asked_at_125_kbit_through_a_switch() {
    // The units are there at 125 kbit, but nobody speaks unasked.
    let on_ms = Arc::new(AtomicBool::new(false));
    let (mut worker, sink) = with_switch(DemoAdapter::CloneV15, None, Some(on_ms.clone()));
    on_ms.store(true, Ordering::SeqCst);
    worker.handle(Job::ScanUds("FORD@SWITCH".into()));
    let events = sink.take();
    assert_eq!(found(&events), []);
    let end = &Collect::named(&events, "uds_scan_finished")[0];
    assert!(end["note"].as_str().unwrap().contains("MS"), "{end}");
}

#[test]
fn no_other_car_is_asked_on_the_second_pair() {
    let (mut worker, sink) = worker(DemoAdapter::ObdLinkEx, None);
    let own = |worker: &mut Worker, family: &str, built_by_another: bool| {
        worker.car_family = Some(family.into());
        worker.built_by_another = built_by_another;
    };
    own(&mut worker, "VAG", false);
    assert_eq!(worker.has_second_pair("FORD"), None);
    assert_eq!(worker.has_second_pair(""), None);
    for pair in [SecondPair::Ford, SecondPair::Mazda] {
        own(&mut worker, pair.family(), true);
        assert_eq!(worker.has_second_pair(pair.family()), None);
        own(&mut worker, pair.family(), false);
        assert_eq!(worker.has_second_pair(pair.family()), Some(pair));
        assert_eq!(worker.has_second_pair(""), Some(pair));
        assert_eq!(worker.has_second_pair("TOYOTA"), None);
    }
    // The car counts, not the list picked by hand.
    assert_eq!(worker.has_second_pair("FORD"), None);
    // Every address: what the first pair gave is not asked again.
    worker.found_units = vec![(0x716, 0x71E, false)];
    let all = worker.second_pair_list(SecondPair::Ford, true);
    assert_eq!(all[0].request, 0x726);
    assert!(all.len() > 200);
    assert!(all.iter().all(|d| d.request != 0x716 && d.request != 0x7E0));
    assert_eq!(sink.take().len(), 0);
    assert_eq!(json!(all.iter().filter(|d| d.request == 0x733).count()), 1);
}
