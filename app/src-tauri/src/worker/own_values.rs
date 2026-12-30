// What the owner set for the own and manufacturer values of a car: which are
// never asked, and which stand in for a standard PID the car does not answer
// or answers worse. The interface keeps it with the car (state/ownValues.ts)
// and hands it over by the keys of this start.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use caruspex_data::ecu_addresses::alarm_units;
use caruspex_data::pids::find_pid;
use caruspex_i18n::l;
use caruspex_protocols::LiveValue;
use caruspex_record::{
    BuiltInDerived, ChainStage, ChainTarget, CustomPid, CustomReading, EquationValue,
    EquationValues, LocalHelper, Sources, StageValues, TorqueEquation, USER_KEY_BASE, check_cycles,
    convert_stage_unit,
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
    pub stand_ins: Vec<StandIn>,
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
            stand_ins: Default::default(),
            chains: Default::default(),
            keep: Default::default(),
            car: Default::default(),
            lookup_tables: Default::default(),
            tank_litres: None,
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
    /// The settings equations and tiles read, only for a car in the garage:
    /// without one, nothing is known about the car's settings.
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

    fn car_settings(&self) -> caruspex_record::CarSettings {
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

/// The value `key` is delivered as the standard PID `pid`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StandIn {
    pub pid: i32,
    pub key: i32,
    /// Pack reference resolved to this start's key when `key == 0`.
    pub pack: String,
    pub header: String,
    pub request: String,
    pub name: String,
    /// Also when the car has the standard PID; it is read then only while the
    /// value has none.
    pub always: bool,
    /// From the unit of the value to the one of the PID.
    pub factor: f64,
    pub offset: f64,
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

/// Stable negative state-key hash for a chain stage or local helper so its
/// stateful functions never collide with custom PID keys.
fn stage_state_key(target: &str, stage_id: &str, helper: &str) -> i32 {
    let mut h: u32 = 2166136261;
    for b in target
        .bytes()
        .chain([0])
        .chain(stage_id.bytes())
        .chain([0])
        .chain(helper.bytes())
    {
        h ^= u32::from(b);
        h = h.wrapping_mul(16777619);
    }
    -((h & 0x3FFF_FFFF) as i32 + 1)
}

fn utc_day() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// EquationValues view backed by the current round's custom readings and car
/// settings for evaluating override chain stages.
struct ChainRoundValues<'a> {
    list: &'a [CustomPid],
    readings: &'a [CustomReading],
    car: &'a caruspex_record::CarSettings,
    final_pids: &'a HashMap<u8, Option<f64>>,
    raw_pids: &'a HashMap<u8, Option<f64>>,
}

impl EquationValues for ChainRoundValues<'_> {
    fn baro_psi(&self) -> Option<f64> {
        None
    }

    fn named(&self, name: &str) -> Option<EquationValue> {
        let wanted = name.trim();
        self.list
            .iter()
            .zip(self.readings)
            .find(|(p, _)| {
                p.name.trim().eq_ignore_ascii_case(wanted)
                    || p.short_name.trim().eq_ignore_ascii_case(wanted)
            })
            .and_then(|(_, r)| r.ok.then_some(EquationValue::Number(r.value.value)))
    }

    fn by_pid(&self, pid: &str) -> Option<EquationValue> {
        if let Some(num) = caruspex_record::standard_pid(pid)
            && let Some(val) = self.final_pids.get(&num)
        {
            return (*val).map(EquationValue::Number);
        }
        let wanted = u64::from_str_radix(pid, 16).ok()?;
        self.list
            .iter()
            .zip(self.readings)
            .find(|(p, _)| u64::from_str_radix(&p.request, 16).ok() == Some(wanted))
            .and_then(|(_, r)| r.ok.then_some(EquationValue::Number(r.value.value)))
    }

    fn car_setting(&self, name: &str) -> Option<f64> {
        caruspex_record::CarSetting::from_name(name).and_then(|s| s.value(self.car))
    }

    fn car_value(&self, name: &str) -> Option<EquationValue> {
        match caruspex_record::CarSetting::from_name(name).and_then(|s| s.read(self.car))? {
            caruspex_record::CarValue::Number(v) => Some(EquationValue::Number(v)),
            caruspex_record::CarValue::Text(text) => {
                Some(EquationValue::Text { text, number: None })
            }
        }
    }

    fn raw_pid(&self, pid: &str) -> Option<EquationValue> {
        let num = caruspex_record::standard_pid(pid)?;
        self.raw_pids
            .get(&num)
            .copied()
            .flatten()
            .map(EquationValue::Number)
    }

    fn raw_named(&self, name: &str) -> Option<EquationValue> {
        self.named(name)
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

    /// Built-in derived values of this round, with override chains applied once.
    /// Only values that are in the round are evaluated, so a chain of a value
    /// nobody asked for is not advanced.
    pub(super) fn chained_derived_for_round(
        &mut self,
        list: &[CustomPid],
        readings: &[CustomReading],
        state: Option<&mut caruspex_record::EquationState>,
    ) -> BTreeMap<i32, Option<f64>> {
        self.ensure_fuel_totals_loaded();
        if let Some(state) = state {
            std::mem::swap(&mut self.equation_state, state);
            self.fill_round_derived(list, readings);
            std::mem::swap(&mut self.equation_state, state);
        } else {
            self.fill_round_derived(list, readings);
        }
        self.round_derived_values.clone()
    }

    fn fill_round_derived(&mut self, list: &[CustomPid], readings: &[CustomReading]) {
        self.round_derived_values.clear();
        let derived: Vec<BuiltInDerived> = list
            .iter()
            .filter_map(|p| BuiltInDerived::from_key(p.key))
            .collect();
        for derived in derived {
            self.derived_with_chains_once(derived, list, readings);
        }
    }

    /// Evaluates one built-in derived value with its override chains, at most
    /// once per round. Distance to empty reuses the chained fuel remaining and
    /// fuel economy of the same round instead of running those chains again.
    pub(super) fn derived_with_chains_once(
        &mut self,
        derived: BuiltInDerived,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<f64> {
        if let Some(cached) = self.round_derived_values.get(&derived.key()) {
            return *cached;
        }
        let value = if derived == BuiltInDerived::DistanceToEmpty {
            let rem = self.derived_with_chains_once(BuiltInDerived::FuelRemaining, list, readings);
            let econ = self.derived_with_chains_once(BuiltInDerived::FuelEconomy, list, readings);
            let mut value = caruspex_record::compute_distance_to_empty(rem, econ);
            for target in Self::built_in_chain_targets(derived) {
                if self.is_chain_blocked(&target) {
                    value = None;
                    break;
                }
                if let Some(stages) = self.enabled_named_chain(&target) {
                    value = self.evaluate_named_chain(&target, &stages, value, list, readings);
                }
            }
            value
        } else {
            self.eval_built_in_derived_with_chains(derived, list, readings)
        };
        self.round_derived_values.insert(derived.key(), value);
        value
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
        let mut extra = Vec::new();
        for pid in list.iter() {
            let Some(derived) = BuiltInDerived::from_key(pid.key) else {
                continue;
            };
            let mut targets = Self::built_in_chain_targets(derived);
            if derived == BuiltInDerived::DistanceToEmpty {
                targets.extend(Self::built_in_chain_targets(BuiltInDerived::FuelRemaining));
                targets.extend(Self::built_in_chain_targets(BuiltInDerived::FuelEconomy));
            }
            for target in targets {
                if let Some(stages) = self.enabled_named_chain(&target) {
                    for st in stages.iter().filter(|s| s.enabled) {
                        if let Some(k) = st.source_key
                            && !list.iter().any(|p| p.key == k)
                            && !extra.contains(&k)
                        {
                            extra.push(k);
                        }
                    }
                }
            }
        }
        for k in extra {
            if let Some(p) = self.find_custom(k) {
                list.push(p);
            }
        }
    }

    /// Whether an override chain, or a blocked chain, governs this built-in value.
    pub(super) fn derived_chain_governs(&self, derived: BuiltInDerived) -> bool {
        let mut targets = Self::built_in_chain_targets(derived);
        if derived == BuiltInDerived::DistanceToEmpty {
            targets.extend(Self::built_in_chain_targets(BuiltInDerived::FuelRemaining));
            targets.extend(Self::built_in_chain_targets(BuiltInDerived::FuelEconomy));
        }
        targets
            .iter()
            .any(|t| self.is_chain_blocked(t) || self.enabled_named_chain(t).is_some())
    }

    /// The trip computer results, from a trip computer attached for a test or
    /// from the one the sink feeds.
    pub(super) fn trip_metrics(&self) -> Option<[f64; 8]> {
        if let Some(trip) = &self.trip {
            return trip.lock().ok().map(|trip| trip.metrics());
        }
        self.sink.trip_metrics()
    }

    /// Stores and emits a set of built-in derived values when their source read finishes.
    pub(super) fn publish_derived_values(
        &mut self,
        updates: &[(caruspex_record::BuiltInDerived, Option<f64>)],
    ) {
        let mut live = Vec::new();
        for &(derived, reading) in updates {
            match reading.filter(|v| v.is_finite()) {
                Some(v) => {
                    self.runtime_derived_values.insert(derived.key(), v);
                    live.push(to_row(&derived.live_value(v)));
                }
                None => {
                    self.runtime_derived_values.remove(&derived.key());
                }
            }
        }
        if !live.is_empty() {
            self.emit_live(&live);
        }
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
        for s in &mut own.stand_ins {
            if s.key == 0
                && !s.pack.is_empty()
                && let Some(key) =
                    caruspex_record::resolve_fuel_key(&s.pack, &s.header, &s.request, &s.name)
            {
                s.key = key;
            }
        }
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
        let alarm = alarm_units(self.car_family.as_deref().unwrap_or_default());
        own.stand_ins.retain(|s| {
            !own.off.contains(&s.key)
                && find_pid(s.pid)
                    .and_then(|p| p.values.first())
                    .is_some_and(|v| v.text.is_none())
                && self
                    .find_custom(s.key)
                    .is_some_and(|p| !p.asks_one_of(&alarm))
        });
        if own == self.own {
            return;
        }
        let before = self.polled_with_sources();
        let new: Vec<i32> = own
            .stand_ins
            .iter()
            .filter(|s| !self.own.stand_ins.contains(s))
            .map(|s| s.pid)
            .collect();
        self.put_by();
        if own.lookup_tables != self.own.lookup_tables {
            self.lookup_tables = caruspex_record::LookupTables::from_raw(own.lookup_tables.clone());
        }
        self.car_settings = own.car_settings();
        self.garage_derived_values = own.garage_derived_values();
        let was = std::mem::replace(&mut self.own, own);
        // The mixed-tank price of the connected car (PR #578), also while the
        // trip page is closed. A changed price during a trip counts from now.
        self.ensure_fuel_totals_loaded();
        let price = self.own.fuel_price_per_litre;
        if price != self.fuel_totals.integrator.price_per_litre {
            let from_now =
                self.trip_running && self.fuel_totals.integrator.price_per_litre.is_some();
            self.fuel_totals.integrator.set_price(price, from_now);
        }
        self.fuel_totals.fuel_log_l_per_100km = match self.own.car_data.get("FuelLogConsumption") {
            Some(caruspex_record::CarValue::Number(v)) => Some(*v),
            _ => None,
        };
        // A stand-in that is gone leaves no raw value behind.
        self.uncalibrated.clear();
        self.rebuild_chains();
        self.keep_others(&was);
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
    }

    /// Builds `active_chains` from `own.chains` plus migrated legacy
    /// `own.stand_ins`, and runs cycle validation.
    pub(super) fn rebuild_chains(&mut self) {
        let mut chains: BTreeMap<ChainTarget, Vec<ChainStage>> = BTreeMap::new();
        for (raw_key, stages) in &self.own.chains {
            let Some(target) = ChainTarget::from_key(raw_key) else {
                continue;
            };
            let converted: Vec<ChainStage> = stages
                .iter()
                .map(|st| ChainStage {
                    id: st.id.clone(),
                    owner: st.owner.clone(),
                    formula: st.formula.clone(),
                    helpers: st
                        .helpers
                        .iter()
                        .map(|h| LocalHelper {
                            name: h.name.clone(),
                            equation: h.equation.clone(),
                            keep_state: h.keep_state,
                        })
                        .collect(),
                    source_key: (st.key != 0 && !self.own.off.contains(&st.key)).then_some(st.key),
                    factor: st.factor,
                    offset: st.offset,
                    enabled: st.enabled,
                    keep_state: st.keep_state,
                })
                .collect();
            if !converted.is_empty() {
                chains.insert(target, converted);
            }
        }
        // Migrate legacy stand-ins for any PID without an explicit chain.
        for (idx, s) in self.own.stand_ins.iter().enumerate() {
            let target = ChainTarget::StandardPid(s.pid);
            if chains.contains_key(&target) {
                continue;
            }
            let enabled = self.stands_in(s);
            chains.insert(
                target,
                vec![ChainStage {
                    id: format!("legacy-{idx}"),
                    owner: "stand_in".to_string(),
                    formula: String::new(),
                    helpers: Vec::new(),
                    source_key: Some(s.key),
                    factor: s.factor,
                    offset: s.offset,
                    enabled,
                    keep_state: self.own.keep.contains(&s.key),
                }],
            );
        }
        self.chain_blocked.clear();
        let pool = self.user_pids.lock().map(|g| g.clone()).unwrap_or_default();
        if let Err(err) = check_cycles(&chains, &pool, &[]) {
            for target in chains.keys() {
                let disp = target.display_name();
                if err.path.iter().any(|p| p.contains(&disp)) {
                    self.chain_blocked.insert(target.clone());
                }
            }
            self.emit(
                "chain_warning",
                json!({ "kind": "cycle", "path": err.path, "message": err.to_string() }),
            );
        }
        self.active_chains = chains;
        self.chain_final_pids.clear();
        for (target, stages) in &self.active_chains {
            if let ChainTarget::StandardPid(pid) = *target
                && let Ok(num) = u8::try_from(pid)
                && stages.iter().any(|s| s.enabled)
            {
                self.chain_final_pids.insert(num, None);
            }
        }
    }

    pub(super) fn enabled_pid_chain(&self, pid: i32) -> Option<&[ChainStage]> {
        let target = ChainTarget::StandardPid(pid);
        if self.chain_blocked.contains(&target) {
            return None;
        }
        let stages = self.active_chains.get(&target)?;
        stages
            .iter()
            .any(|s| s.enabled)
            .then_some(stages.as_slice())
    }

    fn pid_chain_keys(&self, pid: i32) -> Vec<i32> {
        let Some(stages) = self.enabled_pid_chain(pid) else {
            return Vec::new();
        };
        let mut keys = Vec::new();
        for st in stages.iter().filter(|s| s.enabled) {
            if let Some(k) = st.source_key
                && !keys.contains(&k)
            {
                keys.push(k);
            }
        }
        keys
    }

    /// Whether this one is read in place of its standard PID.
    fn stands_in(&self, s: &StandIn) -> bool {
        s.always || (!self.supported.is_empty() && !self.supported.contains(&s.pid))
    }

    fn stand_in_for(&self, pid: i32) -> Option<&StandIn> {
        self.own
            .stand_ins
            .iter()
            .find(|s| s.pid == pid && self.stands_in(s))
    }

    /// Splits what the pages and active calibration curves asked for into the
    /// standard PIDs and the values that stand in for one.
    pub(super) fn share_out(&mut self) {
        self.poll_pids = Vec::new();
        self.standing = Vec::new();
        let mut combined = self.asked_pids.clone();
        if !self.live_timing {
            for &pid in self
                .cal_poll_pids
                .iter()
                .chain(&self.trip_poll_pids)
                .chain(&self.fuel_poll_pids)
            {
                if !combined.contains(&pid) {
                    combined.push(pid);
                }
            }
        }
        for pid in combined {
            let target = ChainTarget::StandardPid(pid);
            if self.chain_blocked.contains(&target) {
                continue;
            }
            if let Some(stages) = self.enabled_pid_chain(pid) {
                let first_uses_input = stages
                    .iter()
                    .find(|s| s.enabled)
                    .is_some_and(|s| s.uses_input());
                if first_uses_input
                    && (self.supported.is_empty() || self.supported.contains(&pid))
                    && !self.poll_pids.contains(&pid)
                {
                    self.poll_pids.push(pid);
                }
                if let Some(s) = self.stand_in_for(pid).cloned()
                    && !self
                        .standing
                        .iter()
                        .any(|x| x.pid == s.pid && x.key == s.key)
                {
                    self.standing.push(s);
                }
            } else if let Some(s) = self.stand_in_for(pid).cloned() {
                if !self
                    .standing
                    .iter()
                    .any(|x| x.pid == s.pid && x.key == s.key)
                {
                    self.standing.push(s);
                }
            } else if (self.supported.is_empty() || self.supported.contains(&pid))
                && !self.poll_pids.contains(&pid)
            {
                self.poll_pids.push(pid);
            }
        }
        self.poll_index = 0;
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
        self.trip_poll_pids = self.trip_poll_needs();
        self.rebuild_chains();
        self.share_out();
        self.tell_stand_ins();
    }

    /// The standard PIDs the car lacks and a value stands in for: the pages
    /// offer them like the others.
    fn tell_stand_ins(&self) {
        let pids: Vec<i32> = self
            .own
            .stand_ins
            .iter()
            .filter(|s| self.stands_in(s) && !self.supported.contains(&s.pid))
            .map(|s| s.pid)
            .collect();
        self.emit("stand_ins", json!({ "pids": pids }));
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
        let standing = self.standing.iter().map(|s| s.key);
        let chain_keys: Vec<i32> = self
            .asked_pids
            .iter()
            .chain(&self.cal_poll_pids)
            .chain(&self.trip_poll_pids)
            .chain(&self.fuel_poll_pids)
            .flat_map(|&pid| self.pid_chain_keys(pid))
            .collect();
        for key in self
            .custom_poll_keys
            .iter()
            .copied()
            .chain(cal.iter().copied())
            .chain(standing)
            .chain(chain_keys)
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
        for key in before.iter().filter(|k| !now.contains(k)) {
            self.equation_state.mark_gap(*key);
        }
        if !self.own.keep.is_empty() && before.iter().any(|k| !now.contains(k)) {
            self.put_by();
        }
        if now.is_empty() {
            self.equation_state.reset_all();
        }
        for key in before.iter().filter(|k| !now.contains(k)) {
            self.equation_state.reset_pid(*key);
        }
    }

    pub(super) fn leave_unused_sessions(&mut self) {
        if !self.needs_session(&self.polled_custom()) {
            self.sessions.leave_all(&mut self.elm);
        }
    }

    /// Evaluates an ordered override chain for a standard PID.
    /// Never falls back to the vehicle's native PID when an enabled chain
    /// produces no value.
    fn evaluate_pid_chain(
        &mut self,
        pid: i32,
        stages: &[ChainStage],
        list: &[CustomPid],
        readings: &[CustomReading],
        native_value: Option<f64>,
    ) -> Option<LiveValue> {
        let target = ChainTarget::StandardPid(pid);
        let tkey = target.key();
        let now_secs = super::app_seconds();
        let lookup_tables = self.active_car_lookup_tables();
        let car_settings = self.active_car_settings();
        let mut raw_pids = HashMap::new();
        if let Ok(num) = u8::try_from(pid) {
            raw_pids.insert(num, native_value);
        }
        let mut current: Option<f64> = native_value;
        let mut cal_input: Option<f64> = None;

        let mut trace: Vec<serde_json::Value> = Vec::new();
        for stage in stages.iter().filter(|s| s.enabled) {
            let stage_in = current;
            if stage.owner == "calibration"
                || stage.formula.to_ascii_uppercase().contains("INTERP(")
            {
                cal_input = stage_in;
            }
            let next_val = if !stage.formula.is_empty() {
                let mut locals: HashMap<String, EquationValue> = HashMap::new();
                let mut substituted = false;
                let base_vals = ChainRoundValues {
                    list,
                    readings,
                    car: &car_settings,
                    final_pids: &self.chain_final_pids,
                    raw_pids: &raw_pids,
                };
                for h in &stage.helpers {
                    let eq = TorqueEquation::new(&h.equation);
                    let (res, sub) = {
                        let sv = StageValues::new(
                            &base_vals,
                            &target,
                            stage_in.map(EquationValue::Number),
                            &locals,
                        );
                        let skey = stage_state_key(&tkey, &stage.id, &h.name);
                        let res = eq.value_with_tables(
                            &[],
                            &sv,
                            Some(&mut self.equation_state),
                            skey,
                            now_secs,
                            &lookup_tables,
                        );
                        (res, sv.substituted())
                    };
                    if let Ok(val) = res {
                        locals.insert(h.name.trim().to_ascii_lowercase(), val);
                    }
                    substituted |= sub;
                }
                let eq = TorqueEquation::new(&stage.formula);
                let sv = StageValues::new(
                    &base_vals,
                    &target,
                    stage_in.map(EquationValue::Number),
                    &locals,
                );
                let skey = stage_state_key(&tkey, &stage.id, "");
                let out = eq
                    .value_with_tables(
                        &[],
                        &sv,
                        Some(&mut self.equation_state),
                        skey,
                        now_secs,
                        &lookup_tables,
                    )
                    .ok()
                    .and_then(|v| v.number())
                    .filter(|v| v.is_finite())
                    .and_then(|v| stage.scale(v));
                substituted |= sv.substituted();
                if substituted {
                    let key = (
                        self.own.car.clone(),
                        tkey.clone(),
                        stage.id.clone(),
                        utc_day(),
                    );
                    if self.chain_legacy_logged.insert(key) {
                        eprintln!(
                            "chain legacy self-reference: car={} target={} stage={} (use INPUT() instead)",
                            self.own.car,
                            target.display_name(),
                            stage.id
                        );
                    }
                }
                out
            } else if let Some(src_key) = stage.source_key {
                let target_unit = find_pid(pid)
                    .and_then(|spec| spec.values.first())
                    .map(|v| v.unit)
                    .unwrap_or("");
                list.iter().position(|p| p.key == src_key).and_then(|at| {
                    let r = &readings[at];
                    if r.ok {
                        if let Some(u) = r.uncalibrated
                            && cal_input.is_none()
                        {
                            cal_input =
                                Self::stage_source_value(stage, u, &r.value.unit, target_unit);
                        }
                        Self::stage_source_value(stage, r.value.value, &r.value.unit, target_unit)
                    } else {
                        None
                    }
                })
            } else {
                None
            };
            current = next_val;
            trace.push(serde_json::json!({ "id": stage.id, "input": stage_in, "output": current }));
        }
        self.note_chain_trace(&tkey, trace);

        if let Some(raw) = cal_input {
            self.uncalibrated.insert(pid, raw);
        } else {
            self.uncalibrated.remove(&pid);
        }
        if let Ok(num) = u8::try_from(pid) {
            self.chain_final_pids.insert(num, current);
        }
        let val = current?;
        let spec = find_pid(pid)?;
        let first = spec.values.first()?;
        Some(LiveValue {
            pid,
            key: first.key,
            sub: first.sub,
            name: first.name.to_string(),
            unit: first.unit.to_string(),
            value: val,
            warn: first.warns(val),
            category: spec.category,
            display_min: first.display_min,
            display_max: first.display_max,
            ..LiveValue::default()
        })
    }

    fn stage_source_value(
        stage: &ChainStage,
        value: f64,
        from_unit: &str,
        to_unit: &str,
    ) -> Option<f64> {
        if (stage.factor - 1.0).abs() > f64::EPSILON || stage.offset != 0.0 {
            stage.scale(value)
        } else {
            convert_stage_unit(value, from_unit, to_unit).and_then(|c| stage.scale(c))
        }
    }

    fn target_unit(&self, target: &ChainTarget, list: &[CustomPid]) -> String {
        match target {
            ChainTarget::StandardPid(pid) => find_pid(*pid)
                .and_then(|spec| spec.values.first())
                .map(|v| v.unit.to_string())
                .unwrap_or_default(),
            ChainTarget::J1939Spn(spn) => caruspex_protocols::j1939::params::find_param(*spn)
                .map(|p| p.unit.to_string())
                .unwrap_or_default(),
            ChainTarget::Named(name) => {
                if let Some(d) = BuiltInDerived::ALL
                    .iter()
                    .find(|d| d.name().eq_ignore_ascii_case(name))
                {
                    return d.pid().unit;
                }
                list.iter()
                    .find(|p| p.name.trim().eq_ignore_ascii_case(name.trim()))
                    .map(|p| p.unit.clone())
                    .unwrap_or_default()
            }
        }
    }

    /// Whether a chain target is blocked due to a cycle.
    pub(super) fn is_chain_blocked(&self, target: &ChainTarget) -> bool {
        if self.chain_blocked.contains(target) {
            return true;
        }
        if let ChainTarget::Named(name) = target {
            return self.chain_blocked.iter().any(
                |t| matches!(t, ChainTarget::Named(other) if other.eq_ignore_ascii_case(name)),
            );
        }
        false
    }

    /// The enabled chain of a built-in calculated value, manufacturer/user
    /// value, or J1939 SPN, if any.
    pub(super) fn enabled_named_chain(&self, target: &ChainTarget) -> Option<Vec<ChainStage>> {
        if self.is_chain_blocked(target) {
            return None;
        }
        let stages = self.active_chains.get(target).or_else(|| {
            if let ChainTarget::Named(name) = target {
                self.active_chains
                    .iter()
                    .find(|(k, _)| matches!(k, ChainTarget::Named(other) if other.eq_ignore_ascii_case(name)))
                    .map(|(_, v)| v)
            } else {
                None
            }
        })?;
        stages.iter().any(|s| s.enabled).then(|| stages.clone())
    }

    /// Applies any active override chain on a J1939 SPN (any SPN, not only
    /// 184/185). Returns Some(result) when an enabled or blocked chain
    /// governs this SPN (never falling back to native when the chain yields
    /// None), or None when no chain is active for this SPN.
    pub(super) fn apply_spn_chain(&mut self, spn: u32, native: Option<f64>) -> Option<Option<f64>> {
        let target = ChainTarget::J1939Spn(spn);
        if self.is_chain_blocked(&target) {
            return Some(None);
        }
        let stages = self.enabled_named_chain(&target)?;
        Some(self.evaluate_named_chain(&target, &stages, native, &[], &[]))
    }

    /// Applies any active override chain on a manufacturer or user value.
    /// Returns Some(result) when a chain governs this value, or None when
    /// no chain is configured for it.
    pub(super) fn apply_custom_value_chain(
        &mut self,
        pid: &CustomPid,
        native: Option<f64>,
        list: &[CustomPid],
        round_readings: &[CustomReading],
    ) -> Option<Option<f64>> {
        let target = ChainTarget::Named(pid.name.trim().to_string());
        if self.is_chain_blocked(&target) {
            return Some(None);
        }
        let stages = self.enabled_named_chain(&target)?;
        Some(self.evaluate_named_chain(&target, &stages, native, list, round_readings))
    }

    /// Runs the chain of a built-in calculated value or SPN. The base value is
    /// the built-in calculation (or the vehicle broadcast). An enabled chain is
    /// the authority: when it gives no value, the result is no value.
    pub(super) fn evaluate_named_chain(
        &mut self,
        target: &ChainTarget,
        stages: &[ChainStage],
        base: Option<f64>,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<f64> {
        let tkey = target.key();
        let now_secs = super::app_seconds();
        let lookup_tables = self.active_car_lookup_tables();
        let car_settings = self.active_car_settings();
        let raw_pids = HashMap::new();
        let mut current = base;
        let mut trace: Vec<serde_json::Value> = Vec::new();
        for stage in stages.iter().filter(|s| s.enabled) {
            let stage_in = current;
            current = if !stage.formula.is_empty() {
                let mut locals: HashMap<String, EquationValue> = HashMap::new();
                let base_vals = ChainRoundValues {
                    list,
                    readings,
                    car: &car_settings,
                    final_pids: &self.chain_final_pids,
                    raw_pids: &raw_pids,
                };
                for h in &stage.helpers {
                    let eq = TorqueEquation::new(&h.equation);
                    let sv = StageValues::new(
                        &base_vals,
                        target,
                        stage_in.map(EquationValue::Number),
                        &locals,
                    );
                    let skey = stage_state_key(&tkey, &stage.id, &h.name);
                    if let Ok(val) = eq.value_with_tables(
                        &[],
                        &sv,
                        Some(&mut self.equation_state),
                        skey,
                        now_secs,
                        &lookup_tables,
                    ) {
                        locals.insert(h.name.trim().to_ascii_lowercase(), val);
                    }
                }
                let eq = TorqueEquation::new(&stage.formula);
                let sv = StageValues::new(
                    &base_vals,
                    target,
                    stage_in.map(EquationValue::Number),
                    &locals,
                );
                let skey = stage_state_key(&tkey, &stage.id, "");
                eq.value_with_tables(
                    &[],
                    &sv,
                    Some(&mut self.equation_state),
                    skey,
                    now_secs,
                    &lookup_tables,
                )
                .ok()
                .and_then(|v| v.number())
                .filter(|v| v.is_finite())
                .and_then(|v| stage.scale(v))
            } else if let Some(src_key) = stage.source_key {
                let target_unit = self.target_unit(target, list);
                list.iter().position(|p| p.key == src_key).and_then(|at| {
                    let r = &readings[at];
                    if r.ok {
                        Self::stage_source_value(stage, r.value.value, &r.value.unit, &target_unit)
                    } else {
                        None
                    }
                })
            } else {
                None
            };
            trace.push(serde_json::json!({ "id": stage.id, "input": stage_in, "output": current }));
        }
        self.note_chain_trace(&tkey, trace);
        current
    }

    /// Remembers the input and output of each enabled stage and tells the
    /// interface when they changed, so the Garage chain view can show them
    /// without sending requests.
    fn note_chain_trace(&mut self, tkey: &str, trace: Vec<serde_json::Value>) {
        if self.chain_traces.get(tkey) == Some(&trace) {
            return;
        }
        self.chain_traces.insert(tkey.to_string(), trace.clone());
        self.emit(
            "chain_stages",
            serde_json::json!({ "target": tkey, "stages": trace }),
        );
    }

    /// The rows of the standard PIDs delivered through active override chains.
    /// An enabled override chain is always the authority for its target: when
    /// it produces no value, never silently fall back to the native PID.
    pub(super) fn stand_in_rows(
        &mut self,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Vec<LiveRow> {
        let mut values = Vec::new();
        let pid_targets: Vec<(i32, Vec<ChainStage>)> = self
            .active_chains
            .iter()
            .filter_map(|(t, stages)| match *t {
                ChainTarget::StandardPid(pid)
                    if !self.chain_blocked.contains(t)
                        && stages.iter().any(|s| s.enabled)
                        && (self.asked_pids.contains(&pid)
                            || self.cal_poll_pids.contains(&pid)
                            || self.trip_poll_pids.contains(&pid)
                            || self.fuel_poll_pids.contains(&pid)
                            || self.standing.iter().any(|s| s.pid == pid)) =>
                {
                    Some((pid, stages.clone()))
                }
                _ => None,
            })
            .collect();
        for (pid, stages) in pid_targets {
            let native_needed = stages
                .iter()
                .find(|s| s.enabled)
                .is_some_and(|s| s.uses_input());
            let native =
                if native_needed && (self.supported.is_empty() || self.supported.contains(&pid)) {
                    self.with_obd(|o| o.read_live(pid)).map(|v| v.value)
                } else {
                    None
                };
            let value = self.evaluate_pid_chain(pid, &stages, list, readings, native);
            if pid == 0x2F && value.is_none() {
                // The delivered fuel level has no value: not the last one.
                self.fuel_totals.last_fuel_level_pct = None;
            }
            if value.is_none() && self.own.integrator_on {
                // An enabled chain that delivers no value is a failed reading
                // of that input: a gap event of its integral.
                if pid == 0x0D {
                    self.fuel_totals.integrator.on_speed_gap();
                } else if Worker::fuel_input(pid) {
                    self.fuel_totals.integrator.on_fuel_gap();
                }
            }
            // AI programs never receive values delivered through an override chain (#543).
            #[cfg(desktop)]
            self.measured.retain(|m| m.key != pid);
            values.extend(value);
        }
        values.iter().map(to_row).collect()
    }

    /// One reading of the values the start page shows as tiles, so they are
    /// not empty until a measurement runs.
    pub(super) fn read_tiles(&mut self) {
        for pid in TILES {
            self.read_tile(pid);
        }
    }

    fn read_tile(&mut self, pid: i32) {
        if self.chain_blocked.contains(&ChainTarget::StandardPid(pid)) {
            return;
        }
        if let Some(stages) = self.enabled_pid_chain(pid).map(<[ChainStage]>::to_vec) {
            let keys = self.pid_chain_keys(pid);
            let (list, readings, _) = if keys.is_empty() {
                (Vec::new(), Vec::new(), 0)
            } else {
                self.ask_custom(&keys)
            };
            let native_needed = stages
                .iter()
                .find(|s| s.enabled)
                .is_some_and(|s| s.uses_input());
            let native =
                if native_needed && (self.supported.is_empty() || self.supported.contains(&pid)) {
                    self.with_obd(|o| o.read_live(pid)).map(|v| v.value)
                } else {
                    None
                };
            // Never silently fall back to native when an enabled chain gives no value.
            if let Some(value) = self.evaluate_pid_chain(pid, &stages, &list, &readings, native) {
                self.emit_live(&[to_row(&value)]);
            }
            return;
        }
        let has = self.supported.is_empty() || self.supported.contains(&pid);
        if has && let Some(value) = self.with_obd(|o| o.read_live(pid)) {
            self.emit_live(&[to_row(&value)]);
        }
    }
}
