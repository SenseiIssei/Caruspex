//! live and clear: one reading of the usual values, and mode 04.

use caruspex_link::Elm327;
use caruspex_protocols::Obd2;
use caruspex_record::JsonWriter;

use super::{json_adapter, json_value, print_value};
use crate::out::say;

pub fn live(elm: &mut Elm327, as_json: bool) -> i32 {
    let mut obd = Obd2::new(elm);
    let values = obd.read_live_values(caruspex_data::pids::default_live_pids());
    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object();
        json_adapter(&mut json, obd.elm());
        json.key("values").begin_array();
        for v in &values {
            json_value(&mut json, v);
        }
        json.end_array().end_object();
        say(&json.text());
        return 0;
    }
    for v in &values {
        print_value(v);
    }
    0
}

/// Ends with code 4 when nothing was cleared, like the other commands the car
/// could not serve, so that a script sees it.
pub fn clear(elm: &mut Elm327, as_json: bool) -> i32 {
    let mut obd = Obd2::new(elm);
    let result = obd.clear_faults();
    let code = if result.is_ok() { 0 } else { 4 };
    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object();
        json_adapter(&mut json, obd.elm());
        json.field("cleared", &result.is_ok());
        if let Err(error) = &result {
            let text = if error.is_empty() {
                "Clearing failed: codes are still stored."
            } else {
                error
            };
            json.field("error", text);
        }
        json.end_object();
        say(&json.text());
        return code;
    }
    match result {
        Ok(()) => say("Fault memory cleared.\n"),
        Err(error) => {
            say("Clearing failed.\n");
            if !error.is_empty() {
                say(&format!("{error}\n"));
            }
        }
    }
    code
}
