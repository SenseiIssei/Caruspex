//! Model and generation from the positions of the VIN after the maker code:
//! one table (`data/vin/models.csv`, its head explains the columns and names
//! the sources) and one rule for all makers. The table stays text and is read
//! line by line when a VIN is decoded; nothing of it is kept in memory.

use crate::catalog::{self, VehicleGeneration};
use crate::vin::VinInfo;

const TABLE: &str = include_str!("../../../data/vin/models.csv");

/// The car plants of Honda and Acura. Its motorcycles read alike at positions
/// 4 to 6: NC1 is the NSX and the start of an NC750.
const HONDA_CARS: &str = "JHM JHL JH4 SHH SHS 1HG 19X 19U 19V 2HG 2HK 2HJ 2HN 3HG 3CZ 3HD \
                          3GP 5FN 5FP 5FR 5J6 5J8 5KB 7FA 4W5 MRH NLA LUC LVH LHG";

/// BMW motorcycles and scooters use the same positions for other models.
const BMW_MOTORCYCLES: [&str; 3] = ["WB1", "WB3", "WB4"];

struct Row {
    /// Maker codes, space separated. Empty: any one of the brand.
    wmi: &'static str,
    /// Where the codes start, counted from 0.
    at: usize,
    codes: &'static str,
    brand: &'static str,
    model: &'static str,
    /// Empty: the one built in the model year.
    generation: &'static str,
    /// Model years the row holds for, 0 = no limit.
    from: i32,
    to: i32,
    /// Counted in one source only.
    single: bool,
    /// Holds only when the check digit fits.
    needs_check_digit: bool,
}

fn rows() -> impl Iterator<Item = Row> {
    TABLE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .filter_map(|line| {
            let mut f = line.split(';');
            Some(Row {
                wmi: f.next()?,
                at: f.next()?.parse::<usize>().ok()?.checked_sub(1)?,
                codes: f.next()?,
                brand: f.next()?,
                model: f.next()?,
                generation: f.next()?,
                from: f.next()?.parse().unwrap_or(0),
                to: f.next()?.parse().unwrap_or(0),
                single: line.ends_with('1'),
                needs_check_digit: line.ends_with('u'),
            })
        })
}

/// The number of characters `code` stands for if `text` starts with it.
/// `[AB]` in the code is one of these characters.
fn starts_with(text: &str, code: &str) -> Option<usize> {
    let mut text = text.bytes();
    let mut code = code.bytes();
    let mut length = 0;
    while let Some(c) = code.next() {
        let have = text.next()?;
        let fits = if c == b'[' {
            // Read to the end of the class in any case.
            code.by_ref()
                .take_while(|&c| c != b']')
                .fold(false, |fits, c| fits || c == have)
        } else {
            c == have
        };
        if !fits {
            return None;
        }
        length += 1;
    }
    Some(length)
}

/// The generation of a model in the first model year that fits; cars built
/// for North America first where the VIN says so.
fn by_year(vin: &VinInfo, brand: &str, model: &str) -> Option<&'static VehicleGeneration> {
    vin.model_years.iter().find_map(|&year| {
        catalog::all()
            .iter()
            .filter(|g| g.brand == brand && g.model == model && catalog::covers(g, year))
            .max_by_key(|g| (g.us_market == vin.north_america, g.year_from))
    })
}

/// What the positions of a VIN stand for.
#[derive(Default)]
pub(crate) struct Found {
    /// One entry per model, empty if the table does not know the VIN.
    pub models: Vec<&'static VehicleGeneration>,
    /// Counted in one source only.
    pub single: bool,
}

pub(crate) fn find(vin: &VinInfo) -> Found {
    let mut found = Found::default();
    if vin.vin.len() != 17 || !vin.vin.is_ascii() {
        return found;
    }
    // The earlier position wins, then the longer code.
    let mut best = (usize::MAX, 0);
    for row in rows() {
        let maker_fits = if row.wmi.is_empty() {
            vin.brand_candidates.iter().any(|b| b == row.brand)
                && (!matches!(row.brand, "Honda" | "Acura") || HONDA_CARS.contains(&vin.wmi))
                && !(row.brand == "BMW" && BMW_MOTORCYCLES.contains(&vin.wmi.as_str()))
        } else {
            row.wmi.split(' ').any(|w| w == vin.wmi)
        };
        if !maker_fits
            || row.at > best.0
            || (row.needs_check_digit && !vin.check_digit_ok)
            || (row.from > 0 && vin.model_year < row.from)
            || (row.to > 0 && vin.model_year > row.to)
        {
            continue;
        }
        let rest = &vin.vin[row.at..];
        let Some(length) = row
            .codes
            .split(' ')
            .filter_map(|code| starts_with(rest, code))
            .max()
        else {
            continue;
        };
        if row.at == best.0 && length < best.1 {
            continue;
        }
        let generation = if row.generation.is_empty() {
            by_year(vin, row.brand, row.model)
        } else {
            catalog::all().iter().find(|g| {
                g.brand == row.brand && g.model == row.model && g.generation == row.generation
            })
        };
        let Some(generation) = generation else {
            continue;
        };
        if (row.at, length) != best {
            best = (row.at, length);
            found = Found::default();
        }
        found.single |= row.single;
        if !found.models.iter().any(|g| std::ptr::eq(*g, generation)) {
            found.models.push(generation);
        }
    }
    // A code used twice: the newest year in which one of the models was built.
    if found.models.len() > 1 {
        let built = |year: &i32| found.models.iter().any(|g| catalog::covers(g, *year));
        if let Some(year) = vin.model_years.iter().copied().find(built) {
            found.models.retain(|g| catalog::covers(g, year));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_leads_to_the_catalog() {
        let lines = TABLE.lines().filter(|l| !l.starts_with('#')).count() - 1;
        assert_eq!(rows().count(), lines);
        let mut last = String::new();
        for r in rows() {
            let name = format!("{} {} {} {}", r.wmi, r.brand, r.model, r.generation);
            assert!(
                catalog::all().iter().any(|g| g.brand == r.brand
                    && g.model == r.model
                    && (r.generation.is_empty() || g.generation == r.generation)),
                "{name}"
            );
            assert!((3..=6).contains(&r.at), "{name}");
            assert!(r.to == 0 || r.from <= r.to, "{name}");
            for code in r.codes.split(' ') {
                assert_eq!(code.matches('[').count(), code.matches(']').count());
                let plain = code.trim_matches(['[', ']']);
                assert!(!plain.is_empty(), "{name}: empty code");
                assert!(
                    code.bytes()
                        .all(|c| matches!(c, b'A'..=b'Z' | b'0'..=b'9' | b'[' | b']')),
                    "{name}: {code}"
                );
            }
            for w in r.wmi.split(' ').filter(|w| !w.is_empty()) {
                assert_eq!(w.len(), 3, "{name}");
                assert!(
                    crate::vin::find_wmi(w).is_some(),
                    "{name}: {w} is no known maker"
                );
            }
            let row = format!("{name} {} {} {}", r.at, r.codes, r.from);
            assert_ne!(row, last);
            last = row;
        }
    }

    #[test]
    fn a_class_stands_for_one_character() {
        assert_eq!(starts_with("E1KXYZ", "[0EH][126]K"), Some(3));
        assert_eq!(starts_with("E5KXYZ", "[0EH][126]K"), None);
        assert_eq!(starts_with("AB", "ABC"), None);
    }
}
