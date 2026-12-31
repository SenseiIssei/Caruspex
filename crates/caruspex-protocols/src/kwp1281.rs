//! KWP1281, VAG's own protocol from roughly 1995 to 2005.
//!
//! Unlike EOBD it reaches every control unit and the services that are not
//! emissions-related: measuring blocks, adaptation channels, output tests and
//! the basic settings used for throttle body adaptation.
//!
//! Why an ELM327 cannot do this: KWP1281 is a block protocol on a single-wire
//! line. The other side acknowledges every single byte with its one's
//! complement before the next one is sent. The ELM327 firmware only knows
//! complete requests and responses and cannot reproduce this byte rhythm.
//! It takes a KKL cable that passes the K-line through raw.

use std::sync::Arc;

use caruspex_data::vag_faults::describe_vag_fault;
use caruspex_i18n::l;
use caruspex_link::ByteStream;
use caruspex_link::timing::sleep_ms;

use crate::functions::{UnitAt, UnitFunction, Way, does};

/// Log callback of the K-line protocols, one finished line per call. Shared,
/// because `VagKLine` hands the same one to whichever protocol it starts.
pub type KLineLog = Arc<dyn Fn(&str) + Send + Sync>;

/// A control unit address on the K-line, the same numbers VCDS uses. Any
/// address can be woken; the known units have names below.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Ecu(pub u8);

// The names of the known units keep the spelling of the former enum variants.
#[allow(non_upper_case_globals)]
impl Ecu {
    pub const Engine: Ecu = Ecu(0x01);
    pub const Gearbox: Ecu = Ecu(0x02);
    pub const Abs: Ecu = Ecu(0x03);
    pub const Airbag: Ecu = Ecu(0x15);
    pub const InstrumentCluster: Ecu = Ecu(0x17);
    pub(crate) const CentralElectrics: Ecu = Ecu(0x09);
    pub(crate) const ComfortSystem: Ecu = Ecu(0x46);
    pub const Immobilizer: Ecu = Ecu(0x25);
    pub(crate) const AirConditioning: Ecu = Ecu(0x08);
    pub(crate) const SteeringWheel: Ecu = Ecu(0x16);
    pub const Radio: Ecu = Ecu(0x56);
    /// Only asked over TP 2.0: the gateway to the diagnostic CAN.
    pub const Gateway: Ecu = Ecu(0x19);
}

impl Ecu {
    /// The address sent as the 5-baud wake-up.
    pub fn address(self) -> u8 {
        self.0
    }

    /// Any address, known or not.
    pub fn from_address(address: u8) -> Ecu {
        Ecu(address)
    }
}

pub fn ecu_name(ecu: Ecu) -> &'static str {
    match ecu {
        Ecu::Engine => l("01 Motor", "01 Engine"),
        Ecu::Gearbox => l("02 Getriebe", "02 Transmission"),
        Ecu::Abs => l("03 Bremsenelektronik (ABS)", "03 Brake electronics (ABS)"),
        Ecu::AirConditioning => l("08 Klimaanlage", "08 Air conditioning"),
        Ecu::CentralElectrics => l("09 Zentralelektrik", "09 Central electrics"),
        Ecu::Airbag => l("15 Airbag", "15 Airbags"),
        Ecu::SteeringWheel => l("16 Lenkradelektronik", "16 Steering wheel electronics"),
        Ecu::InstrumentCluster => l("17 Kombiinstrument", "17 Instrument cluster"),
        Ecu::Immobilizer => l("25 Wegfahrsperre", "25 Immobilizer"),
        Ecu::ComfortSystem => l("46 Komfortsystem", "46 Comfort system"),
        Ecu::Radio => "56 Radio",
        Ecu::Gateway => "19 Gateway",
        _ => l("unbekannt", "unknown"),
    }
}

pub fn known_ecus() -> &'static [Ecu] {
    const LIST: [Ecu; 11] = [
        Ecu::Engine,
        Ecu::Gearbox,
        Ecu::Abs,
        Ecu::AirConditioning,
        Ecu::CentralElectrics,
        Ecu::Airbag,
        Ecu::SteeringWheel,
        Ecu::InstrumentCluster,
        Ecu::Immobilizer,
        Ecu::ComfortSystem,
        Ecu::Radio,
    ];
    &LIST
}

/// The coding in the binary identification block: a zero, then the coding
/// times two and the workshop number in two bytes each (kw1281test, MIT,
/// CodingWscBlock.cs). The lowest bit of the coding belongs to workshop
/// numbers above 65535. The Marelli 4MV engine unit of a VW Golf IV leaves
/// the zero in front out: its last two bytes are the workshop number that
/// other units of the same car give in the long form.
fn coding_of(payload: &[u8]) -> Option<u16> {
    match *payload {
        [0x00, high, low, _, _] | [high @ 0x00, low, _, _] => {
            Some(u16::from_be_bytes([high, low]) >> 1)
        }
        _ => None,
    }
}

/// One identification block as text. The block with the coding and the
/// workshop number is binary (`00 00 50 04 D4`): it is written as hex, so no
/// control characters get into reports and logs (issue 69). The coding
/// stands in front of it as workshop testers show it; the workshop number
/// says who coded the unit and is not spelled out.
fn identification_line(payload: &[u8]) -> String {
    let printable = |b: &u8| (0x20..0x7F).contains(&(b & 0x7F));
    if payload.iter().all(printable) {
        return payload.iter().map(|&b| char::from(b & 0x7F)).collect();
    }
    let hex: Vec<String> = payload.iter().map(|b| format!("{b:02X}")).collect();
    let hex = format!("[{}]", hex.join(" "));
    match coding_of(payload) {
        Some(coding) => format!("{} {coding:05} {hex}", l("Codierung", "Coding")),
        None => hex,
    }
}

/// Block titles of the protocol.
pub mod block {
    pub const CLEAR_FAULTS: u8 = 0x05;
    pub const END_OUTPUT: u8 = 0x06;
    pub const READ_FAULTS: u8 = 0x07;
    pub const ACK: u8 = 0x09;
    pub const ACTUATOR_TEST: u8 = 0x04;
    /// Basic settings.
    pub const BASIC_SETTING: u8 = 0x28;
    /// Read measuring block.
    pub const READ_GROUP: u8 = 0x29;
    // Adaptation titles as in the public KW1281 lists (blafusel.de,
    // kw1281test). Until November 2026 reading used 0x2A, which is "save
    // adaptation": a unit could take it as a save of the channel.
    /// Read an adaptation channel; only this one is used today.
    pub const READ_ADAPTATION: u8 = 0x21;
    pub const ASCII_DATA: u8 = 0xF6;
    pub const FAULT_LIST: u8 = 0xFC;
    pub const GROUP_READING: u8 = 0xE7;
    /// Header of a header+body measuring block: per field the formula, the
    /// first value byte, a table length and the table. Some later units
    /// (ME7 and relatives) answer a group read with this first.
    pub const GROUP_HEADER: u8 = 0x02;
    /// Body of a header+body measuring block: one value byte per field.
    /// Same title as the raw answer to basic settings.
    pub const GROUP_BODY: u8 = 0xF4;
    pub const ADAPTATION_VALUE: u8 = 0xE6;
    pub const NOT_SUPPORTED: u8 = 0x0A;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kwp1281Fault {
    /// VAG's own five-digit number.
    pub code: i32,
    pub status: u8,
    /// The part of the status that says how the part failed, the "008" that
    /// workshop testers print behind the code. The numbers mean something
    /// else in KWP1281 than in KWP2000, so there is no text for them here.
    pub detail: u8,
    /// Plain text, if known.
    pub text: String,
    pub sporadic: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeasuringValue {
    /// "Engine speed"
    pub label: String,
    pub value: f64,
    pub unit: String,
    pub valid: bool,
}

impl Kwp1281Fault {
    /// "01542-008", or "01542" when the unit gives no detail.
    pub fn full_code(&self) -> String {
        if self.detail == 0 {
            format!("{:05}", self.code)
        } else {
            format!("{:05}-{:03}", self.code, self.detail)
        }
    }
}

const BYTE_TIMEOUT_MS: u64 = 1200;
const ACK_TIMEOUT_MS: u64 = 500;
/// How long the answer to an output test step may take to begin: the unit
/// drives an actuator first. kw1281test (MIT) waits eight seconds too.
const ACTUATOR_TIMEOUT_MS: u64 = 8000;
/// Blocks after an output test step, at most, before the unit has to be done.
const ACTUATOR_BLOCKS: usize = 8;
const BLOCK_END: u8 = 0x03;
/// How often a unit may start one block over before the session ends. The
/// Climatronic of issue 69 did so once, three times and at least seven
/// times.
const BLOCK_RESTARTS: usize = 32;

fn hex(value: u8) -> String {
    format!("{value:02X}")
}

/// The two key bytes after the sync byte; the second is only waited for if
/// the first came.
pub(crate) fn read_key_bytes<S: ByteStream + ?Sized>(stream: &mut S) -> Option<(u8, u8)> {
    let key1 = stream.read_byte(1000)?;
    let key2 = stream.read_byte(1000)?;
    Some((key1, key2))
}

fn not_connected() -> String {
    l("Nicht verbunden", "Not connected").to_string()
}

/// The KWP1281 state machine on a K-line. Owns the byte stream; get it back
/// with [`Kwp1281::into_stream`].
pub struct Kwp1281<S: ByteStream> {
    stream: S,
    log: Option<KLineLog>,
    identification: Vec<String>,
    ecu: Ecu,
    counter: u8,
    connected: bool,
    /// The headers of header+body measuring blocks (title 0x02) per group,
    /// newest last. The bodies (title 0xF4) carry only one value byte per
    /// field and need the header of their group; a unit may send it only on
    /// the first read of a group in a session, so the headers of the last
    /// few groups are kept.
    group_headers: Vec<(u8, Vec<u8>)>,
}

/// Headers of measuring blocks kept per session; the KKL pages show up to a
/// handful of groups at a time.
const GROUP_HEADERS_KEPT: usize = 8;

/// The measuring blocks that adapt the throttle body in the engine unit:
/// port and direct injection.
const THROTTLE_GROUPS: [u8; 2] = [60, 98];

/// Whether the output test may run at this control unit, see
/// [`crate::functions`].
pub fn output_test_allowed(ecu: Ecu) -> bool {
    does(
        UnitAt::vag(Way::Kwp1281, ecu.address()),
        UnitFunction::OutputTest,
    )
}

impl<S: ByteStream> Kwp1281<S> {
    pub fn new(stream: S, log: Option<KLineLog>) -> Self {
        Self {
            stream,
            log,
            identification: Vec::new(),
            ecu: Ecu::Engine,
            counter: 0,
            connected: false,
            group_headers: Vec::new(),
        }
    }

    pub fn stream(&self) -> &S {
        &self.stream
    }

    pub fn stream_mut(&mut self) -> &mut S {
        &mut self.stream
    }

    /// The stream back, without signing off (see [`Kwp1281::disconnect`]).
    pub fn into_stream(self) -> S {
        self.stream
    }

    fn log(&self, line: &str) {
        if let Some(log) = &self.log {
            log(line);
        }
    }

    pub fn connected(&self) -> bool {
        self.connected
    }

    pub fn identification(&self) -> &[String] {
        &self.identification
    }

    // --- Byte-by-byte rhythm ------------------------------------------------

    /// On the single-wire line you hear yourself. The echo has to be removed,
    /// otherwise it would be mistaken for the other side's answer.
    fn read_echo(&mut self, expected: u8) -> Result<(), String> {
        if !self.stream.echoes_own_bytes() {
            return Ok(());
        }
        let Some(echo) = self.stream.read_byte(ACK_TIMEOUT_MS) else {
            return Err(format!(
                "{}{}{}",
                l("Kein Echo auf ", "No echo for "),
                hex(expected),
                l(
                    ", hängt das Kabel richtig?",
                    ", is the cable connected properly?"
                )
            ));
        };
        // Issue 132 (ME7.5 on a KKL cable under Linux): after a 0x00 from
        // the control unit, one more 0x00 can wait in front of the echo of
        // our acknowledgement FF, the way a serial port hands over a break
        // or a framing error. The first group of a session had no 0x00 and
        // read fine, the next one failed with "expected FF, got 00". One
        // such stray byte is skipped; the echo has to follow it.
        if echo == 0x00
            && expected != 0x00
            && self.stream.read_byte(ACK_TIMEOUT_MS) == Some(expected)
        {
            self.log(&format!(
                "   {}{}",
                l(
                    "überzähliges 00 vor dem Echo übergangen: ",
                    "stray 00 before the echo skipped: "
                ),
                hex(expected)
            ));
            return Ok(());
        }
        if echo != expected {
            return Err(format!(
                "{}{}{}{}",
                l("Echo passt nicht: erwartet ", "Echo mismatch: expected "),
                hex(expected),
                l(", bekommen ", ", got "),
                hex(echo)
            ));
        }
        Ok(())
    }

    /// Send a byte, discard the echo, then wait for the other side's
    /// complement.
    fn send_byte_acked(&mut self, value: u8) -> Result<(), String> {
        sleep_ms(2); // the control unit needs a short pause between bytes
        if !self.stream.write_byte(value) {
            return Err(l("Senden fehlgeschlagen", "Send failed").to_string());
        }
        self.read_echo(value)?;

        let Some(ack) = self.stream.read_byte(BYTE_TIMEOUT_MS) else {
            return Err(format!(
                "{}{}{}",
                l(
                    "Steuergerät quittiert ",
                    "Control unit does not acknowledge "
                ),
                hex(value),
                l(" nicht", "")
            ));
        };
        let expected = !value;
        if ack != expected {
            return Err(format!(
                "{}{}{}{}",
                l(
                    "Falsche Quittung: erwartet ",
                    "Wrong acknowledgement: expected "
                ),
                hex(expected),
                l(", bekommen ", ", got "),
                hex(ack)
            ));
        }
        Ok(())
    }

    /// Receive a byte and acknowledge it with its complement.
    fn receive_byte_acked(&mut self, send_ack: bool) -> Result<u8, String> {
        self.receive_byte_within(BYTE_TIMEOUT_MS, send_ack)
    }

    fn receive_byte_within(&mut self, timeout_ms: u64, send_ack: bool) -> Result<u8, String> {
        let Some(value) = self.stream.read_byte(timeout_ms) else {
            return Err(l(
                "Steuergerät antwortet nicht mehr",
                "Control unit stopped responding",
            )
            .to_string());
        };
        if !send_ack {
            return Ok(value);
        }

        let ack = !value;
        sleep_ms(2);
        if !self.stream.write_byte(ack) {
            return Err(l(
                "Quittung lässt sich nicht senden",
                "Cannot send acknowledgement",
            )
            .to_string());
        }
        self.read_echo(ack)?;
        Ok(value)
    }

    // --- Blocks -------------------------------------------------------------

    /// Layout: length, counter, title, payload, 0x03. The length counts
    /// everything except itself. The final 0x03 is not acknowledged.
    fn send_block(&mut self, title: u8, payload: &[u8]) -> Result<(), String> {
        let length = (payload.len() + 3) as u8;
        self.counter = self.counter.wrapping_add(1);

        self.log(&format!(
            "   -> Block {}{}{})",
            hex(title),
            l(" (Zähler ", " (counter "),
            hex(self.counter)
        ));

        self.send_byte_acked(length)?;
        self.send_byte_acked(self.counter)?;
        self.send_byte_acked(title)?;
        for &byte in payload {
            self.send_byte_acked(byte)?;
        }

        sleep_ms(2);
        if !self.stream.write_byte(BLOCK_END) {
            return Err(
                l("Blockende lässt sich nicht senden", "Cannot send block end").to_string(),
            );
        }
        self.read_echo(BLOCK_END)
    }

    fn receive_block(&mut self) -> Result<(u8, Vec<u8>), String> {
        self.receive_block_within(BYTE_TIMEOUT_MS)
    }

    /// [`Kwp1281::receive_block`] with its own wait for the first byte.
    ///
    /// The Climatronic of the Audi A6 C5 (issue 69) sometimes breaks a block
    /// off after length and counter and starts it over: `0F 01 0F 01 F6 ..`.
    /// No block has a title equal to its length, so the length in place of
    /// the title, followed by the same counter, is such a start. Without
    /// this the bytes were read shifted and the block had no end.
    fn receive_block_within(&mut self, first_byte_ms: u64) -> Result<(u8, Vec<u8>), String> {
        let length = self.receive_byte_within(first_byte_ms, true)?;
        if length < 3 {
            return Err(format!(
                "{}{}",
                l("Unsinnige Blocklänge ", "Implausible block length "),
                hex(length)
            ));
        }

        self.counter = self.receive_byte_acked(true)?;
        let mut title = self.receive_byte_acked(true)?;
        let mut restarts = 0;
        while title == length {
            restarts += 1;
            if restarts > BLOCK_RESTARTS || self.receive_byte_acked(true)? != self.counter {
                return Err(l(
                    "Das Steuergerät fängt den Block immer wieder von vorn an",
                    "The control unit keeps starting the block over",
                )
                .to_string());
            }
            title = self.receive_byte_acked(true)?;
        }
        if restarts > 0 {
            self.log(&format!(
                "   {}{} {} (x{restarts})",
                l("Blockanfang wiederholt: ", "block start repeated: "),
                hex(length),
                hex(self.counter)
            ));
        }

        let data_bytes = usize::from(length - 3);
        let mut payload = Vec::with_capacity(data_bytes);
        for _ in 0..data_bytes {
            payload.push(self.receive_byte_acked(true)?);
        }

        let end = self.receive_byte_acked(false)?;
        if end != BLOCK_END {
            return Err(format!(
                "{}{}",
                l("Blockende fehlt, stattdessen ", "Block end missing, got "),
                hex(end)
            ));
        }
        self.log(&format!(
            "   <- Block {}, {}{}{}",
            hex(title),
            data_bytes,
            l(" Bytes", " bytes"),
            match title {
                block::GROUP_READING => shown_reading(&payload),
                _ => String::new(),
            }
        ));
        Ok((title, payload))
    }

    // --- Connection ---------------------------------------------------------

    /// Wakes the control unit and reads its identification.
    pub fn connect(&mut self, ecu: Ecu) -> Result<(), String> {
        self.ecu = ecu;
        self.identification.clear();
        self.group_headers.clear();
        self.counter = 0;
        self.connected = false;

        if !self.stream.slow_init(ecu.address()) {
            return Err(format!(
                "{}{}{}",
                l("Steuergerät ", "Control unit "),
                ecu_name(ecu),
                l(
                    " meldet sich nicht.\n  - Zündung an?\n  - Hat das Fahrzeug dieses Steuergerät überhaupt?\n  - Bei neueren Fahrzeugen läuft die Diagnose über CAN, nicht über K-Line.",
                    " does not respond.\n  - Ignition on?\n  - Does the vehicle have this control unit at all?\n  - Newer vehicles are diagnosed over CAN, not over K-Line."
                )
            ));
        }

        // After the wake-up address come the sync byte and two key bytes.
        let sync = self.stream.read_byte(2000);
        if sync != Some(0x55) {
            return Err(format!(
                "{}{})",
                l(
                    "Kein Synchronbyte 0x55 vom Steuergerät (bekommen ",
                    "No sync byte 0x55 from the control unit (got "
                ),
                hex(sync.unwrap_or(0))
            ));
        }
        let Some((key1, key2)) = read_key_bytes(&mut self.stream) else {
            return Err(l("Schlüsselbytes fehlen", "Key bytes missing").to_string());
        };
        self.log(&format!(
            "{}{} {}",
            l("   Schlüsselbytes ", "   Key bytes "),
            hex(key1),
            hex(key2)
        ));

        // The second key byte is sent back inverted.
        sleep_ms(30);
        if !self.stream.write_byte(!key2) {
            return Err(l(
                "Antwort auf die Schlüsselbytes lässt sich nicht senden",
                "Cannot send the reply to the key bytes",
            )
            .to_string());
        }
        self.read_echo(!key2)?;

        self.connected = true;
        if let Err(error) = self.drain_identification() {
            self.connected = false;
            return Err(error);
        }
        Ok(())
    }

    /// Like `connect`, but the caller has already done the wake-up. Needed
    /// when only the key bytes reveal which protocol the control unit speaks.
    pub fn attach(&mut self, ecu: Ecu) -> Result<(), String> {
        self.ecu = ecu;
        self.identification.clear();
        self.group_headers.clear();
        self.counter = 0;
        self.connected = true;
        if let Err(error) = self.drain_identification() {
            self.connected = false;
            return Err(error);
        }
        Ok(())
    }

    /// Right after connecting, the control unit sends its identification as
    /// ASCII blocks until it signals completion with an acknowledgement.
    fn drain_identification(&mut self) -> Result<(), String> {
        for _ in 0..20 {
            let (title, payload) = self.receive_block()?;

            if title == block::ASCII_DATA {
                self.identification.push(identification_line(&payload));
                self.send_block(block::ACK, &[])?;
                continue;
            }
            if title == block::ACK {
                return Ok(());
            }
            // Something unexpected: acknowledge anyway and carry on.
            self.send_block(block::ACK, &[])?;
        }
        Err(l(
            "Das Steuergerät hört nicht auf, sich vorzustellen",
            "The control unit keeps sending identification blocks",
        )
        .to_string())
    }

    pub fn disconnect(&mut self) {
        if !self.connected {
            return;
        }
        let _ = self.send_block(block::END_OUTPUT, &[]);
        self.connected = false;
        self.counter = 0;
    }

    // --- Services -----------------------------------------------------------

    pub fn read_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String> {
        if !self.connected {
            return Err(not_connected());
        }
        self.send_block(block::READ_FAULTS, &[])?;
        self.receive_faults()
    }

    /// The fault list the control unit sends after the block that went out,
    /// up to its acknowledgement.
    fn receive_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String> {
        let mut out = Vec::new();
        for _ in 0..20 {
            let (title, payload) = self.receive_block()?;

            if title == block::FAULT_LIST {
                // Three bytes per fault: two for the number, one for the
                // status.
                for entry in payload.as_chunks::<3>().0 {
                    let code = (i32::from(entry[0]) << 8) | i32::from(entry[1]);
                    if code == 0xFFFF || code == 0 {
                        continue;
                    }
                    out.push(Kwp1281Fault {
                        code,
                        status: entry[2],
                        detail: entry[2] & 0x7F,
                        sporadic: (entry[2] & 0x80) != 0,
                        text: describe_vag_fault(code, i32::from(self.ecu.address())),
                    });
                }
                self.send_block(block::ACK, &[])?;
                continue;
            }
            if title == block::ACK {
                return Ok(out);
            }
            if title == block::NOT_SUPPORTED {
                return Err(l(
                    "Dieses Steuergerät kennt den Dienst nicht",
                    "This control unit does not support the service",
                )
                .to_string());
            }
            self.send_block(block::ACK, &[])?;
        }
        Err(l(
            "Zu viele Blöcke beim Lesen des Fehlerspeichers",
            "Too many blocks while reading the fault memory",
        )
        .to_string())
    }

    /// Some control units answer with the list as it is afterwards. `Err` with
    /// the codes when there are any left in it.
    pub fn clear_faults(&mut self) -> Result<(), String> {
        if !self.connected {
            return Err(not_connected());
        }
        self.send_block(block::CLEAR_FAULTS, &[])?;
        let left = self.receive_faults()?;
        if left.is_empty() {
            return Ok(());
        }
        let codes: Vec<String> = left.iter().map(|f| format!("{:05}", f.code)).collect();
        Err(format!(
            "{}{}",
            l(
                "Nach dem Löschen stehen noch im Speicher: ",
                "Still stored after clearing: "
            ),
            codes.join(", ")
        ))
    }

    /// Read a measuring block, returns up to four values.
    pub fn read_group(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
        if !self.connected {
            return Err(not_connected());
        }
        self.send_block(block::READ_GROUP, &[group])?;

        let (mut title, mut payload) = self.receive_block()?;

        // Header+body units send the layout of the block first (0x02) and
        // the values only on the next request (0xF4). The header stays the
        // same for a group, so it is kept. A unit that sends the header
        // once more gets one more request, not an endless loop.
        for _ in 0..2 {
            if title != block::GROUP_HEADER {
                break;
            }
            self.log(&format!(
                "   {}{}",
                l("Kopf des Messwertblocks ", "Header of measuring block "),
                group
            ));
            self.keep_group_header(group, payload);
            self.send_block(block::READ_GROUP, &[group])?;
            (title, payload) = self.receive_block()?;
        }

        if title == block::NOT_SUPPORTED || title == block::ACK {
            return Err(format!(
                "{}{}{}",
                l("Messwertblock ", "Measuring block "),
                group,
                l(" gibt es hier nicht", " does not exist here")
            ));
        }
        if title == block::GROUP_BODY {
            let Some((_, header)) = self.group_headers.iter().find(|(g, _)| *g == group) else {
                // Without the header of this group the value bytes mean
                // nothing, and the unit sends it only after a new
                // connection.
                return Err(format!(
                    "{}{}{}",
                    l("Messwertblock ", "Measuring block "),
                    group,
                    l(
                        " kam ohne Kopf. Bitte das Steuergerät neu verbinden.",
                        " arrived without its header. Please connect to the control unit again."
                    )
                ));
            };
            return Ok(decode_header_body(header, &payload));
        }
        if title != block::GROUP_READING {
            return Err(format!(
                "{}{}{}",
                l("Unerwartete Antwort ", "Unexpected response "),
                hex(title),
                l(" auf den Messwertblock", " to the measuring block")
            ));
        }
        // Three bytes per display field: formula, value A, value B.
        Ok(payload
            .as_chunks::<3>()
            .0
            .iter()
            .map(|f| decode_measurement(f[0], f[1], f[2]))
            .collect())
    }

    /// Basic settings: the same block as a measuring block, but the control
    /// unit actively regulates: with block 060 or 098 it drives the throttle
    /// body to its end stops and stores the values.
    ///
    /// Nothing else is asked for: in another unit or with another block the
    /// same command adapts something else.
    pub fn basic_setting(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
        if !self.connected {
            return Err(not_connected());
        }
        let unit = UnitAt::vag(Way::Kwp1281, self.ecu.address());
        if !does(unit, UnitFunction::BasicSetting) || !THROTTLE_GROUPS.contains(&group) {
            return Err(l(
                "Nicht gesendet: Die Grundeinstellung gibt es nur beim Motorsteuergerät und nur mit den Messwertblöcken 060 und 098.",
                "Not sent: basic settings are only available for the engine control unit and only with the measuring blocks 060 and 098.",
            )
            .to_string());
        }
        self.send_block(block::BASIC_SETTING, &[group])?;

        let (title, payload) = self.receive_block()?;

        if title == block::NOT_SUPPORTED {
            return Err(format!(
                "{}{}{}",
                l("Grundeinstellung ", "Basic settings "),
                group,
                l(
                    " kennt dieses Steuergerät nicht",
                    " are not supported by this control unit"
                )
            ));
        }
        if title != block::GROUP_READING {
            return Err(format!(
                "{}{}{}",
                l("Unerwartete Antwort ", "Unexpected response "),
                hex(title),
                l(" auf die Grundeinstellung", " to the basic settings")
            ));
        }
        Ok(payload
            .as_chunks::<3>()
            .0
            .iter()
            .map(|f| decode_measurement(f[0], f[1], f[2]))
            .collect())
    }

    /// Read an adaptation channel: the stored value.
    ///
    /// The answer (E6) begins with the channel, then the value in two bytes,
    /// high byte first (kw1281test, `AdaptationResponseBlock`). What the
    /// bytes after that mean is not known from a free source, and no answer
    /// of a real unit is on record, so they are only written to the log.
    pub fn read_adaptation(&mut self, channel: u8) -> Result<i32, String> {
        if !self.connected {
            return Err(not_connected());
        }
        self.send_block(block::READ_ADAPTATION, &[channel])?;

        let (title, payload) = self.receive_block()?;
        let bytes: Vec<String> = payload.iter().map(|b| format!("{b:02X}")).collect();
        let bytes = bytes.join(" ");
        self.log(&format!(
            "   {}{channel}: [{}] {bytes}",
            l("Anpassungskanal ", "Adaptation channel "),
            hex(title),
        ));

        if title == block::NOT_SUPPORTED {
            return Err(format!(
                "{}{}{}",
                l("Anpassungskanal ", "Adaptation channel "),
                channel,
                l(" gibt es hier nicht", " does not exist here")
            ));
        }
        if title != block::ADAPTATION_VALUE {
            return Err(format!(
                "{}{}{}",
                l("Unerwartete Antwort ", "Unexpected response "),
                hex(title),
                l(" auf den Anpassungskanal", " to the adaptation channel")
            ));
        }
        match payload.as_slice() {
            [answered, high, low, ..] if *answered == channel => {
                Ok(i32::from(u16::from_be_bytes([*high, *low])))
            }
            // Too short, or about another channel: no value is better than
            // a wrong one.
            _ => Err(format!(
                "{}{channel}: {bytes}",
                l(
                    "Die Antwort passt nicht zum Anpassungskanal ",
                    "The answer does not match adaptation channel "
                )
            )),
        }
    }

    /// Output test: the control unit cycles through its actuators one by one
    /// and reports the one that is currently active. The request carries a
    /// data byte 00: an engine unit of an Audi A6 C5 (4B0906018CG) answers
    /// it, but not the bare title (issue 69). A unit that refuses it is asked
    /// without the byte.
    ///
    /// Every answer is acknowledged until the unit has nothing more to say,
    /// as with the fault list, before the next step may be asked for: on
    /// that Audi the first step worked and the second got no answer.
    pub fn actuator_test(&mut self) -> Result<String, String> {
        if !self.connected {
            return Err(not_connected());
        }
        if !output_test_allowed(self.ecu) {
            return Err(l(
                "Den Stellgliedtest gibt es nur beim Motor (01), bei der Klimaanlage (08) und bei der Zentralelektrik (09). Er schaltet echte Bauteile und ist darum bei allen anderen Steuergeräten gesperrt.",
                "The output test is only available for the engine (01), the air conditioning (08) and the central electrics (09). It switches real parts, so it is closed for all other control units.",
            )
            .to_string());
        }
        self.send_block(block::ACTUATOR_TEST, &[0x00])?;
        let (mut title, mut payload) = self.receive_block_within(ACTUATOR_TIMEOUT_MS)?;
        if title == block::NOT_SUPPORTED {
            self.send_block(block::ACTUATOR_TEST, &[])?;
            (title, payload) = self.receive_block_within(ACTUATOR_TIMEOUT_MS)?;
        }
        let mut last = title;
        for _ in 0..ACTUATOR_BLOCKS {
            if last == block::ACK || last == block::NOT_SUPPORTED {
                break;
            }
            self.send_block(block::ACK, &[])?;
            (last, _) = self.receive_block_within(ACTUATOR_TIMEOUT_MS)?;
        }

        if title == block::NOT_SUPPORTED {
            return Err(l(
                "Stellglieddiagnose kennt dieses Steuergerät nicht",
                "This control unit does not support the output test",
            )
            .to_string());
        }
        if title == block::ACK {
            return Ok(l("Ende der Stellglieddiagnose", "End of output test").to_string());
        }
        // The control unit names the active actuator either as text or as a
        // two-byte number.
        if title == block::ASCII_DATA {
            return Ok(payload.iter().map(|&b| (b & 0x7F) as char).collect());
        }
        if payload.len() >= 2 {
            let number = (i32::from(payload[0]) << 8) | i32::from(payload[1]);
            return Ok(format!("{}{}", l("Stellglied ", "Actuator "), number));
        }
        Ok(l("unbekanntes Stellglied", "unknown actuator").to_string())
    }

    /// Keeps the connection alive while nothing is being requested. Without
    /// regular traffic the connection drops after about one second. `Err`
    /// with an empty text when not connected.
    pub fn keep_alive(&mut self) -> Result<(), String> {
        if !self.connected {
            return Err(String::new());
        }
        self.send_block(block::ACK, &[])?;
        self.receive_block().map(|_| ())
    }
}

impl<S: ByteStream> Kwp1281<S> {
    /// Keeps the header of `group`, replacing an older one of the same
    /// group; the oldest of other groups goes when there are too many.
    fn keep_group_header(&mut self, group: u8, header: Vec<u8>) {
        self.group_headers.retain(|(g, _)| *g != group);
        if self.group_headers.len() >= GROUP_HEADERS_KEPT {
            self.group_headers.remove(0);
        }
        self.group_headers.push((group, header));
    }
}

// --- Measuring value formulas -------------------------------------------------

/// The values of a header+body measuring block. The header holds per field
/// the formula, the first value byte (NWb), a table length and the table;
/// the body one second value byte (MWb) per field. Formulas 0x8B (engine
/// speed), 0x8C (temperature) and 0x93 (inclination) map MWb through a
/// 17-point table from the header, 0x8D picks a text from a list in it; all
/// others are the usual formulas with NWb and MWb as the two bytes.
pub fn decode_header_body(header: &[u8], body: &[u8]) -> Vec<MeasuringValue> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 2 < header.len() {
        let formula = header[at];
        let nwb = header[at + 1];
        let table_length = usize::from(header[at + 2]);
        let table_end = (at + 3 + table_length).min(header.len());
        let table = &header[at + 3..table_end];
        at += 3 + table_length;

        let Some(&mwb) = body.get(out.len()) else {
            out.push(MeasuringValue {
                label: l("fehlt", "missing").to_string(),
                valid: false,
                ..MeasuringValue::default()
            });
            continue;
        };
        out.push(decode_table_measurement(formula, nwb, mwb, table));
    }
    out
}

/// One field of a header+body block, see [`decode_header_body`].
fn decode_table_measurement(formula: u8, nwb: u8, mwb: u8, table: &[u8]) -> MeasuringValue {
    match formula {
        0x8B | 0x8C | 0x93 => {
            if table.len() != 17 {
                return MeasuringValue {
                    label: l("Tabelle fehlt", "Table missing").to_string(),
                    valid: false,
                    ..MeasuringValue::default()
                };
            }
            // 16 steps of 16 between the table points, linear in between.
            let step = usize::from(mwb / 16).min(15);
            let low = f64::from(table[step]);
            let high = f64::from(table[step + 1]);
            let mapped = low + (high - low) * f64::from(mwb % 16) / 16.0;
            let (value, unit, label) = match formula {
                0x8B => (
                    mapped * f64::from(nwb),
                    "1/min",
                    l("Drehzahl", "Engine speed"),
                ),
                0x8C => (
                    mapped - f64::from(nwb),
                    l("Grad C", "deg C"),
                    l("Temperatur", "Temperature"),
                ),
                _ => (mapped - f64::from(nwb), "%", l("Neigung", "Inclination")),
            };
            MeasuringValue {
                label: label.to_string(),
                value,
                unit: unit.to_string(),
                valid: true,
            }
        }
        0x8D => {
            // Texts separated by 0x03; MWb picks one.
            match table.split(|&b| b == 0x03).nth(usize::from(mwb)) {
                Some(text) if !text.is_empty() => MeasuringValue {
                    label: text.iter().map(|&b| (b & 0x7F) as char).collect(),
                    value: f64::from(mwb),
                    unit: String::new(),
                    valid: true,
                },
                _ => MeasuringValue {
                    label: l("Text fehlt", "Text missing").to_string(),
                    valid: false,
                    ..MeasuringValue::default()
                },
            }
        }
        _ => decode_measurement(formula, nwb, mwb),
    }
}

/// The bytes of a measuring block for the log, formula, A and B per field.
///
/// Without them nobody can tell from a log which value the unit gave and what
/// Caruspex made of it (#647). Two bytes are only shown where the formula says
/// that they are a plain number: a text can be a part of the VIN, 24 is the
/// mileage, and of an unknown formula nobody knows what it holds.
fn shown_reading(payload: &[u8]) -> String {
    let fields: Vec<String> = payload
        .chunks(3)
        .map(|field| match field {
            [formula, a, b] if is_plain_number(*formula) => {
                format!("{} {} {}", hex(*formula), hex(*a), hex(*b))
            }
            [formula, _, _] => format!("{} .. ..", hex(*formula)),
            _ => "..".to_string(),
        })
        .collect();
    match fields.is_empty() {
        true => String::new(),
        false => format!(": {}", fields.join(" ")),
    }
}

/// The formulas of [`decode_measurement`] that are a measured number and
/// nothing about the car or its owner.
const fn is_plain_number(formula: u8) -> bool {
    matches!(
        formula,
        0x00..=0x10
            | 0x12..=0x17
            | 0x19..=0x1C
            | 0x1E
            | 0x1F
            | 0x21..=0x23
            | 0x25
            | 0x27
            | 0x2F
            | 0x31
            | 0x33
            | 0x34
            | 0x37
            | 0x51..=0x53
            | 0x55
    )
}

/// Translate the raw bytes of a measuring block into a number and unit.
///
/// VAG encodes every value with a formula number and two bytes. These are the
/// formulas that actually occur on engine control units.
pub fn decode_measurement(formula: u8, a: u8, b: u8) -> MeasuringValue {
    let da = f64::from(a);
    let db = f64::from(b);
    // Only one free source has the formula, and no car has confirmed it.
    let unconfirmed = |label: &str| format!("{label} ({})", l("unbestätigt", "unconfirmed"));
    // The ESP sensors swing around zero: one signed number, high byte first.
    let signed = f64::from(i16::from_be_bytes([a, b]));
    let (value, unit, label): (f64, &str, String) = match formula {
        0x00 => {
            return MeasuringValue {
                label: l("leer", "empty").to_string(),
                value: 0.0,
                unit: String::new(),
                valid: false,
            };
        }
        0x01 => (0.2 * da * db, "1/min", l("Drehzahl", "Engine speed").into()),
        0x02 => (da * 0.002 * db, "%", l("Anteil", "Ratio").into()),
        0x03 => (
            0.002 * da * db,
            l("Grad", "deg"),
            l("Winkel", "Angle").into(),
        ),
        // Negative: after top dead centre.
        0x04 => (
            (127.0 - db) * 0.01 * da,
            l("Grad v.OT", "deg BTDC"),
            l("Zündwinkel", "Ignition timing").into(),
        ),
        0x05 => (
            da * (db - 100.0) * 0.1,
            l("Grad C", "deg C"),
            l("Temperatur", "Temperature").into(),
        ),
        0x06 => (0.001 * da * db, "V", l("Spannung", "Voltage").into()),
        0x07 => (0.01 * da * db, "km/h", l("Geschwindigkeit", "Speed").into()),
        0x08 => (0.1 * da * db, "", l("Wert", "Value").into()),
        0x09 => (
            (db - 127.0) * 0.02 * da,
            l("Grad", "deg"),
            l("Winkel", "Angle").into(),
        ),
        0x0A => (
            db,
            "",
            if b == 0 {
                l("kalt", "cold")
            } else {
                l("warm", "warm")
            }
            .into(),
        ),
        0x0B => (
            (db - 128.0) * 0.0001 * da + 1.0,
            "",
            l("Faktor", "Factor").into(),
        ),
        0x0C => (0.001 * da * db, "Ohm", l("Widerstand", "Resistance").into()),
        0x0D => ((db - 127.0) * 0.001 * da, "mm", l("Weg", "Travel").into()),
        0x0E => (0.005 * da * db, "bar", l("Druck", "Pressure").into()),
        0x0F => (0.01 * da * db, "ms", l("Zeit", "Time").into()),
        // Eight states, one per bit of B; A tells which of them count.
        0x10 => (db, "", format!("{} {b:08b}", l("Bitmuster", "Bit pattern"))),
        0x12 => (0.04 * da * db, "mbar", l("Druck", "Pressure").into()),
        0x13 => (0.01 * da * db, "l", l("Menge", "Quantity").into()),
        0x14 => (
            da * (db - 128.0) / 128.0,
            "%",
            l("Anpassung", "Adaptation").into(),
        ),
        0x15 => (0.001 * da * db, "V", l("Spannung", "Voltage").into()),
        0x16 => (0.001 * da * db, "ms", l("Zeit", "Time").into()),
        0x17 => (db / 256.0 * da, "%", l("Anteil", "Ratio").into()),
        // The second byte is the coarse one. Measured on the ME7.5 of an Audi
        // TT 8N (issue 132): D6 01 at idle is 2.6 g/s this way round, where
        // VCDS showed 2.3 to 2.4 g/s; the other way round it is 304 g/s.
        0x19 => (
            db * 1.421 + da / 182.0,
            "g/s",
            l("Luftmasse", "Air mass").into(),
        ),
        // A temperature whose zero stands in the first byte. The Marelli 4MV
        // of a VW Golf IV gives 25 and 11 degrees this way in winter.
        0x1A => (
            db - da,
            l("Grad C", "deg C"),
            l("Temperatur", "Temperature").into(),
        ),
        0x1B => (
            (db - 128.0) * 0.01 * da,
            l("Grad v.OT", "deg BTDC"),
            unconfirmed(l("Winkel", "Angle")),
        ),
        0x1C => (db - da, "", l("Differenz", "Difference").into()),
        // Degrees of the crankshaft ("KW", which is not kW), as is 0x22.
        0x1E => (
            da * db / 12.0,
            l("Grad", "deg"),
            unconfirmed(l("Winkel", "Angle")),
        ),
        0x1F => (da * db / 2560.0, "", l("Wert", "Value").into()),
        0x21 => (
            if a == 0 {
                100.0 * db / 255.0
            } else {
                100.0 * db / da
            },
            "%",
            l("Anteil", "Ratio").into(),
        ),
        0x22 => (
            (db - 128.0) * 0.01 * da,
            l("Grad", "deg"),
            l("Winkel", "Angle").into(),
        ),
        0x23 => (da * db / 100.0, "l/h", l("Verbrauch", "Consumption").into()),
        0x24 => (
            da * 2560.0 + db * 10.0,
            "km",
            l("Strecke", "Distance").into(),
        ),
        0x25 => (db, "", l("Bitmuster", "Bit pattern").into()),
        0x27 => (
            db / 256.0 * da,
            "mg/H",
            l("Einspritzmenge", "Injection quantity").into(),
        ),
        // kw1281test (MIT, SensorValue.cs at commit 8257aa9); group 002 of the
        // same 4MV.
        0x2F => ((db - 128.0) * da, "ms", unconfirmed(l("Zeit", "Time"))),
        0x31 => (db / 40.0 * da, "mg/h", l("Menge", "Quantity").into()),
        0x33 => (
            (db - 128.0) * da / 255.0,
            "mg/H",
            l("Menge", "Quantity").into(),
        ),
        0x34 => (
            0.02 * da * db - da,
            "Nm",
            unconfirmed(l("Drehmoment", "Torque")),
        ),
        0x36 => (da * 256.0 + db, "", l("Zähler", "Counter").into()),
        0x37 => (da * db / 200.0, "s", l("Zeit", "Time").into()),
        // Groups 004 and 005 of the MK60 ESP in a VW Golf IV (1C0907379E):
        // signed raw numbers. No free source for the scales is known, so
        // there is no factor and no unit. Turning the steering wheel moved
        // 0x51, pressing the brake pedal 0x53; 0x52 and 0x55 stay without a
        // name until a car shows what moves them.
        0x51 => (signed, "", unconfirmed(l("Lenkung", "Steering"))),
        0x53 => (signed, "", unconfirmed(l("Bremse", "Brake"))),
        0x52 | 0x55 => (
            signed,
            "",
            format!("{}{}", l("Formel ", "Formula "), hex(formula)),
        ),
        _ => (
            da * 256.0 + db,
            "",
            format!("{}{}", l("Formel ", "Formula "), hex(formula)),
        ),
    };
    MeasuringValue {
        label,
        value,
        unit: unit.to_string(),
        valid: value.is_finite(),
    }
}
