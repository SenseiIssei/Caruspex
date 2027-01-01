// The adapter of the connection, lent to the pages for older VW, Audi, Seat
// and Skoda: their units over TP 2.0 and, through an OBDLink, on the K-line,
// without a KKL cable. OBD rests meanwhile; the next job that needs it ends
// the session and takes the adapter back.
use std::sync::Arc;

use caruspex_i18n::l;
use caruspex_link::timing::sleep_ms;
use caruspex_net::elm_can::LentPort;
use caruspex_net::{ElmCanLink, StnKLine, Tp20};
use caruspex_protocols::kwp1281::known_ecus;
use caruspex_protocols::{Ecu, KLineLog, VagDiagnosis, VagKLine, VagTp20};
use serde_json::json;

use super::kkl::{Ask, cable_gone};
use super::uds_vag::REST_MS;
use super::{Job, Worker};

/// How a unit of an older VAG car is reached through the adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// TP 2.0 on the CAN of the socket, with any adapter that sends raw
    /// frames.
    Tp20,
    /// The K-line, with an OBDLink.
    KLine,
}

/// A unit that answered on this connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OlderUnit {
    pub ecu: Ecu,
    pub way: Way,
    /// Its rate on the K-line, 0 when nobody knows.
    pub baud: u32,
}

impl Job {
    /// Leaves the adapter alone, so a session that borrowed it goes on.
    fn leaves_adapter_alone(&self) -> bool {
        match self {
            // The session itself, or a job that ends it on its own.
            Job::OpenKkl { .. }
            | Job::CloseKkl
            | Job::StartBasicSetting(_)
            | Job::WatchGroup(_)
            | Job::StopBasicSetting
            | Job::ScanAllEcus { .. }
            | Job::ReadAdaptation(_)
            | Job::ActuatorTest
            | Job::Close
            | Job::Shutdown => true,
            // Only noted down, or the end of something that does not run.
            Job::SetForeground(_)
            | Job::WriteState
            | Job::LiveRun(_)
            | Job::StopLive
            | Job::StopVoltagePoll
            | Job::StopRecording
            | Job::PickedModel { .. }
            | Job::GarageSnapshot { .. }
            | Job::ImportCustomCsv(_)
            | Job::CustomPidsRemoved
            | Job::SetOwnValues(_)
            | Job::ApplySettings(_)
            | Job::SetTruck(_)
            | Job::SyncCalibration
            | Job::SetTripRunning(_) => true,
            // It says itself that the K-line comes first.
            #[cfg(desktop)]
            Job::AskedByAi(_) => true,
            _ => false,
        }
    }
}

impl Worker {
    /// The ways to the units of an older VAG car through the adapter of this
    /// connection, the quick one first. Empty when it cannot be lent.
    pub(super) fn older_ways(&self) -> Vec<Way> {
        let mut ways = Vec::new();
        if self.can_link.is_some() || self.truck_connected() || !self.can_lend() {
            return ways;
        }
        if self.may_speak_tp20() {
            ways.push(Way::Tp20);
        }
        if self.elm.is_stn() {
            ways.push(Way::KLine);
        }
        ways
    }

    pub(super) fn unit_answered(&mut self, unit: OlderUnit) {
        self.older_units.retain(|u| u.ecu != unit.ecu);
        self.older_units.push(unit);
    }

    /// Takes the adapter away from OBD.
    fn borrow_adapter(&mut self) -> Result<Vec<Way>, String> {
        if self.obd_ready && self.car_family.is_none() && !self.vin_asked {
            self.read_car_vin();
        }
        let family = self.car_family.as_deref().unwrap_or_default();
        if self.built_by_another || !matches!(family, "" | "VAG") {
            return Err(l(
                "Das verbundene Auto ist kein VW, Audi, Seat oder Skoda mit eigenen Steuergeräten dieser Marken.",
                "The connected car is not a VW, Audi, Seat or Skoda with control units of these brands.",
            )
            .to_string());
        }
        let ways = self.older_ways();
        if !self.obd_ready || ways.is_empty() {
            return Err(l(
                "Der verbundene Adapter kommt an diese Steuergeräte nicht heran. Das geht mit einem OBDLink oder einem KKL-Kabel.",
                "The connected adapter does not reach these control units. That works with an OBDLink or a KKL cable.",
            )
            .to_string());
        }
        self.stop_live();
        self.voltage_timer.stop();
        let port = self.elm.lend_transport().ok_or_else(cable_gone)?;
        self.lent = Some(LentPort::new(port));
        Ok(ways)
    }

    /// Gives the adapter back to OBD, if it was lent.
    pub(super) fn give_back(&mut self) {
        let Some(lent) = self.lent.take() else {
            return;
        };
        let again = lent
            .back()
            .ok_or_else(cable_gone)
            .and_then(|port| self.elm.take_up_again(port));
        if let Err(error) = again {
            self.lose_link(&error);
        }
    }

    /// The next job wants the adapter for itself.
    pub(super) fn make_way(&mut self, job: &Job) {
        if self.lent.is_some() && !job.leaves_adapter_alone() {
            self.close_kkl();
        }
    }

    fn open_way(&self, way: Way) -> Result<Box<dyn VagDiagnosis>, String> {
        let port = self.lent.as_ref().ok_or_else(cable_gone)?.port();
        let sink = self.sink.clone();
        let log: KLineLog =
            Arc::new(move |line: &str| sink.emit("log_line", json!({ "line": line })));
        Ok(match way {
            Way::Tp20 => {
                let link = ElmCanLink::open(port, None)?;
                Box::new(VagTp20::new(Tp20::new(Box::new(link)), Some(log)))
            }
            Way::KLine => {
                let line_log = log.clone();
                let line = StnKLine::open(port, Some(Box::new(move |line: &str| line_log(line))))?;
                let mut units = VagKLine::new(line, Some(log));
                units.set_baud_fallback(true);
                for unit in self.older_units.iter().filter(|u| u.baud != 0) {
                    units.try_first_at(unit.ecu, unit.baud);
                }
                Box::new(units)
            }
        })
    }

    /// Opens a session with one unit, the way it answered before first.
    pub(super) fn open_over_adapter(&mut self, ecu: Ecu) -> Result<Box<dyn VagDiagnosis>, String> {
        let mut ways = self.borrow_adapter()?;
        if let Some(unit) = self.older_units.iter().find(|u| u.ecu == ecu) {
            ways.sort_by_key(|way| *way != unit.way);
        }
        let mut error = String::new();
        for way in ways {
            let opened = self.open_way(way).and_then(|mut unit| {
                unit.connect(ecu)?;
                Ok(unit)
            });
            match opened {
                Ok(unit) => {
                    let baud = unit.baud_of(ecu).unwrap_or(0);
                    self.unit_answered(OlderUnit { ecu, way, baud });
                    return Ok(unit);
                }
                Err(reason) => error = reason,
            }
        }
        self.give_back();
        Err(error)
    }

    /// The search of `scan_all_ecus` through the adapter, one way after the
    /// other. Only reads. Returns how many units answered, how many of them
    /// keep entries, and why there is none.
    pub(super) fn scan_over_adapter(&mut self) -> Result<(i32, i32, String), String> {
        let ways = self.borrow_adapter()?;
        let list = known_ecus();
        let total = list.len() * ways.len();
        self.emit("scan_started", json!({ "total": total, "adapter": true }));
        self.busy(true);
        let mut found: Vec<Ecu> = Vec::new();
        let mut with_faults = 0;
        let mut silence = String::new();
        for (round, &way) in ways.iter().enumerate() {
            if self.cancelled() {
                break;
            }
            let mut units = match self.open_way(way) {
                Ok(units) => units,
                Err(error) => {
                    silence = error;
                    continue;
                }
            };
            for (i, &ecu) in list.iter().enumerate() {
                if self.cancelled() || units.lost() {
                    break;
                }
                if found.contains(&ecu) {
                    continue;
                }
                let ask = Ask {
                    index: round * list.len() + i + 1,
                    total,
                    over_adapter: true,
                    other_way_left: round + 1 < ways.len(),
                    ..Ask::default()
                };
                match self.scan_vag_unit(units.as_mut(), ecu, ask) {
                    Ok(faulty) => {
                        found.push(ecu);
                        with_faults += i32::from(faulty);
                        let baud = units.baud_of(ecu).unwrap_or(0);
                        self.unit_answered(OlderUnit { ecu, way, baud });
                    }
                    Err(error) => silence = error,
                }
            }
            if units.lost() {
                drop(units);
                self.give_back();
                return Ok((found.len() as i32, with_faults, cable_gone()));
            }
        }
        self.give_back();
        if !found.is_empty() {
            silence.clear();
        }
        Ok((found.len() as i32, with_faults, silence))
    }

    /// Starts a session with a unit; one that was heard gets a second try
    /// after a rest, as it is certainly fitted.
    pub(super) fn connect_patiently(
        &self,
        units: &mut dyn VagDiagnosis,
        ecu: Ecu,
    ) -> Result<(), String> {
        let started = units.connect(ecu);
        if started.is_err() && units.heard() && !self.cancelled() {
            sleep_ms(REST_MS);
            return units.connect(ecu);
        }
        started
    }
}
