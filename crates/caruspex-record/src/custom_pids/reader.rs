//! Reading custom values from the car: sessions, headers and the answers of
//! service 21 and 22, and the values that are listened for.

use std::collections::{BTreeMap, HashMap};

use super::csv::parse_request_hex;
use super::equation::TorqueEquation;
use caruspex_i18n::l;
use caruspex_link::{Elm327, ElmStatus};
use caruspex_net::can_signals::{
    CanSignal, decode_can_signal, parse_can_signals, parse_monitor_request,
};
use caruspex_protocols::{LiveValue, Uds, UdsRefusal, ecu_display_name};

use super::csv::{default_response, is_allowed_legacy_header, is_legacy_header, symbolic_header};
use super::{CustomPid, refused_request};
use crate::session::ExtendedSessions;

const REQUEST_TIMEOUT_MS: u64 = 2000;

/// Broadcast values are listened for, not asked ("CAN132").
fn is_monitored(pid: &CustomPid) -> bool {
    parse_monitor_request(&pid.request).is_some()
}

/// A Mode 21 or 22 request, which asks a manufacturer value.
fn manufacturer_request(request: &str) -> bool {
    let r = request.to_ascii_uppercase();
    r.starts_with("21") || r.starts_with("22")
}

/// Where to ask, as the adapter sees it. Empty for the default addressing.
/// Torque's unit names (PCM, TCM, ABS) are their own places, and so is the
/// default header of a Mode 21 or 22 request, which on J1850 and K-line goes
/// to the engine control unit instead of the broadcast address.
fn address_key(pid: &CustomPid) -> String {
    if is_monitored(pid) {
        return "listen".to_string();
    }
    if pid.header.is_empty() {
        if manufacturer_request(&pid.request) {
            return "auto-manufacturer".to_string();
        }
        return String::new();
    }
    let response = if pid.response.is_empty() {
        default_response(&pid.header)
    } else {
        pid.response.clone()
    };
    match pid.address_bytes {
        // Units behind the same ids are told apart by their address byte.
        Some(a) => format!("{}/{response}/{:02X}", pid.header, a.target),
        None => format!("{}/{response}", pid.header),
    }
}

/// One answer: the data bytes after the echo, or why there are none.
type Answer = Result<Vec<u8>, String>;

/// Result of one value in [`CustomPidReader::read_all`]. The value is filled
/// as far as the definition goes, also when reading failed.
#[derive(Clone, Debug, Default)]
pub struct CustomReading {
    pub ok: bool,
    pub value: LiveValue,
    pub error: String,
    /// Read with the control unit in the extended diagnostic session.
    pub session: bool,
    /// The control unit answered, but says it has no value here
    /// ([`CustomPid::no_value`]). `ok` is false, `value` holds no number
    /// (NaN) and its text says "no value".
    pub no_value: bool,
}

/// What became of the control unit in [`CustomPidReader::read_unit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitAnswer {
    /// It is there, with or without the values asked for.
    Answered,
    /// Nobody answered at this address, or on this bus for values that are
    /// listened for.
    Silent,
    /// The adapter did not take the address, so nobody was asked.
    AdapterRefused,
    /// No request went out: every value needs the extended session.
    NotAsked,
}

/// What the answer of the control unit gave for a value.
enum Decoded {
    Value,
    NoValue,
}

/// An answer of eight bytes or more with every bit set says nothing at all.
/// Recorded answers of Suzuki engines (OBDb test cases of the Swift 2019 and
/// 2020, Jimny 2022, Splash 2014) to 21 21, 21 25 and 21 45 are 128 bytes of
/// FF, where the same requests give real values on an SX4 2010 and a Splash.
/// Read as numbers they would show 255 km/h and every switch on. Shorter
/// answers can hold one real value with all bits set (a signed -1), so they
/// are read as they are.
fn says_nothing(data: &[u8]) -> bool {
    data.len() >= 8 && data.iter().all(|&b| b == 0xFF)
}

/// Why there is no number although the control unit answered.
fn no_value_reason() -> String {
    l(
        "Das Steuergerät antwortet, meldet hier aber selbst, dass es keinen Wert hat.",
        "The control unit answers, but says itself that it has no value here.",
    )
    .to_string()
}

/// Why a value that needs the extended session was not read, when the
/// caller keeps no sessions (the command line).
fn no_session_reason() -> String {
    l(
        "Dieser Wert braucht die erweiterte Diagnosesitzung des Steuergeräts. Die liest nur die Live-Ansicht der App.",
        "This value needs the extended diagnostic session of the control unit. Only the live view of the app reads it.",
    )
    .to_string()
}

/// The control unit a value is asked at.
fn ecu_definition(pid: &CustomPid) -> Result<caruspex_data::ecu_addresses::EcuDefinition, String> {
    let invalid = || l("Ungültige Adresse.", "Invalid address.").to_string();
    let response = if pid.response.is_empty() {
        default_response(&pid.header)
    } else {
        pid.response.clone()
    };
    Ok(caruspex_data::ecu_addresses::EcuDefinition {
        request: u32::from_str_radix(&pid.header, 16).map_err(|_| invalid())?,
        response: u32::from_str_radix(&response, 16).map_err(|_| invalid())?,
        extended29: pid.header.len() > 3,
        extended_address: pid.address_bytes.map_or(-1, |a| i32::from(a.target)),
        extended_tester: pid
            .address_bytes
            .map_or(caruspex_data::ecu_addresses::BMW_TESTER, |a| a.tester),
        name: format!("ECU {}", pid.header),
        ..Default::default()
    })
}

/// Reads custom values over and over, as the live view does. Units whose
/// address is wider or narrower than those of the OBD connection are asked
/// too (a Renault 5 has 377 of its 392 values there). It remembers
/// which control unit the adapter is pointed at, so consecutive values of the
/// same header cost no extra AT commands, and it parses every equation only
/// once. Dropping it puts the adapter back on the default OBD addressing.
/// The adapter did not take the default OBD-II header back after a legacy
/// physical header.
fn restore_failed() -> String {
    l(
        "Der Adapter stellt die Standard-Adresse nicht wieder her (ATSH).",
        "The adapter does not restore the default address (ATSH).",
    )
    .to_string()
}

/// The address of a control unit named in public Torque CSV lists ("PCM",
/// "TCM", "ABS", per SAE J2178 / ISO 14229 / ISO 14230-2 addressing) on
/// the open protocol. `node` is its SAE J2178 / ISO 14229 address: engine
/// 10, gearbox 18, brakes 28.
fn named_unit_header(unit: &str, protocol: char, can_29bit: bool) -> Option<String> {
    let node = match unit {
        "PCM" => "10",
        "TCM" => "18",
        "ABS" => "28",
        _ => return None,
    };
    Some(match protocol {
        // SAE J1850 PWM and VPW: priority C4 / 6C, physical target, tester F1.
        '1' => format!("C4{node}F1"),
        '2' => format!("6C{node}F1"),
        // ISO 9141-2: the engine is asked at the functional header 686AF1.
        '3' if unit == "PCM" => "686AF1".to_string(),
        '3' => format!("68{node}F1"),
        // KWP2000: format byte 81 (physical, 3-byte header).
        '4' | '5' => format!("81{node}F1"),
        '6' | '8' if !can_29bit => match unit {
            "PCM" => "7E0".to_string(),
            "TCM" => "7E1".to_string(),
            _ => "760".to_string(),
        },
        '7' | '9' => format!("18DA{node}F1"),
        _ => return None,
    })
}

/// Default functional OBD-II header to restore on protocols 1 to 5.
fn legacy_default_header(protocol_id: char) -> Option<&'static str> {
    match protocol_id {
        '1' => Some("616AF1"),
        '2'..='3' => Some("686AF1"),
        '4'..='5' => Some("C233F1"),
        _ => None,
    }
}

fn at_ok(elm: &mut Elm327, command: &str) -> bool {
    let r = elm.send(command, REQUEST_TIMEOUT_MS);
    if r.status == ElmStatus::AdapterError {
        return false;
    }
    r.lines
        .iter()
        .any(|line| line.to_ascii_uppercase().contains("OK"))
}

pub struct CustomPidReader<'a> {
    uds: Uds<'a>,
    addressed: bool,
    /// A 3-byte legacy header (ATSH on protocols 1 to 5) is active and must
    /// be restored to the protocol's default OBD-II header.
    legacy_addressed: bool,
    /// Address key the adapter points at.
    current: String,
    equations: HashMap<String, TorqueEquation>,
    signals: HashMap<String, Vec<CanSignal>>,
    /// Only while [`Self::read_unit`] runs: what is known about its unit.
    unit: Option<UnitAnswer>,
}

/// The values in groups that ask one control unit each, in the order the
/// units first appear, for [`CustomPidReader::read_unit`]. Units with the
/// other address width than the connection (`home_29bit`) come last, and
/// after them the values that are only listened for, one group per message.
pub fn values_by_unit(pids: Vec<CustomPid>, home_29bit: bool) -> Vec<Vec<CustomPid>> {
    let mut groups: Vec<(u8, String, Vec<CustomPid>)> = Vec::new();
    for pid in pids {
        let (rank, key) = if is_monitored(&pid) {
            (2, pid.request.clone())
        } else {
            let named = symbolic_header(&pid.header).is_some();
            let foreign = !pid.header.is_empty() && !named && (pid.header.len() > 3) != home_29bit;
            (u8::from(foreign), address_key(&pid))
        };
        match groups.iter_mut().find(|g| g.0 == rank && g.1 == key) {
            Some(group) => group.2.push(pid),
            None => groups.push((rank, key, vec![pid])),
        }
    }
    groups.sort_by_key(|g| g.0); // stable
    groups.into_iter().map(|g| g.2).collect()
}

/// Asked at an address of its own, where a unit that is there has to answer,
/// even if only to refuse. At the broadcast address it may stay silent.
fn asked_directly(pid: &CustomPid) -> bool {
    if symbolic_header(&pid.header).is_some_and(|name| !name.is_empty()) {
        return true;
    }
    !pid.header.is_empty()
        && !["7DF", "18DB33F1", "616AF1", "686AF1", "C233F1"]
            .iter()
            .any(|all| pid.header.eq_ignore_ascii_case(all))
}

impl<'a> CustomPidReader<'a> {
    pub fn new(elm: &'a mut Elm327) -> Self {
        Self {
            uds: Uds::with_both_widths(elm),
            addressed: false,
            legacy_addressed: false,
            current: String::new(),
            equations: HashMap::new(),
            signals: HashMap::new(),
            unit: None,
        }
    }

    /// Back to the default OBD addressing now (also done when dropped).
    /// False when a legacy header could not be restored: the adapter may
    /// still point at the physical address, so the legacy addressing stays
    /// marked and the next restore tries again.
    pub fn restore_default(&mut self) -> bool {
        if self.addressed {
            self.uds.restore_default();
        }
        if self.legacy_addressed {
            let elm = self.uds.elm();
            if elm.connected()
                && !elm.is_can()
                && let Some(default) = legacy_default_header(elm.protocol_id())
            {
                let command = format!("ATSH{default}");
                // One retry: a single garbled or late answer is common on
                // J1850 and K-line.
                if !at_ok(elm, &command) && !at_ok(elm, &command) {
                    self.addressed = false;
                    return false;
                }
            }
            elm.clear_legacy_restore();
        }
        self.addressed = false;
        self.legacy_addressed = false;
        self.current.clear();
        true
    }

    fn address_legacy(&mut self, pid: &CustomPid, key: String) -> Result<(), String> {
        let elm = self.uds.elm();
        if !elm.connected() {
            return Err(l("Kein Adapter verbunden.", "No adapter connected.").to_string());
        }
        if elm.left_can_by_hand() {
            return Err(l(
                "Nicht gesendet: Ein Adapterbefehl von Hand hat das Protokoll verstellt. Der Adapter bleibt nicht mehr sicher auf CAN. Bitte neu verbinden.",
                "Not sent: an adapter command typed by hand changed the protocol. The adapter no longer stays on CAN for certain. Please reconnect.",
            )
            .to_string());
        }
        if legacy_default_header(elm.protocol_id()).is_none() || !is_legacy_header(&pid.header) {
            return Err(l(
                "UDS geht über den ELM327 nur auf CAN; dieses Auto spricht ein anderes Protokoll.",
                "UDS through the ELM327 needs CAN; this car speaks another protocol.",
            )
            .to_string());
        }
        if !is_allowed_legacy_header(&pid.header, elm.protocol_id()) {
            return Err(l(
                "Diese 3-Byte-Adresse ist für das offene Protokoll nicht zugelassen.",
                "This 3-byte address is not allowed on the open protocol.",
            )
            .to_string());
        }
        let header = pid.header.to_ascii_uppercase();
        self.legacy_addressed = true;
        self.current.clear();
        if !at_ok(self.uds.elm(), &format!("ATSH{header}")) {
            self.restore_default();
            return Err(l(
                "Der Adapter nimmt die Adresse nicht an (ATSH).",
                "The adapter does not accept the address (ATSH).",
            )
            .to_string());
        }
        self.current = key;
        Ok(())
    }

    /// The value with Torque's unit name (PCM, TCM, ABS) or, on J1850 and
    /// K-line, the default header of a Mode 21 or 22 request replaced by the
    /// address of that unit on the open protocol. Other values stay as they
    /// are.
    fn resolved(&mut self, pid: &CustomPid) -> CustomPid {
        let elm = self.uds.elm();
        let protocol = elm.protocol_id();
        let unit = match symbolic_header(&pid.header) {
            Some("") | None
                if pid.header.is_empty()
                    && manufacturer_request(&pid.request)
                    && legacy_default_header(protocol).is_some() =>
            {
                "PCM"
            }
            Some(name) if !name.is_empty() => name,
            _ => return pid.clone(),
        };
        let mut out = pid.clone();
        if let Some(header) = named_unit_header(unit, protocol, elm.can_29bit()) {
            // The default header of the protocol needs no switch.
            if legacy_default_header(protocol) == Some(header.as_str()) {
                out.header.clear();
            } else {
                out.header = header;
            }
            out.response.clear();
        }
        out
    }

    fn address(&mut self, pid: &CustomPid) -> Result<(), String> {
        let resolved = self.resolved(pid);
        let pid = &resolved;
        let key = address_key(pid);
        if pid.header.is_empty() {
            if !self.restore_default() {
                return Err(restore_failed());
            }
            return Ok(());
        }
        if (self.addressed || self.legacy_addressed) && key == self.current {
            return Ok(());
        }
        if !self.uds.elm().is_can() {
            return self.address_legacy(pid, key);
        }
        if pid.header.len() == 6 {
            return Err(l(
                "Eine 3-Byte-Adresse (6 Hex-Zeichen) funktioniert nur auf J1850 oder K-Line, nicht auf CAN.",
                "A 3-byte legacy header (6 hex digits) only works on J1850 or K-line, not on CAN.",
            )
            .to_string());
        }
        let def = ecu_definition(pid)?;
        self.addressed = false;
        self.current.clear();
        self.uds.select(&def)?; // select puts the default back itself
        self.addressed = true;
        self.current = key;
        Ok(())
    }

    fn ask(&mut self, pid: &CustomPid) -> Answer {
        let resolved = self.resolved(pid);
        let pid = &resolved;
        let request = match parse_request_hex(&pid.request) {
            Some(r) if r.len() >= 2 => r,
            _ => return Err(l("Ungültige Anfrage.", "Invalid request.").to_string()),
        };
        // Wherever the definition comes from, also from a list read earlier.
        if let Some(why) = refused_request(&request) {
            return Err(why);
        }
        match self.unit {
            Some(UnitAnswer::Silent) if asked_directly(pid) => {
                return Err(l(
                    "Steuergerät antwortet nicht",
                    "Control unit does not respond",
                )
                .to_string());
            }
            Some(UnitAnswer::AdapterRefused) => {
                return Err(l(
                    "Der Adapter nimmt die Adresse nicht an (ATSH/ATCRA).",
                    "The adapter does not accept the address (ATSH/ATCRA).",
                )
                .to_string());
            }
            _ => {}
        }
        if let Err(error) = self.address(pid) {
            self.unit = self.unit.map(|_| UnitAnswer::AdapterRefused);
            return Err(error);
        }
        let response = self.uds.request(&request, REQUEST_TIMEOUT_MS);
        if self.unit.is_some_and(|u| u != UnitAnswer::Answered) {
            // No value yet: is it there at all? One short question decides,
            // so that a unit this car does not have costs no more time.
            let there = response.is_ok() || (asked_directly(pid) && self.uds.tester_present());
            self.unit = Some(if there {
                UnitAnswer::Answered
            } else {
                UnitAnswer::Silent
            });
        }
        let response = response?;
        // The positive answer repeats everything after the service byte
        // (the identifier), then come the data bytes.
        let echo = request.len() - 1;
        if response.len() < echo || response[..echo] != request[1..] {
            return Err(l(
                "Die Antwort passt nicht zur Anfrage.",
                "The answer does not match the request.",
            )
            .to_string());
        }
        Ok(response[echo..].to_vec())
    }

    /// The same in the extended session: only the requests the allow list of
    /// [`Uds::session_request`] knows (22 here) go out.
    fn ask_session(&mut self, pid: &CustomPid) -> Result<Vec<u8>, UdsRefusal> {
        let resolved = self.resolved(pid);
        let pid = &resolved;
        let refused = |message: String| UdsRefusal { nrc: None, message };
        let request = match parse_request_hex(&pid.request) {
            Some(r) if r.len() >= 2 => r,
            _ => {
                return Err(refused(
                    l("Ungültige Anfrage.", "Invalid request.").to_string(),
                ));
            }
        };
        self.address(pid).map_err(refused)?;
        let response = self.uds.session_request(&request, REQUEST_TIMEOUT_MS)?;
        let echo = request.len() - 1;
        if response.len() < echo || response[..echo] != request[1..] {
            return Err(refused(
                l(
                    "Die Antwort passt nicht zur Anfrage.",
                    "The answer does not match the request.",
                )
                .to_string(),
            ));
        }
        Ok(response[echo..].to_vec())
    }

    /// The frames of one id, for all values that need it. Multiplexed values
    /// need frames with every multiplexer value, so it listens a little
    /// longer for those.
    fn listen(&mut self, can_id: u32, multiplexed: bool) -> Vec<Vec<u8>> {
        self.restore_default();
        self.uds.elm().capture_frames(
            can_id,
            if multiplexed { 900 } else { 400 },
            if multiplexed { 40 } else { 6 },
        )
    }

    fn base_value(pid: &CustomPid) -> LiveValue {
        LiveValue {
            key: pid.key,
            name: pid.name.clone(),
            unit: pid.unit.clone(),
            category: pid.category,
            display_min: pid.min_value,
            display_max: pid.max_value,
            ..LiveValue::default()
        }
    }

    fn decode_monitored(
        &mut self,
        pid: &CustomPid,
        frames: &[Vec<u8>],
        out: &mut LiveValue,
    ) -> Result<Decoded, String> {
        *out = Self::base_value(pid);
        if !self.signals.contains_key(&pid.equation) {
            let layouts = parse_can_signals(&pid.equation)?;
            self.signals.insert(pid.equation.clone(), layouts);
        }
        let layouts = &self.signals[&pid.equation];
        if frames.is_empty() {
            return Err(format!(
                "{}{}{}",
                l(
                    "Diese Nachricht ist auf dem Bus nicht zu hören (",
                    "This message is not heard on the bus ("
                ),
                pid.request,
                l(
                    "). Steckt das Kabel am richtigen Bus, und ist das Auto wach?",
                    "). Is the cable on the right bus, and is the car awake?"
                )
            ));
        }
        // The newest frame that carries the value.
        for frame in frames.iter().rev() {
            if let Some(v) = layouts.iter().find_map(|s| decode_can_signal(s, frame)) {
                if pid.no_value.covers(v) {
                    out.value = f64::NAN;
                    out.text = l("kein Wert", "no value").to_string();
                    return Ok(Decoded::NoValue);
                }
                out.value = v;
                return Ok(Decoded::Value);
            }
        }
        Err(l(
            "Der Wert kam in den gehörten Nachrichten nicht vor.",
            "The value was not in the frames heard.",
        )
        .to_string())
    }

    fn equation(&mut self, text: &str) -> TorqueEquation {
        self.equations
            .entry(text.to_string())
            .or_insert_with(|| TorqueEquation::new(text))
            .clone()
    }

    fn decode(
        &mut self,
        pid: &CustomPid,
        answer: &Answer,
        out: &mut LiveValue,
    ) -> Result<Decoded, String> {
        let resolved = self.resolved(pid);
        let pid = &resolved;
        *out = Self::base_value(pid);
        if !pid.header.is_empty() {
            out.ecu_source = if pid.response.is_empty() {
                default_response(&pid.header)
            } else {
                pid.response.clone()
            };
            out.ecu = ecu_display_name(&out.ecu_source);
        }
        let data = answer.as_ref().map_err(Clone::clone)?;
        let value = if says_nothing(data) {
            f64::NAN
        } else {
            self.equation(&pid.equation).evaluate(data)?
        };
        if value.is_nan() || pid.no_value.covers(value) {
            out.value = f64::NAN;
            out.text = l("kein Wert", "no value").to_string();
            return Ok(Decoded::NoValue);
        }
        out.value = value;
        Ok(Decoded::Value)
    }

    /// One value, the simple way. A value that needs the extended session
    /// is not read here, see [`Self::read_all_with`].
    pub fn read(&mut self, pid: &CustomPid) -> Result<LiveValue, String> {
        if pid.session != 0 {
            return Err(no_session_reason());
        }
        let mut out = LiveValue::default();
        if let Some(id) = parse_monitor_request(&pid.request) {
            let multiplexed = pid.equation.contains(" m") || pid.equation.contains(")m");
            let frames = self.listen(id, multiplexed);
            return match self.decode_monitored(pid, &frames, &mut out)? {
                Decoded::Value => Ok(out),
                Decoded::NoValue => Err(no_value_reason()),
            };
        }
        let eq = self.equation(&pid.equation);
        if !eq.ok() {
            return Err(eq.error().to_string());
        }
        let answer = self.ask(pid);
        match self.decode(pid, &answer, &mut out)? {
            Decoded::Value => Ok(out),
            Decoded::NoValue => Err(no_value_reason()),
        }
    }

    /// All values, in the order given. Values sharing a header and a request
    /// are served from one answer (the battery management of an EV puts some
    /// thirty values into one), and values of the same control unit are
    /// asked one after another to save re-addressing. Values that need the
    /// extended session are not read, see [`Self::read_all_with`].
    pub fn read_all(&mut self, pids: &[CustomPid]) -> Vec<CustomReading> {
        self.read_all_with(pids, None)
    }

    /// The values of one control unit, a group of [`values_by_unit`], for
    /// reading everything that is known for a car: nobody can say before
    /// which of the units it has. Unlike in [`Self::read_all`] one that does
    /// not answer is left alone after its first value instead of costing the
    /// timeout of every one.
    pub fn read_unit(&mut self, pids: &[CustomPid]) -> (UnitAnswer, Vec<CustomReading>) {
        self.unit = Some(UnitAnswer::NotAsked);
        let readings = self.read_all(pids);
        let answer = self.unit.take().unwrap_or(UnitAnswer::NotAsked);
        if !pids.iter().any(is_monitored) {
            return (answer, readings);
        }
        let heard = readings.iter().any(|r| r.ok || r.no_value);
        let answer = if heard {
            UnitAnswer::Answered
        } else {
            UnitAnswer::Silent
        };
        (answer, readings)
    }

    /// [`Self::read_all`], and the values that need the extended diagnostic
    /// session through `sessions`, which enters and keeps it for their
    /// control unit. While a unit is in that session every request to it
    /// goes through the allow list of [`Uds::session_request`].
    pub fn read_all_with(
        &mut self,
        pids: &[CustomPid],
        mut sessions: Option<&mut ExtendedSessions>,
    ) -> Vec<CustomReading> {
        let mut out: Vec<CustomReading> = vec![CustomReading::default(); pids.len()];

        // Group by control unit, in the order the units first appear; the
        // control unit the adapter already points at goes first.
        let mut order: Vec<String> = Vec::new();
        // Units with the other address width come last: changing the width
        // costs two commands, and this way only once per round.
        let home = self.uds.elm().can_29bit();
        let resolved: Vec<CustomPid> = pids.iter().map(|pid| self.resolved(pid)).collect();
        let pids = resolved.as_slice();
        for other_width in [false, true] {
            for pid in pids {
                let named = symbolic_header(&pid.header).is_some();
                let wide = !pid.header.is_empty() && !is_monitored(pid) && pid.header.len() > 3;
                let foreign =
                    !pid.header.is_empty() && !named && !is_monitored(pid) && wide != home;
                if foreign != other_width {
                    continue;
                }
                let key = address_key(pid);
                if !order.contains(&key) {
                    order.push(key);
                }
            }
        }
        let current = if self.addressed || self.legacy_addressed {
            self.current.clone()
        } else {
            String::new()
        };
        if let Some(here) = order.iter().position(|k| *k == current) {
            order[..=here].rotate_right(1);
        }

        // Broadcast values: listen once per id for all values of that id.
        let mut heard: BTreeMap<u32, Vec<Vec<u8>>> = BTreeMap::new();
        for pid in pids {
            let Some(id) = parse_monitor_request(&pid.request) else {
                continue;
            };
            if heard.contains_key(&id) {
                continue;
            }
            let multiplexed = pids.iter().any(|other| {
                parse_monitor_request(&other.request) == Some(id)
                    && other
                        .equation
                        .as_bytes()
                        .get(4..)
                        .is_some_and(|rest| rest.contains(&b'm'))
            });
            let frames = self.listen(id, multiplexed);
            heard.insert(id, frames);
        }
        for (i, pid) in pids.iter().enumerate() {
            let Some(id) = parse_monitor_request(&pid.request) else {
                continue;
            };
            let frames = heard.get(&id).cloned().unwrap_or_default();
            let reading = &mut out[i];
            match self.decode_monitored(pid, &frames, &mut reading.value) {
                Ok(Decoded::Value) => reading.ok = true,
                Ok(Decoded::NoValue) => {
                    reading.no_value = true;
                    reading.error = no_value_reason();
                }
                Err(e) => reading.error = e,
            }
        }

        for unit in &order {
            if unit == "listen" {
                continue;
            }
            let mut answers: BTreeMap<String, Answer> = BTreeMap::new(); // by request
            // The extended session, when a value of this unit needs it:
            // Ok when the unit is in it, Err with the reason when not.
            let mut session: Option<Result<(), String>> = None;
            if let Some(first) = pids
                .iter()
                .find(|p| address_key(p) == *unit && p.session != 0)
            {
                session = Some(match sessions.as_deref_mut() {
                    None => Err(no_session_reason()),
                    Some(s) if !s.enabled() => Err(s.off_reason()),
                    Some(s) => match self.address(first).and_then(|_| ecu_definition(first)) {
                        Ok(def) => s.prepare(&mut self.uds, unit, &def),
                        Err(e) => Err(e),
                    },
                });
            }
            let mut retried = false;
            for (i, pid) in pids.iter().enumerate() {
                if address_key(pid) != *unit {
                    continue;
                }
                if pid.session != 0
                    && let Some(Err(reason)) = &session
                {
                    let reading = &mut out[i];
                    reading.value = Self::base_value(pid);
                    reading.error = reason.clone();
                    continue;
                }
                let eq = self.equation(&pid.equation);
                if !eq.ok() {
                    let reading = &mut out[i];
                    reading.value.key = pid.key;
                    reading.value.name = pid.name.clone();
                    reading.error = eq.error().to_string();
                    continue;
                }
                let in_session = matches!(session, Some(Ok(())));
                if !answers.contains_key(&pid.request) {
                    let answer = if in_session {
                        self.ask_in_session(pid, unit, &mut sessions, &mut session, &mut retried)
                    } else {
                        self.ask(pid)
                    };
                    answers.insert(pid.request.clone(), answer);
                }
                let answer = &answers[&pid.request];
                let reading = &mut out[i];
                match self.decode(pid, answer, &mut reading.value) {
                    Ok(Decoded::Value) => {
                        reading.ok = true;
                        reading.session = in_session && pid.session != 0;
                    }
                    Ok(Decoded::NoValue) => {
                        reading.no_value = true;
                        reading.error = no_value_reason();
                        reading.session = in_session && pid.session != 0;
                    }
                    Err(e) => reading.error = e,
                }
            }
        }
        out
    }
}

impl CustomPidReader<'_> {
    /// One request to a unit in the extended session. A refusal that looks
    /// like the unit left the session by itself (its S3 timer ran out)
    /// enters it once more and asks again; no answer at all leaves the
    /// session at once.
    fn ask_in_session(
        &mut self,
        pid: &CustomPid,
        unit: &str,
        sessions: &mut Option<&mut ExtendedSessions>,
        session: &mut Option<Result<(), String>>,
        retried: &mut bool,
    ) -> Answer {
        let Some(keeper) = sessions.as_deref_mut() else {
            return Err(no_session_reason());
        };
        let mut result = self.ask_session(pid);
        if let Err(refusal) = &result
            && matches!(refusal.nrc, Some(0x31 | 0x7E | 0x7F))
            && pid.session != 0
            && !*retried
        {
            *retried = true;
            keeper.mark_left(unit);
            match ecu_definition(pid).and_then(|def| keeper.prepare(&mut self.uds, unit, &def)) {
                Ok(()) => result = self.ask_session(pid),
                Err(reason) => {
                    *session = Some(Err(reason.clone()));
                    return Err(reason);
                }
            }
        }
        match result {
            Ok(data) => {
                keeper.touch(unit);
                Ok(data)
            }
            Err(refusal) if refusal.nrc.is_none() => {
                keeper.give_up(&mut self.uds, unit);
                *session = Some(Err(refusal.message.clone()));
                Err(refusal.message)
            }
            Err(refusal) => {
                // The unit answered, so it still counts as kept.
                keeper.touch(unit);
                Err(refusal.message)
            }
        }
    }
}

impl Drop for CustomPidReader<'_> {
    fn drop(&mut self) {
        if !self.restore_default() {
            // Still on the physical header: the next request to the adapter
            // puts the default header back before it goes out.
            let elm = self.uds.elm();
            if let Some(default) = legacy_default_header(elm.protocol_id()) {
                elm.defer_legacy_restore(default);
            }
        }
    }
}

/// One value read once, the simple way. Addresses the header (if any),
/// restores the default addressing afterwards. For more than one value use
/// [`CustomPidReader`], which is much faster.
pub fn read_custom(elm: &mut Elm327, pid: &CustomPid) -> Result<LiveValue, String> {
    let mut reader = CustomPidReader::new(elm);
    reader.read(pid)
}
