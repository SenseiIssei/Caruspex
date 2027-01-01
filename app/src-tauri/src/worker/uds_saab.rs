//! The scan of a Saab 9-3 from 2003 on: airbag, climate control, instruments,
//! doors and most other units of the cabin sit on the single wire CAN of pin 1.
//! As at a GM, only an adapter with the transceiver gets there, and with every
//! other one the scan says what it could not ask.

use caruspex_data::saab_units::{is_saab_9_3, saab_single_wire_ecus};

use super::Worker;
use super::uds_ford::OtherBus;
use crate::texts::w;

impl Worker {
    /// Whether the scan with the list of `family` ("" for all addresses) goes
    /// on at pin 1 of a Saab. Only the VIN tells: an older 9-3 and the 9-5 have
    /// another bus there.
    pub(super) fn is_a_saab_with_two_buses(&self, family: &str) -> bool {
        matches!(family, "" | "SAAB") && is_saab_9_3(&self.car_vin)
    }

    /// Asks the units there, `asked` addresses count on in the progress.
    pub(super) fn scan_single_wire_of_a_saab(&mut self, asked: usize) -> Result<OtherBus, String> {
        let found: Vec<(u32, u32)> = self.found_units.iter().map(|u| (u.0, u.1)).collect();
        self.scan_single_wire(saab_single_wire_ecus(&found), asked)
    }
}

/// What a scan says when its adapter does not reach that wire.
pub(super) fn cabin_not_asked() -> String {
    w(
        "Nur der CAN-Bus an den Pins 6 und 14 wurde gefragt. Beim Saab 9-3 ab 2003 hängen Airbag, Klimaanlage, Kombiinstrument und Türen an einer eigenen Leitung (Single-Wire-CAN, Pin 1). Dieser Adapter kommt dort nicht hin, ein OBDLink MX+ schon.",
        "Only the CAN bus on pins 6 and 14 was asked. On a Saab 9-3 from 2003 on the airbag, climate control, instrument cluster and doors are on a wire of their own (single wire CAN, pin 1). This adapter does not get there, an OBDLink MX+ does.",
    )
}
