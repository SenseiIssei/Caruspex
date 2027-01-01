//! What needs no car: fault codes and the vehicle catalog.

use caruspex_data::dtc::{DtcInfo, brand_family, cost_class_hint, lookup_dtc};
use caruspex_data::dtc_location::locate_dtc;
use caruspex_data::repairs::{PARTS, Shared, shared};
use caruspex_data::severity::severity_label;
use caruspex_vehicles::catalog::{self, VehicleGeneration};
use serde_json::{Value, json};

/// Cars per answer.
const CARS: usize = 5;

/// "Meaning from one source", and that a maker's code was looked up without
/// a brand.
fn note(info: &DtcInfo) -> String {
    let mut out = info.source_note().to_string();
    if info.manufacturer_specific && info.family.is_empty() {
        if !out.is_empty() {
            out.push_str(". ");
        }
        out.push_str("The maker defines this code, so the meaning depends on the brand");
    }
    out
}

/// P0301, C0035
fn is_code(code: &str) -> bool {
    let mut c = code.bytes();
    code.len() == 5
        && c.next().is_some_and(|b| b"PCBU".contains(&b))
        && c.next().is_some_and(|b| (b'0'..=b'3').contains(&b))
        && c.all(|b| b.is_ascii_hexdigit())
}

fn is_bmw_number(code: &str) -> bool {
    code.len() == 6 && code.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The five digit numbers of older Volkswagen group units, such as 00955.
fn is_vag_number(code: &str) -> bool {
    let number = code.trim().split('-').next().unwrap_or_default();
    number.len() == 5 && number.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn explain(code: &str, brand: &str) -> Result<Value, String> {
    let family = brand_family(brand);
    let info = lookup_dtc(code, brand);
    if !(is_code(&info.code)
        || family == "BMW" && is_bmw_number(&info.code)
        || family == "VAG" && is_vag_number(code))
    {
        return Err(
            "That is not a fault code. Codes look like P0301, C0035, B1000 or U0100; the six digit ones of BMW need brand BMW, the five digit ones of Volkswagen brand VW, Audi, Seat or Skoda."
                .into(),
        );
    }
    let brand_note = if !brand.is_empty() && family.is_empty() {
        "No own code list for this brand, the general meaning is shown"
    } else {
        ""
    };
    Ok(json!({
        "code": info.code,
        "meaning": info.text,
        "part": locate_dtc(&info.code, brand).part.map(|p| p.label()),
        "urgency": severity_label(info.severity),
        "driving": info.advice,
        "causes": info.causes,
        "causes_note": info.causes_note(),
        "checks": info.checks,
        "cost": cost_class_hint(info.cost_class),
        "system": info.system_name,
        "known": info.known,
        "maker_code": info.manufacturer_specific,
        "meaning_from": info.family_label,
        "note": note(&info),
        "brand_note": brand_note,
        "after_repairs": shared(&info.code, brand).map(|s| after_repairs(&s)),
    }))
}

/// What it was in the end on other cars, as people told after the repair.
fn after_repairs(told: &Shared) -> Value {
    let parts: Vec<Value> = told
        .parts
        .iter()
        .filter_map(|(id, cars)| {
            let part = PARTS.iter().find(|p| p.id == *id)?;
            Some(json!({"part": part.name.get(), "cars": cars}))
        })
        .collect();
    json!({
        "cars": told.cars,
        "same_brand_only": told.same_brand,
        "it_was": parts,
        "note": "Told by people after a repair, nobody checked it. A hint where to look first, no proof for this car.",
    })
}

/// One fault code as the reading tools show it.
pub(crate) fn code_row(code: &str, brand: &str) -> Value {
    let info = lookup_dtc(code, brand);
    json!({
        "code": code,
        "meaning": info.text,
        "part": locate_dtc(code, brand).part.map(|p| p.label()),
        "urgency": severity_label(info.severity),
        "system": info.system_name,
        "note": note(&info),
    })
}

pub(crate) fn find_vehicle(query: &str, year: i32, offset: usize) -> Value {
    // One more than shown tells whether there is a next page.
    let mut hits = catalog::search(query, offset + CARS + 1);
    let more = hits.len() > offset + CARS;
    hits.truncate(offset + CARS);
    let cars: Vec<Value> = hits.iter().skip(offset).map(|g| car_row(g, year)).collect();
    let note = if hits.is_empty() {
        "Nothing found. Try brand and model only."
    } else if cars.is_empty() {
        "There are no more cars; the ones before this offset were all."
    } else {
        ""
    };
    json!({
        "note": note,
        "cars": cars,
        "next_offset": more.then_some(offset + CARS),
    })
}

pub(crate) fn car_row(g: &VehicleGeneration, year: i32) -> Value {
    json!({
        "car": catalog::display_name(g),
        "engines": catalog::powertrain_text(g.powertrains),
        "socket": catalog::socket_text_for(g, year),
        "plug": catalog::connector_name(catalog::connector_for(g, year)),
        "support": catalog::support_name(catalog::support_for(g, year, 0)),
        "diagnosis": catalog::diagnosis_text(g, year),
        "warning": if catalog::never_over_can(g, year) { catalog::never_over_can_text() } else { "" },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_i18n::{Language, with_language};

    #[test]
    fn a_code_is_explained_and_nonsense_is_not() {
        with_language(Language::English, || {
            let misfire = explain("p0301", "").unwrap();
            assert_eq!(misfire["code"], "P0301");
            assert_eq!(misfire["known"], true);
            assert!(misfire["causes"].as_array().is_some_and(|c| !c.is_empty()));
            let maker = explain("P1127", "").unwrap();
            assert!(maker["note"].as_str().unwrap().contains("brand"));
            for bad in ["", "hello", "04", "P03", "PZZZZ", "123456", "; rm -rf"] {
                assert!(explain(bad, "").is_err(), "{bad}");
            }
            assert!(explain("123456", "BMW").is_ok());
        });
    }

    #[test]
    fn what_it_was_on_other_cars_is_told_with_its_number() {
        with_language(Language::English, || {
            let told = after_repairs(&Shared {
                cars: 5,
                parts: vec![("ignition_coil", 4), ("wiring", 1)],
                same_brand: true,
            });
            assert_eq!(told["cars"], 5);
            assert_eq!(
                told["it_was"][0],
                json!({"part": "Ignition coil", "cars": 4})
            );
            assert_eq!(told["it_was"][1]["cars"], 1);
        });
    }

    #[test]
    fn cars_come_in_pages() {
        with_language(Language::English, || {
            let first = find_vehicle("golf", 0, 0);
            assert_eq!(first["cars"].as_array().unwrap().len(), CARS);
            assert_eq!(first["next_offset"], CARS);
            let second = find_vehicle("golf", 0, CARS);
            assert_ne!(first["cars"][0], second["cars"][0]);
            assert!(!first["cars"][0]["socket"].as_str().unwrap().is_empty());
            let none = find_vehicle("xyzzy", 0, 0);
            assert!(none["cars"].as_array().unwrap().is_empty());
            let runner = find_vehicle("toyota 4runner 2003", 2003, 0);
            assert!(
                runner["cars"][0]["warning"]
                    .as_str()
                    .unwrap()
                    .contains("never over CAN")
            );
        });
    }
}
