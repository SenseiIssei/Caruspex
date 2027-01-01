//! Serial port (USB adapters, Bluetooth SPP, KKL cable) on top of the
//! serialport crate, with the port list and adapter guesses of the C++
//! version.

use std::io::{ErrorKind, Read, Write};
#[cfg(windows)]
use std::os::windows::io::AsRawHandle;
use std::time::{Duration, Instant};

use caruspex_i18n::l;
use serialport::{ClearBuffer, DataBits, FlowControl, Parity, SerialPort, StopBits};

#[cfg(target_os = "ios")]
use crate::no_serial as serialport;
use crate::transport::{LineParity, Transport};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PortInfo {
    /// "COM5", "/dev/ttyUSB0"
    pub device: String,
    /// "USB-SERIAL CH340 (COM5)"
    pub description: String,
    /// "USB\\VID_1A86&PID_7523\\..."
    pub hardware_id: String,
    pub vid: u16,
    pub pid: u16,
    /// The USB interface of the port, when the system reports one: `MI_xx` in a
    /// Windows hardware id, `bInterfaceNumber` on Linux, the data port on Android.
    pub interface: Option<u8>,
    pub likely_adapter: bool,
    /// "CH340", "FTDI FT232R", ...
    pub chip_guess: String,
}

struct ChipHint {
    vid: u16,
    pid: u16,
    name: &'static str,
    /// Only where the name contains German.
    name_en: Option<&'static str>,
}

// Chips found in diagnostic adapters and KKL cables.
const CHIPS: [ChipHint; 9] = [
    ChipHint {
        vid: 0x0403,
        pid: 0x6001,
        name: "FTDI FT232R",
        name_en: None,
    },
    ChipHint {
        vid: 0x0403,
        pid: 0x6015,
        name: "FTDI FT231X",
        name_en: None,
    },
    ChipHint {
        vid: 0x0403,
        pid: 0x6010,
        name: "FTDI FT2232",
        name_en: None,
    },
    ChipHint {
        vid: 0x0403,
        pid: 0xFA20,
        name: "FTDI (Ross-Tech HEX)",
        name_en: None,
    },
    ChipHint {
        vid: 0x1A86,
        pid: 0x7523,
        name: "CH340",
        name_en: None,
    },
    ChipHint {
        vid: 0x1A86,
        pid: 0x5523,
        name: "CH341",
        name_en: None,
    },
    ChipHint {
        vid: 0x10C4,
        pid: 0xEA60,
        name: "CP2102",
        name_en: None,
    },
    ChipHint {
        vid: 0x067B,
        pid: 0x2303,
        name: "PL2303",
        name_en: None,
    },
    // OpenDIAG (opendiag-firmware, usb_cdc.c). Its first port is the ELM327
    // data link; the second is the debug console, see is_opendiag_console.
    ChipHint {
        vid: OPENDIAG_VID,
        pid: OPENDIAG_PID,
        name: "OpenDIAG (ESP32-S3)",
        name_en: None,
    },
];

/// Only the Windows list knows this one (any product id). It is kept out of
/// CHIPS so that the POSIX lookup never depends on where it sits.
const WINDOWS_ONLY_CHIPS: [ChipHint; 1] = [ChipHint {
    vid: 0x2303,
    pid: 0x0000,
    name: "PL2303 (Variante)",
    name_en: Some("PL2303 (variant)"),
}];

const OPENDIAG_VID: u16 = 0x1209;
const OPENDIAG_PID: u16 = 0xD1A6;
/// The first CDC port, interface 0, is the ELM327 data link. The second,
/// `ITF_NUM_CDC_1` (interface 2), is the debug console: its shell can change the
/// adapter's modes and drive its connector pins, so no probe, search or send
/// may ever go to it.
const OPENDIAG_DATA_INTERFACE: u8 = 0;

/// True for every OpenDIAG port that is not known to be the data link. An
/// unknown interface counts as the console: a port the system does not number
/// is never offered as the adapter, because the wrong guess would send ELM327
/// text into the debug shell.
fn is_opendiag_console(vid: u16, pid: u16, interface: Option<u8>) -> bool {
    vid == OPENDIAG_VID && pid == OPENDIAG_PID && interface != Some(OPENDIAG_DATA_INTERFACE)
}

/// The USB interface number of a Windows hardware id, from its `&MI_xx` part
/// ("USB\\VID_1209&PID_D1A6&MI_02\\...").
fn parse_windows_interface(hardware_id: &str) -> Option<u8> {
    let up = hardware_id.to_ascii_uppercase();
    let at = up.find("&MI_")? + 4;
    u8::from_str_radix(up.get(at..at + 2)?, 16).ok()
}

/// The sysfs file that holds the interface number of a Linux tty's USB interface.
#[cfg(any(unix, test))]
fn sysfs_interface_file(name: &str) -> String {
    format!("/sys/class/tty/{name}/device/bInterfaceNumber")
}

/// The interface number as sysfs writes it: hex with a newline.
#[cfg(any(unix, test))]
fn parse_sysfs_interface(text: &str) -> Option<u8> {
    u8::from_str_radix(text.trim(), 16).ok()
}

/// Reads up to four hex digits like `sscanf("%4x")`.
fn scan_hex4(text: &str) -> u16 {
    let digits: String = text
        .chars()
        .take(4)
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    u16::from_str_radix(&digits, 16).unwrap_or(0)
}

/// VID and PID out of a Windows hardware id ("USB\\VID_1A86&PID_7523\\...",
/// "FTDIBUS\\VID_0403+PID_6001+...").
pub fn parse_usb_id(hardware_id: &str) -> (u16, u16) {
    let up = hardware_id.to_ascii_uppercase();
    let vid = up
        .find("VID_")
        .map(|v| scan_hex4(&up[v + 4..]))
        .unwrap_or(0);
    let pid = up
        .find("PID_")
        .map(|p| scan_hex4(&up[p + 4..]))
        .unwrap_or(0);
    (vid, pid)
}

/// Whether the description or hardware id look like a diagnostic adapter.
pub fn looks_like_adapter(text: &str) -> bool {
    const HINTS: [&str; 14] = [
        "OBD",
        "ELM",
        "FTDI",
        "CH340",
        "CH341",
        "CP210",
        "PL2303",
        "USB SERIAL",
        "USB-SERIAL",
        "BLUETOOTH",
        "SILICON LABS",
        "PROLIFIC",
        "VCI",
        "KKL",
    ];
    let up = text.to_ascii_uppercase();
    HINTS.iter().any(|h| up.contains(h))
}

/// The chip guess of the Windows list: an entry with product id 0 matches
/// every product of that vendor.
pub fn chip_guess(vid: u16, pid: u16) -> String {
    CHIPS
        .iter()
        .chain(WINDOWS_ONLY_CHIPS.iter())
        .find(|c| c.vid == vid && (c.pid == pid || c.pid == 0))
        .map(|c| match c.name_en {
            Some(en) => l(c.name, en).to_string(),
            None => c.name.to_string(),
        })
        .unwrap_or_default()
}

/// Fills VID, PID, chip guess and the adapter guess the way the Windows code
/// does, from device, description and hardware id.
pub fn describe_windows_port(device: &str, description: &str, hardware_id: &str) -> PortInfo {
    let (vid, pid) = parse_usb_id(hardware_id);
    let mut info = PortInfo {
        device: device.to_string(),
        description: if description.is_empty() {
            device.to_string()
        } else {
            description.to_string()
        },
        hardware_id: hardware_id.to_string(),
        vid,
        pid,
        interface: parse_windows_interface(hardware_id),
        likely_adapter: false,
        chip_guess: chip_guess(vid, pid),
    };
    info.likely_adapter = !info.chip_guess.is_empty()
        || looks_like_adapter(&format!("{} {}", info.description, info.hardware_id));
    if is_opendiag_console(info.vid, info.pid, info.interface) {
        // Not an adapter, whatever its name or chip says. finish_port_list drops it.
        info.chip_guess.clear();
        info.likely_adapter = false;
    }
    info
}

/// Adapters first, then by name.
pub fn sort_ports(ports: &mut [PortInfo]) {
    ports.sort_by(|a, b| {
        b.likely_adapter
            .cmp(&a.likely_adapter)
            .then_with(|| a.device.cmp(&b.device))
    });
}

/// The list the user sees: sorted, without the OpenDIAG debug console. Every
/// platform's enumerator ends here, so none of them can forget the console.
pub fn finish_port_list(mut ports: Vec<PortInfo>) -> Vec<PortInfo> {
    ports.retain(|p| !is_opendiag_console(p.vid, p.pid, p.interface));
    sort_ports(&mut ports);
    ports
}

/// All COM ports with description and USB ID.
#[cfg(windows)]
pub fn enumerate_ports() -> Vec<PortInfo> {
    windows_ports::enumerate()
}

#[cfg(windows)]
mod windows_ports {
    //! The C++ version asks SetupAPI for the present devices of the "Ports"
    //! class and reads PortName, the friendly name and the hardware id. The
    //! same values live in the registry under Enum, which is readable without
    //! unsafe code; the serialport crate says which ports are present.

    use std::collections::HashMap;

    use winreg::RegKey;
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};

    use super::{PortInfo, describe_windows_port, finish_port_list};

    /// GUID_DEVCLASS_PORTS
    const PORTS_CLASS: &str = "{4d36e978-e325-11ce-bfc1-08002be10318}";

    struct Entry {
        description: String,
        hardware_id: String,
    }

    fn registry_ports() -> HashMap<String, Entry> {
        let mut out = HashMap::new();
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let Ok(root) = hklm.open_subkey_with_flags(r"SYSTEM\CurrentControlSet\Enum", KEY_READ)
        else {
            return out;
        };
        for enumerator in root.enum_keys().flatten() {
            let Ok(e) = root.open_subkey_with_flags(&enumerator, KEY_READ) else {
                continue;
            };
            for device in e.enum_keys().flatten() {
                let Ok(d) = e.open_subkey_with_flags(&device, KEY_READ) else {
                    continue;
                };
                for instance in d.enum_keys().flatten() {
                    let Ok(i) = d.open_subkey_with_flags(&instance, KEY_READ) else {
                        continue;
                    };
                    let class: String = i.get_value("ClassGUID").unwrap_or_default();
                    if !class.eq_ignore_ascii_case(PORTS_CLASS) {
                        continue;
                    }
                    let Ok(params) = i.open_subkey_with_flags("Device Parameters", KEY_READ) else {
                        continue;
                    };
                    let port: String = params.get_value("PortName").unwrap_or_default();
                    if !port.starts_with("COM") {
                        continue;
                    }
                    let description: String = i.get_value("FriendlyName").unwrap_or_default();
                    // A multi-string; the C++ buffer only saw the first entry.
                    let hardware_id = i
                        .get_value::<Vec<String>, _>("HardwareID")
                        .ok()
                        .and_then(|v| v.into_iter().next())
                        .unwrap_or_default();
                    out.insert(
                        port,
                        Entry {
                            description,
                            hardware_id,
                        },
                    );
                }
            }
        }
        out
    }

    pub(crate) fn enumerate() -> Vec<PortInfo> {
        let present = serialport::available_ports().unwrap_or_default();
        let registry = registry_ports();
        let mut out = Vec::new();
        for port in present {
            if !port.port_name.starts_with("COM") {
                continue;
            }
            if let Some(entry) = registry.get(&port.port_name) {
                out.push(describe_windows_port(
                    &port.port_name,
                    &entry.description,
                    &entry.hardware_id,
                ));
                continue;
            }
            // Not in the registry walk (no rights, or not of the Ports
            // class): what the serialport crate knows.
            let (description, hardware_id) = match &port.port_type {
                serialport::SerialPortType::UsbPort(usb) => (
                    usb.product.clone().unwrap_or_default(),
                    format!("USB\\VID_{:04X}&PID_{:04X}", usb.vid, usb.pid),
                ),
                _ => (String::new(), String::new()),
            };
            out.push(describe_windows_port(
                &port.port_name,
                &description,
                &hardware_id,
            ));
        }
        finish_port_list(out)
    }
}

/// VID and PID of the USB device a serial port of Linux belongs to. `device`
/// is the entry of that name in /sys/class/tty/<port>, a link into the tree
/// of the devices. For `ttyACM` it leads to the USB interface, right below
/// the USB device; `ttyUSB` drivers (CH340, FTDI, CP210x) have a folder of
/// their own below the interface. Not further up: the hub has ids as well.
#[cfg(any(test, all(unix, not(target_os = "ios"))))]
fn usb_ids_of(device: &std::path::Path) -> Option<(u16, u16)> {
    let read_hex = |file: std::path::PathBuf| -> Option<u16> {
        u16::from_str_radix(std::fs::read_to_string(file).ok()?.trim(), 16).ok()
    };
    let at = std::fs::canonicalize(device).ok()?;
    at.ancestors().take(3).find_map(|dir| {
        Some((
            read_hex(dir.join("idVendor"))?,
            read_hex(dir.join("idProduct"))?,
        ))
    })
}

/// All USB and Bluetooth serial ports under /dev.
#[cfg(all(unix, not(target_os = "ios")))]
pub fn enumerate_ports() -> Vec<PortInfo> {
    // Names under which USB adapters and Bluetooth ports appear.
    const PREFIXES: [&str; 9] = [
        "ttyUSB",
        "ttyACM",
        "rfcomm",
        "cu.usbserial",
        "cu.usbmodem",
        "cu.SLAB",
        "cu.wchusbserial",
        "cu.Bluetooth",
        "tty.usbserial",
    ];
    let mut out = Vec::new();
    let Ok(dir) = std::fs::read_dir("/dev") else {
        return out;
    };
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !PREFIXES.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        let mut info = PortInfo {
            device: format!("/dev/{name}"),
            description: name.clone(),
            ..PortInfo::default()
        };
        // Only Linux has this folder.
        let device = format!("/sys/class/tty/{name}/device");
        if let Some((vid, pid)) = usb_ids_of(std::path::Path::new(&device)) {
            info.vid = vid;
            info.pid = pid;
            // The interface of a composite device, from its own sysfs directory.
            info.interface = std::fs::read_to_string(sysfs_interface_file(&name))
                .ok()
                .and_then(|text| parse_sysfs_interface(&text));
            info.hardware_id = format!("USB VID_{vid:04X} PID_{pid:04X}");
            // The POSIX list matches exact product ids only.
            if let Some(chip) = CHIPS.iter().find(|c| c.vid == vid && c.pid == pid) {
                info.chip_guess = chip.name.to_string();
            }
        }
        info.likely_adapter = true; // after the name filter only suitable ports remain
        out.push(info);
    }
    finish_port_list(out)
}

#[cfg(any(target_os = "ios", not(any(windows, unix))))]
pub fn enumerate_ports() -> Vec<PortInfo> {
    Vec::new()
}

/// Baud rates the POSIX version can set. 10400 is the K-line speed of
/// KWP2000 (ISO 14230); the serialport crate sets it as a custom rate. VAG
/// climate units talk at 4800 (issue 136).
#[cfg(unix)]
fn baud_supported(baud: u32) -> bool {
    matches!(
        baud,
        4800 | 9600 | 10400 | 19200 | 38400 | 57600 | 115200 | 230400 | 460800 | 500000 | 921600
    )
}

#[cfg(not(unix))]
fn baud_supported(_baud: u32) -> bool {
    true
}

fn unsupported_baud(baud: u32) -> String {
    format!(
        "{}{}{}",
        l("Baudrate ", "Baud rate "),
        baud,
        l(" wird nicht unterstützt", " is not supported")
    )
}

/// One serial port, 8N1 without flow control, DTR and RTS on.
#[derive(Default)]
pub struct Serial {
    port: Option<Box<dyn SerialPort>>,
    device: String,
    baud: u32,
    /// Reads and writes in a row that failed with something else than a
    /// timeout.
    failures: u32,
    /// Windows: the handle of `port`, for the DCB line control. Zero when no
    /// port is open.
    #[cfg(windows)]
    line_handle: usize,
}

/// So many failures in a row mean the port is gone, also where the system
/// cannot say so itself.
const FAILURES_UNTIL_LOST: u32 = 3;

/// Nothing there right now, as opposed to a port that is gone.
fn temporary(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::TimedOut | ErrorKind::Interrupted | ErrorKind::WouldBlock
    )
}

/// The line control of the DCB flag word: fDtrControl is bits 4 and 5, and
/// fRtsControl bits 12 and 13. serialport sets both to DISABLE for
/// FlowControl::None. On an OpenDIAG adapter that setting gave no reply at
/// all (the probe got nothing back for ATZ), and with ENABLE the reply came
/// back. In the bench test a SetCommState with DTR set to DISABLE took DTR
/// down, and with ENABLE it kept DTR up. Other bits are not touched.
#[cfg(any(windows, test))]
const DTR_CONTROL_MASK: u32 = 0b11 << 4;
#[cfg(any(windows, test))]
const RTS_CONTROL_MASK: u32 = 0b11 << 12;
/// DTR_CONTROL_ENABLE and RTS_CONTROL_ENABLE are both 1; the DISABLE values are 0.
#[cfg(any(windows, test))]
const LINE_CONTROL_ENABLE: u32 = 1;

#[cfg(any(windows, test))]
fn with_line_control(flags: u32, dtr: bool, rts: bool) -> u32 {
    let flags = flags & !(DTR_CONTROL_MASK | RTS_CONTROL_MASK);
    let dtr_bits = if dtr { LINE_CONTROL_ENABLE << 4 } else { 0 };
    let rts_bits = if rts { LINE_CONTROL_ENABLE << 12 } else { 0 };
    flags | dtr_bits | rts_bits
}

/// Writes DTR and RTS control into the DCB of an open port. A later
/// SetCommState, which serialport makes for a baud rate or parity change,
/// keeps the lines as they are. False when the port refuses the DCB.
#[cfg(windows)]
#[allow(unsafe_code)]
fn set_line_control(handle: usize, dtr: bool, rts: bool) -> bool {
    use windows_sys::Win32::Devices::Communication::{DCB, GetCommState, SetCommState};
    use windows_sys::Win32::Foundation::HANDLE;

    let handle = handle as HANDLE;
    // SAFETY: a DCB is plain data, and GetCommState fills in the whole struct.
    let mut dcb: DCB = unsafe { std::mem::zeroed() };
    dcb.DCBlength = std::mem::size_of::<DCB>() as u32;
    if unsafe { GetCommState(handle, &mut dcb) } == 0 {
        return false;
    }
    dcb._bitfield = with_line_control(dcb._bitfield, dtr, rts);
    unsafe { SetCommState(handle, &dcb) != 0 }
}

/// Has the driver hand over what it holds as soon as the prompt of an ELM327
/// comes in. An FTDI chip otherwise waits for its latency timer, 16 ms by
/// default, with every answer: with an OBDLink EX a command took 16.0 ms
/// without this and 1.9 ms with it. The event character alone changes
/// nothing, the driver only looks for it while somebody waits for the event.
#[cfg(windows)]
#[allow(unsafe_code)]
fn hand_over_at_prompt(handle: usize) -> bool {
    use windows_sys::Win32::Devices::Communication::{
        DCB, EV_RXFLAG, GetCommState, SetCommMask, SetCommState,
    };
    use windows_sys::Win32::Foundation::HANDLE;

    let handle = handle as HANDLE;
    // SAFETY: a DCB is plain data, and GetCommState fills in the whole struct.
    let mut dcb: DCB = unsafe { std::mem::zeroed() };
    dcb.DCBlength = std::mem::size_of::<DCB>() as u32;
    if unsafe { GetCommState(handle, &mut dcb) } == 0 {
        return false;
    }
    dcb.EvtChar = b'>' as _;
    unsafe { SetCommState(handle, &dcb) != 0 && SetCommMask(handle, EV_RXFLAG) != 0 }
}

/// `struct serial_struct` of linux/serial.h.
#[cfg(target_os = "linux")]
#[repr(C)]
struct SerialStruct {
    kind: libc::c_int,
    line: libc::c_int,
    port: libc::c_uint,
    irq: libc::c_int,
    flags: libc::c_int,
    xmit_fifo_size: libc::c_int,
    custom_divisor: libc::c_int,
    baud_base: libc::c_int,
    close_delay: libc::c_ushort,
    io_type: libc::c_char,
    reserved: [libc::c_char; 1],
    hub6: libc::c_int,
    closing_wait: libc::c_ushort,
    closing_wait2: libc::c_ushort,
    iomem_base: *mut libc::c_uchar,
    iomem_reg_shift: libc::c_ushort,
    port_high: libc::c_uint,
    iomap_base: libc::c_ulong,
}

/// The same on Linux: `setserial low_latency` sets the latency timer of an
/// FTDI chip to 1 ms, also for the single bytes of a KKL cable. No root is
/// needed for this flag, and a driver without the timer ignores or refuses it.
/// Not measured yet.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn low_latency(fd: std::os::fd::RawFd) -> bool {
    const ASYNC_LOW_LATENCY: libc::c_int = 1 << 13;
    // SAFETY: the struct is laid out like that of the kernel header, plain
    // numbers and a pointer that may be null. The kernel fills it in and
    // reads it back.
    unsafe {
        let mut line: SerialStruct = std::mem::zeroed();
        if libc::ioctl(fd, libc::TIOCGSERIAL as _, &raw mut line) != 0 {
            return false;
        }
        line.flags |= ASYNC_LOW_LATENCY;
        libc::ioctl(fd, libc::TIOCSSERIAL as _, &raw const line) == 0
    }
}

impl Serial {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, device: &str, baud: u32) -> Result<(), String> {
        self.close();
        crate::hardware_guard::reject_real_hardware()?;
        // An ELM327 and a KKL cable on USB go through the plugin of the app
        // there; what comes by here is a K+DCAN cable.
        if cfg!(target_os = "android") {
            return Err(l(
                "Auf Android gehen K+DCAN-Kabel noch nicht. Am PC und am Mac gehen sie.",
                "K+DCAN cables do not work on Android yet. They do on a PC and a Mac.",
            )
            .to_string());
        }
        if !baud_supported(baud) {
            return Err(unsupported_baud(baud));
        }
        let builder = serialport::new(device, baud)
            .data_bits(DataBits::Eight)
            .parity(Parity::None)
            .stop_bits(StopBits::One)
            .flow_control(FlowControl::None)
            .dtr_on_open(true)
            .timeout(Duration::from_millis(60));
        // Windows: the port is opened natively, so that its DCB line control
        // can be set (see set_line_control). dtr_on_open has raised DTR by now,
        // and with the control enabled a later SetCommState keeps it up.
        #[cfg(windows)]
        let opened = builder.open_native().map(|port| {
            let handle = port.as_raw_handle() as usize;
            (Box::new(port) as Box<dyn SerialPort>, handle)
        });
        #[cfg(target_os = "linux")]
        let opened = builder.open_native().map(|port| {
            let _ = low_latency(std::os::fd::AsRawFd::as_raw_fd(&port));
            (Box::new(port) as Box<dyn SerialPort>, 0)
        });
        #[cfg(not(any(windows, target_os = "linux")))]
        let opened = builder.open().map(|port| (port, 0));
        let (mut port, _line_handle) = match opened {
            Ok(opened) => opened,
            Err(e) => return Err(open_error(device, baud, &e)),
        };
        #[cfg(windows)]
        {
            self.line_handle = _line_handle;
            let _ = set_line_control(self.line_handle, true, true);
            let _ = hand_over_at_prompt(self.line_handle);
        }
        let _ = port.write_request_to_send(true);
        let _ = port.clear(ClearBuffer::All);
        self.port = Some(port);
        self.device = device.to_string();
        self.baud = baud;
        self.failures = 0;
        #[cfg(unix)]
        crate::timing::sleep_ms(150); // some adapters need a moment after opening
        Ok(())
    }

    pub fn close(&mut self) {
        self.port = None;
        #[cfg(windows)]
        {
            self.line_handle = 0;
        }
        self.device.clear();
        self.baud = 0;
    }

    pub fn is_open(&self) -> bool {
        self.port.is_some()
    }

    pub fn write(&mut self, data: &[u8]) -> bool {
        let Some(port) = self.port.as_mut() else {
            return false;
        };
        let _ = port.set_timeout(Duration::from_millis(500));
        match port.write_all(data) {
            Ok(()) => true,
            Err(e) => {
                self.failures += u32::from(!temporary(&e));
                false
            }
        }
    }

    /// The port is gone: the cable was pulled, or the Bluetooth port closed.
    /// Asks the system how many bytes are waiting, which it can only answer
    /// for a device that is still there.
    pub fn lost(&self) -> bool {
        self.failures >= FAILURES_UNTIL_LOST
            || self
                .port
                .as_ref()
                .is_none_or(|port| port.bytes_to_read().is_err())
    }

    /// Reads whatever arrives within `timeout_ms`. Empty = nothing there.
    /// Returns as soon as something came in; the caller decides whether it
    /// needs more.
    pub fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        let Some(port) = self.port.as_mut() else {
            return Vec::new();
        };
        let _ = port.set_timeout(Duration::from_millis(timeout_ms.max(1)));
        let started = Instant::now();
        let mut buffer = [0u8; 512];
        match port.read(&mut buffer) {
            Ok(n) if n > 0 => {
                self.failures = 0;
                buffer[..n].to_vec()
            }
            // A quiet port has waited its time already.
            Err(e) if temporary(&e) => {
                self.failures = 0;
                Vec::new()
            }
            // A pulled cable answers every read with an error at once.
            _ => {
                self.failures += 1;
                crate::timing::wait_out(started, timeout_ms);
                Vec::new()
            }
        }
    }

    pub fn flush_input(&mut self) {
        if let Some(port) = self.port.as_ref() {
            let _ = port.clear(ClearBuffer::Input);
        }
    }

    /// Pulls the transmit line permanently low. Needed for the 5-baud
    /// wake-up address of KWP1281, which is clocked out by hand.
    pub fn set_break(&mut self, active: bool) -> bool {
        let Some(port) = self.port.as_ref() else {
            return false;
        };
        if active {
            port.set_break().is_ok()
        } else {
            port.clear_break().is_ok()
        }
    }

    /// Change the baud rate on the fly without closing the port.
    pub fn change_baud(&mut self, baud: u32) -> bool {
        if !baud_supported(baud) {
            return false;
        }
        let Some(port) = self.port.as_mut() else {
            return false;
        };
        if port.set_baud_rate(baud).is_err() {
            return false;
        }
        self.baud = baud;
        true
    }

    /// Parity on the fly: BMW's DS2 needs even parity, the rest none.
    pub fn set_parity(&mut self, parity: LineParity) -> bool {
        let Some(port) = self.port.as_mut() else {
            return false;
        };
        let wanted = match parity {
            LineParity::None => Parity::None,
            LineParity::Even => Parity::Even,
        };
        port.set_parity(wanted).is_ok()
    }

    /// Sets the DTR and RTS lines. Open turns both on, which the ELM327
    /// adapters like; a K+DCAN cable on the K-line is driven with both off,
    /// the way the EDIABAS drivers leave them for cables that echo.
    pub fn set_control_lines(&mut self, dtr: bool, rts: bool) -> bool {
        let Some(port) = self.port.as_mut() else {
            return false;
        };
        // Windows: the same lines go into the DCB, so the next baud rate or
        // parity change keeps them. BMW's K+DCAN session switches both off
        // here and changes the baud rate and parity later; see the test
        // bmw_k_dcan_lines_stay_off_across_baud_and_parity_changes.
        #[cfg(windows)]
        let dcb_ok = set_line_control(self.line_handle, dtr, rts);
        #[cfg(not(windows))]
        let dcb_ok = true;
        let dtr_ok = port.write_data_terminal_ready(dtr).is_ok();
        let rts_ok = port.write_request_to_send(rts).is_ok();
        dcb_ok && dtr_ok && rts_ok
    }

    pub fn device(&self) -> &str {
        &self.device
    }
    pub fn baud(&self) -> u32 {
        self.baud
    }
}

#[cfg(windows)]
fn open_error(device: &str, baud: u32, _error: &serialport::Error) -> String {
    // The serialport crate keeps only the text of the Windows error. Opening
    // the same path once more with the standard library gives the number.
    let path = if device.starts_with('\\') {
        device.to_string()
    } else {
        format!(r"\\.\{device}")
    };
    match std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
    {
        // The port itself opens: SetCommState refused the settings.
        Ok(_) => unsupported_baud(baud),
        Err(e) => {
            let code = e.raw_os_error().unwrap_or(0);
            let mut text = format!(
                "{}{}{})",
                device,
                l(
                    " lässt sich nicht öffnen (Windows-Fehler ",
                    " cannot be opened (Windows error "
                ),
                code
            );
            const ERROR_FILE_NOT_FOUND: i32 = 2;
            const ERROR_ACCESS_DENIED: i32 = 5;
            if code == ERROR_ACCESS_DENIED {
                text.push_str(l(
                    ": belegt ein anderes Programm den Port?",
                    ": is another program using the port?",
                ));
            }
            if code == ERROR_FILE_NOT_FOUND {
                text.push_str(l(": Port existiert nicht.", ": port does not exist."));
            }
            text
        }
    }
}

#[cfg(not(windows))]
fn open_error(device: &str, _baud: u32, error: &serialport::Error) -> String {
    let mut text = format!(
        "{}{}{}",
        device,
        l(" lässt sich nicht öffnen: ", " cannot be opened: "),
        error.description
    );
    if matches!(
        error.kind,
        serialport::ErrorKind::Io(std::io::ErrorKind::PermissionDenied)
    ) {
        text.push_str(l(
            " (fehlt die Gruppe dialout? sudo usermod -aG dialout $USER)",
            " (missing the dialout group? sudo usermod -aG dialout $USER)",
        ));
    }
    text
}

/// An ELM327 on a serial port (USB, or Bluetooth SPP as a COM port).
#[derive(Default)]
pub struct SerialTransport {
    port: Serial,
}

impl SerialTransport {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn open(&mut self, device: &str, baud: u32) -> Result<(), String> {
        self.port.open(device, baud)
    }
    pub fn serial(&self) -> &Serial {
        &self.port
    }
}

impl Transport for SerialTransport {
    fn write(&mut self, data: &[u8]) -> bool {
        self.port.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.port.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.port.flush_input()
    }
    fn name(&self) -> String {
        format!(
            "{} @ {}{}",
            self.port.device(),
            self.port.baud(),
            l(" Baud", " baud")
        )
    }
    fn lost(&mut self) -> bool {
        self.port.lost()
    }
    fn has_baud_rate(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_control_sets_dtr_and_rts_and_keeps_other_dcb_bits() {
        // fBinary (bit 0) and the other bits of the flag word stay as they are.
        let other = 1 | (1 << 2) | (1 << 8);
        assert_eq!(
            with_line_control(other, true, true),
            other | (1 << 4) | (1 << 12)
        );
        assert_eq!(with_line_control(other, false, false), other);
        assert_eq!(with_line_control(0, true, false), 1 << 4);
        assert_eq!(with_line_control(0, false, true), 1 << 12);
        // RTS_CONTROL_HANDSHAKE (2) and DTR_CONTROL_HANDSHAKE (2) are replaced, not added to.
        let handshake = (2 << 4) | (2 << 12);
        assert_eq!(
            with_line_control(handshake, true, true),
            (1 << 4) | (1 << 12)
        );
        assert_eq!(
            with_line_control(handshake, false, false) & (DTR_CONTROL_MASK | RTS_CONTROL_MASK),
            0
        );
    }

    /// BMW's K+DCAN and KKL cables are opened with DTR and RTS off
    /// (KLineStream::open_bmw calls set_control_lines(false, false)), and the
    /// baud rate and parity change after that. Those changes must not bring a
    /// line back on: this was requested in review of PR #453, and the test
    /// keeps the requirement. serialport changes only the baud rate, the parity
    /// fields and fParity (bit 1) for them (serialport 4.10.1, src/windows/dcb.rs),
    /// so the control fields written here stay. Checked on the bench only with
    /// the OpenDIAG adapter; a K+DCAN cable has not been tested.
    #[test]
    fn bmw_k_dcan_lines_stay_off_across_baud_and_parity_changes() {
        // Opened with both lines on, then switched off as open_bmw does.
        let open = with_line_control(1, true, true);
        let bmw = with_line_control(open, false, false);
        assert_eq!(bmw & (DTR_CONTROL_MASK | RTS_CONTROL_MASK), 0);
        // A parity change sets fParity (bit 1); a baud change sets BaudRate,
        // which is not in the flag word. Neither touches the control fields.
        let parity_changed = bmw | (1 << 1);
        assert_eq!(parity_changed & (DTR_CONTROL_MASK | RTS_CONTROL_MASK), 0);
    }

    #[test]
    fn usb_ids_come_out_of_the_hardware_id() {
        assert_eq!(
            parse_usb_id(r"USB\VID_1A86&PID_7523\5&2D"),
            (0x1A86, 0x7523)
        );
        assert_eq!(
            parse_usb_id(r"FTDIBUS\VID_0403+PID_6001+A1"),
            (0x0403, 0x6001)
        );
        assert_eq!(parse_usb_id(r"usb\vid_10c4&pid_ea60"), (0x10C4, 0xEA60));
        assert_eq!(parse_usb_id(r"BTHENUM\{00001101-0000}"), (0, 0));
    }

    #[test]
    fn windows_ports_are_guessed_like_before() {
        let ch340 =
            describe_windows_port("COM5", "USB-SERIAL CH340 (COM5)", r"USB\VID_1A86&PID_7523");
        assert_eq!(ch340.chip_guess, "CH340");
        assert!(ch340.likely_adapter);

        let variant = describe_windows_port("COM6", "", r"USB\VID_2303&PID_1234");
        assert!(variant.chip_guess.starts_with("PL2303 ("));
        assert_eq!(variant.description, "COM6");

        let bt = describe_windows_port(
            "COM7",
            "Standard Serial over Bluetooth link (COM7)",
            r"BTHENUM\{00001101-0000-1000-8000-00805F9B34FB}",
        );
        assert!(bt.chip_guess.is_empty());
        assert!(bt.likely_adapter);

        let modem =
            describe_windows_port("COM1", "Kommunikationsanschluss (COM1)", r"ACPI\PNP0501");
        assert!(!modem.likely_adapter);

        let mut list = vec![modem, bt, ch340];
        sort_ports(&mut list);
        let names: Vec<&str> = list.iter().map(|p| p.device.as_str()).collect();
        assert_eq!(names, ["COM5", "COM7", "COM1"]);
    }

    /// The folders of sysfs for one USB device with one interface. `ttyUSB`
    /// drivers put the port in a folder of its own below the interface,
    /// `ttyACM` hangs on the interface itself.
    #[test]
    fn linux_usb_ids_are_found_for_ttyusb_and_ttyacm() {
        let root = std::env::temp_dir().join(format!("caruspex-sysfs-{}", std::process::id()));
        let hub = root.join("usb1");
        let device = hub.join("1-2");
        let interface = device.join("1-2_1.0");
        let port = interface.join("ttyUSB0");
        std::fs::create_dir_all(&port).unwrap();
        let ids = |at: &std::path::Path, vid: &str, pid: &str| {
            std::fs::write(at.join("idVendor"), format!("{vid}\n")).unwrap();
            std::fs::write(at.join("idProduct"), format!("{pid}\n")).unwrap();
        };
        // The hub has ids too, they are not those of the cable.
        ids(&hub, "1d6b", "0002");
        assert_eq!(usb_ids_of(&port), None);
        ids(&device, "1a86", "7523");
        assert_eq!(usb_ids_of(&port), Some((0x1A86, 0x7523)));
        assert_eq!(usb_ids_of(&interface), Some((0x1A86, 0x7523)));
        assert_eq!(usb_ids_of(&root.join("rfcomm0")), None);

        // As the kernel has it: a link in the folder of the tty.
        #[cfg(unix)]
        {
            let tty = root.join("tty-ttyUSB0");
            std::fs::create_dir_all(&tty).unwrap();
            std::os::unix::fs::symlink(&port, tty.join("device")).unwrap();
            assert_eq!(usb_ids_of(&tty.join("device")), Some((0x1A86, 0x7523)));
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn opendiag_console_is_never_a_candidate() {
        let data = describe_windows_port(
            "COM5",
            "OpenDiag",
            r"USB\VID_1209&PID_D1A6&MI_00\6&1F17FA39&0&0000",
        );
        assert_eq!(data.chip_guess, "OpenDIAG (ESP32-S3)");
        assert!(data.likely_adapter);
        assert_eq!((data.vid, data.pid), (OPENDIAG_VID, OPENDIAG_PID));
        let data_if = parse_windows_interface(&data.hardware_id);
        assert_eq!(data_if, Some(0));
        assert!(!is_opendiag_console(data.vid, data.pid, data_if));

        let console = describe_windows_port(
            "COM6",
            "OpenDiag",
            r"USB\VID_1209&PID_D1A6&MI_02\6&2A1B0C&0&0002",
        );
        let console_if = parse_windows_interface(&console.hardware_id);
        assert_eq!(console_if, Some(2));
        assert!(is_opendiag_console(console.vid, console.pid, console_if));
        assert_eq!(console.interface, Some(2));
        assert_eq!(console.chip_guess, "");
        assert!(!console.likely_adapter);
    }

    #[test]
    fn the_opendiag_data_port_is_the_only_one_offered() {
        assert!(!is_opendiag_console(0x1209, 0xD1A6, Some(0)));
        assert!(is_opendiag_console(0x1209, 0xD1A6, Some(2)));
        // An interface the system does not number is treated as the console.
        assert!(is_opendiag_console(0x1209, 0xD1A6, None));
        assert!(!is_opendiag_console(0x1A86, 0x7523, Some(2)));
    }

    #[test]
    fn the_list_the_user_sees_drops_the_console_and_unnumbered_opendiag_ports() {
        let data = describe_windows_port("COM5", "OpenDiag", r"USB\VID_1209&PID_D1A6&MI_00\x");
        let console = describe_windows_port("COM6", "OpenDiag", r"USB\VID_1209&PID_D1A6&MI_02\x");
        let unnumbered = describe_windows_port("COM7", "OpenDiag", r"USB\VID_1209&PID_D1A6");
        let other = describe_windows_port("COM9", "USB-SERIAL CH340", r"USB\VID_1A86&PID_7523");

        let devices: Vec<String> = finish_port_list(vec![other, console, unnumbered, data])
            .into_iter()
            .map(|p| p.device)
            .collect();
        assert_eq!(devices, ["COM5", "COM9"]);
    }

    #[test]
    fn the_sysfs_interface_is_read_as_hex_from_its_own_file() {
        assert_eq!(parse_sysfs_interface("02\n"), Some(2));
        assert_eq!(parse_sysfs_interface("0a"), Some(10));
        assert_eq!(parse_sysfs_interface(""), None);
        assert_eq!(parse_sysfs_interface("zz"), None);
        assert_eq!(
            sysfs_interface_file("ttyACM0"),
            "/sys/class/tty/ttyACM0/device/bInterfaceNumber"
        );
    }

    #[test]
    fn the_opendiag_chip_name_is_the_same_on_every_platform() {
        assert_eq!(chip_guess(0x1209, 0xD1A6), "OpenDIAG (ESP32-S3)");
        assert!(chip_guess(0x2303, 0x1234).starts_with("PL2303 ("));
    }

    #[test]
    fn windows_interface_numbers_come_out_of_the_hardware_id() {
        assert_eq!(
            parse_windows_interface(r"USB\VID_1209&PID_D1A6&MI_02\x"),
            Some(2)
        );
        assert_eq!(
            parse_windows_interface(r"usb\vid_1209&pid_d1a6&mi_0a\x"),
            Some(10)
        );
        assert_eq!(parse_windows_interface(r"USB\VID_1A86&PID_7523\x"), None);
        assert_eq!(parse_windows_interface(r"USB\VID_1209&PID_D1A6&MI_"), None);
    }

    #[test]
    fn a_closed_port_does_nothing() {
        let mut serial = Serial::new();
        assert!(!serial.is_open());
        assert!(!serial.write(b"ATZ\r"));
        assert!(serial.read(1).is_empty());
        assert!(!serial.set_break(true));
        assert!(serial.lost());
        assert!(!serial.change_baud(9600));
    }
}
