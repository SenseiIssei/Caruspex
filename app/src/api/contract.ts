// The contract between the interface and the Rust backend.
//
// Commands are Tauri commands (snake_case names; the argument object uses
// camelCase keys, which Tauri maps to the snake_case parameters of the Rust
// function). Events are emitted by the backend with app.emit(name, payload).
//
// Most commands mirror a job of the backend worker (app/src-tauri/src/worker.rs) and most
// events one of its signals; long running work answers through events, the
// command itself returns at once. Commands below "Knowledge" are plain
// lookups into the core data and return their result directly.

import type {
  CarWrites,
  AdapterRow,
  AdviceInput,
  AdviceReport,
  ConnectHelp,
  ConnectRoute,
  CrashReport,
  AppInfo,
  AppSettings,
  BleDeviceRow,
  BmwUnitRow,
  BluetoothAccess,
  BrandFamily,
  CatalogMatch,
  CustomRow,
  DtcInfo,
  FaultUnit,
  DtcLexiconEntry,
  EcuKind,
  EcuScanRow,
  FaultRow,
  FileFilter,
  FreezeFrameRow,
  CalibrationCurveConfig,
  CalibrationCurveList,
  CalibrationLiveStatus,
  CalibrationObservation,
  CalibrationObservationList,
  CalibrationStepRecordResult,
  CalibrationStepSession,
  GarageCar,
  GarageSnapshotCar,
  KnownUnit,
  HealthRow,
  J1939IdRow,
  J1939UnitRow,
  J1939ValueRow,
  J2534DeviceRow,
  ExpectedUnit,
  FunctionRow,
  FunctionUnit,
  KklEcuInfo,
  LeftOutRow,
  KklSavedReport,
  KklTestReport,
  KklTestStep,
  LiveRow,
  MonitorRow,
  OpenedTextFile,
  OxygenRow,
  PidInfo,
  PidPackInfo,
  ReadinessDetail,
  SerialPortInfo,
  ProblemInput,
  ProblemReports,
  CheckFile,
  AiState,
  SharedRecording,
  StatusRow,
  UdsEcuRow,
  FuelPrice,
  UpdateInfo,
  UpdateOutcome,
  LifetimeRow,
  RepairCheckRow,
  RepairParts,
  UsedCarRow,
  VendorCanRow,
  VehicleDiagnosisInfo,
  VehicleDefects,
  FuelSourceDetectedEvent,
  VehicleIdentifiedEvent,
  VehicleRecalls,
  VehicleAnatomy,
  VehicleGenerationInfo,
  VinInfo,
  ZoneInfo,
} from "./types";
// Types of the measure pages (trip computer, performance, battery test).
import type { BatteryInput, BatteryReport, BatteryStepInfo, PerformanceReport, SpeedSample, StatsSummary, TripConfig, TripSummary } from "./types";
import type { DriveAxis, DriveComparison, DriveView, TuneComparison, TuneInput, TuneResult } from "./types";

type Cmd<A, R> = { args: A; result: R };
type None = Record<never, never>;

export interface Commands {
  // --- App and window ---------------------------------------------------------
  app_info: Cmd<None, AppInfo>;
  // Tells the backend which language the interface shows, so core texts
  // (fault descriptions, value names, messages) arrive in it.
  set_language: Cmd<{ code: string }, void>;
  // And which units it shows, so the sentences of the checks name the same.
  set_units: Cmd<{ system: "metric" | "us" | "uk" }, void>;
  // Zoom of the whole window (the font size of the settings), 1 is normal.
  set_zoom: Cmd<{ scale: number }, void>;
  // The strips above and below the page on a phone follow the look.
  set_system_bars: Cmd<{ appearance: string; light: boolean; color: string }, void>;
  // Android only; says whether there is a voice for the language. Without a
  // text it only gets the speech output ready.
  speak: Cmd<{ language: string; text: string }, boolean>;
  stop_speaking: Cmd<void, void>;
  // True when a store (F-Droid, the App Store) brings the updates.
  from_store: Cmd<None, boolean>;
  // Asks GitHub for latest.json of the newest release once; null when up
  // to date or offline.
  check_for_update: Cmd<None, UpdateInfo | null>;
  // The average of a country from the website of Caruspex (fuel_prices.rs).
  // null without internet or without a price.
  fuel_price: Cmd<{ country: string }, FuelPrice | null>;
  // Downloads the release check_for_update found, checks its signature and
  // installs it; progress comes as update_progress. Rejects with a message.
  install_update: Cmd<None, UpdateOutcome>;
  // Android: its switch that lets Caruspex open the installer.
  open_install_settings: Cmd<None, void>;
  open_url: Cmd<{ url: string }, void>;
  // The page of the system settings where an adapter is paired or its Wi-Fi
  // is joined. Windows and macOS only (hasSettingsPages in lib/platform.ts).
  open_system_settings: Cmd<{ page: "bluetooth" | "wifi" }, void>;
  // The newest crash report the user has not decided about; null if none.
  crash_report_pending: Cmd<None, CrashReport | null>;
  // The user decided: the report stays on the computer, is not offered again.
  crash_report_done: Cmd<{ path: string }, void>;
  // The problem report as it would be sent, cleaned. Sending takes only the
  // text of the last draft. waiting: no internet, it is sent later.
  problem_draft: Cmd<{ input: ProblemInput }, string>;
  // The report in one short word, for an address that takes little.
  problem_packed: Cmd<{ text: string }, string>;
  // A page, a button or a step of the interface, for the history in the report.
  note_step: Cmd<{ text: string }, void>;
  // Lines of the log window as they may go to the clipboard.
  log_to_copy: Cmd<{ text: string; vin: string }, string>;
  problem_send: Cmd<{ text: string; automatic: boolean }, { state: "sent" | "waiting" | "busy" | "refused"; number: string }>;
  problem_retry: Cmd<None, void>;
  problem_reports: Cmd<None, ProblemReports>;
  // One waiting report, or with an empty id the list of sent ones.
  problem_forget: Cmd<{ id: string }, void>;

  // "Auto komplett prüfen": from check_begin on everything said to the
  // adapter goes into a file, whatever the settings say about the log.
  // network: the way to the car is its network (ENET, DoIP).
  check_begin: Cmd<{ network: boolean }, void>;
  // Answered by the events of the same names.
  check_standing: Cmd<None, void>;
  check_values: Cmd<None, void>;
  // Ends the log, cleans it and makes the file. details: lines for its report.
  check_finish: Cmd<{ input: ProblemInput }, CheckFile>;
  // Up to 200 lines of the cleaned log, as people read them.
  check_lines: Cmd<{ from: number }, string[]>;
  // Asks where to, saves the file and shows it in its folder. null if cancelled.
  check_save: Cmd<{ title: string }, string | null>;
  check_send: Cmd<None, { state: "sent" | "waiting" | "busy" | "refused"; number: string }>;
  // Ends a check that runs, and deletes its files.
  check_forget: Cmd<None, void>;

  // An AI may read along over the connection of this window, until the
  // program closes. null on a phone. Rejects with the reason it stays off.
  ai_state: Cmd<None, AiState | null>;
  ai_switch: Cmd<{ on: boolean }, AiState | null>;

  // --- Settings (Settings.h) -------------------------------------------------
  load_settings: Cmd<None, AppSettings>;
  // Saves and applies: poll interval, timeouts, raw log, log file.
  save_settings: Cmd<{ values: AppSettings }, void>;
  // Opens the folder that holds the settings file (SettingsPage "Ablageort öffnen").
  open_config_location: Cmd<None, void>;
  // A log line of the interface into the log file (if logging to a file).
  // The worker's log_line events are written by the backend itself.
  // Returns the line as the window may show it, without what names the car.
  write_log: Cmd<{ line: string }, string>;

  // --- Files -----------------------------------------------------------------
  // Shows a save dialog and writes the text. Returns the path, null if cancelled.
  save_text_file: Cmd<{ title: string; suggestedName: string; filters: FileFilter[]; content: string; createNew?: boolean }, string | null>;
  // Shows a save dialog and renders the HTML into a PDF. Returns the path;
  // null if cancelled, or where only the print dialog could be offered.
  save_pdf: Cmd<{ title: string; suggestedName: string; html: string }, string | null>;
  // Writes the report without asking (--report): PDF, or HTML for .html.
  // During a --report run the program ends afterwards.
  write_report: Cmd<{ path: string; html: string }, boolean>;
  cli_report_failed: Cmd<{ message: string }, void>;
  // Shows an open dialog and reads the file. null if cancelled.
  open_text_file: Cmd<{ title: string; filters: FileFilter[] }, OpenedTextFile | null>;
  // Only asks for a path (recording target, Torque CSV, replay file, log file).
  pick_save_path: Cmd<{ title: string; suggestedName: string; filters: FileFilter[] }, string | null>;
  pick_open_path: Cmd<{ title: string; filters: FileFilter[] }, string | null>;
  // The bytes of a 3D model for the X-ray view (.glb, .gltf and the files a
  // .gltf names next to it).
  read_model_file: Cmd<{ path: string }, ArrayBuffer>;

  // --- Garage (Garage.h): the whole file in and out ------------------------------
  // The interface keeps the logic (Garage.cpp); the backend stores the JSON
  // in the user's data folder, same format as the Qt version.
  garage_load: Cmd<None, GarageCar[]>;
  garage_save: Cmd<{ cars: GarageCar[] }, void>;
  garage_check: Cmd<{ cars: GarageCar[] }, void>;
  // The copy of a garage file that was damaged when it was loaded; null when
  // there is none or the user has read about it (garage_damaged_seen).
  garage_damaged: Cmd<None, string | null>;
  garage_damaged_seen: Cmd<None, void>;
  // Per-car, per-curve calibration data collection.
  calibration_list_curves: Cmd<{ carId: string }, CalibrationCurveList>;
  calibration_save_curve: Cmd<{ carId: string; config: CalibrationCurveConfig }, CalibrationCurveConfig>;
  calibration_delete_curve: Cmd<{ carId: string; curveName: string }, void>;
  calibration_set_switches: Cmd<{ carId: string; curveName: string; collect: boolean; rawCapture: boolean }, CalibrationCurveConfig>;
  calibration_list_observations: Cmd<{ carId: string; curveName: string }, CalibrationObservationList>;
  calibration_set_observation_excluded: Cmd<{ carId: string; curveName: string; id: string; excluded: boolean }, boolean>;
  calibration_delete_observation: Cmd<{ carId: string; curveName: string; id: string }, boolean>;
  calibration_clear_observations: Cmd<{ carId: string; curveName: string }, void>;
  calibration_export: Cmd<{ carId: string; curveName: string; format: "json" | "jsonl"; includeRaw: boolean }, string>;
  calibration_live_status: Cmd<{ carId: string; curveName: string }, CalibrationLiveStatus>;
  calibration_step_start: Cmd<{ carId: string; curveName: string }, CalibrationStepSession>;
  calibration_step_capture_start: Cmd<{ carId: string; curveName: string }, CalibrationStepSession>;
  calibration_step_record: Cmd<{ carId: string; curveName: string; deltaObs: number; deltaUnit: string; fullYObs?: number | null }, CalibrationStepRecordResult>;
  calibration_step_finish: Cmd<None, void>;
  calibration_record_anchor: Cmd<{ carId: string; curveName: string; yObs: number }, CalibrationObservation>;
  // The same for the settings file, which the defaults have replaced.
  settings_damaged: Cmd<None, string | null>;
  settings_damaged_seen: Cmd<None, void>;
  // Garage, settings, crash and test reports. Returns the files that could not
  // be deleted. Only through deleteAllData (state/deleteData.ts).
  delete_all_data: Cmd<None, string[]>;

  // --- Connecting (Worker slots) ---------------------------------------------
  list_serial_ports: Cmd<None, SerialPortInfo[]>;
  list_j2534_devices: Cmd<None, J2534DeviceRow[]>;
  // SocketCAN interfaces of this computer (core/CanBus.h socketCanInterfaces), empty off Linux.
  list_socketcan_interfaces: Cmd<None, string[]>;
  // Channels of PEAK PCAN-Basic and Kvaser CANlib (Windows), when installed.
  list_can_vendor_channels: Cmd<None, VendorCanRow[]>;
  // Empty device: search every port.
  // remembered: the way that worked last time for this car; it is tried
  // first, quietly, and only if no adapter answers there the search runs.
  // truck: a truck or bus over SAE J1939 at this bit rate in kbit/s (250,
  // 500, or 0 for both in turn); left out for cars.
  open_serial: Cmd<{ device: string; baud: number; protocolOrder: string; remembered?: ConnectRoute; truck?: number }, void>;
  open_tcp: Cmd<{ host: string; port: number; protocolOrder: string; remembered?: ConnectRoute; truck?: number }, void>;
  open_demo: Cmd<{ protocolOrder: string; truck?: number; pack?: string; seed?: string }, void>;
  list_demo_packs: Cmd<{ language: string }, { id: string; name: string; protocol: string }[]>;
  demo_resolved_seed: Cmd<None, string | null>;
  // Whether this instance was started with --demo-clock, and the commands of
  // its clock (the state is what the demo_clock event carries).
  demo_clock_enabled: Cmd<None, boolean>;
  demo_clock_state: Cmd<None, DemoClockState>;
  demo_clock_timing: Cmd<
    {
      preset?: string;
      simLatency?: string;
      groupLatencyMs?: number;
      appProcessing?: string;
      idle?: string;
      rate?: string;
    },
    DemoClockState
  >;
  demo_clock_pause: Cmd<{ paused: boolean }, DemoClockState>;
  demo_clock_jump: Cmd<{ seconds: number }, DemoClockState>;
  demo_clock_fast_forward: Cmd<{ by?: number; to?: number }, DemoClockState>;
  // Opening pauses the clock; paused and rate record a button press or a
  // rate choice made in the open panel, applied when it closes.
  demo_clock_panel: Cmd<{ open?: boolean; paused?: boolean; rate?: number | string }, DemoClockState>;
  // Empty host: look for the car (ENET and DoIP).
  open_enet: Cmd<{ host: string; protocolOrder: string; remembered?: ConnectRoute }, void>;
  // "j2534:<dll>", "stick:COM5", "gsusb:<serial number>", "net:<host>:<port>",
  // "socketcan:can0", with "@<bitrate>".
  open_can: Cmd<{ spec: string; protocolOrder: string; remembered?: ConnectRoute; truck?: number }, void>;
  // The engine unit of an older VAG car over a KKL cable, read only. Empty
  // device: every USB serial port.
  open_kkl_obd: Cmd<{ device: string; remembered?: ConnectRoute }, void>;
  // Answers with the ble_scan_finished event.
  scan_ble: Cmd<{ milliseconds: number }, void>;
  // Android: may the app use Bluetooth, and the system question for it.
  bluetooth_access: Cmd<None, BluetoothAccess>;
  request_bluetooth_access: Cmd<None, BluetoothAccess>;
  open_app_settings: Cmd<None, void>;
  // kinds: 1 = Bluetooth LE, 2 = classic, 3 = both. Empty id scans.
  // confirmed: the user chose this device; one with an unknown name is
  // refused without it.
  open_ble: Cmd<{ id: string; name: string; kinds: number; confirmed: boolean; protocolOrder: string; remembered?: ConnectRoute; truck?: number }, void>;
  open_replay: Cmd<{ path: string; realTime: boolean; protocolOrder: string }, void>;
  close_adapter: Cmd<None, void>;
  // The app came to the screen (true) or went into the background (false).
  set_foreground: Cmd<{ foreground: boolean }, void>;
  start_recording: Cmd<{ path: string }, void>;
  stop_recording: Cmd<None, void>;
  // "Mitschnitt teilen": the recording without the last VIN digits, the
  // port or address and the time of day, with a preview. Writes nothing;
  // vin is the VIN of the connected car, empty if none.
  share_recording: Cmd<{ path: string; vin: string }, SharedRecording>;

  // --- Reading -----------------------------------------------------------------
  read_faults: Cmd<None, void>;
  clear_faults: Cmd<None, void>;
  // VIN, freeze frames, a first set of live values.
  read_details: Cmd<None, void>;
  // An empty list keeps the loop idle (only manufacturer values, if any).
  // timing: for a time measurement, nothing else gets a tick (no look for
  // new fault codes).
  start_live: Cmd<{ pids: number[]; timing?: boolean; run?: number }, void>;
  stop_live: Cmd<{ run?: number }, void>;
  send_raw: Cmd<{ command: string }, void>;
  read_monitors: Cmd<None, void>;
  // Answers with lifetime.
  read_lifetime: Cmd<None, void>;
  // What the car says about these cleared codes. Answers with repair_check.
  check_repairs: Cmd<{ codes: string[] }, void>;
  run_health_check: Cmd<{ seconds: number }, void>;
  // Which of the models its VIN fits the connected car is (modelKey), as the
  // owner said; for the checks.
  picked_model: Cmd<{ vin: string; model: string }, void>;
  garage_snapshot: Cmd<{ cars: GarageSnapshotCar[] }, void>;
  // The used car check; papersVin is the VIN from the papers, may be empty.
  // Answers with used_car_progress and used_car_result.
  run_used_car_check: Cmd<{ papersVin: string }, void>;
  probe_adapter: Cmd<None, void>;
  bruteforce_clear: Cmd<{ attempts: number }, void>;
  // Cancels a running scan or health check.
  cancel_scan: Cmd<None, void>;
  start_voltage_poll: Cmd<{ intervalMs: number }, void>;
  stop_voltage_poll: Cmd<None, void>;

  // --- Manufacturer and user values (CustomPids) -------------------------------
  read_custom: Cmd<{ keys: number[] }, void>;
  // Every value known for the car, one control unit after the other. Stops
  // the live values; cancel_scan ends it between two units. Answers with
  // car_values_progress, live_values, car_values_unit and
  // car_values_finished.
  read_car_values: Cmd<{ keys: number[] }, void>;
  start_custom_poll: Cmd<{ keys: number[] }, void>;
  import_custom_csv: Cmd<{ path: string }, void>;
  // With the generation of the car the ones that ask its alarm are marked.
  user_custom_pids: Cmd<{ generationId: number | null }, CustomRow[]>;
  // Values that are never asked, and values delivered as a standard PID
  // (value * factor + offset). Answers with stand_ins. What the ones in keep
  // hold over time goes on at the next measurement of this car (its id in the
  // garage, empty for one that is not in it).
  set_own_values: Cmd<
    { values: { off: number[]; keep: number[]; car: string; chains?: Record<string, { id: string; owner: string; formula: string; key: number; factor: number; offset: number; enabled: boolean }[]>; lookupTables: Record<string, [number, number][]>; tankLitres?: number | null; engineFuel?: number | null; displacementLitres?: number | null; fuelEmptyReadingPercent?: number | null; fuelReserveBelowEmptyLitres?: number | null; carData?: Record<string, number | string>; derivedValues?: Record<string, number> } },
    void
  >;
  detect_fuel_source: Cmd<{ carId: string; brand: string; model: string; year: number; yearFrom: number; yearTo: number; family: boolean }, void>;
  remove_custom_pid: Cmd<{ key: number }, boolean>;
  clear_custom_pids: Cmd<None, void>;

  // --- Measuring with core/analysis -------------------------------------------
  // Trip computer (analysis::TripComputer). trip_reset builds a new one with
  // the config (totals start from zero); while started, the backend feeds it
  // every live value the loop reads, like TripPage::onLiveValue did.
  trip_reset: Cmd<{ config: TripConfig }, void>;
  // Another price during a trip. fromNow after filling up on the way: what was
  // used before keeps its price. Otherwise it counts for the whole trip.
  trip_price: Cmd<{ perLitre: number; fromNow: boolean }, void>;
  // Resets one period of the shared fuel and distance totals: "since_reset",
  // "all_time", "recent" or "trip".
  fuel_economy_reset: Cmd<{ scope: string; car?: string }, void>;
  // Checks override chains before saving; the cycle path, or null.
  check_override_chains: Cmd<{ chains: Record<string, unknown[]> }, string | null>;
  trip_start: Cmd<None, void>;
  // Stops feeding and answers with the summary at that moment.
  trip_stop: Cmd<None, TripSummary>;
  // Polled by the trip page every half second; also works after closing.
  trip_summary: Cmd<None, TripSummary>;
  // Fuel and distance of the statistics page, by the same calculation. Every
  // live value counts, from stats_reset on; the engine set last counts for
  // all of them.
  stats_engine: Cmd<{ engine: Pick<TripConfig, "fuel" | "displacementLitres"> }, void>;
  stats_reset: Cmd<None, void>;
  stats_summary: Cmd<None, StatsSummary>;
  // analysis::analyzePerformance on raw speed samples (PID 0D).
  analyze_performance: Cmd<{ samples: SpeedSample[] }, PerformanceReport>;
  // analysis::evaluateBattery and the step instructions of the guided test.
  evaluate_battery: Cmd<{ input: BatteryInput }, BatteryReport>;
  battery_test_steps: Cmd<None, BatteryStepInfo[]>;

  // --- Tuning simulator (caruspex-tune). Computes only, never reaches the car --
  // Stock and changed curve of the N55 model under the same conditions.
  tune_simulate: Cmd<{ input: TuneInput }, TuneResult>;
  // A recording's full-load samples against the model.
  tune_compare_log: Cmd<{ path: string; input: TuneInput }, TuneComparison>;
  // The same with an invented full-load pull, to see how the table reads.
  tune_compare_example: Cmd<{ input: TuneInput }, TuneComparison>;

  // --- Two saved drives. Reads files only, never reaches the car ----------------
  // Recordings, the CSV of the live values or of `caruspex_cli log`.
  compare_drives: Cmd<{ a: string; b: string; axis: DriveAxis }, DriveComparison>;
  // from and to in seconds since the start of the drive, null for all of it.
  view_drive: Cmd<{ file: string; from: number | null; to: number | null }, DriveView>;

  // --- UDS -----------------------------------------------------------------------
  // Empty family: generic sweep over the usual address range.
  // Brand families that have an address list (ecuFamilies()); count is the
  // number of units in the list.
  ecu_families: Cmd<None, BrandFamily[]>;
  // family: an address list, "" for all usual addresses, "auto" for the list
  // of the brand the car turns out to be. known: what earlier searches found
  // in this car, asked first; full: every address all the same.
  scan_uds: Cmd<{ family: string; known?: KnownUnit[]; full?: boolean }, void>;
  // Asks one unit the last scan left out (uds_scan_started, leftOut).
  ask_left_out_unit: Cmd<{ request: number }, void>;
  clear_uds_ecu: Cmd<{ request: number; response: number; extended29: boolean; bus?: string; name: string }, void>;

  // --- Writing to the car ----------------------------------------------------------
  // Only names and numbers: what may be written is a fixed list in the driver.
  // Every answer is a car_writes event.
  write_state: Cmd<None, void>;
  // The demo car with the engine off and the ignition on, or driving.
  write_demo_engine: Cmd<{ off: boolean }, void>;
  // Checks everything and makes a preview; writes nothing.
  write_prepare: Cmd<{ operation: string }, void>;
  write_undo: Cmd<{ record: number }, void>;
  // The user said yes to the preview with this number.
  write_confirm: Cmd<{ preview: number }, void>;

  // --- K-line (KWP1281 / KWP2000 over a KKL cable) ------------------------------
  open_kkl: Cmd<{ device: string; ecuAddress: number }, void>;
  close_kkl: Cmd<None, void>;
  start_basic_setting: Cmd<{ group: number }, void>;
  // Only reads the measuring block, over and over, until stop_basic_setting.
  watch_measuring_group: Cmd<{ group: number }, void>;
  stop_basic_setting: Cmd<None, void>;
  // clearAttempts > 0: clear everywhere and verify.
  scan_all_ecus: Cmd<{ device: string; clearAttempts: number }, void>;
  read_adaptation_channel: Cmd<{ channel: number }, void>;
  run_actuator_test: Cmd<None, void>;
  // Control units the K-line pages offer (knownEcus() with ecuName()).
  kkl_ecus: Cmd<None, KklEcuInfo[]>;
  // What the units can do through an adapter ("port" of the connected event,
  // "kkl", "kkl-phone" or "kdcan"), one list per unit. The second one is for a
  // make and model year (0 = unknown), before a search.
  unit_functions: Cmd<{ port: string; units: FunctionUnit[] }, FunctionRow[][]>;
  expected_functions: Cmd<{ brand: string; year: number; port: string }, ExpectedUnit[]>;
  // The first test of a KKL cable (worker/kkl_test.rs), both read only and
  // only on the port given: the cable test on USB only, and the guided test
  // on the car. "sim:a2" and "sim:a2:<fault>" are the simulated A2. Steps
  // come as kkl_test_step, the end as kkl_test_finished.
  kkl_cable_check: Cmd<{ device: string }, void>;
  kkl_first_test: Cmd<{ device: string }, void>;
  // Writes the report (JSON and text) into test-reports in the config
  // folder; VIN and immobiliser id masked unless includeVin. context: lines
  // the page adds (car, checklist).
  kkl_test_save_report: Cmd<{ report: KklTestReport; context: string[]; includeVin: boolean }, KklSavedReport>;
  // Shows a saved report in the file manager (only inside test-reports).
  kkl_test_reveal: Cmd<{ path: string }, void>;

  // --- BMW E series on the K-line (DS2, KWP2000, BMW-FAST) ----------------------
  // device: a serial port with a K+DCAN or KKL cable, or "sim:e46" /
  // "sim:e60". clear: clear every unit with entries (only after asking).
  scan_bmw: Cmd<{ device: string; clear: boolean; all: boolean }, void>;
  // protocol: the key of the unit's row ("ds2", "kwp2000", "bmw-fast").
  clear_bmw_unit: Cmd<{ device: string; address: number; protocol: string }, void>;

  // --- Knowledge (core data, answered directly) --------------------------------
  lookup_dtc: Cmd<{ code: string; brand: string; unit?: FaultUnit; diesel?: boolean }, DtcInfo>;
  // What a fault can have been, and what it was on other cars.
  repair_parts: Cmd<{ code: string; brand: string }, RepairParts>;
  locate_dtc: Cmd<{ code: string; brand: string; unit?: FaultUnit }, ZoneInfo>;
  // "Was soll ich jetzt tun?" (crate caruspex-advice): everything the
  // interface knows about the car in, one list in three steps out.
  what_to_do: Cmd<{ input: AdviceInput }, AdviceReport>;
  dtc_lexicon: Cmd<None, DtcLexiconEntry[]>;
  brand_families: Cmd<None, BrandFamily[]>;
  // Family key of a brand ("Skoda" -> "VAG"), empty if none.
  brand_family: Cmd<{ brand: string }, string>;
  // What to say once before a car of this brand is read, "" for most.
  alarm_notice: Cmd<{ brand: string }, string>;
  pid_table: Cmd<None, PidInfo[]>;
  default_live_pids: Cmd<None, number[]>;
  pid_packs: Cmd<None, PidPackInfo[]>;
  // The OBDb packs for the detected car: catalog generation and model year (0 = any).
  obdb_packs: Cmd<{ generationId: number | null; year: number }, PidPackInfo[]>;
  // The ids of the built-in packs with the battery of the detected car.
  packs_for_car: Cmd<{ generationId: number | null }, string[]>;
  catalog_brands: Cmd<None, string[]>;
  catalog_models: Cmd<{ brand: string }, string[]>;
  catalog_generations: Cmd<{ brand: string; model: string }, VehicleGenerationInfo[]>;
  catalog_search: Cmd<{ query: string; limit: number }, VehicleGenerationInfo[]>;
  catalog_size: Cmd<None, number>;
  // Support, connector, socket and the plain sentence for one generation and year.
  catalog_diagnosis: Cmd<{ generationId: number; year: number }, VehicleDiagnosisInfo>;
  // Recalls that may concern a generation built in that year (0 = any year).
  vehicle_recalls: Cmd<{ generationId: number; year: number }, VehicleRecalls>;
  // Defects found at British tests of the generation, by age and mileage.
  vehicle_defects: Cmd<{ generationId: number }, VehicleDefects>;
  // Dimensions and drivetrain for the X-ray view (vehicles::anatomy). A
  // generation (generationId >= 0) brings its own body and brand; otherwise
  // body, brand and model are used, as for the demo car. powertrain is one
  // PT_* flag, 0 for the default variant.
  vehicle_anatomy: Cmd<
    { generationId: number; year: number; body: number; brand: string; model: string; powertrain: number },
    VehicleAnatomy
  >;
  decode_vin: Cmd<{ vin: string }, VinInfo>;
  match_vin: Cmd<{ vin: string }, CatalogMatch>;
  // VehicleIdentity (the name and picture for a VIN) is interface code and
  // lives in src/lib/vehicleIdentity.ts on top of these lookups.
}

// The state of the demo clock of an instance started with --demo-clock.
export interface DemoClockState {
  preset: string | null;
  sim_latency: string;
  group_latency_ms: number | null;
  app_processing: string;
  idle: string;
  rate: number | "max";
  paused: boolean;
  panel_open: boolean;
  run_time: number;
  run_time_ns: number;
  sample_seconds: number;
  calendar_unix_secs: number;
  vehicle: string;
  connected: boolean;
  recording: boolean;
  has_cost_profile: boolean;
  pass?: number;
}

export interface Events {
  // The worker saved and forgot the previous Garage car. With a connection,
  // trip is what the trip computer counted for the previous car before it
  // was reset; without one it is null.
  car_switched: { car: string; previous: string; trip: TripSummary | null };
  // Chains that read each other do not run; the way from one to the next.
  chain_warning: { path: string };
  // Input and output of each enabled stage of one override chain, after a change.
  chain_stages: { target: string; stages: { id: string; input: number | null; output: number | null }[] };
  log_line: { line: string };
  // The lines of the worker; those of the live loop come together.
  log_lines: { lines: string[] };
  // Download of an update; total is 0 when the size is unknown.
  update_progress: { received: number; total: number };
  // rawCan: the connection runs over a raw CAN interface (J2534, SLCAN,
  // SocketCAN), so the KKL pages can use VAG TP 2.0 on it.
  // stnBuses: the extra CAN buses an OBDLink can switch to ("ms", "sw"),
  // "switch" for an adapter that may have a switch HS/MS for the user to turn.
  // route: the way the connection went, for the garage.
  // j1939: connected to a truck over SAE J1939 (faults come from DM1 and
  // DM2, values by listening).
  // again: a lost Bluetooth or Wi-Fi connection that came back by itself.
  connected: {
    adapter: string;
    transport: string;
    protocol: string;
    rawCan?: boolean;
    // The pages for older VW, Audi, Seat and Skoda can go through this
    // adapter: TP 2.0, and the K-line with an OBDLink.
    olderVag?: boolean;
    // What it goes through, for unit_functions: "elm327", "obdlink",
    // "obdlink-no-can", "can", "network" or "network-no-obd".
    port?: string;
    stnBuses?: string[];
    route?: ConnectRoute;
    j1939?: boolean;
    again?: boolean;
  };
  // SAE J1939: the control units with their lamps (after reading faults),
  // their identification (after read_details) and the broadcast values
  // (each tick of the live loop).
  j1939_units: { units: J1939UnitRow[] };
  j1939_ids: { units: J1939IdRow[] };
  j1939_values: { rows: J1939ValueRow[] };
  // help: the checklist of the connection assistant when connecting
  // failed (absent for other failures and for recordings).
  // link: how the adapter was to be reached ("serial", "tcp" ...), then too.
  // silentStick: a CAN stick was found, but the bus is silent. The spec for
  // open_can without the bit rate.
  failed: { error: string; help?: ConnectHelp; link?: string; silentStick?: string };
  // The automatic search found the adapter on this port.
  adapter_found: { device: string };
  ble_adapter_found: { id: string; name: string; kinds: number };
  // What the device tried last offers, only for a problem report.
  ble_services: { services: string };
  ble_scan_finished: { devices: BleDeviceRow[]; error: string };
  // lost: why, when nobody asked for it (the cable was pulled, the adapter
  // no longer answers). Empty after Disconnect and a cancelled connect.
  closed: { lost?: string; reconnecting?: boolean };
  reconnecting: { active: boolean };
  busy: { active: boolean };
  faults: { rows: FaultRow[] };
  // Codes that came up while values are read (mode 07, every 30 seconds, when
  // switched on). before: there since before the watch started, no alarm.
  new_faults: { rows: FaultRow[]; before?: boolean };
  // Whether the last look for new codes brought a whole answer; sent when
  // that changes. false is not "no faults".
  fault_watch: { read: boolean };
  status: { row: StatusRow };
  // The live values that came in together: one event per tick of the live
  // loop with up to 24 rows, not one per value. Every event reaches the
  // window as a script of its own.
  live_values: { rows: LiveRow[] };
  // The live loop was started or has ended, also by a scan, a check or a
  // disconnect (state/liveRun.ts).
  // run: the number of the start or stop this is about, 0 without one.
  live_state: { running: boolean; run: number };
  // Values of the live loop the car does not deliver although it answers:
  // PIDs, and keys of manufacturer and own values. Said once per start.
  live_missing: { keys: number[] };
  vehicle_info: { vin: string; freezeCode: string; freezeRows: LiveRow[] };
  vehicle_identified: VehicleIdentifiedEvent;
  fuel_source_detected: FuelSourceDetectedEvent;
  // The tank of this car gave more fuel below empty than it ever did.
  fuel_reserve_learned: { carId: string; litres: number; demo: boolean };
  supported_pids: { pids: number[] };
  // The same list as soon as it is known, also right after connecting.
  car_pids: { pids: number[] };
  // Standard PIDs the car lacks and an own value stands in for.
  stand_ins: { pids: number[] };
  // After supported_pids when the status was valid: PID 41 and the drive
  // cycle help for the open monitors.
  readiness_detail: ReadinessDetail;
  raw_reply: { reply: string };
  kkl_connected: { connected: boolean; identification: string };
  // The unit the KKL cable of the connection talks to now; "" when a page took
  // the cable and has not addressed one yet.
  kkl_unit: { name: string };
  // Which measuring block a value of the KKL connection comes from. standard:
  // whether it is quite the value OBD means by that PID.
  kkl_sources: { sources: { pid: number; block: number; standard: boolean }[] };
  kkl_message: { message: string; isError: boolean };
  kkl_protocol: { protocolName: string; isKwp2000: boolean };
  basic_setting_values: { values: LiveRow[]; watch: boolean };
  // adapter: through the adapter of the connection, not a cable of its own.
  scan_started: { total: number; adapter?: boolean };
  // address: the K-line address of the unit being asked (the X-ray view
  // sends a packet to it).
  // again: the second try of a silent engine or ABS at the end of the scan;
  // index and total then count on past the list.
  scan_progress: { ecuName: string; index: number; total: number; address: number; again: boolean };
  scan_ecu_result: { row: EcuScanRow };
  // error: why no unit answered; empty when one did.
  scan_finished: { present: number; withFaults: number; cancelled: boolean; error?: string };
  clear_progress: { line: string };
  // remaining: null when the memory could not be read back.
  clear_finished: { everythingGone: boolean; remaining: number | null };
  kkl_test_step: { step: KklTestStep };
  kkl_test_finished: { report: KklTestReport };
  adaptation_result: { channel: number; value: number };
  actuator_result: { actuator: string };
  monitor_results: { rows: MonitorRow[]; note: string };
  oxygen_tests: { rows: OxygenRow[]; note: string };
  identity: { vin: string; calibration: string; checksum: string; ecuName: string };
  health_progress: { step: string; percent: number };
  health_result: { row: HealthRow };
  // null: the car gives out none of these values.
  lifetime: { row: LifetimeRow | null };
  // The engine's fault memory was cleared; the new list follows.
  memory_cleared: Record<string, never>;
  repair_check: { row: RepairCheckRow };
  used_car_progress: { step: string; percent: number };
  used_car_result: { row: UsedCarRow };
  adapter_voltage: { volts: number; time: number };
  // The demo clock changed: a setting, the rate, pause, an idle skip, a
  // catch-up, a jump or fast forward, a connection change, the panel.
  demo_clock: DemoClockState;
  adapter_report: { row: AdapterRow };
  recording_state: { active: boolean; path: string; exchanges: number; error: string };
  custom_read: { ok: number; failed: number; firstError: string };
  // The control unit asked right now; name is empty when only its address
  // is known.
  car_values_progress: { name: string; index: number; total: number };
  // One control unit is done. read and missing are keys. answer: "silent"
  // nobody there, "adapter" it does not take the address, "session" the
  // values need the extended session, "alarm" not asked because that can
  // set off the alarm.
  car_values_unit: { answer: "yes" | "silent" | "adapter" | "session" | "alarm"; read: number[]; missing: number[] };
  car_values_finished: { cancelled: boolean };
  // known: false when the car did not tell its speed.
  check_standing: { moving: boolean; known: boolean };
  // asked: how many PIDs, missing: those without an answer.
  check_values: { asked: number; missing: number[]; cancelled: boolean };
  custom_imported: { rows: CustomRow[]; errors: string[]; unclear?: boolean };
  freeze_frames: { frames: FreezeFrameRow[] };
  uds_scan_started: { total: number; generic: boolean; bus?: string; leftOut?: LeftOutRow[] };
  uds_left_out_result: { request: number; name: string; present: boolean };
  // request and kind of the unit being asked right now.
  uds_scan_progress: { name: string; index: number; total: number; request: number; kind: EcuKind; bus?: string };
  uds_ecu_result: { row: UdsEcuRow };
  // Behind the scan, for a unit that did not answer at first. answerMs: to a
  // short answer, the way through the adapter included. silentMs: without an
  // answer after a request to all units, 0: none. null: not known.
  uds_unit_times: { request: number; response: number; answerMs: number | null; silentMs: number | null };
  // notAsked: units the adapter could not ask, for `reason`; only when others answered.
  // impossible: the car speaks no CAN, so there is nothing to scan; note says it.
  // otherBus: what this adapter does not reach at this car (a Ford has units on
  // pins 3 and 11) or what to do afterwards, "" when there is nothing to say.
  // left: "uds" when the engine answered over TP 2.0 only and the UDS
  // addresses were left out, "known" when only the units of earlier searches
  // were asked. A full search leaves nothing out.
  uds_scan_finished: { present: number; withFaults: number; cancelled: boolean; note: string; notAsked?: number; reason?: string; impossible?: boolean; otherBus?: string; left?: "" | "uds" | "known" };
  // Before uds_scan_finished, when the car itself told no VIN: the one its
  // control units tell and the unit it comes from. Two different ones are a
  // conflict, then vin is empty.
  unit_vin: { vin: string; unit: string; conflict: boolean };
  uds_clear_result: { name: string; ok: boolean; message: string };
  car_writes: CarWrites;
  // BMW on the K-line: index counts every address and protocol of the
  // plan; error says why the scan could not run at all.
  bmw_scan_started: { total: number };
  bmw_scan_progress: { index: number; total: number; name: string; protocol: string; address: number };
  bmw_unit: { row: BmwUnitRow };
  bmw_scan_finished: { present: number; withFaults: number; cancelled: boolean; error: string };
  // remaining: entries still there after reading back.
  bmw_clear_result: { address: number; protocol: string; ok: boolean; remaining: number; error: string };
  // Command line (main.cpp): the page of --page once a connection has
  // settled, and --report asking the interface for the document.
  cli_page: { page: string };
  cli_report: { path: string };
  // Switched on or off, or a call of the AI began or ended.
  ai_along: AiState;
  // A panic in the backend while the window is still there (the worker
  // thread); the report is already on the computer, nothing was sent.
  crash_report: CrashReport;
}

export type CommandName = keyof Commands;
export type EventName = keyof Events;
export type ArgsOf<K extends CommandName> = Commands[K]["args"];
export type ResultOf<K extends CommandName> = Commands[K]["result"];

export type Unlisten = () => void;

// What both implementations (tauri.ts and mock/) provide.
export interface Backend {
  readonly kind: "tauri" | "mock";
  call<K extends CommandName>(command: K, ...args: keyof ArgsOf<K> extends never ? [] : [ArgsOf<K>]): Promise<ResultOf<K>>;
  on<E extends EventName>(event: E, handler: (payload: Events[E]) => void): Unlisten;
}
