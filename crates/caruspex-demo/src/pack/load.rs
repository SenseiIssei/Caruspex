//! Reading and validating vehicle pack JSON.
//!
//! A pack is untrusted input. The loader checks every object against the
//! schema, collects every problem with its path in the file, and never
//! recurses over pack data whose depth the file controls. A pack with
//! problems is refused unless the caller accepts the repaired pack, and a
//! pack with a problem that has no safe repair is refused either way.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::model::*;
use super::schedule::{
    DriveClassSpec, DrivingProfile, FillProfile, FuelScheduleConfig, NoiseKnobs, VehicleFuelProfile,
};
use crate::sim::Condition;

pub(super) const MAX_PACK_BYTES: usize = 1024 * 1024;

/// Largest reply payload that CAN ISO-TP can announce with its 12 bit length.
const MAX_CAN_PAYLOAD: usize = 4095;
/// Largest number of data bytes in one legacy (J1850, ISO 9141-2, KWP) message.
const MAX_LEGACY_PAYLOAD: usize = 7;
/// Longest period and phase of a J1939 broadcast: a day.
const MAX_J1939_MS: f64 = 86_400_000.0;
/// Bits of a 29 bit frame with eight data bytes, without stuff bits.
const J1939_FRAME_BITS: f64 = 131.0;

/// One problem found in a pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackProblem {
    /// Where in the file, for example "signals.fuel.then[1].clamp".
    pub path: String,
    /// What is wrong.
    pub message: String,
    /// How the pack is repaired when the user insists, or None when the
    /// problem has no safe repair.
    pub repair: Option<String>,
}

impl PackProblem {
    /// True when the pack can still run with the repair.
    pub fn repairable(&self) -> bool {
        self.repair.is_some()
    }
}

impl std::fmt::Display for PackProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path, self.message)?;
        match &self.repair {
            Some(repair) => write!(f, " (repair: {repair})"),
            None => write!(f, " (cannot be repaired)"),
        }
    }
}

/// A pack that could not be used, with every problem found in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackErrors {
    pub problems: Vec<PackProblem>,
    /// True when the user asked to use the repaired pack.
    pub insisted: bool,
}

impl PackErrors {
    /// True when every problem has a repair, so insisting can load the pack.
    pub fn repairable(&self) -> bool {
        self.problems.iter().all(PackProblem::repairable)
    }
}

impl std::fmt::Display for PackErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.problems.len() == 1 && !self.insisted {
            // Through PackProblem's Display, so the repair is listed too.
            let p = &self.problems[0];
            write!(f, "{p}")?;
        } else {
            write!(f, "the pack has {} problem(s):", self.problems.len())?;
            for p in &self.problems {
                write!(f, "\n  {p}")?;
            }
        }
        if self.insisted && !self.repairable() {
            write!(
                f,
                "\nthe pack cannot be repaired, so it is refused even though the problems were accepted"
            )?;
        } else if self.repairable() && !self.insisted {
            write!(
                f,
                "\nthe pack is not used; --accept-pack-problems runs it with the repairs listed above"
            )?;
        }
        Ok(())
    }
}

/// A loaded pack and the problems that were repaired to load it.
#[derive(Clone, Debug)]
pub struct LoadedPack {
    pub pack: VehiclePack,
    pub problems: Vec<PackProblem>,
    /// Warnings about `tmp_` signals. A warning does not stop the pack.
    pub warnings: Vec<PackProblem>,
}

#[derive(Default)]
struct Problems {
    list: Vec<PackProblem>,
}

impl Problems {
    fn repairable(&mut self, path: &str, message: impl Into<String>, repair: impl Into<String>) {
        self.list.push(PackProblem {
            path: path.to_string(),
            message: message.into(),
            repair: Some(repair.into()),
        });
    }

    fn fatal(&mut self, path: &str, message: impl Into<String>) {
        self.list.push(PackProblem {
            path: path.to_string(),
            message: message.into(),
            repair: None,
        });
    }

    /// Turns the newest problem into a repairable one, when a broken part
    /// can simply be dropped.
    fn soften_last(&mut self, repair: &str) {
        if let Some(last) = self.list.last_mut()
            && last.repair.is_none()
        {
            last.repair = Some(repair.to_string());
        }
    }
}

fn kind(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// Largest note, in bytes. The same limit as equation texts.
const MAX_NOTE_BYTES: usize = 1024;

fn check_note(value: &Value, path: &str, p: &mut Problems) {
    let Some(text) = value.as_str() else {
        p.repairable(
            path,
            format!("\"note\" must be a string, found {}", kind(value)),
            "ignore the field",
        );
        return;
    };
    if text.len() > MAX_NOTE_BYTES {
        p.repairable(
            path,
            format!(
                "\"note\" must not be longer than {MAX_NOTE_BYTES} bytes, found {}",
                text.len()
            ),
            "ignore the field",
        );
    }
}

fn reject_note_in_map(key: &str, path: &str, what: &str, p: &mut Problems) -> bool {
    if key != "note" {
        return false;
    }
    p.fatal(
        path,
        format!("\"note\" belongs inside a {what} definition, not directly in the {what}s map"),
    );
    true
}

/// Reports keys that the schema does not know. They are ignored.
fn known_keys(map: &Map<String, Value>, allowed: &[&str], path: &str, p: &mut Problems) {
    for (key, value) in map {
        // A "note" is a comment for people who read the pack. It is not
        // stored and changes nothing.
        if key == "note" {
            check_note(value, &format!("{path}.note"), p);
            continue;
        }
        if !allowed.contains(&key.as_str()) {
            p.repairable(
                &format!("{path}.{key}"),
                format!("unknown field \"{key}\""),
                "ignore the field",
            );
        }
    }
}

/// An object, or None after reporting the wrong type.
fn object<'a>(v: &'a Value, path: &str, p: &mut Problems) -> Option<&'a Map<String, Value>> {
    match v.as_object() {
        Some(map) => Some(map),
        None => {
            p.fatal(path, format!("expected an object, found {}", kind(v)));
            None
        }
    }
}

/// A required string field.
fn req_string(map: &Map<String, Value>, key: &str, path: &str, p: &mut Problems) -> Option<String> {
    match map.get(key) {
        Some(Value::String(s)) => Some(s.clone()),
        Some(v) => {
            p.fatal(
                &format!("{path}.{key}"),
                format!("\"{key}\" must be a string, found {}", kind(v)),
            );
            None
        }
        None => {
            p.fatal(path, format!("missing \"{key}\""));
            None
        }
    }
}

/// A finite number, or None after reporting the problem.
fn number(v: &Value, path: &str, p: &mut Problems) -> Option<f64> {
    match v.as_f64() {
        Some(n) if n.is_finite() => Some(n),
        Some(_) => {
            p.fatal(path, "number must be finite");
            None
        }
        None => {
            p.fatal(path, format!("expected a number, found {}", kind(v)));
            None
        }
    }
}

/// An optional number. null and wrong types are problems; the field is then
/// treated as absent.
fn opt_number(map: &Map<String, Value>, key: &str, path: &str, p: &mut Problems) -> Option<f64> {
    match map.get(key) {
        None => None,
        Some(Value::Null) => {
            p.repairable(
                &format!("{path}.{key}"),
                format!("\"{key}\" is null"),
                "treat the field as absent",
            );
            None
        }
        Some(v) => {
            let n = number(v, &format!("{path}.{key}"), p);
            if n.is_none() {
                p.soften_last("treat the field as absent");
            }
            n
        }
    }
}

/// An optional boolean. A wrong type is a problem and gives the default.
fn opt_bool(
    map: &Map<String, Value>,
    key: &str,
    default: bool,
    path: &str,
    p: &mut Problems,
) -> bool {
    match map.get(key) {
        None => default,
        Some(Value::Bool(b)) => *b,
        Some(v) => {
            p.repairable(
                &format!("{path}.{key}"),
                format!("\"{key}\" must be true or false, found {}", kind(v)),
                format!("use {default}"),
            );
            default
        }
    }
}

fn hex_bytes(text: &str, path: &str, p: &mut Problems) -> Option<Vec<u8>> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let bad = compact.is_empty()
        || !compact.len().is_multiple_of(2)
        || !compact.chars().all(|c| c.is_ascii_hexdigit());
    if bad {
        p.fatal(path, format!("\"{text}\" is not a hex byte string"));
        return None;
    }
    let mut out = Vec::with_capacity(compact.len() / 2);
    let bytes = compact.as_bytes();
    for pair in bytes.chunks(2) {
        let hi = (pair[0] as char).to_digit(16).unwrap_or(0);
        let lo = (pair[1] as char).to_digit(16).unwrap_or(0);
        out.push((hi * 16 + lo) as u8);
    }
    Some(out)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Family {
    Legacy,
    Can11,
    Can29,
}

fn family(protocol: Protocol) -> Family {
    if protocol.is_can11() {
        Family::Can11
    } else if protocol.is_can29() {
        Family::Can29
    } else {
        Family::Legacy
    }
}

fn header_len_ok(protocol: Protocol, digits: usize) -> bool {
    if protocol.is_can11() {
        digits == 3
    } else if protocol.is_can29() {
        digits == 8
    } else {
        digits == 6
    }
}

fn parse_header(
    text: &str,
    protocols: &[Protocol],
    path: &str,
    p: &mut Problems,
) -> Option<Vec<u8>> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() || !compact.chars().all(|c| c.is_ascii_hexdigit()) {
        p.fatal(path, format!("header \"{text}\" is not hex"));
        return None;
    }
    if !protocols.iter().any(|pr| header_len_ok(*pr, compact.len())) {
        p.fatal(
            path,
            format!("header \"{text}\" has the wrong length for the protocol"),
        );
        return None;
    }
    let padded = if compact.len() % 2 == 1 {
        format!("0{compact}")
    } else {
        compact
    };
    hex_bytes(&padded, path, p)
}

fn parse_protocol_value(v: &Value, path: &str, p: &mut Problems) -> Option<Protocol> {
    let text = match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => {
            p.fatal(
                path,
                format!("protocol must be a string, found {}", kind(v)),
            );
            return None;
        }
    };
    if text.eq_ignore_ascii_case("A") || text.eq_ignore_ascii_case("j1939") {
        return Some(Protocol::J1939);
    }
    match text.parse::<i32>().ok().and_then(Protocol::from_number) {
        Some(protocol) => Some(protocol),
        None => {
            p.fatal(path, format!("unknown protocol \"{text}\""));
            None
        }
    }
}

/// A seed written as an unsigned 64-bit number.
fn parse_seed(v: &Value, path: &str, p: &mut Problems) -> Option<SeedChoice> {
    if matches!(v, Value::String(s) if s == "random") {
        return Some(SeedChoice::Random);
    }
    if let Some(u) = v.as_u64()
        && v.is_number()
    {
        return Some(SeedChoice::Fixed(u));
    }
    p.repairable(
        path,
        format!(
            "seed must be an unsigned 64-bit integer or \"random\", found {}",
            match v {
                Value::Number(n) => n.to_string(),
                other => kind(other).to_string(),
            }
        ),
        "use the default seed",
    );
    None
}

fn parse_collision(v: &Value, path: &str, p: &mut Problems) -> Option<Collision> {
    match v.as_str() {
        Some("data_error") => Some(Collision::DataError),
        Some("garbled") => Some(Collision::Garbled),
        Some("duplicate") => Some(Collision::Duplicate),
        _ => {
            p.repairable(
                path,
                "collision must be \"data_error\", \"garbled\" or \"duplicate\"",
                "ignore collision",
            );
            None
        }
    }
}

/// An optional seed field of a noise or slosh object.
fn opt_seed(map: &Map<String, Value>, path: &str, p: &mut Problems) -> Option<u64> {
    let v = map.get("seed")?;
    if v.is_null() {
        p.repairable(
            &format!("{path}.seed"),
            "\"seed\" is null",
            "treat the field as absent",
        );
        return None;
    }
    match parse_seed(v, &format!("{path}.seed"), p) {
        Some(SeedChoice::Fixed(n)) => Some(n),
        Some(SeedChoice::Random) => {
            p.repairable(
                &format!("{path}.seed"),
                "signal seed must be an unsigned 64-bit integer, not \"random\"",
                "use the default seed",
            );
            None
        }
        None => None,
    }
}

fn parse_encode(text: &str, path: &str, p: &mut Problems) -> Encode {
    match text {
        "u8" => Encode::U8,
        "u16" => Encode::U16,
        "u16*4" => Encode::U16Times4,
        "percent" => Encode::Percent,
        "i16" => Encode::I16,
        "u32" => Encode::U32,
        "ascii" => Encode::Ascii,
        _ => {
            p.repairable(
                path,
                format!("unknown encoding \"{text}\""),
                "use the encoding u16",
            );
            Encode::U16
        }
    }
}

fn encode_len(encode: Encode) -> Option<usize> {
    match encode {
        Encode::U8 | Encode::Percent => Some(1),
        Encode::U16 | Encode::U16Times4 | Encode::I16 => Some(2),
        Encode::U32 => Some(4),
        Encode::Ascii => None,
    }
}

/// The protocol family decides how long a reply may be.
#[derive(Clone, Copy)]
struct Limits {
    legacy: bool,
}

const REPLY_FORMS: &[&str] = &[
    "bytes", "negative", "signal", "fields", "prefix", "encode", "lines", "sequence", "repeat",
];

const FIELD_KEYS: &[&str] = &[
    "signal", "const", "bytes", "bits", "text", "pad", "scale", "offset", "signed", "endian",
    "round",
];

fn parse_fields(v: &Value, path: &str, p: &mut Problems) -> Option<Vec<Field>> {
    let Some(arr) = v.as_array() else {
        p.fatal(path, format!("fields must be an array, found {}", kind(v)));
        return None;
    };
    if arr.is_empty() {
        p.fatal(path, "fields must not be empty");
        return None;
    }
    let mut out = Vec::with_capacity(arr.len());
    let mut bit_pos: usize = 0;
    for (i, item) in arr.iter().enumerate() {
        let fpath = format!("{path}[{i}]");
        let map = object(item, &fpath, p)?;
        known_keys(map, FIELD_KEYS, &fpath, p);
        let has_signal = map.contains_key("signal");
        let has_const = map.contains_key("const");
        let has_text = map.contains_key("text");
        let has_hex_bytes = matches!(map.get("bytes"), Some(Value::String(_)));
        let source_count = usize::from(has_signal)
            + usize::from(has_const)
            + usize::from(has_text)
            + usize::from(has_hex_bytes);
        if source_count != 1 {
            p.fatal(
                &fpath,
                "field must specify exactly one of signal, const, text, or hex bytes",
            );
            return None;
        }
        if has_hex_bytes {
            if !bit_pos.is_multiple_of(8) {
                p.fatal(
                    &fpath,
                    format!("literal bytes field must start on a byte boundary (at bit {bit_pos})"),
                );
                return None;
            }
            let s = map.get("bytes").and_then(Value::as_str).unwrap_or("");
            let bytes = hex_bytes(s, &format!("{fpath}.bytes"), p)?;
            bit_pos += bytes.len() * 8;
            out.push(Field {
                source: FieldSource::Bytes(bytes),
                bits: 0,
                scale: 1.0,
                offset: 0.0,
                signed: false,
                endian: Endian::Big,
                round: Round::Nearest,
            });
            continue;
        }
        if has_text {
            if !bit_pos.is_multiple_of(8) {
                p.fatal(
                    &fpath,
                    format!("text field must start on a byte boundary (at bit {bit_pos})"),
                );
                return None;
            }
            let text = req_string(map, "text", &fpath, p)?;
            let pad = match map.get("pad") {
                None => 0u8,
                Some(Value::Number(n)) => match n.as_u64() {
                    Some(b) if b <= 255 => b as u8,
                    _ => {
                        p.fatal(
                            &format!("{fpath}.pad"),
                            "pad must be an integer 0..=255 or a 1-byte string",
                        );
                        return None;
                    }
                },
                Some(Value::String(s)) if s.len() == 1 => s.as_bytes()[0],
                Some(_) => {
                    p.fatal(
                        &format!("{fpath}.pad"),
                        "pad must be an integer 0..=255 or a 1-byte string",
                    );
                    return None;
                }
            };
            let bits = match map.get("bytes") {
                None => 0u16,
                Some(Value::Number(n)) => match n.as_u64() {
                    Some(b) if (1..=255).contains(&b) => (b as u16) * 8,
                    _ => {
                        p.fatal(
                            &format!("{fpath}.bytes"),
                            "text bytes width must be an integer 1..=255",
                        );
                        return None;
                    }
                },
                Some(other) => {
                    p.fatal(
                        &format!("{fpath}.bytes"),
                        format!("bytes must be an integer, found {}", kind(other)),
                    );
                    return None;
                }
            };
            let width_bits = if bits > 0 {
                usize::from(bits)
            } else {
                text.len() * 8
            };
            bit_pos += width_bits;
            out.push(Field {
                source: FieldSource::Text { text, pad },
                bits,
                scale: 1.0,
                offset: 0.0,
                signed: false,
                endian: Endian::Big,
                round: Round::Nearest,
            });
            continue;
        }
        // Numeric field: signal or const
        let source = if has_signal {
            FieldSource::Signal(req_string(map, "signal", &fpath, p)?)
        } else {
            let v = map.get("const")?;
            let n = number(v, &format!("{fpath}.const"), p)?;
            FieldSource::Const(n)
        };
        let has_bytes_width = map.contains_key("bytes");
        let has_bits_width = map.contains_key("bits");
        if has_bytes_width == has_bits_width {
            p.fatal(&fpath, "numeric field must specify either bytes or bits");
            return None;
        }
        let bits: u16 = if has_bytes_width {
            match map.get("bytes").and_then(Value::as_u64) {
                Some(b) if (1..=4).contains(&b) => (b as u16) * 8,
                _ => {
                    p.fatal(
                        &format!("{fpath}.bytes"),
                        "bytes must be an integer from 1 to 4",
                    );
                    return None;
                }
            }
        } else {
            match map.get("bits").and_then(Value::as_u64) {
                Some(b) if (1..=32).contains(&b) => b as u16,
                _ => {
                    p.fatal(
                        &format!("{fpath}.bits"),
                        "bits must be an integer from 1 to 32",
                    );
                    return None;
                }
            }
        };
        let signed = opt_bool(map, "signed", false, &fpath, p);
        if signed && bits < 2 {
            p.fatal(
                &format!("{fpath}.signed"),
                "signed field requires at least 2 bits",
            );
            return None;
        }
        let endian = match map.get("endian") {
            None => Endian::Big,
            Some(Value::String(s)) if s == "big" => Endian::Big,
            Some(Value::String(s)) if s == "little" => Endian::Little,
            Some(other) => {
                p.fatal(
                    &format!("{fpath}.endian"),
                    format!("endian must be \"big\" or \"little\", found {other}"),
                );
                return None;
            }
        };
        if endian == Endian::Little && (!bits.is_multiple_of(8) || !bit_pos.is_multiple_of(8)) {
            p.fatal(
                &format!("{fpath}.endian"),
                "little-endian field must be byte-aligned and a multiple of 8 bits",
            );
            return None;
        }
        let scale = match map.get("scale") {
            None => 1.0,
            Some(v) => {
                let s = number(v, &format!("{fpath}.scale"), p)?;
                if !s.is_finite() || s == 0.0 {
                    p.fatal(
                        &format!("{fpath}.scale"),
                        "scale must be a finite non-zero number",
                    );
                    return None;
                }
                s
            }
        };
        let offset = opt_number(map, "offset", &fpath, p).unwrap_or(0.0);
        let round = match map.get("round") {
            None => Round::Nearest,
            Some(Value::String(s)) => match s.as_str() {
                "nearest" => Round::Nearest,
                "floor" => Round::Floor,
                "ceil" => Round::Ceil,
                "trunc" => Round::Trunc,
                _ => {
                    p.fatal(
                        &format!("{fpath}.round"),
                        format!("unknown round mode \"{s}\""),
                    );
                    return None;
                }
            },
            Some(other) => {
                p.fatal(
                    &format!("{fpath}.round"),
                    format!("round must be a string, found {}", kind(other)),
                );
                return None;
            }
        };
        bit_pos += usize::from(bits);
        out.push(Field {
            source,
            bits,
            scale,
            offset,
            signed,
            endian,
            round,
        });
    }
    if !bit_pos.is_multiple_of(8) {
        p.fatal(
            path,
            format!("total bit length of fields ({bit_pos}) must be a multiple of 8"),
        );
        return None;
    }
    Some(out)
}

/// Parses a reply. request is the request it answers, when known.
fn parse_reply(
    v: &Value,
    request: Option<&[u8]>,
    limits: Limits,
    path: &str,
    p: &mut Problems,
) -> Option<Reply> {
    if let Some(s) = v.as_str() {
        return match s {
            "no_data" => Some(Reply::NoData),
            "none" => Some(Reply::None),
            _ => {
                p.fatal(path, format!("unknown reply \"{s}\""));
                None
            }
        };
    }
    let map = object(v, path, p)?;
    known_keys(map, REPLY_FORMS, path, p);
    let forms: Vec<&str> = ["bytes", "negative", "signal", "fields", "lines", "sequence"]
        .into_iter()
        .filter(|k| map.contains_key(*k))
        .collect();
    if forms.len() > 1 {
        p.repairable(
            path,
            format!("reply names more than one form: {}", forms.join(", ")),
            format!("use \"{}\"", forms[0]),
        );
    }
    let form = forms.first().copied().or_else(|| {
        if map.contains_key("prefix") || map.contains_key("encode") {
            Some("signal")
        } else {
            None
        }
    });
    let reply = match form {
        Some("lines") => {
            let lpath = format!("{path}.lines");
            let lines_value = map.get("lines")?;
            let Some(arr) = lines_value.as_array() else {
                p.fatal(
                    &lpath,
                    format!("lines must be an array, found {}", kind(lines_value)),
                );
                return None;
            };
            if arr.is_empty() {
                p.repairable(&lpath, "lines is empty", "answer NO DATA");
            }
            let mut out = Vec::new();
            for (i, line) in arr.iter().enumerate() {
                let at = format!("{lpath}[{i}]");
                let Some(text) = line.as_str() else {
                    p.fatal(&at, format!("lines must be strings, found {}", kind(line)));
                    return None;
                };
                check_raw_line(text, limits, &at, p);
                out.push(text.to_string());
            }
            Reply::Lines(out)
        }
        Some("sequence") => {
            let spath = format!("{path}.sequence");
            let seq = map.get("sequence")?;
            let Some(arr) = seq.as_array() else {
                p.fatal(
                    &spath,
                    format!("sequence must be an array, found {}", kind(seq)),
                );
                return None;
            };
            if arr.is_empty() {
                p.repairable(&spath, "sequence is empty", "answer NO DATA");
            }
            let mut replies = Vec::new();
            for (i, item) in arr.iter().enumerate() {
                let before = p.list.len();
                match parse_reply(item, request, limits, &format!("{spath}[{i}]"), p) {
                    Some(reply) => replies.push(reply),
                    None => {
                        for problem in p.list.iter_mut().skip(before) {
                            if problem.repair.is_none() {
                                problem.repair =
                                    Some("drop this reply of the sequence".to_string());
                            }
                        }
                    }
                }
            }
            let repeat = opt_bool(map, "repeat", true, path, p);
            Reply::Sequence { replies, repeat }
        }
        Some("bytes") | Some("negative") => {
            let key = form.unwrap_or("bytes");
            let b = map.get(key)?;
            let Some(s) = b.as_str() else {
                p.fatal(
                    &format!("{path}.{key}"),
                    format!("{key} must be a string, found {}", kind(b)),
                );
                return None;
            };
            let bytes = hex_bytes(s, &format!("{path}.{key}"), p)?;
            if key == "bytes" {
                Reply::Bytes(bytes)
            } else {
                Reply::Negative(bytes)
            }
        }
        Some("fields") => {
            let fields = parse_fields(map.get("fields")?, &format!("{path}.fields"), p)?;
            let prefix = match map.get("prefix") {
                None => Vec::new(),
                Some(Value::String(s)) => hex_bytes(s, &format!("{path}.prefix"), p)?,
                Some(v) => {
                    p.repairable(
                        &format!("{path}.prefix"),
                        format!("prefix must be a string, found {}", kind(v)),
                        "use no prefix",
                    );
                    Vec::new()
                }
            };
            Reply::Fields { prefix, fields }
        }
        Some(_) => {
            let signal = req_string(map, "signal", path, p)?;
            let prefix = match map.get("prefix") {
                None => Vec::new(),
                Some(Value::String(s)) => hex_bytes(s, &format!("{path}.prefix"), p)?,
                Some(v) => {
                    p.repairable(
                        &format!("{path}.prefix"),
                        format!("prefix must be a string, found {}", kind(v)),
                        "use no prefix",
                    );
                    Vec::new()
                }
            };
            let encode = match map.get("encode") {
                None => Encode::U16,
                Some(Value::String(s)) => parse_encode(s, &format!("{path}.encode"), p),
                Some(v) => {
                    p.repairable(
                        &format!("{path}.encode"),
                        format!("encode must be a string, found {}", kind(v)),
                        "use the encoding u16",
                    );
                    Encode::U16
                }
            };
            Reply::Signal {
                prefix,
                signal,
                encode,
            }
        }
        None => {
            p.fatal(path, "reply has no known form");
            return None;
        }
    };
    check_reply_length(&reply, request, limits, path, p);
    Some(reply)
}

/// A raw line is printed as written. On legacy protocols one line is one
/// message, which carries at most 7 data bytes.
fn check_raw_line(text: &str, limits: Limits, path: &str, p: &mut Problems) {
    if !limits.legacy {
        return;
    }
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() || !compact.chars().all(|c| c.is_ascii_hexdigit()) {
        return;
    }
    let bytes = compact.len().div_ceil(2);
    if bytes > MAX_LEGACY_PAYLOAD {
        p.repairable(
            path,
            format!(
                "line has {bytes} bytes, more than the {MAX_LEGACY_PAYLOAD} data bytes a legacy message carries"
            ),
            "send the line as written",
        );
    }
}

/// True when a reply, or a reply inside its sequences, is raw lines.
fn contains_lines(reply: &Reply) -> bool {
    match reply {
        Reply::Lines(_) => true,
        Reply::Sequence { replies, .. } => replies.iter().any(contains_lines),
        _ => false,
    }
}

/// Data bytes a reply puts on the bus, without the mode 01 prefix.
fn reply_len(reply: &Reply) -> Option<(usize, Option<u8>)> {
    match reply {
        Reply::Bytes(b) | Reply::Negative(b) => Some((b.len(), b.first().copied())),
        Reply::Signal { prefix, encode, .. } => {
            encode_len(*encode).map(|n| (prefix.len() + n, prefix.first().copied()))
        }
        Reply::Fields { prefix, fields } => {
            let total_bits: usize = fields.iter().map(Field::bit_len).sum();
            Some((prefix.len() + total_bits / 8, prefix.first().copied()))
        }
        Reply::NoData | Reply::None | Reply::Lines(_) | Reply::Sequence { .. } => None,
    }
}

/// Checks the length of a reply payload. On legacy protocols a reply of
/// mode 09 or of the code modes 03, 07 and 0A may be longer, because those
/// are sent as several messages.
fn check_reply_length(
    reply: &Reply,
    request: Option<&[u8]>,
    limits: Limits,
    path: &str,
    p: &mut Problems,
) {
    let Some((len, first)) = reply_len(reply) else {
        return;
    };
    let mode01 = request.is_some_and(|r| r.first() == Some(&0x01));
    let on_bus = if mode01 { len + 2 } else { len };
    if limits.legacy {
        if on_bus <= MAX_LEGACY_PAYLOAD {
            return;
        }
        let mode09 = request.is_some_and(|r| r.first() == Some(&0x09)) || first == Some(0x49);
        let codes = request.is_some_and(|r| matches!(r.first(), Some(0x03 | 0x07 | 0x0A)))
            || matches!(first, Some(0x43 | 0x47 | 0x4A));
        if mode09 || codes {
            return;
        }
        p.repairable(
            path,
            format!(
                "reply has {on_bus} data bytes, more than the {MAX_LEGACY_PAYLOAD} a legacy message carries, and this service has no multi-message form"
            ),
            "send the reply as written",
        );
    } else if len > MAX_CAN_PAYLOAD {
        p.repairable(
            path,
            format!(
                "reply has {len} bytes, more than the {MAX_CAN_PAYLOAD} CAN ISO-TP can announce"
            ),
            "send the reply as written",
        );
    }
}

fn parse_points(v: &Value, path: &str, p: &mut Problems) -> Option<Vec<(f64, f64)>> {
    let Some(arr) = v.as_array() else {
        p.fatal(path, format!("points must be an array, found {}", kind(v)));
        return None;
    };
    if arr.len() < 2 {
        p.fatal(path, "a curve needs at least two points");
        return None;
    }
    let mut points = Vec::new();
    let mut bad = false;
    for (i, point) in arr.iter().enumerate() {
        let at = format!("{path}[{i}]");
        let Some(pair) = point.as_array() else {
            p.fatal(&at, "point must be [x, y]");
            bad = true;
            continue;
        };
        if pair.len() != 2 {
            p.fatal(&at, "point must be [x, y]");
            bad = true;
            continue;
        }
        match (number(&pair[0], &at, p), number(&pair[1], &at, p)) {
            (Some(x), Some(y)) => points.push((x, y)),
            _ => bad = true,
        }
    }
    if bad {
        return None;
    }
    if points.windows(2).any(|w| w[1].0 <= w[0].0) {
        let mut xs: Vec<f64> = points.iter().map(|q| q.0).collect();
        xs.sort_by(f64::total_cmp);
        if xs.windows(2).any(|w| w[0] == w[1]) {
            p.fatal(
                path,
                "curve points are not in increasing order of x, and two points share an x value",
            );
        } else {
            p.repairable(
                path,
                "curve points are not in increasing order of x",
                "sort the points by x",
            );
            points.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }
    Some(points)
}

/// "step" or "linear"; anything else is a problem and means linear.
fn parse_interp(map: &Map<String, Value>, path: &str, p: &mut Problems) -> bool {
    match map.get("interp") {
        None => false,
        Some(Value::String(s)) if s == "linear" => false,
        Some(Value::String(s)) if s == "step" => true,
        Some(Value::String(s)) => {
            p.repairable(
                &format!("{path}.interp"),
                format!("unknown interpolation \"{s}\", expected \"linear\" or \"step\""),
                "use linear",
            );
            false
        }
        Some(v) => {
            p.repairable(
                &format!("{path}.interp"),
                format!("interp must be a string, found {}", kind(v)),
                "use linear",
            );
            false
        }
    }
}

fn parse_clamp(v: &Value, path: &str, p: &mut Problems) -> Option<(f64, f64)> {
    let Some(arr) = v.as_array() else {
        p.repairable(
            path,
            format!("clamp must be [min, max], found {}", kind(v)),
            "drop the clamp",
        );
        return None;
    };
    if arr.len() != 2 {
        p.repairable(path, "clamp must be [min, max]", "drop the clamp");
        return None;
    }
    let lo = number(&arr[0], &format!("{path}[0]"), p);
    let hi = number(&arr[1], &format!("{path}[1]"), p);
    let (Some(lo), Some(hi)) = (lo, hi) else {
        p.soften_last("drop the clamp");
        return None;
    };
    if lo > hi {
        p.repairable(
            path,
            format!("clamp minimum {lo} is greater than maximum {hi}"),
            "drop the clamp",
        );
        return None;
    }
    Some((lo, hi))
}

fn parse_quantize(v: &Value, path: &str, p: &mut Problems) -> Option<f64> {
    let Some(step) = number(v, path, p) else {
        p.soften_last("drop the quantize");
        return None;
    };
    if step <= 0.0 {
        p.repairable(
            path,
            format!("quantize must be greater than 0, found {step}"),
            "drop the quantize",
        );
        return None;
    }
    Some(step)
}

/// Steps of a steps signal or modifier: [{"at_s": seconds, "value": value}].
fn parse_steps(v: &Value, path: &str, p: &mut Problems) -> Option<Vec<(f64, f64)>> {
    let Some(arr) = v.as_array() else {
        p.fatal(path, format!("steps must be an array, found {}", kind(v)));
        return None;
    };
    if arr.is_empty() {
        p.repairable(path, "steps is empty", "keep the value before the steps");
    }
    let mut steps = Vec::new();
    for (i, item) in arr.iter().enumerate() {
        let at = format!("{path}[{i}]");
        let Some(m) = object(item, &at, p) else {
            p.soften_last("drop this step");
            continue;
        };
        known_keys(m, &["at_s", "value"], &at, p);
        let time = match m.get("at_s") {
            Some(v) => number(v, &format!("{at}.at_s"), p),
            None => {
                p.fatal(&at, "step needs at_s");
                None
            }
        };
        let value = match m.get("value") {
            Some(v) => number(v, &format!("{at}.value"), p),
            None => {
                p.fatal(&at, "step needs value");
                None
            }
        };
        match (time, value) {
            (Some(time), Some(value)) => {
                if time < 0.0 {
                    p.repairable(
                        &format!("{at}.at_s"),
                        format!("at_s must not be negative, found {time}"),
                        "apply the step from the start",
                    );
                }
                steps.push((time, value));
            }
            _ => p.soften_last("drop this step"),
        }
    }
    if steps.windows(2).any(|w| w[1].0 < w[0].0) {
        p.repairable(
            path,
            "steps are not in increasing order of at_s",
            "sort the steps by at_s",
        );
        steps.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    Some(steps)
}

/// A required number field of a nested object.
fn req_number(map: &Map<String, Value>, key: &str, path: &str, p: &mut Problems) -> Option<f64> {
    match map.get(key) {
        Some(v) => number(v, &format!("{path}.{key}"), p),
        None => {
            p.fatal(path, format!("missing \"{key}\""));
            None
        }
    }
}

/// A noise object: {"input": signal, "amplitude": number, "seed": number}.
/// input is only read for a signal, not for a modifier.
fn parse_noise(
    v: &Value,
    with_input: bool,
    path: &str,
    p: &mut Problems,
) -> Option<(Option<String>, f64, Option<u64>)> {
    let map = object(v, path, p)?;
    let allowed: &[&str] = if with_input {
        &["input", "amplitude", "seed"]
    } else {
        &["amplitude", "seed"]
    };
    known_keys(map, allowed, path, p);
    let input = if with_input {
        opt_input(map, path, p)
    } else {
        None
    };
    let amplitude = req_number(map, "amplitude", path, p)?;
    if amplitude < 0.0 {
        p.repairable(
            &format!("{path}.amplitude"),
            format!("amplitude must not be negative, found {amplitude}"),
            "use its absolute value",
        );
    }
    Some((input, amplitude.abs(), opt_seed(map, path, p)))
}

/// A slosh object: {"input", "amplitude", "period_s", "seed", "damping"}.
type SloshParts = (Option<String>, f64, f64, Option<u64>, f64);

fn parse_slosh(v: &Value, with_input: bool, path: &str, p: &mut Problems) -> Option<SloshParts> {
    let map = object(v, path, p)?;
    let allowed: &[&str] = if with_input {
        &["input", "amplitude", "period_s", "seed", "damping"]
    } else {
        &["amplitude", "period_s", "seed", "damping"]
    };
    known_keys(map, allowed, path, p);
    let input = if with_input {
        opt_input(map, path, p)
    } else {
        None
    };
    let amplitude = req_number(map, "amplitude", path, p)?;
    if amplitude < 0.0 {
        p.repairable(
            &format!("{path}.amplitude"),
            format!("amplitude must not be negative, found {amplitude}"),
            "use its absolute value",
        );
    }
    let period = match opt_number(map, "period_s", path, p) {
        Some(period) if period <= 0.0 => {
            p.repairable(
                &format!("{path}.period_s"),
                format!("period_s must be greater than 0, found {period}"),
                "use 2.5",
            );
            2.5
        }
        Some(period) => period,
        None => 2.5,
    };
    let damping = opt_number(map, "damping", path, p).unwrap_or(0.0);
    Some((
        input,
        amplitude.abs(),
        period,
        opt_seed(map, path, p),
        damping,
    ))
}

/// The optional "input" of a noise or slosh signal: the name of a signal.
fn opt_input(map: &Map<String, Value>, path: &str, p: &mut Problems) -> Option<String> {
    match map.get("input") {
        None => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Null) => {
            p.repairable(
                &format!("{path}.input"),
                "\"input\" is null",
                "treat the field as absent",
            );
            None
        }
        Some(v) => {
            p.repairable(
                &format!("{path}.input"),
                format!("input must be a signal name, found {}", kind(v)),
                "treat the field as absent",
            );
            None
        }
    }
}

const MODIFIER_FORM_KEYS: &[&str] = &[
    "curve", "noise", "slosh", "steps", "clamp", "quantize", "modulo", "formula",
];
const MODIFIER_KEYS: &[&str] = &[
    "curve", "noise", "slosh", "steps", "clamp", "quantize", "modulo", "formula", "id", "helpers",
    "factor", "offset", "enabled", "seed",
];

fn clamp_stage(lo: f64, hi: f64) -> PackChainStage {
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    PackChainStage::from_formula("clamp", format!("CLAMP(INPUT():{lo:?}:{hi:?})"), None)
}

fn quantize_stage(step: f64) -> PackChainStage {
    PackChainStage::from_formula(
        "quantize",
        format!("ROUND(INPUT() / {step:?}) * {step:?}"),
        None,
    )
}

fn curve_stage(points: &[(f64, f64)], step: bool) -> PackChainStage {
    if points.len() == 1 {
        return PackChainStage::from_formula("curve", format!("{:?}", points[0].1), None);
    }
    let mut expr = if step {
        String::from("INTERP(INPUT():'step'")
    } else {
        String::from("INTERP(INPUT()")
    };
    for &(x, y) in points {
        expr.push_str(&format!(":{x:?}={y:?}"));
    }
    expr.push(')');
    PackChainStage::from_formula("curve", expr, None)
}

fn steps_stage(steps: &[(f64, f64)]) -> Option<(PackChainStage, Vec<f64>)> {
    if steps.is_empty() {
        return None;
    }
    // Collapse duplicate timestamps keeping the latest entry, matching old Modifier::Steps.
    let mut dedup: Vec<(f64, f64)> = Vec::with_capacity(steps.len());
    for &(at_s, val) in steps {
        if let Some(last) = dedup.last_mut()
            && (last.0 - at_s).abs() == 0.0
        {
            last.1 = val;
        } else {
            dedup.push((at_s, val));
        }
    }
    let times: Vec<f64> = dedup.iter().map(|(t, _)| *t).collect();
    let t0 = dedup[0].0;
    let expr = if dedup.len() == 1 {
        format!("if TIME() lt {t0:?} then INPUT() else {:?}", dedup[0].1)
    } else {
        let mut interp = String::from("INTERP(TIME():'step'");
        for &(t, v) in &dedup {
            interp.push_str(&format!(":{t:?}={v:?}"));
        }
        interp.push(')');
        format!("if TIME() lt {t0:?} then INPUT() else {interp}")
    };
    Some((PackChainStage::from_formula("steps", expr, None), times))
}

fn parse_stage_helpers(
    v: &Value,
    path: &str,
    p: &mut Problems,
) -> (
    Vec<caruspex_equation::LocalHelper>,
    Vec<(String, caruspex_equation::TorqueEquation)>,
) {
    let mut specs = Vec::new();
    let mut compiled = Vec::new();
    let Some(arr) = v.as_array() else {
        p.repairable(
            path,
            format!("helpers must be an array, found {}", kind(v)),
            "ignore helpers",
        );
        return (specs, compiled);
    };
    for (i, item) in arr.iter().enumerate() {
        let hpath = format!("{path}[{i}]");
        let Some(hm) = object(item, &hpath, p) else {
            continue;
        };
        known_keys(hm, &["name", "equation"], &hpath, p);
        let Some(name) = req_string(hm, "name", &hpath, p) else {
            continue;
        };
        let Some(eq_text) = req_string(hm, "equation", &hpath, p) else {
            continue;
        };
        let Some(eq) = parse_pack_formula_str(&eq_text, &format!("{hpath}.equation"), p) else {
            continue;
        };
        specs.push(caruspex_equation::LocalHelper {
            name: name.clone(),
            equation: eq_text,
            keep_state: false,
        });
        compiled.push((name, eq));
    }
    (specs, compiled)
}

fn parse_modifier(v: &Value, path: &str, p: &mut Problems) -> Option<(PackChainStage, Vec<f64>)> {
    let before = p.list.len();
    let result = parse_modifier_inner(v, path, p);
    if result.is_none() {
        // A modifier that cannot be read is dropped instead of refusing the pack.
        for problem in p.list.iter_mut().skip(before) {
            if problem.repair.is_none() {
                problem.repair = Some("drop the modifier".to_string());
            }
        }
    }
    result
}

fn parse_modifier_inner(
    v: &Value,
    path: &str,
    p: &mut Problems,
) -> Option<(PackChainStage, Vec<f64>)> {
    let map = object(v, path, p)?;
    known_keys(map, MODIFIER_KEYS, path, p);
    let forms: Vec<&str> = MODIFIER_FORM_KEYS
        .iter()
        .copied()
        .filter(|k| map.contains_key(*k))
        .collect();
    if forms.is_empty() {
        p.repairable(path, "unknown modifier", "drop the modifier");
        return None;
    }
    if forms.len() > 1 {
        p.repairable(
            path,
            format!("modifier names more than one form: {}", forms.join(", ")),
            format!("use \"{}\"", forms[0]),
        );
    }
    match forms[0] {
        "formula" => {
            let f = map.get("formula")?;
            let fpath = format!("{path}.formula");
            let Some(text) = f.as_str() else {
                p.fatal(
                    &fpath,
                    format!("formula must be a string, found {}", kind(f)),
                );
                return None;
            };
            let equation = parse_pack_formula_str(text, &fpath, p)?;
            let id = map
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let factor = match map.get("factor") {
                Some(fv) => number(fv, &format!("{path}.factor"), p).unwrap_or(1.0),
                None => 1.0,
            };
            let offset = match map.get("offset") {
                Some(ov) => number(ov, &format!("{path}.offset"), p).unwrap_or(0.0),
                None => 0.0,
            };
            let enabled = map
                .get("enabled")
                .and_then(|ev| ev.as_bool())
                .unwrap_or(true);
            let seed = map.get("seed").and_then(Value::as_u64);
            let (helper_specs, helpers) = match map.get("helpers") {
                Some(hv) => parse_stage_helpers(hv, &format!("{path}.helpers"), p),
                None => (Vec::new(), Vec::new()),
            };
            let spec = caruspex_equation::ChainStage {
                id,
                owner: "pack".to_string(),
                formula: text.to_string(),
                helpers: helper_specs,
                source_key: None,
                factor,
                offset,
                enabled,
                keep_state: false,
            };
            Some((
                PackChainStage {
                    spec,
                    equation,
                    helpers,
                    seed,
                },
                Vec::new(),
            ))
        }
        "curve" => {
            let cpath = format!("{path}.curve");
            let cm = object(map.get("curve")?, &cpath, p)?;
            known_keys(cm, &["points", "interp"], &cpath, p);
            let Some(points_value) = cm.get("points") else {
                p.fatal(&cpath, "curve needs points");
                return None;
            };
            let points = parse_points(points_value, &format!("{cpath}.points"), p)?;
            let step = parse_interp(cm, &cpath, p);
            Some((curve_stage(&points, step), Vec::new()))
        }
        "noise" => {
            let npath = format!("{path}.noise");
            parse_noise(map.get("noise")?, false, &npath, p).map(|(_, amplitude, seed)| {
                let formula = format!("INPUT() + (RANDOM() * 2 - 1) * {amplitude:?}");
                (
                    PackChainStage::from_formula("noise", formula, seed),
                    Vec::new(),
                )
            })
        }
        "slosh" => {
            let spath = format!("{path}.slosh");
            parse_slosh(map.get("slosh")?, false, &spath, p).map(
                |(_, amplitude, period_s, seed, damping)| {
                    let formula = if damping > 0.0 {
                        format!(
                            "INPUT() + {amplitude:?} * EXP(-{damping:?} * MAX(TIME():0)) * SIN(6.283185307179586 * TIME() / {period_s:?} + KEEP(RANDOM():'run') * 6.283185307179586)"
                        )
                    } else {
                        format!(
                            "INPUT() + {amplitude:?} * SIN(6.283185307179586 * TIME() / {period_s:?} + KEEP(RANDOM():'run') * 6.283185307179586)"
                        )
                    };
                    (PackChainStage::from_formula("slosh", formula, seed), Vec::new())
                },
            )
        }
        "steps" => {
            let spath = format!("{path}.steps");
            parse_steps(map.get("steps")?, &spath, p).and_then(|steps| steps_stage(&steps))
        }
        "clamp" => parse_clamp(map.get("clamp")?, &format!("{path}.clamp"), p)
            .map(|(lo, hi)| (clamp_stage(lo, hi), Vec::new())),
        "modulo" => {
            let m = number(map.get("modulo")?, &format!("{path}.modulo"), p)?;
            if m <= 0.0 || !m.is_finite() {
                p.repairable(
                    &format!("{path}.modulo"),
                    "modulo must be finite and greater than zero",
                    "drop the modifier",
                );
                None
            } else {
                Some((
                    PackChainStage::from_formula("modulo", format!("MOD(INPUT():{m:?})"), None),
                    Vec::new(),
                ))
            }
        }
        _ => parse_quantize(map.get("quantize")?, &format!("{path}.quantize"), p)
            .map(|step| (quantize_stage(step), Vec::new())),
    }
}

const SIGNAL_KEYS: &[&str] = &[
    "const", "builtin", "ramp", "curve", "noise", "slosh", "steps", "base", "sequence", "repeat",
    "hold", "diag", "if", "math", "j1939_dm", "formula", "then", "stages", "clamp", "quantize",
];
const SIGNAL_FORMS: &[&str] = &[
    "const", "builtin", "ramp", "curve", "noise", "slosh", "steps", "sequence", "hold", "diag",
    "if", "math", "j1939_dm", "formula",
];

fn parse_signal_or_name(v: &Value, path: &str, p: &mut Problems) -> Option<SignalOrName> {
    if let Some(s) = v.as_str() {
        return Some(SignalOrName::Name(s.to_string()));
    }
    parse_signal(v, path, p).map(SignalOrName::Signal)
}

fn parse_signal(v: &Value, path: &str, p: &mut Problems) -> Option<Signal> {
    if v.is_number() {
        return number(v, path, p).map(Signal::Const);
    }
    let map = object(v, path, p)?;
    known_keys(map, SIGNAL_KEYS, path, p);
    let forms: Vec<&str> = SIGNAL_FORMS
        .iter()
        .copied()
        .filter(|k| map.contains_key(*k))
        .collect();
    if forms.len() > 1 {
        p.repairable(
            path,
            format!("signal names more than one form: {}", forms.join(", ")),
            format!("use \"{}\"", forms[0]),
        );
    }
    if map.contains_key("repeat") && !map.contains_key("sequence") {
        p.repairable(
            &format!("{path}.repeat"),
            "\"repeat\" belongs inside \"ramp\" or next to \"sequence\"",
            "ignore the field",
        );
    }
    if map.contains_key("base") && !map.contains_key("steps") {
        p.repairable(
            &format!("{path}.base"),
            "\"base\" belongs next to \"steps\"",
            "ignore the field",
        );
    }
    let mut base = match forms.first().copied() {
        Some("const") => Signal::Const(number(map.get("const")?, &format!("{path}.const"), p)?),
        Some("builtin") => {
            let b = map.get("builtin")?;
            let Some(name) = b.as_str() else {
                p.fatal(
                    &format!("{path}.builtin"),
                    format!("builtin must be a string, found {}", kind(b)),
                );
                return None;
            };
            Signal::Builtin(name.to_string())
        }
        Some("diag") => {
            let dpath = format!("{path}.diag");
            let dm = object(map.get("diag")?, &dpath, p)?;
            known_keys(
                dm,
                &[
                    "unit",
                    "metric",
                    "before_clear_offset",
                    "before_clear",
                    "warmup_s",
                    "rate",
                    "divisor",
                    "max",
                ],
                &dpath,
                p,
            );
            let unit = req_string(dm, "unit", &dpath, p)?;
            let metric_str = req_string(dm, "metric", &dpath, p)?;
            let metric = match metric_str.as_str() {
                "time_since_clear" => DiagMetric::TimeSinceClear,
                "time_mil_on" => DiagMetric::TimeMilOn,
                "distance_since_clear" => DiagMetric::DistanceSinceClear,
                "distance_mil_on" => DiagMetric::DistanceMilOn,
                "fuel_since_clear" => DiagMetric::FuelSinceClear,
                "warmups_since_clear" => DiagMetric::WarmupsSinceClear,
                "cycle_run" => DiagMetric::CycleRun,
                "misfire_current" => DiagMetric::MisfireCurrent,
                "misfire_average" => DiagMetric::MisfireAverage,
                _ => {
                    p.fatal(
                        &format!("{dpath}.metric"),
                        format!("unknown diagnostic metric \"{metric_str}\""),
                    );
                    return None;
                }
            };
            let before_clear_offset = opt_number(dm, "before_clear_offset", &dpath, p)
                .or_else(|| opt_number(dm, "before_clear", &dpath, p))
                .unwrap_or(0.0);
            let warmup_s = opt_number(dm, "warmup_s", &dpath, p);
            let rate = opt_number(dm, "rate", &dpath, p).unwrap_or(1.0);
            let divisor = opt_number(dm, "divisor", &dpath, p).unwrap_or(1.0);
            if divisor == 0.0 || !divisor.is_finite() {
                p.fatal(
                    &format!("{dpath}.divisor"),
                    "divisor must be finite and non-zero",
                );
                return None;
            }
            let max = opt_number(dm, "max", &dpath, p);
            Signal::Diag {
                unit,
                metric,
                before_clear_offset,
                warmup_s,
                rate,
                divisor,
                max,
            }
        }
        Some("ramp") => {
            let rpath = format!("{path}.ramp");
            let rm = object(map.get("ramp")?, &rpath, p)?;
            known_keys(rm, &["from", "to", "seconds", "repeat"], &rpath, p);
            let mut field = |key: &str| -> Option<f64> {
                match rm.get(key) {
                    Some(v) => number(v, &format!("{rpath}.{key}"), p),
                    None => {
                        p.fatal(&rpath, format!("ramp needs {key}"));
                        None
                    }
                }
            };
            let from = field("from");
            let to = field("to");
            let seconds = field("seconds");
            let (Some(from), Some(to), Some(seconds)) = (from, to, seconds) else {
                return None;
            };
            if seconds <= 0.0 {
                p.repairable(
                    &format!("{rpath}.seconds"),
                    format!("ramp seconds must be greater than 0, found {seconds}"),
                    "use the end value of the ramp",
                );
            }
            let repeat = opt_bool(rm, "repeat", false, &rpath, p);
            Signal::Ramp {
                from,
                to,
                seconds,
                repeat,
            }
        }
        Some("noise") => {
            let npath = format!("{path}.noise");
            let (input, amplitude, seed) = parse_noise(map.get("noise")?, true, &npath, p)?;
            Signal::Noise {
                input,
                amplitude,
                seed,
            }
        }
        Some("slosh") => {
            let spath = format!("{path}.slosh");
            let (input, amplitude, period_s, seed, damping) =
                parse_slosh(map.get("slosh")?, true, &spath, p)?;
            Signal::Slosh {
                input,
                amplitude,
                period_s,
                seed,
                damping,
            }
        }
        Some("steps") => {
            let steps = parse_steps(map.get("steps")?, &format!("{path}.steps"), p)?;
            let base = match map.get("base") {
                None => None,
                Some(Value::String(name)) => Some(Box::new(SignalOrName::Name(name.clone()))),
                Some(n) if n.is_number() => Some(Box::new(SignalOrName::Signal(Signal::Const(
                    number(n, &format!("{path}.base"), p)?,
                )))),
                Some(other) => parse_signal(other, &format!("{path}.base"), p)
                    .map(|s| Box::new(SignalOrName::Signal(s))),
            };
            Signal::Steps { base, steps }
        }
        Some("sequence") => {
            let spath = format!("{path}.sequence");
            let seq = map.get("sequence")?;
            let Some(arr) = seq.as_array() else {
                p.fatal(
                    &spath,
                    format!("sequence must be an array, found {}", kind(seq)),
                );
                return None;
            };
            if arr.is_empty() {
                p.repairable(&spath, "sequence is empty", "use the constant 0");
            }
            let mut values = Vec::new();
            for (i, item) in arr.iter().enumerate() {
                match number(item, &format!("{spath}[{i}]"), p) {
                    Some(v) => values.push(v),
                    None => p.soften_last("drop this value"),
                }
            }
            Signal::Sequence {
                values,
                repeat: opt_bool(map, "repeat", true, path, p),
            }
        }
        Some("hold") => {
            let hpath = format!("{path}.hold");
            let hm = object(map.get("hold")?, &hpath, p)?;
            known_keys(hm, &["signal", "seconds"], &hpath, p);
            let signal = req_string(hm, "signal", &hpath, p)?;
            let seconds = req_number(hm, "seconds", &hpath, p)?;
            if seconds <= 0.0 {
                p.repairable(
                    &format!("{hpath}.seconds"),
                    format!("hold seconds must be greater than 0, found {seconds}"),
                    "use 1",
                );
            }
            Signal::Hold { signal, seconds }
        }
        Some("if") => {
            let ipath = format!("{path}.if");
            let im = object(map.get("if")?, &ipath, p)?;
            known_keys(
                im,
                &[
                    "signal", "eq", "ne", "lt", "lte", "gt", "gte", "then", "else",
                ],
                &ipath,
                p,
            );
            let signal = req_string(im, "signal", &ipath, p)?;
            let mut op_val: Option<(CmpOp, f64)> = None;
            for (k, op) in [
                ("eq", CmpOp::Eq),
                ("ne", CmpOp::Ne),
                ("lt", CmpOp::Lt),
                ("lte", CmpOp::Lte),
                ("gt", CmpOp::Gt),
                ("gte", CmpOp::Gte),
            ] {
                if let Some(v) = im.get(k) {
                    let num = number(v, &format!("{ipath}.{k}"), p)?;
                    op_val = Some((op, num));
                    break;
                }
            }
            let Some((op, value)) = op_val else {
                p.fatal(
                    &ipath,
                    "if signal needs a comparison (eq, ne, lt, lte, gt, gte)",
                );
                return None;
            };
            let Some(then_v) = im.get("then") else {
                p.fatal(&ipath, "if signal needs \"then\"");
                return None;
            };
            let Some(else_v) = im.get("else") else {
                p.fatal(&ipath, "if signal needs \"else\"");
                return None;
            };
            let then = Box::new(parse_signal_or_name(then_v, &format!("{ipath}.then"), p)?);
            let otherwise = Box::new(parse_signal_or_name(else_v, &format!("{ipath}.else"), p)?);
            Signal::If {
                signal,
                op,
                value,
                then,
                otherwise,
            }
        }
        Some("math") => {
            let mpath = format!("{path}.math");
            let mm = object(map.get("math")?, &mpath, p)?;
            known_keys(mm, &["op", "args"], &mpath, p);
            let op_s = req_string(mm, "op", &mpath, p)?;
            let op = match op_s.as_str() {
                "add" => MathOp::Add,
                "sub" => MathOp::Sub,
                "mul" => MathOp::Mul,
                "div" => MathOp::Div,
                "min" => MathOp::Min,
                "max" => MathOp::Max,
                _ => {
                    p.fatal(
                        &format!("{mpath}.op"),
                        format!("unknown math op \"{op_s}\""),
                    );
                    return None;
                }
            };
            let Some(arr) = mm.get("args").and_then(|v| v.as_array()) else {
                p.fatal(&format!("{mpath}.args"), "math needs an args array");
                return None;
            };
            if arr.is_empty() {
                p.fatal(&format!("{mpath}.args"), "math args must not be empty");
                return None;
            }
            let mut args = Vec::with_capacity(arr.len());
            for (i, item) in arr.iter().enumerate() {
                args.push(parse_signal_or_name(
                    item,
                    &format!("{mpath}.args[{i}]"),
                    p,
                )?);
            }
            Signal::Math { op, args }
        }
        Some("j1939_dm") => {
            let jpath = format!("{path}.j1939_dm");
            let jm = object(map.get("j1939_dm")?, &jpath, p)?;
            known_keys(jm, &["node", "metric"], &jpath, p);
            let node = req_string(jm, "node", &jpath, p)?;
            let ms = req_string(jm, "metric", &jpath, p)?;
            let metric = match ms.as_str() {
                "active" => J1939DmMetric::Active,
                "cleared" => J1939DmMetric::Cleared,
                _ => {
                    p.fatal(
                        &format!("{jpath}.metric"),
                        format!("unknown j1939_dm metric \"{ms}\""),
                    );
                    return None;
                }
            };
            Signal::J1939Dm { node, metric }
        }
        Some("curve") => {
            let cpath = format!("{path}.curve");
            let cm = object(map.get("curve")?, &cpath, p)?;
            known_keys(cm, &["input", "points", "interp"], &cpath, p);
            let input = req_string(cm, "input", &cpath, p)?;
            let Some(points_value) = cm.get("points") else {
                p.fatal(&cpath, "curve needs points");
                return None;
            };
            let points = parse_points(points_value, &format!("{cpath}.points"), p)?;
            let step = parse_interp(cm, &cpath, p);
            Signal::Curve {
                input,
                points,
                step,
            }
        }
        Some("formula") => {
            let f = map.get("formula")?;
            let fpath = format!("{path}.formula");
            let Some(text) = f.as_str() else {
                p.fatal(
                    &fpath,
                    format!("formula must be a string, found {}", kind(f)),
                );
                return None;
            };
            let eq = caruspex_equation::TorqueEquation::new_for_pack(text);
            if !eq.ok() {
                p.fatal(&fpath, format!("invalid formula: {}", eq.error()));
                return None;
            }
            if eq.has_disallowed_pack_refs() {
                p.fatal(
                    &fpath,
                    "pack formulas cannot read vehicle bytes, [pid], BARO() or car{...}",
                );
                return None;
            }
            Signal::Formula(eq)
        }
        _ => {
            if map.contains_key("then") || map.contains_key("clamp") || map.contains_key("quantize")
            {
                Signal::Const(0.0)
            } else {
                p.fatal(path, "unknown signal form");
                return None;
            }
        }
    };

    let mut stages = Vec::new();
    let mut step_times = Vec::new();
    for key in ["then", "stages"] {
        if let Some(t) = map.get(key) {
            match t.as_array() {
                Some(arr) => {
                    for (i, item) in arr.iter().enumerate() {
                        if let Some((st, times)) =
                            parse_modifier(item, &format!("{path}.{key}[{i}]"), p)
                        {
                            stages.push(st);
                            step_times.extend(times);
                        }
                    }
                }
                None => {
                    p.repairable(
                        &format!("{path}.{key}"),
                        format!("{key} must be an array, found {}", kind(t)),
                        format!("ignore {key}"),
                    );
                }
            }
        }
    }
    if let Some((lo, hi)) = map
        .get("clamp")
        .and_then(|c| parse_clamp(c, &format!("{path}.clamp"), p))
    {
        stages.push(clamp_stage(lo, hi));
    }
    if let Some(step) = map
        .get("quantize")
        .and_then(|q| parse_quantize(q, &format!("{path}.quantize"), p))
    {
        stages.push(quantize_stage(step));
    }
    if !stages.is_empty() {
        base = Signal::Chain {
            base: Box::new(base),
            stages,
            step_times,
        };
    }
    Some(base)
}

fn parse_dtc_code(v: &Value, path: &str, p: &mut Problems) -> Option<String> {
    let Some(s) = v.as_str() else {
        p.repairable(
            path,
            format!("DTC must be a string, found {}", kind(v)),
            "drop the code",
        );
        return None;
    };
    let b = s.as_bytes();
    let shape = b.len() == 5
        && matches!(b[0].to_ascii_uppercase(), b'P' | b'C' | b'B' | b'U')
        && s[1..].chars().all(|c| c.is_ascii_hexdigit());
    if !shape {
        p.repairable(path, format!("\"{s}\" is not a DTC"), "drop the code");
        return None;
    }
    if !matches!(b[1], b'0'..=b'3') {
        p.repairable(
            path,
            format!("\"{s}\" is not a DTC: the second character must be 0 to 3"),
            "drop the code",
        );
        return None;
    }
    Some(s.to_ascii_uppercase())
}

/// The `code` of a fault. Everything that sends codes relies on the shape
/// checked here.
fn req_dtc_code(map: &Map<String, Value>, path: &str, p: &mut Problems) -> Option<String> {
    let Some(v) = map.get("code") else {
        p.fatal(path, "missing \"code\"");
        return None;
    };
    parse_dtc_code(v, &format!("{path}.code"), p)
}

fn parse_dtcs(v: &Value, path: &str, p: &mut Problems) -> Dtcs {
    let mut dtcs = Dtcs::default();
    let Some(map) = object(v, path, p) else {
        p.soften_last("use no codes");
        return dtcs;
    };
    known_keys(map, &["stored", "pending", "permanent"], path, p);
    for (key, slot) in [
        ("stored", &mut dtcs.stored),
        ("pending", &mut dtcs.pending),
        ("permanent", &mut dtcs.permanent),
    ] {
        if let Some(list) = map.get(key) {
            let lpath = format!("{path}.{key}");
            let Some(arr) = list.as_array() else {
                p.repairable(
                    &lpath,
                    format!("expected an array, found {}", kind(list)),
                    "use no codes",
                );
                continue;
            };
            for (i, item) in arr.iter().enumerate() {
                if let Some(code) = parse_dtc_code(item, &format!("{lpath}[{i}]"), p) {
                    slot.push(code);
                }
            }
        }
    }
    dtcs
}

fn pid_byte(v: &Value, path: &str, p: &mut Problems) -> Option<u8> {
    let Some(s) = v.as_str() else {
        p.repairable(
            path,
            format!("PID must be a hex string, found {}", kind(v)),
            "ignore the PID",
        );
        return None;
    };
    match u8::from_str_radix(s, 16) {
        Ok(pid) if !s.is_empty() && s.len() <= 2 => Some(pid),
        _ => {
            p.repairable(path, format!("\"{s}\" is not a PID"), "ignore the PID");
            None
        }
    }
}

fn parse_unit(
    v: &Value,
    protocols: &[Protocol],
    limits: Limits,
    index: usize,
    p: &mut Problems,
) -> Option<Unit> {
    let path = format!("units[{index}]");
    let before = p.list.len();
    let unit = parse_unit_inner(v, protocols, limits, &path, p);
    if unit.is_none() {
        // A unit that cannot be read is dropped when the user insists.
        for problem in p.list.iter_mut().skip(before) {
            if problem.repair.is_none() {
                problem.repair = Some("drop the unit".to_string());
            }
        }
    }
    unit
}

fn parse_unit_inner(
    v: &Value,
    protocols: &[Protocol],
    limits: Limits,
    path: &str,
    p: &mut Problems,
) -> Option<Unit> {
    let map = object(v, path, p)?;
    known_keys(
        map,
        &[
            "name",
            "bus",
            "request_header",
            "response_header",
            "functional",
            "extended_address",
            "mode01",
            "mode09",
            "diagnostics",
            "uds",
            "service_hook",
            "requests",
            "dtcs",
            "collision",
        ],
        path,
        p,
    );
    let name = req_string(map, "name", path, p)?;
    let request_header = parse_header(
        &req_string(map, "request_header", path, p)?,
        protocols,
        &format!("{path}.request_header"),
        p,
    )?;
    let response_header = parse_header(
        &req_string(map, "response_header", path, p)?,
        protocols,
        &format!("{path}.response_header"),
        p,
    )?;
    let functional = opt_bool(map, "functional", false, path, p);
    let mut mode01 = Mode01::default();
    if let Some(m) = map.get("mode01") {
        let mpath = format!("{path}.mode01");
        if let Some(mm) = object(m, &mpath, p) {
            known_keys(mm, &["supported", "no_data", "values"], &mpath, p);
            for (key, slot) in [
                ("supported", &mut mode01.supported),
                ("no_data", &mut mode01.no_data),
            ] {
                if let Some(list) = mm.get(key) {
                    let lpath = format!("{mpath}.{key}");
                    match list.as_array() {
                        Some(arr) => {
                            for (i, item) in arr.iter().enumerate() {
                                if let Some(pid) = pid_byte(item, &format!("{lpath}[{i}]"), p)
                                    && !slot.contains(&pid)
                                {
                                    slot.push(pid);
                                }
                            }
                        }
                        None => p.repairable(
                            &lpath,
                            format!("expected an array, found {}", kind(list)),
                            "ignore the list",
                        ),
                    }
                }
            }
            if let Some(values) = mm.get("values") {
                let vpath = format!("{mpath}.values");
                if let Some(vm) = object(values, &vpath, p) {
                    for (key, reply) in vm {
                        let rpath = format!("{vpath}.{key}");
                        let pid = match u8::from_str_radix(key, 16) {
                            Ok(pid) if key.len() <= 2 => pid,
                            _ => {
                                p.repairable(
                                    &rpath,
                                    format!("\"{key}\" is not a PID"),
                                    "ignore the value",
                                );
                                continue;
                            }
                        };
                        let before = p.list.len();
                        match parse_reply(reply, Some(&[0x01, pid]), limits, &rpath, p) {
                            Some(reply) if contains_lines(&reply) => {
                                // A mode 01 value is part of a "41 <pid>"
                                // answer, which has no raw line form.
                                p.repairable(
                                    &rpath,
                                    "lines cannot be a mode 01 value",
                                    "ignore the value",
                                );
                            }
                            Some(reply) => {
                                mode01.values.insert(pid, reply);
                            }
                            None => {
                                for problem in p.list.iter_mut().skip(before) {
                                    if problem.repair.is_none() {
                                        problem.repair = Some("ignore the value".to_string());
                                    }
                                }
                            }
                        }
                    }
                } else {
                    p.soften_last("ignore the values");
                }
            }
        } else {
            p.soften_last("ignore mode01");
        }
    }
    let mut requests = Vec::new();
    if let Some(list) = map.get("requests") {
        let lpath = format!("{path}.requests");
        match list.as_array() {
            Some(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    let rw = format!("{lpath}[{i}]");
                    let before = p.list.len();
                    if let Some(rule) = parse_request(item, protocols, limits, &rw, p) {
                        if requests.iter().any(|r: &RequestRule| {
                            r.request == rule.request && r.header == rule.header
                        }) {
                            p.repairable(
                                &rw,
                                "the same request is listed twice for this unit and header",
                                "drop the later rule",
                            );
                            continue;
                        }
                        requests.push(rule);
                    } else {
                        for problem in p.list.iter_mut().skip(before) {
                            if problem.repair.is_none() {
                                problem.repair = Some("drop the request".to_string());
                            }
                        }
                    }
                }
            }
            None => p.repairable(
                &lpath,
                format!("expected an array, found {}", kind(list)),
                "ignore the requests",
            ),
        }
    }
    let dtcs = match map.get("dtcs") {
        Some(d) => parse_dtcs(d, &format!("{path}.dtcs"), p),
        None => Dtcs::default(),
    };

    let bus = map.get("bus").and_then(|v| v.as_str()).map(String::from);
    let extended_address = map
        .get("extended_address")
        .and_then(|e| parse_extended_address(e, &format!("{path}.extended_address"), p));
    let mode09 = map
        .get("mode09")
        .and_then(|m| parse_mode09(m, limits, &format!("{path}.mode09"), p));
    let diagnostics = map
        .get("diagnostics")
        .and_then(|d| parse_diagnostics(d, &format!("{path}.diagnostics"), p));
    let uds = map
        .get("uds")
        .and_then(|u| parse_uds(u, limits, &format!("{path}.uds"), p));

    // Every supported mode 01 PID must be answerable.
    let has_readiness = diagnostics
        .as_ref()
        .and_then(|d| d.readiness.as_ref())
        .is_some();
    for pid in mode01.supported.clone() {
        if pid.is_multiple_of(0x20) || pid == 0x01 || (pid == 0x41 && has_readiness) {
            continue;
        }
        if !mode01.values.contains_key(&pid) && !mode01.no_data.contains(&pid) {
            p.repairable(
                &format!("{path}.mode01.supported"),
                format!("PID {pid:02X} is supported but has no value and is not in no_data"),
                "answer NO DATA for this PID",
            );
            mode01.no_data.push(pid);
        }
    }

    let service_hook = opt_bool(map, "service_hook", false, path, p);
    let collision = map
        .get("collision")
        .and_then(|c| parse_collision(c, &format!("{path}.collision"), p));
    Some(Unit {
        name,
        bus,
        request_header,
        response_header,
        functional,
        extended_address,
        mode01,
        mode09,
        diagnostics,
        uds,
        service_hook,
        requests,
        dtcs,
        collision,
    })
}

fn parse_bus_protocol(text: &str) -> Option<Protocol> {
    match text.to_ascii_lowercase().as_str() {
        "1" | "j1850_pwm" => Some(Protocol::J1850Pwm),
        "2" | "j1850_vpw" => Some(Protocol::J1850Vpw),
        "3" | "iso9141" => Some(Protocol::Iso9141),
        "4" | "kwp_5baud" => Some(Protocol::Kwp5Baud),
        "5" | "kwp_fast" => Some(Protocol::KwpFast),
        "6" | "can11" | "can11_500" => Some(Protocol::Can11_500),
        "7" | "can29" | "can29_500" => Some(Protocol::Can29_500),
        "8" | "can11_250" => Some(Protocol::Can11_250),
        "9" | "can29_250" => Some(Protocol::Can29_250),
        _ => None,
    }
}

fn parse_buses(v: &Value, path: &str, p: &mut Problems) -> BTreeMap<String, BusDef> {
    let mut buses = BTreeMap::new();
    let Some(bm) = object(v, path, p) else {
        p.soften_last("ignore buses");
        return buses;
    };
    for (name, bv) in bm {
        let bpath = format!("{path}.{name}");
        let Some(m) = object(bv, &bpath, p) else {
            p.soften_last("ignore bus");
            continue;
        };
        known_keys(
            m,
            &["protocol", "stp", "response_ms", "frame_ms"],
            &bpath,
            p,
        );
        let protocol = match m.get("protocol").and_then(|x| x.as_str()) {
            Some(s) => match parse_bus_protocol(s) {
                Some(pr) => pr,
                None => {
                    p.repairable(
                        &format!("{bpath}.protocol"),
                        format!("unknown bus protocol \"{s}\""),
                        "use can11",
                    );
                    Protocol::Can11_500
                }
            },
            None => Protocol::Can11_500,
        };
        let stp = match m.get("stp") {
            Some(Value::Array(arr)) => arr
                .iter()
                .filter_map(|x| x.as_i64().map(|n| n as i32))
                .collect(),
            Some(Value::Number(n)) => n.as_i64().map(|x| vec![x as i32]).unwrap_or_default(),
            _ => match name.as_str() {
                "high" => vec![33, 34, 35, 36],
                "medium" => vec![53, 54],
                "single" | "single_wire" => vec![63, 64],
                _ => Vec::new(),
            },
        };
        let response_ms = opt_number(m, "response_ms", &bpath, p)
            .unwrap_or(8.0)
            .max(0.0);
        let frame_ms = opt_number(m, "frame_ms", &bpath, p).unwrap_or(1.0).max(0.0);
        buses.insert(
            name.clone(),
            BusDef {
                protocol,
                stp,
                response_ms,
                frame_ms,
            },
        );
    }
    buses
}

fn parse_extended_address(v: &Value, path: &str, p: &mut Problems) -> Option<ExtendedAddress> {
    let Some(em) = object(v, path, p) else {
        p.soften_last("ignore extended_address");
        return None;
    };
    known_keys(em, &["target", "tester", "pad"], path, p);
    let target = pid_byte(em.get("target")?, &format!("{path}.target"), p)?;
    let tester = pid_byte(em.get("tester")?, &format!("{path}.tester"), p)?;
    let pad = match em.get("pad") {
        None => 0xFF,
        Some(pv) => pid_byte(pv, &format!("{path}.pad"), p).unwrap_or(0xFF),
    };
    Some(ExtendedAddress {
        target,
        tester,
        pad,
    })
}

fn parse_uds(v: &Value, limits: Limits, path: &str, p: &mut Problems) -> Option<UnitUds> {
    let Some(um) = object(v, path, p) else {
        p.soften_last("ignore uds");
        return None;
    };
    known_keys(
        um,
        &[
            "sessions",
            "refuse_sessions",
            "s3_seconds",
            "p2_ms",
            "p2_star_10ms",
            "dids",
            "writes",
            "faults",
            "faults_from_diagnostics",
            "pending_first",
        ],
        path,
        p,
    );
    let mut sessions = Vec::new();
    if let Some(arr) = um.get("sessions").and_then(|x| x.as_array()) {
        for (i, item) in arr.iter().enumerate() {
            if let Some(b) = pid_byte(item, &format!("{path}.sessions[{i}]"), p)
                && !sessions.contains(&b)
            {
                sessions.push(b);
            }
        }
    }
    let mut refuse_sessions = Vec::new();
    if let Some(arr) = um.get("refuse_sessions").and_then(|x| x.as_array()) {
        for (i, item) in arr.iter().enumerate() {
            if let Some(b) = pid_byte(item, &format!("{path}.refuse_sessions[{i}]"), p)
                && !refuse_sessions.contains(&b)
            {
                refuse_sessions.push(b);
            }
        }
    }
    let s3_seconds = opt_number(um, "s3_seconds", path, p)
        .unwrap_or(5.0)
        .max(0.0);
    let p2_ms = um
        .get("p2_ms")
        .and_then(|x| x.as_u64())
        .map(|n| n.min(0xFFFF) as u16)
        .unwrap_or(50);
    let p2_star_10ms = um
        .get("p2_star_10ms")
        .and_then(|x| x.as_u64())
        .map(|n| n.min(0xFFFF) as u16)
        .unwrap_or(500);

    let mut dids = BTreeMap::new();
    if let Some(dv) = um.get("dids") {
        let dpath = format!("{path}.dids");
        if let Some(dm) = object(dv, &dpath, p) {
            for (key, item_v) in dm {
                let ipath = format!("{dpath}.{key}");
                let id = match u16::from_str_radix(key, 16) {
                    Ok(id) if key.len() == 4 => id,
                    _ => {
                        p.repairable(
                            &ipath,
                            format!("\"{key}\" is not a 4-hex-digit UDS DID"),
                            "ignore the DID",
                        );
                        continue;
                    }
                };
                let Some(im) = object(item_v, &ipath, p) else {
                    p.soften_last("ignore the DID");
                    continue;
                };
                let session = match im.get("session") {
                    None => None,
                    Some(sv) => pid_byte(sv, &format!("{ipath}.session"), p),
                };
                let reply = if im.contains_key("text") {
                    known_keys(im, &["session", "text"], &ipath, p);
                    let Some(text) = req_string(im, "text", &ipath, p) else {
                        p.soften_last("ignore the DID");
                        continue;
                    };
                    Reply::Bytes(text.into_bytes())
                } else {
                    let mut stripped = im.clone();
                    stripped.remove("session");
                    let before = p.list.len();
                    match parse_reply(
                        &Value::Object(stripped),
                        Some(&[0x22, (id >> 8) as u8, (id & 0xFF) as u8]),
                        limits,
                        &ipath,
                        p,
                    ) {
                        Some(r) if contains_lines(&r) => {
                            p.repairable(
                                &ipath,
                                "lines cannot be a UDS DID value",
                                "ignore the DID",
                            );
                            continue;
                        }
                        Some(r) => r,
                        None => {
                            for problem in p.list.iter_mut().skip(before) {
                                if problem.repair.is_none() {
                                    problem.repair = Some("ignore the DID".to_string());
                                }
                            }
                            continue;
                        }
                    }
                };
                dids.insert(id, UdsDid { session, reply });
            }
        } else {
            p.soften_last("ignore dids");
        }
    }

    let mut faults = Vec::new();
    if let Some(arr) = um.get("faults").and_then(|x| x.as_array()) {
        for (i, item) in arr.iter().enumerate() {
            let fpath = format!("{path}.faults[{i}]");
            let Some(fm) = object(item, &fpath, p) else {
                p.soften_last("drop UDS fault");
                continue;
            };
            known_keys(fm, &["code", "failure_type", "status"], &fpath, p);
            let Some(code) = req_dtc_code(fm, &fpath, p) else {
                p.soften_last("drop UDS fault");
                continue;
            };
            let failure_type = fm
                .get("failure_type")
                .and_then(|x| pid_byte(x, &format!("{fpath}.failure_type"), p))
                .unwrap_or(0);
            let status = fm
                .get("status")
                .and_then(|x| pid_byte(x, &format!("{fpath}.status"), p))
                .unwrap_or(0x28);
            faults.push(UdsFaultDef {
                code,
                failure_type,
                status,
            });
        }
    }
    let faults_from_diagnostics = opt_bool(um, "faults_from_diagnostics", false, path, p);

    let mut pending_first = BTreeMap::new();
    if let Some(pv) = um.get("pending_first") {
        let ppath = format!("{path}.pending_first");
        if let Some(pm) = object(pv, &ppath, p) {
            for (k, dv) in pm {
                if let Ok(sid) = u8::from_str_radix(k, 16)
                    && k.len() <= 2
                    && let Some(ms) = number(dv, &format!("{ppath}.{k}"), p)
                {
                    pending_first.insert(sid, ms.max(0.0));
                }
            }
        }
    }

    let mut writes = BTreeMap::new();
    if let Some(wv) = um.get("writes") {
        let wpath = format!("{path}.writes");
        if let Some(wm) = object(wv, &wpath, p) {
            for (k, entry) in wm {
                let epath = format!("{wpath}.{k}");
                let Ok(did) = u16::from_str_radix(k, 16) else {
                    p.fatal(&epath, format!("write DID \"{k}\" must be 4 hex digits"));
                    continue;
                };
                if k.len() != 4 {
                    p.fatal(&epath, format!("write DID \"{k}\" must be 4 hex digits"));
                    continue;
                }
                let Some(em) = object(entry, &epath, p) else {
                    continue;
                };
                known_keys(em, &["bytes", "initial"], &epath, p);
                let Some(bn) = req_number(em, "bytes", &epath, p) else {
                    continue;
                };
                if !(1.0..=64.0).contains(&bn) || bn.fract() != 0.0 {
                    p.fatal(&format!("{epath}.bytes"), "bytes must be an integer 1..=64");
                    continue;
                }
                let bytes = bn as usize;
                let initial = if let Some(iv) = em.get("initial") {
                    let ipath = format!("{epath}.initial");
                    match iv.as_str() {
                        Some(hex) => match hex_bytes(hex, &ipath, p) {
                            Some(b) if b.len() == bytes => b,
                            Some(b) => {
                                p.fatal(
                                    &ipath,
                                    format!("initial has {} bytes, expected {bytes}", b.len()),
                                );
                                continue;
                            }
                            None => continue,
                        },
                        None => {
                            p.fatal(&ipath, format!("expected a hex string, found {}", kind(iv)));
                            continue;
                        }
                    }
                } else {
                    vec![0u8; bytes]
                };
                writes.insert(did, WritableDid { bytes, initial });
            }
        }
    }

    Some(UnitUds {
        sessions,
        refuse_sessions,
        s3_seconds,
        p2_ms,
        p2_star_10ms,
        dids,
        writes,
        faults,
        faults_from_diagnostics,
        pending_first,
    })
}

fn parse_monitor_bit(name: &str) -> Option<u8> {
    match name.to_ascii_lowercase().as_str() {
        "catalyst" => Some(0x01),
        "heated_catalyst" => Some(0x02),
        "evap" => Some(0x04),
        "secondary_air" | "air" => Some(0x08),
        "ac_refrigerant" | "ac" => Some(0x10),
        "oxygen" | "o2" => Some(0x20),
        "heater" | "o2_heater" => Some(0x40),
        "egr" | "egr_vvt" => Some(0x80),
        other => u8::from_str_radix(other, 16).ok().filter(|&b| b != 0),
    }
}

fn parse_diagnostics(v: &Value, path: &str, p: &mut Problems) -> Option<UnitDiagnostics> {
    let Some(dm) = object(v, path, p) else {
        p.soften_last("ignore diagnostics");
        return None;
    };
    known_keys(
        dm,
        &[
            "clock",
            "distance_signal",
            "fuel_signal",
            "phase_signal",
            "faults",
            "readiness",
            "freeze_frames",
            "mode06",
        ],
        path,
        p,
    );
    let clock = dm.get("clock").and_then(|v| v.as_str()).map(String::from);
    let distance_signal = dm
        .get("distance_signal")
        .and_then(|v| v.as_str())
        .map(String::from);
    let fuel_signal = dm
        .get("fuel_signal")
        .and_then(|v| v.as_str())
        .map(String::from);
    let phase_signal = dm
        .get("phase_signal")
        .and_then(|v| v.as_str())
        .map(String::from);

    let mut faults = Vec::new();
    if let Some(fv) = dm.get("faults") {
        let fpath = format!("{path}.faults");
        match fv.as_array() {
            Some(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    let ipath = format!("{fpath}[{i}]");
                    let Some(fm) = object(item, &ipath, p) else {
                        p.soften_last("drop the fault");
                        continue;
                    };
                    known_keys(
                        fm,
                        &[
                            "code",
                            "before_clear",
                            "pending_after_s",
                            "stored_after_s",
                            "permanent",
                        ],
                        &ipath,
                        p,
                    );
                    let Some(code) = req_dtc_code(fm, &ipath, p) else {
                        p.soften_last("drop the fault");
                        continue;
                    };
                    let before_clear = match fm.get("before_clear").and_then(|v| v.as_str()) {
                        None | Some("none") => FaultBeforeClear::None,
                        Some("pending") => FaultBeforeClear::Pending,
                        Some("stored") => FaultBeforeClear::Stored,
                        Some(other) => {
                            p.repairable(
                                &format!("{ipath}.before_clear"),
                                format!("unknown before_clear state \"{other}\""),
                                "treat as none",
                            );
                            FaultBeforeClear::None
                        }
                    };
                    let pending_after_s = opt_number(fm, "pending_after_s", &ipath, p);
                    let stored_after_s = opt_number(fm, "stored_after_s", &ipath, p);
                    let permanent = opt_bool(fm, "permanent", false, &ipath, p);
                    faults.push(DiagFault {
                        code,
                        before_clear,
                        pending_after_s,
                        stored_after_s,
                        permanent,
                    });
                }
            }
            None => p.repairable(
                &fpath,
                format!("expected an array, found {}", kind(fv)),
                "ignore faults",
            ),
        }
    }

    let readiness = dm.get("readiness").and_then(|rv| {
        let rpath = format!("{path}.readiness");
        let Some(rm) = object(rv, &rpath, p) else {
            p.soften_last("ignore readiness");
            return None;
        };
        known_keys(
            rm,
            &[
                "supported",
                "incomplete_before_clear",
                "complete_after_s",
                "never_complete",
                "drive_cycle_supported",
                "drive_cycle_incomplete_before_clear",
            ],
            &rpath,
            p,
        );
        let sup_hex = req_string(rm, "supported", &rpath, p)?;
        let (byte_b, supported) = match hex_bytes(&sup_hex, &format!("{rpath}.supported"), p) {
            Some(b) if b.len() == 2 => (b[0], b[1]),
            Some(b) if b.len() == 1 => (0x07, b[0]),
            _ => {
                p.repairable(
                    &format!("{rpath}.supported"),
                    "supported must be 1 or 2 hex bytes",
                    "ignore readiness",
                );
                return None;
            }
        };
        let incomplete_before_clear =
            match rm.get("incomplete_before_clear").and_then(|v| v.as_str()) {
                None => 0u8,
                Some(s) => match hex_bytes(s, &format!("{rpath}.incomplete_before_clear"), p) {
                    Some(b) if b.len() == 1 => b[0],
                    _ => {
                        p.repairable(
                            &format!("{rpath}.incomplete_before_clear"),
                            "expected 1 hex byte",
                            "use 00",
                        );
                        0
                    }
                },
            };
        let mut complete_after_s = Vec::new();
        if let Some(cv) = rm.get("complete_after_s") {
            let cpath = format!("{rpath}.complete_after_s");
            if let Some(cm) = object(cv, &cpath, p) {
                for (k, tv) in cm {
                    let Some(bit) = parse_monitor_bit(k) else {
                        p.repairable(
                            &format!("{cpath}.{k}"),
                            format!("unknown readiness monitor \"{k}\""),
                            "ignore monitor",
                        );
                        continue;
                    };
                    if let Some(sec) = number(tv, &format!("{cpath}.{k}"), p) {
                        complete_after_s.push((bit, sec));
                    }
                }
            } else {
                p.soften_last("ignore complete_after_s");
            }
        }
        let mut never_complete_mask = 0u8;
        if let Some(nv) = rm.get("never_complete") {
            let npath = format!("{rpath}.never_complete");
            if let Some(arr) = nv.as_array() {
                for (i, item) in arr.iter().enumerate() {
                    if let Some(s) = item.as_str()
                        && let Some(bit) = parse_monitor_bit(s)
                    {
                        never_complete_mask |= bit;
                    } else {
                        p.repairable(
                            &format!("{npath}[{i}]"),
                            "unknown readiness monitor",
                            "ignore monitor",
                        );
                    }
                }
            }
        }
        let drive_cycle_supported = match rm
            .get("drive_cycle_supported")
            .and_then(|v| v.as_str())
            .and_then(|s| hex_bytes(s, &format!("{rpath}.drive_cycle_supported"), p))
        {
            Some(b) if b.len() == 1 => b[0],
            _ => supported & !never_complete_mask,
        };
        let drive_cycle_incomplete_before_clear = match rm
            .get("drive_cycle_incomplete_before_clear")
            .and_then(|v| v.as_str())
            .and_then(|s| {
                hex_bytes(
                    s,
                    &format!("{rpath}.drive_cycle_incomplete_before_clear"),
                    p,
                )
            }) {
            Some(b) if b.len() == 1 => b[0],
            _ => incomplete_before_clear & drive_cycle_supported,
        };
        Some(DiagReadiness {
            byte_b,
            supported,
            incomplete_before_clear,
            complete_after_s,
            never_complete_mask,
            drive_cycle_supported,
            drive_cycle_incomplete_before_clear,
        })
    });

    let freeze_frames = dm.get("freeze_frames").and_then(|fv| {
        let fpath = format!("{path}.freeze_frames");
        let Some(fm) = object(fv, &fpath, p) else {
            p.soften_last("ignore freeze_frames");
            return None;
        };
        known_keys(fm, &["pids", "frames"], &fpath, p);
        let mut pids = Vec::new();
        if let Some(arr) = fm.get("pids").and_then(|v| v.as_array()) {
            for (i, item) in arr.iter().enumerate() {
                if let Some(pid) = pid_byte(item, &format!("{fpath}.pids[{i}]"), p)
                    && !pids.contains(&pid)
                {
                    pids.push(pid);
                }
            }
        }
        let parse_set = |obj: &Map<String, Value>, spath: &str, p: &mut Problems| {
            let mut set = BTreeMap::new();
            if let Some(sv) = obj.get("set")
                && let Some(sm) = object(sv, spath, p)
            {
                for (k, nv) in sm {
                    if let Some(val) = number(nv, &format!("{spath}.{k}"), p) {
                        set.insert(k.clone(), val);
                    }
                }
            }
            set
        };
        let mut frames = Vec::new();
        if let Some(arr) = fm.get("frames").and_then(|v| v.as_array()) {
            for (i, item) in arr.iter().enumerate() {
                let ipath = format!("{fpath}.frames[{i}]");
                let Some(frm) = object(item, &ipath, p) else {
                    p.soften_last("drop frame");
                    continue;
                };
                known_keys(frm, &["frame", "before_clear", "after_clear"], &ipath, p);
                let frame = match frm.get("frame").and_then(|v| v.as_u64()) {
                    Some(n) if n <= 255 => n as u8,
                    _ => {
                        p.repairable(
                            &format!("{ipath}.frame"),
                            "frame must be 0..=255",
                            "drop frame",
                        );
                        continue;
                    }
                };
                let before_clear = frm.get("before_clear").and_then(|bv| {
                    let bpath = format!("{ipath}.before_clear");
                    let bm = object(bv, &bpath, p)?;
                    known_keys(bm, &["at_run_s", "code", "set"], &bpath, p);
                    if !bm.contains_key("at_run_s") {
                        p.repairable(&bpath, "before_clear needs at_run_s", "drop the snapshot");
                    }
                    let at_run_s = opt_number(bm, "at_run_s", &bpath, p)?;
                    let code = req_dtc_code(bm, &bpath, p)?;
                    let set = parse_set(bm, &format!("{bpath}.set"), p);
                    Some(FreezeSnapshot {
                        at_run_s,
                        code,
                        set,
                    })
                });
                let after_clear = frm.get("after_clear").and_then(|av| {
                    let apath = format!("{ipath}.after_clear");
                    let am = object(av, &apath, p)?;
                    known_keys(am, &["when_fault", "after_s", "code", "set"], &apath, p);
                    let when_fault = am
                        .get("when_fault")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let after_s = opt_number(am, "after_s", &apath, p);
                    let code = req_dtc_code(am, &apath, p)?;
                    let set = parse_set(am, &format!("{apath}.set"), p);
                    Some(FreezeAfterClear {
                        when_fault,
                        after_s,
                        code,
                        set,
                    })
                });
                frames.push(FreezeFrameSpec {
                    frame,
                    before_clear,
                    after_clear,
                });
            }
        }
        Some(FreezeFrames { pids, frames })
    });

    let mut mode06 = Vec::new();
    if let Some(m6v) = dm.get("mode06") {
        let m6path = format!("{path}.mode06");
        if let Some(arr) = m6v.as_array() {
            for (i, item) in arr.iter().enumerate() {
                let ipath = format!("{m6path}[{i}]");
                let Some(mm) = object(item, &ipath, p) else {
                    p.soften_last("drop mode06 entry");
                    continue;
                };
                known_keys(mm, &["mid", "monitor", "records"], &ipath, p);
                let Some(mid_v) = mm.get("mid") else {
                    p.repairable(&ipath, "mode06 entry needs mid", "drop mode06 entry");
                    continue;
                };
                let Some(mid) = pid_byte(mid_v, &format!("{ipath}.mid"), p) else {
                    continue;
                };
                let monitor_bit = match mm.get("monitor").and_then(|v| v.as_str()) {
                    None => None,
                    Some(s) => match parse_monitor_bit(s) {
                        Some(b) => Some(b),
                        None => {
                            p.repairable(
                                &format!("{ipath}.monitor"),
                                format!("unknown readiness monitor \"{s}\""),
                                "treat as always complete",
                            );
                            None
                        }
                    },
                };
                let mut records = Vec::new();
                if let Some(rarr) = mm.get("records").and_then(|v| v.as_array()) {
                    for (ri, ritem) in rarr.iter().enumerate() {
                        let rpath = format!("{ipath}.records[{ri}]");
                        let Some(rm) = object(ritem, &rpath, p) else {
                            p.soften_last("drop record");
                            continue;
                        };
                        known_keys(rm, &["tid", "uas", "value", "min", "max"], &rpath, p);
                        let Some(tid) = rm
                            .get("tid")
                            .and_then(|v| pid_byte(v, &format!("{rpath}.tid"), p))
                        else {
                            continue;
                        };
                        let Some(uas) = rm
                            .get("uas")
                            .and_then(|v| pid_byte(v, &format!("{rpath}.uas"), p))
                        else {
                            continue;
                        };
                        let value = match rm.get("value") {
                            Some(Value::Number(n)) => match n.as_u64() {
                                Some(u) if u <= 0xFFFF => Mode06Value::Const(u as u16),
                                _ => {
                                    p.repairable(
                                        &format!("{rpath}.value"),
                                        "value must be 0..=65535",
                                        "use 0",
                                    );
                                    Mode06Value::Const(0)
                                }
                            },
                            Some(Value::String(s)) => Mode06Value::Signal(s.clone()),
                            Some(Value::Array(a)) => {
                                let names: Vec<String> = a
                                    .iter()
                                    .filter_map(|x| x.as_str().map(String::from))
                                    .collect();
                                Mode06Value::Sum(names)
                            }
                            _ => {
                                p.repairable(
                                    &format!("{rpath}.value"),
                                    "value must be a number, signal name, or array of signal names",
                                    "use 0",
                                );
                                Mode06Value::Const(0)
                            }
                        };
                        let min = rm
                            .get("min")
                            .and_then(|v| v.as_u64())
                            .map(|n| n.min(0xFFFF) as u16)
                            .unwrap_or(0);
                        let max = rm
                            .get("max")
                            .and_then(|v| v.as_u64())
                            .map(|n| n.min(0xFFFF) as u16)
                            .unwrap_or(0xFFFF);
                        records.push(Mode06Record {
                            tid,
                            uas,
                            value,
                            min,
                            max,
                        });
                    }
                }
                mode06.push(Mode06Mid {
                    mid,
                    monitor_bit,
                    records,
                });
            }
        }
    }

    Some(UnitDiagnostics {
        clock,
        distance_signal,
        fuel_signal,
        phase_signal,
        faults,
        readiness,
        freeze_frames,
        mode06,
    })
}

fn parse_mode09(
    v: &Value,
    limits: Limits,
    path: &str,
    p: &mut Problems,
) -> Option<BTreeMap<u8, Mode09Item>> {
    let Some(mm) = object(v, path, p) else {
        p.soften_last("ignore mode09");
        return None;
    };
    let mut table = BTreeMap::new();
    for (key, item_v) in mm {
        let ipath = format!("{path}.{key}");
        let id = match u8::from_str_radix(key, 16) {
            Ok(id) if key.len() <= 2 => id,
            _ => {
                p.repairable(
                    &ipath,
                    format!("\"{key}\" is not a mode 09 info type"),
                    "ignore the info type",
                );
                continue;
            }
        };
        if id.is_multiple_of(0x20) {
            p.repairable(
                &ipath,
                format!("mode 09 info type {id:02X} is a generated support mask"),
                "ignore the info type",
            );
            continue;
        }
        let Some(im) = object(item_v, &ipath, p) else {
            p.soften_last("ignore the info type");
            continue;
        };
        let count = match im.get("count") {
            None => None,
            Some(cv) => match cv.as_u64() {
                Some(n) if n <= 255 => Some(n as u8),
                _ => {
                    p.repairable(
                        &format!("{ipath}.count"),
                        "count must be an integer from 0 to 255",
                        "omit count",
                    );
                    None
                }
            },
        };
        let reply = if im.contains_key("text") {
            known_keys(im, &["count", "text", "pad", "pad_byte"], &ipath, p);
            let Some(text) = req_string(im, "text", &ipath, p) else {
                p.soften_last("ignore the info type");
                continue;
            };
            let pad_len = match im.get("pad") {
                None => 0usize,
                Some(pv) => match pv.as_u64() {
                    Some(n) if (1..=256).contains(&n) => n as usize,
                    _ => {
                        p.repairable(
                            &format!("{ipath}.pad"),
                            "pad must be an integer from 1 to 256",
                            "use natural text length",
                        );
                        0
                    }
                },
            };
            let pad_byte = match im.get("pad_byte") {
                None => 0u8,
                Some(pb) => match pb.as_u64() {
                    Some(n) if n <= 255 => n as u8,
                    _ => {
                        p.repairable(
                            &format!("{ipath}.pad_byte"),
                            "pad_byte must be an integer from 0 to 255",
                            "use 0",
                        );
                        0
                    }
                },
            };
            Reply::Fields {
                prefix: Vec::new(),
                fields: vec![Field {
                    source: FieldSource::Text {
                        text,
                        pad: pad_byte,
                    },
                    bits: (pad_len * 8) as u16,
                    scale: 1.0,
                    offset: 0.0,
                    signed: false,
                    endian: Endian::Big,
                    round: Round::Nearest,
                }],
            }
        } else {
            let mut stripped = im.clone();
            stripped.remove("count");
            let before = p.list.len();
            match parse_reply(
                &Value::Object(stripped),
                Some(&[0x09, id]),
                limits,
                &ipath,
                p,
            ) {
                Some(r) if contains_lines(&r) => {
                    p.repairable(
                        &ipath,
                        "lines cannot be a mode 09 value",
                        "ignore the info type",
                    );
                    continue;
                }
                Some(r) => r,
                None => {
                    for problem in p.list.iter_mut().skip(before) {
                        if problem.repair.is_none() {
                            problem.repair = Some("ignore the info type".to_string());
                        }
                    }
                    continue;
                }
            }
        };
        table.insert(id, Mode09Item { count, reply });
    }
    Some(table)
}

fn parse_request(
    item: &Value,
    protocols: &[Protocol],
    limits: Limits,
    rw: &str,
    p: &mut Problems,
) -> Option<RequestRule> {
    let rm = object(item, rw, p)?;
    known_keys(rm, &["request", "header", "reply", "collision"], rw, p);
    let request_text = req_string(rm, "request", rw, p)?;
    let request = hex_bytes(&request_text, &format!("{rw}.request"), p)?;
    let header = match rm.get("header") {
        None => None,
        Some(Value::String(s)) => Some(parse_header(s, protocols, &format!("{rw}.header"), p)?),
        Some(v) => {
            p.repairable(
                &format!("{rw}.header"),
                format!("header must be a string, found {}", kind(v)),
                "use the unit header",
            );
            None
        }
    };
    let Some(reply_value) = rm.get("reply") else {
        p.repairable(rw, "missing reply", "drop the request");
        return None;
    };
    let reply = parse_reply(
        reply_value,
        Some(&request),
        limits,
        &format!("{rw}.reply"),
        p,
    )?;
    let collision = rm
        .get("collision")
        .and_then(|c| parse_collision(c, &format!("{rw}.collision"), p));
    Some(RequestRule {
        request,
        header,
        reply,
        collision,
    })
}

/// The named signals a signal reads, each as often as it reads it. A
/// diagnostics value reads the clock and the counters of its control unit.
fn collect_signal_refs(signal: &Signal, units: &[Unit], out: &mut Vec<String>) {
    match signal {
        Signal::Diag { unit, metric, .. } => {
            let Some(diag) = units
                .iter()
                .find(|u| &u.name == unit)
                .and_then(|u| u.diagnostics.as_ref())
            else {
                return;
            };
            out.extend(diag.clock.clone());
            match metric {
                DiagMetric::DistanceSinceClear => out.extend(diag.distance_signal.clone()),
                DiagMetric::DistanceMilOn => {
                    // Now, and at the moment the lamp came on.
                    out.extend(diag.distance_signal.clone());
                    out.extend(diag.distance_signal.clone());
                }
                DiagMetric::FuelSinceClear => out.extend(diag.fuel_signal.clone()),
                _ => {}
            }
        }
        Signal::Curve { input, .. } => out.push(input.clone()),
        Signal::Noise {
            input: Some(input), ..
        }
        | Signal::Slosh {
            input: Some(input), ..
        } => out.push(input.clone()),
        Signal::Hold { signal, .. } => out.push(signal.clone()),
        Signal::Steps {
            base: Some(base), ..
        } => match base.as_ref() {
            SignalOrName::Name(name) => out.push(name.clone()),
            SignalOrName::Signal(s) => collect_signal_refs(s, units, out),
        },
        Signal::If {
            signal,
            then,
            otherwise,
            ..
        } => {
            out.push(signal.clone());
            for branch in [then.as_ref(), otherwise.as_ref()] {
                match branch {
                    SignalOrName::Name(n) => out.push(n.clone()),
                    SignalOrName::Signal(s) => collect_signal_refs(s, units, out),
                }
            }
        }
        Signal::Math { args, .. } => {
            for arg in args {
                match arg {
                    SignalOrName::Name(n) => out.push(n.clone()),
                    SignalOrName::Signal(s) => collect_signal_refs(s, units, out),
                }
            }
        }
        Signal::Formula(eq) => out.extend(eq.pack_signal_refs().0),
        Signal::Chain { base, stages, .. } => {
            collect_signal_refs(base, units, out);
            for st in stages {
                out.extend(st.external_signal_refs());
            }
        }
        _ => {}
    }
}

fn collect_j1939_dm_nodes(signal: &Signal, out: &mut Vec<String>) {
    match signal {
        Signal::J1939Dm { node, .. } => out.push(node.clone()),
        Signal::If {
            then, otherwise, ..
        } => {
            for b in [then.as_ref(), otherwise.as_ref()] {
                if let SignalOrName::Signal(s) = b {
                    collect_j1939_dm_nodes(s, out);
                }
            }
        }
        Signal::Math { args, .. } => {
            for a in args {
                if let SignalOrName::Signal(s) = a {
                    collect_j1939_dm_nodes(s, out);
                }
            }
        }
        Signal::Steps { base: Some(b), .. } => {
            if let SignalOrName::Signal(s) = b.as_ref() {
                collect_j1939_dm_nodes(s, out);
            }
        }
        Signal::Chain { base, .. } => collect_j1939_dm_nodes(base, out),
        _ => {}
    }
}

fn parse_j1939_pgn(text: &str, path: &str, p: &mut Problems) -> Option<u32> {
    let compact = text.trim();
    match u32::from_str_radix(compact, 16) {
        Ok(pgn) if !compact.is_empty() && compact.len() <= 6 && pgn <= 0x3_FFFF => Some(pgn),
        _ => {
            p.fatal(path, format!("\"{text}\" is not a valid J1939 PGN"));
            None
        }
    }
}

fn parse_j1939_addr(text: &str, path: &str, p: &mut Problems) -> Option<u8> {
    let compact = text.trim();
    match u8::from_str_radix(compact, 16) {
        Ok(a) if !compact.is_empty() && compact.len() <= 2 => Some(a),
        _ => {
            p.fatal(
                path,
                format!("\"{text}\" is not a valid J1939 address byte"),
            );
            None
        }
    }
}

fn parse_j1939_identity(text: &str, path: &str, p: &mut Problems) -> Option<u64> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    match u64::from_str_radix(&compact, 16) {
        Ok(v) if !compact.is_empty() && compact.len() <= 16 => Some(v),
        _ => {
            p.fatal(
                path,
                format!("\"{text}\" is not a 64-bit hex J1939 identity"),
            );
            None
        }
    }
}

fn parse_j1939_fault(v: &Value, path: &str, p: &mut Problems) -> Option<J1939Fault> {
    let fm = object(v, path, p)?;
    known_keys(fm, &["spn", "fmi", "count"], path, p);
    let spn = req_number(fm, "spn", path, p)?;
    let fmi = req_number(fm, "fmi", path, p)?;
    let count = opt_number(fm, "count", path, p).unwrap_or(1.0);
    if !(0.0..=524_287.0).contains(&spn) || spn.fract() != 0.0 {
        p.fatal(&format!("{path}.spn"), "spn must be an integer 0..524287");
        return None;
    }
    if !(0.0..=31.0).contains(&fmi) || fmi.fract() != 0.0 {
        p.fatal(&format!("{path}.fmi"), "fmi must be an integer 0..31");
        return None;
    }
    if !(0.0..=127.0).contains(&count) || count.fract() != 0.0 {
        p.fatal(&format!("{path}.count"), "count must be an integer 0..127");
        return None;
    }
    Some(J1939Fault {
        spn: spn as u32,
        fmi: fmi as u8,
        count: count as u8,
    })
}

fn parse_j1939_lamps(v: &Value, path: &str, p: &mut Problems) -> Option<[u8; 2]> {
    let Some(s) = v.as_str() else {
        p.fatal(
            path,
            format!("lamps must be a 4-digit hex string, found {}", kind(v)),
        );
        return None;
    };
    let bytes = hex_bytes(s, path, p)?;
    if bytes.len() != 2 {
        p.fatal(path, "lamps must be 2 bytes");
        return None;
    }
    Some([bytes[0], bytes[1]])
}

fn parse_j1939_tools(v: &Value, tpath: &str, p: &mut Problems, tools: &mut Vec<J1939Tool>) {
    match v.as_array() {
        Some(arr) => {
            for (i, item) in arr.iter().enumerate() {
                let ipath = format!("{tpath}[{i}]");
                let Some(tm) = object(item, &ipath, p) else {
                    continue;
                };
                known_keys(tm, &["address", "identity", "claim_at_ms"], &ipath, p);
                let Some(addr_s) = req_string(tm, "address", &ipath, p) else {
                    continue;
                };
                let Some(address) = parse_j1939_addr(&addr_s, &format!("{ipath}.address"), p)
                else {
                    continue;
                };
                let Some(id_s) = req_string(tm, "identity", &ipath, p) else {
                    continue;
                };
                let Some(identity) = parse_j1939_identity(&id_s, &format!("{ipath}.identity"), p)
                else {
                    continue;
                };
                let claim_at_ms = opt_number(tm, "claim_at_ms", &ipath, p).unwrap_or(230.0);
                if claim_at_ms < 0.0 || claim_at_ms.fract() != 0.0 {
                    p.fatal(
                        &format!("{ipath}.claim_at_ms"),
                        "claim_at_ms must be a non-negative integer",
                    );
                    continue;
                }
                tools.push(J1939Tool {
                    address,
                    identity,
                    claim_at_ms: claim_at_ms as u64,
                });
            }
        }
        None => p.fatal(tpath, format!("expected an array, found {}", kind(v))),
    }
}

#[allow(clippy::too_many_arguments)]
fn parse_variants(
    v: &Value,
    units: &[Unit],
    unit_list: Option<&Value>,
    has_j1939: bool,
    has_schedule: bool,
    allow_unknown_signals: bool,
    base_signals: &BTreeMap<String, Signal>,
    events: &[Event],
    p: &mut Problems,
) -> BTreeMap<String, PackVariant> {
    let path = "variants";
    let mut out = BTreeMap::new();
    let Some(vm) = object(v, path, p) else {
        return out;
    };
    for (vname, vv) in vm {
        let vpath = format!("{path}.{vname}");
        let Some(entry) = object(vv, &vpath, p) else {
            continue;
        };
        known_keys(
            entry,
            &[
                "name",
                "condition",
                "diagnostics",
                "clear_faults",
                "remove_units",
                "refuse_sessions",
                "signals",
                "j1939_tools",
            ],
            &vpath,
            p,
        );
        let mut variant = PackVariant {
            name: parse_name(entry, &vpath, p),
            condition: entry
                .get("condition")
                .map(|v| parse_condition(v, &format!("{vpath}.condition"), p)),
            ..PackVariant::default()
        };
        if let Some(cv) = entry.get("clear_faults") {
            let cpath = format!("{vpath}.clear_faults");
            let names: Option<Vec<&str>> = cv
                .as_array()
                .and_then(|a| a.iter().map(Value::as_str).collect());
            match names {
                Some(names) => {
                    for name in names {
                        if units.iter().any(|u| u.name == name) {
                            variant.clear_faults.push(name.to_string());
                        } else {
                            p.fatal(&cpath, format!("unknown unit \"{name}\""));
                        }
                    }
                }
                None => p.fatal(&cpath, "expected an array of unit names"),
            }
        }
        if let Some(dv) = entry.get("diagnostics") {
            let dpath = format!("{vpath}.diagnostics");
            for (uname, changes) in object(dv, &dpath, p).into_iter().flatten() {
                let upath = format!("{dpath}.{uname}");
                // What the variant names replaces that part of the unit, the
                // other parts stay as the pack has them.
                let base = unit_list.and_then(Value::as_array).and_then(|list| {
                    list.iter()
                        .find(|u| u.get("name").and_then(Value::as_str) == Some(uname))?
                        .get("diagnostics")?
                        .as_object()
                });
                let Some(base) = base else {
                    p.fatal(&upath, format!("unit \"{uname}\" has no diagnostics"));
                    continue;
                };
                let Some(changes) = object(changes, &upath, p) else {
                    continue;
                };
                let mut merged = base.clone();
                merged.extend(changes.iter().map(|(k, v)| (k.clone(), v.clone())));
                if let Some(diag) = parse_diagnostics(&Value::Object(merged), &upath, p) {
                    variant.diagnostics.insert(uname.clone(), diag);
                }
            }
        }
        if let Some(rv) = entry.get("remove_units") {
            let rpath = format!("{vpath}.remove_units");
            match rv.as_array() {
                Some(arr) => {
                    for (i, item) in arr.iter().enumerate() {
                        let ipath = format!("{rpath}[{i}]");
                        match item.as_str() {
                            Some(uname) => {
                                if !units.iter().any(|u| u.name == uname) {
                                    p.fatal(
                                        &ipath,
                                        format!("unknown unit \"{uname}\" in remove_units"),
                                    );
                                } else {
                                    variant.remove_units.push(uname.to_string());
                                }
                            }
                            None => {
                                p.fatal(&ipath, format!("expected a string, found {}", kind(item)))
                            }
                        }
                    }
                }
                None => p.fatal(&rpath, format!("expected an array, found {}", kind(rv))),
            }
        }
        if let Some(rsv) = entry.get("refuse_sessions") {
            let rspath = format!("{vpath}.refuse_sessions");
            if let Some(rsm) = object(rsv, &rspath, p) {
                for (uname, sv) in rsm {
                    let upath = format!("{rspath}.{uname}");
                    match units.iter().find(|u| &u.name == uname) {
                        None => {
                            p.fatal(
                                &upath,
                                format!("unknown unit \"{uname}\" in refuse_sessions"),
                            );
                            continue;
                        }
                        Some(u) if u.uds.is_none() => {
                            p.fatal(
                                &upath,
                                format!("unit \"{uname}\" has no uds section for refuse_sessions"),
                            );
                            continue;
                        }
                        Some(_) => {}
                    }
                    match sv.as_array() {
                        Some(arr) => {
                            let mut list = Vec::new();
                            for (i, item) in arr.iter().enumerate() {
                                if let Some(b) = pid_byte(item, &format!("{upath}[{i}]"), p)
                                    && !list.contains(&b)
                                {
                                    list.push(b);
                                }
                            }
                            variant.refuse_sessions.insert(uname.clone(), list);
                        }
                        None => p.fatal(&upath, format!("expected an array, found {}", kind(sv))),
                    }
                }
            }
        }
        if let Some(sigv) = entry.get("signals") {
            let spath = format!("{vpath}.signals");
            if let Some(sm) = object(sigv, &spath, p) {
                for (sname, sv) in sm {
                    let ipath = format!("{spath}.{sname}");
                    if reject_note_in_map(sname, &ipath, "signal", p) {
                        continue;
                    }
                    if let Some(sig) = parse_signal(sv, &ipath, p) {
                        check_builtins(&sig, has_schedule, &ipath, p);
                        let mut srefs = Vec::new();
                        collect_signal_refs(&sig, units, &mut srefs);
                        if !allow_unknown_signals {
                            for r in srefs {
                                if !base_signals.contains_key(&r) && !sm.contains_key(&r) {
                                    p.fatal(&ipath, format!("unknown signal \"{r}\""));
                                }
                            }
                        }
                        variant.signals.insert(sname.clone(), sig);
                    }
                }
                // The variant replaces signals the rest of the pack reads.
                let mut merged = base_signals.clone();
                merged.extend(variant.signals.iter().map(|(k, v)| (k.clone(), v.clone())));
                if let Some(problem) = signal_graph_problem(&merged, units, events) {
                    p.fatal(&spath, problem);
                }
            }
        }
        let mut read = Vec::new();
        for diag in variant.diagnostics.values() {
            collect_diagnostics_refs(diag, &mut read);
        }
        for name in read {
            if !base_signals.contains_key(&name) && !variant.signals.contains_key(&name) {
                p.fatal(
                    &format!("{vpath}.diagnostics"),
                    format!("unknown signal \"{name}\""),
                );
            }
        }
        if let Some(tv) = entry.get("j1939_tools") {
            let tpath = format!("{vpath}.j1939_tools");
            if !has_j1939 {
                p.fatal(&tpath, "j1939_tools requires a top-level \"j1939\" section");
            } else {
                parse_j1939_tools(tv, &tpath, p, &mut variant.j1939_tools);
            }
        }
        out.insert(vname.clone(), variant);
    }
    out
}

fn parse_j1939(v: &Value, limits: Limits, path: &str, p: &mut Problems) -> Option<J1939Config> {
    let jm = object(v, path, p)?;
    known_keys(
        jm,
        &["bitrate_kbit", "nodes", "broadcasts", "tools"],
        path,
        p,
    );
    let bitrate_kbit = opt_number(jm, "bitrate_kbit", path, p).unwrap_or(250.0);
    if !(10.0..=1000.0).contains(&bitrate_kbit) || bitrate_kbit.fract() != 0.0 {
        p.fatal(
            &format!("{path}.bitrate_kbit"),
            "bitrate_kbit must be an integer 10..1000",
        );
        return None;
    }
    let mut nodes = Vec::new();
    match jm.get("nodes").and_then(|v| v.as_array()) {
        Some(arr) => {
            for (i, item) in arr.iter().enumerate() {
                let npath = format!("{path}.nodes[{i}]");
                let Some(nm) = object(item, &npath, p) else {
                    continue;
                };
                known_keys(
                    nm,
                    &["name", "address", "identity", "claim_at_ms", "pgns", "dm"],
                    &npath,
                    p,
                );
                let Some(name) = req_string(nm, "name", &npath, p) else {
                    continue;
                };
                let Some(addr_s) = req_string(nm, "address", &npath, p) else {
                    continue;
                };
                let Some(address) = parse_j1939_addr(&addr_s, &format!("{npath}.address"), p)
                else {
                    continue;
                };
                let Some(id_s) = req_string(nm, "identity", &npath, p) else {
                    continue;
                };
                let Some(identity) = parse_j1939_identity(&id_s, &format!("{npath}.identity"), p)
                else {
                    continue;
                };
                let claim_at_ms = opt_number(nm, "claim_at_ms", &npath, p).and_then(|n| {
                    if n >= 0.0 && n.fract() == 0.0 {
                        Some(n as u64)
                    } else {
                        p.fatal(
                            &format!("{npath}.claim_at_ms"),
                            "claim_at_ms must be a non-negative integer",
                        );
                        None
                    }
                });
                let mut pgns = BTreeMap::new();
                if let Some(pv) = nm.get("pgns") {
                    let ppath = format!("{npath}.pgns");
                    if let Some(pm) = object(pv, &ppath, p) {
                        for (k, rv) in pm {
                            let rpath = format!("{ppath}.{k}");
                            if let Some(pgn) = parse_j1939_pgn(k, &rpath, p)
                                && let Some(reply) = parse_reply(rv, None, limits, &rpath, p)
                            {
                                pgns.insert(pgn, reply);
                            }
                        }
                    }
                }
                let mut dm = None;
                if let Some(dv) = nm.get("dm") {
                    let dpath = format!("{npath}.dm");
                    if let Some(dm_map) = object(dv, &dpath, p) {
                        known_keys(
                            dm_map,
                            &["active_lamps", "inactive_lamps", "active", "previous"],
                            &dpath,
                            p,
                        );
                        let active_lamps = dm_map
                            .get("active_lamps")
                            .and_then(|v| parse_j1939_lamps(v, &format!("{dpath}.active_lamps"), p))
                            .unwrap_or([0x44, 0xFF]);
                        let inactive_lamps = dm_map
                            .get("inactive_lamps")
                            .and_then(|v| {
                                parse_j1939_lamps(v, &format!("{dpath}.inactive_lamps"), p)
                            })
                            .unwrap_or([0x00, 0xFF]);
                        let mut active = Vec::new();
                        if let Some(av) = dm_map.get("active").and_then(|v| v.as_array()) {
                            for (fi, f) in av.iter().enumerate() {
                                if let Some(fault) =
                                    parse_j1939_fault(f, &format!("{dpath}.active[{fi}]"), p)
                                {
                                    active.push(fault);
                                }
                            }
                        }
                        let mut previous = Vec::new();
                        if let Some(pv) = dm_map.get("previous").and_then(|v| v.as_array()) {
                            for (fi, f) in pv.iter().enumerate() {
                                if let Some(fault) =
                                    parse_j1939_fault(f, &format!("{dpath}.previous[{fi}]"), p)
                                {
                                    previous.push(fault);
                                }
                            }
                        }
                        dm = Some(J1939DmConfig {
                            active_lamps,
                            inactive_lamps,
                            active,
                            previous,
                        });
                    }
                }
                nodes.push(J1939Node {
                    name,
                    address,
                    identity,
                    claim_at_ms,
                    pgns,
                    dm,
                });
            }
        }
        None => p.fatal(path, "j1939 needs a \"nodes\" array"),
    }
    let mut broadcasts = Vec::new();
    if let Some(bv) = jm.get("broadcasts") {
        let bpath = format!("{path}.broadcasts");
        match bv.as_array() {
            Some(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    let ipath = format!("{bpath}[{i}]");
                    let Some(bm) = object(item, &ipath, p) else {
                        continue;
                    };
                    known_keys(
                        bm,
                        &["node", "pgn", "period_ms", "priority", "phase_ms", "reply"],
                        &ipath,
                        p,
                    );
                    let Some(node) = req_string(bm, "node", &ipath, p) else {
                        continue;
                    };
                    if !nodes.iter().any(|n| n.name == node) {
                        p.fatal(
                            &format!("{ipath}.node"),
                            format!("broadcast references unknown node \"{node}\""),
                        );
                        continue;
                    }
                    let Some(pgn_s) = req_string(bm, "pgn", &ipath, p) else {
                        continue;
                    };
                    let Some(pgn) = parse_j1939_pgn(&pgn_s, &format!("{ipath}.pgn"), p) else {
                        continue;
                    };
                    let Some(period) = req_number(bm, "period_ms", &ipath, p) else {
                        continue;
                    };
                    if !(1.0..=MAX_J1939_MS).contains(&period) || period.fract() != 0.0 {
                        p.fatal(
                            &format!("{ipath}.period_ms"),
                            format!("period_ms must be an integer 1..{MAX_J1939_MS}"),
                        );
                        continue;
                    }
                    let prio = opt_number(bm, "priority", &ipath, p).unwrap_or(6.0);
                    if !(0.0..=7.0).contains(&prio) || prio.fract() != 0.0 {
                        p.fatal(
                            &format!("{ipath}.priority"),
                            "priority must be an integer 0..7",
                        );
                        continue;
                    }
                    let phase_ms = opt_number(bm, "phase_ms", &ipath, p).and_then(|n| {
                        if (0.0..=MAX_J1939_MS).contains(&n) && n.fract() == 0.0 {
                            Some(n as u64)
                        } else {
                            p.fatal(
                                &format!("{ipath}.phase_ms"),
                                format!("phase_ms must be an integer 0..{MAX_J1939_MS}"),
                            );
                            None
                        }
                    });
                    let reply = bm
                        .get("reply")
                        .and_then(|rv| parse_reply(rv, None, limits, &format!("{ipath}.reply"), p));
                    broadcasts.push(J1939Broadcast {
                        node,
                        pgn,
                        period_ms: period as u64,
                        priority: prio as u8,
                        phase_ms,
                        reply,
                    });
                }
            }
            None => p.fatal(&bpath, format!("expected an array, found {}", kind(bv))),
        }
    }
    // More than the bus can carry would only fill the memory.
    let wanted: f64 = broadcasts
        .iter()
        .map(|b: &J1939Broadcast| 1000.0 / b.period_ms as f64)
        .sum();
    let carried = (bitrate_kbit * 1000.0 / J1939_FRAME_BITS).floor();
    if wanted > carried {
        p.fatal(
            &format!("{path}.broadcasts"),
            format!(
                "the broadcasts need {wanted:.0} frames per second, a bus with {bitrate_kbit} kbit/s carries {carried}"
            ),
        );
    }
    let mut tools = Vec::new();
    if let Some(tv) = jm.get("tools") {
        parse_j1939_tools(tv, &format!("{path}.tools"), p, &mut tools);
    }
    Some(J1939Config {
        bitrate_kbit: bitrate_kbit as u32,
        nodes,
        broadcasts,
        tools,
    })
}

fn collect_reply_refs(reply: &Reply, out: &mut Vec<String>) {
    match reply {
        Reply::Signal { signal, .. } => out.push(signal.clone()),
        Reply::Fields { fields, .. } => {
            for f in fields {
                if let FieldSource::Signal(name) = &f.source {
                    out.push(name.clone());
                }
            }
        }
        Reply::Sequence { replies, .. } => {
            for r in replies {
                collect_reply_refs(r, out);
            }
        }
        _ => {}
    }
}

const SCHEDULE_BUILTINS: &[&str] = &[
    "speed",
    "rpm",
    "fuel_rate",
    "maf",
    "fuel_level",
    "odometer",
    "distance_km",
    "engine_running",
];

const BUILTINS: &[&str] = &[
    "time",
    "elapsed",
    "starts",
    "height",
    "load_abs",
    "pedal_rel",
    "baro",
    "ambient",
    "radiator",
    "purge",
    "fuel_mass",
    "exhaust_flow",
    "torque_friction",
    "phase",
    "running",
    "run_time",
    "rpm",
    "speed",
    "distance_km",
    "gear",
    "gear_ratio",
    "load",
    "throttle",
    "throttle_abs",
    "throttle_rel",
    "throttle_cmd",
    "pedal_d",
    "pedal_e",
    "map",
    "maf",
    "fuel_rate",
    "timing",
    "iat",
    "coolant",
    "oil",
    "oil_level",
    "cat_temp",
    "rail",
    "stft",
    "ltft",
    "o2up",
    "o2down",
    "lambda",
    "fuel_status",
    "battery",
    "fuel_level",
    "litres_used",
    "odometer",
    "torque_demand",
    "torque_actual",
    "truck.running",
    "truck.run_time",
    "truck.speed",
    "truck.rpm",
    "truck.braking",
    "truck.gear",
    "truck.coolant",
    "truck.brake",
    "truck.torque",
    "truck.load",
    "truck.pedal",
    "truck.fuel_rate",
    "truck.boost",
    "truck.oil",
    "truck.gearbox",
    "truck.exhaust",
    "truck.volts",
    "truck.distance_km",
    "truck.revolutions",
];

const EVENT_KEYS: &[&str] = &[
    "at_s",
    "at_request",
    "chance_per_request",
    "rate_per_minute",
    "cooldown_s",
    "max_times",
    "after_s",
    "before_s",
    "when",
    "disconnect",
    "cable_off",
    "dtc",
    "silence",
    "delay",
    "set_signal",
    "raw_line",
];
const EVENT_ACTIONS: &[&str] = &[
    "disconnect",
    "cable_off",
    "dtc",
    "silence",
    "delay",
    "set_signal",
    "raw_line",
];

/// Largest adapter delay an event may set, in milliseconds (one hour).
pub(super) const MAX_DELAY_MS: f64 = 3_600_000.0;

/// A seconds field of an event action: finite and not negative.
fn event_seconds(map: &Map<String, Value>, key: &str, path: &str, p: &mut Problems) -> Option<f64> {
    let v = req_number(map, key, path, p)?;
    if v < 0.0 {
        p.repairable(
            &format!("{path}.{key}"),
            format!("{key} must not be negative, found {v}"),
            "use 0",
        );
        return Some(0.0);
    }
    Some(v)
}

/// The optional "unit" of an event action.
fn event_unit(map: &Map<String, Value>, path: &str, p: &mut Problems) -> Option<String> {
    req_string(map, "unit", path, p)
}

fn parse_pack_formula_str(
    text: &str,
    path: &str,
    p: &mut Problems,
) -> Option<caruspex_equation::TorqueEquation> {
    let eq = caruspex_equation::TorqueEquation::new_for_pack(text);
    if !eq.ok() {
        p.fatal(path, format!("invalid formula: {}", eq.error()));
        return None;
    }
    if eq.has_disallowed_pack_refs() {
        p.fatal(
            path,
            "pack formulas cannot read vehicle bytes, [pid], BARO() or car{...}",
        );
        return None;
    }
    Some(eq)
}

fn parse_event_seconds_or_formula(
    map: &Map<String, Value>,
    key: &str,
    path: &str,
    p: &mut Problems,
) -> Option<ValueOrFormula> {
    let fpath = format!("{path}.{key}");
    if let Some(Value::String(text)) = map.get(key) {
        return parse_pack_formula_str(text, &fpath, p).map(ValueOrFormula::Formula);
    }
    event_seconds(map, key, path, p).map(ValueOrFormula::Fixed)
}

fn parse_event(v: &Value, index: usize, p: &mut Problems) -> Option<Event> {
    let path = format!("events[{index}]");
    let before = p.list.len();
    let event = parse_event_inner(v, &path, p);
    if event.is_none() {
        for problem in p.list.iter_mut().skip(before) {
            if problem.repair.is_none() {
                problem.repair = Some("drop the event".to_string());
            }
        }
    }
    event
}

fn parse_event_inner(v: &Value, path: &str, p: &mut Problems) -> Option<Event> {
    let map = object(v, path, p)?;
    known_keys(map, EVENT_KEYS, path, p);
    let mut triggers = Vec::new();
    if let Some(v) = map.get("at_s") {
        let ap = format!("{path}.at_s");
        if let Some(text) = v.as_str() {
            let eq = parse_pack_formula_str(text, &ap, p)?;
            triggers.push(Trigger::AtS(ValueOrFormula::Formula(eq)));
        } else {
            match number(v, &ap, p) {
                Some(t) if t < 0.0 => {
                    p.repairable(
                        &ap,
                        format!("at_s must not be negative, found {t}"),
                        "fire the event at the start",
                    );
                    triggers.push(Trigger::AtS(ValueOrFormula::Fixed(0.0)));
                }
                Some(t) => triggers.push(Trigger::AtS(ValueOrFormula::Fixed(t))),
                None => {
                    p.soften_last("drop the event");
                    return None;
                }
            }
        }
    }
    if let Some(v) = map.get("at_request") {
        let at = &format!("{path}.at_request");
        match number(v, at, p) {
            Some(n) if n < 0.0 || n.fract() != 0.0 || n > u64::MAX as f64 => {
                p.repairable(
                    at,
                    format!("at_request must be a whole number that is not negative, found {n}"),
                    "use the nearest whole number that is not negative",
                );
                triggers.push(Trigger::AtRequest(n.max(0.0).round() as u64));
            }
            Some(n) => triggers.push(Trigger::AtRequest(n as u64)),
            None => {
                p.soften_last("drop the event");
                return None;
            }
        }
    }
    if let Some(v) = map.get("chance_per_request") {
        let cpath = format!("{path}.chance_per_request");
        match number(v, &cpath, p) {
            Some(prob) if !(0.0..=1.0).contains(&prob) => {
                p.repairable(
                    &cpath,
                    format!("chance_per_request must be between 0 and 1, found {prob}"),
                    "clamp chance_per_request to 0..1",
                );
                triggers.push(Trigger::ChancePerRequest(prob.clamp(0.0, 1.0)));
            }
            Some(prob) => triggers.push(Trigger::ChancePerRequest(prob)),
            None => {
                p.soften_last("drop the event");
                return None;
            }
        }
    }
    if let Some(v) = map.get("rate_per_minute") {
        let rpath = format!("{path}.rate_per_minute");
        match number(v, &rpath, p) {
            Some(rate) if rate < 0.0 => {
                p.repairable(
                    &rpath,
                    format!("rate_per_minute must not be negative, found {rate}"),
                    "use 0",
                );
                triggers.push(Trigger::RatePerMinute(0.0));
            }
            Some(rate) => triggers.push(Trigger::RatePerMinute(rate)),
            None => {
                p.soften_last("drop the event");
                return None;
            }
        }
    }
    if triggers.len() != 1 {
        p.fatal(
            path,
            format!(
                "an event needs exactly one trigger (at_s, at_request, chance_per_request or rate_per_minute), found {}",
                triggers.len()
            ),
        );
        return None;
    }
    let trigger = triggers.remove(0);
    let probabilistic = matches!(
        trigger,
        Trigger::ChancePerRequest(_) | Trigger::RatePerMinute(_)
    );
    let has_limits = ["cooldown_s", "max_times", "after_s", "before_s"]
        .iter()
        .any(|k| map.contains_key(*k));
    let (cooldown_s, max_times, after_s, before_s) = if has_limits && !probabilistic {
        p.repairable(
            path,
            "cooldown_s, max_times, after_s and before_s are only for probabilistic triggers",
            "ignore the limits",
        );
        (0.0, None, f64::NEG_INFINITY, f64::INFINITY)
    } else {
        let cooldown_s = match map.get("cooldown_s") {
            None => 0.0,
            Some(v) => match number(v, &format!("{path}.cooldown_s"), p) {
                Some(c) if c < 0.0 => {
                    p.repairable(
                        &format!("{path}.cooldown_s"),
                        format!("cooldown_s must not be negative, found {c}"),
                        "use 0",
                    );
                    0.0
                }
                Some(c) => c,
                None => {
                    p.soften_last("use 0");
                    0.0
                }
            },
        };
        let max_times = match map.get("max_times") {
            None => None,
            Some(v) => match number(v, &format!("{path}.max_times"), p) {
                Some(n) if n >= 1.0 && n.fract() == 0.0 && n <= u32::MAX as f64 => Some(n as u32),
                Some(n) => {
                    p.repairable(
                        &format!("{path}.max_times"),
                        format!("max_times must be a positive integer, found {n}"),
                        "ignore max_times",
                    );
                    None
                }
                None => {
                    p.soften_last("ignore max_times");
                    None
                }
            },
        };
        let mut after_s = match map.get("after_s") {
            None => f64::NEG_INFINITY,
            Some(v) => match number(v, &format!("{path}.after_s"), p) {
                Some(a) => a,
                None => {
                    p.soften_last("ignore after_s");
                    f64::NEG_INFINITY
                }
            },
        };
        let mut before_s = match map.get("before_s") {
            None => f64::INFINITY,
            Some(v) => match number(v, &format!("{path}.before_s"), p) {
                Some(b) => b,
                None => {
                    p.soften_last("ignore before_s");
                    f64::INFINITY
                }
            },
        };
        if before_s <= after_s {
            p.repairable(
                path,
                format!("before_s ({before_s}) must be after after_s ({after_s})"),
                "ignore the time window",
            );
            after_s = f64::NEG_INFINITY;
            before_s = f64::INFINITY;
        }
        (cooldown_s, max_times, after_s, before_s)
    };

    let when = match map.get("when") {
        None => None,
        Some(v) => {
            let wpath = format!("{path}.when");
            let Some(text) = v.as_str() else {
                p.fatal(
                    &wpath,
                    format!("when must be a formula string, found {}", kind(v)),
                );
                return None;
            };
            Some(parse_pack_formula_str(text, &wpath, p)?)
        }
    };

    let actions: Vec<&str> = EVENT_ACTIONS
        .iter()
        .copied()
        .filter(|k| map.contains_key(*k))
        .collect();
    if actions.len() != 1 {
        p.fatal(
            path,
            format!(
                "an event needs exactly one action ({}), found {}",
                EVENT_ACTIONS.join(", "),
                actions.len()
            ),
        );
        return None;
    }
    let key = actions[0];
    let apath = format!("{path}.{key}");
    let value = map.get(key)?;
    let action = match key {
        "disconnect" => {
            let dm = object(value, &apath, p)?;
            known_keys(dm, &["seconds"], &apath, p);
            Action::Disconnect {
                seconds: parse_event_seconds_or_formula(dm, "seconds", &apath, p)?,
            }
        }
        "cable_off" => {
            if !opt_bool_value(value, true, &apath, p) {
                p.repairable(&apath, "cable_off is false", "drop the event");
                return None;
            }
            Action::CableOff
        }
        "dtc" => {
            let dm = object(value, &apath, p)?;
            known_keys(
                dm,
                &["unit", "add_stored", "add_pending", "remove"],
                &apath,
                p,
            );
            let unit = event_unit(dm, &apath, p)?;
            let mut code = |key: &str| -> Option<String> {
                dm.get(key)
                    .and_then(|v| parse_dtc_code(v, &format!("{apath}.{key}"), p))
            };
            let add_stored = code("add_stored");
            let add_pending = code("add_pending");
            let remove = code("remove");
            if add_stored.is_none() && add_pending.is_none() && remove.is_none() {
                p.repairable(
                    &apath,
                    "dtc changes no code (add_stored, add_pending or remove)",
                    "drop the event",
                );
                return None;
            }
            Action::Dtc {
                unit,
                add_stored,
                add_pending,
                remove,
            }
        }
        "silence" => {
            let sm = object(value, &apath, p)?;
            known_keys(sm, &["unit", "seconds"], &apath, p);
            Action::Silence {
                unit: event_unit(sm, &apath, p)?,
                seconds: parse_event_seconds_or_formula(sm, "seconds", &apath, p)?,
            }
        }
        "delay" => {
            let dm = object(value, &apath, p)?;
            known_keys(dm, &["unit", "ms"], &apath, p);
            let unit = event_unit(dm, &apath, p)?;
            let ms = if let Some(Value::String(text)) = dm.get("ms") {
                ValueOrFormula::Formula(parse_pack_formula_str(text, &format!("{apath}.ms"), p)?)
            } else {
                let mut v = req_number(dm, "ms", &apath, p)?;
                if v < 0.0 {
                    p.repairable(
                        &format!("{apath}.ms"),
                        format!("ms must not be negative, found {v}"),
                        "use 0",
                    );
                    v = 0.0;
                } else if v > MAX_DELAY_MS {
                    p.repairable(
                        &format!("{apath}.ms"),
                        format!("ms must not be greater than {MAX_DELAY_MS}, found {v}"),
                        format!("use {MAX_DELAY_MS}"),
                    );
                    v = MAX_DELAY_MS;
                }
                ValueOrFormula::Fixed(v)
            };
            Action::Delay { unit, ms }
        }
        "set_signal" => {
            let sm = object(value, &apath, p)?;
            known_keys(sm, &["signal", "value"], &apath, p);
            let val = if let Some(Value::String(text)) = sm.get("value") {
                ValueOrFormula::Formula(parse_pack_formula_str(text, &format!("{apath}.value"), p)?)
            } else {
                ValueOrFormula::Fixed(req_number(sm, "value", &apath, p)?)
            };
            Action::SetSignal {
                signal: req_string(sm, "signal", &apath, p)?,
                value: val,
            }
        }
        _ => {
            let Some(line) = value.as_str() else {
                p.fatal(
                    &apath,
                    format!("raw_line must be a string, found {}", kind(value)),
                );
                return None;
            };
            Action::RawLine(line.to_string())
        }
    };
    Some(Event {
        trigger,
        when,
        action,
        cooldown_s,
        max_times,
        after_s,
        before_s,
    })
}

/// A boolean that is written directly, not as a field.
fn opt_bool_value(v: &Value, default: bool, path: &str, p: &mut Problems) -> bool {
    match v {
        Value::Bool(b) => *b,
        other => {
            p.repairable(
                path,
                format!("expected true or false, found {}", kind(other)),
                format!("use {default}"),
            );
            default
        }
    }
}

/// Every built-in name inside a signal, however deep it is nested.
fn collect_builtins<'a>(signal: &'a Signal, out: &mut Vec<&'a str>) {
    let mut part = |s: &'a SignalOrName| {
        if let SignalOrName::Signal(s) = s {
            collect_builtins(s, out);
        }
    };
    match signal {
        Signal::Builtin(name) => out.push(name.strip_prefix("drive_cycle.").unwrap_or(name)),
        Signal::Chain { base, .. } => collect_builtins(base, out),
        Signal::Steps {
            base: Some(base), ..
        } => part(base),
        Signal::If {
            then, otherwise, ..
        } => {
            part(then);
            part(otherwise);
        }
        Signal::Math { args, .. } => args.iter().for_each(part),
        _ => {}
    }
}

fn check_builtins(signal: &Signal, has_schedule: bool, path: &str, p: &mut Problems) {
    let mut names = Vec::new();
    collect_builtins(signal, &mut names);
    for builtin in names {
        if let Some(key) = builtin.strip_prefix("schedule.") {
            if !SCHEDULE_BUILTINS.contains(&key) {
                p.fatal(path, format!("unknown schedule builtin \"{builtin}\""));
            } else if !has_schedule {
                p.fatal(
                    path,
                    format!("signal uses \"{builtin}\" but pack has no \"fuel_schedule\""),
                );
            }
        } else if !BUILTINS.contains(&builtin) {
            p.fatal(path, format!("unknown builtin \"{builtin}\""));
        }
    }
}

/// A formula signal, or a chain whose base is one, is worked out once per
/// simulation step and then read from the stored value. A reference to it
/// therefore costs one evaluation and does not continue a chain.
fn stored_formula_signal(signal: &Signal) -> bool {
    match signal {
        Signal::Formula(_) => true,
        Signal::Chain { base, stages, .. } => {
            stored_formula_signal(base) || stages.iter().any(PackChainStage::uses_state_or_random)
        }
        _ => false,
    }
}

/// The most signals that one read of a signal may work out.
const MAX_SIGNAL_COST: u64 = 4096;

/// The first signal whose value takes more than `limit` evaluations. A signal
/// that is read twice is worked out twice, so the cost can double with every
/// level. The graph must have no cycle and no chain that is too deep.
fn find_costly_signal<'a>(
    signals: &'a BTreeMap<String, Signal>,
    units: &[Unit],
    limit: u64,
) -> Option<&'a str> {
    fn cost<'a>(
        name: &'a str,
        signals: &'a BTreeMap<String, Signal>,
        units: &[Unit],
        known: &mut BTreeMap<&'a str, u64>,
    ) -> u64 {
        if let Some(c) = known.get(name) {
            return *c;
        }
        let mut refs = Vec::new();
        if let Some(signal) = signals.get(name) {
            collect_signal_refs(signal, units, &mut refs);
        }
        let mut total = 1u64;
        for r in &refs {
            if let Some((key, signal)) = signals.get_key_value(r) {
                if stored_formula_signal(signal) {
                    // Stored once per step: reading it costs one, not its own graph.
                    total = total.saturating_add(1);
                } else {
                    total = total.saturating_add(cost(key, signals, units, known));
                }
            }
        }
        known.insert(name, total);
        total
    }
    let mut known = BTreeMap::new();
    signals
        .keys()
        .map(String::as_str)
        .find(|name| cost(name, signals, units, &mut known) > limit)
}

/// What keeps the signals from being worked out in a short time: a cycle, a
/// chain that is too deep, or signals that read each other too often.
pub(super) fn signal_graph_problem(
    signals: &BTreeMap<String, Signal>,
    units: &[Unit],
    events: &[Event],
) -> Option<String> {
    if let Some(cycle) = find_signal_cycle(signals, units, events) {
        return Some(format!("signals form a cycle: {cycle}"));
    }
    let depth = super::signal::MAX_SIGNAL_DEPTH;
    if let Some(chain) = find_deep_signal_chain(signals, units, depth) {
        return Some(format!(
            "signals form a chain of more than {depth} named signals: {chain}"
        ));
    }
    find_costly_signal(signals, units, MAX_SIGNAL_COST).map(|name| {
        format!("signal \"{name}\" takes more than {MAX_SIGNAL_COST} evaluations for one value")
    })
}

/// A node of the pack dependency graph: a named signal, or an event that
/// sets a signal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PackNode {
    Signal(String),
    Event(usize),
}

impl PackNode {
    fn label(&self) -> String {
        match self {
            Self::Signal(name) => name.clone(),
            Self::Event(index) => format!("events[{index}]"),
        }
    }
}

fn formula_current_refs(eq: &caruspex_equation::TorqueEquation, out: &mut Vec<String>) {
    out.extend(eq.pack_signal_refs().0);
}

fn event_reads(event: &Event) -> Vec<String> {
    let mut refs = Vec::new();
    if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &event.trigger {
        formula_current_refs(eq, &mut refs);
    }
    if let Some(eq) = &event.when {
        formula_current_refs(eq, &mut refs);
    }
    let value = match &event.action {
        Action::Disconnect { seconds }
        | Action::Silence { seconds, .. }
        | Action::Delay { ms: seconds, .. } => Some(seconds),
        Action::SetSignal { value, .. } => Some(value),
        Action::CableOff | Action::Dtc { .. } | Action::RawLine(_) => None,
    };
    if let Some(ValueOrFormula::Formula(eq)) = value {
        formula_current_refs(eq, &mut refs);
    }
    refs
}

/// Finds a cycle among named signals and events that set signals.
/// A read inside FEEDBACK is the previous step, so it is not an edge.
/// The walk is iterative and visits each node once.
fn find_signal_cycle(
    signals: &BTreeMap<String, Signal>,
    units: &[Unit],
    events: &[Event],
) -> Option<String> {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        Visiting,
        Done,
    }
    let mut writers: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, event) in events.iter().enumerate() {
        if let Action::SetSignal { signal, .. } = &event.action {
            writers.entry(signal.clone()).or_default().push(index);
        }
    }
    let next_of = |node: &PackNode| -> Vec<PackNode> {
        let mut out = Vec::new();
        match node {
            PackNode::Signal(name) => {
                let mut refs = Vec::new();
                if let Some(signal) = signals.get(name) {
                    collect_signal_refs(signal, units, &mut refs);
                }
                for r in refs {
                    if signals.contains_key(&r) {
                        out.push(PackNode::Signal(r));
                    }
                }
                if let Some(list) = writers.get(name) {
                    out.extend(list.iter().copied().map(PackNode::Event));
                }
            }
            PackNode::Event(index) => {
                for r in event_reads(&events[*index]) {
                    if signals.contains_key(&r) {
                        out.push(PackNode::Signal(r));
                    }
                }
            }
        }
        out
    };
    let mut state: BTreeMap<PackNode, State> = BTreeMap::new();
    let mut next_cache: BTreeMap<PackNode, Vec<PackNode>> = BTreeMap::new();
    let starts = signals
        .keys()
        .cloned()
        .map(PackNode::Signal)
        .chain((0..events.len()).map(PackNode::Event));
    for start in starts {
        if state.get(&start) == Some(&State::Done) {
            continue;
        }
        let mut stack: Vec<(PackNode, usize)> = vec![(start.clone(), 0)];
        let mut path: Vec<PackNode> = vec![start.clone()];
        state.insert(start, State::Visiting);
        while let Some((node, next)) = stack.last_mut() {
            let refs = next_cache
                .entry(node.clone())
                .or_insert_with(|| next_of(node));
            if *next >= refs.len() {
                state.insert(node.clone(), State::Done);
                stack.pop();
                path.pop();
                continue;
            }
            let target = refs[*next].clone();
            *next += 1;
            match state.get(&target) {
                Some(State::Done) => {}
                Some(State::Visiting) => {
                    let from = path.iter().position(|seen| seen == &target).unwrap_or(0);
                    let mut cycle: Vec<String> = path[from..].iter().map(PackNode::label).collect();
                    cycle.push(target.label());
                    return Some(cycle.join(" -> "));
                }
                None => {
                    state.insert(target.clone(), State::Visiting);
                    stack.push((target.clone(), 0));
                    path.push(target);
                }
            }
        }
    }
    None
}

/// Finds a chain of named signals that is longer than `limit` named
/// signals, and returns it as a path. The walk is iterative and keeps the
/// longest chain that starts at each signal, so it runs in linear time on
/// long chains and on graphs with shared parts. The graph must have no
/// cycle.
fn find_deep_signal_chain(
    signals: &BTreeMap<String, Signal>,
    units: &[Unit],
    limit: usize,
) -> Option<String> {
    // name -> (length of the longest chain starting there, the next signal on it)
    let mut longest: BTreeMap<&str, (usize, Option<&str>)> = BTreeMap::new();
    for start in signals.keys() {
        if longest.contains_key(start.as_str()) {
            continue;
        }
        let mut stack: Vec<(&str, Vec<&str>, usize)> = Vec::new();
        let refs_of = |name: &str| -> Vec<&str> {
            let mut refs = Vec::new();
            if let Some(signal) = signals.get(name) {
                collect_signal_refs(signal, units, &mut refs);
            }
            refs.iter()
                .filter_map(|target| {
                    signals
                        .get_key_value(target.as_str())
                        .map(|(k, _)| k.as_str())
                })
                .collect()
        };
        stack.push((start.as_str(), refs_of(start), 0));
        while let Some((name, refs, next)) = stack.last_mut() {
            if *next < refs.len() {
                let target = refs[*next];
                *next += 1;
                let stored = signals.get(target).is_some_and(stored_formula_signal);
                if !stored && !longest.contains_key(target) {
                    stack.push((target, refs_of(target), 0));
                }
                continue;
            }
            let name = *name;
            let mut best = (1usize, None);
            for target in refs {
                let stored = signals.get(*target).is_some_and(stored_formula_signal);
                let len = if stored {
                    1
                } else {
                    longest.get(target).map(|(len, _)| *len).unwrap_or(1)
                };
                if len + 1 > best.0 {
                    // A stored formula signal ends the chain: do not follow it.
                    best = (len + 1, if stored { None } else { Some(*target) });
                }
            }
            longest.insert(name, best);
            stack.pop();
        }
    }
    let (start, (len, _)) = longest
        .iter()
        .filter(|(_, (len, _))| *len > limit)
        .max_by_key(|(_, (len, _))| *len)?;
    let mut path = vec![*start];
    let mut next = longest[*start].1;
    while let Some(name) = next {
        path.push(name);
        if path.len() > *len {
            break;
        }
        next = longest[name].1;
    }
    Some(path.join(" -> "))
}

/// Finds duplicate keys in JSON objects, which serde_json otherwise keeps
/// silently (the last one wins). The scan is iterative. The text is valid
/// JSON when this runs.
fn duplicate_keys(text: &str, p: &mut Problems) {
    struct Frame {
        keys: BTreeSet<String>,
        path: String,
        object: bool,
        index: usize,
        key: Option<String>,
        /// The next string in an object is a key.
        expect_key: bool,
    }
    let bytes = text.as_bytes();
    let mut stack: Vec<Frame> = Vec::new();
    let mut i = 0;
    let child_path = |stack: &Vec<Frame>| -> String {
        match stack.last() {
            None => "pack".to_string(),
            Some(f) if f.object => format!("{}.{}", f.path, f.key.clone().unwrap_or_default()),
            Some(f) => format!("{}[{}]", f.path, f.index),
        }
    };
    let value_done = |stack: &mut Vec<Frame>| {
        if let Some(f) = stack.last_mut()
            && !f.object
        {
            f.index += 1;
        }
    };
    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'[' => {
                let path = child_path(&stack);
                let object = bytes[i] == b'{';
                stack.push(Frame {
                    keys: BTreeSet::new(),
                    path,
                    object,
                    index: 0,
                    key: None,
                    expect_key: object,
                });
                i += 1;
            }
            b'}' | b']' => {
                stack.pop();
                value_done(&mut stack);
                i += 1;
            }
            b',' => {
                if let Some(f) = stack.last_mut()
                    && f.object
                {
                    f.expect_key = true;
                }
                i += 1;
            }
            b'"' => {
                let start = i + 1;
                let mut j = start;
                while j < bytes.len() {
                    match bytes[j] {
                        b'\\' => j += 2,
                        b'"' => break,
                        _ => j += 1,
                    }
                }
                let raw = text.get(start..j).unwrap_or("");
                let s = serde_json::from_str::<String>(&format!("\"{raw}\""))
                    .unwrap_or_else(|_| raw.to_string());
                i = j + 1;
                let is_key = stack.last().is_some_and(|f| f.object && f.expect_key);
                if is_key {
                    if let Some(f) = stack.last_mut() {
                        if !f.keys.insert(s.clone()) {
                            p.repairable(
                                &format!("{}.{s}", f.path),
                                format!("duplicate key \"{s}\""),
                                "use the last value",
                            );
                        }
                        f.key = Some(s);
                        f.expect_key = false;
                    }
                } else {
                    value_done(&mut stack);
                }
            }
            c if c.is_ascii_whitespace() || c == b':' => i += 1,
            _ => {
                while i < bytes.len()
                    && !matches!(bytes[i], b',' | b']' | b'}' | b' ' | b'\t' | b'\r' | b'\n')
                {
                    i += 1;
                }
                value_done(&mut stack);
            }
        }
    }
}

fn vin_char_ok(c: char) -> bool {
    c.is_ascii_digit() || (c.is_ascii_uppercase() && !matches!(c, 'I' | 'O' | 'Q'))
}

fn parse_nonneg(
    map: &Map<String, Value>,
    key: &str,
    default: f64,
    path: &str,
    p: &mut Problems,
) -> f64 {
    match opt_number(map, key, path, p) {
        Some(v) if v >= 0.0 => v,
        Some(v) => {
            p.fatal(
                &format!("{path}.{key}"),
                format!("{key} must be >= 0, found {v}"),
            );
            default
        }
        None => default,
    }
}

/// Reads a lower and an upper bound. An upper one that is not given is never
/// below the lower one; one that is given must not be.
fn parse_bounds(
    map: &Map<String, Value>,
    keys: (&str, &str),
    defaults: (f64, f64),
    path: &str,
    p: &mut Problems,
) -> (f64, f64) {
    let low = parse_nonneg(map, keys.0, defaults.0, path, p);
    let high = parse_nonneg(map, keys.1, defaults.1.max(low), path, p);
    if high < low {
        p.fatal(
            &format!("{path}.{}", keys.1),
            format!("{} ({high}) must be >= {} ({low})", keys.1, keys.0),
        );
        return (low, low);
    }
    (low, high)
}

/// Every leg of a drive becomes phases in memory, and packs come from files.
const MAX_LEGS: f64 = 100.0;

/// [`parse_nonneg`] for a number of legs, at most [`MAX_LEGS`].
fn check_legs(value: f64, key: &str, path: &str, p: &mut Problems) -> f64 {
    if value > MAX_LEGS {
        p.fatal(
            &format!("{path}.{key}"),
            format!("{key} must be <= {MAX_LEGS}, found {value}"),
        );
    }
    value.min(MAX_LEGS).round()
}

fn parse_fuel_schedule(v: &Value, path: &str, p: &mut Problems) -> Option<FuelScheduleConfig> {
    let Some(map) = v.as_object() else {
        p.fatal(path, format!("expected an object, found {}", kind(v)));
        return None;
    };
    known_keys(map, &["vehicle", "driving", "fills", "noise"], path, p);

    // vehicle (required)
    let vehicle = match map.get("vehicle").and_then(|x| x.as_object()) {
        None => {
            p.fatal(path, "missing \"vehicle\" object");
            return None;
        }
        Some(vm) => {
            let vp = format!("{path}.vehicle");
            known_keys(
                vm,
                &[
                    "tank_litres",
                    "max_overfill_litres",
                    "initial_level_pct",
                    "initial_odometer_km",
                    "base_l_per_100km",
                    "sender_curve",
                ],
                &vp,
                p,
            );
            let tank_litres = match req_number(vm, "tank_litres", &vp, p) {
                Some(v) if v > 0.0 => v,
                Some(v) => {
                    p.fatal(
                        &format!("{vp}.tank_litres"),
                        format!("tank_litres must be > 0, found {v}"),
                    );
                    60.0
                }
                None => 60.0,
            };
            let max_overfill_litres = match opt_number(vm, "max_overfill_litres", &vp, p) {
                Some(v) if v >= tank_litres => v,
                Some(v) => {
                    p.fatal(
                        &format!("{vp}.max_overfill_litres"),
                        format!("max_overfill_litres ({v}) must be >= tank_litres ({tank_litres})"),
                    );
                    tank_litres
                }
                None => tank_litres,
            };
            let initial_level_pct = match opt_number(vm, "initial_level_pct", &vp, p) {
                Some(v) if (0.0..=100.0).contains(&v) => v,
                Some(v) => {
                    p.fatal(
                        &format!("{vp}.initial_level_pct"),
                        format!("initial_level_pct must be in 0..=100, found {v}"),
                    );
                    80.0
                }
                None => 80.0,
            };
            let initial_odometer_km = parse_nonneg(vm, "initial_odometer_km", 100_000.0, &vp, p);
            let base_l_per_100km = match req_number(vm, "base_l_per_100km", &vp, p) {
                Some(v) if v > 0.0 => v,
                Some(v) => {
                    p.fatal(
                        &format!("{vp}.base_l_per_100km"),
                        format!("base_l_per_100km must be > 0, found {v}"),
                    );
                    10.0
                }
                None => 10.0,
            };
            let sender_curve = match vm.get("sender_curve") {
                Some(cv) => parse_points(cv, &format!("{vp}.sender_curve"), p).unwrap_or_default(),
                None => {
                    p.fatal(&vp, "missing \"sender_curve\"");
                    Vec::new()
                }
            };
            VehicleFuelProfile {
                tank_litres,
                max_overfill_litres,
                initial_level_pct,
                initial_odometer_km,
                base_l_per_100km,
                sender_curve,
            }
        }
    };

    // driving (optional)
    let mut driving = DrivingProfile::default();
    if let Some(dv) = map.get("driving") {
        let dp = format!("{path}.driving");
        match dv.as_object() {
            None => p.fatal(&dp, format!("expected an object, found {}", kind(dv))),
            Some(dm) => {
                known_keys(
                    dm,
                    &[
                        "classes",
                        "gap_min_s",
                        "gap_max_s",
                        "chain_gap_min_s",
                        "chain_gap_max_s",
                    ],
                    &dp,
                    p,
                );
                (driving.gap_min_s, driving.gap_max_s) = parse_bounds(
                    dm,
                    ("gap_min_s", "gap_max_s"),
                    (driving.gap_min_s, driving.gap_max_s),
                    &dp,
                    p,
                );
                (driving.chain_gap_min_s, driving.chain_gap_max_s) = parse_bounds(
                    dm,
                    ("chain_gap_min_s", "chain_gap_max_s"),
                    (driving.chain_gap_min_s, driving.chain_gap_max_s),
                    &dp,
                    p,
                );
                if let Some(cv) = dm.get("classes") {
                    match cv.as_array() {
                        None => p.fatal(
                            &format!("{dp}.classes"),
                            format!("expected an array, found {}", kind(cv)),
                        ),
                        Some(arr) => {
                            let mut classes = Vec::new();
                            for (i, item) in arr.iter().enumerate() {
                                let cp = format!("{dp}.classes[{i}]");
                                let Some(cm) = item.as_object() else {
                                    p.fatal(
                                        &cp,
                                        format!("expected an object, found {}", kind(item)),
                                    );
                                    continue;
                                };
                                known_keys(
                                    cm,
                                    &[
                                        "name",
                                        "min_km",
                                        "max_km",
                                        "min_cruise_kmh",
                                        "max_cruise_kmh",
                                        "min_legs",
                                        "max_legs",
                                        "weight",
                                        "chain_chance",
                                        "max_chain_legs",
                                        "allow_consumption_step",
                                    ],
                                    &cp,
                                    p,
                                );
                                let name = req_string(cm, "name", &cp, p).unwrap_or_default();
                                let (min_km, max_km) =
                                    parse_bounds(cm, ("min_km", "max_km"), (2.0, 5.0), &cp, p);
                                let (min_cruise_kmh, max_cruise_kmh) = parse_bounds(
                                    cm,
                                    ("min_cruise_kmh", "max_cruise_kmh"),
                                    (40.0, 60.0),
                                    &cp,
                                    p,
                                );
                                let (min_legs, max_legs) =
                                    parse_bounds(cm, ("min_legs", "max_legs"), (2.0, 2.0), &cp, p);
                                let min_legs = check_legs(min_legs, "min_legs", &cp, p) as usize;
                                let max_legs = check_legs(max_legs, "max_legs", &cp, p) as usize;
                                let weight = parse_nonneg(cm, "weight", 1.0, &cp, p);
                                let chain_chance =
                                    parse_nonneg(cm, "chain_chance", 0.0, &cp, p).min(1.0);
                                let max_chain_legs =
                                    parse_nonneg(cm, "max_chain_legs", 0.0, &cp, p);
                                let max_chain_legs =
                                    check_legs(max_chain_legs, "max_chain_legs", &cp, p) as u32;
                                let allow_consumption_step =
                                    opt_bool(cm, "allow_consumption_step", true, &cp, p);
                                classes.push(DriveClassSpec {
                                    name,
                                    min_km,
                                    max_km,
                                    min_cruise_kmh,
                                    max_cruise_kmh,
                                    min_legs: min_legs.max(1),
                                    max_legs: max_legs.max(min_legs.max(1)),
                                    weight,
                                    chain_chance,
                                    max_chain_legs,
                                    allow_consumption_step,
                                });
                            }
                            if classes.is_empty() {
                                p.fatal(&format!("{dp}.classes"), "classes must not be empty");
                            } else {
                                driving.classes = classes;
                            }
                        }
                    }
                }
            }
        }
    }

    // fills (optional)
    let mut fills = FillProfile::default();
    if let Some(fv) = map.get("fills") {
        let fp = format!("{path}.fills");
        match fv.as_object() {
            None => p.fatal(&fp, format!("expected an object, found {}", kind(fv))),
            Some(fm) => {
                known_keys(
                    fm,
                    &[
                        "top_off_high",
                        "mid_to_full",
                        "low_to_full",
                        "low_splash",
                        "emergency_few_gal",
                        "low_threshold_pct",
                        "mid_threshold_pct",
                        "high_threshold_pct",
                        "emergency_min_litres",
                        "emergency_max_litres",
                        "overfill_chance",
                    ],
                    &fp,
                    p,
                );
                fills.top_off_high = parse_nonneg(fm, "top_off_high", fills.top_off_high, &fp, p);
                fills.mid_to_full = parse_nonneg(fm, "mid_to_full", fills.mid_to_full, &fp, p);
                fills.low_to_full = parse_nonneg(fm, "low_to_full", fills.low_to_full, &fp, p);
                fills.low_splash = parse_nonneg(fm, "low_splash", fills.low_splash, &fp, p);
                fills.emergency_few_gal =
                    parse_nonneg(fm, "emergency_few_gal", fills.emergency_few_gal, &fp, p);
                fills.low_threshold_pct =
                    parse_nonneg(fm, "low_threshold_pct", fills.low_threshold_pct, &fp, p);
                fills.mid_threshold_pct =
                    parse_nonneg(fm, "mid_threshold_pct", fills.mid_threshold_pct, &fp, p);
                fills.high_threshold_pct =
                    parse_nonneg(fm, "high_threshold_pct", fills.high_threshold_pct, &fp, p);
                (fills.emergency_min_litres, fills.emergency_max_litres) = parse_bounds(
                    fm,
                    ("emergency_min_litres", "emergency_max_litres"),
                    (fills.emergency_min_litres, fills.emergency_max_litres),
                    &fp,
                    p,
                );
                fills.overfill_chance =
                    parse_nonneg(fm, "overfill_chance", fills.overfill_chance, &fp, p).min(1.0);
            }
        }
    }

    // noise (optional)
    let mut noise = NoiseKnobs::realistic();
    if let Some(nv) = map.get("noise") {
        let np = format!("{path}.noise");
        match nv.as_object() {
            None => p.fatal(&np, format!("expected an object, found {}", kind(nv))),
            Some(nm) => {
                known_keys(
                    nm,
                    &[
                        "preset",
                        "sensor_noise",
                        "slosh",
                        "slope",
                        "gap_consumption",
                        "partial_fills",
                        "consumption_variation",
                    ],
                    &np,
                    p,
                );
                if let Some(pv) = nm.get("preset") {
                    match pv.as_str() {
                        Some("clean") => noise = NoiseKnobs::clean(),
                        Some("realistic") => noise = NoiseKnobs::realistic(),
                        Some("harsh") => noise = NoiseKnobs::harsh(),
                        Some(other) => p.fatal(
                            &format!("{np}.preset"),
                            format!("unknown noise preset \"{other}\" (expected clean, realistic or harsh)"),
                        ),
                        None => p.fatal(
                            &format!("{np}.preset"),
                            format!("expected a string, found {}", kind(pv)),
                        ),
                    }
                }
                noise.sensor_noise = parse_nonneg(nm, "sensor_noise", noise.sensor_noise, &np, p);
                noise.slosh = parse_nonneg(nm, "slosh", noise.slosh, &np, p);
                noise.slope = parse_nonneg(nm, "slope", noise.slope, &np, p);
                noise.gap_consumption =
                    parse_nonneg(nm, "gap_consumption", noise.gap_consumption, &np, p);
                noise.partial_fills =
                    parse_nonneg(nm, "partial_fills", noise.partial_fills, &np, p);
                noise.consumption_variation = parse_nonneg(
                    nm,
                    "consumption_variation",
                    noise.consumption_variation,
                    &np,
                    p,
                );
            }
        }
    }

    Some(FuelScheduleConfig {
        vehicle,
        driving,
        fills,
        noise,
    })
}

/// The `name` of a pack or a variant, by language.
fn parse_name(map: &Map<String, Value>, path: &str, p: &mut Problems) -> BTreeMap<String, String> {
    let mut name = BTreeMap::new();
    match map.get("name") {
        None => {}
        Some(Value::Object(nm)) => {
            for (k, v) in nm {
                match v.as_str() {
                    Some(s) => {
                        name.insert(k.clone(), s.to_string());
                    }
                    None => p.repairable(
                        &format!("{path}.name.{k}"),
                        format!("expected a string, found {}", kind(v)),
                        "ignore the name",
                    ),
                }
            }
        }
        Some(n) => p.repairable(
            &format!("{path}.name"),
            format!("expected an object, found {}", kind(n)),
            "ignore the name",
        ),
    }
    name
}

/// What is wrong with the car: a list of names, empty for a healthy one.
fn parse_condition(v: &Value, path: &str, p: &mut Problems) -> Condition {
    let mut condition = Condition::default();
    let Some(list) = v.as_array() else {
        p.fatal(path, format!("expected an array, found {}", kind(v)));
        return condition;
    };
    for (i, item) in list.iter().enumerate() {
        let known = Condition::NAMES
            .iter()
            .find(|(name, _)| item.as_str() == Some(name));
        match known {
            Some((_, part)) => condition = condition.with(*part),
            None => p.fatal(
                &format!("{path}[{i}]"),
                format!(
                    "unknown condition {item}, known are {}",
                    Condition::NAMES.map(|(name, _)| name).join(", ")
                ),
            ),
        }
    }
    condition
}

/// The signals the diagnostics of a unit read.
fn collect_diagnostics_refs(diag: &UnitDiagnostics, refs: &mut Vec<String>) {
    let named = [
        &diag.clock,
        &diag.distance_signal,
        &diag.fuel_signal,
        &diag.phase_signal,
    ];
    refs.extend(named.into_iter().flatten().cloned());
    for record in diag.mode06.iter().flat_map(|mid| &mid.records) {
        match &record.value {
            Mode06Value::Const(_) => {}
            Mode06Value::Signal(s) => refs.push(s.clone()),
            Mode06Value::Sum(list) => refs.extend(list.iter().cloned()),
        }
    }
    // A freeze frame sets signals to a value, so a misspelt one does nothing.
    for frame in diag.freeze_frames.iter().flat_map(|f| &f.frames) {
        refs.extend(
            frame
                .before_clear
                .iter()
                .flat_map(|b| b.set.keys().cloned()),
        );
        refs.extend(frame.after_clear.iter().flat_map(|a| a.set.keys().cloned()));
    }
}

/// Signal names that a reply puts into an answer.
fn reply_reads(reply: &Reply, out: &mut BTreeSet<String>) {
    match reply {
        Reply::Signal { signal, .. } => {
            out.insert(signal.clone());
        }
        Reply::Fields { fields, .. } => {
            for field in fields {
                if let FieldSource::Signal(name) = &field.source {
                    out.insert(name.clone());
                }
            }
        }
        Reply::Sequence { replies, .. } => {
            for r in replies {
                reply_reads(r, out);
            }
        }
        Reply::Bytes(_) | Reply::Negative(_) | Reply::NoData | Reply::None | Reply::Lines(_) => {}
    }
}

/// Warnings about `tmp_` signals: a `tmp_` signal that nothing reads, and a
/// `tmp_` signal that a reply to a command or an event reads directly.
/// Warnings do not stop the pack.
fn tmp_warnings(
    signals: &BTreeMap<String, Signal>,
    units: &[Unit],
    events: &[Event],
    battery_volts: &BatteryVolts,
    j1939: &Option<J1939Config>,
    variants: &BTreeMap<String, PackVariant>,
) -> Vec<PackProblem> {
    let mut warnings = Vec::new();
    let tmp: Vec<&String> = signals.keys().filter(|n| n.starts_with("tmp_")).collect();
    if tmp.is_empty() {
        return warnings;
    }
    // Readers that are signals, by the name of the reader.
    let mut read_by_signal: BTreeSet<String> = BTreeSet::new();
    for sig in signals.values() {
        let mut refs = Vec::new();
        collect_signal_refs(sig, units, &mut refs);
        visit_signal_formulas(sig, &mut |eq| refs.extend(eq.pack_signal_refs().1));
        read_by_signal.extend(refs);
    }
    for variant in variants.values() {
        for sig in variant.signals.values() {
            let mut refs = Vec::new();
            collect_signal_refs(sig, units, &mut refs);
            visit_signal_formulas(sig, &mut |eq| refs.extend(eq.pack_signal_refs().1));
            read_by_signal.extend(refs);
        }
    }
    // Replies answer commands.
    let mut read_by_command: BTreeSet<String> = BTreeSet::new();
    if let BatteryVolts::Signal { signal, .. } = battery_volts {
        read_by_command.insert(signal.clone());
    }
    for unit in units {
        for reply in unit.mode01.values.values() {
            reply_reads(reply, &mut read_by_command);
        }
        for item in unit.mode09.iter().flat_map(|m| m.values()) {
            reply_reads(&item.reply, &mut read_by_command);
        }
        for rule in &unit.requests {
            reply_reads(&rule.reply, &mut read_by_command);
        }
        if let Some(uds) = &unit.uds {
            for did in uds.dids.values() {
                reply_reads(&did.reply, &mut read_by_command);
            }
        }
        if let Some(diag) = &unit.diagnostics {
            for name in [
                &diag.clock,
                &diag.distance_signal,
                &diag.fuel_signal,
                &diag.phase_signal,
            ]
            .into_iter()
            .flatten()
            {
                read_by_command.insert(name.clone());
            }
            for record in diag.mode06.iter().flat_map(|mid| &mid.records) {
                match &record.value {
                    Mode06Value::Const(_) => {}
                    Mode06Value::Signal(s) => {
                        read_by_command.insert(s.clone());
                    }
                    Mode06Value::Sum(list) => read_by_command.extend(list.iter().cloned()),
                }
            }
            if let Some(frames) = &diag.freeze_frames {
                for frame in &frames.frames {
                    if let Some(before) = &frame.before_clear {
                        read_by_command.extend(before.set.keys().cloned());
                    }
                    if let Some(after) = &frame.after_clear {
                        read_by_command.extend(after.set.keys().cloned());
                    }
                }
            }
        }
    }
    if let Some(j) = j1939 {
        for reply in j.nodes.iter().flat_map(|node| node.pgns.values()) {
            reply_reads(reply, &mut read_by_command);
        }
        for reply in j.broadcasts.iter().filter_map(|b| b.reply.as_ref()) {
            reply_reads(reply, &mut read_by_command);
        }
    }
    let mut read_by_event: BTreeSet<String> = BTreeSet::new();
    for event in events {
        if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &event.trigger {
            let (a, b) = eq.pack_signal_refs();
            read_by_event.extend(a);
            read_by_event.extend(b);
        }
        if let Some(eq) = &event.when {
            let (a, b) = eq.pack_signal_refs();
            read_by_event.extend(a);
            read_by_event.extend(b);
        }
        let value = match &event.action {
            Action::Disconnect { seconds }
            | Action::Silence { seconds, .. }
            | Action::Delay { ms: seconds, .. } => Some(seconds),
            Action::SetSignal { signal, value } => {
                read_by_event.insert(signal.clone());
                Some(value)
            }
            Action::CableOff | Action::Dtc { .. } | Action::RawLine(_) => None,
        };
        if let Some(ValueOrFormula::Formula(eq)) = value {
            let (a, b) = eq.pack_signal_refs();
            read_by_event.extend(a);
            read_by_event.extend(b);
        }
    }
    for name in tmp {
        let path = format!("signals.{name}");
        if read_by_command.contains(name) {
            warnings.push(PackProblem {
                path: path.clone(),
                message: format!(
                    "\"{name}\" is a tmp_ signal, but a reply to a command reads it directly"
                ),
                repair: None,
            });
        }
        if read_by_event.contains(name) {
            warnings.push(PackProblem {
                path: path.clone(),
                message: format!("\"{name}\" is a tmp_ signal, but an event reads it directly"),
                repair: None,
            });
        }
        if !read_by_signal.contains(name)
            && !read_by_command.contains(name)
            && !read_by_event.contains(name)
        {
            warnings.push(PackProblem {
                path,
                message: format!("\"{name}\" is a tmp_ signal, but nothing reads it"),
                repair: None,
            });
        }
    }
    warnings
}

const POWER_PRECEDENCE_WARNING: &str = "'^' binds more loosely than +, -, * and / (Torque precedence, so 1 - x^2 means (1 - x)^2); add parentheses to make the grouping explicit";

/// Visits every `Signal::Formula` inside `sig`, including formulas nested
/// inside `math`, `if`, `steps`, and `chain`.

fn costly_distribution_warnings(
    signals: &BTreeMap<String, Signal>,
    events: &[Event],
    variants: &BTreeMap<String, PackVariant>,
) -> Vec<PackProblem> {
    let mut warnings = Vec::new();
    let mut add = |path: String, eq: &caruspex_equation::TorqueEquation| {
        for message in eq.costly_constant_distribution_calls() {
            warnings.push(PackProblem {
                path: path.clone(),
                message,
                repair: None,
            });
        }
    };
    for (name, sig) in signals {
        let path = format!("signals.{name}");
        visit_signal_formulas(sig, &mut |eq| add(path.clone(), eq));
    }
    for (vname, variant) in variants {
        for (name, sig) in &variant.signals {
            let path = format!("variants.{vname}.signals.{name}");
            visit_signal_formulas(sig, &mut |eq| add(path.clone(), eq));
        }
    }
    for (i, event) in events.iter().enumerate() {
        if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &event.trigger {
            add(format!("events[{i}].at_s"), eq);
        }
        if let Some(eq) = &event.when {
            add(format!("events[{i}].when"), eq);
        }
        let action = match &event.action {
            Action::Disconnect { seconds } => Some(("disconnect.seconds", seconds)),
            Action::Silence { seconds, .. } => Some(("silence.seconds", seconds)),
            Action::Delay { ms, .. } => Some(("delay.ms", ms)),
            Action::SetSignal { value, .. } => Some(("set_signal.value", value)),
            Action::CableOff | Action::Dtc { .. } | Action::RawLine(_) => None,
        };
        if let Some((field, ValueOrFormula::Formula(eq))) = action {
            add(format!("events[{i}].{field}"), eq);
        }
    }
    warnings
}

fn visit_signal_formulas(sig: &Signal, f: &mut impl FnMut(&caruspex_equation::TorqueEquation)) {
    match sig {
        Signal::Formula(eq) => f(eq),
        Signal::Chain { base, stages, .. } => {
            visit_signal_formulas(base, f);
            for st in stages {
                st.visit_equations(f);
            }
        }
        Signal::Math { args, .. } => {
            for arg in args {
                if let SignalOrName::Signal(inner) = arg {
                    visit_signal_formulas(inner, f);
                }
            }
        }
        Signal::If {
            then, otherwise, ..
        } => {
            if let SignalOrName::Signal(inner) = then.as_ref() {
                visit_signal_formulas(inner, f);
            }
            if let SignalOrName::Signal(inner) = otherwise.as_ref() {
                visit_signal_formulas(inner, f);
            }
        }
        Signal::Steps { base: Some(b), .. } => {
            if let SignalOrName::Signal(inner) = b.as_ref() {
                visit_signal_formulas(inner, f);
            }
        }
        _ => {}
    }
}

fn check_signal_power_warning(sig: &Signal, path: &str, out: &mut Vec<PackProblem>) {
    visit_signal_formulas(sig, &mut |eq| {
        if eq.has_ambiguous_power() {
            out.push(PackProblem {
                path: path.to_string(),
                message: POWER_PRECEDENCE_WARNING.to_string(),
                repair: None,
            });
        }
    });
}

fn power_precedence_warnings(
    signals: &BTreeMap<String, Signal>,
    events: &[Event],
    variants: &BTreeMap<String, PackVariant>,
) -> Vec<PackProblem> {
    let mut out = Vec::new();
    for (name, sig) in signals {
        check_signal_power_warning(sig, &format!("signals.{name}"), &mut out);
    }
    for (i, event) in events.iter().enumerate() {
        if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &event.trigger
            && eq.has_ambiguous_power()
        {
            out.push(PackProblem {
                path: format!("events[{i}].at_s"),
                message: POWER_PRECEDENCE_WARNING.to_string(),
                repair: None,
            });
        }
        if let Some(eq) = &event.when
            && eq.has_ambiguous_power()
        {
            out.push(PackProblem {
                path: format!("events[{i}].when"),
                message: POWER_PRECEDENCE_WARNING.to_string(),
                repair: None,
            });
        }
        let action_eq = match &event.action {
            Action::Disconnect { seconds } => Some(("disconnect.seconds", seconds)),
            Action::Silence { seconds, .. } => Some(("silence.seconds", seconds)),
            Action::Delay { ms, .. } => Some(("delay.ms", ms)),
            Action::SetSignal { value, .. } => Some(("set_signal.value", value)),
            Action::CableOff | Action::Dtc { .. } | Action::RawLine(_) => None,
        };
        if let Some((field, ValueOrFormula::Formula(eq))) = action_eq
            && eq.has_ambiguous_power()
        {
            out.push(PackProblem {
                path: format!("events[{i}].{field}"),
                message: POWER_PRECEDENCE_WARNING.to_string(),
                repair: None,
            });
        }
    }
    for (vname, variant) in variants {
        for (name, sig) in &variant.signals {
            check_signal_power_warning(sig, &format!("variants.{vname}.signals.{name}"), &mut out);
        }
    }
    out
}

fn check_signal_start_value_warning(sig: &Signal, path: &str, out: &mut Vec<PackProblem>) {
    visit_signal_formulas(sig, &mut |eq| {
        for fn_name in eq.missing_start_value_functions() {
            out.push(PackProblem {
                path: path.to_string(),
                message: format!(
                    "{fn_name} cannot produce its result without a start value; add one"
                ),
                repair: None,
            });
        }
    });
}

fn start_value_warnings(
    signals: &BTreeMap<String, Signal>,
    events: &[Event],
    variants: &BTreeMap<String, PackVariant>,
) -> Vec<PackProblem> {
    let mut out = Vec::new();
    for (name, sig) in signals {
        check_signal_start_value_warning(sig, &format!("signals.{name}"), &mut out);
    }
    for (i, event) in events.iter().enumerate() {
        let mut push_eq = |field: &str, eq: &caruspex_equation::TorqueEquation| {
            for fn_name in eq.missing_start_value_functions() {
                out.push(PackProblem {
                    path: format!("events[{i}].{field}"),
                    message: format!(
                        "{fn_name} cannot produce its result without a start value; add one"
                    ),
                    repair: None,
                });
            }
        };
        if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &event.trigger {
            push_eq("at_s", eq);
        }
        if let Some(eq) = &event.when {
            push_eq("when", eq);
        }
        let action_eq = match &event.action {
            Action::Disconnect { seconds } => Some(("disconnect.seconds", seconds)),
            Action::Silence { seconds, .. } => Some(("silence.seconds", seconds)),
            Action::Delay { ms, .. } => Some(("delay.ms", ms)),
            Action::SetSignal { value, .. } => Some(("set_signal.value", value)),
            Action::CableOff | Action::Dtc { .. } | Action::RawLine(_) => None,
        };
        if let Some((field, ValueOrFormula::Formula(eq))) = action_eq {
            push_eq(field, eq);
        }
    }
    for (vname, variant) in variants {
        for (name, sig) in &variant.signals {
            check_signal_start_value_warning(
                sig,
                &format!("variants.{vname}.signals.{name}"),
                &mut out,
            );
        }
    }
    out
}

/// Loads a pack from JSON text. Problems are collected; the pack is
/// returned only when there are none, or when accept_problems is set and
/// every problem has a repair.
pub(super) fn parse_pack_with(text: &str, accept_problems: bool) -> Result<LoadedPack, PackErrors> {
    let mut p = Problems::default();
    let fail = |p: Problems| PackErrors {
        problems: p.list,
        insisted: accept_problems,
    };
    if text.len() > MAX_PACK_BYTES {
        p.fatal("pack", "pack file is larger than 1 MB");
        return Err(fail(p));
    }
    let value: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => {
            p.fatal("pack", format!("pack JSON: {e}"));
            return Err(fail(p));
        }
    };
    duplicate_keys(text, &mut p);
    let Some(map) = value.as_object() else {
        p.fatal("pack", "expected an object");
        return Err(fail(p));
    };
    known_keys(
        map,
        &[
            "format",
            "id",
            "name",
            "seed",
            "protocol",
            "protocols",
            "buses",
            "battery_volts",
            "vin",
            "bus_init",
            "units",
            "j1939",
            "step_s",
            "curves",
            "signals",
            "allow_unknown_signals",
            "events",
            "fuel_schedule",
            "variants",
            "condition",
        ],
        "pack",
        &mut p,
    );
    let allow_unknown_signals = match map.get("allow_unknown_signals") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(other) => {
            p.fatal(
                "pack.allow_unknown_signals",
                format!(
                    "\"allow_unknown_signals\" must be true or false, found {}",
                    kind(other)
                ),
            );
            false
        }
    };
    match map.get("format") {
        Some(Value::Number(n)) if n.as_i64() == Some(1) => {}
        Some(_) => p.fatal("pack.format", "\"format\" must be 1"),
        None => p.fatal("pack", "missing \"format\""),
    }
    let id = req_string(map, "id", "pack", &mut p).unwrap_or_default();
    let name = parse_name(map, "pack", &mut p);
    let seed = match map.get("seed") {
        None => None,
        Some(v) => parse_seed(v, "pack.seed", &mut p),
    };
    let mut protocols = Vec::new();
    if let Some(pr) = map.get("protocol")
        && let Some(protocol) = parse_protocol_value(pr, "pack.protocol", &mut p)
    {
        protocols.push(protocol);
    }
    if let Some(pr) = map.get("protocols") {
        match pr.as_array() {
            Some(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    if let Some(protocol) =
                        parse_protocol_value(item, &format!("pack.protocols[{i}]"), &mut p)
                        && !protocols.contains(&protocol)
                    {
                        protocols.push(protocol);
                    }
                }
            }
            None => p.fatal(
                "pack.protocols",
                format!("expected an array, found {}", kind(pr)),
            ),
        }
    }
    if protocols.is_empty() && !map.contains_key("protocol") && !map.contains_key("protocols") {
        p.fatal("pack", "missing \"protocol\"");
    }
    if let Some(first) = protocols.first().copied() {
        let fam = family(first);
        if protocols.iter().any(|pr| family(*pr) != fam) {
            p.repairable(
                "pack.protocols",
                "protocol and protocols name different protocol families",
                "keep the protocols of the first family",
            );
            protocols.retain(|pr| family(*pr) == fam);
        }
    }
    let buses = map
        .get("buses")
        .map(|b| parse_buses(b, "pack.buses", &mut p))
        .unwrap_or_default();
    let limits = Limits {
        legacy: protocols.first().is_some_and(|pr| pr.is_legacy()),
    };
    let battery_volts = match map.get("battery_volts") {
        None => BatteryVolts::Fixed(12.6),
        Some(Value::Object(bmap)) => {
            known_keys(bmap, &["signal", "offset"], "pack.battery_volts", &mut p);
            match req_string(bmap, "signal", "pack.battery_volts", &mut p) {
                Some(signal) => {
                    let offset =
                        opt_number(bmap, "offset", "pack.battery_volts", &mut p).unwrap_or(0.0);
                    BatteryVolts::Signal { signal, offset }
                }
                None => BatteryVolts::Fixed(12.6),
            }
        }
        Some(_) => match opt_number(map, "battery_volts", "pack", &mut p) {
            Some(v) if (0.0..=100.0).contains(&v) => BatteryVolts::Fixed(v),
            Some(v) => {
                p.repairable(
                    "pack.battery_volts",
                    format!("battery_volts {v} is outside 0 to 100"),
                    "use 12.6",
                );
                BatteryVolts::Fixed(12.6)
            }
            None => BatteryVolts::Fixed(12.6),
        },
    };
    let vin = match map.get("vin") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => {
            let upper = s.to_ascii_uppercase();
            if s.chars().count() != 17 {
                p.repairable(
                    "pack.vin",
                    format!("a VIN has 17 characters, \"{s}\" has {}", s.chars().count()),
                    "answer no VIN",
                );
                None
            } else if !upper.chars().all(vin_char_ok) {
                p.repairable(
                    "pack.vin",
                    format!(
                        "\"{s}\" is not a VIN: only digits and capital letters except I, O and Q"
                    ),
                    "answer no VIN",
                );
                None
            } else if upper != *s {
                p.repairable(
                    "pack.vin",
                    format!("\"{s}\" has lowercase letters"),
                    "use capital letters",
                );
                Some(upper)
            } else {
                Some(s.clone())
            }
        }
        Some(v) => {
            p.repairable(
                "pack.vin",
                format!("expected a string or null, found {}", kind(v)),
                "answer no VIN",
            );
            None
        }
    };
    let bus_init = opt_bool(map, "bus_init", true, "pack", &mut p);

    let j1939 = map
        .get("j1939")
        .and_then(|v| parse_j1939(v, limits, "j1939", &mut p));
    let mut units = Vec::new();
    match map.get("units").and_then(|v| v.as_array()) {
        Some(list) => {
            for (i, item) in list.iter().enumerate() {
                if let Some(unit) = parse_unit(item, &protocols, limits, i, &mut p) {
                    if units.iter().any(|u: &Unit| u.name == unit.name) {
                        p.repairable(
                            &format!("units[{i}].name"),
                            format!("two units have the name \"{}\"", unit.name),
                            "drop the later unit",
                        );
                        continue;
                    }
                    units.push(unit);
                }
            }
        }
        None if j1939.is_some() => {}
        None => p.fatal("pack", "missing \"units\""),
    }
    let mut signals = BTreeMap::new();
    if let Some(s) = map.get("signals") {
        match s.as_object() {
            Some(sm) => {
                for (key, value) in sm {
                    if reject_note_in_map(key, &format!("signals.{key}"), "signal", &mut p) {
                        continue;
                    }
                    let before = p.list.len();
                    match parse_signal(value, &format!("signals.{key}"), &mut p) {
                        Some(signal) => {
                            signals.insert(key.clone(), signal);
                        }
                        None => {
                            for problem in p.list.iter_mut().skip(before) {
                                if problem.repair.is_none() {
                                    problem.repair =
                                        Some("use the constant 0 for this signal".to_string());
                                }
                            }
                            signals.insert(key.clone(), Signal::Const(0.0));
                        }
                    }
                }
            }
            None => p.repairable(
                "pack.signals",
                format!("expected an object, found {}", kind(s)),
                "ignore the signals",
            ),
        }
    }
    let mut events = Vec::new();
    if let Some(e) = map.get("events") {
        match e.as_array() {
            Some(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    if let Some(event) = parse_event(item, i, &mut p) {
                        events.push(event);
                    }
                }
            }
            None => p.repairable(
                "pack.events",
                format!("expected an array, found {}", kind(e)),
                "ignore the events",
            ),
        }
    }
    for (i, event) in events.iter().enumerate() {
        match &event.action {
            Action::Dtc { unit, .. }
            | Action::Silence { unit, .. }
            | Action::Delay { unit, .. }
                if !units.iter().any(|u| &u.name == unit) =>
            {
                p.repairable(
                    &format!("events[{i}]"),
                    format!("event names unknown unit \"{unit}\""),
                    "the event does nothing",
                );
            }
            Action::SetSignal { signal, .. }
                if !signals.contains_key(signal) && !allow_unknown_signals =>
            {
                p.fatal(
                    &format!("events[{i}].set_signal.signal"),
                    format!("event names unknown signal \"{signal}\""),
                );
            }
            _ => {}
        }
    }

    let mut refs = Vec::new();
    if let BatteryVolts::Signal { signal, .. } = &battery_volts {
        refs.push(signal.clone());
    }
    for signal in signals.values() {
        collect_signal_refs(signal, &units, &mut refs);
    }
    for unit in &units {
        for reply in unit.mode01.values.values() {
            collect_reply_refs(reply, &mut refs);
        }
        if let Some(m09) = &unit.mode09 {
            for item in m09.values() {
                collect_reply_refs(&item.reply, &mut refs);
            }
        }
        if let Some(diag) = &unit.diagnostics {
            collect_diagnostics_refs(diag, &mut refs);
        }
        if let Some(uds) = &unit.uds {
            for did in uds.dids.values() {
                collect_reply_refs(&did.reply, &mut refs);
            }
        }
        if let Some(bname) = &unit.bus
            && !buses.is_empty()
            && !buses.contains_key(bname)
        {
            p.fatal(
                &format!("units.{}.bus", unit.name),
                format!("unknown bus \"{bname}\""),
            );
        }
        for rule in &unit.requests {
            collect_reply_refs(&rule.reply, &mut refs);
        }
    }
    for (name, signal) in &signals {
        let diag_unit = match signal {
            Signal::Diag { unit, .. } => Some(unit.as_str()),
            Signal::Chain { base, .. } => match base.as_ref() {
                Signal::Diag { unit, .. } => Some(unit.as_str()),
                _ => None,
            },
            _ => None,
        };
        if let Some(u) = diag_unit
            && !units.iter().any(|unit| unit.name == u)
        {
            p.fatal(
                &format!("signals.{name}"),
                format!("diag signal references unknown unit \"{u}\""),
            );
        }
    }
    if let Some(j) = &j1939 {
        for node in &j.nodes {
            for reply in node.pgns.values() {
                collect_reply_refs(reply, &mut refs);
            }
        }
        for bcast in &j.broadcasts {
            if let Some(reply) = &bcast.reply {
                collect_reply_refs(reply, &mut refs);
            }
        }
    }
    for (name, signal) in &signals {
        let mut dm_nodes = Vec::new();
        collect_j1939_dm_nodes(signal, &mut dm_nodes);
        for n in dm_nodes {
            let exists = j1939
                .as_ref()
                .is_some_and(|j| j.nodes.iter().any(|nd| nd.name == n));
            if !exists {
                p.fatal(
                    &format!("signals.{name}"),
                    format!("j1939_dm references unknown node \"{n}\""),
                );
            }
        }
    }
    if !allow_unknown_signals {
        for name in refs {
            if !signals.contains_key(&name) {
                p.fatal("signals", format!("unknown signal \"{name}\""));
            }
        }
    }
    // Validate signal references inside event "when" and formula fields.
    for (ei, ev) in events.iter().enumerate() {
        let mut check_eq = |eq: &caruspex_equation::TorqueEquation, field: &str| {
            if allow_unknown_signals {
                return;
            }
            let (cur, fb) = eq.pack_signal_refs();
            for r in cur.into_iter().chain(fb) {
                if !signals.contains_key(&r) {
                    p.fatal(
                        &format!("events[{ei}].{field}"),
                        format!("unknown signal \"{r}\""),
                    );
                }
            }
        };
        if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &ev.trigger {
            check_eq(eq, "at_s");
        }
        if let Some(eq) = &ev.when {
            check_eq(eq, "when");
        }
        match &ev.action {
            Action::Disconnect {
                seconds: ValueOrFormula::Formula(eq),
            } => check_eq(eq, "disconnect.seconds"),
            Action::Silence {
                seconds: ValueOrFormula::Formula(eq),
                ..
            } => check_eq(eq, "silence.seconds"),
            Action::Delay {
                ms: ValueOrFormula::Formula(eq),
                ..
            } => check_eq(eq, "delay.ms"),
            Action::SetSignal {
                value: ValueOrFormula::Formula(eq),
                ..
            } => check_eq(eq, "set_signal.value"),
            _ => {}
        }
    }

    // Validate FEEDBACK signal references exist (FEEDBACK edges are excluded from
    // collect_signal_refs so self-reference and previous-step loops are allowed).
    if !allow_unknown_signals {
        for (sig_name, signal) in &signals {
            let spath = format!("signals.{sig_name}");
            visit_signal_formulas(signal, &mut |eq| {
                for fb in eq.pack_signal_refs().1 {
                    if !signals.contains_key(&fb) {
                        p.fatal(&spath, format!("unknown signal \"{fb}\""));
                    }
                }
            });
        }
    }

    let step_s = match map.get("step_s") {
        None => 0.1,
        Some(v) => match number(v, "pack.step_s", &mut p) {
            Some(s) if (0.01..=1.0).contains(&s) => s,
            Some(_) => {
                p.fatal("pack.step_s", "\"step_s\" must be between 0.01 and 1");
                0.1
            }
            None => 0.1,
        },
    };

    let mut curves = caruspex_equation::LookupTables::new();
    if let Some(cv) = map.get("curves")
        && let Some(cmap) = object(cv, "pack.curves", &mut p)
    {
        for (cname, cval) in cmap {
            let cpath = format!("pack.curves.{cname}");
            if reject_note_in_map(cname, &cpath, "curve", &mut p) {
                continue;
            }
            if let Some(cm) = object(cval, &cpath, &mut p) {
                known_keys(cm, &["points", "interp"], &cpath, &mut p);
                let Some(pts_val) = cm.get("points") else {
                    p.fatal(&cpath, "curve needs points");
                    continue;
                };
                if let Some(pts) = parse_points(pts_val, &format!("{cpath}.points"), &mut p) {
                    let step = parse_interp(cm, &cpath, &mut p);
                    let kind = if step {
                        caruspex_equation::CurveKind::Step
                    } else {
                        caruspex_equation::CurveKind::Linear
                    };
                    let pairs: Vec<[f64; 2]> = pts.into_iter().map(|(x, y)| [x, y]).collect();
                    curves.insert_with_kind(cname.clone(), pairs, kind);
                }
            }
        }
    }

    // Validate curve names referenced by formula signals and event formulas.
    for (sig_name, signal) in &signals {
        let spath = format!("signals.{sig_name}");
        visit_signal_formulas(signal, &mut |eq| {
            for cname in eq.referenced_curves() {
                if curves.points(&cname).is_none() {
                    p.fatal(&spath, format!("unknown curve \"{cname}\""));
                }
            }
        });
    }
    for (ei, ev) in events.iter().enumerate() {
        let mut check_ev_curves = |eq: &caruspex_equation::TorqueEquation, field: &str| {
            for cname in eq.referenced_curves() {
                if curves.points(&cname).is_none() {
                    p.fatal(
                        &format!("events[{ei}].{field}"),
                        format!("unknown curve \"{cname}\""),
                    );
                }
            }
        };
        if let Trigger::AtS(ValueOrFormula::Formula(eq)) = &ev.trigger {
            check_ev_curves(eq, "at_s");
        }
        if let Some(eq) = &ev.when {
            check_ev_curves(eq, "when");
        }
        match &ev.action {
            Action::Disconnect {
                seconds: ValueOrFormula::Formula(eq),
            } => check_ev_curves(eq, "disconnect.seconds"),
            Action::Silence {
                seconds: ValueOrFormula::Formula(eq),
                ..
            } => check_ev_curves(eq, "silence.seconds"),
            Action::Delay {
                ms: ValueOrFormula::Formula(eq),
                ..
            } => check_ev_curves(eq, "delay.ms"),
            Action::SetSignal {
                value: ValueOrFormula::Formula(eq),
                ..
            } => check_ev_curves(eq, "set_signal.value"),
            _ => {}
        }
    }

    let fuel_schedule = match map.get("fuel_schedule") {
        None => None,
        Some(v) => parse_fuel_schedule(v, "pack.fuel_schedule", &mut p),
    };
    for (name, signal) in &signals {
        check_builtins(
            signal,
            fuel_schedule.is_some(),
            &format!("signals.{name}"),
            &mut p,
        );
    }
    if let Some(problem) = signal_graph_problem(&signals, &units, &events) {
        p.fatal("signals", problem);
    }

    let condition = map
        .get("condition")
        .map(|v| parse_condition(v, "pack.condition", &mut p))
        .unwrap_or_default();
    let variants = map
        .get("variants")
        .map(|v| {
            parse_variants(
                v,
                &units,
                map.get("units"),
                j1939.is_some(),
                fuel_schedule.is_some(),
                allow_unknown_signals,
                &signals,
                &events,
                &mut p,
            )
        })
        .unwrap_or_default();
    for (vname, variant) in &variants {
        for (sname, signal) in &variant.signals {
            let vpath = format!("variants.{vname}.signals.{sname}");
            visit_signal_formulas(signal, &mut |eq| {
                if !allow_unknown_signals {
                    for fb in eq.pack_signal_refs().1 {
                        if !signals.contains_key(&fb) && !variant.signals.contains_key(&fb) {
                            p.fatal(&vpath, format!("unknown signal \"{fb}\""));
                        }
                    }
                }
                for cname in eq.referenced_curves() {
                    if curves.points(&cname).is_none() {
                        p.fatal(&vpath, format!("unknown curve \"{cname}\""));
                    }
                }
            });
        }
    }

    let fatal = p.list.iter().any(|problem| !problem.repairable());
    if fatal || (!p.list.is_empty() && !accept_problems) || protocols.is_empty() {
        if protocols.is_empty() && p.list.is_empty() {
            p.fatal("pack", "missing \"protocol\"");
        }
        return Err(fail(p));
    }
    let mut warnings = tmp_warnings(&signals, &units, &events, &battery_volts, &j1939, &variants);
    warnings.extend(power_precedence_warnings(&signals, &events, &variants));
    warnings.extend(start_value_warnings(&signals, &events, &variants));
    warnings.extend(costly_distribution_warnings(&signals, &events, &variants));
    Ok(LoadedPack {
        warnings,
        pack: VehiclePack {
            id,
            name,
            seed,
            protocols,
            buses,
            battery_volts,
            vin,
            bus_init,
            units,
            j1939,
            step_s,
            curves,
            signals,
            allow_unknown_signals,
            events,
            fuel_schedule,
            variants,
            condition,
        },
        problems: p.list,
    })
}

/// Loads a pack from JSON text and refuses every problem.
pub(super) fn parse_pack(text: &str) -> Result<VehiclePack, String> {
    parse_pack_with(text, false)
        .map(|loaded| loaded.pack)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod hardening_tests {
    use super::*;
    use crate::pack::VehiclePack;

    fn problems(text: &str) -> Vec<PackProblem> {
        match VehiclePack::from_json_with(text, false) {
            Ok(_) => Vec::new(),
            Err(e) => e.problems,
        }
    }

    fn pack_with(extra_top: &str, unit_extra: &str, signals: &str) -> String {
        format!(
            r#"{{"format":1,"id":"x","protocol":"6"{extra_top},"units":[{{"name":"ECM","request_header":"7E0","response_header":"7E8"{unit_extra}}}]{signals}}}"#
        )
    }

    fn has(problems: &[PackProblem], path: &str, text: &str) -> bool {
        problems
            .iter()
            .any(|p| p.path == path && p.message.contains(text))
    }

    #[test]
    fn builtin_packs_load_without_problems() {
        for pack in crate::pack::builtin_packs() {
            let loaded = VehiclePack::from_json_with(pack.json, false)
                .unwrap_or_else(|e| panic!("{}: {e}", pack.id));
            assert!(loaded.problems.is_empty(), "{}", pack.id);
        }
    }

    #[test]
    fn inverted_clamp_is_reported_with_its_path_and_can_be_dropped() {
        let text = pack_with("", "", r#","signals":{"a":{"const":5,"clamp":[8000,0]}}"#);
        let found = problems(&text);
        assert!(
            has(&found, "signals.a.clamp", "greater than maximum"),
            "{found:?}"
        );
        assert!(found.iter().all(PackProblem::repairable));
        let loaded = VehiclePack::from_json_with(&text, true).expect("repaired");
        assert_eq!(loaded.problems.len(), 1);
    }

    #[test]
    fn five_problems_are_all_reported() {
        let text = r#"{"format":1,"id":"x","protocol":"6","extra":1,"units":[{"name":"ECM","request_header":"7E0","response_header":"7E8","functional":"yes","mode01":{"values":{"0C":{"bytes":"0FA0","negative":"7F0112"}}}}],"signals":{"a":{"const":1,"then":[{"quantise":1,"clamp":[0,1]}]},"b":{"ramp":{"from":0,"to":1,"seconds":2,"repeat":"yes"}}}}"#;
        let found = problems(text);
        assert!(found.len() >= 5, "{found:?}");
        assert!(has(&found, "pack.extra", "unknown field"), "{found:?}");
        assert!(
            has(&found, "units[0].functional", "true or false"),
            "{found:?}"
        );
        assert!(
            has(&found, "units[0].mode01.values.0C", "more than one form"),
            "{found:?}"
        );
        assert!(
            has(&found, "signals.a.then[0].quantise", "unknown field"),
            "{found:?}"
        );
        assert!(
            has(&found, "signals.b.ramp.repeat", "true or false"),
            "{found:?}"
        );
    }

    #[test]
    fn jakob_typos_are_problems() {
        let cases = [
            (
                pack_with(
                    "",
                    "",
                    r#","signals":{"a":{"curve":{"input":"a","points":[[0,0],[1,1]],"interp":"stpe"}}}"#,
                ),
                "signals.a.curve.interp",
            ),
            (
                pack_with("", r#","dtcs":{"stored":["PF171"]}"#, ""),
                "units[0].dtcs.stored[0]",
            ),
            (
                pack_with(
                    "",
                    "",
                    r#","signals":{"a":{"curve":{"input":"a","points":[[0,0],[2,2],[1,1]]}}}"#,
                ),
                "signals.a.curve.points",
            ),
        ];
        for (text, path) in cases {
            let found = problems(&text);
            assert!(found.iter().any(|p| p.path == path), "{path}: {found:?}");
        }
    }

    #[test]
    fn unrepairable_packs_stay_refused_when_insisting() {
        for text in [
            "{",
            r#"{"format":1,"id":"x","protocol":"6"}"#,
            r#"{"format":1,"id":"x","protocol":"42","units":[]}"#,
            r#"{"format":1,"id":"x","protocol":"6","units":[],"signals":{"a":{"curve":{"input":"missing","points":[[0,0],[1,1]]}}}}"#,
        ] {
            let err = VehiclePack::from_json_with(text, true).expect_err(text);
            assert!(!err.repairable(), "{text}: {err}");
        }
    }

    #[test]
    fn duplicate_keys_and_bad_shapes_are_reported() {
        let found = problems(r#"{"format":1,"id":"x","id":"y","protocol":"6","units":[]}"#);
        assert!(has(&found, "pack.id", "duplicate key"), "{found:?}");
        let found = problems(&pack_with(
            "",
            "",
            r#","signals":{"a":{"ramp":{"from":0,"to":1,"seconds":0}}}"#,
        ));
        assert!(
            has(&found, "signals.a.ramp.seconds", "greater than 0"),
            "{found:?}"
        );
        let found = problems(&pack_with(r#","vin":"1G1YY22G96510432I""#, "", ""));
        assert!(has(&found, "pack.vin", "not a VIN"), "{found:?}");
        let found = problems(&pack_with(r#","battery_volts":null"#, "", ""));
        assert!(has(&found, "pack.battery_volts", "null"), "{found:?}");
    }

    #[test]
    fn long_chains_and_diamonds_are_checked_quickly() {
        let n = 5000;
        let mut signals = Vec::new();
        for i in 0..n {
            if i + 1 < n {
                signals.push(format!(
                    r#""s{i}":{{"curve":{{"input":"s{}","points":[[0,0],[1,1]]}}}}"#,
                    i + 1
                ));
            } else {
                signals.push(format!(r#""s{i}":{{"const":1}}"#));
            }
        }
        let text = pack_with("", "", &format!(r#","signals":{{{}}}"#, signals.join(",")));
        let found = problems(&text);
        assert!(
            has(&found, "signals", "chain of more than 16 named signals"),
            "{found:?}"
        );

        // Diamonds: each signal reads the next two.
        let n = 60;
        let mut signals = Vec::new();
        for i in 0..n {
            if i + 2 < n {
                signals.push(format!(
                    r#""d{i}":{{"curve":{{"input":"d{}","points":[[0,0],[1,1]]}},"then":[{{"curve":{{"points":[[0,0],[1,1]]}}}}]}}"#,
                    i + 1
                ));
            } else {
                signals.push(format!(r#""d{i}":{{"const":1}}"#));
            }
        }
        let text = pack_with("", "", &format!(r#","signals":{{{}}}"#, signals.join(",")));
        let start = std::time::Instant::now();
        let _ = problems(&text);
        assert!(start.elapsed().as_secs() < 5);
    }

    /// A chain of `n` named signals: s0 reads s1, and so on, down to a constant.
    fn curve_chain(n: usize) -> String {
        let mut signals = Vec::new();
        for i in 0..n {
            if i + 1 < n {
                signals.push(format!(
                    r#""s{i}":{{"curve":{{"input":"s{}","points":[[0,0],[1000,1000]]}}}}"#,
                    i + 1
                ));
            } else {
                signals.push(format!(r#""s{i}":{{"const":42}}"#));
            }
        }
        pack_with(
            "",
            r#","mode01":{"supported":["0C"],"values":{"0C":{"signal":"s0","encode":"u16"}}}"#,
            &format!(r#","signals":{{{}}}"#, signals.join(",")),
        )
    }

    #[test]
    fn a_chain_of_16_named_signals_loads_and_a_longer_one_is_refused() {
        assert!(problems(&curve_chain(16)).is_empty());
        let found = problems(&curve_chain(17));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            has(&found, "signals", "chain of more than 16 named signals"),
            "{found:?}"
        );
        assert!(found[0].message.contains("s0 -> s1"), "{found:?}");
        assert!(!found[0].repairable());
        let err = VehiclePack::from_json_with(&curve_chain(17), true).expect_err("unrepairable");
        assert!(!err.repairable());
    }

    #[test]
    fn signal_cycles_are_refused_and_cannot_be_repaired() {
        for signals in [
            r#""a":{"curve":{"input":"b","points":[[0,0],[1,1]]}},"b":{"curve":{"input":"a","points":[[0,0],[1,1]]}}"#,
            r#""a":{"curve":{"input":"a","points":[[0,0],[1,1]]}}"#,
        ] {
            let text = pack_with("", "", &format!(r#","signals":{{{signals}}}"#));
            let found = problems(&text);
            assert!(has(&found, "signals", "cycle"), "{signals}: {found:?}");
            assert!(found.iter().all(|p| !p.repairable()), "{found:?}");
            assert!(
                VehiclePack::from_json_with(&text, true).is_err(),
                "{signals}"
            );
        }
    }

    #[test]
    fn a_single_problem_lists_its_repair() {
        let text = pack_with("", "", r#","signals":{"a":{"const":5,"clamp":[8000,0]}}"#);
        let err = VehiclePack::from_json_with(&text, false).expect_err("problem");
        assert_eq!(err.problems.len(), 1, "{err:?}");
        let text = err.to_string();
        assert!(text.contains("(repair: "), "{text}");
        assert!(text.contains("repairs listed above"), "{text}");

        let err = VehiclePack::from_json_with(&curve_chain(17), false).expect_err("problem");
        assert_eq!(err.problems.len(), 1, "{err:?}");
        assert!(err.to_string().contains("(cannot be repaired)"), "{err}");
    }
}

#[cfg(test)]
mod formula_loader_tests {
    use super::*;

    fn formula_chain(n: usize) -> String {
        let mut signals = Vec::new();
        for i in 0..n {
            if i + 1 < n {
                signals.push(format!(r#""f{i}":{{"formula":"val{{f{}}}"}}"#, i + 1));
            } else {
                signals.push(format!(r#""f{i}":{{"formula":"1"}}"#));
            }
        }
        format!(
            r#"{{"format":1,"id":"formula-chain","protocol":6,"signals":{{{}}},"units":[]}}"#,
            signals.join(",")
        )
    }

    fn curve_chain_local(n: usize) -> String {
        let mut signals = Vec::new();
        for i in 0..n {
            if i + 1 < n {
                signals.push(format!(
                    r#""s{i}":{{"curve":{{"input":"s{}","points":[[0,0],[1,1]]}}}}"#,
                    i + 1
                ));
            } else {
                signals.push(format!(r#""s{i}":{{"const":1}}"#));
            }
        }
        format!(
            r#"{{"format":1,"id":"curve-chain","protocol":6,"signals":{{{}}},"units":[]}}"#,
            signals.join(",")
        )
    }

    #[test]
    fn formula_to_formula_references_do_not_count_as_depth_or_reevaluation() {
        // A chain of stored formula signals is longer than 16 and still loads,
        // because each reference reads the value stored for this step.
        assert!(
            parse_pack(&formula_chain(20)).is_ok(),
            "{:?}",
            parse_pack(&formula_chain(20)).err()
        );
        assert!(parse_pack(&formula_chain(40)).is_ok());

        // Non-formula chains keep the depth limit.
        assert!(parse_pack(&curve_chain_local(16)).is_ok());
        let err = parse_pack(&curve_chain_local(17)).expect_err("17 non-formula signals");
        assert!(err.contains("chain of more than 16 named signals"), "{err}");

        // 15 non-formula signals followed by a stored formula signal: length 16.
        let mut signals = Vec::new();
        for i in 0..15 {
            signals.push(format!(
                r#""s{i}":{{"curve":{{"input":"{}","points":[[0,0],[1,1]]}}}}"#,
                if i + 1 < 15 {
                    format!("s{}", i + 1)
                } else {
                    "s15".to_string()
                }
            ));
        }
        signals.push(r#""s15":{"formula":"val{f}"}"#.to_string());
        signals.push(r#""f":{"formula":"1"}"#.to_string());
        let text = format!(
            r#"{{"format":1,"id":"curve-to-formula","protocol":6,"signals":{{{}}},"units":[]}}"#,
            signals.join(",")
        );
        assert!(parse_pack(&text).is_ok(), "{:?}", parse_pack(&text).err());
    }

    #[test]
    fn formula_diamonds_stay_cheap_and_non_formula_diamonds_stay_limited() {
        // Each formula reads the next two formulas. Stored reads cost 1, so a
        // wide diamond of formulas stays under the cost limit.
        let n = 24;
        let mut signals = Vec::new();
        for i in 0..n {
            if i + 2 < n {
                signals.push(format!(
                    r#""f{i}":{{"formula":"val{{f{}}} + val{{f{}}}"}}"#,
                    i + 1,
                    i + 2
                ));
            } else {
                signals.push(format!(r#""f{i}":{{"formula":"1"}}"#));
            }
        }
        let text = format!(
            r#"{{"format":1,"id":"formula-diamond","protocol":6,"signals":{{{}}},"units":[]}}"#,
            signals.join(",")
        );
        assert!(parse_pack(&text).is_ok(), "{:?}", parse_pack(&text).err());

        // Each non-formula signal reads the next one twice, so the cost doubles
        // at each level while the chain stays within the depth limit.
        let n = 14;
        let mut signals = Vec::new();
        for i in 0..n {
            if i + 1 < n {
                signals.push(format!(
                    r#""d{i}":{{"math":{{"op":"add","args":["d{}","d{}"]}}}}"#,
                    i + 1,
                    i + 1
                ));
            } else {
                signals.push(format!(r#""d{i}":{{"const":1}}"#));
            }
        }
        let text = format!(
            r#"{{"format":1,"id":"math-diamond","protocol":6,"signals":{{{}}},"units":[]}}"#,
            signals.join(",")
        );
        let err = parse_pack(&text).expect_err("non-formula diamond is costly");
        assert!(err.contains("more than 4096"), "{err}");
    }

    #[test]
    fn formula_signals_step_s_curves_and_feedback_load_cleanly() {
        let json = r#"{
            "format": 1,
            "id": "formula-test",
            "protocol": 6,
            "step_s": 0.2,
            "curves": {
                "faults": { "points": [[0, 0], [0.7, 1], [0.9, 2]], "interp": "step" }
            },
            "signals": {
                "walk": { "formula": "FEEDBACK(val{walk}:0) + RANDOM(curve='faults')" }
            },
            "units": []
        }"#;
        let pack = parse_pack(json).expect("valid formula pack");
        assert!((pack.step_s - 0.2).abs() < 1e-12);
        assert_eq!(
            pack.curves.curve("faults").map(|(_, k)| k),
            Some(caruspex_equation::CurveKind::Step)
        );
    }

    #[test]
    fn formula_loader_validates_variant_formula_curves_and_feedback_refs() {
        let bad_curve = r#"{
            "format": 1,
            "id": "var-curve",
            "protocol": 6,
            "signals": { "x": 1 },
            "variants": {
                "v1": {
                    "signals": { "x": { "formula": "RANDOM(curve='missing')" } }
                }
            },
            "units": []
        }"#;
        let err = parse_pack(bad_curve).unwrap_err();
        assert!(err.contains("unknown curve"), "err={err}");

        let bad_fb = r#"{
            "format": 1,
            "id": "var-fb",
            "protocol": 6,
            "signals": { "x": 1 },
            "variants": {
                "v1": {
                    "signals": { "x": { "formula": "FEEDBACK(val{nope}:0)" } }
                }
            },
            "units": []
        }"#;
        let err = parse_pack(bad_fb).unwrap_err();
        assert!(err.contains("unknown signal"), "err={err}");
    }

    #[test]
    fn formula_loader_rejects_bad_step_s_disallowed_refs_and_non_feedback_cycles() {
        let bad_step = r#"{ "format": 1, "id": "a", "protocol": 6, "step_s": 2.0, "units": [] }"#;
        assert!(parse_pack(bad_step).is_err());

        let bad_ref = r#"{
            "format": 1, "id": "b", "protocol": 6,
            "signals": { "s": { "formula": "[012F] + 1" } },
            "units": []
        }"#;
        assert!(parse_pack(bad_ref).is_err());

        let self_cycle = r#"{
            "format": 1, "id": "c", "protocol": 6,
            "signals": { "s": { "formula": "val{s} + 1" } },
            "units": []
        }"#;
        assert!(parse_pack(self_cycle).is_err());

        let unknown_fb = r#"{
            "format": 1, "id": "d", "protocol": 6,
            "signals": { "s": { "formula": "FEEDBACK(val{missing}:0)" } },
            "units": []
        }"#;
        assert!(parse_pack(unknown_fb).is_err());

        let unknown_curve = r#"{
            "format": 1, "id": "e", "protocol": 6,
            "signals": { "s": { "formula": "RANDOM(curve='nope')" } },
            "units": []
        }"#;
        assert!(parse_pack(unknown_curve).is_err());
    }

    #[test]
    fn unknown_signals_rejected_by_default_and_allowed_with_override() {
        let base = r#"{
            "format": 1,
            "id": "unk-test",
            "protocol": "6",
            "battery_volts": { "signal": "missing_batt" },
            "units": [
                {
                    "name": "ECM",
                    "request_header": "7E0",
                    "response_header": "7E8",
                    "mode01": {
                        "supported": ["0C"],
                        "values": { "0C": { "signal": "missing_reply", "encode": "u16" } }
                    },
                    "diagnostics": {
                        "freeze_frames": {
                            "pids": ["0C"],
                            "frames": [
                                {
                                    "frame": 0,
                                    "before_clear": {
                                        "at_run_s": 1.0,
                                        "code": "P0171",
                                        "set": { "missing_ff": 1.0 }
                                    }
                                }
                            ]
                        }
                    }
                }
            ],
            "signals": {
                "f": { "formula": "val{missing_formula} + 1" },
                "fb": { "formula": "FEEDBACK(val{missing_fb}:5)" }
            },
            "events": [
                { "at_s": 1, "set_signal": { "signal": "missing_ev", "value": 5 } }
            ]
        }"#;
        // Rejected by default, even when accept_problems is true.
        let err = VehiclePack::from_json_with(base, true).unwrap_err();
        let msg = err.to_string();
        for name in [
            "missing_batt",
            "missing_reply",
            "missing_ff",
            "missing_formula",
            "missing_fb",
            "missing_ev",
        ] {
            assert!(msg.contains(name), "expected {name} in error: {msg}");
        }

        // Allowed when allow_unknown_signals is true, and runtime still gives no value.
        let with_override = base.replacen(
            r#""id": "unk-test","#,
            r#""id": "unk-test", "allow_unknown_signals": true,"#,
            1,
        );
        let pack = std::sync::Arc::new(
            VehiclePack::from_json(&with_override).expect("pack with override loads"),
        );
        assert!(pack.allow_unknown_signals);
        assert!(pack.check_signals(&["missing_outside"]).is_ok());

        let mut rt = crate::pack::PackRuntime::new(pack, 1, 0.0);
        rt.advance_time(2.0);
        assert!(rt.signal("f", 2.0).is_nan());
        assert_eq!(rt.signal("fb", 2.0), 5.0);
        assert!(rt.signal("missing_ev", 2.0).is_nan());
        assert!(
            rt.request(
                crate::pack::Protocol::Can11_500,
                &[0x07, 0xE0],
                &[0x01, 0x0C],
                2.0
            )
            .is_empty()
        );

        // Non-boolean allow_unknown_signals is a fatal error.
        let bad = base.replacen(
            r#""id": "unk-test","#,
            r#""id": "unk-test", "allow_unknown_signals": "yes","#,
            1,
        );
        let err = VehiclePack::from_json_with(&bad, true).unwrap_err();
        assert!(
            err.to_string().contains("allow_unknown_signals"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn all_shipped_packs_load_with_unknown_signal_rejection() {
        for bp in crate::pack::builtin_packs() {
            let loaded = VehiclePack::from_json_with(bp.json, false)
                .unwrap_or_else(|e| panic!("built-in pack {} failed: {e}", bp.id));
            assert!(
                loaded.problems.is_empty(),
                "built-in pack {} had problems: {:?}",
                bp.id,
                loaded.problems
            );
        }
    }
}

#[cfg(test)]
mod note_tests {
    use super::*;
    use crate::pack::PackRuntime;
    use std::sync::Arc;

    /// A pack with a "note" on the pack, a unit, a reply, a field, a curve,
    /// signals, a constant, an event, an event action and a variant.
    const WITH_NOTES: &str = r#"{
      "format": 1, "id": "notes", "protocol": "6", "note": "the pack",
      "curves": {"c": {"points": [[0, 0], [1, 10]], "note": "a curve"}},
      "signals": {
        "k": {"const": 3, "note": "a constant"},
        "a": {"formula": "val{k} + RANDOM()", "note": "a formula signal"},
        "b": {"formula": "val{a} * 2 + SMOOTHNOISE(RANDOM():2)"},
        "n": {"noise": {"amplitude": 1, "note": "noise"}, "note": "a noise signal"}
      },
      "events": [
        {"at_s": 1, "note": "an event", "set_signal": {"signal": "k", "value": 4, "note": "an action"}}
      ],
      "variants": {"v": {"note": "a variant", "signals": {"k": {"const": 5, "note": "variant constant"}}}},
      "units": [{"name": "ECM", "request_header": "7E0", "response_header": "7E8", "note": "a unit",
        "mode01": {"supported": ["0C"], "note": "mode 01",
          "values": {"0C": {"fields": [{"bytes": 2, "signal": "b", "note": "a field"}], "note": "a reply"}}}}]
    }"#;

    fn without_notes(text: &str) -> String {
        fn strip(v: &mut serde_json::Value) {
            match v {
                serde_json::Value::Object(m) => {
                    m.remove("note");
                    for x in m.values_mut() {
                        strip(x);
                    }
                }
                serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
                _ => {}
            }
        }
        let mut v: serde_json::Value = serde_json::from_str(text).expect("json");
        strip(&mut v);
        v.to_string()
    }

    fn run(pack: &VehiclePack) -> Vec<u64> {
        let pack = Arc::new(pack.clone());
        let mut rt = PackRuntime::new(Arc::clone(&pack), 42, 0.0);
        let names: Vec<String> = pack.signals.keys().cloned().collect();
        let mut out = Vec::new();
        for k in 0..=40 {
            let t = k as f64 * pack.step_s;
            rt.advance_time(t);
            for name in &names {
                out.push(rt.signal(name, t).to_bits());
            }
        }
        out
    }

    #[test]
    fn note_is_accepted_on_every_pack_object() {
        let loaded = VehiclePack::from_json_with(WITH_NOTES, false)
            .unwrap_or_else(|e| panic!("notes refused: {e}"));
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    }

    #[test]
    fn note_does_not_change_seed_42_output() {
        let with = VehiclePack::from_json(WITH_NOTES).expect("with notes");
        let without = VehiclePack::from_json(&without_notes(WITH_NOTES)).expect("without notes");
        let a = run(&with);
        assert!(a.iter().any(|b| *b != 0), "no values");
        assert_eq!(a, run(&without));
        let with_v = with.with_variant("v").expect("variant");
        let without_v = without.with_variant("v").expect("variant");
        assert_eq!(run(&with_v), run(&without_v));
    }

    #[test]
    fn a_note_that_is_not_a_string_and_other_unknown_fields_are_reported() {
        let text = r#"{"format":1,"id":"x","protocol":"6","units":[],
            "signals":{"a":{"const":1,"note":5},"b":{"const":1,"notes":"x"}}}"#;
        let err = VehiclePack::from_json_with(text, false).expect_err("problems");
        let found = &err.problems;
        assert!(
            found
                .iter()
                .any(|p| p.path == "signals.a.note" && p.message.contains("must be a string")),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|p| p.path == "signals.b.notes" && p.message.contains("unknown field")),
            "{found:?}"
        );
    }
}

#[test]
fn note_in_the_middle_of_a_signals_or_curves_map_is_a_clear_error() {
    let cases = [
        (
            r#"{"format":1,"id":"x","protocol":"6","units":[],
                "signals":{"a":{"const":1},"note":"misplaced","b":{"const":2}}}"#,
            "signals.note",
            "signal",
        ),
        (
            r#"{"format":1,"id":"x","protocol":"6","units":[],
                "signals":{"a":{"const":1}},
                "variants":{"v":{"signals":{"note":"misplaced","a":{"const":2}}}}}"#,
            "variants.v.signals.note",
            "signal",
        ),
        (
            r#"{"format":1,"id":"x","protocol":"6","units":[],
                "curves":{"c":{"points":[[0,0],[1,1]]},"note":"misplaced"}}"#,
            "pack.curves.note",
            "curve",
        ),
    ];
    for (text, path, what) in cases {
        let err = VehiclePack::from_json_with(text, false).expect_err("misplaced note");
        let found = &err.problems;
        assert!(
            found.iter().any(|p| p.path == path
                && p.message
                    .contains(&format!("\"note\" belongs inside a {what} definition"))
                && !p.message.contains("expected")),
            "{path}: {found:?}"
        );
        assert!(
            !found
                .iter()
                .any(|p| p.path == path && p.message.contains("must be")),
            "{path}: {found:?}"
        );
    }
}

#[test]
fn note_longer_than_1024_bytes_is_reported() {
    let long = "n".repeat(1025);
    let text = format!(
        r#"{{"format":1,"id":"x","protocol":"6","units":[],
            "signals":{{"a":{{"const":1,"note":"{long}"}}}}}}"#
    );
    let err = VehiclePack::from_json_with(&text, false).expect_err("long note");
    assert!(
        err.problems.iter().any(|p| p.path == "signals.a.note"
            && p.message.contains("must not be longer than 1024 bytes")),
        "{:?}",
        err.problems
    );
    let ok = "n".repeat(1024);
    let text = format!(
        r#"{{"format":1,"id":"x","protocol":"6","units":[],
            "signals":{{"a":{{"const":1,"note":"{ok}"}}}}}}"#
    );
    let loaded = VehiclePack::from_json_with(&text, false)
        .unwrap_or_else(|e| panic!("1024 byte note refused: {e}"));
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
}

#[cfg(test)]
mod tmp_warning_tests {
    use super::*;

    fn warnings(text: &str) -> Vec<String> {
        let loaded = parse_pack_with(text, false).unwrap_or_else(|e| panic!("refused: {e}"));
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
        loaded
            .warnings
            .iter()
            .map(|w| format!("{}: {}", w.path, w.message))
            .collect()
    }

    const HEAD: &str = r#""format": 1, "id": "w", "protocol": "6",
        "units": [{"name": "ecu", "request_header": "7E0", "response_header": "7E8",
          "mode01": {"values": {"0C": {"fields": [{"bytes": 2, "signal": "rpm"}]}}}}],"#;

    #[test]
    fn a_tmp_signal_that_nothing_reads_is_a_warning() {
        let text = format!(
            r#"{{{HEAD} "signals": {{"rpm": {{"const": 800}}, "tmp_unused": {{"const": 1}}}}}}"#
        );
        let w = warnings(&text);
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].starts_with("signals.tmp_unused:"), "{w:?}");
        assert!(w[0].contains("nothing reads it"), "{w:?}");
    }

    #[test]
    fn a_tmp_signal_read_by_a_formula_or_a_variant_is_no_warning() {
        let text = format!(
            r#"{{{HEAD} "signals": {{"rpm": {{"formula": "val{{tmp_a}} + val{{tmp_v}}"}},
              "tmp_a": {{"const": 1}}, "tmp_v": {{"const": 2}}}},
              "variants": {{"v": {{"signals": {{"rpm": {{"formula": "val{{tmp_v}}"}}}}}}}}}}"#
        );
        assert!(warnings(&text).is_empty(), "{:?}", warnings(&text));
    }

    #[test]
    fn a_command_or_an_event_that_reads_a_tmp_signal_directly_is_a_warning() {
        let text = r#"{"format": 1, "id": "w", "protocol": "6",
          "units": [{"name": "ecu", "request_header": "7E0", "response_header": "7E8",
            "mode01": {"values": {"0C": {"fields": [{"bytes": 2, "signal": "tmp_rpm"}]}}}}],
          "signals": {"tmp_rpm": {"const": 800}, "tmp_flag": {"const": 1}},
          "events": [{"at_s": 1, "set_signal": {"signal": "tmp_flag", "value": 2}}]}"#;
        let w = warnings(text);
        assert_eq!(w.len(), 2, "{w:?}");
        assert!(
            w.iter()
                .any(|x| x.contains("\"tmp_rpm\"") && x.contains("command")),
            "{w:?}"
        );
        assert!(
            w.iter()
                .any(|x| x.contains("\"tmp_flag\"") && x.contains("event")),
            "{w:?}"
        );
    }

    #[test]
    fn a_warning_does_not_stop_the_pack() {
        let text = format!(
            r#"{{{HEAD} "signals": {{"rpm": {{"const": 800}}, "tmp_unused": {{"const": 1}}}}}}"#
        );
        assert!(VehiclePack::from_json(&text).is_ok());
    }

    #[test]
    fn ambiguous_power_in_pack_formula_warns_but_parenthesized_does_not() {
        let bad = format!(
            r#"{{{HEAD} "signals": {{"rpm": {{"const": 800}}, "x": {{"const": 3}}, "y": {{"formula": "1 - val{{x}}^2"}}}}}}"#
        );
        let w = warnings(&bad);
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(
            w[0].starts_with("signals.y:") && w[0].contains("Torque precedence"),
            "{w:?}"
        );
        assert!(parse_pack_with(&bad, false).is_ok());

        let good = format!(
            r#"{{{HEAD} "signals": {{"rpm": {{"const": 800}}, "x": {{"const": 3}}, "y": {{"formula": "1 - (val{{x}}^2)"}}}}}}"#
        );
        assert!(warnings(&good).is_empty(), "{:?}", warnings(&good));
    }

    #[test]
    fn start_value_lint_only_concerns_functions_that_need_a_start() {
        let pack = |formula: &str| {
            format!(
                r#"{{{HEAD} "signals": {{"rpm": {{"const": 800}}, "x": {{"const": 1}}, "y": {{"formula": "{formula}"}}}}}}"#
            )
        };
        for formula in [
            "HOLD(val{x}:1)",
            "LATCH(val{x}:0)",
            "STATEPREV(val{x})",
            "RDLY(1:val{x})",
            "TDLY(1:val{x})",
            "FEEDBACK(val{x}:0)",
            "STATE(0:val{x}=1)",
        ] {
            let w = warnings(&pack(formula));
            assert!(w.is_empty(), "{formula}: {w:?}");
        }
        for formula in ["FEEDBACK(val{x})", "STATE()"] {
            let refused = match parse_pack_with(&pack(formula), false) {
                Err(_) => true,
                Ok(loaded) => !loaded.problems.is_empty(),
            };
            assert!(refused, "{formula} should be refused without a start value");
        }
    }

    #[test]
    fn the_shipped_packs_produce_no_tmp_warnings() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("packs");
        let mut seen = 0;
        for entry in std::fs::read_dir(&dir).expect("packs dir") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "json") {
                let text = std::fs::read_to_string(&path).expect("pack");
                let w = warnings(&text);
                assert!(w.is_empty(), "{}: {w:?}", path.display());
                seen += 1;
            }
        }
        assert!(seen >= 13, "{seen} packs");
    }
    #[test]
    fn a_loop_through_an_event_is_refused_and_feedback_breaks_it() {
        let looped = r#"{
            "format": 1, "id": "event-loop", "protocol": 6,
            "signals": {
                "a": { "formula": "val{b} + 1" },
                "b": { "formula": "1" }
            },
            "events": [
                { "at_s": 1, "set_signal": { "signal": "b", "value": "val{a}" } }
            ],
            "units": []
        }"#;
        let err = parse_pack(looped).unwrap_err();
        assert!(err.contains("cycle"), "{err}");
        assert!(err.contains("events[0]"), "{err}");
        assert!(err.contains("a") && err.contains("b"), "{err}");

        let delayed = r#"{
            "format": 1, "id": "event-feedback", "protocol": 6,
            "signals": {
                "a": { "formula": "val{b} + 1" },
                "b": { "formula": "1" }
            },
            "events": [
                { "at_s": 1, "set_signal": { "signal": "b", "value": "FEEDBACK(val{a}:0)" } }
            ],
            "units": []
        }"#;
        parse_pack(delayed).expect("FEEDBACK breaks the event loop");
    }

    #[test]
    fn a_loop_through_diagnostics_is_refused() {
        let pack = r#"{
            "format": 1, "id": "diag-loop", "protocol": 6,
            "signals": {
                "clock": { "formula": "val{since} + 1" },
                "since": { "diag": { "unit": "ECM", "metric": "time_since_clear" } }
            },
            "units": [
                {
                    "name": "ECM",
                    "request_header": "7E0",
                    "response_header": "7E8",
                    "diagnostics": { "clock": "clock" }
                }
            ]
        }"#;
        let err = parse_pack(pack).unwrap_err();
        assert!(err.contains("cycle"), "{err}");
    }

    #[test]
    fn a_feedback_loop_between_formula_signals_is_accepted() {
        let pack = r#"{
            "format": 1, "id": "fb", "protocol": 6,
            "signals": {
                "a": { "formula": "FEEDBACK(val{b}:0) + 1" },
                "b": { "formula": "val{a} + 1" }
            },
            "units": []
        }"#;
        parse_pack(pack).expect("FEEDBACK breaks the loop");
    }
}

#[cfg(test)]
mod costly_distribution_tests {
    use super::*;

    fn warnings(text: &str) -> Vec<String> {
        parse_pack_with(text, false)
            .unwrap_or_else(|e| panic!("refused: {e}"))
            .warnings
            .into_iter()
            .map(|w| format!("{}: {}", w.path, w.message))
            .collect()
    }

    #[test]
    fn constant_costly_distribution_calls_warn_at_load() {
        let text = r#"{"format":1,"id":"cost","protocol":"6","units":[],
          "signals":{
            "a":{"formula":"POISSON(100000)"},
            "b":{"formula":"GAMMA(20000:1)"},
            "c":{"formula":"BINOMIAL(50000:0.5)"},
            "d":{"formula":"POISSON(3)"},
            "e":{"formula":"POISSON(val{d})"}
          }}"#;
        let w = warnings(text);
        assert!(
            w.iter()
                .any(|m| m.starts_with("signals.a:") && m.contains("POISSON")),
            "{w:?}"
        );
        assert!(
            w.iter()
                .any(|m| m.starts_with("signals.b:") && m.contains("GAMMA")),
            "{w:?}"
        );
        assert!(
            w.iter()
                .any(|m| m.starts_with("signals.c:") && m.contains("BINOMIAL")),
            "{w:?}"
        );
        assert!(!w.iter().any(|m| m.starts_with("signals.d:")), "{w:?}");
        assert!(!w.iter().any(|m| m.starts_with("signals.e:")), "{w:?}");
    }
}
