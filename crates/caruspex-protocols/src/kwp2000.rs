//! KWP2000 on the K-line, VAG's successor to KWP1281.
//!
//! Control units switched over from about 2001. The Audi A2 sits right on the
//! boundary: the 1.4 with port injection mostly still speaks KWP1281, the
//! 1.6 FSI with its Bosch MED mostly already KWP2000.
//!
//! Unlike KWP1281 this is not a block protocol with an acknowledgement per
//! byte; whole messages with header and checksum are sent instead:
//!
//! ```text
//!     [Format] [Target] [Source] [Data ...] [Checksum]
//! ```
//!
//! The format byte carries the data length in its lower six bits.
//!
//! A control unit may answer one request with several messages, each up to
//! P2max (50 ms) after the one before it (ISO 14230-2).

use caruspex_data::dtc::describe_dtc;
use caruspex_data::vag_faults::{describe_vag_fault, vag_code_from_sae};
use caruspex_i18n::l;
use caruspex_link::ByteStream;
use caruspex_link::guard::{may_reach_a_car, service_refused};
use caruspex_link::timing::{clock_us, sleep_ms};

use crate::kwp1281::{
    Ecu, KLineLog, Kwp1281Fault, MeasuringValue, decode_measurement, ecu_name, read_key_bytes,
};
use crate::uds::cut_list_error;

/// The two key bytes after the wake-up address tell which protocol the
/// control unit speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum KLineProtocol {
    #[default]
    Unknown,
    Kwp1281,
    Kwp2000,
}

/// Services that VAG control units offer over KWP2000.
pub mod service {
    pub const START_DIAGNOSTIC_SESSION: u8 = 0x10;
    pub const CLEAR_DIAGNOSTIC_INFORMATION: u8 = 0x14;
    pub const READ_DTC_BY_STATUS: u8 = 0x18;
    pub const READ_ECU_IDENTIFICATION: u8 = 0x1A;
    pub const READ_DATA_BY_LOCAL_ID: u8 = 0x21;
    pub const TESTER_PRESENT: u8 = 0x3E;
    pub const STOP_COMMUNICATION: u8 = 0x82;
    pub const NEGATIVE: u8 = 0x7F;
}

/// Session types. 0x89 is the usual diagnostic session at VAG, and the only
/// one Caruspex opens: free sources name 0x85 the programming session and
/// 0x86 the engineering mode (pq-flasher, MIT), and none says which one the
/// basic settings need.
pub mod session {
    pub const DIAGNOSTICS: u8 = 0x89;
}

/// Lets a request to a VAG unit over KWP2000 pass, on the K-line and on
/// TP 2.0: what only reads, clearing the fault memory, the start and end of
/// the connection (81 to 83), and no other session than
/// [`session::DIAGNOSTICS`].
pub(crate) fn check_request(payload: &[u8]) -> Result<(), String> {
    match payload {
        [service::START_DIAGNOSTIC_SESSION, rest @ ..] => {
            if *rest == [session::DIAGNOSTICS] {
                Ok(())
            } else {
                Err(session_not_opened())
            }
        }
        [] | [0x81..=0x83, ..] => Ok(()),
        _ if may_reach_a_car(payload) => Ok(()),
        [service, ..] => Err(service_refused(*service)),
    }
}

/// Why a diagnostic session is not opened.
pub(crate) fn session_not_opened() -> String {
    l(
        "Nicht gesendet: Diese Diagnosesitzung öffnet Caruspex nicht.",
        "Not sent: Caruspex does not open this diagnostic session.",
    )
    .to_string()
}

/// Why there are no basic settings over KWP2000: KWP1281 has a command of
/// its own for them, KWP2000 needs another session, and which one is safe is
/// not known from a free source.
pub fn no_basic_setting() -> String {
    l(
        "Bei diesem Auto kann Caruspex die Drosselklappe noch nicht anlernen. Das Steuergerät spricht KWP2000, und dafür ist kein sicherer Weg belegt.",
        "Caruspex cannot adapt the throttle body of this car yet. The control unit speaks KWP2000, and no safe way is documented for that.",
    )
    .to_string()
}

const BYTE_TIMEOUT_MS: u64 = 1200;
const ECHO_TIMEOUT_MS: u64 = 600;
const INTER_BYTE_GAP_MS: u64 = 5;
/// The line counts as quiet when nothing came for this long: P2max = 50 ms
/// between two messages of the unit, 16 ms the latency timer of an FTDI
/// chip, and some margin. The unit has then also given up on a request that
/// broke off (P4max = 20 ms).
const QUIET_MS: u64 = 80;
/// How long the answer may take after 7F xx 78 (response pending): P2*max
/// of ISO 14230-2.
const PENDING_MS: u64 = 5000;
/// P3min of ISO 14230-2: a unit need not hear a request that starts sooner
/// after its last answer. Nothing else on the way keeps this pause, a J2534
/// device is told not to (KWP1281 on the same line has no time for it).
const REQUEST_PAUSE_US: u64 = 55_000;
/// Messages to read at most while waiting for the answer to a request. A
/// unit may say 7F xx 78 again and again while it clears its memory.
pub(crate) const ANSWER_ROUNDS: usize = 25;
/// More messages to one request than any unit is expected to send.
const MORE_MESSAGES: usize = 16;
/// Bytes to discard at most while waiting for a quiet line: about a second
/// at 10400 baud.
const DISCARD_MAX: usize = 1024;

fn hex2(value: u8) -> String {
    format!("{value:02X}")
}

fn no_session() -> String {
    l("Keine Sitzung offen", "No session open").to_string()
}

pub fn protocol_from_key_bytes(key1: u8, key2: u8) -> KLineProtocol {
    // The seventh bit is parity in each case and gets in the way of comparing.
    let k1 = key1 & 0x7F;
    let k2 = key2 & 0x7F;

    // 0x01 0x0A identifies the old block-protocol control units. The
    // Climatronic of the Audi TT 8N and A6 C5 sends 0x01 0x05 and then
    // speaks the same block protocol (issue 136).
    if k1 == 0x01 && (k2 == 0x0A || k2 == 0x05) {
        return KLineProtocol::Kwp1281;
    }
    // 0x6B 0x0F and relatives stand for KWP2000.
    if k1 == 0x6B || k1 == 0x0F || k1 == 0x6D || k1 == 0x6E {
        return KLineProtocol::Kwp2000;
    }
    // Anything with the upper bit set in the second key byte also speaks
    // KWP2000, in our experience.
    if k2 == 0x0F || k2 == 0x8F {
        return KLineProtocol::Kwp2000;
    }
    KLineProtocol::Unknown
}

/// The KWP2000 key word of the two key bytes, as VAG and kw1281test count
/// it: 6B 8F is 2027, EF 8F is 2031.
pub fn key_word(key1: u8, key2: u8) -> u16 {
    (u16::from(key2 & 0x7F) << 7) | u16::from(key1 & 0x7F)
}

/// Header addresses to try for a KWP2000 unit woken at `wake_address`, in
/// order. Most units listen on their wake-up address. Two are known not to
/// (kw1281test, Kwp2000Addressing, read as protocol knowledge; confirmed on
/// an Audi TT 8N in issue 72): the MK60 ABS/ESP woken at 0x03 only answers
/// at 0x28, and EDC16 woken at 0x01 with key word 2031 only at 0x10. The
/// instrument cluster of an Audi A4 B7 (2007) only answered at 0x61, the
/// immobilizer in it, woken at 0x25, at 0xC0. Their
/// SAE J2178 address comes second, so a unit that does answer at its
/// wake-up address loses no time.
pub fn header_addresses(wake_address: u8, key1: u8, key2: u8) -> Vec<u8> {
    let fallback = match (wake_address, key_word(key1, key2)) {
        (0x03, _) => Some(0x28),
        (0x01, 2031) => Some(0x10),
        (0x17, _) => Some(0x61),
        (0x25, _) => Some(0xC0),
        _ => None,
    };
    std::iter::once(wake_address).chain(fallback).collect()
}

pub fn protocol_label(protocol: KLineProtocol) -> &'static str {
    match protocol {
        KLineProtocol::Kwp1281 => l("KWP1281 (Blockprotokoll)", "KWP1281 (block protocol)"),
        KLineProtocol::Kwp2000 => "KWP2000 (ISO 14230)",
        KLineProtocol::Unknown => l("unbekannt", "unknown"),
    }
}

/// Wakes a control unit with the 5-baud address and reads the key bytes.
/// Afterwards it is clear which protocol is used: the key bytes and the
/// protocol come back. Both protocols share this start, which is why it
/// lives here in one place.
///
/// The start is the same for both protocols: wake-up address at 5 baud, then
/// the control unit responds with the sync byte 0x55 and two key bytes. The
/// tester answers with the inverted second key byte. Only after that do the
/// paths diverge.
pub fn wake_up_kline<S: ByteStream + ?Sized>(
    stream: &mut S,
    ecu: Ecu,
    log: Option<&KLineLog>,
) -> Result<(u8, u8, KLineProtocol), String> {
    wake_up_kline_detailed(stream, ecu, log, false).map_err(WakeFailure::into_text)
}

/// Why a wake-up failed. A byte other than the sync byte 0x55 usually means
/// the unit talks at another baud rate after the address (4800, 9600 or
/// 10400), so that case is told apart from the rest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WakeFailure {
    /// A byte came back, but not 0x55: the byte and the text about it.
    WrongSync(u8, String),
    /// The sync byte was right, but the second key byte came with a wrong bit.
    WrongKey(String),
    /// Nothing came back at all.
    Silent(String),
    /// The unit answered, but the start went wrong after that.
    Other(String),
}

impl WakeFailure {
    pub fn into_text(self) -> String {
        match self {
            Self::WrongSync(_, text)
            | Self::WrongKey(text)
            | Self::Silent(text)
            | Self::Other(text) => text,
        }
    }
}

/// The first byte after the wake-up address. A 0x00 is what is left of the
/// address itself (its breaks come back as 0x00), never a sync byte at a
/// wrong rate, so it is skipped; a line that only sends those is silent.
fn read_sync_byte<S: ByteStream + ?Sized>(stream: &mut S) -> Option<u8> {
    (0..10)
        .map_while(|_| stream.read_byte(2000))
        .find(|&byte| byte != 0x00)
}

/// [`wake_up_kline`], telling a wrong sync byte apart from other failures.
///
/// With `check_key` a second key byte that was misheard is not answered. Key
/// bytes have seven bits and odd parity (ISO 14230-2, and 01 8A of KWP1281),
/// and the unit only goes on when it gets that byte back inverted. For callers
/// that wake the unit again then.
pub fn wake_up_kline_detailed<S: ByteStream + ?Sized>(
    stream: &mut S,
    ecu: Ecu,
    log: Option<&KLineLog>,
    check_key: bool,
) -> Result<(u8, u8, KLineProtocol), WakeFailure> {
    let other = |text: &str| WakeFailure::Other(text.to_string());
    if !stream.slow_init(ecu.address()) {
        return Err(WakeFailure::Silent(format!(
            "{}{}{}",
            l("Steuergerät ", "Control unit "),
            ecu_name(ecu),
            l(
                " meldet sich nicht.\n  - Zündung an?\n  - Hat das Fahrzeug dieses Steuergerät überhaupt?\n  - Bei neueren Fahrzeugen läuft die Diagnose über CAN, nicht K-Line.",
                " does not respond.\n  - Ignition on?\n  - Does the vehicle have this control unit at all?\n  - Newer vehicles are diagnosed over CAN, not K-Line."
            )
        )));
    }

    match read_sync_byte(stream) {
        Some(0x55) => {}
        Some(byte) => {
            return Err(WakeFailure::WrongSync(
                byte,
                format!(
                    "{}{})",
                    l(
                        "Kein Synchronbyte 0x55 vom Steuergerät (bekommen ",
                        "No sync byte 0x55 from the control unit (got "
                    ),
                    hex2(byte)
                ),
            ));
        }
        // Silence, told apart from a garbled byte: the two point to
        // different causes.
        None => {
            return Err(WakeFailure::Silent(
                l(
                    "Steuergerät antwortet nicht",
                    "Control unit does not respond",
                )
                .to_string(),
            ));
        }
    }
    let Some((key1, key2)) = read_key_bytes(stream) else {
        return Err(other(l("Schlüsselbytes fehlen", "Key bytes missing")));
    };

    let protocol = protocol_from_key_bytes(key1, key2);
    if let Some(log) = log {
        log(&format!(
            "{}{} {} -> {}",
            l("   Schlüsselbytes ", "   Key bytes "),
            hex2(key1),
            hex2(key2),
            protocol_label(protocol)
        ));
    }

    if check_key && key2.count_ones() % 2 == 0 {
        return Err(WakeFailure::WrongKey(format!(
            "{}{} {})",
            l(
                "Schlüsselbytes verstümmelt (bekommen ",
                "Garbled key bytes (got "
            ),
            hex2(key1),
            hex2(key2)
        )));
    }

    sleep_ms(30);
    let answer = !key2;
    if !stream.write_byte(answer) {
        return Err(other(l(
            "Antwort auf die Schlüsselbytes lässt sich nicht senden",
            "Cannot send the reply to the key bytes",
        )));
    }
    if stream.echoes_own_bytes() && stream.read_byte(600) != Some(answer) {
        return Err(other(l(
            "Kein sauberes Echo auf die Antwort",
            "No clean echo of the reply",
        )));
    }

    // KWP2000 control units then also send the inverted address. If it is
    // missing that is no big deal, so only listen briefly.
    if protocol == KLineProtocol::Kwp2000 {
        let _inverted_address = stream.read_byte(400);
    }

    if protocol == KLineProtocol::Unknown {
        return Err(WakeFailure::Other(format!(
            "{}{} {}{}",
            l("Unbekannte Schlüsselbytes ", "Unknown key bytes "),
            hex2(key1),
            hex2(key2),
            l(
                ". Das Steuergerät spricht weder KWP1281 noch KWP2000 so, wie erwartet.",
                ". The control unit speaks neither KWP1281 nor KWP2000 as expected."
            )
        )));
    }
    Ok((key1, key2, protocol))
}

/// Plain-text reason for a rejected request.
pub fn negative_response_text(code: u8) -> String {
    match code {
        0x10 => l("Dienst abgelehnt", "Service rejected").to_string(),
        0x11 => l("Dienst wird nicht unterstützt", "Service not supported").to_string(),
        0x12 => l(
            "Unterfunktion wird nicht unterstützt",
            "Sub-function not supported",
        )
        .to_string(),
        0x21 => l(
            "Steuergerät beschäftigt, später erneut versuchen",
            "Control unit busy, try again later",
        )
        .to_string(),
        0x22 => l(
            "Bedingungen stimmen nicht (Motor läuft? Zündung aus?)",
            "Conditions not correct (engine running? ignition off?)",
        )
        .to_string(),
        0x31 => l(
            "Angefragter Wert liegt außerhalb des Bereichs",
            "Requested value is out of range",
        )
        .to_string(),
        0x33 => l(
            "Zugriff verweigert, Freischaltcode nötig",
            "Access denied, security code required",
        )
        .to_string(),
        0x35 => l("Ungültiger Schlüssel", "Invalid key").to_string(),
        0x78 => l(
            "Antwort dauert länger, Steuergerät arbeitet noch",
            "Response pending, control unit still working",
        )
        .to_string(),
        _ => format!(
            "{}{}",
            l("Ablehnungsgrund 0x", "Rejection reason 0x"),
            hex2(code)
        ),
    }
}

/// A KWP2000 fault entry takes three bytes: two for the number, one for the
/// status. `ecu_address` is the address of the reporting control unit; it
/// decides what a VAG number means. -1 if unknown.
pub(crate) fn decode_kwp2000_fault(
    high: u8,
    low: u8,
    status: u8,
    ecu_address: i32,
) -> Kwp1281Fault {
    let code = (i32::from(high) << 8) | i32::from(low);
    Kwp1281Fault {
        code,
        status,
        // Bits 0 to 3 are the symptom of ISO 14230-3.
        detail: status & 0x0F,
        // Bits 5 and 6 are the storage state of ISO 14230-3, both set means
        // present right now. Bit 7 is the warning lamp, whatever the state.
        sporadic: (status & 0x60) != 0x60,
        text: describe_vag_fault(code, ecu_address),
    }
}

/// The readable text of a ReadEcuIdentification 0x9B answer (part number
/// and description), service byte first.
///
/// After the part number (12 characters) and the version (4) come ten bytes
/// with the coding and the workshop number, then the description. They are no
/// text: an Audi A4 B7 has `03 00 00 48 01 5B 38 DE 2B 67` there, which would
/// read as "H[8^+g".
pub(crate) fn identification_text(reply: &[u8]) -> String {
    let text = |bytes: &[u8]| -> String {
        bytes
            .iter()
            .map(|&b| b & 0x7F)
            .filter(|&c| (0x20..0x7F).contains(&c))
            .map(char::from)
            .collect()
    };
    let is_text = |b: &u8| (0x20..0x7F).contains(b);
    if let Some((head, rest)) = reply.split_at_checked(18)
        && let Some((coding, description)) = rest.split_at_checked(10)
        && !coding.iter().all(is_text)
        && description.iter().all(is_text)
    {
        return format!("{} {}", text(&head[1..]), text(description));
    }
    text(reply.get(1..).unwrap_or_default())
}

/// Whether a ReadDTCByStatus answer has all the entries it announces.
pub(crate) fn list_is_whole(reply: &[u8]) -> bool {
    reply
        .get(1)
        .is_none_or(|&count| reply.len() >= 2 + usize::from(count) * 3)
}

/// [`cut_list_error`] with the codes of `faults`.
pub(crate) fn cut_kwp_list(faults: &[Kwp1281Fault]) -> String {
    let codes: Vec<String> = faults.iter().map(|f| format!("{:05}", f.code)).collect();
    cut_list_error(codes.iter().map(String::as_str))
}

/// The entries of a ReadDTCByStatus answer (0x58, count, three bytes per
/// fault) from the control unit at `ecu_address`.
pub(crate) fn faults_from_reply(reply: &[u8], ecu_address: u8) -> Vec<Kwp1281Fault> {
    let mut out = Vec::new();
    if reply.len() < 2 {
        return out; // response without entries
    }
    let count = usize::from(reply[1]);
    for i in 0..count {
        let at = 2 + i * 3;
        if at + 2 >= reply.len() {
            break;
        }
        let fault = decode_kwp2000_fault(
            reply[at],
            reply[at + 1],
            reply[at + 2],
            i32::from(ecu_address),
        );
        if fault.code != 0 && fault.code != 0xFFFF {
            out.push(fault);
        }
    }
    out
}

/// The same from the answer to `18 00`, where the codes are those of SAE J2012
/// (0x0299 is P0299). Engine units with EDC16 only know this list.
pub(crate) fn sae_faults_from_reply(reply: &[u8]) -> Vec<Kwp1281Fault> {
    reply
        .get(2..)
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .iter()
        .take(reply.get(1).map_or(0, |&count| usize::from(count)))
        .filter(|entry| entry[..2] != [0, 0] && entry[..2] != [0xFF, 0xFF])
        .map(|&[high, low, status]| {
            let raw = u16::from_be_bytes([high, low]);
            let mut fault = decode_kwp2000_fault(high, low, status, -1);
            if let Some(code) = vag_code_from_sae(raw) {
                fault.code = code;
                fault.text = describe_vag_fault(code, -1);
            } else {
                let letter = ['P', 'C', 'B', 'U'][usize::from(high >> 6)];
                let code = format!("{letter}{:04X}", raw & 0x3FFF);
                fault.text = format!("{code} - {}", describe_dtc(&code));
            }
            fault
        })
        .collect()
}

/// The values of a ReadDataByLocalIdentifier answer: 0x61, group number,
/// then three bytes per display field.
pub(crate) fn values_from_reply(reply: &[u8]) -> Vec<MeasuringValue> {
    reply
        .get(2..)
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|f| decode_measurement(f[0], f[1], f[2]))
        .collect()
}

/// ISO 14230-2 checksum: the sum of every byte before it, modulo 256.
pub fn kwp_checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |sum, &b| sum.wrapping_add(b))
}

/// A KWP2000 message with address header: format byte (0x80 plus the
/// data length), target, source, data and checksum. Data longer than 63
/// bytes moves its length into a byte of its own after the addresses.
/// VAG and BMW frame it the same way on the K-line, BMW-FAST too.
pub(crate) fn kwp_frame(target: u8, source: u8, payload: &[u8]) -> Vec<u8> {
    let payload = &payload[..payload.len().min(255)];
    let mut frame = Vec::with_capacity(payload.len() + 5);
    if payload.len() <= 0x3F {
        frame.extend_from_slice(&[0x80 | payload.len() as u8, target, source]);
    } else {
        frame.extend_from_slice(&[0x80, target, source, payload.len() as u8]);
    }
    frame.extend_from_slice(payload);
    frame.push(kwp_checksum(&frame));
    frame
}

/// Reads one KWP2000 message with address header from the line: the
/// target, the source and the data. `first_ms` is how long the first
/// byte may take (P2), `byte_ms` the gap between two bytes after it.
pub(crate) fn read_kwp_message<S: ByteStream + ?Sized>(
    stream: &mut S,
    first_ms: u64,
    byte_ms: u64,
) -> Result<(u8, u8, Vec<u8>), String> {
    let Some(format) = stream.read_byte(first_ms) else {
        return Err(l(
            "Steuergerät antwortet nicht",
            "Control unit does not respond",
        )
        .to_string());
    };
    read_kwp_rest(stream, format, byte_ms)
}

/// The rest of a KWP2000 message whose format byte the caller has read
/// already (to tell silence from a garbled answer).
pub fn read_kwp_rest<S: ByteStream + ?Sized>(
    stream: &mut S,
    format: u8,
    byte_ms: u64,
) -> Result<(u8, u8, Vec<u8>), String> {
    if (format & 0xC0) != 0x80 {
        return Err(format!(
            "{}{}",
            l("Unerwartetes Formatbyte ", "Unexpected format byte "),
            hex2(format)
        ));
    }

    let addresses = stream
        .read_byte(byte_ms)
        .and_then(|target| stream.read_byte(byte_ms).map(|source| (target, source)));
    let Some((target, source)) = addresses else {
        return Err(l(
            "Adressbytes fehlen in der Antwort",
            "Address bytes missing in the response",
        )
        .to_string());
    };

    let mut checksum = format.wrapping_add(target).wrapping_add(source);
    let mut length = usize::from(format & 0x3F);
    if length == 0 {
        // The length is in a separate byte after the addresses.
        let Some(extra) = stream.read_byte(byte_ms) else {
            return Err(l("Längenbyte fehlt", "Length byte missing").to_string());
        };
        checksum = checksum.wrapping_add(extra);
        length = usize::from(extra);
    }

    let mut payload = Vec::with_capacity(length);
    for i in 0..length {
        let Some(byte) = stream.read_byte(byte_ms) else {
            return Err(format!(
                "{}{}{}{}{}",
                l("Antwort bricht nach ", "Response breaks off after "),
                i,
                l(" von ", " of "),
                length,
                l(" Bytes ab", " bytes")
            ));
        };
        payload.push(byte);
        checksum = checksum.wrapping_add(byte);
    }

    let Some(received) = stream.read_byte(byte_ms) else {
        return Err(l("Prüfsumme fehlt", "Checksum missing").to_string());
    };
    if received != checksum {
        return Err(format!(
            "{}{}{}{}",
            l(
                "Prüfsumme stimmt nicht: erwartet ",
                "Checksum mismatch: expected "
            ),
            hex2(checksum),
            l(", bekommen ", ", got "),
            hex2(received)
        ));
    }
    Ok((target, source, payload))
}

/// Whether `reply` is the positive response to `request`. A measuring group
/// names its number, so a late message of another group is told apart.
pub(crate) fn answers(request: &[u8], reply: &[u8]) -> bool {
    let (Some(&sid), Some(&reply_sid)) = (request.first(), reply.first()) else {
        return false;
    };
    u32::from(reply_sid) == u32::from(sid) + 0x40
        && (sid != service::READ_DATA_BY_LOCAL_ID || reply.get(1) == request.get(1))
}

/// The code `reply` refuses `request` with. A refusal names its service: one
/// of another service is left over from a request that timed out.
pub(crate) fn refusal(request: &[u8], reply: &[u8]) -> Option<u8> {
    match reply {
        [service::NEGATIVE, sid, code, ..] if request.first() == Some(sid) => Some(*code),
        _ => None,
    }
}

/// Why a request did not go out.
struct NotSent {
    text: String,
    /// Another byte came back in place of an echo while the request was not
    /// complete yet: the line was not free, and the unit cannot have acted
    /// on it.
    line_busy: bool,
}

/// KWP2000 on a K-line after the wake-up. Owns the byte stream; get it back
/// with [`Kwp2000::into_stream`].
pub struct Kwp2000<S: ByteStream> {
    stream: S,
    log: Option<KLineLog>,
    identification: Vec<String>,
    /// Header address of the requests; usually the wake-up address, see
    /// [`header_addresses`].
    target: u8,
    /// The 5-baud address the unit was woken at; fault numbers depend on it.
    ecu_address: u8,
    source: u8,
    started: bool,
    /// Something went wrong on the line, so bytes of an old answer may
    /// still come in. The next request waits for a quiet line first.
    unsettled: bool,
    /// When the unit was last heard ([`clock_us`]), see
    /// [`REQUEST_PAUSE_US`].
    heard_us: u64,
}

impl<S: ByteStream> Kwp2000<S> {
    pub fn new(stream: S, log: Option<KLineLog>) -> Self {
        Self {
            stream,
            log,
            identification: Vec::new(),
            target: 0x01,
            ecu_address: 0x01,
            source: 0xF1,
            started: false,
            unsettled: false,
            // The wake-up has only just ended.
            heard_us: clock_us(),
        }
    }

    pub fn stream(&self) -> &S {
        &self.stream
    }

    pub fn stream_mut(&mut self) -> &mut S {
        &mut self.stream
    }

    /// The stream back, without signing off (see [`Kwp2000::stop`]).
    pub fn into_stream(self) -> S {
        self.stream
    }

    fn log(&self, line: &str) {
        if let Some(log) = &self.log {
            log(line);
        }
    }

    pub fn started(&self) -> bool {
        self.started
    }

    pub fn identification(&self) -> &[String] {
        &self.identification
    }

    // --- Messages -----------------------------------------------------------

    fn log_bytes(&self, label: &str, bytes: &[u8]) {
        if self.log.is_some() {
            let text: String = bytes.iter().map(|&b| hex2(b) + " ").collect();
            self.log(&format!("{label}{text}"));
        }
    }

    /// Discards what comes in until the line is quiet.
    fn settle(&mut self) {
        let mut discarded = Vec::new();
        while discarded.len() < DISCARD_MAX
            && let Some(byte) = self.stream.read_byte(QUIET_MS)
        {
            discarded.push(byte);
        }
        if !discarded.is_empty() {
            self.log_bytes(l("   verworfen: ", "   discarded: "), &discarded);
        }
        self.unsettled = false;
    }

    fn send_message(&mut self, payload: &[u8]) -> Result<(), String> {
        check_request(payload)?;
        if payload.is_empty() || payload.len() > 63 {
            return Err(l(
                "Nachricht hat eine unmögliche Länge",
                "Message has an impossible length",
            )
            .to_string());
        }
        if self.unsettled {
            self.settle();
        }
        let rest_us = (self.heard_us + REQUEST_PAUSE_US).saturating_sub(clock_us());
        if rest_us > 0 {
            sleep_ms(rest_us.div_ceil(1000));
        }

        let frame = kwp_frame(self.target, self.source, payload);
        let Err(first) = self.send_frame(&frame) else {
            return Ok(());
        };
        self.unsettled = true;
        if !first.line_busy {
            return Err(first.text);
        }
        // The unit was still sending. Once it is done the request goes out
        // again as a whole.
        self.settle();
        self.send_frame(&frame).map_err(|second| {
            self.unsettled = true;
            second.text
        })
    }

    fn send_frame(&mut self, frame: &[u8]) -> Result<(), NotSent> {
        let failed = |text: String| NotSent {
            text,
            line_busy: false,
        };
        self.log_bytes("   -> ", frame);
        for (index, &byte) in frame.iter().enumerate() {
            if !self.stream.write_byte(byte) {
                return Err(failed(
                    l("Senden fehlgeschlagen", "Send failed").to_string(),
                ));
            }
            // Single-wire line: our own byte comes back as an echo and must be
            // removed.
            if self.stream.echoes_own_bytes() {
                let Some(echo) = self.stream.read_byte(ECHO_TIMEOUT_MS) else {
                    return Err(failed(format!(
                        "{}{}{}",
                        l("Kein Echo auf ", "No echo for "),
                        hex2(byte),
                        l(
                            ", hängt das Kabel richtig?",
                            ", is the cable connected properly?"
                        )
                    )));
                };
                if echo != byte {
                    return Err(NotSent {
                        text: format!(
                            "{}{}{}{}",
                            l("Echo passt nicht: erwartet ", "Echo mismatch: expected "),
                            hex2(byte),
                            l(", bekommen ", ", got "),
                            hex2(echo)
                        ),
                        line_busy: index + 1 < frame.len(),
                    });
                }
            }
            sleep_ms(INTER_BYTE_GAP_MS);
        }
        Ok(())
    }

    /// One message; its first byte may take `first_ms`.
    fn receive_message(&mut self, first_ms: u64) -> Result<Vec<u8>, String> {
        let message = read_kwp_message(&mut self.stream, first_ms, BYTE_TIMEOUT_MS);
        self.unsettled |= message.is_err();
        self.heard_us = clock_us();
        let (_, _, payload) = message?;
        self.log_bytes("   <- ", &payload);
        Ok(payload)
    }

    /// The messages that follow the first answer to service `sid`, until the
    /// line is quiet. Only for services with long answers: the wait is too
    /// long for measuring values that are read over and over. False when one
    /// of them arrived damaged: it and what came after it are missing.
    fn more_messages(&mut self, sid: u8) -> (Vec<Vec<u8>>, bool) {
        let mut out = Vec::new();
        let mut whole = true;
        for _ in 0..MORE_MESSAGES {
            let Some(format) = self.stream.read_byte(QUIET_MS) else {
                return (out, whole);
            };
            let Ok((_, _, payload)) = read_kwp_rest(&mut self.stream, format, BYTE_TIMEOUT_MS)
            else {
                whole = false;
                break;
            };
            self.log_bytes("   <- ", &payload);
            if payload.first() == Some(&(sid + 0x40)) {
                out.push(payload);
            }
        }
        self.unsettled = true;
        (out, whole)
    }

    /// Raw service for everything not covered here. The positive response,
    /// service byte first.
    pub fn request(&mut self, payload: &[u8]) -> Result<Vec<u8>, String> {
        self.send_message(payload)?;
        self.await_reply(payload, None)
    }

    /// The positive response to `request`; `first` is a reply that was read
    /// already.
    fn await_reply(
        &mut self,
        request: &[u8],
        mut first: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, String> {
        // The control unit may ask for a delay with 0x7F ... 0x78. The actual
        // response then follows, after up to 5 s.
        let mut wait = BYTE_TIMEOUT_MS;
        for _ in 0..ANSWER_ROUNDS {
            let reply = match first.take() {
                Some(reply) => reply,
                None => self.receive_message(wait)?,
            };
            if let Some(code) = refusal(request, &reply) {
                if code == 0x78 {
                    wait = PENDING_MS;
                    continue; // control unit still working
                }
                return Err(negative_response_text(code));
            }
            if answers(request, &reply) {
                return Ok(reply);
            }
            // Something unexpected: listen once more.
        }
        self.unsettled = true;
        Err(l(
            "Steuergerät antwortet nicht sinnvoll",
            "Control unit does not respond meaningfully",
        )
        .to_string())
    }

    // --- Session ------------------------------------------------------------

    /// The caller has already handled the wake-up address and key bytes;
    /// this only opens the session.
    pub fn start(&mut self, ecu: Ecu, key1: u8, key2: u8) -> Result<(), String> {
        self.identification.clear();
        self.target = ecu.address();
        self.ecu_address = ecu.address();
        self.started = false;

        if protocol_from_key_bytes(key1, key2) != KLineProtocol::Kwp2000 {
            return Err(format!(
                "{}{} {})",
                l(
                    "Dieses Steuergerät spricht kein KWP2000 (Schlüsselbytes ",
                    "This control unit does not speak KWP2000 (key bytes "
                ),
                hex2(key1),
                hex2(key2)
            ));
        }

        // Some units ignore requests to their wake-up address and listen
        // on another header address. A unit that stays silent gets the
        // next one; an answer of any kind settles it.
        let candidates = header_addresses(ecu.address(), key1, key2);
        for &target in &candidates {
            self.target = target;
            let start = [service::START_DIAGNOSTIC_SESSION, session::DIAGNOSTICS];
            self.send_message(&start)?;
            let Some(format) = self.stream.read_byte(BYTE_TIMEOUT_MS) else {
                self.log(&format!(
                    "{}{}",
                    l(
                        "   keine Antwort an Kopfadresse ",
                        "   no answer at header address "
                    ),
                    hex2(target)
                ));
                continue;
            };
            let (_, _, first) = read_kwp_rest(&mut self.stream, format, BYTE_TIMEOUT_MS)?;
            self.heard_us = clock_us();
            self.log_bytes("   <- ", &first);
            self.await_reply(&start, Some(first))?;
            if target != ecu.address() {
                self.log(&format!(
                    "{}{}{}{}",
                    l("   geweckt an ", "   woken at "),
                    hex2(ecu.address()),
                    l(", Kopfadresse ", ", header address "),
                    hex2(target)
                ));
            }
            self.started = true;
            self.read_ecu_identification();
            return Ok(());
        }
        let tried: Vec<String> = candidates.iter().map(|&a| hex2(a)).collect();
        Err(format!(
            "{}{})",
            l(
                "Steuergerät antwortet nicht auf den Sitzungsstart (Kopfadressen ",
                "Control unit does not answer the session start (header addresses "
            ),
            tried.join(", ")
        ))
    }

    pub fn stop(&mut self) {
        if !self.started {
            return;
        }
        let _ = self.send_message(&[service::STOP_COMMUNICATION]);
        let _ = self.receive_message(BYTE_TIMEOUT_MS);
        self.started = false;
    }

    fn read_ecu_identification(&mut self) -> bool {
        // 0x9B returns part number and description as readable text.
        let Ok(reply) = self.request(&[service::READ_ECU_IDENTIFICATION, 0x9B]) else {
            return false;
        };
        // The MK60 ABS sends the rest of its name in a second message (issue
        // 110).
        let mut text = identification_text(&reply);
        for message in self.more_messages(service::READ_ECU_IDENTIFICATION).0 {
            text += &identification_text(&message);
        }
        if !text.is_empty() {
            self.identification.push(text);
        }
        true
    }

    /// Without traffic the connection drops after about five seconds.
    pub fn tester_present(&mut self) -> Result<(), String> {
        if !self.started {
            return Err(no_session());
        }
        self.request(&[service::TESTER_PRESENT, 0x01]).map(|_| ())
    }

    // --- Services -----------------------------------------------------------

    pub fn read_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String> {
        if !self.started {
            return Err(no_session());
        }

        let mut faults = Vec::new();
        // A list with a damaged part is asked for once more, and not handed on
        // as if it were the whole one.
        for _ in 0..2 {
            // 0xFF 0x00 means: all faults, regardless of status.
            let reply = self.request(&[service::READ_DTC_BY_STATUS, 0x02, 0xFF, 0x00])?;
            faults = faults_from_reply(&reply, self.ecu_address);
            let (more, mut whole) = self.more_messages(service::READ_DTC_BY_STATUS);
            whole &= list_is_whole(&reply);
            for message in more {
                // How units continue a long list is not documented, so only a
                // message laid out like the first one is taken. Any other one
                // is a part of the list nobody has read.
                let fits = message
                    .get(1)
                    .is_some_and(|&count| message.len() == 2 + usize::from(count) * 3);
                if fits {
                    faults.extend(faults_from_reply(&message, self.ecu_address));
                }
                whole &= fits;
            }
            if whole {
                return Ok(faults);
            }
        }
        Err(cut_kwp_list(&faults))
    }

    pub fn clear_faults(&mut self) -> Result<(), String> {
        if !self.started {
            return Err(no_session());
        }
        self.request(&[service::CLEAR_DIAGNOSTIC_INFORMATION, 0xFF, 0x00])
            .map(|_| ())
    }

    pub fn read_group(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
        if !self.started {
            return Err(no_session());
        }

        let reply = self.request(&[service::READ_DATA_BY_LOCAL_ID, group])?;
        Ok(values_from_reply(&reply))
    }
}
