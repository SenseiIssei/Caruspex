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
use caruspex_record::{
    CustomPidReader, USER_KEY_BASE, pack_names, pack_pids, pack_values_en, parse_torque_csv,
};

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
        assert!(near(values["SOC"], 80.5));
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
fn a_listened_value_comes_with_its_name() {
    let _lang = language(Language::English);
    let mut bus = tesla();
    bus.frames
        .insert(0x420, vec![vec![0, 0x88, 0, 0, 0, 0, 0, 0]]);
    bus.frames
        .insert(0x002, vec![vec![0x0C, 0x80, 0, 0, 0, 0, 0, 0]]);
    let mut elm = Elm327::new();
    elm.connect(Box::new(bus), "6").expect("connects");
    let pack = pack_pids("subaru-forester-2012");
    let readings = CustomPidReader::new(&mut elm).read_all(&pack);
    let of = |request: &str| {
        let i = pack.iter().position(|p| p.request == request).unwrap();
        &readings[i]
    };
    let gear = of("CAN420");
    assert!(gear.ok && gear.value.value == 8.0);
    assert_eq!(gear.value.text, "P");
    // The wheel was not turned since the engine started.
    assert!(of("CAN002").no_value);
    assert!(!of("CAN422").ok);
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
    // English short names are the same whatever language a parallel test sets.
    let pack = pack_values_en("tesla-model3-y");
    let read = |short: &str, frame: &str| -> Option<f64> {
        let pid = &pack
            .iter()
            .find(|p| p.short_en == short)
            .unwrap_or_else(|| panic!("no value {short}"))
            .pid;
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

#[test]
fn tesla_model_s_battery_from_the_frames_of_the_source() {
    // The default language is German, and other tests of this file switch the
    // global language to English and back while this one runs. The English
    // short names stay the same in every case.
    let pack = pack_values_en("tesla-model-s-x");
    let read = |short: &str, bytes: [u8; 8]| -> Option<f64> {
        let pid = &pack
            .iter()
            .find(|p| p.short_en == short)
            .unwrap_or_else(|| panic!("no value {short}"))
            .pid;
        parse_can_signals(&pid.equation)
            .unwrap()
            .iter()
            .find_map(|s| decode_can_signal(s, &bytes))
            .filter(|v| !pid.no_value.covers(*v) && (pid.min_value..=pid.max_value).contains(v))
    };
    let is = |short: &str, bytes: [u8; 8], wanted: f64| {
        let got = read(short, bytes);
        assert!(got.is_some_and(|v| near(v, wanted)), "{short}: {got:?}");
    };
    // Example frames of the tests of TeslaCanBusInspector.
    let info = [0x80, 0x83, 0x0F, 0xA7, 0x20, 0x4E, 0xFF, 0x03];
    is("Batt V", info, 336.64);
    let charge = [0x1F, 0x2F, 0x1C, 0x00, 0x9F, 0xE9, 0x10, 0x00];
    is("SOC min", charge, 79.9);
    is("SOC", charge, 77.9);
    let energy = [0xCE, 0xB6, 0x08, 0xE2, 0x8B, 0x00, 0xA0, 0x1C];
    is("Full kWh", energy, 71.8);
    is("Energy kWh", energy, 55.7);
    let total = [0xCD, 0x05, 0x59, 0x00, 0x76, 0xB1, 0x4F, 0x00];
    is("Charged kWh", total, 5834.189);
    is("Used kWh", total, 5222.774);
    // Made up after the layout in PiCanScanMyTesla: 4.1 V, 4.08 V, 25 and 20 degrees.
    let cells = [0x02, 0x08, 0x00, 0x82, 0xF8, 0x07, 0x00, 0x78];
    is("Cell V max", cells, 4.1);
    is("Cell V min", cells, 4.08);
    is("Batt T max", cells, 25.0);
    is("Batt T min", cells, 20.0);
    // A message without values shows none.
    for value in &pack {
        let pid = &value.pid;
        if !pid.request.ends_with("3D2") {
            assert_eq!(read(&value.short_en, [0xFF; 8]), None, "{}", value.name_en);
        }
    }
    for short in ["Batt V", "SOC min", "Full kWh", "Cell V min", "Batt T min"] {
        assert_eq!(read(short, [0; 8]), None, "{short}");
    }
}

#[test]
fn every_listened_value_can_reach_its_range() {
    // A wrong offset in the source puts every answer outside the range, and
    // the value would never be shown.
    let mut seen = 0;
    for pack in pack_names() {
        for pid in pack_pids(pack) {
            if !pid.equation.starts_with("DBC:") {
                continue;
            }
            for s in parse_can_signals(&pid.equation).unwrap() {
                let top = 2f64.powi(s.length);
                let (low, high) = if s.is_signed {
                    (-top / 2.0, top / 2.0 - 1.0)
                } else {
                    (0.0, top - 1.0)
                };
                let ends = [low * s.factor + s.offset, high * s.factor + s.offset];
                assert!(
                    ends[0].min(ends[1]) <= pid.max_value && ends[0].max(ends[1]) >= pid.min_value,
                    "{pack}: {} gives {ends:?}, never {} to {}",
                    pid.name,
                    pid.min_value,
                    pid.max_value
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 100, "{seen}");
}
