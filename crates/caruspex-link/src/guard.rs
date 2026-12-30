//! What may be sent to the adapter by hand. The field for raw commands is
//! for reading and for setting up the adapter; nothing typed there may change
//! anything in the car. Clearing codes has its own button, which asks first.
//!
//! Everything here is a list of what is allowed. A service or a command that
//! is not on it stays unsent, also one nobody thought of. What counts are the
//! bytes that reach the bus, so the settings that would let bytes slip past
//! the check are not on the list either:
//!
//! - an empty line, with which an ELM327 repeats its last command, whatever
//!   that was, and line breaks or `|`, which put a second command behind the
//!   first;
//! - raw frames (`ATCAF0`, the user protocols B and C with `ATPB`, the STN
//!   presets for plain CAN and for K-line without a header) and J1939: there
//!   the first byte is a length or data and no service;
//! - header bytes that a control unit on the K-line would read as the
//!   service: `ATSH 52E` is kept as 00 05 2E, and KWP2000 takes that for no
//!   address, five bytes, service 2E. Such headers belong to CAN, so a
//!   request goes out with one only while the adapter says that a CAN
//!   protocol is in use ([`Elm327::send_by_hand`]);
//! - an extended address that would be read as a length;
//! - frames the adapter sends by itself with bytes of the user's choice: the
//!   flow control (`ATFCSD`, only 30 to 32 pass) and the wake-up message
//!   (`ATWM`, not allowed).
//!
//! Commands that store something in the adapter for good are not on the list
//! (`ATPP` except the overview `ATPPS`, `AT@3`, `ATSD`, `ATCV`, the STN
//! commands for its memory).
//!
//! [`Elm327::send_by_hand`]: crate::Elm327::send_by_hand
//!
//! The commands are those of the ELM327 data sheet (ELM Electronics) and of
//! the OBDLink Family Reference and Programming Manual (OBD Solutions).

use caruspex_i18n::l;

/// Why a command typed by hand is not sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Empty, or with characters no single command has.
    NotACommand,
    /// Clears the fault memory (04, 14).
    Clears,
    /// A service that is not known to only read.
    Service(u8),
    /// An AT or ST command that is not on the list.
    AdapterCommand,
    /// It would go out on a protocol whose requests cannot be checked
    /// (J1939, raw frames).
    Unchecked,
    /// The header in use belongs to CAN and another protocol runs.
    CanHeader,
}

impl Refusal {
    /// The reason in the active language.
    pub fn text(&self) -> String {
        match self {
            Refusal::NotACommand => l(
                "Nicht gesendet: Das ist kein einzelner Befehl. Erlaubt ist eine Zeile wie ATI oder 0100.",
                "Not sent: this is not a single command. One line such as ATI or 0100 is allowed.",
            )
            .to_string(),
            Refusal::Clears => l(
                "Nicht gesendet: Damit würdest du den Fehlerspeicher löschen. Dafür gibt es die Seite \"Fehlerspeicher\", die vorher nachfragt.",
                "Not sent: this would clear the fault memory. The page \"Fault memory\" does that and asks first.",
            )
            .to_string(),
            Refusal::Service(service) => l(
                "Nicht gesendet: Der Dienst %1 steht nicht auf der Liste der Anfragen, die nur lesen. Von Hand sendet Caruspex nichts, was im Auto etwas ändern kann.",
                "Not sent: service %1 is not on the list of requests that only read. By hand, Caruspex sends nothing that can change something in the car.",
            )
            .replace("%1", &format!("{service:02X}")),
            Refusal::AdapterCommand => l(
                "Nicht gesendet: Dieser Adapterbefehl ist hier nicht erlaubt. Er könnte etwas dauerhaft im Adapter speichern, eigene Bytes ins Auto schicken oder die Prüfung umgehen, oder Caruspex kennt ihn nicht.",
                "Not sent: this adapter command is not allowed here. It could store something in the adapter for good, send bytes of its own to the car or get around the check, or Caruspex does not know it.",
            )
            .to_string(),
            Refusal::Unchecked => l(
                "Nicht gesendet: Auf diesem Protokoll lässt sich nicht prüfen, ob eine Anfrage nur liest.",
                "Not sent: on this protocol it cannot be checked whether a request only reads.",
            )
            .to_string(),
            Refusal::CanHeader => l(
                "Nicht gesendet: Der Kopf ist nur für CAN, jetzt läuft aber ein anderes Protokoll. Ein Steuergerät könnte ihn dort als Befehl lesen. Wähle wieder das CAN-Protokoll oder verbinde neu.",
                "Not sent: the header is only for CAN, but another protocol is running. A control unit could read it as a command there. Choose the CAN protocol again or reconnect.",
            )
            .to_string(),
        }
    }
}

/// Whether a diagnostic request (service byte first) only reads: the OBD
/// services except clearing (04) and control (08), and from UDS and KWP2000
/// the fault lists (12, 13, 17, 18, 19), identification (1A), data (21, 22),
/// tester present (3E) and the default and extended session (10 01, 10 03).
///
/// Reading memory by address (23) is left out on purpose: it can bring out
/// what belongs to the immobiliser.
pub fn only_reads(request: &[u8]) -> bool {
    match request {
        [0x10, rest @ ..] => matches!(rest, [0x01] | [0x03]),
        [service, ..] => matches!(
            service,
            0x01 | 0x02
                | 0x03
                | 0x05
                | 0x06
                | 0x07
                | 0x09
                | 0x0A
                | 0x12
                | 0x13
                | 0x17
                | 0x18
                | 0x19
                | 0x1A
                | 0x21
                | 0x22
                | 0x3E
        ),
        [] => false,
    }
}

/// Whether a request may go to a car: what [`only_reads`], clearing the fault
/// memory (04, 14), and the older fault list of GM (A9). A service that is
/// not here is refused, also one nobody thought of. What writes, controls,
/// starts a routine, resets, unlocks or flashes (08, 11, 27, 28, 2E, 2F, 30,
/// 31, 34 to 38, 3B, 3D, 85 and others) is not here.
pub fn may_reach_a_car(request: &[u8]) -> bool {
    only_reads(request) || matches!(request, [0x04 | 0x14 | 0xA9, ..])
}

/// What the adapter does with the bytes of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frames {
    /// It adds the length itself (ATCAF1, the default): the first byte is the
    /// service.
    Formatted,
    /// It sends them as they are (ATCAF0): a CAN frame. The service comes
    /// after the length, and before that may be the address of a unit.
    Raw,
    /// A change was not confirmed. A request has to pass both ways.
    Unclear,
}

/// The check of every line the driver sends ([`crate::Elm327::send`]).
///
/// Only what is understood passes: one line of printable ASCII, whose parts
/// are commands for the adapter or whole requests in hex. A control character
/// could start a second command or be skipped by the adapter, and an empty
/// line would repeat its last command, whatever that was. Commands that carry
/// bytes of their own to the car are looked into or refused, and so are the
/// protocols whose requests could not be checked.
pub fn may_leave(line: &str, frames: Frames) -> Result<(), Refusal> {
    if !line.chars().all(|c| (' '..='~').contains(&c)) {
        return Err(Refusal::NotACommand);
    }
    let c = compact(line);
    // An STN chip takes several requests in one line.
    let alone = !c.contains('|');
    for part in c.split('|') {
        if let Some(parameters) = part.strip_prefix("STPX") {
            let mut data = false;
            for parameter in parameters.split(',') {
                if let Some(hex) = parameter.strip_prefix("D:") {
                    check_line(hex, frames)?;
                    data = true;
                } else if parameter.starts_with('L') {
                    // The data would come in a line of their own.
                    return Err(Refusal::AdapterCommand);
                }
            }
            if !data {
                return Err(Refusal::AdapterCommand);
            }
        } else if part.starts_with("AT") || part.starts_with("ST") {
            if !alone || carries_bytes(part) || sends_raw(part) {
                return Err(Refusal::AdapterCommand);
            }
        } else {
            check_line(part, frames)?;
        }
    }
    Ok(())
}

fn compact(line: &str) -> String {
    line.chars()
        .filter(|c| *c != ' ')
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Whether a line only concerns the adapter and asks nothing of the car.
pub(crate) fn is_for_the_adapter(line: &str) -> bool {
    let c = compact(line);
    (c.starts_with("AT") || c.starts_with("ST")) && !c.starts_with("STPX")
}

/// AT and ST commands with which the adapter sends bytes of the caller's
/// choice by itself: the wake-up message, a flow control that is none, an
/// extended address that would be read as a length, and of an STN chip the
/// periodic messages (STPPMA) and the fast init with a message (STIFI), after
/// revision F of its manual.
fn carries_bytes(command: &str) -> bool {
    let at = |name: &str| {
        command
            .strip_prefix("AT")
            .is_some_and(|c| c.starts_with(name) && !at_allowed(c))
    };
    at("WM")
        || at("FCSD")
        || at("CEA")
        || command.starts_with("STPPM")
        || command.starts_with("STIFI")
}

/// Commands that choose a protocol on which the adapter sends the typed bytes
/// as they are, whatever ATCAF says: the user protocols B and C (with ATPB),
/// J1939 (A) and the presets of an STN chip for plain CAN and for a K-line
/// without a header. There `021101` is a frame of two bytes with service 11,
/// a reset, while [`check_service`] sees service 02.
fn sends_raw(command: &str) -> bool {
    if let Some(at) = command.strip_prefix("AT") {
        return at.starts_with("PB")
            || (at.starts_with("SP") || at.starts_with("TP")) && !at_allowed(at);
    }
    command
        .strip_prefix("STP")
        .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()) && !ST_PRESETS.contains(&n))
}

fn check_line(hex: &str, frames: Frames) -> Result<(), Refusal> {
    if hex.len() < 2 || !is_hex(hex) {
        return Err(Refusal::NotACommand);
    }
    // One digit more than whole bytes is the number of answers to wait for.
    let bytes = crate::hex_to_bytes(&hex[..hex.len() & !1]);
    if frames != Frames::Raw {
        check_service(&bytes)?;
    }
    if frames != Frames::Formatted {
        check_frame(&bytes)?;
    }
    Ok(())
}

fn check_service(request: &[u8]) -> Result<(), Refusal> {
    match request.first() {
        Some(&service) if !may_reach_a_car(request) => Err(Refusal::Service(service)),
        _ => Ok(()),
    }
}

/// A CAN frame, with or without the address of a unit in front. When it can
/// be read both ways, both have to pass. One fixed frame is the exception:
/// the flow control for a unit with an address from 01 to 07
/// (`07 30 00 00 00 00 00 00`), which asks for the rest of a long answer and
/// looks like a request with service 30.
fn check_frame(bytes: &[u8]) -> Result<(), Refusal> {
    if let [0x01..=0x07, flow_control @ ..] = bytes
        && flow_control == [0x30, 0, 0, 0, 0, 0, 0]
    {
        return Ok(());
    }
    for in_front in 0..=1 {
        let Some((&length, rest)) = bytes.get(in_front..).and_then(|b| b.split_first()) else {
            continue;
        };
        match length {
            // A whole request, alone or filled up. One that is shorter than
            // its length counts too: an ELM327 fills up the frame itself.
            0x01..=0x07 => check_service(&rest[..rest.len().min(usize::from(length))])?,
            // The first frame of a longer one: a second byte of the length,
            // then the service. A zero there is no service but the flow
            // control for a unit whose address looks like such a frame.
            0x10..=0x1F if rest.get(1).is_some_and(|&service| service != 0) => {
                check_service(&rest[1..])?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Whether a J1939 frame may go to a truck: the address claim (EE00), the
/// request for a message (EA00), which also is how the fault lists are
/// cleared (DM3, DM11), and from the transport protocol (EC00) what the
/// receiver says: go on, received, stop. Everything else is refused, such as
/// memory access (DM14 to DM16), commands to the engine or brakes, UDS over
/// J1939 (DA00) and messages Caruspex would send in packets itself.
pub fn truck_frame_may_leave(id: u32, data: &[u8]) -> bool {
    // Data page and extended data page have to be 0.
    match ((id >> 16) & 0x3FF, data) {
        (0xEA, [_, _, _]) => true,
        (0xEC, [0x11 | 0x13 | 0xFF, ..]) => data.len() == 8,
        (0xEE, _) => data.len() == 8,
        _ => false,
    }
}

/// Why a J1939 frame was not sent.
pub fn truck_frame_refused() -> String {
    Refusal::Unchecked.text()
}

/// Why the driver did not send a request.
pub fn service_refused(service: u8) -> String {
    l(
        "Nicht gesendet: Der Dienst %1 kann im Auto etwas ändern und steht nicht auf der festen Liste.",
        "Not sent: service %1 can change something in the car and is not on the fixed list.",
    )
    .replace("%1", &format!("{service:02X}"))
}

/// A command that may be sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allowed {
    /// It only concerns the adapter.
    Adapter,
    /// It goes to the car, `can_header` when it brings a header of its own
    /// that is only safe on CAN.
    Request { can_header: bool },
}

/// Checks one command typed by hand.
pub fn check_by_hand(command: &str) -> Result<Allowed, Refusal> {
    // The adapter skips control characters, so they could hide something;
    // a carriage return would start a second command.
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, ' ' | '@' | ',' | ':');
    if !command.chars().all(plain) {
        return Err(Refusal::NotACommand);
    }
    let c: String = command
        .chars()
        .filter(|c| *c != ' ')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if c.is_empty() {
        return Err(Refusal::NotACommand);
    }
    if let Some(at) = c.strip_prefix("AT") {
        return at_allowed(at)
            .then_some(Allowed::Adapter)
            .ok_or(Refusal::AdapterCommand);
    }
    if let Some(parameters) = c.strip_prefix("STPX") {
        return check_stpx(parameters);
    }
    if let Some(st) = c.strip_prefix("ST") {
        return st_allowed(st)
            .then_some(Allowed::Adapter)
            .ok_or(Refusal::AdapterCommand);
    }
    // One digit more than whole bytes is the number of answers to wait for.
    check_request(&c[..c.len() & !1])?;
    if !is_hex(&c) {
        return Err(Refusal::NotACommand);
    }
    Ok(Allowed::Request { can_header: false })
}

fn check_request(hex: &str) -> Result<(), Refusal> {
    if hex.is_empty() || !is_hex(hex) {
        return Err(Refusal::NotACommand);
    }
    let bytes = crate::hex_to_bytes(hex);
    match bytes[0] {
        0x04 | 0x14 => Err(Refusal::Clears),
        _ if only_reads(&bytes) => Ok(()),
        service => Err(Refusal::Service(service)),
    }
}

fn is_hex(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Hex digits, as many as one of `lengths` says.
fn hex_of(s: &str, lengths: &[usize]) -> bool {
    is_hex(s) && lengths.contains(&s.len())
}

/// A header: a CAN id of 11 bits (three digits), three header bytes, or a CAN
/// id of 29 bits (eight digits).
fn header_allowed(s: &str) -> bool {
    is_hex(s)
        && match s.len() {
            3 => s.as_bytes()[0] <= b'7',
            6 => true,
            8 => matches!(s.as_bytes()[0], b'0' | b'1'),
            _ => false,
        }
}

/// Whether a header is only safe on CAN. On the K-line (KWP2000) a first byte
/// with the two top bits clear says that no address follows, and the unit
/// takes one of the next bytes for the service. The adapter fills up three
/// digits with zeros in front (ELM327 data sheet, `SH xyz`), so all of those
/// are of this kind.
pub(crate) fn is_can_header(header: &str) -> bool {
    header.len() != 6 || header.as_bytes()[0] < b'4'
}

/// AT commands without a parameter.
const AT_PLAIN: &[&str] = &[
    "@1", "@2", "AL", "AMC", "AR", "AT0", "AT1", "AT2", "BD", "BI", "CAF1", "CEA", "CFC0", "CFC1",
    "CRA", "CS", "CSM0", "CSM1", "CTM1", "CTM5", "D", "D0", "D1", "DP", "DPN", "E0", "E1", "FCSM0",
    "FCSM1", "FCSM2", "FE", "FI", "H0", "H1", "I", "IB10", "IB12", "IB15", "IB48", "IB96", "IGN",
    "KW", "KW0", "KW1", "L0", "L1", "LP", "M0", "M1", "MA", "NL", "PC", "PPS", "R0", "R1", "RD",
    "RV", "S0", "S1", "SI", "SS", "V0", "V1", "WS", "Z",
];

/// AT commands followed by hex digits, with how many there may be.
const AT_HEX: &[(&str, &[usize])] = &[
    ("AMT", &[2]),
    ("BRD", &[2]),
    ("BRT", &[2]),
    ("CP", &[2]),
    ("CF", &[3, 8]),
    ("CM", &[3, 8]),
    ("IIA", &[2]),
    ("MR", &[2]),
    ("MT", &[2]),
    ("RA", &[2]),
    ("SR", &[2]),
    ("ST", &[2]),
    ("SW", &[2]),
    ("TA", &[2]),
];

/// An AT command (without the "AT") that only asks the adapter or sets it up
/// for now.
fn at_allowed(c: &str) -> bool {
    if AT_PLAIN.contains(&c) {
        return true;
    }
    if let Some(header) = c.strip_prefix("FCSH").or_else(|| c.strip_prefix("SH")) {
        return header_allowed(header);
    }
    // The adapter answers a long message with these bytes: a flow control
    // frame starts with 3, anything else would be a request of its own.
    if let Some(data) = c.strip_prefix("FCSD") {
        return hex_of(data, &[2, 4, 6]) && matches!(&data[..2], "30" | "31" | "32");
    }
    // A unit without extended addressing takes this byte for the length of a
    // request (00 to 07), and the length after it for the service.
    if let Some(address) = c.strip_prefix("CEA") {
        return hex_of(address, &[2]) && u8::from_str_radix(address, 16).is_ok_and(|a| a >= 0x08);
    }
    // X stands for any digit in the receive filter.
    if let Some(filter) = c.strip_prefix("CRA") {
        return [3, 8].contains(&filter.len())
            && filter.bytes().all(|b| b == b'X' || b.is_ascii_hexdigit());
    }
    // Protocols 0 to 9, also with the search (A6). Not A (J1939), B and C
    // (free formats).
    if let Some(protocol) = c.strip_prefix("SP").or_else(|| c.strip_prefix("TP")) {
        let number = match protocol.len() {
            2 => protocol.strip_prefix('A').unwrap_or(protocol),
            _ => protocol,
        };
        return number.len() == 1 && number.as_bytes()[0].is_ascii_digit();
    }
    AT_HEX.iter().any(|(name, lengths)| {
        c.strip_prefix(name)
            .is_some_and(|rest| hex_of(rest, lengths))
    })
}

/// Whether the protocol number an adapter reports (`ATDPN`: "6", "A6" with
/// the automatic search on) is a CAN protocol; `None` when requests cannot be
/// checked on it (J1939, the free protocols) or the answer says nothing. "0"
/// is the search, which goes through 1 to 9 with its own headers. "A6" may
/// end there too: when the car does not answer on 6, the adapter searches,
/// and the request then goes out with the header set before (ELM327 data
/// sheet, AT SH). So it does not count as CAN.
pub(crate) fn runs_on_can(number: &str) -> Option<bool> {
    let number = number.trim();
    if searches(number) {
        return Some(false);
    }
    match number.strip_prefix('A').unwrap_or(number) {
        "0" | "1" | "2" | "3" | "4" | "5" => Some(false),
        "6" | "7" | "8" | "9" => Some(true),
        _ => None,
    }
}

/// Whether the adapter may change from a CAN protocol to another one by
/// itself ("A6" to "A9").
pub(crate) fn searches(number: &str) -> bool {
    matches!(number.trim(), "A6" | "A7" | "A8" | "A9")
}

/// The same as [`runs_on_can`] for the number of an STN chip (`STPR`).
pub(crate) fn preset_runs_on_can(number: &str) -> Option<bool> {
    let number = number.trim();
    ST_PRESETS
        .contains(&number)
        .then(|| number.as_bytes()[0] >= b'3')
}

/// ST commands (without the "ST") without a parameter.
const ST_PLAIN: &[&str] = &[
    "I", "IX", "DI", "DIX", "MFR", "SN", "VR", "PR", "PRS", "PBRR", "PO", "PC", "M", "MA", "FAC",
];

/// Protocol presets with a header and with ISO 15765 on CAN. The others (21,
/// 23, 31, 32, 41, 42, 51, 52, 61, 62) send the typed bytes as they are, or
/// speak J1939.
const ST_PRESETS: &[&str] = &[
    "11", "12", "22", "24", "25", "33", "34", "35", "36", "53", "54", "63", "64",
];

fn st_allowed(c: &str) -> bool {
    if ST_PLAIN.contains(&c) {
        return true;
    }
    // Filters and pairs of addresses: two ids or patterns.
    for name in ["FPA", "FAP", "FBA", "FAB", "FFCA", "FAFC", "CAFCP"] {
        if let Some((a, b)) = c.strip_prefix(name).and_then(|rest| rest.split_once(',')) {
            return a.len() == b.len() && (1..=8).contains(&a.len()) && is_hex(a) && is_hex(b);
        }
    }
    if let Some(preset) = c.strip_prefix('P') {
        return ST_PRESETS.contains(&preset);
    }
    c.strip_prefix("MA")
        .or_else(|| c.strip_prefix('M'))
        .is_some_and(|n| n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit()))
}

/// `STPX H:7E0, D:22F190, T:200, R:1`: header, data, time and number of
/// answers in one command. Its data go through the same check. Other
/// parameters do not pass, `L` for one lets the data follow in a line of
/// their own.
fn check_stpx(parameters: &str) -> Result<Allowed, Refusal> {
    let mut data = false;
    let mut can_header = false;
    for parameter in parameters.split(',') {
        let Some((key, value)) = parameter.split_once(':') else {
            return Err(Refusal::AdapterCommand);
        };
        let number = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
        match key {
            "D" if value.len() % 2 == 0 => {
                check_request(value)?;
                data = true;
            }
            "H" if header_allowed(value) => can_header |= is_can_header(value),
            "T" | "R" if number => {}
            _ => return Err(Refusal::AdapterCommand),
        }
    }
    data.then_some(Allowed::Request { can_header })
        .ok_or(Refusal::AdapterCommand)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUEST: Result<Allowed, Refusal> = Ok(Allowed::Request { can_header: false });

    /// Every first byte, written out: a change of the list has to be made
    /// here as well.
    #[test]
    fn services_that_pass() {
        let passes = [
            0x01, 0x02, 0x03, 0x05, 0x06, 0x07, 0x09, 0x0A, 0x12, 0x13, 0x17, 0x18, 0x19, 0x1A,
            0x21, 0x22, 0x3E,
        ];
        for service in 0..=0xFFu8 {
            let sent = check_by_hand(&format!("{service:02X}01"));
            match service {
                0x04 | 0x14 => assert_eq!(sent, Err(Refusal::Clears)),
                // 10 01 is the default session.
                0x10 => assert_eq!(sent, REQUEST),
                _ if passes.contains(&service) => assert_eq!(sent, REQUEST, "{service:02X}"),
                _ => assert_eq!(sent, Err(Refusal::Service(service))),
            }
        }
        for session in 0..=0xFFu8 {
            let sent = check_by_hand(&format!("10{session:02X}"));
            assert_eq!(sent.is_ok(), matches!(session, 1 | 3), "10 {session:02X}");
        }
        assert_eq!(check_by_hand("100301"), Err(Refusal::Service(0x10)));
        assert_eq!(check_by_hand("10"), Err(Refusal::Service(0x10)));
    }

    #[test]
    fn requests_as_people_type_them() {
        for ok in ["0100", "01 0c", " 03 ", "01001", "22 F1 90", "1902FF"] {
            assert_eq!(check_by_hand(ok), REQUEST, "{ok}");
        }
        for clears in ["04", "0 4", "041", "14FFFFFF"] {
            assert_eq!(check_by_hand(clears), Err(Refusal::Clears), "{clears}");
        }
        assert_eq!(check_by_hand("2e f1 90 01"), Err(Refusal::Service(0x2E)));
        for no_command in ["", "  ", "1", "hello", "0100G", "VTI"] {
            assert_eq!(
                check_by_hand(no_command),
                Err(Refusal::NotACommand),
                "{no_command:?}"
            );
        }
    }

    #[test]
    fn a_second_command_does_not_hide_behind_the_first() {
        for two in [
            "0100\r2EF19001",
            "0100\n04",
            "ATI\r04",
            "0100|04",
            "\0",
            "01\t00",
            "0100>04",
        ] {
            assert_eq!(check_by_hand(two), Err(Refusal::NotACommand), "{two:?}");
        }
    }

    #[test]
    fn adapter_commands_that_pass() {
        for ok in [
            "ATI",
            "at rv",
            "AT@1",
            "ATDPN",
            "ATPPS",
            "ATZ",
            "ATH1",
            "ATSP6",
            "ATSPA6",
            "ATTP0",
            "ATSH7E0",
            "ATSH DA 10 F1",
            "ATSH18DA10F1",
            "ATSH686AF1",
            "ATCP18",
            "ATCRA7E8",
            "ATCRA7EX",
            "ATCRA",
            "ATST64",
            "ATFCSH7E0",
            "ATFCSD300000",
            "ATFCSM1",
            "ATCEA40",
            "ATCEA",
            "ATMA",
            "ATMR10",
            "ATIIA01",
            "ATSI",
            "ATCAF1",
            "STI",
            "STDI",
            "STP33",
            "STP 53",
            "STPRS",
            "STMA 100",
            "STFAP 700,700",
            "STCAFCP 7E0,7E8",
        ] {
            assert_eq!(check_by_hand(ok), Ok(Allowed::Adapter), "{ok}");
        }
    }

    #[test]
    fn adapter_commands_that_store_something() {
        for no in [
            "ATPP2CSV81",
            "ATPP2CON",
            "ATPPFFON",
            "AT@3CARUSPEX1234",
            "ATSD55",
            "ATCV1200",
            "STSATI",
            "STWBR115200",
            "STBR115200",
            "STRSTNVM",
            "STSLXP1,0",
            "STUVDL",
        ] {
            assert_eq!(check_by_hand(no), Err(Refusal::AdapterCommand), "{no}");
        }
    }

    #[test]
    fn settings_that_would_carry_bytes_past_the_check() {
        for no in [
            // The first typed byte would be a length.
            "ATCAF0",
            "ATPBC001",
            "ATSPB",
            "ATSPAB",
            "ATTPC",
            "ATSPA",
            "STP31",
            "STP21",
            "STP42",
            "STPBR500000",
            "STBC1",
            // Bytes the adapter sends by itself.
            "ATWM8110F13E",
            "ATFCSD042EF19001",
            "ATFCSD042EF1",
            "ATRTR",
            // 01 04 01 00: a request of one byte, 04.
            "ATCEA01",
            "ATCEA07",
            // Half commands and anything unknown.
            "AT",
            "ST",
            "ATSH",
            "ATSH7E",
            "ATFCSD",
            "ATXY",
            "STXY",
            "STPX",
        ] {
            assert_eq!(check_by_hand(no), Err(Refusal::AdapterCommand), "{no}");
        }
    }

    #[test]
    fn a_frame_of_an_stn_chip_goes_through_the_same_check() {
        let on_can = Ok(Allowed::Request { can_header: true });
        for h in ["7E0", "400", "0007E0", "002EF1", "18DA10F1"] {
            let command = format!("STPX H:{h}, D:22F190, R:1, T:200");
            assert_eq!(check_by_hand(&command), on_can, "{h}");
        }
        assert_eq!(check_by_hand("STPX H:686AF1, D:0100"), REQUEST);
        assert_eq!(check_by_hand("STPX D:0100"), REQUEST);
        for (no, why) in [
            ("STPX H:7E0, D:2EF19001", Refusal::Service(0x2E)),
            ("STPX D:0100, D:3101FF00", Refusal::Service(0x31)),
            ("STPX H:7E0, D:04", Refusal::Clears),
            // The data would come in the next line.
            ("STPX H:7E0, L:4", Refusal::AdapterCommand),
            ("STPX H:7E0", Refusal::AdapterCommand),
            ("STPX D:010", Refusal::AdapterCommand),
            ("STPX D:0100, X:1", Refusal::AdapterCommand),
        ] {
            assert_eq!(check_by_hand(no), Err(why), "{no}");
        }
    }

    #[test]
    fn headers() {
        for ok in [
            "ATSH7DF",
            "ATSH400",
            "ATSH0007DF",
            "ATSHC133F1",
            "ATSH18DB33F1",
        ] {
            assert_eq!(check_by_hand(ok), Ok(Allowed::Adapter), "{ok}");
        }
        // More than the 11 or 29 bits of an id: the adapter would cut it.
        for no in ["ATSHC00", "ATSH800", "ATSH38DA10F1"] {
            assert_eq!(check_by_hand(no), Err(Refusal::AdapterCommand), "{no}");
        }
        for can in [
            "7E0", "400", "52E", "0007E0", "002EF1", "3FFFFF", "18DA10F1",
        ] {
            assert!(is_can_header(can), "{can}");
        }
        for any in ["C133F1", "686AF1", "8110F1", "DA10F1"] {
            assert!(!is_can_header(any), "{any}");
        }
    }

    #[test]
    fn protocols() {
        for can in ["6", "7", "9"] {
            assert_eq!(runs_on_can(can), Some(true), "{can}");
        }
        for other in ["0", "A0", "A5", "3", "A6", "A9"] {
            assert_eq!(runs_on_can(other), Some(false), "{other}");
        }
        for unknown in ["A", "B", "C", "AB", "?", "", "66", "OK"] {
            assert_eq!(runs_on_can(unknown), None, "{unknown:?}");
        }
        assert_eq!(preset_runs_on_can("53"), Some(true));
        assert_eq!(preset_runs_on_can("24"), Some(false));
        assert_eq!(preset_runs_on_can("31"), None);
    }
}
