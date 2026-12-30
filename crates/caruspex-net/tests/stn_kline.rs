//! The K-line of older VW, Audi, Seat and Skoda through a simulated OBDLink:
//! the wake-up by the adapter, KWP1281 byte by byte and KWP2000 message by
//! message. The simulated units do what those of an Audi A4 B7 (2007) did:
//! one is slow with its first block, one listens at another address than it
//! is woken at, one asks for more time and answers later without being asked.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use caruspex_link::timing::sleep_ms;
use caruspex_link::{ByteStream, Transport};
use caruspex_net::StnKLine;
use caruspex_net::elm_can::lend_port;
use caruspex_protocols::kwp2000::KLineProtocol;
use caruspex_protocols::{Ecu, VagDiagnosis, VagKLine};

/// A KWP1281 unit, byte by byte. The adapter has read its first byte away
/// already, unless the unit is `slow`.
struct Blocks {
    counter: u8,
    sending: Vec<u8>,
    sent: usize,
    receiving: Vec<u8>,
    texts: VecDeque<&'static str>,
}

impl Blocks {
    fn new(texts: &[&'static str], slow: bool) -> Self {
        let mut unit = Self {
            counter: 0,
            sending: Vec::new(),
            sent: 0,
            receiving: Vec::new(),
            texts: texts.iter().copied().collect(),
        };
        unit.next_text();
        unit.sent = usize::from(!slow);
        unit
    }

    fn start(&mut self, title: u8, data: &[u8]) {
        self.counter = self.counter.wrapping_add(1);
        self.sending = vec![data.len() as u8 + 3, self.counter, title];
        self.sending.extend(data);
        self.sending.push(0x03);
        self.sent = 0;
    }

    fn next_text(&mut self) {
        match self.texts.pop_front() {
            Some(text) => self.start(0xF6, text.as_bytes()),
            None => self.start(0x09, &[]),
        }
    }

    /// The byte that comes back for `byte`.
    fn exchange(&mut self, byte: u8) -> Option<u8> {
        if self.sent < self.sending.len() {
            // The last byte of a block is not acknowledged.
            let next = self.sending[self.sent];
            self.sent += 1;
            return Some(next);
        }
        self.receiving.push(byte);
        let block = &self.receiving;
        if block.len() <= usize::from(block[0]) {
            return Some(!byte);
        }
        let title = block[2];
        self.counter = block[1];
        self.receiving.clear();
        match title {
            0x07 => self.start(0xFC, &[0x03, 0xBB, 0xA3]),
            0x06 => return None,
            _ => self.next_text(),
        }
        self.sent = 1;
        Some(self.sending[0])
    }
}

/// A KWP2000 unit that listens at `at`.
struct Messages {
    at: u8,
    later: VecDeque<Vec<u8>>,
}

impl Messages {
    fn message(&self, data: &[u8]) -> Vec<u8> {
        let mut out = vec![0x80 | data.len() as u8, 0xF1, self.at];
        out.extend(data);
        let sum = out.iter().fold(0u8, |sum, b| sum.wrapping_add(*b));
        out.push(sum);
        out
    }

    fn answer(&mut self, request: &[u8]) -> Vec<u8> {
        if request.get(1) != Some(&self.at) {
            return Vec::new();
        }
        match request[3] {
            0x10 => self.message(&[0x50, 0x89]),
            0x1A => {
                let mut data = vec![0x5A, 0x9B];
                data.extend(b"8E0920932K  0200");
                let later = self.message(&data);
                self.later.push_back(later);
                self.message(&[0x7F, 0x1A, 0x78])
            }
            0x18 => self.message(&[0x58, 0x01, 0x02, 0x9C, 0xA0]),
            0x82 => self.message(&[0xC2]),
            other => self.message(&[0x7F, other, 0x11]),
        }
    }
}

enum Unit {
    Blocks(Blocks),
    Messages(Messages),
}

#[derive(Default)]
struct Adapter {
    commands: Vec<String>,
    typed: String,
    out: VecDeque<u8>,
    address: u8,
    awake: Option<Unit>,
    monitoring: bool,
    /// An ELM327 knows none of the ST commands.
    plain: bool,
}

impl Adapter {
    fn say(&mut self, text: &str) {
        self.out.extend(text.bytes());
    }

    fn wake(&mut self) -> &'static str {
        self.awake = match self.address {
            // 08 is fine with the bit as it is, 17 needs it set.
            0x08 => Some(Unit::Blocks(Blocks::new(
                &["8E0820043BM ", " A4 Klimaaut"],
                true,
            ))),
            0x46 => Some(Unit::Blocks(Blocks::new(&["8E0959433CC "], false))),
            0x97 => Some(Unit::Messages(Messages {
                at: 0x61,
                later: VecDeque::new(),
            })),
            _ => None,
        };
        if self.awake.is_some() {
            return "BUS INIT: OK\r\r>";
        }
        // A silent unit costs the adapter this long.
        sleep_ms(2620);
        "BUS INIT: ...ERROR\r\r>"
    }

    fn run(&mut self, command: &str) {
        self.commands.push(command.to_string());
        if self.plain && command.starts_with("ST") {
            return self.say("?\r\r>");
        }
        if let Some(address) = command.strip_prefix("ATIIA") {
            self.address = u8::from_str_radix(address, 16).unwrap();
        } else if let Some(sent) = command.strip_prefix("STPX D:") {
            let hex = sent.split(',').next().unwrap();
            let bytes: Vec<u8> = (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                .collect();
            let answer = match &mut self.awake {
                Some(Unit::Blocks(unit)) => unit.exchange(bytes[0]).into_iter().collect(),
                Some(Unit::Messages(unit)) => unit.answer(&bytes),
                None => Vec::new(),
            };
            if answer.is_empty() {
                return self.say("NO DATA\r\r>");
            }
            let text: String = answer.iter().map(|b| format!("{b:02X} ")).collect();
            return self.say(&format!("{text}\r\r>"));
        }
        match command {
            "STI" => self.say("STN2232 v5.10.3\r\r>"),
            "ATZ" => self.say("\r\rELM327 v1.4b\r\r>"),
            "ATSI" => {
                let answer = self.wake();
                self.say(answer);
            }
            "ATKW" => match self.awake {
                Some(Unit::Blocks(_)) => self.say("1:01 2:8A\r\r>"),
                _ => self.say("1:6B 2:8F\r\r>"),
            },
            "STM" => {
                self.monitoring = true;
                if let Some(Unit::Messages(unit)) = &mut self.awake
                    && let Some(message) = unit.later.pop_front()
                {
                    let text: String = message.iter().map(|b| format!("{b:02X} ")).collect();
                    self.say(&format!("{text}\r"));
                }
            }
            _ => self.say("OK\r\r>"),
        }
    }
}

#[derive(Clone, Default)]
struct FakeStn(Arc<Mutex<Adapter>>);

impl Transport for FakeStn {
    fn write(&mut self, data: &[u8]) -> bool {
        let mut adapter = self.0.lock().unwrap();
        for &byte in data {
            if adapter.monitoring {
                adapter.monitoring = false;
                adapter.say("\r>");
            } else if byte == b'\r' {
                let command = std::mem::take(&mut adapter.typed);
                adapter.run(command.trim());
            } else {
                adapter.typed.push(byte as char);
            }
        }
        true
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        let got: Vec<u8> = self.0.lock().unwrap().out.drain(..).collect();
        if got.is_empty() {
            sleep_ms(timeout_ms.min(5));
        }
        got
    }
    fn flush_input(&mut self) {
        self.0.lock().unwrap().out.clear();
    }
    fn name(&self) -> String {
        "fake STN".into()
    }
}

fn line(adapter: &FakeStn) -> VagKLine<StnKLine> {
    let stream = StnKLine::open(Box::new(adapter.clone()), None).expect("an STN chip");
    assert!(!stream.echoes_own_bytes() && stream.tells_wrong_rate());
    VagKLine::new(stream, None)
}

#[test]
fn a_kwp1281_unit_is_read_byte_by_byte() {
    let adapter = FakeStn::default();
    let mut units = line(&adapter);
    units
        .connect(Ecu::from_address(0x46))
        .expect("the comfort unit");
    assert_eq!(units.protocol(), KLineProtocol::Kwp1281);
    assert_eq!(units.identification(), ["8E0959433CC "]);
    let faults = units.read_faults().expect("the fault memory");
    let codes: Vec<i32> = faults.iter().map(|f| f.code).collect();
    assert_eq!(codes, [955]);
    assert!(faults[0].sporadic);
    units.disconnect();
}

#[test]
fn a_unit_that_is_slow_with_its_first_block_is_read_too() {
    let adapter = FakeStn::default();
    let mut units = line(&adapter);
    units
        .connect(Ecu::from_address(0x08))
        .expect("the climate unit");
    assert_eq!(units.identification().concat(), "8E0820043BM  A4 Klimaaut");
}

#[test]
fn a_kwp2000_unit_at_another_address_that_needs_a_moment() {
    let adapter = FakeStn::default();
    let mut units = line(&adapter);
    units.connect(Ecu::InstrumentCluster).expect("the cluster");
    assert_eq!(units.protocol(), KLineProtocol::Kwp2000);
    // It came after "7F 1A 78" without another request.
    assert_eq!(units.identification(), ["8E0920932K  0200"]);
    let faults = units.read_faults().expect("the fault memory");
    assert_eq!(faults.len(), 1);
    assert_eq!(faults[0].code, 668);
    let commands = adapter.0.lock().unwrap().commands.clone();
    assert!(commands.iter().any(|c| c == "ATIIA97"), "{commands:?}");
}

#[test]
fn a_silent_unit_is_not_heard() {
    let adapter = FakeStn::default();
    let mut units = line(&adapter);
    assert!(units.connect(Ecu::Gearbox).is_err());
    assert!(!units.heard());
}

#[test]
fn an_elm327_is_refused_and_the_port_comes_back() {
    let adapter = FakeStn::default();
    adapter.0.lock().unwrap().plain = true;
    let back = lend_port(Box::new(adapter), |lent| {
        assert!(StnKLine::open(lent(), None).is_err());
        assert!(StnKLine::open(lent(), None).is_err());
    });
    assert_eq!(back.expect("the port").name(), "fake STN");
}
