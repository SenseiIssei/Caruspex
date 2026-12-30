//! Custom values from a PID pack or a Torque CSV, and the OBDb packs.

use caruspex_data::dtc::brand_family;
use caruspex_data::ecu_addresses::{EcuDefinition, alarm_units};
use caruspex_link::Elm327;
use caruspex_link::timing::now_ms;
use caruspex_record::{
    CustomPid, CustomPidReader, CustomReading, ExtendedSessions, JsonWriter, USER_KEY_BASE,
    ambiguities, obdb_search, obdb_stats, pack_brand, pack_names, pack_pids, pack_title,
    parse_torque_csv, single_unit,
};

use super::fixed;
use crate::out::{ljust, rjust, say};

/// Values, title and import warnings for `custom`.
pub(crate) type CustomValues = (Vec<CustomPid>, String, Vec<String>);

/// The values for `custom`: a built-in pack or a Torque CSV file, with the
/// title and the import warnings. Done before connecting, so a typo costs no
/// adapter time. The error comes with the warnings collected so far.
pub(crate) fn load_custom_pids(
    pack: &str,
    csv_path: &str,
    demo: bool,
) -> Result<CustomValues, (String, Vec<String>)> {
    let pack_list = || {
        let mut names = String::new();
        for n in pack_names() {
            names.push_str(&format!("\n  {}  ({})", n, pack_title(n)));
        }
        names.push_str(
            "\nAnd the packs from OBDb (CC BY-SA 4.0): --pack \"obdb:MAKE MODEL YEAR\" lists them.",
        );
        names
    };
    if !csv_path.is_empty() {
        let Ok(bytes) = std::fs::read(csv_path) else {
            return Err((format!("Cannot open {csv_path}"), Vec::new()));
        };
        let (pids, warnings) = parse_torque_csv(&String::from_utf8_lossy(&bytes), USER_KEY_BASE);
        if pids.is_empty() {
            return Err((format!("No usable values in {csv_path}"), warnings));
        }
        return Ok((pids, csv_path.to_string(), warnings));
    }
    let mut name = pack.to_string();
    if name.is_empty() {
        if !demo {
            return Err((
                format!(
                    "Give --pack NAME or --csv FILE. Built-in packs:{}",
                    pack_list()
                ),
                Vec::new(),
            ));
        }
        name = "caruspex-demo".to_string();
    }
    let pids = pack_pids(&name);
    if pids.is_empty() {
        return Err((
            format!("Unknown pack: {name}. Built-in packs:{}", pack_list()),
            Vec::new(),
        ));
    }
    let title = pack_title(&name);
    Ok((pids, title, Vec::new()))
}

/// Takes the values out that ask a unit which can set off the alarm of the
/// car the pack is for, unless `ids` (from --ids) names that unit, and says
/// the notice about it once. Returns the units and how many values they had.
/// A CSV file names no car, it is read as it is.
pub(crate) fn leave_out_alarm_values(
    pids: &mut Vec<CustomPid>,
    pack: &str,
    ids: &[EcuDefinition],
) -> Vec<(EcuDefinition, usize)> {
    let family = brand_family(&pack_brand(pack));
    super::say_alarm_notice(&family);
    let mut left_out = Vec::new();
    for unit in alarm_units(&family) {
        if ids.iter().any(|d| d.request == unit.request) {
            continue;
        }
        let before = pids.len();
        pids.retain(|p| !p.asks_one_of(std::slice::from_ref(&unit)));
        if pids.len() < before {
            left_out.push((unit, before - pids.len()));
        }
    }
    left_out
}

/// The query of `--pack obdb:QUERY` (or `--pack obdb` for all), None for any
/// other pack name.
pub(crate) fn obdb_query(pack: &str) -> Option<&str> {
    if pack.eq_ignore_ascii_case("obdb") {
        return Some("");
    }
    pack.strip_prefix("obdb:")
}

/// Lists the OBDb packs whose make, model or years fit the query. 0 when
/// something was found.
pub(crate) fn list_obdb_packs(query: &str, as_json: bool) -> i32 {
    let hits = obdb_search(query);
    let stats = obdb_stats();
    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object()
            .field("query", query)
            .field("source", "OBDb, github.com/OBDb, CC BY-SA 4.0")
            .key("packs")
            .begin_array();
        for p in &hits {
            json.begin_object()
                .field("id", &p.id)
                .field("title", &p.title())
                .field("repository", &p.repo)
                .field("yearFrom", &p.year_from)
                .field("yearTo", &p.year_to)
                .field("values", &(p.values as i32))
                .field("recorded", &p.recorded)
                .end_object();
        }
        json.end_array().end_object();
        say(&json.text());
    } else {
        say(&format!(
            "OBDb packs (github.com/OBDb, CC BY-SA 4.0): {} of {} for \"{query}\"\n",
            hits.len(),
            stats.packs
        ));
        for p in &hits {
            say(&format!(
                "  {}  ({}, {} values)\n",
                p.id,
                p.title(),
                p.values
            ));
            if !p.recorded {
                say(&format!("      {}\n", p.unconfirmed_note()));
            }
        }
        if !hits.is_empty() {
            say("Read one with --pack ID.\n");
        }
    }
    if hits.is_empty() { 1 } else { 0 }
}

/// The references in the equations that fit several values, one line each.
pub(crate) fn unclear_references(pids: &[CustomPid]) -> Vec<String> {
    let mut out = Vec::new();
    for pid in pids {
        for a in ambiguities(&pid.equation, pids) {
            let others: Vec<String> = a
                .others
                .iter()
                .map(|&i| format!("\"{}\"", pids[i].name))
                .collect();
            out.push(format!(
                "{}: {} fits several values. It reads \"{}\", not {}.",
                pid.name,
                a.reference,
                pids[a.used].name,
                others.join(", ")
            ));
        }
    }
    out
}

/// Up to three decimals, without trailing zeros: 36.5, 3.6, 5614.8, 12.
fn value_text(v: f64) -> String {
    let mut s = format!("{v:.3}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" { "0".to_string() } else { s }
}

/// Reads the values. Some units answer nothing for five seconds after a
/// request to all units, and connecting sends one (issue 427): when values
/// that ask one unit alone got no answer, one second try follows that time.
fn read_values(
    elm: &mut Elm327,
    pids: &[CustomPid],
    sessions: &mut ExtendedSessions,
) -> Vec<CustomReading> {
    let mut readings = CustomPidReader::new(elm).read_all_with(pids, Some(sessions));
    let unheard =
        |p: &CustomPid, r: &CustomReading| !r.ok && !r.answered && single_unit(p).is_some();
    let quiet: Vec<CustomPid> = pids
        .iter()
        .zip(&readings)
        .filter(|(p, r)| unheard(p, r))
        .map(|(p, _)| p.clone())
        .collect();
    if quiet.is_empty() || !elm.wait_for_quiet_units(&|| false) {
        return readings;
    }
    let mut again = CustomPidReader::new(elm)
        .read_all_with(&quiet, Some(sessions))
        .into_iter();
    for (p, r) in pids.iter().zip(&mut readings) {
        if unheard(p, r)
            && let Some(second) = again.next()
            && (second.ok || second.answered)
        {
            *r = second;
        }
    }
    readings
}

pub(crate) fn custom(
    elm: &mut Elm327,
    pids: &[CustomPid],
    title: &str,
    warnings: &[String],
    left_out: &[(EcuDefinition, usize)],
    as_json: bool,
) -> i32 {
    let started = now_ms();
    // Values that need the extended session (the BMW battery values) get
    // it for their unit, through the allow list of read-only requests, and
    // the units go back to the default session afterwards.
    let mut sessions = ExtendedSessions::new();
    let readings = read_values(elm, pids, &mut sessions);
    sessions.leave_all(elm);
    let seconds = (now_ms() - started) as f64 / 1000.0;
    let good = readings.iter().filter(|r| r.ok).count() as i32;

    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object()
            .field("title", title)
            .field("seconds", &seconds)
            .field("read", &good)
            .field("failed", &(readings.len() as i32 - good))
            .string_list("importErrors", warnings)
            .string_list("unclearReferences", &unclear_references(pids))
            .key("values")
            .begin_array();
        for (p, r) in pids.iter().zip(&readings) {
            json.begin_object()
                .field("name", &p.name)
                .field("shortName", &p.short_name)
                .field("key", &p.key)
                .field("request", &p.request)
                .field("header", &p.header)
                .field("response", &r.value.ecu_source)
                .field("ok", &r.ok);
            json.key("value");
            if r.ok {
                json.value(&r.value.value);
            } else {
                json.null();
            }
            json.field("noValue", &r.no_value)
                .field("unit", &p.unit)
                .field("error", &r.error)
                .field("source", &p.source)
                .end_object();
        }
        json.end_array();
        if !left_out.is_empty() {
            json.key("leftOut").begin_array();
            for (unit, values) in left_out {
                json.begin_object()
                    .field("name", &unit.name)
                    .field("request", &format!("{:03X}", unit.request))
                    .field("values", &(*values as i32))
                    .end_object();
            }
            json.end_array();
        }
        json.end_object();
        say(&json.text());
    } else {
        for w in warnings {
            say(&format!("Skipped: {w}\n"));
        }
        say(&format!("{title}\n"));
        for (p, r) in pids.iter().zip(&readings) {
            if r.ok {
                say(&format!(
                    "  {} {} {}\n",
                    ljust(&p.name, 48),
                    rjust(&value_text(r.value.value), 12),
                    p.unit
                ));
            } else {
                say(&format!(
                    "  {} {} ({})\n",
                    ljust(&p.name, 48),
                    rjust("-", 12),
                    r.error
                ));
            }
        }
        say(&format!(
            "\n{} of {} values read, {} s.\n",
            good,
            readings.len(),
            fixed(seconds, 1)
        ));
        for (unit, values) in left_out {
            say(&format!(
                "Not read: {values} values of {} ({:03X}), it can set off the alarm; --ids {:03X} reads them too.\n",
                unit.name, unit.request, unit.request
            ));
        }
    }
    if good > 0 { 0 } else { 4 }
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    use caruspex_link::Transport;
    use caruspex_link::timing::{sleep_ms, use_virtual_clock, virtual_now_us};

    use super::*;

    /// The simulated clock for `Elm327::since_broadcast`.
    fn simulated_now() -> Instant {
        static START: OnceLock<Instant> = OnceLock::new();
        *START.get_or_init(Instant::now) + Duration::from_micros(virtual_now_us().unwrap_or(0))
    }

    /// A Fiat Doblo as measured in issue 427: its engine ignores questions of
    /// its own for up to 5.6 s after a request to all units.
    #[derive(Default)]
    struct Doblo {
        header: String,
        answer: Vec<u8>,
        all_asked: Option<u64>,
    }

    impl Transport for Doblo {
        fn write(&mut self, data: &[u8]) -> bool {
            let now = virtual_now_us().unwrap_or(0);
            let line = String::from_utf8_lossy(data).trim().to_string();
            let answer = if let Some(header) = line.strip_prefix("ATSH") {
                self.header = header.to_string();
                "OK"
            } else if line.starts_with("AT") {
                match line.as_str() {
                    "ATZ" | "ATI" => "ELM327 v2.3",
                    "ATDPN" => "7",
                    _ => "OK",
                }
            } else if self.header == "DA10F1" {
                let quiet = self.all_asked.is_some_and(|at| now < at + 5_200_000);
                match line.get(..6) {
                    Some("2218E4") if !quiet => "6218E40064",
                    _ => "NO DATA",
                }
            } else {
                self.all_asked = Some(now);
                "4100983B0011"
            };
            if answer == "NO DATA" {
                sleep_ms(200);
            }
            self.answer = format!("{answer}\r\r>").into_bytes();
            true
        }
        fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
            std::mem::take(&mut self.answer)
        }
        fn flush_input(&mut self) {}
        fn name(&self) -> String {
            "doblo".into()
        }
    }

    #[test]
    fn values_of_an_engine_that_is_quiet_after_connecting_are_read() {
        use_virtual_clock(true);
        let mut elm = Elm327::new();
        elm.set_clock(simulated_now);
        elm.connect(Box::new(Doblo::default()), "7")
            .expect("connects");
        let pids: Vec<CustomPid> = pack_pids("fiat-doblo-diesel")
            .into_iter()
            .filter(|p| p.request == "2218E4")
            .collect();
        assert_eq!(pids.len(), 1);
        let readings = read_values(&mut elm, &pids, &mut ExtendedSessions::new());
        let took = virtual_now_us().unwrap();
        use_virtual_clock(false);
        assert!(readings[0].ok, "{}", readings[0].error);
        assert!(took < 7_000_000, "{took}");
    }
}
