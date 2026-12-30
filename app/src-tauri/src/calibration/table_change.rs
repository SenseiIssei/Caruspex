//! Apply, restore and delete of calibration curves as transactions.
//!
//! Preparing writes only `table-change.json`: the curve is not marked as
//! applied or restored yet. The interface then saves its whole garage, with a
//! receipt of the change in the same write. Only after that save does the
//! curve change its stored state. A journal left by a stop of the app is
//! finished when the garage holds its receipt, and dropped otherwise.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{BuildHasher, RandomState};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::calibration::fit_store::{PreviousTableBackup, StoredProposal, apply_refusal};
use crate::calibration::store::{changing, curve_configs, curve_dir, folder, read_curve};
use crate::garage::{self, GarageCar};
use crate::settings::write_atomically;

pub(crate) type Table = Vec<[f64; 2]>;
pub(crate) const JOURNAL: &str = "table-change.json";
const PREVIOUS: &str = "previous_table.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Action {
    Apply,
    Restore,
    Delete,
}

/// The table the user agreed to replace, after being told it was edited by
/// hand. A wrapper so that no table is a value too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Approval {
    pub table: Option<Table>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChangeRef {
    pub car_id: String,
    pub curve_name: String,
    pub id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Prepared {
    /// The change for the interface to save. None for a conflict, and for a
    /// delete that needed no change of the garage and is done already.
    pub id: Option<String>,
    /// The table was edited by hand. Nothing was written; ask the user.
    pub conflict: bool,
    pub before: Option<Table>,
    pub after: Option<Table>,
    /// Tables edited by hand, kept under names of their own in the same car.
    pub copies: BTreeMap<String, Table>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Journal {
    change: ChangeRef,
    action: Action,
    before: Option<Table>,
    after: Option<Table>,
    copies: BTreeMap<String, Table>,
    next_backup: Option<PreviousTableBackup>,
    proposal: Option<Table>,
}

fn new_id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let random = RandomState::new().hash_one(n);
    format!("{random:016x}-{n:x}")
}

fn read_bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Cannot read {}: {e}", path.display())),
    }
}

fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Cannot remove {}: {e}", path.display())),
    }
}

pub(crate) fn exists(path: &Path) -> Result<bool, String> {
    path.try_exists()
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))
}

/// The backup of a curve. A backup that cannot be read is an error: it may be
/// the only copy of a table and is never written over or deleted.
pub(crate) fn strict_backup(dir: &Path) -> Result<Option<PreviousTableBackup>, String> {
    let path = dir.join(PREVIOUS);
    let Some(bytes) = read_bytes(&path)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes).map(Some).map_err(|e| {
        format!(
            "The saved previous table {} cannot be read: {e}. Nothing was changed.",
            path.display()
        )
    })
}

fn read_journal(dir: &Path) -> Result<Option<Journal>, String> {
    let path = dir.join(JOURNAL);
    let Some(bytes) = read_bytes(&path)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes).map(Some).map_err(|e| {
        format!(
            "The unfinished calibration change {} cannot be read: {e}. Nothing was changed.",
            path.display()
        )
    })
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    write_atomically(path, &bytes)
}

/// Folders with a journal, per garage, so that an ordinary save does not scan
/// the calibration folder.
static TRACKED: Mutex<BTreeMap<PathBuf, BTreeSet<PathBuf>>> = Mutex::new(BTreeMap::new());

fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    match fs::read_dir(dir) {
        Ok(list) => {
            let mut out = Vec::new();
            for entry in list {
                out.push(entry.map_err(|e| e.to_string())?.path());
            }
            Ok(out)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("Cannot read {}: {e}", dir.display())),
    }
}

fn tracked(garage_path: &Path) -> Result<Vec<PathBuf>, String> {
    let mut all = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
    if !all.contains_key(garage_path) {
        let mut found = BTreeSet::new();
        for car in entries(&folder(garage_path))? {
            if !car.is_dir() {
                continue;
            }
            for curve in entries(&car)? {
                if curve.join(JOURNAL).is_file() && !is_deleted_dir(&curve) {
                    found.insert(curve);
                }
            }
        }
        all.insert(garage_path.to_path_buf(), found);
    }
    let set = all.get_mut(garage_path).expect("tracked garage");
    set.retain(|dir| dir.join(JOURNAL).is_file());
    Ok(set.iter().cloned().collect())
}

fn track(garage_path: &Path, dir: &Path, on: bool) {
    let mut all = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(set) = all.get_mut(garage_path) {
        if on {
            set.insert(dir.to_path_buf());
        } else {
            set.remove(dir);
        }
    }
}

fn drop_journal(garage_path: &Path, dir: &Path) -> Result<(), String> {
    remove(&dir.join(JOURNAL))?;
    track(garage_path, dir, false);
    Ok(())
}

/// A folder renamed away when its curve was deleted.
pub(crate) fn is_deleted_dir(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.contains(".deleted-"))
}

/// Takes the curve away in one step: renaming fails as a whole, while
/// removing a folder can stop half way.
pub(crate) fn remove_curve_dir(dir: &Path) -> Result<(), String> {
    if !exists(dir)? {
        return Ok(());
    }
    let name = dir
        .file_name()
        .ok_or_else(|| format!("Cannot delete {}", dir.display()))?
        .to_string_lossy()
        .into_owned();
    let gone = dir.with_file_name(format!("{name}.deleted-{}", new_id()));
    fs::rename(dir, &gone).map_err(|e| format!("Cannot delete curve: {e}"))?;
    if let Err(e) = fs::remove_dir_all(&gone) {
        eprintln!("{}: {e}", gone.display());
    }
    Ok(())
}

fn find_car<'a>(cars: &'a [GarageCar], car_id: &str) -> Option<&'a GarageCar> {
    if car_id.is_empty() {
        return None;
    }
    cars.iter()
        .find(|c| c.id == car_id)
        .or_else(|| cars.iter().find(|c| c.vin == car_id))
}

fn matches_target(car: &GarageCar, j: &Journal) -> bool {
    car.lookup_tables.get(&j.change.curve_name) == j.after.as_ref()
        && j.copies
            .iter()
            .all(|(name, table)| car.lookup_tables.get(name) == Some(table))
}

/// Prepares a change. The caller shows the result to the interface; only a
/// later save of the garage carries it out.
pub(crate) fn prepare(
    garage_path: &Path,
    car_id: &str,
    car: Option<&GarageCar>,
    curve_name: &str,
    action: Action,
    approved: Option<&Approval>,
) -> Result<Prepared, String> {
    let _changing = changing();
    let base = folder(garage_path);
    let dir = curve_dir(&base, car_id, curve_name);
    if !dir.is_dir() && action == Action::Delete {
        return Ok(Prepared::default());
    }
    tracked(garage_path)?;
    if exists(&dir.join(JOURNAL))? {
        // Finish or drop what an earlier change left, if its save is already
        // decided? Not while the interface may still save it.
        return Err(format!(
            "Another change of the curve '{curve_name}' is not finished. Nothing was changed."
        ));
    }
    let backup = strict_backup(&dir)?;
    if action == Action::Delete && backup.is_none() {
        remove_curve_dir(&dir)?;
        return Ok(Prepared::default());
    }
    let car = car.ok_or_else(|| format!("Car '{car_id}' not found in garage."))?;
    if car_id.is_empty() || (car.id != car_id && car.vin != car_id) {
        return Err(format!(
            "Car '{car_id}' does not match the car of the Garage."
        ));
    }
    let before = car.lookup_tables.get(curve_name).cloned();

    let mut proposal = None;
    let (after, next_backup) = match action {
        Action::Apply => {
            let bytes = read_bytes(&dir.join("proposal.json"))?.ok_or_else(|| {
                "No proposed curve to apply. Calculate a curve first.".to_string()
            })?;
            let p: StoredProposal = serde_json::from_slice(&bytes)
                .map_err(|e| format!("Cannot read the proposed curve: {e}"))?;
            if read_curve(&base, car_id, curve_name).0.is_none() {
                return Err(format!("Curve '{curve_name}' not found."));
            }
            if let Some(why) = apply_refusal(&base, car_id, car, curve_name) {
                return Err(why);
            }
            // The table from before the first apply stays the one to go back
            // to. A table edited by hand since is kept as a copy below.
            let next = PreviousTableBackup {
                had_table: backup.as_ref().map_or(before.is_some(), |b| b.had_table),
                points: backup
                    .as_ref()
                    .map_or_else(|| before.clone().unwrap_or_default(), |b| b.points.clone()),
                applied: Some(p.table.clone()),
            };
            proposal = Some(p.table.clone());
            (Some(p.table), Some(next))
        }
        Action::Restore | Action::Delete => {
            let b = backup
                .as_ref()
                .ok_or_else(|| "No previous table backup to restore.".to_string())?;
            (b.had_table.then(|| b.points.clone()), None)
        }
    };

    let edited = backup.as_ref().is_some_and(|b| {
        before.is_some() && before != after && b.applied.as_ref() != before.as_ref()
    });
    let mut copies = BTreeMap::new();
    if edited {
        if approved.is_none_or(|a| a.table != before) {
            return Ok(Prepared {
                id: None,
                conflict: true,
                before,
                after,
                copies,
            });
        }
        let current = before.clone().expect("an edited table is there");
        let curves: BTreeSet<String> = curve_configs(&base, car_id)
            .into_iter()
            .map(|c| c.name)
            .collect();
        let mut n = 1;
        let name = loop {
            let candidate = format!("{curve_name}_saved_{n}");
            if !car.lookup_tables.contains_key(&candidate)
                && !curves.contains(&candidate)
                && !exists(&curve_dir(&base, car_id, &candidate))?
            {
                break candidate;
            }
            n += 1;
        };
        copies.insert(name, current);
    }

    let id = new_id();
    let journal = Journal {
        change: ChangeRef {
            car_id: car_id.to_string(),
            curve_name: curve_name.to_string(),
            id: id.clone(),
        },
        action,
        before: before.clone(),
        after: after.clone(),
        copies: copies.clone(),
        next_backup,
        proposal,
    };
    write_json(&dir.join(JOURNAL), &journal)?;
    track(garage_path, &dir, true);
    Ok(Prepared {
        id: Some(id),
        conflict: false,
        before,
        after,
        copies,
    })
}

/// Carries out the calibration side, after the garage was saved.
fn commit(garage_path: &Path, dir: &Path, j: &Journal) -> Result<(), String> {
    match j.action {
        Action::Apply => {
            let backup = j
                .next_backup
                .as_ref()
                .ok_or_else(|| "The calibration change has no backup.".to_string())?;
            write_json(&dir.join(PREVIOUS), backup)?;
        }
        Action::Restore => crate::settings::may_write(&dir.join(PREVIOUS))
            .and_then(|()| remove(&dir.join(PREVIOUS)))?,
        Action::Delete => {
            remove_curve_dir(dir)?;
            track(garage_path, dir, false);
            return Ok(());
        }
    }
    // The change is done. What is left over is cleaned up; a newer proposal,
    // calculated meanwhile, stays.
    if j.action == Action::Apply
        && let Ok(Some(bytes)) = read_bytes(&dir.join("proposal.json"))
        && let Ok(p) = serde_json::from_slice::<StoredProposal>(&bytes)
        && j.proposal.as_ref() == Some(&p.table)
        && let Err(e) = remove(&dir.join("proposal.json"))
    {
        eprintln!("{}: {e}", dir.display());
    }
    if let Err(e) = drop_journal(garage_path, dir) {
        eprintln!("{}: {e}", dir.display());
    }
    Ok(())
}

/// Saves the garage that the interface sent, and with it the calibration
/// change it names.
pub(crate) fn save_garage(
    garage_path: &Path,
    cars: &[GarageCar],
    change: Option<&ChangeRef>,
) -> Result<(), String> {
    let _changing = changing();
    let base = folder(garage_path);
    let pending = tracked(garage_path)?;
    if change.is_none() && pending.is_empty() {
        return garage::save(garage_path, cars);
    }

    let current = if pending.is_empty() {
        Vec::new()
    } else {
        match garage::receipts(garage_path) {
            Ok(r) => r,
            Err(e) if change.is_some() => return Err(e),
            Err(e) => {
                eprintln!("{}: {e}", garage_path.display());
                Vec::new()
            }
        }
    };
    let mut receipts = Vec::new();
    for dir in &pending {
        if let Ok(Some(j)) = read_journal(dir)
            && current.contains(&j.change.id)
        {
            receipts.push(j.change.id);
        }
    }
    let Some(change) = change else {
        return garage::save_with_receipts(garage_path, cars, &receipts);
    };

    let dir = curve_dir(&base, &change.car_id, &change.curve_name);
    let j = read_journal(&dir)?
        .filter(|j| j.change == *change)
        .ok_or_else(|| {
            "This calibration change is no longer waiting. Nothing was saved.".to_string()
        })?;
    let car = find_car(cars, &change.car_id)
        .ok_or_else(|| format!("Car '{}' not found in garage.", change.car_id))?;
    if !matches_target(car, &j) {
        return Err(format!(
            "The table '{}' changed while it was being saved. Nothing was saved.",
            change.curve_name
        ));
    }
    let old_garage = read_bytes(garage_path)?;
    if !receipts.contains(&change.id) {
        receipts.push(change.id.clone());
    }
    garage::save_with_receipts(garage_path, cars, &receipts)?;
    if let Err(error) = commit(garage_path, &dir, &j) {
        // The curve was not changed: put the garage back as it was.
        let undone = match old_garage {
            Some(bytes) => write_atomically(garage_path, &bytes),
            None => remove(garage_path),
        };
        if let Err(second) = undone {
            return Err(format!(
                "Cannot finish the calibration change: {error}. The garage could not be put back: {second}."
            ));
        }
        let dropped = drop_journal(garage_path, &dir);
        return Err(match dropped {
            Ok(()) => format!("Cannot finish the calibration change: {error}"),
            Err(second) => format!("Cannot finish the calibration change: {error}. {second}"),
        });
    }
    Ok(())
}

/// The interface did not save the change. Finished when the garage holds it
/// after all; otherwise the journal goes and the curve stays as it was.
pub(crate) fn cancel(garage_path: &Path, change: &ChangeRef) -> Result<(), String> {
    let _changing = changing();
    let dir = curve_dir(&folder(garage_path), &change.car_id, &change.curve_name);
    let Some(j) = read_journal(&dir)? else {
        return Ok(());
    };
    if j.change != *change {
        return Err("This calibration change is no longer waiting.".to_string());
    }
    resolve(garage_path, &dir, &j)
}

fn resolve(garage_path: &Path, dir: &Path, j: &Journal) -> Result<(), String> {
    if garage::receipts(garage_path)?.contains(&j.change.id) {
        commit(garage_path, dir, j)
    } else {
        drop_journal(garage_path, dir)
    }
}

/// Settles changes left by a stop of the app or a reload of the interface.
pub(crate) fn recover(garage_path: &Path) -> Result<(), String> {
    let _changing = changing();
    if !folder(garage_path).is_dir() {
        return Ok(());
    }
    TRACKED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(garage_path);
    let mut errors = Vec::new();
    for dir in tracked(garage_path)? {
        let result = read_journal(&dir).and_then(|j| match j {
            Some(j) => resolve(garage_path, &dir, &j),
            None => Ok(()),
        });
        if let Err(e) = result {
            errors.push(e);
        }
    }
    for car in entries(&folder(garage_path))? {
        if !car.is_dir() {
            continue;
        }
        for curve in entries(&car)? {
            if is_deleted_dir(&curve)
                && curve.is_dir()
                && let Err(e) = fs::remove_dir_all(&curve)
            {
                eprintln!("{}: {e}", curve.display());
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" "))
    }
}
