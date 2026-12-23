//! The mode 01 values a car offers, as CSV or JSON: to compare two cars, to
//! pick values for `log --pids`, or to send along with a question.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use caruspex_data::pids::find_pid;
use caruspex_link::Elm327;
use caruspex_protocols::Obd2;
use caruspex_record::JsonWriter;

use super::log::push_text;
use super::{fail, json_adapter};
use crate::out::{say, say_err};

/// One line per value; a PID can carry several. A PID that Caruspex does not
/// know keeps its line with an empty name.
fn csv(supported: &BTreeSet<i32>) -> String {
    let mut out = String::from("pid,name,unit\n");
    for &pid in supported {
        let values = find_pid(pid).map_or(&[][..], |spec| &spec.values);
        if values.is_empty() {
            let _ = writeln!(out, "{pid:02X},,");
        }
        for v in values {
            let _ = write!(out, "{pid:02X},");
            push_text(&mut out, v.name);
            out.push(',');
            push_text(&mut out, v.unit);
            out.push('\n');
        }
    }
    out
}

pub fn pids(elm: &mut Elm327, as_json: bool) -> i32 {
    let supported = Obd2::new(elm).supported_pids();
    if supported.is_empty() {
        let text = "The car did not say which values it offers.";
        if as_json {
            return fail(as_json, text, 4);
        }
        // The standard output is only for the list.
        say_err(&format!("{text}\n"));
        return 4;
    }
    if !as_json {
        say(&csv(&supported));
        return 0;
    }
    let mut json = JsonWriter::new();
    json.begin_object();
    json_adapter(&mut json, elm);
    json.key("pids").begin_array();
    for &pid in &supported {
        json.begin_object();
        json.field("pid", &pid);
        json.key("values").begin_array();
        for v in find_pid(pid).map_or(&[][..], |spec| &spec.values) {
            json.begin_object()
                .field("name", v.name)
                .field("unit", v.unit)
                .end_object();
        }
        json.end_array().end_object();
    }
    json.end_array().end_object();
    say(&json.text());
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_has_a_line_and_an_unknown_pid_keeps_its_number() {
        let text = csv(&BTreeSet::from([0x0C, 0x24, 0xDF]));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "pid,name,unit");
        assert!(
            lines[1].starts_with("0C,") && lines[1].contains("1/min"),
            "{text}"
        );
        assert!(lines.iter().filter(|l| l.starts_with("24,")).count() > 1);
        assert_eq!(lines.last(), Some(&"DF,,"));
    }
}
