//! Which part a fault speaks of: "O2 sensor bank 1 sensor 2 - circuit low" is
//! about an oxygen sensor, the one behind the catalytic converter. The app
//! names the part and lights it up in the X-ray view.
//!
//! The part comes from the words of the description, so it is as right as the
//! description. A fault without a meaning, or about something that is no
//! part (a mixture too lean), has none.

use caruspex_i18n::{Text, l};

use super::DtcInfo;
use crate::dtc_location::CarZone;

/// A kind of part, with the place in the car where it usually sits.
#[derive(Debug)]
pub struct PartKind {
    /// What the X-ray view looks for; stays the same.
    pub id: &'static str,
    pub zone: CarZone,
    pub name: Text,
    /// Words of the English description, lower case. The longest one found
    /// decides. The `weak` ones only count when no other word is there:
    /// "cylinder" in "cylinder 3 injector" is not the part.
    pub words: &'static [&'static str],
    pub weak: &'static [&'static str],
}

impl PartialEq for PartKind {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for PartKind {}

/// The part of one fault. Numbers are 0 where the description has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaultPart {
    pub kind: &'static PartKind,
    pub cylinder: u8,
    pub bank: u8,
    pub sensor: u8,
    /// "fl", "fr", "rl", "rr", "f", "r", "left", "right", "driver",
    /// "passenger" or empty.
    pub corner: &'static str,
}

impl FaultPart {
    /// "Ignition coil, cylinder 3", active language.
    pub fn label(&self) -> String {
        let mut out = self.kind.name.get().to_string();
        let mut add = |text: &str| {
            out.push_str(", ");
            out.push_str(text);
        };
        if !self.corner.is_empty() {
            add(corner_name(self.corner));
        }
        for (number, text) in [
            (self.cylinder, l("Zylinder %1", "cylinder %1")),
            (self.bank, l("Bank %1", "bank %1")),
            (self.sensor, l("Sensor %1", "sensor %1")),
        ] {
            if number > 0 {
                add(&text.replace("%1", &number.to_string()));
            }
        }
        out
    }
}

fn corner_name(corner: &str) -> &'static str {
    match corner {
        "fl" => l("vorne links", "front left"),
        "fr" => l("vorne rechts", "front right"),
        "rl" => l("hinten links", "rear left"),
        "rr" => l("hinten rechts", "rear right"),
        "f" => l("vorne", "front"),
        "r" => l("hinten", "rear"),
        "left" => l("links", "left"),
        "right" => l("rechts", "right"),
        "driver" => l("Fahrerseite", "driver side"),
        _ => l("Beifahrerseite", "passenger side"),
    }
}

const fn part(
    id: &'static str,
    zone: CarZone,
    name: Text,
    words: &'static [&'static str],
    weak: &'static [&'static str],
) -> PartKind {
    PartKind {
        id,
        zone,
        name,
        words,
        weak,
    }
}

#[rustfmt::skip]
pub static PART_KINDS: &[PartKind] = &[
    part("air_mass", CarZone::Intake, Text::new("Luftmassenmesser", "Mass air flow sensor"), &["mass air flow", "mass or volume air flow", "air mass", "air flow sensor", "maf sensor"], &[]),
    part("intake_pressure", CarZone::Intake, Text::new("Saugrohr- oder Ladedrucksensor", "Intake or boost pressure sensor"), &["manifold absolute pressure", "boost pressure sensor", "charge air pressure", "intake manifold pressure", "boost sensor", "barometric pressure", "map sensor"], &[]),
    part("intake_temperature", CarZone::Intake, Text::new("Ansaugluft-Temperatursensor", "Intake air temperature sensor"), &["intake air temperature", "charge air temperature", "charge air cooler temperature"], &[]),
    part("charge_cooler", CarZone::Turbo, Text::new("Ladeluftkühler", "Charge air cooler"), &["charge air cooler", "intercooler"], &[]),
    part("intake_flap", CarZone::Intake, Text::new("Saugrohrklappe", "Intake manifold flap"), &["manifold runner", "manifold tuning", "intake manifold flap", "intake flap", "air flow control", "swirl", "diesel intake air flow"], &[]),
    part("crankcase", CarZone::Intake, Text::new("Kurbelgehäuseentlüftung", "Crankcase ventilation"), &["crankcase"], &[]),
    part("air_filter", CarZone::Intake, Text::new("Ansaugtrakt", "Intake system"), &[], &["intake air system", "air intake", "vacuum leak"]),
    part("throttle", CarZone::Throttle, Text::new("Drosselklappe", "Throttle body"), &["throttle actuator", "throttle body", "throttle valve", "throttle position", "throttle control"], &["throttle", "idle air", "idle control"]),
    part("pedal", CarZone::Throttle, Text::new("Fahrpedal", "Accelerator pedal"), &["accelerator pedal", "throttle/pedal", "accelerator position"], &[]),
    part("coolant_temperature", CarZone::Cooling, Text::new("Kühlmittel-Temperatursensor", "Coolant temperature sensor"), &["engine coolant temperature", "coolant temperature sensor", "coolant temperature circuit", "cylinder head temperature", "radiator coolant temperature"], &[]),
    part("thermostat", CarZone::Cooling, Text::new("Thermostat", "Thermostat"), &["thermostat", "coolant control valve"], &[]),
    part("coolant_pump", CarZone::Cooling, Text::new("Kühlmittelpumpe", "Coolant pump"), &["coolant pump", "water pump"], &[]),
    part("fan", CarZone::Cooling, Text::new("Kühlerlüfter", "Radiator fan"), &["cooling fan", "radiator fan", "fan control", "fan motor", "fan speed"], &["fan"]),
    part("grille_shutter", CarZone::Cooling, Text::new("Kühlerjalousie", "Radiator grille shutter"), &["grille air shutter", "grille shutter", "active grille", "radiator shutter"], &[]),
    part("radiator", CarZone::Cooling, Text::new("Kühlung", "Cooling system"), &[], &["coolant", "cooling system", "engine over temperature", "radiator"]),
    part("oxygen_sensor", CarZone::Exhaust, Text::new("Lambdasonde", "Oxygen sensor"), &["oxygen sensor", "o2 sensor", "ho2s", "lambda", "air-fuel ratio sensor", "oxygen signal", "sensor heater", "a/f sensor"], &[]),
    part("catalyst", CarZone::Exhaust, Text::new("Katalysator", "Catalytic converter"), &["catalyst system", "catalyst efficiency", "catalytic converter", "catalyst temperature", "scr nox catalyst"], &["catalyst"]),
    part("particulate_filter", CarZone::Exhaust, Text::new("Partikelfilter", "Particulate filter"), &["particulate filter", "particulate trap", "soot", "particulate matter sensor"], &[]),
    part("nox_sensor", CarZone::Exhaust, Text::new("NOx-Sensor", "NOx sensor"), &["nox sensor"], &["nox"]),
    part("adblue", CarZone::Exhaust, Text::new("AdBlue-Anlage", "AdBlue system"), &["reductant", "adblue", "diesel exhaust fluid", "scr"], &[]),
    part("exhaust_temperature", CarZone::Exhaust, Text::new("Abgas-Temperatursensor", "Exhaust temperature sensor"), &["exhaust gas temperature", "exhaust temperature"], &[]),
    part("exhaust_pressure", CarZone::Exhaust, Text::new("Abgasdrucksensor", "Exhaust pressure sensor"), &["exhaust pressure", "exhaust back pressure", "differential pressure sensor"], &[]),
    part("egr", CarZone::Exhaust, Text::new("Abgasrückführung (AGR)", "Exhaust gas recirculation (EGR)"), &["exhaust gas recirculation", "egr", "egr valve", "dpfe"], &[]),
    part("secondary_air", CarZone::Exhaust, Text::new("Sekundärluftpumpe", "Secondary air pump"), &["secondary air", "air injection"], &[]),
    part("exhaust", CarZone::Exhaust, Text::new("Auspuffanlage", "Exhaust system"), &[], &["exhaust", "aftertreatment"]),
    part("turbo", CarZone::Turbo, Text::new("Turbolader oder Kompressor", "Turbocharger or supercharger"), &["turbo/super charger", "underboost", "overboost", "turbocharger", "supercharger", "wastegate", "boost control", "turbine speed"], &["boost", "turbo"]),
    part("injector", CarZone::Injection, Text::new("Einspritzventil", "Injector"), &["injector", "injection pulse", "injection valve", "fuel injection", "cylinder injection"], &[]),
    part("fuel_pressure", CarZone::Injection, Text::new("Kraftstoffdrucksensor", "Fuel pressure sensor"), &["fuel rail pressure sensor", "rail pressure sensor", "fuel pressure sensor", "fuel temperature"], &[]),
    part("high_pressure_pump", CarZone::Injection, Text::new("Hochdruckpumpe oder Druckregler", "High-pressure pump or regulator"), &["high-pressure pump", "high pressure pump", "high pressure fuel pump", "fuel volume regulator", "fuel pressure regulator", "injection pump", "fuel metering"], &["fuel rail", "rail pressure", "fuel pressure"]),
    part("fuel_pump", CarZone::FuelTank, Text::new("Kraftstoffpumpe", "Fuel pump"), &["fuel pump", "fuel transfer pump", "fuel rail/system pressure"], &[]),
    part("fuel_filter", CarZone::FuelTank, Text::new("Kraftstofffilter", "Fuel filter"), &["fuel filter", "water in fuel"], &[]),
    part("fuel_level", CarZone::FuelTank, Text::new("Tankgeber", "Fuel level sensor"), &["fuel level"], &[]),
    part("fuel_cap", CarZone::FuelTank, Text::new("Tankdeckel", "Fuel cap"), &["fuel cap", "fuel filler", "filler cap", "fuel door", "fuel fill door"], &[]),
    part("evap", CarZone::FuelTank, Text::new("Tankentlüftung", "Tank ventilation (EVAP)"), &["evap", "evaporative", "purge", "canister"], &[]),
    part("fuel_tank", CarZone::FuelTank, Text::new("Kraftstofftank", "Fuel tank"), &[], &["fuel tank", "alternative fuel", "hydrogen tank"]),
    part("ignition_coil", CarZone::Ignition, Text::new("Zündspule", "Ignition coil"), &["ignition coil", "ion current", "ignition control"], &[]),
    part("glow_plug", CarZone::Cylinders, Text::new("Glühkerze", "Glow plug"), &["glow plug", "glow control"], &[]),
    part("knock_sensor", CarZone::Ignition, Text::new("Klopfsensor", "Knock sensor"), &["knock"], &[]),
    part("crank_sensor", CarZone::Cylinders, Text::new("Kurbelwellensensor", "Crankshaft sensor"), &["crankshaft position", "crankshaft sensor", "engine speed input", "engine speed sensor", "crankshaft reference", "timing reference"], &[]),
    part("cam_sensor", CarZone::Cylinders, Text::new("Nockenwellensensor", "Camshaft sensor"), &["camshaft position sensor", "camshaft sensor"], &[]),
    part("cam_adjuster", CarZone::Cylinders, Text::new("Nockenwellenverstellung", "Camshaft adjuster"), &["camshaft position", "camshaft timing", "valve timing", "camshaft profile", "valve lift", "rocker arm", "camshaft adjuster", "cylinder deactivation", "timing chain"], &[]),
    part("oil_sensor", CarZone::Cylinders, Text::new("Ölsensor oder Ölversorgung", "Oil sensor or oil supply"), &["engine oil", "oil pressure sensor", "oil level"], &["oil pressure", "oil temperature"]),
    part("engine_mount", CarZone::Cylinders, Text::new("Motorlager", "Engine mount"), &["engine mount"], &[]),
    part("cylinder", CarZone::Cylinders, Text::new("Zylinder", "Cylinder"), &["misfire", "compression", "cylinder pressure"], &["cylinder"]),
    part("starter", CarZone::Electrics, Text::new("Anlasser", "Starter"), &["starter motor", "starter relay", "starter request"], &["starter"]),
    part("alternator", CarZone::Electrics, Text::new("Lichtmaschine", "Alternator"), &["alternator", "starter/generator", "generator field", "generator control", "generator lamp"], &["generator", "charging system"]),
    part("battery", CarZone::Electrics, Text::new("Batterie (12 Volt)", "Battery (12 volts)"), &["system voltage", "battery sensor", "12 volt battery", "auxiliary battery"], &["terminal 30", "supply voltage terminal", "battery voltage terminal", "battery voltage", "battery"]),
    part("relay", CarZone::Electrics, Text::new("Relais oder Sicherung", "Relay or fuse"), &["fuel pump relay", "power relay", "main relay"], &["relay", "fuse"]),
    part("hv_battery", CarZone::Electrics, Text::new("Hochvoltbatterie", "High-voltage battery"), &["hybrid/ev battery", "hybrid battery", "battery pack", "high voltage battery", "high-voltage battery", "battery module", "battery cell", "battery energy control", "contactor", "cell balancing", "isolation", "interlock"], &[]),
    part("inverter", CarZone::Electrics, Text::new("Inverter oder DC/DC-Wandler", "Inverter or DC/DC converter"), &["inverter", "dc/dc", "dc converter", "electronics coolant", "power electronics", "motor electronics"], &[]),
    part("drive_motor", CarZone::Electrics, Text::new("Elektromotor", "Electric motor"), &["drive motor", "motor phase", "traction motor", "motor position", "motor torque", "hybrid/ev powertrain"], &[]),
    part("charger", CarZone::Electrics, Text::new("Ladegerät oder Ladeanschluss", "Charger or charge port"), &["on-board charger", "battery charger", "charge port", "charger", "charging port", "battery charging", "proximity detection", "control pilot", "charging socket", "charging start"], &[]),
    part("range_selector", CarZone::Gearbox, Text::new("Wählhebel oder Gangsensor", "Selector lever or gear sensor"), &["transmission range", "range selector", "gear lever", "shift lever", "selector lever", "selector switch", "park/neutral", "gear shift position", "shift position", "neutral position", "park pawl"], &[]),
    part("gearbox_speed", CarZone::Gearbox, Text::new("Drehzahlsensor im Getriebe", "Speed sensor in the gearbox"), &["input shaft speed", "output shaft speed", "input speed sensor", "output speed sensor", "turbine shaft", "turbine/input", "intermediate shaft speed", "vehicle speed sensor", "drive shaft speed"], &[]),
    part("gearbox_valve", CarZone::Gearbox, Text::new("Schaltventil im Getriebe", "Shift valve in the gearbox"), &["shift solenoid", "pressure control solenoid", "transmission solenoid", "valve body", "transmission fluid pressure", "shift timing"], &[]),
    part("gearbox_fluid", CarZone::Gearbox, Text::new("Getriebeöl", "Transmission fluid"), &["transmission fluid"], &[]),
    part("clutch", CarZone::Gearbox, Text::new("Kupplung oder Wandler", "Clutch or torque converter"), &["clutch", "torque converter"], &[]),
    part("transfer_case", CarZone::Gearbox, Text::new("Verteilergetriebe oder Differenzial", "Transfer case or differential"), &["transfer case", "differential", "four-wheel drive", "4wd", "awd", "all-wheel drive"], &[]),
    part("gearbox", CarZone::Gearbox, Text::new("Getriebe", "Transmission"), &["shift fork", "friction element"], &["transmission", "gearbox", "gear"]),
    part("wheel_speed", CarZone::Wheels, Text::new("Raddrehzahlsensor", "Wheel speed sensor"), &["wheel speed"], &[]),
    part("abs_unit", CarZone::Wheels, Text::new("ABS- oder ESP-Einheit", "ABS or stability control unit"), &["abs control module", "abs module", "brake system control", "brake pressure", "abs pump", "abs hydraulic", "abs valve", "inlet valve", "outlet valve", "stability control", "traction control", "anti-lock brake"], &["abs", "hydraulic"]),
    part("brake_booster", CarZone::Wheels, Text::new("Bremskraftverstärker", "Brake booster"), &["brake booster", "brake vacuum"], &[]),
    part("brake_switch", CarZone::Wheels, Text::new("Bremspedalschalter", "Brake pedal switch"), &["brake pedal", "brake switch", "stop lamp switch", "brake light switch"], &[]),
    part("parking_brake", CarZone::Wheels, Text::new("Feststellbremse", "Parking brake"), &["parking brake", "park brake"], &[]),
    part("brake", CarZone::Wheels, Text::new("Bremse", "Brake"), &["brake pad", "brake caliper", "brake fluid"], &["brake"]),
    part("steering_angle", CarZone::Wheels, Text::new("Lenkwinkelsensor", "Steering angle sensor"), &["steering angle", "steering wheel angle", "steering wheel position"], &[]),
    part("steering", CarZone::Wheels, Text::new("Lenkung", "Steering"), &["power steering", "steering control"], &["steering"]),
    part("motion_sensor", CarZone::Wheels, Text::new("Drehraten- und Beschleunigungssensor", "Yaw and acceleration sensor"), &["yaw", "acceleration sensor", "sensor unit g419", "stability control sensor", "inertial"], &[]),
    part("suspension", CarZone::Wheels, Text::new("Federung oder Dämpfer", "Suspension or damper"), &["suspension", "damper", "ride height", "level control"], &[]),
    part("tyre_pressure", CarZone::Wheels, Text::new("Reifendrucksensor", "Tyre pressure sensor"), &["tire pressure", "tyre pressure"], &[]),
    part("airbag", CarZone::Cabin, Text::new("Airbag", "Airbag"), &["airbag", "restraints control", "deployment", "restraints system"], &[]),
    part("belt", CarZone::Cabin, Text::new("Sicherheitsgurt oder Gurtstraffer", "Seat belt or pretensioner"), &["seat belt", "pretensioner", "belt buckle", "belt tension"], &[]),
    part("occupant", CarZone::Cabin, Text::new("Sitzbelegungssensor", "Seat occupancy sensor"), &["occupant", "seat occupancy", "classification"], &[]),
    part("crash_sensor", CarZone::Cabin, Text::new("Aufprallsensor", "Crash sensor"), &["crash sensor", "impact sensor", "side impact"], &[]),
    part("seat", CarZone::Cabin, Text::new("Sitz", "Seat"), &["seat heater", "seat motor", "seat adjustment", "head restraint", "lumbar support"], &["seat"]),
    part("door", CarZone::Cabin, Text::new("Tür oder Türschloss", "Door or door lock"), &["door lock", "central locking", "door control", "door module"], &["door"]),
    part("window", CarZone::Cabin, Text::new("Fensterheber oder Schiebedach", "Window or sunroof"), &["window", "sunroof"], &[]),
    part("tailgate", CarZone::Cabin, Text::new("Heckklappe", "Tailgate"), &["tailgate", "liftgate", "trunk"], &[]),
    part("mirror", CarZone::Cabin, Text::new("Außenspiegel", "Door mirror"), &["mirror"], &[]),
    part("lamp", CarZone::Cabin, Text::new("Beleuchtung", "Lights"), &["headlamp", "headlight", "tail lamp", "turn signal", "low beam", "high beam", "fog lamp", "brake lamp"], &["lamp", "light"]),
    part("wiper", CarZone::Cabin, Text::new("Scheibenwischer", "Windscreen wiper"), &["wiper", "washer", "rain sensor", "window washer", "washer pump"], &[]),
    part("key", CarZone::Cabin, Text::new("Schlüssel oder Wegfahrsperre", "Key or immobiliser"), &["remote key", "immobilizer", "immobiliser", "transponder", "keyless"], &["key"]),
    part("compressor", CarZone::Cooling, Text::new("Klimakompressor", "Air conditioning compressor"), &["a/c compressor", "ac compressor", "air conditioning compressor"], &[]),
    part("climate", CarZone::Cabin, Text::new("Klimaanlage oder Heizung", "Air conditioning or heating"), &["a/c refrigerant", "refrigerant", "hvac", "evaporator", "blower", "air conditioning", "cabin heater", "mixing flap", "temperature flap", "temperature actuator"], &["a/c"]),
    part("outside_temperature", CarZone::Cooling, Text::new("Außentemperatursensor", "Outside temperature sensor"), &["ambient air temperature", "ambient temperature", "outside temperature", "outside air temperature"], &[]),
    part("cluster", CarZone::Cabin, Text::new("Kombiinstrument", "Instrument cluster"), &["instrument panel", "instrument cluster", "malfunction indicator lamp", "warning lamp", "indicator lamp"], &[]),
    part("infotainment", CarZone::Cabin, Text::new("Radio, Bildschirm oder Antenne", "Radio, screen or antenna"), &["antenna", "radio", "audio", "display", "speaker", "infotainment", "telematic", "navigation", "head unit"], &[]),
    part("camera", CarZone::Cabin, Text::new("Kamera", "Camera"), &["camera", "image processing"], &[]),
    part("radar", CarZone::Cabin, Text::new("Radarsensor", "Radar sensor"), &["radar", "adaptive cruise", "obstacle detection"], &[]),
    part("parking_aid", CarZone::Cabin, Text::new("Einparkhilfe", "Parking aid"), &["parking assist", "park assist", "parking aid", "parking sensor", "ultrasonic"], &[]),
    part("gateway", CarZone::Network, Text::new("Gateway", "Gateway"), &["gateway"], &[]),
    part("data_bus", CarZone::Network, Text::new("Datenleitung", "Data line"), &["can bus", "lin bus", "data bus", "communication bus", "flexray", "most bus"], &["lin", "can"]),
    part("engine_unit", CarZone::Ecu, Text::new("Motorsteuergerät", "Engine control unit"), &["engine control module", "ecm/pcm", "ecm", "pcm", "powertrain control", "engine control unit"], &["internal control module"]),
    part("gearbox_unit", CarZone::Gearbox, Text::new("Getriebesteuergerät", "Transmission control unit"), &["transmission control module", "transmission control unit", "gear shift control module", "clutch control module"], &[]),
    part("body_unit", CarZone::Cabin, Text::new("Karosseriesteuergerät", "Body control unit"), &["body control module", "body control unit", "comfort control"], &[]),
];

/// The part the fault of `english` speaks of. `english` is the lookup in
/// English, whatever language is shown.
pub fn part_of(english: &DtcInfo) -> Option<FaultPart> {
    if !english.known {
        return None;
    }
    let text = english.text.to_lowercase();
    // Behind the dash stands what is wrong with it.
    let about = text.split(" - ").next().unwrap_or_default();
    let kind = longest(about, |p| p.words).or_else(|| longest(about, |p| p.weak))?;
    Some(FaultPart {
        kind,
        cylinder: number_after(&text, "cylinder "),
        bank: number_after(&text, "bank "),
        sensor: number_after(&text, "sensor "),
        corner: corner_of(about),
    })
}

fn longest(
    text: &str,
    words: impl Fn(&PartKind) -> &'static [&'static str],
) -> Option<&'static PartKind> {
    let mut best: Option<(usize, &'static PartKind)> = None;
    for kind in PART_KINDS {
        for word in words(kind) {
            if best.is_none_or(|(length, _)| word.len() > length) && starts_a_word(text, word) {
                best = Some((word.len(), kind));
            }
        }
    }
    best.map(|(_, kind)| kind)
}

/// "egr" is not in "regret", but "door" is in "doors".
fn starts_a_word(text: &str, word: &str) -> bool {
    text.match_indices(word)
        .any(|(at, _)| !text[..at].ends_with(|c: char| c.is_alphanumeric()))
}

/// The number right behind `word`, 0 without one.
fn number_after(text: &str, word: &str) -> u8 {
    text.match_indices(word)
        .find_map(|(at, _)| {
            let digits: String = text[at + word.len()..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            digits.parse().ok()
        })
        .unwrap_or(0)
}

fn corner_of(text: &str) -> &'static str {
    let (front, rear) = (starts_a_word(text, "front"), starts_a_word(text, "rear"));
    let (left, right) = (starts_a_word(text, "left"), starts_a_word(text, "right"));
    match (front, rear, left, right) {
        (true, false, true, false) => "fl",
        (true, false, false, true) => "fr",
        (false, true, true, false) => "rl",
        (false, true, false, true) => "rr",
        (false, false, true, false) => "left",
        (false, false, false, true) => "right",
        _ if starts_a_word(text, "driver") => "driver",
        _ if starts_a_word(text, "passenger") => "passenger",
        (true, false, ..) => "f",
        (false, true, ..) => "r",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dtc::{FaultUnit, lookup_fault};
    use crate::test_support::english;

    fn part(code: &str, brand: &str) -> Option<FaultPart> {
        part_of(&lookup_fault(code, brand, FaultUnit::default()))
    }

    #[test]
    fn a_fault_names_its_part() {
        let _lang = english();
        for (code, id) in [
            ("P0101", "air_mass"),
            ("P0117", "coolant_temperature"),
            ("P0128", "thermostat"),
            ("P0136", "oxygen_sensor"),
            ("P0299", "turbo"),
            ("P0335", "crank_sensor"),
            ("P0401", "egr"),
            ("P0420", "catalyst"),
            ("P0455", "evap"),
            ("P0480", "fan"),
            ("P0562", "battery"),
            ("C0035", "wheel_speed"),
        ] {
            assert_eq!(part(code, "").map(|p| p.kind.id), Some(id), "{code}");
        }
        // A mixture is no part, and neither is a number without a meaning.
        assert!(part("P0171", "").is_none());
        assert!(part("P3101", "Audi").is_none());
    }

    #[test]
    fn a_fault_says_which_one_of_them() {
        let _lang = english();
        let coil = part("P0353", "").unwrap();
        assert_eq!((coil.kind.id, coil.cylinder), ("ignition_coil", 3));
        assert_eq!(coil.label(), "Ignition coil, cylinder 3");
        assert_eq!(part("P0304", "").unwrap().cylinder, 4);
        let behind = part("P0156", "").unwrap();
        assert_eq!(behind.label(), "Oxygen sensor, bank 2, sensor 2");
        assert_eq!(part("C0035", "").unwrap().corner, "fl");
        let angle = lookup_fault("01826", "Audi", FaultUnit::vag(0x03));
        assert_eq!(part_of(&angle).unwrap().kind.id, "steering_angle");
    }

    #[test]
    fn most_codes_name_a_part() {
        let _lang = english();
        let codes = crate::dtc::dtc_lexicon();
        let named = codes
            .iter()
            .filter(|c| part(&c.code, &c.family).is_some())
            .count();
        assert!(named >= 15_000, "{named} of {}", codes.len());
    }

    #[test]
    fn every_word_is_lower_case_and_belongs_to_one_part() {
        let mut seen = std::collections::HashSet::new();
        for kind in PART_KINDS {
            assert!(!kind.words.is_empty() || !kind.weak.is_empty());
            for word in kind.words.iter().chain(kind.weak) {
                assert_eq!(*word, word.to_lowercase());
                assert!(seen.insert(*word), "{word} twice");
            }
        }
    }
}
