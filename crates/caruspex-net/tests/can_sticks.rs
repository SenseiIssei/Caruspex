//! CAN sticks against rebuilt devices: candleLight (gs_usb) over a fake USB
//! pipe, GVRET and SLCAN on a fake port. What counts: the frames are right,
//! and nobody takes part in the bus before its bit rate is known.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use caruspex_link::Transport;
use caruspex_net::bit_rate::{RateLink, RateWish, StartError, settle};
use caruspex_net::gs_usb::{GsUsbLink, UsbPipe};
use caruspex_net::gvret::GvretLink;
use caruspex_net::{
    CanElm, CanFrame, CanLink, find_can_stick, open_can_interface, open_truck_interface,
};

/// The bus of a car at one bit rate. Its engine unit answers 01 00.
#[derive(Default)]
struct Bus {
    bitrate: u32,
    /// Status frames all the time, or silence until somebody asks.
    awake: bool,
    /// Bit rates somebody took part in the bus at.
    disturbed_at: Vec<u32>,
    answers: VecDeque<(u32, Vec<u8>)>,
}

type SharedBus = Arc<Mutex<Bus>>;

fn bus(bitrate: u32, awake: bool) -> SharedBus {
    Arc::new(Mutex::new(Bus {
        bitrate,
        awake,
        ..Bus::default()
    }))
}

impl Bus {
    fn opened(&mut self, bitrate: u32, listen: bool) {
        if !listen && bitrate != self.bitrate {
            self.disturbed_at.push(bitrate);
        }
    }
    fn heard(&mut self, id: u32, data: &[u8]) {
        if id == 0x7DF && data.starts_with(&[0x02, 0x01, 0x00]) {
            let answer = vec![0x06, 0x41, 0x00, 0xBE, 0x3F, 0xA8, 0x13, 0xAA];
            self.answers.push_back((0x7E8, answer));
        }
    }
    fn next(&mut self, bitrate: u32) -> Option<(u32, Vec<u8>)> {
        if bitrate != self.bitrate {
            return None;
        }
        let status = self.awake.then(|| (0x132, vec![0x10, 0x96]));
        self.answers.pop_front().or(status)
    }
}

fn ask(elm: &mut CanElm, line: &str) -> String {
    elm.write(format!("{line}\r").as_bytes());
    let mut got = String::new();
    while !got.contains('>') {
        got += &String::from_utf8_lossy(&elm.read(200));
    }
    got
}

fn reads_the_engine(mut elm: CanElm) {
    ask(&mut elm, "ATE0");
    ask(&mut elm, "ATSP6");
    let answer = ask(&mut elm, "0100").replace(' ', "");
    assert!(answer.contains("4100BE3FA813"), "{answer}");
}

// ---------------------------------------------------------------------------
// candleLight
// ---------------------------------------------------------------------------

/// A CANable: 48 MHz, listen only and error reports.
struct Candle {
    bus: SharedBus,
    features: u32,
    timing: [u32; 5],
    /// Flags while it runs.
    mode: Option<u32>,
    echoes: VecDeque<Vec<u8>>,
    told: bool,
    log: Arc<Mutex<Vec<String>>>,
}

impl Candle {
    fn new(bus: SharedBus, features: u32) -> Self {
        Candle {
            bus,
            features,
            timing: [0; 5],
            mode: None,
            echoes: VecDeque::new(),
            told: false,
            log: Arc::default(),
        }
    }
    fn bitrate(&self) -> u32 {
        let [a, b, c, _, prescaler] = self.timing;
        48_000_000 / (prescaler * (1 + a + b + c)).max(1)
    }
}

fn host_frame(echo: u32, id: u32, data: &[u8]) -> Vec<u8> {
    let mut out = echo.to_le_bytes().to_vec();
    out.extend(id.to_le_bytes());
    out.extend([data.len() as u8, 0, 0, 0]);
    out.extend(data);
    out.resize(20, 0);
    out
}

impl UsbPipe for Candle {
    fn control_out(&mut self, request: u8, _value: u16, data: &[u8]) -> Result<(), String> {
        let words: Vec<u32> = data
            .chunks(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        match request {
            0 => assert_eq!(words, [0xBEEF]),
            1 => {
                assert!(self.mode.is_none(), "bit timing while running");
                self.timing.copy_from_slice(&words);
            }
            2 => {
                self.mode = (words[0] == 1).then_some(words[1]);
                self.told = false;
                if let Some(flags) = self.mode {
                    let rate = self.bitrate();
                    self.bus.lock().unwrap().opened(rate, flags & 1 != 0);
                }
                let line = format!("{} {:X}", words[0], words[1]);
                self.log.lock().unwrap().push(line);
            }
            _ => return Err(format!("request {request}")),
        }
        Ok(())
    }
    fn control_in(&mut self, request: u8, _value: u16, length: u16) -> Result<Vec<u8>, String> {
        assert_eq!((request, length), (4, 40));
        let words = [self.features, 48_000_000, 1, 16, 1, 8, 4, 1, 1024, 1];
        Ok(words.iter().flat_map(|w: &u32| w.to_le_bytes()).collect())
    }
    fn write(&mut self, data: &[u8]) -> bool {
        assert_eq!(data.len(), 20);
        assert_eq!(self.mode.map(|flags| flags & 1), Some(0));
        let id = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let length = usize::from(data[8]);
        self.bus.lock().unwrap().heard(id, &data[12..12 + length]);
        // Every frame comes back as "sent".
        self.echoes.push_back(data.to_vec());
        true
    }
    fn read(&mut self, timeout_ms: u64, take: &mut dyn FnMut(&[u8])) -> bool {
        if self.mode.is_none() {
            return false;
        }
        if let Some(echo) = self.echoes.pop_front() {
            take(&echo);
            return true;
        }
        if timeout_ms == 0 {
            return false;
        }
        let rate = self.bitrate();
        let mut bus = self.bus.lock().unwrap();
        if !std::mem::replace(&mut self.told, true) {
            // Right after the start: "error active", so all is well.
            take(&host_frame(u32::MAX, 0x2000_0004, &[0, 0x40]));
            return true;
        }
        if let Some((id, data)) = bus.next(rate) {
            take(&host_frame(u32::MAX, id, &data));
            return true;
        }
        if bus.awake && self.features & 0x1000 != 0 {
            // A stuff error, as a wrong bit rate gives them.
            take(&host_frame(u32::MAX, 0x2000_0008, &[0, 0, 0x04]));
            return true;
        }
        drop(bus);
        std::thread::sleep(std::time::Duration::from_millis(timeout_ms));
        false
    }
    fn name(&self) -> String {
        "canable gs_usb".into()
    }
    fn lost(&self) -> bool {
        false
    }
}

/// Listen only and error reports.
const CANABLE: u32 = 0x1001;

fn front(mut link: impl RateLink + 'static, wish: RateWish) -> Result<CanElm, String> {
    let rate = settle(&mut link, wish)?;
    Ok(CanElm::new(Box::new(link), "stick", rate))
}

#[test]
fn a_candlelight_stick_hears_the_bit_rate_and_reads_the_engine() {
    let car = bus(250_000, true);
    let stick = Candle::new(car.clone(), CANABLE);
    let log = stick.log.clone();
    let link = GsUsbLink::new(Box::new(stick), false).unwrap();
    let elm = front(link, RateWish::Chosen(500_000)).unwrap();
    assert_eq!(elm.bitrate(), 250_000);
    reads_the_engine(elm);
    assert!(car.lock().unwrap().disturbed_at.is_empty());
    // Let go of, the stick is off the bus.
    assert_eq!(log.lock().unwrap().last().unwrap(), "0 0");
}

#[test]
fn a_silent_bus_is_no_error_for_a_candlelight_stick() {
    let car = bus(500_000, false);
    let link = |car: &SharedBus| {
        GsUsbLink::new(Box::new(Candle::new(car.clone(), CANABLE)), false).unwrap()
    };
    assert!(front(link(&car), RateWish::Heard).is_err());
    reads_the_engine(front(link(&car), RateWish::Chosen(500_000)).unwrap());
    assert!(car.lock().unwrap().disturbed_at.is_empty());
}

#[test]
fn a_candlelight_stick_stays_quiet_where_it_understands_nothing() {
    let car = bus(47_619, true);
    let link = GsUsbLink::new(Box::new(Candle::new(car.clone(), CANABLE)), false).unwrap();
    assert!(front(link, RateWish::Chosen(500_000)).is_err());
    assert!(car.lock().unwrap().disturbed_at.is_empty());
}

#[test]
fn listening_only_a_candlelight_stick_sends_nothing() {
    let frame = CanFrame {
        id: 0x7DF,
        extended: false,
        data: vec![0x02, 0x01, 0x00],
    };
    let stick = Candle::new(bus(500_000, true), CANABLE);
    let mut link = GsUsbLink::new(Box::new(stick), false).unwrap();
    assert!(!link.send(&frame), "not started yet");
    link.start(500_000, true).unwrap();
    assert!(!link.send(&frame));
    link.start(500_000, false).unwrap();
    assert!(link.send(&frame));
    // One that cannot listen says so, and one without CAN FD as well.
    let mut deaf = GsUsbLink::new(Box::new(Candle::new(bus(1, true), 0)), false).unwrap();
    assert_eq!(deaf.start(500_000, true), Err(StartError::NoListening));
    assert!(GsUsbLink::new(Box::new(Candle::new(bus(1, true), CANABLE)), true).is_err());
}

// ---------------------------------------------------------------------------
// GVRET and SLCAN on a port
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Gvret,
    /// A GVRET board that ignores "listen only".
    GvretOld,
    Slcan,
    Nothing,
}

/// The board outlives the port: it keeps its settings.
struct Board {
    kind: Kind,
    baud: u32,
    bus: SharedBus,
    settings: [u32; 2],
    open_at: Option<u32>,
}

type SharedBoard = Arc<Mutex<Board>>;

fn board(kind: Kind, baud: u32, bus: SharedBus) -> SharedBoard {
    Arc::new(Mutex::new(Board {
        kind,
        baud,
        bus,
        // Bus 1 is off, bus 2 runs at 125000.
        settings: [0x8000_0000 | 250_000, 0xC000_0000 | 125_000],
        open_at: None,
    }))
}

struct Port {
    board: SharedBoard,
    baud: u32,
    input: Vec<u8>,
    output: Vec<u8>,
}

impl Port {
    fn gvret(&mut self, board: &mut Board) {
        while let Some(at) = self.input.iter().position(|&b| b == 0xF1) {
            let b = self.input.split_off(at);
            let used = match b.get(1) {
                Some(9) => {
                    self.output.extend([0xF1, 9, 0xDE, 0xAD]);
                    2
                }
                Some(6) => {
                    self.output.extend([0xF1, 6]);
                    for s in board.settings {
                        self.output
                            .push((s >> 30 & 1) as u8 | ((s >> 29 & 1) << 4) as u8);
                        self.output.extend((s & 0xF_FFFF).to_le_bytes());
                    }
                    2
                }
                Some(5) => {
                    for (n, s) in board.settings.iter_mut().enumerate() {
                        *s = u32::from_le_bytes(b[2 + 4 * n..6 + 4 * n].try_into().unwrap());
                    }
                    if board.kind == Kind::GvretOld {
                        board.settings[0] &= !0x2000_0000;
                    }
                    let first = board.settings[0];
                    board.open_at = (first & 0x4000_0000 != 0).then_some(first & 0xF_FFFF);
                    if let Some(rate) = board.open_at {
                        let listens = first & 0x2000_0000 != 0;
                        board.bus.lock().unwrap().opened(rate, listens);
                    }
                    11
                }
                Some(0) => {
                    let id = u32::from_le_bytes(b[2..6].try_into().unwrap());
                    assert_eq!(b[6], 0, "the first bus");
                    let length = usize::from(b[7]);
                    board.bus.lock().unwrap().heard(id, &b[8..8 + length]);
                    9 + length
                }
                other => panic!("message {other:?}"),
            };
            self.input = b[used..].to_vec();
        }
        self.input.clear();
    }

    fn slcan(&mut self, board: &mut Board) {
        while let Some(end) = self.input.iter().position(|&b| b == b'\r') {
            let line: Vec<u8> = self.input.drain(..=end).take(end).collect();
            let text = String::from_utf8_lossy(&line).to_string();
            match text.as_str() {
                "V" => self.output.extend(b"V1013"),
                "C" => board.open_at = None,
                "S4" => board.settings[0] = 125_000,
                "S5" => board.settings[0] = 250_000,
                "S6" => board.settings[0] = 500_000,
                "S3" => board.settings[0] = 100_000,
                "S8" => board.settings[0] = 1_000_000,
                "Z0" => {}
                "O" | "L" => {
                    let rate = board.settings[0];
                    board.open_at = Some(rate);
                    board.bus.lock().unwrap().opened(rate, text == "L");
                }
                t if t.starts_with("t7DF8") => {
                    let hex = |i: usize| u8::from_str_radix(&t[i..i + 2], 16).unwrap();
                    let data: Vec<u8> = (5..21).step_by(2).map(hex).collect();
                    board.bus.lock().unwrap().heard(0x7DF, &data);
                }
                _ => {
                    self.output.push(7);
                    continue;
                }
            }
            self.output.push(b'\r');
        }
    }
}

impl Transport for Port {
    fn write(&mut self, data: &[u8]) -> bool {
        let shared = self.board.clone();
        let mut board = shared.lock().unwrap();
        if self.baud != board.baud {
            return true; // noise for the board
        }
        self.input.extend(data);
        match board.kind {
            Kind::Gvret | Kind::GvretOld => self.gvret(&mut board),
            Kind::Slcan => self.slcan(&mut board),
            Kind::Nothing => self.input.clear(),
        }
        true
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if !self.output.is_empty() {
            return std::mem::take(&mut self.output);
        }
        let board = self.board.lock().unwrap();
        if timeout_ms > 0
            && let Some(rate) = board.open_at
            && let Some((id, data)) = board.bus.lock().unwrap().next(rate)
        {
            if board.kind == Kind::Slcan {
                let hex: String = data.iter().map(|b| format!("{b:02X}")).collect();
                return format!("t{id:03X}{}{hex}\r", data.len()).into_bytes();
            }
            let mut out = vec![0xF1, 0, 1, 2, 3, 4];
            out.extend(id.to_le_bytes());
            out.push(data.len() as u8);
            out.extend(data);
            out.push(0);
            return out;
        }
        drop(board);
        std::thread::sleep(std::time::Duration::from_millis(timeout_ms));
        Vec::new()
    }
    fn flush_input(&mut self) {
        self.output.clear();
    }
    fn name(&self) -> String {
        "COM7".into()
    }
}

fn opener(board: &SharedBoard) -> impl Fn(&str, u32) -> Result<Box<dyn Transport>, String> {
    let board = board.clone();
    move |_: &str, baud: u32| {
        Ok(Box::new(Port {
            board: board.clone(),
            baud,
            input: Vec::new(),
            output: Vec::new(),
        }) as Box<dyn Transport>)
    }
}

#[test]
fn sticks_on_a_port_are_told_apart_and_hear_the_bit_rate() {
    for (kind, baud, name) in [
        (Kind::Slcan, 115_200, "SLCAN COM7 V1013 (250 kbit/s)"),
        (Kind::Gvret, 115_200, "GVRET COM7 (250 kbit/s)"),
        // An ESP32 behind a serial converter.
        (Kind::Gvret, 1_000_000, "GVRET COM7 (250 kbit/s)"),
    ] {
        let car = bus(250_000, true);
        let board = board(kind, baud, car.clone());
        let elm = open_can_interface("stick:COM7@500000", &opener(&board)).unwrap();
        assert_eq!((elm.name().as_str(), elm.bitrate()), (name, 250_000));
        reads_the_engine(elm);
        let found = find_can_stick("COM7", &opener(&board)).unwrap().unwrap();
        assert_eq!(found.bitrate(), 250_000);
        assert!(car.lock().unwrap().disturbed_at.is_empty());
    }
}

#[test]
fn the_search_sends_nothing_onto_a_silent_bus() {
    for kind in [Kind::Slcan, Kind::Gvret] {
        let car = bus(250_000, false);
        let board = board(kind, 115_200, car.clone());
        assert!(find_can_stick("COM7", &opener(&board)).unwrap().is_err());
        assert!(open_can_interface("stick:COM7@auto", &opener(&board)).is_err());
        assert!(car.lock().unwrap().disturbed_at.is_empty());
        // Chosen by the user, it works.
        reads_the_engine(open_can_interface("stick:COM7@250000", &opener(&board)).unwrap());
    }
    let nothing = board(Kind::Nothing, 115_200, bus(500_000, true));
    assert!(find_can_stick("COM7", &opener(&nothing)).is_none());
    assert!(open_can_interface("stick:COM7", &opener(&nothing)).is_err());
}

#[test]
fn a_gvret_board_gets_its_settings_back() {
    let board = board(Kind::Gvret, 115_200, bus(500_000, true));
    let before = board.lock().unwrap().settings;
    let elm = open_can_interface("stick:COM7", &opener(&board)).unwrap();
    let during = board.lock().unwrap().settings;
    assert_eq!(during, [0xC000_0000 | 500_000, before[1]]);
    drop(elm);
    assert_eq!(board.lock().unwrap().settings, before);
}

#[test]
fn a_gvret_board_that_cannot_listen_is_noticed() {
    let board = board(Kind::GvretOld, 115_200, bus(500_000, true));
    let port = opener(&board)("COM7", 115_200).unwrap();
    let Ok(mut link) = GvretLink::probe(port) else {
        panic!("a GVRET board");
    };
    assert_eq!(link.start(500_000, true), Err(StartError::NoListening));
    assert!(settle(&mut link, RateWish::Heard).is_err());
}

#[test]
fn a_truck_is_not_disturbed() {
    let open = |board: &SharedBoard, chosen| {
        open_truck_interface("stick:COM7@250000", chosen, &opener(board))
    };
    for kind in [Kind::Gvret, Kind::Slcan] {
        let car = bus(500_000, true);
        let board = board(kind, 115_200, car.clone());
        assert_eq!(open(&board, None).unwrap().bitrate(), 500_000);
        // Chosen wrong: said, not replaced.
        let no = open(&board, Some(250_000)).err().unwrap();
        assert!(no.listened && no.text.contains("500 kbit/s"));
        assert!(car.lock().unwrap().disturbed_at.is_empty());
    }
    // Silent: `disturbed_at` holds every bit rate but the one of the bus, and
    // this one has none.
    let car = bus(0, false);
    let silent = board(Kind::Gvret, 115_200, car.clone());
    assert!(open(&silent, None).err().unwrap().silent);
    assert!(car.lock().unwrap().disturbed_at.is_empty());
    assert_eq!(open(&silent, Some(250_000)).unwrap().bitrate(), 250_000);
    assert_eq!(car.lock().unwrap().disturbed_at, [250_000]);
    // A board that ignores "listen only" needs a chosen bit rate.
    let board = board(Kind::GvretOld, 115_200, bus(250_000, true));
    assert!(open(&board, None).is_err());
    assert_eq!(open(&board, Some(250_000)).unwrap().bitrate(), 250_000);
}
