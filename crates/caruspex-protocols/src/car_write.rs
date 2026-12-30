//! Writing to a car, step by step: is it the right car, may it be done now,
//! what would change, save the old value, write once, read back.
//!
//! What may be written at all is the fixed list in [`caruspex_link::writes`],
//! and the driver sends nothing else. This module is the order around it,
//! and the types keep it: only [`prepare`] and [`prepare_undo`] make a
//! [`Preview`], and only [`Preview::confirm`] writes, which checks everything
//! once more and has the old value on the disk before the first byte goes
//! out.
//!
//! Nothing is tried twice. When the answer is missing, the control unit is
//! read and the result says what it holds, not what was hoped for.
//!
//! So far this works on the demo car only, and nothing here was tried on a
//! real one. The limits of the checks (12.2 V, 0.3 V, 20 readings) are
//! cautious guesses and come from no source.

mod record;

use std::time::{Duration, Instant};

use caruspex_data::ecu_addresses::EcuDefinition;
use caruspex_i18n::l;
use caruspex_link::timing::sleep_ms;
use caruspex_link::writes::{CarWrite, WRITES, WriteAnswer, WriteId, WriteValue};
use caruspex_link::{Elm327, ElmStatus};

pub use record::{RecordFolder, WriteRecord, WriteState, is_record_file};

use crate::obd2::Obd2;
use crate::uds::{DEFAULT_UDS_TIMEOUT_MS, Uds};

/// A preview is good for this long, then everything is checked anew.
pub const PREVIEW_SECONDS: u64 = 30;
/// How often and with what pause the unit is read again while it still holds
/// the old value: 5 seconds, the usual limit for a unit that said it is
/// still working (P2* of UDS).
const LATE_READINGS: u32 = 10;
const LATE_PAUSE_MS: u64 = 500;
const LOWEST_VOLTS: f64 = 12.2;
const LARGEST_DROP: f64 = 0.3;
const LINK_READINGS: usize = 20;

/// What is checked before a write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckKind {
    /// The car gave its VIN and it is the one the entry is for.
    Car,
    /// The control unit gave its part number and it is the right one. It
    /// only answers with the ignition on.
    Unit,
    /// The adapter does not say yes to a command that does not exist.
    Adapter,
    /// The engine is off.
    Engine,
    /// The car stands still.
    Standing,
    Battery,
    /// The same answer many times in a row.
    Link,
}

impl CheckKind {
    pub fn key(self) -> &'static str {
        match self {
            CheckKind::Car => "car",
            CheckKind::Unit => "unit",
            CheckKind::Adapter => "adapter",
            CheckKind::Engine => "engine",
            CheckKind::Standing => "standing",
            CheckKind::Battery => "battery",
            CheckKind::Link => "link",
        }
    }
}

/// The result of one check. A value that could not be read counts as not ok.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub kind: CheckKind,
    pub ok: bool,
    /// What was found, in the active language.
    pub text: String,
}

/// Why nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// At least one check failed. All results, in order.
    Checks(Vec<Check>),
    /// Anything else, as a sentence.
    Because(String),
}

/// Named so that tools/i18n_rust.py finds the texts.
fn text(de: &'static str, en: &'static str) -> Stopped {
    Stopped::Because(l(de, en).to_string())
}

/// What a write would do. Nothing was written, and nothing will be without
/// [`Preview::confirm`].
#[derive(Clone, Debug)]
pub struct Preview {
    write: WriteId,
    value: WriteValue,
    vin: String,
    before: [u8; 4],
    target: [u8; 4],
    undoes: Option<u64>,
    checks: Vec<Check>,
    made: Instant,
}

impl Preview {
    pub fn write(&self) -> WriteId {
        self.write
    }
    pub fn before(&self) -> [u8; 4] {
        self.before
    }
    pub fn target(&self) -> [u8; 4] {
        self.target
    }
    pub fn undoes(&self) -> Option<u64> {
        self.undoes
    }
    pub fn checks(&self) -> &[Check] {
        &self.checks
    }

    /// The user said yes to this preview. Checks everything again, saves the
    /// old value, writes once and reads back. `Err` means that nothing was
    /// sent. The record says what the control unit holds now.
    pub fn confirm(
        self,
        elm: &mut Elm327,
        folder: &RecordFolder,
        now: u64,
        version: &str,
    ) -> Result<WriteRecord, Stopped> {
        self.confirm_at(Instant::now(), elm, folder, now, version)
    }

    /// [`Preview::confirm`] with the time of the click, for the tests.
    pub fn confirm_at(
        self,
        clicked: Instant,
        elm: &mut Elm327,
        folder: &RecordFolder,
        now: u64,
        version: &str,
    ) -> Result<WriteRecord, Stopped> {
        if clicked.saturating_duration_since(self.made) > Duration::from_secs(PREVIEW_SECONDS) {
            return Err(text(
                "Nichts geschrieben: Die Vorschau ist zu alt. Bitte neu prüfen.",
                "Nothing written: the preview is too old. Please check again.",
            ));
        }
        // Between preview and click the engine may have been started, the
        // cable moved to another car or the value changed.
        let found = look(elm, self.write)?;
        if found.vin != self.vin || found.value != self.before {
            return Err(text(
                "Nichts geschrieben: Im Steuergerät steht jetzt etwas anderes als in der Vorschau.",
                "Nothing written: the control unit now holds something else than in the preview.",
            ));
        }
        let mut record = WriteRecord {
            time: folder.free_number(now),
            write: self.write,
            vin: found.vin,
            part_number: found.part_number,
            before: self.before,
            target: self.target,
            after: None,
            faults_before: found.faults,
            faults_after: Vec::new(),
            state: WriteState::Writing,
            refused: None,
            undoes: self.undoes,
            version: version.to_string(),
        };
        // On the disk as "writing" before anything is sent: after a crash or
        // a pulled cable the file says that the unit has to be read.
        folder.save(&record).map_err(Stopped::Because)?;

        let answer = elm.write_to_car(self.write, self.value);
        if let WriteAnswer::NotSent(why) = answer {
            record.state = WriteState::NotWritten;
            record.after = Some(record.before);
            let _ = folder.save(&record);
            return Err(Stopped::Because(why));
        }
        if let WriteAnswer::Refused(code) = answer {
            record.refused = Some(code);
        }
        read_result(elm, &mut record);
        if record.state == WriteState::NotWritten && record.refused.is_none() {
            // It may still be working on it. The record stays open, and a
            // later connection finds out.
            record.state = WriteState::Unknown;
        }
        // The answer does not count, only what was read. When this last save
        // fails, the file still says "writing" and the unit is read again at
        // the next connection.
        let _ = folder.save(&record);
        close_undone(folder, &record);
        Ok(record)
    }
}

/// An old value is back in the unit: the write it takes back is over.
fn close_undone(folder: &RecordFolder, record: &WriteRecord) {
    if record.state == WriteState::Done
        && let Some(mut old) = record.undoes.and_then(|n| folder.load(n))
    {
        old.state = WriteState::PutBack;
        let _ = folder.save(&old);
    }
}

/// Reads the value again and puts what it means into the record. While the
/// old value is still there and the unit did not refuse, it is read again
/// for a while: a unit may write after it was asked.
fn read_result(elm: &mut Elm327, record: &mut WriteRecord) {
    let entry = record.write.entry();
    let mut uds = Uds::new(elm);
    let selected = uds.select(&definition(entry)).is_ok();
    let mut value = None;
    for round in 0..=LATE_READINGS {
        if round > 0 {
            sleep_ms(LATE_PAUSE_MS);
        }
        value = selected.then(|| read_value(&mut uds, entry).ok()).flatten();
        let still_old = value == Some(record.before) && record.before != record.target;
        if !still_old || record.refused.is_some() {
            break;
        }
    }
    record.after = value;
    record.state = match value {
        // Refused, and nothing changed, even if the target was there before.
        Some(v) if record.refused.is_some() && v == record.before => WriteState::NotWritten,
        // Before "not written": the old value may be the target already.
        Some(v) if v == record.target => WriteState::Done,
        Some(v) if v == record.before => WriteState::NotWritten,
        Some(_) => WriteState::Different,
        None => WriteState::Unknown,
    };
    if value.is_some() {
        record.faults_after = fault_codes(&mut uds).unwrap_or_default();
    }
}

fn definition(entry: &CarWrite) -> EcuDefinition {
    caruspex_data::ecu_addresses::ecu_from_ids(entry.request, entry.response, false, entry.key)
}

fn read_value(uds: &mut Uds<'_>, entry: &CarWrite) -> Result<[u8; 4], String> {
    let answer = uds.request(&entry.read_request(), DEFAULT_UDS_TIMEOUT_MS)?;
    match answer.as_slice() {
        [high, low, value @ ..] if [*high, *low] == entry.did => <[u8; 4]>::try_from(value).ok(),
        _ => None,
    }
    .ok_or_else(|| {
        l(
            "Das Steuergerät antwortet anders als erwartet.",
            "The control unit answers differently from what was expected.",
        )
        .to_string()
    })
}

fn read_part_number(uds: &mut Uds<'_>) -> Option<String> {
    let answer = uds
        .request(&[0x22, 0xF1, 0x87], DEFAULT_UDS_TIMEOUT_MS)
        .ok()?;
    let text = answer.strip_prefix(&[0xF1, 0x87])?;
    Some(String::from_utf8_lossy(text).trim().to_string())
}

fn fault_codes(uds: &mut Uds<'_>) -> Option<Vec<String>> {
    let list = uds.read_dtcs(0xFF).ok()?;
    Some(list.into_iter().map(|d| d.code).collect())
}

/// What was found in the car while everything was checked.
struct Found {
    vin: String,
    part_number: String,
    value: [u8; 4],
    faults: Vec<String>,
    checks: Vec<Check>,
}

/// Goes through every check and reads the value. `Err` with all results when
/// one of them fails.
fn look(elm: &mut Elm327, write: WriteId) -> Result<Found, Stopped> {
    let entry = write.entry();
    if !elm.can_write() {
        return Err(text(
            "Nicht gesendet: Schreiben geht bisher nur am Demo-Auto.",
            "Not sent: so far, writing only works on the demo car.",
        ));
    }
    let mut checks = Vec::new();
    let mut add = |kind, ok, text: String| {
        checks.push(Check { kind, ok, text });
        ok
    };
    let not_read = || l("Nicht lesbar.", "Could not be read.").to_string();

    // The car itself has to say who it is; a car chosen in the garage or in
    // the catalog does not count.
    let vin = Obd2::new(elm).read_vin().trim().to_string();
    add(
        CheckKind::Car,
        vin == entry.vin,
        if vin.is_empty() {
            not_read()
        } else if vin == entry.vin {
            l("Demo-Auto", "Demo car").to_string()
        } else {
            l("Ein anderes Auto.", "Another car.").to_string()
        },
    );

    // An adapter that says "OK" to everything would also say it here.
    let made_up = elm.send("ATQX", 1500);
    let refuses =
        made_up.status == ElmStatus::Ok && made_up.lines.first().is_some_and(|s| s.trim() == "?");
    add(
        CheckKind::Adapter,
        refuses,
        if refuses {
            l(
                "Lehnt einen erfundenen Befehl ab, so wie es sein soll.",
                "Refuses a command that does not exist, as it should.",
            )
        } else {
            l(
                "Lehnt einen erfundenen Befehl nicht ab. Auf seine Antworten ist kein Verlass.",
                "Does not refuse a command that does not exist. Its answers cannot be relied on.",
            )
        }
        .to_string(),
    );

    for (kind, pid, unit) in [
        (CheckKind::Engine, 0x0C, "1/min"),
        (CheckKind::Standing, 0x0D, "km/h"),
    ] {
        let value = Obd2::new(elm).read_live(pid).map(|v| v.value);
        add(
            kind,
            value == Some(0.0),
            value.map_or_else(not_read, |value| format!("{value:.0} {unit}")),
        );
    }

    let volts: Vec<f64> = (0..3).filter_map(|_| battery_volts(elm)).collect();
    let low = volts.iter().copied().fold(f64::INFINITY, f64::min);
    let high = volts.iter().copied().fold(0.0, f64::max);
    add(
        CheckKind::Battery,
        volts.len() == 3 && low >= LOWEST_VOLTS && high - low <= LARGEST_DROP,
        if volts.is_empty() {
            not_read()
        } else {
            format!("{low:.1} V")
        },
    );

    let mut uds = Uds::new(elm);
    let selected = uds.select(&definition(entry)).is_ok();
    let part_number = selected.then(|| read_part_number(&mut uds)).flatten();
    let right_unit = part_number.as_deref() == Some(entry.part_number);
    add(
        CheckKind::Unit,
        right_unit,
        part_number.clone().unwrap_or_else(not_read),
    );
    let steady = right_unit
        && (0..LINK_READINGS).all(|_| read_part_number(&mut uds).as_ref() == part_number.as_ref());
    add(
        CheckKind::Link,
        steady,
        if steady {
            l("20 gleiche Antworten", "20 equal answers").to_string()
        } else {
            l("Nicht stabil.", "Not steady.").to_string()
        },
    );
    if checks.iter().any(|c| !c.ok) {
        return Err(Stopped::Checks(checks));
    }

    // Twice, and both times the same.
    let first = read_value(&mut uds, entry).map_err(Stopped::Because)?;
    let second = read_value(&mut uds, entry).map_err(Stopped::Because)?;
    let faults = fault_codes(&mut uds);
    let (true, Some(faults)) = (first == second, faults) else {
        return Err(text(
            "Der alte Wert ließ sich nicht sicher lesen. Ohne ihn wird nichts geschrieben.",
            "The old value could not be read for certain. Without it nothing is written.",
        ));
    };
    Ok(Found {
        vin,
        part_number: part_number.unwrap_or_default(),
        value: first,
        faults,
        checks,
    })
}

fn battery_volts(elm: &mut Elm327) -> Option<f64> {
    let answer = elm.send("ATRV", 1000);
    let volts: f64 = answer
        .lines
        .first()?
        .trim()
        .trim_end_matches(['V', 'v'])
        .trim()
        .parse()
        .ok()?;
    (3.0..32.0).contains(&volts).then_some(volts)
}

/// Checks everything and shows what an entry of the list would change.
/// Sends nothing that writes.
pub fn prepare(elm: &mut Elm327, write: WriteId) -> Result<Preview, Stopped> {
    let found = look(elm, write)?;
    // What cannot be put back later is not replaced.
    if !write.entry().in_range(found.value) {
        return Err(text(
            "Nichts geschrieben: Der alte Wert liegt außerhalb des erlaubten Bereichs und ließe sich nicht zurückschreiben.",
            "Nothing written: the old value is outside the permitted range and could not be put back.",
        ));
    }
    Ok(Preview {
        write,
        value: WriteValue::Reset,
        vin: found.vin,
        before: found.value,
        target: write.entry().reset,
        undoes: None,
        checks: found.checks,
        made: Instant::now(),
    })
}

/// The same for putting an old value back. The record comes from a file, so
/// it has to fit in every way: this car, this control unit, a value within
/// the range, and the unit still holds what Caruspex wrote.
pub fn prepare_undo(
    elm: &mut Elm327,
    folder: &RecordFolder,
    number: u64,
) -> Result<Preview, Stopped> {
    let Some(record) = folder.load(number) else {
        return Err(text(
            "Nichts geschrieben: Die Sicherung fehlt oder ist beschädigt.",
            "Nothing written: the backup is missing or damaged.",
        ));
    };
    if !matches!(record.state, WriteState::Done | WriteState::Different) {
        return Err(text(
            "Hier gibt es nichts zurückzunehmen.",
            "There is nothing to undo here.",
        ));
    }
    let entry = record.write.entry();
    let found = look(elm, record.write)?;
    if record.vin != found.vin
        || record.part_number != found.part_number
        || !entry.in_range(record.before)
    {
        return Err(text(
            "Nichts geschrieben: Die Sicherung passt nicht zu diesem Auto.",
            "Nothing written: the backup does not belong to this car.",
        ));
    }
    if record.after != Some(found.value) {
        return Err(text(
            "Nichts geschrieben: Der Wert wurde seitdem von jemand anderem geändert.",
            "Nothing written: somebody else has changed the value since.",
        ));
    }
    Ok(Preview {
        write: record.write,
        value: WriteValue::PutBack(record.before),
        vin: found.vin,
        before: found.value,
        target: record.before,
        undoes: Some(number),
        checks: found.checks,
        made: Instant::now(),
    })
}

/// Reads the control unit for every write of this car whose end is not known
/// (the cable came off, the program ended) and notes what it holds. Only
/// reads, and only when there is something to find out. Returns the records
/// that changed.
pub fn settle_open(elm: &mut Elm327, folder: &RecordFolder) -> Vec<WriteRecord> {
    let mut out = Vec::new();
    if !elm.can_write() {
        return out;
    }
    let mut open: Vec<WriteRecord> = WRITES
        .iter()
        .flat_map(|w| folder.list(w.vin).0)
        .filter(|r| r.state.open())
        .collect();
    if open.is_empty() {
        return out;
    }
    let vin = Obd2::new(elm).read_vin();
    open.retain(|r| r.vin == vin.trim());
    for mut record in open {
        read_result(elm, &mut record);
        if record.state != WriteState::Unknown && folder.save(&record).is_ok() {
            close_undone(folder, &record);
            out.push(record);
        }
    }
    out
}
