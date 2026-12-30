// What the owner set for the own and manufacturer values of a car: which are
// never asked, and which stand in for a standard PID the car does not answer
// or answers worse. The interface keeps it with the car (state/ownValues.ts)
// and hands it over by the keys of this start.
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

use caruspex_data::ecu_addresses::alarm_units;
use caruspex_data::pids::find_pid;
use caruspex_i18n::l;
use caruspex_protocols::LiveValue;
use caruspex_record::{CustomPid, CustomReading, Sources, USER_KEY_BASE};
use serde::Deserialize;
use serde_json::json;

use super::Worker;
use super::convert::to_row;
use crate::rows::LiveRow;
use crate::texts::args;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OwnValues {
    /// Not asked and not worked out, whatever page is open.
    pub off: HashSet<i32>,
    pub stand_ins: Vec<StandIn>,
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

/// An applied fuel curve that the standard fuel level 012F is read through.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CalibratedFuel {
    /// Table name in the car's `lookupTables`.
    pub table: String,
    /// The value that reads the curve's sensor.
    pub key: i32,
    /// The value that reads 012F itself, when the sensor is 012F.
    pub reader: Option<CustomPid>,
}

/// Key of the value that reads 012F for an applied fuel curve.
const FUEL_012F_READER_KEY: i32 = crate::calibration::fit_store::FUEL_012F_READER_KEY;

/// The values the start page shows as tiles.
const TILES: [i32; 4] = [0x05, 0x2F, 0x42, 0xA6];

impl StandIn {
    /// The value as the standard PID: its name, unit, scale and limits.
    fn as_standard(&self, value: f64) -> Option<LiveValue> {
        let spec = find_pid(self.pid)?;
        let first = spec.values.first()?;
        let value = value * self.factor + self.offset;
        value.is_finite().then(|| LiveValue {
            pid: self.pid,
            key: first.key,
            sub: first.sub,
            name: first.name.to_string(),
            unit: first.unit.to_string(),
            value,
            warn: first.warns(value),
            category: spec.category,
            display_min: first.display_min,
            display_max: first.display_max,
            ..LiveValue::default()
        })
    }
}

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
    /// The calibration folder and the `garage.json` next to it.
    fn calibration_paths(&self) -> Option<(PathBuf, PathBuf)> {
        let base = self.calibration.borrow().folder()?.to_path_buf();
        let garage_path = base.parent()?.join("garage.json");
        Some((base, garage_path))
    }

    /// Works out whether an applied fuel curve of the connected car feeds
    /// 012F, and through which value. The stored stand-ins of the car are
    /// not changed: while the curve is applied, 012F is read through the
    /// curve's sensor and the table, and after a rollback the stand-in the
    /// car had (or none) is used again.
    ///
    /// The second value names the applied fuel curve and why 012F is not
    /// read through it, when there is such a curve.
    fn calibrated_fuel_for(
        &self,
        own: &OwnValues,
    ) -> (
        Option<CalibratedFuel>,
        Option<(String, crate::calibration::fit_store::FuelCurveNotInEffect)>,
    ) {
        use crate::calibration::fit_store::FuelCurveNotInEffect as Why;
        let Some((base, garage_path)) = self.calibration_paths() else {
            return (None, None);
        };
        // Most cars have no curve: the garage is not read for them.
        if !crate::calibration::store::has_curves(&base, &own.car) {
            return (None, None);
        }
        let Some(mut car) = crate::calibration::fit_store::stored_car(&garage_path, &own.car)
        else {
            return (None, None);
        };
        // The interface saves the garage a moment after it has sent a new
        // table, so the file may still have the old ones.
        car.lookup_tables.clone_from(&own.lookup_tables);
        let Some(curve) = crate::calibration::fit_store::applied_fuel_curve(&base, &own.car, &car)
        else {
            return (None, None);
        };
        let name = curve.name.clone();
        if let Some(stand_in) =
            crate::calibration::fit_store::conflicting_user_stand_in(&car, &curve)
        {
            return (None, Some((name, Why::new("standIn", stand_in))));
        }
        if curve.sensor.pack.is_empty()
            && matches!(
                curve.sensor.request.trim().to_ascii_uppercase().as_str(),
                "2F" | "012F"
            )
        {
            let reader = CustomPid {
                key: FUEL_012F_READER_KEY,
                name: "Fuel Tank Level Input".to_string(),
                request: "012F".to_string(),
                equation: "A*100/255".to_string(),
                unit: "%".to_string(),
                min_value: 0.0,
                max_value: 100.0,
                ..CustomPid::default()
            };
            return (
                Some(CalibratedFuel {
                    table: curve.name,
                    key: FUEL_012F_READER_KEY,
                    reader: Some(reader),
                }),
                None,
            );
        }
        let user = self.user_pids.lock().map(|g| g.clone()).unwrap_or_default();
        let key =
            crate::calibration::collector::resolve_sensor_key(&curve.sensor, &user).or_else(|| {
                let req = curve.sensor.request.trim().to_ascii_uppercase();
                let hdr = curve.sensor.header.trim().to_ascii_uppercase();
                user.iter()
                    .find(|p| {
                        !req.is_empty()
                            && p.request.trim().to_ascii_uppercase() == req
                            && (hdr.is_empty() || p.header.trim().to_ascii_uppercase() == hdr)
                            && (curve.sensor.name.is_empty() || p.name == curve.sensor.name)
                    })
                    .map(|p| p.key)
            });
        let Some(key) = key.filter(|k| *k >= 0x100) else {
            return (None, Some((name, Why::new("sensor", ""))));
        };
        (
            Some(CalibratedFuel {
                table: curve.name,
                key,
                reader: None,
            }),
            None,
        )
    }

    /// Puts the applied fuel curve in place of the 012F stand-in the
    /// interface sent, if there is one.
    fn apply_calibrated_fuel(&mut self, own: &mut OwnValues) {
        let (calibrated, not_in_effect) = self.calibrated_fuel_for(own);
        self.fuel_curve_check = not_in_effect
            .map(|(curve, why)| (own.car.clone(), curve, why))
            .or_else(|| {
                calibrated.as_ref().map(|c| {
                    (
                        own.car.clone(),
                        c.table.clone(),
                        crate::calibration::fit_store::FuelCurveNotInEffect::new("", ""),
                    )
                })
            });
        if let Some(c) = &calibrated {
            own.stand_ins.retain(|s| s.pid != 0x2F);
            own.stand_ins.push(StandIn {
                pid: 0x2F,
                key: c.key,
                always: true,
                factor: 1.0,
                offset: 0.0,
                ..StandIn::default()
            });
        }
        self.calibrated_fuel = calibrated;
    }

    /// What a stand-in reads. For 012F through the applied fuel curve it is
    /// the share of the full tank the table gives. The curve was measured with
    /// the raw sensor, so a sensor whose own equation has a table already
    /// (`INTERP`) goes in without that one, or it would be corrected twice.
    fn stand_in_value(&self, s: &StandIn, reading: &CustomReading) -> f64 {
        let value = reading.value.value;
        match &self.calibrated_fuel {
            Some(c) if s.pid == 0x2F && s.key == c.key => {
                self.lookup_tables.points(&c.table).map_or(value, |points| {
                    let raw = reading.uncalibrated.unwrap_or(value);
                    crate::calibration::fit_store::interpolate(points, raw)
                })
            }
            _ => value,
        }
    }

    fn is_calibrated_fuel(&self, s: &StandIn) -> bool {
        self.calibrated_fuel
            .as_ref()
            .is_some_and(|c| s.pid == 0x2F && s.key == c.key)
    }
}

impl Worker {
    /// All settings of the active vehicle, for the readers of equations.
    pub(super) fn active_car_settings(&self) -> caruspex_record::CarSettings {
        self.car_settings.clone()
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
        self.own_from_interface = own.clone();
        self.apply_calibrated_fuel(&mut own);
        for s in &mut own.stand_ins {
            if s.key == 0
                && !s.pack.is_empty()
                && let Some(key) =
                    caruspex_record::resolve_fuel_key(&s.pack, &s.header, &s.request, &s.name)
            {
                s.key = key;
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
            self.report_fuel_curve_use();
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
        let was = std::mem::replace(&mut self.own, own);
        // A stand-in that is gone leaves no raw value behind.
        self.uncalibrated.clear();
        self.keep_others(&was);
        self.share_out();
        self.forget_unread(&before);
        if !self.obd_ready || self.truck_connected() {
            self.report_fuel_curve_use();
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
        self.report_fuel_curve_use();
    }

    /// A calibration curve was applied or rolled back, or the garage was
    /// saved. The interface sends the own values again only when they
    /// changed, so an apply or rollback that leaves the lookup tables as they
    /// were would otherwise not reach the worker, and neither would a
    /// stand-in, which is only looked up in the saved garage.
    pub(super) fn refresh_applied_curve(&mut self) {
        self.set_own_values(self.own_from_interface.clone());
    }

    /// Notes whether the applied fuel curve of the car feeds 012F, for the
    /// Calibration tab, and writes a line to the log when an applied fuel
    /// curve is not used.
    fn report_fuel_curve_use(&mut self) {
        use crate::calibration::fit_store::FuelCurveNotInEffect as Why;
        let mut check = self.fuel_curve_check.take();
        if let Some((_, _, why)) = check.as_mut()
            && why.reason.is_empty()
        {
            // The curve was put in place; it is used only while its stand-in
            // is still among the ones read.
            let key = self.calibrated_fuel.as_ref().map(|c| c.key);
            let kept = key.is_some_and(|k| {
                self.own
                    .stand_ins
                    .iter()
                    .any(|s| s.pid == 0x2F && s.key == k)
            });
            if !kept {
                let off = key.is_some_and(|k| self.own.off.contains(&k));
                *why = Why::new(if off { "off" } else { "unavailable" }, "");
            }
        }
        let report = check
            .and_then(|(car, curve, why)| (!why.reason.is_empty()).then_some((car, curve, why)));
        let shared = self.calibration.borrow().shared();
        if let Some((car, curve, why)) = &report
            && shared.fuel_curve_not_in_effect(car, curve).as_ref() != Some(why)
        {
            self.log(format!(
                "Calibration: the applied fuel curve '{curve}' is not used for the fuel level 012F ({})",
                why.reason
            ));
        }
        shared.set_fuel_curve_not_in_effect(report);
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
            for &pid in self.cal_poll_pids.iter().chain(&self.trip_poll_pids) {
                if !combined.contains(&pid) {
                    combined.push(pid);
                }
            }
        }
        for pid in combined {
            match self.stand_in_for(pid).cloned() {
                Some(s) => {
                    if !self
                        .standing
                        .iter()
                        .any(|x| x.pid == s.pid && x.key == s.key)
                    {
                        self.standing.push(s);
                    }
                }
                None => {
                    if !self.poll_pids.contains(&pid) {
                        self.poll_pids.push(pid);
                    }
                }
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
        for key in self
            .custom_poll_keys
            .iter()
            .copied()
            .chain(cal.iter().copied())
            .chain(standing)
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
        let Ok(pool) = self.user_pids.lock() else {
            return round;
        };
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

    /// The rows of the standard PIDs these readings stand in for. Where one
    /// has no value the car is asked for the PID itself, when it has it.
    pub(super) fn stand_in_rows(
        &mut self,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Vec<LiveRow> {
        let mut values = Vec::new();
        for s in self.standing.clone() {
            let Some(at) = list.iter().position(|p| p.key == s.key) else {
                continue;
            };
            let own = readings[at]
                .ok
                .then(|| self.stand_in_value(&s, &readings[at]));
            let value = match own.and_then(|v| s.as_standard(v)) {
                None if self.supported.contains(&s.pid) => {
                    self.uncalibrated.remove(&s.pid);
                    self.with_obd(|o| o.read_live(s.pid))
                }
                value => {
                    let uncal = readings[at].uncalibrated.or_else(|| {
                        self.is_calibrated_fuel(&s)
                            .then_some(readings[at].value.value)
                    });
                    if let Some(raw) = readings[at]
                        .ok
                        .then_some(uncal)
                        .flatten()
                        .and_then(|u| s.as_standard(u))
                        .map(|v| v.value)
                    {
                        self.uncalibrated.insert(s.pid, raw);
                    } else {
                        self.uncalibrated.remove(&s.pid);
                    }
                    value
                }
            };
            #[cfg(desktop)]
            if readings[at].from_garage {
                self.measured.retain(|m| m.key != s.pid);
            } else {
                self.keep_for_ai(value.as_slice());
            }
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
        let own = self.stand_in_for(pid).cloned().and_then(|s| {
            let (_, readings, _) = self.ask_custom(&[s.key]);
            let reading = readings.first().filter(|r| r.ok)?;
            s.as_standard(self.stand_in_value(&s, reading))
        });
        let has = self.supported.is_empty() || self.supported.contains(&pid);
        let value = match own {
            None if has => self.with_obd(|o| o.read_live(pid)),
            own => own,
        };
        if let Some(value) = value {
            self.emit_live(&[to_row(&value)]);
        }
    }
}
