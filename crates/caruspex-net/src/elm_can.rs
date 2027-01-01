//! Raw CAN frames through an ELM327 or an STN chip (OBDLink, vLinker), for
//! VAG TP 2.0 ([`crate::tp20::Tp20`]). The user protocol B of these
//! adapters sends any 11-bit frame as it is and prints what comes back, so
//! the transport protocol can be done here. That this reaches TP 2.0
//! control units was shown on an Audi A4 B8 with a vLinker FS (issue 93);
//! this module read engine, ABS and airbag of an Audi A4 B7 (2007) with an
//! OBDLink EX.
//!
//! - `ATPB C0 01`, `ATSPB`: 11-bit ids, as many bytes as given (no padding),
//!   no ISO-TP, 500 kbit/s.
//! - Only two ids come through: the answer to the channel setup (0x200 plus
//!   the address) and the id Caruspex asks the units to send on (0x300). At
//!   38400 baud an adapter cannot pass on a whole busy bus, and a steady
//!   stream is worse than slow: the driver of an FTDI chip hands over nothing
//!   until 4 KB are together or the line is quiet. On an Audi A4 B7, whose
//!   diagnostic socket carries the frames of the drivetrain (280, 288, 320,
//!   380), every answer came half a second late.
//! - After a frame the adapter listens for about a second (`ATSTFF`, no
//!   adaptive timing) and then prints its prompt. A character ends the
//!   listening early; this is how an acknowledgement gets out within the
//!   100 ms a control unit waits. If an answer takes longer than that
//!   second, the adapter is switched to monitoring.
//!
//! It takes a fast way to the adapter: USB and Wi-Fi are fine, a slow
//! Bluetooth adapter may miss the 100 ms. The control unit then repeats its
//! packet, which `Tp20` copes with.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use caruspex_i18n::l;
use caruspex_link::timing::now_ms;
use caruspex_link::{LogFn, Transport};

use crate::can_bus::{CanFrame, CanLink};

/// Reset and identification.
const RESET_MS: u64 = 6000;
/// An AT command.
const COMMAND_MS: u64 = 2000;
/// From the character that ends the listening to the prompt.
const STOP_MS: u64 = 500;
const STOP_AGAIN_MS: u64 = 1500;
/// One look at the port.
const SLICE_MS: u64 = 40;
/// So long after a frame the listening is not ended: the adapter may still
/// be sending it, and would give that up too.
const SENDING_MS: u64 = 15;
/// Frames nobody picked up and answer lines of one command that are kept.
const KEPT_FRAMES: usize = 256;
const KEPT_LINES: usize = 16;
/// Longer than any line the adapter prints for a frame.
const LINE_MAX: usize = 80;

/// What the adapter is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// The prompt is there.
    Ready,
    /// A command or a frame went out, the prompt has not come yet. Received
    /// frames are printed meanwhile.
    Busy,
}

/// An ELM327 as a [`CanLink`] for 11-bit frames at 500 kbit/s. Takes the
/// adapter for itself; dropping it puts the adapter back to automatic
/// protocol search.
pub struct ElmCanLink {
    port: Box<dyn Transport>,
    version: String,
    stn: bool,
    state: State,
    /// The id of ATSH.
    header: Option<u32>,
    line: Vec<u8>,
    lines: Vec<String>,
    frames: VecDeque<CanFrame>,
    /// When the last frame went out, and whether anything came since.
    sent_at: u64,
    heard: bool,
    /// When monitoring began, until a frame comes in.
    monitoring_since: Option<u64>,
    log: Option<LogFn>,
}

/// A frame as the adapter prints it with headers on: the id, with ATD1 the
/// number of bytes, the bytes ("300 7 00 D0 00 03 B9 04 01"). Without
/// spaces the parity of the length tells whether the number is there.
/// Anything else (OK, NO DATA, STOPPED, a line cut off halfway) is `None`.
fn parse_frame(line: &str) -> Option<CanFrame> {
    if !line.bytes().all(|b| b == b' ' || b.is_ascii_hexdigit()) {
        return None;
    }
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let (id, count, bytes) = match tokens[..] {
        [] => return None,
        [all] => {
            let (id, rest) = all.split_at_checked(3)?;
            let (count, bytes) = rest.split_at(rest.len() % 2);
            (id, count, bytes.to_string())
        }
        [id, count, ref bytes @ ..] if count.len() == 1 => (id, count, bytes.concat()),
        [id, ref bytes @ ..] => (id, "", bytes.concat()),
    };
    if id.len() != 3 || bytes.len() > 16 || !bytes.len().is_multiple_of(2) {
        return None;
    }
    let hex = |text: &str| u32::from_str_radix(text, 16).ok();
    let data = (0..bytes.len())
        .step_by(2)
        .map(|at| hex(&bytes[at..at + 2]).map(|b| b as u8))
        .collect::<Option<Vec<u8>>>()?;
    if !count.is_empty() && hex(count)? as usize != data.len() {
        return None;
    }
    let id = hex(id).filter(|&id| id <= 0x7FF)?;
    Some(CanFrame {
        id,
        extended: false,
        data,
    })
}

impl ElmCanLink {
    /// Resets the adapter and switches it to raw frames. Sends nothing to
    /// the car.
    pub fn open(port: Box<dyn Transport>, log: Option<LogFn>) -> Result<Self, String> {
        let mut link = Self {
            port,
            version: String::new(),
            stn: false,
            state: State::Ready,
            header: None,
            line: Vec::new(),
            lines: Vec::new(),
            frames: VecDeque::new(),
            sent_at: 0,
            heard: false,
            monitoring_since: None,
            log,
        };
        // Wi-Fi and Bluetooth adapters greet, and one that was left
        // listening has to stop first.
        link.state = State::Busy;
        link.stop();
        link.port.flush_input();
        link.state = State::Ready;

        let banner = link.command("ATZ", RESET_MS).map(|lines| lines.join(" "));
        let Some(version) = banner.filter(|b| !b.trim().is_empty()) else {
            return Err(l(
                "Der Adapter antwortet nicht.",
                "The adapter does not answer.",
            )
            .to_string());
        };
        if version.contains(char::REPLACEMENT_CHARACTER) {
            return Err(l(
                "Der Adapter antwortet unleserlich, vermutlich passt die Baudrate nicht.",
                "The adapter answers garbled, probably the baud rate does not match.",
            )
            .to_string());
        }
        link.version = version
            .trim()
            .trim_start_matches("ATZ")
            .trim_start()
            .to_string();
        for command in ["ATE0", "ATL0", "ATS1", "ATH1", "ATD1"] {
            link.command(command, COMMAND_MS);
        }
        link.stn = link
            .command("STI", COMMAND_MS)
            .is_some_and(|lines| lines.iter().any(|line| line.contains("STN")));
        if !link.ok("ATPBC001") || !link.ok("ATSPB") {
            return Err(l(
                "Dieser Adapter kann keine rohen CAN-Rahmen senden (Benutzerprotokoll B, ATPB). TP 2.0 geht mit ihm nicht.",
                "This adapter cannot send raw CAN frames (user protocol B, ATPB). TP 2.0 does not work with it.",
            )
            .to_string());
        }
        link.ok("ATCAF0");
        link.ok("ATAT0");
        link.ok("ATSTFF");
        // An STN chip drops raw frames that match no pass filter; STFPA is
        // the newer name of STFAP.
        let filtered = link.stn && (link.ok("STFPA 0200,0600") || link.ok("STFAP 0200,0600"));
        if !filtered {
            link.ok("ATCF200");
            link.ok("ATCM600");
        }
        Ok(link)
    }

    /// "ELM327 v1.5"
    pub fn version(&self) -> &str {
        &self.version
    }

    fn log(&self, line: &str) {
        if let Some(log) = &self.log {
            log(line);
        }
    }

    fn line_done(&mut self) {
        if self.line.is_empty() {
            return;
        }
        let text = String::from_utf8_lossy(&self.line).trim().to_string();
        self.line.clear();
        if text.is_empty() {
            return;
        }
        if let Some(frame) = parse_frame(&text) {
            if self.frames.len() == KEPT_FRAMES {
                self.frames.pop_front();
            }
            self.frames.push_back(frame);
            self.monitoring_since = None;
            return;
        }
        self.log(&format!("   ELM <- {text}"));
        if self.lines.len() < KEPT_LINES {
            self.lines.push(text);
        }
    }

    /// Reads once, for at most `wait_ms`, and sorts what came.
    fn pump(&mut self, wait_ms: u64) {
        let chunk = self.port.read(wait_ms);
        self.heard |= !chunk.is_empty();
        for byte in chunk {
            match byte {
                b'>' => {
                    self.line_done();
                    self.state = State::Ready;
                }
                b'\r' | b'\n' => self.line_done(),
                0 => {} // some adapters slip these in
                _ if self.line.len() < LINE_MAX => self.line.push(byte),
                _ => {}
            }
        }
    }

    /// Waits for the prompt.
    fn wait_ready(&mut self, timeout_ms: u64) -> bool {
        let deadline = now_ms() + timeout_ms;
        while self.state == State::Busy {
            let now = now_ms();
            if now >= deadline || self.port.lost() {
                return false;
            }
            self.pump((deadline - now).min(SLICE_MS));
        }
        true
    }

    /// Ends whatever the adapter is doing. Frames it still prints are kept.
    /// The character is a space: should the prompt be on its way already, it
    /// only leads the next command, while a carriage return would send the
    /// last frame again.
    fn stop(&mut self) -> bool {
        if !self.heard {
            let due = self.sent_at + SENDING_MS;
            while self.state == State::Busy && !self.heard && now_ms() < due {
                self.pump(due - now_ms().min(due));
            }
        }
        if self.state == State::Ready {
            return true;
        }
        if !self.port.write(b" ") {
            return false;
        }
        // For an adapter that wants to see a carriage return.
        self.wait_ready(STOP_MS) || (self.port.write(b"\r") && self.wait_ready(STOP_AGAIN_MS))
    }

    fn write_line(&mut self, text: &str) -> bool {
        let mut bytes = text.as_bytes().to_vec();
        bytes.push(b'\r');
        self.lines.clear();
        self.heard = false;
        self.state = State::Busy;
        self.port.write(&bytes)
    }

    /// The answer to an AT or ST command; `None` without a prompt.
    fn command(&mut self, command: &str, timeout_ms: u64) -> Option<Vec<String>> {
        if !self.stop() {
            return None;
        }
        self.log(&format!("   ELM -> {command}"));
        if !self.write_line(command) || !self.wait_ready(timeout_ms) {
            return None;
        }
        Some(std::mem::take(&mut self.lines))
    }

    fn ok(&mut self, command: &str) -> bool {
        self.command(command, COMMAND_MS)
            .is_some_and(|lines| lines.iter().any(|line| line.contains("OK")))
    }
}

/// The port of a session that goes on afterwards.
struct Lent(Arc<Mutex<Box<dyn Transport>>>);

impl Lent {
    fn port(&self) -> MutexGuard<'_, Box<dyn Transport>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Transport for Lent {
    fn write(&mut self, data: &[u8]) -> bool {
        self.port().write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.port().read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.port().flush_input();
    }
    fn name(&self) -> String {
        self.port().name()
    }
    fn lost(&mut self) -> bool {
        self.port().lost()
    }
}

/// The port of an ELM327 session, lent for something the session cannot do:
/// [`ElmCanLink`], [`crate::StnKLine`]. The adapter needs a reset afterwards
/// ([`caruspex_link::Elm327::take_up_again`]).
pub struct LentPort(Arc<Mutex<Box<dyn Transport>>>);

impl LentPort {
    pub fn new(port: Box<dyn Transport>) -> Self {
        Self(Arc::new(Mutex::new(port)))
    }

    /// The port for one user. One after the other: whoever has it gives it
    /// back by dropping it.
    pub fn port(&self) -> Box<dyn Transport> {
        Box::new(Lent(self.0.clone()))
    }

    /// The port itself. `None` only while somebody still has it.
    pub fn back(self) -> Option<Box<dyn Transport>> {
        Some(
            Arc::into_inner(self.0)?
                .into_inner()
                .unwrap_or_else(|e| e.into_inner()),
        )
    }
}

/// A [`LentPort`] for as long as `work` runs, which gets it as often as it
/// asks. `None` only when `work` kept one.
pub fn lend_port(
    port: Box<dyn Transport>,
    work: impl FnOnce(&dyn Fn() -> Box<dyn Transport>),
) -> Option<Box<dyn Transport>> {
    let lent = LentPort::new(port);
    work(&|| lent.port());
    lent.back()
}

impl CanLink for ElmCanLink {
    fn listen_to(&mut self, ids: &[u32]) {
        let Some((&first, more)) = ids.split_first() else {
            return;
        };
        if self.stn {
            // STFPC is the newer name of STFCP: clear all pass filters.
            let cleared = self.ok("STFPC") || self.ok("STFCP");
            if cleared
                && ids.iter().all(|id| {
                    self.ok(&format!("STFPA {id:04X},07FF"))
                        || self.ok(&format!("STFAP {id:04X},07FF"))
                })
            {
                return;
            }
        }
        // An ELM327 has one filter: what the ids have in common.
        let mask = more
            .iter()
            .fold(0x7FF, |mask, id| mask & !(first ^ id) & 0x7FF);
        self.ok(&format!("ATCF{:03X}", first & mask));
        self.ok(&format!("ATCM{mask:03X}"));
    }

    fn send(&mut self, frame: &CanFrame) -> bool {
        if frame.extended || frame.id > 0x7FF || frame.data.is_empty() || frame.data.len() > 8 {
            return false;
        }
        if self.header != Some(frame.id) {
            self.header = None;
            if !self.ok(&format!("ATSH{:03X}", frame.id)) {
                return false;
            }
            self.header = Some(frame.id);
        }
        if !self.stop() {
            return false;
        }
        let text: String = frame.data.iter().map(|b| format!("{b:02X}")).collect();
        let sent = self.write_line(&text);
        self.sent_at = now_ms();
        sent
    }

    fn receive(&mut self, timeout_ms: u64) -> Option<CanFrame> {
        let deadline = now_ms() + timeout_ms;
        loop {
            if let Some(frame) = self.frames.pop_front() {
                return Some(frame);
            }
            let now = now_ms();
            if now >= deadline {
                // What has come in already still counts.
                if self.state == State::Busy {
                    self.pump(1);
                }
                return self.frames.pop_front();
            }
            if self.port.lost() {
                return None;
            }
            if self.state == State::Ready {
                // Over at once and without a frame: an adapter that cannot
                // monitor says "?" or "OK". Asked again without a pause it
                // would be asked thousands of times a second.
                let began = self.monitoring_since.take();
                if began.is_some_and(|at| now < at + SLICE_MS) {
                    self.pump((deadline - now).min(SLICE_MS));
                    continue;
                }
                // The adapter has stopped listening. STM keeps the filter,
                // STMA and on an STN chip ATMA do not.
                let monitor = if self.stn { "STM" } else { "ATMA" };
                if !self.write_line(monitor) {
                    return None;
                }
                self.monitoring_since = Some(now);
            }
            self.pump((deadline - now).min(SLICE_MS));
        }
    }

    fn name(&self) -> String {
        format!("{}, {}", self.port.name(), self.version)
    }

    fn lost(&mut self) -> bool {
        self.port.lost()
    }
}

impl Drop for ElmCanLink {
    fn drop(&mut self) {
        // ATSP is remembered by the adapter: without this the next program
        // would find it in the user protocol.
        if !self.port.lost() {
            self.command("ATSP0", COMMAND_MS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_frame;

    #[test]
    fn lines_with_and_without_spaces_and_count() {
        for line in [
            "219 7 00 D0 00 03 B9 04 01",
            "219 00 D0 00 03 B9 04 01",
            "219700D00003B90401",
            "21900D00003B90401",
        ] {
            let frame = parse_frame(line).expect(line);
            assert_eq!(frame.id, 0x219, "{line}");
            assert_eq!(frame.data, [0x00, 0xD0, 0x00, 0x03, 0xB9, 0x04, 0x01]);
        }
        let ack = parse_frame("300 1 B1").unwrap();
        assert_eq!((ack.id, ack.data), (0x300, vec![0xB1]));
    }

    #[test]
    fn everything_else_is_no_frame() {
        for line in [
            "OK",
            "?",
            "NO DATA",
            "STOPPED",
            "CAN ERROR",
            "BUFFER FULL",
            "ELM327 v1.5",
            "",
            "21",
            // Cut off by the character that ends the listening.
            "300 8 21 00 08 58",
            "300 8 21 00 08 58 02 02 14 2",
            // Nine bytes, and an id beyond 11 bits.
            "300 00 01 02 03 04 05 06 07 08",
            "FFF 1 B1",
        ] {
            assert_eq!(parse_frame(line), None, "{line}");
        }
    }
}
