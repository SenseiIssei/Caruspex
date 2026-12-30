//! The recall table against the catalog: every entry belongs to a generation
//! and its years, and well-known recalls come up for the right cars.
use std::collections::HashSet;

use caruspex_vehicles::catalog::{self, VehicleGeneration};
use caruspex_vehicles::recalls::{Recall, RecallCountry, data_day, market_of, recalls_for};

fn generation(brand: &str, model: &str, name: &str) -> &'static VehicleGeneration {
    catalog::all()
        .iter()
        .find(|g| g.brand == brand && g.model == model && g.generation == name)
        .unwrap_or_else(|| panic!("{brand} {model} {name} is not in the catalog"))
}

fn numbers(list: &[Recall]) -> HashSet<&str> {
    list.iter().map(|r| r.number.as_str()).collect()
}

/// The rows of the table, unpacked the way the generator wrote them.
fn blocks() -> Vec<(String, String)> {
    let file: &[u8] = include_bytes!("../../../data/recalls/recalls.z");
    let unpack = |bytes: &[u8]| {
        String::from_utf8(miniz_oxide::inflate::decompress_to_vec_zlib(bytes).unwrap()).unwrap()
    };
    let length = u32::from_le_bytes(file[5..9].try_into().unwrap()) as usize;
    let body = &file[9 + length..];
    unpack(&file[9..9 + length])
        .lines()
        .skip(1)
        .map(|line| {
            let p: Vec<&str> = line.split('\t').collect();
            let (at, len): (usize, usize) = (p[1].parse().unwrap(), p[2].parse().unwrap());
            (p[0].to_string(), unpack(&body[at..at + len]))
        })
        .collect()
}

#[test]
fn every_entry_belongs_to_a_generation_of_the_catalog() {
    let known: HashSet<(&str, &str, &str)> = catalog::all()
        .iter()
        .map(|g| (g.brand, g.model, g.generation))
        .collect();
    let mut generations = 0;
    for (brand, text) in blocks() {
        let recalls = text.lines().filter(|l| l.starts_with("R\t")).count();
        for line in text.lines().filter_map(|l| l.strip_prefix("G\t")) {
            let p: Vec<&str> = line.split('\t').collect();
            assert!(
                known.contains(&(brand.as_str(), p[0], p[1])),
                "{brand} {} {} is not in the catalog, run tools/gen_recalls.py",
                p[0],
                p[1]
            );
            generations += 1;
            for entry in p[2].split(' ') {
                let index: usize = entry.split(':').next().unwrap().parse().unwrap();
                assert!(index < recalls, "{brand} {line}");
            }
        }
    }
    assert!(generations > 900, "{generations}");
}

#[test]
fn every_recall_can_be_read_and_fits_the_years_of_its_generation() {
    let mut seen = HashSet::new();
    for g in catalog::all() {
        let last = if g.year_to > 0 { g.year_to } else { 2028 };
        let list = recalls_for(g, 0);
        for r in &list {
            let what = format!("{} {} {}: {r:?}", g.brand, g.model, g.generation);
            assert!(!r.text.is_empty(), "{what}");
            assert!(!r.parts_text().is_empty(), "{what}");
            assert!(r.date.is_empty() || r.date.len() == 10, "{what}");
            // Registered up to two years after the last car was built, model
            // years up to two before the first year of the catalog.
            assert!(r.year_from >= g.year_from - 2, "{what}");
            assert!(r.year_to <= last + 2, "{what}");
            assert!(r.year_from <= r.year_to, "{what}");
            // Nothing in it can be a number plate, only the number of the recall.
            match r.country {
                RecallCountry::Netherlands => assert!(r.number.starts_with("MGP"), "{what}"),
                RecallCountry::UnitedStates => assert_eq!(r.number.len(), 9, "{what}"),
            }
            seen.insert(r.number.clone());
        }
        assert_eq!(numbers(&list).len(), list.len(), "a recall twice");
    }
    assert!(seen.len() > 8000, "{}", seen.len());
    assert_eq!(data_day().len(), 10);
}

/// Recalls the press wrote about, checked by hand on the pages of the two
/// authorities: they come up for the cars concerned and not for the next
/// generation.
#[test]
fn well_known_recalls_come_up_for_the_right_cars() {
    let cases = [
        // Child lock pin, built 2015 and 2016.
        ("MGP160235", ("Volkswagen", "Golf", "VII"), 2016, "o"),
        ("MGP160235", ("Volkswagen", "Polo", "V"), 2015, "o"),
        // Steering knuckles without the right heat treatment.
        ("MGP150154", ("Volkswagen", "Golf", "VII"), 2015, "w"),
        // Bolts of the steering column.
        ("MGP120393", ("Peugeot", "308", "I"), 2012, "s"),
        // Plug of the side airbag under the seat.
        ("MGP080098", ("Suzuki", "Swift", "RS"), 2007, "a"),
        // Clock spring of the driver airbag, US cars.
        ("15V483000", ("Volkswagen", "Golf", "VI"), 2012, "a"),
    ];
    for (number, (brand, model, name), year, part) in cases {
        let g = generation(brand, model, name);
        let list = recalls_for(g, year);
        let recall = list
            .iter()
            .find(|r| r.number == number)
            .unwrap_or_else(|| panic!("{number} is missing for {brand} {model} {name} {year}"));
        assert!(recall.parts.contains(part), "{recall:?}");
        assert!(recall.url().ends_with(number));
    }
    let next = recalls_for(generation("Volkswagen", "Golf", "VIII"), 0);
    let next = numbers(&next);
    assert!(!next.contains("MGP160235") && !next.contains("MGP150154"));
}

#[test]
fn the_year_narrows_and_the_own_market_comes_first() {
    let golf = generation("Volkswagen", "Golf", "VII");
    let all = recalls_for(golf, 0);
    let late = recalls_for(golf, 2019);
    assert!(numbers(&all).contains("MGP150154"));
    assert!(!numbers(&late).contains("MGP150154"));
    assert!(late.len() < all.len());

    assert_eq!(market_of(golf), RecallCountry::Netherlands);
    let first_abroad = all
        .iter()
        .position(|r| r.country == RecallCountry::UnitedStates)
        .expect("the Golf VII was sold in the USA too");
    assert!(first_abroad > 0);
    let (own, abroad) = all.split_at(first_abroad);
    assert!(own.iter().all(|r| r.country == RecallCountry::Netherlands));
    assert!(
        abroad
            .iter()
            .all(|r| r.country == RecallCountry::UnitedStates)
    );
    for part in [own, abroad] {
        assert!(
            part.windows(2)
                .all(|w| (w[0].is_urgent(), &w[0].date) >= (w[1].is_urgent(), &w[1].date)),
            "urgent ones first, then the newest"
        );
    }
}

/// The page shows the first five: a warning not to drive must be among them,
/// however old it is.
#[test]
fn urgent_recalls_come_before_newer_ones() {
    let list = recalls_for(generation("Ford", "Bronco", "VI"), 0);
    let urgent = list.iter().filter(|r| r.is_urgent()).count();
    assert!(urgent > 0 && urgent < list.len());
    assert!(list[..urgent].iter().all(Recall::is_urgent));
    assert!(list[urgent - 1].date < list[urgent].date);
}

/// Trade names that start like another car go to the car they mean.
#[test]
fn names_that_start_like_another_car_find_the_right_one() {
    // An American "Beetle" of 2002 is the New Beetle, not the old one still built in Mexico.
    assert!(recalls_for(generation("Volkswagen", "Käfer", "Typ 1"), 0).is_empty());
    let list = recalls_for(generation("Volkswagen", "New Beetle", "I"), 2002);
    assert!(numbers(&list).contains("07V063000"));
    // "COROLLA MATRIX" is the Matrix, "MEGANE E-TECH PLUG-IN HYBRID" not the electric one.
    let list = recalls_for(generation("Toyota", "Matrix", "E130"), 0);
    assert!(numbers(&list).contains("15V285000"));
    let list = recalls_for(generation("Renault", "Mégane E-Tech", "I"), 0);
    assert!(!numbers(&list).contains("MGP230190"));
    let list = recalls_for(generation("Renault", "Mégane", "IV"), 0);
    assert!(numbers(&list).contains("MGP230190"));
}

/// The US file is UTF-8 with some Windows characters in old texts.
#[test]
fn texts_have_no_broken_characters() {
    for (brand, text) in blocks() {
        for line in text.lines() {
            assert!(
                !line.contains(['\u{fffd}', 'â', 'Â'])
                    && !line.chars().any(|c| c.is_control() && c != '\t'),
                "{brand}: {line}"
            );
        }
    }
}

/// The Dutch register dates an old recall anew when it is changed. A recall of
/// 2021 must not stand among those of 2025.
#[test]
fn a_changed_recall_keeps_its_first_day() {
    let all: Vec<Recall> = catalog::all()
        .iter()
        .filter(|g| g.brand == "BMW" || g.brand == "Alpina")
        .flat_map(|g| recalls_for(g, 0))
        .collect();
    let day = |number: &str| {
        all.iter()
            .find(|r| r.number == number)
            .map(|r| &r.date[..4])
    };
    assert_eq!(day("MGP220258"), Some("2022"));
}

/// Both authorities list motorcycles under the make of the car.
#[test]
fn motorcycles_are_not_taken_for_cars() {
    // The Gold Wing GL1800 is no WR-V, the CB500 no Accord.
    let list = recalls_for(generation("Honda", "WR-V", "I"), 0);
    let wrv = numbers(&list);
    assert!(!wrv.contains("MGP180048") && !wrv.contains("MGP150323"));
    for g in catalog::all()
        .iter()
        .filter(|g| g.brand == "Honda" && g.model == "Accord")
    {
        assert!(!numbers(&recalls_for(g, 0)).contains("MGP140046"));
    }
}

/// Ram went on selling the fourth generation as the 1500 Classic beside the
/// fifth. The recalls of these years name both "1500", so both get them.
#[test]
fn a_model_sold_beside_its_successor_keeps_its_recalls() {
    let classic = generation("Ram", "1500", "IV");
    let new = generation("Ram", "1500", "V");
    assert_eq!(classic.year_to, 2024);
    // The brake pedal of the Classic of 2021.
    assert!(numbers(&recalls_for(classic, 2021)).contains("21V037000"));
    // Cruise control, 2014 to 2019: the new one of 2019 may be meant as well.
    for g in [classic, new] {
        assert!(numbers(&recalls_for(g, 2019)).contains("18V332000"));
    }
}

/// The registers call a Gran Coupe 420i like the coupe, so the recalls of
/// both are filed under the 4er. Those from before its time stay out.
#[test]
fn a_gran_coupe_has_the_recalls_of_the_coupe_with_the_same_name() {
    for (gran_coupe, coupe, year) in [("G26", "G22", 2023), ("F36", "F32", 2016)] {
        let gran_coupe = generation("BMW", "4er Gran Coupé", gran_coupe);
        let coupe = generation("BMW", "4er", coupe);
        let of_the_coupe = recalls_for(coupe, year);
        assert!(of_the_coupe.len() > 3);
        assert_eq!(recalls_for(gran_coupe, year), of_the_coupe);
    }
    let coupe = recalls_for(generation("BMW", "4er", "G22"), 0);
    let gran_coupe = recalls_for(generation("BMW", "4er Gran Coupé", "G26"), 0);
    assert!(numbers(&coupe).contains("MGP250362"));
    assert!(!numbers(&gran_coupe).contains("MGP250362"));
}
