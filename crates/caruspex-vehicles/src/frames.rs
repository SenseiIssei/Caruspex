//! Frame numbers of cars built for Japan (NHP10-1234567). The part before the
//! dash names the series. `data/vin/frames.csv` explains the columns and names
//! the source; it stays text and is read line by line when a number is looked
//! up, nothing of it is kept in memory.

use crate::catalog::{self, VehicleGeneration};

const TABLE: &str = include_str!("../../../data/vin/frames.csv");

pub(crate) struct Series {
    /// One brand or several, separated by `|`; the same for the model.
    pub brand: &'static str,
    pub model: &'static str,
    /// Empty: every one built between `from` and `to`.
    pub generation: &'static str,
    from: i32,
    to: i32,
}

impl Series {
    /// "Toyota Aqua NHP10", "Toyota Caldina / Corona".
    pub fn name(&self) -> String {
        let model = self.model.replace('|', " / ");
        let brand = self.brand.replace('|', " / ");
        format!("{brand} {model} {}", self.generation)
            .trim_end()
            .to_string()
    }

    /// What the catalog has of it.
    pub fn generations(&self) -> impl Iterator<Item = &'static VehicleGeneration> + '_ {
        catalog::all().iter().filter(|g| {
            self.brand.split('|').any(|b| b == g.brand)
                && self.model.split('|').any(|m| m == g.model)
                && if self.generation.is_empty() {
                    g.year_from <= self.to && (g.year_to == 0 || g.year_to >= self.from)
                } else {
                    self.generation == g.generation
                }
        })
    }
}

fn rows() -> impl Iterator<Item = (Series, &'static str)> {
    TABLE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .filter_map(|line| {
            let mut f = line.split(';');
            let series = Series {
                brand: f.next()?,
                model: f.next()?,
                generation: f.next()?,
                from: f.next()?.parse().unwrap_or(0),
                to: f.next()?.parse().unwrap_or(0),
            };
            Some((series, f.next()?))
        })
}

/// The series a code stands for, the most frequent first. Sister models of
/// two makers share some (VM20: Nissan NV200 and Mitsubishi Delica D:3).
pub(crate) fn series(code: &str) -> Vec<Series> {
    rows()
        .filter(|(_, codes)| codes.split(' ').any(|c| c == code))
        .map(|(series, _)| series)
        .collect()
}

/// Splits a frame number into code and serial number, if the code is known.
/// Without the dash the longest known code counts that leaves 5 to 7 digits.
pub(crate) fn split(input: &str) -> Option<(String, String)> {
    let text: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '*')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let digits = |s: &str, from: usize, to: usize| {
        (from..=to).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
    };
    if let Some((front, serial)) = text.rsplit_once('-') {
        // The type plate may put the emission class first: DAA-NHP10-1234567.
        let code = front.rsplit('-').next()?;
        return (digits(serial, 3, 8) && !series(code).is_empty())
            .then(|| (code.to_string(), serial.to_string()));
    }
    if !text.is_ascii() || text.len() == 17 {
        return None;
    }
    rows()
        .flat_map(|(_, codes)| codes.split(' '))
        .filter(|code| {
            text.strip_prefix(code)
                .is_some_and(|serial| digits(serial, 5, 7))
        })
        .max_by_key(|code| code.len())
        .map(|code| (code.to_string(), text[code.len()..].to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sound() {
        let mut seen = std::collections::HashSet::new();
        let mut in_catalog = 0;
        for (s, codes) in rows() {
            let name = s.name();
            assert!(!s.brand.is_empty() && !s.model.is_empty(), "{name}");
            assert_eq!(s.generation.is_empty(), s.from > 0, "{name}");
            assert!(s.from <= s.to, "{name}");
            in_catalog += usize::from(s.generations().next().is_some());
            for code in codes.split(' ') {
                assert!(
                    (3..=8).contains(&code.len())
                        && code
                            .bytes()
                            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                        && code.bytes().any(|b| b.is_ascii_uppercase()),
                    "{name}: {code}"
                );
                assert!(seen.insert((s.brand, code)), "twice: {name} {code}");
            }
        }
        assert!(seen.len() > 2400 && in_catalog >= 100, "{in_catalog}");
    }

    #[test]
    fn a_number_is_split_with_and_without_the_dash() {
        let is = |input: &str, code: &str, serial: &str| {
            assert_eq!(
                split(input),
                Some((code.to_string(), serial.to_string())),
                "{input}"
            );
        };
        is("NHP10-1234567", "NHP10", "1234567");
        is(" nhp10 - 1234567 ", "NHP10", "1234567");
        is("DAA-NHP10-1234567", "NHP10", "1234567");
        is("NHP101234567", "NHP10", "1234567");
        // E12 and E11 are codes of their own, HE12 is another.
        is("E12-012345", "E12", "012345");
        is("HE12012345", "HE12", "012345");
        for no in [
            "",
            "-",
            "NHP10",
            "NHP10-",
            "NHP10-12A4567",
            "ZZZ99-1234567",
            "WVWZZZ1JZ3W000001",
            "Ä12-012345",
        ] {
            assert_eq!(split(no), None, "{no}");
        }
    }
}
