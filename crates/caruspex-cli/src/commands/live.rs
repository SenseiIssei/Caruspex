//! live and clear: one reading of the usual values, and mode 04.

use caruspex_link::Elm327;
use caruspex_protocols::Obd2;
use caruspex_record::JsonWriter;

use super::{json_adapter, json_value, print_value};
use crate::out::say;

const NO_VALUES: &str = "The car gave no live values. Is the ignition on?";

/// Ends with code 4 when the car gave no value.
pub(crate) fn live(elm: &mut Elm327, as_json: bool) -> i32 {
    let mut obd = Obd2::new(elm);
    // A car says no to each value it does not have, and that takes time.
    let supported = obd.supported_pids();
    let pids: Vec<i32> = caruspex_data::pids::default_live_pids()
        .iter()
        .copied()
        .filter(|pid| supported.is_empty() || supported.contains(pid))
        .collect();
    let values = obd.read_live_values(&pids);
    // Like the other commands the car could not serve.
    let code = if values.is_empty() { 4 } else { 0 };
    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object();
        json_adapter(&mut json, obd.elm());
        json.key("values").begin_array();
        for v in &values {
            json_value(&mut json, v);
        }
        json.end_array();
        if values.is_empty() {
            json.field("error", NO_VALUES);
        }
        json.end_object();
        say(&json.text());
        return code;
    }
    if values.is_empty() {
        say(&format!("{NO_VALUES}\n"));
    }
    for v in &values {
        print_value(v);
    }
    code
}

/// Ends with code 4 when nothing was cleared, like the other commands the car
/// could not serve, so that a script sees it.
pub(crate) fn clear(elm: &mut Elm327, as_json: bool) -> i32 {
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
