// BMW's E series on the K-line: the scan over every known module address
// (DS2, KWP2000 in BMW style, BMW-FAST) and clearing one unit or all of
// them, through a K+DCAN cable switched to K-line, a KKL cable or the
// simulated E46 and E60 of caruspex-demo. An OBDLink can do it without such a
// cable. Every job opens the cable, does its work and closes it again;
// nothing stays open between two jobs.
use std::sync::Arc;
use std::sync::atomic::Ordering;

use caruspex_demo::bmw::{BmwCar, BmwSimLine};
use caruspex_i18n::l;
use caruspex_link::introduction::adapter_at_this_rate;
use caruspex_link::{ByteStream, KLineStream};
use caruspex_net::StnBmwLine;
use caruspex_protocols::bmw_kline::{ScanEvent, every_address_plan, scan_plan, unit_kind};
use caruspex_protocols::{BmwKLine, BmwProtocol, BmwUnit};
use serde::Serialize;
use serde_json::json;

use super::link::open_serial_transport;
use super::{J2534_DEVICE_PREFIX, TP20_DEVICE, Worker};
use crate::texts::{args, w};

/// One entry of a BMW fault memory for the page. The page writes "active"
/// or "stored" itself from `present`.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BmwFaultRow {
    pub code: String,
    /// `None` when the unit does not say (DS2).
    pub present: Option<bool>,
    pub detail: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BmwUnitRow {
    pub address: i32,
    /// `EcuKind` as a number.
    pub kind: i32,
    /// "ds2", "kwp2000", "bmw-fast": what the clear job gets back.
    pub protocol: String,
    pub protocol_label: String,
    pub name: String,
    pub identification: String,
    pub faults_read: bool,
    pub faults: Vec<BmwFaultRow>,
    pub note: String,
}

/// "stn:COM3": the serial port of an OBDLink, in the port list of the page.
const STN_PREFIX: &str = "stn:";

/// The rates an OBDLink comes with or is set to, the usual ones first. Over
/// Bluetooth every rate works.
const STN_BAUDS: [u32; 4] = [115_200, 38_400, 9600, 500_000];

/// The K-line through the OBDLink on `device`.
fn open_obdlink(device: &str) -> Result<StnBmwLine, String> {
    for baud in STN_BAUDS {
        let mut port = open_serial_transport(device, baud)?;
        if adapter_at_this_rate(port.as_mut()) {
            return StnBmwLine::open(port, None);
        }
    }
    Err(l(
        "Der Adapter antwortet nicht.",
        "The adapter does not answer.",
    )
    .to_string())
}

fn unit_row(unit: &BmwUnit) -> BmwUnitRow {
    BmwUnitRow {
        address: i32::from(unit.address),
        kind: unit_kind(unit.address, unit.protocol) as i32,
        protocol: unit.protocol.key().to_string(),
        protocol_label: unit.protocol.label().to_string(),
        name: unit.name.clone(),
        identification: unit.identification.clone(),
        faults_read: unit.faults_read,
        faults: unit
            .faults
            .iter()
            .map(|f| BmwFaultRow {
                code: f.code.clone(),
                present: f.present,
                detail: f.detail.clone(),
                text: f.text.clone(),
            })
            .collect(),
        note: unit.note.clone(),
    }
}

impl Worker {
    /// The line for a choice of the BMW page: a serial port with a K+DCAN
    /// or KKL cable, "stn:" and a serial port for an OBDLink, or "sim:e46" /
    /// "sim:e60" for the simulated cars, which keep their fault memory from
    /// job to job.
    fn open_bmw_line(&mut self, device: &str) -> Result<Box<dyn ByteStream>, String> {
        if let Some(car) = BmwCar::from_device(device) {
            if let Some((_, sim)) = self.bmw_sims.iter().find(|(c, _)| *c == car) {
                return Ok(Box::new(sim.connect()));
            }
            let sim = BmwSimLine::new(car);
            let line = sim.connect();
            self.bmw_sims.push((car, sim));
            return Ok(Box::new(line));
        }
        if device.is_empty() || device == TP20_DEVICE || device.starts_with(J2534_DEVICE_PREFIX) {
            return Err(l(
                "Für die BMW-K-Line braucht es ein K+DCAN-Kabel mit Schalter auf K-Line, ein KKL-Kabel oder einen OBDLink an einem COM-Anschluss.",
                "BMW's K-line needs a K+DCAN cable switched to K-line, a KKL cable or an OBDLink on a COM port.",
            )
            .to_string());
        }
        if let Some(port) = device.strip_prefix(STN_PREFIX) {
            // The adapter reads the car over this very port.
            let taken = self
                .elm
                .transport()
                .is_some_and(|t| t.name().split(' ').next() == Some(port));
            if taken {
                return Err(l(
                    "Der OBDLink ist noch mit dem Auto verbunden. Bitte erst die Verbindung trennen.",
                    "The OBDLink is still connected to the car. Please disconnect first.",
                )
                .to_string());
            }
            return Ok(Box::new(open_obdlink(port)?));
        }
        let mut stream = KLineStream::new();
        stream.open_bmw(device)?;
        Ok(Box::new(stream))
    }

    fn bmw_link(&mut self, device: &str) -> Result<BmwKLine<Box<dyn ByteStream>>, String> {
        let line = self.open_bmw_line(device)?;
        let sink = self.sink.clone();
        let log: caruspex_protocols::KLineLog =
            Arc::new(move |m: &str| sink.emit("log_line", json!({ "line": m })));
        Ok(BmwKLine::new(line, Some(log)))
    }

    /// Asks every known address in every protocol that fits it, with `all`
    /// every other address after them. With
    /// `clear` (only after the page asked the user), every unit with
    /// entries is cleared and read again.
    pub(super) fn scan_bmw(&mut self, device: &str, clear: bool, all: bool) {
        self.close_kkl();
        self.cancel.store(false, Ordering::SeqCst);
        self.bmw_found = (device.to_string(), Vec::new());
        let finished = |me: &Self, present: usize, with_faults: usize, error: &str| {
            me.emit(
                "bmw_scan_finished",
                json!({
                    "present": present,
                    "withFaults": with_faults,
                    "cancelled": me.cancelled(),
                    "error": error,
                }),
            );
        };
        let mut link = match self.bmw_link(device) {
            Ok(link) => link,
            Err(error) => {
                finished(self, 0, 0, &error);
                return;
            }
        };
        self.busy(true);
        self.log(args(
            l("BMW-K-Line über %1", "BMW K-line via %1"),
            &[&device],
        ));
        let sink = self.sink.clone();
        let cancel = self.cancel.clone();
        let mut total_sent = false;
        let found = &mut self.bmw_found.1;
        let plan = if all {
            every_address_plan()
        } else {
            scan_plan()
        };
        let result = link.scan_these(&plan, |event| {
            match event {
                ScanEvent::Trying {
                    index,
                    total,
                    protocol,
                    address,
                    name,
                } => {
                    if !total_sent {
                        sink.emit("bmw_scan_started", json!({ "total": total }));
                        total_sent = true;
                    }
                    sink.emit(
                        "bmw_scan_progress",
                        json!({
                            "index": index,
                            "total": total,
                            "name": name,
                            "protocol": protocol.label(),
                            "address": address,
                        }),
                    );
                }
                ScanEvent::Found(unit) => {
                    // Noted at once: the page shows it even if the line fails later.
                    found.push((unit.protocol, unit.address, unit.identification.clone()));
                    sink.emit("bmw_unit", json!({ "row": unit_row(unit) }));
                }
            }
            !cancel.load(Ordering::SeqCst)
        });
        let units = match result {
            Ok(units) => units,
            Err(error) => {
                self.busy(false);
                finished(self, 0, 0, &error);
                return;
            }
        };

        let mut with_faults = units.iter().filter(|u| !u.faults.is_empty()).count();
        if clear && !self.cancelled() {
            for unit in units.iter().filter(|u| !u.faults.is_empty()) {
                if self.cancelled() {
                    break;
                }
                let after = self.clear_one(&mut link, unit.protocol, unit.address);
                if after.is_some_and(|u| u.faults.is_empty()) {
                    with_faults -= 1;
                }
            }
        }
        drop(link.into_stream());
        self.busy(false);
        finished(self, units.len(), with_faults, "");
    }

    /// Clears one unit, reports how it went and sends the unit as it is
    /// afterwards.
    fn clear_one(
        &self,
        link: &mut BmwKLine<Box<dyn ByteStream>>,
        protocol: BmwProtocol,
        address: u8,
    ) -> Option<BmwUnit> {
        let result = link.clear_and_check(protocol, address);
        let (ok, remaining, error) = match &result {
            Ok(unit) => (true, unit.faults.len(), String::new()),
            Err(error) => (false, 0, error.clone()),
        };
        self.emit(
            "bmw_clear_result",
            json!({
                "address": address,
                "protocol": protocol.key(),
                "ok": ok,
                "remaining": remaining,
                "error": error,
            }),
        );
        let unit = result.ok()?;
        self.emit("bmw_unit", json!({ "row": unit_row(&unit) }));
        Some(unit)
    }

    /// Clears one unit, but only if the last scan over the same cable found
    /// it at this address with this protocol, and it still says the same
    /// about itself: the cable may be on another car since. The page asks the
    /// user before it sends this job.
    pub(super) fn clear_bmw_unit(&mut self, device: &str, address: i32, protocol: &str) {
        let (cable, units) = &self.bmw_found;
        let unit = units
            .iter()
            .find(|(p, a, _)| cable == device && p.key() == protocol && i32::from(*a) == address)
            .cloned();
        let not_found = || {
            w(
                "Nicht gesendet: Die letzte Suche hat dieses Steuergerät nicht gefunden. Bitte erst neu suchen.",
                "Not sent: the last scan did not find this control unit. Please scan again first.",
            )
        };
        let opened = match unit {
            Some((protocol, address, identification)) => {
                self.bmw_link(device).and_then(|mut link| {
                    link.is_still(protocol, address, &identification)?
                        .then_some((link, (protocol, address)))
                        .ok_or_else(not_found)
                })
            }
            None => Err(not_found()),
        };
        let (mut link, (protocol, address)) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                self.emit(
                    "bmw_clear_result",
                    json!({
                        "address": address,
                        "protocol": protocol,
                        "ok": false,
                        "remaining": 0,
                        "error": error,
                    }),
                );
                return;
            }
        };
        self.busy(true);
        self.clear_one(&mut link, protocol, address);
        drop(link.into_stream());
        self.busy(false);
    }
}
