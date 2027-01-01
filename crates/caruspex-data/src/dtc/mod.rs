//! Decode trouble codes and translate them into plain language.
//!
//! The database knows the generic SAE J2012 / ISO 15031-6 codes, which mean
//! the same on every car, and the manufacturer-specific codes of the big
//! brand families. P1xxx codes in particular mean different things per
//! manufacturer, so a lookup takes the brand into account when it is known.
//! For the common faults there is plain-language help: may I keep driving,
//! the usual causes, what a non-mechanic can check and a rough cost class.
//!
//! All texts come out in the active language (see `caruspex_i18n`).

pub mod help;
pub mod part;
pub mod tables;
mod unknown;

#[cfg(test)]
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::OnceLock;

use caruspex_i18n::l;
use caruspex_i18n::{Language, with_language};
#[cfg(test)]
use caruspex_i18n::{Text, language};

use crate::ecu_addresses::EcuKind;
use crate::severity::Severity;
use crate::vag_faults;
pub use help::FaultUnit;
use help::{FaultKind, help_for, help_without_part, kind_of_failure_type, kind_of_text, look_up};
pub use part::{FaultPart, PART_KINDS, PartKind};
use tables::{Detail, Family, NO_DETAIL, RangeRule, Record};

/// The text with the family's note about model lines, if the code has one:
/// what it means on other cars, or the only cars its meaning was read for.
fn with_model_lines(text: String, family: &Family, code: &str) -> String {
    if let Some(v) = family.variants.iter().find(|v| v.code == code) {
        return format!("{text} ({})", v.note.get());
    }
    match family
        .scopes
        .iter()
        .find(|s| s.first <= code && code <= s.last)
    {
        Some(s) => format!("{text} ({}: {})", l("belegt für", "documented for"), s.cars),
        None => text,
    }
}

/// The area of the car a code belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum DtcSystem {
    #[default]
    Unknown,
    /// Mixture, fuel trim, fuel pressure and pump.
    FuelAir,
    /// Air flow, manifold pressure, intake temperature, intake flaps.
    AirIntake,
    /// Throttle body and accelerator pedal.
    Throttle,
    /// Misfire, coils, knock, crankshaft position.
    Ignition,
    /// Camshaft timing, cam sensors, cylinder deactivation.
    ValveTiming,
    /// Injectors and injection pump.
    Injection,
    /// Turbo and boost control.
    Turbo,
    /// Coolant, thermostat, fans.
    Cooling,
    /// Oil pressure and oil temperature.
    Lubrication,
    /// Oxygen sensors, catalytic converter, exhaust temperature.
    Exhaust,
    /// Exhaust gas recirculation and secondary air.
    Egr,
    /// Fuel vapour system (EVAP).
    Evap,
    /// Particulate filter, AdBlue/SCR, NOx, glow plugs.
    DieselAftertreatment,
    /// Battery and alternator.
    Charging,
    /// Control unit, idle, speed signal, cruise control.
    EngineControl,
    /// Gearbox and clutch.
    Transmission,
    /// Hybrid and electric drive.
    Hybrid,
    /// Data bus and lost communication.
    Network,
    /// Brakes, ABS, stability control.
    Brakes,
    Steering,
    Chassis,
    /// Airbags and seat belt pretensioners.
    Airbag,
    /// Body and comfort electronics.
    Body,
    Immobilizer,
    /// Air conditioning and heating.
    Climate,
}

/// Name of the area in the active language.
pub fn dtc_system_name(system: DtcSystem) -> &'static str {
    match system {
        DtcSystem::Unknown => l("Allgemein", "General"),
        DtcSystem::FuelAir => l("Gemischbildung und Kraftstoff", "Fuel and mixture"),
        DtcSystem::AirIntake => l("Luftansaugung", "Air intake"),
        DtcSystem::Throttle => l(
            "Drosselklappe und Fahrpedal",
            "Throttle and accelerator pedal",
        ),
        DtcSystem::Ignition => l("Zündung und Verbrennung", "Ignition and combustion"),
        DtcSystem::ValveTiming => l("Steuerzeiten und Nockenwelle", "Valve timing and camshaft"),
        DtcSystem::Injection => l("Einspritzung", "Fuel injection"),
        DtcSystem::Turbo => l("Turbolader und Ladedruck", "Turbocharger and boost"),
        DtcSystem::Cooling => l("Kühlung", "Cooling"),
        DtcSystem::Lubrication => l("Motoröl und Schmierung", "Engine oil and lubrication"),
        DtcSystem::Exhaust => l(
            "Abgas: Lambdasonden und Katalysator",
            "Exhaust: oxygen sensors and catalytic converter",
        ),
        DtcSystem::Egr => l("Abgasrückführung und Sekundärluft", "EGR and secondary air"),
        DtcSystem::Evap => l("Tankentlüftung", "Fuel vapour system (EVAP)"),
        DtcSystem::DieselAftertreatment => l(
            "Diesel: Partikelfilter, AdBlue, Glühanlage",
            "Diesel: particulate filter, AdBlue, glow plugs",
        ),
        DtcSystem::Charging => l("Batterie und Lichtmaschine", "Battery and charging"),
        DtcSystem::EngineControl => l("Motorsteuerung", "Engine control"),
        DtcSystem::Transmission => l("Getriebe und Kupplung", "Transmission and clutch"),
        DtcSystem::Hybrid => l("Hybrid- und Elektroantrieb", "Hybrid and electric drive"),
        DtcSystem::Network => l("Datenbus und Vernetzung", "Data bus and networking"),
        DtcSystem::Brakes => l("Bremsen, ABS und ESP", "Brakes, ABS and stability control"),
        DtcSystem::Steering => l("Lenkung", "Steering"),
        DtcSystem::Chassis => l("Fahrwerk", "Chassis"),
        DtcSystem::Airbag => l(
            "Airbag und Gurtstraffer",
            "Airbags and seat belt pretensioners",
        ),
        DtcSystem::Body => l("Karosserie und Komfort", "Body and comfort"),
        DtcSystem::Immobilizer => l("Wegfahrsperre", "Immobilizer"),
        DtcSystem::Climate => l("Klimaanlage und Heizung", "Air conditioning and heating"),
    }
}

/// Rough repair cost including parts and labour at a workshop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum CostClass {
    /// The likely causes are too far apart to say.
    #[default]
    Unknown,
    /// Below about 200 Euro.
    Cheap,
    /// About 200 to 800 Euro.
    Medium,
    /// Above about 800 Euro.
    Expensive,
}

/// "günstig" / "cheap" and so on, empty for Unknown.
pub fn cost_class_label(cost: CostClass) -> &'static str {
    match cost {
        CostClass::Cheap => l("günstig", "cheap"),
        CostClass::Medium => l("mittel", "moderate"),
        CostClass::Expensive => l("teuer", "expensive"),
        CostClass::Unknown => "",
    }
}

/// One sentence with the rough price band, empty for Unknown.
pub fn cost_class_hint(cost: CostClass) -> &'static str {
    match cost {
        CostClass::Cheap => l(
            "Reparatur in der Werkstatt grob unter 200 Euro",
            "Workshop repair roughly below 200 euros",
        ),
        CostClass::Medium => l(
            "Reparatur in der Werkstatt grob 200 bis 800 Euro",
            "Workshop repair roughly 200 to 800 euros",
        ),
        CostClass::Expensive => l(
            "Reparatur in der Werkstatt grob über 800 Euro",
            "Workshop repair roughly above 800 euros",
        ),
        CostClass::Unknown => "",
    }
}

/// Brakes and steering. The chassis belongs to them: ABS valves, the brake
/// booster and every C code without a meaning of its own are filed there.
pub fn is_brakes_or_steering(system: DtcSystem) -> bool {
    matches!(
        system,
        DtcSystem::Brakes | DtcSystem::Steering | DtcSystem::Chassis
    )
}

/// When a car must not be driven on, whatever its brake or steering code says.
pub fn brake_stop_signs() -> &'static str {
    l(
        "Zieht das Auto schief, ist das Bremspedal weich oder die Lenkung schwer, nicht \
         weiterfahren.",
        "If the car pulls to one side, the brake pedal is soft or the steering is heavy, do \
         not drive on.",
    )
}

/// What to say about driving with a fault on a part that safety depends on:
/// a code cannot tell that the brakes still work, so nobody may promise it.
/// `soon` is the step of the fault (`Severity::look_soon`). `None` for the
/// other parts, and where the general advice is right (stop, or no fault).
pub fn safety_advice(system: DtcSystem, severity: Severity, soon: bool) -> Option<String> {
    if matches!(severity, Severity::Critical | Severity::Info) {
        return None;
    }
    if is_brakes_or_steering(system) {
        let first = if soon {
            l(
                "Vorsichtig fahren und bald prüfen lassen.",
                "Drive carefully and have it checked soon.",
            )
        } else {
            l(
                "Kann warten, solange sich Bremse und Lenkung normal anfühlen.",
                "This can wait as long as the brakes and the steering feel normal.",
            )
        };
        return Some(format!("{first} {}", brake_stop_signs()));
    }
    (system == DtcSystem::Airbag && soon).then(|| {
        l(
            "Das Auto fährt, aber ein Airbag oder Gurtstraffer löst bei einem Unfall \
             vielleicht nicht aus. Bald prüfen lassen.",
            "The car drives, but an airbag or seat belt pretensioner may not work in a \
             crash. Have it checked soon.",
        )
        .to_string()
    })
}

/// What a check says about driving with this fault, where its general
/// sentence ("You can keep driving") would be wrong: safety parts, and
/// misfires, whose own advice names the flashing lamp. `soon` as in
/// [`safety_advice`].
pub fn driving_advice(info: &DtcInfo, soon: bool) -> Option<String> {
    if is_misfire(&info.code) {
        return Some(info.advice.clone());
    }
    safety_advice(info.system, info.severity, soon)
}

/// P0300 to P0314 and P0316. P0315 is about learning the crankshaft.
pub fn is_misfire(code: &str) -> bool {
    code.strip_prefix("P03")
        .and_then(|n| n.parse::<u8>().ok())
        .is_some_and(|n| n <= 14 || n == 16)
}

/// General "may I keep driving?" advice for a code that has no specific
/// advice of its own, by its weight and the part it is about.
fn general_advice(severity: Severity, system: DtcSystem) -> String {
    let general = severity_advice(severity);
    if severity == Severity::High && is_brakes_or_steering(system) {
        // Already careful, and in days instead of weeks.
        return format!("{general} {}", brake_stop_signs());
    }
    safety_advice(system, severity, severity.look_soon(true)).unwrap_or_else(|| general.to_string())
}

fn severity_advice(severity: Severity) -> &'static str {
    match severity {
        Severity::Info => l(
            "Kein Fehler im eigentlichen Sinn, Weiterfahren ist in Ordnung.",
            "Not a fault as such, it is fine to keep driving.",
        ),
        Severity::Low => l(
            "Weiterfahren ist in Ordnung. Bei Gelegenheit prüfen lassen.",
            "It is fine to keep driving. Have it checked when convenient.",
        ),
        Severity::Medium => l(
            "Weiterfahren ist möglich, aber bald in die Werkstatt: Verbrauch, Abgaswerte \
             oder Komfort können leiden.",
            "You can keep driving, but go to a workshop soon: consumption, emissions or \
             comfort may suffer.",
        ),
        Severity::High => l(
            "Nur noch behutsam und auf kurzen Strecken fahren und in den nächsten Tagen \
             prüfen lassen, sonst können Folgeschäden entstehen.",
            "Drive gently and only short distances, and have it checked within the next \
             few days, otherwise further damage can follow.",
        ),
        Severity::Critical => l(
            "Nicht weiterfahren. Anhalten, sobald es sicher geht, Motor abstellen und \
             Hilfe holen.",
            "Do not drive on. Stop as soon as it is safe, switch off the engine and get \
             help.",
        ),
    }
}

/// Everything the database knows about one code, in the active language.
#[derive(Clone, Debug, PartialEq)]
pub struct DtcInfo {
    /// Normalised, for example "P0301".
    pub code: String,
    /// Description, or the group meaning when not known.
    pub text: String,
    pub severity: Severity,
    pub system: DtcSystem,
    /// `dtc_system_name(system)`.
    pub system_name: String,
    /// May I keep driving?
    pub advice: String,
    /// Most likely first; empty when not known.
    pub causes: Vec<String>,
    /// Things a non-mechanic can look at.
    pub checks: Vec<String>,
    pub cost_class: CostClass,
    /// The code lies in a manufacturer range.
    pub manufacturer_specific: bool,
    /// The exact code is in the database.
    pub known: bool,
    /// Only one source defines the meaning; see `source_note()`.
    pub single_source: bool,
    /// No source for the meaning was found; see `source_note()`.
    pub unconfirmed: bool,
    /// Causes and checks come from the database.
    pub has_details: bool,
    /// Causes and checks are those of this kind of fault (a short circuit,
    /// no communication), not of this very code; see [`help`].
    pub from_kind: bool,
    pub throttle_related: bool,
    /// Brand family that supplied the meaning, empty for SAE.
    pub family: String,
    /// "Ford", "Toyota/Lexus", ...
    pub family_label: String,
}

impl Default for DtcInfo {
    fn default() -> Self {
        Self {
            code: String::new(),
            text: String::new(),
            severity: Severity::Medium,
            system: DtcSystem::Unknown,
            system_name: String::new(),
            advice: String::new(),
            causes: Vec::new(),
            checks: Vec::new(),
            cost_class: CostClass::Unknown,
            manufacturer_specific: false,
            known: false,
            single_source: false,
            unconfirmed: false,
            has_details: false,
            from_kind: false,
            throttle_related: false,
            family: String::new(),
            family_label: String::new(),
        }
    }
}

impl DtcInfo {
    /// Short note for the meaning of a code that only one source defines,
    /// or that no source was found for, shown next to the text in the app
    /// and in the reports. Empty otherwise.
    pub fn source_note(&self) -> &'static str {
        source_note_for(self.single_source, self.unconfirmed)
    }

    /// Says that the causes belong to the kind of fault, not to this code.
    /// Empty where they are the code's own.
    pub fn causes_note(&self) -> &'static str {
        if self.from_kind {
            causes_note_text()
        } else {
            ""
        }
    }
}

/// `info` for a car with a diesel engine: without the causes and checks that
/// speak of spark plugs and ignition coils, which it does not have. `info` is
/// the lookup of the same `code`, `brand` and `unit` in the active language.
pub fn for_diesel(mut info: DtcInfo, code: &str, brand: &str, unit: FaultUnit) -> DtcInfo {
    let english = with_language(Language::English, || lookup_fault(code, brand, unit));
    let keep = |shown: &mut Vec<String>, english: &[String]| {
        if shown.len() != english.len() {
            return;
        }
        let mut lines = english.iter().map(|line| {
            let line = line.to_lowercase();
            !line.contains("spark plug") && !line.contains("ignition coil")
        });
        shown.retain(|_| lines.next().unwrap_or(true));
    };
    // A fault of the ignition itself keeps its own causes.
    if english.system != DtcSystem::Ignition || english.text.to_lowercase().contains("misfire") {
        keep(&mut info.causes, &english.causes);
        keep(&mut info.checks, &english.checks);
    }
    info
}

/// The note for causes by the kind of fault, in the active language.
pub fn causes_note_text() -> &'static str {
    l(
        "Das sind die üblichen Ursachen für diese Art von Fehler, nicht für genau diesen Code.",
        "These are the usual causes for this kind of fault, not for this very code.",
    )
}

/// The note for one source, in the active language.
pub fn source_note_text() -> &'static str {
    l("Bedeutung aus einer Quelle", "Meaning from one source")
}

/// The note for a meaning without any source found, in the active language.
pub fn unconfirmed_note_text() -> &'static str {
    l(
        "Unbestätigt: keine Quelle gefunden",
        "Unconfirmed: no source found",
    )
}

/// The note that belongs to the two flags, empty when there are two sources.
pub fn source_note_for(single_source: bool, unconfirmed: bool) -> &'static str {
    if unconfirmed {
        unconfirmed_note_text()
    } else if single_source {
        source_note_text()
    } else {
        ""
    }
}

/// One line of the offline lexicon.
#[derive(Clone, Debug, PartialEq)]
pub struct DtcLexiconEntry {
    pub code: String,
    /// Empty for the generic SAE codes.
    pub family: String,
    /// "SAE/ISO (alle Marken)" or the brand family.
    pub family_label: String,
    pub text: String,
    pub severity: Severity,
    pub system: DtcSystem,
    /// Only one source defines the meaning.
    pub single_source: bool,
    /// No source for the meaning was found.
    pub unconfirmed: bool,
}

const SYSTEM_LETTERS: [char; 4] = ['P', 'C', 'B', 'U'];

fn generic_for(letter: char) -> &'static [Record] {
    match letter {
        'P' => tables::generic_powertrain(),
        'C' => tables::generic_chassis(),
        'B' => tables::generic_body(),
        'U' => tables::generic_network(),
        _ => &[],
    }
}

/// The tables are sorted by code, so a binary search finds an entry.
fn find_record(table: &'static [Record], code: &str) -> Option<&'static Record> {
    table
        .binary_search_by(|r| r.code.cmp(code))
        .ok()
        .map(|i| &table[i])
}

fn normalize_code(raw: &str) -> String {
    let code: String = raw
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t'..='\r'))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    // BMW's six digit numbers are often written "0x480A10".
    match code.strip_prefix("0X") {
        Some(number) => number.to_string(),
        None => code,
    }
}

fn is_valid_code(code: &str) -> bool {
    let b = code.as_bytes();
    if b.len() != 5 {
        return false;
    }
    if !matches!(b[0], b'P' | b'C' | b'B' | b'U') {
        return false;
    }
    if !(b'0'..=b'3').contains(&b[1]) {
        return false;
    }
    b[2..].iter().all(|c| c.is_ascii_hexdigit())
}

/// The key of the family whose control units use six digit numbers.
const BMW_FAMILY: &str = "BMW";

/// Control units of newer BMW and Mini report six hex digits ("480A10")
/// instead of a P, C, B or U code.
fn is_bmw_number(code: &str) -> bool {
    code.len() == 6 && code.bytes().all(|c| c.is_ascii_hexdigit())
}

/// The older E series reports two or four hex digits on the K-line ("0x2A82").
fn is_short_bmw_number(code: &str) -> bool {
    matches!(code.len(), 2 | 4) && code.bytes().all(|c| c.is_ascii_hexdigit())
}

fn code_number(code: &str) -> i32 {
    i32::from_str_radix(&code[1..], 16).unwrap_or(0)
}

/// SAE leaves P1, P30 to P33 and the 1 and 2 blocks of C, B and U to the
/// manufacturers.
fn is_manufacturer_range(code: &str) -> bool {
    let b = code.as_bytes();
    let second = b[1];
    if b[0] == b'P' {
        if second == b'1' {
            return true;
        }
        if second == b'3' {
            return (b'0'..=b'3').contains(&b[2]);
        }
        return false;
    }
    second == b'1' || second == b'2'
}

fn find_rule(code: &str) -> Option<&'static RangeRule> {
    let number = code_number(code);
    let letter = code.as_bytes()[0] as char;
    tables::range_rules()
        .iter()
        .find(|r| r.letter == letter && number >= r.lo && number <= r.hi)
}

/// Folds the accented Latin letters that occur in brand names (Škoda,
/// Citroën) to plain ASCII. Two-byte UTF-8 sequences only; anything else
/// is dropped, like in `normalize_brand()` of the generator.
fn fold_latin(lead: u8, trail: u8) -> Option<char> {
    if lead == 0xC3 {
        if trail == 0x9F {
            return None; // sharp s has no plain form here
        }
        let x = trail | 0x20; // upper case to lower case
        return match x {
            0xA0..=0xA5 => Some('a'),
            0xA7 => Some('c'),
            0xA8..=0xAB => Some('e'),
            0xAC..=0xAF => Some('i'),
            0xB1 => Some('n'),
            0xB2..=0xB6 => Some('o'),
            0xB9..=0xBC => Some('u'),
            _ if x == 0xBD || trail == 0xBF => Some('y'),
            _ => None,
        };
    }
    if lead == 0xC4 && (trail == 0x8C || trail == 0x8D) {
        return Some('c');
    }
    if lead == 0xC5 {
        if trail == 0xA0 || trail == 0xA1 {
            return Some('s');
        }
        if trail == 0xBD || trail == 0xBE {
            return Some('z');
        }
    }
    None
}

/// "Mercedes-Benz" -> "mercedesbenz", "Škoda" -> "skoda".
pub(crate) fn normalize_brand(brand: &str) -> String {
    let mut out = String::new();
    let mut buf = [0u8; 4];
    for ch in brand.chars() {
        if ch.is_ascii() {
            if ch.is_ascii_alphanumeric() {
                out.push(ch.to_ascii_lowercase());
            }
            continue;
        }
        let bytes = ch.encode_utf8(&mut buf).as_bytes();
        if bytes.len() == 2 {
            out.extend(fold_latin(bytes[0], bytes[1]));
        }
    }
    out
}

fn family_by_key(key: &str) -> Option<&'static Family> {
    if key.is_empty() {
        return None;
    }
    tables::families().iter().find(|f| f.key == key)
}

/// Truck makers that share only the name with the car brand. Their control
/// units and codes are others, and no source names them.
const TRUCK_MAKERS: &[&str] = &["renaulttrucks", "volvotrucks"];

/// Exact match on a family key or brand name first. Failing that, the
/// longest brand name the input starts with, so "VW Nutzfahrzeuge" and
/// "Mini Cooper" find their family too.
fn family_for_brand(brand: &str) -> Option<&'static Family> {
    let name = normalize_brand(brand);
    if name.is_empty() || TRUCK_MAKERS.contains(&name.as_str()) {
        return None;
    }
    let mut best: Option<&'static Family> = None;
    let mut best_length = 0;
    for f in tables::families() {
        if name == normalize_brand(f.key) {
            return Some(f);
        }
        for alias in f.brands.split('|') {
            if name == alias {
                return Some(f);
            }
            if alias.len() >= 3 && alias.len() > best_length && name.starts_with(alias) {
                best = Some(f);
                best_length = alias.len();
            }
        }
    }
    best
}

fn split_lines(text: &str) -> Vec<String> {
    text.split('\n')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Five digits: a fault number of an older VW, Audi, Seat or Skoda. No code
/// of SAE looks like that.
fn vag_number(code: &str) -> Option<i32> {
    (code.len() == 5 && code.bytes().all(|b| b.is_ascii_digit()))
        .then(|| code.parse().ok())
        .flatten()
}

/// The lookup behind every public function. `family` may be `None`. With
/// `label_family` the fallback text of a manufacturer code names the family.
fn lookup(
    raw: &str,
    family: Option<&'static Family>,
    label_family: bool,
    unit: FaultUnit,
) -> DtcInfo {
    let mut info = DtcInfo {
        code: normalize_code(raw),
        ..DtcInfo::default()
    };
    info.system_name = dtc_system_name(DtcSystem::Unknown).to_string();
    if let Some(family) = family
        && family.key == BMW_FAMILY
        && (is_bmw_number(&info.code) || is_short_bmw_number(&info.code))
    {
        return lookup_bmw_number(info, family, unit);
    }
    // A code typed with its failure type byte, the way bulletins and UDS
    // tools write it ("P1B0F-00", "P1B0F:1A", "C160449"): the meaning
    // belongs to the five characters in front.
    let mut failure_byte = None;
    if let Some((short, byte)) = split_failure_byte(&info.code) {
        info.code = short;
        failure_byte = Some(byte);
    }
    let failed = failure_byte.and_then(kind_of_failure_type);
    if unit.vag_address >= 0 || family.is_some_and(|f| f.key == "VAG") {
        // "00955-008": the last three digits have no text.
        let head = info.code.split('-').next().unwrap_or_default();
        if let Some(number) = vag_number(head) {
            let p_code = vag_faults::vag_code_to_p_code(number);
            info.code = if p_code.is_empty() {
                head.to_string()
            } else {
                p_code
            };
            if info.code.starts_with(|c: char| c.is_ascii_digit()) {
                return lookup_vag_number(info, number, unit);
            }
        }
    }
    if !is_valid_code(&info.code) {
        info.text = l("unbekannter Code", "unknown code").to_string();
        info.advice = l(
            "Das ist kein gültiger Fehlercode.",
            "This is not a valid trouble code.",
        )
        .to_string();
        return info;
    }
    info.manufacturer_specific = is_manufacturer_range(&info.code);

    let mut record = None;
    if let Some(family) = family {
        record = find_record(family.records, &info.code);
        if record.is_some() {
            info.family = family.key.to_string();
            info.family_label = family.label.get().to_string();
        }
    }
    let letter = info.code.as_bytes()[0] as char;
    if record.is_none() {
        record = find_record(generic_for(letter), &info.code);
    }
    let rule = find_rule(&info.code);

    let mut detail = NO_DETAIL;
    if let Some(record) = record {
        info.known = true;
        info.single_source = record.single_source;
        info.unconfirmed = record.unconfirmed;
        info.text = record.text();
        if let Some(family) = family
            && !info.family.is_empty()
        {
            info.text = with_model_lines(info.text, family, &info.code);
        }
        info.severity = record.severity;
        info.system = record.system;
        info.throttle_related = record.throttle;
        detail = record.detail;
    } else {
        // The unit that reported it says more about the place than the number,
        // except for a silent bus and for the engine, whose ranges are finer.
        let own = unit.system();
        let mut area = rule.filter(|r| r.system != DtcSystem::Unknown);
        if let Some(rule) = rule {
            info.severity = rule.severity;
            info.system = rule.system;
            // Only a code without a description borrows the help of its range
            // (airbags, lost communication and the like). A described code
            // without help has none on purpose: the main relay does not
            // explain a wrong VIN.
            detail = rule.detail;
        }
        if own != DtcSystem::Unknown
            && own != info.system
            && letter != 'U'
            && (own != DtcSystem::EngineControl || info.system == DtcSystem::Unknown)
        {
            // How urgent the range is says nothing about another area.
            if own != DtcSystem::Hybrid {
                info.severity = Severity::Medium;
            }
            info.system = own;
            detail = NO_DETAIL;
            area = None;
        }
        if info.system == DtcSystem::Unknown && letter == 'P' {
            info.system = DtcSystem::EngineControl;
        }
        let failure = unknown::failure_words(failure_byte);
        // "Gearbox control unit reports: gearbox" says it twice.
        let said: Vec<String> = area
            .filter(|_| letter == 'U' || unit.kind == EcuKind::Engine)
            .map(|r| r.text.get().to_string())
            .into_iter()
            .chain(failure.clone())
            .collect();
        info.text = unknown::report_of(unit, &said).unwrap_or_else(|| {
            let mut text = rule
                .map_or_else(|| l("Fehlercode", "Trouble code"), |r| r.text.get())
                .to_string();
            if let Some(failure) = failure {
                text = format!("{text}: {failure}");
            }
            if info.manufacturer_specific {
                match family {
                    Some(family) if label_family => {
                        text.push_str(l(" (herstellerspezifisch, ", " (manufacturer-specific, "));
                        // "PSA/Stellantis", without the brands in brackets.
                        let label = family.label.get();
                        text.push_str(label.split(['(', '（']).next().unwrap_or(label).trim());
                        text.push(')');
                    }
                    _ => text.push_str(l(" (herstellerspezifisch)", " (manufacturer-specific)")),
                }
            }
            text
        });
        info.text.push_str(unknown::not_published());
    }
    let kind = failed.unwrap_or_else(|| match record {
        Some(record) => kind_of_record(record),
        None if letter == 'U' => FaultKind::NoCommunication,
        None => FaultKind::General,
    });
    add_help(&mut info, detail, kind);
    info
}

/// The kind of fault the description of a code speaks of.
fn kind_of_record(record: &'static Record) -> FaultKind {
    kind_of_text(&with_language(Language::English, || record.text()))
}

/// A number of the older VAG units. It means something only together with the
/// unit that reported it.
fn lookup_vag_number(mut info: DtcInfo, number: i32, unit: FaultUnit) -> DtcInfo {
    info.manufacturer_specific = true;
    if let Some(vag) = vag_family() {
        info.family = vag.key.to_string();
        info.family_label = vag.label.get().to_string();
    }
    info.system = unit.system();
    let found = vag_faults::find_vag_text(number, unit.vag_address);
    info.text = found.map_or_else(
        || {
            let text = vag_faults::describe_vag_fault(number, unit.vag_address);
            match unknown::report_of(unit, &[]) {
                Some(report) => format!("{report} - {text}"),
                None => text,
            }
        },
        |text| text.get().to_string(),
    );
    info.known = found.is_some();
    info.unconfirmed = vag_faults::is_unconfirmed(number, unit.vag_address);
    let kind = found.map_or(FaultKind::General, |text| kind_of_text(text.en));
    add_help(&mut info, NO_DETAIL, kind);
    info
}

/// The number in the table of BMW's numbers. One that is not in there keeps
/// the honest answer that only the workshop software knows it.
fn lookup_bmw_number(mut info: DtcInfo, family: &'static Family, unit: FaultUnit) -> DtcInfo {
    info.manufacturer_specific = true;
    info.family = family.key.to_string();
    info.family_label = family.label.get().to_string();
    let mut detail = NO_DETAIL;
    let mut kind = FaultKind::General;
    if let Some(record) = find_record(tables::bmw_numbers(), &info.code) {
        info.known = true;
        info.single_source = record.single_source;
        info.text = record.text();
        info.severity = record.severity;
        info.system = record.system;
        detail = record.detail;
        kind = kind_of_record(record);
    } else {
        info.system = unit.system();
        let text = l(
            "Fehlernummer von BMW, genaue Bedeutung nicht frei veröffentlicht",
            "BMW fault number, exact meaning not published freely",
        );
        info.text = unknown::report_of(unit, &[])
            .map_or_else(|| text.to_string(), |report| format!("{report} - {text}"));
    }
    add_help(&mut info, detail, kind);
    info
}

/// System name, advice, causes and checks for the system and severity that
/// `info` already has. Without help of its own the code gets that of its kind
/// of fault, unless it only informs.
fn add_help(info: &mut DtcInfo, detail: u16, kind: FaultKind) {
    info.system_name = dtc_system_name(info.system).to_string();
    let table = tables::details();
    if let Some(d) = table.get(detail as usize) {
        let d: &Detail = d;
        info.has_details = true;
        info.advice = d.advice.get().to_string();
        info.causes = split_lines(d.causes.get());
        info.checks = split_lines(d.checks.get());
        info.cost_class = d.cost;
    } else {
        info.advice = general_advice(info.severity, info.system);
        if info.severity != Severity::Info {
            let help = if info.known {
                help_for
            } else {
                help_without_part
            };
            (info.causes, info.checks) = help(kind, info.system);
            info.from_kind = true;
        }
    }
    if !info.known {
        info.checks.push(look_up());
    }
}

fn vag_family() -> Option<&'static Family> {
    static VAG: OnceLock<Option<&'static Family>> = OnceLock::new();
    *VAG.get_or_init(|| family_by_key("VAG"))
}

/// The generic table plus the VAG table, which is what the database held
/// before brands were known. Kept for the existing callers.
fn for_each_legacy_record(mut f: impl FnMut(&'static Record)) {
    for letter in SYSTEM_LETTERS {
        generic_for(letter).iter().for_each(&mut f);
    }
    if let Some(vag) = vag_family() {
        vag.records.iter().for_each(&mut f);
    }
}

/// Full lookup. `brand` is a plain brand name like "Audi", "BMW",
/// "Mercedes-Benz" or "Opel"; a family key such as "VAG" or "PSA" works too.
/// With an empty or unknown brand only the generic SAE meanings are used.
/// The brand's own table is consulted first, then the generic one, then the
/// meaning of the code's number range. For BMW the six digit numbers of its
/// control units ("480A10") work as well.
pub fn lookup_dtc(code: &str, brand: &str) -> DtcInfo {
    lookup_fault(code, brand, FaultUnit::default())
}

/// The same for a fault of a known control unit: the unit gives a code
/// without a description its place on the car, and the five digit numbers of
/// older VAG units their meaning.
pub fn lookup_fault(code: &str, brand: &str, unit: FaultUnit) -> DtcInfo {
    lookup(code, family_for_brand(brand), true, unit)
}

/// The code and the failure type byte behind it, if it has one.
fn split_failure_byte(code: &str) -> Option<(String, u8)> {
    let (head, tail) = code.split_at_checked(5)?;
    let tail = tail.strip_prefix(['-', ':']).unwrap_or(tail);
    if !is_valid_code(head) || tail.len() != 2 {
        return None;
    }
    // No sign: from_str_radix would take "+1".
    let byte = tail.bytes().all(|c| c.is_ascii_hexdigit());
    byte.then(|| u8::from_str_radix(tail, 16).ok())
        .flatten()
        .map(|b| (head.to_string(), b))
}

/// Brand family key for a brand name ("Skoda" -> "VAG", "Lexus" ->
/// "TOYOTA"), empty if the brand belongs to no known family. Case, spaces,
/// hyphens and accents do not matter.
///
/// Opel and Vauxhall map to "OPEL", which only knows the generic codes,
/// because the manufacturer codes of their older GM engines and their newer
/// PSA engines differ. Pass "PSA" for models on a PSA platform.
pub fn brand_family(brand: &str) -> String {
    family_for_brand(brand)
        .map(|f| f.key.to_string())
        .unwrap_or_default()
}

/// The brand whose code texts and control units fit a VIN. Some maker codes
/// stand for several brands (VF1: Renault, Dacia or Alpine), so the brand
/// stays open, but when all of them belong to one family the first one finds
/// the same tables as the others would. Empty when they do not.
pub fn brand_for_codes<'a>(brand: &'a str, candidates: &'a [String]) -> &'a str {
    if !brand.is_empty() {
        return brand;
    }
    let Some(first) = candidates.first() else {
        return "";
    };
    let family = brand_family(first);
    if !family.is_empty() && candidates.iter().all(|c| brand_family(c) == family) {
        first
    } else {
        ""
    }
}

/// Display label of a family key, for example "Hyundai/Kia". Empty for an
/// unknown key; "SAE/ISO" style label for the empty key.
pub fn brand_family_label(family: &str) -> String {
    if family.is_empty() {
        return l("SAE/ISO (alle Marken)", "SAE/ISO (all brands)").to_string();
    }
    family_by_key(family)
        .map(|f| f.label.get().to_string())
        .unwrap_or_default()
}

/// All family keys in display order.
pub fn brand_families() -> &'static [String] {
    static KEYS: OnceLock<Vec<String>> = OnceLock::new();
    KEYS.get_or_init(|| {
        tables::families()
            .iter()
            .map(|f| f.key.to_string())
            .collect()
    })
}

/// Raw bytes -> code like "P0301". Empty string for 0x00 0x00 (no fault).
pub fn decode_dtc(byte_a: i32, byte_b: i32) -> String {
    if byte_a == 0 && byte_b == 0 {
        return String::new();
    }
    format!(
        "{}{:X}{:X}{:X}{:X}",
        SYSTEM_LETTERS[((byte_a >> 6) & 0x03) as usize],
        (byte_a >> 4) & 0x03,
        byte_a & 0x0F,
        (byte_b >> 4) & 0x0F,
        byte_b & 0x0F
    )
}

/// Plain-language text in the active language. Without a brand this knows
/// the generic and the VAG meanings, as it always did; unknown codes fall
/// back to the meaning of the code's group.
pub fn describe_dtc(code: &str) -> String {
    lookup(code, vag_family(), false, FaultUnit::default()).text
}

/// Same, with the meaning for the given brand (see `lookup_dtc`).
#[cfg(test)]
pub(crate) fn describe_dtc_for_brand(code: &str, brand: &str) -> String {
    lookup_dtc(code, brand).text
}

/// Does the code concern the throttle body?
pub fn is_throttle_dtc(code: &str) -> bool {
    dtc_throttle_codes().contains(code)
}

/// All generic and VAG codes with their description in German and English.
#[cfg(test)]
pub(crate) fn dtc_texts() -> &'static HashMap<&'static str, Text> {
    static TEXTS: OnceLock<HashMap<&'static str, Text>> = OnceLock::new();
    TEXTS.get_or_init(|| {
        let mut map = HashMap::new();
        for_each_legacy_record(|r| {
            map.entry(r.code).or_insert_with(|| both_languages(r));
        });
        map
    })
}

/// A record's text in German and English. Composed texts are built once and
/// kept for the life of the program, like the tables themselves.
#[cfg(test)]
fn both_languages(r: &'static Record) -> Text {
    match r.desc {
        tables::Desc::Plain(text) => text,
        tables::Desc::Parts { .. } => {
            let de = with_language(Language::German, || r.text());
            let en = with_language(Language::English, || r.text());
            Text::new(
                Box::leak(de.into_boxed_str()),
                Box::leak(en.into_boxed_str()),
            )
        }
    }
}

pub(crate) fn dtc_throttle_codes() -> &'static HashSet<&'static str> {
    static CODES: OnceLock<HashSet<&'static str>> = OnceLock::new();
    CODES.get_or_init(|| {
        let mut set = HashSet::new();
        for_each_legacy_record(|r| {
            if r.throttle {
                set.insert(r.code);
            }
        });
        set
    })
}

#[cfg(test)]
fn build_descriptions(lang: Language) -> HashMap<&'static str, &'static str> {
    dtc_texts()
        .iter()
        .map(|(code, text)| {
            (
                *code,
                if lang == Language::English {
                    text.en
                } else {
                    text.de
                },
            )
        })
        .collect()
}

/// All generic and VAG codes with their description in the active language
/// (English, or German for every other language).
#[cfg(test)]
pub(crate) fn dtc_descriptions() -> &'static HashMap<&'static str, &'static str> {
    static ENGLISH: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    static GERMAN: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    if language() == Language::English {
        ENGLISH.get_or_init(|| build_descriptions(Language::English))
    } else {
        GERMAN.get_or_init(|| build_descriptions(Language::German))
    }
}

/// Every code in the database in the active language: first the generic
/// ones, then each brand family, each part sorted by code. The same code can
/// appear several times with different families.
pub fn dtc_lexicon() -> Vec<DtcLexiconEntry> {
    let mut out = Vec::new();
    let generic_label = brand_family_label("");
    let entry = |r: &Record, family: &str, label: &str, text: String| DtcLexiconEntry {
        code: r.code.to_string(),
        family: family.to_string(),
        family_label: label.to_string(),
        text,
        severity: r.severity,
        system: r.system,
        single_source: r.single_source,
        unconfirmed: r.unconfirmed,
    };
    for letter in SYSTEM_LETTERS {
        for r in generic_for(letter) {
            out.push(entry(r, "", &generic_label, r.text()));
        }
    }
    for f in tables::families() {
        let label = f.label.get();
        for r in f.records.iter().chain(own_numbers(f.key)) {
            out.push(entry(
                r,
                f.key,
                label,
                with_model_lines(r.text(), f, r.code),
            ));
        }
    }
    out
}

/// Number of codes per family key ("" for generic).
pub fn dtc_count(family: &str) -> usize {
    if family.is_empty() {
        return SYSTEM_LETTERS.iter().map(|&c| generic_for(c).len()).sum();
    }
    family_by_key(family).map_or(0, |f| f.records.len() + own_numbers(f.key).len())
}

/// The fault numbers a family uses next to the P, C, B and U codes.
fn own_numbers(family: &str) -> &'static [Record] {
    if family == BMW_FAMILY {
        tables::bmw_numbers()
    } else {
        &[]
    }
}

#[cfg(test)]
mod tests;
