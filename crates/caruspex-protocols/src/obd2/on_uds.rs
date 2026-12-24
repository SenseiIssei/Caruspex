//! Freeze frames and test counters of cars that send their emission data only
//! over UDS (OBDonUDS, SAE J1979-2).
//!
//! The requests are in the Californian rules (13 CCR 2195 ff., table 4). How
//! the answers to 19 04 and 19 06 are laid out is known from one free project
//! only (zeloscloud/zelos-extension-obd, MIT), and that is a simulation. So
//! an answer counts only if every byte of it adds up.
use super::*;

/// The first time a fault came up and the latest one.
const FRAME_RECORDS: [u8; 2] = [0x00, 0xF0];
/// The counters of a test: how often it ran, how often it could have.
const COUNTER_RECORD: u8 = 0x91;
const TIMEOUT_MS: u64 = 4000;
/// Every code costs a question of its own.
const MAX_COUNTED_CODES: usize = 32;

/// The service 19 question for a classic list of codes: all severities, so
/// that no class is left out.
pub(super) fn list_request(service: u8) -> Option<&'static str> {
    match service {
        0x03 => Some(CONFIRMED),
        0x07 => Some("19423304FF"),
        0x0A => Some("195533"),
        _ => None,
    }
}

const CONFIRMED: &str = "19423308FF";

/// The fault classes of WWH-OBD (UN R49, annex 9B, 4.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmissionClass {
    A,
    B1,
    B2,
    C,
}

impl EmissionClass {
    /// Bits 1 to 4 of the severity byte (udsoncan, MIT). Bit 0 means "not
    /// classified"; more than one class at a time says nothing.
    fn from_severity(severity: u8) -> Option<Self> {
        match severity & 0x1F {
            0x02 => Some(Self::A),
            0x04 => Some(Self::B1),
            0x08 => Some(Self::B2),
            0x10 => Some(Self::C),
            _ => None,
        }
    }

    /// "A", "B1", "B2", "C"
    pub fn letter(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B1 => "B1",
            Self::B2 => "B2",
            Self::C => "C",
        }
    }

    /// "Fehlerklasse B1" / "Fault class B1"
    pub fn label(self) -> String {
        format!("{} {}", l("Fehlerklasse", "Fault class"), self.letter())
    }

    /// What the class means, in one plain sentence. Not how urgent it is: that
    /// has one rule for all faults, in caruspex-advice.
    pub fn text(self) -> &'static str {
        match self {
            Self::A => l(
                "Die Abgaswerte gelten als zu hoch.",
                "The emissions are taken to be too high.",
            ),
            Self::B1 => l(
                "Die Abgaswerte können zu hoch sein, wie stark ist unklar.",
                "The emissions may be too high, by how much is unclear.",
            ),
            Self::B2 => l(
                "Der Fehler wirkt auf die Abgaswerte, sie liegen aber vermutlich noch unter dem Grenzwert.",
                "The fault affects the emissions, but they are probably still below the limit.",
            ),
            Self::C => l(
                "Der Einfluss auf die Abgaswerte ist klein, die Vorschrift bleibt eingehalten.",
                "The effect on the emissions is small, they stay within the legal limit.",
            ),
        }
    }
}

/// The third byte is a failure type in the two formats of SAE J2012-DA only.
/// Every place that names a code asks here, or a fault and its freeze frame
/// would end up with different names.
fn has_failure_type(format: u8) -> bool {
    matches!(format, 0x00 | 0x04)
}

/// The faults of an answer to [`list_request`] and whether it was whole.
/// `None` if no unit sent a list.
pub(super) fn faults(answer: &ElmResult, kind: &str) -> Option<(Vec<Fault>, bool)> {
    let mut out: Vec<Fault> = Vec::new();
    let mut listed = false;
    let mut whole = !answer.incomplete;
    for (i, data) in answer.messages.iter().enumerate() {
        // 42: group, status mask, severity mask, format, then severity, code
        // (3) and status. 55: group, status mask, format, then code (3) and
        // status.
        let (head, size, at) = match data.first() {
            Some(0x42) => (5, 5, 1),
            Some(0x55) => (4, 4, 0),
            _ => continue,
        };
        let Some((head, records)) = data.split_at_checked(head) else {
            whole = false;
            continue;
        };
        listed = true;
        let has_type = head.last().is_some_and(|format| has_failure_type(*format));
        let source = source_at(answer, i);
        let records = records.chunks_exact(size);
        whole &= is_padding(records.remainder());
        for record in records {
            let code = decode_dtc(i32::from(record[at]), i32::from(record[at + 1]));
            let failure_type = if has_type { record[at + 2] } else { 0 };
            let known = |f: &Fault| {
                f.code == code && f.failure_type == failure_type && f.ecu_source == source
            };
            if code.is_empty() || out.iter().any(known) {
                continue;
            }
            out.push(Fault {
                kind: kind.to_string(),
                text: lookup_dtc(&code, "").text,
                throttle_related: is_throttle_dtc(&code),
                ecu: ecu_display_name(&source),
                ecu_source: source.clone(),
                failure_type,
                emission_class: (at == 1)
                    .then(|| EmissionClass::from_severity(record[0]))
                    .flatten(),
                code,
            });
        }
    }
    listed.then_some((out, whole))
}

/// A code with the control unit that reported it.
struct Code {
    source: String,
    bytes: [u8; 3],
    failure_type: u8,
}

impl Code {
    fn text(&self) -> String {
        decode_dtc(i32::from(self.bytes[0]), i32::from(self.bytes[1]))
    }

    fn full_text(&self) -> String {
        full_code(&self.text(), self.failure_type)
    }

    fn request(&self, sub: u8, record: u8) -> String {
        let [a, b, c] = self.bytes;
        format!("19{sub:02X}{a:02X}{b:02X}{c:02X}{record:02X}")
    }
}

/// The codes of an answer. `42 group mask severities format`, then severity,
/// code (3) and status; or `1A mask record`, then code (3) and status.
fn codes(data: &[u8]) -> Vec<[u8; 3]> {
    let (start, step, at) = match data.first() {
        Some(0x42) => (5, 5, 1),
        Some(0x1A) => (3, 4, 0),
        _ => return Vec::new(),
    };
    data.get(start..)
        .unwrap_or_default()
        .chunks_exact(step)
        .map(|c| [c[at], c[at + 1], c[at + 2]])
        .filter(|c| *c != [0; 3])
        .collect()
}

fn is_padding(rest: &[u8]) -> bool {
    rest.iter().all(|b| matches!(b, 0x00 | 0x55 | 0xAA | 0xCC))
}

/// What follows `sub code(3) status record`, if the answer is to this question.
fn record_of(data: &[u8], sub: u8, code: [u8; 3], record: u8) -> Option<&[u8]> {
    let ours = data.len() > 6 && data[0] == sub && data[1..4] == code && data[5] == record;
    ours.then(|| &data[6..])
}

/// `count`, then for each value F4, PID and its data. The length comes from
/// the PID table, so an unknown PID makes the rest unreadable.
fn frame_values(record: &[u8]) -> Option<Vec<(i32, &[u8])>> {
    let (&count, mut rest) = record.split_first()?;
    let mut values = Vec::new();
    for _ in 0..count {
        let (&[high, pid], data) = rest.split_first_chunk::<2>()?;
        if high != 0xF4 {
            return None;
        }
        let pid = i32::from(pid);
        // The code that stored the frame, as in service 02.
        let length = if pid == 0x02 {
            2
        } else {
            usize::try_from(find_pid(pid)?.bytes).ok()?
        };
        if length == 0 || data.len() < length {
            return None;
        }
        let (value, after) = data.split_at(length);
        if pid != 0x02 {
            values.push((pid, value));
        }
        rest = after;
    }
    (!values.is_empty() && is_padding(rest)).then_some(values)
}

/// Numerator and denominator, two bytes each.
fn counters(record: &[u8]) -> Option<(i32, i32)> {
    let (&[a, b, c, d], rest) = record.split_first_chunk::<4>()?;
    let number = |high, low| i32::from(u16::from_be_bytes([high, low]));
    is_padding(rest).then(|| (number(a, b), number(c, d)))
}

impl Obd2<'_> {
    /// `22 F810` answered with 01 (zeloscloud/zelos-extension-obd, MIT). The
    /// Californian rules ask such cars for every code with the severity mask
    /// 02, so there the bit does not say that a limit is exceeded.
    pub(super) fn speaks_j1979_2(&mut self) -> bool {
        self.elm
            .uds_request("22F810", TIMEOUT_MS)
            .messages
            .iter()
            .any(|m| m.starts_with(&[0xF8, 0x10, 0x01]))
    }

    /// All codes of an answer, each unit's code once. `None` if no unit sent a
    /// list, which is not an empty one. `Err` if the adapter or the bus failed.
    fn uds_codes(&mut self, request: &str) -> Result<Option<Vec<Code>>, String> {
        let answer = self.elm.uds_request(request, TIMEOUT_MS);
        if matches!(answer.status, ElmStatus::AdapterError | ElmStatus::BusError) {
            return Err(answer.message);
        }
        let mut out: Vec<Code> = Vec::new();
        let mut listed = false;
        for (i, message) in answer.messages.iter().enumerate() {
            listed |= matches!(message.first(), Some(0x42 | 0x1A));
            let source = source_at(&answer, i);
            // 1A names no format, so J2012-DA is assumed.
            let has_type = match message.as_slice() {
                [0x42, _, _, _, format, ..] => has_failure_type(*format),
                _ => true,
            };
            for bytes in codes(message) {
                if !out.iter().any(|c| c.bytes == bytes && c.source == source) {
                    out.push(Code {
                        source: source.clone(),
                        bytes,
                        failure_type: if has_type { bytes[2] } else { 0 },
                    });
                }
            }
        }
        Ok(listed.then_some(out))
    }

    /// A Mercedes Sprinter confirms the clearing and keeps the codes of the
    /// engine (CzarofAK/sprinter-wwh-obd, MIT), so they are read once more.
    /// Permanent codes do not count, no tester can clear those.
    pub(super) fn uds_codes_are_gone(&mut self) -> Result<(), String> {
        // A memory that cannot be read back is not a cleared one.
        let Some(left) = self.uds_codes(CONFIRMED)? else {
            self.still_answers()?;
            return Err(no_fault_memory());
        };
        if left.is_empty() {
            return Ok(());
        }
        let codes: Vec<String> = left.iter().map(Code::full_text).collect();
        Err(format!(
            "{} {}",
            l(
                "Das Auto hat das Löschen bestätigt, diese Codes stehen aber noch im Speicher:",
                "The car confirmed the clearing, but these codes are still stored:",
            ),
            codes.join(", ")
        ))
    }

    /// The first and the latest freeze frame of each confirmed code. If a
    /// fault came up once only, both are the same and the second is left out.
    pub(super) fn uds_freeze_frames(
        &mut self,
        max_frames: usize,
    ) -> Result<Vec<FreezeFrame>, String> {
        let Some(codes) = self.uds_codes(CONFIRMED)? else {
            self.still_answers()?;
            return Ok(Vec::new());
        };
        let mut out: Vec<FreezeFrame> = Vec::new();
        for code in &codes {
            let mut first: Option<Vec<LiveValue>> = None;
            for (frame, record) in FRAME_RECORDS.into_iter().enumerate() {
                if out.len() >= max_frames {
                    return Ok(out);
                }
                let answer = self
                    .elm
                    .uds_request(&code.request(0x04, record), TIMEOUT_MS);
                let found = answer.messages.iter().enumerate().find_map(|(i, m)| {
                    if source_at(&answer, i) != code.source {
                        return None;
                    }
                    frame_values(record_of(m, 0x04, code.bytes, record)?)
                });
                let Some(found) = found else {
                    continue;
                };
                let values: Vec<LiveValue> = found
                    .into_iter()
                    .filter_map(|(pid, data)| Some((find_pid(pid)?, ints(data))))
                    .flat_map(|(spec, data)| {
                        decode_pid(spec, &data)
                            .iter()
                            .map(|reading| make_value(spec, reading, &code.source))
                            .collect::<Vec<_>>()
                    })
                    .collect();
                if values.is_empty() || first.as_ref() == Some(&values) {
                    continue;
                }
                first.get_or_insert_with(|| values.clone());
                out.push(FreezeFrame {
                    frame: frame as i32,
                    dtc: code.text(),
                    failure_type: code.failure_type,
                    ecu: ecu_display_name(&code.source),
                    ecu_source: code.source.clone(),
                    values,
                });
            }
        }
        Ok(out)
    }

    /// The test counters per code, by control unit. A unit does not have to
    /// answer the question which codes have counters when all are asked at
    /// once; then the confirmed codes are tried.
    pub(super) fn uds_test_counters(&mut self) -> Vec<(String, Vec<InUseCounter>)> {
        let mut codes = self
            .uds_codes(&format!("191A{COUNTER_RECORD:02X}"))
            .ok()
            .flatten()
            .unwrap_or_default();
        if codes.is_empty() {
            codes = self.uds_codes(CONFIRMED).ok().flatten().unwrap_or_default();
        }
        let mut out: Vec<(String, Vec<InUseCounter>)> = Vec::new();
        for code in codes.iter().take(MAX_COUNTED_CODES) {
            let request = code.request(0x06, COUNTER_RECORD);
            let answer = self.elm.uds_request(&request, TIMEOUT_MS);
            let found = answer.messages.iter().enumerate().find_map(|(i, m)| {
                if source_at(&answer, i) != code.source {
                    return None;
                }
                counters(record_of(m, 0x06, code.bytes, COUNTER_RECORD)?)
            });
            let Some((completed, conditions)) = found else {
                continue;
            };
            let counter = in_use_counter(code.full_text(), completed, conditions);
            match out.iter_mut().find(|(source, _)| *source == code.source) {
                Some((_, list)) => list.push(counter),
                None => out.push((code.source.clone(), vec![counter])),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P0420: [u8; 3] = [0x04, 0x20, 0x00];

    #[test]
    fn codes_of_both_lists() {
        let confirmed = [
            0x42, 0x33, 0xFF, 0xE0, 0x04, 0x20, 0x01, 0x71, 0x00, 0x08, 0x40, 0x04, 0x20, 0x00,
            0x08,
        ];
        assert_eq!(codes(&confirmed), [[0x01, 0x71, 0x00], P0420]);
        // driftregion/iso14229 (MIT), test of 19 1A.
        let counted = [
            0x1A, 0x7F, 0x91, 0x12, 0x34, 0x56, 0x24, 0x23, 0x45, 0x05, 0x00, 0xAB, 0xCD, 0x01,
            0x2F,
        ];
        assert_eq!(
            codes(&counted),
            [[0x12, 0x34, 0x56], [0x23, 0x45, 0x05], [0xAB, 0xCD, 0x01]]
        );
        assert!(codes(&[]).is_empty());
        assert!(codes(&[0x42, 0x33]).is_empty());
        assert!(codes(&[0x04, 1, 2, 3, 4, 5, 6, 7, 8]).is_empty());
    }

    #[test]
    fn a_frame_counts_only_if_every_byte_adds_up() {
        let frame = [
            0x04, 0x04, 0x20, 0x00, 0x08, 0x00, 0x02, 0xF4, 0x0C, 0x0C, 0x80, 0xF4, 0x05, 0x7B,
        ];
        let record = record_of(&frame, 0x04, P0420, 0x00).unwrap();
        assert_eq!(
            frame_values(record).unwrap(),
            [(0x0C, &[0x0C, 0x80][..]), (0x05, &[0x7B][..])]
        );
        // Another record, another code.
        assert!(record_of(&frame, 0x04, P0420, 0xF0).is_none());
        assert!(record_of(&frame, 0x04, [0x01, 0x71, 0x00], 0x00).is_none());

        let two = |rest: &[u8]| {
            let mut data = vec![0x02, 0xF4, 0x0C, 0x0C, 0x80];
            data.extend(rest);
            frame_values(&data).map(|v| v.len())
        };
        assert_eq!(two(&[0xF4, 0x05, 0x7B, 0xAA, 0xAA]), Some(2));
        assert_eq!(two(&[0xF4, 0x02, 0x04, 0x20]), Some(1));
        assert_eq!(two(&[0xF4, 0x05]), None); // cut off
        assert_eq!(two(&[0xF4, 0x05, 0x7B, 0x12]), None); // left over
        assert_eq!(two(&[0xF1, 0x05, 0x7B]), None); // no PID
        assert_eq!(two(&[0xF4, 0xFE, 0x7B]), None); // unknown PID
        assert!(frame_values(&[]).is_none());
        assert!(frame_values(&[0x00]).is_none());
    }

    #[test]
    fn counters_are_two_numbers_and_nothing_else() {
        assert_eq!(counters(&[0x00, 0x15, 0x01, 0x20]), Some((21, 288)));
        assert_eq!(counters(&[0, 1, 0, 2, 0xAA]), Some((1, 2)));
        assert_eq!(counters(&[0, 1, 0]), None);
        assert_eq!(counters(&[0, 1, 0, 2, 7]), None);
    }
}
