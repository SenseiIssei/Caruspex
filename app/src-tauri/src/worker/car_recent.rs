// Recent fuel economy windows and the statistics of the drive, kept for each
// car of the Garage. Saved when leaving the car, disconnecting, closing the
// app and periodically; read back when the car is chosen again.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use caruspex_record::{RecentFuelWindows, SavedFuelInterval, SavedFuelWindows};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Worker;
use crate::measure::SavedStatistics;
use crate::settings::write_atomically;

const FILE_NAME: &str = "car_recent.json";
const VERSION: u32 = 1;
static FILE: Mutex<()> = Mutex::new(());

/// Seconds, kilometres and litres of one interval.
type Interval = [f64; 3];

/// serde_json reads a JSON number with its fast parser, which can be off by
/// one bit, unless its float_roundtrip feature is on. Writing each number as
/// text keeps every saved window and statistic exactly as it was in memory.
fn exact_number<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&v.to_string())
}

fn exact_number_back<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum NumberOrText {
        Number(f64),
        Text(String),
    }
    match NumberOrText::deserialize(d)? {
        NumberOrText::Number(v) => Ok(v),
        NumberOrText::Text(t) => t.parse().map_err(D::Error::custom),
    }
}

fn exact_interval<S: Serializer>(v: &Interval, s: S) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeTuple;
    let mut tuple = s.serialize_tuple(3)?;
    for x in v {
        tuple.serialize_element(&x.to_string())?;
    }
    tuple.end()
}

fn exact_interval_back<'de, D: Deserializer<'de>>(d: D) -> Result<Interval, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum NumberOrText {
        Number(f64),
        Text(String),
    }
    let parts = <[NumberOrText; 3]>::deserialize(d)?;
    let mut out = [0.0; 3];
    for (slot, part) in out.iter_mut().zip(parts) {
        *slot = match part {
            NumberOrText::Number(v) => v,
            NumberOrText::Text(t) => t.parse().map_err(D::Error::custom)?,
        };
    }
    Ok(out)
}

mod exact_intervals {
    use super::*;

    pub(super) fn serialize<S: Serializer>(v: &[Interval], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().map(Written))
    }

    struct Written<'a>(&'a Interval);

    impl Serialize for Written<'_> {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            exact_interval(self.0, s)
        }
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Interval>, D::Error> {
        struct One(Interval);

        impl<'de> Deserialize<'de> for One {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                exact_interval_back(d).map(One)
            }
        }
        Ok(Vec::<One>::deserialize(d)?
            .into_iter()
            .map(|one| one.0)
            .collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct SavedWindows {
    #[serde(with = "exact_intervals")]
    short: Vec<Interval>,
    #[serde(with = "exact_intervals")]
    recent: Vec<Interval>,
}

impl From<SavedFuelWindows> for SavedWindows {
    fn from(s: SavedFuelWindows) -> Self {
        let out = |v: Vec<SavedFuelInterval>| {
            v.into_iter()
                .map(|i| [i.seconds, i.distance_km, i.fuel_litres])
                .collect()
        };
        Self {
            short: out(s.short),
            recent: out(s.recent),
        }
    }
}

impl From<SavedWindows> for SavedFuelWindows {
    fn from(s: SavedWindows) -> Self {
        let back = |v: Vec<Interval>| {
            v.into_iter()
                .map(|[seconds, distance_km, fuel_litres]| SavedFuelInterval {
                    seconds,
                    distance_km,
                    fuel_litres,
                })
                .collect()
        };
        Self {
            short: back(s.short),
            recent: back(s.recent),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct SavedCar {
    version: u32,
    windows: SavedWindows,
    #[serde(default, with = "exact_statistics")]
    statistics: Option<SavedStatistics>,
}

/// The statistics of a car, with every decimal number written as text.
#[derive(Serialize, Deserialize)]
struct ExactStatistics {
    fuel: i32,
    #[serde(
        serialize_with = "exact_number",
        deserialize_with = "exact_number_back"
    )]
    displacement_litres: f64,
    #[serde(
        serialize_with = "exact_number",
        deserialize_with = "exact_number_back"
    )]
    distance_km: f64,
    #[serde(
        serialize_with = "exact_number",
        deserialize_with = "exact_number_back"
    )]
    fuel_litres: f64,
    #[serde(
        serialize_with = "exact_number",
        deserialize_with = "exact_number_back"
    )]
    engine_seconds: f64,
    source: i32,
}

impl From<&SavedStatistics> for ExactStatistics {
    fn from(s: &SavedStatistics) -> Self {
        Self {
            fuel: s.fuel,
            displacement_litres: s.displacement_litres,
            distance_km: s.distance_km,
            fuel_litres: s.fuel_litres,
            engine_seconds: s.engine_seconds,
            source: s.source,
        }
    }
}

impl From<ExactStatistics> for SavedStatistics {
    fn from(s: ExactStatistics) -> Self {
        Self {
            fuel: s.fuel,
            displacement_litres: s.displacement_litres,
            distance_km: s.distance_km,
            fuel_litres: s.fuel_litres,
            engine_seconds: s.engine_seconds,
            source: s.source,
        }
    }
}

mod exact_statistics {
    use super::*;

    pub(super) fn serialize<S: Serializer>(
        v: &Option<SavedStatistics>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        v.as_ref().map(ExactStatistics::from).serialize(s)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<SavedStatistics>, D::Error> {
        Ok(Option::<ExactStatistics>::deserialize(d)?.map(SavedStatistics::from))
    }
}

type Cars = BTreeMap<String, SavedCar>;

pub(crate) fn path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE_NAME)
}

fn load_all(path: &Path) -> Result<Cars, String> {
    match std::fs::read(path) {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(cars) => Ok(cars),
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                crate::garage::keep_damaged(path)
                    .map(|_| Cars::new())
                    .map_err(|copy| {
                        format!("{}: {copy}", crate::garage::damaged_copy(path).display())
                    })
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Cars::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn change(path: &Path, edit: impl FnOnce(&mut Cars)) -> Result<(), String> {
    let _one = FILE.lock().map_err(|e| e.to_string())?;
    let before = load_all(path)?;
    let mut cars = before.clone();
    edit(&mut cars);
    if cars == before {
        return Ok(());
    }
    let done = if cars.is_empty() {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    } else {
        serde_json::to_vec(&cars)
            .map_err(|e| e.to_string())
            .and_then(|text| write_atomically(path, &text))
    };
    done.map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn only_cars(config_dir: &Path, is_there: impl Fn(&str) -> bool) {
    let p = path(config_dir);
    if p.exists()
        && let Err(e) = change(&p, |cars| cars.retain(|id, _| is_there(id)))
    {
        eprintln!("{e}");
    }
}

/// Persistent recent data of each car. The worker only uses this interface,
/// so a window buffer can take over the storage of the windows.
trait CarRecentStorage: Send {
    fn read(&self, car: &str) -> Result<Option<SavedCar>, String>;
    fn write(&self, car: &str, saved: SavedCar) -> Result<(), String>;
}

struct JsonFile(PathBuf);

impl CarRecentStorage for JsonFile {
    fn read(&self, car: &str) -> Result<Option<SavedCar>, String> {
        let _one = FILE.lock().map_err(|e| e.to_string())?;
        let saved = load_all(&self.0)?.remove(car);
        match saved {
            Some(s) if s.version != VERSION => Err(format!(
                "{}: unknown version {}",
                self.0.display(),
                s.version
            )),
            other => Ok(other),
        }
    }

    fn write(&self, car: &str, saved: SavedCar) -> Result<(), String> {
        change(&self.0, |cars| {
            let empty = saved.windows == SavedWindows::default() && saved.statistics.is_none();
            if empty && !cars.contains_key(car) {
                return;
            }
            if let Some(old) = cars.get(car)
                && old.version != VERSION
            {
                eprintln!("{}: unknown version {}", self.0.display(), old.version);
                return;
            }
            cars.insert(car.to_string(), saved);
        })
    }
}

/// The car whose recent data is in memory now.
struct Owner {
    car: String,
    pretend: bool,
    /// False when the saved data could not be read: it must not be overwritten.
    writable: bool,
}

#[derive(Default)]
pub(super) struct CarRecent {
    storage: Option<Box<dyn CarRecentStorage>>,
    owner: Option<Owner>,
}

impl CarRecent {
    pub(super) fn keep_in(&mut self, config_dir: Option<&Path>) {
        self.storage =
            config_dir.map(|dir| Box::new(JsonFile(path(dir))) as Box<dyn CarRecentStorage>);
        self.owner = None;
    }
}

fn empty_statistics(s: &SavedStatistics) -> bool {
    s.distance_km == 0.0 && s.fuel_litres == 0.0 && s.engine_seconds == 0.0
}

impl Worker {
    fn car_recent_pretend(&self) -> bool {
        matches!(self.route.kind.as_str(), "demo" | "replay")
    }

    /// Writes the recent data in memory under the car it belongs to.
    pub(super) fn save_car_recent(&mut self) {
        let Some(owner) = &self.car_recent.owner else {
            return;
        };
        if owner.pretend || !owner.writable || self.is_deleted(&owner.car) {
            return;
        }
        let Some(storage) = &self.car_recent.storage else {
            return;
        };
        let statistics = match self.sink.car_statistics() {
            Ok(s) => s.filter(|s| !empty_statistics(s)),
            Err(e) => {
                // Keep what was saved before rather than losing the statistics.
                eprintln!("statistics: {e}");
                return;
            }
        };
        let saved = SavedCar {
            version: VERSION,
            windows: self.fuel_totals.integrator.save_recent_windows().into(),
            statistics,
        };
        if let Err(e) = storage.write(&owner.car, saved) {
            eprintln!("{e}");
        }
    }

    /// Reads back the recent data of the chosen car. \`add_current\`: the car
    /// of this connection was just recognised, and its statistics so far stay.
    pub(super) fn restore_car_recent(&mut self, add_current: bool) {
        self.car_recent.owner = None;
        if self.own.car.is_empty() {
            return;
        }
        let car = self.own.car.clone();
        let pretend = self.car_recent_pretend();
        let mut writable = true;
        if !pretend
            && !self.is_deleted(&car)
            && let Some(storage) = &self.car_recent.storage
        {
            match storage.read(&car) {
                Ok(Some(saved)) => {
                    if let Err(e) = self
                        .fuel_totals
                        .integrator
                        .restore_recent_windows(saved.windows.into())
                    {
                        eprintln!("{e}");
                        self.fuel_totals.integrator.reset_recent();
                    }
                    if let Some(statistics) = saved.statistics
                        && let Err(e) = self.sink.restore_car_statistics(statistics, add_current)
                    {
                        eprintln!("statistics: {e}");
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    eprintln!("{e}");
                    writable = false;
                }
            }
        }
        self.car_recent.owner = Some(Owner {
            car,
            pretend,
            writable,
        });
    }

    /// The recent data was saved and cleared when the connection ended.
    pub(super) fn car_recent_cleared(&mut self) {
        self.car_recent.owner = None;
    }

    /// A connection is ready. Restores what the last disconnect cleared, or
    /// separates a demo or recording from the real car.
    pub(super) fn car_recent_connected(&mut self) {
        if self.own.car.is_empty() {
            return;
        }
        let pretend = self.car_recent_pretend();
        if let Some(owner) = &self.car_recent.owner {
            if owner.car == self.own.car && owner.pretend == pretend {
                return;
            }
            self.save_car_recent();
            self.fuel_totals.integrator.reset_recent();
            self.sink.forget_car_statistics();
        }
        self.ensure_fuel_totals_loaded();
        self.restore_car_recent(true);
    }

    /// The fuel integrator was replaced because real data changed to a demo
    /// or recording, or back.
    pub(super) fn car_recent_prepare_mode_change(&mut self) {
        let pretend = self.car_recent_pretend();
        if self
            .car_recent
            .owner
            .as_ref()
            .is_some_and(|o| o.car == self.own.car && o.pretend != pretend)
        {
            self.save_car_recent();
        }
    }

    pub(super) fn car_recent_mode_changed(&mut self) {
        if self.car_recent.owner.is_some() {
            self.sink.forget_car_statistics();
            self.restore_car_recent(false);
        }
    }

    /// The user reset the recent windows of a car. If that car's data is not
    /// in memory, the saved windows are removed so they do not come back.
    pub(super) fn forget_saved_recent_windows(&mut self, car: &str) {
        if car.is_empty() {
            return;
        }
        let pretend = self.car_recent_pretend();
        if car == self.own.car {
            if pretend {
                return;
            }
            if self.car_recent.owner.as_ref().is_some_and(|o| o.car == car) {
                self.save_car_recent();
                return;
            }
        }
        self.forget_saved_part(car, true);
    }

    /// The user reset the drive statistics.
    pub(super) fn forget_saved_statistics(&mut self) {
        let car = self.own.car.clone();
        if car.is_empty() || self.car_recent_pretend() {
            return;
        }
        if self.car_recent.owner.as_ref().is_some_and(|o| o.car == car) {
            self.save_car_recent();
        } else {
            self.forget_saved_part(&car, false);
        }
    }

    fn forget_saved_part(&mut self, car: &str, windows: bool) {
        let Some(storage) = &self.car_recent.storage else {
            return;
        };
        match storage.read(car) {
            Ok(Some(mut saved)) => {
                if windows {
                    saved.windows = SavedWindows::default();
                } else {
                    saved.statistics = None;
                }
                if let Err(e) = storage.write(car, saved) {
                    eprintln!("{e}");
                }
            }
            Ok(None) => {}
            Err(e) => eprintln!("{e}"),
        }
    }

    /// The garage no longer has the car whose recent data is in memory.
    pub(super) fn car_recent_garage_changed(&mut self) {
        if self
            .car_recent
            .owner
            .as_ref()
            .is_some_and(|o| self.is_deleted(&o.car))
        {
            if let Some(owner) = &mut self.car_recent.owner {
                owner.writable = false;
            }
            self.sink.forget_car_statistics();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_recent_data_reads_back_bit_for_bit() {
        let odd = |x: f64| f64::from_bits(x.to_bits() + 1);
        let windows = SavedWindows {
            short: vec![[1.0, odd(0.02), 0.0020000000000000018]],
            recent: vec![[10.0, odd(0.2), 0.020000000000000018], [10.0, 0.2, 0.02]],
        };
        let statistics = SavedStatistics {
            fuel: 1,
            displacement_litres: 6.8,
            distance_km: odd(2.0),
            fuel_litres: odd(0.2),
            engine_seconds: odd(100.0),
            source: 1,
        };
        let saved = SavedCar {
            version: VERSION,
            windows: windows.clone(),
            statistics: Some(statistics.clone()),
        };
        let text = serde_json::to_vec(&saved).unwrap();
        let back: SavedCar = serde_json::from_slice(&text).unwrap();
        assert_eq!(back.windows, windows);
        assert_eq!(back.statistics, Some(statistics));

        let none = SavedCar {
            version: VERSION,
            windows: SavedWindows::default(),
            statistics: None,
        };
        let back: SavedCar = serde_json::from_slice(&serde_json::to_vec(&none).unwrap()).unwrap();
        assert_eq!(back, none);
    }

    #[test]
    fn recent_data_saved_as_json_numbers_still_reads() {
        let text = br#"{"version":1,"windows":{"short":[[1.0,0.02,0.002]],"recent":[]},"statistics":{"fuel":1,"displacement_litres":6.8,"distance_km":2.0,"fuel_litres":0.2,"engine_seconds":100.0,"source":1}}"#;
        let back: SavedCar = serde_json::from_slice(text).unwrap();
        assert_eq!(back.windows.short, vec![[1.0, 0.02, 0.002]]);
        assert_eq!(back.statistics.unwrap().distance_km, 2.0);
    }
}
