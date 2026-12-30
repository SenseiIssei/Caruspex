//! Tests for the `fields` record/bit-field reply encoding primitive.

mod common;

use std::sync::Arc;

use caruspex_demo::{DemoClock, DemoOptions, DemoTransport, VehiclePack};
use common::{GoldenRig, load_golden};

fn ask_pack(pack_json: &str, t: f64, cmds: &[&str]) -> Vec<String> {
    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid pack"));
    let clock = DemoClock::new(t);
    let mut opts = DemoOptions::with_clock(&clock);
    opts.pack = Some(pack);
    let mut rig = GoldenRig {
        clock,
        demo: {
            let mut d = DemoTransport::new(opts);
            use caruspex_link::Transport;
            d.flush_input();
            d
        },
    };
    assert_eq!(rig.ask("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(rig.ask("ATL0"), "OK\r\r>");
    assert_eq!(rig.ask("ATSP6"), "OK\r\r>");
    assert_eq!(rig.ask("ATH1"), "OK\r\r>");
    cmds.iter().map(|c| rig.ask(c)).collect()
}

#[test]
fn fields_bit_packing_signed_little_endian_and_text() {
    let pack = r#"{
      "format": 1,
      "id": "fields-unit-test",
      "protocol": "6",
      "signals": {
        "mil": { "const": 1 },
        "count": { "const": 3 },
        "readiness": { "const": 132 },
        "gear": { "const": 4 },
        "ratio": { "const": 1.375 },
        "soot": { "const": -12.34 },
        "j1939_rpm": { "const": 1200.0 },
        "odo": { "const": 48213.8 }
      },
      "units": [
        {
          "name": "ECM",
          "request_header": "7E0",
          "response_header": "7E8",
          "functional": true,
          "mode01": {
            "supported": ["01", "A4"],
            "values": {
              "01": {
                "fields": [
                  { "bits": 1, "signal": "mil" },
                  { "bits": 7, "signal": "count" },
                  { "bytes": "07E5" },
                  { "bits": 8, "signal": "readiness" }
                ]
              },
              "A4": {
                "fields": [
                  { "bytes": "02" },
                  { "bits": 4, "signal": "gear" },
                  { "bits": 4, "const": 0 },
                  { "bytes": 2, "signal": "ratio", "scale": 0.001 }
                ]
              }
            }
          },
          "requests": [
            {
              "request": "22114E",
              "reply": {
                "prefix": "62114E",
                "fields": [
                  { "bytes": 2, "signal": "soot", "signed": true, "scale": 0.01 }
                ]
              }
            },
            {
              "request": "22F004",
              "reply": {
                "prefix": "62F004",
                "fields": [
                  { "bytes": 2, "signal": "j1939_rpm", "scale": 0.125, "endian": "little" }
                ]
              }
            },
            {
              "request": "221011",
              "reply": {
                "prefix": "621011",
                "fields": [
                  { "bytes": 4, "signal": "odo", "round": "floor" }
                ]
              }
            },
            {
              "request": "22F197",
              "reply": {
                "prefix": "62F197",
                "fields": [
                  { "text": "ECM", "bytes": 6, "pad": " " },
                  { "text": "A", "bytes": 2, "pad": 0 }
                ]
              }
            }
          ]
        }
      ]
    }"#;

    let out = ask_pack(
        pack,
        10.0,
        &[
            "0101", "01A4", "ATSH7E0", "22114E", "22F004", "221011", "22F197",
        ],
    );
    assert_eq!(out[0], "7E8 06 41 01 83 07 E5 84 AA \r\r>");
    assert_eq!(out[1], "7E8 06 41 A4 02 40 05 5F AA \r\r>");
    assert_eq!(out[3], "7E8 05 62 11 4E FB 2E AA AA \r\r>");
    assert_eq!(out[4], "7E8 05 62 F0 04 80 25 AA AA \r\r>");
    assert_eq!(out[5], "7E8 07 62 10 11 00 00 BC 55 \r\r>");
    assert_eq!(
        out[6],
        "7E8 10 0B 62 F1 97 45 43 4D \r7E8 21 20 20 20 41 00 AA AA \r\r>"
    );
}

#[test]
fn fields_loader_rejects_invalid_layouts() {
    let bad_bits = r#"{"format":1,"id":"x","protocol":"6","units":[{"name":"E","request_header":"7E0","response_header":"7E8","functional":true,"mode01":{"supported":["05"],"values":{"05":{"fields":[{"bits":5,"const":1}]}}}}]}"#;
    assert!(VehiclePack::from_json(bad_bits).is_err());

    let bad_le = r#"{"format":1,"id":"x","protocol":"6","units":[{"name":"E","request_header":"7E0","response_header":"7E8","functional":true,"mode01":{"supported":["05"],"values":{"05":{"fields":[{"bits":4,"const":1,"endian":"little"},{"bits":4,"const":0}]}}}}]}"#;
    assert!(VehiclePack::from_json(bad_le).is_err());

    let bad_scale = r#"{"format":1,"id":"x","protocol":"6","units":[{"name":"E","request_header":"7E0","response_header":"7E8","functional":true,"mode01":{"supported":["05"],"values":{"05":{"fields":[{"bytes":1,"const":1,"scale":0}]}}}}]}"#;
    assert!(VehiclePack::from_json(bad_scale).is_err());

    let bad_sig = r#"{"format":1,"id":"x","protocol":"6","units":[{"name":"E","request_header":"7E0","response_header":"7E8","functional":true,"mode01":{"supported":["05"],"values":{"05":{"fields":[{"bytes":1,"signal":"missing"}]}}}}]}"#;
    assert!(VehiclePack::from_json(bad_sig).is_err());
}

#[test]
fn fields_match_builtin_car_golden_mode01_pids_across_all_phases() {
    let pack_json = r#"{
      "format": 1,
      "id": "car-mode01-fields-parity",
      "protocol": "6",
      "condition": ["vacuum_leak", "misfire", "worn_catalyst"],
      "signals": {
        "load": { "builtin": "load" },
        "load_abs": { "builtin": "load_abs" },
        "baro": { "builtin": "baro" },
        "ambient": { "builtin": "ambient" },
        "coolant": { "builtin": "coolant" },
        "map": { "builtin": "map" },
        "rpm": { "builtin": "rpm" },
        "speed": { "builtin": "speed" },
        "iat": { "builtin": "iat" },
        "maf": { "builtin": "maf" },
        "throttle": { "builtin": "throttle" },
        "fuel_level": { "builtin": "fuel_level" },
        "battery": { "builtin": "battery" },
        "oil": { "builtin": "oil" },
        "fuel_rate": { "builtin": "fuel_rate" },
        "odometer": { "builtin": "odometer" }
      },
      "units": [
        {
          "name": "engine",
          "request_header": "7E0",
          "response_header": "7E8",
          "functional": true,
          "mode01": {
            "supported": ["04","05","0B","0C","0D","0F","10","11","13","1C","2F","33","42","43","46","47","51","5C","5E","63","A6"],
            "values": {
              "04": { "fields": [{ "bytes": 1, "signal": "load", "scale": 0.39215686274509803 }] },
              "05": { "fields": [{ "bytes": 1, "signal": "coolant", "offset": -40 }] },
              "0B": { "fields": [{ "bytes": 1, "signal": "map" }] },
              "0C": { "fields": [{ "bytes": 2, "signal": "rpm", "scale": 0.25 }] },
              "0D": { "fields": [{ "bytes": 1, "signal": "speed" }] },
              "0F": { "fields": [{ "bytes": 1, "signal": "iat", "offset": -40 }] },
              "10": { "fields": [{ "bytes": 2, "signal": "maf", "scale": 0.01 }] },
              "11": { "fields": [{ "bytes": 1, "signal": "throttle", "scale": 0.39215686274509803 }] },
              "13": { "fields": [{ "bytes": "03" }] },
              "1C": { "fields": [{ "bytes": "06" }] },
              "2F": { "fields": [{ "bytes": 1, "signal": "fuel_level", "scale": 0.39215686274509803 }] },
              "33": { "fields": [{ "bytes": 1, "signal": "baro" }] },
              "42": { "fields": [{ "bytes": 2, "signal": "battery", "scale": 0.001, "offset": 0.25 }] },
              "43": { "fields": [{ "bytes": 2, "signal": "load_abs", "scale": 0.39215686274509803 }] },
              "46": { "fields": [{ "bytes": 1, "signal": "ambient", "offset": -40 }] },
              "47": { "fields": [{ "bytes": 1, "signal": "throttle", "scale": 0.39215686274509803, "offset": -1.2 }] },
              "51": { "fields": [{ "bytes": "01" }] },
              "5C": { "fields": [{ "bytes": 1, "signal": "oil", "offset": -40 }] },
              "5E": { "fields": [{ "bytes": 2, "signal": "fuel_rate", "scale": 0.05 }] },
              "63": { "fields": [{ "bytes": 2, "const": 150 }] },
              "A6": { "fields": [{ "bytes": 4, "signal": "odometer", "scale": 0.1 }] }
            }
          }
        }
      ]
    }"#;

    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid pack"));
    let transcript = load_golden("car-obd.json");
    let mut rig = GoldenRig::new(1.0, |o| {
        o.pack = Some(pack);
    });

    for step in &transcript.sections[0].steps {
        if step.send != "ATDP" && step.send != "ATDPN" {
            assert_eq!(rig.run_step(step), step.expect);
        }
    }

    let covered: &[&str] = &[
        "0104",
        "0105",
        "010B",
        "010C",
        "010D",
        "010F",
        "0110",
        "0111",
        "0113",
        "011C",
        "012F",
        "0133",
        "0142",
        "0143",
        "0146",
        "0147",
        "0151",
        "015C",
        "015E",
        "0163",
        "01A6",
        "010C0D05",
        "0104050B0C0D0F",
    ];
    let phase_section = transcript
        .sections
        .iter()
        .find(|s| s.name == "mode01_all_phases")
        .expect("mode01_all_phases");
    let mut checked = 0usize;
    for step in &phase_section.steps {
        if let Some(t) = step.at_s {
            rig.clock.set(t);
        }
        if covered.contains(&step.send.as_str()) {
            let actual = rig.ask(&step.send);
            assert_eq!(
                actual,
                step.expect,
                "mismatch at t={} cmd={}",
                rig.clock.get(),
                step.send
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 23 * 9);
}
