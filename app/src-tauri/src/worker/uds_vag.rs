// VW, Audi, Seat and Skoda up to about 2012: the units that do not know UDS,
// as part of the search over all control units. Some answer over TP 2.0 on
// CAN, others only on the K-line: an Audi A4 B7 of 2007 has three of the one
// kind and six of the other. The adapter of the connection is borrowed for
// both. TP 2.0 works with an ELM327 as well, the K-line needs an OBDLink.
use std::sync::Arc;

use caruspex_data::ecu_addresses::EcuKind;
use caruspex_link::Transport;
use caruspex_net::elm_can::lend_port;
use caruspex_net::{CanLink, ElmCanLink, StnKLine, Tp20};
use caruspex_protocols::functions::{
    FunctionState, OLDER_VAG_UNTIL, TP20_FROM, UnitAt, UnitFunction, Way, function_state,
};
use caruspex_protocols::kwp1281::{ecu_name, known_ecus};
use caruspex_protocols::{Ecu, KLineLog, Kwp1281Fault, VagDiagnosis, VagKLine, VagTp20};
use caruspex_vehicles::vin::decode_vin;
use serde_json::json;

use super::Worker;
use super::lent::{OlderUnit, Way as LentWay};
use crate::rows::*;

/// How a unit of this search is told apart from those of UDS. Nothing is
/// cleared there: the unit is not among the found ones.
const TP20: &str = "tp20";
pub(super) const K_LINE: &str = "kline";
/// The TP 2.0 channel setup goes to this id, the answer comes on it plus the
/// address of the unit.
const SETUP_ID: u32 = 0x200;

/// Before a unit is woken once more: it has to notice first that the session
/// is over.
pub(super) const REST_MS: u64 = 1500;

/// The rates a unit on the K-line may talk at (`caruspex_protocols`).
const RATES: [u32; 3] = [4800, 9600, 10400];

/// What the search over the older units found.
#[derive(Default)]
pub(super) struct OlderFound {
    pub present: usize,
    pub with_faults: usize,
    /// How many units were asked.
    pub asked: usize,
    /// The engine answered here, over TP 2.0.
    pub engine: bool,
    /// Only the units of earlier searches were asked.
    pub known_only: bool,
}

/// The units of earlier searches on one of the two ways, each with its rate.
/// Only units of the fixed list count, wherever the numbers come from.
pub(super) fn remembered(known: &[KnownUnit], bus: &str) -> Vec<(Ecu, u32)> {
    known
        .iter()
        .filter(|unit| unit.bus == bus)
        .filter_map(|unit| {
            let address = u8::try_from(unit.response.checked_sub(SETUP_ID)?).ok()?;
            let ecu = Ecu::from_address(address);
            let listed = ecu == Ecu::Gateway || known_ecus().contains(&ecu);
            let baud = if RATES.contains(&unit.baud) {
                unit.baud
            } else {
                0
            };
            listed.then_some((ecu, baud))
        })
        .collect()
}

/// How far the search is.
struct Turn {
    index: usize,
    total: usize,
    present: usize,
    with_faults: usize,
    /// The units that answered, by address.
    found: Vec<Ecu>,
}

pub(super) fn kind_of(ecu: Ecu) -> EcuKind {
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
pub(super) fn fault_rows(faults: &[Kwp1281Fault]) -> Vec<UdsDtcRow> {
    let mut rows: Vec<UdsDtcRow> = Vec::new();
    for fault in faults {
        let (code, text) = code_and_text(fault);
        if let Some(row) = rows.iter_mut().find(|r| r.code == code) {
            row.test_failed |= !fault.sporadic;
            continue;
        }
        rows.push(UdsDtcRow {
            code,
            // How the part failed, as a number: there is no text for it.
            failure_text: if fault.detail == 0 {
                String::new()
            } else {
                fault.full_code()
            },
            text,
            test_failed: !fault.sporadic,
            pending: false,
            confirmed: true,
            warning_lamp: false,
        });
    }
    rows
}

/// The clusters whose measuring group 2 starts with the odometer, seen in an
/// Audi A4 B7 (8E0920932K). Other clusters may keep something else there.
const KNOWN_CLUSTER: &str = "8E09209";

fn odometer(unit: &mut dyn VagDiagnosis) -> Option<f64> {
    let first = unit.read_group(2).ok()?.into_iter().next()?;
    (first.valid && first.unit == "km" && first.value > 0.0).then_some(first.value)
}

/// "03G906016KN 9748 R4 2,0L EDC 000SG": part number, software, name.
pub(super) fn identification(line: &str) -> (String, String, String) {
    let mut words = line.split_whitespace();
    let part = words.next().unwrap_or_default();
    // Every part number has digits, "Climatronic" has none.
    if part.len() < 9
        || !part.bytes().all(|b| b.is_ascii_alphanumeric())
        || !part.bytes().any(|b| b.is_ascii_digit())
    {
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

/// The blocks of a KWP1281 unit cut its text wherever 12 characters are over;
/// the one with the coding comes as "Coding 07008 [00 36 C0 18 BF]".
pub(super) fn whole_text(blocks: &[String]) -> String {
    blocks
        .iter()
        .filter(|b| !(b.contains('[') && b.ends_with(']')))
        .map(String::as_str)
        .collect()
}

fn row_of(ecu: Ecu, unit: &mut dyn VagDiagnosis, bus: &str) -> UdsEcuRow {
    let (part_number, software_version, system_name) =
        identification(&whole_text(&unit.identification()));
    let faults = unit.read_faults();
    UdsEcuRow {
        dtcs_read: faults.is_ok(),
        part_number,
        software_version,
        system_name,
        dtcs: faults.as_deref().map(fault_rows).unwrap_or_default(),
        note: faults.err().unwrap_or_default(),
        way: if bus == TP20 {
            Way::Tp20.key()
        } else {
            Way::on_k_line(unit.protocol()).map_or("", Way::key)
        },
        ..empty_row(ecu, bus)
    }
}

/// A unit that is there, with nothing read.
pub(super) fn empty_row(ecu: Ecu, bus: &str) -> UdsEcuRow {
    UdsEcuRow {
        request: request_of(ecu, bus),
        response: SETUP_ID + u32::from(ecu.address()),
        extended29: false,
        kind: kind_of(ecu) as i32,
        name: ecu_name(ecu).to_string(),
        present: true,
        dtcs_read: false,
        part_number: String::new(),
        software_version: String::new(),
        hardware_version: String::new(),
        system_name: String::new(),
        serial: String::new(),
        dtcs: Vec::new(),
        note: String::new(),
        bus: bus.to_string(),
        baud: 0,
        way: "",
    }
}

/// On the K-line the wake-up address itself.
fn request_of(ecu: Ecu, bus: &str) -> u32 {
    if bus == K_LINE {
        u32::from(ecu.address())
    } else {
        SETUP_ID
    }
}

impl Worker {
    /// Whether the connected car is an older VW, Audi, Seat or Skoda, and the
    /// adapter can be borrowed.
    pub(super) fn older_vag(&self, family: &str) -> bool {
        let own = self.car_family.as_deref().filter(|f| !f.is_empty());
        own.unwrap_or(family) == "VAG"
            && !self.built_by_another
            && self.model_year() <= OLDER_VAG_UNTIL
            && self.can_lend()
    }

    /// Whether there is a real car behind an adapter that can do something
    /// else for a while. A replay only knows what was recorded, the demo car
    /// has no such unit.
    pub(super) fn can_lend(&self) -> bool {
        self.elm
            .transport()
            .is_some_and(|t| t.count_hint_allowed() && !t.is_demo_car())
            && !self.elm.network_car()
            && !self.elm.listen_only()
    }

    /// 0 when the VIN does not tell.
    fn model_year(&self) -> i32 {
        decode_vin(&self.car_vin, 0).model_year
    }

    /// TP 2.0 came with the diagnostic CAN, about 2004.
    pub(super) fn may_speak_tp20(&self) -> bool {
        let year = self.model_year();
        (year == 0 || year >= TP20_FROM) && self.elm.protocol_id() == '6'
    }

    /// Asks the older units over TP 2.0 and those that stay silent there on
    /// the K-line: the ones an earlier search found (`known`), or all of the
    /// list where none was. When none of the known ones answers, all are
    /// asked after all. `asked` addresses of the search before count on in
    /// the progress.
    pub(super) fn scan_older_vag(&mut self, asked: usize, known: &[KnownUnit]) -> OlderFound {
        let all = |more: &[Ecu]| -> Vec<(Ecu, u32)> {
            let list = known_ecus().iter().chain(more);
            list.map(|&ecu| (ecu, 0)).collect()
        };
        let mut tp20 = remembered(known, TP20);
        let mut k_line = remembered(known, K_LINE);
        let mut known_only = !tp20.is_empty() || !k_line.is_empty();
        // What one way gave says nothing about the other: an ELM327 found
        // the units on CAN, and now there is an OBDLink.
        if tp20.is_empty() {
            tp20 = all(&[Ecu::Gateway]);
        }
        if k_line.is_empty() {
            k_line = all(&[]);
        }
        if !self.may_speak_tp20() {
            tp20.clear();
        }
        let reads = UnitFunction::ReadFaults;
        let engine = UnitAt::vag(Way::Kwp1281, Ecu::Engine.address());
        if function_state(engine, reads, self.port()) != Some(FunctionState::Now) {
            k_line.clear();
        }
        let mut turn = Turn {
            index: asked,
            total: asked + tp20.len() + k_line.len(),
            present: 0,
            with_faults: 0,
            found: Vec::new(),
        };
        if turn.total == asked {
            return OlderFound::default();
        }
        self.ask_both_ways(&tp20, &k_line, &mut turn);
        if known_only && turn.present == 0 && !self.cancelled() && self.elm.connected() {
            known_only = false;
            if !tp20.is_empty() {
                tp20 = all(&[Ecu::Gateway]);
            }
            if !k_line.is_empty() {
                k_line = all(&[]);
            }
            turn.total = turn.index + tp20.len() + k_line.len();
            self.ask_both_ways(&tp20, &k_line, &mut turn);
        }
        OlderFound {
            present: turn.present,
            with_faults: turn.with_faults,
            asked: turn.index - asked,
            engine: self.older_units.iter().any(|u| {
                u.ecu == Ecu::Engine && u.way == LentWay::Tp20 && turn.found.contains(&u.ecu)
            }),
            known_only,
        }
    }

    fn ask_both_ways(&mut self, tp20: &[(Ecu, u32)], k_line: &[(Ecu, u32)], turn: &mut Turn) {
        if let Some(shared) = self.can_link.clone() {
            self.ask_over_tp20(Box::new(shared), tp20, turn);
            return;
        }
        let Some(port) = self.elm.lend_transport() else {
            return;
        };
        let back = lend_port(port, |lent| {
            if !tp20.is_empty() {
                match ElmCanLink::open(lent(), None) {
                    Ok(link) => self.ask_over_tp20(Box::new(link), tp20, turn),
                    Err(error) => self.log(error),
                }
            }
            if !k_line.is_empty() && !self.cancelled() {
                self.ask_over_k_line(lent(), k_line, turn);
            }
        });
        let again = back.map_or(Err(String::new()), |port| self.elm.take_up_again(port));
        if let Err(error) = again {
            self.lose_link(&error);
        }
    }

    fn ask_over_tp20(&mut self, link: Box<dyn CanLink>, list: &[(Ecu, u32)], turn: &mut Turn) {
        let mut units = VagTp20::new(Tp20::new(link), None);
        self.ask_units(&mut units, list, TP20, turn);
    }

    fn ask_over_k_line(&mut self, port: Box<dyn Transport>, list: &[(Ecu, u32)], turn: &mut Turn) {
        let sink = self.sink.clone();
        let log: KLineLog =
            Arc::new(move |line: &str| sink.emit("log_line", json!({ "line": line })));
        let line_log = log.clone();
        match StnKLine::open(port, Some(Box::new(move |line: &str| line_log(line)))) {
            Ok(line) => {
                let mut units = VagKLine::new(line, Some(log));
                units.set_baud_fallback(true);
                self.ask_units(&mut units, list, K_LINE, turn);
            }
            Err(error) => self.log(error),
        }
    }

    fn ask_units(
        &mut self,
        units: &mut dyn VagDiagnosis,
        list: &[(Ecu, u32)],
        bus: &str,
        turn: &mut Turn,
    ) {
        for &(ecu, baud) in list {
            if self.cancelled() || units.lost() {
                break;
            }
            self.emit(
                "uds_scan_progress",
                json!({
                    "name": ecu_name(ecu),
                    "index": turn.index,
                    "total": turn.total,
                    "request": request_of(ecu, bus),
                    "kind": kind_of(ecu) as i32,
                }),
            );
            turn.index += 1;
            if turn.found.contains(&ecu) {
                continue;
            }
            // A unit that was heard is fitted, even if the start of its
            // session went wrong: once more, and then it is on the list with
            // the reason instead of missing.
            if baud != 0 {
                units.try_first_at(ecu, baud);
            }
            let mut row = match self.connect_patiently(units, ecu) {
                Ok(()) => row_of(ecu, units, bus),
                Err(error) if units.heard() => UdsEcuRow {
                    note: error,
                    ..empty_row(ecu, bus)
                },
                Err(_) => continue,
            };
            if ecu == Ecu::Engine {
                self.diesel_unit = is_diesel(&row.system_name);
            }
            if ecu == Ecu::InstrumentCluster && row.part_number.starts_with(KNOWN_CLUSTER) {
                self.cluster_km = odometer(units);
            }
            units.disconnect();
            row.baud = units.baud_of(ecu).unwrap_or(0);
            let way = if bus == K_LINE {
                LentWay::KLine
            } else {
                LentWay::Tp20
            };
            self.unit_answered(OlderUnit {
                ecu,
                way,
                baud: row.baud,
            });
            turn.found.push(ecu);
            turn.present += 1;
            turn.with_faults += usize::from(!row.dtcs.is_empty());
            self.unit_found(&row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fault(code: i32, text: &str, sporadic: bool) -> Kwp1281Fault {
        Kwp1281Fault {
            code,
            status: 0,
            detail: 7,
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
        assert_eq!(rows[1].failure_text, "00532-007");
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
        // The comfort system of the same car, KWP1281.
        let blocks = [
            "8E0959433CC ",
            "Komfortgerat",
            " T85    4135",
            "Codierung 07008 [00 36 C0 18 BF]",
        ];
        let (part, _, name) = identification(&whole_text(&blocks.map(String::from)));
        assert_eq!(
            (part.as_str(), name.as_str()),
            ("8E0959433CC", "Komfortgerat T85 4135")
        );
    }
}
