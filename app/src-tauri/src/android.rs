// Android: the ways to the adapter that only the Java side of the system
// can open. AdapterPlugin.kt (in gen/android) opens classic Bluetooth
// (serial port profile), Bluetooth LE adapters (GATT) and USB serial
// adapters on an OTG cable and hands the bytes over; here they become a
// caruspex_link::Transport, so the worker talks to them like to any other
// ELM327. WLAN adapters and the demo car need nothing of this: TCP works
// the same as on the desktop.
//
// Every call blocks until the Java side answers. They come from the worker
// thread and from blocking tasks, never from the main thread, which the
// Java side needs to receive them.
use std::sync::OnceLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use caruspex_i18n::l;
use caruspex_link::serial::{PortInfo, chip_guess, finish_port_list};
use caruspex_link::{BreakReport, BreakStep, KLinePort, LineParity, Transport};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::Wry;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};

use crate::commands::BluetoothAccess;
use crate::texts::args;

static ADAPTER: OnceLock<PluginHandle<Wry>> = OnceLock::new();

/// The plugin that loads AdapterPlugin.kt; added to the builder in run().
pub(crate) fn plugin() -> TauriPlugin<Wry> {
    Builder::new("caruspex-adapter")
        .setup(|_app, api| {
            let handle =
                api.register_android_plugin("dev.senseiissei.caruspex", "AdapterPlugin")?;
            let _ = ADAPTER.set(handle);
            Ok(())
        })
        .build()
}

fn call<T: DeserializeOwned>(command: &str, payload: Value) -> Result<T, String> {
    let handle = ADAPTER.get().ok_or_else(|| String::from("AdapterPlugin"))?;
    handle
        .run_mobile_plugin(command, payload)
        .map_err(|e| e.to_string())
}

// --- Permissions -------------------------------------------------------------------------

pub(crate) fn bluetooth_access() -> Result<BluetoothAccess, String> {
    call("bluetoothStatus", json!({}))
}

/// Shows the system question (after the interface has explained it).
pub(crate) fn request_bluetooth_access() -> Result<BluetoothAccess, String> {
    call("requestBluetooth", json!({}))
}

/// The page of this app in the Android settings, with its permissions.
pub(crate) fn open_app_settings() -> Result<(), String> {
    call::<Value>("openAppSettings", json!({})).map(|_| ())
}

fn permission_text() -> String {
    l(
        "Caruspex darf Bluetooth noch nicht nutzen. Bitte den Zugriff auf Geräte in der Nähe erlauben.",
        "Caruspex may not use Bluetooth yet. Please allow access to nearby devices.",
    )
    .to_string()
}

// --- The system --------------------------------------------------------------------------

#[derive(Deserialize)]
struct SystemVersion {
    release: String,
    sdk: u32,
}

/// "14 (API 34)", for a problem report.
pub(crate) fn system_version() -> Result<String, String> {
    let version: SystemVersion = call("systemVersion", json!({}))?;
    Ok(format!("{} (API {})", version.release, version.sdk))
}

#[derive(Deserialize)]
struct Installer {
    name: String,
}

/// The package name of the app that installed this one, empty when unknown.
/// Waits for the main thread, so never call it from there.
pub(crate) fn installer() -> String {
    call::<Installer>("installer", json!({}))
        .map(|installer| installer.name)
        .unwrap_or_default()
}

// --- Updates -----------------------------------------------------------------------------

#[derive(Deserialize)]
struct Allowed {
    allowed: bool,
}

/// Whether Android lets this app open its installer.
pub(crate) fn may_install() -> Result<bool, String> {
    call::<Allowed>("mayInstall", json!({})).map(|answer| answer.allowed)
}

/// The page of the Android settings with that one switch for this app.
pub(crate) fn open_install_settings() -> Result<(), String> {
    call::<Value>("openInstallSettings", json!({})).map(|_| ())
}

/// Hands an APK in the cache of the app to the installer of Android, which
/// asks the user.
pub(crate) fn open_installer(file: &std::path::Path) -> Result<(), String> {
    call::<Value>("openInstaller", json!({ "path": file.to_string_lossy() })).map(|_| ())
}

// --- The screen ----------------------------------------------------------------------------

/// While values are read the phone does not switch its screen off.
pub(crate) fn keep_screen_on(on: bool) {
    let _ = call::<Value>("keepScreenOn", json!({ "on": on }));
}

/// Starts or stops the Android foreground service that keeps the worker alive
/// while it works in the background, for calibration collection or a started
/// trip computer. Returns whether the service is now running.
pub(crate) fn set_background_service(active: bool) -> bool {
    if !active {
        let _ = call::<Value>("backgroundService", json!({ "active": false }));
        return false;
    }
    let title = l("Caruspex sammelt Daten", "Caruspex is collecting data");
    let body = l(
        "Die Verbindung zum Adapter bleibt aktiv.",
        "Keeping the adapter connection active.",
    );
    let channel = l("Datensammlung im Hintergrund", "Background data collection");
    call::<Value>(
        "backgroundService",
        json!({
            "active": true,
            "title": title,
            "body": body,
            "channelName": channel,
        }),
    )
    .is_ok_and(|v| v["started"].as_bool() == Some(true))
}

/// The strips behind the status bar and the navigation bar, `color` as #rrggbb.
pub(crate) fn set_system_bars(light: bool, color: &str) {
    let _ = call::<Value>("systemBars", json!({ "light": light, "color": color }));
}

// --- Speech --------------------------------------------------------------------------------

/// Reads a text aloud; false without a voice for the language.
pub(crate) fn speak(language: &str, text: &str) -> bool {
    call::<Value>("speak", json!({ "language": language, "text": text }))
        .is_ok_and(|v| v["ok"].as_bool() == Some(true))
}

pub(crate) fn stop_speaking() {
    let _ = call::<Value>("stopSpeaking", json!({}));
}

// --- WLAN ----------------------------------------------------------------------------------

/// A WLAN adapter has no internet, so Android would send the sockets out
/// over mobile data; while connected they go through the WLAN.
pub(crate) fn bind_wifi(on: bool) {
    let _ = call::<Value>("bindWifi", json!({ "on": on }));
}

// --- An open link -------------------------------------------------------------------------

#[derive(Deserialize)]
struct Opened {
    id: i64,
}

#[derive(Deserialize)]
struct Received {
    data: String,
    /// The other side has gone (socket closed, device disconnected).
    #[serde(default)]
    closed: bool,
}

impl Received {
    fn bytes(&self) -> Vec<u8> {
        BASE64.decode(&self.data).unwrap_or_default()
    }
}

/// A link the Java side holds open, by its number.
struct Link {
    id: i64,
    /// The Java side said that the device has gone.
    closed: bool,
    /// Calls to the Java side in a row that failed: one failed call is no
    /// lost device, a broken bridge is.
    failures: u8,
    /// Bytes that came in while `lost` looked whether the link is alive.
    early: Vec<u8>,
}

impl Link {
    fn new(id: i64) -> Self {
        Self {
            id,
            closed: false,
            failures: 0,
            early: Vec::new(),
        }
    }

    fn write(&mut self, data: &[u8]) -> bool {
        call::<Value>(
            "write",
            json!({ "id": self.id, "data": BASE64.encode(data) }),
        )
        .is_ok_and(|v| v["ok"].as_bool() == Some(true))
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if !self.early.is_empty() {
            return std::mem::take(&mut self.early);
        }
        match call::<Received>("read", json!({ "id": self.id, "timeout": timeout_ms })) {
            Ok(received) => {
                self.failures = 0;
                self.closed = received.closed;
                received.bytes()
            }
            Err(_) => {
                self.failures = self.failures.saturating_add(1);
                self.closed |= self.failures >= 3;
                Vec::new()
            }
        }
    }

    /// The device has gone (cable pulled, Bluetooth connection closed); what
    /// came in with the look is kept for the next read.
    fn lost(&mut self) -> bool {
        if !self.closed && self.early.is_empty() {
            self.early = self.read(0);
        }
        self.closed && self.early.is_empty()
    }

    fn flush(&mut self) {
        self.early.clear();
        let _ = call::<Value>("flush", json!({ "id": self.id }));
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        let _ = call::<Value>("close", json!({ "id": self.id }));
    }
}

// --- USB serial adapters ------------------------------------------------------------------

#[derive(Deserialize)]
struct UsbDevice {
    device: String,
    vid: u16,
    pid: u16,
    product: String,
    driver: String,
    /// Set for the OpenDIAG adapter, whose data port is interface 0. Its debug
    /// console is never listed and never opened (AdapterPlugin.kt usbDevices).
    #[serde(default)]
    interface: Option<u8>,
}

#[derive(Deserialize)]
struct UsbList {
    devices: Vec<UsbDevice>,
}

/// The USB serial adapters on the OTG cable, in the shape of the desktop
/// port list.
pub(crate) fn enumerate_ports() -> Vec<PortInfo> {
    let Ok(list) = call::<UsbList>("usbDevices", json!({})) else {
        return Vec::new();
    };
    let ports: Vec<PortInfo> = list
        .devices
        .into_iter()
        .map(|d| {
            let chip = chip_guess(d.vid, d.pid);
            let name = if d.product.is_empty() {
                d.driver.clone()
            } else {
                d.product.clone()
            };
            PortInfo {
                description: format!("{name} ({})", d.device),
                hardware_id: format!("USB VID_{:04X} PID_{:04X}", d.vid, d.pid),
                vid: d.vid,
                pid: d.pid,
                interface: d.interface,
                likely_adapter: true,
                chip_guess: if chip.is_empty() { d.driver } else { chip },
                device: d.device,
            }
        })
        .collect();
    finish_port_list(ports)
}

/// Opens a USB serial adapter, after Android has asked the user once.
/// `kline`: single bytes have to come through at once.
fn open_usb(device: &str, baud: u32, kline: bool) -> Result<Link, String> {
    caruspex_link::hardware_guard::reject_real_hardware()?;
    let opened: Opened = call(
        "openUsb",
        json!({ "device": device, "baud": baud, "kline": kline }),
    )
    .map_err(|e| {
        if e.contains("permission") {
            l(
                "Android hat den Zugriff auf den USB-Adapter nicht erlaubt.",
                "Android did not allow access to the USB adapter.",
            )
            .to_string()
        } else if e.contains("no data port") {
            l(
                "Der OpenDIAG-Adapter hat keinen Datenport (Anschluss 0).",
                "The OpenDIAG adapter has no data port (port 0).",
            )
            .to_string()
        } else {
            args(
                l(
                    "Der USB-Adapter ließ sich nicht öffnen: %1",
                    "The USB adapter could not be opened: %1",
                ),
                &[&e],
            )
        }
    })?;
    Ok(Link::new(opened.id))
}

/// A KKL cable on the USB socket.
pub(crate) struct KklPort {
    link: Link,
    baud: u32,
    parity: LineParity,
}

pub(crate) fn open_kkl_cable(device: &str, baud: u32) -> Result<Box<dyn KLinePort>, String> {
    Ok(Box::new(KklPort {
        link: open_usb(device, baud, true)?,
        baud,
        parity: LineParity::None,
    }))
}

/// What the Java side measured while it switched the break line, in
/// microseconds from the start of the pattern.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Clocked {
    began: Vec<u64>,
    done: Vec<u64>,
    end: u64,
    since_end: u64,
    echo: usize,
    ok: bool,
}

fn worked(answer: Result<Value, String>) -> bool {
    answer.is_ok_and(|v| v["ok"].as_bool() == Some(true))
}

impl KklPort {
    fn set_line(&mut self, baud: u32, parity: LineParity) -> bool {
        let even = parity == LineParity::Even;
        let ok = worked(call(
            "usbLine",
            json!({ "id": self.link.id, "baud": baud, "even": even }),
        ));
        if ok {
            self.baud = baud;
            self.parity = parity;
        }
        ok
    }
}

impl KLinePort for KklPort {
    fn is_open(&self) -> bool {
        !self.link.closed
    }
    fn write(&mut self, data: &[u8]) -> bool {
        self.link.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        let bytes = self.link.read(timeout_ms);
        // A pulled cable answers at once, and the caller asks again.
        if bytes.is_empty() && self.link.closed {
            caruspex_link::timing::sleep_ms(timeout_ms);
        }
        bytes
    }
    fn flush_input(&mut self) {
        self.link.flush();
    }
    fn set_break(&mut self, active: bool) -> bool {
        worked(call(
            "usbBreak",
            json!({ "id": self.link.id, "on": active }),
        ))
    }
    fn change_baud(&mut self, baud: u32) -> bool {
        self.set_line(baud, self.parity)
    }
    fn baud(&self) -> u32 {
        self.baud
    }
    fn set_parity(&mut self, parity: LineParity) -> bool {
        self.parity == parity || self.set_line(self.baud, parity)
    }
    fn clocks_breaks(&self) -> bool {
        true
    }
    fn clock_breaks(&mut self, steps: &[BreakStep], total_us: u64) -> BreakReport {
        let at: Vec<u64> = steps.iter().map(|s| s.at_us).collect();
        let low: Vec<bool> = steps.iter().map(|s| s.low).collect();
        call::<Clocked>(
            "usbClock",
            json!({ "id": self.link.id, "at": at, "low": low, "total": total_us }),
        )
        .map(|c| BreakReport {
            calls: c.began.into_iter().zip(c.done).collect(),
            end_us: c.end,
            since_end_us: c.since_end,
            echo: c.echo,
            ok: c.ok,
        })
        .unwrap_or_default()
    }
}

/// An ELM327 on a USB serial adapter, under the name the worker uses on the
/// desktop for its serial ports.
#[derive(Default)]
pub(crate) struct SerialTransport {
    link: Option<Link>,
    device: String,
    baud: u32,
}

impl SerialTransport {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn open(&mut self, device: &str, baud: u32) -> Result<(), String> {
        self.link = None;
        self.link = Some(open_usb(device, baud, false)?);
        self.device = device.to_string();
        self.baud = baud;
        Ok(())
    }
}

impl Transport for SerialTransport {
    fn write(&mut self, data: &[u8]) -> bool {
        self.link.as_mut().is_some_and(|link| link.write(data))
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.link
            .as_mut()
            .map(|link| link.read(timeout_ms))
            .unwrap_or_default()
    }
    fn flush_input(&mut self) {
        if let Some(link) = self.link.as_mut() {
            link.flush();
        }
    }
    fn name(&self) -> String {
        format!("{} @ {}{}", self.device, self.baud, l(" Baud", " baud"))
    }
    fn lost(&mut self) -> bool {
        self.link.as_mut().is_none_or(Link::lost)
    }
    fn has_baud_rate(&self) -> bool {
        true
    }
}

// --- Classic Bluetooth --------------------------------------------------------------------

/// A classic Bluetooth adapter (serial port profile).
struct BluetoothTransport {
    link: Link,
    name: String,
}

impl Transport for BluetoothTransport {
    fn write(&mut self, data: &[u8]) -> bool {
        self.link.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.link.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.link.flush();
    }
    fn name(&self) -> String {
        self.name.clone()
    }
    fn lost(&mut self) -> bool {
        self.link.lost()
    }
}

/// The worker's Bluetooth functions (worker.rs, mod ble) on Android: the
/// classic adapters, paired or in range, and the Bluetooth LE adapters in
/// range.
pub(crate) mod ble {
    use caruspex_i18n::l;
    use caruspex_link::Transport;
    use caruspex_link::ble_gatt::{
        GattLink, GattTransport, NotOpened, PAIRING_MS, WANTED_MTU, characteristic,
        describe_services, pairing_text, plan_channel,
    };
    use caruspex_link::ble_profile::{
        BleServiceDesc, advertised_profile, obd_adapter_name_score, scan_score,
    };
    use caruspex_link::bluetooth::{
        BleDevice, bluetooth_kinds, merge_classic, sort_devices, unpaired_adapters,
    };
    use serde::Deserialize;
    use serde_json::json;

    use super::{BluetoothTransport, Link, Opened, call, permission_text};
    use crate::rows::BleDeviceRow;
    use crate::texts::args;

    /// The reason word AdapterPlugin.kt rejects with, out of the error text
    /// of the plugin call. Longer words first: "location-off" is no "off".
    fn reason(error: &str) -> &'static str {
        const REASONS: [&str; 10] = [
            "location-permission",
            "location-off",
            "no-bluetooth",
            "scan-failed",
            "permission",
            "pairing",
            "not-paired",
            "services",
            "connect",
            "off",
        ];
        let words: Vec<&str> = error
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .collect();
        REASONS
            .into_iter()
            .find(|r| words.contains(r))
            .unwrap_or("")
    }

    fn no_bluetooth() -> String {
        l(
            "Dieses Gerät hat kein Bluetooth.",
            "This device has no Bluetooth.",
        )
        .to_string()
    }

    fn bluetooth_off() -> String {
        l(
            "Bluetooth ist aus. Bitte in den Android-Einstellungen einschalten.",
            "Bluetooth is off. Please switch it on in the Android settings.",
        )
        .to_string()
    }

    /// The text for an error of the Java side, `other` when it is none of
    /// the known ones.
    fn explain(error: &str, other: impl FnOnce(&str) -> String) -> String {
        match reason(error) {
            "location-permission" => l(
                "Bis Android 11 findet die Suche Adapter mit Bluetooth LE nur mit Zugriff auf den Standort. Bitte oben erlauben; gekoppelte klassische Adapter gehen auch ohne.",
                "Up to Android 11 the search only finds Bluetooth LE adapters with access to the location. Please allow it above; paired classic adapters work without it.",
            )
            .to_string(),
            "location-off" => l(
                "Bis Android 11 sucht Android nur nach Adaptern mit Bluetooth LE, wenn der Standort eingeschaltet ist. Bitte in den Schnelleinstellungen einschalten und neu suchen.",
                "Up to Android 11, Android only searches for Bluetooth LE adapters while the location is switched on. Please switch it on in the quick settings and search again.",
            )
            .to_string(),
            "scan-failed" => l(
                "Android hat die Bluetooth-Suche nicht gestartet. Bitte Bluetooth kurz aus- und wieder einschalten und neu suchen.",
                "Android did not start the Bluetooth search. Please switch Bluetooth off and on again and search again.",
            )
            .to_string(),
            "no-bluetooth" => no_bluetooth(),
            "permission" => permission_text(),
            "pairing" => pairing_text(),
            "off" => bluetooth_off(),
            _ => other(error),
        }
    }

    /// Bluetooth there, allowed and switched on.
    fn usable() -> Result<(), String> {
        let access = super::bluetooth_access()?;
        if !access.available {
            return Err(no_bluetooth());
        }
        if !access.granted {
            return Err(permission_text());
        }
        if !access.enabled {
            return Err(bluetooth_off());
        }
        Ok(())
    }

    #[derive(Deserialize)]
    struct Paired {
        address: String,
        name: String,
    }

    #[derive(Deserialize)]
    struct PairedList {
        devices: Vec<Paired>,
    }

    /// The paired classic devices: a classic adapter is paired once in the
    /// Android settings.
    fn paired() -> Result<Vec<BleDevice>, String> {
        let list: PairedList =
            call("pairedDevices", json!({})).map_err(|e| explain(&e, str::to_string))?;
        Ok(list
            .devices
            .into_iter()
            .map(|p| BleDevice {
                score: obd_adapter_name_score(&p.name),
                id: p.address,
                name: p.name,
                classic: true,
                ..BleDevice::default()
            })
            .collect())
    }

    #[derive(Deserialize)]
    struct Advertised {
        address: String,
        name: String,
        rssi: i32,
        #[serde(default)]
        services: Vec<String>,
    }

    #[derive(Deserialize)]
    struct AdvertisedList {
        devices: Vec<Advertised>,
    }

    /// The Bluetooth LE devices in range. Only listens.
    fn low_energy(milliseconds: u64) -> Result<Vec<BleDevice>, String> {
        let list: AdvertisedList = call("bleScan", json!({ "timeout": milliseconds }))
            .map_err(|e| explain(&e, str::to_string))?;
        Ok(list
            .devices
            .into_iter()
            .map(|a| {
                let profile = advertised_profile(&a.services);
                BleDevice {
                    score: scan_score(&a.name, profile),
                    id: a.address,
                    name: a.name,
                    rssi: a.rssi,
                    low_energy: true,
                    classic: false,
                    profile: profile.unwrap_or_default().to_string(),
                    confirmed: false,
                }
            })
            .collect())
    }

    /// How long an inquiry for classic devices runs at least; Android's own
    /// takes about this long.
    const INQUIRY_MS: u64 = 12_000;

    /// The classic devices in range that are not paired yet. Fails without
    /// consequences: the paired ones are there without it.
    fn nearby_classic(milliseconds: u64) -> Vec<BleDevice> {
        let timeout = milliseconds.max(INQUIRY_MS);
        let list: Result<AdvertisedList, String> =
            call("classicScan", json!({ "timeout": timeout }));
        list.map(|l| l.devices)
            .unwrap_or_default()
            .into_iter()
            .map(|a| BleDevice {
                score: obd_adapter_name_score(&a.name),
                id: a.address,
                name: a.name,
                rssi: a.rssi,
                classic: true,
                ..BleDevice::default()
            })
            .collect()
    }

    /// The Bluetooth LE devices in range and the paired classic ones, OBD
    /// adapters first. A failed LE search still shows the paired ones; the
    /// error then goes along as the note.
    fn devices(milliseconds: u64) -> (Vec<BleDevice>, String) {
        let classic = paired().unwrap_or_default();
        let (mut found, error) = match low_energy(milliseconds) {
            Ok(list) => (list, String::new()),
            Err(error) => (Vec::new(), error),
        };
        merge_classic(&mut found, classic);
        sort_devices(&mut found);
        (found, error)
    }

    /// The search of the user: also the adapters that are not paired yet.
    pub(crate) fn scan(milliseconds: i32) -> (Vec<BleDeviceRow>, String) {
        if let Err(error) = usable() {
            return (Vec::new(), error);
        }
        let milliseconds = milliseconds.max(0) as u64;
        let ((mut found, error), nearby) = std::thread::scope(|s| {
            let nearby = s.spawn(|| nearby_classic(milliseconds));
            (devices(milliseconds), nearby.join().unwrap_or_default())
        });
        let strangers = unpaired_adapters(&found, nearby);
        let new: Vec<String> = strangers.iter().map(|d| d.id.clone()).collect();
        found.extend(strangers);
        sort_devices(&mut found);
        let rows = found.iter().map(|d| BleDeviceRow {
            unpaired: new.contains(&d.id),
            ..BleDeviceRow::from(d)
        });
        (rows.collect(), error)
    }

    /// The devices of a six second search that look like OBD adapters, and
    /// how many others there were. One that has to be paired first is only looked for when there is no
    /// other: it takes longer, Android asks for its PIN, and it may be the
    /// adapter in the car next door.
    pub(crate) fn candidates() -> Result<(Vec<BleDevice>, usize), String> {
        usable()?;
        let (mut adapters, error) = devices(6000);
        let all = adapters.len();
        adapters.retain(|d| d.score >= 3);
        let others = all - adapters.len();
        if adapters.is_empty() {
            adapters = unpaired_adapters(&[], nearby_classic(0));
        }
        if adapters.is_empty() && !error.is_empty() {
            return Err(error);
        }
        Ok((adapters, others))
    }

    pub(crate) fn device(id: &str, name: &str, kinds: i32) -> BleDevice {
        let mut d = BleDevice {
            id: id.to_string(),
            name: name.to_string(),
            low_energy: kinds & 1 != 0,
            classic: kinds & 2 != 0,
            ..BleDevice::default()
        };
        if !d.low_energy && !d.classic {
            d.low_energy = true;
        }
        d
    }

    #[derive(Deserialize)]
    struct GattCharacteristic {
        uuid: String,
        properties: u32,
    }

    #[derive(Deserialize)]
    struct GattService {
        uuid: String,
        characteristics: Vec<GattCharacteristic>,
    }

    #[derive(Deserialize)]
    struct GattOpened {
        id: i64,
        #[serde(default)]
        name: String,
        services: Vec<GattService>,
    }

    #[derive(Deserialize)]
    struct GattReady {
        mtu: u32,
    }

    /// The set up GATT connection the Java side holds.
    struct AndroidGatt {
        link: Link,
    }

    impl GattLink for AndroidGatt {
        fn write_value(&mut self, value: &[u8]) -> bool {
            self.link.write(value)
        }
        fn notifications(&mut self, timeout_ms: u64) -> Vec<u8> {
            self.link.read(timeout_ms)
        }
        fn clear(&mut self) {
            self.link.flush();
        }
        fn closed(&mut self) -> bool {
            self.link.lost()
        }
    }

    fn could_not_connect(shown: &str) -> String {
        args(
            l(
                "Verbindung zu %1 kam nicht zustande",
                "Could not connect to %1",
            ),
            &[&shown],
        )
    }

    /// Connects, reads the services and, only for a recognised OBD adapter or
    /// one the user confirmed, switches the notifications on. Any other
    /// device is disconnected again without a single write. Returns the
    /// channel and the services too.
    pub(crate) fn open(d: &BleDevice) -> Result<(Box<dyn Transport>, String, String), NotOpened> {
        let shown = if d.name.is_empty() { &d.id } else { &d.name };
        let opened: GattOpened = call("bleConnect", json!({ "address": d.id, "timeout": 15000 }))
            .map_err(|e| {
            explain(&e, |_| match reason(&e) {
                "services" => l(
                    "Das Gerät hat seine Dienste nicht gemeldet.",
                    "The device did not report its services.",
                )
                .to_string(),
                _ => could_not_connect(shown),
            })
        })?;
        // From here on the Java side closes the connection when `link` is
        // dropped, also on every early return.
        let link = Link::new(opened.id);
        let services: Vec<BleServiceDesc> = opened
            .services
            .iter()
            .map(|s| BleServiceDesc {
                uuid: s.uuid.clone(),
                characteristics: s
                    .characteristics
                    .iter()
                    .map(|c| characteristic(&c.uuid, c.properties))
                    .collect(),
            })
            .collect();
        let name = if d.name.is_empty() {
            opened.name.trim().to_string()
        } else {
            d.name.clone()
        };
        let offered = describe_services(d, &services);
        let not_opened = |text: String| NotOpened {
            text,
            services: offered.clone(),
        };
        let plan = plan_channel(&name, d.confirmed, &services).map_err(not_opened)?;
        let ready: GattReady = call(
            "bleSetup",
            json!({
                "id": link.id,
                "service": plan.service,
                "notify": plan.notify,
                "write": plan.write,
                "noResponse": plan.write_without_response,
                "indicate": plan.indicate,
                "mtu": WANTED_MTU,
                "pairing": PAIRING_MS,
            }),
        )
        .map_err(|e| not_opened(explain(&e, |_| could_not_connect(shown))))?;
        let transport = GattTransport::new(
            AndroidGatt { link },
            ready.mtu,
            format!("Bluetooth LE {shown}"),
        );
        Ok((
            Box::new(transport),
            format!("{}, MTU {}", plan.profile, ready.mtu),
            offered,
        ))
    }

    /// What the last classic connection that failed told about itself.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct ClassicFailure {
        /// Every way to open the serial port failed.
        pub failed: bool,
        /// Torque or Torque free is installed on the phone.
        pub torque_installed: bool,
    }

    static CLASSIC_FAILURE: std::sync::Mutex<ClassicFailure> =
        std::sync::Mutex::new(ClassicFailure {
            failed: false,
            torque_installed: false,
        });

    /// Takes what the last failed `open_classic` noted, and forgets it.
    pub(crate) fn take_classic_failure() -> ClassicFailure {
        let mut noted = CLASSIC_FAILURE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *noted)
    }

    /// AdapterPlugin.kt starts the error of a classic connection where every
    /// way failed with "bt-connect-failed", and "torque-installed" when
    /// Torque is installed; "after <n>ms" tells the shortest attempt.
    /// Notes that, as a refusal only when it looks like one, and returns
    /// the error without it.
    fn note_classic_failure(error: &str) -> &str {
        let Some(note) = caruspex_advice::connect_help::classic_failure_note(error) else {
            return error;
        };
        // Every way failed, but an adapter that is off, unplugged or out of
        // range fails the same way: only a failure that looks like a
        // refusal points to another OBD app.
        let noted = ClassicFailure {
            failed: caruspex_advice::connect_help::classic_failure_looks_refused(
                note.shortest_ms,
                note.message,
            ),
            torque_installed: note.torque_installed,
        };
        *CLASSIC_FAILURE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = noted;
        note.message
    }

    pub(crate) fn open_classic(d: &BleDevice) -> Result<Box<dyn Transport>, String> {
        let shown = if d.name.is_empty() { &d.id } else { &d.name };
        let _ = take_classic_failure();
        let opened: Opened = call("openBluetooth", json!({ "address": d.id })).map_err(|e| {
            let e = note_classic_failure(&e).to_string();
            explain(&e, |e| {
                if reason(e) == "not-paired" {
                    return args(
                        l(
                            "Verbindung zu %1 kam nicht zustande. Ist der Adapter im System gekoppelt (PIN meist 1234 oder 0000)?",
                            "Could not connect to %1. Is the adapter paired in the system (PIN usually 1234 or 0000)?",
                        ),
                        &[shown],
                    );
                }
                args(
                    l(
                        "Die Bluetooth-Verbindung zum Adapter ging nicht: %1",
                        "The Bluetooth connection to the adapter failed: %1",
                    ),
                    &[&e],
                )
            })
        })?;
        let name = if d.name.is_empty() {
            d.id.clone()
        } else {
            format!("{} ({})", d.name, d.id)
        };
        Ok(Box::new(BluetoothTransport {
            link: Link::new(opened.id),
            name,
        }))
    }

    pub(crate) fn kinds(d: &BleDevice) -> i32 {
        bluetooth_kinds(d)
    }
}

// --- Files of the system dialog -----------------------------------------------------------

#[derive(Deserialize)]
struct ReadFile {
    name: String,
    data: String,
}

/// Writes a file the save dialog handed out as a content:// address.
pub(crate) fn write_uri(uri: &str, data: &[u8]) -> Result<(), String> {
    call::<Value>(
        "writeUri",
        json!({ "uri": uri, "data": BASE64.encode(data) }),
    )
    .map(|_| ())
}

/// Reads a file the open dialog handed out: its name and its bytes.
pub(crate) fn read_uri(uri: &str) -> Result<(String, Vec<u8>), String> {
    let file: ReadFile = call("readUri", json!({ "uri": uri }))?;
    let bytes = BASE64.decode(file.data).map_err(|e| e.to_string())?;
    Ok((file.name, bytes))
}
