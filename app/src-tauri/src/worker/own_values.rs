// What the owner set for the own and manufacturer values of a car: which are
// never asked, and which stand in for a standard PID the car does not answer
// or answers worse. The interface keeps it with the car (state/ownValues.ts)
// and hands it over by the keys of this start.
use std::collections::{BTreeMap, BTreeSet, HashSet};

use caruspex_data::ecu_addresses::alarm_units;
use caruspex_data::pids::find_pid;
use caruspex_i18n::l;
use caruspex_record::{
    BuiltInDerived, ChainTarget, CustomPid, CustomReading, Sources, USER_KEY_BASE,
};
use serde::Deserialize;
use serde_json::json;

use super::Worker;
use super::convert::to_row;
use crate::rows::LiveRow;
use crate::texts::args;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OwnValues {
    /// Not asked and not worked out, whatever page is open.
    pub off: HashSet<i32>,
    /// Ordered override chains per target key (e.g. "pid:012F", "spn:185").
    #[serde(default)]
    pub chains: BTreeMap<String, Vec<WorkerChainStage>>,
    /// What these hold over time goes on at the next measurement of `car`.
    pub keep: HashSet<i32>,
    /// The id of the car in the garage, empty for one that is not in it.
    pub car: String,
    /// Named lookup tables of the car, for INTERP(expr:'name').
    #[serde(deserialize_with = "crate::garage::lenient_lookup_tables")]
    pub lookup_tables: BTreeMap<String, Vec<[f64; 2]>>,
    /// Tank capacity of the car in litres, for car{TankCapacity}.
    #[serde(default)]
    pub tank_litres: Option<f64>,
    /// Level in percent at which the fuel sender reaches its end.
    #[serde(default)]
    pub fuel_empty_reading_percent: Option<f64>,
    /// The most fuel the tank gave below empty, in litres.
    #[serde(default)]
    pub fuel_reserve_below_empty_litres: Option<f64>,
    /// Fuel of the engine, 1 petrol or 2 diesel, for car{FuelType}.
    #[serde(default)]
    pub engine_fuel: Option<f64>,
    /// Engine displacement in litres, for car{Displacement}.
    #[serde(default)]
    pub displacement_litres: Option<f64>,
    /// The other values of the active vehicle, read through carValue.
    #[serde(default, deserialize_with = "read_car_data")]
    pub car_data: BTreeMap<String, caruspex_record::CarValue>,
    /// Per car: poll the supported common inputs (speed, fuel rate, fuel
    /// level) in the background even when no page shows them.
    #[serde(default)]
    pub collect_fuel_data: bool,
    /// Per car: the shared fuel and distance integrator. On unless switched off.
    #[serde(default = "yes")]
    pub integrator_on: bool,
    /// Mixed-tank price per litre of the connected car (PR #578), or the
    /// typed trip price; none when neither is set.
    #[serde(default)]
    pub fuel_price_per_litre: Option<f64>,
    /// Built-in derived values calculated from Garage records (saved trips, fuel log).
    #[serde(default)]
    pub derived_values: BTreeMap<String, f64>,
}

fn yes() -> bool {
    true
}

impl Default for OwnValues {
    fn default() -> Self {
        Self {
            off: Default::default(),
            chains: Default::default(),
            keep: Default::default(),
            car: Default::default(),
            lookup_tables: Default::default(),
            tank_litres: None,
            fuel_empty_reading_percent: None,
            fuel_reserve_below_empty_litres: None,
            engine_fuel: None,
            displacement_litres: None,
            car_data: Default::default(),
            collect_fuel_data: false,
            integrator_on: true,
            fuel_price_per_litre: None,
            derived_values: BTreeMap::new(),
        }
    }
}

// caruspex-record does not use serde, so the worker reads the numbers and
// texts that the interface sends.
fn read_car_data<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<String, caruspex_record::CarValue>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Sent {
        Number(f64),
        Text(String),
    }
    let sent = BTreeMap::<String, Sent>::deserialize(d)?;
    Ok(sent
        .into_iter()
        .map(|(name, value)| {
            let value = match value {
                Sent::Number(n) => caruspex_record::CarValue::Number(n),
                Sent::Text(t) => caruspex_record::CarValue::Text(t),
            };
            (name, value)
        })
        .collect())
}

impl OwnValues {
    /// The totals of the saved trips and the fuel log, by key.
    fn garage_derived_values(&self) -> BTreeMap<i32, f64> {
        let mut values = BTreeMap::new();
        for (name, &value) in &self.derived_values {
            if value.is_finite()
                && let Some(derived) = BuiltInDerived::from_name(name)
            {
                values.insert(derived.key(), value);
            }
        }
        values
    }

    /// The settings equations and tiles read, only for a car in the garage:
    /// without one, nothing is known about the car's settings.
    pub(super) fn car_settings(&self) -> caruspex_record::CarSettings {
        if self.car.is_empty() {
            return caruspex_record::CarSettings::default();
        }
        let positive = |v: Option<f64>| v.filter(|v| v.is_finite() && *v > 0.0);
        caruspex_record::CarSettings {
            tank_litres: positive(self.tank_litres),
            engine_fuel: self.engine_fuel.filter(|v| *v == 1.0 || *v == 2.0),
            displacement_litres: positive(self.displacement_litres),
            other: self
                .car_data
                .iter()
                .filter(|(name, _)| caruspex_record::CarSetting::known(name))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkerLocalHelper {
    pub name: String,
    pub equation: String,
    pub keep_state: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkerChainStage {
    pub id: String,
    pub owner: String,
    pub formula: String,
    pub helpers: Vec<WorkerLocalHelper>,
    pub key: i32,
    pub pack: String,
    pub header: String,
    pub request: String,
    pub name: String,
    pub factor: f64,
    pub offset: f64,
    pub enabled: bool,
    pub keep_state: bool,
}

impl Default for WorkerChainStage {
    fn default() -> Self {
        Self {
            id: String::new(),
            owner: "user".to_string(),
            formula: String::new(),
            helpers: Vec::new(),
            key: 0,
            pack: String::new(),
            header: String::new(),
            request: String::new(),
            name: String::new(),
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }
    }
}

/// The values the start page shows as tiles.
const TILES: [i32; 4] = [0x05, 0x2F, 0x42, 0xA6];

/// The values of one round.
pub(super) struct OwnRound {
    /// The ones that were asked for, then the ones they are worked out from.
    pub list: Vec<CustomPid>,
    /// How many of them were asked for.
    pub asked: usize,
    /// Which values of the saved list the equations mean.
    pub sources: Sources,
    /// Which value lacks a source on purpose, and why.
    pub held: Vec<(i32, String)>,
}

impl Worker {
    /// All settings of the active vehicle, for the readers of equations.
    pub(super) fn active_car_settings(&self) -> caruspex_record::CarSettings {
        self.car_settings.clone()
    }

    /// The calculated values of this round with their chains, for the formulas
    /// that read them. Only values of the round are worked out, so a chain of
    /// a value nobody asked for holds still.
    pub(super) fn chained_derived_for_round(
        &mut self,
        list: &[CustomPid],
        readings: &[CustomReading],
        state: Option<&mut caruspex_record::EquationState>,
    ) -> BTreeMap<i32, Option<f64>> {
        self.ensure_fuel_totals_loaded();
        self.fuel_totals.note_time(super::clock::sample_seconds());
        let Some(state) = state else {
            return BTreeMap::new();
        };
        std::mem::swap(&mut self.equation_state, state);
        self.round_derived_values.clear();
        for pid in list {
            // A chain that reads a formula waits for the formulas.
            let ready = self.chains_of(pid).iter().all(|chain| {
                let read = |k: &i32| list.iter().zip(readings).any(|(p, r)| p.key == *k && r.ok);
                chain.keys.iter().all(read)
            });
            if let Some(derived) = BuiltInDerived::from_key(pid.key).filter(|_| ready) {
                self.derived_with_chains(derived, list, readings);
            }
        }
        std::mem::swap(&mut self.equation_state, state);
        self.round_derived_values.clone()
    }

    /// Adds built-in derived values that equations of this list read by name,
    /// and the source stages of chains on those values, so a reader path that
    /// does not go through with_sources still evaluates formulas against them.
    pub(super) fn append_derived_sources(&self, list: &mut Vec<CustomPid>) {
        let users = self
            .user_pids
            .lock()
            .ok()
            .map(|g| g.clone())
            .unwrap_or_default();
        let mut i = 0;
        while i < list.len() {
            let equation = list[i].equation.clone();
            i += 1;
            for derived in BuiltInDerived::ALL {
                let name = derived.name();
                let needle = format!("val{{{name}}}");
                if !equation
                    .to_ascii_lowercase()
                    .contains(&needle.to_ascii_lowercase())
                {
                    continue;
                }
                if users
                    .iter()
                    .any(|p| p.name.trim().eq_ignore_ascii_case(name))
                {
                    continue;
                }
                if !list.iter().any(|p| p.key == derived.key()) {
                    list.push(derived.pid());
                }
            }
        }
        self.append_chain_sources(list);
    }

    /// Adds what the chains of these values read, so that the same round
    /// brings it.
    pub(super) fn append_chain_sources(&self, list: &mut Vec<CustomPid>) {
        let mut keys: Vec<i32> = Vec::new();
        for pid in list.iter() {
            for chain in self.chains_of(pid) {
                keys.extend(&chain.keys);
            }
        }
        for key in keys {
            if !list.iter().any(|p| p.key == key)
                && let Some(pid) = self.find_custom(key)
            {
                list.push(pid);
            }
        }
    }

    /// Keeps calculated values that something else read: a check, the battery
    /// page. The rows say what the tiles show now, also that one is gone. A
    /// value with a chain shows what comes out of the chain.
    pub(super) fn keep_derived_values(
        &mut self,
        updates: impl IntoIterator<Item = (BuiltInDerived, Option<f64>)>,
        list: &[CustomPid],
        readings: &[caruspex_record::CustomReading],
    ) -> Vec<LiveRow> {
        let mut rows = Vec::new();
        for (derived, value) in updates {
            let key = derived.key();
            let value = value.filter(|v| v.is_finite());
            let had = match value {
                Some(v) => self.runtime_derived_values.insert(key, v),
                None => self.runtime_derived_values.remove(&key),
            };
            if value.is_none() && had.is_none() {
                continue;
            }
            let shown = if self.governed_by_chain(&derived.pid()) {
                if list.is_empty() {
                    self.round_derived_values.remove(&key);
                }
                self.derived_with_chains(derived, list, readings)
            } else {
                value
            };
            let mut row = to_row(&derived.live_value(shown.unwrap_or_default()));
            if shown.is_none() {
                row.text = "\u{a0}".into();
            }
            rows.push(row);
        }
        rows
    }

    /// The same outside of a round of readings.
    pub(super) fn publish_derived_values(&mut self, updates: &[(BuiltInDerived, Option<f64>)]) {
        let rows = self.keep_derived_values(updates.iter().copied(), &[], &[]);
        self.emit_live(&rows);
    }

    /// One value of the active vehicle, the same as car{Name} in an equation.
    #[cfg(test)]
    pub(super) fn active_car_value(
        &self,
        setting: caruspex_record::CarSetting,
    ) -> Option<caruspex_record::CarValue> {
        setting.read(&self.active_car_settings())
    }

    /// Lookup tables of the active vehicle.
    pub(super) fn active_car_lookup_tables(&self) -> caruspex_record::LookupTables {
        self.lookup_tables.clone()
    }

    /// Disabled values of the active vehicle.
    pub(super) fn active_car_disabled(&self) -> &std::collections::HashSet<i32> {
        &self.own.off
    }

    /// Values of the active vehicle that keep their totals between measurements.
    pub(super) fn active_car_kept(&self) -> &std::collections::HashSet<i32> {
        &self.own.keep
    }

    pub(super) fn set_own_values(&mut self, mut own: OwnValues) {
        for stages in own.chains.values_mut() {
            for st in stages {
                if st.key == 0
                    && !st.pack.is_empty()
                    && let Some(key) = caruspex_record::resolve_fuel_key(
                        &st.pack,
                        &st.header,
                        &st.request,
                        &st.name,
                    )
                {
                    st.key = key;
                }
            }
        }
        // A standard PID that answers with text has no number for a chain to
        // work on, as for a stand-in.
        own.chains.retain(|raw_key, _| {
            if let Some(ChainTarget::StandardPid(pid)) = ChainTarget::from_key(raw_key)
                && find_pid(pid)
                    .and_then(|p| p.values.first())
                    .is_some_and(|v| v.text.is_some())
            {
                return false;
            }
            true
        });
        if own == self.own {
            return;
        }
        let kept_stages = self.kept_stages();
        let before = self.polled_with_sources();
        let new: Vec<i32> = own
            .chains
            .iter()
            .filter_map(|(key, stages)| {
                let new = self.own.chains.get(key) != Some(stages);
                match ChainTarget::from_key(key).filter(|_| new)? {
                    ChainTarget::StandardPid(pid) => Some(pid),
                    _ => None,
                }
            })
            .collect();
        // After a disconnect the interface names no car (car: ""). That is
        // not another car: what was read stays until another car of the
        // Garage is named. The last Garage car is remembered for that.
        let unnamed = own.car.is_empty();
        let held = self.last_garage_car.clone();
        let leaving = !unnamed && !held.is_empty() && held != own.car;
        if unnamed && !self.own.car.is_empty() {
            self.save_car_memory();
        }
        if leaving {
            self.save_car_memory();
        } else {
            self.put_by();
        }
        if own.lookup_tables != self.own.lookup_tables {
            self.lookup_tables = caruspex_record::LookupTables::from_raw(own.lookup_tables.clone());
        }
        self.car_settings = own.car_settings();
        self.garage_derived_values = own.garage_derived_values();
        let was = std::mem::replace(&mut self.own, own);
        if !unnamed {
            self.last_garage_car.clone_from(&self.own.car);
        }
        // The mixed-tank price of the connected car (PR #578), also while the
        // trip page is closed. What the trip burned so far keeps the price it
        // had, also when the app was closed in between.
        // Naming no car keeps the totals of the last car in memory.
        if !unnamed || self.last_garage_car.is_empty() {
            self.ensure_fuel_totals_loaded();
            self.take_tank_settings(&was);
        }
        let price = self.own.fuel_price_per_litre;
        if price != self.fuel_totals.integrator.price_per_litre {
            self.fuel_totals.integrator.set_price(price, true);
        }
        self.fuel_totals.fuel_log_l_per_100km = match self.own.car_data.get("FuelLogConsumption") {
            Some(caruspex_record::CarValue::Number(v)) => Some(*v),
            _ => None,
        };
        if leaving {
            let trip = self.end_trip_for_car_switch();
            self.clear_car_memory();
            self.restore_car_recent(false);
            self.apply_statistics_engine();
            self.emit(
                "car_switched",
                json!({ "car": self.own.car, "previous": held, "trip": trip }),
            );
        } else if !unnamed && held == self.own.car {
            // The same car again, after the interface named no car for a
            // while: everything goes on. Naming no car saved its recent
            // windows, which are read back here.
            if was.car.is_empty() {
                self.restore_car_recent(false);
            }
            self.apply_statistics_engine();
        } else if was.car != self.own.car {
            // The car of this connection became known: what was read until
            // now came from it. Only the chains start with its settings.
            self.forget_chain_states();
            self.forget_chain_inputs();
            self.restore_car_recent(true);
            self.apply_statistics_engine();
        } else {
            // The same car with another engine: its statistics follow it.
            self.apply_statistics_engine();
        }
        let chained_before = self.standard_chain_pids();
        self.rebuild_chains();
        self.keep_others(&was, kept_stages);
        self.share_out();
        self.forget_unread(&before);
        if !self.obd_ready || self.truck_connected() {
            return;
        }
        self.leave_unused_sessions();
        self.tell_stand_ins();
        // The tiles were filled right after connecting, before the car was
        // known and with it what stands in for them.
        if !self.poll_timer.active && !self.supported.is_empty() {
            for pid in TILES.into_iter().filter(|p| new.contains(p)) {
                self.read_tile(pid);
            }
        }
        self.sync_calibration_poll();
        if was.chains != self.own.chains || was.off != self.own.off {
            self.refresh_shown_chains(&chained_before);
        }
    }

    /// The standard PIDs a chain, running or blocked, has a say in.
    fn standard_chain_pids(&self) -> BTreeSet<i32> {
        self.chained_pids()
            .keys()
            .map(|&pid| i32::from(pid))
            .collect()
    }

    /// After a Garage change to the chains, Live values and Home show what
    /// each standard PID that had or has a chain gives now. A PID that
    /// nothing delivers any more, because its chain is gone or gives no
    /// value and the car does not have it, is shown as missing, not as its
    /// last value.
    fn refresh_shown_chains(&mut self, before: &BTreeSet<i32>) {
        let mut pids: BTreeSet<i32> = before.clone();
        pids.extend(self.standard_chain_pids());
        let mut rows = Vec::new();
        for pid in pids {
            if self.is_chained(pid) {
                match self.read_chain_once(pid) {
                    Some(value) => rows.push(to_row(&value)),
                    None => rows.extend(self.gone_row(pid)),
                }
            } else if self.car_has(pid) {
                // No answer now says nothing about the car: keep what is shown.
                if let Some(value) = self.with_obd(|o| o.read_live(pid)) {
                    rows.push(to_row(&value));
                }
            } else {
                rows.extend(self.gone_row(pid));
            }
        }
        self.emit_live(&rows);
    }

    /// The row of a standard PID that has no value now: the blank marker.
    fn gone_row(&self, pid: i32) -> Option<LiveRow> {
        let spec = find_pid(pid)?;
        let first = spec.values.first()?;
        let mut row = to_row(&caruspex_protocols::LiveValue {
            pid,
            key: first.key,
            sub: first.sub,
            name: first.name.to_string(),
            unit: first.unit.to_string(),
            category: spec.category,
            display_min: first.display_min,
            display_max: first.display_max,
            ..caruspex_protocols::LiveValue::default()
        });
        row.text = "\u{a0}".into();
        row.reason = l("kein Wert", "no value").to_string();
        Some(row)
    }

    /// Whether this standard PID may be asked: the car says it has it, or has
    /// not said yet which it has, and the connection can answer it.
    pub(super) fn car_has(&self, pid: i32) -> bool {
        (self.supported.is_empty() || self.supported.contains(&pid)) && !self.kkl_leaves_out(pid)
    }

    /// The data-wanted lookup: the standard PIDs wanted by the pages, the
    /// curves, a running trip and the collected fuel data, before chains
    /// split them into the ones asked of the car and the ones a chain
    /// delivers. Built-in derived values and user formulas that show them
    /// add speed, the fuel source of the car and fuel level through the
    /// collected fuel data.
    pub(super) fn data_wanted_standard_pids(&self) -> Vec<i32> {
        let mut pids: Vec<i32> = Vec::new();
        let background: &[&Vec<i32>] = if self.live_timing {
            &[]
        } else {
            &[
                &self.cal_poll_pids,
                &self.trip_poll_pids,
                &self.fuel_poll_pids,
            ]
        };
        for &pid in self
            .asked_pids
            .iter()
            .chain(background.iter().copied().flatten())
        {
            if !pids.contains(&pid) {
                pids.push(pid);
            }
        }
        pids
    }

    /// Settles which standard PIDs are asked for the pages, the curves, the
    /// trip computer and the collected fuel data, and which a chain delivers.
    pub(super) fn share_out(&mut self) {
        let pids = self.data_wanted_standard_pids();
        self.share_out_chains(pids);
        // The plan just changed: note now which inputs are requested.
        self.note_fuel_economy_plan();
    }

    /// The car has said which standard PIDs it has.
    pub(super) fn learn_supported(&mut self, supported: &BTreeSet<i32>) {
        if supported.is_empty() || self.supported == *supported {
            return;
        }
        self.supported.clone_from(supported);
        // The pages hear of it here as well: right after connecting, long
        // before somebody reads the faults.
        self.emit("car_pids", json!({ "pids": supported }));
        // The trip computer reads only the values the car has.
        self.rebuild_chains();
        self.trip_poll_pids = self.trip_poll_needs();
        self.share_out();
        self.tell_stand_ins();
    }

    /// The standard PIDs the car lacks and a value stands in for: the pages
    /// offer them like the others.
    fn tell_stand_ins(&self) {
        let pids = self.pids_only_from_chains();
        self.emit("stand_ins", json!({ "pids": pids }));
    }

    /// The standard PIDs that the polled user formulas, and the values they
    /// are worked out from, ask the car for in their own round.
    fn formula_standard_pids(&self) -> Vec<i32> {
        let round = self.with_sources(&self.polled_custom());
        let mut out = Vec::new();
        for pid in &round.list {
            let eq = caruspex_record::TorqueEquation::new(&pid.equation);
            for reference in eq.pid_refs().into_iter().chain(eq.raw_pid_refs()) {
                if let Some(n) = caruspex_record::standard_pid(&reference) {
                    let n = i32::from(n);
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
            }
        }
        out
    }

    /// The inputs requested now, from the data-wanted lookup: the standard
    /// PIDs the plan asks the car for, those a running chain delivers from
    /// requested inputs, and those the polled user formulas ask for.
    pub(super) fn data_wanted(&self) -> Vec<i32> {
        let mut out = self.poll_pids.clone();
        for pid in self
            .chain_delivered_pids()
            .into_iter()
            .chain(self.formula_standard_pids())
        {
            if !out.contains(&pid) {
                out.push(pid);
            }
        }
        out
    }

    /// The manufacturer and own values the loop reads: the ones the pages
    /// asked for, the ones active calibration curves need, and the ones that
    /// stand in for a standard PID.
    pub(super) fn polled_custom(&self) -> Vec<i32> {
        let mut keys: Vec<i32> = Vec::new();
        let cal: &[i32] = if self.live_timing {
            &[]
        } else {
            &self.cal_poll_custom
        };
        for key in self
            .custom_poll_keys
            .iter()
            .copied()
            .chain(cal.iter().copied())
            .chain(self.chain_keys())
        {
            if !self.active_car_disabled().contains(&key) && !keys.contains(&key) {
                keys.push(key);
            }
        }
        keys
    }

    /// These values without the ones that are switched off, behind them the
    /// ones they are worked out from.
    pub(super) fn with_sources(&self, keys: &[i32]) -> OwnRound {
        let list: Vec<CustomPid> = keys
            .iter()
            .filter(|k| !self.active_car_disabled().contains(k))
            .filter_map(|&k| self.find_custom(k))
            .collect();
        let mut round = OwnRound {
            asked: list.len(),
            list,
            sources: Sources::default(),
            held: Vec::new(),
        };
        // No built-in value is worked out from another one.
        let refers = |p: &CustomPid| p.key >= USER_KEY_BASE && p.equation.contains(['[', '{']);
        if !round.list.iter().any(refers) {
            return round;
        }
        let Ok(mut pool) = self.user_pids.lock().map(|g| g.clone()) else {
            return round;
        };
        // Built-in calculated values can be read by formulas as val{Name}.
        // User own values keep precedence through key ordering in references.rs.
        pool.extend(caruspex_record::BuiltInDerived::all_pids());
        let alarm = alarm_units(self.car_family.as_deref().unwrap_or_default());
        for i in 0..round.asked {
            if !refers(&round.list[i]) {
                continue;
            }
            let key = round.list[i].key;
            let mut seen = vec![key];
            let mut open = vec![round.list[i].equation.clone()];
            while let Some(equation) = open.pop() {
                for source in round.sources.of(&equation, &pool) {
                    if seen.contains(&source.key) {
                        continue;
                    }
                    seen.push(source.key);
                    let there = round.list.iter().any(|p| p.key == source.key);
                    let why = if self.active_car_disabled().contains(&source.key) {
                        Some(l(
                            "Die Quelle „%1“ ist ausgeschaltet.",
                            "The source \"%1\" is switched off.",
                        ))
                    } else if !there && source.asks_one_of(&alarm) {
                        Some(l(
                            "Die Quelle „%1“ fragt ein Steuergerät, das die Alarmanlage auslösen kann. Sie wird nur gelesen, wenn du sie selbst ankreuzt.",
                            "The source \"%1\" asks a control unit that can set off the alarm. It is only read when you tick it yourself.",
                        ))
                    } else {
                        None
                    };
                    if let Some(why) = why {
                        if round.held.iter().all(|(k, _)| *k != key) {
                            round.held.push((key, args(why, &[&source.name])));
                        }
                        continue;
                    }
                    if !there {
                        round.list.push(source.clone());
                    }
                    open.push(source.equation.clone());
                }
            }
        }
        round
    }

    /// Everything the loop reads, with the sources.
    pub(super) fn polled_with_sources(&self) -> Vec<i32> {
        let round = self.with_sources(&self.polled_custom());
        round.list.iter().map(|p| p.key).collect()
    }

    /// Values over time start anew once they are not read any more.
    pub(super) fn forget_unread(&mut self, before: &[i32]) {
        let now = self.polled_with_sources();
        // A value that is not read any more is not requested. Its open
        // interval is closed all the same, so nothing is added across the
        // time it was not read, and a kept value is saved that way.
        for key in before.iter().filter(|k| !now.contains(k)) {
            self.equation_state.mark_not_requested(*key);
        }
        if self.keeps_something() && before.iter().any(|k| !now.contains(k)) {
            self.put_by();
        }
        if now.is_empty() && !self.has_chain_runs() {
            self.equation_state.reset_all();
        }
        for key in before.iter().filter(|k| !now.contains(k)) {
            self.equation_state.reset_pid(*key);
            for chain in self
                .find_custom(*key)
                .map(|p| self.chains_of(&p))
                .into_iter()
                .flatten()
            {
                self.rest_chain(&chain);
            }
        }
    }

    pub(super) fn leave_unused_sessions(&mut self) {
        if !self.needs_session(&self.polled_custom()) {
            self.sessions.leave_all(&mut self.elm);
        }
    }

    /// One reading of the values the start page shows as tiles, so they are
    /// not empty until a measurement runs.
    pub(super) fn read_tiles(&mut self) {
        for pid in TILES {
            self.read_tile(pid);
        }
    }

    fn read_tile(&mut self, pid: i32) {
        if self.is_chained(pid) {
            // Nothing in place of a chain that gives no value.
            if let Some(value) = self.read_chain_once(pid) {
                self.emit_live(&[to_row(&value)]);
            }
            return;
        }
        if self.car_has(pid)
            && let Some(value) = self.with_obd(|o| o.read_live(pid))
        {
            self.emit_live(&[to_row(&value)]);
        }
    }
}
