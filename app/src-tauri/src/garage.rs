// The garage file (Garage.cpp): every car seen with its checks, trips, fuel
// log and service plan. The interface keeps the logic; here the file is read
// and written in the format and at the place of the Qt version, so existing
// garages load: garage.json in QStandardPaths::AppDataLocation, which is
// <data dir>/Caruspex/Caruspex (organisation and application name).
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GarageCar {
    #[serde(default)]
    pub vin: String,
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

/// Parses the file; cars without a VIN and entries that are not objects are
/// dropped, like Garage::parse. The flag tells that a car was dropped because
/// its entry cannot be read.
pub fn parse(data: &str) -> (Vec<GarageCar>, bool) {
    let Ok(file) = serde_json::from_str::<GarageFile>(data) else {
        return (Vec::new(), true);
    };
    let mut cars = Vec::new();
    let mut lost = false;
    for value in file.cars {
        let is_car = value.is_object();
        let Ok(mut car) = serde_json::from_value::<GarageCar>(value) else {
            lost |= is_car;
            continue;
        };
        if car.vin.is_empty() {
            continue;
        }
        for s in &mut car.services {
            if s.id.is_empty() {
                s.id = new_id();
            }
        }
        cars.push(car);
    }
    (cars, lost)
}

pub fn serialise(cars: &[GarageCar]) -> String {
    let file = serde_json::json!({ "version": 2, "cars": cars });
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
}
