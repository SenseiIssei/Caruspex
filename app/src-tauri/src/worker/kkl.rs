// The VAG pages: KWP1281 over a KKL cable or the K-line of a J2534 device,
// and TP 2.0 on the CAN interface of the connection. Opening a control unit,
// keep-alive, basic settings, adaptation, actuator test and the search over
// all known units.
use std::sync::Arc;
use std::sync::atomic::Ordering;

use caruspex_i18n::l;
use caruspex_link::KLineStream;
use caruspex_link::timing::sleep_ms;
use caruspex_net::{KLineKind, Tp20, open_j2534_kline};
use caruspex_protocols::functions::{
    FunctionState, Port, UnitAt, UnitFunction, Way, does, function_state,
};
use caruspex_protocols::kwp1281::{ecu_name, known_ecus};
use caruspex_protocols::{
    Ecu, KLineProtocol, Kwp1281Fault, MeasuringValue, VagDiagnosis, VagKLine, VagTp20,
    no_basic_setting, second_round_baud,
};
use serde_json::json;

use super::faults::not_read;
use super::{ADAPTER_DEVICE, J2534_DEVICE_PREFIX, KKL_CONNECTION, TP20_DEVICE, Worker};
use crate::rows::*;
use crate::texts::{args, w};

/// Keep-alive of an open KKL or TP 2.0 session.
const KKL_KEEP_ALIVE_MS: u64 = 1000;

/// The fields of a measuring block as rows "Feld 1: ...". An invalid field
/// keeps its number, so the field numbers match the ones of the control unit.
fn measured_rows(values: &[MeasuringValue]) -> Vec<LiveRow> {
    let mut rows = Vec::new();
    for (i, m) in values.iter().enumerate() {
        let index = i as i32 + 1;
        if !m.valid {
            continue;
        }
        rows.push(LiveRow {
            pid: index,
            name: args(&w("Feld %1: %2", "Field %1: %2"), &[&index, &m.label]),
            unit: m.unit.clone(),
            value: m.value,
            ..LiveRow::default()
        });
    }
    rows
}

/// A KKL cable on a phone only reads until somebody has tried it on a car:
/// no clearing, no output test, no basic settings. TP 2.0 is not touched.
fn only_reads(android: bool, on_can: bool, function: UnitFunction) -> bool {
    let (way, port) = match (on_can, android) {
        (true, _) => (Way::Tp20, Port::CanInterface),
        (_, true) => (Way::Kwp1281, Port::KklOnPhone),
        _ => (Way::Kwp1281, Port::KklCable),
    };
    let engine = UnitAt::vag(way, Ecu::Engine.address());
    matches!(
        function_state(engine, function, port),
        Some(FunctionState::OtherAdapter(_))
    )
}

fn only_reads_text() -> String {
    l(
        "Über ein KKL-Kabel am Android-Handy liest Caruspex vorerst nur. Löschen, Stellgliedtest und Grundeinstellung gehen am PC oder Mac.",
        "Over a KKL cable on an Android phone Caruspex only reads for now. Clearing, the output test and basic settings work on a PC or Mac.",
    )
    .to_string()
}

/// The adapter of the connection only reads there as well: no older car was
/// ever cleared or set through one.
fn adapter_only_reads_text() -> String {
    l(
        "Über den verbundenen Adapter liest Caruspex hier nur. Löschen, Stellgliedtest und Grundeinstellung gehen mit einem KKL-Kabel am PC oder Mac.",
        "Through the connected adapter Caruspex only reads here. Clearing, the output test and basic settings work with a KKL cable on a PC or Mac.",
    )
    .to_string()
}

/// How one unit of a search is asked.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ask {
    /// Its place in the search, from 1.
    pub index: usize,
    pub total: usize,
    /// The second round.
    pub again: bool,
    pub clear_attempts: i32,
    /// Through the adapter of the connection (worker/lent.rs).
    pub over_adapter: bool,
    /// The unit is asked another way later: its silence says nothing yet.
    pub other_way_left: bool,
}

/// Why a scan ended in the middle.
pub(super) fn cable_gone() -> String {
    l(
        "Die Verbindung zum Adapter ist weg.",
        "The connection to the adapter is gone.",
    )
    .to_string()
}

/// The K-line behind a serial port or "j2534:<driver>", for any unit. The
/// name of a PassThru device comes along.
pub(super) fn open_vag_line(
    device: &str,
    log: Option<caruspex_protocols::KLineLog>,
) -> Result<(Box<dyn VagDiagnosis>, Option<String>), String> {
    // The simulated Audi A2 of the first test.
    #[cfg(test)]
    if let Some(fault) = caruspex_demo::a2::A2Fault::from_device(device) {
        let line = caruspex_demo::a2::A2Line::new(fault);
        super::tests::A2_REQUESTS.with(|all| all.borrow_mut().push(line.changing_requests()));
        let stream = caruspex_link::TimedKLine::new(line, 9600);
        return Ok((Box::new(VagKLine::new(stream, log)), None));
    }
    if let Some(driver) = device.strip_prefix(J2534_DEVICE_PREFIX) {
        let (stream, name) = open_j2534_kline(driver, KLineKind::Iso9141, 9600)?;
        let mut vag = VagKLine::new(stream, log);
        vag.set_baud_fallback(true);
        return Ok((Box::new(vag), Some(name)));
    }
    #[cfg(target_os = "android")]
    let stream = KLineStream::over(crate::android::open_kkl_cable(device, 9600)?, 9600);
    #[cfg(not(target_os = "android"))]
    let stream = {
        let mut stream = KLineStream::new();
        stream.open(device, 9600)?;
        stream
    };
    // Some units answer at 10400 baud after the wake-up address (Audi A6
    // C5 1.8T, issue 69); the session tries it when the sync byte comes
    // garbled and keeps the rate per address.
    let mut vag = VagKLine::new(stream, log);
    vag.set_baud_fallback(true);
    Ok((Box::new(vag), None))
}

impl Worker {
    /// Whether this way to the car leaves the function out although another
    /// one has it, from the table of functions. What a single unit does not
    /// do, its driver refuses. The adapter of the connection never does more
    /// than read here.
    pub(super) fn kkl_only_reads(&self, function: UnitFunction) -> bool {
        self.lent.is_some() || only_reads(cfg!(target_os = "android"), self.kkl_on_can, function)
    }

    fn why_only_reads(&self) -> String {
        if self.lent.is_some() {
            adapter_only_reads_text()
        } else {
            only_reads_text()
        }
    }

    /// The VAG session for a choice of the port lists: a serial port with a
    /// KKL cable, "j2534:<driver>" for the K-line of a PassThru device, or
    /// "tp20" for TP 2.0 on the CAN interface of the current connection.
    fn open_vag_unit(
        &mut self,
        device: &str,
        log: Option<caruspex_protocols::KLineLog>,
    ) -> Result<Box<dyn VagDiagnosis>, String> {
        if device == TP20_DEVICE {
            let Some(shared) = self.can_link.clone() else {
                return Err(l(
                    "Für TP 2.0 erst über eine CAN-Schnittstelle (J2534, SLCAN, SocketCAN) mit dem Auto verbinden.",
                    "For TP 2.0, connect to the car through a CAN interface (J2534, SLCAN, SocketCAN) first.",
                )
                .to_string());
            };
            self.kkl_on_can = true;
            let tp20 = Tp20::new(Box::new(shared));
            self.log(args(
                l("TP 2.0 über %1", "TP 2.0 via %1"),
                &[&caruspex_link::MessageLink::name(&tp20)],
            ));
            return Ok(Box::new(VagTp20::new(tp20, log)));
        }
        self.kkl_on_can = false;
        let (vag, name) = open_vag_line(device, log)?;
        if let Some(name) = name {
            self.log(args(l("K-Line über %1", "K-line via %1"), &[&name]));
        }
        Ok(vag)
    }

    pub(super) fn open_kkl(&mut self, device: &str, ecu_address: i32) {
        self.close_kkl();
        self.busy(true);
        self.kkl_message(
            if device == TP20_DEVICE {
                l(
                    "Öffne den TP-2.0-Kanal zum Steuergerät ...",
                    "Opening the TP 2.0 channel to the control unit ...",
                )
                .to_string()
            } else if device == ADAPTER_DEVICE {
                l(
                    "Frage das Steuergerät über den verbundenen Adapter. Live-Werte pausieren so lange ...",
                    "Asking the control unit through the connected adapter. Live values pause meanwhile ...",
                )
                .to_string()
            } else {
                w(
                    "Wecke das Steuergerät mit der 5-Baud-Adresse, das dauert etwa drei Sekunden ...",
                    "Waking the control unit with the 5-baud address, this takes about three seconds ...",
                )
            },
            false,
        );

        let sink = self.sink.clone();
        let log: caruspex_protocols::KLineLog =
            Arc::new(move |m: &str| sink.emit("log_line", json!({ "line": m })));
        let ecu = Ecu::from_address(ecu_address.clamp(0, 255) as u8);
        self.tell_kkl_unit(Some(ecu));
        let opened = if device == ADAPTER_DEVICE {
            self.open_over_adapter(ecu)
        } else {
            self.open_vag_unit(device, Some(log)).and_then(|mut kwp| {
                kwp.connect(ecu)?;
                Ok(kwp)
            })
        };
        let kwp = match opened {
            Ok(kwp) => kwp,
            Err(error) => {
                self.kkl_on_can = false;
                self.busy(false);
                self.emit(
                    "kkl_connected",
                    json!({ "connected": false, "identification": "" }),
                );
                self.kkl_message(error, true);
                return;
            }
        };

        let identification: Vec<String> = kwp
            .identification()
            .iter()
            .map(|l| l.trim().to_string())
            .collect();
        let protocol_name = kwp.protocol_name();
        let is_kwp2000 = kwp.protocol() == KLineProtocol::Kwp2000;
        self.kwp = Some(kwp);
        // Without traffic the control unit closes the session after a few
        // seconds; basic settings keep it busy on their own.
        self.kkl_keep_alive_timer.set_interval(KKL_KEEP_ALIVE_MS);
        self.kkl_keep_alive_timer.start();
        self.busy(false);
        self.emit(
            "kkl_connected",
            json!({ "connected": true, "identification": identification.join("  |  ") }),
        );
        self.emit(
            "kkl_protocol",
            json!({ "protocolName": protocol_name, "isKwp2000": is_kwp2000 }),
        );
        // Over KWP2000 there is nothing to start.
        let text = if is_kwp2000 {
            w("Verbunden mit %1 über %2.", "Connected to %1 via %2.")
        } else {
            w(
                "Verbunden mit %1 über %2. Vor dem Start die Punkte oben prüfen.",
                "Connected to %1 via %2. Check the points above before starting.",
            )
        };
        self.kkl_message(args(&text, &[&ecu_name(ecu), &protocol_name]), false);
        self.log(format!("{protocol_name}: {}", identification.join(" / ")));
    }

    pub(super) fn close_kkl(&mut self) {
        self.end_session();
        self.give_back();
    }

    fn end_session(&mut self) {
        self.stop_basic_setting();
        self.kkl_keep_alive_timer.stop();
        // Signing off happens in disconnect, the port closes when it is dropped.
        if let Some(mut kwp) = self.kwp.take() {
            kwp.disconnect();
        }
        self.kkl_on_can = false;
        self.emit(
            "kkl_connected",
            json!({ "connected": false, "identification": "" }),
        );
    }

    pub(super) fn kkl_connected(&self) -> bool {
        self.kwp.as_ref().is_some_and(|k| k.connected())
    }

    /// The CAN interface of the connection goes away: a TP 2.0 session on it
    /// ends first.
    pub(super) fn forget_can_link(&mut self) {
        if self.kkl_on_can || self.lent.is_some() {
            self.end_session();
        }
        // The connection is over: nothing goes back to OBD.
        self.lent = None;
        self.can_link = None;
        self.forget_truck();
    }

    pub(super) fn kkl_keep_alive_tick(&mut self) {
        if self.basic_setting_timer.active {
            return; // the measuring block requests keep it open
        }
        if !self.kkl_connected() {
            self.kkl_keep_alive_timer.stop();
            return;
        }
        if let Some(Err(error)) = self.kwp.as_mut().map(|k| k.keep_alive()) {
            self.close_kkl();
            self.kkl_message(error, true);
        }
    }

    /// Shows the values of a measuring block again and again. Only reads: it
    /// never starts the basic settings of the block.
    pub(super) fn watch_group(&mut self, group: i32) {
        if !self.kkl_connected() {
            self.kkl_message(
                w(
                    "Erst das KKL-Kabel verbinden.",
                    "Connect the KKL cable first.",
                ),
                true,
            );
            return;
        }
        self.basic_setting_group = group;
        self.basic_setting_watch = true;
        self.basic_setting_timer
            .set_interval(self.settings.basic_setting_interval_ms.max(0) as u64);
        self.basic_setting_timer.start();
        self.kkl_message(
            args(
                &w(
                    "Messwertblock %1 wird gelesen, am Auto wird nichts verändert.",
                    "Reading measuring block %1, nothing on the car is changed.",
                ),
                &[&group],
            ),
            false,
        );
    }

    pub(super) fn start_basic_setting(&mut self, group: i32) {
        if !self.kkl_connected() {
            self.kkl_message(
                w(
                    "Erst das KKL-Kabel verbinden.",
                    "Connect the KKL cable first.",
                ),
                true,
            );
            return;
        }
        if self.kkl_only_reads(UnitFunction::BasicSetting) {
            self.kkl_message(self.why_only_reads(), true);
            return;
        }
        // The driver refuses it as well; asked here, nothing says it runs.
        if self
            .kwp
            .as_ref()
            .and_then(|k| Way::on_k_line(k.protocol()))
            .is_some_and(|way| {
                let engine = UnitAt::vag(way, Ecu::Engine.address());
                !does(engine, UnitFunction::BasicSetting)
            })
        {
            self.kkl_message(no_basic_setting(), true);
            return;
        }
        self.basic_setting_group = group;
        self.basic_setting_watch = false;
        // The control unit drops out of basic settings if nothing arrives for
        // about a second. We ask considerably more often.
        self.basic_setting_timer
            .set_interval(self.settings.basic_setting_interval_ms.max(0) as u64);
        self.basic_setting_timer.start();
        self.kkl_message(
            args(
                &w(
                    "Grundeinstellung im Messwertblock %1 läuft. Gaspedal nicht antippen.",
                    "Basic settings running in measuring block %1. Don't touch the accelerator pedal.",
                ),
                &[&group],
            ),
            false,
        );
        self.log(args(
            &w(
                "Grundeinstellung Block %1 gestartet",
                "Basic settings block %1 started",
            ),
            &[&group],
        ));
    }

    pub(super) fn stop_basic_setting(&mut self) {
        if self.basic_setting_timer.active {
            self.basic_setting_timer.stop();
            if self.basic_setting_watch {
                self.kkl_message(String::new(), false);
                return;
            }
            self.kkl_message(
                w("Grundeinstellung beendet.", "Basic settings finished."),
                false,
            );
            self.log(w("Grundeinstellung beendet", "Basic settings finished"));
        }
    }

    pub(super) fn basic_setting_tick(&mut self) {
        if !self.kkl_connected() {
            self.stop_basic_setting();
            return;
        }
        let group = self.basic_setting_group.clamp(0, 255) as u8;
        let watch = self.basic_setting_watch;
        let result = self.kwp.as_mut().map(|k| {
            if watch {
                k.read_group(group)
            } else {
                k.basic_setting(group)
            }
        });
        match result {
            Some(Ok(measured)) => {
                let rows = measured_rows(&measured);
                self.emit(
                    "basic_setting_values",
                    json!({ "values": rows, "watch": watch }),
                );
            }
            Some(Err(error)) => {
                self.stop_basic_setting();
                self.kkl_message(error, true);
            }
            None => self.stop_basic_setting(),
        }
    }

    // Searches all known control units one after another. Each attempt takes
    // a few seconds because of the 5-baud wake-up address; for control units
    // that are not fitted, the time spent waiting for a reply comes on top.
    pub(super) fn scan_all_ecus(&mut self, device: &str, clear_attempts: i32) {
        if device == KKL_CONNECTION {
            // All of them: a unit that stayed silent before may have faults.
            self.scan_units_over_kkl(clear_attempts, &[]);
            return;
        }
        self.kkl_units = None;
        self.close_kkl();
        self.cancel.store(false, Ordering::SeqCst);
        if device == ADAPTER_DEVICE {
            // Whatever the page asked for, nothing is cleared this way.
            let (present, with_faults, error) = match self.scan_over_adapter() {
                Ok(result) => result,
                Err(error) => {
                    self.kkl_message(error.clone(), true);
                    (0, 0, error)
                }
            };
            self.busy(false);
            self.emit(
                "scan_finished",
                json!({ "present": present, "withFaults": with_faults, "cancelled": self.cancelled(), "error": error }),
            );
            return;
        }

        let mut probe = match self.open_vag_unit(device, None) {
            Ok(probe) => probe,
            Err(error) => {
                self.kkl_on_can = false;
                self.kkl_message(error.clone(), true);
                self.emit(
                    "scan_finished",
                    json!({ "present": 0, "withFaults": 0, "cancelled": false, "error": error }),
                );
                return;
            }
        };
        // The page has no such button there; this is the lock behind it.
        let clear_attempts = if self.kkl_only_reads(UnitFunction::ClearFaults) {
            0
        } else {
            clear_attempts
        };
        let (present, with_faults, silence) = self.scan_vag_units(probe.as_mut(), clear_attempts);
        drop(probe);
        self.kkl_on_can = false;
        self.busy(false);
        self.emit(
            "scan_finished",
            json!({ "present": present, "withFaults": with_faults, "cancelled": self.cancelled(), "error": silence }),
        );
    }

    /// The search of [`Self::scan_all_ecus`] on an open way to the car:
    /// every known unit, then a second round for an engine, ABS or air
    /// conditioning that stayed silent (issues 133 and 69), on the K-line
    /// only and only when some unit answered at all. Returns how many units
    /// answered, how many of them keep entries in their memory, and what the
    /// first one asked failed with when none answered.
    ///
    /// The second round makes the scan longer: `scan_progress` then counts
    /// on past the first total, with `again` set, and the unit's row comes
    /// a second time in `scan_ecu_result`, to replace the first one.
    pub(super) fn scan_vag_units(
        &mut self,
        probe: &mut dyn VagDiagnosis,
        clear_attempts: i32,
    ) -> (i32, i32, String) {
        self.ask_vag_units(probe, known_ecus(), clear_attempts)
    }

    /// The same for the units of `list` only.
    pub(super) fn ask_vag_units(
        &mut self,
        probe: &mut dyn VagDiagnosis,
        list: &[Ecu],
        clear_attempts: i32,
    ) -> (i32, i32, String) {
        let total = list.len();
        self.tell_kkl_scan("scan_started", json!({ "total": total }));
        self.busy(true);

        let mut present = 0i32;
        let mut with_faults = 0i32;
        let mut silence = String::new();
        // At most the three units with a second round.
        let mut silent: Vec<(Ecu, u32)> = Vec::new();
        for (i, &ecu) in list.iter().enumerate() {
            if self.cancelled() {
                break;
            }
            let ask = Ask {
                index: i + 1,
                total,
                clear_attempts,
                ..Ask::default()
            };
            match self.scan_vag_unit(probe, ecu, ask) {
                Ok(faulty) => {
                    present += 1;
                    with_faults += i32::from(faulty);
                }
                Err(error) => {
                    if silence.is_empty() {
                        silence = error;
                    }
                    silent.extend(second_round_baud(ecu).map(|baud| (ecu, baud)));
                }
            }
            // The rest was never asked: "none reports a fault" would be wrong.
            if probe.lost() {
                return (present, with_faults, cable_gone());
            }
        }
        // With the ignition off or a wrong cable a second round would only
        // cost time. By now the unit has rested while the others were asked.
        // Over TP 2.0 there is no baud rate to change, so no second round.
        if present == 0 || self.cancelled() {
            if present > 0 {
                silence.clear();
            }
            return (present, with_faults, silence);
        }
        silent.retain(|&(ecu, baud)| probe.try_first_at(ecu, baud));
        let longer = total + silent.len();
        for (i, &(ecu, _)) in silent.iter().enumerate() {
            if self.cancelled() {
                break;
            }
            let ask = Ask {
                index: total + i + 1,
                total: longer,
                again: true,
                clear_attempts,
                ..Ask::default()
            };
            if let Ok(faulty) = self.scan_vag_unit(probe, ecu, ask) {
                present += 1;
                with_faults += i32::from(faulty);
            }
            if probe.lost() {
                return (present, with_faults, cable_gone());
            }
        }
        (present, with_faults, String::new())
    }

    /// Wakes one unit of the search, reads it, clears it if asked and
    /// reports its row. The error if it did not answer, otherwise whether
    /// it still keeps entries.
    pub(super) fn scan_vag_unit(
        &mut self,
        probe: &mut dyn VagDiagnosis,
        ecu: Ecu,
        ask: Ask,
    ) -> Result<bool, String> {
        let clear_attempts = ask.clear_attempts;
        let mut row = EcuScanRow {
            address: i32::from(ecu.address()),
            name: ecu_name(ecu).to_string(),
            ..EcuScanRow::default()
        };
        self.tell_kkl_scan(
            "scan_progress",
            json!({
                "ecuName": row.name,
                "index": ask.index,
                "total": ask.total,
                "address": row.address,
                "again": ask.again,
            }),
        );

        self.tell_kkl_unit(Some(ecu));
        let started = if ask.over_adapter {
            self.connect_patiently(probe, ecu)
        } else {
            probe.connect(ecu)
        };
        if let Err(error) = started {
            if ask.other_way_left && !probe.lost() {
                return Err(error);
            }
            row.present = false;
            // A unit that answered is fitted, and so are engine and ABS in
            // every car (issue 133): then the reason, not a guess.
            row.note = if probe.lost() {
                cable_gone()
            } else if probe.heard() || matches!(ecu, Ecu::Engine | Ecu::Abs) {
                error.lines().next().unwrap_or_default().to_string()
            } else {
                w(
                    "meldet sich nicht, vermutlich nicht verbaut",
                    "does not respond, probably not fitted",
                )
            };
            if probe.heard() {
                self.keep_kkl_unit(&row, &[], &[], 0);
            }
            self.tell_kkl_scan("scan_ecu_result", json!({ "row": row }));
            return Err(error);
        }

        row.present = true;
        row.way = if self.kkl_on_can {
            Way::Tp20.key()
        } else {
            Way::on_k_line(probe.protocol()).map_or("", Way::key)
        };
        let blocks = probe.identification();
        let identification: Vec<&str> = blocks.iter().map(|l| l.trim()).collect();
        row.identification = format!(
            "[{}]  {}",
            probe.protocol_name(),
            identification.join("  |  ")
        );

        let mut entries = Vec::new();
        match probe.read_faults() {
            Ok(faults) => {
                entries.clone_from(&faults);
                row.faults = fault_rows(&faults);
                row.faults_read = true;
                row.note = if row.faults.is_empty() {
                    w("kein Eintrag", "no entries")
                } else {
                    args(&w("%1 Einträge", "%1 entries"), &[&row.faults.len()])
                };

                // Persistent clear: read back after every attempt. Some
                // control units only accept the clear command on the second
                // try. Stop ends it: no clear goes out after that.
                if clear_attempts > 0 && !faults.is_empty() {
                    let mut cleared = false;
                    let mut left = None;
                    let mut attempt = 1;
                    while attempt <= clear_attempts && !cleared && !self.cancelled() {
                        self.emit(
                            "clear_progress",
                            json!({ "line": args(&w("%1: lösche, Versuch %2 von %3", "%1: clearing, attempt %2 of %3"), &[&row.name, &attempt, &clear_attempts]) }),
                        );
                        if let Err(error) = probe.clear_faults() {
                            self.emit(
                                "clear_progress",
                                json!({ "line": args(&w("   abgelehnt: %1", "   rejected: %1"), &[&error]) }),
                            );
                            sleep_ms(300);
                            attempt += 1;
                            continue;
                        }
                        self.kkl_unit_cleared(ecu);
                        sleep_ms(400);
                        let rest = probe.read_faults();
                        cleared = rest.as_ref().is_ok_and(|rest| rest.is_empty());
                        left = Some(rest);
                        attempt += 1;
                    }
                    // What is in the memory now, not what was before.
                    let unread = match left {
                        Some(Ok(rest)) => {
                            row.faults = fault_rows(&rest);
                            entries = rest;
                            None
                        }
                        Some(Err(error)) => {
                            row.faults.clear();
                            entries.clear();
                            row.faults_read = false;
                            Some(not_read(&error))
                        }
                        None => None,
                    };
                    if cleared {
                        row.faults.clear();
                        row.note = w("gelöscht", "cleared");
                        self.emit(
                            "clear_progress",
                            json!({ "line": args(&w("   %1: leer", "   %1: empty"), &[&row.name]) }),
                        );
                    } else if let Some(note) = unread {
                        self.emit(
                            "clear_progress",
                            json!({ "line": format!("   {}: {note}", row.name) }),
                        );
                        row.note = note;
                    } else if self.cancelled() {
                        row.note = args(&w("%1 Einträge", "%1 entries"), &[&row.faults.len()]);
                    } else {
                        row.note = args(
                            &w(
                                "%1 Einträge, Löschen ohne Wirkung",
                                "%1 entries, clearing had no effect",
                            ),
                            &[&row.faults.len()],
                        );
                        self.emit(
                            "clear_progress",
                            json!({ "line": args(&w("   %1: bleibt bestehen, die Ursache ist noch da", "   %1: remains, the cause is still present"), &[&row.name]) }),
                        );
                    }
                }
            }
            Err(error) => row.note = error,
        }
        probe.disconnect();
        let faulty = !row.faults.is_empty();
        let baud = probe.baud_of(ecu).unwrap_or(0);
        self.keep_kkl_unit(&row, &blocks, &entries, baud);
        self.tell_kkl_scan("scan_ecu_result", json!({ "row": row }));
        Ok(faulty)
    }

    pub(super) fn read_adaptation_channel(&mut self, channel: i32) {
        if !self.kkl_connected() {
            self.kkl_message(
                w(
                    "Erst das KKL-Kabel verbinden.",
                    "Connect the KKL cable first.",
                ),
                true,
            );
            return;
        }
        self.busy(true);
        let result = self
            .kwp
            .as_mut()
            .map(|k| k.read_adaptation(channel.clamp(0, 255) as u8));
        match result {
            Some(Ok(value)) => {
                self.busy(false);
                self.emit(
                    "adaptation_result",
                    json!({ "channel": channel, "value": value }),
                );
                self.kkl_message(
                    args(
                        &w(
                            "Anpassungskanal %1 steht auf %2.",
                            "Adaptation channel %1 is set to %2.",
                        ),
                        &[&channel, &value],
                    ),
                    false,
                );
            }
            Some(Err(error)) => {
                self.busy(false);
                self.kkl_message(error, true);
            }
            None => self.busy(false),
        }
    }

    pub(super) fn run_actuator_test(&mut self) {
        if !self.kkl_connected() {
            self.kkl_message(
                w(
                    "Erst das KKL-Kabel verbinden.",
                    "Connect the KKL cable first.",
                ),
                true,
            );
            return;
        }
        if self.kkl_only_reads(UnitFunction::OutputTest) {
            self.kkl_message(self.why_only_reads(), true);
            return;
        }
        self.busy(true);
        let result = self.kwp.as_mut().map(|k| k.actuator_test());
        self.busy(false);
        match result {
            Some(Ok(actuator)) => self.emit("actuator_result", json!({ "actuator": actuator })),
            Some(Err(error)) => self.kkl_message(error, true),
            None => {}
        }
    }
}

fn fault_rows(faults: &[Kwp1281Fault]) -> Vec<FaultRow> {
    faults
        .iter()
        .map(|f| FaultRow {
            code: format!("{:05}", f.code),
            full_code: if f.detail == 0 {
                String::new()
            } else {
                f.full_code()
            },
            kind: if f.sporadic {
                w("sporadisch", "intermittent")
            } else {
                w("gespeichert", "stored")
            },
            text: f.text.clone(),
            throttle_related: false,
            stored: !f.sporadic,
            permanent: false,
            ..FaultRow::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{UnitFunction, only_reads};

    #[test]
    fn a_cable_on_a_phone_only_reads() {
        for function in [
            UnitFunction::ClearFaults,
            UnitFunction::BasicSetting,
            UnitFunction::OutputTest,
        ] {
            assert!(only_reads(true, false, function));
            assert!(
                !only_reads(true, true, function),
                "TP 2.0 over Wi-Fi stays as it was"
            );
            assert!(
                !only_reads(false, false, function),
                "nothing changes on a computer"
            );
        }
        assert!(!only_reads(true, false, UnitFunction::ReadFaults));
    }
}
