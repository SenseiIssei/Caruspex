// Link between the interface and the diagnostic core (Session.cpp).
//
// One thread owns the ELM327 and runs the jobs the commands put into its
// channel, one after another, like the Qt Worker in its own thread. Results
// go out as events through a Sink. The timers of the Qt version (live loop,
// basic settings, voltage) are deadlines checked between two jobs, so a stop
// request always gets through before the next tick.
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use caruspex_advice::connect_help::{ConnectFacts, LinkKind, connect_help};
use caruspex_analysis::used_car::UnitFault;
use caruspex_data::ecu_addresses::EcuDefinition;
use caruspex_i18n::l;
use caruspex_link::{AdaptiveTiming, Elm327, StnBus, Transport};
use caruspex_net::SharedCanLink;
use caruspex_net::elm_can::LentPort;
use caruspex_protocols::{BmwProtocol, Obd2, VagDiagnosis, VagObd};
use caruspex_record::{CustomPid, EquationState, ExtendedSessions};
use serde::Serialize;
use serde_json::{Value, json};

use crate::rows::*;
use crate::settings::AppSettings;

/// What keeps the Android foreground service running (see
/// `Worker::background_reasons`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(any(target_os = "android", test))]
pub(super) enum BackgroundReason {
    /// Calibration collection of at least one curve of the connected car.
    Calibration,
    /// A started trip computer.
    TripComputer,
}

/// The values the trip computer can use, the same list as TRIP_PIDS of the
/// trip page (TripPage.tsx). The worker skips what the car lacks.
pub(super) const TRIP_PIDS: [i32; 8] = [0x0d, 0x5e, 0x10, 0x0c, 0x0b, 0x0f, 0x04, 0x2f];

mod adapter;
#[cfg(desktop)]
mod ai;
mod battery_values;
/// Bluetooth LE and classic Bluetooth through caruspex-link, as the worker
/// needs it (android.rs has the same functions for the phone).
#[cfg(not(target_os = "android"))]
mod ble;
mod bmw;
mod car_recent;
mod car_switch;
mod car_values;
pub(crate) mod chains;
mod clock;
mod connect;
mod convert;
mod faults;
mod fuel_detect;
mod fuel_totals;
mod health;
pub(crate) mod identify;
mod kept;
pub(crate) use fuel_totals::FuelResetScope;
mod kkl;
mod kkl_obd;
pub(crate) mod kkl_test;
mod lent;
mod link;
mod live;
mod missed;
pub(crate) mod own_values;
mod reconnect;
mod silence;
mod truck;
mod truck_check;
mod uds;
mod uds_ford;
mod uds_gm;
mod uds_saab;
mod uds_vag;
mod uds_volvo;
mod used_car;
mod watch;
mod whole_check;
pub(crate) mod writes;
pub(crate) use car_recent::{only_cars as car_recent_only_cars, path as car_recent_path};
pub(crate) use fuel_totals::{only_cars as fuel_totals_only_cars, path as fuel_totals_path};
pub(crate) use kept::{only_cars, path as kept_values_path};
pub(crate) use own_values::OwnValues;
use truck::TruckLink;
use used_car::USED_CAR_LIVE_SECONDS;

/// Seconds since the program started, monotonic (appSeconds()).
pub(crate) fn app_seconds() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// The port choice of the KKL pages for TP 2.0 on the connected CAN interface.
pub(crate) const TP20_DEVICE: &str = "tp20";
/// The scan of all units over the KKL cable the app is connected with; its
/// units go out like those of a CAN scan.
pub(crate) const KKL_CONNECTION: &str = "kkl";
/// The port choice of the KKL pages for the K-line of a J2534 device:
/// this prefix and the driver.
pub(crate) const J2534_DEVICE_PREFIX: &str = "j2534:";
/// The port choice of the KKL pages for the adapter that is connected.
pub(crate) const ADAPTER_DEVICE: &str = "adapter";

/// The live loop sends its values at most this often.
const LIVE_GAP: Duration = Duration::from_millis(100);

/// As many live values go to the window in one gap when the demo clock skips
/// idle time; then the worker waits for the next one.
const DEMO_MOST_ROWS: usize = 1000;
/// How long a round of a check takes on the demo clock when nothing else
/// takes any time.
const DEMO_ROUND_NS: u64 = 100_000_000;

/// Where the worker's events go: the Tauri window, or a list in the tests.
pub trait Sink: Send + Sync + 'static {
    fn emit(&self, event: &str, payload: Value);
    /// Every live value, before it goes out as an event (the trip computer
    /// listens here).
    fn live(&self, _row: &LiveRow) {}
    /// The live values that came in together (one tick of the live loop, up
    /// to 24) as one `live_values` event: every event is a script of its own
    /// for the window. The most frequent event, so the window's sink
    /// serializes the rows straight to JSON instead of building a `Value`
    /// first.
    fn live_values(&self, rows: &[LiveRow]) {
        self.emit("live_values", json!(LiveEvent { rows }));
    }
    /// While on, the log lines may wait for `send_lines`: they come from
    /// the live loop, one for every request.
    fn hold_lines(&self, _on: bool) {}
    fn send_lines(&self) {}
    /// A job begins or is done, for the problem report: when something
    /// hangs, it says what and for how long.
    fn work(&self, _name: &'static str, _begins: bool) {}
    /// The car changed or the connection ended: the statistics start anew.
    fn forget_car_statistics(&self) {}
    /// The drive statistics, to keep for the car. None where there are none.
    fn car_statistics(&self) -> Result<Option<crate::measure::SavedStatistics>, String> {
        Ok(None)
    }
    fn restore_car_statistics(
        &self,
        _saved: crate::measure::SavedStatistics,
        _add_current: bool,
    ) -> Result<(), String> {
        Ok(())
    }
    /// The engine the statistics count the fuel with.
    fn set_car_statistics_engine(&self, _engine: crate::measure::EngineArg) {}
    /// Ends the trip of the previous car and clears its trip computer.
    fn end_trip_for_car_switch(&self, _config: crate::measure::TripConfigArg) -> Option<Value> {
        None
    }
    /// Idle, CO2 and speed results of the trip computer, as far as it has them.
    fn trip_metrics(&self) -> [Option<f64>; 8] {
        [None; 8]
    }
}

pub enum Job {
    OpenSerial {
        device: String,
        baud: i32,
        protocol_order: String,
    },
    OpenTcp {
        host: String,
        port: i32,
        protocol_order: String,
    },
    OpenDemo,
    OpenEnet {
        host: String,
    },
    OpenCan {
        spec: String,
    },
    /// The chosen way leads over CAN, but the car must never be asked over it.
    RefuseCan,
    ScanBle {
        milliseconds: i32,
    },
    OpenBle {
        id: String,
        name: String,
        kinds: i32,
        /// The user said that this is the adapter, whatever its name.
        confirmed: bool,
        protocol_order: String,
    },
    OpenReplay {
        path: String,
        real_time: bool,
        protocol_order: String,
    },
    /// First the way that worked last time for this car, quietly; only if
    /// no adapter answers there, `then` (the search the user asked for).
    OpenRemembered {
        route: ConnectRoute,
        then: Box<Job>,
    },
    /// Any ready transport; the tests hand in a DemoTransport without delays.
    OpenTransport {
        transport: Box<dyn Transport>,
        protocol_order: String,
    },
    Close,
    /// Writing to the car: what the interface shows about it, the checks and
    /// the preview for an entry of the fixed list or for the way back, and
    /// the click on the preview with that number.
    WriteState,
    WriteDemoEngine(bool),
    WritePrepare(String),
    WriteUndo(u64),
    WriteConfirm(u32),
    /// The app came to the screen or went into the background.
    SetForeground(bool),
    StartRecording(String),
    StopRecording,
    /// "Check the whole car" (worker/whole_check.rs): everything that goes
    /// over a connection also goes into this file, whatever the settings
    /// say about the log.
    StartRawLog(caruspex_record::RawLog),
    StopRawLog,
    /// Whether the car stands, for `check_standing`.
    CheckStanding,
    /// Every value the car says it has, once, for `check_values`.
    CheckValues,
    ReadFaults,
    ClearFaults,
    ReadDetails,
    /// The number of the start or stop that follows, for `live_state`.
    LiveRun(u32),
    StartLive(Vec<i32>),
    /// Live values for a time measurement: nothing else gets a tick, not
    /// even the look for new fault codes.
    StartTiming(Vec<i32>),
    StopLive,
    SendRaw(String),
    ReadMonitors,
    ReadLifetime,
    /// What the car says about these cleared codes; only reads.
    CheckRepairs(Vec<String>),
    HealthCheck(i32),
    /// The VIN from the papers, may be empty.
    UsedCarCheck(String),
    /// The owner picked this model for the car with this VIN.
    PickedModel {
        vin: String,
        model: String,
    },
    /// Saved Garage fingerprints & dedicated adapter bindings for connect-time identification.
    GarageSnapshot {
        cars: Vec<identify::GarageSnapshotCar>,
    },
    ProbeAdapter,
    BruteForceClear(i32),
    StartVoltagePoll(i32),
    StopVoltagePoll,
    ReadCustom(Vec<i32>),
    /// Everything known for this car, one control unit after the other.
    ReadCarValues(Vec<i32>),
    StartCustomPoll(Vec<i32>),
    ImportCustomCsv(String),
    /// Imported values were removed: note what the remaining ones ask for.
    CustomPidsRemoved,
    SetOwnValues(OwnValues),
    /// Search pack fuel level values for the connected Garage car.
    DetectFuelSource {
        car_id: String,
        brand: String,
        model: String,
        year: i32,
        year_from: i32,
        year_to: i32,
        family: bool,
    },
    ScanUds(UdsScan),
    /// Asks one unit the last scan left out, by its request id.
    AskLeftOutUnit(u32),
    ClearUdsEcu {
        request: u32,
        response: u32,
        extended29: bool,
        /// The bus the unit was found on, as in its row; "" when nobody said.
        bus: String,
        name: String,
    },
    /// The engine unit of an older VAG car over a KKL cable, as the
    /// connection all pages use. Empty device: every USB serial port.
    OpenKklObd {
        device: String,
    },
    OpenKkl {
        device: String,
        ecu_address: i32,
    },
    CloseKkl,
    StartBasicSetting(i32),
    /// Only reads the measuring block, over and over.
    WatchGroup(i32),
    StopBasicSetting,
    ScanAllEcus {
        device: String,
        clear_attempts: i32,
    },
    ReadAdaptation(i32),
    ActuatorTest,
    /// The test of a KKL cable on USB only (worker/kkl_test.rs).
    KklCableCheck(String),
    /// The guided, read-only first test of a KKL cable on the car.
    KklFirstTest(String),
    /// BMW E series on the K-line: every known unit; with `clear` every
    /// unit with entries is cleared (the page asked first).
    ScanBmw {
        device: String,
        clear: bool,
        /// Every address, not only the known ones.
        all: bool,
    },
    /// Clears one BMW unit found by the scan ("ds2", "kwp2000",
    /// "bmw-fast").
    ClearBmwUnit {
        device: String,
        address: i32,
        protocol: String,
    },
    ApplySettings(AppSettings),
    /// Trucks over SAE J1939 for the connect jobs that follow: the bit rate
    /// in kbit/s (250, 500, or 0 for both in turn); `None` for cars.
    SetTruck(Option<u32>),
    /// Reloads active calibration curves and updates background polling.
    SyncCalibration,
    /// The trip computer was started (true) or stopped (false).
    SetTripRunning(bool),
    /// Updates the active mixed-tank fuel price per litre for economy cost values.
    SetFuelPrice {
        per_litre: Option<f64>,
        from_now: bool,
    },
    /// The garage was saved with these cars, by id and VIN.
    GarageCars(Vec<String>),
    /// The user reset the drive statistics.
    SaveStatisticsReset,
    /// Resets one fuel-economy total independently (trip, since-reset, all-time, recent).
    ResetFuelTotals {
        scope: FuelResetScope,
        car: Option<String>,
    },
    /// An AI reads along (worker/ai.rs).
    #[cfg(desktop)]
    AskedByAi(Box<caruspex_mcp::Ask>),
    Shutdown,
    /// A command of the demo clock harness or control (worker/demo_harness.rs).
    DemoClock(demo_harness::DemoClockRequest),
}

/// The commands' end of the worker.
#[derive(Clone)]
pub struct WorkerHandle {
    tx: Sender<Job>,
    cancel: Arc<AtomicBool>,
    /// The interrupt flag of the worker's ELM327 (`Elm327::set_interrupt`).
    interrupt: Arc<AtomicBool>,
    /// True while the worker tries by itself to get a lost connection back.
    trying: Arc<Mutex<bool>>,
    /// Closed when the worker thread has ended (also after a panic).
    done: Arc<Mutex<Option<Receiver<()>>>>,
    #[cfg(desktop)]
    along: Arc<ai::Along>,
    /// Wakes a replay read that is sleeping while the demo clock is paused.
    demo_clock: Option<caruspex_demo::DemoRunClock>,
    calibration: Arc<crate::calibration::collector::SharedCalibration>,
}

impl WorkerHandle {
    pub(crate) fn calibration(&self) -> Arc<crate::calibration::collector::SharedCalibration> {
        Arc::clone(&self.calibration)
    }

    pub fn send(&self, job: Job) {
        let opens = job.opens_something();
        #[cfg(desktop)]
        self.send_before_ai(job);
        #[cfg(mobile)]
        let _ = self.tx.send(job);
        // The user connects while the worker still tries on its own: that
        // try ends now instead of after its whole wait.
        if opens {
            let trying = self.trying.lock().unwrap_or_else(|e| e.into_inner());
            if *trying {
                self.interrupt.store(true, Ordering::SeqCst);
            }
        }
    }
    /// Cancels a running scan. Allowed from any thread; the scan blocks the
    /// worker's loop, so a job would not get through.
    pub fn cancel_scan(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
    /// Disconnect. A running scan or check is cancelled and the request in
    /// flight cut short, so the close does not wait behind a job that may
    /// take minutes, or behind a live round on an adapter that went silent,
    /// where every request costs its whole timeout. The worker lowers the
    /// flags again when it gets to the close.
    pub fn close(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.interrupt.store(true, Ordering::SeqCst);
        if let Some(clock) = &self.demo_clock {
            clock.wake_waiters();
        }
        self.send(Job::Close);
    }
    /// Ends the worker like `close` ends a job, and waits up to `wait` for
    /// it to close the adapter and let go of the port. True if it ended.
    pub fn shutdown(&self, wait: Duration) -> bool {
        self.cancel.store(true, Ordering::SeqCst);
        self.interrupt.store(true, Ordering::SeqCst);
        if let Some(clock) = &self.demo_clock {
            clock.wake_waiters();
        }
        self.send(Job::Shutdown);
        let done = self.done.lock().ok().and_then(|mut d| d.take());
        match done {
            Some(rx) => !matches!(rx.recv_timeout(wait), Err(RecvTimeoutError::Timeout)),
            // Another caller is waiting already or has waited.
            None => false,
        }
    }
}

/// Starts the worker thread (used by worker unit tests).
#[cfg(test)]
pub(crate) fn spawn(
    sink: Arc<dyn Sink>,
    settings: AppSettings,
    writes: Option<PathBuf>,
) -> WorkerHandle {
    let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
    worker.writes.keep_in(writes.clone());
    worker.keep_calibration_next_to(writes);
    worker.apply_settings(settings);
    start(worker)
}

/// Starts the worker thread with shared, persisted user custom PIDs.
/// `writes` is the folder for the old values of what is written to a car;
/// without one nothing is written.
#[allow(dead_code)]
pub(crate) fn spawn_with_user_pids(
    sink: Arc<dyn Sink>,
    settings: AppSettings,
    writes: Option<PathBuf>,
    user_pids: Arc<Mutex<Vec<CustomPid>>>,
    user_pids_path: Option<PathBuf>,
) -> WorkerHandle {
    spawn_with_demo(
        sink,
        settings,
        writes,
        None,
        user_pids,
        user_pids_path,
        None,
        None,
    )
}

/// `garage` is the file of the garage, for what is learned about a car in the
/// moment the program closes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_with_demo(
    sink: Arc<dyn Sink>,
    settings: AppSettings,
    writes: Option<PathBuf>,
    garage: Option<PathBuf>,
    user_pids: Arc<Mutex<Vec<CustomPid>>>,
    user_pids_path: Option<PathBuf>,
    demo_clock: Option<caruspex_demo::DemoRunClock>,
    demo_config: Option<crate::demo_config::DemoStartupConfig>,
) -> WorkerHandle {
    let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
    worker.writes.keep_in(writes.clone());
    worker.fuel_totals.learn_into(garage);
    worker.keep_calibration_next_to(writes);
    worker.user_pids = user_pids;
    let kept_dir = user_pids_path.as_deref().and_then(std::path::Path::parent);
    worker.kept.keep_in(kept_dir);
    worker.fuel_totals.keep_in(kept_dir);
    worker.car_recent.keep_in(kept_dir);
    worker.user_pids_path = user_pids_path;
    worker.apply_settings(settings);
    if let (Some(clock), Some(cfg)) = (demo_clock, demo_config) {
        caruspex_link::hardware_guard::block_for_good();
        worker.install_demo_clock(clock, cfg);
    }
    start(worker)
}

fn start(worker: Worker) -> WorkerHandle {
    let (tx, rx) = channel();
    let (done_tx, done_rx) = channel::<()>();
    let cancel = worker.cancel.clone();
    let interrupt = worker.interrupt.clone();
    let trying = worker.trying.clone();
    #[cfg(desktop)]
    let along = worker.along.clone();
    let calibration = worker.calibration.borrow().shared();
    let demo_clock = worker.demo_clock.clone();
    std::thread::Builder::new()
        .name("caruspex-worker".into())
        .spawn(move || {
            // Dropped when the thread ends, also by a panic: that is the
            // signal `shutdown` waits for.
            let _done = done_tx;
            worker.run(rx);
        })
        .expect("worker thread starts");
    WorkerHandle {
        tx,
        cancel,
        interrupt,
        trying,
        done: Arc::new(Mutex::new(Some(done_rx))),
        #[cfg(desktop)]
        along,
        demo_clock,
        calibration,
    }
}

struct DemoReplayClock(caruspex_demo::DemoRunClock);

impl caruspex_record::ReplayClock for DemoReplayClock {
    fn now_ns(&self) -> u64 {
        self.0.now_ns()
    }

    fn is_paused(&self) -> bool {
        self.0.is_paused()
    }

    fn wait_until_ns(&self, target_ns: u64, cancel: &AtomicBool) -> bool {
        if self.0.now_ns() >= target_ns {
            return true;
        }
        loop {
            if cancel.load(Ordering::SeqCst) {
                return false;
            }
            match self.0.wall_wait_for_scheduled(target_ns) {
                None => {
                    // Paused: sleep until the clock changes or the read is cancelled.
                    self.0.wait_while_paused(cancel);
                }
                Some(Duration::ZERO) => {
                    let _ = self.0.reach_scheduled_ns(target_ns);
                    return true;
                }
                Some(wait) => {
                    let slice = wait.min(Duration::from_millis(20));
                    std::thread::sleep(slice);
                    if self.0.now_ns() >= target_ns {
                        let _ = self.0.reach_scheduled_ns(target_ns);
                        return true;
                    }
                }
            }
        }
    }

    fn hold_computation(&self) {
        let _ = self.0.hold_for_computation();
    }

    fn finish_computation(&self) {
        let _ = self.0.finish_computation(0);
    }
}

#[derive(Default)]
struct Timer {
    active: bool,
    interval_ms: u64,
    next: Option<clock::WorkerInstant>,
}

impl Timer {
    fn start(&mut self) {
        self.active = true;
        self.next = Some(clock::worker_now() + Duration::from_millis(self.interval_ms));
    }
    fn stop(&mut self) {
        self.active = false;
        self.next = None;
    }
    fn set_interval(&mut self, ms: u64) {
        self.interval_ms = ms;
    }
    fn due(&self, now: clock::WorkerInstant) -> bool {
        self.active && self.next.is_some_and(|n| n <= now)
    }
    fn rearm(&mut self) {
        if self.active {
            self.next = Some(clock::worker_now() + Duration::from_millis(self.interval_ms));
        }
    }
    /// The next tick `gap` after `start`, at once if that is past. The gap is
    /// the interval, or longer while the car is quiet (`Worker::poll_gap`).
    fn rearm_after(&mut self, start: clock::WorkerInstant, gap: Duration) {
        if self.active {
            self.next = Some(start + gap);
        }
    }
}

pub struct Worker {
    sink: Arc<dyn Sink>,
    cancel: Arc<AtomicBool>,
    /// Raised by `WorkerHandle::close` and `shutdown` from another thread:
    /// the ELM327 stops waiting for its adapter (`Elm327::set_interrupt`).
    interrupt: Arc<AtomicBool>,
    elm: Elm327,
    // The Qt worker kept an Obd2 next to the Elm327 while connected. Obd2
    // borrows the driver here, so only its batch memory is kept.
    obd_ready: bool,
    batch_refused: BTreeSet<i32>,
    poll_timer: Timer,
    /// What the pages asked for; `poll_pids` is what the car is asked for it,
    /// the rest comes from chains.
    asked_pids: Vec<i32>,
    /// True while a page measurement is running (distinct from calibration-only polling).
    page_live: bool,
    /// Standard PIDs and custom keys needed by active calibration curves.
    cal_poll_pids: Vec<i32>,
    cal_poll_custom: Vec<i32>,
    /// True from trip_start until trip_stop: the trip computer needs its
    /// values whichever page is open.
    trip_running: bool,
    /// Standard PIDs the running trip computer needs, read by the worker
    /// itself like the values of active calibration curves.
    trip_poll_pids: Vec<i32>,
    /// Standard PIDs polled in the background by "Collect fuel and distance data".
    fuel_poll_pids: Vec<i32>,
    /// True while the Android background collection foreground service is running.
    #[cfg(target_os = "android")]
    background_service: bool,
    poll_pids: Vec<i32>,
    /// The cars of the garage once it was saved, by id and VIN.
    garage_cars: Option<Vec<String>>,
    /// The override chains of the connected car (worker/chains.rs).
    chains: chains::Chains,
    /// What the owner set for the own and manufacturer values of this car.
    own: OwnValues,
    /// The standard PIDs the car says it has, empty while unknown.
    supported: BTreeSet<i32>,
    poll_index: usize,
    /// Values of the live loop that wait for the next event (send_polled).
    live_waiting: Vec<LiveRow>,
    live_sent: Option<clock::WorkerInstant>,
    /// The loop times an acceleration: every value goes out at once.
    live_timing: bool,
    /// The number the interface gave the last start or stop it asked for.
    live_run: u32,
    /// New fault codes while values are read (worker/watch.rs).
    watch: watch::FaultWatch,
    /// The bus of the last control unit scan, so clearing a unit found on
    /// the MS-CAN or SW-CAN of an OBDLink goes to the same bus.
    uds_bus: StnBus,
    /// The bit rate at which `other_bus_units` answered to an adapter whose
    /// switch HS/MS the user had turned (uds_ford.rs).
    switch_rate: Option<u32>,
    /// The brand family of the connected car once its VIN was read, and what
    /// the last scan did not ask because it can set off that car's alarm.
    car_family: Option<String>,
    /// The VIN belongs to a car another maker builds for the brand.
    built_by_another: bool,
    /// The VIN of the car, as far as it was read.
    car_vin: String,
    /// The model the owner picked for a car whose VIN fits several: its VIN
    /// and "brand|model|generation", from the garage of the interface.
    picked_model: Option<(String, String)>,
    garage_snapshot: Vec<identify::GarageSnapshotCar>,
    /// The car was asked for its VIN on this connection. One that has none
    /// to give (older cars) is not asked again with every read of its codes.
    vin_asked: bool,
    /// The engine unit calls itself one of a diesel (found over TP 2.0).
    diesel_unit: bool,
    /// The VIN the car sent with the network search (ENET, DoIP), for a car
    /// that answers no OBD.
    network_vin: String,
    /// The VIN belongs to a car that must never be asked over CAN.
    never_over_can: bool,
    left_out: Vec<EcuDefinition>,
    /// Writing to the car (worker/writes.rs).
    writes: writes::Writes,
    /// The file of a running "check the whole car".
    raw_log: Option<caruspex_record::RawLog>,
    /// Per-curve calibration data collection (calibration/collector.rs).
    calibration: std::cell::RefCell<crate::calibration::collector::Collector>,
    /// The unit of the demo car that can be written; its value outlives the
    /// connection.
    demo_service: caruspex_demo::DemoService,
    /// The pack run of the demo car, kept so a connection after a pack
    /// disconnect continues the run instead of starting at time 0.
    demo_session: caruspex_demo::PackSession,
    /// Request, response and 29-bit flag of the units the last scan found; only these
    /// are cleared one by one.
    found_units: Vec<(u32, u32, bool)>,
    /// Those of them that answered on `uds_bus` and not on pins 6 and 14.
    other_bus_units: Vec<(u32, u32, bool)>,
    /// The last scan was one of a GM: its units may be asked for their faults
    /// with GM's older service.
    gm_scan: bool,
    /// The faults of the units the last search found, by request and
    /// response, for the used car check. `None` until one ran to its end.
    unit_faults: Option<HashMap<(u32, u32, String), Vec<UnitFault>>>,
    /// The odometer of the instrument cluster, where the search read it.
    cluster_km: Option<f64>,
    /// The same for the BMW page: the cable of the last scan there, and the
    /// protocol and address of every unit it found.
    bmw_found: (String, Vec<(BmwProtocol, u8, String)>),
    custom_poll_keys: Vec<i32>,
    custom_turn: bool,
    user_pids: Arc<Mutex<Vec<CustomPid>>>,
    user_pids_path: Option<PathBuf>,
    /// Checked and sorted named lookup tables of the connected car.
    lookup_tables: caruspex_record::LookupTables,
    /// Settings of the connected car in the garage, for `car{Name}` and the
    /// values that show them.
    car_settings: caruspex_record::CarSettings,
    /// Built-in derived values sent from the Garage (saved trips, fuel log).
    garage_derived_values: std::collections::BTreeMap<i32, f64>,
    /// Built-in derived values of the current custom-value round, after override chains.
    /// Filled once so formulas and direct reads share one evaluation.
    round_derived_values: std::collections::BTreeMap<i32, Option<f64>>,
    /// Built-in derived values published from explicit vehicle reads (lifetime counters, truck check).
    runtime_derived_values: std::collections::BTreeMap<i32, f64>,
    /// What the packs of the traction battery gave last.
    battery: battery_values::BatteryReadings,
    /// The last round of own values read something from the car, not only
    /// calculated values.
    round_asks_car: bool,
    /// Control units the live values put into the extended diagnostic
    /// session, kept between ticks and left when no such value is read.
    sessions: ExtendedSessions,
    equation_state: EquationState,
    /// Units that answer nothing right after standard requests.
    silence: silence::Silence,
    /// What it holds for the values the owner wants to go on.
    kept: kept::Kept,
    /// Continuous per-car fuel economy integrator and persistence.
    fuel_totals: fuel_totals::FuelTotalsStore,
    car_recent: car_recent::CarRecent,
    /// The Garage car whose data is in memory, also while the interface
    /// names no car after a disconnect.
    last_garage_car: String,
    /// The VAG control unit session of the KKL pages: K-line (KKL cable or
    /// J2534) or TP 2.0 on the CAN interface of the connection.
    kwp: Option<Box<dyn VagDiagnosis>>,
    /// The session runs on `can_link` (TP 2.0).
    kkl_on_can: bool,
    /// The raw CAN interface of the current connection, shared with its ELM
    /// front end, for TP 2.0.
    can_link: Option<SharedCanLink>,
    /// The port of the adapter while a session with an older VAG unit has
    /// it (worker/lent.rs). `elm` has none meanwhile.
    lent: Option<LentPort>,
    /// The older VAG units that answered on this connection.
    older_units: Vec<lent::OlderUnit>,
    kkl_keep_alive_timer: Timer,
    /// The engine unit behind a connection over a KKL cable, shared with
    /// the transport of `elm`.
    kkl_obd: Option<Arc<Mutex<VagObd>>>,
    kkl_obd_timer: Timer,
    /// While all units are scanned over that connection: what was found.
    kkl_units: Option<kkl_obd::KklUnits>,
    basic_setting_timer: Timer,
    basic_setting_group: i32,
    /// The timer only reads the group instead of running its basic settings.
    basic_setting_watch: bool,
    voltage_timer: Timer,
    /// Looks every two seconds whether the way to the adapter is still
    /// there (worker/link.rs). Runs while connected.
    link_timer: Timer,
    /// The next try to get a lost Bluetooth or Wi-Fi connection back
    /// (worker/reconnect.rs).
    reconnect_timer: Timer,
    reconnect: Option<reconnect::Reconnect>,
    /// The pauses before the tries (shorter in tests).
    reconnect_pauses: Vec<u64>,
    /// The pause between the tries after those (shorter in tests).
    reconnect_repeat_ms: u64,
    /// The pause between tries while the adapter is there and the car does
    /// not answer (shorter in tests).
    ecu_wait_ms: u64,
    /// The car stopped answering while the link stayed up (worker/reconnect.rs).
    car_quiet: reconnect::CarQuiet,
    /// How long no value may come from the car before it counts as quiet
    /// (shorter in tests).
    car_quiet_after: Duration,
    /// The time between two probes while the car is quiet (shorter in tests).
    quiet_probe_ms: u64,
    /// The app is on the screen (worker/reconnect.rs). True until the
    /// interface says otherwise.
    foreground: bool,
    /// How fast a quiet car slows down and when it is left alone (shorter in tests).
    quiet_times: reconnect::QuietTimes,
    /// When the current connection came up, to slow down a loose plug.
    connected_at: Option<clock::WorkerInstant>,
    /// Reconnect try count carried across drops within `flapping_window`.
    carried_tries: usize,
    /// A drop within this time of connecting keeps the try count (shorter in tests).
    flapping_window: Duration,
    /// Such a try is running; see `WorkerHandle::send`.
    trying: Arc<Mutex<bool>>,
    coming_back: bool,
    /// The protocol order of the last connect job.
    protocol_order: String,
    settings: AppSettings,
    /// What the running connection attempt found out, for the connection
    /// assistant (caruspex_advice::connect_help).
    facts: ConnectFacts,
    /// The CAN stick the attempt found on a silent bus ("stick:COM5"). The
    /// window offers to ask at 500 kbit/s through it.
    silent_stick: Option<String>,
    /// Seconds of live values in the used car check (shorter in tests).
    used_car_live_seconds: i32,
    /// The way the running connection attempt takes, reported with
    /// "connected" so the garage can remember it.
    route: ConnectRoute,
    /// The remembered protocol, tried first while `Job::OpenRemembered`
    /// runs (also in the search after it).
    prefer_protocol: String,
    /// While the remembered way is tried quietly: a failure is only noted
    /// here instead of reported.
    quiet: Option<Option<String>>,
    /// The simulated BMWs of the BMW page, kept so a cleared fault memory
    /// stays cleared until the program ends.
    bmw_sims: Vec<(caruspex_demo::bmw::BmwCar, caruspex_demo::bmw::BmwSimLine)>,
    /// Connected to a truck: how its J1939 bus is reached.
    truck: Option<TruckLink>,
    /// What was heard on the J1939 bus, and the tester's address.
    truck_session: caruspex_protocols::J1939Session,
    /// The connect jobs go to a truck at this rate (see `Job::SetTruck`).
    truck_request: Option<u32>,
    #[cfg(mobile)]
    screen_kept_on: bool,
    #[cfg(desktop)]
    along: Arc<ai::Along>,
    /// What an AI knows about this connection; gone with it.
    #[cfg(desktop)]
    loan: Option<caruspex_mcp::Loan>,
    /// The newest values of the running measurement, while an AI may read
    /// along.
    #[cfg(desktop)]
    measured: Vec<caruspex_protocols::LiveValue>,
    demo_clock: Option<caruspex_demo::DemoRunClock>,
    demo_config: Option<crate::demo_config::DemoStartupConfig>,
    demo_vehicle: Option<caruspex_demo::SharedDemoTransport>,
    demo_replay: Option<caruspex_record::SharedReplayTransport>,
    demo_scheduler: caruspex_demo::DemoScheduler,
    /// When the values went out last, on the real clock.
    demo_sent: Option<std::time::Instant>,
    harness: demo_harness::HarnessState,
}

impl Drop for Worker {
    fn drop(&mut self) {
        if self.demo_clock.is_some() {
            clock::set_poll_round_time(None);
            clock::set_demo_clock(None);
            clock::install_demo_sleep(false);
            caruspex_link::hardware_guard::block_on_this_thread(false);
        }
    }
}

impl Job {
    /// What the problem report calls it. None: too small to be worth a line,
    /// or it says itself what it does.
    fn name(&self) -> Option<&'static str> {
        Some(match self {
            Job::OpenSerial { device, .. } if device.is_empty() => "connect (search all ports)",
            Job::OpenSerial { .. } => "connect (serial)",
            Job::OpenTcp { .. } => "connect (tcp)",
            Job::OpenEnet { .. } => "connect (enet)",
            Job::OpenCan { .. } => "connect (can)",
            Job::OpenKklObd { .. } => "connect (kkl)",
            Job::OpenBle { id, .. } if id.is_empty() => "connect (search Bluetooth)",
            Job::OpenBle { .. } => "connect (Bluetooth)",
            Job::OpenRemembered { .. } => "connect (the way of last time)",
            Job::OpenDemo | Job::OpenReplay { .. } | Job::OpenTransport { .. } => {
                "connect (demo or recording)"
            }
            Job::Close => "disconnect",
            Job::ScanBle { .. } => "look for Bluetooth devices",
            Job::ReadFaults => "read faults",
            Job::ClearFaults => "clear faults",
            Job::ReadDetails => "read vehicle data",
            Job::StartLive(_) => "start live values",
            Job::StartTiming(_) => "start time measurement",
            Job::StopLive => "stop live values",
            Job::SendRaw(_) => "command typed by hand",
            Job::ReadMonitors => "read monitor tests",
            Job::ReadLifetime => "read lifetime values",
            Job::CheckRepairs(_) => "check repairs",
            Job::HealthCheck(_) => "health check",
            Job::UsedCarCheck(_) => "used car check",
            Job::PickedModel { .. } => "model chosen by hand",
            Job::ProbeAdapter => "check the adapter",
            Job::CheckValues => "read every value once",
            Job::BruteForceClear(_) => "clear faults again and again",
            Job::ReadCustom(_) | Job::ReadCarValues(_) => "read own values",
            Job::StartCustomPoll(_) => "start own values",
            Job::DetectFuelSource { .. } => "look for the fuel level",
            Job::ScanUds(_) => "scan control units",
            Job::AskLeftOutUnit(_) => "ask a unit left out",
            Job::ClearUdsEcu { .. } => "clear one control unit",
            Job::OpenKkl { .. } => "open a unit on the K-line",
            Job::CloseKkl => "close the K-line",
            Job::StartBasicSetting(_) => "basic setting",
            Job::WatchGroup(_) => "watch a group",
            Job::ScanAllEcus { .. } => "scan the K-line",
            Job::ReadAdaptation(_) => "read an adaptation",
            Job::ActuatorTest => "actuator test",
            Job::KklCableCheck(_) => "check the KKL cable",
            Job::KklFirstTest(_) => "first KKL test",
            Job::ScanBmw { .. } => "scan BMW units",
            Job::ClearBmwUnit { .. } => "clear one BMW unit",
            Job::WritePrepare(_) | Job::WriteUndo(_) => "prepare a change",
            Job::WriteConfirm(_) => "write a change",
            _ => return None,
        })
    }

    /// One job that reads values for up to minutes while the user watches.
    #[cfg(any(mobile, test))]
    fn measures_long(&self) -> bool {
        matches!(
            self,
            Job::HealthCheck(_)
                | Job::UsedCarCheck(_)
                | Job::ScanUds(_)
                | Job::BruteForceClear(_)
                | Job::ReadCarValues(_)
                | Job::CheckValues
                | Job::ScanAllEcus { .. }
                | Job::KklFirstTest(_)
                | Job::DetectFuelSource { .. }
        )
    }
}

impl Worker {
    pub fn new(sink: Arc<dyn Sink>, cancel: Arc<AtomicBool>) -> Self {
        let interrupt = Arc::new(AtomicBool::new(false));
        let mut elm = Elm327::new();
        elm.set_interrupt(interrupt.clone());
        Self {
            sink,
            cancel,
            interrupt,
            elm,
            obd_ready: false,
            batch_refused: BTreeSet::new(),
            poll_timer: Timer::default(),
            asked_pids: Vec::new(),
            page_live: false,
            cal_poll_pids: Vec::new(),
            cal_poll_custom: Vec::new(),
            trip_running: false,
            trip_poll_pids: Vec::new(),
            fuel_poll_pids: Vec::new(),
            #[cfg(target_os = "android")]
            background_service: false,
            poll_pids: Vec::new(),
            garage_cars: None,
            chains: chains::Chains::default(),
            own: OwnValues::default(),
            supported: BTreeSet::new(),
            poll_index: 0,
            live_waiting: Vec::new(),
            live_sent: None,
            live_timing: false,
            live_run: 0,
            watch: watch::FaultWatch::default(),
            uds_bus: StnBus::HighSpeed,
            switch_rate: None,
            car_family: None,
            built_by_another: false,
            car_vin: String::new(),
            picked_model: None,
            garage_snapshot: Vec::new(),
            vin_asked: false,
            diesel_unit: false,
            network_vin: String::new(),
            never_over_can: false,
            left_out: Vec::new(),
            writes: writes::Writes::default(),
            raw_log: None,
            calibration: std::cell::RefCell::new(
                crate::calibration::collector::Collector::default(),
            ),
            demo_service: caruspex_demo::DemoService::default(),
            demo_session: caruspex_demo::PackSession::new(),
            found_units: Vec::new(),
            other_bus_units: Vec::new(),
            gm_scan: false,
            unit_faults: None,
            cluster_km: None,
            bmw_found: (String::new(), Vec::new()),
            custom_poll_keys: Vec::new(),
            custom_turn: false,
            user_pids: Arc::new(Mutex::new(Vec::new())),
            user_pids_path: None,
            lookup_tables: caruspex_record::LookupTables::new(),
            car_settings: caruspex_record::CarSettings::default(),
            garage_derived_values: std::collections::BTreeMap::new(),
            round_derived_values: std::collections::BTreeMap::new(),
            runtime_derived_values: std::collections::BTreeMap::new(),
            battery: battery_values::BatteryReadings::default(),
            round_asks_car: false,
            sessions: ExtendedSessions::new(),
            equation_state: EquationState::new(),
            silence: silence::Silence::default(),
            kept: kept::Kept::default(),
            fuel_totals: fuel_totals::FuelTotalsStore::default(),
            car_recent: car_recent::CarRecent::default(),
            last_garage_car: String::new(),
            kwp: None,
            kkl_on_can: false,
            lent: None,
            older_units: Vec::new(),
            can_link: None,
            kkl_keep_alive_timer: Timer::default(),
            kkl_obd: None,
            kkl_units: None,
            kkl_obd_timer: Timer::default(),
            basic_setting_timer: Timer::default(),
            basic_setting_group: 60,
            basic_setting_watch: false,
            voltage_timer: Timer::default(),
            link_timer: Timer::default(),
            reconnect_timer: Timer::default(),
            reconnect: None,
            reconnect_pauses: reconnect::PAUSES_MS.to_vec(),
            reconnect_repeat_ms: reconnect::REPEAT_MS,
            ecu_wait_ms: reconnect::ECU_WAIT_MS,
            car_quiet: reconnect::CarQuiet::default(),
            car_quiet_after: reconnect::CAR_QUIET_AFTER,
            quiet_probe_ms: reconnect::QUIET_PROBE_MS,
            foreground: true,
            quiet_times: reconnect::QuietTimes::default(),
            connected_at: None,
            carried_tries: 0,
            flapping_window: reconnect::FLAPPING_WINDOW,
            trying: Arc::new(Mutex::new(false)),
            coming_back: false,
            protocol_order: String::new(),
            settings: AppSettings::default(),
            facts: ConnectFacts::default(),
            silent_stick: None,
            used_car_live_seconds: USED_CAR_LIVE_SECONDS,
            route: ConnectRoute::default(),
            prefer_protocol: String::new(),
            quiet: None,
            bmw_sims: Vec::new(),
            truck: None,
            truck_session: caruspex_protocols::J1939Session::new(),
            truck_request: None,
            #[cfg(mobile)]
            screen_kept_on: false,
            #[cfg(desktop)]
            along: Arc::default(),
            #[cfg(desktop)]
            loan: None,
            #[cfg(desktop)]
            measured: Vec::new(),
            demo_clock: None,
            demo_config: None,
            demo_vehicle: None,
            demo_replay: None,
            demo_scheduler: caruspex_demo::DemoScheduler::new(),
            demo_sent: None,
            harness: demo_harness::HarnessState::default(),
        }
    }

    pub(crate) fn install_demo_clock(
        &mut self,
        clock: caruspex_demo::DemoRunClock,
        config: crate::demo_config::DemoStartupConfig,
    ) {
        clock::set_demo_clock(Some(clock.clone()));
        clock::install_demo_sleep(true);
        caruspex_link::hardware_guard::block_on_this_thread(true);
        let vc_ns = clock.clone();
        self.elm.set_virtual_clock(Arc::new(move || vc_ns.now_ns()));

        let adapter = match std::env::var("CARUSPEX_DEMO_ADAPTER").as_deref() {
            Ok("obdlink-mx") => caruspex_demo::DemoAdapter::ObdLinkMxPlus,
            Ok("obdlink-ex") => caruspex_demo::DemoAdapter::ObdLinkEx,
            _ => caruspex_demo::DemoAdapter::default(),
        };

        let vehicle = match &config.vehicle {
            crate::demo_config::DemoVehicleChoice::Builtin => {
                let transport = caruspex_demo::DemoTransport::new(caruspex_demo::DemoOptions {
                    adapter,
                    service: self.demo_service.clone(),
                    virtual_clock: Some(clock.clone()),
                    ..caruspex_demo::DemoOptions::default()
                });
                Some(caruspex_demo::SharedDemoTransport::new(transport))
            }
            crate::demo_config::DemoVehicleChoice::Truck => {
                let transport = caruspex_demo::DemoTransport::new(caruspex_demo::DemoOptions {
                    adapter,
                    vehicle: caruspex_demo::DemoVehicle::Truck,
                    service: self.demo_service.clone(),
                    virtual_clock: Some(clock.clone()),
                    ..caruspex_demo::DemoOptions::default()
                });
                Some(caruspex_demo::SharedDemoTransport::new(transport))
            }
            crate::demo_config::DemoVehicleChoice::Pack { pack, seed, .. } => {
                let transport = caruspex_demo::DemoTransport::new(caruspex_demo::DemoOptions {
                    adapter,
                    service: self.demo_service.clone(),
                    pack: Some(Arc::clone(pack)),
                    seed: Some(caruspex_demo::DemoSeed::Fixed(*seed)),
                    virtual_clock: Some(clock.clone()),
                    ..caruspex_demo::DemoOptions::default()
                });
                crate::demo_choice::set_resolved(transport.resolved_seed());
                Some(caruspex_demo::SharedDemoTransport::new(transport))
            }
            crate::demo_config::DemoVehicleChoice::Replay { .. } => None,
        };

        let replay = match &config.vehicle {
            crate::demo_config::DemoVehicleChoice::Replay { path, .. } => {
                let transport = caruspex_record::ReplayTransport::with_virtual_clock(
                    path,
                    Arc::new(DemoReplayClock(clock.clone())),
                    self.interrupt.clone(),
                );
                Some(caruspex_record::SharedReplayTransport::new(transport))
            }
            _ => None,
        };

        self.demo_vehicle = vehicle;
        self.demo_replay = replay;
        clock.set_scheduling_log(config.log_scheduling || config.debug_clock_events);
        self.demo_scheduler.attach_log(clock.schedule_log());
        self.demo_clock = Some(clock);
        self.demo_config = Some(config);
        self.publish_demo_clock_view();
        self.start_demo_harness();
    }

    #[allow(dead_code)]
    pub(crate) fn demo_replay_pass(&self) -> Option<u64> {
        self.demo_replay.as_ref().map(|r| r.pass())
    }

    fn publish_demo_clock_view(&self) {
        let Some(vc) = &self.demo_clock else {
            return;
        };
        let vehicle = self
            .demo_config
            .as_ref()
            .map(|c| c.vehicle.display_name())
            .unwrap_or_default();
        let recording = self
            .demo_config
            .as_ref()
            .is_some_and(|c| c.vehicle.is_replay());
        vc.publish_view(
            self.demo_connected(),
            self.demo_replay_pass(),
            &vehicle,
            recording,
        );
    }

    fn begin_demo_check(&self) -> DemoCheckGuard {
        if let Some(clock) = &self.demo_clock {
            clock.begin_check();
            DemoCheckGuard(Some(clock.clone()))
        } else {
            DemoCheckGuard(None)
        }
    }

    pub(crate) fn demo_clock_active(&self) -> bool {
        self.demo_clock.is_some()
    }

    pub(super) fn charge_app_processing(&self, kind: caruspex_demo::CostKind) {
        let Some(vc) = &self.demo_clock else {
            return;
        };
        let timing = vc.timing();
        if timing.app_processing != caruspex_demo::AppProcessing::Encoded {
            return;
        }
        let Some(profile) = &timing.cost_profile else {
            return;
        };
        let Ok(cost_ns) = profile.cost_for(kind) else {
            return;
        };
        if let Ok(scheduled) = vc.begin_computation(cost_ns) {
            let _ = vc.end_computation();
            let _ = vc.wait_until_scheduled(scheduled);
        }
    }

    #[allow(dead_code)]
    pub(crate) fn jump_demo_clock(&mut self, seconds: f64) -> Result<u64, String> {
        let Some(vc) = self.demo_clock.clone() else {
            return Err("demo clock is not active".to_string());
        };
        // While paused, unpause for the jump and its effects, then pause again.
        let _move = vc.allow_move_while_paused();
        let target_ns = vc.jump_seconds(seconds)?;
        // Harness events inside the skipped span do not run.
        self.drop_script_commands_before(target_ns);
        self.send_waiting();
        if let Some(veh) = &self.demo_vehicle {
            veh.advance_time(vc.run_seconds());
        }
        self.run_due_script_commands(target_ns);
        self.run_due_timers();
        self.harness.notify = true;
        self.send_waiting();
        Ok(target_ns)
    }

    #[allow(dead_code)]
    pub(crate) fn fast_forward_demo_clock_to(&mut self, target_ns: u64) -> Result<u64, String> {
        let Some(vc) = self.demo_clock.clone() else {
            return Err("demo clock is not active".to_string());
        };
        // While paused, unpause for the fast forward and its effects, then pause again.
        let _move = vc.allow_move_while_paused();
        vc.begin_fast_forward(target_ns)?;
        let result = (|| {
            let mut previous = None;
            loop {
                // The window closes: no point in going on.
                if self.interrupt.load(Ordering::SeqCst) {
                    break;
                }
                let next_ns = self.next_demo_deadline_ns();
                let before = vc.now_ns();
                let script_before = self.demo_script_len();
                match next_ns {
                    Some(ev_ns) if ev_ns <= target_ns => {
                        self.send_at_the_usual_pace();
                        let _ = vc.skip_to_ns(ev_ns);
                        if let Some(veh) = &self.demo_vehicle {
                            veh.advance_time(vc.run_seconds());
                        }
                        self.run_due_script_commands(ev_ns);
                        self.run_due_timers();
                    }
                    _ => {
                        if vc.now_ns() < target_ns {
                            if next_ns.is_none() {
                                vc.log_scheduling_empty(
                                    "fast forward: no scheduled events before target",
                                );
                            }
                            self.send_waiting();
                            let _ = vc.skip_to_ns(target_ns);
                            if let Some(veh) = &self.demo_vehicle {
                                veh.advance_time(vc.run_seconds());
                            }
                        }
                        break;
                    }
                }
                let after = vc.now_ns();
                let next_after = self.next_demo_deadline_ns();
                let script_after = self.demo_script_len();
                let state = (after, next_after, script_after);
                // Progress is a later run time, a different next event, or a consumed script command.
                if after <= before && script_after >= script_before && previous == Some(state) {
                    return Err(
                        "fast forward made no progress: run time and the next event did not change"
                            .to_string(),
                    );
                }
                previous = Some(state);
            }
            self.run_due_script_commands(vc.now_ns());
            self.send_waiting();
            self.harness.notify = true;
            Ok(())
        })();
        let ended = vc.end_fast_forward();
        result?;
        ended
    }

    pub(crate) fn next_demo_deadline_ns(&self) -> Option<u64> {
        let mut best: Option<u64> = self.next_deadline().and_then(clock::WorkerInstant::demo_ns);
        if let Some(sched_ns) = self.demo_scheduler.next_time_ns() {
            best = Some(best.map_or(sched_ns, |b| b.min(sched_ns)));
        }
        if let (Some(vc), Some(veh)) = (&self.demo_clock, &self.demo_vehicle)
            && let Some(ev_s) = veh.next_event_after(vc.run_seconds())
            && let Ok(ev_ns) = caruspex_demo::secs_to_ns(ev_s)
        {
            best = Some(best.map_or(ev_ns, |b| b.min(ev_ns)));
        }
        if let (Some(vc), Some(replay)) = (&self.demo_clock, &self.demo_replay)
            && let Some(ev_ns) = replay.next_event_after(vc.now_ns())
        {
            best = Some(best.map_or(ev_ns, |b| b.min(ev_ns)));
        }
        best
    }

    // --- Plumbing -----------------------------------------------------------

    fn emit(&self, event: &str, payload: impl Serialize) {
        self.sink
            .emit(event, serde_json::to_value(payload).unwrap_or(Value::Null));
    }
    // The frequent events hand their json! straight to the sink: through
    // `emit` the finished Value would be copied once more by to_value.
    fn log(&self, line: impl Into<String>) {
        self.sink.emit("log_line", json!({ "line": line.into() }));
    }
    fn busy(&self, active: bool) {
        // Nobody asked for the tries to get a connection back, and nothing
        // in the interface has to wait for them.
        if self.coming_back {
            return;
        }
        self.sink.emit("busy", json!({ "active": active }));
    }
    fn failed(&self, error: impl Into<String>) {
        self.emit("failed", json!({ "error": error.into() }));
    }
    /// A connection attempt starts: forget what the last one found out.
    fn begin_connect(&mut self, kind: LinkKind) {
        self.forget_can_link();
        self.forget_kkl_obd();
        self.network_vin.clear();
        self.silent_stick = None;
        self.facts = ConnectFacts {
            kind,
            phone: cfg!(mobile),
            iphone: cfg!(target_os = "ios"),
            ..ConnectFacts::default()
        };
    }
    /// Connecting failed: the error line and the checklist of the
    /// connection assistant, built from what the attempt found out.
    fn connect_failed(&mut self, error: impl Into<String>) {
        if let Some(quiet) = self.quiet.as_mut() {
            *quiet = Some(error.into());
            return;
        }
        // Cancelled by the user: that is no failure.
        if self.interrupted() {
            self.log(l("Verbinden abgebrochen.", "Connecting cancelled."));
            return;
        }
        let help = crate::advice::help_json(&connect_help(&self.facts));
        let link = match self.facts.kind {
            LinkKind::Usb => "serial",
            LinkKind::Bluetooth => "ble",
            LinkKind::Wifi => "tcp",
            LinkKind::Network => "enet",
            LinkKind::Can => "can",
            LinkKind::Replay => "replay",
        };
        let mut failed = json!({ "error": error.into(), "help": help, "link": link });
        if let Some(spec) = self.silent_stick.take() {
            failed["silentStick"] = spec.into();
        }
        self.emit("failed", failed);
    }
    /// A port or interface did not open. Windows reports a port held by
    /// another program with its own sentence (serial.rs).
    fn port_failed(&mut self, error: &str) {
        self.facts.port_opened = Some(false);
        self.facts.port_busy = error.contains(l(
            ": belegt ein anderes Programm den Port?",
            ": is another program using the port?",
        ));
    }
    fn keep_calibration_next_to(&mut self, writes: Option<PathBuf>) {
        // The same folder the commands of the calibration tab use.
        let dir = writes.as_deref().map(crate::calibration::store::folder);
        self.calibration.borrow_mut().keep_in(dir);
    }

    /// Passes live readings and curve hook inputs to the calibration
    /// collectors. This runs with every tick of a measurement: a car without
    /// a curve ends it at once.
    fn collect_calibration(&self, rows: &[LiveRow]) {
        self.collect_calibration_with_curves(rows, &[], &[]);
    }

    fn collect_calibration_with_curves(
        &self,
        rows: &[LiveRow],
        extra_rows: &[LiveRow],
        curve_samples: &[caruspex_record::CurveSample],
    ) {
        let mut calibration = self.calibration.borrow_mut();
        if !calibration.follows(&self.own.car) {
            return;
        }
        let t = rows
            .last()
            .or_else(|| extra_rows.last())
            .map(|r| r.time)
            .unwrap_or_else(clock::sample_seconds);
        calibration.take_tick(rows, extra_rows, curve_samples, t);
    }

    fn emit_live(&self, rows: &[LiveRow]) {
        if rows.is_empty() {
            return;
        }
        self.collect_calibration(rows);
        for row in rows {
            self.sink.live(row);
        }
        self.sink.live_values(rows);
    }
    /// The values of one tick of the live loop. The loop reads every 20 ms,
    /// but nobody reads a display that fast, and every event wakes the whole
    /// browser: the first goes out at once, the next ones together, ten
    /// times a second. No value is lost, each keeps the time it was read
    /// at, and the trip computer gets it right away.
    fn send_polled_with_curves(
        &mut self,
        mut rows: Vec<LiveRow>,
        extra_cal_rows: &[LiveRow],
        curve_samples: &[caruspex_record::CurveSample],
    ) {
        // Read together, so one time for all: a recording puts them in one
        // line.
        if let Some(time) = rows.last().map(|r| r.time) {
            rows.iter_mut().for_each(|r| r.time = time);
        }
        self.feed_fuel_economy(&rows);
        self.collect_calibration_with_curves(&rows, extra_cal_rows, curve_samples);
        for row in &rows {
            self.sink.live(row);
        }
        self.live_waiting.append(&mut rows);
    }
    /// After every tick of the live loop: sends what came in, or keeps it
    /// for the next tick.
    fn end_tick(&mut self) {
        // Held back only when the next tick comes within the gap, so a slow
        // adapter or a long interval never waits for another round.
        let next = self.poll_gap();
        let hold = !self.live_timing
            && self
                .live_sent
                .is_some_and(|sent| sent.elapsed() + next <= LIVE_GAP);
        if hold {
            return;
        }
        self.send_as_fast_as_the_window_can();
    }
    /// Sends what came in, at full speed of the demo clock only now and then.
    fn send_as_fast_as_the_window_can(&mut self) {
        if self.demo_clock.as_ref().is_some_and(|c| !c.is_paced()) {
            self.send_at_the_usual_pace();
        } else {
            self.send_waiting();
        }
    }
    /// Sends what the live loop still holds back.
    fn send_waiting(&mut self) {
        self.sink.send_lines();
        if self.live_waiting.is_empty() {
            return;
        }
        self.sink.live_values(&self.live_waiting);
        self.live_waiting.clear();
        self.live_sent = Some(clock::worker_now());
    }
    fn kkl_message(&self, message: impl Into<String>, is_error: bool) {
        self.emit(
            "kkl_message",
            json!({ "message": message.into(), "isError": is_error }),
        );
    }
    /// A scan or check should end: the user cancelled it, or the adapter it
    /// talks to is gone.
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst) || self.elm.known_lost()
    }

    fn set_elm_log(&mut self) {
        let sink = self.sink.clone();
        self.elm.set_log(Box::new(move |m: &str| {
            sink.emit("log_line", json!({ "line": m }));
        }));
    }

    /// Runs `f` with an Obd2 on the driver, keeping its batch memory.
    fn with_obd<R>(&mut self, f: impl FnOnce(&mut Obd2<'_>) -> R) -> R {
        let refused = std::mem::take(&mut self.batch_refused);
        let mut obd = Obd2::with_batch_memory(&mut self.elm, refused);
        let result = f(&mut obd);
        self.batch_refused = obd.into_batch_memory();
        result
    }

    // --- The loop -------------------------------------------------------------

    fn next_deadline(&self) -> Option<clock::WorkerInstant> {
        [
            &self.poll_timer,
            &self.basic_setting_timer,
            &self.voltage_timer,
            &self.kkl_keep_alive_timer,
            &self.kkl_obd_timer,
            &self.link_timer,
            &self.reconnect_timer,
        ]
        .iter()
        .filter(|t| t.active)
        .filter_map(|t| t.next)
        .min()
    }

    pub fn run(mut self, rx: Receiver<Job>) {
        if let Some(vc) = &self.demo_clock {
            clock::set_demo_clock(Some(vc.clone()));
            clock::install_demo_sleep(true);
            caruspex_link::hardware_guard::block_on_this_thread(true);
        }
        loop {
            let job = if let Some(vc) = self.demo_clock.clone() {
                if vc.is_paused() {
                    match rx.recv() {
                        Ok(job) => Some(job),
                        Err(_) => break,
                    }
                } else {
                    match self.next_demo_deadline_ns() {
                        None => {
                            vc.log_scheduling_empty(
                                "worker idle: no timers, scheduler entries, pack events, or replay events",
                            );
                            match rx.recv() {
                                Ok(job) => Some(job),
                                Err(_) => break,
                            }
                        }
                        Some(deadline_ns) => match rx.try_recv() {
                            Ok(job) => Some(job),
                            Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                            Err(std::sync::mpsc::TryRecvError::Empty) => {
                                match vc.wall_wait_for_idle(deadline_ns) {
                                    None => {
                                        self.send_waiting();
                                        match rx.recv() {
                                            Ok(job) => Some(job),
                                            Err(_) => break,
                                        }
                                    }
                                    // Skipping idle time as fast as it goes is for
                                    // work. With nothing but the checks of the
                                    // connection to do, run time would race on and
                                    // keep a whole core busy.
                                    Some(Duration::ZERO)
                                        if deadline_ns > vc.now_ns() && !self.demo_has_work() =>
                                    {
                                        self.send_waiting();
                                        match rx.recv() {
                                            Ok(job) => Some(job),
                                            Err(_) => break,
                                        }
                                    }
                                    Some(Duration::ZERO) => {
                                        self.send_at_the_usual_pace();
                                        let _ = vc.skip_to_ns(deadline_ns);
                                        if let Some(veh) = &self.demo_vehicle {
                                            veh.advance_time(vc.run_seconds());
                                        }
                                        self.run_due_script_commands(vc.now_ns());
                                        self.harness.notify = true;
                                        None
                                    }
                                    Some(wait) => {
                                        // Sleep until the deadline or a job. A job wakes this wait.
                                        match rx.recv_timeout(wait) {
                                            Ok(job) => Some(job),
                                            Err(RecvTimeoutError::Disconnected) => break,
                                            Err(RecvTimeoutError::Timeout) => {
                                                if vc.now_ns() >= deadline_ns {
                                                    let _ = vc.arrive_at_scheduled_ns(deadline_ns);
                                                    if let Some(veh) = &self.demo_vehicle {
                                                        veh.advance_time(vc.run_seconds());
                                                    }
                                                    self.run_due_script_commands(vc.now_ns());
                                                    None
                                                } else {
                                                    continue;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    }
                }
            } else {
                match self.next_deadline() {
                    None => match rx.recv() {
                        Ok(job) => Some(job),
                        Err(_) => break,
                    },
                    Some(deadline) => {
                        let wait = deadline.saturating_duration_since(clock::worker_now());
                        match rx.recv_timeout(wait) {
                            Ok(job) => Some(job),
                            Err(RecvTimeoutError::Timeout) => None,
                            Err(RecvTimeoutError::Disconnected) => break,
                        }
                    }
                }
            };
            #[cfg(mobile)]
            if job.as_ref().is_some_and(Job::measures_long) {
                self.keep_screen_on(true);
            }
            let _work_guard = self.demo_clock.as_ref().map(|c| c.enter_app_work());
            match job {
                Some(Job::Shutdown) => {
                    self.calibration.borrow_mut().finish();
                    break;
                }
                #[cfg(desktop)]
                Some(job @ Job::AskedByAi(_)) => self.handle(job),
                Some(job) => {
                    #[cfg(desktop)]
                    self.along.working(job.goes_before_ai());
                    self.handle(job);
                    #[cfg(desktop)]
                    self.along.working(false);
                }
                None => {
                    self.guarded(Self::run_due_timers);
                }
            }
            self.finish_real_processing();
            self.publish_demo_clock_view();
            self.notify_demo_clock_if_changed();
            #[cfg(mobile)]
            self.keep_screen_on(self.measuring());
        }
        self.shutdown();
    }

    /// Something reads the car, or a script goes on.
    fn demo_has_work(&self) -> bool {
        self.poll_timer.active
            || self.basic_setting_timer.active
            || self.voltage_timer.active
            || self.reconnect_timer.active
            || self.demo_scheduler.next_time_ns().is_some()
    }

    /// Sends the values like in real time, ten times a second, also when run
    /// time goes faster. The window cannot take them any faster, and what it
    /// has not taken yet piles up in memory.
    fn send_at_the_usual_pace(&mut self) {
        let since = self.demo_sent.map_or(LIVE_GAP, |sent| sent.elapsed());
        if since < LIVE_GAP {
            if self.live_waiting.len() < DEMO_MOST_ROWS {
                return;
            }
            std::thread::sleep(LIVE_GAP - since);
        }
        self.demo_sent = Some(std::time::Instant::now());
        self.send_waiting();
    }

    /// After a round of a check that lasts a while in run time. Without a
    /// simulated answer time a round takes none, and the check would never
    /// end.
    fn demo_round_over(&self, began: clock::WorkerInstant) {
        let Some(vc) = &self.demo_clock else {
            return;
        };
        if vc.is_paused() {
            std::thread::sleep(Duration::from_millis(20));
        } else if clock::worker_now() <= began {
            let _ = vc.advance_by_ns(DEMO_ROUND_NS);
            if let Some(veh) = &self.demo_vehicle {
                veh.advance_time(vc.run_seconds());
            }
        }
    }

    /// Values come in one after another: live values, driving mode, own
    /// values, basic settings.
    #[cfg(any(mobile, test))]
    fn measuring(&self) -> bool {
        (self.page_live && self.poll_timer.active && !self.car_is_quiet())
            || self.basic_setting_timer.active
    }

    /// The phone's screen stays on while something is measured. Only a
    /// change goes over to the system.
    #[cfg(mobile)]
    fn keep_screen_on(&mut self, on: bool) {
        if self.screen_kept_on != on {
            self.screen_kept_on = on;
            #[cfg(target_os = "android")]
            crate::android::keep_screen_on(on);
            #[cfg(target_os = "ios")]
            crate::ios::keep_screen_on(on);
        }
    }

    /// The reasons the Android foreground service keeps the app running.
    /// The service stays up while any of them is active; a later feature
    /// adds its own reason here.
    #[cfg(any(target_os = "android", test))]
    pub(super) fn background_reasons(&self) -> Vec<BackgroundReason> {
        let mut reasons = Vec::new();
        if !self.obd_ready || self.truck_connected() {
            return reasons;
        }
        if self.has_cal_poll() && self.calibration.borrow().collecting() {
            reasons.push(BackgroundReason::Calibration);
        }
        if self.trip_running {
            reasons.push(BackgroundReason::TripComputer);
        }
        reasons
    }

    /// Whether the Android foreground service should run: the setting "Keep
    /// running in the background" is on and at least one reason is active.
    #[cfg(any(target_os = "android", test))]
    pub(super) fn background_service_wanted(&self) -> bool {
        self.settings.keep_running_in_background && !self.background_reasons().is_empty()
    }

    pub(super) fn sync_background_service(&mut self) {
        #[cfg(target_os = "android")]
        {
            let want = self.background_service_wanted();
            if want == self.background_service {
                return;
            }
            if want {
                if !self.foreground {
                    // Android 12+ restricts starting a foreground service from
                    // the background; set_foreground(true) retries when the app
                    // returns to the screen.
                    return;
                }
                self.background_service = crate::android::set_background_service(true);
            } else {
                crate::android::set_background_service(false);
                self.background_service = false;
            }
        }
    }

    fn shutdown(&mut self) {
        self.save_car_recent();
        self.cancel.store(true, Ordering::SeqCst);
        // What was in flight has ended; the adapter still gets its close.
        self.interrupt.store(false, Ordering::SeqCst);
        self.cal_poll_pids.clear();
        self.cal_poll_custom.clear();
        self.trip_running = false;
        self.fuel_totals.integrator.trip_running = false;
        self.end_below_empty(true);
        self.fuel_totals.integrator.on_disconnect();
        self.save_fuel_totals();
        self.trip_poll_pids.clear();
        self.sync_background_service();
        self.stop_live();
        self.elm.disconnect();
        if let Some(mut kwp) = self.kwp.take() {
            kwp.disconnect();
        }
    }

    /// Runs every timer whose time has come (one tick each).
    pub fn run_due_timers(&mut self) {
        if self.demo_clock.is_none() {
            // Without the demo clock, check each timer again just before it runs,
            // in the same order as before the demo clock.
            let now = clock::worker_now();
            if self.poll_timer.due(now) {
                self.poll_tick();
                self.poll_timer.rearm_after(now, self.poll_gap());
            }
            if self.basic_setting_timer.due(now) {
                self.basic_setting_tick();
                self.basic_setting_timer.rearm();
            }
            if self.voltage_timer.due(now) {
                self.voltage_tick();
                self.voltage_timer.rearm();
            }
            if self.kkl_keep_alive_timer.due(now) {
                self.kkl_keep_alive_tick();
                self.kkl_keep_alive_timer.rearm();
            }
            if self.kkl_obd_timer.due(now) {
                self.kkl_obd_tick();
                self.kkl_obd_timer.rearm();
            }
            if self.link_timer.due(now) {
                self.link_tick();
                self.link_timer.rearm();
            }
            if self.reconnect_timer.due(now) {
                self.reconnect_tick();
            }
            self.check_link();
            return;
        }
        if let Some(vc) = &self.demo_clock
            && let Some(veh) = &self.demo_vehicle
        {
            veh.advance_time(vc.run_seconds());
        }
        let now = clock::worker_now();
        let mut due_list: Vec<(clock::WorkerInstant, u8)> = Vec::new();
        if self.poll_timer.due(now)
            && let Some(d) = self.poll_timer.next
        {
            due_list.push((d, 0));
        }
        if self.basic_setting_timer.due(now)
            && let Some(d) = self.basic_setting_timer.next
        {
            due_list.push((d, 1));
        }
        if self.voltage_timer.due(now)
            && let Some(d) = self.voltage_timer.next
        {
            due_list.push((d, 2));
        }
        if self.kkl_keep_alive_timer.due(now)
            && let Some(d) = self.kkl_keep_alive_timer.next
        {
            due_list.push((d, 3));
        }
        if self.kkl_obd_timer.due(now)
            && let Some(d) = self.kkl_obd_timer.next
        {
            due_list.push((d, 6));
        }
        if self.link_timer.due(now)
            && let Some(d) = self.link_timer.next
        {
            due_list.push((d, 4));
        }
        if self.reconnect_timer.due(now)
            && let Some(d) = self.reconnect_timer.next
        {
            due_list.push((d, 5));
        }
        due_list.sort();
        for (_, kind) in due_list {
            match kind {
                0 => {
                    self.poll_tick();
                    self.poll_timer.rearm_after(now, self.poll_gap());
                }
                1 => {
                    self.basic_setting_tick();
                    self.basic_setting_timer.rearm();
                }
                2 => {
                    self.voltage_tick();
                    self.voltage_timer.rearm();
                }
                3 => {
                    self.kkl_keep_alive_tick();
                    self.kkl_keep_alive_timer.rearm();
                }
                4 => {
                    self.link_tick();
                    self.link_timer.rearm();
                }
                5 => {
                    self.reconnect_tick();
                }
                6 => {
                    self.kkl_obd_tick();
                    self.kkl_obd_timer.rearm();
                }
                _ => {}
            }
            if kind != 0 {
                self.charge_app_processing(caruspex_demo::CostKind::HandleTimer);
                self.begin_real_processing(caruspex_demo::CostKind::HandleTimer);
            }
        }
        self.check_link();
    }

    pub fn handle(&mut self, job: Job) {
        // A scan page waits for the end of its scan; after a panic that
        // end has to come from here.
        let finished = scan_finished_event(&job);
        let name = job.name();
        if let Some(name) = name {
            self.sink.work(name, true);
        }
        let ran = self.guarded(|worker| {
            if job.opens_something() || matches!(job, Job::Close | Job::Shutdown) {
                worker.forget_reconnect();
            }
            worker.send_waiting();
            if job.uses_the_kkl_cable() {
                worker.lend_kkl_cable();
            }
            worker.carry_out(job);
            worker.resume_calibration_poll();
            worker.check_link();
        });
        if let Some(name) = name {
            self.sink.work(name, false);
        }
        if !ran && let Some((event, payload)) = finished {
            self.sink.emit(event, payload);
        }
    }

    /// Runs one job or timer round. A panic in it (a decoder that trips
    /// over a reply nobody expected) ends that job only: without this the
    /// worker thread would be gone, the interface would stay busy and
    /// every later click would be dropped without a word. False after a
    /// panic.
    fn guarded(&mut self, work: impl FnOnce(&mut Self)) -> bool {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(self)));
        if run.is_err() {
            self.recover_from_panic();
        }
        run.is_ok()
    }

    /// After a panic: the drivers may be half way through an exchange, so
    /// they are dropped without another word to the adapter (that word could
    /// trip over the same reply). The crash report comes from the panic hook.
    fn recover_from_panic(&mut self) {
        let mut elm = Elm327::new();
        elm.set_interrupt(self.interrupt.clone());
        let old_elm = std::mem::replace(&mut self.elm, elm);
        // Over CAN the end of the connection closes it below.
        let kkl_was_open = self.kwp.is_some() && !self.kkl_on_can;
        let kwp = self.kwp.take();
        let truck = self.truck.take();
        // Some links say goodbye to the car when dropped; a second panic
        // there is caught as well.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            drop(kwp);
            drop(truck);
            drop(old_elm);
        }));
        self.set_elm_log();
        self.apply_settings(self.settings.clone());
        self.abandon_try();
        self.interrupt.store(false, Ordering::SeqCst);
        self.cancel.store(false, Ordering::SeqCst);
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.end_connection())).is_err()
        {
            self.can_link = None;
            self.obd_ready = false;
        }
        if kkl_was_open {
            // The pages of the K-line only listen to this.
            self.close_kkl();
        }
        self.busy(false);
        self.emit("closed", json!({}));
    }

    fn carry_out(&mut self, job: Job) {
        self.make_way(&job);
        match job {
            Job::OpenSerial {
                device,
                baud,
                protocol_order,
            } => self.open_serial(&device, baud, &protocol_order),
            Job::OpenTcp {
                host,
                port,
                protocol_order,
            } => self.open_tcp(&host, port, &protocol_order),
            Job::OpenDemo => self.open_demo(),
            Job::WriteState => self.write_state(),
            Job::WriteDemoEngine(off) => self.write_demo_engine(off),
            Job::WritePrepare(operation) => self.write_prepare(&operation),
            Job::WriteUndo(record) => self.write_undo(record),
            Job::WriteConfirm(number) => self.write_confirm(number),
            Job::OpenEnet { host } => self.open_enet(&host),
            Job::OpenCan { spec } => self.open_can(&spec),
            Job::OpenKklObd { device } => self.open_kkl_obd(&device),
            Job::RefuseCan => self.refuse_can(),
            Job::ScanBle { milliseconds } => self.scan_ble(milliseconds),
            Job::OpenBle {
                id,
                name,
                kinds,
                confirmed,
                protocol_order,
            } => self.open_ble(&id, &name, kinds, confirmed, &protocol_order),
            Job::OpenReplay {
                path,
                real_time,
                protocol_order,
            } => self.open_replay(&path, real_time, &protocol_order),
            Job::OpenRemembered { route, then } => self.open_remembered(route, *then),
            Job::OpenTransport {
                transport,
                protocol_order,
            } => {
                self.route = ConnectRoute {
                    kind: "transport".into(),
                    ..ConnectRoute::default()
                };
                self.busy(true);
                self.set_elm_log();
                self.begin_connect(LinkKind::Usb);
                let ok = self.finish_connect(transport, &protocol_order, true);
                self.busy(false);
                if ok {
                    self.settle_writes();
                    self.refresh_status_and_faults();
                }
            }
            Job::SetForeground(on) => self.set_foreground(on),
            Job::Close => {
                // WorkerHandle::close cut short what ran before; the close
                // itself talks to the adapter normally again.
                self.interrupt.store(false, Ordering::SeqCst);
                self.cancel.store(false, Ordering::SeqCst);
                // Disconnecting ends the trip, as on its page. After a lost
                // link, which does not come through here, it goes on.
                self.trip_running = false;
                self.fuel_totals.integrator.trip_running = false;
                self.calibration.borrow_mut().finish();
                self.close_adapter();
            }
            Job::StartRecording(path) => self.start_recording(&path),
            Job::StopRecording => self.stop_recording(),
            Job::StartRawLog(raw) => self.start_raw_log(raw),
            Job::StopRawLog => self.stop_raw_log(),
            Job::CheckStanding => self.check_standing(),
            Job::CheckValues => self.check_values(),
            Job::ReadFaults => self.refresh_status_and_faults(),
            Job::ClearFaults => self.clear_faults(),
            Job::ReadDetails => self.read_details(),
            Job::LiveRun(run) => self.live_run = run,
            Job::StartLive(pids) => {
                self.watch.allowed = true;
                self.live_timing = false;
                self.start_live(pids);
            }
            Job::StartTiming(pids) => {
                self.watch.allowed = false;
                self.live_timing = true;
                self.fuel_totals.integrator.on_exclusive_scan();
                self.equation_state.mark_gap_all();
                self.start_live(pids);
            }
            Job::StopLive => self.stop_page_live(),
            Job::SendRaw(command) => self.send_raw(&command),
            Job::ReadMonitors => self.read_monitors(),
            Job::ReadLifetime => self.read_lifetime(),
            Job::CheckRepairs(codes) => self.check_repairs(&codes),
            Job::HealthCheck(seconds) => self.run_health_check(seconds),
            Job::PickedModel { vin, model } => self.pick_model(vin, model),
            Job::GarageSnapshot { cars } => self.garage_snapshot = cars,
            Job::UsedCarCheck(papers_vin) => self.run_used_car_check(&papers_vin),
            Job::ProbeAdapter => self.probe_adapter(),
            Job::BruteForceClear(attempts) => self.brute_force_clear(attempts),
            Job::StartVoltagePoll(ms) => self.start_voltage_poll(ms),
            Job::StopVoltagePoll => {
                self.voltage_timer.stop();
                self.sync_calibration_poll();
            }
            Job::ReadCustom(keys) => self.read_custom(&keys),
            Job::ReadCarValues(keys) => self.read_car_values(&keys),
            // The window sends this after every start, also after StartTiming:
            // it must not end the timing.
            Job::StartCustomPoll(keys) => self.start_custom_poll(keys),
            Job::ImportCustomCsv(path) => self.import_custom_csv(&path),
            Job::CustomPidsRemoved => self.note_fuel_economy_plan(),
            Job::SetOwnValues(own) => self.set_own_values(own),
            Job::DetectFuelSource {
                car_id,
                brand,
                model,
                year,
                year_from,
                year_to,
                family,
            } => self.detect_fuel_source(car_id, brand, model, year, year_from, year_to, family),
            Job::ScanUds(scan) => self.scan_uds(&scan),
            Job::AskLeftOutUnit(request) => self.ask_left_out_unit(request),
            Job::ClearUdsEcu {
                request,
                response,
                extended29,
                bus,
                name,
            } => self.clear_uds_ecu(request, response, extended29, &bus, &name),
            Job::OpenKkl {
                device,
                ecu_address,
            } => self.open_kkl(&device, ecu_address),
            Job::CloseKkl => self.close_kkl(),
            Job::StartBasicSetting(group) => self.start_basic_setting(group),
            Job::WatchGroup(group) => self.watch_group(group),
            Job::StopBasicSetting => self.stop_basic_setting(),
            Job::ScanAllEcus {
                device,
                clear_attempts,
            } => self.scan_all_ecus(&device, clear_attempts),
            Job::ReadAdaptation(channel) => self.read_adaptation_channel(channel),
            Job::ActuatorTest => self.run_actuator_test(),
            Job::KklCableCheck(device) => self.kkl_cable_check(&device),
            Job::KklFirstTest(device) => self.kkl_first_test(&device),
            Job::ScanBmw { device, clear, all } => self.scan_bmw(&device, clear, all),
            Job::ClearBmwUnit {
                device,
                address,
                protocol,
            } => self.clear_bmw_unit(&device, address, &protocol),
            Job::ApplySettings(values) => self.apply_settings(values),
            Job::SetTruck(rate) => self.truck_request = rate,
            Job::SyncCalibration => self.sync_calibration_poll(),
            Job::SetTripRunning(on) => {
                self.trip_running = on;
                self.ensure_fuel_totals_loaded();
                self.fuel_totals.integrator.trip_running = on;
                self.sync_calibration_poll();
            }
            Job::SetFuelPrice {
                per_litre,
                from_now,
            } => {
                self.ensure_fuel_totals_loaded();
                self.fuel_totals.integrator.set_price(per_litre, from_now);
            }
            Job::GarageCars(ids) => self.set_garage_cars(ids),
            Job::SaveStatisticsReset => self.forget_saved_statistics(),
            Job::ResetFuelTotals { scope, car } => {
                self.reset_fuel_totals(scope, car.as_deref());
            }
            #[cfg(desktop)]
            Job::AskedByAi(ask) => self.answer_ai(&ask),
            Job::Shutdown => self.shutdown(),
            Job::DemoClock(request) => self.carry_demo_clock_request(request),
        }
    }

    /// Applies the settings. Called at startup and after every change; also
    /// takes effect during a running measurement.
    pub fn apply_settings(&mut self, values: AppSettings) {
        self.settings = values;
        if !self.settings.watch_faults {
            let unread = self.watch.switched_off();
            if unread {
                self.emit("fault_watch", json!({ "read": true }));
            }
        }
        // Update running timers right away, otherwise a change would only
        // take effect after the next connection.
        self.poll_timer
            .set_interval(self.settings.poll_interval_ms.max(0) as u64);
        self.basic_setting_timer
            .set_interval(self.settings.basic_setting_interval_ms.max(0) as u64);

        self.elm
            .set_timeout_scale(f64::from(self.settings.timeout_percent) / 100.0);
        self.elm
            .set_adaptive_timing(match self.settings.adaptive_timing {
                2 => AdaptiveTiming::Aggressive,
                1 => AdaptiveTiming::Auto,
                _ => AdaptiveTiming::Standard,
            });
        self.elm.set_verbose(self.settings.log_raw);
        self.apply_session_setting();
        self.sync_background_service();
    }

    #[cfg(test)]
    pub fn live_running(&self) -> bool {
        self.page_live
    }
}

#[cfg(test)]
mod demo_clock_tests;
pub(crate) mod demo_harness;
#[cfg(test)]
mod demo_harness_tests;
#[cfg(test)]
mod lent_tests;
#[cfg(test)]
mod no_can_tests;
#[cfg(test)]
mod own_values_tests;
#[cfg(test)]
mod reconnect_tests;
#[cfg(test)]
mod silence_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod uds_ford_tests;
#[cfg(test)]
mod uds_gm_tests;
#[cfg(test)]
mod uds_saab_tests;
#[cfg(test)]
mod uds_volvo_tests;
#[cfg(test)]
mod write_tests;

/// The event that ends a scan page's run, as a cancelled scan sends it.
fn scan_finished_event(job: &Job) -> Option<(&'static str, Value)> {
    let counts = |extra: Option<(&str, &str)>| {
        let mut payload = json!({ "present": 0, "withFaults": 0, "cancelled": true });
        if let Some((key, text)) = extra {
            payload[key] = json!(text);
        }
        payload
    };
    match job {
        Job::ScanAllEcus { device, .. } if device == KKL_CONNECTION => {
            Some(("uds_scan_finished", counts(Some(("note", "")))))
        }
        Job::ScanAllEcus { .. } => Some(("scan_finished", counts(Some(("error", ""))))),
        Job::ScanUds(_) => Some(("uds_scan_finished", counts(Some(("note", ""))))),
        Job::ScanBmw { .. } => Some(("bmw_scan_finished", counts(Some(("error", ""))))),
        Job::ReadCarValues(_) => Some(("car_values_finished", json!({ "cancelled": true }))),
        Job::ScanBle { .. } => Some(("ble_scan_finished", json!({ "devices": [], "error": "" }))),
        _ => None,
    }
}

struct DemoCheckGuard(Option<caruspex_demo::DemoRunClock>);

impl Drop for DemoCheckGuard {
    fn drop(&mut self) {
        if let Some(clock) = &self.0 {
            clock.end_check();
        }
    }
}
