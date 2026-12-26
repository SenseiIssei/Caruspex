//! Values a car broadcasts on its CAN bus by itself, as a DBC file describes
//! them: no request, the control units send these frames all the time. Tesla
//! is the main case (no standard OBD at all), but many makers broadcast
//! battery and drive values the same way.
//!
//! A signal is written the way DBC files write it, prefixed with "DBC:":
//!
//! ```text
//! DBC:0|16@1+(0.01,0)              bits 0 to 15, Intel order, unsigned
//! DBC:16|16@1-(-0.1,0)             signed, factor -0.1
//! DBC:2|12@1+(0.002,0) m1@0|2@1    only in frames whose multiplexer
//!                                  (bits 0 and 1) has the value 1
//! DBC:0|11@1+(0.1,0) m3-255@0|8 m8-255@56|8
//!                                  a range instead of one value, and up to
//!                                  two such conditions
//! DBC:16|16@1+(1,0) m0@0|8; DBC:0|8@1+(1,0) m1@0|8
//!                                  the same value in several layouts, the
//!                                  first one that fits the frame counts
//! ```
//!
//! start|length@order sign (factor,offset); order 1 is Intel (little
//! endian, start is the lowest bit), 0 is Motorola (big endian, start is the
//! highest bit in DBC numbering). The value is raw * factor + offset.
//! The request of such a value is "CAN" plus the 11-bit id: "CAN132".

use caruspex_i18n::l;

/// A field that says whether a frame carries the signal: only when its raw
/// value is from `first` to `last`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanCondition {
    pub start: i32,
    pub length: i32,
    pub intel: bool,
    pub first: i32,
    pub last: i32,
}

impl CanCondition {
    fn holds(&self, frame: &[u8]) -> bool {
        if !(0..512).contains(&self.start)
            || !(1..=64).contains(&self.length)
            || self.first < 0
            || self.last < self.first
        {
            return false;
        }
        if last_byte(self.start, self.length, self.intel) as usize >= frame.len() {
            return false;
        }
        let raw = can_bits(frame, self.start, self.length, self.intel);
        (self.first as u64..=self.last as u64).contains(&raw)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanSignal {
    pub start: i32,
    pub length: i32,
    pub intel: bool,
    pub is_signed: bool,
    pub factor: f64,
    pub offset: f64,
    /// Multiplexed signals: only frames in which all of these hold.
    pub conditions: [Option<CanCondition>; 2],
}

impl Default for CanSignal {
    fn default() -> Self {
        Self {
            start: 0,
            length: 0,
            intel: true,
            is_signed: false,
            factor: 1.0,
            offset: 0.0,
            conditions: [None; 2],
        }
    }
}

/// Decimal digits from `at` on, as `atoi` reads them.
fn number(s: &[u8], at: &mut usize) -> Option<i32> {
    let begin = *at;
    while *at < s.len() && s[*at].is_ascii_digit() {
        *at += 1;
    }
    if *at == begin {
        return None;
    }
    Some(digits(&s[begin..*at]))
}

/// An all-digit text as a number; one that does not fit is too big for
/// every check that follows.
fn digits(s: &[u8]) -> i32 {
    std::str::from_utf8(s)
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(i32::MAX)
}

/// "start|length@order sign": the field part of a DBC signal.
/// Returns start, length, Intel order and (if asked for) the sign.
fn parse_field(s: &[u8], at: &mut usize, with_sign: bool) -> Option<(i32, i32, bool, bool)> {
    let start = number(s, at)?;
    if *at >= s.len() || s[*at] != b'|' {
        return None;
    }
    *at += 1;
    let length = number(s, at)?;
    if *at >= s.len() || s[*at] != b'@' {
        return None;
    }
    *at += 1;
    if *at >= s.len() || (s[*at] != b'0' && s[*at] != b'1') {
        return None;
    }
    let intel = s[*at] == b'1';
    *at += 1;
    let mut signed = false;
    if with_sign {
        if *at >= s.len() || (s[*at] != b'+' && s[*at] != b'-') {
            return None;
        }
        signed = s[*at] == b'-';
        *at += 1;
    }
    ((1..=64).contains(&length) && (0..512).contains(&start))
        .then_some((start, length, intel, signed))
}

/// `strtod` over the whole text: an empty text is 0, anything left over fails.
fn whole_number(s: &[u8]) -> Option<f64> {
    if s.is_empty() {
        return Some(0.0);
    }
    std::str::from_utf8(s).ok()?.parse().ok()
}

/// "DBC:..." as described above. `Err` with a reason in the active language.
pub fn parse_can_signal(text: &str) -> Result<CanSignal, String> {
    let s: Vec<u8> = text
        .bytes()
        .filter(|c| !c.is_ascii_whitespace() && *c != 0x0B)
        .collect();
    let fail = || {
        format!(
            "{}{}",
            l(
                "Kein gültiges CAN-Signal (erwartet z.B. DBC:0|16@1+(0.01,0)): ",
                "Not a valid CAN signal (expected e.g. DBC:0|16@1+(0.01,0)): "
            ),
            text
        )
    };
    if !s.starts_with(b"DBC:") {
        return Err(fail());
    }
    let mut at = 4;
    let mut sig = CanSignal::default();
    let (start, length, intel, signed) = parse_field(&s, &mut at, true).ok_or_else(fail)?;
    sig.start = start;
    sig.length = length;
    sig.intel = intel;
    sig.is_signed = signed;
    if at >= s.len() || s[at] != b'(' {
        return Err(fail());
    }
    at += 1;
    let comma = s[at..].iter().position(|&c| c == b',').map(|p| p + at);
    let close = s[at..].iter().position(|&c| c == b')').map(|p| p + at);
    let (Some(comma), Some(close)) = (comma, close) else {
        return Err(fail());
    };
    if comma > close {
        return Err(fail());
    }
    sig.factor = whole_number(&s[at..comma]).ok_or_else(fail)?;
    sig.offset = whole_number(&s[comma + 1..close]).ok_or_else(fail)?;
    at = close + 1;
    if at < s.len() {
        // Multiplexers: m<value>[-<last value>]@<start>|<length>[@<order>]
        if s[at] != b'm' {
            return Err(fail());
        }
        let mut texts = s[at + 1..].split(|&c| c == b'm');
        for slot in &mut sig.conditions {
            let Some(text) = texts.next() else { break };
            *slot = Some(parse_condition(text).ok_or_else(fail)?);
        }
        if texts.next().is_some() {
            return Err(fail());
        }
    }
    Ok(sig)
}

/// "<value>[-<last value>]@<start>|<length>[@<order>]"
fn parse_condition(text: &[u8]) -> Option<CanCondition> {
    let mut at = 0;
    let first = number(text, &mut at)?;
    let mut last = first;
    if text.get(at) == Some(&b'-') {
        at += 1;
        last = number(text, &mut at)?;
    }
    if text.get(at) != Some(&b'@') || last < first {
        return None;
    }
    // The order is optional here; Intel unless said otherwise.
    let mut field = text[at + 1..].to_vec();
    if !field.contains(&b'@') {
        field.extend_from_slice(b"@1");
    }
    let mut end = 0;
    let (start, length, intel, _) = parse_field(&field, &mut end, false)?;
    (end == field.len()).then_some(CanCondition {
        start,
        length,
        intel,
        first,
        last,
    })
}

/// The layouts of one value, separated by ";".
pub fn parse_can_signals(text: &str) -> Result<Vec<CanSignal>, String> {
    text.split(';').map(parse_can_signal).collect()
}

/// "CAN132" -> 0x132. `None` if it is not "CAN" plus an 11-bit id in hex.
pub fn parse_monitor_request(request: &str) -> Option<u32> {
    let s = request.to_ascii_uppercase();
    if s.len() < 4 || s.len() > 6 || !s.starts_with("CAN") {
        return None;
    }
    let id = &s[3..];
    if !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let can_id = u32::from_str_radix(id, 16).ok()?;
    (can_id <= 0x7FF).then_some(can_id)
}

/// The raw bits of a field, as DBC counts them.
pub(crate) fn can_bits(frame: &[u8], start: i32, length: i32, intel: bool) -> u64 {
    let mut raw: u64 = 0;
    if intel {
        // Bit i of the frame is bit (i % 8) of byte i / 8, the field runs
        // upwards from start.
        for i in 0..length {
            let pos = start + i;
            let byte = (pos / 8) as usize;
            if byte >= frame.len() {
                break;
            }
            raw |= u64::from((frame[byte] >> (pos % 8)) & 1) << i;
        }
        return raw;
    }
    // Motorola: start is the most significant bit; within a byte the field
    // goes down towards bit 0, then continues at bit 7 of the next byte.
    let mut pos = start;
    for _ in 0..length {
        let byte = (pos / 8) as usize;
        let bit = if byte < frame.len() {
            (frame[byte] >> (pos % 8)) & 1
        } else {
            0
        };
        raw = (raw << 1) | u64::from(bit);
        pos = if pos % 8 == 0 { pos + 15 } else { pos - 1 };
    }
    raw
}

/// Highest frame byte a field touches, to tell a short frame.
fn last_byte(start: i32, length: i32, intel: bool) -> i32 {
    if intel {
        return (start + length - 1) / 8;
    }
    let mut pos = start;
    let mut highest = pos / 8;
    for _ in 1..length {
        pos = if pos % 8 == 0 { pos + 15 } else { pos - 1 };
        highest = highest.max(pos / 8);
    }
    highest
}

/// The value of a signal in one frame. `None` if the frame is too short or a
/// multiplexed signal is not in this frame.
pub fn decode_can_signal(signal: &CanSignal, frame: &[u8]) -> Option<f64> {
    // The parser accepts a start below 512 only; a signal built by hand
    // with a larger start would overflow the bit position arithmetic.
    if !(0..512).contains(&signal.start) || !(1..=64).contains(&signal.length) {
        return None;
    }
    let size = frame.len() as i64;
    if i64::from(last_byte(signal.start, signal.length, signal.intel)) >= size {
        return None;
    }
    if !signal.conditions.iter().flatten().all(|c| c.holds(frame)) {
        return None;
    }
    let raw = can_bits(frame, signal.start, signal.length, signal.intel);
    let number = if signal.is_signed {
        let shift = 64 - signal.length as u32;
        ((raw << shift) as i64 >> shift) as f64
    } else {
        raw as f64
    };
    let value = number * signal.factor + signal.offset;
    value.is_finite().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal(start: i32, length: i32, intel: bool, is_signed: bool) -> CanSignal {
        CanSignal {
            start,
            length,
            intel,
            is_signed,
            factor: 1.0,
            offset: 0.0,
            conditions: [None, None],
        }
    }

    #[test]
    fn decode_signed_63_and_64_bit_signals_without_overflow() {
        // Signed 63-bit negative value (-1 in two's complement: 63 one-bits).
        let frame63 = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F];
        assert_eq!(
            decode_can_signal(&signal(0, 63, true, true), &frame63),
            Some(-1.0)
        );

        // Signed 63-bit minimum value (-2^62).
        let frame63_min = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40];
        assert_eq!(
            decode_can_signal(&signal(0, 63, true, true), &frame63_min),
            Some(-((1i64 << 62) as f64))
        );

        // Signed 64-bit negative value (-1 = 0xFFFF_FFFF_FFFF_FFFF).
        let frame64 = [0xFF; 8];
        assert_eq!(
            decode_can_signal(&signal(0, 64, true, true), &frame64),
            Some(-1.0)
        );

        // Signed 64-bit negative value (-42).
        let frame64_neg = (-42i64).to_le_bytes();
        assert_eq!(
            decode_can_signal(&signal(0, 64, true, true), &frame64_neg),
            Some(-42.0)
        );
    }

    #[test]
    fn decode_rejects_out_of_range_start_and_length() {
        let frame = [0u8; 8];
        assert_eq!(decode_can_signal(&signal(-1, 8, true, false), &frame), None);
        assert_eq!(decode_can_signal(&signal(0, 0, true, false), &frame), None);
        assert_eq!(decode_can_signal(&signal(0, 65, true, true), &frame), None);
        // A start the parser would refuse must not overflow either.
        assert_eq!(
            decode_can_signal(&signal(512, 8, true, false), &frame),
            None
        );
        assert_eq!(
            decode_can_signal(&signal(i32::MAX, 8, true, true), &frame),
            None
        );
        assert_eq!(
            decode_can_signal(&signal(i32::MAX, 8, false, true), &frame),
            None
        );
        let mut multiplexed = signal(0, 8, true, false);
        multiplexed.conditions[0] = Some(CanCondition {
            start: i32::MAX,
            length: 8,
            intel: true,
            first: 0,
            last: 5,
        });
        assert_eq!(decode_can_signal(&multiplexed, &frame), None);
    }
}
