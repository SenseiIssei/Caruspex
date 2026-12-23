//! What the car has counted since it was new: distance and fuel (service 09,
//! InfoType 17 hex) and the engine run time (PID 7F).
//!
//! In the EU every new car with a combustion engine or a plug has to keep the
//! fuel and the distance over its whole life and give them out freely
//! (Regulation (EU) 2018/1832, Annex XXII: new types since 2020, all new cars
//! since 2021). The law names the values, not the bytes.
//!
//! The layout of InfoType 17 comes from free sources only: a recording of a
//! 2020 Ford E-350 next to what a scan tool showed for it
//! (github.com/Anush-aj/obfcm, MIT), a second decoder with the same order and
//! width (github.com/thatlarrypearson/telemetry-obd, MIT) and the scaling in
//! Subaru's bulletin 09-79-21 at NHTSA. One car is not enough to rely on, so
//! [`LAYOUT_CONFIRMED`] is false and every display says so.
//!
//! The types 16, 18 and 19 (run times, energy) and those behind them (the
//! plug-in hybrids) are handed out as raw bytes: what they hold is known in
//! part, where it stands in the answer is not.

use std::collections::BTreeSet;

use caruspex_link::ElmResult;

use crate::ecu_address::{EcuRole, ecu_display_name, ecu_role};
use crate::obd2::Obd2;

/// Whether the byte layout was seen on enough different cars.
pub const LAYOUT_CONFIRMED: bool = false;

const DISTANCE_AND_FUEL: u8 = 0x17;
/// Asked for the raw bytes, if the car lists them.
const RAW_TYPES: std::ops::RangeInclusive<u8> = 0x16..=0x1C;
const ENGINE_RUN_TIME: i32 = 0x7F;

/// A counter that is not filled is all ones, or (Subaru, model year 2021) the
/// largest signed number.
const FIRST_EMPTY: u32 = 0x7FFF_FFFF;
/// Beyond these no car has ever been.
const MAX_KM: f64 = 3_000_000.0;
const MAX_LITRES: f64 = 500_000.0;
/// From this distance on the average has to be one a car can have: a plug-in
/// hybrid that is always charged at the bottom, a loaded van at the top.
const AVERAGE_FROM_KM: f64 = 100.0;
const AVERAGE_LITRES: std::ops::RangeInclusive<f64> = 0.2..=60.0;

/// One counter over the recent kilometres and over the whole life. The
/// recent part starts again after 50 hours of driving and when the fault
/// memory is cleared (13 CCR 1968.2); the EU does not ask for it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counter {
    pub recent: Option<f64>,
    pub lifetime: Option<f64>,
}

/// An answer the way the car gave it, without service and InfoType.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawInfo {
    pub info_type: u8,
    /// "7E8", empty while headers are off.
    pub ecu_source: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LifetimeValues {
    /// The control unit that counted distance and fuel, see `Fault::ecu`.
    pub ecu: String,
    pub ecu_source: String,
    pub distance_km: Counter,
    pub fuel_litres: Counter,
    /// Hours with the engine running (PID 7F).
    pub engine_hours: Option<f64>,
    pub raw: Vec<RawInfo>,
}

impl LifetimeValues {
    /// Whether there is any value to show.
    pub fn has_values(&self) -> bool {
        self.distance_km.lifetime.is_some()
            || self.fuel_litres.lifetime.is_some()
            || self.engine_hours.is_some()
    }

    /// Whether distance or fuel came out of InfoType 17, the part whose
    /// layout is unconfirmed.
    pub fn has_counters(&self) -> bool {
        self.distance_km != Counter::default() || self.fuel_litres != Counter::default()
    }

    /// Litres per 100 km since the car was new.
    pub fn consumption(&self) -> Option<f64> {
        average(self.fuel_litres.lifetime, self.distance_km.lifetime)
    }

    /// Litres per 100 km over the recent kilometres.
    pub fn recent_consumption(&self) -> Option<f64> {
        average(self.fuel_litres.recent, self.distance_km.recent)
    }

    /// Kilometres per hour with the engine running. A hybrid also drives
    /// without it, and the two counters may have started at different times,
    /// so a speed nobody averages is left out.
    pub fn average_speed(&self) -> Option<f64> {
        let hours = self.engine_hours.filter(|h| *h >= 1.0)?;
        let speed = self.distance_km.lifetime? / hours;
        (3.0..=130.0).contains(&speed).then_some(speed)
    }
}

fn average(litres: Option<f64>, km: Option<f64>) -> Option<f64> {
    let km = km.filter(|km| *km >= AVERAGE_FROM_KM)?;
    Some(100.0 * litres? / km)
}

/// Distance and fuel out of InfoType 17: distance recent and lifetime, fuel
/// recent and lifetime, four bytes each, high byte first, 0.1 km and 0.01 l.
/// `data` is what follows the InfoType. Service 09 puts the number of items
/// in front, OBD on UDS does not. Any other length is a layout nobody has
/// described, and counters that contradict each other say the same: `None`.
pub fn decode_distance_and_fuel(data: &[u8]) -> Option<(Counter, Counter)> {
    let data = match data {
        [1, rest @ ..] if rest.len() == 16 => rest,
        _ if data.len() == 16 => data,
        _ => return None,
    };
    let counter = |at: usize, step: f64, most: f64| -> Counter {
        let value = |at: usize| {
            let bytes = [data[at], data[at + 1], data[at + 2], data[at + 3]];
            let count = u32::from_be_bytes(bytes);
            // Zero is a counter this car does not keep.
            let value = f64::from(count) * step;
            (count > 0 && count < FIRST_EMPTY && value <= most).then_some(value)
        };
        Counter {
            recent: value(at),
            lifetime: value(at + 4),
        }
    };
    let km = counter(0, 0.1, MAX_KM);
    let litres = counter(8, 0.01, MAX_LITRES);

    let backwards = |c: &Counter| matches!((c.recent, c.lifetime), (Some(r), Some(l)) if r > l);
    let possible = |litres, km| average(litres, km).is_none_or(|a| AVERAGE_LITRES.contains(&a));
    if backwards(&km)
        || backwards(&litres)
        || !possible(litres.lifetime, km.lifetime)
        || !possible(litres.recent, km.recent)
    {
        return None;
    }
    (km.lifetime.is_some() || litres.lifetime.is_some()).then_some((km, litres))
}

/// The InfoTypes the control units list in their answers to 09 00.
fn supported_types(result: &ElmResult) -> BTreeSet<u8> {
    let mut types = BTreeSet::new();
    for message in &result.messages {
        let mask = match message.as_slice() {
            [0, a, b, c, d] => [*a, *b, *c, *d],
            // With the number of items in front.
            [0, 1, a, b, c, d] => [*a, *b, *c, *d],
            _ => continue,
        };
        let mask = u32::from_be_bytes(mask);
        types.extend((1..=32u8).filter(|t| mask & (1 << (32 - u32::from(*t))) != 0));
    }
    types
}

impl Obd2<'_> {
    /// Distance, fuel and engine run time since the car was new, as far as
    /// the car lists them. `pids` are its supported PIDs (a car that listed
    /// none is not asked for the run time). With `raw` also the answers whose
    /// layout is not known yet, for the command line and for recordings.
    pub fn read_lifetime(&mut self, pids: &BTreeSet<i32>, raw: bool) -> LifetimeValues {
        let mut out = LifetimeValues::default();
        let listed = self.elm().request("0900", 0x09, 6000);
        let types = if listed.ok() {
            supported_types(&listed)
        } else {
            BTreeSet::new()
        };
        for info_type in types.into_iter().filter(|t| RAW_TYPES.contains(t)) {
            if !raw && info_type != DISTANCE_AND_FUEL {
                continue;
            }
            let result = self
                .elm()
                .request(&format!("09{info_type:02X}"), 0x09, 6000);
            if !result.ok() {
                continue;
            }
            // The engine first: it counts the fuel.
            let source = |i: usize| result.sources.get(i).map_or("", String::as_str);
            let mut order: Vec<usize> = (0..result.messages.len()).collect();
            order.sort_by_key(|&i| ecu_role(source(i)) != EcuRole::Engine);
            for i in order {
                let Some((&first, data)) = result.messages[i].split_first() else {
                    continue;
                };
                if first != info_type {
                    continue;
                }
                if info_type == DISTANCE_AND_FUEL
                    && !out.has_counters()
                    && let Some((km, litres)) = decode_distance_and_fuel(data)
                {
                    out.distance_km = km;
                    out.fuel_litres = litres;
                    out.ecu_source = source(i).to_string();
                    out.ecu = ecu_display_name(source(i));
                }
                if raw {
                    out.raw.push(RawInfo {
                        info_type,
                        ecu_source: source(i).to_string(),
                        data: data.to_vec(),
                    });
                }
            }
        }
        if pids.contains(&ENGINE_RUN_TIME) {
            out.engine_hours = self
                .read_live(ENGINE_RUN_TIME)
                .filter(|v| v.sub == 0 && v.value > 0.0 && v.value < 100_000.0)
                .map(|v| v.value);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 2020 Ford E-350 of github.com/Anush-aj/obfcm (MIT),
    /// captures/ford-e350-2020-caruso.json. The scan tool showed 1251.2 km,
    /// 1252.3 km, 292.58 l and 293.10 l. The recording holds these 16 bytes;
    /// the number of items in front was added by the author of the project.
    const FORD: [u8; 16] = [
        0x00, 0x00, 0x30, 0xE0, 0x00, 0x00, 0x30, 0xEB, 0x00, 0x00, 0x72, 0x4A, 0x00, 0x00, 0x72,
        0x7E,
    ];

    fn data(values: [u32; 4]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    fn near(value: Option<f64>, expected: f64) {
        let value = value.expect("a value");
        assert!((value - expected).abs() < 1e-6, "{value} != {expected}");
    }

    #[test]
    fn the_recorded_ford_reads_as_its_scan_tool_showed() {
        let with_count: Vec<u8> = [&[1u8][..], &FORD[..]].concat();
        for bytes in [&FORD[..], &with_count[..]] {
            let (km, litres) = decode_distance_and_fuel(bytes).expect("known layout");
            near(km.recent, 1251.2);
            near(km.lifetime, 1252.3);
            near(litres.recent, 292.58);
            near(litres.lifetime, 293.10);
        }
    }

    #[test]
    fn another_length_is_not_guessed() {
        for len in [0, 1, 4, 8, 12, 15, 18, 32] {
            assert_eq!(decode_distance_and_fuel(&vec![1; len]), None, "{len}");
        }
        let two_items: Vec<u8> = [&[2u8][..], &FORD[..]].concat();
        assert_eq!(decode_distance_and_fuel(&two_items), None);
    }

    #[test]
    fn empty_counters_are_left_out() {
        // The EU asks for the lifetime values only.
        let only_lifetime = data([u32::MAX, 500_000, u32::MAX, 350_000]);
        let (km, litres) = decode_distance_and_fuel(&only_lifetime).unwrap();
        assert_eq!((km.recent, litres.recent), (None, None));
        near(km.lifetime, 50_000.0);
        near(litres.lifetime, 3_500.0);
        // What Subaru's bulletin describes: 214748364.7 km, 21474836.47 l.
        assert_eq!(decode_distance_and_fuel(&data([0x7FFF_FFFF; 4])), None);
        assert_eq!(decode_distance_and_fuel(&data([u32::MAX; 4])), None);
        assert_eq!(decode_distance_and_fuel(&data([0; 4])), None);
    }

    #[test]
    fn impossible_counters_are_not_shown() {
        // More lately than ever: the bytes mean something else on this car.
        assert_eq!(
            decode_distance_and_fuel(&data([500_000, 400_000, 100, 28_000])),
            None
        );
        // 900 l/100 km, 0.01 l/100 km.
        assert_eq!(
            decode_distance_and_fuel(&data([0, 100_000, 0, 9_000_000])),
            None
        );
        assert_eq!(
            decode_distance_and_fuel(&data([0, 1_000_000, 0, 1_000])),
            None
        );
        // A few kilometres in the yard say nothing about the average.
        assert!(decode_distance_and_fuel(&data([0, 120, 0, 900])).is_some());
    }

    #[test]
    fn averages() {
        let mut v = LifetimeValues {
            distance_km: Counter {
                recent: Some(50.0),
                lifetime: Some(48_000.0),
            },
            fuel_litres: Counter {
                recent: Some(4.0),
                lifetime: Some(3_360.0),
            },
            engine_hours: Some(1_000.0),
            ..LifetimeValues::default()
        };
        near(v.consumption(), 7.0);
        assert_eq!(v.recent_consumption(), None);
        near(v.average_speed(), 48.0);
        // A counter that started later than the other.
        v.engine_hours = Some(20.0);
        assert_eq!(v.average_speed(), None);
        v.engine_hours = None;
        assert_eq!(v.average_speed(), None);
    }

    #[test]
    fn the_list_of_types_with_and_without_a_count() {
        let result = |messages: Vec<Vec<u8>>| ElmResult {
            messages,
            ..ElmResult::default()
        };
        let bytes = [0x55, 0x40, 0x02, 0x00];
        let plain = [&[0u8][..], &bytes[..]].concat();
        let counted = [&[0u8, 1][..], &bytes[..]].concat();
        for message in [plain, counted] {
            let types = supported_types(&result(vec![message]));
            assert_eq!(
                types.into_iter().collect::<Vec<_>>(),
                [0x02, 0x04, 0x06, 0x08, 0x0A, 0x17]
            );
        }
        assert!(supported_types(&result(vec![vec![0], vec![0x02, 1, 2, 3, 4]])).is_empty());
    }
}
