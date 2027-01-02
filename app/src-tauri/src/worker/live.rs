// Live values: the measurement loop, one slice per tick, and the
// manufacturer and user values (CustomPids) that share its ticks.
use caruspex_i18n::l;
use caruspex_record::{
    BuiltInDerived, CustomPid, CustomPidReader, CustomReading, USER_KEY_BASE, ambiguities,
    built_in_pid, obdb_pid, parse_torque_csv,
};
use serde_json::json;

use super::Worker;
use super::chains::Came;
use super::convert::to_row;
use super::own_values::OwnRound;
use crate::rows::*;
use crate::texts::{args, w};

impl Worker {
    pub(super) fn start_live(&mut self, pids: Vec<i32>) {
        // One measurement at a time: what the battery page or the EV page
        // still had running would take its share of every round.
        self.voltage_timer.stop();
        #[cfg(desktop)]
        self.measured.clear();
        if !self.custom_poll_keys.is_empty() || self.chain_keys().next().is_some() {
            self.custom_poll_keys.clear();
            self.sessions.leave_all(&mut self.elm);
            self.put_by();
            self.equation_state.reset_all();
        }
        if self.truck_connected() {
            // A truck sends its values by itself: each tick listens.
            self.page_live = true;
            self.poll_timer
                .set_interval(self.settings.poll_interval_ms.max(0) as u64);
            self.poll_timer.start();
            self.log(l(
                "Messung gestartet, die J1939-Werte werden mitgehört.",
                "Measurement started, listening to the J1939 values.",
            ));
            self.live_state();
            return;
        }
        self.asked_pids = pids;
        self.plan_fuel_poll();
        self.share_out();
        if !self.obd_ready {
            let was_page = self.page_live;
            self.page_live = false;
            if self.poll_timer.active {
                self.poll_timer.stop();
            }
            if was_page {
                self.live_state();
            }
            return;
        }
        if self.asked_pids.is_empty() {
            self.page_live = false;
            if self.has_background_poll() {
                self.poll_timer.set_interval(self.poll_interval());
            } else {
                self.poll_timer.stop();
            }
            return;
        }
        self.page_live = true;
        self.poll_index = 0;
        self.silence.new_measurement();
        self.reset_car_quiet_for_measurement();
        // No faster than the configured interval. On the K-Line a request
        // takes longer anyway, but a fast CAN adapter or the simulator would
        // otherwise flood the interface with events.
        self.poll_timer
            .set_interval(self.settings.poll_interval_ms.max(0) as u64);
        self.poll_timer.start();
        self.log(args(
            &w(
                "Messung gestartet, %1 Werte im Umlauf.",
                "Measurement started, cycling through %1 values.",
            ),
            &[&self.asked_pids.len()],
        ));
        self.live_state();
    }

    /// Whether a page measurement runs, for the pages: a scan or a check ends
    /// it as well, not only the page that started it. Calibration-only polling
    /// stays invisible to the pages. The number says which start or stop of
    /// the interface this is about: a busy worker reports an older one when
    /// the next was asked for long ago.
    fn live_state(&self) {
        self.emit(
            "live_state",
            json!({ "running": self.page_live, "run": self.live_run }),
        );
    }

    /// Stops the live loop for an internal scan or check that needs the
    /// adapter to itself.
    pub(super) fn stop_live(&mut self) {
        self.fuel_totals.integrator.on_exclusive_scan();
        self.equation_state.mark_gap_all();
        let was_page = self.page_live;
        self.end_live();
        if was_page {
            self.live_state();
        }
    }

    /// Stops the page measurement requested by the interface, while keeping
    /// the live loop running for active calibration curves if any.
    pub(super) fn stop_page_live(&mut self) {
        self.fuel_totals.integrator.on_pause();
        self.equation_state.mark_gap_all();
        let was_page = self.page_live;
        self.asked_pids.clear();
        self.custom_poll_keys.clear();
        self.plan_fuel_poll();
        self.forget_chain_inputs();
        self.live_timing = false;
        self.page_live = false;
        self.send_waiting();
        if self.obd_ready && !self.truck_connected() && self.has_background_poll() {
            self.share_out();
            self.leave_unused_sessions();
            self.poll_timer.set_interval(self.poll_interval());
            if !self.poll_timer.active {
                self.poll_timer.start();
            }
            if was_page {
                self.log(w("Messung gestoppt.", "Measurement stopped."));
                self.live_state();
            }
            return;
        }
        let ran = self.end_live();
        if was_page || ran {
            self.live_state();
        }
    }

    /// Stops the loop without a word to the pages. For the end of the
    /// connection: "closed" tells them, and whether the link was lost, so
    /// that they know which values go on when it comes back.
    pub(super) fn end_live(&mut self) -> bool {
        self.page_live = false;
        // A timed run does not go on by itself, and as long as one counts as
        // running, nothing is read in the background.
        self.live_timing = false;
        self.asked_pids.clear();
        self.custom_poll_keys.clear();
        self.plan_fuel_poll();
        self.forget_chain_inputs();
        // Nothing reads the session values any more: back to the default
        // session before the adapter does anything else.
        self.sessions.leave_all(&mut self.elm);
        self.put_by();
        self.fuel_totals.below_empty_pause();
        self.fuel_totals.integrator.on_disconnect();
        self.fuel_totals.forget_inputs();
        self.save_fuel_totals();
        self.equation_state.reset_all();
        self.send_waiting();
        let ran = self.poll_timer.active;
        if ran {
            self.poll_timer.stop();
            self.log(w("Messung gestoppt.", "Measurement stopped."));
        }
        ran
    }

    pub(super) fn has_cal_poll(&self) -> bool {
        !self.cal_poll_pids.is_empty() || !self.cal_poll_custom.is_empty()
    }

    /// Whether the worker reads values of its own, for active calibration
    /// curves or a started trip computer, whichever page is open.
    pub(super) fn has_background_poll(&self) -> bool {
        self.has_cal_poll() || !self.trip_poll_pids.is_empty() || !self.fuel_poll_pids.is_empty()
    }

    /// Settles anew what is read for the calculated values. Says whether that
    /// changed something.
    fn plan_fuel_poll(&mut self) -> bool {
        let needs = self.fuel_poll_needs();
        let changed = needs != self.fuel_poll_pids;
        self.fuel_poll_pids = needs;
        changed
    }

    /// Speed, fuel rate and fuel level: what of them the calculated values on
    /// the open page are worked out from, by themselves or in a formula.
    fn shown_fuel_inputs(&self) -> [bool; 3] {
        let mut needs = [false; 3];
        for pid in self.with_sources(&self.custom_poll_keys).list {
            if let Some(derived) = BuiltInDerived::from_key(pid.key) {
                for (need, more) in needs.iter_mut().zip(derived.inputs()) {
                    *need |= more;
                }
            }
        }
        needs
    }

    /// The fuel source of this car: the first one it has or a chain supplies,
    /// in the order [015E], [0110], speed density ([010B], [010F], [010C] with
    /// the displacement), [019D]. Empty when it has none.
    pub(super) fn chosen_fuel_source_pids(&self) -> Vec<i32> {
        let has = |pid: i32| self.car_has(pid) || self.pid_chain(pid).is_some();
        if has(0x5E) {
            vec![0x5E]
        } else if has(0x10) {
            vec![0x10]
        } else if has(0x0B)
            && has(0x0F)
            && has(0x0C)
            && self.car_settings.displacement_litres.is_some()
        {
            vec![0x0B, 0x0F, 0x0C]
        } else if has(0x9D) {
            vec![0x9D]
        } else {
            Vec::new()
        }
    }

    /// The standard PIDs the calculated values on the page need, and those
    /// "Collect fuel and distance data" polls in the background: speed, the first supported fuel-rate source in the default
    /// order ([015E], [0110], speed density), and fuel level, when the car
    /// supports them or a chain supplies them. Never an unsupported PID.
    pub(super) fn fuel_poll_needs(&self) -> Vec<i32> {
        if !self.own.integrator_on || !self.obd_ready || self.truck_connected() {
            return Vec::new();
        }
        let [speed, fuel, level] = if self.own.collect_fuel_data {
            [true; 3]
        } else {
            self.shown_fuel_inputs()
        };
        let has = |pid: i32| self.car_has(pid) || self.pid_chain(pid).is_some();
        let mut out = Vec::new();
        if speed && has(0x0D) {
            out.push(0x0D);
        }
        if fuel {
            out.extend(self.chosen_fuel_source_pids());
        }
        if level && has(0x2F) {
            out.push(0x2F);
        }
        out
    }

    /// The standard PIDs a started trip computer needs: those of TRIP_PIDS
    /// the car has or a chain delivers, or all of them before the car said
    /// which it has.
    pub(super) fn trip_poll_needs(&self) -> Vec<i32> {
        if !self.trip_running || !self.obd_ready || self.truck_connected() {
            return Vec::new();
        }
        let mut out: Vec<i32> = super::TRIP_PIDS
            .iter()
            .copied()
            .filter(|&pid| {
                self.supported.is_empty()
                    || self.supported.contains(&pid)
                    || self.pid_chain(pid).is_some()
            })
            .collect();
        // A running trip needs speed and fuel. The fuel source of the car can
        // be [019D], which TRIP_PIDS does not name.
        for pid in self.chosen_fuel_source_pids() {
            if !out.contains(&pid) {
                out.push(pid);
            }
        }
        out
    }

    /// Whether a curve or the trip computer may read now. Not beside an open
    /// KKL or TP 2.0 session: basic settings end when the unit waits for its
    /// next word.
    fn calibration_may_poll(&self) -> bool {
        self.has_background_poll()
            && self.obd_ready
            && !self.truck_connected()
            && self.kwp.is_none()
            && !self.voltage_timer.active
            && !self.basic_setting_timer.active
    }

    /// The pause between two ticks. A curve needs each value about once a
    /// second; standard and own values take turns.
    fn poll_interval(&self) -> u64 {
        let set = self.settings.poll_interval_ms.max(0) as u64;
        if self.page_live {
            set
        } else if self.poll_pids.is_empty() || self.polled_custom().is_empty() {
            set.max(1000)
        } else {
            set.max(500)
        }
    }

    /// Reloads active calibration curves and the trip computer values for the
    /// connected car and starts or stops background polling accordingly.
    pub(super) fn sync_calibration_poll(&mut self) {
        let simulated = matches!(self.route.kind.as_str(), "demo" | "replay");
        let (pids, custom) = if self.obd_ready && !self.truck_connected() {
            let car = self.own.car.clone();
            let user_pids = self.user_pids.lock().map(|g| g.clone()).unwrap_or_default();
            self.calibration
                .borrow_mut()
                .poll_needs(&car, simulated, &user_pids)
        } else {
            (Vec::new(), Vec::new())
        };
        let trip = self.trip_poll_needs();
        let fuel = self.fuel_poll_needs();
        let changed = pids != self.cal_poll_pids
            || custom != self.cal_poll_custom
            || trip != self.trip_poll_pids
            || fuel != self.fuel_poll_pids;
        let before = if changed {
            Some(self.polled_with_sources())
        } else {
            None
        };
        self.cal_poll_pids = pids;
        self.cal_poll_custom = custom;
        self.trip_poll_pids = trip;
        self.fuel_poll_pids = fuel;
        if changed {
            self.share_out();
            if let Some(before) = before {
                self.forget_unread(&before);
            }
            self.leave_unused_sessions();
        }
        if self.calibration_may_poll() {
            self.poll_timer.set_interval(self.poll_interval());
            if !self.poll_timer.active {
                if !changed {
                    // Starting again without a changed list.
                    self.note_fuel_economy_plan();
                }
                self.reset_car_quiet_for_measurement();
                self.poll_timer.start();
            }
        } else if !self.has_background_poll() && !self.page_live && self.poll_timer.active {
            self.poll_timer.stop();
        }
        self.sync_background_service();
    }

    /// Restarts calibration-only polling after a one-shot scan or check that
    /// temporarily stopped the live loop.
    pub(super) fn resume_calibration_poll(&mut self) {
        // A session was opened: only what a page measures goes on.
        if self.kwp.is_some()
            && self.has_background_poll()
            && !self.page_live
            && self.poll_timer.active
        {
            self.poll_timer.stop();
        }
        if !self.poll_timer.active && self.calibration_may_poll() {
            self.share_out();
            self.poll_timer.set_interval(self.poll_interval());
            self.poll_timer.start();
        }
    }

    // One slice per tick. That keeps the loop free and stop requests from
    // the interface get through immediately.
    pub(super) fn poll_tick(&mut self) {
        if self.truck_connected() {
            self.truck_tick();
            return;
        }
        // The cable is with another page: a pause, not a quiet car.
        if !self.obd_ready || self.kkl_cable_lent() {
            return;
        }
        // The tab of the curve was closed: its sensor is not read any more.
        if self.calibration.borrow().watch_over() {
            self.sync_calibration_poll();
            if !self.poll_timer.active {
                return;
            }
        }
        if let Some(vc) = self.demo_clock.clone() {
            vc.begin_poll_round();
            let timing = vc.timing();
            if timing.sim_latency.is_collapsed() {
                if timing.sim_latency == caruspex_demo::SimLatency::Grouped {
                    let default_rt = self
                        .demo_vehicle
                        .as_ref()
                        .map_or(0.0, caruspex_demo::SharedDemoTransport::round_trip_ms);
                    let group_ns = timing.effective_group_latency_ns(default_rt);
                    if let Ok(scheduled) = vc.begin_computation(group_ns) {
                        let _ = vc.end_computation();
                        let _ = vc.wait_until_scheduled(scheduled);
                    }
                }
                super::clock::set_poll_round_time(Some(vc.sample_seconds()));
                self.sink.hold_lines(true);
                self.read_tick();
                self.put_by_when_due();
                self.sink.hold_lines(false);
                super::clock::set_poll_round_time(None);
                self.charge_app_processing(caruspex_demo::CostKind::ProcessPollRound);
                self.begin_real_processing(caruspex_demo::CostKind::ProcessPollRound);
                self.send_as_fast_as_the_window_can();
                vc.end_poll_round();
                return;
            }
            self.sink.hold_lines(true);
            self.read_tick();
            self.put_by_when_due();
            self.sink.hold_lines(false);
            self.charge_app_processing(caruspex_demo::CostKind::ProcessReading);
            self.begin_real_processing(caruspex_demo::CostKind::ProcessReading);
            self.end_tick();
            vc.end_poll_round();
            return;
        }
        self.sink.hold_lines(true);
        self.read_tick();
        self.put_by_when_due();
        self.save_fuel_totals_when_due();
        self.sink.hold_lines(false);
        self.end_tick();
    }

    fn read_tick(&mut self) {
        if self.stop_quiet_car() {
            return;
        }
        // Quiet: one probe, and no look for new fault codes beside it.
        if self.car_is_quiet() {
            self.probe_quiet_car();
            return;
        }
        if self.look_for_new_faults() {
            return;
        }
        // Every other tick belongs to the manufacturer values when some are
        // selected. They change slowly and cost an addressing round each time.
        let keys = self.without_silent_units(self.polled_custom());
        if !keys.is_empty() {
            self.custom_turn = !self.custom_turn;
            if self.custom_turn || self.poll_pids.is_empty() {
                self.custom_round(&keys, true);
                return;
            }
        }
        if self.poll_pids.is_empty() {
            // Chains that read nothing of the car.
            let came = Came::Asked {
                pids: &[],
                custom: false,
            };
            caruspex_record::start_curve_samples();
            let rows = self.chain_rows(&came, &[], &[]);
            let curve_samples = caruspex_record::take_curve_samples();
            self.send_polled_with_curves(rows, &[], &curve_samples);
            return;
        }
        // Up to six PIDs per tick: on CAN they go out as one request,
        // elsewhere the core reads them one by one. With the batched
        // commands of an STN chip four such requests share one round trip,
        // so a tick takes four times as many.
        let per_tick = if self.elm.stn_batch() { 24 } else { 6 };
        let mut slice = Vec::new();
        let n = self.poll_pids.len();
        for _ in 0..per_tick.min(n) {
            slice.push(self.poll_pids[self.poll_index % n]);
            self.poll_index = (self.poll_index + 1) % n;
        }
        let came = self.read_standard(&slice, !keys.is_empty());
        let asked: Vec<_> = came
            .into_iter()
            .filter(|(pid, _)| self.asked_pids.contains(pid))
            .collect();
        self.note_missed(&asked);
        if asked.contains(&(0x42, false)) {
            self.voltage_in_place_of_the_car();
        }
    }

    /// Asks these standard PIDs in one go and sends on what came, with the
    /// values of the chains that read them. `custom`: a round of the own
    /// values comes as well. Says which PIDs the car answered.
    fn read_standard(&mut self, pids: &[i32], custom: bool) -> Vec<(i32, bool)> {
        let mut values = self.with_obd(|o| o.read_live_batch(pids, false));
        let came: Vec<(i32, bool)> = pids
            .iter()
            .map(|&pid| (pid, values.iter().any(|v| v.pid == pid)))
            .collect();
        let answered = values.len();
        self.take_native(pids, &mut values);
        #[cfg(desktop)]
        self.keep_for_ai(&values);
        let mut rows: Vec<LiveRow> = values.iter().map(to_row).collect();
        // An input that was asked and did not come back is a failed reading:
        // a gap event of that input. Behind a chain, the chain says it.
        let missing: Vec<i32> = came
            .iter()
            .filter(|(pid, came)| !came && !self.is_chained(*pid))
            .map(|(pid, _)| *pid)
            .collect();
        self.note_fuel_economy_gaps(&rows, &missing);
        caruspex_record::start_curve_samples();
        rows.extend(self.chain_rows(&Came::Asked { pids, custom }, &[], &[]));
        let curve_samples = caruspex_record::take_curve_samples();
        self.send_polled_with_curves(rows, &[], &curve_samples);
        self.note_car_answers(answered, true);
        came
    }

    /// One tick while the car is quiet: a single value is asked, the next
    /// of the chosen ones each time. One that the car never supports (0142
    /// on some cars) says nothing, so the probes take turns.
    pub(super) fn probe_quiet_car(&mut self) {
        if !self.poll_pids.is_empty() {
            let n = self.poll_pids.len();
            let pid = self.poll_pids[self.car_quiet.next % n];
            self.car_quiet.next = (self.car_quiet.next + 1) % n;
            let came = self.read_standard(&[pid], true);
            if !came.iter().any(|(_, came)| *came) {
                self.fuel_totals.integrator.on_gap_all();
                self.equation_state.mark_gap_all();
            }
            return;
        }
        let keys = self.polled_custom();
        if !keys.is_empty() {
            let key = keys[self.car_quiet.next % keys.len()];
            self.car_quiet.next = (self.car_quiet.next + 1) % keys.len();
            self.custom_round(&[key], false);
        }
    }

    /// One turn of the manufacturer and own values: under their own keys
    /// where a page asked for them, and under the key of the standard PID
    /// where they stand in for one. `all`: these are all values of the loop.
    fn custom_round(&mut self, keys: &[i32], all: bool) {
        caruspex_record::start_curve_samples();
        let (list, readings, answered) = self.ask_custom(keys);
        let mut rows = self.chain_rows(&Came::Custom { all }, &list, &readings);
        let curve_samples = caruspex_record::take_curve_samples();
        let asked: Vec<_> = list
            .iter()
            .zip(&readings)
            .filter(|(pid, _)| self.custom_poll_keys.contains(&pid.key))
            .map(|(pid, r)| {
                let shown = r.no_value || r.invalid || (r.missing && !r.withheld);
                (pid, r.ok || shown)
            })
            .filter(|(pid, came)| *came || !self.silence.unheard(pid))
            .map(|(pid, came)| (pid.key, came))
            .collect();
        // Feed custom readings that pages did not ask for directly (stand-ins
        // and calibration-only keys) to the calibration collector under their
        // own key without emitting unrequested rows to the pages.
        let (cal_list, cal_readings): (Vec<_>, Vec<_>) = list
            .iter()
            .zip(&readings)
            .filter(|(pid, r)| r.ok && !self.custom_poll_keys.contains(&pid.key))
            .map(|(pid, r)| (pid.clone(), r.clone()))
            .unzip();
        let cal_rows = if !cal_list.is_empty() {
            Self::reading_rows(&cal_list, cal_readings).0
        } else {
            Vec::new()
        };
        let battery = self.battery_rows_after(&list, &readings);
        let (list, readings): (Vec<_>, Vec<_>) = list
            .into_iter()
            .zip(readings)
            .filter(|(pid, _)| self.custom_poll_keys.contains(&pid.key))
            .unzip();
        #[cfg(desktop)]
        self.keep_custom_for_ai(&readings);
        rows.append(&mut Self::reading_rows(&list, readings).0);
        rows.extend(battery);
        self.send_polled_with_curves(rows, &cal_rows, &curve_samples);
        // A round of calculated values alone says nothing about the car.
        self.note_car_answers(answered, self.round_asks_car);
        self.note_missed(&asked);
    }

    // --- Manufacturer and user values (CustomPids) ------------------------------

    pub(super) fn find_custom(&self, key: i32) -> Option<CustomPid> {
        if let Some(setting) = caruspex_record::CarSetting::from_key(key) {
            return Some(caruspex_record::car_setting_pid(setting));
        }
        if let Some(derived) = caruspex_record::BuiltInDerived::from_key(key) {
            return Some(derived.pid());
        }
        built_in_pid(key)
            .or_else(|| {
                self.user_pids
                    .lock()
                    .ok()
                    .and_then(|list| list.iter().find(|p| p.key == key).cloned())
            })
            .or_else(|| obdb_pid(key))
    }

    /// The extended diagnostic session for manufacturer values: on in the
    /// settings, and only in pro mode.
    pub(super) fn apply_session_setting(&mut self) {
        let allowed = self.settings.extended_session_values && self.settings.pro_mode;
        let reason = if !self.settings.pro_mode {
            l(
                "Dieser Wert braucht die erweiterte Diagnosesitzung des Steuergeräts. Die nutzt Caruspex nur im Profimodus.",
                "This value needs the extended diagnostic session of the control unit. Caruspex uses it in pro mode only.",
            )
        } else {
            l(
                "Dieser Wert braucht die erweiterte Diagnosesitzung des Steuergeräts. Sie ist in den Einstellungen ausgeschaltet.",
                "This value needs the extended diagnostic session of the control unit. It is switched off in the settings.",
            )
        };
        if !allowed && self.sessions.any_active() {
            self.sessions.leave_all(&mut self.elm);
        }
        self.sessions.set_enabled(allowed, reason);
    }

    /// Whether one of these values needs the extended session.
    pub(super) fn needs_session(&self, keys: &[i32]) -> bool {
        self.with_sources(keys).list.iter().any(|p| p.session != 0)
    }

    /// Reads custom values and emits them; returns (ok, failed, first error).
    fn read_custom_now(&mut self, keys: &[i32]) -> (usize, usize, String) {
        let (list, readings, _) = self.ask_custom(keys);
        let battery = self.battery_rows_after(&list, &readings);
        let result = self.emit_readings(&list, readings);
        self.emit_live(&battery);
        result
    }

    /// Asks these values, without the ones that are switched off, and in the
    /// same round the ones they are worked out from. The last number says how
    /// many of all of them were answered.
    pub(super) fn ask_custom(
        &mut self,
        keys: &[i32],
    ) -> (Vec<CustomPid>, Vec<CustomReading>, usize) {
        self.take_up();
        let OwnRound {
            mut list,
            asked,
            sources,
            held,
        } = self.with_sources(keys);
        // What the chains of these values read comes in the same round.
        self.append_chain_sources(&mut list);
        self.round_asks_car = list
            .iter()
            .any(|p| !p.request.is_empty() || p.equation.contains('['));
        // A value that a chain made stays here like one of the garage, and so
        // does every formula that reads it.
        let from_garage = sources.from_garage(
            &list,
            |pid| self.is_chained(i32::from(pid)),
            |pid| self.governed_by_chain(pid),
        );
        let (mut readings, direct) = {
            // The reader restores the normal OBD addressing when it goes out
            // of scope, so the next OBD request works as before. The
            // sessions outlive it, so a unit stays in the extended session
            // between ticks.
            let lookup_tables = self.active_car_lookup_tables();
            let active_settings = self.active_car_settings();
            let supported_u8: std::collections::BTreeSet<u8> = self
                .supported
                .iter()
                .filter_map(|&p| u8::try_from(p).ok())
                .collect();
            let chain_overrides = self.chained_pids();
            let stage_inputs = self.stage_inputs();
            let raw_derived = self.note_raw_derived(&list);
            let mut elm = std::mem::take(&mut self.elm);
            let mut sessions = std::mem::take(&mut self.sessions);
            let mut equation_state = std::mem::take(&mut self.equation_state);
            let mut reader = CustomPidReader::new(&mut elm);
            reader.set_brand_family(self.car_family.as_deref().unwrap_or_default());
            reader.set_lookup_tables(lookup_tables);
            reader.set_sources(sources);
            reader.set_car_settings(active_settings);
            reader.set_before_formulas(Box::new(|list, readings, state| {
                self.chained_derived_for_round(list, readings, state)
            }));
            reader.set_supported_pids(supported_u8);
            reader.set_chain_overrides(chain_overrides);
            reader.set_stage_inputs(stage_inputs);
            reader.set_raw_derived(raw_derived);
            let readings =
                reader.read_all_with_state(&list, Some(&mut sessions), Some(&mut equation_state));
            let direct = reader.take_direct();
            drop(reader);
            self.elm = elm;
            self.sessions = sessions;
            self.equation_state = equation_state;
            (readings, direct)
        };
        // The calculated values have theirs from the round, with their chains,
        // but for those whose chain reads a formula.
        for i in 0..list.len() {
            if let Some(derived) = BuiltInDerived::from_key(list[i].key)
                && !self.round_derived_values.contains_key(&derived.key())
            {
                let value = self.derived_with_chains(derived, &list, &readings);
                readings[i].put(value);
            }
        }
        // The chains of the other values come now that everything is read;
        // they see the readings as they were.
        let chained: Vec<(usize, caruspex_record::ChainValue)> = (0..list.len())
            .filter(|&i| BuiltInDerived::from_key(list[i].key).is_none())
            .filter_map(|i| {
                let native = super::chains::reading_carried(&readings[i]);
                self.apply_custom_value_chain(&list[i], native, &list, &readings)
                    .map(|value| (i, value))
            })
            .collect();
        for (i, value) in chained {
            readings[i].put_chain(&value);
        }
        let answered = Self::readings_answered(&readings);
        for (r, from_garage) in readings.iter_mut().zip(from_garage) {
            if from_garage {
                r.from_garage = true;
            }
        }
        list.truncate(asked);
        readings.truncate(asked);
        for (key, reason) in held {
            let at = list.iter().position(|p| p.key == key);
            if let Some(r) = at.map(|i| &mut readings[i])
                && !r.ok
                && !r.no_value
            {
                r.error = reason;
                r.withheld = true;
            }
        }
        for (pid, r) in list.iter().zip(&mut readings) {
            if !r.ok {
                self.equation_state.mark_gap(pid.key);
            } else if let Some(derived) = BuiltInDerived::from_key(pid.key) {
                r.value.warn |= derived.warns(r.value.value);
            }
        }
        self.note_direct(&direct, &list, &mut readings);
        (list, readings, answered)
    }

    /// Emits what was read of these values, in the same order; returns
    /// (ok, failed, first error).
    pub(super) fn emit_readings(
        &self,
        list: &[CustomPid],
        readings: Vec<CustomReading>,
    ) -> (usize, usize, String) {
        let (rows, ok, bad, first_error) = Self::reading_rows(list, readings);
        self.emit_live(&rows);
        (ok, bad, first_error)
    }

    /// How many of these readings the control unit answered: with a value,
    /// or saying that it has none. A value that failed otherwise, such as
    /// one of the extended session that could not be read, is shown as
    /// "unavailable", but the unit did not answer it: it says nothing
    /// about whether the car answers (worker/reconnect.rs).
    fn readings_answered(readings: &[CustomReading]) -> usize {
        readings
            .iter()
            .filter(|r| r.answered && (r.ok || r.no_value || r.missing || r.invalid))
            .count()
    }

    /// The rows of these readings, and (ok, failed, first error).
    pub(super) fn reading_rows(
        list: &[CustomPid],
        readings: Vec<CustomReading>,
    ) -> (Vec<LiveRow>, usize, usize, String) {
        let mut ok = 0;
        let mut bad = 0;
        let mut first_error = String::new();
        let mut rows = Vec::new();
        for (pid, r) in list.iter().zip(readings) {
            if r.ok {
                ok += 1;
                let mut row = to_row(&r.value);
                if !row.value.is_finite() {
                    row.value = 0.0; // never shown, the text stands for it
                }
                row.session = r.session;
                rows.push(row);
            } else if r.no_value || (r.missing && !r.withheld) {
                // The unit answered, or the equation has nothing to say, so
                // this is no failure, but there is no number to show either:
                // the row says so and why.
                let mut row = to_row(&r.value);
                row.value = 0.0; // never shown, the text stands for it
                row.session = r.session;
                row.reason = r.error;
                rows.push(row);
            } else {
                bad += 1;
                if pid.session != 0 || r.withheld {
                    // Shown as missing, with the reason, instead of silently.
                    let mut row = to_row(&r.value);
                    row.value = 0.0;
                    row.text = l("nicht verfügbar", "unavailable").to_string();
                    row.reason = r.error.clone();
                    rows.push(row);
                } else if r.invalid {
                    let mut row = to_row(&r.value);
                    row.value = 0.0;
                    row.reason = r.error.clone();
                    rows.push(row);
                }
                if first_error.is_empty() {
                    first_error = r.error;
                }
            }
        }
        (rows, ok, bad, first_error)
    }

    pub(super) fn read_custom(&mut self, keys: &[i32]) {
        if !self.obd_ready {
            self.emit(
                "custom_read",
                json!({ "ok": 0, "failed": keys.len(), "firstError": w("Erst verbinden.", "Connect first.") }),
            );
            return;
        }
        self.busy(true);
        let (ok, failed, error) = self.read_custom_now(keys);
        // Read once, not polled: the session is not needed any more.
        self.leave_unused_sessions();
        self.emit(
            "custom_read",
            json!({ "ok": ok, "failed": failed, "firstError": error }),
        );
        self.busy(false);
    }

    pub(super) fn start_custom_poll(&mut self, keys: Vec<i32>) {
        if !self.obd_ready {
            return;
        }
        let before = self.polled_with_sources();
        self.custom_poll_keys = keys;
        if self.plan_fuel_poll() || !self.chains.is_empty() {
            self.share_out();
        }
        // A user formula can ask for the fuel source itself.
        self.note_fuel_economy_plan();
        // The next rounds fill it again, without what was left out.
        #[cfg(desktop)]
        self.measured.clear();
        self.forget_unread(&before);
        self.leave_unused_sessions();
        self.silence.new_measurement();
        if !self.custom_poll_keys.is_empty() {
            self.page_live = true;
            self.poll_timer.set_interval(self.poll_interval());
            self.reset_car_quiet_for_measurement();
            if !self.poll_timer.active {
                self.poll_timer.start();
            }
            self.live_state();
        } else if self.asked_pids.is_empty() && !self.truck_connected() {
            self.page_live = false;
            self.poll_timer.set_interval(self.poll_interval());
            if !self.has_background_poll() && self.poll_timer.active {
                self.poll_timer.stop();
            }
            self.live_state();
        }
    }

    /// Imported formulas that are in a loop or read one, after merging them
    /// with the saved values.
    fn imported_loop_skips(&self, parsed: &[CustomPid]) -> Vec<(i32, String, Vec<String>)> {
        let before = self.user_pids.lock().map(|g| g.clone()).unwrap_or_default();
        let mut candidate = before;
        let merged = crate::custom_pids::merge(&mut candidate, parsed.to_vec());
        candidate.extend(BuiltInDerived::all_pids());
        let chains = self
            .own
            .chains
            .iter()
            .filter_map(|(key, stages)| {
                Some((
                    caruspex_record::ChainTarget::from_key(key)?,
                    super::chains::stages_of(stages),
                ))
            })
            .collect();
        let imported: std::collections::BTreeSet<i32> = merged.iter().map(|p| p.key).collect();
        caruspex_record::imported_formulas_in_or_reading_loops(&chains, &candidate, &imported)
    }

    pub(super) fn import_custom_csv(&mut self, path: &str) {
        let data = match std::fs::read(path) {
            Ok(data) => data,
            Err(e) => {
                self.emit(
                    "custom_imported",
                    json!({ "rows": [], "errors": [args(&w("Datei lässt sich nicht öffnen: %1", "The file cannot be opened: %1"), &[&e])] }),
                );
                return;
            }
        };
        // With the equations they belong to.
        self.put_by();
        let (parsed, mut problems) =
            parse_torque_csv(&String::from_utf8_lossy(&data), USER_KEY_BASE);
        let mut parsed = parsed;
        if !parsed.is_empty() {
            let skipped = self.imported_loop_skips(&parsed);
            if !skipped.is_empty() {
                let skip_keys: std::collections::BTreeSet<i32> =
                    skipped.iter().map(|(key, _, _)| *key).collect();
                let mut candidate = self.user_pids.lock().map(|g| g.clone()).unwrap_or_default();
                let merged = crate::custom_pids::merge(&mut candidate, parsed.clone());
                let skip_ids: std::collections::BTreeSet<(String, String, String)> = merged
                    .iter()
                    .filter(|p| skip_keys.contains(&p.key))
                    .map(|p| {
                        (
                            p.name.trim().to_ascii_lowercase(),
                            p.request.trim().to_ascii_uppercase(),
                            p.header.trim().to_ascii_uppercase(),
                        )
                    })
                    .collect();
                parsed.retain(|p| {
                    !skip_ids.contains(&(
                        p.name.trim().to_ascii_lowercase(),
                        p.request.trim().to_ascii_uppercase(),
                        p.header.trim().to_ascii_uppercase(),
                    ))
                });
                for (_, name, path) in &skipped {
                    let path = if path.is_empty() {
                        name.clone()
                    } else {
                        path.join(" -> ")
                    };
                    problems.push(format!(
                        "{}: {name} ({path})",
                        w(
                            "Nicht importiert, weil die Verweise einen Kreis bilden",
                            "Not imported because the references form a circle",
                        )
                    ));
                }
            }
        }
        // Values of a unit that can set off this car's alarm are marked, the
        // page does not tick them by itself.
        let family = self.car_family.clone();
        let mut unclear = false;
        let rows = if !parsed.is_empty()
            && let Ok(mut list) = self.user_pids.lock()
        {
            let merged = crate::custom_pids::merge(&mut list, parsed);
            if let Some(save_path) = &self.user_pids_path
                && let Err(e) = crate::custom_pids::save(save_path, &list)
            {
                problems.push(e);
            }
            // Also a formula from before that a new value made unclear.
            unclear = list
                .iter()
                .any(|p| !ambiguities(&p.equation, &list).is_empty());
            crate::custom_pids::to_rows(&merged, &list, family.as_deref())
        } else {
            crate::custom_pids::to_rows(&parsed, &parsed, family.as_deref())
        };
        if !rows.is_empty() {
            self.equation_state.reset_all();
        }
        self.emit(
            "custom_imported",
            json!({ "rows": rows, "errors": problems, "unclear": unclear }),
        );
        self.sync_calibration_poll();
        // An imported formula can replace one that is polled now.
        if !rows.is_empty() {
            self.note_fuel_economy_plan();
        }
    }
}
