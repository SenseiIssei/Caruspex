// The fault memory and what the control unit tells about itself: status and
// faults, clearing (also the persistent way), VIN and freeze frames, and the
// component monitoring of mode 06.
use caruspex_advice::connect_help::LinkKind;
use caruspex_analysis::drive_cycle_guide::{
    drive_cycle_basics, guides_for_incomplete, manufacturer_note,
};
use caruspex_analysis::readiness::readiness_from_status;
use caruspex_analysis::repair::test_of_code;
use caruspex_data::dtc::lookup_dtc;
use caruspex_data::pids::monitor_name;
use caruspex_i18n::{in_units, l};
use caruspex_link::elm327::DEFAULT_SEND_TIMEOUT_MS;
use caruspex_link::timing::sleep_ms;
use caruspex_protocols::VehicleStatus;
use caruspex_protocols::obd2::Fault;
use serde_json::json;

use super::Worker;
use super::convert::{fault_row, monitor_rows, status_row, to_row, typed_code};
use super::health::analysis_status;
use crate::rows::*;
use crate::texts::{args, w};

pub(super) fn not_read(error: &str) -> String {
    args(
        l(
            "Der Fehlerspeicher ließ sich nicht lesen: %1",
            "The fault memory could not be read: %1",
        ),
        &[&error],
    )
}

/// Gives each code the meaning of the brand family. Without one the SAE
/// meaning it was read with stays.
pub(super) fn with_brand_texts(faults: &mut [Fault], family: &str) {
    if family.is_empty() {
        return;
    }
    for f in faults {
        f.text = lookup_dtc(&f.code, family).text;
    }
}

impl Worker {
    /// The fault memory with the meaning each code has for the brand of the
    /// car. The VIN is only asked for when there is a code to look up, and
    /// once per connection.
    pub(super) fn read_brand_faults(&mut self) -> Result<Vec<Fault>, String> {
        let mut faults = self.with_obd(|o| o.read_faults())?;
        if !faults.is_empty() && self.car_family.is_none() && !self.vin_asked {
            self.read_car_vin();
        }
        with_brand_texts(&mut faults, self.code_family());
        Ok(faults)
    }

    pub(super) fn refresh_status_and_faults(&mut self) {
        if self.truck_connected() {
            self.refresh_truck_faults();
            return;
        }
        if !self.obd_ready {
            return;
        }
        self.busy(true);
        let st = self.with_obd(|o| o.read_status());
        self.emit("status", json!({ "row": status_row(&st) }));

        let faults = match self.read_brand_faults() {
            Ok(faults) => Some(faults),
            // A car that only broadcasts its values (Tesla) has no fault
            // memory over OBD; there is nothing to report as unread.
            Err(_) if self.elm.listen_only() && !self.elm.known_lost() => None,
            // A recording started in the middle of a session may hold only
            // live values. There is no ignition to ask about.
            Err(_) if self.facts.kind == LinkKind::Replay => None,
            Err(error) => {
                // "Not read" must not look like "no faults". When it was the
                // link, check_link has closed the connection with its reason.
                self.busy(false);
                self.check_link();
                if self.elm.connected() && !self.interrupted() {
                    self.failed(not_read(&error));
                }
                return;
            }
        };
        if let Some(faults) = faults {
            let new = self.faults_shown(&faults);
            let rows: Vec<FaultRow> = faults.iter().map(fault_row).collect();
            let count = rows.len();
            self.emit("faults", json!({ "rows": rows }));
            self.log(if count == 0 {
                w(
                    "Fehlerspeicher gelesen: kein Eintrag.",
                    "Fault memory read: no entries.",
                )
            } else {
                args(
                    &w(
                        "Fehlerspeicher gelesen: %1 Einträge.",
                        "Fault memory read: %1 entries.",
                    ),
                    &[&count],
                )
            });
            self.report_new_faults(&new);
        }

        let supported = self.with_obd(|o| o.supported_pids());
        self.emit("supported_pids", json!({ "pids": supported }));
        self.learn_supported(&supported);
        if st.valid {
            self.emit_readiness_detail(&st, supported.contains(&0x41));
        }
        self.busy(false);
    }

    /// What goes with the readiness of PID 01: the monitors on this drive
    /// (PID 41, only asked when the car lists it, an unsupported PID costs a
    /// timeout) and, for the monitors still open, how to drive to finish
    /// them, cold start ones first, with the general conditions and the
    /// note that every maker sets its own.
    fn emit_readiness_detail(&mut self, st: &VehicleStatus, has_cycle: bool) {
        let cycle: Vec<CycleMonitorRow> = if has_cycle {
            self.with_obd(|o| o.read_readiness_this_cycle(st))
                .into_iter()
                .map(|m| CycleMonitorRow {
                    name: monitor_name(&m.name),
                    enabled: m.enabled,
                    complete: m.complete,
                })
                .collect()
        } else {
            Vec::new()
        };
        let monitors = readiness_from_status(&analysis_status(st));
        let guides: Vec<MonitorGuideRow> = guides_for_incomplete(&monitors)
            .iter()
            .map(|g| MonitorGuideRow {
                name: g.name.get().to_string(),
                complete: false,
                explanation: g.explanation.get().to_string(),
                drive_pattern: in_units(g.drive_pattern.get()).into_owned(),
                typical_time: g.typical_time.get().to_string(),
                cold_start: g.needs_cold_start,
            })
            .collect();
        let (basics, note) = if guides.is_empty() {
            (String::new(), String::new())
        } else {
            (
                drive_cycle_basics().get().to_string(),
                manufacturer_note().get().to_string(),
            )
        };
        self.emit(
            "readiness_detail",
            json!({ "cycle": cycle, "guides": guides, "basics": basics, "note": note }),
        );
    }

    pub(super) fn clear_faults(&mut self) {
        if self.truck_connected() {
            self.clear_truck_faults();
            return;
        }
        if !self.obd_ready {
            return;
        }
        self.busy(true);
        let result = self.with_obd(|o| o.clear_faults());
        if result.is_ok() {
            self.memory_cleared();
        }
        self.log(match result {
            Ok(()) => w("Fehlerspeicher gelöscht.", "Fault memory cleared."),
            Err(error) => args(
                &w("Löschen fehlgeschlagen: %1", "Clearing failed: %1"),
                &[&error],
            ),
        });
        self.busy(false);
        self.refresh_status_and_faults();
    }

    /// The window still shows the codes from before: it notes them, to see
    /// whether they come back.
    pub(super) fn memory_cleared(&mut self) {
        self.watch.cleared();
        self.unit_faults = None;
        self.emit("memory_cleared", json!({}));
    }

    /// Does the repair hold? Distance and warm-ups since the clearing and
    /// the self tests that judge the cleared codes.
    pub(super) fn check_repairs(&mut self, codes: &[String]) {
        if !self.obd_ready || self.truck_connected() {
            return;
        }
        self.busy(true);
        let st = self.with_obd(|o| o.read_status());
        if !st.valid {
            // Without its self tests a code would pass for one that is
            // watched all the time, and the repair for confirmed.
            self.busy(false);
            return;
        }
        let supported = self.with_obd(|o| o.supported_pids());
        let mut read = |pid| {
            supported
                .contains(&pid)
                .then(|| self.with_obd(|o| o.read_live(pid)))
                .flatten()
                .map(|v| v.value)
        };
        let (distance_km, warm_ups) = (read(0x31), read(0x30));
        let monitors = readiness_from_status(&analysis_status(&st));
        let tests = codes
            .iter()
            .filter_map(|code| {
                let (test, complete) = test_of_code(code, &monitors)?;
                Some(RepairTestRow {
                    code: code.clone(),
                    test: test.get().to_string(),
                    complete,
                })
            })
            .collect();
        self.busy(false);
        let row = RepairCheckRow {
            distance_km,
            warm_ups,
            tests,
        };
        self.emit("repair_check", json!({ "row": row }));
    }

    pub(super) fn read_details(&mut self) {
        if self.truck_connected() {
            self.read_truck_details();
            return;
        }
        if !self.obd_ready {
            return;
        }
        self.busy(true);
        let adapter_key = if !self.route.kind.is_empty() && !self.route.device.is_empty() {
            Some(crate::garage::AdapterKey {
                kind: self.route.kind.clone(),
                device: self.route.device.clone(),
            })
        } else {
            None
        };
        let snapshot = self.garage_snapshot.clone();
        let network_vin = self.network_vin.clone();
        let (id_result, supported_from_id) = {
            let mut probe = super::identify::LiveProbe::new(&mut self.elm, &network_vin);
            let res =
                super::identify::IdentifyRunner::new(&mut probe, &snapshot, adapter_key).run();
            (res, probe.into_supported_pids())
        };
        let vin = if !id_result.vin.is_empty() {
            self.apply_car_vin(&id_result.vin);
            id_result.vin.clone()
        } else {
            self.vin_asked = !self.interrupted();
            String::new()
        };
        if vin.is_empty() && self.link_over() {
            self.busy(false);
            return;
        }
        self.watch.car_is(&vin);
        // Cut short: what little was compared may fit a car of the garage
        // that is not this one, and its history would get the codes. A VIN
        // that was read stands.
        let known = !vin.is_empty() || !self.interrupted();
        // All freeze frames; the first one also goes out the old way for the
        // pages that only know a single frame.
        let frames = self
            .with_obd(|o| o.read_freeze_frames(caruspex_protocols::obd2::DEFAULT_FREEZE_FRAMES))
            .unwrap_or_else(|error| {
                self.log(error);
                Vec::new()
            });
        let frames: Vec<FreezeFrameRow> = frames
            .iter()
            .map(|f| FreezeFrameRow {
                frame: f.frame,
                dtc: f.dtc.clone(),
                full_code: typed_code(&f.dtc, f.failure_type),
                ecu: f.ecu.clone(),
                values: f.values.iter().map(to_row).collect(),
            })
            .collect();
        let (code, rows) = frames
            .first()
            .map(|f| (f.dtc.clone(), f.values.clone()))
            .unwrap_or_default();
        if known {
            let unrecognised = id_result.outcome != "selected";
            self.emit("vehicle_identified", json!(id_result));
            // Asked and not recognised: another car. What the car before
            // left in memory is saved with it and cleared.
            if unrecognised {
                self.leave_for_unrecognised_car();
            }
        }
        self.emit(
            "vehicle_info",
            json!({ "vin": vin, "freezeCode": code, "freezeRows": rows }),
        );
        self.emit("freeze_frames", json!({ "frames": frames }));

        // One reading of the values the start page shows as tiles, so they
        // are not empty until a measurement runs.
        let supported = if supported_from_id.is_empty() {
            self.with_obd(|o| o.supported_pids())
        } else {
            supported_from_id
        };
        self.learn_supported(&supported);
        self.read_tiles();
        self.busy(false);
    }

    pub(super) fn read_monitors(&mut self) {
        if !self.obd_ready {
            self.emit(
                "monitor_results",
                json!({ "rows": [], "note": w("Nicht verbunden.", "Not connected.") }),
            );
            return;
        }
        self.busy(true);
        let id = self.with_obd(|o| o.read_identity());
        self.emit(
            "identity",
            json!({ "vin": id.vin, "calibration": id.calibration_id,
                    "checksum": id.calibration_verification, "ecuName": id.ecu_name }),
        );

        let (results, note) = match self.with_obd(|o| o.read_monitor_results()) {
            Ok(list) => (list, String::new()),
            Err(note) => (Vec::new(), note),
        };
        let rows = monitor_rows(&results);
        let count = rows.len();
        self.emit("monitor_results", json!({ "rows": rows, "note": note }));

        let (tests, oxygen_note) = match self.with_obd(|o| o.read_oxygen_sensor_tests()) {
            Ok(list) => (list, String::new()),
            Err(note) => (Vec::new(), note),
        };
        let oxygen: Vec<OxygenRow> = tests
            .iter()
            .map(|t| OxygenRow {
                name: t.name.clone(),
                sensor: t.sensor,
                value: t.value,
                unit: t.unit.clone(),
            })
            .collect();
        let oxygen_count = oxygen.len();
        self.emit(
            "oxygen_tests",
            json!({ "rows": oxygen, "note": oxygen_note }),
        );

        self.busy(false);
        self.log(args(
            &w(
                "Bauteilüberwachung gelesen: %1 Tests, %2 Sondenprüfungen.",
                "Component monitoring read: %1 tests, %2 O2 sensor tests.",
            ),
            &[&count, &oxygen_count],
        ));
    }

    // Persistent clear over EOBD. Some control units only accept the command
    // right after the connection is established, others need several
    // attempts. That is why the connection is re-established in between.
    pub(super) fn brute_force_clear(&mut self, attempts: i32) {
        if !self.obd_ready {
            self.emit(
                "clear_progress",
                json!({ "line": w("Nicht verbunden.", "Not connected.") }),
            );
            self.emit(
                "clear_finished",
                json!({ "everythingGone": false, "remaining": null }),
            );
            return;
        }
        self.busy(true);
        // `None` as long as nobody could look.
        let mut remaining = None;
        for attempt in 1..=attempts {
            if self.elm.known_lost() || self.interrupted() {
                break;
            }
            let line = |s: String| json!({ "line": s });
            self.emit(
                "clear_progress",
                line(args(
                    &w("Versuch %1 von %2 ...", "Attempt %1 of %2 ..."),
                    &[&attempt, &attempts],
                )),
            );
            let cleared = self.with_obd(|o| o.clear_faults());
            if cleared.is_ok() {
                self.memory_cleared();
            }
            if let Err(error) = cleared {
                self.emit(
                    "clear_progress",
                    line(args(
                        &w(
                            "   Steuergerät quittiert nicht: %1",
                            "   Control unit does not acknowledge: %1",
                        ),
                        &[&error],
                    )),
                );
            }
            sleep_ms(600);

            // A memory that cannot be read back is not an empty one.
            let left = self.with_obd(|o| o.read_faults());
            remaining = left.as_ref().ok().map(Vec::len);
            if left.as_ref().is_ok_and(|left| left.is_empty()) {
                self.emit(
                    "clear_progress",
                    line(w("   Speicher ist leer.", "   Memory is empty.")),
                );
                self.busy(false);
                self.emit(
                    "clear_finished",
                    json!({ "everythingGone": true, "remaining": 0 }),
                );
                self.refresh_status_and_faults();
                return;
            }
            self.emit(
                "clear_progress",
                line(match &left {
                    Ok(left) => args(
                        &w("   noch %1 Einträge", "   %1 entries left"),
                        &[&left.len()],
                    ),
                    Err(error) => format!("   {}", not_read(error)),
                }),
            );

            // From the second failure on, re-establish the connection. Some
            // control units only open the clear window right after waking up.
            if attempt >= 2 && attempt < attempts {
                self.emit(
                    "clear_progress",
                    line(w(
                        "   Verbindung wird neu aufgebaut ...",
                        "   Re-establishing the connection ...",
                    )),
                );
                let _ = self.elm.send("ATZ", 6000);
                sleep_ms(400);
                for command in ["ATE0", "ATL0", "ATS0", "ATH0"] {
                    self.elm.send(command, DEFAULT_SEND_TIMEOUT_MS);
                }
                // The reset can bring back the automatic search, which tries
                // CAN on a car that is on the K-line.
                let protocol = self.elm.protocol_id();
                if protocol != '0' {
                    self.elm
                        .send(&format!("ATSP{protocol}"), DEFAULT_SEND_TIMEOUT_MS);
                }
                self.elm.send("0100", 10000);
                sleep_ms(200);
            }
        }
        self.busy(false);
        self.emit(
            "clear_finished",
            json!({ "everythingGone": false, "remaining": remaining }),
        );
        self.refresh_status_and_faults();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P1127 is a throttle actuator fault at Toyota and a fuel trim limit at
    /// VAG; without the brand neither meaning may show.
    #[test]
    fn faults_get_the_meaning_of_the_brand() {
        let text = |family: &str| {
            let mut faults = vec![Fault {
                code: "P1127".into(),
                text: lookup_dtc("P1127", "").text,
                ..Fault::default()
            }];
            with_brand_texts(&mut faults, family);
            faults.remove(0).text
        };
        assert_eq!(text("TOYOTA"), lookup_dtc("P1127", "TOYOTA").text);
        assert_eq!(text("VAG"), lookup_dtc("P1127", "VAG").text);
        assert_ne!(text("TOYOTA"), text("VAG"));
        assert_ne!(text(""), text("VAG"));
    }
}
