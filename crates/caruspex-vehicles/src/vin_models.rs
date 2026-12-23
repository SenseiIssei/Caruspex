//! Model and generation from the positions of the VIN after the maker code,
//! for makers without one fixed model code: Ford, Nissan and PSA (Peugeot,
//! Citroën, DS and the Opels of Stellantis).
//!
//! North America: which make, model and model year occur with which
//! positions, counted in the NHTSA complaints (public domain, at least 8
//! reports for Ford and 95 % of them the same model; no VIN is kept). The
//! table names the right model for 98 % of the 185,000 Ford, Lincoln and
//! Mercury reports.
//!
//! PSA: type and variant of the approvals in the RDW register (CC0) are the
//! positions 4 to 8 of the VIN ("C" + "CHMZ" is a 208 I, "C" + "UHNZ" a 2008
//! I); every code here covers at least 8 registered cars. Some codes were
//! used again after years (8E = 406, then 508) or stand for two models (3008
//! and 5008): the model year decides, or all of them are listed and none is
//! picked.
//!
//! Nissan for Europe and the rest of the world writes the generation itself
//! to positions 7 to 9 (J11 = Qashqai), since about 2022 to 4 to 6; the
//! catalog has the same names.
//!
//! Ford for Europe, Thailand and India, and the check of the PSA and Nissan
//! codes: counts of make, model and the first 10 or 11 characters of the VIN
//! in the open vehicle registers of Finland (Traficom) and New Zealand (NZTA),
//! both CC BY 4.0. No whole VIN is in them.

use crate::catalog::{self, VehicleGeneration};
use crate::vin::VinInfo;

struct VinModel {
    /// Maker codes, space separated.
    wmi: &'static str,
    /// Where the code starts, counted from 0.
    at: usize,
    /// Codes, space separated. The longest one that fits wins.
    codes: &'static str,
    brand: &'static str,
    model: &'static str,
    /// Empty: the one built in the model year.
    generation: &'static str,
    /// Model years the row holds for, 0 = no limit.
    from: i32,
    to: i32,
}

#[allow(clippy::too_many_arguments)] // the columns of the table below
const fn m(
    wmi: &'static str,
    at: usize,
    codes: &'static str,
    brand: &'static str,
    model: &'static str,
    generation: &'static str,
    from: i32,
    to: i32,
) -> VinModel {
    VinModel {
        wmi,
        at,
        codes,
        brand,
        model,
        generation,
        from,
        to,
    }
}

/// Fords from Europe, Thailand and India carry the model year at position 11
/// when positions 5 and 6 are XX. Not so the Transit Connect III (SK); the
/// Transit Courier II (NB, NC) does it without XX.
pub(crate) fn ford_year_at_11(vin: &str) -> bool {
    let at =
        |from: usize, codes: &[&str]| vin.get(from..from + 2).is_some_and(|c| codes.contains(&c));
    match vin.get(..3) {
        Some("WF0") => (at(4, &["XX"]) && !at(6, &["SK"])) || at(4, &["NB", "NC"]),
        Some("MPB" | "MAJ" | "6FP") => at(4, &["XX"]),
        _ => false,
    }
}

fn has_word(list: &str, word: &str) -> bool {
    list.split(' ').any(|w| w == word)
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

fn nissan_world(vin: &VinInfo) -> Option<&'static VehicleGeneration> {
    let code = match vin.vin.get(6..9)? {
        "ME0" => "M20", // e-NV200, in the catalog with the NV200
        c => c,
    };
    catalog::all()
        .iter()
        .filter(|g| g.generation == code && vin.brand_candidates.iter().any(|b| b == g.brand))
        .min_by_key(|g| g.us_market)
}

/// The models the VIN stands for, one entry each, the likeliest first. Empty if
/// the tables do not know it.
pub(crate) fn find(vin: &VinInfo) -> Vec<&'static VehicleGeneration> {
    if vin.vin.len() != 17 || !vin.vin.is_ascii() {
        return Vec::new();
    }
    let mut longest = 0;
    let mut generations: Vec<&'static VehicleGeneration> = Vec::new();
    for row in VIN_MODELS.iter().filter(|r| has_word(r.wmi, &vin.wmi)) {
        let rest = &vin.vin[row.at..];
        let Some(code) = row.codes.split(' ').find(|c| rest.starts_with(*c)) else {
            continue;
        };
        if code.len() < longest
            || (row.from > 0 && vin.model_year < row.from)
            || (row.to > 0 && vin.model_year > row.to)
        {
            continue;
        }
        let g = if row.generation.is_empty() {
            by_year(vin, row.brand, row.model)
        } else {
            catalog::all().iter().find(|g| {
                g.brand == row.brand && g.model == row.model && g.generation == row.generation
            })
        };
        if let Some(g) = g {
            if code.len() > longest {
                longest = code.len();
                generations.clear();
            }
            generations.push(g);
        }
    }
    if generations.is_empty() && !vin.north_america {
        generations.extend(nissan_world(vin));
    }
    // A code used twice: the newest year in which one of the models was built.
    if generations.len() > 1 {
        let built = |year: &i32| generations.iter().any(|g| catalog::covers(g, *year));
        if let Some(year) = vin.model_years.iter().copied().find(built) {
            generations.retain(|g| catalog::covers(g, year));
        }
    }
    generations
}

#[rustfmt::skip]
static VIN_MODELS: &[VinModel] = &[
    // Ford, Lincoln and Mercury in North America, positions 5 to 7 (8)
    m("1FT", 4, "W1EL W1EV W3L7 W3LK W3LU W5L7 W7L7", "Ford", "F-150 Lightning", "I", 2022, 0),
    m("1FM", 4, "E0R E2B E4D E5A E5B E5C E5D E5E E5J E7B E8B E9A E9B", "Ford", "Bronco", "", 0, 0),
    m("3FM", 4, "R9A R9B R9C R9D R9F R9G", "Ford", "Bronco Sport", "", 0, 0),
    m("1FA", 4, "P5A P5B P5C P5D", "Ford", "C-Max", "II", 0, 0),
    m("2FA", 4, "P71 P73 P74 P7B", "Ford", "Crown Victoria", "", 0, 0),
    m("2FD", 4, "P74", "Ford", "Crown Victoria", "", 0, 0),
    m("1FB", 4, "E31 S31 S3B", "Ford", "E-Series", "", 0, 0),
    m("1FC", 4, "E3K E4K", "Ford", "E-Series", "", 0, 0),
    m("1FD", 4, "E14 E30 E34 E35 E3F E45 E4F", "Ford", "E-Series", "", 0, 0),
    m("1FM", 4, "E11 E31", "Ford", "E-Series", "", 0, 0),
    m("1FT", 4, "E14 E24 E34 S24 S34", "Ford", "E-Series", "", 0, 0),
    m("MAJ", 4, "P1C P1R P1T P1U P1V P1W S2F S2G S2K S3F S3G S3J S3K", "Ford", "EcoSport", "", 0, 0),
    m("2FM", 4, "K36 K38 K39 K3A K3G K3J K3K K46 K48 K49 K4A K4G K4J K4K", "Ford", "Edge", "", 0, 0),
    m("1FM", 4, "U01 U02 U03 U04 U0B U0C U0D U0E U0F U0G U0H U0J U0K U0L U0M U49 U4K U59 U5K U92 U93 U94 U95 U96 U9B U9C U9D U9E U9F U9G U9H U9J U9M U9N U9P", "Ford", "Escape", "", 0, 0),
    m("1FM", 4, "U40 U41 U42 U43 U45", "Ford", "Excursion", "", 0, 0),
    m("1FM", 4, "K16 K17 K18 K19 K1G K1H K1J K1K K1L K1M K1P K20 K2A U13 U15 U16 U17 U18 U19 U1F U1G U1H U1J U1K U1L U1M U1P U1R U20 U2A", "Ford", "Expedition", "", 0, 0),
    m("1FM", 4, "K7B K7D K7F K7K K8A K8B K8D K8F K8G K8H K8J K8K K8L U22 U24 U32 U34 U35 U62 U63 U64 U65 U72 U73 U74 U75 U7D U7E U83 U84 U85", "Ford", "Explorer", "", 0, 0),
    m("1FT", 4, "F04 F07 F12 F14 F15 F17 F18 F1C F1E W07 W08 W12 W14 W1C W1E W1R W2K W2L W3K W4L W6L X04 X07 X08 X12 X14 X17 X18 X1C X1E X1R", "Ford", "F-150", "", 0, 0),
    m("2FT", 4, "F07 F17 F18 X07 X08 X17 X18", "Ford", "F-150", "", 0, 2003),
    m("1F6", 4, "F5D", "Ford", "F-250 Super Duty", "", 0, 0),
    m("1FD", 4, "F36 F37 F3H F46 F47 F4H F56 F57 F5G F5H W36 W3F W3H W46 W4H W56 W57 W5H X34 X37 X3H X57 X5H", "Ford", "F-250 Super Duty", "", 0, 0),
    m("1FT", 4, "F21 F2B F3B W20 W21 W2A W2B W30 W31 W32 W33 W3B W3C W3D W4D X21 X2A X2B X31 X32 X33 X3B X3D", "Ford", "F-250 Super Duty", "", 0, 0),
    m("3FA", 4, "P4A P4B P4C P4E P4F P4G P4T", "Ford", "Fiesta", "Mk6", 0, 0),
    m("2FM", 4, "K51 K52 K53 K5B K5C K5D K62 K63 K6C K6D", "Ford", "Flex", "", 0, 0),
    m("1FA", 4, "P3E P3F P3G P3H P3J P3K P3L P3M P3N P3R", "Ford", "Focus", "Mk3", 2012, 0),
    m("WF0", 4, "P3T", "Ford", "Focus", "Mk3", 2012, 0),
    m("2FM", 4, "A50 A51 A52 A55 A57 A58", "Ford", "Freestar", "", 0, 0),
    m("2FT", 4, "A54", "Ford", "Freestar", "", 0, 0),
    m("1FA", 4, "P0G P0H", "Ford", "Fusion", "", 0, 0),
    m("3FA", 4, "P01 P02 P06 P07 P08 P0C P0D P0G P0H P0J P0K P0L P0M P0P P0R P0S P0T P0U P0V", "Ford", "Fusion", "", 0, 0),
    m("1FA", 4, "P90", "Ford", "GT", "", 0, 0),
    m("3FT", 4, "W8A W8B W8E W8F W8G W8H W8J W8M W8S", "Ford", "Maverick", "", 0, 0),
    m("1FA", 4, "P40 P42 P44 P45 P8A P8C P8E P8F P8J P8R P8T P8U", "Ford", "Mustang", "", 0, 0),
    m("1ZV", 4, "P8A P8C P8E P8F P8J P8K T80 T82 T84 T85 T89", "Ford", "Mustang", "", 0, 0),
    m("3FM", 4, "K1R K1S K2R K2S K3R K3S K4S", "Ford", "Mustang Mach-E", "", 0, 0),
    // P24 to P28 were the Five Hundred until 2007.
    m("1FA", 4, "P23 P24 P25 P26 P27 P28", "Ford", "Five Hundred", "I", 0, 2007),
    m("1FA", 4, "P24 P25 P27 P28", "Ford", "Taurus", "", 2008, 0),
    m("1FA", 4, "P2D P2E P2F P2H P2J P2K P2L P2M P52 P53 P54 P55 P56 P57 P58 P59", "Ford", "Taurus", "", 0, 0),
    m("1FA", 4, "P60 P62", "Ford", "Thunderbird", "", 0, 0),
    m("1FB", 4, "U4X X2C X2X X2Y X2Z X9C", "Ford", "Transit", "", 0, 0),
    m("1FD", 4, "U8P", "Ford", "Transit", "", 0, 0),
    m("1FM", 4, "K1C K1Y", "Ford", "Transit", "", 0, 0),
    m("1FT", 4, "E1C E1Y E1Z E2C E2Y F4X R1C R1Y R1Z R2C R2D R2X R2Z R3X W2C W2X W3U W3X W9C", "Ford", "Transit", "", 0, 0),
    m("2FM", 4, "A50 A51 A52 A53 A55 A56 A57 A58", "Ford", "Windstar", "", 0, 0),
    m("2FT", 4, "A54", "Ford", "Windstar", "", 0, 0),
    m("5LM", 4, "J6X J7W J7X J8X J9X J9Y U68 U78 U88", "Lincoln", "Aviator", "", 0, 0),
    m("1LN", 4, "L9B L9N L9P L9R L9S L9T M97", "Lincoln", "Continental", "", 0, 0),
    m("5LM", 4, "J1A J1C J1D J2A J2C J2D J3C J3D", "Lincoln", "MKC", "I", 0, 2019),
    m("5LM", 4, "J1C J1D J2C J2D J5D", "Lincoln", "Corsair", "", 2020, 0),
    m("1LN", 4, "L9D L9E L9F M93 M94", "Lincoln", "MKS", "I", 2009, 2016),
    m("2LM", 4, "J5A J5F J5N", "Lincoln", "MKT", "I", 0, 0),
    m("1LN", 4, "M86 M87", "Lincoln", "LS", "", 0, 0),
    m("2LM", 4, "J6J J8J U68 U88", "Lincoln", "MKX", "", 0, 0),
    m("3LN", 4, "L2G L2J L2L L5A L5C L5D L5E L5F L5M M26 M28", "Lincoln", "MKZ", "", 0, 0),
    m("2LM", 4, "J6J J6K J6L J8J J8K J8L J9J", "Lincoln", "Nautilus", "", 0, 0),
    m("5LM", 4, "J8J J8K J9J", "Lincoln", "Nautilus", "", 0, 0),
    m("5LM", 4, "J2H J2J J2K J2L J2N J2T J3H J3J J3L J3T U27 U28", "Lincoln", "Navigator", "", 0, 0),
    m("1LN", 4, "M81 M82 M83", "Lincoln", "Town Car", "", 0, 0),
    m("2LN", 4, "L8C M82", "Lincoln", "Town Car", "", 0, 0),
    m("1ZW", 4, "T61", "Mercury", "Cougar", "", 0, 0),
    m("2ME", 4, "M74 M75 M7F", "Mercury", "Grand Marquis", "", 0, 0),
    m("2MH", 4, "M75", "Mercury", "Grand Marquis", "", 0, 0),
    m("4M2", 4, "N8B N8H N9B N9H U29 U39 U56 U57 U81 U87 U91 U97 U98", "Mercury", "Mariner", "", 0, 0),
    m("3ME", 4, "M01 M02 M07 M08 M0C M0H M0J M0L", "Mercury", "Milan", "", 0, 0),
    m("4M2", 4, "N4J U37 U38 U47 U48 U52 U55 U66 U86", "Mercury", "Mountaineer", "", 0, 0),
    m("1ME", 4, "M40 M41 M42 M43", "Mercury", "Montego", "I", 0, 2007),
    m("2MR", 4, "A20 A21 A22 A23", "Mercury", "Monterey", "I", 0, 0),
    m("1ME", 4, "M50 M53 M55 M58 M59", "Mercury", "Sable", "", 0, 0),
    m("4M2", 4, "V11", "Mercury", "Villager", "", 0, 0),
    m("1FT", 4, "W3L5 W3L8 W3LD W3LP W5L5 W5L8 W5LD W7L8 W7LD X3L8", "Ford", "F-150", "", 0, 0),
    m("1FM", 4, "U67 U77", "Ford", "Explorer Sport Trac", "I", 0, 0),
    m("1FM", 4, "U31 U33 U51 U53 U3B", "Ford", "Explorer Sport Trac", "II", 2007, 0),
    m("1FM", 4, "K01 K02 K03 K04 K05 K06", "Ford", "Freestyle", "I", 0, 2007),
    m("1FM", 4, "K02 K03 K05", "Ford", "Taurus X", "", 2008, 0),
    m("1FA", 4, "P65 P66", "Ford", "Contour", "I", 0, 2000),
    m("1FT", 4, "R10 R11 R14 R15 R1A R1E R1F R44 R45 R4E R4F", "Ford", "Ranger", "", 0, 2011),
    m("1FT", 4, "R1E R1F R4E R4F", "Ford", "Ranger", "T6", 2019, 2023),
    m("1FT", 4, "R4G R4H R4K R4L", "Ford", "Ranger", "P703", 2024, 0),
    m("NM0", 4, "S6A S6B S7A S7D S9B S9C", "Ford", "Transit Connect", "I", 0, 0),
    m("NM0", 4, "E7E E7F E8F E9E E9F E9G S6E S7E S7F", "Ford", "Transit Connect", "II", 0, 0),
    // European, Thai and Indian Fords. XX at positions 5 and 6, then body plant
    // and model at 7 to 10; some codes also need position 4.
    m("WF0", 4, "XXERJK", "Ford", "B-Max", "JK", 0, 0),
    m("WF0", 4, "XXGCDM XXGCDE", "Ford", "C-Max", "I", 0, 0),
    m("WF0", 4, "XXWPBH XXWPBJ XXGCBH XXGCBJ XXGCEV XXGCEW", "Ford", "C-Max", "II", 0, 0),
    m("WF0", 3, "SP", "Ford", "Capri", "IV", 0, 0),
    m("WF0", 3, "HT", "Ford", "Cougar", "I", 0, 0),
    m("WF0", 4, "XXMRKB", "Ford", "EcoSport", "B515", 0, 0),
    m("WF0", 3, "1XXERK1", "Ford", "EcoSport", "B515", 0, 0),
    m("WF0", 3, "CU", "Ford", "Escape", "I", 0, 0),
    m("WF0", 4, "XXGKAL", "Ford", "Escort", "Mk4", 0, 0),
    m("WF0", 4, "XXGCAN XXGKAB XXGCAF", "Ford", "Escort", "Mk5", 0, 0),
    m("WF0", 4, "XXBBAA XXBBAB XXBBAF XXBBAV XXBBAN", "Ford", "Escort", "Mk6", 0, 0),
    m("WF0", 3, "2K8", "Ford", "Explorer", "VI", 0, 0),
    m("WF0", 3, "RP", "Ford", "Explorer", "EV", 0, 0),
    m("WF0", 4, "XXGAJA XXGAJB XXBAJB", "Ford", "Fiesta", "Mk4", 0, 0),
    m("WF0", 4, "XXGAJH XXGAJD XXWPJH", "Ford", "Fiesta", "Mk5", 0, 0),
    m("WF0", 4, "XXGAJG XXGAJJ XXWPJJ XXGAKC XXGAKD", "Ford", "Fiesta", "Mk6", 0, 0),
    m("WF0", 4, "XXGAHJ XXGAHF", "Ford", "Fiesta", "Mk7", 0, 0),
    m("WF0", 4, "XXGCDA XXGCDB XXWPDF XXGCDN XXWPDA XXWPDN", "Ford", "Focus", "Mk1", 0, 0),
    m("WF0", 4, "XXGCD3 XXGCD5 XXGCDW XXWPD4 XXWPD5 XXLUDX XXGCDG XXGCDP XXGCDS XXWPDH XXWPDP XXGCBM", "Ford", "Focus", "Mk2", 0, 0),
    m("WF0", 4, "XXGCBK XXGCBL XXGCC4 XXGCC5 XXGCC6", "Ford", "Focus", "Mk3", 0, 0),
    m("WF0", 4, "XXGCHN XXGCHP", "Ford", "Focus", "Mk4", 0, 0),
    m("WF0", 4, "XXGAJU", "Ford", "Fusion", "JU", 0, 0),
    m("WF0", 4, "XXPSWG XXPSSG", "Ford", "Galaxy", "I", 0, 0),
    m("WF0", 4, "XXGBWM", "Ford", "Galaxy", "II", 0, 0),
    m("WF0", 4, "XXWPCK", "Ford", "Galaxy", "III", 0, 0),
    m("WF0", 4, "XXWPRB XXLURL", "Ford", "Ka", "I", 0, 0),
    m("WF0", 4, "XXLTRU", "Ford", "Ka", "II", 0, 0),
    m("WF0", 4, "XXGCDR", "Ford", "Kuga", "I", 0, 0),
    m("WF0", 4, "XXWPMA", "Ford", "Kuga", "II", 0, 0),
    m("WF0", 4, "XXWPMF XXWPMH", "Ford", "Kuga", "III", 0, 0),
    m("WF0", 3, "FM", "Ford", "Kuga", "III", 0, 0),
    m("WF0", 4, "XXGBBF XXGBBA XXGBBN", "Ford", "Mondeo", "Mk2", 0, 0),
    m("WF0", 4, "XXGBBF XXGBBA XXGBBN XXGBBE", "Ford", "Sierra", "I", 0, 0),
    m("WF0", 4, "XXGBB4 XXGBB5 XXGBBW", "Ford", "Mondeo", "Mk3", 0, 0),
    m("WF0", 4, "XXGBBD XXGBBE XXGBBG", "Ford", "Mondeo", "Mk4", 0, 0),
    m("WF0", 4, "XXWPCD XXWPCE XXWPCF", "Ford", "Mondeo", "Mk5", 0, 0),
    m("WF0", 3, "DXXWPCH FXXWPCH", "Ford", "Mondeo", "Mk5", 0, 0),
    m("WF0", 3, "TK TR", "Ford", "Mustang Mach-E", "I", 0, 0),
    m("WF0", 4, "XXGAEC", "Ford", "Puma", "I", 0, 0),
    m("WF0", 4, "XXGAEC", "Ford", "Capri", "III", 0, 0),
    m("WF0", 4, "XXERK2", "Ford", "Puma", "II", 0, 0),
    m("WF0", 3, "2XXERK1 2KX", "Ford", "Puma", "II", 0, 0),
    m("WF0", 4, "XXGBWS", "Ford", "S-Max", "I", 0, 0),
    m("WF0", 4, "XXWPCJ", "Ford", "S-Max", "II", 0, 0),
    m("WF0", 3, "JXXWPCH", "Ford", "S-Max", "II", 0, 0),
    m("WF0", 4, "XXGAGN", "Ford", "Scorpio", "II", 0, 0),
    m("WF0", 4, "XXGBVA XXGBVC XXGBVH XXBDVA XXBDVE XXBDVL", "Ford", "Transit", "Mk3", 0, 0),
    m("WF0", 4, "XXGBFA XXGBFL XXBDFL XXGBFP XXGBFV XXGBFE XXGBFT XXTTPU XXTTFA XXTTFE XXTTFL XXTTFP XXTTFV XXBDFT", "Ford", "Transit", "Mk6", 0, 0),
    m("WF0", 4, "XXBDFX XXBDFB XXBDFS XXTTF7 XXTTFD XXTTFF XXTTFN XXTTFS XXTTFX XXTTFY", "Ford", "Transit", "Mk7", 0, 0),
    m("WF0", 4, "XXTTGD XXTTGX XXTTGF XXTTGV XXTTGJ XXTTGK XXTTRA XXTTRD XXTTRE XXTTRK XXTTRM XXTTRB XXTT0 XXTT1 XXTT2 XXTT3 XXTT4 XXTT5 XXTT6 XXTT7 XXTT8 XXTT9 XXTTX", "Ford", "Transit", "Mk8", 0, 0),
    m("WF0", 3, "HXXTTGH", "Ford", "Transit", "Mk8", 0, 0),
    m("WF0", 4, "XXTTPJ XXTTPH", "Ford", "Transit Connect", "I", 0, 0),
    m("WF0", 4, "XXWPGT XXWPGU", "Ford", "Transit Connect", "II", 0, 0),
    m("WF0", 4, "XXSK0 XXSK1 XXSK2 XXSK3 XXSK4 XXSK5 XXSK6 XXSK7 XXSK8 XXSK9 XXSKX", "Ford", "Transit Connect", "III", 0, 0),
    m("WF0", 4, "XXTACL", "Ford", "Transit Courier", "I", 0, 0),
    m("WF0", 4, "NB NC", "Ford", "Transit Courier", "II", 0, 0),
    m("WF0", 4, "XXTTG1 XXTTG3 XXTTGY XXTTGZ", "Ford", "Transit Custom", "I", 0, 0),
    m("WF0", 3, "3XXTTGH YXXTTGH", "Ford", "Transit Custom", "I", 0, 0),
    m("WF0", 4, "XXTA0 XXTA1 XXTA2 XXTA3 XXTA4 XXTA5 XXTA6 XXTA7 XXTA8 XXTA9 XXTAX", "Ford", "Transit Custom", "II", 0, 0),
    m("MNA", 3, "UM", "Ford", "Ranger", "T6", 0, 0),
    m("MNA", 3, "CM", "Ford", "Ranger", "P703", 0, 0),
    m("MPB", 3, "UM", "Ford", "Ranger", "T6", 0, 0),
    m("MPB", 3, "CM", "Ford", "Ranger", "P703", 0, 0),
    m("MPB", 3, "1XXMX 3XXMX", "Ford", "Focus", "Mk3", 0, 0),
    m("MPB", 3, "8XXMX", "Ford", "Fiesta", "Mk6", 0, 0),
    m("MAJ", 3, "BXXMR", "Ford", "EcoSport", "B515", 0, 0),
    m("6FP", 3, "PXXMJ", "Ford", "Ranger", "", 0, 0),
    m("MAJ", 3, "UXXMT", "Ford", "Ka+", "III", 0, 0),
    // Nissan and Infiniti in North America, positions 5 and 6
    m("JN1", 4, "A2", "Nissan", "Maxima", "A32", 0, 0),
    m("JNK", 4, "A2", "Infiniti", "I30", "A32", 0, 0),
    m("JNK", 4, "A3", "Infiniti", "I30", "A33", 0, 2001),
    m("JNK", 4, "A3", "Infiniti", "I35", "A33", 2002, 0),
    m("JNR", 4, "R0", "Infiniti", "QX4", "I", 0, 0),
    m("JN1", 4, "A3", "Nissan", "Maxima", "A33", 0, 0),
    m("1N4", 4, "A4", "Nissan", "Maxima", "A34", 0, 0),
    m("1N4", 4, "A5", "Nissan", "Maxima", "A35", 0, 0),
    m("1N4", 4, "A6", "Nissan", "Maxima", "A36", 0, 0),
    m("3N1", 4, "B5", "Nissan", "Sentra", "B15", 0, 0),
    m("3N1", 4, "B6", "Nissan", "Sentra", "B16", 0, 0),
    m("1N4 3N1", 4, "B7", "Nissan", "Sentra", "B17", 0, 0),
    m("3N1", 4, "B8", "Nissan", "Sentra", "B18", 0, 0),
    m("3N1", 4, "C1", "Nissan", "Versa", "C11", 0, 0),
    m("3N1", 4, "E2", "Nissan", "Versa Note", "E12", 0, 0),
    m("3N1", 4, "N7", "Nissan", "Versa", "N17", 0, 0),
    m("1N6 5BZ", 4, "F0", "Nissan", "NV", "F80", 0, 0),
    m("3N1", 4, "N8", "Nissan", "Versa", "N18", 0, 0),
    m("1N6", 4, "A0", "Nissan", "Titan", "A60", 0, 0),
    m("1N6", 4, "A1", "Nissan", "Titan", "A61", 0, 0),
    m("5N1", 4, "A0", "Nissan", "Armada", "TA60", 0, 0),
    m("5N3", 4, "A0", "Infiniti", "QX56", "JA60", 0, 0),
    m("JN8", 4, "Y2", "Nissan", "Armada", "Y62", 0, 0),
    m("JN8", 4, "Y3", "Nissan", "Armada", "III", 0, 0),
    m("1N6", 4, "D0", "Nissan", "Frontier", "D40", 0, 0),
    m("5N1", 4, "D2", "Nissan", "Xterra", "WD22", 0, 0),
    m("5N1", 4, "N0", "Nissan", "Xterra", "N50", 0, 0),
    m("JN1 JN8", 4, "F0", "Nissan", "Ariya", "FE0", 0, 0),
    m("JN8", 4, "F5", "Nissan", "Juke", "F15", 0, 0),
    m("SJK", 4, "H5", "Infiniti", "Q30", "H15", 0, 0),
    m("JN1 JNK", 4, "J0", "Infiniti", "EX", "J50", 2008, 0),
    m("JN1", 4, "J1", "Nissan", "Qashqai", "J11", 0, 0),
    m("3PC", 4, "J5", "Infiniti", "QX50", "J55", 0, 0),
    m("3PC", 4, "J5", "Infiniti", "QX55", "I", 0, 0),
    m("1N4", 4, "L0", "Nissan", "Altima", "L30", 0, 0),
    m("1N4", 4, "L1", "Nissan", "Altima", "L31", 0, 0),
    m("1N4", 4, "L2", "Nissan", "Altima", "L32", 0, 0),
    m("1N4", 4, "L3", "Nissan", "Altima", "L33", 0, 0),
    m("1N4", 4, "L4", "Nissan", "Altima", "L34", 0, 0),
    m("5N1", 4, "L0", "Infiniti", "QX60", "L50", 0, 0),
    m("5N1", 4, "L1", "Infiniti", "QX60", "L51", 0, 0),
    m("3N6", 4, "M0", "Nissan", "NV200", "M20", 0, 0),
    m("3N1", 4, "P5", "Nissan", "Kicks", "I", 0, 0),
    m("3N8", 4, "P6", "Nissan", "Kicks", "II", 0, 0),
    m("JN8", 4, "R0", "Nissan", "Pathfinder", "R50", 0, 0),
    m("5N1", 4, "R1", "Nissan", "Pathfinder", "R51", 0, 0),
    m("5N1", 4, "R2", "Nissan", "Pathfinder", "R52", 0, 0),
    m("5N1", 4, "R3", "Nissan", "Pathfinder", "R53", 0, 0),
    m("JN1", 4, "R5", "Nissan", "GT-R", "R35", 0, 0),
    m("JNR", 4, "S0", "Infiniti", "FX", "S50", 0, 0),
    m("JN8 JNR", 4, "S1", "Infiniti", "FX", "S51", 0, 0),
    m("JN8", 4, "S5", "Nissan", "Rogue", "S35", 0, 0),
    m("5N1 JN8 KNM", 4, "T2", "Nissan", "Rogue", "T32", 0, 0),
    m("5N1 JN8", 4, "T3", "Nissan", "Rogue", "T33", 0, 0),
    m("5N1", 4, "V2", "Nissan", "Quest", "V42", 0, 0),
    m("JNK", 4, "V5", "Infiniti", "G35", "V35", 0, 0),
    m("JN1 JNK", 4, "V6", "Infiniti", "G37", "V36", 0, 0),
    m("JN1", 4, "V7", "Infiniti", "Q50", "V37", 0, 0),
    m("JN1", 4, "V7", "Infiniti", "Q60", "CV37", 2017, 0),
    m("JNK", 4, "F0", "Infiniti", "Q45", "F50", 0, 0),
    m("JN1 JNK", 4, "Y0", "Infiniti", "M", "Y50", 0, 0),
    m("JN1", 4, "Y1", "Infiniti", "M", "Y51", 0, 0),
    m("1N4 JN1", 4, "Z0", "Nissan", "Leaf", "ZE0", 0, 0),
    m("1N4", 4, "Z1", "Nissan", "Leaf", "ZE1", 0, 0),
    m("JN8", 4, "Z0", "Nissan", "Murano", "Z50", 0, 0),
    m("JN8", 4, "Z1", "Nissan", "Murano", "Z51", 0, 0),
    m("5N1", 4, "Z2", "Nissan", "Murano", "Z52", 0, 0),
    m("5N1", 4, "Z3", "Nissan", "Murano", "IV", 0, 0),
    m("JN8", 4, "Z2", "Infiniti", "QX80", "Z62", 0, 0),
    m("JN8", 4, "Z2", "Nissan", "Cube", "Z12", 0, 0),
    m("JN8", 4, "Z3", "Infiniti", "QX80", "Z63", 0, 0),
    m("JN1", 4, "Z3", "Nissan", "350Z", "Z33", 0, 0),
    m("JN1", 4, "Z4", "Nissan", "370Z", "Z34", 0, 0),
    // Nissan of the newer plants' codes: the generation at positions 4 to 6
    m("SJN", 3, "J12", "Nissan", "Qashqai", "J12", 0, 0),
    m("SJN", 3, "F16", "Nissan", "Juke", "F16", 0, 0),
    m("SJN", 3, "ZE2", "Nissan", "Leaf", "ZE2", 0, 0),
    m("JN1", 3, "T33", "Nissan", "X-Trail", "T33", 0, 0),
    m("JN1", 3, "FE0", "Nissan", "Ariya", "FE0", 0, 0),
    m("VNV", 3, "K14", "Nissan", "Micra", "K14", 0, 0),
    m("VNV", 3, "K15", "Nissan", "Micra", "K15", 0, 0),
    // Peugeot, Citroën, DS and Opel since Stellantis, positions 4 and 5
    m("VF3 VR3", 3, "KM", "Peugeot", "1007", "I", 0, 0),
    m("VF3 VR3", 3, "1A 1C", "Peugeot", "106", "I", 0, 0),
    m("VF3 VR3", 3, "PM PN", "Peugeot", "107", "I", 0, 0),
    m("VF3 VR3", 3, "PA PS", "Peugeot", "108", "I", 0, 0),
    m("VF3 VR3", 3, "CU", "Peugeot", "2008", "I", 0, 0),
    m("VF3 VR3", 3, "UD UK US", "Peugeot", "2008", "II", 0, 0),
    m("VF3 VR3", 3, "2A 2C 2D 2E 2H 2J 2K 2L 2M", "Peugeot", "206", "I", 0, 0),
    m("VF3 VR3", 3, "WA WB WC WE WM WU", "Peugeot", "207", "I", 0, 0),
    m("VF3 VR3", 3, "CA CC", "Peugeot", "208", "I", 0, 0),
    m("VF3 VR3", 3, "UB UH UP", "Peugeot", "208", "II", 0, 0),
    m("VF3 VR3", 3, "0U HU", "Peugeot", "3008", "I", 0, 0),
    m("VF3 VR3", 3, "M4 MC MJ MR", "Peugeot", "3008", "II", 0, 0),
    m("VF3 VR3", 3, "KA KB KC", "Peugeot", "3008", "III", 0, 0),
    m("VF3 VR3", 3, "7A 7B 7C 7D 7E", "Peugeot", "306", "I", 0, 0),
    m("VF3 VR3", 3, "3A 3B 3C 3E 3H", "Peugeot", "307", "I", 0, 0),
    m("VF3 VR3", 3, "4A 4B 4C 4E 4H", "Peugeot", "308", "I", 0, 0),
    m("VF3 VR3", 3, "L3 L4 L9 LB LC LH LJ LP LR", "Peugeot", "308", "II", 0, 0),
    m("VF3 VR3", 3, "F3 F4 FB FC FM FN FP FR", "Peugeot", "308", "III", 0, 0),
    m("VF3 VR3", 3, "VU VV", "Peugeot", "4007", "I", 0, 0),
    m("VF3 VR3", 3, "8B 8C 8E 8F", "Peugeot", "406", "I", 0, 0),
    m("VF3 VR3", 3, "6D 6E 6J", "Peugeot", "407", "I", 0, 0),
    m("VF3 VR3", 3, "F3 FM FP", "Peugeot", "408", "I", 0, 0),
    m("VF3 VR3", 3, "0A 0E", "Peugeot", "5008", "I", 0, 0),
    m("VF3 VR3", 3, "M4 MC MJ MR", "Peugeot", "5008", "II", 0, 0),
    m("VF3 VR3", 3, "KA KB KC", "Peugeot", "5008", "III", 0, 0),
    m("VF3 VR3", 3, "8D 8E 8U", "Peugeot", "508", "I", 2010, 0),
    m("VF3 VR3", 3, "F3 F4 FB FC FH FJ FP FR", "Peugeot", "508", "II", 0, 0),
    m("VF3 VR3", 3, "9D 9U", "Peugeot", "607", "I", 0, 0),
    m("VF3", 3, "EA EB", "Peugeot", "807", "I", 0, 0),
    m("VF3 VR3", 3, "AA AJ", "Peugeot", "Bipper", "I", 0, 0),
    m("VF3 VR3", 3, "YA YB YC YD YE YF", "Peugeot", "Boxer", "II", 0, 0),
    m("VF3 VR3", 3, "G9 XB XC XD XS XT XU XV", "Peugeot", "Expert", "II", 0, 0),
    m("VF3 VR3", 3, "V1 VA VB VE VF VJ VL VP VS VT VZ", "Peugeot", "Expert", "III", 0, 0),
    m("VF3 VR3", 3, "5F GB GJ", "Peugeot", "Partner", "I", 0, 0),
    m("VF3 VR3", 3, "7F 7J 7L 7R 7S B9", "Peugeot", "Partner", "II", 0, 0),
    m("VF3 VR3", 3, "7A 7B 7C 7D 7E", "Peugeot", "Partner", "II", 2010, 0),
    m("VF3 VR3", 3, "EC ED EF EH EM EN ER EU EZ", "Peugeot", "Partner", "III", 0, 0),
    m("VR3", 3, "EA", "Peugeot", "Partner", "III", 0, 0),
    m("VF3 VR3", 3, "4J", "Peugeot", "RCZ", "I", 0, 0),
    m("VF3 VR3", 3, "1N", "Peugeot", "iOn", "I", 0, 0),
    m("VF7 VR1", 3, "SA SB", "DS", "DS 3", "I", 0, 0),
    m("VF7 VR1", 3, "UC UJ UR", "DS", "DS 3 Crossback", "I", 0, 0),
    m("VF7 VR1", 3, "NX", "DS", "DS 4", "I", 0, 0),
    m("VF7 VR1", 3, "F4 FR", "DS", "DS 4", "II", 0, 0),
    m("VF7 VR1", 3, "KF", "DS", "DS 5", "I", 0, 0),
    m("VF7 VR1", 3, "J4 JC JJ JR", "DS", "DS 7", "I", 0, 0),
    m("VR1", 3, "X2", "DS", "DS 9", "I", 0, 0),
    m("VF7 VR7", 3, "GB GC GJ M4 MF", "Citroën", "Berlingo", "I", 0, 0),
    m("VF7 VR7", 3, "7A 7B 7C 7D 7E 7F 7J 7L 7R 7S B9", "Citroën", "Berlingo", "II", 0, 0),
    m("VF7 VR7", 3, "EC ED EF EH EM EN ER EU EZ", "Citroën", "Berlingo", "III", 0, 0),
    m("VR7", 3, "EA", "Citroën", "Berlingo", "III", 0, 0),
    m("VF7 VR7", 3, "VU VV", "Citroën", "C-Crosser", "I", 0, 0),
    m("VF7 VR7", 3, "1N", "Citroën", "C-Zero", "I", 0, 0),
    m("VF7 VR7", 3, "PM PN", "Citroën", "C1", "I", 0, 0),
    m("VF7 VR7", 3, "PA PS", "Citroën", "C1", "II", 0, 0),
    m("VF7 VR7", 3, "JM", "Citroën", "C2", "I", 0, 0),
    m("VF7 VR7", 3, "FC FL", "Citroën", "C3", "I", 0, 0),
    m("VF7 VR7", 3, "SC", "Citroën", "C3", "II", 0, 0),
    m("VF7 VR7", 3, "SW SX", "Citroën", "C3", "III", 0, 0),
    m("VF7 VR7", 3, "CB CC CJ", "Citroën", "C3", "IV", 0, 0),
    m("VF7 VR7", 3, "HB", "Citroën", "C3 Pluriel", "I", 0, 0),
    m("VF7 VR7", 3, "SH", "Citroën", "C3 Picasso", "I", 0, 0),
    m("VF7 VR7", 3, "BU", "Citroën", "C4 Aircross", "I", 0, 0),
    m("VF7 VR7", 3, "DD", "Citroën", "C-Elysée", "I", 0, 0),
    m("VF3 VR3", 3, "DD", "Peugeot", "301", "I", 0, 0),
    m("VF7 VR7", 3, "2C 2R", "Citroën", "C3 Aircross", "I", 0, 0),
    m("VF7 VR7", 3, "CG CP", "Citroën", "C3 Aircross", "II", 0, 0),
    m("VF7 VR7", 3, "LA LC", "Citroën", "C4", "I", 0, 0),
    m("VF7", 3, "NC", "Citroën", "C4", "II", 0, 0),
    m("VF7 VR7", 3, "BA BB BC BD", "Citroën", "C4", "III", 0, 0),
    m("VF7 VR7", 3, "0B 0P", "Citroën", "C4 Cactus", "I", 0, 0),
    m("VF7 VR7", 3, "UA UD UE", "Citroën", "C4 Picasso", "I", 0, 0),
    m("VF7 VR7", 3, "3A 3D 3E", "Citroën", "C4 Picasso", "II", 0, 0),
    m("VF7 VR7", 3, "BD BF", "Citroën", "C4 X", "I", 0, 0),
    m("VF7 VR7", 3, "DC DE RC RE", "Citroën", "C5", "I", 0, 0),
    m("VF7 VR7", 3, "RD RW", "Citroën", "C5", "II", 0, 0),
    m("VF7 VR7", 3, "A4 AC AR", "Citroën", "C5 Aircross", "I", 0, 0),
    m("VR7", 3, "AJ", "Citroën", "C5 Aircross", "I", 0, 0),
    m("VF7 VR7", 3, "KA KB KC", "Citroën", "C5 Aircross", "II", 0, 0),
    m("VR7", 3, "NC ND", "Citroën", "C5 X", "I", 0, 0),
    m("VF7 VR7", 3, "TD", "Citroën", "C6", "I", 0, 0),
    m("VF7", 3, "EA EB", "Citroën", "C8", "I", 0, 0),
    m("VF7 VR7", 3, "YA YB YC YD YF", "Citroën", "Jumper", "II", 0, 0),
    m("VF7 VR7", 3, "G9 XC XD XS XT XU XV", "Citroën", "Jumpy", "II", 0, 0),
    // BX of 1982 to 1994: digits and the letters of 2016 on.
    m("VF7 VR7", 3, "XB", "Citroën", "Jumpy", "II", 2010, 2015),
    m("VF7", 3, "XB", "Citroën", "BX", "I", 0, 0),
    m("VF7 VR7", 3, "V1 VA VB VE VF VJ VL VP VS VT VZ", "Citroën", "Jumpy", "III", 0, 0),
    m("VF7", 3, "AA AJ", "Citroën", "Nemo", "I", 0, 0),
    m("VF7 VR7", 3, "S0 S1 S6", "Citroën", "Saxo", "I", 0, 0),
    m("VF7 VR7", 3, "X1 X2 X7", "Citroën", "Xantia", "I", 0, 0),
    m("VF7 VR7", 3, "N0 N1 N2 N6", "Citroën", "Xsara", "I", 0, 0),
    m("VF7", 3, "N2", "Citroën", "ZX", "I", 0, 0),
    m("VF7", 3, "MA", "Citroën", "CX", "I", 0, 0),
    m("VF7", 3, "Y3 Y4", "Citroën", "XM", "I", 0, 0),
    m("VF7", 3, "ZA", "Citroën", "AX", "I", 0, 0),
    m("VF7", 3, "ZA ZC", "Citroën", "Jumper", "I", 0, 0),
    m("VF7", 3, "AZ", "Citroën", "2CV", "I", 0, 0),
    m("VF3", 3, "20 74", "Peugeot", "205", "I", 0, 0),
    m("VF3", 3, "58", "Peugeot", "305", "I", 0, 0),
    m("VF3", 3, "10", "Peugeot", "309", "I", 0, 0),
    m("VF3", 3, "15", "Peugeot", "405", "I", 0, 0),
    m("VF3", 3, "55", "Peugeot", "505", "I", 0, 0),
    m("VF3", 3, "6B", "Peugeot", "605", "I", 0, 0),
    m("VF3", 3, "23 ZA ZB ZC", "Peugeot", "Boxer", "I", 0, 0),
    m("VF3", 3, "BU", "Peugeot", "4008", "I", 0, 0),
    m("VR1", 3, "KD", "DS", "N°8", "I", 0, 0),
    m("VF7 VR7", 3, "CH", "Citroën", "Xsara Picasso", "I", 0, 0),
    m("VXK VXE", 3, "F3 F4 FB FC FM FN FP FR", "Opel", "Astra", "L", 0, 0),
    m("VXK VXE", 3, "EA EC ED EF EH EM EN ER EU EZ", "Opel", "Combo", "E", 0, 0),
    m("VXK VXE", 3, "UB UH UP", "Opel", "Corsa", "F", 0, 0),
    m("VXK VXE", 3, "CM CS", "Opel", "Frontera", "I", 0, 0),
    m("VXK VXE", 3, "Z4 ZC ZJ ZR", "Opel", "Grandland", "I", 0, 0),
    m("VXK VXE", 3, "KA KB KC", "Opel", "Grandland", "II", 0, 0),
    m("VXK VXE", 3, "UD UK US", "Opel", "Mokka", "B", 0, 0),
    m("VXK VXE", 3, "YA YB YC YD YE", "Opel", "Movano", "C", 0, 0),
    m("VXK VXE", 3, "V1 V9 VA VB VE VF VJ VL VP VS VT VZ", "Opel", "Vivaro", "C", 0, 0),
    m("VXK VXE", 3, "VA VE VS VZ", "Opel", "Zafira Life", "I", 0, 0),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_leads_to_the_catalog() {
        for r in VIN_MODELS {
            assert!(r.wmi.split(' ').all(|w| w.len() == 3), "{}", r.wmi);
            assert!(
                catalog::all().iter().any(|g| g.brand == r.brand
                    && g.model == r.model
                    && (r.generation.is_empty() || g.generation == r.generation)),
                "{} {} {}",
                r.brand,
                r.model,
                r.generation
            );
            for w in r.wmi.split(' ') {
                assert!(crate::vin::find_wmi(w).is_some(), "{w} is no known maker");
            }
        }
    }
}
