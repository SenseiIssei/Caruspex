//! The single wire CAN on pin 1 in the scan of a GM.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use caruspex_demo::{DemoAdapter, DemoOptions, DemoTransport};
use caruspex_link::StnBus;

use super::tests::Collect;
use super::{Job, Worker};
use crate::settings::AppSettings;

fn worker(adapter: DemoAdapter) -> (Worker, Arc<Collect>) {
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
    sink.take();
    (worker, sink)
}

#[test]
fn the_scan_of_a_gm_goes_on_at_the_single_wire() {
    let (mut worker, sink) = worker(DemoAdapter::ObdLinkMxPlus);
    for family in ["GM", "GM@SW"] {
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let found = Collect::named(&events, "uds_ecu_result");
        let on = |request: u32| {
            let row = found.iter().find(|e| e["row"]["request"] == request);
            row.map(|e| e["row"]["bus"].as_str().unwrap().to_string())
        };
        assert_eq!(on(0x241).as_deref(), Some("sw"), "{family}");
        let engine = (family == "GM").then_some("hs");
        assert_eq!(on(0x7E0).as_deref(), engine, "{family}");
        let end = &Collect::named(&events, "uds_scan_finished")[0];
        assert_eq!(end["present"], found.len(), "{family}");
        // No unit of the newer scheme answered, so its addresses were not
        // tried.
        assert!(
            Collect::named(&events, "uds_scan_progress")
                .iter()
                .all(|e| e["request"] != 0x14DA_40F1),
            "{family}"
        );
        // Back where OBD works.
        assert_eq!(worker.elm.stn_bus(), StnBus::HighSpeed);
        assert!(worker.elm.request("0100", 0x01, 2000).ok());
    }
}

#[test]
fn an_adapter_without_the_single_wire_says_so_at_a_gm() {
    // The EX has the second pair of Ford, not this wire.
    for adapter in [DemoAdapter::CloneV15, DemoAdapter::ObdLinkEx] {
        let (mut worker, sink) = worker(adapter);
        worker.handle(Job::ScanUds("GM".into()));
        let end = &Collect::named(&sink.take(), "uds_scan_finished")[0];
        assert!(end["otherBus"].as_str().unwrap().contains("MX+"));
        worker.handle(Job::ScanUds("TOYOTA".into()));
        let end = &Collect::named(&sink.take(), "uds_scan_finished")[0];
        assert_eq!(end["otherBus"], "");
    }
}

#[test]
fn only_an_older_gm_is_asked_on_the_single_wire() {
    let (mut worker, _sink) = worker(DemoAdapter::ObdLinkMxPlus);
    let scans = |worker: &mut Worker, own: &str, built_by_another: bool, family: &str| {
        worker.car_family = Some(own.into());
        worker.built_by_another = built_by_another;
        worker.scans_a_gm(family)
    };
    assert!(scans(&mut worker, "GM", false, "GM") && scans(&mut worker, "GM", false, ""));
    assert!(!scans(&mut worker, "GM", true, "GM"));
    assert!(!scans(&mut worker, "GM", false, "TOYOTA"));
    assert!(!scans(&mut worker, "OPEL", false, "GM"));
    assert!(scans(&mut worker, "", false, "GM") && !scans(&mut worker, "", false, ""));

    worker.gm_scan = true;
    worker.found_units = vec![(0x7E0, 0x7E8, false)];
    assert!(worker.has_a_single_wire_bus() && !worker.found_a_newer_gm());
    worker.found_units.push((0x14DA_11F1, 0x142A_F111, true));
    assert!(!worker.has_a_single_wire_bus() && worker.found_a_newer_gm());
}
