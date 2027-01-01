//! Recalls per model generation, from official open data: the Dutch vehicle
//! authority RDW (CC0) and the US road safety authority NHTSA (US government
//! work, public domain).
//!
//! The table (data/recalls/recalls.z, tools/gen_recalls.py) is embedded
//! compressed, one block per brand. A question unpacks the directory and the
//! block of one brand, picks the recalls of the generation and lets go of the
//! rest: nothing stays in memory.
//!
//! A recall is listed for a generation when cars of it are concerned, often
//! only some of a few months. Whether one car is concerned only its maker can
//! tell from the VIN, so the wording never says more than "may".

use std::sync::OnceLock;

use caruspex_i18n::l;

use crate::catalog::VehicleGeneration;

static DATA: &[u8] = include_bytes!("../../../data/recalls/recalls.z");

/// The first bytes of the data file.
const MAGIC: &[u8] = b"RCL1\n";

/// Who published a recall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecallCountry {
    /// RDW, first registrations in the Netherlands, texts in Dutch. The
    /// recalls are mostly the ones of all of Europe.
    Netherlands,
    /// NHTSA, US model years, texts in English.
    UnitedStates,
}

impl RecallCountry {
    /// "nl", "us"
    pub fn key(self) -> &'static str {
        match self {
            RecallCountry::Netherlands => "nl",
            RecallCountry::UnitedStates => "us",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RecallCountry::Netherlands => l("Niederlande", "Netherlands"),
            RecallCountry::UnitedStates => l("USA", "USA"),
        }
    }

    /// Language of the official text.
    pub fn language(self) -> &'static str {
        match self {
            RecallCountry::Netherlands => "nl",
            RecallCountry::UnitedStates => "en",
        }
    }
}

/// One recall that concerns cars of a generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recall {
    pub country: RecallCountry,
    /// "MGP250276", "24V123000".
    pub number: String,
    /// The day the authority was told, "2025-06-20", empty if not known.
    pub date: String,
    /// One letter per part concerned, see [`part_name`].
    pub parts: String,
    /// c crash, i injury in a crash, f fire, p pollution.
    pub risks: String,
    /// The authority says: do not drive the car.
    pub do_not_drive: bool,
    /// The authority says: park it outside, away from buildings.
    pub park_outside: bool,
    /// What is wrong, in the words of the authority, shortened.
    pub text: String,
    /// First and last year of the cars concerned: first registration in the
    /// Dutch data, model year in the US data.
    pub year_from: i32,
    pub year_to: i32,
}

impl Recall {
    /// "Airbags und Gurte, Elektrik", active language.
    pub fn parts_text(&self) -> String {
        let names: Vec<&str> = self.parts.chars().map(part_name).collect();
        names.join(", ")
    }

    /// "Unfallgefahr, Brandgefahr", active language, empty if not stated.
    pub fn risk_text(&self) -> String {
        let names: Vec<&str> = self.risks.chars().filter_map(risk_name).collect();
        names.join(", ")
    }

    /// The page of the authority on this recall.
    pub fn url(&self) -> String {
        match self.country {
            RecallCountry::Netherlands => format!(
                "https://terugroepregister.rdw.nl/terugroepacties/{}",
                self.number
            ),
            RecallCountry::UnitedStates => {
                format!("https://www.nhtsa.gov/recalls?nhtsaId={}", self.number)
            }
        }
    }

    /// The authority warns of driving the car or of parking it near buildings.
    pub fn is_urgent(&self) -> bool {
        self.do_not_drive || self.park_outside
    }

    /// Whether a car built in that year can be among those concerned (any
    /// year when `year` <= 0). The year asked for is a year of building or a
    /// model year, the Dutch data has the year of registration: a year of
    /// leeway on both sides. A US model year starts in the calendar year before.
    pub fn covers(&self, year: i32) -> bool {
        let (before, after) = match self.country {
            RecallCountry::Netherlands => (1, 1),
            RecallCountry::UnitedStates => (1, 0),
        };
        year <= 0 || (self.year_from - before..=self.year_to + after).contains(&year)
    }
}

/// The part a letter of the data file stands for (PARTS_NL and PARTS_US in
/// tools/gen_recalls.py).
fn part_name(code: char) -> &'static str {
    match code {
        'a' => l("Airbags und Gurte", "Airbags and seat belts"),
        'm' => l("Motor und Kühlung", "Engine and cooling"),
        'f' => l("Kraftstoffanlage", "Fuel system"),
        'e' => l("Elektrik", "Electrical system"),
        'b' => l("Bremsen", "Brakes"),
        'w' => l("Räder und Reifen", "Wheels and tyres"),
        's' => l("Lenkung", "Steering"),
        'u' => l("Radaufhängung", "Suspension"),
        'd' => l("Getriebe und Antrieb", "Transmission and drivetrain"),
        'o' => l("Türen, Hauben und Schlösser", "Doors, lids and locks"),
        'v' => l("Scheiben und Wischer", "Windows and wipers"),
        't' => l("Sitze", "Seats"),
        'l' => l("Beleuchtung", "Lights"),
        'c' => l("Karosserie", "Body"),
        'h' => l("Anhängerkupplung", "Tow bar"),
        'g' => l("Gaspedal und Tempomat", "Accelerator and cruise control"),
        'k' => l("Rückfahrkamera", "Reversing camera"),
        'r' => l("Assistenzsysteme", "Driver assistance"),
        'y' => l("Hybridantrieb", "Hybrid drive"),
        _ => l("Sonstiges", "Other"),
    }
}

fn risk_name(code: char) -> Option<&'static str> {
    match code {
        'c' => Some(l("Unfallgefahr", "Risk of an accident")),
        'i' => Some(l("Verletzungsgefahr", "Risk of injury")),
        'f' => Some(l("Brandgefahr", "Risk of fire")),
        'p' => Some(l("Umweltbelastung", "Harm to the environment")),
        _ => None,
    }
}

/// Where the block of a brand is.
struct Directory {
    /// "2026-12-23"
    day: String,
    brands: Vec<(String, usize, usize)>,
    body: &'static [u8],
}

pub(crate) fn unpack(bytes: &[u8]) -> Option<String> {
    let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(bytes).ok()?;
    String::from_utf8(bytes).ok()
}

/// "20261223" -> "2026-12-23", anything else -> "".
fn iso_date(text: &str) -> String {
    if text.len() == 8 && text.bytes().all(|b| b.is_ascii_digit()) {
        format!("{}-{}-{}", &text[..4], &text[4..6], &text[6..])
    } else {
        String::new()
    }
}

fn read_directory() -> Option<Directory> {
    let rest = DATA.strip_prefix(MAGIC)?;
    let (length, rest) = rest.split_first_chunk::<4>()?;
    let (head, body) = rest.split_at_checked(u32::from_le_bytes(*length) as usize)?;
    let text = unpack(head)?;
    let mut lines = text.lines();
    let day = iso_date(lines.next()?);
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
    Some(Directory { day, brands, body })
}

/// The day the data was fetched, "2026-12-23".
pub fn data_day() -> &'static str {
    static DAY: OnceLock<String> = OnceLock::new();
    DAY.get_or_init(|| read_directory().map(|d| d.day).unwrap_or_default())
}

fn read_recall(line: &str, year_from: i32, year_to: i32) -> Option<Recall> {
    let mut parts = line.split('\t').skip(1);
    let country = match parts.next()? {
        "nl" => RecallCountry::Netherlands,
        "us" => RecallCountry::UnitedStates,
        _ => return None,
    };
    let number = parts.next()?.to_string();
    let date = iso_date(parts.next()?);
    let concerned = parts.next()?.to_string();
    let risks = parts.next()?.to_string();
    let flags = parts.next()?;
    Some(Recall {
        country,
        number,
        date,
        parts: concerned,
        risks,
        do_not_drive: flags.contains('d'),
        park_outside: flags.contains('o'),
        text: parts.next()?.to_string(),
        year_from,
        year_to,
    })
}

/// "12:2015-2018" -> (12, 2015, 2018)
fn read_entry(entry: &str) -> Option<(usize, i32, i32)> {
    let (index, years) = entry.split_once(':')?;
    let (from, to) = years.split_once('-')?;
    Some((index.parse().ok()?, from.parse().ok()?, to.parse().ok()?))
}

/// Whose recalls speak for the cars of this generation as they are sold in
/// its market. Those of the other authority may concern cars built differently.
pub fn market_of(g: &VehicleGeneration) -> RecallCountry {
    if g.us_market {
        RecallCountry::UnitedStates
    } else {
        RecallCountry::Netherlands
    }
}

/// Generations whose cars the registers call by the same name as those of
/// another one: a 420i is a coupe or a Gran Coupe. The recalls are filed
/// under the second, so the first shows them too. Brand, model and generation,
/// then the other model and generation.
const SAME_NAMES: [(&str, &str, &str, &str, &str); 2] = [
    ("BMW", "4er Gran Coupé", "F36", "4er", "F32"),
    ("BMW", "4er Gran Coupé", "G26", "4er", "G22"),
];

/// The recalls in the block of a brand for one generation, the newest first:
/// position, first and last year.
fn entries_of(text: &str, model: &str, generation: &str) -> Vec<(usize, i32, i32)> {
    text.lines()
        .find_map(|line| {
            let mut parts = line.strip_prefix("G\t")?.split('\t');
            (parts.next()? == model && parts.next()? == generation).then(|| parts.next())?
        })
        .map(|entries| entries.split(' ').filter_map(read_entry).collect())
        .unwrap_or_default()
}

/// The recalls that concern cars of this generation, those of its own market
/// ([`market_of`]) first. In each part those with a warning not to drive or to
/// park outside come first, then the newest. `year` narrows them to the cars of
/// that year, 0 = all.
pub fn recalls_for(g: &VehicleGeneration, year: i32) -> Vec<Recall> {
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
    let mut entries = entries_of(&text, g.model, g.generation);
    for (brand, model, generation, other, its) in SAME_NAMES {
        if (brand, model, generation) != (g.brand, g.model, g.generation) {
            continue;
        }
        let last = if g.year_to == 0 { i32::MAX } else { g.year_to };
        for (index, from, to) in entries_of(&text, other, its) {
            if to >= g.year_from && from <= last && !entries.iter().any(|e| e.0 == index) {
                entries.push((index, from, to));
            }
        }
        entries.sort_unstable_by_key(|e| e.0);
    }
    let lines: Vec<&str> = text.lines().take_while(|l| l.starts_with("R\t")).collect();
    let mut out: Vec<Recall> = entries
        .into_iter()
        .filter_map(|(index, from, to)| read_recall(lines.get(index)?, from, to))
        .filter(|r| r.covers(year))
        .collect();
    let own = market_of(g);
    // Stable: the dates stay in order.
    out.sort_by_key(|r| (r.country != own, !r.is_urgent()));
    out
}
