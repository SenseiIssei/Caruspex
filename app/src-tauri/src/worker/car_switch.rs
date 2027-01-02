use serde_json::json;
// Switching away from a Garage car: what the owner or the app keeps per car
// is saved under the previous car's id, then everything the worker holds in
// memory about that car is forgotten. The next car's saved values are read
// back by the existing stores.
use super::Worker;

impl Worker {
    /// Saves what survives a switch or a disconnect, under the current car.
    /// Runs before the current car changes.
    pub(super) fn save_car_memory(&mut self) {
        self.save_car_recent();
        self.put_by();
        self.save_fuel_totals();
        self.calibration.borrow_mut().finish();
    }

    /// The statistics count with the engine of the car they belong to. The
    /// interface learns of another car before the worker has saved the
    /// previous one, so it does not set the engine: the worker does, after
    /// saving and after restoring. A car without its own values counts as
    /// the interface does by default: petrol, 1.4 litres.
    pub(super) fn apply_statistics_engine(&self) {
        if self.own.car.is_empty() {
            return;
        }
        let engine = crate::measure::EngineArg {
            fuel: self.car_settings.engine_fuel.map_or(1, |fuel| fuel as i32),
            displacement_litres: self.car_settings.displacement_litres.unwrap_or(1.4),
        };
        self.sink.set_car_statistics_engine(engine);
    }

    /// Ends the trip computer's trip when another car is chosen during a
    /// connection. After a lost link the trip page still decides whether the
    /// trip goes on, so a switch without a connection leaves it alone.
    pub(super) fn end_trip_for_car_switch(&mut self) -> Option<serde_json::Value> {
        if !self.obd_ready && !self.truck_connected() {
            return None;
        }
        self.trip_running = false;
        self.fuel_totals.integrator.trip_running = false;
        self.trip_poll_pids.clear();
        let settings = &self.car_settings;
        let config = crate::measure::TripConfigArg {
            fuel: settings.engine_fuel.map_or(0, |fuel| fuel as i32),
            displacement_litres: settings.displacement_litres.unwrap_or(0.0),
            volumetric_efficiency: 0.85,
            fuel_price_per_litre: self.own.fuel_price_per_litre.unwrap_or(0.0),
            max_gap_seconds: 5.0,
            live_window_seconds: 5.0,
        };
        let summary = self.sink.end_trip_for_car_switch(config);
        self.sync_background_service();
        summary
    }

    /// Forgets every reading and calculated value held in memory for the
    /// car. The connection itself, its supported values and the settings of
    /// the newly chosen car stay
    pub(super) fn clear_car_memory(&mut self) {
        self.forget_chain_states();
        self.equation_state.reset_all();
        self.forget_chain_inputs();
        self.chains_forget_car_reports();
        self.fuel_totals.forget_inputs();
        self.round_derived_values.clear();
        self.runtime_derived_values.clear();
        self.round_asks_car = false;
        self.battery = Default::default();
        self.live_waiting.clear();
        self.live_sent = None;
        self.poll_index = 0;
        self.custom_turn = false;
        self.silence.forget();
        self.watch.start_over();
        self.found_units.clear();
        self.other_bus_units.clear();
        self.gm_scan = false;
        self.unit_faults = None;
        self.cluster_km = None;
        self.writes.forget_preview();
        self.truck_session.forget_values();
        self.sink.forget_car_statistics();
        #[cfg(desktop)]
        self.measured.clear();
    }

    /// The car was asked and not recognised (the identification ended with
    /// another outcome than "selected"). It counts as another car: what the
    /// car before left in memory is saved with that car and cleared, and the
    /// interface is told with car_switched, which names the car before as the
    /// one shown until the owner decides. The car before stays remembered, so
    /// choosing it in the prompt brings its saved data back.
    pub(super) fn leave_for_unrecognised_car(&mut self) {
        let held = if self.own.car.is_empty() {
            self.last_garage_car.clone()
        } else {
            self.own.car.clone()
        };
        if held.is_empty() {
            return;
        }
        self.save_car_memory();
        let trip = self.end_trip_for_car_switch();
        self.clear_car_memory();
        self.emit(
            "car_switched",
            json!({ "car": held, "previous": held, "trip": trip }),
        );
    }
}
