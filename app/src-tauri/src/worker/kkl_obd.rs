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
use caruspex_protocols::functions::UnitFunction;
use caruspex_protocols::kwp1281::ecu_name;
use caruspex_protocols::{Ecu, KLineLog, Kwp1281Fault, VagObd, VagOpener, ValueSource};
use serde_json::{Value, json};

use super::kkl::open_vag_line;
use super::uds_vag::{
    K_LINE, empty_row, fault_rows, identification, kind_of, remembered, whole_text,
};
use super::{Job, Worker};
#[cfg(target_os = "android")]
use crate::android::enumerate_ports;
use crate::rows::{ConnectRoute, EcuScanRow, KnownUnit, UdsEcuRow};
use crate::texts::{args, w};

/// Without traffic the engine unit closes the session after a few seconds.
const KEEP_ALIVE_MS: u64 = 1000;
/// ISO 9141-2 as the ELM327 numbers it. CAN is left out: there is none in
/// the cable.
const PROTOCOL: &str = "3";

type Shared = Arc<Mutex<VagObd>>;

/// What a scan of all units over the connection found so far.
#[derive(Default)]
pub(super) struct KklUnits {
    rows: Vec<UdsEcuRow>,
    /// The units that accepted a clear command.
    cleared: Vec<Ecu>,
    /// Only the units of earlier searches were asked.
    known_only: bool,
}

/// A unit of the K-line scan as the pages know the units of a CAN scan, with
/// the ids and texts an OBDLink gives the same one: a car scanned with both
/// has it once. `blocks` is its identification.
fn unit_row(row: &EcuScanRow, blocks: &[String], faults: &[Kwp1281Fault], baud: u32) -> UdsEcuRow {
    let (part_number, software_version, system_name) = identification(&whole_text(blocks));
    let coding = || {
        let coding = blocks.iter().find(|b| b.contains('[') && b.ends_with(']'));
        coding.map(|b| b.trim().to_string()).unwrap_or_default()
    };
    UdsEcuRow {
        dtcs_read: row.faults_read,
        part_number,
        software_version,
        system_name,
        dtcs: fault_rows(faults),
        note: if row.faults_read {
            coding()
        } else {
            row.note.clone()
        },
        baud,
        way: row.way,
        ..empty_row(Ecu::from_address(row.address as u8), K_LINE)
    }
}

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

    /// What is said to the units in a search goes to the log, and into the
    /// file of a check of the whole car: this traffic does not pass the
    /// adapter, where that file listens.
    fn scan_log(&self) -> KLineLog {
        let (sink, raw) = (self.sink.clone(), self.raw_log.clone());
        Arc::new(move |m: &str| {
            sink.emit("log_line", json!({ "line": m }));
            if let Some(raw) = &raw {
                raw.note(m);
            }
        })
    }

    /// All units over the cable of the connection, one after another, for the
    /// page of all control units. The engine values pause meanwhile. The
    /// units an earlier search found in this car (`known`) are enough: one
    /// that is not fitted costs seconds. All are asked when none answers.
    pub(super) fn scan_units_over_kkl(&mut self, clear_attempts: i32, known: &[KnownUnit]) {
        self.lend_kkl_cable();
        self.close_kkl();
        self.cancel.store(false, Ordering::SeqCst);
        self.found_units.clear();
        self.unit_faults = None;
        let device = self.route.device.clone();
        let clear_attempts = if self.kkl_only_reads(UnitFunction::ClearFaults) {
            0
        } else {
            clear_attempts
        };
        self.kkl_units = Some(KklUnits::default());
        let (note, cancelled) = match open_vag_line(&device, Some(self.scan_log())) {
            Ok((mut probe, _)) => {
                let known = remembered(known, K_LINE);
                let mut answered = 0;
                let mut note = String::new();
                if !known.is_empty() {
                    let list: Vec<Ecu> = known.iter().map(|&(ecu, _)| ecu).collect();
                    for &(ecu, baud) in known.iter().filter(|(_, baud)| *baud != 0) {
                        probe.try_first_at(ecu, baud);
                    }
                    (answered, _, note) = self.ask_vag_units(probe.as_mut(), &list, clear_attempts);
                }
                if answered > 0 {
                    if let Some(units) = &mut self.kkl_units {
                        units.known_only = true;
                    }
                } else if known.is_empty() || !(self.cancelled() || probe.lost()) {
                    (_, _, note) = self.scan_vag_units(probe.as_mut(), clear_attempts);
                }
                (note, self.cancelled())
            }
            Err(error) => (error, false),
        };
        self.kkl_units_done(&note, cancelled);
    }

    pub(super) fn kkl_units_done(&mut self, note: &str, cancelled: bool) {
        let units = self.kkl_units.take().unwrap_or_default();
        if !units.cleared.is_empty() {
            // The pages still show what was there before.
            self.take_back_kkl_cable();
            if units.cleared.contains(&Ecu::Engine) {
                self.memory_cleared();
            } else {
                self.watch.unit_cleared();
            }
            self.refresh_status_and_faults();
        }
        self.busy(false);
        let with_faults = units.rows.iter().filter(|r| !r.dtcs.is_empty()).count();
        self.emit(
            "uds_scan_finished",
            json!({ "present": units.rows.len(), "withFaults": with_faults, "cancelled": cancelled, "note": note, "left": if units.known_only { "known" } else { "" } }),
        );
    }

    /// The events of the K-line scan. During a scan over the connection they
    /// go out as those of a CAN scan, for the pages that show all units.
    pub(super) fn tell_kkl_scan(&self, event: &'static str, payload: Value) {
        if self.kkl_units.is_none() {
            self.emit(event, payload);
            return;
        }
        match event {
            "scan_started" => self.emit(
                "uds_scan_started",
                json!({ "total": payload["total"], "generic": false, "bus": K_LINE, "leftOut": [] }),
            ),
            "scan_progress" => {
                let address = payload["address"].as_u64().unwrap_or_default();
                self.emit(
                    "uds_scan_progress",
                    json!({
                        "name": payload["ecuName"],
                        "index": payload["index"].as_u64().unwrap_or(1).saturating_sub(1),
                        "total": payload["total"],
                        "request": address,
                        "kind": kind_of(Ecu::from_address(address as u8)) as i32,
                    }),
                );
            }
            // `keep_kkl_unit` has told the units that answered.
            _ => {}
        }
    }

    /// A unit that answered in a scan over the connection. One that was heard
    /// but did not let itself be read counts too, with the reason.
    pub(super) fn keep_kkl_unit(
        &mut self,
        row: &EcuScanRow,
        blocks: &[String],
        faults: &[Kwp1281Fault],
        baud: u32,
    ) {
        let Some(units) = &mut self.kkl_units else {
            return;
        };
        let unit = unit_row(row, blocks, faults, baud);
        units.rows.retain(|r| r.request != unit.request);
        units.rows.push(unit.clone());
        self.unit_found(&unit);
    }

    pub(super) fn kkl_unit_cleared(&mut self, ecu: Ecu) {
        if let Some(units) = &mut self.kkl_units
            && !units.cleared.contains(&ecu)
        {
            units.cleared.push(ecu);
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
