//! Every control unit of the car over UDS, and the last scan kept for the
//! questions after it.

use std::sync::atomic::Ordering;
use std::time::Instant;

use caruspex_data::dtc::lookup_dtc;
use caruspex_data::ecu_addresses::{
    EcuDefinition, alarm_notice, ecu_definitions, ecu_from_ids, ecu_names, is_partial_list,
    leave_out_alarm_units, mark_saab_fault_lists,
};
use caruspex_protocols::{UdsDtc, UdsEcu, bmw_survey, scan_ecus_after_survey};
use serde_json::{Value, json};

use crate::clean::from_car;
use crate::session::{AlarmQuestion, CODES, Call, Car, Outcome, Session, random_id};

/// Units per answer, and the codes shown with each; the rest of the codes
/// comes with `get_control_unit`.
const UNITS: usize = 20;
const CODES_PER_UNIT: usize = 5;

/// What one scan found.
pub struct Scan {
    units: Vec<UdsEcu>,
    asked: usize,
    not_asked: Vec<String>,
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
    pub fn page(&self, offset: usize) -> Value {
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
        })
    }

    /// Everything about one unit.
    pub fn unit(&self, id: &str, offset: usize) -> Result<Value, String> {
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
    let built_by_another = car
        .matched
        .generation
        .is_some_and(|g| caruspex_vehicles::catalog::code_brand(g).is_empty());
    let family = if built_by_another {
        String::new()
    } else {
        badge.clone()
    };
    let mut list = ecu_definitions(&family);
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
    pub fn scan(&mut self, call: &mut Call) -> Outcome {
        let done = match self.alarm_question(call) {
            Ok(Some(question)) => return question,
            Ok(None) => self.scan_now(call),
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
        let link = self.link(call)?;
        // The rest of an old scan asks nothing of the car.
        if !link.real || !link.elm.is_can() || call.number("offset").is_some_and(|o| o > 0) {
            return Ok(None);
        }
        let Some(notice) = alarm_notice(&link.car.badge()) else {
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
        let connection = link.id.clone();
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

    fn scan_now(&mut self, call: &mut Call) -> Result<Value, String> {
        let full_ids = self.config.full_ids;
        let interrupt = self.interrupt();
        let link = self.link(call)?;
        if let Some(offset) = call.number("offset").filter(|&o| o > 0) {
            let scan = link
                .scan
                .as_ref()
                .ok_or("Nothing was scanned yet. Call it without offset.")?;
            return Ok(scan.page(offset));
        }
        if !link.elm.is_can() {
            return Err(format!(
                "This scan needs CAN, and this car speaks {}. read_fault_codes works.",
                link.elm.protocol_text()
            ));
        }
        let mut plan = plan(&link.car);
        // Over the network cable of a BMW all units that are there answer
        // one question; those the list does not have are asked too.
        let mut surveyed = Vec::new();
        if plan.family == "BMW" && link.elm.network_car() {
            surveyed = bmw_survey(&mut link.elm);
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
        let progress = &mut call.progress;
        let mut step = |index: usize, total: usize, name: &str| progress(index, total, name);
        let cancelled = || interrupt.load(Ordering::Relaxed);
        let mut units = scan_ecus_after_survey(
            &mut link.elm,
            &plan.list,
            &surveyed,
            Some(&mut step),
            Some(&cancelled),
        );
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
            asked: plan.list.len(),
            not_asked: plan.left_out.iter().map(|d| d.name.clone()).collect(),
            vin: link.car.vin.clone(),
            full_ids,
        };
        let page = scan.page(0);
        link.scan = Some(scan);
        Ok(page)
    }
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
        let golf = plan(&Car::from_vin("WVWZZZ1KZ6W000001".into()));
        assert_eq!(addresses(&golf.list), addresses(&ecu_definitions("VAG")));
        let unknown = plan(&Car::default());
        assert_eq!(addresses(&unknown.list), USUAL.map(|(request, _)| request));
        assert_eq!(brand_family("Volkswagen"), "VAG");
    }
}
