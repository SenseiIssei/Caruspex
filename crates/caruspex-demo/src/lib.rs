//! Demo vehicle: a simulated ELM327 with a simulated car behind it.
//!
//! [`DemoTransport`] plugs into the ELM327 driver like a serial port or a
//! Wi-Fi dongle, but everything happens in-process. It plays the adapter
//! character by character the way a real one talks: echo until ATE0, the '>'
//! prompt, "SEARCHING..." on automatic protocol search, "NO DATA", "?" for
//! unknown commands, and CAN frames with ISO-TP multi-frame responses, with
//! or without headers.
//!
//! Behind the adapter sits a fictional modern petrol car on CAN (11 bit,
//! 500 kbaud) with two control units: engine (answers on 7E8) and automatic
//! transmission (7E9). Its state is a pure function of the elapsed time since
//! "ignition on": the engine starts cold after a few seconds, the car drives a
//! round through town, country road, motorway and a traffic jam, is parked for
//! a moment and starts again. A pack says what is wrong with the car
//! (`condition`), and the measured values follow it. Fault codes,
//! freeze frame, readiness, on-board monitoring and identification behave
//! consistently, including clearing with mode 04.
//!
//! Addressed physically (ATSH, ATCRA) the car also speaks UDS (ISO 14229):
//! tester present, identification (22 F187 ...), fault memory (19 02) and
//! clearing (14 FF FF FF). Besides engine (7E0) and gearbox (7E1) four units
//! answer only this way: ABS 760, airbag 737, instrument cluster 720 and
//! climate 744, each on request + 8. The engine also has a few maker values
//! under service 22 (oil level, oil temperature, starts, a multi-frame block),
//! and the instrument cluster and the ABS keep the odometer, all read by the
//! demo pack of the custom values (data/pids/caruspex-demo.csv). Like a
//! diesel engine of the Volkswagen group it keeps two particulate filter
//! values (22 114E, 22 1156) that it gives out only in the extended
//! diagnostic session (10 03), which it leaves by itself five seconds after
//! the last request (the S3 timer of ISO 14229).
//!
//! Two more units sit on buses an ELM327 cannot reach: a body control unit
//! on the medium speed CAN (726, answers on 72E) and one on the single wire
//! CAN (241, answers on 641). Only the OBDLink profiles with those
//! transceivers get there, after switching with STP. The STN profiles also
//! know the batched commands (STBC), the monitor commands with a count (STMA
//! n, STM n) and the filter commands of the OBDLink manual.
//!
//! With [`DemoVehicle::Truck`] a truck sits behind the adapter instead: five
//! control units on an SAE J1939 bus (see [`truck`]), heard in protocol A
//! (`ATSPA`) with headers on and CAN auto formatting off.
//!
//! [`bmw`] has two BMWs of the E series behind a simulated K-line cable
//! (an E46 with DS2, an E60 with KWP2000 in BMW style), for the K-line
//! protocols that do not go through an ELM327.
//!
//! [`a2`] has an Audi A2 behind a KKL cable at the level of the bare line
//! (break edges and byte times), with one fault at a time, for the first
//! test of a KKL cable on the car.
//!
//! [`service`] is an invented control unit with a value that can be written,
//! the only thing Caruspex writes anywhere.
//!
//! For tests the clock can be injected (see [`DemoClock`]) and the answer
//! delay switched off, so every response is deterministic.

#![forbid(unsafe_code)]

pub mod a2;
mod adapter;
pub mod bmw;
mod codec;
pub mod cost_recorder;
pub mod demo_script;
pub mod pack;
mod route;
pub mod run_clock;
pub mod scheduler;
mod serial_sim;
pub mod service;
mod session;
mod sim;
pub mod truck;
mod unplugged;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use caruspex_i18n::l;
use caruspex_link::Transport;

use adapter::Impl;
pub use pack::{
    DemoSeed, LoadedPack, PackErrors, PackProblem, VehiclePack, builtin, builtin_packs,
    resolve_seed,
};
pub use run_clock::{
    AppProcessing, ComputationOutcome, CostKind, CostProfile, DemoClockSnapshot, DemoRunClock,
    DemoTiming, IdleMode, Pacing, Preset, SimLatency, ms_to_ns, secs_to_ns,
};
pub use scheduler::{
    ClockMoveKind, DemoScheduler, EventSource, ScheduleLog, ScheduleLogEntry, ScheduledEvent,
    WorkerTimerKind,
};
pub use serial_sim::{LineCounts, LineStats, LineTiming, SimulatedSerial};
pub use service::DemoService;
pub use session::PackSession;
pub use unplugged::Unplugged;

/// Which adapter the demo pretends to be. The default is the most common one
/// in the wild: a clone that reports "v1.5", a version the original
/// manufacturer never released. The others exist mainly so the adapter probe
/// can be tested against every verdict it knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DemoAdapter {
    /// "ELM327 v1.5", command set of v1.4
    #[default]
    CloneV15,
    /// behaves like a real ELM327 v1.4b
    GenuineV14b,
    /// claims v2.1, command set of v1.4
    CloneV21,
    /// claims v2.1 and answers "OK" even to commands it does not know
    CloneOkToAll,
    /// STN chip (OBDLink SX), ELM327 v1.4b compatible plus ST commands,
    /// older firmware without batched commands
    ObdLinkStn,
    /// OBDLink EX (STN2232): ST commands with batched commands and the
    /// medium speed CAN
    ObdLinkEx,
    /// OBDLink MX+ (STN2256): like the EX, plus the single wire CAN
    ObdLinkMxPlus,
}

/// What sits behind the demo adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DemoVehicle {
    /// The petrol car on CAN 11/500 with OBD and UDS.
    #[default]
    Car,
    /// The truck on SAE J1939 at 250 kbit/s.
    Truck,
}

/// A source of "seconds since ignition on".
pub type ClockFn = Arc<dyn Fn() -> f64 + Send + Sync>;

/// A clock the test (or the UI) moves by hand. Clones share the same time.
#[derive(Clone, Debug)]
pub struct DemoClock(Arc<AtomicU64>);

impl DemoClock {
    pub fn new(start: f64) -> Self {
        DemoClock(Arc::new(AtomicU64::new(start.to_bits())))
    }

    pub fn get(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::SeqCst))
    }

    pub fn set(&self, seconds: f64) {
        self.0.store(seconds.to_bits(), Ordering::SeqCst);
    }

    pub fn advance(&self, seconds: f64) {
        self.set(self.get() + seconds);
    }

    /// The function to put into [`DemoOptions::clock`].
    pub fn source(&self) -> ClockFn {
        let clock = self.clone();
        Arc::new(move || clock.get())
    }
}

#[derive(Clone)]
pub struct DemoOptions {
    pub adapter: DemoAdapter,

    /// Seconds since "ignition on". `None`: real time since construction.
    /// Tests pass a [`DemoClock::source`] they advance themselves.
    pub clock: Option<ClockFn>,

    /// Scales the simulated answer delays (a few milliseconds per request).
    /// 0 answers at once, which keeps tests fast and deterministic.
    pub latency_scale: f64,

    /// Seconds after ignition on at which the engine is started.
    pub engine_start_seconds: f64,

    /// Whether the transmission control unit (7E9) is present.
    pub transmission_ecu: bool,

    /// What one command line costs on the way to the adapter and back,
    /// in milliseconds: next to nothing over USB, tens of milliseconds over
    /// Bluetooth. Only counted in [`DemoTransport::adapter_ms`], never waited.
    pub round_trip_ms: f64,

    /// The car (default) or the truck.
    pub vehicle: DemoVehicle,

    /// The truck's dashboard shows 200 000 km less than engine and
    /// tachograph (see the `odometer_mismatch` variant of the demo truck pack).
    pub truck_odometer_mismatch: bool,

    /// The engine control unit refuses the extended diagnostic session
    /// (10 03) with "conditions not correct" (7F 10 22), as a real one may
    /// while driving.
    pub refuse_extended_session: bool,

    /// The invented control unit that can be written, and the switches for
    /// engine and battery. A caller that keeps a clone finds the value again
    /// after a new connection.
    pub service: DemoService,

    /// The vehicle pack behind the adapter. `None`: the shipped pack of the chosen vehicle
    /// (demo-car or demo-truck).
    pub pack: Option<std::sync::Arc<VehiclePack>>,

    /// Named pack variants to apply when loading `pack`.
    pub variants: Vec<String>,

    /// Overrides the pack seed. `None`: the pack setting or its default.
    pub seed: Option<DemoSeed>,

    /// The bit rate of the car on pins 3 and 11 in kbit/s, where an OBDLink
    /// also hears messages of the car then. `None`: 125, and nobody speaks
    /// there unasked.
    pub second_pair_kbit: Option<u32>,

    /// The switch HS/MS some ELM327 adapters have: true puts the adapter on
    /// pins 3 and 11. A caller that keeps a clone turns it. `None`: no switch.
    pub hand_switch: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,

    /// Keeps the pack run between connections, so a connection after a pack
    /// disconnect continues the run. `None`: every connection starts at 0.
    pub session: Option<PackSession>,

    /// Shared virtual clock for `--demo-clock` runs. When set, real-time
    /// hold-back is dropped and simulated latency follows the clock's timing
    /// settings.
    pub virtual_clock: Option<DemoRunClock>,
}

impl Default for DemoOptions {
    fn default() -> Self {
        DemoOptions {
            adapter: DemoAdapter::CloneV15,
            clock: None,
            latency_scale: 1.0,
            engine_start_seconds: 4.0,
            transmission_ecu: true,
            round_trip_ms: 0.0,
            vehicle: DemoVehicle::Car,
            truck_odometer_mismatch: false,
            refuse_extended_session: false,
            service: DemoService::default(),
            pack: None,
            variants: Vec::new(),
            seed: None,
            second_pair_kbit: None,
            hand_switch: None,
            session: None,
            virtual_clock: None,
        }
    }
}

impl DemoOptions {
    /// Options driven by a hand-moved clock, without answer delays.
    pub fn with_clock(clock: &DemoClock) -> Self {
        DemoOptions {
            clock: Some(clock.source()),
            latency_scale: 0.0,
            ..DemoOptions::default()
        }
    }
}

/// Reads the simulated adapter time of a [`DemoTransport`] from outside.
#[derive(Clone, Debug)]
pub struct DemoAdapterClock(Arc<AtomicU64>);

impl DemoAdapterClock {
    /// Milliseconds, as [`DemoTransport::adapter_ms`].
    pub fn ms(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::SeqCst))
    }
}

pub(crate) struct Chunk {
    pub ready_at: Instant,
    pub text: Vec<u8>,
}

pub struct DemoTransport {
    d: Impl,
    pending_delivery_ns: Option<u64>,
    pending_latency_ms: f64,
    explicit_latencies_ms: VecDeque<f64>,
}

impl DemoTransport {
    pub fn new(options: DemoOptions) -> Self {
        let mut d = Impl::new(options);
        // Power-on greeting; the ELM327 driver clears it away like a real one.
        let greeting = format!("{}\r\r>", d.profile.version);
        d.emit(greeting.into_bytes(), 0.0);
        DemoTransport {
            d,
            pending_delivery_ns: None,
            pending_latency_ms: 0.0,
            explicit_latencies_ms: VecDeque::new(),
        }
    }

    /// The vehicle identification number of the demo car (17 characters,
    /// valid check digit, fictional manufacturer code).
    pub fn vin() -> &'static str {
        adapter::VIN
    }

    /// The VIN of the demo truck ([`DemoVehicle::Truck`]).
    pub fn truck_vin() -> &'static str {
        truck::TRUCK_VIN
    }

    /// The simulated time the adapter has spent so far, in milliseconds:
    /// for every command line the round trip ([`DemoOptions::round_trip_ms`])
    /// plus the unscaled answer delay. Independent of the real clock and of
    /// `latency_scale`, so tests can compare two ways of asking exactly.
    pub fn adapter_ms(&self) -> f64 {
        self.adapter_clock().ms()
    }

    /// Handle on [`DemoTransport::adapter_ms`] that stays readable after the
    /// transport went into a driver.
    pub fn adapter_clock(&self) -> DemoAdapterClock {
        DemoAdapterClock(self.d.adapter_clock.clone())
    }
}

impl DemoTransport {
    /// The seed resolved for this pack session, if a pack is loaded.
    pub fn resolved_seed(&self) -> Option<u64> {
        self.d.resolved_seed()
    }

    /// Whether the caller chose a vehicle pack (`DemoOptions::pack`).
    /// Without one the demo runs the shipped pack of the demo car or truck.
    pub fn pack_chosen(&self) -> bool {
        self.d.pack_chosen()
    }

    /// Why the seed could not be resolved, when CARUSPEX_DEMO_SEED is invalid.
    /// A caller that starts a demo session reports this and does not use the
    /// transport.
    pub fn seed_error(&self) -> Option<&str> {
        self.d.seed_error()
    }

    /// Ground truth of the loaded pack's fuel schedule, if it has one.
    /// Kept separate from the OBD bus so only evaluation/animation code sees it.
    pub fn fuel_schedule_truth(&self) -> Option<pack::schedule::ScheduleGroundTruth> {
        self.d.pack.as_ref()?.fuel_schedule_truth()
    }

    /// Start time of the next scheduled drive strictly after `t`, if the
    /// loaded pack has a fuel schedule.
    pub fn next_drive_start_after(&self, t: f64) -> Option<f64> {
        self.d.pack.as_ref()?.next_drive_start_after(t)
    }

    pub fn round_trip_ms(&self) -> f64 {
        self.d.round_trip_ms()
    }

    pub fn next_event_after(&self, t: f64) -> Option<f64> {
        self.d.next_event_after(t)
    }

    pub fn advance_time(&mut self, t: f64) {
        self.d.advance_time(t);
    }

    pub fn request_count(&self) -> u64 {
        self.d.request_count()
    }

    pub fn ground_truth(&mut self, t: f64) -> std::collections::BTreeMap<String, f64> {
        self.d.ground_truth(t)
    }

    pub fn set_signal_override(&mut self, signal: String, value: f64) {
        self.d.set_signal_override(signal, value);
    }

    /// Whether `set_signal_override` can change signals: only for a vehicle pack.
    pub fn accepts_signal_overrides(&self) -> bool {
        self.d.pack.is_some()
    }

    pub fn prepare_reconnect(&mut self) {
        self.pending_delivery_ns = None;
        self.pending_latency_ms = 0.0;
        self.d.prepare_reconnect();
    }

    pub fn push_explicit_latency_ms(&mut self, ms: f64) -> Result<(), String> {
        if !ms.is_finite() || ms < 0.0 {
            return Err(format!("invalid explicit latency {ms} ms"));
        }
        self.explicit_latencies_ms.push_back(ms);
        Ok(())
    }

    pub fn push_explicit_timestamp_s(&mut self, target_s: f64) -> Result<(), String> {
        if !target_s.is_finite() || target_s < 0.0 {
            return Err(format!("invalid explicit timestamp {target_s} s"));
        }
        let now_s = self.d.now();
        if target_s < now_s {
            return Err(format!(
                "explicit timestamp {target_s} s is earlier than current run time {now_s} s"
            ));
        }
        self.explicit_latencies_ms
            .push_back((target_s - now_s) * 1000.0);
        Ok(())
    }

    /// Why the pack could not be set up: a name in
    /// [`DemoOptions::variants`] that the pack does not define, or an invalid
    /// CARUSPEX_DEMO_SEED (see [`DemoTransport::seed_error`]). A caller that
    /// starts a demo session reports this and does not use the transport.
    pub fn pack_error(&self) -> Option<&str> {
        self.d.pack_error()
    }
}

impl Default for DemoTransport {
    fn default() -> Self {
        DemoTransport::new(DemoOptions::default())
    }
}

impl Transport for DemoTransport {
    fn is_demo_car(&self) -> bool {
        // Pack transports are in-process simulations, never a real car.
        // Writes stay guarded by the CAN checks in the link layer.
        !self.d.is_truck()
    }

    fn lost(&mut self) -> bool {
        self.d.cable_off() || self.d.pack_lost()
    }

    fn write(&mut self, data: &[u8]) -> bool {
        if self.lost() {
            return false;
        }
        let d = &mut self.d;
        for &ch in data {
            if d.monitoring {
                // Any character ends monitoring; the rest of that line is
                // lost, which is why programs send a lone carriage return
                // first. Frames not printed yet are dropped.
                d.monitoring = false;
                let now = Instant::now();
                d.output.retain(|c| c.ready_at <= now);
                let end = d.line_end();
                let text = format!("STOPPED{end}{end}>");
                d.emit(text.into_bytes(), 1.0);
                d.discard_line = ch != b'\r';
                continue;
            }
            if d.discard_line {
                if ch == b'\r' {
                    d.discard_line = false;
                }
                continue;
            }
            if ch == b'\r' {
                let line = std::mem::take(&mut d.input_line);
                if let Some(vc) = d.virtual_clock().cloned() {
                    let before_ms = f64::from_bits(d.adapter_clock.load(Ordering::SeqCst));
                    let _ = vc.hold_for_computation();
                    d.handle_line(&line);
                    let after_ms = f64::from_bits(d.adapter_clock.load(Ordering::SeqCst));
                    let timing = vc.timing();
                    let delta_ms = if vc.is_paused() {
                        0.0
                    } else if let Some(explicit) = self.explicit_latencies_ms.pop_front() {
                        explicit
                    } else {
                        match timing.sim_latency {
                            SimLatency::None => 0.0,
                            SimLatency::Grouped => {
                                if vc.in_poll_round() {
                                    0.0
                                } else {
                                    timing.group_latency_ms.unwrap_or(d.round_trip_ms())
                                }
                            }
                            SimLatency::PerItem => (after_ms - before_ms).max(0.0),
                        }
                    };
                    let allocated_ns = ms_to_ns(delta_ms).unwrap_or(0);
                    if let Ok(outcome) = vc.finish_computation(allocated_ns) {
                        let scheduled_ns = match outcome {
                            ComputationOutcome::DeliveredMax { scheduled_ns }
                            | ComputationOutcome::CaughtUp { scheduled_ns }
                            | ComputationOutcome::Waiting { scheduled_ns, .. } => scheduled_ns,
                        };
                        if vc.is_scheduling_log_enabled() {
                            let cmd = String::from_utf8_lossy(&line);
                            vc.log_scheduled(
                                scheduled_ns,
                                d.request_count(),
                                EventSource::ScheduledDelivery,
                                format!("adapter response ({delta_ms:.2} ms) for {cmd}"),
                            );
                        }
                        self.pending_delivery_ns = Some(scheduled_ns);
                        self.pending_latency_ms = delta_ms;
                    }
                } else {
                    d.handle_line(&line);
                }
            } else if ch != b'\n' && ch != 0 && d.input_line.len() < d.line_limit() {
                d.input_line.push(ch);
            }
        }
        true
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if let Some(vc) = self.d.virtual_clock().cloned() {
            let pending_ms = self.pending_latency_ms;
            let delivery = self.pending_delivery_ns.take();
            self.pending_latency_ms = 0.0;
            if self.d.output.is_empty() {
                if timeout_ms > 0 {
                    let t_ns = timeout_ms.saturating_mul(1_000_000);
                    if let Ok(scheduled) = vc.begin_computation(t_ns) {
                        let _ = vc.end_computation();
                        let _ = vc.wait_until_scheduled(scheduled);
                    }
                }
                return Vec::new();
            }
            if timeout_ms > 0 && pending_ms > timeout_ms as f64 {
                let t_ns = timeout_ms.saturating_mul(1_000_000);
                if let Ok(target) = vc.now_ns_checked().and_then(|n| {
                    n.checked_add(t_ns)
                        .ok_or_else(|| "demo clock overflow".to_string())
                }) {
                    let _ = vc.wait_until_scheduled(target);
                }
                return Vec::new();
            }
            if let Some(target_ns) = delivery {
                let _ = vc.wait_until_scheduled(target_ns);
                if vc.is_scheduling_log_enabled() {
                    vc.log_popped(
                        target_ns,
                        self.d.request_count(),
                        EventSource::ScheduledDelivery,
                        "adapter response delivered",
                    );
                }
            }
            let mut result = Vec::new();
            while let Some(chunk) = self.d.output.pop_front() {
                result.extend_from_slice(&chunk.text);
            }
            return result;
        }
        let d = &mut self.d;
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            let mut result = Vec::new();
            let now = Instant::now();
            while d.output.front().is_some_and(|c| c.ready_at <= now) {
                if let Some(chunk) = d.output.pop_front() {
                    result.extend_from_slice(&chunk.text);
                }
            }
            if !result.is_empty() {
                return result;
            }
            if now >= deadline {
                return Vec::new();
            }
            let mut wake = deadline;
            if let Some(front) = d.output.front()
                && front.ready_at < wake
            {
                wake = front.ready_at;
            }
            std::thread::sleep(wake.saturating_duration_since(Instant::now()));
        }
    }

    fn flush_input(&mut self) {
        // Only what the adapter has already sent is thrown away, like a
        // serial port buffer; answers still on their way arrive later.
        let d = &mut self.d;
        let now = Instant::now();
        while d.output.front().is_some_and(|c| c.ready_at <= now) {
            d.output.pop_front();
        }
    }

    fn name(&self) -> String {
        if self.d.is_truck() {
            return l("Demo-Lkw (eingebaut)", "Demo truck (built-in)").to_string();
        }
        l("Demo-Fahrzeug (eingebaut)", "Demo vehicle (built-in)").to_string()
    }
}

pub(crate) type Output = VecDeque<Chunk>;

/// Shared handle to a `DemoTransport` that survives disconnects in a
/// `--demo-clock` instance: the worker owns one `SharedDemoTransport` from
/// process start to exit and passes a clone to `Elm327` on each connection.
#[derive(Clone)]
pub struct SharedDemoTransport(Arc<Mutex<DemoTransport>>);

impl SharedDemoTransport {
    pub fn new(transport: DemoTransport) -> Self {
        Self(Arc::new(Mutex::new(transport)))
    }

    pub fn resolved_seed(&self) -> Option<u64> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .resolved_seed()
    }

    pub fn seed_error(&self) -> Option<String> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .seed_error()
            .map(str::to_string)
    }

    pub fn adapter_clock(&self) -> DemoAdapterClock {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .adapter_clock()
    }

    pub fn round_trip_ms(&self) -> f64 {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .round_trip_ms()
    }

    pub fn next_event_after(&self, t: f64) -> Option<f64> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .next_event_after(t)
    }

    pub fn advance_time(&self, t: f64) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .advance_time(t);
    }

    pub fn request_count(&self) -> u64 {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .request_count()
    }

    pub fn ground_truth(&self, t: f64) -> std::collections::BTreeMap<String, f64> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .ground_truth(t)
    }

    pub fn set_signal_override(&self, signal: String, value: f64) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_signal_override(signal, value);
    }

    /// Whether `set_signal_override` can change signals: only for a vehicle pack.
    pub fn accepts_signal_overrides(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .accepts_signal_overrides()
    }

    pub fn prepare_reconnect(&self) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .prepare_reconnect();
    }

    pub fn push_explicit_latency_ms(&self, ms: f64) -> Result<(), String> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push_explicit_latency_ms(ms)
    }

    pub fn push_explicit_timestamp_s(&self, target_s: f64) -> Result<(), String> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push_explicit_timestamp_s(target_s)
    }
}

impl Transport for SharedDemoTransport {
    fn is_demo_car(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_demo_car()
    }

    fn lost(&mut self) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).lost()
    }

    fn write(&mut self, data: &[u8]) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).write(data)
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .read(timeout_ms)
    }

    fn flush_input(&mut self) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .flush_input();
    }

    fn name(&self) -> String {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).name()
    }
}

#[cfg(test)]
mod retained_transport_tests {
    use super::*;
    use caruspex_link::transport::RetainedTransport;

    fn retained(vehicle: DemoVehicle) -> RetainedTransport {
        RetainedTransport::new(Box::new(DemoTransport::new(DemoOptions {
            vehicle,
            latency_scale: 0.0,
            ..DemoOptions::default()
        })))
    }

    #[test]
    fn retained_transport_reports_the_demo_car_only_behind_every_clone() {
        let first = retained(DemoVehicle::Car);
        assert!(first.is_demo_car());
        assert!(first.clone().is_demo_car());

        let truck = retained(DemoVehicle::Truck);
        assert!(!truck.is_demo_car());
        assert!(!truck.clone().is_demo_car());

        let tcp = RetainedTransport::new(Box::new(caruspex_link::TcpTransport::new()));
        assert!(!tcp.is_demo_car());
        assert!(!tcp.clone().is_demo_car());
    }

    #[test]
    fn retained_transport_clones_share_the_demo_exchange() {
        let mut direct = DemoTransport::new(DemoOptions {
            latency_scale: 0.0,
            ..DemoOptions::default()
        });
        assert!(direct.write(b"ATI\r"));
        let expected = direct.read(1000);
        assert!(!expected.is_empty());

        let mut first = retained(DemoVehicle::Car);
        let mut second = first.clone();
        assert_eq!(first.name(), direct.name());
        assert!(first.write(b"ATI\r"));
        assert_eq!(second.read(1000), expected);
        assert_eq!(first.name(), second.name());
    }
}
