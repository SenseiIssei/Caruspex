// A Bluetooth or Wi-Fi connection that broke off comes back by itself: a few
// tries with growing pauses, then every minute until it is back. Between the
// tries the worker sleeps on its deadline like for every other timer; nothing
// is polled. While the link stays up, the worker also notices a car that
// stopped answering (ignition off) and waits for it at a slow pace.
use std::sync::atomic::Ordering;
use std::time::Duration;

use caruspex_i18n::l;
use caruspex_link::ElmStatus;
use caruspex_link::elm327::PROTOCOL_ORDER_WITHOUT_CAN;
use serde_json::json;

use super::clock::WorkerInstant;
use super::missed::Missed;
use super::{Job, Worker, clock};
use crate::rows::ConnectRoute;
use crate::texts::args;

/// Milliseconds before each try. Somebody who walked around the car is back
/// within the first two, an adapter that lost its power within the others.
pub(super) const PAUSES_MS: [u64; 4] = [2_000, 5_000, 15_000, 40_000];
/// After the last of them the tries go on with this pause between them, until
/// the adapter is back or somebody connects or disconnects by hand: a phone
/// in a pocket or an adapter switched off for a while comes back later.
pub(super) const REPEAT_MS: u64 = 60_000;
/// The adapter is there, but the car does not answer it (ignition off): it
/// is asked again this often, which costs it a fresh protocol search each time.
pub(super) const ECU_WAIT_MS: u64 = 10_000;
/// A connection that breaks off again within this time keeps its try count so
/// a loose plug does not cycle every 2 seconds without end.
pub(super) const FLAPPING_WINDOW: Duration = Duration::from_secs(60);

/// The way back to an adapter that went away.
pub(super) struct Reconnect {
    route: ConnectRoute,
    pub(super) protocol_order: String,
    /// How many tries were made.
    tries: usize,
    /// The adapter was reached, only the car did not answer.
    waits_for_car: bool,
    /// Since when the adapter answers without the car answering.
    waits_for_car_since: Option<WorkerInstant>,
    /// The interface was told that the tries go on every minute.
    told_repeats: bool,
    /// Last logged failure text, so repeated identical errors do not fill the log.
    last_error: Option<String>,
}

impl Job {
    /// Jobs that open a way to the car themselves (or look for one): they
    /// take the place of the automatic tries.
    pub(crate) fn opens_something(&self) -> bool {
        matches!(
            self,
            Job::OpenSerial { .. }
                | Job::OpenTcp { .. }
                | Job::OpenDemo
                | Job::OpenEnet { .. }
                | Job::OpenCan { .. }
                | Job::OpenKklObd { .. }
                | Job::ScanBle { .. }
                | Job::OpenBle { .. }
                | Job::OpenReplay { .. }
                | Job::OpenRemembered { .. }
                | Job::OpenTransport { .. }
                | Job::OpenKkl { .. }
                | Job::ScanAllEcus { .. }
                | Job::KklCableCheck(_)
                | Job::KklFirstTest(_)
                | Job::ScanBmw { .. }
                | Job::ClearBmwUnit { .. }
        )
    }
}

impl Worker {
    /// The way back, if the connection that just broke off is one that may
    /// come back by itself: Bluetooth and Wi-Fi. A cable is plugged in by
    /// hand, and a reason the car's side gave (a second program) would only
    /// come again. A connection that drops again within `flapping_window` keeps its try
    /// count so a loose plug slows down instead of cycling every 2 seconds.
    /// Called while the driver still knows its protocol.
    pub(super) fn way_back(&mut self) -> Option<Reconnect> {
        if !matches!(self.route.kind.as_str(), "ble" | "tcp")
            || self.truck_connected()
            || self.elm.lost_reason().is_some()
        {
            return None;
        }
        let mut route = self.route.clone();
        let protocol = self.elm.protocol_id();
        if protocol != '0' {
            route.protocol = protocol.to_string();
        }
        let tries = if self
            .connected_at
            .is_some_and(|at| at.elapsed() < self.flapping_window)
        {
            self.carried_tries
        } else {
            0
        };
        Some(Reconnect {
            route,
            protocol_order: if self.never_over_can {
                // Its VIN was read over the K-line. A quiet adapter must not
                // lead to CAN on the way back.
                PROTOCOL_ORDER_WITHOUT_CAN.to_string()
            } else {
                self.protocol_order.clone()
            },
            tries,
            waits_for_car: false,
            waits_for_car_since: None,
            told_repeats: false,
            last_error: None,
        })
    }

    /// The pause before try number `tries`, counted from 0.
    pub(super) fn reconnect_pause(&self, tries: usize) -> u64 {
        match self.reconnect_pauses.get(tries) {
            Some(&pause) => pause,
            None => self.reconnect_repeat_ms,
        }
    }

    /// Waits for the next try. After the planned tries it goes on every
    /// minute; while the adapter answers but the car does not, the pause
    /// grows and the tries stop after a while so adapter and phone can sleep.
    pub(super) fn plan_reconnect(&mut self, mut plan: Reconnect) {
        let pause = if plan.waits_for_car {
            let since = *plan
                .waits_for_car_since
                .get_or_insert_with(clock::worker_now);
            if since.elapsed() >= self.quiet_times.stop_after {
                let minutes = self.quiet_times.stop_after.as_secs().div_ceil(60);
                self.log(args(
                    l(
                        "Das Auto antwortet seit %1 Minuten nicht. Caruspex hört auf, weiter zu versuchen, damit Adapter und Telefon schlafen können. Zum Weiterlesen von Hand verbinden.",
                        "The car has not answered for %1 minutes. Caruspex stops trying so that the adapter and the phone can sleep. Connect by hand to go on.",
                    ),
                    &[&minutes],
                ));
                self.emit("reconnecting", json!({ "active": false }));
                return;
            }
            grow_pause(self.ecu_wait_ms, since, self.quiet_times)
        } else {
            self.reconnect_pause(plan.tries)
        };
        if plan.waits_for_car {
            if plan.tries == 0 {
                self.log(l(
                    "Der Adapter ist da, aber das Auto antwortet nicht. Ist die Zündung aus? Caruspex versucht es weiter, bis das Auto wieder antwortet.",
                    "The adapter is there, but the car does not answer. Is the ignition off? Caruspex keeps trying until the car answers again.",
                ));
            }
        } else if plan.tries >= self.reconnect_pauses.len() {
            if !plan.told_repeats && self.foreground {
                plan.told_repeats = true;
                self.log(args(
                    l(
                        "Der Adapter ist noch nicht wieder da. Caruspex versucht es weiter, alle %1 Sekunden, bis er wieder da ist oder von Hand verbunden wird.",
                        "The adapter is not back yet. Caruspex keeps trying, every %1 seconds, until it is back or somebody connects by hand.",
                    ),
                    &[&pause.div_ceil(1000)],
                ));
            }
        } else {
            self.log(args(
                l(
                    "Neuer Verbindungsversuch in %1 Sekunden.",
                    "Trying to connect again in %1 seconds.",
                ),
                &[&pause.div_ceil(1000)],
            ));
        }
        let wait_for_screen = !self.foreground && self.pauses_in_background(&plan);
        self.reconnect = Some(plan);
        // In the background the planned tries still run (phone in a pocket or
        // a navigation app in front); only the repeat every minute waits for
        // the screen.
        if wait_for_screen {
            return;
        }
        self.reconnect_timer.set_interval(pause);
        self.reconnect_timer.start();
    }

    /// Somebody connects or disconnects by hand.
    pub(super) fn forget_reconnect(&mut self) {
        self.reconnect_timer.stop();
        self.carried_tries = 0;
        if self.reconnect.take().is_some() {
            self.emit("reconnecting", json!({ "active": false }));
        }
    }

    /// After a panic, perhaps in the middle of a quiet try: what it set for
    /// itself would swallow every later error and cut every later job short.
    pub(super) fn abandon_try(&mut self) {
        self.forget_reconnect();
        self.quiet = None;
        self.coming_back = false;
        self.prefer_protocol.clear();
        self.set_trying(false);
    }

    /// One try. Quiet: the interface already knows that the connection is
    /// lost, a failed try only goes into the log.
    pub(super) fn reconnect_tick(&mut self) {
        self.reconnect_timer.stop();
        let Some(mut plan) = self.reconnect.take() else {
            return;
        };
        self.set_trying(true);
        self.coming_back = true;
        self.quiet = Some(None);
        self.prefer_protocol = plan.route.protocol.clone();
        self.open_route(&plan.route, &plan.protocol_order);
        let error = self.quiet.take().flatten();
        self.prefer_protocol.clear();
        self.coming_back = false;
        // A job that wants the connection for itself cut the try short.
        let cut_short = self.interrupted();
        self.set_trying(false);
        if self.elm.connected() {
            self.carried_tries = plan.tries.saturating_add(1);
            return;
        }
        if cut_short {
            // The plan is gone with it: nobody tries any more.
            self.emit("reconnecting", json!({ "active": false }));
            return;
        }
        // The adapter answered, the car did not: the ignition is probably
        // off. That says nothing about the way to the adapter.
        let waits_for_car = self.facts.adapter_answered == Some(true);
        if waits_for_car != plan.waits_for_car {
            plan.tries = 0;
            plan.told_repeats = false;
            plan.waits_for_car_since = waits_for_car.then(clock::worker_now);
        } else {
            plan.tries += 1;
        }
        // The same error with every try (whether the adapter is gone or the
        // car stays off) would fill the log.
        if let Some(error) = error
            && plan.last_error.as_deref() != Some(error.as_str())
        {
            self.log(error.clone());
            plan.last_error = Some(error);
        }
        plan.waits_for_car = waits_for_car;
        self.plan_reconnect(plan);
    }

    /// While a try runs, `WorkerHandle::send` may cut it short. Lowering the
    /// flag happens under the same lock, so it never hits the job after it.
    fn set_trying(&mut self, on: bool) {
        let mut trying = self.trying.lock().unwrap_or_else(|e| e.into_inner());
        *trying = on;
        if !on {
            self.interrupt.store(false, Ordering::SeqCst);
        }
    }
}

/// No value from the car for this long, while it answered before on this
/// connection, means that the car stopped answering (ignition off).
pub(super) const CAR_QUIET_AFTER: Duration = Duration::from_secs(10);
/// While the car is quiet the live loop sends one probe this often: well
/// under one command a second, also on a bus that asks every value alone.
pub(super) const QUIET_PROBE_MS: u64 = 5_000;

/// Whether the car answers while the link to the adapter stays up.
#[derive(Default)]
pub(super) struct CarQuiet {
    /// Some value came from the car on this connection.
    answered: bool,
    /// Since when no value came, once one had come.
    quiet_since: Option<WorkerInstant>,
    /// The car counts as quiet; the live loop only probes now and then.
    quiet: bool,
    /// Since when the car counts as quiet.
    quiet_started: Option<WorkerInstant>,
    /// Which of the probed values is next.
    pub(super) next: usize,
    /// What it does not deliver although it answers.
    pub(super) missed: Missed,
    /// When the adapter was last asked for its own voltage in place of the
    /// one the car does not tell.
    pub(super) voltage_asked: Option<WorkerInstant>,
}

impl Worker {
    /// A new connection, or the end of one: nothing is known about the car.
    pub(super) fn forget_car_quiet(&mut self) {
        self.car_quiet = CarQuiet::default();
    }

    /// A new measurement starts: whether the car answers for this selection
    /// has not been seen yet. Keeps an already-quiet car slow until a value
    /// actually comes back.
    pub(super) fn reset_car_quiet_for_measurement(&mut self) {
        self.car_quiet.answered = false;
        self.car_quiet.quiet_since = None;
        self.car_quiet.missed.start_over();
    }

    /// After a tick of the live loop that asked the car for values. `rows`
    /// are the values that came back. A value the car does not support
    /// (0142 on some cars) brings no row, but the others do, so only a tick
    /// without any row counts against the car, and any row starts over.
    pub(super) fn note_car_answers(&mut self, rows: usize, asked: bool) {
        if !asked || self.interrupted() || self.elm.known_lost() || self.elm.silent() {
            return;
        }
        if self.elm.listen_only() || self.elm.without_obd() {
            return;
        }
        let quiet = &mut self.car_quiet;
        if rows > 0 {
            quiet.answered = true;
            quiet.quiet_since = None;
            if quiet.quiet {
                quiet.quiet = false;
                quiet.quiet_started = None;
                self.log(l("Das Auto antwortet wieder.", "The car answers again."));
            }
            return;
        }
        // A car that never answered on this connection may simply not
        // support the chosen values.
        if !quiet.answered || quiet.quiet {
            return;
        }
        let now = clock::worker_now();
        let since = *quiet.quiet_since.get_or_insert(now);
        if now.saturating_duration_since(since) >= self.car_quiet_after {
            // Ask 0100 once before calling the car quiet: if the car still
            // answers standard OBD, only the chosen values had no reply.
            let alive = self.elm.request("0100", 0x01, 2_000);
            if self.interrupted() || self.elm.known_lost() || self.elm.silent() {
                return;
            }
            // A refusal is a reply as well: the car is still there (#681).
            if alive.ok() || alive.status == ElmStatus::Negative || alive.one_refused {
                self.car_quiet.quiet_since = None;
                return;
            }
            self.car_quiet.quiet = true;
            self.car_quiet.quiet_started = Some(clock::worker_now());
            self.log(l(
                "Das Auto antwortet nicht mehr. Ist die Zündung aus? Caruspex fragt nur noch ab und zu, bis das Auto wieder antwortet.",
                "The car stopped answering. Is the ignition off? Caruspex only asks now and then until the car answers again.",
            ));
        }
    }
}

impl Worker {
    /// Whether the car is quiet while the link to the adapter stays up.
    pub(super) fn car_is_quiet(&self) -> bool {
        self.car_quiet.quiet
    }

    /// How long the live loop waits after a tick: its interval, or the time
    /// between two probes while the car is quiet. Read each time, so a
    /// changed setting or a new start of the measurement does not speed it
    /// up again, and the first tick after the car answers comes at once.
    pub(super) fn poll_gap(&self) -> Duration {
        let interval = self.poll_timer.interval_ms;
        let ms = if self.car_quiet.quiet {
            interval.max(self.quiet_gap_ms())
        } else {
            interval
        };
        // Everything chosen belongs to a control unit that is silent now.
        let pause = self
            .silence
            .pause
            .map(|t| t.saturating_duration_since(clock::worker_now()));
        Duration::from_millis(ms).max(pause.unwrap_or_default())
    }
}

/// Times of a quiet car: how fast the pause between probes grows, and when
/// Caruspex gives up so the adapter and the phone can sleep.
#[derive(Clone, Copy)]
pub(super) struct QuietTimes {
    /// Over this time the pause between probes grows from the starting
    /// pause up to the longest one.
    pub(super) ramp: Duration,
    /// The longest pause between probes.
    pub(super) longest_ms: u64,
    /// After this time of quiet the connection is closed (or reconnect stops).
    pub(super) stop_after: Duration,
}

impl Default for QuietTimes {
    fn default() -> Self {
        Self {
            ramp: Duration::from_secs(5 * 60),
            longest_ms: 60_000,
            stop_after: Duration::from_secs(15 * 60),
        }
    }
}

/// Linearly grows base_ms up to times.longest_ms over times.ramp.
fn grow_pause(base_ms: u64, since: WorkerInstant, times: QuietTimes) -> u64 {
    let grown = (since.elapsed().as_secs_f64() / times.ramp.as_secs_f64().max(0.001)).min(1.0);
    let longest = times.longest_ms.max(base_ms);
    base_ms + ((longest - base_ms) as f64 * grown) as u64
}

impl Worker {
    /// Whether this reconnect step pauses in the background: the repeat after
    /// the planned tries, or waiting for a quiet car.
    fn pauses_in_background(&self, plan: &Reconnect) -> bool {
        plan.waits_for_car || plan.tries >= self.reconnect_pauses.len()
    }

    /// The interface tells whether the app is on the screen.
    pub(super) fn set_foreground(&mut self, on: bool) {
        if on == self.foreground {
            return;
        }
        self.foreground = on;
        if on {
            self.sync_background_service();
            // A try that waited for the screen comes now; if one of the
            // planned tries is already scheduled, let it keep its pause.
            if self.reconnect.is_some() && !self.reconnect_timer.active && !self.elm.connected() {
                self.reconnect_tick();
            }
        } else if self
            .reconnect
            .as_ref()
            .is_some_and(|plan| self.pauses_in_background(plan))
        {
            self.reconnect_timer.stop();
        }
    }

    /// How long the live loop waits after a tick while the car is quiet:
    /// grows from quiet_probe_ms to quiet_times.longest_ms over the ramp,
    /// both on screen and in the background.
    fn quiet_gap_ms(&self) -> u64 {
        let Some(since) = self.car_quiet.quiet_started else {
            return self.quiet_probe_ms;
        };
        grow_pause(self.quiet_probe_ms, since, self.quiet_times)
    }

    /// Before a tick of the live loop or link watcher: a car that stayed quiet
    /// long enough is left alone, so the adapter and the phone can sleep. The
    /// connection is closed as by hand, without another try.
    pub(super) fn stop_quiet_car(&mut self) -> bool {
        let Some(since) = self.car_quiet.quiet_started else {
            return false;
        };
        if since.elapsed() < self.quiet_times.stop_after {
            return false;
        }
        let minutes = self.quiet_times.stop_after.as_secs().div_ceil(60);
        self.log(args(
            l(
                "Das Auto antwortet seit %1 Minuten nicht. Die Verbindung wird geschlossen, damit Adapter und Telefon schlafen können. Zum Weiterlesen von Hand verbinden.",
                "The car has not answered for %1 minutes. The connection is closed so that the adapter and the phone can sleep. Connect by hand to go on.",
            ),
            &[&minutes],
        ));
        self.close_adapter();
        true
    }
}
