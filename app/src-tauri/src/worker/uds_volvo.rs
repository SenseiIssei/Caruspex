//! The parts of a scan that only a Volvo or Polestar needs.
//!
//! A newer one (from 2015 on) has all its units at 1DD0xxxx. The first that
//! answers there brings the addresses of the others.
//!
//! One of about 2007 to 2018 has instruments, climate, doors and infotainment
//! on a slow CAN of their own on pins 3 and 11. The scan goes on there with an
//! OBDLink EX or MX+, but only when the car is heard on that pair: newer
//! Volvos have the network cable on it.

use caruspex_data::ecu_addresses::{
    EcuDefinition, is_newer_volvo_unit, more_volvo_units, volvo_second_pair_ecus,
};
use caruspex_link::StnBus;

use super::Worker;
use super::uds::unit_ids;
use super::uds_ford::OtherBus;
use crate::texts::w;

/// Goes on with the addresses of a newer Volvo behind the place `turn` once
/// `answered` shows that the car is one. The unknown 11-bit addresses that
/// were still to come go, no unit of such a car is there.
pub(super) fn go_on_as_newer_volvo(
    list: &mut Vec<EcuDefinition>,
    turn: usize,
    answered: &EcuDefinition,
    all: bool,
) {
    if !is_newer_volvo_unit(answered) {
        return;
    }
    let mut place = 0;
    list.retain(|d| {
        place += 1;
        place <= turn || !d.any_answer
    });
    list.extend(units_to_add(list, answered, all));
}

/// What [`more_volvo_units`] names and `list` does not hold yet.
pub(super) fn units_to_add(
    list: &[EcuDefinition],
    answered: &EcuDefinition,
    all: bool,
) -> Vec<EcuDefinition> {
    let mut more = more_volvo_units(answered, all);
    more.retain(|d| !list.iter().any(|k| unit_ids(k) == unit_ids(d)));
    more
}

impl Worker {
    /// Whether this scan is one of a Volvo with body units on 11 bit. Only
    /// what answered tells: neither the older ones nor the newer ones have a
    /// unit at 700 to 7DF.
    pub(super) fn found_a_volvo_with_two_buses(&self, family: &str) -> bool {
        let volvo = match self.car_family.as_deref() {
            Some("VOLVO") => matches!(family, "" | "VOLVO" | "VOLVO*") && !self.built_by_another,
            None | Some("") => matches!(family, "VOLVO" | "VOLVO*"),
            _ => false,
        };
        let body = |&(id, _, wide): &(u32, u32, bool)| !wide && (0x700..=0x7DE).contains(&id);
        let newer = |&(id, _, wide): &(u32, u32, bool)| wide && id >> 16 == 0x1DD0;
        volvo && self.found_units.iter().any(body) && !self.found_units.iter().any(newer)
    }

    /// Asks the second pair, `asked` addresses count on in the progress.
    /// Nothing is sent when nobody is heard there. The adapter stays on the
    /// pair, the caller switches back.
    pub(super) fn scan_second_pair_of_a_volvo(
        &mut self,
        all: bool,
        asked: usize,
    ) -> Result<OtherBus, String> {
        let mut out = OtherBus::default();
        let mut list = volvo_second_pair_ecus(all);
        list.retain(|d| !self.found_units.contains(&unit_ids(d)));
        self.uds_bus = StnBus::MediumSpeed;
        let heard = self.elm.find_second_pair_rate()?;
        self.log_second_pair(heard);
        if heard.is_some() {
            self.ask_second_pair(&list, asked, true, &mut out);
        }
        Ok(out)
    }
}

/// What a scan says when its adapter does not reach that pair.
pub(super) fn second_pair_not_asked() -> String {
    w(
        "Nur der erste CAN-Bus der Buchse wurde gefragt. Bei Volvos von etwa 2007 bis 2018 hängen Kombiinstrument, Klimaanlage, Türen und Infotainment oft am zweiten (Pins 3 und 11). Dieser Adapter kommt dort nicht hin, ein OBDLink EX oder MX+ schon.",
        "Only the first CAN bus of the socket was asked. On Volvos of about 2007 to 2018 the instrument cluster, climate control, doors and infotainment are often on the second one (pins 3 and 11). This adapter does not get there, an OBDLink EX or MX+ does.",
    )
}
