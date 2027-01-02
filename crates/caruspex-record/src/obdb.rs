//! Manufacturer values from OBDb (github.com/OBDb): one signal set per car
//! model, converted by tools/gen_obdb.py into packs of custom values, one
//! pack per range of model years in which the same commands apply.
//!
//! The data is not part of the MIT code: it lives in data/obdb/ under
//! CC BY-SA 4.0 (see data/obdb/LICENSE and data/obdb/ATTRIBUTION.md) and is
//! embedded compressed. Only the index of the cars is unpacked and kept; the
//! commands of a car are unpacked when its values are asked for, and only
//! those of the last few cars stay in memory. The file format is described in
//! tools/gen_obdb.py.
//!
//! Signal names stay as OBDb writes them (English); only the pack titles are
//! translated. Keys are [`OBDB_KEY_BASE`] + the position of the value in the
//! data file, so they stay the same within one build.

use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock};

use caruspex_data::pids::PidCategory;
use caruspex_i18n::l;

use crate::custom_pids::{AddressBytes, CustomPid, NoValue, PACK_KEY_BASE, USER_KEY_BASE};

/// Keys of the OBDb values: after the built-in packs, before the imports.
pub const OBDB_KEY_BASE: i32 = PACK_KEY_BASE + 0x1000;

/// Every OBDb pack id starts with this.
pub(crate) const OBDB_PREFIX: &str = "obdb-";

static DATA: &[u8] = include_bytes!("../../../data/obdb/obdb-packs.z");

/// The first bytes of the data file.
const MAGIC: &[u8] = b"OBDB3\n";

/// So many cars stay unpacked: no model of the catalog stands for more OBDb
/// repositories (Audi A3: A3, A3 e-tron, S3 and RS 3).
const CARS_KEPT: usize = 4;

/// One pack: the commands of one OBDb repository for a range of model years.
#[derive(Clone, Debug)]
pub struct ObdbPack {
    /// "obdb-toyota-prius-2016-2022".
    pub id: String,
    /// The OBDb repository, "Toyota-Prius".
    pub repo: String,
    /// Make and model to show, "Toyota", "Prius".
    pub make: String,
    pub model: String,
    /// First and last model year, 0 = open.
    pub year_from: i32,
    pub year_to: i32,
    /// Brand and model of the vehicle catalog the repository stands for.
    pub catalog: Vec<(String, String)>,
    /// Holds traction battery values (state of charge, health, voltage).
    pub ev: bool,
    /// OBDb has a recorded answer of a car in the pack's model years.
    pub recorded: bool,
    /// Number of values.
    pub values: usize,
    repo_index: usize,
    segment: usize,
}

impl ObdbPack {
    /// Whether the pack fits a car of the catalog: same brand and model, and
    /// the model year inside the pack's years (any year when `year` <= 0).
    pub fn fits(&self, brand: &str, model: &str, year: i32) -> bool {
        self.catalog
            .iter()
            .any(|(b, m)| b.eq_ignore_ascii_case(brand) && m.eq_ignore_ascii_case(model))
            && (year <= 0 || self.covers(year))
    }

    pub fn covers(&self, year: i32) -> bool {
        (self.year_from == 0 || year >= self.year_from)
            && (self.year_to == 0 || year <= self.year_to)
    }

    /// "Toyota Prius, model years 2016 to 2022 (OBDb)", active language.
    pub fn title(&self) -> String {
        let name = format!("{} {}", self.make, self.model);
        let from = self.year_from.to_string();
        let to = self.year_to.to_string();
        let pattern = match (self.year_from, self.year_to) {
            (0, 0) => return format!("{name} (OBDb)"),
            (_, 0) => l("%1, ab Modelljahr %2 (OBDb)", "%1, model year %2 on (OBDb)"),
            (0, _) => {
                return l(
                    "%1, bis Modelljahr %2 (OBDb)",
                    "%1, up to model year %2 (OBDb)",
                )
                .replace("%1", &name)
                .replace("%2", &to);
            }
            (a, b) if a == b => l("%1, Modelljahr %2 (OBDb)", "%1, model year %2 (OBDb)"),
            _ => {
                return l(
                    "%1, Modelljahre %2 bis %3 (OBDb)",
                    "%1, model years %2 to %3 (OBDb)",
                )
                .replace("%1", &name)
                .replace("%2", &from)
                .replace("%3", &to);
            }
        };
        pattern.replace("%1", &name).replace("%2", &from)
    }

    /// Where the values come from, shown next to each value.
    pub fn source(&self) -> String {
        format!("OBDb {} (CC BY-SA 4.0)", self.repo)
    }

    /// The note for a pack without any recorded answer of a car in its
    /// model years, in the active language. Empty for the others.
    pub fn unconfirmed_note(&self) -> &'static str {
        if self.recorded {
            ""
        } else {
            l(
                "Unbestätigt: OBDb hat für diese Baujahre keine aufgezeichnete Antwort eines Autos",
                "Unconfirmed: OBDb has no recorded answer of a car of these model years",
            )
        }
    }

    /// Category the values are shown under.
    pub fn category(&self) -> PidCategory {
        if self.ev {
            PidCategory::HybridEv
        } else {
            PidCategory::Custom
        }
    }
}

/// Totals of the import, from the data file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObdbStats {
    /// Car models with at least one value.
    pub vehicles: usize,
    /// OBDb repositories read.
    pub repositories: usize,
    /// Signals imported and skipped (not expressible exactly).
    pub signals: usize,
    pub skipped: usize,
    pub packs: usize,
}

struct Repo {
    /// The compressed list of its commands.
    commands: Range<usize>,
    /// Key of its first value.
    first_key: i32,
    values: usize,
    /// Index of its first pack in `Index::packs`.
    first_pack: usize,
}

/// A compressed part of the file with commands `first..first + count`.
struct Block {
    part: Range<usize>,
    first: usize,
    count: usize,
}

struct Index<'a> {
    /// The file behind the index.
    body: &'a [u8],
    blocks: Vec<Block>,
    repos: Vec<Repo>,
    packs: Vec<ObdbPack>,
    stats: ObdbStats,
}

fn index() -> &'static Index<'static> {
    static INDEX: OnceLock<Index<'static>> = OnceLock::new();
    INDEX.get_or_init(|| build_index(DATA).unwrap_or_else(|e| panic!("data/obdb: {e}")))
}

fn number(text: &str, what: &str) -> Result<usize, String> {
    text.parse::<usize>()
        .map_err(|_| format!("{what} '{text}' is not a number"))
}

fn unpack(bytes: &[u8]) -> Result<Vec<u8>, String> {
    miniz_oxide::inflate::decompress_to_vec_zlib(bytes).map_err(|e| format!("cannot unpack: {e:?}"))
}

fn unpack_text(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(unpack(bytes)?).map_err(|_| "not UTF-8".to_string())
}

fn build_index(file: &[u8]) -> Result<Index<'_>, String> {
    let rest = file.strip_prefix(MAGIC).ok_or("unknown file format")?;
    let (length, rest) = rest.split_first_chunk::<4>().ok_or("file too short")?;
    let length = u32::from_le_bytes(*length) as usize;
    let (packed, body) = rest.split_at_checked(length).ok_or("file too short")?;
    let text = unpack_text(packed)?;
    let part = |offset: &str, length: &str| -> Result<Range<usize>, String> {
        let from = number(offset, "offset")?;
        let part = from..from + number(length, "length")?;
        if part.end > body.len() {
            return Err("file too short".to_string());
        }
        Ok(part)
    };
    let mut index = Index {
        body,
        blocks: Vec::new(),
        repos: Vec::new(),
        packs: Vec::new(),
        stats: ObdbStats::default(),
    };
    let mut key = OBDB_KEY_BASE;
    for (n, line) in text.lines().enumerate() {
        let cells: Vec<&str> = line.split('\t').collect();
        match cells[0] {
            "O" if cells.len() == 6 => {
                index.stats = ObdbStats {
                    vehicles: number(cells[1], "vehicles")?,
                    repositories: number(cells[2], "repositories")?,
                    signals: number(cells[3], "signals")?,
                    skipped: number(cells[4], "skipped")?,
                    packs: number(cells[5], "packs")?,
                };
            }
            "B" if cells.len() == 4 => index.blocks.push(Block {
                part: part(cells[1], cells[2])?,
                first: index.blocks.last().map_or(0, |b| b.first + b.count),
                count: number(cells[3], "commands")?,
            }),
            "R" if cells.len() == 11 => {
                let repo_index = index.repos.len();
                let first_pack = index.packs.len();
                let catalog: Vec<(String, String)> = cells[5]
                    .split(';')
                    .filter_map(|pair| pair.split_once('|'))
                    .map(|(b, m)| (b.to_string(), m.to_string()))
                    .collect();
                let single = !cells[4].contains(',');
                // Bit 0: electric or hybrid; bit 1 + i: no recorded answer
                // for pack i (tools/gen_obdb.py).
                let flags: u64 = cells[6]
                    .parse()
                    .map_err(|_| format!("line {}: flags '{}'", n + 1, cells[6]))?;
                let mut counts = cells[10].split(',');
                for (segment, years) in cells[4].split(',').enumerate() {
                    let (from, to) = years
                        .split_once('-')
                        .ok_or_else(|| format!("line {}: years '{years}'", n + 1))?;
                    let year_from = number(from, "year")? as i32;
                    let year_to = number(to, "year")? as i32;
                    index.packs.push(ObdbPack {
                        id: pack_id(cells[1], year_from, year_to, single),
                        repo: cells[1].to_string(),
                        make: cells[2].to_string(),
                        model: cells[3].to_string(),
                        year_from,
                        year_to,
                        catalog: catalog.clone(),
                        ev: flags & 1 == 1,
                        recorded: segment < 63 && flags >> (segment + 1) & 1 == 0,
                        values: number(counts.next().unwrap_or(""), "values of a pack")?,
                        repo_index,
                        segment,
                    });
                }
                let values = number(cells[9], "values")?;
                index.repos.push(Repo {
                    commands: part(cells[7], cells[8])?,
                    first_key: key,
                    values,
                    first_pack,
                });
                key += values as i32;
            }
            _ => return Err(format!("line {}: unexpected '{line}'", n + 1)),
        }
    }
    if key >= USER_KEY_BASE {
        return Err("too many values for the key range".to_string());
    }
    index.packs.shrink_to_fit();
    Ok(index)
}

// ---------------------------------------------------------------------------
// One car
// ---------------------------------------------------------------------------

/// One command of a car.
struct Command {
    /// Bit i: the command is in the i-th pack of the car.
    mask: u64,
    /// Bit i: OBDb says no car has confirmed it in the years of that pack.
    untested: u64,
    /// Where its C line starts in `Car::text`, the V lines follow.
    at: usize,
    /// Position of its first value among those of the car.
    first: usize,
}

/// The commands of one car, as the text of the data file.
struct Car {
    repo: usize,
    text: String,
    /// In the order of OBDb's file, so the positions of the values rise.
    commands: Vec<Command>,
    /// The values with a short name for the EV page ("SOC"): position in the
    /// car, index of the command, the short name's place in `text`.
    metrics: Vec<(usize, usize, Range<usize>)>,
}

/// A list of numbers, seven bits a byte, lowest first.
fn next_number(bytes: &mut &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = bytes.split_first()?;
        *bytes = rest;
        value |= u64::from(byte & 0x7F) << shift;
        if byte < 0x80 {
            return Some(value);
        }
    }
    None
}

/// The lines of the values below the C line at `at`, with their place.
fn value_lines(text: &str, at: usize) -> impl Iterator<Item = (usize, &str)> {
    let mut at = at;
    text[at..]
        .split_inclusive('\n')
        .map(move |line| {
            let here = at;
            at += line.len();
            (here, line.trim_end_matches('\n'))
        })
        .skip(1)
        .take_while(|(_, line)| line.starts_with("V\t"))
}

fn load_car(index: &Index, repo: usize) -> Result<Car, String> {
    let broken = || format!("commands of car {repo}");
    let list = unpack(&index.body[index.repos[repo].commands.clone()])?;
    let mut list = list.as_slice();
    let mut commands = Vec::new();
    // (number in the file, position in the car)
    let mut wanted: Vec<(usize, usize)> = Vec::new();
    let (mut last, mut mask, mut untested) = (-1i64, 0u64, 0u64);
    while !list.is_empty() {
        let step = next_number(&mut list).ok_or_else(broken)?;
        if step & 1 == 1 {
            mask = next_number(&mut list).ok_or_else(broken)?;
            untested = next_number(&mut list).ok_or_else(broken)?;
        }
        let step = step >> 1;
        let distance = (step >> 1) as i64;
        last += 1 + if step & 1 == 0 {
            distance
        } else {
            -distance - 1
        };
        let number = usize::try_from(last).map_err(|_| broken())?;
        wanted.push((number, commands.len()));
        commands.push(Command {
            mask,
            untested,
            at: usize::MAX,
            first: 0,
        });
    }
    wanted.sort_unstable();

    // One block after the other, and of each only what the car needs.
    let mut text = String::new();
    let mut next = wanted.iter().peekable();
    while let Some(&&(number, _)) = next.peek() {
        let block = index
            .blocks
            .iter()
            .find(|b| (b.first..b.first + b.count).contains(&number))
            .ok_or_else(broken)?;
        let source = unpack_text(&index.body[block.part.clone()])?;
        let mut here = block.first;
        let mut start = 0;
        while start < source.len() {
            let end = source[start..]
                .find("\nC\t")
                .map_or(source.len(), |i| start + i + 1);
            let mut at = usize::MAX;
            while let Some(&(_, position)) = next.next_if(|(n, _)| *n == here) {
                if at == usize::MAX {
                    at = text.len();
                    text.push_str(&source[start..end]);
                }
                commands[position].at = at;
            }
            here += 1;
            start = end;
        }
        if next.peek().is_some_and(|(n, _)| *n == number) {
            return Err(broken());
        }
    }
    text.shrink_to_fit();

    let mut metrics = Vec::new();
    let mut first = 0;
    for (i, command) in commands.iter_mut().enumerate() {
        command.first = first;
        for (at, line) in value_lines(&text, command.at) {
            let name = line[2..].find('\t').ok_or_else(broken)? + 3;
            let end = line[name..].find('\t').ok_or_else(broken)? + name;
            if end > name {
                metrics.push((first, i, at + name..at + end));
            }
            first += 1;
        }
    }
    if first != index.repos[repo].values {
        return Err(broken());
    }
    Ok(Car {
        repo,
        text,
        commands,
        metrics,
    })
}

/// The car of a repository. The last few stay unpacked: the live view asks
/// for the same values again and again.
fn car(repo: usize) -> Arc<Car> {
    static CARS: Mutex<Vec<Arc<Car>>> = Mutex::new(Vec::new());
    let mut cars = CARS.lock().unwrap_or_else(|e| e.into_inner());
    let car = match cars.iter().position(|c| c.repo == repo) {
        Some(at) => cars.remove(at),
        None => {
            if cars.len() >= CARS_KEPT {
                cars.remove(0); // the one not asked for longest
            }
            Arc::new(load_car(index(), repo).unwrap_or_else(|e| panic!("data/obdb: {e}")))
        }
    };
    cars.push(car.clone());
    car
}

fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

fn pack_id(repo: &str, from: i32, to: i32, single: bool) -> String {
    let base = format!("{OBDB_PREFIX}{}", slug(repo));
    if single && from == 0 && to == 0 {
        return base;
    }
    let year = |y: i32| {
        if y == 0 {
            "x".to_string()
        } else {
            y.to_string()
        }
    };
    format!("{base}-{}-{}", year(from), year(to))
}

/// All OBDb packs, by make and model, oldest years first.
pub fn obdb_packs() -> &'static [ObdbPack] {
    &index().packs
}

/// Totals of the import.
pub fn obdb_stats() -> ObdbStats {
    index().stats
}

/// One pack by id.
pub fn obdb_pack(id: &str) -> Option<&'static ObdbPack> {
    if !id.starts_with(OBDB_PREFIX) {
        return None;
    }
    index().packs.iter().find(|p| p.id == id)
}

/// The packs for a car of the vehicle catalog: its brand and model, and the
/// model year when known (0 = all years).
pub fn obdb_packs_for(brand: &str, model: &str, year: i32) -> Vec<&'static ObdbPack> {
    index()
        .packs
        .iter()
        .filter(|p| p.fits(brand, model, year))
        .collect()
}

/// Packs with every word of the query at the start of a word of their make,
/// model or repository ("f150" and "f-150" are the same); a year is also a
/// model year the pack covers. For the CLI.
pub fn obdb_search(query: &str) -> Vec<&'static ObdbPack> {
    let words: Vec<String> = query
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(letters_and_digits)
        .filter(|w| !w.is_empty())
        .collect();
    index()
        .packs
        .iter()
        .filter(|p| {
            words.iter().all(|w| {
                let year = w.parse::<i32>().unwrap_or(0);
                ((1980..2100).contains(&year) && p.covers(year))
                    || [&p.make, &p.model, &p.repo]
                        .iter()
                        .any(|name| starts_a_word(name, w))
            })
        })
        .collect()
}

fn letters_and_digits(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// `word` begins at the start of a word of `name`; separators do not count.
fn starts_a_word(name: &str, word: &str) -> bool {
    let mut inside = false;
    name.char_indices().any(|(at, c)| {
        let start = c.is_alphanumeric() && !inside;
        inside = c.is_alphanumeric();
        start && letters_and_digits(&name[at..]).starts_with(word)
    })
}

/// One value: the `line` of the command with index `command`.
fn build_value(
    index: &Index,
    car: &Car,
    pack: &ObdbPack,
    command: usize,
    position: usize,
    line: &str,
) -> CustomPid {
    let head = car.text[car.commands[command].at..].lines().next();
    let head: Vec<&str> = head.unwrap_or("").split('\t').collect();
    let cells: Vec<&str> = line.split('\t').collect();
    let text = |cells: &[&str], i: usize| cells.get(i).copied().unwrap_or("").to_string();
    let decimal = |i: usize| cells.get(i).and_then(|c| c.parse::<f64>().ok());
    // The EV page finds its values by these short names; the first value of
    // a kind in the pack gets it.
    let metric = text(&cells, 2);
    let first_of_its_kind = !metric.is_empty()
        && !car.metrics.iter().any(|(at, of, name)| {
            *at < position
                && car.commands[*of].mask & (1 << pack.segment) != 0
                && car.text[name.clone()] == metric
        });
    let mut name = text(&cells, 1);
    // A pack without any recorded answer says so as a whole.
    if pack.recorded && car.commands[command].untested & (1 << pack.segment) != 0 {
        name.push_str(" (");
        name.push_str(unconfirmed());
        name.push(')');
    }
    CustomPid {
        name,
        short_name: if first_of_its_kind {
            metric
        } else {
            text(&cells, 1)
        },
        request: text(&head, 1),
        header: text(&head, 2),
        response: text(&head, 3),
        equation: text(&cells, 3),
        min_value: decimal(4).unwrap_or(0.0),
        max_value: decimal(5).unwrap_or(0.0),
        unit: text(&cells, 6),
        pack: pack.id.clone(),
        source: pack.source(),
        key: index.repos[pack.repo_index].first_key + position as i32,
        category: pack.category(),
        session: head
            .get(4)
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .unwrap_or(0),
        address_bytes: head
            .get(5)
            .and_then(|s| u16::from_str_radix(s, 16).ok())
            .map(|both| {
                let [target, tester] = both.to_be_bytes();
                AddressBytes { target, tester }
            }),
        no_value: NoValue {
            from_below: decimal(7),
            from_above: decimal(8),
        },
        is_text: None,
    }
}

fn unconfirmed() -> &'static str {
    l("unbestätigt", "unconfirmed")
}

/// The full name of an OBDb value as it is in English. Only what is added to
/// it is translated; None for a name without that.
pub(crate) fn obdb_english_name(pid: &CustomPid) -> Option<String> {
    if !(OBDB_KEY_BASE..USER_KEY_BASE).contains(&pid.key) {
        return None;
    }
    let name = pid.name.strip_suffix(')')?.strip_suffix(unconfirmed())?;
    Some(format!("{name}unconfirmed)"))
}

/// Builds the values of one pack.
fn build_values(index: &Index, car: &Car, pack: &ObdbPack) -> Vec<CustomPid> {
    let mut out = Vec::with_capacity(pack.values);
    for (i, command) in car.commands.iter().enumerate() {
        if command.mask & (1 << pack.segment) == 0 {
            continue;
        }
        for (n, (_, line)) in value_lines(&car.text, command.at).enumerate() {
            out.push(build_value(index, car, pack, i, command.first + n, line));
        }
    }
    out
}

/// The values of one OBDb pack, empty for an unknown id.
pub fn obdb_pack_pids(id: &str) -> Vec<CustomPid> {
    obdb_pack(id).map_or_else(Vec::new, |pack| {
        build_values(index(), &car(pack.repo_index), pack)
    })
}

/// What a value of a pack says about the traction battery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatteryValue {
    /// State of health in %.
    Health,
    /// State of charge in %.
    Charge,
    /// Voltage of the highest and of the lowest cell, in V or mV.
    HighestCell,
    LowestCell,
}

/// The state of the traction battery in a pack, each kind at most once and
/// only what a recorded answer of a car backs: the used car check judges the
/// battery by them. The two cell voltages come from the same answer or not at
/// all, their difference counts. Values of the extended session are left out:
/// the check never opens one, and they would take the place of a readable one.
pub fn obdb_battery_values(pack: &ObdbPack) -> Vec<(BatteryValue, CustomPid)> {
    if !pack.ev || !pack.recorded {
        return Vec::new();
    }
    let index = index();
    let car = car(pack.repo_index);
    let mut out: Vec<(BatteryValue, CustomPid)> = Vec::new();
    for (i, command) in car.commands.iter().enumerate() {
        if command.mask & (1 << pack.segment) == 0 || command.untested & (1 << pack.segment) != 0 {
            continue;
        }
        let head = car.text[command.at..].lines().next().unwrap_or("");
        if head.split('\t').nth(4).is_some_and(|s| !s.is_empty()) {
            continue;
        }
        let mut add = |kind, n: usize, line| {
            if out.iter().all(|(k, _)| *k != kind) {
                out.push((
                    kind,
                    build_value(index, &car, pack, i, command.first + n, line),
                ));
            }
        };
        let (mut highest, mut lowest) = (None, None);
        for (n, (_, line)) in value_lines(&car.text, command.at).enumerate() {
            let mut cells = line.split('\t').skip(1);
            let name = cells.next().unwrap_or("");
            match cells.next().unwrap_or("") {
                "SOH" => add(BatteryValue::Health, n, line),
                "SOC" => add(BatteryValue::Charge, n, line),
                metric => match cell_extreme(if metric.is_empty() { name } else { metric }) {
                    Some(BatteryValue::HighestCell) if highest.is_none() => {
                        highest = Some((n, line));
                    }
                    Some(BatteryValue::LowestCell) if lowest.is_none() => lowest = Some((n, line)),
                    _ => {}
                },
            }
        }
        if let (Some((high, high_line)), Some((low, low_line))) = (highest, lowest) {
            add(BatteryValue::HighestCell, high, high_line);
            add(BatteryValue::LowestCell, low, low_line);
        }
    }
    out
}

/// "Maximum cell voltage", "HV battery cell voltage, min", "Highest voltage
/// cell value". Only names made of these words: the number of the cell, one of
/// many modules or the 48 V battery are something else.
fn cell_extreme(name: &str) -> Option<BatteryValue> {
    let (mut cell, mut voltage, mut kind) = (false, false, None);
    for word in name
        .split(|c: char| !c.is_alphanumeric() && c != '#')
        .filter(|w| !w.is_empty())
    {
        match word.to_lowercase().as_str() {
            "cell" => cell = true,
            "voltage" | "v" => voltage = true,
            "hv" | "battery" | "value" | "level" => {}
            "max" | "maximum" | "highest" => kind = Some(BatteryValue::HighestCell),
            "min" | "minimum" | "lowest" => kind = Some(BatteryValue::LowestCell),
            _ => return None,
        }
    }
    kind.filter(|_| cell && voltage)
}

/// The OBDb value with this key, as part of the first pack that holds it.
pub fn obdb_pid(key: i32) -> Option<CustomPid> {
    if !(OBDB_KEY_BASE..USER_KEY_BASE).contains(&key) {
        return None;
    }
    let index = index();
    let at = index
        .repos
        .partition_point(|r| r.first_key + r.values as i32 <= key);
    let repo = index.repos.get(at)?;
    let position = usize::try_from(key - repo.first_key).ok()?;
    let car = car(at);
    // The last command that starts at or before the value holds it.
    let command = car
        .commands
        .partition_point(|c| c.first <= position)
        .checked_sub(1)?;
    let Command {
        mask, at, first, ..
    } = car.commands[command];
    let pack = index
        .packs
        .get(repo.first_pack + mask.trailing_zeros() as usize)?;
    let (_, line) = value_lines(&car.text, at).nth(position - first)?;
    Some(build_value(index, &car, pack, command, position, line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_lower_case_words_with_the_years() {
        assert_eq!(
            pack_id("Toyota-Prius", 2016, 2022, false),
            "obdb-toyota-prius-2016-2022"
        );
        assert_eq!(
            pack_id("Volkswagen-ID.4", 2021, 0, false),
            "obdb-volkswagen-id-4-2021-x"
        );
        assert_eq!(pack_id("Kia-EV6", 0, 0, true), "obdb-kia-ev6");
    }

    /// The file tools/gen_obdb.py writes: the index, the parts behind it.
    fn pack_file(index: &str, parts: &[&[u8]]) -> Vec<u8> {
        let pack = |data: &[u8]| miniz_oxide::deflate::compress_to_vec_zlib(data, 6);
        let mut text = index.to_string();
        let mut body = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let packed = pack(part);
            text = text.replace(
                &format!("<{i}>"),
                &format!("{}\t{}", body.len(), packed.len()),
            );
            body.extend(packed);
        }
        let packed = pack(text.as_bytes());
        let mut file = MAGIC.to_vec();
        file.extend((packed.len() as u32).to_le_bytes());
        file.extend(packed);
        file.extend(body);
        file
    }

    #[test]
    fn a_small_data_file_is_read() {
        let one = "C\t220101\t7E4\t7EC\n\
                   V\tState of charge\tSOC\tA/2\t0\t100\t%\n";
        let two = "C\t22DC98\t6F1\t629\t\t29F1\n\
                   V\tTire pressure\t\tA/10\t0\t25.5\tbar\t0\t25.5\n\
                   V\tState of charge 2\tSOC\tB\t0\t255\t%\t\t255\n\
                   C\t22114E\t7E0\t7E8\t03\n\
                   V\tSoot\t\tA\t0\t255\tg\n";
        // The car's commands are 0 in both packs, then 2 and 1 in the second.
        // In the first no car has confirmed command 0.
        // Flags 5: electric (bit 0), no recorded answer for the second pack
        // (bit 2).
        let commands = [1, 3, 1, 1 + 2 * 2, 2, 0, 2 * 3];
        let file = pack_file(
            "O\t1\t1\t4\t1\t2\n\
             B\t<0>\t1\n\
             B\t<1>\t2\n\
             R\tAcme-Rocket\tAcme\tRocket\t2010-2014,2015-0\tAcme|Rocket\t5\t<2>\t4\t1,4\n",
            &[one.as_bytes(), two.as_bytes(), &commands],
        );
        let index = build_index(&file).unwrap();
        assert_eq!(index.stats.signals, 4);
        assert_eq!(index.packs.len(), 2);
        assert_eq!(index.packs[0].id, "obdb-acme-rocket-2010-2014");
        assert_eq!(index.packs[1].id, "obdb-acme-rocket-2015-x");
        assert_eq!(index.packs[0].values, 1);
        assert_eq!(index.packs[1].values, 4);
        assert!(index.packs[0].ev && index.packs[1].ev);
        assert!(index.packs[0].recorded && index.packs[0].unconfirmed_note().is_empty());
        assert!(!index.packs[1].recorded && !index.packs[1].unconfirmed_note().is_empty());
        assert!(index.packs[1].fits("Acme", "Rocket", 2020));
        assert!(!index.packs[0].fits("Acme", "Rocket", 2020));
        let car = load_car(&index, 0).unwrap();
        let early = build_values(&index, &car, &index.packs[0]);
        assert_eq!(early.len(), 1);
        assert_eq!(early[0].short_name, "SOC");
        assert!(early[0].name.starts_with("State of charge ("));
        assert_eq!(early[0].key, OBDB_KEY_BASE);
        assert_eq!(early[0].address_bytes, None);
        assert_eq!(early[0].no_value, NoValue::default());
        let late = build_values(&index, &car, &index.packs[1]);
        let names: Vec<&str> = late.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "State of charge",
                "Soot",
                "Tire pressure",
                "State of charge 2"
            ]
        );
        assert_eq!(late[1].session, 0x03);
        assert_eq!(late[1].address_bytes, None);
        let tire = &late[2];
        assert_eq!(tire.key, OBDB_KEY_BASE + 2);
        assert_eq!(tire.pack, "obdb-acme-rocket-2015-x");
        assert_eq!((tire.session, tire.response.as_str()), (0, "629"));
        assert_eq!(
            tire.address_bytes,
            Some(AddressBytes {
                target: 0x29,
                tester: 0xF1
            })
        );
        assert!(tire.no_value.covers(0.0) && tire.no_value.covers(25.5));
        assert!(!tire.no_value.covers(0.1));
        // Only the first value of a kind carries the short name.
        assert_eq!(late[3].short_name, "State of charge 2");
        assert!(!late[3].no_value.covers(0.0) && late[3].no_value.covers(255.0));

        // A damaged file is an error, never a wrong value.
        assert!(build_index(&file[1..]).is_err());
        assert!(build_index(&file[..file.len() - 1]).is_err());
    }
}
