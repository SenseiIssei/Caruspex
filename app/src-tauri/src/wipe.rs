//! "Delete all data" of the settings page: everything Caruspex keeps on this
//! device by itself (docs/cra/requirements.md, Annex I part I 2(m)). Files the
//! user saved somewhere (reports, recordings, the log, a backup of the garage)
//! are theirs and stay. A new file or folder that Caruspex writes by itself
//! belongs into `delete_all`, and into the test below.
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use caruspex_protocols::car_write::is_record_file;

use crate::{custom_pids, garage, kkl_report, problem::queue, settings};

/// Where Caruspex keeps its data.
pub(crate) struct Places<'a> {
    pub config_dir: &'a Path,
    pub garage: &'a Path,
    pub crash_reports: Option<&'a Path>,
    /// Reports that wait to be sent and the numbers of the sent ones.
    pub problem_reports: &'a Path,
    /// What was written to a car, with the old values.
    pub writes: &'a Path,
    /// Copies of the files a phone handed over (Android).
    pub cache: Option<&'a Path>,
    /// The folder of the socket an AI reads along through (share.rs). It is
    /// gone with the switch, unless the program was killed.
    pub ai: Option<&'a Path>,
}

/// Deletes all of it and returns what could not be deleted, usually because
/// another program holds the file.
pub(crate) fn delete_all(places: &Places) -> Vec<PathBuf> {
    let settings = settings::settings_path(places.config_dir);
    let custom = custom_pids::path(places.config_dir);
    let kept = crate::worker::kept_values_path(places.config_dir);
    let fuel = crate::worker::fuel_totals_path(places.config_dir);
    let recent = crate::worker::car_recent_path(places.config_dir);
    let mut files = vec![
        places.garage.to_path_buf(),
        // write_atomically leaves these when it is interrupted.
        places.garage.with_extension("tmp"),
    ];
    // The copies of a damaged file, and one that was interrupted.
    files.extend(garage::damaged_copies(places.garage));
    files.extend([settings.with_extension("tmp"), settings.clone()]);
    files.extend(garage::damaged_copies(&settings));
    files.push(places.config_dir.join("window.json"));
    files.extend([custom.with_extension("tmp"), custom.clone()]);
    files.extend(garage::damaged_copies(&custom));
    files.extend([kept.with_extension("tmp"), kept.clone()]);
    files.extend(garage::damaged_copies(&kept));
    files.extend([fuel.with_extension("tmp"), fuel.clone()]);
    files.extend(garage::damaged_copies(&fuel));
    files.extend([recent.with_extension("tmp"), recent.clone()]);
    files.extend(garage::damaged_copies(&recent));
    let mut left: Vec<PathBuf> = files
        .into_iter()
        .filter(|path| !gone(std::fs::remove_file(path)))
        .collect();
    if let Some(dir) = places.crash_reports {
        delete_ours(dir, |name| name.starts_with("crash-"), &mut left);
    }
    let kkl = places.config_dir.join(kkl_report::REPORT_FOLDER);
    delete_ours(&kkl, |name| name.starts_with("kkl-"), &mut left);
    delete_ours(places.problem_reports, queue::is_ours, &mut left);
    delete_ours(places.writes, is_record_file, &mut left);
    // Collected calibration curves, observations and raw captures.
    let calibration = crate::calibration::store::folder(places.garage);
    if calibration.exists() && !gone(std::fs::remove_dir_all(&calibration)) {
        left.push(calibration);
    }
    if let Some(dir) = places.ai {
        delete_ours(dir, |name| name == "socket", &mut left);
    }
    if let Some(dir) = places.cache
        && !gone(std::fs::remove_dir_all(dir))
    {
        left.push(dir.to_path_buf());
    }
    left
}

fn gone(result: std::io::Result<()>) -> bool {
    match result {
        Ok(()) => true,
        Err(e) => e.kind() == ErrorKind::NotFound,
    }
}

/// Only our own files, by their name: a file somebody else put
/// into the folder stays, and so does the folder then.
/// A folder that cannot be looked into is named as left over.
fn delete_ours(dir: &Path, ours: impl Fn(&str) -> bool, left: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            if e.kind() != ErrorKind::NotFound {
                left.push(dir.to_path_buf());
            }
            return;
        }
    };
    for entry in entries.flatten() {
        if ours(&entry.file_name().to_string_lossy()) && !gone(std::fs::remove_file(entry.path())) {
            left.push(entry.path());
        }
    }
    let _ = std::fs::remove_dir(dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x").unwrap();
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn everything_goes_and_files_of_the_user_stay() {
        let dir = std::env::temp_dir().join(format!("caruspex-wipe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (config, data) = (dir.join("config"), dir.join("data"));
        let (crashes, cache) = (data.join("crash-reports"), dir.join("cache"));
        let problems = data.join("problem-reports");
        let writes = data.join("writes");
        let garage = data.join("garage.json");
        let ai = data.join("ai");
        let places = Places {
            config_dir: &config,
            garage: &garage,
            crash_reports: Some(&crashes),
            problem_reports: &problems,
            writes: &writes,
            cache: Some(&cache),
            ai: Some(&ai),
        };
        // Nothing there yet: nothing to complain about.
        assert!(delete_all(&places).is_empty());

        for name in [
            "garage.json",
            "garage.tmp",
            "garage.json.damaged",
            "garage.json.damaged.1",
            "garage.json.damaged.2",
            "garage.json.damaged.seen",
            "garage.json.damaged.tmp",
        ] {
            write(&data.join(name));
        }
        write(&crashes.join("crash-20261223-120000.txt"));
        write(&crashes.join("crash-20261222-120000.seen.txt"));
        for name in [
            "settings.json",
            "settings.tmp",
            "settings.json.damaged",
            "settings.json.damaged.1",
            "settings.json.damaged.2",
            "settings.json.damaged.seen",
            "settings.json.damaged.tmp",
            "window.json",
            "custom_pids.csv",
            "custom_pids.tmp",
            "custom_pids.csv.damaged",
            "custom_pids.csv.damaged.1",
            "custom_pids.csv.damaged.2",
            "custom_pids.csv.damaged.seen",
            "custom_pids.csv.damaged.tmp",
            "kept_values.json",
            "kept_values.tmp",
            "kept_values.json.damaged",
            "kept_values.json.damaged.1",
            "kept_values.json.damaged.2",
            "kept_values.json.damaged.seen",
            "kept_values.json.damaged.tmp",
            "fuel_totals.json",
            "fuel_totals.tmp",
            "car_recent.json",
            "car_recent.tmp",
            "car_recent.json.damaged",
            "fuel_totals.json.damaged",
            "fuel_totals.json.damaged.1",
            "fuel_totals.json.damaged.seen",
            "fuel_totals.json.damaged.tmp",
        ] {
            write(&config.join(name));
        }
        write(&config.join("test-reports/kkl-car-2026-12-23-1.json"));
        write(&config.join("test-reports/kkl-car-2026-12-23-1.txt"));
        for name in [
            "1798034400-1.json",
            "1798034400-2-auto.json",
            "sent.json",
            "part",
            "check-raw.jsonl",
            "check-log.jsonl",
            "check.zip",
        ] {
            write(&problems.join(name));
        }
        write(&writes.join("write-1798034400.txt"));
        write(&writes.join("write-1798034401.tmp"));
        write(&data.join("calibration/golf/fuel_level/curve.json"));
        write(&data.join("calibration/golf/fuel_level/observations.jsonl"));
        write(&data.join("calibration/golf/fuel_level/raw/drive-0001.jsonl"));
        write(&cache.join("caruspex-garage.json"));
        write(&ai.join("socket"));
        // Saved here by the user.
        write(&data.join("golf.pdf"));
        write(&config.join("test-reports/notes.txt"));

        assert!(delete_all(&places).is_empty());
        assert_eq!(files(&data), ["golf.pdf"]);
        assert_eq!(files(&config), ["test-reports"]);
        assert_eq!(files(&config.join("test-reports")), ["notes.txt"]);
        assert!(!cache.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_cannot_be_deleted_is_named() {
        let dir = std::env::temp_dir().join(format!("caruspex-wipe-left-{}", std::process::id()));
        // A folder in place of the file: remove_file refuses it everywhere.
        let garage = dir.join("garage.json");
        std::fs::create_dir_all(&garage).unwrap();
        write(&dir.join("settings.json"));
        // A file in place of the folder: it cannot be looked into.
        let problems = dir.join("problem-reports");
        write(&problems);
        let left = delete_all(&Places {
            config_dir: &dir,
            garage: &garage,
            crash_reports: None,
            problem_reports: &problems,
            writes: &dir.join("writes"),
            cache: None,
            ai: None,
        });
        assert_eq!(left, [garage, problems]);
        assert!(!dir.join("settings.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
