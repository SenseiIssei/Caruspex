//! Persistence for user-imported Torque CSV custom PIDs.
//!
//! Imported custom values live in `custom_pids.csv` inside the app's config
//! directory so they survive restarts. The file uses the standard Torque CSV
//! format written by `write_torque_csv` and validated on reload by
//! `parse_torque_csv`. Missing or corrupt files fail safely without stopping
//! startup.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use caruspex_data::ecu_addresses::alarm_units;
use caruspex_record::{CustomPid, USER_KEY_BASE, parse_torque_csv, write_torque_csv};

use crate::rows::CustomRow;
use crate::settings;

pub const FILE_NAME: &str = "custom_pids.csv";

pub fn path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE_NAME)
}

/// Loads saved user custom PIDs from disk. Missing, unreadable or corrupt
/// files return an empty list (or only the valid rows) and never fail startup.
pub fn load(path: &Path) -> Vec<CustomPid> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&bytes);
    let (mut pids, _errors) = parse_torque_csv(&text, USER_KEY_BASE);
    for p in &mut pids {
        p.pack.clear();
    }
    pids
}

/// Saves the user custom PIDs atomically. An empty list removes the file.
pub fn save(path: &Path, pids: &[CustomPid]) -> Result<(), String> {
    if pids.is_empty() {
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
pub fn next_key(pids: &[CustomPid]) -> i32 {
    pids.iter()
        .map(|p| p.key.saturating_add(1))
        .max()
        .unwrap_or(USER_KEY_BASE)
}

/// Removes one custom PID by key. Returns true if an entry was removed.
pub fn remove(pids: &mut Vec<CustomPid>, key: i32) -> bool {
    let before = pids.len();
    pids.retain(|p| p.key != key);
    pids.len() != before
}

/// Converts custom PIDs to UI rows, marking any unit that may trigger the
/// vehicle's alarm.
pub fn to_rows(pids: &[CustomPid], car_family: Option<&str>) -> Vec<CustomRow> {
    let alarm = alarm_units(car_family.unwrap_or_default());
    pids.iter()
        .map(|p| CustomRow {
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
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let csv = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n            Ford Fuel Level,FLI,2216C1,A*100/255,0,100,%,C410F1\n            Battery SOH,SOH,220105,A/2,0,100,%,7E4\n";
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

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn remove_and_clear_update_file_on_disk() {
        let dir = temp_dir("remove");
        let file = path(&dir);
        let csv = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n            First,F,2216C1,A,0,100,%,C410F1\n            Second,S,220105,A,0,100,%,7E4\n";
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
    fn missing_and_corrupt_files_load_safely() {
        let dir = temp_dir("corrupt");
        let file = path(&dir);

        // Missing file returns empty without error.
        assert!(load(&file).is_empty());

        // Binary garbage returns empty without panicking.
        std::fs::write(&file, [0xFF_u8, 0x00, 0xFE, 0x01, 0x80]).unwrap();
        assert!(load(&file).is_empty());

        // Partial corruption skips bad rows and keeps valid ones.
        let mixed = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n            Broken,B,not-hex,A+*,0,100,%,ZZZZ\n            Ford Fuel Level,FLI,2216C1,A*100/255,0,100,%,C410F1\n            Write attempt,W,2E010100,A,0,1,,7E4\n";
        std::fs::write(&file, mixed).unwrap();
        let loaded = load(&file);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "Ford Fuel Level");
        assert_eq!(loaded[0].header, "C410F1");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
