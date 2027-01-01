// Health, power, cell spread, charge and temperature of the traction battery
// as built-in app values (val{BatteryHealth} and the others). They are worked
// out from the pack values the battery page or the used car check already
// read, in the order of app/src/pages/ev/battery.ts, and never ask the car.
use caruspex_analysis::used_car::BatteryFacts;
use caruspex_data::pids::PidCategory;
use caruspex_record::{
    BuiltInDerived, CustomPid, CustomReading, OBDB_KEY_BASE, PACK_KEY_BASE, battery_values,
    pack_category, pack_values_en,
};
use std::collections::HashMap;

const BATTERY_DERIVED: [BuiltInDerived; 5] = [
    BuiltInDerived::BatteryHealth,
    BuiltInDerived::BatteryPower,
    BuiltInDerived::BatteryCellSpread,
    BuiltInDerived::BatteryCharge,
    BuiltInDerived::BatteryTemperature,
];

/// The pack values the battery values are worked out from, by their English
/// short names.
const INPUTS: [&str; 17] = [
    "SOH",
    "SOH LBC",
    "Full kWh",
    "BOL kWh",
    "Batt kW",
    "Batt V",
    "Batt A",
    "Cell V diff",
    "Cell V max",
    "Cell V min",
    "SOC display",
    "SOC",
    "SOC BMS",
    "SOC LBC",
    "Batt T max",
    "Batt T",
    "Batt T avg",
];

use super::Worker;
use crate::rows::LiveRow;

/// What the packs of the traction battery gave last.
#[derive(Default)]
pub(super) struct BatteryReadings {
    /// The pack the readings are from.
    pack: String,
    /// The last reading of each input, cells in volts.
    inputs: HashMap<&'static str, f64>,
    /// Which input a value of a built-in pack is, looked up once.
    names: HashMap<i32, Option<&'static str>>,
}

impl BatteryReadings {
    fn input(&mut self, pid: &CustomPid) -> Option<&'static str> {
        let known = |name: &str| INPUTS.into_iter().find(|n| *n == name);
        if !(PACK_KEY_BASE..OBDB_KEY_BASE).contains(&pid.key) {
            return known(&pid.short_name);
        }
        if let Some(name) = self.names.get(&pid.key) {
            return *name;
        }
        // Other packs use "Batt V" for the 12 V battery.
        let traction = pack_category(&pid.pack) == PidCategory::HybridEv;
        for value in pack_values_en(&pid.pack) {
            let name = if traction {
                known(&value.short_en)
            } else {
                None
            };
            self.names.insert(value.pid.key, name);
        }
        *self.names.entry(pid.key).or_default()
    }

    fn values(&self) -> [Option<f64>; 5] {
        battery_values(|name| self.inputs.get(name).copied())
    }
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
        let of_battery: Vec<_> = list
            .iter()
            .zip(readings)
            .filter(|(pid, _)| !pid.pack.is_empty())
            .filter_map(|(pid, reading)| Some((self.battery.input(pid)?, pid, reading)))
            .collect();
        let Some((_, first, _)) = of_battery.first() else {
            return Vec::new();
        };
        // One pack at a time. Another one only when this one is not read.
        if !of_battery
            .iter()
            .any(|(_, p, _)| p.pack == self.battery.pack)
        {
            self.battery.pack.clone_from(&first.pack);
            self.battery.inputs.clear();
        }
        for (name, pid, reading) in of_battery {
            if pid.pack != self.battery.pack {
                continue;
            }
            // A text stands for a missing value on the battery page.
            if reading.ok && reading.value.text.is_empty() && reading.value.value.is_finite() {
                let scale = if pid.unit == "mV" { 0.001 } else { 1.0 };
                self.battery
                    .inputs
                    .insert(name, reading.value.value * scale);
            } else if !reading.ok && !reading.value.text.is_empty() {
                self.battery.inputs.remove(name);
            }
        }
        let values = BATTERY_DERIVED.into_iter().zip(self.battery.values());
        self.keep_derived_values(values, list, readings)
    }

    /// The battery values the used car check read from one pack, by the
    /// names the check knows them by, in volts.
    pub(super) fn battery_rows_named(
        &mut self,
        pack: &str,
        got: &HashMap<&'static str, f64>,
    ) -> Vec<LiveRow> {
        if got.is_empty() {
            return Vec::new();
        }
        if self.battery.pack != pack {
            self.battery.pack = pack.to_string();
            self.battery.inputs.clear();
        }
        let finite = got.iter().filter(|(_, v)| v.is_finite());
        self.battery.inputs.extend(finite.map(|(n, v)| (*n, *v)));
        let values = BATTERY_DERIVED.into_iter().zip(self.battery.values());
        self.keep_derived_values(values, &[], &[])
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
        let values: Vec<_> = BATTERY_DERIVED.into_iter().zip(values).collect();
        self.publish_derived_values(&values);
    }
}
