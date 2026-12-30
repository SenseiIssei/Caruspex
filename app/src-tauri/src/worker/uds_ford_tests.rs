//! The second pair of the OBD socket in the scan of a Ford.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use caruspex_demo::{DemoAdapter, DemoOptions, DemoTransport};
use caruspex_link::StnBus;
use serde_json::{Value, json};

use super::tests::Collect;
use super::{Job, Worker};
use crate::settings::AppSettings;

fn worker(adapter: DemoAdapter, second_pair_kbit: Option<u32>) -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    let options = DemoOptions {
        adapter,
        latency_scale: 0.0,
        engine_start_seconds: 0.0,
        second_pair_kbit,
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
    assert!(end["otherBus"].as_str().unwrap().contains("OBDLink"));
    // That is only known of a Ford.
    worker.handle(Job::ScanUds("TOYOTA".into()));
    let end = &Collect::named(&sink.take(), "uds_scan_finished")[0];
    assert_eq!(end["otherBus"], "");
}

#[test]
fn no_other_car_is_asked_on_the_second_pair() {
    let (mut worker, sink) = worker(DemoAdapter::ObdLinkEx, None);
    let own = |worker: &mut Worker, family: &str, built_by_another: bool| {
        worker.car_family = Some(family.into());
        worker.built_by_another = built_by_another;
    };
    own(&mut worker, "VAG", false);
    assert!(!worker.scans_a_ford("FORD") && !worker.scans_a_ford(""));
    own(&mut worker, "FORD", true);
    assert!(!worker.scans_a_ford("FORD"));
    own(&mut worker, "FORD", false);
    assert!(worker.scans_a_ford("FORD") && worker.scans_a_ford(""));
    assert!(!worker.scans_a_ford("TOYOTA"));
    // Every address: what the first pair gave is not asked again.
    worker.found_units = vec![(0x716, 0x71E, false)];
    let all = worker.second_pair_list(true);
    assert_eq!(all[0].request, 0x726);
    assert!(all.len() > 200);
    assert!(all.iter().all(|d| d.request != 0x716 && d.request != 0x7E0));
    assert_eq!(sink.take().len(), 0);
    assert_eq!(json!(all.iter().filter(|d| d.request == 0x733).count()), 1);
}
