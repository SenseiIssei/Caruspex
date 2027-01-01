//! BMW's K-line through a simulated OBDLink in front of the simulated E46
//! (DS2) and E60 (KWP2000, BMW-FAST) of caruspex-demo. The adapter only does
//! what the manual says about the commands: a preset begins with its own rate
//! and parity, the fast init needs the preset for it, and a message comes out
//! as one line of hex without an echo.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use caruspex_demo::bmw::{BmwCar, BmwSimLine};
use caruspex_link::{ByteStream, LineParity, Transport};
use caruspex_net::StnBmwLine;
use caruspex_protocols::bmw_kline::scan_plan;
use caruspex_protocols::{BmwKLine, BmwProtocol, BmwUnit};

struct Adapter {
    car: BmwSimLine,
    commands: Vec<String>,
    typed: String,
    out: VecDeque<u8>,
    preset: u8,
    baud: u32,
    parity: LineParity,
    /// The setting the car hears.
    line: Option<(u32, LineParity)>,
    batches: bool,
    /// Messages of a unit that comes later than the adapter waits.
    late: VecDeque<Vec<u8>>,
    slow_units: bool,
    monitoring: bool,
    /// An ELM327 knows none of the ST commands.
    plain: bool,
}

impl Adapter {
    fn new(car: &BmwSimLine) -> Self {
        Self {
            car: car.connect(),
            commands: Vec::new(),
            typed: String::new(),
            out: VecDeque::new(),
            preset: 0,
            baud: 10400,
            parity: LineParity::None,
            line: None,
            batches: true,
            late: VecDeque::new(),
            slow_units: false,
            monitoring: false,
            plain: false,
        }
    }

    fn say(&mut self, text: &str) {
        self.out.extend(text.bytes());
    }

    fn settle_line(&mut self) {
        if self.line != Some((self.baud, self.parity)) {
            self.line = Some((self.baud, self.parity));
            self.car.set_line(self.baud, self.parity);
        }
    }

    fn lines(messages: &[Vec<u8>]) -> String {
        messages
            .iter()
            .map(|m| m.iter().map(|b| format!("{b:02X}")).collect::<String>() + "\r")
            .collect()
    }

    /// What the car says to these bytes, message by message.
    fn exchange(&mut self, bytes: &[u8]) -> String {
        self.settle_line();
        for &byte in bytes {
            self.car.write_byte(byte);
        }
        let heard: Vec<u8> = std::iter::from_fn(|| self.car.read_byte(0)).collect();
        let mut rest = heard.strip_prefix(bytes).expect("the echo");
        let mut messages = Vec::new();
        while !rest.is_empty() {
            let length = match (self.parity, rest[0] & 0x3F) {
                (LineParity::Even, _) => usize::from(rest[1]),
                (LineParity::None, 0) => usize::from(rest[3]) + 5,
                (LineParity::None, length) => usize::from(length) + 4,
            };
            messages.push(rest[..length].to_vec());
            rest = &rest[length..];
        }
        if self.slow_units && messages.len() > 1 {
            self.late.extend(messages.split_off(1));
        }
        if messages.is_empty() {
            return "NO DATA\r".into();
        }
        Self::lines(&messages)
    }

    fn command(&mut self, command: &str) -> String {
        let squeezed: String = command.split_whitespace().collect();
        if self.plain && squeezed.starts_with("ST") {
            return "?\r".into();
        }
        let bytes = |hex: &str| -> Vec<u8> {
            (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                .collect()
        };
        if let Some(rest) = squeezed.strip_prefix("STPX") {
            assert_eq!(self.preset, 21, "a preset with a header of its own");
            let data = rest
                .split(',')
                .find_map(|p| p.strip_prefix("D:"))
                .expect("data");
            return self.exchange(&bytes(data));
        }
        if let Some(rest) = squeezed.strip_prefix("STIFI") {
            assert_eq!(self.preset, 25, "STIFI needs the preset for fast init");
            let start = rest.strip_prefix("25,25,").expect("25 ms and 25 ms");
            self.settle_line();
            return match self.car.fast_init(&bytes(start)) {
                Some(answer) => Self::lines(&[answer]),
                None => "NO DATA\r".into(),
            };
        }
        if squeezed == "STMA1" {
            return match self.late.pop_front() {
                Some(message) => Self::lines(&[message]),
                None => {
                    self.monitoring = true;
                    String::new()
                }
            };
        }
        if let Some(baud) = squeezed.strip_prefix("STPBR") {
            self.baud = baud.parse().unwrap();
        } else if squeezed.starts_with("STPCB") || squeezed.starts_with("STPTO") {
            // Nothing the simulation needs.
        } else if let Some(preset) = squeezed.strip_prefix("STP") {
            self.preset = preset.parse().unwrap();
            (self.baud, self.parity) = (10400, LineParity::None);
        } else if squeezed == "STIPE" {
            self.parity = LineParity::Even;
        } else if squeezed == "STIPN" {
            self.parity = LineParity::None;
        } else if squeezed == "STI" {
            return "STN2232 v5.10.3\r".into();
        } else if squeezed == "STBC1" && !self.batches {
            return "?\r".into();
        }
        "OK\r".into()
    }

    fn type_in(&mut self, data: &[u8]) {
        for &byte in data {
            if self.monitoring {
                self.monitoring = false;
                self.say("STOPPED\r\r>");
                continue;
            }
            if byte != b'\r' {
                self.typed.push(char::from(byte));
                continue;
            }
            let line = std::mem::take(&mut self.typed);
            self.commands.push(line.clone());
            assert!(!line.trim().is_empty(), "repeats the last command");
            let answers: Vec<String> = line.split('|').map(|c| self.command(c)).collect();
            self.say(&answers.join("|"));
            if !self.monitoring {
                self.say("\r>");
            }
        }
    }
}

struct Port(Arc<Mutex<Adapter>>);

impl Transport for Port {
    fn write(&mut self, data: &[u8]) -> bool {
        self.0.lock().unwrap().type_in(data);
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        self.0.lock().unwrap().out.drain(..).collect()
    }
    fn flush_input(&mut self) {
        self.0.lock().unwrap().out.clear();
    }
    fn name(&self) -> String {
        "COM3".into()
    }
}

/// What `plan` finds through the adapter and through a cable, and the
/// commands of the adapter.
fn scan(
    car: BmwCar,
    plan: &[(BmwProtocol, u8)],
    change: impl FnOnce(&mut Adapter),
) -> (Vec<BmwUnit>, Vec<BmwUnit>, Vec<String>) {
    let sim = BmwSimLine::new(car);
    let by_cable = BmwKLine::new(BmwSimLine::new(car), None)
        .scan_these(plan, |_| true)
        .expect("the cable works");
    let mut adapter = Adapter::new(&sim);
    change(&mut adapter);
    let adapter = Arc::new(Mutex::new(adapter));
    let line = StnBmwLine::open(Box::new(Port(adapter.clone())), None).expect("an OBDLink");
    let units = BmwKLine::new(line, None)
        .scan_these(plan, |_| true)
        .expect("the line works");
    let commands = std::mem::take(&mut adapter.lock().unwrap().commands);
    (units, by_cable, commands)
}

#[test]
fn an_obdlink_finds_what_a_cable_finds() {
    for (car, protocol) in [
        (BmwCar::E46, BmwProtocol::Ds2),
        (BmwCar::E60, BmwProtocol::Kwp2000),
        (BmwCar::E60Fast, BmwProtocol::BmwFast),
    ] {
        let (units, by_cable, _) = scan(car, &scan_plan(), |_| {});
        assert!(units.len() >= 8, "{units:#?}");
        assert!(units.iter().all(|u| u.protocol == protocol));
        assert_eq!(units, by_cable);
    }
}

#[test]
fn an_answer_after_one_moment_please_is_waited_for() {
    // The brakes say 7F 18 78 first.
    let brakes = [(BmwProtocol::Kwp2000, 0x29)];
    let (units, by_cable, commands) = scan(BmwCar::E60, &brakes, |a| a.slow_units = true);
    assert!(units[0].faults_read);
    assert_eq!(units, by_cable);
    assert!(commands.iter().any(|c| c == "STMA 1"), "{commands:?}");
}

#[test]
fn older_firmware_gets_one_command_a_line() {
    let some = [(BmwProtocol::Ds2, 0x12), (BmwProtocol::Kwp2000, 0x13)];
    let (units, by_cable, commands) = scan(BmwCar::E46, &some, |a| a.batches = false);
    assert_eq!(units.len(), 1);
    assert_eq!(units, by_cable);
    assert!(commands.iter().all(|c| !c.contains('|')), "{commands:?}");
}

#[test]
fn an_elm327_is_told_apart_before_anything_goes_out() {
    let mut adapter = Adapter::new(&BmwSimLine::new(BmwCar::E46));
    adapter.plain = true;
    let adapter = Arc::new(Mutex::new(adapter));
    let error = StnBmwLine::open(Box::new(Port(adapter.clone())), None)
        .err()
        .expect("no OBDLink");
    assert!(error.contains("OBDLink"), "{error}");
    let adapter = adapter.lock().unwrap();
    assert!(adapter.car.sent_frames().is_empty());
}
