//! Tests for expanded builtin car/truck simulation signals and signal-driven ATRV.

mod common;

use std::sync::Arc;

use caruspex_demo::VehiclePack;
use common::{GoldenRig, load_golden};

#[test]
fn truck_builtins_and_dynamic_battery_volts_work() {
    let pack_json = r#"{
      "format": 1,
      "id": "truck-signals-test",
      "protocol": "6",
      "battery_volts": { "signal": "batt", "offset": -0.05 },
      "signals": {
        "batt": { "builtin": "battery" },
        "t_rpm": { "builtin": "truck.rpm" },
        "t_speed": { "builtin": "truck.speed" },
        "t_gear": { "builtin": "truck.gear" },
        "t_coolant": { "builtin": "truck.coolant" },
        "t_running": { "builtin": "truck.running" }
      },
      "units": [
        {
          "name": "ECM",
          "request_header": "7E0",
          "response_header": "7E8",
          "functional": true,
          "mode01": {
            "supported": ["05", "0C", "0D"],
            "values": {
              "05": { "fields": [{ "bytes": 1, "signal": "t_coolant", "offset": -40 }] },
              "0C": { "fields": [{ "bytes": 2, "signal": "t_rpm", "scale": 0.25 }] },
              "0D": { "fields": [{ "bytes": 1, "signal": "t_speed" }] }
            }
          }
        }
      ]
    }"#;
    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid pack"));
    let mut rig = GoldenRig::new(1.0, |o| o.pack = Some(pack));
    assert_eq!(rig.ask("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(rig.ask("ATL0"), "OK\r\r>");
    assert_eq!(rig.ask("ATSP6"), "OK\r\r>");

    assert_eq!(rig.ask("010C"), "41 0C 00 00 \r\r>");
    assert_eq!(rig.ask("ATRV"), "12.6V\r\r>");

    rig.clock.set(4.5);
    let crank_v = rig.ask("ATRV");
    assert!(
        crank_v.starts_with("10.") || crank_v.starts_with("11."),
        "crank_v={crank_v}"
    );

    rig.clock.set(100.0); // cruising at 80 km/h
    assert_eq!(rig.ask("010D"), "41 0D 50 \r\r>");
    let chg_v = rig.ask("ATRV");
    assert!(chg_v.starts_with("14."), "chg_v={chg_v}");
}

#[test]
fn battery_volts_rejects_unknown_signal() {
    let bad =
        r#"{"format":1,"id":"x","protocol":"6","battery_volts":{"signal":"missing"},"units":[]}"#;
    assert!(VehiclePack::from_json(bad).is_err());
}

#[test]
fn expanded_signals_match_builtin_car_golden_pids_and_atrv_across_all_phases() {
    let pack_json = r#"{
      "format": 1,
      "id": "car-signals-parity",
      "protocol": "6",
      "condition": ["vacuum_leak", "misfire", "worn_catalyst"],
      "battery_volts": { "signal": "battery", "offset": -0.05 },
      "signals": {
        "fuel_status": { "builtin": "fuel_status" },
        "load": { "builtin": "load" },
        "load_abs": { "builtin": "load_abs" },
        "baro": { "builtin": "baro" },
        "ambient": { "builtin": "ambient" },
        "coolant": { "builtin": "coolant" },
        "stft": { "builtin": "stft" },
        "ltft": { "builtin": "ltft" },
        "map": { "builtin": "map" },
        "rpm": { "builtin": "rpm" },
        "speed": { "builtin": "speed" },
        "timing": { "builtin": "timing" },
        "iat": { "builtin": "iat" },
        "maf": { "builtin": "maf" },
        "throttle": { "builtin": "throttle_abs" },
        "o2down": { "builtin": "o2down" },
        "run_time": { "builtin": "run_time" },
        "elapsed": { "builtin": "elapsed" },
        "rail": { "builtin": "rail" },
        "fuel_level": { "builtin": "fuel_level" },
        "cat_temp": { "builtin": "cat_temp" },
        "battery": { "builtin": "battery" },
        "lambda": { "builtin": "lambda" },
        "throttle_rel": { "builtin": "throttle_rel" },
        "pedal_d": { "builtin": "pedal_d" },
        "pedal_e": { "builtin": "pedal_e" },
        "throttle_cmd": { "builtin": "throttle_cmd" },
        "oil": { "builtin": "oil" },
        "fuel_rate": { "builtin": "fuel_rate" },
        "torque_demand": { "builtin": "torque_demand" },
        "torque_actual": { "builtin": "torque_actual" },
        "odometer": { "builtin": "odometer" },
        "gear": { "builtin": "gear" },
        "gear_ratio": { "builtin": "gear_ratio" }
      },
      "units": [
        {
          "name": "engine",
          "request_header": "7E0",
          "response_header": "7E8",
          "functional": true,
          "mode01": {
            "supported": [
              "03","04","05","06","07","0B","0C","0D","0E","0F","10","11","13","15","1C","1F",
              "23","2F","33","3C","42","43","44","45","46","47","49","4A","4C","51","5C","5E",
              "61","62","63","7F","A6"
            ],
            "values": {
              "03": { "fields": [{ "bytes": 1, "signal": "fuel_status" }, { "bytes": "00" }] },
              "04": { "fields": [{ "bytes": 1, "signal": "load", "scale": 0.39215686274509803 }] },
              "05": { "fields": [{ "bytes": 1, "signal": "coolant", "offset": -40 }] },
              "06": { "fields": [{ "bytes": 1, "signal": "stft", "scale": 0.78125, "offset": -100 }] },
              "07": { "fields": [{ "bytes": 1, "signal": "ltft", "scale": 0.78125, "offset": -100 }] },
              "0B": { "fields": [{ "bytes": 1, "signal": "map" }] },
              "0C": { "fields": [{ "bytes": 2, "signal": "rpm", "scale": 0.25 }] },
              "0D": { "fields": [{ "bytes": 1, "signal": "speed" }] },
              "0E": { "fields": [{ "bytes": 1, "signal": "timing", "scale": 0.5, "offset": -64 }] },
              "0F": { "fields": [{ "bytes": 1, "signal": "iat", "offset": -40 }] },
              "10": { "fields": [{ "bytes": 2, "signal": "maf", "scale": 0.01 }] },
              "11": { "fields": [{ "bytes": 1, "signal": "throttle", "scale": 0.39215686274509803 }] },
              "13": { "fields": [{ "bytes": "03" }] },
              "15": { "fields": [{ "bytes": 1, "signal": "o2down", "scale": 0.005 }, { "bytes": "FF" }] },
              "1C": { "fields": [{ "bytes": "06" }] },
              "1F": { "fields": [{ "bytes": 2, "signal": "run_time" }] },
              "23": { "fields": [{ "bytes": 2, "signal": "rail", "scale": 10 }] },
              "2F": { "fields": [{ "bytes": 1, "signal": "fuel_level", "scale": 0.39215686274509803 }] },
              "33": { "fields": [{ "bytes": 1, "signal": "baro" }] },
              "3C": { "fields": [{ "bytes": 2, "signal": "cat_temp", "scale": 0.1, "offset": -40 }] },
              "42": { "fields": [{ "bytes": 2, "signal": "battery", "scale": 0.001, "offset": 0.25 }] },
              "43": { "fields": [{ "bytes": 2, "signal": "load_abs", "scale": 0.39215686274509803 }] },
              "44": { "fields": [{ "bytes": 2, "signal": "lambda", "scale": 0.000030517578125 }] },
              "45": { "fields": [{ "bytes": 1, "signal": "throttle_rel", "scale": 0.39215686274509803 }] },
              "46": { "fields": [{ "bytes": 1, "signal": "ambient", "offset": -40 }] },
              "47": { "fields": [{ "bytes": 1, "signal": "throttle", "scale": 0.39215686274509803, "offset": -1.2 }] },
              "49": { "fields": [{ "bytes": 1, "signal": "pedal_d", "scale": 0.39215686274509803 }] },
              "4A": { "fields": [{ "bytes": 1, "signal": "pedal_e", "scale": 0.39215686274509803 }] },
              "4C": { "fields": [{ "bytes": 1, "signal": "throttle_cmd", "scale": 0.39215686274509803 }] },
              "51": { "fields": [{ "bytes": "01" }] },
              "5C": { "fields": [{ "bytes": 1, "signal": "oil", "offset": -40 }] },
              "5E": { "fields": [{ "bytes": 2, "signal": "fuel_rate", "scale": 0.05 }] },
              "61": { "fields": [{ "bytes": 1, "signal": "torque_demand", "offset": -125 }] },
              "62": { "fields": [{ "bytes": 1, "signal": "torque_actual", "offset": -125 }] },
              "63": { "fields": [{ "bytes": 2, "const": 150 }] },
              "7F": { "fields": [
                { "bytes": "03" },
                { "bytes": 4, "signal": "elapsed", "offset": -4132800 },
                { "bytes": 4, "const": 826500 },
                { "bytes": 4, "const": 0 }
              ]},
              "A6": { "fields": [{ "bytes": 4, "signal": "odometer", "scale": 0.1 }] }
            }
          }
        },
        {
          "name": "gearbox",
          "request_header": "7E1",
          "response_header": "7E9",
          "functional": true,
          "mode01": {
            "supported": ["A4"],
            "values": {
              "A4": { "fields": [
                { "bytes": "03" },
                { "bits": 4, "signal": "gear" },
                { "bits": 4, "const": 0 },
                { "bytes": 2, "signal": "gear_ratio", "scale": 0.001 }
              ]}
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

    let covered: &[&str] = &[
        "ATRV",
        "0103",
        "0104",
        "0105",
        "0106",
        "0107",
        "010B",
        "010C",
        "010D",
        "010E",
        "010F",
        "0110",
        "0111",
        "0113",
        "0115",
        "011C",
        "011F",
        "0123",
        "012F",
        "0133",
        "013C",
        "0142",
        "0143",
        "0144",
        "0145",
        "0146",
        "0147",
        "0149",
        "014A",
        "014C",
        "0151",
        "015C",
        "015E",
        "0161",
        "0162",
        "0163",
        "017F",
        "01A4",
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
    assert_eq!(checked, 41 * 9);
}
