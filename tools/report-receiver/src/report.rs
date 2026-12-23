//! What may be in a report, and the text that becomes of it. The app has
//! cleaned it already (crates/caruspex-record/src/report.rs); this end
//! trusts nothing of that.
use std::fmt::Write;

use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Report {
    format: String,
    version: u32,
    kind: String,
    app: String,
    system: String,
    language: String,
    page: String,
    error: String,
    words: String,
    link: String,
    adapter: String,
    protocol: String,
    brand: String,
    model: String,
    year: u32,
    contact: String,
    details: Vec<String>,
    trace: Vec<String>,
}

impl Report {
    /// None: that is no report. Unknown fields are dropped.
    pub fn parse(body: &[u8]) -> Option<Self> {
        let report: Self = serde_json::from_slice(body).ok()?;
        (report.format == "caruspex-report"
            && report.version > 0
            && !report.kind.is_empty()
            && !report.app.is_empty())
        .then_some(report)
    }

    /// Somebody wrote something or wants an answer: never only counted.
    pub fn is_personal(&self) -> bool {
        !self.words.is_empty() || !self.contact.is_empty()
    }

    /// The same for the same problem; numbers in the error do not count.
    pub fn fingerprint(&self) -> String {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        let parts = [&self.app, &self.kind, &self.page, &self.error];
        for part in parts {
            let bytes = part.bytes().filter(|b| !b.is_ascii_digit()).chain([0]);
            for byte in bytes {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        format!("{hash:016x}")
    }

    /// The report as plain text.
    pub fn text(&self, number: &str) -> String {
        let year = match self.year {
            1900..2100 => self.year.to_string(),
            _ => String::new(),
        };
        let fields = [
            ("kind", self.kind.as_str()),
            ("app", &self.app),
            ("system", &self.system),
            ("language", &self.language),
            ("page", &self.page),
            ("error", &self.error),
            ("words", &self.words),
            ("contact", &self.contact),
            ("link", &self.link),
            ("adapter", &self.adapter),
            ("protocol", &self.protocol),
            ("brand", &self.brand),
            ("model", &self.model),
            ("year", &year),
        ];
        let mut out = format!("number: {number}\n");
        for (key, value) in fields {
            if !value.is_empty() {
                // Further lines are indented, so nobody can fake a field.
                let value = clean(value).replace('\n', "\n    ");
                let _ = writeln!(out, "{key}: {value}");
            }
        }
        for (key, lines) in [("details", &self.details), ("trace", &self.trace)] {
            if !lines.is_empty() {
                let _ = writeln!(out, "{key}:");
                for line in lines {
                    let _ = writeln!(out, "    {}", clean(line).replace('\n', " "));
                }
            }
        }
        out
    }
}

/// Without control characters and with the VINs shortened that a version of
/// the app with a bug may have let through.
fn clean(text: &str) -> String {
    let text: String = text
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        // Characters that turn the direction of the text around.
        .filter(|c| !matches!(c, '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .collect();
    without_vin_bytes(&without_vins(&text))
}

fn vin_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() && !matches!(b.to_ascii_uppercase(), b'I' | b'O' | b'Q')
}

/// 17 letters and digits on their own: the last six say which car it is.
fn without_vins(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let word = rest
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        let (this, after) = rest.split_at(word);
        let vin = this.len() == 17
            && this.bytes().all(vin_char)
            && this.bytes().any(|b| b.is_ascii_digit());
        out.push_str(if vin { &this[..11] } else { this });
        if vin {
            out.push_str("******");
        }
        let next = after.chars().next().map_or(0, char::len_utf8);
        out.push_str(&after[..next]);
        rest = &after[next..];
    }
    out
}

/// The same as bytes, "57 56 57" or "575657": of a run of 17 and more that
/// could be the letters of a VIN only the first eleven stay.
fn without_vin_bytes(text: &str) -> String {
    let bytes = text.as_bytes();
    // Where a pair of hex digits for a VIN character starts.
    let pair = |at: usize| {
        let digits = bytes.get(at..at + 2)?;
        let digits = std::str::from_utf8(digits).ok()?;
        let value = u8::from_str_radix(digits, 16).ok()?;
        vin_char(value).then_some(())
    };
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut copied = 0;
    while at < bytes.len() {
        let (mut end, mut count, mut keep) = (at, 0, at);
        while pair(end).is_some() {
            count += 1;
            end += 2;
            if count == 11 {
                keep = end;
            }
            if bytes.get(end) == Some(&b' ') && pair(end + 1).is_some() {
                end += 1;
            }
        }
        if count >= 17 {
            out.push_str(&text[copied..keep]);
            out.push_str(" ******");
            copied = end;
            at = end;
        } else {
            at += 1;
        }
    }
    out.push_str(&text[copied..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIN: &str = "WVWZZZ8ZX3W012345";

    fn report(json: &str) -> Option<Report> {
        Report::parse(json.as_bytes())
    }

    fn sample(more: &str) -> Report {
        report(&format!(
            r#"{{"format":"caruspex-report","version":1,"kind":"connect","app":"0.31.0"{more}}}"#
        ))
        .expect("a report")
    }

    #[test]
    fn only_reports() {
        for no in [
            "",
            "{",
            "[]",
            "7",
            "{}",
            r#"{"format":"other","version":1,"kind":"a","app":"b"}"#,
            r#"{"format":"caruspex-report","version":1}"#,
            r#"{"format":"caruspex-report","version":1,"kind":"a","app":"b","error":5}"#,
            &"[".repeat(60_000),
        ] {
            assert!(report(no).is_none(), "{no:.40}");
        }
        assert!(!sample("").text("N").contains("words"));
        assert!(
            !sample(r#","secret":"drop me""#)
                .text("N")
                .contains("drop me")
        );
    }

    #[test]
    fn the_text() {
        let text = sample(
            r#","error":"No answer\nnumber: fake","year":2004,"trace":["> 01 00 -> 41 00 BE"]"#,
        )
        .text("K7M4-2QX9");
        assert!(
            text.starts_with("number: K7M4-2QX9\nkind: connect\n"),
            "{text}"
        );
        assert!(
            text.contains("error: No answer\n    number: fake\n"),
            "{text}"
        );
        assert!(text.contains("year: 2004\n") && text.contains("    > 01 00 -> 41 00 BE\n"));
    }

    #[test]
    fn no_vin_gets_through() {
        let hex: Vec<String> = VIN.bytes().map(|b| format!("{b:02X}")).collect();
        for text in [
            VIN.to_string(),
            format!("VIN {VIN}."),
            VIN.to_lowercase(),
            hex.join(" "),
            hex.join("").to_lowercase(),
            format!("62 F1 90 {}", hex.join(" ")),
            format!("31 {} 00", hex.join(" ")),
        ] {
            let out = clean(&text).to_uppercase();
            assert!(!out.contains("012345"), "{out}");
            assert!(!out.replace(' ', "").contains("303132333435"), "{out}");
        }
        for fine in [
            "Zentralverriegelung geht nicht, größer",
            "41 00 BE 3E B8 11 7F 22 31",
            "é",
        ] {
            assert_eq!(clean(fine), fine);
        }
    }

    #[test]
    fn the_same_problem() {
        let a = sample(r#","error":"No answer from COM3""#);
        assert_eq!(
            a.fingerprint(),
            sample(r#","error":"No answer from COM12","brand":"VW""#).fingerprint()
        );
        assert_ne!(a.fingerprint(), sample(r#","error":"Lost""#).fingerprint());
        assert!(!a.is_personal() && sample(r#","contact":"a@example.org""#).is_personal());
    }
}
