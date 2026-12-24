//! Commands typed by hand, looked at from the adapter's side: what is
//! refused must not reach it, and what reaches it only reads.

mod common;

use std::sync::{Arc, Mutex};

use caruspex_link::guard::{
    Refusal, may_leave, may_reach_a_car, only_reads, truck_frame_may_leave,
};
use caruspex_link::{Elm327, Transport, hex_to_bytes};
use common::{answer, normalize};
use proptest::prelude::*;

/// An adapter that keeps every line it was sent.
#[derive(Default)]
struct Listener {
    sent: Arc<Mutex<Vec<String>>>,
    /// The protocol in use, as ATDPN says it; ATSP changes it.
    protocol: String,
    /// What a reset brings back.
    stored: Arc<Mutex<String>>,
    pending: Vec<u8>,
}

impl Transport for Listener {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = normalize(data);
        self.pending = match command.as_str() {
            "ATZ" | "ATWS" | "ATD" => {
                self.protocol = self.stored.lock().unwrap().clone();
                answer(&[if command == "ATD" {
                    "OK"
                } else {
                    "ELM327 v1.5"
                }])
            }
            "ATDPN" => answer(&[&self.protocol]),
            c if c.starts_with("AT") => {
                if let Some(protocol) = c.strip_prefix("ATSP").or(c.strip_prefix("ATTP")) {
                    self.protocol = protocol.to_string();
                }
                answer(&["OK"])
            }
            "0100" => answer(&["41 00 BE 1F A8 13"]),
            _ => answer(&["NO DATA"]),
        };
        // Whole lines: a second one hidden in the text would show up.
        let text = String::from_utf8_lossy(data).to_uppercase();
        self.sent.lock().unwrap().extend(
            text.split(['\r', '\n'])
                .map(|l| l.replace(' ', ""))
                .filter(|l| !l.is_empty()),
        );
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.pending)
    }
    fn flush_input(&mut self) {
        self.pending.clear();
    }
    fn name(&self) -> String {
        "Test".into()
    }
}

fn connected() -> (Elm327, Arc<Mutex<Vec<String>>>) {
    connected_with_stored("6")
}

fn connected_with_stored(protocol: &str) -> (Elm327, Arc<Mutex<Vec<String>>>) {
    let transport = Listener {
        stored: Arc::new(Mutex::new(protocol.into())),
        ..Listener::default()
    };
    let sent = transport.sent.clone();
    let mut elm = Elm327::new();
    elm.connect(Box::new(transport), "6").expect("connects");
    sent.lock().unwrap().clear();
    (elm, sent)
}

#[test]
fn a_refused_command_never_reaches_the_adapter() {
    let (mut elm, sent) = connected();
    for (command, why) in [
        ("", Refusal::NotACommand),
        ("0100\r04", Refusal::NotACommand),
        ("04", Refusal::Clears),
        ("2EF19001", Refusal::Service(0x2E)),
        ("2701", Refusal::Service(0x27)),
        ("ATCAF0", Refusal::AdapterCommand),
        ("STPX H:7E0, D:3101FF00", Refusal::Service(0x31)),
    ] {
        assert_eq!(
            elm.send_by_hand(command, 100).err(),
            Some(why),
            "{command:?}"
        );
    }
    assert!(sent.lock().unwrap().is_empty());
}

#[test]
fn a_request_goes_out_with_the_length_added_by_the_adapter() {
    let (mut elm, sent) = connected();
    let reply = elm.send_by_hand("01 00", 100).expect("allowed");
    assert_eq!(reply.lines, ["41 00 BE 1F A8 13"]);
    assert_eq!(*sent.lock().unwrap(), ["ATDPN", "ATCAF1", "0100"]);
    sent.lock().unwrap().clear();
    elm.send_by_hand("atrv", 100).expect("allowed");
    assert_eq!(*sent.lock().unwrap(), ["ATRV"]);
}

/// `ATSH 52E` becomes 00 05 2E, which KWP2000 reads as five bytes with the
/// service 2E in front; 714 brings 14 and 400 brings 04 the same way. On CAN
/// they are plain ids.
#[test]
fn a_can_header_only_goes_out_on_can() {
    let request = |elm: &mut Elm327, command: &str| elm.send_by_hand(command, 100).err();
    for header in ["400", "52E", "714", "002EF1", "18DA10F1"] {
        let (mut elm, sent) = connected();
        assert_eq!(request(&mut elm, &format!("ATSH{header}")), None);
        assert_eq!(request(&mut elm, "22F190"), None, "{header} on CAN");
        // The protocol changes afterwards: the header is still set.
        for protocol in ["5", "4", "A3", "0", "1", "A6"] {
            assert_eq!(request(&mut elm, &format!("ATSP{protocol}")), None);
            sent.lock().unwrap().clear();
            for command in ["22F190", "STPX D:22F190"] {
                let refusal = request(&mut elm, command);
                assert_eq!(refusal, Some(Refusal::CanHeader), "{header} on {protocol}");
            }
            assert!(
                !sent
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|line| line.contains("22F190"))
            );
        }
        // A header with an address, or a reset, and it works again.
        assert_eq!(request(&mut elm, "ATSP5"), None);
        assert_eq!(request(&mut elm, "ATSHC133F1"), None);
        assert_eq!(request(&mut elm, "0100"), None);
        let with_header = format!("STPX H:{header}, D:22F190");
        assert_eq!(request(&mut elm, &with_header), Some(Refusal::CanHeader));
        assert_eq!(request(&mut elm, "ATSP6"), None);
        assert_eq!(request(&mut elm, &with_header), None);
    }
    let (mut elm, _) = connected();
    assert_eq!(request(&mut elm, "ATSHC00"), Some(Refusal::AdapterCommand));
}

/// The driver itself sets such headers for single units.
#[test]
fn a_can_header_of_the_program_counts_as_well() {
    let (mut elm, _) = connected();
    elm.send("ATSH714", 100);
    elm.send("ATSP5", 100);
    assert_eq!(
        elm.send_by_hand("0100", 100).err(),
        Some(Refusal::CanHeader)
    );
    elm.send("ATZ", 100);
    assert_eq!(elm.send_by_hand("0100", 100).err(), None);
}

/// What the program asks single control units goes by the protocol too, so a
/// change by hand must not leave it believing in CAN.
#[test]
fn the_driver_follows_a_protocol_chosen_by_hand() {
    let (mut elm, _) = connected();
    assert!(elm.is_can());
    for (command, id) in [
        ("ATSP5", '5'),
        ("at tp 6", '6'),
        ("ATSPA3", '3'),
        ("ATSP7", '7'),
        ("ATSP0", '0'),
    ] {
        elm.send_by_hand(command, 100).unwrap();
        assert_eq!(elm.protocol_id(), id, "{command}");
        assert_eq!(elm.is_can(), matches!(id, '6' | '7'), "{command}");
    }
    // With the search behind it, it may leave CAN by itself.
    elm.send_by_hand("ATSPA6", 100).unwrap();
    assert_eq!(elm.protocol_id(), '0');
    // A search ends on some protocol; the next command shows which.
    elm.send("ATSP8", 100);
    elm.send_by_hand("0100", 100).unwrap();
    assert_eq!(elm.protocol_id(), '8');
}

/// While the adapter searches, the length of the headers is unknown: they go
/// off, or no answer could be read any more.
#[test]
fn headers_go_off_with_a_protocol_nobody_knows() {
    let (mut elm, sent) = connected();
    assert!(elm.set_headers(true));
    elm.send_by_hand("ATSP7", 100).unwrap();
    assert!(elm.headers_on());
    elm.send_by_hand("ATSP0", 100).unwrap();
    assert!(!elm.headers_on());
    assert_eq!(sent.lock().unwrap().last().unwrap(), "ATH0");
    assert!(elm.request("0100", 0x41, 100).ok());
}

/// A reset brings back the protocol stored in the adapter, which need not be
/// the one the program chose.
#[test]
fn the_driver_follows_a_reset_by_hand() {
    for reset in ["ATZ", "at ws", "ATD"] {
        for (stored, id) in [("5", '5'), ("A5", '5'), ("0", '0'), ("A6", '0'), ("6", '6')] {
            let (mut elm, _) = connected_with_stored(stored);
            assert!(elm.is_can() && !elm.left_can_by_hand());
            elm.send_by_hand(reset, 100).unwrap();
            assert_eq!(elm.protocol_id(), id, "{reset}, {stored} stored");
            assert_eq!(elm.left_can_by_hand(), id != '6', "{reset}, {stored}");
        }
    }
    // Closing the protocol does not change which one is set.
    let (mut elm, sent) = connected_with_stored("5");
    elm.send_by_hand("ATPC", 100).unwrap();
    assert!(elm.is_can());
    // Asleep, nobody knows what it wakes up with. Asking right away would
    // still show the old protocol, so nothing is asked.
    sent.lock().unwrap().clear();
    elm.send_by_hand("ATLP", 100).unwrap();
    elm.send_by_hand("ATRV", 100).unwrap();
    assert_eq!(*sent.lock().unwrap(), ["ATLP", "ATRV"]);
    assert!(elm.left_can_by_hand());
    elm.send_by_hand("ATSP6", 100).unwrap();
    assert!(elm.is_can());
}

/// Every service there is, straight through the driver: only what reads or
/// clears the fault memory arrives.
#[test]
fn of_all_services_only_reading_and_clearing_get_out() {
    let (mut elm, sent) = connected();
    let mut out = Vec::new();
    for service in 0..=0xFFu8 {
        sent.lock().unwrap().clear();
        elm.send(&format!("{service:02X}01"), 100);
        if !sent.lock().unwrap().is_empty() {
            out.push(service);
        }
    }
    assert_eq!(
        out,
        [
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x09, 0x0A, 0x10, 0x12, 0x13, 0x14, 0x17,
            0x18, 0x19, 0x1A, 0x21, 0x22, 0x3E, 0xA9
        ]
    );
}

#[test]
fn a_write_hidden_in_a_line_is_found() {
    for (line, raw_frames) in [
        ("2EF19001", false),
        ("2e f1 90 01", false),
        ("2EF190011", false), // with the number of answers behind it
        ("22F190|2EF19001", false),
        ("STPX H:7E0, D:2EF19001, R:1", false),
        ("STPXH:7E0,D:22F190|STPXH:7E0,D:3101FF00", false),
        ("1002", false),
        ("042EF19001000000", true),
        ("042EF19001", true),
        ("60042EF190010000", true), // behind the address of a unit
        ("042EF19001AA", true),
        ("10142EF190010203", true),
        ("12042EF190010000", true),
        ("01042EF190010000", true), // the address could be a length
        // Service 30 in every form but the one frame that is flow control.
        ("0730000001000000", true),
        ("0730010000000000", true),
        ("07300000", true),
        ("042EF1", true), // the adapter fills it up
        ("30000000", false),
        ("6003300000000000", true),
    ] {
        assert!(may_leave(line, raw_frames).is_err(), "{line}");
    }
    for (line, raw_frames) in [
        ("ATSH7E0", false),
        ("STPX H:7E0, D:22F190, R:1", false),
        ("010C0D|0105", false),
        ("0100", false),
        ("04", false),
        ("03A9811A", true),
        ("0322F19000000000", true),
        ("600322F190", true),
        ("120322F190000000", true),
        ("010322F190000000", true),
        ("1230000000000000", true),
        ("3000000000000000", true),
        ("0730000000000000", true), // the battery unit of a BMW
        ("0130000000000000", true),
    ] {
        assert_eq!(may_leave(line, raw_frames), Ok(()), "{line}");
    }
}

/// Every kind of J1939 message, written out: only asking, the address claim
/// and the receiver's side of the transport protocol go out.
#[test]
fn a_truck_gets_requests_and_nothing_else() {
    let full = [0x11, 0, 0, 0, 0, 0, 0, 0];
    for page in 0..=3u32 {
        for pf in 0..=0xFFu32 {
            let id = 0x1800_00F9 | (page << 24) | (pf << 16);
            assert_eq!(
                truck_frame_may_leave(id, &full),
                page == 0 && matches!(pf, 0xEC | 0xEE),
                "{id:08X}"
            );
            assert_eq!(
                truck_frame_may_leave(id, &full[..3]),
                page == 0 && pf == 0xEA,
                "{id:08X}"
            );
        }
    }
    for control in 0..=0xFFu8 {
        let mut data = full;
        data[0] = control;
        assert_eq!(
            truck_frame_may_leave(0x1CEC_00F9, &data),
            matches!(control, 0x11 | 0x13 | 0xFF),
            "{control:02X}"
        );
    }
}

proptest! {
    /// Whatever is typed: every line that arrives is a command of the
    /// adapter or a request that only reads.
    #[test]
    fn only_reading_requests_arrive(
        typed in prop_oneof![
            "[0-9A-Fa-f ]{0,16}",
            "(AT|at|ST|A T)[0-9A-Z@ ]{0,10}",
            "STPX ?(H:7E0,)?D:[0-9A-F]{0,12}(,[A-Z]:[0-9A-F]{0,4})?",
            "[0-9A-F]{2,6}[\r\n|>\t ][0-9A-F]{2,6}",
            ".{0,12}",
        ]
    ) {
        thread_local! {
            static ADAPTER: std::cell::RefCell<(Elm327, Arc<Mutex<Vec<String>>>)> =
                std::cell::RefCell::new(connected());
        }
        ADAPTER.with_borrow_mut(|(elm, sent)| {
            sent.lock().unwrap().clear();
            let allowed = elm.send_by_hand(&typed, 100).is_ok();
            let lines = sent.lock().unwrap().clone();
            // Which protocol runs is asked first, and again after a change of
            // the protocol; refused, nothing else follows.
            if allowed {
                let compact = typed.replace(' ', "").to_uppercase();
                prop_assert!(lines.contains(&compact), "{:?}", lines);
            } else {
                prop_assert!(lines.iter().all(|line| line == "ATDPN"), "{:?}", lines);
            }
            for line in lines {
                let request = match line.strip_prefix("STPX") {
                    Some(rest) => rest.split("D:").nth(1).unwrap_or("").split(',').next().unwrap_or(""),
                    None if line.starts_with("AT") || line.starts_with("ST") => continue,
                    None => &line,
                };
                prop_assert!(only_reads(&hex_to_bytes(request)), "{}", line);
            }
            Ok(())
        })?;
    }

    /// The same for the program itself: whatever line it builds, no request
    /// arrives that could change something.
    #[test]
    fn nothing_that_changes_a_car_arrives(
        line in prop_oneof![
            "[0-9A-F]{0,16}",
            "STPX(H:7E0,)?D:[0-9A-F]{0,12}(,R:1)?",
            "[0-9A-F]{2,8}\\|[0-9A-F]{2,8}",
        ]
    ) {
        thread_local! {
            static ADAPTER: std::cell::RefCell<(Elm327, Arc<Mutex<Vec<String>>>)> =
                std::cell::RefCell::new(connected());
        }
        ADAPTER.with_borrow_mut(|(elm, sent)| {
            sent.lock().unwrap().clear();
            elm.send(&line, 100);
            let lines = sent.lock().unwrap().clone();
            for part in lines.iter().flat_map(|l| l.split('|')) {
                let request = match part.strip_prefix("STPX") {
                    Some(rest) => rest.split("D:").nth(1).unwrap_or("").split(',').next().unwrap_or(""),
                    None => part,
                };
                if request.len() >= 2 {
                    let whole = &request[..request.len() & !1];
                    prop_assert!(may_reach_a_car(&hex_to_bytes(whole)), "{}", part);
                }
            }
            Ok(())
        })?;
    }
}
