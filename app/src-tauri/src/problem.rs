// "Report a problem": the backend of the one window for it. It keeps the
// last exchanges with the car in memory, makes the report out of them and
// what the interface knows, and sends the text the user has seen, nothing
// else. Cleaning happens in one place, caruspex_record::report.
//
// Nothing here runs while values are read, apart from noting log lines: a
// report is made when the window asks for one and sent on a thread of its
// own that ends with it.
pub(crate) mod check;
mod device;
pub(crate) mod queue;
mod send;
#[cfg(target_os = "ios")]
mod url_session;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use caruspex_record::{Known, LogView, ProblemReport, Trace, clean_shown, plain_port};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager, State};

use crate::AppState;
use crate::worker::Job;
use queue::{Queue, Sent, Waiting};
use send::Outcome;

type Result<T> = std::result::Result<T, String>;

/// What the last failure left behind.
#[derive(Default)]
struct Failure {
    trace: Trace,
    at: Option<Instant>,
}

pub struct Problems {
    /// The newest exchanges, whatever they were for.
    trace: Mutex<Trace>,
    /// The job the worker is at, and since when.
    running: Mutex<Option<(&'static str, Instant)>>,
    /// The exchanges up to the last failure, set aside before the next
    /// attempt pushes them out.
    failure: Mutex<Failure>,
    /// The report as the window shows it. Only this text can be sent.
    draft: Mutex<String>,
    queue: Queue,
    /// Names of the adapters and files tried last. An error names them, also
    /// when it never came to a connection the garage would know.
    tried: Mutex<Vec<String>>,
    /// The Bluetooth LE services of the device tried last.
    services: Mutex<String>,
    /// Cleans the log lines for the window.
    log: Mutex<LogView>,
    /// One report at a time on its way.
    sending: Mutex<()>,
    /// The raw log of "check the whole car".
    check: check::Check,
    /// How often everything was deleted. Held while a file is written, so
    /// a report that was on its way meanwhile leaves nothing behind.
    wiped: Mutex<u32>,
}

fn home() -> String {
    dirs::home_dir()
        .map(|h| h.display().to_string())
        .unwrap_or_default()
}

/// Where the reports are kept: next to the garage.
pub(crate) fn reports_dir(data_dir: &Path) -> PathBuf {
    data_dir
        .join("Caruspex")
        .join("Caruspex")
        .join("problem-reports")
}

impl Problems {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            trace: Mutex::new(Trace::new()),
            running: Mutex::new(None),
            failure: Mutex::new(Failure::default()),
            draft: Mutex::new(String::new()),
            check: check::Check::new(dir.clone()),
            queue: Queue::new(dir),
            tried: Mutex::new(Vec::new()),
            services: Mutex::new(String::new()),
            log: Mutex::new(LogView::new(home())),
            sending: Mutex::new(()),
            wiped: Mutex::new(0),
        }
    }

    /// Every job for the worker comes by here.
    pub fn on_job(&self, job: &Job) {
        if job.opens_something() {
            if let Ok(mut services) = self.services.lock() {
                services.clear();
            }
            if let Ok(mut trace) = self.trace.lock() {
                trace.begin();
            }
        }
        self.note_names(names_of(job));
    }

    /// The worker begins a job or is done with it.
    pub fn on_work(&self, name: &'static str, begins: bool) {
        let Ok(mut running) = self.running.lock() else {
            return;
        };
        let before = running.take();
        let text = match (begins, before) {
            (true, _) => {
                *running = Some((name, Instant::now()));
                name.to_string()
            }
            (false, Some((_, since))) => {
                format!("{name} done, {:.1} s", since.elapsed().as_secs_f64())
            }
            (false, None) => format!("{name} done"),
        };
        drop(running);
        self.step(&text);
    }

    /// The interface says what the user or it began.
    pub fn step(&self, text: &str) {
        if let Ok(mut trace) = self.trace.lock() {
            trace.step(now_ms(), text);
        }
        self.check.note(text);
    }

    fn running(&self) -> String {
        match self.running.lock().as_deref() {
            Ok(Some((name, since))) => {
                format!("{name}, {:.1} s", since.elapsed().as_secs_f64())
            }
            _ => String::new(),
        }
    }

    fn note_names(&self, names: Vec<String>) {
        if names.is_empty() {
            return;
        }
        if let Ok(mut tried) = self.tried.lock() {
            tried.retain(|n| !names.contains(n));
            tried.extend(names);
            let extra = tried.len().saturating_sub(TRIED);
            tried.drain(..extra);
        }
    }

    /// A log line as the window may show it. The log file and the trace get
    /// the line itself.
    pub fn for_window(&self, line: &str) -> String {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .line(line)
    }

    /// Every event of the worker comes by here.
    pub fn on_event(&self, event: &str, payload: &Value) {
        match event {
            "log_line" => {
                let line = payload["line"].as_str().unwrap_or_default();
                if let Ok(mut trace) = self.trace.lock() {
                    trace.log(now_ms(), line);
                }
                self.check.log(line);
            }
            "ble_services" => {
                if let (Some(text), Ok(mut services)) =
                    (payload["services"].as_str(), self.services.lock())
                {
                    text.clone_into(&mut services);
                }
            }
            "names_met" => {
                let names = payload.as_array().into_iter().flatten();
                let names = names.filter_map(|n| n.as_str().map(str::to_string));
                self.note_names(names.collect());
            }
            "failed" => {
                if let Some(error) = payload["error"].as_str() {
                    let text = format!("failed: {error}");
                    if let Ok(mut trace) = self.trace.lock() {
                        trace.log(now_ms(), &text);
                    }
                    self.check.note(&text);
                }
                self.set_aside();
            }
            "closed" if payload["lost"].is_string() => self.set_aside(),
            "uds_scan_finished" | "scan_finished" | "bmw_scan_finished"
                if payload["present"] == 0 && payload["cancelled"] != true =>
            {
                self.set_aside();
            }
            _ => {}
        }
    }

    fn set_aside(&self) {
        let (Ok(mut trace), Ok(mut failure)) = (self.trace.lock(), self.failure.lock()) else {
            return;
        };
        // One failure often comes as two events (the error, then the lost
        // connection): the second has nothing to add.
        let same = failure
            .at
            .is_some_and(|at| at.elapsed() < Duration::from_secs(2));
        if trace.is_empty() && same {
            return;
        }
        failure.trace = std::mem::take(&mut trace);
        failure.at = Some(Instant::now());
    }

    /// What happened up to now, and before it the way to the last failure if
    /// that is what the report is about, or if nothing was said since.
    fn history(&self, failed: bool, known: &Known<'_>) -> Vec<String> {
        let (Ok(trace), Ok(failure)) = (self.trace.lock(), self.failure.lock()) else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        if failed || trace.is_empty() {
            lines = failure.trace.history(known);
        }
        lines.extend(trace.history(known));
        lines
    }

    /// The folder of the reports.
    pub fn dir(&self) -> &Path {
        &self.queue.dir
    }

    fn wipes(&self) -> MutexGuard<'_, u32> {
        self.wiped.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `delete`, which empties the folder, and forgets what is in
    /// memory. Whatever began before writes nothing any more.
    pub fn wipe<T>(&self, delete: impl FnOnce() -> T) -> T {
        let mut wipes = self.wipes();
        *wipes += 1;
        if let Ok(mut draft) = self.draft.lock() {
            draft.clear();
        }
        if let Ok(mut trace) = self.trace.lock() {
            *trace = Trace::new();
        }
        if let Ok(mut tried) = self.tried.lock() {
            tried.clear();
        }
        if let Ok(mut services) = self.services.lock() {
            services.clear();
        }
        if let Ok(mut failure) = self.failure.lock() {
            *failure = Failure::default();
        }
        self.check.forget();
        delete()
    }

    /// The report the window shows from now on, if nothing was deleted
    /// since `wipes`.
    fn show(&self, wipes: u32, body: &str) {
        let now = self.wipes();
        if *now == wipes
            && let Ok(mut draft) = self.draft.lock()
        {
            body.clone_into(&mut draft);
        }
    }

    /// Puts the report on screen into the queue, and no other text.
    fn release(&self, text: &str, automatic: bool) -> Result<String> {
        let _open = self.wipes();
        if text.is_empty() || self.draft.lock().is_ok_and(|draft| *draft != text) {
            return Err(String::from("not the report on screen"));
        }
        self.queue
            .put(text, automatic, now())
            .map_err(|e| e.to_string())
    }

    /// Reports that waited only because of the setting go with it.
    pub fn stop_automatic(&self) {
        self.queue.clear(true);
    }

    /// Sends `first`, then the others that wait, until one does not get
    /// through. None: `first` still waits.
    fn deliver(&self, url: &str, first: Option<&str>) -> Option<Outcome> {
        let wipes = *self.wipes();
        let _one = self.sending.lock().ok()?;
        let mut result = None;
        let mut ids: Vec<String> = first.map(str::to_string).into_iter().collect();
        ids.extend(
            self.queue
                .waiting(now())
                .into_iter()
                .map(|w| w.id)
                .filter(|id| Some(id.as_str()) != first),
        );
        for id in ids {
            let Some(body) = self.queue.read(&id) else {
                continue;
            };
            let outcome = send::send(url, &body);
            match &outcome {
                Outcome::Taken(number) => {
                    self.queue.remove(&id);
                    let current = self.wipes();
                    if *current == wipes {
                        self.queue.add_sent(number.clone(), title(&body), now());
                    }
                }
                Outcome::Refused => self.queue.remove(&id),
                // The receiver was closed for good: nothing is kept for it.
                Outcome::Gone => self.queue.clear(false),
                Outcome::Busy | Outcome::Later => {}
            }
            let go_on = matches!(outcome, Outcome::Taken(_) | Outcome::Refused);
            if Some(id.as_str()) == first {
                result = Some(outcome);
            }
            if !go_on {
                break;
            }
        }
        result
    }
}

/// Milliseconds since the program started; enough for 49 days.
fn now_ms() -> u32 {
    (crate::worker::app_seconds() * 1000.0) as u32
}

fn now() -> u64 {
    u64::try_from(jiff::Timestamp::now().as_second()).unwrap_or_default()
}

/// What "My reports" shows for a report: the start of its error, or of what
/// the user wrote.
fn title(body: &str) -> String {
    let report: Value = serde_json::from_str(body).unwrap_or_default();
    ["error", "words"]
        .iter()
        .filter_map(|key| report[key].as_str())
        .find_map(|text| text.lines().next())
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect()
}

/// What the interface knows about the problem.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProblemInput {
    kind: String,
    /// The last failure is what this is about, not the latest exchanges.
    failed: bool,
    language: String,
    page: String,
    error: String,
    words: String,
    contact: String,
    details: String,
    link: String,
    connected: String,
    found: String,
    adapter: String,
    protocol: String,
    brand: String,
    model: String,
    year: i32,
    /// Of the connected car, to cut it out. Maker, model and year stay.
    vin: String,
    recognised: String,
    waits: String,
    values: i32,
    units: i32,
}

/// So many names of adapters and files are kept.
const TRIED: usize = 40;

/// What an error about this job may name: the adapter, or the file with its
/// folders.
fn names_of(job: &Job) -> Vec<String> {
    match job {
        Job::OpenRemembered { route, then } => {
            let mut names = vec![route.device.clone(), route.name.clone()];
            names.extend(names_of(then));
            names
        }
        Job::OpenBle { id, name, .. } => vec![id.clone(), name.clone()],
        Job::OpenTcp { host, .. } | Job::OpenEnet { host } => vec![host.clone()],
        // "slcan:/dev/cu.usbmodem1234"
        Job::OpenCan { spec } => {
            let (_, device) = spec.split_once(':').unwrap_or(("", spec));
            vec![device.to_string()]
        }
        Job::OpenSerial { device, .. }
        | Job::OpenKkl { device, .. }
        | Job::OpenKklObd { device }
        | Job::ScanAllEcus { device, .. }
        | Job::KklCableCheck(device)
        | Job::KklFirstTest(device) => vec![device.clone()],
        // "stn:COM3"
        Job::ScanBmw { device, .. } | Job::ClearBmwUnit { device, .. } => {
            vec![device.trim_start_matches("stn:").to_string()]
        }
        // In one piece: a folder called "CAN" is no reason to cut that word
        // out of the whole report.
        Job::OpenReplay { path, .. } | Job::StartRecording(path) | Job::ImportCustomCsv(path) => {
            vec![Path::new(path).with_extension("").display().to_string()]
        }
        _ => Vec::new(),
    }
}

/// What the owner calls the car, unless it is only what the catalogue calls
/// it: "Golf" must not be cut out of a report about a Golf.
fn own_name(car: &crate::garage::GarageCar) -> Option<&str> {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let catalogue = words(&format!("{} {}", car.description, car.model));
    let name = car.name.as_str();
    // "Audi A4 B7 (2004 to 2008)", as a car that was recognised is called.
    let ours = || {
        caruspex_vehicles::catalog::all().iter().any(|g| {
            name.starts_with(g.brand) && caruspex_vehicles::catalog::display_name(g) == name
        })
    };
    // The demo car has its name from Caruspex, in every language.
    let demo = || {
        let demo = caruspex_link::writes::WRITES
            .iter()
            .any(|w| w.vin == car.vin);
        demo && name.contains("Caruspex")
    };
    (words(name).iter().any(|w| !catalogue.contains(w)) && !ours() && !demo()).then_some(name)
}

/// The names this computer knows that must not get into a report.
fn names_in(cars: &[crate::garage::GarageCar], last_port: &str, tried: &[String]) -> Vec<String> {
    let mut names = vec![last_port.to_string()];
    names.extend_from_slice(tried);
    for car in cars {
        names.extend(car.note.lines().map(str::to_string));
        names.extend(own_name(car).map(str::to_string));
        if let Some(way) = &car.connection {
            names.push(way.device.clone());
            names.push(way.name.clone());
        }
        names.extend(car.dedicated_adapters.iter().map(|a| a.device.clone()));
        names.extend(car.fingerprint.iter().map(|f| f.ecu_serial.clone()));
    }
    // A plain port says nothing about anybody and helps to understand.
    names.retain(|n| n.trim().len() >= 3 && !plain_port(n));
    names
}

/// Everything this computer knows that must not leave it.
struct Secrets {
    vins: Vec<String>,
    names: Vec<String>,
    home: String,
}

impl Secrets {
    /// `vin`: of the connected car, which need not be in the garage.
    fn of(state: &AppState, vin: &str) -> Self {
        let cars = crate::garage::load(&state.garage_path).unwrap_or_default();
        let last_port = state
            .settings
            .lock()
            .map(|s| s.last_port.clone())
            .unwrap_or_default();
        let tried = state.problems.tried.lock().map(|t| t.clone());
        let mut vins: Vec<String> = cars.iter().map(|c| c.vin.clone()).collect();
        vins.push(vin.to_string());
        vins.retain(|v| !v.is_empty());
        Self {
            vins,
            names: names_in(&cars, &last_port, &tried.unwrap_or_default()),
            home: home(),
        }
    }

    fn with<T>(&self, work: impl FnOnce(&Known<'_>) -> T) -> T {
        let vins: Vec<&str> = self.vins.iter().map(String::as_str).collect();
        let names: Vec<&str> = self.names.iter().map(String::as_str).collect();
        work(&Known {
            vins: &vins,
            names: &names,
            home: &self.home,
        })
    }
}

/// So many lines of the history go into a crash report.
const BEFORE_CRASH: usize = 100;

/// What happened up to a crash, cleaned like in every report.
pub(crate) fn before_crash(app: &AppHandle) -> Vec<String> {
    let Some(state) = app.try_state::<AppState>() else {
        return Vec::new();
    };
    let secrets = Secrets::of(&state, "");
    let mut lines = secrets.with(|known| state.problems.history(false, known));
    lines.drain(..lines.len().saturating_sub(BEFORE_CRASH));
    lines
}

/// The details and the history of a report. A crash that ended the program
/// brings its own history in its file; the one in memory began afterwards.
fn history_of(input: &ProblemInput, now: impl FnOnce() -> Vec<String>) -> (String, Vec<String>) {
    let (details, mut lines) = if input.kind == "crash" {
        crate::crash::parts(&input.details)
    } else {
        (input.details.as_str(), Vec::new())
    };
    // `failed`: the window survived it, so memory still has everything.
    if input.failed {
        lines.clear();
    }
    if !lines.is_empty() {
        lines.push(String::from("0.00 = Caruspex was started again"));
    }
    lines.extend(now());
    (details.to_string(), lines)
}

/// What the user opened or pressed, or what a page began, for the history in
/// the report: the name of a page or a text of the program, nothing typed.
#[tauri::command]
pub(crate) fn note_step(state: State<'_, AppState>, text: String) {
    state.problems.step(&text);
}

/// Lines of the log window on their way to the clipboard: also without the
/// names of adapters, which the window itself shows.
#[tauri::command]
pub(crate) async fn log_to_copy(app: AppHandle, text: String, vin: String) -> Result<String> {
    tauri::async_runtime::spawn_blocking(move || {
        Secrets::of(&app.state::<AppState>(), &vin).with(|known| {
            let lines: Vec<String> = text.lines().map(|l| clean_shown(l, known)).collect();
            lines.join("\n")
        })
    })
    .await
    .map_err(|e| e.to_string())
}

/// The report about `input`, cleaned.
fn report_of(state: &AppState, input: ProblemInput, secrets: &Secrets) -> String {
    let problems = &state.problems;
    // What a repair was is about the car alone.
    let repair = input.kind == "repair";
    let unless_repair = |of: fn() -> String| if repair { String::new() } else { of() };
    let unless_repair_now = |text: String| if repair { String::new() } else { text };
    let (details, trace) = history_of(&input, || {
        if repair {
            Vec::new()
        } else {
            secrets.with(|known| problems.history(input.failed, known))
        }
    });
    let report = ProblemReport {
        trace,
        kind: input.kind,
        app: env!("CARGO_PKG_VERSION").to_string(),
        system: unless_repair(device::system),
        bluetooth: unless_repair(device::bluetooth),
        services: if repair {
            String::new()
        } else {
            let services = problems.services.lock();
            services.map(|s| s.clone()).unwrap_or_default()
        },
        language: input.language,
        page: input.page,
        error: input.error,
        words: input.words,
        link: input.link,
        connected: input.connected,
        found: input.found,
        adapter: input.adapter,
        protocol: input.protocol,
        brand: input.brand,
        model: input.model,
        year: input.year,
        vin: unless_repair_now(input.vin.clone()),
        recognised: input.recognised,
        running: unless_repair_now(problems.running()),
        waits: input.waits,
        values: input.values,
        units: input.units,
        no_raw_log: !repair && state.settings.lock().is_ok_and(|s| !s.log_raw),
        details,
        contact: input.contact,
    };
    secrets.with(|known| report.body(known))
}

/// Makes the report and returns it exactly as it would be sent.
#[tauri::command]
pub(crate) async fn problem_draft(app: AppHandle, input: ProblemInput) -> Result<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let wipes = *state.problems.wipes();
        let secrets = Secrets::of(&state, &input.vin);
        let body = report_of(&state, input, &secrets);
        state.problems.show(wipes, &body);
        Ok(body)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The report the window shows, packed for an address (`pack_report`).
#[tauri::command]
pub(crate) fn problem_packed(text: String) -> String {
    caruspex_record::pack_report(&text)
}

#[derive(Debug, Serialize)]
pub(crate) struct Delivery {
    /// "sent", "waiting" (no internet), "busy" (it waits too) or "refused".
    state: &'static str,
    number: String,
}

/// Sends the report the window shows. `text` has to be that very text, so
/// what goes out is what was on screen. Without internet it waits.
#[tauri::command]
pub(crate) async fn problem_send(
    app: AppHandle,
    text: String,
    automatic: bool,
) -> Result<Delivery> {
    let url = send::receiver().ok_or("no receiver")?;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let problems = &state.problems;
        let id = problems.release(&text, automatic)?;
        let (state, number) = match problems.deliver(&url, Some(&id)) {
            Some(Outcome::Taken(number)) => ("sent", number),
            Some(Outcome::Refused | Outcome::Gone) => ("refused", String::new()),
            Some(Outcome::Busy) => ("busy", String::new()),
            Some(Outcome::Later) | None => ("waiting", String::new()),
        };
        Ok(Delivery { state, number })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Tries the waiting reports again: at the start, when the internet is back
/// and after the adapter is disconnected. Returns at once.
#[tauri::command]
pub(crate) fn problem_retry(app: AppHandle, state: State<'_, AppState>) {
    let Some(url) = send::receiver() else {
        return;
    };
    if state.problems.queue.waiting(now()).is_empty() {
        return;
    }
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<AppState>().problems.deliver(&url, None);
    });
}

#[derive(Debug, Serialize)]
pub(crate) struct Reports {
    /// Whether there is anybody to send to.
    receiver: bool,
    waiting: Vec<Waiting>,
    sent: Vec<Sent>,
}

/// "My reports": only on this device.
#[tauri::command]
pub(crate) fn problem_reports(state: State<'_, AppState>) -> Reports {
    Reports {
        receiver: send::receiver().is_some(),
        waiting: state.problems.queue.waiting(now()),
        sent: state.problems.queue.sent(),
    }
}

/// Deletes one waiting report, or with an empty id the list of sent ones.
#[tauri::command]
pub(crate) fn problem_forget(state: State<'_, AppState>, id: String) {
    if id.is_empty() {
        state.problems.queue.forget_sent();
    } else {
        state.problems.queue.remove(&id);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn problems(name: &str) -> Problems {
        let dir =
            std::env::temp_dir().join(format!("caruspex-problems-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Problems::new(dir)
    }

    fn line(problems: &Problems, text: &str) {
        problems.on_event("log_line", &json!({ "line": text }));
    }

    #[test]
    fn a_crash_brings_what_was_before_it() {
        let crash = |failed| ProblemInput {
            kind: String::from("crash"),
            details: String::from("Message: boom\n\nBefore it:\n12.40 = page: connect\n"),
            failed,
            ..ProblemInput::default()
        };
        let now = || vec![String::from("0.31 = page: start")];
        let (details, lines) = history_of(&crash(false), now);
        assert_eq!(details, "Message: boom\n");
        assert_eq!(
            lines,
            [
                "12.40 = page: connect",
                "0.00 = Caruspex was started again",
                "0.31 = page: start"
            ]
        );
        // The window survived it: memory has the same lines already.
        assert_eq!(history_of(&crash(true), now).1, now());
    }

    #[test]
    fn the_window_gets_the_line_without_the_vin_and_the_report_still_works() {
        let p = problems("window");
        let raw = "  > 22F190   ->   62F190575657 5A5A5A314B5A36573132333435 36 | ";
        line(&p, raw);
        assert!(!p.for_window(raw).contains("3334"));
        assert_eq!(p.for_window("  > 03   ->   4300 | "), "  > 03 -> 4300");
        let sent = p.history(false, &Known::default());
        assert_eq!(sent.len(), 1);
        assert!(
            sent[0].ends_with(p.for_window(raw).trim_start()),
            "{sent:?}"
        );
    }

    #[test]
    fn a_name_of_the_garage_goes_unless_it_is_the_model() {
        let car = |name: &str| -> crate::garage::GarageCar {
            let description = "VW Golf VI, 2009 to 2012";
            serde_json::from_value(json!({ "name": name, "description": description })).unwrap()
        };
        assert_eq!(names_in(&[car("VW Golf VI")], "COM5", &[]), [""; 0]);
        // What the garage calls a car by itself; its description has only
        // the years, the engine and the body.
        let found = caruspex_vehicles::catalog::find_generation("Audi", "A4", 2007).unwrap();
        let mut named = car(&caruspex_vehicles::catalog::display_name(found));
        named.description = "Baujahr 2007, Limousine".into();
        assert_eq!(names_in(&[named.clone()], "COM5", &[]), [""; 0]);
        named.name.push_str(" Oma");
        assert_eq!(names_in(&[named], "COM5", &[]).len(), 1);
        let mut demo = car("Caruspex demo car");
        assert_eq!(names_in(&[demo.clone()], "", &[]).len(), 1);
        demo.vin = caruspex_link::writes::WRITES[0].vin.to_string();
        assert_eq!(names_in(&[demo], "", &[]), [""; 0]);
        let port = "/dev/cu.usbserial-A50285BI";
        assert_eq!(
            names_in(&[car("Omas Golf")], port, &[]),
            [port, "Omas Golf"]
        );
        // The adapter that stays in the car, and the number of its unit.
        let car: crate::garage::GarageCar = serde_json::from_value(json!({
            "dedicatedAdapters": [{ "kind": "ble", "device": "Omas Stecker" }],
            "fingerprint": { "ecuSerial": "AB12C" },
        }))
        .unwrap();
        assert_eq!(names_in(&[car], "", &[]), ["Omas Stecker", "AB12C"]);
    }

    #[test]
    fn an_adapter_or_a_file_that_would_not_open_is_not_named() {
        let p = problems("tried");
        p.on_job(&Job::OpenBle {
            id: "id-1".into(),
            name: "Jakobs OBD".into(),
            kinds: 0,
            confirmed: true,
            protocol_order: String::new(),
        });
        let path: PathBuf = ["Kunden", "Meier GmbH", "golf.rec"].iter().collect();
        p.on_job(&Job::OpenReplay {
            path: path.display().to_string(),
            real_time: false,
            protocol_order: String::new(),
        });
        let names = names_in(&[], "", &p.tried.lock().unwrap());
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let known = Known {
            names: &names,
            ..Known::default()
        };
        let clean = |text: &str| caruspex_record::clean_text(text, &known);
        assert_eq!(
            clean("Could not connect to Jakobs OBD: timeout"),
            "Could not connect to <removed>: timeout"
        );
        let file = clean(&format!("{}: damaged", path.display()));
        assert_eq!(file, "<removed>.rec: damaged");
        // The adapter the search found by itself, and the port of a cable.
        p.on_event("names_met", &json!(["id-2", "Omas OBD"]));
        p.on_job(&Job::KklCableCheck("/dev/cu.usbserial-A50285BI".into()));
        let tried = p.tried.lock().unwrap().clone();
        for name in ["Omas OBD", "/dev/cu.usbserial-A50285BI"] {
            assert!(names_in(&[], "", &tried).contains(&name.to_string()));
        }
        // Only the newest ones are kept.
        for n in 0..100 {
            p.on_job(&Job::StartRecording(format!("file-{n}.rec")));
        }
        assert_eq!(p.tried.lock().unwrap().len(), TRIED);
    }

    #[test]
    fn the_services_belong_to_the_last_attempt() {
        let p = problems("services");
        let services = |p: &Problems| p.services.lock().unwrap().clone();
        let offered = "fff0 (fff1 notify, fff2 write)";
        p.on_event("ble_services", &json!({ "services": offered }));
        assert_eq!(services(&p), offered);
        p.on_job(&Job::OpenDemo);
        assert_eq!(services(&p), "");
        p.on_event("ble_services", &json!({ "services": offered }));
        p.wipe(|| ());
        assert_eq!(services(&p), "");
    }

    #[test]
    fn a_report_on_its_way_leaves_nothing_behind_after_a_wipe() {
        use std::io::{Read, Write};
        let p = problems("wipe");
        let body = r#"{"format":"caruspex-report","error":"x"}"#;
        p.show(0, body);
        let id = p.release(body, false).unwrap();
        // The receiver takes the report, and everything is deleted before
        // its answer arrives.
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", server.local_addr().unwrap());
        let outcome = std::thread::scope(|scope| {
            let sending = scope.spawn(|| p.deliver(&url, Some(&id)));
            let (mut stream, _) = server.accept().unwrap();
            let mut got = Vec::new();
            while !got.ends_with(body.as_bytes()) {
                let mut part = [0; 4096];
                let n = stream.read(&mut part).unwrap();
                assert!(n > 0, "the report did not arrive");
                got.extend_from_slice(&part[..n]);
            }
            p.wipe(|| std::fs::remove_dir_all(p.dir()).unwrap());
            let answer = r#"{"number":"K7M4-2QX9"}"#;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                answer.len()
            )
            .unwrap();
            drop(stream);
            sending.join().unwrap()
        });
        assert!(matches!(outcome, Some(Outcome::Taken(_))));
        assert!(!p.dir().exists());
        // Neither a draft made meanwhile nor the old text can be sent.
        p.show(0, body);
        assert!(p.release(body, true).is_err());
        assert!(!p.dir().exists());
        // From then on everything works again.
        p.show(1, body);
        assert!(p.release(body, false).is_ok());
        let _ = std::fs::remove_dir_all(p.dir());
    }

    #[test]
    fn a_failure_keeps_its_exchanges() {
        let p = problems("failure");
        line(&p, "  > 0100   ->   NO DATA | ");
        p.on_event("failed", &json!({ "error": "no answer" }));
        // The lost connection right after it adds nothing.
        p.on_event("closed", &json!({ "lost": "gone" }));
        line(&p, "  > 010C   ->   410C0FA0 | ");
        let known = Known::default();
        let failed = p.history(true, &known);
        assert_eq!(failed.len(), 3, "{failed:?}");
        assert!(failed[0].contains("> 01 00"), "{failed:?}");
        assert!(failed[1].ends_with("# failed: no answer"), "{failed:?}");
        let latest = p.history(false, &known);
        assert_eq!(latest, failed[2..]);
        assert!(latest[0].contains("> 01 0C"), "{latest:?}");
    }

    #[test]
    fn disconnecting_is_no_failure() {
        let p = problems("closed");
        line(&p, "  > 0100   ->   NO DATA | ");
        p.on_event("closed", &json!({}));
        p.on_event("uds_scan_finished", &json!({ "present": 3 }));
        assert!(p.failure.lock().unwrap().at.is_none());
        p.on_event("uds_scan_finished", &json!({ "present": 0 }));
        assert!(p.failure.lock().unwrap().at.is_some());
        assert_eq!(p.history(true, &Known::default()).len(), 1);
    }

    #[test]
    fn a_job_that_hangs_is_named_with_its_time() {
        let p = problems("hangs");
        assert_eq!(p.running(), "");
        p.step("read all: car");
        p.on_work("read vehicle data", true);
        assert!(p.running().starts_with("read vehicle data, 0."));
        line(&p, "  > 0902   ->   NO DATA | ");
        p.on_work("read vehicle data", false);
        assert_eq!(p.running(), "");
        let all = p.history(false, &Known::default());
        let texts: Vec<&str> = all
            .iter()
            .filter_map(|l| Some(l.split_once(' ')?.1))
            .collect();
        assert_eq!(
            texts[..3],
            [
                "= read all: car",
                "= read vehicle data",
                "> 09 02 -> NO DATA"
            ]
        );
        assert!(
            texts[3].starts_with("= read vehicle data done, 0."),
            "{texts:?}"
        );
    }

    #[test]
    fn a_title_for_my_reports() {
        assert_eq!(title(r#"{"error":"No answer\nmore"}"#), "No answer");
        assert_eq!(title(r#"{"words":"It stops"}"#), "It stops");
        assert_eq!(title("{}"), "");
    }

    #[test]
    fn without_internet_it_waits() {
        let p = problems("waits");
        let body = r#"{"format":"caruspex-report","error":"a"}"#;
        let id = p.queue.put(body, false, now()).unwrap();
        // Port 9 on this computer: nobody listens there.
        let outcome = p.deliver("http://127.0.0.1:9/", Some(&id));
        assert_eq!(outcome, Some(Outcome::Later));
        assert_eq!(p.queue.waiting(now()).len(), 1);
        assert!(p.queue.sent().is_empty());
    }
}
