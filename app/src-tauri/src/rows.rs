// What the backend hands to the interface, the structs of Session.h with
// camelCase names (app/src/api/types.ts mirrors them).
use caruspex_protocols::LifetimeValues;
use caruspex_protocols::lifetime::LAYOUT_CONFIRMED;
use serde::{Deserialize, Serialize};

/// The way a connection went: what the "connected" event reports, the
/// garage keeps per VIN and the next connect tries first.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectRoute {
    /// "serial", "tcp", "ble", "can", "enet", "kkl"; "demo" and "replay" are only
    /// reported, never remembered.
    #[serde(default)]
    pub kind: String,
    /// Port, "host:port", Bluetooth id, CAN spec with "@bitrate", ENET host.
    #[serde(default)]
    pub device: String,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub baud: u32,
    /// The protocol number the adapter answered on ("6"), empty if unknown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub protocol: String,
    /// Bluetooth: the shown name and 1 LE, 2 classic, 3 both.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub kinds: i32,
    /// Only in the garage: the adapter and when it last worked.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub adapter: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub when: String,
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}
fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

/// The protocol order with the remembered protocol first; an order that
/// does not contain it stays as it is, so a choice of the user wins.
pub(crate) fn prefer_protocol(order: &str, protocol: &str) -> String {
    let mut chars = protocol.chars();
    match (chars.next(), chars.next()) {
        (Some(first), None) if order.contains(first) => std::iter::once(first)
            .chain(order.chars().filter(|&c| c != first))
            .collect(),
        _ => order.to_string(),
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FaultRow {
    pub code: String,
    pub kind: String,
    pub text: String,
    pub throttle_related: bool,
    pub stored: bool,
    /// A permanent code (service 0A): only the car itself clears it.
    pub permanent: bool,
    pub ecu: String,
    /// "P2002-64", only with a failure type, or "01542-008" of a VAG unit.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub full_code: String,
    /// The failure type in words.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub failure_text: String,
    /// "B1" and what it means, only from WWH-OBD.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub emission_class: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub emission_text: String,
}

/// The payload of the `live_values` event, `{ "rows": [...] }`, serialized
/// straight from the rows.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct LiveEvent<'a> {
    pub rows: &'a [LiveRow],
}

/// The payload of the `log_lines` event.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LogLines {
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LiveRow {
    pub pid: i32,
    pub name: String,
    pub unit: String,
    pub text: String,
    pub value: f64,
    pub warn: bool,
    pub time: f64,
    pub display_min: f64,
    pub display_max: f64,
    /// Read with the control unit in the extended diagnostic session. Left
    /// out of the JSON when false, so ordinary rows stay as small as before.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub session: bool,
    /// Why the value is missing (with text "unavailable" or "no value"),
    /// else empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// The value before a calibration curve, the same value the calibration
    /// collector receives as `raw_value`: after the PID's own formula and
    /// chain, before the curve. Absent when it equals `value`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncalibrated: Option<f64>,
    /// The top of the fuel-level trusted range, put through the same
    /// calibration curve and chain stages as `value`, in the unit of
    /// `value`. Only on the fuel-level row, and absent when there is no
    /// trusted range or it cannot be worked out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trusted_top: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FreezeFrameRow {
    pub frame: i32,
    pub dtc: String,
    /// See [`FaultRow::full_code`].
    #[serde(skip_serializing_if = "String::is_empty")]
    pub full_code: String,
    pub ecu: String,
    pub values: Vec<LiveRow>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UdsDtcRow {
    pub code: String,
    /// "B1234-13", empty when there is no failure type.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub full_code: String,
    pub failure_text: String,
    pub text: String,
    pub test_failed: bool,
    pub pending: bool,
    pub confirmed: bool,
    pub warning_lamp: bool,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UdsEcuRow {
    pub request: u32,
    pub response: u32,
    pub extended29: bool,
    pub kind: i32,
    pub name: String,
    pub present: bool,
    pub dtcs_read: bool,
    pub part_number: String,
    pub software_version: String,
    pub hardware_version: String,
    pub system_name: String,
    pub serial: String,
    pub dtcs: Vec<UdsDtcRow>,
    pub note: String,
    /// The CAN the unit answered on: "hs" (the CAN of the OBD socket), "ms"
    /// (Ford MS-CAN) or "sw" (GM single wire CAN), for the bus lines of the
    /// X-ray view. Older VAG units say "tp20" or "kline", whatever adapter
    /// or cable is on that line.
    pub bus: String,
    /// The key of `functions::Way`; empty when the unit was only heard.
    pub way: &'static str,
    /// The rate the unit talks at on the K-line.
    #[serde(skip_serializing_if = "is_zero")]
    pub baud: u32,
}

pub(crate) fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// A control unit an earlier search found in this car (state/scans.ts).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KnownUnit {
    pub request: u32,
    pub response: u32,
    pub bus: String,
    pub baud: u32,
}

/// What the search over all control units is started with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UdsScan {
    /// The address list, "" for all usual addresses, [`AUTO_FAMILY`] for the
    /// list of the brand the car turns out to be.
    pub family: String,
    /// What earlier searches found in this car.
    pub known: Vec<KnownUnit>,
    /// Asks every address, whatever is known.
    pub full: bool,
}

pub(crate) const AUTO_FAMILY: &str = "auto";

impl From<&str> for UdsScan {
    fn from(family: &str) -> Self {
        Self {
            family: family.to_string(),
            ..Self::default()
        }
    }
}

/// A control unit a scan did not ask because that can set off the alarm.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeftOutRow {
    pub request: u32,
    pub response: u32,
    pub kind: i32,
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CustomRow {
    pub key: i32,
    pub name: String,
    pub short_name: String,
    pub unit: String,
    pub pack: String,
    pub source: String,
    pub request: String,
    pub header: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub short_name_en: String,
    /// Asks a control unit that can set off the alarm of this car: never read
    /// unless the user picks the value.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub alarm: bool,
    /// An OBDb value that one of our own packs for this car has as well: not
    /// offered a second time.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub twin: bool,
    /// The scale the file gives an imported value; absent without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 2]>,
    /// Its equation goes on from reading to reading (a total, a mean).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub over_time: bool,
    /// What in its equation fits several different values.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unclear: Vec<UnclearRow>,
}

/// A reference such as [221011] that fits several values.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnclearRow {
    pub reference: String,
    /// The name of the value that is read.
    pub used: String,
    pub others: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HealthFindingRow {
    /// The stable rule id ("fuel_trim_bank1"), for "Was soll ich jetzt tun?".
    pub id: String,
    pub level: i32,
    pub area: String,
    pub title: String,
    pub explanation: String,
    pub advice: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MonitorGuideRow {
    pub name: String,
    pub complete: bool,
    pub explanation: String,
    pub drive_pattern: String,
    pub typical_time: String,
    pub cold_start: bool,
}

/// One readiness monitor on the current drive (PID 41), by the name of its
/// PID 01 entry.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CycleMonitorRow {
    pub name: String,
    pub enabled: bool,
    pub complete: bool,
}

/// The self test that judges a cleared code.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RepairTestRow {
    pub code: String,
    pub test: String,
    pub complete: bool,
}

/// What the car counted since its fault memory was cleared, and the self
/// tests of the cleared codes. None where the car does not say.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RepairCheckRow {
    pub distance_km: Option<f64>,
    pub warm_ups: Option<f64>,
    pub tests: Vec<RepairTestRow>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdapterCheckRow {
    pub command: String,
    pub version: String,
    pub supported: bool,
    pub purpose: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdapterRow {
    pub reachable: bool,
    pub version: String,
    pub description: String,
    pub is_stn: bool,
    pub stn_id: String,
    pub voltage: f64,
    pub has_voltage: bool,
    pub round_trip_ms: f64,
    pub round_trip_with_hint_ms: f64,
    pub behaves_like: String,
    pub accepts_unknown: bool,
    pub verdict: String,
    pub facts: Vec<String>,
    pub speed_tips: Vec<String>,
    pub checks: Vec<AdapterCheckRow>,
}

/// The middle of one value while the engine idled warm.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub(crate) struct UsualRow {
    pub pid: i32,
    pub name: String,
    pub unit: String,
    pub value: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HealthRow {
    /// -1 when not a single check could be made, the grade as well.
    pub score: i32,
    pub grade: i32,
    pub summary: String,
    pub findings: Vec<HealthFindingRow>,
    pub not_checked: Vec<String>,
    pub monitors: Vec<MonitorGuideRow>,
    pub checks_run: i32,
    pub diesel: bool,
    /// The warm engine at idle, for what is usual for this car; empty
    /// without one.
    pub usual: Vec<UsualRow>,
    /// The check ran on a truck over SAE J1939.
    pub truck: bool,
    /// 12 or 24 on a truck, from its battery voltage; 0 if unknown.
    pub system_volts: i32,
}

impl Default for HealthRow {
    fn default() -> Self {
        Self {
            score: -1,
            grade: -1,
            summary: String::new(),
            findings: Vec::new(),
            not_checked: Vec::new(),
            monitors: Vec::new(),
            checks_run: 0,
            diesel: false,
            usual: Vec::new(),
            truck: false,
            system_volts: 0,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EcuScanRow {
    pub address: i32,
    /// The key of `functions::Way`; empty when the unit did not answer.
    pub way: &'static str,
    pub name: String,
    pub present: bool,
    pub identification: String,
    pub faults: Vec<FaultRow>,
    /// False when the unit did not hand out its fault memory: no entries
    /// then does not mean no faults.
    pub faults_read: bool,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MonitorRow {
    /// Component and test number, "21:80"; with the unit behind it when two
    /// control units report the same test. The garage follows a test by it.
    pub id: String,
    pub name: String,
    pub component: String,
    pub value: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub unit: String,
    pub has_minimum: bool,
    pub has_maximum: bool,
    pub passed: bool,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OxygenRow {
    pub name: String,
    pub sensor: i32,
    pub value: f64,
    pub unit: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatusRow {
    pub valid: bool,
    pub mil: bool,
    pub fault_count: i32,
    pub monitor_names: Vec<String>,
    pub monitor_ready: Vec<bool>,
    /// The engine tells that it ignites by compression.
    pub diesel: bool,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BleDeviceRow {
    pub id: String,
    pub name: String,
    pub score: i32,
    pub kinds: i32,
    /// Signal strength in dBm, 0 when unknown (paired classic devices).
    pub rssi: i32,
    /// The known adapter profile the device advertised ("FFF0", "18F0"),
    /// empty if none.
    pub profile: String,
    /// Has to be paired first: Android asks for the PIN when it connects.
    pub unpaired: bool,
}

impl From<&caruspex_link::bluetooth::BleDevice> for BleDeviceRow {
    fn from(d: &caruspex_link::bluetooth::BleDevice) -> Self {
        Self {
            id: d.id.clone(),
            name: d.name.clone(),
            score: d.score,
            kinds: caruspex_link::bluetooth::bluetooth_kinds(d),
            rssi: d.rssi,
            profile: d.profile.clone(),
            unpaired: false,
        }
    }
}

/// One finding of the used car check.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsedCarItemRow {
    pub id: String,
    /// "identity", "mileage", "clearing", "readiness", "faults", "health", "battery".
    pub section: String,
    /// 0 good .. 3 critical.
    pub level: i32,
    pub title: String,
    pub explanation: String,
    /// What to ask the seller, empty if nothing.
    pub ask: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsedCarMileageRow {
    pub source: String,
    pub km: f64,
}

/// What the car has counted since it was new. Numbers are -1 where the car
/// said nothing.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LifetimeRow {
    /// Whether the layout of distance and fuel was seen on enough cars.
    pub confirmed: bool,
    pub distance_km: f64,
    pub fuel_litres: f64,
    /// l/100 km.
    pub consumption: f64,
    /// At most 50 hours of driving, or since the faults were cleared.
    pub recent_distance_km: f64,
    pub recent_consumption: f64,
    pub engine_hours: f64,
    /// km per hour with the engine running.
    pub average_speed: f64,
}

impl LifetimeRow {
    /// `None` for a car that gives out no such value.
    pub(crate) fn of(v: &LifetimeValues) -> Option<Self> {
        let number = |value: Option<f64>| value.unwrap_or(-1.0);
        v.has_values().then(|| Self {
            confirmed: LAYOUT_CONFIRMED,
            distance_km: number(v.distance_km.lifetime),
            fuel_litres: number(v.fuel_litres.lifetime),
            consumption: number(v.consumption()),
            recent_distance_km: number(v.distance_km.recent),
            recent_consumption: number(v.recent_consumption()),
            engine_hours: number(v.engine_hours),
            average_speed: number(v.average_speed()),
        })
    }
}

/// The result of the used car check. Numbers are -1 where the car said
/// nothing.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsedCarRow {
    /// 0 green, 1 yellow, 2 red.
    pub light: i32,
    pub headline: String,
    pub summary: String,
    pub vin: String,
    pub papers_vin: String,
    pub vehicle: String,
    pub model_year: i32,
    pub mileage: Vec<UsedCarMileageRow>,
    pub lifetime: Option<LifetimeRow>,
    pub distance_since_clear_km: f64,
    pub minutes_since_clear: f64,
    pub warm_ups: f64,
    pub readiness_complete: i32,
    pub readiness_total: i32,
    pub stored_faults: i32,
    pub pending_faults: i32,
    pub permanent_faults: i32,
    pub health_score: i32,
    pub electric: bool,
    pub battery_pack: String,
    pub battery_soh: f64,
    pub battery_soc: f64,
    pub items: Vec<UsedCarItemRow>,
    pub questions: Vec<String>,
    pub not_checked: Vec<String>,
    /// The numbers of a used truck check; `None` for a car.
    pub truck: Option<TruckUsedFactsRow>,
}

/// The key numbers of a used truck check. -1 where the truck said nothing.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TruckUsedFactsRow {
    pub engine_hours: f64,
    /// Share of the engine hours at idle, %.
    pub idle_share: f64,
    /// km per engine hour.
    pub average_speed: f64,
    /// l/100 km over the whole life.
    pub fuel_per_100km: f64,
    pub active_faults: i32,
    pub previous_faults: i32,
    /// How many units keep a VIN, and whether they all agree.
    pub vin_sources: i32,
    pub vins_agree: bool,
    pub units: i32,
}

impl Default for UsedCarRow {
    fn default() -> Self {
        Self {
            light: 0,
            headline: String::new(),
            summary: String::new(),
            vin: String::new(),
            papers_vin: String::new(),
            vehicle: String::new(),
            model_year: 0,
            mileage: Vec::new(),
            lifetime: None,
            distance_since_clear_km: -1.0,
            minutes_since_clear: -1.0,
            warm_ups: -1.0,
            readiness_complete: -1,
            readiness_total: -1,
            stored_faults: -1,
            pending_faults: -1,
            permanent_faults: -1,
            health_score: -1,
            electric: false,
            battery_pack: String::new(),
            battery_soh: -1.0,
            battery_soc: -1.0,
            items: Vec::new(),
            questions: Vec::new(),
            not_checked: Vec::new(),
            truck: None,
        }
    }
}
