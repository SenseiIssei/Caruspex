//! Commands typed by hand, looked at from the adapter's side: what is
//! refused must not reach it, and what reaches it only reads.

mod common;

use std::sync::{Arc, Mutex};

use caruspex_link::guard::{Refusal, only_reads};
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
}
