//! What a fault can come from when no source says it for the code itself.
//!
//! About a third of the described codes have no help of their own, and many
//! codes of the makers have no free description at all. What is known even
//! then: the kind of fault ("short to ground", "no communication"), from the
//! words of the description or from the failure type a control unit sends
//! along, and the control unit that reported it. Each kind has a few usual
//! causes that hold for any car and any part. They are Caruspex's own, name
//! no part the code does not name, and [`super::DtcInfo::from_kind`] says
//! that they belong to the kind and not to the code.

use caruspex_i18n::Text;

use super::DtcSystem;
use crate::ecu_addresses::EcuKind;

/// The control unit that reported a fault, as far as it is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaultUnit {
    pub kind: EcuKind,
    /// The address of an older VW, Audi, Seat or Skoda unit (0x46), whose
    /// five digit numbers mean something else in every unit. -1 for others.
    pub vag_address: i32,
}

impl Default for FaultUnit {
    fn default() -> Self {
        Self {
            kind: EcuKind::Other,
            vag_address: -1,
        }
    }
}

impl FaultUnit {
    /// A unit of an older VW, Audi, Seat or Skoda by its address.
    pub fn vag(address: i32) -> Self {
        Self {
            kind: match address {
                0x01 | 0x11 => EcuKind::Engine,
                0x02 | 0x12 | 0x22 => EcuKind::Gearbox,
                0x03 | 0x13 => EcuKind::Brakes,
                0x08 => EcuKind::Climate,
                0x09 | 0x46 => EcuKind::Body,
                0x15 => EcuKind::Airbag,
                0x16 | 0x44 => EcuKind::Steering,
                0x17 | 0x25 => EcuKind::Instruments,
                0x19 => EcuKind::Gateway,
                0x36 => EcuKind::Seats,
                0x42 | 0x52 | 0x62 | 0x72 => EcuKind::Doors,
                0x56 => EcuKind::Infotainment,
                _ => EcuKind::Other,
            },
            vag_address: address,
        }
    }

    /// The area of the car the unit takes care of.
    pub(super) fn system(self) -> DtcSystem {
        match self.kind {
            EcuKind::Engine => DtcSystem::EngineControl,
            EcuKind::Gearbox => DtcSystem::Transmission,
            EcuKind::Brakes => DtcSystem::Brakes,
            EcuKind::Airbag => DtcSystem::Airbag,
            EcuKind::Steering => DtcSystem::Steering,
            EcuKind::Gateway => DtcSystem::Network,
            EcuKind::Climate => DtcSystem::Climate,
            EcuKind::Battery | EcuKind::Charger | EcuKind::Hybrid => DtcSystem::Hybrid,
            EcuKind::Instruments
            | EcuKind::Body
            | EcuKind::Parking
            | EcuKind::Lighting
            | EcuKind::Doors
            | EcuKind::Seats
            | EcuKind::Infotainment => DtcSystem::Body,
            EcuKind::Other => DtcSystem::Unknown,
        }
    }
}

/// How something failed, apart from what failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaultKind {
    /// Nothing says how.
    General,
    /// Voltage too low, short to ground.
    ShortToGround,
    /// Voltage too high, short to battery.
    ShortToBattery,
    /// The circuit is open.
    Open,
    /// Something electrical, not said what.
    Circuit,
    /// Too much current.
    Overload,
    NoSignal,
    /// The value does not fit the others.
    Implausible,
    /// Another control unit is silent.
    NoCommunication,
    /// Another control unit sends something wrong.
    BadData,
    /// Stuck, stiff, a position not reached.
    Stuck,
    /// Works, but not as it should.
    Performance,
    /// Memory, processor, software.
    Internal,
    /// Not adapted, coded or calibrated.
    NotLearned,
    SupplyLow,
    SupplyHigh,
    TooHot,
    /// A camera or a radar sees nothing.
    Blinded,
    Leak,
    /// The battery in a remote key.
    KeyBattery,
    /// The wrong part, or the right one fitted or adjusted the wrong way.
    Fitting,
}

/// Words of an English description and what they say. The first that fits
/// wins, so the special ones come before the general ones.
static WORDS: &[(FaultKind, &[&str])] = &[
    (
        FaultKind::KeyBattery,
        &[
            "battery of keyless key",
            "key battery",
            "battery of the remote key",
            "battery in the remote key",
        ],
    ),
    (
        FaultKind::BadData,
        &[
            "invalid data",
            "message counter",
            "checksum",
            "implausible data",
        ],
    ),
    (
        FaultKind::NoCommunication,
        &[
            "communication",
            "message missing",
            "timeout",
            "no reception",
            "no message",
            "data bus",
        ],
    ),
    (
        FaultKind::NotLearned,
        &[
            "not learned",
            "not adapted",
            "not coded",
            "incorrectly coded",
            "not programmed",
            "not calibrated",
            "calibration",
            "not initiali",
            "initialisation",
            "initialization",
            "basic setting",
            "not completed",
            "version incorrect",
            "learning limit",
            "not registered",
            "not set up",
            "incompatib",
            "configuration",
        ],
    ),
    (
        FaultKind::Internal,
        &[
            "internal",
            "memory",
            "software",
            "processor",
            "programming",
            "control module performance",
            "control unit faulty",
            "eeprom",
        ],
    ),
    (
        FaultKind::Blinded,
        &["blinded", "view blocked", "misaligned", "maladjusted"],
    ),
    (
        FaultKind::TooHot,
        &[
            "over temperature",
            "overtemperature",
            "overheat",
            "too hot",
            "temperature too high",
        ],
    ),
    (
        FaultKind::Overload,
        &[
            "overload",
            "overcurrent",
            "current high",
            "current too high",
        ],
    ),
    (
        FaultKind::SupplyLow,
        &[
            "undervoltage",
            "supply voltage circuit low",
            "supply voltage too low",
            "battery voltage too low",
            "system voltage low",
            "terminal 30: voltage too low",
            "no voltage",
        ],
    ),
    (
        FaultKind::SupplyHigh,
        &[
            "overvoltage",
            "supply voltage circuit high",
            "supply voltage too high",
            "battery voltage too high",
            "system voltage high",
        ],
    ),
    // A fault of the supply that does not say in which direction.
    (FaultKind::SupplyLow, &["terminal 30"]),
    (
        FaultKind::Stuck,
        &[
            "stuck",
            "sticking",
            "jammed",
            "blocked",
            "clogged",
            "mechanical",
            "position not reached",
            "could not close",
            "no movement",
            "does not move",
            "engagement not successful",
        ],
    ),
    (FaultKind::Leak, &["leak"]),
    (
        FaultKind::Implausible,
        &[
            "plausib",
            "signal invalid",
            "erratic",
            "intermittent",
            "drops out",
            "correlation",
            "does not match",
            "range/performance",
            "out of range",
            "outside the valid range",
            "outside the tolerance",
            "extraneous noise",
        ],
    ),
    (
        FaultKind::ShortToGround,
        &[
            "short to ground",
            "circuit low",
            "voltage low",
            "signal too low",
            "signal - low",
            "signal - too low",
            "voltage too low",
            "circuit voltage below",
        ],
    ),
    (
        FaultKind::ShortToBattery,
        &[
            "short to battery",
            "circuit high",
            "voltage high",
            "signal too high",
            "signal - high",
            "signal - too high",
            "voltage too high",
        ],
    ),
    (
        FaultKind::Open,
        &[
            "open circuit",
            "circuit open",
            "circuit/open",
            "or open",
            "- open",
            "interrupted",
            "burnt out",
            "blown",
        ],
    ),
    (FaultKind::NoSignal, &["no signal", "signal missing"]),
    (
        FaultKind::Circuit,
        &["circuit", "electrical", "short", "wiring", "supply voltage"],
    ),
    (
        FaultKind::Performance,
        &[
            "performance",
            "not working as intended",
            "deviation",
            "too low",
            "too high",
            " - low",
            " - high",
            "too slow",
            "too lean",
            "too rich",
            "threshold",
            "exceeded",
            "insufficient",
            "efficiency",
            "limit",
            "slip",
        ],
    ),
    (
        FaultKind::Implausible,
        &["signal", "frequency", "duty cycle"],
    ),
];

/// The kind of fault an English description speaks of.
pub fn kind_of_text(english: &str) -> FaultKind {
    // A pump that looks for leaks is a part, not a leak.
    let text = english.to_ascii_lowercase().replace("leak detection", "");
    WORDS
        .iter()
        .find(|(_, words)| words.iter().any(|w| text.contains(w)))
        .map_or(FaultKind::General, |(kind, _)| *kind)
}

/// The kind behind the third byte of a UDS code (SAE J2012-DA), `None` when
/// it says nothing: 00, and what belongs to the maker.
pub fn kind_of_failure_type(byte: u8) -> Option<FaultKind> {
    Some(match byte {
        0x11 | 0x14 | 0x16 | 0x1A => FaultKind::ShortToGround,
        0x12 | 0x15 | 0x17 => FaultKind::ShortToBattery,
        0x13 | 0x18 | 0x1B => FaultKind::Open,
        0x19 | 0x63 => FaultKind::Overload,
        // No operation at all: a part without power looks the same.
        0x01 | 0x10..=0x1F | 0x93 => FaultKind::Circuit,
        0x31 => FaultKind::NoSignal,
        0x4A | 0x76 | 0x78 | 0x95 => FaultKind::Fitting,
        0x7A | 0x7B => FaultKind::Leak,
        // An event is no fault of a signal.
        0x68 => return None,
        0x02 | 0x03 | 0x06 | 0x20..=0x3F | 0x60..=0x6F | 0x91 => FaultKind::Implausible,
        0x05 | 0x50..=0x5F => FaultKind::NotLearned,
        0x4B | 0x98 => FaultKind::TooHot,
        0x04 | 0x40..=0x4F | 0x96 => FaultKind::Internal,
        0x81..=0x86 => FaultKind::BadData,
        0x08 | 0x87 | 0x88 => FaultKind::NoCommunication,
        0x07 | 0x70..=0x7F | 0x97 => FaultKind::Stuck,
        0x92 | 0x94 => FaultKind::Performance,
        _ => return None,
    })
}

/// The kind behind the FMI of a truck code (SAE J1939-73).
pub fn kind_of_fmi(fmi: u8) -> FaultKind {
    match fmi {
        0 | 1 | 15..=18 => FaultKind::Performance,
        3 => FaultKind::ShortToBattery,
        4 => FaultKind::ShortToGround,
        5 => FaultKind::Open,
        6 => FaultKind::Overload,
        2 | 8 | 10 | 20 | 21 => FaultKind::Implausible,
        7 => FaultKind::Stuck,
        9 => FaultKind::NoCommunication,
        12 => FaultKind::Internal,
        13 => FaultKind::NotLearned,
        19 => FaultKind::BadData,
        _ => FaultKind::General,
    }
}

/// The FMI behind "SPN 110 FMI 0" and its help.
pub fn help_for_fmi(fmi: u8) -> (Vec<String>, Vec<String>) {
    help_for(kind_of_fmi(fmi), DtcSystem::Unknown)
}

const CONNECTOR: Text = Text::new(
    "Stecker locker, feucht oder korrodiert",
    "Connector loose, wet or corroded",
);
const WIRE: Text = Text::new(
    "Kabel gebrochen oder durchgescheuert",
    "Wire broken or chafed",
);
const TO_GROUND: Text = Text::new(
    "Ein Kabel hat Kontakt zur Karosserie (Masse)",
    "A wire touches the body of the car (ground)",
);
const TO_PLUS: Text = Text::new(
    "Ein Kabel hat Kontakt zu einer Leitung mit Spannung",
    "A wire touches another one that carries voltage",
);
const GROUND: Text = Text::new("Schlechte Masseverbindung", "Poor ground connection");
const FUSE: Text = Text::new("Sicherung oder Relais defekt", "Faulty fuse or relay");
const PART: Text = Text::new(
    "Das gemeldete Bauteil selbst ist defekt",
    "The reported part itself is faulty",
);
const SENSOR: Text = Text::new("Sensor verschmutzt oder gealtert", "Sensor dirty or aged");
const OTHER_PART: Text = Text::new(
    "Der Messwert stimmt, und die Ursache liegt an einer anderen Stelle",
    "The reading is right and the cause lies somewhere else",
);
const BATTERY: Text = Text::new(
    "Schwache Batterie oder Spannungseinbruch beim Starten",
    "Weak battery or a voltage drop when starting",
);
const ALTERNATOR: Text = Text::new(
    "Lichtmaschine oder ihr Regler defekt",
    "Faulty alternator or its regulator",
);
const UNIT_OFF: Text = Text::new(
    "Das andere Steuergerät hat keinen Strom oder ist ausgefallen",
    "The other control unit has no power or has failed",
);
const BUS: Text = Text::new(
    "Störung auf dem Datenbus zwischen den Steuergeräten",
    "Trouble on the data bus between the control units",
);
const OTHER_FAULT: Text = Text::new(
    "Ein anderes Steuergerät hat selbst einen Fehler und schickt falsche Werte",
    "Another control unit has a fault of its own and sends wrong values",
);
const WORN: Text = Text::new(
    "Bauteil verschmutzt, schwergängig oder verschlissen",
    "Part dirty, stiff or worn",
);
const NOT_TAUGHT: Text = Text::new(
    "Nach einem Tausch oder einer Reparatur nicht angelernt oder codiert",
    "Not adapted or coded after a replacement or a repair",
);
const WAS_OFF: Text = Text::new(
    "Batterie war leer oder abgeklemmt",
    "Battery was flat or disconnected",
);
const SOFTWARE: Text = Text::new(
    "Softwarestand passt nicht, oder ein Update wurde abgebrochen",
    "Software version does not fit, or an update was interrupted",
);
const UNIT: Text = Text::new("Steuergerät defekt (selten)", "Faulty control unit (rare)");
const HEAT: Text = Text::new(
    "Hohe Last oder zu wenig Kühlung",
    "High load or too little cooling",
);
const LEVEL: Text = Text::new("Flüssigkeitsstand zu niedrig", "Fluid level too low");
const DIRT: Text = Text::new(
    "Sicht verdeckt: Schmutz, Schnee, Eis oder ein Aufkleber",
    "View blocked: dirt, snow, ice or a sticker",
);
const FITTED: Text = Text::new(
    "Nach einer Reparatur nicht richtig eingebaut",
    "Not fitted correctly after a repair",
);
const HOSE: Text = Text::new(
    "Leitung, Schlauch oder Dichtung undicht",
    "Leaking line, hose or seal",
);
const ONCE: Text = Text::new(
    "Einmalige Störung, zum Beispiel nach einer leeren Batterie",
    "A one-off glitch, for example after a flat battery",
);
const KEY: Text = Text::new(
    "Batterie im Funkschlüssel schwach",
    "Weak battery in the remote key",
);
const NEW_KEY_BATTERY: Text = Text::new(
    "Batterie im Schlüssel wechseln, das geht ohne Werkstatt",
    "Replace the battery in the key, that needs no workshop",
);
const SEAT: Text = Text::new(
    "Wackelkontakt am Stecker unter einem Vordersitz, oft nach dem Verschieben oder Ausbauen",
    "Loose contact at the connector under a front seat, often after moving or removing it",
);

const LOOK: Text = Text::new(
    "Stecker und Kabel am Bauteil ansehen: locker, feucht, grün oder angescheuert?",
    "Look at the connector and the cable of the part: loose, wet, green or chafed?",
);
const MEASURE: Text = Text::new(
    "Batteriespannung messen: etwa 12,5 Volt im Stand, etwa 14 Volt bei laufendem Motor",
    "Measure the battery voltage: about 12.5 volts at rest, about 14 volts with the engine running",
);
const FUSES: Text = Text::new(
    "Sicherungen nach dem Plan im Handbuch prüfen",
    "Check the fuses with the plan in the owner's manual",
);
const AGAIN: Text = Text::new(
    "Code notieren, löschen und schauen, ob er wiederkommt. Bleibt er weg, war es wohl eine einmalige Störung",
    "Note the code, clear it and see whether it comes back. If it stays away, it was probably a one-off glitch",
);
const OTHERS: Text = Text::new(
    "Zuerst die anderen Fehler ansehen: oft lösen sie diesen hier mit aus",
    "Look at the other faults first: often they cause this one as well",
);
const CLEAN: Text = Text::new(
    "Sensor oder Kamera außen säubern",
    "Clean the outside of the sensor or camera",
);
const LATELY: Text = Text::new(
    "Überlegen, was zuletzt repariert, getauscht oder abgeklemmt wurde",
    "Think about what was repaired, replaced or disconnected last",
);
const VALUE: Text = Text::new(
    "Den passenden Live-Wert ansehen: Bewegt er sich, und ergibt er Sinn?",
    "Look at the matching live value: does it move, and does it make sense?",
);
const FLUID: Text = Text::new("Flüssigkeitsstand prüfen", "Check the fluid level");
const WET: Text = Text::new(
    "Nach feuchten Stellen und losen Schläuchen suchen",
    "Look for wet spots and loose hoses",
);
const HANDS_OFF: Text = Text::new(
    "Nicht selbst daran arbeiten: Airbags und Hochvolt sind gefährlich. In der Werkstatt prüfen lassen",
    "Do not work on it yourself: airbags and high voltage are dangerous. Have it checked by a workshop",
);

const WRONG_PART: Text = Text::new(
    "Ein Ersatzteil eingebaut, das nicht zu diesem Auto passt",
    "A replacement part that does not belong to this car",
);
const LOOK_UP: Text = Text::new(
    "In der Werkstatt nachschlagen lassen: Die Software des Herstellers kennt die genaue Bedeutung dieses Codes",
    "Have a workshop look it up: the maker's software knows the exact meaning of this code",
);

type Lines = &'static [Text];

fn lines(kind: FaultKind) -> (Lines, Lines) {
    match kind {
        FaultKind::General => (&[CONNECTOR, PART, BATTERY, ONCE], &[LOOK, AGAIN]),
        FaultKind::ShortToGround => (&[TO_GROUND, CONNECTOR, PART], &[LOOK, VALUE]),
        FaultKind::ShortToBattery => (&[WIRE, CONNECTOR, TO_PLUS, GROUND, PART], &[LOOK, VALUE]),
        FaultKind::Open => (&[WIRE, CONNECTOR, FUSE, PART], &[LOOK, FUSES]),
        FaultKind::Circuit => (&[CONNECTOR, WIRE, PART, FUSE], &[LOOK, FUSES]),
        FaultKind::Overload => (&[WORN, TO_GROUND, PART], &[LOOK, AGAIN]),
        FaultKind::NoSignal => (&[CONNECTOR, WIRE, PART, FUSE], &[LOOK, VALUE]),
        FaultKind::Implausible => (&[SENSOR, CONNECTOR, OTHER_PART], &[VALUE, LOOK, OTHERS]),
        FaultKind::NoCommunication => (&[UNIT_OFF, FUSE, BATTERY, BUS], &[FUSES, MEASURE, OTHERS]),
        FaultKind::BadData => (&[OTHER_FAULT, BATTERY, NOT_TAUGHT], &[OTHERS, AGAIN]),
        FaultKind::Stuck => (&[WORN, PART, CONNECTOR], &[LOOK, AGAIN]),
        FaultKind::Performance => (&[WORN, SENSOR, OTHER_PART], &[VALUE, OTHERS]),
        FaultKind::Internal => (&[BATTERY, SOFTWARE, UNIT], &[MEASURE, AGAIN]),
        FaultKind::NotLearned => (&[NOT_TAUGHT, WAS_OFF, SOFTWARE], &[LATELY]),
        FaultKind::SupplyLow => (&[BATTERY, ALTERNATOR, FUSE, GROUND], &[MEASURE, FUSES]),
        FaultKind::SupplyHigh => (&[ALTERNATOR, GROUND], &[MEASURE]),
        FaultKind::TooHot => (&[HEAT, LEVEL, WORN, SENSOR], &[FLUID, AGAIN]),
        FaultKind::Blinded => (&[DIRT, FITTED], &[CLEAN, LATELY]),
        FaultKind::Leak => (&[HOSE, WORN, SENSOR], &[WET, FLUID]),
        FaultKind::KeyBattery => (&[KEY], &[NEW_KEY_BATTERY]),
        FaultKind::Fitting => (&[FITTED, WRONG_PART, NOT_TAUGHT], &[LATELY]),
    }
}

/// Usual causes and what to look at for a kind of fault, in the active
/// language, the likely ones first.
pub fn help_for(kind: FaultKind, system: DtcSystem) -> (Vec<String>, Vec<String>) {
    let (causes, checks) = lines(kind);
    let texts = |list: Lines| list.iter().map(|t| t.get().to_string()).collect::<Vec<_>>();
    let mut causes = texts(causes);
    // Nobody but a workshop opens these connectors.
    if matches!(system, DtcSystem::Airbag | DtcSystem::Hybrid) {
        let electrical = matches!(
            kind,
            FaultKind::General
                | FaultKind::ShortToGround
                | FaultKind::ShortToBattery
                | FaultKind::Open
                | FaultKind::Circuit
                | FaultKind::NoSignal
        );
        if system == DtcSystem::Airbag && electrical {
            causes.insert(0, SEAT.get().to_string());
        }
        return (causes, vec![HANDS_OFF.get().to_string()]);
    }
    (causes, texts(checks))
}

/// The same for a code without a published meaning. Nobody can look at the
/// connector or the live value of a part that the code does not name, so what
/// is left is whether the fault comes back.
pub(super) fn help_without_part(kind: FaultKind, system: DtcSystem) -> (Vec<String>, Vec<String>) {
    let (causes, mut checks) = help_for(kind, system);
    checks.retain(|c| c != LOOK.get() && c != VALUE.get());
    let dangerous = checks.iter().any(|c| c == HANDS_OFF.get());
    if !dangerous && !checks.iter().any(|c| c == AGAIN.get()) {
        checks.insert(0, AGAIN.get().to_string());
    }
    (causes, checks)
}

/// The honest next step for a code without a published meaning.
pub fn look_up() -> String {
    LOOK_UP.get().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_a_description_give_the_kind() {
        for (text, kind) in [
            ("Turbo sensor - circuit low", FaultKind::ShortToGround),
            ("Injector 1 - circuit high", FaultKind::ShortToBattery),
            ("EGR valve - stuck open", FaultKind::Stuck),
            ("Heater - open", FaultKind::Open),
            ("Lost communication: radio", FaultKind::NoCommunication),
            (
                "Engine control unit: no communication",
                FaultKind::NoCommunication,
            ),
            ("Door unit - internal fault", FaultKind::Internal),
            ("Window - not learned", FaultKind::NotLearned),
            ("Front camera - view blocked", FaultKind::Blinded),
            ("Sensor - range/performance", FaultKind::Implausible),
            ("Boost pressure - too low", FaultKind::Performance),
            (
                "Battery voltage terminal 30: voltage too low",
                FaultKind::SupplyLow,
            ),
            ("Power supply terminal 30", FaultKind::SupplyLow),
            ("EVAP leak detection pump", FaultKind::General),
            ("Something", FaultKind::General),
        ] {
            assert_eq!(kind_of_text(text), kind, "{text}");
        }
    }

    #[test]
    fn every_kind_has_causes_and_checks() {
        for fmi in 0..=31 {
            let (causes, checks) = help_for(kind_of_fmi(fmi), DtcSystem::Unknown);
            assert!(causes.len() >= 2 && !checks.is_empty(), "{fmi}");
        }
        for byte in 0..=0xFF {
            if let Some(kind) = kind_of_failure_type(byte) {
                assert!(!help_for(kind, DtcSystem::Unknown).0.is_empty());
            }
        }
        assert_eq!(kind_of_failure_type(0), None);
        assert_eq!(kind_of_failure_type(0xF1), None);
    }

    #[test]
    fn nobody_is_sent_to_an_airbag_connector() {
        let _lang = crate::test_support::english();
        for system in [DtcSystem::Airbag, DtcSystem::Hybrid] {
            let (_, checks) = help_for(FaultKind::Open, system);
            assert_eq!(checks, [HANDS_OFF.get()]);
        }
    }
}
