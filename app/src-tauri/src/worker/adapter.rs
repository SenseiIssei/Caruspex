// The adapter itself: raw commands, the adapter test and the voltage on
// pin 16.
use std::time::{Duration, Instant};

use caruspex_link::adapter_probe::version_text;
use caruspex_link::probe_adapter;
use serde_json::json;

use super::{Worker, app_seconds};
use crate::rows::*;
use crate::texts::w;

impl Worker {
    pub(super) fn send_raw(&mut self, command: &str) {
        let reply = match self.elm.send_by_hand(command, 8000) {
            Err(refusal) => refusal.text(),
            Ok(result) if result.lines.is_empty() => w("(keine Antwort)", "(no reply)"),
            Ok(result) => result.lines.join("\n"),
        };
        self.emit("raw_reply", json!({ "reply": reply }));
    }

    pub(super) fn probe_adapter(&mut self) {
        if !self.elm.connected() {
            self.failed(w(
                "Für den Adaptertest erst verbinden.",
                "Connect first to run the adapter test.",
            ));
            return;
        }
        self.stop_live();
        self.voltage_timer.stop();
        self.busy(true);
        let report = probe_adapter(&mut self.elm);
        let row = AdapterRow {
            reachable: report.reachable,
            version: report.version_text.clone(),
            description: report.description.clone(),
            is_stn: report.is_stn,
            stn_id: report.stn_id.clone(),
            voltage: report.voltage,
            has_voltage: report.has_voltage,
            round_trip_ms: report.round_trip_ms,
            round_trip_with_hint_ms: report.round_trip_with_hint_ms,
            behaves_like: if report.behaves_like_level > 0 {
                version_text(report.behaves_like_level)
            } else {
                String::new()
            },
            accepts_unknown: report.accepts_unknown_commands,
            verdict: report.verdict.get(),
            facts: report.facts.iter().map(|f| f.get()).collect(),
            speed_tips: report.speed_tips.iter().map(|t| t.get()).collect(),
            checks: report
                .checks
                .iter()
                .map(|c| AdapterCheckRow {
                    command: c.command.clone(),
                    version: version_text(c.introduced_in),
                    supported: c.supported,
                    purpose: c.purpose.get(),
                })
                .collect(),
        };
        self.emit("adapter_report", json!({ "row": row }));
        self.busy(false);
    }

    pub(super) fn start_voltage_poll(&mut self, interval_ms: i32) {
        if !self.elm.connected() {
            return;
        }
        self.stop_live();
        self.voltage_timer.set_interval(interval_ms.max(20) as u64);
        self.voltage_timer.start();
    }

    /// Many cars before CAN do not tell their voltage. The adapter measures
    /// it at the socket, so the live loop asks it now and then instead.
    pub(super) fn voltage_in_place_of_the_car(&mut self) {
        const PAUSE: Duration = Duration::from_secs(5);
        if self.interrupted() || self.elm.known_lost() || self.elm.silent() {
            return;
        }
        let asked = &mut self.car_quiet.voltage_asked;
        if asked.is_none_or(|at| at.elapsed() >= PAUSE) {
            *asked = Some(Instant::now());
            self.voltage_tick();
        }
    }

    pub(super) fn voltage_tick(&mut self) {
        if let Some(volts) = self.adapter_volts() {
            self.emit(
                "adapter_voltage",
                json!({ "volts": volts, "time": app_seconds() }),
            );
        }
    }

    /// What the adapter measures at the socket.
    pub(super) fn adapter_volts(&mut self) -> Option<f64> {
        if self.kkl_cable_lent() {
            return None;
        }
        let result = self.elm.send("ATRV", 1000);
        result.lines.iter().find_map(|line| {
            let text: String = line.trim().chars().filter(|&c| c != 'V').collect();
            let volts = text.trim().parse::<f64>().ok()?;
            (volts > 3.0 && volts < 32.0).then_some(volts)
        })
    }
}
