// The garage file (Garage.cpp): every car seen with its checks, trips, fuel
// log and service plan. The interface keeps the logic; here the file is read
// and written in the format and at the place of the Qt version, so existing
// garages load: garage.json in QStandardPaths::AppDataLocation, which is
// <data dir>/Caruspex/Caruspex (organisation and application name).
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::settings::write_atomically;

fn minus_one() -> i32 {
    -1
}
fn minus_one_f() -> f64 {
    -1.0
}
fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GarageCheck {
    #[serde(default)]
    pub when: String,
    #[serde(default = "minus_one")]
    pub score: i32,
    #[serde(default)]
    pub mil: bool,
    #[serde(default)]
    pub open_monitors: i32,
    #[serde(default = "minus_one_f")]
    pub odometer_km: f64,
    #[serde(default)]
    pub codes: Vec<String>,
    #[serde(default)]
    pub texts: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GarageTrip {
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub end: String,
    #[serde(default)]
    pub distance_km: f64,
    #[serde(default)]
    pub fuel_litres: f64,
    #[serde(default, rename = "averageL100")]
    pub average_l100: f64,
    #[serde(default)]
    pub cost: f64,
    #[serde(default)]
    pub co2_kg: f64,
    #[serde(default)]
    pub max_speed_kmh: f64,
    #[serde(default = "minus_one")]
    pub eco_score: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GarageFuel {
    #[serde(default)]
    pub date: String,
    #[serde(default = "minus_one_f")]
    pub odometer_km: f64,
    #[serde(default)]
    pub litres: f64,
    #[serde(default)]
    pub price_per_litre: f64,
    #[serde(default = "yes")]
    pub full: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GarageService {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub interval_km: i32,
    #[serde(default)]
    pub interval_months: i32,
    #[serde(default)]
    pub last_date: String,
    #[serde(default = "minus_one_f")]
    pub last_km: f64,
    #[serde(default)]
    pub note: String,
}

/// One control unit of a stored scan (state/scans.ts).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageScanUnit {
    pub id: String,
    pub name: String,
    pub part_number: String,
    pub software: String,
    pub read: bool,
    pub codes: Vec<String>,
    pub texts: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub old: Vec<String>,
    /// The rate it talks at on the K-line, 0 elsewhere.
    #[serde(skip_serializing_if = "crate::rows::is_zero")]
    pub baud: u32,
}

/// A finished scan of all control units; a car keeps the last ones.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageScan {
    pub when: String,
    pub units: Vec<GarageScanUnit>,
}

/// A code of the last clearing and when it came back, empty while it has not.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageClearedCode {
    pub code: String,
    pub text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub back: String,
}

/// The last clearing of the fault memory, to see whether the repair holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageCleared {
    pub when: String,
    pub codes: Vec<GarageClearedCode>,
}

/// What a fault was in the end, as the owner answered (state/repairs.ts).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageRepair {
    pub when: String,
    pub code: String,
    /// An id of `caruspex_data::repairs::PARTS`.
    pub part: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub brand: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    /// The car's own tests found nothing afterwards.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub holds: bool,
    /// When the code came back all the same.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub back: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shared: bool,
}

/// One component test (mode 06) over the stored readings: its limits and a
/// value per time, none where it had no result (state/limitHistory.ts).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageLimitTest {
    pub id: String,
    pub component: String,
    pub name: String,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    pub values: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageLimits {
    pub times: Vec<String>,
    pub tests: Vec<GarageLimitTest>,
}

/// The values of a warm engine at idle of one health check, by PID
/// (state/usualValues.ts).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct GarageUsual {
    pub when: String,
    pub values: BTreeMap<String, f64>,
}

/// One value on a board of the owner: which, in which form and size
/// (state/boards.ts knows the words).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct GarageBoardTile {
    pub value: String,
    pub form: String,
    pub size: String,
}

/// What the owner set for the imported values and the ones of the packs
/// (state/ownValues.ts knows the words).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageOwnValues {
    pub off: Vec<String>,
    pub along: Vec<String>,
    /// The separate stand-in list of 0.41.0 and older, and of 0.42.0. It is
    /// read only to turn it into chain stages when the Garage is loaded, and
    /// never written again.
    #[serde(default, skip_serializing)]
    pub stand_ins: Vec<GarageStandIn>,
    /// Ordered override chains per target key (e.g. "pid:012F", "spn:185",
    /// "val:DistanceToEmpty").
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chains: BTreeMap<String, Vec<GarageChainStage>>,
    /// What they hold over time goes on at the next measurement.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keep: Vec<String>,
    /// Background polling of speed and fuel-rate inputs for fuel totals.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub collect_fuel_data: bool,
    /// When true, the continuous fuel and distance integrator is switched off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub integrator_off: bool,
}

/// One local helper expression stored inside a chain stage.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageLocalHelper {
    pub name: String,
    pub equation: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep_state: bool,
}

/// One ordered stage in a car's override chain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GarageChainStage {
    pub id: String,
    pub owner: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub formula: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub helpers: Vec<GarageLocalHelper>,
    /// Optional stable source reference ("own|..." or "pack|...").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub source: String,
    pub factor: f64,
    pub offset: f64,
    pub enabled: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep_state: bool,
    /// Original choice of a stand-in: "always" or "missing".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub stand_in_mode: String,
}

impl Default for GarageChainStage {
    fn default() -> Self {
        Self {
            id: String::new(),
            owner: "user".to_string(),
            formula: String::new(),
            helpers: Vec::new(),
            source: String::new(),
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
            stand_in_mode: String::new(),
        }
    }
}

/// `value` is read for the standard PID `pid`. Saved by 0.38.0 to 0.42.0.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct GarageStandIn {
    pub pid: i32,
    pub value: String,
    pub always: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct GarageBoard {
    pub name: String,
    pub tiles: Vec<GarageBoardTile>,
}

/// Stable identifier for an adapter endpoint (e.g. Bluetooth MAC or host:port).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AdapterKey {
    pub kind: String,
    pub device: String,
}

impl AdapterKey {
    pub fn is_valid(&self) -> bool {
        !self.kind.is_empty() && !self.device.is_empty()
    }
}

/// Vehicle identification signals observed over OBD-II / UDS / KWP / J1939.
/// Used to recognise vehicles that do not report a VIN over 0902.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CarFingerprint {
    /// Where the VIN came from ("0902", "22F190", "enet", "tesla", "j1939").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub vin_source: String,
    /// ECU serial number (UDS 22 F18C or OEM serial).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ecu_serial: String,
    /// Mode 09 0904 calibration ID(s).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub calid: String,
    /// Mode 09 0906 calibration verification number(s).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cvn: String,
    /// ECU part number (UDS 22 F187, KWP 1A, or OEM Mode 22).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub part_number: String,
    /// ECU software version (UDS 22 F189/F195, KWP 1A, or OEM).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub software_version: String,
    /// ECU hardware version (UDS 22 F191/F193, KWP 1A, or OEM).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hardware_version: String,
    /// Mode 01 supported-PID bitmaps (0100, 0120, ...) as 8-char uppercase hex.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pid_bitmaps: Vec<String>,
    /// Responding ECU addresses from replies already seen, sorted & deduped.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ecu_addresses: Vec<String>,
    /// Static supported-monitor names from Mode 01 PID 01 (sorted; readiness bits excluded).
    /// Always the English names: files of older versions hold those of the
    /// language the app had then.
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "monitor_keys"
    )]
    pub supported_monitors: Vec<String>,
    /// Compression-ignition flag from PID 01 byte B bit 3, when PID 01 answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compression_ignition: Option<bool>,
    /// Raw O2 sensor layout byte from PID 0113 or 011D.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub o2_layout: String,
    /// ELM protocol id (ATDPN, e.g. "1" for J1850 PWM, "6" for CAN 11/500).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub protocol: String,
    /// Mode 01 PID 011C OBD standard byte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obd_standard: Option<u8>,
    /// Mode 01 PID 0151 fuel type byte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel_type: Option<u8>,
    /// Mode 09 090A ECU name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ecu_name: String,
}

fn monitor_keys<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    Ok(sorted_monitor_keys(&Vec::<String>::deserialize(d)?))
}

pub(crate) fn sorted_monitor_keys(names: &[String]) -> Vec<String> {
    let mut keys: Vec<String> = names
        .iter()
        .map(|n| caruspex_data::pids::monitor_key(n).to_string())
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

impl CarFingerprint {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GarageCar {
    /// Stable key of the car: car- and 12 lowercase hex digits. Never a VIN.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub vin: String,
    /// Where vin came from: "obd" (or the OBD source) when the car reported
    /// it, "manual" when the owner typed it. A manual VIN is not used to
    /// recognise the car.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub vin_source: String,
    /// The control unit that told this VIN because the engine tells none.
    /// Such a VIN counts like a typed one: `vin_source` is "manual".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub vin_unit: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub body_style: i32,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub first_seen: String,
    #[serde(default)]
    pub last_seen: String,
    #[serde(default)]
    pub checks: Vec<GarageCheck>,
    #[serde(default)]
    pub trips: Vec<GarageTrip>,
    #[serde(default)]
    pub fuel: Vec<GarageFuel>,
    #[serde(default)]
    pub services: Vec<GarageService>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scans: Vec<GarageScan>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<GarageLimits>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub usual: Vec<GarageUsual>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleared: Option<GarageCleared>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repairs: Vec<GarageRepair>,
    /// The model the owner picked where the VIN fits several
    /// ("brand|model|generation").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    /// A 3D model of this car the owner loaded for the X-ray view (path of
    /// a .glb or .gltf), and whether it had to be turned around.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub xray_model: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub xray_model_turned: bool,
    /// The owner's own boards of live values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boards: Vec<GarageBoard>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_values: Option<GarageOwnValues>,
    /// The last way the connection to this car worked (adapter, port, baud,
    /// protocol, bit rate); the next connect tries it first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection: Option<crate::rows::ConnectRoute>,
    /// Observed non-VIN / composite identification signals for this car.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<CarFingerprint>,
    /// Adapters marked as Dedicated ("stays in this vehicle") to this car.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dedicated_adapters: Vec<AdapterKey>,
    /// Named tables of points `[x, y]` of this car, which an equation looks
    /// up with `INTERP(expr:'name')`.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "lenient_lookup_tables"
    )]
    pub lookup_tables: BTreeMap<String, GarageLookupTable>,
    /// The fuel tank size in litres. Absent while the owner left it
    /// undefined: a calculation that needs the tank size then has no value.
    #[serde(
        default,
        deserialize_with = "optional_tank_litres",
        skip_serializing_if = "Option::is_none"
    )]
    pub tank_litres: Option<f64>,
    /// Where tank_litres came from: entered by the owner, or estimated from
    /// litres and percentage readings. Absent without a tank size.
    #[serde(
        default,
        deserialize_with = "optional_tank_size_source",
        skip_serializing_if = "Option::is_none"
    )]
    pub tank_size_source: Option<TankSizeSource>,
    /// The level in percent at which the fuel sender of the only tank (012F)
    /// reaches its end. Absent means 0.
    #[serde(
        default,
        rename = "fuel_empty_reading_percent:012F",
        deserialize_with = "optional_empty_reading",
        skip_serializing_if = "Option::is_none"
    )]
    pub fuel_empty_reading_percent: Option<f64>,
    /// The shown fuel level in percent at and above which the gauge of the only
    /// tank (012F) has stopped rising. Absent while the owner left it undefined.
    #[serde(
        default,
        rename = "fuel_gauge_stops_at_percent:012F",
        deserialize_with = "optional_empty_reading",
        skip_serializing_if = "Option::is_none"
    )]
    pub fuel_gauge_stops_at_percent: Option<f64>,
    /// The shown fuel level in percent from which the gauge of the only tank
    /// (012F) is reliable. Absent while the owner left it undefined.
    #[serde(
        default,
        rename = "fuel_reliable_from_percent:012F",
        deserialize_with = "optional_empty_reading",
        skip_serializing_if = "Option::is_none"
    )]
    pub fuel_reliable_from_percent: Option<f64>,
    /// The most fuel in litres this tank gave below empty, learned or entered.
    /// Absent while not known.
    #[serde(
        default,
        rename = "fuel_reserve_below_empty_litres:012F",
        deserialize_with = "optional_reserve",
        skip_serializing_if = "Option::is_none"
    )]
    pub fuel_reserve_below_empty_litres: Option<f64>,
    /// Fuel level source found from the Garage, or chosen by the owner.
    #[serde(
        default,
        deserialize_with = "lenient_fuel_source",
        skip_serializing_if = "Option::is_none"
    )]
    pub fuel_source: Option<GarageFuelSource>,
    /// Fuel of the engine for the trip computer and the statistics:
    /// 1 petrol, 2 diesel, as the trip computer counts them. Absent until
    /// it is known for this car.
    #[serde(
        default,
        deserialize_with = "optional_engine_fuel",
        skip_serializing_if = "Option::is_none"
    )]
    pub engine_fuel: Option<u8>,
    /// Engine displacement in litres, for the trip computer when the car
    /// reports neither fuel rate nor mass air flow. Absent until entered.
    #[serde(
        default,
        deserialize_with = "optional_displacement",
        skip_serializing_if = "Option::is_none"
    )]
    pub displacement_litres: Option<f64>,
}

/// Fuel level source stored on a Garage car. The definition itself stays in
/// the pack; this records which value was found and where it comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GarageFuelSource {
    /// Pack id, empty for standard 012F.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pack: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub header: String,
    #[serde(default)]
    pub request: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub response: String,
    #[serde(default)]
    pub unit: String,
    /// Where the definition comes from, shown next to the value.
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub unconfirmed: bool,
    /// Taken from other models of the same maker, not confirmed for this car
    /// until the owner confirms it.
    #[serde(default)]
    pub other_models: bool,
    /// False when the owner switched it off, or before a family suggestion
    /// is confirmed.
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub needs_confirmation: bool,
    #[serde(default)]
    pub standard: bool,
}

fn default_true() -> bool {
    true
}

/// Reads `fuelSource` leniently so a hand-edited or damaged entry does not
/// make the whole car fail to load. Anything that does not deserialize into a
/// valid `GarageFuelSource` with a non-empty `request` becomes `None`.
fn lenient_fuel_source<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<GarageFuelSource>, D::Error> {
    let raw = Option::<serde_json::Value>::deserialize(deserializer)?;
    let Some(value) = raw else {
        return Ok(None);
    };
    let Ok(source) = serde_json::from_value::<GarageFuelSource>(value) else {
        return Ok(None);
    };
    if source.request.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(source))
}

/// Reads `lookupTables` leniently so a hand-edited or malformed table does not
/// make the whole car fail to load. A non-object becomes empty, and any entry
/// whose value is not a list of finite `[x, y]` pairs is skipped while valid
/// tables are kept.
/// Interpolation mode for a named Garage lookup table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GarageCurveInterp {
    #[default]
    Linear,
    Step,
}

impl GarageCurveInterp {
    pub fn curve_kind(self) -> caruspex_record::CurveKind {
        match self {
            GarageCurveInterp::Linear => caruspex_record::CurveKind::Linear,
            GarageCurveInterp::Step => caruspex_record::CurveKind::Step,
        }
    }
}

/// One named lookup table in a Garage car: either a bare list of `[x, y]`
/// points (linear) or `{"points": [...], "interp": "linear" | "step"}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GarageLookupTable {
    Points(Vec<[f64; 2]>),
    Curve {
        points: Vec<[f64; 2]>,
        #[serde(default)]
        interp: GarageCurveInterp,
    },
}

impl GarageLookupTable {
    pub fn points(&self) -> &[[f64; 2]] {
        match self {
            GarageLookupTable::Points(p) | GarageLookupTable::Curve { points: p, .. } => p,
        }
    }

    pub fn curve_kind(&self) -> caruspex_record::CurveKind {
        match self {
            GarageLookupTable::Points(_) => caruspex_record::CurveKind::Linear,
            GarageLookupTable::Curve { interp, .. } => interp.curve_kind(),
        }
    }
}

impl From<Vec<[f64; 2]>> for GarageLookupTable {
    fn from(points: Vec<[f64; 2]>) -> Self {
        GarageLookupTable::Points(points)
    }
}

fn parse_point_list(value: &serde_json::Value) -> Option<Vec<[f64; 2]>> {
    let points = value.as_array()?;
    let mut table = Vec::with_capacity(points.len());
    for point in points {
        let pair = point.as_array().filter(|p| p.len() == 2)?;
        let (x, y) = (pair[0].as_f64()?, pair[1].as_f64()?);
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        table.push([x, y]);
    }
    Some(table)
}

pub(crate) fn lenient_lookup_tables<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, GarageLookupTable>, D::Error> {
    let raw = serde_json::Value::deserialize(deserializer)?;
    let Some(obj) = raw.as_object() else {
        return Ok(BTreeMap::new());
    };
    let mut out = BTreeMap::new();
    for (name, value) in obj {
        if let Some(table) = parse_point_list(value) {
            out.insert(name.clone(), GarageLookupTable::Points(table));
            continue;
        }
        if let Some(map) = value.as_object() {
            let Some(pts_val) = map.get("points") else {
                continue;
            };
            let Some(points) = parse_point_list(pts_val) else {
                continue;
            };
            let interp = match map.get("interp") {
                None => GarageCurveInterp::Linear,
                Some(v) => match v.as_str() {
                    Some("linear") => GarageCurveInterp::Linear,
                    Some("step") => GarageCurveInterp::Step,
                    _ => continue,
                },
            };
            out.insert(name.clone(), GarageLookupTable::Curve { points, interp });
        }
    }
    Ok(out)
}

/// Where the tank size of a car came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TankSizeSource {
    /// Entered or overridden by the owner.
    User,
    /// Estimated from a litres and a percentage reading of the same moment.
    Derived,
}

// A tank size that is not a positive number is no tank size. Reading it as
// undefined, instead of failing, keeps the car and the rest of its file.
fn optional_tank_litres<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(d)?;
    Ok(value
        .as_ref()
        .and_then(serde_json::Value::as_f64)
        .filter(|litres| litres.is_finite() && *litres > 0.0))
}

// The same for the empty reading and the reserve below it.
fn optional_empty_reading<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(d)?;
    Ok(value
        .as_ref()
        .and_then(serde_json::Value::as_f64)
        .filter(|pct| (0.0..100.0).contains(pct)))
}

fn optional_reserve<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(d)?;
    Ok(value
        .as_ref()
        .and_then(serde_json::Value::as_f64)
        .filter(|litres| litres.is_finite() && *litres >= 0.0))
}

// Only 1 (petrol) and 2 (diesel) mean something to the trip computer;
// anything else is read as not known, so the car still loads.
fn optional_engine_fuel<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<u8>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(d)?;
    Ok(value
        .as_ref()
        .and_then(serde_json::Value::as_u64)
        .filter(|fuel| *fuel == 1 || *fuel == 2)
        .map(|fuel| fuel as u8))
}

// A displacement that is not a positive number of litres, or larger than any
// road engine (the trip computer allows up to 8 l), is read as not entered.
fn optional_displacement<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(d)?;
    Ok(value
        .as_ref()
        .and_then(serde_json::Value::as_f64)
        .filter(|litres| litres.is_finite() && *litres > 0.0 && *litres <= 8.0))
}

// An unknown source is read as none, for the same reason.
fn optional_tank_size_source<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<TankSizeSource>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(d)?;
    Ok(match value.as_ref().and_then(serde_json::Value::as_str) {
        Some("user") => Some(TankSizeSource::User),
        Some("derived") => Some(TankSizeSource::Derived),
        _ => None,
    })
}

/// A stage that stands in for a standard PID (state/garage.ts knows the same).
fn is_stand_in_stage(st: &GarageChainStage) -> bool {
    !st.source.is_empty()
        && st.formula.is_empty()
        && (!st.stand_in_mode.is_empty()
            || st.owner == "stand_in"
            || (st.owner == "user" && (st.id == "stand-in" || st.id.starts_with("stand-in-"))))
}

fn unique_stage_id(list: &[GarageChainStage], base: &str) -> String {
    let mut id = base.to_string();
    let mut n = 2;
    while list.iter().any(|st| st.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Turns the separate stand-in list and a detected fuel source saved without
/// its chain stage into chain stages, as 0.42.0 ran them: a stand-in was the
/// first stage of the chain of its PID, unless a stage of that chain already
/// read the same value. A detected fuel source was a stand-in for [012F] too,
/// used only while no stand-in of the owner was set for [012F].
fn convert_legacy_stand_ins(car: &mut GarageCar) {
    let fuel = car.fuel_source.clone();
    let Some(own) = car.own_values.as_mut() else {
        if let Some(fuel) = fuel {
            let mut own = GarageOwnValues::default();
            if add_fuel_source_stage(&mut own, &fuel) {
                car.own_values = Some(own);
            }
        }
        return;
    };
    let stand_ins = std::mem::take(&mut own.stand_ins);
    let mut seen = HashSet::new();
    for s in stand_ins {
        // As state/ownValues.ts read the list in 0.42.0: the first usable
        // entry of a PID counts.
        if !(0..=0xff).contains(&s.pid)
            || !(s.value.starts_with("own|") || s.value.starts_with("pack|"))
            || !seen.insert(s.pid)
        {
            continue;
        }
        let target = format!("pid:01{:02X}", s.pid);
        let list = own.chains.entry(target.clone()).or_default();
        if list.iter().any(|st| st.source == s.value) {
            continue;
        }
        let stage = GarageChainStage {
            id: unique_stage_id(list, "stand-in"),
            owner: "user".to_string(),
            source: s.value,
            enabled: s.always,
            stand_in_mode: if s.always { "always" } else { "missing" }.to_string(),
            ..GarageChainStage::default()
        };
        list.insert(0, stage);
    }
    if let Some(fuel) = fuel {
        add_fuel_source_stage(own, &fuel);
    }
    own.chains.retain(|_, list| !list.is_empty());
}

/// Saves an active detected fuel source as its fuel_detect stage when the car
/// has none yet. Returns whether it added one.
fn add_fuel_source_stage(own: &mut GarageOwnValues, fuel: &GarageFuelSource) -> bool {
    let unit = fuel.unit.to_lowercase();
    let active = fuel.enabled && !fuel.needs_confirmation && !fuel.standard;
    if !active
        || fuel.pack.is_empty()
        || fuel.request.is_empty()
        || !["%", "l", "gal"].contains(&unit.as_str())
    {
        return false;
    }
    let target = "pid:012F";
    let list = own.chains.entry(target.to_string()).or_default();
    if list.iter().any(|st| st.owner == "fuel_detect") {
        return false;
    }
    let manual = list.iter().any(is_stand_in_stage);
    let formula = match unit.as_str() {
        "l" => "INPUT() * 100 / car{TankCapacity}",
        "gal" => "INPUT() * 378.5411784 / car{TankCapacity}",
        _ => "",
    };
    let stage = GarageChainStage {
        id: unique_stage_id(list, "fuel-source-012F"),
        owner: "fuel_detect".to_string(),
        source: ["pack", &fuel.pack, &fuel.header, &fuel.request, &fuel.name].join("|"),
        formula: formula.to_string(),
        enabled: !manual,
        ..GarageChainStage::default()
    };
    list.insert(0, stage);
    true
}

#[derive(Serialize, Deserialize)]
struct GarageFile {
    #[serde(default)]
    version: i32,
    // Without this list it is no garage, and not an empty one either.
    cars: Vec<serde_json::Value>,
}

/// Where the Qt version keeps the garage. CARUSPEX_GARAGE lets tests and
/// screenshots use their own.
pub(crate) fn garage_path(data_dir: &Path) -> PathBuf {
    if let Some(path) = std::env::var_os("CARUSPEX_GARAGE").filter(|p| !p.is_empty()) {
        return PathBuf::from(path);
    }
    data_dir
        .join("Caruspex")
        .join("Caruspex")
        .join("garage.json")
}

/// SHA-256, used only to give a legacy VIN car the same car-<12 hex> id on
/// every device. Kept here so the interface can compute the same id.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h;
        for i in 0..64 {
            let s1 = a[4].rotate_right(6) ^ a[4].rotate_right(11) ^ a[4].rotate_right(25);
            let ch = (a[4] & a[5]) ^ ((!a[4]) & a[6]);
            let t1 = a[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a[0].rotate_right(2) ^ a[0].rotate_right(13) ^ a[0].rotate_right(22);
            let maj = (a[0] & a[1]) ^ (a[0] & a[2]) ^ (a[1] & a[2]);
            let t2 = s0.wrapping_add(maj);
            a[7] = a[6];
            a[6] = a[5];
            a[5] = a[4];
            a[4] = a[3].wrapping_add(t1);
            a[3] = a[2];
            a[2] = a[1];
            a[1] = a[0];
            a[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(a[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

/// Deterministic id of a legacy car that was stored by its VIN and has no id.
pub(crate) fn legacy_car_id(vin: &str) -> String {
    let norm = vin.trim().to_ascii_uppercase();
    let digest = sha256(format!("caruspex-vin:{norm}").as_bytes());
    let mut hex = String::from("car-");
    for b in &digest[..6] {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

/// Fresh id for a new car: car- and 12 lowercase hex digits.
pub(crate) fn new_car_id() -> String {
    let raw = new_id();
    let hex: String = raw
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .take(12)
        .collect();
    format!("car-{hex}")
}

fn id_from_seed(seed: &str, n: u32) -> String {
    let text = if n <= 1 {
        seed.to_string()
    } else {
        format!("{seed}#{n}")
    };
    let digest = sha256(text.as_bytes());
    let mut hex = String::from("car-");
    for b in &digest[..6] {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

fn norm_id_part(v: &str) -> String {
    v.trim().to_ascii_uppercase()
}

fn sorted_join(v: &[String]) -> String {
    let mut items: Vec<String> = v
        .iter()
        .map(|x| norm_id_part(x))
        .filter(|x| !x.is_empty())
        .collect();
    items.sort();
    items.join(",")
}

/// Strongest identifying data first. A VIN typed by the owner is not used.
pub(crate) fn identity_seed(
    vin: &str,
    vin_source: &str,
    fp: Option<&CarFingerprint>,
) -> Option<String> {
    if !vin.trim().is_empty() && vin_source != "manual" {
        return Some(format!("caruspex-vin:{}", vin.trim().to_ascii_uppercase()));
    }
    let fp = fp?;
    if !fp.ecu_serial.is_empty() {
        return Some(format!("caruspex-serial:{}", norm_id_part(&fp.ecu_serial)));
    }
    if !fp.calid.is_empty() || !fp.cvn.is_empty() {
        return Some(format!(
            "caruspex-cal:{}|{}",
            norm_id_part(&fp.calid),
            norm_id_part(&fp.cvn)
        ));
    }
    if !fp.part_number.is_empty()
        || !fp.software_version.is_empty()
        || !fp.hardware_version.is_empty()
    {
        return Some(format!(
            "caruspex-build:{}|{}|{}",
            norm_id_part(&fp.part_number),
            norm_id_part(&fp.software_version),
            norm_id_part(&fp.hardware_version)
        ));
    }
    let composite = [
        norm_id_part(&fp.protocol),
        sorted_join(&fp.pid_bitmaps),
        sorted_join(&fp.ecu_addresses),
        sorted_join(&fp.supported_monitors),
        match fp.compression_ignition {
            Some(true) => "1".to_string(),
            Some(false) => "0".to_string(),
            None => String::new(),
        },
        norm_id_part(&fp.o2_layout),
        fp.obd_standard.map(|v| v.to_string()).unwrap_or_default(),
        fp.fuel_type.map(|v| v.to_string()).unwrap_or_default(),
    ];
    if composite.iter().any(|x| !x.is_empty()) {
        return Some(format!("caruspex-fp:{}", composite.join("|")));
    }
    None
}

fn is_uniform_id(id: &str) -> bool {
    id.len() == 16
        && id.starts_with("car-")
        && id[4..]
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn allocate_id(seed: Option<&str>, used: &HashSet<String>) -> String {
    if let Some(seed) = seed {
        for n in 1..10000 {
            let id = id_from_seed(seed, n);
            if !used.contains(&id) {
                return id;
            }
        }
    }
    loop {
        let id = new_car_id();
        if !used.contains(&id) {
            return id;
        }
    }
}

fn is_legacy_vin_id(id: &str, vin: &str) -> bool {
    !vin.is_empty() && id.eq_ignore_ascii_case(vin)
}

fn new_id() -> String {
    // A random enough id in the form of a UUID (QUuid::createUuid): time,
    // process and a counter mixed through a small hash.
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut x = nanos
        ^ (u64::from(std::process::id()) << 32)
        ^ COUNTER
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let a = next();
    let b = next();
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (a >> 32) as u32,
        (a >> 16) as u16,
        a as u16 & 0x0FFF,
        ((b >> 48) as u16 & 0x3FFF) | 0x8000,
        b & 0xFFFF_FFFF_FFFF
    )
}

/// Parses the file; entries with neither an id nor a VIN and entries that are
/// not objects are dropped. Existing cars without an explicit `id` get
/// `id = vin`. Duplicate ids get a fresh id so no car is silently lost.
/// The flag tells that a car was dropped because its entry cannot be read.
fn car_disambiguation_key(car: &GarageCar) -> (&str, &str, &str, &str) {
    // Non-empty first_seen sorts before empty so the earliest recorded car keeps
    // the base id regardless of array order in the file.
    let seen = if car.first_seen.is_empty() {
        "\u{10ffff}"
    } else {
        car.first_seen.as_str()
    };
    (seen, car.name.as_str(), car.vin.as_str(), car.id.as_str())
}

pub(crate) fn parse(data: &str) -> (Vec<GarageCar>, bool) {
    let Ok(file) = serde_json::from_str::<GarageFile>(data) else {
        return (Vec::new(), true);
    };
    let mut cars = Vec::new();
    let mut legacy_vins = Vec::new();
    let mut lost = false;
    for value in file.cars {
        let is_car = value.is_object();
        let Ok(mut car) = serde_json::from_value::<GarageCar>(value) else {
            lost |= is_car;
            continue;
        };
        let legacy_vin =
            !car.vin.is_empty() && (car.id.is_empty() || is_legacy_vin_id(&car.id, &car.vin));
        if legacy_vin && car.vin_source.is_empty() {
            car.vin_source = "obd".into();
        }
        if car.id.is_empty() && car.vin.is_empty() {
            continue;
        }
        if car
            .fingerprint
            .as_ref()
            .is_some_and(CarFingerprint::is_empty)
        {
            car.fingerprint = None;
        }
        car.dedicated_adapters.retain(AdapterKey::is_valid);
        if car.tank_litres.is_none() {
            car.tank_size_source = None;
        }
        convert_legacy_stand_ins(&mut car);
        for s in &mut car.services {
            if s.id.is_empty() {
                s.id = new_id();
            }
        }
        cars.push(car);
        legacy_vins.push(legacy_vin);
    }

    // Disambiguate collisions in a deterministic order based on stable per-car
    // metadata (first_seen, name, vin, id) rather than JSON array position.
    let mut order: Vec<usize> = (0..cars.len()).collect();
    order.sort_by(|&a, &b| car_disambiguation_key(&cars[a]).cmp(&car_disambiguation_key(&cars[b])));

    let mut seen_ids = HashSet::new();
    let mut kept = vec![false; cars.len()];
    // Pass 1: preserve already-assigned uniform ids.
    for &i in &order {
        if is_uniform_id(&cars[i].id) && !seen_ids.contains(&cars[i].id) {
            seen_ids.insert(cars[i].id.clone());
            kept[i] = true;
        }
    }
    // Pass 2: allocate deterministic ids for migrated or colliding entries.
    for &i in &order {
        if kept[i] {
            continue;
        }
        let seed = identity_seed(
            &cars[i].vin,
            &cars[i].vin_source,
            cars[i].fingerprint.as_ref(),
        )
        .or_else(|| {
            if !cars[i].id.is_empty() && !legacy_vins[i] {
                Some(format!("caruspex-id:{}", cars[i].id))
            } else {
                None
            }
        });
        cars[i].id = allocate_id(seed.as_deref(), &seen_ids);
        seen_ids.insert(cars[i].id.clone());
    }
    (cars, lost)
}

pub(crate) fn serialise(cars: &[GarageCar]) -> String {
    // Every car keeps its own id on disk. The VIN stays a separate field.
    let on_disk: Vec<GarageCar> = cars
        .iter()
        .cloned()
        .map(|mut c| {
            if c.id.is_empty() && !c.vin.is_empty() {
                c.id = legacy_car_id(&c.vin);
            }
            if c.fingerprint.as_ref().is_some_and(CarFingerprint::is_empty) {
                c.fingerprint = None;
            }
            c
        })
        .collect();
    let file = serde_json::json!({ "version": 2, "cars": on_disk });
    // QJsonDocument::Indented: four spaces.
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut ser = serde_json::Serializer::with_formatter(&mut out, formatter);
    if file.serialize(&mut ser).is_err() {
        return String::new();
    }
    let mut text = String::from_utf8(out).unwrap_or_default();
    text.push('\n');
    text
}

/// The cars of the file; none when there is no file yet. An error means that
/// there is a garage which cannot be opened right now (another program holds
/// it) or a damaged one that could not be copied: the caller must not save
/// over it.
pub(crate) fn load(path: &Path) -> Result<Vec<GarageCar>, String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    let (cars, lost) = match std::str::from_utf8(&bytes) {
        Ok(text) if text.trim().is_empty() => (Vec::new(), false),
        Ok(text) => parse(text),
        Err(_) => (Vec::new(), true),
    };
    if lost {
        // What cannot be read, the whole file or one car, would be gone with
        // the next save: keep the damaged file next to it, so nothing is lost
        // without a trace (docs/cra/requirements.md, Annex I part I 2(f)).
        // Without the copy the file stays as it is, and is tried again.
        keep_damaged(path).map_err(|e| e.to_string())?;
    }
    Ok(cars)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// garage.json -> garage.json.damaged, the newest copy.
pub(crate) fn damaged_copy(path: &Path) -> PathBuf {
    with_suffix(path, ".damaged")
}

/// The older copies, garage.json.damaged.1 and garage.json.damaged.2.
fn older_copy(path: &Path, n: usize) -> PathBuf {
    with_suffix(path, &format!(".damaged.{n}"))
}

/// The new copy while it is being written.
fn unfinished_copy(path: &Path) -> PathBuf {
    with_suffix(path, ".damaged.tmp")
}

/// Keeps a damaged file next to it, for the garage, the settings, the custom
/// PIDs and the kept values alike. The newest copy is `<file>.damaged`, the
/// older ones are `<file>.damaged.1` and `<file>.damaged.2`; a fourth one
/// drops the oldest. A copy the user has read about (`.damaged.seen`) counts
/// as well.
///
/// The same content is not kept twice: the damaged file stays in place until
/// the next save, and kept_values.json is read again at every write. If the
/// newest copy already has these bytes, nothing is written or rotated.
///
/// A full disk is a usual reason for a damaged file. So the new copy is
/// written completely before an older one is touched, and the older ones are
/// only renamed.
pub(crate) fn keep_damaged(path: &Path) -> std::io::Result<()> {
    let newest = damaged_copy(path);
    if newest.exists() && !newest.is_file() {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    // Newest first: a dismissed copy is older than one not read about yet.
    let seen = seen_copy(&newest);
    let latest = [&newest, &seen, &older_copy(path, 1), &older_copy(path, 2)]
        .into_iter()
        .find(|copy| copy.is_file())
        .cloned();
    if let Some(latest) = latest
        && same_content(path, &latest)?
    {
        return Ok(());
    }
    let unfinished = unfinished_copy(path);
    if let Err(e) = std::fs::copy(path, &unfinished) {
        let _ = std::fs::remove_file(&unfinished);
        return Err(e);
    }
    for copy in [&seen, &newest] {
        if copy.is_file() {
            move_back(path, copy)?;
        }
    }
    std::fs::rename(&unfinished, &newest)
}

/// Makes a copy the first of the older ones; the second of them is dropped if
/// both places are taken.
fn move_back(path: &Path, copy: &Path) -> std::io::Result<()> {
    let first = older_copy(path, 1);
    if first.is_file() {
        std::fs::rename(&first, older_copy(path, 2))?;
    }
    std::fs::rename(copy, first)
}

fn same_content(a: &Path, b: &Path) -> std::io::Result<bool> {
    Ok(std::fs::metadata(a)?.len() == std::fs::metadata(b)?.len()
        && std::fs::read(a)? == std::fs::read(b)?)
}

/// Every copy a damaged file can have left: `.damaged`, `.damaged.1`,
/// `.damaged.2`, `.damaged.seen` and `.damaged.tmp`.
pub(crate) fn damaged_copies(path: &Path) -> [PathBuf; 5] {
    let newest = damaged_copy(path);
    [
        older_copy(path, 1),
        older_copy(path, 2),
        seen_copy(&newest),
        unfinished_copy(path),
        newest,
    ]
}

/// A damaged copy the user has been told about.
pub(crate) fn seen_copy(damaged: &Path) -> PathBuf {
    let mut name = damaged.as_os_str().to_owned();
    name.push(".seen");
    PathBuf::from(name)
}

/// The damaged copy the garage page has to tell about.
pub(crate) fn damaged_notice(path: &Path) -> Option<PathBuf> {
    Some(damaged_copy(path)).filter(|copy| copy.is_file())
}

/// The user has read the notice: the copy stays, under a name that is not
/// asked for again.
pub(crate) fn damaged_seen(path: &Path) -> Result<(), String> {
    let copy = damaged_copy(path);
    let seen = seen_copy(&copy);
    // An earlier dismissed copy is not written over.
    if seen.is_file() {
        move_back(path, &seen).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&copy, &seen).map_err(|e| e.to_string())
}

pub(crate) fn save(path: &Path, cars: &[GarageCar]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    write_atomically(path, serialise(cars).as_bytes())
}

/// Keeps a larger reserve below empty in the file itself, for the moment the
/// program closes and no window is there to save the garage.
pub(crate) fn learn_reserve(path: &Path, car: &str, litres: f64) -> Result<(), String> {
    let mut cars = load(path)?;
    let Some(car) = cars.iter_mut().find(|c| c.id == car) else {
        return Ok(());
    };
    if litres <= car.fuel_reserve_below_empty_litres.unwrap_or(0.0) {
        return Ok(());
    }
    car.fuel_reserve_below_empty_litres = Some(litres);
    save(path, &cars)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) const QT_FILE: &str = r#"{
    "cars": [
        {
            "bodyStyle": 2,
            "checks": [
                { "codes": ["P0171"], "mil": true, "odometerKm": 123456, "openMonitors": 2,
                  "score": 71, "texts": ["System too lean"], "when": "2026-10-01T09:30:00" }
            ],
            "description": "VW Golf IV",
            "firstSeen": "2026-09-30T18:00:00",
            "fuel": [ { "date": "2026-10-02", "litres": 40.5, "odometerKm": 123500, "pricePerLitre": 1.79 } ],
            "lastSeen": "2026-10-01T09:30:00",
            "name": "Golf",
            "note": "",
            "services": [ { "intervalKm": 15000, "intervalMonths": 12, "lastDate": "", "title": "Oil" } ],
            "trips": [],
            "vin": "WVWZZZ1JZ3W000001"
        },
        { "name": "no vin" }
    ],
    "version": 2
}"#;

    #[test]
    fn reads_the_qt_file_with_its_defaults() {
        let (cars, lost) = parse(QT_FILE);
        assert_eq!(cars.len(), 1);
        assert!(!lost, "an entry without a VIN is no loss");
        let car = &cars[0];
        assert_eq!(car.checks[0].score, 71);
        assert!(car.fuel[0].full, "full defaults to true");
        assert_eq!(car.services[0].last_km, -1.0);
        assert!(!car.services[0].id.is_empty());
        let (again, _) = parse(&serialise(&cars));
        assert_eq!(again, cars);
        assert!(serialise(&cars).contains("\n    \"cars\""));
        // The X-ray model is only written when there is one.
        assert!(!serialise(&cars).contains("xrayModel"));
        assert!(!serialise(&cars).contains("\"model\""));
        let mut with_model = cars.clone();
        with_model[0].model = "VW|Golf|IV".into();
        with_model[0].xray_model = "C:/models/golf.glb".into();
        with_model[0].xray_model_turned = true;
        let text = serialise(&with_model);
        assert!(text.contains("\"xrayModel\": \"C:/models/golf.glb\""));
        assert_eq!(parse(&text).0, with_model);
        // So is the way the connection went.
        assert!(!text.contains("connection"));
        with_model[0].connection = Some(crate::rows::ConnectRoute {
            kind: "serial".into(),
            device: "COM7".into(),
            baud: 38400,
            protocol: "6".into(),
            adapter: "ELM327 v1.5".into(),
            when: "2026-11-17T08:00:00".into(),
            ..Default::default()
        });
        let text = serialise(&with_model);
        assert!(text.contains("\"device\": \"COM7\""));
        assert!(!text.contains("kinds"), "{text}");
        assert_eq!(parse(&text).0, with_model);
        // And the scans of all control units.
        assert!(!text.contains("scans"));
        with_model[0].scans = vec![GarageScan {
            when: "2026-12-22T10:00:00".into(),
            units: vec![GarageScanUnit {
                id: "2016:2024".into(),
                part_number: "03L906018".into(),
                read: true,
                codes: vec!["P0171".into()],
                texts: vec!["System too lean".into()],
                ..Default::default()
            }],
        }];
        let text = serialise(&with_model);
        assert!(text.contains("\"partNumber\": \"03L906018\""));
        assert!(!text.contains("\"old\""));
        assert_eq!(parse(&text).0, with_model);
        // And the component tests, with a gap where one had no result.
        assert!(!text.contains("limits"));
        with_model[0].limits = Some(GarageLimits {
            times: vec!["2026-12-22T10:00:00".into(), "2026-12-23T10:00:00".into()],
            tests: vec![GarageLimitTest {
                id: "21:80".into(),
                max: Some(0.6),
                values: vec![None, Some(0.21)],
                ..Default::default()
            }],
        });
        let text = serialise(&with_model);
        assert!(!text.contains("\"min\""));
        assert_eq!(parse(&text).0, with_model);
        // And the warm idle values.
        assert!(!text.contains("usual"));
        with_model[0].usual = vec![GarageUsual {
            when: "2026-12-23T10:00:00".into(),
            values: [("7".to_string(), 2.3)].into(),
        }];
        assert_eq!(parse(&serialise(&with_model)).0, with_model);
        // And the last clearing.
        assert!(!text.contains("cleared"));
        with_model[0].cleared = Some(GarageCleared {
            when: "2026-12-23T10:00:00".into(),
            codes: vec![GarageClearedCode {
                code: "P0171".into(),
                text: "System too lean".into(),
                back: String::new(),
            }],
        });
        let text = serialise(&with_model);
        assert!(!text.contains("\"back\""));
        assert_eq!(parse(&text).0, with_model);
        // And the owner's boards.
        assert!(!text.contains("boards"));
        with_model[0].boards = vec![GarageBoard {
            name: "Motorway".into(),
            tiles: vec![GarageBoardTile {
                value: "pid:13".into(),
                form: "round".into(),
                size: "large".into(),
            }],
        }];
        let text = serialise(&with_model);
        assert!(text.contains("\"value\": \"pid:13\""));
        assert_eq!(parse(&text).0, with_model);
        // And the switches for the imported values.
        assert!(!text.contains("ownValues"));
        with_model[0].own_values = Some(GarageOwnValues {
            off: vec!["own|C410F1|2216C2|Oil".into()],
            chains: [(
                "pid:012F".into(),
                vec![GarageChainStage {
                    id: "stand-in".into(),
                    source: "own|C410F1|2216C1|Fuel".into(),
                    stand_in_mode: "missing".into(),
                    enabled: false,
                    ..GarageChainStage::default()
                }],
            )]
            .into(),
            ..GarageOwnValues::default()
        });
        let text = serialise(&with_model);
        assert!(text.contains("\"standInMode\""));
        assert!(!text.contains("\"collectFuelData\""));
        assert!(!text.contains("\"integratorOff\""));
        assert_eq!(parse(&text).0, with_model);
        // Fuel-data switches survive a round trip and are omitted when false.
        with_model[0].own_values = Some(GarageOwnValues {
            collect_fuel_data: true,
            integrator_off: true,
            ..GarageOwnValues::default()
        });
        let text = serialise(&with_model);
        assert!(text.contains("\"collectFuelData\": true"));
        assert!(text.contains("\"integratorOff\": true"));
        assert_eq!(parse(&text).0, with_model);
    }

    #[test]
    fn the_remembered_protocol_goes_first() {
        use crate::rows::prefer_protocol;
        assert_eq!(prefer_protocol("54312678", "6"), "65431278");
        assert_eq!(prefer_protocol("67", "7"), "76");
        // Not in the order, empty or not one protocol: unchanged.
        assert_eq!(prefer_protocol("67", "3"), "67");
        assert_eq!(prefer_protocol("67", ""), "67");
        assert_eq!(prefer_protocol("67", "67"), "67");
    }

    #[test]
    fn a_damaged_garage_that_cannot_be_copied_stays_closed() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        let path = dir.join("garage.json");
        // A folder in the place of the copy: no file can be written there.
        std::fs::create_dir_all(damaged_copy(&path)).unwrap();
        std::fs::write(&path, "{").unwrap();
        // An empty garage here would be saved over the only one there is.
        assert!(load(&path).is_err());
        std::fs::remove_dir(damaged_copy(&path)).unwrap();
        assert!(load(&path).unwrap().is_empty());
        assert!(damaged_copy(&path).is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_garage_is_kept_before_it_can_be_overwritten() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("garage.json");
        let copy = damaged_copy(&path);
        assert_eq!(copy, dir.join("garage.json.damaged"));

        // Missing, empty and valid files: no copy.
        assert!(load(&path).unwrap().is_empty());
        std::fs::write(&path, " \n").unwrap();
        assert!(load(&path).unwrap().is_empty());
        std::fs::write(&path, QT_FILE).unwrap();
        assert!(!load(&path).unwrap().is_empty());
        assert!(!copy.exists());
        assert_eq!(damaged_notice(&path), None);

        // Cut off JSON and bytes that are no text: kept as they were.
        let cut = &QT_FILE[..QT_FILE.len() / 2];
        std::fs::write(&path, cut).unwrap();
        assert!(load(&path).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), cut);
        // The page tells about it once, the copy stays.
        assert_eq!(damaged_notice(&path), Some(copy.clone()));
        damaged_seen(&path).unwrap();
        assert_eq!(damaged_notice(&path), None);
        assert_eq!(std::fs::read_to_string(seen_copy(&copy)).unwrap(), cut);
        std::fs::write(&path, [0xff, 0xfe, b'{']).unwrap();
        assert!(load(&path).unwrap().is_empty());
        assert_eq!(std::fs::read(&copy).unwrap(), [0xff, 0xfe, b'{']);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn read(path: &Path) -> Option<Vec<u8>> {
        path.is_file().then(|| std::fs::read(path).unwrap())
    }

    #[test]
    fn damaged_copies_rotate_and_the_oldest_of_four_goes() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("garage.json");
        let (newest, first, second) = (
            damaged_copy(&path),
            older_copy(&path, 1),
            older_copy(&path, 2),
        );
        assert_eq!(first, dir.join("garage.json.damaged.1"));
        assert_eq!(second, dir.join("garage.json.damaged.2"));

        std::fs::write(&path, "{first").unwrap();
        keep_damaged(&path).unwrap();
        assert_eq!(read(&newest).as_deref(), Some(&b"{first"[..]));
        assert_eq!(read(&first), None);

        std::fs::write(&path, "{second").unwrap();
        keep_damaged(&path).unwrap();
        assert_eq!(read(&newest).as_deref(), Some(&b"{second"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{first"[..]));
        assert_eq!(read(&second), None);

        std::fs::write(&path, "{third").unwrap();
        keep_damaged(&path).unwrap();
        assert_eq!(read(&newest).as_deref(), Some(&b"{third"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{second"[..]));
        assert_eq!(read(&second).as_deref(), Some(&b"{first"[..]));

        std::fs::write(&path, "{fourth").unwrap();
        keep_damaged(&path).unwrap();
        assert_eq!(read(&newest).as_deref(), Some(&b"{fourth"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{third"[..]));
        assert_eq!(read(&second).as_deref(), Some(&b"{second"[..]));
        assert!(!dir.join("garage.json.damaged.3").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_same_damaged_bytes_rotate_nothing() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("garage.json");
        let (newest, first, second) = (
            damaged_copy(&path),
            older_copy(&path, 1),
            older_copy(&path, 2),
        );
        for broken in ["{one", "{two", "{three"] {
            std::fs::write(&path, broken).unwrap();
            assert!(load(&path).unwrap().is_empty());
        }
        // Read again and again, as kept_values.json is at every write.
        for _ in 0..5 {
            assert!(load(&path).unwrap().is_empty());
            keep_damaged(&path).unwrap();
        }
        assert_eq!(read(&newest).as_deref(), Some(&b"{three"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{two"[..]));
        assert_eq!(read(&second).as_deref(), Some(&b"{one"[..]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_copy_that_cannot_be_written_moves_no_older_one() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("garage.json");
        for broken in ["{one", "{two", "{three"] {
            std::fs::write(&path, broken).unwrap();
            keep_damaged(&path).unwrap();
        }
        // A folder in the place of the unfinished copy stands for a full disk.
        std::fs::create_dir(unfinished_copy(&path)).unwrap();
        std::fs::write(&path, "{four").unwrap();
        for _ in 0..5 {
            assert!(keep_damaged(&path).is_err());
        }
        let copies = [
            damaged_copy(&path),
            older_copy(&path, 1),
            older_copy(&path, 2),
        ];
        let kept = copies.each_ref().map(|copy| read(copy).unwrap());
        assert_eq!(kept, [&b"{three"[..], b"{two", b"{one"]);
        // With room again the copy is made, and nothing unfinished is left.
        std::fs::remove_dir(unfinished_copy(&path)).unwrap();
        keep_damaged(&path).unwrap();
        let kept = copies.each_ref().map(|copy| read(copy).unwrap());
        assert_eq!(kept, [&b"{four"[..], b"{three", b"{two"]);
        assert!(!unfinished_copy(&path).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dismissing_a_new_copy_keeps_the_dismissed_one_before_it() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("garage.json");
        let newest = damaged_copy(&path);
        let seen = seen_copy(&newest);
        let (first, second) = (older_copy(&path, 1), older_copy(&path, 2));

        // The first damaged file, told about and dismissed.
        std::fs::write(&path, "{one").unwrap();
        assert!(load(&path).unwrap().is_empty());
        damaged_seen(&path).unwrap();
        assert_eq!(read(&seen).as_deref(), Some(&b"{one"[..]));
        // The same damaged file again, before the next save: nothing new to
        // tell about, the dismissed copy stays as it is.
        assert!(load(&path).unwrap().is_empty());
        assert_eq!(damaged_notice(&path), None);
        assert_eq!(read(&seen).as_deref(), Some(&b"{one"[..]));

        // A second damaged file, dismissed as well.
        std::fs::write(&path, "{two").unwrap();
        assert!(load(&path).unwrap().is_empty());
        assert_eq!(damaged_notice(&path), Some(newest.clone()));
        assert_eq!(read(&newest).as_deref(), Some(&b"{two"[..]));
        damaged_seen(&path).unwrap();
        assert_eq!(damaged_notice(&path), None);
        assert_eq!(read(&seen).as_deref(), Some(&b"{two"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{one"[..]));

        // A third one, and a fourth: the oldest dismissed copy goes last.
        std::fs::write(&path, "{three").unwrap();
        assert!(load(&path).unwrap().is_empty());
        damaged_seen(&path).unwrap();
        assert_eq!(read(&seen).as_deref(), Some(&b"{three"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{two"[..]));
        assert_eq!(read(&second).as_deref(), Some(&b"{one"[..]));

        std::fs::write(&path, "{four").unwrap();
        assert!(load(&path).unwrap().is_empty());
        // Not dismissed yet: the new copy is the newest, the dismissed one
        // before it moved back.
        assert_eq!(read(&newest).as_deref(), Some(&b"{four"[..]));
        assert_eq!(read(&seen), None);
        assert_eq!(read(&first).as_deref(), Some(&b"{three"[..]));
        assert_eq!(read(&second).as_deref(), Some(&b"{two"[..]));
        damaged_seen(&path).unwrap();
        assert_eq!(read(&seen).as_deref(), Some(&b"{four"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{three"[..]));
        assert_eq!(read(&second).as_deref(), Some(&b"{two"[..]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_dismissed_copy_older_than_a_newer_one_keeps_its_place() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("garage.json");
        let newest = damaged_copy(&path);
        let seen = seen_copy(&newest);
        let (first, second) = (older_copy(&path, 1), older_copy(&path, 2));

        // Dismissed, then damaged again, then damaged again before the
        // notice was read: newest, dismissed, older.
        std::fs::write(&path, "{one").unwrap();
        keep_damaged(&path).unwrap();
        damaged_seen(&path).unwrap();
        std::fs::write(&path, "{two").unwrap();
        keep_damaged(&path).unwrap();
        std::fs::write(&path, "{three").unwrap();
        keep_damaged(&path).unwrap();
        assert_eq!(read(&newest).as_deref(), Some(&b"{three"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{two"[..]));
        assert_eq!(read(&second).as_deref(), Some(&b"{one"[..]));
        assert_eq!(read(&seen), None);

        // The same with the notice read in between, from files left by an
        // earlier version: .damaged and .damaged.seen side by side.
        for p in [&newest, &first, &second] {
            std::fs::remove_file(p).unwrap();
        }
        std::fs::write(&newest, "{two").unwrap();
        std::fs::write(&seen, "{one").unwrap();
        damaged_seen(&path).unwrap();
        assert_eq!(read(&seen).as_deref(), Some(&b"{two"[..]));
        assert_eq!(read(&first).as_deref(), Some(&b"{one"[..]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_settings_and_the_custom_pids_rotate_alike() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();

        // settings.json: replaced by the defaults at once, so every load of
        // a damaged file is a new damage.
        let settings = crate::settings::settings_path(&dir);
        for broken in ["{one", "{two", "{three", "{four"] {
            std::fs::write(&settings, broken).unwrap();
            crate::settings::load_settings(&dir);
        }
        assert_eq!(
            read(&damaged_copy(&settings)).as_deref(),
            Some(&b"{four"[..])
        );
        assert_eq!(
            read(&older_copy(&settings, 1)).as_deref(),
            Some(&b"{three"[..])
        );
        assert_eq!(
            read(&older_copy(&settings, 2)).as_deref(),
            Some(&b"{two"[..])
        );

        // custom_pids.csv: the damaged file stays until the next save.
        let custom = dir.join("custom_pids.csv");
        for broken in [&b"\xff one"[..], b"\xff two", b"\xff three", b"\xff three"] {
            std::fs::write(&custom, broken).unwrap();
            crate::custom_pids::load(&custom);
        }
        assert_eq!(
            read(&damaged_copy(&custom)).as_deref(),
            Some(&b"\xff three"[..])
        );
        assert_eq!(
            read(&older_copy(&custom, 1)).as_deref(),
            Some(&b"\xff two"[..])
        );
        assert_eq!(
            read(&older_copy(&custom, 2)).as_deref(),
            Some(&b"\xff one"[..])
        );
        std::fs::write(&custom, b"\xff four").unwrap();
        crate::custom_pids::load(&custom);
        assert_eq!(
            read(&damaged_copy(&custom)).as_deref(),
            Some(&b"\xff four"[..])
        );
        assert_eq!(
            read(&older_copy(&custom, 2)).as_deref(),
            Some(&b"\xff two"[..])
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_unreadable_car_is_kept_before_the_next_save_drops_it() {
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("garage.json");
        let file = r#"{ "version": 2, "cars": [
            { "vin": "WVWZZZ1JZ3W000001", "name": "Golf" },
            { "vin": "WBAAA00000A000002", "trips": [ { "distanceKm": null } ] }
        ] }"#;
        std::fs::write(&path, file).unwrap();
        let cars = load(&path).unwrap();
        assert_eq!(cars.len(), 1);
        save(&path, &cars).unwrap();
        let kept = std::fs::read_to_string(damaged_copy(&path)).unwrap();
        assert!(kept.contains("WBAAA00000A000002"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_garage_that_cannot_be_opened_is_not_an_empty_one() {
        // A folder in its place: there, but not readable as a file.
        let dir = std::env::temp_dir().join(format!("caruspex-garage-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(load(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ids_differ() {
        assert_ne!(new_id(), new_id());
        assert_eq!(new_id().len(), 36);
    }

    #[test]
    fn vin_car_gets_deterministic_car_id_and_keeps_it_on_disk() {
        let (cars, lost) = parse(QT_FILE);
        assert!(!lost);
        assert_eq!(cars.len(), 1);
        assert_eq!(cars[0].id, legacy_car_id("WVWZZZ1JZ3W000001"));
        assert_eq!(cars[0].id, "car-54c477b3a4d5");
        assert_eq!(cars[0].vin, "WVWZZZ1JZ3W000001");
        assert_eq!(cars[0].vin_source, "obd");
        assert_ne!(cars[0].id, cars[0].vin);
        let text = serialise(&cars);
        assert!(text.contains("\"id\": \"car-54c477b3a4d5\""));
        assert!(!text.contains("fingerprint"));
        assert!(!text.contains("dedicatedAdapters"));
        let (again, lost2) = parse(&text);
        assert!(!lost2);
        assert_eq!(again[0].id, cars[0].id);
    }

    #[test]
    fn legacy_id_is_the_same_for_the_same_normalised_vin() {
        assert_eq!(
            legacy_car_id(" wvwzzz1jz3w000001 "),
            legacy_car_id("WVWZZZ1JZ3W000001")
        );
        assert!(legacy_car_id("WVWZZZ1JZ3W000001").starts_with("car-"));
        assert_eq!(legacy_car_id("WVWZZZ1JZ3W000001").len(), 16);
        let fresh = new_car_id();
        assert!(fresh.starts_with("car-"));
        assert_eq!(fresh.len(), 16);
    }

    #[test]
    fn car_without_vin_survives_with_id_fingerprint_and_dedicated_adapter() {
        let json = r#"{
            "version": 2,
            "cars": [
                {
                    "id": "e350-1999",
                    "vin": "",
                    "name": "1999 E-350",
                    "fingerprint": {
                        "protocol": "1",
                        "pidBitmaps": ["BF9FB910"],
                        "supportedMonitors": ["Misfire", "Fuel System"],
                        "compressionIgnition": false,
                        "o2Layout": "13:03",
                        "obdStandard": 1
                    },
                    "dedicatedAdapters": [
                        { "kind": "ble", "device": "66:1E:11:F3:40:B6" }
                    ]
                },
                { "name": "neither id nor vin" }
            ]
        }"#;
        let (cars, lost) = parse(json);
        assert!(!lost);
        assert_eq!(cars.len(), 1);
        let car = &cars[0];
        assert!(car.id.starts_with("car-"));
        assert_eq!(car.id.len(), 16);
        assert_ne!(car.id, "e350-1999");
        assert_eq!(car.vin, "");
        assert_eq!(car.dedicated_adapters.len(), 1);
        let fp = car.fingerprint.as_ref().unwrap();
        assert_eq!(fp.protocol, "1");
        assert_eq!(fp.pid_bitmaps, vec!["BF9FB910"]);
        assert_eq!(fp.obd_standard, Some(1));
        let text = serialise(&cars);
        assert!(text.contains(&format!("\"id\": \"{}\"", car.id)));
        let (again, lost2) = parse(&text);
        assert!(!lost2);
        assert_eq!(again, cars);
    }

    #[test]
    fn duplicate_ids_do_not_drop_or_merge_cars() {
        let json = r#"{
            "version": 2,
            "cars": [
                { "id": "dup-1", "vin": "", "name": "Van A" },
                { "id": "dup-1", "vin": "", "name": "Van B" }
            ]
        }"#;
        let (cars, lost) = parse(json);
        assert!(!lost);
        assert_eq!(cars.len(), 2);
        assert!(cars[0].id.starts_with("car-"));
        assert_eq!(cars[0].id.len(), 16);
        assert_ne!(cars[1].id, cars[0].id);
        assert!(cars[1].id.starts_with("car-"));
        assert!(!cars[1].id.is_empty());
    }

    #[test]
    fn identical_vinless_fingerprints_get_distinct_ids() {
        let json = r#"{
            "version": 2,
            "cars": [
                {
                    "id": "van-a",
                    "vin": "",
                    "name": "E-350 A",
                    "fingerprint": { "protocol": "1", "pidBitmaps": ["BF9FB910"] }
                },
                {
                    "id": "van-b",
                    "vin": "",
                    "name": "E-350 B",
                    "fingerprint": { "protocol": "1", "pidBitmaps": ["BF9FB910"] }
                }
            ]
        }"#;
        let (cars, lost) = parse(json);
        assert!(!lost);
        assert_eq!(cars.len(), 2);
        assert!(cars[0].id.starts_with("car-"));
        assert_eq!(cars[0].id.len(), 16);
        assert_ne!(cars[0].id, cars[1].id);
        let seed = identity_seed("", "", cars[0].fingerprint.as_ref()).unwrap();
        assert_eq!(cars[0].id, id_from_seed(&seed, 1));
        assert_eq!(cars[1].id, id_from_seed(&seed, 2));
    }

    #[test]
    fn same_seed_collision_ids_are_independent_of_file_order() {
        let car_early = r#"{
            "id": "van-early",
            "vin": "",
            "name": "E-350 B",
            "firstSeen": "2026-01-10T08:00:00Z",
            "fingerprint": { "protocol": "1", "pidBitmaps": ["BF9FB910"] }
        }"#;
        let car_late = r#"{
            "id": "van-late",
            "vin": "",
            "name": "E-350 A",
            "firstSeen": "2026-02-15T08:00:00Z",
            "fingerprint": { "protocol": "1", "pidBitmaps": ["BF9FB910"] }
        }"#;
        let order1 = format!(r#"{{ "version": 2, "cars": [{car_early}, {car_late}] }}"#);
        let order2 = format!(r#"{{ "version": 2, "cars": [{car_late}, {car_early}] }}"#);
        let (cars1, lost1) = parse(&order1);
        let (cars2, lost2) = parse(&order2);
        assert!(!lost1 && !lost2);
        let id_early_1 = &cars1.iter().find(|c| c.name == "E-350 B").unwrap().id;
        let id_late_1 = &cars1.iter().find(|c| c.name == "E-350 A").unwrap().id;
        let id_early_2 = &cars2.iter().find(|c| c.name == "E-350 B").unwrap().id;
        let id_late_2 = &cars2.iter().find(|c| c.name == "E-350 A").unwrap().id;
        assert_eq!(id_early_1, id_early_2);
        assert_eq!(id_late_1, id_late_2);
        assert_ne!(id_early_1, id_late_1);
        let seed = identity_seed("", "", cars1[0].fingerprint.as_ref()).unwrap();
        assert_eq!(id_early_1, &id_from_seed(&seed, 1));
        assert_eq!(id_late_1, &id_from_seed(&seed, 2));
    }

    fn tank_car(extra: &str) -> String {
        format!(
            r#"{{ "version": 2, "cars": [ {{ "id": "car-000000000001", "vin": "", "name": "Van"{extra} }} ] }}"#
        )
    }

    #[test]
    fn engine_fuel_and_displacement_survive_a_round_trip_and_bad_ones_are_dropped() {
        let (cars, lost) = parse(&tank_car(r#", "engineFuel": 2, "displacementLitres": 6.8"#));
        assert!(!lost);
        assert_eq!(cars[0].engine_fuel, Some(2));
        assert_eq!(cars[0].displacement_litres, Some(6.8));
        let text = serialise(&cars);
        assert!(text.contains("\"engineFuel\": 2"));
        assert!(text.contains("\"displacementLitres\": 6.8"));
        let (again, _) = parse(&text);
        assert_eq!(again, cars);

        let (plain, _) = parse(&tank_car(""));
        assert_eq!(plain[0].engine_fuel, None);
        assert_eq!(plain[0].displacement_litres, None);
        let text = serialise(&plain);
        assert!(!text.contains("engineFuel"));
        assert!(!text.contains("displacementLitres"));

        for extra in [
            r#", "engineFuel": 0"#,
            r#", "engineFuel": 3"#,
            r#", "engineFuel": "2""#,
            r#", "engineFuel": 1.5"#,
        ] {
            let (cars, lost) = parse(&tank_car(extra));
            assert!(!lost, "{extra}");
            assert_eq!(cars.len(), 1, "{extra}");
            assert_eq!(cars[0].engine_fuel, None, "{extra}");
        }
        for extra in [
            r#", "displacementLitres": 0"#,
            r#", "displacementLitres": -2"#,
            r#", "displacementLitres": 9"#,
            r#", "displacementLitres": "2.0""#,
        ] {
            let (cars, lost) = parse(&tank_car(extra));
            assert!(!lost, "{extra}");
            assert_eq!(cars.len(), 1, "{extra}");
            assert_eq!(cars[0].displacement_litres, None, "{extra}");
        }
    }

    #[test]
    fn fuel_gauge_limits_survive_a_round_trip_and_bad_ones_are_dropped() {
        let keys = [
            "fuel_gauge_stops_at_percent:012F",
            "fuel_reliable_from_percent:012F",
        ];
        let read = |car: &GarageCar| {
            [
                car.fuel_gauge_stops_at_percent,
                car.fuel_reliable_from_percent,
            ]
        };
        let (cars, lost) = parse(&tank_car(
            r#", "fuel_gauge_stops_at_percent:012F": 90, "fuel_reliable_from_percent:012F": 0"#,
        ));
        assert!(!lost);
        assert_eq!(read(&cars[0]), [Some(90.0), Some(0.0)]);
        let text = serialise(&cars);
        for key in keys {
            assert!(text.contains(key), "{key}");
        }
        assert_eq!(parse(&text).0, cars);

        let (plain, _) = parse(&tank_car(""));
        assert_eq!(read(&plain[0]), [None, None]);
        let text = serialise(&plain);
        for key in keys {
            assert!(!text.contains(key), "{key}");
        }

        for (i, key) in keys.iter().enumerate() {
            let other = 1 - i;
            let (cars, _) = parse(&tank_car(&format!(r#", "{key}": 99.5"#)));
            assert_eq!(read(&cars[0])[i], Some(99.5));
            assert_eq!(read(&cars[0])[other], None);
            for bad in ["-1", "100", "\"90\"", "null", "true"] {
                let (cars, lost) = parse(&tank_car(&format!(r#", "{key}": {bad}"#)));
                assert!(!lost, "{key}: {bad}");
                assert_eq!(read(&cars[0]), [None, None], "{key}: {bad}");
            }
        }
    }

    #[test]
    fn tank_size_survives_a_round_trip_and_is_left_out_when_undefined() {
        let (cars, lost) = parse(&tank_car(
            r#", "tankLitres": 132.5, "tankSizeSource": "user""#,
        ));
        assert!(!lost);
        assert_eq!(cars[0].tank_litres, Some(132.5));
        assert_eq!(cars[0].tank_size_source, Some(TankSizeSource::User));
        let text = serialise(&cars);
        assert!(text.contains("\"tankLitres\": 132.5"));
        assert!(text.contains("\"tankSizeSource\": \"user\""));
        let (again, lost) = parse(&text);
        assert!(!lost);
        assert_eq!(again, cars);

        let (derived, _) = parse(&tank_car(
            r#", "tankLitres": 70, "tankSizeSource": "derived""#,
        ));
        assert_eq!(derived[0].tank_size_source, Some(TankSizeSource::Derived));
        assert!(serialise(&derived).contains("\"tankSizeSource\": \"derived\""));

        // Cleared again: both fields are gone from the file.
        let mut cleared = cars.clone();
        cleared[0].tank_litres = None;
        cleared[0].tank_size_source = None;
        let text = serialise(&cleared);
        assert!(!text.contains("tankLitres"));
        assert!(!text.contains("tankSizeSource"));
    }

    #[test]
    fn a_garage_without_a_tank_size_loads_and_stays_without_one() {
        let (cars, lost) = parse(QT_FILE);
        assert!(!lost);
        assert_eq!(cars[0].tank_litres, None);
        assert_eq!(cars[0].tank_size_source, None);
        let text = serialise(&cars);
        assert!(!text.contains("tankLitres"));
        assert!(!text.contains("tankSizeSource"));
    }

    #[test]
    fn an_unusable_tank_size_is_undefined_and_the_car_is_kept() {
        for extra in [
            r#", "tankLitres": 0"#,
            r#", "tankLitres": -5"#,
            r#", "tankLitres": "60""#,
            r#", "tankLitres": null, "tankSizeSource": "user""#,
            r#", "tankSizeSource": "derived""#,
        ] {
            let (cars, lost) = parse(&tank_car(extra));
            assert!(!lost, "{extra}");
            assert_eq!(cars.len(), 1, "{extra}");
            assert_eq!(cars[0].tank_litres, None, "{extra}");
            assert_eq!(cars[0].tank_size_source, None, "{extra}");
        }
        // An unknown source keeps the size, without a source.
        let (cars, lost) = parse(&tank_car(
            r#", "tankLitres": 60, "tankSizeSource": "guessed""#,
        ));
        assert!(!lost);
        assert_eq!(cars[0].tank_litres, Some(60.0));
        assert_eq!(cars[0].tank_size_source, None);
    }
}

#[cfg(test)]
mod lookup_tables_tests {
    use super::*;

    #[test]
    fn a_garage_without_lookup_tables_loads_and_is_written_unchanged() {
        let (cars, lost) = parse(r#"{ "version": 2, "cars": [ { "id": "van", "name": "Van" } ] }"#);
        assert!(!lost);
        assert!(cars[0].lookup_tables.is_empty());
        let text = serialise(&cars);
        assert!(!text.contains("lookupTables"), "{text}");
    }

    #[test]
    fn lookup_tables_survive_a_round_trip() {
        let (mut cars, lost) =
            parse(r#"{ "version": 2, "cars": [ { "id": "van", "name": "Van" } ] }"#);
        assert!(!lost);
        cars[0].lookup_tables.insert(
            "fuel_level".to_string(),
            GarageLookupTable::from(vec![[0.0, 0.0], [64.0, 40.0], [255.0, 100.0]]),
        );
        cars[0].lookup_tables.insert(
            "passthrough".to_string(),
            GarageLookupTable::from(Vec::new()),
        );
        let text = serialise(&cars);
        assert!(
            text.contains("\"lookupTables\"") && text.contains("\"passthrough\": []"),
            "{text}"
        );
        let (again, lost) = parse(&text);
        assert!(!lost);
        assert_eq!(again[0].lookup_tables, cars[0].lookup_tables);

        // As written by hand, with fractions and negative points.
        let (hand, lost) = parse(
            r#"{ "cars": [ { "id": "van", "lookupTables": { "sender": [[0.5, 100], [4.5, -0.25]] } } ] }"#,
        );
        assert!(!lost);
        assert_eq!(
            hand[0].lookup_tables["sender"].points(),
            &[[0.5, 100.0], [4.5, -0.25]][..]
        );
    }

    #[test]
    fn malformed_lookup_tables_do_not_drop_the_car() {
        let (cars, lost) = parse(
            r#"{ "version": 2, "cars": [
                { "id": "null-tables", "name": "Null", "lookupTables": null },
                { "id": "str-tables", "name": "Str", "lookupTables": "not-an-object" },
                { "id": "mixed", "name": "Mixed", "lookupTables": {
                    "good": [[0, 0], [100, 100]],
                    "empty": [],
                    "triple": [[0, 0, 0]],
                    "a": "x",
                    "non_array": "nope",
                    "non_number": [["a", 1]]
                } }
            ] }"#,
        );
        assert!(!lost);
        assert_eq!(cars.len(), 3);
        assert!(cars[0].lookup_tables.is_empty());
        assert!(cars[1].lookup_tables.is_empty());
        assert_eq!(cars[2].lookup_tables.len(), 2);
        assert_eq!(
            cars[2].lookup_tables["good"].points(),
            &[[0.0, 0.0], [100.0, 100.0]][..]
        );
        assert!(cars[2].lookup_tables["empty"].points().is_empty());
    }

    #[test]
    fn lookup_tables_object_form_round_trips_and_skips_bad_interp() {
        let (cars, lost) = parse(
            r#"{ "version": 2, "cars": [ { "id": "van", "lookupTables": {
                "steps": { "points": [[0, 1], [0.7, 2], [0.9, 3]], "interp": "step" },
                "lin": { "points": [[0, 0], [1, 10]] },
                "bad_interp": { "points": [[0, 0]], "interp": "cubic" }
            } } ] }"#,
        );
        assert!(!lost);
        assert_eq!(cars[0].lookup_tables.len(), 2);
        assert_eq!(
            cars[0].lookup_tables["steps"].curve_kind(),
            caruspex_record::CurveKind::Step
        );
        assert_eq!(
            cars[0].lookup_tables["lin"].curve_kind(),
            caruspex_record::CurveKind::Linear
        );
        let text = serialise(&cars);
        let (again, lost) = parse(&text);
        assert!(!lost);
        assert_eq!(again[0].lookup_tables, cars[0].lookup_tables);
    }
}

#[cfg(test)]
mod fuel_source_garage_tests {
    use super::tests::QT_FILE;
    use super::*;

    #[test]
    fn fuel_source_round_trips_and_is_omitted_when_absent() {
        let (cars, lost) = parse(r#"{ "version": 2, "cars": [ { "id": "van", "name": "Van" } ] }"#);
        assert!(!lost);
        assert!(cars[0].fuel_source.is_none());
        let text = serialise(&cars);
        assert!(!text.contains("fuelSource"), "{text}");

        let mut cars = cars;
        cars[0].fuel_source = Some(GarageFuelSource {
            pack: "ford-e-series-1999-pwm".into(),
            name: "Fuel level".into(),
            header: "C410F1".into(),
            request: "2216C1".into(),
            response: String::new(),
            unit: "%".into(),
            source: "David Lang, measurement on his own 1999 Ford E-350 V10 (J1850 PWM, C410F1)"
                .into(),
            unconfirmed: false,
            other_models: false,
            enabled: true,
            needs_confirmation: false,
            standard: false,
        });
        let text = serialise(&cars);
        assert!(text.contains("fuelSource"), "{text}");
        assert!(
            !text.contains(r#""key""#),
            "must not store positional key: {text}"
        );
        let (again, lost) = parse(&text);
        assert!(!lost);
        assert_eq!(again[0].fuel_source, cars[0].fuel_source);
    }

    #[test]
    fn damaged_fuel_source_does_not_drop_the_car() {
        let (cars, lost) = parse(
            r#"{ "version": 2, "cars": [
                { "id": "str", "name": "Str", "fuelSource": "broken" },
                { "id": "num", "name": "Num", "fuelSource": 42 },
                { "id": "bad-field", "name": "Bad", "fuelSource": { "request": "2216C1", "enabled": "yes" } },
                { "id": "empty-req", "name": "Empty", "fuelSource": { "request": "" } },
                { "id": "legacy-key", "name": "Legacy", "fuelSource": { "pack": "ford-e-series-1999-pwm", "key": 999, "name": "Fuel level", "header": "C410F1", "request": "2216C1", "unit": "%", "source": "test" } }
            ] }"#,
        );
        assert!(!lost);
        assert_eq!(cars.len(), 5);
        assert!(cars[0].fuel_source.is_none());
        assert!(cars[1].fuel_source.is_none());
        assert!(cars[2].fuel_source.is_none());
        assert!(cars[3].fuel_source.is_none());
        assert_eq!(
            cars[4].fuel_source.as_ref().map(|f| f.request.as_str()),
            Some("2216C1")
        );
    }

    #[test]
    fn a_file_without_the_list_of_cars_is_a_damaged_one() {
        assert!(parse(&QT_FILE.replacen("\"cars\"", "\"cbrs\"", 1)).1);
        assert!(!parse(r#"{ "version": 2, "cars": [] }"#).1);
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig {
            rng_seed: proptest::test_runner::RngSeed::Fixed(23),
            failure_persistence: None,
            ..proptest::prelude::ProptestConfig::default()
        })]

        /// A file cut short, with a changed byte or with a piece of itself
        /// in the wrong place: never a panic, a file that ends early is
        /// always kept, and what was read comes back the same.
        #[test]
        fn a_damaged_file_is_read_or_kept(at in 0usize..QT_FILE.len(), byte in 0x20u8..0x7F, from in 0usize..QT_FILE.len(), length in 0usize..200, how in 0u8..3) {
            let whole = QT_FILE.as_bytes();
            let mut bytes = whole.to_vec();
            match how {
                0 => bytes.truncate(at),
                1 => bytes[at] = byte,
                _ => {
                    let piece = whole[from..(from + length).min(whole.len())].to_vec();
                    bytes.splice(at..at, piece);
                }
            }
            let text = String::from_utf8(bytes).unwrap();
            let (cars, lost) = parse(&text);
            if how == 0 {
                proptest::prop_assert!(lost && cars.is_empty());
            }
            let (again, lost_again) = parse(&serialise(&cars));
            proptest::prop_assert!(!lost_again);
            proptest::prop_assert_eq!(again, cars);
        }
    }
}

#[cfg(test)]
mod legacy_stand_in_tests {
    use super::*;

    fn stages<'a>(cars: &'a [GarageCar], target: &str) -> &'a [GarageChainStage] {
        cars[0]
            .own_values
            .as_ref()
            .and_then(|own| own.chains.get(target))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// A small garage as 0.41.0 wrote it: stand-ins in the separate list, no chains.
    const GARAGE_0_41: &str = r#"{
    "version": 2,
    "cars": [
        {
            "id": "car-000000000001",
            "vin": "",
            "name": "Van",
            "ownValues": {
                "off": ["own|C410F1|2216C2|Oil"],
                "along": [],
                "standIns": [
                    { "pid": 47, "value": "own|C410F1|2216C1|Fuel", "always": false },
                    { "pid": 12, "value": "pack|ford|C410F1|221003|RPM", "always": true }
                ]
            }
        }
    ]
}"#;

    #[test]
    fn a_garage_from_0_41_0_gets_its_stand_ins_as_chain_stages() {
        let (cars, lost) = parse(GARAGE_0_41);
        assert!(!lost);
        let fuel = stages(&cars, "pid:012F");
        assert_eq!(fuel.len(), 1);
        assert_eq!(fuel[0].source, "own|C410F1|2216C1|Fuel");
        assert_eq!(fuel[0].stand_in_mode, "missing");
        assert!(!fuel[0].enabled);
        let rpm = stages(&cars, "pid:010C");
        assert_eq!(rpm.len(), 1);
        assert_eq!(rpm[0].source, "pack|ford|C410F1|221003|RPM");
        assert_eq!(rpm[0].stand_in_mode, "always");
        assert!(rpm[0].enabled);
        assert_eq!(
            cars[0].own_values.as_ref().unwrap().off,
            vec!["own|C410F1|2216C2|Oil"]
        );
        // Saved without the old list, and loading that again changes nothing.
        let text = serialise(&cars);
        assert!(!text.contains("standIns"), "{text}");
        assert_eq!(parse(&text).0, cars);
    }

    #[test]
    fn a_stand_in_comes_before_the_chain_of_its_pid_unless_the_chain_reads_it_already() {
        let file = r#"{ "version": 2, "cars": [ { "id": "car-000000000001", "name": "Van",
            "ownValues": {
                "standIns": [
                    { "pid": 47, "value": "own|C410F1|2216C1|Fuel", "always": true },
                    { "pid": 12, "value": "own|C410F1|221003|RPM", "always": true }
                ],
                "chains": {
                    "pid:012F": [ { "id": "smooth", "owner": "user", "formula": "INPUT()", "factor": 1, "offset": 0, "enabled": true } ],
                    "pid:010C": [ { "id": "rpm", "owner": "user", "source": "own|C410F1|221003|RPM", "factor": 1, "offset": 0, "enabled": false } ]
                }
            } } ] }"#;
        let (cars, lost) = parse(file);
        assert!(!lost);
        let fuel = stages(&cars, "pid:012F");
        assert_eq!(
            fuel.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            vec!["stand-in", "smooth"]
        );
        assert_eq!(fuel[0].source, "own|C410F1|2216C1|Fuel");
        // 0.42.0 did not add a stand-in whose value a stage of the chain already read.
        let rpm = stages(&cars, "pid:010C");
        assert_eq!(rpm.len(), 1);
        assert_eq!(rpm[0].id, "rpm");
    }

    #[test]
    fn a_detected_fuel_source_without_its_stage_gets_one_behind_no_stand_in() {
        let file = r#"{ "version": 2, "cars": [ { "id": "car-000000000001", "name": "Van",
            "fuelSource": { "pack": "ford", "name": "Fuel litres", "header": "C410F1", "request": "2216C2", "unit": "l", "source": "pack", "enabled": true },
            "ownValues": { "standIns": [ { "pid": 47, "value": "own|C410F1|2216C1|Fuel", "always": true } ] } } ] }"#;
        let (cars, lost) = parse(file);
        assert!(!lost);
        let fuel = stages(&cars, "pid:012F");
        assert_eq!(
            fuel.iter().map(|s| s.owner.as_str()).collect::<Vec<_>>(),
            vec!["fuel_detect", "user"]
        );
        assert_eq!(fuel[0].source, "pack|ford|C410F1|2216C2|Fuel litres");
        assert_eq!(fuel[0].formula, "INPUT() * 100 / car{TankCapacity}");
        // The stand-in of the owner wins over the detected source, as in 0.42.0.
        assert!(!fuel[0].enabled);
        assert_eq!(fuel[1].source, "own|C410F1|2216C1|Fuel");
    }
}
