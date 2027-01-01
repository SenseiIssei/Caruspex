//! Reading custom values from the car: sessions, headers and the answers of
//! service 21 and 22, and the values that are listened for.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Duration;

use crate::fuel_economy::BuiltInDerived;

use super::csv::parse_request_hex;
use super::equation::{
    CarSetting, CarSettings, EquationFault, EquationState, EquationValue, EquationValues,
    LookupTables, NoValues, TorqueEquation,
};
use caruspex_i18n::l;
use caruspex_link::{Elm327, ElmStatus};
use caruspex_net::can_signals::{
    CanSignal, can_signal_text, decode_can_signal, is_multiplexed, parse_can_signals,
    parse_monitor_request,
};
use caruspex_protocols::{LiveValue, Uds, UdsRefusal, ecu_display_name};

use super::csv::{default_response, is_allowed_legacy_header, is_legacy_header, symbolic_header};
use super::references::{Round, Sources, references, standard_pid};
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
    /// The equation has no result, because a value it needs is not there or
    /// its condition is not met: `ok` is false and the text "-". `error` says
    /// why.
    pub missing: bool,
    /// The equation has no valid result, such as a division by zero: `ok` is
    /// false and the text "#". `error` says why.
    pub invalid: bool,
    /// The car answered in this round. A value can be there without that,
    /// when its equation says what to take instead.
    pub answered: bool,
    /// Not worked out on purpose, because one of its sources must not be
    /// read. Set by the caller, who knows which; `error` says why.
    pub withheld: bool,
    /// Pre-calibration reading when the equation uses a named `INTERP` table
    /// from `lookup_tables`, so calibration collectors never feed a curve back
    /// into new observations.
    pub uncalibrated: Option<f64>,
    /// It shows a setting of the car in the garage or works with one, see
    /// [`Sources::from_garage`](super::Sources::from_garage). Set by the
    /// caller, who knows the whole list.
    pub from_garage: bool,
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

impl CustomReading {
    /// Puts what a calculation or a chain gave in place of what was read.
    /// The car did not answer with it, so `answered` stays as it is.
    pub fn put(&mut self, value: Option<f64>) {
        let value = value.filter(|v| !v.is_nan());
        self.ok = value.is_some();
        self.missing = value.is_none();
        self.no_value = false;
        self.invalid = false;
        self.error.clear();
        self.value.value = value.unwrap_or_default();
        self.value.text = match value {
            Some(v) if v.is_infinite() => "∞".to_string(),
            None => BLANK.to_string(),
            Some(_) => String::new(),
        };
    }
}

/// What the answer of the control unit gave for a value.
enum Decoded {
    Value,
    NoValue,
}

/// How an empty text (`else ''`) stands in a value: as a blank that does not
/// go away. Without any text the value would be taken for the number 0.
const BLANK: &str = "\u{a0}";

/// Puts what an equation gave into the value: a text beside its number, no
/// data as "-" and what is no result as "#", never as 0.
fn take(
    result: Result<EquationValue, EquationFault>,
    pid: &CustomPid,
    out: &mut LiveValue,
) -> Result<Decoded, EquationFault> {
    let mark = |out: &mut LiveValue, text: &str| {
        out.value = f64::NAN;
        out.text = text.to_string();
    };
    match result {
        Ok(EquationValue::Number(v)) if v.is_nan() || pid.no_value.covers(v) => {
            mark(out, l("kein Wert", "no value"));
            Ok(Decoded::NoValue)
        }
        Ok(EquationValue::Text {
            number: Some(v), ..
        }) if pid.no_value.covers(v) => {
            mark(out, l("kein Wert", "no value"));
            Ok(Decoded::NoValue)
        }
        Ok(EquationValue::Number(v)) => {
            out.value = v;
            Ok(Decoded::Value)
        }
        Ok(EquationValue::Text { text, number }) => {
            out.value = number.unwrap_or(f64::NAN);
            out.text = if text.is_empty() && number.is_none() {
                BLANK.to_string()
            } else {
                text
            };
            Ok(Decoded::Value)
        }
        Err(fault) => {
            match fault {
                EquationFault::Missing(_) => mark(out, "-"),
                EquationFault::Invalid(_) => mark(out, "#"),
                EquationFault::Short(_) => {}
            }
            Err(fault)
        }
    }
}

impl CustomReading {
    fn settle(&mut self, result: Result<Decoded, EquationFault>) {
        match result {
            Ok(Decoded::Value) => self.ok = true,
            Ok(Decoded::NoValue) => {
                self.no_value = true;
                self.error = no_value_reason();
            }
            Err(fault) => {
                self.missing = matches!(fault, EquationFault::Missing(_));
                self.invalid = matches!(fault, EquationFault::Invalid(_));
                self.error = fault.into_reason();
            }
        }
    }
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

/// The legacy protocol whose headers the adapter speaks.
///
/// Protocol 4 (ISO 14230-4, 5 baud init) starts with the same slow
/// initiation as ISO 9141-2. The key bytes the car sends back decide which
/// of the two the ELM327 then speaks, so a car selected with ATSP4 can end
/// up on ISO 9141-2, and ATDP says "ISO 9141-2" while the protocol number
/// kept from the selection is still 4. The headers
/// follow what ATDP names: ISO 9141-2 uses 686AF1 and 68xxF1, not the
/// KWP2000 headers C233F1 and 81xxF1.
fn legacy_protocol(elm: &Elm327) -> char {
    let selected = elm.protocol_id();
    let named = elm.protocol_text().to_ascii_uppercase();
    if matches!(selected, '4' | '5') && named.contains("9141") {
        '3'
    } else {
        selected
    }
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

/// Updates built-in derived readings after sources are read and before formulas.
pub(crate) type BeforeFormulas<'a> = Box<
    dyn FnMut(
            &[CustomPid],
            &mut [CustomReading],
            Option<&mut EquationState>,
        ) -> BTreeMap<i32, Option<f64>>
        + 'a,
>;

/// What became of one request to the car in a round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskOutcome {
    /// The car answered with a value.
    Value,
    /// The car replied, but gave no value: it refused, or said it has none.
    Replied,
    /// The car did not reply.
    Silent,
}

/// What a round asked of the car, for the answered state of calculated values
/// and for whether the car is still there.
#[derive(Clone, Debug, Default)]
pub struct RoundAsks {
    /// Standard Mode 01 PIDs asked by formulas, by PID.
    pub standard: HashMap<u8, AskOutcome>,
    /// Values of the round with a request of their own, by key.
    pub own: HashMap<i32, AskOutcome>,
    /// Some request of the round got a reply, a refusal as well.
    pub replied: bool,
}

pub struct CustomPidReader<'a> {
    uds: Uds<'a>,
    addressed: bool,
    /// A 3-byte legacy header (ATSH on protocols 1 to 5) is active and must
    /// be restored to the protocol's default OBD-II header.
    legacy_addressed: bool,
    /// The car is known not to be a Ford: "ABS" of a Torque list has no
    /// address on 11-bit CAN then, because 760 is Ford's.
    not_ford: bool,
    /// Address key the adapter points at.
    current: String,
    equations: HashMap<String, TorqueEquation>,
    signals: HashMap<String, Vec<CanSignal>>,
    /// `BARO()`: the last barometric pressure from PID 0133 in psi, and
    /// whether 0133 was already asked in this round.
    baro_psi: Option<f64>,
    baro_asked: bool,
    /// The named tables of the car, for `INTERP(expr:'name')`.
    lookup_tables: LookupTables,
    /// What the references of the equations mean in the saved list.
    sources: Sources,
    /// The settings of the connected car, for `car{Name}`.
    car_settings: CarSettings,
    /// Standard Mode 01 PIDs the connected car supports (empty when unknown).
    supported_pids: BTreeSet<u8>,
    /// Final outputs of active override chains for standard PIDs, keyed by PID.
    /// Presence in this map means an enabled chain owns the PID, even if None.
    chain_overrides: HashMap<u8, Option<f64>>,
    /// See [`Self::set_raw_derived`].
    raw_derived: HashMap<i32, Option<f64>>,
    /// See [`Self::set_stage_inputs`].
    stage_inputs: HashMap<i32, (u8, Option<f64>)>,
    /// Called once after the answers of the round are in and before formulas
    /// are evaluated, so built-in derived values can include override chains.
    before_formulas: Option<BeforeFormulas<'a>>,
    /// Only while [`Self::read_unit`] runs: what is known about its unit.
    unit: Option<UnitAnswer>,
    /// The questions to single units on 29-bit CAN, see [`DirectAsk`].
    direct: Vec<DirectAsk>,
    /// What this round asked of the car.
    asks: RoundAsks,
    /// Whether the last request of [`Self::ask`] or [`Self::ask_in_session`]
    /// went out to the car.
    sent: bool,
}

/// One question to a single unit on 29-bit CAN, and the time that had passed
/// since the last request to all units when it went out and when it was over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectAsk {
    /// The request id of the unit, such as 18DA10F1.
    pub unit: u32,
    /// Any answer, a refusal as well.
    pub answered: bool,
    pub sent: Option<Duration>,
    pub over: Option<Duration>,
}

/// The unit on 29-bit CAN that a value asks alone.
pub fn single_unit(pid: &CustomPid) -> Option<u32> {
    let id = u32::from_str_radix(&pid.header, 16).ok()?;
    (id & 0x1FFF_00FF == 0x18DA_00F1).then_some(id)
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
            not_ford: false,
            current: String::new(),
            equations: HashMap::new(),
            signals: HashMap::new(),
            baro_psi: None,
            baro_asked: false,
            lookup_tables: LookupTables::new(),
            sources: Sources::default(),
            car_settings: CarSettings::default(),
            supported_pids: BTreeSet::new(),
            chain_overrides: HashMap::new(),
            raw_derived: HashMap::new(),
            stage_inputs: HashMap::new(),
            before_formulas: None,
            unit: None,
            direct: Vec::new(),
            asks: RoundAsks::default(),
            sent: false,
        }
    }

    /// What the last round asked of the car.
    pub fn round_asks(&self) -> &RoundAsks {
        &self.asks
    }

    /// Asks one standard Mode 01 PID for a formula and notes the outcome.
    fn ask_standard(&mut self, number: u8) -> Option<f64> {
        let request = CustomPid {
            request: format!("01{number:02X}"),
            ..CustomPid::default()
        };
        let answer = self.ask(&request);
        let decoded = answer.as_ref().ok().and_then(|data| {
            let spec = caruspex_data::pids::find_pid(i32::from(number))?;
            let data: Vec<i32> = data.iter().map(|&b| i32::from(b)).collect();
            caruspex_data::pids::decode_pid(spec, &data)
                .first()
                .map(|r| r.value)
        });
        let outcome = match (&answer, decoded) {
            (_, Some(_)) => AskOutcome::Value,
            (Ok(_), None) => AskOutcome::Replied,
            (Err(_), None) if self.uds.refused().is_some() => AskOutcome::Replied,
            (Err(_), None) => AskOutcome::Silent,
        };
        if outcome != AskOutcome::Silent {
            self.asks.replied = true;
        }
        self.asks.standard.insert(number, outcome);
        decoded
    }

    /// Notes the outcome of the request just sent for the value `key`.
    fn note_own(&mut self, key: i32, answer: &Answer, sent: bool) {
        if !sent {
            // Not asked: nothing went out for it.
            return;
        }
        let outcome = match answer {
            Ok(data) if !says_nothing(data) => AskOutcome::Value,
            Ok(_) => AskOutcome::Replied,
            Err(_) if self.uds.refused().is_some() => AskOutcome::Replied,
            Err(_) => AskOutcome::Silent,
        };
        if outcome != AskOutcome::Silent {
            self.asks.replied = true;
        }
        self.asks.own.insert(key, outcome);
    }

    /// The questions to single units on 29-bit CAN so far.
    pub fn take_direct(&mut self) -> Vec<DirectAsk> {
        std::mem::take(&mut self.direct)
    }

    /// Gives the reader the named tables of the car, which
    /// `INTERP(expr:'name')` looks up.
    pub fn set_lookup_tables(&mut self, tables: LookupTables) {
        self.lookup_tables = tables;
    }

    /// Tells the reader which values the references of the equations mean.
    /// Without it they are looked up among the values of the round.
    pub fn set_sources(&mut self, sources: Sources) {
        self.sources = sources;
    }

    /// Gives the reader the settings of the connected car, which `car{Name}`
    /// reads and which the values of [`CarSetting`] show.
    pub fn set_car_settings(&mut self, settings: CarSettings) {
        self.car_settings = settings;
    }

    /// Runs hook once after this round's answers are in and before formulas
    /// that refer to other values are evaluated. The hook returns the built-in
    /// derived values, including override chains, keyed by their keys.
    pub fn set_before_formulas(&mut self, hook: BeforeFormulas<'a>) {
        self.before_formulas = Some(hook);
    }

    fn apply_before_formulas(
        &mut self,
        pids: &[CustomPid],
        out: &mut [CustomReading],
        state: Option<&mut EquationState>,
    ) {
        let Some(mut hook) = self.before_formulas.take() else {
            return;
        };
        let values = hook(pids, out, state);
        self.before_formulas = Some(hook);
        for (pid, reading) in pids.iter().zip(out.iter_mut()) {
            if BuiltInDerived::from_key(pid.key).is_none() {
                continue;
            }
            reading.value = Self::base_value(pid);
            reading.put(values.get(&pid.key).copied().flatten());
        }
    }

    /// Standard Mode 01 PIDs supported by the connected car. When non-empty,
    /// unsupported standard PIDs are never queried.
    pub fn set_supported_pids(&mut self, supported: BTreeSet<u8>) {
        self.supported_pids = supported;
    }

    /// Final chain outputs for overridden standard Mode 01 PIDs.
    pub fn set_chain_overrides(&mut self, overrides: HashMap<u8, Option<f64>>) {
        self.chain_overrides = overrides;
    }

    /// Values that only one stage of a chain uses, by key: inside them the PID
    /// the chain delivers means what goes into that stage.
    pub fn set_stage_inputs(&mut self, inputs: HashMap<i32, (u8, Option<f64>)>) {
        self.stage_inputs = inputs;
    }

    /// Calculated values without their chains, by key, for RAW(val{Name})
    /// in the next round.
    pub fn set_raw_derived(&mut self, values: HashMap<i32, Option<f64>>) {
        self.raw_derived = values;
    }

    /// Tells the reader the brand family of the car, empty when it is not
    /// known. The unit name "ABS" of a Torque list means 760 on 11-bit CAN,
    /// which is the brake unit of a Ford and another unit elsewhere.
    pub fn set_brand_family(&mut self, family: &str) {
        self.not_ford = !family.is_empty() && !family.eq_ignore_ascii_case("ford");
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
                && let Some(default) = legacy_default_header(legacy_protocol(elm))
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
        if legacy_default_header(legacy_protocol(elm)).is_none() || !is_legacy_header(&pid.header) {
            return Err(l(
                "Das geht nur bei Autos mit CAN. Dieses Auto spricht die ältere Leitung, das ist kein Fehler.",
                "This only works on cars with CAN. This car uses the older line, which is not a fault.",
            )
            .to_string());
        }
        if !is_allowed_legacy_header(&pid.header, legacy_protocol(elm)) {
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
        let protocol = legacy_protocol(elm);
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
        if unit == "ABS" && self.not_ford && elm.is_can() && !elm.can_29bit() {
            return out;
        }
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
        if symbolic_header(&pid.header) == Some("ABS") {
            return Err(l(
                "ABS steht in Torque-Listen für die Adresse 760, und die gilt nur bei Ford. Bitte in der Liste die Adresse dieses Autos eintragen.",
                "ABS in Torque lists means address 760, which is only right for Ford. Please put the address of this car into the list.",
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
        self.sent = false;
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
        let sent = self.uds.elm().since_broadcast();
        self.sent = true;
        let response = self.uds.request(&request, REQUEST_TIMEOUT_MS);
        if let Some(unit) = single_unit(pid) {
            self.direct.push(DirectAsk {
                unit,
                answered: response.is_ok() || self.uds.refused().is_some(),
                sent,
                over: self.uds.elm().since_broadcast(),
            });
        }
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
        self.sent = false;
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
        self.sent = true;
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
                if let Some(name) = can_signal_text(&pid.equation, v) {
                    out.text = name.to_string();
                }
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
    ) -> Result<Decoded, EquationFault> {
        self.decode_with(pid, answer, out, &NoValues, None, 0.0)
    }

    fn decode_with(
        &mut self,
        pid: &CustomPid,
        answer: &Answer,
        out: &mut LiveValue,
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        now_secs: f64,
    ) -> Result<Decoded, EquationFault> {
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
        let eq = self.equation(&pid.equation);
        let result = match answer {
            Ok(data) if says_nothing(data) => Ok(EquationValue::Number(f64::NAN)),
            Ok(data) => {
                eq.value_with_tables(data, values, state, pid.key, now_secs, &self.lookup_tables)
            }
            // Without an answer only an equation that says what to take then
            // has a value.
            Err(why) => {
                let silent = || EquationFault::Short(why.clone());
                if !eq.catches_missing() {
                    return Err(silent());
                }
                match eq.value_with_tables(
                    &[],
                    values,
                    state,
                    pid.key,
                    now_secs,
                    &self.lookup_tables,
                ) {
                    Err(fault) if fault.is_missing() => Err(silent()),
                    result => result,
                }
            }
        };
        take(result, pid, out)
    }

    /// Evaluates the equation with pass-through `INTERP` tables so callers
    /// that collect calibration data always get the raw pre-curve reading.
    fn uncalibrated_for(
        &mut self,
        pid: &CustomPid,
        answer: &Answer,
        values: &dyn EquationValues,
        now_secs: f64,
    ) -> Option<f64> {
        if self.lookup_tables.is_empty() || !pid.equation.to_ascii_uppercase().contains("INTERP(") {
            return None;
        }
        let Ok(data) = answer else {
            return None;
        };
        if says_nothing(data) {
            return None;
        }
        let resolved = self.resolved(pid);
        let eq = self.equation(&resolved.equation);
        let passthrough = self.lookup_tables.passthrough();
        match eq.value_with_tables(data, values, None, resolved.key, now_secs, &passthrough) {
            Ok(EquationValue::Number(v)) if v.is_finite() => Some(v),
            Ok(EquationValue::Text {
                number: Some(v), ..
            }) if v.is_finite() => Some(v),
            _ => None,
        }
    }

    /// One value, the simple way. A value that needs the extended session
    /// is not read here, see [`Self::read_all_with`].
    pub fn read(&mut self, pid: &CustomPid) -> Result<LiveValue, String> {
        if pid.session != 0 {
            return Err(no_session_reason());
        }
        let mut out = LiveValue::default();
        if let Some(id) = parse_monitor_request(&pid.request) {
            let multiplexed = is_multiplexed(&pid.equation);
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
        if pid.request.is_empty() || eq.uses_references() || eq.uses_baro() {
            // Needs the other values of a round, see [`Self::read_all`].
            let readings = self.read_all(std::slice::from_ref(pid));
            let Some(reading) = readings.into_iter().next() else {
                return Err(eq.error().to_string());
            };
            return if reading.ok {
                Ok(reading.value)
            } else {
                Err(reading.error)
            };
        }
        let answer = self.ask(pid);
        match self.decode(pid, &answer, &mut out) {
            Ok(Decoded::Value) => Ok(out),
            Ok(Decoded::NoValue) => Err(no_value_reason()),
            Err(fault) => Err(fault.into_reason()),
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
        sessions: Option<&mut ExtendedSessions>,
    ) -> Vec<CustomReading> {
        self.read_all_with_state(pids, sessions, None)
    }

    /// [`Self::read_all_with`], carrying persistent [`EquationState`] across
    /// live polling rounds for stateful equation functions.
    pub fn read_all_with_state(
        &mut self,
        pids: &[CustomPid],
        sessions: Option<&mut ExtendedSessions>,
        state: Option<&mut EquationState>,
    ) -> Vec<CustomReading> {
        let now_secs = state.as_deref().map_or(0.0, EquationState::elapsed_secs);
        self.read_all_with_state_at(pids, sessions, state, now_secs)
    }

    /// [`Self::read_all_with_state`] with an explicit timestamp in seconds,
    /// for deterministic tests.
    pub fn read_all_with_state_at(
        &mut self,
        pids: &[CustomPid],
        mut sessions: Option<&mut ExtendedSessions>,
        mut state: Option<&mut EquationState>,
        now_secs: f64,
    ) -> Vec<CustomReading> {
        let mut out: Vec<CustomReading> = vec![CustomReading::default(); pids.len()];
        self.asks = RoundAsks::default();
        // Values whose equation uses BARO(), val{...} or [pid], and derived
        // values without a request: evaluated after all answers are in.
        let mut later: Vec<Option<Later>> = (0..pids.len()).map(|_| None).collect();
        self.baro_asked = false;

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
                parse_monitor_request(&other.request) == Some(id) && is_multiplexed(&other.equation)
            });
            let frames = self.listen(id, multiplexed);
            heard.insert(id, frames);
        }
        for (i, pid) in pids.iter().enumerate() {
            let Some(id) = parse_monitor_request(&pid.request) else {
                continue;
            };
            let frames = heard.get(&id).cloned().unwrap_or_default();
            let outcome = if frames.is_empty() {
                AskOutcome::Silent
            } else {
                AskOutcome::Value
            };
            if outcome != AskOutcome::Silent {
                self.asks.replied = true;
            }
            self.asks.own.insert(pid.key, outcome);
            if self.equation(&pid.equation).uses_references() {
                later[i] = Some(Later::Monitored(frames));
                continue;
            }
            let reading = &mut out[i];
            let result = self.decode_monitored(pid, &frames, &mut reading.value);
            reading.answered = result.is_ok();
            reading.settle(result.map_err(EquationFault::Short));
        }

        for unit in &order {
            if unit == "listen" {
                continue;
            }
            let mut answers: BTreeMap<String, (Answer, bool)> = BTreeMap::new(); // by request, and whether it went out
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
                let defer = pid.request.is_empty() || eq.uses_references() || eq.uses_baro();
                if defer && pid.request.is_empty() {
                    later[i] = Some(Later::Derived);
                    continue;
                }
                let in_session = matches!(session, Some(Ok(())));
                if !answers.contains_key(&pid.request) {
                    let answer = if in_session {
                        self.ask_in_session(pid, unit, &mut sessions, &mut session, &mut retried)
                    } else {
                        self.ask(pid)
                    };
                    answers.insert(pid.request.clone(), (answer, self.sent));
                }
                let (answer, sent) = answers[&pid.request].clone();
                self.note_own(pid.key, &answer, sent);
                let answer = &answer;
                if defer {
                    later[i] = Some(Later::Answer(answer.clone(), in_session));
                    continue;
                }
                let reading = &mut out[i];
                let result = self.decode_with(
                    pid,
                    answer,
                    &mut reading.value,
                    &NoValues,
                    state.as_deref_mut(),
                    now_secs,
                );
                reading.uncalibrated = self.uncalibrated_for(pid, answer, &NoValues, now_secs);
                reading.answered = answer.is_ok();
                reading.session = result.is_ok() && in_session && pid.session != 0;
                reading.settle(result);
            }
        }
        self.apply_before_formulas(pids, &mut out, state.as_deref_mut());
        self.note_decoded(pids, &out);
        if later.iter().any(Option::is_some) {
            self.finish_later(pids, &mut out, later.clone(), state, now_secs);
        }
        self.note_decoded(pids, &out);
        self.mark_answered(pids, &mut out, &later);
        out
    }

    /// An own value whose answer decoded to no usable value gave none,
    /// although the car replied (#681).
    fn note_decoded(&mut self, pids: &[CustomPid], out: &[CustomReading]) {
        for (pid, reading) in pids.iter().zip(out) {
            if !reading.ok
                && let Some(outcome) = self.asks.own.get_mut(&pid.key)
                && *outcome == AskOutcome::Value
            {
                *outcome = AskOutcome::Replied;
            }
        }
    }

    /// The answered state of calculated values (#681): every source is
    /// followed through named values, and only inputs asked in this round
    /// count. Every asked input gave a value: answered. An asked input stayed
    /// silent or gave no value, and the formula has no result: not answered.
    /// An asked input gave no value, but the formula has a result without it
    /// (`COALESCE`): answered only if another asked input gave a value. No
    /// input from the car asked: neither, `answered` false. Standard PIDs
    /// that a chain delivers are left to the caller, see
    /// [`Self::chained_sources`].
    fn mark_answered(
        &self,
        pids: &[CustomPid],
        out: &mut [CustomReading],
        later: &[Option<Later>],
    ) {
        let sources = self.sources.clone();
        let round = Round {
            pids,
            sources: &sources,
        };
        for i in 0..pids.len() {
            if later[i].is_none() {
                continue;
            }
            let mut inputs = Vec::new();
            let mut seen = vec![i];
            self.collect_inputs(i, round, out, &mut seen, &mut inputs);
            if inputs.is_empty() {
                if matches!(later[i], Some(Later::Derived)) {
                    out[i].answered = false;
                }
                continue;
            }
            let all = inputs.iter().all(|&o| o == AskOutcome::Value);
            let any = inputs.contains(&AskOutcome::Value);
            out[i].answered = all || (out[i].ok && any);
        }
    }

    /// The outcomes of the car inputs of value `i`, through named values.
    fn collect_inputs(
        &self,
        i: usize,
        round: Round<'_>,
        out: &[CustomReading],
        seen: &mut Vec<usize>,
        inputs: &mut Vec<AskOutcome>,
    ) {
        if let Some(&outcome) = self.asks.own.get(&pids_key(round, i)) {
            inputs.push(outcome);
        }
        let pid = &round.pids[i];
        let eq = TorqueEquation::new(&pid.equation);
        let refs = references(&pid.equation);
        let follow = |j: usize, inputs: &mut Vec<AskOutcome>, seen: &mut Vec<usize>| {
            if !seen.contains(&j) {
                seen.push(j);
                self.collect_inputs(j, round, out, seen, inputs);
            }
        };
        if eq.uses_baro()
            && let Some(&outcome) = self.asks.standard.get(&0x33)
        {
            inputs.push(outcome);
        }
        let mut standard = eq.pid_refs();
        standard.extend(eq.raw_pid_refs());
        for reference in &standard {
            if let Some(j) = round.by_request(reference) {
                follow(j, inputs, seen);
            } else if let Some(number) = standard_pid(reference)
                && let Some(&outcome) = self.asks.standard.get(&number)
            {
                inputs.push(outcome);
            }
        }
        for name in refs.names.iter().chain(&refs.raw_names) {
            if let Some(j) = round.by_name(name) {
                follow(j, inputs, seen);
            }
        }
        let _ = out;
    }
}

fn pids_key(round: Round<'_>, i: usize) -> i32 {
    round.pids[i].key
}

/// A value that is evaluated after the answers of its round are in.
#[derive(Clone)]
enum Later {
    /// Its own answer, and whether it was read in the extended session.
    Answer(Answer, bool),
    /// Frames heard for a broadcast value.
    Monitored(Vec<Vec<u8>>),
    /// No request of its own: computed from other values only.
    Derived,
}

/// Whether value `i` of a round is still to be computed.
fn pending(i: usize, out: &[CustomReading], later: &[Option<Later>]) -> bool {
    later[i].is_some()
        && !out[i].ok
        && !out[i].no_value
        && !out[i].missing
        && !out[i].invalid
        && out[i].error.is_empty()
}

/// What PID `i` gave in this round, if it was read or computed.
fn value_of(i: usize, out: &[CustomReading]) -> Option<EquationValue> {
    let r = &out[i];
    let number = Some(r.value.value).filter(|v| v.is_finite());
    if !r.ok {
        None
    } else if r.value.text.is_empty() {
        number.map(EquationValue::Number)
    } else {
        Some(EquationValue::Text {
            text: if number.is_none() && r.value.text == BLANK {
                String::new()
            } else {
                r.value.text.clone()
            },
            number,
        })
    }
}

/// The values of one round, for BARO(), val{Name} and [pid].
struct RoundValues<'a> {
    round: Round<'a>,
    out: &'a [CustomReading],
    baro: Option<f64>,
    /// Final standard Mode 01 PID values (honoring active override chains).
    standard: &'a HashMap<u8, Option<f64>>,
    /// Raw decoded standard Mode 01 PID values from the vehicle, for RAW(pid).
    raw_standard: &'a HashMap<u8, Option<f64>>,
    /// Calculated values without their chains.
    raw_derived: &'a HashMap<i32, Option<f64>>,
    /// What one PID means in this equation alone, a helper of a stage.
    stage_input: Option<(u8, Option<f64>)>,
    /// The settings of the connected car, for car{Name}.
    car: &'a CarSettings,
}

impl EquationValues for RoundValues<'_> {
    fn baro_psi(&self) -> Option<f64> {
        self.baro
    }

    fn named(&self, name: &str) -> Option<EquationValue> {
        value_of(self.round.by_name(name)?, self.out)
    }

    fn by_pid(&self, pid: &str) -> Option<EquationValue> {
        if let Some((number, input)) = self.stage_input
            && standard_pid(pid) == Some(number)
        {
            return input.map(EquationValue::Number);
        }
        if let Some(number) = standard_pid(pid)
            && let Some(val) = self.standard.get(&number)
        {
            return (*val).map(EquationValue::Number);
        }
        if let Some(i) = self.round.by_request(pid) {
            return value_of(i, self.out);
        }
        let number = standard_pid(pid)?;
        let value = self.standard.get(&number).copied().flatten();
        value.map(EquationValue::Number)
    }

    fn raw_pid(&self, pid: &str) -> Option<EquationValue> {
        let number = standard_pid(pid)?;
        self.raw_standard
            .get(&number)
            .copied()
            .flatten()
            .map(EquationValue::Number)
    }

    fn raw_named(&self, name: &str) -> Option<EquationValue> {
        let i = self.round.by_name(name)?;
        match self.raw_derived.get(&self.round.pids[i].key) {
            Some(value) => value.map(EquationValue::Number),
            None => value_of(i, self.out),
        }
    }

    fn knows(&self, reference: &str) -> bool {
        self.round.by_name(reference).is_some()
            || self.round.by_request(reference).is_some()
            || standard_pid(reference).is_some()
    }

    fn car_setting(&self, name: &str) -> Option<f64> {
        CarSetting::from_name(name).and_then(|s| s.value(self.car))
    }

    fn car_value(&self, name: &str) -> Option<EquationValue> {
        match CarSetting::from_name(name).and_then(|s| s.read(self.car))? {
            super::equation::CarValue::Number(v) => Some(EquationValue::Number(v)),
            super::equation::CarValue::Text(text) => {
                Some(EquationValue::Text { text, number: None })
            }
        }
    }
}

/// Standard sea level pressure in psi, used for BARO() when PID 0133 is not
/// answered.
const SEA_LEVEL_PSI: f64 = 14.6959;
/// kPa to psi.
const KPA_TO_PSI: f64 = 0.145_037_737_7;

impl CustomPidReader<'_> {
    /// The barometric pressure in psi for BARO(): PID 0133 (kPa) read once
    /// per round at the default address, else the last one read, else
    /// standard sea level pressure. Torque uses 0133 the same way and falls
    /// back to the phone's pressure sensor or 14.6 psi.
    fn barometric_psi(&mut self) -> f64 {
        if !self.baro_asked {
            self.baro_asked = true;
            if self.supported_pids.is_empty() || self.supported_pids.contains(&0x33) {
                let baro = CustomPid {
                    request: "0133".to_string(),
                    ..CustomPid::default()
                };
                let answer = self.ask(&baro);
                let kpa = answer
                    .as_ref()
                    .ok()
                    .and_then(|data| data.first().copied())
                    .filter(|&k| k > 0);
                if self.sent {
                    let outcome = match (&answer, kpa) {
                        (_, Some(_)) => AskOutcome::Value,
                        (Ok(_), None) => AskOutcome::Replied,
                        (Err(_), None) if self.uds.refused().is_some() => AskOutcome::Replied,
                        (Err(_), None) => AskOutcome::Silent,
                    };
                    if outcome != AskOutcome::Silent {
                        self.asks.replied = true;
                    }
                    self.asks.standard.entry(0x33).or_insert(outcome);
                }
                if let Some(kpa) = kpa {
                    self.baro_psi = Some(f64::from(kpa) * KPA_TO_PSI);
                }
            }
        }
        self.baro_psi.unwrap_or(SEA_LEVEL_PSI)
    }

    /// Evaluates the values set aside in `later`, after the others are read.
    fn finish_later(
        &mut self,
        pids: &[CustomPid],
        out: &mut [CustomReading],
        later: Vec<Option<Later>>,
        mut state: Option<&mut EquationState>,
        now_secs: f64,
    ) {
        let sources = std::mem::take(&mut self.sources);
        let round = Round {
            pids,
            sources: &sources,
        };
        let needs_baro = later
            .iter()
            .enumerate()
            .any(|(i, l)| l.is_some() && self.equation(&pids[i].equation).uses_baro());
        let baro = if needs_baro {
            Some(self.barometric_psi())
        } else {
            None
        };

        // Standard PIDs named by [pid] or RAW(pid): separate final vs raw
        // caches per round, never querying unsupported PIDs or native PIDs
        // already owned by an active override chain.
        let mut standard: HashMap<u8, Option<f64>> = self.chain_overrides.clone();
        let mut raw_standard: HashMap<u8, Option<f64>> = HashMap::new();
        for (i, l) in later.iter().enumerate() {
            if l.is_none() {
                continue;
            }
            let eq = self.equation(&pids[i].equation);
            for reference in eq.raw_pid_refs() {
                let Some(number) = standard_pid(&reference) else {
                    continue;
                };
                if raw_standard.contains_key(&number) {
                    continue;
                }
                let value =
                    if !self.supported_pids.is_empty() && !self.supported_pids.contains(&number) {
                        None
                    } else {
                        self.ask_standard(number)
                    };
                raw_standard.insert(number, value);
            }
            for reference in eq.pid_refs() {
                let Some(number) = standard_pid(&reference) else {
                    continue;
                };
                if standard.contains_key(&number) || round.by_request(&reference).is_some() {
                    continue;
                }
                let value = if let Some(&cached) = raw_standard.get(&number) {
                    cached
                } else if !self.supported_pids.is_empty() && !self.supported_pids.contains(&number)
                {
                    None
                } else {
                    let decoded = self.ask_standard(number);
                    raw_standard.insert(number, decoded);
                    decoded
                };
                standard.insert(number, value);
            }
        }

        // Several passes: a derived value may refer to another one that is
        // computed later in the list. Each pass computes at least one value,
        // otherwise the rest refer to each other or to missing values.
        let car_settings = self.car_settings.clone();
        let raw_derived = std::mem::take(&mut self.raw_derived);
        let mut progress = true;
        while progress {
            progress = false;
            for i in 0..pids.len() {
                let Some(kind) = &later[i] else {
                    continue;
                };
                if !pending(i, out, &later) {
                    continue;
                }
                let eq = self.equation(&pids[i].equation);
                if references_pending(&eq, round, out, &later) {
                    continue;
                }
                let values = RoundValues {
                    round,
                    out,
                    baro,
                    standard: &standard,
                    raw_standard: &raw_standard,
                    raw_derived: &raw_derived,
                    stage_input: self.stage_inputs.get(&pids[i].key).copied(),
                    car: &car_settings,
                };
                // Decode into a value of its own: `values` reads `out`.
                let mut value = Self::base_value(&pids[i]);
                let mut in_session = false;
                // The sources in the list say themselves whether they answered.
                let mut answered = references(&pids[i].equation).pids.iter().any(|r| {
                    round.by_request(r).is_none()
                        && standard_pid(r).is_some_and(|n| {
                            !self.chain_overrides.contains_key(&n)
                                && standard.get(&n).copied().flatten().is_some()
                        })
                });
                let mut uncal = None;
                let result = match kind {
                    Later::Monitored(frames) => {
                        let r = self.decode_monitored(&pids[i], frames, &mut value);
                        answered |= r.is_ok();
                        r.map_err(EquationFault::Short)
                    }
                    Later::Answer(answer, session) => {
                        answered |= answer.is_ok();
                        in_session = *session && pids[i].session != 0;
                        uncal = self.uncalibrated_for(&pids[i], answer, &values, now_secs);
                        self.decode_with(
                            &pids[i],
                            answer,
                            &mut value,
                            &values,
                            state.as_deref_mut(),
                            now_secs,
                        )
                    }
                    Later::Derived => take(
                        eq.value_with_tables(
                            &[],
                            &values,
                            state.as_deref_mut(),
                            pids[i].key,
                            now_secs,
                            &self.lookup_tables,
                        ),
                        &pids[i],
                        &mut value,
                    ),
                };
                let reading = &mut out[i];
                reading.value = value;
                reading.uncalibrated = uncal;
                reading.answered = answered;
                reading.session = result.is_ok() && in_session;
                reading.settle(result);
                progress = true;
            }
        }
        // Whatever is left refers to a value that is not available, or the
        // references form a circle.
        for i in 0..pids.len() {
            if pending(i, out, &later) {
                out[i].value = Self::base_value(&pids[i]);
                out[i].error = if refers_to_missing(&pids[i].equation, round, &standard) {
                    l("Unbekannter Name", "Unknown name").to_string()
                } else {
                    l(
                        "Die Verweise bilden einen Kreis.",
                        "The references form a circle.",
                    )
                    .to_string()
                };
            }
        }
        self.sources = sources;
    }
}

/// Whether the equation refers to a name or request that no value of the
/// round has (and that is no standard PID asked for it).
fn refers_to_missing(
    equation: &str,
    round: Round<'_>,
    standard: &HashMap<u8, Option<f64>>,
) -> bool {
    let found = references(equation);
    for reference in found.pids {
        if round.by_request(&reference).is_some() {
            continue;
        }
        if standard_pid(&reference).is_some_and(|n| standard.contains_key(&n)) {
            continue;
        }
        return true;
    }
    found.names.iter().any(|name| round.by_name(name).is_none())
}

/// Whether the equation refers to a value of this round that is still to be
/// computed.
fn references_pending(
    eq: &TorqueEquation,
    round: Round<'_>,
    out: &[CustomReading],
    later: &[Option<Later>],
) -> bool {
    if !eq.uses_references() {
        return false;
    }
    let found = references(eq.text());
    let by_request = found.pids.iter().filter_map(|r| round.by_request(r));
    let by_name = found.names.iter().filter_map(|n| round.by_name(n));
    by_request.chain(by_name).any(|i| pending(i, out, later))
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
        self.sent = false;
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
            if let Some(default) = legacy_default_header(legacy_protocol(elm)) {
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
