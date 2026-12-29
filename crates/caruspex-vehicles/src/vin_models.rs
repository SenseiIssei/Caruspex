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
    /// Holds only for a VIN with (true) or without (false) a model year.
    with_year: Option<bool>,
}

fn lines() -> impl Iterator<Item = &'static str> {
    TABLE.lines().filter(|line| !line.starts_with('#')).skip(1)
}

/// Whether a line can be about this maker code, without taking it apart: most
/// lines are about others.
fn may_be_about(line: &str, wmi: &str) -> bool {
    line.split_once(';')
        .is_some_and(|(codes, _)| codes.is_empty() || codes.contains(wmi))
}

fn parse(line: &'static str) -> Option<Row> {
    let mut f = line.split(';');
    let mut row = Row {
        wmi: f.next()?,
        at: f.next()?.parse::<usize>().ok()?.checked_sub(1)?,
        codes: f.next()?,
        brand: f.next()?,
        model: f.next()?,
        generation: f.next()?,
        from: f.next()?.parse().unwrap_or(0),
        to: f.next()?.parse().unwrap_or(0),
        single: false,
        needs_check_digit: false,
        with_year: None,
    };
    for flag in f.next()?.bytes() {
        match flag {
            b'1' => row.single = true,
            b'u' => row.needs_check_digit = true,
            b'y' => row.with_year = Some(true),
            b'n' => row.with_year = Some(false),
            _ => return None,
        }
    }
    Some(row)
}

/// How many positions `code` fixes if `text` starts with it. `[AB]` in the
/// code is one of these characters, `#` any digit, `@` any letter, `?` any
/// character (and fixes nothing).
pub(crate) fn starts_with(text: &str, code: &str) -> Option<usize> {
    let mut text = text.bytes();
    let mut code = code.bytes();
    let mut fixed = 0;
    while let Some(c) = code.next() {
        let have = text.next()?;
        let fits = match c {
            // Read to the end of the class in any case.
            b'[' => {
                code.by_ref()
                    .take_while(|&c| c != b']')
                    .filter(|&c| c == have)
                    .count()
                    > 0
            }
            b'#' => have.is_ascii_digit(),
            b'@' => have.is_ascii_alphabetic(),
            b'?' => continue,
            _ => c == have,
        };
        if !fits {
            return None;
        }
        fixed += 1;
    }
    Some(fixed)
}

/// The generation of a model in a model year; cars built for North America
/// first where the VIN says so.
fn by_year(vin: &VinInfo, row: &Row, year: i32) -> Option<&'static VehicleGeneration> {
    catalog::all()
        .iter()
        .filter(|g| g.brand == row.brand && g.model == row.model && catalog::covers(g, year))
        .max_by_key(|g| (g.us_market == vin.north_america, g.year_from))
}

/// The generations a row without one may stand for if the VIN holds no model
/// year: all of the model that fall into the years of the row.
fn any_year(vin: &VinInfo, row: &Row) -> Vec<&'static VehicleGeneration> {
    let mut all: Vec<_> = catalog::all()
        .iter()
        .filter(|g| {
            g.brand == row.brand
                && g.model == row.model
                && (g.year_to == 0 || g.year_to >= row.from)
                && (row.to == 0 || g.year_from <= row.to)
        })
        .collect();
    if all.iter().any(|g| g.us_market == vin.north_america) {
        all.retain(|g| g.us_market == vin.north_america);
    }
    all
}

/// The years between a model year and the time a generation was built.
fn years_off(g: &VehicleGeneration, year: i32) -> i32 {
    if catalog::covers(g, year) {
        0
    } else if year < g.year_from {
        g.year_from - year
    } else {
        year - g.year_to
    }
}

/// A model year may lie this far outside the time in the catalog, beyond that
/// it is another car, or no model year.
pub(crate) const TOLERANCE: i32 = 4;

/// What the positions of a VIN stand for.
#[derive(Default)]
pub(crate) struct Found {
    /// One entry per model, or one per generation without a model year. Empty
    /// if the table does not know the VIN.
    pub models: Vec<&'static VehicleGeneration>,
    /// Counted in one source only.
    pub single: bool,
    /// The one of the possible model years in which the models were built;
    /// 0 if there is none, or more than one.
    pub year: i32,
    /// How far the nearest possible model year lies outside the time in which
    /// the models were built.
    pub years_off: i32,
}

impl Found {
    /// There is a model, and it was built in one of the possible years.
    pub(crate) fn fits(&self) -> bool {
        !self.models.is_empty() && self.years_off <= TOLERANCE
    }
}

/// The rows that fit best for one of the possible model years.
struct Hit {
    year: i32,
    at: usize,
    fixed: usize,
    single: bool,
    models: Vec<&'static VehicleGeneration>,
}

pub(crate) fn find(vin: &VinInfo) -> Found {
    if vin.vin.len() != 17 || !vin.vin.is_ascii() {
        return Found::default();
    }
    let years = match vin.model_years.as_slice() {
        [] => &[0],
        years => years,
    };
    let mut hits: Vec<Hit> = years
        .iter()
        .map(|&year| Hit {
            year,
            at: usize::MAX,
            fixed: 0,
            single: false,
            models: Vec::new(),
        })
        .collect();
    let rows = lines()
        .filter(|line| may_be_about(line, &vin.wmi))
        .filter_map(parse);
    for row in rows {
        let maker_fits = if row.wmi.is_empty() {
            vin.brand_candidates.iter().any(|b| b == row.brand)
                && (!matches!(row.brand, "Honda" | "Acura") || HONDA_CARS.contains(&vin.wmi))
                && !(row.brand == "BMW" && BMW_MOTORCYCLES.contains(&vin.wmi.as_str()))
        } else {
            row.wmi.split(' ').any(|w| w == vin.wmi)
        };
        if !maker_fits
            || (row.needs_check_digit && !vin.check_digit_ok)
            || row.with_year == Some(vin.model_years.is_empty())
        {
            continue;
        }
        let rest = &vin.vin[row.at..];
        let Some(fixed) = row
            .codes
            .split(' ')
            .filter_map(|code| starts_with(rest, code))
            .max()
        else {
            continue;
        };
        for hit in &mut hits {
            // The earlier position wins, then the more characters.
            let worse = row.at > hit.at || (row.at == hit.at && fixed < hit.fixed);
            // Without a model year all of them are offered.
            let limits =
                hit.year == 0 || (hit.year >= row.from && (row.to == 0 || hit.year <= row.to));
            if worse || !limits {
                continue;
            }
            let generations: Vec<_> = if !row.generation.is_empty() {
                let named = catalog::all().iter().find(|g| {
                    g.brand == row.brand && g.model == row.model && g.generation == row.generation
                });
                named.into_iter().collect()
            } else if hit.year == 0 {
                any_year(vin, &row)
            } else {
                by_year(vin, &row, hit.year).into_iter().collect()
            };
            if generations.is_empty() {
                continue;
            }
            if (row.at, fixed) != (hit.at, hit.fixed) {
                (hit.at, hit.fixed, hit.single) = (row.at, fixed, false);
                hit.models.clear();
            }
            hit.single |= row.single;
            for generation in generations {
                if !hit.models.iter().any(|g| std::ptr::eq(*g, generation)) {
                    hit.models.push(generation);
                }
            }
        }
    }
    // The two possible years are 30 years apart, a model is hardly ever built
    // that long. The first one counts if it was.
    let off = |hit: &Hit| {
        let off = hit.models.iter().map(|g| years_off(g, hit.year));
        off.min().unwrap_or(i32::MAX)
    };
    let near = hits.iter().filter(|h| off(h) <= TOLERANCE).count();
    let Some(mut hit) = hits
        .into_iter()
        .filter(|h| !h.models.is_empty())
        .min_by_key(|h| off(h))
    else {
        return Found::default();
    };
    let nearest = if hit.year > 0 { off(&hit) } else { 0 };
    // Of several models those built in that year. The time in the catalog may
    // be a little off, so another model that ended just before stays as well.
    let built: Vec<_> = hit
        .models
        .iter()
        .filter(|g| catalog::covers(g, hit.year))
        .map(|g| g.model)
        .collect();
    if !built.is_empty() {
        hit.models.retain(|g| {
            catalog::covers(g, hit.year)
                || (years_off(g, hit.year) <= 2 && !built.contains(&g.model))
        });
    }
    // The maker the code belongs to first of all comes first.
    hit.models.sort_by_key(|g| {
        let at = vin.brand_candidates.iter().position(|b| b == g.brand);
        at.unwrap_or(usize::MAX)
    });
    Found {
        models: hit.models,
        single: hit.single,
        year: if near == 1 { hit.year } else { 0 },
        years_off: nearest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_leads_to_the_catalog() {
        assert_eq!(lines().filter_map(parse).count(), lines().count());
        let mut last = String::new();
        for r in lines().filter_map(parse) {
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
                assert!(!code.is_empty(), "{name}: empty code");
                assert!(
                    code.bytes().all(|c| c.is_ascii_uppercase()
                        || c.is_ascii_digit()
                        || b"[]#@?".contains(&c)),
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
    fn placeholders_stand_for_one_character() {
        assert_eq!(starts_with("E1KXYZ", "[0EH][126]K"), Some(3));
        assert_eq!(starts_with("E5KXYZ", "[0EH][126]K"), None);
        assert_eq!(starts_with("AB", "ABC"), None);
        assert_eq!(starts_with("D?1T", "@??[ST]"), Some(2));
        assert_eq!(starts_with("169", "###"), Some(3));
        assert_eq!(starts_with("1A9", "###"), None);
    }
}
