//! The table of defects against the catalog: every line belongs to a
//! generation, the numbers are shares, and only sums over many tests are in.
use std::collections::HashSet;

use caruspex_vehicles::catalog::{self, VehicleGeneration};
use caruspex_vehicles::defects::{data_year, defects_for};

fn generation(brand: &str, model: &str, name: &str) -> &'static VehicleGeneration {
    catalog::all()
        .iter()
        .find(|g| g.brand == brand && g.model == model && g.generation == name)
        .unwrap_or_else(|| panic!("{brand} {model} {name} is not in the catalog"))
}

/// The lines of the table with their brand, unpacked the way the generator
/// wrote them.
fn lines() -> Vec<(String, String)> {
    let file: &[u8] = include_bytes!("../../../data/defects/defects.z");
    let unpack = |bytes: &[u8]| {
        String::from_utf8(miniz_oxide::inflate::decompress_to_vec_zlib(bytes).unwrap()).unwrap()
    };
    let length = u32::from_le_bytes(file[5..9].try_into().unwrap()) as usize;
    let body = &file[9 + length..];
    let mut out = Vec::new();
    for line in unpack(&file[9..9 + length]).lines().skip(1) {
        let p: Vec<&str> = line.split('\t').collect();
        let (at, len): (usize, usize) = (p[1].parse().unwrap(), p[2].parse().unwrap());
        for row in unpack(&body[at..at + len]).lines() {
            out.push((p[0].to_string(), row.to_string()));
        }
    }
    out
}

#[test]
fn every_line_belongs_to_a_generation_of_the_catalog() {
    let known: HashSet<(&str, &str, &str)> = catalog::all()
        .iter()
        .map(|g| (g.brand, g.model, g.generation))
        .collect();
    let lines = lines();
    for (brand, line) in &lines {
        let p: Vec<&str> = line.split('\t').collect();
        assert!(
            known.contains(&(brand.as_str(), p[0], p[1])),
            "{brand} {} {} is not in the catalog, run tools/gen_defects.py",
            p[0],
            p[1]
        );
        assert_eq!(p[2].split(' ').count(), 14, "{brand} {line}");
    }
    assert!(lines.len() > 500, "{}", lines.len());
}

#[test]
fn the_numbers_are_shares_of_many_tests() {
    let mut generations = 0;
    for g in catalog::all() {
        let bands = defects_for(g);
        generations += usize::from(!bands.is_empty());
        for b in &bands {
            let what = format!("{} {} {}: {b:?}", g.brand, g.model, g.generation);
            assert!(b.tests >= 500, "{what}");
            assert!(b.failed <= 1000 && b.failed_average <= 1000, "{what}");
            assert!((50..700).contains(&b.failed_average), "{what}");
            assert!(b.end.is_none_or(|end| end > b.from), "{what}");
            assert!(b.end.is_some() || b.mileage, "{what}");
            // Who has a defect that counts did not pass at the first go.
            assert!(b.shares.iter().all(|s| s.per_mille <= b.failed), "{what}");
            let split = b.shares.partition_point(|s| s.more_often);
            for part in [&b.shares[..split], &b.shares[split..]] {
                assert!(
                    part.windows(2).all(|w| w[0].per_mille >= w[1].per_mille),
                    "{what}"
                );
            }
            assert!(b.shares[split..].iter().all(|s| !s.more_often), "{what}");
        }
        assert!(
            bands
                .windows(2)
                .all(|w| (w[0].mileage, w[0].from) < (w[1].mileage, w[1].from)),
            "{} {}",
            g.brand,
            g.model
        );
    }
    assert_eq!(generations, lines().len());
    assert_eq!(data_year(), "2024");
}

/// Older cars fail more often, and the lines of a common car are complete.
#[test]
fn a_common_car_has_all_the_bands_it_can_have() {
    let golf = defects_for(generation("Volkswagen", "Golf", "VII"));
    let ages: Vec<u32> = golf.iter().filter(|b| !b.mileage).map(|b| b.from).collect();
    // The cars of 2014 to 2018, when no other Golf was sold, tested in 2024. Of the later ones only
    // the e-Golf is surely a VII, and that one must not stand for the others.
    assert_eq!(ages, [5, 7, 9]);
    assert_eq!(golf.iter().filter(|b| b.mileage).count(), 6);
    let failed: Vec<u16> = golf
        .iter()
        .filter(|b| !b.mileage)
        .map(|b| b.failed)
        .collect();
    assert!(failed.windows(2).all(|w| w[0] < w[1]), "{failed:?}");
}
