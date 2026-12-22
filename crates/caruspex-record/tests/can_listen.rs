// The listen-only connection to a car without OBD answers and the Tesla pack
// read end to end through the ordinary reader, plus broadcast values in an
// imported CSV (tests/test_can_signals.cpp). The DBC signal tests live in
// caruspex-net.

mod common;

use std::collections::BTreeMap;

use caruspex_i18n::Language;
use caruspex_link::Elm327;
use caruspex_net::{decode_can_signal, parse_can_signals};
use caruspex_protocols::Obd2;
use caruspex_record::{CustomPidReader, USER_KEY_BASE, pack_pids, parse_torque_csv};

use common::{language, near, tesla};

#[test]
fn a_car_without_obd_answers_but_with_bus_traffic_is_connected_for_listening() {
    let _lang = language(Language::English);
    for headers in [false, true] {
        let mut elm = Elm327::new();
        elm.connect(Box::new(tesla()), "6").expect("connects");
        assert!(elm.listen_only());
        assert!(elm.protocol_text().contains("listen only"));
        if headers {
            assert!(elm.set_headers(true));
        }

        let frames = elm.capture_frames(0x332, 300, 10);
        assert!(frames.len() >= 2);
        assert_eq!(frames[0].len(), 6);

        let mut obd = Obd2::new(&mut elm);
        assert_eq!(obd.read_vin(), "5YJ3E1EA7KF123456");

        // The Tesla pack through the ordinary reader.
        let pack = pack_pids("tesla-model3-y");
        assert!(pack.len() >= 10);
        let mut reader = CustomPidReader::new(&mut elm);
        let mut values: BTreeMap<String, f64> = BTreeMap::new();
        for r in reader.read_all(&pack) {
            if !r.ok {
                continue;
            }
            for p in &pack {
                if p.key == r.value.key {
                    values.insert(p.short_name.clone(), r.value.value);
                }
            }
        }
        assert!(near(values["Batt V"], 384.16));
        assert!(near(values["Batt A"], 20.0));
        assert!(near(values["SOC display"], 80.5));
        assert!(near(values["SOC BMS"], 80.7));
        assert!(near(values["BOL kWh"], 82.0));
        assert!(near(values["Full kWh"], 74.6));
        assert!(near(values["Energy kWh"], 60.1));
        assert!(near(values["Cell V max"], 4.1));
        assert!(near(values["Cell V min"], 4.08));
        assert!(near(values["Batt T max"], 25.0));
        assert!(near(values["Batt T min"], 20.0));
        // Not on this bus: no value, an explanation instead.
        assert!(!values.contains_key("Speed"));
    }
}

#[test]
fn broadcast_values_in_an_imported_csv() {
    let _lang = language(Language::German);
    let (pids, errors) = parse_torque_csv(
        "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
         Pack voltage,PackV,CAN132,\"DBC:0|16@1+(0.01,0)\",0,500,V,\n\
         Broken,X,CAN132,\"DBC:nonsense\",0,1,V,\n",
        USER_KEY_BASE,
    );
    assert_eq!(pids.len(), 1);
    assert_eq!(pids[0].request, "CAN132");
    assert_eq!(errors.len(), 1);
}

#[test]
fn tesla_energies_in_every_layout_of_message_352() {
    let pack = pack_pids("tesla-model3-y");
    let read = |short: &str, frame: &str| -> Option<f64> {
        let pid = pack.iter().find(|p| p.short_name == short).unwrap();
        let bytes: Vec<u8> = (0..frame.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&frame[i..i + 2], 16).unwrap())
            .collect();
        parse_can_signals(&pid.equation)
            .unwrap()
            .iter()
            .find_map(|s| decode_can_signal(s, &bytes))
            .filter(|v| !pid.no_value.covers(*v))
    };
    // Frames recorded on a Model 3 in 2022 and 2025 (see the pack file).
    for (frame, full, left) in [
        ("17FBD6B7BE350112", 79.1, 73.5),
        ("0000390EB0069E06", 72.82, 34.24),
        ("0000300E410B410B", 72.64, 57.62),
        ("00003C0E0E080F08", 72.88, 41.24),
    ] {
        assert!(near(read("Full kWh", frame).unwrap(), full), "{frame}");
        assert!(near(read("Energy kWh", frame).unwrap(), left), "{frame}");
    }
    // The other pages, and the layout of 2019 that no recording proves.
    for frame in [
        "010047019E06C904",
        "021806040648E034",
        "02230B230B802062",
        "02B207AE07487043",
        "EE96524A29028A00",
    ] {
        assert_eq!(read("Full kWh", frame), None, "{frame}");
        assert_eq!(read("Energy kWh", frame), None, "{frame}");
    }
}
