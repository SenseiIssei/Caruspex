//! The second pair of the OBD socket (pins 3 and 11) in the scan of a Ford or a
//! Mazda.
//!
//! Older Fords have their body units there, on the slow MS-CAN. In newer ones
//! it is a second fast CAN with brakes, steering, gateway and airbag, and a
//! request on pins 6 and 14 does not get there (data/ecus/ford.csv names the
//! source). Only an adapter with a second CAN transceiver reaches it, so the
//! scan goes on there with an OBDLink EX or MX+ and says with every other
//! adapter what it could not ask.
//!
//! Some ELM327 adapters have a switch HS/MS that puts them on that pair by
//! hand. Caruspex cannot turn it, so this is a choice of its own
//! ("FORD@SWITCH") that first finds out where the switch stands.
//!
//! At which bit rate the pair runs is found by listening. Only a pair on which
//! nobody speaks is tried at both, with a few units first.
//!
//! A Mazda has a second CAN there as well, but which models and which units is
//! only known of the MX-5 ND (data/ecus/mazda.csv names the sources). So
//! nothing is taken over from Ford: a Mazda is asked there only when the car
//! was heard, and an adapter that does not get there says nothing about it.

use caruspex_data::ecu_addresses::{
    EcuDefinition, FORD_SECOND_PAIR_FIRST, generic_ecu_sweep, name_swept_units, second_pair_ecus,
};
use caruspex_link::{HandSwitch, SECOND_PAIR_RATES, StnBus};
use caruspex_protocols::{UdsDtc, scan_ecus};
use serde_json::json;

use super::Worker;
use super::uds::{uds_row, unit_ids, unit_vin};
use crate::texts::{args, w};

/// The families that have a second CAN on pins 3 and 11.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SecondPair {
    Ford,
    Mazda,
}

impl SecondPair {
    pub(super) fn family(self) -> &'static str {
        match self {
            SecondPair::Ford => "FORD",
            SecondPair::Mazda => "MAZDA",
        }
    }

    /// Whether the likely units are asked where nobody is heard.
    fn asks_a_quiet_pair(self) -> bool {
        self == SecondPair::Ford
    }
}

/// What the pass over another bus of the socket found.
#[derive(Default)]
pub(super) struct OtherBus {
    pub present: usize,
    pub with_faults: usize,
    /// The VINs its units told, each with the name of the unit.
    pub told: Vec<(String, String)>,
}

impl Worker {
    /// Whether the scan with the list of `family` ("" for all addresses) is
    /// one of a Ford or a Mazda, by the car itself or, when it tells no VIN, by
    /// the list.
    pub(super) fn has_second_pair(&self, family: &str) -> Option<SecondPair> {
        let own = self.car_family.as_deref().unwrap_or_default();
        [SecondPair::Ford, SecondPair::Mazda].into_iter().find(|p| {
            if own.is_empty() {
                family == p.family()
            } else {
                own == p.family()
                    && !self.built_by_another
                    && (family.is_empty() || family == p.family())
            }
        })
    }

    /// Whether this adapter gets to pins 3 and 11.
    pub(super) fn reaches_second_pair(&self) -> bool {
        self.elm.stn_extra_buses().contains(&StnBus::MediumSpeed)
    }

    /// Whether the adapter may have a switch HS/MS. Nothing tells whether it
    /// does, only that it could.
    pub(super) fn may_have_switch(&self) -> bool {
        self.can_link.is_none() && self.elm.may_have_hand_switch()
    }

    /// The units to ask there: the known ones, or with `all` every usual
    /// address, without those that have answered on the first pair.
    pub(super) fn second_pair_list(&self, pair: SecondPair, all: bool) -> Vec<EcuDefinition> {
        let mut list = second_pair_ecus(pair.family());
        if all {
            let mut sweep = generic_ecu_sweep();
            sweep.retain(|d| {
                !(0x7E0..=0x7E7).contains(&d.request)
                    && !list.iter().any(|k| k.request == d.request)
            });
            name_swept_units(&mut sweep, pair.family());
            // Every unit of a Ford and a Mazda answers on its request id plus 8.
            for unit in &mut sweep {
                unit.any_answer = false;
            }
            list.append(&mut sweep);
        }
        list.retain(|d| !self.found_units.contains(&unit_ids(d)));
        list
    }

    /// Asks `list` on the second pair, `asked` addresses count on in the
    /// progress. The adapter stays there; the caller switches back.
    pub(super) fn scan_second_pair(
        &mut self,
        pair: SecondPair,
        list: &[EcuDefinition],
        asked: usize,
    ) -> Result<OtherBus, String> {
        let mut out = OtherBus::default();
        self.uds_bus = StnBus::MediumSpeed;
        let heard = self.elm.find_second_pair_rate()?;
        self.log_second_pair(heard);
        if heard.is_none() && !pair.asks_a_quiet_pair() {
            return Ok(out);
        }
        let rates = heard.map_or(SECOND_PAIR_RATES.to_vec(), |rate| vec![rate]);
        for rate in rates {
            if heard.is_none() {
                self.elm.use_second_pair_rate(rate)?;
            }
            if !self.ask_second_pair(list, asked, heard.is_some(), &mut out) || out.present > 0 {
                break;
            }
        }
        Ok(out)
    }

    pub(super) fn log_second_pair(&self, heard: Option<u32>) {
        self.log(match heard {
            Some(rate) => args(
                &w(
                    "  Zweiter CAN-Bus (Pins 3 und 11): das Auto spricht dort mit %1 kBit/s.",
                    "  Second CAN bus (pins 3 and 11): the car talks there at %1 kbit/s.",
                ),
                &[&(rate / 1000).to_string()],
            ),
            None => w(
                "  Zweiter CAN-Bus (Pins 3 und 11): dort ist nichts zu hören.",
                "  Second CAN bus (pins 3 and 11): nothing is heard there.",
            ),
        });
    }

    /// Asks `list` at the bit rate that is set. Where nobody was heard, the
    /// rest is only asked when one of the likely units answers. False when the
    /// scan is over.
    pub(super) fn ask_second_pair(
        &mut self,
        list: &[EcuDefinition],
        asked: usize,
        heard: bool,
        out: &mut OtherBus,
    ) -> bool {
        for (i, def) in list.iter().enumerate() {
            let first = FORD_SECOND_PAIR_FIRST.contains(&def.request);
            if !heard && !first && out.present == 0 {
                break; // none of the likely ones is there
            }
            let place = (asked + i, asked + list.len());
            if !self.ask_on_other_bus(def, StnBus::MediumSpeed, place, out) {
                return false;
            }
        }
        true
    }

    /// Asks one unit on the bus the adapter was switched to and adds it to
    /// what was found. `place` is its number in the progress and how many
    /// there are. False when the scan is over: cancelled, or the link is gone.
    pub(super) fn ask_on_other_bus(
        &mut self,
        def: &EcuDefinition,
        bus: StnBus,
        place: (usize, usize),
        out: &mut OtherBus,
    ) -> bool {
        if self.cancelled() || self.elm.link_lost() {
            return false;
        }
        // Where a unit has answered, nobody listens.
        let answered = |&(_, id, wide): &(u32, u32, bool)| id == def.request && !wide;
        if self.found_units.iter().any(answered) {
            return true;
        }
        self.emit(
            "uds_scan_progress",
            json!({
                "name": def.name,
                "index": place.0,
                "total": place.1,
                "request": def.request,
                "kind": def.kind as i32,
                "bus": bus.key(),
            }),
        );
        let cancel = self.cancel.clone();
        let is_cancelled = move || cancel.load(std::sync::atomic::Ordering::SeqCst);
        let one = std::slice::from_ref(def);
        let result = scan_ecus(&mut self.elm, one, None, Some(&is_cancelled));
        let Some(ecu) = result.first().filter(|e| e.present) else {
            return !(self.elm.silent() && self.link_over());
        };
        out.present += 1;
        let ids = unit_ids(&ecu.definition);
        self.found_units.push(ids);
        self.other_bus_units.push(ids);
        out.told.extend(unit_vin(ecu));
        let fault = |d: &UdsDtc| d.test_failed || d.confirmed || d.pending;
        if ecu.dtcs.iter().any(fault) {
            out.with_faults += 1;
        }
        self.unit_found(&uds_row(ecu, bus));
        true
    }

    /// The scan with an adapter whose switch HS/MS the user has turned to MS,
    /// the choices "FORD@SWITCH" and "MAZDA@SWITCH".
    pub(super) fn scan_behind_switch(&mut self, pair: SecondPair) {
        self.found_units.clear();
        self.other_bus_units.clear();
        self.uds_bus = StnBus::MediumSpeed;
        let list = self.second_pair_list(pair, false);
        self.emit(
            "uds_scan_started",
            json!({ "total": list.len(), "generic": false, "bus": StnBus::MediumSpeed.key(), "leftOut": [] }),
        );
        let mut found = OtherBus::default();
        let mut note = String::new();
        match self.elm.read_hand_switch() {
            Ok(HandSwitch::SecondPair { rate, heard }) => {
                self.log_second_pair(heard.then_some(rate));
                self.switch_rate = Some(rate);
                if heard || pair.asks_a_quiet_pair() {
                    self.ask_second_pair(&list, 0, heard, &mut found);
                }
                if found.present == 0 {
                    note = nobody_there(pair);
                }
            }
            Ok(HandSwitch::FirstPair) => {
                note = w(
                    "Der Motor antwortet noch, der Schalter am Adapter steht also wohl auf HS. Bitte auf MS stellen und noch einmal suchen.",
                    "The engine still answers, so the switch of the adapter seems to be on HS. Please turn it to MS and scan again.",
                );
            }
            Err(error) => note = error,
        }
        let over = self.link_over();
        let cancelled = over || self.cancelled();
        if !over {
            self.back_to_high_speed();
            self.take_unit_vin(&found.told);
        }
        if cancelled {
            note.clear();
        }
        self.emit(
            "uds_scan_finished",
            json!({
                "present": found.present,
                "withFaults": found.with_faults,
                "cancelled": cancelled,
                "note": note,
                "otherBus": w(
                    "Stell den Schalter am Adapter jetzt wieder auf HS, sonst antwortet der Motor nicht.",
                    "Turn the switch of the adapter back to HS now, or the engine will not answer.",
                ),
            }),
        );
        self.busy(false);
    }

    /// Whether the switch still stands where the last scan found its units,
    /// at the same bit rate. Leaves the adapter there.
    pub(super) fn switch_still_there(&mut self) -> Result<(), String> {
        match self.elm.read_hand_switch()? {
            HandSwitch::SecondPair { rate, .. } if self.switch_rate == Some(rate) => Ok(()),
            _ => {
                self.back_to_high_speed();
                Err(w(
                    "Nicht gesendet: Dieses Steuergerät hängt am zweiten CAN-Bus. Bitte die Zündung einschalten, den Schalter am Adapter auf MS stellen und noch einmal löschen.",
                    "Not sent: this control unit is on the second CAN bus. Please switch the ignition on, turn the switch of the adapter to MS and clear again.",
                ))
            }
        }
    }

    /// The scan of the second pair alone, the choice "FORD@MS".
    pub(super) fn scan_only_second_pair(&mut self) {
        self.found_units.clear();
        self.other_bus_units.clear();
        let list = self.second_pair_list(SecondPair::Ford, false);
        self.emit(
            "uds_scan_started",
            json!({ "total": list.len(), "generic": false, "bus": StnBus::MediumSpeed.key(), "leftOut": [] }),
        );
        let result = self.scan_second_pair(SecondPair::Ford, &list, 0);
        let over = self.link_over();
        let cancelled = over || self.cancelled();
        if !over {
            self.back_to_high_speed();
        }
        let (found, note) = match result {
            Ok(found) => (found, String::new()),
            Err(error) => (OtherBus::default(), error),
        };
        if !over {
            self.take_unit_vin(&found.told);
        }
        self.emit(
            "uds_scan_finished",
            json!({
                "present": found.present,
                "withFaults": found.with_faults,
                "cancelled": cancelled,
                "note": note,
            }),
        );
        self.busy(false);
    }
}

/// Nobody answered behind the switch. A Mazda is not even asked where nothing
/// is heard.
fn nobody_there(pair: SecondPair) -> String {
    match pair {
        SecondPair::Ford => w(
            "Am zweiten CAN-Bus hat kein Steuergerät geantwortet. Steht der Schalter am Adapter auf MS und ist die Zündung an? Nicht jeder Ford hat dort Geräte. Danach den Schalter wieder auf HS stellen.",
            "No control unit answered on the second CAN bus. Is the switch of the adapter on MS and the ignition on? Not every Ford has units there. Turn the switch back to HS afterwards.",
        ),
        SecondPair::Mazda => w(
            "Am zweiten CAN-Bus hat kein Steuergerät geantwortet. Steht der Schalter am Adapter auf MS und ist die Zündung an? Nicht jeder Mazda hat dort Geräte. Danach den Schalter wieder auf HS stellen.",
            "No control unit answered on the second CAN bus. Is the switch of the adapter on MS and the ignition on? Not every Mazda has units there. Turn the switch back to HS afterwards.",
        ),
    }
}
