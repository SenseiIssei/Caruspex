//! The problem report: what went wrong, on which system, with which kind of
//! adapter and car, and the last requests and answers. Nothing in it says
//! whose car it is.
//!
//! [`ProblemReport::body`] is the one way out. It cleans every field, holds
//! the size and returns the text that is shown to the user and, byte for
//! byte the same, sent. Everything that leaves the computer as a report goes
//! through here (the crash report uses [`clean_text`] of it), so there is
//! one place to look at and to test.

mod text;
mod trace;

pub use text::{Known, clean_text, holds_known};
pub use trace::Trace;

use crate::json_writer::JsonWriter;

/// The largest report, in bytes; the receiver takes no more.
pub const REPORT_BYTES: usize = 64 * 1024;
/// The format of [`ProblemReport::body`], for the receiver.
pub const REPORT_VERSION: i32 = 1;

/// Characters of the short fields, of what the user wrote, of the error and
/// of the details.
const SHORT: usize = 80;
const WORDS: usize = 1_000;
const ERROR: usize = 2_000;
const DETAILS: usize = 16_000;
const CONTACT: usize = 100;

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
    /// More lines, for example the call chain of a crash.
    pub details: String,
    /// The last exchanges, from [`Trace::clean`].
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

/// A word the program made up itself: a page, a kind, a language.
fn code(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphabetic() || matches!(c, '-' | '_'))
        .take(24)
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
        // The oldest exchanges go first when it is too much, then the end of
        // the details. The other fields are far below the limit.
        let (mut details, mut trace) = (details.as_slice(), self.trace.as_slice());
        loop {
            let body = write(details, trace);
            if body.len() <= REPORT_BYTES {
                return body;
            }
            if !trace.is_empty() {
                trace = &trace[(trace.len() / 8).max(1)..];
            } else {
                details = &details[..details.len() * 7 / 8];
            }
        }
    }
}
