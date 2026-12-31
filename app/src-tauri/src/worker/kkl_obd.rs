// The connection of all pages over a KKL cable: the engine unit of an older
// VAG car, whose measuring blocks answer as standard OBD
// (caruspex_protocols::VagObd behind caruspex_net::KlineElm). Reads only.
//
// The K-line carries one conversation at a time. A page that talks to a unit
// itself (the KKL pages, the scan, the first test) gets the cable for that
// long, then the engine unit is woken again.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use caruspex_advice::connect_help::LinkKind;
#[cfg(not(target_os = "android"))]
use caruspex_link::enumerate_ports;
use caruspex_net::KlineElm;
use caruspex_protocols::kwp1281::ecu_name;
use caruspex_protocols::{Ecu, KLineLog, VagObd, VagOpener, ValueSource};
use serde_json::{Value, json};

use super::kkl::open_vag_line;
use super::{Job, Worker};
#[cfg(target_os = "android")]
use crate::android::enumerate_ports;
use crate::rows::ConnectRoute;
use crate::texts::{args, w};

/// Without traffic the engine unit closes the session after a few seconds.
const KEEP_ALIVE_MS: u64 = 1000;
/// ISO 9141-2 as the ELM327 numbers it. CAN is left out: there is none in
/// the cable.
const PROTOCOL: &str = "3";

type Shared = Arc<Mutex<VagObd>>;

fn locked(obd: &Shared) -> MutexGuard<'_, VagObd> {
    obd.lock().unwrap_or_else(|e| e.into_inner())
}

impl Job {
    /// Jobs that open the KKL cable themselves.
    pub(super) fn uses_the_kkl_cable(&self) -> bool {
        matches!(
            self,
            Job::OpenKkl { .. }
                | Job::ScanAllEcus { .. }
                | Job::KklCableCheck(_)
                | Job::KklFirstTest(_)
                | Job::ScanBmw { .. }
                | Job::ClearBmwUnit { .. }
        )
    }
}

impl Worker {
    pub(super) fn open_kkl_obd(&mut self, device: &str) {
        self.close_kkl();
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Usb);
        self.facts.kkl = true;

        let devices = if device.is_empty() {
            // Only USB: a wake-up takes seconds, and nobody has a KKL cable
            // on a Bluetooth port.
            let found: Vec<String> = enumerate_ports()
                .into_iter()
                .filter(|p| p.vid != 0 || p.likely_adapter)
                .map(|p| p.device)
                .collect();
            self.facts.ports_found = Some(found.len());
            found
        } else {
            vec![device.to_string()]
        };
        self.names_met(devices.iter());

        let mut error = w(
            "Kein Anschluss gefunden. Ist der Adapter eingesteckt, und ist ein Bluetooth-Adapter gekoppelt?",
            "No port found. Is the adapter plugged in, and is the Bluetooth adapter paired?",
        );
        for (i, device) in devices.iter().enumerate() {
            self.log(args(&w("Probiere %1 ...", "Trying %1 ..."), &[device]));
            let result = self.wake_engine_over_kkl(device);
            if self.stop_connecting() {
                return;
            }
            match result {
                Ok(obd) => {
                    self.finish_kkl_obd(device, obd);
                    return;
                }
                Err(e) => {
                    // The failure itself writes the last one to the log.
                    if i + 1 < devices.len() {
                        self.log(e.clone());
                    }
                    error = e;
                }
            }
        }
        self.busy(false);
        self.connect_failed(error);
    }

    fn wake_engine_over_kkl(&mut self, device: &str) -> Result<VagObd, String> {
        // Every block goes to the log while connecting. Later it would only
        // repeat what the requests of the pages say, several times a second.
        let connecting = Arc::new(AtomicBool::new(true));
        let sink = self.sink.clone();
        let on = connecting.clone();
        let log: KLineLog = Arc::new(move |m: &str| {
            if on.load(Ordering::Relaxed) {
                sink.emit("log_line", json!({ "line": m }));
            }
        });
        let opened = Arc::new(AtomicBool::new(false));
        let (device, seen) = (device.to_string(), opened.clone());
        let open: VagOpener = Box::new(move || {
            let (unit, _) = open_vag_line(&device, Some(log.clone()))?;
            seen.store(true, Ordering::Relaxed);
            Ok(unit)
        });
        let result = VagObd::connect(open);
        connecting.store(false, Ordering::Relaxed);
        if opened.load(Ordering::Relaxed) {
            self.facts.port_opened = Some(true);
        } else if let Err(error) = &result {
            self.port_failed(error);
        }
        result
    }

    /// The engine unit answers: it becomes the connection of all pages.
    pub(super) fn finish_kkl_obd(&mut self, device: &str, obd: VagObd) {
        self.log(obd.identification().join(" / "));
        let shared: Shared = Arc::new(Mutex::new(obd));
        self.route = ConnectRoute {
            kind: "kkl".into(),
            device: device.to_string(),
            ..ConnectRoute::default()
        };
        let front = KlineElm::new(shared.clone(), device);
        let ok = self.finish_connect(Box::new(front), PROTOCOL, true);
        self.busy(false);
        if !ok {
            return;
        }
        self.kkl_obd = Some(shared);
        self.tell_kkl_unit(Some(Ecu::Engine));
        let sources: Vec<Value> = self
            .kkl_sources()
            .iter()
            .map(|s| json!({ "pid": s.pid, "block": s.group, "standard": s.standard }))
            .collect();
        self.emit("kkl_sources", json!({ "sources": sources }));
        self.kkl_obd_timer.set_interval(KEEP_ALIVE_MS);
        self.kkl_obd_timer.start();
        self.refresh_status_and_faults();
    }

    /// Which measuring block every value of the connection comes from. Empty
    /// over any other adapter.
    pub(super) fn kkl_sources(&self) -> Vec<ValueSource> {
        self.kkl_obd
            .as_ref()
            .map(|obd| locked(obd).sources())
            .unwrap_or_default()
    }

    /// Whether the connection can never answer this PID: over a KKL cable
    /// only the values found in the measuring blocks when connecting.
    pub(super) fn kkl_leaves_out(&self, pid: i32) -> bool {
        self.kkl_obd.is_some() && self.kkl_sources().iter().all(|s| i32::from(s.pid) != pid)
    }

    pub(super) fn kkl_obd_tick(&mut self) {
        if let Some(obd) = &self.kkl_obd {
            locked(obd).keep_alive();
        }
    }

    pub(super) fn kkl_cable_lent(&self) -> bool {
        self.kkl_obd
            .as_ref()
            .is_some_and(|obd| locked(obd).paused())
    }

    /// Frees the port for a job that opens it itself.
    pub(super) fn lend_kkl_cable(&mut self) {
        if let Some(obd) = &self.kkl_obd {
            locked(obd).pause();
            self.tell_kkl_unit(None);
        }
    }

    /// The title bar names the unit the cable talks to. None: a page has the
    /// cable and has not addressed one yet.
    pub(super) fn tell_kkl_unit(&self, ecu: Option<Ecu>) {
        if self.kkl_obd.is_some() {
            let name = ecu.map(ecu_name).unwrap_or_default();
            self.emit("kkl_unit", json!({ "name": name }));
        }
    }

    /// After every job and tick: the cable comes back once no page holds a
    /// session on it.
    pub(super) fn take_back_kkl_cable(&mut self) {
        if self.kwp.is_none()
            && let Some(obd) = &self.kkl_obd
        {
            let mut obd = locked(obd);
            if obd.paused() {
                obd.resume();
                drop(obd);
                self.tell_kkl_unit(Some(Ecu::Engine));
            }
        }
    }

    /// The connection over the cable is over; the port is free afterwards.
    pub(super) fn forget_kkl_obd(&mut self) {
        self.kkl_obd_timer.stop();
        if let Some(obd) = self.kkl_obd.take() {
            // `elm` may still hold its share.
            locked(&obd).pause();
        }
    }
}
