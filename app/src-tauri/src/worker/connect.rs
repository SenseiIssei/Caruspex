// Connecting: serial ports and the search over all of them, Wi-Fi, Bluetooth
// LE and classic, ENET and DoIP, CAN interfaces, the demo car, recordings to
// replay, and the way that worked last time first. Also recording and
// closing.
use std::sync::atomic::AtomicBool;

use caruspex_advice::connect_help::LinkKind;
use caruspex_i18n::l;
use caruspex_link::ble_gatt::unknown_device_text;
use caruspex_link::bluetooth::BleDevice;
use caruspex_link::elm327::order_leaves_out_can;
#[cfg(not(target_os = "android"))]
use caruspex_link::enumerate_ports;
use caruspex_link::introduction::{Introduction, ask_who, known_by_name};
use caruspex_link::wifi_known::addresses_to_try;
use caruspex_link::{StnBus, TcpTransport, Transport};
use caruspex_net::bit_rate::NoRate;
use caruspex_net::{
    CanElm, find_can_stick, gs_usb, open_can_interface, open_network_car, try_can_interface,
};
use caruspex_protocols::functions::Port;
use caruspex_record::{
    ReplayPacing, ReplayTransport, active_recording, recording_summary, start_recording,
    stop_recording,
};
use caruspex_vehicles::catalog::never_over_can_text;
use serde_json::json;

#[cfg(not(target_os = "android"))]
use super::ble;
use super::link::{PortOpener, abandonable, exclusive, open_serial_port, open_serial_transport};
use super::{Job, Worker};
// Android: USB adapters and classic Bluetooth through the Java side.
#[cfg(target_os = "android")]
use crate::android::{ble, enumerate_ports};
use crate::rows::*;
use crate::texts::{args, w};

/// The protocol order a connect job carries; ENET, CAN and the demo choose
/// their own.
fn protocol_order_of(job: &Job) -> String {
    match job {
        Job::OpenSerial { protocol_order, .. }
        | Job::OpenTcp { protocol_order, .. }
        | Job::OpenBle { protocol_order, .. }
        | Job::OpenReplay { protocol_order, .. } => protocol_order.clone(),
        _ => "54312678".to_string(),
    }
}

/// How the baud rates of one serial port went.
enum PortEnd {
    Connected,
    /// Disconnect was asked for.
    Stopped,
    /// The port did not open.
    Closed(String),
    /// It opened, but there is no connection to a car.
    NoCar(String),
}

/// "COM7, 38400 baud, protocol 6" for the log.
fn route_text(route: &ConnectRoute) -> String {
    let mut parts = vec![if route.name.is_empty() {
        route.device.clone()
    } else {
        route.name.clone()
    }];
    if route.baud > 0 {
        parts.push(format!("{} Baud", route.baud));
    }
    if !route.protocol.is_empty() {
        parts.push(args(l("Protokoll %1", "protocol %1"), &[&route.protocol]));
    }
    parts.retain(|p| !p.is_empty());
    parts.join(", ")
}

/// Holds Android Wi-Fi binding during a connect attempt and unbinds on drop
/// unless the connection succeeded and `keep()` was called.
#[cfg(target_os = "android")]
pub(super) struct WifiBindGuard {
    keep: bool,
}

#[cfg(target_os = "android")]
impl WifiBindGuard {
    fn bind() -> Self {
        crate::android::bind_wifi(true);
        Self { keep: false }
    }
    /// For a CAN interface over Wi-Fi; the others need no network.
    pub(super) fn for_can(spec: &str) -> Option<Self> {
        over_wifi(spec).then(Self::bind)
    }
    pub(super) fn keep(mut self) {
        self.keep = true;
    }
}

#[cfg(target_os = "android")]
impl Drop for WifiBindGuard {
    fn drop(&mut self) {
        if !self.keep {
            crate::android::bind_wifi(false);
        }
    }
}

/// "net:192.168.4.1:23@500000": a CAN interface over Wi-Fi.
pub(super) fn over_wifi(spec: &str) -> bool {
    spec.starts_with("net:")
}

/// Opens a CAN interface with `open`. One over Wi-Fi may be out of range,
/// which takes many seconds, so Disconnect ends the wait (`None`). The
/// others stay on this thread, where their drivers want to be.
pub(super) fn open_can_with<T: Send + 'static>(
    stop: &AtomicBool,
    spec: &str,
    open: impl FnOnce(&str) -> T + Send + 'static,
) -> Option<T> {
    if !over_wifi(spec) {
        return Some(open(spec));
    }
    let base = spec.rsplit_once('@').map_or(spec, |(base, _)| base);
    // The same turn as the Wi-Fi adapter search on this address.
    let key = base.replacen("net:", "tcp:", 1);
    let spec = spec.to_string();
    exclusive(stop, &key, move || open(&spec))
}

/// Whether classic Bluetooth is tried after Bluetooth LE did not lead to a
/// connection: the adapter has classic Bluetooth, the user did not cancel
/// the attempt, and the failure was not only the car staying silent after
/// the adapter itself had answered over Bluetooth LE. Classic Bluetooth
/// reaches the same adapter and the same car, so it would only search the
/// protocols again.
fn classic_follows_failed_ble(classic: bool, cancelled: bool, car_did_not_answer: bool) -> bool {
    classic && !cancelled && !car_did_not_answer
}

/// A remembered port. On Windows its name has no slash of any kind; one with
/// them would lead to a device or a pipe somewhere else.
fn is_port_name(device: &str) -> bool {
    let name = device.strip_prefix(r"\\.\").unwrap_or(device);
    !name.is_empty() && !(cfg!(windows) && name.contains(['/', '\\']))
}

impl Worker {
    /// Hands a ready transport to the ELM327 driver and reports the result.
    pub(super) fn finish_connect(
        &mut self,
        transport: Box<dyn Transport>,
        protocol_order: &str,
        report_failure: bool,
    ) -> bool {
        match self.try_connect(transport, protocol_order) {
            Ok(()) => true,
            Err(error) => {
                if report_failure {
                    self.connect_failed(error);
                } else {
                    self.log(error);
                }
                false
            }
        }
    }

    /// Hands a ready transport to the ELM327 driver; on success reports the
    /// connection, on failure only notes what the driver found out.
    pub(super) fn try_connect(
        &mut self,
        transport: Box<dyn Transport>,
        protocol_order: &str,
    ) -> Result<(), String> {
        // A check of the whole car wants every attempt in its log.
        let transport = match &self.raw_log {
            Some(raw) => raw.around(transport),
            None => transport,
        };
        // An order without CAN is a car that must never be asked over it.
        let without_can = order_leaves_out_can(protocol_order);
        self.elm.set_can_allowed(!without_can);
        self.never_over_can &= self.coming_back;
        // Over a KKL cable there is no CAN to leave out, whatever the car.
        if without_can && !self.coming_back && !self.facts.kkl {
            self.log(never_over_can_text());
        }
        if let Some(kbit) = self.truck_request {
            return self.try_connect_truck(transport, kbit);
        }
        self.facts.port_opened = Some(true);
        self.facts.port_busy = false;
        self.protocol_order = protocol_order.to_string();
        let order = prefer_protocol(protocol_order, &self.prefer_protocol);
        self.elm.set_unfinished_write(self.writes.unfinished());
        let result = self.elm.connect(transport, &order);
        // When several ports or rates are tried, the attempt where the
        // adapter answered says the most; a silent one does not replace it.
        let trace = self.elm.connect_trace().clone();
        if trace.adapter_answered || self.facts.adapter_answered != Some(true) {
            self.facts.adapter_answered = Some(trace.adapter_answered);
            self.facts.adapter_id = trace.adapter_id;
            self.facts.protocols_tried = trace.protocols_tried;
            self.facts.bus_error = trace.bus_error;
        }
        self.facts.only_echo |= trace.only_echo;
        if let Err(error) = result {
            // Let go of the port, so the next baud rate (or the SLCAN probe)
            // can open it again.
            self.elm.disconnect();
            return Err(error);
        }
        // On CAN several control units may answer; with headers on, every
        // fault keeps the unit it came from.
        if self.elm.is_can() {
            self.elm.set_headers(true);
        }
        self.obd_ready = true;
        #[cfg(desktop)]
        {
            self.loan = None;
        }
        self.connected_at = Some(super::clock::worker_now());
        if !self.coming_back {
            self.carried_tries = 0;
        }
        self.watch_link();
        self.forget_car_quiet();
        self.batch_refused.clear();
        if self.coming_back {
            self.watch.came_back();
        } else {
            self.watch.start_over();
        }
        self.uds_bus = StnBus::HighSpeed;
        self.switch_rate = None;
        self.car_family = None;
        self.built_by_another = false;
        self.car_vin.clear();
        self.vin_asked = false;
        self.diesel_unit = false;
        // Said about a car without a VIN, and this may be another one.
        self.picked_model.take_if(|(vin, _)| vin.is_empty());
        self.left_out.clear();
        self.silence.forget();
        self.found_units.clear();
        if !self.coming_back {
            self.runtime_derived_values.clear();
            self.battery = Default::default();
        }
        self.other_bus_units.clear();
        self.older_units.clear();
        self.unit_faults = None;
        self.cluster_km = None;
        // The extra CAN buses an OBDLink can switch to ("ms", "sw"), for the
        // control unit page. "switch": the user may get there by hand.
        let mut stn_buses: Vec<&str> = self.elm.stn_extra_buses().iter().map(|b| b.key()).collect();
        if self.may_have_switch() {
            stn_buses.push("switch");
        }
        let mut route = self.route.clone();
        let protocol = self.elm.protocol_id();
        if protocol != '0' {
            route.protocol = protocol.to_string();
        }
        // A KKL cable has no ELM327, whatever answers for one inside.
        let adapter = if self.facts.kkl {
            w("KKL-Kabel", "KKL cable")
        } else {
            self.elm.version().to_string()
        };
        self.emit(
            "connected",
            json!({
                "adapter": adapter,
                "transport": self.elm.transport_name(),
                "protocol": self.elm.protocol_text(),
                "rawCan": self.can_link.is_some(),
                // The pages for older VAG cars can go through this adapter.
                "olderVag": !self.older_ways().is_empty(),
                "port": self.port().key(),
                "stnBuses": stn_buses,
                "route": route,
                // A lost connection that came back by itself: no reason to
                // leave the page the user is on.
                "again": self.coming_back,
            }),
        );
        self.coming_back = false;
        self.car_recent_connected();
        self.sync_calibration_poll();
        // A new connection can follow another car or a truck.
        self.note_fuel_economy_plan();
        Ok(())
    }

    /// What the car is connected through, for the table of functions.
    pub(super) fn port(&self) -> Port {
        if self.facts.kkl {
            if cfg!(target_os = "android") {
                Port::KklOnPhone
            } else {
                Port::KklCable
            }
        } else if self.elm.network_car() {
            if self.elm.without_obd() {
                Port::NetworkNoObd
            } else {
                Port::Network
            }
        } else if self.can_link.is_some() {
            Port::CanInterface
        } else if !self.elm.is_stn() {
            Port::Elm327
        } else if self.elm.is_can() {
            Port::ObdLink
        } else {
            Port::ObdLinkNoCan
        }
    }

    /// The way that worked last time for this car, then the search the user
    /// asked for. The second attempt only runs when no adapter answered on
    /// the first: an adapter that answered has already been through every
    /// protocol, the car is the problem there, and that is reported.
    pub(super) fn open_remembered(&mut self, route: ConnectRoute, then: Job) {
        self.log(args(
            l(
                "Versuche zuerst den Weg, der zuletzt ging: %1",
                "Trying the way that worked last time first: %1",
            ),
            &[&route_text(&route)],
        ));
        self.prefer_protocol = route.protocol.clone();
        self.quiet = Some(None);
        self.open_route(&route, &protocol_order_of(&then));
        let error = self.quiet.take().flatten();
        if self.elm.connected() || self.truck_connected() {
            self.prefer_protocol.clear();
            return;
        }
        // Cancelled: the attempt that ran has said so already.
        if self.interrupted() {
            self.prefer_protocol.clear();
            return;
        }
        // A CAN interface always "answers" (its ELM front end is ours); a
        // bit rate chosen now that differs from the remembered one is
        // still worth its own try.
        let other_rate = matches!(&then, Job::OpenCan { spec } if *spec != route.device);
        if self.facts.adapter_answered == Some(true)
            && !other_rate
            && let Some(error) = error
        {
            self.prefer_protocol.clear();
            self.connect_failed(error);
            return;
        }
        self.log(l(
            "Der gemerkte Weg geht diesmal nicht, suche wie gewohnt.",
            "The remembered way does not work this time, searching as usual.",
        ));
        self.handle(then);
        self.prefer_protocol.clear();
    }

    /// The way a connection went once more.
    pub(super) fn open_route(&mut self, route: &ConnectRoute, protocol_order: &str) {
        // The usual rates when the remembered one is unknown.
        let baud = i32::try_from(route.baud).unwrap_or(0);
        match route.kind.as_str() {
            "serial" if is_port_name(&route.device) => {
                self.open_serial(&route.device, baud, protocol_order)
            }
            "tcp" => {
                let (host, port) = route
                    .device
                    .rsplit_once(':')
                    .and_then(|(h, p)| p.parse().ok().map(|p| (h.to_string(), p)))
                    .unwrap_or((route.device.clone(), 35000));
                self.open_tcp(&host, port, protocol_order)
            }
            "ble" if !route.device.is_empty() => {
                // Only an adapter that worked once is remembered.
                self.open_ble(
                    &route.device,
                    &route.name,
                    route.kinds,
                    true,
                    protocol_order,
                )
            }
            "can" if !route.device.is_empty() => self.open_can(&route.device),
            "kkl" if !route.device.is_empty() => self.open_kkl_obd(&route.device),
            "enet" => self.open_enet(&route.device),
            _ => {}
        }
    }

    pub(super) fn open_serial(&mut self, device: &str, baud: i32, protocol_order: &str) {
        if self.demo_clock_active() {
            self.connect_failed("--demo-clock cannot be used with real hardware".to_string());
            return;
        }
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Usb);

        // An empty device means: look for the adapter on every port. Only
        // the usual rates are tried there, otherwise a computer with many
        // ports would keep the user waiting for minutes.
        let searching = device.is_empty();
        let devices: Vec<String> = if searching {
            let list: Vec<String> = enumerate_ports().into_iter().map(|p| p.device).collect();
            self.facts.ports_found = Some(list.len());
            if list.is_empty() {
                // A candleLight stick has no serial port.
                match self.search_usb_sticks(protocol_order) {
                    Some(Ok(())) => return,
                    Some(Err(error)) => {
                        self.busy(false);
                        self.connect_failed(error);
                        return;
                    }
                    None => {}
                }
                if self.stop_connecting() {
                    return;
                }
                self.busy(false);
                self.connect_failed(w(
                    "Kein Anschluss gefunden. Ist der Adapter eingesteckt, und ist ein Bluetooth-Adapter gekoppelt?",
                    "No port found. Is the adapter plugged in, and is the Bluetooth adapter paired?",
                ));
                return;
            }
            list
        } else {
            vec![device.to_string()]
        };
        self.names_met(devices.iter());
        let bauds: Vec<u32> = if baud > 0 {
            vec![baud as u32]
        } else if searching {
            vec![38400, 115200, 9600]
        } else {
            vec![38400, 9600, 115200, 500000]
        };

        let mut error = String::new();
        // A CAN stick was there, but it could not be used.
        let mut stick_error: Option<String> = None;
        // A KKL cable was on one of the ports.
        let mut echo_error: Option<String> = None;
        let mut any_opened = false;
        for candidate_device in &devices {
            if searching {
                self.log(args(
                    &w("Probiere %1 ...", "Trying %1 ..."),
                    &[candidate_device],
                ));
            }
            let (opened_here, only_echo) = match self.try_port(
                candidate_device,
                &bauds,
                searching,
                protocol_order,
                open_serial_transport,
            ) {
                PortEnd::Connected => {
                    if searching {
                        self.emit("adapter_found", json!({ "device": candidate_device }));
                    }
                    self.busy(false);
                    self.refresh_status_and_faults();
                    return;
                }
                PortEnd::Stopped => return,
                PortEnd::Closed(e) => {
                    // While searching, ports that do not open (paired
                    // Bluetooth ports out of reach) say nothing about the
                    // adapter; one that opened before counts.
                    if !(searching && any_opened) {
                        self.port_failed(&e);
                    }
                    error = e;
                    (false, false)
                }
                PortEnd::NoCar(e) => {
                    error = e;
                    (true, self.elm.connect_trace().only_echo)
                }
            };
            any_opened |= opened_here;
            if only_echo {
                echo_error = Some(error.clone());
            }
            // Only a port that opened can hold a CAN stick. It leads to CAN, so
            // not for a car kept off it, and it does not echo.
            if searching && opened_here && !only_echo && !order_leaves_out_can(protocol_order) {
                // No ELM327 here; perhaps a stick that hands over raw frames.
                let port = candidate_device.clone();
                let key = format!("serial:{port}");
                let found = exclusive(&self.interrupt, &key, move || {
                    find_can_stick(&port, &open_serial_transport)
                });
                if self.stop_connecting() {
                    return;
                }
                if let Some(Some(stick)) = found {
                    match self.use_found_stick(&format!("stick:{candidate_device}"), stick) {
                        Ok(()) => {
                            self.emit("adapter_found", json!({ "device": candidate_device }));
                            return;
                        }
                        Err(e) => stick_error = Some(e),
                    }
                    if self.stop_connecting() {
                        return;
                    }
                }
            }
            if !searching {
                self.busy(false);
                self.connect_failed(error);
                return;
            }
        }
        if searching {
            match self.search_usb_sticks(protocol_order) {
                Some(Ok(())) => return,
                Some(Err(error)) => stick_error = Some(error),
                None => {}
            }
            if self.stop_connecting() {
                return;
            }
        }
        self.busy(false);
        // An adapter without an answer from the car says more than the cable.
        if self.facts.adapter_answered == Some(true) {
            self.facts.only_echo = false;
            echo_error = None;
        }
        self.connect_failed(if let Some(error) = stick_error.or(echo_error) {
            error
        } else if searching {
            w(
                "An keinem Anschluss hat ein ELM327 geantwortet. Zündung an und Adapter richtig eingesteckt?",
                "No ELM327 answered on any port. Is the ignition on and the adapter properly plugged in?",
            )
        } else {
            error
        });
    }

    /// Tries the baud rates on one port. `searching`: nobody chose this port,
    /// so after the first rate a short question has to find the adapter
    /// before the whole connecting starts.
    fn try_port(
        &mut self,
        device: &str,
        bauds: &[u32],
        searching: bool,
        protocol_order: &str,
        open: PortOpener,
    ) -> PortEnd {
        let mut end = PortEnd::Closed(String::new());
        for (i, &b) in bauds.iter().enumerate() {
            let ask = searching && i > 0;
            let opened = open_serial_port(&self.interrupt, open, device, b, ask);
            if self.stop_connecting() {
                return PortEnd::Stopped;
            }
            let port = match opened {
                Some(Ok(port)) => port,
                // It opened at another rate: what that one said counts more.
                Some(Err(_)) if searching && i > 0 => return end,
                Some(Err(e)) => return PortEnd::Closed(e),
                None => return PortEnd::Stopped,
            };
            if !self.facts.bauds_tried.contains(&b) {
                self.facts.bauds_tried.push(b);
            }
            self.log(args(
                &w("Anschluss %1 offen bei %2 Baud", "Port %1 open at %2 baud"),
                &[&device, &b],
            ));
            let Some(port) = port else {
                continue;
            };
            self.route = ConnectRoute {
                kind: "serial".into(),
                device: device.to_string(),
                baud: b,
                ..ConnectRoute::default()
            };
            let error = match self.try_connect(port, protocol_order) {
                Ok(()) => return PortEnd::Connected,
                Err(_) if self.stop_connecting() => return PortEnd::Stopped,
                Err(e) => e,
            };
            // The adapter understood this rate, the car is the problem:
            // other rates will not help. A cable that only echoes does so at
            // every rate.
            let trace = self.elm.connect_trace();
            let stop = trace.adapter_answered || trace.only_echo;
            // The last error of a chosen port goes out with the failure, the
            // others only into the log.
            if searching || (!stop && i + 1 < bauds.len()) {
                self.log(error.clone());
            }
            end = PortEnd::NoCar(error);
            if stop {
                break;
            }
        }
        end
    }

    /// The search for candleLight sticks, which are no serial port. `None`:
    /// none plugged in, or the car must not be asked over CAN.
    fn search_usb_sticks(&mut self, protocol_order: &str) -> Option<Result<(), String>> {
        if order_leaves_out_can(protocol_order) {
            return None;
        }
        let found = exclusive(&self.interrupt, "stick:usb", || {
            let first = gs_usb::channels().into_iter().next()?;
            let front = try_can_interface(&format!("{}@auto", first.spec), &open_serial_transport);
            Some((first.spec, front))
        });
        let (spec, front) = found??;
        Some(self.use_found_stick(&spec, front))
    }

    /// A CAN stick the search found: connect through it. On success the
    /// connection is reported and the first values are read.
    fn use_found_stick(&mut self, spec: &str, stick: Result<CanElm, NoRate>) -> Result<(), String> {
        let front = stick.map_err(|no| {
            if no.silent {
                self.silent_stick = Some(spec.to_string());
            }
            no.text
        })?;
        self.log(args(
            l("CAN-Stick gefunden: %1", "CAN stick found: %1"),
            &[&front.name()],
        ));
        self.facts.can_bit_rate = front.bitrate();
        self.can_link = Some(front.shared_link());
        self.route = ConnectRoute {
            kind: "can".into(),
            device: format!("{spec}@{}", front.bitrate()),
            ..ConnectRoute::default()
        };
        if let Err(error) = self.try_connect(Box::new(front), "67") {
            self.can_link = None;
            self.log(error.clone());
            return Err(error);
        }
        self.busy(false);
        self.refresh_status_and_faults();
        Ok(())
    }

    pub(super) fn open_tcp(&mut self, host: &str, port: i32, protocol_order: &str) {
        if self.demo_clock_active() {
            self.connect_failed("--demo-clock cannot be used with real hardware".to_string());
            return;
        }
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Wifi);
        // A phone sends sockets out over mobile data otherwise. Unbinds on
        // any failure path so the phone is not stuck without internet between
        // reconnect tries.
        #[cfg(target_os = "android")]
        let wifi_guard = WifiBindGuard::bind();
        let ways = addresses_to_try(host, port.clamp(0, 65535) as u16);
        let several = ways.len() > 1;
        // The most telling error: an adapter that answered, then one that
        // could be reached, then the address that was asked for.
        let mut error: Option<String> = None;
        let mut any_opened = false;
        for (address, number) in ways {
            if several {
                self.log(args(
                    l("Versuche %1 ...", "Trying %1 ..."),
                    &[&format!("{address}:{number}")],
                ));
            }
            // One attempt per address at a time: many Wi-Fi adapters take a
            // single client, and an abandoned attempt may still hold it.
            let key = format!("tcp:{address}:{number}");
            let target = address.clone();
            let opened = exclusive(&self.interrupt, &key, move || {
                let mut transport = TcpTransport::new();
                transport.open(&target, number).map(|()| transport)
            });
            if self.stop_connecting() {
                return;
            }
            let transport = match opened {
                Some(Ok(transport)) => transport,
                Some(Err(e)) => {
                    if !any_opened && (error.is_none() || address == host) {
                        error = Some(e);
                    }
                    continue;
                }
                None => return,
            };
            any_opened = true;
            self.route = ConnectRoute {
                kind: "tcp".into(),
                device: format!("{address}:{number}"),
                ..ConnectRoute::default()
            };
            match self.try_connect(Box::new(transport), protocol_order) {
                Ok(()) => {
                    #[cfg(target_os = "android")]
                    wifi_guard.keep();
                    self.busy(false);
                    self.refresh_status_and_faults();
                    return;
                }
                Err(e) => error = Some(e),
            }
            if self.stop_connecting() {
                return;
            }
            // The adapter is found, the car is what does not answer.
            if self.facts.adapter_answered == Some(true) {
                break;
            }
            // No ELM327 at one of the known addresses: perhaps raw CAN. Not
            // for a car kept off it, and a truck has its own choice for that.
            if several && self.truck_request.is_none() && !order_leaves_out_can(protocol_order) {
                let spec = format!("net:{address}:{number}");
                let auto = format!("{spec}@auto");
                let found = exclusive(&self.interrupt, &key, move || {
                    try_can_interface(&auto, &open_serial_transport)
                });
                if self.stop_connecting() {
                    return;
                }
                // A stick is there if it could be opened or the bus was silent.
                if let Some(stick) =
                    found.filter(|f| f.as_ref().map_or_else(|no| no.silent, |_| true))
                {
                    match self.use_found_stick(&spec, stick) {
                        Ok(()) => {
                            #[cfg(target_os = "android")]
                            wifi_guard.keep();
                            return;
                        }
                        Err(e) => error = Some(e),
                    }
                    break;
                }
            }
        }
        self.busy(false);
        let error = error.unwrap_or_default();
        if !any_opened {
            self.port_failed(&error);
        }
        self.connect_failed(error);
    }

    /// Names of devices that may stand in the messages from now on, for the
    /// problem report to take out. The interface does not get this.
    pub(super) fn names_met<'a>(&self, names: impl Iterator<Item = &'a String>) {
        self.emit("names_met", names.collect::<Vec<_>>());
    }

    pub(super) fn scan_ble(&mut self, milliseconds: i32) {
        self.busy(true);
        let (devices, error) = ble::scan(milliseconds);
        self.busy(false);
        self.emit(
            "ble_scan_finished",
            json!({ "devices": devices, "error": error }),
        );
    }

    /// Asks a device with an unknown name who it is. An error if it does not
    /// answer like an OBD adapter; nothing else may be sent this way then.
    /// True in the error: it did not answer at all.
    fn get_acquainted(
        &mut self,
        d: &BleDevice,
        transport: &mut dyn Transport,
    ) -> Result<(), (String, bool)> {
        let answer = ask_who(transport, &self.interrupt, &|line| {
            self.log(line.to_string());
        });
        if let Introduction::Adapter(name) = &answer {
            self.log(args(
                l(
                    "Das Gerät meldet sich als %1.",
                    "The device calls itself %1.",
                ),
                &[name],
            ));
            // From now on the interface need not ask again.
            self.emit(
                "ble_adapter_found",
                json!({ "id": d.id, "name": d.name, "kinds": ble::kinds(d) }),
            );
            return Ok(());
        }
        self.facts.port_opened = Some(true);
        self.facts.adapter_answered = Some(false);
        let text = l(
            "Das Gerät antwortet nicht wie ein OBD-Adapter. Caruspex hat es nur gefragt, wer es ist, und die Verbindung gleich wieder getrennt. Ist es der richtige Eintrag in der Liste?",
            "The device does not answer like an OBD adapter. Caruspex only asked it who it is and disconnected at once. Is it the right entry in the list?",
        );
        Err((text.to_string(), answer == Introduction::Silent))
    }

    pub(super) fn open_ble(
        &mut self,
        id: &str,
        name: &str,
        kinds: i32,
        confirmed: bool,
        protocol_order: &str,
    ) {
        if self.demo_clock_active() {
            self.connect_failed("--demo-clock cannot be used with real hardware".to_string());
            return;
        }
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Bluetooth);
        let candidates = if id.is_empty() {
            self.log(w(
                "Suche Bluetooth-Adapter ...",
                "Searching for Bluetooth adapters ...",
            ));
            let found = abandonable(&self.interrupt, ble::candidates);
            if self.stop_connecting() {
                return;
            }
            match found.unwrap_or_else(|| Ok((Vec::new(), 0))) {
                Ok((list, _)) if !list.is_empty() => {
                    self.facts.device_found = Some(true);
                    list
                }
                Ok((_, others)) => {
                    self.busy(false);
                    self.facts.device_found = Some(false);
                    self.facts.other_devices = others;
                    self.connect_failed(if others > 0 {
                        args(
                            l(
                                "Keinen OBD-Adapter erkannt. Andere Bluetooth-Geräte in der Nähe: %1. Steckt der Adapter im Auto, und ist die Zündung an?",
                                "No OBD adapter recognised. Other Bluetooth devices nearby: %1. Is the adapter plugged into the car, and is the ignition on?",
                            ),
                            &[&others.to_string()],
                        )
                    } else {
                        w(
                            "Kein Bluetooth-Adapter in der Nähe gefunden. Steckt er im Auto, und ist die Zündung an?",
                            "No Bluetooth adapter found nearby. Is it plugged into the car, and is the ignition on?",
                        )
                    });
                    return;
                }
                Err(error) => {
                    self.busy(false);
                    self.connect_failed(error);
                    return;
                }
            }
        } else {
            vec![BleDevice {
                confirmed,
                ..ble::device(id, name, kinds)
            }]
        };

        self.names_met(candidates.iter().flat_map(|d| [&d.id, &d.name]));
        let mut error = String::new();
        for d in candidates {
            let shown = if d.name.is_empty() {
                d.id.clone()
            } else {
                d.name.clone()
            };
            let stranger = !known_by_name(&d.name);
            if stranger && !d.confirmed {
                error = unknown_device_text();
                self.log(error.clone());
                continue;
            }
            // Bluetooth LE first. A dual-mode adapter also gets the classic
            // serial port as a second try: when Bluetooth LE could not be
            // opened, and also when it opened but the adapter did not get
            // through the setup on it (no answer, or the link dropped). Not
            // when the adapter answered over Bluetooth LE and only the car
            // stayed silent.
            let mut transport: Option<Box<dyn Transport>> = None;
            if d.low_energy {
                self.log(args(
                    &w(
                        "Verbinde mit %1 über Bluetooth LE ...",
                        "Connecting to %1 over Bluetooth LE ...",
                    ),
                    &[&shown],
                ));
                let target = d.clone();
                // An abandoned attempt that connects in the end disconnects
                // the device when it is dropped: the next one waits for it.
                let key = format!("ble:{}", d.id);
                let opened = exclusive(&self.interrupt, &key, move || ble::open(&target));
                if self.stop_connecting() {
                    return;
                }
                match opened {
                    Some(Ok((mut t, profile, services))) => {
                        self.emit("ble_services", json!({ "services": services }));
                        self.log(args(
                            &w("Kanal gefunden (%1)", "Channel found (%1)"),
                            &[&profile],
                        ));
                        let met = if stranger {
                            self.get_acquainted(&d, t.as_mut())
                        } else {
                            Ok(())
                        };
                        if self.stop_connecting() {
                            return;
                        }
                        match met {
                            Ok(()) => transport = Some(t),
                            Err((e, silent)) => {
                                drop(t);
                                self.log(e.clone());
                                error = e;
                                // A device that said something else is no
                                // adapter. A silent one may have its serial
                                // port on classic Bluetooth only.
                                if !silent {
                                    continue;
                                }
                            }
                        }
                    }
                    None => return,
                    Some(Err(e)) => {
                        self.emit("ble_services", json!({ "services": e.services }));
                        self.log(e.text.clone());
                        error = e.text;
                    }
                }
            }
            if let Some(opened_over_ble) = transport.take() {
                self.route = ConnectRoute {
                    kind: "ble".into(),
                    device: d.id.clone(),
                    name: d.name.clone(),
                    kinds: ble::kinds(&d),
                    ..ConnectRoute::default()
                };
                match self.try_connect(opened_over_ble, protocol_order) {
                    Ok(()) => {
                        self.emit(
                            "ble_adapter_found",
                            json!({ "id": d.id, "name": d.name, "kinds": ble::kinds(&d) }),
                        );
                        self.busy(false);
                        self.refresh_status_and_faults();
                        return;
                    }
                    Err(_) if self.stop_connecting() => return,
                    Err(e) => {
                        self.log(e.clone());
                        error = e;
                        if self.facts.adapter_answered == Some(false) {
                            self.facts.silent_over_le = true;
                            self.facts.classic_tried = d.classic;
                        }
                        // try_connect let go of the Bluetooth LE link. When
                        // only the car stayed silent, the next adapter found
                        // may still be the one in the right car.
                        let car_did_not_answer = self.elm.connect_trace().car_did_not_answer;
                        if !classic_follows_failed_ble(d.classic, false, car_did_not_answer) {
                            continue;
                        }
                    }
                }
            }
            // Reached only when Bluetooth LE did not lead to a connection:
            // it could not be opened, or it opened and the adapter or the
            // link failed during the setup. The classic serial port is the
            // second try then.
            let d = BleDevice {
                // Not asked again next time on the way that led nowhere.
                low_energy: d.low_energy && !stranger,
                ..d
            };
            if d.classic {
                self.log(args(
                    &w(
                        "Verbinde mit %1 über klassisches Bluetooth ...",
                        "Connecting to %1 over classic Bluetooth ...",
                    ),
                    &[&shown],
                ));
                let target = d.clone();
                let key = format!("bt:{}", d.id);
                let opened = exclusive(&self.interrupt, &key, move || ble::open_classic(&target));
                if self.stop_connecting() {
                    return;
                }
                match opened {
                    Some(Ok(mut t)) => {
                        let met = if stranger {
                            self.get_acquainted(&d, t.as_mut())
                        } else {
                            Ok(())
                        };
                        if self.stop_connecting() {
                            return;
                        }
                        match met {
                            Ok(()) => transport = Some(t),
                            Err((e, _)) => {
                                drop(t);
                                self.log(e.clone());
                                error = e;
                                continue;
                            }
                        }
                    }
                    None => return,
                    Some(Err(e)) => {
                        self.log(e.clone());
                        error = e;
                        #[cfg(target_os = "android")]
                        {
                            // Every way to the serial port failed: another
                            // OBD app may hold the adapter.
                            let noted = ble::take_classic_failure();
                            if noted.failed {
                                self.facts.classic_failed = true;
                                self.facts.torque_installed = noted.torque_installed;
                            }
                        }
                    }
                }
            }
            let Some(transport) = transport else {
                if self.facts.port_opened.is_none() {
                    self.facts.port_opened = Some(false);
                }
                continue;
            };
            self.route = ConnectRoute {
                kind: "ble".into(),
                device: d.id.clone(),
                name: d.name.clone(),
                kinds: ble::kinds(&d),
                ..ConnectRoute::default()
            };
            match self.try_connect(transport, protocol_order) {
                Ok(()) => {
                    self.emit(
                        "ble_adapter_found",
                        json!({ "id": d.id, "name": d.name, "kinds": ble::kinds(&d) }),
                    );
                    self.busy(false);
                    self.refresh_status_and_faults();
                    return;
                }
                Err(_) if self.stop_connecting() => return,
                Err(e) => {
                    self.log(e.clone());
                    error = e;
                }
            }
        }
        self.busy(false);
        self.connect_failed(error);
    }

    pub(super) fn open_enet(&mut self, host: &str) {
        if self.demo_clock_active() {
            self.connect_failed("--demo-clock cannot be used with real hardware".to_string());
            return;
        }
        // ENET is always CAN behind the front end.
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Network);
        #[cfg(target_os = "android")]
        let wifi_guard = WifiBindGuard::bind();
        if host.is_empty() {
            self.log(w(
                "Suche das Auto im Netzwerk (ENET und DoIP) ...",
                "Searching for the car on the network (ENET and DoIP) ...",
            ));
        }
        let address = host.to_string();
        let key = format!("net:{address}");
        let opened = exclusive(&self.interrupt, &key, move || open_network_car(&address));
        if self.stop_connecting() {
            return;
        }
        let car = match opened {
            Some(Ok(car)) => car,
            Some(Err(error)) => {
                self.busy(false);
                self.facts.port_opened = Some(false);
                self.connect_failed(error);
                return;
            }
            None => return,
        };
        let vin = if car.vin.is_empty() {
            String::new()
        } else {
            format!(", VIN {}", car.vin)
        };
        self.network_vin = car.vin.clone();
        self.log(args(
            &w("Verbunden über %1: %2%3", "Connected over %1: %2%3"),
            &[&car.kind, &car.transport.name(), &vin],
        ));
        self.route = ConnectRoute {
            kind: "enet".into(),
            device: host.to_string(),
            ..ConnectRoute::default()
        };
        let ok = self.finish_connect(Box::new(car.transport), "6", true);
        #[cfg(target_os = "android")]
        if ok {
            wifi_guard.keep();
        }
        self.busy(false);
        if ok {
            self.refresh_status_and_faults();
        }
    }

    /// A way that only leads over CAN, for a car that must never be asked
    /// over it: nothing is opened.
    pub(super) fn refuse_can(&mut self) {
        self.begin_connect(LinkKind::Can);
        self.connect_failed(never_over_can_text());
    }

    pub(super) fn open_can(&mut self, spec: &str) {
        if self.demo_clock_active() {
            self.connect_failed("--demo-clock cannot be used with real hardware".to_string());
            return;
        }
        if let Some(kbit) = self.truck_request {
            self.open_can_truck(spec, kbit);
            return;
        }
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Can);
        // "j2534:<dll>@500000": the bit rate follows the last @.
        self.facts.can_bit_rate = spec
            .rsplit_once('@')
            .and_then(|(_, rate)| rate.trim().parse().ok())
            .unwrap_or(500_000);
        self.facts.over_wifi = over_wifi(spec);
        // A CAN interface over Wi-Fi: a phone sends out over mobile data
        // otherwise. A failed attempt gives the internet back.
        #[cfg(target_os = "android")]
        let wifi_guard = WifiBindGuard::for_can(spec);
        let opened = open_can_with(&self.interrupt, spec, |spec| {
            open_can_interface(spec, &open_serial_transport)
        });
        if self.stop_connecting() {
            return;
        }
        let transport = match opened {
            None => return,
            Some(Ok(t)) => t,
            Some(Err(error)) => {
                self.busy(false);
                self.port_failed(&error);
                self.connect_failed(error);
                return;
            }
        };
        self.log(args(
            &w("CAN-Schnittstelle offen: %1", "CAN interface open: %1"),
            &[&transport.name()],
        ));
        // TP 2.0 for older VAG cars uses the same interface.
        self.can_link = Some(transport.shared_link());
        // A stick that heard the bus at another bit rate uses that one.
        self.facts.can_bit_rate = transport.bitrate();
        let base = spec.rsplit_once('@').map_or(spec, |(base, _)| base);
        self.route = ConnectRoute {
            kind: "can".into(),
            device: format!("{base}@{}", transport.bitrate()),
            ..ConnectRoute::default()
        };
        // 11 bit first, then 29 bit; a car that answers neither is listened to.
        let ok = self.finish_connect(Box::new(transport), "67", true);
        if !ok {
            self.can_link = None;
        }
        #[cfg(target_os = "android")]
        if ok && let Some(guard) = wifi_guard {
            guard.keep();
        }
        self.busy(false);
        if ok {
            self.refresh_status_and_faults();
        }
    }

    pub(super) fn open_demo(&mut self) {
        if let Some(cfg) = self.demo_config.clone() {
            match cfg.vehicle {
                crate::demo_config::DemoVehicleChoice::Truck => {
                    self.open_demo_truck(250);
                    return;
                }
                crate::demo_config::DemoVehicleChoice::Replay { .. } => {
                    self.attach_demo_replay("6");
                    return;
                }
                crate::demo_config::DemoVehicleChoice::Builtin
                | crate::demo_config::DemoVehicleChoice::Pack { .. } => {
                    if let Some(veh) = self.demo_vehicle.clone() {
                        self.busy(true);
                        self.set_elm_log();
                        self.begin_connect(LinkKind::Usb);
                        self.route = ConnectRoute {
                            kind: "demo".into(),
                            ..ConnectRoute::default()
                        };
                        veh.prepare_reconnect();
                        self.demo_service.plug_in();
                        let order = match &cfg.vehicle {
                            crate::demo_config::DemoVehicleChoice::Pack { pack, .. } => {
                                pack.protocol().number().to_string()
                            }
                            _ => "6".to_string(),
                        };
                        let ok = self.finish_connect(Box::new(veh), &order, true);
                        self.busy(false);
                        if ok {
                            self.settle_writes();
                            self.refresh_status_and_faults();
                        }
                        return;
                    }
                }
            }
        }
        if let Some(kbit) = self.truck_request {
            self.open_demo_truck(kbit);
            return;
        }
        // The demo car speaks CAN; the K-line protocols would only cost seconds.
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Usb);
        self.route = ConnectRoute {
            kind: "demo".into(),
            ..ConnectRoute::default()
        };
        // CARUSPEX_DEMO_ADAPTER=obdlink-mx lets the demo car answer like an
        // OBDLink MX+ (MS-CAN and SW-CAN), for pictures of those buses.
        let adapter = match std::env::var("CARUSPEX_DEMO_ADAPTER").as_deref() {
            Ok("obdlink-mx") => caruspex_demo::DemoAdapter::ObdLinkMxPlus,
            Ok("obdlink-ex") => caruspex_demo::DemoAdapter::ObdLinkEx,
            _ => caruspex_demo::DemoAdapter::default(),
        };
        let (chosen_pack, chosen_seed) = crate::demo_choice::get();
        let chosen_pack = chosen_pack.or_else(|| {
            std::env::var("CARUSPEX_DEMO_PACK")
                .ok()
                .filter(|s| !s.is_empty())
        });
        let mut pack = None;
        let mut pack_protocol = None;
        if let Some(id) = chosen_pack {
            match caruspex_demo::VehiclePack::load(&id) {
                Ok(loaded) => {
                    pack_protocol = Some(loaded.protocol().number().to_string());
                    pack = Some(loaded);
                }
                Err(message) => {
                    self.busy(false);
                    self.connect_failed(message.clone());
                    return;
                }
            }
        }
        // A seed is only for a pack; the built-in demo car ignores it.
        let chosen_seed = chosen_seed.filter(|_| pack.is_some());
        let seed = match chosen_seed {
            Some(text) => match caruspex_demo::DemoSeed::parse(&text) {
                Ok(seed) => Some(seed),
                Err(message) => {
                    self.busy(false);
                    self.connect_failed(message.clone());
                    return;
                }
            },
            None => None,
        };
        let demo = caruspex_demo::DemoTransport::new(caruspex_demo::DemoOptions {
            adapter,
            service: self.demo_service.clone(),
            pack,
            seed,
            session: Some(self.demo_session.clone()),
            ..caruspex_demo::DemoOptions::default()
        });
        if let Some(error) = demo.pack_error() {
            self.busy(false);
            self.connect_failed(error.to_string());
            return;
        }
        if pack_protocol.is_none() {
            // Another car was opened, so a pack run saved by a pack
            // disconnect is not continued when that pack is chosen again.
            self.demo_session.reset();
        }
        crate::demo_choice::set_resolved(demo.resolved_seed());
        if demo.pack_chosen()
            && let Some(seed) = demo.resolved_seed()
        {
            eprintln!("demo pack seed {seed}");
        }
        // CARUSPEX_DEMO_UNPLUG=<seconds> pulls the demo car's cable after that
        // time, to see what a lost connection looks like.
        let unplug = std::env::var("CARUSPEX_DEMO_UNPLUG")
            .ok()
            .and_then(|s| s.parse::<f64>().ok());
        let transport: Box<dyn Transport> = match unplug {
            Some(seconds) => Box::new(caruspex_demo::Unplugged::after(demo, seconds)),
            None => Box::new(demo),
        };
        self.demo_service.plug_in();
        let order = pack_protocol.unwrap_or_else(|| "6".to_string());
        let ok = self.finish_connect(transport, &order, true);
        self.busy(false);
        if ok {
            self.settle_writes();
            self.refresh_status_and_faults();
        }
    }

    fn attach_demo_replay(&mut self, protocol_order: &str) {
        let Some(replay) = self.demo_replay.clone() else {
            self.failed(w(
                "Diese Demo-Sitzung ist nicht für eine Aufnahme eingerichtet.",
                "This demo-clock instance is not configured for a recording.",
            ));
            return;
        };
        self.interrupt
            .store(false, std::sync::atomic::Ordering::SeqCst);
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Replay);
        if !replay.is_open() {
            self.busy(false);
            self.failed(args(
                &w(
                    "Aufnahme lässt sich nicht öffnen: %1",
                    "The recording cannot be opened: %1",
                ),
                &[&replay.error()],
            ));
            return;
        }
        replay.prepare_reconnect();
        self.log(recording_summary(&replay.info()));
        let order = replay.protocol_order(protocol_order);
        self.route = ConnectRoute {
            kind: "replay".into(),
            ..ConnectRoute::default()
        };
        let ok = self.finish_connect(Box::new(replay), &order, true);
        self.busy(false);
        if ok {
            self.refresh_status_and_faults();
        }
    }

    pub(super) fn open_replay(&mut self, path: &str, real_time: bool, protocol_order: &str) {
        if let Some(vc) = self.demo_clock.clone() {
            let configured_path = self.demo_config.as_ref().and_then(|c| match &c.vehicle {
                crate::demo_config::DemoVehicleChoice::Replay { path, .. } => Some(path.clone()),
                _ => None,
            });
            let Some(configured_path) = configured_path else {
                self.failed(w(
                    "Diese Demo-Sitzung ist nicht für eine Aufnahme eingerichtet.",
                    "This demo-clock instance is not configured for a recording.",
                ));
                return;
            };
            if !path.is_empty() && path != configured_path {
                self.failed(w(
                    "Nur die eingerichtete Aufnahme kann in dieser Demo-Sitzung geöffnet werden.",
                    "Only the configured recording can be opened in this demo-clock instance.",
                ));
                return;
            }
            let mut timing = vc.timing();
            if real_time {
                timing.pacing = caruspex_demo::Pacing::Rate(1.0);
                timing.idle = caruspex_demo::IdleMode::Paced;
            } else {
                timing.pacing = caruspex_demo::Pacing::Max;
                timing.idle = caruspex_demo::IdleMode::Skip;
            }
            let _ = vc.set_timing(timing);
            self.attach_demo_replay(protocol_order);
            return;
        }
        self.busy(true);
        self.set_elm_log();
        self.begin_connect(LinkKind::Replay);
        let replay = ReplayTransport::new(
            path,
            if real_time {
                ReplayPacing::RealTime
            } else {
                ReplayPacing::Fast
            },
        );
        if !replay.is_open() {
            self.busy(false);
            self.failed(args(
                &w(
                    "Aufnahme lässt sich nicht öffnen: %1",
                    "The recording cannot be opened: %1",
                ),
                &[&replay.error()],
            ));
            return;
        }
        self.log(recording_summary(&replay.info()));
        let order = replay.protocol_order(protocol_order);
        self.route = ConnectRoute {
            kind: "replay".into(),
            ..ConnectRoute::default()
        };
        let ok = self.finish_connect(Box::new(replay), &order, true);
        self.busy(false);
        if ok {
            self.refresh_status_and_faults();
        }
    }

    pub(super) fn start_recording(&mut self, path: &str) {
        if !self.elm.connected() {
            self.emit(
                "recording_state",
                json!({ "active": false, "path": path, "exchanges": 0,
                        "error": w("Erst verbinden, dann aufzeichnen.", "Connect first, then record.") }),
            );
            return;
        }
        match start_recording(&mut self.elm, path) {
            Ok(_) => self.emit(
                "recording_state",
                json!({ "active": true, "path": path, "exchanges": 0, "error": "" }),
            ),
            Err(error) => self.emit(
                "recording_state",
                json!({ "active": false, "path": path, "exchanges": 0, "error": error }),
            ),
        }
    }

    pub(super) fn stop_recording(&mut self) {
        let (exchanges, path, error) = active_recording(&self.elm)
            .map(|h| (h.exchanges(), h.path().to_string(), h.error().to_string()))
            .unwrap_or_default();
        stop_recording(&mut self.elm);
        self.emit(
            "recording_state",
            json!({ "active": false, "path": path, "exchanges": exchanges, "error": error }),
        );
    }

    pub(super) fn close_adapter(&mut self) {
        self.end_connection();
        self.watch.forget_before_break();
        self.emit("closed", json!({}));
    }
}

#[cfg(test)]
mod bluetooth_fallback_tests {
    use super::classic_follows_failed_ble;

    /// One try over Bluetooth LE or classic Bluetooth: the link could not be
    /// opened, or it opened and the adapter setup on it ended this way.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum BtStep {
        Ok,
        Failed,
        /// Bluetooth LE opened, the adapter answered and went through the
        /// protocol search, and only the car did not answer.
        CarSilent,
        /// The user cancelled the connection attempt.
        Cancelled,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum BtLink {
        Ble,
        Classic,
    }

    /// How connecting to one Bluetooth adapter ends.
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    struct BtConnectOutcome {
        /// The link the connection succeeded over.
        connected: Option<BtLink>,
        ble_tried: bool,
        classic_tried: bool,
        /// Bluetooth LE opened, its setup failed, and the link was closed
        /// before classic Bluetooth was tried.
        ble_closed_before_classic: bool,
        cancelled: bool,
    }

    /// The order `Worker::open_ble` tries one adapter in: Bluetooth LE first
    /// (opening it, then the adapter setup on it), then classic Bluetooth when
    /// the adapter has it and Bluetooth LE did not lead to a connection,
    /// unless the user cancelled. Whether classic follows a failed Bluetooth
    /// LE attempt is decided by the same `classic_follows_failed_ble` that
    /// `open_ble` asks.
    fn bluetooth_connect_order(
        low_energy: bool,
        classic: bool,
        ble_open: BtStep,
        ble_setup: BtStep,
        classic_open: BtStep,
        classic_setup: BtStep,
    ) -> BtConnectOutcome {
        let mut out = BtConnectOutcome::default();
        let mut ble_failed = !low_energy;
        if low_energy {
            out.ble_tried = true;
            let cancelled = ble_open == BtStep::Cancelled
                || (ble_open == BtStep::Ok && ble_setup == BtStep::Cancelled);
            if cancelled {
                out.cancelled = true;
                return out;
            }
            if ble_open == BtStep::Ok && ble_setup == BtStep::Ok {
                out.connected = Some(BtLink::Ble);
                return out;
            }
            ble_failed = true;
            let car_did_not_answer = ble_open == BtStep::Ok && ble_setup == BtStep::CarSilent;
            if !classic_follows_failed_ble(classic, cancelled, car_did_not_answer) {
                return out;
            }
            out.ble_closed_before_classic = ble_open == BtStep::Ok;
        }
        if ble_failed && classic {
            out.classic_tried = true;
            if classic_open == BtStep::Cancelled
                || (classic_open == BtStep::Ok && classic_setup == BtStep::Cancelled)
            {
                out.cancelled = true;
            } else if classic_open == BtStep::Ok && classic_setup == BtStep::Ok {
                out.connected = Some(BtLink::Classic);
            }
        }
        out
    }

    use BtStep::{Cancelled, CarSilent, Failed, Ok};

    #[test]
    fn ble_open_and_setup_succeed_uses_ble_without_classic() {
        let out = bluetooth_connect_order(true, true, Ok, Ok, Ok, Ok);
        assert_eq!(out.connected, Some(BtLink::Ble));
        assert!(out.ble_tried);
        assert!(!out.classic_tried);
        assert!(!out.ble_closed_before_classic);
    }

    #[test]
    fn ble_open_failure_falls_back_to_classic() {
        let out = bluetooth_connect_order(true, true, Failed, Failed, Ok, Ok);
        assert_eq!(out.connected, Some(BtLink::Classic));
        assert!(out.ble_tried && out.classic_tried);
        // Bluetooth LE never opened, so there was nothing to close.
        assert!(!out.ble_closed_before_classic);
    }

    #[test]
    fn ble_setup_failure_closes_ble_and_falls_back_to_classic() {
        // Bluetooth LE opened, then the link dropped or the adapter did not
        // answer during the setup.
        let out = bluetooth_connect_order(true, true, Ok, Failed, Ok, Ok);
        assert_eq!(out.connected, Some(BtLink::Classic));
        assert!(out.classic_tried);
        assert!(out.ble_closed_before_classic);
        assert!(!out.cancelled);
    }

    #[test]
    fn ble_adapter_answered_and_car_silent_does_not_fall_back_to_classic() {
        // Bluetooth LE opened, the adapter answered through the whole protocol
        // search, and no control unit answered (ignition off, for example).
        let out = bluetooth_connect_order(true, true, Ok, CarSilent, Ok, Ok);
        assert_eq!(out.connected, None);
        assert!(out.ble_tried);
        assert!(!out.classic_tried);
        assert!(!out.ble_closed_before_classic);
        assert!(!out.cancelled);
    }

    #[test]
    fn cancel_during_ble_does_not_fall_back_to_classic() {
        for (ble_open, ble_setup) in [(Cancelled, Ok), (Ok, Cancelled)] {
            let out = bluetooth_connect_order(true, true, ble_open, ble_setup, Ok, Ok);
            assert_eq!(
                out,
                BtConnectOutcome {
                    ble_tried: true,
                    cancelled: true,
                    ..BtConnectOutcome::default()
                },
                "{ble_open:?} {ble_setup:?}"
            );
        }
    }

    #[test]
    fn ble_only_adapter_does_not_try_classic() {
        for (ble_open, ble_setup) in [(Failed, Failed), (Ok, Failed)] {
            let out = bluetooth_connect_order(true, false, ble_open, ble_setup, Ok, Ok);
            assert_eq!(out.connected, None);
            assert!(!out.classic_tried, "{ble_open:?} {ble_setup:?}");
        }
    }

    #[test]
    fn ble_and_classic_both_fail_connects_nowhere() {
        for (classic_open, classic_setup) in [(Failed, Ok), (Ok, Failed)] {
            let out = bluetooth_connect_order(true, true, Ok, Failed, classic_open, classic_setup);
            assert_eq!(out.connected, None);
            assert!(out.classic_tried);
            assert!(!out.cancelled);
        }
    }

    #[test]
    fn classic_only_adapter_tries_classic_only() {
        let out = bluetooth_connect_order(false, true, Failed, Failed, Ok, Ok);
        assert_eq!(out.connected, Some(BtLink::Classic));
        assert!(!out.ble_tried && out.classic_tried);
    }
}

#[cfg(test)]
mod baud_rate_tests {
    use std::sync::Arc;

    use caruspex_link::transport::Transport;

    use super::super::tests::{Collect, quick_demo};
    use super::*;

    const RATES: [u32; 3] = [38400, 115200, 9600];

    /// A port whose other end cannot read what it gets at this rate.
    struct Deaf;

    impl Transport for Deaf {
        fn write(&mut self, _: &[u8]) -> bool {
            true
        }
        fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
            std::thread::sleep(std::time::Duration::from_millis(timeout_ms));
            Vec::new()
        }
        fn flush_input(&mut self) {}
        fn name(&self) -> String {
            String::new()
        }
    }

    /// "adapter@115200": the demo car behind an adapter at that rate.
    fn open(device: &str, baud: u32) -> Result<Box<dyn Transport>, String> {
        let at = device.split('@').nth(1).and_then(|b| b.parse().ok());
        Ok(if at == Some(baud) {
            quick_demo()
        } else {
            Box::new(Deaf)
        })
    }

    fn search(device: &str) -> (PortEnd, Worker) {
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
        let end = worker.try_port(device, &RATES, true, "6", open);
        (end, worker)
    }

    #[test]
    fn the_search_finds_an_adapter_at_another_rate() {
        let (end, worker) = search("adapter@115200");
        assert!(matches!(end, PortEnd::Connected));
        assert_eq!(worker.route.baud, 115200);
        assert_eq!(worker.facts.bauds_tried, [38400, 115200]);
    }

    #[test]
    fn a_silent_port_is_asked_at_every_rate_but_waited_for_once() {
        let start = std::time::Instant::now();
        let (end, worker) = search("silent");
        assert!(matches!(end, PortEnd::NoCar(_)));
        assert_eq!(worker.facts.bauds_tried, RATES);
        // Three whole attempts would wait 18 seconds for the resets alone.
        assert!(start.elapsed().as_secs() < 14, "{:?}", start.elapsed());
    }
}

#[cfg(test)]
mod introduction_tests {
    use std::sync::Arc;

    use super::super::tests::Collect;
    use super::*;

    /// A Bluetooth device that gives one answer and then keeps still.
    struct Device {
        answer: &'static str,
        waiting: Vec<u8>,
        sent: Vec<u8>,
    }

    impl Transport for Device {
        fn write(&mut self, data: &[u8]) -> bool {
            self.sent.extend_from_slice(data);
            self.waiting = std::mem::take(&mut self.answer).into();
            true
        }
        fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
            if self.waiting.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(timeout_ms));
            }
            std::mem::take(&mut self.waiting)
        }
        fn flush_input(&mut self) {
            self.waiting.clear();
        }
        fn name(&self) -> String {
            String::new()
        }
    }

    fn worker() -> (Worker, Arc<Collect>) {
        let sink = Arc::new(Collect::default());
        let worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        (worker, sink)
    }

    fn meet(answer: &'static str) -> (bool, Vec<u8>, usize) {
        let (mut worker, sink) = worker();
        let mut device = Device {
            answer,
            waiting: Vec::new(),
            sent: Vec::new(),
        };
        let d = BleDevice {
            id: "11:22:33:44:55:66".into(),
            name: "BT-7".into(),
            low_energy: true,
            ..BleDevice::default()
        };
        let met = worker.get_acquainted(&d, &mut device).is_ok();
        let remembered = Collect::named(&sink.take(), "ble_adapter_found").len();
        (met, device.sent, remembered)
    }

    #[test]
    fn a_device_nobody_confirmed_is_refused_before_it_is_opened() {
        let (mut worker, sink) = worker();
        worker.open_ble("11:22:33:44:55:66", "BT-7", 3, false, "6");
        let failed = Collect::named(&sink.take(), "failed");
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0]["error"], unknown_device_text());
    }

    #[test]
    fn only_a_device_that_says_it_is_an_adapter_is_remembered() {
        let (met, sent, remembered) = meet("ELM327 v1.5\r\r>");
        assert!(met);
        assert_eq!((sent.as_slice(), remembered), (&b"ATI\r"[..], 1));
        let (met, sent, remembered) = meet("lamp 7\r\n");
        assert!(!met);
        assert_eq!((sent.as_slice(), remembered), (&b"ATI\r"[..], 0));
    }
}

#[cfg(test)]
mod port_name_tests {
    use super::is_port_name;

    #[test]
    fn a_remembered_port_is_no_path_on_windows() {
        assert!(is_port_name("COM12"));
        assert!(is_port_name("CNCA0"));
        assert!(is_port_name(r"\\.\COM12"));
        assert!(!is_port_name(""));
        for device in [r"\\host\pipe\a", r"\\.\UNC\host\pipe\a", "UNC/host/pipe/a"] {
            assert_eq!(is_port_name(device), !cfg!(windows), "{device}");
        }
        assert_eq!(is_port_name("/dev/ttyUSB0"), !cfg!(windows));
    }
}
