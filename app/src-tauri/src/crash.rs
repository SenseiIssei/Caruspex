// Crash reports, only on request. When Caruspex panics, a short report is
// written to the computer: version, system, where it happened and the call
// chain, but nothing about the car (VINs, hex bytes of the traffic and the
// home folder are cut out of the message). Nothing is sent. The interface
// offers the report at once if it is still alive (a panic in the worker
// thread), otherwise at the next start, with a button that opens a
// prefilled GitHub issue the user can read and change before posting.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{OnceLock, mpsc};
use std::time::Duration;

use caruspex_record::{Known, clean_text};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

static APP: OnceLock<AppHandle> = OnceLock::new();
static DIR: OnceLock<PathBuf> = OnceLock::new();

/// Lines of the call chain kept in a report.
const BACKTRACE_LINES: usize = 60;

/// In the file before what happened up to the crash. A panic outside the worker
/// ends the app, and the history in memory with it (problem.rs).
const BEFORE: &str = "\nBefore it:\n";

/// What goes wrong while a panic is being written down is not written down.
static WRITING: AtomicBool = AtomicBool::new(false);

/// Where the reports go: next to the garage, in crash-reports/.
/// CARUSPEX_CRASH_DIR lets tests and screenshots use their own.
pub(crate) fn reports_dir(data_dir: &Path) -> PathBuf {
    if let Some(dir) = std::env::var_os("CARUSPEX_CRASH_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    data_dir
        .join("Caruspex")
        .join("Caruspex")
        .join("crash-reports")
}

/// A report the user has not decided about yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CrashReport {
    pub path: String,
    pub text: String,
}

/// Installs the panic hook. The default hook still prints to stderr.
pub(crate) fn install(dir: PathBuf, app: AppHandle) {
    let _ = DIR.set(dir);
    let _ = APP.set(app);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        if WRITING.swap(true, Ordering::SeqCst) {
            return;
        }
        let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic".to_string()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_default();
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        let text = report_text(&message, &location, &thread, &backtrace, &home());
        if let Some(dir) = DIR.get()
            && let Ok(path) = write_report(dir, &text, &jiff::ZonedDateTime::now())
        {
            let text = match before() {
                Some(lines) => with_history(text, &lines),
                None => text,
            };
            // The report is there already, should this go wrong.
            let _ = std::fs::write(&path, &text);
            // The window may still be there (a panic in the worker thread).
            if let Some(app) = APP.get() {
                let _ = app.emit(
                    "crash_report",
                    CrashReport {
                        path: path.display().to_string(),
                        text,
                    },
                );
            }
        }
        WRITING.store(false, Ordering::SeqCst);
    }));
}

/// The cleaned history up to now. On a thread of its own and not for long:
/// the one that crashed may hold a lock this needs.
fn before() -> Option<Vec<String>> {
    let app = APP.get()?.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .spawn(move || tx.send(crate::problem::before_crash(&app)))
        .ok()?;
    rx.recv_timeout(Duration::from_secs(2)).ok()
}

fn with_history(mut text: String, lines: &[String]) -> String {
    if !lines.is_empty() {
        text.push_str(BEFORE);
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
    }
    text
}

/// A report as it was written: what crashed, and the history before it.
pub(crate) fn parts(text: &str) -> (&str, Vec<String>) {
    match text.split_once(BEFORE) {
        Some((crash, lines)) => (crash, lines.lines().map(str::to_string).collect()),
        None => (text, Vec::new()),
    }
}

fn home() -> String {
    dirs::home_dir()
        .map(|h| h.display().to_string())
        .unwrap_or_default()
}

/// Cuts out what could say something about a car or a person. The rules are
/// the ones of every report (caruspex_record::report).
fn scrub(text: &str, home: &str) -> String {
    clean_text(
        text,
        &Known {
            home,
            ..Known::default()
        },
    )
}

/// The text of a report.
pub(crate) fn report_text(
    message: &str,
    location: &str,
    thread: &str,
    backtrace: &str,
    home: &str,
) -> String {
    let mut text = String::new();
    text.push_str(&format!("Caruspex {}\n", env!("CARGO_PKG_VERSION")));
    text.push_str(&format!(
        "System: {} {}\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    text.push_str(&format!("Thread: {}\n", scrub(thread, home)));
    text.push_str(&format!("Where: {}\n", scrub(location, home)));
    text.push_str(&format!("Message: {}\n", scrub(message, home)));
    text.push_str("\nCall chain:\n");
    for line in backtrace.lines().take(BACKTRACE_LINES) {
        text.push_str(&scrub(line, home));
        text.push('\n');
    }
    text
}

/// Writes the report into `dir` as crash-<time>.txt.
pub(crate) fn write_report(
    dir: &Path,
    text: &str,
    when: &jiff::ZonedDateTime,
) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let time = format!("crash-{}", when.strftime("%Y%m%d-%H%M%S"));
    // After the last one of this second, not into a gap: the number says
    // which one is newer.
    let last = crash_files(dir)
        .iter()
        .map(|p| time_and_number(p))
        .filter(|(t, _)| *t == time)
        .map(|(_, n)| n)
        .max();
    let path = dir.join(match last {
        None => format!("{time}.txt"),
        Some(n) => format!("{time}-{}.txt", n + 1),
    });
    std::fs::write(&path, text)?;
    let mut all = crash_files(dir);
    all.truncate(all.len().saturating_sub(KEPT));
    for old in all {
        let _ = std::fs::remove_file(old);
    }
    Ok(path)
}

/// So many reports stay on the computer, decided about or not. A thread that
/// crashes again and again would fill the disk otherwise.
const KEPT: usize = 20;

/// Every report in the folder, oldest first.
fn crash_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("crash-") && name.ends_with(".txt")
        })
        .collect();
    files.sort_by_key(|p| time_and_number(p));
    files
}

/// "crash-<time>-10.seen.txt" as its time and 10, so it comes after -9. The
/// first of a second has no number.
fn time_and_number(path: &Path) -> (String, u32) {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let name = name.trim_end_matches(".txt").trim_end_matches(".seen");
    let time = name.get(..CRASH_TIME).unwrap_or(name);
    let number = name[time.len()..].trim_start_matches('-').parse();
    (time.to_string(), number.unwrap_or(1))
}

/// "crash-20261229-235959"
const CRASH_TIME: usize = 21;

/// The reports nobody has decided about, oldest first.
fn undecided(dir: &Path) -> Vec<PathBuf> {
    let mut files = crash_files(dir);
    files.retain(|p| !p.to_string_lossy().ends_with(".seen.txt"));
    files
}

/// The newest report nobody has decided about.
pub(crate) fn pending(dir: &Path) -> Option<CrashReport> {
    let path = undecided(dir).pop()?;
    let text = std::fs::read_to_string(&path).ok()?;
    Some(CrashReport {
        path: path.display().to_string(),
        text,
    })
}

/// The user decided (opened the issue or let it be): the report stays on
/// the computer as crash-<time>.seen.txt and is not offered again, and
/// neither are the older ones: each start would bring up the next of them,
/// as if Caruspex had crashed again. Only files in the report folder are
/// touched.
pub(crate) fn mark_seen(dir: &Path, path: &str) -> Result<(), String> {
    let path = PathBuf::from(path);
    if path.parent() != Some(dir) {
        return Err(format!("not a crash report: {}", path.display()));
    }
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return Err("no file name".into());
    };
    let Some(stem) = name.strip_suffix(".txt") else {
        return Err(format!("not a crash report: {name}"));
    };
    let older: Vec<PathBuf> = undecided(dir)
        .into_iter()
        .take_while(|p| *p != path)
        .collect();
    std::fs::rename(&path, dir.join(format!("{stem}.seen.txt"))).map_err(|e| e.to_string())?;
    for p in older {
        // What stays unmarked here is only offered once more.
        let _ = std::fs::rename(&p, p.with_extension("seen.txt"));
    }
    Ok(())
}

/// The reports folder of this run, for the commands.
pub(crate) fn dir() -> Option<&'static PathBuf> {
    DIR.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicle_data_and_the_home_folder_are_cut_out() {
        let home = r"C:\Users\someone";
        let text = scrub(
            r"VIN WVWZZZ1KZ6W123456 not decoded, reply 49 02 01 57 56 57 at C:\Users\someone\.cargo\x.rs and 410C1AF8BB00",
            home,
        );
        assert!(!text.contains("WVWZZZ"), "{text}");
        assert!(!text.contains("49 02 01"), "{text}");
        assert!(!text.contains("410C1AF8"), "{text}");
        assert!(!text.contains("someone"), "{text}");
        assert!(text.contains("<VIN>") && text.contains("<hex>"), "{text}");
        assert!(text.contains(r"~\.cargo"), "{text}");
        // Ordinary words and small numbers stay.
        assert_eq!(
            scrub("index out of bounds: the len is 3 but the index is 5", home),
            "index out of bounds: the len is 3 but the index is 5"
        );
        assert_eq!(scrub("at 0x1f in core", home), "at 0x1f in core");
    }

    #[test]
    fn a_report_names_version_place_and_message() {
        let text = report_text(
            "boom WVWZZZ1KZ6W123456",
            "app/src-tauri/src/worker.rs:12:5",
            "caruspex-worker",
            "   0: std::panicking\n   1: caruspex::worker::Worker::run",
            "",
        );
        assert!(text.starts_with(&format!("Caruspex {}", env!("CARGO_PKG_VERSION"))));
        assert!(text.contains("Where: app/src-tauri/src/worker.rs:12:5"));
        assert!(text.contains("Message: boom <VIN>"));
        assert!(text.contains("caruspex::worker::Worker::run"));
    }

    #[test]
    fn the_history_comes_back_out_of_the_file() {
        let crash = report_text("boom", "a.rs:1:1", "main", "   0: x", "");
        let lines = [
            String::from("12.40 = page: connect"),
            String::from("13.31 > 01 0C -> 41 0C 1A F8"),
        ];
        let text = with_history(crash.clone(), &lines);
        assert_eq!(parts(&text), (crash.as_str(), lines.to_vec()));
        assert_eq!(parts(&with_history(crash.clone(), &[])).1.len(), 0);
        // One of an older version has none.
        assert_eq!(parts(&crash), (crash.as_str(), Vec::new()));
    }

    #[test]
    fn a_thread_that_crashes_in_a_loop_does_not_fill_the_disk() {
        let dir = std::env::temp_dir().join(format!("caruspex-crash-loop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let when = jiff::ZonedDateTime::now();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), "of somebody else").unwrap();
        for n in 0..3 * KEPT {
            write_report(&dir, &n.to_string(), &when).unwrap();
        }
        assert_eq!(crash_files(&dir).len(), KEPT);
        assert!(dir.join("notes.txt").exists());
        // The newest one is still there and is the one that is offered.
        assert_eq!(pending(&dir).unwrap().text, (3 * KEPT - 1).to_string());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reports_are_offered_once() {
        let dir = std::env::temp_dir().join(format!("caruspex-crash-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(pending(&dir).is_none());
        let when = jiff::ZonedDateTime::now();
        let first = write_report(&dir, "one", &when).unwrap();
        let second = write_report(&dir, "two", &when).unwrap();
        assert_ne!(first, second);
        let offered = pending(&dir).unwrap();
        assert_eq!(offered.text, "two");
        // One that comes while the user reads is offered at the next start.
        write_report(&dir, "three", &when).unwrap();
        mark_seen(&dir, &offered.path).unwrap();
        assert_eq!(pending(&dir).unwrap().text, "three");
        mark_seen(&dir, &pending(&dir).unwrap().path).unwrap();
        // The older one does not come up as a new crash.
        assert!(pending(&dir).is_none());
        // The reports stay on the computer.
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3);
        // Nothing outside the folder is renamed.
        assert!(mark_seen(&dir, r"C:\Windows\win.ini").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
