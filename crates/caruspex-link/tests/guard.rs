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
    pending: Vec<u8>,
}

impl Transport for Listener {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = normalize(data);
        self.pending = match command.as_str() {
            "ATZ" => answer(&["ELM327 v1.5"]),
            c if c.starts_with("AT") => answer(&["OK"]),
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
    let transport = Listener::default();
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
    assert_eq!(*sent.lock().unwrap(), ["ATCAF1", "0100"]);
    sent.lock().unwrap().clear();
    elm.send_by_hand("atrv", 100).expect("allowed");
    assert_eq!(*sent.lock().unwrap(), ["ATRV"]);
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
            prop_assert_eq!(allowed, !lines.is_empty());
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
