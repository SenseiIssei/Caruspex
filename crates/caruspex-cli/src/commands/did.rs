//! `uds --did`: single data identifiers of the named units, read-only
//! (service 22), raw and, with a pack, as values.

use caruspex_data::ecu_addresses::EcuDefinition;
use caruspex_link::Elm327;
use caruspex_protocols::{Uds, UdsRefusal, uds_refusal_text};
use caruspex_record::{CustomPid, JsonWriter, TorqueEquation, pack_pids};

use super::fail;
use crate::out::{ljust, say};

/// How long a unit gets for one identifier.
const DID_TIMEOUT_MS: u64 = 2000;

/// "E54D,2540" -> identifiers.
pub fn parse_dids(text: &str) -> Result<Vec<u16>, String> {
    let mut out = Vec::new();
    for part in text.split(',') {
        let item = part.trim();
        let item = item
            .strip_prefix("0x")
            .or_else(|| item.strip_prefix("0X"))
            .unwrap_or(item);
        // from_str_radix takes a leading '+', which would make "+E54"
        // read as 0E54: four digits and nothing else.
        match u16::from_str_radix(item, 16) {
            Ok(did) if item.len() == 4 && item.bytes().all(|c| c.is_ascii_hexdigit()) => {
                out.push(did)
            }
            _ => return Err(format!("Not a data identifier (four hex digits): {part}")),
        }
    }
    Ok(out)
}

/// What one identifier of one unit gave.
#[derive(Debug, Default)]
struct Read {
    did: u16,
    /// The data after the echoed identifier.
    data: Option<Vec<u8>>,
    error: String,
    /// Read in the extended session.
    extended: bool,
}

/// The values of the pack that come from this answer.
fn values<'a>(pack: &'a [CustomPid], unit: &EcuDefinition, did: u16) -> Vec<&'a CustomPid> {
    let request = format!("22{did:04X}");
    let response = format!("{:03X}", unit.response & 0x7FF);
    pack.iter()
        .filter(|p| p.request == request && p.response == response)
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn refusal(r: &UdsRefusal) -> String {
    match r.nrc {
        Some(nrc) => format!("refused, NRC {nrc:02X} ({})", uds_refusal_text(nrc)),
        None => r.message.clone(),
    }
}

/// One unit: each identifier in the default session first; what is refused
/// there is asked again in the extended session (10 03), which the unit
/// leaves again (10 01) at the end. Only 10 and 22 go out, through the
/// allow list of [`Uds::session_request`].
fn read_unit(uds: &mut Uds, unit: &EcuDefinition, dids: &[u16]) -> Result<Vec<Read>, String> {
    uds.select(unit)?;
    let mut out = Vec::with_capacity(dids.len());
    let mut extended = false;
    for &did in dids {
        let [high, low] = did.to_be_bytes();
        let mut read = Read {
            did,
            ..Read::default()
        };
        let mut answer = uds.session_request(&[0x22, high, low], DID_TIMEOUT_MS);
        if answer.is_err()
            && !extended
            && uds.session_request(&[0x10, 0x03], DID_TIMEOUT_MS).is_ok()
        {
            extended = true;
        }
        if answer.is_err() && extended {
            answer = uds.session_request(&[0x22, high, low], DID_TIMEOUT_MS);
            read.extended = true;
        }
        match answer {
            Ok(data) if data.len() >= 2 && data[0] == high && data[1] == low => {
                read.data = Some(data[2..].to_vec());
            }
            Ok(_) => read.error = "the answer does not match the request".into(),
            Err(r) => read.error = refusal(&r),
        }
        out.push(read);
    }
    if extended {
        let _ = uds.session_request(&[0x10, 0x01], DID_TIMEOUT_MS);
    }
    Ok(out)
}

pub fn uds_did(
    elm: &mut Elm327,
    units: &[EcuDefinition],
    dids: &[u16],
    pack: &str,
    as_json: bool,
) -> i32 {
    if units.is_empty() {
        return fail(
            as_json,
            "--did needs --ids with the units to ask, for example --ids b07",
            1,
        );
    }
    if !elm.is_can() {
        return fail(as_json, "UDS needs a CAN connection.", 3);
    }
    let pack = if pack.is_empty() {
        Vec::new()
    } else {
        pack_pids(pack)
    };
    let mut results = Vec::with_capacity(units.len());
    {
        let mut uds = Uds::with_both_widths(elm);
        for unit in units {
            results.push(read_unit(&mut uds, unit, dids));
        }
        uds.restore_default();
    }

    let id = |unit: &EcuDefinition| {
        format!("{:03X}/{:03X}", unit.request & 0x7FF, unit.response & 0x7FF)
    };
    let value = |p: &CustomPid, data: &[u8]| -> Option<f64> {
        TorqueEquation::new(&p.equation)
            .evaluate(data)
            .ok()
            .filter(|v| v.is_finite() && !p.no_value.covers(*v))
    };
    let mut good = 0;
    if as_json {
        let mut json = JsonWriter::new();
        json.begin_object().key("units").begin_array();
        for (unit, result) in units.iter().zip(&results) {
            json.begin_object()
                .field("name", &unit.name)
                .field("ids", &id(unit));
            match result {
                Err(error) => {
                    json.field("error", error);
                }
                Ok(reads) => {
                    json.key("dids").begin_array();
                    for r in reads {
                        json.begin_object()
                            .field("did", &format!("{:04X}", r.did))
                            .field("ok", &r.data.is_some())
                            .field("extendedSession", &r.extended);
                        if let Some(data) = &r.data {
                            good += 1;
                            json.field("bytes", &hex(data).replace(' ', ""))
                                .key("values")
                                .begin_array();
                            for p in values(&pack, unit, r.did) {
                                json.begin_object().field("name", &p.name).key("value");
                                match value(p, data) {
                                    Some(v) => json.value(&v),
                                    None => json.null(),
                                };
                                json.field("unit", &p.unit).end_object();
                            }
                            json.end_array();
                        } else {
                            json.field("error", &r.error);
                        }
                        json.end_object();
                    }
                    json.end_array();
                }
            }
            json.end_object();
        }
        json.end_array().end_object();
        say(&json.text());
        return if good > 0 { 0 } else { 4 };
    }

    for (unit, result) in units.iter().zip(&results) {
        say(&format!("{} ({}):\n", unit.name, id(unit)));
        let reads = match result {
            Ok(reads) => reads,
            Err(error) => {
                say(&format!("  {error}\n"));
                continue;
            }
        };
        for r in reads {
            let Some(data) = &r.data else {
                say(&format!("  {:04X}  {}\n", r.did, r.error));
                continue;
            };
            good += 1;
            say(&format!(
                "  {:04X}  {}{}\n",
                r.did,
                hex(data),
                if r.extended {
                    "  (extended session)"
                } else {
                    ""
                }
            ));
            for p in values(&pack, unit, r.did) {
                let shown = match value(p, data) {
                    Some(v) => format!("{} {}", super::fixed(v, 3), p.unit),
                    None => "no value".to_string(),
                };
                say(&format!(
                    "        {} {}\n",
                    ljust(&p.name, 40),
                    shown.trim_end()
                ));
            }
        }
    }
    if good > 0 { 0 } else { 4 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_did_is_four_plain_hex_digits() {
        assert_eq!(parse_dids("E54D, 0x2540"), Ok(vec![0xE54D, 0x2540]));
        // A sign is no digit: "+E54" must not read as 0E54.
        for bad in ["+E54", "-E54", "E54", "E54DD", "0x+E54"] {
            assert!(parse_dids(bad).is_err(), "{bad}");
        }
    }
    use caruspex_data::ecu_addresses::ecu_from_ids;
    use caruspex_net::enet::{DiagAnswer, DiagLink, EnetElm, Flavor};
    use caruspex_record::{CustomPidReader, ExtendedSessions};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    fn bytes(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    /// Every request: unit and bytes.
    type Asked = Arc<Mutex<Vec<(u8, Vec<u8>)>>>;

    /// The answers of the i4 G26 in issue 119 (2026-12-13): the SME (07)
    /// gives its values only in the extended session, the KOMBI (60) its
    /// odometer. Every request is kept.
    struct I4 {
        extended: HashMap<u8, bool>,
        asked: Asked,
    }

    fn sme(did: u16) -> Option<&'static str> {
        Some(match did {
            0xE54D => "99C4",
            0xE5C7 => "1C932F0C",
            0xE553 => "0E320E39",
            0xDDC0 => "FFF50095002101",
            0xE545 => "52442344239623F74A454AF34BBE",
            0xAC93 => "030303",
            0xA860 => {
                "998A994B000300FD05A005B7FFFFFE6BFFFFFE69FFFFFE60FFFFFF98000F4240000F4240000F424002F3035C033908120D47"
            }
            0xE554 => concat!(
                "0E360E350E360E350E370E380E390E370E370E370E360E370E350E360E370E350E360E370E350E36",
                "0E350E360E360E360E360E370E360E370E350E360E360E350E330E360E330E330E340E340E340E34",
                "0E370E350E360E350E350E360E360E350E360E350E370E360E360E340E350E340E360E340E360E36",
                "0E360E370E360E360E350E370E360E360E360E360E370E370E350E350E350E340E340E350E320E33",
                "0E330E330E330E330E360E360E360E360E360E350E340E350E360E350E350E350E340E340E340E34",
                "0E340E340E350E350E360E360E390E37FFFFFFFFFFFFFFFF"
            ),
            _ => return None,
        })
    }

    impl DiagLink for I4 {
        fn request(
            &mut self,
            target: u16,
            data: &[u8],
            _timeout_ms: u64,
        ) -> Result<Vec<DiagAnswer>, String> {
            let unit = target as u8;
            self.asked.lock().unwrap().push((unit, data.to_vec()));
            if unit != 0x07 && unit != 0x60 {
                return Err("no answer".into());
            }
            let extended = self.extended.entry(unit).or_default();
            let reply = match data {
                [0x10, 0x03] => {
                    *extended = true;
                    vec![0x50, 0x03, 0x00, 0x32, 0x01, 0xF4]
                }
                [0x10, 0x01] => {
                    *extended = false;
                    vec![0x50, 0x01, 0x00, 0x32, 0x01, 0xF4]
                }
                [0x3E, 0x00] => vec![0x7E, 0x00],
                [0x22, high, low] => {
                    let did = u16::from_be_bytes([*high, *low]);
                    let found = match (unit, did) {
                        (0x60, 0x2540) => Some("00A507"),
                        (0x07, did) if *extended => sme(did),
                        _ => None,
                    };
                    match found {
                        Some(hex) => [vec![0x62, *high, *low], bytes(hex)].concat(),
                        None => vec![0x7F, 0x22, 0x31],
                    }
                }
                [sid, ..] => vec![0x7F, *sid, 0x11],
                [] => return Err("empty".into()),
            };
            Ok(vec![DiagAnswer {
                source: target,
                data: reply,
            }])
        }
    }

    fn connected() -> (Elm327, Asked) {
        let link = I4 {
            extended: HashMap::new(),
            asked: Arc::default(),
        };
        let asked = link.asked.clone();
        let mut elm = Elm327::new();
        elm.connect(
            Box::new(EnetElm::new(Box::new(link), "ENET test", Flavor::Bmw)),
            "6",
        )
        .expect("connected without OBD");
        (elm, asked)
    }

    #[test]
    fn identifiers_are_four_hex_digits() {
        assert_eq!(parse_dids("E54D,0x2540").unwrap(), [0xE54D, 0x2540]);
        assert!(parse_dids("E54").is_err());
        assert!(parse_dids("E54D,XYZW").is_err());
    }

    /// Issue 119: the SME refuses E54D in the default session; it is asked
    /// again in the extended one, which is left at the end. Only 10 and 22
    /// go out.
    #[test]
    fn a_refused_identifier_is_read_in_the_extended_session() {
        let (mut elm, asked) = connected();
        asked.lock().unwrap().clear();
        let sme_unit = ecu_from_ids(0x6F1, 0x607, false, "SME");
        let reads = {
            let mut uds = Uds::with_both_widths(&mut elm);
            let reads = read_unit(&mut uds, &sme_unit, &[0xE54D, 0xE5CE]).unwrap();
            uds.restore_default();
            reads
        };
        assert_eq!(reads[0].data.as_deref(), Some(&[0x99, 0xC4][..]));
        assert!(reads[0].extended);
        assert!(reads[1].data.is_none());
        assert!(reads[1].error.contains("NRC 31"), "{}", reads[1].error);
        let asked = asked.lock().unwrap();
        assert!(asked.iter().all(|(_, d)| matches!(d[0], 0x10 | 0x22)));
        assert_eq!(
            asked.last().unwrap().1,
            [0x10, 0x01],
            "back to the default session"
        );

        let pack = pack_pids("bmw-gen5-i4");
        let voltage = values(&pack, &sme_unit, 0xE54D);
        assert_eq!(voltage.len(), 1);
        let v = TorqueEquation::new(&voltage[0].equation)
            .evaluate(reads[0].data.as_ref().unwrap())
            .unwrap();
        assert!((v - 393.64).abs() < 1e-9);
    }

    /// Issue 119: the whole pack over ENET, as custom reads it, gives what
    /// the car showed.
    #[test]
    fn the_i4_pack_reads_the_measured_values_over_enet() {
        let pack = pack_pids("bmw-gen5-i4");
        assert!(
            pack.iter()
                .all(|p| p.session == 0x03 && p.address_bytes.is_some())
        );
        let (mut elm, _) = connected();
        let mut sessions = ExtendedSessions::new();
        let readings = {
            let mut reader = CustomPidReader::new(&mut elm);
            reader.read_all_with(&pack, Some(&mut sessions))
        };
        sessions.leave_all(&mut elm);
        // By request and equation, which do not depend on the language.
        let row = |short: &str| -> (&str, String) {
            match short {
                "HV voltage" => ("22E54D", "INT16(A:B)/100".into()),
                "Energy stored" => ("22E5C7", "INT16(A:B)/100-50".into()),
                "Usable capacity" => ("22E5C7", "INT16(C:D)/100-50".into()),
                "SoC energy" => (
                    "22E5C7",
                    "(INT16(A:B)/100-50)/(INT16(C:D)/100-50)*100".into(),
                ),
                "SoH min" => ("22E545", "INT16(C:D)/100".into()),
                "SoH avg" => ("22E545", "INT16(E:F)/100".into()),
                "SoH max" => ("22E545", "INT16(G:H)/100".into()),
                "Cell min" => ("22E553", "INT16(A:B)/1000".into()),
                "Cell max" => ("22E553", "INT16(C:D)/1000".into()),
                "Batt T min" => ("22DDC0", "SIGNED16(INT16(A:B))/100".into()),
                "Batt T max" => ("22DDC0", "SIGNED16(INT16(C:D))/100".into()),
                "Batt T avg" => ("22DDC0", "SIGNED16(INT16(E:F))/100".into()),
                "Pyrofuse 1" => ("22AC93", "A".into()),
                "Isolation 3" => ("22A860", "INT32(AK:AL:AM:AN)".into()),
                "Odometer" => ("222540", "INT24(A:B:C)".into()),
                cell => {
                    // "Cell n": bytes 2(n-1) and 2(n-1)+1.
                    let n: usize = cell[5..].parse().unwrap();
                    let letter = |i: usize| -> String {
                        let a = |k: usize| char::from(b'A' + k as u8);
                        if i < 26 {
                            a(i).to_string()
                        } else {
                            format!("{}{}", a(i / 26 - 1), a(i % 26))
                        }
                    };
                    (
                        "22E554",
                        format!(
                            "INT16({}:{})/1000",
                            letter(2 * (n - 1)),
                            letter(2 * (n - 1) + 1)
                        ),
                    )
                }
            }
        };
        let get = |short: &str| -> Option<f64> {
            let (request, equation) = row(short);
            let i = pack
                .iter()
                .position(|p| p.request == request && p.equation.eq_ignore_ascii_case(&equation))
                .unwrap_or_else(|| panic!("{short} not in the pack"));
            readings[i].ok.then_some(readings[i].value.value)
        };
        let near = |short: &str, expected: f64| {
            let v = get(short).unwrap_or_else(|| panic!("{short} not read"));
            assert!((v - expected).abs() < 0.006, "{short}: {v}");
        };
        near("HV voltage", 393.64);
        near("Energy stored", 23.15);
        near("Usable capacity", 70.44);
        near("SoC energy", 32.86);
        near("SoH min", 90.28);
        near("SoH avg", 91.10);
        near("SoH max", 92.07);
        near("Cell min", 3.634);
        near("Cell max", 3.641);
        near("Batt T min", -0.11);
        near("Batt T max", 1.49);
        near("Batt T avg", 0.33);
        near("Pyrofuse 1", 3.0);
        near("Isolation 3", 1_000_000.0);
        near("Odometer", 42_247.0);
        near("Cell 1", 3.638);
        near("Cell 108", 3.639);
        // The four cells the pack does not have answer FFFF: no value.
        assert!(get("Cell 109").is_none());
        assert!(get("Cell 112").is_none());
    }
}
