//! The service reminder of the demo car: an invented control unit (690,
//! answers on 698) whose value can be reset. It is there to try writing
//! without a car. Its id lies outside the range a search for control units
//! goes through, and no real car is meant by it.
//!
//! The value lives in a [`DemoService`] outside the transport, as it would in
//! a control unit: pulling the cable and connecting again does not bring the
//! old one back. The same handle switches the engine off and makes a write go
//! wrong in the ways it can go wrong on a car.

use std::sync::{Arc, Mutex};

use crate::sim::{Condition, Sample, simulate};

/// The request id of the unit, its answers come on `REQUEST + 8`.
pub const REQUEST: u32 = 0x690;
/// The part number it gives (22 F187).
pub const PART_NUMBER: &str = "CX9 000 001 S";
/// The value: kilometres and days until the next service, two bytes each.
pub const DID: [u8; 2] = [0xFD, 0x10];
/// 1200 km and 21 days left.
const DUE_SOON: [u8; 4] = [0x04, 0xB0, 0x00, 0x15];

/// What goes wrong with a write.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WriteTrouble {
    #[default]
    None,
    /// Refused with "conditions not correct" (7F 2E 22).
    Refuses,
    /// Written, but the answer never comes.
    WrittenWithoutAnswer,
    /// Neither written nor answered.
    LostRequest,
    /// Confirmed, but another value is stored.
    StoresAnother,
    /// Written, and a fault code appears.
    LeavesAFault,
    /// Written, then the cable comes off before the answer.
    CableOffAfter,
    /// Says that it is still working (7F 2E 78) and writes only when
    /// [`DemoService::finish_write`] is called.
    WritesLate,
}

#[derive(Clone, Copy, Debug)]
struct State {
    value: [u8; 4],
    trouble: WriteTrouble,
    engine_off: bool,
    volts: Option<f64>,
    writes: u32,
    fault: bool,
    cable_off: bool,
    late: Option<[u8; 4]>,
}

/// Handle on the unit and on the switches of the demo car. Clones share it.
#[derive(Clone, Debug)]
pub struct DemoService(Arc<Mutex<State>>);

impl Default for DemoService {
    fn default() -> Self {
        DemoService(Arc::new(Mutex::new(State {
            value: DUE_SOON,
            trouble: WriteTrouble::None,
            engine_off: false,
            volts: None,
            writes: 0,
            fault: false,
            cable_off: false,
            late: None,
        })))
    }
}

impl DemoService {
    fn with<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        f(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }

    pub fn value(&self) -> [u8; 4] {
        self.with(|s| s.value)
    }
    /// Somebody else changes the value, the workshop for example.
    pub fn set_value(&self, value: [u8; 4]) {
        self.with(|s| s.value = value);
    }
    /// How many write requests reached the unit.
    pub fn writes(&self) -> u32 {
        self.with(|s| s.writes)
    }
    pub fn set_trouble(&self, trouble: WriteTrouble) {
        self.with(|s| s.trouble = trouble);
    }
    pub fn engine_off(&self) -> bool {
        self.with(|s| s.engine_off)
    }
    /// Switches the engine off, ignition still on, or back to the drive.
    pub fn set_engine_off(&self, off: bool) {
        self.with(|s| s.engine_off = off);
    }
    /// A fixed battery voltage; `None` for the one of the drive.
    pub fn set_volts(&self, volts: Option<f64>) {
        self.with(|s| s.volts = volts);
    }
    /// The unit gets to the write it was still working on.
    pub fn finish_write(&self) {
        self.with(|s| {
            if let Some(value) = s.late.take() {
                s.value = value;
            }
        });
    }
    /// The cable is pulled off (the harness of the demo clock).
    pub fn set_cable_off(&self) {
        self.with(|s| s.cable_off = true);
    }
    /// The cable is plugged in again.
    pub fn plug_in(&self) {
        self.with(|s| s.cable_off = false);
    }
    pub(crate) fn cable_off(&self) -> bool {
        self.with(|s| s.cable_off)
    }

    /// The car at the time `t`, with the engine off if it was switched off.
    pub(crate) fn sample(&self, t: f64, start: f64, condition: Condition) -> Sample {
        let (engine_off, volts) = self.with(|s| (s.engine_off, s.volts));
        let mut sample = simulate(t, start, condition);
        if engine_off {
            // What a warm car keeps when it is switched off.
            sample = Sample {
                elapsed: sample.elapsed,
                starts: sample.starts,
                baro: sample.baro,
                ambient: sample.ambient,
                map: sample.baro,
                coolant: sample.coolant,
                radiator: sample.radiator,
                oil: sample.oil,
                iat: sample.iat,
                cat_temp: sample.cat_temp,
                ltft: sample.ltft,
                fuel_level: sample.fuel_level,
                litres_used: sample.litres_used,
                odometer: sample.odometer,
                distance_km: sample.distance_km,
                ..Sample::default()
            };
        }
        if let Some(volts) = volts {
            sample.battery = volts;
        }
        sample
    }

    /// The answer to a physical request, `None` when nothing comes.
    pub(crate) fn answer(&self, request: &[u8]) -> Option<Vec<u8>> {
        let refuse = |code: u8| Some(vec![0x7F, request[0], code]);
        match request {
            [0x3E, 0x00] => Some(vec![0x7E, 0x00]),
            [0x3E, 0x80] => None,
            [0x22, 0xF1, 0x87] => {
                let mut out = vec![0x62, 0xF1, 0x87];
                out.extend_from_slice(PART_NUMBER.as_bytes());
                Some(out)
            }
            [0x22, id @ ..] if *id == DID => {
                let mut out = vec![0x62, DID[0], DID[1]];
                out.extend_from_slice(&self.value());
                Some(out)
            }
            [0x19, 0x02, _] => {
                let mut out = vec![0x59, 0x02, 0xFF];
                if self.with(|s| s.fault) {
                    // U3000 00, confirmed and failing now
                    out.extend_from_slice(&[0xF0, 0x00, 0x00, 0x09]);
                }
                Some(out)
            }
            [0x2E, high, low, value @ ..] if [*high, *low] == DID => {
                let Ok(value) = <[u8; 4]>::try_from(value) else {
                    return refuse(0x13);
                };
                self.with(|s| {
                    s.writes += 1;
                    match s.trouble {
                        WriteTrouble::Refuses => return Some(vec![0x7F, 0x2E, 0x22]),
                        WriteTrouble::LostRequest => return None,
                        WriteTrouble::WritesLate => {
                            s.late = Some(value);
                            return Some(vec![0x7F, 0x2E, 0x78]);
                        }
                        WriteTrouble::StoresAnother => s.value = [0, 0, 0, 0],
                        _ => s.value = value,
                    }
                    match s.trouble {
                        WriteTrouble::WrittenWithoutAnswer => return None,
                        WriteTrouble::CableOffAfter => {
                            s.cable_off = true;
                            return None;
                        }
                        WriteTrouble::LeavesAFault => s.fault = true,
                        _ => {}
                    }
                    Some(vec![0x6E, DID[0], DID[1]])
                })
            }
            [0x22 | 0x2E, ..] => refuse(0x31),
            _ => refuse(0x11),
        }
    }
}
