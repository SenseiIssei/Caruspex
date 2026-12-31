//! A single entry point to both VAG protocols on the K-line.
//!
//! After the wake-up address, the key bytes reveal whether the control unit
//! speaks the old block protocol KWP1281 or the newer KWP2000. The Audi A2
//! sits right on this boundary: the 1.4 with port injection mostly still
//! KWP1281, the 1.6 FSI with its Bosch MED mostly already KWP2000. Whoever
//! operates the software should not have to know this.

use std::collections::HashMap;

use caruspex_i18n::l;
use caruspex_link::timing::sleep_ms;
use caruspex_link::{ByteStream, LineParity};

use crate::kwp1281::{Ecu, KLineLog, Kwp1281, Kwp1281Fault, MeasuringValue, ecu_name};
use crate::kwp2000::{
    KLineProtocol, Kwp2000, WakeFailure, no_basic_setting, protocol_label, wake_up_kline_detailed,
};

/// Baud rates after the wake-up address, in the usual order (the ABS is the
/// exception, see `first_baud`). Most VAG units of the K-line era talk at
/// 9600 baud, some engine units (the ME7 of the Audi A6 C5 1.8T and TT 8N,
/// issues 69 and 72) at 10400. 4800 is not among them: it is only tried when
/// the garbled sync byte says so, see `rate_after_garbled`.
pub const KLINE_BAUDS: [u32; 2] = [9600, 10400];

/// The rate of the Climatronic of the Audi TT 8N and A6 C5 (issue 136).
const SLOW_BAUD: u32 = 4800;

/// The rate to try after `ecu` answered `sync` instead of 0x55 at `baud`.
/// A 0x55 sent at 4800 baud has bits twice as long, so a line at 9600 reads
/// every bit two times: 0x66. At 10400 it comes out as 0xC6 or 0xE6, since
/// one sample falls right on the edge between two bits. 0x66 and 0xC6 were
/// seen on the Climatronic of two cars (issue 136), at 9600 also 0x06 with
/// the upper bits lost. A 0x55 at 9600 or 10400 heard at the other of the
/// two gives none of them (0x95 or 0xB5), so any other byte leads to the
/// other usual rate.
pub fn rate_after_garbled(baud: u32, sync: u8) -> u32 {
    match (baud, sync) {
        (9600, 0x66 | 0x06) | (10400, 0xC6 | 0xE6) => SLOW_BAUD,
        _ => KLINE_BAUDS.into_iter().find(|&b| b != baud).unwrap_or(baud),
    }
}

/// The rate to try after a device that does the wake-up itself (J2534) said
/// that `ecu` stayed silent at `baud`: it reports a sync byte it could not
/// read the same way. On a plain cable silence says nothing about the rate.
fn rate_after_silence(ecu: Ecu, baud: u32) -> u32 {
    let usual = KLINE_BAUDS.into_iter().find(|&b| b != baud);
    second_round_baud(ecu)
        .filter(|&b| b != baud)
        .or(usual)
        .unwrap_or(baud)
}

/// VAG units listen for a new address about two and a half seconds after a
/// failed one (the same pause as the guided first test).
const REST_AFTER_FAIL_MS: u64 = 2600;

/// A KWP2000 unit gives a session up after P3max = 5 s without a request
/// (ISO 14230-2). The MK60 ABS of the Audi TT 8N (issues 69 and 72) did not
/// hear a second address 2.6 s after a garbled answer, most likely because
/// it counted itself as connected, so a unit that fell silent after one is
/// left alone for longer than that before the last try.
const REST_AFTER_SESSION_MS: u64 = 5500;

/// The baud rate to try first for `ecu`. The ABS units
/// seen so far (MK60 of the Audi TT 8N, Audi A6 C5) talk at 10400, and the
/// MK60 does not take a second address soon after one at the wrong rate.
pub fn first_baud(ecu: Ecu) -> u32 {
    if ecu == Ecu::Abs {
        10400
    } else {
        KLINE_BAUDS[0]
    }
}

/// A VAG control unit session, whichever way it travels: the K-line
/// ([`VagKLine`], KWP1281 or KWP2000) or TP 2.0 on CAN
/// ([`crate::vag_tp20::VagTp20`]). The app's KKL pages and the scan of all
/// units work through this.
pub trait VagDiagnosis: Send {
    fn connect(&mut self, ecu: Ecu) -> Result<(), String>;
    fn disconnect(&mut self);
    fn connected(&self) -> bool;
    fn protocol(&self) -> KLineProtocol;
    fn protocol_name(&self) -> &'static str;
    fn identification(&self) -> Vec<String>;
    fn read_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String>;
    fn clear_faults(&mut self) -> Result<(), String>;
    fn read_group(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String>;
    /// KWP1281 only, see [`no_basic_setting`].
    fn basic_setting(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String>;
    /// Whether the last [`VagDiagnosis::connect`] heard the unit at all. If
    /// it failed all the same, the unit is fitted and the start went wrong.
    fn heard(&self) -> bool {
        self.connected()
    }
    /// The way to the car is known to be gone (cable pulled): a unit that
    /// stays silent from then on was never asked.
    fn lost(&mut self) -> bool {
        false
    }
    /// Keeps the session open while nothing else is asked.
    fn keep_alive(&mut self) -> Result<(), String>;
    fn read_adaptation(&mut self, channel: u8) -> Result<i32, String>;
    fn actuator_test(&mut self) -> Result<String, String>;
    /// Wakes `ecu` at `baud` first next time, see
    /// [`VagKLine::try_first_at`]. False where the way has no baud rate to
    /// choose (TP 2.0 on CAN), so the caller knows a second round there
    /// would only ask the same thing again.
    fn try_first_at(&mut self, _ecu: Ecu, _baud: u32) -> bool {
        false
    }
    /// The baud rate `ecu` answered at, `None` where there is none to choose.
    fn baud_of(&self, _ecu: Ecu) -> Option<u32> {
        None
    }
}

/// The baud rate of the second try a unit gets at the end of a scan of all
/// units when it stayed silent, `None` for one try only.
///
/// Engine and ABS are in every VAG car of the K-line era (issue 133: on an
/// Audi TT 8N the ME7 engine and the MK60 ABS stayed silent in the scan and
/// answered at 10400 baud right after). The Climatronic of an Audi A6 C5
/// did the same and talks at 4800 (issue 69); a car without one pays for it
/// with one more wake-up. The other units get no second try.
pub fn second_round_baud(ecu: Ecu) -> Option<u32> {
    match ecu {
        Ecu::Engine | Ecu::Abs => Some(10400),
        Ecu::AirConditioning => Some(SLOW_BAUD),
        _ => None,
    }
}

/// Who holds the stream right now.
enum Link<S: ByteStream> {
    Idle(S),
    Old(Kwp1281<S>),
    Modern(Kwp2000<S>),
}

fn not_connected() -> String {
    l("Nicht verbunden", "Not connected").to_string()
}

/// Both VAG K-line protocols behind one interface. Owns the byte stream;
/// dropping it signs off from the control unit, [`VagKLine::into_stream`]
/// does the same and hands the stream back.
pub struct VagKLine<S: ByteStream> {
    // Always Some, except while a protocol is being swapped and after
    // into_stream.
    link: Option<Link<S>>,
    log: Option<KLineLog>,
    protocol: KLineProtocol,
    /// Try the other baud rate when a unit answers with a garbled sync
    /// byte; see [`VagKLine::set_baud_fallback`].
    baud_fallback: bool,
    /// The baud rate each address last answered at, tried first next time.
    bauds: HashMap<u8, u32>,
    /// See [`VagDiagnosis::heard`].
    heard: bool,
}

impl<S: ByteStream> VagKLine<S> {
    pub fn new(stream: S, log: Option<KLineLog>) -> Self {
        Self {
            link: Some(Link::Idle(stream)),
            log,
            protocol: KLineProtocol::Unknown,
            baud_fallback: false,
            bauds: HashMap::new(),
            heard: false,
        }
    }

    /// With the fallback on, a wake-up that brings a garbled sync byte is
    /// repeated at the baud rate that byte points to: the other one of
    /// [`KLINE_BAUDS`], or 4800 (once more after a longer rest if the unit
    /// then stays silent). The rate that worked is kept per address. Off by
    /// default: the guided first test steers the baud rate itself and wants
    /// one wake-up per call. Needs a stream that can switch its line
    /// ([`ByteStream::set_line`]).
    pub fn set_baud_fallback(&mut self, on: bool) {
        self.baud_fallback = on;
    }

    /// The baud rate `ecu` answered at, if it answered since the fallback
    /// was switched on.
    pub fn baud_of(&self, ecu: Ecu) -> Option<u32> {
        self.bauds.get(&ecu.address()).copied()
    }

    /// Wakes `ecu` at `baud` first next time, as if it had answered there
    /// before. For the second round of a scan (issue 133): a unit that
    /// stayed silent says nothing about its rate, so it is the one of
    /// [`second_round_baud`]. A garbled answer still leads to the other
    /// rate. False without the baud fallback, where the caller picks it.
    pub fn try_first_at(&mut self, ecu: Ecu, baud: u32) -> bool {
        if self.baud_fallback {
            self.bauds.insert(ecu.address(), baud);
        }
        self.baud_fallback
    }

    /// The baud rate to try first for `ecu`: the rate it answered at before,
    /// otherwise the usual one for its address.
    fn baud_for(&self, ecu: Ecu) -> u32 {
        let known = self.bauds.get(&ecu.address()).copied();
        known.unwrap_or_else(|| first_baud(ecu))
    }

    /// Wakes `ecu`, with the baud fallback in up to three tries: the likely
    /// rate, the other one if the answer came garbled, and that one again
    /// after a long rest if the unit then said nothing. It is there, it
    /// answered before. A device that does the wake-up itself (J2534) gets
    /// two tries, as its silence may be a wrong rate.
    fn wake(&mut self, stream: &mut S, ecu: Ecu) -> Result<(u8, u8, KLineProtocol), String> {
        self.heard = false;
        if !self.baud_fallback {
            let found = wake_up_kline_detailed(stream, ecu, self.log.as_ref(), false);
            self.heard = !matches!(found, Err(WakeFailure::Silent(_)));
            return found.map_err(WakeFailure::into_text);
        }
        let plain_cable = stream.tells_wrong_rate();
        let mut baud = self.baud_for(ecu);
        let rests = [0, REST_AFTER_FAIL_MS, REST_AFTER_SESSION_MS];
        let mut garbled: Option<String> = None;
        for (index, rest_ms) in rests.into_iter().enumerate() {
            sleep_ms(rest_ms);
            // A line that cannot switch gets one wake-up as it is.
            let switched = stream.set_line(baud, LineParity::None);
            // The last try takes the key bytes as they are.
            let check_key = switched && index + 1 < rests.len();
            let found = wake_up_kline_detailed(stream, ecu, self.log.as_ref(), check_key);
            self.heard |= !matches!(found, Err(WakeFailure::Silent(_)));
            let failure = match found {
                Ok(found) => {
                    if switched {
                        self.bauds.insert(ecu.address(), baud);
                    }
                    return Ok(found);
                }
                Err(failure) => failure,
            };
            let next = match failure {
                WakeFailure::WrongSync(sync, _) if switched && index == 0 => {
                    Some(rate_after_garbled(baud, sync))
                }
                // Issue 605: an airbag unit at 10400 sent 01 0A, and 01 8A
                // at 9600 in the next four tries.
                WakeFailure::WrongKey(_) => KLINE_BAUDS.into_iter().find(|&other| other != baud),
                WakeFailure::Silent(_) if switched && index == 0 && !plain_cable => {
                    Some(rate_after_silence(ecu, baud))
                }
                WakeFailure::Silent(_) | WakeFailure::Other(_)
                    if switched && index == 1 && garbled.is_some() =>
                {
                    Some(baud)
                }
                _ => None,
            };
            let text = failure.into_text();
            let Some(next) = next else {
                // That the unit did answer once says more than the silence
                // afterwards.
                return Err(garbled.unwrap_or(text));
            };
            self.log(&format!(
                "{}: {text}; {}{next}{}",
                ecu_name(ecu),
                l("neuer Versuch mit ", "trying again at "),
                l(" Baud", " baud")
            ));
            if self.heard {
                garbled.get_or_insert(text);
            }
            baud = next;
        }
        unreachable!("the last try returns")
    }

    fn log(&self, line: &str) {
        if let Some(log) = &self.log {
            log(line);
        }
    }

    pub fn stream(&self) -> &S {
        match self.link.as_ref().expect("stream present") {
            Link::Idle(s) => s,
            Link::Old(k) => k.stream(),
            Link::Modern(k) => k.stream(),
        }
    }

    pub fn stream_mut(&mut self) -> &mut S {
        match self.link.as_mut().expect("stream present") {
            Link::Idle(s) => s,
            Link::Old(k) => k.stream_mut(),
            Link::Modern(k) => k.stream_mut(),
        }
    }

    /// Signs off and hands the stream back.
    pub fn into_stream(mut self) -> S {
        self.disconnect();
        match self.link.take().expect("stream present") {
            Link::Idle(s) => s,
            Link::Old(k) => k.into_stream(),
            Link::Modern(k) => k.into_stream(),
        }
    }

    fn take_stream(&mut self) -> S {
        match self.link.take().expect("stream present") {
            Link::Idle(s) => s,
            Link::Old(k) => k.into_stream(),
            Link::Modern(k) => k.into_stream(),
        }
    }

    pub fn connect(&mut self, ecu: Ecu) -> Result<(), String> {
        self.disconnect();

        let mut stream = self.take_stream();
        let found = self.wake(&mut stream, ecu);
        let (key1, key2, protocol) = match found {
            Ok(found) => found,
            Err(error) => {
                self.link = Some(Link::Idle(stream));
                self.protocol = KLineProtocol::Unknown;
                return Err(error);
            }
        };
        self.protocol = protocol;

        if protocol == KLineProtocol::Kwp1281 {
            let mut old = Kwp1281::new(stream, self.log.clone());
            if let Err(error) = old.attach(ecu) {
                self.link = Some(Link::Idle(old.into_stream()));
                return Err(error);
            }
            self.link = Some(Link::Old(old));
            return Ok(());
        }

        let mut modern = Kwp2000::new(stream, self.log.clone());
        if let Err(error) = modern.start(ecu, key1, key2) {
            self.link = Some(Link::Idle(modern.into_stream()));
            return Err(error);
        }
        self.link = Some(Link::Modern(modern));
        Ok(())
    }

    pub fn disconnect(&mut self) {
        match self.link.take() {
            Some(Link::Old(mut old)) => {
                old.disconnect();
                self.link = Some(Link::Idle(old.into_stream()));
            }
            Some(Link::Modern(mut modern)) => {
                modern.stop();
                self.link = Some(Link::Idle(modern.into_stream()));
            }
            other => self.link = other,
        }
        self.protocol = KLineProtocol::Unknown;
    }

    pub fn connected(&self) -> bool {
        match &self.link {
            Some(Link::Old(old)) => old.connected(),
            Some(Link::Modern(modern)) => modern.started(),
            _ => false,
        }
    }

    pub fn protocol(&self) -> KLineProtocol {
        self.protocol
    }

    pub fn protocol_name(&self) -> &'static str {
        protocol_label(self.protocol)
    }

    pub fn identification(&self) -> Vec<String> {
        match &self.link {
            Some(Link::Old(old)) => old.identification().to_vec(),
            Some(Link::Modern(modern)) => modern.identification().to_vec(),
            _ => Vec::new(),
        }
    }

    // --- Supported by both protocols ----------------------------------------

    pub fn read_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String> {
        match &mut self.link {
            Some(Link::Old(old)) => old.read_faults(),
            Some(Link::Modern(modern)) => modern.read_faults(),
            _ => Err(not_connected()),
        }
    }

    pub fn clear_faults(&mut self) -> Result<(), String> {
        match &mut self.link {
            Some(Link::Old(old)) => old.clear_faults(),
            Some(Link::Modern(modern)) => modern.clear_faults(),
            _ => Err(not_connected()),
        }
    }

    pub fn read_group(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
        match &mut self.link {
            Some(Link::Old(old)) => old.read_group(group),
            Some(Link::Modern(modern)) => modern.read_group(group),
            _ => Err(not_connected()),
        }
    }

    pub fn basic_setting(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
        match &mut self.link {
            Some(Link::Old(old)) => old.basic_setting(group),
            Some(Link::Modern(_)) => Err(no_basic_setting()),
            _ => Err(not_connected()),
        }
    }

    pub fn keep_alive(&mut self) -> Result<(), String> {
        match &mut self.link {
            Some(Link::Old(old)) => old.keep_alive(),
            Some(Link::Modern(modern)) => modern.tester_present(),
            _ => Err(not_connected()),
        }
    }

    // --- Only KWP1281 knows these two. With KWP2000 they report that
    // cleanly. ---------------------------------------------------------------

    pub fn read_adaptation(&mut self, channel: u8) -> Result<i32, String> {
        match &mut self.link {
            Some(Link::Old(old)) => old.read_adaptation(channel),
            Some(Link::Modern(_)) => Err(l(
                "Anpassungskanäle lesen ist bisher nur für KWP1281 umgesetzt. Dieses Steuergerät spricht KWP2000.",
                "Reading adaptation channels is only implemented for KWP1281 so far. This control unit speaks KWP2000.",
            )
            .to_string()),
            _ => Err(not_connected()),
        }
    }

    pub fn actuator_test(&mut self) -> Result<String, String> {
        match &mut self.link {
            Some(Link::Old(old)) => old.actuator_test(),
            Some(Link::Modern(_)) => Err(l(
                "Die Stellglieddiagnose ist bisher nur für KWP1281 umgesetzt. Dieses Steuergerät spricht KWP2000.",
                "The output test is only implemented for KWP1281 so far. This control unit speaks KWP2000.",
            )
            .to_string()),
            _ => Err(not_connected()),
        }
    }
}

impl<S: ByteStream> VagDiagnosis for VagKLine<S> {
    fn lost(&mut self) -> bool {
        self.stream_mut().lost()
    }
    fn connect(&mut self, ecu: Ecu) -> Result<(), String> {
        VagKLine::connect(self, ecu)
    }
    fn try_first_at(&mut self, ecu: Ecu, baud: u32) -> bool {
        VagKLine::try_first_at(self, ecu, baud)
    }
    fn baud_of(&self, ecu: Ecu) -> Option<u32> {
        VagKLine::baud_of(self, ecu)
    }
    fn disconnect(&mut self) {
        VagKLine::disconnect(self)
    }
    fn connected(&self) -> bool {
        VagKLine::connected(self)
    }
    fn heard(&self) -> bool {
        self.heard
    }
    fn protocol(&self) -> KLineProtocol {
        VagKLine::protocol(self)
    }
    fn protocol_name(&self) -> &'static str {
        VagKLine::protocol_name(self)
    }
    fn identification(&self) -> Vec<String> {
        VagKLine::identification(self)
    }
    fn read_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String> {
        VagKLine::read_faults(self)
    }
    fn clear_faults(&mut self) -> Result<(), String> {
        VagKLine::clear_faults(self)
    }
    fn read_group(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
        VagKLine::read_group(self, group)
    }
    fn basic_setting(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
        VagKLine::basic_setting(self, group)
    }
    fn keep_alive(&mut self) -> Result<(), String> {
        VagKLine::keep_alive(self)
    }
    fn read_adaptation(&mut self, channel: u8) -> Result<i32, String> {
        VagKLine::read_adaptation(self, channel)
    }
    fn actuator_test(&mut self) -> Result<String, String> {
        VagKLine::actuator_test(self)
    }
}

impl<S: ByteStream> Drop for VagKLine<S> {
    fn drop(&mut self) {
        self.disconnect();
    }
}
