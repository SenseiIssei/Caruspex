//! Caruspex Web: the ELM327 session that runs in the browser.
//!
//! The browser owns the port (Web Serial or Web Bluetooth) and the clock;
//! this crate owns everything in between. It is sans-IO: [`Session::next_command`]
//! says which command to send and how long to wait at most, the page sends
//! it, reads until the adapter's `>` prompt and hands the reply to
//! [`Session::feed`]. When `next_command` returns `None` the operation is done and
//! [`Session::result_json`] has the outcome.
//!
//! Three operations: connect (reset, echo off, headers on, automatic
//! protocol search with 0100, protocol, battery voltage), read the fault
//! memory (stored 03, pending 07, permanent 0A, warning lamp from 0101) and
//! clear it (04, then read back). Nothing else is ever sent: the command
//! list is fixed in this file, so the page cannot be talked into anything
//! that writes to the car beyond clearing the fault memory after the
//! person confirmed it.
//!
//! The reply parser understands what an ELM327 prints with headers on: CAN
//! with 11 and 29 bit identifiers (ISO-TP single, first and consecutive
//! frames), ISO 9141-2 and ISO 14230 (KWP) and SAE J1850, with or without
//! spaces. It follows `caruspex-link` and `caruspex-protocols`; a test runs
//! both against the demo car of `caruspex-demo` and compares the codes.
//!
//! No dependencies and no formatting machinery, so the wasm file stays a
//! few dozen kilobytes. The C ABI for the page is in [`abi`]; [`demo`] is
//! the demo car behind the page's "Try the demo car" button.

#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]

#[cfg(target_arch = "wasm32")]
pub mod abi;
pub mod demo;

use std::collections::VecDeque;

/// What the page asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Connect,
    ReadFaults,
    Clear,
}

/// Why an operation stopped early.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// No ELM327 answered the reset: wrong port, wrong baud rate, unplugged.
    NoAdapter,
    /// The adapter answers, the car does not (ignition off, no OBD).
    NoCar,
    /// The adapter or the bus reported an error while reading.
    Bus,
}

impl Failure {
    fn key(self) -> &'static str {
        match self {
            Failure::NoAdapter => "no_adapter",
            Failure::NoCar => "no_car",
            Failure::Bus => "bus",
        }
    }
}

/// Which list a code came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Stored = 0,
    Pending = 1,
    Permanent = 2,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub code: String,
    pub kind: Kind,
    /// Sender as printed by the adapter: "7E8", "18DAF110", "10".
    pub ecu: String,
}

/// Warning lamp and number of stored codes of one control unit (0101).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EcuStatus {
    pub ecu: String,
    pub mil: bool,
    pub count: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Reset,
    Setting(&'static str),
    Search,
    Protocol,
    Voltage,
    Codes(Kind),
    Status,
    Clear,
}

impl Step {
    fn command(self) -> &'static str {
        match self {
            Step::Reset => "ATZ",
            Step::Setting(cmd) => cmd,
            Step::Search => "0100",
            Step::Protocol => "ATDPN",
            Step::Voltage => "ATRV",
            Step::Codes(Kind::Stored) => "03",
            Step::Codes(Kind::Pending) => "07",
            Step::Codes(Kind::Permanent) => "0A",
            Step::Status => "0101",
            Step::Clear => "04",
        }
    }

    /// The longest the page waits for the prompt. The adapter has its own,
    /// shorter timeout (ATST, about 200 ms) and normally ends much earlier;
    /// this only catches a silent port.
    fn timeout_ms(self) -> u32 {
        match self {
            Step::Reset => 2500,
            // The first request starts the protocol search, which tries
            // every protocol in turn and takes several seconds on K-line.
            Step::Search => 15000,
            Step::Clear => 8000,
            _ => 3000,
        }
    }
}

/// Settings after the reset: echo, line feeds and spaces off, headers on
/// (to know which control unit sent what), automatic protocol.
const SETTINGS: [&str; 5] = ["ATE0", "ATL0", "ATS1", "ATH1", "ATSP0"];

#[derive(Default)]
pub struct Session {
    queue: VecDeque<Step>,
    pending: Option<Step>,
    /// Kept between operations.
    version: String,
    protocol: char,
    voltage: String,
    /// Results of the current operation.
    faults: Vec<Fault>,
    ecus: Vec<EcuStatus>,
    failure: Option<Failure>,
    /// For Clear: did the car acknowledge with 44?
    clear_ack: Option<bool>,
    /// A control unit said something in the current operation.
    answered: bool,
    /// A control unit sent its list of stored codes, with or without codes.
    stored_heard: bool,
    /// A control unit refused to send it (7F 03).
    stored_refused: bool,
    op: Option<Op>,
}

impl Session {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts an operation; whatever was going on is dropped.
    pub fn begin(&mut self, op: Op) {
        self.queue.clear();
        self.pending = None;
        self.faults.clear();
        self.ecus.clear();
        self.failure = None;
        self.clear_ack = None;
        self.answered = false;
        self.stored_heard = false;
        self.stored_refused = false;
        self.op = Some(op);
        let read = [
            Step::Codes(Kind::Stored),
            Step::Codes(Kind::Pending),
            Step::Codes(Kind::Permanent),
            Step::Status,
        ];
        match op {
            Op::Connect => {
                self.version.clear();
                self.protocol = '\0';
                self.voltage.clear();
                self.queue.push_back(Step::Reset);
                self.queue.extend(SETTINGS.map(Step::Setting));
                self.queue
                    .extend([Step::Search, Step::Protocol, Step::Voltage]);
            }
            Op::ReadFaults => self.queue.extend(read),
            Op::Clear => {
                self.queue.push_back(Step::Clear);
                self.queue.extend(read);
            }
        }
    }

    /// The next command (without the carriage return) and the longest wait
    /// for its prompt in milliseconds. `None`: the operation is over.
    pub fn next_command(&mut self) -> Option<(&'static str, u32)> {
        if self.failure.is_some() {
            self.queue.clear();
        }
        let step = self.queue.pop_front()?;
        self.pending = Some(step);
        Some((step.command(), step.timeout_ms()))
    }

    /// The adapter's reply to the last command, everything up to the prompt.
    /// An empty reply means the page gave up waiting.
    pub fn feed(&mut self, reply: &str) {
        let Some(step) = self.pending.take() else {
            return;
        };
        let lines = reply_lines(reply, step.command());
        // Not even a prompt: the adapter is gone. Without this its silence
        // would pass for an empty fault memory.
        if reply.is_empty() && matches!(step, Step::Codes(_) | Step::Status | Step::Clear) {
            self.failure = Some(Failure::NoAdapter);
            return;
        }
        match step {
            Step::Reset => {
                // Echo is still on here, and some clones send noise first.
                match lines
                    .iter()
                    .find(|l| l.contains("ELM") || l.contains("STN"))
                {
                    Some(line) => self.version = line.trim().to_string(),
                    None => self.failure = Some(Failure::NoAdapter),
                }
            }
            Step::Setting(_) => {}
            Step::Search => {
                let (messages, _) = parse(&lines, ProtocolHint::Unknown);
                if !messages.iter().any(|m| m.data.first() == Some(&0x41)) {
                    self.failure = Some(if lines.is_empty() {
                        Failure::NoAdapter
                    } else {
                        Failure::NoCar
                    });
                }
            }
            Step::Protocol => {
                // "A6" while searching automatically, "6" when fixed.
                if let Some(line) = lines.first() {
                    let id = line.trim_start_matches('A');
                    self.protocol = id.chars().next().unwrap_or('\0');
                }
            }
            Step::Voltage => {
                if let Some(line) = lines.first()
                    && line.ends_with('V')
                    && line.len() <= 6
                {
                    self.voltage = line.clone();
                }
            }
            Step::Codes(kind) => {
                if lines.iter().any(|l| is_bus_error(l)) {
                    self.failure = Some(Failure::Bus);
                    return;
                }
                let (messages, whole) = parse(&lines, self.hint());
                if !whole {
                    // Codes are missing: no list is better than a short one.
                    self.failure = Some(Failure::Bus);
                    return;
                }
                self.answered |= !messages.is_empty();
                if kind == Kind::Stored {
                    self.stored_heard = messages.iter().any(|m| m.data.first() == Some(&0x43));
                    self.stored_refused = messages.iter().any(|m| refuses(m, 0x03));
                }
                for m in messages {
                    let Some((&sid, data)) = m.data.split_first() else {
                        continue;
                    };
                    if sid != step.command_sid() {
                        continue;
                    }
                    // On CAN the number of codes comes first, on the K-line
                    // and J1850 it does not: an odd length means a count.
                    let mut i = data.len() % 2;
                    while i + 1 < data.len() {
                        let code = decode_dtc(data[i], data[i + 1]);
                        i += 2;
                        if code.is_empty() {
                            continue;
                        }
                        let known = self
                            .faults
                            .iter()
                            .any(|f| f.code == code && f.ecu == m.source);
                        if !known {
                            self.faults.push(Fault {
                                code,
                                kind,
                                ecu: m.source.clone(),
                            });
                        }
                    }
                }
            }
            Step::Status => {
                let (messages, _) = parse(&lines, self.hint());
                self.answered |= !messages.is_empty();
                if !self.answered {
                    // The last question, and none was answered: ignition off.
                    self.failure = Some(Failure::NoCar);
                    return;
                }
                for m in messages {
                    if m.data.len() >= 3 && m.data[0] == 0x41 && m.data[1] == 0x01 {
                        let a = m.data[2];
                        if !self.ecus.iter().any(|e| e.ecu == m.source) {
                            self.ecus.push(EcuStatus {
                                ecu: m.source.clone(),
                                mil: a & 0x80 != 0,
                                count: a & 0x7F,
                            });
                        }
                    }
                }
                // On CAN a control unit without codes says so; only on the
                // K-line and J1850 it may stay silent, and a refusal is no
                // silence. The number of stored codes tells as well.
                let can = matches!(self.hint(), ProtocolHint::Can11 | ProtocolHint::Can29);
                let none_stored = !self.ecus.is_empty() && self.ecus.iter().all(|e| e.count == 0);
                if !self.stored_heard && (self.stored_refused || can && !none_stored) {
                    self.failure = Some(Failure::Bus);
                }
            }
            Step::Clear => {
                let (messages, _) = parse(&lines, self.hint());
                self.answered |= !messages.is_empty();
                // One that refuses keeps its codes: then the list read
                // afterwards decides.
                self.clear_ack = Some(
                    messages.iter().any(|m| m.data.first() == Some(&0x44))
                        && !messages.iter().any(|m| refuses(m, 0x04)),
                );
            }
        }
    }

    fn hint(&self) -> ProtocolHint {
        ProtocolHint::from_id(self.protocol)
    }

    pub fn faults(&self) -> &[Fault] {
        &self.faults
    }

    pub fn ecus(&self) -> &[EcuStatus] {
        &self.ecus
    }

    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn protocol(&self) -> char {
        self.protocol
    }

    /// Cleared means: the car acknowledged, or nothing stored or pending is
    /// left. Permanent codes (0A) stay on purpose until the car has checked
    /// the system again, so they do not count.
    pub fn cleared(&self) -> Option<bool> {
        let ack = self.clear_ack?;
        if !ack && self.failure.is_some() {
            return Some(false); // nothing is known about what is left
        }
        Some(ack || !self.faults.iter().any(|f| f.kind != Kind::Permanent))
    }

    /// The outcome for the page, as JSON.
    pub fn result_json(&self) -> String {
        let mut j = Json::default();
        j.raw("{\"op\":");
        j.str(match self.op {
            Some(Op::Connect) => "connect",
            Some(Op::ReadFaults) => "read",
            Some(Op::Clear) => "clear",
            None => "",
        });
        j.raw(",\"error\":");
        j.str(self.failure.map_or("", Failure::key));
        j.raw(",\"version\":");
        j.str(&self.version);
        j.raw(",\"protocol\":");
        let mut id = [0u8; 4];
        j.str(if self.protocol == '\0' {
            ""
        } else {
            self.protocol.encode_utf8(&mut id)
        });
        j.raw(",\"protocolName\":");
        j.str(protocol_name(self.protocol));
        j.raw(",\"voltage\":");
        j.str(&self.voltage);
        j.raw(",\"faults\":[");
        for (i, f) in self.faults.iter().enumerate() {
            if i > 0 {
                j.raw(",");
            }
            j.raw("{\"code\":");
            j.str(&f.code);
            j.raw(",\"kind\":");
            j.num(f.kind as u32);
            j.raw(",\"ecu\":");
            j.str(&f.ecu);
            j.raw(",\"unit\":");
            j.num(unit_of(&f.ecu));
            j.raw("}");
        }
        j.raw("],\"ecus\":[");
        for (i, e) in self.ecus.iter().enumerate() {
            if i > 0 {
                j.raw(",");
            }
            j.raw("{\"ecu\":");
            j.str(&e.ecu);
            j.raw(",\"unit\":");
            j.num(unit_of(&e.ecu));
            j.raw(if e.mil {
                ",\"mil\":true"
            } else {
                ",\"mil\":false"
            });
            j.raw(",\"count\":");
            j.num(u32::from(e.count));
            j.raw("}");
        }
        j.raw("],\"cleared\":");
        j.raw(match self.cleared() {
            None => "null",
            Some(true) => "true",
            Some(false) => "false",
        });
        j.raw("}");
        j.0
    }
}

impl Step {
    fn command_sid(self) -> u8 {
        match self {
            Step::Codes(Kind::Stored) => 0x43,
            Step::Codes(Kind::Pending) => 0x47,
            Step::Codes(Kind::Permanent) => 0x4A,
            _ => 0,
        }
    }
}

/// 1 engine, 2 gearbox, 0 any other control unit. The OBD addresses are
/// fixed by ISO 15765-4 (7E8, 7E9; 18DAF110, 18DAF118 on 29 bit) and on the
/// K-line and J1850 the engine usually sends as 10, the gearbox as 18.
pub fn unit_of(ecu: &str) -> u32 {
    let tail = if ecu.len() == 8 { &ecu[6..] } else { ecu };
    match tail {
        "7E8" | "10" => 1,
        "7E9" | "18" => 2,
        _ => 0,
    }
}

/// Name of an ELM327 protocol number, as `caruspex_link::protocol_name`
/// in English (the page shows these as they are, they are standard names).
pub fn protocol_name(id: char) -> &'static str {
    match id {
        '1' => "SAE J1850 PWM",
        '2' => "SAE J1850 VPW",
        '3' => "ISO 9141-2",
        '4' => "ISO 14230-4 KWP (5 baud init)",
        '5' => "ISO 14230-4 KWP (fast init)",
        '6' => "ISO 15765-4 CAN (11 bit, 500 kbaud)",
        '7' => "ISO 15765-4 CAN (29 bit, 500 kbaud)",
        '8' => "ISO 15765-4 CAN (11 bit, 250 kbaud)",
        '9' => "ISO 15765-4 CAN (29 bit, 250 kbaud)",
        _ => "",
    }
}

/// Raw bytes to a code like "P0301", as `caruspex_data::dtc::decode_dtc`.
/// Empty for 00 00 (no fault).
pub fn decode_dtc(a: u8, b: u8) -> String {
    if a == 0 && b == 0 {
        return String::new();
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let letter = b"PCBU"[usize::from(a >> 6)];
    let out = [
        letter,
        HEX[usize::from((a >> 4) & 0x03)],
        HEX[usize::from(a & 0x0F)],
        HEX[usize::from(b >> 4)],
        HEX[usize::from(b & 0x0F)],
    ];
    out.iter().map(|&c| char::from(c)).collect()
}

// --- Reply parsing ----------------------------------------------------------------------

/// What the protocol number says about the header format. Before the
/// search is over the format is guessed from each line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProtocolHint {
    Unknown,
    Can11,
    Can29,
    /// K-line and J1850: three header bytes and a checksum at the end.
    Bytes3,
}

impl ProtocolHint {
    fn from_id(id: char) -> Self {
        match id {
            '6' | '8' => ProtocolHint::Can11,
            '7' | '9' => ProtocolHint::Can29,
            '1'..='5' => ProtocolHint::Bytes3,
            _ => ProtocolHint::Unknown,
        }
    }
}

/// One complete message: who sent it and the bytes, service byte first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub source: String,
    pub data: Vec<u8>,
}

/// Whether a control unit said no to this service. "Not yet" (78) is no no.
fn refuses(m: &Message, service: u8) -> bool {
    matches!(m.data[..], [0x7F, s, code, ..] if s == service && code != 0x78)
}

/// Lines of a reply without echo, prompt, empty lines and the adapter's
/// progress notes ("SEARCHING...", "BUS INIT: ...OK").
fn reply_lines(reply: &str, command: &str) -> Vec<String> {
    reply
        .split(['\r', '\n'])
        .map(|l| l.trim_matches(|c: char| c == '>' || c.is_whitespace() || c == '\0'))
        .filter(|l| !l.is_empty())
        .filter(|l| !l.eq_ignore_ascii_case(command))
        .filter(|l| !l.starts_with("SEARCHING") && !l.ends_with("...OK") && *l != "OK")
        .map(str::to_string)
        .collect()
}

fn is_bus_error(line: &str) -> bool {
    [
        "CAN ERROR",
        "BUS ERROR",
        "BUS INIT",
        "DATA ERROR",
        "FB ERROR",
        "LV RESET",
        "UNABLE TO CONNECT",
    ]
    .iter()
    .any(|e| line.contains(e))
}

fn hex_value(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'A'..=b'F' => Some(c - b'A' + 10),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

/// The hex digits of a line, spaces removed. `None` if anything else is in
/// it (NO DATA, STOPPED, ?, a version string), or the count is odd for a
/// line that must be whole bytes.
fn hex_digits(line: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(line.len());
    for &c in line.as_bytes() {
        if c == b' ' {
            continue;
        }
        out.push(hex_value(c)?);
    }
    (!out.is_empty()).then_some(out)
}

fn bytes_of(digits: &[u8]) -> Vec<u8> {
    digits
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[hi, lo]| (hi << 4) | lo)
        .collect()
}

fn source_text(digits: &[u8]) -> String {
    digits
        .iter()
        .map(|&d| char::from(b"0123456789ABCDEF"[usize::from(d)]))
        .collect()
}

/// An answer of the car that arrived damaged: it begins with two bytes, but
/// something else is in it (noise, or the mark "<DATA ERROR" of an ELM327).
fn is_damaged(line: &str) -> bool {
    let mut rest = line.bytes().filter(|&c| c != b' ').map(hex_value);
    rest.by_ref().take(4).flatten().count() == 4 && rest.any(|digit| digit.is_none())
}

/// Splits the lines into messages, putting multi-frame CAN answers back
/// together per sender. False if a line arrived damaged or frames of such an
/// answer are missing; the answer is left out then.
fn parse(lines: &[String], hint: ProtocolHint) -> (Vec<Message>, bool) {
    // (source, expected length, bytes, number of the next frame) of CAN
    // messages being assembled
    let mut can: Vec<(String, usize, Vec<u8>, u8)> = Vec::new();
    let mut whole = true;
    let mut out: Vec<Message> = Vec::new();
    for line in lines {
        let Some(digits) = hex_digits(line) else {
            whole &= !is_damaged(line);
            continue;
        };
        // An 11 bit identifier is three digits and leaves an odd count; a
        // 29 bit one is eight digits; three header bytes are six digits.
        let header_digits = match hint {
            ProtocolHint::Can11 => 3,
            ProtocolHint::Can29 => 8,
            ProtocolHint::Bytes3 => 6,
            ProtocolHint::Unknown => {
                if digits.len() % 2 == 1 {
                    3
                } else if digits.len() >= 10 && digits[0] == 1 && digits[1] == 8 {
                    8
                } else {
                    6
                }
            }
        };
        if digits.len() <= header_digits || (digits.len() - header_digits) % 2 != 0 {
            continue;
        }
        let source_digits = &digits[..header_digits];
        let bytes = bytes_of(&digits[header_digits..]);
        if header_digits == 6 {
            // K-line and J1850: the sender is the third header byte, the
            // last byte is the checksum.
            if bytes.len() < 2 {
                continue;
            }
            out.push(Message {
                source: source_text(&source_digits[4..6]),
                data: bytes[..bytes.len() - 1].to_vec(),
            });
            continue;
        }
        let source = source_text(source_digits);
        let Some(&pci) = bytes.first() else {
            continue;
        };
        match pci >> 4 {
            0 => {
                let len = usize::from(pci & 0x0F).min(bytes.len() - 1);
                out.push(Message {
                    source,
                    data: bytes[1..=len].to_vec(),
                });
            }
            1 if bytes.len() >= 2 => {
                let len = (usize::from(pci & 0x0F) << 8) | usize::from(bytes[1]);
                can.retain(|(s, ..)| *s != source);
                can.push((source, len, bytes[2..].to_vec(), 1));
            }
            2 => {
                if let Some(i) = can.iter().position(|(s, ..)| *s == source) {
                    // The frames carry a running number of four bits.
                    let (number, next) = (pci & 0x0F, can[i].3);
                    if number == next.wrapping_sub(1) & 0x0F {
                        continue; // the last one once more
                    }
                    if number != next {
                        // One got lost: the rest would stand in the wrong place.
                        can.remove(i);
                        whole = false;
                        continue;
                    }
                    can[i].3 = (next + 1) & 0x0F;
                    can[i].2.extend_from_slice(&bytes[1..]);
                    if can[i].2.len() >= can[i].1 {
                        let (source, len, mut data, _) = can.remove(i);
                        data.truncate(len);
                        out.push(Message { source, data });
                    }
                } else if !out.iter().any(|m| m.source == source) {
                    // The first frame got lost. After a whole message it is
                    // only the last frame once more.
                    whole = false;
                }
            }
            _ => {}
        }
    }
    (out, whole && can.is_empty())
}

// --- JSON without a library -------------------------------------------------------------

#[derive(Default)]
struct Json(String);

impl Json {
    fn raw(&mut self, s: &str) {
        self.0.push_str(s);
    }

    fn num(&mut self, mut n: u32) {
        let mut digits = [0u8; 10];
        let mut i = digits.len();
        loop {
            i -= 1;
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        for &d in &digits[i..] {
            self.0.push(char::from(d));
        }
    }

    fn str(&mut self, s: &str) {
        self.0.push('"');
        for c in s.chars() {
            match c {
                '"' => self.0.push_str("\\\""),
                '\\' => self.0.push_str("\\\\"),
                c if (c as u32) < 0x20 => self.0.push(' '),
                c => self.0.push(c),
            }
        }
        self.0.push('"');
    }
}

#[cfg(test)]
mod tests;
