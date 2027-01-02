//! Values that are offered twice: a pack of our own and an OBDb pack can hold
//! the same reading of the same control unit, under two names.
use std::collections::{HashMap, HashSet};

use crate::custom_pids::{CustomPid, TorqueEquation};

/// Answers made up to compare two equations. A bit out of a byte agrees by
/// chance half of the time, so it takes many of them.
const ANSWERS: u64 = 48;

/// What an equation gives for the made up answers. `None` for one that gives
/// no number, or depends on more than the answer.
fn results(pid: &CustomPid) -> Option<Vec<f64>> {
    let equation = TorqueEquation::new(&pid.equation);
    if !equation.ok() || equation.uses_state() || equation.uses_references() || equation.uses_baro()
    {
        return None;
    }
    let mut data = vec![0u8; equation.bytes_needed()];
    (0..ANSWERS)
        .map(|answer| {
            for (at, byte) in data.iter_mut().enumerate() {
                // splitmix64: the byte at one place is the same for both.
                let mut seed = ((answer << 32) | at as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
                seed = (seed ^ (seed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                seed = (seed ^ (seed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                *byte = (seed ^ (seed >> 31)) as u8;
            }
            equation.evaluate(&data).ok()
        })
        .collect()
}

/// The unit a value can be converted to, and the factor.
fn base_unit(unit: &str) -> (&str, f64) {
    match unit {
        "mV" => ("V", 0.001),
        "mbar" | "hPa" => ("kPa", 0.1),
        "bar" => ("kPa", 100.0),
        "s" => ("h", 1.0 / 3600.0),
        "min" => ("h", 1.0 / 60.0),
        other => (other, 1.0),
    }
}

fn agree(a: &[f64], b: &[f64], factor: f64) -> bool {
    a.iter().zip(b).all(|(a, b)| {
        let b = b * factor;
        (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1e-3)
    })
}

/// The keys of `theirs` that say the same as one of `ours`: the same request
/// to the same control unit, calculated to the same number, or to the same
/// one in another unit (mV and V). How the equation is written does not count.
pub fn twin_keys(ours: &[CustomPid], theirs: &[CustomPid]) -> HashSet<i32> {
    let ask = |p: &CustomPid| (p.header.to_uppercase(), p.request.to_uppercase());
    let mut by_ask: HashMap<_, Vec<_>> = HashMap::new();
    for pid in ours {
        if let Some(results) = results(pid) {
            let known = by_ask.entry(ask(pid)).or_default();
            known.push((base_unit(&pid.unit), results));
        }
    }
    let twin = |pid: &&CustomPid| {
        let Some(known) = by_ask.get(&ask(pid)) else {
            return false;
        };
        let Some(theirs) = results(pid) else {
            return false;
        };
        let (base, factor) = base_unit(&pid.unit);
        known.iter().any(|((our_base, our_factor), ours)| {
            agree(ours, &theirs, 1.0)
                || (base == *our_base && agree(ours, &theirs, factor / our_factor))
        })
    };
    theirs.iter().filter(twin).map(|p| p.key).collect()
}

#[cfg(test)]
mod tests {
    use caruspex_data::pids::PidCategory;

    use super::*;
    use crate::custom_pids::NoValue;

    fn pid(key: i32, request: &str, equation: &str, unit: &str) -> CustomPid {
        CustomPid {
            key,
            request: request.to_string(),
            header: "7E4".to_string(),
            equation: equation.to_string(),
            unit: unit.to_string(),
            name: String::new(),
            short_name: String::new(),
            response: String::new(),
            min_value: 0.0,
            max_value: 0.0,
            pack: String::new(),
            source: String::new(),
            category: PidCategory::Custom,
            session: 0,
            address_bytes: None,
            no_value: NoValue::default(),
            is_text: None,
        }
    }

    #[test]
    fn the_same_reading_is_found_however_it_is_written() {
        let ours = [
            pid(1, "220101", "((Z<8)+AA)/10", "%"),
            pid(2, "224903", "INT16(A:B)/1000", "V"),
            pid(3, "220101", "{J:7}", ""),
            pid(4, "221956", "INT16(A:B)-32768", "mbar"),
            pid(5, "22195A", "INT16(A:B)-32768", "mbar"),
        ];
        let theirs = [
            pid(10, "220101", "INT16(Z:AA)/10", "%"),
            pid(11, "224903", "INT16(A:B)", "mV"),
            pid(12, "220101", "{J:7}", ""),
            pid(13, "221956", "INT16(A:B)/10-3276.8", "kPa"),
            // Another bit, another request, against the air outside instead of
            // absolute, and a factor that no unit explains.
            pid(20, "220101", "{J:6}", ""),
            pid(21, "220105", "INT16(Z:AA)/10", "%"),
            pid(22, "22195A", "INT16(A:B)/1000-33.768", "bar"),
            pid(23, "220101", "INT16(Z:AA)/5", "%"),
        ];
        let mut found: Vec<i32> = twin_keys(&ours, &theirs).into_iter().collect();
        found.sort_unstable();
        assert_eq!(found, [10, 11, 12, 13]);
    }

    #[test]
    fn another_control_unit_is_another_value() {
        let ours = [pid(1, "220101", "A", "")];
        let mut theirs = [pid(10, "220101", "A", "")];
        theirs[0].header = "7E2".to_string();
        assert!(twin_keys(&ours, &theirs).is_empty());
        // An equation that cannot be read is never one of them.
        assert!(twin_keys(&[pid(1, "22", "(", "")], &[pid(2, "22", "(", "")]).is_empty());
    }
}
