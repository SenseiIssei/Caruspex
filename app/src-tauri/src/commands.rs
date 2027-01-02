// The Tauri commands of app/src/api/contract.ts. Commands that talk to the
// car put a job into the worker's channel and return at once; the answer
// comes as events. Lookups answer directly.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, State, Window};
#[cfg(desktop)]
use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::AppState;
use crate::advice::{self, AdviceInputArg};
use crate::compare;
use crate::garage::{self, GarageCar};
use crate::log_file::LogFile;
use crate::measure::{BatteryInputArg, SpeedSampleArg, TripConfigArg};
use crate::rows::{ConnectRoute, KnownUnit, UdsScan};
use crate::settings::{self, AppSettings};
use crate::texts::{args, mw};
use crate::tune::TuneInputArg;
use crate::worker::Job;
use crate::{functions, knowledge, measure, open_with, pdf, tune, update};

type Result<T> = std::result::Result<T, String>;

fn job(state: &State<'_, AppState>, job: Job) {
    state.problems.on_job(&job);
    state.worker.send(job);
}

/// A connect job, after the way that worked last time for this car when
/// the interface knows one. `truck`: the J1939 bit rate in kbit/s (0 for
/// both in turn) when the interface connects to a truck, `None` for cars.
fn connect_job(
    state: &State<'_, AppState>,
    remembered: Option<ConnectRoute>,
    truck: Option<u32>,
    protocol_order: &str,
    then: Job,
) {
    // J1939 and a CAN interface lead over CAN. For a car whose order leaves
    // it out nothing is opened at all.
    let over_can = truck.is_some() || matches!(then, Job::OpenCan { .. });
    if over_can && caruspex_link::elm327::order_leaves_out_can(protocol_order) {
        job(state, Job::RefuseCan);
        return;
    }
    job(state, Job::SetTruck(truck));
    match remembered {
        Some(route) => job(
            state,
            Job::OpenRemembered {
                route,
                then: Box::new(then),
            },
        ),
        None => job(state, then),
    }
}

// --- Language -----------------------------------------------------------------------

/// "auto" follows the system language when Caruspex has it, English
/// otherwise (Settings.cpp effectiveLanguage).
pub(crate) fn effective_language(code: &str) -> String {
    if caruspex_i18n::languages().iter().any(|i| i.code == code) {
        return code.to_string();
    }
    let system = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    caruspex_i18n::language_info(caruspex_i18n::language_from_code(&system))
        .code
        .to_string()
}

pub(crate) fn apply_language(code: &str) {
    use caruspex_i18n::{Language, language_from_code, set_language};
    set_language(if code == "de" {
        Language::German
    } else {
        language_from_code(code)
    });
}

// --- App and window ---------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AppInfo {
    version: String,
    has_ble: bool,
    /// iPhone and iPad: this build may use the OBDLink MX+.
    accessories: bool,
    platform: &'static str,
    documents_dir: String,
}

#[tauri::command]
pub(crate) fn app_info(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    if !state.ready.swap(true, Ordering::SeqCst) {
        start_cli_tasks(&app, &state);
    }
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        has_ble: true,
        #[cfg(target_os = "ios")]
        accessories: caruspex_link::accessory::allowed(),
        #[cfg(not(target_os = "ios"))]
        accessories: false,
        platform: if cfg!(windows) {
            "windows"
        } else if cfg!(target_os = "macos") {
            "macos"
        } else if cfg!(target_os = "android") {
            "android"
        } else if cfg!(target_os = "ios") {
            "ios"
        } else {
            "linux"
        },
        documents_dir: app
            .path()
            .document_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
    }
}

#[tauri::command]
pub(crate) fn set_language(code: String) {
    apply_language(&code);
}

/// The units the pages show (metric, us or uk), so the sentences of the checks
/// name the same ones.
#[tauri::command]
pub(crate) fn set_units(system: String) {
    caruspex_i18n::set_units(caruspex_i18n::Units::from_key(&system));
}

/// Size of everything in the window (the font size of the settings), the
/// way the zoom of a browser does it, so charts and the X-ray view keep
/// their mouse positions.
#[tauri::command]
pub(crate) fn set_zoom(app: AppHandle, scale: f64) -> Result<()> {
    let scale = if scale.is_finite() {
        scale.clamp(0.8, 1.6)
    } else {
        1.0
    };
    match app.get_webview_window("main") {
        Some(window) => window.set_zoom(scale).map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

/// The strips above and below the page on a phone follow the look of the
/// app: `appearance` is the setting (auto, light, dark), `light` what came
/// out of it, `color` that of the title bar. Does nothing on a desktop.
#[tauri::command]
pub(crate) async fn set_system_bars(appearance: String, light: bool, color: String) {
    #[cfg(target_os = "android")]
    let _ = tauri::async_runtime::spawn_blocking(move || {
        crate::android::set_system_bars(light, &color)
    })
    .await;
    #[cfg(target_os = "ios")]
    crate::ios::set_appearance(&appearance);
    // Each system needs only a part of it.
    let _ = (&appearance, light);
    #[cfg(not(target_os = "android"))]
    let _ = color;
}

/// Android: reads a text aloud, because its WebView cannot. False when there
/// is no voice for the language that works without the internet. An empty
/// text only gets the speech output ready. The other systems speak from the
/// page.
#[tauri::command]
pub(crate) async fn speak(language: String, text: String) -> bool {
    #[cfg(target_os = "android")]
    let spoken =
        tauri::async_runtime::spawn_blocking(move || crate::android::speak(&language, &text))
            .await
            .unwrap_or(false);
    #[cfg(not(target_os = "android"))]
    let spoken = {
        let _ = (language, text);
        false
    };
    spoken
}

/// Android: silence, and the speech output is given back.
#[tauri::command]
pub(crate) async fn stop_speaking() {
    #[cfg(target_os = "android")]
    let _ = tauri::async_runtime::spawn_blocking(crate::android::stop_speaking).await;
}

/// A store brings the updates: no question about them and no settings.
#[tauri::command]
pub(crate) async fn from_store() -> bool {
    tauri::async_runtime::spawn_blocking(update::from_store)
        .await
        .unwrap_or(false)
}

#[tauri::command]
pub(crate) async fn check_for_update(state: State<'_, AppState>) -> Result<Value> {
    let allowed = state
        .settings
        .lock()
        .map(|s| s.check_updates && s.update_choice_made)
        .unwrap_or(false)
        && state.cli.allows_update_check();
    // The answer may be from before, when the app came from the release page.
    if !allowed || from_store().await {
        return Ok(Value::Null);
    }
    let found = tauri::async_runtime::spawn_blocking(|| update::check(env!("CARGO_PKG_VERSION")))
        .await
        .map_err(|e| e.to_string())?;
    let Some(found) = found else {
        return Ok(Value::Null);
    };
    let can_install = found.package.is_some() && update::this_method() != update::Method::PageOnly;
    let german = caruspex_i18n::language() == caruspex_i18n::Language::German;
    let info = json!({
        "version": found.version,
        // A phone keeps the way through the browser, in case Android does not
        // let Caruspex install.
        "url": if can_install && cfg!(desktop) { found.page() } else { update::fallback_url(&found) },
        "notes": update::notes_in(&found.notes, german),
        "date": found.date,
        "canInstall": can_install,
    });
    // install_update takes the package from here, never from the interface.
    if let Ok(mut slot) = state.update.lock() {
        *slot = Some(found);
    }
    Ok(info)
}

/// Where Android keeps a loaded APK; the files cache goes with "Delete all
/// data". Only for the APK: a new download empties it.
pub(crate) fn apk_folder(app: &AppHandle) -> Option<PathBuf> {
    Some(
        app.path()
            .app_cache_dir()
            .ok()?
            .join("files")
            .join("update"),
    )
}

/// Android: the switch that lets Caruspex open the installer.
#[tauri::command]
pub(crate) async fn open_install_settings() -> Result<()> {
    #[cfg(target_os = "android")]
    return tauri::async_runtime::spawn_blocking(crate::android::open_install_settings)
        .await
        .map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "android"))]
    Err(String::from("open_install_settings"))
}

/// Downloads the release found by check_for_update, checks its signature
/// and installs it. Answers "quit" (the app ends a moment later and the new
/// version starts), "page" (this copy cannot be replaced, the download
/// is open in the browser), or on Android "asked" (its installer is open) and
/// "notAllowed" (see open_install_settings). Progress comes as
/// update_progress events.
#[tauri::command]
pub(crate) async fn install_update(app: AppHandle, state: State<'_, AppState>) -> Result<String> {
    let found = state
        .update
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| {
            caruspex_i18n::l(
                "Es wurde noch keine neue Version gefunden.",
                "No new version has been found yet.",
            )
            .to_string()
        })?;
    if state.installing.swap(true, Ordering::SeqCst) {
        return Err(caruspex_i18n::l(
            "Die Aktualisierung läuft schon.",
            "The update is already running.",
        )
        .to_string());
    }
    let emitter = app.clone();
    let phone = apk_folder(&app).unwrap_or_default();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut last = (0u64, std::time::Instant::now());
        let mut progress = |received: u64, total: u64| {
            // A few updates per second are enough for the bar.
            let done = total > 0 && received >= total;
            if done || received == 0 || last.1.elapsed() >= Duration::from_millis(100) {
                last = (received, std::time::Instant::now());
                let _ = emitter.emit(
                    "update_progress",
                    json!({ "received": received, "total": total }),
                );
            }
        };
        update::install(&found, &phone, &mut progress).map(|outcome| (outcome, found))
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r);
    state.installing.store(false, Ordering::SeqCst);
    let (outcome, found) = result?;
    match outcome {
        update::Outcome::Quit => {
            // Give the interface a moment to say so, then make room for the
            // installer or the new version.
            if let Some(window) = app.get_webview_window("main") {
                save_geometry(&window.as_ref().window());
            }
            let handle = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(800));
                handle.exit(0);
            });
            Ok("quit".into())
        }
        update::Outcome::Page => {
            open_with::address(&app, &update::fallback_url(&found))?;
            Ok("page".into())
        }
        update::Outcome::Asked => Ok("asked".into()),
        update::Outcome::NotAllowed => Ok("notAllowed".into()),
    }
}

#[tauri::command]
pub(crate) fn open_url(app: AppHandle, url: String) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:")) {
        return Err(url);
    }
    open_with::address(&app, &url)
}

/// The page of the system settings for pairing an adapter or joining its
/// Wi-Fi. Only these fixed addresses, never one from the interface.
#[tauri::command]
pub(crate) fn open_system_settings(app: AppHandle, page: String) -> Result<()> {
    let address = settings_page(&page).ok_or(page)?;
    open_with::address(&app, address)
}

fn settings_page(page: &str) -> Option<&'static str> {
    if cfg!(target_os = "windows") {
        match page {
            "bluetooth" => Some("ms-settings:bluetooth"),
            "wifi" => Some("ms-settings:network-wifi"),
            _ => None,
        }
    } else if cfg!(target_os = "macos") {
        match page {
            "bluetooth" => Some("x-apple.systempreferences:com.apple.BluetoothSettings"),
            "wifi" => Some("x-apple.systempreferences:com.apple.wifi-settings-extension"),
            _ => None,
        }
    } else {
        None
    }
}

// --- Settings ----------------------------------------------------------------------------

#[tauri::command]
pub(crate) fn load_settings(state: State<'_, AppState>) -> AppSettings {
    state.settings.lock().map(|s| s.clone()).unwrap_or_default()
}

#[tauri::command]
pub(crate) fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    values: AppSettings,
) -> Result<()> {
    let values = values.sanitized();
    // They hold for this session even if the file cannot be written.
    let saved = settings::save_settings(&state.config_dir, &values);
    if let Ok(mut current) = state.settings.lock() {
        if current.auto_report && !values.auto_report {
            state.problems.stop_automatic();
        }
        *current = values.clone();
    }
    open_log_file(&app, &values);
    job(&state, Job::ApplySettings(values));
    saved
}

#[tauri::command]
pub(crate) fn open_config_location(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    let path = settings::settings_path(&state.config_dir);
    if path.exists() {
        open_with::file_in_folder(&app, &path)
    } else {
        open_with::folder(&app, &state.config_dir)
    }
}

/// A log line of the interface itself into the log file. The worker's lines
/// (log_line) are written on their way out, so the interface only sends the
/// ones it makes; in Qt all of them went through MainWindow::appendLog.
/// Returns the line as the window shows it.
#[tauri::command]
pub(crate) fn write_log(state: State<'_, AppState>, line: String) -> String {
    crate::write_log_line(&state.log_file, &line);
    state.problems.for_window(&line)
}

/// Opens, switches or closes the log file (MainWindow::applySettings).
pub(crate) fn open_log_file(app: &AppHandle, values: &AppSettings) {
    let state = app.state::<AppState>();
    let Ok(mut slot) = state.log_file.lock() else {
        return;
    };
    let want = values.log_to_file && !values.log_path.is_empty();
    let path = PathBuf::from(&values.log_path);
    let changed = slot.as_ref().is_some_and(|open| open.path() != path);
    if slot.is_some() && (!want || changed) {
        *slot = None;
    }
    if want && slot.is_none() {
        match LogFile::open(path) {
            Ok(file) => *slot = Some(file),
            Err(_) => {
                // Swallowing this silently would be the worst option: the
                // user would otherwise believe the log is being written.
                let line = args(
                    &mw(
                        "Protokolldatei %1 lässt sich nicht schreiben. Es wird nur hier im Fenster protokolliert.",
                        "Cannot write log file %1. Logging only here in the window.",
                    ),
                    &[&values.log_path],
                );
                let line = state.problems.for_window(&line);
                let _ = app.emit("log_line", json!({ "line": line }));
            }
        }
    }
}

// --- Files -----------------------------------------------------------------------------------

#[derive(Deserialize)]
pub(crate) struct FileFilter {
    name: String,
    extensions: Vec<String>,
}

fn file_dialog(
    app: &AppHandle,
    title: &str,
    filters: &[FileFilter],
) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    let mut dialog = app.dialog().file().set_title(title);
    #[cfg(desktop)]
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    for f in filters {
        let extensions: Vec<&str> = f.extensions.iter().map(String::as_str).collect();
        dialog = dialog.add_filter(&f.name, &extensions);
    }
    dialog
}

#[cfg(desktop)]
fn ask_save_path(
    app: &AppHandle,
    title: &str,
    suggested: &str,
    filters: &[FileFilter],
) -> Option<PathBuf> {
    let mut dialog = file_dialog(app, title, filters).set_file_name(suggested);
    if let Ok(dir) = app.path().document_dir() {
        dialog = dialog.set_directory(dir);
    }
    dialog.blocking_save_file().and_then(|p| p.into_path().ok())
}

#[cfg(not(target_os = "android"))]
fn ask_open_path(app: &AppHandle, title: &str, filters: &[FileFilter]) -> Option<PathBuf> {
    file_dialog(app, title, filters)
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok())
}

/// iOS writes into the app's own documents folder, which the Files app
/// shows as "On My iPhone > Caruspex": the save dialog of the system only
/// moves a file that is finished already. A name that is taken gets a
/// number.
#[cfg(target_os = "ios")]
fn ask_save_path(
    app: &AppHandle,
    _title: &str,
    suggested: &str,
    _filters: &[FileFilter],
) -> Option<PathBuf> {
    let dir = app.path().document_dir().ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(free_name(&dir, suggested))
}

/// Where a log or a recording goes on a phone. A recording empties the file
/// it gets, so a name that is taken must not come back. The settings suggest
/// the log file with its whole path, of which only the name counts.
#[cfg(any(mobile, test))]
fn new_file_in(dir: &Path, suggested: &str) -> PathBuf {
    let path = Path::new(suggested);
    match path.file_name() {
        Some(name) if path.is_absolute() => free_name(dir, &name.to_string_lossy()),
        _ => free_name(dir, suggested),
    }
}

/// A suggested name as one file name: path separators, ':' and control
/// characters become '_', and an empty name, "." or ".." becomes "file".
#[cfg(any(mobile, test))]
fn sanitize_file_name(suggested: &str) -> String {
    let name: String = suggested
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    if name.is_empty() || name == "." || name == ".." {
        "file".to_string()
    } else {
        name
    }
}

/// `suggested` in `dir`, or with " 2", " 3" and so on before the extension
/// when there is such a file already.
#[cfg(any(mobile, test))]
fn free_name(dir: &Path, suggested: &str) -> PathBuf {
    let name = sanitize_file_name(suggested);
    let first = dir.join(&name);
    let stem = first.file_stem().unwrap_or_default().to_string_lossy();
    let extension = first.extension().map(|e| e.to_string_lossy());
    let mut path = first.clone();
    let mut number = 2;
    while path.exists() {
        path = dir.join(match &extension {
            Some(extension) => format!("{stem} {number}.{extension}"),
            None => format!("{stem} {number}"),
        });
        number += 1;
    }
    path
}

/// After the file at a path of ask_save_path is written: what to show.
#[cfg(target_os = "ios")]
fn finish_save(path: &Path) -> Result<String> {
    Ok(path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default())
}

/// After the file at a path of ask_save_path is written: what to show.
#[cfg(desktop)]
fn finish_save(path: &Path) -> Result<String> {
    Ok(path.display().to_string())
}

// Android's file dialog hands out content:// addresses instead of paths.
// A save is written to a file in the cache first and then copied to the
// address (finish_save); a picked file is copied into the cache, so
// everything behind it (replays, models, backups) reads a normal path.
#[cfg(target_os = "android")]
static PENDING_SAVES: std::sync::Mutex<Vec<(PathBuf, String)>> = std::sync::Mutex::new(Vec::new());

#[cfg(target_os = "android")]
fn android_cache(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let dir = app.path().app_cache_dir().ok()?.join("files");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(sanitize_file_name(name)))
}

#[cfg(target_os = "android")]
fn ask_save_path(
    app: &AppHandle,
    title: &str,
    suggested: &str,
    filters: &[FileFilter],
) -> Option<PathBuf> {
    use tauri_plugin_dialog::FilePath;
    match file_dialog(app, title, filters)
        .set_file_name(suggested)
        .blocking_save_file()?
    {
        FilePath::Path(path) => Some(path),
        FilePath::Url(url) => {
            let path = android_cache(app, suggested)?;
            if let Ok(mut pending) = PENDING_SAVES.lock() {
                pending.retain(|(p, _)| *p != path);
                pending.push((path.clone(), url.to_string()));
            }
            Some(path)
        }
    }
}

#[cfg(target_os = "android")]
fn ask_open_path(app: &AppHandle, title: &str, filters: &[FileFilter]) -> Option<PathBuf> {
    use tauri_plugin_dialog::FilePath;
    match file_dialog(app, title, filters).blocking_pick_file()? {
        FilePath::Path(path) => Some(path),
        FilePath::Url(url) => {
            let (name, data) = crate::android::read_uri(url.as_str()).ok()?;
            let path = android_cache(app, &name)?;
            std::fs::write(&path, data).ok()?;
            Some(path)
        }
    }
}

#[cfg(target_os = "android")]
fn finish_save(path: &Path) -> Result<String> {
    let uri = PENDING_SAVES.lock().ok().and_then(|mut pending| {
        let at = pending.iter().position(|(p, _)| p == path)?;
        Some(pending.remove(at).1)
    });
    let Some(uri) = uri else {
        return Ok(path.display().to_string());
    };
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(path);
    crate::android::write_uri(&uri, &data)?;
    Ok(path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or(uri))
}

// An export from an open recording must never replace the recording,
// even if the chosen name is another link to the same file.
fn write_text(path: &Path, content: &str, create_new: bool) -> Result<()> {
    if !create_new {
        return std::fs::write(path, content.as_bytes()).map_err(|e| e.to_string());
    }
    let mut file = std::fs::File::create_new(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            caruspex_i18n::l(
                "Diese Datei ist bereits vorhanden. Bitte wähle einen anderen Namen.",
                "This file already exists. Please choose another name.",
            )
            .to_string()
        } else {
            e.to_string()
        }
    })?;
    file.write_all(content.as_bytes())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) async fn save_text_file(
    app: AppHandle,
    title: String,
    suggested_name: String,
    filters: Vec<FileFilter>,
    content: String,
    create_new: Option<bool>,
) -> Result<Option<String>> {
    let Some(path) = ask_save_path(&app, &title, &suggested_name, &filters) else {
        return Ok(None);
    };
    write_text(&path, &content, create_new.unwrap_or(false))?;
    finish_save(&path).map(Some)
}

/// Copies a file the program made to where the user wants it, and shows it
/// there on a computer. None if they cancelled.
pub(crate) fn save_copy(
    app: &AppHandle,
    title: &str,
    suggested: &str,
    file: &Path,
) -> Result<Option<String>> {
    let filter = [FileFilter {
        name: "ZIP".into(),
        extensions: vec!["zip".into()],
    }];
    let Some(path) = ask_save_path(app, title, suggested, &filter) else {
        return Ok(None);
    };
    std::fs::copy(file, &path).map_err(|e| e.to_string())?;
    let shown = finish_save(&path)?;
    // The file is saved, whether or not a window opens for it.
    #[cfg(desktop)]
    let _ = open_with::file_in_folder(app, &path);
    Ok(Some(shown))
}

#[tauri::command]
pub(crate) async fn save_pdf(
    app: AppHandle,
    title: String,
    suggested_name: String,
    html: String,
) -> Result<Option<String>> {
    #[cfg(desktop)]
    let pdf_filter = [FileFilter {
        name: "PDF".into(),
        extensions: vec!["pdf".into()],
    }];
    // A phone has no hidden window to print from: the report is saved as
    // an HTML page, which every browser there shows and prints.
    #[cfg(mobile)]
    let (suggested_name, pdf_filter) = (
        Path::new(&suggested_name)
            .with_extension("html")
            .display()
            .to_string(),
        [FileFilter {
            name: "HTML".into(),
            extensions: vec!["html".into()],
        }],
    );
    let Some(mut path) = ask_save_path(&app, &title, &suggested_name, &pdf_filter) else {
        return Ok(None);
    };
    if path.extension().is_none() {
        path.set_extension(if cfg!(mobile) { "html" } else { "pdf" });
    }
    match pdf::write_report(&app, html, path.clone(), true).await? {
        pdf::Written::File => finish_save(&path).map(Some),
        pdf::Written::PrintDialog => Ok(None),
    }
}

fn report_path_authorized(cli_report: Option<&str>, path: &str) -> bool {
    cli_report.is_some_and(|allowed| allowed == path)
}

/// Writes the report without asking (--report): PDF, or HTML when the path
/// ends in .html or .htm. During a --report run the program ends afterwards.
#[tauri::command]
pub(crate) async fn write_report(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    html: String,
) -> Result<bool> {
    if !report_path_authorized(state.cli.report.as_deref(), &path) {
        return Err("write_report is only allowed for the --report output path".to_string());
    }
    state.report_stage.store(REPORT_WRITING, Ordering::Relaxed);
    let ok = matches!(
        pdf::write_report(&app, html, PathBuf::from(&path), false).await,
        Ok(pdf::Written::File)
    );
    state.report_stage.store(REPORT_WRITTEN, Ordering::Relaxed);
    let text = if ok {
        args(
            &mw("Prüfbericht gespeichert: %1", "Diagnostic report saved: %1"),
            &[&path],
        )
    } else {
        args(
            &mw(
                "Prüfbericht ließ sich nicht schreiben: %1",
                "The diagnostic report could not be written: %1",
            ),
            &[&path],
        )
    };
    finish(&app, if ok { 0 } else { 1 }, &text);
    Ok(ok)
}

#[derive(Serialize)]
pub(crate) struct OpenedTextFile {
    path: String,
    content: String,
}

#[tauri::command]
pub(crate) async fn open_text_file(
    app: AppHandle,
    title: String,
    filters: Vec<FileFilter>,
) -> Result<Option<OpenedTextFile>> {
    let Some(path) = ask_open_path(&app, &title, &filters) else {
        return Ok(None);
    };
    let data = std::fs::read(&path).map_err(|e| e.to_string())?;
    Ok(Some(OpenedTextFile {
        path: path.display().to_string(),
        content: String::from_utf8_lossy(&data).into_owned(),
    }))
}

#[tauri::command]
pub(crate) async fn pick_save_path(
    app: AppHandle,
    title: String,
    suggested_name: String,
    filters: Vec<FileFilter>,
) -> Result<Option<String>> {
    // On a phone these files (log, recording) are written while the app
    // runs, which the address of a file dialog cannot take: they go into the
    // app's own documents folder, which a computer sees over USB (Android)
    // and the Files app shows (iOS).
    #[cfg(mobile)]
    {
        let _ = (title, filters);
        let dir = app.path().document_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = new_file_in(&dir, &suggested_name);
        Ok(Some(path.display().to_string()))
    }
    #[cfg(desktop)]
    Ok(ask_save_path(&app, &title, &suggested_name, &filters).map(|p| p.display().to_string()))
}

#[tauri::command]
pub(crate) async fn pick_open_path(
    app: AppHandle,
    title: String,
    filters: Vec<FileFilter>,
) -> Result<Option<String>> {
    Ok(ask_open_path(&app, &title, &filters).map(|p| p.display().to_string()))
}

/// Windows only: a path past the usual rules (`\\?`, `\\.`, `\??`), which
/// can lead to a device or another computer. No file dialog gives one.
fn is_device_path(path: &Path) -> bool {
    let text = path.to_string_lossy().replace('/', "\\");
    cfg!(windows)
        && [r"\\?\", r"\\.\", r"\??\"]
            .iter()
            .any(|start| text.starts_with(start))
}

/// The bytes of a 3D model the user picked for the X-ray view (a .glb, or a
/// .gltf with the buffers and pictures it names next to it). Only these file
/// types, and not more than a large model needs.
#[tauri::command]
pub(crate) async fn read_model_file(path: String) -> Result<tauri::ipc::Response> {
    const TYPES: [&str; 8] = ["glb", "gltf", "bin", "png", "jpg", "jpeg", "webp", "ktx2"];
    const LIMIT: u64 = 512 * 1024 * 1024;
    let path = PathBuf::from(path);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if !TYPES.contains(&ext.as_str()) {
        return Err(args(
            caruspex_i18n::l("%1: kein glTF-Modell", "%1: not a glTF model"),
            &[&path.display()],
        ));
    }
    if is_device_path(&path) {
        return Err(args(
            caruspex_i18n::l(
                "%1: keine Datei auf diesem Gerät",
                "%1: not a file on this device",
            ),
            &[&path.display()],
        ));
    }
    let size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
    if size > LIMIT {
        return Err(args(
            caruspex_i18n::l("%1: größer als 512 MB", "%1: larger than 512 MB"),
            &[&path.display()],
        ));
    }
    tauri::async_runtime::spawn_blocking(move || std::fs::read(&path))
        .await
        .map_err(|e| e.to_string())?
        .map(tauri::ipc::Response::new)
        .map_err(|e| e.to_string())
}

// --- Garage ----------------------------------------------------------------------------------

#[tauri::command]
pub(crate) fn garage_load(state: State<'_, AppState>) -> Result<Vec<GarageCar>> {
    garage::load(&state.garage_path)
}

#[tauri::command]
pub(crate) fn garage_save(state: State<'_, AppState>, cars: Vec<GarageCar>) -> Result<()> {
    garage::save(&state.garage_path, &cars)?;
    crate::worker::only_cars(&state.config_dir, |id| {
        cars.iter().any(|c| c.id == id || c.vin == id)
    });
    crate::worker::fuel_totals_only_cars(&state.config_dir, |id| {
        cars.iter().any(|c| c.id == id || c.vin == id)
    });
    crate::worker::car_recent_only_cars(&state.config_dir, |id| {
        cars.iter().any(|c| c.id == id || c.vin == id)
    });
    let ids = cars.into_iter().flat_map(|c| [c.id, c.vin]);
    state.worker.send(crate::worker::Job::GarageCars(
        ids.filter(|id| !id.is_empty()).collect(),
    ));
    Ok(())
}

/// Whether the file could take these cars, before a backup is loaded into the
/// garage: an error when a value is of the wrong kind.
#[tauri::command]
pub(crate) async fn garage_check(cars: Vec<GarageCar>) {
    drop(cars);
}

/// The copy of a garage that was damaged when it was loaded, until the user
/// has read about it.
#[tauri::command]
pub(crate) fn garage_damaged(state: State<'_, AppState>) -> Option<String> {
    garage::damaged_notice(&state.garage_path).map(|p| p.display().to_string())
}

#[tauri::command]
pub(crate) fn garage_damaged_seen(state: State<'_, AppState>) -> Result<()> {
    garage::damaged_seen(&state.garage_path)
}

/// The same for the settings: the copy of a file that was damaged and
/// replaced by the defaults.
#[tauri::command]
pub(crate) fn settings_damaged(state: State<'_, AppState>) -> Option<String> {
    let path = crate::settings::settings_path(&state.config_dir);
    garage::damaged_notice(&path).map(|p| p.display().to_string())
}

#[tauri::command]
pub(crate) fn settings_damaged_seen(state: State<'_, AppState>) -> Result<()> {
    garage::damaged_seen(&crate::settings::settings_path(&state.config_dir))
}

/// Whether an AI may read along (share.rs), and its last calls. `null` on a
/// phone, where no AI program could ask.
#[tauri::command]
pub(crate) fn ai_state(state: State<'_, AppState>) -> Value {
    #[cfg(desktop)]
    return json!(state.share.state());
    #[cfg(mobile)]
    {
        let _ = state;
        Value::Null
    }
}

/// Never blocks for long, but the door is a file or a pipe: off the window's
/// own thread.
#[tauri::command(async)]
pub(crate) fn ai_switch(state: State<'_, AppState>, on: bool) -> Result<Value> {
    #[cfg(desktop)]
    if on {
        state
            .share
            .switch_on(caruspex_mcp::local::Place::standard())?;
    } else {
        state.share.switch_off();
    }
    #[cfg(mobile)]
    let _ = on;
    Ok(ai_state(state))
}

/// Deletes everything Caruspex keeps on this device and returns the files
/// that would not go. The interface has closed the connection, stops saving
/// before it asks, and loads itself anew afterwards.
#[tauri::command]
pub(crate) fn delete_all_data(app: AppHandle, state: State<'_, AppState>) -> Result<Vec<String>> {
    #[cfg(target_os = "android")]
    let cache = app.path().app_cache_dir().ok().map(|dir| dir.join("files"));
    #[cfg(not(target_os = "android"))]
    let cache: Option<PathBuf> = None;
    #[cfg(desktop)]
    state.share.forget();
    #[cfg(desktop)]
    let ai = caruspex_mcp::local::Place::standard();
    let writes = crate::worker::writes::folder(&state.garage_path);
    let places = crate::wipe::Places {
        config_dir: &state.config_dir,
        garage: &state.garage_path,
        crash_reports: crate::crash::dir().map(PathBuf::as_path),
        problem_reports: state.problems.dir(),
        writes: &writes,
        cache: cache.as_deref(),
        #[cfg(desktop)]
        ai: ai.as_ref().and_then(|place| place.folder()),
        #[cfg(mobile)]
        ai: None,
    };
    // What the worker holds of a car must not come back into a file.
    state
        .worker
        .send(crate::worker::Job::GarageCars(Vec::new()));
    let left = state.problems.wipe(|| crate::wipe::delete_all(&places));
    let mut left: Vec<String> = left.iter().map(|p| p.display().to_string()).collect();
    // A run with a folder of its own does not touch those of the user.
    if crate::profile_dir().is_none() {
        left.extend(crate::settings::legacy::delete().err());
    }
    if let Ok(mut trip) = state.trip.lock() {
        *trip = measure::Trip::default();
    }
    if let Ok(mut statistics) = state.statistics.lock() {
        statistics.reset();
    }
    if let Ok(mut pids) = state.user_pids.lock() {
        pids.clear();
    }
    // Written at once: without the file the next start would take over the
    // settings of the Qt version again.
    save_settings(app, state, AppSettings::default())?;
    Ok(left)
}

// --- Writing to the car -----------------------------------------------------------------------

// Only names and numbers come in here, no address, identifier or value: what
// may be written is the fixed list of the driver (caruspex_link::writes).

#[tauri::command]
pub(crate) fn write_state(state: State<'_, AppState>) {
    job(&state, Job::WriteState);
}

/// The demo car with the engine switched off, or driving again.
#[tauri::command]
pub(crate) fn write_demo_engine(state: State<'_, AppState>, off: bool) {
    job(&state, Job::WriteDemoEngine(off));
}

#[tauri::command]
pub(crate) fn write_prepare(state: State<'_, AppState>, operation: String) {
    job(&state, Job::WritePrepare(operation));
}

#[tauri::command]
pub(crate) fn write_undo(state: State<'_, AppState>, record: u64) {
    job(&state, Job::WriteUndo(record));
}

/// The user said yes to the preview with this number.
#[tauri::command]
pub(crate) fn write_confirm(state: State<'_, AppState>, preview: u32) {
    job(&state, Job::WriteConfirm(preview));
}

// --- Connecting ------------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SerialPortInfo {
    device: String,
    description: String,
    likely_adapter: bool,
    chip_guess: String,
}

#[tauri::command]
pub(crate) async fn list_serial_ports() -> Result<Vec<SerialPortInfo>> {
    #[cfg(target_os = "android")]
    use crate::android::enumerate_ports;
    #[cfg(not(target_os = "android"))]
    use caruspex_link::enumerate_ports;
    tauri::async_runtime::spawn_blocking(|| {
        enumerate_ports()
            .into_iter()
            .map(|p| SerialPortInfo {
                device: p.device,
                description: p.description,
                likely_adapter: p.likely_adapter,
                chip_guess: p.chip_guess,
            })
            .collect()
    })
    .await
    .map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub(crate) struct J2534DeviceRow {
    name: String,
    vendor: String,
    library: String,
    usable: bool,
    bridged: bool,
}

// The lists of drivers and channels and the shared recording run on a
// thread of their own: a plain command runs on the window's thread, and
// these call into drivers of other makers or read a whole recording (a
// recording of 30 minutes takes 0.35 to 0.7 s to share), while the window
// would not even repaint.
#[tauri::command]
pub(crate) async fn list_j2534_devices() -> Result<Vec<J2534DeviceRow>> {
    tauri::async_runtime::spawn_blocking(|| {
        caruspex_net::j2534_devices()
            .into_iter()
            .map(|d| J2534DeviceRow {
                name: d.name,
                vendor: d.vendor,
                library: d.library,
                usable: d.usable,
                bridged: d.bridged,
            })
            .collect()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn list_socketcan_interfaces() -> Vec<String> {
    caruspex_net::socket_can_interfaces()
}

#[derive(Serialize)]
pub(crate) struct VendorCanRow {
    label: String,
    spec: String,
}

/// The channels of PEAK PCAN-Basic and Kvaser CANlib, when installed.
#[tauri::command]
pub(crate) async fn list_can_vendor_channels() -> Result<Vec<VendorCanRow>> {
    tauri::async_runtime::spawn_blocking(|| {
        caruspex_net::can_vendor_channels()
            .into_iter()
            .map(|c| VendorCanRow {
                label: c.label,
                spec: c.spec,
            })
            .collect()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn open_serial(
    state: State<'_, AppState>,
    device: String,
    baud: i32,
    protocol_order: String,
    remembered: Option<ConnectRoute>,
    truck: Option<u32>,
) {
    connect_job(
        &state,
        remembered,
        truck,
        &protocol_order.clone(),
        Job::OpenSerial {
            device,
            baud,
            protocol_order,
        },
    );
}

#[tauri::command]
pub(crate) fn open_tcp(
    state: State<'_, AppState>,
    host: String,
    port: i32,
    protocol_order: String,
    remembered: Option<ConnectRoute>,
    truck: Option<u32>,
) {
    connect_job(
        &state,
        remembered,
        truck,
        &protocol_order.clone(),
        Job::OpenTcp {
            host,
            port,
            protocol_order,
        },
    );
}

#[tauri::command]
pub(crate) fn open_demo(
    state: State<'_, AppState>,
    protocol_order: String,
    truck: Option<u32>,
    pack: Option<String>,
    seed: Option<String>,
) {
    let _ = protocol_order;
    crate::demo_choice::set(pack, seed);
    connect_job(&state, None, truck, "", Job::OpenDemo);
}

#[derive(serde::Serialize)]
pub(crate) struct DemoPackInfo {
    id: String,
    name: String,
    protocol: String,
}

#[tauri::command]
pub(crate) fn list_demo_packs(language: String) -> Result<Vec<DemoPackInfo>> {
    caruspex_demo::builtin_packs()
        .iter()
        .map(|item| {
            let (name, protocol) = item.title(&language)?;
            Ok(DemoPackInfo {
                id: item.id.to_string(),
                name,
                protocol: protocol.to_string(),
            })
        })
        .collect()
}

#[tauri::command]
pub(crate) fn demo_resolved_seed() -> Option<String> {
    crate::demo_choice::resolved()
}

#[tauri::command]
pub(crate) fn open_enet(
    state: State<'_, AppState>,
    host: String,
    protocol_order: String,
    remembered: Option<ConnectRoute>,
) {
    let _ = protocol_order;
    connect_job(&state, remembered, None, "", Job::OpenEnet { host });
}

#[tauri::command]
pub(crate) fn open_can(
    state: State<'_, AppState>,
    spec: String,
    protocol_order: String,
    remembered: Option<ConnectRoute>,
    truck: Option<u32>,
) {
    connect_job(
        &state,
        remembered,
        truck,
        &protocol_order,
        Job::OpenCan { spec },
    );
}

/// Every page over a KKL cable (worker/kkl_obd.rs).
#[tauri::command]
pub(crate) fn open_kkl_obd(
    state: State<'_, AppState>,
    device: String,
    remembered: Option<ConnectRoute>,
) {
    connect_job(&state, remembered, None, "", Job::OpenKklObd { device });
}

#[tauri::command]
pub(crate) fn scan_ble(state: State<'_, AppState>, milliseconds: i32) {
    job(&state, Job::ScanBle { milliseconds });
}

/// Whether Bluetooth may be used. Android 12 and newer ask the user at run
/// time, after the interface has explained why; elsewhere there is nothing
/// to ask.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BluetoothAccess {
    pub available: bool,
    pub needs_permission: bool,
    pub granted: bool,
    pub enabled: bool,
    /// Android up to 11: a Bluetooth LE search needs the location, which is
    /// not allowed yet. Classic adapters work without it.
    #[serde(default)]
    pub location_needed: bool,
    /// Refused for good: Android does not ask again, only its settings help.
    #[serde(default)]
    pub settings_only: bool,
}

impl Default for BluetoothAccess {
    fn default() -> Self {
        Self {
            available: true,
            needs_permission: false,
            granted: true,
            enabled: true,
            location_needed: false,
            settings_only: false,
        }
    }
}

#[tauri::command]
pub(crate) async fn bluetooth_access() -> Result<BluetoothAccess> {
    #[cfg(target_os = "android")]
    return tauri::async_runtime::spawn_blocking(crate::android::bluetooth_access)
        .await
        .map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "android"))]
    Ok(BluetoothAccess::default())
}

/// Shows the system question for Bluetooth (Android 12 and newer), or up
/// to Android 11 the one for the location the Bluetooth LE search needs.
#[tauri::command]
pub(crate) async fn request_bluetooth_access() -> Result<BluetoothAccess> {
    #[cfg(target_os = "android")]
    return tauri::async_runtime::spawn_blocking(crate::android::request_bluetooth_access)
        .await
        .map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "android"))]
    Ok(BluetoothAccess::default())
}

/// Android: the page of this app in the settings, where a permission that
/// was refused for good can still be given.
#[tauri::command]
pub(crate) async fn open_app_settings() -> Result<()> {
    #[cfg(target_os = "android")]
    return tauri::async_runtime::spawn_blocking(crate::android::open_app_settings)
        .await
        .map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "android"))]
    Err(String::from("open_app_settings"))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) fn open_ble(
    state: State<'_, AppState>,
    id: String,
    name: String,
    kinds: i32,
    confirmed: bool,
    protocol_order: String,
    remembered: Option<ConnectRoute>,
    truck: Option<u32>,
) {
    connect_job(
        &state,
        remembered,
        truck,
        &protocol_order.clone(),
        Job::OpenBle {
            id,
            name,
            kinds,
            confirmed,
            protocol_order,
        },
    );
}

#[tauri::command]
pub(crate) fn open_replay(
    state: State<'_, AppState>,
    path: String,
    real_time: bool,
    protocol_order: String,
) {
    job(&state, Job::SetTruck(None));
    job(
        &state,
        Job::OpenReplay {
            path,
            real_time,
            protocol_order,
        },
    );
}

#[tauri::command]
pub(crate) fn close_adapter(state: State<'_, AppState>) {
    state.worker.close();
}

/// The app came to the screen or went into the background: in the
/// background no new connection is looked for (worker/reconnect.rs).
#[tauri::command]
pub(crate) fn set_foreground(state: State<'_, AppState>, foreground: bool) {
    job(&state, Job::SetForeground(foreground));
}

#[tauri::command]
pub(crate) fn start_recording(state: State<'_, AppState>, path: String) {
    job(&state, Job::StartRecording(path));
}

#[tauri::command]
pub(crate) fn stop_recording(state: State<'_, AppState>) {
    job(&state, Job::StopRecording);
}

/// "Mitschnitt teilen": the recording without the last VIN digits, the port
/// or address and the time of day, with a preview of what is in it. `vin`
/// is the VIN of the connected car, empty if none; the ones in the traffic
/// are found anyway. Nothing is written or sent: the interface shows the
/// preview and saves the file only when asked.
#[tauri::command]
pub(crate) async fn share_recording(path: String, vin: String) -> Result<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        let recording = caruspex_record::load_recording(&path)?;
        let shared = caruspex_record::share_recording(&recording, &[vin.as_str()]);
        Ok(share_json(&shared))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The newest crash report the user has not decided about, if any. Runs
/// for a screenshot or a report show none, unless they bring their own
/// folder (CARUSPEX_CRASH_DIR).
#[tauri::command]
pub(crate) fn crash_report_pending(
    state: State<'_, AppState>,
) -> Option<crate::crash::CrashReport> {
    let automated = state.cli.shot.is_some() || state.cli.report.is_some();
    if automated && std::env::var_os("CARUSPEX_CRASH_DIR").is_none() {
        return None;
    }
    crate::crash::dir().and_then(|dir| crate::crash::pending(dir))
}

/// The user decided about a report: it stays on the computer but is not
/// offered again.
#[tauri::command]
pub(crate) fn crash_report_done(path: String) -> Result<()> {
    let dir = crate::crash::dir().ok_or("no report folder")?;
    crate::crash::mark_seen(dir, &path)
}

pub(crate) fn share_json(shared: &caruspex_record::SharedRecording) -> Value {
    let p = &shared.preview;
    json!({
        "file": String::from_utf8_lossy(&shared.file),
        "preview": {
            "durationSeconds": p.duration_seconds,
            "exchanges": p.exchanges,
            "adapter": p.adapter,
            "protocol": p.protocol,
            "created": p.created,
            "vins": p.vins,
            "vinPlaces": p.vin_places,
            "idsHidden": p.ids_hidden,
            "transportRemoved": p.transport_removed,
            "requests": p.requests.iter().map(|(kind, count)| json!({ "kind": kind, "count": count })).collect::<Vec<_>>(),
            "sample": p.sample,
            "bytes": p.bytes,
            "hiddenDigits": caruspex_record::VIN_HIDDEN,
        }
    })
}

// --- Reading -----------------------------------------------------------------------------------

#[tauri::command]
pub(crate) fn read_faults(state: State<'_, AppState>) {
    job(&state, Job::ReadFaults);
}

#[tauri::command]
pub(crate) fn clear_faults(state: State<'_, AppState>) {
    job(&state, Job::ClearFaults);
}

#[tauri::command]
pub(crate) fn read_details(state: State<'_, AppState>) {
    job(&state, Job::ReadDetails);
}

#[tauri::command]
pub(crate) fn start_live(
    state: State<'_, AppState>,
    pids: Vec<i32>,
    timing: Option<bool>,
    run: Option<u32>,
) {
    if let Some(run) = run {
        job(&state, Job::LiveRun(run));
    }
    job(
        &state,
        if timing == Some(true) {
            Job::StartTiming(pids)
        } else {
            Job::StartLive(pids)
        },
    );
}

#[tauri::command]
pub(crate) fn stop_live(state: State<'_, AppState>, run: Option<u32>) {
    if let Some(run) = run {
        job(&state, Job::LiveRun(run));
    }
    job(&state, Job::StopLive);
}

#[tauri::command]
pub(crate) fn send_raw(state: State<'_, AppState>, command: String) {
    job(&state, Job::SendRaw(command));
}

#[tauri::command]
pub(crate) fn read_monitors(state: State<'_, AppState>) {
    job(&state, Job::ReadMonitors);
}

#[tauri::command]
pub(crate) fn read_lifetime(state: State<'_, AppState>) {
    job(&state, Job::ReadLifetime);
}

#[tauri::command]
pub(crate) fn check_repairs(state: State<'_, AppState>, codes: Vec<String>) {
    job(&state, Job::CheckRepairs(codes));
}

#[tauri::command]
pub(crate) fn run_health_check(state: State<'_, AppState>, seconds: i32) {
    job(&state, Job::HealthCheck(seconds));
}

/// Which of the models its VIN fits the connected car is, as the owner said.
#[tauri::command]
pub(crate) fn picked_model(state: State<'_, AppState>, vin: String, model: String) {
    job(&state, Job::PickedModel { vin, model });
}

/// Hands the saved Garage fingerprints and dedicated adapter bindings to the
/// worker so connect-time vehicle identification can run FLOW end-to-end.
#[tauri::command]
pub(crate) fn garage_snapshot(
    state: State<'_, AppState>,
    cars: Vec<crate::worker::identify::GarageSnapshotCar>,
) {
    job(&state, Job::GarageSnapshot { cars });
}

/// The used car check; `papers_vin` is the VIN from the papers, may be empty.
#[tauri::command]
pub(crate) fn run_used_car_check(state: State<'_, AppState>, papers_vin: String) {
    job(&state, Job::UsedCarCheck(papers_vin));
}

#[tauri::command]
pub(crate) fn probe_adapter(state: State<'_, AppState>) {
    job(&state, Job::ProbeAdapter);
}

#[tauri::command]
pub(crate) fn bruteforce_clear(state: State<'_, AppState>, attempts: i32) {
    job(&state, Job::BruteForceClear(attempts));
}

#[tauri::command]
pub(crate) fn cancel_scan(state: State<'_, AppState>) {
    state.worker.cancel_scan();
}

#[tauri::command]
pub(crate) fn start_voltage_poll(state: State<'_, AppState>, interval_ms: i32) {
    job(&state, Job::StartVoltagePoll(interval_ms));
}

#[tauri::command]
pub(crate) fn stop_voltage_poll(state: State<'_, AppState>) {
    job(&state, Job::StopVoltagePoll);
}

// --- Manufacturer and user values ------------------------------------------------------------

#[tauri::command]
pub(crate) fn read_custom(state: State<'_, AppState>, keys: Vec<i32>) {
    job(&state, Job::ReadCustom(keys));
}

/// Every value known for the car, one control unit after the other.
#[tauri::command]
pub(crate) fn read_car_values(state: State<'_, AppState>, keys: Vec<i32>) {
    job(&state, Job::ReadCarValues(keys));
}

#[tauri::command]
pub(crate) fn start_custom_poll(state: State<'_, AppState>, keys: Vec<i32>) {
    job(&state, Job::StartCustomPoll(keys));
}

#[tauri::command]
pub(crate) fn import_custom_csv(state: State<'_, AppState>, path: String) {
    job(&state, Job::ImportCustomCsv(path));
}

/// Which own and manufacturer values of the car are switched off, and which
/// stand in for a standard PID.
#[tauri::command]
pub(crate) fn set_own_values(state: State<'_, AppState>, values: crate::worker::OwnValues) {
    job(&state, Job::SetOwnValues(values));
}

/// Checks override chains before they are saved. Answers with the full cycle
/// path when the chains would create a cycle, otherwise with nothing.
#[tauri::command]
pub(crate) fn check_override_chains(
    state: State<'_, AppState>,
    chains: std::collections::BTreeMap<String, Vec<crate::worker::own_values::WorkerChainStage>>,
) -> Option<String> {
    use caruspex_record::{ChainTarget, check_cycles};
    let built = chains
        .iter()
        .filter_map(|(key, stages)| {
            let stages = crate::worker::chains::stages_of(stages);
            Some((ChainTarget::from_key(key)?, stages))
        })
        .collect();
    let mut pool = state
        .user_pids
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    for derived in caruspex_record::BuiltInDerived::ALL {
        pool.push(derived.pid());
    }
    check_cycles(&built, &pool, &[])
        .err()
        .map(|e| e.to_string())
}

/// Searches pack fuel level values for the connected Garage car.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) fn detect_fuel_source(
    state: State<'_, AppState>,
    car_id: String,
    brand: String,
    model: String,
    year: i32,
    year_from: i32,
    year_to: i32,
    family: bool,
) {
    job(
        &state,
        Job::DetectFuelSource {
            car_id,
            brand,
            model,
            year,
            year_from,
            year_to,
            family,
        },
    );
}

/// The imported values. With the car (catalog id of its generation) the ones
/// that ask a unit of its alarm are marked.
#[tauri::command]
pub(crate) fn user_custom_pids(
    state: State<'_, AppState>,
    generation_id: Option<usize>,
) -> Vec<crate::rows::CustomRow> {
    let family = generation_id.and_then(crate::knowledge::family_of_generation);
    state
        .user_pids
        .lock()
        .map(|list| crate::custom_pids::to_rows(&list, &list, family.as_deref()))
        .unwrap_or_default()
}

#[tauri::command]
pub(crate) fn remove_custom_pid(state: State<'_, AppState>, key: i32) -> Result<bool> {
    let mut list = state
        .user_pids
        .lock()
        .map_err(|_| "user custom PIDs lock poisoned".to_string())?;
    let removed = crate::custom_pids::remove(&mut list, key);
    let saved = if removed {
        crate::custom_pids::save(&crate::custom_pids::path(&state.config_dir), &list)
    } else {
        Ok(())
    };
    drop(list);
    if removed {
        state.worker.send(crate::worker::Job::CustomPidsRemoved);
    }
    saved?;
    Ok(removed)
}

#[tauri::command]
pub(crate) fn clear_custom_pids(state: State<'_, AppState>) -> Result<()> {
    let mut list = state
        .user_pids
        .lock()
        .map_err(|_| "user custom PIDs lock poisoned".to_string())?;
    list.clear();
    let saved = crate::custom_pids::save(&crate::custom_pids::path(&state.config_dir), &list);
    drop(list);
    state.worker.send(crate::worker::Job::CustomPidsRemoved);
    saved
}

// --- Measuring -------------------------------------------------------------------------------

#[tauri::command]
pub(crate) fn trip_reset(state: State<'_, AppState>, config: TripConfigArg) {
    if let Ok(mut trip) = state.trip.lock() {
        trip.reset(&config);
    }
    state.worker.send(crate::worker::Job::ResetFuelTotals {
        scope: crate::worker::FuelResetScope::Trip,
        car: None,
    });
    // Also without a price: the worker would go on with the one before.
    state
        .worker
        .send(price_job(config.fuel_price_per_litre, false));
}

/// Tells the worker the price of fuel. Zero means that there is none.
fn price_job(per_litre: f64, from_now: bool) -> crate::worker::Job {
    crate::worker::Job::SetFuelPrice {
        per_litre: (per_litre.is_finite() && per_litre > 0.0).then_some(per_litre),
        from_now,
    }
}

#[tauri::command]
pub(crate) fn trip_price(state: State<'_, AppState>, per_litre: f64, from_now: bool) {
    if let Ok(mut trip) = state.trip.lock() {
        trip.set_price(per_litre, from_now);
    }
    state.worker.send(price_job(per_litre, from_now));
}

#[tauri::command]
pub(crate) fn fuel_economy_reset(state: State<'_, AppState>, scope: String, car: Option<String>) {
    if let Some(parsed) = crate::worker::FuelResetScope::from_name(&scope) {
        state
            .worker
            .send(crate::worker::Job::ResetFuelTotals { scope: parsed, car });
    }
}

#[tauri::command]
pub(crate) fn trip_start(state: State<'_, AppState>) {
    let new = state.trip.lock().is_ok_and(|mut trip| trip.start());
    // The trip values begin where the trip computer does, also when it was
    // set to zero before the car was connected.
    if new {
        state.worker.send(crate::worker::Job::ResetFuelTotals {
            scope: crate::worker::FuelResetScope::Trip,
            car: None,
        });
    }
    state.worker.send(crate::worker::Job::SetTripRunning(true));
}

#[tauri::command]
pub(crate) fn trip_stop(state: State<'_, AppState>) -> Value {
    let summary = state
        .trip
        .lock()
        .map(|mut t| t.stop())
        .unwrap_or(Value::Null);
    state.worker.send(crate::worker::Job::SetTripRunning(false));
    summary
}

#[tauri::command]
pub(crate) fn trip_summary(state: State<'_, AppState>) -> Value {
    state
        .trip
        .lock()
        .map(|t| t.summary())
        .unwrap_or(Value::Null)
}

#[tauri::command]
pub(crate) fn stats_engine(state: State<'_, AppState>, engine: measure::EngineArg) {
    if let Ok(mut statistics) = state.statistics.lock() {
        statistics.set_engine(engine);
    }
}

#[tauri::command]
pub(crate) fn stats_reset(state: State<'_, AppState>) {
    if let Ok(mut statistics) = state.statistics.lock() {
        statistics.reset();
    }
    state.worker.send(crate::worker::Job::SaveStatisticsReset);
}

#[tauri::command]
pub(crate) fn stats_summary(state: State<'_, AppState>) -> Value {
    state
        .statistics
        .lock()
        .map(|s| s.summary())
        .unwrap_or(Value::Null)
}

#[tauri::command]
pub(crate) fn analyze_performance(samples: Vec<SpeedSampleArg>) -> Value {
    measure::analyze_performance(&samples)
}

#[tauri::command]
pub(crate) fn evaluate_battery(input: BatteryInputArg) -> Value {
    measure::evaluate_battery(&input)
}

#[tauri::command]
pub(crate) fn battery_test_steps() -> Value {
    measure::battery_test_steps()
}

// --- Tuning simulator (computes only, never reaches the car) ----------------------------

#[tauri::command]
pub(crate) fn tune_simulate(input: TuneInputArg) -> Value {
    tune::simulate_json(&input)
}

// Async: a long recording takes a moment to read, and a plain command would
// hold the window while it does.
#[tauri::command]
pub(crate) async fn tune_compare_log(path: String, input: TuneInputArg) -> Result<Value> {
    tune::compare_json(&path, &input)
}

#[tauri::command]
pub(crate) fn tune_compare_example(input: TuneInputArg) -> Value {
    tune::compare_example_json(&input)
}

// --- Two saved drives (files only, never reaches the car) ----------------------------

#[tauri::command]
pub(crate) async fn compare_drives(a: String, b: String, axis: String) -> Result<Value> {
    tauri::async_runtime::spawn_blocking(move || compare::compare_json(&a, &b, &axis))
        .await
        .map_err(|e| e.to_string())?
}

/// One saved drive over time, all of it or the part between two times.
#[tauri::command]
pub(crate) async fn view_drive(file: String, from: Option<f64>, to: Option<f64>) -> Result<Value> {
    tauri::async_runtime::spawn_blocking(move || compare::view_json(&file, from, to))
        .await
        .map_err(|e| e.to_string())?
}

// --- UDS ---------------------------------------------------------------------------------------

#[tauri::command]
pub(crate) fn ecu_families() -> Value {
    knowledge::ecu_families()
}

#[tauri::command]
pub(crate) fn scan_uds(
    state: State<'_, AppState>,
    family: String,
    known: Option<Vec<KnownUnit>>,
    full: Option<bool>,
) {
    let scan = UdsScan {
        family,
        known: known.unwrap_or_default(),
        full: full.unwrap_or(false),
    };
    job(&state, Job::ScanUds(scan));
}

/// Asks one unit the last scan left out because of the alarm.
#[tauri::command]
pub(crate) fn ask_left_out_unit(state: State<'_, AppState>, request: u32) {
    job(&state, Job::AskLeftOutUnit(request));
}

/// What to say once before a car of this brand is read, empty for most.
#[tauri::command]
pub(crate) fn alarm_notice(brand: String) -> String {
    knowledge::alarm_notice(&brand)
}

#[tauri::command]
pub(crate) fn clear_uds_ecu(
    state: State<'_, AppState>,
    request: u32,
    response: u32,
    extended29: bool,
    bus: Option<String>,
    name: String,
) {
    job(
        &state,
        Job::ClearUdsEcu {
            request,
            response,
            extended29,
            bus: bus.unwrap_or_default(),
            name,
        },
    );
}

// --- K-line ----------------------------------------------------------------------------------

#[tauri::command]
pub(crate) fn open_kkl(state: State<'_, AppState>, device: String, ecu_address: i32) {
    job(
        &state,
        Job::OpenKkl {
            device,
            ecu_address,
        },
    );
}

#[tauri::command]
pub(crate) fn close_kkl(state: State<'_, AppState>) {
    job(&state, Job::CloseKkl);
}

#[tauri::command]
pub(crate) fn start_basic_setting(state: State<'_, AppState>, group: i32) {
    job(&state, Job::StartBasicSetting(group));
}

#[tauri::command]
pub(crate) fn watch_measuring_group(state: State<'_, AppState>, group: i32) {
    job(&state, Job::WatchGroup(group));
}

#[tauri::command]
pub(crate) fn stop_basic_setting(state: State<'_, AppState>) {
    job(&state, Job::StopBasicSetting);
}

#[tauri::command]
pub(crate) fn scan_all_ecus(state: State<'_, AppState>, device: String, clear_attempts: i32) {
    job(
        &state,
        Job::ScanAllEcus {
            device,
            clear_attempts,
        },
    );
}

/// The KKL cable test with the cable on USB only (page "Erster Test am Auto").
#[tauri::command]
pub(crate) fn kkl_cable_check(state: State<'_, AppState>, device: String) {
    job(&state, Job::KklCableCheck(device));
}

/// The read-only first test of a KKL cable on the car.
#[tauri::command]
pub(crate) fn kkl_first_test(state: State<'_, AppState>, device: String) {
    job(&state, Job::KklFirstTest(device));
}

/// Writes the report of a KKL test into the config folder (test-reports),
/// the VIN masked unless `include_vin`.
#[tauri::command]
pub(crate) fn kkl_test_save_report(
    state: State<'_, AppState>,
    report: Value,
    context: Vec<String>,
    include_vin: bool,
) -> Result<crate::kkl_report::SavedReport> {
    crate::kkl_report::save(&state.config_dir, report, &context, include_vin)
}

/// Shows a saved KKL test report in the file manager.
#[tauri::command]
pub(crate) fn kkl_test_reveal(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<()> {
    let path = PathBuf::from(path);
    if !crate::kkl_report::inside_report_folder(&state.config_dir, &path) {
        return Err(path.display().to_string());
    }
    open_with::file_in_folder(&app, &path)
}

/// BMW E series on the K-line. `clear` only after the page asked.
#[tauri::command]
pub(crate) fn scan_bmw(state: State<'_, AppState>, device: String, clear: bool, all: bool) {
    job(&state, Job::ScanBmw { device, clear, all });
}

#[tauri::command]
pub(crate) fn clear_bmw_unit(
    state: State<'_, AppState>,
    device: String,
    address: i32,
    protocol: String,
) {
    job(
        &state,
        Job::ClearBmwUnit {
            device,
            address,
            protocol,
        },
    );
}

#[tauri::command]
pub(crate) fn read_adaptation_channel(state: State<'_, AppState>, channel: i32) {
    job(&state, Job::ReadAdaptation(channel));
}

#[tauri::command]
pub(crate) fn run_actuator_test(state: State<'_, AppState>) {
    job(&state, Job::ActuatorTest);
}

#[tauri::command]
pub(crate) fn kkl_ecus() -> Value {
    knowledge::kkl_ecus()
}

/// What the control units that were found can do through this adapter.
#[tauri::command]
pub(crate) fn unit_functions(
    port: String,
    units: Vec<functions::UnitArg>,
) -> Vec<Vec<functions::FunctionRow>> {
    functions::unit_functions(&port, &units)
}

/// The same for a make and a model year (0 when unknown), before a search.
#[tauri::command]
pub(crate) fn expected_functions(
    brand: String,
    year: i32,
    port: String,
) -> Vec<functions::ExpectedUnit> {
    functions::expected_functions(&knowledge::brand_family(&brand), year, &port)
}

// --- Knowledge --------------------------------------------------------------------------------

#[tauri::command]
pub(crate) fn lookup_dtc(
    code: String,
    brand: String,
    unit: Option<knowledge::UnitArg>,
    diesel: Option<bool>,
) -> Value {
    knowledge::lookup_dtc(&code, &brand, unit, diesel == Some(true))
}

/// What to choose from when a repair is done, and what it was on other cars.
#[tauri::command]
pub(crate) fn repair_parts(code: String, brand: String) -> Value {
    knowledge::repair_parts(&code, &brand)
}

#[tauri::command]
pub(crate) fn locate_dtc(code: String, brand: String, unit: Option<knowledge::UnitArg>) -> Value {
    knowledge::locate_dtc(&code, &brand, unit)
}

/// "Was soll ich jetzt tun?" from what the interface knows about the car.
#[tauri::command]
pub(crate) fn what_to_do(input: AdviceInputArg) -> Value {
    advice::what_to_do(&input)
}

#[tauri::command]
pub(crate) async fn dtc_lexicon() -> Result<Vec<knowledge::LexiconRow>> {
    Ok(knowledge::dtc_lexicon())
}

#[tauri::command]
pub(crate) fn brand_families() -> Value {
    knowledge::brand_families()
}

#[tauri::command]
pub(crate) fn brand_family(brand: String) -> String {
    knowledge::brand_family(&brand)
}

#[tauri::command]
pub(crate) fn pid_table() -> Value {
    knowledge::pid_table()
}

#[tauri::command]
pub(crate) fn default_live_pids() -> Vec<i32> {
    knowledge::default_live_pids()
}

#[tauri::command]
pub(crate) fn pid_packs() -> Value {
    knowledge::pid_packs()
}

/// The OBDb packs for the detected car (catalog generation, model year).
#[tauri::command]
pub(crate) fn obdb_packs(generation_id: Option<usize>, year: i32) -> Value {
    knowledge::obdb_packs(generation_id, year)
}

/// The ids of the built-in packs made for the detected car, best first.
#[tauri::command]
pub(crate) fn packs_for_car(generation_id: Option<usize>) -> Vec<&'static str> {
    knowledge::packs_for_car(generation_id)
}

#[tauri::command]
pub(crate) fn catalog_brands() -> Vec<String> {
    knowledge::catalog_brands()
}

#[tauri::command]
pub(crate) fn catalog_models(brand: String) -> Vec<String> {
    knowledge::catalog_models(&brand)
}

#[tauri::command]
pub(crate) fn catalog_generations(brand: String, model: String) -> Value {
    knowledge::catalog_generations(&brand, &model)
}

#[tauri::command]
pub(crate) fn catalog_search(query: String, limit: usize) -> Value {
    knowledge::catalog_search(&query, limit)
}

#[tauri::command]
pub(crate) fn catalog_size() -> usize {
    knowledge::catalog_size()
}

#[tauri::command]
pub(crate) fn catalog_diagnosis(generation_id: usize, year: i32) -> Result<Value> {
    knowledge::catalog_diagnosis(generation_id, year)
}

#[tauri::command]
pub(crate) fn vehicle_recalls(generation_id: usize, year: i32) -> Result<Value> {
    knowledge::vehicle_recalls(generation_id, year)
}

#[tauri::command]
pub(crate) fn vehicle_defects(generation_id: usize) -> Result<Value> {
    knowledge::vehicle_defects(generation_id)
}

#[tauri::command]
pub(crate) fn vehicle_anatomy(
    generation_id: i64,
    year: i32,
    body: i32,
    brand: String,
    model: String,
    powertrain: u32,
) -> Value {
    knowledge::vehicle_anatomy(generation_id, year, body, &brand, &model, powertrain)
}

#[tauri::command]
pub(crate) fn decode_vin(vin: String) -> Value {
    knowledge::decode_vin(&vin)
}

#[tauri::command]
pub(crate) fn match_vin(vin: String) -> Value {
    knowledge::match_vin(&vin)
}

// --- Command line -------------------------------------------------------------------------------

/// Prints the outcome of an unattended run and ends the program.
// The stages of --report, for the message when it gives up.
const REPORT_WAITING: u8 = 0;
const REPORT_CONNECTED: u8 = 1;
const REPORT_ASKED: u8 = 2;
const REPORT_WRITING: u8 = 3;
const REPORT_WRITTEN: u8 = 4;

fn report_stage_name(stage: u8) -> &'static str {
    match stage {
        REPORT_WAITING => "no connection event",
        REPORT_CONNECTED => "connected, waiting for the readout",
        REPORT_ASKED => "interface asked for the report, no answer",
        REPORT_WRITING => "writing the PDF",
        _ => "written",
    }
}

/// The interface could not build the report for --report: end the run with
/// the reason instead of waiting for the two minute limit.
#[tauri::command]
pub(crate) fn cli_report_failed(app: AppHandle, state: State<'_, AppState>, message: String) {
    if let Some(path) = state.cli.report.clone() {
        let text = args(
            &mw(
                "Prüfbericht ließ sich nicht schreiben: %1",
                "The diagnostic report could not be written: %1",
            ),
            &[&format!("{path} ({message})")],
        );
        finish(&app, 1, &text);
    }
}

fn finish(app: &AppHandle, code: i32, message: &str) {
    if code == 0 {
        println!("{message}");
    } else {
        eprintln!("{message}");
    }
    app.exit(code);
}

fn later(delay_ms: u64, f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(delay_ms));
        f();
    });
}

/// What main.cpp did once the window was up: connect, show a page, take a
/// picture, write the report. Runs when the interface first asks for
/// app_info, because by then it listens to the events.
/// The protocol order for a setting: "can" tries CAN first, anything else
/// the K-line first, like the Connect page does. The setting itself is a
/// word, not an order; handed over as it is, the adapter was asked for the
/// protocols "k", "l", "i", "n" and "e".
pub(crate) fn order_from_setting(setting: &str) -> String {
    if setting.eq_ignore_ascii_case("can") {
        caruspex_link::elm327::PROTOCOL_ORDER_CAN_FIRST.to_string()
    } else {
        caruspex_link::elm327::PROTOCOL_ORDER_KLINE_FIRST.to_string()
    }
}

fn start_cli_tasks(app: &AppHandle, state: &State<'_, AppState>) {
    let cli = state.cli.clone();
    let values = state.settings.lock().map(|s| s.clone()).unwrap_or_default();
    let worker = state.worker.clone();

    // --demo goes through the page (?demo), like in the browser preview.
    let connect = if let Some(device) = &cli.port {
        let device = if device.eq_ignore_ascii_case("auto") {
            String::new()
        } else {
            device.clone()
        };
        Some(Job::OpenSerial {
            device,
            baud: values.baud_override,
            protocol_order: order_from_setting(&values.protocol_order),
        })
    } else if let Some(address) = &cli.tcp {
        let (host, port) = address
            .rsplit_once(':')
            .unwrap_or((address.as_str(), "35000"));
        Some(Job::OpenTcp {
            host: host.to_string(),
            port: port.parse().unwrap_or(35000),
            protocol_order: order_from_setting(&values.protocol_order),
        })
    } else if let Some(host) = &cli.enet {
        let host = if host.eq_ignore_ascii_case("auto") {
            String::new()
        } else {
            host.clone()
        };
        Some(Job::OpenEnet { host })
    } else if let Some(spec) = &cli.can {
        let _ = app.emit(
            "log_line",
            json!({ "line": args(&mw("Verbinde über das CAN-Interface %1 ...", "Connecting over the CAN interface %1 ..."), &[spec]) }),
        );
        Some(Job::OpenCan { spec: spec.clone() })
    } else if let Some(id) = &cli.bluetooth {
        let id = if id.eq_ignore_ascii_case("auto") {
            String::new()
        } else {
            id.clone()
        };
        // A device given by address: offer both ways, Bluetooth LE first,
        // then classic RFCOMM (ConnectPage::selectBluetooth). The search
        // (auto) finds both kinds itself.
        Some(Job::OpenBle {
            id,
            name: String::new(),
            kinds: 3,
            confirmed: true,
            protocol_order: order_from_setting(&values.protocol_order),
        })
    } else if state.demo_clock.is_some() && cli.replay.is_some() {
        Some(Job::OpenDemo)
    } else {
        cli.replay.as_ref().map(|path| Job::OpenReplay {
            path: path.clone(),
            real_time: false,
            protocol_order: order_from_setting(&values.protocol_order),
        })
    };
    if let Some(connect) = connect {
        let w = worker.clone();
        later(300, move || w.send(connect));
    }

    if let Some(page) = cli.page.clone()
        && cli.connects()
    {
        // Give a connection a moment, it jumps to the start page when done.
        let app = app.clone();
        later(2600, move || {
            let _ = app.emit("cli_page", json!({ "page": page }));
        });
    }

    if let Some(file) = cli.shot.clone() {
        let app = app.clone();
        later(cli.shot_delay_ms, move || {
            let result =
                tauri::async_runtime::block_on(pdf::screenshot(&app, PathBuf::from(&file)));
            match result {
                Ok(()) => finish(&app, 0, &file),
                Err(error) => finish(&app, 1, &error),
            }
        });
    }

    if cli.report.is_some() {
        let app = app.clone();
        later(120_000, move || {
            let stage = app
                .try_state::<AppState>()
                .map_or(REPORT_WAITING, |s| s.report_stage.load(Ordering::Relaxed));
            let text = mw(
                "Keine Verbindung nach zwei Minuten, abgebrochen.",
                "No connection after two minutes, cancelled.",
            );
            finish(&app, 3, &format!("{text} [{}]", report_stage_name(stage)));
        });
    }
}

/// The worker's events that the command line waits for (reportAndQuit).
pub(crate) fn on_worker_event(app: &AppHandle, event: &str, payload: &Value) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(path) = state.cli.report.clone() else {
        return;
    };
    match event {
        "connected" => {
            // The readout (status, faults, vehicle data) follows the
            // connection; give it time before the report is written.
            state
                .report_stage
                .store(REPORT_CONNECTED, Ordering::Relaxed);
            let app = app.clone();
            later(state.cli.report_wait_ms, move || {
                if let Some(state) = app.try_state::<AppState>() {
                    state.report_stage.store(REPORT_ASKED, Ordering::Relaxed);
                }
                let _ = app.emit("cli_report", json!({ "path": path }));
            });
        }
        "failed" => finish(app, 2, payload["error"].as_str().unwrap_or("")),
        // A report of a car that is gone would be an empty one.
        "closed" => {
            if let Some(reason) = payload["lost"].as_str() {
                finish(app, 2, reason);
            }
        }
        _ => {}
    }
}

// --- Window geometry ------------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
struct Geometry {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    maximized: bool,
}

impl Geometry {
    /// Whether the middle of the title bar is on one of the screens (x, y,
    /// width, height). Not the corner: Windows puts the one of a maximized
    /// window a few pixels outside the screen.
    #[cfg_attr(not(desktop), allow(dead_code))]
    fn on_a_screen(&self, screens: &[(i32, i32, u32, u32)]) -> bool {
        let x = i64::from(self.x) + i64::from(self.width / 2);
        let y = i64::from(self.y) + 16;
        screens.iter().any(|&(left, top, width, height)| {
            let (left, top) = (i64::from(left), i64::from(top));
            (left..left + i64::from(width)).contains(&x)
                && (top..top + i64::from(height)).contains(&y)
        })
    }

    /// What to store on closing: a maximized window keeps the place and size
    /// it had before, so it still has them when it is made smaller again.
    fn stored_after(self, before: Option<Geometry>) -> Geometry {
        match before {
            Some(before) if self.maximized => Geometry {
                maximized: true,
                ..before
            },
            _ => self,
        }
    }
}

fn geometry_path(config_dir: &Path) -> PathBuf {
    config_dir.join("window.json")
}

fn stored_geometry(config_dir: &Path) -> Option<Geometry> {
    let text = std::fs::read_to_string(geometry_path(config_dir)).ok()?;
    serde_json::from_str(&text).ok()
}

/// The desktop window only; on a phone the app fills the screen.
#[cfg(desktop)]
pub(crate) fn restore_geometry(
    window: &WebviewWindow,
    config_dir: &Path,
    values: &AppSettings,
    cli: &crate::cli::Cli,
) {
    if cli.size.is_some() || cli.window_pos.is_some() {
        // Placed by the command line already (tauri.conf.json overridden).
        return;
    }
    if !values.remember_geometry {
        return;
    }
    let Some(g) = stored_geometry(config_dir) else {
        return;
    };
    // Only where a screen still is: a monitor may have gone since.
    let screens: Vec<_> = window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            let (p, s) = (m.position(), m.size());
            (p.x, p.y, s.width, s.height)
        })
        .collect();
    if !g.on_a_screen(&screens) {
        return;
    }
    let _ = window.set_position(PhysicalPosition::new(g.x, g.y));
    let _ = window.set_size(PhysicalSize::new(g.width, g.height));
    if g.maximized {
        let _ = window.maximize();
    }
}

/// Keep the frameless window inside the space macOS leaves for apps.
#[cfg(target_os = "macos")]
pub(crate) fn fit_to_work_area(window: &WebviewWindow, cli: &crate::cli::Cli) {
    if cli.size.is_some() || cli.window_pos.is_some() || window.is_maximized().unwrap_or(false) {
        return;
    }
    let (Ok(Some(monitor)), Ok(position), Ok(size)) = (
        window.current_monitor(),
        window.outer_position(),
        window.outer_size(),
    ) else {
        return;
    };
    let area = monitor.work_area();
    let width = size.width.min(area.size.width);
    let height = size.height.min(area.size.height);
    let x = position.x.clamp(
        area.position.x,
        area.position.x + (area.size.width - width) as i32,
    );
    let y = position.y.clamp(
        area.position.y,
        area.position.y + (area.size.height - height) as i32,
    );
    let resized = size.width != width || size.height != height;
    if resized {
        let _ = window.set_size(PhysicalSize::new(width, height));
    }
    if resized || position.x != x || position.y != y {
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
}

pub(crate) fn save_geometry(window: &Window) {
    let app = window.app_handle();
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let remember = state
        .settings
        .lock()
        .map(|s| s.remember_geometry)
        .unwrap_or(false);
    if !remember || state.cli.size.is_some() || state.cli.window_pos.is_some() {
        return;
    }
    if window.is_minimized().unwrap_or(false) || window.is_fullscreen().unwrap_or(false) {
        // Windows parks a minimized one far outside every screen, and the
        // driving mode fills the screen only for a while: the last place stays.
        return;
    }
    let maximized = window.is_maximized().unwrap_or(false);
    let (Ok(position), Ok(size)) = (window.outer_position(), window.inner_size()) else {
        return;
    };
    let g = Geometry {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        maximized,
    }
    .stored_after(stored_geometry(&state.config_dir));
    if let Ok(text) = serde_json::to_string(&g) {
        let _ = std::fs::create_dir_all(&state.config_dir);
        let _ = std::fs::write(geometry_path(&state.config_dir), text);
    }
}

#[cfg(test)]
mod price_tests {
    use super::price_job;
    use crate::worker::Job;

    #[test]
    fn a_price_of_zero_takes_the_one_before_away() {
        for none in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                price_job(none, false),
                Job::SetFuelPrice {
                    per_litre: None,
                    from_now: false
                }
            ));
        }
        assert!(matches!(
            price_job(1.5, true),
            Job::SetFuelPrice { per_litre: Some(p), from_now: true } if p == 1.5
        ));
    }
}

#[cfg(test)]
mod geometry_tests {
    use super::{Geometry, settings_page};

    fn at(x: i32, y: i32, width: u32, height: u32, maximized: bool) -> Geometry {
        Geometry {
            x,
            y,
            width,
            height,
            maximized,
        }
    }

    #[test]
    fn only_the_two_settings_pages_open() {
        for page in ["", "update", "ms-settings:about", "https://example.com"] {
            assert_eq!(settings_page(page), None);
        }
        let there = cfg!(any(target_os = "windows", target_os = "macos"));
        assert_eq!(settings_page("bluetooth").is_some(), there);
        assert_eq!(settings_page("wifi").is_some(), there);
    }

    #[test]
    fn a_maximized_window_is_on_its_screen() {
        // Windows reports the corner of a maximized window at -8, -8.
        let screens = [(0, 0, 1920, 1080), (-1920, 0, 1920, 1080)];
        assert!(at(-8, -8, 1920, 1040, true).on_a_screen(&screens));
        assert!(at(-1928, -8, 1920, 1040, true).on_a_screen(&screens));
        assert!(at(560, 236, 1440, 920, false).on_a_screen(&screens));
        // A screen that is gone, and where a minimized window is parked.
        assert!(!at(2500, 100, 1440, 920, false).on_a_screen(&screens));
        assert!(!at(-32000, -32000, 160, 28, false).on_a_screen(&screens));
        assert!(!at(i32::MAX, i32::MAX, u32::MAX, 1, false).on_a_screen(&screens));
    }

    #[test]
    fn a_maximized_window_keeps_the_place_it_had_before() {
        let before = at(560, 236, 1440, 920, false);
        let stored = at(-8, -8, 2560, 1400, true).stored_after(Some(before));
        assert_eq!((stored.x, stored.y), (560, 236));
        assert_eq!((stored.width, stored.height), (1440, 920));
        assert!(stored.maximized);
        // Without an earlier place, and for a normal window: as it is.
        assert_eq!(at(-8, -8, 2560, 1400, true).stored_after(None).x, -8);
        let before = at(560, 236, 1440, 920, true);
        assert_eq!(at(10, 20, 800, 600, false).stored_after(Some(before)).x, 10);
    }
}

#[cfg(test)]
mod order_tests {
    use super::order_from_setting;

    #[test]
    fn the_setting_becomes_a_protocol_order() {
        assert_eq!(order_from_setting("can"), "678915432");
        assert_eq!(order_from_setting("kline"), "54312678");
        assert_eq!(order_from_setting(""), "54312678");
        assert!(
            order_from_setting("kline")
                .chars()
                .all(|c| c.is_ascii_digit())
        );
    }
}

#[cfg(test)]
mod free_name_tests {
    use super::{free_name, new_file_in, write_text};

    #[test]
    fn a_drive_export_cannot_replace_the_input() {
        let path = std::env::temp_dir().join(format!("caruspex-clip-{}.csv", std::process::id()));
        write_text(&path, "original", false).unwrap();
        let error = caruspex_i18n::with_language(caruspex_i18n::Language::English, || {
            write_text(&path, "clip", true).unwrap_err()
        });
        assert_eq!(
            error,
            "This file already exists. Please choose another name."
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "original");
        std::fs::remove_file(&path).unwrap();
        write_text(&path, "clip", true).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "clip");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        let dir = std::env::temp_dir().join(format!("caruspex-free-name-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(free_name(&dir, "report.html"), dir.join("report.html"));
        std::fs::write(dir.join("report.html"), "").unwrap();
        assert_eq!(free_name(&dir, "report.html"), dir.join("report 2.html"));
        std::fs::write(dir.join("report 2.html"), "").unwrap();
        assert_eq!(free_name(&dir, "report.html"), dir.join("report 3.html"));
        // Stays in the folder, whatever the name holds.
        assert_eq!(free_name(&dir, "../a:b"), dir.join(".._a_b"));
        // The log file of the settings comes with its whole path.
        let log = dir.join("caruspex.log");
        assert_eq!(new_file_in(&dir, &log.to_string_lossy()), log);
        std::fs::write(&log, "").unwrap();
        assert_eq!(
            new_file_in(&dir, &log.to_string_lossy()),
            dir.join("caruspex 2.log")
        );
        assert_eq!(
            new_file_in(&dir, "caruspex.log"),
            dir.join("caruspex 2.log")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod write_report_auth_tests {
    use super::report_path_authorized;

    #[test]
    fn write_report_requires_matching_cli_report_path() {
        assert!(!report_path_authorized(None, "/var/out/report.pdf"));
        assert!(!report_path_authorized(
            Some("/var/out/report.pdf"),
            "/var/out/other.pdf"
        ));
        assert!(report_path_authorized(
            Some("/var/out/report.pdf"),
            "/var/out/report.pdf"
        ));
    }
}

#[cfg(test)]
mod model_path_tests {
    use super::*;

    #[test]
    fn a_model_is_not_read_through_a_device_path() {
        for path in [
            r"\\?\UNC\host\share\car.glb",
            r"\\.\UNC\host\share\car.glb",
            r"\??\UNC\host\share\car.glb",
            r"//?/C:/car.glb",
        ] {
            assert_eq!(is_device_path(Path::new(path)), cfg!(windows), "{path}");
        }
        for path in [
            r"C:\models\car.glb",
            "/home/me/car.glb",
            r"\\nas\models\car.glb",
        ] {
            assert!(!is_device_path(Path::new(path)), "{path}");
        }
    }
}

#[cfg(test)]
mod file_name_tests {
    use super::{free_name, sanitize_file_name};
    use std::path::{Component, Path, PathBuf};

    /// The path is `dir` plus exactly one normal component.
    fn is_one_name_in(dir: &Path, path: &Path) -> bool {
        let Ok(rest) = path.strip_prefix(dir) else {
            return false;
        };
        let mut parts = rest.components();
        matches!(parts.next(), Some(Component::Normal(_))) && parts.next().is_none()
    }

    #[test]
    fn sanitize_file_name_makes_one_plain_name() {
        assert_eq!(sanitize_file_name(""), "file");
        assert_eq!(sanitize_file_name("."), "file");
        assert_eq!(sanitize_file_name(".."), "file");
        assert_eq!(sanitize_file_name("../secret.txt"), ".._secret.txt");
        assert_eq!(sanitize_file_name("a/b\\c:d\0e"), "a_b_c_d_e");
        assert_eq!(sanitize_file_name("report.pdf"), "report.pdf");
        assert_eq!(sanitize_file_name(".hidden"), ".hidden");
        assert_eq!(sanitize_file_name("..."), "...");
    }

    #[test]
    fn free_name_stays_one_file_in_an_existing_directory() {
        // The directory exists, as it does when files are saved, so its
        // parent ".." exists too.
        // Not the system temp folder: the build folder of this crate.
        let dir: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("caruspex-file-name-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for bad in ["", ".", "..", "../escape.html", "sub/file.html", "..\\x"] {
            let path = free_name(&dir, bad);
            assert!(is_one_name_in(&dir, &path), "{bad:?} gave {path:?}");
            assert_eq!(
                path.parent().unwrap().canonicalize().unwrap(),
                dir.canonicalize().unwrap(),
                "{bad:?} gave {path:?}"
            );
        }
        assert_eq!(free_name(&dir, ".."), dir.join("file"));
        assert_eq!(free_name(&dir, "."), dir.join("file"));
        assert_eq!(free_name(&dir, ""), dir.join("file"));
        assert_eq!(
            free_name(&dir, "../escape.html"),
            dir.join(".._escape.html")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

// --- Calibration (per-car, per-curve data collection) -------------------------------------------

fn calibration_resolve_key(
    state: &AppState,
    sensor: &crate::calibration::store::SensorRef,
) -> Option<i32> {
    let pids = state
        .user_pids
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    crate::calibration::collector::resolve_sensor_key(sensor, &pids)
}

#[tauri::command]
pub(crate) fn calibration_list_curves(
    state: State<'_, AppState>,
    car_id: String,
) -> serde_json::Value {
    let base = crate::calibration::store::folder(&state.garage_path);
    let (curves, warnings) = crate::calibration::store::list_curves(&base, &car_id);
    let car_bytes_used = crate::calibration::store::car_store_bytes(&base, &car_id);
    let store_limit = crate::calibration::store::STORE_LIMIT_BYTES;
    serde_json::json!({
        "curves": curves,
        "warnings": warnings,
        "carBytesUsed": car_bytes_used,
        "storeLimitBytes": store_limit,
        "storeFull": car_bytes_used >= store_limit,
    })
}

#[tauri::command]
pub(crate) fn calibration_save_curve(
    state: State<'_, AppState>,
    car_id: String,
    config: crate::calibration::store::CurveConfig,
) -> Result<crate::calibration::store::CurveConfig> {
    let base = crate::calibration::store::folder(&state.garage_path);
    let saved = crate::calibration::store::save_curve(&base, &car_id, config)?;
    state.worker.calibration().bump_config();
    state.worker.send(crate::worker::Job::SyncCalibration);
    Ok(saved)
}

#[tauri::command]
pub(crate) fn calibration_delete_curve(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
) -> Result<()> {
    let base = crate::calibration::store::folder(&state.garage_path);
    crate::calibration::store::delete_curve(&base, &car_id, &curve_name)?;
    state.worker.calibration().bump_config();
    state.worker.send(crate::worker::Job::SyncCalibration);
    Ok(())
}

#[tauri::command]
pub(crate) fn calibration_set_switches(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
    collect: bool,
    raw_capture: bool,
) -> Result<crate::calibration::store::CurveConfig> {
    let base = crate::calibration::store::folder(&state.garage_path);
    let (cfg_opt, _) = crate::calibration::store::read_curve(&base, &car_id, &curve_name);
    let mut cfg = cfg_opt.ok_or_else(|| crate::calibration::store::no_curve(&curve_name))?;
    cfg.collect = collect;
    cfg.raw_capture = collect && raw_capture;
    let saved = crate::calibration::store::save_curve(&base, &car_id, cfg)?;
    state.worker.calibration().bump_config();
    state.worker.send(crate::worker::Job::SyncCalibration);
    Ok(saved)
}

#[tauri::command]
pub(crate) fn calibration_list_observations(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
) -> serde_json::Value {
    let base = crate::calibration::store::folder(&state.garage_path);
    let (observations, warnings) =
        crate::calibration::store::read_observations(&base, &car_id, &curve_name);
    serde_json::json!({
        "observations": observations,
        "warnings": warnings,
    })
}

#[tauri::command]
pub(crate) fn calibration_set_observation_excluded(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
    id: String,
    excluded: bool,
) -> Result<bool> {
    let base = crate::calibration::store::folder(&state.garage_path);
    crate::calibration::store::set_observation_excluded(&base, &car_id, &curve_name, &id, excluded)
}

#[tauri::command]
pub(crate) fn calibration_delete_observation(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
    id: String,
) -> Result<bool> {
    let base = crate::calibration::store::folder(&state.garage_path);
    crate::calibration::store::delete_observation(&base, &car_id, &curve_name, &id)
}

#[tauri::command]
pub(crate) fn calibration_clear_observations(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
) -> Result<()> {
    let base = crate::calibration::store::folder(&state.garage_path);
    crate::calibration::store::clear_observations(&base, &car_id, &curve_name)
}

#[tauri::command]
pub(crate) fn calibration_export(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
    format: String,
    include_raw: bool,
) -> Result<String> {
    let base = crate::calibration::store::folder(&state.garage_path);
    match format.as_str() {
        "jsonl" => crate::calibration::store::export_curve_jsonl(&base, &car_id, &curve_name),
        _ => crate::calibration::store::export_curve_json(&base, &car_id, &curve_name, include_raw),
    }
}

#[tauri::command]
pub(crate) fn calibration_live_status(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
) -> crate::calibration::collector::CalibrationLiveStatus {
    let base = crate::calibration::store::folder(&state.garage_path);
    let key = crate::calibration::store::read_curve(&base, &car_id, &curve_name)
        .0
        .and_then(|cfg| calibration_resolve_key(&state, &cfg.x));
    let shared = state.worker.calibration();
    // The sensor of the curve on the screen is read, also with collecting off.
    if shared.watch(&car_id, &curve_name) {
        state.worker.send(crate::worker::Job::SyncCalibration);
    }
    shared.live_status(&base, &car_id, &curve_name, key)
}

#[tauri::command]
pub(crate) fn calibration_step_start(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
) -> Result<crate::calibration::collector::StepSessionState> {
    let base = crate::calibration::store::folder(&state.garage_path);
    state
        .worker
        .calibration()
        .step_start(&base, &car_id, &curve_name)
}

#[tauri::command]
pub(crate) fn calibration_step_capture_start(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
) -> Result<crate::calibration::collector::StepSessionState> {
    let base = crate::calibration::store::folder(&state.garage_path);
    let key = crate::calibration::store::read_curve(&base, &car_id, &curve_name)
        .0
        .and_then(|cfg| calibration_resolve_key(&state, &cfg.x));
    state
        .worker
        .calibration()
        .step_capture_start(&base, &car_id, &curve_name, key)
}

#[tauri::command]
pub(crate) fn calibration_step_record(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
    delta_obs: f64,
    delta_unit: String,
    full_y_obs: Option<f64>,
) -> Result<crate::calibration::collector::StepRecordResult> {
    let base = crate::calibration::store::folder(&state.garage_path);
    let key = crate::calibration::store::read_curve(&base, &car_id, &curve_name)
        .0
        .and_then(|cfg| calibration_resolve_key(&state, &cfg.x));
    state.worker.calibration().step_record(
        &base,
        &car_id,
        &curve_name,
        delta_obs,
        &delta_unit,
        full_y_obs,
        key,
    )
}

#[tauri::command]
pub(crate) fn calibration_step_finish(state: State<'_, AppState>) {
    state.worker.calibration().step_finish();
}

#[tauri::command]
pub(crate) fn calibration_record_anchor(
    state: State<'_, AppState>,
    car_id: String,
    curve_name: String,
    y_obs: f64,
) -> Result<crate::calibration::store::Observation> {
    let base = crate::calibration::store::folder(&state.garage_path);
    let key = crate::calibration::store::read_curve(&base, &car_id, &curve_name)
        .0
        .and_then(|cfg| calibration_resolve_key(&state, &cfg.x));
    state
        .worker
        .calibration()
        .record_anchor(&base, &car_id, &curve_name, y_obs, key)
}

/// Sends a demo clock request to the worker and waits for its answer.
fn demo_clock_request(
    state: &State<'_, AppState>,
    make: impl FnOnce(
        std::sync::mpsc::Sender<std::result::Result<Value, String>>,
    ) -> crate::worker::demo_harness::DemoClockRequest,
) -> Result<Value> {
    if state.demo_clock.is_none() {
        return Err("the app was not started with --demo-clock".to_string());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    state.worker.send(Job::DemoClock(make(tx)));
    match rx.recv_timeout(Duration::from_secs(120)) {
        Ok(answer) => answer,
        Err(_) => Err("the demo clock did not answer".to_string()),
    }
}

/// Whether this app instance was started with `--demo-clock`.
#[tauri::command]
pub(crate) fn demo_clock_enabled(state: State<'_, AppState>) -> bool {
    state.demo_clock.is_some()
}

/// The state of the demo clock, as the `demo_clock` event carries it.
#[tauri::command(async)]
pub(crate) fn demo_clock_state(state: State<'_, AppState>) -> Result<Value> {
    let Some(clock) = state.demo_clock.as_ref() else {
        return Err("the app was not started with --demo-clock".to_string());
    };
    Ok(demo_clock_state_payload(clock))
}

/// Builds the clock state from the shared clock and the view the worker published.
/// This does not send the worker a job, so polling the state does not wake it.
fn demo_clock_state_payload(clock: &caruspex_demo::DemoRunClock) -> Value {
    let snap = clock.snapshot();
    let timing = &snap.timing;
    let mut payload = serde_json::json!({
        "preset": timing.preset.map(|p| p.as_str()),
        "sim_latency": timing.sim_latency.as_str(),
        "group_latency_ms": timing.group_latency_ms,
        "app_processing": timing.app_processing.as_str(),
        "idle": timing.idle.as_str(),
        "rate": match timing.pacing {
            caruspex_demo::Pacing::Rate(r) => serde_json::json!(r),
            caruspex_demo::Pacing::Max => serde_json::json!("max"),
        },
        "paused": snap.paused,
        "pause_pending": clock.pause_pending(),
        "pause_effective_run_time": clock.pause_effective_run_ns().map(|ns| ns as f64 / 1_000_000_000.0),
        "panel_open": snap.panel_open,
        "run_time": snap.run_time_s,
        "run_time_ns": snap.run_time_ns,
        "sample_seconds": snap.sample_seconds,
        "calendar_unix_secs": snap.calendar_unix_secs,
        "vehicle": clock.published_vehicle(),
        "connected": clock.published_connected(),
        "recording": clock.published_recording(),
        "has_cost_profile": timing.cost_profile.is_some(),
    });
    if let Some(pass) = clock.published_pass() {
        payload["pass"] = serde_json::json!(pass);
    }
    payload
}

/// Sets the preset and optional overrides; answers with the effective settings.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn demo_clock_timing(
    state: State<'_, AppState>,
    preset: Option<String>,
    sim_latency: Option<String>,
    group_latency_ms: Option<f64>,
    app_processing: Option<String>,
    idle: Option<String>,
    rate: Option<String>,
) -> Result<Value> {
    demo_clock_request(&state, |reply| {
        crate::worker::demo_harness::DemoClockRequest::Timing {
            preset,
            sim_latency,
            group_latency_ms,
            app_processing,
            idle,
            rate,
            reply,
        }
    })
}

/// Sets the rate, a positive number or "max".
#[tauri::command(async)]
pub(crate) fn demo_clock_speed(state: State<'_, AppState>, rate: Value) -> Result<Value> {
    let rate = match rate {
        Value::String(s) => s,
        Value::Number(n) => n.to_string(),
        other => return Err(format!("invalid demo rate {other}")),
    };
    demo_clock_request(&state, |reply| {
        crate::worker::demo_harness::DemoClockRequest::Speed { rate, reply }
    })
}

/// Pauses (`paused` true) or resumes the demo clock.
/// Goes straight to the clock, not through the work queue.
#[tauri::command(async)]
pub(crate) fn demo_clock_pause(state: State<'_, AppState>, paused: bool) -> Result<Value> {
    let Some(clock) = state.demo_clock.as_ref() else {
        return Err("the app was not started with --demo-clock".to_string());
    };
    if paused {
        clock.pause()?;
    } else {
        clock.resume()?;
    }
    Ok(demo_clock_state_payload(clock))
}

/// Jumps forward by `seconds`. A jump distorts the simulation.
#[tauri::command(async)]
pub(crate) fn demo_clock_jump(state: State<'_, AppState>, seconds: f64) -> Result<Value> {
    demo_clock_request(&state, |reply| {
        crate::worker::demo_harness::DemoClockRequest::Jump { seconds, reply }
    })
}

/// Fast forward by `by` seconds or to run time `to`.
#[tauri::command(async)]
pub(crate) fn demo_clock_fast_forward(
    state: State<'_, AppState>,
    by: Option<f64>,
    to: Option<f64>,
) -> Result<Value> {
    demo_clock_request(&state, |reply| {
        crate::worker::demo_harness::DemoClockRequest::FastForward {
            by_s: by,
            to_s: to,
            reply,
        }
    })
}

/// Runs exactly one scheduled event.
#[tauri::command(async)]
pub(crate) fn demo_clock_step(state: State<'_, AppState>) -> Result<Value> {
    demo_clock_request(&state, crate::worker::demo_harness::DemoClockRequest::Step)
}

/// Opens or closes the manual time control panel; opening pauses the clock.
/// `paused` and `rate` record a Pause/Resume press or a rate choice made in
/// the open panel.
#[tauri::command(async)]
pub(crate) fn demo_clock_panel(
    state: State<'_, AppState>,
    open: Option<bool>,
    paused: Option<bool>,
    rate: Option<Value>,
) -> Result<Value> {
    if let Some(p) = paused {
        let Some(clock) = state.demo_clock.as_ref() else {
            return Err("the app was not started with --demo-clock".to_string());
        };
        clock.panel_set_pause(p);
        if open.is_none() && rate.is_none() {
            return Ok(demo_clock_state_payload(clock));
        }
    }
    if let Some(rate) = rate {
        let rate = match rate {
            Value::String(s) => s,
            Value::Number(n) => n.to_string(),
            other => return Err(format!("invalid demo rate {other}")),
        };
        demo_clock_request(&state, |reply| {
            crate::worker::demo_harness::DemoClockRequest::PanelRate { rate, reply }
        })?;
    }
    match open {
        Some(open) => demo_clock_request(&state, |reply| {
            crate::worker::demo_harness::DemoClockRequest::Panel { open, reply }
        }),
        None => demo_clock_request(&state, crate::worker::demo_harness::DemoClockRequest::State),
    }
}

fn demo_sim(
    state: &State<'_, AppState>,
    control: crate::worker::demo_harness::SimControl,
) -> Result<Value> {
    demo_clock_request(state, |reply| {
        crate::worker::demo_harness::DemoClockRequest::Sim { control, reply }
    })
}

/// Connects the configured vehicle or recording.
#[tauri::command]
pub(crate) fn demo_sim_connect(state: State<'_, AppState>) -> Result<Value> {
    demo_sim(
        &state,
        crate::worker::demo_harness::SimControl::Connect { real_time: false },
    )
}

/// Disconnects the configured vehicle or recording; it stays in memory.
#[tauri::command]
pub(crate) fn demo_sim_disconnect(state: State<'_, AppState>) -> Result<Value> {
    demo_sim(&state, crate::worker::demo_harness::SimControl::Disconnect)
}

#[tauri::command]
pub(crate) fn demo_sim_engine_off(state: State<'_, AppState>, off: bool) -> Result<Value> {
    demo_sim(
        &state,
        crate::worker::demo_harness::SimControl::EngineOff(off),
    )
}

#[tauri::command]
pub(crate) fn demo_sim_volts(state: State<'_, AppState>, volts: Option<f64>) -> Result<Value> {
    demo_sim(
        &state,
        crate::worker::demo_harness::SimControl::Volts(volts),
    )
}

#[tauri::command]
pub(crate) fn demo_sim_cable_off(state: State<'_, AppState>) -> Result<Value> {
    demo_sim(&state, crate::worker::demo_harness::SimControl::CableOff)
}

#[tauri::command]
pub(crate) fn demo_sim_plug_in(state: State<'_, AppState>) -> Result<Value> {
    demo_sim(&state, crate::worker::demo_harness::SimControl::PlugIn)
}

#[tauri::command]
pub(crate) fn demo_sim_set_signal(
    state: State<'_, AppState>,
    name: String,
    value: f64,
) -> Result<Value> {
    demo_sim(
        &state,
        crate::worker::demo_harness::SimControl::SetSignal { name, value },
    )
}

/// Harness-supplied timestamp (run seconds) or latency (ms) of the next item.
#[tauri::command]
pub(crate) fn demo_sim_timestamp(
    state: State<'_, AppState>,
    seconds: Option<f64>,
    latency_ms: Option<f64>,
) -> Result<Value> {
    match (seconds, latency_ms) {
        (Some(t), None) => demo_sim(
            &state,
            crate::worker::demo_harness::SimControl::Timestamp(t),
        ),
        (None, Some(ms)) => demo_sim(
            &state,
            crate::worker::demo_harness::SimControl::LatencyMs(ms),
        ),
        _ => Err("give either seconds or latency_ms".to_string()),
    }
}

/// The pack signals of the simulated vehicle at the current run time.
#[tauri::command]
pub(crate) fn demo_sim_ground_truth(state: State<'_, AppState>) -> Result<Value> {
    demo_sim(&state, crate::worker::demo_harness::SimControl::GroundTruth)
}
