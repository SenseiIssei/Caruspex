//! Checks the KWP1281 state machine against a simulated control unit
//! (tests/test_kwp1281.cpp). This tests the path to the throttle body basic
//! settings without a car.

mod common;

use caruspex_i18n::Language;
use caruspex_link::ByteStream;
use caruspex_protocols::kwp1281::{
    Ecu, Kwp1281, decode_measurement, ecu_name, known_ecus, output_test_allowed,
};
use caruspex_protocols::kwp2000::{KLineProtocol, Kwp2000, wake_up_kline};
use caruspex_protocols::vag_kline::VagKLine;
use common::fake_ecu::FakeEcu;
use common::fake_ecu2000::FakeEcu2000;
use common::{approx, german, language};

fn connected(ecu: FakeEcu) -> Kwp1281<FakeEcu> {
    let mut protocol = Kwp1281::new(ecu, None);
    protocol.connect(Ecu::Engine).expect("connects");
    protocol
}

#[test]
fn connecting_wakes_the_right_control_unit() {
    let _lang = german();
    let mut protocol = Kwp1281::new(FakeEcu::default(), None);
    assert_eq!(protocol.connect(Ecu::Engine), Ok(()));
    assert_eq!(protocol.stream().woken_address(), 0x01);
    assert!(protocol.connected());
}

#[test]
fn the_control_unit_identification_is_read() {
    let _lang = german();
    let protocol = connected(FakeEcu::with_identification(&[
        "1C0906032AA ",
        "SIMOS 1.0 ",
        "Code 12345 ",
    ]));
    assert_eq!(protocol.identification().len(), 3);
    assert_eq!(protocol.identification()[0], "1C0906032AA ");
    assert_eq!(protocol.identification()[1], "SIMOS 1.0 ");
}

#[test]
fn a_binary_identification_block_becomes_hex() {
    // Coding and workshop number of the Climatronic of an Audi TT 8N
    // (issue 136); written raw they made the text report a binary file.
    let _lang = german();
    let protocol = connected(FakeEcu::with_identification(&[
        "8N0820043A  ",
        "\0\0P\u{4}T",
    ]));
    assert_eq!(protocol.identification()[0], "8N0820043A  ");
    assert_eq!(
        protocol.identification()[1],
        "Codierung 00040 [00 00 50 04 54]"
    );
    // The lowest bit belongs to the workshop number, not to the coding.
    let odd = connected(FakeEcu::with_identification(&["\0\0Q\u{4}T"]));
    assert_eq!(odd.identification()[0], "Codierung 00040 [00 00 51 04 54]");
    // Read from a VW Golf IV: Climatronic, and the engine unit (Marelli 4MV)
    // without the zero in front. The workshop number is a made-up one.
    let line = |payload: &str| {
        let unit = connected(FakeEcu::with_identification(&[payload]));
        unit.identification()[0].clone()
    };
    let fields = |bytes: &[u8]| bytes.iter().map(|&b| char::from(b)).collect::<String>();
    assert_eq!(
        line(&fields(&[0x00, 0x55, 0xF0, 0x04, 0xD4])),
        "Codierung 11000 [00 55 F0 04 D4]"
    );
    assert_eq!(
        line(&fields(&[0x00, 0x3E, 0x04, 0xD4])),
        "Codierung 00031 [00 3E 04 D4]"
    );
    // Any other binary block stays as it is.
    let other = connected(FakeEcu::with_identification(&["\u{1}\0P\u{4}T"]));
    assert_eq!(other.identification()[0], "[01 00 50 04 54]");
}

#[test]
fn other_control_units_can_be_addressed() {
    let _lang = german();
    let mut protocol = Kwp1281::new(FakeEcu::default(), None);
    protocol.connect(Ecu::Abs).expect("connects");
    assert_eq!(protocol.stream().woken_address(), 0x03);
}

/// Some units answer the clearing with the list as it is afterwards.
#[test]
fn clearing_that_answers_with_the_list_keeps_the_blocks_in_step() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.fault_payload = vec![0x11, 0x1B, 0x24];
    ecu.list_after_clear = Some(vec![0xFF, 0xFF, 0x88]);
    let mut protocol = connected(ecu);
    assert_eq!(protocol.clear_faults(), Ok(()));
    // The next command gets its own answer, not what is left of this one.
    assert_eq!(protocol.read_faults().expect("in step").len(), 0);
    assert_eq!(protocol.read_group(1).expect("in step").len(), 4);

    // A code that is still in that list was not cleared.
    protocol.stream_mut().list_after_clear = Some(vec![0x11, 0x1B, 0x24]);
    let error = protocol.clear_faults().expect_err("still there");
    assert!(error.contains("04379"), "{error}");
    assert_eq!(protocol.read_group(1).expect("in step").len(), 4);
}

#[test]
fn read_and_clear_the_fault_memory() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    // Two faults: 0x111B (4379) and 0x111C, the second one intermittent.
    ecu.fault_payload = vec![0x11, 0x1B, 0x24, 0x11, 0x1C, 0xA4];
    let mut protocol = connected(ecu);

    let faults = protocol.read_faults().expect("faults");
    assert_eq!(faults.len(), 2);
    assert_eq!(faults[0].code, 0x111B);
    assert_eq!(faults[1].code, 0x111C);
    // Bit 7 in the status byte means intermittent.
    assert!(faults[1].sporadic);
    assert!(!faults[0].sporadic);
    // The rest of it is the number behind the code, the same for both.
    assert_eq!(faults[0].full_code(), "04379-036");
    assert_eq!(faults[1].full_code(), "04380-036");

    protocol.clear_faults().expect("cleared");
    assert!(protocol.stream().clear_was_called);

    assert!(protocol.read_faults().expect("faults").is_empty());
}

#[test]
fn read_a_measuring_block() {
    let _lang = german();
    let mut protocol = connected(FakeEcu::default());
    let values = protocol.read_group(1).expect("values");
    assert_eq!(protocol.stream().last_group_requested, 1);
    assert_eq!(values.len(), 4);
    // Formula 0x01 is engine speed: 0.2 times A times B.
    assert_eq!(values[0].unit, "1/min");
    assert!(approx(values[0].value, 0.2 * 64.0 * 100.0));
}

#[test]
fn the_log_holds_the_bytes_of_a_measuring_block() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    // Speed and pressure, then the mileage, and a formula nobody knows.
    ecu.group_payload = vec![
        0x01, 0x12, 0xF4, 0x12, 0x1E, 0xFA, 0x24, 0x10, 0x20, 0x3F, 0x57, 0x56,
    ];
    let lines = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = lines.clone();
    let mut protocol = Kwp1281::new(
        ecu,
        Some(std::sync::Arc::new(move |line: &str| {
            seen.lock().unwrap().push(line.to_string());
        })),
    );
    protocol.connect(Ecu::Engine).expect("connects");
    let before = lines.lock().unwrap().len();
    protocol.read_group(3).expect("values");
    let lines = lines.lock().unwrap();
    assert!(
        lines[before..]
            .contains(&"   <- Block E7, 12 Bytes: 01 12 F4 12 1E FA 24 .. .. 3F .. ..".to_string()),
        "{lines:?}"
    );
    // The identification keeps to its length.
    let texts: Vec<_> = lines.iter().filter(|l| l.contains("<- Block F6")).collect();
    assert!(!texts.is_empty() && texts.iter().all(|l| l.ends_with(" Bytes")));
}

#[test]
fn basic_settings_is_a_separate_service() {
    let _lang = german();
    let mut protocol = connected(FakeEcu::default());
    let values = protocol.basic_setting(60).expect("values");
    assert_eq!(protocol.stream().last_basic_setting_group, 60);
    assert_eq!(protocol.stream().last_group_requested, -1); // not confused with reading
    assert!(!values.is_empty());
}

/// The driver holds the list, not the page: every other unit and every other
/// block is refused before anything goes out.
#[test]
fn basic_settings_only_adapt_the_throttle_body_of_the_engine() {
    let _lang = german();
    let units = known_ecus()
        .iter()
        .copied()
        .chain((0..=0x7F).map(Ecu::from_address));
    for unit in units {
        // The way of the app: the key bytes tell the protocol first.
        let mut line = VagKLine::new(FakeEcu::default(), None);
        line.connect(unit).expect("connects");
        assert_eq!(line.protocol(), KLineProtocol::Kwp1281);
        for group in 0..=0xFF {
            if unit == Ecu::Engine && [60, 98].contains(&group) {
                continue;
            }
            let error = line.basic_setting(group).expect_err("closed");
            assert!(error.contains("nur beim Motorsteuergerät"), "{error}");
        }
        assert_eq!(line.stream().last_basic_setting_group, -1, "{unit:?}");
    }

    let mut line = VagKLine::new(FakeEcu::default(), None);
    line.connect(Ecu::Engine).expect("connects");
    for group in [60, 98] {
        assert!(!line.basic_setting(group).expect("values").is_empty());
        assert_eq!(line.stream().last_basic_setting_group, i32::from(group));
    }
}

/// The output test moves real parts: of all 256 addresses only the listed ones
/// ever get the request.
#[test]
fn the_output_test_only_runs_at_the_listed_units() {
    let _lang = german();
    // Waking a unit takes the pauses real ones need, so many at a time.
    std::thread::scope(|threads| {
        for first in (0..=0xF8u8).step_by(8) {
            threads.spawn(move || (first..=first + 7).for_each(output_test_at));
        }
    });
}

fn output_test_at(address: u8) {
    let mut line = VagKLine::new(FakeEcu::default(), None);
    line.connect(Ecu::from_address(address)).expect("connects");
    assert_eq!(line.protocol(), KLineProtocol::Kwp1281);
    let allowed = [0x01, 0x08, 0x09].contains(&address);
    assert_eq!(output_test_allowed(Ecu::from_address(address)), allowed);
    let result = line.actuator_test();
    assert_eq!(result.is_ok(), allowed, "{address:02X}: {result:?}");
    assert_eq!(
        line.stream().actuator_test_count,
        i32::from(allowed),
        "{address:02X}"
    );
    if let Err(error) = result {
        assert!(error.contains("nur beim Motor (01)"), "{error}");
    }
}

#[test]
fn control_units_without_basic_settings_report_it_cleanly() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.supports_basic_setting = false;
    let mut protocol = connected(ecu);
    let error = protocol.basic_setting(98).expect_err("refused");
    assert!(!error.is_empty());
}

#[test]
fn several_requests_in_a_row_keep_the_rhythm() {
    let _lang = german();
    let mut protocol = connected(FakeEcu::default());
    for round in 0..5u8 {
        protocol.read_group(round + 1).expect("values");
        assert_eq!(protocol.stream().last_group_requested, i32::from(round) + 1);
    }
}

/// Issue 132: a group with 0x00 bytes (the second one of a session on an
/// ME7.5 at idle) failed with "Echo mismatch: expected FF, got 00" when the
/// serial port handed over one more 0x00 in front of the echo. Every group
/// of the session reads, with the right values.
#[test]
fn a_stray_zero_before_the_echo_does_not_end_the_session() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.stray_zero_after_zero = true;
    assert!(ecu.group_payload.contains(&0x00));
    let mut protocol = connected(ecu);
    for group in [2u8, 3, 4] {
        let values = protocol.read_group(group).expect("values");
        approx(values[0].value, 0.2 * 64.0 * 100.0);
        assert_eq!(protocol.stream().last_group_requested, i32::from(group));
    }
    assert!(protocol.read_faults().is_ok());
}

/// The stray byte is only skipped when the echo follows it: 00 and then
/// another wrong byte is still a wrong echo.
#[test]
fn a_wrong_echo_still_counts_as_wrong() {
    struct Scripted(std::collections::VecDeque<u8>);
    impl ByteStream for Scripted {
        fn slow_init(&mut self, _address: u8) -> bool {
            true
        }
        fn read_byte(&mut self, _timeout_ms: u64) -> Option<u8> {
            self.0.pop_front()
        }
        fn write_byte(&mut self, _value: u8) -> bool {
            true
        }
        fn echoes_own_bytes(&self) -> bool {
            true
        }
    }
    let _lang = german();
    // Sync, key bytes 01 8A; the echo of the reply 75 comes as 00 and 00.
    let line = Scripted([0x55, 0x01, 0x8A, 0x00, 0x00].into());
    let mut protocol = Kwp1281::new(line, None);
    let error = protocol.connect(Ecu::Engine).expect_err("wrong echo");
    assert!(error.contains("Echo passt nicht"), "{error}");
}

#[test]
fn disconnecting_signs_off_from_the_control_unit() {
    let _lang = german();
    let mut protocol = connected(FakeEcu::default());
    protocol.disconnect();
    assert!(!protocol.connected());
    assert_eq!(protocol.stream().end_output_count, 1);
}

#[test]
fn measuring_value_formulas_compute_correctly() {
    let _lang = german();
    // Engine speed
    let rpm = decode_measurement(0x01, 0x40, 0x64);
    assert_eq!(rpm.unit, "1/min");
    assert!(approx(rpm.value, 1280.0));

    // Temperature: A times (B minus 100) times 0.1
    let temp = decode_measurement(0x05, 0x01, 0xE2);
    assert_eq!(temp.unit, "Grad C");
    assert!(approx(temp.value, 0.1 * 1.0 * (226.0 - 100.0)));

    // Voltage
    let volt = decode_measurement(0x06, 0x0A, 0x8C);
    assert_eq!(volt.unit, "V");
    assert!(approx(volt.value, 0.001 * 10.0 * 140.0));

    // Air mass: the bytes of the ME7.5 of an Audi TT 8N in issue 132, at
    // idle (VCDS: 2.3 to 2.4 g/s) and at 1440 rpm.
    let idle = decode_measurement(0x19, 0xD6, 0x01);
    assert_eq!(idle.unit, "g/s");
    assert!((idle.value - 2.597).abs() < 0.001, "{}", idle.value);
    let faster = decode_measurement(0x19, 0xC6, 0x02);
    assert!((faster.value - 3.930).abs() < 0.001, "{}", faster.value);

    // Empty field
    assert!(!decode_measurement(0x00, 0x00, 0x00).valid);

    // An unknown formula does not fall over but returns the raw number.
    let unknown = decode_measurement(0xEE, 0x12, 0x34);
    assert!(unknown.valid);
    assert!(approx(unknown.value, f64::from(0x12 * 256 + 0x34)));
}

#[test]
fn control_unit_names_are_known() {
    let _lang = german();
    assert_eq!(ecu_name(Ecu::Engine), "01 Motor");
    assert_eq!(ecu_name(Ecu::Abs), "03 Bremsenelektronik (ABS)");
    assert!(known_ecus().len() >= 10);
    assert_eq!(Ecu::from_address(0x17), Ecu::InstrumentCluster);
    // Unknown addresses keep their number and get the fallback name.
    assert_eq!(Ecu::from_address(0x99).address(), 0x99);
    assert_eq!(ecu_name(Ecu(0x99)), "unbekannt");
}

#[test]
fn read_an_adaptation_channel() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.adaptation_value = 132;
    let mut protocol = connected(ecu);
    let value = protocol.read_adaptation(1).expect("channel");
    assert_eq!(protocol.stream().last_adaptation_channel, 1);
    assert_eq!(value, 132);
}

/// The layout as kw1281test reads it (AdaptationResponseBlock.cs, MIT):
/// title E6, then the channel, the value high byte first, and more bytes that
/// it only prints. Built from its code, not recorded from a car.
#[test]
fn the_adaptation_answer_is_channel_then_value() {
    let _lang = language(Language::English);
    let ask = |channel: u8, title: u8, reply: &[u8]| {
        let mut ecu = FakeEcu::default();
        ecu.adaptation_reply = Some((title, reply.to_vec()));
        connected(ecu).read_adaptation(channel)
    };
    assert_eq!(ask(2, 0xE6, &[2, 0x00, 0x96]), Ok(150));
    assert_eq!(ask(2, 0xE6, &[2, 0x01, 0x2C]), Ok(300));
    assert_eq!(ask(2, 0xE6, &[2, 0xFF, 0xFF]), Ok(65535));
    // What follows does not change the value.
    let long = [2, 0x00, 0x96, 1, 200, 20, 5, 10, 180];
    assert_eq!(ask(2, 0xE6, &long), Ok(150));

    // Too short, or about another channel: an error, never a zero.
    for reply in [&[][..], &[2], &[2, 0x96], &[3, 0x00, 0x96]] {
        let error = ask(2, 0xE6, reply).expect_err("no value");
        assert!(
            error.contains("does not match adaptation channel 2"),
            "{error}"
        );
    }
    // A measuring block is no answer to this, even if it looks like one.
    let error = ask(2, 0xE7, &[2, 0x00, 0x96]).expect_err("wrong block");
    assert!(error.contains("Unexpected response"), "{error}");
}

#[test]
fn control_units_without_adaptation_report_it_cleanly() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.supports_adaptation = false;
    let mut protocol = connected(ecu);
    let error = protocol.read_adaptation(99).expect_err("refused");
    assert!(!error.is_empty());
}

#[test]
fn output_test_names_the_active_component() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.actuator_name = "Tankentlueftungsventil N80".into();
    let mut protocol = connected(ecu);
    let actuator = protocol.actuator_test().expect("actuator");
    assert_eq!(actuator, "Tankentlueftungsventil N80");
    assert_eq!(protocol.stream().actuator_test_count, 1);
}

#[test]
fn output_test_without_a_data_byte_is_the_second_try() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.actuator_name = "Tankentlueftungsventil N80".into();
    ecu.actuator_test_data = Vec::new();
    let mut protocol = connected(ecu);
    let actuator = protocol.actuator_test().expect("actuator");
    assert_eq!(actuator, "Tankentlueftungsventil N80");
    assert_eq!(protocol.stream().actuator_test_count, 2);
}

#[test]
fn output_test_goes_through_every_step_to_the_end() {
    // Issue 69: the first step answered, the second timed out. The unit
    // takes three seconds for a step and wants its answer acknowledged
    // before the next one.
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.actuator_steps = vec![17833, 16825];
    ecu.actuator_delay_ms = 3000;
    let mut protocol = connected(ecu);
    assert_eq!(protocol.actuator_test().as_deref(), Ok("Stellglied 17833"));
    assert_eq!(protocol.actuator_test().as_deref(), Ok("Stellglied 16825"));
    assert_eq!(
        protocol.actuator_test().as_deref(),
        Ok("Ende der Stellglieddiagnose")
    );
    assert!(protocol.keep_alive().is_ok(), "the session goes on");
}

#[test]
fn vag_fault_numbers_get_plain_text() {
    let _lang = german();
    let mut ecu = FakeEcu::default();
    // 16486 corresponds to P0102, 561 is an old VAG-specific number.
    ecu.fault_payload = vec![0x40, 0x66, 0x24, 0x02, 0x31, 0x24];
    let mut protocol = connected(ecu);
    let faults = protocol.read_faults().expect("faults");
    assert_eq!(faults.len(), 2);
    assert_eq!(faults[0].code, 16486);
    assert!(faults[0].text.contains("P0102"));
    assert!(faults[0].text.contains("Luftmassenmesser"));
    assert_eq!(faults[1].code, 561);
    assert!(faults[1].text.contains("Gemischadaption"));
}

#[test]
fn an_unknown_address_is_woken_as_given() {
    let _lang = german();
    let mut protocol = Kwp1281::new(FakeEcu::default(), None);
    protocol.connect(Ecu::from_address(0x37)).expect("connects");
    assert_eq!(protocol.stream().woken_address(), 0x37);
    assert!(protocol.connected());
}

#[test]
fn the_k_line_protocols_take_a_boxed_stream() {
    let _lang = german();
    let boxed: Box<dyn ByteStream> = Box::new(FakeEcu::default());
    let mut old = Kwp1281::new(boxed, None);
    old.connect(Ecu::Engine).expect("connects");
    assert_eq!(old.read_group(1).expect("values").len(), 4);

    let boxed: Box<dyn ByteStream> = Box::new(FakeEcu2000::default());
    let mut line = VagKLine::new(boxed, None);
    line.connect(Ecu::Engine).expect("connects");
    assert_eq!(line.protocol(), KLineProtocol::Kwp2000);
    let mut stream = line.into_stream();

    let (key1, key2, protocol) = wake_up_kline(&mut stream, Ecu::Engine, None).expect("awake");
    assert_eq!(protocol, KLineProtocol::Kwp2000);
    let mut modern = Kwp2000::new(stream, None);
    modern.start(Ecu::Engine, key1, key2).expect("started");
    assert_eq!(modern.read_faults().expect("faults").len(), 2);
}

#[test]
fn header_and_body_measuring_blocks_are_read() {
    // Issue 72: some units answer the first group read with a header
    // (0x02) and the next ones with a body (0xF4) of one byte per field.
    let _lang = german();
    let mut ecu = FakeEcu::default();
    // Field 1: engine speed, formula 0x01 with NWb 0x40 and no table.
    // Field 2: temperature through a 17-point table (0x8C), NWb 40 as the
    // offset; the table runs 0, 10, 20 ... 160.
    let mut header = vec![0x01, 0x40, 0x00, 0x8C, 40, 17];
    header.extend((0..17u8).map(|i| i * 10));
    ecu.group_header = header;
    ecu.group_body = vec![100, 0x28];
    let mut protocol = connected(ecu);

    let values = protocol.read_group(1).expect("values");
    assert_eq!(values.len(), 2);
    assert!(approx(values[0].value, 0.2 * 64.0 * 100.0));
    assert_eq!(values[0].unit, "1/min");
    // MWb 0x28 = 40: between the points 20 and 30, half way, so 25; minus
    // the offset 40.
    assert!(approx(values[1].value, -15.0));
    assert!(values[1].valid);

    // From now on only bodies come; the header is kept.
    protocol.stream_mut().group_body = vec![50, 0x28];
    let again = protocol.read_group(1).expect("values again");
    assert!(approx(again[0].value, 640.0));
    assert!(approx(again[1].value, -15.0));
}

#[test]
fn texts_of_a_header_body_block_come_from_its_list() {
    let _lang = german();
    // Formula 0x8D: texts separated by 0x03, the body byte picks one.
    let header = [
        0x8D, 0x00, 8, b'A', b'U', b'S', 0x03, b'E', b'I', b'N', 0x03,
    ];
    let values = caruspex_protocols::decode_header_body(&header, &[1]);
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].label, "EIN");
    // A missing body byte leaves the field invalid instead of guessing.
    let values = caruspex_protocols::decode_header_body(&header, &[]);
    assert!(!values[0].valid);
}

#[test]
fn ordinary_measuring_blocks_still_work_next_to_header_body() {
    let _lang = german();
    let mut protocol = connected(FakeEcu::default());
    let values = protocol.read_group(2).expect("values");
    assert_eq!(values.len(), 4);
}

#[test]
fn headers_of_several_groups_are_kept() {
    // A unit that sends the header only on the first read of each group:
    // group 1, group 2, then group 1 again with only its body.
    let _lang = german();
    let mut ecu = FakeEcu::default();
    ecu.group_header = vec![0x01, 0x40, 0x00];
    ecu.group_body = vec![100];
    let mut protocol = connected(ecu);
    assert!(approx(protocol.read_group(1).expect("1")[0].value, 1280.0));
    protocol.stream_mut().group_header = vec![0x01, 0x20, 0x00];
    protocol.stream_mut().group_body = vec![100];
    assert!(approx(protocol.read_group(2).expect("2")[0].value, 640.0));
    // Group 1 again, body only: its own header still counts.
    protocol.stream_mut().group_body = vec![50];
    assert!(approx(
        protocol.read_group(1).expect("1 again")[0].value,
        640.0
    ));
}

#[test]
fn an_empty_text_of_the_list_is_no_value() {
    // The list ends with 0x03: the piece after it is empty.
    let header = [
        0x8D, 0x00, 8, b'A', b'U', b'S', 0x03, b'E', b'I', b'N', 0x03,
    ];
    let values = caruspex_protocols::decode_header_body(&header, &[2]);
    assert!(!values[0].valid, "{:?}", values[0]);
}

#[test]
fn tables_at_their_ends_stay_inside() {
    // Engine speed through a table: the last step (MWb 255) reads between
    // the last two points, never past them.
    let mut header = vec![0x8B, 10, 17];
    header.extend((0..17u8).map(|i| i * 10));
    let top = caruspex_protocols::decode_header_body(&header, &[255]);
    assert!(top[0].valid);
    assert!(approx(top[0].value, (150.0 + 10.0 * 15.0 / 16.0) * 10.0));
    let bottom = caruspex_protocols::decode_header_body(&header, &[0]);
    assert!(approx(bottom[0].value, 0.0));
    // A cut off header and table give fields marked as missing, no panic.
    for cut in 0..header.len() {
        let _ = caruspex_protocols::decode_header_body(&header[..cut], &[1, 2, 3]);
    }
}

#[test]
fn the_measuring_blocks_of_a_golf_iv_make_sense() {
    // Bytes of the Marelli 4MV (036906034CN) that the owner of the car read
    // and posted in #647, groups 002 to 004: idle, about 2470 rpm, and
    // ignition on with the engine off.
    let _lang = german();
    for (formula, a, b, value, unit) in [
        (0x01, 0x12, 0xF4, 878.4, "1/min"),
        (0x01, 0x31, 0xFD, 2479.4, "1/min"),
        (0x01, 0x31, 0xFB, 2459.8, "1/min"),
        (0x01, 0x01, 0x00, 0.0, "1/min"),
        (0x02, 0x27, 0xFE, 19.812, "%"),
        // Manifold pressure: low at idle, that of the air when it stands.
        (0x12, 0x1E, 0xFA, 300.0, "mbar"),
        (0x12, 0x18, 0xFF, 244.8, "mbar"),
        (0x12, 0x63, 0xFE, 1005.84, "mbar"),
        (0x03, 0x07, 0xDD, 3.094, "Grad"),
        (0x09, 0x32, 0x84, 5.0, "Grad"),
        (0x09, 0x32, 0x7F, 0.0, "Grad"),
        (0x06, 0x83, 0x64, 13.1, "V"),
        // The coolant half an hour after the first start, and the intake air.
        (0x1A, 0x28, 0x75, 77.0, "Grad C"),
        (0x1A, 0x28, 0x48, 32.0, "Grad C"),
    ] {
        let v = decode_measurement(formula, a, b);
        assert!(v.valid && approx(v.value, value), "{formula:02X}: {v:?}");
        assert_eq!(v.unit, unit, "{formula:02X}");
    }
}

#[test]
fn values_an_audi_a6_showed_as_raw_formulas() {
    // Issue 69: group 001 field 4 of the engine was "Formula 10 65334",
    // group 003 of the ABS "Formula 34". The arithmetic is that of
    // kw1281test (MIT); 1B, 1E and 34 stand only there and are marked.
    let _lang = german();
    let bits = decode_measurement(0x10, 0xFF, 0x36);
    assert_eq!(bits.label, "Bitmuster 00110110");
    assert!(approx(bits.value, 54.0));
    for (formula, a, b, value, unit) in [
        (0x34, 200, 50, 0.0, "Nm"),
        (0x34, 200, 75, 100.0, "Nm"),
        (0x34, 200, 25, -100.0, "Nm"),
        // Crankshaft degrees and a quantity that grows with both bytes.
        (0x1E, 24, 6, 12.0, "Grad"),
        (0x22, 50, 148, 10.0, "Grad"),
        (0x22, 50, 108, -10.0, "Grad"),
        // Before and, negative, after top dead centre.
        (0x04, 100, 104, 23.0, "Grad v.OT"),
        (0x04, 100, 150, -23.0, "Grad v.OT"),
        (0x1B, 100, 150, 22.0, "Grad v.OT"),
        (0x1B, 100, 100, -28.0, "Grad v.OT"),
        (0x27, 64, 128, 32.0, "mg/H"),
    ] {
        let v = decode_measurement(formula, a, b);
        assert!(v.valid && approx(v.value, value), "{formula:02X}: {v:?}");
        assert_eq!(v.unit, unit, "{formula:02X}");
        let marked = v.label.contains("unbestätigt");
        assert_eq!(marked, [0x1B, 0x1E, 0x34].contains(&formula), "{v:?}");
    }
}

#[test]
fn the_values_of_the_esp_keep_their_sign() {
    // Until now a number just below zero was one just below 65536.
    let _lang = german();
    for (formula, a, b, value, label) in [
        (0x51, 0xFF, 0xFF, -1.0, "Lenkung (unbestätigt)"),
        (0x51, 0x80, 0x00, -32768.0, "Lenkung (unbestätigt)"),
        (0x52, 0xFF, 0x9C, -100.0, "Formel 52"),
        (0x53, 0xFF, 0xF6, -10.0, "Bremse (unbestätigt)"),
        (0x55, 0x03, 0xE8, 1000.0, "Formel 55"),
    ] {
        let v = decode_measurement(formula, a, b);
        assert!(v.valid && approx(v.value, value), "{formula:02X}: {v:?}");
        assert_eq!(v.unit, "", "{formula:02X}");
        assert_eq!(v.label, label);
    }
}

#[test]
fn a_measuring_value_marked_valid_is_a_number() {
    for formula in 0..=255u8 {
        for a in [0u8, 1, 127, 128, 255] {
            for b in 0..=255u8 {
                let v = decode_measurement(formula, a, b);
                assert!(
                    !v.valid || v.value.is_finite(),
                    "formula {formula:02X} a {a} b {b}: {}",
                    v.value
                );
            }
        }
    }
}
