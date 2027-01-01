// The health check (modes 06, 05 and 09 in one go) and the inputs of the
// analysis it shares with the used car check.
use std::sync::Arc;
use std::sync::atomic::Ordering;

use caruspex_analysis::common::{FuelType, Level};
use caruspex_analysis::drive_cycle_guide::drive_cycle_guide;
use caruspex_analysis::health_check::{self, HealthInput};
use caruspex_analysis::inputs as ai;
use caruspex_data::dtc::{driving_advice, lookup_dtc};
use caruspex_data::severity::Severity;
use caruspex_i18n::in_units;
use caruspex_link::timing::{now_ms, pace, sleep_ms};
use caruspex_protocols::{Fault, VehicleStatus};
use caruspex_vehicles::vin::{decode_vin, system_year};
use caruspex_vehicles::{catalog, engines};
use serde_json::json;

use super::convert::{
    fault_row, is_permanent_kind, is_stored_kind, light, monitor_rows, status_row, to_row,
};
use super::{Worker, clock};
use crate::rows::*;
use crate::texts::{args, w};

const PID_VOLTAGE: i32 = 0x42;

pub(super) fn analysis_fault(f: &Fault) -> ai::Fault {
    ai::Fault {
        code: f.code.clone(),
        kind: f.kind.clone(),
        text: f.text.clone(),
        throttle_related: f.throttle_related,
    }
}

pub(super) fn analysis_status(st: &VehicleStatus) -> ai::VehicleStatus {
    ai::VehicleStatus {
        mil_on: st.mil_on,
        fault_count: st.fault_count,
        readiness: st
            .readiness
            .iter()
            .map(|i| ai::ReadinessItem {
                name: i.name.clone(),
                ready: i.ready,
            })
            .collect(),
        valid: st.valid,
        compression_ignition: st.compression_ignition,
    }
}

/// How urgent a fault code is, from the database, in the same three steps as
/// "what to do". Permanent codes count as confirmed. The family is that of
/// the car's brand, empty when it is not known.
pub(super) fn dtc_level(code: &str, family: &str, kind: &str) -> Level {
    match lookup_dtc(code, family).severity {
        Severity::Critical => Level::Critical,
        s if s.look_soon(is_confirmed_kind(kind)) => Level::Warning,
        _ => Level::Info,
    }
}

fn is_confirmed_kind(kind: &str) -> bool {
    is_stored_kind(kind) || is_permanent_kind(kind)
}

/// The sentence about driving with a fault of the brakes, the steering or an
/// airbag, the same as in "what to do", or with misfires, the same as in the
/// fault memory; `None` for the other parts.
pub(super) fn dtc_safety(code: &str, family: &str, kind: &str) -> Option<String> {
    let info = lookup_dtc(code, family);
    let soon = info.severity.look_soon(is_confirmed_kind(kind));
    driving_advice(&info, soon)
}

/// Target values for the health check from the engine codes of the car's
/// generation (caruspex_vehicles::engines). The fuel from PID 51 picks petrol
/// or diesel; without it the engines of the generation must agree. So must
/// the models when the VIN fits several and the owner has not `picked` one.
pub(super) fn engine_limits(
    vin: &str,
    picked: &str,
    fuel: FuelType,
) -> Option<health_check::EngineLimits> {
    let info = decode_vin(vin, system_year());
    if !info.valid {
        return None;
    }
    let found = catalog::match_vin(&info);
    let cars = found.candidates(picked);
    // Without a guess (brand and year only) there are no target values.
    if found.generation.is_none() && cars.len() != 1 {
        return None;
    }
    let fuel = match fuel {
        FuelType::Petrol => Some(engines::EngineFuel::Petrol),
        FuelType::Diesel => Some(engines::EngineFuel::Diesel),
        _ => None,
    };
    let (t, mut codes) = engines::targets_for(cars.first()?, fuel)?;
    for g in &cars[1..] {
        let (theirs, more) = engines::targets_for(g, fuel)?;
        if theirs != t {
            return None;
        }
        for code in more {
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
    }
    Some(health_check::EngineLimits {
        codes: engines::codes_text(&codes),
        idle_min: t.idle_min,
        idle_max: t.idle_max,
        coolant_hot: t.coolant_hot,
    })
}

pub(super) fn analysis_monitor(r: &caruspex_protocols::MonitorResult) -> ai::MonitorResult {
    ai::MonitorResult {
        test_id: r.test_id,
        component_id: r.component_id,
        name: r.name.clone(),
        component: r.component.clone(),
        value: r.value,
        minimum: r.minimum,
        maximum: r.maximum,
        unit: r.unit.clone(),
        has_minimum: r.has_minimum,
        has_maximum: r.has_maximum,
        passed: r.passed,
    }
}

impl Worker {
    // Modes 06, 05 and 09 in one go: everything the control unit reveals
    // about itself and its running self-tests.
    pub(super) fn run_health_check(&mut self, seconds: i32) {
        let _check = self.begin_demo_check();
        if self.truck_connected() {
            self.run_truck_health_check(seconds);
            return;
        }
        if !self.obd_ready {
            self.failed(w(
                "Für den Gesundheitscheck erst verbinden.",
                "Connect first to run the health check.",
            ));
            return;
        }
        self.stop_live();
        self.cancel.store(false, Ordering::SeqCst);
        self.busy(true);
        let mut input = HealthInput::default();
        let progress = |me: &Self, step: String, percent: i32| {
            me.emit(
                "health_progress",
                json!({ "step": step, "percent": percent }),
            );
        };

        progress(
            self,
            w(
                "Bereitschaft und Fehlerlampe",
                "Readiness and check engine light",
            ),
            4,
        );
        let st = self.with_obd(|o| o.read_status());
        input.set_status(&analysis_status(&st));
        self.emit("status", json!({ "row": status_row(&st) }));

        progress(self, w("Fehlerspeicher", "Fault memory"), 10);
        let read = self.read_brand_faults();
        // "Not read" is a different finding from "no faults" (faultsRead =
        // error.empty() in Session.cpp).
        input.faults_read = read.is_ok();
        let faults = read.unwrap_or_default();
        input.faults = faults.iter().map(analysis_fault).collect();
        if input.faults_read {
            let new = self.faults_shown(&faults);
            let rows: Vec<FaultRow> = faults.iter().map(fault_row).collect();
            self.emit("faults", json!({ "rows": rows }));
            self.report_new_faults(&new);
        }
        let family = self.code_family().to_string();
        let of_advice = family.clone();
        input.fault_level = Some(Arc::new(move |f: &ai::Fault| {
            dtc_level(&f.code, &family, &f.kind)
        }));
        input.fault_advice = Some(Arc::new(move |f: &ai::Fault| {
            dtc_safety(&f.code, &of_advice, &f.kind)
        }));

        progress(
            self,
            w(
                "Bauteilprüfung (Modus 06)",
                "Component monitoring (mode 06)",
            ),
            18,
        );
        let monitors = self.with_obd(|o| o.read_monitor_results());
        if self.link_over() {
            // Nothing of what follows would get an answer either.
            self.busy(false);
            return;
        }
        // An error is not "all tests passed".
        input.monitor_results_read = monitors.is_ok();
        let results = monitors.unwrap_or_default();
        input.monitor_results = results.iter().map(analysis_monitor).collect();
        // The garage keeps them, to see a value move towards its limit.
        if !results.is_empty() {
            self.emit(
                "monitor_results",
                json!({ "rows": monitor_rows(&results), "note": "" }),
            );
        }

        if let Some(fuel) = self.with_obd(|o| o.read_live(0x51)) {
            input.fuel = health_check::fuel_type_from_obd(fuel.value as i32);
        }
        // A unit that does not tell its fuel and calls itself a diesel.
        if input.fuel == FuelType::Unknown && self.diesel_unit {
            input.fuel = FuelType::Diesel;
        }
        // Target values of the engine, when the catalog knows its codes.
        let vin = self.read_car_vin();
        input.engine = engine_limits(&vin, self.picked_for(&vin), input.fuel);

        // Live series: only what the car offers.
        let supported = self.with_obd(|o| o.supported_pids());
        // Over a KKL cable: what is not quite the standard value is no value
        // to judge a car by.
        let foreign: Vec<i32> = self
            .kkl_sources()
            .iter()
            .filter(|s| !s.standard)
            .map(|s| i32::from(s.pid))
            .collect();
        let pids: Vec<i32> = health_check::health_live_pids()
            .iter()
            .copied()
            .filter(|p| !foreign.contains(p))
            .filter(|p| supported.is_empty() || supported.contains(p))
            .collect();
        // Many cars do not tell their voltage. The adapter measures it.
        let by_adapter = !pids.contains(&PID_VOLTAGE);
        // What the values are called, for the ones the garage keeps.
        let mut named: Vec<LiveRow> = Vec::new();
        let start = clock::sample_seconds();
        let total = seconds.max(1);
        while !pids.is_empty()
            && clock::sample_seconds() - start < f64::from(seconds)
            && !self.cancelled()
        {
            let began = clock::worker_now();
            let round = now_ms();
            let values = self.with_obd(|o| o.read_live_batch(&pids, false));
            self.demo_round_over(began);
            let t = clock::sample_seconds() - start;
            let mut snapshot: Vec<ai::LiveValue> = values
                .iter()
                .map(|v| ai::LiveValue {
                    pid: v.pid,
                    value: v.value,
                })
                .collect();
            if by_adapter && let Some(volts) = self.adapter_volts() {
                snapshot.push(ai::LiveValue {
                    pid: PID_VOLTAGE,
                    value: volts,
                });
            }
            input.add_snapshot(&snapshot, t);
            let rows: Vec<LiveRow> = values.iter().map(to_row).collect();
            self.emit_live(&rows);
            if rows.len() >= named.len() {
                named = rows;
            }
            let elapsed = clock::sample_seconds() - start;
            let left = (seconds - elapsed as i32).max(0);
            let percent = 25 + (70.0 * elapsed / f64::from(total)) as i32;
            progress(
                self,
                args(
                    &w(
                        "Messwerte sammeln, noch %1 s",
                        "Collecting values, %1 s left",
                    ),
                    &[&left],
                ),
                percent.min(95),
            );
            if values.is_empty() {
                // Nothing answers (adapter gone): do not spin.
                if self.link_over() {
                    break;
                }
                sleep_ms(100);
            }
            pace(round, health_check::SNAPSHOT_EVERY_MS);
        }

        if self.link_over() {
            // Half a check says nothing about the car.
            self.busy(false);
            return;
        }
        let report = health_check::run_health_check(&input);
        let mut row = HealthRow {
            score: report.score.unwrap_or(-1),
            grade: light(report.grade),
            summary: report.summary.text(),
            checks_run: report.checks_run,
            diesel: input.fuel == FuelType::Diesel,
            ..HealthRow::default()
        };
        for (pid, value) in health_check::warm_idle_values(&input) {
            if let Some(v) = named.iter().find(|v| v.pid == pid) {
                row.usual.push(UsualRow {
                    pid,
                    name: v.name.clone(),
                    unit: v.unit.clone(),
                    value,
                });
            }
        }
        for f in &report.findings {
            row.findings.push(HealthFindingRow {
                id: f.id.clone(),
                level: f.level as i32,
                area: String::new(),
                title: f.title.text(),
                explanation: f.explanation.text(),
                advice: f.advice.text(),
            });
        }
        for skipped in &report.not_checked {
            row.not_checked.push(format!(
                "{}: {}",
                skipped.title.text(),
                skipped.reason.text()
            ));
        }
        for m in &input.readiness {
            if !m.supported {
                continue;
            }
            let guide = drive_cycle_guide(m.monitor);
            row.monitors.push(MonitorGuideRow {
                name: guide.name.get().to_string(),
                complete: m.complete,
                explanation: guide.explanation.get().to_string(),
                drive_pattern: in_units(guide.drive_pattern.get()).into_owned(),
                typical_time: guide.typical_time.get().to_string(),
                cold_start: guide.needs_cold_start,
            });
        }
        progress(self, w("Fertig", "Done"), 100);
        self.emit("health_result", json!({ "row": row }));
        self.busy(false);
    }
}
