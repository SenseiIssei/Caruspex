// From the results of the core to the rows the interface shows.
use caruspex_analysis::common::TrafficLight;
use caruspex_data::pids::monitor_name;
use caruspex_i18n::l;
use caruspex_protocols::obd2::full_code;
use caruspex_protocols::{Fault, LiveValue, MonitorResult, VehicleStatus};

use super::clock;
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
        time: clock::sample_seconds(),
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
        full_code: typed_code(&f.code, f.failure_type),
        failure_text: f.failure_text(),
        emission_class: f.emission_class.map_or("", |c| c.letter()).to_string(),
        emission_text: f
            .emission_class
            .map(|c| c.text().to_string())
            .unwrap_or_default(),
    }
}

/// "P2002-64", empty without a failure type.
pub(super) fn typed_code(code: &str, failure_type: u8) -> String {
    if failure_type == 0 {
        String::new()
    } else {
        full_code(code, failure_type)
    }
}

pub(super) fn status_row(st: &VehicleStatus) -> StatusRow {
    StatusRow {
        valid: st.valid,
        mil: st.mil_on,
        fault_count: st.fault_count,
        monitor_names: st.readiness.iter().map(|i| monitor_name(&i.name)).collect(),
        monitor_ready: st.readiness.iter().map(|i| i.ready).collect(),
        diesel: st.compression_ignition,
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

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_i18n::{Language, with_language};
    use caruspex_protocols::obd2::{EmissionClass, ReadinessItem};

    #[test]
    fn a_fault_of_an_ordinary_car_reaches_the_window_as_before() {
        let plain = Fault {
            code: "P2002".into(),
            ..Fault::default()
        };
        let row = serde_json::to_value(fault_row(&plain)).unwrap();
        for field in ["fullCode", "failureText", "emissionClass", "emissionText"] {
            assert!(row.get(field).is_none(), "{field}");
        }
        let full = Fault {
            failure_type: 0x64,
            emission_class: Some(EmissionClass::A),
            ..plain
        };
        let row = serde_json::to_value(fault_row(&full)).unwrap();
        assert_eq!(row["code"], "P2002");
        assert_eq!(row["fullCode"], "P2002-64");
        assert_eq!(row["emissionClass"], "A");
        assert!(!row["emissionText"].as_str().unwrap().is_empty());
    }

    #[test]
    fn status_row_localizes_readiness_names_for_the_report() {
        let status = VehicleStatus {
            readiness: vec![
                ReadinessItem {
                    name: "Verbrennungsaussetzer".into(),
                    ready: true,
                },
                ReadinessItem {
                    name: "Lambdasondenheizung".into(),
                    ready: false,
                },
            ],
            ..VehicleStatus::default()
        };

        let row = with_language(Language::Spanish, || status_row(&status));
        assert_eq!(
            row.monitor_names,
            ["Fallo de encendido", "Calefactor del sensor de oxígeno"]
        );
        assert_eq!(row.monitor_ready, [true, false]);
    }
}
