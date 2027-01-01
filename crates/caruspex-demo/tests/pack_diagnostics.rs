//! Tests for per-unit diagnostic lifecycle (faults, readiness, freeze frames,
//! Mode 06, clear-relative signals) and full golden parity with car-obd.json.

mod common;

use std::sync::Arc;

use caruspex_demo::VehiclePack;
use common::{GoldenRig, load_golden};

#[test]
fn diag_signal_validation_rejects_unknown_unit_or_metric() {
    let bad_unit = r#"{
      "format": 1,
      "id": "diag-bad-unit",
      "protocol": "6",
      "signals": {
        "d": { "diag": { "unit": "NO_SUCH_ECU", "metric": "time_since_clear" } }
      },
      "units": []
    }"#;
    assert!(VehiclePack::from_json(bad_unit).is_err());

    let bad_metric = r#"{
      "format": 1,
      "id": "diag-bad-metric",
      "protocol": "6",
      "signals": {
        "d": { "diag": { "unit": "ECM", "metric": "bogus_metric" } }
      },
      "units": [{
        "name": "ECM",
        "request_header": "7E0",
        "response_header": "7E8",
        "functional": true
      }]
    }"#;
    assert!(VehiclePack::from_json(bad_metric).is_err());
}

#[test]
fn golden_parity_car_obd_diagnostics_lifecycle_all_194_steps() {
    let pack_json = r#"{
      "format": 1,
      "id": "car-diagnostics-parity",
      "protocol": "6",
      "condition": ["vacuum_leak", "misfire", "worn_catalyst"],
      "signals": {
        "phase": { "builtin": "phase" },
        "elapsed": { "builtin": "elapsed" },
        "rpm": { "builtin": "rpm" },
        "speed": { "builtin": "speed" },
        "distance_km": { "builtin": "distance_km" },
        "odometer": { "builtin": "odometer" },
        "litres_used": { "builtin": "litres_used" },
        "load": { "builtin": "load" },
        "coolant": { "builtin": "coolant" },
        "stft": { "builtin": "stft" },
        "ltft": { "builtin": "ltft" },
        "map": { "builtin": "map" },
        "timing": { "builtin": "timing" },
        "iat": { "builtin": "iat" },
        "maf": { "builtin": "maf" },
        "throttle": { "builtin": "throttle" },
        "fuel_status": { "builtin": "fuel_status" },
        "dist_mil_on": { "diag": { "unit": "ECM", "metric": "distance_mil_on", "before_clear_offset": 312.0 } },
        "warmups": { "diag": { "unit": "ECM", "metric": "warmups_since_clear", "before_clear": 36 } },
        "dist_since_clear": { "diag": { "unit": "ECM", "metric": "distance_since_clear", "before_clear_offset": 1842.0 } },
        "time_mil_on": { "diag": { "unit": "ECM", "metric": "time_mil_on", "before_clear_offset": 76200.0 } },
        "time_since_clear": { "diag": { "unit": "ECM", "metric": "time_since_clear", "before_clear_offset": 154800.0 } },
        "fuel_since_clear": { "diag": { "unit": "ECM", "metric": "fuel_since_clear", "before_clear_offset": 125.3 } },
        "mf_cur_1": { "diag": { "unit": "ECM", "metric": "misfire_current", "rate": 0.002 } },
        "mf_cur_2": { "const": 0 },
        "mf_cur_3": { "diag": { "unit": "ECM", "metric": "misfire_current", "rate": 0.06 } },
        "mf_cur_4": { "diag": { "unit": "ECM", "metric": "misfire_current", "rate": 0.004 } },
        "mf_avg_1": { "diag": { "unit": "ECM", "metric": "misfire_average", "before_clear": 1, "divisor": 300.0, "max": 1 } },
        "mf_avg_2": { "const": 0 },
        "mf_avg_3": { "diag": { "unit": "ECM", "metric": "misfire_average", "before_clear": 41, "divisor": 15.0, "max": 41 } },
        "mf_avg_4": { "diag": { "unit": "ECM", "metric": "misfire_average", "before_clear": 2, "divisor": 200.0, "max": 2 } }
      },
      "units": [
        {
          "name": "ECM",
          "request_header": "7E0",
          "response_header": "7E8",
          "functional": true,
          "mode01": {
            "supported": ["01", "03", "04", "05", "06", "07", "0B", "0C", "0D", "0E", "0F", "10", "11", "21", "30", "31", "41", "4D", "4E"],
            "values": {
              "03": { "fields": [{ "bytes": 1, "signal": "fuel_status" }, { "bytes": "00" }] },
              "04": { "fields": [{ "bytes": 1, "signal": "load", "scale": 0.39215686274509803 }] },
              "05": { "fields": [{ "bytes": 1, "signal": "coolant", "offset": -40 }] },
              "06": { "fields": [{ "bytes": 1, "signal": "stft", "offset": -100, "scale": 0.78125 }] },
              "07": { "fields": [{ "bytes": 1, "signal": "ltft", "offset": -100, "scale": 0.78125 }] },
              "0B": { "fields": [{ "bytes": 1, "signal": "map" }] },
              "0C": { "fields": [{ "bytes": 2, "signal": "rpm", "scale": 0.25 }] },
              "0D": { "fields": [{ "bytes": 1, "signal": "speed" }] },
              "0E": { "fields": [{ "bytes": 1, "signal": "timing", "offset": -64, "scale": 0.5 }] },
              "0F": { "fields": [{ "bytes": 1, "signal": "iat", "offset": -40 }] },
              "10": { "fields": [{ "bytes": 2, "signal": "maf", "scale": 0.01 }] },
              "11": { "fields": [{ "bytes": 1, "signal": "throttle", "scale": 0.39215686274509803 }] },
              "21": { "fields": [{ "bytes": 2, "signal": "dist_mil_on" }] },
              "30": { "fields": [{ "bytes": 1, "signal": "warmups" }] },
              "31": { "fields": [{ "bytes": 2, "signal": "dist_since_clear" }] },
              "4D": { "fields": [{ "bytes": 2, "signal": "time_mil_on", "scale": 60, "round": "floor" }] },
              "4E": { "fields": [{ "bytes": 2, "signal": "time_since_clear", "scale": 60, "round": "floor" }] }
            }
          },
          "mode09": {
            "17": {
              "count": 1,
              "fields": [
                { "bytes": 4, "signal": "dist_since_clear", "scale": 0.1 },
                { "bytes": 4, "signal": "odometer", "offset": 6.0, "scale": 0.1 },
                { "bytes": 4, "signal": "fuel_since_clear", "scale": 0.01 },
                { "bytes": 4, "signal": "litres_used", "offset": -3485.6, "scale": 0.01 }
              ]
            }
          },
          "diagnostics": {
            "clock": "elapsed",
            "distance_signal": "distance_km",
            "fuel_signal": "litres_used",
            "phase_signal": "phase",
            "faults": [
              { "code": "P0300", "before_clear": "pending", "pending_after_s": 180 },
              { "code": "P0171", "before_clear": "stored", "pending_after_s": 240, "stored_after_s": 600, "permanent": true },
              { "code": "P0420", "before_clear": "stored", "pending_after_s": 420, "stored_after_s": 900, "permanent": true }
            ],
            "readiness": {
              "supported": "07E5",
              "incomplete_before_clear": "84",
              "complete_after_s": { "catalyst": 420, "oxygen": 300, "heater": 90, "egr": 540 },
              "never_complete": ["evap"]
            },
            "freeze_frames": {
              "pids": ["02", "03", "04", "05", "06", "07", "0B", "0C", "0D", "0E", "0F", "10", "11"],
              "frames": [
                {
                  "frame": 0,
                  "before_clear": { "at_run_s": 1310, "code": "P0171", "set": { "stft": 7.0 } },
                  "after_clear": { "when_fault": "P0300", "code": "P0300" }
                },
                {
                  "frame": 1,
                  "before_clear": { "at_run_s": 1428, "code": "P0300" },
                  "after_clear": { "when_fault": "P0171", "code": "P0171", "set": { "stft": 7.0 } }
                }
              ]
            },
            "mode06": [
              { "mid": "01", "monitor": "oxygen", "records": [
                { "tid": "05", "uas": "10", "value": 68, "min": 0, "max": 150 },
                { "tid": "06", "uas": "10", "value": 74, "min": 0, "max": 150 }
              ]},
              { "mid": "02", "monitor": "oxygen", "records": [
                { "tid": "07", "uas": "0B", "value": 84, "min": 0, "max": 400 },
                { "tid": "08", "uas": "0B", "value": 812, "min": 600, "max": 1100 }
              ]},
              { "mid": "21", "monitor": "catalyst", "records": [
                { "tid": "80", "uas": "20", "value": 210, "min": 0, "max": 154 }
              ]},
              { "mid": "3C", "monitor": "evap", "records": [
                { "tid": "80", "uas": "01", "value": 0, "min": 0, "max": 0 }
              ]},
              { "mid": "41", "monitor": "heater", "records": [
                { "tid": "80", "uas": "10", "value": 14200, "min": 0, "max": 40000 }
              ]},
              { "mid": "A1", "records": [
                { "tid": "0B", "uas": "24", "value": ["mf_avg_1", "mf_avg_2", "mf_avg_3", "mf_avg_4"], "min": 0, "max": 65535 },
                { "tid": "0C", "uas": "24", "value": ["mf_cur_1", "mf_cur_2", "mf_cur_3", "mf_cur_4"], "min": 0, "max": 65535 }
              ]},
              { "mid": "A2", "records": [
                { "tid": "0B", "uas": "24", "value": "mf_avg_1", "min": 0, "max": 65535 },
                { "tid": "0C", "uas": "24", "value": "mf_cur_1", "min": 0, "max": 65535 }
              ]},
              { "mid": "A3", "records": [
                { "tid": "0B", "uas": "24", "value": "mf_avg_2", "min": 0, "max": 65535 },
                { "tid": "0C", "uas": "24", "value": "mf_cur_2", "min": 0, "max": 65535 }
              ]},
              { "mid": "A4", "records": [
                { "tid": "0B", "uas": "24", "value": "mf_avg_3", "min": 0, "max": 65535 },
                { "tid": "0C", "uas": "24", "value": "mf_cur_3", "min": 0, "max": 65535 }
              ]},
              { "mid": "A5", "records": [
                { "tid": "0B", "uas": "24", "value": "mf_avg_4", "min": 0, "max": 65535 },
                { "tid": "0C", "uas": "24", "value": "mf_cur_4", "min": 0, "max": 65535 }
              ]}
            ]
          }
        },
        {
          "name": "gearbox",
          "request_header": "7E1",
          "response_header": "7E9",
          "functional": true,
          "mode01": {
            "supported": ["01"],
            "values": {
              "01": { "bytes": "00040000" }
            }
          }
        }
      ]
    }"#;

    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid pack"));
    let transcript = load_golden("car-obd.json");
    let mut rig = GoldenRig::new(1.0, |o| o.pack = Some(pack));

    for step in &transcript.sections[0].steps {
        if step.send != "ATDP" && step.send != "ATDPN" {
            assert_eq!(rig.run_step(step), step.expect);
        }
    }

    let diag_section = transcript
        .sections
        .iter()
        .find(|s| s.name == "diagnostics_lifecycle")
        .expect("diagnostics_lifecycle");
    let mut checked = 0usize;
    for (i, step) in diag_section.steps.iter().enumerate() {
        let actual = rig.run_step(step);
        assert_eq!(
            actual,
            step.expect,
            "diagnostics step {} mismatch at t={} cmd={}",
            i + 1,
            rig.clock.get(),
            step.send
        );
        checked += 1;
    }
    assert_eq!(checked, 194);
}
