// The state of the way to the adapter: noticing that it is gone (cable
// pulled, Wi-Fi out of range, adapter hung) and giving up connecting when
// the user cancels.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use caruspex_i18n::l;
use caruspex_link::Transport;
use caruspex_link::introduction::adapter_at_this_rate;
use caruspex_net::CanLink;
use serde_json::json;

use super::Worker;
#[cfg(target_os = "android")]
use crate::android::SerialTransport;
#[cfg(not(target_os = "android"))]
use caruspex_link::SerialTransport;

/// How often an idle connection is looked at. The look asks the operating
/// system only, nothing goes to the adapter.
const LINK_CHECK_MS: u64 = 2000;
/// An adapter that said nothing at all to a command is asked for its name
/// this often, this long each, before it counts as gone.
const PROBE_TRIES: u32 = 2;
const PROBE_MS: u64 = 1500;

/// Runs `work`, which may block for long (opening a port, searching for
/// Bluetooth devices), on a thread of its own and waits for it. `None` as
/// soon as `stop` goes up: the thread is left to itself and its result is
/// dropped when it comes, which closes what it opened.
pub(super) fn abandonable<T: Send + 'static>(
    stop: &AtomicBool,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    if stop.load(Ordering::SeqCst) {
        return None;
    }
    let (tx, rx) = channel();
    let thread = std::thread::Builder::new()
        .name("caruspex-open".into())
        .spawn(move || {
            let _ = tx.send(work());
        })
        .expect("thread starts");
    loop {
        if stop.load(Ordering::SeqCst) {
            return None;
        }
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(result) => return Some(result),
            Err(RecvTimeoutError::Timeout) => {}
            // The thread panicked: so would the worker without it.
            Err(RecvTimeoutError::Disconnected) => match thread.join() {
                Err(panic) => std::panic::resume_unwind(panic),
                Ok(()) => return None,
            },
        }
    }
}

/// [`abandonable`] for opening one device (`key`: "serial:COM5",
/// "ble:<id>", ...). Attempts on the same device take turns: an abandoned
/// open may still hold the port or the Bluetooth connection, and the next
/// try waits (cancellably) until it is done, instead of finding the port
/// busy or having its connection dropped by the old one. An attempt that
/// was abandoned while it waited for its turn does not open anything.
pub(super) fn exclusive<T: Send + 'static>(
    stop: &AtomicBool,
    key: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    // One entry per device name ever opened: a handful.
    static TURNS: OnceLock<Mutex<HashMap<String, Arc<Mutex<()>>>>> = OnceLock::new();
    let turn = TURNS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(key.to_string())
        .or_default()
        .clone();
    let given_up = Arc::new(AtomicBool::new(false));
    let flag = given_up.clone();
    let result = abandonable(stop, move || {
        let _turn = turn.lock().unwrap_or_else(|e| e.into_inner());
        if flag.load(Ordering::SeqCst) {
            return None;
        }
        Some(work())
    });
    match result {
        Some(done) => done,
        None => {
            given_up.store(true, Ordering::SeqCst);
            None
        }
    }
}

/// Opens the port `device` at a baud rate.
pub(super) type PortOpener = fn(&str, u32) -> Result<Box<dyn Transport>, String>;

/// Opens a serial port, unless Disconnect comes first. Opening the COM port
/// of a Bluetooth adapter out of range takes Windows many seconds. With
/// `ask`, only a port where an adapter answers at this rate comes back.
pub(super) fn open_serial_port(
    stop: &AtomicBool,
    open: PortOpener,
    device: &str,
    baud: u32,
    ask: bool,
) -> Option<Result<Option<Box<dyn Transport>>, String>> {
    let device = device.to_string();
    exclusive(stop, &format!("serial:{device}"), move || {
        let mut port = open(&device, baud)?;
        Ok((!ask || adapter_at_this_rate(port.as_mut())).then_some(port))
    })
}

/// Opens a serial port. For a CAN stick the bit rate of the bus is not
/// decided here.
pub(super) fn open_serial_transport(device: &str, baud: u32) -> Result<Box<dyn Transport>, String> {
    let mut port = SerialTransport::new();
    port.open(device, baud)?;
    Ok(Box::new(port))
}

impl Worker {
    /// Disconnect was asked for while something runs.
    pub(super) fn interrupted(&self) -> bool {
        self.elm.interrupted()
    }

    /// Ends a connection attempt the user cancelled; true if so. The close
    /// that follows in the queue tells the interface.
    pub(super) fn stop_connecting(&mut self) -> bool {
        if !self.interrupted() {
            return false;
        }
        self.busy(false);
        self.log(l("Verbinden abgebrochen.", "Connecting cancelled."));
        true
    }

    /// The way to the adapter is known to be gone. Sends nothing.
    pub(super) fn link_gone(&mut self) -> bool {
        self.elm.link_lost() || self.can_link.as_mut().is_some_and(|can| can.lost())
    }

    /// After every job and tick: reports a link that went away under it.
    pub(super) fn check_link(&mut self) {
        self.take_back_kkl_cable();
        // The session that borrowed the adapter notices it by itself.
        if self.lent.is_some() {
            return;
        }
        if !self.elm.connected() && !self.truck_connected() {
            self.link_timer.stop();
            return;
        }
        if self.elm.known_lost() {
            // A reason the way to the car knows (a second program on the
            // ENET connection) says more than the guess.
            let reason = self.elm.lost_reason();
            self.lose_link(reason.as_deref().unwrap_or(l(
                "Die Verbindung zum Adapter ist abgerissen. Kabel ab, WLAN oder Bluetooth außer Reichweite?",
                "The connection to the adapter broke off. Cable unplugged, Wi-Fi or Bluetooth out of range?",
            )));
        } else if self.elm.silent()
            && self.route.kind != "replay"
            && !self.interrupted()
            && !self.elm.answers(PROBE_TRIES, PROBE_MS)
            && !self.interrupted()
        {
            self.lose_link(l(
                "Der Adapter antwortet nicht mehr. Steckt er noch, und hat er Strom?",
                "The adapter no longer answers. Is it still plugged in, and does it have power?",
            ));
        }
    }

    /// In the middle of a long job: whether the connection is over. An
    /// adapter that only fell silent is asked whether it is still there, and
    /// without an answer the connection is closed right here, with its reason:
    /// what a check found until then is half of it and says nothing.
    pub(super) fn link_over(&mut self) -> bool {
        if self.link_gone() {
            self.elm.give_up();
        }
        self.check_link();
        !self.elm.connected() && !self.truck_connected()
    }

    /// Connected: from now on the link is watched.
    pub(super) fn watch_link(&mut self) {
        self.link_timer.set_interval(LINK_CHECK_MS);
        self.link_timer.start();
    }

    /// The look at an idle connection.
    pub(super) fn link_tick(&mut self) {
        if self.lent.is_some() {
            return;
        }
        // Also while no measurement runs: a car that stayed quiet long
        // enough is left alone.
        if self.stop_quiet_car() {
            return;
        }
        if self.link_gone() {
            self.elm.give_up();
        }
    }

    /// The connection is over without anybody having asked for it: what
    /// still runs is stopped, nothing more is sent, and the interface gets
    /// the reason with "closed". Over Bluetooth or Wi-Fi the worker then
    /// tries to get it back.
    pub(super) fn lose_link(&mut self, reason: &str) {
        let way_back = self.way_back();
        let reason = match way_back {
            Some(_) => format!(
                "{reason} {}",
                l(
                    "Caruspex versucht, von selbst wieder zu verbinden.",
                    "Caruspex tries to connect again by itself.",
                )
            ),
            None => reason.to_string(),
        };
        self.elm.give_up();
        self.log(reason.as_str());
        if caruspex_record::active_recording(&self.elm).is_some() {
            // What was recorded until now is worth keeping.
            self.stop_recording();
        }
        self.end_connection();
        self.emit(
            "closed",
            json!({ "lost": reason, "reconnecting": way_back.is_some() }),
        );
        if let Some(plan) = way_back {
            self.plan_reconnect(plan);
        } else {
            self.watch.forget_before_break();
        }
    }

    /// Stops everything that uses the connection and lets go of it.
    pub(super) fn end_connection(&mut self) {
        self.link_timer.stop();
        self.voltage_timer.stop();
        self.calibration.borrow_mut().finish();
        self.cal_poll_pids.clear();
        self.cal_poll_custom.clear();
        self.trip_poll_pids.clear();
        self.sync_background_service();
        self.save_car_recent();
        self.end_live();
        // The connection ended, but the car may come back: what was read
        // stays until another car is there. Only the fault watch puts its
        // codes aside for an automatic reconnection.
        self.watch.connection_ended();
        self.end_below_empty(false);
        self.forget_car_quiet();
        self.forget_can_link();
        self.elm.disconnect();
        self.forget_kkl_obd();
        self.obd_ready = false;
        self.supported.clear();
        #[cfg(desktop)]
        {
            self.loan = None;
            self.measured = Vec::new();
        }
        #[cfg(target_os = "android")]
        crate::android::bind_wifi(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// Only a CAN interface over Wi-Fi is given up; the driver of any other
    /// is called on the thread of the worker.
    #[test]
    fn a_can_interface_over_wifi_can_be_cancelled_while_it_opens() {
        use super::super::connect::open_can_with;
        let stop = Arc::new(AtomicBool::new(false));
        let raiser = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            raiser.store(true, Ordering::SeqCst);
        });
        let start = Instant::now();
        let given_up = open_can_with(&stop, "net:192.0.2.1:23@500000", |_| {
            std::thread::sleep(Duration::from_secs(5));
        });
        assert!(given_up.is_none());
        assert!(start.elapsed() < Duration::from_secs(3));

        let here = std::thread::current().id();
        let thread = |_: &str| std::thread::current().id();
        assert_eq!(
            open_can_with(&stop, "j2534:x.dll@500000", thread),
            Some(here)
        );
        stop.store(false, Ordering::SeqCst);
        let other = open_can_with(&stop, "net:192.0.2.2:23@500000", thread);
        assert!(other.is_some_and(|id| id != here));
    }

    #[test]
    fn work_that_hangs_is_left_behind_as_soon_as_somebody_stops_it() {
        let stop = Arc::new(AtomicBool::new(false));
        let raiser = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            raiser.store(true, Ordering::SeqCst);
        });
        let dropped = Arc::new(AtomicBool::new(false));
        struct Port(Arc<AtomicBool>);
        impl Drop for Port {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let port = Port(dropped.clone());
        let started = Instant::now();
        let result = abandonable(&stop, move || {
            std::thread::sleep(Duration::from_millis(700));
            port
        });
        assert!(result.is_none());
        assert!(started.elapsed() < Duration::from_millis(500));
        // What the abandoned thread opened in the end is closed again.
        let until = Instant::now() + Duration::from_secs(5);
        while !dropped.load(Ordering::SeqCst) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(dropped.load(Ordering::SeqCst));
    }

    #[test]
    fn an_attempt_given_up_in_the_queue_opens_nothing() {
        // The first open hangs; a second one waits for its turn and is
        // cancelled there. When the first is done, the second must not
        // run its work any more. The first hangs until the test lets it go,
        // not for a fixed time: on a busy CI machine a timed hang could end
        // before the second attempt is cancelled, and then it may run.
        let stop_first = Arc::new(AtomicBool::new(false));
        let stop_second = Arc::new(AtomicBool::new(false));
        let runs = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (release, hang) = channel::<()>();
        // Given up only once it has its turn, else the second would get it.
        let (begin, begun) = channel::<()>();
        let raise = stop_first.clone();
        std::thread::spawn(move || {
            let _ = begun.recv();
            raise.store(true, Ordering::SeqCst);
        });
        let counted = runs.clone();
        assert!(
            exclusive(&stop_first, "test:queue", move || {
                let _ = begin.send(());
                let _ = hang.recv();
                counted.fetch_add(1, Ordering::SeqCst);
            })
            .is_none()
        );
        let raise = stop_second.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            raise.store(true, Ordering::SeqCst);
        });
        let counted = runs.clone();
        assert!(
            exclusive(&stop_second, "test:queue", move || {
                counted.fetch_add(1, Ordering::SeqCst);
            })
            .is_none()
        );
        release.send(()).unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while runs.load(Ordering::SeqCst) == 0 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
        // Time for the second attempt to take its turn, if it wrongly would.
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(runs.load(Ordering::SeqCst), 1, "only the first open ran");
        // Raised before anything starts: nothing runs at all.
        let counted = runs.clone();
        assert!(
            abandonable(&stop_second, move || counted.fetch_add(1, Ordering::SeqCst)).is_none()
        );
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn work_that_ends_gives_its_result() {
        let stop = AtomicBool::new(false);
        assert_eq!(abandonable(&stop, || 7), Some(7));
    }

    #[test]
    fn a_port_that_does_not_exist_is_an_error_as_before() {
        let stop = AtomicBool::new(false);
        let result = open_serial_port(
            &stop,
            open_serial_transport,
            "caruspex-no-such-port",
            38400,
            false,
        )
        .unwrap();
        assert!(result.is_err());
    }
}
