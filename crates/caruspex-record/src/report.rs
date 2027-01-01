//! The problem report: what went wrong, on which system, with which kind of
//! adapter and car, and the last requests and answers. Nothing in it says
//! whose car it is.
//!
//! [`ProblemReport::body`] is the one way out. It cleans every field, holds
//! the size and returns the text that is shown to the user and, byte for
//! byte the same, sent. Everything that leaves the computer as a report goes
//! through here (the crash report uses [`clean_text`] of it), so there is
//! one place to look at and to test.

mod packed;
mod silent;
mod text;
mod trace;

pub use packed::{pack_report, unpack_report};
pub(crate) use text::private_places;
pub use text::{Known, clean_text, holds_known};
pub use trace::{LogView, Trace, clean_shown};

use crate::json_writer::JsonWriter;

/// The largest report, in bytes. An issue on GitHub takes 65536 characters,
/// with a few words around it; the receiver takes 64 KB.
pub const REPORT_BYTES: usize = 60 * 1024;
/// The format of [`ProblemReport::body`], for whoever reads it. 2: `trace`
/// has times, messages and steps ([`Trace::history`]), and `running`,
/// `waits`, `recognised`, `vin`, `values`, `units` and `rawLog` are new.
pub const REPORT_VERSION: i32 = 2;
/// Lines of the trace from the start of a connection that stay when it gets
/// too long.
const TRACE_START: usize = 60;

/// Characters of the short fields, of what the user wrote, of the error and
/// of the details.
const SHORT: usize = 80;
const WORDS: usize = 1_000;
const ERROR: usize = 2_000;
const DETAILS: usize = 16_000;
const CONTACT: usize = 100;
const SERVICES: usize = 600;

/// A report before it is cleaned. Empty fields are left out.
#[derive(Clone, Debug, Default)]
pub struct ProblemReport {
    /// "connect", "scan", "crash", "manual"...
    pub kind: String,
    /// Version of Caruspex.
    pub app: String,
    /// "windows 10.0.26300 x86_64".
    pub system: String,
    /// Whether Caruspex may use Bluetooth, where the system asks for that:
    /// "not allowed, on".
    pub bluetooth: String,
    /// The Bluetooth LE services of the device tried last, so that an
    /// adapter nobody knew can be recognised: "fff0 (fff1 notify, fff2
    /// write)". No name and no address.
    pub services: String,
    /// Code of the interface language.
    pub language: String,
    /// The page that was open.
    pub page: String,
    /// The error as the user saw it.
    pub error: String,
    /// What the user wrote, if anything.
    pub words: String,
    /// How the adapter is reached: "serial", "ble", "tcp"...
    pub link: String,
    /// Whether an adapter was connected: "yes" or "no".
    pub connected: String,
    /// What the last search found, in numbers only: "0 of 17 control units".
    pub found: String,
    /// What the adapter calls itself: "ELM327 v1.5".
    pub adapter: String,
    pub protocol: String,
    pub brand: String,
    pub model: String,
    /// 0 if not known.
    pub year: i32,
    /// The VIN; only maker, model and year of it go into the report.
    pub vin: String,
    /// Whether the car was recognised, and why not: "no VIN", "3 models fit".
    pub recognised: String,
    /// What the program was doing: "read-details, 43.1 s".
    pub running: String,
    /// What the interface was waiting for: "read all: car, 43 s".
    pub waits: String,
    /// How many values the car offers and how many control units answered.
    pub values: i32,
    pub units: i32,
    /// The exchanges are missing because the user turned the raw log off.
    pub no_raw_log: bool,
    /// More lines, for example the call chain of a crash.
    pub details: String,
    /// What happened last, from [`Trace::history`].
    pub trace: Vec<String>,
    /// A mail address the user gave for an answer. The only field about a
    /// person, and only there when the user filled it in.
    pub contact: String,
}

/// The first `most` characters.
fn shortened(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}...", &text[..end]),
        None => text.to_string(),
    }
}

/// At most `most` characters to clean, which bounds the work. A cut could
/// leave half a serial number that no rule recognises, so it is made at the
/// end of a line or a word. Where there is none near the end, the cut is made
/// anywhere, and true says that half a number may stand there.
fn bounded(text: &str, most: usize) -> (&str, bool) {
    match text.char_indices().nth(most) {
        Some((end, _)) => {
            let part = &text[..end];
            match part.rfind('\n').or(part.rfind(' ')) {
                Some(end) if end >= part.len() / 2 => (&part[..end], false),
                _ => (part, true),
            }
        }
        None => (text, false),
    }
}

/// Characters that go at such a cut, after the cleaning: more than a VIN takes
/// up in any form, as bytes with frame headers in between too.
const TORN: usize = 400;

/// The text without its last [`TORN`] characters.
fn without_torn_end(text: &str) -> &str {
    let end = text.char_indices().rev().nth(TORN - 1);
    &text[..end.map_or(0, |(at, _)| at)]
}

/// Maker, model and year of a VIN, or nothing if it is none.
fn short_vin(vin: &str) -> String {
    let vin = vin.trim().to_ascii_uppercase();
    let whole = vin.len() == 17 && vin.bytes().all(|b| b.is_ascii_alphanumeric());
    match whole {
        true => format!("{}*******", &vin[..crate::mask::VIN_KEEP]),
        false => String::new(),
    }
}

/// A word the program made up itself: a page, a kind, a language.
fn code(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphabetic() || matches!(c, '-' | '_'))
        .take(24)
        .collect()
}

/// Services as the program describes them. The cleaning would take their
/// numbers for serial numbers, so only the characters of such a line pass.
fn services(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric() || " -(),;?".contains(*c))
        .take(SERVICES)
        .collect()
}

/// A mail address as typed, or nothing if it is none.
fn mail(text: &str) -> &str {
    let text = text.trim();
    let whole = text.len() <= CONTACT
        && !text.chars().any(|c| c.is_whitespace() || c.is_control())
        && text.split_once('@').is_some_and(|(name, host)| {
            !name.is_empty() && host.contains('.') && !host.contains('@')
        });
    if whole { text } else { "" }
}

impl ProblemReport {
    /// The report as JSON, cleaned and never longer than [`REPORT_BYTES`].
    pub fn body(&self, known: &Known<'_>) -> String {
        let clean = |text: &str, most: usize| {
            let (part, torn) = bounded(text.trim(), most * 2);
            let clean = clean_text(part, known);
            let whole = if torn {
                without_torn_end(&clean)
            } else {
                &clean
            };
            shortened(whole.trim(), most)
        };
        let details: Vec<String> = clean(&self.details, DETAILS)
            .lines()
            .map(str::to_string)
            .collect();
        let fields = [
            ("kind", code(&self.kind)),
            ("app", clean(&self.app, SHORT)),
            ("system", clean(&self.system, SHORT)),
            ("bluetooth", clean(&self.bluetooth, SHORT)),
            ("services", services(&self.services)),
            ("language", code(&self.language)),
            ("page", code(&self.page)),
            ("error", clean(&self.error, ERROR)),
            ("words", clean(&self.words, WORDS)),
            ("link", code(&self.link)),
            ("connected", code(&self.connected)),
            ("found", clean(&self.found, SHORT)),
            ("adapter", clean(&self.adapter, SHORT)),
            ("protocol", clean(&self.protocol, SHORT)),
            ("brand", clean(&self.brand, SHORT)),
            ("model", clean(&self.model, SHORT)),
            ("vin", short_vin(&self.vin)),
            ("recognised", clean(&self.recognised, SHORT)),
            ("running", clean(&self.running, SHORT)),
            ("waits", clean(&self.waits, 2 * SHORT)),
            (
                "rawLog",
                if self.no_raw_log { "off" } else { "" }.to_string(),
            ),
        ];
        let write = |details: &[String], trace: &[String]| {
            let mut json = JsonWriter::new();
            json.begin_object();
            json.field("format", "caruspex-report");
            json.field("version", &REPORT_VERSION);
            for (key, value) in &fields {
                if !value.is_empty() {
                    json.field(key, value);
                }
            }
            if (1900..2100).contains(&self.year) {
                json.field("year", &self.year);
            }
            for (key, count) in [("values", self.values), ("units", self.units)] {
                if count > 0 {
                    json.field(key, &count);
                }
            }
            let contact = mail(&self.contact);
            if !contact.is_empty() {
                json.field("contact", contact);
            }
            for (key, lines) in [("details", details), ("trace", trace)] {
                if !lines.is_empty() {
                    json.key(key).begin_array();
                    for line in lines {
                        json.value(line);
                    }
                    json.end_array();
                }
            }
            json.end_object();
            json.text()
        };
        // When it is too much, lines behind the start of the trace go first,
        // then the end of the details. The other fields are far below the
        // limit.
        let mut details = details.as_slice();
        let mut trace = self.trace.clone();
        let mut left_out = 0;
        loop {
            let body = write(details, &trace);
            if body.len() <= REPORT_BYTES {
                return body;
            }
            if !trace.is_empty() {
                let from = if trace.len() > 2 * TRACE_START {
                    TRACE_START
                } else {
                    0
                };
                let gap = usize::from(left_out > 0 && from > 0);
                let more = (trace.len() / 8).max(1);
                left_out += more;
                let to = (from + gap + more).min(trace.len());
                let sign = (from > 0).then(|| format!("~ {left_out} lines left out"));
                trace.splice(from..to, sign);
            } else {
                details = &details[..details.len() * 7 / 8];
            }
        }
    }
}
