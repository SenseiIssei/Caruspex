//! The Obd2 and K-line parts of tests/test_protocol.cpp and the Obd2 part of
//! tests/test_obd_on_uds.cpp. The parser and table cases of those files are
//! ported in caruspex-link and caruspex-data.

mod common;

use caruspex_data::dtc::{describe_dtc, lookup_dtc};
use caruspex_data::pids::find_pid;
use caruspex_data::vag_faults::describe_vag_fault;
use caruspex_i18n::{Language, language as active_language, set_language};
use caruspex_link::{Elm327, HeaderFormat, decode_messages};
use caruspex_protocols::kwp1281::{Ecu, decode_measurement, ecu_name};
use caruspex_protocols::kwp2000::negative_response_text;
use caruspex_protocols::obd2::{Fault, Obd2, full_code};
use common::*;

fn fault_elm() -> Elm327 {
    let mut elm = Elm327::new();
    elm.connect(Box::new(FaultTransport::default()), "6")
        .expect("connects");
    elm
}

fn read_test_faults() -> Vec<Fault> {
    let mut elm = fault_elm();
    Obd2::new(&mut elm).read_faults().expect("faults")
}

#[test]
fn oxygen_sensor_test_and_k_line_monitoring_are_decoded() {
    let _lang = german();
    let mut elm = fault_elm();
    let mut obd = Obd2::new(&mut elm);

    // Mode 05: one byte per value, 0.005 V per bit.
    let o2 = obd.read_oxygen_sensor_tests().expect("results");
    assert_eq!(o2.len(), 1);
    assert_eq!(o2[0].test_id, 0x01);
    assert_eq!(o2[0].sensor, 1);
    assert!(approx(o2[0].value, 0.700));
    assert_eq!(o2[0].unit, "V");

    // Mode 06 without CAN: ID, component, value, lower and upper limit.
    let monitor = obd.read_monitor_results().expect("results");
    assert_eq!(monitor.len(), 1);
    assert!(approx(monitor[0].value, 0.750));
    assert!(approx(monitor[0].minimum, 0.400));
    assert!(approx(monitor[0].maximum, 1.000));
    assert!(monitor[0].passed);
}

#[test]
fn core_texts_follow_the_active_language() {
    let _lang = german();
    assert_eq!(active_language(), Language::German);

    // German is the default.
    let faults = read_test_faults();
    assert_eq!(faults.len(), 2);
    assert_eq!(faults[0].kind, "gespeichert");
    assert_eq!(faults[1].kind, "sporadisch");

    set_language(Language::English);
    // Protocol and adapter messages from the core itself.
    let faults = read_test_faults();
    assert_eq!(faults.len(), 2);
    assert_eq!(faults[0].code, "P0507");
    assert_eq!(faults[0].kind, "stored");
    assert_eq!(faults[1].kind, "intermittent");
    assert_eq!(ecu_name(Ecu::Engine), "01 Engine");
    assert!(negative_response_text(0x22).contains("Conditions not correct"));
    assert!(
        decode_messages(&["NO DATA"], 0x01, HeaderFormat::None)
            .message
            .contains("does not support")
    );
    assert_eq!(decode_measurement(0x01, 0x40, 0x64).label, "Engine speed");

    // Data tables, resolved through the public lookups.
    assert!(find_pid(0x0C).unwrap().name.contains("Engine"));
    assert!(describe_dtc("P0171").contains("lean"));
    let vag = describe_vag_fault(16486, 0x01);
    assert!(vag.contains("P0102"));
    assert!(!vag.contains("Luftmassenmesser"));

    set_language(Language::German);
    assert_eq!(ecu_name(Ecu::Engine), "01 Motor");
    assert!(describe_dtc("P0171").contains("mager"));
}

#[test]
fn obd_on_uds_detected_at_connect_classic_results_from_uds_answers() {
    let _lang = language(Language::English);
    for headers in [false, true] {
        let mut car = scripted_uds_car();
        let sent = car.sent.clone();
        // The codes are gone when they are read again after the clearing.
        car.replies.get_mut("19423308FF").unwrap().push(reply(
            &["59 42 33 FF E0 04"],
            &["7E8 06 59 42 33 FF E0 04 AA"],
        ));
        let mut elm = Elm327::new();
        elm.connect(Box::new(car), "6").expect("connects");
        assert!(elm.obd_on_uds(), "headers {headers}");
        if headers {
            assert!(elm.set_headers(true));
        }

        let mut obd = Obd2::new(&mut elm);
        let pids = obd.supported_pids();
        assert!(pids.contains(&0x0C));
        assert!(pids.contains(&0x05));

        let rpm = obd.read_live(0x0C).expect("rpm");
        assert_eq!(rpm.value, 800.0); // 0x0C80 / 4
        let coolant = obd.read_live(0x05).expect("coolant"); // after one "busy" answer
        assert_eq!(coolant.value, 83.0);
        assert_eq!(count_sent(&sent, "22F405"), 2);

        assert_eq!(obd.read_vin(), "WAUZZZ8V5LA012345");

        let codes: Vec<String> = obd
            .read_faults()
            .expect("faults")
            .into_iter()
            .map(|f| f.code)
            .collect();
        assert!(codes.iter().any(|c| c == "P0171"));
        assert!(codes.iter().any(|c| c == "P0420"));
        assert!(codes.iter().any(|c| c == "P0300")); // permanent

        obd.clear_faults().expect("cleared");
        assert_eq!(count_sent(&sent, "14FFFF33"), 1);
        // No classic service was sent after the connection was made.
        assert_eq!(count_sent(&sent, "0300"), 0);
        assert_eq!(count_sent(&sent, "03"), 0);
    }
}

// Seen on a Mercedes Sprinter (CzarofAK/sprinter-wwh-obd, MIT): 54, and the
// codes are still there.
#[test]
fn a_confirmed_clearing_that_clears_nothing_is_not_a_success() {
    let _lang = language(Language::English);
    let mut elm = Elm327::new();
    elm.connect(Box::new(scripted_uds_car()), "6")
        .expect("connects");
    let error = Obd2::new(&mut elm).clear_faults().unwrap_err();
    assert!(error.contains("still stored: P0171, P0420"), "{error}");
}

#[test]
fn a_clearing_that_cannot_be_read_back_is_not_a_success() {
    let _lang = language(Language::English);
    let mut car = scripted_uds_car();
    car.replies.insert(
        "19423308FF".into(),
        vec![reply(&["7F 19 22"], &["7E8 03 7F 19 22 AA AA AA AA"])],
    );
    let mut elm = Elm327::new();
    elm.connect(Box::new(car), "6").expect("connects");
    let error = Obd2::new(&mut elm).clear_faults().unwrap_err();
    assert!(
        error.contains("not the question about its fault"),
        "{error}"
    );
}

// Hand made after the layout in zeloscloud/zelos-extension-obd (MIT); no
// recorded answer of a car was found.
#[test]
fn obd_on_uds_freeze_frames_and_test_counters() {
    let _lang = language(Language::English);
    for headers in [false, true] {
        let mut car = scripted_uds_car();
        let sent = car.sent.clone();
        let r = &mut car.replies;
        // P0171: 800 rpm the first time, 2000 rpm the latest time.
        r.insert(
            "190401710000".into(),
            vec![reply(
                &["00C", "0: 59 04 01 71 00 08", "1: 00 01 F4 0C 0C 80 AA"],
                &["7E8 10 0C 59 04 01 71 00 08", "7E8 21 00 01 F4 0C 0C 80 AA"],
            )],
        );
        r.insert(
            "1904017100F0".into(),
            vec![reply(
                &["00C", "0: 59 04 01 71 00 08", "1: F0 01 F4 0C 1F 40 AA"],
                &["7E8 10 0C 59 04 01 71 00 08", "7E8 21 F0 01 F4 0C 1F 40 AA"],
            )],
        );
        // P0420: the same both times.
        for (record, byte) in [("00", "00"), ("F0", "F0")] {
            let second = format!("{byte} 01 F4 0C 0C 80 AA");
            r.insert(
                format!("1904042000{record}"),
                vec![reply(
                    &["00C", "0: 59 04 04 20 00 08", &format!("1: {second}")],
                    &["7E8 10 0C 59 04 04 20 00 08", &format!("7E8 21 {second}")],
                )],
            );
        }
        // No answer to 19 1A: the confirmed codes are tried. 21 of 288 trips.
        r.insert(
            "190604200091".into(),
            vec![reply(
                &["00B", "0: 59 06 04 20 00 08", "1: 91 00 15 01 20 AA AA"],
                &["7E8 10 0B 59 06 04 20 00 08", "7E8 21 91 00 15 01 20 AA AA"],
            )],
        );

        let mut elm = Elm327::new();
        elm.connect(Box::new(car), "6").expect("connects");
        if headers {
            assert!(elm.set_headers(true));
        }
        let mut obd = Obd2::new(&mut elm);
        let frames = obd.read_freeze_frames(10).expect("read");
        let seen: Vec<(i32, &str, f64)> = frames
            .iter()
            .map(|f| (f.frame, f.dtc.as_str(), f.values[0].value))
            .collect();
        assert_eq!(
            seen,
            [
                (0, "P0171", 800.0),
                (1, "P0171", 2000.0),
                (0, "P0420", 800.0)
            ],
            "headers {headers}"
        );
        assert_eq!(obd.read_freeze_frames(1).expect("read").len(), 1);

        let ecus = obd.read_ecu_info();
        let counters: Vec<_> = ecus.iter().flat_map(|e| &e.in_use.monitors).collect();
        assert_eq!(counters.len(), 1, "headers {headers}");
        assert_eq!(counters[0].name, "P0420");
        assert_eq!((counters[0].completed, counters[0].conditions), (21, 288));
        // Nothing but reading: no clear, no session, no classic service 02.
        let sent = sent.lock().unwrap();
        assert!(
            !sent
                .iter()
                .any(|s| s.starts_with("14") || s.starts_with("10") || s.starts_with("0202"))
        );
    }
}

/// An answer longer than one frame, as the adapter prints it.
fn long_reply(payload: &[u8]) -> Reply {
    let hex = |bytes: &[u8]| {
        let bytes: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
        bytes.join(" ")
    };
    let mut plain = vec![format!("{:03X}", payload.len())];
    let mut headers = Vec::new();
    let (first, rest) = payload.split_at(6);
    plain.push(format!("0: {}", hex(first)));
    headers.push(format!("7E8 10 {:02X} {}", payload.len(), hex(first)));
    for (i, chunk) in rest.chunks(7).enumerate() {
        let mut chunk = chunk.to_vec();
        chunk.resize(7, 0xAA);
        plain.push(format!("{:X}: {}", i + 1, hex(&chunk)));
        headers.push(format!("7E8 2{:X} {}", i + 1, hex(&chunk)));
    }
    Reply { plain, headers }
}

/// Six codes, one per class, one without and one unclassified. Hand made
/// after the layout a Mercedes Sprinter sends (CzarofAK/sprinter-wwh-obd,
/// MIT) and the class bits in udsoncan (MIT).
fn wwh_car() -> UdsOnlyCar {
    let mut car = scripted_uds_car();
    let list = [
        0x59, 0x42, 0x33, 0xFF, 0xFF, 0x04, // group, masks, format
        0x02, 0x20, 0x02, 0x64, 0x08, // P2002-64, A
        0x24, 0x20, 0x02, 0x92, 0x08, // P2002-92, B1
        0x08, 0x13, 0xE7, 0x00, 0x08, // P13E7, B2
        0x10, 0x04, 0x20, 0x00, 0x08, // P0420, C
        0x01, 0x01, 0x71, 0x00, 0x08, // P0171, not classified
        0x20, 0x01, 0x72, 0x00, 0x08, // P0172, no class
    ];
    car.replies
        .insert("19423308FF".into(), vec![long_reply(&list)]);
    car
}

fn codes_and_classes(car: UdsOnlyCar, headers: bool) -> Vec<(String, &'static str)> {
    let mut elm = Elm327::new();
    elm.connect(Box::new(car), "6").expect("connects");
    if headers {
        assert!(elm.set_headers(true));
    }
    let faults = Obd2::new(&mut elm).read_faults().expect("faults");
    faults
        .iter()
        .map(|f| (f.full_code(), f.emission_class.map_or("", |c| c.letter())))
        .collect()
}

#[test]
fn wwh_obd_keeps_the_failure_type_and_the_class() {
    let _lang = language(Language::English);
    let expected = [
        ("P2002-64", "A"),
        ("P2002-92", "B1"),
        ("P13E7", "B2"),
        ("P0420", "C"),
        ("P0171", ""),
        ("P0172", ""),
        ("P0300", ""), // permanent, that list has no severity
    ]
    .map(|(code, class)| (code.to_string(), class));
    for headers in [false, true] {
        assert_eq!(codes_and_classes(wwh_car(), headers), expected);
    }

    let mut elm = Elm327::new();
    elm.connect(Box::new(wwh_car()), "6").expect("connects");
    let faults = Obd2::new(&mut elm).read_faults().expect("faults");
    assert_eq!(faults[0].code, "P2002");
    assert_eq!(faults[0].failure_text(), "signal plausibility failure");
    assert_eq!(faults[2].failure_text(), "");
    let class = faults[1].emission_class.expect("B1");
    assert_eq!(class.label(), "Fault class B1");
    assert!(class.text().contains("may be too high"));
}

/// In another format the third byte is no failure type. The fault and its
/// freeze frame have the same name then too, or the fault page finds none.
#[test]
fn another_code_format_has_no_failure_type_anywhere() {
    let _lang = language(Language::English);
    for (format, name) in [(0x04, "P2002-64"), (0x01, "P2002")] {
        let mut car = scripted_uds_car();
        let list = [
            0x59, 0x42, 0x33, 0xFF, 0xFF, format, 0x02, 0x20, 0x02, 0x64, 0x08,
        ];
        car.replies
            .insert("19423308FF".into(), vec![long_reply(&list)]);
        // 800 rpm.
        let frame = [
            0x59, 0x04, 0x20, 0x02, 0x64, 0x08, 0x00, 0x01, 0xF4, 0x0C, 0x0C, 0x80,
        ];
        car.replies
            .insert("190420026400".into(), vec![long_reply(&frame)]);
        let mut elm = Elm327::new();
        elm.connect(Box::new(car), "6").expect("connects");
        let mut obd = Obd2::new(&mut elm);
        let faults = obd.read_faults().expect("faults");
        assert_eq!(faults[0].full_code(), name);
        let frames = obd.read_freeze_frames(10).expect("frames");
        assert_eq!(frames.len(), 1);
        assert_eq!(full_code(&frames[0].dtc, frames[0].failure_type), name);
    }
}

/// There the bit of class A stands at every code.
#[test]
fn a_car_with_j1979_2_shows_no_fault_class() {
    let _lang = language(Language::English);
    let mut car = wwh_car();
    car.replies.insert(
        "22F810".into(),
        vec![reply(&["62 F8 10 01"], &["7E8 04 62 F8 10 01 AA AA AA"])],
    );
    let found = codes_and_classes(car, false);
    assert_eq!(found[0], ("P2002-64".to_string(), ""));
    assert!(found.iter().all(|(_, class)| class.is_empty()));
}

// --- "Not read" is not "no faults" ------------------------------------------

/// A car with scripted answers per request; anything else is NO DATA.
struct Scripted {
    answers: Vec<(&'static str, &'static str)>,
    pending: Vec<u8>,
}

impl caruspex_link::Transport for Scripted {
    fn write(&mut self, data: &[u8]) -> bool {
        let command: String = String::from_utf8_lossy(data)
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let reply = match command.as_str() {
            "ATZ" => "ELM327 v1.5",
            c if c.starts_with("AT") => "OK",
            c => self
                .answers
                .iter()
                .find(|(request, _)| *request == c)
                .map_or("NO DATA", |(_, reply)| reply),
        };
        self.pending = format!("{reply}\r\r>").into_bytes();
        // The car answers the search once; then the scripted state holds.
        if command == "0100" && self.answers.first().is_some_and(|a| a.0 == "0100") {
            self.answers.remove(0);
        }
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.pending)
    }
    fn flush_input(&mut self) {
        self.pending.clear();
    }
    fn name(&self) -> String {
        "scripted".into()
    }
}

const ALIVE: (&str, &str) = ("0100", "41 00 BE 1F A8 13");

fn scripted(answers: &[(&'static str, &'static str)]) -> Elm327 {
    scripted_on("6", answers)
}

fn scripted_on(protocol: &str, answers: &[(&'static str, &'static str)]) -> Elm327 {
    let mut elm = Elm327::new();
    // The first 0100 belongs to connecting.
    let mut list = vec![ALIVE];
    list.extend_from_slice(answers);
    elm.connect(
        Box::new(Scripted {
            answers: list,
            pending: Vec::new(),
        }),
        protocol,
    )
    .expect("connects");
    elm
}

#[test]
fn a_car_without_codes_that_still_answers_has_no_faults() {
    let mut elm = scripted_on("3", &[ALIVE]);
    // Mode 03, 07 and 0A: NO DATA, which a K-line unit may say for "none".
    assert_eq!(Obd2::new(&mut elm).read_faults(), Ok(Vec::new()));
    // On CAN it has to answer one of them.
    let mut elm = scripted(&[ALIVE]);
    assert!(Obd2::new(&mut elm).read_faults().is_err());
    let mut elm = scripted(&[ALIVE, ("07", "47 00")]);
    assert_eq!(Obd2::new(&mut elm).read_faults(), Ok(Vec::new()));
    let mut elm = scripted(&[("03", "43 00")]);
    // An answer with no codes needs no second look (0100 would be NO DATA).
    assert_eq!(Obd2::new(&mut elm).read_faults(), Ok(Vec::new()));
}

#[test]
fn a_refused_fault_list_is_not_an_empty_one() {
    for protocol in ["3", "6"] {
        for pending in ["NO DATA", "47 00"] {
            let answers = [ALIVE, ("03", "7F 03 11"), ("07", pending)];
            let mut elm = scripted_on(protocol, &answers);
            let read = Obd2::new(&mut elm).read_faults();
            assert!(read.is_err(), "{protocol} {pending}: {read:?}");
        }
    }
}

#[test]
fn a_car_that_answers_nothing_any_more_is_not_free_of_faults() {
    let mut elm = scripted(&[]);
    let error = Obd2::new(&mut elm).read_faults().expect_err("not read");
    assert!(!error.is_empty());
}

#[test]
fn a_bus_error_is_not_an_empty_fault_memory() {
    let mut elm = scripted(&[("03", "CAN ERROR"), ALIVE]);
    let error = Obd2::new(&mut elm).read_faults().expect_err("not read");
    assert!(error.contains("CAN ERROR"), "{error}");
}

#[test]
fn clearing_that_cannot_be_read_back_is_not_a_success() {
    // Mode 04 unanswered and afterwards nobody there.
    let mut elm = scripted(&[]);
    assert!(Obd2::new(&mut elm).clear_faults().is_err());
    // Unanswered, but the memory reads back empty: cleared.
    let mut elm = scripted(&[("03", "43 00")]);
    assert_eq!(Obd2::new(&mut elm).clear_faults(), Ok(()));
}

/// P1127 means something else at VAG, Toyota and others. Reading the fault
/// memory does not know the brand, so it must not name VAG's meaning.
#[test]
fn a_manufacturer_code_is_read_without_the_meaning_of_one_brand() {
    let _lang = language(Language::English);
    let (mut elm, _script) = script_rig_with("6", |s| {
        s.set("03", reply(&["43 01 11 27"], &["7E8 04 43 01 11 27"]));
    });
    let faults = Obd2::new(&mut elm).read_faults().expect("faults");
    assert_eq!(faults[0].code, "P1127");
    assert_eq!(faults[0].text, lookup_dtc("P1127", "").text);
    for brand in ["VAG", "TOYOTA"] {
        assert_ne!(faults[0].text, lookup_dtc("P1127", brand).text, "{brand}");
    }
}
