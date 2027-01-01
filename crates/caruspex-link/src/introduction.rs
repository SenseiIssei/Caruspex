//! The first words with a Bluetooth device whose name does not say that it is
//! an OBD adapter. The user said it is one, but lamps, printers and toys use
//! the same serial modules. So it is only asked who it is, and unless it
//! answers like an ELM327 or an STN chip, nothing else is sent to it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::ble_profile::obd_adapter_name_score;
use crate::transport::Transport;

/// Whether a device is taken for an OBD adapter by its name alone.
pub fn known_by_name(name: &str) -> bool {
    obd_adapter_name_score(name) >= 3
}

/// What became of the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Introduction {
    /// What the adapter calls itself: "ELM327 v1.5".
    Adapter(String),
    /// It said something no ELM327 says.
    Stranger(String),
    /// Nothing came, or only "?".
    Silent,
}

/// An answer longer than this is no name. Also the limit for a device that
/// sends without being asked.
const MOST: usize = 256;

/// Asks a device who it is: ATI, which changes nothing, and only when there
/// is no answer to it the reset ATZ, which an adapter that is still busy
/// with something else needs. `log` gets both directions.
pub fn ask_who(t: &mut dyn Transport, interrupt: &AtomicBool, log: &dyn Fn(&str)) -> Introduction {
    // Some adapters say their name as soon as somebody connects.
    let greeting = listen(t, 300, interrupt);
    if let Some(name) = adapter_in(&greeting) {
        return Introduction::Adapter(name);
    }
    for (command, patience) in [("ATI", 2000), ("ATZ", 5000)] {
        if interrupt.load(Ordering::SeqCst) || t.lost() {
            break;
        }
        t.flush_input();
        log(&format!("   ELM -> {command}"));
        if !t.write(format!("{command}\r").as_bytes()) {
            break;
        }
        let answer = listen(t, patience, interrupt);
        let said = without_echo(&answer, command);
        log(&format!("   ELM <- {}", said.escape_debug()));
        if let Some(name) = adapter_in(&answer) {
            return Introduction::Adapter(name);
        }
        if !said.is_empty() {
            return Introduction::Stranger(said);
        }
    }
    Introduction::Silent
}

/// Whether an adapter answers at the baud rate the port was opened with, in
/// 1.4 seconds at most. For a search through several rates: the whole
/// connecting waits six seconds for the reset alone.
pub fn adapter_at_this_rate(t: &mut dyn Transport) -> bool {
    let go_on = AtomicBool::new(false);
    t.flush_input();
    // Ends what the bytes of the rate before may have started.
    if !t.write(b"\r") {
        return false;
    }
    listen(t, 150, &go_on);
    t.flush_input();
    t.write(b"ATI\r") && adapter_in(&listen(t, 1200, &go_on)).is_some()
}

/// What comes in until the prompt, the end of the time or the limit.
fn listen(t: &mut dyn Transport, patience: u64, interrupt: &AtomicBool) -> String {
    let end = Instant::now() + Duration::from_millis(patience);
    let mut got: Vec<u8> = Vec::new();
    while got.len() < MOST && !got.contains(&b'>') && !interrupt.load(Ordering::SeqCst) {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() || t.lost() {
            break;
        }
        let wait = u64::try_from(left.as_millis()).unwrap_or(50).clamp(1, 50);
        got.extend(t.read(wait));
    }
    got.truncate(MOST);
    String::from_utf8_lossy(&got).into_owned()
}

/// The line in which an ELM327, a clone of it or an STN chip says its name.
fn adapter_in(answer: &str) -> Option<String> {
    answer
        .split(['\r', '\n', '>'])
        .map(|line| line.trim_matches(|c: char| c.is_whitespace() || c.is_control()))
        .find(|line| {
            let up = line.to_ascii_uppercase();
            let stn = up
                .find("STN")
                .is_some_and(|at| up[at + 3..].starts_with(|c: char| c.is_ascii_digit()));
            up.contains("ELM3") || up.contains("OBD") || stn
        })
        .map(str::to_string)
}

/// The answer without the echo of the command, the prompt and what a busy
/// adapter says instead of an answer.
fn without_echo(answer: &str, command: &str) -> String {
    answer
        .split(['\r', '\n', '>', '\0'])
        .map(str::trim)
        .filter(|line| !["", "?", "STOPPED", command].contains(line))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Answers each command with the next text and keeps what was sent.
    #[derive(Default)]
    struct Device {
        waiting: Vec<u8>,
        answers: Vec<&'static str>,
        sent: Vec<String>,
    }

    impl Device {
        fn that_says(answers: &[&'static str]) -> Self {
            Self {
                answers: answers.iter().rev().copied().collect(),
                ..Self::default()
            }
        }
    }

    impl Transport for Device {
        fn write(&mut self, data: &[u8]) -> bool {
            self.sent.push(String::from_utf8_lossy(data).into_owned());
            self.waiting = self.answers.pop().unwrap_or("").into();
            true
        }
        fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
            if self.waiting.is_empty() {
                std::thread::sleep(Duration::from_millis(timeout_ms));
            }
            std::mem::take(&mut self.waiting)
        }
        fn flush_input(&mut self) {
            self.waiting.clear();
        }
        fn name(&self) -> String {
            String::new()
        }
    }

    fn ask(device: &mut Device) -> Introduction {
        ask_who(device, &AtomicBool::new(false), &|_| {})
    }

    #[test]
    fn an_adapter_with_an_unknown_name_says_what_it_is() {
        for (said, name) in [
            ("ATI\r\rELM327 v1.5\r\r>", "ELM327 v1.5"),
            ("OBDII  v1.5\r\r>", "OBDII  v1.5"),
            ("STN2255 v5.10.3\r>", "STN2255 v5.10.3"),
        ] {
            let mut device = Device::that_says(&[said]);
            assert_eq!(ask(&mut device), Introduction::Adapter(name.into()));
            assert_eq!(device.sent, ["ATI\r"]);
        }
    }

    #[test]
    fn a_greeting_is_enough() {
        let mut device = Device {
            waiting: b"\r\rELM327 v2.1\r\r>".to_vec(),
            ..Device::default()
        };
        assert_eq!(
            ask(&mut device),
            Introduction::Adapter("ELM327 v2.1".into())
        );
        assert!(device.sent.is_empty());
    }

    #[test]
    fn a_busy_adapter_gets_the_reset() {
        let mut device = Device::that_says(&["STOPPED\r\r>", "\r\rELM327 v1.4b\r\r>"]);
        assert_eq!(
            ask(&mut device),
            Introduction::Adapter("ELM327 v1.4b".into())
        );
        assert_eq!(device.sent, ["ATI\r", "ATZ\r"]);
    }

    #[test]
    fn a_stranger_gets_no_second_question() {
        for said in ["ERROR: paper empty\r\n>", "STNAME>", "OK\r\n>"] {
            let mut device = Device::that_says(&[said]);
            assert!(matches!(ask(&mut device), Introduction::Stranger(_)));
            assert_eq!(device.sent, ["ATI\r"]);
        }
    }

    #[test]
    fn a_silent_device_gets_two_questions_and_nothing_else() {
        let log = Mutex::new(Vec::new());
        let mut device = Device::default();
        let answer = ask_who(&mut device, &AtomicBool::new(false), &|line| {
            log.lock().unwrap().push(line.to_string());
        });
        assert_eq!(answer, Introduction::Silent);
        assert_eq!(device.sent, ["ATI\r", "ATZ\r"]);
        assert_eq!(log.into_inner().unwrap()[0], "   ELM -> ATI");
    }

    #[test]
    fn a_rate_counts_only_with_a_readable_name() {
        for (said, there) in [
            ("ATI\rELM327 v1.5\r\r>", true),
            ("STN1170 v5.6.19\r\r>", true),
            ("\u{fffd}x\u{1}\u{fffd}", false),
            ("ATI\r", false),
            ("", false),
        ] {
            let mut device = Device::that_says(&["?\r\r>", said]);
            assert_eq!(adapter_at_this_rate(&mut device), there, "{said:?}");
            assert_eq!(device.sent, ["\r", "ATI\r"]);
        }
    }

    #[test]
    fn nothing_is_asked_after_cancel() {
        let mut device = Device::default();
        let answer = ask_who(&mut device, &AtomicBool::new(true), &|_| {});
        assert_eq!(answer, Introduction::Silent);
        assert!(device.sent.is_empty());
    }
}
