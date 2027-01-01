// What the functions over time of an own value hold (a total, a smoothed
// level) is kept for the car where the owner asked for it, and goes on at the
// next measurement, also after the app was closed. A file of its own beside
// the imported values: the interface writes the garage, the worker this one.
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use caruspex_record::CustomPid;
use serde::{Deserialize, Serialize};

use super::Worker;
use crate::settings::write_atomically;

const FILE_NAME: &str = "kept_values.json";
/// While measuring it is written this often, so that a crash or an empty
/// battery costs two minutes and not weeks.
const EVERY: Duration = Duration::from_secs(120);
/// Beyond this a value is not kept: a formula with many long windows.
const MAX_STATE: usize = 1 << 20;

/// The worker writes this file, and the garage takes out a car that is gone.
static FILE: Mutex<()> = Mutex::new(());

/// One value of a car. The keys of imported values are given anew with every
/// start, so it is found by what identifies it. With another equation the
/// state means nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptValue {
    name: String,
    request: String,
    header: String,
    equation: String,
    /// Seconds since 1970.
    saved: f64,
    state: String,
}

impl KeptValue {
    fn is_of(&self, pid: &CustomPid) -> bool {
        self.name == pid.name && self.request == pid.request && self.header == pid.header
    }
}

/// By the id of the car in the garage.
type Cars = BTreeMap<String, Vec<KeptValue>>;

/// The cars of the file; none when there is no file yet. `None` means that
/// the file is there and must not be written over: it cannot be read right
/// now, or it is damaged and could not be copied.
fn load(path: &Path) -> Option<Cars> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Cars::new()),
        // There, but not to be opened right now: nothing is written over it.
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return None;
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(cars) => Some(cars),
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            // What cannot be read would be gone with the next save: keep the
            // damaged file next to it, as for the garage and the settings
            // (docs/cra/requirements.md, Annex I part I 2(f)). Without the
            // copy the file stays as it is, and is tried again.
            match crate::garage::keep_damaged(path) {
                Ok(_) => Some(Cars::new()),
                Err(copy) => {
                    eprintln!("{}: {copy}", crate::garage::damaged_copy(path).display());
                    None
                }
            }
        }
    }
}

fn store(path: &Path, cars: &Cars) {
    let done = if cars.is_empty() {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    } else {
        serde_json::to_vec(cars)
            .map_err(|e| e.to_string())
            .and_then(|text| write_atomically(path, &text))
    };
    if let Err(e) = done {
        eprintln!("{}: {e}", path.display());
    }
}

/// Changes the file, when there is something to change.
fn change(path: &Path, edit: impl FnOnce(&mut Cars)) {
    let _one = FILE.lock();
    let Some(before) = load(path) else {
        return;
    };
    let mut cars = before.clone();
    edit(&mut cars);
    cars.retain(|_, values| !values.is_empty());
    if cars != before {
        store(path, &cars);
    }
}

/// Where the kept values are.
pub(crate) fn path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE_NAME)
}

/// Forgets the cars that are not in the garage any more.
pub(crate) fn only_cars(config_dir: &Path, is_there: impl Fn(&str) -> bool) {
    let path = path(config_dir);
    if path.exists() {
        change(&path, |cars| cars.retain(|id, _| is_there(id)));
    }
}

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

#[derive(Default)]
pub(super) struct Kept {
    /// None: nothing is written (tests).
    path: Option<PathBuf>,
    /// Read from the file and not taken up yet, by key.
    waiting: HashMap<i32, KeptValue>,
    /// `waiting` is what the file has for the values that hold nothing.
    looked: bool,
    written: Option<Instant>,
}

impl Kept {
    pub(super) fn keep_in(&mut self, config_dir: Option<&Path>) {
        self.path = config_dir.map(path);
    }
}

impl Worker {
    /// The values whose state is kept, when it is known which car this is.
    fn kept_pids(&self) -> Vec<CustomPid> {
        if self.kept.path.is_none() || self.own.car.is_empty() || self.is_deleted(&self.own.car) {
            return Vec::new();
        }
        let keys = self.active_car_kept().iter();
        keys.filter_map(|&key| self.find_custom(key))
            .chain(self.kept_stages())
            .collect()
    }

    /// Whether the owner wants anything of this car to go on, of its values
    /// or of the stages of its chains.
    pub(super) fn keeps_something(&self) -> bool {
        !self.active_car_kept().is_empty() || self.keeps_stages()
    }

    /// Writes down what the kept values hold now. Before anything that makes
    /// them forget it, and now and then while measuring.
    pub(super) fn put_by(&mut self) {
        self.kept.written = Some(Instant::now());
        self.kept.looked = false;
        self.kept.waiting.clear();
        if self.equation_state.is_empty() {
            return;
        }
        let elapsed = self.equation_state.elapsed_secs();
        let saved = now();
        let held: Vec<KeptValue> = self
            .kept_pids()
            .into_iter()
            .filter_map(|pid| {
                let state = self.equation_state.save(pid.key, elapsed)?;
                (state.len() <= MAX_STATE).then_some(KeptValue {
                    name: pid.name,
                    request: pid.request,
                    header: pid.header,
                    equation: pid.equation,
                    saved,
                    state,
                })
            })
            .collect();
        if let Some(path) = &self.kept.path
            && !held.is_empty()
        {
            change(path, |cars| {
                let values = cars.entry(self.own.car.clone()).or_default();
                for new in held {
                    let same = |v: &KeptValue| {
                        v.name == new.name && v.request == new.request && v.header == new.header
                    };
                    values.retain(|v| !same(v));
                    values.push(new);
                }
            });
        }
    }

    /// While measuring, every two minutes.
    pub(super) fn put_by_when_due(&mut self) {
        if !self.keeps_something() {
            return;
        }
        if self.kept.written.get_or_insert_with(Instant::now).elapsed() >= EVERY {
            self.put_by();
        }
    }

    /// Before a reading: what holds nothing yet goes on with what was kept.
    pub(super) fn take_up(&mut self) {
        if !self.keeps_something() {
            return;
        }
        if !self.kept.looked {
            self.kept.looked = true;
            self.kept.waiting.clear();
            let pids = self.kept_pids();
            let Some(path) = &self.kept.path else { return };
            let values = {
                let _one = FILE.lock();
                load(path)
                    .and_then(|mut cars| cars.remove(&self.own.car))
                    .unwrap_or_default()
            };
            for pid in pids {
                if self.equation_state.has(pid.key) {
                    continue;
                }
                let kept = values.iter().find(|v| v.is_of(&pid));
                if let Some(value) = kept.filter(|v| v.equation == pid.equation) {
                    self.kept.waiting.insert(pid.key, value.clone());
                }
            }
        }
        if self.kept.waiting.is_empty() {
            return;
        }
        let elapsed = self.equation_state.elapsed_secs();
        for (key, value) in self.kept.waiting.drain() {
            let gap = now() - value.saved;
            self.equation_state.restore(key, &value.state, elapsed, gap);
        }
    }

    /// The owner chose other values to keep, or this is another car. `was`
    /// is what was set before, `were_stages` the kept stages of then.
    pub(super) fn keep_others(&mut self, was: &super::OwnValues, were_stages: Vec<CustomPid>) {
        let same_car = was.car == self.own.car;
        let stages = self.kept_stages();
        if same_car && &was.keep == self.active_car_kept() && stages == were_stages {
            return;
        }
        self.kept.looked = false;
        // What ran for a few seconds before the car was known makes room for
        // what was kept, and there is only something kept where the owner
        // had asked for it before.
        let new: Vec<CustomPid> = self
            .kept_pids()
            .into_iter()
            .filter(|p| {
                !same_car
                    || !(was.keep.contains(&p.key) || were_stages.iter().any(|w| w.key == p.key))
            })
            .collect();
        let gone: Vec<CustomPid> = was
            .keep
            .iter()
            .filter(|k| same_car && !self.active_car_kept().contains(k))
            .filter_map(|&k| self.find_custom(k))
            .chain(
                were_stages
                    .into_iter()
                    .filter(|w| same_car && !stages.iter().any(|s| s.key == w.key)),
            )
            .collect();
        let Some(path) = &self.kept.path else { return };
        if new.is_empty() && gone.is_empty() {
            return;
        }
        let car = &self.own.car;
        let mut known = Vec::new();
        change(path, |cars| {
            if let Some(values) = cars.get_mut(car) {
                values.retain(|v| !gone.iter().any(|p| v.is_of(p)));
                known.clone_from(values);
            }
        });
        for pid in new {
            let kept = known.iter().find(|v| v.is_of(&pid));
            if kept.is_some_and(|v| v.equation == pid.equation) {
                self.equation_state.reset_pid(pid.key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garage::damaged_copy;

    /// A file of its own in the folder of the tests, removed afterwards
    /// together with its damaged copy.
    struct Files {
        dir: PathBuf,
        name: String,
    }

    impl Files {
        fn new(tag: &str) -> Self {
            Self {
                dir: std::env::temp_dir(),
                name: format!("caruspex-kept-{tag}-{}.json", std::process::id()),
            }
        }

        fn path(&self) -> PathBuf {
            self.dir.join(&self.name)
        }
    }

    impl Drop for Files {
        fn drop(&mut self) {
            let path = self.path();
            let damaged = damaged_copy(&path);
            for p in [
                path.clone(),
                damaged.clone(),
                crate::garage::seen_copy(&damaged),
                path.with_extension("tmp"),
            ] {
                if p.is_dir() {
                    let _ = std::fs::remove_dir(&p);
                } else if p.exists() {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }

    fn value(name: &str) -> KeptValue {
        KeptValue {
            name: name.into(),
            request: "2216C1".into(),
            header: "C410F1".into(),
            equation: "TOT(val{Fuel})".into(),
            saved: 1.0,
            state: "3".into(),
        }
    }

    fn add(name: &'static str) -> impl FnOnce(&mut Cars) {
        move |cars| cars.entry("car-a".into()).or_default().push(value(name))
    }

    #[test]
    fn a_missing_file_is_empty_and_leaves_no_damaged_copy() {
        let files = Files::new("missing");
        let path = files.path();
        assert_eq!(load(&path), Some(Cars::new()));
        change(&path, |_| {});
        assert!(!path.exists());
        assert!(!damaged_copy(&path).exists());
        // A first save writes the file and still no copy.
        change(&path, add("Fuel"));
        assert!(load(&path).unwrap().contains_key("car-a"));
        assert!(!damaged_copy(&path).exists());
    }

    #[test]
    fn a_damaged_file_is_kept_beside_it_and_the_next_save_starts_fresh() {
        let files = Files::new("damaged");
        let path = files.path();
        let copy = damaged_copy(&path);
        let whole =
            serde_json::to_vec(&Cars::from([("car-b".to_string(), vec![value("Old")])])).unwrap();
        // Cut off, no text at all, empty after a power cut, and another shape.
        for broken in [&whole[..whole.len() / 2], b"\xff\xfe{", b"", b"[]"] {
            let _ = std::fs::remove_file(&copy);
            std::fs::write(&path, broken).unwrap();
            assert_eq!(load(&path), Some(Cars::new()), "{broken:?}");
            assert_eq!(std::fs::read(&copy).unwrap(), broken);
            // Reading does not rewrite the damaged file.
            assert_eq!(std::fs::read(&path).unwrap(), broken);

            // The next save writes a fresh, whole file; the copy stays.
            change(&path, add("Fuel"));
            let saved: Cars = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            assert_eq!(saved["car-a"], vec![value("Fuel")]);
            assert_eq!(std::fs::read(&copy).unwrap(), broken);
            assert_eq!(load(&path), Some(saved));
        }
    }

    #[test]
    fn a_damaged_file_that_nothing_changes_is_left_as_it_is() {
        let files = Files::new("unchanged");
        let path = files.path();
        std::fs::write(&path, "{").unwrap();
        // Nothing to change: the damaged file is not removed either.
        change(&path, |_| {});
        assert_eq!(std::fs::read(&path).unwrap(), b"{");
        assert_eq!(std::fs::read(damaged_copy(&path)).unwrap(), b"{");
        // Every car gone, as after the garage dropped them: nothing is left
        // to write, so the damaged file is not removed.
        change(&path, |cars| cars.retain(|_, _| false));
        assert_eq!(std::fs::read(&path).unwrap(), b"{");
    }

    #[test]
    fn an_older_damaged_copy_moves_back() {
        let files = Files::new("older");
        let path = files.path();
        let copy = damaged_copy(&path);
        std::fs::write(&copy, "older damage").unwrap();
        std::fs::write(&path, "{newer").unwrap();
        assert_eq!(load(&path), Some(Cars::new()));
        assert_eq!(std::fs::read(&copy).unwrap(), b"{newer");
        let older = path.with_file_name(format!("{}.damaged.1", files.name));
        assert_eq!(std::fs::read(&older).unwrap(), b"older damage");
        std::fs::remove_file(&older).unwrap();
    }

    #[test]
    fn the_same_damaged_file_read_again_rotates_nothing() {
        let files = Files::new("same");
        let path = files.path();
        let copy = damaged_copy(&path);
        let older = path.with_file_name(format!("{}.damaged.1", files.name));
        std::fs::write(&copy, "older damage").unwrap();
        std::fs::write(&path, "{newer").unwrap();
        // Read again at every write, as long as nothing is saved.
        for _ in 0..5 {
            assert_eq!(load(&path), Some(Cars::new()));
        }
        assert_eq!(std::fs::read(&copy).unwrap(), b"{newer");
        assert_eq!(std::fs::read(&older).unwrap(), b"older damage");
        std::fs::remove_file(&older).unwrap();
    }

    #[test]
    fn a_damaged_file_that_cannot_be_copied_is_not_written_over() {
        let files = Files::new("nocopy");
        let path = files.path();
        let copy = damaged_copy(&path);
        std::fs::write(&path, "{").unwrap();
        // A folder in its place: the copy cannot be made.
        std::fs::create_dir(&copy).unwrap();
        assert_eq!(load(&path), None);
        change(&path, add("Fuel"));
        assert_eq!(std::fs::read(&path).unwrap(), b"{");
        std::fs::remove_dir(&copy).unwrap();
        // Once the copy can be made, it is kept and the save goes on.
        change(&path, add("Fuel"));
        assert_eq!(std::fs::read(&copy).unwrap(), b"{");
        assert!(load(&path).unwrap().contains_key("car-a"));
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_a_damaged_one() {
        let files = Files::new("folder");
        let path = files.path();
        // A folder in its place: there, but not readable as a file.
        std::fs::create_dir(&path).unwrap();
        assert_eq!(load(&path), None);
        change(&path, add("Fuel"));
        assert!(path.is_dir());
        assert!(!damaged_copy(&path).exists());
    }
}
