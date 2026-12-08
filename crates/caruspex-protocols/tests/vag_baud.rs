//! The baud rate after the wake-up address (issue 69): a unit that answers
//! at 10400 baud sends a garbled sync byte at 9600; the session then tries
//! the other rate and keeps it per address.

mod common;

use caruspex_link::{ByteStream, LineParity};
use caruspex_protocols::kwp1281::Ecu;
use caruspex_protocols::vag_kline::VagKLine;
use common::fake_ecu::FakeEcu;
use common::german;

/// A K-line in front of the fake unit that only works at the baud rate the
/// woken address wants; at any other rate the sync byte comes garbled and
/// the rest is lost.
struct BaudLine {
    inner: FakeEcu,
    baud: u32,
    /// (address, baud rate); every other address wants 9600.
    wants: Vec<(u8, u32)>,
    garbled: bool,
    dead: bool,
    switches: Vec<u32>,
}

impl BaudLine {
    fn new(wants: &[(u8, u32)]) -> Self {
        Self {
            inner: FakeEcu::default(),
            baud: 9600,
            wants: wants.to_vec(),
            garbled: false,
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
        if self.garbled {
            self.garbled = false;
            self.dead = true;
            return Some(0x95); // 0x55 at 10400 baud as 9600 hears it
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
        self.garbled = self.baud != wanted;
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
    assert!(error.contains("95"), "{error}");
    assert!(line.stream().switches.is_empty());
}
