// The packs imported from OBDb (tools/gen_obdb.py, data/obdb/).
//
// tests/fixtures/obdb_signals.json holds real OBDb commands with an answer
// recorded on a real car and the values OBDb's own decoder gives for it (its
// test cases). tools/gen_obdb.py --fixtures converts them the same way as the
// whole import into tests/fixtures/obdb_cases.json, and checks there that
// OBDb's decoder gives those values. Here the equations go through the Caruspex
// evaluator and, for the cars on 11-bit CAN, through the adapter as a pack.

mod common;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use caruspex_data::pids::PidCategory;
use caruspex_i18n::Language;
use caruspex_link::Elm327;
use caruspex_net::can_bus::{CanElm, CanFrame, CanLink};
use caruspex_record::{
    AddressBytes, BatteryValue, CustomPid, CustomPidReader, CustomReading, NoValue, OBDB_KEY_BASE,
    TorqueEquation, USER_KEY_BASE, obdb_battery_values, obdb_pack, obdb_pack_pids, obdb_packs,
    obdb_packs_for, obdb_pid, obdb_search, obdb_stats, pack_category, pack_pids, pack_title,
};
use caruspex_vehicles::catalog;
use serde_json::Value;

use common::{DemoRig, ScriptCar, approx, german, language};

fn cases() -> Vec<Value> {
    let text = include_str!("fixtures/obdb_cases.json");
    let json: Value = serde_json::from_str(text).expect("fixture is JSON");
    json["entries"].as_array().unwrap().clone()
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn converted_real_signals_give_obdbs_values() {
    let _lang = german();
    let mut checked = 0;
    let mut nothing = 0;
    let mut skipped = BTreeSet::new();
    for entry in cases() {
        if let Some(reason) = entry["skip"].as_str() {
            skipped.insert(reason.to_string());
            continue;
        }
        let data = hex(entry["data"].as_str().unwrap());
        for signal in entry["signals"].as_array().unwrap() {
            if let Some(reason) = signal["skip"].as_str() {
                skipped.insert(reason.to_string());
                continue;
            }
            let equation = signal["equation"].as_str().unwrap();
            let eq = TorqueEquation::new(equation);
            assert!(eq.ok(), "{equation}: {}", eq.error());
            let value = eq
                .evaluate(&data)
                .unwrap_or_else(|e| panic!("{equation}: {e}"));
            let no_value = NoValue {
                from_below: signal["nullmin"].as_f64(),
                from_above: signal["nullmax"].as_f64(),
            };
            let Some(expected) = signal["expected"].as_f64() else {
                // The car said "no value".
                assert!(no_value.covers(value), "{} {value}", signal["id"]);
                nothing += 1;
                continue;
            };
            assert!(!no_value.covers(value), "{} {value}", signal["id"]);
            assert!(
                approx(value, expected),
                "{} {}: {equation} gives {value}, OBDb {expected}",
                entry["repo"],
                signal["id"]
            );
            checked += 1;
        }
    }
    assert!(checked > 110, "{checked}");
    assert!(nothing >= 6, "{nothing}");
    // The fixtures hold one example of each reason a signal is left out.
    for reason in ["enumeration", "session"] {
        assert!(skipped.contains(reason), "{reason}: {skipped:?}");
    }
}

#[test]
fn every_imported_equation_parses_and_keys_are_unique() {
    let _lang = german();
    let stats = obdb_stats();
    let packs = obdb_packs();
    assert_eq!(packs.len(), stats.packs);
    assert!(stats.vehicles > 400, "{stats:?}");
    assert!(stats.signals > 100_000, "{stats:?}");
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut equations = BTreeSet::new();
    let mut repos = BTreeSet::new();
    for pack in packs {
        assert!(ids.insert(pack.id.clone()), "{} twice", pack.id);
        assert!(pack.id.starts_with("obdb-"));
        repos.insert(pack.repo.clone());
        let pids = obdb_pack_pids(&pack.id);
        assert_eq!(pids.len(), pack.values, "{}", pack.id);
        assert!(!pids.is_empty(), "{}", pack.id);
        for p in &pids {
            assert!((OBDB_KEY_BASE..USER_KEY_BASE).contains(&p.key));
            keys.insert(p.key);
            assert_eq!(p.pack, pack.id);
            assert!(p.source.contains(&pack.repo));
            assert!(!p.name.is_empty() && !p.request.is_empty());
            equations.insert(p.equation.clone());
        }
    }
    assert_eq!(repos.len(), stats.vehicles);
    // Values shared by packs of one car keep their key, so there are no more
    // keys than imported signals.
    assert_eq!(keys.len(), stats.signals);
    for equation in &equations {
        let eq = TorqueEquation::new(equation);
        assert!(eq.ok(), "{equation}: {}", eq.error());
    }
}

#[test]
fn a_value_is_found_by_its_key() {
    let _lang = german();
    let pack = obdb_packs()
        .iter()
        .find(|p| p.repo == "Toyota-Prius")
        .unwrap();
    let pids = obdb_pack_pids(&pack.id);
    for p in [&pids[0], &pids[pids.len() / 2], pids.last().unwrap()] {
        let found = obdb_pid(p.key).expect("known key");
        assert_eq!(found.key, p.key);
        assert_eq!(found.equation, p.equation);
        assert_eq!(found.request, p.request);
    }
    assert!(obdb_pid(OBDB_KEY_BASE - 1).is_none());
    assert!(obdb_pid(USER_KEY_BASE).is_none());
}

#[test]
fn packs_are_matched_to_the_catalog_by_brand_model_and_year() {
    let _lang = german();
    // Every catalog model a pack names exists in the catalog.
    for pack in obdb_packs() {
        for (brand, model) in &pack.catalog {
            assert!(
                !catalog::generations(brand, model).is_empty(),
                "{}: {brand} {model} is not in the catalog",
                pack.repo
            );
        }
    }
    let repos = |brand: &str, model: &str, year: i32| -> BTreeSet<String> {
        obdb_packs_for(brand, model, year)
            .iter()
            .map(|p| p.repo.clone())
            .collect()
    };
    // By name, through a search alias of the catalog ("Kona Electric"),
    // without the drive word ("Camry Hybrid") and through data/obdb/aliases.csv.
    assert!(repos("Hyundai", "Ioniq 5", 2023).contains("Hyundai-IONIQ-5"));
    assert!(repos("Hyundai", "Kona", 2020).contains("Hyundai-Kona-Electric"));
    assert!(repos("Toyota", "Camry", 2020).contains("Toyota-Camry-Hybrid"));
    assert!(repos("Audi", "A3", 2018).contains("Audi-S3"));
    assert!(repos("Mercedes-Benz", "C-Klasse", 2016).contains("Mercedes-Benz-C-Class"));
    // A model year outside every pack: nothing; an unknown model: nothing.
    assert!(repos("Hyundai", "Ioniq 5", 1990).is_empty());
    assert!(repos("Trabant", "601", 1980).is_empty());
    // Exactly one pack of a car covers a given year.
    for year in 2005..=2024 {
        let packs: Vec<_> = obdb_packs_for("Toyota", "Prius", year)
            .into_iter()
            .filter(|p| p.repo == "Toyota-Prius")
            .collect();
        assert_eq!(packs.len(), 1, "{year}");
        assert!(packs[0].covers(year));
    }
    // A detected car from a VIN finds its pack: a 2020 Kona Electric.
    let vin = caruspex_vehicles::vin::decode_vin("KMHK381GFLU000000", 0);
    let found = catalog::match_vin(&vin);
    if let Some(g) = found.generation {
        assert!(
            !obdb_packs_for(g.brand, g.model, found.year).is_empty(),
            "{} {} {}",
            g.brand,
            g.model,
            found.year
        );
    }
}

#[test]
fn packs_cover_only_years_that_can_be_true() {
    // No socket before model year 1996, no pack for years to come: OBDb lists
    // the Fiat 500 from 1957, and one filter says 20232 (Lexus RX).
    for pack in obdb_packs() {
        assert!(
            pack.year_from == 0 || (1996..=2027).contains(&pack.year_from),
            "{} starts in {}",
            pack.id,
            pack.year_from
        );
        assert!(
            pack.year_to == 0 || (1996..=2027).contains(&pack.year_to),
            "{} ends in {}",
            pack.id,
            pack.year_to
        );
    }
    // Recorded answers filed under a year before the model existed.
    let first = |repo: &str| {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == repo)
            .map(|p| p.year_from)
            .min()
            .unwrap()
    };
    assert_eq!(first("Ford-Mustang-Mach-E"), 2021);
    assert_eq!(first("Ford-F-150-Lightning"), 2022);
    assert_eq!(first("Acura-ZDX"), 2024);
    // A Supra of 1998 is no GR Supra with the electronics of BMW.
    assert_eq!(first("Toyota-GR-Supra"), 2019);
}

#[test]
fn packs_under_another_name_reach_their_car() {
    let has = |brand: &str, model: &str, year: i32, repo: &str| {
        obdb_packs_for(brand, model, year)
            .iter()
            .any(|p| p.repo == repo)
    };
    // The catalog calls the cars before 2024 "Mini", OBDb "MINI Cooper".
    assert!(has("Mini", "Mini", 2010, "MINI-Cooper"));
    assert!(has("Mini", "Cooper", 2025, "MINI-Cooper"));
    assert!(has("BMW", "2er Coup\u{e9}", 2018, "BMW-2-Series"));
    assert!(has("BMW", "2er Active Tourer", 2018, "BMW-2-Series"));
    assert!(has(
        "BMW",
        "6er Gran Turismo",
        2019,
        "BMW-6-Series-Gran-Turismo"
    ));
    assert!(has("BMW", "i3", 2020, "BMW-i3s"));
    assert!(has("Alpina", "XB7", 2022, "BMW-ALPINA-XB7"));
    // Sold as XV outside North America until 2023.
    assert!(has("Subaru", "XV", 2019, "Subaru-Crosstrek"));
}

/// The values a pack makes of an answer of `header` to `request`; None where
/// the car says "no value".
fn values_of(repo: &str, year: i32, header: &str, request: &str, data: &str) -> Vec<Option<f64>> {
    let pack = obdb_packs()
        .iter()
        .find(|p| p.repo == repo && p.covers(year))
        .unwrap_or_else(|| panic!("no {repo} pack for {year}"));
    obdb_pack_pids(&pack.id)
        .iter()
        .filter(|p| p.header == header && p.request == request)
        .map(|p| {
            let value = TorqueEquation::new(&p.equation)
                .evaluate(&hex(data))
                .unwrap_or_else(|e| panic!("{repo} {request} {}: {e}", p.equation));
            (!p.no_value.covers(value)).then_some(value)
        })
        .collect()
}

#[test]
fn psa_values_match_the_recorded_answers() {
    // Answers OBDb recorded on a 208 (2021), an e-208 (2020, 2022) and a
    // Mokka-e (2023), and what they mean (FIELD_FIXES in tools/gen_obdb.py).
    for (repo, year, header, request, data, expected) in [
        ("Peugeot-208", 2021, "6A8", "22D519", "0DFC", 223.75),
        ("Peugeot-208", 2021, "6A8", "22D519", "0E02", 224.125),
        ("Peugeot-208", 2021, "6A8", "22D525", "0BA5", 186.3125),
        ("Peugeot-208", 2021, "6A8", "22D52F", "0016", 2.1484375),
        ("Peugeot-208", 2021, "6A8", "22D530", "493E", 300_000.0),
        ("Peugeot-208", 2021, "6A8", "22D544", "03FD", 1.021),
        ("Peugeot-208", 2021, "6A8", "22D54A", "04FB", 1.2451171875),
        ("Peugeot-208", 2021, "6A8", "22D556", "0678", 1656.0),
        ("Peugeot-e-208", 2020, "6A2", "22D49C", "01526D", 86637.0),
        ("Peugeot-e-208", 2020, "6A6", "22D49C", "0001526D", 86637.0),
        ("Peugeot-e-208", 2020, "6B4", "22D49C", "0549B400", 86637.0),
        ("Peugeot-e-208", 2022, "6A2", "22D402", "2A4B", 84.5859375),
        ("Peugeot-e-208", 2022, "6A2", "22D880", "FF34", -20.4),
        ("Peugeot-e-208", 2022, "6A2", "22D8D0", "FF39", -19.9),
        ("Peugeot-e-208", 2022, "6B4", "22D86F", "0F91", 3.985),
        ("Peugeot-e-208", 2020, "6B4", "22D822", "3881", 14.465),
        // The same units in cars without a recorded answer.
        ("Peugeot-2008", 2021, "6A2", "22D49C", "01526D", 86637.0),
        ("Peugeot-2008", 2021, "6A6", "22D49C", "0001526D", 86637.0),
        ("Peugeot-2008", 2021, "6B4", "22D49C", "0549B400", 86637.0),
        ("Peugeot-3008", 2021, "6A2", "22D402", "2A4B", 84.5859375),
        ("Peugeot-5008", 2021, "6A2", "22D8EF", "FB", -5.0),
        ("Jeep-Avenger", 2024, "6B4", "22D49C", "0549B400", 86637.0),
        ("VauxhallOpel-Corsa-e", 2021, "6A2", "22D496", "FFF6", -5.0),
    ] {
        let values = values_of(repo, year, header, request, data);
        assert!(!values.is_empty(), "{repo} has no {header} {request}");
        for value in values {
            let value = value.unwrap_or_else(|| panic!("{repo} {request}: no value"));
            assert!(
                (value - expected).abs() < 1e-6,
                "{repo} {header} {request} {data}: {value}, not {expected}"
            );
        }
    }
    // FFFFFFFF, recorded at 6A6 of the e-208 of 2022, is no mileage.
    for (header, data) in [("6A2", "FFFFFF"), ("6A6", "FFFFFFFF"), ("6B4", "FFFFFFFF")] {
        let values = values_of("Peugeot-e-208", 2022, header, "22D49C", data);
        assert_eq!(values, [None], "{header}");
    }
    // 108 cells and twelve empty places.
    let answer = "0F1A".repeat(108) + &"0000".repeat(12);
    let cells = values_of("VauxhallOpel-Mokka", 2023, "6B4", "22D440", &answer);
    assert_eq!(cells.len(), 120);
    assert_eq!(cells.iter().flatten().count(), 108);
    // Nothing shows the byte order of these, so they are not offered.
    for request in ["22D509", "22D545", "22D54F"] {
        assert!(values_of("Peugeot-508", 2020, "6A8", request, "0102").is_empty());
    }
    // The battery page finds the cells and the 12 V battery.
    let pack = obdb_packs()
        .iter()
        .find(|p| p.repo == "Peugeot-e-208" && p.covers(2022))
        .unwrap();
    let shorts: BTreeSet<String> = obdb_pack_pids(&pack.id)
        .into_iter()
        .map(|p| p.short_name)
        .collect();
    for short in ["Cell V min", "Cell V max", "12V"] {
        assert!(shorts.contains(short), "{short}: {shorts:?}");
    }
}

/// The name without the mark of a value that no car has confirmed.
fn plain_name(name: &str) -> &str {
    name.strip_suffix(" (unbestätigt)")
        .or_else(|| name.strip_suffix(" (unconfirmed)"))
        .unwrap_or(name)
}

/// The value of the English name in the packs of a repository that ask for
/// `request`, from an answer: None where no pack has it, Some(None) where the
/// car says "no value".
fn named_value(repo: &str, request: &str, name: &str, data: &str) -> Option<Option<f64>> {
    let _lang = language(Language::English);
    let mut found = None;
    for pack in obdb_packs().iter().filter(|p| p.repo == repo) {
        for p in obdb_pack_pids(&pack.id) {
            if p.request != request || plain_name(&p.name) != name {
                continue;
            }
            let value = TorqueEquation::new(&p.equation)
                .evaluate(&hex(data))
                .unwrap_or_else(|e| panic!("{repo} {request} {}: {e}", p.equation));
            found = Some((!p.no_value.covers(value)).then_some(value));
        }
    }
    found
}

#[test]
fn wrong_scalings_of_obdb_are_corrected() {
    // REPO_FIXES and mg_fix in tools/gen_obdb.py, with the proof there.
    for (repo, request, name, data, expected) in [
        (
            "Audi-e-tron-GT",
            "221E33",
            "HV battery cell voltage, maximum",
            "9C40",
            Some(4.0),
        ),
        (
            "Audi-RS-e-tron",
            "221E34",
            "HV battery cell voltage, minimum",
            "9088",
            Some(3.7),
        ),
        (
            "Audi-e-tron-GT",
            "222AB2",
            "HV battery, max energy",
            "0690",
            Some(84.0),
        ),
        (
            "BMW-3-Series",
            "224436",
            "Absolute oil pressure",
            "0FA0",
            Some(400.0),
        ),
        (
            "Aiways-U5",
            "221000",
            "Minimum cell voltage",
            "0EF9",
            Some(3.833),
        ),
        (
            "Aiways-U5",
            "221001",
            "Maximum cell voltage",
            "0F06",
            Some(3.846),
        ),
        (
            "Haval-Jolion-HEV",
            "221110",
            "Motor speed, GMCU",
            "7FFF",
            Some(-1.0),
        ),
        (
            "Haval-Jolion-HEV",
            "222110",
            "Motor speed",
            "91D9",
            Some(4569.0),
        ),
        (
            "Polestar-2",
            "229861",
            "High voltage system current",
            "0FC7",
            Some(403.9),
        ),
        (
            "Polestar-2",
            "2249D4",
            "Electric front axle drive torque",
            "000003FE",
            Some(-0.2),
        ),
        (
            "Subaru-Crosstrek",
            "221024",
            "Front right wheel speed",
            "0B2A",
            Some(160.7625),
        ),
        ("MG-MG4", "22B921", "Odometer", "000000", None),
        ("MG-MG4", "22B921", "Odometer", "00C350", Some(50000.0)),
    ] {
        let value = named_value(repo, request, name, data);
        let Some(value) = value else {
            panic!("{repo} has no {request} {name}");
        };
        match (value, expected) {
            (Some(v), Some(e)) => assert!((v - e).abs() < 1e-6, "{repo} {name}: {v}, not {e}"),
            (v, e) => assert_eq!(v, e, "{repo} {request} {name}"),
        }
    }
    // Every wheel of the Solterra is a sensor whose place is not known.
    assert!(
        named_value(
            "Subaru-Solterra",
            "221005",
            "Tire sensor 1 pressure",
            "0000000000000000"
        )
        .is_some()
    );
    assert!(
        named_value(
            "Subaru-Solterra",
            "221004",
            "Tire sensor 4 temperature",
            "00000000"
        )
        .is_some()
    );

    // Left out, because nothing shows what the numbers mean.
    let asks = |repo: &str, header: &str, request: &str| {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == repo)
            .flat_map(|p| obdb_pack_pids(&p.id))
            .any(|p| p.request == request && p.header.ends_with(header))
    };
    assert!(!asks("Fiat-500X", "18DA10F1", "222005") && !asks("FIAT-500X", "18DA10F1", "222005"));
    assert!(!asks("Ram-1500", "7E0", "22A0A3") && asks("Ram-2500", "7E0", "22A0A3"));
    assert!(!asks("BYD-Sealion-6", "7E0", "220107") && asks("BYD-Sealion-6", "7E0", "22010F"));
    // Fields that a recording shows to be cut wrong, and a steering angle of
    // -720 degrees at 0000.
    assert!(!asks("Ram-2500", "7E0", "21B7") && !asks("Ram-2500", "7E1", "225034"));
    assert!(!asks("Jeep-Cherokee", "18DA30F1", "220885"));
    // FFFF, all that is recorded of these four, is no value; the next lower
    // answer is one.
    for name in [
        "Regeneration counter",
        "Crankcase pressure",
        "Charge temperature",
        "Charge pressure",
    ] {
        let pid = obdb_packs()
            .iter()
            .filter(|p| p.repo == "Ram-2500")
            .flat_map(|p| obdb_pack_pids(&p.id))
            .find(|p| plain_name(&p.name) == name && p.no_value.from_above.is_some())
            .unwrap_or_else(|| panic!("{name}"));
        let read = |low: u8| {
            let answer: Vec<u8> = (0..40)
                .map(|i| if i % 2 == 0 { 0xFF } else { low })
                .collect();
            let shifted: Vec<u8> = answer.iter().skip(1).copied().collect();
            let full = [answer, shifted].map(|a| TorqueEquation::new(&pid.equation).evaluate(&a));
            full.map(|v| pid.no_value.covers(v.unwrap()))
        };
        assert_eq!(read(0xFF), [true, true], "{name}");
        assert!(read(0xFE).contains(&false), "{name}");
    }
    // The engine unit of the MG3 answers the same request, the battery counts.
    let battery_health = |repo: &str| {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == repo)
            .flat_map(|p| obdb_pack_pids(&p.id))
            .any(|p| p.request == "22B061" && p.response == "7ED")
    };
    assert!(!battery_health("MG-MG3") && battery_health("MG-MG4"));

    // The oil temperature goes, the other values of the same answer stay.
    let oil = |repo: &str| {
        let name = "Transmission fluid temperature";
        named_value(repo, "2102", name, "0000000000000000000000")
    };
    assert!(oil("Mitsubishi-ASX").is_none() && oil("Mitsubishi-Triton").is_some());
    assert!(asks("Mitsubishi-ASX", "7E1", "2102") && asks("Mitsubishi-ASX", "7E1", "2103"));
    // OBDb calls the maker Haval, the catalog Great Wall.
    assert!(!obdb_packs_for("Great Wall", "Haval Jolion", 2023).is_empty());

    // FFFE and the byte FE of an MG are "no value", in every cell module.
    let mut modules = 0;
    for pack in obdb_packs().iter().filter(|p| p.repo.starts_with("MG-")) {
        for p in obdb_pack_pids(&pack.id) {
            if p.response == "7ED"
                && p.unit == "V"
                && (p.equation.contains("/2000+1") || p.equation.contains("*0.0005+1"))
            {
                let raw = TorqueEquation::new(&p.equation).evaluate(&[0xFF, 0xFE, 0xFF, 0xFE]);
                assert!(p.no_value.covers(raw.unwrap()), "{} {}", pack.id, p.name);
                modules += 1;
            }
        }
    }
    assert!(modules > 100, "{modules}");
}

#[test]
fn values_that_were_impossible_on_recorded_answers_are_corrected() {
    let max_t = "High voltage battery, max temperature";
    let oil = "Engine oil temperature";
    let shaft = "Automatic transmission output shaft mode, calculated";
    for (repo, request, name, data, expected) in [
        ("Polestar-2", "224945", max_t, "000032", Some(10.0)),
        ("Volvo-XC60", "224945", max_t, "001964", Some(15.0)),
        ("Volvo-XC40", "224945", max_t, "000032", None),
        (
            "Volvo-XC40",
            "224803",
            "High voltage battery voltage",
            "0166",
            None,
        ),
        (
            "Volvo-XC60",
            "22D900",
            "Transmission fluid temperature",
            "0106",
            Some(26.2),
        ),
        ("Volvo-XC40", "22DA89", "Engine torque", "FF06", Some(-25.0)),
        ("Volvo-XC40", "22DA89", "Engine torque", "0000", Some(0.0)),
        ("Volvo-S60", "22EE58", oil, "1F40", Some(80.0)),
        ("Volvo-S60", "22EE58", oil, "61A6", None),
        (
            "Volvo-S60",
            "224946",
            "12V battery state of charge",
            "000E1DC8",
            Some(92.5128),
        ),
        ("Porsche-Cayenne", "2211BE", oil, "0E66", Some(95.5)),
        ("Porsche-Cayenne", "2211BE", oil, "0009", None),
        ("Porsche-Cayenne", "2211BE", oil, "FFFE", None),
        (
            "Porsche-Panamera",
            "221151",
            "Electric motor 1 rpm",
            "0BB8",
            Some(1500.0),
        ),
        ("Peugeot-508", "22D653", shaft, "0DFF", Some(3583.0)),
        ("Peugeot-2008", "22D653", shaft, "0B01", Some(2817.0)),
        (
            "Renault-Clio",
            "220207",
            "Odometer",
            "0000E15B",
            Some(57691.0),
        ),
        ("Renault-Clio", "220207", "Odometer", "00000000", None),
        (
            "Nissan-ARIYA",
            "2221CC",
            "DC battery current, plus is charging",
            "FFF0",
            Some(-4.0),
        ),
        (
            "Nissan-ARIYA",
            "229005",
            "Open circuit voltage",
            "0F30",
            Some(388.8),
        ),
    ] {
        let value = named_value(repo, request, name, data);
        let Some(value) = value else {
            panic!("{repo} has no {request} {name}");
        };
        match (value, expected) {
            (Some(v), Some(e)) => assert!((v - e).abs() < 1e-6, "{repo} {name}: {v}, not {e}"),
            (v, e) => assert_eq!(v, e, "{repo} {request} {name}"),
        }
    }

    let asks = |repo: &str, request: &str| {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == repo)
            .flat_map(|p| obdb_pack_pids(&p.id))
            .any(|p| p.request == request)
    };
    // A number no factor explains, and a "gear" that only knows 1 and 2.
    for (repo, request) in [
        ("Volvo-S60", "22EE48"),
        ("Volvo-XC60", "22DA89"),
        ("Porsche-911", "2211BE"),
        ("BMW-3-Series", "22D031"),
        ("Peugeot-508", "22D491"),
        ("Peugeot-308", "22D429"),
        ("Nissan-ARIYA", "229003"),
    ] {
        assert!(!asks(repo, request), "{repo} {request}");
    }
    // The engine of the Macan has a knock sensor under the number of the clutch.
    let clutch = "Clutch_0 temperature calculated";
    assert!(asks("Porsche-Macan", "22120F"));
    assert!(named_value("Porsche-Macan", "22120F", clutch, "0000").is_none());
    assert!(asks("Peugeot-508", "22D429") && asks("Peugeot-308", "22D491"));
    // New in OBDb: fuel and oil level of the Peugeot 308 III.
    assert!(asks("Peugeot-308", "22DBA1") && asks("Peugeot-308", "22DCAE"));

    // The 29-bit units of the Qashqai are those of the one from 2021 on.
    let high_voltage = |year: i32| {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == "Nissan-Qashqai" && p.covers(year))
            .flat_map(|p| obdb_pack_pids(&p.id))
            .any(|p| p.header.starts_with("18DA"))
    };
    assert!(!high_voltage(2010) && !high_voltage(2018) && high_voltage(2023));
}

/// Name, unit and value of what a repository reads at the start of an answer.
fn unit_and_value(repo: &str, request: &str, name: &str, data: &str) -> (String, Option<f64>) {
    let _lang = language(Language::English);
    let pid = obdb_packs()
        .iter()
        .filter(|p| p.repo == repo)
        .flat_map(|p| obdb_pack_pids(&p.id))
        .find(|p| p.request == request && plain_name(&p.name) == name)
        .unwrap_or_else(|| panic!("{repo} has no {request} {name}"));
    let value = TorqueEquation::new(&pid.equation)
        .evaluate(&hex(data))
        .unwrap();
    (
        pid.unit.clone(),
        (!pid.no_value.covers(value)).then_some(value),
    )
}

#[test]
fn units_that_were_missing_or_wrong_are_corrected() {
    // The second half of REPO_FIXES in tools/gen_obdb.py, with the proof there.
    // The answers are recorded ones where OBDb has any.
    let toyota = "61002201ad1b4135567b0aec0003d700297a285129040006005d33f4";
    for (repo, request, name, data, unit, expected) in [
        (
            "Toyota-Camry-Hybrid",
            "221819",
            "Hybrid battery block 1 average voltage",
            "BD0B",
            "V",
            Some(3.692),
        ),
        (
            "Audi-Q4-e-tron",
            "2215D6",
            "Power efficiency",
            "C8",
            "%",
            Some(95.0),
        ),
        (
            "Ford-Bronco",
            "22DD01",
            "Transmission odometer",
            "012EE6",
            "km",
            Some(77542.0),
        ),
        (
            "Audi-S4",
            "22137A",
            "Ignition angle current cylinder",
            "59",
            "°",
            Some(-2.25),
        ),
        (
            "Audi-TT",
            "221800",
            "Front left wheel speed",
            "01F4",
            "km/h",
            Some(50.0),
        ),
        (
            "Dacia-Sandero",
            "22240D",
            "Inlet air temperature",
            "0B54",
            "°C",
            Some(17.0),
        ),
        (
            "Ford-F-350",
            "221674",
            "Transmission fluid temperature, variant 2",
            "0441",
            "°F",
            Some(136.125),
        ),
        (
            "BMW-3-Series",
            "22D12A",
            "Trip average consumption since reset",
            "00B9",
            "kWh/100 km",
            Some(18.5),
        ),
        (
            "Mazda-CX-60",
            "2261B1",
            "Fuel level",
            "64",
            "%",
            Some(100.0),
        ),
        ("Mazda-CX-5", "2261B1", "Fuel level", "37", "l", Some(55.0)),
        (
            "Lexus-IS",
            "2210CD",
            "Low fuel pressure sensor",
            "8F3C",
            "kPa",
            Some(390.05),
        ),
        (
            "Dacia-Duster",
            "222850",
            "Richness correction, operating",
            "8000",
            "",
            Some(0.999989),
        ),
        (
            "Audi-Q8",
            "221E3D",
            "HV battery current",
            "0245FE",
            "A",
            Some(-10.1),
        ),
        ("Lexus-GX", "2101", "Coolant temp", toyota, "°C", Some(83.0)),
        (
            "Lexus-GX",
            "2101",
            "Engine speed",
            toyota,
            "1/min",
            Some(699.0),
        ),
        (
            "Lexus-GX",
            "2101",
            "Mass air flow",
            toyota,
            "g/s",
            Some(4.29),
        ),
        (
            "Lexus-GX-460",
            "2101",
            "Battery voltage",
            toyota,
            "V",
            Some(13.3),
        ),
        (
            "Toyota-Avalon-Hybrid",
            "2129",
            "Fuel input",
            "7B",
            "l",
            Some(61.5),
        ),
        (
            "Lexus-CT-200h",
            "2129",
            "Set temperature, driver side, raw",
            "0A",
            "",
            Some(10.0),
        ),
        (
            "Peugeot-2008",
            "22D475",
            "Cruise control set speed",
            "FF",
            "km/h",
            None,
        ),
        (
            "Peugeot-308",
            "22D476",
            "Vehicle speed limiter set speed",
            "00",
            "km/h",
            Some(0.0),
        ),
        (
            "Peugeot-2008",
            "22D472",
            "Low pressure fuel pump actuator duty cycle, raw",
            "526C",
            "",
            Some(21100.0),
        ),
        (
            "Peugeot-508",
            "22D472",
            "Low pressure fuel pump actuator duty cycle",
            "0578",
            "%",
            Some(14.0),
        ),
    ] {
        let (shown, value) = unit_and_value(repo, request, name, data);
        assert_eq!(shown, unit, "{repo} {request} {name}");
        match (value, expected) {
            (Some(v), Some(e)) => assert!((v - e).abs() < 1e-3, "{repo} {name}: {v}, not {e}"),
            (v, e) => assert_eq!(v, e, "{repo} {request} {name}"),
        }
    }

    // Answers of 25 and 27 bytes, where every value would sit at the wrong place.
    let engine_data = |repo: &str, year: i32| {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == repo && p.covers(year))
            .flat_map(|p| obdb_pack_pids(&p.id))
            .any(|p| p.header == "7E0" && p.request == "2101")
    };
    assert!(!engine_data("Toyota-Hiace", 2015) && !engine_data("Toyota-RAV4-Hybrid", 2017));
    assert!(!engine_data("Lexus-GX", 2015) && engine_data("Lexus-GX", 2021));
}

// COMMAND_FIXES and the odometers of REPO_FIXES in tools/gen_obdb.py.
#[test]
fn newer_nissan_and_the_renault_battery_ask_the_right_unit() {
    let ids = |repo: &str, year: i32| -> Vec<CustomPid> {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == repo && p.covers(year))
            .flat_map(|p| obdb_pack_pids(&p.id))
            .collect()
    };
    // Recorded on a Qashqai of 2021 next to 01 A6 with 46412.8 km.
    for (repo, data, km) in [
        ("Nissan-Qashqai", "00B564", 46436.0),
        ("Nissan-Z", "001647", 5703.0),
    ] {
        let (unit, value) = unit_and_value(repo, "220E01", "Odometer", data);
        assert_eq!((unit.as_str(), value), ("km", Some(km)), "{repo}");
    }
    assert_eq!(
        unit_and_value("Nissan-Altima", "220E01", "Odometer", "001647").0,
        "mi"
    );
    // The gearbox is not asked for values of the engine any more.
    for (repo, oil) in [
        ("Nissan-Rogue", true),
        ("Nissan-X-Trail", true),
        ("Nissan-Qashqai", false),
        ("Nissan-Juke", false),
    ] {
        let pids = ids(repo, 2023);
        assert!(!pids.is_empty(), "{repo}");
        let at_gearbox = |request: &str| {
            pids.iter()
                .any(|p| p.header == "18DA18F1" && p.request == request)
        };
        assert!(!at_gearbox("22111F") && !at_gearbox("22120C"), "{repo}");
        let engine = pids
            .iter()
            .find(|p| p.header == "18DA15F1" && p.request == "22111F");
        assert_eq!(engine.is_some(), oil, "{repo}");
        assert!(engine.is_none_or(|p| p.response == "18DAF115"), "{repo}");
    }
    for repo in ["Renault-Clio", "Renault-Captur", "Renault-Symbioz"] {
        for p in ids(repo, 2024).iter().filter(|p| p.header == "18DADBF1") {
            assert_eq!(p.response, "18DAF1DB", "{repo} {}", p.request);
        }
    }
    // Requests with Toyota formulas that the recorded Suzuki refuse.
    for repo in ["Suzuki-Splash", "Suzuki-Jimny", "Suzuki-Vitara"] {
        assert!(!ids(repo, 2016).iter().any(|p| p.request == "2101"));
    }
    assert!(ids("Suzuki-SX4", 2010).iter().any(|p| p.request == "2121"));
    for (year, answers) in [(2009, false), (2019, true), (2020, true), (2023, false)] {
        let packs = obdb_packs_for("Suzuki", "Swift", year);
        let mut pids = packs.iter().flat_map(|p| obdb_pack_pids(&p.id));
        assert_eq!(pids.any(|p| p.request == "2128"), answers, "Swift {year}");
    }
    let packs = obdb_packs_for("Suzuki", "Grand Vitara", 2008);
    assert!(!packs.iter().any(|p| p.repo == "Suzuki-XL7"));
}

// name_volkswagen_unit and COMMAND_FIXES in tools/gen_obdb.py. OBDb recorded the
// answers of a Formentor (17FE0076056210100000), an ID.4 and an Atlas from the
// unit that the request has to name.
#[test]
fn every_value_asks_the_unit_whose_answer_it_waits_for() {
    let mut volkswagen = 0;
    for pack in obdb_packs() {
        for p in obdb_pack_pids(&pack.id) {
            if let Some(unit) = p.header.strip_prefix("17FC00") {
                assert_eq!(
                    p.response,
                    format!("17FE00{unit}"),
                    "{} {}",
                    pack.repo,
                    p.request
                );
                volkswagen += 1;
            }
            assert!(
                !p.header.starts_with("18FC") && !p.header.ends_with("FC00F1"),
                "{} {} {}",
                pack.repo,
                p.header,
                p.request
            );
            // 7D8 is the radar of a Kia and 7DA the hybrid control of a Toyota.
            assert!(
                !(p.header == "7E0" && p.response == "7D8"
                    || p.header == "7D0" && p.response == "7DA"),
                "{} {} {}",
                pack.repo,
                p.header,
                p.request
            );
        }
    }
    assert!(volkswagen > 1000, "{volkswagen}");
}

// Recorded by OBDb on an EX30 of 2024 (FALLBACK in tools/gen_obdb.py).
#[test]
fn the_volvo_ex30_has_its_state_of_charge() {
    let packs = obdb_packs_for("Volvo", "EX30", 2024);
    assert_eq!(packs.len(), 1);
    let pids = obdb_pack_pids(&packs[0].id);
    assert_eq!(pids.len(), 1, "the 12 V battery is left out");
    assert_eq!(pids[0].request, "224801");
    let soc = TorqueEquation::new(&pids[0].equation).evaluate(&[0x88, 0x23]);
    assert!((soc.unwrap() - 69.702).abs() < 1e-3);
}

#[test]
fn values_without_a_free_source_stay_out() {
    // data/obdb/left-out.csv: whole models, and the values of one change.
    for repo in ["smart-1", "smart-forfour"] {
        assert!(obdb_packs().iter().all(|p| p.repo != repo), "{repo}");
    }
    let count = |repo: &str| {
        obdb_packs()
            .iter()
            .filter(|p| p.repo == repo)
            .map(|p| obdb_pack_pids(&p.id).len())
            .max()
    };
    assert_eq!(count("Mercedes-Benz-Sprinter"), None);
    assert!(count("Mercedes-Benz-E-Class").is_some());
}

#[test]
fn the_astra_k_has_only_what_an_astra_has_answered() {
    // Answers OBDb recorded on an Astra of 2019, tests/test_cases/2019/commands.
    let repo = "VauxhallOpel-Astra";
    for (header, request, data, expected) in [
        ("241", "225005", "0E18", 225.5),
        ("241", "225005", "0EF4", 239.25),
        ("241", "2290B1", "2F5C", 11.839_843_75),
        ("242", "228078", "75", 11.7),
        ("243", "224051", "57", 54.588_24),
    ] {
        let values = values_of(repo, 2019, header, request, data);
        assert_eq!(values.len(), 1, "{header} {request}");
        let value = values[0].unwrap();
        assert!((value - expected).abs() < 1e-4, "{request}: {value}");
    }
    let packs = obdb_packs().iter().filter(|p| p.repo == repo);
    let packs: Vec<_> = packs.collect();
    assert_eq!(packs.len(), 1);
    // The J before and the L after it have other electronics.
    assert_eq!((packs[0].year_from, packs[0].year_to), (2016, 2021));
    assert!(packs[0].recorded);
    let pids = obdb_pack_pids(&packs[0].id);
    assert_eq!(pids.len(), 177);
    // Taken from the Cruze (254, 7E1) and the Peugeot 308 (6A8, 752).
    for pid in &pids {
        assert!(["7E0", "241", "242", "243"].contains(&pid.header.as_str()));
    }
}

#[test]
fn a_value_far_beyond_its_limits_is_no_value() {
    // OBDb shows the limit there: 255 km/h, 100 A, 300 °C (far_beyond in tools/gen_obdb.py).
    let speed = "Front right wheel speed";
    let read = |repo: &str, request: &str, name: &str, data: &str| {
        unit_and_value(repo, request, name, data).1
    };
    assert_eq!(read("Audi-A3", "221001", speed, "01F4"), Some(50.0));
    assert_eq!(read("Audi-A3", "221001", speed, "2000"), None);
    // A limit that is a little too narrow does not hide the value or bend it.
    let torque = "Actual engine percent torque";
    assert_eq!(read("Ford-F-250", "22F462", torque, "E7"), Some(106.0));
    // Eighth gear, and P.
    let gear = "Gear, engaged";
    assert_eq!(read("Mazda-CX-60", "221E1F", gear, "08"), Some(8.0));
    assert_eq!(read("Mazda-CX-60", "221E1F", gear, "46"), None);
    // Nothing in a car is at -48 °C or hotter than 1400 °C.
    let coolant = "Coolant temperature, maximum value";
    assert_eq!(read("Seat-Leon", "221511", coolant, "00"), None);
    assert_eq!(read("Seat-Leon", "221511", coolant, "BE"), Some(94.5));
    let radiator = "Coolant temperature at radiator outlet";
    assert_eq!(read("Audi-S4", "221135", radiator, "F3ED"), None);

    // Values that recorded answers refute are gone, whatever the model.
    for (header, request, unit) in [
        ("7E0", "221340", "Nm"),
        ("7D2", "221802", "A"),
        ("7E0", "22F46B", "°C"),
        ("7E1", "22117A", "%"),
        ("7E1", "225034", "bar"),
    ] {
        assert!(
            !obdb_packs()
                .iter()
                .flat_map(|p| obdb_pack_pids(&p.id))
                .any(|p| p.header == header && p.request == request && p.unit == unit),
            "{header} {request}"
        );
    }
}

#[test]
fn cells_of_volkswagen_and_audi_fit_their_recorded_answers() {
    let read = |repo: &str, request: &str, name: &str, data: &str| {
        unit_and_value(repo, request, name, data).1
    };
    // Cells of 48 V and 400 V batteries in mV, and their sum.
    let (cell, sum) = ("HV battery cell 1 voltage", "HV battery cell voltage sum");
    let close = |value: Option<f64>, expected: f64| {
        assert!(
            value.is_some_and(|v| (v - expected).abs() < 0.01),
            "{value:?}, not {expected}"
        );
    };
    close(read("Audi-e-tron", "221E40", cell, "0E89"), 3.721);
    close(read("Audi-S4", "221E40", cell, "0E8D"), 3.725);
    close(read("Audi-e-tron", "221E3C", sum, "06220E"), 401.934);
    close(read("Volkswagen-e-Golf", "221E3C", sum, "00154392"), 340.22);
    assert_eq!(read("Audi-Q8-e-tron", "221E40", cell, "0E89"), None);
    // The e-Golf counts otherwise from 2017 on; recorded in 2015 and 2019.
    let golf = |year: i32, data: &str| {
        let _lang = language(Language::English);
        let pids: Vec<CustomPid> = obdb_packs()
            .iter()
            .filter(|p| p.repo == "Volkswagen-e-Golf" && p.covers(year))
            .flat_map(|p| obdb_pack_pids(&p.id))
            .filter(|p| p.request == "221E40")
            .collect();
        assert_eq!(pids.len(), 1, "{year}");
        TorqueEquation::new(&pids[0].equation)
            .evaluate(&hex(data))
            .ok()
    };
    close(golf(2015, "3E03"), 3.876);
    close(golf(2019, "0A0D"), 3.573);
}

#[test]
fn packs_have_titles_categories_and_a_search() {
    let pack = obdb_packs()
        .iter()
        .find(|p| p.repo == "Hyundai-IONIQ-5")
        .unwrap();
    {
        let _lang = language(Language::English);
        let title = pack_title(&pack.id);
        assert!(title.starts_with("Hyundai IONIQ 5"), "{title}");
        assert!(title.ends_with("(OBDb)"), "{title}");
    }
    {
        let _lang = german();
        assert!(pack_title(&pack.id).contains("Modelljahr"));
        assert_eq!(pack_category(&pack.id), PidCategory::HybridEv);
        assert_eq!(pack_pids(&pack.id).len(), pack.values);
        assert!(obdb_pack("obdb-nope").is_none());
        assert!(pack_title("obdb-nope").is_empty());
        let hits = obdb_search("ioniq 5 2024");
        assert!(hits.iter().any(|p| p.id == pack.id || p.repo == pack.repo));
        assert!(hits.iter().all(|p| p.covers(2024)));
        // A number that is no year is part of the name.
        let ram = obdb_search("ram 1500");
        assert!(!ram.is_empty());
        assert!(ram.iter().all(|p| p.model.contains("1500")), "{ram:?}");
        assert!(!obdb_search("f150").is_empty());
        assert!(!obdb_search("peugeot 2008").is_empty());
        // No hits in the middle of a word: AMG, Colorado.
        assert!(obdb_search("mg").iter().all(|p| p.make == "MG"));
        assert!(obdb_search("ora").iter().all(|p| p.make != "Chevrolet"));
        // The EV page finds the battery values by their short names.
        let shorts: BTreeSet<String> = obdb_pack_pids(&pack.id)
            .into_iter()
            .map(|p| p.short_name)
            .collect();
        assert!(shorts.contains("SOC"), "{shorts:?}");
    }
}

/// One fixture command, the imported values of that car and year it belongs
/// to and what OBDb gives for them (None: the car says "no value").
struct Case {
    entry: Value,
    pids: Vec<CustomPid>,
    expected: BTreeMap<String, Option<f64>>,
}

fn case(repo: &str, request: &str) -> Case {
    case_of(repo, request, "")
}

/// The same for one of several units that answer the request.
fn case_of(repo: &str, request: &str, unit: &str) -> Case {
    let entry = cases()
        .into_iter()
        .find(|e| {
            e["repo"] == repo
                && e["request"] == request
                && (unit.is_empty() || e["response"] == unit)
        })
        .unwrap();
    let header = entry["header"].as_str().unwrap();
    let year = entry["year"].as_i64().unwrap() as i32;
    let pack = obdb_packs()
        .iter()
        .find(|p| p.repo == repo && p.covers(year))
        .unwrap_or_else(|| panic!("no {repo} pack for {year}"));
    let pids: Vec<_> = obdb_pack_pids(&pack.id)
        .into_iter()
        .filter(|p| p.request == request && p.header == header)
        .filter(|p| unit.is_empty() || p.response == unit)
        .collect();
    let expected: BTreeMap<String, Option<f64>> = entry["signals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["equation"].is_string())
        .map(|s| {
            (
                s["name"].as_str().unwrap().to_string(),
                s["expected"].as_f64(),
            )
        })
        .collect();
    assert_eq!(pids.len(), expected.len(), "{repo} {request}");
    Case {
        entry,
        pids,
        expected,
    }
}

impl Case {
    /// The recorded frames: the id of the unit, then the data.
    fn frames(&self) -> Vec<String> {
        let frames = self.entry["frames"].as_array().unwrap();
        frames
            .iter()
            .map(|f| f.as_str().unwrap().to_string())
            .collect()
    }

    fn check(&self, readings: &[CustomReading]) {
        assert_eq!(self.pids.len(), readings.len());
        for (pid, reading) in self.pids.iter().zip(readings) {
            match self.expected[plain_name(&pid.name)] {
                Some(want) => {
                    assert!(reading.ok, "{}: {}", pid.name, reading.error);
                    assert!(
                        approx(reading.value.value, want),
                        "{}: {} vs {want}",
                        pid.name,
                        reading.value.value
                    );
                }
                None => {
                    // Never a number, and the reason is said.
                    assert!(!reading.ok && reading.no_value, "{}", pid.name);
                    assert!(reading.value.value.is_nan(), "{}", pid.name);
                    assert_eq!(reading.value.text, "kein Wert");
                    assert!(!reading.error.is_empty());
                }
            }
        }
    }
}

/// Reads a fixture command through a scripted ELM327.
fn read_through_adapter(repo: &str, request: &str) {
    let case = case(repo, request);
    let header = case.entry["header"].as_str().unwrap();
    let mut car = ScriptCar::new();
    assert!(car.connected);
    let unit = match case.pids[0].address_bytes {
        Some(a) => format!("{header}/{:02X}", a.target),
        None => header.to_string(),
    };
    car.set_frames(&format!("{unit}|{request}"), &case.frames());
    let readings = {
        let mut reader = CustomPidReader::new(&mut car.elm);
        reader.read_all(&case.pids)
    };
    assert_eq!(car.count(&format!("ATSH{header}")), 1);
    case.check(&readings);
}

/// Reads a fixture command through the front end of the CAN interfaces
/// (SLCAN, J2534, SocketCAN, PCAN, Kvaser), which gets single frames.
fn read_through_can_interface(repo: &str, request: &str) {
    let case = case(repo, request);
    let number = |name: &str| u32::from_str_radix(case.entry[name].as_str().unwrap(), 16).unwrap();
    let mut elm = Elm327::new();
    let link = RecordedUnit {
        request: number("header"),
        response: number("response"),
        target: case.pids[0].address_bytes.unwrap().target,
        command: hex(request),
        frames: case.frames().iter().map(|f| hex(&f[3..])).collect(),
        out: VecDeque::new(),
    };
    elm.connect(
        Box::new(CanElm::new(Box::new(link), "recorded", 500_000)),
        "6",
    )
    .unwrap();
    let readings = CustomPidReader::new(&mut elm).read_all(&case.pids);
    case.check(&readings);
}

/// A control unit on CAN that answers one request with recorded frames, the
/// rest of a long answer only after the flow control.
struct RecordedUnit {
    request: u32,
    response: u32,
    target: u8,
    command: Vec<u8>,
    frames: Vec<Vec<u8>>,
    out: VecDeque<CanFrame>,
}

impl CanLink for RecordedUnit {
    fn send(&mut self, frame: &CanFrame) -> bool {
        let answer = |id: u32, data: Vec<u8>| CanFrame {
            id,
            extended: false,
            data,
        };
        let d = &frame.data;
        if frame.id == 0x7DF && d[..3] == [0x02, 0x01, 0x00] {
            let bits = vec![0x06, 0x41, 0x00, 0xBE, 0x1F, 0xA8, 0x13, 0xAA];
            self.out.push_back(answer(0x7E8, bits));
        }
        if frame.id != self.request || d[0] != self.target {
            return true;
        }
        let frames = if d[1] >> 4 == 3 {
            &self.frames[1..]
        } else if d[2..].starts_with(&self.command) && usize::from(d[1]) == self.command.len() {
            &self.frames[..1]
        } else {
            &[]
        };
        let response = self.response;
        self.out
            .extend(frames.iter().map(|f| answer(response, f.clone())));
        true
    }
    fn receive(&mut self, _timeout_ms: u64) -> Option<CanFrame> {
        self.out.pop_front()
    }
    fn name(&self) -> String {
        "recorded".into()
    }
}

// BMW, Mini and the Toyota GR Supra name the unit in front of every frame
// and answer to the tester, F1; Toyota and Subaru ask their tire unit the
// same way and it repeats its own byte. The frames are recorded on cars.
#[test]
fn extended_addressing_reads_recorded_answers() {
    let _lang = german();
    for read in [read_through_adapter, read_through_can_interface] {
        // Battery temperatures of an X5, an answer of two frames.
        read("BMW-X5", "22DDC0");
        // An oil temperature the unit does not know.
        read("BMW-3-Series", "224408");
        read("Toyota-GR-Supra", "22DA25");
        read("Toyota-GR-Supra", "22D107");
        // Tire temperatures; three sensors of the BRZ have not reported.
        read("Toyota-RAV4", "2116");
        read("Subaru-BRZ", "2116");
    }
}

/// A car whose units all hear the broadcast address and answer what they
/// know. The rest of a long answer comes after a flow control to the unit's
/// own request id, which lies 8 below its answer id.
struct CrowdedBus {
    command: Vec<u8>,
    /// Answer id and frames, in the order the units are ready.
    units: Vec<(u32, Vec<Vec<u8>>)>,
    out: VecDeque<CanFrame>,
    flow_controls: Arc<Mutex<Vec<u32>>>,
}

impl CanLink for CrowdedBus {
    fn send(&mut self, frame: &CanFrame) -> bool {
        let answer = |id: u32, data: &[u8]| CanFrame {
            id,
            extended: false,
            data: data.to_vec(),
        };
        let d = &frame.data;
        if d[0] >> 4 == 3 {
            self.flow_controls.lock().unwrap().push(frame.id);
            for (id, frames) in self.units.iter().filter(|(id, _)| id - 8 == frame.id) {
                self.out.extend(frames[1..].iter().map(|f| answer(*id, f)));
            }
        } else if frame.id == 0x7DF && d[..3] == [0x02, 0x01, 0x00] {
            let bits = [0x06, 0x41, 0x00, 0xBE, 0x1F, 0xA8, 0x13, 0xAA];
            self.out.push_back(answer(0x7E8, &bits));
        } else if frame.id == 0x7DF && d[1..].starts_with(&self.command) {
            for (id, frames) in &self.units {
                self.out.push_back(answer(*id, &frames[0]));
            }
        }
        true
    }
    fn receive(&mut self, timeout_ms: u64) -> Option<CanFrame> {
        if self.out.is_empty() {
            std::thread::sleep(Duration::from_millis(timeout_ms));
        }
        self.out.pop_front()
    }
    fn name(&self) -> String {
        "crowded".into()
    }
}

// OBDb asks an MG4 at 7DF: the charge control (7EC) and the battery
// management (7ED) both answer 22 B001, recorded on the same car. Each value
// takes the answer of its own unit.
#[test]
fn a_broadcast_request_takes_the_answer_of_the_unit_it_is_meant_for() {
    let _lang = german();
    let charger = case_of("MG-MG4", "22B001", "7EC");
    let battery = case_of("MG-MG4", "22B001", "7ED");
    // Whoever is first, and with one that does not know the identifier.
    let refusal = || vec!["7E8037F2231AAAAAAAA".to_string()];
    for order in [[0, 1, 2], [2, 1, 0], [1, 0, 2]] {
        let answers = [charger.frames(), battery.frames(), refusal()];
        for case in [&charger, &battery] {
            // An ELM327 clone whose receive filter does nothing.
            let mut car = ScriptCar::new();
            let all: Vec<String> = order.iter().flat_map(|&i| answers[i].clone()).collect();
            car.set_frames("7DF|22B001", &all);
            car.clear_sent();
            let readings = CustomPidReader::new(&mut car.elm).read_all(&case.pids);
            case.check(&readings);
            assert!(!car.elm.headers_on(), "the adapter is left as it was");
            let unit = case.entry["response"].as_str().unwrap();
            assert_eq!(car.count("ATSH7DF"), 2, "asked and put back");
            assert_eq!(car.count(&format!("ATCRA{unit}")), 1);
            let request = u32::from_str_radix(unit, 16).unwrap() - 8;
            assert_eq!(car.count(&format!("ATFCSH{request:X}")), 1);
            assert_eq!(car.count("ATFCSH7DF"), 0);

            // A CAN interface: only the meant unit gets the flow control,
            // and its answer ends the request.
            let flow_controls = Arc::new(Mutex::new(Vec::new()));
            let bus = CrowdedBus {
                command: hex("22B001"),
                units: order
                    .iter()
                    .map(|&i| {
                        let frames = &answers[i];
                        let id = u32::from_str_radix(&frames[0][..3], 16).unwrap();
                        (id, frames.iter().map(|f| hex(&f[3..])).collect())
                    })
                    .collect(),
                out: VecDeque::new(),
                flow_controls: flow_controls.clone(),
            };
            let mut elm = Elm327::new();
            elm.connect(
                Box::new(CanElm::new(Box::new(bus), "crowded", 500_000)),
                "6",
            )
            .unwrap();
            let start = Instant::now();
            let readings = CustomPidReader::new(&mut elm).read_all(&case.pids);
            // Well under the 1 s the request would otherwise wait: that is
            // all this proves, and a tighter bound failed on a busy machine.
            assert!(start.elapsed() < Duration::from_millis(500));
            case.check(&readings);
            let long = case.frames().len() > 1;
            let wanted = if long { vec![request] } else { vec![] };
            assert_eq!(*flow_controls.lock().unwrap(), wanted);
        }
    }
    // Silence of the unit is no value, whatever the others say.
    let mut car = ScriptCar::new();
    car.set_frames("7DF|22B001", &charger.frames());
    let readings = CustomPidReader::new(&mut car.elm).read_all(&battery.pids);
    assert!(readings.iter().all(|r| !r.ok), "{readings:?}");
}

// OBDb reads the battery current of the I-PACE as a signed number, which its
// own recorded answers refute (CORRECTIONS in tools/gen_obdb.py).
#[test]
fn the_battery_current_of_the_i_pace_counts_from_8000() {
    let pack = &obdb_packs_for("Jaguar", "I-Pace", 2021)[0];
    let pids = obdb_pack_pids(&pack.id);
    let current = pids.iter().find(|p| p.request == "22490C").unwrap();
    let equation = TorqueEquation::new(&current.equation);
    for (answer, amps) in [
        ([0x80, 0x00], 0.0),
        ([0x80, 0x01], 0.025),
        ([0x81, 0x93], 10.075),
        ([0x8B, 0x6E], 73.15),
        ([0x99, 0x44], 161.7),
        ([0x76, 0xDE], -58.45),
        ([0x6F, 0xEA], -102.95),
    ] {
        assert!(approx(equation.evaluate(&answer).unwrap(), amps), "{amps}");
    }
    // Nobody has recorded it on the others with the same line in OBDb.
    for (brand, model) in [("Jaguar", "F-Pace"), ("Land Rover", "Defender")] {
        let packs = obdb_packs_for(brand, model, 2022);
        assert!(!packs.is_empty(), "{model}");
        for pack in packs {
            let pids = obdb_pack_pids(&pack.id);
            assert!(pids.iter().all(|p| p.request != "22490C"), "{model}");
        }
    }
}

/// The same request id with and without an address byte are two units.
#[test]
fn units_behind_the_same_id_are_told_apart() {
    let _lang = german();
    let tires = case("Subaru-BRZ", "2116");
    let mut car = ScriptCar::new();
    car.set_frames("750/2A|2116", &tires.frames());
    car.set_frames("750|2116", &["7580361160B".to_string() + "0000000000"]);
    let mut plain = tires.pids[0].clone();
    plain.address_bytes = None;
    let readings =
        CustomPidReader::new(&mut car.elm).read_all(&[tires.pids[0].clone(), plain.clone()]);
    assert!(approx(readings[0].value.value, 18.0));
    assert!(approx(readings[1].value.value, 11.0 - 40.0));
}

/// The demo car has some of these values, with one tire sensor that has not
/// reported.
#[test]
fn the_demo_car_answers_extended_addressing() {
    let _lang = german();
    let mut elm = DemoRig::new(1_000.0).elm;
    let read = |elm: &mut Elm327, brand: &str, model: &str, year: i32, request: &str| {
        let pids: Vec<_> = obdb_packs_for(brand, model, year)
            .iter()
            .flat_map(|p| obdb_pack_pids(&p.id))
            .filter(|p| p.request == request && p.address_bytes.is_some())
            .collect();
        assert!(!pids.is_empty(), "{brand} {model} {request}");
        CustomPidReader::new(elm).read_all(&pids)
    };
    let tires = read(&mut elm, "Toyota", "Camry", 2020, "2130");
    let pressures: Vec<_> = tires.iter().filter(|r| r.ok).collect();
    // Four tires and the spare one, in the pack of the Camry and that of
    // the Camry Hybrid.
    assert!(!tires.is_empty() && tires.len() % 5 == 0);
    assert_eq!(pressures.len(), tires.len() / 5 * 4, "{tires:?}");
    assert!(
        pressures
            .iter()
            .all(|r| (2.2..2.5).contains(&r.value.value))
    );
    assert_eq!(tires.iter().filter(|r| r.no_value).count(), tires.len() / 5);
    let odometer = read(&mut elm, "BMW", "X5", 2018, "22D10D");
    assert!(
        odometer.iter().all(|r| r.ok && r.value.value > 1000.0),
        "{odometer:?}"
    );
    // A unit the demo does not have stays silent, which is no "no value".
    let silent = read(&mut elm, "BMW", "X5", 2018, "22DDC0");
    assert!(silent.iter().all(|r| !r.ok && !r.no_value), "{silent:?}");
}

/// The imported values only read: services 01, 21 and 22.
#[test]
fn imported_requests_only_read() {
    let _lang = german();
    let mut bytes = BTreeSet::new();
    let mut extended = 0;
    let mut nullable = 0;
    for pack in obdb_packs() {
        for p in obdb_pack_pids(&pack.id) {
            assert!(
                ["01", "21", "22"].contains(&&p.request[..2]),
                "{} {}",
                pack.id,
                p.request
            );
            if let Some(a) = p.address_bytes {
                // A single frame has room for six bytes after the address.
                assert!(p.request.len() <= 12 && p.header.len() == 3);
                bytes.insert((p.header.clone(), a.tester == a.target, a.tester));
                extended += 1;
            }
            nullable += usize::from(p.no_value != NoValue::default());
        }
    }
    assert!(extended > 10_000 && nullable > 8_000);
    let known = [("6F1", false, 0xF1), ("750", true, 0x2A)];
    for (header, own, tester) in bytes {
        assert!(
            known.contains(&(header.as_str(), own, tester)),
            "{header} {tester:02X}"
        );
    }
    let supra = case("Toyota-GR-Supra", "22D107");
    assert_eq!(
        supra.pids[0].address_bytes,
        Some(AddressBytes {
            target: 0x60,
            tester: 0xF1
        })
    );
}

#[test]
fn an_imported_pack_reads_through_a_scripted_adapter() {
    let _lang = german();
    // A long multi-frame answer with byte-swapped and signed values.
    read_through_adapter("Hyundai-IONIQ-5", "22E001");
    // The battery management, with single bits and clamped values.
    read_through_adapter("Hyundai-IONIQ-5", "220101");
    // Service 21 of a Toyota, bits inside bytes.
    read_through_adapter("Toyota-Prius", "2106");
}

// OBDb has no signal set of its own for the BYD Atto 3. The BYD make set
// (merged from the Sealion 6) is used for it because its recorded answers
// confirm it (FALLBACK in tools/gen_obdb.py). The Seal U is OBDb's Sealion 6.
#[test]
fn byd_atto_3_and_seal_u_get_their_battery_values() {
    let _lang = german();
    let atto = obdb_packs_for("BYD", "Atto 3", 2023);
    assert_eq!(atto.len(), 1);
    assert_eq!(atto[0].repo, "BYD-Atto-3");
    assert_eq!(pack_category(&atto[0].id), PidCategory::HybridEv);
    let shorts: BTreeSet<String> = obdb_pack_pids(&atto[0].id)
        .into_iter()
        .map(|p| p.short_name)
        .collect();
    assert!(
        shorts.contains("SOC") && shorts.contains("Batt V"),
        "{shorts:?}"
    );
    assert!(
        obdb_packs_for("BYD", "Seal U", 2024)
            .iter()
            .any(|p| p.repo == "BYD-Sealion-6")
    );
    // Answers recorded on an Atto 3: state of charge, pack and cell voltage.
    read_through_adapter("BYD-Atto-3", "220005");
    read_through_adapter("BYD-Atto-3", "220008");
    read_through_adapter("BYD-Atto-3", "22002B");
}

// Volkswagen group diesels: soot mass, regeneration and oil level come from
// each model's own OBDb set, read here from answers recorded on those cars.
#[test]
fn the_speed_at_the_steering_of_the_atto_3_is_not_ten_times_too_high() {
    let pack = &obdb_packs_for("BYD", "Atto 3", 2023)[0];
    let pids = obdb_pack_pids(&pack.id);
    let speed = pids.iter().find(|p| p.request == "22FD07").unwrap();
    let equation = TorqueEquation::new(&speed.equation);
    // Recorded by OBDb on a car of 2023, next to the speed of the unit at 782
    // (22 FD00, which needs a session of its own and is not in the pack).
    for (answer, other) in [
        ([0x03, 0xB4], 65.265),
        ([0x02, 0x4C], 40.3269),
        ([0x00, 0x42], 4.809),
    ] {
        let kmh = equation.evaluate(&answer).unwrap();
        assert!((kmh - other).abs() < 0.5, "{kmh} and {other}");
    }
    // The battery has ten groups of cells, the car refuses 11 to 13.
    assert!(pids.iter().any(|p| p.request == "2201BB"));
    assert!(
        !pids
            .iter()
            .any(|p| ("2201BC"..="2201D3").contains(&p.request.as_str()))
    );
}

#[test]
fn the_battery_current_of_the_bz4x_goes_below_zero() {
    let pack = &obdb_packs_for("Toyota", "bZ4X", 2024)[0];
    let pids = obdb_pack_pids(&pack.id);
    let current = pids
        .iter()
        .find(|p| p.header == "747" && p.request == "221F9A" && p.unit == "A")
        .unwrap();
    let equation = TorqueEquation::new(&current.equation);
    // Recorded by OBDb on cars of 2023 and 2024.
    for (high, low, amps) in [
        (0x06, 0x3A, 159.4),
        (0x00, 0x07, 0.7),
        (0xFF, 0xFF, -0.1),
        (0xFF, 0x3B, -19.7),
    ] {
        let answer = [0x06, 0x00, 0x58, 0x14, high, low, 0, 0, 0, 0];
        assert!(approx(equation.evaluate(&answer).unwrap(), amps), "{amps}");
    }
}

#[test]
fn the_battery_current_of_toyota_hybrids_has_a_sign() {
    for (brand, model, repo) in [
        ("Lexus", "UX", "Lexus-UX"),
        ("Toyota", "C-HR", "Toyota-C-HR"),
        ("Toyota", "Camry", "Toyota-Camry-Hybrid"),
        ("Toyota", "Corolla", "Toyota-Corolla"),
        ("Toyota", "Corolla", "Toyota-Corolla-Hybrid"),
        ("Toyota", "Corolla", "Toyota-GR-Corolla"),
        ("Toyota", "Prius", "Toyota-Prius"),
        ("Toyota", "Prius", "Toyota-Prius-Prime"),
        ("Toyota", "Prius+", "Toyota-Prius-v"),
        ("Toyota", "RAV4", "Toyota-RAV4-Hybrid"),
        ("Toyota", "Tacoma", "Toyota-Tacoma"),
        ("Toyota", "Venza", "Toyota-Venza"),
    ] {
        // Not every range of years has it, the Prius only from 2017.
        let packs: std::collections::BTreeSet<&str> = (1996..=2027)
            .flat_map(|year| obdb_packs_for(brand, model, year))
            .filter(|p| p.repo == repo)
            .map(|p| p.id.as_str())
            .collect();
        let mut found = 0;
        for id in packs {
            for current in obdb_pack_pids(id)
                .iter()
                .filter(|p| p.header == "747" && p.request == "221F9A" && p.unit == "A")
            {
                found += 1;
                let equation = TorqueEquation::new(&current.equation);
                for (high, low, amps) in [(0x06, 0x3A, 159.4), (0xFF, 0x3B, -19.7)] {
                    let answer = [0x06, 0x00, 0x58, 0x14, high, low, 0, 0, 0, 0];
                    let read = equation.evaluate(&answer).unwrap();
                    assert!(approx(read, amps), "{id}: {read}");
                }
            }
        }
        assert!(found > 0, "{repo}");
    }
}

#[test]
fn vag_diesel_particulate_filter_and_oil_level_values() {
    let _lang = german();
    assert!(
        obdb_packs_for("Audi", "Q7", 2018)
            .iter()
            .any(|p| p.repo == "Audi-Q7")
    );
    assert!(
        obdb_packs_for("Volkswagen", "Transporter", 2013)
            .iter()
            .any(|p| p.repo == "Volkswagen-Transporter")
    );
    // Soot mass calculated (Q7) and measured (Transporter), service
    // regeneration status, oil level, fuel used since the last regeneration.
    read_through_adapter("Audi-Q7", "22114F");
    read_through_adapter("Volkswagen-Transporter", "22114E");
    read_through_adapter("Volkswagen-Transporter", "22115C");
    read_through_adapter("Volkswagen-Transporter", "2211BC");
    read_through_adapter("Volkswagen-Passat", "22115A");
}

// Engine values that OBDb reads in the extended diagnostic session come with
// that session, and only for the engine of the Volkswagen group cars and of
// four Fiats, and for three units of the Porsche Taycan.
#[test]
fn extended_session_values_are_of_the_units_meant_for_it_only() {
    let _lang = german();
    let mut seen = 0;
    let mut fiat = BTreeSet::new();
    let mut taycan = BTreeMap::new();
    for pack in obdb_packs() {
        for p in obdb_pack_pids(&pack.id) {
            if p.session == 0 {
                continue;
            }
            seen += 1;
            assert_eq!(p.session, 0x03, "{}", pack.id);
            if ["FIAT-500", "FIAT-500X", "FIAT-Panda", "FIAT-Fastback"].contains(&&*pack.repo) {
                assert_eq!(p.header, "18DA10F1", "{} {}", pack.id, p.name);
                assert!(p.request.starts_with("22"), "{} {}", pack.id, p.request);
                fiat.insert(p.request);
                continue;
            }
            assert!(p.request.starts_with("22"), "{} {}", pack.id, p.request);
            if pack.repo == "Porsche-Taycan" && p.header != "7E0" {
                let name = plain_name(&p.name).to_string();
                taycan.insert((p.header.clone(), p.request.clone(), name), p);
                continue;
            }
            assert_eq!(p.header, "7E0", "{} {}", pack.id, p.name);
            let make = pack.repo.split('-').next().unwrap();
            assert!(
                [
                    "Audi",
                    "Volkswagen",
                    "Seat",
                    "Skoda",
                    "Cupra",
                    "Porsche",
                    "Bentley"
                ]
                .contains(&make),
                "{}",
                pack.repo
            );
        }
    }
    assert!(seen > 1000, "{seen}");
    // Particulate filter, turbocharger, injection: 41 identifiers.
    assert_eq!(fiat.len(), 41);
    assert!(fiat.contains("223807") && fiat.contains("2218E4"));
    // The Taycan: battery management, charger, rear axle lock.
    let units: BTreeSet<&str> = taycan.keys().map(|(header, ..)| &**header).collect();
    assert_eq!(units, BTreeSet::from(["71E", "744", "7E5"]));
    assert_eq!(taycan.len(), 167);
    // One answer holds the value and the number of the cell: by name.
    let read = |request: &str, name: &str, bytes: &str| {
        let key = ("7E5".to_string(), request.to_string(), name.to_string());
        let pid = taycan
            .get(&key)
            .unwrap_or_else(|| panic!("no {request} {name}"));
        TorqueEquation::new(&pid.equation).evaluate(&hex(bytes))
    };
    // 8.63 A into the battery, with the third byte; 41 C; 4.204 V.
    assert!(approx(
        read("221802", "HV battery current", "024D4F").unwrap(),
        8.63
    ));
    assert!(approx(
        read("221E0E", "HV battery temperature, maximum", "8D01").unwrap(),
        41.0
    ));
    assert!(approx(
        read("221E33", "Cell voltage max, value", "A4385E").unwrap(),
        4.204
    ));
    // What the recordings show to be impossible is not there.
    for request in ["221529", "221557", "221558", "22155A", "221DA7"] {
        assert!(!taycan.keys().any(|(_, r, _)| r == request), "{request}");
    }
    // The measured soot mass of a 2009 Audi A5, with OBDb's recorded answer.
    let entry = cases()
        .into_iter()
        .find(|e| e["repo"] == "Audi-A5" && e["request"] == "22114E")
        .unwrap();
    assert_eq!(entry["session"], "03");
    let pack = obdb_packs()
        .iter()
        .find(|p| p.repo == "Audi-A5" && p.covers(2009))
        .unwrap();
    let soot: Vec<_> = obdb_pack_pids(&pack.id)
        .into_iter()
        .filter(|p| p.request == "22114E" && p.header == "7E0")
        .collect();
    assert_eq!(soot.len(), 1);
    assert_eq!(soot[0].session, 0x03);
    let eq = TorqueEquation::new(&soot[0].equation);
    assert!(approx(eq.evaluate(&hex("00C4")).unwrap(), 1.96));
}

#[test]
fn volvo_and_polestar_units_answer_on_the_id_obdb_names() {
    // Two units have commands without an answer id at OBDb. Swapping the last
    // two bytes, as for 18DAxxF1, gives an id nobody answers on.
    let mut seen = 0;
    for pack in obdb_packs() {
        for pid in obdb_pack_pids(&pack.id) {
            let expected = match pid.header.as_str() {
                "1DD01630" => "1EC60E80",
                "1DD01A01" => "1F402E80",
                _ => continue,
            };
            assert_eq!(pid.response, expected, "{} {}", pack.repo, pid.request);
            seen += 1;
        }
    }
    assert!(seen >= 4, "{seen}");
}

// The used car check judges the battery by these values, so they come from
// recorded answers only, and never from the 48 V battery or a cell number.
#[test]
fn the_battery_state_comes_from_recorded_answers_of_the_model_year() {
    let _lang = german();
    let of = |brand: &str, model: &str, year: i32| -> Vec<(BatteryValue, String, String)> {
        let packs = obdb_packs_for(brand, model, year);
        assert_eq!(packs.len(), 1, "{brand} {model} {year}");
        obdb_battery_values(packs[0])
            .into_iter()
            .map(|(kind, pid)| (kind, pid.request, pid.equation))
            .collect()
    };
    for (model, year) in [("EV3", 2025), ("EV6", 2022), ("EV9", 2024)] {
        let values = of("Kia", model, year);
        let request = |kind| {
            let found = values.iter().find(|(k, _, _)| *k == kind);
            found.map(|(_, request, _)| request.as_str())
        };
        assert_eq!(request(BatteryValue::Health), Some("220105"), "{model}");
        assert_eq!(
            request(BatteryValue::HighestCell),
            Some("220101"),
            "{model}"
        );
        assert_eq!(request(BatteryValue::LowestCell), Some("220101"), "{model}");
    }
    let gv60 = of("Genesis", "GV60", 2023);
    assert_eq!(gv60.len(), 4, "{gv60:?}");
    // The same pack from 2022 on, so the answers of 2023 count for 2024 too.
    assert_eq!(of("Genesis", "GV60", 2024), gv60);
    // OBDb knows the charge of a Citigo e iV, but no car has answered it.
    let citigo = obdb_packs_for("Škoda", "Citigo", 2020)[0];
    let pids = obdb_pack_pids(&citigo.id);
    assert!(pids.iter().any(|p| p.short_name == "SOC"));
    assert!(of("Škoda", "Citigo", 2020).is_empty());
    // The charge and the cells of the Taycan that need the extended session
    // are in the pack, the check takes only what it can read without one.
    let taycan = obdb_packs_for("Porsche", "Taycan", 2022)[0];
    let pids = obdb_pack_pids(&taycan.id);
    assert!(pids.iter().any(|p| p.request == "22028C" && p.session != 0));
    let values = of("Porsche", "Taycan", 2022);
    assert!(
        values
            .iter()
            .any(|(kind, request, _)| *kind == BatteryValue::Charge && request == "2208D2"),
        "{values:?}"
    );
    // Every pack: percent for the state, volts for the cells, both or none.
    for pack in obdb_packs() {
        let values = obdb_battery_values(pack);
        assert!(values.iter().all(|(_, p)| p.session == 0), "{}", pack.id);
        let unit = |kind| {
            values
                .iter()
                .find(|(k, _)| *k == kind)
                .map(|(_, p)| &p.unit)
        };
        for kind in [BatteryValue::Health, BatteryValue::Charge] {
            assert!(unit(kind).is_none_or(|u| u == "%"), "{}", pack.id);
        }
        assert_eq!(
            unit(BatteryValue::HighestCell),
            unit(BatteryValue::LowestCell),
            "{}",
            pack.id
        );
        assert!(
            unit(BatteryValue::HighestCell).is_none_or(|u| u == "V" || u == "mV"),
            "{}",
            pack.id
        );
        assert!(
            pack.recorded || values.is_empty(),
            "{} has no recorded answer",
            pack.id
        );
    }
}
