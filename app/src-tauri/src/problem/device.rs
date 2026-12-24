// What a report says about the device: the system with its version, and
// whether Caruspex may use Bluetooth. No name, no model, no number of the
// device: those would say whose it is, and none of them explains an error.
use std::env::consts::{ARCH, OS};

/// "android 14 (API 34) aarch64", "windows 10.0.26300 x86_64".
pub fn system() -> String {
    [OS, &version(), ARCH]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(windows)]
fn version() -> String {
    let v = windows_version::OsVersion::current();
    format!("{}.{}.{}", v.major, v.minor, v.build)
}

#[cfg(target_os = "android")]
fn version() -> String {
    let read = |name: &std::ffi::CStr| {
        let mut value = [0_u8; 92];
        // SAFETY: the name ends with a zero, and the system writes at most
        // 92 bytes (PROP_VALUE_MAX), the zero at the end included.
        unsafe { libc::__system_property_get(name.as_ptr(), value.as_mut_ptr().cast()) };
        std::ffi::CStr::from_bytes_until_nul(&value)
            .map(|v| v.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let release = read(c"ro.build.version.release");
    format!("{release} (API {})", read(c"ro.build.version.sdk"))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn version() -> String {
    let v = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
    format!("{}.{}.{}", v.majorVersion, v.minorVersion, v.patchVersion)
}

#[cfg(target_os = "linux")]
fn version() -> String {
    // In a Flatpak the first one is that of the computer, the second one that
    // of the runtime.
    ["/run/host/os-release", "/etc/os-release"]
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .map(|text| distribution(&text))
        .unwrap_or_default()
}

/// "ubuntu 24.04" out of an os-release file.
#[cfg(any(target_os = "linux", test))]
fn distribution(text: &str) -> String {
    let value = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim_matches(['"', '\'']))
            .unwrap_or_default()
    };
    format!("{} {}", value("ID"), value("VERSION_ID"))
        .trim()
        .to_string()
}

/// Whether Caruspex may use Bluetooth and whether it is on; empty where the
/// system does not ask for it. Only looks, never asks the user.
#[cfg(target_os = "android")]
pub fn bluetooth() -> String {
    crate::android::bluetooth_access()
        .map(|access| in_words(&access))
        .unwrap_or_default()
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn bluetooth() -> String {
    use objc2_core_bluetooth::{CBManager, CBManagerAuthorization as Is};
    // SAFETY: a question to the class, without arguments and without a
    // window of the system.
    let state = unsafe { CBManager::authorization_class() };
    match state {
        Is::AllowedAlways => "allowed",
        Is::Denied => "not allowed",
        Is::Restricted => "not allowed on this device",
        Is::NotDetermined => "not asked yet",
        _ => "",
    }
    .to_string()
}

#[cfg(not(any(target_os = "android", target_os = "macos", target_os = "ios")))]
pub fn bluetooth() -> String {
    String::new()
}

#[cfg(any(target_os = "android", test))]
fn in_words(access: &crate::commands::BluetoothAccess) -> String {
    if !access.available {
        return String::from("none");
    }
    let mut words = vec![
        match (access.granted, access.settings_only) {
            (true, _) => "allowed",
            (false, false) => "not allowed",
            (false, true) => "refused for good",
        },
        if access.enabled { "on" } else { "off" },
    ];
    if access.location_needed {
        words.push("location not allowed");
    }
    words.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::BluetoothAccess;

    #[test]
    fn the_system_comes_with_its_version() {
        let system = system();
        assert!(system.starts_with(OS) && system.ends_with(ARCH), "{system}");
        let version = &system[OS.len()..system.len() - ARCH.len()];
        assert!(version.contains(|c: char| c.is_ascii_digit()), "{system}");
        // The cleaning takes no part of it for an address or a number.
        let clean = caruspex_record::clean_text(&system, &caruspex_record::Known::default());
        assert_eq!(clean, system);
    }

    #[test]
    fn the_name_of_a_distribution() {
        let ubuntu =
            "PRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nVERSION_ID=\"24.04\"\nID=ubuntu\nID_LIKE=debian\n";
        assert_eq!(distribution(ubuntu), "ubuntu 24.04");
        assert_eq!(distribution("NAME=\"Arch Linux\"\nID=arch\n"), "arch");
        assert_eq!(distribution(""), "");
    }

    #[test]
    fn bluetooth_in_words() {
        let access = BluetoothAccess::default();
        assert_eq!(in_words(&access), "allowed, on");
        let refused = BluetoothAccess {
            granted: false,
            ..access.clone()
        };
        assert_eq!(in_words(&refused), "not allowed, on");
        let for_good = BluetoothAccess {
            settings_only: true,
            ..refused
        };
        assert_eq!(in_words(&for_good), "refused for good, on");
        let old = BluetoothAccess {
            enabled: false,
            location_needed: true,
            ..access.clone()
        };
        assert_eq!(in_words(&old), "allowed, off, location not allowed");
        let without = BluetoothAccess {
            available: false,
            ..access
        };
        assert_eq!(in_words(&without), "none");
    }
}
