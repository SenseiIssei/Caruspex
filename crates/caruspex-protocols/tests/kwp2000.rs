//! Checks KWP2000 and the switch that decides based on the key bytes
//! (tests/test_kwp2000.cpp). This is the path an Audi A2 1.6 FSI with Bosch
//! MED takes.

mod common;

use caruspex_protocols::kwp1281::Ecu;
use caruspex_protocols::kwp2000::{
    KLineProtocol, Kwp2000, negative_response_text, protocol_from_key_bytes, session, wake_up_kline,
};
use caruspex_protocols::vag_kline::VagKLine;
use common::fake_ecu::FakeEcu;
use common::fake_ecu2000::FakeEcu2000;
use common::{approx, german};

fn line2000(ecu: FakeEcu2000) -> VagKLine<FakeEcu2000> {
    let mut line = VagKLine::new(ecu, None);
    line.connect(Ecu::Engine).expect("connects");
    line
}

#[test]
fn key_bytes_reveal_the_protocol() {
    // The old block protocol announces itself with 0x01 0x8A.
    assert_eq!(protocol_from_key_bytes(0x01, 0x8A), KLineProtocol::Kwp1281);
    // The Climatronic of the Audi TT 8N and A6 C5 with 0x01 0x05 (issue 136).
    assert_eq!(protocol_from_key_bytes(0x01, 0x05), KLineProtocol::Kwp1281);
    // KWP2000 announces itself with 0x6B or 0x6F and relatives.
    assert_eq!(protocol_from_key_bytes(0xEF, 0x8F), KLineProtocol::Kwp2000);
    assert_eq!(protocol_from_key_bytes(0x6B, 0x8F), KLineProtocol::Kwp2000);
    // Nonsense stays unknown instead of being guessed wrong.
    assert_eq!(protocol_from_key_bytes(0x00, 0x00), KLineProtocol::Unknown);
}

#[test]
fn the_switch_picks_kwp1281_for_an_old_control_unit() {
    let _lang = german();
    let mut line = VagKLine::new(FakeEcu::default(), None);
    line.connect(Ecu::Engine).expect("connects");
    assert_eq!(line.protocol(), KLineProtocol::Kwp1281);
    assert!(line.connected());
    assert!(!line.identification().is_empty());
}

#[test]
fn the_switch_picks_kwp2000_for_the_fsi_control_unit() {
    let _lang = german();
    let line = line2000(FakeEcu2000::default());
    assert_eq!(line.protocol(), KLineProtocol::Kwp2000);
    assert!(line.connected());
    assert_eq!(line.stream().woken_address(), 0x01);
    assert_eq!(line.stream().last_session, i32::from(session::DIAGNOSTICS));
    assert_eq!(line.identification().len(), 1);
    assert!(line.identification()[0].contains("MED"));
}

#[test]
fn read_and_clear_faults_over_kwp2000() {
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    // 0x4066 is 16486 and therefore P0102, 0x0231 is the old VAG number 561.
    ecu.faults = vec![0x40, 0x66, 0xE0, 0x02, 0x31, 0x60];
    let mut line = line2000(ecu);

    let faults = line.read_faults().expect("faults");
    assert_eq!(faults.len(), 2);
    assert_eq!(faults[0].code, 16486);
    assert!(faults[0].text.contains("Luftmassenmesser"));
    assert_eq!(faults[1].code, 561);
    assert!(faults[1].text.contains("Gemischadaption"));

    line.clear_faults().expect("cleared");
    assert!(line.stream().clear_was_called);

    assert!(line.read_faults().expect("faults").is_empty());
}

/// Bits 5 and 6 of the status say whether the fault is there right now, bit 7
/// whether it asks for the warning lamp (ISO 14230-3).
#[test]
fn the_warning_lamp_does_not_make_a_fault_present() {
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    ecu.faults = vec![
        0x40, 0x66, 0x60, // present, no lamp
        0x40, 0x67, 0xE8, // present, lamp
        0x40, 0x68, 0x20, // not present
        0x40, 0x69, 0xA0, // not present, lamp
    ];
    let faults = line2000(ecu).read_faults().expect("faults");
    let sporadic: Vec<bool> = faults.iter().map(|f| f.sporadic).collect();
    assert_eq!(sporadic, [false, false, true, true]);
}

/// The ESP unit of a VW Golf IV: a workshop tester showed 01542:008 and
/// 01164:008, both intermittent. The status bytes are made up to fit that.
#[test]
fn the_symptom_stands_behind_the_code() {
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    ecu.faults = vec![
        0x06, 0x06, 0x28, // 01542, symptom 8, not present
        0x04, 0x8C, 0xA8, // 01164, the same with the lamp
        0x06, 0x06, 0x60, // no symptom given
    ];
    let faults = line2000(ecu).read_faults().expect("faults");
    let codes: Vec<String> = faults.iter().map(|f| f.full_code()).collect();
    assert_eq!(codes, ["01542-008", "01164-008", "01542"]);
    assert!(faults[0].sporadic && faults[1].sporadic);
}

#[test]
fn a_list_shorter_than_its_count_is_not_the_whole_one() {
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    ecu.faults = vec![0x40, 0x66, 0xE0, 0x02, 0x31, 0x60];
    ecu.fault_count = Some(3);
    let error = line2000(ecu).read_faults().expect_err("one is missing");
    assert!(error.contains("16486, 00561"), "{error}");
}

#[test]
fn measuring_block_over_kwp2000() {
    let _lang = german();
    let mut line = line2000(FakeEcu2000::default());
    let values = line.read_group(3).expect("values");
    assert_eq!(line.stream().last_group, 3);
    assert_eq!(values.len(), 4);
    assert_eq!(values[0].unit, "1/min");
    assert!(approx(values[0].value, 0.2 * 64.0 * 100.0));
}

/// No free source says which session the basic settings need, and 85 is the
/// programming session in two of them.
#[test]
fn basic_settings_over_kwp2000_send_nothing() {
    let _lang = german();
    let mut line = line2000(FakeEcu2000::default());
    let sessions = line.stream().session_count;
    let group = line.stream().last_group;
    for block in [60, 98] {
        let error = line.basic_setting(block).expect_err("closed");
        assert!(error.contains("kein sicherer Weg belegt"), "{error}");
    }
    assert_eq!(line.stream().session_count, sessions);
    assert_eq!(line.stream().last_group, group);
    // Reading goes on.
    assert!(!line.read_group(3).expect("values").is_empty());
}

#[test]
fn only_the_diagnostic_session_is_opened_over_kwp2000() {
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    let (key1, key2, _) = wake_up_kline(&mut ecu, Ecu::Engine, None).expect("awake");
    let mut unit = Kwp2000::new(ecu, None);
    unit.start(Ecu::Engine, key1, key2).expect("started");
    let sessions = unit.stream().session_count;
    for mode in (0..=0xFF).filter(|&mode| mode != session::DIAGNOSTICS) {
        assert!(unit.request(&[0x10, mode]).is_err(), "{mode:02X}");
    }
    assert!(unit.request(&[0x10]).is_err());
    assert!(unit.request(&[0x10, session::DIAGNOSTICS, 0x85]).is_err());
    assert_eq!(unit.stream().session_count, sessions);
    assert!(unit.request(&[0x10, session::DIAGNOSTICS]).is_ok());
    assert_eq!(unit.stream().session_count, sessions + 1);
}

#[test]
fn keep_the_connection_alive_over_kwp2000() {
    let _lang = german();
    let mut line = line2000(FakeEcu2000::default());
    assert_eq!(line.keep_alive(), Ok(()));
}

#[test]
fn disconnecting_signs_off_from_the_kwp2000_control_unit() {
    let _lang = german();
    let mut line = line2000(FakeEcu2000::default());
    line.disconnect();
    assert!(!line.connected());
    assert!(line.stream().stopped);
    // Handing the stream back signs off as well.
    let mut again = line2000(line.into_stream());
    assert!(again.connected());
    again.keep_alive().expect("alive");
    assert!(again.into_stream().stopped);
}

#[test]
fn what_kwp2000_cannot_do_is_reported_instead_of_failing_silently() {
    let _lang = german();
    let mut line = line2000(FakeEcu2000::default());

    let error = line.read_adaptation(1).expect_err("not for KWP2000");
    assert!(error.contains("KWP2000"));

    let error = line.actuator_test().expect_err("not for KWP2000");
    assert!(error.contains("KWP2000"));
}

#[test]
fn rejected_services_come_back_in_plain_text() {
    let _lang = german();
    assert!(negative_response_text(0x11).contains("nicht unterstützt"));
    assert!(negative_response_text(0x22).contains("Bedingungen"));
    assert!(negative_response_text(0x33).contains("Freischaltcode"));
    assert!(!negative_response_text(0xAB).is_empty());
}

#[test]
fn header_addresses_follow_the_known_exceptions() {
    use caruspex_protocols::{header_addresses, key_word};
    assert_eq!(key_word(0x6B, 0x8F), 2027);
    assert_eq!(key_word(0xEF, 0x8F), 2031);
    // MK60 ABS: woken at 0x03, listens at 0x28.
    assert_eq!(header_addresses(0x03, 0x6B, 0x8F), vec![0x03, 0x28]);
    // EDC16: woken at 0x01 with key word 2031, listens at 0x10.
    assert_eq!(header_addresses(0x01, 0xEF, 0x8F), vec![0x01, 0x10]);
    // EDC15 and everything else: the wake-up address only.
    assert_eq!(header_addresses(0x01, 0x6B, 0x8F), vec![0x01]);
    assert_eq!(header_addresses(0x46, 0x6B, 0x8F), vec![0x46]);
    // The cluster of an Audi A4 B7 and the immobilizer in it.
    assert_eq!(header_addresses(0x17, 0x6B, 0x8F), vec![0x17, 0x61]);
    assert_eq!(header_addresses(0x25, 0x6B, 0x8F), vec![0x25, 0xC0]);
}

#[test]
fn the_abs_that_listens_at_0x28_is_reached() {
    // Issue 72: the MK60 of the Audi TT 8N is woken at 0x03 but ignores
    // everything sent to 0x03.
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    ecu.key_bytes = (0x6B, 0x8F);
    ecu.header_address = Some(0x28);
    let mut line = VagKLine::new(ecu, None);
    line.connect(Ecu::Abs).expect("connects");
    assert_eq!(line.protocol(), KLineProtocol::Kwp2000);
    assert_eq!(line.stream().woken_address(), 0x03);
    assert_eq!(line.stream().ignored_requests, 1);
    assert_eq!(line.read_faults().expect("faults").len(), 2);
    assert_eq!(line.stream().ignored_requests, 1);
}

#[test]
fn a_unit_that_answers_at_its_wake_up_address_is_not_asked_twice() {
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    ecu.key_bytes = (0x6B, 0x8F);
    let line = {
        let mut line = VagKLine::new(ecu, None);
        line.connect(Ecu::Abs).expect("connects");
        line
    };
    assert_eq!(line.stream().session_count, 1);
}

#[test]
fn a_unit_silent_at_every_header_address_is_reported() {
    let _lang = german();
    let mut ecu = FakeEcu2000::default();
    ecu.header_address = Some(0x55);
    let mut line = VagKLine::new(ecu, None);
    let error = line.connect(Ecu::Engine).expect_err("no session");
    assert!(error.contains("01, 10"), "{error}");
    assert!(!line.connected());
}
