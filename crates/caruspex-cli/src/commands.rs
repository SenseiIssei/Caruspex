//! The commands of caruspex_cli. Every text and every JSON field is the one
//! of the C++ version.

use caruspex_data::dtc::{FaultUnit, brand_for_codes, lookup_dtc, lookup_fault};
use caruspex_data::dtc_location::locate_dtc;
use caruspex_data::severity::severity_label;
use caruspex_link::Elm327;
use caruspex_protocols::{Fault, LiveValue, Obd2, VehicleStatus};
use caruspex_record::JsonWriter;
use caruspex_vehicles::catalog::{self, CatalogMatch};
use caruspex_vehicles::vin::{VinInfo, decode_vin};

use crate::out::{ljust, say};

// One module per group of commands; the output helpers stay here.
mod adapter;
mod custom;
mod did;
mod health;
mod kkl;
mod lifetime;
mod live;
mod log;
mod pids;
mod read;
mod uds;

pub(crate) use adapter::{ecus, info, probe};
pub(crate) use custom::{
    custom, leave_out_alarm_values, list_obdb_packs, load_custom_pids, obdb_query,
    unclear_references,
};
pub(crate) use did::{parse_dids, uds_did};
pub(crate) use health::health;
pub(crate) use health::{HealthRun, fault_level, run_health};
pub(crate) use kkl::{kkl, kkl_check, kline, tp20};
pub(crate) use lifetime::lifetime;
pub(crate) use live::{clear, live};
pub(crate) use log::{LogPids, log, parse_log_pids};
pub(crate) use pids::pids;
pub(crate) use read::{freeze, read, vin};
pub(crate) use uds::say_alarm_notice;
pub(crate) use uds::{parse_uds_ids, uds};

/// `printf("%.Nf")` for the rounding the C library does.
fn fixed(value: f64, digits: usize) -> String {
    format!("{value:.digits$}")
}

// ---------------------------------------------------------------------------
// Output helpers
// ---------------------------------------------------------------------------

pub(crate) fn print_value(v: &LiveValue) {
    if !v.text.is_empty() {
        say(&format!("  {} {}\n", ljust(&v.name, 40), v.text));
    } else {
        say(&format!(
            "  {} {:>10.2} {}\n",
            ljust(&v.name, 40),
            v.value,
            v.unit
        ));
    }
}

fn json_value(json: &mut JsonWriter, v: &LiveValue) {
    json.begin_object()
        .field("pid", &v.pid)
        .field("key", &v.key)
        .field("sub", &v.sub)
        .field("name", &v.name)
        .field("value", &v.value)
        .field("unit", &v.unit);
    if !v.text.is_empty() {
        json.field("text", &v.text);
    }
    if !v.ecu_source.is_empty() {
        json.field("ecu", &v.ecu).field("ecuSource", &v.ecu_source);
    }
    json.end_object();
}

fn json_adapter(json: &mut JsonWriter, elm: &Elm327) {
    json.key("adapter")
        .begin_object()
        .field("version", elm.version())
        .field("connection", &elm.transport_name())
        .field("protocol", elm.protocol_text())
        .field("can", &elm.is_can())
        .end_object();
}

/// The brand behind the VIN, for manufacturer-specific code texts. Empty if
/// the car gives no VIN or the VIN names no single brand.
#[derive(Default)]
pub(crate) struct VinContext {
    pub vin: String,
    pub info: VinInfo,
    pub matched: CatalogMatch,
    pub brand: String,
    /// The brand to look codes up with, see [`brand_for_codes`].
    pub code_brand: String,
}

/// The VIN the car sent with the network search (BMW ENET, DoIP), set once
/// after connecting. One car per run.
static NETWORK_VIN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub(crate) fn set_network_vin(vin: &str) {
    if !vin.is_empty() {
        let _ = NETWORK_VIN.set(vin.to_string());
    }
}

/// The VIN over OBD, else the one of the network search. A car without OBD
/// (`Elm327::without_obd`) is not asked.
pub(crate) fn car_vin(obd: &mut Obd2) -> String {
    let vin = if obd.elm().without_obd() {
        String::new()
    } else {
        obd.read_vin()
    };
    if vin.is_empty() {
        NETWORK_VIN.get().cloned().unwrap_or_default()
    } else {
        vin
    }
}

/// What a command that reads OBD says on a car that has none over this
/// way (BMW ENET without OBD), instead of an empty answer.
pub(crate) fn no_obd_text(command: &str) -> String {
    format!(
        "This car does not answer OBD over this connection (BMW ENET without OBD), so {command} has nothing to read. Its control units answer UDS: use uds for the fault memory of every unit."
    )
}

pub(crate) fn read_vin_context(obd: &mut Obd2) -> VinContext {
    let mut c = VinContext {
        vin: car_vin(obd),
        ..VinContext::default()
    };
    if c.vin.is_empty() {
        return c;
    }
    c.info = decode_vin(&c.vin, 0);
    c.matched = catalog::match_vin(&c.info);
    c.brand = if c.matched.brand.is_empty() {
        c.info.brand.clone()
    } else {
        c.matched.brand.clone()
    };
    c.code_brand = match c.matched.generation {
        Some(g) => catalog::code_brand(g),
        None => brand_for_codes(&c.brand, &c.info.brand_candidates),
    }
    .to_string();
    c
}

/// "What it can be: ...; ...", the usual causes of a fault in one line, the
/// likeliest `most` of them.
pub(crate) fn could_be(code: &str, brand: &str, unit: FaultUnit, most: usize) -> Option<String> {
    let mut causes = lookup_fault(code, brand, unit).causes;
    causes.truncate(most);
    (!causes.is_empty()).then(|| {
        format!(
            "{}: {}",
            caruspex_i18n::l("Was es sein kann", "What it can be"),
            causes.join("; ")
        )
    })
}

/// The fault text, with the meaning for the brand where it differs.
fn fault_text(code: &str, brand: &str) -> String {
    lookup_dtc(code, brand).text
}

/// The failure type and the class of WWH-OBD, a line each. Empty for cars
/// that do not send them.
pub(crate) fn fault_details(f: &Fault) -> Vec<String> {
    let mut lines = Vec::new();
    if f.failure_type != 0 {
        lines.push(f.failure_text());
    }
    if let Some(class) = f.emission_class {
        lines.push(format!("{}: {}", class.label(), class.text()));
    }
    lines
}

fn is_stored(kind: &str) -> bool {
    kind == caruspex_i18n::l("gespeichert", "stored")
}

fn json_faults(json: &mut JsonWriter, faults: &[Fault], brand: &str) {
    json.key("faults").begin_array();
    for f in faults {
        let info = lookup_dtc(&f.code, brand);
        let part = locate_dtc(&f.code, brand)
            .part
            .map(|p| p.label())
            .unwrap_or_default();
        json.begin_object()
            .field("code", &f.code)
            .field("kind", &f.kind)
            .field("text", &info.text)
            .field("severity", severity_label(info.severity))
            .field("system", &info.system_name)
            .field("part", &part)
            .key("causes")
            .begin_array();
        for cause in &info.causes {
            json.value(cause);
        }
        json.end_array();
        if !f.ecu_source.is_empty() {
            json.field("ecu", &f.ecu).field("ecuSource", &f.ecu_source);
        }
        // Only from cars that send them, so that the others look as before.
        if f.failure_type != 0 {
            json.field("failureType", &u32::from(f.failure_type))
                .field("failureText", &f.failure_text());
        }
        if let Some(class) = f.emission_class {
            json.field("emissionClass", class.letter())
                .field("emissionText", class.text());
        }
        json.end_object();
    }
    json.end_array();
}

fn json_status(json: &mut JsonWriter, status: &VehicleStatus) {
    json.key("status");
    if !status.valid {
        json.null();
        return;
    }
    json.begin_object()
        .field("milOn", &status.mil_on)
        .field("faultCount", &status.fault_count)
        .field("diesel", &status.compression_ignition)
        .key("readiness")
        .begin_array();
    for r in &status.readiness {
        json.begin_object()
            .field("name", &r.name)
            .field("ready", &r.ready)
            .end_object();
    }
    json.end_array().end_object();
}

/// An optional number as `value`, or `null`.
fn number_or_null(json: &mut JsonWriter, positive: bool, value: i32) {
    if positive {
        json.value(&value);
    } else {
        json.null();
    }
}

/// Prints an error as text, or as {"error": ...} with --json.
pub(crate) fn fail(as_json: bool, message: &str, code: i32) -> i32 {
    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object().field("error", message).end_object();
        say(&json.text());
    } else {
        say(&format!("{message}\n"));
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_i18n::{Language, with_language};
    use caruspex_protocols::obd2::EmissionClass;

    #[test]
    fn json_has_the_failure_type_and_the_class_only_where_the_car_sends_them() {
        let plain = Fault {
            code: "P2002".into(),
            ..Fault::default()
        };
        let full = Fault {
            failure_type: 0x64,
            emission_class: Some(EmissionClass::B1),
            ..plain.clone()
        };
        let text = |fault: &Fault| {
            with_language(Language::English, || {
                let mut json = JsonWriter::new();
                json.begin_object();
                json_faults(&mut json, std::slice::from_ref(fault), "");
                json.end_object();
                json.text()
            })
        };
        let before = text(&plain);
        assert!(!before.contains("failure") && !before.contains("emission"));
        let after: serde_json::Value = serde_json::from_str(&text(&full)).unwrap();
        let fault = &after["faults"][0];
        assert_eq!(fault["code"], "P2002");
        assert_eq!(fault["failureType"], 0x64);
        assert_eq!(fault["failureText"], "signal plausibility failure");
        assert_eq!(fault["emissionClass"], "B1");
        assert!(fault["emissionText"].as_str().unwrap().contains("too high"));
        assert!(fault_details(&plain).is_empty());
        assert_eq!(fault_details(&full).len(), 2);
    }
}
