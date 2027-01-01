//! The UDS fault memory of a list of control units.

use caruspex_data::dtc::{
    FaultUnit, brand_family, brand_family_label, brand_for_codes, lookup_fault,
};
use caruspex_data::ecu_addresses::{
    EcuDefinition, EcuKind, alarm_notice, ecu_definitions, ecu_from_ids, ecu_names,
    is_partial_list, leave_out_alarm_units, mark_gm_fault_lists, units_of_model,
};
use caruspex_link::Elm327;
use caruspex_link::timing::now_ms;
use caruspex_protocols::obd2::full_code;
use caruspex_protocols::{
    Obd2, UdsDtc, UdsEcu, ask_quiet_units_again, bmw_survey, scan_ecus_after_survey, units_heard,
};
use caruspex_record::JsonWriter;
use caruspex_vehicles::catalog;
use caruspex_vehicles::vin::decode_vin;

use super::{could_be, fail, fixed};
use crate::out::{say, say_err};

/// The control units of the demo car, which also suit many real cars that
/// follow the "+8" convention.
fn default_uds_list() -> Vec<EcuDefinition> {
    let entries: [(u32, EcuKind, &str); 6] = [
        (0x7E0, EcuKind::Engine, "Engine"),
        (0x7E1, EcuKind::Gearbox, "Gearbox"),
        (0x760, EcuKind::Brakes, "ABS"),
        (0x737, EcuKind::Airbag, "Airbag"),
        (0x720, EcuKind::Instruments, "Instruments"),
        (0x744, EcuKind::Climate, "Climate"),
    ];
    entries
        .iter()
        .map(|&(request, kind, name)| EcuDefinition {
            request,
            response: request + 8,
            kind,
            name: name.to_string(),
            ..EcuDefinition::default()
        })
        .collect()
}

/// "760,737,18DA28F1,b29" -> definitions. 11-bit ids answer on request + 8,
/// 29-bit ids (18DA<target><source>) with target and source swapped, "b"
/// plus two digits is a BMW unit by its diagnostic address (over 6F1), and
/// 2A750 the unit with the sub-address 2A behind Toyota's 750.
pub(crate) fn parse_uds_ids(text: &str) -> Result<Vec<EcuDefinition>, String> {
    let mut out = Vec::new();
    for part in text.split(',') {
        let mut item = part.to_string();
        if item.starts_with("0x") || item.starts_with("0X") {
            item = item[2..].to_string();
        }
        if item.len() == 3 && (item.starts_with('b') || item.starts_with('B')) {
            let Some(address) = plain_hex(&item[1..]) else {
                return Err(format!("Not a BMW address: {item}"));
            };
            out.push(bmw_unit(address as u8));
            item.clear();
        }
        if !item.is_empty() {
            let Some(id) = plain_hex(&item) else {
                return Err(format!("Not a hex id: {item}"));
            };
            if id > 0x1FFF_FFFF {
                return Err(format!("Not a CAN id (29 bits at most): {item}"));
            }
            let mut d = EcuDefinition {
                request: id,
                ..EcuDefinition::default()
            };
            if item.len() <= 5 && id & 0xFFF == 0x750 && id > 0x7FF {
                d = ecu_from_ids(id, id + 8, false, "");
            } else if id > 0x7FF {
                d.extended29 = true;
                d.response = (id & 0xFFFF_0000) | ((id & 0xFF) << 8) | ((id >> 8) & 0xFF);
            } else {
                d.response = id + 8;
            }
            d.name = if d.extended29 {
                format!("ECU {id:08X}")
            } else {
                format!("ECU {}", id_text(&d, false))
            };
            out.push(d);
        }
    }
    if out.is_empty() {
        return Err("No ids given after --ids".to_string());
    }
    Ok(out)
}

/// Hex digits and nothing else, at most eight. A sign or a space is no
/// part of an id: "b-1" read as unit FF before.
fn plain_hex(text: &str) -> Option<u32> {
    if text.is_empty() || text.len() > 8 || !text.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}

/// A BMW unit by its diagnostic address (over 6F1), named from the BMW
/// list where it knows it, the units that are only named included. No name
/// is guessed for the others.
fn bmw_unit(address: u8) -> EcuDefinition {
    if let Some(known) = ecu_names("BMW")
        .into_iter()
        .find(|d| d.extended_address == i32::from(address))
    {
        return known;
    }
    let mut d = ecu_from_ids(0x6F1, 0x600 + u32::from(address), false, "");
    d.name = format!("BMW unit {address:02X} (answers, name unknown)");
    d
}

/// The units the survey found that the list does not have, in address
/// order. The list stays as it is: a unit without the serial number keeps
/// quiet on a functional request and is still asked on its own.
fn add_surveyed(list: &mut Vec<EcuDefinition>, left_out: &[EcuDefinition], found: &[u8]) -> usize {
    let mut added = 0;
    for &address in found {
        let known = |d: &EcuDefinition| d.extended_address == i32::from(address);
        if list.iter().any(known) || left_out.iter().any(known) {
            continue;
        }
        list.push(bmw_unit(address));
        added += 1;
    }
    added
}

/// Fault codes by their status (ISO 14229 status byte): failing now (bit
/// 0), confirmed (bit 3), pending (bit 2), with the warning lamp (bit 7),
/// and the rest, which only remember an old fault. A BMW keeps hundreds of
/// those, so a bare count says little.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DtcCounts {
    total: usize,
    failing_now: usize,
    confirmed: usize,
    pending: usize,
    warning_lamp: usize,
    history: usize,
}

impl DtcCounts {
    fn of(dtcs: &[UdsDtc]) -> Self {
        let mut c = Self {
            total: dtcs.len(),
            ..Self::default()
        };
        for d in dtcs {
            c.failing_now += usize::from(d.test_failed);
            c.confirmed += usize::from(d.confirmed);
            c.pending += usize::from(d.pending);
            c.warning_lamp += usize::from(d.warning_lamp);
            c.history += usize::from(!d.test_failed && !d.confirmed && !d.pending);
        }
        c
    }

    fn add(&mut self, other: &Self) {
        self.total += other.total;
        self.failing_now += other.failing_now;
        self.confirmed += other.confirmed;
        self.pending += other.pending;
        self.warning_lamp += other.warning_lamp;
        self.history += other.history;
    }

    fn text(&self) -> String {
        format!(
            "{} code(s): {} failing now, {} confirmed, {} pending, {} with warning lamp, {} history only",
            self.total,
            self.failing_now,
            self.confirmed,
            self.pending,
            self.warning_lamp,
            self.history
        )
    }

    fn json(&self, json: &mut JsonWriter) {
        json.begin_object()
            .field("total", &(self.total as i32))
            .field("failingNow", &(self.failing_now as i32))
            .field("confirmed", &(self.confirmed as i32))
            .field("pending", &(self.pending as i32))
            .field("warningLamp", &(self.warning_lamp as i32))
            .field("historyOnly", &(self.history as i32))
            .end_object();
    }
}

pub(super) fn id_text(d: &EcuDefinition, response: bool) -> String {
    let id = if response { d.ids().1 } else { d.ids().0 };
    if d.extended29 {
        format!("{id:08X}")
    } else {
        format!("{id:03X}")
    }
}

fn dtc_status_text(d: &UdsDtc) -> String {
    let mut words: Vec<&str> = Vec::new();
    if d.test_failed {
        words.push("failing now");
    }
    if d.confirmed {
        words.push("confirmed");
    }
    if d.pending {
        words.push("pending");
    }
    if d.warning_lamp {
        words.push("warning lamp");
    }
    if words.is_empty() {
        words.push("not failing");
    }
    words.join(", ")
}

/// Says once, before a car is read, that its alarm can go off. On stderr, so
/// it is seen with --json too.
pub(crate) fn say_alarm_notice(family: &str) {
    if let Some(notice) = alarm_notice(family) {
        say_err(&format!("{notice}\n"));
    }
}

fn command_uds(
    elm: &mut Elm327,
    list: &[EcuDefinition],
    left_out: &[EcuDefinition],
    surveyed: &[u8],
    expected: &dyn Fn(&EcuDefinition) -> bool,
    family: &str,
    as_json: bool,
) -> i32 {
    if !elm.is_can() {
        return fail(
            as_json,
            &format!(
                "UDS needs a CAN connection; this car speaks {}. That is not a fault: read, live and info work.",
                elm.protocol_text()
            ),
            3,
        );
    }
    let started = now_ms();
    let mut progress = |index: usize, total: usize, name: &str| {
        if !as_json {
            say_err(&format!("  [{}/{}] {} ...\n", index + 1, total, name));
        }
    };
    let mut ecus: Vec<UdsEcu> =
        scan_ecus_after_survey(elm, list, surveyed, Some(&mut progress), None);
    ask_quiet_units_again(elm, &mut ecus, expected, surveyed, &|| false);
    with_brand_texts(&mut ecus, family);
    let seconds = (now_ms() - started) as f64 / 1000.0;

    let found = ecus.iter().filter(|e| e.present).count() as i32;
    // The question did not get to these: they are not silent.
    let not_asked: Vec<&UdsEcu> = ecus.iter().filter(|e| e.refused_by_adapter).collect();
    // A connection lost on the way: what is above is not the whole car.
    let code = if elm.link_lost() { 3 } else { 0 };
    let mut all = DtcCounts::default();
    for e in &ecus {
        all.add(&DtcCounts::of(&e.dtcs));
    }

    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object()
            .field("seconds", &seconds)
            .field("asked", &(ecus.len() as i32))
            .field("present", &found);
        json.key("dtcCounts");
        all.json(&mut json);
        json.key("ecus").begin_array();
        for e in &ecus {
            json.begin_object()
                .field("name", &e.definition.name)
                .field("request", &id_text(&e.definition, false))
                .field("response", &id_text(&e.definition, true))
                .field("present", &e.present);
            if e.refused_by_adapter {
                json.field("notAsked", &true);
            }
            if e.present {
                json.key("info")
                    .begin_object()
                    .field("partNumber", &e.info.part_number)
                    .field("softwareVersion", &e.info.software_version)
                    .field("hardwareVersion", &e.info.hardware_version)
                    .field("systemName", &e.info.system_name)
                    .field("serial", &e.info.serial)
                    .field("vin", &e.info.vin)
                    .end_object();
                json.field("dtcsRead", &e.dtcs_read).key("dtcCounts");
                DtcCounts::of(&e.dtcs).json(&mut json);
                json.key("dtcs").begin_array();
                for d in &e.dtcs {
                    json.begin_object()
                        .field("code", &d.code)
                        .field("failureType", &u32::from(d.failure_type))
                        .field("failureText", &d.failure_text)
                        .field("status", &u32::from(d.status))
                        .field("testFailed", &d.test_failed)
                        .field("pending", &d.pending)
                        .field("confirmed", &d.confirmed)
                        .field("warningLamp", &d.warning_lamp)
                        .field("text", &d.text)
                        .end_object();
                }
                json.end_array();
            }
            if !e.note.is_empty() {
                json.field("note", &e.note);
            }
            json.end_object();
        }
        json.end_array();
        if !left_out.is_empty() {
            json.key("leftOut").begin_array();
            for d in left_out {
                json.begin_object()
                    .field("name", &d.name)
                    .field("request", &id_text(d, false))
                    .field("response", &id_text(d, true))
                    .end_object();
            }
            json.end_array();
        }
        json.end_object();
        say(&json.text());
        return code;
    }

    for e in &ecus {
        say(&format!(
            "{} ({}/{}): {}\n",
            e.definition.name,
            id_text(&e.definition, false),
            id_text(&e.definition, true),
            if e.present {
                "present"
            } else if e.refused_by_adapter {
                "could not be asked"
            } else {
                "no answer"
            }
        ));
        if !e.present {
            continue;
        }
        let i = &e.info;
        if !i.system_name.is_empty() {
            say(&format!("  System    {}\n", i.system_name));
        }
        if !i.part_number.is_empty() {
            say(&format!("  Part no.  {}\n", i.part_number));
        }
        if !i.software_version.is_empty() {
            say(&format!("  Software  {}\n", i.software_version));
        }
        if !i.hardware_version.is_empty() {
            say(&format!("  Hardware  {}\n", i.hardware_version));
        }
        if !i.serial.is_empty() {
            say(&format!("  Serial    {}\n", i.serial));
        }
        if !i.vin.is_empty() {
            say(&format!("  VIN       {}\n", i.vin));
        }
        if e.dtcs_read && e.dtcs.is_empty() {
            say("  No fault codes stored.\n");
        } else if !e.dtcs.is_empty() {
            say(&format!("  {}\n", DtcCounts::of(&e.dtcs).text()));
        }
        for d in &e.dtcs {
            say(&format!("  {}", d.code));
            if !d.failure_text.is_empty() {
                say(&format!("-{:02X} ({})", d.failure_type, d.failure_text));
            }
            say(&format!(" [{}]\n      {}\n", dtc_status_text(d), d.text));
            let unit = FaultUnit {
                kind: e.definition.kind,
                ..FaultUnit::default()
            };
            let code = full_code(&d.code, d.failure_type);
            if let Some(line) = could_be(&code, family, unit, usize::MAX) {
                say(&format!("      {line}\n"));
            }
        }
        if !e.note.is_empty() {
            say(&format!("  Note: {}\n", e.note));
        }
    }
    say(&format!(
        "\n{} of {} control units answered, {} s.\n",
        found,
        ecus.len(),
        fixed(seconds, 1)
    ));
    if all.total > 0 {
        say(&format!("All units: {}.\n", all.text()));
    }
    let unread: Vec<&str> = ecus
        .iter()
        .filter(|e| e.present && !e.dtcs_read)
        .map(|e| e.definition.name.as_str())
        .collect();
    if !unread.is_empty() {
        say(&format!(
            "Fault memory not read: {}. They can still have faults.\n",
            unread.join(", ")
        ));
    }
    if let Some(last) = not_asked.last() {
        say(&format!(
            "{} units could not be asked: {}\n",
            not_asked.len(),
            last.note
        ));
    }
    for d in left_out {
        say(&format!(
            "Not asked: {} ({}/{}), it can set off the alarm. Its faults are missing here; --ids {} asks it.\n",
            d.name,
            id_text(d, false),
            id_text(d, true),
            id_text(d, false)
        ));
    }
    code
}

/// What to ask a car with this VIN (empty when it could not be read): the list
/// of its brand, else the demo list, and the units left out of it because they
/// can set off the alarm.
struct DefaultScan {
    /// Whose list and code texts fit, empty for a car another maker builds.
    family: String,
    /// The family of the badge, for what can set off the alarm.
    badge: String,
    /// The list is the one of the brand.
    by_brand: bool,
    list: Vec<EcuDefinition>,
    left_out: Vec<EcuDefinition>,
}

fn default_scan(vin: &str) -> DefaultScan {
    let info = decode_vin(vin, 0);
    let badge = brand_family(brand_for_codes(&info.brand, &info.brand_candidates));
    let car = catalog::match_vin(&info).generation;
    let built_by_another = car.is_some_and(|g| catalog::code_brand(g).is_empty());
    let family = if built_by_another {
        String::new()
    } else {
        badge.clone()
    };
    let mut list = ecu_definitions(&family);
    let by_brand = !list.is_empty();
    if let Some(g) = car {
        // By the badge: these were read on this very model, whoever built it.
        list.append(&mut units_of_model(&badge, g.brand, g.model, g.generation));
    }
    // Of some brands only a few units are known: ask the usual ones too.
    if !by_brand || is_partial_list(&family) {
        for def in default_uds_list() {
            if !list.iter().any(|d| d.request == def.request) {
                list.push(def);
            }
        }
    }
    let left_out = leave_out_alarm_units(&mut list, &badge);
    mark_gm_fault_lists(&mut list, vin, family == "GM");
    DefaultScan {
        family,
        badge,
        by_brand,
        list,
        left_out,
    }
}

/// The VIN that picks the address list: the one the car gives over OBD,
/// else the one it sent with the network search (BMW ENET). An electric BMW
/// may have no unit that answers OBD at all.
fn scan_vin(obd_vin: String, network_vin: &str) -> String {
    if obd_vin.is_empty() {
        network_vin.to_string()
    } else {
        obd_vin
    }
}

/// `network_vin` is what the car said on the network search, empty
/// otherwise.
pub(crate) fn uds(
    elm: &mut Elm327,
    list: Vec<EcuDefinition>,
    as_json: bool,
    network_vin: &str,
) -> i32 {
    // Units named with --ids are asked as given.
    if !list.is_empty() {
        let named = |d: &EcuDefinition| d.extended29;
        return command_uds(elm, &list, &[], &[], &named, "", as_json);
    }
    // Without OBD there is no point asking it for the VIN.
    let obd_vin = if elm.without_obd() {
        String::new()
    } else {
        Obd2::new(elm).read_vin()
    };
    let mut scan = default_scan(&scan_vin(obd_vin, network_vin));
    let heard = units_heard(elm);
    let there = |d: &EcuDefinition| heard.iter().any(|h| h.request == d.request);
    for unit in heard.clone() {
        let known = |d: &EcuDefinition| d.request == unit.request;
        if !scan.list.iter().any(known) && !scan.left_out.iter().any(known) {
            scan.list.push(unit);
        }
    }
    // Over ENET the units that are there say so to one functional request:
    // the ones the list does not know are asked too.
    let mut found = Vec::new();
    if scan.family == "BMW" && elm.network_car() {
        found = bmw_survey(elm);
        let added = add_surveyed(&mut scan.list, &scan.left_out, &found);
        if !as_json && !found.is_empty() {
            say(&format!(
                "{} units answer the functional address DF, {} of them are not in the list\n",
                found.len(),
                added
            ));
        }
    }
    if scan.by_brand && !as_json {
        say(&format!(
            "Address list {} (from the VIN)\n",
            brand_family_label(&scan.family)
        ));
    }
    say_alarm_notice(&scan.badge);
    command_uds(
        elm,
        &scan.list,
        &scan.left_out,
        &found,
        &there,
        &scan.family,
        as_json,
    )
}

/// The scan names each code with its SAE meaning. With the brand known from
/// the VIN, the manufacturer's codes get the meaning of its family instead,
/// and one without a meaning names the unit that reported it.
fn with_brand_texts(ecus: &mut [UdsEcu], family: &str) {
    if family.is_empty() {
        return;
    }
    for ecu in ecus {
        let unit = FaultUnit {
            kind: ecu.definition.kind,
            ..FaultUnit::default()
        };
        for d in &mut ecu.dtcs {
            d.text = lookup_fault(&d.code, family, unit).text;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An MG is scanned without its body control unit, which is named
    /// instead; --ids still asks it. Nothing changes for any other car.
    #[test]
    fn the_body_unit_of_an_mg_is_only_asked_by_its_id() {
        let mg = default_scan("LSJW74U95MZ123456");
        assert_eq!(mg.family, "MG");
        assert!(mg.by_brand);
        assert!(!mg.list.iter().any(|d| d.request == 0x740));
        assert_eq!(mg.list.len() + 1, ecu_definitions("MG").len());
        assert_eq!(mg.left_out.len(), 1);
        assert_eq!(mg.left_out[0].request, 0x740);
        let picked = parse_uds_ids("740").unwrap();
        assert_eq!((picked[0].request, picked[0].response), (0x740, 0x748));

        // Read on this Rogue only: asked there, not at another Nissan.
        let aptiv = |vin: &str| default_scan(vin).list.iter().any(|d| d.request == 0x73D);
        assert!(aptiv("5N1AT3AB0NC000001"));
        assert!(!aptiv("5N1AT2MT0GC000001"));
        // The same with the Renault 5 and a Clio.
        let sounder = |vin: &str| default_scan(vin).list.iter().any(|d| d.request == 0x73F);
        assert!(sounder("VYSP0100000000001"));
        assert!(!sounder("VF1RFA00012345678"));

        let golf = default_scan("WVWZZZ1KZ6W000001");
        assert_eq!(golf.family, "VAG");
        // Only the addresses: the names follow the language, which other
        // tests in this binary switch at the same time.
        assert_eq!(addresses(&golf.list), addresses(&ecu_definitions("VAG")));
        assert!(golf.left_out.is_empty());
        // VF1 stands for Renault, Dacia and Alpine, which share one list.
        let renault = default_scan("VF1RFA00012345678");
        assert_eq!(renault.family, "RENAULT");
        assert!(renault.by_brand);
        let unknown = default_scan("");
        assert!(!unknown.by_brand && unknown.left_out.is_empty());
        assert_eq!(addresses(&unknown.list), addresses(&default_uds_list()));
    }

    /// Polestar, and LYV, which stands for a Volvo or a Polestar built in
    /// China: both are asked the Volvo list, not the six usual units.
    #[test]
    fn a_polestar_and_a_volvo_from_china_get_the_volvo_list() {
        for start in ["LPS", "YSM", "YSR", "7SY", "LYV"] {
            let scan = default_scan(&format!("{start}ED3KL5PL000001"));
            assert_eq!(scan.family, "VOLVO", "{start}");
            assert!(scan.by_brand, "{start}");
            assert_eq!(
                addresses(&scan.list),
                addresses(&ecu_definitions("VOLVO")),
                "{start}"
            );
        }
    }

    /// P1127 is a throttle actuator fault at Toyota and a fuel trim limit at
    /// VAG: the scan's text follows the brand of the VIN, not VAG's tables.
    #[test]
    fn scanned_codes_get_the_meaning_of_the_brand() {
        caruspex_i18n::with_language(caruspex_i18n::Language::English, || {
            let dtc = |code: &str| UdsDtc {
                code: code.into(),
                text: lookup_fault(code, "", FaultUnit::default()).text,
                ..UdsDtc::default()
            };
            let mut ecus = vec![UdsEcu {
                dtcs: vec![dtc("P1127"), dtc("P0301")],
                ..UdsEcu::default()
            }];
            with_brand_texts(&mut ecus, "TOYOTA");
            assert!(
                ecus[0].dtcs[0].text.contains("ETCS"),
                "{}",
                ecus[0].dtcs[0].text
            );
            assert_eq!(
                ecus[0].dtcs[1].text,
                lookup_fault("P0301", "", FaultUnit::default()).text
            );
            with_brand_texts(&mut ecus, "VAG");
            assert!(
                ecus[0].dtcs[0].text.contains("trim"),
                "{}",
                ecus[0].dtcs[0].text
            );
        });
        // 3GC stands for Chevrolet, GMC, Buick and Cadillac: one family.
        assert_eq!(default_scan("3GCZD5ST0LF000001").family, "GM");
    }

    /// BMW builds the GR Supra: the usual addresses, and the units that were
    /// read on this model.
    #[test]
    fn a_gr_supra_is_asked_for_the_units_read_on_it() {
        let scan = default_scan("WZ1DB4C00LW020001");
        assert!(scan.family.is_empty() && !scan.by_brand);
        let supra = scan.list.iter().filter(|d| d.request == 0x6F1).count();
        assert_eq!(supra, 5);
        assert!(scan.list.iter().any(|d| d.request == 0x7E0));
    }

    /// Only plain hex digits: a sign or a space used to slip through, so
    /// "b-1" asked unit FF.
    #[test]
    fn ids_are_plain_hex_digits() {
        let ids = parse_uds_ids("760,0x737,b12,18DA28F1,1FFFFFFF").unwrap();
        let requests: Vec<u32> = ids.iter().map(|d| d.request).collect();
        assert_eq!(requests, [0x760, 0x737, 0x6F1, 0x18DA28F1, 0x1FFF_FFFF]);
        assert_eq!(ids[2].extended_address, 0x12);
        let toyota = &parse_uds_ids("2A750").unwrap()[0];
        assert_eq!((toyota.request, toyota.response), (0x750, 0x758));
        assert_eq!(toyota.extended_address, 0x2A);
        assert_eq!(id_text(toyota, true), "2A758");
        for bad in [
            "b-1", "b+1", "b 1", "+760", "-760", " 760", "0x-7", "20000000", "FFFFFFFF",
        ] {
            assert!(parse_uds_ids(bad).is_err(), "{bad}");
        }
    }

    fn addresses(list: &[EcuDefinition]) -> Vec<(u32, u32)> {
        list.iter().map(|d| (d.request, d.response)).collect()
    }

    /// Issue 117: a BMW i4 over ENET answers no OBD, so the VIN of the
    /// network search picks the BMW list.
    #[test]
    fn the_vin_of_the_network_search_picks_the_list_when_obd_has_none() {
        let i4 = "WBY31AW06NFM12345";
        assert_eq!(scan_vin(String::new(), i4), i4);
        assert_eq!(
            scan_vin("WBA4J1C50KBM12345".into(), i4),
            "WBA4J1C50KBM12345"
        );
        let scan = default_scan(&scan_vin(String::new(), i4));
        assert_eq!(scan.family, "BMW");
        assert!(scan.by_brand);
        assert!(scan.list.iter().all(|d| d.request == 0x6F1));
    }

    /// Issue 117: the units that answer the functional address and are not
    /// in the list are asked too, named only where the list knows them.
    #[test]
    fn surveyed_units_join_the_list_once() {
        let mut list = ecu_definitions("BMW");
        let before = list.len();
        let known = list[0].extended_address as u8;
        let added = add_surveyed(&mut list, &[], &[known, 0x22, 0x22, 0x77]);
        assert_eq!(added, 2);
        assert_eq!(list.len(), before + 2);
        let new = &list[before];
        assert_eq!(
            (new.request, new.response, new.extended_address),
            (0x6F1, 0x622, 0x22)
        );
        assert!(new.name.contains("name unknown"), "{}", new.name);
        // Not twice, and not a unit that was left out on purpose.
        let left_out = vec![bmw_unit(0x30)];
        assert_eq!(add_surveyed(&mut list, &left_out, &[0x22, 0x30]), 0);
        // A unit that is only named (from the i4 of issue 117) joins with
        // its name and its kind.
        assert_eq!(add_surveyed(&mut list, &[], &[0x01, 0x21]), 1);
        assert_eq!(list[list.len() - 1].name, "MRR (i4)");
        // The airbag unit is in the list of every BMW.
        let airbag = list.iter().find(|d| d.response == 0x601).expect("asked");
        assert_eq!(airbag.kind, EcuKind::Airbag);
        assert!(airbag.name.contains("ACSM"), "{}", airbag.name);
    }

    /// Issue 117: "1273 DTC" said nothing; failing, confirmed, pending and
    /// the old entries are counted apart.
    #[test]
    fn fault_codes_are_counted_by_their_status() {
        let dtc = |status: u8| UdsDtc {
            status,
            test_failed: status & 0x01 != 0,
            pending: status & 0x04 != 0,
            confirmed: status & 0x08 != 0,
            warning_lamp: status & 0x80 != 0,
            ..UdsDtc::default()
        };
        // From the i4: 0x50 and 0x20 are old entries, 0x2F failing now.
        let list = [
            dtc(0x2F),
            dtc(0x0C),
            dtc(0x08),
            dtc(0x80),
            dtc(0x50),
            dtc(0x20),
        ];
        let c = DtcCounts::of(&list);
        assert_eq!(
            c,
            DtcCounts {
                total: 6,
                failing_now: 1,
                confirmed: 3,
                pending: 2,
                warning_lamp: 1,
                history: 3,
            }
        );
        let mut all = DtcCounts::default();
        all.add(&c);
        all.add(&c);
        assert_eq!((all.total, all.history), (12, 6));
        assert!(
            c.text()
                .starts_with("6 code(s): 1 failing now, 3 confirmed")
        );
    }
}
