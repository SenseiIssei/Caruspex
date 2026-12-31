//! The units of a Saab 9-3 from 2003 on that sit on the single wire CAN of
//! pin 1 (33.3 kbit/s), the bus of the cabin.
//!
//! They have a list of their own because an address means another unit there
//! than on pins 6 and 14: 243 is the brakes on the fast bus and the driver's
//! door here, 245 the column module there and the climate control here.
//!
//! Sources, all MIT: openLAN93ng at 8d74b22 (sections 2 and 3.3) for every
//! unit but the soft top (openSTC at 2c81787) and the four that came in 2007
//! (openEHU at 191f850). saab-j2534-sniffer at abbfb83 names 241, 242, 246
//! and 248 as well, and with saab-j2534-nano-probe at 684dbc7 the column
//! module of a real car answered on 641 when it was asked for the VIN on 241.
//! Caruspex has not tried any of it on a car.

use caruspex_i18n::Text;

use crate::ecu_addresses::{EcuDefinition, EcuKind as K, ecu_from_ids};

/// The answers of a GM and a Saab 9-3 come this much above the request.
const ANSWER: u32 = 0x400;

/// Request, kind and name, in the order of a scan.
const PIN_1: [(u32, K, Text); 23] = [
    (0x257, K::Airbag, Text::new("Airbag", "Airbag")),
    (
        COLUMN,
        K::Steering,
        Text::new("Lenksäulenmodul (CIM)", "Steering column module (CIM)"),
    ),
    (
        0x246,
        K::Instruments,
        Text::new("Kombiinstrument", "Instrument cluster"),
    ),
    (
        0x242,
        K::Body,
        Text::new("Bordnetzsteuergerät (BCM)", "Body control (BCM)"),
    ),
    (
        0x24F,
        K::Body,
        Text::new(
            "Zentralelektrik im Motorraum",
            "Underhood electrical centre",
        ),
    ),
    (
        0x249,
        K::Body,
        Text::new("Zentralelektrik im Heck", "Rear electrical centre"),
    ),
    (
        0x245,
        K::Climate,
        Text::new("Klimaanlage", "Climate control"),
    ),
    (
        0x25E,
        K::Climate,
        Text::new("Standheizung", "Parking heater"),
    ),
    (0x25B, K::Parking, Text::new("Einparkhilfe", "Parking aid")),
    (0x243, K::Doors, Text::new("Fahrertür", "Driver door")),
    (0x248, K::Doors, Text::new("Beifahrertür", "Passenger door")),
    (
        0x24A,
        K::Doors,
        Text::new("Tür hinten links", "Rear left door"),
    ),
    (
        0x24B,
        K::Doors,
        Text::new("Tür hinten rechts", "Rear right door"),
    ),
    (0x24D, K::Body, Text::new("Schiebedach", "Sunroof")),
    (
        0x24E,
        K::Body,
        Text::new("Verdeck-Steuergerät", "Folding top control module"),
    ),
    (
        0x244,
        K::Seats,
        Text::new("Sitzverstellung", "Power seat module"),
    ),
    (
        0x25C,
        K::Gearbox,
        Text::new("Wählhebelmodul", "Shift lever module"),
    ),
    (
        0x25F,
        K::Other,
        Text::new("Reifendruckkontrolle", "Tire pressure monitor"),
    ),
    (
        INFOTAINMENT,
        K::Infotainment,
        Text::new(
            "Infotainmentmodul (ICM3)",
            "Infotainment control module (ICM3)",
        ),
    ),
    // From model year 2007 on, when the optical ring was gone.
    (
        0x258,
        K::Infotainment,
        Text::new("Radio (EHU)", "Entertainment head unit (EHU)"),
    ),
    (
        0x259,
        K::Infotainment,
        Text::new("Telefon-Steuergerät", "Telephone control module"),
    ),
    (
        0x253,
        K::Infotainment,
        Text::new("Empfänger für Satellitenradio", "Satellite radio receiver"),
    ),
    (0x25D, K::Infotainment, Text::new("Telematik", "Telematics")),
];

/// The two units with a foot on both buses. The infotainment module has the
/// same address on both, the column module is 245 on the fast one.
const COLUMN: u32 = 0x241;
const COLUMN_FAST: (u32, u32) = (0x245, 0x645);
const INFOTAINMENT: u32 = 0x247;

/// Whether this is the VIN of a Saab 9-3 from 2003 on, the convertible
/// included (vPIC). No other Saab has a source for pin 1 or for GM's service
/// A9.
pub fn is_saab_9_3(vin: &str) -> bool {
    let start = vin.trim().get(..4);
    start.is_some_and(|start| start.eq_ignore_ascii_case("YS3F"))
}

/// What to ask of such a car on pin 1. `found` are the ids (request, answer)
/// of the units that answered on pins 6 and 14: the two units on both buses
/// are not asked twice, every other address is another unit here.
pub fn saab_single_wire_ecus(found: &[(u32, u32)]) -> Vec<EcuDefinition> {
    let asked = |request: u32| {
        let fast = match request {
            COLUMN => COLUMN_FAST,
            INFOTAINMENT => (INFOTAINMENT, INFOTAINMENT + ANSWER),
            _ => return false,
        };
        found.contains(&fast)
    };
    PIN_1
        .iter()
        .filter(|(request, ..)| !asked(*request))
        .map(|(request, kind, name)| EcuDefinition {
            kind: *kind,
            family: "SAAB".to_string(),
            ..ecu_from_ids(*request, request + ANSWER, false, name.get())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecu_addresses::mark_gm_fault_lists;
    use crate::test_support::english;

    #[test]
    fn an_address_on_pin_1_is_another_unit_than_on_the_fast_bus() {
        let _lang = english();
        // Brakes, column module, radio and engine answered on pins 6 and 14.
        let fast = [(0x243, 0x643), COLUMN_FAST, (0x251, 0x651), (0x7E0, 0x7E8)];
        let mut list = saab_single_wire_ecus(&fast);
        mark_gm_fault_lists(&mut list, "YS3FD79Y051000001", false);
        let unit = |request: u32| list.iter().find(|d| d.request == request);
        assert_eq!(unit(0x243).unwrap().name, "Driver door");
        assert_eq!(unit(0x245).unwrap().name, "Climate control");
        // The column module has told its faults already, the infotainment
        // module has not.
        assert!(unit(COLUMN).is_none() && unit(INFOTAINMENT).is_some());
        assert_eq!(list.len(), PIN_1.len() - 1);
        for d in &list {
            assert_eq!((d.response, d.family.as_str()), (d.request + 0x400, "SAAB"));
            assert!(!d.extended29 && !d.any_answer);
            // Stored faults only, as the source asks them.
            assert_eq!(d.gm_fault_mask, 0x10, "{:X}", d.request);
        }
        let mut requests: Vec<u32> = PIN_1.iter().map(|(request, ..)| *request).collect();
        requests.sort_unstable();
        requests.dedup();
        assert_eq!(requests.len(), PIN_1.len());
        assert!(saab_single_wire_ecus(&[(0x247, 0x647)]).len() == PIN_1.len() - 1);
    }

    #[test]
    fn only_the_9_3_from_2003_on_has_the_list() {
        assert!(is_saab_9_3("YS3FD49Y041000001") && is_saab_9_3(" ys3fd79y051000001"));
        for vin in [
            "YS3EB49E143000001",
            "YS3DD78N027000001",
            "YS3GR4BJ0A4000001",
            "YS3",
            "",
        ] {
            assert!(!is_saab_9_3(vin), "{vin}");
        }
    }
}
