//! The scan of a GM: the single wire CAN on pin 1 of the OBD socket, and what
//! tells an older car from a newer one.
//!
//! Many GM cars have body units on that wire, and a request on pins 6 and 14
//! does not get there. Only an adapter with the transceiver reaches it, so the
//! scan goes on there with an OBDLink MX+ and says with every other adapter
//! what it could not ask. Cars whose units answer on 29 bit (14DAxxF1) are
//! newer ones; nothing says that they have the wire, so the scan stays away.

use caruspex_data::ecu_addresses::{
    EcuDefinition, gm_single_wire_ecus, is_newer_gm_address, mark_gm_fault_lists,
};
use caruspex_link::StnBus;

use super::Worker;
use super::uds::unit_ids;
use super::uds_ford::OtherBus;

impl Worker {
    /// Whether the scan with the list of `family` ("" for all addresses) is
    /// one of a GM, by the car itself or, when it tells no VIN, by the list.
    pub(super) fn scans_a_gm(&self, family: &str) -> bool {
        match self.car_family.as_deref() {
            Some("GM") => matches!(family, "" | "GM" | "GM@SW") && !self.built_by_another,
            None | Some("") => matches!(family, "GM" | "GM@SW"),
            _ => false,
        }
    }

    /// Whether a unit of the newer scheme has answered in this scan.
    pub(super) fn found_a_newer_gm(&self) -> bool {
        let newer = |&(request, _, wide): &(u32, u32, bool)| wide && is_newer_gm_address(request);
        self.found_units.iter().any(newer)
    }

    /// Whether the GM of this scan may have units on pin 1.
    pub(super) fn has_a_single_wire_bus(&self) -> bool {
        self.gm_scan && !self.elm.can_29bit() && !self.found_units.iter().any(|unit| unit.2)
    }

    /// Whether this adapter gets to pin 1.
    pub(super) fn reaches_single_wire(&self) -> bool {
        self.elm.stn_extra_buses().contains(&StnBus::SingleWire)
    }

    /// Asks the units of a GM on pin 1 that have not answered on pins 6 and 14.
    pub(super) fn scan_single_wire_of_a_gm(&mut self, asked: usize) -> Result<OtherBus, String> {
        let mut list = gm_single_wire_ecus();
        list.retain(|d| !self.found_units.contains(&unit_ids(d)));
        self.scan_single_wire(list, asked)
    }

    /// Asks `list` on pin 1, `asked` addresses count on in the progress. The
    /// adapter stays there; the caller switches back.
    pub(super) fn scan_single_wire(
        &mut self,
        mut list: Vec<EcuDefinition>,
        asked: usize,
    ) -> Result<OtherBus, String> {
        let mut out = OtherBus::default();
        mark_gm_fault_lists(&mut list, &self.car_vin, self.gm_scan);
        self.elm.switch_stn_bus(StnBus::SingleWire)?;
        self.uds_bus = StnBus::SingleWire;
        for (i, def) in list.iter().enumerate() {
            let place = (asked + i, asked + list.len());
            if !self.ask_on_other_bus(def, StnBus::SingleWire, place, &mut out) {
                break;
            }
        }
        Ok(out)
    }
}
