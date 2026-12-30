//! The second pair of the OBD socket (pins 3 and 11) in the scan of a Ford.
//!
//! Older Fords have their body units there, on the slow MS-CAN. In newer ones
//! it is a second fast CAN with brakes, steering, gateway and airbag, and a
//! request on pins 6 and 14 does not get there (data/ecus/ford.csv names the
//! source). Only an adapter with a second CAN transceiver reaches it, so the
//! scan goes on there with an OBDLink EX or MX+ and says with every other
//! adapter what it could not ask.
//!
//! At which bit rate the pair runs is found by listening. Only a pair on which
//! nobody speaks is tried at both, with a few units first.

use caruspex_data::ecu_addresses::{
    EcuDefinition, FORD_SECOND_PAIR_FIRST, ford_ms_can_ecus, generic_ecu_sweep, name_swept_units,
};
use caruspex_link::{SECOND_PAIR_RATES, StnBus};
use caruspex_protocols::scan_ecus;
use serde_json::json;

use super::Worker;
use super::uds::{uds_row, unit_ids, unit_vin};
use crate::texts::{args, w};

/// What the pass over the second pair found.
#[derive(Default)]
pub(super) struct SecondPair {
    pub present: usize,
    pub with_faults: usize,
    /// The VINs its units told, each with the name of the unit.
    pub told: Vec<(String, String)>,
}

impl Worker {
    /// Whether the scan with the list of `family` ("" for all addresses) is
    /// one of a Ford, by the car itself or, when it tells no VIN, by the list.
    pub(super) fn scans_a_ford(&self, family: &str) -> bool {
        match self.car_family.as_deref() {
            Some("FORD") => matches!(family, "" | "FORD") && !self.built_by_another,
            None | Some("") => family == "FORD",
            _ => false,
        }
    }

    /// Whether this adapter gets to pins 3 and 11.
    pub(super) fn reaches_second_pair(&self) -> bool {
        self.elm.stn_extra_buses().contains(&StnBus::MediumSpeed)
    }

    /// The units to ask there: the known ones, or with `all` every usual
    /// address, without those that have answered on the first pair.
    pub(super) fn second_pair_list(&self, all: bool) -> Vec<EcuDefinition> {
        let mut list = ford_ms_can_ecus();
        if all {
            let mut sweep = generic_ecu_sweep();
            sweep.retain(|d| {
                !(0x7E0..=0x7E7).contains(&d.request)
                    && !list.iter().any(|k| k.request == d.request)
            });
            name_swept_units(&mut sweep, "FORD");
            // Every unit of a Ford answers on its request id plus 8.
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
        list: &[EcuDefinition],
        asked: usize,
    ) -> Result<SecondPair, String> {
        let mut out = SecondPair::default();
        self.uds_bus = StnBus::MediumSpeed;
        let heard = self.elm.find_second_pair_rate()?;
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
        let rates = heard.map_or(SECOND_PAIR_RATES.to_vec(), |rate| vec![rate]);
        let cancel = self.cancel.clone();
        let is_cancelled = move || cancel.load(std::sync::atomic::Ordering::SeqCst);
        for rate in rates {
            if heard.is_none() {
                self.elm.use_second_pair_rate(rate)?;
            }
            for (i, def) in list.iter().enumerate() {
                let first = FORD_SECOND_PAIR_FIRST.contains(&def.request);
                if heard.is_none() && !first && out.present == 0 {
                    break; // none of the likely ones is there
                }
                if self.cancelled() || self.elm.link_lost() {
                    return Ok(out);
                }
                // Where a unit has answered, nobody listens.
                let answered = |&(_, id, wide): &(u32, u32, bool)| id == def.request && !wide;
                if self.found_units.iter().any(answered) {
                    continue;
                }
                self.emit(
                    "uds_scan_progress",
                    json!({
                        "name": def.name,
                        "index": asked + i,
                        "total": asked + list.len(),
                        "request": def.request,
                        "kind": def.kind as i32,
                        "bus": StnBus::MediumSpeed.key(),
                    }),
                );
                let one = std::slice::from_ref(def);
                let result = scan_ecus(&mut self.elm, one, None, Some(&is_cancelled));
                let Some(ecu) = result.first().filter(|e| e.present) else {
                    if self.elm.silent() && self.link_over() {
                        return Ok(out);
                    }
                    continue;
                };
                out.present += 1;
                let ids = unit_ids(&ecu.definition);
                self.found_units.push(ids);
                self.other_bus_units.push(ids);
                out.told.extend(unit_vin(ecu));
                if ecu
                    .dtcs
                    .iter()
                    .any(|d| d.test_failed || d.confirmed || d.pending)
                {
                    out.with_faults += 1;
                }
                self.unit_found(&uds_row(ecu, StnBus::MediumSpeed));
            }
            if out.present > 0 {
                break;
            }
        }
        Ok(out)
    }

    /// The scan of the second pair alone, the choice "FORD@MS".
    pub(super) fn scan_only_second_pair(&mut self) {
        self.found_units.clear();
        self.other_bus_units.clear();
        let list = self.second_pair_list(false);
        self.emit(
            "uds_scan_started",
            json!({ "total": list.len(), "generic": false, "bus": StnBus::MediumSpeed.key(), "leftOut": [] }),
        );
        let result = self.scan_second_pair(&list, 0);
        let over = self.link_over();
        let cancelled = over || self.cancelled();
        if !over {
            self.back_to_high_speed();
        }
        let (found, note) = match result {
            Ok(found) => (found, String::new()),
            Err(error) => (SecondPair::default(), error),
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
