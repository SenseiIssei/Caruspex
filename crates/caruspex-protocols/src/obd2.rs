//! EOBD services: read/clear faults, live values, freeze frame, readiness, VIN.
//!
//! Several control units: on CAN the engine (7E8), the transmission (7E9) and
//! sometimes a hybrid controller answer the same request. With headers off
//! their answers are mixed; switch them on with `Elm327::set_headers(true)` and
//! every fault, readiness block, mode 06 and mode 09 result carries the
//! address of its control unit (`ecu_source`) and a plain name (`ecu`).

use std::collections::{BTreeMap, BTreeSet};

use caruspex_data::dtc::{decode_dtc, is_throttle_dtc, lookup_dtc};
use caruspex_data::failure_types::failure_type_text;
use caruspex_data::monitor_tests::{
    monitor_component_name, monitor_scale, monitor_test_name, monitor_test_name_can, oxygen_scale,
    oxygen_test_name, unnamed_component,
};
use caruspex_data::pids::{
    PidCategory, PidReading, PidSpec, decode_pid, find_pid, monitors_b, monitors_c,
    monitors_c_diesel,
};
use caruspex_i18n::{Language, Text, l, language};
use caruspex_link::elm327::DEFAULT_REQUEST_TIMEOUT_MS;
use caruspex_link::{Elm327, ElmResult, ElmStatus, Groups};

use crate::ecu_address::{EcuRole, ecu_display_name, ecu_role};
use crate::uds::cut_list_error;

mod on_uds;
pub use on_uds::EmissionClass;

/// How many freeze frames `Obd2::read_freeze_frames` asks for by default.
pub const DEFAULT_FREEZE_FRAMES: usize = 4;

/// Asked of a car that answers but lists no PID at all: engine speed, coolant
/// and road speed first, then what a petrol or diesel engine of any age has.
const USUAL_PIDS: [i32; 14] = [
    0x0C, 0x05, 0x0D, 0x04, 0x06, 0x07, 0x0B, 0x0E, 0x0F, 0x10, 0x11, 0x1F, 0x2F, 0x42,
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fault {
    pub code: String,
    /// "gespeichert"/"stored", "sporadisch"/"intermittent",
    /// "dauerhaft"/"permanent" (active language)
    pub kind: String,
    pub text: String,
    pub throttle_related: bool,
    /// Which control unit reported it, e.g. "Motor (7E8)" / "Engine (7E8)".
    /// Empty while headers are off.
    pub ecu: String,
    /// Raw address: "7E8", "18DAF110", "10"
    pub ecu_source: String,
    /// Third byte of the code (SAE J2012-DA), what kind of fault it is. Only
    /// OBD over UDS sends it; 0 everywhere else and if the car says nothing.
    pub failure_type: u8,
    /// How much the fault matters for the emissions, only from WWH-OBD.
    pub emission_class: Option<EmissionClass>,
}

impl Fault {
    /// "P2002-64", or just "P2002" without a failure type.
    pub fn full_code(&self) -> String {
        full_code(&self.code, self.failure_type)
    }

    /// The failure type in words, empty without one.
    pub fn failure_text(&self) -> String {
        failure_type_text(i32::from(self.failure_type))
    }
}

/// A code with its failure type, the way the UDS units show it.
pub fn full_code(code: &str, failure_type: u8) -> String {
    if failure_type == 0 {
        code.to_string()
    } else {
        format!("{code}-{failure_type:02X}")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadinessItem {
    pub name: String,
    pub ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VehicleStatus {
    pub mil_on: bool,
    pub fault_count: i32,
    pub readiness: Vec<ReadinessItem>,
    pub valid: bool,
    /// Diesel: different readiness monitors.
    pub compression_ignition: bool,
    /// See [`Fault::ecu`].
    pub ecu: String,
    pub ecu_source: String,
}

/// One readiness monitor on the current drive cycle (mode 01, PID 41).
///
/// PID 01 says whether a self-test finished at some point since the fault
/// memory was last cleared. PID 41 says what happened on this drive only:
/// whether the control unit lets the test run at all this time (`enabled`;
/// it switches tests off when, for example, the outside air is too cold or
/// the tank too empty) and whether it has finished (`complete`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CycleMonitor {
    /// The same name as the matching [`ReadinessItem`] of PID 01.
    pub name: String,
    pub enabled: bool,
    pub complete: bool,
}

/// A result from on-board component monitoring (mode 06).
///
/// This is the most detailed part of EOBD: for every internal test the control
/// unit reports not just passed or failed, but the measured value together
/// with its lower and upper limit. So you can see how close a component is to
/// its limits long before the warning lamp comes on.
///
/// On CAN, `component_id` is the monitor ID (OBDMID, e.g. 0xA2 = misfire
/// cylinder 1) and `test_id` the test ID (TID, e.g. 0x0C = misfires in the
/// current driving cycle). On the K-line both numbers belong to the maker, the
/// value has no known unit and there is only one of the two limits.
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorResult {
    pub test_id: i32,
    pub component_id: i32,
    /// Plain-text name of the test, if known.
    pub name: String,
    /// Plain-text name of the component.
    pub component: String,
    pub value: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub unit: String,
    pub has_minimum: bool,
    pub has_maximum: bool,
    pub passed: bool,
    /// Decoded with the CAN layout (OBDMID/TID).
    pub can: bool,
    /// CAN only: the unit and scaling ID.
    pub unit_and_scaling: i32,
    /// See [`Fault::ecu`].
    pub ecu: String,
    pub ecu_source: String,
}

impl Default for MonitorResult {
    fn default() -> Self {
        Self {
            test_id: 0,
            component_id: 0,
            name: String::new(),
            component: String::new(),
            value: 0.0,
            minimum: 0.0,
            maximum: 0.0,
            unit: String::new(),
            has_minimum: false,
            has_maximum: false,
            passed: true,
            can: false,
            unit_and_scaling: 0,
            ecu: String::new(),
            ecu_source: String::new(),
        }
    }
}

/// Misfire counts of one cylinder (or of the whole engine), taken from the
/// mode 06 results on CAN: monitor 0xA1 is the engine as a whole, 0xA2 to
/// 0xAD are cylinders 1 to 12. Test 0x0B is the weighted average over the
/// last ten driving cycles, test 0x0C the count of the current (or last)
/// driving cycle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MisfireCount {
    /// 0 = whole engine
    pub cylinder: i32,
    /// "Zylinder 3" / "Cylinder 3", "Motor gesamt"
    pub name: String,
    pub current_cycle: f64,
    pub average_ten_cycles: f64,
    pub has_current: bool,
    pub has_average: bool,
    /// A plain sentence for non-mechanics.
    pub text: String,
    pub ecu: String,
    pub ecu_source: String,
}

/// Result of an oxygen sensor test (mode 05). Only exists on vehicles without
/// CAN, i.e. exactly the older ones like the Audi A2.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OxygenSensorTest {
    pub test_id: i32,
    pub sensor: i32,
    pub name: String,
    pub value: f64,
    pub unit: String,
}

/// Identifiers from mode 09.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VehicleIdentity {
    pub vin: String,
    /// Several are joined with ", ".
    pub calibration_id: String,
    /// CVN as hex, several joined with ", ".
    pub calibration_verification: String,
    pub ecu_name: String,
}

/// In-use performance tracking (mode 09, InfoType 0x08 for spark ignition,
/// 0x0B for compression ignition). For every monitor the control unit counts
/// how often the test ran to the end (completed) and how often the driving
/// conditions would have allowed it (conditions). The ratio shows whether a
/// monitor runs often enough in everyday driving.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InUseCounter {
    pub name: String,
    pub completed: i32,
    pub conditions: i32,
    /// completed / conditions, 0 if conditions == 0
    pub ratio: f64,
    pub has_ratio: bool,
    /// Plain sentence.
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InUsePerformance {
    pub valid: bool,
    /// 0x08 spark ignition, 0x0B compression ignition
    pub spark_ignition: bool,
    /// Driving cycles that met the OBD conditions.
    pub obd_conditions: i32,
    /// Ignition cycles counted.
    pub ignition_cycles: i32,
    pub monitors: Vec<InUseCounter>,
}

impl Default for InUsePerformance {
    fn default() -> Self {
        Self {
            valid: false,
            spark_ignition: true,
            obd_conditions: 0,
            ignition_cycles: 0,
            monitors: Vec::new(),
        }
    }
}

/// Everything mode 09 tells about one control unit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EcuInfo {
    /// "7E8", empty while headers are off.
    pub ecu_source: String,
    /// "Motor (7E8)", empty while headers are off.
    pub ecu: String,
    /// InfoType 0x0A, e.g. "ECM-EngineControl".
    pub name: String,
    /// InfoType 0x02.
    pub vin: String,
    /// InfoType 0x04.
    pub calibration_ids: Vec<String>,
    /// InfoType 0x06, hex "1A2B3C4D".
    pub cvns: Vec<String>,
    /// InfoType 0x0D, engine serial number.
    pub esn: String,
    /// InfoType 0x08 or 0x0B.
    pub in_use: InUsePerformance,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveValue {
    pub pid: i32,
    /// Series id, see `live_key` in caruspex-data; == pid for sub 0.
    pub key: i32,
    pub sub: i32,
    pub name: String,
    pub value: f64,
    /// Set if this is a status value.
    pub text: String,
    pub unit: String,
    pub warn: bool,
    pub category: PidCategory,
    pub display_min: f64,
    pub display_max: f64,
    /// See [`Fault::ecu`].
    pub ecu: String,
    pub ecu_source: String,
}

/// One freeze frame (mode 02). A control unit may keep several: frame 0 is
/// the one the standard requires, further frames belong to later faults.
/// PID 02 of each frame names the fault that stored it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreezeFrame {
    pub frame: i32,
    /// E.g. "P0300".
    pub dtc: String,
    /// See [`Fault::failure_type`].
    pub failure_type: u8,
    /// See [`Fault::ecu`], empty while headers are off.
    pub ecu: String,
    pub ecu_source: String,
    /// All values of the frame, sub-values included.
    pub values: Vec<LiveValue>,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn source_at(result: &ElmResult, index: usize) -> String {
    result.sources.get(index).cloned().unwrap_or_default()
}

fn no_fault_memory() -> String {
    l(
        "Das Auto antwortet, aber nicht auf die Frage nach dem Fehlerspeicher.",
        "The car answers, but not the question about its fault memory.",
    )
    .to_string()
}

/// [`no_fault_memory`] with the pending and permanent codes that did come.
fn stored_codes_unread(others: &[Fault]) -> String {
    let mut text = no_fault_memory();
    if !others.is_empty() {
        let codes: Vec<&str> = others.iter().map(|f| f.code.as_str()).collect();
        text.push(' ');
        text.push_str(l(
            "Gelesen wurden nur diese Codes: ",
            "Only these codes were read: ",
        ));
        text.push_str(&codes.join(", "));
    }
    text
}

/// The data bytes as the PID table reads them.
fn ints(data: &[u8]) -> Vec<i32> {
    data.iter().map(|&b| i32::from(b)).collect()
}

/// Four mask bytes as one big-endian number.
fn mask_of(bytes: &[u8]) -> u32 {
    (u32::from(bytes[0]) << 24)
        | (u32::from(bytes[1]) << 16)
        | (u32::from(bytes[2]) << 8)
        | u32::from(bytes[3])
}

/// Numbers in the active language: a decimal comma in German.
fn decimal(value: f64, digits: usize) -> String {
    let out = format!("{value:.digits$}");
    if language() == Language::German {
        out.replace('.', ",")
    } else {
        out
    }
}

/// Groups the messages of a response by sender, in the order the senders
/// first appear. Without headers everything lands in one group.
fn group_by_source(result: &ElmResult) -> Vec<(String, Vec<Vec<u8>>)> {
    let mut groups: Vec<(String, Vec<Vec<u8>>)> = Vec::new();
    for (i, message) in result.messages.iter().enumerate() {
        let source = source_at(result, i);
        match groups.iter_mut().find(|g| g.0 == source) {
            Some(group) => group.1.push(message.clone()),
            None => groups.push((source, vec![message.clone()])),
        }
    }
    groups
}

fn decode_status(data: &[u8]) -> VehicleStatus {
    let mut status = VehicleStatus::default();
    // PID echo
    let data = if data.first() == Some(&0x01) {
        &data[1..]
    } else {
        data
    };
    if data.len() < 4 {
        return status;
    }

    status.valid = true;
    status.mil_on = (data[0] & 0x80) != 0;
    status.fault_count = i32::from(data[0] & 0x7F);
    let (b, c, d) = (i32::from(data[1]), i32::from(data[2]), i32::from(data[3]));
    for m in monitors_b() {
        if b & m.mask != 0 {
            status.readiness.push(ReadinessItem {
                name: m.name.to_string(),
                ready: (b & (m.mask << 4)) == 0,
            });
        }
    }
    // Bit 3 of byte B: 0 = spark ignition, 1 = compression ignition. The
    // bits of bytes C and D mean different monitors on the two.
    status.compression_ignition = (b & 0x08) != 0;
    let monitors = if status.compression_ignition {
        monitors_c_diesel()
    } else {
        monitors_c()
    };
    for m in monitors {
        if c & m.mask != 0 {
            status.readiness.push(ReadinessItem {
                name: m.name.to_string(),
                ready: (d & m.mask) == 0,
            });
        }
    }
    status
}

/// Decodes PID 41 (monitor status this drive cycle). Bytes B, C and D are
/// laid out like those of PID 01: in byte B bits 0 to 2 say "enabled" and
/// bits 4 to 6 "not complete", byte C says "enabled" and byte D "not
/// complete". Byte A is reserved. Bit 3 of byte B is reserved here, so the
/// engine type comes from PID 01. Only the monitors in `supported` (the names
/// of PID 01) are kept, in that order; with no PID 01 at hand, the enabled
/// ones.
fn decode_cycle(
    data: &[u8],
    compression_ignition: bool,
    supported: &[ReadinessItem],
) -> Vec<CycleMonitor> {
    let data = if data.first() == Some(&0x41) {
        &data[1..]
    } else {
        data
    };
    if data.len() < 4 {
        return Vec::new();
    }
    let (b, c, d) = (i32::from(data[1]), i32::from(data[2]), i32::from(data[3]));
    let mut all: Vec<CycleMonitor> = Vec::new();
    for m in monitors_b() {
        all.push(CycleMonitor {
            name: m.name.to_string(),
            enabled: b & m.mask != 0,
            // A test switched off on this drive cannot have finished on it,
            // whatever its completion bit says.
            complete: b & m.mask != 0 && b & (m.mask << 4) == 0,
        });
    }
    let monitors = if compression_ignition {
        monitors_c_diesel()
    } else {
        monitors_c()
    };
    for m in monitors {
        all.push(CycleMonitor {
            name: m.name.to_string(),
            enabled: c & m.mask != 0,
            complete: c & m.mask != 0 && d & m.mask == 0,
        });
    }
    if supported.is_empty() {
        all.retain(|m| m.enabled);
        return all;
    }
    supported
        .iter()
        .filter_map(|item| all.iter().find(|m| m.name == item.name).cloned())
        .collect()
}

fn make_value(spec: &PidSpec, reading: &PidReading<'_>, source: &str) -> LiveValue {
    LiveValue {
        pid: spec.pid,
        key: reading.spec.key,
        sub: reading.spec.sub,
        name: reading.spec.name.to_string(),
        unit: reading.spec.unit.to_string(),
        value: reading.value,
        text: reading.spec.text_of(reading.value).unwrap_or_default(),
        warn: reading.spec.warns(reading.value),
        category: spec.category,
        display_min: reading.spec.display_min,
        display_max: reading.spec.display_max,
        ecu_source: source.to_string(),
        ecu: ecu_display_name(source),
    }
}

/// The mode 01 request for these PIDs: "010C", "010C0D05".
fn pid_command(pids: &[i32]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut command = String::with_capacity(2 + 2 * pids.len());
    command.push_str("01");
    for &pid in pids {
        if !(0..=0xFF).contains(&pid) {
            // Not a mode 01 PID; written as before.
            command.push_str(&format!("{pid:02X}"));
            continue;
        }
        let byte = pid as usize;
        command.push(char::from(HEX[byte >> 4]));
        command.push(char::from(HEX[byte & 0x0F]));
    }
    command
}

fn from_engine(result: &ElmResult, index: usize) -> bool {
    result
        .sources
        .get(index)
        .is_some_and(|source| ecu_role(source) == EcuRole::Engine)
}

/// The order in which the messages of an answer may claim a PID: the
/// engine's first (7E8, 18DAF110, source byte 10 on the K-line, as
/// `ecu_role` reads them), then the others by their address. Several control
/// units answer the vehicle speed, for example, and the order of their
/// answers says little: a transmission's single frame is complete before the
/// engine's multi-frame answer. It also changes from one request to the next,
/// so without an engine (electric cars and hybrids of Renault answer from DA,
/// DB, DE, DF and E3) the value would jump between two units. With
/// `every_ecu`, or headers off (no sources), simply the order of the answer.
fn engine_first(result: &ElmResult, every_ecu: bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..result.messages.len()).collect();
    if !every_ecu && !result.sources.is_empty() {
        order.sort_by_key(|&i| (!from_engine(result, i), result.sources.get(i)));
    }
    order
}

/// Whether the data of a PID says nothing: every byte is FF, which control
/// units send for a value they do not have. FF is also a real reading (100 %
/// load), so this only decides between several units, and a single byte of
/// the engine always counts.
fn says_ff(data: &[u8], engine: bool) -> bool {
    !data.is_empty() && !(engine && data.len() == 1) && data.iter().all(|&b| b == 0xFF)
}

/// The values of one PID in the answer to its single request, optionally
/// those of every control unit.
fn pid_values(pid: i32, result: &ElmResult, every_ecu: bool) -> Vec<LiveValue> {
    let mut out = Vec::new();
    let Some(spec) = find_pid(pid) else {
        return out;
    };
    if !result.ok() || result.messages.is_empty() {
        return out;
    }
    // Several control units may answer (vehicle speed comes from engine and
    // transmission); the engine's answer counts, else the first other one.
    // One of nothing but FF counts only if no unit says anything else.
    let mut order = engine_first(result, every_ecu);
    if !every_ecu {
        order.sort_by_key(|&i| {
            let data = result.messages[i].get(1..).unwrap_or_default();
            says_ff(data, from_engine(result, i))
        });
    }
    for i in order {
        let message = &result.messages[i];
        if message.first().map(|&b| i32::from(b)) != Some(pid) {
            continue;
        }
        let data = ints(&message[1..]);
        let source = source_at(result, i);
        for reading in decode_pid(spec, &data) {
            out.push(make_value(spec, &reading, &source));
        }
        if !out.is_empty() && !every_ecu {
            break;
        }
    }
    out
}

/// The values in one answer to a mode 01 request for `pids`, decoded the
/// way [`Obd2::read_live_batch`] decodes it: one PID like `read_live_all`,
/// several like one group, where an answer that does not add up gives
/// nothing. With several control units the engine keeps a PID it answers,
/// else the first other one that answers it. Reading a recording goes through here, so it shows the numbers
/// the live view showed.
pub fn mode01_answer_values(pids: &[i32], result: &ElmResult) -> Vec<LiveValue> {
    if let [pid] = pids {
        return pid_values(*pid, result, false);
    }
    let mut values: BTreeMap<i32, Vec<LiveValue>> = BTreeMap::new();
    if Obd2::take_group(pids, result, false, &mut values).is_none() {
        return Vec::new();
    }
    pids.iter()
        .filter_map(|pid| values.remove(pid))
        .flatten()
        .collect()
}

// ---------------------------------------------------------------------------
// Several PIDs per request (CAN only)
// ---------------------------------------------------------------------------

/// Whether a PID may go into a multi-PID request: known to the PID table,
/// not a range marker, and with a length that does not vary between control
/// units (0x68 is three bytes on older ones and seven on newer ones).
pub fn batchable_pid(pid: i32) -> bool {
    if pid <= 0 || pid > 0xFF || pid % 0x20 == 0 {
        return false;
    }
    // PID 0x68 (intake air temperature sensors) is three bytes on older
    // control units and seven on newer ones. Inside a combined answer a
    // wrong length would shift every PID after it, so it is asked alone.
    if pid == 0x68 {
        return false;
    }
    // No car's answer to the battery values after 0xB2 is known yet, only
    // their length on paper. Asked alone, a different length does no harm.
    if pid > 0xB2 {
        return false;
    }
    find_pid(pid).is_some_and(|spec| spec.bytes >= 1)
}

/// Splits one mode 01 answer to a multi-PID request into its values. `data`
/// is the message without the service byte: PID, its data bytes, next PID,
/// ... The length of each block comes from the PID table. Only PIDs listed in
/// `requested` are accepted, each once. Padding bytes after the last block are
/// ignored. `None` if the message does not add up (unknown PID, short data,
/// leftover bytes).
pub fn split_multi_pid_answer(data: &[u8], requested: &[i32]) -> Option<Vec<(i32, Vec<u8>)>> {
    let mut blocks: Vec<(i32, Vec<u8>)> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut pos = 0;
    while pos < data.len() {
        let pid = i32::from(data[pos]);
        let wanted = requested.contains(&pid) && !seen.contains(&pid);
        if !wanted {
            // Some control units fill the rest of the frame. Bytes that can
            // only be padding are fine after at least one complete block.
            let padding = !blocks.is_empty()
                && data[pos..]
                    .iter()
                    .all(|&b| b == 0x00 || b == 0x55 || b == 0xAA || b == 0xCC);
            return padding.then_some(blocks);
        }
        let spec = find_pid(pid)?;
        if spec.bytes < 1 {
            return None;
        }
        let length = spec.bytes as usize;
        if pos + 1 + length > data.len() {
            return None;
        }
        blocks.push((pid, data[pos + 1..pos + 1 + length].to_vec()));
        seen.insert(pid);
        pos += 1 + length;
    }
    (!blocks.is_empty()).then_some(blocks)
}

// ---------------------------------------------------------------------------
// Mode 09 decoders, public for tests. `messages` are the responses of one
// control unit without the service byte, each starting with the InfoType.
// On CAN one message holds everything (InfoType, number of items, data); on
// the K-line every message holds a sequence number and four data bytes.
// ---------------------------------------------------------------------------

pub fn info_payload(messages: &[Vec<u8>]) -> Vec<u8> {
    let mut payload = Vec::new();
    if messages.is_empty() {
        return payload;
    }

    // K-line: several short messages "InfoType, sequence number, 4 bytes".
    // Put them in sequence order, the adapter keeps the order anyway.
    let kline = messages.len() > 1 && messages.iter().all(|m| m.len() <= 6);
    let mut ordered: Vec<&Vec<u8>> = messages.iter().collect();
    if kline {
        ordered.sort_by_key(|m| if m.len() > 1 { m[1] } else { 0 });
    }
    // Both layouts start with the InfoType and one counting byte (number of
    // data items on CAN, sequence number on the K-line).
    for m in ordered {
        if m.len() > 2 {
            payload.extend_from_slice(&m[2..]);
        }
    }
    payload
}

pub fn info_text(payload: &[u8]) -> String {
    let text: String = payload
        .iter()
        .filter(|&&b| (0x20..0x7F).contains(&b))
        .map(|&b| b as char)
        .collect();
    text.trim_matches(' ').to_string()
}

/// The ECU name of mode 09 PID 0A is 20 bytes (SAE J1979). With headers off
/// the answers of two units arrive as one, so only the first 20 bytes count;
/// otherwise "ECM-EngineControl" and "TCM-TransmissionCtl" run together.
pub fn ecu_name(payload: &[u8]) -> String {
    info_text(&payload[..payload.len().min(20)])
}

/// Calibration IDs are 16 characters each, padded with zero bytes.
pub fn info_calibration_ids(payload: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 16 <= payload.len() {
        let id = info_text(&payload[i..i + 16]);
        if !id.is_empty() {
            out.push(id);
        }
        i += 16;
    }
    // Some control units leave out the padding of the last ID; whatever
    // text is left over still counts.
    let rest = payload.len() - payload.len() % 16;
    let tail = info_text(&payload[rest..]);
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

/// Calibration verification numbers are four binary bytes each.
pub fn info_cvns(payload: &[u8]) -> Vec<String> {
    payload
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| format!("{:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2], c[3]))
        .collect()
}

/// After the two general counters come pairs: completed, conditions met.
const SPARK_MONITORS: [Text; 13] = [
    Text::new("Katalysator Bank 1", "Catalyst bank 1"),
    Text::new("Katalysator Bank 2", "Catalyst bank 2"),
    Text::new("Lambdasonde Bank 1", "Oxygen sensor bank 1"),
    Text::new("Lambdasonde Bank 2", "Oxygen sensor bank 2"),
    Text::new(
        "Abgasrückführung und Nockenwellenverstellung",
        "EGR and VVT",
    ),
    Text::new("Sekundärluft", "Secondary air"),
    Text::new("Tankentlüftung", "Evaporative system"),
    Text::new(
        "Hintere Lambdasonde Bank 1",
        "Secondary oxygen sensor bank 1",
    ),
    Text::new(
        "Hintere Lambdasonde Bank 2",
        "Secondary oxygen sensor bank 2",
    ),
    Text::new(
        "Gemischverteilung der Zylinder Bank 1",
        "Air-fuel ratio imbalance bank 1",
    ),
    Text::new(
        "Gemischverteilung der Zylinder Bank 2",
        "Air-fuel ratio imbalance bank 2",
    ),
    Text::new(
        "Benzinpartikelfilter Bank 1",
        "Gasoline particulate filter bank 1",
    ),
    Text::new(
        "Benzinpartikelfilter Bank 2",
        "Gasoline particulate filter bank 2",
    ),
];

const COMPRESSION_MONITORS: [Text; 8] = [
    Text::new("Oxidationskatalysator (NMHC)", "NMHC catalyst"),
    Text::new("Stickoxid-Katalysator (SCR)", "NOx catalyst (SCR)"),
    Text::new("NOx-Speicherkatalysator", "NOx adsorber"),
    Text::new("Partikelfilter", "Particulate filter"),
    Text::new("Abgassensor", "Exhaust gas sensor"),
    Text::new(
        "Abgasrückführung und Nockenwellenverstellung",
        "EGR and VVT",
    ),
    Text::new("Ladedruck", "Boost pressure"),
    Text::new("Kraftstoffsystem", "Fuel system"),
];

fn in_use_counter(name: String, completed: i32, conditions: i32) -> InUseCounter {
    let has_ratio = conditions > 0;
    let ratio = if has_ratio {
        f64::from(completed) / f64::from(conditions)
    } else {
        0.0
    };
    let text = if !has_ratio {
        if completed == 0 {
            l(
                "noch keine passende Fahrt erkannt",
                "no suitable trip recorded yet",
            )
            .to_string()
        } else {
            format!("{}{}", completed, l(" Mal geprüft", " times checked"))
        }
    } else {
        format!(
            "{}{}{}{}{}",
            completed,
            l(" Mal geprüft bei ", " times checked in "),
            conditions,
            l(" passenden Fahrten, Quote ", " suitable trips, ratio "),
            decimal(ratio, 2)
        )
    };
    InUseCounter {
        name,
        completed,
        conditions,
        ratio,
        has_ratio,
        text,
    }
}

pub fn info_in_use_performance(info_type: i32, payload: &[u8]) -> InUsePerformance {
    let mut perf = InUsePerformance {
        spark_ignition: info_type != 0x0B,
        ..InUsePerformance::default()
    };
    let names: &[Text] = if perf.spark_ignition {
        &SPARK_MONITORS
    } else {
        &COMPRESSION_MONITORS
    };

    let counters: Vec<i32> = payload
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| (i32::from(p[0]) << 8) | i32::from(p[1]))
        .collect();
    if counters.len() < 2 {
        return perf;
    }

    perf.valid = true;
    perf.obd_conditions = counters[0];
    perf.ignition_cycles = counters[1];
    let mut pair = 0;
    while 2 + 2 * pair + 1 < counters.len() {
        let name = match names.get(pair) {
            Some(text) => text.get().to_string(),
            None => format!("{}{}", l("Überwachung ", "Monitor "), pair + 1),
        };
        let completed = counters[2 + 2 * pair];
        let conditions = counters[2 + 2 * pair + 1];
        perf.monitors
            .push(in_use_counter(name, completed, conditions));
        pair += 1;
    }
    perf
}

/// Pulls the misfire counters out of the mode 06 results. Cylinders come in
/// order, the whole engine first. Empty if the control unit has no misfire
/// monitor results (K-line vehicles: the test numbers are not standardized
/// there, so nothing is guessed).
pub fn misfire_counts(results: &[MonitorResult]) -> Vec<MisfireCount> {
    // Keyed by sender and cylinder so two engines' worth of data (rare, but
    // possible with headers on) stay apart and the order is stable.
    let mut found: BTreeMap<(String, i32), MisfireCount> = BTreeMap::new();
    for r in results {
        if !r.can || r.component_id < 0xA1 || r.component_id > 0xAD {
            continue;
        }
        if r.test_id != 0x0B && r.test_id != 0x0C {
            continue;
        }
        // 0 = whole engine
        let cylinder = r.component_id - 0xA1;
        let m = found.entry((r.ecu_source.clone(), cylinder)).or_default();
        m.cylinder = cylinder;
        m.ecu = r.ecu.clone();
        m.ecu_source = r.ecu_source.clone();
        if r.test_id == 0x0B {
            m.average_ten_cycles = r.value;
            m.has_average = true;
        } else {
            m.current_cycle = r.value;
            m.has_current = true;
        }
    }

    let count = |v: f64| ((v + 0.5) as i64).to_string();
    let mut out = Vec::new();
    for (_, mut m) in found {
        m.name = if m.cylinder == 0 {
            l("Motor gesamt", "Whole engine").to_string()
        } else {
            format!("{}{}", l("Zylinder ", "Cylinder "), m.cylinder)
        };
        let mut text = format!("{}: ", m.name);
        if m.has_current {
            if m.current_cycle < 0.5 {
                text.push_str(l(
                    "keine Aussetzer in der aktuellen Fahrt",
                    "no misfires in the current trip",
                ));
            } else {
                text.push_str(&count(m.current_cycle));
                text.push_str(l(
                    " Aussetzer in der aktuellen Fahrt",
                    " misfires in the current trip",
                ));
            }
        }
        if m.has_average {
            if m.has_current {
                text.push_str(", ");
            }
            text.push_str(l("im Schnitt ", "on average "));
            text.push_str(&decimal(m.average_ten_cycles, 1));
            text.push_str(l(
                " je Fahrt über die letzten 10 Fahrten",
                " per trip over the last 10 trips",
            ));
        }
        m.text = text + ".";
        out.push(m);
    }
    out
}

// ---------------------------------------------------------------------------
// The services
// ---------------------------------------------------------------------------

/// The EOBD services on a connected adapter.
pub struct Obd2<'a> {
    elm: &'a mut Elm327,
    batch_refused: BTreeSet<i32>,
    /// The last [`Self::read_live_batch`] got a reply from the car, a refusal
    /// (7F) as well.
    live_replied: bool,
}

impl<'a> Obd2<'a> {
    pub fn new(elm: &'a mut Elm327) -> Self {
        Self {
            elm,
            batch_refused: BTreeSet::new(),
            live_replied: false,
        }
    }

    /// Like `new`, but with the batch memory of an earlier `Obd2` on the same
    /// session (see [`Obd2::batch_refused_pids`]), so a caller that cannot
    /// keep the borrow alive does not try the refused groups again.
    pub fn with_batch_memory(elm: &'a mut Elm327, refused: BTreeSet<i32>) -> Self {
        Self {
            elm,
            batch_refused: refused,
            live_replied: false,
        }
    }

    /// Whether the last [`Self::read_live_batch`] got a reply from the car,
    /// a refusal as well.
    pub fn live_replied(&self) -> bool {
        self.live_replied
    }

    /// The adapter underneath, e.g. to switch headers between two reads.
    pub fn elm(&mut self) -> &mut Elm327 {
        self.elm
    }

    /// The answer ids of the control units that take part in OBD ("18DAF110"),
    /// each once. Empty while headers are off.
    pub fn answering_units(&mut self) -> Vec<String> {
        let result = self.elm.request("0100", 0x01, DEFAULT_REQUEST_TIMEOUT_MS);
        let mut out: Vec<String> = Vec::new();
        for source in result.sources {
            if !source.is_empty() && !out.contains(&source) {
                out.push(source);
            }
        }
        out
    }

    /// The codes of one service. `cut` is raised when a part of an answer
    /// got lost, also when asked again.
    fn read_codes(
        &mut self,
        service: &str,
        sid: u8,
        kind: &str,
        cut: &mut bool,
    ) -> Result<Vec<Fault>, (ElmStatus, String)> {
        self.read_codes_whole(service, sid, kind, cut)
            .map(|(codes, _)| codes)
    }

    /// The codes, and whether every answer was whole: on CAN the number in
    /// front says how many there are, and a long answer that lost a frame
    /// brings fewer.
    fn read_codes_whole(
        &mut self,
        service: &str,
        sid: u8,
        kind: &str,
        cut: &mut bool,
    ) -> Result<(Vec<Fault>, bool), (ElmStatus, String)> {
        let mut out: Vec<Fault> = Vec::new();
        let on_can = self.elm.is_can();
        let mut whole = true;
        let on_uds = self.elm.obd_on_uds();
        let mut result = self.ask_for_codes(service, sid);
        if result.incomplete {
            // A frame seldom gets lost twice. Without headers the frames of
            // two control units may also have been mixed up; with them they
            // can be told apart.
            let extra_headers = !self.elm.headers_on() && self.elm.set_headers(true);
            result = self.ask_for_codes(service, sid);
            if extra_headers {
                self.elm.set_headers(false);
                result.sources.clear();
            }
            // Silence the second time does not make the first answer whole.
            *cut |= result.incomplete || !result.ok();
        }
        if !result.ok() {
            return Err((result.status, result.message));
        }
        if on_uds {
            return on_uds::faults(&result, kind).ok_or((ElmStatus::NoData, String::new()));
        }

        for (m, data) in result.messages.iter().enumerate() {
            let source = source_at(&result, m);
            // On CAN the number of codes comes first, on K-line it does not.
            // Odd length means: the first byte is the count.
            // Only CAN has answers of more than three codes, and one that
            // ends in the middle may have any length.
            let long = result.incomplete && data.len() > 6;
            let start = if data.len() % 2 == 1 || long { 1 } else { 0 };
            if on_can && (start == 0 || data.len() - 1 < 2 * usize::from(data[0])) {
                whole = false;
            }
            let mut i = start;
            while i + 1 < data.len() {
                let code = decode_dtc(i32::from(data[i]), i32::from(data[i + 1]));
                i += 2;
                if code.is_empty() {
                    continue;
                }
                if out.iter().any(|f| f.code == code && f.ecu_source == source) {
                    continue;
                }
                out.push(Fault {
                    kind: kind.to_string(),
                    // Without the brand only the meaning SAE gives every
                    // car: whoever knows the brand looks it up again.
                    text: lookup_dtc(&code, "").text,
                    throttle_related: is_throttle_dtc(&code),
                    ecu: ecu_display_name(&source),
                    ecu_source: source.clone(),
                    code,
                    ..Fault::default()
                });
            }
        }
        Ok((out, whole))
    }

    /// Over UDS the answer as the car sent it: the classic form has no room
    /// for the third byte and the class.
    fn ask_for_codes(&mut self, service: &str, sid: u8) -> ElmResult {
        match on_uds::list_request(sid) {
            Some(list) if self.elm.obd_on_uds() => {
                self.elm.uds_request(list, DEFAULT_REQUEST_TIMEOUT_MS)
            }
            _ => self.elm.request(service, sid, DEFAULT_REQUEST_TIMEOUT_MS),
        }
    }

    /// Stored (03), pending (07) and permanent (0A) codes of every control
    /// unit that answers, each code once per control unit.
    ///
    /// `Err` when the fault memory could not be read, which is not "no
    /// faults": the adapter is gone, the bus reports an error, or nothing in
    /// the car answers any more, or a part of a long answer got lost twice.
    /// On the K-line a unit without stored codes
    /// may stay silent (SAE J1979), and on CAN an answer gets lost, so silence
    /// only counts as "none stored" when the car says so in 0101.
    pub fn read_faults(&mut self) -> Result<Vec<Fault>, String> {
        let mut cut = false;
        let kind = l("gespeichert", "stored");
        let mut stored = self.read_codes("03", 0x03, kind, &mut cut);
        if self.elm.is_can() && matches!(stored, Err((ElmStatus::NoData, _))) {
            stored = self.read_codes("03", 0x03, kind, &mut cut);
        }
        let silent = stored.is_err();
        let refused = matches!(stored, Err((ElmStatus::Negative, _)));
        let mut all = match stored {
            Ok(codes) => codes,
            Err((ElmStatus::AdapterError | ElmStatus::BusError, message)) => return Err(message),
            Err(_) => Vec::new(),
        };
        let extra = [
            ("07", 0x07, l("sporadisch", "intermittent")),
            ("0A", 0x0A, l("dauerhaft", "permanent")),
        ];
        for (service, sid, kind) in extra {
            let codes = match self.read_codes(service, sid, kind, &mut cut) {
                Ok(codes) => codes,
                Err((ElmStatus::AdapterError, message)) => return Err(message),
                Err(_) => Vec::new(),
            };
            for f in codes {
                let known = all.iter().any(|existing| {
                    existing.code == f.code
                        && existing.failure_type == f.failure_type
                        && existing.ecu_source == f.ecu_source
                });
                if !known {
                    all.push(f);
                }
            }
        }
        if cut {
            return Err(cut_list_error(all.iter().map(|f| f.code.as_str())));
        }
        if silent {
            // A refusal (7F 03) is not silence, and the other two lists say
            // nothing about the stored codes. The number of them in 0101
            // does. Without it only a K-line or J1850 unit that did answer
            // for its other codes may leave this list out.
            let count = if refused { None } else { self.stored_count() };
            let none_stored = match count {
                Some(stored) => stored == 0,
                None => !refused && !self.elm.is_can() && !all.is_empty(),
            };
            if !none_stored {
                if all.is_empty() {
                    self.still_answers()?;
                }
                return Err(stored_codes_unread(&all));
            }
        }
        if all.iter().any(|f| f.emission_class.is_some()) && self.speaks_j1979_2() {
            for f in &mut all {
                f.emission_class = None;
            }
        }
        Ok(all)
    }

    /// How many codes all control units say they have stored (0101), `None`
    /// when none of them says. A unit may answer live values and neither this
    /// nor 03, like the EDC15M of the Opel Omega B 2.2 DTI: its silence says
    /// nothing about its memory.
    fn stored_count(&mut self) -> Option<i32> {
        let units = self.try_status_per_ecu().ok()?;
        (!units.is_empty()).then(|| units.iter().map(|unit| unit.fault_count).sum())
    }

    /// Asked after silence: a car that answers nothing at all has not said
    /// that its memory is empty.
    fn still_answers(&mut self) -> Result<(), String> {
        if self
            .elm
            .request("0100", 0x01, DEFAULT_REQUEST_TIMEOUT_MS)
            .ok()
        {
            return Ok(());
        }
        Err(l(
            "Das Auto antwortet nicht mehr. Ist die Zündung noch an?",
            "The car no longer answers. Is the ignition still on?",
        )
        .to_string())
    }

    /// Only the pending codes (07): what the control units noticed on this
    /// or the last drive, whether or not it lights the lamp. One request, for
    /// a look every now and then while values are read.
    ///
    /// The second part is false when an answer broke off: the codes are right,
    /// but there may be more. `Err` when nothing could be read, which is not
    /// "no codes". Only on the K-line and J1850 a unit without codes may stay
    /// silent; there the car has to answer 0101, the other question about
    /// its codes, to count as empty.
    pub fn read_pending_faults(&mut self) -> Result<(Vec<Fault>, bool), ElmStatus> {
        let mut cut = false;
        match self.read_codes_whole("07", 0x07, l("sporadisch", "intermittent"), &mut cut) {
            Ok((codes, whole)) => Ok((codes, whole && !cut)),
            Err((ElmStatus::NoData, _)) if !self.elm.is_can() => {
                if self.stored_count().is_some() {
                    Ok((Vec::new(), true))
                } else {
                    Err(ElmStatus::NoData)
                }
            }
            Err((status, _)) => Err(status),
        }
    }

    /// Mode 04. On a silent acknowledgement the codes are read back; `Err`
    /// with an empty text if some are still there.
    pub fn clear_faults(&mut self) -> Result<(), String> {
        let result = self.elm.request("04", 0x04, 8000);
        if result.ok() && self.elm.obd_on_uds() {
            return self.uds_codes_are_gone();
        }
        if result.ok() && !result.one_refused {
            return Ok(());
        }
        if result.status == ElmStatus::AdapterError || result.status == ElmStatus::BusError {
            return Err(result.message);
        }
        // Some control units acknowledge silently, and one may refuse (engine
        // running) while another clears: check whether it worked.
        // A memory that cannot be read back is not a cleared one.
        if self.read_faults()?.is_empty() {
            Ok(())
        } else {
            Err(String::new())
        }
    }

    /// Status of the first control unit that answers (normally the engine).
    pub fn read_status(&mut self) -> VehicleStatus {
        self.read_status_per_ecu()
            .into_iter()
            .find(|s| s.valid)
            .unwrap_or_default()
    }

    /// Status of every control unit that answers. Needs headers to tell them
    /// apart; without headers the entries simply have no ecu name.
    pub fn read_status_per_ecu(&mut self) -> Vec<VehicleStatus> {
        self.try_status_per_ecu().unwrap_or_default()
    }

    /// [`Self::read_status_per_ecu`] that says why there is none.
    pub fn try_status_per_ecu(&mut self) -> Result<Vec<VehicleStatus>, String> {
        let mut out = Vec::new();
        let result = self.elm.request("0101", 0x01, DEFAULT_REQUEST_TIMEOUT_MS);
        if !result.ok() {
            return Err(result.message);
        }
        for (i, message) in result.messages.iter().enumerate() {
            let mut status = decode_status(message);
            if !status.valid {
                continue;
            }
            status.ecu_source = source_at(&result, i);
            status.ecu = ecu_display_name(&status.ecu_source);
            out.push(status);
        }
        Ok(out)
    }

    /// The readiness monitors on this drive cycle (PID 41) of the control
    /// unit whose PID 01 `status` is, matched to its monitors. Empty when the
    /// car does not answer PID 41; ask only when `supported_pids` has 0x41,
    /// an unsupported PID costs a timeout on slow lines.
    pub fn read_readiness_this_cycle(&mut self, status: &VehicleStatus) -> Vec<CycleMonitor> {
        let result = self.elm.request("0141", 0x01, DEFAULT_REQUEST_TIMEOUT_MS);
        if !result.ok() {
            return Vec::new();
        }
        // The answer of the same control unit as the status; the first one
        // when the status has no sender (headers off).
        for (i, message) in result.messages.iter().enumerate() {
            if !status.ecu_source.is_empty() && source_at(&result, i) != status.ecu_source {
                continue;
            }
            let found = decode_cycle(message, status.compression_ignition, &status.readiness);
            if !found.is_empty() {
                return found;
            }
        }
        Vec::new()
    }

    /// Supported PIDs 0x01 to 0xE0, merged over all control units.
    ///
    /// Some old cars answer with an empty list and still have values (a
    /// Renault Sandero of 2010 on the K-line). Then these are the usual PIDs
    /// that answer; empty only when the car does not say and none does.
    pub fn supported_pids(&mut self) -> BTreeSet<i32> {
        let mut found = BTreeSet::new();
        let mut listed = false;
        for base in (0x00..=0xC0).step_by(0x20) {
            let result =
                self.elm
                    .request(&format!("01{base:02X}"), 0x01, DEFAULT_REQUEST_TIMEOUT_MS);
            if !result.ok() || result.messages.is_empty() {
                break;
            }
            // Several control units each send their own mask; together they
            // say what the vehicle can answer.
            let mut next = false;
            for message in &result.messages {
                let data = if message.first().map(|&b| i32::from(b)) == Some(base) {
                    &message[1..]
                } else {
                    &message[..]
                };
                if data.len() < 4 {
                    continue;
                }
                let mask = mask_of(data);
                listed = true;
                for i in 0..32 {
                    if mask & (1u32 << (31 - i)) != 0 {
                        found.insert(base + i + 1);
                    }
                }
                if mask & 1 != 0 {
                    next = true;
                }
            }
            if !next {
                break; // next range not supported
            }
        }
        // The range markers themselves are no live values.
        for marker in (0x20..=0xE0).step_by(0x20) {
            found.remove(&marker);
        }
        if listed && found.is_empty() {
            return self.try_usual_pids();
        }
        found
    }

    /// Which of [`USUAL_PIDS`] answer. Tried once per connection: on the
    /// K-line each takes 0.2 to 0.5 s.
    fn try_usual_pids(&mut self) -> BTreeSet<i32> {
        if self.elm.tried_pids().is_empty() {
            let mut answered = Vec::new();
            for (tried, &pid) in USUAL_PIDS.iter().enumerate() {
                // Neither engine speed nor coolant nor road speed: this one
                // has no values, or the ignition is off.
                if tried == 3 && answered.is_empty() {
                    break;
                }
                let result =
                    self.elm
                        .request(&format!("01{pid:02X}"), 0x01, DEFAULT_REQUEST_TIMEOUT_MS);
                match result.status {
                    ElmStatus::Ok | ElmStatus::NoData | ElmStatus::Negative => {}
                    // Cut short or no contact: that says nothing on the car.
                    _ => return BTreeSet::new(),
                }
                let value = |m: &Vec<u8>| m.len() > 1 && i32::from(m[0]) == pid;
                if result.messages.iter().any(value) {
                    answered.push(pid);
                }
            }
            self.elm.set_tried_pids(answered);
        }
        self.elm.tried_pids().iter().copied().collect()
    }

    /// `read_live_all`, optionally keeping the values of every control unit.
    fn read_pid(&mut self, pid: i32, every_ecu: bool) -> Vec<LiveValue> {
        if find_pid(pid).is_none() {
            return Vec::new();
        }
        let result = self.elm.request(&format!("01{pid:02X}"), 0x01, 4000);
        pid_values(pid, &result, every_ecu)
    }

    /// Primary value of a PID (sub 0). If the control unit does not report
    /// the primary value of a multi-value PID, the first value it does report.
    pub fn read_live(&mut self, pid: i32) -> Option<LiveValue> {
        self.read_live_all(pid).into_iter().next()
    }

    /// One value per PID, in the order of `pids`, like [`Obd2::read_live`] for
    /// each. Uses `read_live_batch` underneath, so on CAN it is just as fast.
    pub fn read_live_values(&mut self, pids: &[i32]) -> Vec<LiveValue> {
        // read_live keeps the first value of a PID, which is the primary value
        // whenever the control unit reports it. The same here.
        let all = self.read_live_batch(pids, false);
        pids.iter()
            .filter_map(|&pid| all.iter().find(|v| v.pid == pid).cloned())
            .collect()
    }

    /// All values of one PID the control unit reports, e.g. both coolant
    /// sensors of PID 0x67. Empty if the PID is unknown or not answered.
    pub fn read_live_all(&mut self, pid: i32) -> Vec<LiveValue> {
        self.read_pid(pid, false)
    }

    /// The answer to one group request; `None` if it has to be read PID by
    /// PID instead, otherwise the PIDs the answers left out.
    fn take_group(
        group: &[i32],
        result: &ElmResult,
        every_ecu: bool,
        values: &mut BTreeMap<i32, Vec<LiveValue>>,
    ) -> Option<Vec<i32>> {
        if !result.ok() || result.messages.is_empty() {
            return None;
        }

        // Decode everything first: one answer that does not add up spoils the
        // group, and nothing of it may land in values then.
        let mut found: BTreeMap<i32, Vec<LiveValue>> = BTreeMap::new();
        // Present in an answer, even if no value was usable.
        let mut answered = BTreeSet::new();
        // PIDs whose value so far is nothing but FF: any other answer wins.
        let mut only_ff = BTreeSet::new();
        for i in engine_first(result, every_ecu) {
            let blocks = split_multi_pid_answer(&result.messages[i], group)?;
            for (pid, data) in blocks {
                answered.insert(pid);
                // As in read_live_all: the engine keeps a PID it answers with
                // something usable, else the first other control unit,
                // unless every one is wanted.
                let ff = !every_ecu && says_ff(&data, from_engine(result, i));
                if !every_ecu && found.contains_key(&pid) {
                    if ff || !only_ff.remove(&pid) {
                        continue;
                    }
                    found.remove(&pid);
                }
                if ff {
                    only_ff.insert(pid);
                }
                let Some(spec) = find_pid(pid) else {
                    continue;
                };
                let source = source_at(result, i);
                for reading in decode_pid(spec, &ints(&data)) {
                    found
                        .entry(pid)
                        .or_default()
                        .push(make_value(spec, &reading, &source));
                }
            }
        }
        for (pid, list) in found {
            values.entry(pid).or_default().extend(list);
        }
        Some(
            group
                .iter()
                .copied()
                .filter(|pid| !answered.contains(pid))
                .collect(),
        )
    }

    /// All values of several PIDs, sub-values included: the same as calling
    /// `read_live_all` for each PID, in the order of `pids`, but much faster on
    /// CAN.
    ///
    /// On CAN (ISO 15765-4) SAE J1979 allows up to six mode 01 PIDs in one
    /// request ("010C0D0511"); the answer holds each PID followed by its data
    /// bytes. The PIDs are grouped by six and every group costs one round
    /// trip instead of six. On the K-line and J1850, and for PIDs whose
    /// length varies (see [`batchable_pid`]), every PID is asked on its own.
    ///
    /// If a group gets NO DATA, a refusal or an answer that does not add up,
    /// its PIDs are read one by one and remembered: for the rest of the
    /// session (this Obd2, or until `reset_batch_memory`) they are no longer
    /// put into groups. The same happens to a PID a control unit leaves out
    /// of a group answer.
    ///
    /// Several control units: like `read_live_all`, a PID keeps the values of
    /// the engine (by its address, see `ecu_role`) when it answers it, else
    /// those of the first other control unit that does. With
    /// `every_ecu` the values of every control unit are kept, each with its
    /// ecu/ecu_source (needs headers on to tell them apart).
    ///
    /// An adapter that says nothing at all to the first group, but answers a
    /// single request right after it, gets no groups any more on this
    /// connection ([`Groups`]).
    ///
    /// With the batched commands of an STN chip ([`Elm327::stn_batch`]) the
    /// groups and the single requests go out together in one line, so a
    /// whole round of live values costs one round trip to the adapter.
    pub fn read_live_batch(&mut self, pids: &[i32], every_ecu: bool) -> Vec<LiveValue> {
        // Every PID once, in the order asked; unknown PIDs are dropped like in
        // read_live_all.
        let mut order: Vec<i32> = Vec::new();
        for &pid in pids {
            if find_pid(pid).is_some() && !order.contains(&pid) {
                order.push(pid);
            }
        }

        let mut values: BTreeMap<i32, Vec<LiveValue>> = BTreeMap::new();
        let mut single: Vec<i32> = Vec::new();
        self.live_replied = false;
        let mut silent = false;
        let groups_known = self.elm.groups();
        if self.elm.is_can() && groups_known != Groups::Swallowed {
            let mut grouped: Vec<i32> = Vec::new();
            for &pid in &order {
                if batchable_pid(pid) && !self.batch_refused.contains(&pid) {
                    grouped.push(pid);
                } else {
                    single.push(pid);
                }
            }
            // SAE J1979 on ISO 15765-4
            const MAX_PER_REQUEST: usize = 6;
            let mut groups: Vec<&[i32]> = Vec::new();
            for group in grouped.chunks(MAX_PER_REQUEST) {
                if group.len() == 1 {
                    single.push(group[0]);
                } else {
                    groups.push(group);
                }
            }
            // Batched, the singles known by now ride along with the groups;
            // otherwise they follow the groups as before.
            let mut early: Vec<i32> = Vec::new();
            if self.elm.stn_batch() {
                single.sort_by_key(|pid| order.iter().position(|p| p == pid));
                early = std::mem::take(&mut single);
            }
            let mut commands: Vec<String> = groups.iter().map(|g| pid_command(g)).collect();
            commands.extend(early.iter().map(|&pid| pid_command(&[pid])));
            let results = self.elm.request_many(&commands, 0x01, 4000);
            self.live_replied |= results.iter().any(replied_by_car);
            if results.iter().any(|r| r.status == ElmStatus::AdapterError) {
                // Silence from the adapter says nothing about the PIDs: they
                // stay batched, and the singles of this round would only
                // wait for the same silence (request_many).
                silent = true;
                // Unless the adapter swallows groups: then a single request
                // gets its answer.
                if groups_known == Groups::Unknown
                    && !groups.is_empty()
                    && self.elm.silent()
                    && !self.elm.known_lost()
                {
                    let first = groups[0][0];
                    let alone = self.elm.request(&pid_command(&[first]), 0x01, 4000);
                    if alone.status != ElmStatus::AdapterError {
                        self.elm.set_groups(Groups::Swallowed);
                        silent = false;
                        values.insert(first, pid_values(first, &alone, every_ecu));
                        single.extend(groups.iter().flat_map(|g| g.iter()).skip(1));
                        single.append(&mut early);
                    }
                }
            } else if !groups.is_empty() {
                self.elm.set_groups(Groups::Work);
            }
            for (group, result) in groups.iter().zip(&results) {
                if result.status == ElmStatus::AdapterError {
                    continue;
                }
                let missing = Self::take_group(group, result, every_ecu, &mut values)
                    .unwrap_or_else(|| group.to_vec());
                // Left out or spoilt: from now on these are asked one by one.
                // That also catches control units that only answer the first
                // PID of a combined request.
                for pid in missing {
                    self.batch_refused.insert(pid);
                    single.push(pid);
                }
            }
            for (&pid, result) in early.iter().zip(results.iter().skip(groups.len())) {
                values
                    .entry(pid)
                    .or_default()
                    .extend(pid_values(pid, result, every_ecu));
            }
            // Single requests go out in the order asked, which keeps a log of
            // the traffic easy to follow.
            single.sort_by_key(|pid| order.iter().position(|p| p == pid));
        } else {
            single = order.clone();
        }

        if silent {
            single.clear();
        }
        let commands: Vec<String> = single.iter().map(|&pid| pid_command(&[pid])).collect();
        let results = self.elm.request_many(&commands, 0x01, 4000);
        self.live_replied |= results.iter().any(replied_by_car);
        for (&pid, result) in single.iter().zip(&results) {
            values
                .entry(pid)
                .or_default()
                .extend(pid_values(pid, result, every_ecu));
        }

        // Every PID is once in `order`, so the values move out instead of
        // being copied.
        let mut out = Vec::new();
        for pid in &order {
            if let Some(list) = values.remove(pid) {
                out.extend(list);
            }
        }
        out
    }

    /// PIDs that are read one by one for the rest of the session because a
    /// group request with them failed.
    pub fn batch_refused_pids(&self) -> &BTreeSet<i32> {
        &self.batch_refused
    }

    /// The batch memory, handed back for the next `with_batch_memory`.
    pub fn into_batch_memory(self) -> BTreeSet<i32> {
        self.batch_refused
    }

    pub fn reset_batch_memory(&mut self) {
        self.batch_refused.clear();
    }

    pub fn read_vin(&mut self) -> String {
        if self.elm.listen_only() {
            // Tesla sends the VIN in three parts on 0x405 (multiplexer 0x10,
            // 0x11, 0x12 in the first byte, seven characters each after it).
            let mut parts: [String; 3] = Default::default();
            for f in self.elm.capture_frames(0x405, 1500, 60) {
                if f.len() < 2 || f[0] < 0x10 || f[0] > 0x12 {
                    continue;
                }
                parts[usize::from(f[0] - 0x10)] = f[1..]
                    .iter()
                    .filter(|&&b| (0x20..0x7F).contains(&b))
                    .map(|&b| b as char)
                    .collect();
            }
            let compact: String = parts
                .concat()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect();
            return if compact.len() >= 17 {
                compact[compact.len() - 17..].to_string()
            } else {
                String::new()
            };
        }
        let result = self.elm.request("0902", 0x09, 8000);
        if !result.ok() {
            return String::new();
        }
        let mut text = String::new();
        for (_, messages) in group_by_source(&result) {
            text = info_text(&info_payload(&messages));
            if text.len() >= 17 {
                break;
            }
        }
        // Some control units put zero bytes or spaces in front; the VIN is the
        // last 17 characters.
        let compact: String = text.chars().filter(|&c| c != ' ').collect();
        if compact.len() >= 17 {
            return compact[compact.len() - 17..].to_string();
        }
        compact
    }

    /// Frame 0 only, primary values of a fixed set of PIDs, and the code that
    /// stored the frame (empty if none). Kept for older callers;
    /// `read_freeze_frames` gives every frame with all values.
    pub fn read_freeze_frame(&mut self) -> (Vec<LiveValue>, String) {
        let mut trigger_code = String::new();
        let trigger = self.elm.request("0202", 0x02, DEFAULT_REQUEST_TIMEOUT_MS);
        if trigger.ok()
            && let Some(msg) = trigger.messages.first()
            && msg.len() >= 4
        {
            trigger_code = decode_dtc(i32::from(msg[2]), i32::from(msg[3]));
        }

        let mut rows = Vec::new();
        for pid in [0x0C, 0x0D, 0x05, 0x04, 0x11, 0x0F, 0x10, 0x0B, 0x03] {
            let Some(spec) = find_pid(pid) else {
                continue;
            };
            let result = self.elm.request(&format!("02{pid:02X}00"), 0x02, 4000);
            if !result.ok() || result.messages.is_empty() {
                continue;
            }
            let mut data: &[u8] = &result.messages[0];
            // Mode 02 answers with PID and frame number in front of the data.
            if data.len() >= 2 && i32::from(data[0]) == pid {
                data = &data[2..];
            }
            let readings = decode_pid(spec, &ints(data));
            let Some(first) = readings.first() else {
                continue;
            };
            if first.spec.sub != 0 {
                continue;
            }
            rows.push(make_value(spec, first, &source_at(&result, 0)));
        }
        (rows, trigger_code)
    }

    /// Freeze frame PIDs a control unit lists as supported for one frame.
    fn freeze_frame_pids(&mut self, frame: i32) -> Vec<i32> {
        // The same masks as for mode 01, but with the frame number after the
        // PID: request "0200 01" for frame 1, answer "42 00 01 BE 1F ...".
        let mut found = BTreeSet::new();
        for base in (0x00..=0xC0).step_by(0x20) {
            let command = format!("02{:02X}{:02X}", base, frame & 0xFF);
            let result = self.elm.request(&command, 0x02, 4000);
            if !result.ok() {
                break;
            }
            let mut next = false;
            for msg in &result.messages {
                if msg.len() < 6 || i32::from(msg[0]) != base || i32::from(msg[1]) != frame {
                    continue;
                }
                let mask = mask_of(&msg[2..]);
                for i in 0..32 {
                    if mask & (1u32 << (31 - i)) != 0 {
                        found.insert(base + i + 1);
                    }
                }
                if mask & 1 != 0 {
                    next = true;
                }
            }
            if !next {
                break;
            }
        }
        // PID 02 is the fault code itself, the markers are no values.
        let pids: Vec<i32> = found
            .into_iter()
            .filter(|&pid| pid != 0x02 && pid % 0x20 != 0 && find_pid(pid).is_some())
            .collect();
        if pids.is_empty() {
            return vec![
                0x03, 0x04, 0x05, 0x06, 0x07, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11,
            ];
        }
        pids
    }

    /// Freeze frames 0 to `max_frames - 1` ([`DEFAULT_FREEZE_FRAMES`] is the
    /// usual). Stops at the first frame that reports no fault code (00 00) or
    /// gets no answer. The values of each frame are the PIDs the control unit
    /// lists as supported for it; if it does not list them, a fixed set of
    /// the usual ones.
    ///
    /// `Err` when the adapter or the bus failed before the first frame, or the
    /// car no longer answers anything: that is not "no freeze frame stored".
    pub fn read_freeze_frames(&mut self, max_frames: usize) -> Result<Vec<FreezeFrame>, String> {
        if self.elm.obd_on_uds() {
            return self.uds_freeze_frames(max_frames);
        }
        let mut out = Vec::new();
        let mut frame: i32 = 0;
        while (frame as usize) < max_frames && frame <= 0xFF {
            // PID 02 of the frame: which fault stored it. 00 00 means the frame
            // is empty, and so are all after it.
            let trigger = self.elm.request(&format!("0202{frame:02X}"), 0x02, 4000);
            if !trigger.ok() {
                let failed = matches!(
                    trigger.status,
                    ElmStatus::AdapterError | ElmStatus::BusError
                );
                if failed && out.is_empty() {
                    return Err(trigger.message);
                }
                if out.is_empty() {
                    self.still_answers()?;
                }
                break;
            }

            let mut found: Vec<FreezeFrame> = Vec::new();
            for (i, msg) in trigger.messages.iter().enumerate() {
                // A control unit that ignores the frame number would hand out
                // frame 0 again and again; only an answer for this frame counts.
                if msg.len() < 4 || msg[0] != 0x02 || i32::from(msg[1]) != frame {
                    continue;
                }
                let code = decode_dtc(i32::from(msg[2]), i32::from(msg[3]));
                if code.is_empty() {
                    continue;
                }
                let source = source_at(&trigger, i);
                found.push(FreezeFrame {
                    frame,
                    dtc: code,
                    failure_type: 0,
                    ecu: ecu_display_name(&source),
                    ecu_source: source,
                    values: Vec::new(),
                });
            }
            if found.is_empty() {
                break;
            }

            let mut filled: Vec<BTreeSet<i32>> = vec![BTreeSet::new(); found.len()];
            for pid in self.freeze_frame_pids(frame) {
                let Some(spec) = find_pid(pid) else {
                    continue;
                };
                let command = format!("02{pid:02X}{frame:02X}");
                let result = self.elm.request(&command, 0x02, 4000);
                if !result.ok() {
                    continue;
                }
                for (i, message) in result.messages.iter().enumerate() {
                    // Mode 02 answers with PID and frame number in front of the
                    // data.
                    if message.len() < 3
                        || i32::from(message[0]) != pid
                        || i32::from(message[1]) != frame
                    {
                        continue;
                    }
                    let data = ints(&message[2..]);
                    // The frame of the control unit that sent it. Without
                    // headers every source is empty and the answers go in order.
                    let source = source_at(&result, i);
                    for (k, f) in found.iter_mut().enumerate() {
                        if f.ecu_source != source || filled[k].contains(&pid) {
                            continue;
                        }
                        filled[k].insert(pid);
                        for reading in decode_pid(spec, &data) {
                            f.values.push(make_value(spec, &reading, &source));
                        }
                        break;
                    }
                }
            }
            out.extend(found);
            frame += 1;
        }
        Ok(out)
    }

    /// Mode 09: VIN, calibration ID, checksum, control unit name. Anything
    /// missing stays empty.
    pub fn read_identity(&mut self) -> VehicleIdentity {
        let mut identity = VehicleIdentity {
            vin: self.read_vin(),
            ..VehicleIdentity::default()
        };

        // Several control units may report the same number; it is listed once.
        let join = |parts: &[String]| {
            let mut out = String::new();
            for (i, part) in parts.iter().enumerate() {
                if parts[..i].contains(part) {
                    continue;
                }
                if !out.is_empty() {
                    out.push_str(", ");
                }
                out.push_str(part);
            }
            out
        };

        let mut cal_ids: Vec<String> = Vec::new();
        let mut cvns: Vec<String> = Vec::new();
        let cal = self.elm.request("0904", 0x09, 6000);
        if cal.ok() {
            for (_, messages) in group_by_source(&cal) {
                cal_ids.extend(info_calibration_ids(&info_payload(&messages)));
            }
        }
        let cvn = self.elm.request("0906", 0x09, 6000);
        if cvn.ok() {
            for (_, messages) in group_by_source(&cvn) {
                cvns.extend(info_cvns(&info_payload(&messages)));
            }
        }
        let name = self.elm.request("090A", 0x09, 6000);
        if name.ok()
            && let Some((_, messages)) = group_by_source(&name).first()
        {
            identity.ecu_name = ecu_name(&info_payload(messages));
        }
        identity.calibration_id = join(&cal_ids);
        identity.calibration_verification = join(&cvns);
        identity
    }

    /// Mode 09 in full, per control unit: name, calibration IDs, CVNs,
    /// in-use performance counters, engine serial number.
    pub fn read_ecu_info(&mut self) -> Vec<EcuInfo> {
        let mut ecus: Vec<EcuInfo> = Vec::new();
        let entry = |ecus: &mut Vec<EcuInfo>, source: &str| -> usize {
            if let Some(i) = ecus.iter().position(|e| e.ecu_source == source) {
                return i;
            }
            ecus.push(EcuInfo {
                ecu_source: source.to_string(),
                ecu: ecu_display_name(source),
                ..EcuInfo::default()
            });
            ecus.len() - 1
        };

        for info_type in [0x02, 0x0A, 0x04, 0x06, 0x08, 0x0B, 0x0D] {
            let result = self.elm.request(&format!("09{info_type:02X}"), 0x09, 6000);
            if !result.ok() {
                continue;
            }
            for (source, messages) in group_by_source(&result) {
                // On CAN without headers every message may come from another
                // control unit, so each is decoded on its own.
                let parts: Vec<Vec<Vec<u8>>> = if self.elm.is_can() {
                    messages.iter().map(|m| vec![m.clone()]).collect()
                } else {
                    vec![messages]
                };
                let index = entry(&mut ecus, &source);
                let e = &mut ecus[index];
                for part in &parts {
                    let payload = info_payload(part);
                    match info_type {
                        0x02 => {
                            let vin = info_text(&payload);
                            e.vin = if vin.len() > 17 {
                                vin[vin.len() - 17..].to_string()
                            } else {
                                vin
                            };
                        }
                        0x0A => e.name = ecu_name(&payload),
                        0x04 => e.calibration_ids.extend(info_calibration_ids(&payload)),
                        0x06 => e.cvns.extend(info_cvns(&payload)),
                        0x08 | 0x0B => {
                            let perf = info_in_use_performance(info_type, &payload);
                            if perf.valid {
                                e.in_use = perf;
                            }
                        }
                        0x0D => e.esn = info_text(&payload),
                        _ => {}
                    }
                }
            }
        }
        if self.elm.obd_on_uds() {
            for (source, monitors) in self.uds_test_counters() {
                let index = entry(&mut ecus, &source);
                ecus[index].in_use.valid = true;
                ecus[index].in_use.monitors.extend(monitors);
            }
        }
        ecus
    }

    /// Mode 06: on-board component monitoring with value and limits.
    ///
    /// On CAN the request names a monitor (OBDMID); the answer holds all its
    /// tests, nine bytes each: OBDMID, TID, unit and scaling ID, value, lower
    /// limit, upper limit (two bytes each). Which monitors exist is asked
    /// first with the IDs 0x00, 0x20, 0x40 ... like the supported PIDs.
    /// The K-line does not have that; there each test is queried individually
    /// and the response has no unit byte. Both are covered here.
    ///
    /// `Err` with a plain explanation when there are no results.
    pub fn read_monitor_results(&mut self) -> Result<Vec<MonitorResult>, String> {
        let mut out: Vec<MonitorResult> = Vec::new();

        if self.elm.is_can() || self.elm.protocol_id() == '0' {
            let mut monitors = BTreeSet::new();
            for base in (0x00..=0xE0).step_by(0x20) {
                let block = self.elm.request(&format!("06{base:02X}"), 0x06, 6000);
                if !block.ok() {
                    break;
                }
                let mut next = false;
                for msg in &block.messages {
                    if msg.len() < 5 || i32::from(msg[0]) != base {
                        continue;
                    }
                    let mask = mask_of(&msg[1..]);
                    for i in 0..31 {
                        if mask & (1u32 << (31 - i)) != 0 {
                            monitors.insert(base + i + 1);
                        }
                    }
                    if mask & 1 != 0 {
                        next = true;
                    }
                }
                if !next {
                    break;
                }
            }

            for &mid in &monitors {
                let result = self.elm.request(&format!("06{mid:02X}"), 0x06, 6000);
                if !result.ok() {
                    continue;
                }
                for (m, msg) in result.messages.iter().enumerate() {
                    let word = |at: usize| (i32::from(msg[at]) << 8) | i32::from(msg[at + 1]);
                    let mut i = 0;
                    while i + 8 < msg.len() {
                        let unit_and_scaling = i32::from(msg[i + 2]);
                        let (value, unit) = monitor_scale(unit_and_scaling, word(i + 3));
                        let (minimum, _) = monitor_scale(unit_and_scaling, word(i + 5));
                        let (maximum, _) = monitor_scale(unit_and_scaling, word(i + 7));
                        let component_id = i32::from(msg[i]);
                        let test_id = i32::from(msg[i + 1]);
                        let source = source_at(&result, m);
                        out.push(MonitorResult {
                            can: true,
                            component_id,
                            test_id,
                            unit_and_scaling,
                            value,
                            unit: unit.to_string(),
                            minimum,
                            maximum,
                            has_minimum: true,
                            has_maximum: true,
                            name: monitor_test_name_can(component_id, test_id),
                            component: monitor_component_name(component_id),
                            passed: value >= minimum && value <= maximum,
                            ecu: ecu_display_name(&source),
                            ecu_source: source,
                        });
                        i += 9;
                    }
                }
            }
            // Once the control unit has listed its monitors, the K-line route
            // below must not run: its requests would be read in the wrong
            // layout.
            if !monitors.is_empty() {
                if out.is_empty() {
                    return Err(l(
                        "Das Steuergerät nennt Überwachungen, liefert aber noch keine Ergebnisse. Nach dem Löschen der Fehler braucht es erst einige Fahrten.",
                        "The control unit lists monitors but has no results yet. After clearing the codes it needs a few trips first.",
                    )
                    .to_string());
                }
                return Ok(out);
            }
        }

        // The route for vehicles without CAN: go through the tests one by one.
        for test_id in 0x01..=0x40 {
            let result = self.elm.request(&format!("06{test_id:02X}"), 0x06, 2500);
            if !result.ok() {
                continue;
            }
            for (m, msg) in result.messages.iter().enumerate() {
                // Layout without the service byte: test, limit type and
                // component, value (2), limit (2). There is one limit, and
                // the top bit of the second byte says which: 0 the largest
                // value allowed, 1 the smallest. Tests, components and the
                // scaling belong to the maker, so the numbers stay raw.
                if msg.len() < 6 || i32::from(msg[0]) != test_id {
                    continue;
                }
                let word = |at: usize| (i32::from(msg[at]) << 8) | i32::from(msg[at + 1]);
                let mut r = MonitorResult {
                    test_id,
                    component_id: i32::from(msg[1] & 0x7F),
                    value: f64::from(word(2)),
                    name: monitor_test_name(test_id),
                    ..MonitorResult::default()
                };
                let limit = f64::from(word(4));
                if msg[1] & 0x80 == 0 {
                    r.maximum = limit;
                    r.has_maximum = true;
                } else {
                    r.minimum = limit;
                    r.has_minimum = true;
                }
                r.component = unnamed_component(r.component_id);
                r.passed = (!r.has_minimum || r.value >= r.minimum)
                    && (!r.has_maximum || r.value <= r.maximum);
                r.ecu_source = source_at(&result, m);
                r.ecu = ecu_display_name(&r.ecu_source);
                out.push(r);
            }
        }

        if out.is_empty() {
            return Err(l(
                "Das Steuergerät liefert keine Bauteilüberwachung. Bei Fahrzeugen vor etwa 2003 ist das normal.",
                "The control unit provides no component monitoring results. This is normal for vehicles from before about 2003.",
            )
            .to_string());
        }
        Ok(out)
    }

    /// Mode 05, the oxygen sensor test. Only exists without CAN, i.e. exactly
    /// on the older vehicles. `Err` with a plain explanation when there are
    /// no results.
    pub fn read_oxygen_sensor_tests(&mut self) -> Result<Vec<OxygenSensorTest>, String> {
        let mut out = Vec::new();

        for test_id in 0x01..=0x0A {
            for sensor in 1..=4 {
                let command = format!("05{test_id:02X}{sensor:02X}");
                let result = self.elm.request(&command, 0x05, 2500);
                if !result.ok() || result.messages.is_empty() {
                    continue;
                }

                // Layout without the service byte (SAE J1979): test ID, sensor,
                // value, then optionally lower and upper limit, one byte each.
                let msg = &result.messages[0];
                if msg.len() < 3 {
                    continue;
                }
                let (value, unit) = oxygen_scale(test_id, i32::from(msg[2]));
                out.push(OxygenSensorTest {
                    test_id,
                    sensor,
                    name: oxygen_test_name(test_id),
                    value,
                    unit: unit.to_string(),
                });
            }
        }

        if out.is_empty() {
            return Err(l(
                "Das Steuergerät liefert keine Lambdasondenprüfung. Bei Fahrzeugen mit CAN ist dieser Dienst abgeschafft, die Werte stecken dort in der Bauteilüberwachung.",
                "The control unit provides no oxygen sensor test results. Vehicles with CAN no longer have this service; the values are part of component monitoring there.",
            )
            .to_string());
        }
        Ok(out)
    }
}

/// The car replied to a live request: with data, or by refusing it (7F).
fn replied_by_car(result: &ElmResult) -> bool {
    matches!(result.status, ElmStatus::Ok | ElmStatus::Negative) || result.one_refused
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str) -> ReadinessItem {
        ReadinessItem {
            name: name.to_string(),
            ready: false,
        }
    }

    #[test]
    fn pid41_keeps_the_order_and_the_monitors_of_pid01() {
        let b = monitors_b();
        let c = monitors_c();
        // Misfire and components of byte B, catalyst and EVAP of byte C, in
        // the order PID 01 gave them.
        let supported = [
            item(c[2].name),
            item(b[0].name),
            item(c[0].name),
            item(b[2].name),
        ];
        // Byte B: misfire and components enabled, components not complete.
        // Byte C: catalyst enabled, EVAP not. Byte D: catalyst not complete.
        let got = decode_cycle(&[0x41, 0x00, 0x45, 0x01, 0x01], false, &supported);
        let names: Vec<&str> = got.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, [c[2].name, b[0].name, c[0].name, b[2].name]);
        assert!(!got[0].enabled && !got[0].complete);
        assert!(got[1].enabled && got[1].complete);
        assert!(got[2].enabled && !got[2].complete);
        assert!(got[3].enabled && !got[3].complete);
    }

    #[test]
    fn pid41_uses_the_engine_type_of_pid01() {
        let diesel = monitors_c_diesel();
        // Byte C bit 6: particulate filter on a diesel, oxygen sensor heater
        // on a petrol engine.
        let got = decode_cycle(&[0x00, 0x00, 0x40, 0x40], true, &[]);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, diesel[4].name);
        assert!(got[0].enabled && !got[0].complete);
    }

    #[test]
    fn a_short_pid41_answer_gives_nothing() {
        assert!(decode_cycle(&[0x41, 0x00, 0x07], false, &[]).is_empty());
        assert!(decode_cycle(&[], false, &[]).is_empty());
    }
}
