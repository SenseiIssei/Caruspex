//! Every control unit of the car over UDS, and the last scan kept for the
//! questions after it.

use std::time::Instant;

use caruspex_data::dtc::lookup_dtc;
use caruspex_data::ecu_addresses::{
    EcuDefinition, ecu_definitions, ecu_from_ids, ecu_names, is_partial_list,
    leave_out_alarm_units, mark_saab_fault_lists, name_swept_units, units_of_model, wide_ecu_sweep,
    wide_unit,
};
use caruspex_protocols::{Obd2, UdsDtc, UdsEcu, bmw_survey, scan_ecus_after_survey};
use serde_json::{Value, json};

use crate::clean::from_car;
use crate::read::{CODES, Car, Reading, alarm_question};
use crate::session::{AlarmQuestion, Call, Outcome, Session, random_id};

/// Units per answer, and the codes shown with each; the rest of the codes
/// comes with `get_control_unit`.
const UNITS: usize = 20;
const CODES_PER_UNIT: usize = 5;

/// What one scan found.
pub(crate) struct Scan {
    units: Vec<UdsEcu>,
    asked: usize,
    not_asked: Vec<String>,
    /// The units the question did not get to, and why.
    refused: Vec<String>,
    refusal: String,
    vin: String,
    full_ids: bool,
}

/// The unit's name for `get_control_unit`: its request id, or the address
/// behind a "b" at BMW, where every request goes to the same id.
fn unit_id(d: &EcuDefinition) -> String {
    if d.extended_address >= 0 {
        format!("b{:02X}", d.extended_address)
    } else if d.extended29 {
        format!("{:08X}", d.request)
    } else {
        format!("{:03X}", d.request)
    }
}

/// Failing now or stored, as opposed to a code that is only remembered.
fn active(d: &UdsDtc) -> bool {
    d.test_failed || d.confirmed || d.pending
}

fn dtc_row(d: &UdsDtc) -> Value {
    let mut states = Vec::new();
    for (on, name) in [
        (d.test_failed, "failing now"),
        (d.confirmed, "stored"),
        (d.pending, "pending"),
        (d.warning_lamp, "warning lamp"),
    ] {
        if on {
            states.push(name);
        }
    }
    if states.is_empty() {
        states.push("history");
    }
    json!({"code": d.code, "meaning": d.text, "failure": d.failure_text, "state": states.join(", ")})
}

impl Scan {
    /// One page of the units that answered.
    pub(crate) fn page(&self, offset: usize) -> Value {
        let rows: Vec<Value> = self
            .units
            .iter()
            .skip(offset)
            .take(UNITS)
            .map(|e| {
                let now = e.dtcs.iter().filter(|d| active(d));
                json!({
                    "unit": unit_id(&e.definition),
                    "name": e.definition.name,
                    "says_its_name": from_car(&e.info.system_name),
                    "faults_read": e.dtcs_read,
                    "active_count": now.clone().count(),
                    "history_count": e.dtcs.iter().filter(|d| !active(d)).count(),
                    "active_codes": now.take(CODES_PER_UNIT).map(dtc_row).collect::<Vec<_>>(),
                    "note": e.note,
                })
            })
            .collect();
        json!({
            "asked": self.asked,
            "answered": self.units.len(),
            "units": rows,
            "next_offset": (offset + UNITS < self.units.len()).then_some(offset + UNITS),
            "not_asked_because_of_the_alarm": (!self.not_asked.is_empty()).then_some(&self.not_asked),
            "could_not_be_asked": (!self.refused.is_empty())
                .then(|| json!({"units": self.refused, "why": self.refusal})),
        })
    }

    /// Everything about one unit.
    pub(crate) fn unit(&self, id: &str, offset: usize) -> Result<Value, String> {
        let e = self
            .units
            .iter()
            .find(|e| unit_id(&e.definition).eq_ignore_ascii_case(id.trim()))
            .ok_or("No unit with this id answered in the last scan.")?;
        let i = &e.info;
        // A unit out of another car is worth knowing, its whole VIN is not
        // needed for that.
        let vin_matches =
            (!i.vin.is_empty() && !self.vin.is_empty()).then(|| i.vin.trim() == self.vin);
        // The active codes first.
        let mut codes: Vec<&UdsDtc> = e.dtcs.iter().collect();
        codes.sort_by_key(|d| !active(d));
        Ok(json!({
            "unit": unit_id(&e.definition),
            "name": e.definition.name,
            "says_its_name": from_car(&i.system_name),
            "part_number": from_car(&i.part_number),
            "software": from_car(&i.software_version),
            "hardware": from_car(&i.hardware_version),
            "serial": if self.full_ids { from_car(&i.serial) } else { String::new() },
            "vin_matches_the_car": vin_matches,
            "faults_read": e.dtcs_read,
            "count": codes.len(),
            "codes": codes.iter().skip(offset).take(CODES).map(|d| dtc_row(d)).collect::<Vec<_>>(),
            "next_offset": (offset + CODES < codes.len()).then_some(offset + CODES),
            "note": e.note,
        }))
    }
}

/// What to ask a car: the list of its brand, the usual units where that is
/// unknown or short, never the units that can set off the alarm.
struct Plan {
    family: String,
    list: Vec<EcuDefinition>,
    left_out: Vec<EcuDefinition>,
}

/// The units most cars with the "+8" convention have, for a car whose brand
/// has no list.
const USUAL: [(u32, &str); 6] = [
    (0x7E0, "Engine"),
    (0x7E1, "Gearbox"),
    (0x760, "ABS"),
    (0x737, "Airbag"),
    (0x720, "Instruments"),
    (0x744, "Climate"),
];

fn plan(car: &Car) -> Plan {
    let badge = car.badge();
    let model = car.matched.generation;
    let built_by_another =
        model.is_some_and(|g| caruspex_vehicles::catalog::code_brand(g).is_empty());
    let family = if built_by_another {
        String::new()
    } else {
        badge.clone()
    };
    let mut list = ecu_definitions(&family);
    if let Some(g) = model {
        list.append(&mut units_of_model(&family, g.brand, g.model, g.generation));
    }
    if list.is_empty() || is_partial_list(&family) {
        for (request, name) in USUAL {
            if !list.iter().any(|d| d.request == request) {
                list.push(ecu_from_ids(request, request + 8, false, name));
            }
        }
    }
    let left_out = leave_out_alarm_units(&mut list, &badge);
    mark_saab_fault_lists(&mut list, &car.vin);
    Plan {
        family,
        list,
        left_out,
    }
}

impl Session {
    pub(crate) fn scan(&mut self, call: &mut Call) -> Outcome {
        let done = match self.alarm_question(call) {
            Ok(Some(question)) => return question,
            Ok(None) => self.read("scan_control_units", call),
            Err(why) => Err(why),
        };
        match done {
            Ok(value) => Outcome::Done(value),
            Err(text) => Outcome::Failed(self.with_loss(text)),
        }
    }

    /// Reading the units of some brands can set off the alarm. A program that
    /// can ask puts that to the person; only where it cannot, the word of the
    /// AI has to do. `None` when the scan may start.
    fn alarm_question(&mut self, call: &Call) -> Result<Option<Outcome>, String> {
        let rest = self.rest(self.refused_scan);
        let answer_limit = self.config.answer_limit;
        let (connection, notice) = match &self.app {
            Some(app) if self.over_app(call) => (app.id.clone(), app.alarm.clone()),
            _ => {
                let link = self.link(call)?;
                let notice = alarm_question(link.real, &link.elm, &link.car);
                (link.id.clone(), notice)
            }
        };
        // The rest of an old scan asks nothing of the car.
        if call.number("offset").is_some_and(|o| o > 0) {
            return Ok(None);
        }
        let Some(notice) = notice else {
            return Ok(None);
        };
        if !call.can_ask {
            return if call.yes("alarm_confirmed") {
                Ok(None)
            } else {
                Err(format!(
                    "Nothing was read yet. {notice} Ask the person, and call again with alarm_confirmed true once they say so."
                ))
            };
        }
        let Some(reply) = call.reply else {
            if let Some(why) = rest {
                return Err(why);
            }
            let state = random_id();
            self.alarm = Some(AlarmQuestion {
                state: state.clone(),
                connection,
                asked: Instant::now(),
            });
            return Ok(Some(Outcome::Ask {
                message: format!("Read all control units of the car? {notice}"),
                schema: json!({
                    "type": "object",
                    "properties": {
                        "ready": {
                            "type": "boolean",
                            "title": "Yes, the car is unlocked and the ignition is on",
                            "default": false
                        }
                    },
                    "required": ["ready"]
                }),
                state,
            }));
        };
        // Taken out first: a question counts once.
        self.alarm
            .take()
            .filter(|q| {
                q.state == reply.state
                    && q.connection == connection
                    && q.asked.elapsed() <= answer_limit
            })
            .ok_or(
                "There is no open question with this state. Nothing was read; call the tool again.",
            )?;
        if reply.action != "accept" || reply.content["ready"] != true {
            self.refused_scan = Some(Instant::now());
            return Err("The person did not confirm it. Nothing was read. Do not ask again unless the person wants it.".into());
        }
        Ok(None)
    }
}

/// A car that talks with 29 bit: the units that took part in OBD are there
/// for certain, and where the brand has no whole list, every such address
/// the lists of all brands hold is asked as well. Returns the request ids of
/// the ones that are there for certain.
fn add_wide_units(on: &mut Reading, plan: &mut Plan) -> Vec<u32> {
    if !on.elm.can_29bit() || on.elm.without_obd() || on.elm.listen_only() {
        return Vec::new();
    }
    let ids = Obd2::new(on.elm).answering_units();
    let mut wide: Vec<EcuDefinition> = ids
        .iter()
        .filter_map(|id| wide_unit(u32::from_str_radix(id, 16).ok()?))
        .collect();
    let heard = wide.iter().map(|d| d.request).collect();
    if ecu_definitions(&plan.family).is_empty() || is_partial_list(&plan.family) {
        wide.append(&mut wide_ecu_sweep());
    }
    name_swept_units(&mut wide, &plan.family);
    // A unit that answered OBD is in the sweep as well: it is asked once.
    let mut seen: Vec<u32> = plan.list.iter().map(|d| d.request).collect();
    seen.extend(plan.left_out.iter().map(|d| d.request));
    wide.retain(|unit| {
        let new = !seen.contains(&unit.request);
        if new {
            seen.push(unit.request);
        }
        new
    });
    // What answers OBD could be one that sets off the alarm, too.
    let left_out = leave_out_alarm_units(&mut wide, &on.car.badge());
    plan.left_out.extend(left_out);
    plan.list.append(&mut wide);
    heard
}

/// Reads every unit. Whoever calls it has asked about the alarm.
pub(crate) fn scan(on: &mut Reading, call: &mut Call) -> Result<Value, String> {
    if let Some(offset) = call.number("offset").filter(|&o| o > 0) {
        let scan = on
            .scan
            .as_ref()
            .ok_or("Nothing was scanned yet. Call it without offset.")?;
        return Ok(scan.page(offset));
    }
    if !on.elm.is_can() {
        let cable = match plan(on.car).family.as_str() {
            "VAG" => " On VW, Audi, Seat and Skoda the Caruspex app reads them over a KKL cable.",
            "BMW" => " On BMW the Caruspex app reads them over a K+DCAN cable.",
            _ => "",
        };
        return Err(format!(
            "This is not a fault: the scan needs CAN, and this car uses an older line ({}). Engine fault codes, live values and readiness work, the other control units such as airbag and ABS cannot be read here.{cable}",
            on.elm.protocol_text()
        ));
    }
    let mut plan = plan(on.car);
    // Over the network cable of a BMW all units that are there answer
    // one question; those the list does not have are asked too.
    let mut surveyed = Vec::new();
    if plan.family == "BMW" && on.elm.network_car() {
        surveyed = bmw_survey(on.elm);
        let names = ecu_names("BMW");
        for &address in &surveyed {
            let here = |d: &EcuDefinition| d.extended_address == i32::from(address);
            if plan.list.iter().any(here) || plan.left_out.iter().any(here) {
                continue;
            }
            plan.list
                .push(names.iter().find(|d| here(d)).cloned().unwrap_or_else(|| {
                    let name = format!("BMW unit {address:02X}, name unknown");
                    ecu_from_ids(0x6F1, 0x600 + u32::from(address), false, &name)
                }));
        }
    }
    let heard = add_wide_units(on, &mut plan);
    let progress = &mut call.progress;
    let mut step = |index: usize, total: usize, name: &str| progress(index, total, name);
    let mut units = scan_ecus_after_survey(
        on.elm,
        &plan.list,
        &surveyed,
        Some(&mut step),
        Some(on.stopped),
    );
    // Some units let the first questions of a session pass and answer the
    // next one (issue 427). One that answered OBD is there, so it is asked
    // again.
    for unit in &mut units {
        let there = heard.contains(&unit.definition.request);
        if !there || unit.present || unit.refused_by_adapter || (on.stopped)() {
            continue;
        }
        let one = std::slice::from_ref(&unit.definition);
        let again = scan_ecus_after_survey(on.elm, one, &surveyed, None, Some(on.stopped)).pop();
        if let Some(again) = again {
            *unit = again;
        }
    }
    if (on.stopped)() {
        // The scan before is still a whole one.
        return Err("Stopped.".into());
    }
    if on.elm.link_lost() {
        return Err("The scan broke off in the middle, so its result is not used.".into());
    }
    let refused: Vec<&UdsEcu> = units.iter().filter(|e| e.refused_by_adapter).collect();
    let refusal = refused.last().map_or(String::new(), |e| e.note.clone());
    let refused: Vec<String> = refused.iter().map(|e| e.definition.name.clone()).collect();
    units.retain(|e| e.present);
    // The scan names codes by their general meaning; the maker's own
    // codes get the one of the brand. The six digit numbers of BMW
    // already have theirs.
    if !plan.family.is_empty() {
        for d in units.iter_mut().flat_map(|e| e.dtcs.iter_mut()) {
            if d.code.len() == 5 {
                d.text = lookup_dtc(&d.code, &plan.family).text;
            }
        }
    }
    let scan = Scan {
        units,
        asked: plan.list.len() - refused.len(),
        refused,
        refusal,
        not_asked: plan.left_out.iter().map(|d| d.name.clone()).collect(),
        vin: on.car.vin.clone(),
        full_ids: on.full_ids,
    };
    let page = scan.page(0);
    *on.scan = Some(scan);
    Ok(page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_data::dtc::brand_family;

    fn addresses(list: &[EcuDefinition]) -> Vec<u32> {
        list.iter().map(|d| d.request).collect()
    }

    /// The body unit of an MG can set off the alarm: it is named, not asked.
    #[test]
    fn the_alarm_unit_is_left_out() {
        let car = Car::from_vin("LSJW74U95MZ123456".into());
        let plan = plan(&car);
        assert_eq!(plan.family, "MG");
        assert!(!addresses(&plan.list).contains(&0x740));
        assert_eq!(addresses(&plan.left_out), [0x740]);
    }

    #[test]
    fn the_list_follows_the_brand() {
        // Read on this Rogue only: asked there, not at another Nissan.
        let aptiv = |vin: &str| {
            let plan = plan(&Car::from_vin(vin.into()));
            addresses(&plan.list).contains(&0x73D)
        };
        assert!(aptiv("5N1AT3AB0NC000001"));
        assert!(!aptiv("5N1AT2MT0GC000001"));

        let golf = plan(&Car::from_vin("WVWZZZ1KZ6W000001".into()));
        assert_eq!(addresses(&golf.list), addresses(&ecu_definitions("VAG")));
        let unknown = plan(&Car::default());
        assert_eq!(addresses(&unknown.list), USUAL.map(|(request, _)| request));
        assert_eq!(brand_family("Volkswagen"), "VAG");
    }
}
