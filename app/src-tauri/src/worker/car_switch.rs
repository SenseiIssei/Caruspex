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
        self.clear_car_memory_for(false);
    }

    /// Clears the car's data after its connection ended. Only the fault watch
    /// keeps what an automatic reconnection needs.
    pub(super) fn clear_car_memory_after_disconnect(&mut self) {
        self.clear_car_memory_for(true);
    }

    fn clear_car_memory_for(&mut self, disconnecting: bool) {
        self.forget_chain_states();
        self.equation_state.reset_all();
        self.forget_chain_inputs();
        self.chains_forget_car_reports();
        self.fuel_totals.forget_inputs();
        self.round_derived_values.clear();
        self.runtime_derived_values.clear();
        self.round_asks_car = false;
        self.battery = Default::default();
        self.uncalibrated.clear();
        self.live_waiting.clear();
        self.live_sent = None;
        self.poll_index = 0;
        self.custom_turn = false;
        self.silence.forget();
        if disconnecting {
            self.watch.connection_ended();
        } else {
            self.watch.start_over();
        }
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
}
