//! "Mitschnitt teilen": a recording made fit to attach to a GitHub issue.
//!
//! What goes: the last characters of every VIN (plant and serial number,
//! wherever it appears: as hex in the answers to 09 02, 22 F1 90 or 1A 90 or
//! in the message of a truck, split over several frames or not, and as plain
//! text), the answers that identify one part or one workshop (serial numbers,
//! fingerprints, workshop codes, see [`identifies`]), immobiliser ids, the
//! numbers and names of the adapter, the name of the port or the Bluetooth or
//! network address the recording was made on, and the time of day it was
//! made. Recordings hold no location. What stays is the traffic itself,
//! which is the point: the control units, their addresses and answers, proven
//! on a real car. Every hidden character becomes a '0' in its place, so the
//! file still replays.
//!
//! [`share_recording`] returns the new file and a preview of what is in it,
//! so the user sees it before the file is saved or attached anywhere.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use caruspex_i18n::l;
use caruspex_link::{HeaderFormat, split_messages};

use crate::mask::{VIN_KEEP, VIN_LENGTH};
use crate::recording::{
    RecordedDirection, Recording, describe_recording, normalize_command, write_recording,
};
use crate::report::{Known, LogView, clean_text, holds_known, private_places};
use crate::single_bytes::SingleBytes;
use crate::stn;

/// How many characters at the end of a VIN are hidden: the plant and the
/// serial number (positions 11 to 17). Maker, model and year stay readable,
/// which is what an issue about a car needs.
pub const VIN_HIDDEN: usize = VIN_LENGTH - VIN_KEEP;

/// What replaces each hidden character: '0' is a valid VIN character, so
/// the file still replays and decodes like the original.
pub(crate) const MASK: u8 = b'0';

/// What the user sees before sharing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SharePreview {
    pub duration_seconds: f64,
    pub exchanges: i32,
    pub adapter: String,
    pub protocol: String,
    /// Only the date, without the time of day.
    pub created: String,
    /// Every VIN found, as it now reads ("WVWZZZ1KZ6W000000").
    pub vins: Vec<String>,
    /// How many places in the traffic had a VIN.
    pub vin_places: usize,
    /// How many answers with a serial number, a fingerprint, a workshop code
    /// or an id of the immobiliser or the adapter were blanked.
    pub ids_hidden: usize,
    /// The port, Bluetooth or network name that was removed, if any.
    pub transport_removed: bool,
    /// Requests by kind, in the active language: ("Live-Werte (01)", 120).
    pub requests: Vec<(String, usize)>,
    /// The first lines of the file to share.
    pub sample: Vec<String>,
    pub bytes: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SharedRecording {
    /// The file to share, in the recording format.
    pub file: Vec<u8>,
    pub preview: SharePreview,
}

pub(crate) fn vin_char(b: u8) -> bool {
    (b.is_ascii_uppercase() && !matches!(b, b'I' | b'O' | b'Q')) || b.is_ascii_digit()
}

/// Looks like a VIN: 17 VIN characters with letters and digits.
pub(crate) fn plausible_vin(bytes: &[u8]) -> bool {
    bytes.len() == 17
        && bytes.iter().all(|&b| vin_char(b))
        && bytes.iter().any(u8::is_ascii_digit)
        && bytes.iter().any(u8::is_ascii_uppercase)
}

/// The answer lines of all exchanges, in order (rx bytes split at the line
/// ends, the prompt dropped).
fn answers(recording: &Recording) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut current = Vec::<u8>::new();
    let flush = |current: &mut Vec<u8>, out: &mut Vec<Vec<String>>| {
        if current.is_empty() {
            return;
        }
        let text = String::from_utf8_lossy(current).replace('>', "");
        let lines: Vec<String> = text
            .split(['\r', '\n'])
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        out.push(lines);
        current.clear();
    };
    for e in &recording.events {
        match e.direction {
            RecordedDirection::Tx => flush(&mut current, &mut out),
            RecordedDirection::Rx => current.extend_from_slice(&e.data),
            RecordedDirection::Note => {}
        }
    }
    flush(&mut current, &mut out);
    out
}

/// The VINs in the traffic: in the answers to 09 02 (also the old
/// line-by-line form of K-line and J1850), 22 F1 90 and 1A 90 and wherever a
/// text of an answer is nothing but one, with and without headers, and in
/// what the car sends on its own.
pub fn find_vins(recording: &Recording) -> Vec<String> {
    let mut found = vins_in(&answers(recording));
    let (rx, filter) = received(recording);
    let sent = broadcast(&rx, |at| passes_only_405(&filter, at), &[]);
    let single = SingleBytes::of(&recording.events);
    for vin in sent.vins.into_iter().chain(single.vins()) {
        if !found.contains(&vin) {
            found.push(vin);
        }
    }
    found
}

fn vins_in(answers: &[Vec<String>]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let add = |bytes: &[u8], found: &mut Vec<String>| {
        for window in bytes.windows(17) {
            if plausible_vin(window) {
                let vin = String::from_utf8_lossy(window).into_owned();
                if !found.contains(&vin) {
                    found.push(vin);
                }
            }
        }
    };
    for lines in answers {
        for format in [
            HeaderFormat::None,
            HeaderFormat::Can11,
            HeaderFormat::Can29,
            HeaderFormat::KLine,
            HeaderFormat::J1850,
        ] {
            let messages = split_messages(lines, format);
            // The old form: one "49 02 0N a b c d" per line, four bytes each.
            let mut legacy = Vec::new();
            for m in &messages {
                let b = &m.bytes;
                if b.len() == 7 && b[0] == 0x49 && b[1] == 0x02 {
                    legacy.extend_from_slice(&b[3..]);
                }
                // Only the answers that carry a VIN, so a calibration id
                // or another text is never taken for one.
                if b.starts_with(&[0x49, 0x02])
                    || b.starts_with(&[0x62, 0xF1, 0x90])
                    || b.starts_with(&[0x5A, 0x90])
                {
                    add(b, &mut found);
                } else {
                    // Anywhere else only a text of just that length which ends
                    // in a number, so no calibration id is taken for one.
                    for text in b.split(|&b| !vin_char(b)) {
                        if text.len() == VIN_LENGTH && text[13..].iter().all(u8::is_ascii_digit) {
                            add(text, &mut found);
                        }
                    }
                }
            }
            add(&legacy, &mut found);
        }
    }
    found
}

/// The VIN where a car sends it on its own, piece by piece between other
/// frames.
#[derive(Default)]
struct Broadcast {
    vins: Vec<String>,
    /// Where the hidden characters stand: both hex digits in the buffer.
    hidden: BTreeSet<[usize; 2]>,
    places: usize,
}

impl Broadcast {
    /// Whether one of these was not hidden yet.
    fn hide(&mut self, digits: impl Iterator<Item = [usize; 2]>) -> bool {
        let before = self.hidden.len();
        self.hidden.extend(digits);
        self.hidden.len() > before
    }

    fn found(&mut self, text: &[u8]) -> bool {
        let fits = plausible_vin(text);
        if fits {
            let vin = String::from_utf8_lossy(text).into_owned();
            if !self.vins.contains(&vin) {
                self.vins.push(vin);
            }
        }
        fits
    }
}

/// A long message on its way (J1939 transport protocol).
#[derive(Default)]
struct Packets {
    /// Announced as the vehicle identification, PGN FEEC.
    is_vin: bool,
    /// As announced; 0 when nothing announced it.
    size: usize,
    /// Each byte with the place of its two digits; a lost packet leaves 0.
    text: Vec<(u8, [usize; 2])>,
}

/// Looks for a VIN in broadcast frames: in the long messages of a truck, put
/// together by sender, and in the frame 405 of a Tesla. `only_405` tells for a
/// buffer position whether the adapter let nothing but that frame through,
/// because then the id may be missing. `known` finds packets whose start is
/// missing.
fn broadcast(buffer: &[u8], only_405: impl Fn(usize) -> bool, known: &[String]) -> Broadcast {
    let mut out = Broadcast::default();
    let mut open: BTreeMap<[u8; 4], Packets> = BTreeMap::new();
    let mut tesla = [[0u8; 7]; 3];
    for line in line_digits(buffer) {
        let value = |at: usize| (line[at].1 << 4) | line[at + 1].1;
        let (id, data) = match line.len() {
            24 => (8, 8),
            19 => (3, 3),
            16 => (0, 0),
            _ => continue,
        };
        let bytes: [u8; 8] = std::array::from_fn(|i| value(data + 2 * i));
        let digits = |i: usize| [line[data + 2 * i].0, line[data + 2 * i + 1].0];
        if id < 8 {
            let from_405 = match id {
                3 => line[0].1 == 4 && line[1].1 == 0 && line[2].1 == 5,
                _ => only_405(line[0].0),
            };
            // 21 characters in three frames, the VIN is the last 17.
            if !from_405 || !(0x10..=0x12).contains(&bytes[0]) {
                continue;
            }
            tesla[usize::from(bytes[0] - 0x10)].copy_from_slice(&bytes[1..]);
            if bytes[0] == 0x12 && bytes[1..].iter().all(|&b| vin_char(b)) {
                out.found(&tesla.concat()[4..]);
                out.hide((8 - VIN_HIDDEN..8).map(digits));
                out.places += 1;
            }
            continue;
        }
        // "18EBFF00 ..." and "6 0EBFF 00 ..." have the PDU format, the
        // target and the source at the same digits.
        let way: [u8; 4] = std::array::from_fn(|i| line[4 + i].1);
        match value(2) {
            // Announced (broadcast) or requested to send (to one tester).
            0xEC if matches!(bytes[0], 0x10 | 0x20) => {
                let message = Packets {
                    is_vin: bytes[5..] == [0xEC, 0xFE, 0x00],
                    size: usize::from(bytes[1]) | usize::from(bytes[2]) << 8,
                    text: Vec::new(),
                };
                open.insert(way, message);
            }
            0xEB if bytes[0] > 0 => {
                let first = 7 * usize::from(bytes[0] - 1);
                let fits = |vin: &String| {
                    let rest = vin.as_bytes().get(first..).unwrap_or_default();
                    let n = rest.len().min(7);
                    first > 0 && n > 0 && bytes[1..=n] == rest[..n]
                };
                let message = open.entry(way).or_default();
                // Another one, and nothing announced it.
                if first == 0 && message.size == 0 {
                    message.text.clear();
                }
                if message.text.len() < first + 7 {
                    message.text.resize(first + 7, (0, [0, 0]));
                }
                for i in 0..7 {
                    message.text[first + i] = (bytes[1 + i], digits(1 + i));
                }
                // Hidden packet by packet, as one of them may be lost.
                if message.is_vin || known.iter().any(fits) {
                    let tail = (0..7).filter(|i| (VIN_KEEP..VIN_LENGTH).contains(&(first + i)));
                    let new = out.hide(
                        tail.filter(|&i| vin_char(bytes[1 + i]))
                            .map(|i| digits(1 + i)),
                    );
                    // Counted once: the last piece is always in the third one.
                    out.places += usize::from(new && first == 14);
                }
                // Anywhere in it, if this packet is a part of it.
                let near = first.saturating_sub(VIN_LENGTH - 1)
                    ..message.text.len().min(first + 6 + VIN_LENGTH);
                for part in message.text[near].windows(VIN_LENGTH) {
                    let text: [u8; VIN_LENGTH] = std::array::from_fn(|i| part[i].0);
                    if out.found(&text) {
                        let new = out.hide(part[VIN_KEEP..].iter().map(|&(_, digits)| digits));
                        out.places += usize::from(new && !message.is_vin);
                    }
                }
                if message.size > 0 && first + 7 >= message.size {
                    open.remove(&way);
                }
            }
            _ => {}
        }
    }
    out
}

/// All received bytes in one buffer, and from which position on the adapter
/// passes only the frame 405 (or no longer).
fn received(recording: &Recording) -> (Vec<u8>, Vec<(usize, bool)>) {
    let mut rx = Vec::new();
    let mut filter = Vec::new();
    for e in &recording.events {
        match e.direction {
            RecordedDirection::Rx => rx.extend_from_slice(&e.data),
            RecordedDirection::Tx => {
                let command = normalize_command(&e.data);
                let command = String::from_utf8_lossy(&command);
                let sets = [
                    "ATCRA", "ATAR", "ATZ", "ATD", "STFPA", "STFAP", "STFAC", "STFCP",
                ];
                if sets.iter().any(|s| command.starts_with(s)) {
                    let only = ["ATCRA405", "STFPA0405", "STFAP0405"];
                    filter.push((rx.len(), only.iter().any(|s| command.starts_with(s))));
                }
            }
            RecordedDirection::Note => {}
        }
    }
    (rx, filter)
}

fn passes_only_405(filter: &[(usize, bool)], at: usize) -> bool {
    let after = filter.partition_point(|&(from, _)| from <= at);
    after > 0 && filter[after - 1].1
}

/// Hex digits of one line: (position in the buffer, value).
fn line_digits(buffer: &[u8]) -> Vec<Vec<(usize, u8)>> {
    let mut lines = vec![Vec::new()];
    for (i, &c) in buffer.iter().enumerate() {
        if c == b'\r' || c == b'\n' {
            if !lines.last().is_some_and(Vec::is_empty) {
                lines.push(Vec::new());
            }
        } else if let Some(d) = (c as char).to_digit(16) {
            lines.last_mut().unwrap().push((i, d as u8));
        }
    }
    lines.retain(|l| !l.is_empty());
    lines
}

/// Header and frame bytes a continuation line may start with before the
/// VIN goes on: "7E8 21", "18DAF110 21", "1:", "48 6B 10 49 02 02".
const MAX_PREFIX: usize = 16;
/// A checksum byte at the end of a K-line or J1850 line.
const MAX_SUFFIX: usize = 2;
/// Lines in a row that add nothing to the VIN but may stand inside it: a
/// second unit answering a functional 09 02 between the frames of the first.
const MAX_IDLE_LINES: usize = 4;

/// What [`match_from`] tried in vain: (line, digit, nibbles left, idle
/// lines before).
type Tried = HashSet<(usize, usize, usize, usize)>;

/// Matches `target` (nibbles) from line `li`, digit `at` on; returns the
/// buffer positions of the matched nibbles. `idle` counts the lines just
/// before that added nothing. `failed` holds what was tried in vain from
/// the same start, so no way is walked twice.
fn match_from(
    lines: &[Vec<(usize, u8)>],
    li: usize,
    at: usize,
    target: &[u8],
    idle: usize,
    out: &mut Vec<usize>,
    failed: &mut Tried,
) -> bool {
    if target.is_empty() {
        return true;
    }
    let key = (li, at, target.len(), idle);
    if failed.contains(&key) {
        return false;
    }
    let line = &lines[li];
    let mut k = 0;
    while k < target.len() && at + k < line.len() && line[at + k].1 == target[k] {
        out.push(line[at + k].0);
        k += 1;
    }
    if k == target.len() {
        return true;
    }
    // Only a whole byte may continue on the next line, and only once this
    // line is used up (apart from a checksum). A short line may add nothing
    // (another unit answering in between), but only a few in a row: without
    // a limit a failed match went on over every short poll after it, three
    // ways each, and never ended on a long recording.
    let rest = line.len() - (at + k);
    let idle = if k > 0 { 0 } else { idle + 1 };
    if k % 2 == 0 && rest <= MAX_SUFFIX && idle <= MAX_IDLE_LINES && li + 1 < lines.len() {
        for skip in 0..=MAX_PREFIX.min(lines[li + 1].len()) {
            let before = out.len();
            if match_from(lines, li + 1, skip, &target[k..], idle, out, failed) {
                return true;
            }
            out.truncate(before);
        }
    }
    out.truncate(out.len() - k);
    failed.insert(key);
    false
}

/// Replaces the last [`VIN_HIDDEN`] characters of `vin` (or of an immobiliser
/// id, which has as many of them) wherever its bytes appear as hex in
/// `buffer`. Returns how many places were found.
fn mask_hex(buffer: &mut [u8], vin: &[u8]) -> usize {
    let target: Vec<u8> = vin.iter().flat_map(|&b| [b >> 4, b & 0x0F]).collect();
    let keep = 2 * (vin.len() - VIN_HIDDEN);
    let lines = line_digits(buffer);
    let mut hidden = BTreeSet::new();
    let mut places = 0;
    // At most MAX_IDLE_LINES lines in a row add nothing to the VIN, so one
    // start reaches a bounded number of lines and this stays small.
    let mut failed = Tried::new();
    let mut positions = Vec::new();
    for li in 0..lines.len() {
        for at in 0..lines[li].len() {
            if lines[li][at].1 != target[0] {
                continue;
            }
            failed.clear();
            positions.clear();
            if !match_from(&lines, li, at, &target, 0, &mut positions, &mut failed) {
                continue;
            }
            // A place counts once, however many ways lead to it.
            let mut new = false;
            for (n, &p) in positions.iter().enumerate().skip(keep) {
                // Each hidden character becomes "30".
                buffer[p] = if n % 2 == 0 { b'3' } else { b'0' };
                new |= hidden.insert(p);
            }
            if new {
                places += 1;
            }
        }
    }
    places
}

/// Replaces the last characters of `vin` where it stands as plain text.
fn mask_text(data: &mut [u8], vin: &[u8]) -> usize {
    let mut places = 0;
    let mut i = 0;
    while i + vin.len() <= data.len() {
        if data[i..i + vin.len()].eq_ignore_ascii_case(vin) {
            for b in &mut data[i + vin.len() - VIN_HIDDEN..i + vin.len()] {
                *b = MASK;
            }
            places += 1;
            i += vin.len();
        } else {
            i += 1;
        }
    }
    places
}

/// How the answer to a request for the VIN begins, if this is one.
fn asks_for_the_vin(sent: &str) -> Option<&'static str> {
    [("0902", "4902"), ("22F190", "62F190"), ("1A90", "5A90")]
        .iter()
        .find(|(request, _)| stn::messages(sent).any(|m| m.starts_with(request)))
        .map(|&(_, begins)| begins)
}

/// What a normalised command sends to the car.
fn sent_by(command: &[u8]) -> String {
    stn::sent(&String::from_utf8_lossy(command))
}

/// Whether the answer to this request identifies one part, one car or one
/// workshop whatever is in it, and how it begins. The identifiers are those
/// of ISO 14229 and ISO 14230 and three of the VW group (F15A and F15B
/// fingerprints, F17C the FAZIT number of the unit).
fn identifies(sent: &str) -> Option<String> {
    stn::messages(sent).find_map(identifies_plain)
}

fn identifies_plain(command: &str) -> Option<String> {
    let private = |did: &str| {
        matches!(
            did,
            "F183"
                | "F184"
                | "F185"
                | "F18B"
                | "F18C"
                | "F198"
                | "F199"
                | "F19A"
                | "F19B"
                | "F19D"
                | "F80D"
                | "F15A"
                | "F15B"
                | "F17C"
        )
    };
    let begins = |service: &str, id: &str| Some(format!("{service}{id}"));
    if let Some(ids) = command.strip_prefix("22") {
        let mut all = (0..ids.len()).step_by(4).filter_map(|i| ids.get(i..i + 4));
        return all
            .any(private)
            .then(|| begins("62", ids.get(..4)?))
            .flatten();
    }
    let id = command.get(2..4)?;
    match command.get(..2)? {
        "1A" if matches!(
            id,
            "83" | "84" | "85" | "8B" | "8C" | "98" | "99" | "9A" | "9B" | "9D"
        ) =>
        {
            begins("5A", id)
        }
        "09" if id == "0D" => begins("49", id),
        // Seed and key.
        "27" => begins("67", id),
        _ => None,
    }
}

/// Blanks what stands behind `begins` in the answer lines: every byte becomes
/// "30". Headers, lengths and numbers of frames stay, so the file replays.
/// Refusals stay too.
fn blank_answer(answer: &mut [u8], begins: &str) -> bool {
    let mut hidden = false;
    let hide = |line: &mut [u8], digits: &[usize]| {
        for pair in digits.chunks(2) {
            line[pair[0]] = b'3';
            if let Some(&low) = pair.get(1) {
                line[low] = b'0';
            }
        }
        !digits.is_empty()
    };
    // The part number and the software of a VW group unit stand in front.
    let keep = if begins == "5A9B" { 2 * 16 } else { 0 };
    let mut kept = 0;
    let refusal = format!("7F{}", refused_service(begins));
    for line in answer.split_mut(|b| matches!(b, b'\r' | b'\n' | b'>')) {
        let colon = line.iter().position(|&b| b == b':');
        let digits: Vec<usize> = (colon.map_or(0, |at| at + 1)..line.len())
            .filter(|&i| !line[i].is_ascii_whitespace())
            .collect();
        let text: String = digits
            .iter()
            .map(|&i| char::from(line[i].to_ascii_uppercase()))
            .collect();
        // "014" is the length, "7F2231" a refusal, "NO DATA" no answer.
        if text.len() <= 3 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let header = match text.len() % 2 {
            _ if colon.is_some() => 0,
            1 => 3,
            _ if text.len() > 8 && text.starts_with("18DA") => 8,
            _ => 0,
        };
        // Behind the length on CAN, at the start or behind the header of a
        // K-line.
        let places = if header > 0 {
            [header + 2; 3]
        } else {
            [0, 6, 8]
        };
        if places
            .iter()
            .any(|&at| text.get(at..).is_some_and(|t| t.starts_with(&refusal)))
        {
            continue;
        }
        // Behind the first bytes of the answer; else a further frame, behind
        // its number; else everything but the header.
        let start = match text.find(begins).filter(|&at| at >= header) {
            Some(at) => {
                kept = keep;
                at + begins.len()
            }
            None if header > 0 => header + 2,
            None => 0,
        };
        let start = start.min(digits.len());
        let first = (start + kept).min(digits.len());
        kept -= first - start;
        hidden |= hide(line, &digits[first..]);
    }
    hidden
}

/// "62" answers "22".
fn refused_service(begins: &str) -> String {
    let service = begins
        .get(..2)
        .and_then(|s| u8::from_str_radix(s, 16).ok())
        .unwrap_or(0);
    format!("{:02X}", service.wrapping_sub(0x40))
}

/// Commands the adapter answers with what it calls itself. Not those that
/// make it listen (ATMA): what comes then is the traffic of the car.
fn asks_the_adapter(command: &[u8]) -> bool {
    [
        &b"ATZ"[..],
        b"ATI",
        b"ATWS",
        b"AT@",
        b"STI",
        b"STDI",
        b"STSN",
        b"STMFR",
        b"STBT",
    ]
    .iter()
    .any(|c| command.starts_with(c))
}

/// What the adapter says about itself: its serial number and the name the
/// owner may give it go, an address in its greeting too. "OK" and "?" stay.
fn blank_adapter_answer(command: &[u8], answer: &mut [u8]) -> bool {
    let own = [&b"AT@2"[..], b"AT@3", b"STSN", b"STBT"]
        .iter()
        .any(|c| command.starts_with(c));
    let mut hidden = false;
    for line in answer.split_mut(|b| matches!(b, b'\r' | b'\n' | b'>')) {
        let text = String::from_utf8_lossy(line).into_owned();
        let echo = !own && normalize_command(line) == command;
        if echo || matches!(text.trim(), "" | "OK" | "?") {
            continue;
        }
        let gone = private_places(&text, &Known::default());
        // Not ASCII: the places do not count bytes.
        let whole = own || !line.is_ascii();
        for (i, b) in line.iter_mut().enumerate() {
            if (whole || gone.get(i) == Some(&true)) && !b.is_ascii_whitespace() && *b != MASK {
                *b = MASK;
                hidden = true;
            }
        }
    }
    hidden
}

/// Data the user typed by hand into a request that writes, a key, or a name
/// for the adapter.
fn blank_command(data: &mut [u8]) -> bool {
    let command = normalize_command(data);
    let writes = |message: &str| match message.get(..2) {
        Some("2E") => Some(6),
        Some("3B" | "27") => Some(4),
        _ => None,
    };
    let sent = sent_by(&command);
    let keep = match stn::messages(&sent).find_map(|m| Some((m, writes(m)?))) {
        // Everything behind it, also a second D of an STPX.
        Some((message, keep)) => {
            let from = command
                .windows(message.len())
                .position(|w| w == message.as_bytes());
            from.unwrap_or(0) + keep
        }
        None if command.starts_with(b"AT@3") => 4,
        None => return false,
    };
    let mut hidden = false;
    for b in data
        .iter_mut()
        .filter(|b| !b.is_ascii_whitespace())
        .skip(keep)
    {
        hidden |= *b != MASK;
        *b = MASK;
    }
    hidden
}

/// An immobiliser id of the VW group: 14 characters, the maker's letters, Z,
/// then mostly digits.
pub(crate) fn immobiliser_id(id: &[u8]) -> bool {
    id.len() == 14
        && id[..2].iter().all(u8::is_ascii_uppercase)
        && id[2] == b'Z'
        && id.iter().all(|&b| vin_char(b))
        && id[7..].iter().all(u8::is_ascii_digit)
}

/// Those in the bytes of the answers.
fn immobiliser_ids_in(answers: &[Vec<String>]) -> Vec<Vec<u8>> {
    let mut found: Vec<Vec<u8>> = Vec::new();
    for lines in answers {
        for format in [
            HeaderFormat::None,
            HeaderFormat::Can11,
            HeaderFormat::Can29,
            HeaderFormat::KLine,
        ] {
            for message in split_messages(lines, format) {
                for id in message.bytes.windows(14) {
                    if immobiliser_id(id) && !found.iter().any(|f| f == id) {
                        found.push(id.to_vec());
                    }
                }
            }
        }
    }
    found
}

fn masked(vin: &str) -> String {
    let keep: String = vin.chars().take(17 - VIN_HIDDEN).collect();
    format!("{keep}{}", (MASK as char).to_string().repeat(VIN_HIDDEN))
}

/// The kind of a request, for the preview.
fn request_kind(command: &[u8]) -> String {
    if command.starts_with(b"AT") || command.starts_with(b"ST") {
        return l(
            "Adapter-Einstellungen (AT, ST)",
            "Adapter settings (AT, ST)",
        )
        .to_string();
    }
    let service = if command.len() >= 2 && command[..2].iter().all(u8::is_ascii_hexdigit) {
        String::from_utf8_lossy(&command[..2]).into_owned()
    } else {
        String::new()
    };
    let name = match service.as_str() {
        "01" => l("Live-Werte", "Live values"),
        "02" => l("Freeze Frame", "Freeze frame"),
        "03" | "07" | "0A" => l("Fehlerspeicher (OBD)", "Fault memory (OBD)"),
        "04" | "14" => l("Fehler löschen", "Clearing faults"),
        "05" | "06" => l("Testergebnisse", "Test results"),
        "09" => l(
            "Fahrzeugdaten (VIN, Software)",
            "Vehicle data (VIN, software)",
        ),
        "10" | "3E" => l("Diagnosesitzung", "Diagnostic session"),
        "19" | "18" => l("Fehlerspeicher (UDS, KWP)", "Fault memory (UDS, KWP)"),
        "1A" | "21" | "22" => l(
            "Herstellerwerte und Kennungen",
            "Manufacturer values and IDs",
        ),
        "" => l("Sonstiges", "Other"),
        _ => l("Weitere Dienste", "Further services"),
    };
    if service.is_empty() {
        name.to_string()
    } else {
        format!("{name} ({service})")
    }
}

/// The recording made fit to share, see the module text. `known_vins` are
/// VINs the program knows from elsewhere (the connected car); the ones in
/// the traffic are found anyway.
pub fn share_recording(recording: &Recording, known_vins: &[&str]) -> SharedRecording {
    let known = Known {
        vins: known_vins,
        ..Known::default()
    };
    share_recording_with(recording, &known)
}

/// The same with everything else the program knows about this car and this
/// computer: the names in it go from the notes.
pub fn share_recording_with(recording: &Recording, known: &Known<'_>) -> SharedRecording {
    let mut vins: Vec<String> = known
        .vins
        .iter()
        .map(|v| v.trim().to_ascii_uppercase())
        .filter(|v| plausible_vin(v.as_bytes()))
        .collect();
    let said = answers(recording);
    // All rx bytes in one buffer, so a VIN split over two reads is found;
    // masking keeps every length, so the pieces go back where they were.
    let (mut rx, filter) = received(recording);
    let sent = broadcast(&rx, |at| passes_only_405(&filter, at), &[]);
    let single = SingleBytes::of(&recording.events);
    let found = vins_in(&said).into_iter().chain(sent.vins);
    for vin in found.chain(single.vins()) {
        if !vins.contains(&vin) {
            vins.push(vin);
        }
    }

    let mut out = recording.clone();
    let transport_removed = !out.transport.is_empty();
    out.transport.clear();
    // The date stays, the time of day goes.
    out.created = out.created.chars().take(10).collect();
    out.skipped_lines = 0;
    out.truncated = false;

    // Where in it the answers with a VIN are, and those that have to go.
    let mut answers: Vec<(&str, std::ops::Range<usize>)> = Vec::new();
    // Before the first command stands at most a greeting of the adapter.
    let mut blank: Vec<(Vec<u8>, std::ops::Range<usize>)> = vec![(b"ATI".to_vec(), 0..0)];
    let mut asked = None;
    let mut goes = true;
    let mut asks_the_car = false;
    let mut at = 0;
    for e in &out.events {
        match e.direction {
            RecordedDirection::Tx => {
                let command = normalize_command(&e.data);
                let sent = sent_by(&command);
                // Listening for an answer that takes its time.
                let waits = asks_the_car && matches!(&command[..], b"STM" | b"ATMA");
                if command.is_empty() || waits || stn::goes_on(&sent) {
                    continue;
                }
                asked = asks_for_the_vin(&sent);
                if let Some(begins) = asked {
                    answers.push((begins, at..at));
                }
                asks_the_car = asked.is_some() || identifies(&sent).is_some();
                goes = asks_the_adapter(&command) || identifies(&sent).is_some();
                if goes {
                    blank.push((command, at..at));
                }
            }
            RecordedDirection::Rx => {
                at += e.data.len();
                if asked.is_some()
                    && let Some((_, answer)) = answers.last_mut()
                {
                    answer.end = at;
                }
                if goes && let Some((_, answer)) = blank.last_mut() {
                    answer.end = at;
                }
            }
            RecordedDirection::Note => {}
        }
    }
    let original: Vec<Vec<u8>> = answers
        .iter()
        .map(|(_, a)| rx[a.clone()].to_vec())
        .collect();
    let sent = broadcast(&rx, |at| passes_only_405(&filter, at), &vins);
    for [high, low] in sent.hidden {
        rx[high] = b'3';
        rx[low] = b'0';
    }
    let mut places = sent.places;
    for vin in &vins {
        places += mask_hex(&mut rx, vin.as_bytes());
        places += mask_text(&mut rx, vin.as_bytes());
    }
    // No whole VIN in it, where no rule above can find anything: a line is
    // missing, as clones on a K-line do. So all of it goes.
    for ((begins, answer), original) in answers.into_iter().zip(original) {
        let answer = &mut rx[answer];
        if *answer == *original {
            places += usize::from(blank_answer(answer, begins));
        }
    }
    let mut ids = 0;
    for id in immobiliser_ids_in(&said) {
        ids += mask_hex(&mut rx, &id) + mask_text(&mut rx, &id);
    }
    for (command, answer) in blank {
        let answer = &mut rx[answer];
        ids += usize::from(match identifies(&sent_by(&command)) {
            Some(begins) => blank_answer(answer, &begins),
            None => blank_adapter_answer(&command, answer),
        });
    }
    let mut from = 0;
    let mut log = LogView::new(known.home.to_string());
    for e in out.events.iter_mut() {
        match e.direction {
            RecordedDirection::Rx => {
                let n = e.data.len();
                e.data.copy_from_slice(&rx[from..from + n]);
                from += n;
            }
            RecordedDirection::Tx => {
                for vin in &vins {
                    places += mask_hex(&mut e.data, vin.as_bytes());
                    places += mask_text(&mut e.data, vin.as_bytes());
                }
                ids += usize::from(blank_command(&mut e.data));
            }
            RecordedDirection::Note => {
                for vin in &vins {
                    places += mask_text(&mut e.data, vin.as_bytes());
                }
                // The replay skips notes, so their length does not matter.
                // What an adapter without a chip of its own says on the
                // K-line is only in the log, so a line of it is cleaned as
                // one.
                let note = log.line(&String::from_utf8_lossy(&e.data));
                let note = match note.strip_prefix("  ") {
                    Some(line) if holds_known(line, known) => "[line hidden]".to_string(),
                    Some(line) => line.to_string(),
                    None => clean_text(&note, known),
                };
                e.data = note.into_bytes();
            }
        }
    }
    let (more_places, more_ids) = single.hide(&mut out.events, &vins);
    places += more_places;
    ids += more_ids;
    for field in [&mut out.adapter, &mut out.protocol] {
        let mut bytes = std::mem::take(field).into_bytes();
        for vin in &vins {
            places += mask_text(&mut bytes, vin.as_bytes());
        }
        *field = clean_text(&String::from_utf8_lossy(&bytes), &Known::default());
    }

    let file = write_recording(&out);
    let info = describe_recording(&out);
    let mut requests: BTreeMap<String, usize> = BTreeMap::new();
    for e in out
        .events
        .iter()
        .filter(|e| e.direction == RecordedDirection::Tx)
    {
        let command = normalize_command(&e.data);
        if !command.is_empty() {
            *requests.entry(request_kind(&command)).or_default() += 1;
        }
    }
    let mut requests: Vec<(String, usize)> = requests.into_iter().collect();
    requests.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let sample = String::from_utf8_lossy(&file)
        .lines()
        .take(12)
        .map(str::to_string)
        .collect();
    SharedRecording {
        preview: SharePreview {
            duration_seconds: info.duration_seconds,
            exchanges: info.exchanges,
            adapter: info.adapter,
            protocol: info.protocol,
            created: out.created.clone(),
            vins: vins.iter().map(|v| masked(v)).collect(),
            vin_places: places,
            ids_hidden: ids,
            transport_removed,
            requests,
            sample,
            bytes: file.len(),
        },
        file,
    }
}
