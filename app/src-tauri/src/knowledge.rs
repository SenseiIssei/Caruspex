// Lookups into the core data, answered directly: fault codes, zones, the PID
// table, the manufacturer value packs, the vehicle catalog and the VIN.
use std::collections::HashMap;
use std::sync::OnceLock;

use caruspex_data::dtc::{
    FaultUnit, brand_families as family_keys, brand_family as family_of_brand, brand_family_label,
    cost_class_hint, cost_class_label, dtc_count, dtc_lexicon as lexicon, dtc_system_name,
    for_diesel, lookup_fault as lookup, source_note_for,
};
use caruspex_data::dtc_location::locate_fault as locate;
use caruspex_data::ecu_addresses::EcuKind;
use caruspex_data::ecu_addresses::{
    EcuDefinition, alarm_notice as notice_of_family, alarm_units, ecu_definitions,
    ecu_families as ecu_family_keys,
};
use caruspex_data::pids::{
    PidCategory, default_live_pids as default_pids, pid_category_name, pid_table as table,
};
use caruspex_data::severity::severity_label;
use caruspex_i18n::{Language, l, language, translate_core_owned, with_language};
use caruspex_protocols::kwp1281::{ecu_name, known_ecus, output_test_allowed};
use caruspex_record::{
    car_packs_for, listen_packs_for, obdb_pack_pids, obdb_packs_for, pack_category, pack_listens,
    pack_names, pack_names_cars, pack_title, pack_title_en, pack_values_en, packs_for_model,
    twin_keys,
};
use caruspex_vehicles::anatomy;
use caruspex_vehicles::catalog::{self, BodyType, VehicleGeneration};
use caruspex_vehicles::vin::VinInfo;
use caruspex_vehicles::{defects, engines, moto, recalls, shapes};
use serde::Serialize;
use serde_json::{Value, json};

use crate::rows::CustomRow;

/// English names of the PID values and English short names of the pack
/// values, by key. The core tables come in German or English only; every
/// other language looks the English text up in the core catalog. Built on the
/// first look-up in such a language; German and English never need it.
struct EnglishNames {
    pids: HashMap<i32, &'static str>,
    units: HashMap<i32, &'static str>,
    titles: HashMap<i32, &'static str>,
}

fn english() -> &'static EnglishNames {
    static ENGLISH: OnceLock<EnglishNames> = OnceLock::new();
    ENGLISH.get_or_init(|| {
        with_language(Language::English, || {
            let mut names = EnglishNames {
                pids: HashMap::new(),
                units: HashMap::new(),
                titles: HashMap::new(),
            };
            for spec in table() {
                names.titles.insert(spec.pid, spec.title);
                for v in &spec.values {
                    names.pids.insert(v.key, v.name);
                    names.units.insert(v.key, v.unit);
                }
            }
            names
        })
    })
}

fn other_language() -> Option<Language> {
    match language() {
        Language::German | Language::English => None,
        other => Some(other),
    }
}

/// The name of a live value in the active language. Those of the built-in
/// packs come in it already.
pub fn live_name(key: i32, name: &str) -> String {
    let Some(lang) = other_language() else {
        return name.to_string();
    };
    match english().pids.get(&key) {
        Some(en) => translate_core_owned(lang, en),
        None => name.to_string(),
    }
}

fn localized(
    map: impl Fn(&'static EnglishNames) -> Option<&'static &'static str>,
    fallback: &str,
) -> String {
    match other_language().and_then(|lang| Some((lang, map(english())?))) {
        Some((lang, en)) => translate_core_owned(lang, en),
        None => fallback.to_string(),
    }
}

// --- Fault codes -------------------------------------------------------------------

/// A J1939 fault ("SPN 110 FMI 0") in the shape of the OBD lookup: what
/// the SPN and the FMI say; the lamps of the unit tell how urgent it is.
pub(crate) fn j1939_dtc(code: &str) -> Option<caruspex_data::dtc::DtcInfo> {
    use caruspex_data::dtc::help::{help_for_fmi, look_up};
    use caruspex_data::severity::Severity;
    use caruspex_protocols::j1939::{describe, find_param, fmi_weight, parse_code};
    let (spn, fmi) = parse_code(code)?;
    let (causes, mut checks) = help_for_fmi(fmi);
    let known = find_param(spn).is_some();
    if !known {
        checks.push(look_up());
    }
    Some(caruspex_data::dtc::DtcInfo {
        code: format!("SPN {spn} FMI {fmi}"),
        text: describe(spn, fmi),
        severity: match fmi_weight(fmi) {
            1 => Severity::Low,
            2 => Severity::Medium,
            _ => Severity::High,
        },
        system_name: "SAE J1939".into(),
        advice: l(
            "Fehler eines Lkw-Steuergeräts nach SAE J1939. Wie eilig er ist, zeigen die Lampen des Steuergeräts: Rote Stopplampe heißt anhalten, sobald es sicher geht, gelbe Warnlampe heißt bald in die Werkstatt.",
            "Fault of a truck control unit under SAE J1939. How urgent it is, the unit's lamps show: the red stop lamp means stop as soon as it is safe, the amber warning lamp means see a workshop soon.",
        )
        .into(),
        // SPN 520192 and up belong to the makers.
        manufacturer_specific: spn >= 520_192,
        known,
        causes,
        checks,
        from_kind: true,
        ..Default::default()
    })
}

/// The control unit that reported a fault, as the interface knows it.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnitArg {
    /// `EcuKind` as a number.
    pub kind: i32,
    /// The address of an older VW, Audi, Seat or Skoda unit.
    pub vag_address: Option<i32>,
}

pub(crate) fn fault_unit(arg: Option<UnitArg>) -> FaultUnit {
    let arg = match arg {
        Some(arg) => arg,
        None => return FaultUnit::default(),
    };
    match arg.vag_address {
        Some(address) => FaultUnit::vag(address),
        None => FaultUnit {
            kind: EcuKind::from_number(arg.kind),
            ..FaultUnit::default()
        },
    }
}

pub(crate) fn lookup_dtc(code: &str, brand: &str, unit: Option<UnitArg>, diesel: bool) -> Value {
    let d = j1939_dtc(code).unwrap_or_else(|| {
        let unit = fault_unit(unit);
        let info = lookup(code, brand, unit);
        if diesel {
            for_diesel(info, code, brand, unit)
        } else {
            info
        }
    });
    json!({
        "code": d.code,
        "text": d.text,
        "severity": d.severity as i32,
        "severityLabel": severity_label(d.severity),
        "system": d.system as i32,
        "systemName": d.system_name,
        "advice": d.advice,
        "causes": d.causes,
        "checks": d.checks,
        "costClass": d.cost_class as i32,
        "costLabel": cost_class_label(d.cost_class),
        "costHint": cost_class_hint(d.cost_class),
        "manufacturerSpecific": d.manufacturer_specific,
        "known": d.known,
        "sourceNote": d.source_note(),
        "hasDetails": d.has_details,
        "fromKind": d.from_kind,
        "throttleRelated": d.throttle_related,
        "family": d.family,
        "familyLabel": d.family_label,
    })
}

pub(crate) fn repair_parts(code: &str, brand: &str) -> Value {
    use caruspex_data::repairs::{PARTS, likely_parts, shared};
    json!({
        "parts": PARTS.iter().map(|p| json!({ "id": p.id, "name": p.name.get() })).collect::<Vec<_>>(),
        "likely": likely_parts(code, brand).iter().map(|p| p.id).collect::<Vec<_>>(),
        "shared": shared(code, brand).map(|s| json!({
            "cars": s.cars,
            "sameBrand": s.same_brand,
            "parts": s.parts.iter().map(|(id, n)| json!({ "id": id, "cars": n })).collect::<Vec<_>>(),
        })),
    })
}

pub(crate) fn locate_dtc(code: &str, brand: &str, unit: Option<UnitArg>) -> Value {
    let z = locate(code, brand, fault_unit(unit));
    let part = z.part.map(|p| {
        json!({
            "id": p.kind.id,
            "name": p.label(),
            "cylinder": p.cylinder,
            "bank": p.bank,
            "sensor": p.sensor,
            "corner": p.corner,
        })
    });
    json!({ "zone": z.zone as i32, "name": z.name, "hint": z.hint, "part": part })
}

/// One line of the lexicon as the page gets it. A struct instead of a JSON
/// value: with one map and nine key strings for each of the 15 000 lines the
/// answer took many times its own size to build.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexiconRow {
    code: String,
    family: String,
    family_label: String,
    text: String,
    severity: i32,
    system: i32,
    system_name: &'static str,
    severity_label: &'static str,
    source_note: &'static str,
}

pub fn dtc_lexicon() -> Vec<LexiconRow> {
    let mut systems: HashMap<i32, &'static str> = HashMap::new();
    let mut severities: HashMap<i32, &'static str> = HashMap::new();
    lexicon()
        .into_iter()
        .map(|e| {
            let system = *systems
                .entry(e.system as i32)
                .or_insert_with(|| dtc_system_name(e.system));
            let severity = *severities
                .entry(e.severity as i32)
                .or_insert_with(|| severity_label(e.severity));
            LexiconRow {
                code: e.code,
                family: e.family,
                family_label: e.family_label,
                text: e.text,
                severity: e.severity as i32,
                system: e.system as i32,
                system_name: system,
                severity_label: severity,
                source_note: source_note_for(e.single_source, e.unconfirmed),
            }
        })
        .collect()
}

pub(crate) fn brand_families() -> Value {
    let mut out =
        vec![json!({ "key": "", "label": brand_family_label(""), "count": dtc_count("") })];
    for key in family_keys() {
        out.push(json!({ "key": key, "label": brand_family_label(key), "count": dtc_count(key) }));
    }
    Value::Array(out)
}

pub(crate) fn brand_family(brand: &str) -> String {
    family_of_brand(brand)
}

/// What to say once before a car of this brand is read, empty for most.
pub(crate) fn alarm_notice(brand: &str) -> String {
    notice_of_family(&family_of_brand(brand)).unwrap_or_default()
}

// --- PIDs ----------------------------------------------------------------------------

pub(crate) fn pid_table() -> Value {
    let mut out = Vec::new();
    for spec in table() {
        let several = spec.values.len() > 1;
        for v in &spec.values {
            let mut info = json!({
                "key": v.key,
                "pid": spec.pid,
                "sub": v.sub,
                "name": localized(|e| e.pids.get(&v.key), v.name),
                "unit": localized(|e| e.units.get(&v.key), v.unit),
                "category": spec.category as i32,
                "categoryName": pid_category_name(spec.category),
                "displayMin": v.display_min,
                "displayMax": v.display_max,
                "warnLow": v.warn_low,
                "warnHigh": v.warn_high,
                "isText": v.text.is_some(),
            });
            if several {
                info["title"] = Value::String(localized(|e| e.titles.get(&spec.pid), spec.title));
            }
            out.push(info);
        }
    }
    Value::Array(out)
}

pub(crate) fn default_live_pids() -> Vec<i32> {
    default_pids().to_vec()
}

/// The built-in packs for every car. Those that name their cars are left out:
/// they come with the car they were made for, see [`obdb_packs`].
pub(crate) fn pid_packs() -> Value {
    Value::Array(
        pack_names()
            .into_iter()
            .filter(|id| !pack_names_cars(id))
            .map(|id| built_in_pack_json(id, &[]))
            .collect(),
    )
}

/// Said with every listening pack. Those of opendbc only bring values if the
/// bus they are sent on reaches the OBD socket; the others were heard there,
/// on one car.
pub(crate) fn listen_note(pack: &str) -> &'static str {
    if pack == "tesla-model-s-x" {
        return l(
            "Diese Werte sendet das Auto von selbst, Caruspex hört nur mit. Sie laufen auf dem \
             CAN-Bus des Antriebs, dafür braucht es ein passendes Adapterkabel. Bleiben sie leer, \
             ist dieser Bus am Anschluss nicht zu hören.",
            "The car sends these values by itself, Caruspex only listens. They are on the CAN bus \
             of the drivetrain, which needs a suitable adapter cable. If they stay empty, that bus \
             cannot be heard at the connector.",
        );
    }
    if !pack.starts_with("opendbc-") {
        return l(
            "Diese Werte sendet das Auto von selbst, Caruspex hört nur mit. Sie wurden an der \
             OBD-Buchse eines einzigen Autos aufgezeichnet; bleiben sie leer, sendet deines \
             sie nicht.",
            "The car sends these values by itself, Caruspex only listens. They were recorded at \
             the OBD socket of a single car; if they stay empty, yours does not send them.",
        );
    }
    l(
        "Diese Werte sendet das Auto von selbst, Caruspex hört nur mit. Viele dieser Busse \
         liegen hinter dem Gateway und sind an der OBD-Buchse nicht zu hören; bleiben die \
         Werte leer, liegt das am Auto, nicht am Adapter. Quelle: opendbc (MIT).",
        "The car sends these values by itself, Caruspex only listens. Many of these buses sit \
         behind the gateway and cannot be heard at the OBD socket; if the values stay empty, \
         that is the car, not the adapter. Source: opendbc (MIT).",
    )
}

/// `alarm` are the units of the car that can set off its alarm; the values that
/// ask one of them are marked.
fn built_in_pack_json(id: &'static str, alarm: &[EcuDefinition]) -> Value {
    {
        let category = pack_category(id);
        let pack_values = pack_values_en(id);
        let pool: Vec<caruspex_record::CustomPid> =
            pack_values.iter().map(|v| v.pid.clone()).collect();
        let values: Vec<CustomRow> = pack_values
            .iter()
            .map(|v| CustomRow {
                twin: false,
                alarm: v.pid.asks_one_of(alarm),
                is_text: caruspex_record::custom_is_text(&v.pid, &pool),
                key: v.pid.key,
                name: v.pid.name.clone(),
                short_name: v.pid.short_name.clone(),
                unit: v.pid.unit.clone(),
                pack: v.pid.pack.clone(),
                source: v.pid.source.clone(),
                request: v.pid.request.clone(),
                header: v.pid.header.clone(),
                short_name_en: v.short_en.clone(),
                range: None,
                over_time: false,
                unclear: Vec::new(),
            })
            .collect();
        // The electric car packs are named after the brand ("Hyundai Kona
        // Electric"); the EV page groups them by it.
        let brand = if category == PidCategory::HybridEv {
            pack_title_en(id)
                .split(' ')
                .next()
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };
        let listen = pack_listens(id);
        json!({
            "id": id,
            "title": pack_title(id),
            "brand": brand,
            "description": if listen { listen_note(id) } else { "" },
            "values": values,
            "category": category as i32,
            "listen": listen,
        })
    }
}

/// The brand family of a car of the catalog, for the units of its alarm.
pub(crate) fn family_of_generation(id: usize) -> Option<String> {
    catalog::all().get(id).map(|g| family_of_brand(g.brand))
}

/// The built-in packs with the battery of the detected car. The used car
/// check asks the same table.
pub(crate) fn packs_for_car(generation_id: Option<usize>) -> Vec<&'static str> {
    generation_id
        .and_then(|id| catalog::all().get(id))
        .map(|g| packs_for_model(g.brand, g.model))
        .unwrap_or_default()
}

/// The OBDb packs for a car of the catalog (generation id and model year,
/// 0 = any), in the shape of [`pid_packs`], followed by our own packs for this
/// car and the opendbc packs for listening ("listen": true). Empty without a
/// generation. A value that our own packs for this car have as well is marked
/// in the OBDb pack ("twin"), so that the lists offer it once: ours are
/// translated and have a source of their own.
/// The OBDb value names stay as OBDb writes them; the titles are translated.
pub(crate) fn obdb_packs(generation_id: Option<usize>, year: i32) -> Value {
    let Some(g) = generation_id.and_then(|id| catalog::all().get(id)) else {
        return Value::Array(Vec::new());
    };
    let packs = obdb_packs_for(g.brand, g.model, year);
    // The built-in ones follow the OBDb ones. Without a model year the
    // generation's years decide.
    let years = if year > 0 {
        year..=year
    } else {
        g.year_from..=if g.year_to > 0 { g.year_to } else { 2030 }
    };
    let mut built_in: Vec<&'static str> = Vec::new();
    for find in [car_packs_for, listen_packs_for] {
        for id in years.clone().flat_map(|y| find(g.brand, g.model, y)) {
            if !built_in.contains(&id) {
                built_in.push(id);
            }
        }
    }
    let ours: Vec<_> = packs_for_model(g.brand, g.model)
        .into_iter()
        .chain(built_in.iter().copied())
        .filter(|id| !pack_listens(id))
        .flat_map(pack_values_en)
        .map(|v| v.pid)
        .collect();
    let alarm = alarm_units(&family_of_brand(g.brand));
    let built_in = built_in
        .into_iter()
        .map(|id| built_in_pack_json(id, &alarm));
    Value::Array(
        packs
            .into_iter()
            .map(|pack| {
                let pids = obdb_pack_pids(&pack.id);
                let twins = twin_keys(&ours, &pids);
                let text: Vec<bool> = pids
                    .iter()
                    .map(|p| caruspex_record::custom_is_text(p, &pids))
                    .collect();
                let values: Vec<CustomRow> = pids
                    .into_iter()
                    .zip(text)
                    .map(|(p, is_text)| CustomRow {
                        twin: twins.contains(&p.key),
                        is_text,
                        alarm: p.asks_one_of(&alarm),
                        key: p.key,
                        name: p.name,
                        short_name_en: p.short_name.clone(),
                        short_name: p.short_name,
                        unit: p.unit,
                        pack: p.pack,
                        source: p.source,
                        request: p.request,
                        header: p.header,
                        range: None,
                        over_time: false,
                        unclear: Vec::new(),
                    })
                    .collect();
                json!({
                    "id": pack.id,
                    "title": pack.title(),
                    "brand": g.brand,
                    "description": pack.source(),
                    "unconfirmed": pack.unconfirmed_note(),
                    "values": values,
                    "category": pack.category() as i32,
                    "obdb": true,
                })
            })
            .chain(built_in)
            .collect(),
    )
}

// --- Control units -----------------------------------------------------------------

pub(crate) fn ecu_families() -> Value {
    Value::Array(
        ecu_family_keys()
            .into_iter()
            .map(|key| {
                let label = brand_family_label(&key);
                let count = ecu_definitions(&key).len();
                json!({ "label": if label.is_empty() { key.clone() } else { label }, "key": key, "count": count })
            })
            .collect(),
    )
}

pub(crate) fn kkl_ecus() -> Value {
    Value::Array(
        known_ecus()
            .iter()
            .map(|&e| {
                json!({
                    "address": e.address(),
                    "name": ecu_name(e),
                    "outputTest": output_test_allowed(e),
                })
            })
            .collect(),
    )
}

// --- Vehicle catalog -----------------------------------------------------------------

fn index_of(g: &VehicleGeneration) -> usize {
    catalog::all()
        .iter()
        .position(|x| std::ptr::eq(x, g))
        .unwrap_or(0)
}

pub(crate) fn generation_info(g: &VehicleGeneration) -> Value {
    json!({
        "id": index_of(g),
        "brand": g.brand,
        // Empty when another maker builds the car.
        "codeBrand": catalog::code_brand(g),
        "model": g.model,
        "generation": g.generation,
        "yearFrom": g.year_from,
        "yearTo": g.year_to,
        "body": g.body as i32,
        "bodyName": catalog::body_name(g.body),
        "powertrains": g.powertrains,
        "powertrainText": catalog::powertrain_text(g.powertrains),
        "displayName": catalog::display_name(g),
        "yearsText": catalog::years_text(g),
        "protocolOrder": g.protocol_order,
        // Up to this year the car must never be asked over CAN, 0 = no limit.
        "noCanUntil": catalog::no_can_until(g),
        "note": g.note.get(),
        "usMarket": g.us_market,
    })
}

pub(crate) fn catalog_brands() -> Vec<String> {
    catalog::brands()
}

pub(crate) fn catalog_models(brand: &str) -> Vec<String> {
    catalog::models(brand)
}

pub(crate) fn catalog_generations(brand: &str, model: &str) -> Value {
    Value::Array(
        catalog::generations(brand, model)
            .into_iter()
            .map(generation_info)
            .collect(),
    )
}

pub(crate) fn catalog_search(query: &str, limit: usize) -> Value {
    Value::Array(
        catalog::search(query, limit)
            .into_iter()
            .map(|g| {
                let mut info = generation_info(g);
                info["askedName"] = json!(catalog::asked_name(g, query));
                info
            })
            .collect(),
    )
}

pub(crate) fn catalog_size() -> usize {
    catalog::size()
}

pub(crate) fn catalog_diagnosis(generation_id: usize, year: i32) -> Result<Value, String> {
    let g = catalog::all()
        .get(generation_id)
        .ok_or_else(|| format!("no generation {generation_id}"))?;
    let y = if year <= 0 { g.year_from } else { year };
    let support = catalog::support_for(g, y, 0);
    let connector = catalog::connector_for(g, y);
    Ok(json!({
        "generation": generation_info(g),
        "year": y,
        "support": support as i32,
        "supportName": catalog::support_name(support),
        "connector": connector as i32,
        "connectorName": catalog::connector_name(connector),
        "locationText": catalog::socket_text_for(g, y),
        // SocketLocation in declaration order, for the sketch.
        "location": catalog::location_for(g, y) as i32,
        // SocketSpot in declaration order (0 = not known exactly) and
        // whether a cover hides the socket.
        "spot": g.spot as i32,
        "spotCover": g.spot_cover,
        "motorcycle": moto::is_motorcycle(g),
        // The connect help of a motorcycle (cable, kill switch, Euro 5).
        "connectSteps": if moto::is_motorcycle(g) { moto::connect_steps() } else { Vec::new() },
        "engineCodes": engine_codes_json(g),
        "diagnosisText": catalog::diagnosis_text(g, y),
        "kklPossible": catalog::kkl_possible(g, y),
        // An E-series BMW on the K-line: the BMW page with a K+DCAN cable.
        "bmwKlinePossible": catalog::bmw_kline_possible(g, y),
        "protocolOrder": catalog::protocol_order_for(g, y),
    }))
}

/// The recalls that may concern a generation built in `year` (0 = any year),
/// with the day the data was fetched.
pub(crate) fn vehicle_recalls(generation_id: usize, year: i32) -> Result<Value, String> {
    let g = catalog::all()
        .get(generation_id)
        .ok_or_else(|| format!("no generation {generation_id}"))?;
    let list: Vec<Value> = recalls::recalls_for(g, year)
        .into_iter()
        .map(|r| {
            json!({
                "country": r.country.key(),
                "countryName": r.country.name(),
                "language": r.country.language(),
                "date": r.date,
                "part": r.parts_text(),
                "risk": r.risk_text(),
                "doNotDrive": r.do_not_drive,
                "parkOutside": r.park_outside,
                "yearFrom": r.year_from,
                "yearTo": r.year_to,
                "url": r.url(),
                "number": r.number,
                "text": r.text,
            })
        })
        .collect();
    Ok(json!({
        "day": recalls::data_day(),
        "market": recalls::market_of(g).key(),
        "recalls": list,
    }))
}

/// How often defects were found at the British roadworthiness test on cars of
/// a generation, by age and by mileage, shares in percent.
pub(crate) fn vehicle_defects(generation_id: usize) -> Result<Value, String> {
    let g = catalog::all()
        .get(generation_id)
        .ok_or_else(|| format!("no generation {generation_id}"))?;
    let percent = |per_mille: u16| f64::from(per_mille) / 10.0;
    let bands: Vec<Value> = defects::defects_for(g)
        .into_iter()
        .map(|b| {
            let shares: Vec<Value> = b
                .shares
                .iter()
                .map(|s| {
                    json!({
                        "name": s.name(),
                        "share": percent(s.per_mille),
                        "average": percent(s.average),
                        "moreOften": s.more_often,
                    })
                })
                .collect();
            json!({
                "mileage": b.mileage,
                "from": b.from,
                "end": b.end,
                "tests": b.tests,
                "failed": percent(b.failed),
                "failedAverage": percent(b.failed_average),
                "defects": shares,
            })
        })
        .collect();
    Ok(json!({ "year": defects::data_year(), "bands": bands }))
}

/// The engine codes of a generation from Wikipedia, petrol and diesel, with
/// the article they come from; null without codes.
fn engine_codes_json(g: &VehicleGeneration) -> Value {
    match engines::engines_for(g) {
        Some(e) => json!({
            "petrol": e.petrol,
            "diesel": e.diesel,
            "source": e.source,
        }),
        None => Value::Null,
    }
}

/// Dimensions and drivetrain for the X-ray view. A generation of the
/// catalog (generation_id >= 0) brings its own body, brand and engines; the
/// demo car and unknown cars pass body, brand and model directly. variant is
/// one `PT_*` flag, 0 for the default.
pub(crate) fn vehicle_anatomy(
    generation_id: i64,
    year: i32,
    body: i32,
    brand: &str,
    model: &str,
    variant: u32,
) -> Value {
    let generation = usize::try_from(generation_id)
        .ok()
        .and_then(|i| catalog::all().get(i));
    let (dims, source, drivetrain, variants, variant) = match generation {
        Some(g) => {
            let (dims, source) = anatomy::dimensions_for(g, year);
            let variant = if variant == 0 || g.powertrains & variant == 0 {
                anatomy::default_powertrain(g.powertrains)
            } else {
                variant
            };
            let drivetrain = anatomy::generation_drivetrain(g, year, variant);
            let variants = anatomy::powertrain_variants(g.powertrains);
            (dims, source, drivetrain, variants, variant)
        }
        None => {
            let body = usize::try_from(body)
                .ok()
                .and_then(|i| BodyType::ALL.get(i).copied())
                .unwrap_or(BodyType::Hatchback);
            let variant = anatomy::default_powertrain(variant);
            let dims = anatomy::typical_dimensions(body, year);
            let drivetrain = anatomy::drivetrain(brand, model, body, year, variant);
            let source = anatomy::DimensionSource::Typical;
            (dims, source, drivetrain, vec![variant], variant)
        }
    };
    // Where the diagnostic socket sits (SocketLocation and SocketSpot in
    // declaration order, 0 = not known): the X-ray view puts it there.
    let (socket_location, socket_spot) = match generation {
        Some(g) => (catalog::location_for(g, year) as i32, g.spot as i32),
        None => (0, 0),
    };
    let motorcycle = match generation {
        Some(g) => g.body == BodyType::Motorcycle,
        None => usize::try_from(body)
            .ok()
            .and_then(|i| BodyType::ALL.get(i))
            .is_some_and(|b| *b == BodyType::Motorcycle),
    };
    let (gen_brand, gen_model, gen_code, item, mass, document) = match generation {
        Some(g) => (
            g.brand,
            g.model,
            g.generation,
            anatomy::wikidata_item(g),
            anatomy::wikidata_mass(g),
            anatomy::dimension_document(g),
        ),
        None => (brand, model, "", "", 0, ""),
    };
    json!({
        "brand": gen_brand,
        "model": gen_model,
        "generation": gen_code,
        "year": if year > 0 { year } else { generation.map_or(0, |g| g.year_from) },
        "dimensionSource": match source {
            anatomy::DimensionSource::Wikidata => "wikidata",
            anatomy::DimensionSource::Manufacturer => "manufacturer",
            anatomy::DimensionSource::Register => "register",
            anatomy::DimensionSource::Estimate => "estimate",
            anatomy::DimensionSource::Typical => "typical",
        },
        "dimensionDocument": document,
        "measuredFields": dims.measured,
        "wikidataId": item,
        "massKg": mass,
        "bodyNames": BodyType::ALL.iter().map(|&b| catalog::body_name(b)).collect::<Vec<_>>(),
        "lengthMm": dims.length,
        "widthMm": dims.width,
        "heightMm": dims.height,
        "wheelbaseMm": dims.wheelbase,
        "trackMm": dims.track,
        "wheelMm": dims.wheel,
        "measured": !matches!(source, anatomy::DimensionSource::Typical | anatomy::DimensionSource::Estimate),
        "dimensionsText": anatomy::dimension_source_text(source),
        "powertrain": variant,
        "powertrainChoices": variants
            .iter()
            .map(|&flag| json!({ "flag": flag, "name": catalog::powertrain_text(flag) }))
            .collect::<Vec<_>>(),
        "engine": drivetrain.engine as i32,
        "engineName": if motorcycle && drivetrain.engine != anatomy::EngineLayout::None {
            anatomy::motorcycle_engine_name()
        } else {
            anatomy::engine_layout_name(drivetrain.engine)
        },
        "driven": drivetrain.driven as i32,
        "drivenName": anatomy::driven_axles_name(drivetrain.driven),
        "frontMotor": drivetrain.front_motor,
        "rearMotor": drivetrain.rear_motor,
        "battery": drivetrain.battery as i32,
        "fuelTank": drivetrain.fuel_tank,
        "reason": if motorcycle {
            anatomy::motorcycle_reason().to_string()
        } else {
            anatomy::drivetrain_reason(&drivetrain)
        },
        "socketLocation": socket_location,
        "socketSpot": socket_spot,
        "shapes": generation.map_or_else(Vec::new, body_shapes),
    })
}

/// The shape rows of one car (`data/shapes/`), its own body first: only the
/// values a row sets, the interface knows the defaults.
fn body_shapes(g: &catalog::VehicleGeneration) -> Vec<Value> {
    shapes::shapes_for(g)
        .into_iter()
        .map(|row| {
            let values: serde_json::Map<String, Value> = row
                .values()
                .map(|(name, value)| {
                    let value = match value {
                        shapes::Value::Number(n) => json!(n),
                        shapes::Value::Word(w) => json!(w),
                    };
                    (name.to_owned(), value)
                })
                .collect();
            json!({ "body": row.body as i32, "values": values })
        })
        .collect()
}

fn char_text(c: char) -> String {
    if c == '\0' {
        String::new()
    } else {
        c.to_string()
    }
}

fn vin_info(v: &VinInfo) -> Value {
    json!({
        "valid": v.valid,
        "vin": v.vin,
        "wmi": v.wmi,
        "manufacturer": v.manufacturer,
        "brand": v.brand,
        "brandCandidates": v.brand_candidates,
        "codeBrand": caruspex_data::dtc::brand_for_codes(&v.brand, &v.brand_candidates),
        "country": v.country,
        "region": v.region,
        "northAmerica": v.north_america,
        "modelYears": v.model_years,
        "modelYear": v.model_year,
        "modelYearCertain": v.model_year_certain,
        "yearCode": char_text(v.year_code),
        "checkDigitApplies": v.check_digit_applies,
        "checkDigitOk": v.check_digit_ok,
        "checkDigit": char_text(v.check_digit),
        "expectedCheckDigit": char_text(v.expected_check_digit),
        "plant": char_text(v.plant),
        "serial": v.serial,
        "modelCode": v.model_code,
        "problems": v.problems,
        "notes": v.notes,
    })
}

pub(crate) fn decode_vin(vin: &str) -> Value {
    vin_info(&caruspex_vehicles::vin::decode_vin(vin, 0))
}

pub(crate) fn match_vin(vin: &str) -> Value {
    let info = caruspex_vehicles::vin::decode_vin(vin, 0);
    let m = catalog::match_vin(&info);
    json!({
        "generation": m.generation.map(generation_info),
        "brand": m.brand,
        "year": m.year,
        "confidence": m.confidence,
        "alternatives": m.alternatives.into_iter().map(generation_info).collect::<Vec<_>>(),
        "narrowed": m.narrowed,
        "reason": m.reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_vehicles::catalog::SocketSpot;

    #[test]
    fn lookups_have_the_interface_shape() {
        let diesel = lookup_dtc("P0301", "", None, true);
        let d = lookup_dtc("P0301", "", None, false);
        assert!(diesel["causes"].as_array().unwrap().len() < d["causes"].as_array().unwrap().len());
        assert_eq!(locate_dtc("C0035", "", None)["part"]["corner"], "fl");
        assert_eq!(d["code"], "P0301");
        assert!(d["known"].as_bool().unwrap());
        assert!(!pid_table().as_array().unwrap().is_empty());
        let families = brand_families();
        assert_eq!(families[0]["key"], "");
        assert!(families.as_array().unwrap().len() > 3);
        let packs = pid_packs();
        assert!(
            packs
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"] == "caruspex-demo")
        );
        assert!(catalog_size() > 100);
        let found = catalog_search("golf 4", 5);
        let first = &found[0];
        let diagnosis = catalog_diagnosis(first["id"].as_u64().unwrap() as usize, 2001).unwrap();
        assert_eq!(diagnosis["generation"]["model"], first["model"]);
        let golf = vehicle_anatomy(first["id"].as_i64().unwrap(), 2001, 0, "", "", 0);
        assert_eq!(golf["engine"], 1);
        assert!(golf["wheelbaseMm"].as_u64().unwrap() < golf["lengthMm"].as_u64().unwrap());
        // The Golf IV's dimensions come from Wikidata (Q1419308).
        assert_eq!(golf["dimensionSource"], "wikidata");
        assert_eq!(golf["lengthMm"], 4148);
        assert_eq!(golf["wikidataId"], "Q1419308");
        assert_eq!(golf["generation"], "IV");
        assert_eq!(
            golf["bodyNames"].as_array().unwrap().len(),
            BodyType::ALL.len()
        );
        // The Golf IV has its socket in the centre console in front of the
        // gear lever (data/obd_sockets.csv).
        assert_eq!(golf["socketSpot"], SocketSpot::ConsoleFront as i32);
        // A motorcycle: engine in the frame, plug under the seat.
        let mt07 = catalog_search("MT-07", 5);
        let mt07 = vehicle_anatomy(mt07[0]["id"].as_i64().unwrap(), 2020, 0, "", "", 0);
        assert_eq!(mt07["engine"], anatomy::EngineLayout::Mid as i32);
        assert_eq!(mt07["socketSpot"], SocketSpot::UnderSeat as i32);
        assert_eq!(mt07["reason"], anatomy::motorcycle_reason());
        // The demo car: an estate with a petrol engine, no generation.
        let demo = vehicle_anatomy(-1, 2021, 2, "", "", 1);
        assert_eq!(demo["powertrain"], 1);
        assert_eq!(demo["socketSpot"], 0);
        assert!(demo["fuelTank"].as_bool().unwrap());
        let vin = decode_vin("WVWZZZ1JZ3W000001");
        assert_eq!(vin["wmi"], "WVW");
        assert!(match_vin("WVWZZZ1JZ3W000001")["brand"].as_str().is_some());
        assert_eq!(kkl_ecus()[0]["address"], 1);
        assert!(!ecu_families().as_array().unwrap().is_empty());
    }

    #[test]
    fn obdb_packs_come_for_the_detected_car() {
        let ioniq = catalog_search("ioniq 5", 5);
        let id = ioniq[0]["id"].as_u64().unwrap() as usize;
        let packs = obdb_packs(Some(id), 2023);
        let list = packs.as_array().unwrap();
        assert!(!list.is_empty());
        let pack = &list[0];
        assert_eq!(pack["obdb"], true);
        assert_eq!(pack["brand"], "Hyundai");
        assert_eq!(pack["category"], PidCategory::HybridEv as i32);
        assert!(pack["title"].as_str().unwrap().contains("OBDb"));
        let values = pack["values"].as_array().unwrap();
        assert!(values.len() > 50);
        assert!(
            values[0]["source"]
                .as_str()
                .unwrap()
                .contains("CC BY-SA 4.0")
        );
        // No car, a car without OBDb data, a year outside the packs.
        assert!(obdb_packs(None, 2023).as_array().unwrap().is_empty());
        assert!(obdb_packs(Some(id), 1990).as_array().unwrap().is_empty());
    }

    #[test]
    fn the_battery_page_gets_the_pack_of_the_car() {
        let first = |search: &str| {
            let hit = catalog_search(search, 5);
            let id = hit[0]["id"].as_u64().unwrap() as usize;
            packs_for_car(Some(id)).first().copied()
        };
        assert_eq!(first("tesla model 3"), Some("tesla-model3-y"));
        assert_eq!(first("tesla model y"), Some("tesla-model3-y"));
        assert_eq!(first("hyundai kona"), Some("hyundai-kona-niro-ev"));
        // Another car than the Ioniq of the pack, and one without a pack.
        assert_eq!(first("ioniq 5"), None);
        assert_eq!(first("tesla model s"), None);
        assert!(packs_for_car(None).is_empty());
    }

    #[test]
    fn our_own_packs_for_one_car_follow_the_obdb_ones() {
        let ids = |v: &Value| -> Vec<String> {
            let list = v.as_array().unwrap().iter();
            list.map(|p| p["id"].as_str().unwrap().to_string())
                .collect()
        };
        let general = ids(&pid_packs());
        assert!(general.contains(&"renault-zoe-ph1".to_string()));
        assert!(!general.contains(&"mitsubishi-i-miev".to_string()));
        for (search, year, wanted) in [
            ("i-miev", 2012, "mitsubishi-i-miev"),
            ("c-zero", 0, "mitsubishi-i-miev"),
            ("mg5", 2021, "mg-mg5"),
            ("edeliver 3", 2021, "maxus-edeliver-3-ncm"),
            ("edeliver 3", 2023, "maxus-edeliver-3-lfp"),
            ("i-pace", 2020, "jaguar-i-pace"),
            ("solterra", 2023, "subaru-solterra"),
        ] {
            let id = catalog_search(search, 5)[0]["id"].as_u64().unwrap() as usize;
            let packs = obdb_packs(Some(id), year);
            let found = ids(&packs);
            let last = found.iter().rposition(|id| id.starts_with("obdb"));
            let place = found.iter().position(|id| id == wanted);
            assert!(place > last, "{search} {year}: {found:?}");
            let pack = &packs[place.unwrap()];
            assert_eq!(pack["category"], PidCategory::HybridEv as i32);
            assert_eq!(pack["listen"], false);
        }
    }

    #[test]
    fn a_value_of_our_own_packs_is_marked_in_the_obdb_pack() {
        let twins = |search: &str, year: i32| {
            let id = catalog_search(search, 5)[0]["id"].as_u64().unwrap() as usize;
            let packs = obdb_packs(Some(id), year);
            let rows = packs.as_array().unwrap().iter().flat_map(|p| {
                let obdb = p["obdb"] == true;
                let values = p["values"].as_array().unwrap().iter();
                values.map(move |v| (obdb, v["twin"] == true))
            });
            let rows: Vec<(bool, bool)> = rows.collect();
            // Ours always stay.
            assert!(rows.iter().all(|(obdb, twin)| *obdb || !twin), "{search}");
            rows.iter().filter(|(_, twin)| *twin).count()
        };
        assert_eq!(twins("mg4", 2023), 6);
        assert_eq!(twins("mg5", 2021), 27);
        // Two of them in mV there and in V here.
        assert_eq!(twins("i-pace", 2020), 9);
        assert!(twins("hyundai kona", 2020) > 15);
        // Without a pack of our own nothing is hidden.
        assert_eq!(twins("suzuki swift", 2020), 0);
    }

    #[test]
    fn a_pack_heard_at_the_socket_does_not_name_opendbc() {
        let forester = catalog::all()
            .iter()
            .position(|g| g.brand == "Subaru" && g.model == "Forester" && g.year_from == 2008)
            .unwrap();
        let packs = obdb_packs(Some(forester), 2012);
        let pack = packs
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "subaru-forester-2012")
            .unwrap();
        assert_eq!(pack["listen"], true);
        assert!(!pack["description"].as_str().unwrap().contains("opendbc"));
        assert_eq!(pack["values"].as_array().unwrap().len(), 6);
    }

    #[test]
    fn the_model_s_and_x_up_to_2020_get_their_battery() {
        let ids = |model: &str, year: i32| -> Vec<String> {
            catalog::all()
                .iter()
                .enumerate()
                .filter(|(_, g)| g.brand == "Tesla" && g.model == model)
                .flat_map(|(id, _)| obdb_packs(Some(id), year).as_array().unwrap().clone())
                .filter(|p| p["category"] == PidCategory::HybridEv as i32)
                .map(|p| {
                    assert_eq!(p["listen"], true);
                    assert_eq!(p["brand"], "Tesla");
                    let note = p["description"].as_str().unwrap();
                    assert!(note.contains("Adapterkabel") || note.contains("adapter cable"));
                    p["id"].as_str().unwrap().to_string()
                })
                .collect()
        };
        for (model, year) in [("Model S", 2014), ("Model S", 2020), ("Model X", 2017)] {
            let found = ids(model, year);
            assert!(!found.is_empty(), "{model} {year}");
            assert!(found.iter().all(|id| id == "tesla-model-s-x"), "{found:?}");
        }
        assert!(ids("Model S", 2022).is_empty());
        assert!(ids("Model X", 2024).is_empty());
    }

    #[test]
    fn opendbc_packs_come_with_their_car_only() {
        let general = pid_packs();
        assert!(
            general
                .as_array()
                .unwrap()
                .iter()
                .all(|p| !p["id"].as_str().unwrap().starts_with("opendbc-"))
        );
        let golf = catalog_search("golf 7", 5);
        let id = golf[0]["id"].as_u64().unwrap() as usize;
        for year in [2017, 0] {
            let packs = obdb_packs(Some(id), year);
            let pack = packs
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == "opendbc-vw-mqb")
                .expect("MQB pack for the Golf 7")
                .clone();
            assert_eq!(pack["listen"], true);
            assert!(pack["description"].as_str().unwrap().contains("opendbc"));
            assert!(!pack["values"].as_array().unwrap().is_empty());
        }
    }
}
