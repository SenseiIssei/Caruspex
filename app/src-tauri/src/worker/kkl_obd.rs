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
use caruspex_data::ecu_addresses::EcuKind;
use caruspex_data::vag_faults::vag_code_to_p_code;
#[cfg(not(target_os = "android"))]
use caruspex_link::enumerate_ports;
use caruspex_net::KlineElm;
use caruspex_protocols::kwp1281::ecu_name;
use caruspex_protocols::{Ecu, KLineLog, Kwp1281Fault, VagObd, VagOpener};
use serde_json::{Value, json};

use super::kkl::open_vag_line;
use super::{Job, Worker};
#[cfg(target_os = "android")]
use crate::android::enumerate_ports;
use crate::rows::{ConnectRoute, EcuScanRow, UdsDtcRow, UdsEcuRow};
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
}

fn unit_kind(ecu: Ecu) -> EcuKind {
    match ecu.address() {
        0x01 => EcuKind::Engine,
        0x02 => EcuKind::Gearbox,
        0x03 => EcuKind::Brakes,
        0x08 => EcuKind::Climate,
        0x09 | 0x46 => EcuKind::Body,
        0x15 => EcuKind::Airbag,
        0x16 => EcuKind::Steering,
        0x17 => EcuKind::Instruments,
        0x19 => EcuKind::Gateway,
        0x56 => EcuKind::Infotainment,
        _ => EcuKind::Other,
    }
}

/// A unit of the K-line scan as the pages know the units of a CAN scan. The
/// address stands for both ids.
fn unit_row(row: &EcuScanRow, faults: &[Kwp1281Fault]) -> UdsEcuRow {
    // "[KWP1281]  1J0907379  ABS ...  |  Coding 00031 ..."
    let told = row.identification.split_once("]  ").map_or("", |(_, t)| t);
    let (first, more) = told.split_once("  |  ").unwrap_or((told, ""));
    let mut words = first.split_whitespace();
    let part_number = words.next().unwrap_or_default().to_string();
    UdsEcuRow {
        request: row.address as u32,
        response: row.address as u32,
        kind: unit_kind(Ecu::from_address(row.address as u8)) as i32,
        name: row.name.clone(),
        present: true,
        dtcs_read: row.faults_read,
        part_number,
        system_name: words.collect::<Vec<_>>().join(" "),
        dtcs: faults
            .iter()
            .map(|f| {
                let p_code = vag_code_to_p_code(f.code);
                UdsDtcRow {
                    code: if p_code.is_empty() {
                        format!("{:05}", f.code)
                    } else {
                        p_code
                    },
                    text: f.text.clone(),
                    pending: f.sporadic,
                    confirmed: !f.sporadic,
                    ..UdsDtcRow::default()
                }
            })
            .collect(),
        note: if row.faults_read {
            more.to_string()
        } else {
            row.note.clone()
        },
        bus: "kkl".into(),
        ..UdsEcuRow::default()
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
        for device in &devices {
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
                    self.log(e.clone());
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
        self.kkl_obd_timer.set_interval(KEEP_ALIVE_MS);
        self.kkl_obd_timer.start();
        self.refresh_status_and_faults();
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

    /// All units over the cable of the connection, one after another, for the
    /// page of all control units. The engine values pause meanwhile.
    pub(super) fn scan_units_over_kkl(&mut self, clear_attempts: i32) {
        self.lend_kkl_cable();
        self.close_kkl();
        self.cancel.store(false, Ordering::SeqCst);
        self.found_units.clear();
        let device = self.route.device.clone();
        let clear_attempts = if self.kkl_only_reads() {
            0
        } else {
            clear_attempts
        };
        self.kkl_units = Some(KklUnits::default());
        let (note, cancelled) = match open_vag_line(&device, None) {
            Ok((mut probe, _)) => {
                let (_, _, note) = self.scan_vag_units(probe.as_mut(), clear_attempts);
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
            json!({ "present": units.rows.len(), "withFaults": with_faults, "cancelled": cancelled, "note": note }),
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
                json!({ "total": payload["total"], "generic": false, "bus": "kkl", "leftOut": [] }),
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
                        "kind": unit_kind(Ecu::from_address(address as u8)) as i32,
                    }),
                );
            }
            // `keep_kkl_unit` has told the units that answered.
            _ => {}
        }
    }

    /// A unit that answered in a scan over the connection. One that was heard
    /// but did not let itself be read counts too, with the reason.
    pub(super) fn keep_kkl_unit(&mut self, row: &EcuScanRow, faults: &[Kwp1281Fault]) {
        let Some(units) = &mut self.kkl_units else {
            return;
        };
        let unit = unit_row(row, faults);
        units.rows.retain(|r| r.request != unit.request);
        units.rows.push(unit.clone());
        self.emit("uds_ecu_result", json!({ "row": unit }));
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
