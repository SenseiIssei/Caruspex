//! Tests for Group H: pack variants, writable UDS DIDs (2E), and DemoService hooks.

mod common;

use std::sync::Arc;

use caruspex_demo::service::WriteTrouble;
use caruspex_demo::{DemoAdapter, DemoService, PackSession, VehiclePack};
use common::GoldenRig;

const VARIANT_CAR_PACK: &str = r#"{
  "format": 1,
  "id": "variant-car-test",
  "protocol": "6",
  "battery_volts": { "signal": "battery", "offset": -0.05 },
  "signals": {
    "rpm": { "builtin": "rpm" },
    "battery": { "builtin": "battery" }
  },
  "units": [
    {
      "name": "ECM",
      "request_header": "7E0",
      "response_header": "7E8",
      "functional": true,
      "mode01": {
        "supported": ["0C", "42"],
        "values": {
          "0C": { "signal": "rpm", "encode": "u16" },
          "42": { "fields": [{ "signal": "battery", "bytes": 2, "scale": 0.001 }] }
        }
      },
      "uds": {
        "sessions": ["01", "03"],
        "s3_seconds": 5.0,
        "dids": {
          "F190": { "text": "TESTCARVIN0000001" }
        },
        "writes": {
          "FD10": { "bytes": 4, "initial": "04B00015" }
        }
      }
    },
    {
      "name": "TCM",
      "request_header": "7E1",
      "response_header": "7E9",
      "functional": true,
      "mode01": {
        "supported": ["0C"],
        "values": {
          "0C": { "signal": "rpm", "encode": "u16" }
        }
      }
    },
    {
      "name": "SERVICE",
      "request_header": "690",
      "response_header": "698",
      "service_hook": true
    }
  ],
  "variants": {
    "no_gearbox": {
      "remove_units": ["TCM"]
    },
    "refuse_extended": {
      "refuse_sessions": { "ECM": ["03"] }
    }
  }
}"#;

#[test]
fn variant_validation_rejects_bad_references() {
    let bad_remove = r#"{
      "format": 1, "id": "v1", "protocol": "6", "units": [],
      "variants": { "bad": { "remove_units": ["GHOST"] } }
    }"#;
    assert!(VehiclePack::from_json(bad_remove).is_err());

    let bad_refuse = r#"{
      "format": 1, "id": "v2", "protocol": "6",
      "units": [{ "name": "ECM", "request_header": "7E0", "response_header": "7E8" }],
      "variants": { "bad": { "refuse_sessions": { "ECM": ["03"] } } }
    }"#;
    assert!(VehiclePack::from_json(bad_refuse).is_err());

    let bad_tools = r#"{
      "format": 1, "id": "v3", "protocol": "6", "units": [],
      "variants": { "bad": { "j1939_tools": [{ "address": "F9", "identity": "0081000000001234" }] } }
    }"#;
    assert!(VehiclePack::from_json(bad_tools).is_err());

    let bad_sig = r#"{
      "format": 1, "id": "v4", "protocol": "6", "units": [],
      "variants": { "bad": { "signals": { "x": { "builtin": "not_a_real_builtin" } } } }
    }"#;
    assert!(VehiclePack::from_json(bad_sig).is_err());
}

#[test]
fn no_gearbox_and_refuse_extended_variants_wire_from_demo_options() {
    let pack = Arc::new(VehiclePack::from_json(VARIANT_CAR_PACK).expect("valid pack"));

    // Default: both ECM and TCM answer functional 010C, and 10 03 succeeds.
    let mut rig = GoldenRig::new(10.0, |o| {
        o.pack = Some(pack.clone());
    });
    rig.ask("ATE0");
    rig.ask("ATL0");
    rig.ask("ATH1");
    rig.ask("ATSP6");
    let both = rig.ask("010C");
    assert!(both.contains("7E8"), "expected ECM: {both}");
    assert!(both.contains("7E9"), "expected TCM: {both}");
    rig.ask("ATSH7E0");
    assert!(rig.ask("1003").contains("50 03"), "expected 50 03");

    // transmission_ecu = false + refuse_extended_session = true
    let mut rig2 = GoldenRig::new(10.0, |o| {
        o.pack = Some(pack.clone());
        o.transmission_ecu = false;
        o.refuse_extended_session = true;
    });
    rig2.ask("ATE0");
    rig2.ask("ATL0");
    rig2.ask("ATH1");
    rig2.ask("ATSP6");
    let ecm_only = rig2.ask("010C");
    assert!(ecm_only.contains("7E8"), "expected ECM: {ecm_only}");
    assert!(
        !ecm_only.contains("7E9"),
        "TCM should be removed: {ecm_only}"
    );
    rig2.ask("ATSH7E0");
    assert!(rig2.ask("1003").contains("7F 10 22"), "expected 7F 10 22");

    // Explicit VehiclePack::with_variant rejects unknown names.
    assert!(pack.with_variant("missing").is_err());
}

#[test]
fn unknown_variant_in_demo_options_is_reported_as_an_error() {
    let pack = Arc::new(VehiclePack::from_json(VARIANT_CAR_PACK).expect("valid pack"));
    let clock = caruspex_demo::DemoClock::new(10.0);

    let mut options = caruspex_demo::DemoOptions::with_clock(&clock);
    options.pack = Some(pack.clone());
    options.variants = vec!["no_such_variant".to_string()];
    let demo = caruspex_demo::DemoTransport::new(options);
    assert_eq!(
        demo.pack_error(),
        Some(r#"unknown variant "no_such_variant" in pack "variant-car-test""#)
    );

    // A defined variant, also together with a switch-selected one, is no error.
    let mut options = caruspex_demo::DemoOptions::with_clock(&clock);
    options.pack = Some(pack.clone());
    options.variants = vec!["refuse_extended".to_string()];
    options.transmission_ecu = false;
    let demo = caruspex_demo::DemoTransport::new(options);
    assert_eq!(demo.pack_error(), None);

    // Without a pack there is nothing to apply variants to.
    let demo = caruspex_demo::DemoTransport::new(caruspex_demo::DemoOptions::with_clock(&clock));
    assert_eq!(demo.pack_error(), None);
}

#[test]
fn writable_uds_did_reads_writes_validates_length_and_persists_with_session() {
    let pack = Arc::new(VehiclePack::from_json(VARIANT_CAR_PACK).expect("valid pack"));
    let session = PackSession::new();
    let mut rig = GoldenRig::new(10.0, |o| {
        o.pack = Some(pack.clone());
        o.session = Some(session.clone());
    });
    rig.ask("ATE0");
    rig.ask("ATL0");
    rig.ask("ATSP6");
    rig.ask("ATSH7E0");
    assert_eq!(rig.ask("22FD10"), "62 FD 10 04 B0 00 15 \r\r>");
    // Wrong length -> NRC 13
    assert_eq!(rig.ask("2EFD100102"), "7F 2E 13 \r\r>");
    // Valid 4-byte write -> 6E FD 10, then 22 FD 10 returns new bytes
    assert_eq!(rig.ask("2EFD1011223344"), "6E FD 10 \r\r>");
    assert_eq!(rig.ask("22FD10"), "62 FD 10 11 22 33 44 \r\r>");
}

#[test]
fn service_hook_and_engine_off_and_volts_work_in_pack_mode() {
    let pack = Arc::new(VehiclePack::from_json(VARIANT_CAR_PACK).expect("valid pack"));
    let svc = DemoService::default();

    let mut rig = GoldenRig::new(20.0, |o| {
        o.pack = Some(pack.clone());
        o.service = svc.clone();
    });
    rig.ask("ATE0");
    rig.ask("ATL0");
    rig.ask("ATSP6");

    // Engine off zeros RPM; fixed voltage overrides both ATRV and Mode 01 PID 42.
    svc.set_engine_off(true);
    svc.set_volts(Some(11.4));
    // Functional 010C: the ECM and the TCM both answer, both with RPM 0.
    assert_eq!(rig.ask("010C"), "41 0C 00 00 \r41 0C 00 00 \r\r>");
    assert_eq!(rig.ask("ATRV"), "11.3V\r\r>");
    assert_eq!(rig.ask("0142"), "41 42 2C 88 \r\r>");

    // Service unit on 690 handles read, write, and trouble injection.
    rig.ask("ATSH690");
    assert_eq!(rig.ask("22FD10"), "62 FD 10 04 B0 00 15 \r\r>");
    assert_eq!(rig.ask("2EFD1000010002"), "6E FD 10 \r\r>");
    assert_eq!(svc.value(), [0x00, 0x01, 0x00, 0x02]);
    assert_eq!(svc.writes(), 1);

    svc.set_trouble(WriteTrouble::Refuses);
    assert_eq!(rig.ask("2EFD1000030004"), "7F 2E 22 \r\r>");
    assert_eq!(svc.value(), [0x00, 0x01, 0x00, 0x02]);
}

#[test]
fn j1939_variants_apply_odometer_mismatch_and_tool_on_f9() {
    let j1939_pack_json = r#"{
      "format": 1,
      "id": "j1939-variant-test",
      "protocol": "A",
      "signals": {
        "dash_offset": { "const": 0 },
        "dash_km": { "math": { "op": "add", "args": [500000, "dash_offset"] } }
      },
      "j1939": {
        "bitrate_kbit": 250,
        "nodes": [{
          "name": "CLUSTER",
          "address": "17",
          "identity": "0000000000000017",
          "pgns": {
            "FEC1": { "fields": [{ "signal": "dash_km", "bytes": 4, "scale": 0.005, "endian": "little" }, { "bytes": "FFFFFFFF" }] }
          }
        }]
      },
      "variants": {
        "odometer_mismatch": {
          "signals": { "dash_offset": { "const": -200000 } }
        },
        "tool_on_f9": {
          "j1939_tools": [{ "address": "F9", "identity": "0081000000001234", "claim_at_ms": 230 }]
        }
      }
    }"#;
    let pack = Arc::new(VehiclePack::from_json(j1939_pack_json).expect("valid j1939 pack"));

    // Odometer mismatch via DemoOptions::truck_odometer_mismatch + tool_on_f9 via variants
    let mut rig = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.pack = Some(pack.clone());
        o.truck_odometer_mismatch = true;
        o.variants = vec!["tool_on_f9".to_string()];
    });
    rig.ask("ATE0");
    rig.ask("ATL0");
    rig.ask("ATSPA");
    rig.ask("ATH1");
    rig.ask("ATCAF0");
    rig.ask("ATCP18");
    rig.ask("ATSHEA17F9");
    // 300,000 km / 0.005 = 60,000,000 = 0x03938700 -> little endian: 00 87 93 03
    let odo = rig.ask_monitor("C1FE00");
    assert!(
        odo.contains("00 87 93 03 FF FF FF FF"),
        "expected 300,000 km: {odo}"
    );

    // Competing tool defends F9
    rig.ask("ATSHEEFFF9");
    let defend = rig.ask_monitor("FFFFFFFFFFFFFFFF");
    assert!(
        defend.contains("34 12 00 00 00 00 81 00"),
        "expected F9 tool claim: {defend}"
    );
}
