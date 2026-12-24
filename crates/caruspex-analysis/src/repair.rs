//! Does a repair hold? Which self test of the car judges a fault code, so
//! that after clearing the code its return can be ruled out.
//!
//! Only tests that run once per drive under their own conditions count here:
//! PID 01 shows them as open after clearing, and finished once they ran.
//! Everything else (misfires, mixture, wiring) is watched all the time and
//! PID 01 calls it ready right away, so for those only driving tells.
//! The code ranges follow the headings of SAE J2012, the tests SAE J1979.

use caruspex_i18n::Text;

use crate::readiness::{Monitor, MonitorState, monitor_name};

/// The tests that judge this code, petrol and diesel. Codes for the wiring
/// of a part are left out: that is watched all the time.
fn tests_for_code(code: &str) -> &'static [Monitor] {
    match code {
        "P0420" | "P0421" | "P0422" | "P0430" | "P0431" | "P0432" => {
            &[Monitor::Catalyst, Monitor::NmhcCatalyst]
        }
        "P0423" | "P0424" | "P0433" | "P0434" => &[Monitor::HeatedCatalyst],
        // Leaks and flow of the tank ventilation.
        "P0440" | "P0441" | "P0442" | "P0455" | "P0456" | "P0457" | "P0496" | "P0497" => {
            &[Monitor::Evap]
        }
        "P0410" | "P0411" | "P0491" | "P0492" => &[Monitor::SecondaryAir],
        // Slow or stuck oxygen sensors.
        "P0133" | "P0139" | "P0145" | "P0153" | "P0159" | "P0165" | "P2195" | "P2196" | "P2197"
        | "P2198" | "P2270" | "P2271" | "P2272" | "P2273" => {
            &[Monitor::OxygenSensor, Monitor::ExhaustGasSensor]
        }
        "P0135" | "P0141" | "P0147" | "P0155" | "P0161" | "P0167" => &[Monitor::OxygenSensorHeater],
        "P0400" | "P0401" | "P0402" => &[Monitor::Egr],
        "P0234" | "P0299" => &[Monitor::BoostPressure],
        "P2002" | "P2003" => &[Monitor::ParticulateFilter],
        "P2000" | "P2001" | "P20EE" | "P20EF" => &[Monitor::NoxScr],
        _ => &[],
    }
}

/// The self test of this car that judges the code: its name and whether it
/// has finished since the last clearing. None when the code is watched all
/// the time or the car does not have the test.
pub fn test_of_code(code: &str, monitors: &[MonitorState]) -> Option<(Text, bool)> {
    let tests = tests_for_code(code);
    monitors
        .iter()
        .find(|m| m.supported && tests.contains(&m.monitor))
        .map(|m| (monitor_name(m.monitor), m.complete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readiness::decode_readiness;

    #[test]
    fn a_code_finds_the_test_that_judges_it() {
        // Petrol: catalyst finished, tank ventilation and heater still open.
        let petrol = decode_readiness(0, 0x07, 0b0110_0101, 0b0100_0100).monitors;
        let test = |code| test_of_code(code, &petrol).map(|(name, done)| (name.en, done));
        assert_eq!(test("P0420"), Some(("Catalyst", true)));
        assert_eq!(test("P0442"), Some(("Evaporative system", false)));
        assert_eq!(test("P0141"), Some(("Oxygen sensor heater", false)));
        // The car has no secondary air.
        assert_eq!(test("P0411"), None);
        // Watched all the time, ready at once: no proof of anything.
        for code in ["P0301", "P0171", "P0443", "U0100", "C0035", ""] {
            assert_eq!(test(code), None, "{code}");
        }
    }

    #[test]
    fn a_diesel_has_its_own_tests() {
        let diesel = decode_readiness(0, 0x0F, 0b0110_1011, 0b0100_0000).monitors;
        let test = |code| test_of_code(code, &diesel).map(|(name, done)| (name.en, done));
        assert_eq!(test("P2002"), Some(("Particulate filter", false)));
        assert_eq!(test("P0299"), Some(("Boost pressure", true)));
        assert_eq!(test("P0420"), Some(("NMHC catalyst", true)));
        assert_eq!(test("P0133"), Some(("Exhaust gas sensor", true)));
        assert_eq!(test("P0442"), None);
    }
}
