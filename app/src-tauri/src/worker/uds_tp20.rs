// VW, Audi, Seat and Skoda of about 2004 to 2012: the units that answer over
// TP 2.0 and not over UDS, as part of the search over all control units. The
// adapter of the connection is borrowed for raw CAN frames, so an ELM327 or
// an OBDLink is enough.
use caruspex_data::ecu_addresses::EcuKind;
use caruspex_net::elm_can::lend_for_raw_can;
use caruspex_net::{CanLink, Tp20};
use caruspex_protocols::kwp1281::{ecu_name, known_ecus};
use caruspex_protocols::{Ecu, Kwp1281Fault, VagDiagnosis, VagTp20};
use caruspex_vehicles::vin::decode_vin;
use serde_json::json;

use super::Worker;
use crate::rows::*;

/// How a unit of this search is told apart from those of UDS. Nothing is
/// cleared there: the unit is not among the found ones.
const BUS: &str = "tp20";
/// The channel setup goes to this id, the answer comes on it plus the
/// address of the unit.
const SETUP_ID: u32 = 0x200;

fn kind_of(ecu: Ecu) -> EcuKind {
    match ecu.address() {
        0x01 => EcuKind::Engine,
        0x02 => EcuKind::Gearbox,
        0x03 => EcuKind::Brakes,
        0x08 => EcuKind::Climate,
        0x09 | 0x46 => EcuKind::Body,
        0x15 => EcuKind::Airbag,
        0x16 => EcuKind::Steering,
        0x17 => EcuKind::Instruments,
        0x19 => EcuKind::Gateway,
        0x56 => EcuKind::Infotainment,
        _ => EcuKind::Other,
    }
}

/// "P0299 - Turbocharger ..." is code and text, everything else keeps the
/// number of VAG.
fn code_and_text(fault: &Kwp1281Fault) -> (String, String) {
    if let Some((code, text)) = fault.text.split_once(" - ")
        && code.len() == 5
        && code.starts_with(['P', 'C', 'B', 'U'])
        && code[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return (code.to_string(), text.to_string());
    }
    (format!("{:05}", fault.code), fault.text.clone())
}

/// A unit may keep the same code twice (an Audi A4 B7 has P3101 with two
/// states): one entry, failing now if either of them is.
fn fault_rows(faults: &[Kwp1281Fault]) -> Vec<UdsDtcRow> {
    let mut rows: Vec<UdsDtcRow> = Vec::new();
    for fault in faults {
        let (code, text) = code_and_text(fault);
        if let Some(row) = rows.iter_mut().find(|r| r.code == code) {
            row.test_failed |= !fault.sporadic;
            continue;
        }
        rows.push(UdsDtcRow {
            code,
            failure_text: String::new(),
            text,
            test_failed: !fault.sporadic,
            pending: false,
            confirmed: true,
            warning_lamp: false,
        });
    }
    rows
}

/// "03G906016KN 9748 R4 2,0L EDC 000SG": part number, software, name.
fn identification(line: &str) -> (String, String, String) {
    let mut words = line.split_whitespace();
    let part = words.next().unwrap_or_default();
    if part.len() < 9 || !part.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return (String::new(), String::new(), line.trim().to_string());
    }
    let mut rest: Vec<&str> = words.collect();
    let software = match rest.first() {
        Some(word) if word.len() == 4 && word.bytes().all(|b| b.is_ascii_digit()) => rest.remove(0),
        _ => "",
    };
    (part.to_string(), software.to_string(), rest.join(" "))
}

/// What Bosch and Volkswagen call the engine control of a diesel. The unit
/// of an Audi A4 B7 2.0 TDI says over OBD that its engine has spark ignition.
fn is_diesel(name: &str) -> bool {
    name.split_whitespace()
        .any(|word| ["EDC", "TDI", "SDI"].iter().any(|d| word.starts_with(d)))
}

fn row_of(ecu: Ecu, unit: &mut dyn VagDiagnosis) -> UdsEcuRow {
    let (part_number, software_version, system_name) =
        identification(&unit.identification().join(" "));
    let faults = unit.read_faults();
    UdsEcuRow {
        request: SETUP_ID,
        response: SETUP_ID + u32::from(ecu.address()),
        extended29: false,
        kind: kind_of(ecu) as i32,
        name: ecu_name(ecu).to_string(),
        present: true,
        dtcs_read: faults.is_ok(),
        part_number,
        software_version,
        hardware_version: String::new(),
        system_name,
        serial: String::new(),
        dtcs: faults.as_deref().map(fault_rows).unwrap_or_default(),
        note: faults.err().unwrap_or_default(),
        bus: BUS.to_string(),
    }
}

impl Worker {
    /// Whether the connected car is one whose units may speak TP 2.0, and
    /// the way to it carries raw frames.
    pub(super) fn may_speak_tp20(&self, family: &str) -> bool {
        let own = self.car_family.as_deref().filter(|f| !f.is_empty());
        let year = decode_vin(&self.car_vin, 0).model_year;
        // A replay only knows what was recorded, the demo car has no such unit.
        let real = self
            .elm
            .transport()
            .is_some_and(|t| t.count_hint_allowed() && !t.is_demo_car());
        own.unwrap_or(family) == "VAG"
            && !self.built_by_another
            && (year == 0 || (2004..=2012).contains(&year))
            && self.elm.protocol_id() == '6'
            && real
            && !self.elm.network_car()
            && !self.elm.listen_only()
    }

    /// Asks the known units over TP 2.0. `asked` addresses of the search
    /// before count on in the progress. Returns how many answered and how
    /// many of them keep faults.
    pub(super) fn scan_tp20(&mut self, asked: usize) -> (usize, usize) {
        if let Some(shared) = self.can_link.clone() {
            return self.ask_tp20(Box::new(shared), asked);
        }
        let mut found = (0, 0);
        let Some(port) = self.elm.lend_transport() else {
            return found;
        };
        let back = lend_for_raw_can(port, None, |link| match link {
            Ok(link) => found = self.ask_tp20(Box::new(link), asked),
            Err(error) => self.log(error),
        });
        let again = back.map_or(Err(String::new()), |port| self.elm.take_up_again(port));
        if let Err(error) = again {
            self.lose_link(&error);
        }
        found
    }

    fn ask_tp20(&mut self, link: Box<dyn CanLink>, asked: usize) -> (usize, usize) {
        let mut units = VagTp20::new(Tp20::new(link), None);
        let list = known_ecus().iter().copied().chain([Ecu::Gateway]);
        let total = asked + list.clone().count();
        let (mut present, mut with_faults) = (0, 0);
        for (i, ecu) in list.enumerate() {
            if self.cancelled() || units.lost() {
                break;
            }
            self.emit(
                "uds_scan_progress",
                json!({
                    "name": ecu_name(ecu),
                    "index": asked + i,
                    "total": total,
                    "request": SETUP_ID,
                    "kind": kind_of(ecu) as i32,
                }),
            );
            if units.connect(ecu).is_err() {
                continue;
            }
            let row = row_of(ecu, &mut units);
            if ecu == Ecu::Engine {
                self.diesel_unit = is_diesel(&row.system_name);
            }
            units.disconnect();
            present += 1;
            with_faults += usize::from(!row.dtcs.is_empty());
            self.emit("uds_ecu_result", json!({ "row": row }));
        }
        (present, with_faults)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fault(code: i32, text: &str, sporadic: bool) -> Kwp1281Fault {
        Kwp1281Fault {
            code,
            status: 0,
            text: text.to_string(),
            sporadic,
        }
    }

    #[test]
    fn a_code_that_is_there_twice_is_one_entry() {
        let rows = fault_rows(&[
            fault(19557, "P3101 - Text", true),
            fault(532, "Supply voltage", true),
            fault(19557, "P3101 - Text", false),
        ]);
        let codes: Vec<&str> = rows.iter().map(|r| r.code.as_str()).collect();
        assert_eq!(codes, ["P3101", "00532"]);
        assert_eq!(rows[0].text, "Text");
        assert!(rows[0].test_failed && !rows[1].test_failed);
        assert!(rows.iter().all(|r| r.confirmed));
    }

    #[test]
    fn the_identification_is_taken_apart() {
        let (part, software, name) = identification("03G906016KN 9748 R4 2,0L EDC 000SG");
        assert_eq!(part, "03G906016KN");
        assert_eq!(software, "9748");
        assert_eq!(name, "R4 2,0L EDC 000SG");
        assert!(is_diesel(&name) && !is_diesel("2.0l R4/4V TFSI"));
        assert_eq!(identification("Climatronic").2, "Climatronic");
        assert_eq!(identification("").0, "");
    }
}
