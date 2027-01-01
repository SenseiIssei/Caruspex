//! Where the control units of a car answer on CAN, per brand family.
//!
//! Each entry is one ECU with its request and response id, as used for UDS
//! (ISO 14229) through the diagnostic socket. The lists are maintained as CSV
//! in data/ecus/ and turned into Rust by tools/gen_ecus.py, like the vehicle
//! catalog. Only addresses with a reliable source go in; for unknown brands a
//! generic sweep over the usual 11-bit range is offered instead.

use caruspex_i18n::{Text, l};

use crate::generated::ecu_one_model::ONE_MODEL;
use crate::generated::ecu_rows::{ALARM_UNITS, ASKED_AT, ECU_ROWS, NAMED_ONLY};
use crate::saab_units::is_saab_9_3;

/// The order of the variants is the scan order: engine, gearbox, brakes,
/// airbag, steering, instruments, gateway, then the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum EcuKind {
    Engine,
    Gearbox,
    Brakes,
    Airbag,
    Steering,
    Instruments,
    Gateway,
    Body,
    Climate,
    Parking,
    Lighting,
    Doors,
    Seats,
    Infotainment,
    Battery,
    Charger,
    Hybrid,
    #[default]
    Other,
}

impl EcuKind {
    const ALL: [Self; 18] = [
        Self::Engine,
        Self::Gearbox,
        Self::Brakes,
        Self::Airbag,
        Self::Steering,
        Self::Instruments,
        Self::Gateway,
        Self::Body,
        Self::Climate,
        Self::Parking,
        Self::Lighting,
        Self::Doors,
        Self::Seats,
        Self::Infotainment,
        Self::Battery,
        Self::Charger,
        Self::Hybrid,
        Self::Other,
    ];

    /// The kind behind its number, as the interface keeps it.
    pub fn from_number(number: i32) -> Self {
        usize::try_from(number)
            .ok()
            .and_then(|n| Self::ALL.get(n).copied())
            .unwrap_or_default()
    }
}

/// The tester's address in front of the answers of BMW's extended addressing.
pub const BMW_TESTER: u8 = 0xF1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EcuDefinition {
    /// E.g. 0x7E0, or 0x18DA10F1 for 29 bit.
    pub request: u32,
    /// E.g. 0x7E8.
    pub response: u32,
    pub extended29: bool,
    /// BMW style extended addressing (11 bit): every request goes to 6F1 and
    /// starts with this target byte, the answer comes from 6xx and starts
    /// with F1, the tester. At Toyota the sub-address of a unit behind 750.
    /// -1 for normal addressing.
    pub extended_address: i32,
    /// With extended addressing the byte in front of the answers: the tester,
    /// F1, at BMW; the unit's own byte again at Toyota (ISO 15765-2, mixed
    /// addressing).
    pub extended_tester: u8,
    pub kind: EcuKind,
    /// Display name in the active language.
    pub name: String,
    /// "VAG", "" for the generic sweep.
    pub family: String,
    /// The faults to ask the unit for with GM's service A9 81 when it refuses
    /// the one of UDS, as the status mask of that service. 0: it is not asked,
    /// see [`mark_gm_fault_lists`].
    pub gm_fault_mask: u8,
    /// Nobody knows on which id this unit answers, `response` is only the
    /// usual guess (request + 8, at Renault + 0x20, at PSA mostly - 0x100).
    /// The scan takes an answer on any id from [`Self::answers_from`] to 7FF
    /// and then puts the right one here.
    pub any_answer: bool,
}

impl Default for EcuDefinition {
    /// Empty, with normal addressing (no extended address byte).
    fn default() -> Self {
        Self {
            request: 0,
            response: 0,
            extended29: false,
            extended_address: -1,
            extended_tester: BMW_TESTER,
            kind: EcuKind::Other,
            name: String::new(),
            family: String::new(),
            gm_fault_mask: 0,
            any_answer: false,
        }
    }
}

impl EcuDefinition {
    /// The request and the response id as they tell this unit from every other
    /// one. Toyota's units behind 750 share both ids, so theirs begin with the
    /// sub-address: 2A750 and 2A758. [`ecu_from_ids`] takes them apart again.
    pub fn ids(&self) -> (u32, u32) {
        let sub = match u32::try_from(self.extended_address) {
            Ok(sub) if self.extended_tester != BMW_TESTER => sub << 12,
            _ => 0,
        };
        (sub | self.request, sub | self.response)
    }

    /// The lowest id on which a unit with `any_answer` may answer. Those of
    /// Peugeot, Citroën and DS answer below 700 for the most part.
    pub fn answers_from(&self) -> u32 {
        if self.family == "PSA" { 0x600 } else { 0x700 }
    }
}

/// The requests of the PSA list whose answer id no source names
/// (data/ecus/psa.csv). The rows hold a guess, the scan listens on every id.
/// 782 answers on 783 in the iOn, in the cars of PSA's own making nobody knows.
const PSA_OPEN_ANSWERS: [u32; 17] = [
    0x700, 0x701, 0x720, 0x730, 0x740, 0x742, 0x743, 0x744, 0x746, 0x74F, 0x750, 0x753, 0x757,
    0x760, 0x764, 0x782, 0x787,
];

/// One row of the generated table (tools/gen_ecus.py), with the ids as
/// [`EcuDefinition::ids`] gives them.
#[derive(Clone, Copy, Debug)]
pub struct EcuRow {
    pub family: &'static str,
    pub request: u32,
    pub response: u32,
    pub extended29: bool,
    /// -1, or the byte in front of the requests (BMW, Toyota's 750).
    pub extended_address: i32,
    pub kind: EcuKind,
    pub name: Text,
}

/// The name of a unit, with the model behind it when only one is known to have
/// the unit there: "Airbag (I-Pace)". Every car of the family gets the address,
/// so the name says why it may not fit this one.
fn name_with_model(row: &EcuRow) -> String {
    let name = row.name.get();
    let model = ONE_MODEL
        .iter()
        .find(|(family, response, _)| (*family, *response) == (row.family, row.response));
    match (model, name.strip_suffix(')')) {
        (None, _) => name.to_string(),
        (Some((.., model)), Some(open)) => format!("{open}, {model})"),
        (Some((.., model)), None) => format!("{name} ({model})"),
    }
}

fn from_row(row: &EcuRow) -> EcuDefinition {
    EcuDefinition {
        kind: row.kind,
        family: row.family.to_string(),
        any_answer: row.family == "PSA" && PSA_OPEN_ANSWERS.contains(&row.request),
        ..ecu_from_ids(
            row.request,
            row.response,
            row.extended29,
            &name_with_model(row),
        )
    }
}

fn sweep_entry(request: u32, kind: EcuKind) -> EcuDefinition {
    let id = format!("0x{request:03X}");
    let name = if kind == EcuKind::Other {
        format!("{}{id}", l("Steuergerät ", "Control unit "))
    } else {
        format!("{} ({id})", ecu_kind_name(kind))
    };
    EcuDefinition {
        request,
        response: request + 8,
        kind,
        name,
        ..Default::default()
    }
}

/// Plain name of a kind in the active language ("Bremsen und ABS").
pub(crate) fn ecu_kind_name(kind: EcuKind) -> &'static str {
    match kind {
        EcuKind::Engine => l("Motor", "Engine"),
        EcuKind::Gearbox => l("Getriebe", "Gearbox"),
        EcuKind::Brakes => l("Bremsen und ABS", "Brakes and ABS"),
        EcuKind::Airbag => l("Airbag", "Airbag"),
        EcuKind::Steering => l("Lenkung", "Steering"),
        EcuKind::Instruments => l("Kombiinstrument", "Instrument cluster"),
        EcuKind::Gateway => l("Gateway", "Gateway"),
        EcuKind::Body => l("Zentralelektronik", "Body electronics"),
        EcuKind::Climate => l("Klimaanlage", "Climate control"),
        EcuKind::Parking => l("Einparkhilfe", "Parking aid"),
        EcuKind::Lighting => l("Licht", "Lighting"),
        EcuKind::Doors => l("Türen", "Doors"),
        EcuKind::Seats => l("Sitze", "Seats"),
        EcuKind::Infotainment => l("Radio und Navigation", "Radio and navigation"),
        EcuKind::Battery => l("Batterie", "Battery"),
        EcuKind::Charger => l("Ladegerät", "Charger"),
        EcuKind::Hybrid => l("Hybrid- und Elektroantrieb", "Hybrid and electric drive"),
        EcuKind::Other => l("Sonstiges", "Other"),
    }
}

/// All ECUs known for a brand family key (see `brand_family()` in
/// `crate::dtc`), in a sensible scan order: engine first, then the
/// safety relevant ones. Empty if the family has no list.
pub fn ecu_definitions(family: &str) -> Vec<EcuDefinition> {
    rows(family, false)
}

/// Every unit known for a family by name, in the order of
/// [`ecu_definitions`]: the ones a scan asks and the ones that are only
/// named (the `scan` column in data/ecus says no or names another car),
/// which a scan shows by this name when a survey or the address sweep finds
/// them.
pub fn ecu_names(family: &str) -> Vec<EcuDefinition> {
    rows(family, true)
}

/// Not in the list every car of the family is asked by.
fn is_named_only(row: &EcuRow) -> bool {
    let unit = (row.family, row.response);
    NAMED_ONLY.contains(&unit) || ASKED_AT.iter().any(|(f, r, _)| (*f, *r) == unit)
}

/// The units of the list of `family` that a scan asks at this car only, by its
/// brand, model and generation in the catalogue. They were read on this model,
/// and no other car of the family has to wait for them.
pub fn units_of_model(
    family: &str,
    brand: &str,
    model: &str,
    generation: &str,
) -> Vec<EcuDefinition> {
    let here = |car: &str| {
        let mut parts = car.split('|');
        parts.next() == Some(brand)
            && parts.next() == Some(model)
            && parts.next().is_none_or(|g| g == generation)
    };
    let asked: Vec<u32> = ASKED_AT
        .iter()
        .filter(|(f, _, car)| *f == family && here(car))
        .map(|(_, response, _)| *response)
        .collect();
    if asked.is_empty() {
        return Vec::new();
    }
    let mut out = ecu_names(family);
    out.retain(|d| asked.contains(&d.ids().1));
    out
}

fn rows(family: &str, named_only_too: bool) -> Vec<EcuDefinition> {
    if family.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<EcuDefinition> = ECU_ROWS
        .iter()
        .filter(|row| row.family == family)
        .filter(|row| named_only_too || !is_named_only(row))
        .map(from_row)
        .collect();
    // Stable, so that two units of the same kind keep their CSV order.
    out.sort_by_key(|d| d.kind);
    // Two units with the same name (an older and a newer address of the
    // brakes, say) carry their address, or a list of both says nothing.
    let mut names: Vec<String> = out.iter().map(|d| d.name.clone()).collect();
    names.sort_unstable();
    for unit in &mut out {
        let from = names.partition_point(|n| *n < unit.name);
        if names.get(from + 1) == Some(&unit.name) {
            let id = match unit.ids().0 {
                0x6F1 => format!("{:02X}", unit.extended_address),
                id => format!("{id:X}"),
            };
            unit.name = format!("{} ({id})", unit.name);
        }
    }
    out
}

/// Families of which only a few units have a source. Their list says where those
/// are, but not what else the car has. Of a Hyundai or Kia more is known, but
/// a Kona and an Ioniq answer at addresses that no source names.
const PARTIAL_LISTS: [&str; 16] = [
    "MERCEDES", "HYUNDAI", "SUZUKI", "SAAB", "BYD", "MAXUS", "GWM", "GAC", "DAIHATSU", "MASERATI",
    "AIWAYS", "CHANGAN", "GEELY", "TESLA", "CHERY", "RIVIAN",
];

/// Ids inside the sweep on which control units of the Saab 9-3 send
/// themselves (openLAN93ng, sections 3.3 and 4). A request there would mix
/// with their messages, so the sweep behind the Saab list leaves them out.
const SAAB_OWN_IDS: [u32; 4] = [0x740, 0x741, 0x742, 0x745];

/// The same for Peugeot, Citroën and DS: the fault log of the body computer and
/// its receipt, and the messages of the engine and the front radar about their
/// own supervision (opendbc, psa_aee2010_r3.dbc: BSI_FaultLog, FaultLog_Ack,
/// Supv_CMM, HS2_SUPV_ARTIV_796). 7A1 is an answer there.
const PSA_OWN_IDS: [u32; 5] = [0x768, 0x772, 0x788, 0x796, 0x7A1];

/// The ids inside the sweep on which the units of this family send themselves.
fn own_ids(family: &str) -> &'static [u32] {
    match family {
        "SAAB" => &SAAB_OWN_IDS,
        "PSA" => &PSA_OWN_IDS,
        _ => &[],
    }
}

/// Whether a request to `id` may reach a unit of a Hyundai, Kia or Genesis.
/// Every known one of them (data/ecus/hyundai.csv, opendbc, OBDb, canair) is
/// asked at an id that ends in 0 to 7 and answers at 8 above it. The other ids
/// are where the units answer, so the sweep leaves them out and is half as
/// long.
fn may_be_a_hyundai_unit(id: u32) -> bool {
    id & 8 == 0
}

/// Whether the list of a family is only a start, see [`ecu_scan_list`].
pub fn is_partial_list(family: &str) -> bool {
    PARTIAL_LISTS.contains(&family)
}

/// What to ask when a car of this family is scanned: its list, and for a family
/// of which only a few units are known also the generic sweep behind it. An
/// address the list names, as a request or as an answer, is not asked again.
pub fn ecu_scan_list(family: &str) -> Vec<EcuDefinition> {
    let mut out = ecu_definitions(family);
    if family == "SAAB" {
        out.append(&mut saab_ring_units());
    }
    if is_partial_list(family) {
        let mut sweep = generic_ecu_sweep();
        sweep.retain(|d| {
            !own_ids(family).contains(&d.request)
                && (family != "HYUNDAI" || may_be_a_hyundai_unit(d.request))
                && !out
                    .iter()
                    .any(|k| k.request == d.request || k.response == d.request)
        });
        if family == "HYUNDAI" {
            name_swept_units(&mut sweep, family);
            // The units with a name first, they are the likely ones.
            sweep.sort_by_key(|d| d.family.is_empty());
            // What the maker's units share holds for the others as well.
            for unit in &mut sweep {
                unit.family = family.to_string();
                // They all answer at request + 8.
                unit.any_answer = false;
            }
        }
        out.append(&mut sweep);
    }
    if family == "GM" {
        out.append(&mut gm_unit_sweep());
        out.append(&mut gm_wide_sweep());
    }
    out
}

/// The other units of the optical ring of a Saab 9-3 (amplifiers, CD changer,
/// navigation, phone), which its infotainment module asks for the tester. The
/// sources agree on the range, not on which unit has which address, so they
/// have no name (openLAN93ng and openEHU, see data/ecus/saab.csv).
fn saab_ring_units() -> Vec<EcuDefinition> {
    (0x253..=0x25A)
        .map(|request| EcuDefinition {
            response: request + GM_BODY_ANSWER,
            family: "SAAB".to_string(),
            ..sweep_entry(request, EcuKind::Other)
        })
        .collect()
}

/// The body range of GM: requests on 240 to 25F, answers 400 higher. No
/// message of a GM in opendbc has an id in either range.
const GM_BODY_RANGE: std::ops::RangeInclusive<u32> = 0x240..=0x25F;
const GM_BODY_ANSWER: u32 = 0x400;

fn gm_body_unit(request: u32) -> EcuDefinition {
    EcuDefinition {
        response: request + GM_BODY_ANSWER,
        family: "GM".to_string(),
        ..sweep_entry(request, EcuKind::Other)
    }
}

/// What the list of a GM does not hold of the body range. The units there
/// differ from model to model, so most have no name. The front camera is only
/// named, as with the other makes.
fn gm_unit_sweep() -> Vec<EcuDefinition> {
    let asked = ecu_definitions("GM");
    let named = ecu_names("GM");
    GM_BODY_RANGE
        .filter(|id| *id != GM_CAMERA && !asked.iter().any(|d| d.request == *id))
        .map(|id| {
            let known = named.iter().find(|d| d.request == id);
            known.cloned().unwrap_or_else(|| gm_body_unit(id))
        })
        .collect()
}

const GM_CAMERA: u32 = 0x24B;

/// The newer GM cars ask unit xx on 14DAxxF1 and hear it on 142AF1xx. Three
/// units are known there, the others are tried at every address some brand has
/// a unit at with 29 bit. Only worth its time on a car where one of the known
/// ones answered, see [`needs_a_newer_gm`].
fn gm_wide_sweep() -> Vec<EcuDefinition> {
    let known = ecu_names("GM");
    let mut out: Vec<EcuDefinition> = wide_ecu_sweep()
        .into_iter()
        .map(|unit| {
            let address = (unit.request >> 8) & 0xFF;
            EcuDefinition {
                response: GM_WIDE_ANSWER | address,
                extended29: true,
                family: "GM".to_string(),
                ..sweep_entry(GM_WIDE_REQUEST | address << 8, EcuKind::Other)
            }
        })
        .collect();
    out.retain(|d| !known.iter().any(|k| k.request == d.request));
    out
}

const GM_WIDE_REQUEST: u32 = 0x14DA_00F1;
const GM_WIDE_ANSWER: u32 = 0x142A_F100;

/// Whether this address belongs to the scheme of the newer GM cars.
pub fn is_newer_gm_address(request: u32) -> bool {
    request & 0x1FFF_00FF == GM_WIDE_REQUEST
}

/// Whether a scan asks this unit only after another one of the newer GM
/// scheme has answered: an address of [`gm_wide_sweep`].
pub fn needs_a_newer_gm(unit: &EcuDefinition) -> bool {
    unit.extended29
        && is_newer_gm_address(unit.request)
        && !ECU_ROWS.iter().any(|row| row.request == unit.request)
}

/// Gives the entries of the generic sweep the names of the car's family, the
/// units that are only named included. The order stays; only at a Saab, a
/// Peugeot, a Citroën and a DS the ids are left out on which its own control
/// units send.
pub fn name_swept_units(list: &mut Vec<EcuDefinition>, family: &str) {
    let own = own_ids(family);
    list.retain(|d| !own.contains(&d.request));
    let known = ecu_names(family);
    for unit in list.iter_mut().filter(|d| d.family.is_empty()) {
        if let Some(named) =
            (known.iter()).find(|k| (k.ids(), k.extended29) == (unit.ids(), unit.extended29))
        {
            unit.clone_from(named);
        }
    }
}

/// The units of a family that share one address and are told apart by a
/// sub-address (Toyota's 750), those that are only named included. No sweep
/// over the addresses finds them.
pub fn units_with_sub_address(family: &str) -> Vec<EcuDefinition> {
    let mut out = ecu_names(family);
    out.retain(|d| d.ids().0 != d.request);
    out
}

/// The units of a family that can set off the car's alarm when they are asked
/// (the `alarm` column in data/ecus). No scan asks them by itself, see
/// [`leave_out_alarm_units`].
pub fn alarm_units(family: &str) -> Vec<EcuDefinition> {
    let mut out = ecu_definitions(family);
    out.retain(|d| ALARM_UNITS.contains(&(family, d.request)));
    out
}

/// Takes the [`alarm_units`] of the car's family out of a list and returns
/// those that were in it, so that the caller can say what was not asked. Any
/// list may come in: the one of the family, the generic sweep, or the list of
/// another brand.
pub fn leave_out_alarm_units(list: &mut Vec<EcuDefinition>, family: &str) -> Vec<EcuDefinition> {
    let mut left_out = alarm_units(family);
    left_out.retain(|unit| list.iter().any(|d| d.request == unit.request));
    list.retain(|d| !left_out.iter().any(|unit| unit.request == d.request));
    left_out
}

/// What to say once before a car of this family is read, when reading it can
/// set off the alarm. None for every other family.
pub fn alarm_notice(family: &str) -> Option<String> {
    if !ALARM_UNITS.iter().any(|(f, _)| *f == family) {
        return None;
    }
    Some(
        l(
            "Bei %1 kann die Alarmanlage losgehen, wenn Steuergeräte ausgelesen werden. Vorher das Auto aufschließen und die Zündung einschalten. Nicht auslesen, solange das Auto verriegelt ist und lädt.",
            "On %1 cars the alarm can go off when control units are read. Unlock the car and switch the ignition on first. Do not read it while it is locked and charging.",
        )
        .replace("%1", &crate::dtc::brand_family_label(family)),
    )
}

/// Families that have a list.
pub fn ecu_families() -> Vec<String> {
    // The generator writes the rows grouped by family, in the order of the
    // DTC database, so first appearance gives the display order.
    let mut out: Vec<String> = Vec::new();
    for row in ECU_ROWS {
        if !out.iter().any(|f| f == row.family) {
            out.push(row.family.to_string());
        }
    }
    out
}

/// The generic sweep: the OBD engine and gearbox addresses plus 0x700 to
/// 0x7F7. The OBD ones answer at request + 8, the others as their maker likes
/// (`any_answer`): 784 on 785 in a Mercedes Sprinter W906, 743 on 763 in a
/// Renault. Slower than a list, but it works without knowing the car.
pub fn generic_ecu_sweep() -> Vec<EcuDefinition> {
    let mut out = Vec::new();
    // The OBD addresses first: by ISO 15765-4 convention 7E0 is the engine
    // and 7E1 usually the gearbox, 7E2 to 7E7 are free for other units.
    for id in 0x7E0..=0x7E7u32 {
        let kind = match id {
            0x7E0 => EcuKind::Engine,
            0x7E1 => EcuKind::Gearbox,
            _ => EcuKind::Other,
        };
        out.push(sweep_entry(id, kind));
    }
    // Then the rest of the usual range. Three groups are left out on purpose:
    // 7E0 to 7E7 were asked above already, 7DF is the OBD broadcast address
    // (a request there reaches every unit at once, which must never happen
    // with a clear command), and 7E8 to 7EF are where the OBD units answer,
    // so sending on them would look like a reply to everyone on the bus.
    for id in 0x700..=0x7F7u32 {
        if (0x7E0..=0x7EF).contains(&id) {
            continue;
        }
        if id == 0x7DF {
            continue;
        }
        out.push(EcuDefinition {
            any_answer: true,
            ..sweep_entry(id, EcuKind::Other)
        });
    }
    out
}

/// The unit behind a 29-bit answer 18DAF1xx (ISO 15765-4), asked at 18DAxxF1.
/// None for any other id and for the tester's own address F1.
pub fn wide_unit(response: u32) -> Option<EcuDefinition> {
    let unit = response & 0xFF;
    if response & 0x1FFF_FF00 != 0x18DA_F100 || unit == 0xF1 {
        return None;
    }
    let request = 0x18DA_00F1 | (unit << 8);
    // The addresses the standard gives to engine and gearbox (SAE J2178).
    let kind = match unit {
        0x10..=0x17 => EcuKind::Engine,
        0x18..=0x1F => EcuKind::Gearbox,
        _ => EcuKind::Other,
    };
    let mut out = sweep_entry(request, kind);
    out.response = response;
    out.extended29 = true;
    Some(out)
}

/// The sweep for a car that talks with 29 bit: every address 18DAxxF1 that the
/// list of some brand holds, engine and gearbox first. The names stay open,
/// because the brand is not known.
pub fn wide_ecu_sweep() -> Vec<EcuDefinition> {
    let mut answers: Vec<u32> = ECU_ROWS
        .iter()
        .filter(|row| row.extended29)
        .filter(|row| !is_named_only(row))
        .filter(|row| !ALARM_UNITS.contains(&(row.family, row.request)))
        .map(|row| row.response)
        .collect();
    answers.sort_unstable();
    answers.dedup();
    let mut out: Vec<EcuDefinition> = answers.into_iter().filter_map(wide_unit).collect();
    out.sort_by_key(|d| d.kind);
    out
}

/// The last address of [`bmw_address_sweep`]. Of all 256 a 520d of the F10
/// (f10-dashboard, see data/ecus/bmw.csv) answered at 19, the highest was 86.
const BMW_LAST_ADDRESS: i32 = 0x9F;

/// BMW and Mini from the F series on (about 2007): every diagnostic address
/// from 0x00 to 0x9F over the gateway, with the names of the known units.
/// Slower than the list, finds units the list does not know.
pub fn bmw_address_sweep() -> Vec<EcuDefinition> {
    let known = ecu_definitions("BMW");
    let named = ecu_names("BMW");
    let mut out = Vec::new();
    // Known units first, in their scan order, then every other address,
    // by its name where one is known.
    out.extend(known.iter().cloned());
    for address in 0x00..=BMW_LAST_ADDRESS {
        if known.iter().any(|d| d.extended_address == address) {
            continue;
        }
        if let Some(unit) = named.iter().find(|d| d.extended_address == address) {
            out.push(unit.clone());
            continue;
        }
        out.push(EcuDefinition {
            request: 0x6F1,
            response: 0x600 + address as u32,
            extended_address: address,
            family: "BMW".to_string(),
            name: format!("{}0x{address:02X}", l("Steuergerät ", "Control unit ")),
            ..Default::default()
        });
    }
    out
}

/// Renault, Dacia and Alpine: every unit known by name, then the other 11-bit
/// addresses. The units of these makes answer mostly at request + 0x20 and
/// some on an id of their own (7D8 on 7C8), so the answer id of the unknown
/// ones is left open and + 0x20 is only the guess. The generic sweep guesses
/// request + 8, asks more addresses and knows no names.
pub fn renault_address_sweep() -> Vec<EcuDefinition> {
    alliance_address_sweep("RENAULT")
}

/// Nissan and Infiniti: the same for their units. opendbc names request + 0x20
/// as the way they answer (NISSAN_RX_OFFSET, MIT), and 18 of the 28 units of
/// the list outside OBD do. The wireless charger of the Ariya is at 7AA; its
/// source (open-ariya) does not say where it answers.
pub fn nissan_address_sweep() -> Vec<EcuDefinition> {
    let mut out = alliance_address_sweep("NISSAN");
    out.push(EcuDefinition {
        response: 0x7CA,
        any_answer: true,
        family: "NISSAN".to_string(),
        ..sweep_entry(0x7AA, EcuKind::Other)
    });
    out
}

fn alliance_address_sweep(family: &str) -> Vec<EcuDefinition> {
    let mut out = ecu_names(family);
    let known: Vec<(u32, u32)> = out.iter().map(|d| (d.request, d.response)).collect();
    // The other addresses of OBD, which answer at request + 8 on every car.
    // Then the two ranges whose answers fall between them: nothing is sent
    // on 760 to 77F and 7A0 to 7BF, where the units of the ranges answer. The
    // rest follows no scheme.
    let obd = (0x7E0..=0x7E7u32).map(|id| (id, id + 8));
    let units = (0x700..=0x75F)
        .chain(0x780..=0x79F)
        .map(|id| (id, id + 0x20));
    let rest = (0x7C0..=0x7DE).chain(0x7F0..=0x7F7).map(|id| (id, id + 8));
    for (request, response) in obd.chain(units).chain(rest) {
        // Nor on an address where a known unit answers.
        if known.iter().any(|&(q, a)| q == request || a == request) {
            continue;
        }
        let mut unit = sweep_entry(request, EcuKind::Other);
        unit.response = response;
        unit.any_answer = !(0x7E0..=0x7E7).contains(&request);
        unit.family = family.to_string();
        out.push(unit);
    }
    out
}

/// Peugeot, Citroën and DS: every unit known by name, then the other 11-bit
/// addresses. Their units answer below the request: from 6A0 to 6BF, which the
/// generic sweep does not ask at all, at - 0x20, further up mostly at - 0x100.
/// Nothing is sent where a known unit answers or where the units send by
/// themselves ([`PSA_OWN_IDS`]). 710 to 71F stay out because 712 and 717 are
/// answers.
pub fn psa_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_names("PSA");
    let known: Vec<(u32, u32)> = out.iter().map(|d| (d.request, d.response)).collect();
    let obd = (0x7E0..=0x7E7u32).map(|id| (id, id + 8));
    let low = (0x6A0..=0x6BF).map(|id| (id, id - 0x20));
    let body = (0x700..=0x70F)
        .chain(0x720..=0x79F)
        .map(|id| (id, id - 0x100));
    let rest = (0x7A0..=0x7DE).chain(0x7F0..=0x7F7).map(|id| (id, id + 8));
    for (request, response) in obd.chain(low).chain(body).chain(rest) {
        let taken = known.iter().any(|&(q, a)| q == request || a == request);
        if taken || PSA_OWN_IDS.contains(&request) {
            continue;
        }
        let mut unit = sweep_entry(request, EcuKind::Other);
        unit.response = response;
        unit.any_answer = request >= 0x700 && !(0x7E0..=0x7E7).contains(&request);
        unit.family = "PSA".to_string();
        out.push(unit);
    }
    out
}

/// The highest unit address that the sweeps of Honda and Fiat ask on 29 bit.
/// From F0 on they belong to testers (F1 is Caruspex) and to all units at once.
const LAST_WIDE_UNIT: u32 = 0xEF;

/// Honda and Acura: the list, the OBD addresses on 11 bit, then every other
/// address 18DAxxF1, by its name where one is known. Nearly every Honda talks
/// with 29 bit only, no source has a unit of one between 700 and 7DF, so the
/// range of the generic sweep is left out. What the list only names comes at
/// its place in the row: the camera at B3 does not answer when it is asked at
/// B0 at the same time.
pub fn honda_address_sweep() -> Vec<EcuDefinition> {
    let named = ecu_names("HONDA");
    let mut out = ecu_definitions("HONDA");
    let obd = generic_ecu_sweep()
        .into_iter()
        .filter(|d| (0x7E0..=0x7E7).contains(&d.request));
    let units = (0..=LAST_WIDE_UNIT).filter_map(|unit| wide_unit(0x18DA_F100 | unit));
    for mut unit in obd.chain(units) {
        if out.iter().any(|d| d.request == unit.request) {
            continue;
        }
        unit.family = "HONDA".to_string();
        let known = named.iter().find(|d| d.request == unit.request);
        out.push(known.cloned().unwrap_or(unit));
    }
    out
}

/// Fiat, Alfa Romeo, Lancia and Abarth: every unit known by name, then every
/// other 29-bit address 18DAxxF1 and the 11-bit ones of the generic sweep. A
/// Grande Punto swept like this answered at 10, 28, 30 and 40 (car-whisperer,
/// see data/ecus/fiat.csv), a Giulia of 2019 at 2A as well (OBDb). It ends at
/// [`LAST_WIDE_UNIT`].
pub fn fiat_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_names("FIAT");
    let known = out.len();
    let wide = (0..=LAST_WIDE_UNIT).filter_map(|unit| wide_unit(0x18DA_F100 | unit));
    for mut unit in wide.chain(generic_ecu_sweep()) {
        // Nor on an address where a known unit answers.
        let taken = |d: &EcuDefinition| d.request == unit.request || d.response == unit.request;
        if !out[..known].iter().any(taken) {
            unit.family = "FIAT".to_string();
            out.push(unit);
        }
    }
    out
}

/// Subaru: every unit known by name, those of the Solterra behind 750 included,
/// then the other 11-bit addresses. Every known unit is asked at an id that
/// ends in 0 to 7 and answers 8 above it (data/ecus/subaru.csv), so the ids
/// where they answer are left out. The generic sweep asks those as well.
pub fn subaru_address_sweep() -> Vec<EcuDefinition> {
    sweep_of_eight_above("SUBARU")
}

fn sweep_of_eight_above(family: &str) -> Vec<EcuDefinition> {
    let mut out = ecu_names(family);
    let mut sweep = generic_ecu_sweep();
    sweep.retain(|d| d.request & 8 == 0 && !out.iter().any(|k| k.ids().0 == d.request));
    for unit in &mut sweep {
        unit.any_answer = false;
        unit.family = family.to_string();
    }
    out.append(&mut sweep);
    out
}

/// Jaguar and Land Rover: every unit known by name, then the other 11-bit
/// addresses, where all known units answer 8 above the request as at Subaru,
/// and every address 18DAxxF1 up to [`LAST_WIDE_UNIT`]. The Discovery 3 has its
/// units on 29 bit (data/ecus/jlr.csv). A car has only one of the two, see
/// [`keep_own_width`].
pub fn jlr_address_sweep() -> Vec<EcuDefinition> {
    let mut out = sweep_of_eight_above("JLR");
    for mut unit in (0..=LAST_WIDE_UNIT).filter_map(|unit| wide_unit(0x18DA_F100 | unit)) {
        if !out.iter().any(|d| d.request == unit.request) {
            unit.family = "JLR".to_string();
            out.push(unit);
        }
    }
    out
}

/// Whether the list of the family is of no use for a car that answers OBD with
/// 29 bit: the scan then asks the family's sweep right away. The names of
/// Jaguar and Land Rover are from cars with 11 bit, except engine and gearbox.
pub fn sweeps_when_wide(family: &str) -> bool {
    family == "JLR"
}

/// How far above the request the units of a Porsche answer on 11 bit, outside
/// OBD: all known ones do (data/ecus/porsche.csv), 19 of them in the recording
/// of one Panamera 970.
const PORSCHE_ANSWER: u32 = 0x6A;

/// The last 11-bit request outside OBD of that scheme: the next one would be
/// answered on 7DF, the address of all units at once.
const PORSCHE_LAST: u32 = 0x774;

/// 29-bit units OBDb has in its set for every Porsche, without a model.
const PORSCHE_WIDE_FIRST: [u32; 4] = [0x76, 0x77, 0x7B, 0xB9];

/// The groups of sixteen in which the known 29-bit units of Porsche lie.
const PORSCHE_WIDE_GROUPS: [u32; 3] = [0x70, 0x80, 0xB0];

/// The unit of a newer Porsche at 17FC00xx, it answers at 17FE00xx.
fn wide_porsche_unit(unit: u32) -> EcuDefinition {
    EcuDefinition {
        response: 0x17FE_0000 | unit,
        extended29: true,
        family: "PORSCHE".to_string(),
        ..sweep_entry(0x17FC_0000 | unit, EcuKind::Other)
    }
}

/// Porsche: every unit known by name, the OBD addresses, then the others from
/// 700 to 774. From 76A on its units answer, so nothing is asked there but the
/// known ones. The guess is the answer 6A higher; where the adapter can, every
/// other id counts as well, as in the generic sweep.
pub fn porsche_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_names("PORSCHE");
    let known = out.len();
    let wide = PORSCHE_WIDE_FIRST.map(wide_porsche_unit);
    let obd = (0x7E0..=0x7E7u32).map(|id| (id, id + 8));
    let units = (0x700..=PORSCHE_LAST).map(|id| (id, id + PORSCHE_ANSWER));
    let narrow = obd.chain(units).map(|(request, response)| EcuDefinition {
        response,
        any_answer: true,
        family: "PORSCHE".to_string(),
        ..sweep_entry(request, EcuKind::Other)
    });
    for unit in wide.into_iter().chain(narrow) {
        let taken = |d: &EcuDefinition| d.request == unit.request || d.response == unit.request;
        if !out[..known].iter().any(taken) {
            out.push(unit);
        }
    }
    out
}

/// What else to ask a Porsche once a unit at 17FC00xx has answered: the other
/// addresses next to the known ones. A guess about the addresses, not about the
/// scheme; a wrong one stays silent.
fn more_porsche_units() -> Vec<EcuDefinition> {
    let mut out: Vec<EcuDefinition> = ecu_names("PORSCHE");
    out.retain(|d| d.extended29);
    for unit in PORSCHE_WIDE_GROUPS.iter().flat_map(|g| *g..=g | 0xF) {
        let unit = wide_porsche_unit(unit);
        if !out.iter().any(|d| d.request == unit.request) {
            out.push(unit);
        }
    }
    out
}

/// How far below the request the units of a Chrysler, Dodge, Jeep and Ram
/// answer on 11 bit, outside OBD (opendbc, CHRYSLER_RX_OFFSET). All units that
/// have answered in OBDb do: 740, 742, 763 and 7AB, from 2013 to 2026.
const CHRYSLER_ANSWER: u32 = 0x280;

/// Chrysler, Dodge, Jeep and Ram: every unit known by name, the OBD addresses,
/// then the other ones of both schemes. On 11 bit 742 answers on 4C2, far below
/// the ids on which the generic sweep listens, so that one found no unit but
/// those of OBD. The known units lie from 740 to 7AB, that range goes first. On
/// 29 bit it is 18DAxxF1 up to [`LAST_WIDE_UNIT`]. A car has only one of the
/// two, see [`keep_own_width`].
pub fn chrysler_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_names("CHRYSLER");
    let known = out.len();
    let obd = (0x7E0..=0x7E7u32).map(|id| (id, id + 8));
    let units = (0x740..=0x7BF)
        .chain(0x700..=0x73F)
        .chain(0x7C0..=0x7DE)
        .chain(0x7F0..=0x7F7)
        .map(|id| (id, id - CHRYSLER_ANSWER));
    let narrow = obd.chain(units).map(|(request, response)| EcuDefinition {
        response,
        ..sweep_entry(request, EcuKind::Other)
    });
    let wide = (0..=LAST_WIDE_UNIT).filter_map(|unit| wide_unit(0x18DA_F100 | unit));
    for mut unit in narrow.chain(wide) {
        if !out[..known].iter().any(|d| d.request == unit.request) {
            unit.family = "CHRYSLER".to_string();
            out.push(unit);
        }
    }
    out
}

/// The ids inside the search on which a Mitsubishi sends itself: 608 ten and
/// 7BC fifty times a second on the CAN of the socket of an Outlander PHEV of
/// 2019 (mitsubishi-outlander-phev-can-logs 6ec74e0, CC0). An Outlander of 2016
/// sends both as well (openpilot-mitsubishi bdc26fc, MIT).
const MITSUBISHI_OWN_IDS: [u32; 2] = [0x608, 0x7BC];

/// What the list of a Mitsubishi does not hold of the units from 600 to 6F8.
/// All four known ones follow one rule: the request is a multiple of 8, the
/// answer 500 plus an eighth of the distance to 600 (620 and 504, 6A0 and 514).
/// No other search asks there or hears those answers. Only the search over all
/// usual addresses does: a Mitsubishi sends in this range itself (608), and
/// which ids is known of the Outlander only. So the usual scan stays out.
fn mitsubishi_body_sweep() -> Vec<EcuDefinition> {
    let known = ecu_names("MITSUBISHI");
    (0..0x20)
        .map(|unit| (0x600 + unit * 8, 0x500 + unit))
        .filter(|(id, _)| {
            !MITSUBISHI_OWN_IDS.contains(id) && !known.iter().any(|d| d.request == *id)
        })
        .map(|(request, response)| EcuDefinition {
            response,
            family: "MITSUBISHI".to_string(),
            ..sweep_entry(request, EcuKind::Other)
        })
        .collect()
}

/// Mitsubishi: every unit known by name, the OBD addresses, the ones of
/// [`mitsubishi_body_sweep`], the other 11-bit ones and every 18DAxxF1 up to
/// [`LAST_WIDE_UNIT`]. From 700 on nearly all units answer at request + 1. The
/// generic sweep guesses + 8, and on an Outlander its open ear hears 7BC all the
/// time, so it gives up and stays with that guess. The newer cars answer at
/// + 0x20 there, no source has a 7BC of theirs, so the ear stays open too.
pub fn mitsubishi_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_names("MITSUBISHI");
    let known: Vec<(u32, u32)> = out.iter().map(|d| (d.request, d.response)).collect();
    let obd = (0x7E0..=0x7E7u32).map(|id| EcuDefinition {
        response: id + 8,
        ..sweep_entry(id, EcuKind::Other)
    });
    // 7DE would answer on the id of the requests to all units.
    let units = (0x700..=0x7DD)
        .chain(0x7F0..=0x7F7u32)
        .filter(|id| {
            !MITSUBISHI_OWN_IDS
                .iter()
                .any(|own| id == own || id + 1 == *own)
        })
        .map(|id| EcuDefinition {
            response: id + 1,
            any_answer: true,
            ..sweep_entry(id, EcuKind::Other)
        });
    let wide = (0..=LAST_WIDE_UNIT).filter_map(|unit| wide_unit(0x18DA_F100 | unit));
    for mut unit in obd.chain(mitsubishi_body_sweep()).chain(units).chain(wide) {
        // Nor on an address where a known unit answers. The answers at + 0x20
        // are of the newer cars only: there the scan leaves the id out itself
        // once the unit has answered.
        let taken = known.iter().any(|&(request, response)| {
            request == unit.request || (response == unit.request && response != request + 0x20)
        });
        if !taken {
            unit.family = "MITSUBISHI".to_string();
            out.push(unit);
        }
    }
    out
}

/// From this model year on many cars of Chrysler, Dodge, Jeep and Ram have a
/// gateway that lets only registered workshop tools clear faults.
const SECURED_GATEWAY_FROM: i32 = 2018;

/// What to say when a unit of such a car did not clear its faults: that the
/// gateway may be the reason. Caruspex never tries to get around it. None for
/// every other car and when the model year is not known (0).
pub fn secured_gateway_notice(family: &str, model_year: i32) -> Option<&'static str> {
    (family == "CHRYSLER" && model_year >= SECURED_GATEWAY_FROM).then(|| {
        l(
            "Viele Chrysler, Dodge, Jeep und Ram ab etwa 2018 haben ein gesichertes Gateway. Es lässt Fehler nur mit einem angemeldeten Werkstattgerät löschen. Caruspex umgeht es nicht. Eine Werkstatt mit einem solchen Gerät kann den Fehler löschen.",
            "Many Chrysler, Dodge, Jeep and Ram cars from about 2018 on have a secured gateway. It only lets a registered workshop tool clear faults. Caruspex does not get around it. A workshop with such a tool can clear the fault.",
        )
    })
}

/// The ids on which an Opel or a Jeep with PSA electrics sends itself: the fault log of
/// the body computer and its receipt (opendbc, psa_aee2010_r3.dbc).
const PSA_ELECTRICS_OWN_IDS: [u32; 2] = [0x768, 0x772];

/// Opel and Vauxhall: the list, then the generic sweep. Most of the list lies
/// below 700, where the generic sweep does not ask.
pub fn opel_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_definitions("OPEL");
    let mut sweep = generic_ecu_sweep();
    sweep.retain(|d| {
        let taken = |k: &EcuDefinition| k.request == d.request || k.response == d.request;
        !PSA_ELECTRICS_OWN_IDS.contains(&d.request) && !out.iter().any(taken)
    });
    out.append(&mut sweep);
    out
}

/// What else to ask an Opel or a Jeep once `answered` is known to be there. Its
/// address tells the electrics of the car, and so where the other units are:
/// - GM: requests from 240 to 25F, answers 400 higher (Astra K),
/// - PSA: from 6A0 to 6BF, answers 20 lower, and from 740 to 77F, answers 100
///   lower (Corsa-e, Mokka-e and the Jeep Avenger).
///
/// A Porsche with a unit at 17FC00xx is asked for the addresses next to it, see
/// [`more_porsche_units`]. No other car gets a request there. Units of the list
/// are not repeated.
pub fn more_units_of_these_electrics(answered: &EcuDefinition) -> Vec<EcuDefinition> {
    let family = answered.family.as_str();
    if family == "PORSCHE" && answered.extended29 {
        return more_porsche_units();
    }
    if !matches!(family, "OPEL" | "CHRYSLER") || answered.extended29 {
        return Vec::new();
    }
    let ids: Vec<(u32, u32)> = match (answered.request, answered.response) {
        (q @ 0x240..=0x25F, a) if family == "OPEL" && a == q + 0x400 => {
            (0x240..=0x25F).map(|id| (id, id + 0x400)).collect()
        }
        (q @ 0x6A0..=0x6BF, a) if a == q - 0x20 => (0x6A0..=0x6BF)
            .map(|id| (id, id - 0x20))
            .chain((0x740..=0x77F).map(|id| (id, id - 0x100)))
            .collect(),
        _ => return Vec::new(),
    };
    let listed = ecu_definitions(family);
    // The list of Chrysler has 742 with another answer, for its other cars.
    let is_listed = |&(id, response): &(u32, u32)| {
        let same =
            |d: &EcuDefinition| d.request == id && (family == "OPEL" || d.response == response);
        listed.iter().any(same)
    };
    let mut out: Vec<EcuDefinition> = ids
        .into_iter()
        .filter(|ids| !PSA_ELECTRICS_OWN_IDS.contains(&ids.0) && !is_listed(ids))
        .map(|(request, response)| EcuDefinition {
            response,
            ..sweep_entry(request, EcuKind::Other)
        })
        .collect();
    name_swept_units(&mut out, family);
    for unit in &mut out {
        unit.family = family.to_string();
    }
    out
}

/// Volvo and Polestar: the list, then the generic sweep, not where a unit of
/// the list answers. A newer car has its units at other addresses, see
/// [`more_volvo_units`].
pub fn volvo_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_definitions("VOLVO");
    let mut sweep = generic_ecu_sweep();
    sweep.retain(|d| {
        let taken = |k: &EcuDefinition| k.request == d.request || k.response == d.request;
        !out.iter().any(taken)
    });
    out.append(&mut sweep);
    out
}

/// The unit of a newer Volvo or Polestar with this network address. Both ids
/// hold it, see `unit_of_id` in crates/caruspex-net/src/enet.rs.
fn newer_volvo_unit(unit: u32) -> EcuDefinition {
    EcuDefinition {
        request: 0x1DD0_0000 | unit,
        response: 0x1C00_0E80 | unit << 13,
        extended29: true,
        family: "VOLVO".to_string(),
        name: format!("{}0x{unit:04X}", l("Steuergerät ", "Control unit ")),
        ..Default::default()
    }
}

/// Whether the unit is one of a Volvo or Polestar of the newer platforms
/// (SPA and CMA, from 2015 on), whose units all answer at 1DD0xxxx.
pub fn is_newer_volvo_unit(unit: &EcuDefinition) -> bool {
    unit.family == "VOLVO" && unit.extended29 && unit.request >> 16 == 0x1DD0
}

/// Units of a Polestar 4 that no search asks. 1202 and 1691 are second
/// addresses of 1201 and 1601 and would show the same faults twice. 1301, the
/// camera computer for driver assistance, dropped off the network when it was
/// read (polestar4-doip).
const VOLVO_NEVER_ASKED: [u32; 3] = [0x1202, 0x1301, 0x1691];

/// The highest last digit of a known unit, see [`more_volvo_units`].
const VOLVO_LAST_DIGIT: u32 = 0xC;

/// What else to ask a Volvo or Polestar once `answered` is known to be there:
/// one unit at 1DD0xxxx says that the car is a newer one, and then every known
/// address of that kind is asked, by its name. No older car gets a request
/// there but for the few of the list. `all` also asks the unknown addresses
/// next to the known ones: a Polestar 2 and a Polestar 4 keep their units in
/// groups of sixteen, of which nothing above C was in use.
pub fn more_volvo_units(answered: &EcuDefinition, all: bool) -> Vec<EcuDefinition> {
    if !is_newer_volvo_unit(answered) {
        return Vec::new();
    }
    let mut out = ecu_names("VOLVO");
    out.retain(is_newer_volvo_unit);
    if all {
        let known: Vec<u32> = out.iter().map(|d| d.request & 0xFFFF).collect();
        let mut groups: Vec<u32> = known.iter().map(|unit| unit & 0xFFF0).collect();
        groups.sort_unstable();
        groups.dedup();
        let near = groups
            .iter()
            .flat_map(|group| (0..=VOLVO_LAST_DIGIT).map(move |digit| group | digit))
            .filter(|unit| !known.contains(unit) && !VOLVO_NEVER_ASKED.contains(unit));
        out.extend(near.map(newer_volvo_unit));
    }
    out
}

/// The units a Volvo of about 2007 to 2018 has on pins 3 and 11, the slow CAN
/// of the body, in front of the others. Measured on a V60 of 2012: traffic at
/// 125 kbit/s with 11-bit ids there, and which unit sits on which bus
/// (volvo-v60-can 87808cb, MIT).
const VOLVO_SECOND_PAIR_FIRST: [u32; 7] = [0x720, 0x733, 0x784, 0x740, 0x741, 0x736, 0x7E3];

/// What to ask of such a Volvo on pins 3 and 11: the 11-bit units of the list
/// without engine and gearbox, which sit on pins 6 and 14, and with `all` the
/// generic sweep behind them. They answer at request + 8.
pub fn volvo_second_pair_ecus(all: bool) -> Vec<EcuDefinition> {
    let mut out = if all {
        volvo_address_sweep()
    } else {
        ecu_definitions("VOLVO")
    };
    out.retain(|d| !d.extended29 && !matches!(d.request, 0x7E0 | 0x7E1));
    for unit in &mut out {
        unit.any_answer = false;
    }
    out.sort_by_key(|d| {
        let first = VOLVO_SECOND_PAIR_FIRST.iter().position(|r| *r == d.request);
        first.unwrap_or(VOLVO_SECOND_PAIR_FIRST.len())
    });
    out
}

/// Takes the unknown addresses of the other width out of the sweep of a Fiat or
/// a Chrysler: such a car has its units on the width it answers OBD with. The
/// known ones stay on both. That halves the time. At a Jaguar or Land Rover the
/// known ones go as well: on the recordings of a Discovery 3 nobody speaks with
/// 11 bit. A Mitsubishi with 29 bit has units on both widths, but the rule for
/// 600 to 6F8 rests on older cars only. The sweeps of other makes stay.
pub fn keep_own_width(list: &mut Vec<EcuDefinition>, family: &str, wide: bool) {
    if family == "JLR" {
        list.retain(|d| d.extended29 == wide);
    } else if matches!(family, "FIAT" | "CHRYSLER") {
        let known = ecu_names(family);
        list.retain(|d| d.extended29 == wide || known.iter().any(|k| k.request == d.request));
    }
    if family == "MITSUBISHI" {
        let known = ecu_names(family);
        let other = |d: &EcuDefinition| match wide {
            true => (0x600..0x700).contains(&d.request),
            false => d.extended29,
        };
        list.retain(|d| !other(d) || known.iter().any(|k| k.request == d.request));
    }
}

/// The sweep over all usual addresses for a car of this family: the generic
/// one, or the family's own where its units answer elsewhere.
pub fn usual_ecu_sweep(family: &str) -> Vec<EcuDefinition> {
    match family {
        "RENAULT" => renault_address_sweep(),
        "OPEL" => opel_address_sweep(),
        "NISSAN" => nissan_address_sweep(),
        "PSA" => psa_address_sweep(),
        "GM" => gm_address_sweep(),
        "FIAT" => fiat_address_sweep(),
        "HONDA" => honda_address_sweep(),
        "CHRYSLER" => chrysler_address_sweep(),
        "VOLVO" => volvo_address_sweep(),
        "SUBARU" => subaru_address_sweep(),
        "JLR" => jlr_address_sweep(),
        "PORSCHE" => porsche_address_sweep(),
        "MITSUBISHI" => mitsubishi_address_sweep(),
        // Its list ends with the generic sweep, which alone misses 243 to 25A.
        "SAAB" => ecu_scan_list("SAAB"),
        _ => generic_ecu_sweep(),
    }
}

/// Every address a unit of a GM can have: the list and its two ranges, the
/// front camera, then the usual addresses of the other makes. The known ones
/// go first, one of them tells whether the car is a newer one.
fn gm_address_sweep() -> Vec<EcuDefinition> {
    let mut out = ecu_scan_list("GM");
    let camera = |d: &EcuDefinition| d.request == GM_CAMERA;
    out.extend(ecu_names("GM").into_iter().filter(camera));
    let mut rest = generic_ecu_sweep();
    rest.retain(|d| !out.iter().any(|k| k.request == d.request));
    out.append(&mut rest);
    out
}

/// What to ask of a Ford or a Mazda on pins 3 and 11, reachable with an adapter
/// that switches buses: the list of the family without the OBD addresses 7E0 to
/// 7E7 (engine, gearbox, high voltage units), which sit on pins 6 and 14. The
/// first ones are those a Ford most likely has there, on the MS-CAN or on the
/// second fast CAN of newer ones. Units that are on the other pair in a given
/// model simply do not answer here.
pub fn second_pair_ecus(family: &str) -> Vec<EcuDefinition> {
    let mut out = ecu_definitions(family);
    out.retain(|d| !(0x7E0..=0x7E7).contains(&d.request));
    out.sort_by_key(|d| {
        let first = FORD_SECOND_PAIR_FIRST.iter().position(|r| *r == d.request);
        first.unwrap_or(FORD_SECOND_PAIR_FIRST.len())
    });
    out
}

/// Gateway, body, brakes, airbag, instruments and climate: when none of them
/// answers, nothing of a Ford is on that pair of the socket.
pub const FORD_SECOND_PAIR_FIRST: [u32; 6] = [0x716, 0x726, 0x760, 0x737, 0x720, 0x733];

/// What to ask on GM's single wire CAN (pin 1, GMLAN low speed): the whole
/// body range, the BCM (241) in front. Only that one has a name: behind the
/// same id there can be another unit here than on pins 6 and 14 (OBDScanner
/// says so of 242 and 24F on a Trailblazer).
pub fn gm_single_wire_ecus() -> Vec<EcuDefinition> {
    let mut out = ecu_definitions("GM");
    out.retain(|d| d.request == GM_BCM);
    out.extend(GM_BODY_RANGE.filter(|id| *id != GM_BCM).map(gm_body_unit));
    out
}

const GM_BCM: u32 = 0x241;

/// The definition for a unit by its ids, as the UI keeps them
/// ([`EcuDefinition::ids`]): request 6F1 with a response 6xx means BMW style
/// extended addressing, 2A750 with 2A758 the sub-address 2A at Toyota's 750.
pub fn ecu_from_ids(request: u32, response: u32, extended29: bool, name: &str) -> EcuDefinition {
    let mut d = EcuDefinition {
        request,
        response,
        extended29,
        name: name.to_string(),
        ..Default::default()
    };
    if !extended29 && request == 0x6F1 && (response & 0xF00) == 0x600 {
        d.extended_address = (response & 0xFF) as i32;
    }
    let sub = request >> 12;
    if !extended29 && (1..u32::from(BMW_TESTER)).contains(&sub) && response >> 12 == sub {
        d.request = request & 0x7FF;
        d.response = response & 0x7FF;
        d.extended_address = sub as i32;
        d.extended_tester = sub as u8;
    }
    d
}

/// The status bits of A9 81: the fault is there now, or it is stored.
const GM_CURRENT: u8 = 0x02;
const GM_STORED: u8 = 0x10;

/// Whether this is the VIN of an Opel or Vauxhall Astra H or Zafira B. A Zafira
/// B of 2012 refused service 19 with 7F 19 11 (issue #689), and CANExplorer
/// names GM's older services as those of Opel and Vauxhall. No other Opel has
/// shown that refusal, so none is asked.
fn is_opel_ah(vin: &str) -> bool {
    let start = vin.trim().get(..6);
    start.is_some_and(|start| start.eq_ignore_ascii_case("W0L0AH"))
}

/// Marks the units whose faults a scan may read with A9 81: at a Saab 9-3 from
/// 2003 on, by the VIN, engine, gearbox and every unit of the body range on
/// both buses (openLAN93ng, section 3.3: each of them lists its faults that
/// way), at a GM (`gm`, never another make) every unit with 11 bit, and the same
/// at an Opel of the VIN W0L0AH ([`is_opel_ah`]). Every other list stays as it
/// is.
pub fn mark_gm_fault_lists(list: &mut [EcuDefinition], vin: &str, gm: bool) {
    let saab = is_saab_9_3(vin);
    let gm = gm || is_opel_ah(vin);
    for unit in list {
        let ids = (unit.request, unit.response);
        let body = GM_BODY_RANGE.contains(&ids.0) && ids.1 == ids.0 + GM_BODY_ANSWER;
        unit.gm_fault_mask = if unit.extended29 || unit.extended_address >= 0 {
            0
        } else if saab {
            // Both sources ask only the engine for the current ones as well.
            match ids {
                (0x7E0, 0x7E8) => GM_STORED | GM_CURRENT,
                (0x7E1, 0x7E9) => GM_STORED,
                _ if body => GM_STORED,
                _ => 0,
            }
        } else if gm && ((0x7E0..=0x7E7).contains(&ids.0) && ids.1 == ids.0 + 8 || body) {
            GM_STORED | GM_CURRENT
        } else {
            0
        };
    }
}

pub use crate::failure_types::failure_type_text;

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::dtc::brand_families;
    use crate::test_support::{english, german};

    /// Asking the body control unit of an MG can set off the alarm, so no list
    /// may carry it unseen: not the one of the brand, not the sweep, not the
    /// list of another brand chosen for this car.
    #[test]
    fn alarm_units_are_left_out_and_named() {
        let _lang = german();
        assert_eq!(
            alarm_units("MG")
                .iter()
                .map(|d| (d.request, d.response))
                .collect::<Vec<_>>(),
            [(0x740, 0x748)]
        );
        for mut list in [ecu_scan_list("MG"), generic_ecu_sweep()] {
            let before = list.len();
            assert!(list.iter().any(|d| d.request == 0x740));
            let left_out = leave_out_alarm_units(&mut list, "MG");
            assert_eq!(left_out.len(), 1);
            assert_eq!(left_out[0].name, "Bordnetzsteuergerät (BCM)");
            assert_eq!(list.len(), before - 1);
            assert!(!list.iter().any(|d| d.request == 0x740));
        }
        // Named only when it was in the list.
        let mut engine = ecu_definitions("MG");
        engine.truncate(1);
        assert!(leave_out_alarm_units(&mut engine, "MG").is_empty());
        assert_eq!(engine.len(), 1);
    }

    /// 7E2, 7E6 and 7E7 of an MG answer, but no source says what they do. Every
    /// MG is asked for them. The power steering answered on the MG5 only, and
    /// camera and radar are never asked.
    #[test]
    fn an_mg_is_asked_for_every_unit_that_has_answered() {
        let _lang = english();
        let list = ecu_scan_list("MG");
        for (request, name) in [
            (0x7E2, "Control unit (task not clear, RX9)"),
            (0x7E6, "Control unit (task not clear) (7E6)"),
            (0x7E7, "Control unit (task not clear) (7E7)"),
        ] {
            let unit = list.iter().find(|d| d.request == request).unwrap();
            assert_eq!((unit.response, unit.name.as_str()), (request + 8, name));
        }
        for request in [0x711, 0x720, 0x721, 0x723, 0x733, 0x734, 0x761] {
            assert!(!list.iter().any(|d| d.request == request), "{request:X}");
        }
        let of_the_mg5 = units_of_model("MG", "MG", "MG5", "I");
        let asked: Vec<u32> = of_the_mg5.iter().map(|d| d.request).collect();
        assert_eq!(asked, [0x721]);
        assert!(units_of_model("MG", "MG", "MG4", "I").is_empty());
    }

    /// Issue 117: the units of the i4's SVT that the list did not have are
    /// only named. No scan list asks them, the survey and the sweep show
    /// them by name. Addresses only, the names follow the language.
    #[test]
    fn units_that_are_only_named_are_not_asked_but_named() {
        let address = |d: &EcuDefinition| d.extended_address;
        let asked: Vec<i32> = ecu_definitions("BMW").iter().map(address).collect();
        let named: Vec<i32> = ecu_names("BMW").iter().map(address).collect();
        assert_eq!(named.len(), asked.len() + 17);
        for only_named in [0x06, 0x13, 0x21, 0x6D, 0x6F, 0x76] {
            assert!(!asked.contains(&only_named), "{only_named:02X} asked");
            assert!(named.contains(&only_named), "{only_named:02X} not named");
        }
        assert!(asked.iter().all(|a| named.contains(a)));
        assert_eq!(ecu_scan_list("BMW").len(), asked.len());
        // The sweep: the asked units first, then every other address, the
        // named ones with their kind.
        let sweep = bmw_address_sweep();
        assert_eq!(sweep.len(), 0xA0);
        assert_eq!(
            &sweep.iter().map(address).collect::<Vec<_>>()[..asked.len()],
            &asked[..]
        );
        let airbag = sweep.iter().find(|d| d.extended_address == 0x01).unwrap();
        assert_eq!(airbag.kind, EcuKind::Airbag);
        // Two cars have these, so every BMW is asked for them. An i4 is also
        // asked for the units only it is known to have.
        for both in [0x01, 0x10, 0x5E, 0x64, 0x67] {
            assert!(asked.contains(&both), "{both:02X} not asked");
        }
        let of_the_i4: Vec<i32> = units_of_model("BMW", "BMW", "i4", "G26")
            .iter()
            .map(address)
            .collect();
        assert!(of_the_i4.contains(&0x06) && of_the_i4.contains(&0x6F));
        assert!(units_of_model("BMW", "BMW", "5er", "F10").is_empty());
        // Only these families have such units so far.
        for family in ecu_families() {
            if !matches!(
                family.as_str(),
                "BMW"
                    | "VAG"
                    | "SUBARU"
                    | "TOYOTA"
                    | "FORD"
                    | "HYUNDAI"
                    | "MAZDA"
                    | "JLR"
                    | "GM"
                    | "OPEL"
                    | "MERCEDES"
                    | "MG"
                    | "PORSCHE"
                    | "NISSAN"
                    | "RENAULT"
                    | "FIAT"
                    | "HONDA"
                    | "VOLVO"
                    | "MITSUBISHI"
            ) {
                assert_eq!(
                    ecu_names(&family).len(),
                    ecu_definitions(&family).len(),
                    "{family}"
                );
            }
        }
    }

    /// The sweep over all usual addresses names what the car's family knows,
    /// and asks the same addresses in the same order as before.
    #[test]
    fn the_sweep_takes_the_names_of_the_cars_family() {
        let _lang = english();
        let ids = |list: &[EcuDefinition]| -> Vec<(u32, u32)> {
            list.iter().map(|d| (d.request, d.response)).collect()
        };
        let plain = generic_ecu_sweep();
        let mut list = plain.clone();
        name_swept_units(&mut list, "FORD");
        assert_eq!(ids(&list), ids(&plain));
        let name = |request: u32| {
            let unit = list.iter().find(|d| d.request == request).unwrap();
            (unit.kind, unit.name.as_str())
        };
        assert_eq!(name(0x716), (EcuKind::Gateway, "Gateway"));
        // Known from one model only, so the name says which.
        assert_eq!(name(0x7C4), (EcuKind::Other, "SODL (Mustang Mach-E)"));
        assert_eq!(name(0x701), (EcuKind::Other, "Control unit 0x701"));
        // At VAG the answer comes on another id than the sweep listens to:
        // the unit there is not the one the list means.
        let mut list = plain.clone();
        name_swept_units(&mut list, "VAG");
        let unit = list.iter().find(|d| d.request == 0x715).unwrap();
        assert_eq!(unit.name, "Control unit 0x715");
        // Without a known car nothing changes.
        let mut list = plain.clone();
        name_swept_units(&mut list, "");
        assert_eq!(list, plain);
    }

    /// The units of Peugeot, Citroën and DS answer below the request, most of
    /// them below 700. The sweep for these cars asks all of 6A0 to 6BF, listens
    /// from 600 on where nobody knows the answer, and sends nothing on the ids
    /// the car itself uses.
    #[test]
    fn the_psa_sweep_listens_below_700_and_keeps_off_the_ids_of_the_car() {
        let _lang = english();
        let sweep = usual_ecu_sweep("PSA");
        assert_eq!(sweep, psa_address_sweep());
        let named = ecu_names("PSA");
        assert_eq!(&sweep[..named.len()], &named[..]);
        // Every unit is in the list that an ordinary scan asks.
        assert_eq!(ecu_scan_list("PSA"), named);
        let mut requests = HashSet::new();
        assert!(sweep.iter().all(|d| requests.insert(d.request)));
        let at = |request: u32| {
            let unit = sweep.iter().find(|d| d.request == request)?;
            Some((unit.response, unit.any_answer))
        };
        // Both ids known, or the scheme of all units around it.
        for (request, response) in [
            (0x752, 0x652),
            (0x590, 0x58F),
            (0x732, 0x712),
            (0x737, 0x717),
            (0x6A1, 0x681),
            (0x6A0, 0x680),
            (0x6BF, 0x69F),
            (0x7E2, 0x7EA),
        ] {
            assert_eq!(at(request), Some((response, false)), "{request:X}");
        }
        // Only the request is known, or not even that.
        for (request, guess) in [
            (0x744, 0x644),
            (0x760, 0x660),
            (0x730, 0x710),
            (0x782, 0x783),
            (0x755, 0x655),
            (0x7D0, 0x7D8),
        ] {
            assert_eq!(at(request), Some((guess, true)), "{request:X}");
        }
        for request in PSA_OPEN_ANSWERS {
            assert!(named.iter().any(|d| d.request == request && d.any_answer));
        }
        assert!(sweep.iter().all(|d| d.answers_from() == 0x600));
        assert_eq!(ecu_definitions("RENAULT")[0].answers_from(), 0x700);
        // The car's own messages, the answers of known units, OBD's own ids.
        for never in [
            0x768, 0x772, 0x788, 0x796, 0x7A1, 0x712, 0x717, 0x762, 0x783, 0x7B8, 0x7DF, 0x7E8,
        ] {
            assert_eq!(at(never), None, "{never:X}");
        }
        // Nor does the usual sweep, once the car is known.
        let mut usual = generic_ecu_sweep();
        name_swept_units(&mut usual, "PSA");
        assert!(!usual.iter().any(|d| PSA_OWN_IDS.contains(&d.request)));
    }

    /// The units of Renault answer at request + 0x20. The sweep for these cars
    /// listens there, names what is known and never sends where a unit answers.
    #[test]
    fn the_renault_sweep_listens_where_its_units_answer() {
        let _lang = english();
        let sweep = usual_ecu_sweep("RENAULT");
        assert_eq!(sweep, renault_address_sweep());
        assert_eq!(usual_ecu_sweep("FORD"), generic_ecu_sweep());
        assert_eq!(usual_ecu_sweep(""), generic_ecu_sweep());

        // Everything known comes first, the units of the Renault 5 included.
        let named = ecu_names("RENAULT");
        assert_eq!(&sweep[..named.len()], &named[..]);
        assert_eq!(sweep[0].request, 0x7E0);
        let at = |request: u32| {
            let mut hits = sweep.iter().filter(|d| d.request == request);
            let hit = hits.next().map(|d| (d.response, d.name.as_str()));
            assert!(hits.next().is_none(), "{request:X} twice");
            hit
        };
        assert_eq!(at(0x752), Some((0x772, "Airbag")));
        assert_eq!(at(0x792), Some((0x793, "Charger")));
        assert_eq!(
            at(0x73F),
            Some((0x761, "Pedestrian warning sounder (Renault 5)"))
        );
        assert_eq!(at(0x700), Some((0x720, "Control unit 0x700")));
        assert_eq!(at(0x79F), Some((0x7BF, "Control unit 0x79F")));
        assert_eq!(at(0x7E7), Some((0x7EF, "Control unit 0x7E7")));
        assert_eq!(at(0x7F1), Some((0x7F9, "Control unit 0x7F1")));
        // Answers of known units, the answers of the ranges, OBD's own.
        for never in [
            0x734, 0x793, 0x7C8, 0x760, 0x77F, 0x7A0, 0x7BF, 0x7DF, 0x7E8,
        ] {
            assert_eq!(at(never), None, "{never:X}");
        }
        // Where a unit answers is known for the named ones and for OBD.
        let open = |request: u32| {
            let unit = sweep.iter().find(|d| d.request == request);
            unit.is_some_and(|d| d.any_answer)
        };
        assert!(open(0x700) && open(0x7F1));
        assert!(!open(0x7E7) && !open(0x752) && !open(0x7D8));
        // Fewer addresses than the generic sweep, so it is the faster one.
        assert_eq!(sweep.len(), 181);
        assert!(sweep.len() < generic_ecu_sweep().len());
    }

    /// Nissan answers by the same scheme. The generic sweep sent on 763 and
    /// 77D, where its instruments and its radar unit answer.
    #[test]
    fn the_nissan_sweep_listens_where_its_units_answer() {
        let _lang = english();
        let sweep = usual_ecu_sweep("NISSAN");
        assert_eq!(sweep, nissan_address_sweep());
        let named = ecu_names("NISSAN");
        assert_eq!(&sweep[..named.len()], &named[..]);
        let at = |request: u32| {
            let mut hits = sweep.iter().filter(|d| d.request == request);
            let hit = hits.next().map(|d| (d.response, d.any_answer));
            assert!(hits.next().is_none(), "{request:X} twice");
            hit
        };
        // The Leaf: vehicle control on a pair of its own, battery at + 20.
        assert_eq!(at(0x797), Some((0x79A, false)));
        assert_eq!(at(0x79B), Some((0x7BB, false)));
        // Units of the Ariya and the Rogue on pairs of their own.
        assert_eq!(at(0x7D8), Some((0x7C8, false)));
        assert_eq!(at(0x748), Some((0x768, false)));
        // 73F and 7AA of the Ariya, whose answer id no source gives.
        assert_eq!(at(0x73F), Some((0x75F, true)));
        assert_eq!(at(0x7AA), Some((0x7CA, true)));
        assert_eq!(at(0x7E5), Some((0x7ED, false)));
        for unit in named.iter().filter(|d| !d.extended29) {
            assert_eq!(at(unit.response), None, "{:X}", unit.response);
        }
        for never in [0x76F, 0x77F, 0x7A0, 0x7BF, 0x7DF, 0x7E8] {
            assert_eq!(at(never), None, "{never:X}");
        }
        assert!(sweep.iter().all(|d| d.family == "NISSAN"));
        let narrow = sweep.iter().filter(|d| !d.extended29).count();
        assert!(narrow < generic_ecu_sweep().len(), "{narrow}");
    }

    /// 742 of a Chrysler answers on 4C2. The generic sweep listens from 700 on.
    #[test]
    fn the_chrysler_sweep_listens_where_its_units_answer() {
        let _lang = english();
        let sweep = usual_ecu_sweep("CHRYSLER");
        assert_eq!(sweep, chrysler_address_sweep());
        let named = ecu_names("CHRYSLER");
        assert_eq!(&sweep[..named.len()], &named[..]);
        assert!(
            sweep
                .iter()
                .all(|d| d.family == "CHRYSLER" && !d.any_answer)
        );
        let mut seen = HashSet::new();
        assert!(sweep.iter().all(|d| seen.insert(d.request)));

        let with_width = |wide: bool| {
            let mut list = sweep.clone();
            keep_own_width(&mut list, "CHRYSLER", wide);
            assert_eq!(&list[..named.len()], &named[..]);
            list
        };
        let narrow = with_width(false);
        let answer = |id: u32| narrow.iter().find(|d| d.request == id).map(|d| d.response);
        for id in (0x700..=0x7DEu32).chain(0x7F0..=0x7F7) {
            assert_eq!(answer(id), Some(id - 0x280), "{id:X}");
        }
        for id in 0x7E0..=0x7E7u32 {
            assert_eq!(answer(id), Some(id + 8), "{id:X}");
        }
        // Never a request to all units, nor where a unit answers.
        assert!(
            (0x7E8..=0x7EFu32)
                .chain([0x7DF])
                .all(|id| answer(id).is_none())
        );
        assert!(
            narrow
                .iter()
                .all(|d| d.extended29 || answer(d.response).is_none())
        );
        assert!(!narrow.iter().any(|d| d.request == 0x18DA_2AF1));

        let wide = with_width(true);
        for unit in 0x00..=0xFFu32 {
            let hit = wide.iter().find(|d| d.request == 0x18DA_00F1 | (unit << 8));
            assert_eq!(hit.is_some(), unit <= LAST_WIDE_UNIT, "{unit:X}");
            assert!(hit.is_none_or(|d| d.extended29 && d.response == 0x18DA_F100 | unit));
        }
        assert!(!wide.iter().any(|d| d.request == 0x75B));
    }

    /// The Avenger has the electrics of PSA. No other Jeep is asked there.
    #[test]
    fn a_jeep_on_psa_electrics_is_asked_further() {
        let _lang = english();
        let list = ecu_scan_list("CHRYSLER");
        let of = |request: u32| list.iter().find(|d| d.request == request).unwrap();
        let more = more_units_of_these_electrics(of(0x6A8));
        let has = |ids: (u32, u32)| more.iter().any(|d| (d.request, d.response) == ids);
        assert!(has((0x6B6, 0x696)) && has((0x752, 0x652)) && has((0x742, 0x642)));
        for request in [0x6A8, 0x6B4, 0x768, 0x772] {
            assert!(more.iter().all(|d| d.request != request), "{request:X}");
        }
        assert!(more.iter().all(|d| d.family == "CHRYSLER"));
        for request in [0x7E0, 0x742, 0x18DA_10F1] {
            assert!(more_units_of_these_electrics(of(request)).is_empty());
        }
    }

    #[test]
    fn only_a_newer_chrysler_gets_the_notice_about_the_gateway() {
        let _lang = english();
        let notice = secured_gateway_notice("CHRYSLER", 2018).unwrap();
        assert!(notice.contains("does not get around it"));
        assert!(secured_gateway_notice("CHRYSLER", 2017).is_none());
        assert!(secured_gateway_notice("CHRYSLER", 0).is_none());
        assert!(secured_gateway_notice("FORD", 2022).is_none());
    }

    /// The list of Fiat and the wide sweep know a few 29-bit addresses only.
    #[test]
    fn the_fiat_sweep_asks_every_29_bit_address() {
        let _lang = english();
        let sweep = usual_ecu_sweep("FIAT");
        assert_eq!(sweep, fiat_address_sweep());
        let named = ecu_names("FIAT");
        assert_eq!(&sweep[..named.len()], &named[..]);
        assert!(sweep.iter().all(|d| d.family == "FIAT"));
        let mut seen = HashSet::new();
        assert!(sweep.iter().all(|d| seen.insert(d.request)));

        let with_width = |wide: bool| {
            let mut list = sweep.clone();
            keep_own_width(&mut list, "FIAT", wide);
            assert_eq!(&list[..named.len()], &named[..]);
            list
        };
        // Every unit address, no tester and never a request to all units.
        let wide = with_width(true);
        for unit in 0x00..=0xFFu32 {
            let request = 0x18DA_00F1 | (unit << 8);
            let hit = wide.iter().find(|d| d.request == request);
            assert_eq!(hit.is_some(), unit <= LAST_WIDE_UNIT, "{unit:X}");
            assert!(hit.is_none_or(|d| d.extended29 && d.response == 0x18DA_F100 | unit));
        }
        assert!(!wide.iter().any(|d| d.request == 0x18DB_33F1));
        assert!(!wide.iter().any(|d| d.request == 0x760));
        // The models on PSA electrics answer with 11 bit.
        let narrow = with_width(false);
        assert!(narrow.iter().any(|d| d.request == 0x760));
        assert!(!narrow.iter().any(|d| d.request == 0x18DA_2AF1));
        // Not on an address where a known unit answers.
        for unit in named.iter().filter(|d| !d.extended29) {
            assert!(!narrow.iter().any(|d| d.request == unit.response));
        }
        // Other makes keep what they had.
        let mut other = generic_ecu_sweep();
        keep_own_width(&mut other, "FORD", true);
        assert_eq!(other, generic_ecu_sweep());
    }

    /// Issue 427: a car with 29-bit addresses and no known brand.
    /// A Honda talks with 29 bit. The sweep asks its list first and then every
    /// other unit address, by name where one is known.
    #[test]
    fn the_honda_sweep_asks_every_29_bit_address() {
        let _lang = english();
        let sweep = usual_ecu_sweep("HONDA");
        assert_eq!(sweep, honda_address_sweep());
        let list = ecu_scan_list("HONDA");
        assert_eq!(&sweep[..list.len()], &list[..]);
        let mut requests = HashSet::new();
        assert!(sweep.iter().all(|d| requests.insert(d.request)));
        assert!(sweep.iter().all(|d| d.family == "HONDA" && !d.any_answer));
        for unit in 0..=0xEFu32 {
            let request = 0x18DA_00F1 | (unit << 8);
            let found = sweep.iter().find(|d| d.request == request).unwrap();
            assert_eq!(found.response, 0x18DA_F100 | unit);
            assert!(found.extended29);
        }
        // 240 units and the eight OBD addresses. No tester, nobody at large.
        assert_eq!(sweep.len(), 248);
        for never in [0x18DA_F1F1, 0x18DA_FFF1, 0x18DB_33F1, 0x7DF, 0x760] {
            assert!(!requests.contains(&never), "{never:X}");
        }
        let place = |request: u32| sweep.iter().position(|d| d.request == request).unwrap();
        assert_eq!(
            sweep[place(0x18DA_B3F1)].name,
            "Front camera, second address"
        );
        // Never among the sixteen that raw CAN asks at once with B0.
        assert!(place(0x18DA_B3F1) - place(0x18DA_B0F1) > 16);
        assert_eq!(
            sweep[place(0x18DA_03F1)].name,
            "High voltage battery (CR-Z)"
        );
    }

    /// Without a brand a car with 29 bit is asked everywhere the list of Honda
    /// asks; the names come with the brand.
    /// A Forester of 2022 told the names of its units, a Solterra keeps 22 of
    /// them behind 750.
    #[test]
    fn a_subaru_is_asked_for_body_airbag_and_the_units_behind_750() {
        let _lang = english();
        let asked: Vec<u32> = ecu_scan_list("SUBARU").iter().map(|d| d.ids().0).collect();
        for request in [
            0x752, 0x780, 0x717, 0x7B4, 0x7C1, 0x786, 0x776, 0x7D5, 0x2A750,
        ] {
            assert!(asked.contains(&request), "{request:X}");
        }
        // Radar is only named, and what only a Solterra has is asked there.
        for request in [0x742, 0x743, 0x40750, 0xB5750, 0xF750, 0x7A1] {
            assert!(!asked.contains(&request), "{request:X}");
        }
        let solterra: Vec<u32> = units_of_model("SUBARU", "Subaru", "Solterra", "I")
            .iter()
            .map(|d| d.ids().0)
            .collect();
        assert_eq!(solterra.len(), 14);
        for request in [0x40750, 0x5F750, 0xB5750, 0x7A1, 0x7D0] {
            assert!(solterra.contains(&request), "{request:X}");
        }
        // Headlights, cameras, radar and the steering angle stay out.
        for request in [0xF750, 0x70750, 0x96750, 0x792, 0x7B3] {
            assert!(!solterra.contains(&request), "{request:X}");
        }
        assert!(units_of_model("SUBARU", "Subaru", "Forester", "SK").is_empty());
        assert_eq!(units_with_sub_address("SUBARU").len(), 22);
        let names = ecu_names("SUBARU");
        let name = |request: u32| {
            let unit = names.iter().find(|d| d.ids().0 == request).unwrap();
            unit.name.clone()
        };
        assert_eq!(name(0x752), "Body electronics (Forester 2022)");
        assert_eq!(name(0x40750), "Body electronics (Solterra)");
        assert_eq!(name(0x7B4), "Keyless entry (C, Forester 2022)");
    }

    /// The list first, then the ids that end in 0 to 7, each unit once.
    #[test]
    fn the_subaru_sweep_leaves_out_the_ids_where_its_units_answer() {
        let _lang = english();
        let named = ecu_names("SUBARU");
        assert!(named.iter().all(|d| d.request & 8 == 0));
        assert!(named.iter().all(|d| d.response == d.request + 8));
        let sweep = usual_ecu_sweep("SUBARU");
        assert_eq!(&sweep[..named.len()], &named[..]);
        let mut seen = HashSet::new();
        for unit in &sweep {
            assert!(seen.insert(unit.ids()), "{:X}", unit.ids().0);
            assert_eq!(unit.response, unit.request + 8);
            assert_eq!(unit.request & 8, 0, "{:X}", unit.request);
            assert!(!unit.any_answer && unit.family == "SUBARU");
        }
        // Everything else the generic sweep asks is in it, the plain 750 too.
        for unit in generic_ecu_sweep() {
            assert!(unit.request & 8 != 0 || seen.contains(&unit.ids()));
        }
        assert_eq!(sweep.len(), 150);
    }

    /// On 11 bit the list and the ids that end in 0 to 7, on 29 bit every unit
    /// address. No car is asked on both.
    #[test]
    fn the_jaguar_sweep_asks_one_width_and_half_the_ids() {
        let _lang = english();
        let named = ecu_names("JLR");
        for unit in named.iter().filter(|d| !d.extended29) {
            assert_eq!(unit.request & 8, 0, "{:X}", unit.request);
            assert_eq!(unit.response, unit.request + 8);
        }
        let of_width = |wide: bool| {
            let mut out = usual_ecu_sweep("JLR");
            keep_own_width(&mut out, "JLR", wide);
            assert!(out.iter().all(|d| d.extended29 == wide));
            assert!(out.iter().all(|d| d.family == "JLR" && !d.any_answer));
            let ids: HashSet<u32> = out.iter().map(|d| d.request).collect();
            assert_eq!(ids.len(), out.len());
            out
        };
        let narrow = of_width(false);
        assert_eq!(narrow.len(), 128);
        assert_eq!(narrow[0].request, 0x7E0);
        // 760 and 761 have no name but have answered (OBDb).
        for id in [0x760, 0x761, 0x716, 0x7C3] {
            assert!(narrow.iter().any(|d| d.request == id), "{id:X}");
        }
        let wide = of_width(true);
        assert_eq!(wide.len(), 0xF0);
        let first: Vec<u32> = wide.iter().take(2).map(|d| d.request).collect();
        assert_eq!(first, [0x18DA_10F1, 0x18DA_18F1]);
        assert_eq!(wide[0].name, "Engine control (18DA10F1)");
        // Nothing goes to the addresses of testers and of all units at once.
        assert!(
            wide.iter()
                .all(|d| (d.request >> 8) & 0xFF <= LAST_WIDE_UNIT)
        );
    }

    /// Only the Discovery 3 has engine and gearbox on 29 bit in the list.
    #[test]
    fn a_discovery_3_is_asked_with_29_bit() {
        let own = |generation: &str| -> Vec<u32> {
            let units = units_of_model("JLR", "Land Rover", "Discovery", generation);
            units.iter().map(|d| d.request).collect()
        };
        assert_eq!(own("3"), [0x18DA_10F1, 0x18DA_18F1]);
        assert!(own("4").is_empty());
        assert!(ecu_definitions("JLR").iter().all(|d| !d.extended29));
    }

    /// A Porsche answers 6A above the request, and the sweep knows it.
    #[test]
    fn the_porsche_sweep_guesses_the_answer_of_its_scheme() {
        let _lang = english();
        let named = ecu_names("PORSCHE");
        let sweep = usual_ecu_sweep("PORSCHE");
        assert_eq!(&sweep[..named.len()], &named[..]);
        let mut seen = HashSet::new();
        for unit in &sweep {
            assert!(seen.insert(unit.request), "{:X}", unit.request);
            assert_eq!(unit.family, "PORSCHE");
            let distance = match unit.request {
                0x7E0..=0x7E7 => 8,
                0x700..=0x774 => PORSCHE_ANSWER,
                _ => 0x2_0000,
            };
            assert_eq!(unit.response, unit.request + distance);
        }
        // Nothing goes out where a known unit answers, and 700 to 769 are whole.
        assert!(named.iter().all(|d| !seen.contains(&d.response)));
        assert!((0x700..=0x769).all(|id| seen.contains(&id)));
        assert_eq!(sweep.len(), 132);
    }

    /// The units read on one model are asked there only, those of the newer
    /// scheme bring the addresses next to them.
    #[test]
    fn a_porsche_is_asked_for_the_units_of_its_model() {
        let _lang = english();
        let asked = |model: &str, generation: &str| -> Vec<u32> {
            units_of_model("PORSCHE", "Porsche", model, generation)
                .iter()
                .map(|d| d.request)
                .collect()
        };
        assert_eq!(asked("Panamera", "970").len(), 10);
        assert_eq!(asked("Taycan", "J1").len(), 6);
        assert!(asked("Panamera", "971").is_empty());
        assert!(asked("911", "992").is_empty());
        let named = ecu_names("PORSCHE");
        let of = |request: u32| named.iter().find(|d| d.request == request).unwrap();
        assert_eq!(
            of(0x70C).name,
            "Control unit (task not clear, Panamera 970) (70C)"
        );
        let more = more_units_of_these_electrics(of(0x17FC_0080));
        assert_eq!(more.len(), 48);
        assert!(more.iter().all(|d| d.response == d.request + 0x2_0000));
        assert!(more_units_of_these_electrics(of(0x713)).is_empty());
    }

    /// Nearly every unit of a Mitsubishi from 700 on answers one id above the
    /// request, those from 600 to 6F8 on 500 to 51F. A search asks neither the
    /// ids the car itself uses nor those where a unit answers.
    #[test]
    fn the_mitsubishi_sweep_listens_where_its_units_answer() {
        let _lang = english();
        let named = ecu_names("MITSUBISHI");
        let sweep = usual_ecu_sweep("MITSUBISHI");
        assert_eq!(&sweep[..named.len()], &named[..]);
        let mut seen = HashSet::new();
        for unit in &sweep {
            assert!(seen.insert(unit.request), "{:X}", unit.request);
            assert_eq!(unit.family, "MITSUBISHI");
        }
        let answer = |id: u32| sweep.iter().find(|d| d.request == id).map(|d| d.response);
        // The rule holds for the known units and gives the others.
        for (request, response) in [
            (0x600, 0x500),
            (0x620, 0x504),
            (0x688, 0x511),
            (0x6A0, 0x514),
        ] {
            assert_eq!(response, 0x500 + (request - 0x600) / 8);
            assert_eq!(answer(request), Some(response));
        }
        assert_eq!(answer(0x610), Some(0x502));
        assert_eq!(answer(0x6F8), Some(0x51F));
        assert_eq!(answer(0x7A4), Some(0x7A5));
        assert_eq!(answer(0x7E3), Some(0x7EB));
        for id in [0x608, 0x7BB, 0x7BC, 0x7DE, 0x7DF, 0x7E8, 0x785, 0x762] {
            assert_eq!(answer(id), None, "{id:X}");
        }
        // Only the newer cars answer there, an older one may have a unit at it.
        assert_eq!(answer(0x763), Some(0x764));

        // The usual scan asks only the known ones there.
        let list = ecu_definitions("MITSUBISHI");
        assert_eq!(ecu_scan_list("MITSUBISHI"), list);

        let with_width = |wide: bool| {
            let mut out = sweep.clone();
            keep_own_width(&mut out, "MITSUBISHI", wide);
            out
        };
        // 11 bit from 700 on stays at a newer car, the unnamed body units go.
        let wide = with_width(true);
        assert_eq!(wide.len(), sweep.len() - 27);
        assert!(wide.iter().any(|d| d.request == 0x7A4));
        assert!(!wide.iter().any(|d| d.request == 0x610));
        for unit in 0x00..=0xFFu32 {
            let asked = wide.iter().any(|d| d.request == 0x18DA_00F1 | (unit << 8));
            assert_eq!(asked, unit <= LAST_WIDE_UNIT, "{unit:X}");
        }
        let narrow = with_width(false);
        assert_eq!(&narrow[..named.len()], &named[..]);
        assert!(!narrow[named.len()..].iter().any(|d| d.extended29));
    }

    #[test]
    fn a_honda_of_unknown_brand_loses_no_unit_of_its_list() {
        let _lang = english();
        let mut wide = wide_ecu_sweep();
        name_swept_units(&mut wide, "HONDA");
        for unit in ecu_definitions("HONDA").iter().filter(|d| d.extended29) {
            let found = wide.iter().find(|d| d.ids() == unit.ids());
            assert!(found.is_some_and(|d| d.kind == unit.kind), "{unit:?}");
        }
    }

    /// The Prologue and the ZDX of 2024 are GM cars, the CR-Z is the only one
    /// with its battery at 03: no other Honda waits for these units.
    #[test]
    fn some_hondas_are_asked_for_units_of_their_own() {
        let own = |brand: &str, model: &str, generation: &str| -> Vec<u32> {
            let units = units_of_model("HONDA", brand, model, generation);
            let mut out: Vec<u32> = units.iter().map(|d| d.response & 0xFF).collect();
            out.sort_unstable();
            out
        };
        assert_eq!(own("Honda", "Prologue", "I"), [0x17, 0x40, 0x45, 0xCB]);
        assert_eq!(own("Acura", "ZDX", "II"), [0x17, 0x40, 0x45, 0xCB]);
        assert_eq!(own("Honda", "CR-Z", "I"), [0x03, 0x04]);
        assert!(own("Acura", "ZDX", "I").is_empty());
        assert!(own("Honda", "Civic", "XI").is_empty());
        let list = ecu_scan_list("HONDA");
        for unit in [0x02, 0x06, 0x07] {
            assert!(list.iter().any(|d| d.response == 0x18DA_F100 | unit));
        }
    }

    /// One answer at 1DD0xxxx brings every known unit of the newer cars, the
    /// search over all addresses also what lies next to them.
    #[test]
    fn a_newer_volvo_is_asked_at_all_its_units() {
        let _lang = english();
        let list = ecu_scan_list("VOLVO");
        let of = |request: u32| list.iter().find(|d| d.request == request).unwrap();
        for older in [0x7E0, 0x726, 0x18DA_10F1] {
            assert!(more_volvo_units(of(older), true).is_empty());
        }
        let known = more_volvo_units(of(0x1DD0_1635), false);
        let all = more_volvo_units(of(0x1DD0_1635), true);
        assert_eq!(&all[..known.len()], &known[..]);
        assert!(known.len() > 65, "{}", known.len());
        assert!((400..500).contains(&all.len()), "{}", all.len());
        let mut requests = HashSet::new();
        for unit in &all {
            assert!(requests.insert(unit.request));
            assert!(is_newer_volvo_unit(unit) && !unit.any_answer);
            let address = unit.request & 0xFFFF;
            assert_eq!(unit.response, 0x1C00_0E80 | address << 13, "{address:X}");
            // 1FFF and E400 reach every unit at once.
            assert!((0x1000..0x1D00).contains(&address), "{address:X}");
            assert!(!VOLVO_NEVER_ASKED.contains(&address), "{address:X}");
        }
        let name = |unit: u32| {
            let request = 0x1DD0_0000 | unit;
            all.iter()
                .find(|d| d.request == request)
                .unwrap()
                .name
                .as_str()
        };
        // Two units have this name, so it carries the address.
        assert_eq!(name(0x1A01), "Central electronics (1DD01A01)");
        assert_eq!(name(0x1C01), "Airbag (1DD01C01)");
        assert_eq!(name(0x1A28), "Passenger seat (Polestar 4)");
        assert_eq!(name(0x1A14), "Control unit 0x1A14");
        // An older Volvo does not wait for them.
        assert!(list.iter().all(|d| d.request != 0x1DD0_1C01));
        assert!(list.len() < 35, "{}", list.len());
    }

    #[test]
    fn the_volvo_sweep_asks_nowhere_a_unit_of_the_list_answers() {
        let _lang = english();
        let sweep = usual_ecu_sweep("VOLVO");
        let list = ecu_scan_list("VOLVO");
        assert_eq!(&sweep[..list.len()], &list[..]);
        let mut requests = HashSet::new();
        assert!(sweep.iter().all(|d| requests.insert(d.request)));
        for d in &sweep[list.len()..] {
            assert!(
                list.iter().all(|k| k.response != d.request),
                "{:X}",
                d.request
            );
        }
        assert!(requests.contains(&0x731) && !requests.contains(&0x768));

        let second = volvo_second_pair_ecus(false);
        assert_eq!(second[0].request, 0x720);
        assert!(second.iter().any(|d| d.request == 0x7E3));
        assert!(second.iter().all(|d| !d.extended29 && d.request != 0x7E0));
        let all = volvo_second_pair_ecus(true);
        assert_eq!(all[0].request, 0x720);
        assert!(all.len() > 200 && all.iter().all(|d| !d.any_answer));
        assert!(all.iter().all(|d| d.response == d.request + 8));
    }

    #[test]
    fn the_wide_sweep_asks_where_some_brand_has_a_unit() {
        let _lang = english();
        let list = wide_ecu_sweep();
        assert_eq!(
            (list[0].request, list[0].response),
            (0x18DA_10F1, 0x18DA_F110)
        );
        assert_eq!(list[0].kind, EcuKind::Engine);
        for unit in ecu_definitions("FIAT").iter().filter(|d| d.extended29) {
            assert!(list.iter().any(|d| d.request == unit.request), "{unit:?}");
        }
        let mut seen = HashSet::new();
        for unit in &list {
            assert!(unit.extended29 && unit.family.is_empty(), "{unit:?}");
            assert!(seen.insert(unit.request), "{unit:?}");
            assert_eq!(wide_unit(unit.response).as_ref(), Some(unit));
        }
        assert!(list.len() < 60, "{}", list.len());
        // The names come with the brand.
        let mut named = list.clone();
        name_swept_units(&mut named, "FIAT");
        let body = named.iter().find(|d| d.request == 0x18DA_40F1).unwrap();
        assert_eq!(body.name, "Body control (BCM) (18DA40F1)");
        // The tester itself, an 11-bit answer, another scheme.
        for other in [0x18DA_F1F1, 0x7E8, 0x142A_F111] {
            assert_eq!(wide_unit(other), None);
        }
    }

    #[test]
    fn only_cars_with_a_source_are_asked_for_the_older_fault_list() {
        let marked = |family: &str, vin: &str| -> Vec<u32> {
            let mut list = ecu_scan_list(family);
            mark_gm_fault_lists(&mut list, vin, family == "GM");
            let mut out: Vec<u32> = list
                .iter()
                .filter(|d| d.gm_fault_mask != 0)
                .map(|d| d.request)
                .collect();
            out.sort_unstable();
            out
        };
        let saab = marked("SAAB", "YS3FD49Y041000001");
        for request in [0x243, 0x245, 0x247, 0x251, 0x25A, 0x7E0, 0x7E1] {
            assert!(saab.contains(&request), "{request:X}");
        }
        // Neither the rear axle, which no source has listing its faults, nor
        // the usual range.
        assert!(
            saab.iter()
                .all(|request| *request <= 0x25A || matches!(request, 0x7E0 | 0x7E1))
        );
        // The 9-5, a Saab of Valmet, an unknown VIN and another make.
        for vin in ["YS3EB49E143000001", "YK1FD49Y041000001", ""] {
            assert!(marked("SAAB", vin).is_empty(), "{vin}");
        }
        // Of the Opels the Astra H and the Zafira B, no other.
        let opel = marked("OPEL", "W0L0AHM75C2000001");
        for request in [0x7E0, 0x241, 0x243] {
            assert!(opel.contains(&request), "{request:X}");
        }
        assert!(opel.iter().all(|request| *request <= 0x7E7), "{opel:X?}");
        for vin in ["W0LPE8E60G8000001", "W0V7D9EB0K4000001", "W0L"] {
            assert!(marked("OPEL", vin).is_empty(), "{vin}");
        }
        // A GM: engine, gearbox, body and brakes, none with 29 bit.
        let gm = marked("GM", "1G1AL55F067000001");
        for request in [0x7E0, 0x7E2, 0x241, 0x243, 0x25D] {
            assert!(gm.contains(&request), "{request:X}");
        }
        assert!(gm.iter().all(|request| *request <= 0x7E7));

        // Of a Saab only the engine is asked for the current faults.
        let mut saab = ecu_scan_list("SAAB");
        mark_gm_fault_lists(&mut saab, "YS3FD49Y041000001", false);
        let mask = |request: u32| {
            let unit = saab.iter().find(|d| d.request == request).unwrap();
            unit.gm_fault_mask
        };
        assert_eq!((mask(0x7E0), mask(0x7E1)), (0x12, 0x10));
    }

    #[test]
    fn a_gm_is_asked_in_its_whole_body_range() {
        let _lang = english();
        let list = ecu_definitions("GM");
        let scan = ecu_scan_list("GM");
        assert_eq!(scan[..list.len()], list[..]);
        let mut asked = HashSet::new();
        assert!(scan.iter().all(|d| asked.insert(d.request)));
        for request in GM_BODY_RANGE {
            // The camera is only named.
            assert_eq!(asked.contains(&request), request != 0x24B, "{request:X}");
        }
        let unit = |request: u32| scan.iter().find(|d| d.request == request).unwrap();
        assert_eq!(unit(0x24D).name, "Control unit 0x24D");
        assert_eq!((unit(0x24D).response, unit(0x25F).response), (0x64D, 0x65F));
        assert!(unit(0x257).name.starts_with("Drive motor 1"));
        assert!(scan.iter().all(|d| d.family == "GM" && !d.any_answer));

        // The newer scheme: tried only after one of its known units answered.
        let wide: Vec<_> = scan.iter().filter(|d| needs_a_newer_gm(d)).collect();
        assert!(wide.len() > 20);
        assert!(wide.iter().all(|d| {
            let address = (d.request >> 8) & 0xFF;
            d.extended29 && d.response == 0x142A_F100 | address
        }));
        assert!(!needs_a_newer_gm(unit(0x14DA_11F1)) && !needs_a_newer_gm(unit(0x7E0)));

        // All addresses: the camera as well, and each request once.
        let all = usual_ecu_sweep("GM");
        assert_eq!(all[..scan.len()], scan[..]);
        let mut once = HashSet::new();
        assert!(all.iter().all(|d| once.insert(d.request)));
        assert!(once.contains(&0x24B) && once.contains(&0x760));
    }

    #[test]
    fn only_mg_has_alarm_units_and_the_notice() {
        let _lang = german();
        let mut families = ecu_families();
        families.push(String::new());
        for family in families.iter().filter(|f| *f != "MG") {
            assert!(alarm_units(family).is_empty(), "{family}");
            assert!(alarm_notice(family).is_none(), "{family}");
            for list in [ecu_scan_list(family), generic_ecu_sweep()] {
                let mut asked = list.clone();
                assert!(leave_out_alarm_units(&mut asked, family).is_empty());
                assert_eq!(asked, list, "{family}");
            }
        }
        let notice = alarm_notice("MG").expect("a notice for MG");
        assert!(notice.contains("Bei MG kann"), "{notice}");
        assert!(!has_long_dash(&notice));
        // Every marked unit is one of its family's list.
        for (family, request) in ALARM_UNITS {
            assert!(alarm_units(family).iter().any(|d| d.request == *request));
        }
    }

    fn has_long_dash(text: &str) -> bool {
        text.contains('\u{2014}') || text.contains('\u{2013}')
    }

    fn id_fits(id: u32, extended29: bool) -> bool {
        id <= if extended29 { 0x1FFF_FFFF } else { 0x7FF }
    }

    const ALL_KINDS: [EcuKind; 18] = [
        EcuKind::Engine,
        EcuKind::Gearbox,
        EcuKind::Brakes,
        EcuKind::Airbag,
        EcuKind::Steering,
        EcuKind::Instruments,
        EcuKind::Gateway,
        EcuKind::Body,
        EcuKind::Climate,
        EcuKind::Parking,
        EcuKind::Lighting,
        EcuKind::Doors,
        EcuKind::Seats,
        EcuKind::Infotainment,
        EcuKind::Battery,
        EcuKind::Charger,
        EcuKind::Hybrid,
        EcuKind::Other,
    ];

    #[test]
    fn every_ecu_family_is_a_brand_family_of_the_dtc_database() {
        let _lang = german();
        let families = ecu_families();
        assert!(families.len() >= 5);
        let known = brand_families();
        let mut seen = HashSet::new();
        for f in &families {
            assert!(known.contains(f), "{f}");
            assert!(seen.insert(f.clone()), "{f}");
        }
        // The families the plan names first.
        for f in ["VAG", "FORD", "TOYOTA", "HYUNDAI", "PSA"] {
            assert!(families.iter().any(|x| x == f), "{f}");
        }
    }

    #[test]
    fn every_family_list_is_complete_and_consistent() {
        let _lang = german();
        for family in ecu_families() {
            let list = ecu_definitions(&family);
            assert!(!list.is_empty(), "{family}");
            // Electric cars only, or a single unit.
            let no_engine = [
                "MAXUS", "GAC", "AIWAYS", "CHANGAN", "GEELY", "TESLA", "CHERY", "RIVIAN",
            ];
            if !no_engine.contains(&family.as_str()) {
                assert_eq!(list[0].kind, EcuKind::Engine, "{family}");
            }

            let mut requests = HashSet::new();
            let mut responses = HashSet::new();
            for (i, e) in list.iter().enumerate() {
                let what = format!("{family} {}", e.name);
                assert_eq!(e.family, family, "{what}");
                assert!(!e.name.is_empty(), "{what}");
                assert!(!has_long_dash(&e.name), "{what}");
                assert_ne!(e.request, 0, "{what}");
                assert_ne!(e.response, 0, "{what}");
                assert_ne!(e.request, e.response, "{what}");
                assert!(id_fits(e.request, e.extended29), "{what}");
                assert!(id_fits(e.response, e.extended29), "{what}");
                if !e.extended29 {
                    assert_ne!(e.request, 0x7DF, "{what}");
                }
                // With BMW style extended addressing all units share the request
                // id; there the target byte has to be unique (it is the low byte
                // of the response id, checked below). Toyota's units behind 750
                // have their sub-address in both.
                let (request, response) = e.ids();
                if e.extended_tester != BMW_TESTER {
                    assert_eq!((e.request, e.response), (0x750, 0x758), "{what}");
                }
                if e.request != 0x6F1 {
                    assert!(requests.insert((e.extended29, request)), "{what}");
                } else {
                    assert_eq!(e.response, 0x600 + e.extended_address as u32, "{what}");
                }
                assert!(responses.insert((e.extended29, response)), "{what}");
                // Scan order: engine first, safety relevant units next.
                if i > 0 {
                    assert!(list[i - 1].kind <= e.kind, "{what}");
                }
            }
        }
    }

    /// A request on the id another unit answers on would look like that
    /// unit's answer to everybody on the bus.
    #[test]
    fn no_unit_is_asked_where_another_one_answers() {
        for family in ecu_families() {
            let list = ecu_definitions(&family);
            for e in list.iter().filter(|e| e.extended_address < 0) {
                assert!(
                    !list
                        .iter()
                        .any(|o| o.extended29 == e.extended29 && o.response == e.request),
                    "{family} {:X}",
                    e.request
                );
            }
        }
    }

    /// 18DAxxF1 is answered by 18DAF1xx (ISO 15765-2, normal fixed
    /// addressing), GM's 14DAxxF1 by 142AF1xx, Volkswagen's 17FCxxxx by
    /// 17FExxxx; anything else on 29 bit is a maker's own scheme.
    #[test]
    fn fixed_29_bit_addresses_answer_with_source_and_target_swapped() {
        let mut own_scheme = HashSet::new();
        let mut fixed = 0;
        for family in ecu_families() {
            for e in ecu_definitions(&family).iter().filter(|e| e.extended29) {
                if e.request >> 16 == 0x18DA {
                    assert_eq!(e.request & 0xFF, 0xF1, "{family} {:X}", e.request);
                    let unit = (e.request >> 8) & 0xFF;
                    assert_eq!(e.response, 0x18DA_F100 | unit, "{family} {:X}", e.request);
                    fixed += 1;
                } else if e.request >> 16 == 0x14DA {
                    assert_eq!(e.request & 0xFF, 0xF1, "{family} {:X}", e.request);
                    let unit = (e.request >> 8) & 0xFF;
                    assert_eq!(e.response, 0x142A_F100 | unit, "{family} {:X}", e.request);
                } else if e.request >> 16 == 0x17FC {
                    assert_eq!(e.response, e.request + 0x2_0000, "{family}");
                } else {
                    own_scheme.insert(family.clone());
                }
            }
        }
        assert!(fixed > 30, "{fixed}");
        assert_eq!(
            own_scheme,
            HashSet::from(["VOLVO".to_string(), "GEELY".to_string()])
        );
    }

    #[test]
    fn unknown_families_have_no_list() {
        assert!(ecu_definitions("").is_empty());
        assert!(ecu_definitions("NOPE").is_empty());
        assert!(ecu_definitions("vag").is_empty()); // keys are exact
    }

    #[test]
    fn a_short_list_is_followed_by_the_generic_sweep() {
        let _lang = english();
        let sweep = generic_ecu_sweep().len();
        for family in ecu_families() {
            let known = ecu_definitions(&family);
            let scan = ecu_scan_list(&family);
            // A partial list is short, a full one has at least the main units.
            // The one of Hyundai is long and still not the whole car.
            if is_partial_list(&family) {
                assert!(known.len() < 12 || family == "HYUNDAI", "{family}");
            } else {
                assert!(known.len() >= 6, "{family}");
            }
            if !is_partial_list(&family) {
                // A GM has a sweep of its own behind the list.
                assert!(scan.len() == known.len() || family == "GM", "{family}");
                continue;
            }
            // The known units first, every address of the sweep once.
            for (a, b) in known.iter().zip(&scan) {
                assert_eq!((a.request, a.response), (b.request, b.response), "{family}");
            }
            let mut requests = HashSet::new();
            assert!(scan.iter().all(|d| requests.insert(d.request)), "{family}");
            // Nothing is asked on an address where a known unit answers.
            assert!(
                known.iter().all(|k| !requests.contains(&k.response)),
                "{family}"
            );
            // Sixteen units of the Saab 9-3 lie below the sweep.
            assert!(scan.len() <= sweep + 16, "{family} {}", scan.len());
        }
        // These answer where the sweep does not listen.
        for (family, request, response) in [
            ("GWM", 0x782, 0x7C2),
            ("GWM", 0x78B, 0x7CB),
            ("GAC", 0x720, 0x7A0),
            ("MASERATI", 0x740, 0x4C0),
            ("RIVIAN", 0x733, 0x773),
        ] {
            let scan = ecu_scan_list(family);
            let asked: Vec<u32> = scan
                .iter()
                .filter(|d| d.request == request)
                .map(|d| d.response)
                .collect();
            assert_eq!(asked, [response], "{family}");
        }
        // The tyre pressure unit of Maxus too.
        assert!(
            ecu_scan_list("MAXUS")
                .iter()
                .any(|d| d.request == 0x700 && d.response == 0x780)
        );
    }

    #[test]
    fn well_known_addresses_are_in_place() {
        let find = |family: &str, request: u32| {
            ecu_definitions(family)
                .into_iter()
                .find(|e| e.request == request)
                .unwrap_or_default()
        };
        let vag_abs = find("VAG", 0x713);
        assert_eq!(vag_abs.response, 0x77D);
        assert_eq!(vag_abs.kind, EcuKind::Brakes);
        assert_eq!(find("VAG", 0x710).kind, EcuKind::Gateway);
        assert_eq!(find("FORD", 0x760).response, 0x768);
        assert_eq!(find("MAZDA", 0x737).kind, EcuKind::Airbag);
        assert_eq!(find("GM", 0x7E2).kind, EcuKind::Gearbox);
        assert_eq!(find("PSA", 0x752).response, 0x652);
        // Answers that follow no common offset.
        assert_eq!(find("CHRYSLER", 0x742).response, 0x4C2);
        assert_eq!(find("MITSUBISHI", 0x688).response, 0x511);
        assert_eq!(find("PORSCHE", 0x713).response, 0x77D);
        assert_eq!(find("VOLVO", 0x1DD0_1630).response, 0x1EC6_0E80);
        assert_eq!(find("HONDA", 0x18DA_28F1).kind, EcuKind::Brakes);
        assert_eq!(find("MERCEDES", 0x7E2).kind, EcuKind::Brakes);
        assert_eq!(find("JLR", 0x726).kind, EcuKind::Body);
        assert_eq!(find("NISSAN", 0x7DC).response, 0x7DD);
        assert_eq!(find("PSA", 0x6AD).response, 0x68D);
        assert_eq!(find("PSA", 0x744).kind, EcuKind::Airbag);
        assert_eq!(find("GM", 0x14DA_11F1).response, 0x142A_F111);
        assert_eq!(find("VAG", 0x17FC_007B).response, 0x17FE_007B);
        assert_eq!(find("PORSCHE", 0x767).response, 0x7D1);
        assert_eq!(find("MITSUBISHI", 0x771).response, 0x772);
        assert_eq!(find("MG", 0x784).response, 0x78C);
        assert_eq!(find("BYD", 0x7E7).kind, EcuKind::Battery);
        assert_eq!(find("MAXUS", 0x748).response, 0x7C8);
        assert_eq!(find("MAXUS", 0x710).response, 0x790);
        assert_eq!(find("RENAULT", 0x748).response, 0x768);
        assert_eq!(find("VOLVO", 0x1DD0_1638).response, 0x1EC7_0E80);
        assert_eq!(find("GM", 0x243).response, 0x643);
        assert_eq!(find("HYUNDAI", 0x7D2).kind, EcuKind::Airbag);
        // Left out: what answers there differs between the models.
        assert_eq!(find("HYUNDAI", 0x7E6).request, 0);
        assert_eq!(find("MERCEDES", 0x7E5).request, 0);
    }

    #[test]
    fn names_follow_the_active_language() {
        {
            let _lang = english();
            let list = ecu_definitions("VAG");
            assert_eq!(list[0].name, "Engine control");
        }
        let _lang = german();
        let list = ecu_definitions("VAG");
        assert_eq!(list[0].name, "Motorsteuerung");
    }

    #[test]
    fn every_kind_has_a_name_in_both_languages() {
        for make in [crate::test_support::german, crate::test_support::english] {
            let _lang = make();
            let mut names = HashSet::new();
            for k in ALL_KINDS {
                let name = ecu_kind_name(k);
                assert!(!name.is_empty());
                assert!(!has_long_dash(name));
                assert!(names.insert(name), "{name}");
            }
        }
        {
            let _lang = german();
            assert_eq!(ecu_kind_name(EcuKind::Brakes), "Bremsen und ABS");
        }
        let _lang = english();
        assert_eq!(ecu_kind_name(EcuKind::Brakes), "Brakes and ABS");
    }

    #[test]
    fn the_generic_sweep_covers_the_usual_11_bit_range() {
        let _lang = german();
        let sweep = generic_ecu_sweep();
        // 7E0 to 7E7, then 0x700 to 0x7F7 without 7E0 to 7EF and without 7DF.
        assert_eq!(sweep.len(), 8 + (0xF8 - 16 - 1));

        for (i, e) in sweep.iter().take(8).enumerate() {
            assert_eq!(e.request, 0x7E0 + i as u32);
        }
        assert_eq!(sweep[0].kind, EcuKind::Engine);
        assert_eq!(sweep[1].kind, EcuKind::Gearbox);
        assert_eq!(sweep[2].kind, EcuKind::Other);

        let mut requests = HashSet::new();
        for e in &sweep {
            let what = format!("{:#x}", e.request);
            assert_eq!(e.response, e.request + 8, "{what}");
            assert!(!e.extended29, "{what}");
            assert!(e.family.is_empty(), "{what}");
            assert!(e.request >= 0x700, "{what}");
            assert!(e.request <= 0x7F7, "{what}");
            assert_ne!(e.request, 0x7DF, "{what}");
            assert!(!e.name.is_empty(), "{what}");
            assert!(requests.insert(e.request), "{what}");
            assert!(
                !(0x7E8..=0x7EF).contains(&e.request),
                "OBD response id used as request {what}"
            );
            if e.request > 0x7E7 {
                assert_eq!(e.kind, EcuKind::Other, "{what}");
            }
        }
        assert!(requests.contains(&0x700));
        assert!(requests.contains(&0x7F7));
    }

    /// Released on 2026-12-22, one unit per brand and kind of source.
    #[test]
    fn the_addresses_of_december_2026_are_in_place() {
        let _lang = english();
        let name = |family: &str, request: u32| {
            ecu_names(family)
                .into_iter()
                .find(|e| e.request == request)
                .map(|e| e.name)
                .unwrap_or_default()
        };
        assert!(name("VAG", 0x757).starts_with("Adaptive cruise radar"));
        assert!(name("VAG", 0x765).starts_with("High voltage charge management"));
        assert!(name("PORSCHE", 0x70A).starts_with("Park assist"));
        assert!(name("GM", 0x18DA_17F1).starts_with("Drive motor control"));
        assert!(name("SAAB", 0x251).starts_with("Entertainment head unit"));
        assert!(name("SUBARU", 0x7C0).starts_with("Instrument cluster"));
        // Proven on one e-tron GT only: named, but no car is asked for it.
        assert!(name("VAG", 0x71C).starts_with("Interior sound actuator"));
        assert!(!ecu_scan_list("VAG").iter().any(|e| e.request == 0x71C));
    }

    /// Released on 2026-12-23: the 9-3 on the fast bus and one unit per other
    /// brand. What only firmware backs says so in its name.
    #[test]
    fn the_units_of_the_saab_9_3_and_eight_other_brands_are_in_place() {
        let _lang = english();
        let scanned = |family: &str, request: u32| {
            ecu_scan_list(family)
                .into_iter()
                .find(|e| e.request == request)
                .map(|e| (e.response, e.name))
                .unwrap_or_default()
        };
        let saab = |request: u32| scanned("SAAB", request).1;
        assert_eq!(saab(0x7E1), "Transmission control (TCM)");
        assert_eq!(saab(0x245), "Steering column module (CIM)");
        for request in [0x243, 0x244, 0x249, 0x24F, 0x7E3] {
            assert!(
                saab(request).ends_with("(address unconfirmed)"),
                "{request:X}"
            );
        }
        assert_eq!(
            scanned("OPEL", 0x590),
            (0x58F, "Charger (Mokka-e)".to_string())
        );
        assert_eq!(scanned("PSA", 0x74A), (0x64A, "Front camera".to_string()));
        assert!(scanned("PSA", 0x18DA_10F1).1.starts_with("Engine control"));
        assert!(
            scanned("RENAULT", 0x18DA_18F1)
                .1
                .starts_with("Transmission")
        );
        assert_eq!(scanned("HYUNDAI", 0x7D0).1, "Front radar");
        assert!(scanned("FIAT", 0x18DA_60F1).1.starts_with("Instrument"));
        assert_eq!(
            scanned("MERCEDES", 0x18DA_5DF1).1,
            "AdBlue control (SCR, Sprinter W907)"
        );
        assert_eq!(scanned("MAZDA", 0x733).1, "Climate control");
        // Recorded answers, but no source says what the units do.
        for request in [0x723, 0x793] {
            assert_eq!(
                scanned("MAZDA", request),
                (
                    request + 8,
                    format!("Control unit (task not clear) ({request:X})")
                )
            );
        }
        // Two models have the airbag there, one the climate control.
        assert_eq!(scanned("FORD", 0x716).1, "Gateway");
        assert_eq!(scanned("FORD", 0x737).1, "Airbag (RCM)");
        assert_eq!(scanned("FORD", 0x733).1, "Climate control (Mustang Mach-E)");
        // Only an old Escape and the Mach-E are asked for these.
        for request in [0x745, 0x6F0, 0x6F2, 0x6F3] {
            assert_eq!(scanned("FORD", request), (0, String::new()));
        }
        // Read on one car only: named, but the scan of the brand does not ask them.
        for (family, request, response, name) in [
            (
                "RENAULT",
                0x73F,
                0x761,
                "Pedestrian warning sounder (Renault 5)",
            ),
            (
                "FIAT",
                0x18DA_17F1,
                0x18DA_F117,
                "Engine control 2 (cylinder bank 2, Giulia Quadrifoglio)",
            ),
        ] {
            assert_eq!(scanned(family, request), (0, String::new()), "{family}");
            assert!(
                ecu_names(family)
                    .iter()
                    .any(|d| d.request == request && d.response == response && d.name == name),
                "{family}"
            );
        }
    }

    /// Four ids of the 9-3 that control units send on themselves: nothing
    /// is sent there, neither from the list nor from the sweep behind it.
    #[test]
    fn a_saab_is_not_asked_where_its_own_units_send() {
        for request in [0x740, 0x741, 0x742, 0x745] {
            assert!(!ecu_scan_list("SAAB").iter().any(|d| d.request == request));
            let mut sweep = generic_ecu_sweep();
            assert!(sweep.iter().any(|d| d.request == request));
            name_swept_units(&mut sweep, "SAAB");
            assert!(!sweep.iter().any(|d| d.request == request));
        }
    }

    #[test]
    fn a_unit_known_from_one_model_says_so() {
        let _lang = german();
        let name = |family: &str, request: u32| {
            let list = ecu_names(family);
            let unit = list.iter().find(|d| d.request == request).expect(family);
            unit.name.clone()
        };
        assert_eq!(name("JLR", 0x737), "Airbag (I-Pace)");
        // One pair of brackets, not two.
        assert_eq!(name("JLR", 0x730), "Lenkhilfe (EPS, I-Pace)");
        // The Discovery 3 has its engine at another address.
        assert_eq!(name("JLR", 0x7E0), "Motorsteuerung (7E0)");
        assert_eq!(name("NISSAN", 0x748), "Allradkupplung (Rogue 2026)");
        // Read on one car each.
        assert_eq!(name("OPEL", 0x6B5), "Lenkhilfe (EPS, Mokka-e)");
        assert_eq!(name("PORSCHE", 0x70A), "Einparkhilfe (Panamera 970)");
        assert_eq!(name("JLR", 0x7E5), "Ladegerät (I-Pace)");
        assert_eq!(name("VAG", 0x755), "Niveauregulierung (Audi A8 D4)");
        // A second model has answered with values of the same unit.
        // Mokka-e and Combo; the Astra has its brakes at 243, so the address
        // tells the two apart.
        assert_eq!(name("OPEL", 0x6AD), "Bremsen und ABS (6AD)");
        assert_eq!(name("PSA", 0x6A6), "Antriebsmotor");
        assert_eq!(name("PSA", 0x6A2), "Fahrzeugsteuerung (VCU)");
        assert_eq!(name("VOLVO", 0x1DD0_1602), "Klimakompressor");
        assert_eq!(name("MG", 0x784), "Ladekommunikation (EVCC)");
    }

    /// OBDb's Fiat set holds the brake values of Toyota. No Fiat has answered.
    #[test]
    fn fiat_has_no_units_of_toyota() {
        let has = |family: &str, request: u32| {
            ecu_names(family).iter().any(|unit| unit.request == request)
        };
        assert!(!has("FIAT", 0x7B0) && !has("FIAT", 0x7D0));
        assert!(has("TOYOTA", 0x7B0) && has("TOYOTA", 0x7D0));
    }

    /// An Opel is asked at its list. The first answer tells whether it has the
    /// electrics of GM or of PSA, and only then the rest of that range follows.
    #[test]
    fn an_opel_is_asked_further_where_a_unit_has_answered() {
        let _lang = english();
        let list = ecu_scan_list("OPEL");
        let of = |request: u32| list.iter().find(|d| d.request == request).unwrap();
        let ids = |units: &[EcuDefinition]| -> Vec<(u32, u32)> {
            units.iter().map(|d| (d.request, d.response)).collect()
        };
        for (request, response) in [(0x241, 0x641), (0x242, 0x642), (0x243, 0x643)] {
            assert_eq!(of(request).response, response);
        }
        assert_eq!(of(0x243).name, "Brakes and ABS (243)");

        let gm = more_units_of_these_electrics(of(0x241));
        assert_eq!(gm.len(), 0x20 - 3);
        assert!(gm.iter().all(|d| d.response == d.request + 0x400));
        assert!(gm.iter().any(|d| d.name == "Control unit 0x24A"));
        let psa = more_units_of_these_electrics(of(0x6B4));
        assert!(ids(&psa).contains(&(0x6B6, 0x696)));
        assert!(ids(&psa).contains(&(0x752, 0x652)));
        for request in [0x6B4, 0x74A, 0x768, 0x772] {
            assert!(psa.iter().all(|d| d.request != request), "{request:X}");
        }
        // Nothing is sent where one of these units answers.
        for units in [&gm, &psa] {
            assert!(units.iter().all(|d| d.family == "OPEL"));
            for unit in units.iter() {
                assert!(units.iter().all(|d| d.request != unit.response));
            }
        }
        // The OBD engine tells nothing, nor does a unit of another make.
        assert!(more_units_of_these_electrics(of(0x7E0)).is_empty());
        let saab = ecu_definitions("SAAB");
        assert!(
            saab.iter()
                .all(|d| more_units_of_these_electrics(d).is_empty())
        );

        // The search over all addresses begins with the list.
        let sweep = usual_ecu_sweep("OPEL");
        assert_eq!(sweep[..list.len()], list[..]);
        let mut requests: Vec<u32> = sweep.iter().map(|d| d.request).collect();
        assert!(requests.contains(&0x760) && !requests.contains(&0x250));
        requests.sort_unstable();
        requests.dedup();
        assert_eq!(requests.len(), sweep.len());

        let own = |model: &str| -> Vec<u32> {
            units_of_model("OPEL", "Opel", model, "I")
                .iter()
                .map(|d| d.request)
                .collect()
        };
        assert_eq!(own("Ampera").len(), 5);
        assert_eq!(own("Ampera-e").len(), 3);
        assert!(own("Zafira").is_empty());
    }

    /// Read on one Rogue and on the Ariya: only those are asked, and every
    /// other car of the family gets the name when it has such a unit.
    #[test]
    fn a_unit_of_one_model_is_asked_only_there() {
        let answers = |generation: [&str; 3]| -> Vec<u32> {
            let [brand, model, generation] = generation;
            let mut ids: Vec<u32> = units_of_model("NISSAN", brand, model, generation)
                .iter()
                .map(|d| d.response)
                .collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(
            answers(["Nissan", "Rogue", "T33"]),
            [0x73E, 0x768, 0x18DA_F112, 0x18DA_F117, 0x18DA_F1D4]
        );
        assert_eq!(
            answers(["Nissan", "Ariya", "FE0"]),
            [0x18DA_F1DC, 0x18DA_F1E5]
        );
        assert!(answers(["Nissan", "Rogue", "T32"]).is_empty());
        assert!(answers(["Nissan", "Qashqai", "J11"]).is_empty());
        assert!(answers(["", "", ""]).is_empty());
        assert_eq!(
            units_of_model("RENAULT", "Renault", "5 E-Tech", "I").len(),
            13
        );
        // The Renault 5 of 1972 is another car.
        assert!(units_of_model("RENAULT", "Renault", "5", "I").is_empty());
        // Named by one source, for the MX-5 of 2015 on. The headlamps are not asked.
        assert_eq!(units_of_model("MAZDA", "Mazda", "MX-5", "ND").len(), 6);
        assert!(units_of_model("MAZDA", "Mazda", "MX-5", "NC").is_empty());
        // The BT-50 built by Isuzu answers 80 above, below what any search asks.
        // The one built with Ford is another car.
        let ids: Vec<(u32, u32)> = units_of_model("MAZDA", "Mazda", "BT-50", "TF")
            .iter()
            .map(|d| d.ids())
            .collect();
        assert_eq!(ids, [(0x620, 0x6A0), (0x621, 0x6A1), (0x600, 0x680)]);
        assert!(units_of_model("MAZDA", "Mazda", "BT-50", "UP").is_empty());
        assert!(units_of_model("VAG", "Nissan", "Ariya", "FE0").is_empty());
        // The cells of the battery and 7E2 of the older Outlander PHEV.
        let outlander =
            |generation| units_of_model("MITSUBISHI", "Mitsubishi", "Outlander", generation).len();
        assert_eq!(
            (outlander("GF"), outlander("GN"), outlander("CW")),
            (12, 1, 0)
        );

        for (family, response, _) in ASKED_AT {
            // The answers of the sweep are guesses, not units of the list.
            let has = |list: &[EcuDefinition]| {
                let known = |d: &EcuDefinition| !d.any_answer && d.ids().1 == *response;
                list.iter().any(known)
            };
            assert!(!has(&ecu_scan_list(family)), "{family} {response:X}");
            assert!(has(&ecu_names(family)), "{family} {response:X}");
        }
    }

    /// Behind the list of a Hyundai or Kia every other address is asked at which
    /// a unit of theirs can be, the named ones first, never one of an answer.
    #[test]
    fn a_hyundai_is_asked_beyond_its_list() {
        let _lang = english();
        let list = ecu_definitions("HYUNDAI");
        let scan = ecu_scan_list("HYUNDAI");
        assert_eq!(scan[..list.len()], list[..]);
        // All of 700 to 7F7 that end in 0 to 7.
        assert_eq!(scan.len(), 16 * 8);
        assert!(scan.iter().all(|d| d.request & 8 == 0));
        assert!(
            scan.iter()
                .all(|d| d.response == d.request + 8 && !d.any_answer)
        );
        // What holds for the maker's units holds for the unknown ones too.
        assert!(scan.iter().all(|d| d.family == "HYUNDAI"));
        let place = |request: u32| scan.iter().position(|d| d.request == request).unwrap();
        assert_eq!(scan[place(0x7A1)].name, "Driver door (Ioniq Electric)");
        assert!(place(0x7A1) >= list.len() && place(0x7A1) < place(0x700));
        assert!(place(0x7B6) < list.len());
        // No unit of the list itself breaks the rule.
        for unit in ecu_names("HYUNDAI") {
            assert!(may_be_a_hyundai_unit(unit.request), "{:X}", unit.request);
        }
    }

    /// Of a Mercedes only a few units are known: the sweep follows them, and
    /// what was read on one model below 700 is asked at that model alone.
    #[test]
    fn a_mercedes_is_asked_beyond_its_list() {
        let _lang = english();
        let scan = ecu_scan_list("MERCEDES");
        assert_eq!((scan[0].request, scan[0].response), (0x7E0, 0x7E8));
        // The six units a Sprinter W906 has.
        for request in [0x7E0, 0x7E1, 0x784, 0x788, 0x792, 0x796] {
            assert!(scan.iter().any(|d| d.request == request), "{request:X}");
        }
        let open = |d: &&EcuDefinition| d.any_answer;
        assert!(scan.iter().filter(open).all(|d| d.request >= 0x700));
        assert!(scan.iter().all(|d| d.request >= 0x700));

        let of = |brand, model, generation| -> Vec<u32> {
            units_of_model("MERCEDES", brand, model, generation)
                .iter()
                .map(|d| d.request)
                .collect()
        };
        assert_eq!(of("Smart", "Fortwo", "451"), [0x7A2, 0x61A]);
        assert_eq!(of("Smart", "Forfour", "453"), [0x743, 0x745, 0x79B, 0x792]);
        assert_eq!(of("Mercedes-Benz", "EQA", "H243"), [0x662]);
        assert_eq!(of("Mercedes-Benz", "EQB", "X243"), [0x662, 0x624]);
        assert!(of("Mercedes-Benz", "Sprinter", "W906").is_empty());
    }

    #[test]
    fn units_of_one_name_carry_their_address() {
        let _lang = english();
        for family in &ecu_families() {
            let mut names: Vec<String> = ecu_names(family).into_iter().map(|e| e.name).collect();
            let all = names.len();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), all, "{family}");
        }
        let toyota = ecu_names("TOYOTA");
        assert!(toyota.iter().any(|e| e.name == "Engine control"));
        assert!(
            toyota
                .iter()
                .filter(|e| e.name.starts_with("Brakes and ABS ("))
                .count()
                > 1
        );
    }

    /// Toyota's units behind 750 share both ids, so every place that keeps a
    /// unit by its ids needs the sub-address in them.
    #[test]
    fn units_behind_one_address_are_told_apart() {
        let _lang = english();
        let all = units_with_sub_address("TOYOTA");
        assert_eq!(all.len(), 24);
        let mut seen = HashSet::new();
        for unit in &all {
            assert_eq!((unit.request, unit.response), (0x750, 0x758));
            assert_eq!(i32::from(unit.extended_tester), unit.extended_address);
            let (request, response) = unit.ids();
            assert!(seen.insert(request));
            let again = ecu_from_ids(request, response, false, &unit.name);
            assert_eq!((again.request, again.response), (0x750, 0x758));
            assert_eq!(again.extended_address, unit.extended_address);
            assert_eq!(again.extended_tester, unit.extended_tester);
        }
        assert!(units_with_sub_address("BMW").is_empty());

        // Headlights, cameras and radar are named, but no scan asks them.
        let asked: Vec<u32> = ecu_scan_list("TOYOTA").iter().map(|d| d.ids().0).collect();
        for request in [0x40750, 0x5F750, 0x2C750, 0xC7750, 0x2A750, 0xB5750] {
            assert!(asked.contains(&request), "{request:X}");
        }
        for request in [0x0F750, 0x6D750, 0x70750, 0x1E750, 0x41750, 0x96750] {
            assert!(!asked.contains(&request), "{request:X}");
            assert!(seen.contains(&request), "{request:X}");
        }
        let name = |request: u32| {
            let unit = all.iter().find(|d| d.ids().0 == request).unwrap();
            unit.name.clone()
        };
        assert_eq!(name(0x40750), "Body electronics");
        assert_eq!(name(0xB5750), "Smart key (bZ4X)");
        // The GR Supra is addressed like a BMW: its units are asked there and
        // at no other Toyota, and none of them stands for another.
        let supra = units_of_model("TOYOTA", "Toyota", "Supra", "A90");
        let ids: Vec<(u32, u32)> = supra.iter().map(EcuDefinition::ids).collect();
        assert_eq!(ids.len(), 5);
        assert!(ids.contains(&(0x6F1, 0x612)) && ids.contains(&(0x6F1, 0x660)));
        assert_eq!(supra[0].name, "Engine control (GR Supra)");
        assert!(!asked.contains(&0x6F1));
        assert!(units_of_model("TOYOTA", "Toyota", "Supra", "A80").is_empty());
        // The plain 750 of the sweep is none of them.
        let mut sweep = generic_ecu_sweep();
        name_swept_units(&mut sweep, "TOYOTA");
        let plain = sweep.iter().find(|d| d.request == 0x750).unwrap();
        assert_eq!(plain.name, "Control unit 0x750");
        assert_eq!(plain.extended_address, -1);
    }

    #[test]
    fn sweep_names_carry_the_address() {
        let find = |request: u32| {
            generic_ecu_sweep()
                .into_iter()
                .find(|e| e.request == request)
                .map(|e| e.name)
                .unwrap_or_default()
        };
        {
            let _lang = german();
            assert_eq!(find(0x760), "Steuergerät 0x760");
            assert_eq!(find(0x7E0), "Motor (0x7E0)");
        }
        let _lang = english();
        assert_eq!(find(0x760), "Control unit 0x760");
        assert_eq!(find(0x7E1), "Gearbox (0x7E1)");
    }

    #[test]
    fn bmw_address_list_and_full_sweep() {
        let _lang = german();
        let list = ecu_definitions("BMW");
        // Only the units a freely licensed source confirms have a name.
        assert!(list.len() >= 13);
        assert!(
            list.iter()
                .any(|d| d.response == 0x607 && d.kind == EcuKind::Battery)
        );
        assert_eq!(list[0].kind, EcuKind::Engine);
        assert_eq!(list[0].extended_address, 0x12);
        for d in &list {
            assert_eq!(d.request, 0x6F1);
            assert_eq!(d.response, 0x600 + d.extended_address as u32);
            assert!(!d.extended29);
        }
        let sweep = bmw_address_sweep();
        assert_eq!(sweep.len(), 160);
        let addresses: std::collections::BTreeSet<i32> =
            sweep.iter().map(|d| d.extended_address).collect();
        assert_eq!(addresses.len(), 160);
        assert_eq!(*addresses.first().unwrap(), 0x00);
        assert_eq!(*addresses.last().unwrap(), 0x9F);
        // The known units keep their names and come first.
        assert_eq!(sweep[0].extended_address, 0x12);
        assert_eq!(sweep[0].name, list[0].name);
    }

    #[test]
    fn lists_for_the_extra_buses_of_an_obdlink() {
        let _lang = english();
        let ford = second_pair_ecus("FORD");
        assert!(
            ford.iter()
                .any(|d| d.request == 0x726 && d.response == 0x72E)
        );
        assert!(ford.iter().all(|d| !(0x7E0..=0x7E7).contains(&d.request)));
        let first: Vec<u32> = ford.iter().take(6).map(|d| d.request).collect();
        assert_eq!(first, FORD_SECOND_PAIR_FIRST);
        // What sits there in a Fusion Energi of 2018 (data/ecus/ford.csv).
        for request in [0x716, 0x730, 0x737, 0x760] {
            assert!(ford.iter().any(|d| d.request == request), "{request:X}");
        }
        // A Mazda is asked for its own units.
        let mazda = second_pair_ecus("MAZDA");
        assert!(mazda.iter().all(|d| d.family == "MAZDA"));
        assert_eq!(mazda[0].request, 0x726);
        assert!(mazda.iter().all(|d| !(0x7E0..=0x7E7).contains(&d.request)));

        let gm = gm_single_wire_ecus();
        assert_eq!(gm.len(), 32);
        assert_eq!((gm[0].request, gm[0].response), (0x241, 0x641));
        assert!(gm[0].name.contains("BCM"));
        // Another unit than on pins 6 and 14 can sit there.
        let brakes = gm.iter().find(|d| d.request == 0x243).unwrap();
        assert_eq!(brakes.name, "Control unit 0x243");
        assert!(gm.iter().all(|d| d.response == d.request + 0x400));
        assert!(gm.iter().any(|d| d.name == "Control unit 0x24F"));
    }

    #[test]
    fn ids_from_the_ui_map_to_bmw_addressing() {
        let bmw = ecu_from_ids(0x6F1, 0x612, false, "DME");
        assert_eq!(bmw.extended_address, 0x12);
        assert_eq!(bmw.name, "DME");
        let plain = ecu_from_ids(0x7E0, 0x7E8, false, "Motor");
        assert_eq!(plain.extended_address, -1);
        let wide = ecu_from_ids(0x6F1, 0x612, true, "x");
        assert_eq!(wide.extended_address, -1);
    }
}
