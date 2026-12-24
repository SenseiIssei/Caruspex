//! GVRET, the binary protocol of the open CAN boards by Macchina (M2, A0)
//! and of ESP32RET, over USB (a serial port) or Wi-Fi (TCP port 23).
//!
//! Every message starts with F1 and a number. Facts from the MIT licensed
//! sources of ESP32RET, M2RET and SavvyCAN (docs/code-sources.md).

use caruspex_i18n::l;
use caruspex_link::Transport;
use caruspex_link::timing::now_ms;

use crate::bit_rate::{RateLink, StartError};
use crate::can_bus::{CanFrame, CanLink};

const START: u8 = 0xF1;
/// Twice: from the text console to the binary protocol.
const BINARY_MODE: u8 = 0xE7;

const FRAME: u8 = 0;
const SET_BUSES: u8 = 5;
const GET_BUSES: u8 = 6;
const ALIVE: u8 = 9;

/// In the bit rate of [`SET_BUSES`]: the flags next to it count.
const FLAGS_VALID: u32 = 0x8000_0000;
const ENABLED: u32 = 0x4000_0000;
const LISTEN_ONLY: u32 = 0x2000_0000;
const SINGLE_WIRE: u32 = 0x1000_0000;
const RATE_MASK: u32 = 0x000F_FFFF;
/// Bit 31 of a frame id: 29 bit.
const EXTENDED: u32 = 0x8000_0000;

/// Bytes kept while they are no message: a frame has at most 20.
const BUFFER_MAX: usize = 4096;
/// The board answers within milliseconds; over Wi-Fi a little later.
const ANSWER_MS: u64 = 300;

enum Message {
    Frame(CanFrame),
    /// The settings of both buses as [`SET_BUSES`] takes them.
    Buses([u32; 2]),
    Alive,
}

/// The first bus of a GVRET board; on the Macchina boards that is the CAN
/// bus on pins 6 and 14 of the socket.
pub struct GvretLink {
    port: Port,
    /// Set up as the board was found, put back when it is let go.
    before: Option<[u32; 2]>,
}

/// The port with what was read from it. On its own, so that
/// [`GvretLink::probe`] can give the port back.
struct Port {
    serial: Box<dyn Transport>,
    buffer: Vec<u8>,
}

/// Takes the first message off the front of `buffer`; bytes that belong to
/// none are dropped. `None`: not enough bytes yet.
fn take_message(buffer: &mut Vec<u8>) -> Option<Message> {
    let mut at = 0;
    let mut found = None;
    while found.is_none() {
        let Some(start) = buffer[at..].iter().position(|&b| b == START) else {
            at = buffer.len();
            break;
        };
        at += start;
        let b = &buffer[at..];
        if b.len() < 2 {
            break;
        }
        match b[1] {
            FRAME => {
                if b.len() < 11 {
                    break;
                }
                let word = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
                let id = word(6);
                let (bus, len) = (b[10] >> 4, usize::from(b[10] & 0x0F));
                let extended = id & EXTENDED != 0;
                let id = id & !EXTENDED;
                if len > 8 || id > if extended { 0x1FFF_FFFF } else { 0x7FF } {
                    at += 1; // an F1 inside something else
                    continue;
                }
                if b.len() < 11 + len {
                    break;
                }
                if bus == 0 {
                    let data = b[11..11 + len].to_vec();
                    found = Some(Message::Frame(CanFrame { id, extended, data }));
                }
                at += 11 + len;
            }
            GET_BUSES => {
                if b.len() < 12 {
                    break;
                }
                let bus = |i: usize| {
                    let rate = u32::from_le_bytes([b[i + 1], b[i + 2], b[i + 3], b[i + 4]]);
                    let flag = |mask: u8, value: u32| if b[i] & mask != 0 { value } else { 0 };
                    FLAGS_VALID
                        | flag(0x0F, ENABLED)
                        | flag(0x10, LISTEN_ONLY)
                        | flag(0x40, SINGLE_WIRE)
                        | (rate & RATE_MASK)
                };
                found = Some(Message::Buses([bus(2), bus(7)]));
                at += 12;
            }
            ALIVE => {
                if b.len() < 4 {
                    break;
                }
                if b[2..4] == [0xDE, 0xAD] {
                    found = Some(Message::Alive);
                    at += 4;
                } else {
                    at += 1;
                }
            }
            _ => at += 1,
        }
    }
    buffer.drain(..at);
    found
}

impl GvretLink {
    /// Asks the port whether a GVRET board is on it. Gives the port back if
    /// not: the question is noise for any other adapter.
    pub fn probe(serial: Box<dyn Transport>) -> Result<Self, Box<dyn Transport>> {
        let mut port = Port {
            serial,
            buffer: Vec::new(),
        };
        port.serial.flush_input();
        let question = [BINARY_MODE, BINARY_MODE, START, ALIVE];
        if port.serial.write(&question) && port.wait(|m| matches!(m, Message::Alive)).is_some() {
            Ok(GvretLink { port, before: None })
        } else {
            Err(port.serial)
        }
    }
}

impl Port {
    /// The next message, without waiting longer than until `deadline`.
    fn next(&mut self, deadline: u64) -> Option<Message> {
        loop {
            if let Some(message) = take_message(&mut self.buffer) {
                return Some(message);
            }
            let left = deadline.saturating_sub(now_ms());
            // Without time left, what the port holds is still read.
            let chunk = self.serial.read(left.min(50));
            if chunk.is_empty() && now_ms() >= deadline {
                return None;
            }
            if self.buffer.len() > BUFFER_MAX {
                self.buffer.clear();
            }
            self.buffer.extend_from_slice(&chunk);
        }
    }

    fn wait(&mut self, wanted: impl Fn(&Message) -> bool) -> Option<Message> {
        let deadline = now_ms() + ANSWER_MS;
        while now_ms() < deadline {
            let message = self.next(deadline)?;
            if wanted(&message) {
                return Some(message);
            }
        }
        None
    }

    fn buses(&mut self) -> Option<[u32; 2]> {
        self.serial.write(&[START, GET_BUSES]);
        match self.wait(|m| matches!(m, Message::Buses(_)))? {
            Message::Buses(buses) => Some(buses),
            _ => None,
        }
    }

    fn set_buses(&mut self, buses: [u32; 2]) -> bool {
        let mut out = vec![START, SET_BUSES];
        for bus in buses {
            out.extend_from_slice(&bus.to_le_bytes());
        }
        out.push(0);
        self.serial.write(&out)
    }
}

impl RateLink for GvretLink {
    fn start(&mut self, bitrate: u32, listen_only: bool) -> Result<(), StartError> {
        let silent = || {
            StartError::Failed(
                l(
                    "Das GVRET-Interface antwortet nicht mehr.",
                    "The GVRET interface does not answer any more.",
                )
                .into(),
            )
        };
        let before = match self.before {
            Some(before) => before,
            None => self.port.buses().ok_or_else(silent)?,
        };
        self.before = Some(before);
        let mut wanted = FLAGS_VALID | ENABLED | (bitrate & RATE_MASK);
        if listen_only {
            wanted |= LISTEN_ONLY;
        }
        // The second bus keeps its settings.
        if !self.port.set_buses([wanted, before[1]]) {
            return Err(silent());
        }
        // Asked back: a board that does not know "listen only" would take
        // part in the bus at a bit rate that is only being tried.
        let now = self.port.buses().ok_or_else(silent)?[0];
        // Frames from before the change are of the old bit rate.
        self.port.buffer.clear();
        if now == wanted {
            return Ok(());
        }
        self.port.set_buses(before);
        if now & RATE_MASK != bitrate {
            return Err(StartError::BitRate(
                l(
                    "Der Adapter nimmt die Bitrate nicht an.",
                    "The adapter refuses the bit rate.",
                )
                .into(),
            ));
        }
        Err(StartError::NoListening)
    }
}

impl CanLink for GvretLink {
    fn send(&mut self, frame: &CanFrame) -> bool {
        if frame.data.len() > 8 {
            return false;
        }
        let id = frame.id | if frame.extended { EXTENDED } else { 0 };
        let mut out = vec![START, FRAME];
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&[0, frame.data.len() as u8]);
        out.extend_from_slice(&frame.data);
        out.push(0);
        self.port.serial.write(&out)
    }

    fn receive(&mut self, timeout_ms: u64) -> Option<CanFrame> {
        let deadline = now_ms() + timeout_ms;
        loop {
            if let Message::Frame(frame) = self.port.next(deadline)? {
                return Some(frame);
            }
        }
    }

    fn name(&self) -> String {
        format!("GVRET {}", self.port.serial.name())
    }

    fn lost(&mut self) -> bool {
        self.port.serial.lost()
    }
}

impl Drop for GvretLink {
    fn drop(&mut self) {
        if let Some(before) = self.before {
            self.port.set_buses(before);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_found_between_other_bytes() {
        let mut buffer = b"boot text\r\n".to_vec();
        buffer.extend([START, ALIVE, 0xDE, 0xAD]);
        // 0x7E8 on bus 0, time stamp 01020304, two bytes, and the byte
        // behind it.
        buffer.extend([
            START, FRAME, 4, 3, 2, 1, 0xE8, 7, 0, 0, 0x02, 0x41, 0xF1, 0x00,
        ]);
        // The same on bus 1 is not ours; then a 29-bit one.
        buffer.extend([START, FRAME, 0, 0, 0, 0, 0xE8, 7, 0, 0, 0x11, 0x41, 0x00]);
        buffer.extend([START, FRAME, 0, 0, 0, 0, 0x10, 0xF1, 0xDA, 0x98, 0x01, 0x55]);
        assert!(matches!(take_message(&mut buffer), Some(Message::Alive)));
        let Some(Message::Frame(frame)) = take_message(&mut buffer) else {
            panic!("the first frame");
        };
        assert_eq!(
            (frame.id, frame.extended, frame.data),
            (0x7E8, false, vec![0x41, 0xF1])
        );
        let Some(Message::Frame(frame)) = take_message(&mut buffer) else {
            panic!("the second frame");
        };
        assert_eq!((frame.id, frame.extended), (0x18DA_F110, true));
        assert!(take_message(&mut buffer).is_none());
        // Half a frame waits for the rest.
        buffer.extend([START, FRAME, 0, 0, 0]);
        assert!(take_message(&mut buffer).is_none());
        assert_eq!(buffer.len(), 5);
    }

    #[test]
    fn settings_of_both_buses_keep_their_flags() {
        // Bus 0: on, 500000. Bus 1: off, listen only, single wire, 33333.
        let mut buffer = vec![START, GET_BUSES, 0x01];
        buffer.extend(500_000u32.to_le_bytes());
        buffer.push(0x50);
        buffer.extend(33_333u32.to_le_bytes());
        let Some(Message::Buses(buses)) = take_message(&mut buffer) else {
            panic!("the settings");
        };
        assert_eq!(buses[0], FLAGS_VALID | ENABLED | 500_000);
        assert_eq!(buses[1], FLAGS_VALID | LISTEN_ONLY | SINGLE_WIRE | 33_333);
    }
}
