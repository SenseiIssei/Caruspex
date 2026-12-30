// Health, power, cell spread, charge and temperature of the traction battery
// as built-in app values (val{BatteryHealth} and the others). They are worked
// out from the pack values the battery page or the used car check already
// read, in the order of app/src/pages/ev/battery.ts, and never ask the car.
use caruspex_analysis::used_car::BatteryFacts;
use caruspex_i18n::l;
use caruspex_record::{BuiltInDerived, CustomPid, CustomReading, battery_values};

const BATTERY_DERIVED: [BuiltInDerived; 5] = [
    BuiltInDerived::BatteryHealth,
    BuiltInDerived::BatteryPower,
    BuiltInDerived::BatteryCellSpread,
    BuiltInDerived::BatteryCharge,
    BuiltInDerived::BatteryTemperature,
];

use super::Worker;
use super::convert::to_row;
use crate::rows::LiveRow;

/// The English short name the battery page finds a pack value by.
fn short_name_en(pid: &CustomPid) -> String {
    caruspex_record::pack_values_en(&pid.pack)
        .into_iter()
        .find(|v| v.pid.key == pid.key)
        .map_or_else(|| pid.short_name.clone(), |v| v.short_en)
}

fn is_battery_input(name: &str) -> bool {
    matches!(
        name,
        "SOH"
            | "SOH LBC"
            | "Full kWh"
            | "BOL kWh"
            | "Batt kW"
            | "Batt V"
            | "Batt A"
            | "Cell V diff"
            | "Cell V max"
            | "Cell V min"
            | "SOC display"
            | "SOC"
            | "SOC BMS"
            | "SOC LBC"
            | "Batt T max"
            | "Batt T"
            | "Batt T avg"
    )
}

impl Worker {
    /// Takes the pack values of one round of readings, as the battery page
    /// keeps the last value of each, and returns the battery values to send
    /// with that round. A round without pack values of the battery changes
    /// nothing.
    pub(super) fn battery_rows_after(
        &mut self,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Vec<LiveRow> {
        let mut seen = false;
        for (pid, reading) in list.iter().zip(readings) {
            if pid.pack.is_empty() {
                continue;
            }
            let name = short_name_en(pid);
            if !is_battery_input(&name) {
                continue;
            }
            if self.battery_pack != pid.pack {
                // Another pack: what the one before gave is not its.
                self.battery_pack = pid.pack.clone();
                self.battery_inputs.clear();
                seen = true;
            }
            // A text stands for a missing value on the battery page.
            if reading.ok && reading.value.text.is_empty() && reading.value.value.is_finite() {
                // Cell voltages given in millivolts, in volts.
                let value = if pid.unit == "mV" {
                    reading.value.value / 1000.0
                } else {
                    reading.value.value
                };
                self.battery_inputs.insert(name, value);
                seen = true;
            } else if !reading.ok && !reading.value.text.is_empty() {
                self.battery_inputs.remove(&name);
                seen = true;
            }
        }
        if !seen {
            return Vec::new();
        }
        let inputs = self.battery_inputs.clone();
        let values = battery_values(|name| inputs.get(name).copied());
        self.store_battery_values(values)
    }

    /// The battery values the used car check read from one pack, by the
    /// names the check knows them by, in volts.
    pub(super) fn battery_rows_named(
        &mut self,
        pack: &str,
        got: &std::collections::HashMap<&'static str, f64>,
    ) -> Vec<LiveRow> {
        if got.is_empty() {
            return Vec::new();
        }
        if self.battery_pack != pack {
            self.battery_pack = pack.to_string();
            self.battery_inputs.clear();
        }
        for (name, value) in got {
            if value.is_finite() {
                self.battery_inputs.insert((*name).to_string(), *value);
            }
        }
        let inputs = self.battery_inputs.clone();
        let values = battery_values(|name| inputs.get(name).copied());
        self.store_battery_values(values)
    }

    /// After the used car check: its health, charge and cell spread, which
    /// it takes from the first pack that gave each, as named values. Power
    /// and temperature stay as the last readings of the battery page left
    /// them.
    pub(super) fn publish_checked_battery(&mut self, facts: Option<&BatteryFacts>) {
        let Some(facts) = facts.filter(|f| f.read) else {
            return;
        };
        let current =
            |app: BuiltInDerived, this: &Self| this.runtime_derived_values.get(&app.key()).copied();
        let values = [
            facts
                .soh
                .or_else(|| current(BuiltInDerived::BatteryHealth, self)),
            current(BuiltInDerived::BatteryPower, self),
            facts
                .cell_spread_v
                .or_else(|| current(BuiltInDerived::BatteryCellSpread, self)),
            facts
                .soc
                .or_else(|| current(BuiltInDerived::BatteryCharge, self)),
            current(BuiltInDerived::BatteryTemperature, self),
        ];
        let rows = self.store_battery_values(values);
        self.emit_live(&rows);
    }

    fn store_battery_values(&mut self, values: [Option<f64>; 5]) -> Vec<LiveRow> {
        let mut rows = Vec::new();
        for (app, value) in BATTERY_DERIVED.iter().zip(values) {
            let before = self.runtime_derived_values.get(&app.key()).copied();
            match value.filter(|v| v.is_finite()) {
                Some(v) => {
                    self.runtime_derived_values.insert(app.key(), v);
                    rows.push(to_row(&app.live_value(v)));
                }
                None => {
                    self.runtime_derived_values.remove(&app.key());
                    if before.is_some() {
                        let mut row = to_row(&app.live_value(0.0));
                        row.text = l("kein Wert", "no value").to_string();
                        rows.push(row);
                    }
                }
            }
        }
        rows
    }

    /// Forgets the pack values of the battery, for another car.
    pub(super) fn forget_battery_values(&mut self) {
        self.battery_pack.clear();
        self.battery_inputs.clear();
    }
}
