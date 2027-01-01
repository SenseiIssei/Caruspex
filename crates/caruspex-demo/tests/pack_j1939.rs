//! Tests for SAE J1939 vehicle pack primitives: broadcasts, PGN requests,
//! BAM and RTS/CTS multi-packet transport, DM11/DM3 clears, address claims,
//! 500 kbit/s bit-rate selection.

mod common;

use std::sync::Arc;

use caruspex_demo::{DemoAdapter, VehiclePack};
use common::GoldenRig;

#[test]
fn j1939_validation_rejects_unknown_broadcast_node_and_dm_node() {
    let bad_bcast = r#"{
      "format": 1,
      "id": "bad-j1939-bcast",
      "protocol": "A",
      "j1939": {
        "nodes": [{ "name": "ENGINE", "address": "00", "identity": "000000003E042000" }],
        "broadcasts": [{ "node": "GHOST", "pgn": "F004", "period_ms": 100 }]
      }
    }"#;
    assert!(VehiclePack::from_json(bad_bcast).is_err());

    let bad_dm = r#"{
      "format": 1,
      "id": "bad-j1939-dm",
      "protocol": "A",
      "signals": { "a": { "j1939_dm": { "node": "GHOST", "metric": "active" } } },
      "j1939": {
        "nodes": [{ "name": "ENGINE", "address": "00", "identity": "000000003E042000" }]
      }
    }"#;
    assert!(VehiclePack::from_json(bad_dm).is_err());
}

#[test]
fn j1939_pack_supports_500kbit_and_competing_tool_address_claim() {
    let pack_json = r#"{
      "format": 1,
      "id": "j1939-500k-tool",
      "protocol": "A",
      "j1939": {
        "bitrate_kbit": 500,
        "nodes": [{ "name": "ENGINE", "address": "00", "identity": "000000003E042000",
          "pgns": { "FEEC": { "fields": [{ "text": "TESTVIN*" }] } } }],
        "tools": [{ "address": "F9", "identity": "0081000000001234", "claim_at_ms": 230 }]
      }
    }"#;
    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid 500k j1939 pack"));
    let mut rig = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.pack = Some(pack);
    });
    assert_eq!(rig.ask("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(rig.ask("ATL0"), "OK\r\r>");
    assert_eq!(rig.ask("ATSPA"), "OK\r\r>");
    assert_eq!(rig.ask("ATH1"), "OK\r\r>");
    assert_eq!(rig.ask("ATCAF0"), "OK\r\r>");
    // At default 250 kbit/s, 500 kbit/s pack returns CAN ERROR
    assert_eq!(rig.ask("ATCP18"), "OK\r\r>");
    assert_eq!(rig.ask("ATSHEAFFFA"), "OK\r\r>");
    assert_eq!(rig.ask("ECFE00"), "CAN ERROR\r\r>");
    // Switch to 500 kbit/s via STPBR500000 -> answers VIN and tool defends F9
    assert_eq!(rig.ask("STPBR500000"), "OK\r\r>");
    let vin_out = rig.ask_monitor("ECFE00");
    assert!(
        vin_out.contains("6 0FEEC 00 54 45 53 54 56 49 4E 2A"),
        "got: {vin_out}"
    );
    assert_eq!(rig.ask("ATSHEEFFF9"), "OK\r\r>");
    let defend = rig.ask_monitor("FFFFFFFFFFFFFFFF");
    assert!(defend.contains("34 12 00 00 00 00 81 00"), "got: {defend}");
}
