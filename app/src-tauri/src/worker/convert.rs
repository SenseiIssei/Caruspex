// From the results of the core to the rows the interface shows.
use caruspex_analysis::common::TrafficLight;
use caruspex_i18n::l;
use caruspex_protocols::{Fault, LiveValue, MonitorResult, VehicleStatus};

use super::app_seconds;
use crate::rows::*;

pub(super) fn to_row(v: &LiveValue) -> LiveRow {
    // The key tells the values of one PID apart; it equals the PID for the
    // primary value, so everything keyed by PID keeps working.
    let pid = if v.key != 0 { v.key } else { v.pid };
    LiveRow {
        pid,
        name: crate::knowledge::live_name(pid, &v.name),
        unit: v.unit.clone(),
        text: v.text.clone(),
        value: v.value,
        warn: v.warn,
        time: app_seconds(),
        display_min: v.display_min,
        display_max: v.display_max,
        ..LiveRow::default()
    }
}

// The core reports the kind of a fault as display text in the active
// language. "stored" is the English wording the core uses for "gespeichert".
/// A traffic light for the interface: 0 green, 1 yellow, 2 red, -1 when there
/// is none because nothing was read.
pub(super) fn light(of: Option<TrafficLight>) -> i32 {
    of.map_or(-1, |l| l as i32)
}

pub(super) fn is_stored_kind(kind: &str) -> bool {
    kind == "gespeichert" || kind == "stored" || kind == l("gespeichert", "stored")
}

// Same for "dauerhaft", the permanent codes of service 0A.
pub(super) fn is_permanent_kind(kind: &str) -> bool {
    kind == "dauerhaft" || kind == "permanent" || kind == l("dauerhaft", "permanent")
}

pub(super) fn fault_row(f: &Fault) -> FaultRow {
    FaultRow {
        code: f.code.clone(),
        kind: f.kind.clone(),
        text: f.text.clone(),
        throttle_related: f.throttle_related,
        stored: is_stored_kind(&f.kind),
        permanent: is_permanent_kind(&f.kind),
        ecu: f.ecu.clone(),
    }
}

pub(super) fn status_row(st: &VehicleStatus) -> StatusRow {
    StatusRow {
        valid: st.valid,
        mil: st.mil_on,
        fault_count: st.fault_count,
        monitor_names: st.readiness.iter().map(|i| i.name.clone()).collect(),
        monitor_ready: st.readiness.iter().map(|i| i.ready).collect(),
    }
}

/// The mode 06 results for the interface, each test with an id that stays
/// the same from one reading to the next.
pub(super) fn monitor_rows(results: &[MonitorResult]) -> Vec<MonitorRow> {
    results
        .iter()
        .map(|r| {
            let same =
                |o: &&MonitorResult| (o.component_id, o.test_id) == (r.component_id, r.test_id);
            let mut id = format!("{:02X}:{:02X}", r.component_id, r.test_id);
            if results
                .iter()
                .filter(same)
                .any(|o| o.ecu_source != r.ecu_source)
            {
                id = format!("{id}:{}", r.ecu_source);
            }
            MonitorRow {
                id,
                name: r.name.clone(),
                component: r.component.clone(),
                value: r.value,
                minimum: r.minimum,
                maximum: r.maximum,
                unit: r.unit.clone(),
                has_minimum: r.has_minimum,
                has_maximum: r.has_maximum,
                passed: r.passed,
            }
        })
        .collect()
}
