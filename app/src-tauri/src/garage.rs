// The garage file (Garage.cpp): every car seen with its checks, trips, fuel
// log and service plan. The interface keeps the logic; here the file is read
// and written in the format and at the place of the Qt version, so existing
// garages load: garage.json in QStandardPaths::AppDataLocation, which is
// <data dir>/Caruspex/Caruspex (organisation and application name).
use std::collections::HashSet;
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
pub struct GarageCheck {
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
pub struct GarageTrip {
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
pub struct GarageFuel {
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
pub struct GarageService {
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
pub struct GarageScanUnit {
    pub id: String,
    pub name: String,
    pub part_number: String,
    pub software: String,
    pub read: bool,
    pub codes: Vec<String>,
    pub texts: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub old: Vec<String>,
}

/// A finished scan of all control units; a car keeps the last ones.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GarageScan {
    pub when: String,
    pub units: Vec<GarageScanUnit>,
}

/// A code of the last clearing and when it came back, empty while it has not.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GarageClearedCode {
    pub code: String,
    pub text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub back: String,
}

/// The last clearing of the fault memory, to see whether the repair holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GarageCleared {
    pub when: String,
    pub codes: Vec<GarageClearedCode>,
}

/// One component test (mode 06) over the stored readings: its limits and a
/// value per time, none where it had no result (state/limitHistory.ts).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GarageLimitTest {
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
pub struct GarageLimits {
    pub times: Vec<String>,
    pub tests: Vec<GarageLimitTest>,
}

/// One value on a board of the owner: which, in which form and size
/// (state/boards.ts knows the words).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GarageBoardTile {
    pub value: String,
    pub form: String,
    pub size: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GarageBoard {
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
    #[serde(skip_serializing_if = "Vec::is_empty")]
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

impl CarFingerprint {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GarageCar {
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleared: Option<GarageCleared>,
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
}

#[derive(Serialize, Deserialize)]
struct GarageFile {
    #[serde(default)]
    version: i32,
    #[serde(default)]
    cars: Vec<serde_json::Value>,
}

/// Where the Qt version keeps the garage. CARUSPEX_GARAGE lets tests and
/// screenshots use their own.
pub fn garage_path(data_dir: &Path) -> PathBuf {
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
pub fn legacy_car_id(vin: &str) -> String {
    let norm = vin.trim().to_ascii_uppercase();
    let digest = sha256(format!("caruspex-vin:{norm}").as_bytes());
    let mut hex = String::from("car-");
    for b in &digest[..6] {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

/// Fresh id for a new car: car- and 12 lowercase hex digits.
pub fn new_car_id() -> String {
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
pub fn identity_seed(vin: &str, vin_source: &str, fp: Option<&CarFingerprint>) -> Option<String> {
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

pub fn parse(data: &str) -> (Vec<GarageCar>, bool) {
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

pub fn serialise(cars: &[GarageCar]) -> String {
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
pub fn load(path: &Path) -> Result<Vec<GarageCar>, String> {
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
        std::fs::copy(path, damaged_copy(path)).map_err(|e| e.to_string())?;
    }
    Ok(cars)
}

/// garage.json -> garage.json.damaged (an older copy is replaced).
pub fn damaged_copy(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".damaged");
    PathBuf::from(name)
}

/// A damaged copy the user has been told about.
pub fn seen_copy(damaged: &Path) -> PathBuf {
    let mut name = damaged.as_os_str().to_owned();
    name.push(".seen");
    PathBuf::from(name)
}

/// The damaged copy the garage page has to tell about.
pub fn damaged_notice(path: &Path) -> Option<PathBuf> {
    Some(damaged_copy(path)).filter(|copy| copy.is_file())
}

/// The user has read the notice: the copy stays, under a name that is not
/// asked for again.
pub fn damaged_seen(path: &Path) -> Result<(), String> {
    let copy = damaged_copy(path);
    std::fs::rename(&copy, seen_copy(&copy)).map_err(|e| e.to_string())
}

pub fn save(path: &Path, cars: &[GarageCar]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    write_atomically(path, serialise(cars).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    const QT_FILE: &str = r#"{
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
}
