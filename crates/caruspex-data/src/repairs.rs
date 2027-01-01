//! What a fault turned out to be. After a repair the app asks which part it
//! was, from a fixed list, so answers of many cars can be counted. The
//! answers people shared are in `data/repairs.csv`; the question names the
//! parts first that the known causes of the code speak of.

use caruspex_i18n::{Language, Text, with_language};

use crate::dtc::{lookup_dtc, normalize_brand};

/// A part or cause to choose from.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    /// Stays the same for good: it is what gets shared and counted.
    pub id: &'static str,
    pub name: Text,
    /// Words in the English causes of a code that speak of it, in lower case.
    words: &'static [&'static str],
}

const fn part(id: &'static str, name: Text, words: &'static [&'static str]) -> Part {
    Part { id, name, words }
}

/// Nothing was done but clearing the code.
pub const NOTHING: &str = "nothing";

/// In the order of the list the user picks from.
#[rustfmt::skip]
pub static PARTS: &[Part] = &[
    part("wiring", Text::new("Kabel oder Stecker", "Wiring or connector"), &["wiring", "connector", "wire", "cable", "harness", "ground connection"]),
    part("hose", Text::new("Schlauch oder Undichtigkeit", "Hose or leak"), &["hose", "leak"]),
    part("sensor", Text::new("Sensor", "Sensor"), &["sensor", "sender", "switch"]),
    part("valve", Text::new("Ventil oder Stellmotor", "Valve or actuator"), &["solenoid", "actuator", "purge valve", "control valve", "metering valve", "dosing valve"]),
    part("fuse", Text::new("Sicherung oder Relais", "Fuse or relay"), &["fuse", "relay"]),
    part("battery", Text::new("Batterie", "Battery"), &["weak battery", "12 volt battery", "battery terminals", "discharged battery"]),
    part("alternator", Text::new("Lichtmaschine", "Alternator"), &["alternator"]),
    part("spark_plug", Text::new("Zündkerze", "Spark plug"), &["spark plug"]),
    part("ignition_coil", Text::new("Zündspule", "Ignition coil"), &["ignition coil", "weak ignition", "coil connector"]),
    part("glow_plug", Text::new("Glühkerze oder ihr Steuergerät", "Glow plug or its control module"), &["glow plug"]),
    part("injector", Text::new("Einspritzventil", "Injector"), &["injector"]),
    part("fuel_supply", Text::new("Kraftstoffpumpe oder Kraftstofffilter", "Fuel pump or fuel filter"), &["fuel pump", "fuel filter", "high-pressure pump", "in-tank pump", "fuel pressure too"]),
    part("fuel_cap", Text::new("Tankdeckel", "Fuel cap"), &["fuel cap"]),
    part("air_mass", Text::new("Luftmassenmesser", "Mass air flow sensor"), &["mass air flow", "maf"]),
    part("throttle", Text::new("Drosselklappe", "Throttle body"), &["throttle body"]),
    part("turbo", Text::new("Turbolader", "Turbocharger"), &["turbo", "wastegate"]),
    part("egr", Text::new("Abgasrückführung (AGR)", "Exhaust gas recirculation (EGR)"), &["egr"]),
    part("oxygen_sensor", Text::new("Lambdasonde", "Oxygen sensor"), &["oxygen sensor"]),
    part("catalyst", Text::new("Katalysator", "Catalytic converter"), &["catalytic converter", "scr catalyst", "damaged the converter"]),
    part("particulate_filter", Text::new("Partikelfilter", "Particulate filter"), &["particulate filter", "filter at the end of its life", "regeneration"]),
    part("adblue", Text::new("AdBlue-Anlage", "AdBlue system"), &["adblue", "nox"]),
    part("timing", Text::new("Steuerkette, Zahnriemen oder Nockenwelle", "Timing chain, belt or camshaft"), &["timing chain", "timing belt", "camshaft adjuster", "valve timing"]),
    part("cooling", Text::new("Thermostat oder Kühlung", "Thermostat or cooling"), &["thermostat", "coolant", "radiator", "fan"]),
    part("fluid", Text::new("Öl oder andere Flüssigkeit", "Oil or another fluid"), &["engine oil", "transmission fluid", "refrigerant", "fluid level"]),
    part("engine", Text::new("Motor innen, etwa Dichtung oder Kompression", "Inside the engine, such as a gasket or compression"), &["compression", "head gasket", "valve train", "bearings"]),
    part("gearbox", Text::new("Getriebe", "Transmission"), &["valve body", "inside the gearbox", "transmission control"]),
    part("high_voltage", Text::new("Hochvoltbatterie oder Antrieb", "High-voltage battery or drive"), &["high-voltage", "inverter"]),
    part("control_unit", Text::new("Steuergerät", "Control unit"), &["control unit"]),
    part("software", Text::new("Software oder Anlernen", "Software or adaptation"), &["software", "adapted", "coding", "programmed"]),
    part("other", Text::new("Etwas anderes", "Something else"), &[]),
    part(NOTHING, Text::new("Nichts repariert, nur gelöscht", "Nothing repaired, only cleared"), &[]),
];

/// The parts the known causes of the code speak of, in their order.
pub fn likely_parts(code: &str, brand: &str) -> Vec<&'static Part> {
    let info = with_language(Language::English, || lookup_dtc(code, brand));
    // What holds for every short circuit says nothing about this part.
    let causes = if info.from_kind {
        Vec::new()
    } else {
        info.causes
    };
    let mut found: Vec<&'static Part> = Vec::new();
    for cause in causes {
        let cause = cause.to_lowercase();
        // The longest word is the most exact one: "oxygen sensor" before
        // "sensor", "fuel pump relay" is a relay all the same.
        let mut hits: Vec<(usize, &'static Part)> = PARTS
            .iter()
            .filter_map(|p| {
                Some((
                    p.words
                        .iter()
                        .filter(|w| speaks_of(&cause, w))
                        .map(|w| w.len())
                        .max()?,
                    p,
                ))
            })
            .collect();
        hits.sort_by_key(|(length, _)| std::cmp::Reverse(*length));
        for (_, p) in hits.into_iter().take(2) {
            if !found.iter().any(|f| f.id == p.id) {
                found.push(p);
            }
        }
    }
    found
}

/// Whether `word` starts a word of `text`: "maf" is not in "smaf", and "fan"
/// not in "infant", but "hose" is in "hoses".
fn speaks_of(text: &str, word: &str) -> bool {
    text.match_indices(word)
        .any(|(at, _)| !text[..at].ends_with(|c: char| c.is_alphanumeric()))
}

/// So many cars it takes before a share says anything.
const ENOUGH: usize = 3;

/// What it was on other cars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    /// Cars with this code that somebody told about.
    pub cars: usize,
    /// Most often first.
    pub parts: Vec<(&'static str, usize)>,
    /// Only cars of the brand were counted.
    pub same_brand: bool,
}

const TABLE: &str = include_str!("../../../data/repairs.csv");

/// The shared answers for the code: of the brand when they are enough, else
/// of all cars, as long as the code means the same everywhere.
pub fn shared(code: &str, brand: &str) -> Option<Shared> {
    count(TABLE, code, brand)
}

fn count(table: &'static str, code: &str, brand: &str) -> Option<Shared> {
    let brand = normalize_brand(brand);
    let rows = || rows(table).filter(|r| r.code.eq_ignore_ascii_case(code));
    let of_brand = tally(rows().filter(|r| !brand.is_empty() && normalize_brand(r.brand) == brand));
    if of_brand.0 >= ENOUGH {
        return Some(finish(of_brand, true));
    }
    if lookup_dtc(code, "").manufacturer_specific {
        return None;
    }
    let all = tally(rows());
    (all.0 >= ENOUGH).then(|| finish(all, false))
}

type Tally = (usize, Vec<(&'static str, usize)>);

fn tally(rows: impl Iterator<Item = Row>) -> Tally {
    let mut parts: Vec<(&'static str, usize)> = Vec::new();
    let mut cars = 0;
    for r in rows.filter(|r| r.part != NOTHING) {
        cars += 1;
        match parts.iter_mut().find(|(id, _)| *id == r.part) {
            Some((_, n)) => *n += 1,
            None => parts.push((r.part, 1)),
        }
    }
    (cars, parts)
}

fn finish((cars, mut parts): Tally, same_brand: bool) -> Shared {
    parts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    Shared {
        cars,
        parts,
        same_brand,
    }
}

struct Row {
    code: &'static str,
    brand: &'static str,
    part: &'static str,
}

fn rows(table: &'static str) -> impl Iterator<Item = Row> {
    table
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("source,"))
        .filter_map(|l| {
            let mut f = l.trim().split(',');
            let (_, code, brand) = (f.next()?, f.next()?, f.next()?);
            let part = f.nth(2)?;
            Some(Row { code, brand, part })
        })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn ids(code: &str) -> Vec<&'static str> {
        likely_parts(code, "").iter().map(|p| p.id).collect()
    }

    #[test]
    fn the_likely_parts_come_from_the_known_causes() {
        let misfire = ids("P0301");
        assert!(misfire.contains(&"spark_plug"), "{misfire:?}");
        assert!(misfire.contains(&"ignition_coil"), "{misfire:?}");
        assert!(ids("P0171").contains(&"hose"));
        assert_eq!(ids("P0171"), {
            let mut seen = HashSet::new();
            ids("P0171")
                .into_iter()
                .filter(|i| seen.insert(*i))
                .collect::<Vec<_>>()
        });
        assert!(likely_parts("nonsense", "").is_empty());
    }

    #[test]
    fn a_word_starts_where_a_word_starts() {
        assert!(speaks_of("split hoses", "hose"));
        assert!(!speaks_of("infant", "fan"));
        assert!(speaks_of("überall fan", "fan"));
    }

    #[test]
    fn counts_the_brand_first_and_all_cars_only_for_common_codes() {
        const T: &str = "source,code,brand,model,year,part,holds\n\
            1,P0171,Audi,A4,2007,hose,yes\n2,P0171,Audi,A4,2006,hose,no\n\
            3,P0171,Audi,A3,2009,air_mass,yes\n4,P0171,Ford,Focus,2010,injector,yes\n\
            5,P0171,Ford,Focus,2010,nothing,yes\n6,P1127,Audi,A4,2007,hose,yes\n\
            7,P1127,Audi,A4,2007,hose,yes\n8,P1127,VW,Golf,2007,hose,yes\n";
        let audi = count(T, "P0171", "Audi").unwrap();
        assert_eq!((audi.cars, audi.same_brand), (3, true));
        assert_eq!(audi.parts, [("hose", 2), ("air_mass", 1)]);
        let ford = count(T, "p0171", "Ford").unwrap();
        assert_eq!((ford.cars, ford.same_brand), (4, false));
        assert_eq!(count(T, "P1127", "Audi"), None);
        assert_eq!(count(T, "P0420", "Audi"), None);
    }

    #[test]
    fn the_table_is_sound() {
        let ids: HashSet<&str> = PARTS.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), PARTS.len());
        let mut sources = HashSet::new();
        for line in TABLE.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            assert_eq!(f.len(), 7, "{line}");
            assert!(sources.insert((f[0], f[1])), "twice: {line}");
            assert!(ids.contains(f[5]), "{line}");
            assert!(matches!(f[6], "yes" | "no"), "{line}");
        }
    }
}
