// Every manufacturer value known for the car, read once: one control unit
// after the other, so that what is read shows up right away, a unit the car
// does not have costs one question instead of one per value, and a cancel
// gets through between two units.
use std::sync::atomic::Ordering;

use caruspex_data::ecu_addresses::{alarm_units, ecu_names};
use caruspex_record::{CustomPid, CustomPidReader, UnitAnswer, values_by_unit};
use serde_json::json;

use super::Worker;

impl Worker {
    pub(super) fn read_car_values(&mut self, keys: &[i32]) {
        if !self.obd_ready {
            self.emit("car_values_finished", json!({ "cancelled": true }));
            return;
        }
        self.stop_live();
        self.voltage_timer.stop();
        self.cancel.store(false, Ordering::SeqCst);
        self.busy(true);

        if self.car_family.is_none() && !self.vin_asked {
            self.read_car_vin();
        }
        let family = self.car_family.clone().unwrap_or_default();
        let list: Vec<CustomPid> = keys
            .iter()
            .filter(|k| !self.active_car_disabled().contains(k))
            .filter_map(|&k| self.find_custom(k))
            .collect();
        // The interface leaves these out as well; nothing asks them unless
        // the user picks the value itself.
        let alarm = alarm_units(&family);
        let (left_out, list): (Vec<_>, Vec<_>) =
            list.into_iter().partition(|p| p.asks_one_of(&alarm));
        if !left_out.is_empty() {
            self.emit_unit(&left_out, "alarm", &[]);
        }

        let names = ecu_names(&family);
        let units = values_by_unit(list, self.elm.can_29bit());
        for (index, unit) in units.iter().enumerate() {
            if self.cancelled() {
                break;
            }
            let id = u32::from_str_radix(&unit[0].header, 16).ok();
            let target = unit[0].address_bytes.map_or(-1, |a| i32::from(a.target));
            let name = names
                .iter()
                .find(|d| Some(d.request) == id && d.extended_address == target)
                .map_or("", |d| d.name.as_str());
            self.emit(
                "car_values_progress",
                json!({ "name": name, "index": index, "total": units.len() }),
            );
            let lookup_tables = self.active_car_lookup_tables();
            let active_settings = self.active_car_settings();
            let (answer, readings) = {
                let mut unit = unit.clone();
                self.append_derived_sources(&mut unit);
                let mut elm = std::mem::take(&mut self.elm);
                let result = {
                    let mut reader = CustomPidReader::new(&mut elm);
                    reader.set_lookup_tables(lookup_tables);
                    reader.set_car_settings(active_settings);
                    reader.set_before_formulas(Box::new(|list, readings, state| {
                        self.chained_derived_for_round(list, readings, state)
                    }));
                    reader.read_unit(&unit)
                };
                self.elm = elm;
                result
            };
            let read: Vec<i32> = unit
                .iter()
                .zip(&readings)
                .filter(|(_, r)| r.ok)
                .map(|(p, _)| p.key)
                .collect();
            self.emit_readings(unit, readings);
            // Cut short by the cancel: that is no answer about the unit.
            if read.is_empty() && self.cancelled() {
                break;
            }
            let answer = match answer {
                UnitAnswer::Answered => "yes",
                UnitAnswer::Silent => "silent",
                UnitAnswer::AdapterRefused => "adapter",
                UnitAnswer::NotAsked => "session",
            };
            self.emit_unit(unit, answer, &read);
        }
        self.emit(
            "car_values_finished",
            json!({ "cancelled": self.cancelled() }),
        );
        self.busy(false);
    }

    fn emit_unit(&self, unit: &[CustomPid], answer: &str, read: &[i32]) {
        let missing: Vec<i32> = unit
            .iter()
            .map(|p| p.key)
            .filter(|k| !read.contains(k))
            .collect();
        self.emit(
            "car_values_unit",
            json!({ "answer": answer, "read": read, "missing": missing }),
        );
    }
}
