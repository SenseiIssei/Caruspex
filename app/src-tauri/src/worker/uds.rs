// Control units over UDS: the scan of every unit the family knows (also on
// the MS-CAN and SW-CAN of an OBDLink) and clearing a single unit.
use std::sync::atomic::Ordering;

use caruspex_data::dtc::{brand_family, brand_for_codes};
use caruspex_data::ecu_addresses;
use caruspex_data::ecu_addresses::{
    EcuDefinition, bmw_address_sweep, ecu_from_ids, ecu_names, ecu_scan_list, ford_ms_can_ecus,
    generic_ecu_sweep, gm_single_wire_ecus, is_partial_list, leave_out_alarm_units,
    name_swept_units, units_of_model, wide_ecu_sweep, wide_unit,
};
use caruspex_link::StnBus;
use caruspex_link::timing::sleep_ms;
use caruspex_protocols::functions::Way;
use caruspex_protocols::{
    Uds, UdsEcu, bmw_survey, find_present_ecus, scan_ecus, scan_ecus_after_survey,
};
use caruspex_vehicles::catalog::{
    self, VehicleGeneration, code_brand, match_vin, vin_never_over_can,
};
use caruspex_vehicles::vin::decode_vin;
use serde_json::json;

use super::{Worker, silence};
use crate::rows::*;
use crate::texts::{args, w};
use caruspex_analysis::used_car::UnitFault;

/// The engine unit on 11 bit CAN.
const ENGINE: u32 = 0x7E0;

/// What a control unit is told apart by.
fn unit_ids(def: &EcuDefinition) -> (u32, u32, bool) {
    (def.request, def.response, def.extended29)
}

/// The VIN a unit tells and its name. Only one of a known maker: an unwritten
/// unit fills the field with zeros or other characters a VIN may have.
fn unit_vin(ecu: &UdsEcu) -> Option<(String, String)> {
    let info = decode_vin(&ecu.info.vin, 0);
    let wrong_digit = info.check_digit_applies && !info.check_digit_ok;
    (info.valid && !info.frame && !info.manufacturer.is_empty() && !wrong_digit)
        .then(|| (info.vin, ecu.definition.name.clone()))
}

fn uds_row(ecu: &UdsEcu, bus: StnBus) -> UdsEcuRow {
    UdsEcuRow {
        way: Way::Uds.key(),
        request: ecu.definition.request,
        response: ecu.definition.response,
        extended29: ecu.definition.extended29,
        kind: ecu.definition.kind as i32,
        name: ecu.definition.name.clone(),
        present: ecu.present,
        dtcs_read: ecu.dtcs_read,
        part_number: ecu.info.part_number.clone(),
        software_version: ecu.info.software_version.clone(),
        hardware_version: ecu.info.hardware_version.clone(),
        system_name: ecu.info.system_name.clone(),
        serial: ecu.info.serial.clone(),
        dtcs: ecu
            .dtcs
            .iter()
            .map(|d| UdsDtcRow {
                code: d.code.clone(),
                failure_text: d.failure_text.clone(),
                text: d.text.clone(),
                test_failed: d.test_failed,
                pending: d.pending,
                confirmed: d.confirmed,
                warning_lamp: d.warning_lamp,
            })
            .collect(),
        note: ecu.note.clone(),
        bus: bus.key().to_string(),
        baud: 0,
    }
}

/// The catalog entry of "brand|model|generation".
pub(super) fn model_of(picked: &str) -> Option<&'static VehicleGeneration> {
    catalog::all()
        .iter()
        .find(|g| picked.split('|').eq([g.brand, g.model, g.generation]))
}

impl Worker {
    /// Reads the VIN and remembers the brand family of the car, so that a
    /// scan knows which units to leave alone.
    pub(super) fn read_car_vin(&mut self) -> String {
        // A car without OBD (BMW ENET) is not asked: the VIN of the network
        // search stands in.
        let mut vin = if self.elm.without_obd() {
            String::new()
        } else {
            self.with_obd(|o| o.read_vin())
        };
        // A question the user or a lost link cut short was not answered.
        if !self.interrupted() {
            self.vin_asked = true;
        }
        if vin.trim().is_empty() {
            vin = self.network_vin.clone();
        }
        if !vin.trim().is_empty() {
            self.apply_car_vin(&vin);
        }
        vin
    }

    pub(super) fn apply_car_vin(&mut self, vin: &str) {
        if vin.trim().is_empty() {
            return;
        }
        self.vin_asked = true;
        self.take_brand(vin);
        self.car_vin = vin.to_string();
    }

    fn take_brand(&mut self, vin: &str) {
        let info = decode_vin(vin, 0);
        let brand = brand_for_codes(&info.brand, &info.brand_candidates);
        self.car_family = Some(brand_family(brand));
        self.built_by_another = match_vin(&info)
            .generation
            .is_some_and(|g| code_brand(g).is_empty());
        self.never_over_can |= vin_never_over_can(vin);
    }

    /// The car itself told no VIN: the one its control units agree on, with
    /// the unit it comes from (issue 427). It never becomes `car_vin`, for a
    /// unit can come from another car and prove nothing about this one.
    fn take_unit_vin(&mut self, told: &[(String, String)]) {
        let Some((vin, unit)) = told.first() else {
            return;
        };
        if !self.car_vin.is_empty() || self.cancelled() {
            return;
        }
        let conflict = told.iter().any(|(other, _)| other != vin);
        if !conflict && self.car_family.as_deref().unwrap_or_default().is_empty() {
            self.take_brand(vin);
        }
        let vin = if conflict { "" } else { vin };
        self.emit(
            "unit_vin",
            json!({ "vin": vin, "unit": unit, "conflict": conflict }),
        );
    }

    /// The model the owner says the connected car is. At a car that tells no
    /// VIN (the empty one) nothing else says the brand.
    pub(super) fn pick_model(&mut self, vin: String, model: String) {
        if vin.trim().is_empty() && self.car_vin.is_empty() {
            let picked = model_of(&model);
            self.car_family = picked.map(|g| brand_family(g.brand));
            self.built_by_another = picked.is_some_and(|g| code_brand(g).is_empty());
            // What an AI knows was found without that word.
            #[cfg(desktop)]
            if self.picked_for("") != model {
                self.loan = None;
            }
        }
        self.picked_model = Some((vin, model));
    }

    /// The units that took part in OBD, on a car that talks with 29 bit: they
    /// are there for certain, whatever the list of the brand says.
    fn units_heard(&mut self) -> Vec<EcuDefinition> {
        if !self.elm.can_29bit() || self.elm.without_obd() || self.elm.listen_only() {
            return Vec::new();
        }
        let ids = self.with_obd(|o| o.answering_units());
        ids.iter()
            .filter_map(|id| wide_unit(u32::from_str_radix(id, 16).ok()?))
            .collect()
    }

    /// The model the owner picked for the car with this VIN, "" without one.
    pub(super) fn picked_for(&self, vin: &str) -> &str {
        match &self.picked_model {
            Some((of, model)) if of == vin.trim() => model,
            _ => "",
        }
    }

    /// The units of a list that only the connected model is asked for. What
    /// the owner says the car is counts before what the VIN tells.
    pub(super) fn units_of_this_model(&mut self, family: &str) -> Vec<EcuDefinition> {
        if self.car_family.is_none() {
            self.read_car_vin();
        }
        let picked = model_of(self.picked_for(&self.car_vin));
        let car = picked.or_else(|| match_vin(&decode_vin(&self.car_vin, 0)).generation);
        car.map_or_else(Vec::new, |g| {
            units_of_model(family, g.brand, g.model, g.generation)
        })
    }

    /// Why there is no scan of the units on a car without CAN, what works all
    /// the same, and the cable that reaches the other units, only for the
    /// brands where one does (issue 485). `family` is the list the user picked.
    fn no_can_text(&self, family: &str) -> String {
        let mut text = w(
            "Das ist kein Fehler: Dieses Auto spricht nicht CAN, sondern die ältere Leitung. Motorfehler, Live-Werte und Prüfbereitschaft gehen. Die übrigen Steuergeräte wie Airbag und ABS kann Caruspex hier nicht lesen.",
            "This is not a fault: this car does not speak CAN but uses the older line. Engine faults, live values and readiness work. Caruspex cannot read the other control units here, such as airbag and ABS.",
        );
        if self.built_by_another {
            return text;
        }
        let own = self.car_family.as_deref().filter(|f| !f.is_empty());
        let cable = match own.unwrap_or(family) {
            "VAG" => w(
                "Bei VW, Audi, Seat und Skoda geht das mit einem KKL-Kabel.",
                "On VW, Audi, Seat and Skoda that works with a KKL cable.",
            ),
            // A Mini shares the tables of BMW, not this way in.
            "BMW" | "BMW*"
                if !decode_vin(&self.car_vin, 0)
                    .brand
                    .eq_ignore_ascii_case("mini") =>
            {
                w(
                    "Bei BMW geht das mit einem K+DCAN-Kabel.",
                    "On BMW that works with a K+DCAN cable.",
                )
            }
            _ => return text,
        };
        text.push(' ');
        text.push_str(&cable);
        text
    }

    /// The family whose code texts fit the car. Empty for a car another
    /// maker builds, while what can set off the alarm still goes by the badge.
    pub(super) fn code_family(&self) -> &str {
        match &self.car_family {
            Some(family) if !self.built_by_another => family,
            _ => "",
        }
    }

    /// Takes the units out of the list that can set off the alarm, of the
    /// family the scan was started for and of the car's own: the sweep over
    /// all addresses and the list of another brand may hold them too.
    fn leave_out(&mut self, list: &mut Vec<EcuDefinition>, family: &str) {
        if self.car_family.is_none() {
            self.read_car_vin();
        }
        self.left_out = leave_out_alarm_units(list, family);
        if let Some(own) = self.car_family.as_deref() {
            self.left_out.extend(leave_out_alarm_units(list, own));
        }
    }

    /// Whether a unit may still be silent after the last request to all units.
    fn soon_after_all(&self) -> bool {
        let since = self.elm.since_broadcast();
        since.is_some_and(|t| t < silence::WINDOW)
    }

    /// Waits until no unit is silent after a request to all units any more,
    /// or until the scan is cancelled, the user disconnects or the adapter is
    /// gone.
    fn wait_for_silent_units(&mut self) {
        // Nothing is sent here that would notice a pulled cable by itself.
        while self.soon_after_all() && !self.elm.link_lost() && !self.cancelled() {
            sleep_ms(50);
        }
    }

    /// The address list of the brand the car turns out to be, "" when it has
    /// none or tells nothing. The page asks for it while it does not know the
    /// brand itself, as in the first seconds after connecting.
    fn own_family(&mut self) -> String {
        if self.obd_ready && self.car_family.is_none() {
            self.read_car_vin();
        }
        self.car_family.clone().unwrap_or_default()
    }

    pub(super) fn scan_uds(&mut self, scan: &UdsScan) {
        let own;
        let family = if scan.family == AUTO_FAMILY {
            own = self.own_family();
            own.as_str()
        } else {
            scan.family.as_str()
        };
        // All usual addresses, chosen by hand, are a full search as well.
        let full = scan.full || scan.family.is_empty();
        let finished = |me: &Self,
                        present: usize,
                        with_faults: usize,
                        cancelled: bool,
                        note: String| {
            me.emit(
                "uds_scan_finished",
                json!({ "present": present, "withFaults": with_faults, "cancelled": cancelled, "note": note }),
            );
        };
        if !self.obd_ready {
            finished(self, 0, 0, false, w("Erst verbinden.", "Connect first."));
            return;
        }
        if self.elm.left_can_by_hand() {
            // That says something about the adapter, not about the car.
            finished(
                self,
                0,
                0,
                false,
                w(
                    "Nicht gesendet: Ein Adapterbefehl von Hand hat das Protokoll verstellt. Der Adapter bleibt nicht mehr sicher auf CAN. Bitte neu verbinden.",
                    "Not sent: an adapter command typed by hand changed the protocol. The adapter no longer stays on CAN for certain. Please reconnect.",
                ),
            );
            return;
        }
        // An older VAG car on the K-line has no CAN list, but an OBDLink
        // reaches its units all the same.
        let on_can = self.elm.is_can();
        if !on_can && !(self.elm.is_stn() && self.older_vag(family)) {
            let note = self.no_can_text(family);
            // Not a failure: there is nothing on this car the scan could ask.
            self.emit(
                "uds_scan_finished",
                json!({ "present": 0, "withFaults": 0, "cancelled": false, "note": note, "impossible": true }),
            );
            return;
        }
        // "FORD@MS" and "GM@SW": the body units on the medium speed or the
        // single wire CAN, through an OBDLink that switches buses.
        let bus = match family {
            "FORD@MS" => StnBus::MediumSpeed,
            "GM@SW" => StnBus::SingleWire,
            _ => StnBus::HighSpeed,
        };
        self.stop_live();
        self.voltage_timer.stop();
        self.cancel.store(false, Ordering::SeqCst);
        self.busy(true);
        if bus != StnBus::HighSpeed
            && let Err(error) = self.elm.switch_stn_bus(bus)
        {
            finished(self, 0, 0, false, error);
            self.busy(false);
            return;
        }
        self.uds_bus = bus;
        self.found_units.clear();
        // The other bus of an OBDLink adds to what the first one gave.
        if bus == StnBus::HighSpeed {
            self.unit_faults = None;
        }

        // "BMW*" is the full sweep of the BMW diagnostic addresses.
        let mut list: Vec<EcuDefinition> = if family.is_empty() {
            generic_ecu_sweep()
        } else if family == "BMW*" {
            bmw_address_sweep()
        } else if bus == StnBus::MediumSpeed {
            ford_ms_can_ecus()
        } else if bus == StnBus::SingleWire {
            gm_single_wire_ecus()
        } else {
            ecu_scan_list(family)
        };
        let generic = family.is_empty() || list.is_empty() || is_partial_list(family);
        if list.is_empty() {
            list = generic_ecu_sweep();
        }
        let mut heard = Vec::new();
        if bus == StnBus::HighSpeed {
            heard = self.units_heard();
            let mut wide = heard.clone();
            if generic && self.elm.can_29bit() {
                wide.append(&mut wide_ecu_sweep());
            }
            let mut first: Vec<EcuDefinition> = Vec::new();
            for unit in wide {
                let there = |d: &EcuDefinition| d.request == unit.request;
                if !first.iter().any(there) && !list.iter().any(there) {
                    first.push(unit);
                }
            }
            // A list of the brand begins with its own units.
            let at = if family.is_empty() { 0 } else { list.len() };
            list.splice(at..at, first);
            for unit in self.units_of_this_model(family) {
                // Known by name and answer now: the sweep leaves both alone.
                let swept = |d: &EcuDefinition| {
                    d.any_answer && (d.request == unit.request || d.request == unit.response)
                };
                list.retain(|d| !swept(d));
                if !list.iter().any(|d| d.request == unit.request) {
                    let at = list.iter().position(|d| d.any_answer);
                    list.insert(at.unwrap_or(list.len()), unit);
                }
            }
            self.leave_out(&mut list, family);
            if let Some(own) = self.car_family.as_deref() {
                name_swept_units(&mut list, own);
            }
        }
        // Units that are silent after a request to all units were only measured
        // on 29 bit CAN (issue 427); other cars are scanned in one round.
        let two_rounds =
            bus == StnBus::HighSpeed && self.elm.can_29bit() && !self.elm.without_obd();
        // Over ENET the units that are there answer one functional request:
        // the ones the BMW list does not know are asked as well.
        let mut surveyed = Vec::new();
        if family == "BMW" && self.elm.network_car() {
            surveyed = bmw_survey(&mut self.elm);
            let named = ecu_names("BMW");
            for &address in &surveyed {
                let known = |d: &EcuDefinition| d.extended_address == i32::from(address);
                if list.iter().any(known) || self.left_out.iter().any(known) {
                    continue;
                }
                // A unit the list only names comes with its name.
                if let Some(unit) = named.iter().find(|d| known(d)) {
                    list.push(unit.clone());
                    continue;
                }
                let mut unit = ecu_from_ids(0x6F1, 0x600 + u32::from(address), false, "");
                unit.name = args(
                    &w(
                        "BMW-Steuergerät %1 (antwortet, Name unbekannt)",
                        "BMW unit %1 (answers, name unknown)",
                    ),
                    &[&format!("{address:02X}")],
                );
                list.push(unit);
            }
        }
        ecu_addresses::mark_saab_fault_lists(&mut list, &self.car_vin);
        let older = bus == StnBus::HighSpeed && self.older_vag(family);
        if !on_can {
            list.clear();
        } else if older {
            // The engine tells whether this car speaks UDS at all.
            list.sort_by_key(|d| d.request != ENGINE);
        }
        let mut total = list.len();
        let left_out: Vec<LeftOutRow> = self
            .left_out
            .iter()
            .map(|d| LeftOutRow {
                request: d.request,
                response: d.response,
                kind: d.kind as i32,
                name: d.name.clone(),
            })
            .collect();
        self.emit(
            "uds_scan_started",
            json!({ "total": total, "generic": generic, "bus": bus.key(), "leftOut": left_out }),
        );

        // Over a raw CAN interface the missing units are found first, many
        // at once; the scan below then only reads the ones that answered.
        let cancel = self.cancel.clone();
        let is_cancelled = move || cancel.load(Ordering::SeqCst);
        let mut soon = self.soon_after_all();
        let mut presence = find_present_ecus(&mut self.elm, &mut list, Some(&is_cancelled));

        // One unit at a time, so every answer reaches the page right away.
        let mut present = 0;
        let mut with_faults = 0;
        // Units the adapter could not ask, and why.
        let mut not_asked = 0;
        let mut refusal = String::new();
        // The VINs the units tell, each with the name of its unit.
        let mut told = Vec::new();
        // The units that said nothing while they may have been silent after a
        // request to all, as places in the list. They are asked once more
        // behind its end, after one wait for all of them. Nothing goes to all
        // units in between, that would start the silence again.
        let mut silent: Vec<usize> = Vec::new();
        let mut turn = 0;
        // The units before UDS: how many of them were asked so far, and what
        // the search left out on their account.
        let mut older_asked = None;
        let mut left = "";
        loop {
            if self.cancelled() {
                break;
            }
            // The engine of an older VAG car said nothing: the older units
            // come first, and when it answers there, the UDS addresses would
            // only cost time. Those an earlier search found are asked.
            // Through a raw CAN interface all are asked at once anyway.
            if turn == 1
                && older
                && !full
                && older_asked.is_none()
                && present + not_asked == 0
                && presence.is_none()
                && list[0].request == ENGINE
            {
                let found = self.scan_older_vag(turn, &scan.known);
                present += found.present;
                with_faults += found.with_faults;
                older_asked = Some(found.asked);
                if self.link_over() || self.cancelled() {
                    break;
                }
                if found.engine {
                    list.retain(|d| {
                        let same = |k: &KnownUnit| {
                            k.request == d.request
                                && k.response == d.response
                                && matches!(k.bus.as_str(), "" | "hs")
                        };
                        d.request == ENGINE || scan.known.iter().any(same)
                    });
                    total = list.len();
                    left = "uds";
                }
                if found.known_only {
                    left = "known";
                }
            }
            if turn == total && !silent.is_empty() {
                self.wait_for_silent_units();
                if self.cancelled() {
                    break;
                }
                if presence.is_some() {
                    let mut again: Vec<EcuDefinition> =
                        silent.iter().map(|&i| list[i].clone()).collect();
                    let found = find_present_ecus(&mut self.elm, &mut again, Some(&is_cancelled));
                    presence = found.map(|found| {
                        let mut all = vec![false; total];
                        for (&i, there) in silent.iter().zip(found) {
                            all[i] = there;
                        }
                        all
                    });
                }
            }
            let again = turn >= total;
            let index = if again {
                match silent.get(turn - total) {
                    Some(&index) => index,
                    None => break,
                }
            } else {
                turn
            };
            let def = &list[index];
            self.emit(
                "uds_scan_progress",
                json!({
                    "name": def.name,
                    "index": turn + older_asked.unwrap_or(0),
                    "total": older_asked.unwrap_or(0) + if again { total + silent.len() } else { total },
                    "request": def.request,
                    "kind": def.kind as i32,
                }),
            );
            turn += 1;
            // Where a unit has answered, nobody listens.
            let answered = |&(_, id, wide): &(u32, u32, bool)| id == def.request && !wide;
            if def.any_answer && self.found_units.iter().any(answered) {
                continue;
            }
            // This one has answered OBD, so it is there. Some let the first
            // question of a diagnostic session pass: they get the second round
            // as well.
            let certain = heard.iter().any(|d| d.request == def.request);
            let once_more = two_rounds && def.extended29 && !again;
            if !certain && presence.as_ref().is_some_and(|found| !found[index]) {
                if once_more && soon {
                    silent.push(index);
                }
                continue;
            }
            if presence.is_none() {
                soon = self.soon_after_all();
            }
            // The units the survey heard are read straight away, the
            // others get one short question.
            let result = scan_ecus_after_survey(
                &mut self.elm,
                std::slice::from_ref(def),
                &surveyed,
                None,
                Some(&is_cancelled),
            );
            let Some(ecu) = result.first().filter(|e| e.present) else {
                // Not even a prompt: the adapter is gone, not the unit. First of
                // all, a silent adapter also counts as one that refuses the
                // address.
                if self.elm.silent() && self.link_over() {
                    break;
                }
                if let Some(ecu) = result.first().filter(|e| e.refused_by_adapter) {
                    not_asked += 1;
                    refusal.clone_from(&ecu.note);
                } else if once_more && (certain || soon) {
                    silent.push(index);
                }
                continue;
            };
            present += 1;
            self.found_units.push(unit_ids(&ecu.definition));
            told.extend(unit_vin(ecu));
            // Old entries alone (a BMW keeps hundreds) are no fault.
            if ecu
                .dtcs
                .iter()
                .any(|d| d.test_failed || d.confirmed || d.pending)
            {
                with_faults += 1;
            }
            self.unit_found(&uds_row(ecu, bus));
        }
        if older && older_asked.is_none() && !self.cancelled() && self.elm.connected() {
            let known: &[KnownUnit] = if full { &[] } else { &scan.known };
            let found = self.scan_older_vag(turn, known);
            present += found.present;
            with_faults += found.with_faults;
            if found.known_only {
                left = "known";
            }
        }
        // A scan that lost its adapter on the way is no whole one: the garage
        // would keep it, and the next comparison miss the other units.
        let over = self.link_over();
        let cancelled = over || self.cancelled();
        if !over {
            self.back_to_high_speed();
            self.take_unit_vin(&told);
        }
        // Nothing found and the adapter to blame: "no unit answered" would
        // put it on the car (issue 137).
        if present == 0 {
            finished(self, 0, 0, cancelled, refusal);
        } else {
            // The count alone would read as if every unit had been asked.
            self.emit(
                "uds_scan_finished",
                json!({
                    "present": present,
                    "withFaults": with_faults,
                    "cancelled": cancelled,
                    "note": "",
                    "notAsked": not_asked,
                    "reason": refusal,
                    "left": left,
                }),
            );
        }
        self.busy(false);
    }

    /// Shows a unit and keeps its faults for the used car check.
    pub(super) fn unit_found(&mut self, row: &UdsEcuRow) {
        let faults = row
            .dtcs
            .iter()
            .filter(|d| d.test_failed || d.confirmed || d.pending)
            .map(|d| UnitFault {
                unit: row.name.clone(),
                code: d.code.clone(),
                text: d.text.clone(),
            })
            .collect();
        self.unit_faults
            .get_or_insert_default()
            .insert((row.request, row.response), faults);
        self.emit("uds_ecu_result", json!({ "row": row }));
    }

    /// The user picked a unit the last scan left out: asks this one alone and
    /// adds it to what the scan found. Only units of that list are asked.
    pub(super) fn ask_left_out_unit(&mut self, request: u32) {
        let Some(at) = self.left_out.iter().position(|d| d.request == request) else {
            return;
        };
        if !self.obd_ready {
            return;
        }
        self.stop_live();
        self.voltage_timer.stop();
        self.busy(true);
        let def = self.left_out.remove(at);
        let never = || false;
        let result = scan_ecus(
            &mut self.elm,
            std::slice::from_ref(&def),
            None,
            Some(&never),
        );
        let found = result.first().filter(|e| e.present);
        if let Some(ecu) = found {
            self.found_units.push(unit_ids(&ecu.definition));
            self.unit_found(&uds_row(ecu, StnBus::HighSpeed));
        }
        self.emit(
            "uds_left_out_result",
            json!({ "request": request, "name": def.name, "present": found.is_some() }),
        );
        self.busy(false);
    }

    /// After work on the MS-CAN or SW-CAN of an OBDLink: back to the bus of
    /// the OBD services, so live values and fault codes work again.
    fn back_to_high_speed(&mut self) {
        if self.elm.stn_bus() == StnBus::HighSpeed {
            return;
        }
        if let Err(error) = self.elm.switch_stn_bus(StnBus::HighSpeed) {
            self.log(error);
        }
    }

    pub(super) fn clear_uds_ecu(
        &mut self,
        request: u32,
        response: u32,
        extended29: bool,
        name: &str,
    ) {
        if !self.obd_ready {
            return;
        }
        if !self.found_units.contains(&(request, response, extended29)) {
            self.emit(
                "uds_clear_result",
                json!({
                    "name": name,
                    "ok": false,
                    "message": w(
                        "Nicht gesendet: Die letzte Suche hat dieses Steuergerät nicht gefunden. Bitte erst neu suchen.",
                        "Not sent: the last scan did not find this control unit. Please scan again first.",
                    ),
                }),
            );
            return;
        }
        self.stop_live();
        self.busy(true);
        let mut def = ecu_from_ids(request, response, extended29, name);
        ecu_addresses::mark_saab_fault_lists(std::slice::from_mut(&mut def), &self.car_vin);
        // A unit found on the MS-CAN or SW-CAN is cleared there.
        if self.uds_bus != StnBus::HighSpeed
            && let Err(error) = self.elm.switch_stn_bus(self.uds_bus)
        {
            self.emit(
                "uds_clear_result",
                json!({ "name": name, "ok": false, "message": error }),
            );
            self.busy(false);
            return;
        }
        let result = {
            let mut uds = Uds::with_both_widths(&mut self.elm);
            uds.select(&def).and_then(|_| uds.clear_dtcs())
        };
        if result.is_ok() {
            self.watch.unit_cleared();
        }
        let message = match &result {
            Ok(()) => args(
                &w(
                    "Fehlerspeicher von %1 gelöscht.",
                    "Fault memory of %1 cleared.",
                ),
                &[&name],
            ),
            Err(error) => args(
                &w(
                    "Löschen bei %1 hat nicht geklappt: %2",
                    "Clearing %1 did not work: %2",
                ),
                &[&name, error],
            ),
        };
        self.emit(
            "uds_clear_result",
            json!({ "name": name, "ok": result.is_ok(), "message": message }),
        );
        // Read that unit again so the page shows what is left.
        let never = || false;
        let again = scan_ecus(
            &mut self.elm,
            std::slice::from_ref(&def),
            None,
            Some(&never),
        );
        if let Some(ecu) = again.first().filter(|e| e.present) {
            let mut row = uds_row(ecu, self.uds_bus);
            row.name = name.to_string();
            self.unit_found(&row);
        }
        self.back_to_high_speed();
        self.busy(false);
    }
}
