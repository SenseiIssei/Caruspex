//! `read-report`: a problem report somebody sent, in words, and as a recording
//! the program can play. The file may be the saved report, or the whole text
//! of an issue or a mail it came in (docs/problem-reports.md).

use std::fmt::Write as _;

use caruspex_record::{RecordedDirection, RecordedEvent, Recording, unpack_report};
use serde_json::Value;

/// Newer reports may say more; what is known of them is read all the same.
const NEWEST: i64 = caruspex_record::REPORT_VERSION as i64;

/// The report in the text: packed, or as JSON with anything around it.
pub(crate) fn find(text: &str) -> Option<Value> {
    let is_report = |v: &Value| v["format"] == "caruspex-report";
    if let Some(body) = unpack_report(text) {
        return serde_json::from_str(&body).ok().filter(is_report);
    }
    // A mail program may have quoted it or put other braces before it.
    let name = text.find("\"caruspex-report\"")?;
    text[..name]
        .rmatch_indices('{')
        .take(8)
        .find_map(|(at, _)| {
            let mut values = serde_json::Deserializer::from_str(&text[at..]).into_iter::<Value>();
            values.next()?.ok().filter(is_report)
        })
}

/// Somebody else wrote it: no control characters for the terminal.
fn plain(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

fn lines<'a>(report: &'a Value, key: &str) -> impl Iterator<Item = &'a str> {
    report[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

pub(crate) fn describe(report: &Value) -> String {
    let mut out = String::new();
    let version = report["version"].as_i64().unwrap_or(0);
    if version > NEWEST {
        let _ = writeln!(
            out,
            "Version {version} is newer than this program ({NEWEST}).\n"
        );
    }
    // What helps first stands first; the rest in the order of the report.
    let first = ["error", "words", "running", "waits", "recognised"];
    let rest = report
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k.as_str());
    let rest = rest.filter(|k| !first.contains(k) && *k != "format");
    for key in first.into_iter().chain(rest) {
        let text = match &report[key] {
            Value::String(text) => text
                .lines()
                .map(plain)
                .collect::<Vec<_>>()
                .join("\n             "),
            Value::Number(number) => number.to_string(),
            _ => continue,
        };
        let _ = writeln!(out, "{:<12} {text}", plain(key));
    }
    for key in ["details", "trace"] {
        let mut some = false;
        for line in lines(report, key) {
            if !some {
                let _ = writeln!(out, "\n{key}:");
            }
            some = true;
            let _ = writeln!(out, "  {}", plain(line));
        }
    }
    out
}

/// The exchanges with the adapter as a recording, and how many answers are
/// missing because the report hides them. None if there is no exchange.
pub(crate) fn recording(report: &Value) -> Option<(Recording, usize)> {
    let text = |key: &str| report[key].as_str().map(plain).unwrap_or_default();
    let mut out = Recording {
        version: 1,
        transport: "Problem report".to_string(),
        adapter: text("adapter"),
        protocol: text("protocol"),
        ..Recording::default()
    };
    let mut hidden = 0;
    let mut exchanges = 0;
    let mut now = 0.0;
    for line in lines(report, "trace") {
        // Version 1 had no times.
        let (at, rest) = match line.split_once(' ') {
            Some((at, rest)) if at.parse::<f64>().is_ok_and(f64::is_finite) => {
                (at.parse().unwrap_or(now), rest)
            }
            _ => (now + 0.1, line),
        };
        now = f64::max(now, at);
        let mut add = |t: f64, direction, data: String| {
            let data = data.into_bytes();
            out.events.push(RecordedEvent { t, direction, data });
        };
        // The last exchange of a silent adapter ends with the arrow.
        let exchange = rest.strip_prefix("> ").and_then(|r| r.split_once(" ->"));
        let Some((command, answer)) = exchange else {
            add(now, RecordedDirection::Note, plain(rest));
            continue;
        };
        if command.contains('[') || answer.contains('[') {
            hidden += 1;
            add(now, RecordedDirection::Note, plain(rest));
            continue;
        }
        exchanges += 1;
        let command: String = command.chars().filter(|c| c.is_ascii_graphic()).collect();
        add(now, RecordedDirection::Tx, format!("{command}\r"));
        let answer = answer.trim();
        if !answer.is_empty() {
            let answer: Vec<String> = answer.split(" | ").map(plain).collect();
            add(
                now,
                RecordedDirection::Rx,
                format!("{}\r\r>", answer.join("\r")),
            );
        }
    }
    (exchanges > 0).then_some((out, hidden))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn report() -> Value {
        json!({
            "format": "caruspex-report",
            "version": 2,
            "error": "No answer\nfrom the car",
            "waits": "read all: car for 43 s",
            "adapter": "ELM327 v1.5",
            "trace": [
                "1.00 = connect (serial)",
                "1.20 > ATZ -> ELM327 v1.5",
                "2.00 > 01 00 -> 7E8064100BE3FA813 | 7E906410080000001",
                "2.50 > 09 02 -> [4902.., 3 lines, 40 characters hidden]",
                "3.00 > 22 F1 90 [+3 bytes] -> NO DATA",
                "4.00 # The car is silent",
                "5.00 > 01 0C -> "
            ]
        })
    }

    #[test]
    fn it_is_found_in_an_issue_and_in_a_mail() {
        let text = report().to_string();
        let issue = format!("What I was doing:\n{{x}}\n\n```json\n{text}\n```\nthanks {{");
        assert_eq!(find(&issue), Some(report()));
        let packed = caruspex_record::pack_report(&text);
        // The readable summary before it is not the whole report.
        let long =
            format!("```json\n{{\"format\": \"caruspex-report\"}}\n```\n\n{packed}\r\n\r\nBye");
        assert_eq!(find(&long), Some(report()));
        for foreign in [
            "",
            "{}",
            "\"caruspex-report\"",
            "{\"format\": \"caruspex-report\"",
        ] {
            assert_eq!(find(foreign), None, "{foreign}");
        }
    }

    #[test]
    fn what_helps_most_stands_first() {
        let mut report = report();
        report["words"] = json!("It \u{1b}[31mhangs");
        let text = describe(&report);
        assert!(text.starts_with("error        No answer\n"), "{text}");
        assert!(
            text.contains("\nwaits        read all: car for 43 s\n"),
            "{text}"
        );
        assert!(
            text.contains("\ntrace:\n  1.00 = connect (serial)\n"),
            "{text}"
        );
        assert!(!text.contains('\u{1b}'), "{text}");
        report["version"] = json!(99);
        assert!(describe(&report).starts_with("Version 99 is newer"));
    }

    #[test]
    fn the_exchanges_become_a_recording() {
        let (recording, hidden) = recording(&report()).unwrap();
        assert_eq!(hidden, 2);
        let of = |direction| {
            let all = recording.events.iter().filter(|e| e.direction == direction);
            let all = all.map(|e| String::from_utf8(e.data.clone()).unwrap());
            all.collect::<Vec<_>>()
        };
        assert_eq!(of(RecordedDirection::Tx), ["ATZ\r", "0100\r", "010C\r"]);
        assert_eq!(
            of(RecordedDirection::Rx),
            [
                "ELM327 v1.5\r\r>",
                "7E8064100BE3FA813\r7E906410080000001\r\r>"
            ]
        );
        assert_eq!(of(RecordedDirection::Note).len(), 4);
        // It reads back as a recording of the program does.
        let file = caruspex_record::write_recording(&recording);
        let again = caruspex_record::parse_recording(&file).unwrap();
        assert_eq!(again.events, recording.events);
    }

    #[test]
    fn a_report_of_version_1_has_no_times() {
        let old = json!({ "format": "caruspex-report", "version": 1, "trace": ["> 01 00 -> NO DATA", "> 03 -> 4300"] });
        let (recording, _) = recording(&old).unwrap();
        assert_eq!(recording.events.len(), 4);
        assert!(recording.events[2].t > recording.events[0].t);
        assert!(super::recording(&json!({ "trace": ["1.00 = page: start"] })).is_none());
    }
}
