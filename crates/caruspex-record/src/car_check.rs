//! "Check the whole car": what the raw log of such a check says about the
//! adapter and the control units, in lines a person can read, and the file
//! that is sent. The log itself is a recording ([`crate::RawLog`]), cleaned
//! by [`crate::share_recording_with`].
//!
//! What took hours to find out by hand when units were missing stands in
//! front: how the adapter names itself, how long it takes for an answer,
//! which addresses stayed silent and after what time the adapter gave up,
//! the key bytes of a K-line and what the units refused.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::recording::{RecordedDirection, Recording, answer_lines, normalize_command};
use crate::stn;

/// Settings whose answer says what the adapter is or what it found.
const TELLING: [&str; 10] = [
    "ATZ", "ATI", "AT@1", "STI", "STDI", "ATRV", "ATDP", "ATDPN", "ATKW", "STPRS",
];
/// Different answers kept to one of them, addresses and refusals listed.
const ANSWERS: usize = 6;
const ADDRESSES: usize = 80;
const REFUSALS: usize = 12;

#[derive(Default)]
struct Times(Vec<u32>);

impl Times {
    /// "3 / 16 / 40 ms": fastest, middle, slowest.
    fn text(&mut self) -> String {
        self.0.sort_unstable();
        match (self.0.first(), self.0.get(self.0.len() / 2), self.0.last()) {
            (Some(a), Some(b), Some(c)) => format!("{a} / {b} / {c} ms"),
            _ => String::from("none"),
        }
    }
}

#[derive(Default)]
struct Address {
    asked: u32,
    answered: Times,
    /// How long the adapter waited where nobody answered.
    silent: Times,
    /// "22 31" and how often.
    refused: BTreeMap<String, u32>,
}

#[derive(Default)]
struct Facts {
    /// The header in effect; empty where every unit is asked.
    header: String,
    protocol: String,
    told: BTreeMap<&'static str, Vec<String>>,
    settings: Times,
    addresses: BTreeMap<String, Address>,
    errors: BTreeMap<String, u32>,
}

/// One command, when it was sent, when the first and the last byte came.
#[derive(Default)]
struct Exchange {
    command: Vec<u8>,
    sent: f64,
    first: Option<f64>,
    last: f64,
    answer: Vec<u8>,
}

fn ms(from: f64, to: f64) -> u32 {
    ((to - from).max(0.0) * 1000.0).round() as u32
}

/// The refusal in a line of an answer to `service`: "7F 22 31", behind any
/// header.
fn refusal(line: &str, service: &str) -> Option<String> {
    let begins = format!("7F{service}");
    [0, 2, 3, 5, 6, 8, 10].iter().find_map(|&at| {
        let rest = line.get(at..)?.strip_prefix(begins.as_str())?;
        let code = rest.get(..2)?;
        // Behind it nothing but a checksum or the filling of the frame.
        (rest.len() <= 12).then(|| format!("{service} {code}"))
    })
}

impl Facts {
    fn take(&mut self, exchange: &Exchange) {
        let command = String::from_utf8_lossy(&exchange.command).into_owned();
        if command.is_empty() {
            return;
        }
        let lines: Vec<String> = answer_lines(&exchange.command, &exchange.answer)
            .iter()
            .map(|l| String::from_utf8_lossy(l).into_owned())
            .collect();
        let last = command.rsplit('|').next().unwrap_or_default();
        let parameters = stn::stpx(last);
        if parameters.is_none() && (command.starts_with("AT") || command.starts_with("ST")) {
            self.setting(&command, &lines, exchange);
            return;
        }
        let header = parameters
            .iter()
            .flatten()
            .find(|(name, _)| *name == 'H')
            .map_or(self.header.as_str(), |(_, value)| *value);
        let mut key = format!("{} {header}", self.protocol);
        if !self.addresses.contains_key(&key) && self.addresses.len() >= ADDRESSES {
            key = String::from(" others");
        }
        let address = self.addresses.entry(key).or_default();
        address.asked += 1;
        let sent = stn::sent(&command);
        let service = stn::messages(&sent)
            .last()
            .and_then(|m| m.get(..2))
            .unwrap_or_default();
        let mut answered = false;
        for line in &lines {
            let digits: String = line.split_whitespace().collect();
            let hex = digits
                .bytes()
                .all(|b| b.is_ascii_hexdigit() || matches!(b, b':'));
            if hex {
                answered = true;
                if let Some(refused) = refusal(&digits, service)
                    && (address.refused.len() < REFUSALS || address.refused.contains_key(&refused))
                {
                    *address.refused.entry(refused).or_default() += 1;
                }
            } else if line != "NO DATA" && self.errors.len() < REFUSALS {
                let text: String = line.chars().take(40).collect();
                *self.errors.entry(text).or_default() += 1;
            }
        }
        if answered {
            let first = exchange.first.unwrap_or(exchange.last);
            address.answered.0.push(ms(exchange.sent, first));
        } else {
            address.silent.0.push(ms(exchange.sent, exchange.last));
        }
    }

    fn setting(&mut self, command: &str, lines: &[String], exchange: &Exchange) {
        // A reset and the search of a protocol take their time.
        if let Some(first) = exchange.first
            && !matches!(command, "ATZ" | "ATWS")
        {
            self.settings.0.push(ms(exchange.sent, first));
        }
        for part in command.split('|') {
            if let Some(header) = part.strip_prefix("ATSH") {
                self.header = header.to_string();
            } else if part == "ATZ" || part == "ATD" {
                self.header.clear();
            }
            for start in ["ATSP", "ATTP", "STP"] {
                if let Some(number) = part.strip_prefix(start)
                    && !number.is_empty()
                    && number.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    self.protocol = format!("{start}{number}");
                }
            }
        }
        if let Some(name) = TELLING.iter().find(|name| **name == command) {
            let answer = lines.join(" | ");
            let known = self.told.entry(name).or_default();
            // The voltage is a little different every time.
            let most = if *name == "ATRV" { 1 } else { ANSWERS };
            if !answer.is_empty() && !known.contains(&answer) && known.len() < most {
                known.push(answer);
            }
        }
    }

    fn text(mut self) -> String {
        let mut out = String::from("Adapter\n");
        for (command, answers) in &self.told {
            let _ = writeln!(out, "  {command}: {}", answers.join("  /  "));
        }
        let _ = writeln!(
            out,
            "  Time for a setting (fastest / middle / slowest): {}",
            self.settings.text()
        );
        out.push_str("\nAddresses asked, with the setting of the protocol before\n");
        if self.addresses.is_empty() {
            out.push_str("  none\n");
        }
        for (name, address) in &mut self.addresses {
            let name = name.trim();
            let name = if name.is_empty() { "all units" } else { name };
            let _ = write!(out, "  {name}: asked {}", address.asked);
            if !address.answered.0.is_empty() {
                let n = address.answered.0.len();
                let _ = write!(out, ", answered {n} in {}", address.answered.text());
            }
            if !address.silent.0.is_empty() {
                let n = address.silent.0.len();
                let _ = write!(
                    out,
                    ", silent {n}, given up after {}",
                    address.silent.text()
                );
            }
            for (what, times) in &address.refused {
                let _ = write!(out, ", 7F {what} x{times}");
            }
            out.push('\n');
        }
        if !self.errors.is_empty() {
            out.push_str("\nOther answers of the adapter\n");
            for (text, times) in &self.errors {
                let _ = writeln!(out, "  {text}: {times}");
            }
        }
        out
    }
}

/// The lines about a raw log. It should be a cleaned one: what the adapter
/// calls itself is taken from it as it stands.
pub fn traffic_facts(recording: &Recording) -> String {
    let mut facts = Facts::default();
    let mut now = Exchange::default();
    for e in &recording.events {
        match e.direction {
            RecordedDirection::Tx => {
                let command = normalize_command(&e.data);
                // A bare return only wakes the adapter up.
                if command.is_empty() {
                    continue;
                }
                facts.take(&now);
                now = Exchange {
                    command,
                    sent: e.t,
                    last: e.t,
                    ..Exchange::default()
                };
            }
            RecordedDirection::Rx => {
                now.first = now.first.or(Some(e.t));
                now.last = e.t;
                now.answer.extend_from_slice(&e.data);
            }
            RecordedDirection::Note => {}
        }
    }
    facts.take(&now);
    facts.text()
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (n, entry) in (0u32..).zip(&mut table) {
        *entry = (0..8).fold(n, |c, _| (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg()));
    }
    !data.iter().fold(!0, |c, &b| {
        (c >> 8) ^ table[usize::from(c.to_le_bytes()[0] ^ b)]
    })
}

/// A ZIP file every system opens by itself. The files in it have no date,
/// which would tell the time of day. Names and sizes are ours, so they fit
/// into the old format.
pub fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    /// Deflate, needs version 2.0; the date is 1980-01-01.
    const KIND: [u8; 10] = [20, 0, 0, 0, 8, 0, 0, 0, 0x21, 0];
    let mut out = Vec::new();
    let mut list = Vec::new();
    let size = |n: usize| u32::try_from(n).unwrap_or(u32::MAX).to_le_bytes();
    for (name, data) in files {
        let packed = miniz_oxide::deflate::compress_to_vec(data, 6);
        let from = size(out.len());
        let mut head = KIND.to_vec();
        head.extend(crc32(data).to_le_bytes());
        head.extend(size(packed.len()));
        head.extend(size(data.len()));
        head.extend(&size(name.len())[..2]);
        head.extend([0, 0]);
        out.extend(b"PK\x03\x04");
        out.extend(&head);
        out.extend(name.as_bytes());
        out.extend(packed);
        list.extend(b"PK\x01\x02\x14\x00");
        list.extend(head);
        // No comment, first disk, no attributes.
        list.extend([0; 10]);
        list.extend(from);
        list.extend(name.as_bytes());
    }
    let from = size(out.len());
    let count = &size(files.len())[..2];
    let length = size(list.len());
    out.extend(list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(count);
    out.extend(count);
    out.extend(length);
    out.extend(from);
    out.extend([0, 0]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RecordedEvent;

    fn log(exchanges: &[(&str, &str, u32)]) -> Recording {
        let mut events = Vec::new();
        let mut t = 0.0;
        for (command, answer, wait) in exchanges {
            let mut push = |t: f64, direction, data: String| {
                events.push(RecordedEvent {
                    t,
                    direction,
                    data: data.into_bytes(),
                });
            };
            push(t, RecordedDirection::Tx, format!("{command}\r"));
            t += f64::from(*wait) / 1000.0;
            push(t, RecordedDirection::Rx, format!("{answer}\r\r>"));
        }
        Recording {
            events,
            ..Recording::default()
        }
    }

    #[test]
    fn the_facts_name_silent_units_times_and_refusals() {
        let text = traffic_facts(&log(&[
            ("ATI", "ELM327 v1.4b", 16),
            ("STDI", "OBDLink EX r1.0", 15),
            ("ATSP5", "OK", 17),
            ("ATKW", "1:EF 2:8F", 16),
            ("ATSH8217F1", "OK", 16),
            ("1A9B", "NO DATA", 212),
            ("1A9B", "NO DATA", 208),
            ("ATSH8210F1", "OK", 16),
            ("1800FF00", "83F1107F18783B", 48),
            ("STPX H:7E0, D:22F190", "7F2231", 9),
            ("0100", "BUS INIT: ...ERROR", 900),
        ]));
        for line in [
            "  ATI: ELM327 v1.4b",
            "  STDI: OBDLink EX r1.0",
            "  ATKW: 1:EF 2:8F",
            "(fastest / middle / slowest): 15 / 16 / 17 ms",
            "  ATSP5 8217F1: asked 2, silent 2, given up after 208 / 212 / 212 ms",
            "  ATSP5 8210F1: asked 2, answered 1 in 48 / 48 / 48 ms, silent 1, given up after 900 / 900 / 900 ms, 7F 18 78 x1",
            "  ATSP5 7E0: asked 1, answered 1 in 9 / 9 / 9 ms, 7F 22 31 x1",
            "  BUS INIT: ...ERROR: 1",
        ] {
            assert!(text.contains(line), "{line}\n{text}");
        }
        assert!(traffic_facts(&Recording::default()).contains("none"));
    }

    #[test]
    fn a_zip_file_has_the_form_of_one() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let text = "0100 ".repeat(400);
        let file = zip(&[("a.txt", b"hello"), ("b/raw.jsonl", text.as_bytes())]);
        let u16_at = |at: usize| usize::from(u16::from_le_bytes([file[at], file[at + 1]]));
        let u32_at = |at: usize| u16_at(at) | u16_at(at + 2) << 16;
        // From the end, as a program reads it.
        let end = file.len() - 22;
        assert_eq!(&file[end..end + 4], b"PK\x05\x06");
        assert_eq!(u16_at(end + 10), 2);
        let mut entry = u32_at(end + 16);
        assert_eq!(entry + u32_at(end + 12), end);
        for (name, content) in [("a.txt", "hello"), ("b/raw.jsonl", &text)] {
            assert_eq!(&file[entry..entry + 4], b"PK\x01\x02");
            assert_eq!(&file[entry + 46..entry + 46 + name.len()], name.as_bytes());
            let (packed, at) = (u32_at(entry + 20), u32_at(entry + 42));
            assert_eq!(&file[at..at + 4], b"PK\x03\x04");
            let data = at + 30 + name.len();
            let raw = miniz_oxide::inflate::decompress_to_vec(&file[data..data + packed]);
            assert_eq!(raw.unwrap(), content.as_bytes());
            assert_eq!(u32_at(entry + 24), content.len());
            entry += 46 + name.len();
        }
    }
}
