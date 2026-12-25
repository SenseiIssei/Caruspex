//! Defects found at the British roadworthiness test (MOT) per model
//! generation, by age and by mileage, from the open data of the vehicle
//! standards agency DVSA (Open Government Licence v3.0).
//!
//! The table (data/defects/defects.z, tools/gen_defects.py) is embedded
//! compressed, one block per brand. A question unpacks the directory and the
//! block of one brand, reads the line of the generation and lets go of the
//! rest: nothing stays in memory.
//!
//! These are statistics of one country and one year. They say what was found
//! at other cars of the generation, nothing about the car in front of you.

use caruspex_i18n::l;

use crate::catalog::VehicleGeneration;
use crate::recalls::unpack;

static DATA: &[u8] = include_bytes!("../../../data/defects/defects.z");

/// The first bytes of the data file.
const MAGIC: &[u8] = b"DEF1\n";

/// First year of each age band and the end of the last one (AGES and AGE_END
/// in tools/gen_defects.py).
const AGES: [u32; 9] = [3, 5, 7, 9, 11, 13, 16, 20, 30];
/// First kilometre of each mileage band, in thousands (MILEAGES there). The
/// last one is open.
const MILEAGES: [u32; 6] = [0, 50, 100, 150, 200, 250];

/// How often one kind of defect was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefectShare {
    /// One letter per kind, see [`DefectShare::name`].
    pub kind: char,
    /// Of 1000 tests of this generation in the band.
    pub per_mille: u16,
    /// Of 1000 tests of all cars that are as old or have run as far as the
    /// cars of the generation in the band.
    pub average: u16,
    /// Found clearly more often than at other cars of the same age or
    /// mileage, by more than chance explains.
    pub more_often: bool,
}

/// The tests of one age or mileage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefectBand {
    /// The band counts thousands of kilometres, not years.
    pub mileage: bool,
    pub from: u32,
    /// The first value above the band, `None` when it is open.
    pub end: Option<u32>,
    /// Tests of this generation.
    pub tests: u32,
    /// Of 1000 of them that did not pass at the first go, and of all cars.
    pub failed: u16,
    pub failed_average: u16,
    /// Those found more often than at other cars first, then by frequency.
    pub shares: Vec<DefectShare>,
}

impl DefectShare {
    /// "Bremsbeläge", active language (KINDS in tools/gen_defects.py).
    pub fn name(&self) -> &'static str {
        match self.kind {
            'r' => l(
                "Rost und Schäden an tragenden Teilen",
                "Corrosion and damage to load-bearing parts",
            ),
            'p' => l("Bremsbeläge", "Brake pads"),
            'd' => l("Bremsscheiben und Trommeln", "Brake discs and drums"),
            'h' => l("Bremsleitungen und Bremsschläuche", "Brake pipes and hoses"),
            'k' => l("Feststellbremse", "Parking brake"),
            'b' => l("Bremswirkung", "Braking performance"),
            'a' => l("ABS und ESP", "ABS and ESC"),
            'c' => l("Übrige Bremsteile", "Other brake parts"),
            't' => l("Spurstangenköpfe", "Track rod ends"),
            's' => l("Lenkung", "Steering"),
            'f' => l("Federn", "Springs"),
            'q' => l("Stoßdämpfer", "Shock absorbers"),
            'i' => l("Stabilisator", "Anti-roll bar"),
            'w' => l("Radlager", "Wheel bearings"),
            'u' => l(
                "Querlenker, Gelenke und Buchsen",
                "Suspension arms, joints and bushes",
            ),
            'm' => l("Reifendruckkontrolle", "Tyre pressure monitoring"),
            'y' => l("Reifen", "Tyres"),
            'z' => l("Räder und Radmuttern", "Wheels and wheel nuts"),
            'j' => l("Einstellung der Scheinwerfer", "Headlamp aim"),
            'l' => l("Scheinwerfer", "Headlamps"),
            'n' => l("Kennzeichenbeleuchtung", "Number plate lamp"),
            'o' => l("Bremslicht", "Brake lights"),
            'g' => l("Blinker", "Indicators"),
            'e' => l(
                "Übrige Beleuchtung und Elektrik",
                "Other lights and electrics",
            ),
            'v' => l("Wischer und Scheibenwaschanlage", "Wipers and washers"),
            'x' => l("Scheiben und Spiegel", "Windows and mirrors"),
            'E' => l("Motorkontrollleuchte", "Engine warning lamp"),
            'A' => l("Abgas", "Exhaust emissions"),
            'L' => l(
                "Austritt von Öl oder anderen Flüssigkeiten",
                "Leaks of oil or other fluids",
            ),
            'X' => l("Auspuff und Geräusch", "Exhaust system and noise"),
            'F' => l("Tank und Kraftstoffleitungen", "Fuel tank and lines"),
            'G' => l("Sicherheitsgurte", "Seat belts"),
            'S' => l("Airbags", "Airbags"),
            _ => l(
                "Türen, Sitze und übrige Karosserie",
                "Doors, seats and other body parts",
            ),
        }
    }
}

struct Directory {
    /// Year of the tests, "2024".
    year: String,
    brands: Vec<(String, usize, usize)>,
    body: &'static [u8],
}

fn read_directory() -> Option<Directory> {
    let rest = DATA.strip_prefix(MAGIC)?;
    let (length, rest) = rest.split_first_chunk::<4>()?;
    let (head, body) = rest.split_at_checked(u32::from_le_bytes(*length) as usize)?;
    let text = unpack(head)?;
    let mut lines = text.lines();
    let year = lines.next()?.to_string();
    let brands = lines
        .map(|line| {
            let mut parts = line.split('\t');
            Some((
                parts.next()?.to_string(),
                parts.next()?.parse().ok()?,
                parts.next()?.parse().ok()?,
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Directory { year, brands, body })
}

/// "251:198" -> (251, 198)
fn read_pair(text: &str) -> Option<(u16, u16)> {
    let (own, all) = text.split_once(':')?;
    Some((own.parse().ok()?, all.parse().ok()?))
}

/// Clearly more often than at other cars: a quarter more and half a percent
/// of all tests more, and by more than three standard deviations, so that
/// chance does not put a defect on the list.
fn more_often(per_mille: u16, average: u16, tests: u32) -> bool {
    let (own, all) = (f64::from(per_mille) / 1000.0, f64::from(average) / 1000.0);
    // An average of 0 is one below half a per mille.
    let spread = (all.max(0.0005) * (1.0 - all) / f64::from(tests.max(1))).sqrt();
    own >= all * 1.25 && own - all >= 0.005 && own - all > 3.0 * spread
}

/// "2000,300:250,p20:5,y120:115"
fn read_band(index: usize, text: &str) -> Option<DefectBand> {
    let mut parts = text.split(',');
    let tests = parts.next()?.parse().ok()?;
    let (failed, failed_average) = read_pair(parts.next()?)?;
    let mut shares = parts
        .map(|part| {
            let kind = part.chars().next()?;
            let (per_mille, average) = read_pair(part.strip_prefix(kind)?)?;
            Some(DefectShare {
                kind,
                per_mille,
                average,
                more_often: more_often(per_mille, average, tests),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    shares.sort_by_key(|s| (!s.more_often, std::cmp::Reverse(s.per_mille)));
    let ages = AGES.len() - 1;
    let (mileage, from, end) = match index.checked_sub(ages) {
        None => (false, AGES[index], Some(AGES[index + 1])),
        Some(i) => (true, *MILEAGES.get(i)?, MILEAGES.get(i + 1).copied()),
    };
    Some(DefectBand {
        mileage,
        from,
        end,
        tests,
        failed,
        failed_average,
        shares,
    })
}

/// The tests of this generation, the age bands first, then the mileage
/// bands. Only bands with enough tests (500), empty when there are none.
pub fn defects_for(g: &VehicleGeneration) -> Vec<DefectBand> {
    let Some(directory) = read_directory() else {
        return Vec::new();
    };
    let Some(text) = directory
        .brands
        .iter()
        .find(|(brand, ..)| brand == g.brand)
        .and_then(|&(_, offset, length)| directory.body.get(offset..offset.checked_add(length)?))
        .and_then(unpack)
    else {
        return Vec::new();
    };
    let Some(bands) = text.lines().find_map(|line| {
        let mut parts = line.split('\t');
        (parts.next()? == g.model && parts.next()? == g.generation).then(|| parts.next())?
    }) else {
        return Vec::new();
    };
    bands
        .split(' ')
        .enumerate()
        .filter_map(|(i, band)| read_band(i, band))
        .collect()
}

/// The year the tests were made in, "2024".
pub fn data_year() -> String {
    read_directory().map(|d| d.year).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chance_puts_nothing_on_the_list() {
        // 6.0 % against 4.5 %: with 500 tests that can be chance, with 5000 not.
        assert!(!more_often(60, 45, 500));
        assert!(more_often(60, 45, 5000));
        // Always a little more, but too little to matter.
        assert!(!more_often(105, 100, 1_000_000));
        // Rare defects need half a percent of all tests.
        assert!(!more_often(4, 0, 100_000));
        assert!(more_often(20, 0, 600));
        assert!(!more_often(30, 60, 100_000));
    }

    #[test]
    fn a_band_lists_what_stands_out_first() {
        let band = read_band(1, "2000,300:250,y120:115,p20:5").unwrap();
        assert_eq!((band.from, band.end, band.mileage), (5, Some(7), false));
        assert_eq!(
            (band.tests, band.failed, band.failed_average),
            (2000, 300, 250)
        );
        let listed: Vec<_> = band.shares.iter().map(|s| (s.kind, s.more_often)).collect();
        assert_eq!(listed, [('p', true), ('y', false)]);

        let last = read_band(13, "500,1:1").unwrap();
        assert_eq!((last.from, last.end, last.mileage), (250, None, true));
        assert!(read_band(2, "").is_none());
    }
}
