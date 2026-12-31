//! The connection assistant: when connecting fails, a short checklist for
//! the kind of connection instead of a single error line.
//!
//! The worker records what the attempt found out (was there a port at all,
//! did it open, did the adapter answer, which protocols were tried, what did
//! the adapter report from the bus). From that each point of the list is
//! either the likely problem, worth a look, or already known to be fine.

use caruspex_i18n::l;

use crate::text::args;

/// The way the computer talks to the adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum LinkKind {
    /// USB cable or a serial (COM) port, also Bluetooth paired as a COM port.
    #[default]
    Usb,
    /// Bluetooth LE or classic Bluetooth found by Caruspex itself.
    Bluetooth,
    /// A Wi-Fi adapter over TCP.
    Wifi,
    /// BMW ENET or DoIP over a network cable.
    Network,
    /// A raw CAN interface (J2534, SLCAN, SocketCAN).
    Can,
    /// A recording: nothing to check at the car.
    Replay,
}

/// What one connection attempt found out. `None` means: not got that far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConnectFacts {
    pub kind: LinkKind,
    /// Ports on the computer (USB search), `None` when not looked.
    pub ports_found: Option<usize>,
    /// Bluetooth: an adapter was found nearby.
    pub device_found: Option<bool>,
    /// Bluetooth: devices nearby whose name is not one of an OBD adapter.
    pub other_devices: usize,
    /// A phone or tablet: no drivers, no network cable.
    pub phone: bool,
    /// iPhone and iPad: only Bluetooth LE is open to every app there.
    pub iphone: bool,
    /// The CAN interface is reached over Wi-Fi.
    pub over_wifi: bool,
    /// The port, socket, channel or interface opened.
    pub port_opened: Option<bool>,
    /// Another program holds the port.
    pub port_busy: bool,
    /// Classic Bluetooth (Android): every way to open the serial port
    /// failed. Another OBD app on the phone may hold the adapter.
    pub classic_failed: bool,
    /// Classic Bluetooth (Android): Torque or Torque free is installed.
    pub torque_installed: bool,
    /// The adapter was open over Bluetooth LE and did not answer.
    pub silent_over_le: bool,
    /// Bluetooth: classic Bluetooth was tried too.
    pub classic_tried: bool,
    /// The adapter answered the reset (ATZ).
    pub adapter_answered: Option<bool>,
    /// The port only returned what was sent: a KKL cable, not an adapter.
    pub only_echo: bool,
    /// Its name, e.g. "ELM327 v1.5".
    pub adapter_id: String,
    /// Protocol numbers the adapter tried, as the ELM327 counts them.
    pub protocols_tried: String,
    /// The last error the adapter reported from the bus ("CAN ERROR").
    pub bus_error: String,
    /// Baud rates tried on the serial port.
    pub bauds_tried: Vec<u32>,
    /// CAN bit rate in bit/s, 0 if none.
    pub can_bit_rate: u32,
    /// The attempt was for a truck over SAE J1939.
    pub j1939: bool,
    /// The cable is a KKL cable: no ELM327 in it, so no baud rate of an
    /// adapter to set and no adapter that could stay silent.
    pub kkl: bool,
}

/// How one point of the checklist stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckState {
    /// Most likely the reason.
    Problem,
    /// Worth a look.
    Check,
    /// Known to be fine from this attempt.
    Fine,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckItem {
    /// Stable id, e.g. "driver" or "ignition".
    pub id: &'static str,
    pub state: CheckState,
    pub title: String,
    /// What to do; empty for points that are fine.
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConnectHelp {
    /// What the attempt found out, one plain line each.
    pub found: Vec<String>,
    /// Problems first, then the points to check, then what is fine.
    pub items: Vec<CheckItem>,
}

/// "CAN, KWP2000 (K-Line)" for the protocol numbers "6754".
pub(crate) fn protocol_families(numbers: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for c in numbers.chars() {
        let name = match c {
            '1' | '2' => "SAE J1850",
            '3' => "ISO 9141 (K-Line)",
            '4' | '5' => "KWP2000 (K-Line)",
            '6'..='9' => "CAN",
            'A'..='C' => "CAN (J1939)",
            _ => continue,
        };
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out.join(", ")
}

/// Adapters that call themselves v1.5 are clones (ELM Electronics never
/// released that version); an id without ELM, OBD or STN is odd too.
pub(crate) fn looks_like_clone(adapter_id: &str) -> bool {
    let up = adapter_id.to_ascii_uppercase();
    if up.trim().is_empty() || up.trim() == "?" {
        return false;
    }
    up.contains("V1.5") || !(up.contains("ELM") || up.contains("OBD") || up.contains("STN"))
}

fn check(id: &'static str, state: CheckState, title: &str, text: impl Into<String>) -> CheckItem {
    let text = if state == CheckState::Fine {
        String::new()
    } else {
        text.into()
    };
    CheckItem {
        id,
        state,
        title: title.to_string(),
        text,
    }
}

fn found_lines(f: &ConnectFacts) -> Vec<String> {
    let mut out = Vec::new();
    match f.ports_found {
        Some(0) => out.push(l("Es ist kein Anschluss zu sehen.", "No port shows up.").to_string()),
        Some(n) => out.push(args(
            l("Gefundene Anschlüsse: %1", "Ports found: %1"),
            &[&n.to_string()],
        )),
        None => {}
    }
    if f.device_found == Some(false) {
        out.push(if f.other_devices > 0 {
            args(
                l(
                    "Andere Bluetooth-Geräte in der Nähe: %1. Keins davon kennt Caruspex als OBD-Adapter.",
                    "Other Bluetooth devices nearby: %1. Caruspex knows none of them as an OBD adapter.",
                ),
                &[&f.other_devices.to_string()],
            )
        } else {
            l(
                "Kein Bluetooth-Adapter in der Nähe gefunden.",
                "No Bluetooth adapter found nearby.",
            )
            .to_string()
        });
    }
    match f.port_opened {
        Some(false) if f.port_busy => out.push(
            l(
                "Der Anschluss ist von einem anderen Programm belegt.",
                "Another program is using the port.",
            )
            .to_string(),
        ),
        Some(false) => out.push(
            l(
                "Die Verbindung zum Adapter ließ sich nicht öffnen.",
                "The connection to the adapter could not be opened.",
            )
            .to_string(),
        ),
        Some(true) => out.push(
            l(
                "Die Verbindung zum Adapter ist offen.",
                "The connection to the adapter is open.",
            )
            .to_string(),
        ),
        None => {}
    }
    match f.adapter_answered {
        Some(true) => out.push(args(
            l("Der Adapter antwortet: %1", "The adapter answers: %1"),
            &[&f.adapter_id],
        )),
        Some(false) => out.push(
            l(
                "Der Adapter antwortet nicht.",
                "The adapter does not answer.",
            )
            .to_string(),
        ),
        None => {}
    }
    let families = protocol_families(&f.protocols_tried);
    if !families.is_empty() {
        out.push(args(
            l(
                "Probierte Protokolle: %1. Kein Steuergerät hat geantwortet.",
                "Protocols tried: %1. No control unit answered.",
            ),
            &[&families],
        ));
    }
    if !f.bus_error.is_empty() {
        out.push(args(
            l("Der Adapter meldet: %1", "The adapter reports: %1"),
            &[&f.bus_error],
        ));
    }
    out
}

/// The points on the way to an adapter over Wi-Fi.
fn wifi_items(f: &ConnectFacts, out: &mut Vec<CheckItem>) {
    let opened = f.port_opened == Some(true);
    out.push(check(
        "wifi",
        if opened {
            CheckState::Fine
        } else {
            CheckState::Problem
        },
        l("WLAN des Adapters", "The adapter's Wi-Fi"),
        l(
            "Handy oder Rechner müssen mit dem WLAN des Adapters verbunden sein (oft WiFi_OBDII), nicht mit dem Heimnetz.",
            "The phone or computer must be connected to the adapter's Wi-Fi (often WiFi_OBDII), not to the home network.",
        ),
    ));
    if f.iphone && !opened {
        out.push(check(
            "local_network",
            CheckState::Check,
            l("Lokales Netzwerk", "Local network"),
            l(
                "Beim ersten Verbinden fragt iOS nach Geräten im lokalen Netzwerk. Bis zur Antwort schlägt der Versuch fehl: erlauben und noch einmal verbinden. Abgelehnt? In den iOS-Einstellungen bei Caruspex das lokale Netzwerk einschalten.",
                "The first time you connect, iOS asks about devices on your local network. Until you answer, the attempt fails: allow it and connect again. Refused? Switch on Local Network in the iOS settings under Caruspex.",
            ),
        ));
    }
}

/// Why an adapter that is open over Bluetooth LE says nothing.
fn silent_over_le(f: &ConnectFacts, out: &mut Vec<CheckItem>) {
    if !f.classic_failed {
        out.push(check(
            "other_app",
            CheckState::Check,
            l("Andere OBD-App", "Another OBD app"),
            l(
                "Eine andere OBD-App, etwa Torque oder Car Scanner, hat den Adapter vielleicht noch offen, auch im Hintergrund. Die meisten Adapter antworten nur einer App. Die andere ganz schließen und noch einmal verbinden.",
                "Another OBD app, such as Torque or Car Scanner, may still have the adapter open, even in the background. Most adapters answer one app only. Close the other one completely and connect again.",
            ),
        ));
    }
    // Apple keeps classic Bluetooth from us.
    if !f.iphone && !f.classic_tried {
        out.push(check(
            "classic",
            CheckState::Check,
            l("Klassisches Bluetooth", "Classic Bluetooth"),
            l(
                "Manche Adapter zeigen sich über Bluetooth LE, antworten aber nur über klassisches Bluetooth. Steht deiner noch einmal mit dem Zusatz „klassisch“ in der Liste, diesen Eintrag wählen. Sonst den Adapter in den Bluetooth-Einstellungen des Geräts koppeln (PIN meist 1234 oder 0000) und neu suchen.",
                "Some adapters show up over Bluetooth LE but answer over classic Bluetooth only. If yours is in the list a second time, marked \"classic\", choose that entry. If not, pair the adapter in the Bluetooth settings of this device (PIN usually 1234 or 0000) and search again.",
            ),
        ));
    }
}

/// The points between the adapter and the car, the same for every adapter
/// that speaks ELM327 (USB, Bluetooth, Wi-Fi).
fn adapter_and_car(f: &ConnectFacts, out: &mut Vec<CheckItem>) {
    let answered = f.adapter_answered == Some(true);
    if f.port_opened == Some(true) {
        out.push(check(
            "power",
            if answered {
                CheckState::Fine
            } else {
                CheckState::Problem
            },
            l("Adapter hat Strom", "Adapter has power"),
            l(
                "Die meisten Adapter leuchten, sobald sie in der Buchse stecken. Kein Licht: die Sicherung der Diagnosebuchse prüfen, oft ist es die des Zigarettenanzünders.",
                "Most adapters light up as soon as they sit in the socket. No light: check the fuse of the diagnostic socket, often the one of the cigarette lighter.",
            ),
        ));
    }
    if answered && looks_like_clone(&f.adapter_id) {
        out.push(check(
            "clone",
            CheckState::Check,
            l("Nachbau-Adapter", "Clone adapter"),
            args(
                l(
                    "Der Adapter nennt sich %1. Das steht fast nur auf billigen Nachbauten, die manche Protokolle nicht beherrschen; ein anderer Adapter hilft oft.",
                    "The adapter calls itself %1. That is found almost only on cheap clones that cannot handle some protocols; another adapter often helps.",
                ),
                &[&f.adapter_id],
            ),
        ));
    }
    if !f.bus_error.is_empty() {
        out.push(check(
            "bus",
            CheckState::Problem,
            l("Meldung vom Fahrzeugbus", "Message from the vehicle bus"),
            args(
                l(
                    "Der Adapter meldet %1. Das heißt meist: Zündung aus, falsches Protokoll oder ein Problem an der Leitung zum Auto.",
                    "The adapter reports %1. That usually means: ignition off, wrong protocol or a problem on the line to the car.",
                ),
                &[&f.bus_error],
            ),
        ));
    }
    out.push(check(
        "ignition",
        if answered {
            CheckState::Problem
        } else {
            CheckState::Check
        },
        l("Zündung an", "Ignition on"),
        l(
            "Ohne Zündung antwortet kein Steuergerät. Zündung einschalten, der Motor darf aus sein.",
            "Without the ignition no control unit answers. Switch the ignition on, the engine may stay off.",
        ),
    ));
    out.push(check(
        "plug",
        CheckState::Check,
        l("Stecker sitzt fest", "Plug firmly seated"),
        l(
            "Den Adapter abziehen, 10 Sekunden warten und fest in die OBD-Buchse stecken.",
            "Unplug the adapter, wait 10 seconds and push it firmly into the OBD socket.",
        ),
    ));
    let families = protocol_families(&f.protocols_tried);
    if answered && !families.is_empty() {
        out.push(check(
            "protocol",
            CheckState::Check,
            l("Protokoll", "Protocol"),
            args(
                l(
                    "Probiert: %1. Auf dieser Seite das Modell auswählen, dann probiert Caruspex zuerst das passende Protokoll; Autos vor etwa 2005 sprechen oft K-Line.",
                    "Tried: %1. Pick the model on this page, then Caruspex tries the matching protocol first; cars from before about 2005 often speak K-Line.",
                ),
                &[&families],
            ),
        ));
    }
}

/// The checklist for one failed attempt. Empty for a recording, which has
/// nothing to check at the car.
/// What the error of a classic Bluetooth connection where every way failed
/// tells: whether Torque is installed, the shortest attempt, and the
/// message of Android. AdapterPlugin.kt writes it as "bt-connect-failed",
/// perhaps "torque-installed", "after <n>ms: " and the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassicFailureNote<'a> {
    pub torque_installed: bool,
    pub shortest_ms: Option<u64>,
    pub message: &'a str,
}

/// Reads that error, `None` when it is not one of a classic connection
/// where every way failed.
pub fn classic_failure_note(error: &str) -> Option<ClassicFailureNote<'_>> {
    let at = error.find("bt-connect-failed")?;
    let rest = error[at + "bt-connect-failed".len()..].trim_start();
    let (torque_installed, rest) = match rest.strip_prefix("torque-installed") {
        Some(rest) => (true, rest.trim_start()),
        None => (false, rest),
    };
    let (shortest_ms, message) = match rest.strip_prefix("after ") {
        Some(timed) => match timed.split_once(": ") {
            Some((time, message)) => (time.trim_end_matches("ms").trim().parse().ok(), message),
            None => (None, timed),
        },
        None => (None, rest.strip_prefix(": ").unwrap_or(rest)),
    };
    Some(ClassicFailureNote {
        torque_installed,
        shortest_ms,
        message,
    })
}

/// A classic Bluetooth connect attempt that fails in less than this was
/// refused: an adapter that is off or out of range lets the attempt run
/// into the page timeout, several seconds.
pub const CLASSIC_REFUSAL_BELOW_MS: u64 = 3_000;

/// Whether a classic Bluetooth connection where every way failed looks as
/// if the adapter refused it, so another OBD app may hold it, and not as
/// if the adapter is off, unplugged or out of range. `shortest_ms` is the
/// shortest of the attempts, `message` what Android said.
pub fn classic_failure_looks_refused(shortest_ms: Option<u64>, message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    let said_refused = ["refused", "busy", "rejected"]
        .iter()
        .any(|word| message.contains(word));
    said_refused || shortest_ms.is_some_and(|ms| ms < CLASSIC_REFUSAL_BELOW_MS)
}

pub fn connect_help(f: &ConnectFacts) -> ConnectHelp {
    let mut items: Vec<CheckItem> = Vec::new();
    let opened = f.port_opened == Some(true);
    let answered = f.adapter_answered == Some(true);
    match f.kind {
        LinkKind::Replay => return ConnectHelp::default(),
        LinkKind::Usb => {
            let no_port = f.ports_found == Some(0);
            // First, and instead of the points about an adapter: it has none.
            if f.only_echo {
                let mut text = l(
                        "Dieser Anschluss gibt nur das Gesendete zurück, wie es ein KKL-Kabel tut. So ein Kabel spricht direkt mit den Steuergeräten (VW, Audi, Seat, Skoda). Caruspex verbindet sich auch damit: als Adapter das KKL-Kabel wählen.",
                        "This port only returns what was sent, as a KKL cable does. Such a cable talks to the control units directly (VW, Audi, Seat, Skoda). Caruspex connects over it as well: choose the KKL cable as the adapter.",
                    )
                    .to_string();
                // No page for it on a phone.
                if !f.phone {
                    text.push(' ');
                    text.push_str(l(
                        "Für BMW der E-Reihe gibt es die Seite BMW über K-Line.",
                        "For BMW's E series there is the page BMW via K-line.",
                    ));
                }
                items.push(check(
                    "kkl",
                    CheckState::Problem,
                    l("KKL-Kabel", "KKL cable"),
                    text,
                ));
            }
            let seen = if no_port {
                CheckState::Problem
            } else if opened || f.ports_found.is_some() {
                CheckState::Fine
            } else {
                CheckState::Check
            };
            items.push(if f.phone {
                check(
                    "otg",
                    seen,
                    l("OTG-Kabel", "OTG cable"),
                    l(
                        "Der Adapter braucht einen OTG-Adapter am Handy, ein einfaches Ladekabel reicht nicht. Bei manchen Handys muss USB-OTG erst in den Einstellungen eingeschaltet werden. Treiber braucht es nicht.",
                        "The adapter needs an OTG adapter on the phone, a plain charging cable is not enough. On some phones USB OTG has to be switched on in the settings first. No driver is needed.",
                    ),
                )
            } else {
                check(
                    "driver",
                    seen,
                    l("Treiber", "Driver"),
                    l(
                        "Ohne Treiber zeigt der Rechner keinen Anschluss. Meist fehlt der Treiber für den Chip im Kabel (CH340, FTDI oder CP210x), oder das USB-Kabel ist nur ein Ladekabel.",
                        "Without a driver the computer shows no port. Usually the driver for the chip in the cable is missing (CH340, FTDI or CP210x), or the USB cable is a charging cable only.",
                    ),
                )
            });
            if !no_port {
                items.push(check(
                    "port",
                    if f.port_busy {
                        CheckState::Problem
                    } else if opened {
                        CheckState::Fine
                    } else {
                        CheckState::Check
                    },
                    l("Anschluss frei", "Port free"),
                    if f.port_busy {
                        l(
                            "Ein anderes Programm hält den Anschluss, etwa eine andere Diagnose-App oder ein zweites Caruspex. Schließen und noch einmal verbinden.",
                            "Another program holds the port, such as another diagnostic app or a second Caruspex. Close it and connect again.",
                        )
                    } else if f.phone {
                        l(
                            "Steckt der Adapter noch, und darf Caruspex ihn benutzen? Android fragt beim Verbinden danach. Vielleicht hat ihn auch eine andere App offen.",
                            "Is the adapter still plugged in, and may Caruspex use it? Android asks when connecting. Another app may also have it open.",
                        )
                    } else {
                        l(
                            "Steckt der Adapter noch, und ist es der richtige Anschluss? Im Geräte-Manager unter Anschlüsse steht, welcher zum Adapter gehört.",
                            "Is the adapter still plugged in, and is it the right port? Device Manager lists under Ports which one belongs to the adapter.",
                        )
                    },
                ));
            }
            if f.kkl {
                items.push(check(
                    "ignition",
                    CheckState::Check,
                    l("Zündung an", "Ignition on"),
                    l(
                        "Ohne Zündung antwortet kein Steuergerät. Zündung einschalten, der Motor darf aus sein.",
                        "Without the ignition no control unit answers. Switch the ignition on, the engine may stay off.",
                    ),
                ));
            } else if opened && !f.only_echo {
                let bauds: Vec<String> = f.bauds_tried.iter().map(u32::to_string).collect();
                items.push(check(
                    "baud",
                    if answered {
                        CheckState::Fine
                    } else {
                        CheckState::Check
                    },
                    l("Baudrate", "Baud rate"),
                    args(
                        l(
                            "Probiert: %1 Baud. Manche Adapter brauchen eine feste Rate, einstellbar in den Einstellungen unter Verbindung.",
                            "Tried: %1 baud. Some adapters need a fixed rate, which can be set in Settings under Connection.",
                        ),
                        &[&bauds.join(", ")],
                    ),
                ));
            }
            if !f.kkl && !f.only_echo && (opened || f.port_opened.is_none()) {
                adapter_and_car(f, &mut items);
            }
        }
        LinkKind::Bluetooth => {
            // First, so it stays on top among the likely problems.
            if f.classic_failed && (!opened || f.silent_over_le) {
                items.push(check(
                    "other_app",
                    CheckState::Problem,
                    l("Andere OBD-App", "Another OBD app"),
                    if f.torque_installed {
                        l(
                            "Torque ist auf diesem Telefon installiert und hat den Adapter vielleicht noch offen. Ein klassischer Bluetooth-Adapter spricht nur mit einer App oder einem Gerät gleichzeitig. Torque trennen oder ganz schließen und dann noch einmal verbinden.",
                            "Torque is installed on this phone and may still have the adapter open. A classic Bluetooth adapter talks to one app or device at a time. Disconnect or fully close Torque, then connect again.",
                        )
                    } else {
                        l(
                            "Eine andere OBD-App auf diesem Telefon, etwa Torque, hat den Adapter vielleicht noch offen. Ein klassischer Bluetooth-Adapter spricht nur mit einer App oder einem Gerät gleichzeitig. Die andere App trennen oder ganz schließen und dann noch einmal verbinden.",
                            "Another OBD app on this phone, such as Torque, may still have the adapter open. A classic Bluetooth adapter talks to one app or device at a time. Disconnect or fully close the other app, then connect again.",
                        )
                    },
                ));
            }
            items.push(check(
                "bluetooth",
                if f.device_found == Some(true) || opened {
                    CheckState::Fine
                } else {
                    CheckState::Check
                },
                l("Bluetooth", "Bluetooth"),
                l(
                    "Bluetooth muss eingeschaltet sein.",
                    "Bluetooth must be switched on.",
                ),
            ));
            if opened && f.adapter_answered == Some(false) && f.phone && !f.iphone {
                // Open, yet nothing comes back: the pairing is not "fine".
                items.push(check(
                    "pairing",
                    CheckState::Check,
                    l("Neu koppeln", "Pair again"),
                    l(
                        "In den Bluetooth-Einstellungen von Android die Kopplung mit dem Adapter löschen, falls es eine gibt. Den Adapter abziehen, nach ein paar Sekunden wieder einstecken, neu koppeln (PIN meist 1234 oder 0000) und noch einmal verbinden. Das hat bei einem Adapter geholfen, der verbunden war, aber nicht antwortete.",
                        "Remove the pairing with the adapter in the Bluetooth settings of Android, if there is one. Unplug the adapter, plug it in again after a few seconds, pair it again (PIN usually 1234 or 0000) and connect once more. This helped with an adapter that was connected but did not answer.",
                    ),
                ));
            } else {
                items.push(check(
                    "pairing",
                    if opened {
                        CheckState::Fine
                    } else {
                        CheckState::Problem
                    },
                    l("Kopplung", "Pairing"),
                    if f.device_found == Some(false) && f.iphone {
                        l(
                            "Auf iPhone und iPad braucht Caruspex einen Adapter mit Bluetooth LE (ohne Kopplung) oder WLAN. Steht deiner nur in den Einstellungen unter Bluetooth, nutzt er klassisches Bluetooth. Das erlaubt Apple nur Apps, die der Hersteller des Adapters anmeldet. Der TOPDON CarPal zum Beispiel geht deshalb nur mit der App von TOPDON. Der OBDLink MX+ geht mit der Version aus TestFlight, wenn er in den Einstellungen gekoppelt ist.",
                            "On iPhone and iPad Caruspex needs an adapter with Bluetooth LE (no pairing) or Wi-Fi. If yours only shows up in the settings under Bluetooth, it uses classic Bluetooth. Apple allows that only to apps the maker of the adapter registers. The TOPDON CarPal, for example, therefore only works with TOPDON's own app. The OBDLink MX+ works with the version from TestFlight once it is paired in the settings.",
                        )
                    } else if f.device_found == Some(false) {
                        l(
                            "Kein Adapter in der Nähe. Bluetooth-LE-Adapter brauchen keine Kopplung; klassische einmal in den Systemeinstellungen koppeln, die PIN ist meist 1234 oder 0000. Manche Adapter haben nur bei Zündung an Strom.",
                            "No adapter nearby. Bluetooth LE adapters need no pairing; pair classic ones once in the system settings, the PIN is usually 1234 or 0000. Some adapters only have power with the ignition on.",
                        )
                    } else {
                        l(
                            "Der Adapter ließ keine Verbindung zu. Ist er noch mit einem Handy verbunden? Ein Adapter spricht nur mit einem Gerät.",
                            "The adapter refused the connection. Is it still connected to a phone? An adapter talks to one device only.",
                        )
                    },
                ));
            }
            if f.silent_over_le && !answered {
                silent_over_le(f, &mut items);
            }
            if opened {
                adapter_and_car(f, &mut items);
            } else {
                items.push(check(
                    "ignition",
                    CheckState::Check,
                    l("Zündung an", "Ignition on"),
                    l(
                        "Ohne Zündung antwortet kein Steuergerät. Zündung einschalten, der Motor darf aus sein.",
                        "Without the ignition no control unit answers. Switch the ignition on, the engine may stay off.",
                    ),
                ));
            }
        }
        LinkKind::Wifi => {
            wifi_items(f, &mut items);
            if !opened {
                items.push(check(
                    "address",
                    CheckState::Check,
                    l("Adresse und Port", "Address and port"),
                    l(
                        "Die meisten Adapter nutzen 192.168.0.10 und Port 35000, manche 192.168.4.1. Das steht in der Anleitung des Adapters.",
                        "Most adapters use 192.168.0.10 and port 35000, some 192.168.4.1. The adapter's manual says which.",
                    ),
                ));
            }
            adapter_and_car(f, &mut items);
        }
        LinkKind::Network if f.phone => {
            wifi_items(f, &mut items);
            items.push(check(
                "ignition",
                CheckState::Check,
                l("Zündung an", "Ignition on"),
                l(
                    "Ohne Zündung antwortet kein Steuergerät. Zündung einschalten, der Motor darf aus sein.",
                    "Without the ignition no control unit answers. Switch the ignition on, the engine may stay off.",
                ),
            ));
        }
        LinkKind::Network => {
            items.push(check(
                "cable",
                CheckState::Check,
                l("Netzwerkkabel", "Network cable"),
                l(
                    "Ein ENET-Kabel (Ethernet zu OBD) braucht die Brücke für die Aktivierung; ein einfaches Netzwerkkabel ohne sie geht nicht.",
                    "An ENET cable (Ethernet to OBD) needs the activation bridge; a plain network cable without it does not work.",
                ),
            ));
            items.push(check(
                "address",
                CheckState::Check,
                l("Netzwerkadresse", "Network address"),
                l(
                    "Der Rechner sollte seine Adresse automatisch beziehen. Antwortet das Auto nicht darauf, vergibt der Rechner nach etwa einer Minute selbst eine; dann noch einmal verbinden.",
                    "The computer should obtain its address automatically. If the car does not answer, the computer assigns one itself after about a minute; then connect again.",
                ),
            ));
            items.push(check(
                "firewall",
                CheckState::Check,
                l("Firewall", "Firewall"),
                l(
                    "Die Firewall muss die Suche nach dem Auto zulassen (UDP 6811 für ENET, 13400 für DoIP).",
                    "The firewall must allow the search for the car (UDP 6811 for ENET, 13400 for DoIP).",
                ),
            ));
            items.push(check(
                "ignition",
                CheckState::Check,
                l("Zündung an", "Ignition on"),
                l(
                    "Ohne Zündung antwortet kein Steuergerät. Zündung einschalten, der Motor darf aus sein.",
                    "Without the ignition no control unit answers. Switch the ignition on, the engine may stay off.",
                ),
            ));
        }
        LinkKind::Can => {
            if f.over_wifi {
                wifi_items(f, &mut items);
            } else {
                items.push(check(
                    "driver",
                    if opened {
                        CheckState::Fine
                    } else {
                        CheckState::Problem
                    },
                    l("Treiber", "Driver"),
                    l(
                        "Das CAN-Interface ließ sich nicht öffnen. Ist es eingesteckt und der Treiber installiert? Viele J2534-Treiber gibt es nur in 32 Bit, Caruspex braucht 64 Bit.",
                        "The CAN interface could not be opened. Is it plugged in and the driver installed? Many J2534 drivers exist in 32 bit only, Caruspex needs 64 bit.",
                    ),
                ));
            }
            if opened {
                if !f.bus_error.is_empty() {
                    items.push(check(
                        "bus",
                        CheckState::Problem,
                        l("Meldung vom Fahrzeugbus", "Message from the vehicle bus"),
                        args(
                            l(
                                "Der Adapter meldet %1. Das heißt meist: Zündung aus, falsches Protokoll oder ein Problem an der Leitung zum Auto.",
                                "The adapter reports %1. That usually means: ignition off, wrong protocol or a problem on the line to the car.",
                            ),
                            &[&f.bus_error],
                        ),
                    ));
                }
                items.push(check(
                    "bitrate",
                    if f.j1939 {
                        CheckState::Fine
                    } else {
                        CheckState::Check
                    },
                    l("Bitrate", "Bit rate"),
                    args(
                        l(
                            "Probiert: %1 kbit/s. Fast alle Autos ab 2008 nutzen 500 kbit/s an der OBD-Buchse, manche ältere 250 kbit/s.",
                            "Tried: %1 kbit/s. Almost all cars from 2008 use 500 kbit/s at the OBD socket, some older ones 250 kbit/s.",
                        ),
                        &[&(f.can_bit_rate / 1000).to_string()],
                    ),
                ));
                items.push(check(
                    "ignition",
                    CheckState::Problem,
                    l("Zündung an", "Ignition on"),
                    l(
                        "Ohne Zündung antwortet kein Steuergerät. Zündung einschalten, der Motor darf aus sein.",
                        "Without the ignition no control unit answers. Switch the ignition on, the engine may stay off.",
                    ),
                ));
            }
        }
    }
    if f.j1939 && f.kind != LinkKind::Replay {
        truck_items(f, &mut items);
    }
    let rank = |s: CheckState| match s {
        CheckState::Problem => 0,
        CheckState::Check => 1,
        CheckState::Fine => 2,
    };
    items.sort_by_key(|i| rank(i.state));
    ConnectHelp {
        found: found_lines(f),
        items,
    }
}

/// The points that only trucks have: the 9-pin plug with its cable, the
/// bit rate of the socket and the 24 V.
fn truck_items(f: &ConnectFacts, out: &mut Vec<CheckItem>) {
    // The bit rate check of the CAN interface speaks of cars.
    out.retain(|i| i.id != "bitrate");
    let tried = if f.can_bit_rate > 0 {
        (f.can_bit_rate / 1000).to_string()
    } else {
        f.protocols_tried
            .chars()
            .filter_map(|c| match c {
                'A' => Some("250"),
                'B' => Some("500"),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    out.push(check(
        "j1939_plug",
        CheckState::Check,
        l("Diagnosebuchse und Kabel", "Diagnostic socket and cable"),
        l(
            "Nordamerikanische Lkw haben eine runde 9-polige Buchse (Deutsch): Ein Adapterkabel von 9 Polen auf eine 16-polige OBD-Kupplung verbindet den Adapter. Europäische Lkw seit Euro 6 haben meist die 16-polige Buchse wie ein Auto. Transporter wie Sprinter, Transit oder Crafter sprechen normales OBD-II, dafür das Häkchen Lkw ausschalten.",
            "North American trucks have a round 9-pin socket (Deutsch): an adapter cable from 9 pins to a 16-pin OBD female connects the adapter. European trucks since Euro 6 mostly have the 16-pin socket like a car. Vans such as Sprinter, Transit or Crafter speak normal OBD-II, so switch the truck tick off for them.",
        ),
    ));
    out.push(check(
        "j1939_rate",
        CheckState::Check,
        l("Bitrate der Buchse", "Bit rate of the socket"),
        args(
            l(
                "Probiert: %1 kbit/s. Schwarze 9-polige Buchse (Typ 1): 250 kbit/s, grüne (Typ 2, ab etwa 2016): 500 kbit/s. Mit Automatisch probiert Caruspex beide.",
                "Tried: %1 kbit/s. Black 9-pin socket (type 1): 250 kbit/s, green (type 2, from about 2016): 500 kbit/s. With Automatic Caruspex tries both.",
            ),
            &[&tried],
        ),
    ));
    out.push(check(
        "j1939_voltage",
        CheckState::Check,
        l("24 Volt", "24 volts"),
        l(
            "Lkw haben meist 24 V. Viele billige ELM327-Adapter sind nur für 12 V gebaut und gehen daran kaputt: nur einen Adapter nehmen, der 24 V ausdrücklich verträgt.",
            "Trucks mostly run on 24 V. Many cheap ELM327 adapters are built for 12 V only and break on it: use only an adapter that is rated for 24 V.",
        ),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::german;

    fn ids(help: &ConnectHelp, state: CheckState) -> Vec<&'static str> {
        help.items
            .iter()
            .filter(|i| i.state == state)
            .map(|i| i.id)
            .collect()
    }

    #[test]
    fn no_port_at_all_points_to_the_driver() {
        let _lang = german();
        let help = connect_help(&ConnectFacts {
            kind: LinkKind::Usb,
            ports_found: Some(0),
            ..ConnectFacts::default()
        });
        assert_eq!(ids(&help, CheckState::Problem), ["driver"]);
        assert_eq!(help.items[0].id, "driver");
        assert!(help.items[0].text.contains("CH340"));
        assert_eq!(help.found, ["Es ist kein Anschluss zu sehen."]);
    }

    #[test]
    fn a_busy_port_is_named() {
        let _lang = german();
        let help = connect_help(&ConnectFacts {
            kind: LinkKind::Usb,
            port_opened: Some(false),
            port_busy: true,
            ..ConnectFacts::default()
        });
        assert_eq!(ids(&help, CheckState::Problem), ["port"]);
        assert!(help.items[0].text.contains("anderes Programm"));
    }

    #[test]
    fn a_kkl_cable_has_no_adapter_to_check() {
        let help = connect_help(&ConnectFacts {
            kind: LinkKind::Usb,
            port_opened: Some(true),
            kkl: true,
            ..ConnectFacts::default()
        });
        let all: Vec<_> = help.items.iter().map(|i| i.id).collect();
        assert_eq!(all, ["ignition", "driver", "port"]);
    }

    #[test]
    fn a_silent_adapter_asks_for_power_and_baud_rate() {
        let _lang = german();
        let help = connect_help(&ConnectFacts {
            kind: LinkKind::Usb,
            port_opened: Some(true),
            adapter_answered: Some(false),
            bauds_tried: vec![38400, 9600],
            ..ConnectFacts::default()
        });
        assert_eq!(ids(&help, CheckState::Problem), ["power"]);
        let baud = help.items.iter().find(|i| i.id == "baud").unwrap();
        assert_eq!(baud.state, CheckState::Check);
        assert!(baud.text.contains("38400, 9600"));
        assert!(ids(&help, CheckState::Fine).contains(&"port"));
    }

    #[test]
    fn a_kkl_cable_is_named_instead_of_the_adapter_checks() {
        let _lang = german();
        let facts = ConnectFacts {
            kind: LinkKind::Usb,
            port_opened: Some(true),
            adapter_answered: Some(false),
            only_echo: true,
            bauds_tried: vec![38400],
            ..ConnectFacts::default()
        };
        let help = connect_help(&facts);
        assert_eq!(ids(&help, CheckState::Problem), ["kkl"]);
        assert!(ids(&help, CheckState::Check).is_empty());
        assert!(help.items[0].text.contains("das KKL-Kabel wählen"));
        assert!(help.items[0].text.contains("BMW"));
        // The BMW page is missing on a phone.
        let phone = connect_help(&ConnectFacts {
            phone: true,
            ..facts
        });
        assert!(!phone.items[0].text.contains("BMW"));
    }

    #[test]
    fn adapter_answers_but_the_car_does_not() {
        let _lang = german();
        let help = connect_help(&ConnectFacts {
            kind: LinkKind::Usb,
            port_opened: Some(true),
            adapter_answered: Some(true),
            adapter_id: "ELM327 v1.5".into(),
            protocols_tried: "54312678".into(),
            bus_error: "UNABLE TO CONNECT".into(),
            bauds_tried: vec![38400],
            ..ConnectFacts::default()
        });
        assert_eq!(ids(&help, CheckState::Problem), ["bus", "ignition"]);
        assert!(ids(&help, CheckState::Check).contains(&"clone"));
        assert!(ids(&help, CheckState::Fine).contains(&"power"));
        let protocol = help.items.iter().find(|i| i.id == "protocol").unwrap();
        assert!(
            protocol
                .text
                .contains("KWP2000 (K-Line), ISO 9141 (K-Line), SAE J1850, CAN")
        );
        assert!(help.found.iter().any(|l| l.contains("ELM327 v1.5")));
    }

    #[test]
    fn bluetooth_wifi_network_and_can_have_their_own_points() {
        let _lang = german();
        let bt = connect_help(&ConnectFacts {
            kind: LinkKind::Bluetooth,
            device_found: Some(false),
            ..ConnectFacts::default()
        });
        assert_eq!(ids(&bt, CheckState::Problem), ["pairing"]);
        assert!(bt.items[0].text.contains("1234"));
        assert_eq!(bt.found, ["Kein Bluetooth-Adapter in der Nähe gefunden."]);

        // Something was there, only nothing with the name of an adapter.
        let others = connect_help(&ConnectFacts {
            kind: LinkKind::Bluetooth,
            device_found: Some(false),
            other_devices: 3,
            iphone: true,
            ..ConnectFacts::default()
        });
        assert!(others.found[0].contains("in der Nähe: 3."));
        // An iPhone pairs no adapter with a PIN.
        assert_eq!(ids(&others, CheckState::Problem), ["pairing"]);
        assert!(others.items[0].text.contains("Bluetooth LE"));
        assert!(!others.items[0].text.contains("1234"));

        let wifi = connect_help(&ConnectFacts {
            kind: LinkKind::Wifi,
            port_opened: Some(false),
            ..ConnectFacts::default()
        });
        assert_eq!(ids(&wifi, CheckState::Problem), ["wifi"]);
        assert!(ids(&wifi, CheckState::Check).contains(&"address"));

        let enet = connect_help(&ConnectFacts {
            kind: LinkKind::Network,
            ..ConnectFacts::default()
        });
        assert_eq!(
            ids(&enet, CheckState::Check),
            ["cable", "address", "firewall", "ignition"]
        );

        let can = connect_help(&ConnectFacts {
            kind: LinkKind::Can,
            port_opened: Some(true),
            can_bit_rate: 250000,
            ..ConnectFacts::default()
        });
        let rate = can.items.iter().find(|i| i.id == "bitrate").unwrap();
        assert!(rate.text.contains("250 kbit/s"));
        assert!(
            connect_help(&ConnectFacts {
                kind: LinkKind::Replay,
                ..ConnectFacts::default()
            })
            .items
            .is_empty()
        );
    }

    #[test]
    fn a_phone_is_not_sent_to_drivers_and_network_cables() {
        let _lang = german();
        let help = |facts: ConnectFacts| connect_help(&facts);
        let all = |h: &ConnectHelp| h.items.iter().map(|i| i.id).collect::<Vec<_>>();
        let usb = help(ConnectFacts {
            kind: LinkKind::Usb,
            phone: true,
            ports_found: Some(0),
            ..ConnectFacts::default()
        });
        assert_eq!(ids(&usb, CheckState::Problem), ["otg"]);
        assert!(!all(&usb).contains(&"driver"));
        let shut = help(ConnectFacts {
            kind: LinkKind::Usb,
            phone: true,
            port_opened: Some(false),
            ..ConnectFacts::default()
        });
        let port = shut.items.iter().find(|i| i.id == "port").unwrap();
        assert!(port.text.contains("Android fragt"), "{}", port.text);
        let network = help(ConnectFacts {
            kind: LinkKind::Network,
            phone: true,
            port_opened: Some(false),
            ..ConnectFacts::default()
        });
        assert_eq!(all(&network), ["wifi", "ignition"]);
        let can = help(ConnectFacts {
            kind: LinkKind::Can,
            over_wifi: true,
            port_opened: Some(false),
            ..ConnectFacts::default()
        });
        assert_eq!(all(&can), ["wifi"]);
    }

    /// iOS fails the first attempt while it still asks.
    #[test]
    fn an_iphone_is_told_about_the_local_network_until_the_way_is_open() {
        let _lang = german();
        for kind in [LinkKind::Wifi, LinkKind::Network] {
            let mut facts = ConnectFacts {
                kind,
                phone: true,
                iphone: true,
                port_opened: Some(false),
                ..ConnectFacts::default()
            };
            let has = |f: &ConnectFacts| {
                connect_help(f)
                    .items
                    .iter()
                    .any(|i| i.id == "local_network")
            };
            assert!(has(&facts));
            facts.port_opened = Some(true);
            assert!(!has(&facts));
            facts.port_opened = Some(false);
            facts.iphone = false;
            assert!(!has(&facts));
        }
    }

    #[test]
    fn a_truck_gets_plug_rate_and_voltage() {
        let _g = german();
        let truck = connect_help(&ConnectFacts {
            kind: LinkKind::Can,
            port_opened: Some(true),
            can_bit_rate: 500000,
            j1939: true,
            ..ConnectFacts::default()
        });
        let ids: Vec<&str> = truck.items.iter().map(|i| i.id).collect();
        assert!(ids.contains(&"j1939_plug"));
        assert!(ids.contains(&"j1939_voltage"));
        assert!(!ids.contains(&"bitrate"));
        let rate = truck.items.iter().find(|i| i.id == "j1939_rate").unwrap();
        assert!(rate.text.contains("500 kbit/s"));
        let elm = connect_help(&ConnectFacts {
            kind: LinkKind::Usb,
            port_opened: Some(true),
            adapter_answered: Some(true),
            protocols_tried: "AB".into(),
            j1939: true,
            ..ConnectFacts::default()
        });
        let rate = elm.items.iter().find(|i| i.id == "j1939_rate").unwrap();
        assert!(rate.text.contains("250, 500 kbit/s"), "{}", rate.text);
    }

    #[test]
    fn a_classic_failure_puts_another_app_on_top() {
        let _lang = german();
        let help = connect_help(&ConnectFacts {
            kind: LinkKind::Bluetooth,
            port_opened: Some(false),
            classic_failed: true,
            ..ConnectFacts::default()
        });
        assert_eq!(help.items[0].id, "other_app");
        assert_eq!(help.items[0].state, CheckState::Problem);
        assert!(help.items[0].text.contains("Eine andere OBD-App"));
        assert!(!help.items[0].text.contains("Torque ist"));
        // Without a failed classic connection there is no such point.
        let other = connect_help(&ConnectFacts {
            kind: LinkKind::Bluetooth,
            port_opened: Some(false),
            ..ConnectFacts::default()
        });
        assert!(other.items.iter().all(|i| i.id != "other_app"));
        // Opened, but the adapter did not answer: no other app holds it.
        let opened = connect_help(&ConnectFacts {
            kind: LinkKind::Bluetooth,
            port_opened: Some(true),
            classic_failed: true,
            adapter_answered: Some(false),
            ..ConnectFacts::default()
        });
        assert!(opened.items.iter().all(|i| i.id != "other_app"));
    }

    #[test]
    fn an_adapter_silent_over_bluetooth_le_gets_the_usual_reasons() {
        let _lang = german();
        let silent = ConnectFacts {
            kind: LinkKind::Bluetooth,
            phone: true,
            port_opened: Some(true),
            adapter_answered: Some(false),
            silent_over_le: true,
            ..ConnectFacts::default()
        };
        let ids = |f: &ConnectFacts| {
            let help = connect_help(f);
            assert!(help.items.iter().all(|i| i.id != "baud"));
            help.items.iter().map(|i| i.id).collect::<Vec<_>>()
        };
        let all = ids(&silent);
        assert_eq!(all[..4], ["power", "pairing", "other_app", "classic"]);
        // No classic Bluetooth on an iPhone, and none to suggest when it was
        // tried already.
        let iphone = ConnectFacts {
            iphone: true,
            ..silent.clone()
        };
        assert!(ids(&iphone).contains(&"other_app"));
        assert!(!ids(&iphone).contains(&"classic"));
        let both = ConnectFacts {
            classic_tried: true,
            classic_failed: true,
            ..silent.clone()
        };
        assert_eq!(ids(&both).iter().filter(|i| **i == "other_app").count(), 1);
        assert_eq!(ids(&both)[0], "other_app");
        assert!(!ids(&both).contains(&"classic"));
        // Pairing it again is for Android, over classic Bluetooth too.
        let pairing = |f: &ConnectFacts| {
            let help = connect_help(f);
            let mut found = help.items.iter().filter(|i| i.id == "pairing");
            let state = found.next().map(|i| i.state);
            assert!(found.next().is_none());
            state
        };
        let classic = ConnectFacts {
            silent_over_le: false,
            ..silent.clone()
        };
        let computer = ConnectFacts {
            phone: false,
            ..silent.clone()
        };
        assert_eq!(pairing(&silent), Some(CheckState::Check));
        assert_eq!(pairing(&classic), Some(CheckState::Check));
        assert_eq!(pairing(&iphone), Some(CheckState::Fine));
        assert_eq!(pairing(&computer), Some(CheckState::Fine));
        // An adapter that answers has none of these points.
        let answered = ConnectFacts {
            adapter_answered: Some(true),
            ..silent
        };
        assert!(!ids(&answered).contains(&"other_app"));
        assert_eq!(pairing(&answered), Some(CheckState::Fine));
    }

    #[test]
    fn a_classic_failure_with_torque_installed_names_torque() {
        let _lang = german();
        let help = connect_help(&ConnectFacts {
            kind: LinkKind::Bluetooth,
            port_opened: Some(false),
            classic_failed: true,
            torque_installed: true,
            ..ConnectFacts::default()
        });
        assert_eq!(help.items[0].id, "other_app");
        assert_eq!(help.items[0].state, CheckState::Problem);
        assert!(help.items[0].text.starts_with("Torque ist"));
    }

    #[test]
    fn clone_and_protocol_names() {
        assert!(looks_like_clone("ELM327 v1.5"));
        assert!(!looks_like_clone("ELM327 v2.2"));
        assert!(!looks_like_clone("OBDLink SX r4.2"));
        assert!(looks_like_clone("Interpreter v1.0"));
        assert!(!looks_like_clone(""));
        assert_eq!(protocol_families("6789"), "CAN");
        assert_eq!(protocol_families("x"), "");
    }
}

#[cfg(test)]
mod classic_failure_tests {
    use super::*;

    fn refused(error: &str) -> bool {
        let note = classic_failure_note(error).expect("a classic failure");
        classic_failure_looks_refused(note.shortest_ms, note.message)
    }

    #[test]
    fn a_classic_failure_that_came_back_quickly_looks_refused() {
        let error = "bt-connect-failed after 812ms: read failed, socket might closed or timeout, read ret: -1";
        let note = classic_failure_note(error).unwrap();
        assert_eq!(note.shortest_ms, Some(812));
        assert!(!note.torque_installed);
        assert_eq!(
            note.message,
            "read failed, socket might closed or timeout, read ret: -1"
        );
        assert!(refused(error));
    }

    #[test]
    fn a_classic_failure_after_the_page_timeout_is_no_refusal() {
        // The adapter is off, unplugged or out of range.
        assert!(!refused(
            "bt-connect-failed torque-installed after 11873ms: read failed, socket might closed or timeout, read ret: -1"
        ));
        let note =
            classic_failure_note("bt-connect-failed torque-installed after 11873ms: read failed")
                .unwrap();
        assert!(note.torque_installed);
    }

    #[test]
    fn a_classic_failure_that_android_calls_refused_is_one_even_when_slow() {
        assert!(refused(
            "bt-connect-failed after 9000ms: Connection refused"
        ));
        assert!(refused(
            "java.lang.IllegalStateException: bt-connect-failed after 9000ms: device busy"
        ));
    }

    #[test]
    fn another_error_is_no_classic_failure() {
        assert!(classic_failure_note("not-paired").is_none());
        // Without a time, only the message can tell.
        assert!(!refused("bt-connect-failed: connect"));
    }
}
