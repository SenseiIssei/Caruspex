//! Core texts in the units of the reader: miles, Fahrenheit, psi and mpg.
//!
//! The rules, the measured values and the texts stay metric. A text is
//! converted when it is put together, before its numbers are filled in: the
//! measured ones with all their digits, the fixed ones ("80 to 105 °C") in
//! the text itself. This works on the text of every language, so no
//! translation has to be written twice.
//!
//! The pages convert by the same factors (app/src/lib/units.ts).

use std::borrow::Cow;
use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

/// The units a reader knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Units {
    #[default]
    Metric,
    Us,
    /// Miles on the road, everything else metric.
    Uk,
}

impl Units {
    /// The word the settings and the page use; metric if it is none.
    pub fn from_key(key: &str) -> Self {
        match key {
            "us" => Self::Us,
            "uk" => Self::Uk,
            _ => Self::Metric,
        }
    }

    fn from_number(number: u8) -> Self {
        match number {
            1 => Self::Us,
            2 => Self::Uk,
            _ => Self::Metric,
        }
    }
}

// Metric unless the app asks for something else, so the command line and the
// tests read as before.
static CURRENT: AtomicU8 = AtomicU8::new(Units::Metric as u8);

pub fn set_units(units: Units) {
    CURRENT.store(units as u8, Ordering::Relaxed);
}

thread_local! {
    // See OVERRIDE of the language.
    #[allow(clippy::missing_const_for_thread_local)]
    static OVERRIDE: Cell<Option<Units>> = const { Cell::new(None) };
}

pub fn units() -> Units {
    OVERRIDE
        .with(Cell::get)
        .unwrap_or_else(|| Units::from_number(CURRENT.load(Ordering::Relaxed)))
}

/// Runs `f` with other units, on this thread only. For tests.
pub fn with_units<R>(units: Units, f: impl FnOnce() -> R) -> R {
    // Restores the previous state even if `f` panics.
    struct Restore(Option<Units>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.with(|o| o.set(self.0));
        }
    }
    let _restore = Restore(OVERRIDE.with(|o| o.replace(Some(units))));
    f()
}

const MILE: f64 = 1.609344;
const US_GALLON: f64 = 3.785411784;
const UK_GALLON: f64 = 4.54609;
const PSI_IN_KPA: f64 = 6.894757293;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Consumption,
    Speed,
    Distance,
    Celsius,
    Kilopascal,
    Litre,
}

/// How the languages write the units. A longer one stands before the one it
/// begins with.
const SPELLINGS: &[(&str, Unit)] = &[
    ("l/100 km", Unit::Consumption),
    ("ליטר/100 ק\"מ", Unit::Consumption),
    ("km/h", Unit::Speed),
    ("км/год", Unit::Speed),
    ("км/ч", Unit::Speed),
    ("קמ\"ש", Unit::Speed),
    ("km", Unit::Distance),
    ("км", Unit::Distance),
    ("ק\"מ", Unit::Distance),
    ("كم", Unit::Distance),
    ("किमी", Unit::Distance),
    ("公里", Unit::Distance),
    ("°C", Unit::Celsius),
    ("درجة مئوية", Unit::Celsius),
    ("מעלות צלזיוס", Unit::Celsius),
    ("מעלות", Unit::Celsius),
    ("kPa", Unit::Kilopascal),
    ("litres", Unit::Litre),
    ("litros", Unit::Litre),
    ("litre", Unit::Litre),
    ("litri", Unit::Litre),
    ("liter", Unit::Litre),
    ("Liter", Unit::Litre),
    ("لتر", Unit::Litre),
    ("ליטר", Unit::Litre),
    ("लीटर", Unit::Litre),
    ("リットル", Unit::Litre),
    ("리터", Unit::Litre),
    ("公升", Unit::Litre),
    ("升", Unit::Litre),
    ("л", Unit::Litre),
    ("l", Unit::Litre),
];

/// What stands between the two numbers of a range ("80 to 105 °C").
const BETWEEN: &[&str] = &[
    "to", "down", "and", "bis", "auf", "und", "a", "y", "à", "et", "e", "até", "tot", "naar", "en",
    "do", "na", "až", "до", "i", "и", "і", "ila", "ile", "'dan", "'den", "sampai", "hingga", "dan",
    "إلى", "و", "עד", "ל-", "से", "から", "到", "至", "-", "–", "~", "〜",
];

/// A measured value and how many decimals it is shown with.
pub type Measured = (f64, i32);

/// A number of the text, or the hole one is filled into.
struct Number {
    start: usize,
    end: usize,
    kind: Kind,
}

enum Kind {
    /// `%1` or `{}`: the index of the argument.
    Hole(usize),
    /// Its value and the sign between its thousands.
    Fixed(f64, Option<char>),
}

/// The pattern in the units of the reader, `None` if it stays as it is. The
/// holes `%1` to `%9` and `{}` stay in place, their values in `args` are
/// converted along.
pub fn convert(pattern: &str, args: &mut [Option<Measured>]) -> Option<String> {
    convert_to(units(), pattern, args)
}

/// A fixed text without holes in the units of the reader.
pub fn in_units(text: &str) -> Cow<'_, str> {
    convert(text, &mut []).map_or(Cow::Borrowed(text), Cow::Owned)
}

fn convert_to(units: Units, pattern: &str, args: &mut [Option<Measured>]) -> Option<String> {
    if units == Units::Metric {
        return None;
    }
    let mut out = String::with_capacity(pattern.len());
    let mut copied = 0;
    let mut holes = 0;
    let mut at = 0;
    let mut before: Option<Number> = None;
    while let Some(number) = next_number(pattern, at, &mut holes) {
        at = number.end;
        let unit_at = at + space(&pattern[at..]);
        let Some((written, unit)) = unit_at_start(&pattern[unit_at..]) else {
            before = Some(number);
            continue;
        };
        at = unit_at + written.len();
        let first = before
            .take()
            .filter(|b| is_between(&pattern[b.end..number.start]));
        let Some(name) = shown_unit(units, unit) else {
            continue;
        };
        // "70 to 100 km/h (45 to 60 mph)" already says both.
        if in_brackets_too(&pattern[at..]) {
            continue;
        }
        let mut texts = Vec::with_capacity(2);
        for n in first.iter().chain([&number]) {
            match n.kind {
                Kind::Hole(i) => {
                    if let Some((value, decimals)) = args.get_mut(i).and_then(Option::as_mut) {
                        *value = shown(units, unit, *value);
                        // As the pages do it: a psi is a lot.
                        *decimals += i32::from(unit == Unit::Kilopascal);
                    }
                    texts.push(pattern[n.start..n.end].to_string());
                }
                Kind::Fixed(value, thousands) => {
                    texts.push(grouped(fixed(units, unit, value), thousands));
                }
            }
        }
        // Few litres are many miles: the smaller number first again.
        if unit == Unit::Consumption {
            texts.reverse();
        }
        let mut texts = texts.into_iter();
        for n in first.iter().chain([&number]) {
            out.push_str(&pattern[copied..n.start]);
            out.push_str(&texts.next().unwrap_or_default());
            copied = n.end;
        }
        out.push_str(&pattern[copied..unit_at]);
        // A unit written against its number in Japanese or Korean.
        out.push_str(name);
        copied = at;
    }
    if copied == 0 {
        return None;
    }
    out.push_str(&pattern[copied..]);
    Some(out)
}

fn shown_unit(units: Units, unit: Unit) -> Option<&'static str> {
    match (units, unit) {
        (Units::Metric, _) => None,
        (_, Unit::Consumption) => Some("mpg"),
        (_, Unit::Speed) => Some("mph"),
        (_, Unit::Distance) => Some("mi"),
        (Units::Uk, _) => None,
        (Units::Us, Unit::Celsius) => Some("°F"),
        (Units::Us, Unit::Kilopascal) => Some("psi"),
        (Units::Us, Unit::Litre) => Some("gal"),
    }
}

fn shown(units: Units, unit: Unit, value: f64) -> f64 {
    let gallon = if units == Units::Uk {
        UK_GALLON
    } else {
        US_GALLON
    };
    match unit {
        Unit::Consumption => 100.0 * gallon / MILE / value,
        Unit::Speed | Unit::Distance => value / MILE,
        Unit::Celsius => value * 9.0 / 5.0 + 32.0,
        Unit::Kilopascal => value / PSI_IN_KPA,
        Unit::Litre => value / gallon,
    }
}

/// A fixed number is a round one, and stays round: 90 km/h are 55 mph and
/// 160 000 km are 100 000 miles.
fn fixed(units: Units, unit: Unit, value: f64) -> f64 {
    let exact = shown(units, unit, value);
    if unit == Unit::Speed && exact >= 25.0 {
        return (exact / 5.0).round() * 5.0;
    }
    if unit == Unit::Distance && exact >= 1000.0 {
        let step = 10f64.powf(exact.log10().floor());
        let round = (exact / step).round() * step;
        if (round - exact).abs() < 0.02 * exact {
            return round;
        }
        return (exact / step * 10.0).round() * step / 10.0;
    }
    exact.round()
}

fn grouped(value: f64, thousands: Option<char>) -> String {
    let digits = format!("{value:.0}");
    let Some(sign) = thousands else {
        return digits;
    };
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sign);
        }
        out.push(c);
    }
    out
}

fn digits(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_digit).count()
}

/// The next number or hole from `from` on. `holes` counts the `{}`.
fn next_number(text: &str, from: usize, holes: &mut usize) -> Option<Number> {
    let start = from + text[from..].find(|c: char| c.is_ascii_digit() || c == '%' || c == '{')?;
    let rest = &text[start..];
    if rest.starts_with("{}") {
        *holes += 1;
        return Some(Number {
            start,
            end: start + 2,
            kind: Kind::Hole(*holes - 1),
        });
    }
    if let Some(hole) = rest.strip_prefix('%') {
        if digits(hole) == 1 && !hole.starts_with('0') {
            return Some(Number {
                start,
                end: start + 2,
                kind: Kind::Hole(usize::from(hole.as_bytes()[0] - b'1')),
            });
        }
        return next_number(text, start + 1, holes);
    }
    if rest.starts_with('{') {
        return next_number(text, start + 1, holes);
    }
    let mut end = start + digits(rest);
    let mut value = text[start..end].to_string();
    let mut thousands = None;
    while let Some(sign) = text[end..]
        .chars()
        .next()
        .filter(|c| " \u{a0}\u{202f},.".contains(*c))
        && (value.len() <= 3 || thousands.is_some())
        && digits(&text[end + sign.len_utf8()..]) == 3
        && thousands.is_none_or(|t| t == sign)
    {
        let group = end + sign.len_utf8();
        value.push_str(&text[group..group + 3]);
        end = group + 3;
        thousands = Some(sign);
    }
    // A minus belongs to the number, the hyphen of a range or of a Hebrew
    // prefix does not. Chinese and Japanese put no space before it.
    let minus = text[..start]
        .strip_suffix(['-', '\u{2212}'])
        .filter(|before| {
            before
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric() && c != '}' || c >= '\u{2e80}')
        })
        .map(str::len);
    let value = value.parse::<f64>().ok()?;
    Some(Number {
        start: minus.unwrap_or(start),
        end,
        kind: Kind::Fixed(if minus.is_some() { -value } else { value }, thousands),
    })
}

/// The length of one space, also one that does not break.
fn space(text: &str) -> usize {
    text.chars()
        .next()
        .filter(|c| c.is_whitespace())
        .map_or(0, char::len_utf8)
}

fn unit_at_start(text: &str) -> Option<(&'static str, Unit)> {
    SPELLINGS.iter().copied().find(|(written, _)| {
        text.strip_prefix(written).is_some_and(|after| {
            // Not the first letters of another word. Japanese, Korean and
            // Chinese go on without a space.
            after
                .chars()
                .next()
                .is_none_or(|c| c != '/' && (!c.is_alphanumeric() || c >= '\u{2e80}'))
        })
    })
}

fn is_between(text: &str) -> bool {
    // Arabic texts have marks for the direction around a value.
    let mut words = text
        .split(|c: char| c.is_whitespace() || ('\u{2066}'..='\u{2069}').contains(&c))
        .filter(|word| !word.is_empty())
        .peekable();
    words.peek().is_some() && words.all(|word| BETWEEN.contains(&word))
}

/// Whether the same follows in brackets, in the other unit.
fn in_brackets_too(text: &str) -> bool {
    // Turkish has an ending behind the unit: "100 km/h'ye (60 mph'ye)".
    let ending = text
        .strip_prefix('\'')
        .map(|t| t.trim_start_matches(char::is_alphabetic));
    ending
        .unwrap_or(text)
        .trim_start()
        .strip_prefix(['(', '（'])
        .is_some_and(|inner| inner.starts_with(|c: char| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn us(text: &str) -> String {
        convert_to(Units::Us, text, &mut []).unwrap_or_else(|| text.to_string())
    }

    fn uk(text: &str) -> String {
        convert_to(Units::Uk, text, &mut []).unwrap_or_else(|| text.to_string())
    }

    #[test]
    fn fixed_numbers_stay_round() {
        assert_eq!(us("Normal is 80 to 105 °C."), "Normal is 176 to 221 °F.");
        for minus in ["reports -40 °C", "indica \u{2212}40 °C", "显示-40°C"] {
            assert_eq!(us(minus).matches("40").count(), 1, "{minus}");
            assert!(!us(minus).contains("104"), "{minus}");
        }
        assert_eq!(us("ל-50 קמ\"ש"), "ל-30 mph");
        assert_eq!(us("von etwa 90 auf 50 km/h"), "von etwa 55 auf 30 mph");
        assert_eq!(us("oder 160 000 km."), "oder 100 000 mi.");
        assert_eq!(us("80〜105°Cです"), "176〜221°Fです");
        assert_eq!(us("25 to 40 l/100 km"), "6 to 9 mpg");
        assert_eq!(uk("25 to 40 l/100 km"), "7 to 11 mpg");
        assert_eq!(
            us("at least about 70 kPa warm"),
            "at least about 10 psi warm"
        );
    }

    #[test]
    fn what_says_both_or_has_no_such_unit_stays() {
        for text in [
            "a steady 70 to 100 km/h (45 to 60 mph) on",
            "50'den 100 km/h'ye (30'dan 60 mph'ye) kadar",
            "70 % for eight years, 3 kmx, 5 l/x, 100 % and 20 minutes",
            "50 % {",
            "",
        ] {
            assert_eq!(convert_to(Units::Us, text, &mut []), None, "{text}");
        }
        assert_eq!(uk("{} °C and 70 kPa"), "{} °C and 70 kPa");
        assert_eq!(convert_to(Units::Metric, "5 km", &mut []), None);
    }

    #[test]
    fn measured_values_keep_their_digits() {
        let mut args = [Some((12.0, 0)), Some((97.6, 0))];
        let text = convert_to(Units::Us, "After {} minutes only {} °C.", &mut args);
        assert_eq!(text.as_deref(), Some("After {} minutes only {} °F."));
        assert_eq!(args[0], Some((12.0, 0)));
        assert!((args[1].unwrap().0 - 207.68).abs() < 1e-9);

        let mut args = [Some((100_000.0, 0)), Some((250.0, 0))];
        let text = convert_to(Units::Us, "%2 kPa, %1 km", &mut args);
        assert_eq!(text.as_deref(), Some("%2 psi, %1 mi"));
        assert!((args[0].unwrap().0 - 62_137.119).abs() < 0.001);
        assert_eq!(args[1].unwrap().1, 1);
    }

    #[test]
    fn other_units_only_hold_for_the_call() {
        assert_eq!(in_units("5 km"), "5 km");
        assert_eq!(
            with_units(Units::Uk, || in_units("5 km").into_owned()),
            "3 mi"
        );
        assert_eq!(units(), Units::Metric);
        assert_eq!(Units::from_key("us"), Units::Us);
        assert_eq!(Units::from_key("furlongs"), Units::Metric);
    }

    /// The numbers a text shows with a converted unit, sorted.
    fn converted(text: &str) -> (String, Vec<String>) {
        let mut args = [Some((50.0, 0)); 9];
        let out = convert_to(Units::Us, text, &mut args).unwrap_or_else(|| text.to_string());
        let mut numbers = Vec::new();
        let (mut at, mut holes) = (0, 0);
        let mut last: Option<Number> = None;
        while let Some(n) = next_number(&out, at, &mut holes) {
            at = n.end;
            let rest = out[at..].trim_start();
            if let Some(unit) = ["mi", "mph", "°F", "psi", "mpg", "gal"].iter().find(|u| {
                rest.strip_prefix(**u)
                    .is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphabetic()))
            }) {
                let first = last.take().filter(|l| is_between(&out[l.end..n.start]));
                for n in first.iter().chain([&n]) {
                    numbers.push(format!("{} {unit}", &out[n.start..n.end]));
                }
            } else {
                last = Some(n);
            }
        }
        numbers.sort();
        (out, numbers)
    }

    /// Every text of the checks and the advice that names a unit, in every
    /// language: nothing metric is left, and each language says the same
    /// numbers as the English text.
    #[test]
    fn every_language_converts_the_same_numbers() {
        use std::path::Path;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut code = String::new();
        let mut folders = vec![
            root.join("crates/caruspex-analysis/src"),
            root.join("crates/caruspex-advice/src"),
        ];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let text = std::fs::read_to_string(path).unwrap();
                    // A text over several lines is one text.
                    let mut parts = text.split("\\\n");
                    code.push_str(parts.next().unwrap_or_default());
                    for part in parts {
                        code.push_str(part.trim_start());
                    }
                }
            }
        }
        let code = code.replace("\\\r\n", "");

        let mut seen = 0;
        let mut wrong = Vec::new();
        for file in std::fs::read_dir(root.join("translations/source")).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if !name.starts_with("core_") {
                continue;
            }
            let source: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            for entry in source.as_array().unwrap() {
                let (de, en) = (entry["de"].as_str().unwrap(), entry["en"].as_str().unwrap());
                let mut args = [Some((50.0, 0)); 9];
                if convert_to(Units::Us, de, &mut args).is_none()
                    || !code.contains(&en.replace('"', "\\\""))
                {
                    continue;
                }
                seen += 1;
                // The English drive patterns name both units.
                let both = en.contains("mph)");
                let expected = converted(if both { de } else { en }).1;
                let texts = crate::languages().iter().map(|info| {
                    let text = match info.code {
                        "de" => de.to_string(),
                        "en" => en.to_string(),
                        _ => crate::translate_core_owned(info.id, en),
                    };
                    (info.code, text)
                });
                for (language, text) in texts {
                    let (out, numbers) = converted(&text);
                    let mut again = [Some((50.0, 0)); 9];
                    let left = convert_to(Units::Us, &out, &mut again).is_some();
                    let brackets = both
                        && text
                            .split('(')
                            .skip(1)
                            .any(|t| t.starts_with(|c: char| c.is_ascii_digit()));
                    let numbers: Vec<String> =
                        numbers.iter().map(|n| n.replace(',', " ")).collect();
                    if left || (!brackets && numbers != expected) {
                        wrong.push(format!("{language} {expected:?} {numbers:?}: {out}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
        assert!(seen >= 55, "only {seen} texts found");
    }
}
