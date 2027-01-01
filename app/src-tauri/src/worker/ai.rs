// An AI reads along over the connection of the app (share.rs): its questions
// are jobs like the clicks of the person, but they come second. They have a
// stop flag of their own, a list of units of their own and no events, so
// neither the pages nor the garage notice them.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use caruspex_mcp::{Ask, Leads, Loan};
use caruspex_protocols::LiveValue;
use caruspex_record::CustomReading;
use caruspex_vehicles::catalog::never_over_can_text;
use serde_json::Value;

use super::uds::model_of;
use super::{Job, Worker, WorkerHandle};

/// What the handle and the worker know together about the AI.
#[derive(Default)]
pub(super) struct Along {
    /// The stop flag of the question that waits or runs.
    asked: std::sync::Mutex<Option<Arc<AtomicBool>>>,
    /// The worker is busy with a job that goes before the AI.
    working: AtomicBool,
    /// Switched on, so the worker keeps the values it reads.
    pub(super) on: AtomicBool,
}

impl Along {
    pub(super) fn working(&self, on: bool) {
        self.working.store(on, Ordering::Relaxed);
    }
}

impl Job {
    /// The AI has to make way for it: it needs the adapter, or the person
    /// waits for what comes of it. Every job is named here, so a new one
    /// does not compile before somebody has decided.
    pub(super) fn goes_before_ai(&self) -> bool {
        match self {
            // What the window tells by itself, and what is only noted down or
            // ends something that does not run while the AI reads.
            Job::SetForeground(_)
            | Job::GarageSnapshot { .. }
            | Job::PickedModel { .. }
            | Job::ApplySettings(_)
            | Job::CustomPidsRemoved
            | Job::SetTruck(_)
            | Job::LiveRun(_)
            | Job::StopLive
            | Job::StopVoltagePoll
            | Job::StopRecording
            | Job::StopRawLog
            | Job::StopBasicSetting
            | Job::DemoClock(_)
            | Job::CloseKkl
            | Job::AskedByAi(_) => false,
            Job::OpenSerial { .. }
            | Job::OpenTcp { .. }
            | Job::OpenDemo
            | Job::OpenEnet { .. }
            | Job::OpenCan { .. }
            | Job::OpenKklObd { .. }
            | Job::RefuseCan
            | Job::ScanBle { .. }
            | Job::OpenBle { .. }
            | Job::OpenReplay { .. }
            | Job::OpenRemembered { .. }
            | Job::OpenTransport { .. }
            | Job::Close
            | Job::WriteState
            | Job::WriteDemoEngine(_)
            | Job::WritePrepare(_)
            | Job::WriteUndo(_)
            | Job::WriteConfirm(_)
            | Job::StartRecording(_)
            | Job::StartRawLog(_)
            | Job::CheckStanding
            | Job::CheckValues
            | Job::ReadFaults
            | Job::ClearFaults
            | Job::ReadDetails
            | Job::StartLive(_)
            | Job::StartTiming(_)
            | Job::SendRaw(_)
            | Job::ReadMonitors
            | Job::ReadLifetime
            | Job::CheckRepairs(_)
            | Job::HealthCheck(_)
            | Job::UsedCarCheck(_)
            | Job::ProbeAdapter
            | Job::BruteForceClear(_)
            | Job::StartVoltagePoll(_)
            | Job::ReadCustom(_)
            | Job::ReadCarValues(_)
            | Job::StartCustomPoll(_)
            | Job::ImportCustomCsv(_)
            | Job::SetOwnValues(_)
            | Job::DetectFuelSource { .. }
            | Job::ScanUds(_)
            | Job::AskLeftOutUnit(_)
            | Job::ClearUdsEcu { .. }
            | Job::OpenKkl { .. }
            | Job::StartBasicSetting(_)
            | Job::WatchGroup(_)
            | Job::ScanAllEcus { .. }
            | Job::ReadAdaptation(_)
            | Job::ActuatorTest
            | Job::KklCableCheck(_)
            | Job::KklFirstTest(_)
            | Job::ScanBmw { .. }
            | Job::ClearBmwUnit { .. }
            | Job::SyncCalibration
            | Job::SetTripRunning(_)
            | Job::SetFuelPrice { .. }
            | Job::GarageCars(_)
            | Job::ResetFuelTotals { .. }
            | Job::SaveStatisticsReset
            | Job::Shutdown => true,
        }
    }
}

impl WorkerHandle {
    /// Puts a job of the person into the channel. A question of the AI that
    /// waits or runs ends for it, under the same lock that lets one in, so
    /// it does not matter which of the two was a moment earlier.
    pub(super) fn send_before_ai(&self, job: Job) {
        let asked = self.along.asked.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(stop) = asked.as_ref().filter(|_| job.goes_before_ai()) {
            stop.store(true, Ordering::Relaxed);
        }
        let _ = self.tx.send(job);
    }

    pub fn ask_for_ai(&self, ask: Ask) {
        if self.along.working.load(Ordering::Relaxed) {
            ask.answer(Err("The app is busy with something the person started, and that comes first. Try again in a moment.".into()));
            return;
        }
        let mut asked = self.along.asked.lock().unwrap_or_else(|e| e.into_inner());
        *asked = Some(ask.stop());
        let _ = self.tx.send(Job::AskedByAi(Box::new(ask)));
    }

    /// While it is off the worker keeps nothing for the AI.
    pub fn lend_to_ai(&self, on: bool) {
        self.along.on.store(on, Ordering::Relaxed);
    }
}

impl Worker {
    /// Keeps the newest of each value, for an AI that asks during a
    /// measurement.
    pub(super) fn keep_for_ai(&mut self, values: &[LiveValue]) {
        if !self.along.on.load(Ordering::Relaxed) {
            self.measured = Vec::new();
            return;
        }
        for value in values {
            match self.measured.iter_mut().find(|m| m.key == value.key) {
                Some(old) => old.clone_from(value),
                None => self.measured.push(value.clone()),
            }
        }
    }

    /// The same for the manufacturer and own values a page shows. One that
    /// was not read this time is old, so it goes. The garage is not for the
    /// AI: its settings, and what is worked out with them, stay here.
    pub(super) fn keep_custom_for_ai(&mut self, readings: &[CustomReading]) {
        for r in readings {
            if !r.from_garage && (r.ok || r.no_value || r.missing && !r.withheld) {
                self.keep_for_ai(std::slice::from_ref(&r.value));
            } else {
                self.measured.retain(|m| m.key != r.value.key);
            }
        }
    }

    pub(super) fn answer_ai(&mut self, ask: &Ask) {
        let stop = ask.stop();
        // Given up, or the person clicked while it waited.
        if stop.load(Ordering::Relaxed) {
            return ask.answer(Err("Stopped.".into()));
        }
        self.elm.set_hold(Some(stop.clone()));
        let answer = self.read_for_ai(ask, &stop);
        self.elm.set_hold(None);
        ask.answer(answer);
    }

    fn read_for_ai(&mut self, ask: &Ask, stop: &AtomicBool) -> Result<Value, String> {
        if self.kwp.is_some() || self.basic_setting_timer.active {
            return Err("The app is talking to a control unit over the K-line or TP 2.0 right now, and that comes first. Try again later.".into());
        }
        if self.truck_connected() {
            return Err("The app is connected to a truck. This works with cars only.".into());
        }
        if !self.obd_ready || !self.elm.connected() {
            return Err("No car is connected in the app. The person has to connect one there first; the AI cannot do that.".into());
        }
        if self.elm.left_can_by_hand() {
            return Err("An adapter command typed by hand changed the protocol. The person has to connect again in the app.".into());
        }
        if self.poll_timer.active && self.live_timing {
            return Err("The app is timing an acceleration. Nothing else is read meanwhile. Nobody should use this while driving.".into());
        }
        let recording = caruspex_record::active_recording(&self.elm).is_some();
        let measuring = self.poll_timer.active || self.voltage_timer.active;
        let busy = measuring || recording;

        if !self.poll_timer.active {
            self.measured = Vec::new();
        }
        let again = self
            .loan
            .as_ref()
            .is_none_or(|loan| loan.unknown() && ask.tool == "connect" && !busy);
        if again {
            let leads = match self.route.kind.as_str() {
                "demo" => Leads::ToTheDemo,
                "replay" => Leads::ToARecording,
                _ => Leads::ToACar,
            };
            let vin = if self.car_vin.is_empty() {
                &self.network_vin
            } else {
                &self.car_vin
            };
            let picked = model_of(self.picked_for(""));
            self.loan = Loan::new(&mut self.elm, leads, vin, picked, busy, stop);
        }
        let Some(loan) = self.loan.as_mut() else {
            return Err("Stopped.".into());
        };
        if self.never_over_can && self.elm.is_can() || loan.never_over_can(&self.elm) {
            return Err(never_over_can_text().to_string());
        }
        loan.answer(&mut self.elm, ask, busy.then_some(&self.measured))
    }
}
