//! Tests for UDS services, multi-bus STP routing, bus timing, raw extended
//! addressing, and 100% golden parity with car-uds.json.

mod common;

use std::sync::Arc;

use caruspex_demo::{DemoAdapter, VehiclePack};
use common::{GoldenRig, load_golden};

#[test]
fn uds_and_bus_validation_rejects_unknown_bus_and_refuses_configured_session() {
    let bad_bus = r#"{
      "format": 1,
      "id": "bad-bus",
      "protocol": "6",
      "buses": { "high": { "protocol": "can11" } },
      "units": [{
        "name": "BCM",
        "bus": "no_such_bus",
        "request_header": "726",
        "response_header": "72E"
      }]
    }"#;
    assert!(VehiclePack::from_json(bad_bus).is_err());

    let refuse_pack = r#"{
      "format": 1,
      "id": "refuse-ext",
      "protocol": "6",
      "units": [{
        "name": "ECM",
        "request_header": "7E0",
        "response_header": "7E8",
        "uds": {
          "sessions": ["01", "03"],
          "refuse_sessions": ["03"]
        }
      }]
    }"#;
    let pack = Arc::new(VehiclePack::from_json(refuse_pack).expect("valid pack"));
    let mut rig = GoldenRig::new(10.0, |o| o.pack = Some(pack));
    assert_eq!(rig.ask("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(rig.ask("ATL0"), "OK\r\r>");
    assert_eq!(rig.ask("ATSP6"), "OK\r\r>");
    assert_eq!(rig.ask("ATSH7E0"), "OK\r\r>");
    assert_eq!(rig.ask("1003"), "7F 10 22 \r\r>");
    assert_eq!(rig.ask("1001"), "50 01 00 32 01 F4 \r\r>");
}

#[test]
fn golden_parity_car_uds_all_103_steps() {
    let pack_json = r#"{
      "format": 1,
      "id": "car-uds-parity",
      "protocol": "6",
      "condition": ["vacuum_leak", "misfire", "worn_catalyst"],
      "buses": {
        "high": { "protocol": "can11", "stp": [33], "response_ms": 8, "frame_ms": 1 },
        "medium": { "protocol": "can11", "stp": [53], "response_ms": 18, "frame_ms": 2 },
        "single": { "protocol": "can11", "stp": [63], "response_ms": 30, "frame_ms": 3 }
      },
      "signals": {
        "elapsed": { "builtin": "elapsed" },
        "running": { "builtin": "running" },
        "oil": { "builtin": "oil" },
        "oil_level": { "builtin": "oil_level" },
        "battery": { "builtin": "battery" },
        "speed": { "builtin": "speed" },
        "odometer": { "builtin": "odometer" },
        "starts": { "base": 1834, "steps": [{ "at_s": 2.0, "value": 1835 }] },
        "soot": { "builtin": "elapsed", "then": [{ "curve": { "points": [[0, 9.0], [3600, 15.0]] } }] },
        "regen_km": { "builtin": "odometer", "then": [{ "modulo": 412.0 }] }
      },
      "units": [
        {
          "name": "ECM",
          "bus": "high",
          "request_header": "7E0",
          "response_header": "7E8",
          "functional": true,
          "diagnostics": {
            "clock": "elapsed",
            "faults": [
              { "code": "P0300", "before_clear": "pending", "pending_after_s": 180 },
              { "code": "P0171", "before_clear": "stored", "pending_after_s": 240, "stored_after_s": 600, "permanent": true },
              { "code": "P0420", "before_clear": "stored", "pending_after_s": 420, "stored_after_s": 900, "permanent": true }
            ]
          },
          "uds": {
            "sessions": ["01", "03"],
            "s3_seconds": 5.0,
            "faults_from_diagnostics": true,
            "dids": {
              "F187": { "text": "CX5 906 018 B" },
              "F189": { "text": "0417" },
              "F191": { "text": "H05" },
              "F197": { "text": "ECM 1.4 MPI   " },
              "F18C": { "text": "EM21A0048217" },
              "F190": { "text": "YCXDE15C7MC048217" },
              "1001": { "fields": [{ "bytes": 1, "signal": "oil_level" }] },
              "1002": { "fields": [{ "bytes": 2, "signed": true, "signal": "oil", "scale": 0.1 }] },
              "1003": { "fields": [{ "bytes": 4, "signal": "starts" }] },
              "1004": { "fields": [{ "bytes": 1, "signal": "running" }] },
              "1010": {
                "fields": [
                  { "bytes": 4, "signal": "elapsed", "offset": -2456000, "round": "trunc" },
                  { "bytes": "00000000" },
                  { "bytes": 2, "signal": "battery", "scale": 0.001 },
                  { "bytes": "000000000000" }
                ]
              },
              "114E": { "session": "03", "fields": [{ "bytes": 2, "signed": true, "signal": "soot", "scale": 0.01 }] },
              "1156": { "session": "03", "fields": [{ "bytes": 4, "signal": "regen_km", "scale": 0.001 }] }
            }
          }
        },
        {
          "name": "gearbox",
          "bus": "high",
          "request_header": "7E1",
          "response_header": "7E9",
          "functional": true,
          "uds": {
            "dids": {
              "F187": { "text": "CX6 927 156 A" },
              "F189": { "text": "0203" },
              "F191": { "text": "H03" },
              "F197": { "text": "TCM AT6" },
              "F18C": { "text": "TA21B0009144" }
            }
          }
        },
        {
          "name": "ABS",
          "bus": "high",
          "request_header": "760",
          "response_header": "768",
          "uds": {
            "dids": {
              "F187": { "text": "CX1 614 517 C" },
              "F189": { "text": "0122" },
              "F191": { "text": "H11" },
              "F197": { "text": "ABS/ESP 9.3" },
              "F18C": { "text": "AB21C0031877" },
              "F190": { "text": "YCXDE15C7MC048217" },
              "1011": { "fields": [{ "bytes": 2, "signal": "odometer", "scale": 10.0, "round": "floor" }] }
            },
            "faults": [{ "code": "C0035", "failure_type": "1C", "status": "AF" }],
            "pending_first": { "19": 60 }
          }
        },
        {
          "name": "Airbag",
          "bus": "high",
          "request_header": "737",
          "response_header": "73F",
          "uds": {
            "dids": {
              "F187": { "text": "CX0 959 655 F" },
              "F189": { "text": "0310" },
              "F191": { "text": "H07" },
              "F197": { "text": "AIRBAG 8CH" },
              "F18C": { "text": "SR21D0007730" },
              "F190": { "text": "YCXDE15C7MC048217" }
            },
            "faults": [{ "code": "B0001", "failure_type": "1A", "status": "24" }]
          }
        },
        {
          "name": "Cluster",
          "bus": "high",
          "request_header": "720",
          "response_header": "728",
          "uds": {
            "dids": {
              "F187": { "text": "CX2 920 870 D" },
              "F189": { "text": "0805" },
              "F191": { "text": "H22" },
              "F197": { "text": "INSTRUMENTS" },
              "F18C": { "text": "IC21A0102265" },
              "F190": { "text": "YCXDE15C7MC048217" },
              "1011": { "fields": [{ "bytes": 4, "signal": "odometer", "round": "floor" }] }
            }
          }
        },
        {
          "name": "Climate",
          "bus": "high",
          "request_header": "744",
          "response_header": "74C",
          "uds": {
            "dids": {
              "F187": { "text": "CX8 907 044 A" },
              "F195": { "text": "0109" },
              "F193": { "text": "H04" },
              "F197": { "text": "CLIMATE 2Z" },
              "F18C": { "text": "HV21B0055102" },
              "F190": { "text": "YCXDE15C7MC048217" }
            },
            "faults": [{ "code": "U0100", "failure_type": "00", "status": "28" }]
          }
        },
        {
          "name": "BCM_MS",
          "bus": "medium",
          "request_header": "726",
          "response_header": "72E",
          "uds": {
            "dids": {
              "F187": { "text": "CX7 937 090 B" },
              "F189": { "text": "0214" },
              "F191": { "text": "H09" },
              "F197": { "text": "BODY CTRL MS" },
              "F18C": { "text": "BC21A0077410" },
              "F190": { "text": "YCXDE15C7MC048217" }
            },
            "faults": [{ "code": "B1342", "failure_type": "13", "status": "28" }]
          }
        },
        {
          "name": "BCM_SW",
          "bus": "single",
          "request_header": "241",
          "response_header": "641",
          "uds": {
            "dids": {
              "F187": { "text": "CX7 937 091 A" },
              "F189": { "text": "0104" },
              "F191": { "text": "H02" },
              "F197": { "text": "BODY CTRL SW" },
              "F18C": { "text": "SW21A0019204" },
              "F190": { "text": "YCXDE15C7MC048217" }
            }
          }
        },
        {
          "name": "BMW_DME",
          "bus": "high",
          "request_header": "6F1",
          "response_header": "612",
          "extended_address": { "target": "12", "tester": "F1" },
          "requests": [
            {
              "request": "224402",
              "reply": {
                "prefix": "62440200",
                "fields": [{ "bytes": 1, "signal": "oil", "scale": 0.5 }]
              }
            }
          ]
        },
        {
          "name": "BMW_KOMBI",
          "bus": "high",
          "request_header": "6F1",
          "response_header": "660",
          "extended_address": { "target": "60", "tester": "F1" },
          "requests": [
            {
              "request": "22D107",
              "reply": {
                "prefix": "62D107",
                "fields": [{ "bytes": 2, "signal": "speed", "scale": 0.1 }]
              }
            },
            {
              "request": "22D10D",
              "reply": {
                "prefix": "62D10D",
                "fields": [
                  { "bytes": 4, "signal": "odometer", "round": "trunc" },
                  { "bytes": 4, "signal": "odometer", "round": "trunc" }
                ]
              }
            },
            {
              "request": "22D112",
              "reply": { "bytes": "62D11274" }
            }
          ]
        },
        {
          "name": "TOYOTA_TPMS",
          "bus": "high",
          "request_header": "750",
          "response_header": "758",
          "extended_address": { "target": "2A", "tester": "2A" },
          "requests": [
            {
              "request": "2130",
              "reply": { "bytes": "6130A8A8A2A200" }
            }
          ]
        }
      ]
    }"#;

    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid pack"));
    let transcript = load_golden("car-uds.json");
    let mut rig = GoldenRig::new(1.0, |o| {
        o.adapter = DemoAdapter::ObdLinkMxPlus;
        o.pack = Some(pack);
    });

    let mut checked = 0usize;
    for section in &transcript.sections {
        for (i, step) in section.steps.iter().enumerate() {
            let actual = rig.run_step(step);
            assert_eq!(
                actual,
                step.expect,
                "section {} step {} mismatch at t={} cmd={}",
                section.name,
                i + 1,
                rig.clock.get(),
                step.send
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 103);
}
