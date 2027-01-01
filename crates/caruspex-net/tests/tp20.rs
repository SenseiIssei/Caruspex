//! VAG TP 2.0 against a simulated control unit on a fake CAN interface:
//! channel setup and parameters, segmentation with block size and
//! acknowledgements in both directions, timeouts, the keep-alive, closing
//! the channel from either side, and KWP2000 on top (identification, fault
//! memory, measuring blocks, basic settings). The simulated unit follows the
//! public description of TP 2.0, independently of the code under test.
//! The last part runs the same car behind a simulated ELM327 in raw mode.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use caruspex_link::{MessageLink, Transport};
use caruspex_net::ElmCanLink;
use caruspex_net::can_bus::{CanElm, CanFrame, CanLink};
use caruspex_net::tp20::Tp20;
use caruspex_protocols::kwp1281::Ecu;
use caruspex_protocols::kwp2000::{KLineProtocol, session};
use caruspex_protocols::vag_kline::VagDiagnosis;
use caruspex_protocols::vag_tp20::VagTp20;

const UNIT_RX: u32 = 0x740;

/// One control unit behind the gateway.
#[derive(Clone)]
struct Unit {
    ident: String,
    /// (fault number, status)
    faults: Vec<(u16, u8)>,
    /// Block size the unit asks the tester for in A1.
    tester_block: u8,
    /// Packets the unit sends before it wants an acknowledgement.
    own_block: usize,
}

impl Default for Unit {
    fn default() -> Self {
        Self {
            ident: "4F0907401A  3.2l V6 FSI     0030".into(),
            // 0x4066 = 16486 (P0102), 0x0231 = 561
            faults: vec![(0x4066, 0xE0), (0x0231, 0x20)],
            tester_block: 15,
            own_block: 15,
        }
    }
}

/// The open channel, seen from the unit.
struct Open {
    address: u8,
    /// The unit sends here (what the tester asked for).
    tx: u32,
    expect_seq: u8,
    next_seq: u8,
    inbound: Vec<u8>,
    /// Packets of an answer still to go out, waiting for an acknowledgement.
    outbound: VecDeque<Vec<u8>>,
    last_heard: Instant,
}

#[derive(Default)]
struct Car {
    units: HashMap<u8, Unit>,
    refusing: Vec<u8>,
    open: Option<Open>,
    out: VecDeque<CanFrame>,
    /// Everything the tester sent.
    heard: Vec<CanFrame>,
    /// The unit forgets the channel after this much silence.
    idle_limit: Option<Duration>,
    /// Acknowledge the tester's packets (off: a unit that hangs).
    no_acks: bool,
    /// Answer A3.
    no_channel_test: bool,
    /// "Response pending" before the next answer.
    pending_once: bool,
    /// Close the channel with A8 instead of answering the next request.
    hang_up_next: bool,
    sessions: Vec<u8>,
}

impl Car {
    fn with_engine() -> Self {
        let mut car = Car::default();
        car.units.insert(0x01, Unit::default());
        car
    }

    fn send(&mut self, id: u32, data: Vec<u8>) {
        self.out.push_back(CanFrame {
            id,
            extended: false,
            data,
        });
    }

    fn heard(&mut self, f: &CanFrame) {
        self.heard.push(f.clone());
        if f.id == 0x200 {
            self.setup(f);
            return;
        }
        if f.id != UNIT_RX || self.open.is_none() {
            return;
        }
        if let Some(limit) = self.idle_limit
            && self.open.as_ref().unwrap().last_heard.elapsed() > limit
        {
            self.open = None; // timed out, the unit is gone
            return;
        }
        self.open.as_mut().unwrap().last_heard = Instant::now();
        let (address, tx) = {
            let o = self.open.as_ref().unwrap();
            (o.address, o.tx)
        };
        let unit = self.units[&address].clone();
        let first = f.data[0];
        match first {
            0xA0 => self.send(tx, vec![0xA1, unit.tester_block, 0x8A, 0xFF, 0x32, 0xFF]),
            0xA3 => {
                if !self.no_channel_test {
                    self.send(tx, vec![0xA1, unit.tester_block, 0x8A, 0xFF, 0x32, 0xFF]);
                }
            }
            0xA8 => {
                self.send(tx, vec![0xA8]);
                self.open = None;
            }
            _ => match first >> 4 {
                0xB => self.flush(&unit),
                0x0..=0x3 => self.packet(f, &unit),
                _ => {}
            },
        }
    }

    fn setup(&mut self, f: &CanFrame) {
        let address = f.data[0];
        assert_eq!(f.data[1], 0xC0, "setup request");
        assert_eq!(f.data[6], 0x01, "application type KWP2000");
        if self.refusing.contains(&address) {
            self.send(
                0x200 + u32::from(address),
                vec![0x00, 0xD7, 0, 0x10, 0, 0x10, 0x01],
            );
            return;
        }
        if !self.units.contains_key(&address) {
            return; // not fitted
        }
        // The tester asked the unit to send on the id in bytes 4 and 5.
        assert_eq!(f.data[5] & 0x10, 0, "tester names its id");
        let tx = u32::from(f.data[4]) | (u32::from(f.data[5] & 0x07) << 8);
        self.open = Some(Open {
            address,
            tx,
            expect_seq: 0,
            next_seq: 0,
            inbound: Vec::new(),
            outbound: VecDeque::new(),
            last_heard: Instant::now(),
        });
        let rx = UNIT_RX.to_le_bytes();
        self.send(
            0x200 + u32::from(address),
            vec![0x00, 0xD0, tx as u8, (tx >> 8) as u8, rx[0], rx[1], 0x01],
        );
    }

    fn packet(&mut self, f: &CanFrame, unit: &Unit) {
        let kind = f.data[0] >> 4;
        let seq = f.data[0] & 0x0F;
        let tx = self.open.as_ref().unwrap().tx;
        {
            let o = self.open.as_mut().unwrap();
            assert_eq!(seq, o.expect_seq, "tester packets counted in order");
            o.expect_seq = (seq + 1) & 0x0F;
            o.inbound.extend_from_slice(&f.data[1..]);
        }
        if (kind == 0 || kind == 1) && !self.no_acks {
            let next = self.open.as_ref().unwrap().expect_seq;
            self.send(tx, vec![0xB0 | next]);
        }
        if kind == 1 || kind == 3 {
            let data = std::mem::take(&mut self.open.as_mut().unwrap().inbound);
            let length = usize::from(u16::from_be_bytes([data[0], data[1]]));
            assert!(data.len() >= 2 + length, "length matches the packets");
            self.request(&data[2..2 + length], unit);
        }
    }

    fn request(&mut self, payload: &[u8], unit: &Unit) {
        if self.hang_up_next {
            self.hang_up_next = false;
            let tx = self.open.as_ref().unwrap().tx;
            self.send(tx, vec![0xA8]);
            self.open = None;
            return;
        }
        if self.pending_once {
            self.pending_once = false;
            self.answer(vec![0x7F, payload[0], 0x78], unit);
        }
        let address = self.open.as_ref().unwrap().address;
        let answer = match payload[0] {
            0x10 => {
                self.sessions.push(payload[1]);
                vec![0x50, payload[1]]
            }
            0x1A => {
                let mut a = vec![0x5A, 0x9B];
                a.extend_from_slice(unit.ident.as_bytes());
                a
            }
            0x18 => {
                let faults = &self.units[&address].faults;
                let mut a = vec![0x58, faults.len() as u8];
                for (code, status) in faults {
                    a.extend_from_slice(&code.to_be_bytes());
                    a.push(*status);
                }
                a
            }
            0x14 => {
                self.units.get_mut(&address).unwrap().faults.clear();
                vec![0x54, 0xFF, 0x00]
            }
            // Group: engine speed 800 /min (formula 1: a*b/5), coolant 90 C
            // (formula 5: a*(b-100)/10), and two more fields.
            0x21 => vec![
                0x61, payload[1], 0x01, 0xC8, 0x14, 0x05, 0x0A, 0xBE, 0x01, 0xC8, 0x14, 0x05, 0x0A,
                0xBE,
            ],
            0x3E => vec![0x7E],
            // Anything else comes back whole: a long echo.
            service => {
                let mut a = vec![service + 0x40];
                a.extend_from_slice(&payload[1..]);
                a
            }
        };
        self.answer(answer, unit);
    }

    /// Splits an answer into packets; they go out block by block.
    fn answer(&mut self, message: Vec<u8>, unit: &Unit) {
        let mut data = (message.len() as u16).to_be_bytes().to_vec();
        data.extend_from_slice(&message);
        let chunks: Vec<Vec<u8>> = data.chunks(7).map(<[u8]>::to_vec).collect();
        let n = chunks.len();
        let o = self.open.as_mut().unwrap();
        for (i, chunk) in chunks.into_iter().enumerate() {
            let last = i + 1 == n;
            let block_end = (i + 1) % unit.own_block == 0;
            let kind: u8 = match (last, block_end) {
                (true, _) => 0x1,
                (false, true) => 0x0,
                (false, false) => 0x2,
            };
            let mut p = vec![(kind << 4) | o.next_seq];
            o.next_seq = (o.next_seq + 1) & 0x0F;
            p.extend_from_slice(&chunk);
            o.outbound.push_back(p);
        }
        self.flush(unit);
    }

    /// Sends packets up to the next one that wants an acknowledgement.
    fn flush(&mut self, _unit: &Unit) {
        let Some(o) = self.open.as_mut() else {
            return;
        };
        let tx = o.tx;
        let mut frames = Vec::new();
        while let Some(p) = o.outbound.pop_front() {
            let wants_ack = p[0] >> 4 == 0x0 || p[0] >> 4 == 0x1;
            frames.push(p);
            if wants_ack {
                break;
            }
        }
        for p in frames {
            self.send(tx, p);
        }
    }
}

#[derive(Clone)]
struct FakeBus(Arc<Mutex<Car>>);

impl FakeBus {
    fn new(car: Car) -> Self {
        Self(Arc::new(Mutex::new(car)))
    }
    fn car(&self) -> std::sync::MutexGuard<'_, Car> {
        self.0.lock().unwrap()
    }
    fn tp20(&self) -> Tp20 {
        Tp20::new(Box::new(self.clone()))
    }
    /// What the tester sent to an id, in order.
    fn sent_to(&self, id: u32) -> Vec<Vec<u8>> {
        self.car()
            .heard
            .iter()
            .filter(|f| f.id == id)
            .map(|f| f.data.clone())
            .collect()
    }
}

impl CanLink for FakeBus {
    fn send(&mut self, frame: &CanFrame) -> bool {
        self.car().heard(frame);
        true
    }
    fn receive(&mut self, timeout_ms: u64) -> Option<CanFrame> {
        let frame = self.car().out.pop_front();
        if frame.is_none() {
            // Everything the car says follows something we sent, from this
            // thread: when nothing is there, nothing comes within the time.
            std::thread::sleep(Duration::from_millis(timeout_ms.min(2000)));
        }
        frame
    }
    fn name(&self) -> String {
        "fake CAN".into()
    }
}

#[test]
fn tp20_channel_setup_asks_for_the_ids_and_takes_the_parameters() {
    let mut car = Car::with_engine();
    car.units.get_mut(&0x01).unwrap().tester_block = 4;
    let bus = FakeBus::new(car);
    let mut tp = bus.tp20();
    tp.open_channel(0x01).expect("channel opens");
    assert!(tp.channel_open());
    // We send on the id the unit named, it sends on the one we asked for.
    assert_eq!(tp.channel_ids(), Some((UNIT_RX, 0x300)));
    assert_eq!(tp.block_size(), Some(4));
    assert_eq!(
        bus.sent_to(0x200),
        vec![vec![0x01, 0xC0, 0x00, 0x10, 0x00, 0x03, 0x01]]
    );
    assert_eq!(
        bus.sent_to(UNIT_RX)[0],
        vec![0xA0, 0x0F, 0x8A, 0xFF, 0x32, 0xFF]
    );
    assert_eq!(tp.name(), "fake CAN TP 2.0");
}

#[test]
fn tp20_an_absent_or_refusing_unit_is_reported_in_time() {
    let mut car = Car::with_engine();
    car.refusing.push(0x17);
    let bus = FakeBus::new(car);
    let mut tp = bus.tp20();

    let started = Instant::now();
    let error = tp.open_channel(0x22).unwrap_err();
    assert!(error.contains("vermutlich nicht verbaut"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(!tp.channel_open());

    let error = tp.open_channel(0x17).unwrap_err();
    assert!(error.contains("lehnt den TP-2.0-Kanal ab"), "{error}");
    assert!(error.contains("D7"), "{error}");
}

#[test]
fn tp20_long_messages_are_split_with_block_size_and_acknowledged_both_ways() {
    let mut car = Car::with_engine();
    // Two packets from us before an acknowledgement, three from the unit.
    car.units.get_mut(&0x01).unwrap().tester_block = 2;
    car.units.get_mut(&0x01).unwrap().own_block = 3;
    let bus = FakeBus::new(car);
    let mut tp = bus.tp20();
    tp.open_channel(0x01).unwrap();

    // 20 bytes: with the length 22, four packets of 7, 7, 7 and 1.
    let request: Vec<u8> = std::iter::once(0x31).chain(1..20).collect();
    tp.send_message(&request).expect("sent");
    let packets: Vec<Vec<u8>> = bus
        .sent_to(UNIT_RX)
        .into_iter()
        .filter(|d| d[0] >> 4 <= 3)
        .collect();
    let heads: Vec<u8> = packets.iter().map(|p| p[0]).collect();
    // 2: more follow; 0: block full, acknowledge; 1: the last one.
    assert_eq!(heads, vec![0x20, 0x01, 0x22, 0x13]);
    assert_eq!(&packets[0][1..3], &[0x00, 20]);

    // The echo comes back in four packets too, the third and the last want
    // an acknowledgement from us.
    let answer = tp.receive_message(1000).expect("answer");
    assert_eq!(answer[0], 0x71);
    assert_eq!(&answer[1..], &request[1..]);
    let acks: Vec<u8> = bus
        .sent_to(UNIT_RX)
        .into_iter()
        .filter(|d| d[0] >> 4 == 0xB)
        .map(|d| d[0])
        .collect();
    assert_eq!(acks, vec![0xB3, 0xB4]);

    // Counting goes on across messages and wraps after 15.
    for _ in 0..6 {
        tp.send_message(&request).unwrap();
        assert_eq!(tp.receive_message(1000).unwrap()[0], 0x71);
    }
}

#[test]
fn tp20_a_missing_acknowledgement_or_answer_ends_in_an_error() {
    let mut car = Car::with_engine();
    car.no_acks = true;
    let bus = FakeBus::new(car);
    let mut tp = bus.tp20();
    tp.open_channel(0x01).unwrap();
    let started = Instant::now();
    let error = tp.send_message(&[0x10, 0x89]).unwrap_err();
    assert!(error.contains("bestätigt"), "{error}");
    // T1 is 100 ms.
    assert!(started.elapsed() >= Duration::from_millis(90));

    bus.car().no_acks = false;
    // No request, no answer.
    let error = tp.receive_message(50).unwrap_err();
    assert!(error.contains("antwortet nicht"), "{error}");
    assert!(tp.send_message(&[]).is_err());

    tp.close_channel();
    assert!(tp.send_message(&[0x10, 0x89]).is_err());
}

#[test]
fn tp20_the_channel_test_keeps_the_channel_open() {
    let mut car = Car::with_engine();
    // Wide margins: a slow CI machine can oversleep a short pause by a lot.
    car.idle_limit = Some(Duration::from_millis(400));
    let bus = FakeBus::new(car);
    let mut tp = bus.tp20();

    // Left alone, the unit forgets the channel.
    tp.open_channel(0x01).unwrap();
    std::thread::sleep(Duration::from_millis(600));
    tp.send_message(&[0x3E, 0x01]).unwrap_err();

    // With a channel test every 60 ms it stays.
    tp.open_channel(0x01).unwrap();
    for _ in 0..5 {
        std::thread::sleep(Duration::from_millis(60));
        tp.keep_alive().expect("unit answers A1");
        assert!(tp.idle_ms().unwrap() < 50);
    }
    tp.send_message(&[0x3E, 0x01]).unwrap();
    assert_eq!(tp.receive_message(1000).unwrap(), vec![0x7E]);
    assert!(bus.sent_to(UNIT_RX).iter().filter(|d| d[0] == 0xA3).count() >= 5);

    // A unit that no longer answers the test is gone.
    bus.car().no_channel_test = true;
    assert!(tp.keep_alive().is_err());
    assert!(!tp.channel_open());
}

#[test]
fn tp20_disconnect_from_either_side() {
    let bus = FakeBus::new(Car::with_engine());
    let mut tp = bus.tp20();
    tp.open_channel(0x01).unwrap();
    tp.close_channel();
    assert!(!tp.channel_open());
    assert_eq!(bus.sent_to(UNIT_RX).last(), Some(&vec![0xA8]));
    assert!(bus.car().open.is_none());

    // The unit hangs up instead of answering.
    tp.open_channel(0x01).unwrap();
    bus.car().hang_up_next = true;
    tp.send_message(&[0x21, 0x01]).unwrap();
    let error = tp.receive_message(1000).unwrap_err();
    assert!(error.contains("geschlossen"), "{error}");
    assert!(!tp.channel_open());

    // Dropping closes an open channel.
    tp.open_channel(0x01).unwrap();
    drop(tp);
    assert!(bus.car().open.is_none());
}

#[test]
fn tp20_kwp2000_identification_faults_groups_and_basic_settings() {
    let bus = FakeBus::new(Car::with_engine());
    let mut unit = VagTp20::new(bus.tp20(), None);
    unit.connect(Ecu::Engine).expect("connects");
    assert!(unit.connected());
    assert_eq!(unit.protocol(), KLineProtocol::Kwp2000);
    assert_eq!(unit.protocol_name(), "KWP2000 (TP 2.0)");
    assert_eq!(
        unit.identification(),
        vec!["4F0907401A  3.2l V6 FSI     0030"]
    );
    assert_eq!(bus.car().sessions, vec![session::DIAGNOSTICS]);

    let faults = unit.read_faults().expect("faults");
    assert_eq!(faults.len(), 2);
    assert_eq!(faults[0].code, 16486);
    assert!(!faults[0].sporadic);
    assert_eq!(faults[1].code, 561);
    assert!(faults[1].sporadic);

    unit.clear_faults().expect("cleared");
    assert!(unit.read_faults().unwrap().is_empty());

    // Response pending first, then the values.
    bus.car().pending_once = true;
    let values = unit.read_group(1).expect("values");
    assert_eq!(values.len(), 4);
    assert!(
        (values[0].value - 800.0).abs() < 0.01,
        "{}",
        values[0].value
    );
    assert!((values[1].value - 90.0).abs() < 0.01, "{}", values[1].value);

    // No other session, whoever asks for it.
    assert!(unit.basic_setting(1).is_err());
    for mode in (0..=0xFF).filter(|&mode| mode != session::DIAGNOSTICS) {
        assert!(unit.request(&[0x10, mode]).is_err(), "{mode:02X}");
    }
    assert_eq!(bus.car().sessions, vec![session::DIAGNOSTICS]);

    unit.keep_alive().expect("channel test and tester present");
    assert!(unit.read_adaptation(1).is_err());
    assert!(unit.actuator_test().is_err());

    unit.disconnect();
    assert!(!unit.connected());
    assert!(unit.read_faults().is_err());
    assert!(bus.car().open.is_none());

    // The next unit on the same link: absent units fail cleanly.
    assert!(unit.connect(Ecu::Abs).is_err());
    assert!(!unit.connected());
    unit.connect(Ecu::Engine).expect("again");
}

#[test]
fn tp20_shares_the_interface_with_the_elm_front_end() {
    let bus = FakeBus::new(Car::with_engine());
    let elm = CanElm::new(Box::new(bus.clone()), "fake", 500000);
    let mut unit = VagTp20::new(Tp20::new(Box::new(elm.shared_link())), None);
    unit.connect(Ecu::Engine)
        .expect("connects through the shared link");
    assert_eq!(unit.read_faults().unwrap().len(), 2);
    drop(elm);
    // The interface stays open for TP 2.0 as long as it holds it.
    assert_eq!(unit.read_faults().unwrap().len(), 2);
}

// ---------------------------------------------------------------------------
// The same through an ELM327 or STN adapter in the user protocol B
// ---------------------------------------------------------------------------

/// What the simulated adapter was told, shared with the test.
#[derive(Default)]
struct Adapter {
    /// Commands and frames, in order.
    lines: Vec<String>,
    /// Characters that ended the listening.
    stops: Vec<u8>,
    /// Frames that came while nobody listened: gone, as on a real adapter.
    missed: usize,
}

type Answers = Box<dyn FnMut(&CanFrame) -> Vec<CanFrame> + Send>;

/// The serial side of an ELM327: prompt, echo of the state it is in, and the
/// habit of dropping what it does while it listens as soon as a character
/// comes in. A lone carriage return repeats the last line.
struct FakeElm {
    seen: Arc<Mutex<Adapter>>,
    /// The bus: what comes back for a frame.
    answers: Answers,
    /// So long after the frame the answers come.
    delay: Duration,
    /// How long the adapter listens after a frame (ATST).
    window: Duration,
    stn: bool,
    user_protocol: bool,
    /// It has no command to listen and says so at once.
    deaf: bool,
    input: String,
    last: String,
    out: Vec<u8>,
    header: u32,
    /// Pass filters: pattern, mask. ATCF and ATCM set the first one.
    filters: Vec<(u32, u32)>,
    /// The frames of the drivetrain go over the same bus, and the port is an
    /// FTDI chip: it hands over 4 KB, or what is there once it is quiet.
    crowded: Option<Instant>,
    held_since: Instant,
    bus: VecDeque<(Instant, CanFrame)>,
    /// Listening since, and until when (monitoring has no end).
    listening: Option<Option<Instant>>,
    got_any: bool,
}

impl FakeElm {
    fn new(answers: Answers) -> (Self, Arc<Mutex<Adapter>>) {
        let seen: Arc<Mutex<Adapter>> = Arc::default();
        let elm = Self {
            seen: seen.clone(),
            answers,
            delay: Duration::ZERO,
            window: Duration::from_millis(1000),
            stn: false,
            user_protocol: true,
            deaf: false,
            input: String::new(),
            last: String::new(),
            out: Vec::new(),
            header: 0x7DF,
            filters: vec![(0, 0)],
            crowded: None,
            held_since: Instant::now(),
            bus: VecDeque::new(),
            listening: None,
            got_any: false,
        };
        (elm, seen)
    }

    /// In front of the simulated car.
    fn on(bus: &FakeBus) -> (Self, Arc<Mutex<Adapter>>) {
        let bus = bus.clone();
        Self::new(Box::new(move |frame| {
            let mut car = bus.car();
            car.heard(frame);
            car.out.drain(..).collect()
        }))
    }

    fn passes(&self, id: u32) -> bool {
        self.filters
            .iter()
            .any(|(pattern, mask)| id & mask == pattern & mask)
    }

    fn say(&mut self, text: &str) {
        self.out.extend_from_slice(text.as_bytes());
        self.out.extend_from_slice(b"\r\r>");
    }

    /// Frames that have arrived by now: printed while listening, else lost.
    fn deliver(&mut self) {
        while let Some(at) = self.crowded.filter(|at| *at <= Instant::now()) {
            self.crowded = Some(at + Duration::from_millis(2));
            let id = [0x280, 0x288, 0x320, 0x380][self.bus.len() % 4];
            if self.listening.is_some() && self.passes(id) {
                let line = format!("{id:03X} 8 00 4C 00 28 88 00 00 00 \r");
                self.out.extend_from_slice(line.as_bytes());
                self.held_since = Instant::now();
            }
        }
        while self
            .bus
            .front()
            .is_some_and(|(at, _)| *at <= Instant::now())
        {
            let (_, frame) = self.bus.pop_front().unwrap();
            if !self.passes(frame.id) {
                continue;
            }
            if self.listening.is_none() {
                self.seen.lock().unwrap().missed += 1;
                continue;
            }
            self.got_any = true;
            let bytes: Vec<String> = frame.data.iter().map(|b| format!("{b:02X}")).collect();
            let line = format!(
                "{:03X} {} {} \r",
                frame.id,
                frame.data.len(),
                bytes.join(" ")
            );
            self.out.extend_from_slice(line.as_bytes());
            if let Some(Some(until)) = self.listening.as_mut() {
                *until = Instant::now() + self.window;
            }
        }
        if let Some(Some(until)) = self.listening
            && until <= Instant::now()
        {
            self.listening = None;
            let text = if self.got_any { "" } else { "NO DATA" };
            self.say(text);
        }
    }

    fn run(&mut self, line: String) {
        self.last = line.clone();
        self.seen.lock().unwrap().lines.push(line.clone());
        let hex = |text: &str| u32::from_str_radix(text, 16).unwrap();
        if line.chars().all(|c| c.is_ascii_hexdigit()) && !line.is_empty() {
            assert!(line.len().is_multiple_of(2), "no answer count: {line}");
            let data = line
                .as_bytes()
                .chunks(2)
                .map(|pair| hex(std::str::from_utf8(pair).unwrap()) as u8)
                .collect();
            let frame = CanFrame {
                id: self.header,
                extended: false,
                data,
            };
            let at = Instant::now() + self.delay;
            let answers = (self.answers)(&frame);
            self.bus.extend(answers.into_iter().map(|f| (at, f)));
            self.got_any = false;
            self.listening = Some(Some(Instant::now() + self.window));
            return;
        }
        match line.as_str() {
            "ATZ" => return self.say("\r\rELM327 v1.5"),
            "STI" if self.stn => return self.say("STN1170 v4.2.0"),
            "ATMA" if self.deaf => return self.say("?"),
            "ATMA" if !self.stn => {
                self.listening = Some(None);
                return;
            }
            "STM" if self.stn => {
                self.listening = Some(None);
                return;
            }
            "ATPBC001" if !self.user_protocol => return self.say("?"),
            _ => {}
        }
        if let Some(id) = line.strip_prefix("ATSH") {
            self.header = hex(id);
        } else if let Some(id) = line.strip_prefix("ATCF") {
            self.filters[0].0 = hex(id);
        } else if let Some(mask) = line.strip_prefix("ATCM") {
            self.filters[0].1 = hex(mask);
        } else if let Some(filter) = line.strip_prefix("STFPA").filter(|_| self.stn) {
            let (pattern, mask) = filter.split_once(',').unwrap();
            self.filters.retain(|&(_, mask)| mask != 0);
            self.filters.push((hex(pattern), hex(mask)));
        } else if line == "STFPC" && self.stn {
            self.filters.clear();
        } else if !line.starts_with("AT") {
            return self.say("?");
        }
        self.say("OK");
    }
}

impl Transport for FakeElm {
    fn write(&mut self, data: &[u8]) -> bool {
        for &byte in data {
            self.deliver();
            if self.listening.take().is_some() {
                self.seen.lock().unwrap().stops.push(byte);
                self.say("STOPPED");
                continue;
            }
            match byte {
                b' ' => {}
                b'\r' => {
                    let line = std::mem::take(&mut self.input);
                    let line = if line.is_empty() {
                        self.last.clone()
                    } else {
                        line
                    };
                    self.run(line);
                }
                _ => self.input.push(byte as char),
            }
        }
        true
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        let end = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            self.deliver();
            let held = self.crowded.is_some()
                && self.listening.is_some()
                && self.out.len() < 4096
                && self.held_since.elapsed() < Duration::from_millis(16);
            if !self.out.is_empty() && !held {
                return std::mem::take(&mut self.out);
            }
            if Instant::now() >= end {
                return Vec::new();
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    fn flush_input(&mut self) {
        self.out.clear();
    }
    fn name(&self) -> String {
        "fake port".into()
    }
}

fn over_elm(elm: FakeElm) -> Tp20 {
    Tp20::new(Box::new(
        ElmCanLink::open(Box::new(elm), None).expect("raw CAN"),
    ))
}

#[test]
fn an_elm327_carries_tp20_in_user_protocol_b() {
    let bus = FakeBus::new(Car::with_engine());
    // Every third packet of the answers wants an acknowledgement.
    bus.car().units.get_mut(&0x01).unwrap().own_block = 3;
    let (elm, seen) = FakeElm::on(&bus);
    let mut vag = VagTp20::new(over_elm(elm), None);
    vag.connect(Ecu::Engine).expect("connects");
    assert!(
        vag.identification()[0].starts_with("4F0907401A"),
        "{:?}",
        vag.identification()
    );
    let faults = vag.read_faults().expect("faults");
    assert_eq!(
        faults.iter().map(|f| f.code).collect::<Vec<_>>(),
        [16486, 561]
    );
    assert_eq!(vag.read_group(3).expect("group").len(), 4);
    vag.keep_alive().expect("channel test");
    // Another unit that is not there.
    assert!(vag.connect(Ecu::Abs).is_err());
    drop(vag);

    let seen = seen.lock().unwrap();
    let at = |line: &str| {
        seen.lines
            .iter()
            .position(|l| l == line)
            .unwrap_or_else(|| panic!("{line} in {:?}", seen.lines))
    };
    assert!(at("ATPBC001") < at("ATSPB"));
    assert!(at("ATSPB") < at("ATSH200"));
    assert!(at("ATCM600") < at("ATSH200"));
    assert_eq!(seen.lines[at("ATSH200") + 1], "01C00010000301");
    // Only ever ended with a space, so no frame went out twice.
    assert!(seen.stops.iter().all(|&b| b == b' '), "{:?}", seen.stops);
    assert_eq!(seen.missed, 0);
    // The adapter searches its protocol again afterwards.
    assert_eq!(seen.lines.last().map(String::as_str), Some("ATSP0"));
}

#[test]
fn an_answer_after_the_listening_time_is_heard_by_monitoring() {
    for stn in [false, true] {
        let bus = FakeBus::new(Car::with_engine());
        let (mut elm, seen) = FakeElm::on(&bus);
        elm.stn = stn;
        elm.delay = Duration::from_millis(60);
        elm.window = Duration::from_millis(25);
        let mut vag = VagTp20::new(over_elm(elm), None);
        vag.connect(Ecu::Engine).expect("connects");
        assert_eq!(vag.read_faults().expect("faults").len(), 2);
        drop(vag);
        let seen = seen.lock().unwrap();
        let has = |line: &str| seen.lines.iter().any(|l| l == line);
        assert_eq!(has("STM"), stn);
        assert_eq!(has("STFPA0200,0600"), stn);
        assert_eq!(has("ATMA"), !stn);
        assert_eq!(seen.missed, 0);
    }
}

#[test]
fn the_frames_of_the_drivetrain_do_not_hold_back_the_answers() {
    // An Audi A4 B7: the engine answered at once, but with everything from
    // 200 to 3FF let through its answers arrived half a second late.
    for stn in [false, true] {
        let bus = FakeBus::new(Car::with_engine());
        let (mut elm, seen) = FakeElm::on(&bus);
        elm.stn = stn;
        elm.crowded = Some(Instant::now());
        let mut vag = VagTp20::new(over_elm(elm), None);
        vag.connect(Ecu::Engine).expect("connects");
        assert_eq!(vag.read_faults().expect("faults").len(), 2);
        drop(vag);
        let seen = seen.lock().unwrap();
        let has = |line: &str| seen.lines.iter().any(|l| l == line);
        assert_eq!(has("STFPA0201,07FF") && has("STFPA0300,07FF"), stn);
        assert_eq!(has("ATCF200") && has("ATCM6FE"), !stn);
    }
}

#[test]
fn an_adapter_that_cannot_listen_is_not_asked_without_a_pause() {
    let (mut elm, seen) = FakeElm::new(Box::new(|_| Vec::new()));
    elm.deaf = true;
    elm.window = Duration::from_millis(10);
    let mut link = ElmCanLink::open(Box::new(elm), None).expect("raw CAN");
    let frame = CanFrame {
        id: 0x200,
        extended: false,
        data: vec![1, 0xC0, 0, 0x10, 0, 3, 1],
    };
    assert!(link.send(&frame));
    let began = Instant::now();
    assert_eq!(link.receive(300), None);
    // Nor does it give up early: the answer may still come.
    assert!(began.elapsed() >= Duration::from_millis(295));
    drop(link);
    let lines = seen.lock().unwrap().lines.clone();
    let asked = lines.iter().filter(|l| *l == "ATMA").count();
    assert!((1..=10).contains(&asked), "asked {asked} times");
}

#[test]
fn an_adapter_without_the_user_protocol_is_refused() {
    let (mut elm, _) = FakeElm::new(Box::new(|_| Vec::new()));
    elm.user_protocol = false;
    let error = ElmCanLink::open(Box::new(elm), None)
        .err()
        .expect("refused");
    assert!(error.contains("ATPB"), "{error}");
}

#[test]
fn the_frames_of_the_audi_a4_b8_make_whole_messages() {
    // The measured exchange of issue 93 (Audi A4 B8 2009, vLinker FS), with
    // the parameters Caruspex sends: session start, then the fault memory.
    /// Id and data the tester sends, then what comes back.
    type Step = (u32, &'static [u8], &'static [&'static [u8]]);
    let steps: [Step; 6] = [
        (
            0x200,
            &[0x03, 0xC0, 0x00, 0x10, 0x00, 0x03, 0x01],
            &[&[0x00, 0xD0, 0x00, 0x03, 0xA3, 0x04, 0x01]],
        ),
        (
            0x4A3,
            &[0xA0, 0x0F, 0x8A, 0xFF, 0x32, 0xFF],
            &[&[0xA1, 0x0F, 0x8A, 0xFF, 0x4A, 0xFF]],
        ),
        (
            0x4A3,
            &[0x10, 0x00, 0x02, 0x10, 0x89],
            &[&[0xB1], &[0x10, 0x00, 0x02, 0x50, 0x89]],
        ),
        (0x4A3, &[0xB1], &[]),
        (
            0x4A3,
            &[0x11, 0x00, 0x04, 0x18, 0x02, 0xFF, 0x00],
            &[
                &[0xB2],
                &[0x21, 0x00, 0x08, 0x58, 0x02, 0x02, 0x14, 0x22],
                &[0x12, 0x05, 0x24, 0xED],
            ],
        ),
        (0x4A3, &[0xB3], &[]),
    ];
    let mut step = 0;
    let (elm, seen) = FakeElm::new(Box::new(move |frame| {
        let Some(&(id, data, answers)) = steps.get(step) else {
            return Vec::new(); // closing the channel
        };
        assert_eq!((frame.id, frame.data.as_slice()), (id, data), "step {step}");
        let from = if step == 0 { 0x203 } else { 0x300 };
        step += 1;
        answers
            .iter()
            .map(|data| CanFrame {
                id: from,
                extended: false,
                data: data.to_vec(),
            })
            .collect()
    }));
    let mut tp = over_elm(elm);
    tp.open_channel(0x03).expect("channel");
    assert_eq!(tp.channel_ids(), Some((0x4A3, 0x300)));
    tp.send_message(&[0x10, 0x89]).expect("acknowledged");
    assert_eq!(tp.receive_message(500).unwrap(), [0x50, 0x89]);
    tp.send_message(&[0x18, 0x02, 0xFF, 0x00])
        .expect("acknowledged");
    assert_eq!(
        tp.receive_message(500).unwrap(),
        [0x58, 0x02, 0x02, 0x14, 0x22, 0x05, 0x24, 0xED]
    );
    drop(tp);
    assert_eq!(seen.lock().unwrap().missed, 0);
}

// ---------------------------------------------------------------------------
// Answers with packets out of order
// ---------------------------------------------------------------------------

/// A unit that answers any request with the given packets as they are,
/// sequence numbers and all; what the tester sends is kept.
struct Scripted {
    answer: Vec<Vec<u8>>,
    out: VecDeque<CanFrame>,
    heard: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Scripted {
    fn tp20(answer: Vec<Vec<u8>>) -> (Tp20, Arc<Mutex<Vec<Vec<u8>>>>) {
        let heard = Arc::default();
        let unit = Scripted {
            answer,
            out: VecDeque::new(),
            heard: Arc::clone(&heard),
        };
        (Tp20::new(Box::new(unit)), heard)
    }
}

impl CanLink for Scripted {
    fn send(&mut self, f: &CanFrame) -> bool {
        let raw = |data: &[u8]| CanFrame {
            id: 0x300,
            extended: false,
            data: data.to_vec(),
        };
        match (f.id, f.data[0]) {
            (0x200, _) => self.out.push_back(CanFrame {
                id: 0x201,
                extended: false,
                data: vec![0x00, 0xD0, 0x00, 0x03, 0x40, 0x07, 0x01],
            }),
            (0x740, 0xA0) => self
                .out
                .push_back(raw(&[0xA1, 0x0F, 0x8A, 0xFF, 0x32, 0xFF])),
            (0x740, first) if first >> 4 == 1 => {
                self.out.push_back(raw(&[0xB0 | ((first + 1) & 0x0F)]));
                self.out.extend(self.answer.iter().map(|p| raw(p)));
            }
            (0x740, _) => self.heard.lock().unwrap().push(f.data.clone()),
            _ => {}
        }
        true
    }
    fn receive(&mut self, _timeout_ms: u64) -> Option<CanFrame> {
        self.out.pop_front()
    }
    fn name(&self) -> String {
        "scripted".into()
    }
}

/// The packets of `message` (with its length in front), numbered from 0;
/// `kinds` gives the kind of each packet.
fn packets(message: &[u8], kinds: &[u8]) -> Vec<Vec<u8>> {
    let mut data = (message.len() as u16).to_be_bytes().to_vec();
    data.extend_from_slice(message);
    data.chunks(7)
        .zip(kinds)
        .enumerate()
        .map(|(n, (chunk, kind))| {
            let mut p = vec![(kind << 4) | (n as u8 & 0x0F)];
            p.extend_from_slice(chunk);
            p
        })
        .collect()
}

#[test]
fn tp20_a_packet_sent_twice_is_taken_once() {
    // 5A 9B and 18 bytes: four packets; the second wants an acknowledgement
    // and comes again, as after an acknowledgement that came late.
    let mut message = vec![0x5A, 0x9B];
    message.extend(1u8..=18);
    let mut answer = packets(&message, &[0x2, 0x0, 0x2, 0x1]);
    answer.insert(2, answer[1].clone());
    let (mut tp, heard) = Scripted::tp20(answer);
    tp.open_channel(0x01).unwrap();
    tp.send_message(&[0x1A, 0x9B]).unwrap();
    assert_eq!(tp.receive_message(1000).unwrap(), message);
    // The repeat is acknowledged with the packet we still wait for.
    assert_eq!(*heard.lock().unwrap(), [vec![0xB2], vec![0xB2], vec![0xB4]]);
}

#[test]
fn an_answer_that_is_still_to_come_is_waited_for() {
    // What the engine unit of an Audi A4 B7 sent: first 7F 1A 78, with the
    // top bit of the length set, then the identification (cut short here).
    let answer = vec![
        vec![0x10, 0x80, 0x03, 0x7F, 0x1A, 0x78],
        vec![0x21, 0x00, 0x0E, 0x5A, 0x9B, 0x30, 0x33, 0x47],
        vec![0x22, 0x39, 0x30, 0x36, 0x30, 0x31, 0x36, 0x4B],
        vec![0x13, 0x4E, 0x20],
    ];
    let (mut tp, _) = Scripted::tp20(answer);
    tp.open_channel(0x01).unwrap();
    tp.send_message(&[0x1A, 0x9B]).unwrap();
    assert_eq!(tp.receive_message(1000).unwrap(), [0x7F, 0x1A, 0x78]);
    let identification = tp.receive_message(1000).unwrap();
    assert_eq!(&identification[2..], b"03G906016KN ");
}

#[test]
fn tp20_more_packets_than_the_length_says_is_an_error() {
    // The length says 4 bytes, 20 packets more follow before the last one.
    let mut answer = packets(&[0x5A, 0x9B, 0x01, 0x02], &[0x2]);
    answer.extend((1..=20u8).map(|n| vec![0x20 | (n & 0x0F), 1, 2, 3, 4, 5, 6, 7]));
    answer.push(vec![0x10 | (21 & 0x0F), 8]);
    let (mut tp, _) = Scripted::tp20(answer);
    tp.open_channel(0x01).unwrap();
    tp.send_message(&[0x1A, 0x9B]).unwrap();
    let error = tp.receive_message(1000).unwrap_err();
    assert!(
        error.contains("unmögliche Länge") || error.contains("impossible length"),
        "{error}"
    );
}
