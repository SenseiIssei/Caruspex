//! The K-line of older VW, Audi, Seat and Skoda through an adapter with an
//! STN chip (OBDLink): the wake-up at 5 baud, then KWP1281 and KWP2000 byte
//! by byte.
//!
//! The adapter does the wake-up itself (`ATSI` with the address of `ATIIA`)
//! and answers the key bytes on its own. After that it goes to ISO 9141
//! without header, checksum and wake-up (`STP 21`), where `STPX` sends the
//! bytes it is given and hands back what comes. KWP1281 acknowledges every
//! single byte, so each exchange there is one byte out and one byte in.
//!
//! The commands are from the "OBDLink Family Reference and Programming
//! Manual", revision F. Tried with an OBDLink EX (STN2232) on an Audi A4 B7,
//! 2007. An ELM327 cannot do it: it has no way to send a single byte.

use std::collections::VecDeque;

use caruspex_i18n::l;
use caruspex_link::timing::{now_ms, sleep_ms};
use caruspex_link::{ByteStream, LineParity, LogFn, Transport};

const RESET_MS: u64 = 2000;
const COMMAND_MS: u64 = 500;
/// Two seconds for the address and what the unit may take after it.
const WAKE_MS: u64 = 7000;
/// How long the adapter waits for an answer to what it sent. A KWP1281 unit
/// may take a second before it starts its block.
const ANSWER_MS: u64 = 1100;
/// A KWP2000 unit starts its answer within 50 ms, and its next message as
/// well (P2max of ISO 14230-2).
const QUIET_MS: u64 = 80;
/// The line has to be quiet before an address (ISO 9141-2 asks for 300 ms).
/// The comfort system of the A4 B7, woken right after the session of another
/// unit, answered once in five tries without this and five times with it.
const IDLE_MS: u64 = 400;
const SLICE_MS: u64 = 100;
const LINE_MAX: usize = 1024;
/// A wake-up that fails sooner than this got an answer that made no sense:
/// the unit talks at another rate. The address takes 2 s, and with a silent
/// unit the adapter gives up after 2.63 to 2.67 s, with one at the wrong
/// rate after 2.49 to 2.52 s (measured with an OBDLink EX).
const SILENT_AFTER_MS: u64 = 2580;
/// What a unit at the other usual rate looks like, see
/// `caruspex_protocols::vag_kline::rate_after_garbled`.
const GARBLED: u8 = 0x95;
/// The first block of a KWP1281 unit is its part number with 12 characters.
/// The adapter reads its length byte away as the end of the wake-up (ISO
/// 9141-2 has the inverted address there), so it is put back. If it was
/// another one the unit breaks the block off, and no session comes about.
const FIRST_LENGTH: u8 = 0x0F;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Talk {
    /// No unit awake.
    Idle,
    /// Awake; the caller's answer to the key bytes has gone out already.
    AwaitingAnswer,
    /// One byte out, one byte in.
    Bytes,
    /// What is written is kept and goes out as one message.
    Messages,
}

pub struct StnKLine {
    port: Box<dyn Transport>,
    baud: u32,
    talk: Talk,
    /// The unit woken last speaks KWP1281, not KWP2000.
    block_protocol: bool,
    address: u8,
    /// Nothing has gone back and forth with a KWP1281 unit yet.
    first_byte: bool,
    received: VecDeque<u8>,
    outgoing: Vec<u8>,
    log: Option<LogFn>,
}

/// The address with the odd parity bit on top, the way it goes over the line.
fn with_parity(address: u8) -> u8 {
    let address = address & 0x7F;
    if address.count_ones().is_multiple_of(2) {
        address | 0x80
    } else {
        address
    }
}

/// The bytes of the lines the adapter printed; anything that is not hex
/// ("NO DATA", "BUS ERROR") counts for nothing.
fn hex_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for line in text.split(['\r', '\n']) {
        let digits: String = line.split_whitespace().collect();
        if !digits.is_empty()
            && digits.len().is_multiple_of(2)
            && digits.bytes().all(|b| b.is_ascii_hexdigit())
        {
            out.extend(
                (0..digits.len())
                    .step_by(2)
                    .filter_map(|at| u8::from_str_radix(&digits[at..at + 2], 16).ok()),
            );
        }
    }
    out
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "1:6B 2:8F"
fn key_bytes(text: &str) -> Option<(u8, u8)> {
    let after = |mark: &str| {
        let at = text.find(mark)? + mark.len();
        u8::from_str_radix(text.get(at..at + 2)?, 16).ok()
    };
    Some((after("1:")?, after("2:")?))
}

impl StnKLine {
    /// Resets the adapter. Sends nothing to the car.
    pub fn open(port: Box<dyn Transport>, log: Option<LogFn>) -> Result<Self, String> {
        let mut line = Self {
            port,
            baud: 9600,
            talk: Talk::Idle,
            block_protocol: false,
            address: 0,
            first_byte: false,
            received: VecDeque::new(),
            outgoing: Vec::new(),
            log,
        };
        // Ends a monitor the adapter may have been left in.
        line.command(" ", COMMAND_MS);
        if line.command("ATZ", RESET_MS).is_none() {
            return Err(l(
                "Der Adapter antwortet nicht.",
                "The adapter does not answer.",
            )
            .to_string());
        }
        for command in ["ATE0", "ATL0", "ATS1", "ATH1", "ATAL"] {
            line.command(command, COMMAND_MS);
        }
        let stn = line
            .command("STI", COMMAND_MS)
            .is_some_and(|answer| answer.contains("STN"));
        if !stn || !line.ok("STP 22") {
            return Err(l(
                "Die K-Leitung alter VW, Audi, Seat und Skoda geht nur mit einem OBDLink oder einem KKL-Kabel.",
                "The K-line of older VW, Audi, Seat and Skoda needs an OBDLink or a KKL cable.",
            )
            .to_string());
        }
        for command in ["ATKW0", "ATAT0", "STIAT0", "ATSW00", "STBC1"] {
            line.command(command, COMMAND_MS);
        }
        Ok(line)
    }

    /// The answer up to the prompt, `None` without one.
    fn command(&mut self, command: &str, timeout_ms: u64) -> Option<String> {
        let text = self.command_quietly(command, timeout_ms)?;
        if let Some(log) = &self.log {
            log(&format!("   STN {command} <- {}", one_line(&text)));
        }
        Some(text)
    }

    fn command_quietly(&mut self, command: &str, timeout_ms: u64) -> Option<String> {
        self.port.flush_input();
        if !self.port.write(format!("{command}\r").as_bytes()) {
            return None;
        }
        self.answer_until(b'>', timeout_ms)
    }

    /// What comes until `end`, `None` if that does not.
    fn answer_until(&mut self, end: u8, timeout_ms: u64) -> Option<String> {
        let deadline = now_ms() + timeout_ms;
        let mut answer = Vec::new();
        while !answer.contains(&end) {
            let now = now_ms();
            if now >= deadline || self.port.lost() {
                return None;
            }
            let chunk = self.port.read((deadline - now).min(SLICE_MS));
            if answer.len() < LINE_MAX {
                answer.extend(chunk.into_iter().filter(|&b| b != 0));
            }
        }
        Some(String::from_utf8_lossy(&answer).replace('>', ""))
    }

    fn ok(&mut self, command: &str) -> bool {
        self.command(command, COMMAND_MS)
            .is_some_and(|answer| answer.contains("OK"))
    }

    fn log_line(&self, arrow: &str, text: &str) {
        if let Some(log) = &self.log {
            log(&format!("   K {arrow} {}", one_line(text)));
        }
    }

    /// Sends the bytes as they are and gives back what comes. `wait` is the
    /// end of the command: how much of it, and for how long.
    fn exchange(&mut self, bytes: &[u8], wait: &str) -> Option<Vec<u8>> {
        let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
        let answer =
            self.command_quietly(&format!("STPX D:{hex},{wait}"), ANSWER_MS + COMMAND_MS)?;
        // Of single bytes only what went wrong: the blocks are in the log of
        // `Kwp1281` as a whole.
        let bytes_back = hex_bytes(&answer);
        if bytes.len() > 1 || bytes_back.is_empty() {
            self.log_line(&format!("{hex} <-"), &answer);
        }
        (!answer.contains('?')).then_some(bytes_back)
    }

    /// One byte out, one byte in.
    fn exchange_byte(&mut self, value: u8) -> bool {
        let wait = format!("R:1,T:{ANSWER_MS}");
        let first = std::mem::take(&mut self.first_byte);
        let Some(mut answer) = self.exchange(&[value], &wait) else {
            return false;
        };
        // The unit was slower than the adapter waits, so the length byte
        // was not read away and comes now (climate unit of the A4 B7).
        if first && answer == [FIRST_LENGTH] {
            answer = self.exchange(&[value], &wait).unwrap_or_default();
        }
        self.received.extend(answer);
        true
    }

    /// Waits for a message nobody asked for a moment ago: the answer of a
    /// unit that said "7F xx 78", one moment please.
    fn listen(&mut self, timeout_ms: u64) {
        self.port.flush_input();
        if !self.port.write(b"STM\r") {
            return;
        }
        let mut heard = self.answer_until(b'\r', timeout_ms).unwrap_or_default();
        // Any character ends the monitor.
        if self.port.write(b" ") {
            heard += &self.answer_until(b'>', COMMAND_MS).unwrap_or_default();
        }
        self.log_line("<-", &heard);
        self.received.extend(hex_bytes(&heard));
    }
}

impl ByteStream for StnKLine {
    fn write_byte(&mut self, value: u8) -> bool {
        match self.talk {
            Talk::Idle => false,
            Talk::AwaitingAnswer => {
                // The adapter has answered the key bytes itself.
                if self.block_protocol {
                    self.talk = Talk::Bytes;
                    self.first_byte = true;
                    self.received.push_back(FIRST_LENGTH);
                } else {
                    self.talk = Talk::Messages;
                    self.received.push_back(!self.address);
                }
                true
            }
            Talk::Bytes => self.exchange_byte(value),
            Talk::Messages => {
                self.outgoing.push(value);
                true
            }
        }
    }

    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        if !self.outgoing.is_empty() {
            let message = std::mem::take(&mut self.outgoing);
            let answer = self.exchange(&message, &format!("T:{QUIET_MS}"));
            self.received.extend(answer.unwrap_or_default());
        }
        // After an exchange the line has been quiet for QUIET_MS already.
        if self.received.is_empty() && self.talk == Talk::Messages && timeout_ms > QUIET_MS {
            self.listen(timeout_ms);
        }
        self.received.pop_front()
    }

    fn slow_init(&mut self, address: u8) -> bool {
        self.talk = Talk::Idle;
        self.received.clear();
        self.outgoing.clear();
        self.address = address;
        let wake = with_parity(address);
        let baud = self.baud;
        // Closing the protocol first makes ATSI wake the next unit.
        self.command("ATPC", COMMAND_MS);
        for command in [
            "STP 22".to_string(),
            "ATKW0".to_string(),
            format!("ATIIA{wake:02X}"),
            format!("STPBR {baud}"),
            "STPCB0".to_string(),
        ] {
            self.command(&command, COMMAND_MS);
        }
        sleep_ms(IDLE_MS);
        let started = now_ms();
        let answer = self.command("ATSI", WAKE_MS).unwrap_or_default();
        if !answer.contains("OK") {
            if now_ms() - started < SILENT_AFTER_MS && answer.contains("ERROR") {
                self.received.push_back(GARBLED);
                return true;
            }
            return false;
        }
        // The unit waits for the next byte by now, so all in one line.
        let keys = self
            .command("ATKW", COMMAND_MS)
            .and_then(|a| key_bytes(&a));
        let Some((key1, key2)) = keys else {
            return false;
        };
        // 01 8A, on some units 01 85: KWP1281, see
        // `caruspex_protocols::protocol_from_key_bytes`.
        self.block_protocol = key1 & 0x7F == 0x01;
        let (gap_in, gap_out) = if self.block_protocol { (3, 0) } else { (20, 5) };
        self.command(
            &format!("STP 21|STPBR {baud}|STPCB0|STPTRQ 0|STIP1X {gap_in}|STIP4 {gap_out}"),
            COMMAND_MS,
        );
        self.received.extend([0x55, key1, key2]);
        self.talk = Talk::AwaitingAnswer;
        true
    }

    fn echoes_own_bytes(&self) -> bool {
        false
    }

    fn tells_wrong_rate(&self) -> bool {
        true
    }

    fn set_line(&mut self, baud: u32, parity: LineParity) -> bool {
        if parity != LineParity::None {
            return false;
        }
        self.baud = baud;
        true
    }

    fn lost(&mut self) -> bool {
        self.port.lost()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_gets_an_odd_parity_bit() {
        // Heard on the Audi A4 B7: 09 and 17 only answer with the bit set.
        assert_eq!(with_parity(0x17), 0x97);
        assert_eq!(with_parity(0x09), 0x89);
        for address in [0x01, 0x08, 0x16, 0x46] {
            assert_eq!(with_parity(address), address);
        }
    }

    #[test]
    fn answers_of_the_adapter_are_read() {
        assert_eq!(hex_bytes("F6 \r\r"), [0xF6]);
        assert_eq!(hex_bytes("NO DATA\r\r"), [0u8; 0]);
        assert_eq!(key_bytes("1:6B 2:8F\r\r"), Some((0x6B, 0x8F)));
        assert_eq!(key_bytes("1:-- 2:--\r"), None);
    }
}
