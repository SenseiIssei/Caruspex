//! `lifetime`: distance, fuel and run time since the car was new.

use caruspex_link::Elm327;
use caruspex_protocols::lifetime::{Counter, LAYOUT_CONFIRMED};
use caruspex_protocols::{LifetimeValues, Obd2};
use caruspex_record::JsonWriter;

use super::{fixed, json_adapter};
use crate::out::{ljust, say};

const NOTHING: &str = "The car does not give out lifetime values (mode 09, InfoType 17, and PID 7F). New cars in the EU have to since 2021, electric cars do not.";

fn hex(data: &[u8]) -> String {
    let bytes: Vec<String> = data.iter().map(|b| format!("{b:02X}")).collect();
    bytes.join(" ")
}

fn line(name: &str, value: Option<f64>, digits: usize, unit: &str) {
    if let Some(value) = value {
        say(&format!(
            "  {} {:>10} {unit}\n",
            ljust(name, 24),
            fixed(value, digits)
        ));
    }
}

fn json_counter(json: &mut JsonWriter, key: &str, counter: &Counter) {
    json.key(key).begin_object();
    json_number(json, "recent", counter.recent);
    json_number(json, "lifetime", counter.lifetime);
    json.end_object();
}

fn json_number(json: &mut JsonWriter, key: &str, value: Option<f64>) {
    json.key(key);
    match value {
        // Two decimals are all the counters have.
        Some(value) => json.value(&((value * 100.0).round() / 100.0)),
        None => json.null(),
    };
}

pub fn lifetime(elm: &mut Elm327, as_json: bool) -> i32 {
    // With headers on the answers of several control units stay apart. An
    // adapter that refuses them still reads a car with one that answers.
    let _ = elm.set_headers(true);
    let mut obd = Obd2::new(elm);
    let pids = obd.supported_pids();
    let v: LifetimeValues = obd.read_lifetime(&pids, true);
    let empty = !v.has_values() && v.raw.is_empty();

    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object();
        json_adapter(&mut json, obd.elm());
        json.field("layoutConfirmed", &LAYOUT_CONFIRMED)
            .field("ecuSource", &v.ecu_source);
        json_counter(&mut json, "distanceKm", &v.distance_km);
        json_counter(&mut json, "fuelLitres", &v.fuel_litres);
        json.key("litresPer100Km").begin_object();
        json_number(&mut json, "recent", v.recent_consumption());
        json_number(&mut json, "lifetime", v.consumption());
        json.end_object();
        json_number(&mut json, "engineHours", v.engine_hours);
        json_number(&mut json, "averageSpeedKmh", v.average_speed());
        json.key("raw").begin_array();
        for r in &v.raw {
            json.begin_object()
                .field("infoType", &format!("{:02X}", r.info_type))
                .field("ecuSource", &r.ecu_source)
                .field("data", &hex(&r.data))
                .end_object();
        }
        json.end_array();
        if empty {
            json.field("error", NOTHING);
        }
        json.end_object();
        say(&json.text());
        return if empty { 4 } else { 0 };
    }

    if empty {
        say(&format!("{NOTHING}\n"));
        return 4;
    }
    if v.has_values() {
        say("Since the car was new:\n");
        line("Distance", v.distance_km.lifetime, 1, "km");
        line("Fuel", v.fuel_litres.lifetime, 2, "l");
        line("Consumption", v.consumption(), 1, "l/100 km");
        line("Engine run time", v.engine_hours, 0, "h");
        line("Average speed", v.average_speed(), 0, "km/h");
    }
    if v.distance_km.recent.is_some() || v.fuel_litres.recent.is_some() {
        say("\nLately (at most 50 hours of driving, or since the faults were cleared):\n");
        line("Distance", v.distance_km.recent, 1, "km");
        line("Fuel", v.fuel_litres.recent, 2, "l");
        line("Consumption", v.recent_consumption(), 1, "l/100 km");
    }
    if !LAYOUT_CONFIRMED && v.has_counters() {
        say(
            "\nDistance and fuel are unconfirmed: how the bytes are laid out was checked on one car\nonly. Compare them with the odometer and the trip computer.\n",
        );
    }
    if !v.raw.is_empty() {
        say("\nAnswers as the car gave them (mode 09):\n");
        for r in &v.raw {
            say(&format!(
                "  {:02X}  {} {}\n",
                r.info_type,
                ljust(&r.ecu_source, 8),
                hex(&r.data)
            ));
        }
    }
    0
}
