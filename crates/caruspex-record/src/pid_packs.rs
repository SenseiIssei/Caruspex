//! Built-in packs of custom values: manufacturer values (service 22 and 21)
//! for particular cars, starting with electric cars, plus a pack for the
//! demo car.
//!
//! The packs are maintained as Torque CSV in data/pids/ and turned into Rust
//! by tools/gen_pids.py, like the vehicle catalog. Only values with a
//! reliable public source go in; the source of each value is in
//! [`CustomPid::source`].
//!
//! Names come out in the language active at the time of the call. The values
//! stay in the static table of the program and are built only for the pack
//! that is asked for, so a pack nobody opens takes no memory.
//!
//! Keys are [`PACK_KEY_BASE`] + position in [`built_in_packs`]. They stay the
//! same within one build but move when a pack gains or loses values, so
//! anything stored across runs should name a value by pack and request plus
//! name, not by key.

use caruspex_data::pids::PidCategory;
use caruspex_i18n::Text;

use crate::custom_pids::{AddressBytes, CustomPid, NoValue, PACK_KEY_BASE};
use crate::generated::pid_packs::{CARS, PACKS, VALUES};
use crate::obdb::{OBDB_PREFIX, obdb_pack, obdb_pack_pids};

/// One pack of the generated table.
pub struct PackRow {
    pub id: &'static str,
    pub title: Text,
    pub category: PidCategory,
    /// Only broadcast values of certain cars (the opendbc packs): offered
    /// for the cars in [`CarRow`], not to everyone.
    pub listen: bool,
    /// 0x03 when the values are only given in the extended diagnostic
    /// session (`#@ session: extended`), 0 otherwise.
    pub session: u8,
}

/// A car of the vehicle catalog a pack stands for.
pub struct CarRow {
    /// Index into the pack table.
    pub pack: usize,
    pub brand: &'static str,
    pub model: &'static str,
    pub year_from: i32,
    pub year_to: i32,
}

/// One value of the generated table.
pub struct ValueRow {
    /// Index into the pack table.
    pub pack: usize,
    pub name: Text,
    pub short_name: Text,
    /// Normalized hex, or "CAN132" for a broadcast value.
    pub request: &'static str,
    /// Empty = functional OBD addressing.
    pub header: &'static str,
    /// Empty = header + 8.
    pub response: &'static str,
    pub equation: &'static str,
    pub min: f64,
    pub max: f64,
    pub unit: &'static str,
    pub source: &'static str,
    /// [`ONCE`] for a plain value.
    pub repeat: Repeat,
    /// [`ALWAYS`] where every result counts.
    pub no_value: NoValue,
}

/// A row that stands for several values in a line, such as the voltages of
/// the battery cells: the names count up with "{n}" and the bytes "[0]",
/// "[1]" of the equation move on by `step`. With step 0 every value has an
/// identifier of its own and the request counts up (22F29F, 22F2A0, ...).
pub struct Repeat {
    pub first: u16,
    pub count: u16,
    pub step: u16,
}

pub const ALWAYS: NoValue = NoValue {
    from_below: None,
    from_above: None,
};

pub const ONCE: Repeat = Repeat {
    first: 0,
    count: 1,
    step: 0,
};

impl ValueRow {
    /// The byte names of the `i`-th value put in for "[0]", "[1]", ...
    fn equation(&self, i: u16) -> String {
        if self.repeat.step == 0 {
            return self.equation.to_string();
        }
        let mut out = String::with_capacity(self.equation.len());
        let mut rest = self.equation;
        while let Some((before, after)) = rest.split_once('[') {
            let (offset, behind) = after.split_once(']').unwrap_or(("0", ""));
            out.push_str(before);
            let byte = offset.parse::<u16>().unwrap_or(0) + i * self.repeat.step;
            out.push_str(&byte_name(byte));
            rest = behind;
        }
        out + rest
    }

    /// The request of the `i`-th value.
    fn request(&self, i: u16) -> String {
        if i > 0
            && self.repeat.step == 0
            && let Ok(first) = u32::from_str_radix(self.request, 16)
        {
            return format!("{:06X}", first + u32::from(i));
        }
        self.request.to_string()
    }

    /// The `i`-th value with texts in the active language.
    fn pid(&self, key: i32, i: u16) -> CustomPid {
        let pack = &PACKS[self.pack];
        let n = self.repeat.first + i;
        CustomPid {
            name: numbered(self.name.get(), n),
            short_name: numbered(self.short_name.get(), n),
            request: self.request(i),
            header: self.header.to_string(),
            response: self.response.to_string(),
            equation: self.equation(i),
            min_value: self.min,
            max_value: self.max,
            unit: self.unit.to_string(),
            pack: pack.id.to_string(),
            source: self.source.to_string(),
            key,
            category: pack.category,
            no_value: self.no_value,
            session: pack.session,
            address_bytes: bmw_address(self.header, self.response),
            is_text: None,
        }
    }
}

/// BMW's extended addressing: requests on 6F1 carry the unit's diagnostic
/// address (the low byte of its answer id) in front, answers the tester F1.
fn bmw_address(header: &str, response: &str) -> Option<AddressBytes> {
    if header != "6F1" {
        return None;
    }
    let id = u32::from_str_radix(response, 16).ok()?;
    (id & 0xF00 == 0x600).then_some(AddressBytes {
        target: (id & 0xFF) as u8,
        tester: 0xF1,
    })
}

/// "A" for byte 0, "Z" for 25, "AA" for 26, as Torque names them.
fn byte_name(byte: u16) -> String {
    let letter = |v: u16| char::from(b'A' + (v % 26) as u8);
    if byte < 26 {
        return letter(byte).to_string();
    }
    let byte = byte - 26;
    [letter(byte / 26), letter(byte)].iter().collect()
}

fn numbered(text: &str, n: u16) -> String {
    if text.contains("{n}") {
        text.replace("{n}", &n.to_string())
    } else {
        text.to_string()
    }
}

/// Every value: its key, its row and which of the row's values it is.
fn values() -> impl Iterator<Item = (i32, &'static ValueRow, u16)> {
    VALUES
        .iter()
        .flat_map(|row| (0..row.repeat.count).map(move |i| (row, i)))
        .zip(PACK_KEY_BASE..)
        .map(|((row, i), key)| (key, row, i))
}

fn find_pack(name: &str) -> Option<&'static PackRow> {
    PACKS.iter().find(|p| p.id == name)
}

/// All values of all packs in the active language, packs in the order of
/// [`pack_names`]. Built anew on every call; ask for one pack
/// ([`pack_pids`]) or one value ([`built_in_pid`]) where that is enough.
pub fn built_in_packs() -> Vec<CustomPid> {
    values().map(|(key, row, i)| row.pid(key, i)).collect()
}

/// The built-in value with this key, in the active language.
pub fn built_in_pid(key: i32) -> Option<CustomPid> {
    if key < PACK_KEY_BASE {
        return None;
    }
    values()
        .find(|(k, _, _)| *k == key)
        .map(|(key, row, i)| row.pid(key, i))
}

/// The English full and short name of the built-in value with this key, the
/// same in every language.
pub(crate) fn english_names(key: i32) -> Option<(String, String)> {
    let (_, row, i) = values().find(|(k, _, _)| *k == key)?;
    let n = row.repeat.first + i;
    Some((numbered(row.name.en, n), numbered(row.short_name.en, n)))
}

/// Ids of the built-in packs ("caruspex-demo", "hyundai-kona-niro-ev", ...),
/// the demo pack first. The OBDb packs are listed by [`crate::obdb_packs`].
pub fn pack_names() -> Vec<&'static str> {
    PACKS.iter().map(|p| p.id).collect()
}

/// Display title of a pack in the active language, empty for an unknown id.
/// Knows the OBDb packs too ("obdb-...").
pub fn pack_title(name: &str) -> String {
    if let Some(p) = obdb_pack(name) {
        return p.title();
    }
    find_pack(name).map_or_else(String::new, |p| p.title.get().to_string())
}

/// Category the values of a pack are shown under (`HybridEv` for the electric
/// cars, `Custom` for the demo). `Custom` for an unknown id.
pub fn pack_category(name: &str) -> PidCategory {
    if let Some(p) = obdb_pack(name) {
        return p.category();
    }
    find_pack(name).map_or(PidCategory::Custom, |p| p.category)
}

/// The values of one pack, empty for an unknown id. Knows the OBDb packs too.
pub fn pack_pids(name: &str) -> Vec<CustomPid> {
    if name.starts_with(OBDB_PREFIX) {
        return obdb_pack_pids(name);
    }
    values()
        .filter(|(_, row, _)| PACKS[row.pack].id == name)
        .map(|(key, row, i)| row.pid(key, i))
        .collect()
}

/// One value of a pack with its English short name, which stays the same in
/// every language and so is what code finds a value by ("SOH", "Cell V max").
#[derive(Clone, Debug, PartialEq)]
pub struct NamedValue {
    pub short_en: String,
    pub name_en: String,
    pub pid: CustomPid,
}

/// The values of one pack with their English names, empty for an unknown id.
pub fn pack_values_en(name: &str) -> Vec<NamedValue> {
    values()
        .filter(|(_, row, _)| PACKS[row.pack].id == name)
        .map(|(key, row, i)| NamedValue {
            short_en: numbered(row.short_name.en, row.repeat.first + i),
            name_en: numbered(row.name.en, row.repeat.first + i),
            pid: row.pid(key, i),
        })
        .collect()
}

/// The odometer values of a pack: every value whose English name starts
/// with "Odometer". Only documented identifiers are in the packs, so this is
/// the list a mileage comparison may ask.
pub fn odometer_values(name: &str) -> Vec<CustomPid> {
    pack_values_en(name)
        .into_iter()
        .filter(|v| v.name_en.starts_with("Odometer"))
        .map(|v| v.pid)
        .collect()
}

/// Display title of a built-in pack in English, empty for an unknown id.
pub fn pack_title_en(name: &str) -> &'static str {
    find_pack(name).map_or("", |p| p.title.en)
}

/// Whether a pack only listens to broadcast values of certain cars (the
/// opendbc packs and a few of our own).
pub fn pack_listens(name: &str) -> bool {
    find_pack(name).is_some_and(|p| p.listen)
}

/// Whether a pack names the cars it is for. Those are offered by
/// [`car_packs_for`] and [`listen_packs_for`], not in the general list.
pub fn pack_names_cars(name: &str) -> bool {
    CARS.iter().any(|c| PACKS[c.pack].id == name)
}

/// The listening packs for a car of the catalog: same brand and
/// model, the model year inside the pack's years (any when `year` <= 0).
pub fn listen_packs_for(brand: &str, model: &str, year: i32) -> Vec<&'static str> {
    matching_packs(brand, model, year, true)
}

/// The packs that ask the control units and name this car, found like
/// [`listen_packs_for`].
pub fn car_packs_for(brand: &str, model: &str, year: i32) -> Vec<&'static str> {
    matching_packs(brand, model, year, false)
}

fn matching_packs(brand: &str, model: &str, year: i32, listen: bool) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for car in CARS {
        let fits = car.brand.eq_ignore_ascii_case(brand)
            && car.model.eq_ignore_ascii_case(model)
            && (year <= 0 || (car.year_from..=car.year_to).contains(&year));
        let PackRow {
            id, listen: kind, ..
        } = PACKS[car.pack];
        if fits && kind == listen && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// The cars a pack names: brand, model, first and last year.
pub fn listen_pack_cars(name: &str) -> Vec<(&'static str, &'static str, i32, i32)> {
    CARS.iter()
        .filter(|c| PACKS[c.pack].id == name)
        .map(|c| (c.brand, c.model, c.year_from, c.year_to))
        .collect()
}

/// The brand of the cars a pack is for, empty when the pack names none.
pub fn pack_brand(name: &str) -> String {
    match obdb_pack(name) {
        Some(pack) => pack.make.clone(),
        None => listen_pack_cars(name)
            .first()
            .map(|car| car.0.to_string())
            .unwrap_or_default(),
    }
}

/// The packs that fit a car, from the brand and model name of the catalog
/// ("Hyundai", "Kona"). The demo pack is never in it; the caller knows the
/// demo car by its VIN. The packs that name their cars are not in it either,
/// see [`car_packs_for`] and [`listen_packs_for`].
pub fn packs_for_model(brand: &str, model: &str) -> Vec<&'static str> {
    let brand = brand.to_lowercase();
    let model = model.to_lowercase();
    // Pack id, brands, words of the model name.
    const TABLE: [(&str, &[&str], &[&str]); 5] = [
        ("hyundai-ioniq-28", &["hyundai"], &["ioniq"]),
        (
            "hyundai-kona-niro-ev",
            &["hyundai", "kia"],
            &["kona", "niro"],
        ),
        ("nissan-leaf-ze0-aze0", &["nissan"], &["leaf"]),
        ("renault-zoe-ph1", &["renault"], &["zoe"]),
        ("tesla-model3-y", &["tesla"], &["model 3", "model y"]),
    ];
    TABLE
        .iter()
        .filter(|(_, brands, words)| {
            // "Ioniq" is also the first word of the Ioniq 3, 5, 6 and 9, which
            // are other cars with other control units.
            let fits = |w: &&str| match *w {
                "ioniq" => model.contains("ioniq") && !model.contains(|c: char| c.is_ascii_digit()),
                w => model.contains(w),
            };
            brands.iter().any(|b| brand.contains(b)) && words.iter().any(fits)
        })
        .map(|(id, _, _)| *id)
        .filter(|id| find_pack(id).is_some())
        .collect()
}
