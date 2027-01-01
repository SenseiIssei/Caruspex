//! Standard OBD values from the engine unit of an older VAG car, over a KKL
//! cable. Many of these units do not answer OBD on the K-line (a VW Golf IV
//! 1.6 with the Marelli 4MV stays silent at address 33), but all of them
//! send the same values in their measuring blocks. [`VagObd`] reads those
//! and answers as the car would have, so every page that knows OBD shows
//! them.
//!
//! Only reads: measuring blocks and the fault memory. What a unit does not
//! send stays unanswered, it is never made up. The readiness of the exhaust
//! monitors (PID 01) and freeze frames are not in the measuring blocks.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use caruspex_data::vag_faults::vag_code_to_p_code;
use caruspex_i18n::l;
use caruspex_link::ObdSource;

use crate::kwp1281::{Ecu, MeasuringValue};
use crate::kwp2000::KLineProtocol;
use crate::vag_kline::VagDiagnosis;

/// Opens the way to the car anew: the cable was lent to another page, or
/// the unit closed the session.
pub type VagOpener = Box<dyn FnMut() -> Result<Box<dyn VagDiagnosis>, String> + Send>;

/// The values of one block serve all PIDs of a round. A block takes about
/// 150 ms, a round has up to four.
const FRESH: Duration = Duration::from_millis(700);
/// The pause after a wake-up that failed. It takes seconds, and a car with
/// the ignition off would keep every page waiting.
const RETRY: Duration = Duration::from_secs(5);

/// What a field has to be to count as the value. The place alone is no
/// proof: a diesel has the pedal where a petrol engine has the load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Speed,
    Temperature,
    Voltage,
    Percent,
    Pressure,
    AirMass,
    RoadSpeed,
}

impl Kind {
    fn fits(self, value: &MeasuringValue) -> bool {
        let unit = value.unit.as_str();
        value.valid
            && match self {
                Self::Speed => unit == "1/min",
                Self::Temperature => unit == l("Grad C", "deg C"),
                Self::Voltage => unit == "V",
                Self::Percent => unit == "%",
                Self::Pressure => unit == "mbar",
                Self::AirMass => unit == "g/s",
                Self::RoadSpeed => unit == "km/h",
            }
    }
}

/// Where a PID stands: block, field (from 0), kind of the field, and the
/// fields that have to be there as well for the block to be the known one.
struct Place {
    pid: u8,
    group: u8,
    field: usize,
    kind: Kind,
    beside: &'static [(usize, Kind)],
}

const fn place(
    pid: u8,
    group: u8,
    field: usize,
    kind: Kind,
    beside: &'static [(usize, Kind)],
) -> Place {
    Place {
        pid,
        group,
        field,
        kind,
        beside,
    }
}

/// The blocks 001 to 005 as the petrol engines of the K-line era have them.
/// Read on a VW Golf IV 1.6 (Marelli 4MV, 036906034CN) on 2026-12-30; where
/// it sends the pressure in block 003, engines with an air mass meter send
/// that. The first place that fits counts.
///
/// The throttle and the ignition angle of block 003 are left out: the 4MV
/// sends both in plain degrees, and OBD wants a percentage of the one and a
/// sign for the other that nobody has compared yet.
const PLACES: [Place; 10] = [
    place(0x0C, 4, 0, Kind::Speed, &[]),
    place(0x0C, 1, 0, Kind::Speed, &[]),
    place(
        0x05,
        4,
        2,
        Kind::Temperature,
        &[(0, Kind::Speed), (1, Kind::Voltage)],
    ),
    // Without block 004; the trim beside it tells a petrol engine.
    place(
        0x05,
        1,
        1,
        Kind::Temperature,
        &[(0, Kind::Speed), (2, Kind::Percent)],
    ),
    place(
        0x0F,
        4,
        3,
        Kind::Temperature,
        &[(0, Kind::Speed), (1, Kind::Voltage)],
    ),
    place(0x42, 4, 1, Kind::Voltage, &[(0, Kind::Speed)]),
    place(
        0x04,
        5,
        1,
        Kind::Percent,
        &[(0, Kind::Speed), (2, Kind::RoadSpeed)],
    ),
    place(0x0D, 5, 2, Kind::RoadSpeed, &[(0, Kind::Speed)]),
    place(0x0B, 3, 1, Kind::Pressure, &[(0, Kind::Speed)]),
    place(0x10, 3, 1, Kind::AirMass, &[(0, Kind::Speed)]),
];

impl Place {
    fn value(&self, block: &[MeasuringValue]) -> Option<f64> {
        let fits = |field: usize, kind: Kind| block.get(field).filter(|v| kind.fits(v));
        self.beside
            .iter()
            .all(|&(field, kind)| fits(field, kind).is_some())
            .then(|| fits(self.field, self.kind).map(|v| v.value))
            .flatten()
    }
}

/// The data bytes of a PID (SAE J1979), limited to what they can say.
fn encode(pid: u8, value: f64) -> Vec<u8> {
    let byte = |v: f64| vec![v.round().clamp(0.0, 255.0) as u8];
    let word = |v: f64| {
        (v.round().clamp(0.0, 65535.0) as u16)
            .to_be_bytes()
            .to_vec()
    };
    match pid {
        0x04 => byte(value * 255.0 / 100.0),
        0x05 | 0x0F => byte(value + 40.0),
        0x0B => byte(value / 10.0),
        0x0C => word(value * 4.0),
        0x10 => word(value * 100.0),
        0x42 => word(value * 1000.0),
        _ => byte(value),
    }
}

/// Where a value of the connection comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueSource {
    pub pid: u8,
    /// The measuring block it is read from.
    pub group: u8,
    /// Whether it is the quantity SAE J1979 means by the PID. The load is
    /// not: J1979 has a formula for it, and no free source says how the
    /// unit gets the one of block 005. No rule may judge such a value.
    pub standard: bool,
}

/// "P1564" as the two bytes of a trouble code.
fn code_bytes(p_code: &str) -> Option<[u8; 2]> {
    let digits = p_code.strip_prefix('P')?;
    u16::from_str_radix(digits, 16).ok().map(u16::to_be_bytes)
}

/// The engine unit as a source of OBD answers. It keeps its session, wakes
/// the unit again when it was closed, and lets go of the cable while
/// another page needs it.
pub struct VagObd {
    open: VagOpener,
    unit: Option<Box<dyn VagDiagnosis>>,
    protocol: String,
    identification: Vec<String>,
    /// Index into [`PLACES`] per PID the unit was seen to send.
    found: BTreeMap<u8, usize>,
    blocks: BTreeMap<u8, (Instant, Vec<MeasuringValue>)>,
    paused: bool,
    lost: bool,
    failed_at: Option<Instant>,
}

impl VagObd {
    /// Wakes the engine unit and looks which values it sends.
    pub fn connect(open: VagOpener) -> Result<Self, String> {
        let mut me = Self {
            open,
            unit: None,
            protocol: String::new(),
            identification: Vec::new(),
            found: BTreeMap::new(),
            blocks: BTreeMap::new(),
            paused: false,
            lost: false,
            failed_at: None,
        };
        me.wake()?;
        if let Some(unit) = &me.unit {
            // The cable in front: the program shows this as the protocol of
            // the connection, and the cable says what it can do.
            me.protocol = match unit.protocol() {
                KLineProtocol::Kwp2000 => "KKL / KWP2000",
                _ => "KKL / KWP1281",
            }
            .to_string();
            me.identification = unit
                .identification()
                .iter()
                .map(|line| line.trim().to_string())
                .collect();
        }
        for (index, place) in PLACES.iter().enumerate() {
            if me.found.contains_key(&place.pid) {
                continue;
            }
            // A block the unit does not have may end the session; the next
            // one wakes it again.
            if me
                .block(place.group)
                .is_some_and(|b| place.value(b).is_some())
            {
                me.found.insert(place.pid, index);
            }
        }
        if me.found.is_empty() {
            return Err(l(
                "Das Motorsteuergerät antwortet, sendet aber keine Messwerte, die Caruspex kennt.",
                "The engine control unit answers but sends no measuring values Caruspex knows.",
            )
            .to_string());
        }
        Ok(me)
    }

    pub fn identification(&self) -> &[String] {
        &self.identification
    }

    /// Where the values come from that this unit sends, by PID.
    pub fn sources(&self) -> Vec<ValueSource> {
        self.found
            .iter()
            .map(|(&pid, &index)| ValueSource {
                pid,
                group: PLACES[index].group,
                standard: pid != 0x04,
            })
            .collect()
    }

    /// Lets go of the cable. Nothing answers until [`Self::resume`].
    pub fn pause(&mut self) {
        self.paused = true;
        self.sign_off();
    }

    /// The cable is free again; the next request wakes the unit.
    pub fn resume(&mut self) {
        self.paused = false;
        self.failed_at = None;
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    /// Keeps an open session open. Does not wake a unit that closed it.
    pub fn keep_alive(&mut self) {
        if let Some(unit) = self.unit.as_mut()
            && unit.keep_alive().is_err()
        {
            self.lost |= unit.lost();
            self.sign_off();
        }
    }

    fn sign_off(&mut self) {
        self.blocks.clear();
        // The port closes with the drop, before anybody opens it again.
        if let Some(mut unit) = self.unit.take() {
            unit.disconnect();
        }
    }

    fn wake(&mut self) -> Result<(), String> {
        self.sign_off();
        let result = (self.open)().and_then(|mut unit| {
            // Some units miss the first wake-up.
            if unit.connect(Ecu::Engine).is_err() && !unit.lost() {
                unit.connect(Ecu::Engine)?;
            }
            Ok(unit)
        });
        match result {
            Ok(unit) => {
                self.unit = Some(unit);
                self.failed_at = None;
                Ok(())
            }
            Err(error) => {
                self.failed_at = Some(Instant::now());
                Err(error)
            }
        }
    }

    /// The unit with an open session, woken when needed.
    fn unit(&mut self) -> Option<&mut Box<dyn VagDiagnosis>> {
        if self.paused || self.lost {
            return None;
        }
        if !self.unit.as_ref().is_some_and(|u| u.connected()) {
            if self.unit.as_mut().is_some_and(|u| u.lost()) {
                self.lost = true;
                return None;
            }
            if self.failed_at.is_some_and(|at| at.elapsed() < RETRY) {
                return None;
            }
            self.wake().ok()?;
        }
        self.unit.as_mut()
    }

    fn block(&mut self, group: u8) -> Option<&[MeasuringValue]> {
        if self.lost {
            return None;
        }
        let fresh = |at: &Instant| at.elapsed() < FRESH;
        if !self.blocks.get(&group).is_some_and(|(at, _)| fresh(at)) {
            self.blocks.remove(&group);
            let values = self.unit()?.read_group(group).ok()?;
            self.blocks.insert(group, (Instant::now(), values));
        }
        self.blocks.get(&group).map(|(_, values)| values.as_slice())
    }

    fn value(&mut self, pid: u8) -> Option<f64> {
        let place = &PLACES[*self.found.get(&pid)?];
        place.value(self.block(place.group)?)
    }

    /// The bits of the 32 PIDs after `base`; the last one says that a later
    /// range has some too.
    fn supported(&self, base: u8) -> Option<[u8; 4]> {
        let mut bits = 0u32;
        for &pid in self.found.keys() {
            let end = base.checked_add(0x20)?;
            if pid > base && pid <= end {
                bits |= 1 << (end - pid);
            } else if pid > end {
                bits |= 1;
            }
        }
        (base == 0 || bits != 0).then(|| bits.to_be_bytes())
    }

    fn live(&mut self, pid: u8) -> Vec<Vec<u8>> {
        let data = if pid.is_multiple_of(0x20) {
            // Says nothing about the car as long as nobody can ask it.
            if self.unit().is_none() {
                return Vec::new();
            }
            self.supported(pid).map(|bits| bits.to_vec())
        } else {
            self.value(pid).map(|value| encode(pid, value))
        };
        data.map(|data| [vec![0x41, pid], data].concat())
            .into_iter()
            .collect()
    }

    /// The fault memory as stored trouble codes (03). An intermittent entry is
    /// stored as well: it says that the fault is not there right now, while a
    /// pending code (07) is one the unit has not confirmed yet. These units
    /// know no such state, so that list is always empty. VAG numbers without
    /// a P-code have no place there; the list is refused then, since a list
    /// without them would say that the memory is empty.
    fn codes(&mut self, service: u8) -> Vec<Vec<u8>> {
        let Some(faults) = self.unit().and_then(|u| u.read_faults().ok()) else {
            return Vec::new();
        };
        let mut codes = Vec::new();
        for fault in faults.iter().filter(|_| service == 0x03) {
            match code_bytes(&vag_code_to_p_code(fault.code)) {
                Some(code) => codes.push(code),
                // "Conditions not correct" (ISO 14230-3).
                None => return vec![vec![0x7F, service, 0x22]],
            }
        }
        if codes.is_empty() {
            codes.push([0, 0]);
        }
        codes
            .chunks(3)
            .map(|part| {
                let mut message = vec![service | 0x40];
                message.extend(part.iter().flatten());
                message.resize(7, 0);
                message
            })
            .collect()
    }
}

impl ObdSource for VagObd {
    fn request(&mut self, request: &[u8]) -> Vec<Vec<u8>> {
        match *request {
            [0x01, pid] => self.live(pid),
            [service @ (0x03 | 0x07)] => self.codes(service),
            _ => Vec::new(),
        }
    }

    fn voltage(&mut self) -> Option<f64> {
        self.value(0x42)
    }

    fn protocol(&self) -> String {
        self.protocol.clone()
    }

    fn lost(&mut self) -> bool {
        self.lost |= self.unit.as_mut().is_some_and(|u| u.lost());
        self.lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kwp1281::{Kwp1281Fault, decode_measurement};
    use std::sync::{Arc, Mutex};

    type Block = [u8; 12];

    /// The car behind the cable, shared by all sessions with it.
    #[derive(Default)]
    struct Car {
        blocks: BTreeMap<u8, Block>,
        faults: Vec<(i32, bool)>,
        /// Wake-ups that fail from now on.
        deaf: usize,
        /// The unit has closed the session.
        closed: bool,
        gone: bool,
        opened: usize,
        in_use: usize,
        wakes: usize,
        reads: Vec<u8>,
    }

    type Shared = Arc<Mutex<Car>>;

    struct Unit(Shared, bool);

    impl Drop for Unit {
        fn drop(&mut self) {
            self.0.lock().unwrap().in_use -= 1;
        }
    }

    impl VagDiagnosis for Unit {
        fn connect(&mut self, ecu: Ecu) -> Result<(), String> {
            assert_eq!(ecu, Ecu::Engine);
            let mut car = self.0.lock().unwrap();
            car.wakes += 1;
            if car.deaf > 0 {
                car.deaf -= 1;
                return Err("silent".into());
            }
            car.closed = false;
            self.1 = true;
            Ok(())
        }
        fn disconnect(&mut self) {
            self.1 = false;
        }
        fn connected(&self) -> bool {
            self.1 && !self.0.lock().unwrap().closed
        }
        fn protocol(&self) -> KLineProtocol {
            KLineProtocol::Kwp1281
        }
        fn protocol_name(&self) -> &'static str {
            "KWP1281"
        }
        fn identification(&self) -> Vec<String> {
            vec!["036906034CN ".into()]
        }
        fn read_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String> {
            let car = self.0.lock().unwrap();
            Ok(car
                .faults
                .iter()
                .map(|&(code, sporadic)| Kwp1281Fault {
                    code,
                    sporadic,
                    ..Kwp1281Fault::default()
                })
                .collect())
        }
        fn read_group(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
            let mut car = self.0.lock().unwrap();
            car.reads.push(group);
            let block = car.blocks.get(&group).ok_or("no such block")?;
            Ok(block
                .chunks(3)
                .map(|f| decode_measurement(f[0], f[1], f[2]))
                .collect())
        }
        fn keep_alive(&mut self) -> Result<(), String> {
            if self.connected() {
                Ok(())
            } else {
                Err("closed".into())
            }
        }
        fn lost(&mut self) -> bool {
            self.0.lock().unwrap().gone
        }
        // Whatever would change something in the car must never be called.
        fn clear_faults(&mut self) -> Result<(), String> {
            panic!("clears")
        }
        fn basic_setting(&mut self, _: u8) -> Result<Vec<MeasuringValue>, String> {
            panic!("basic setting")
        }
        fn read_adaptation(&mut self, _: u8) -> Result<i32, String> {
            panic!("adaptation")
        }
        fn actuator_test(&mut self) -> Result<String, String> {
            panic!("actuator test")
        }
    }

    /// The Golf IV 1.6 at a cold idle. The values are those of the car, the
    /// bytes are made up to give them.
    fn golf() -> Shared {
        let car = Car {
            blocks: BTreeMap::from([
                (1, [1, 50, 115, 0x1A, 50, 63, 0x14, 128, 129, 0x10, 0, 30]),
                (3, [1, 50, 115, 0x12, 100, 90, 0x09, 10, 153, 0x09, 10, 167]),
                (4, [1, 50, 115, 6, 138, 100, 0x1A, 50, 63, 0x1A, 50, 61]),
                (5, [1, 50, 115, 2, 141, 100, 7, 100, 0, 0x10, 0, 5]),
            ]),
            ..Car::default()
        };
        Arc::new(Mutex::new(car))
    }

    fn opener(car: &Shared) -> VagOpener {
        let car = car.clone();
        Box::new(move || {
            let mut inside = car.lock().unwrap();
            // A serial port opens once at a time.
            assert_eq!(inside.in_use, 0);
            inside.opened += 1;
            inside.in_use += 1;
            Ok(Box::new(Unit(car.clone(), false)))
        })
    }

    fn connected(car: &Shared) -> VagObd {
        VagObd::connect(opener(car)).expect("connects")
    }

    fn ask(obd: &mut VagObd, pid: u8) -> Vec<u8> {
        let answers = obd.request(&[0x01, pid]);
        answers.first().map(|a| a[2..].to_vec()).unwrap_or_default()
    }

    #[test]
    fn the_golf_answers_the_pids_its_blocks_have() {
        let mut obd = connected(&golf());
        assert_eq!(ask(&mut obd, 0x0C), (1150u16 * 4).to_be_bytes());
        assert_eq!(ask(&mut obd, 0x05), [53]);
        assert_eq!(ask(&mut obd, 0x0F), [51]);
        assert_eq!(ask(&mut obd, 0x42), 13800u16.to_be_bytes());
        assert_eq!(ask(&mut obd, 0x0B), [36]);
        assert_eq!(ask(&mut obd, 0x04), [72]);
        assert_eq!(ask(&mut obd, 0x0D), [0]);
        assert_eq!(obd.voltage().map(|v| (v * 10.0).round()), Some(138.0));
        // No air mass meter, no readiness, no freeze frame, nothing written.
        assert!(ask(&mut obd, 0x10).is_empty());
        assert!(ask(&mut obd, 0x01).is_empty());
        assert!(obd.request(&[0x02, 0x02, 0x00]).is_empty());
        assert!(obd.request(&[0x04]).is_empty());
    }

    #[test]
    fn the_supported_list_names_exactly_these() {
        let mut obd = connected(&golf());
        // 04, 05, 0B, 0C, 0D, 0F, and more in a later range.
        assert_eq!(ask(&mut obd, 0x00), [0x18, 0x3A, 0x00, 0x01]);
        assert_eq!(ask(&mut obd, 0x20), [0x00, 0x00, 0x00, 0x01]);
        assert_eq!(ask(&mut obd, 0x40), [0x40, 0x00, 0x00, 0x00]);
        assert!(ask(&mut obd, 0x60).is_empty());
        assert!(ask(&mut obd, 0xE0).is_empty());
    }

    #[test]
    fn one_round_reads_a_block_once() {
        let car = golf();
        let mut obd = connected(&car);
        obd.blocks.clear();
        car.lock().unwrap().reads.clear();
        for pid in [0x05, 0x0C, 0x0F, 0x42] {
            assert!(!ask(&mut obd, pid).is_empty());
        }
        assert_eq!(car.lock().unwrap().reads, [4]);
    }

    #[test]
    fn a_block_with_other_fields_is_not_taken_for_the_known_one() {
        // As in a diesel: pedal, a bit field, no voltage in block 004.
        let car = golf();
        {
            let mut inside = car.lock().unwrap();
            inside.blocks = BTreeMap::from([
                (1, [1, 50, 115, 0x27, 50, 63, 6, 100, 20, 5, 10, 190]),
                (4, [1, 50, 115, 4, 20, 100, 5, 10, 190, 0x17, 50, 61]),
                (5, [1, 50, 115, 2, 141, 100, 0x10, 0, 0, 5, 10, 190]),
            ]);
        }
        let obd = connected(&car);
        assert_eq!(obd.found.keys().copied().collect::<Vec<_>>(), [0x0C]);
    }

    #[test]
    fn every_value_says_where_it_comes_from() {
        let sources = connected(&golf()).sources();
        let of = |pid: u8| sources.iter().find(|s| s.pid == pid).unwrap();
        assert_eq!((of(0x0B).group, of(0x0B).standard), (3, true));
        assert_eq!((of(0x04).group, of(0x04).standard), (5, false));
        assert_eq!(sources.iter().filter(|s| !s.standard).count(), 1);
    }

    #[test]
    fn faults_become_trouble_codes() {
        let car = golf();
        let mut obd = connected(&car);
        // The empty memory is an answer, not silence.
        assert_eq!(obd.request(&[0x03]), [vec![0x43, 0, 0, 0, 0, 0, 0]]);
        car.lock().unwrap().faults = vec![(17972, true), (16684, false)];
        assert_eq!(
            obd.request(&[0x03]),
            [vec![0x43, 0x15, 0x64, 0x03, 0x00, 0, 0]],
            "P1564 is intermittent, and stored like P0300"
        );
        assert_eq!(obd.request(&[0x07]), [vec![0x47, 0, 0, 0, 0, 0, 0]]);
        // A number that is no P-code must not look like an empty memory.
        car.lock().unwrap().faults = vec![(532, false)];
        assert_eq!(obd.request(&[0x03]), [vec![0x7F, 0x03, 0x22]]);
    }

    #[test]
    fn more_than_three_codes_take_several_messages() {
        let car = golf();
        car.lock().unwrap().faults = (0..4).map(|i| (16684 + i, false)).collect();
        let answers = connected(&car).request(&[0x03]);
        assert_eq!(answers.len(), 2);
        assert!(answers.iter().all(|a| a.len() == 7));
    }

    #[test]
    fn a_closed_session_comes_back_and_the_cable_can_be_lent() {
        let car = golf();
        let mut obd = connected(&car);
        car.lock().unwrap().closed = true;
        obd.blocks.clear();
        assert!(!ask(&mut obd, 0x0C).is_empty());
        assert_eq!(car.lock().unwrap().opened, 2);

        obd.pause();
        assert_eq!(car.lock().unwrap().in_use, 0);
        assert!(ask(&mut obd, 0x0C).is_empty());
        assert!(ask(&mut obd, 0x00).is_empty());
        assert!(!obd.lost());
        obd.resume();
        assert!(!ask(&mut obd, 0x0C).is_empty());
        assert_eq!(car.lock().unwrap().in_use, 1);
    }

    #[test]
    fn a_missed_wake_up_is_tried_once_more_and_then_left_for_a_while() {
        let car = golf();
        car.lock().unwrap().deaf = 1;
        let mut obd = connected(&car);
        assert_eq!(car.lock().unwrap().wakes, 2);

        // Ignition off: one try, then the pages get their "no answer" at once.
        {
            let mut inside = car.lock().unwrap();
            inside.closed = true;
            inside.deaf = 100;
        }
        obd.blocks.clear();
        for _ in 0..5 {
            assert!(ask(&mut obd, 0x0C).is_empty());
        }
        assert_eq!(car.lock().unwrap().wakes, 4);
        assert!(!obd.lost());
    }

    #[test]
    fn a_pulled_cable_is_noticed() {
        let car = golf();
        let mut obd = connected(&car);
        car.lock().unwrap().gone = true;
        assert!(obd.lost());
        assert!(ask(&mut obd, 0x0C).is_empty());
    }

    #[test]
    fn a_silent_car_does_not_connect() {
        let car = golf();
        car.lock().unwrap().deaf = 100;
        assert_eq!(VagObd::connect(opener(&car)).err(), Some("silent".into()));
    }
}
