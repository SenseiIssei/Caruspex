//! UDS (ISO 14229) through the ELM327, tests/test_uds.cpp: addressing, ISO-TP
//! answers with and without headers, negative responses, fault records and
//! the failure type byte. The recorded byte examples are worked out by hand
//! from ISO 14229-1, ISO 15765-2 and the ELM327 data sheet; the demo car
//! checks the same end to end, including that normal OBD still works
//! afterwards. The pure table cases (failure type texts, the BMW address
//! list) are ported in caruspex-data.

mod common;

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use caruspex_data::ecu_addresses::{EcuDefinition, EcuKind, ecu_from_ids};
use caruspex_demo::DemoTransport;
use caruspex_i18n::{Language, set_language};
use caruspex_link::Transport;
use caruspex_link::elm327::DEFAULT_REQUEST_TIMEOUT_MS;
use caruspex_protocols::obd2::Obd2;
use caruspex_protocols::uds::{
    DEFAULT_UDS_TIMEOUT_MS, Uds, UdsEcu, decode_uds_dtc, extended_request, scan_ecus, units_heard,
};
use common::*;

fn ecu(request: u32, response: u32, name: &str) -> EcuDefinition {
    ecu_of(request, response, name, EcuKind::Other, false)
}

fn ecu_of(request: u32, response: u32, name: &str, kind: EcuKind, extended: bool) -> EcuDefinition {
    EcuDefinition {
        request,
        response,
        extended29: extended,
        kind,
        name: name.to_string(),
        ..EcuDefinition::default()
    }
}

/// "CX5906018B" in F187: 62 F1 87 plus ten characters, thirteen bytes, so a
/// first frame with six bytes and one consecutive frame with seven.
fn part_number() -> Reply {
    reply(
        &["00D", "0: 62 F1 87 43 58 35", "1: 39 30 36 30 31 38 42"],
        &["7E8 10 0D 62 F1 87 43 58 35", "7E8 21 39 30 36 30 31 38 42"],
    )
}

fn scan(elm: &mut caruspex_link::Elm327, list: &[EcuDefinition]) -> Vec<UdsEcu> {
    scan_ecus(elm, list, None, None)
}

fn find_ecu(ecus: &[UdsEcu], request: u32) -> &UdsEcu {
    ecus.iter()
        .find(|e| e.definition.request == request)
        .expect("in the list")
}

fn demo_ecus() -> Vec<EcuDefinition> {
    vec![
        ecu_of(0x7E0, 0x7E8, "Engine", EcuKind::Engine, false),
        ecu_of(0x7E1, 0x7E9, "Gearbox", EcuKind::Gearbox, false),
        ecu_of(0x760, 0x768, "ABS", EcuKind::Brakes, false),
        ecu_of(0x737, 0x73F, "Airbag", EcuKind::Airbag, false),
        ecu_of(0x720, 0x728, "Instruments", EcuKind::Instruments, false),
        ecu_of(0x744, 0x74C, "Climate", EcuKind::Climate, false),
        ecu_of(0x710, 0x718, "Nobody", EcuKind::Other, false),
        ecu_of(0x7A0, 0x7A8, "Nobody either", EcuKind::Other, false),
    ]
}

fn sent(script: &Script) -> Vec<String> {
    script.lock().unwrap().sent.clone()
}

fn clear_sent(script: &Script) {
    script.lock().unwrap().sent.clear();
}

fn count(script: &Script, cmd: &str) -> usize {
    script.lock().unwrap().count(cmd)
}

#[test]
fn selecting_an_ecu_sets_header_receive_filter_and_flow_control() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    {
        let mut uds = Uds::new(&mut elm);
        clear_sent(&script);
        assert_eq!(uds.select(&ecu(0x760, 0x768, "ABS")), Ok(()));
        assert_eq!(
            sent(&script),
            [
                "ATSH760",
                "ATCRA768",
                "ATFCSH760",
                "ATFCSD300000",
                "ATFCSM1",
                "ATCAF1"
            ]
        );
        clear_sent(&script);
    }
    // Dropping puts the functional OBD addressing back.
    assert_eq!(sent(&script), ["ATFCSM0", "ATSH7DF", "ATCRA"]);
}

/// Asked at the broadcast address, but one unit is meant: the headers show
/// who answers, and the flow control goes to that unit, not to everybody.
#[test]
fn a_broadcast_request_for_one_unit_sends_it_the_flow_control() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    {
        let mut uds = Uds::new(&mut elm);
        clear_sent(&script);
        assert_eq!(uds.select(&ecu(0x7DF, 0x7ED, "Battery")), Ok(()));
        assert_eq!(
            sent(&script),
            [
                "ATSH7DF",
                "ATCRA7ED",
                "ATH1",
                "ATFCSH7E5",
                "ATFCSD300000",
                "ATFCSM1",
                "ATCAF1"
            ]
        );
        clear_sent(&script);
    }
    assert_eq!(sent(&script), ["ATFCSM0", "ATSH7DF", "ATCRA", "ATH0"]);
    assert!(!elm.headers_on());
}

#[test]
fn addressing_with_29_bit_uses_atcp_for_the_priority_byte() {
    let _lang = german();
    let (mut elm, script) = script_rig("7");
    let mut uds = Uds::new(&mut elm);
    clear_sent(&script);
    uds.select(&ecu_of(
        0x18DA28F1,
        0x18DAF128,
        "ABS",
        EcuKind::Brakes,
        true,
    ))
    .expect("selected");
    let s = sent(&script);
    assert_eq!(s[0], "ATCP18");
    assert_eq!(s[1], "ATSHDA28F1");
    assert_eq!(s[2], "ATCRA18DAF128");
    assert_eq!(s[3], "ATFCSH18DA28F1");

    // An 11-bit address does not fit this bus.
    let error = uds.select(&ecu(0x760, 0x768, "ABS")).expect_err("refused");
    assert!(!error.is_empty());

    clear_sent(&script);
    uds.restore_default();
    assert_eq!(sent(&script), ["ATFCSM0", "ATCP18", "ATSHDB33F1", "ATCRA"]);
}

#[test]
fn a_unit_with_the_other_address_width_changes_the_protocol_and_back() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    let volvo = ecu_of(0x1DD0_1630, 0x1EC6_0E80, "ECM", EcuKind::Engine, true);
    {
        let mut uds = Uds::with_both_widths(&mut elm);
        clear_sent(&script);
        uds.select(&volvo).expect("selected");
        assert_eq!(
            sent(&script),
            [
                "ATTP7",
                "ATCP1D",
                "ATSHD01630",
                "ATCRA1EC60E80",
                "ATFCSH1DD01630",
                "ATFCSD300000",
                "ATFCSM1",
                "ATCAF1"
            ]
        );
        assert!(uds.elm().can_29bit());
        // The next unit with 11 bit: everything back first.
        clear_sent(&script);
        uds.select(&ecu(0x760, 0x768, "ABS")).expect("selected");
        let s = sent(&script);
        assert_eq!(s[..4], ["ATFCSM0", "ATTP6", "ATSH7DF", "ATCRA"]);
        assert_eq!(s[4], "ATSH760");
        uds.select(&volvo).expect("selected");
        clear_sent(&script);
    }
    // Dropping ends on the width of the OBD connection.
    assert_eq!(sent(&script), ["ATFCSM0", "ATTP6", "ATSH7DF", "ATCRA"]);
    assert_eq!(elm.protocol_id(), '6');

    // The other way round, on 250 kbit.
    let (mut elm, script) = script_rig("9");
    {
        let mut uds = Uds::with_both_widths(&mut elm);
        clear_sent(&script);
        uds.select(&ecu(0x7E0, 0x7E8, "Engine")).expect("selected");
        assert_eq!(sent(&script)[..2], ["ATTP8", "ATSH7E0"]);
    }
    assert_eq!(elm.protocol_id(), '9');
}

#[test]
fn an_adapter_that_cannot_change_the_width_stays_where_it_is() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    script.lock().unwrap().refused = BTreeSet::from(["ATTP7".into(), "ATSP7".into()]);
    let wide = ecu_of(0x18DA28F1, 0x18DAF128, "ABS", EcuKind::Brakes, true);
    clear_sent(&script);
    let ecus = scan(&mut elm, &[wide]);
    assert!(!ecus[0].present);
    assert!(!ecus[0].note.is_empty());
    assert_eq!(elm.protocol_id(), '6');
    assert_eq!(count(&script, "3E00"), 0, "nothing goes to the bus");
}

#[test]
fn the_scan_reads_units_of_both_widths_and_sends_only_reads() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    {
        let mut s = script.lock().unwrap();
        s.obd_sent.clear();
        s.set("3E00", reply(&["7E 00"], &["4C2 02 7E 00"]));
        s.set(
            "1902FF",
            reply(&["59 02 FF 01 71 00 2F"], &["4C2 07 59 02 FF 01 71 00 2F"]),
        );
    }
    let list = [
        ecu(0x742, 0x4C2, "Instruments"),
        ecu_of(0x18DA28F1, 0x18DAF128, "ABS", EcuKind::Brakes, true),
    ];
    clear_sent(&script);
    let ecus = scan(&mut elm, &list);
    assert!(ecus.iter().all(|e| e.present && e.dtcs.len() == 1));
    for request in &script.lock().unwrap().obd_sent {
        assert!(
            ["3E", "22", "19"]
                .iter()
                .any(|sid| request.starts_with(sid)),
            "{request} is no reading service"
        );
    }
    assert_eq!(count(&script, "ATCRA4C2"), 1);
    assert_eq!(count(&script, "ATCRA18DAF128"), 1);
    assert_eq!(elm.protocol_id(), '6');
}

#[test]
fn old_clones_reset_the_receive_filter_with_atar() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    script.lock().unwrap().refused = BTreeSet::from(["ATCRA".into(), "ATFCSH760".into()]);
    let mut uds = Uds::new(&mut elm);
    clear_sent(&script);
    // Flow control setup is optional; the address itself is not.
    uds.select(&ecu(0x760, 0x768, "ABS")).expect("selected");
    assert_eq!(count(&script, "ATFCSM1"), 0);
    uds.restore_default();
    assert_eq!(sent(&script).last().unwrap(), "ATAR");

    script.lock().unwrap().refused = BTreeSet::from(["ATCRA768".into(), "ATCRA".into()]);
    let error = uds.select(&ecu(0x760, 0x768, "ABS")).expect_err("refused");
    assert!(!error.is_empty());
    assert_eq!(sent(&script).last().unwrap(), "ATAR"); // put back at once
}

/// An OBD-Diag AGV4000B takes the address of a unit but has no receive filter
/// (issue 137). The answers 7E8 to 7EF come through on their own, so engine
/// and gearbox can be read when the sender is checked here.
#[test]
fn engine_and_gearbox_without_a_receive_filter() {
    let _lang = german();
    let (mut elm, script) = script_rig_with("6", |s| {
        // The engine talks as well; only the gearbox was asked.
        let both: &[&str] = &["7E8 03 7F 22 31", "7E9 07 62 F1 89 30 34 31 37"];
        s.set("22F189", reply(both, both));
    });
    let refused = ["ATCRA7E9", "ATCRA768", "ATCRA", "ATAR"];
    script.lock().unwrap().refused = refused.map(String::from).into();
    {
        let mut uds = Uds::new(&mut elm);
        uds.select(&ecu(0x7E1, 0x7E9, "Gearbox")).expect("selected");
        assert_eq!(count(&script, "ATH1"), 1, "the headers tell who answers");
        assert_eq!(count(&script, "ATFCSH7E1"), 1);
        assert_eq!(
            uds.request(&[0x22, 0xF1, 0x89], DEFAULT_UDS_TIMEOUT_MS),
            Ok(vec![0xF1, 0x89, 0x30, 0x34, 0x31, 0x37])
        );
        // Outside of that range nothing would be heard.
        assert!(uds.select(&ecu(0x760, 0x768, "ABS")).is_err());
        // Nor is another answer id than the usual one.
        assert!(uds.select(&ecu(0x7E1, 0x768, "Gearbox")).is_err());
    }
    assert!(!elm.headers_on());
}

fn swept(request: u32) -> EcuDefinition {
    EcuDefinition {
        any_answer: true,
        ..ecu(request, request + 8, "swept")
    }
}

/// A Mercedes Sprinter W906 answers 784 on 785. The scan hears it there and
/// reads it on that id alone.
#[test]
fn a_unit_is_found_on_whatever_id_it_answers() {
    let _lang = german();
    let (mut elm, script) = script_rig_with("6", |s| {
        s.set("3E00", reply(&["7F 3E 12"], &["785 03 7F 3E 12"]));
        s.set("1902FF", reply(&["7F 19 11"], &["785 03 7F 19 11"]));
    });
    clear_sent(&script);
    let found = scan(&mut elm, &[swept(0x784)]);
    assert!(found[0].present && !found[0].dtcs_read);
    let unit = &found[0].definition;
    assert_eq!((unit.request, unit.response), (0x784, 0x785));
    assert!(!unit.any_answer);
    let commands = sent(&script);
    let at = |c: &str| commands.iter().position(|s| s == c).expect("sent");
    assert!(at("ATSH784") < at("ATCF700") && at("ATCF700") < at("ATCM700"));
    assert!(at("ATCM700") < at("ATH1") && at("ATH1") < at("3E00"));
    assert!(at("3E00") < at("ATCRA785") && at("ATCRA785") < at("1902FF"));
    assert_eq!(count(&script, "ATCRA78C"), 0);
    assert!(!elm.headers_on());
}

/// Nobody there: the two questions of every scan, and no more.
#[test]
fn a_missing_unit_of_the_sweep_costs_two_questions() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    script.lock().unwrap().obd_sent.clear();
    let found = scan(&mut elm, &[swept(0x784), swept(0x788)]);
    assert!(found.iter().all(|e| !e.present && !e.refused_by_adapter));
    let asked = script.lock().unwrap().obd_sent.clone();
    assert_eq!(asked, ["3E00", "22F187", "3E00", "22F187"]);
}

/// An adapter without the filter for a range, and a car that uses the range
/// for messages of its own, are asked at request + 8 as before.
#[test]
fn without_an_open_ear_the_sweep_listens_at_the_usual_id() {
    let _lang = german();
    let plain = reply(&["7E 00"], &["78C 02 7E 00"]);
    let (mut elm, script) = script_rig_with("6", |s| s.set("3E00", plain.clone()));
    script.lock().unwrap().refused = BTreeSet::from(["ATCM700".into()]);
    let found = scan(&mut elm, &[swept(0x784)]);
    assert!(found[0].present);
    assert_eq!(found[0].definition.response, 0x78C);
    assert!(count(&script, "ATCRA78C") >= 1);
    // It is not tried again at the next address.
    scan(&mut elm, &[swept(0x788)]);
    assert_eq!(count(&script, "ATCF700"), 1);

    let traffic = [
        "75D 08 01 02 03 04 05 06",
        "7FF 01 00 00 00 00 00 00",
        "72A 02 11 22",
    ];
    let (mut elm, script) = script_rig_with("6", |s| {
        s.set_all("3E00", vec![reply(&[], &traffic), plain]);
    });
    let found = scan(&mut elm, &[swept(0x784), swept(0x788)]);
    assert!(elm.one_answer_id());
    assert!(found[0].present && found[0].definition.response == 0x78C);
    // The range is not opened a second time.
    assert_eq!(count(&script, "ATCF700"), 1);
    assert_eq!(count(&script, "ATCRA790"), 1);
}

/// Peugeot, Citroën and DS answer below 700 as well: there the scan listens
/// from 600 on, for every other make as before.
#[test]
fn a_unit_of_psa_is_heard_below_700() {
    let _lang = german();
    let answer = reply(&["7E 00"], &["64C 02 7E 00"]);
    for (family, heard) in [("PSA", true), ("", false)] {
        let (mut elm, script) = script_rig_with("6", |s| s.set("3E00", answer.clone()));
        let unit = EcuDefinition {
            response: 0x644,
            family: family.to_string(),
            ..swept(0x744)
        };
        let found = scan(&mut elm, &[unit]);
        assert_eq!(found[0].present, heard, "{family}");
        let filter = if heard { "ATCF600" } else { "ATCF700" };
        assert_eq!(count(&script, filter), 1, "{family}");
        assert_eq!(count(&script, &filter.replace("CF", "CM")), 1, "{family}");
        if heard {
            assert_eq!(found[0].definition.response, 0x64C);
            assert!(count(&script, "ATCRA64C") >= 1);
        }
    }
}

/// The guess of the list counts there, not request + 8: a Renault answers at
/// request + 20 (hex).
#[test]
fn without_an_open_ear_a_renault_is_heard_at_its_own_guess() {
    let _lang = german();
    let (mut elm, script) = script_rig_with("6", |s| {
        s.set("3E00", reply(&["7E 00"], &["720 02 7E 00"]));
    });
    script.lock().unwrap().refused = BTreeSet::from(["ATCM700".into()]);
    let unit = EcuDefinition {
        response: 0x720,
        ..swept(0x700)
    };
    let found = scan(&mut elm, &[unit]);
    assert!(found[0].present);
    assert_eq!(found[0].definition.response, 0x720);
    assert!(count(&script, "ATCRA720") >= 1);
    assert_eq!(count(&script, "ATCRA708"), 0);
}

#[test]
fn uds_answers_in_single_and_multi_frames_with_and_without_headers() {
    let _lang = german();
    for headers in [false, true] {
        let (mut elm, script) = script_rig_with("6", |s| {
            s.set("3E00", reply(&["7E 00"], &["7E8 02 7E 00 AA AA AA AA AA"]));
            s.set("22F187", part_number());
            s.set(
                "22F189",
                reply(&["62 F1 89 30 34 31 37"], &["7E8 07 62 F1 89 30 34 31 37"]),
            );
            // A VIN padded with a zero byte and a space, both cleaned away.
            s.set(
                "22F190",
                reply(
                    &[
                        "016",
                        "0: 62 F1 90 59 43 58",
                        "1: 44 45 31 35 43 37 4D",
                        "2: 43 30 34 38 32 31 37",
                        "3: 00 20",
                    ],
                    &[
                        "7E8 10 16 62 F1 90 59 43 58",
                        "7E8 21 44 45 31 35 43 37 4D",
                        "7E8 22 43 30 34 38 32 31 37",
                        "7E8 23 00 20 AA AA AA AA AA",
                    ],
                ),
            );
        });
        let _ = &script;
        if headers {
            assert!(elm.set_headers(true));
        }

        let mut uds = Uds::new(&mut elm);
        uds.select(&ecu(0x7E0, 0x7E8, "Engine")).expect("selected");
        assert!(uds.tester_present());

        let response = uds
            .request(&[0x22, 0xF1, 0x87], DEFAULT_UDS_TIMEOUT_MS)
            .expect("answer");
        assert_eq!(response.len(), 12);
        assert_eq!(response[0], 0xF1);
        assert_eq!(response[1], 0x87);
        assert_eq!(*response.last().unwrap(), 0x42);

        let info = uds.read_info();
        assert_eq!(info.part_number, "CX5906018B");
        assert_eq!(info.software_version, "0417");
        assert_eq!(info.vin, "YCXDE15C7MC048217");
        assert!(info.hardware_version.is_empty()); // NO DATA for F191 and F193
        assert!(info.system_name.is_empty());
    }
}

/// A control unit of the Saab 9-3: 22 and 19 are refused with 7F .. 11, the
/// identification comes over 1A. Bytes worked out from the layout in
/// openLAN93ng, the VIN and the numbers are made up.
#[test]
fn a_saab_unit_that_refuses_22_is_read_with_the_older_service() {
    let _lang = language(Language::English);
    let unit = |family: &str| EcuDefinition {
        family: family.to_string(),
        ..ecu_of(0x247, 0x647, "ICM3", EcuKind::Infotainment, false)
    };
    let script_unit = |script: &Script| {
        let mut s = script.lock().unwrap();
        s.set("3E00", reply(&["7E"], &["647 01 7E 00 00 00 00 00 00"]));
        s.set(
            "22F187",
            reply(&["7F 22 11"], &["647 03 7F 22 11 00 00 00 00"]),
        );
        s.set(
            "1902FF",
            reply(&["7F 19 11"], &["647 03 7F 19 11 00 00 00 00"]),
        );
        s.set(
            "1A90",
            reply(
                &[
                    "013",
                    "0: 5A 90 59 53 33 46",
                    "1: 58 34 36 53 30 34 31",
                    "2: 30 30 30 30 30 31 00",
                ],
                &[
                    "647 10 13 5A 90 59 53 33 46",
                    "647 21 58 34 36 53 30 34 31",
                    "647 22 30 30 30 30 30 31 00",
                ],
            ),
        );
        // 12782531 as four bytes, and a number that was never written.
        s.set(
            "1ACB",
            reply(&["5A CB 00 C3 0B C3"], &["647 06 5A CB 00 C3 0B C3 00"]),
        );
        s.set(
            "1AC1",
            reply(&["5A C1 FF FF FF FF"], &["647 06 5A C1 FF FF FF FF 00"]),
        );
    };

    let (mut elm, script) = script_rig("6");
    script_unit(&script);
    let found = scan(&mut elm, &[unit("SAAB")]);
    let ecu = find_ecu(&found, 0x247);
    assert!(ecu.present);
    assert_eq!(ecu.info.vin, "YS3FX46S041000001");
    assert_eq!(ecu.info.part_number, "12782531");
    assert!(ecu.info.hardware_version.is_empty());
    assert!(ecu.info.software_version.is_empty());
    // The fault memory was not read, and the note says so.
    assert!(!ecu.dtcs_read);
    assert!(
        ecu.note.starts_with("Fault memory not readable."),
        "{}",
        ecu.note
    );
    assert!(ecu.note.contains("older service 1A"), "{}", ecu.note);

    // The same unit under another brand is never asked with 1A.
    let (mut elm, script) = script_rig("6");
    script_unit(&script);
    let found = scan(&mut elm, &[unit("OPEL")]);
    assert!(find_ecu(&found, 0x247).info.vin.is_empty());
    assert!(!sent(&script).iter().any(|c| c.starts_with("1A")));
}

/// A GM has service 22, only not this number. Its software number is under C1.
#[test]
fn a_gm_unit_names_itself_over_the_older_service() {
    let _lang = language(Language::English);
    let unit = EcuDefinition {
        family: "GM".into(),
        ..ecu_of(0x241, 0x641, "BCM", EcuKind::Body, false)
    };
    let (mut elm, script) = script_rig("6");
    let number = |id: &str| {
        let short = format!("5A {id} 00 C3 0B C3");
        let long = format!("641 06 {short} 00");
        reply(&[short.as_str()], &[long.as_str()])
    };
    {
        let mut s = script.lock().unwrap();
        s.set("3E00", reply(&["7E"], &["641 01 7E 00 00 00 00 00 00"]));
        s.set(
            "22F187",
            reply(&["7F 22 31"], &["641 03 7F 22 31 00 00 00 00"]),
        );
        s.set("1ACB", number("CB"));
        s.set("1AC1", number("C1"));
    }
    let found = scan(&mut elm, std::slice::from_ref(&unit));
    let info = &find_ecu(&found, 0x241).info;
    assert_eq!(info.part_number, "12782531");
    assert_eq!(info.software_version, "12782531");
    assert!(info.hardware_version.is_empty());

    // A unit that answers the usual number is not asked over 1A.
    let (mut elm, script) = script_rig("6");
    {
        let mut s = script.lock().unwrap();
        s.set("3E00", reply(&["7E"], &["641 01 7E 00 00 00 00 00 00"]));
        s.set(
            "22F187",
            reply(&["62 F1 87 31"], &["641 04 62 F1 87 31 00 00 00"]),
        );
    }
    let found = scan(&mut elm, &[unit]);
    assert_eq!(find_ecu(&found, 0x241).info.part_number, "1");
    assert!(!sent(&script).iter().any(|c| c.starts_with("1A")));
}

#[test]
fn response_pending_in_the_same_answer_and_after_asking_again() {
    let _lang = german();
    for headers in [false, true] {
        let (mut elm, script) = script_rig("6");
        if headers {
            assert!(elm.set_headers(true));
        }
        let mut uds = Uds::new(&mut elm);
        uds.select(&ecu(0x760, 0x768, "ABS")).expect("selected");

        // 7F 19 78, then within the adapter's timeout the real answer.
        script.lock().unwrap().set(
            "1902FF",
            reply(
                &["7F 19 78", "59 02 FF 40 35 1C AF"],
                &["768 03 7F 19 78 AA AA AA AA", "768 07 59 02 FF 40 35 1C AF"],
            ),
        );
        let dtcs = uds.read_dtcs(0xFF).expect("faults");
        assert_eq!(dtcs.len(), 1);
        assert_eq!(dtcs[0].code, "C0035");
        assert_eq!(count(&script, "1902FF"), 1);

        // The answer comes too late for the adapter: two pending answers,
        // then the positive one on the third request.
        clear_sent(&script);
        script.lock().unwrap().set_all(
            "1902FF",
            vec![
                reply(&["7F 19 78"], &["768 03 7F 19 78 AA AA AA AA"]),
                reply(&["7F 19 78"], &["768 03 7F 19 78 AA AA AA AA"]),
                reply(&["59 02 FF 40 35 1C AF"], &["768 07 59 02 FF 40 35 1C AF"]),
            ],
        );
        let dtcs = uds.read_dtcs(0xFF).expect("faults");
        assert_eq!(dtcs.len(), 1);
        assert_eq!(count(&script, "1902FF"), 3);
    }
}

/// A unit that starts anew with every request and needs longer than the
/// adapter listens: asked
/// again and again it would never be done. From the second "please wait" on
/// the adapter listens longer, and goes back to its usual time afterwards.
#[test]
fn a_unit_that_stays_busy_gets_more_time_and_the_next_one_the_usual() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    let pending = || reply(&["7F 19 78"], &["768 03 7F 19 78 AA AA AA AA"]);
    {
        let mut s = script.lock().unwrap();
        s.set("3E00", reply(&["7E"], &["768 01 7E AA AA AA AA AA AA"]));
        s.set_all(
            "1902FF",
            vec![
                pending(),
                pending(),
                // Within the longer time: the wait and the answer.
                reply(
                    &["7F 19 78", "59 02 FF 40 35 1C AF"],
                    &["768 03 7F 19 78 AA AA AA AA", "768 07 59 02 FF 40 35 1C AF"],
                ),
            ],
        );
    }
    clear_sent(&script);
    let found = scan(&mut elm, &[ecu(0x760, 0x768, "ABS")]);
    let unit = find_ecu(&found, 0x760);
    assert!(unit.dtcs_read, "{}", unit.note);
    assert_eq!(unit.dtcs[0].code, "C0035");

    let timing: Vec<String> = sent(&script)
        .into_iter()
        .filter(|c| c.starts_with("ATST") || c.starts_with("ATAT") || c == "1902FF")
        .collect();
    let expected = [
        "ATST32", "1902FF", "1902FF", "ATAT0", "ATSTFF", "1902FF", "ATST32", "ATAT1", "ATST64",
    ];
    assert_eq!(timing, expected);
}

#[test]
fn negative_responses_give_readable_errors() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    let mut uds = Uds::new(&mut elm);
    uds.select(&ecu(0x760, 0x768, "ABS")).expect("selected");

    script.lock().unwrap().set(
        "22F187",
        reply(&["7F 22 11"], &["768 03 7F 22 11 AA AA AA AA"]),
    );
    set_language(Language::English);
    let error = uds
        .request(&[0x22, 0xF1, 0x87], DEFAULT_UDS_TIMEOUT_MS)
        .expect_err("refused");
    assert!(error.contains("service not supported"));
    assert!(error.contains("0x11"));
    set_language(Language::German);
    let error = uds
        .request(&[0x22, 0xF1, 0x87], DEFAULT_UDS_TIMEOUT_MS)
        .expect_err("refused");
    assert!(error.contains("Dienst wird nicht unterstützt"));

    let texts = [
        (0x12, "Unterfunktion"),
        (0x22, "Bedingungen"),
        (0x31, "Bereich"),
        (0x33, "Security Access"),
        (0x7E, "Sitzung"),
        (0x7F, "Sitzung"),
    ];
    for (nrc, word) in texts {
        let line = format!("7F 14 {nrc:02X}");
        script.lock().unwrap().set("14FFFFFF", reply(&[&line], &[]));
        let error = uds.clear_dtcs().expect_err("refused");
        assert!(error.contains(word), "{error}");
    }

    // No answer at all.
    let error = uds
        .request(&[0x22, 0xF1, 0x90], DEFAULT_UDS_TIMEOUT_MS)
        .expect_err("no answer");
    assert!(error.contains("NO DATA"));
    // Too long for a single frame.
    assert!(
        uds.request(&[0x2E, 1, 2, 3, 4, 5, 6, 7], DEFAULT_UDS_TIMEOUT_MS)
            .is_err()
    );

    // A refusal still means the ECU is there.
    script
        .lock()
        .unwrap()
        .set("3E00", reply(&["7F 3E 11"], &[]));
    assert!(uds.tester_present());
    script.lock().unwrap().replies.remove("3E00");
    assert!(!uds.tester_present());
}

#[test]
fn decoding_a_three_byte_uds_fault_code_with_status() {
    let _lang = language(Language::English);
    let c = decode_uds_dtc(0x40, 0x35, 0x1C, 0xAF);
    assert_eq!(c.code, "C0035");
    assert_eq!(c.failure_type, 0x1C);
    assert_eq!(c.failure_text, "circuit voltage out of range");
    assert_eq!(c.status, 0xAF);
    assert!(c.test_failed);
    assert!(c.pending);
    assert!(c.confirmed);
    assert!(c.warning_lamp);
    assert!(c.text.contains("wheel speed"));

    let u = decode_uds_dtc(0xC1, 0x00, 0x00, 0x28);
    assert_eq!(u.code, "U0100");
    assert!(u.failure_text.is_empty());
    assert!(u.confirmed);
    assert!(!u.test_failed);
    assert!(!u.pending);
    assert!(!u.warning_lamp);

    let b = decode_uds_dtc(0x90, 0x00, 0x49, 0x24);
    assert_eq!(b.code, "B1000");
    assert!(b.pending);
    assert!(!b.confirmed);
    assert_eq!(b.failure_text, "internal electronic failure");

    assert_eq!(decode_uds_dtc(0x01, 0x71, 0x00, 0x08).code, "P0171");
    assert_eq!(decode_uds_dtc(0xD5, 0x5A, 0x00, 0x08).code, "U155A");
}

#[test]
fn scanning_the_demo_car_finds_all_six_uds_control_units() {
    let _lang = language(Language::English);
    for headers in [false, true] {
        let mut rig = DemoRig::new(600.0);
        assert!(rig.connected);
        if headers {
            assert!(rig.elm.set_headers(true));
        }

        let mut names: Vec<String> = Vec::new();
        let mut progress = |index: usize, total: usize, name: &str| {
            assert_eq!(total, 8);
            assert_eq!(index, names.len());
            names.push(name.to_string());
        };
        let never = || false;
        let ecus = scan_ecus(
            &mut rig.elm,
            &demo_ecus(),
            Some(&mut progress),
            Some(&never),
        );
        assert_eq!(names.len(), 8);
        assert_eq!(ecus.len(), 8);
        assert_eq!(ecus.iter().filter(|e| e.present).count(), 6);

        let engine = find_ecu(&ecus, 0x7E0);
        assert!(engine.present);
        assert!(engine.dtcs_read);
        assert_eq!(engine.info.part_number, "CX5 906 018 B");
        assert_eq!(engine.info.system_name, "ECM 1.4 MPI");
        assert_eq!(engine.info.vin, DemoTransport::vin());
        assert_eq!(engine.dtcs.len(), 3); // P0171, P0420 stored, P0300 pending
        assert_eq!(engine.dtcs[0].code, "P0171");
        assert!(engine.dtcs[0].confirmed);
        assert!(engine.dtcs[0].warning_lamp);
        assert_eq!(engine.dtcs[2].code, "P0300");
        assert!(engine.dtcs[2].pending);
        assert!(!engine.dtcs[2].confirmed);

        let gearbox = find_ecu(&ecus, 0x7E1);
        assert!(gearbox.present);
        assert!(gearbox.dtcs.is_empty());
        assert!(gearbox.info.vin.is_empty());
        assert_eq!(gearbox.info.software_version, "0203");

        let brakes = find_ecu(&ecus, 0x760);
        assert!(brakes.present);
        assert!(brakes.dtcs_read); // after 7F 19 78
        assert_eq!(brakes.dtcs.len(), 1);
        assert_eq!(brakes.dtcs[0].code, "C0035");
        assert_eq!(brakes.dtcs[0].failure_type, 0x1C);
        assert_eq!(brakes.dtcs[0].failure_text, "circuit voltage out of range");
        assert!(brakes.dtcs[0].test_failed);
        assert!(brakes.dtcs[0].warning_lamp);
        assert!(brakes.dtcs[0].text.contains("wheel speed"));
        assert_eq!(brakes.info.part_number, "CX1 614 517 C");

        let airbag = find_ecu(&ecus, 0x737);
        assert_eq!(airbag.dtcs.len(), 1);
        assert_eq!(airbag.dtcs[0].code, "B0001");
        assert!(airbag.dtcs[0].pending);
        assert!(!airbag.dtcs[0].confirmed);
        assert_eq!(
            airbag.dtcs[0].failure_text,
            "circuit resistance below threshold"
        );

        let cluster = find_ecu(&ecus, 0x720);
        assert!(cluster.present);
        assert!(cluster.dtcs_read);
        assert!(cluster.dtcs.is_empty());
        assert!(cluster.note.is_empty());

        let climate = find_ecu(&ecus, 0x744);
        assert_eq!(climate.dtcs.len(), 1);
        assert_eq!(climate.dtcs[0].code, "U0100");
        assert!(climate.dtcs[0].confirmed);
        assert!(climate.dtcs[0].failure_text.is_empty());
        // F195 and F193 stand in for F189 and F191.
        assert_eq!(climate.info.software_version, "0109");
        assert_eq!(climate.info.hardware_version, "H04");

        let nobody = find_ecu(&ecus, 0x710);
        assert!(!nobody.present);
        assert!(!nobody.dtcs_read);
        assert!(!nobody.note.is_empty());

        // Normal OBD works afterwards: mode 03 over the functional address.
        let codes: Vec<String> = Obd2::new(&mut rig.elm)
            .read_faults()
            .expect("faults")
            .into_iter()
            .map(|f| f.code)
            .collect();
        assert!(codes.iter().any(|c| c == "P0171"));
        assert!(codes.iter().any(|c| c == "P0420"));
        assert_eq!(rig.elm.headers_on(), headers);
    }
}

#[test]
fn clearing_one_uds_control_unit_leaves_the_others_alone() {
    let _lang = language(Language::English);
    let mut rig = DemoRig::new(600.0);
    assert!(rig.connected);
    {
        let mut uds = Uds::new(&mut rig.elm);
        uds.select(&ecu(0x760, 0x768, "ABS")).expect("selected");
        uds.clear_dtcs().expect("cleared");
        assert!(uds.read_dtcs(0xFF).expect("faults").is_empty());

        // Status mask: only confirmed codes of the climate unit, none pending.
        uds.select(&ecu(0x744, 0x74C, "Climate")).expect("selected");
        assert_eq!(uds.read_dtcs(0x08).expect("faults").len(), 1);
        assert!(uds.read_dtcs(0x04).expect("faults").is_empty());

        // OBD services stay with the engine and gearbox.
        let error = uds
            .request(&[0x09, 0x02], DEFAULT_UDS_TIMEOUT_MS)
            .expect_err("refused");
        assert!(error.contains("0x11"));
        // Unknown identifiers are out of range.
        let error = uds
            .request(&[0x22, 0x12, 0x34], DEFAULT_UDS_TIMEOUT_MS)
            .expect_err("refused");
        assert!(error.contains("0x31"));
    }
    let ecus = scan(&mut rig.elm, &demo_ecus());
    assert!(find_ecu(&ecus, 0x760).dtcs.is_empty());
    assert_eq!(find_ecu(&ecus, 0x737).dtcs.len(), 1);
    assert_eq!(find_ecu(&ecus, 0x744).dtcs.len(), 1);
    assert_eq!(find_ecu(&ecus, 0x7E0).dtcs.len(), 3);

    // Clearing the engine over UDS is the same as mode 04.
    {
        let mut uds = Uds::new(&mut rig.elm);
        uds.select(&ecu(0x7E0, 0x7E8, "Engine")).expect("selected");
        uds.clear_dtcs().expect("cleared");
    }
    let mut obd = Obd2::new(&mut rig.elm);
    assert_eq!(obd.read_faults().expect("faults").len(), 2); // only the permanent codes stay
    for f in obd.read_faults().expect("faults") {
        assert_eq!(f.kind, "permanent");
    }
}

#[test]
fn a_scan_can_be_cancelled_and_still_restores_the_addressing() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    assert!(rig.connected);
    let asked = Cell::new(0);
    let mut progress = |_: usize, _: usize, _: &str| asked.set(asked.get() + 1);
    let cancelled = || asked.get() >= 2;
    let ecus = scan_ecus(
        &mut rig.elm,
        &demo_ecus(),
        Some(&mut progress),
        Some(&cancelled),
    );
    assert_eq!(ecus.len(), 2);
    let log = rig.sent();
    assert!(log.last().unwrap().contains("ATST64"));
    assert!(log.iter().any(|line| line.contains("ATSH7DF")));

    // Functional OBD answers as before, from both OBD control units.
    let r = rig.elm.request("0100", 0x01, DEFAULT_REQUEST_TIMEOUT_MS);
    assert!(r.ok());
    assert_eq!(r.messages.len(), 2);
}

#[test]
fn without_can_there_is_no_uds() {
    let _lang = german();
    let (mut elm, _script) = script_rig("5");
    let ecus = scan(&mut elm, &[ecu(0x760, 0x768, "ABS")]);
    assert_eq!(ecus.len(), 1);
    assert!(!ecus[0].present);
    assert!(!ecus[0].note.is_empty());
}

// ---------------------------------------------------------------------------
// BMW style extended addressing: request 6F1 with the target byte first,
// answer from 6xx with F1 first. The adapter runs with CAN auto formatting
// off, so the ISO-TP frames below are the raw eight bytes on the bus.
// ---------------------------------------------------------------------------

fn bmw_unit(address: u32, name: &str) -> EcuDefinition {
    ecu_from_ids(0x6F1, 0x600 + address, false, name)
}

/// The headers-on form of a raw BMW frame from unit 12.
fn dme(bytes: &str) -> String {
    format!("612 {bytes}")
}

#[test]
fn bmw_addressing_ids_raw_mode_and_the_way_back() {
    let _lang = german();
    let d = bmw_unit(0x12, "DME");
    assert_eq!(d.extended_address, 0x12);
    assert_eq!(ecu_from_ids(0x7E0, 0x7E8, false, "x").extended_address, -1);
    assert_eq!(ecu_from_ids(0x6F1, 0x7E8, false, "x").extended_address, -1);

    let (mut elm, script) = script_rig("6");
    {
        let mut uds = Uds::new(&mut elm);
        uds.select(&d).expect("selected");
        assert_eq!(count(&script, "ATSH6F1"), 1);
        assert_eq!(count(&script, "ATCRA612"), 1);
        assert_eq!(count(&script, "ATCAF0"), 1);
    }
    // Back to normal OBD: auto formatting on, functional header.
    assert!(count(&script, "ATCAF1") >= 1);
    let s = sent(&script);
    assert_eq!(s.last().unwrap(), "ATCRA");
    assert!(s.iter().any(|c| c == "ATSH7DF"));
}

#[test]
fn bmw_addressing_single_and_multi_frame_answers() {
    let _lang = german();
    for headers in [false, true] {
        let line = |bytes: &str| {
            if headers {
                dme(bytes)
            } else {
                bytes.to_string()
            }
        };
        let (mut elm, script) = script_rig_with("6", |s| {
            // 3E 00 as a single frame: 12 02 3E 00, padded to eight bytes.
            s.set(
                "12023E0000000000",
                reply(
                    &["F1 02 7E 00 00 00 00 00"],
                    &[&dme("F1 02 7E 00 00 00 00 00")],
                ),
            );
            // VIN, 20 bytes: first frame with five, then 6 + 6 + 3.
            s.set(
                "120322F190000000",
                reply(
                    &["F1 10 14 62 F1 90 57 42"],
                    &[&line("F1 10 14 62 F1 90 57 42")],
                ),
            );
            let more = [
                "F1 21 41 34 4A 31 43 35",
                "F1 22 30 4B 42 4D 31 32",
                "F1 23 33 34 35 00 00 00",
            ];
            let headed: Vec<String> = more.iter().map(|m| line(m)).collect();
            let headed: Vec<&str> = headed.iter().map(String::as_str).collect();
            s.set("1230000000000000", reply(&more, &headed));
        });
        let _ = &script;
        if headers {
            assert!(elm.set_headers(true));
        }

        let mut uds = Uds::new(&mut elm);
        uds.select(&bmw_unit(0x12, "DME")).expect("selected");
        assert!(uds.tester_present());

        let response = uds
            .request(&[0x22, 0xF1, 0x90], DEFAULT_UDS_TIMEOUT_MS)
            .expect("answer");
        assert_eq!(response.len(), 19);
        assert_eq!(uds.read_info().vin, "WBA4J1C50KBM12345");
    }
}

#[test]
fn bmw_addressing_fault_codes_in_bmws_own_format() {
    let _lang = german();
    let (mut elm, _script) = script_rig_with("6", |s| {
        // 59 02 FF, then 480A10 status 2F and 118001 status 08: eleven bytes.
        s.set(
            "12031902FF000000",
            reply(
                &["F1 10 0B 59 02 FF 48 0A"],
                &[&dme("F1 10 0B 59 02 FF 48 0A")],
            ),
        );
        s.set(
            "1230000000000000",
            reply(
                &["F1 21 10 2F 11 80 01 08"],
                &[&dme("F1 21 10 2F 11 80 01 08")],
            ),
        );
    });

    let mut uds = Uds::new(&mut elm);
    uds.select(&bmw_unit(0x12, "DME")).expect("selected");
    let dtcs = uds.read_dtcs(0xFF).expect("faults");
    assert_eq!(dtcs.len(), 2);
    assert_eq!(dtcs[0].code, "480A10");
    assert!(dtcs[0].test_failed);
    assert!(dtcs[0].confirmed);
    assert!(dtcs[0].failure_text.is_empty());
    assert!(!dtcs[0].text.is_empty());
    assert_eq!(dtcs[1].code, "118001");
    // The second number is in the table, the first is not.
    assert!(dtcs[0].text.contains("nicht frei"), "{}", dtcs[0].text);
    assert!(dtcs[1].text.contains("mager"), "{}", dtcs[1].text);
    assert!(!dtcs[1].test_failed);
    assert!(dtcs[1].confirmed);
}

/// A BMW from before UDS on CAN: it refuses 22 and 19 and knows the services
/// of KWP2000, as on the K-line. A unit with UDS is not asked for them.
#[test]
fn bmw_addressing_a_unit_without_uds_is_read_with_kwp2000() {
    let _lang = german();
    let refused = |service: &str| {
        let frame = format!("F1 03 7F {service} 11 00 00 00");
        reply(&[&frame], &[&dme(&frame)])
    };
    let (mut elm, script) = script_rig_with("6", |s| {
        s.set("12023E0000000000", refused("3E"));
        for did in [
            "F187", "F189", "F195", "F191", "F193", "F197", "F18C", "F190",
        ] {
            s.set(&format!("120322{did}000000"), refused("22"));
        }
        s.set("12031902FF000000", refused("19"));
        let frame = "F1 06 5A 80 37 35 34 31";
        s.set("12021A8000000000", reply(&[frame], &[&dme(frame)]));
        // Two faults, the first one active.
        let first = "F1 10 08 58 02 2A 82 E0";
        s.set("12041802FFFF0000", reply(&[first], &[&dme(first)]));
        let rest = "F1 21 30 FF 20 00 00 00";
        s.set("1230000000000000", reply(&[rest], &[&dme(rest)]));
    });
    let units = scan_ecus(&mut elm, &[bmw_unit(0x12, "DME")], None, None);
    let unit = &units[0];
    assert!(unit.present && unit.dtcs_read, "{unit:?}");
    assert_eq!(unit.info.system_name, "7541");
    let codes: Vec<(&str, bool)> = unit
        .dtcs
        .iter()
        .map(|d| (d.code.as_str(), d.test_failed))
        .collect();
    assert_eq!(codes, [("0x2A82", true), ("0x30FF", false)]);
    assert!(unit.dtcs.iter().all(|d| d.confirmed));
    assert!(unit.note.contains("KWP2000"), "{}", unit.note);
    assert_eq!(count(&script, "12041802FFFF0000"), 1);
}

/// Refuses both: the first refusal is what the user reads.
#[test]
fn bmw_addressing_a_unit_that_refuses_both_fault_lists_says_so() {
    let _lang = german();
    let (mut elm, _script) = script_rig_with("6", |s| {
        s.set("12023E0000000000", reply(&["F1 02 7E 00 00 00 00 00"], &[]));
        s.set("12031902FF000000", reply(&["F1 03 7F 19 22 00 00 00"], &[]));
        s.set("12041802FFFF0000", reply(&["F1 03 7F 18 11 00 00 00"], &[]));
    });
    let units = scan_ecus(&mut elm, &[bmw_unit(0x12, "DME")], None, None);
    assert!(units[0].present && !units[0].dtcs_read);
    assert!(units[0].note.contains("nicht lesbar"), "{}", units[0].note);
}

#[test]
fn bmw_addressing_busy_refusals_and_foreign_frames() {
    let _lang = german();
    let (mut elm, script) = script_rig_with("6", |s| {
        // First 7F 22 78 (still busy), the second ask gets the answer.
        s.set_all(
            "120322F187000000",
            vec![
                reply(&["F1 03 7F 22 78 00 00 00"], &[]),
                reply(&["F1 06 62 F1 87 41 42 43"], &[]),
            ],
        );
        // A refusal: request out of range.
        s.set("120322F197000000", reply(&["F1 03 7F 22 31 00 00 00"], &[]));
        // A frame for another tester (F4, an ENET tool) is not ours.
        s.set("120322F18C000000", reply(&["F4 06 62 F1 8C 41 42 43"], &[]));
    });

    let mut uds = Uds::new(&mut elm);
    uds.select(&bmw_unit(0x12, "DME")).expect("selected");
    let response = uds
        .request(&[0x22, 0xF1, 0x87], DEFAULT_UDS_TIMEOUT_MS)
        .expect("answer");
    assert_eq!(response, [0xF1, 0x87, 0x41, 0x42, 0x43]);
    assert_eq!(count(&script, "120322F187000000"), 2);

    let error = uds
        .request(&[0x22, 0xF1, 0x97], DEFAULT_UDS_TIMEOUT_MS)
        .expect_err("refused");
    assert!(!error.is_empty());
    assert!(
        uds.request(&[0x22, 0xF1, 0x8C], DEFAULT_UDS_TIMEOUT_MS)
            .is_err()
    );

    // Requests longer than one single frame are refused before sending.
    assert!(
        uds.request(
            &[0x22, 0xF1, 0x90, 0xF1, 0x87, 0xF1, 0x89],
            DEFAULT_UDS_TIMEOUT_MS
        )
        .is_err()
    );
    let reply = extended_request(uds.elm(), 0x12, 0xF1, &[0; 7], 1000);
    assert!(!reply.answered);
    assert!(!reply.error.is_empty());
}

// ---------------------------------------------------------------------------
// The extended session path of the live values: allow list and the demo
// engine, which keeps two values in the extended session only.
// ---------------------------------------------------------------------------

#[test]
fn the_session_path_lets_only_session_control_tester_present_and_reads_through() {
    use caruspex_protocols::session_request_allowed as allowed;
    for ok in [
        &[0x10, 0x01][..],
        &[0x10, 0x03],
        &[0x3E, 0x00],
        &[0x3E, 0x80],
        &[0x22, 0x11, 0x4E],
        &[0x22, 0x11, 0x4E, 0x11, 0x56],
    ] {
        assert!(allowed(ok), "{ok:02X?}");
    }
    for refused in [
        &[0x27, 0x01][..],         // security access
        &[0x27, 0x02, 0x12, 0x34], // a key
        &[0x2E, 0x11, 0x4E, 0x00], // write data by identifier
        &[0x2F, 0x11, 0x4E, 0x03], // input output control
        &[0x31, 0x01, 0x02, 0x03], // routine control
        &[0x34, 0x00, 0x44],       // request download
        &[0x35, 0x00, 0x44],       // request upload
        &[0x36, 0x01],             // transfer data
        &[0x37],                   // transfer exit
        &[0x11, 0x01],             // ECU reset
        &[0x14, 0xFF, 0xFF, 0xFF], // clear faults
        &[0x28, 0x03, 0x01],       // communication control
        &[0x85, 0x02],             // control DTC setting
        &[0x10, 0x02],             // programming session
        &[0x10, 0x40],             // a maker's own session
        &[0x22],                   // no identifier
        &[0x22, 0x11],             // half an identifier
        &[0x3E, 0x01],
        &[],
    ] {
        assert!(!allowed(refused), "{refused:02X?}");
    }
}

#[test]
fn a_forbidden_service_is_refused_before_it_reaches_the_adapter() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    assert!(rig.connected, "{}", rig.error);
    let log = rig.sent.clone();
    let mut uds = Uds::new(&mut rig.elm);
    uds.select(&ecu(0x7E0, 0x7E8, "Engine")).unwrap();
    let before = log.lock().unwrap().len();
    for request in [
        &[0x27, 0x01][..],
        &[0x2E, 0x11, 0x4E, 0x00],
        &[0x31, 0x01, 0x02, 0x03],
        &[0x11, 0x01],
        &[0x10, 0x02],
    ] {
        let refusal = uds.session_request(request, 500).unwrap_err();
        assert_eq!(refusal.nrc, None);
        assert!(refusal.message.contains("gesperrt"), "{}", refusal.message);
    }
    assert_eq!(
        log.lock().unwrap().len(),
        before,
        "nothing went to the adapter"
    );
}

/// The lock sits below every path, not only the one for sessions: a
/// programming session never leaves, on a unit with its own address either.
#[test]
fn only_the_default_and_the_extended_session_are_opened() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    assert!(rig.connected, "{}", rig.error);
    let log = rig.sent.clone();
    let mut uds = Uds::new(&mut rig.elm);
    for (request, response) in [(0x7E0, 0x7E8), (0x6F1, 0x612)] {
        if uds.select(&ecu(request, response, "Unit")).is_err() {
            continue;
        }
        let before = log.lock().unwrap().len();
        for mode in (0..=0xFF).filter(|mode| ![1, 3].contains(mode)) {
            assert!(uds.request(&[0x10, mode], 500).is_err(), "{mode:02X}");
        }
        assert!(uds.request(&[0x10], 500).is_err());
        assert!(uds.request(&[0x10, 0x03, 0x02], 500).is_err());
        assert_eq!(log.lock().unwrap().len(), before);
    }
}

#[test]
fn the_demo_engine_gives_its_filter_values_only_in_the_extended_session() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    assert!(rig.connected, "{}", rig.error);
    let clock = rig.clock.clone();
    let mut uds = Uds::new(&mut rig.elm);
    uds.select(&ecu(0x7E0, 0x7E8, "Engine")).unwrap();
    // Default session: the identifier is unknown (7F 22 31).
    let refusal = uds.session_request(&[0x22, 0x11, 0x4E], 500).unwrap_err();
    assert_eq!(refusal.nrc, Some(0x31));
    // Extended session: 50 03 with the timing, then the value.
    assert_eq!(uds.session_request(&[0x10, 0x03], 500).unwrap()[0], 0x03);
    let soot = uds.session_request(&[0x22, 0x11, 0x4E], 500).unwrap();
    assert_eq!(&soot[..2], &[0x11, 0x4E]);
    assert_eq!(soot.len(), 4);
    // Kept with tester present for longer than S3 (5 s) in all.
    for _ in 0..4 {
        clock.advance(3.0);
        assert_eq!(uds.session_request(&[0x3E, 0x00], 500).unwrap(), vec![0x00]);
    }
    assert!(uds.session_request(&[0x22, 0x11, 0x56], 500).is_ok());
    // Six seconds without a request: back in the default session by itself.
    clock.advance(6.0);
    let refusal = uds.session_request(&[0x22, 0x11, 0x56], 500).unwrap_err();
    assert_eq!(refusal.nrc, Some(0x31));
    // Leaving on purpose works too.
    uds.session_request(&[0x10, 0x03], 500).unwrap();
    uds.session_request(&[0x10, 0x01], 500).unwrap();
    assert_eq!(
        uds.session_request(&[0x22, 0x11, 0x4E], 500)
            .unwrap_err()
            .nrc,
        Some(0x31)
    );
    // Normal OBD still works afterwards.
    uds.restore_default();
    drop(uds);
    let mut obd = Obd2::new(&mut rig.elm);
    assert!(obd.read_live(0x0C).is_some());
}

#[test]
fn a_uds_fault_list_with_a_lost_part_is_asked_again_and_never_looks_whole() {
    let _lang = german();
    let whole = [
        "00F",
        "0: 59 02 FF 01 33 00",
        "1: 09 01 34 00 09 01 35",
        "2: 00 09",
    ];
    let cut = &whole[..3];
    let (mut elm, script) = script_rig("6");
    let set = |list: Vec<Reply>| script.lock().unwrap().set_all("1902FF", list);

    set(vec![reply(cut, &[]), reply(&whole, &[])]);
    let mut uds = Uds::new(&mut elm);
    assert_eq!(uds.read_dtcs(0xFF).expect("read").len(), 3);

    set(vec![reply(cut, &[])]);
    assert_eq!(
        uds.read_dtcs(0xFF).expect_err("incomplete"),
        "Lange Antwort kam nicht vollständig an. Gelesen wurden nur diese Codes: P0133, P0134"
    );
    // The first part missing.
    set(vec![reply(&["00F", "1: 09 01 34 00 09 01 35"], &[])]);
    assert_eq!(
        uds.read_dtcs(0xFF).expect_err("incomplete"),
        "Lange Antwort kam nicht vollständig an."
    );
}

#[test]
fn identifiers_that_took_a_unit_off_the_network_are_never_sent() {
    use caruspex_protocols::never_sent;
    assert!(never_sent(&[0x22, 0xEE, 0x13]));
    assert!(never_sent(&[0x22, 0xF1, 0x90, 0xEE, 0x14]));
    // Only as an identifier of its own, not across two of them.
    assert!(!never_sent(&[0x22, 0xF1, 0xEE, 0x13, 0x01]));
    assert!(!never_sent(&[0x22, 0xEE, 0x15]));
    assert!(!never_sent(&[0x21, 0xEE, 0x13]));

    let _lang = common::german();
    let (mut elm, script) = common::script_rig_with("6", |_| {});
    let error = Uds::new(&mut elm)
        .request(&[0x22, 0xEE, 0x13], 500)
        .unwrap_err();
    assert!(error.contains("nie gesendet"), "{error}");
    assert!(
        !script
            .lock()
            .unwrap()
            .sent
            .iter()
            .any(|c| c.contains("EE13"))
    );
}

/// The vehicle control of a Kona Electric refuses 19 with 7F 19 12, its motor
/// and charger with 7F 19 11. All three answer 18 00 FF 00 (carlink, MIT). The
/// answers are worked out from ISO 14230-3, nothing here is a recording.
#[test]
fn an_older_hyundai_unit_is_read_over_service_18() {
    const ASK: &str = "1800FF00";
    let _lang = language(Language::English);
    let run = |family: &str, refusal: &str, list: Option<Reply>| {
        let (mut elm, script) = script_rig("6");
        {
            let mut s = script.lock().unwrap();
            s.set("3E00", reply(&["7E"], &["7EA 01 7E 00 00 00 00 00 00"]));
            s.set(
                "22F187",
                reply(&["7F 22 11"], &["7EA 03 7F 22 11 00 00 00 00"]),
            );
            let line = format!("7F 19 {refusal}");
            let whole = format!("7EA 03 7F 19 {refusal} 00 00 00 00");
            s.set("1902FF", reply(&[&line], &[&whole]));
            if let Some(list) = list {
                s.set(ASK, list);
            }
        }
        let unit = EcuDefinition {
            family: family.to_string(),
            ..ecu_of(0x7E2, 0x7EA, "VCU", EcuKind::Hybrid, false)
        };
        let ecu = scan(&mut elm, &[unit]).remove(0);
        (ecu, script)
    };
    // Stored and there now, only stored, seen but not stored.
    let three = || {
        reply(
            &["00B", "0: 58 03 1A 78 E8 C1", "1: 29 24 C1 46 44 00 00"],
            &["7EA 10 0B 58 03 1A 78 E8 C1", "7EA 21 29 24 C1 46 44 00 00"],
        )
    };
    for refusal in ["11", "12"] {
        let (ecu, _) = run("HYUNDAI", refusal, Some(three()));
        assert!(ecu.dtcs_read, "{}", ecu.note);
        let seen: Vec<(&str, bool, bool, bool)> = ecu
            .dtcs
            .iter()
            .map(|d| (d.code.as_str(), d.test_failed, d.confirmed, d.pending))
            .collect();
        assert_eq!(
            seen,
            [
                ("P1A78", true, true, false),
                ("U0129", false, true, false),
                ("U0146", false, false, true),
            ]
        );
        assert!(ecu.dtcs.iter().all(|d| d.failure_text.is_empty()));
        assert!(ecu.note.contains("service 18"), "{}", ecu.note);
    }

    // No fault is a list too, a cut one is none.
    let none = reply(&["58 00"], &["7EA 02 58 00 00 00 00 00 00"]);
    let (ecu, _) = run("HYUNDAI", "11", Some(none));
    assert!(ecu.dtcs_read && ecu.dtcs.is_empty());
    let short = reply(&["58 02 1A 78 E8"], &["7EA 05 58 02 1A 78 E8 00 00"]);
    let (ecu, _) = run("HYUNDAI", "11", Some(short));
    assert!(!ecu.dtcs_read && ecu.dtcs.is_empty());
    assert!(ecu.note.contains("P1A78"), "{}", ecu.note);

    // Refused as well, another reason, another make: the first refusal stays.
    let refused = reply(&["7F 18 11"], &["7EA 03 7F 18 11 00 00 00 00"]);
    let (ecu, _) = run("HYUNDAI", "11", Some(refused));
    assert!(!ecu.dtcs_read && ecu.note.contains("0x11"), "{}", ecu.note);
    for (family, refusal) in [
        ("HYUNDAI", "22"),
        ("HYUNDAI", "7F"),
        ("", "11"),
        ("FORD", "11"),
    ] {
        let (ecu, script) = run(family, refusal, Some(three()));
        assert!(!ecu.dtcs_read, "{family} {refusal}");
        assert_eq!(count(&script, ASK), 0, "{family} {refusal}");
    }
}

/// The engine of a Panamera 970 refuses 22 with 7F 22 12 and 19 with 7F 19 11.
/// It names itself on 1A 9B and its faults on 18 00 FF 00. The answers are
/// those of the recorded car (owis f67827f2, MIT), which had 10 81 before them.
#[test]
fn the_engine_of_a_panamera_is_read_over_the_older_services() {
    let _lang = language(Language::English);
    let run = |family: &str| {
        let (mut elm, script) = script_rig("6");
        {
            let mut s = script.lock().unwrap();
            s.set("3E00", reply(&["7E"], &["7E8 01 7E 00 00 00 00 00 00"]));
            for did in [
                "F187", "F189", "F195", "F191", "F193", "F197", "F18C", "F190",
            ] {
                s.set(
                    &format!("22{did}"),
                    reply(&["7F 22 12"], &["7E8 03 7F 22 12 00 00 00 00"]),
                );
            }
            s.set(
                "1902FF",
                reply(&["7F 19 11"], &["7E8 03 7F 19 11 00 00 00 00"]),
            );
            s.set(
                "1800FF00",
                reply(&["58 01 01 53 32"], &["7E8 05 58 01 01 53 32 00 00"]),
            );
            let name = [
                "10 30 5A 9B 39 37 30 36",
                "21 31 38 35 36 32 31 39",
                "22 20 32 31 32 37 1D 80",
                "23 00 00 00 00 00 00 00",
                "24 00 57 53 33 38 34 35",
                "25 43 33 5F 34 38 53 45",
                "26 44 31 30 00 00 00 20",
            ];
            let whole = name.map(|frame| format!("7E8 {frame}"));
            let whole: Vec<&str> = whole.iter().map(String::as_str).collect();
            let mut plain = vec!["030".to_string()];
            for (n, frame) in name.iter().enumerate() {
                let bytes = if n == 0 { &frame[6..] } else { &frame[3..] };
                plain.push(format!("{n}: {bytes}"));
            }
            let plain: Vec<&str> = plain.iter().map(String::as_str).collect();
            s.set("1A9B", reply(&plain, &whole));
        }
        let unit = EcuDefinition {
            family: family.to_string(),
            ..ecu_of(0x7E0, 0x7E8, "Engine", EcuKind::Engine, false)
        };
        (scan(&mut elm, &[unit]).remove(0), script)
    };
    let (ecu, script) = run("PORSCHE");
    assert!(ecu.present && ecu.dtcs_read, "{}", ecu.note);
    assert_eq!(ecu.dtcs.len(), 1);
    let fault = &ecu.dtcs[0];
    assert_eq!(fault.code, "P0153");
    assert!(fault.confirmed && !fault.test_failed && !fault.pending);
    assert_eq!(ecu.info.part_number, "97061856219");
    assert_eq!(ecu.info.software_version, "2127");
    assert_eq!(ecu.info.system_name, "WS3845C3_48SED10");
    // No session is opened for it.
    assert!(!sent(&script).iter().any(|c| c.starts_with("10")));

    let (ecu, script) = run("VAG");
    assert!(ecu.present && !ecu.dtcs_read);
    assert_eq!(count(&script, "1A9B") + count(&script, "1800FF00"), 0);
}

/// A Nissan unit before UDS refuses service 22 and gives its version on 21 83,
/// in the two forms opendbc lists. No session is opened for it.
#[test]
fn an_older_nissan_unit_gives_its_version_over_service_21() {
    let _lang = language(Language::English);
    let run = |family: &str, refusal: &str, version: Reply| {
        let (mut elm, script) = script_rig("6");
        {
            let mut s = script.lock().unwrap();
            s.set("3E00", reply(&["7E"], &["760 01 7E 00 00 00 00 00 00"]));
            let line = format!("7F 22 {refusal}");
            let whole = format!("760 03 7F 22 {refusal} 00 00 00 00");
            s.set("22F187", reply(&[&line], &[&whole]));
            s.set("2183", version);
        }
        let unit = EcuDefinition {
            family: family.to_string(),
            ..ecu_of(0x740, 0x760, "ABS", EcuKind::Brakes, false)
        };
        let found = scan(&mut elm, &[unit]).remove(0);
        assert!(found.present);
        assert!(sent(&script).iter().all(|c| !c.starts_with("10")));
        (found.info.software_version, count(&script, "2183"))
    };
    // "476605SA1C", the brakes of a Leaf.
    let whole = || {
        reply(
            &["00C", "0: 61 83 34 37 36 36", "1: 30 35 53 41 31 43 00"],
            &["760 10 0C 61 83 34 37 36 36", "760 21 30 35 53 41 31 43 00"],
        )
    };
    // The brakes of an X-Trail: only the end of the number is text.
    let short = || {
        reply(
            &[
                "01A",
                "0: 61 83 36 46 55 30",
                "1: 41 44 11 02 00 02 65",
                "2: 95 65 80 69 51 23 01",
                "3: 00 00 00 00 00 80 00",
            ],
            &[
                "760 10 1A 61 83 36 46 55 30",
                "760 21 41 44 11 02 00 02 65",
                "760 22 95 65 80 69 51 23 01",
                "760 23 00 00 00 00 00 80 00",
            ],
        )
    };
    for refusal in ["11", "12"] {
        assert_eq!(
            run("NISSAN", refusal, whole()),
            ("476605SA1C".to_string(), 1)
        );
        assert_eq!(run("NISSAN", refusal, short()).0, "6FU0A");
    }
    // Another length, a refusal, a unit that knows 22, another make.
    let other = reply(&["61 83 41 42"], &["760 04 61 83 41 42 00 00 00"]);
    assert_eq!(run("NISSAN", "11", other).0, "");
    let refused = reply(&["7F 21 12"], &["760 03 7F 21 12 00 00 00 00"]);
    assert_eq!(run("NISSAN", "11", refused).0, "");
    assert_eq!(run("NISSAN", "31", whole()), (String::new(), 0));
    assert_eq!(run("RENAULT", "11", whole()), (String::new(), 0));
}

/// The Leaf tells its VIN in the vehicle control unit, on 21 81 with two bytes
/// behind it. No other unit is asked for it.
#[test]
fn the_vehicle_control_of_a_leaf_tells_the_vin() {
    let _lang = language(Language::English);
    let run = |request: u32, response: u32| {
        let (mut elm, script) = script_rig("6");
        {
            let mut s = script.lock().unwrap();
            s.set("3E00", reply(&["7E"], &["79A 01 7E 00 00 00 00 00 00"]));
            s.set(
                "22F187",
                reply(&["7F 22 31"], &["79A 03 7F 22 31 00 00 00 00"]),
            );
            s.set(
                "2181",
                reply(
                    &[
                        "015",
                        "0: 61 81 53 4A 4E 46",
                        "1: 41 41 5A 45 30 55 30",
                        "2: 30 30 30 30 30 31 00",
                        "3: 00 00 00 00 00 00 00",
                    ],
                    &[
                        "79A 10 15 61 81 53 4A 4E 46",
                        "79A 21 41 41 5A 45 30 55 30",
                        "79A 22 30 30 30 30 30 31 00",
                        "79A 23 00 00 00 00 00 00 00",
                    ],
                ),
            );
        }
        let unit = EcuDefinition {
            family: "NISSAN".to_string(),
            ..ecu_of(request, response, "VCM", EcuKind::Hybrid, false)
        };
        let vin = scan(&mut elm, &[unit]).remove(0).info.vin;
        (vin, count(&script, "2181"))
    };
    assert_eq!(run(0x797, 0x79A), ("SJNFAAZE0U0000001".to_string(), 1));
    assert_eq!(run(0x79B, 0x7BB).1, 0);
}

/// Some units refuse the question for all status bits as out of range, or do
/// not answer it, and hand out the list for the bits they have.
#[test]
fn a_unit_that_refuses_all_status_bits_is_asked_for_its_own() {
    let _lang = language(Language::English);
    let run = |answers: &[(&str, Reply)]| {
        let (mut elm, script) = script_rig("6");
        {
            let mut s = script.lock().unwrap();
            s.set("3E00", reply(&["7E"], &["7DC 01 7E 00 00 00 00 00 00"]));
            for (question, answer) in answers {
                s.set(question, answer.clone());
            }
        }
        let ecu = scan(&mut elm, &[ecu(0x7D4, 0x7DC, "MDPS")]).remove(0);
        (ecu, script)
    };
    let out_of_range = || reply(&["7F 19 31"], &["7DC 03 7F 19 31 00 00 00 00"]);
    let stored = |bits: &str| {
        let line = format!("59 02 {bits} 56 11 00 08");
        let whole = format!("7DC 07 59 02 {bits} 56 11 00 08");
        reply(&[&line], &[&whole])
    };
    let active = || {
        reply(
            &["00B", "0: 59 02 89 56 11 00", "1: 08 56 12 00 01 00 00"],
            &["7DC 10 0B 59 02 89 56 11 00", "7DC 21 08 56 12 00 01 00 00"],
        )
    };
    let codes = |ecu: &UdsEcu| -> Vec<String> { ecu.dtcs.iter().map(|d| d.code.clone()).collect() };

    // The second question holds the bits the unit named.
    let (ecu, script) = run(&[
        ("1902FF", out_of_range()),
        ("190208", stored("89")),
        ("190289", active()),
    ]);
    assert!(ecu.dtcs_read && ecu.note.is_empty(), "{}", ecu.note);
    assert_eq!(codes(&ecu), ["C1611", "C1612"]);
    assert_eq!(count(&script, "190289"), 1);

    // Silent to FF, and nothing but stored faults: one question is enough.
    let (ecu, script) = run(&[("190208", stored("08"))]);
    assert!(ecu.dtcs_read && ecu.note.is_empty(), "{}", ecu.note);
    assert_eq!(codes(&ecu), ["C1611"]);
    let asked = |s: &str| s.starts_with("1902");
    let questions: Vec<String> = sent(&script).into_iter().filter(|c| asked(c)).collect();
    assert_eq!(questions, ["1902FF", "190208"]);

    // The rest stays in the unit: the page says so.
    let (ecu, _) = run(&[
        ("1902FF", out_of_range()),
        ("190208", stored("89")),
        ("190289", out_of_range()),
    ]);
    assert!(ecu.dtcs_read && ecu.note.contains("Only the stored faults"));
    assert_eq!(codes(&ecu), ["C1611"]);

    // Refused twice: the first refusal is the one shown.
    let other = reply(&["7F 19 22"], &["7DC 03 7F 19 22 00 00 00 00"]);
    let (ecu, _) = run(&[("1902FF", out_of_range()), ("190208", other)]);
    assert!(!ecu.dtcs_read && ecu.note.contains("0x31"), "{}", ecu.note);

    // Any other refusal is final.
    let refused = reply(&["7F 19 11"], &["7DC 03 7F 19 11 00 00 00 00"]);
    let (ecu, script) = run(&[("1902FF", refused), ("190208", stored("89"))]);
    assert!(!ecu.dtcs_read);
    assert_eq!(count(&script, "190208"), 0);
}

/// A Hyundai or Kia unit names itself in F100 (opendbc, fingerprints.py, MIT).
#[test]
fn a_hyundai_unit_says_its_name() {
    let _lang = language(Language::English);
    for (family, name) in [("HYUNDAI", "OS MDPS"), ("", "")] {
        let (mut elm, script) = script_rig("6");
        {
            let mut s = script.lock().unwrap();
            s.set("3E00", reply(&["7E"], &["7DC 01 7E 00 00 00 00 00 00"]));
            s.set(
                "22F100",
                reply(
                    &["00C", "0: 62 F1 00 F1 00 4F", "1: 53 20 4D 44 50 53 00"],
                    &["7DC 10 0C 62 F1 00 F1 00 4F", "7DC 21 53 20 4D 44 50 53 00"],
                ),
            );
        }
        let unit = EcuDefinition {
            family: family.to_string(),
            ..ecu(0x7D4, 0x7DC, "MDPS")
        };
        let found = scan(&mut elm, &[unit]).remove(0);
        assert_eq!(found.info.system_name, name);
        assert_eq!(count(&script, "22F100"), usize::from(!family.is_empty()));
    }
}

/// The engine of a Saab 9-3: 19 is refused with 7F 19 11, the faults come over
/// A9 81 as single frames on 5E8. Bytes worked out from gocan and
/// openLAN93ng, no recording exists.
#[test]
fn the_fault_list_of_a_saab_9_3_comes_over_the_older_service() {
    const ASK: &str = "03A9811200000000";
    let _lang = language(Language::English);
    let refused = |s: &mut ScriptState| {
        s.set("3E00", reply(&["7E"], &["7E8 01 7E 00 00 00 00 00 00"]));
        s.set(
            "1902FF",
            reply(&["7F 19 11"], &["7E8 03 7F 19 11 00 00 00 00"]),
        );
    };
    let answer = |lines: &[&str]| reply(lines, lines);
    let unit = |allowed: bool| EcuDefinition {
        gm_fault_mask: if allowed { 0x12 } else { 0 },
        ..ecu_of(0x7E0, 0x7E8, "Engine", EcuKind::Engine, false)
    };
    let run = |allowed: bool, answers: Vec<Reply>| {
        let (mut elm, script) = script_rig("6");
        {
            let mut s = script.lock().unwrap();
            refused(&mut s);
            if !answers.is_empty() {
                s.set_all(ASK, answers);
            }
        }
        let ecu = scan(&mut elm, &[unit(allowed)]).remove(0);
        (ecu, script)
    };
    let fault = "5E8 81 E1 03 5A 10 00 00 00";
    let end = "5E8 81 00 00 00 7E 00 00 00";
    let busy = "7E8 03 7F A9 78 00 00 00 00";

    // Two ids are let in, and everything is put back afterwards.
    let (ecu, script) = run(true, vec![answer(&[busy, fault, end])]);
    assert!(ecu.dtcs_read);
    assert_eq!(ecu.dtcs.len(), 1);
    assert_eq!(ecu.dtcs[0].code, "U2103");
    assert!(ecu.note.contains("older service A9"), "{}", ecu.note);
    let commands = sent(&script);
    let at = |cmd: &str| commands.iter().rposition(|c| c == cmd).expect(cmd);
    assert!(at("ATCF5E8") < at(ASK) && at("ATCM5FF") < at(ASK));
    for back in ["ATCAF1", "ATCRA7E8", "ATH0", "ATAT1", "ATST32"] {
        assert!(at(back) > at(ASK), "{back}");
    }
    // Nothing else of A9, and no other service of its kind.
    assert!(
        commands
            .iter()
            .filter(|c| c.contains("A9"))
            .all(|c| c == ASK)
    );

    // An empty list with its end is a unit without faults.
    let (ecu, _) = run(true, vec![answer(&[end])]);
    assert!(ecu.dtcs_read && ecu.dtcs.is_empty());

    // The end is missing: never a car without faults. Asked once more.
    let (ecu, script) = run(true, vec![answer(&[fault])]);
    assert!(!ecu.dtcs_read && ecu.dtcs.is_empty());
    assert!(ecu.note.contains("U2103"), "{}", ecu.note);
    assert_eq!(count(&script, ASK), 2);
    let (ecu, _) = run(true, vec![answer(&[busy])]);
    assert!(!ecu.dtcs_read);
    let (ecu, _) = run(true, vec![answer(&[busy]), answer(&[fault, end])]);
    assert!(ecu.dtcs_read && ecu.dtcs.len() == 1);

    // A torn frame may have been a fault, whatever the end says. What both
    // tries heard counts together.
    let torn = "5E8 81 01 2";
    let second = "5E8 81 01 20 02 10 00 00 00";
    let first = answer(&[fault, torn, end]);
    let (ecu, _) = run(true, vec![first.clone(), answer(&[second, end])]);
    let codes: Vec<&str> = ecu.dtcs.iter().map(|d| d.code.as_str()).collect();
    assert_eq!(codes, ["U2103", "P0120"]);
    let (ecu, _) = run(true, vec![first.clone(), first]);
    assert!(!ecu.dtcs_read && ecu.note.contains("U2103"), "{}", ecu.note);

    // Refused, silent, and a car that is not a Saab 9-3.
    let (ecu, script) = run(true, vec![answer(&["7E8 03 7F A9 11 00 00 00 00"])]);
    assert!(!ecu.dtcs_read && ecu.note.contains("0x11"), "{}", ecu.note);
    assert_eq!(count(&script, ASK), 1);
    let (ecu, _) = run(true, Vec::new());
    assert!(!ecu.dtcs_read && !ecu.note.is_empty());
    let (ecu, script) = run(false, vec![answer(&[end])]);
    assert!(!ecu.dtcs_read);
    assert_eq!(count(&script, ASK), 0);
}

/// An adapter without a receive filter (issue 137) still knows the mask. It
/// must not stay, or every unit asked later would seem silent.
#[test]
fn the_mask_of_a_saab_fault_list_goes_off_without_a_receive_filter() {
    let _lang = language(Language::English);
    let end = "5E8 81 00 00 00 7E 00 00 00";
    let (mut elm, script) = script_rig("6");
    {
        let mut s = script.lock().unwrap();
        s.refused = BTreeSet::from(["ATCRA7E8".into(), "ATCRA".into()]);
        s.set("3E00", reply(&["7E"], &["7E8 01 7E 00 00 00 00 00 00"]));
        s.set(
            "1902FF",
            reply(&["7F 19 11"], &["7E8 03 7F 19 11 00 00 00 00"]),
        );
        s.set("03A9811200000000", reply(&[end], &[end]));
    }
    let engine = EcuDefinition {
        gm_fault_mask: 0x12,
        ..ecu_of(0x7E0, 0x7E8, "Engine", EcuKind::Engine, false)
    };
    let ecu = scan(&mut elm, &[engine]).remove(0);
    assert!(ecu.dtcs_read && ecu.dtcs.is_empty(), "{}", ecu.note);
    let commands = sent(&script);
    let mask = commands.iter().position(|c| c == "ATCM5FF").expect("mask");
    assert!(
        commands[mask..]
            .windows(2)
            .any(|pair| pair == ["ATCRA7E8", "ATAR"])
    );
}

/// A code that lost its last bytes is not an empty fault memory. The filling
/// some adapters hand on with the last frame is no code.
#[test]
fn half_a_code_is_no_empty_fault_memory() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    let mut read = |line: &str| {
        script.lock().unwrap().set("1902FF", reply(&[line], &[]));
        Uds::new(&mut elm).read_dtcs(0xFF)
    };
    for half in ["59 02 FF 01 33", "59 02 FF 00 35", "59 02 FF 01 33 00"] {
        assert_eq!(
            read(half).expect_err(half),
            "Lange Antwort kam nicht vollständig an."
        );
    }
    for empty in [
        "59 02 FF",
        "59 02 FF 00 00 00",
        "59 02 FF AA AA",
        "59 02 FF 55",
    ] {
        assert_eq!(read(empty).expect(empty).len(), 0);
    }
    assert_eq!(read("59 02 FF 01 33 00 09").expect("one code").len(), 1);
}

/// The units that answer OBD with 29 bit are there, whatever the list knows.
/// The headers are only on for the question.
#[test]
fn the_units_heard_on_a_29_bit_car_are_known() {
    let answers = reply(
        &["41 00 BE 1F A8 13", "41 00 80 00 00 01"],
        &[
            "18 DA F1 10 06 41 00 BE 1F A8 13",
            "18 DA F1 18 06 41 00 80 00 00 01",
        ],
    );
    let (mut elm, script) = script_rig_with("7", |car| car.set("0100", answers));
    clear_sent(&script);
    let heard: Vec<u32> = units_heard(&mut elm).iter().map(|d| d.request).collect();
    assert_eq!(heard, [0x18DA_10F1, 0x18DA_18F1]);
    assert_eq!(sent(&script), ["ATH1", "0100", "ATH0"]);

    let (mut elm, script) = script_rig("6");
    clear_sent(&script);
    assert!(units_heard(&mut elm).is_empty());
    assert!(sent(&script).is_empty());
}

/// On a bus that reports errors nobody can answer, so nothing is known about
/// the unit, least of all that it is not fitted.
#[test]
fn a_bus_error_does_not_make_a_unit_missing() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    for question in ["3E00", "22F187"] {
        let error = reply(&["CAN ERROR"], &["CAN ERROR"]);
        script.lock().unwrap().set(question, error);
    }
    let ecus = scan(&mut elm, &[ecu(0x760, 0x768, "ABS")]);
    assert!(!ecus[0].present);
    assert!(ecus[0].refused_by_adapter, "{}", ecus[0].note);
    assert!(!ecus[0].note.contains("nicht verbaut"), "{}", ecus[0].note);
}

/// The same for a BMW, whose units are asked with raw frames.
#[test]
fn bmw_addressing_a_bus_error_does_not_make_a_unit_missing() {
    let _lang = german();
    let (mut elm, script) = script_rig("6");
    for question in ["12023E0000000000", "120322F187000000"] {
        let error = reply(&["CAN ERROR"], &["CAN ERROR"]);
        script.lock().unwrap().set(question, error);
    }
    let ecus = scan(&mut elm, &[bmw_unit(0x12, "DME")]);
    assert!(!ecus[0].present);
    assert!(ecus[0].refused_by_adapter, "{}", ecus[0].note);
    assert!(!ecus[0].note.contains("nicht verbaut"), "{}", ecus[0].note);
}

/// The scan finds a unit that only answers 22 F1 87, also when a frame of
/// that answer never arrives.
#[test]
fn bmw_addressing_a_cut_answer_does_not_make_a_unit_missing() {
    let _lang = german();
    let (mut elm, script) = script_rig_with("6", |s| {
        s.set("120322F187000000", reply(&["F1 10 14 62 F1 87 41 42"], &[]));
        s.set("1230000000000000", reply(&["F1 21 43 44 45 46 47 48"], &[]));
    });
    let ecus = scan(&mut elm, &[bmw_unit(0x12, "DME")]);
    assert!(ecus[0].present, "{}", ecus[0].note);
    // Asked twice by the scan and twice for the part number.
    assert_eq!(count(&script, "120322F187000000"), 4);
}

#[test]
fn bmw_addressing_a_fault_list_with_a_lost_part_is_asked_again() {
    let _lang = german();
    let (mut elm, script) = script_rig_with("6", |s| {
        s.set("12031902FF000000", reply(&["F1 10 0B 59 02 FF 48 0A"], &[]));
        // The first time nothing follows the first frame.
        s.set_all(
            "1230000000000000",
            vec![
                reply(&["NO DATA"], &[]),
                reply(&["F1 21 10 2F 11 80 01 08"], &[]),
            ],
        );
    });
    let mut uds = Uds::new(&mut elm);
    uds.select(&bmw_unit(0x12, "DME")).expect("selected");
    assert_eq!(uds.read_dtcs(0xFF).expect("faults").len(), 2);

    let nothing = reply(&["NO DATA"], &[]);
    script.lock().unwrap().set("1230000000000000", nothing);
    assert_eq!(
        uds.read_dtcs(0xFF).expect_err("incomplete"),
        "Lange Antwort kam nicht vollständig an."
    );
}

/// A car behind a cable that comes off after so many commands.
struct CableOff {
    car: ScriptCar,
    left: Arc<AtomicUsize>,
}

impl Transport for CableOff {
    fn write(&mut self, data: &[u8]) -> bool {
        if self.lost() {
            return false;
        }
        self.left.fetch_sub(1, Ordering::SeqCst);
        self.car.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.car.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.car.flush_input();
    }
    fn name(&self) -> String {
        self.car.name()
    }
    fn lost(&mut self) -> bool {
        self.left.load(Ordering::SeqCst) == 0
    }
}

/// Wherever the cable comes off, a unit was read or was not asked. None is
/// called missing, and none has an empty fault memory that was not read.
#[test]
fn a_cable_that_comes_off_in_a_scan_makes_no_unit_missing_or_fine() {
    let _lang = german();
    let list = &demo_ecus()[..3];
    let mut whole = 0;
    for commands in 1..80 {
        let (car, script) = ScriptCar::new();
        {
            let mut car = script.lock().unwrap();
            car.set("3E00", reply(&["7E 00"], &["768 02 7E 00"]));
            car.set("1902FF", reply(&["59 02 FF 01 33 00 09"], &[]));
        }
        let left = Arc::new(AtomicUsize::new(usize::MAX));
        let mut elm = caruspex_link::Elm327::new();
        let cable = CableOff {
            car,
            left: left.clone(),
        };
        elm.connect(Box::new(cable), "6").expect("connects");
        left.store(commands, Ordering::SeqCst);
        let ecus = scan(&mut elm, list);
        assert_eq!(ecus.len(), list.len());
        for unit in &ecus {
            assert!(
                unit.present || unit.refused_by_adapter,
                "after {commands}: {}",
                unit.note
            );
            assert!(!unit.dtcs_read || unit.dtcs.len() == 1, "after {commands}");
            if unit.refused_by_adapter {
                assert_eq!(unit.note, "Die Verbindung zum Adapter ist weg.");
            }
        }
        whole += usize::from(ecus.iter().all(|e| e.dtcs_read));
    }
    // The cable came off before the end and after it.
    assert!((1..79).contains(&whole), "{whole}");
}

#[test]
fn codes_whose_test_has_not_run_are_no_faults() {
    // A Ford lists every code it knows (issue 527).
    let (mut elm, script) = script_rig("6");
    let set = |cmd: &str, r: Reply| script.lock().unwrap().set(cmd, r);
    let answer = |payload: &str| reply(&[payload], &[payload]);
    set("1902FF", answer("59 02 FF 01 71 00 50"));
    let mut uds = Uds::new(&mut elm);
    assert!(uds.read_dtcs(0xFF).unwrap().is_empty());
    set("1902FF", answer("59 02 FF 01 71 00 58"));
    let codes = uds.read_dtcs(0xFF).unwrap();
    assert_eq!(codes.len(), 1);
    assert!(codes[0].confirmed);
}

#[test]
fn a_fault_list_that_never_arrives_whole_is_asked_for_without_untested_codes() {
    let (mut elm, script) = script_rig("6");
    let set = |cmd: &str, r: Reply| script.lock().unwrap().set(cmd, r);
    set(
        "1902FF",
        reply(
            &["01B", "0: 59 02 FF 01 71 00", "1: 50 04 20 00 50 03 00"],
            &[],
        ),
    );
    let mut uds = Uds::new(&mut elm);
    assert!(uds.read_dtcs(0xFF).is_err());
    set("1902AF", reply(&["59 02 FF 03 00 00 2F"], &[]));
    let codes = uds.read_dtcs(0xFF).unwrap();
    assert_eq!(codes.len(), 1);
    assert_eq!(codes[0].code, "P0300");
}
