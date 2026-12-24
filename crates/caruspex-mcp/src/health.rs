//! The health check: what `caruspex_cli health` reads, plus the list of
//! what to do from it.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use caruspex_advice::next_steps::{
    AdviceInput, FaultInput, FindingInput, ReadinessInput, Urgency, what_to_do,
};
use caruspex_analysis::common::{Level, TrafficLight, level_key};
use caruspex_analysis::health_check::{
    HealthInput, SNAPSHOT_EVERY_MS, fuel_type_from_obd, health_live_pids, run_health_check,
};
use caruspex_analysis::inputs;
use caruspex_data::dtc::lookup_dtc;
use caruspex_data::severity::Severity;
use caruspex_i18n::l;
use caruspex_link::timing::{now_ms, pace};
use caruspex_protocols::Obd2;
use serde_json::{Value, json};

use crate::session::{Call, Session};

/// Findings and steps per answer; the lists begin with the worst.
const ROWS: usize = 15;

/// Seen in more than one drive, or kept until the car itself finds it gone.
fn confirmed(kind: &str) -> bool {
    kind == l("gespeichert", "stored") || kind == l("dauerhaft", "permanent")
}

impl Session {
    pub fn health(&mut self, call: &mut Call) -> Result<Value, String> {
        let seconds = call.number("seconds").unwrap_or(15);
        let interrupt = self.interrupt();
        let go_on = || {
            if interrupt.load(Ordering::Relaxed) {
                Err(String::from("Stopped."))
            } else {
                Ok(())
            }
        };
        let link = self.obd(call)?;
        let brand = link.car.code_brand.clone();
        let mut obd = Obd2::new(&mut link.elm);
        let mut input = HealthInput::default();

        (call.progress)(0, 4, "Reading warning lamp and readiness");
        let status = obd.read_status();
        input.set_status(&inputs::VehicleStatus {
            mil_on: status.mil_on,
            fault_count: status.fault_count,
            readiness: status
                .readiness
                .iter()
                .map(|r| inputs::ReadinessItem {
                    name: r.name.clone(),
                    ready: r.ready,
                })
                .collect(),
            valid: status.valid,
            compression_ignition: status.compression_ignition,
        });
        go_on()?;

        (call.progress)(1, 4, "Reading the fault memory");
        let read = obd.read_faults();
        // "Not read" and "no faults" are different findings.
        let faults_read = read.is_ok();
        input.faults_read = faults_read;
        let faults = read.unwrap_or_default();
        input.faults = faults
            .iter()
            .map(|f| inputs::Fault {
                code: f.code.clone(),
                kind: f.kind.clone(),
                text: lookup_dtc(&f.code, &brand).text,
                throttle_related: f.throttle_related,
            })
            .collect();
        // The same steps as the list of what to do (`next_steps`), so that
        // score and list do not contradict each other.
        let level_brand = brand.clone();
        input.fault_level = Some(Arc::new(move |f: &inputs::Fault| {
            match lookup_dtc(&f.code, &level_brand).severity {
                Severity::Critical => Level::Critical,
                Severity::High => Level::Warning,
                Severity::Medium if confirmed(&f.kind) => Level::Warning,
                _ => Level::Info,
            }
        }));
        go_on()?;

        (call.progress)(2, 4, "Reading the component tests");
        let read = obd.read_monitor_results();
        input.monitor_results_read = read.is_ok();
        input.monitor_results = read
            .unwrap_or_default()
            .iter()
            .map(|m| inputs::MonitorResult {
                test_id: m.test_id,
                component_id: m.component_id,
                name: m.name.clone(),
                component: m.component.clone(),
                value: m.value,
                minimum: m.minimum,
                maximum: m.maximum,
                unit: m.unit.clone(),
                has_minimum: m.has_minimum,
                has_maximum: m.has_maximum,
                passed: m.passed,
            })
            .collect();
        if let Some(fuel) = obd.read_live(0x51) {
            input.fuel = fuel_type_from_obd(fuel.value as i32);
        }
        go_on()?;

        (call.progress)(3, 4, "Watching the live values");
        let supported = obd.supported_pids();
        let pids: Vec<i32> = health_live_pids()
            .iter()
            .copied()
            .filter(|pid| supported.is_empty() || supported.contains(pid))
            .collect();
        let start = now_ms();
        let mut latest = Vec::new();
        while !pids.is_empty() && now_ms() - start < seconds as u64 * 1000 {
            go_on()?;
            let round = now_ms();
            let values = obd.read_live_batch(&pids, false);
            if values.is_empty() {
                break;
            }
            let snapshot: Vec<inputs::LiveValue> = values
                .iter()
                .map(|v| inputs::LiveValue {
                    pid: v.pid,
                    value: v.value,
                })
                .collect();
            input.add_snapshot(&snapshot, (now_ms() - start) as f64 / 1000.0);
            latest = values.iter().map(|v| (v.pid, v.value)).collect();
            pace(round, SNAPSHOT_EVERY_MS);
        }
        go_on()?;

        let report = run_health_check(&input);
        let todo = what_to_do(&AdviceInput {
            brand,
            faults_read,
            faults: faults
                .iter()
                .map(|f| FaultInput {
                    code: f.code.clone(),
                    kind: f.kind.clone(),
                    stored: confirmed(&f.kind),
                    pending: !confirmed(&f.kind),
                    ecu: f.ecu.clone(),
                    text: f.text.clone(),
                })
                .collect(),
            mil_on: status.valid.then_some(status.mil_on),
            readiness: status
                .readiness
                .iter()
                .map(|r| ReadinessInput {
                    name: r.name.clone(),
                    ready: r.ready,
                })
                .collect(),
            findings: report
                .findings
                .iter()
                .map(|f| FindingInput {
                    id: f.id.clone(),
                    level: f.level,
                    title: f.title.text(),
                    explanation: f.explanation.text(),
                })
                .collect(),
            live: latest,
            ..AdviceInput::default()
        });

        let steps: Vec<Value> = todo
            .items
            .iter()
            .take(ROWS)
            .map(|i| {
                json!({
                    "when": match i.urgency {
                        Urgency::StopNow => "stop driving",
                        Urgency::Soon => "in the next weeks",
                        Urgency::CanWait => "can wait",
                    },
                    "code": i.code,
                    "title": i.title,
                    "why": i.why,
                    "cost": i.cost_text,
                    "tell_the_workshop": i.workshop,
                })
            })
            .collect();
        let findings: Vec<Value> = report
            .findings
            .iter()
            .take(ROWS)
            .map(|f| {
                json!({
                    "level": level_key(f.level),
                    "title": f.title.text(),
                    "explanation": f.explanation.text(),
                    "advice": f.advice.text(),
                })
            })
            .collect();
        let not_checked: Vec<Value> = report
            .not_checked
            .iter()
            .map(|s| json!({"check": s.title.text(), "reason": s.reason.text()}))
            .collect();
        Ok(json!({
            "score": report.score,
            "rating": report.grade.map(|g| match g {
                TrafficLight::Green => "green",
                TrafficLight::Yellow => "yellow",
                TrafficLight::Red => "red",
            }),
            "summary": report.summary.text(),
            "what_to_do": {"headline": todo.headline, "summary": todo.summary, "steps": steps},
            "findings": findings,
            "more_findings": report.findings.len().saturating_sub(ROWS),
            "not_checked": not_checked,
        }))
    }
}
