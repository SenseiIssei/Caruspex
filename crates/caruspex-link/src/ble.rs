//! ELM327 over Bluetooth LE, on btleplug.
//!
//! btleplug is asynchronous; the rest of Caruspex talks to adapters through
//! the blocking [`Transport`]. Everything Bluetooth therefore runs on one
//! small tokio runtime owned by this module, and the blocking calls hand
//! their work over to it and wait. They may be called from any thread that
//! is not itself driving that runtime.
//!
//! Safety rule: nothing is written to a device that
//! [`crate::ble_profile::is_obd_adapter`] does not recognise as an OBD
//! adapter, not even the descriptor write that switches notifications on.
//! Other devices (lamps, headphones, watches) are at most looked at.
//!
//! Classic Bluetooth (RFCOMM) is not part of btleplug; it lives in
//! [`crate::bt_classic`], and [`crate::bluetooth::scan_bluetooth_devices`]
//! scans for both kinds at once.

use std::collections::HashSet;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

use btleplug::api::{
    Central, CentralEvent, CentralState, CharPropFlags, Characteristic, Manager as _,
    Peripheral as _, ScanFilter, WriteType,
};
use btleplug::platform::{Adapter, Manager, Peripheral, PeripheralId};
use caruspex_i18n::l;
use futures::StreamExt;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

use crate::ble_gatt::{
    CONFIRM_MS, Confirmation, NotOpened, PAIRING_MS, after_switching_on, describe_services,
    pairs_first, plan_channel,
};
use crate::ble_profile::{BleCharacteristicDesc, BleServiceDesc, advertised_profile, scan_score};
use crate::transport::Transport;

pub use crate::bluetooth::{BleDevice, bluetooth_kinds, sort_devices};

fn runtime() -> Result<&'static Runtime, String> {
    static RUNTIME: OnceLock<Option<Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .thread_name("caruspex-ble")
                .enable_all()
                .build()
                .ok()
        })
        .as_ref()
        .ok_or_else(no_ble)
}

/// Runs a future on the Bluetooth runtime and waits for it, at most
/// `limit`. The worker thread waits here, and with it every job of the
/// app (Disconnect included), so a Bluetooth stack that stops answering
/// (some calls of btleplug have no time limit of their own) must not hold
/// it forever: after `limit` the future is dropped and the call fails.
fn run<F>(limit: Duration, future: F) -> Result<F::Output, String>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let rt = runtime()?;
    let (tx, rx) = std::sync::mpsc::channel();
    rt.spawn(async move {
        if let Ok(output) = tokio::time::timeout(limit, future).await {
            let _ = tx.send(output);
        }
    });
    rx.recv().map_err(|_| no_ble())
}

/// The longest a scan may take beyond the time it was asked to listen.
const SCAN_SLACK: Duration = Duration::from_secs(20);
/// The longest connecting may take: the search for the device (10 s), the
/// connection (15 s), the services (10 s) and the notifications (30 s
/// while the system asks for the pairing) have their own limits; this is for the calls between them that have none.
const OPEN_LIMIT: Duration = Duration::from_secs(90);

fn no_ble() -> String {
    l(
        "Dieses Gerät hat kein Bluetooth LE, das Caruspex nutzen kann.",
        "This device has no Bluetooth LE that Caruspex can use.",
    )
    .to_string()
}

fn describe_error(e: &btleplug::Error) -> String {
    match e {
        btleplug::Error::PermissionDenied => l(
            "Caruspex darf Bluetooth nicht verwenden. Bitte in den Systemeinstellungen unter Datenschutz erlauben.",
            "Caruspex is not allowed to use Bluetooth. Please allow it in the system settings under privacy.",
        )
        .to_string(),
        // NoAdapterAvailable is new in btleplug 0.12; before, a computer
        // without an adapter only showed up as an empty adapter list, which
        // central() answers with the same text.
        btleplug::Error::NotSupported(_) | btleplug::Error::NoAdapterAvailable => no_ble(),
        other => other.to_string(),
    }
}

/// The first Bluetooth adapter of the computer, shared by scans and
/// connections: a device found by one scan is only known to that adapter
/// object.
async fn central() -> Result<Adapter, String> {
    static CENTRAL: tokio::sync::OnceCell<Adapter> = tokio::sync::OnceCell::const_new();
    CENTRAL
        .get_or_try_init(|| async {
            let manager = Manager::new().await.map_err(|e| describe_error(&e))?;
            let adapters = manager.adapters().await.map_err(|e| describe_error(&e))?;
            adapters.into_iter().next().ok_or_else(no_ble)
        })
        .await
        .cloned()
}

/// iOS: the user said no to Bluetooth, or a rule of the device does. A
/// search would run its time and find nothing.
#[cfg(target_os = "ios")]
#[allow(unsafe_code)]
fn refused() -> bool {
    use objc2_core_bluetooth::{CBManager, CBManagerAuthorization};
    // SAFETY: a plain getter of the class.
    let now = unsafe { CBManager::authorization_class() };
    now == CBManagerAuthorization::Denied || now == CBManagerAuthorization::Restricted
}

async fn ensure_powered(central: &Adapter) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    if refused() {
        return Err(l(
            "Caruspex darf Bluetooth nicht benutzen. Bitte in den iOS-Einstellungen bei Caruspex einschalten und dann noch einmal versuchen.",
            "Caruspex may not use Bluetooth. Please switch it on in the iOS settings under Caruspex, then try again.",
        )
        .to_string());
    }
    if let Ok(CentralState::PoweredOff) = central.adapter_state().await {
        return Err(l("Bluetooth ist ausgeschaltet.", "Bluetooth is switched off.").to_string());
    }
    Ok(())
}

async fn device_of(p: &Peripheral) -> Option<BleDevice> {
    let props = p.properties().await.ok().flatten().unwrap_or_default();
    let name = props.local_name.unwrap_or_default().trim().to_string();
    let id = p.id().to_string();
    if id.is_empty() {
        return None;
    }
    let advertised: Vec<String> = props.services.iter().map(|u| u.to_string()).collect();
    let profile = advertised_profile(&advertised);
    Some(BleDevice {
        score: scan_score(&name, profile),
        id,
        name,
        rssi: i32::from(props.rssi.unwrap_or(0)),
        low_energy: true,
        classic: false,
        profile: profile.unwrap_or_default().to_string(),
        confirmed: false,
    })
}

/// The device an event of a search is about, if it was heard just now.
fn heard(event: CentralEvent) -> Option<PeripheralId> {
    match event {
        CentralEvent::DeviceDiscovered(id)
        | CentralEvent::DeviceUpdated(id)
        | CentralEvent::ManufacturerDataAdvertisement { id, .. }
        | CentralEvent::ServiceDataAdvertisement { id, .. }
        | CentralEvent::ServicesAdvertisement { id, .. }
        | CentralEvent::RssiUpdate { id, .. } => Some(id),
        _ => None,
    }
}

/// Windows, macOS and iOS keep every device ever seen until the program ends:
/// an adapter that was unplugged long ago would still be offered, and tried.
/// So a search lists what it heard itself, and what is connected, which is
/// quiet. Emptying the list of the system part instead would also cut
/// connections and drop objects iOS may still be working with.
const KEEPS_OLD_DEVICES: bool = cfg!(any(windows, target_vendor = "apple"));

async fn scan_async(milliseconds: u64) -> Result<Vec<BleDevice>, String> {
    let central = central().await?;
    ensure_powered(&central).await?;
    // Listening first, so nothing of this search is missed.
    let mut events = if KEEPS_OLD_DEVICES {
        central.events().await.ok()
    } else {
        None
    };
    central
        .start_scan(ScanFilter::default())
        .await
        .map_err(|e| describe_error(&e))?;
    let end = tokio::time::Instant::now() + Duration::from_millis(milliseconds);
    let mut now = HashSet::new();
    if let Some(events) = &mut events {
        while let Ok(Some(event)) = tokio::time::timeout_at(end, events.next()).await {
            now.extend(heard(event));
        }
    }
    tokio::time::sleep_until(end).await;
    let _ = central.stop_scan().await;
    let peripherals = central
        .peripherals()
        .await
        .map_err(|e| describe_error(&e))?;
    let mut found = Vec::new();
    for p in &peripherals {
        if events.is_some() && !now.contains(&p.id()) && !p.is_connected().await.unwrap_or(false) {
            continue;
        }
        if let Some(d) = device_of(p).await {
            found.push(d);
        }
    }
    sort_devices(&mut found);
    Ok(found)
}

/// Scans for Bluetooth LE devices for the given time and returns them, OBD
/// adapters first. The error is the reason when the system has no usable
/// Bluetooth.
pub(crate) fn scan_ble_devices(milliseconds: u64) -> Result<Vec<BleDevice>, String> {
    run(
        Duration::from_millis(milliseconds) + SCAN_SLACK,
        scan_async(milliseconds),
    )?
}

fn same_id(p: &Peripheral, id: &str) -> bool {
    p.id().to_string().eq_ignore_ascii_case(id) || p.address().to_string().eq_ignore_ascii_case(id)
}

/// The peripheral with this id, scanning for it if this adapter has not seen
/// it yet.
async fn find_peripheral(central: &Adapter, id: &str) -> Option<Peripheral> {
    let known = |list: Vec<Peripheral>| list.into_iter().find(|p| same_id(p, id));
    if let Some(p) = central.peripherals().await.ok().and_then(known) {
        return Some(p);
    }
    central.start_scan(ScanFilter::default()).await.ok()?;
    let mut found = None;
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(200)).await;
        if let Some(p) = central.peripherals().await.ok().and_then(known) {
            found = Some(p);
            break;
        }
    }
    let _ = central.stop_scan().await;
    found
}

fn could_not_connect(shown: &str, last_error: &str) -> String {
    let mut text = l(
        "Verbindung zu %1 kam nicht zustande",
        "Could not connect to %1",
    )
    .replace("%1", shown);
    if !last_error.is_empty() {
        text.push_str(": ");
        text.push_str(last_error);
    }
    text
}

struct Connected {
    peripheral: Peripheral,
    name: String,
    services: Vec<BleServiceDesc>,
    characteristics: Vec<Vec<Characteristic>>,
}

/// Connects and reads the services. Nothing is written.
async fn connect_and_discover(device: BleDevice) -> Result<Connected, String> {
    let shown = if device.name.is_empty() {
        device.id.clone()
    } else {
        device.name.clone()
    };
    let central = central().await?;
    ensure_powered(&central).await?;
    let Some(peripheral) = find_peripheral(&central, &device.id).await else {
        return Err(could_not_connect(&shown, ""));
    };
    let name = if device.name.is_empty() {
        device_of(&peripheral)
            .await
            .map(|d| d.name)
            .unwrap_or_default()
    } else {
        device.name.clone()
    };

    if !peripheral.is_connected().await.unwrap_or(false) {
        match tokio::time::timeout(Duration::from_millis(15000), peripheral.connect()).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(could_not_connect(&shown, &describe_error(&e))),
            Err(_) => return Err(could_not_connect(&shown, "")),
        }
    }
    let discovered =
        tokio::time::timeout(Duration::from_millis(10000), peripheral.discover_services()).await;
    if !matches!(discovered, Ok(Ok(()))) {
        let _ = peripheral.disconnect().await;
        return Err(l(
            "Das Gerät hat seine Dienste nicht gemeldet.",
            "The device did not report its services.",
        )
        .to_string());
    }

    // The characteristics in the order they are described, so the indices
    // of the chosen channel point back to them.
    let mut services = Vec::new();
    let mut characteristics = Vec::new();
    for service in peripheral.services() {
        let mut desc = BleServiceDesc {
            uuid: service.uuid.to_string(),
            characteristics: Vec::new(),
        };
        let mut list = Vec::new();
        for c in service.characteristics {
            let p = c.properties;
            desc.characteristics.push(BleCharacteristicDesc {
                uuid: c.uuid.to_string(),
                notify: p.contains(CharPropFlags::NOTIFY),
                indicate: p.contains(CharPropFlags::INDICATE),
                write: p.contains(CharPropFlags::WRITE),
                write_no_response: p.contains(CharPropFlags::WRITE_WITHOUT_RESPONSE),
            });
            list.push(c);
        }
        services.push(desc);
        characteristics.push(list);
    }
    Ok(Connected {
        peripheral,
        name,
        services,
        characteristics,
    })
}

/// What waits for the next read at most, as in [`crate::tcp`]. An answer is
/// far shorter; without a limit an adapter that keeps sending while nobody
/// reads would fill the memory.
const WAITING_LIMIT: usize = 64 * 1024;

struct Shared {
    buffer: Mutex<Vec<u8>>,
    ready: Condvar,
    disconnected: AtomicBool,
}

impl Shared {
    fn push(&self, data: &[u8]) {
        if let Ok(mut b) = self.buffer.lock() {
            let room = WAITING_LIMIT.saturating_sub(b.len());
            b.extend_from_slice(&data[..data.len().min(room)]);
        }
        self.ready.notify_all();
    }
    fn hang_up(&self) {
        self.disconnected.store(true, Ordering::SeqCst);
        self.ready.notify_all();
    }
}

/// An ELM327 behind a Bluetooth LE serial channel.
pub struct BleTransport {
    peripheral: Peripheral,
    write_char: Characteristic,
    write_type: WriteType,
    chunk: usize,
    shared: Arc<Shared>,
    tasks: Vec<JoinHandle<()>>,
    name: String,
    profile: String,
    services: String,
}

impl BleTransport {
    /// Connects, finds the serial channel and switches notifications on.
    /// Refuses every device that is neither recognised as an OBD adapter nor
    /// confirmed by the user, before anything is written to it.
    pub fn open(device: &BleDevice) -> Result<Self, NotOpened> {
        if let Err(error) = crate::hardware_guard::reject_real_hardware() {
            return Err(NotOpened::from(error));
        }
        let device = device.clone();
        run(OPEN_LIMIT, Self::open_async(device))?
    }

    async fn open_async(device: BleDevice) -> Result<Self, NotOpened> {
        let label = format!(
            "Bluetooth LE {}",
            if device.name.is_empty() {
                &device.id
            } else {
                &device.name
            }
        );
        let c = connect_and_discover(device.clone()).await?;
        let services = describe_services(&device, &c.services);
        let not_opened = |text: String| NotOpened {
            text,
            services: services.clone(),
        };
        // The same choice and the same refusal as on Android.
        let plan = match plan_channel(&c.name, device.confirmed, &c.services) {
            Ok(plan) => plan,
            Err(e) => {
                let _ = c.peripheral.disconnect().await;
                return Err(not_opened(e));
            }
        };
        let notify_char = c.characteristics[plan.service][plan.notify].clone();
        let write_char = c.characteristics[plan.service][plan.write].clone();
        let peripheral = c.peripheral;
        let shared = Arc::new(Shared {
            buffer: Mutex::new(Vec::new()),
            ready: Condvar::new(),
            disconnected: AtomicBool::new(false),
        });
        let mut tasks = Vec::new();

        // The stream first: notifications that arrive before anyone listens
        // are dropped.
        let mut stream = match peripheral.notifications().await {
            Ok(s) => s,
            Err(e) => {
                let _ = peripheral.disconnect().await;
                return Err(not_opened(could_not_connect(&label, &describe_error(&e))));
            }
        };
        let pump_shared = shared.clone();
        let wanted = notify_char.uuid;
        tasks.push(tokio::spawn(async move {
            while let Some(n) = stream.next().await {
                if n.uuid == wanted {
                    pump_shared.push(&n.value);
                }
            }
            pump_shared.hang_up();
        }));
        if let Ok(central) = central().await
            && let Ok(mut events) = central.events().await
        {
            let id = peripheral.id();
            let watch_shared = shared.clone();
            tasks.push(tokio::spawn(async move {
                while let Some(event) = events.next().await {
                    if let CentralEvent::DeviceDisconnected(gone) = event
                        && gone == id
                    {
                        watch_shared.hang_up();
                        break;
                    }
                }
            }));
        }

        // Notifications (or indications) on through the CCC descriptor. Most
        // adapters are usable even if the confirmation does not come in
        // time; one that wants to be paired is not.
        let patience = if pairs_first(&c.name) {
            PAIRING_MS
        } else {
            CONFIRM_MS
        };
        let outcome = match tokio::time::timeout(
            Duration::from_millis(patience),
            peripheral.subscribe(&notify_char),
        )
        .await
        {
            Ok(Ok(())) => Confirmation::Done,
            Ok(Err(btleplug::Error::PermissionDenied)) => Confirmation::Denied,
            Ok(Err(_)) => Confirmation::Failed,
            Err(_) => Confirmation::Late,
        };
        if let Err(e) = after_switching_on(&c.name, outcome) {
            for t in &tasks {
                t.abort();
            }
            let _ = peripheral.disconnect().await;
            return Err(not_opened(e));
        }

        if shared.disconnected.load(Ordering::SeqCst) {
            for t in &tasks {
                t.abort();
            }
            return Err(not_opened(could_not_connect(&label, "")));
        }
        Ok(Self {
            peripheral,
            write_type: if plan.write_without_response {
                WriteType::WithoutResponse
            } else {
                WriteType::WithResponse
            },
            write_char,
            // btleplug can tell the negotiated MTU since 0.12, but not every
            // system reports it reliably; 20 bytes fit into every ATT packet.
            chunk: 20,
            shared,
            tasks,
            name: label,
            profile: plan.profile,
            services,
        })
    }

    /// What the device offers ([`describe_services`]).
    pub fn services(&self) -> &str {
        &self.services
    }

    /// Which channel was used ("FFF0", "18F0", "generic", ...), for the log.
    pub fn profile(&self) -> &str {
        &self.profile
    }

    fn disconnected(&self) -> bool {
        self.shared.disconnected.load(Ordering::SeqCst)
    }
}

impl Transport for BleTransport {
    fn write(&mut self, data: &[u8]) -> bool {
        if self.disconnected() {
            return false;
        }
        for piece in data.chunks(self.chunk) {
            let p = self.peripheral.clone();
            let c = self.write_char.clone();
            let kind = self.write_type;
            let bytes = piece.to_vec();
            let sent = run(Duration::from_millis(5000), async move {
                tokio::time::timeout(Duration::from_millis(2000), p.write(&c, &bytes, kind)).await
            });
            if !matches!(sent, Ok(Ok(Ok(())))) {
                return false;
            }
        }
        !self.disconnected()
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        let started = std::time::Instant::now();
        let Ok(mut buffer) = self.shared.buffer.lock() else {
            return Vec::new();
        };
        if buffer.is_empty() && !self.disconnected() {
            let waited = self.shared.ready.wait_timeout_while(
                buffer,
                Duration::from_millis(timeout_ms),
                |b| b.is_empty() && !self.shared.disconnected.load(Ordering::SeqCst),
            );
            match waited {
                Ok((b, _)) => buffer = b,
                Err(_) => return Vec::new(),
            }
        }
        if buffer.is_empty() && self.disconnected() {
            // The adapter is gone: the wait above ends at once, every time.
            drop(buffer);
            crate::timing::wait_out(started, timeout_ms);
            return Vec::new();
        }
        std::mem::take(&mut *buffer)
    }

    fn flush_input(&mut self) {
        if let Ok(mut b) = self.shared.buffer.lock() {
            b.clear();
        }
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn lost(&mut self) -> bool {
        self.disconnected()
    }
}

impl Drop for BleTransport {
    fn drop(&mut self) {
        for t in &self.tasks {
            t.abort();
        }
        let p = self.peripheral.clone();
        let _ = run(Duration::from_millis(6000), async move {
            let _ = tokio::time::timeout(Duration::from_millis(3000), p.disconnect()).await;
        });
    }
}

#[cfg(test)]
mod tests {
    // The device list tests (order, kinds) live in crate::bluetooth.
    use super::*;

    #[test]
    fn a_call_that_never_finishes_gives_up_after_its_limit() {
        let started = std::time::Instant::now();
        let outcome = run(Duration::from_millis(100), std::future::pending::<()>());
        assert!(outcome.is_err());
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(run(Duration::from_millis(1000), async { 7 }), Ok(7));
    }

    #[test]
    #[ignore = "needs Bluetooth and a few devices in range"]
    fn a_search_lists_only_what_it_heard_itself() {
        let before = scan_ble_devices(4000).unwrap();
        assert!(!before.is_empty(), "nothing in range");
        // Too short to hear them all again.
        let now = scan_ble_devices(0).unwrap();
        println!("{} devices, then {}", before.len(), now.len());
        assert!(now.len() < before.len());
    }

    #[test]
    fn what_nobody_reads_does_not_grow_without_end() {
        let shared = Shared {
            buffer: Mutex::new(Vec::new()),
            ready: Condvar::new(),
            disconnected: AtomicBool::new(false),
        };
        shared.push(b"41 0C 1A F8\r");
        for _ in 0..10_000 {
            shared.push(&[b'x'; 20]);
        }
        let waiting = shared.buffer.lock().unwrap();
        assert_eq!(waiting.len(), WAITING_LIMIT);
        assert!(waiting.starts_with(b"41 0C 1A F8\r"));
    }

    #[test]
    fn connect_error_text() {
        caruspex_i18n::with_language(caruspex_i18n::Language::English, || {
            assert_eq!(could_not_connect("OBDII", ""), "Could not connect to OBDII");
            assert_eq!(
                could_not_connect("OBDII", "timeout"),
                "Could not connect to OBDII: timeout"
            );
        });
    }
}
