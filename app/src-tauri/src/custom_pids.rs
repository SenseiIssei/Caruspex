//! Persistence for user-imported Torque CSV custom PIDs.
//!
//! Imported custom values live in `custom_pids.csv` inside the app's config
//! directory so they survive restarts. The file uses the standard Torque CSV
//! format written by `write_torque_csv` and validated on reload by
//! `parse_torque_csv`. Missing or unreadable files fail safely without
//! stopping startup; a damaged file is kept next to it as
//! `custom_pids.csv.damaged` (older copies move to `.damaged.1` and
//! `.damaged.2`, see `garage::keep_damaged`) before any later save can
//! overwrite it.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use caruspex_data::ecu_addresses::alarm_units;
use caruspex_record::{
    BUILTIN_DERIVED_KEY_BASE, CustomPid, TorqueEquation, USER_KEY_BASE, ambiguities,
    parse_torque_csv, write_torque_csv,
};

use crate::garage::keep_damaged;
use crate::rows::{CustomRow, UnclearRow};
use crate::settings;

pub(crate) const FILE_NAME: &str = "custom_pids.csv";

pub(crate) fn path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE_NAME)
}

fn has_non_comment_lines(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with('~')
    })
}

/// Loads saved user custom PIDs from disk. Missing or unreadable files return
/// an empty list and never fail startup. If the file is damaged (invalid
/// UTF-8, unparseable rows, or non-empty garbage), a copy is kept next to it
/// as `custom_pids.csv.damaged` so a later save does not lose it.
pub(crate) fn load(path: &Path) -> Vec<CustomPid> {
    let Ok(Some(bytes)) = settings::read_or_note(path) else {
        return Vec::new();
    };
    let utf8_ok = std::str::from_utf8(&bytes).is_ok();
    let text = String::from_utf8_lossy(&bytes);
    let (mut pids, errors) = parse_torque_csv(&text, USER_KEY_BASE);
    let damaged =
        !utf8_ok || !errors.is_empty() || (pids.is_empty() && has_non_comment_lines(&text));
    if damaged {
        let _ = keep_damaged(path);
    }
    for error in &errors {
        eprintln!("{}: {error}", path.display());
    }
    for p in &mut pids {
        p.pack.clear();
    }
    pids
}

/// Saves the user custom PIDs atomically. An empty list removes the file.
pub(crate) fn save(path: &Path, pids: &[CustomPid]) -> Result<(), String> {
    if pids.is_empty() {
        settings::may_write(path)?;
        return match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = write_torque_csv(pids);
    settings::write_atomically(path, text.as_bytes())
}

/// Next free key for newly imported custom PIDs without colliding with
/// existing in-memory keys after removals.
pub(crate) fn next_key(pids: &[CustomPid]) -> i32 {
    pids.iter()
        .filter(|p| p.key < BUILTIN_DERIVED_KEY_BASE)
        .map(|p| p.key.saturating_add(1))
        .max()
        .unwrap_or(USER_KEY_BASE)
}

fn identity(p: &CustomPid) -> (String, String, String) {
    (
        p.name.trim().to_ascii_lowercase(),
        p.request.trim().to_ascii_uppercase(),
        p.header.trim().to_ascii_uppercase(),
    )
}

/// Merges newly imported custom PIDs into `existing`, deduplicating by
/// (name, request, header) so importing the same file twice updates existing
/// entries in place (keeping their keys) instead of doubling the list.
/// Returns the merged entries with their assigned keys.
pub(crate) fn merge(existing: &mut Vec<CustomPid>, incoming: Vec<CustomPid>) -> Vec<CustomPid> {
    let mut merged = Vec::with_capacity(incoming.len());
    for mut pid in incoming {
        pid.pack.clear();
        let id = identity(&pid);
        if let Some(slot) = existing.iter_mut().find(|p| identity(p) == id) {
            pid.key = slot.key;
            *slot = pid.clone();
            if let Some(prev) = merged
                .iter_mut()
                .find(|p: &&mut CustomPid| p.key == pid.key)
            {
                *prev = pid;
            } else {
                merged.push(pid);
            }
        } else {
            pid.key = next_key(existing);
            existing.push(pid.clone());
            merged.push(pid);
        }
    }
    merged
}

/// Removes one custom PID by key. Returns true if an entry was removed.
pub(crate) fn remove(pids: &mut Vec<CustomPid>, key: i32) -> bool {
    let before = pids.len();
    pids.retain(|p| p.key != key);
    pids.len() != before
}

fn unclear(equation: &str, all: &[CustomPid]) -> Vec<UnclearRow> {
    let mut pool = all.to_vec();
    pool.extend(caruspex_record::BuiltInDerived::all_pids());
    let name = |i: usize| pool[i].name.clone();
    ambiguities(equation, &pool)
        .into_iter()
        .map(|a| UnclearRow {
            reference: a.reference,
            used: name(a.used),
            others: a.others.into_iter().map(name).collect(),
        })
        .collect()
}

/// Converts custom PIDs to UI rows, marking any unit that may trigger the
/// vehicle's alarm, and the formulas that are not clear in the whole list.
pub(crate) fn to_rows(
    pids: &[CustomPid],
    all: &[CustomPid],
    car_family: Option<&str>,
) -> Vec<CustomRow> {
    let alarm = alarm_units(car_family.unwrap_or_default());
    pids.iter()
        .map(|p| CustomRow {
            twin: false,
            key: p.key,
            name: p.name.clone(),
            short_name: p.short_name.clone(),
            unit: p.unit.clone(),
            pack: String::new(),
            source: p.source.clone(),
            request: p.request.clone(),
            header: p.header.clone(),
            short_name_en: String::new(),
            alarm: p.asks_one_of(&alarm),
            range: (p.max_value > p.min_value).then_some([p.min_value, p.max_value]),
            over_time: TorqueEquation::new(&p.equation).uses_state(),
            is_text: caruspex_record::custom_is_text(p, all),
            unclear: unclear(&p.equation, all),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garage::damaged_copy;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_dir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "caruspex-custom-pids-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn round_trip_save_and_reload() {
        let dir = temp_dir("roundtrip");
        let file = path(&dir);
        let csv = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
            Ford Fuel Level,FLI,2216C1,A*100/255,0,100,%,C410F1\n\
            Battery SOH,SOH,220105,A/2,0,100,%,7E4\n";
        let (pids, errors) = parse_torque_csv(csv, USER_KEY_BASE);
        assert!(errors.is_empty(), "{errors:?}");
        save(&file, &pids).expect("saves");

        let reloaded = load(&file);
        assert_eq!(reloaded.len(), 2);
        assert_eq!(reloaded[0].name, "Ford Fuel Level");
        assert_eq!(reloaded[0].header, "C410F1");
        assert_eq!(reloaded[0].request, "2216C1");
        assert_eq!(reloaded[0].key, USER_KEY_BASE);
        assert_eq!(reloaded[1].name, "Battery SOH");
        assert_eq!(reloaded[1].header, "7E4");
        assert_eq!(reloaded[1].key, USER_KEY_BASE + 1);
        assert!(!damaged_copy(&file).exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn custom_text_flags_survive_saving_and_older_values_load_unchanged() {
        let dir = temp_dir("text-flag");
        let file = path(&dir);
        let csv = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
            Ford Fuel Level,FLI,2216C1,A*100/255,0,100,%,C410F1\n\
            Fuel Mode,FM,2216C2,if A eq 1 then 'open' else 'closed',0,0,,C410F1\n\
            Mode Copy,MC,,val{Fuel Mode},0,0,,\n\
            Fuel Status,FS,,[0103],0,0,,\n";
        std::fs::write(&file, csv).unwrap();
        let loaded = load(&file);
        assert_eq!(loaded.len(), 4);
        assert!(loaded.iter().all(|p| p.is_text.is_none()));
        assert!(!damaged_copy(&file).exists());
        let flags = |pids: &[CustomPid]| -> Vec<bool> {
            to_rows(pids, pids, None)
                .iter()
                .map(|r| r.is_text)
                .collect()
        };
        assert_eq!(flags(&loaded), vec![false, true, true, true]);
        let rows = to_rows(&loaded, &loaded, None);
        assert!(
            serde_json::to_value(&rows[0])
                .unwrap()
                .get("isText")
                .is_none()
        );
        assert_eq!(serde_json::to_value(&rows[1]).unwrap()["isText"], true);
        save(&file, &loaded).unwrap();
        assert!(!std::fs::read_to_string(&file).unwrap().contains("Is Text"));
        assert_eq!(load(&file), loaded);

        let declared = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header,Response,Is Text\n\
            Declared,D,2216C3,A,0,100,,C410F1,C4F110,true\n\
            Hidden,H,2216C4,if A eq 1 then 'yes' else 0,0,1,,C410F1,,false\n\
            Legacy,L,2216C5,A,0,100,,C410F1,,\n\
            Bad,B,2216C6,A,0,100,,C410F1,,maybe\n";
        let (pids, errors) = parse_torque_csv(declared, USER_KEY_BASE);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(
            pids.iter().map(|p| p.is_text).collect::<Vec<_>>(),
            vec![Some(true), Some(false), None]
        );
        save(&file, &pids).unwrap();
        assert_eq!(load(&file), pids);
        assert_eq!(flags(&load(&file)), vec![true, false, false]);

        let mut without_response = pids.clone();
        without_response[0].response.clear();
        save(&file, &without_response).unwrap();
        assert_eq!(load(&file), without_response);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn remove_and_clear_update_file_on_disk() {
        let dir = temp_dir("remove");
        let file = path(&dir);
        let csv = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
            First,F,2216C1,A,0,100,%,C410F1\n\
            Second,S,220105,A,0,100,%,7E4\n";
        let (mut pids, _) = parse_torque_csv(csv, USER_KEY_BASE);
        save(&file, &pids).expect("saves");

        assert!(remove(&mut pids, USER_KEY_BASE));
        assert!(!remove(&mut pids, USER_KEY_BASE));
        assert_eq!(next_key(&pids), USER_KEY_BASE + 2);
        save(&file, &pids).expect("saves after remove");

        let reloaded = load(&file);
        assert_eq!(reloaded.len(), 1);
        assert_eq!(reloaded[0].name, "Second");

        pids.clear();
        save(&file, &pids).expect("clears file");
        assert!(!file.exists());
        assert!(load(&file).is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reimport_deduplicates_instead_of_doubling() {
        let csv = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
            Ford Fuel Level,FLI,2216C1,A*100/255,0,100,%,C410F1\n\
            Battery SOH,SOH,220105,A/2,0,100,%,7E4\n";
        let mut stored = Vec::new();
        let (first, _) = parse_torque_csv(csv, USER_KEY_BASE);
        let added = merge(&mut stored, first);
        assert_eq!(stored.len(), 2);
        assert_eq!(added.len(), 2);
        let orig_key = stored[0].key;

        // Importing the same file again does not double the list and keeps keys.
        let (second, _) = parse_torque_csv(csv, next_key(&stored));
        let updated = merge(&mut stored, second);
        assert_eq!(stored.len(), 2);
        assert_eq!(updated.len(), 2);
        assert_eq!(stored[0].key, orig_key);
        assert_eq!(updated[0].key, orig_key);

        // Re-importing with a changed equation updates in place.
        let edited = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
            Ford Fuel Level,FLI,2216C1,A*100/254,0,100,%,C410F1\n";
        let (third, _) = parse_torque_csv(edited, next_key(&stored));
        merge(&mut stored, third);
        assert_eq!(stored.len(), 2);
        assert_eq!(stored[0].equation, "A*100/254");
    }

    #[test]
    fn missing_and_corrupt_files_load_safely_and_keep_damaged_copy() {
        let dir = temp_dir("corrupt");
        let file = path(&dir);
        let copy = damaged_copy(&file);

        // Missing file returns empty without error and creates no .damaged copy.
        assert!(load(&file).is_empty());
        assert!(!copy.exists());

        // Binary garbage returns empty without panicking and keeps a .damaged copy.
        let garbage = [0xFF_u8, 0x00, 0xFE, 0x01, 0x80];
        std::fs::write(&file, garbage).unwrap();
        assert!(load(&file).is_empty());
        assert_eq!(std::fs::read(&copy).unwrap(), garbage);

        // Partial corruption skips bad rows, keeps valid ones, and preserves a .damaged copy.
        let mixed = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
            Broken,B,not-hex,A+*,0,100,%,ZZZZ\n\
            Ford Fuel Level,FLI,2216C1,A*100/255,0,100,%,C410F1\n\
            Write attempt,W,2E010100,A,0,1,,7E4\n";
        std::fs::write(&file, mixed).unwrap();
        let loaded = load(&file);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "Ford Fuel Level");
        assert_eq!(loaded[0].header, "C410F1");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), mixed);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
