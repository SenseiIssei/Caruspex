//! KWP2000 on a K-line where every byte takes its time (issue 110): a unit
//! that answers one request with several messages, and what is left on the
//! line after an error. Runs on the simulated clock.

mod common;

use std::collections::VecDeque;

use caruspex_link::ByteStream;
use caruspex_link::timing::{sleep_ms, use_virtual_clock, virtual_now_us};
use caruspex_protocols::kwp1281::Ecu;
use caruspex_protocols::kwp2000::service;
use caruspex_protocols::vag_kline::VagKLine;
use common::fake_ecu2000::FakeEcu2000;
use common::german;

/// Ten bits at 10400 baud.
const BYTE_US: u64 = 962;
/// From a request to the answer (P2min is 25 ms).
const ANSWER_US: u64 = 25_000;
/// A unit drops a request whose next byte takes longer (P4max).
const P4_MAX_US: u64 = 20_000;
/// A unit does not hear a request that starts sooner after its last byte.
const P3_MIN_US: u64 = 55_000;

/// The simulated clock of this thread.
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

fn now_us() -> u64 {
    virtual_now_us().expect("virtual clock")
}

/// One wire for both directions: the echo of the tester and the messages of
/// the unit reach the tester in the order they went over the line.
struct Wire {
    unit: FakeEcu2000,
    /// The pause between two messages of the unit to one request.
    gap_us: u64,
    /// When each byte has arrived at the tester.
    line: VecDeque<(u64, u8)>,
    last_write_us: u64,
    /// When the last byte of the unit has arrived.
    unit_done_us: u64,
    /// The bytes of the request that is on its way, and whether it began too
    /// early for the unit.
    request: Vec<u8>,
    too_early: bool,
    handshake: bool,
    /// Breaks the n-th byte that is read from now on.
    break_byte: Option<usize>,
    /// And then the n-th byte after that one.
    break_next: Option<usize>,
}

impl Wire {
    fn new(unit: FakeEcu2000, gap_ms: u64) -> Self {
        Self {
            unit,
            gap_us: gap_ms * 1000,
            line: VecDeque::new(),
            last_write_us: 0,
            unit_done_us: 0,
            request: Vec::new(),
            too_early: false,
            handshake: false,
            break_byte: None,
            break_next: None,
        }
    }

    fn put(&mut self, at: u64, byte: u8) {
        let behind = self.line.partition_point(|&(t, _)| t <= at);
        self.line.insert(behind, (at, byte));
    }
}

impl ByteStream for Wire {
    fn slow_init(&mut self, address: u8) -> bool {
        sleep_ms(2350);
        self.line.clear();
        self.handshake = true;
        self.unit.slow_init(address);
        let mut at = now_us();
        while let Some(byte) = self.unit.read_byte(0) {
            at += BYTE_US;
            self.put(at, byte);
        }
        true
    }

    fn write_byte(&mut self, value: u8) -> bool {
        if now_us() - self.last_write_us > P4_MAX_US {
            self.unit.forget_partial_request();
            self.request.clear();
        }
        self.last_write_us = now_us();
        if !self.handshake {
            if self.request.is_empty() {
                self.too_early = now_us() < self.unit_done_us + P3_MIN_US;
            }
            self.request.push(value);
            if self.request.len() == usize::from(self.request[0] & 0x3F) + 4 {
                self.request.clear();
            }
            if self.too_early {
                self.put(now_us() + BYTE_US, value);
                return true;
            }
        }
        self.unit.write_byte(value);
        let mut at = now_us() + BYTE_US;
        let echo = self.unit.read_byte(0).expect("echo");
        self.put(at, echo);
        at += ANSWER_US;
        if std::mem::take(&mut self.handshake) {
            let inverted = self.unit.read_byte(0).expect("inverted address");
            self.put(at, inverted);
            self.unit_done_us = at;
            return true;
        }
        while let Some(format) = self.unit.read_byte(0) {
            at += BYTE_US;
            self.put(at, format);
            for _ in 0..(format & 0x3F) + 3 {
                at += BYTE_US;
                let byte = self.unit.read_byte(0).expect("whole message");
                self.put(at, byte);
            }
            self.unit_done_us = at;
            at += self.gap_us;
        }
        true
    }

    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        let now = now_us();
        let arrived = self
            .line
            .front()
            .is_some_and(|&(at, _)| at <= now + timeout_ms * 1000);
        if !arrived {
            sleep_ms(timeout_ms);
            return None;
        }
        let (at, mut byte) = self.line.pop_front()?;
        sleep_ms(at.saturating_sub(now).div_ceil(1000));
        match &mut self.break_byte {
            Some(0) => {
                self.break_byte = self.break_next.take();
                byte ^= 0x10;
            }
            Some(left) => *left -= 1,
            None => {}
        }
        Some(byte)
    }
}

/// The MK60 ABS of the Audi TT 8N: header address 0x28, and an
/// identification that goes on in a second message. Issue 110 shows its
/// header (8D F1 28, so 13 bytes of data); the text in it is made up.
fn mk60() -> FakeEcu2000 {
    let mut unit = FakeEcu2000::default();
    unit.key_bytes = (0x6B, 0x8F);
    unit.header_address = Some(0x28);
    unit.identification = "8N0907379H  0101ESP ALLR".into();
    let mut rest = vec![service::READ_ECU_IDENTIFICATION + 0x40, 0x9B];
    rest.extend_from_slice(b"AD TEST 123");
    assert_eq!(rest.len(), 13);
    unit.more_messages = vec![(service::READ_ECU_IDENTIFICATION, rest)];
    unit
}

fn connected(wire: Wire) -> VagKLine<Wire> {
    let mut line = VagKLine::new(wire, None);
    line.connect(Ecu::Abs).expect("connects");
    line
}

const FTDI_LATENCY_MS: u64 = 16;

#[test]
fn an_identification_in_two_messages_is_read_whole() {
    // Before the fix the faults ended in "expected 84, got 8D", group 1 in
    // "expected 82, got F1" and group 4 in "expected 82, got 28", as in the
    // report.
    let _lang = german();
    // From one right after the other up to P2max.
    for gap_ms in [0, 5, 25, 50] {
        let _clock = VirtualClock::start();
        let mut line = connected(Wire::new(mk60(), gap_ms));
        assert_eq!(
            line.identification(),
            ["8N0907379H  0101ESP ALLRAD TEST 123"],
            "{gap_ms} ms"
        );
        sleep_ms(FTDI_LATENCY_MS);
        assert_eq!(line.read_faults().expect("faults").len(), 2);
        assert_eq!(line.read_group(1).expect("group 1").len(), 4);
        assert_eq!(line.read_group(4).expect("group 4").len(), 4);
        // Every request went out once.
        let sids: Vec<u8> = line.stream().unit.requests.iter().map(|r| r[0]).collect();
        assert_eq!(sids, [0x10, 0x1A, 0x18, 0x21, 0x21]);
    }
}

#[test]
fn faults_in_two_messages_are_all_read() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut unit = mk60();
    let sid = service::READ_DTC_BY_STATUS;
    unit.more_messages
        .push((sid, vec![sid + 0x40, 1, 0x01, 0x1D, 0x60]));
    let mut line = connected(Wire::new(unit, 25));
    let codes: Vec<i32> = line
        .read_faults()
        .expect("faults")
        .iter()
        .map(|f| f.code)
        .collect();
    assert_eq!(codes, [0x4066, 0x0231, 0x011D]);
    assert_eq!(line.read_group(1).expect("group").len(), 4);
}

#[test]
fn a_fault_list_with_a_damaged_second_message_is_not_the_whole_one() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let sid = service::READ_DTC_BY_STATUS;
    let mut unit = mk60();
    unit.more_messages
        .push((sid, vec![sid + 0x40, 1, 0x01, 0x1D, 0x60]));
    let mut line = connected(Wire::new(unit, 25));
    // Eight echoes, twelve bytes of the first message, then the second one.
    line.stream_mut().break_byte = Some(25);
    assert_eq!(line.read_faults().expect("asked again").len(), 3);
    line.stream_mut().break_byte = Some(25);
    line.stream_mut().break_next = Some(3 + 25);
    let error = line.read_faults().expect_err("damaged twice");
    assert!(error.contains("16486, 00561"), "{error}");
    // The line is in order again.
    assert_eq!(line.read_faults().expect("whole").len(), 3);
}

#[test]
fn a_message_nobody_expects_does_not_spoil_the_next_requests() {
    // After a measuring group nothing waits for a second message, so it is
    // in the way of the next request, which then goes out again.
    let _lang = german();
    for gap_ms in [0, 5, 25, 50] {
        let _clock = VirtualClock::start();
        let mut unit = mk60();
        unit.more_messages = vec![(service::READ_DATA_BY_LOCAL_ID, vec![0x61, 0x63, 1, 2, 3])];
        let mut line = connected(Wire::new(unit, gap_ms));
        for group in [1, 4, 5] {
            let values = line.read_group(group).expect("values");
            assert_eq!(values.len(), 4, "group {group}, {gap_ms} ms");
            assert_eq!(line.stream().unit.last_group, i32::from(group));
            sleep_ms(FTDI_LATENCY_MS);
        }
        assert_eq!(line.read_faults().expect("faults").len(), 2);
    }
}

#[test]
fn a_garbled_answer_costs_one_request_only() {
    let _lang = german();
    // Each byte of a group request (six echoes) and its answer (18 bytes).
    for at in 0..24 {
        let _clock = VirtualClock::start();
        let mut line = connected(Wire::new(mk60(), 0));
        line.stream_mut().break_byte = Some(at);
        let first = line.read_group(1);
        // A broken echo before the last byte is made up for at once, what
        // comes later is reported.
        assert_eq!(first.is_ok(), at < 5, "byte {at}: {first:?}");
        assert_eq!(line.read_group(4).expect("group 4").len(), 4, "byte {at}");
        assert_eq!(line.stream().unit.last_group, 4);
    }
}

#[test]
fn a_request_that_went_out_whole_is_not_repeated() {
    // The last echo is broken: the unit may have acted on the request.
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = connected(Wire::new(mk60(), 0));
    line.stream_mut().unit.requests.clear();
    line.stream_mut().break_byte = Some(5);
    line.read_group(1).expect_err("echo mismatch");
    assert_eq!(line.stream().unit.requests.len(), 1);
}

#[test]
fn measuring_groups_take_no_longer_than_before() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = connected(Wire::new(mk60(), 0));
    line.read_faults().expect("faults");
    let start = now_us();
    line.read_group(1).expect("group");
    let took_ms = (now_us() - start) / 1000;
    // Six bytes with 5 ms between them, P2 and an answer of 18 bytes. The
    // simulated clock rounds every byte up to a millisecond.
    assert!(took_ms <= 6 * 6 + 25 + 18 + 1, "{took_ms} ms");
}

#[test]
fn an_answer_after_response_pending_is_waited_for() {
    // 7F 14 78, then the positive answer two seconds later: ISO 14230 gives
    // the unit up to 5 s after each 78. The tester gave up after 1.2 s and
    // reported a clear that had worked as failed.
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut unit = mk60();
    // Every message of the unit is two seconds after the one before, so
    // the identification comes in one.
    unit.more_messages.clear();
    unit.pending_first = vec![service::CLEAR_DIAGNOSTIC_INFORMATION];
    let mut line = connected(Wire::new(unit, 2000));
    line.clear_faults().expect("cleared");
    assert!(line.stream().unit.clear_was_called);
    // The line is free for the next request.
    sleep_ms(FTDI_LATENCY_MS);
    assert_eq!(line.read_group(1).expect("group").len(), 4);
}

#[test]
fn a_unit_may_ask_for_more_time_again_and_again() {
    // Eight times 7F 14 78, two seconds apart, then the memory is cleared.
    // The tester gave up at the sixth and called the clear a failure.
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut unit = mk60();
    unit.more_messages.clear();
    unit.pending_first = vec![service::CLEAR_DIAGNOSTIC_INFORMATION; 8];
    let mut line = connected(Wire::new(unit, 2000));
    line.clear_faults().expect("cleared");
    assert_eq!(line.read_group(1).expect("group").len(), 4);
}

#[test]
fn a_late_refusal_of_another_service_is_not_taken() {
    // The refusal of an earlier identification request comes in while the
    // group is asked for.
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = connected(Wire::new(mk60(), 5));
    let refusal = |sid| Some(vec![service::NEGATIVE, sid, 0x31]);
    line.stream_mut().unit.late_message = refusal(service::READ_ECU_IDENTIFICATION);
    assert_eq!(line.read_group(1).expect("group").len(), 4);
    // The refusal of this very service still ends the request.
    line.stream_mut().unit.late_message = refusal(service::READ_DATA_BY_LOCAL_ID);
    line.read_group(1).expect_err("refused");
}

#[test]
fn requests_right_after_each_other_leave_the_unit_its_pause() {
    // The command line reads groups without a pause of its own.
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut line = connected(Wire::new(mk60(), 0));
    for group in 1..=5 {
        assert_eq!(line.read_group(group).expect("group").len(), 4);
    }
}

/// The count of the second message does not fit its length: it is not
/// guessed at, and the list is not handed on as if it were the whole one.
#[test]
fn a_second_message_that_is_cut_short_is_said() {
    let _lang = german();
    let _clock = VirtualClock::start();
    let mut unit = mk60();
    let sid = service::READ_DTC_BY_STATUS;
    unit.more_messages
        .push((sid, vec![sid + 0x40, 9, 0x01, 0x1E]));
    let mut line = connected(Wire::new(unit, 25));
    let error = line.read_faults().expect_err("cut short");
    // What was read is named.
    assert!(error.contains("16486"), "{error}");
    assert_eq!(line.read_group(1).expect("group").len(), 4);
}
