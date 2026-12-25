// "Report a problem": the backend of the one window for it. It keeps the
// last exchanges with the car in memory, makes the report out of them and
// what the interface knows, and sends the text the user has seen, nothing
// else. Cleaning happens in one place, caruspex_record::report.
//
// Nothing here runs while values are read, apart from noting log lines: a
// report is made when the window asks for one and sent on a thread of its
// own that ends with it.
mod device;
pub mod queue;
mod send;
#[cfg(target_os = "ios")]
mod url_session;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use caruspex_record::{Known, ProblemReport, Trace};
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
    /// The exchanges up to the last failure, set aside before the next
    /// attempt pushes them out.
    failure: Mutex<Failure>,
    /// The report as the window shows it. Only this text can be sent.
    draft: Mutex<String>,
    queue: Queue,
    /// Names of the adapters and files tried last. An error names them, also
    /// when it never came to a connection the garage would know.
    tried: Mutex<Vec<String>>,
    /// One report at a time on its way.
    sending: Mutex<()>,
    /// How often everything was deleted. Held while a file is written, so
    /// a report that was on its way meanwhile leaves nothing behind.
    wiped: Mutex<u32>,
}

/// Where the reports are kept: next to the garage.
pub fn reports_dir(data_dir: &Path) -> PathBuf {
    data_dir
        .join("Caruspex")
        .join("Caruspex")
        .join("problem-reports")
}

impl Problems {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            trace: Mutex::new(Trace::new()),
            failure: Mutex::new(Failure::default()),
            draft: Mutex::new(String::new()),
            queue: Queue::new(dir),
            tried: Mutex::new(Vec::new()),
            sending: Mutex::new(()),
            wiped: Mutex::new(0),
        }
    }

    /// Every job for the worker comes by here.
    pub fn on_job(&self, job: &Job) {
        let names = names_of(job);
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

    /// Every event of the worker comes by here.
    pub fn on_event(&self, event: &str, payload: &Value) {
        match event {
            "log_line" => {
                if let (Some(line), Ok(mut trace)) = (payload["line"].as_str(), self.trace.lock()) {
                    trace.push(line);
                }
            }
            "failed" => self.set_aside(),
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

    fn exchanges(&self, failed: bool, known: &Known<'_>) -> Vec<String> {
        let clean = |trace: &Trace| trace.clean(known);
        if !failed
            && let Ok(trace) = self.trace.lock()
            && !trace.is_empty()
        {
            return clean(&trace);
        }
        self.failure
            .lock()
            .map(|failure| clean(&failure.trace))
            .unwrap_or_default()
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
        if let Ok(mut failure) = self.failure.lock() {
            *failure = Failure::default();
        }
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
pub struct ProblemInput {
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
    /// Of the connected car, only to cut it out.
    vin: String,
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
        // In one piece: a folder called "CAN" is no reason to cut that word
        // out of the whole report.
        Job::OpenReplay { path, .. } | Job::StartRecording(path) | Job::ImportCustomCsv(path) => {
            vec![Path::new(path).with_extension("").display().to_string()]
        }
        _ => Vec::new(),
    }
}

/// The names this computer knows that must not get into a report.
fn names_in(cars: &[crate::garage::GarageCar], last_port: &str, tried: &[String]) -> Vec<String> {
    let mut names = vec![last_port.to_string()];
    names.extend_from_slice(tried);
    for car in cars {
        names.extend(car.note.lines().map(str::to_string));
        if let Some(way) = &car.connection {
            names.push(way.device.clone());
            names.push(way.name.clone());
        }
    }
    // A plain port says nothing about anybody and helps to understand.
    names.retain(|n| n.trim().len() >= 3 && !n.starts_with("COM") && !n.starts_with("/dev/"));
    names
}

/// Makes the report and returns it exactly as it would be sent.
#[tauri::command]
pub async fn problem_draft(app: AppHandle, input: ProblemInput) -> Result<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let wipes = *state.problems.wipes();
        let cars = crate::garage::load(&state.garage_path).unwrap_or_default();
        let last_port = state
            .settings
            .lock()
            .map(|s| s.last_port.clone())
            .unwrap_or_default();
        let tried = state.problems.tried.lock().map(|t| t.clone());
        let names = names_in(&cars, &last_port, &tried.unwrap_or_default());
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut vins: Vec<&str> = cars.iter().map(|c| c.vin.as_str()).collect();
        vins.push(&input.vin);
        vins.retain(|v| !v.is_empty());
        let home = dirs::home_dir()
            .map(|h| h.display().to_string())
            .unwrap_or_default();
        let known = Known {
            vins: &vins,
            names: &names,
            home: &home,
        };
        let problems = &state.problems;
        let body = ProblemReport {
            trace: problems.exchanges(input.failed, &known),
            kind: input.kind,
            app: env!("CARGO_PKG_VERSION").to_string(),
            system: device::system(),
            bluetooth: device::bluetooth(),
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
            details: input.details,
            contact: input.contact,
        }
        .body(&known);
        problems.show(wipes, &body);
        Ok(body)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Debug, Serialize)]
pub struct Delivery {
    /// "sent", "waiting" (no internet), "busy" (it waits too) or "refused".
    state: &'static str,
    number: String,
}

/// Sends the report the window shows. `text` has to be that very text, so
/// what goes out is what was on screen. Without internet it waits.
#[tauri::command]
pub async fn problem_send(app: AppHandle, text: String, automatic: bool) -> Result<Delivery> {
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
pub fn problem_retry(app: AppHandle, state: State<'_, AppState>) {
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
pub struct Reports {
    /// Whether there is anybody to send to.
    receiver: bool,
    waiting: Vec<Waiting>,
    sent: Vec<Sent>,
}

/// "My reports": only on this device.
#[tauri::command]
pub fn problem_reports(state: State<'_, AppState>) -> Reports {
    Reports {
        receiver: send::receiver().is_some(),
        waiting: state.problems.queue.waiting(now()),
        sent: state.problems.queue.sent(),
    }
}

/// Deletes one waiting report, or with an empty id the list of sent ones.
#[tauri::command]
pub fn problem_forget(state: State<'_, AppState>, id: String) {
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
    fn an_adapter_or_a_file_that_would_not_open_is_not_named() {
        let p = problems("tried");
        p.on_job(&Job::OpenBle {
            id: "id-1".into(),
            name: "Jakobs OBD".into(),
            kinds: 0,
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
        // Only the newest ones are kept.
        for n in 0..100 {
            p.on_job(&Job::StartRecording(format!("file-{n}.rec")));
        }
        assert_eq!(p.tried.lock().unwrap().len(), TRIED);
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
        let failed = p.exchanges(true, &known);
        assert_eq!(failed.len(), 1);
        assert!(failed[0].contains("01 00"), "{failed:?}");
        let latest = p.exchanges(false, &known);
        assert_eq!(latest.len(), 1);
        assert!(latest[0].contains("01 0C"), "{latest:?}");
    }

    #[test]
    fn disconnecting_is_no_failure() {
        let p = problems("closed");
        line(&p, "  > 0100   ->   NO DATA | ");
        p.on_event("closed", &json!({}));
        p.on_event("uds_scan_finished", &json!({ "present": 3 }));
        assert!(p.exchanges(true, &Known::default()).is_empty());
        p.on_event("uds_scan_finished", &json!({ "present": 0 }));
        assert_eq!(p.exchanges(true, &Known::default()).len(), 1);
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
