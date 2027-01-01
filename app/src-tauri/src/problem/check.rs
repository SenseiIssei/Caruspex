// "Check the whole car": everything the adapter and the car said while it
// ran, in one file for somebody who has to find out why something is
// missing. The raw log goes to the disk as it comes, with a limit, also when
// the log is off otherwise. At the end it is cleaned like every report
// (caruspex_record), the uncleaned one is deleted, and the cleaned one goes
// into a ZIP file together with a text people can read.
//
// These files are only there while the window is open: a new check, closing
// the window, the next start and "delete all data" take them away.
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use caruspex_record::{Known, RawLog, SharedRecording};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Manager, State};

use super::send::{self, Outcome};
use super::{Delivery, ProblemInput, Result, Secrets, now, report_of, title};
use crate::AppState;
use crate::worker::Job;

/// The most a raw log takes on the disk. A whole car with every unit stays
/// far below; packed it is about a tenth.
const MOST: u64 = 6 * 1024 * 1024;
/// Not cleaned yet; never leaves this computer.
const RAW: &str = "check-raw.jsonl";
const LOG: &str = "check-log.jsonl";
const FILE: &str = "check.zip";
/// Lines the window gets at a time.
const LINES: usize = 200;

/// Whether a file of this name in the folder of the reports is one of these.
pub(crate) fn is_ours(name: &str) -> bool {
    [RAW, LOG, FILE].contains(&name)
}

fn delete(dir: &Path) {
    for name in [RAW, LOG, FILE] {
        let _ = fs::remove_file(dir.join(name));
    }
}

/// The raw log of the check that runs, if one does.
pub(super) struct Check {
    raw: Mutex<Option<RawLog>>,
    dir: PathBuf,
}

impl Check {
    pub(super) fn new(dir: PathBuf) -> Self {
        // What a program that was killed left behind.
        delete(&dir);
        Self {
            raw: Mutex::new(None),
            dir,
        }
    }

    fn raw(&self) -> MutexGuard<'_, Option<RawLog>> {
        self.raw.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn begin(&self, network: bool) -> Result<RawLog> {
        self.forget();
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.dir.join(RAW);
        let raw = RawLog::create(&path.to_string_lossy(), MOST, network)?;
        *self.raw() = Some(raw.clone());
        Ok(raw)
    }

    /// What the program says meanwhile.
    pub(super) fn note(&self, text: &str) {
        if let Some(raw) = self.raw().as_ref() {
            raw.note(text);
        }
    }

    /// A line of the log. What went over the adapter is in the file already.
    pub(super) fn log(&self, line: &str) {
        if !line.starts_with("  > ") {
            self.note(line);
        }
    }

    /// Nothing is written any more. Why it ended before, if it did.
    fn end(&self) -> Option<String> {
        let raw = self.raw().take()?;
        raw.end();
        Some(raw.error().to_string())
    }

    /// Ends the check and deletes its files.
    pub(super) fn forget(&self) {
        self.end();
        delete(&self.dir);
    }

    /// The cleaned log of the check that ended, and why it ended early.
    fn cleaned(&self, known: &Known<'_>) -> Result<(SharedRecording, String)> {
        let early = self.end().ok_or("no check is running")?;
        let path = self.dir.join(RAW);
        let recording = caruspex_record::load_recording(&path.to_string_lossy());
        let _ = fs::remove_file(&path);
        Ok((
            caruspex_record::share_recording_with(&recording?, known),
            early,
        ))
    }
}

/// The finished file, for the window.
#[derive(Debug, Serialize)]
pub(crate) struct CheckFile {
    /// The name it is saved under.
    name: String,
    bytes: usize,
    /// The part for people, word for word.
    report: String,
    /// Lines of the raw log.
    lines: usize,
    /// Why the raw log ends before the check did, empty if it does not.
    early: String,
}

/// The part for people: the fields of the cleaned report, its lines, and
/// what the raw log says about the adapter and the units.
fn readable(body: &str, early: &str, facts: &str) -> String {
    let report: Value = serde_json::from_str(body).unwrap_or_default();
    let mut text = String::from("Caruspex, check of the whole car\n");
    if !early.is_empty() {
        text.push_str(&format!("{early}\n"));
    }
    text.push('\n');
    for (key, value) in report.as_object().into_iter().flatten() {
        let value = match value {
            Value::String(value) => value.clone(),
            Value::Number(value) => value.to_string(),
            _ => continue,
        };
        if !matches!(key.as_str(), "format" | "version" | "kind") {
            text.push_str(&format!("{key}: {value}\n"));
        }
    }
    text.push('\n');
    for line in report["details"].as_array().into_iter().flatten() {
        text.push_str(line.as_str().unwrap_or_default());
        text.push('\n');
    }
    text.push('\n');
    text.push_str(facts);
    text
}

/// "12.345  > 22 F1 90" from a line of the raw log.
fn shown(line: &str) -> Option<String> {
    let event: Value = serde_json::from_str(line).ok()?;
    let time = event["t"].as_f64()?;
    let sign = match event["dir"].as_str()? {
        "tx" => '>',
        "rx" => '<',
        _ => '#',
    };
    let data = event["data"].as_str()?.trim_end_matches(['\r', '\n']);
    let data = data.replace("\r\n", " | ").replace(['\r', '\n'], " | ");
    Some(format!("{time:9.3} {sign} {data}"))
}

fn lines_of(path: &Path, from: usize) -> Vec<String> {
    let Ok(file) = fs::File::open(path) else {
        return Vec::new();
    };
    BufReader::new(file)
        .lines()
        .map_while(std::io::Result::ok)
        // The first line says what the file is.
        .skip(1 + from)
        .take(LINES)
        .map(|line| shown(&line).unwrap_or_default())
        .collect()
}

fn file_name() -> String {
    // "2026-12-30T..."
    let now = jiff::Timestamp::now().to_string();
    format!("caruspex-check-{}.zip", now.get(..10).unwrap_or_default())
}

/// Starts the raw log; the connection there is, and every one that follows,
/// goes into it. `network`: the way to the car is its network.
#[tauri::command]
pub(crate) fn check_begin(state: State<'_, AppState>, network: bool) -> Result<()> {
    let raw = state.problems.check.begin(network)?;
    state.worker.send(Job::StartRawLog(raw));
    Ok(())
}

/// Whether the car stands: the event "check_standing".
#[tauri::command]
pub(crate) fn check_standing(state: State<'_, AppState>) {
    state.worker.send(Job::CheckStanding);
}

/// Reads every value the car says it has once: the event "check_values".
#[tauri::command]
pub(crate) fn check_values(state: State<'_, AppState>) {
    let job = Job::CheckValues;
    state.problems.on_job(&job);
    state.worker.send(job);
}

/// Ends the raw log and makes the file out of it.
#[tauri::command]
pub(crate) async fn check_finish(app: AppHandle, input: ProblemInput) -> Result<CheckFile> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let problems = &state.problems;
        let wipes = *problems.wipes();
        state.worker.send(Job::StopRawLog);
        let secrets = Secrets::of(&state, &input.vin);
        let body = report_of(&state, input, &secrets);
        let made = secrets.with(|known| problems.check.cleaned(known));
        let (shared, early) = made?;
        let facts = caruspex_record::parse_recording(&shared.file)
            .map(|cleaned| caruspex_record::traffic_facts(&cleaned))?;
        let report = readable(&body, &early, &facts);
        let packed = caruspex_record::zip(&[
            ("report.txt", report.as_bytes()),
            ("report.json", body.as_bytes()),
            ("raw-log.jsonl", &shared.file),
        ]);
        let lines = shared.file.iter().filter(|&&b| b == b'\n').count();
        // Not if everything was deleted meanwhile.
        let open = problems.wipes();
        if *open != wipes {
            return Err(String::from("deleted meanwhile"));
        }
        let dir = &problems.check.dir;
        fs::write(dir.join(LOG), &shared.file)
            .and_then(|()| fs::write(dir.join(FILE), &packed))
            .map_err(|e| e.to_string())?;
        Ok(CheckFile {
            name: file_name(),
            bytes: packed.len(),
            report,
            lines: lines.saturating_sub(1),
            early,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Some lines of the cleaned raw log, read from the disk.
#[tauri::command]
pub(crate) async fn check_lines(app: AppHandle, from: usize) -> Result<Vec<String>> {
    tauri::async_runtime::spawn_blocking(move || {
        lines_of(&app.state::<AppState>().problems.check.dir.join(LOG), from)
    })
    .await
    .map_err(|e| e.to_string())
}

/// Saves the file where the user wants it and shows it there, so it can be
/// attached to a mail. None if they cancelled.
#[tauri::command]
pub(crate) async fn check_save(app: AppHandle, title: String) -> Result<Option<String>> {
    let file = app.state::<AppState>().problems.check.dir.join(FILE);
    crate::commands::save_copy(&app, &title, &file_name(), &file)
}

/// Sends the file. Nothing waits: without internet it can still be saved.
#[tauri::command]
pub(crate) async fn check_send(app: AppHandle) -> Result<Delivery> {
    let url = send::receiver().ok_or("no receiver")?;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let problems = &state.problems;
        let wipes = *problems.wipes();
        let file = fs::read(problems.check.dir.join(FILE)).map_err(|e| e.to_string())?;
        let (state, number) = match send::send_file(&url, &file) {
            Outcome::Taken(number) => {
                let current = problems.wipes();
                if *current == wipes {
                    let title = title(r#"{"error":"Whole car check"}"#);
                    problems.queue.add_sent(number.clone(), title, now());
                }
                ("sent", number)
            }
            Outcome::Refused | Outcome::Gone => ("refused", String::new()),
            Outcome::Busy => ("busy", String::new()),
            Outcome::Later => ("waiting", String::new()),
        };
        Ok(Delivery { state, number })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The window is closed, or the check was given up.
#[tauri::command]
pub(crate) fn check_forget(state: State<'_, AppState>) {
    state.problems.check.forget();
    state.worker.send(Job::StopRawLog);
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIN: &str = "WVWZZZ1KZ6W123456";

    fn check(name: &str) -> Check {
        let dir =
            std::env::temp_dir().join(format!("caruspex-check-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Check::new(dir)
    }

    #[test]
    fn the_uncleaned_log_goes_and_the_notes_are_cleaned() {
        let check = check("clean");
        check.log("nobody listens yet");
        check.begin(false).unwrap();
        check.log("  > ATI   ->   ELM327 v1.5 | ");
        check.log(&format!("The car is {VIN}, over Omas Stecker"));
        let known = Known {
            vins: &[VIN],
            names: &["Omas Stecker"],
            ..Known::default()
        };
        let (shared, early) = check.cleaned(&known).unwrap();
        let text = String::from_utf8(shared.file).unwrap();
        assert!(early.is_empty());
        assert!(text.contains("The car is"), "{text}");
        for secret in ["123456", "Omas", "ATI", "nobody"] {
            assert!(!text.contains(secret), "{text}");
        }
        assert!(!check.dir.join(RAW).exists());
        // Over: nothing is noted any more, and there is no second end.
        check.log("late");
        assert!(check.cleaned(&known).is_err());
        let _ = fs::remove_dir_all(&check.dir);
    }

    #[test]
    fn what_a_killed_program_left_goes_at_the_next_start() {
        let check = check("left");
        check.begin(false).unwrap();
        check.end();
        fs::write(check.dir.join(FILE), "x").unwrap();
        fs::write(check.dir.join("mine.txt"), "x").unwrap();
        let again = Check::new(check.dir.clone());
        let left: Vec<_> = fs::read_dir(&again.dir).unwrap().flatten().collect();
        assert_eq!(left.len(), 1);
        assert!(is_ours(FILE) && is_ours(RAW) && !is_ours("mine.txt"));
        let _ = fs::remove_dir_all(&again.dir);
    }

    #[test]
    fn the_window_reads_the_log_in_parts() {
        let check = check("lines");
        fs::create_dir_all(&check.dir).unwrap();
        let mut text = String::from("{\"format\":\"caruspex-recording\"}\n");
        text.push_str("{\"t\":0.512,\"dir\":\"tx\",\"data\":\"0100\\r\"}\n");
        text.push_str("{\"t\":0.53,\"dir\":\"rx\",\"data\":\"4100BE3E\\r41009818\\r\\r>\"}\n");
        for _ in 0..LINES {
            text.push_str("{\"t\":1,\"dir\":\"note\",\"data\":\"x\"}\n");
        }
        let path = check.dir.join(LOG);
        fs::write(&path, text).unwrap();
        let first = lines_of(&path, 0);
        assert_eq!(first.len(), LINES);
        assert_eq!(first[0], "    0.512 > 0100");
        assert_eq!(first[1], "    0.530 < 4100BE3E | 41009818 |  | >");
        assert_eq!(lines_of(&path, LINES), ["    1.000 # x"; 2]);
        assert!(lines_of(&path, 9999).is_empty());
        let _ = fs::remove_dir_all(&check.dir);
    }

    #[test]
    fn the_readable_part_has_the_fields_the_lines_and_the_facts() {
        let body = r#"{"format":"caruspex-report","kind":"check","adapter":"ELM327 v1.5","year":2007,"details":["Every control unit: failed"],"trace":["x"]}"#;
        let text = readable(body, "full", "Adapter\n  ATI: ELM327 v1.5\n");
        for line in [
            "full",
            "adapter: ELM327 v1.5",
            "year: 2007",
            "Every control unit: failed",
            "  ATI: ELM327 v1.5",
        ] {
            assert!(text.lines().any(|l| l == line), "{line}\n{text}");
        }
        assert!(!text.contains("format") && !text.contains("trace"));
    }
}
