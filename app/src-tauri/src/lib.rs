// Caruspex app: the frameless main window with the web interface, and
// behind it the worker thread that talks to the car (worker.rs, ported from
// the Qt version). The commands and events are the ones of
// app/src/api/contract.ts. On the desktop main.rs calls run(); on Android
// the Tauri activity loads this library and calls the mobile entry point,
// on iOS the small main of the Xcode project does.
#![deny(unsafe_code)]

mod advice;
#[cfg(target_os = "android")]
mod android;
mod calibration;
mod cli;
mod commands;
mod compare;
mod crash;
mod custom_pids;
mod demo_choice;
pub mod demo_config;
pub use caruspex_demo::demo_script;
#[cfg(target_os = "linux")]
mod first_window;
mod fuel_prices;
mod functions;
mod garage;
#[cfg(not(target_os = "ios"))]
mod https;
#[cfg(target_os = "ios")]
mod ios;
mod kkl_report;
mod knowledge;
mod line_hold;
mod log_file;
mod measure;
mod open_with;
mod pdf;
mod problem;
mod rows;
mod settings;
#[cfg(desktop)]
mod share;
mod texts;
mod tune;
mod update;
#[cfg(target_os = "ios")]
mod url_session;
#[cfg(target_os = "linux")]
mod webview_gtk;
#[cfg(target_os = "macos")]
mod webview_mac;
#[cfg(windows)]
mod webview_win;
mod wipe;
mod worker;

/// The worker as tests/perf.rs measures it (docs/performance.md). Not an
/// interface for anything else.
#[doc(hidden)]
pub mod bench {
    pub use crate::knowledge::{dtc_lexicon, live_name};
    pub use crate::rows::{LiveEvent, LiveRow};
    pub use crate::settings::AppSettings;
    pub use crate::texts::w;
    pub use crate::worker::{Job, Sink, Worker};
}

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};

use crate::cli::Cli;
use crate::log_file::LogFile;
use crate::measure::{Statistics, StatisticsState, Trip, TripState};
use crate::rows::{LiveEvent, LiveRow, LogLines};
use crate::settings::AppSettings;
use crate::worker::{Sink, WorkerHandle};

/// Everything the commands share.
pub struct AppState {
    pub worker: WorkerHandle,
    pub config_dir: PathBuf,
    pub garage_path: PathBuf,
    pub user_pids: Arc<Mutex<Vec<caruspex_record::CustomPid>>>,
    pub settings: Mutex<AppSettings>,
    pub trip: Arc<TripState>,
    pub statistics: Arc<StatisticsState>,
    pub log_file: Arc<Mutex<Option<LogFile>>>,
    pub cli: Cli,
    pub demo_clock: Option<caruspex_demo::DemoRunClock>,
    pub demo_config: Option<demo_config::DemoStartupConfig>,
    /// Set by the first app_info: the interface is up and listening.
    pub ready: AtomicBool,
    /// How far --report got (REPORT_* in commands.rs), named in the
    /// message when it gives up, so a failed run says where it stopped.
    pub report_stage: std::sync::atomic::AtomicU8,
    /// The newer release check_for_update found, for install_update.
    pub update: Mutex<Option<update::Found>>,
    pub installing: AtomicBool,
    /// The last exchanges and the problem reports (problem.rs).
    pub problems: Arc<problem::Problems>,
    /// An AI may read along (share.rs).
    #[cfg(desktop)]
    pub share: share::Share,
}

/// The worker's events into the window, the live values into the trip
/// computer and the statistics, the log lines into the log file.
struct TauriSink {
    app: AppHandle,
    trip: Arc<TripState>,
    statistics: Arc<StatisticsState>,
    log_file: Arc<Mutex<Option<LogFile>>>,
    problems: Arc<problem::Problems>,
    lines: line_hold::LineHold,
}

/// One line into the log file, if one is open, stamped like
/// MainWindow::appendLog. Used for the worker's lines and for the ones the
/// interface logs itself (the write_log command).
pub fn write_log_line(log_file: &Mutex<Option<LogFile>>, line: &str) {
    if let Ok(mut file) = log_file.lock()
        && let Some(file) = file.as_mut()
    {
        file.write(line);
    }
}

impl TauriSink {
    fn show_lines(&self, lines: Vec<String>) {
        if !lines.is_empty() {
            let _ = self.app.emit("log_lines", LogLines { lines });
        }
    }
}

impl Sink for TauriSink {
    fn emit(&self, event: &str, payload: Value) {
        if event == "log_line"
            && let Some(line) = payload["line"].as_str()
        {
            write_log_line(&self.log_file, line);
            self.problems.on_event(event, &payload);
            self.show_lines(self.lines.add(&self.problems.for_window(line)));
            return;
        }
        self.problems.on_event(event, &payload);
        if event == "names_met" {
            return;
        }
        commands::on_worker_event(&self.app, event, &payload);
        let _ = self.app.emit(event, payload);
    }

    fn work(&self, name: &'static str, begins: bool) {
        self.problems.on_work(name, begins);
    }

    fn live(&self, row: &LiveRow) {
        if let Ok(mut trip) = self.trip.lock() {
            trip.feed(row);
        }
        if let Ok(mut statistics) = self.statistics.lock() {
            statistics.feed(row);
        }
    }

    fn forget_car_statistics(&self) {
        match self.statistics.lock() {
            Ok(mut statistics) => statistics.reset(),
            Err(e) => eprintln!("statistics: {e}"),
        }
    }

    fn car_statistics(&self) -> Result<Option<crate::measure::SavedStatistics>, String> {
        self.statistics
            .lock()
            .map(|statistics| Some(statistics.saved()))
            .map_err(|e| e.to_string())
    }

    fn restore_car_statistics(
        &self,
        saved: crate::measure::SavedStatistics,
        add_current: bool,
    ) -> Result<(), String> {
        self.statistics
            .lock()
            .map_err(|e| e.to_string())?
            .restore(&saved, add_current)
    }

    fn set_car_statistics_engine(&self, engine: crate::measure::EngineArg) {
        match self.statistics.lock() {
            Ok(mut statistics) => statistics.set_engine(engine),
            Err(e) => eprintln!("statistics: {e}"),
        }
    }

    fn end_trip_for_car_switch(&self, config: crate::measure::TripConfigArg) -> Option<Value> {
        match self.trip.lock() {
            Ok(mut trip) => Some(trip.end_for_car_switch(config)),
            Err(e) => {
                eprintln!("trip: {e}");
                None
            }
        }
    }

    fn trip_metrics(&self) -> [Option<f64>; 8] {
        self.trip.lock().map_or([None; 8], |trip| trip.metrics())
    }

    // Tauri serializes the payload to JSON anyway; going through a Value
    // first cost about 15 allocations per live value. Nothing in
    // on_worker_event looks at live values.
    fn live_values(&self, rows: &[LiveRow]) {
        let _ = self.app.emit("live_values", LiveEvent { rows });
    }

    fn hold_lines(&self, on: bool) {
        self.lines.set(on);
    }

    fn send_lines(&self) {
        self.show_lines(self.lines.release());
    }
}

/// A second start asks for the window that is open already.
#[cfg(desktop)]
fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// A folder of its own for settings, garage, crash reports and WebView2:
/// test and measuring runs set CARUSPEX_PROFILE_DIR, so that they neither
/// touch the data of the person at this computer nor their open window.
fn profile_dir() -> Option<PathBuf> {
    std::env::var_os("CARUSPEX_PROFILE_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// The pauses in milliseconds before the window is tried again while
/// WebView2 still holds its folder, about six seconds in all.
#[cfg(windows)]
const BUSY_PAUSES_MS: [u64; 6] = [100, 250, 500, 1_000, 1_500, 2_500];
#[cfg(not(windows))]
const BUSY_PAUSES_MS: [u64; 0] = [];

/// WebView2 processes of the run before are still ending, right after
/// Caruspex was killed or crashed: ERROR_BUSY, or ERROR_INVALID_STATE when
/// they were started with other options. The error comes as text only; the
/// number in it is the same in every language.
fn webview_busy(error: &str) -> bool {
    error.contains("0x800700AA") || error.contains("0x8007139F")
}

/// Runs `open` again after each pause as long as WebView2 is busy.
fn when_webview_is_free<T, E: std::fmt::Display>(
    pauses_ms: &[u64],
    mut open: impl FnMut() -> Result<T, E>,
) -> Result<T, E> {
    for &pause in pauses_ms {
        match open() {
            Err(e) if webview_busy(&e.to_string()) => {
                eprintln!("WebView2 is still busy, trying again in {pause} ms");
                std::thread::sleep(std::time::Duration::from_millis(pause));
            }
            other => return other,
        }
    }
    open()
}

/// Still busy after all pauses: something of an earlier run hangs and will
/// not let go. The window then opens with a second folder instead of not at
/// all. The folder holds how pages are arranged; the garage and the settings
/// lie elsewhere.
fn with_second_folder<T, E: std::fmt::Display>(
    opened: Result<T, E>,
    open: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    match opened {
        Err(e) if webview_busy(&e.to_string()) => {
            eprintln!("WebView2 stays busy, using a second folder");
            open()
        }
        other => other,
    }
}

/// The WebView2 folder of a command-line driven run, see main().
static WEBVIEW_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Gives a window the run's own WebView2 folder when there is one; every
/// window of one process has to use the same folder.
pub fn isolate<'a, R: tauri::Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    match WEBVIEW_DIR.get() {
        Some(dir) => builder.data_directory(dir.clone()),
        None => builder,
    }
}

fn print_and_exit(text: &str, code: i32) -> ! {
    if code == 0 {
        println!("{text}");
    } else {
        eprintln!("{text}");
    }
    std::process::exit(code);
}

/// Tauri starts its tokio runtime with one worker thread per core (16 on a
/// common desktop) for the few async commands of the app; they wait on
/// `spawn_blocking` or on the window, so two workers are plenty and the
/// others would only sit there. Blocking work still gets its own threads,
/// which end when idle.
fn use_small_runtime() {
    static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    let runtime = RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("caruspex-async")
            .enable_all()
            .build()
            .expect("the async runtime starts")
    });
    tauri::async_runtime::set(runtime.handle().clone());
}

/// Starts the app: the desktop main() and the Android activity both land here.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = worker::app_seconds();
    use_small_runtime();
    let cli = match cli::parse(std::env::args().skip(1)) {
        Ok(cli) => cli,
        Err(error) => print_and_exit(&error, 2),
    };

    // Answers that need no window come first: on a machine without a display
    // (a server, the CI) the window system cannot even start.
    if cli.help || cli.version || cli.build_info || (cli.report.is_some() && !cli.connects()) {
        // The same folder Tauri uses for app_config_dir: <config>/<identifier>.
        let config_dir = dirs::config_dir()
            .unwrap_or_default()
            .join("dev.senseiissei.caruspex");
        let values = settings::load_settings(&config_dir);
        let code = cli
            .language
            .clone()
            .unwrap_or_else(|| values.language.clone());
        commands::apply_language(&commands::effective_language(&code));
        if cli.help {
            print_and_exit(&cli::help_text(), 0);
        }
        if cli.version {
            print_and_exit(&format!("Caruspex {}", env!("CARGO_PKG_VERSION")), 0);
        }
        if cli.build_info {
            let updates = if update::official_build() {
                "on"
            } else {
                "off"
            };
            print_and_exit(
                &format!("Caruspex {}\nupdates: {updates}", env!("CARGO_PKG_VERSION")),
                0,
            );
        }
        print_and_exit(
            &texts::main_text(
                "--report braucht eine Verbindung: --demo, --port, --tcp, --enet, --bluetooth oder --replay",
                "--report needs a connection: --demo, --port, --tcp, --enet, --bluetooth or --replay",
            ),
            2,
        );
    }

    // Runs driven by the command line (a screenshot, a report) get their own
    // WebView2 folder, so they work next to an open window and next to each
    // other. A normal second start brings the open window to the front
    // instead, like most programs do.
    let automated = cli.shot.is_some() || cli.report.is_some();
    if automated {
        let dir = std::env::temp_dir().join(format!("caruspex-webview-{}", std::process::id()));
        let _ = WEBVIEW_DIR.set(dir);
    } else if let Some(dir) = profile_dir() {
        let _ = WEBVIEW_DIR.set(dir.join("webview"));
    }
    // A phone starts one app at a time by itself.
    #[cfg(target_os = "linux")]
    let mut doorbell = None;
    #[cfg(target_os = "linux")]
    if !automated
        && profile_dir().is_none()
        && let Some(dir) = first_window::runtime_dir()
    {
        match first_window::start(&dir) {
            first_window::Start::First(bell) => doorbell = Some(bell),
            first_window::Start::Shown => std::process::exit(0),
            first_window::Start::Unknown => {}
        }
    }
    let builder = tauri::Builder::default();
    #[cfg(any(windows, target_os = "macos"))]
    let builder = if !automated && profile_dir().is_none() {
        builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
    } else {
        builder
    };
    #[cfg(not(target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_opener::init());
    // USB and classic Bluetooth adapters through the Java side.
    #[cfg(target_os = "android")]
    let builder = builder.plugin(android::plugin());
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(pdf::ReportPages::default())
        .register_uri_scheme_protocol(pdf::SCHEME, pdf::serve)
        .setup(move |app| {
            let handle = app.handle().clone();
            // macOS adds its own full screen item to the View menu, which does
            // nothing in a window without a system frame (macMenu.ts has one).
            #[cfg(target_os = "macos")]
            objc2_foundation::NSUserDefaults::standardUserDefaults()
                .setBool_forKey(false, objc2_foundation::ns_string!("NSFullScreenMenuItemEverywhere"));
            #[cfg(target_os = "linux")]
            if let Some(bell) = doorbell {
                let app = handle.clone();
                bell.listen(move || show_main_window(&app));
            }
            #[cfg(target_os = "ios")]
            ios::set_app(handle.clone());
            // The APK of the last update is installed or was not wanted.
            #[cfg(target_os = "android")]
            if let Some(folder) = commands::apk_folder(&handle) {
                let _ = std::fs::remove_dir_all(folder);
            }
            let (config_dir, data_dir) = match profile_dir() {
                Some(dir) => (dir.join("config"), dir.join("data")),
                None => (app.path().app_config_dir()?, app.path().data_dir()?),
            };
            // From here on a panic leaves a report on this computer (and
            // nothing else); the interface offers it.
            crash::install(crash::reports_dir(&data_dir), handle.clone());
            let values = settings::load_settings(&config_dir);

            // The language of the command line and of the settings, for the
            // help text and everything the backend says before the interface
            // has sent its own.
            let code = cli.language.clone().unwrap_or_else(|| values.language.clone());
            commands::apply_language(&commands::effective_language(&code));

            let trip: Arc<TripState> = Arc::new(Mutex::new(Trip::default()));
            let statistics: Arc<StatisticsState> = Arc::new(Mutex::new(Statistics::default()));
            let log_file = Arc::new(Mutex::new(None));
            let problems = Arc::new(problem::Problems::new(problem::reports_dir(&data_dir)));
            let sink = Arc::new(TauriSink {
                app: handle.clone(),
                trip: trip.clone(),
                statistics: statistics.clone(),
                log_file: log_file.clone(),
                problems: problems.clone(),
                lines: line_hold::LineHold::default(),
            });
            let user_pids_path = custom_pids::path(&config_dir);
            let user_pids = Arc::new(Mutex::new(custom_pids::load(&user_pids_path)));
            let demo_cfg = match demo_config::resolve(&cli) {
                Ok(cfg) => cfg,
                Err(err) => print_and_exit(&err, 2),
            };
            let demo_clock = match &demo_cfg {
                Some(cfg) => match caruspex_demo::DemoRunClock::new(
                    cfg.timing.clone(),
                    worker::app_seconds(),
                    cfg.start_date_unix_secs,
                ) {
                    Ok(c) => Some(c),
                    Err(err) => print_and_exit(&err, 2),
                },
                None => None,
            };
            let worker = worker::spawn_with_demo(
                sink,
                values.clone(),
                Some(worker::writes::folder(&garage::garage_path(&data_dir))),
                Some(garage::garage_path(&data_dir)),
                user_pids.clone(),
                Some(user_pids_path),
                demo_clock.clone(),
                demo_cfg.clone(),
            );
            #[cfg(desktop)]
            let share = {
                let window = handle.clone();
                let tell = move |state: &share::AiState| {
                    let _ = window.emit("ai_along", state);
                };
                share::Share::new(worker.clone(), Box::new(tell))
            };
            app.manage(AppState {
                worker,
                config_dir: config_dir.clone(),
                garage_path: garage::garage_path(&data_dir),
                user_pids,
                settings: Mutex::new(values.clone()),
                trip,
                statistics,
                log_file,
                cli: cli.clone(),
                demo_clock,
                demo_config: demo_cfg,
                ready: AtomicBool::new(false),
                report_stage: std::sync::atomic::AtomicU8::new(0),
                update: Mutex::new(None),
                installing: AtomicBool::new(false),
                problems,
                #[cfg(desktop)]
                share,
            });
            commands::open_log_file(&handle, &values);

            // The main window, from the configuration, with the start
            // options of the command line in its address.
            let mut config = app
                .config()
                .app
                .windows
                .iter()
                .find(|w| w.label == "main")
                .cloned()
                .ok_or("main window missing in tauri.conf.json")?;
            #[cfg(target_os = "macos")]
            {
                // Leave room around the main window on laptop displays.
                config.width = config.width.min(1200.0);
                config.height = config.height.min(720.0);
            }
            if let Some((w, h)) = cli.size {
                config.width = w;
                config.height = h;
                // A phone-sized window (--size 420x900) for checking the
                // phone layout on the desktop.
                config.min_width = config.min_width.map(|m| m.min(w));
                config.min_height = config.min_height.map(|m| m.min(h));
            }
            if let Some((x, y)) = cli.window_pos {
                // Placed before it is shown, and without taking the focus.
                config.center = false;
                config.x = Some(x);
                config.y = Some(y);
                config.focus = false;
            }
            let query = cli::start_query(&cli);
            let open = || {
                let mut builder = isolate(WebviewWindowBuilder::from_config(&handle, &config)?);
                if !query.is_empty() {
                    // Set before the page's own scripts run, so main.tsx finds the
                    // options in location.search like in a browser.
                    let script = format!(
                        "try {{ if (window.top === window && !location.search) history.replaceState(null, '', location.pathname + {} + location.hash); }} catch (e) {{}}",
                        serde_json::to_string(&query).unwrap_or_default()
                    );
                    builder = builder.initialization_script(&script);
                }
                builder.build()
            };
            let window = with_second_folder(when_webview_is_free(&BUSY_PAUSES_MS, open), || {
                if let Ok(dir) = app.path().app_local_data_dir() {
                    let _ = WEBVIEW_DIR.set(dir.join("webview-2"));
                }
                open()
            })?;
            #[cfg(desktop)]
            commands::restore_geometry(&window, &config_dir, &values, &cli);
            #[cfg(target_os = "macos")]
            commands::fit_to_work_area(&window, &cli);
            #[cfg(mobile)]
            let _ = window;
            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(windows)]
            if window.label() == "main"
                && let tauri::WindowEvent::Resized(_) = event
            {
                webview_win::shrink_while_minimized(window);
            }
            if window.label() == "main"
                && let tauri::WindowEvent::CloseRequested { .. } = event
            {
                commands::save_geometry(window);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::set_language,
            commands::set_units,
            commands::set_zoom,
            commands::set_system_bars,
            commands::speak,
            commands::stop_speaking,
            commands::from_store,
            commands::check_for_update,
            fuel_prices::fuel_price,
            commands::install_update,
            commands::open_url,
            commands::open_system_settings,
            commands::load_settings,
            commands::save_settings,
            commands::open_config_location,
            commands::write_log,
            commands::save_text_file,
            commands::save_pdf,
            commands::write_report,
            commands::cli_report_failed,
            commands::open_text_file,
            commands::pick_save_path,
            commands::pick_open_path,
            commands::read_model_file,
            commands::garage_load,
            commands::garage_save,
            commands::garage_check,
            commands::garage_damaged,
            commands::garage_damaged_seen,
            commands::calibration_list_curves,
            commands::calibration_save_curve,
            commands::calibration_delete_curve,
            commands::calibration_set_switches,
            commands::calibration_list_observations,
            commands::calibration_set_observation_excluded,
            commands::calibration_delete_observation,
            commands::calibration_clear_observations,
            commands::calibration_export,
            commands::calibration_live_status,
            commands::calibration_step_start,
            commands::calibration_step_capture_start,
            commands::calibration_step_record,
            commands::calibration_step_finish,
            commands::calibration_record_anchor,
            commands::settings_damaged,
            commands::settings_damaged_seen,
            commands::delete_all_data,
            commands::list_serial_ports,
            commands::list_j2534_devices,
            commands::list_socketcan_interfaces,
            commands::list_can_vendor_channels,
            commands::open_serial,
            commands::open_tcp,
            commands::open_demo,
            commands::list_demo_packs,
            commands::demo_resolved_seed,
            commands::open_enet,
            commands::open_can,
            commands::open_kkl_obd,
            commands::scan_ble,
            commands::bluetooth_access,
            commands::request_bluetooth_access,
            commands::open_app_settings,
            commands::open_install_settings,
            commands::open_ble,
            commands::open_replay,
            commands::close_adapter,
            commands::set_foreground,
            commands::start_recording,
            commands::stop_recording,
            commands::share_recording,
            commands::crash_report_pending,
            commands::crash_report_done,
            problem::problem_draft,
            problem::log_to_copy,
            problem::note_step,
            problem::problem_packed,
            problem::problem_send,
            problem::problem_retry,
            problem::problem_reports,
            problem::problem_forget,
            problem::check::check_begin,
            problem::check::check_standing,
            problem::check::check_values,
            problem::check::check_finish,
            problem::check::check_lines,
            problem::check::check_save,
            problem::check::check_send,
            problem::check::check_forget,
            commands::read_faults,
            commands::clear_faults,
            commands::read_details,
            commands::start_live,
            commands::stop_live,
            commands::send_raw,
            commands::read_monitors,
            commands::read_lifetime,
            commands::check_repairs,
            commands::run_health_check,
            commands::picked_model,
            commands::ai_state,
            commands::ai_switch,
            commands::garage_snapshot,
            commands::run_used_car_check,
            commands::probe_adapter,
            commands::bruteforce_clear,
            commands::cancel_scan,
            commands::start_voltage_poll,
            commands::stop_voltage_poll,
            commands::read_custom,
            commands::read_car_values,
            commands::start_custom_poll,
            commands::import_custom_csv,
            commands::set_own_values,
            commands::check_override_chains,
            commands::detect_fuel_source,
            commands::user_custom_pids,
            commands::remove_custom_pid,
            commands::clear_custom_pids,
            commands::trip_reset,
            commands::trip_price,
            commands::fuel_economy_reset,
            commands::trip_start,
            commands::trip_stop,
            commands::trip_summary,
            commands::stats_engine,
            commands::stats_reset,
            commands::stats_summary,
            commands::analyze_performance,
            commands::evaluate_battery,
            commands::battery_test_steps,
            commands::tune_simulate,
            commands::tune_compare_log,
            commands::tune_compare_example,
            commands::compare_drives,
            commands::view_drive,
            commands::ecu_families,
            commands::scan_uds,
            commands::ask_left_out_unit,
            commands::alarm_notice,
            commands::clear_uds_ecu,
            commands::write_state,
            commands::write_demo_engine,
            commands::demo_clock_enabled,
            commands::demo_clock_state,
            commands::demo_clock_timing,
            commands::demo_clock_speed,
            commands::demo_clock_pause,
            commands::demo_clock_jump,
            commands::demo_clock_fast_forward,
            commands::demo_clock_step,
            commands::demo_clock_panel,
            commands::demo_sim_connect,
            commands::demo_sim_disconnect,
            commands::demo_sim_engine_off,
            commands::demo_sim_volts,
            commands::demo_sim_cable_off,
            commands::demo_sim_plug_in,
            commands::demo_sim_set_signal,
            commands::demo_sim_timestamp,
            commands::demo_sim_ground_truth,
            commands::write_prepare,
            commands::write_undo,
            commands::write_confirm,
            commands::open_kkl,
            commands::close_kkl,
            commands::start_basic_setting,
            commands::watch_measuring_group,
            commands::stop_basic_setting,
            commands::scan_all_ecus,
            commands::scan_bmw,
            commands::clear_bmw_unit,
            commands::read_adaptation_channel,
            commands::run_actuator_test,
            commands::kkl_ecus,
            commands::unit_functions,
            commands::expected_functions,
            commands::kkl_cable_check,
            commands::kkl_first_test,
            commands::kkl_test_save_report,
            commands::kkl_test_reveal,
            commands::lookup_dtc,
            commands::locate_dtc,
            commands::repair_parts,
            commands::what_to_do,
            commands::dtc_lexicon,
            commands::brand_families,
            commands::brand_family,
            commands::pid_table,
            commands::default_live_pids,
            commands::pid_packs,
            commands::obdb_packs,
            commands::packs_for_car,
            commands::catalog_brands,
            commands::catalog_models,
            commands::catalog_generations,
            commands::catalog_search,
            commands::catalog_size,
            commands::catalog_diagnosis,
            commands::vehicle_recalls,
            commands::vehicle_defects,
            commands::vehicle_anatomy,
            commands::decode_vin,
            commands::match_vin,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Caruspex")
        .run(move |app, event| {
            if let tauri::RunEvent::Exit = event {
                // The window is gone already. The worker gets a moment to
                // close the adapter (ATPC) and let go of the port before the
                // process ends; a job in flight is cut short for that.
                if let Some(state) = app.try_state::<AppState>() {
                    #[cfg(desktop)]
                    state.share.switch_off();
                    state
                        .worker
                        .shutdown(std::time::Duration::from_millis(3000));
                }
                // The WebView2 folder of a command-line run; what the browser
                // processes still hold is left to the temp folder cleanup.
                if automated && let Some(dir) = WEBVIEW_DIR.get() {
                    let _ = std::fs::remove_dir_all(dir);
                }
            }
        });
}

#[cfg(test)]
mod start_tests {
    use super::{when_webview_is_free, with_second_folder};

    const BUSY: &str = "failed to create webview: WebView2 error: \
        WindowsError(Error { code: HRESULT(0x800700AA), message: \"busy\" })";
    const OTHER_OPTIONS: &str = "failed to create webview: WebView2 error: \
        WindowsError(Error { code: HRESULT(0x8007139F), message: \"state\" })";

    #[test]
    fn a_busy_webview_is_tried_again() {
        let mut calls = 0;
        let opened = when_webview_is_free(&[0, 0, 0], || {
            calls += 1;
            match calls {
                1 => Err(BUSY),
                2 => Err(OTHER_OPTIONS),
                _ => Ok(calls),
            }
        });
        assert_eq!(opened, Ok(3));
    }

    #[test]
    fn it_gives_up_after_the_last_pause_and_on_other_errors() {
        let mut calls = 0;
        let opened: Result<(), _> = when_webview_is_free(&[0, 0], || {
            calls += 1;
            Err(BUSY)
        });
        assert_eq!((opened, calls), (Err(BUSY), 3));

        let mut calls = 0;
        let opened: Result<(), _> = when_webview_is_free(&[0, 0], || {
            calls += 1;
            Err("no WebView2 on this computer")
        });
        assert!(opened.is_err());
        assert_eq!(calls, 1);
    }

    #[test]
    fn a_window_that_stays_busy_opens_with_a_second_folder() {
        assert_eq!(with_second_folder(Err(BUSY), || Ok(2)), Ok(2));
        assert_eq!(with_second_folder(Ok::<_, &str>(1), || Ok(2)), Ok(1));
        let other = with_second_folder(Err("no WebView2 on this computer"), || Ok(2));
        assert!(other.is_err());
    }
}
