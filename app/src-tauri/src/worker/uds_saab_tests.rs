//! The cabin bus on pin 1 in the scan of a Saab 9-3.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use caruspex_demo::{DemoAdapter, DemoOptions, DemoTransport};
use caruspex_link::StnBus;

use super::tests::Collect;
use super::{Job, Worker};
use crate::settings::AppSettings;

const SAAB_9_3: &str = "YS3FD79Y051000001";

fn worker(adapter: DemoAdapter, vin: &str) -> (Worker, Arc<Collect>) {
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
    worker.apply_car_vin(vin);
    sink.take();
    (worker, sink)
}

#[test]
fn the_scan_of_a_saab_9_3_goes_on_at_pin_1() {
    let (mut worker, sink) = worker(DemoAdapter::ObdLinkMxPlus, SAAB_9_3);
    for family in ["SAAB", ""] {
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        // The demo car has one unit on that wire, 241.
        let found = Collect::named(&events, "uds_ecu_result");
        let column = found.iter().find(|e| e["row"]["request"] == 0x241).unwrap();
        assert_eq!(column["row"]["bus"], "sw", "{family}");
        // Asked on the fast bus and on the other one, as another unit.
        let mut buses: Vec<(String, String)> = Collect::named(&events, "uds_scan_progress")
            .iter()
            .filter(|e| e["request"] == 0x243)
            .map(|e| (e["bus"].to_string(), e["name"].to_string()))
            .collect();
        buses.dedup();
        assert_eq!(buses.len(), 2, "{family} {buses:?}");
        assert_ne!(buses[0].1, buses[1].1);
        let end = &Collect::named(&events, "uds_scan_finished")[0];
        assert_eq!(end["present"], found.len(), "{family}");
        assert_eq!(end["otherBus"], "", "{family}");
        assert_eq!(worker.elm.stn_bus(), StnBus::HighSpeed);
        assert!(worker.elm.request("0100", 0x01, 2000).ok());
    }
}

#[test]
fn other_adapters_say_so_and_other_saabs_are_left_alone() {
    let (mut worker, sink) = worker(DemoAdapter::CloneV15, SAAB_9_3);
    let hint = |worker: &mut Worker, family: &str| {
        worker.handle(Job::ScanUds(family.into()));
        let events = sink.take();
        let end = Collect::named(&events, "uds_scan_finished")[0].clone();
        end["otherBus"].as_str().unwrap().to_string()
    };
    assert!(hint(&mut worker, "SAAB").contains("MX+"));
    // The list of another brand.
    assert_eq!(hint(&mut worker, "TOYOTA"), "");
    // A 9-5 and a 9-3 of before 2003.
    for vin in ["YS3EB49E143000001", "YS3DD78N027000001"] {
        worker.apply_car_vin(vin);
        assert_eq!(hint(&mut worker, "SAAB"), "", "{vin}");
    }
}

/// 245 is the column module on the fast bus and the climate control on pin 1.
/// Which one is cleared, only the bus tells.
#[test]
fn a_unit_with_the_ids_of_another_one_is_cleared_on_its_own_bus() {
    let (mut worker, sink) = worker(DemoAdapter::ObdLinkMxPlus, SAAB_9_3);
    let ids = (0x241, 0x641, false);
    let mut cleared = |bus: &str| {
        worker.found_units = vec![ids, ids];
        worker.other_bus_units = vec![ids];
        worker.uds_bus = StnBus::SingleWire;
        worker.handle(Job::ClearUdsEcu {
            request: ids.0,
            response: ids.1,
            extended29: false,
            bus: bus.into(),
            name: "unit".into(),
        });
        let ok = Collect::named(&sink.take(), "uds_clear_result")[0]["ok"] == true;
        assert_eq!(worker.elm.stn_bus(), StnBus::HighSpeed);
        ok
    };
    // The demo car has 241 on pin 1 only.
    assert!(cleared("sw") && cleared(""));
    assert!(!cleared("hs"));
}
