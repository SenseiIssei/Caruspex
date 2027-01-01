//! The baud rate after the wake-up address (issue 69): a unit that answers
//! at 10400 baud sends a garbled sync byte at 9600; the session then tries
//! the other rate and keeps it per address. Units that count themselves as
//! connected after the garbled answer and do not hear the next address for a
//! while (MK60 ABS, issue 72) are simulated too.

mod common;

use std::sync::{Arc, Mutex};

use caruspex_link::timing::{sleep_ms, use_virtual_clock, virtual_now_us};
use caruspex_link::{ByteStream, LineParity};
use caruspex_protocols::kwp1281::{Ecu, KLineLog};
use caruspex_protocols::kwp2000::KLineProtocol;
use caruspex_protocols::vag_kline::{VagDiagnosis, VagKLine, second_round_baud};
use common::fake_ecu::FakeEcu;
use common::fake_ecu2000::FakeEcu2000;
use common::german;

/// A K-line in front of the fake unit that only works at the baud rate the
/// woken address wants; at any other rate the sync byte comes garbled and
/// the rest is lost.
struct BaudLine {
    inner: FakeEcu,
    baud: u32,
    /// (address, baud rate); every other address wants 9600.
    wants: Vec<(u8, u32)>,
    garbled: Option<u8>,
    dead: bool,
    switches: Vec<u32>,
}

/// What a line at `heard` makes of the sync byte 0x55 sent at `sent` baud,
/// sampled in the middle of its bits as a UART does it.
fn garbled_sync(sent: u32, heard: u32) -> u8 {
    let frame = [0, 1, 0, 1, 0, 1, 0, 1, 0, 1]; // start, 0x55 LSB first, stop
    (0..8).fold(0, |byte, bit| {
        let at = f64::from(2 * bit + 3) / 2.0 * f64::from(sent) / f64::from(heard);
        byte | (frame.get(at as usize).copied().unwrap_or(1) << bit)
    })
}

impl BaudLine {
    fn new(wants: &[(u8, u32)]) -> Self {
        Self {
            inner: FakeEcu::default(),
            baud: 9600,
            wants: wants.to_vec(),
            garbled: None,
            dead: false,
            switches: Vec::new(),
        }
    }
}

impl ByteStream for BaudLine {
    fn write_byte(&mut self, value: u8) -> bool {
        !self.dead && self.inner.write_byte(value)
    }
    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        if let Some(byte) = self.garbled.take() {
            self.dead = true;
            return Some(byte);
        }
        if self.dead {
            return None;
        }
        self.inner.read_byte(timeout_ms)
    }
    fn slow_init(&mut self, address: u8) -> bool {
        let wanted = self
            .wants
            .iter()
            .find(|(a, _)| *a == address)
            .map_or(9600, |(_, b)| *b);
        self.garbled = (self.baud != wanted).then(|| garbled_sync(wanted, self.baud));
        self.dead = false;
        self.inner.slow_init(address)
    }
    fn set_line(&mut self, baud: u32, parity: LineParity) -> bool {
        assert_eq!(parity, LineParity::None);
        self.baud = baud;
        self.switches.push(baud);
        true
    }
}

#[test]
fn a_garbled_sync_byte_brings_a_second_try_at_10400() {
    let _lang = german();
    let mut line = VagKLine::new(BaudLine::new(&[(0x01, 10400)]), None);
    line.set_baud_fallback(true);
    line.connect(Ecu::Engine).expect("connects at 10400");
    assert!(line.connected());
    assert_eq!(line.stream().switches, vec![9600, 10400]);
    assert_eq!(line.baud_of(Ecu::Engine), Some(10400));
}

/// Issue 136: the Climatronic of the Audi TT 8N and A6 C5 talks at 4800
/// baud. Its sync byte came as 66 at 9600 baud and as C6 at 10400. The bit
/// times say the same (at 10400 bit 5 is sampled right on an edge, so it may
/// be E6 too), and the two usual rates make nothing like it of each other. So 4800 is tried because of that byte, whatever the address.
#[test]
fn a_sync_byte_of_double_length_brings_4800_baud() {
    let _lang = german();
    let _clock = VirtualClock::start();
    assert_eq!(garbled_sync(4800, 9600), 0x66);
    assert_eq!(garbled_sync(4800, 10400) & !0x20, 0xC6);
    for (sent, heard) in [(9600, 10400), (10400, 9600)] {
        assert!(![0x66, 0x06, 0xC6, 0xE6].contains(&garbled_sync(sent, heard)));
    }

    let climate = Ecu::from_address(0x08);
    let mut line = VagKLine::new(BaudLine::new(&[(0x08, 4800), (0x03, 4800)]), None);
    line.set_baud_fallback(true);
    line.connect(climate).expect("connects at 4800");
    assert_eq!(line.baud_of(climate), Some(4800));
    line.disconnect();
    // Straight there the next time.
    line.connect(climate).expect("connects again");
    assert_eq!(line.stream().switches, vec![9600, 4800, 4800]);
    line.disconnect();
    // The ABS starts at 10400 and gets there as well.
    line.connect(Ecu::Abs).expect("connects at 4800");
    assert_eq!(line.stream().switches[3..], [10400, 4800]);
}

#[test]
fn the_rate_is_kept_per_address() {
    // Audi TT 8N: engine at 10400, central locking at 9600.
    let _lang = german();
    let mut line = VagKLine::new(BaudLine::new(&[(0x01, 10400)]), None);
    line.set_baud_fallback(true);
    line.connect(Ecu::Engine).expect("engine");
    line.disconnect();
    line.connect(Ecu::from_address(0x35))
        .expect("central locking");
    line.disconnect();
    line.connect(Ecu::Engine).expect("engine again");
    // The second engine wake-up goes straight to 10400.
    assert_eq!(line.stream().switches, vec![9600, 10400, 9600, 10400]);
    assert_eq!(line.baud_of(Ecu::from_address(0x35)), Some(9600));
}

#[test]
fn without_the_fallback_one_wake_up_is_all() {
    // The guided first test steers the rate itself.
    let _lang = german();
    let mut line = VagKLine::new(BaudLine::new(&[(0x01, 10400)]), None);
    let error = line.connect(Ecu::Engine).expect_err("garbled");
    assert!(error.contains("B5"), "{error}");
    assert!(line.stream().switches.is_empty());
}

/// The simulated clock of this thread, so the rests between two wake-ups
/// cost no real time.
struct VirtualClock;

impl VirtualClock {
    fn start() -> Self {
        use_virtual_clock(true);
        Self
    }
}

impl Drop for VirtualClock {
    fn drop(&mut self) {
        use_virtual_clock(false);
    }
}

/// The Climatronic of the Audi A6 C5 from issue 69 at 4800 baud. Of its
/// texts only the "4B0820" is known, the rest is made up.
fn climatronic(repeated_starts: &[usize]) -> BaudLine {
    let mut line = BaudLine::new(&[(0x08, 4800)]);
    line.inner = FakeEcu::with_identification(&["4B0820043A  ", "KLIMAVOLL   "]);
    line.inner.repeated_starts = repeated_starts.iter().copied().collect();
    line
}

/// Issue 69: the Climatronic of the Audi A6 C5 sometimes breaks a block off
/// after length and counter and starts it anew. Taken as one block, the
/// bytes gave the three errors of the reports: "Block end missing, got 05"
/// (third block, one repeat), "got 01" (first block, seven or more) and
/// "got 30" (first block, three repeats before F6 "4B0820").
#[test]
fn a_repeated_block_start_does_not_shift_the_block() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let cases: [(&[usize], &[u8]); 3] = [
        (&[0, 0, 1], &[0x03, 0x05, 0x03, 0x05, 0x09, 0x03]),
        (
            &[7],
            &[
                0x0F, 0x01, 0x0F, 0x01, 0x0F, 0x01, 0x0F, 0x01, 0x0F, 0x01, 0x0F, 0x01, 0x0F, 0x01,
                0x0F, 0x01, 0xF6,
            ],
        ),
        (
            &[3],
            &[
                0x0F, 0x01, 0x0F, 0x01, 0x0F, 0x01, 0x0F, 0x01, 0xF6, 0x34, 0x42, 0x30, 0x38, 0x32,
                0x30, 0x30,
            ],
        ),
    ];
    let climate = Ecu::from_address(0x08);
    for (repeats, wire) in cases {
        let mut line = VagKLine::new(climatronic(repeats), None);
        line.set_baud_fallback(true);
        line.connect(climate)
            .unwrap_or_else(|error| panic!("{repeats:?}: {error}"));
        assert_eq!(line.identification(), ["4B0820043A  ", "KLIMAVOLL   "]);
        let sent = &line.stream().inner.sent;
        assert!(sent.windows(wire.len()).any(|w| w == wire), "{sent:02X?}");
        // The session goes on in step.
        assert_eq!(line.read_faults().expect("faults").len(), 2);
        assert_eq!(line.read_group(1).expect("group").len(), 4);
    }
}

/// The second block of a session has the counter 03, the byte that also
/// ends a block: `03 03 03 03` must not pass for a whole block. And a
/// repeat is fine in an answer to a request, too.
#[test]
fn a_repeated_block_start_with_the_counter_03_is_no_block_end() {
    let _lang = german();
    let mut unit = FakeEcu::with_identification(&["4B0820043A  "]);
    unit.repeated_starts = [0, 2, 1, 5].into();
    let mut line = VagKLine::new(unit, None);
    line.connect(Ecu::from_address(0x08)).expect("connects");
    assert_eq!(line.identification(), ["4B0820043A  "]);
    assert_eq!(line.read_faults().expect("faults").len(), 2);
    assert_eq!(line.read_group(1).expect("group").len(), 4);
}

/// A unit that never gets past the start of a block ends the session with
/// an error that says so, after a bounded number of repeats.
#[test]
fn a_block_that_only_ever_starts_ends_the_session() {
    let _lang = german();
    let mut unit = FakeEcu::default();
    unit.repeated_starts = [10_000].into();
    let mut line = VagKLine::new(unit, None);
    let error = line.connect(Ecu::from_address(0x08)).expect_err("no block");
    assert!(error.contains("von vorn"), "{error}");
    assert!(!line.connected());
    assert!(line.stream().sent.len() < 100);
}

/// A KWP2000 unit as the MK60 ABS of the Audi TT 8N behaves in issue 72:
/// woken at 9600 baud its sync byte reads B5, and from then on it counts
/// itself as connected and is deaf to another address until the line has
/// been quiet for five seconds (P3max).
struct BusyUnit {
    inner: FakeEcu2000,
    baud: u32,
    wants: u32,
    garbled: bool,
    awake: bool,
    busy_until_us: u64,
    /// Baud rate and whether the unit heard the address, per wake-up.
    wakes: Vec<(u32, bool)>,
}

const P3_MAX_US: u64 = 5_000_000;

impl BusyUnit {
    fn new(wants: u32) -> Self {
        let mut inner = FakeEcu2000::default();
        inner.key_bytes = (0x6B, 0x8F);
        Self {
            inner,
            baud: 9600,
            wants,
            garbled: false,
            awake: false,
            busy_until_us: 0,
            wakes: Vec::new(),
        }
    }

    fn mk60() -> Self {
        let mut unit = Self::new(10400);
        unit.inner.header_address = Some(0x28);
        unit
    }
}

impl ByteStream for BusyUnit {
    fn write_byte(&mut self, value: u8) -> bool {
        self.awake && self.inner.write_byte(value)
    }
    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        if self.garbled {
            self.garbled = false;
            self.awake = false;
            return Some(0xB5); // 0x55 at 10400 baud as this cable hears it
        }
        let byte = self
            .awake
            .then(|| self.inner.read_byte(timeout_ms))
            .flatten();
        if byte.is_none() {
            sleep_ms(timeout_ms);
        }
        byte
    }
    fn slow_init(&mut self, address: u8) -> bool {
        sleep_ms(350);
        let heard = virtual_now_us().expect("virtual clock") >= self.busy_until_us;
        sleep_ms(2000);
        self.wakes.push((self.baud, heard));
        self.awake = heard;
        self.garbled = heard && self.baud != self.wants;
        if heard {
            self.busy_until_us = virtual_now_us().expect("virtual clock") + P3_MAX_US;
        }
        self.inner.slow_init(address)
    }
    fn set_line(&mut self, baud: u32, _parity: LineParity) -> bool {
        self.baud = baud;
        true
    }
}

#[test]
fn the_mk60_abs_is_woken_at_10400_right_away() {
    // Issues 69 and 72: at 9600 first, the search never found it.
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = VagKLine::new(BusyUnit::mk60(), None);
    line.set_baud_fallback(true);
    line.connect(Ecu::Abs).expect("connects");
    assert_eq!(line.protocol(), KLineProtocol::Kwp2000);
    assert_eq!(line.stream().wakes, vec![(10400, true)]);
    assert_eq!(line.baud_of(Ecu::Abs), Some(10400));
    assert_eq!(line.read_faults().expect("faults").len(), 2);
}

#[test]
fn an_abs_at_9600_is_still_found() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = VagKLine::new(BaudLine::new(&[]), None);
    line.set_baud_fallback(true);
    line.connect(Ecu::Abs).expect("connects at 9600");
    assert_eq!(line.stream().switches, vec![10400, 9600]);
    assert_eq!(line.baud_of(Ecu::Abs), Some(9600));
}

#[test]
fn a_unit_that_is_deaf_after_a_garbled_answer_gets_a_longer_rest() {
    // The same behaviour at an address whose usual rate is the wrong one:
    // the second address comes while the unit still counts itself as
    // connected, the third one after it gave up.
    let _lang = german();
    let _clock = VirtualClock::start();
    let lines: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = lines.clone();
    let log: KLineLog = Arc::new(move |line: &str| sink.lock().unwrap().push(line.to_string()));
    let mut line = VagKLine::new(BusyUnit::new(10400), Some(log));
    line.set_baud_fallback(true);
    line.connect(Ecu::Gearbox).expect("connects");
    assert_eq!(
        line.stream().wakes,
        vec![(9600, true), (10400, false), (10400, true)]
    );
    assert_eq!(line.baud_of(Ecu::Gearbox), Some(10400));
    let heard = lines.lock().unwrap().clone();
    assert!(heard[0].contains("B5"), "{heard:?}");
    // Silence is called silence, not "got 00".
    assert!(heard[1].contains("antwortet nicht"), "{heard:?}");

    // Next time straight at the rate that worked.
    line.disconnect();
    sleep_ms(6000);
    line.connect(Ecu::Gearbox).expect("connects again");
    assert_eq!(line.stream().wakes.len(), 4);
}

#[test]
fn a_silent_unit_gets_one_wake_up() {
    // Not fitted: no second rate, no long rest, the search stays quick.
    let _lang = german();
    let _clock = VirtualClock::start();
    for ecu in [Ecu::Engine, Ecu::Abs] {
        let mut unit = BusyUnit::new(10400);
        unit.busy_until_us = u64::MAX;
        let mut line = VagKLine::new(unit, None);
        line.set_baud_fallback(true);
        let error = line.connect(ecu).expect_err("nobody there");
        assert!(error.contains("antwortet nicht"), "{error}");
        assert_eq!(line.stream().wakes.len(), 1);
    }
}

#[test]
fn a_unit_that_never_comes_back_is_reported_with_its_garbled_byte() {
    let _lang = german();
    let _clock = VirtualClock::start();
    // Wants a rate nobody tries, so every answer is garbled.
    let mut line = VagKLine::new(BusyUnit::new(1200), None);
    line.set_baud_fallback(true);
    let error = line.connect(Ecu::Engine).expect_err("garbled");
    assert!(error.contains("B5"), "{error}");
    assert_eq!(line.stream().wakes.len(), 3);
}

/// A J2534 device: it does the wake-up itself, so a wrong rate looks like
/// silence.
struct DeviceInit(BaudLine);

impl ByteStream for DeviceInit {
    fn write_byte(&mut self, value: u8) -> bool {
        // The device keeps the echo of the simulated wire to itself.
        self.0.write_byte(value) && self.0.read_byte(0) == Some(value)
    }
    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        self.0.read_byte(timeout_ms)
    }
    fn slow_init(&mut self, address: u8) -> bool {
        self.0.slow_init(address) && self.0.garbled.is_none()
    }
    fn echoes_own_bytes(&self) -> bool {
        false
    }
    fn set_line(&mut self, baud: u32, parity: LineParity) -> bool {
        self.0.set_line(baud, parity)
    }
}

/// Issues 133 and 136 over a J2534 device: engine, ABS, airbag and
/// Climatronic of the Audi TT 8N are found although the device only says
/// that the unit stayed silent.
#[test]
fn a_device_that_wakes_by_itself_gets_the_other_rate_after_silence() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let wants = [(0x01, 10400), (0x03, 10400), (0x15, 10400), (0x08, 4800)];
    for (address, switches) in [
        (0x01, vec![9600, 10400]),
        (0x03, vec![10400]),
        (0x15, vec![9600, 10400]),
        (0x08, vec![9600, 4800]),
        (0x17, vec![9600]),
    ] {
        let mut line = VagKLine::new(DeviceInit(BaudLine::new(&wants)), None);
        line.set_baud_fallback(true);
        line.connect(Ecu::from_address(address)).expect("connects");
        assert_eq!(line.stream().0.switches, switches, "{address:02X}");
    }
    // An ABS at the usual rate is still found.
    let mut line = VagKLine::new(DeviceInit(BaudLine::new(&[])), None);
    line.set_baud_fallback(true);
    line.connect(Ecu::Abs).expect("connects at 9600");
    assert_eq!(line.stream().0.switches, vec![10400, 9600]);
}

/// A unit nobody hears costs a J2534 device two wake-ups, not three.
#[test]
fn a_device_that_wakes_by_itself_gives_up_after_two_tries() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = VagKLine::new(DeviceInit(BaudLine::new(&[(0x01, 1200)])), None);
    line.set_baud_fallback(true);
    let start = virtual_now_us().expect("virtual clock");
    assert!(line.connect(Ecu::Engine).is_err());
    assert_eq!(line.stream().0.switches, vec![9600, 10400]);
    let rest = virtual_now_us().expect("virtual clock") - start;
    assert!(rest < 3_000_000, "{rest} us of rest between the two");
}

/// A unit that answered is fitted, even if the start failed after that.
#[test]
fn a_failed_start_tells_a_silent_unit_from_one_that_answered() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = VagKLine::new(BusyUnit::new(1200), None);
    line.set_baud_fallback(true);
    assert!(VagDiagnosis::connect(&mut line, Ecu::Engine).is_err());
    assert!(line.heard(), "a garbled answer is an answer");

    let mut unit = BusyUnit::new(10400);
    unit.busy_until_us = u64::MAX;
    let mut line = VagKLine::new(unit, None);
    line.set_baud_fallback(true);
    assert!(VagDiagnosis::connect(&mut line, Ecu::Engine).is_err());
    assert!(!line.heard());
}

/// Issue 133: the scan asks engine and ABS once more at 10400 baud when
/// they stayed silent. A unit that was deaf in the first round (here still
/// busy from an earlier session) answers then, at 10400 right away.
#[test]
fn a_second_try_at_10400_finds_a_unit_that_was_deaf() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut unit = BusyUnit::new(10400);
    unit.busy_until_us = 3_000_000;
    let mut line = VagKLine::new(unit, None);
    line.set_baud_fallback(true);
    assert!(line.connect(Ecu::Engine).is_err());
    assert!(line.try_first_at(Ecu::Engine, 10400));
    line.connect(Ecu::Engine).expect("answers the second time");
    assert_eq!(line.stream().wakes, vec![(9600, false), (10400, true)]);
    assert_eq!(line.baud_of(Ecu::Engine), Some(10400));
}

/// Issue 69: the Climatronic was silent in the scan of an A6 C5 and answered
/// when addressed alone. Its second try starts at 4800 baud, and a unit at
/// that address with the usual rate is still found.
#[test]
fn the_second_try_finds_the_climatronic_at_4800_and_others_at_9600() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let climate = Ecu::from_address(0x08);
    let baud = second_round_baud(climate).expect("a second try");
    for (wants, switches) in [(4800, vec![4800]), (9600, vec![4800, 9600])] {
        let mut line = VagKLine::new(BaudLine::new(&[(0x08, wants)]), None);
        line.set_baud_fallback(true);
        assert!(line.try_first_at(climate, baud));
        line.connect(climate).expect("connects");
        assert_eq!(line.stream().switches, switches);
        assert_eq!(line.baud_of(climate), Some(wants));
    }
    assert_eq!(second_round_baud(Ecu::Engine), Some(10400));
    assert_eq!(second_round_baud(Ecu::Abs), Some(10400));
    assert_eq!(second_round_baud(Ecu::Radio), None);
}

/// What the second try costs for a unit that is not there: one wake-up as
/// long as the first, no rest on top (measured on the simulated clock with
/// the times of a KKL cable: 0.35 s idle, 2 s address, 2 s for the sync
/// byte).
#[test]
fn a_second_try_for_a_unit_that_is_not_there_costs_one_wake_up() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut unit = BusyUnit::new(10400);
    unit.busy_until_us = u64::MAX;
    let mut line = VagKLine::new(unit, None);
    line.set_baud_fallback(true);
    let now = || virtual_now_us().expect("virtual clock");
    let start = now();
    assert!(line.connect(Ecu::Engine).is_err());
    let first = now() - start;
    assert!(line.try_first_at(Ecu::Engine, 10400));
    assert!(line.connect(Ecu::Engine).is_err());
    let second = now() - start - first;
    assert_eq!(second, first);
    assert!((4_000_000..5_000_000).contains(&first), "{first} us");
    assert_eq!(line.stream().wakes, vec![(9600, false), (10400, false)]);
}

/// Without the baud fallback the caller picks the rate: nothing to set.
#[test]
fn without_the_fallback_there_is_no_rate_to_try_first() {
    let mut line = VagKLine::new(BaudLine::new(&[]), None);
    assert!(!line.try_first_at(Ecu::Engine, 10400));
    assert_eq!(line.baud_of(Ecu::Engine), None);
}

/// The airbag unit of a Golf IV (issue 605): a garbled sync byte at 9600, then
/// at 10400 a right one, but key bytes with a bit lost. Later it answered at
/// 9600 every time.
struct ShakyUnit {
    inner: FakeEcu,
    baud: u32,
    /// What is heard after each wake-up: a lone sync byte, or both key bytes.
    heard: Vec<Vec<u8>>,
    now: Vec<u8>,
    wakes: Vec<u32>,
    /// What was answered to bytes with a bit lost.
    answers: Vec<u8>,
}

impl ByteStream for ShakyUnit {
    fn write_byte(&mut self, value: u8) -> bool {
        if self.wakes.len() <= self.heard.len() {
            self.answers.push(value);
            return true;
        }
        self.inner.write_byte(value)
    }
    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        if self.wakes.len() <= self.heard.len() {
            return (!self.now.is_empty()).then(|| self.now.remove(0));
        }
        self.inner.read_byte(timeout_ms)
    }
    fn slow_init(&mut self, address: u8) -> bool {
        self.now = self
            .heard
            .get(self.wakes.len())
            .cloned()
            .unwrap_or_default();
        self.wakes.push(self.baud);
        self.inner.slow_init(address)
    }
    fn set_line(&mut self, baud: u32, _parity: LineParity) -> bool {
        self.baud = baud;
        true
    }
}

#[test]
fn a_key_byte_with_a_lost_bit_is_not_answered_but_asked_again() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let connect = |heard: &[&[u8]]| {
        let unit = ShakyUnit {
            inner: FakeEcu::default(),
            baud: 0,
            heard: heard.iter().map(|bytes| bytes.to_vec()).collect(),
            now: Vec::new(),
            wakes: Vec::new(),
            answers: Vec::new(),
        };
        let mut line = VagKLine::new(unit, None);
        line.set_baud_fallback(true);
        let result = line.connect(Ecu::from_address(0x15));
        let stream = line.stream();
        (result, stream.wakes.clone(), stream.answers.clone())
    };
    let (result, wakes, answers) = connect(&[&[0x81], &[0x55, 0x01, 0x0A]]);
    result.expect("connects at 9600");
    assert_eq!((wakes, answers), (vec![9600, 10400, 9600], vec![]));
    // Straight away at the usual rate.
    let (result, wakes, answers) = connect(&[&[0x55, 0x01, 0x0A]]);
    result.expect("connects at 10400");
    assert_eq!((wakes, answers), (vec![9600, 10400], vec![]));
    // A unit that always sends them like that gets its answer in the end.
    let same: &[u8] = &[0x55, 0x01, 0x0A];
    let (result, wakes, answers) = connect(&[same, same, same]);
    assert!(result.is_err());
    assert_eq!((wakes, answers), (vec![9600, 10400, 9600], vec![!0x0A]));
}
