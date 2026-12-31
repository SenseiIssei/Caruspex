//! Maps a trouble code to the spot on the vehicle where you have to look.

use caruspex_i18n::{Language, Text, l, with_language};

use crate::dtc::part::{FaultPart, part_of};
use crate::dtc::{DtcSystem, FaultUnit, brand_family, lookup_fault};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum CarZone {
    #[default]
    Unknown,
    /// Intake system, mass air flow sensor, intake manifold, vacuum leaks.
    Intake,
    /// Throttle body and accelerator pedal.
    Throttle,
    /// Injectors, fuel pressure in the engine bay.
    Injection,
    /// Ignition coils, spark plugs, knock sensor.
    Ignition,
    /// Combustion, timing drive, camshaft.
    Cylinders,
    /// Coolant, thermostat, fans.
    Cooling,
    /// Turbocharger and boost pressure control.
    Turbo,
    /// Manifold, oxygen sensors, catalytic converter, EGR, particulate filter.
    Exhaust,
    /// Tank, fuel pump, EVAP system.
    FuelTank,
    /// Transmission.
    Gearbox,
    /// The control unit itself.
    Ecu,
    /// Battery, alternator, electrical system.
    Electrics,
    /// Data bus between the control units.
    Network,
    /// Wheel speed sensors, ABS, brakes.
    Wheels,
    /// Airbags, comfort system, instrument cluster.
    Cabin,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ZoneInfo {
    pub zone: CarZone,
    /// "Ansaugtrakt" / "Intake system", active language.
    pub name: String,
    /// Where exactly to look, active language.
    pub hint: String,
    /// The part the fault speaks of, where its description names one.
    pub part: Option<FaultPart>,
}

struct Range {
    lo: i32,
    hi: i32,
    zone: CarZone,
    hint: Text,
}

const fn range(lo: i32, hi: i32, zone: CarZone, de: &'static str, en: &'static str) -> Range {
    Range {
        lo,
        hi,
        zone,
        hint: Text::new(de, en),
    }
}

/// The EOBD number ranges are ordered by assembly. We use that to infer the
/// spot on the vehicle from the number.
static POWERTRAIN: &[Range] = &[
    range(
        0x0010,
        0x002F,
        CarZone::Cylinders,
        "Nockenwellenversteller und Steuertrieb, Kette oder Riemen prüfen",
        "Camshaft adjusters and timing drive, check the chain or belt",
    ),
    range(
        0x0030,
        0x006F,
        CarZone::Exhaust,
        "Lambdasonden und ihre Heizung, vor und nach dem Katalysator",
        "Oxygen sensors and their heaters, before and after the catalytic converter",
    ),
    range(
        0x0070,
        0x0086,
        CarZone::Intake,
        "Außentemperatur- und Ansauggeber",
        "Ambient temperature and intake sensors",
    ),
    range(
        0x0087,
        0x009F,
        CarZone::FuelTank,
        "Kraftstoffdruck, Pumpe und Filter",
        "Fuel pressure, pump and filter",
    ),
    range(
        0x0100,
        0x0104,
        CarZone::Intake,
        "Luftmassenmesser im Ansaugrohr",
        "Mass air flow sensor in the intake duct",
    ),
    range(
        0x0105,
        0x0109,
        CarZone::Intake,
        "Saugrohrdrucksensor",
        "Intake manifold pressure sensor",
    ),
    range(
        0x0110,
        0x0114,
        CarZone::Intake,
        "Ansauglufttemperaturgeber",
        "Intake air temperature sensor",
    ),
    range(
        0x0115,
        0x0119,
        CarZone::Cooling,
        "Kühlmitteltemperaturgeber am Motor",
        "Coolant temperature sensor on the engine",
    ),
    range(
        0x0120,
        0x012F,
        CarZone::Throttle,
        "Drosselklappe und Fahrpedalgeber",
        "Throttle body and accelerator pedal sensor",
    ),
    range(
        0x0130,
        0x016F,
        CarZone::Exhaust,
        "Lambdasonden im Abgasstrang",
        "Oxygen sensors in the exhaust system",
    ),
    range(
        0x0170,
        0x017F,
        CarZone::Intake,
        "Gemischbildung: Falschluft, Schläuche, Kurbelgehäuseentlüftung",
        "Mixture formation: vacuum leaks, hoses, crankcase ventilation",
    ),
    range(
        0x0180,
        0x019F,
        CarZone::FuelTank,
        "Kraftstoffdruck und Temperatur",
        "Fuel pressure and temperature",
    ),
    range(
        0x0200,
        0x0214,
        CarZone::Injection,
        "Einspritzventile am Zylinderkopf",
        "Injectors on the cylinder head",
    ),
    range(
        0x0215,
        0x021F,
        CarZone::Injection,
        "Einspritzanlage",
        "Fuel injection system",
    ),
    range(
        0x0220,
        0x022F,
        CarZone::Throttle,
        "Drosselklappensensoren",
        "Throttle position sensors",
    ),
    range(
        0x0230,
        0x0233,
        CarZone::FuelTank,
        "Kraftstoffdruck, Pumpe und Filter",
        "Fuel pressure, pump and filter",
    ),
    range(
        0x0234,
        0x025F,
        CarZone::Turbo,
        "Lader, Ladedruckdose und Unterdruckschläuche",
        "Turbocharger, wastegate actuator and vacuum hoses",
    ),
    range(
        0x0260,
        0x0298,
        CarZone::Injection,
        "Einspritzventile, Zylinder einzeln",
        "Injectors, individual cylinders",
    ),
    // P0299 is underboost, the counterpart of P0234.
    range(
        0x0299,
        0x0299,
        CarZone::Turbo,
        "Lader, Ladedruckdose und Unterdruckschläuche",
        "Turbocharger, wastegate actuator and vacuum hoses",
    ),
    range(
        0x0300,
        0x0312,
        CarZone::Cylinders,
        "Verbrennungsaussetzer: Kerzen, Spulen, Kompression, Einspritzventil",
        "Misfires: spark plugs, coils, compression, injector",
    ),
    range(
        0x0320,
        0x0349,
        CarZone::Ignition,
        "Kurbel- und Nockenwellengeber, Klopfsensoren",
        "Crankshaft and camshaft position sensors, knock sensors",
    ),
    range(
        0x0350,
        0x036F,
        CarZone::Ignition,
        "Zündspulen und Zündkerzen",
        "Ignition coils and spark plugs",
    ),
    range(
        0x0370,
        0x037F,
        CarZone::Cylinders,
        "Steuerzeiten und Drehzahlgeber",
        "Valve timing and engine speed sensor",
    ),
    range(
        0x0380,
        0x0384,
        CarZone::Cylinders,
        "Glühkerzen am Zylinderkopf und das Glühzeitsteuergerät",
        "Glow plugs on the cylinder head and the glow plug module",
    ),
    range(
        0x0385,
        0x039F,
        CarZone::Cylinders,
        "Steuerzeiten und Drehzahlgeber",
        "Valve timing and engine speed sensor",
    ),
    range(
        0x0400,
        0x040F,
        CarZone::Exhaust,
        "Abgasrückführung, Ventil meist verrußt",
        "Exhaust gas recirculation, valve usually sooted up",
    ),
    range(
        0x0410,
        0x041F,
        CarZone::Exhaust,
        "Sekundärluftsystem",
        "Secondary air system",
    ),
    range(
        0x0420,
        0x043F,
        CarZone::Exhaust,
        "Katalysator und die Sonden davor und dahinter",
        "Catalytic converter and the sensors before and after it",
    ),
    range(
        0x0440,
        0x045F,
        CarZone::FuelTank,
        "Tankentlüftung: zuerst den Tankdeckel prüfen, dann die Schläuche",
        "EVAP system: check the fuel cap first, then the hoses",
    ),
    range(
        0x0460,
        0x047F,
        CarZone::FuelTank,
        "Tankgeber und Füllstand",
        "Fuel level sender and fuel level",
    ),
    range(
        0x0480,
        0x048F,
        CarZone::Cooling,
        "Kühlerlüfter und deren Relais",
        "Radiator fans and their relays",
    ),
    range(
        0x0490,
        0x04FF,
        CarZone::Exhaust,
        "Abgasnachbehandlung",
        "Exhaust aftertreatment",
    ),
    range(
        0x0500,
        0x0503,
        CarZone::Wheels,
        "Geschwindigkeitssignal von den Raddrehzahlfühlern",
        "Vehicle speed signal from the wheel speed sensors",
    ),
    range(
        0x0505,
        0x0510,
        CarZone::Throttle,
        "Leerlaufregelung, Drosselklappe verschmutzt?",
        "Idle control, is the throttle body dirty?",
    ),
    range(
        0x0511,
        0x0511,
        CarZone::Throttle,
        "Leerlaufsteller",
        "Idle actuator",
    ),
    range(
        0x0512,
        0x0512,
        CarZone::Electrics,
        "Schalter und Bordnetz",
        "Switches and electrical system",
    ),
    range(
        0x0518,
        0x0519,
        CarZone::Throttle,
        "Leerlaufsteller",
        "Idle actuator",
    ),
    range(
        0x0520,
        0x0524,
        CarZone::Cylinders,
        "Öldruckgeber",
        "Oil pressure sensor",
    ),
    range(
        0x0530,
        0x055F,
        CarZone::Cooling,
        "Klimadruck und Kühlkreis",
        "A/C pressure and refrigerant circuit",
    ),
    range(
        0x0560,
        0x0563,
        CarZone::Electrics,
        "Bordspannung: Batterie und Lichtmaschine",
        "Battery voltage: battery and alternator",
    ),
    range(
        0x0564,
        0x059F,
        CarZone::Electrics,
        "Schalter und Bordnetz",
        "Switches and electrical system",
    ),
    range(
        0x0600,
        0x0614,
        CarZone::Ecu,
        "Motorsteuergerät selbst",
        "The engine control unit itself",
    ),
    range(
        0x0615,
        0x0619,
        CarZone::Electrics,
        "Ausgänge und Relais",
        "Outputs and relays",
    ),
    range(
        0x061A,
        0x062F,
        CarZone::Ecu,
        "Motorsteuergerät selbst",
        "The engine control unit itself",
    ),
    range(
        0x0630,
        0x064F,
        CarZone::Ecu,
        "Steuergerät und angesteuerte Relais",
        "Control unit and the relays it drives",
    ),
    range(
        0x0650,
        0x066F,
        CarZone::Electrics,
        "Ausgänge und Relais",
        "Outputs and relays",
    ),
    range(
        0x0670,
        0x0684,
        CarZone::Cylinders,
        "Glühkerzen am Zylinderkopf und das Glühzeitsteuergerät",
        "Glow plugs on the cylinder head and the glow plug module",
    ),
    range(
        0x0685,
        0x069F,
        CarZone::Electrics,
        "Ausgänge und Relais",
        "Outputs and relays",
    ),
    range(
        0x0700,
        0x08FF,
        CarZone::Gearbox,
        "Getriebe und dessen Steuergerät",
        "Transmission and its control unit",
    ),
    range(
        0x1000,
        0x10FF,
        CarZone::Ecu,
        "herstellerspezifisch, Steuergerät",
        "manufacturer-specific, control unit",
    ),
    range(
        0x1100,
        0x111F,
        CarZone::Exhaust,
        "herstellerspezifisch, Lambdaregelung",
        "manufacturer-specific, lambda control",
    ),
    range(
        0x1120,
        0x11FF,
        CarZone::Intake,
        "herstellerspezifisch, Gemisch",
        "manufacturer-specific, mixture",
    ),
    range(
        0x1500,
        0x1557,
        CarZone::Turbo,
        "herstellerspezifisch, Ladedruck",
        "manufacturer-specific, boost pressure",
    ),
    range(
        0x1558,
        0x159F,
        CarZone::Throttle,
        "herstellerspezifisch, Leerlaufregelung und Drosselklappenanpassung",
        "manufacturer-specific, idle control and throttle body adaptation",
    ),
    range(
        0x1600,
        0x16FF,
        CarZone::Network,
        "herstellerspezifisch, Datenbus und Bordspannung",
        "manufacturer-specific, data bus and battery voltage",
    ),
    range(
        0x1700,
        0x17FF,
        CarZone::Gearbox,
        "herstellerspezifisch, Getriebe",
        "manufacturer-specific, transmission",
    ),
    range(
        0x2000,
        0x20FF,
        CarZone::Exhaust,
        "Abgasnachbehandlung, SCR und AdBlue",
        "Exhaust aftertreatment, SCR and AdBlue",
    ),
    range(
        0x2100,
        0x213F,
        CarZone::Throttle,
        "Drosselklappensteller und Fahrpedal",
        "Throttle actuator and accelerator pedal",
    ),
    range(
        0x2140,
        0x23FF,
        CarZone::Injection,
        "Einspritzung und Gemisch",
        "Fuel injection and mixture",
    ),
    range(
        0x2400,
        0x24FF,
        CarZone::Exhaust,
        "Partikelfilter und Differenzdruck",
        "Particulate filter and differential pressure",
    ),
    range(
        0x2500,
        0x2FFF,
        CarZone::Ecu,
        "Steuergerät und Peripherie",
        "Control unit and peripherals",
    ),
];

/// Zone and hint of the number alone.
fn zone_for(letter: char, number: i32) -> Option<(CarZone, &'static str)> {
    Some(match letter {
        'C' => (
            CarZone::Wheels,
            l(
                "Raddrehzahlfühler, ABS-Hydraulik und die Bremsen",
                "Wheel speed sensors, ABS hydraulics and the brakes",
            ),
        ),
        'B' => (
            CarZone::Cabin,
            l(
                "Innenraum: Airbag, Gurtstraffer, Komfortelektronik",
                "Cabin: airbags, seat belt pretensioners, comfort electronics",
            ),
        ),
        'U' => (
            CarZone::Network,
            l(
                "Datenbus zwischen den Steuergeräten, oft nur ein Steckerproblem",
                "Data bus between the control units, often just a connector problem",
            ),
        ),
        _ => {
            let r = POWERTRAIN
                .iter()
                .find(|r| number >= r.lo && number <= r.hi)?;
            (r.zone, r.hint.get())
        }
    })
}

/// Zone name in the active language.
pub(crate) fn zone_name(zone: CarZone) -> &'static str {
    match zone {
        CarZone::Intake => l("Ansaugtrakt", "Intake system"),
        CarZone::Throttle => l("Drosselklappe", "Throttle body"),
        CarZone::Injection => l("Einspritzung", "Fuel injection"),
        CarZone::Ignition => l("Zündanlage", "Ignition system"),
        CarZone::Cylinders => l("Motor und Steuertrieb", "Engine and timing drive"),
        CarZone::Cooling => l("Kühlung", "Cooling system"),
        CarZone::Turbo => l("Turbolader", "Turbocharger"),
        CarZone::Exhaust => l("Abgasanlage", "Exhaust system"),
        CarZone::FuelTank => l("Kraftstoffanlage", "Fuel system"),
        CarZone::Gearbox => l("Getriebe", "Transmission"),
        CarZone::Ecu => l("Steuergerät", "Control unit"),
        CarZone::Electrics => l("Bordnetz", "Electrical system"),
        CarZone::Network => l("Datenbus", "Data bus"),
        CarZone::Wheels => l("Räder und Bremsen", "Wheels and brakes"),
        CarZone::Cabin => l("Innenraum", "Cabin"),
        CarZone::Unknown => l("nicht zugeordnet", "not assigned"),
    }
}

/// All zones, in the order the drawing knows them.
#[cfg(test)]
pub(crate) fn all_zones() -> &'static [CarZone] {
    static ZONES: [CarZone; 15] = [
        CarZone::Intake,
        CarZone::Throttle,
        CarZone::Injection,
        CarZone::Ignition,
        CarZone::Cylinders,
        CarZone::Cooling,
        CarZone::Turbo,
        CarZone::Exhaust,
        CarZone::FuelTank,
        CarZone::Gearbox,
        CarZone::Ecu,
        CarZone::Electrics,
        CarZone::Network,
        CarZone::Wheels,
        CarZone::Cabin,
    ];
    &ZONES
}

/// The zones where the parts of an area sit, the usual one first. The others
/// count when the code's number says so: a fuel code can mean the pump in the
/// tank or a vacuum leak in the intake.
fn zones_of_system(system: DtcSystem) -> &'static [CarZone] {
    match system {
        DtcSystem::Unknown => &[],
        DtcSystem::FuelAir => &[CarZone::Injection, CarZone::FuelTank, CarZone::Intake],
        DtcSystem::Injection => &[CarZone::Injection],
        DtcSystem::AirIntake => &[CarZone::Intake],
        DtcSystem::Throttle => &[CarZone::Throttle],
        DtcSystem::Ignition => &[CarZone::Ignition, CarZone::Cylinders],
        DtcSystem::ValveTiming => &[CarZone::Cylinders, CarZone::Ignition],
        DtcSystem::Lubrication => &[CarZone::Cylinders],
        DtcSystem::Turbo => &[CarZone::Turbo],
        DtcSystem::Cooling => &[CarZone::Cooling],
        DtcSystem::Exhaust | DtcSystem::Egr => &[CarZone::Exhaust],
        // The glow plugs belong to this area too.
        DtcSystem::DieselAftertreatment => &[CarZone::Exhaust, CarZone::Cylinders],
        DtcSystem::Evap => &[CarZone::FuelTank],
        DtcSystem::Charging | DtcSystem::Hybrid => &[CarZone::Electrics],
        DtcSystem::EngineControl => &[
            CarZone::Ecu,
            CarZone::Throttle,
            CarZone::Wheels,
            CarZone::Electrics,
        ],
        DtcSystem::Transmission => &[CarZone::Gearbox],
        DtcSystem::Network => &[CarZone::Network],
        DtcSystem::Brakes | DtcSystem::Steering | DtcSystem::Chassis => &[CarZone::Wheels],
        DtcSystem::Climate => &[CarZone::Cabin, CarZone::Cooling],
        DtcSystem::Airbag | DtcSystem::Body | DtcSystem::Immobilizer => &[CarZone::Cabin],
    }
}

/// Whether the hint of the number's range fits the code. The one hint for all
/// C and B codes only fits brakes and airbags, and codes of the EGR also stand
/// between those of the catalytic converter and the particulate filter.
fn range_hint_fits(letter: char, number: Option<i32>, system: DtcSystem) -> bool {
    match letter {
        'P' if system == DtcSystem::Egr => {
            number.is_some_and(|n| matches!(n, 0x0400..=0x0419 | 0x041F))
        }
        'C' => system == DtcSystem::Brakes,
        'B' => matches!(system, DtcSystem::Airbag | DtcSystem::Body),
        _ => true,
    }
}

/// Zone for a code like "P0171". The area the code belongs to decides; the
/// number narrows it down and gives the hint where that fits the area. The
/// numbers P1000 to P16FF are placed the way VAG uses them and say nothing
/// about another brand.
pub fn locate_dtc(code: &str, brand: &str) -> ZoneInfo {
    locate_fault(code, brand, FaultUnit::default())
}

/// The same for a fault of a known control unit.
pub fn locate_fault(code: &str, brand: &str, unit: FaultUnit) -> ZoneInfo {
    let info = lookup_fault(code, brand, unit);
    let letter = info.code.chars().next().unwrap_or(' ');
    let number = match info.code.get(1..) {
        Some(digits) if info.code.len() == 5 && matches!(letter, 'P' | 'C' | 'B' | 'U') => {
            i32::from_str_radix(digits, 16).ok()
        }
        _ => None,
    };
    let by_number = match number {
        Some(n)
            if letter == 'P' && (0x1000..0x1700).contains(&n) && brand_family(brand) != "VAG" =>
        {
            None
        }
        Some(n) => zone_for(letter, n),
        None => None,
    };
    let zones = zones_of_system(info.system);
    let (zone, hint) = match (by_number, zones.first()) {
        (Some((zone, hint)), Some(_))
            if zones.contains(&zone) && range_hint_fits(letter, number, info.system) =>
        {
            (zone, hint.to_string())
        }
        (_, Some(&zone)) => (zone, info.system_name),
        (Some((zone, hint)), None) => (zone, hint.to_string()),
        (None, None) if info.code.len() < 5 => return ZoneInfo::default(),
        (None, None) => (
            CarZone::Unknown,
            l("keine Zuordnung hinterlegt", "no location on file").to_string(),
        ),
    };
    let part = part_of(&with_language(Language::English, || {
        lookup_fault(code, brand, unit)
    }));
    // The part knows best where it sits. A unit that is silent on the bus
    // stays a matter of the bus.
    let (zone, hint) = match part {
        Some(p) if letter != 'U' && p.kind.zone != zone => {
            (p.kind.zone, p.kind.name.get().to_string())
        }
        _ => (zone, hint),
    };
    ZoneInfo {
        zone,
        name: zone_name(zone).to_string(),
        hint,
        part,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::german;

    #[test]
    fn trouble_codes_point_to_the_right_spot_on_the_vehicle() {
        let _lang = german();
        assert_eq!(locate_dtc("P0507", "").zone, CarZone::Throttle);
        assert_eq!(locate_dtc("P1559", "VAG").zone, CarZone::Throttle); // not the turbo
        assert_eq!(locate_dtc("P1555", "VAG").zone, CarZone::Turbo);
        assert_eq!(locate_dtc("P0301", "").zone, CarZone::Cylinders);
        assert_eq!(locate_dtc("P0420", "").zone, CarZone::Exhaust);
        assert_eq!(locate_dtc("P0442", "").zone, CarZone::FuelTank);
        assert_eq!(locate_dtc("P0118", "").zone, CarZone::Cooling);
        assert_eq!(locate_dtc("C0035", "").zone, CarZone::Wheels);
        assert_eq!(locate_dtc("B0001", "").zone, CarZone::Cabin);
        assert_eq!(locate_dtc("U0121", "").zone, CarZone::Network);
        assert_eq!(locate_dtc("P0700", "").zone, CarZone::Gearbox);
        // Every zone comes with a hint where to look.
        assert!(!locate_dtc("P0507", "").hint.is_empty());
        assert!(!locate_dtc("P0507", "").name.is_empty());
    }

    /// P1127 is the throttle actuator at Toyota and fuel trim at VAG; a code
    /// the brand's table does not know is not placed by VAG's numbers.
    #[test]
    fn a_manufacturer_code_is_placed_by_the_table_of_its_brand() {
        let _lang = german();
        assert_eq!(locate_dtc("P1127", "Toyota").zone, CarZone::Throttle);
        assert_eq!(locate_dtc("P1127", "Audi").zone, CarZone::Intake);
        for brand in ["", "Opel"] {
            assert_ne!(locate_dtc("P1555", brand).zone, CarZone::Turbo);
        }
        // A brand's number of six digits has a place too.
        assert_eq!(locate_dtc("102001", "BMW").zone, CarZone::Intake);
        assert_eq!(locate_dtc("P0299", "").zone, CarZone::Turbo);
        // Numbers next to each other can mean different places.
        assert_eq!(locate_dtc("P0087", "").zone, CarZone::FuelTank);
        assert_eq!(locate_dtc("P0077", "").zone, CarZone::Cylinders);
        assert_eq!(locate_dtc("P0217", "").zone, CarZone::Cooling);
        assert_eq!(locate_dtc("P0230", "").zone, CarZone::FuelTank);
    }

    /// The hint must speak of the part the code is about, not of its
    /// neighbours in the numbering.
    #[test]
    fn the_hint_is_about_the_part_of_the_code() {
        let _lang = german();
        for (code, zone, hint) in [
            ("P0380", CarZone::Cylinders, "Glühkerzen"),
            ("P0671", CarZone::Cylinders, "Glühkerzen"),
            ("P2463", CarZone::Exhaust, "Partikelfilter"),
            ("P0564", CarZone::Electrics, "Schalter"),
            ("P0562", CarZone::Electrics, "Batterie"),
            ("P0615", CarZone::Electrics, "Relais"),
            ("P0512", CarZone::Electrics, "Schalter"),
            ("P0606", CarZone::Ecu, "Motorsteuergerät"),
            ("P0520", CarZone::Cylinders, "Öldruckgeber"),
            ("P0401", CarZone::Exhaust, "Abgasrückführung"),
            ("P042E", CarZone::Exhaust, "Abgasrückführung"),
            ("P2413", CarZone::Exhaust, "Abgasrückführung"),
        ] {
            let info = locate_dtc(code, "");
            assert_eq!(info.zone, zone, "{code}");
            assert!(info.hint.contains(hint), "{code}: {}", info.hint);
        }
        for (code, wrong) in [
            ("P0504", "Raddrehzahl"),
            ("P0525", "Öldruck"),
            ("P2440", "Partikelfilter"),
        ] {
            let hint = locate_dtc(code, "").hint;
            assert!(!hint.contains(wrong), "{code}: {hint}");
        }
    }

    /// Ranges that overlap hide the later one.
    #[test]
    fn number_ranges_are_ordered() {
        for r in POWERTRAIN {
            assert!(r.lo <= r.hi);
        }
        for w in POWERTRAIN.windows(2) {
            assert!(w[0].hi < w[1].lo, "{:04X}", w[1].lo);
        }
    }

    #[test]
    fn every_zone_has_a_name_and_odd_input_gives_unknown() {
        let _lang = german();
        for zone in all_zones() {
            assert!(!zone_name(*zone).is_empty());
        }
        assert_eq!(locate_dtc("P01", "").zone, CarZone::Unknown);
        assert!(!locate_dtc("P0001", "").hint.is_empty());
    }
}
