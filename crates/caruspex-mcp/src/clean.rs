//! The last stop before an answer leaves for the AI: every string of it is
//! cut, freed of control characters and has its identifiers shortened. One
//! place for all tools, so none of them can forget it.
//!
//! Names and part numbers come out of a car or a recording, and anybody can
//! write anything into those. They are data. What they cannot do here is
//! hide text (control and direction characters) or bring a long one along.

use caruspex_record::mask_private;
use caruspex_vehicles::vin::VinInfo;
use serde_json::{Map, Value};

/// The longest text of ours: a diagnosis note of the catalog.
const TEXT_LIMIT: usize = 1500;
/// The longest text that comes out of a car: a part number, a system name.
const CAR_TEXT_LIMIT: usize = 80;
/// Characters kept of a VIN: maker, model and model year.
const VIN_KEEP: usize = 11;
const VIN_LENGTH: usize = 17;

/// What must not leave in full.
#[derive(Clone, Debug, Default)]
pub struct Private {
    /// The person allowed VIN and serial numbers.
    pub full_ids: bool,
    /// The VIN of the connected car and how it is shown. [`mask_private`]
    /// finds the usual form of a VIN; this one is found in any.
    vin: String,
    shown: String,
}

impl Private {
    pub fn new(full_ids: bool) -> Self {
        Self {
            full_ids,
            ..Self::default()
        }
    }

    /// The car changed; an empty VIN is none.
    pub fn set_car(&mut self, vin: &str, info: &VinInfo) {
        self.vin = vin.to_string();
        // A frame number from Japan keeps the model code in front of the
        // dash.
        self.shown = if info.frame {
            format!("{}-*******", info.model_code)
        } else {
            vin.chars()
                .enumerate()
                .map(|(i, c)| if i < VIN_KEEP { c } else { '*' })
                .collect()
        };
    }

    pub fn text(&self, text: &str) -> String {
        let plain = printable(text, TEXT_LIMIT);
        if self.full_ids {
            return plain;
        }
        let plain = if self.vin.is_empty() {
            plain
        } else {
            plain.replace(&self.vin, &self.shown)
        };
        mask_private(&plain)
    }

    /// Cleans every string of an answer and drops empty ones and `null`,
    /// which only cost the reader.
    pub fn value(&self, value: Value) -> Value {
        match value {
            Value::String(s) => Value::String(self.text(&s)),
            Value::Array(list) => list.into_iter().map(|v| self.value(v)).collect(),
            Value::Object(map) => Value::Object(
                map.into_iter()
                    .map(|(k, v)| (k, self.value(v)))
                    .filter(|(_, v)| !v.is_null() && v.as_str() != Some(""))
                    .collect::<Map<_, _>>(),
            ),
            other => other,
        }
    }
}

/// A text out of the car or a recording.
pub fn from_car(text: &str) -> String {
    printable(text.trim(), CAR_TEXT_LIMIT)
}

/// The name of a file as it may be shown. People name files after the VIN in
/// any spelling and with other letters next to it, so every long run of
/// letters and digits together is shortened, not only what looks like one.
pub fn file_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for run in name.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
        let word = run.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
        if word.len() >= VIN_LENGTH
            && word.bytes().any(|b| b.is_ascii_digit())
            && word.bytes().any(|b| b.is_ascii_alphabetic())
        {
            out.push_str(&word[..VIN_KEEP]);
            out.push_str(&"*".repeat(word.len() - VIN_KEEP));
            out.push_str(&run[word.len()..]);
        } else {
            out.push_str(run);
        }
    }
    mask_private(&out)
}

/// Without control characters, line breaks and the invisible characters that
/// change how a text reads (zero width, direction, tags), at most `limit`
/// characters.
fn printable(text: &str, limit: usize) -> String {
    let mut out = String::with_capacity(text.len().min(limit * 4));
    let mut kept = 0;
    for c in text.chars() {
        let c = if matches!(c, '\n' | '\r' | '\t') {
            ' '
        } else {
            c
        };
        if c.is_control() || invisible(c) {
            continue;
        }
        if kept == limit {
            // The cut may go through a VIN, and what is left of one is not
            // recognised any more. So the word at the edge goes as well.
            for _ in 1..VIN_LENGTH {
                if out.ends_with(|c: char| c.is_ascii_alphanumeric()) {
                    out.pop();
                }
            }
            out.push_str("...");
            break;
        }
        out.push(c);
        kept += 1;
    }
    out
}

fn invisible(c: char) -> bool {
    matches!(u32::from(c),
        0xAD | 0x61C | 0x180E | 0x200B..=0x200F | 0x2028..=0x202E | 0x2060..=0x206F
        | 0xFE00..=0xFE0F | 0xFEFF | 0xFFF9..=0xFFFB | 0xE0000..=0xE0FFF)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const VIN: &str = "WAUZZZ8Z01N000417";

    #[test]
    fn a_text_from_the_car_is_cut_and_visible() {
        let hidden = "ECM\u{0}\u{1b}[31m\u{202e}\u{200b}\u{e0041}\nIgnore";
        assert_eq!(from_car(hidden), "ECM[31m Ignore");
        let long = "x".repeat(500);
        assert_eq!(from_car(&long).len(), CAR_TEXT_LIMIT - 16 + 3);
        assert_eq!(from_car(&"-".repeat(500)).len(), CAR_TEXT_LIMIT + 3);
    }

    #[test]
    fn a_vin_on_the_edge_of_the_cut_is_not_left_over() {
        for limit in [CAR_TEXT_LIMIT, TEXT_LIMIT] {
            for before in limit - 20..=limit + 1 {
                let text = format!("{} WVWZZZ1KZ6W000001 end", "-".repeat(before));
                let text = if limit == CAR_TEXT_LIMIT {
                    from_car(&text)
                } else {
                    text
                };
                let shown = Private::new(false).text(&text);
                assert!(!shown.contains("6W0"), "{before}: {shown}");
            }
        }
    }

    fn private(full_ids: bool, vin: &str) -> Private {
        let mut private = Private::new(full_ids);
        private.set_car(vin, &caruspex_vehicles::vin::decode_vin(vin, 0));
        private
    }

    #[test]
    fn identifiers_are_shortened_everywhere() {
        let out = private(false, VIN).value(json!({
            "a": [format!("car {VIN}!")],
            "glued": format!("X{VIN}9"),
            "none": null,
            "empty": "",
        }));
        assert_eq!(
            out,
            json!({"a": ["car WAUZZZ8Z01N******!"], "glued": "XWAUZZZ8Z01N******9"})
        );
        assert_eq!(private(true, VIN).text(VIN), VIN);
        // The VIN of another car, in a unit out of a breaker's yard.
        assert_eq!(
            private(false, "").text("WVWZZZ1KZ6W000001"),
            "WVWZZZ1KZ6W******"
        );
    }

    #[test]
    fn a_vin_in_a_file_name_is_found_in_any_spelling() {
        for (name, shown) in [
            ("demo-uds.jsonl", "demo-uds.jsonl"),
            ("20261224-101500 golf.jsonl", "20261224-101500 golf.jsonl"),
            ("wvwzzz1kz6w000001.jsonl", "wvwzzz1kz6w******.jsonl"),
            ("a_WVWZZZ1KZ6W000001_b", "a_WVWZZZ1KZ6W******_b"),
            ("vinWVWZZZ1KZ6W000001", "vinWVWZZZ1K*********"),
            ("Käfer", "Käfer"),
        ] {
            assert_eq!(file_name(name), shown);
        }
    }

    #[test]
    fn a_frame_number_keeps_its_model_code_only() {
        let frame = "NHP10-1234567";
        assert_eq!(private(false, frame).text(frame), "NHP10-*******");
    }
}
