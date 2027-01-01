//! Tests for per-unit Mode 09 info-type tables and golden parity with car-obd.json.

mod common;

use std::sync::Arc;

use caruspex_demo::VehiclePack;
use common::{GoldenRig, load_golden};

#[test]
fn mode09_validation_and_multi_range_masks() {
    // Unknown signal inside mode09 fields is a fatal error.
    let bad_sig = r#"{
      "format": 1,
      "id": "m09-bad-sig",
      "protocol": "6",
      "units": [{
        "name": "ECM",
        "request_header": "7E0",
        "response_header": "7E8",
        "functional": true,
        "mode09": {
          "17": { "count": 1, "fields": [{ "bytes": 4, "signal": "missing_sig" }] }
        }
      }]
    }"#;
    assert!(VehiclePack::from_json(bad_sig).is_err());

    // Support-mask key (00) is rejected cleanly as a problem.
    let mask_key = r#"{
      "format": 1,
      "id": "m09-mask-key",
      "protocol": "6",
      "units": [{
        "name": "ECM",
        "request_header": "7E0",
        "response_header": "7E8",
        "functional": true,
        "mode09": {
          "00": { "bytes": "00000000" },
          "04": { "count": 1, "text": "CAL1", "pad": 16 }
        }
      }]
    }"#;
    assert!(VehiclePack::from_json(mask_key).is_err());

    // Info type above 0x20 generates 0920 mask and sets continuation bit in 0900.
    let high_id = r#"{
      "format": 1,
      "id": "m09-high-id",
      "protocol": "6",
      "units": [{
        "name": "ECM",
        "request_header": "7E0",
        "response_header": "7E8",
        "functional": true,
        "mode09": {
          "04": { "count": 1, "text": "CAL1", "pad": 8 },
          "21": { "count": 1, "bytes": "DEADBEEF" }
        }
      }]
    }"#;
    let pack = Arc::new(VehiclePack::from_json(high_id).expect("valid pack"));
    let mut rig = GoldenRig::new(10.0, |o| o.pack = Some(pack));
    assert_eq!(rig.ask("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(rig.ask("ATL0"), "OK\r\r>");
    assert_eq!(rig.ask("ATSP6"), "OK\r\r>");
    assert_eq!(rig.ask("0900"), "49 00 10 00 00 01 \r\r>");
    assert_eq!(rig.ask("0920"), "49 20 80 00 00 00 \r\r>");
    assert_eq!(rig.ask("0921"), "49 21 01 DE AD BE EF \r\r>");
    assert_eq!(rig.ask("0940"), "NO DATA\r\r>");
}

#[test]
fn mode09_legacy_vin_fallback_preserved_when_omitted() {
    let pack_json = r#"{
      "format": 1,
      "id": "m09-legacy-vin",
      "protocol": "6",
      "vin": "YCXDE15C7MC048217",
      "units": [{
        "name": "ECM",
        "request_header": "7E0",
        "response_header": "7E8",
        "functional": true
      }]
    }"#;
    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid pack"));
    let mut rig = GoldenRig::new(10.0, |o| o.pack = Some(pack));
    assert_eq!(rig.ask("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(rig.ask("ATL0"), "OK\r\r>");
    assert_eq!(rig.ask("ATSP6"), "OK\r\r>");
    assert_eq!(rig.ask("0900"), "49 00 40 00 00 00 \r\r>");
    assert!(rig.ask("0902").contains("49 02 01 59 43 58"));
}

#[test]
fn golden_parity_car_obd_mode09_section() {
    let pack_json = r#"{
      "format": 1,
      "id": "car-mode09-parity",
      "protocol": "6",
      "condition": ["vacuum_leak", "misfire", "worn_catalyst"],
      "signals": {
        "distance_km": { "builtin": "distance_km" },
        "odometer": { "builtin": "odometer" },
        "litres_used": { "builtin": "litres_used" }
      },
      "units": [
        {
          "name": "ECM",
          "request_header": "7E0",
          "response_header": "7E8",
          "functional": true,
          "mode09": {
            "02": { "count": 1, "text": "YCXDE15C7MC048217", "pad": 17 },
            "04": { "count": 1, "text": "CX5EM21A0417", "pad": 16 },
            "06": { "count": 1, "bytes": "5E710C93" },
            "08": {
              "count": 16,
              "fields": [
                { "bytes": 2, "const": 214 },
                { "bytes": 2, "const": 612 },
                { "bytes": 2, "const": 41 },
                { "bytes": 2, "const": 198 },
                { "bytes": 2, "const": 0 },
                { "bytes": 2, "const": 0 },
                { "bytes": 2, "const": 77 },
                { "bytes": 2, "const": 198 },
                { "bytes": 2, "const": 0 },
                { "bytes": 2, "const": 0 },
                { "bytes": 2, "const": 35 },
                { "bytes": 2, "const": 198 },
                { "bytes": 2, "const": 0 },
                { "bytes": 2, "const": 0 },
                { "bytes": 2, "const": 9 },
                { "bytes": 2, "const": 198 }
              ]
            },
            "0A": { "count": 1, "text": "ECM\u0000-EngineControl", "pad": 20 },
            "17": {
              "count": 1,
              "fields": [
                { "bytes": 4, "signal": "distance_km", "offset": -1842.0, "scale": 0.1 },
                { "bytes": 4, "signal": "odometer", "offset": 6.0, "scale": 0.1 },
                { "bytes": 4, "signal": "litres_used", "offset": -125.3, "scale": 0.01 },
                { "bytes": 4, "signal": "litres_used", "offset": -3485.6, "scale": 0.01 }
              ]
            }
          }
        },
        {
          "name": "gearbox",
          "request_header": "7E1",
          "response_header": "7E9",
          "functional": true,
          "mode09": {
            "04": { "count": 1, "text": "CX6AT21B0203", "pad": 16 },
            "06": { "count": 1, "bytes": "2B9047D1" },
            "0A": { "count": 1, "text": "TCM\u0000-TransmissionCtl", "pad": 20 }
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

    let m09_section = transcript
        .sections
        .iter()
        .find(|s| s.name == "mode09")
        .expect("mode09 section");
    let mut checked = 0usize;
    for step in &m09_section.steps {
        let actual = rig.run_step(step);
        assert_eq!(
            actual,
            step.expect,
            "mode09 mismatch at t={} cmd={}",
            rig.clock.get(),
            step.send
        );
        checked += 1;
    }
    assert_eq!(checked, 21);
}
