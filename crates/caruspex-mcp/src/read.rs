//! The tools that only read. They work on any connection, their own or the
//! one the running app lends them, so both give the same answers.

use caruspex_data::dtc::{brand_family, brand_for_codes};
use caruspex_data::ecu_addresses::alarm_notice;
use caruspex_data::pids::{default_live_pids, find_pid};
use caruspex_link::Elm327;
use caruspex_protocols::obd2::DEFAULT_FREEZE_FRAMES;
use caruspex_protocols::{Fault, LiveValue, Obd2};
use caruspex_vehicles::catalog::{self, CatalogMatch, VehicleGeneration};
use caruspex_vehicles::vin::{VinInfo, decode_vin};
use serde_json::{Value, json};

use crate::clean::from_car;
use crate::health::health;
use crate::lookup::{self, code_row};
use crate::session::Call;
use crate::units::{Scan, scan};

/// Fault codes per answer.
pub(crate) const CODES: usize = 25;

/// What `connect` says about the demo car.
pub(crate) const DEMO_SOURCE: &str = "demo car, not a real one";

/// The car at the other end, as far as its VIN tells.
#[derive(Default)]
pub(crate) struct Car {
    pub vin: String,
    pub info: VinInfo,
    pub matched: CatalogMatch,
    pub brand: String,
    /// The brand to look codes up with: another one, or none, for a car that
    /// another maker builds.
    pub code_brand: String,
}

impl Car {
    pub(crate) fn from_vin(vin: String) -> Self {
        if vin.is_empty() {
            return Self::default();
        }
        let info = decode_vin(&vin, 0);
        let matched = catalog::match_vin(&info);
        let brand = if matched.brand.is_empty() {
            info.brand.clone()
        } else {
            matched.brand.clone()
        };
        let code_brand = match matched.generation {
            Some(g) => catalog::code_brand(g),
            None => brand_for_codes(&brand, &info.brand_candidates),
        }
        .to_string();
        Self {
            vin,
            info,
            matched,
            brand,
            code_brand,
        }
    }

    /// A car that tells no VIN, as the model the person chose in the app.
    pub(crate) fn picked(model: &'static VehicleGeneration) -> Self {
        Self {
            info: VinInfo {
                brand: model.brand.to_string(),
                ..VinInfo::default()
            },
            matched: CatalogMatch {
                generation: Some(model),
                brand: model.brand.to_string(),
                ..CatalogMatch::default()
            },
            brand: model.brand.to_string(),
            code_brand: catalog::code_brand(model).to_string(),
            ..Self::default()
        }
    }

    /// "Audi A2 (1999 to 2005)", the brand alone, or nothing.
    pub(crate) fn name(&self) -> String {
        self.matched
            .generation
            .map_or_else(|| self.brand.clone(), catalog::display_name)
    }

    /// The family of the badge, which decides what can set off the alarm.
    pub(crate) fn badge(&self) -> String {
        brand_family(brand_for_codes(
            &self.info.brand,
            &self.info.brand_candidates,
        ))
    }
}

/// A connection that is lent to a tool.
pub(crate) struct Reading<'a> {
    pub elm: &'a mut Elm327,
    pub car: &'a Car,
    /// The last scan over this connection.
    pub scan: &'a mut Option<Scan>,
    /// The person allowed serial numbers.
    pub full_ids: bool,
    /// The call was cancelled or somebody else needs the adapter.
    pub stopped: &'a dyn Fn() -> bool,
}

/// Runs a tool that reads, with arguments that were checked before
/// ([`crate::check_reading`]).
pub(crate) fn read(tool: &str, on: &mut Reading, call: &mut Call) -> Result<Value, String> {
    let answer = match tool {
        "identify_car" => Ok(identify(on.car)),
        "read_fault_codes" => needs_obd(on.elm).and_then(|()| read_faults(on, call)),
        "read_live_values" => needs_obd(on.elm).and_then(|()| read_live(on, call)),
        "check_readiness" => needs_obd(on.elm).and_then(|()| readiness(on)),
        "check_health" => needs_obd(on.elm).and_then(|()| health(on, call)),
        "scan_control_units" => scan(on, call),
        "get_control_unit" => on
            .scan
            .as_ref()
            .ok_or("Nothing was scanned yet. Call scan_control_units first.".to_string())
            .and_then(|scan| scan.unit(call.text("unit"), call.number("offset").unwrap_or(0))),
        _ => Err("There is no such tool.".into()),
    };
    // Cut short, half an answer would look like a car that has nothing to
    // say.
    if (on.stopped)() {
        return Err("Stopped.".into());
    }
    // The same goes for a cable that came out on the way. These two answer
    // from memory.
    let from_the_car = !matches!(tool, "identify_car" | "get_control_unit");
    if from_the_car && answer.is_ok() && on.elm.link_lost() {
        return Err("The reading broke off in the middle, so its result is not used.".into());
    }
    answer
}

pub(crate) fn needs_obd(elm: &Elm327) -> Result<(), String> {
    if elm.without_obd() {
        return Err("This car does not answer OBD over this connection. Use scan_control_units for the fault codes of every unit.".into());
    }
    Ok(())
}

/// What `connect` answers.
pub(crate) fn connected(id: &str, source: &str, elm: &Elm327, car: &Car) -> Value {
    let note = if elm.without_obd() {
        "No unit answers OBD on this connection. scan_control_units still reaches the units."
    } else if elm.listen_only() {
        "The car does not answer OBD, only its broadcasts are heard. Most tools will find nothing."
    } else {
        ""
    };
    json!({
        "connection": id,
        "source": source,
        "car": car.name(),
        "adapter": from_car(elm.version()),
        "protocol": from_car(elm.protocol_text()),
        "note": note,
    })
}

/// What to ask the person before the units of this car are read, because
/// that can set off its alarm.
pub(crate) fn alarm_question(real: bool, elm: &Elm327, car: &Car) -> Option<String> {
    if !real || !elm.is_can() {
        return None;
    }
    alarm_notice(&car.badge())
}

fn identify(car: &Car) -> Value {
    if car.vin.is_empty() {
        if let Some(g) = car.matched.generation {
            return json!({
                "known": true,
                "brand": car.brand,
                "catalog": lookup::car_row(g, 0),
                "note": "The car does not report a VIN. The person chose this model in the app; nothing the car said confirms it.",
            });
        }
        return json!({
            "known": false,
            "note": "The car does not report a VIN. Ask the person for brand, model and year, and use find_vehicle.",
        });
    }
    let (info, matched) = (&car.info, &car.matched);
    let year = if matched.year > 0 {
        matched.year
    } else {
        info.model_year
    };
    let mut answer = json!({
        "known": true,
        // Shortened with every other text on the way out (`clean`).
        "vin": car.vin,
        "vin_valid": info.valid,
        "brand": car.brand,
        "maker": info.manufacturer,
        "built_in": info.country,
        "year": (year > 0).then_some(year),
        "year_certain": info.model_year_certain,
        "confidence_percent": matched.confidence,
        "reason": matched.reason,
        "also_possible": matched.alternatives.iter().take(5).map(|g| catalog::display_name(g)).collect::<Vec<_>>(),
        "problems": info.problems,
        "notes": info.notes,
    });
    if let Some(g) = matched.generation {
        answer["catalog"] = lookup::car_row(g, matched.year);
    }
    answer
}

fn fault_row(fault: &Fault, brand: &str) -> Value {
    let mut row = code_row(&fault.code, brand);
    row["state"] = fault.kind.clone().into();
    row["unit"] = fault.ecu.clone().into();
    row
}

fn read_faults(on: &mut Reading, call: &mut Call) -> Result<Value, String> {
    let brand = on.car.code_brand.clone();
    let mut obd = Obd2::new(on.elm);
    let status = obd.read_status();
    let faults = obd.read_faults().map_err(|error| {
        format!(
            "The fault memory could not be read, which does not mean there are no faults. {error}"
        )
    })?;
    let offset = call.number("offset").unwrap_or(0);
    let mut frames = Vec::new();
    let mut frames_note = String::new();
    if call.yes("freeze_frames") {
        match obd.read_freeze_frames(DEFAULT_FREEZE_FRAMES) {
            Ok(list) => {
                frames = list
                    .iter()
                    .map(|f| json!({"code": f.dtc, "unit": f.ecu, "values": f.values.iter().map(value_row).collect::<Vec<_>>()}))
                    .collect();
            }
            Err(error) => frames_note = format!("The freeze frames could not be read. {error}"),
        }
    }
    let shown: Vec<Value> = faults
        .iter()
        .skip(offset)
        .take(CODES)
        .map(|f| fault_row(f, &brand))
        .collect();
    Ok(json!({
        "warning_lamp_on": status.valid.then_some(status.mil_on),
        "count": faults.len(),
        "codes": shown,
        "next_offset": (offset + CODES < faults.len()).then_some(offset + CODES),
        "freeze_frames": call.yes("freeze_frames").then_some(frames),
        "freeze_frames_note": frames_note,
    }))
}

pub(crate) fn value_row(v: &LiveValue) -> Value {
    let mut row = json!({"name": from_car(&v.name)});
    // Values of the maker and those the person wrote have none.
    if v.pid > 0 {
        row["pid"] = format!("{:02X}", v.pid).into();
    }
    if v.text.is_empty() {
        row["value"] = json!((v.value * 100.0).round() / 100.0);
        row["unit"] = v.unit.clone().into();
    } else {
        row["value"] = from_car(&v.text).into();
    }
    if !v.ecu.is_empty() {
        row["from"] = v.ecu.clone().into();
    }
    row
}

fn read_live(on: &mut Reading, call: &mut Call) -> Result<Value, String> {
    let mut obd = Obd2::new(on.elm);
    if call.yes("list_available") {
        let list: Vec<Value> = obd
            .supported_pids()
            .iter()
            .filter_map(|&pid| find_pid(pid))
            .map(|spec| json!({"pid": format!("{:02X}", spec.pid), "name": spec.title}))
            .collect();
        return Ok(json!({"available": list}));
    }
    let mut pids = Vec::new();
    for item in call
        .arguments
        .get("pids")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let text = item.as_str().unwrap_or_default().trim();
        let pid = i32::from_str_radix(text, 16)
            .ok()
            .filter(|&pid| pid > 0 && find_pid(pid).is_some())
            .ok_or("Unknown value. pids are two hex digits of mode 01, for example 0C; list_available shows what the car offers.")?;
        pids.push(pid);
    }
    let supported = obd.supported_pids();
    let asked: Vec<i32> = if pids.is_empty() {
        default_live_pids().to_vec()
    } else {
        pids
    };
    let (offered, missing): (Vec<i32>, Vec<i32>) = asked
        .into_iter()
        .partition(|pid| supported.is_empty() || supported.contains(pid));
    let values = if offered.is_empty() {
        Vec::new()
    } else {
        obd.read_live_batch(&offered, false)
    };
    if values.is_empty() && !offered.is_empty() {
        return Err("The car sent no values. Is the ignition on?".into());
    }
    Ok(json!({
        "values": values.iter().map(value_row).collect::<Vec<_>>(),
        "not_offered_by_the_car": missing.iter().filter_map(|&pid| find_pid(pid)).map(|s| s.title).collect::<Vec<_>>(),
    }))
}

fn readiness(on: &mut Reading) -> Result<Value, String> {
    let mut obd = Obd2::new(on.elm);
    let status = obd.read_status();
    if !status.valid {
        return Err("The car did not report its readiness. Is the ignition on?".into());
    }
    // An unsupported value costs a timeout, so only when the car has it.
    let cycle = if obd.supported_pids().contains(&0x41) {
        obd.read_readiness_this_cycle(&status)
    } else {
        Vec::new()
    };
    let tests: Vec<Value> = status
        .readiness
        .iter()
        .map(|r| {
            let drive = cycle.iter().find(|m| m.name == r.name).map(|m| {
                if !m.enabled {
                    "switched off"
                } else if m.complete {
                    "complete"
                } else {
                    "running"
                }
            });
            json!({"test": r.name, "complete": r.ready, "this_drive": drive})
        })
        .collect();
    let open = status.readiness.iter().filter(|r| !r.ready).count();
    Ok(json!({
        "warning_lamp_on": status.mil_on,
        "fault_count": status.fault_count,
        "diesel": status.compression_ignition,
        "tests": tests,
        "incomplete": open,
        "note": if tests.is_empty() {
            "The control unit reports no readiness tests. That does not mean that the car is ready for an emissions test."
        } else if open == 0 { "" } else {
            "Incomplete tests are no defect. The car finishes them while driving; after clearing codes or a flat battery they start again."
        },
    }))
}
