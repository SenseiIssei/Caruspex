//! Custom values: anything a car offers beyond the standard OBD PIDs.
//!
//! Makers keep the interesting values behind their own identifiers: service
//! 22 (UDS, read data by identifier) or service 21 (KWP2000, read data by
//! local identifier), often on a control unit other than the engine. The
//! battery management of an electric car is the typical case: state of
//! health, cell voltages and temperatures are nowhere in standard OBD.
//!
//! A custom value says whom to ask (header), what to ask (request) and how to
//! turn the answer into a number (equation). The format is the one of Torque
//! Pro, which the community uses to share such values, so existing lists can
//! be imported directly:
//!
//! ```text
//! Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header
//! State of health,SOH,220105,((Z<8)+AA)/10,0,100,%,7E4
//! ```
//!
//! The equation sees the data bytes of the positive answer as A, B, C, ...
//! Z, AA, AB, ... where A is the first byte after the echoed service and
//! identifier (for 220105 the answer starts 62 01 05, so A is the byte after
//! that).
//!
//! Supported in equations (case does not matter):
//!
//! - numbers: 12, 0.5, .25
//! - bytes: A .. Z, AA .. ZZ
//! - arithmetic: + - * / and parentheses, unary minus
//! - shifts: `x<n` and `x>n` shift the integer part of x by n bits. Not in
//!   the official Torque documentation, but used by the widely shared EV
//!   lists and accepted by Torque. They bind weaker than + and -, as in C:
//!   (A<8)+B, not A<8+B.
//! - bits: {x:n} and BIT(x:n) extract bit n of any expression x (0 or 1)
//! - functions: SIGNED(x) or SIGNED8(x): x as 8-bit two's complement;
//!   SIGNED16(x), SIGNED24(x), SIGNED32(x): the same with more bits;
//!   INT16(a:b), INT24(a:b:c), INT32(a:b:c:d): bytes joined, most
//!   significant first, unsigned; MIN(a:b), MAX(a:b), ABS(x), INT(x) (drops
//!   the fraction)
//!
//! - conditions, texts and missing values: `if .. then .. else ..`, `lt le gt
//!   ge eq ne`, `and or not`, `COALESCE`, `HAS`, `STR`, `NUM`, `CONCAT` and
//!   more. docs/equations.md lists all of it.
//!
//! Stateful functions (`AVG`, `RAVG`, `TAVG`, `EWMAF`, `RDLY`, `TDLY`,
//! `TOT`, `INTEGRAL`, `RATE`, `RMIN`, `RMAX`, `SLEW`, `TMED`, `HOLD`, `LATCH`) keep
//! per-PID history in an [`EquationState`] across live polling rounds.
//! Not supported, and reported as an error: FLOAT32.
//!
//! Our own lists may carry a ninth column "Response" with the id the control
//! unit answers on. It matters where it is not header + 8, for example on the
//! Renault-Nissan battery controller (79B answers on 7BB).
//!
//! Values the car broadcasts by itself have the request "CAN132" (CAN plus an
//! 11-bit id) and a DBC signal as equation, "DBC:start|len@order+(factor,offset)"
//! with an optional multiplexer " mN@s|l" and optional names for single values
//! " = 6:R 7:P". They are listened for, not asked.

use caruspex_data::ecu_addresses::EcuDefinition;
use caruspex_data::pids::PidCategory;
use caruspex_i18n::l;
use caruspex_link::guard::only_reads;

// The equations, the Torque CSV format and the reading from the car.
mod chains;
mod csv;
mod equation;
mod reader;
mod references;

pub use chains::{
    ChainStage, ChainTarget, CycleError, ExclusiveHelperMap, LegacySelfRef, LocalHelper,
    OutsideConsumer, StageValues, chains_in_cycles, check_cycles, convert_stage_unit,
    detect_legacy_self_refs, exclusive_helpers,
};
pub use csv::{legacy_header_allowed, parse_request_hex, parse_torque_csv, write_torque_csv};
pub use equation::{
    CAR_KEY_BASE, CarSetting, CarSettings, CarValue, CurveSample, EquationFault, EquationState,
    EquationValue, EquationValues, LookupTables, TorqueEquation, curve_owner, peek_curve_samples,
    start_curve_samples, take_curve_samples,
};
pub use reader::{
    CustomPidReader, CustomReading, DirectAsk, UnitAnswer, read_custom, single_unit, values_by_unit,
};
pub use references::{Ambiguity, Sources, ambiguities, equation_sources, standard_pid};

/// Keys of custom values in `LiveValue::key`. OBD keys are pid | (sub << 8)
/// and stay far below these ranges, so both can share one series map.
/// Values of the built-in packs.
pub const PACK_KEY_BASE: i32 = 0x10_0000;
/// Values imported from a file.
pub const USER_KEY_BASE: i32 = 0x20_0000;

/// Why a request may not be used for a value, `None` if it may. A list of
/// values can come from anybody and is asked over and over, so it gets only
/// what reads ([`only_reads`]). Sessions (10) and tester present (3E) give no
/// value and are refused as well.
pub(crate) fn refused_request(request: &[u8]) -> Option<String> {
    let service = request.first().copied().unwrap_or_default();
    if only_reads(request) && !matches!(service, 0x10 | 0x3E) {
        return None;
    }
    Some(
        l(
            "Nicht erlaubt: Der Dienst %1 steht nicht auf der Liste der Anfragen, die nur lesen. Ein Messwert darf im Auto nichts ändern.",
            "Not allowed: service %1 is not on the list of requests that only read. A value must not change anything in the car.",
        )
        .replace("%1", &format!("{service:02X}")),
    )
}

pub const fn is_custom_key(key: i32) -> bool {
    key >= PACK_KEY_BASE
}

/// Extended addressing: a byte in front of every frame names the control
/// unit. BMW asks unit 12 at 6F1, its answers begin with the tester, F1;
/// Toyota's unit 2A at 750 repeats its own byte (mixed addressing, ISO
/// 15765-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddressBytes {
    /// In front of every request.
    pub target: u8,
    /// In front of every answer.
    pub tester: u8,
}

/// The results that mean "no value": many control units answer with a fixed
/// pattern when they have nothing to say, such as a tire sensor that has not
/// reported yet. The number would be wrong, so it is never shown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NoValue {
    /// Results up to this one (OBDb's nullmin).
    pub from_below: Option<f64>,
    /// Results from this one on (OBDb's nullmax).
    pub from_above: Option<f64>,
}

impl NoValue {
    /// Whether this result means "no value", compared as OBDb's decoder does.
    pub fn covers(&self, value: f64) -> bool {
        self.from_below.is_some_and(|n| value <= n + f64::EPSILON)
            || self.from_above.is_some_and(|n| value >= n - f64::EPSILON)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomPid {
    pub name: String,
    pub short_name: String,
    /// Hex, normalized: "220101", "2101", "015C". Or "CAN132" for a value the
    /// car broadcasts by itself.
    pub request: String,
    /// Request id, e.g. "7E4"; empty = functional OBD addressing.
    pub header: String,
    /// Response id; empty = header + 8 (11 bit) or the swapped 29-bit address
    /// (18DA44F1 -> 18DAF144).
    pub response: String,
    pub equation: String,
    pub min_value: f64,
    pub max_value: f64,
    pub unit: String,
    /// Id of the built-in pack, empty for imported values.
    pub pack: String,
    /// Where the definition comes from.
    pub source: String,
    /// Series id, see [`PACK_KEY_BASE`].
    pub key: i32,
    pub category: PidCategory,
    /// The diagnostic session the request needs: 0 for the default one,
    /// 0x03 for the extended session (ISO 14229), which the reader enters
    /// only through [`ExtendedSessions`].
    pub session: u8,
    /// Set when the control unit needs extended addressing.
    pub address_bytes: Option<AddressBytes>,
    /// The results that mean the car has no value here.
    pub no_value: NoValue,
}

impl CustomPid {
    /// Whether reading this value asks one of these control units: by its own
    /// address, or at the broadcast address with only its answer taken.
    pub fn asks_one_of(&self, units: &[EcuDefinition]) -> bool {
        let id = |text: &str| u32::from_str_radix(text, 16).ok();
        units.iter().any(|unit| {
            id(&self.header) == Some(unit.request) || id(&self.response) == Some(unit.response)
        })
    }
}

impl Default for CustomPid {
    fn default() -> Self {
        Self {
            name: String::new(),
            short_name: String::new(),
            request: String::new(),
            header: String::new(),
            response: String::new(),
            equation: String::new(),
            min_value: 0.0,
            max_value: 0.0,
            unit: String::new(),
            pack: String::new(),
            source: String::new(),
            key: 0,
            category: PidCategory::Custom,
            session: 0,
            address_bytes: None,
            no_value: NoValue::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// Small text helpers
// ---------------------------------------------------------------------------

fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\r', '\n'])
}

fn is_hex_text(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_hexdigit())
}

fn strip_hex_prefix(s: &str) -> &str {
    if s.len() >= 2 && s.as_bytes()[0] == b'0' && matches!(s.as_bytes()[1], b'x' | b'X') {
        &s[2..]
    } else {
        s
    }
}

/// C `isspace` in the C locale.
fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
}

/// A decimal number in the C locale: optional sign, digits, optional point
/// and fraction, optional exponent. Locale independent on purpose: the GUI
/// may run under a German one where the point is a comma. The syntax is
/// checked here; the value itself comes from the standard library, which
/// rounds correctly, so "8.354" is exactly the double other programs read
/// (the OBDb import relies on that).
fn parse_number(text: &str) -> Option<f64> {
    let t = trim(text);
    let s = t.as_bytes();
    let mut i = 0;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        i += 1;
    }
    let mut digits = false;
    while i < s.len() && s[i].is_ascii_digit() {
        i += 1;
        digits = true;
    }
    if i < s.len() && s[i] == b'.' {
        i += 1;
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
            digits = true;
        }
    }
    if !digits {
        return None;
    }
    if i < s.len() && (s[i] == b'e' || s[i] == b'E') {
        i += 1;
        if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
            i += 1;
        }
        let mut exp_digits = false;
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
            exp_digits = true;
        }
        if !exp_digits {
            return None;
        }
    }
    if i != s.len() {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// The opposite, also independent of the locale: `%.10g`.
fn format_number(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value < 0.0 { "-inf" } else { "inf" }.to_string();
    }
    if value == 0.0 {
        return if value.is_sign_negative() { "-0" } else { "0" }.to_string();
    }
    // Ten significant digits, rounded correctly; the exponent decides between
    // fixed and scientific notation, as %g does.
    let scientific = format!("{value:.9e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let trim_zeros = |s: &str| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if !(-4..10).contains(&exponent) {
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", trim_zeros(mantissa), exponent.abs())
    } else {
        let decimals = (9 - exponent).max(0) as usize;
        trim_zeros(&format!("{value:.decimals$}"))
    }
}

fn line_text(line: usize) -> String {
    format!("{}{line}: ", l("Zeile ", "Line "))
}

#[cfg(test)]
mod tests {
    use super::{format_number, parse_number};

    #[test]
    fn numbers_are_written_like_printf_g_with_ten_digits() {
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(100.0), "100");
        assert_eq!(format_number(-0.25), "-0.25");
        assert_eq!(format_number(1234.5), "1234.5");
        assert_eq!(format_number(16777215.0), "16777215");
        assert_eq!(format_number(1.0 / 3.0), "0.3333333333");
        assert_eq!(format_number(1.0e10), "1e+10");
        assert_eq!(format_number(0.0001), "0.0001");
        assert_eq!(format_number(0.00001), "1e-05");
        assert_eq!(format_number(123456789012.0), "1.23456789e+11");
    }

    #[test]
    fn numbers_are_read_independent_of_the_locale() {
        assert_eq!(parse_number(" 1.5 "), Some(1.5));
        assert_eq!(parse_number("-230"), Some(-230.0));
        assert_eq!(parse_number("1e3"), Some(1000.0));
        assert_eq!(parse_number("1,5"), None);
        assert_eq!(parse_number("e3"), None);
        assert_eq!(parse_number("low"), None);
    }
}

#[cfg(test)]
mod curve_sample_tests {
    use super::equation::{LookupTables, TorqueEquation, start_curve_samples, take_curve_samples};
    use std::collections::BTreeMap;

    #[test]
    fn a_named_curve_notes_its_input_and_output_only_while_noting_is_on() {
        let mut raw = BTreeMap::new();
        // 0 V = 0 %, 5 V = 100 %.
        raw.insert("sender".to_string(), vec![[0.0, 0.0], [5.0, 100.0]]);
        let tables = LookupTables::from_raw(raw);
        // A*5/255 is the input of the curve; +10 is math after it.
        let eq = TorqueEquation::new("INTERP(A*5/255:'sender')+10");
        let data = [51u8];

        let _ = take_curve_samples();
        eq.value_with_tables(&data, &super::equation::NoValues, None, 7, 0.0, &tables)
            .unwrap();
        assert!(take_curve_samples().is_empty());

        start_curve_samples();
        let shown = eq
            .value_with_tables(&data, &super::equation::NoValues, None, 7, 0.0, &tables)
            .unwrap()
            .number()
            .unwrap();
        let samples = take_curve_samples();
        assert_eq!(samples.len(), 1, "{samples:?}");
        assert_eq!(samples[0].name, "sender");
        assert!((samples[0].x - 1.0).abs() < 1e-9, "{samples:?}");
        assert!((samples[0].y - 20.0).abs() < 1e-9, "{samples:?}");
        assert!((shown - 30.0).abs() < 1e-9, "{shown}");
        assert_eq!(samples[0].pid_key, 7);
    }

    #[test]
    fn an_inline_curve_notes_its_input_and_a_chain_stage_notes_its_standard_pid() {
        let tables = LookupTables::from_raw(BTreeMap::new());
        let eq = TorqueEquation::new("INTERP(A:0=0:255=100)");
        start_curve_samples();
        eq.value_with_tables(&[51u8], &super::equation::NoValues, None, 9, 0.0, &tables)
            .unwrap();
        {
            let _owner = super::equation::curve_owner(0x2F);
            eq.value_with_tables(&[102u8], &super::equation::NoValues, None, -5, 0.0, &tables)
                .unwrap();
        }
        let samples = take_curve_samples();
        assert_eq!(samples.len(), 2, "{samples:?}");
        assert_eq!(samples[0].name, "");
        assert!((samples[0].x - 51.0).abs() < 1e-9, "{samples:?}");
        assert!((samples[0].y - 20.0).abs() < 1e-9, "{samples:?}");
        assert_eq!((samples[0].pid_key, samples[0].owner), (9, 9));
        assert_eq!((samples[1].pid_key, samples[1].owner), (-5, 0x2F));
    }
}
