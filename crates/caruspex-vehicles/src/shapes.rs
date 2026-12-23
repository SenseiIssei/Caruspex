//! The shape of a car's body for the 3D X-ray view, one row per generation
//! and body variant (`data/shapes/*.csv`, packed by `tools/gen_shapes.py`).
//!
//! What the values mean and how a body follows from them is the business of
//! the interface (`app/src/xray/shape.ts`). This module only finds the rows
//! of one car, so the interface never holds the shapes of all the others.

use crate::anatomy::{DrivenAxles, EngineLayout};
use crate::catalog::{self, BodyType, VehicleGeneration};
use crate::generated::shapes::{DATA, FIELDS};

/// How the byte of a field is read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Number { low: f64, step: f64 },
    Word(&'static [&'static str]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Word(&'static str),
}

/// The shape of one body of a generation: only the values its row sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub body: BodyType,
    mask: u64,
    values: &'static [u8],
}

/// Estimated outer dimensions in millimetres, for a generation without
/// sourced ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub length: u32,
    pub width: u32,
    pub height: u32,
    pub wheelbase: u32,
}

const MASK_BYTES: usize = 8;

impl Row {
    /// The values the row sets, by the name of their field.
    pub fn values(self) -> impl Iterator<Item = (&'static str, Value)> {
        FIELDS
            .iter()
            .enumerate()
            .filter(move |(i, _)| self.mask & (1 << i) != 0)
            .zip(self.values)
            .filter_map(|((_, &(name, kind)), &byte)| {
                let value = match kind {
                    // Steps are at most four decimals.
                    Kind::Number { low, step } => Value::Number(
                        ((low + step * f64::from(byte)) * 10_000.0).round() / 10_000.0,
                    ),
                    Kind::Word(words) => Value::Word(words.get(usize::from(byte))?),
                };
                Some((name, value))
            })
    }

    fn word(self, field: &str) -> Option<&'static str> {
        self.values().find_map(|(name, value)| match value {
            Value::Word(word) if name == field => Some(word),
            _ => None,
        })
    }

    fn millimetres(self, field: &str) -> Option<u32> {
        self.values().find_map(|(name, value)| match value {
            Value::Number(metres) if name == field => Some((metres * 1000.0).round() as u32),
            _ => None,
        })
    }

    /// The estimated size, if the row has one.
    pub fn estimate(self) -> Option<Estimate> {
        Some(Estimate {
            length: self.millimetres("length")?,
            width: self.millimetres("width")?,
            height: self.millimetres("height")?,
            wheelbase: self.millimetres("wheelbase")?,
        })
    }

    /// Engine layout and driven axles where the general rules are wrong.
    pub fn drive(self) -> Option<(EngineLayout, DrivenAxles)> {
        let (engine, axles) = self.word("drive")?.split_once('-')?;
        let engine = match engine {
            "across" => EngineLayout::FrontTransverse,
            "long" => EngineLayout::FrontLongitudinal,
            "mid" => EngineLayout::Mid,
            "rear" => EngineLayout::Rear,
            _ => return None,
        };
        Some((engine, axles_of(axles)?))
    }

    /// The driven axles of the electric version where the rules are wrong.
    pub fn motor(self) -> Option<DrivenAxles> {
        axles_of(self.word("motor")?)
    }
}

fn axles_of(word: &str) -> Option<DrivenAxles> {
    match word {
        "fwd" => Some(DrivenAxles::Front),
        "rwd" => Some(DrivenAxles::Rear),
        "awd" => Some(DrivenAxles::All),
        _ => None,
    }
}

/// Splits one row off the packed table.
fn take_row(data: &'static [u8]) -> Option<(Row, &'static [u8])> {
    let (&body, data) = data.split_first()?;
    let (mask, data) = data.split_first_chunk::<MASK_BYTES>()?;
    let mask = u64::from_le_bytes(*mask);
    let (values, data) = data.split_at_checked(mask.count_ones() as usize)?;
    let body = *BodyType::ALL.get(usize::from(body))?;
    Some((Row { body, mask, values }, data))
}

/// The entry of one generation, and the data after it.
fn take_entry(data: &'static [u8], mut each: impl FnMut(Row)) -> Option<&'static [u8]> {
    let (&count, mut rest) = data.split_first()?;
    for _ in 0..count {
        let (row, after) = take_row(rest)?;
        each(row);
        rest = after;
    }
    Some(rest)
}

/// The shapes of a generation: the catalog's own body first, then its
/// variants. Empty without a row. The table is walked once per car shown.
pub fn shapes_for(g: &VehicleGeneration) -> Vec<Row> {
    let Some(at) = catalog::all()
        .iter()
        .position(|c| (c.brand, c.model, c.generation) == (g.brand, g.model, g.generation))
    else {
        return Vec::new();
    };
    let mut data = DATA;
    for _ in 0..at {
        let Some(rest) = take_entry(data, |_| ()) else {
            return Vec::new();
        };
        data = rest;
    }
    let mut rows = Vec::new();
    match take_entry(data, |row| rows.push(row)) {
        Some(_) => rows,
        None => Vec::new(),
    }
}

/// The row of the catalog's own body.
pub(crate) fn own_shape(g: &VehicleGeneration) -> Option<Row> {
    shapes_for(g).into_iter().find(|r| r.body == g.body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generation(brand: &str, model: &str, code: &str) -> &'static VehicleGeneration {
        catalog::all()
            .iter()
            .find(|g| (g.brand, g.model, g.generation) == (brand, model, code))
            .unwrap_or_else(|| panic!("{brand} {model} {code} is in the catalog"))
    }

    #[test]
    fn the_table_covers_the_catalog_and_ends_cleanly() {
        let mut data = DATA;
        for g in catalog::all() {
            let mut rows = Vec::new();
            data = take_entry(data, |row| rows.push(row)).expect("an entry per generation");
            let name = format!("{} {} {}", g.brand, g.model, g.generation);
            if let Some(first) = rows.first() {
                assert_eq!(first.body, g.body, "{name}: its own body comes first");
            }
            for r in &rows {
                // No bit without a field, no word outside its list.
                assert_eq!(r.values().count(), r.values.len(), "{name}");
                assert!(
                    rows.iter().filter(|o| o.body == r.body).count() == 1,
                    "{name}"
                );
            }
        }
        assert!(data.is_empty());
    }

    #[test]
    fn a_row_comes_back_as_written() {
        let f36 = own_shape(generation("BMW", "4er Gran Coupé", "F36")).expect("a row");
        let get = |field: &str| f36.values().find(|(n, _)| *n == field).map(|(_, v)| v);
        assert_eq!(get("style"), Some(Value::Word("fastback")));
        assert_eq!(get("frontShare"), Some(Value::Number(0.43)));
        assert_eq!(get("grille.openings"), Some(Value::Number(2.0)));
        assert_eq!(get("sliding"), None);
        // The saloon first, then the estate.
        let bodies: Vec<_> = shapes_for(generation("BMW", "3er", "F30"))
            .iter()
            .map(|r| r.body)
            .collect();
        assert_eq!(bodies, [BodyType::Sedan, BodyType::Estate]);
    }
}
