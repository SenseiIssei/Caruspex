//! Shared building blocks of the evaluation modules (health check, trip
//! computer, performance timer, battery test).
//!
//! Everything in this crate is pure computation: no I/O, no clock. The caller
//! collects the data (from the adapter, from a recording or from a test) and
//! hands it in; the modules only judge it. That keeps every rule testable with
//! concrete numbers.
//!
//! Texts that contain measured numbers cannot live in static tables, so they
//! are built at run time as a [`Phrase`]: both languages side by side, and the
//! active one is picked when it is shown. That way a result can be computed
//! once and still follow a later language switch.

use std::ops::Add;

use caruspex_i18n::{Language, Measured, convert, language, translate_core_owned};

/// How serious a single finding is. The order matters: higher is worse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Level {
    /// Checked and fine.
    #[default]
    Good,
    /// Worth knowing, nothing to do right now.
    Info,
    /// Should be looked at soon.
    Warning,
    /// Needs attention before driving much further.
    Critical,
}

/// The overall result as a traffic light.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TrafficLight {
    #[default]
    Green,
    Yellow,
    Red,
}

/// Points a finding costs.
const PENALTY_INFO: i32 = 3;
const PENALTY_WARNING: i32 = 12;
const PENALTY_CRITICAL: i32 = 30;

/// The score, 0 to 100, and the traffic light of a list of findings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rating {
    pub score: i32,
    pub grade: TrafficLight,
    pub warnings: i32,
    pub criticals: i32,
}

/// Rates a list of findings. The worst one decides the colour, and each
/// colour has its own range: green from 85, yellow 50 to 84, red up to 49.
/// So a serious finding cannot hide behind many good ones, and many small
/// ones never look worse than something dangerous. The start page rates by
/// the same rule (app/src/lib/rating.ts).
pub fn rate(levels: impl IntoIterator<Item = Level>) -> Rating {
    let (mut penalty, mut warnings, mut criticals) = (0, 0, 0);
    for level in levels {
        match level {
            Level::Good => {}
            Level::Info => penalty += PENALTY_INFO,
            Level::Warning => {
                penalty += PENALTY_WARNING;
                warnings += 1;
            }
            Level::Critical => {
                penalty += PENALTY_CRITICAL;
                criticals += 1;
            }
        }
    }
    let (grade, low, high) = if criticals > 0 {
        (TrafficLight::Red, 0, 49)
    } else if warnings > 0 {
        (TrafficLight::Yellow, 50, 84)
    } else {
        (TrafficLight::Green, 85, 100)
    };
    Rating {
        score: (100 - penalty).clamp(low, high),
        grade,
        warnings,
        criticals,
    }
}

/// Kind of fuel. Decides formulas (air/fuel ratio, density, CO2) and some
/// rules (readiness for diesel engines).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum FuelType {
    #[default]
    Unknown,
    Petrol,
    Diesel,
}

/// A text in both languages, built at run time.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Phrase {
    pub de: String,
    pub en: String,
    localized: Option<(Language, String)>,
    /// The bits of the number it was made from and its decimals, so a text
    /// in other units converts the value and not its rounded digits.
    measured: Option<(u64, i32)>,
}

impl Phrase {
    pub fn new(de: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            de: de.into(),
            en: en.into(),
            localized: None,
            measured: None,
        }
    }

    /// The text in the active language.
    pub fn text(&self) -> String {
        match language() {
            Language::German => self.de.clone(),
            Language::English => self.en.clone(),
            other => self
                .localized
                .as_ref()
                .filter(|(code, _)| *code == other)
                .map_or_else(
                    || translate_core_owned(other, &self.en),
                    |(_, text)| text.clone(),
                ),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.de.is_empty() && self.en.is_empty()
    }
}

impl Phrase {
    pub(crate) fn join(&self, other: &Self, separator: &str) -> Self {
        fn join(x: &str, y: &str, separator: &str) -> String {
            if x.is_empty() {
                y.to_string()
            } else if y.is_empty() {
                x.to_string()
            } else {
                format!("{x}{separator}{y}")
            }
        }

        let code = language();
        Self {
            de: join(&self.de, &other.de, separator),
            en: join(&self.en, &other.en, separator),
            localized: (!matches!(code, Language::German | Language::English))
                .then(|| (code, join(&self.text(), &other.text(), separator))),
            measured: None,
        }
    }
}

/// Joins two phrases with a space in each language.
impl Add for &Phrase {
    type Output = Phrase;
    fn add(self, other: &Phrase) -> Phrase {
        self.join(other, " ")
    }
}

impl Add for Phrase {
    type Output = Phrase;
    fn add(self, b: Phrase) -> Phrase {
        &self + &b
    }
}

/// Formats a number with the decimal separator of the language: comma in
/// German, point in English. Negative zero is printed as 0.
pub fn format_number(value: f64, decimals: i32, german: bool) -> String {
    let decimals = decimals.clamp(0, 6) as usize;
    let mut out = format!("{value:.decimals$}");
    // "-0" or "-0.0" looks odd next to a measured value.
    let all_zero = out.chars().all(|c| c == '-' || c == '0' || c == '.');
    if all_zero && out.starts_with('-') {
        out.remove(0);
    }
    if german {
        out = out.replace('.', ",");
    }
    out
}

/// Formats a number for both languages at once, e.g. `("12,4", "12.4")`.
pub fn number(value: f64, decimals: i32) -> Phrase {
    let mut phrase = Phrase::new(
        format_number(value, decimals, true),
        format_number(value, decimals, false),
    );
    if language() == Language::Spanish {
        phrase.localized = Some((Language::Spanish, phrase.de.clone()));
    }
    phrase.measured = Some((value.to_bits(), decimals));
    phrase
}

/// Same, with a leading plus sign for positive values (for fuel trims).
pub(crate) fn signed_number(value: f64, decimals: i32) -> Phrase {
    let mut p = number(value, decimals);
    // Always a difference or a share, never a value with a unit to convert.
    p.measured = None;
    // Only add the plus if the rounded value is really above zero.
    let scale = 10f64.powi(decimals);
    if (value * scale).round() > 0.0 {
        p.de.insert(0, '+');
        p.en.insert(0, '+');
        if let Some((_, text)) = &mut p.localized {
            text.insert(0, '+');
        }
    }
    p
}

/// Builds a phrase from a German and an English pattern. Each `{}` is replaced
/// by the next argument in the matching language, e.g.
/// `format("{} V gemessen", "{} V measured", &[number(12.4, 1)])`. Values with
/// a unit come out in the units of the reader.
pub fn format(de: &str, en: &str, args: &[Phrase]) -> Phrase {
    fn fill(pattern: &str, args: &[Phrase], text: impl Fn(&Phrase) -> String) -> String {
        let metric: Vec<Option<Measured>> = args
            .iter()
            .map(|arg| arg.measured.map(|(bits, d)| (f64::from_bits(bits), d)))
            .collect();
        let mut shown = metric.clone();
        let converted = convert(pattern, &mut shown);
        let mut args = args
            .iter()
            .zip(metric.iter().zip(&shown))
            .map(|(arg, (metric, shown))| match shown {
                Some((value, decimals)) if metric != shown => text(&number(*value, *decimals)),
                _ => text(arg),
            });
        let mut parts = converted.as_deref().unwrap_or(pattern).split("{}");
        let mut out = parts.next().unwrap_or_default().to_string();
        for part in parts {
            if let Some(arg) = args.next() {
                out.push_str(&arg);
            }
            out.push_str(part);
        }
        out
    }

    let code = language();
    Phrase {
        de: fill(de, args, |arg| arg.de.clone()),
        en: fill(en, args, |arg| arg.en.clone()),
        localized: (!matches!(code, Language::German | Language::English)).then(|| {
            let template = translate_core_owned(code, en);
            (code, fill(&template, args, Phrase::text))
        }),
        measured: None,
    }
}

/// A phrase that reads the same in both languages (codes, units, names that
/// were already resolved in one language).
pub fn same(s: &str) -> Phrase {
    Phrase::new(s, s)
}

/// Worst of two levels.
pub fn worse(a: Level, b: Level) -> Level {
    a.max(b)
}

/// Short name of a level, for logs and tests ("good", "info", ...).
pub fn level_key(level: Level) -> &'static str {
    match level {
        Level::Good => "good",
        Level::Info => "info",
        Level::Warning => "warning",
        Level::Critical => "critical",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_i18n::{Units, with_language, with_units};

    // The same cases as app/src/lib/rating.test.ts.
    #[test]
    fn each_colour_has_its_own_range() {
        use Level::{Critical, Good, Info, Warning};
        let of = |levels: &[Level]| {
            let r = rate(levels.iter().copied());
            (r.score, r.grade)
        };
        assert_eq!(of(&[]), (100, TrafficLight::Green));
        assert_eq!(of(&[Good, Info]), (97, TrafficLight::Green));
        assert_eq!(of(&[Info; 9]), (85, TrafficLight::Green));
        assert_eq!(of(&[Warning]), (84, TrafficLight::Yellow));
        assert_eq!(of(&[Warning, Warning, Info]), (73, TrafficLight::Yellow));
        assert_eq!(of(&[Warning; 7]), (50, TrafficLight::Yellow));
        assert_eq!(of(&[Critical]), (49, TrafficLight::Red));
        assert_eq!(of(&[Critical, Critical, Warning]), (28, TrafficLight::Red));
        assert_eq!(of(&[Critical; 5]), (0, TrafficLight::Red));
    }

    #[test]
    fn phrases_follow_the_units_of_the_reader() {
        let build = || {
            format(
                "Nach {} Minuten Laufzeit hat das Kühlmittel {} °C erreicht. Normal sind 80 bis 105 °C.",
                "After {} minutes of running the coolant reached {} °C. Normal is 80 to 105 °C.",
                &[number(12.0, 0), number(70.4, 1)],
            )
        };
        let p = with_units(Units::Us, build);
        assert_eq!(
            p.en,
            "After 12 minutes of running the coolant reached 158.7 °F. Normal is 176 to 221 °F."
        );
        assert_eq!(
            p.de,
            "Nach 12 Minuten Laufzeit hat das Kühlmittel 158,7 °F erreicht. Normal sind 176 bis 221 °F."
        );
        assert!(build().en.contains("70.4 °C"));
        // A share has no unit and keeps its sign.
        let trim = with_units(Units::Us, || {
            format(
                "{} %, {} km",
                "{} %, {} km",
                &[signed_number(4.0, 0), number(161.0, 0)],
            )
        });
        assert_eq!(trim.en, "+4 %, 100 mi");
    }

    #[test]
    fn phrases_format_numbers_per_language() {
        assert_eq!(number(12.4, 1).de, "12,4");
        assert_eq!(number(12.4, 1).en, "12.4");
        assert_eq!(signed_number(14.0, 0).de, "+14");
        assert_eq!(signed_number(-3.26, 1).en, "-3.3");
        assert_eq!(number(-0.01, 1).en, "0.0");
        let p = format(
            "{} V bei {}/min",
            "{} V at {} rpm",
            &[number(13.85, 2), number(800.0, 0)],
        );
        assert_eq!(p.de, "13,85 V bei 800/min");
        assert_eq!(p.en, "13.85 V at 800 rpm");

        assert_eq!(
            with_language(Language::English, || p.text()),
            "13.85 V at 800 rpm"
        );
        assert_eq!(
            with_language(Language::German, || p.text()),
            "13,85 V bei 800/min"
        );
    }
}
