// Settings that are stored permanently (Settings.h/.cpp).
//
// The Qt version kept them in QSettings: on Windows the registry under
// HKCU\Software\Caruspex\Caruspex, on Linux ~/.config/Caruspex/Caruspex.conf,
// on macOS ~/Library/Preferences/com.caruspex.Caruspex.plist.
// Here they live in settings.json in the app's config folder; on the first
// start the old values are read once and carried over.
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use caruspex_i18n::l;
use serde::{Deserialize, Serialize};

use crate::garage::keep_damaged;
use crate::texts::args;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    // --- Connection ----------------------------------------------------------
    /// 0 means: try the usual baud rates.
    pub baud_override: i32,
    /// Order in which the protocols are tried. "kline" suits the A2, "can" the A4 B7.
    pub protocol_order: String,
    /// All timeouts are multiplied by this factor. Sluggish clones need more
    /// time, a good cable gets by with less.
    pub timeout_percent: i32,
    /// 0 standard (ATAT1), 1 faster on STN adapters only, 2 always ATAT2.
    pub adaptive_timing: i32,
    /// Last used port, so the selection doesn't start from scratch every time.
    pub last_port: String,
    pub auto_connect: bool,

    // --- Live values ---------------------------------------------------------
    /// Interval between two requests. Zero means: as fast as possible.
    pub poll_interval_ms: i32,
    /// How far back the charts reach.
    pub chart_window_seconds: i32,
    /// Seconds a trip stays paused after a lost link that will be retried.
    /// The same car coming back within this time continues the trip.
    pub trip_grace_seconds: i32,
    /// Manufacturer values that need the extended diagnostic session (the
    /// soot mass of the Volkswagen group diesels, for example) may switch the
    /// engine control unit into it while they are read, in pro mode only.
    /// Missing in older files means on.
    pub extended_session_values: bool,
    /// Ask for new fault codes every 30 seconds while values are read.
    /// Off until somebody wants it.
    pub watch_faults: bool,
    /// The driving mode reads new warnings aloud. Missing in older files
    /// means on.
    pub speak_warnings: bool,
    /// Android: a foreground service keeps the app running while it is not
    /// on the screen and something needs the connection, such as calibration
    /// collection or a started trip computer. Missing in older files means on.
    #[serde(default = "keep_running_for_older_files")]
    pub keep_running_in_background: bool,

    // --- Clearing ------------------------------------------------------------
    pub clear_attempts: i32,
    pub confirm_clear: bool,

    // --- K-Line --------------------------------------------------------------
    pub basic_setting_interval_ms: i32,
    pub kkl_ecu_address: i32,

    // --- Log -----------------------------------------------------------------
    pub log_raw: bool,
    pub log_to_file: bool,
    pub log_path: String,

    // --- Window --------------------------------------------------------------
    pub remember_geometry: bool,
    /// Ask GitHub for a newer version at start.
    pub check_updates: bool,
    /// The user answered the question whether to look for updates. Until
    /// then no request goes to GitHub, also on copies updated from versions
    /// before the question existed (the field is missing there).
    pub update_choice_made: bool,
    /// Install a newer version found at start without asking first (the
    /// signature is checked either way).
    pub auto_install_updates: bool,
    /// Send a report by itself when something fails (problem.rs). Off until
    /// somebody wants it.
    pub auto_report: bool,
    /// The offer to switch that on was made, after the first sent report.
    pub auto_report_asked: bool,

    // --- Language ------------------------------------------------------------
    /// "auto" follows the system language, otherwise a language code.
    pub language: String,
    /// Units on screen and on paper: "auto" goes by the region, otherwise
    /// "metric", "us" or "uk". Files and the core stay metric.
    pub units: String,
    /// "auto" or an ISO code such as "USD". Amounts are never converted.
    pub currency: String,
    /// "auto" follows the system's light or dark mode, otherwise "dark" or "light".
    pub appearance: String,

    // --- Mode ----------------------------------------------------------------
    /// Profi mode shows every page; beginners see the everyday ones. New
    /// installs start as beginners. A settings file from before the switch
    /// existed belongs to someone who already knew the full interface, so a
    /// missing value means Profi.
    #[serde(default = "pro_mode_for_older_files")]
    pub pro_mode: bool,
    /// The first-start assistant was shown (finished or skipped). A
    /// settings file from before it existed belongs to someone who already
    /// connected once, so a missing value means done.
    #[serde(default = "setup_done_for_older_files")]
    pub setup_done: bool,
    /// What may be written to a car, unlocked one by one (the keys of
    /// caruspex_link::writes). Empty in a new installation and after a reset
    /// of the settings.
    pub unlocked_writes: Vec<String>,

    // --- Accessibility ---------------------------------------------------------
    /// Stronger colours and borders, for weak eyes and bright sunlight.
    pub high_contrast: bool,
    /// Size of everything on screen in percent, 100 is normal.
    pub font_scale: i32,
}

fn keep_running_for_older_files() -> bool {
    true
}

fn pro_mode_for_older_files() -> bool {
    true
}

fn setup_done_for_older_files() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            baud_override: 0,
            protocol_order: "kline".into(),
            timeout_percent: 100,
            adaptive_timing: 0,
            last_port: String::new(),
            auto_connect: false,
            poll_interval_ms: 20,
            chart_window_seconds: 60,
            trip_grace_seconds: 180,
            extended_session_values: true,
            watch_faults: false,
            speak_warnings: true,
            keep_running_in_background: true,
            clear_attempts: 5,
            confirm_clear: true,
            basic_setting_interval_ms: 180,
            kkl_ecu_address: 0x01,
            log_raw: true,
            log_to_file: false,
            log_path: String::new(),
            remember_geometry: true,
            check_updates: true,
            update_choice_made: false,
            auto_install_updates: false,
            auto_report: false,
            auto_report_asked: false,
            language: "auto".into(),
            units: "auto".into(),
            currency: "auto".into(),
            appearance: "auto".into(),
            pro_mode: false,
            setup_done: false,
            unlocked_writes: Vec::new(),
            high_contrast: false,
            font_scale: 100,
        }
    }
}

impl AppSettings {
    /// Values from an older or hand-edited file could be nonsense. Better to
    /// clamp them than to divide by zero later.
    pub fn sanitized(mut self) -> Self {
        self.adaptive_timing = self.adaptive_timing.clamp(0, 2);
        self.unlocked_writes
            .retain(|key| caruspex_link::writes::WriteId::from_key(key).is_some());
        self.unlocked_writes.dedup();
        if self.appearance != "dark" && self.appearance != "light" {
            self.appearance = "auto".into();
        }
        if !caruspex_i18n::languages()
            .iter()
            .any(|i| i.code == self.language)
        {
            self.language = "auto".into();
        }
        if !["metric", "us", "uk"].contains(&self.units.as_str()) {
            self.units = "auto".into();
        }
        if self.currency.len() != 3 || !self.currency.bytes().all(|b| b.is_ascii_uppercase()) {
            self.currency = "auto".into();
        }
        self.timeout_percent = self.timeout_percent.clamp(25, 500);
        self.poll_interval_ms = self.poll_interval_ms.clamp(0, 5000);
        self.chart_window_seconds = self.chart_window_seconds.clamp(10, 3600);
        self.trip_grace_seconds = self.trip_grace_seconds.clamp(0, 3600);
        self.clear_attempts = self.clear_attempts.clamp(1, 20);
        self.basic_setting_interval_ms = self.basic_setting_interval_ms.clamp(50, 2000);
        self.font_scale = self.font_scale.clamp(80, 160);
        self
    }
}

pub(crate) fn settings_path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

/// Files that were there at the start but could not be opened (locked by a
/// backup or a virus scanner). What the program holds instead is empty or the
/// defaults, so they are not written over before the next start.
static UNREAD: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn unread() -> MutexGuard<'static, Vec<PathBuf>> {
    UNREAD.lock().unwrap_or_else(|e| e.into_inner())
}

/// The file, or `None` when there is none. A locked one is tried for a
/// moment, then it is noted as unread.
pub(crate) fn read_or_note(path: &Path) -> Result<Option<Vec<u8>>, std::io::Error> {
    let mut tries = 0;
    loop {
        match std::fs::read(path) {
            Ok(data) => {
                unread().retain(|p| p != path);
                return Ok(Some(data));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) if tries < 5 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(60));
            }
            Err(e) => {
                let mut list = unread();
                if !list.iter().any(|p| p == path) {
                    list.push(path.to_path_buf());
                }
                return Err(e);
            }
        }
    }
}

/// An error for a file that may not be changed, see [`UNREAD`].
pub(crate) fn may_write(path: &Path) -> Result<(), String> {
    if !unread().iter().any(|p| p == path) {
        return Ok(());
    }
    Err(args(
        l(
            "%1 ließ sich beim Start nicht öffnen. Damit nichts verloren geht, wird die Datei erst nach einem Neustart von Caruspex wieder geändert.",
            "%1 could not be opened at the start. So that nothing is lost, the file is not changed until Caruspex is restarted.",
        ),
        &[&path.display()],
    ))
}

/// Reads settings.json; on the very first start the values of the Qt version.
pub(crate) fn load_settings(config_dir: &Path) -> AppSettings {
    let path = settings_path(config_dir);
    match read_or_note(&path) {
        Ok(Some(text)) => {
            return serde_json::from_slice::<AppSettings>(&text)
                .unwrap_or_else(|_| replace_damaged(config_dir, &path))
                .sanitized();
        }
        Ok(None) => {}
        // There, but not to be opened right now: nothing is written over it,
        // and it is not a new install that needs the assistant.
        Err(_) => {
            return AppSettings {
                setup_done: true,
                ..AppSettings::default()
            }
            .sanitized();
        }
    }
    let values = legacy::read().unwrap_or_default().sanitized();
    // Written right away, so the migration runs once.
    let _ = save_settings(config_dir, &values);
    values
}

/// The defaults for a settings file that cannot be read. The old file stays
/// next to it as settings.json.damaged, and the window says so once
/// (docs/cra/requirements.md, Annex I part I 2(f)).
fn replace_damaged(config_dir: &Path, path: &Path) -> AppSettings {
    let values = AppSettings {
        // Not a new install: the notice comes instead of the assistant.
        setup_done: true,
        ..AppSettings::default()
    };
    // Written right away, so the next start does not find the damaged file
    // again; never without the copy.
    if keep_damaged(path).is_ok() {
        let _ = save_settings(config_dir, &values);
    }
    values
}

pub(crate) fn save_settings(config_dir: &Path, values: &AppSettings) -> Result<(), String> {
    std::fs::create_dir_all(config_dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(values).map_err(|e| e.to_string())?;
    write_atomically(&settings_path(config_dir), text.as_bytes())
}

/// Writes to a temporary file first, so a crash mid-write never leaves a
/// broken file behind (QSaveFile).
pub(crate) fn write_atomically(path: &Path, data: &[u8]) -> Result<(), String> {
    may_write(path)?;
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

/// The QSettings keys of the Qt version: (group, key).
pub(crate) mod legacy {
    // The Qt version never ran on a phone: nothing to take over there.
    #![cfg_attr(mobile, allow(dead_code))]
    use super::AppSettings;

    /// A value as QSettings stored it: number, flag or text.
    #[derive(Clone, Debug, PartialEq)]
    pub(crate) enum Value {
        /// The Windows registry and the macOS property list store numbers
        /// (and on macOS flags) as such; the Linux file holds everything as
        /// text.
        #[cfg_attr(not(any(windows, target_os = "macos", test)), allow(dead_code))]
        Int(i64),
        Text(String),
    }

    impl Value {
        fn int(&self) -> Option<i32> {
            match self {
                Value::Int(v) => i32::try_from(*v).ok(),
                Value::Text(t) => t.trim().parse().ok(),
            }
        }
        fn flag(&self) -> Option<bool> {
            match self {
                Value::Int(v) => Some(*v != 0),
                Value::Text(t) => match t.trim() {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => None,
                },
            }
        }
        fn text(&self) -> String {
            match self {
                Value::Int(v) => v.to_string(),
                Value::Text(t) => t.clone(),
            }
        }
    }

    /// The groups and the top level values the Qt version wrote.
    #[cfg(windows)]
    pub(crate) const GROUPS: [&str; 9] = [
        "verbindung",
        "messwerte",
        "loeschen",
        "kline",
        "protokoll",
        "fenster",
        "bordcomputer",
        "connect",
        "start",
    ];
    #[cfg(windows)]
    pub(crate) const VALUES: [&str; 2] = ["sprache", "erscheinungsbild"];

    /// Builds the settings from a lookup (group "" is the top level).
    pub(crate) fn from_lookup(get: impl Fn(&str, &str) -> Option<Value>) -> AppSettings {
        let mut v = AppSettings::default();
        let int = |g: &str, k: &str, d: i32| get(g, k).and_then(|x| x.int()).unwrap_or(d);
        let flag = |g: &str, k: &str, d: bool| get(g, k).and_then(|x| x.flag()).unwrap_or(d);
        let text = |g: &str, k: &str, d: &str| {
            get(g, k).map(|x| x.text()).unwrap_or_else(|| d.to_string())
        };

        v.baud_override = int("verbindung", "baud", v.baud_override);
        v.protocol_order = text("verbindung", "protokoll", &v.protocol_order);
        v.timeout_percent = int("verbindung", "zeitlimit", v.timeout_percent);
        v.adaptive_timing = int("verbindung", "taktung", v.adaptive_timing);
        v.last_port = text("verbindung", "anschluss", &v.last_port);
        v.auto_connect = flag("verbindung", "autoverbinden", v.auto_connect);

        v.poll_interval_ms = int("messwerte", "takt", v.poll_interval_ms);
        v.chart_window_seconds = int("messwerte", "zeitfenster", v.chart_window_seconds);

        v.clear_attempts = int("loeschen", "versuche", v.clear_attempts);
        v.confirm_clear = flag("loeschen", "nachfragen", v.confirm_clear);

        v.basic_setting_interval_ms = int("kline", "takt", v.basic_setting_interval_ms);
        v.kkl_ecu_address = int("kline", "steuergeraet", v.kkl_ecu_address);

        v.log_raw = flag("protokoll", "roh", v.log_raw);
        v.log_to_file = flag("protokoll", "datei", v.log_to_file);
        v.log_path = text("protokoll", "pfad", &v.log_path);

        v.remember_geometry = flag("fenster", "merken", v.remember_geometry);
        v.check_updates = flag("fenster", "updates", v.check_updates);

        v.language = text("", "sprache", &v.language);
        v.appearance = text("", "erscheinungsbild", &v.appearance);
        // Version 0.8 showed every page: whoever comes from there keeps them.
        v.pro_mode = true;
        // ... and has connected before, so no first-start assistant.
        v.setup_done = true;
        v
    }

    #[cfg(all(test, windows))]
    pub(crate) use platform::delete_in;

    /// The old settings, if the Qt version ever stored any on this computer.
    pub(crate) fn read() -> Option<AppSettings> {
        platform::read()
    }

    /// Deletes them, with "delete all data". The error names what stays.
    pub(crate) fn delete() -> Result<(), String> {
        platform::delete()
    }

    /// Deletes a file; one that is not there is as good as deleted.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn delete_file(path: &std::path::Path) -> Result<(), String> {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(path.display().to_string()),
            _ => Ok(()),
        }
    }

    /// Parses the INI file QSettings writes on Linux. Top level keys sit
    /// under [General].
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn parse_ini(text: &str) -> std::collections::HashMap<(String, String), String> {
        let mut out = std::collections::HashMap::new();
        let mut group = String::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                group = line[1..line.len() - 1].to_string();
                if group == "General" {
                    group.clear();
                }
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let mut value = v.trim().to_string();
                if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
                    value = value[1..value.len() - 1]
                        .replace("\\\"", "\"")
                        .replace("\\\\", "\\");
                }
                out.insert((group.clone(), k.trim().to_string()), value);
            }
        }
        out
    }

    /// Parses the property list QSettings writes on macOS (binary or XML).
    /// qsettings_mac.cpp keeps one flat dictionary and joins group and key
    /// with a dot ("verbindung.baud"); a slash or a nested dictionary per
    /// group is read as well. Flags come as booleans, numbers as integers.
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn parse_plist(
        bytes: &[u8],
    ) -> Option<std::collections::HashMap<(String, String), Value>> {
        fn value(v: &plist::Value) -> Option<Value> {
            match v {
                plist::Value::Boolean(b) => Some(Value::Int(i64::from(*b))),
                plist::Value::Integer(i) => i.as_signed().map(Value::Int),
                plist::Value::Real(r) if r.fract() == 0.0 && r.abs() < 1e15 => {
                    Some(Value::Int(*r as i64))
                }
                plist::Value::Real(r) => Some(Value::Text(r.to_string())),
                plist::Value::String(t) => Some(Value::Text(t.clone())),
                _ => None,
            }
        }
        let root = plist::Value::from_reader(std::io::Cursor::new(bytes)).ok()?;
        let mut out = std::collections::HashMap::new();
        for (name, item) in root.as_dictionary()? {
            if let plist::Value::Dictionary(group) = item {
                for (key, inner) in group {
                    if let Some(v) = value(inner) {
                        out.insert((name.clone(), key.clone()), v);
                    }
                }
                continue;
            }
            let Some(v) = value(item) else { continue };
            let (group, key) = match name.rfind(['.', '/']) {
                Some(at) => (name[..at].to_string(), name[at + 1..].to_string()),
                None => (String::new(), name.clone()),
            };
            out.insert((group, key), v);
        }
        Some(out)
    }

    #[cfg(windows)]
    mod platform {
        use super::{AppSettings, Value, from_lookup};
        use winreg::RegKey;
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, RegType};

        const PLACE: &str = "Software\\Caruspex\\Caruspex";

        pub(crate) fn delete() -> Result<(), String> {
            delete_in(PLACE)
        }

        /// Only what the Qt version wrote: the installer keeps its folder
        /// under the same key.
        pub(crate) fn delete_in(place: &str) -> Result<(), String> {
            let missing = |e: &std::io::Error| e.kind() == std::io::ErrorKind::NotFound;
            let root = match RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey_with_flags(place, KEY_READ | KEY_WRITE)
            {
                Ok(root) => root,
                Err(e) if missing(&e) => return Ok(()),
                Err(_) => return Err(format!("HKCU\\{place}")),
            };
            let groups = super::GROUPS.iter().map(|g| root.delete_subkey_all(g));
            let values = super::VALUES.iter().map(|v| root.delete_value(v));
            let left = groups.chain(values).any(|r| r.is_err_and(|e| !missing(&e)));
            if left {
                Err(format!("HKCU\\{place}"))
            } else {
                Ok(())
            }
        }

        pub(crate) fn read() -> Option<AppSettings> {
            let root = RegKey::predef(HKEY_CURRENT_USER).open_subkey(PLACE).ok()?;
            Some(from_lookup(|group, key| {
                let node = if group.is_empty() {
                    root.open_subkey("").ok()?
                } else {
                    root.open_subkey(group).ok()?
                };
                let raw = node.get_raw_value(key).ok()?;
                match raw.vtype {
                    RegType::REG_DWORD => {
                        let b: [u8; 4] = raw.bytes.get(..4)?.try_into().ok()?;
                        Some(Value::Int(i64::from(u32::from_le_bytes(b))))
                    }
                    RegType::REG_QWORD => {
                        let b: [u8; 8] = raw.bytes.get(..8)?.try_into().ok()?;
                        Some(Value::Int(i64::from_le_bytes(b)))
                    }
                    RegType::REG_SZ | RegType::REG_EXPAND_SZ => {
                        node.get_value::<String, _>(key).ok().map(Value::Text)
                    }
                    _ => None,
                }
            }))
        }
    }

    #[cfg(target_os = "linux")]
    mod platform {
        use super::{AppSettings, Value, delete_file, from_lookup, parse_ini};

        fn file() -> Option<std::path::PathBuf> {
            let base = std::env::var_os("XDG_CONFIG_HOME")
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
                })?;
            Some(base.join("Caruspex").join("Caruspex.conf"))
        }

        pub(crate) fn delete() -> Result<(), String> {
            file().map_or(Ok(()), |f| delete_file(&f))
        }

        pub(crate) fn read() -> Option<AppSettings> {
            let text = std::fs::read_to_string(file()?).ok()?;
            let map = parse_ini(&text);
            Some(from_lookup(|group, key| {
                map.get(&(group.to_string(), key.to_string()))
                    .cloned()
                    .map(Value::Text)
            }))
        }
    }

    #[cfg(target_os = "macos")]
    mod platform {
        use super::{AppSettings, delete_file, from_lookup, parse_plist};

        /// QSettings("Caruspex", "Caruspex") on macOS: the organisation
        /// becomes the domain caruspex.com, reversed to com.caruspex, and the
        /// application name is appended (qsettings_mac.cpp, comify).
        pub(crate) const DOMAIN: &str = "com.caruspex.Caruspex";

        fn file() -> Option<std::path::PathBuf> {
            let preferences = dirs::home_dir()?.join("Library").join("Preferences");
            Some(preferences.join(format!("{DOMAIN}.plist")))
        }

        pub(crate) fn delete() -> Result<(), String> {
            file().map_or(Ok(()), |f| delete_file(&f))
        }

        pub(crate) fn read() -> Option<AppSettings> {
            let map = parse_plist(&std::fs::read(file()?).ok()?)?;
            Some(from_lookup(|group, key| {
                map.get(&(group.to_string(), key.to_string())).cloned()
            }))
        }
    }

    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    mod platform {
        use super::AppSettings;

        pub(crate) fn read() -> Option<AppSettings> {
            None
        }

        pub(crate) fn delete() -> Result<(), String> {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::legacy::{Value, from_lookup, parse_ini, parse_plist};
    use super::*;

    /// The installer notes its folder under the key of the old settings.
    #[cfg(windows)]
    #[test]
    fn only_the_values_of_the_qt_version_leave_the_registry() {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let place = format!("Software\\Caruspex-test-{}", std::process::id());
        assert_eq!(legacy::delete_in(&place), Ok(()));
        let (root, _) = user.create_subkey(&place).unwrap();
        root.set_value("", &"C:\\Program Files\\Caruspex").unwrap();
        root.set_value("sprache", &"fr").unwrap();
        let (group, _) = root.create_subkey("verbindung").unwrap();
        group.set_value("anschluss", &"COM7").unwrap();
        let deleted = legacy::delete_in(&place);
        let kept: Vec<String> = root.enum_values().map(|v| v.unwrap().0).collect();
        let groups = root.enum_keys().count();
        user.delete_subkey_all(&place).unwrap();
        assert_eq!(deleted, Ok(()));
        assert_eq!((kept, groups), (vec![String::new()], 0));
    }

    #[test]
    fn defaults_match_the_interface() {
        let v = serde_json::to_value(AppSettings::default()).unwrap();
        assert_eq!(v["protocolOrder"], "kline");
        assert_eq!(v["pollIntervalMs"], 20);
        assert_eq!(v["checkUpdates"], true);
        assert_eq!(v["autoInstallUpdates"], false);
        assert_eq!(v["autoReport"], false);
        // Missing fields take their default.
        // One that is gone, from an older version, does not get in the way.
        let partial: AppSettings =
            serde_json::from_str(r#"{"basicSettingSession": 133, "pollIntervalMs": 50}"#).unwrap();
        assert_eq!(partial.poll_interval_ms, 50);
        assert_eq!(partial.clear_attempts, 5);
    }

    #[test]
    fn clamps_nonsense() {
        let v = AppSettings {
            timeout_percent: 5,
            poll_interval_ms: -3,
            language: "xx".into(),
            appearance: "pink".into(),
            ..AppSettings::default()
        }
        .sanitized();
        assert_eq!(v.timeout_percent, 25);
        assert_eq!(v.poll_interval_ms, 0);
        assert_eq!(v.language, "auto");
        assert_eq!(v.appearance, "auto");
    }

    #[test]
    fn reads_the_qt_ini_file() {
        let map = parse_ini(
            "[General]\nsprache=fr\nerscheinungsbild=light\n\n[verbindung]\nbaud=38400\nautoverbinden=true\nanschluss=/dev/ttyUSB0\n",
        );
        let v = from_lookup(|g, k| {
            map.get(&(g.to_string(), k.to_string()))
                .cloned()
                .map(Value::Text)
        });
        assert_eq!(v.language, "fr");
        assert_eq!(v.appearance, "light");
        assert_eq!(v.baud_override, 38400);
        assert!(v.auto_connect);
        assert_eq!(v.last_port, "/dev/ttyUSB0");
        assert_eq!(v.clear_attempts, 5);
        // Coming from 0.8: the full interface, as before.
        assert!(v.pro_mode);
    }

    #[test]
    fn new_installs_start_as_beginners_older_files_as_profi() {
        assert!(!AppSettings::default().pro_mode);
        // A settings file written before the switch existed.
        let older: AppSettings = serde_json::from_str(r#"{"language": "de"}"#).unwrap();
        assert!(older.pro_mode);
        let chosen: AppSettings = serde_json::from_str(r#"{"proMode": false}"#).unwrap();
        assert!(!chosen.pro_mode);
        let v = serde_json::to_value(AppSettings::default()).unwrap();
        assert_eq!(v["proMode"], false);
    }

    #[test]
    fn the_assistant_shows_only_on_a_new_install() {
        assert!(!AppSettings::default().setup_done);
        let older: AppSettings = serde_json::from_str(r#"{"language": "de"}"#).unwrap();
        assert!(older.setup_done);
        assert!(!older.high_contrast);
        assert_eq!(older.font_scale, 100);
        let v = serde_json::to_value(AppSettings::default()).unwrap();
        assert_eq!(v["setupDone"], false);
        assert_eq!(v["highContrast"], false);
        assert_eq!(v["fontScale"], 100);
    }

    #[test]
    fn the_font_scale_stays_readable() {
        let small = AppSettings {
            font_scale: 10,
            ..AppSettings::default()
        }
        .sanitized();
        assert_eq!(small.font_scale, 80);
        let huge = AppSettings {
            font_scale: 900,
            ..AppSettings::default()
        }
        .sanitized();
        assert_eq!(huge.font_scale, 160);
    }

    #[test]
    fn reads_the_qt_property_list() {
        // A binary plist as QSettings writes it on macOS.
        let bytes = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/data/qt-settings-macos.plist"
        ));
        let map = parse_plist(bytes).unwrap();
        assert_eq!(
            map.get(&("verbindung".into(), "baud".into())),
            Some(&Value::Int(38400))
        );
        let v = from_lookup(|g, k| map.get(&(g.to_string(), k.to_string())).cloned());
        assert_eq!(v.language, "fr");
        assert_eq!(v.appearance, "light");
        assert_eq!(v.baud_override, 38400);
        assert_eq!(v.protocol_order, "can");
        assert!(v.auto_connect);
        assert_eq!(v.last_port, "/dev/cu.usbserial-110");
        assert_eq!(v.poll_interval_ms, 50);
        assert!(!v.confirm_clear);
        assert_eq!(v.log_path, "/Users/fahrer/caruspex.log");
        assert!(!v.check_updates);
        // Not in the file: the defaults.
        assert_eq!(v.clear_attempts, 5);
        assert!(v.remember_geometry);
        // Neither a property list nor a dictionary at the top.
        assert!(parse_plist(b"not a plist").is_none());
    }

    #[test]
    fn a_damaged_file_is_kept_and_told_about_once() {
        use crate::garage::{damaged_notice, damaged_seen};
        let dir =
            std::env::temp_dir().join(format!("caruspex-settings-damaged-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = settings_path(&dir);
        let whole = serde_json::to_string(&AppSettings {
            pro_mode: true,
            ..AppSettings::default()
        })
        .unwrap();
        std::fs::write(&path, &whole).unwrap();
        assert!(load_settings(&dir).pro_mode);
        assert_eq!(damaged_notice(&path), None);

        // Cut off, no text at all, and empty after a power cut.
        for broken in [&whole.as_bytes()[..whole.len() / 2], b"\xff\xfe{", b""] {
            std::fs::write(&path, broken).unwrap();
            let values = load_settings(&dir);
            assert!(!values.pro_mode && values.setup_done);
            // Nothing is looked up on the internet before a new yes.
            assert!(!values.update_choice_made && !values.auto_install_updates);
            let copy = damaged_notice(&path).unwrap();
            assert_eq!(std::fs::read(&copy).unwrap(), broken);
            damaged_seen(&path).unwrap();
            // The next start finds a whole file and has nothing to say.
            assert_eq!(load_settings(&dir), values);
            assert_eq!(damaged_notice(&path), None);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_a_damaged_one() {
        // A folder in its place: there, but not readable as a file.
        let dir =
            std::env::temp_dir().join(format!("caruspex-settings-folder-{}", std::process::id()));
        let path = settings_path(&dir);
        std::fs::create_dir_all(&path).unwrap();
        let values = load_settings(&dir);
        assert!(values.setup_done);
        assert!(path.is_dir());
        assert_eq!(crate::garage::damaged_notice(&path), None);
        // It can be opened again: the defaults do not replace what is in it.
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, r#"{"lastPort":"COM7"}"#).unwrap();
        assert!(save_settings(&dir, &values).is_err());
        assert_eq!(load_settings(&dir).last_port, "COM7");
        // The next start has read it.
        save_settings(&dir, &values).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn units_and_currency_are_known_or_automatic() {
        let read = |json: &str| {
            let v = serde_json::from_str::<AppSettings>(json)
                .unwrap()
                .sanitized();
            (v.units, v.currency)
        };
        let auto = ("auto".to_string(), "auto".to_string());
        // A file from before they existed.
        assert_eq!(read("{}"), auto);
        assert_eq!(read(r#"{"units":"furlongs","currency":"euro"}"#), auto);
        assert_eq!(
            read(r#"{"units":"us","currency":"USD"}"#),
            ("us".into(), "USD".into())
        );
    }

    #[test]
    fn json_round_trip() {
        let dir = std::env::temp_dir().join(format!("caruspex-settings-{}", std::process::id()));
        let values = AppSettings {
            last_port: "COM7".into(),
            ..AppSettings::default()
        };
        save_settings(&dir, &values).unwrap();
        assert_eq!(load_settings(&dir), values);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn keep_running_in_background_is_on_unless_switched_off() {
        assert!(AppSettings::default().keep_running_in_background);
        let older: AppSettings = serde_json::from_str(r#"{"watchFaults": true}"#).unwrap();
        assert!(older.keep_running_in_background);
        let off: AppSettings =
            serde_json::from_str(r#"{"keepRunningInBackground": false}"#).unwrap();
        assert!(!off.keep_running_in_background);
    }
}
