//! The K-line of BMW's E series through an adapter with an STN chip
//! (OBDLink), without a K+DCAN cable: DS2 with even parity, KWP2000 after a
//! fast init, and BMW-FAST.
//!
//! The adapter only carries the bytes. In its preset for ISO 9141 without
//! header and wake-up (`STP 21`) it sends what `STPX` gives it and prints what
//! comes, a message a line; checksums are made and checked by
//! `caruspex_protocols::bmw_kline`. The rate is set with `STPBR`, the parity
//! with `STIP`, and `STIFI` does a fast init with a message of our own.
//!
//! The commands are from the "OBDLink Family Reference and Programming
//! Manual", revision F. Not tried on a car yet, only with a simulated
//! adapter. An ELM327 cannot do it: it knows neither the parity nor a message
//! without its own header. The adapter has pin 7 of the socket only; units an
//! older car has on pin 8 stay silent, where a K+DCAN cable bridges the two.

use std::collections::VecDeque;

use caruspex_i18n::l;
use caruspex_link::timing::{now_ms, sleep_ms};
use caruspex_link::{ByteStream, LineParity, LogFn, Transport};

const RESET_MS: u64 = 2000;
const COMMAND_MS: u64 = 500;
const SLICE_MS: u64 = 100;
const LINE_MAX: usize = 4096;
/// Between the last message and a fast init the line has to be quiet for
/// P3min (55 ms, ISO 14230-2).
const IDLE_MS: u64 = 60;
/// What a unit gets for its answer to the fast init (P2max is 50 ms).
const INIT_ANSWER_MS: u64 = 300;
/// Between two bytes of a message, the pause after which the adapter takes it
/// for whole. ISO 14230-2 allows a KWP2000 unit 20 ms, its next message may
/// start after 25. A DS2 unit sends one message only, so it gets more.
const KWP_BYTE_GAP_MS: u64 = 22;
const DS2_BYTE_GAP_MS: u64 = 50;
/// A KWP2000 unit starts every message of its answer within 50 ms (P2max of
/// ISO 14230-2). The adapter waits this long after each of them, so that one
/// right after "7F xx 78" is not missed.
const KWP_QUIET_MS: u64 = 150;
/// A shorter wait is for the next byte of a message, and those are all here
/// already.
const NEW_MESSAGE_MS: u64 = 200;

/// The K-line behind an OBDLink. A whole request is collected and goes out
/// with the first read.
pub struct StnBmwLine {
    port: Box<dyn Transport>,
    baud: u32,
    parity: LineParity,
    outgoing: Vec<u8>,
    received: VecDeque<u8>,
    /// The adapter takes several commands in one line.
    batches: bool,
    log: Option<LogFn>,
}

/// The bytes of the lines the adapter printed. Anything else in a line
/// ("NO DATA", "<DATA ERROR") makes it count for nothing.
fn hex_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for line in text.split(['\r', '\n']) {
        let digits: String = line.split_whitespace().collect();
        if digits.len().is_multiple_of(2) && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            out.extend(
                (0..digits.len())
                    .step_by(2)
                    .filter_map(|at| u8::from_str_radix(&digits[at..at + 2], 16).ok()),
            );
        }
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

impl StnBmwLine {
    /// Resets the adapter. Sends nothing to the car.
    pub fn open(port: Box<dyn Transport>, log: Option<LogFn>) -> Result<Self, String> {
        let mut line = Self {
            port,
            baud: 9600,
            parity: LineParity::Even,
            outgoing: Vec::new(),
            received: VecDeque::new(),
            batches: false,
            log,
        };
        // Ends a monitor the adapter may have been left in. A lone carriage
        // return would repeat the last command.
        line.command("ATI", COMMAND_MS);
        if line.command("ATZ", RESET_MS).is_none() {
            return Err(l(
                "Der Adapter antwortet nicht.",
                "The adapter does not answer.",
            )
            .to_string());
        }
        for command in ["ATE0", "ATL0", "ATS0", "ATH1"] {
            line.command(command, COMMAND_MS);
        }
        let stn = line
            .command("STI", COMMAND_MS)
            .is_some_and(|answer| answer.contains("STN"));
        if !stn || !line.ok("STP 21") || !line.ok("STIP E") {
            return Err(l(
                "Die K-Line älterer BMW geht nur mit einem OBDLink oder mit einem K+DCAN- oder KKL-Kabel.",
                "The K-line of older BMW cars needs an OBDLink, or a K+DCAN or KKL cable.",
            )
            .to_string());
        }
        // Fixed waits, the adapter must not learn shorter ones.
        line.command(&format!("STPTO {INIT_ANSWER_MS}"), COMMAND_MS);
        for command in ["ATAT0", "STIAT0", "ATSW00"] {
            line.command(command, COMMAND_MS);
        }
        // Older firmware does not have it.
        line.batches = line.ok("STBC1");
        Ok(line)
    }

    /// The answer up to the prompt, `None` without one.
    fn command(&mut self, command: &str, timeout_ms: u64) -> Option<String> {
        self.port.flush_input();
        if !self.port.write(format!("{command}\r").as_bytes()) {
            return None;
        }
        let text = self.answer_until(b'>', timeout_ms);
        if let Some(log) = &self.log {
            let said = text.as_deref().unwrap_or("-");
            let said: Vec<&str> = said.split_whitespace().collect();
            log(&format!("   STN {command} <- {}", said.join(" ")));
        }
        text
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

    /// Takes the preset and gives it the rate and parity in use. A preset
    /// begins with its own values, so they follow it every time.
    fn preset(&mut self, number: u8) -> bool {
        let (parity, gap) = match self.parity {
            LineParity::None => ('N', KWP_BYTE_GAP_MS),
            LineParity::Even => ('E', DS2_BYTE_GAP_MS),
        };
        let baud = self.baud;
        let commands = [
            format!("STP {number}"),
            format!("STPBR {baud}"),
            format!("STIP {parity}"),
            "STPCB0".to_string(),
            format!("STIP1X {gap}"),
        ];
        if !self.batches {
            return commands.iter().all(|command| self.ok(command));
        }
        // Over Bluetooth every line costs up to 50 ms.
        self.command(&commands.join("|"), COMMAND_MS)
            .is_some_and(|answer| answer.contains("OK") && !answer.contains('?'))
    }

    /// Sends what was written and takes what comes: the one answer of a DS2
    /// unit, of a KWP2000 unit every message until it is quiet.
    fn exchange(&mut self, timeout_ms: u64) {
        let message = std::mem::take(&mut self.outgoing);
        let wait = match self.parity {
            LineParity::Even => format!("T:{timeout_ms},R:1"),
            LineParity::None => format!("T:{}", timeout_ms.min(KWP_QUIET_MS)),
        };
        let command = format!("STPX D:{},{wait}", hex(&message));
        // At 9600 baud a message of 255 bytes takes 300 ms.
        let answer = self.command(&command, timeout_ms + 2 * COMMAND_MS);
        self.received.extend(hex_bytes(&answer.unwrap_or_default()));
    }

    /// Waits for a message that needs no request: the one after "7F xx 78",
    /// one moment please.
    fn listen(&mut self, timeout_ms: u64) {
        self.port.flush_input();
        if !self.port.write(b"STMA 1\r") {
            return;
        }
        let mut heard = self.answer_until(b'>', timeout_ms);
        // Any character ends the monitor.
        if heard.is_none() && self.port.write(b" ") {
            heard = self.answer_until(b'>', COMMAND_MS);
        }
        self.received.extend(hex_bytes(&heard.unwrap_or_default()));
    }
}

impl ByteStream for StnBmwLine {
    fn write_byte(&mut self, value: u8) -> bool {
        if self.port.lost() {
            return false;
        }
        self.outgoing.push(value);
        true
    }

    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        if !self.outgoing.is_empty() {
            self.received.clear();
            self.exchange(timeout_ms);
        } else if self.received.is_empty() && timeout_ms >= NEW_MESSAGE_MS {
            self.listen(timeout_ms);
        }
        self.received.pop_front()
    }

    // BMW units do not answer the 5-baud address of VAG.
    fn slow_init(&mut self, _address: u8) -> bool {
        false
    }

    /// The adapter takes its own bytes off the line.
    fn echoes_own_bytes(&self) -> bool {
        false
    }

    fn fast_init(&mut self, start: &[u8]) -> Option<Vec<u8>> {
        self.outgoing.clear();
        self.received.clear();
        // STIFI only works in the preset for ISO 14230 with fast init.
        if !self.preset(25) {
            return None;
        }
        sleep_ms(IDLE_MS);
        let answer = self.command(
            &format!("STIFI 25,25,{}", hex(start)),
            INIT_ANSWER_MS + 2 * COMMAND_MS,
        );
        // There the adapter would keep the session alive with a message to
        // the address of OBD, and add its own header to ours.
        if !self.preset(21) {
            return None;
        }
        let answer = hex_bytes(&answer?);
        (!answer.is_empty()).then_some(answer)
    }

    fn set_line(&mut self, baud: u32, parity: LineParity) -> bool {
        self.outgoing.clear();
        self.received.clear();
        self.baud = baud;
        self.parity = parity;
        self.preset(21)
    }

    fn lost(&mut self) -> bool {
        self.port.lost()
    }
}

#[cfg(test)]
mod tests {
    use super::hex_bytes;

    #[test]
    fn only_whole_lines_of_hex_count() {
        assert_eq!(hex_bytes("1205A04245\r\r"), [0x12, 0x05, 0xA0, 0x42, 0x45]);
        assert_eq!(hex_bytes("12 05\r\nA0\r"), [0x12, 0x05, 0xA0]);
        for noise in ["NO DATA\r", "1205A0 <DATA ERROR\r", "?\r", "123\r", ""] {
            assert!(hex_bytes(noise).is_empty(), "{noise}");
        }
    }
}
