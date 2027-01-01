//! CAN sticks with the candleLight firmware (CANable, CANtact, candleLight
//! and relatives) straight over USB, without a driver to install: the
//! firmware tells Windows to use its own WinUSB, macOS needs none. On Linux
//! the kernel has a driver of its own for them and they show up as SocketCAN
//! ("can0"), so they are not listed here.
//!
//! The protocol is known as "gs_usb". Facts from the MIT licensed
//! candleLight firmware (docs/code-sources.md).

use caruspex_i18n::l;
use caruspex_link::timing::now_ms;

use crate::bit_rate::{RateLink, StartError};
use crate::can_bus::{CanFrame, CanLink, VendorChannel, fd_length};

/// The USB side of a stick: control requests to the CAN interface and one
/// bulk pipe in each direction.
pub trait UsbPipe: Send {
    fn control_out(&mut self, request: u8, value: u16, data: &[u8]) -> Result<(), String>;
    fn control_in(&mut self, request: u8, value: u16, length: u16) -> Result<Vec<u8>, String>;
    fn write(&mut self, data: &[u8]) -> bool;
    /// The next transfer within `timeout_ms`, handed to `take`; false if
    /// none came.
    fn read(&mut self, timeout_ms: u64, take: &mut dyn FnMut(&[u8])) -> bool;
    /// Product name and serial number for the log.
    fn name(&self) -> String;
    fn lost(&self) -> bool;
}

const HOST_FORMAT: u8 = 0;
const BITTIMING: u8 = 1;
const MODE: u8 = 2;
const BT_CONST: u8 = 4;
const DATA_BITTIMING: u8 = 10;
const BT_CONST_EXT: u8 = 11;

const FEATURE_LISTEN_ONLY: u32 = 1 << 0;
const FEATURE_FD: u32 = 1 << 8;
const FEATURE_BT_CONST_EXT: u32 = 1 << 10;
const FEATURE_ERROR_REPORTS: u32 = 1 << 12;

const ID_EXTENDED: u32 = 0x8000_0000;
const ID_REMOTE: u32 = 0x4000_0000;
const ID_ERROR: u32 = 0x2000_0000;
/// In the id of an error report: the controller took itself off the bus.
const ERROR_BUS_OFF: u32 = 0x40;
/// In the id of an error report: nobody acknowledged.
const ERROR_NO_ACK: u32 = 0x20;
/// In the second data byte of an error report: many or very many errors.
/// The other bits only say that all is well (again), as right after a start.
const MANY_ERRORS: u8 = 0x3C;

const FLAG_FD: u8 = 1 << 1;
const FLAG_FAST_DATA: u8 = 1 << 2;

/// echo_id of a frame from the bus; any other value is one of ours coming
/// back as "sent".
const FROM_BUS: u32 = 0xFFFF_FFFF;
/// Bytes in front of the data.
const HEAD: usize = 12;
/// The data phase of CAN FD: what cars with CAN FD at the socket use.
const FD_DATA_RATE: u32 = 2_000_000;
/// After a bus off the stick stays off the bus this long: at a wrong bit
/// rate it would otherwise disturb the car over and over.
const REST_MS: u64 = 1000;

/// What the bit timing of a controller may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Limits {
    clock: u32,
    seg1: (u32, u32),
    seg2: (u32, u32),
    jump: u32,
    /// Prescaler: least, most, step.
    prescaler: (u32, u32, u32),
}

impl Limits {
    /// Eight numbers as the stick sends them.
    fn from_words(clock: u32, w: &[u32]) -> Option<Self> {
        let limits = Limits {
            clock,
            seg1: (w[0], w[1]),
            seg2: (w[2], w[3]),
            jump: w[4],
            prescaler: (w[5].max(1), w[6].min(4096), w[7].max(1)),
        };
        let ordered = w[0] <= w[1] && w[2] <= w[3] && w[1] <= 4096 && w[3] <= 4096;
        (clock > 0 && ordered && w[4] > 0).then_some(limits)
    }

    /// The five numbers for a bit rate: propagation segment, phase 1, phase
    /// 2, jump width, prescaler. `None` if the clock does not give the rate
    /// to within 0.2 percent; CAN takes little more than that.
    fn timing(&self, bitrate: u32) -> Option<[u32; 5]> {
        // Where in the bit it is read, in thousandths: 80 percent as ISO
        // 15765-4 has it, a little earlier at high rates.
        let wanted = if bitrate >= 1_000_000 { 750 } else { 800 };
        let mut best: Option<((u64, u32, u32), [u32; 5])> = None;
        let (least, most, step) = self.prescaler;
        for prescaler in (least..=most).step_by(step as usize) {
            let per_quantum = u64::from(prescaler) * u64::from(bitrate);
            if per_quantum == 0 {
                return None;
            }
            let clock = u64::from(self.clock);
            let quanta = ((clock + per_quantum / 2) / per_quantum) as u32;
            if quanta < 1 + self.seg1.0 + self.seg2.0 {
                break; // only fewer from here on
            }
            if quanta > 1 + self.seg1.1 + self.seg2.1 {
                continue;
            }
            let real = per_quantum * u64::from(quanta);
            let off = clock.abs_diff(real) * 100_000 / real;
            if off > 200 {
                continue;
            }
            let seg2 = (quanta * (1000 - wanted) + 500) / 1000;
            let seg2 = seg2
                .clamp(self.seg2.0, self.seg2.1)
                .max((quanta - 1).saturating_sub(self.seg1.1));
            let seg1 = quanta - 1 - seg2;
            if seg1 < self.seg1.0 || seg2 > self.seg2.1 {
                continue;
            }
            let point = (1 + seg1) * 1000 / quanta;
            // Exact first, then the reading point, then the finest steps.
            let rank = (off, point.abs_diff(wanted), prescaler);
            if best.is_none_or(|(b, _)| rank < b) {
                let before = seg1 / 2;
                let jump = (seg2 / 2).clamp(1, self.jump);
                best = Some((rank, [before, seg1 - before, seg2, jump, prescaler]));
            }
        }
        best.map(|(_, timing)| timing)
    }
}

/// One stick with the candleLight firmware, its first channel.
pub struct GsUsbLink {
    usb: Box<dyn UsbPipe>,
    features: u32,
    limits: Limits,
    data_limits: Option<Limits>,
    fd: bool,
    /// Flags of the running mode; `None` while the channel is off.
    running: Option<u32>,
    /// Took itself off the bus; not before this time again.
    rest_until: Option<u64>,
    errors: bool,
}

fn bytes_of(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn words_of(bytes: &[u8]) -> Vec<u32> {
    let (words, _) = bytes.as_chunks::<4>();
    words.iter().map(|w| u32::from_le_bytes(*w)).collect()
}

impl GsUsbLink {
    /// Asks the stick what it can do. `fd`: use CAN FD.
    pub fn new(mut usb: Box<dyn UsbPipe>, fd: bool) -> Result<Self, String> {
        let strange = || -> String {
            l(
                "Der CAN-Stick antwortet nicht wie ein candleLight-Gerät. Hilft Abziehen und neu Einstecken nicht, ist eine andere Firmware darauf.",
                "The CAN stick does not answer like a candleLight device. If unplugging it and plugging it in again does not help, it has another firmware.",
            )
            .into()
        };
        // Numbers with the low byte first from here on.
        usb.control_out(HOST_FORMAT, 1, &0x0000_BEEFu32.to_le_bytes())?;
        let w = words_of(&usb.control_in(BT_CONST, 0, 40)?);
        if w.len() < 10 {
            return Err(strange());
        }
        let limits = Limits::from_words(w[1], &w[2..10]).ok_or_else(strange)?;
        let features = w[0];
        let mut data_limits = None;
        if fd {
            if features & FEATURE_FD != 0 && features & FEATURE_BT_CONST_EXT != 0 {
                let w = words_of(&usb.control_in(BT_CONST_EXT, 0, 72)?);
                if w.len() >= 18 {
                    data_limits = Limits::from_words(w[1], &w[10..18]);
                }
            }
            if data_limits.is_none() {
                return Err(l(
                    "Dieser CAN-Stick kann kein CAN FD.",
                    "This CAN stick has no CAN FD.",
                )
                .into());
            }
        }
        Ok(GsUsbLink {
            usb,
            features,
            limits,
            data_limits,
            fd,
            running: None,
            rest_until: None,
            errors: false,
        })
    }

    fn mode(&mut self, on: bool, flags: u32) -> Result<(), String> {
        self.usb
            .control_out(MODE, 0, &bytes_of(&[u32::from(on), flags]))
    }

    fn stop(&mut self) -> Result<(), String> {
        self.running = None;
        self.mode(false, 0)
    }

    /// A frame of the bus out of one USB transfer; reports of the
    /// controller are noted on the way.
    fn take(&mut self, b: &[u8]) -> Option<CanFrame> {
        if b.len() < HEAD {
            return None;
        }
        let word = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let (echo, id, code, flags) = (word(0), word(4), b[8], b[10]);
        if echo != FROM_BUS {
            return None;
        }
        if id & ID_ERROR != 0 {
            let byte = |i: usize| b.get(HEAD + i).copied().unwrap_or(0);
            // Bytes 2 and 3: what was wrong with a frame, and where.
            self.errors |= id & (ERROR_BUS_OFF | ERROR_NO_ACK) != 0
                || byte(1) & MANY_ERRORS != 0
                || byte(2) != 0
                || byte(3) != 0;
            if id & ERROR_BUS_OFF != 0 {
                let _ = self.stop();
                self.rest_until = Some(now_ms() + REST_MS);
            }
            return None;
        }
        if id & ID_REMOTE != 0 {
            return None; // a question without data, nothing in a car uses it
        }
        let length = if flags & FLAG_FD != 0 {
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64][usize::from(code & 0x0F)]
        } else {
            usize::from(code).min(8)
        };
        let extended = id & ID_EXTENDED != 0;
        Some(CanFrame {
            id: id & if extended { 0x1FFF_FFFF } else { 0x7FF },
            extended,
            data: b.get(HEAD..HEAD + length)?.to_vec(),
        })
    }
}

impl RateLink for GsUsbLink {
    fn start(&mut self, bitrate: u32, listen_only: bool) -> Result<(), StartError> {
        if listen_only && self.features & FEATURE_LISTEN_ONLY == 0 {
            return Err(StartError::NoListening);
        }
        let unknown = || {
            StartError::BitRate(
                l(
                    "Diese Bitrate kann der CAN-Stick nicht.",
                    "The CAN stick does not have this bit rate.",
                )
                .into(),
            )
        };
        let timing = self.limits.timing(bitrate).ok_or_else(unknown)?;
        self.stop().map_err(StartError::Failed)?;
        // What is still under way is of the old bit rate.
        while self.usb.read(0, &mut |_| {}) {}
        self.usb
            .control_out(BITTIMING, 0, &bytes_of(&timing))
            .map_err(StartError::Failed)?;
        let mut flags = self.features & FEATURE_ERROR_REPORTS;
        if listen_only {
            flags |= FEATURE_LISTEN_ONLY;
        }
        if let Some(limits) = self.data_limits {
            let timing = limits.timing(FD_DATA_RATE).ok_or_else(unknown)?;
            self.usb
                .control_out(DATA_BITTIMING, 0, &bytes_of(&timing))
                .map_err(StartError::Failed)?;
            flags |= FEATURE_FD;
        }
        self.mode(true, flags).map_err(StartError::Failed)?;
        self.running = Some(flags);
        self.rest_until = None;
        self.errors = false;
        Ok(())
    }

    fn bus_errors(&mut self) -> Option<bool> {
        let seen = std::mem::take(&mut self.errors);
        // Without error reports only the change to "many errors" is told, so
        // no error seen means nothing.
        (seen || self.features & FEATURE_ERROR_REPORTS != 0).then_some(seen)
    }
}

impl CanLink for GsUsbLink {
    fn send(&mut self, frame: &CanFrame) -> bool {
        if let Some(until) = self.rest_until {
            // The timing is still set, only the channel is off.
            if now_ms() < until {
                return false;
            }
            let flags = (self.features & FEATURE_ERROR_REPORTS)
                | if self.data_limits.is_some() {
                    FEATURE_FD
                } else {
                    0
                };
            if self.mode(true, flags).is_err() {
                return false;
            }
            self.running = Some(flags);
            self.rest_until = None;
        }
        // Listening only is a promise, whatever is asked for.
        if self.running.is_none_or(|f| f & FEATURE_LISTEN_ONLY != 0) {
            return false;
        }
        if frame.data.len() > if self.fd { 64 } else { 8 } {
            return false;
        }
        let length = fd_length(frame.data.len());
        let code = match length {
            0..=8 => length as u8,
            12 => 9,
            16 => 10,
            20 => 11,
            24 => 12,
            32 => 13,
            48 => 14,
            _ => 15,
        };
        let id = frame.id | if frame.extended { ID_EXTENDED } else { 0 };
        let flags = if self.fd { FLAG_FD | FLAG_FAST_DATA } else { 0 };
        let mut out = [0u8; HEAD + 64];
        out[4..8].copy_from_slice(&id.to_le_bytes());
        out[8] = code;
        out[10] = flags;
        out[HEAD..HEAD + frame.data.len()].copy_from_slice(&frame.data);
        let size = HEAD + if self.fd { 64 } else { 8 };
        self.usb.write(&out[..size])
    }

    fn receive(&mut self, timeout_ms: u64) -> Option<CanFrame> {
        let deadline = now_ms() + timeout_ms;
        loop {
            let mut b = [0u8; HEAD + 64 + 4];
            let mut size = 0;
            let left = deadline.saturating_sub(now_ms());
            let came = self.usb.read(left, &mut |t| {
                size = t.len().min(b.len());
                b[..size].copy_from_slice(&t[..size]);
            });
            if came {
                if let Some(frame) = self.take(&b[..size]) {
                    return Some(frame);
                }
            } else if now_ms() >= deadline {
                return None;
            } else {
                // Nothing though there was time left: unplugged. The caller
                // waits its time, so it does not spin.
                std::thread::sleep(std::time::Duration::from_millis(left.min(50)));
            }
        }
    }

    fn name(&self) -> String {
        let fd = if self.fd { ", CAN FD" } else { "" };
        format!("{}{fd}", self.usb.name())
    }

    fn fd(&self) -> bool {
        self.fd
    }

    fn lost(&mut self) -> bool {
        self.usb.lost()
    }
}

impl Drop for GsUsbLink {
    fn drop(&mut self) {
        if self.running.is_some() {
            let _ = self.stop();
        }
    }
}

/// The sticks that are plugged in, for the interface list.
pub fn channels() -> Vec<VendorChannel> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        usb::channels()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Vec::new()
    }
}

/// Opens the stick with this serial number (empty: the first one).
pub fn open(serial: &str, fd: bool) -> Result<GsUsbLink, String> {
    caruspex_link::hardware_guard::reject_real_hardware()?;
    #[cfg(any(windows, target_os = "macos"))]
    {
        GsUsbLink::new(Box::new(usb::open(serial)?), fd)
    }
    // Phones do not list these sticks, so only Linux gets here.
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (serial, fd);
        Err(l(
            "Unter Linux hat der Kernel einen eigenen Treiber für candleLight-Sticks: Sie erscheinen als SocketCAN-Schnittstelle (can0).",
            "On Linux the kernel has its own driver for candleLight sticks: they show up as a SocketCAN interface (can0).",
        )
        .into())
    }
}

#[cfg(any(windows, target_os = "macos"))]
mod usb {
    use std::time::Duration;

    use caruspex_i18n::l;
    use nusb::transfer::{
        Buffer, Bulk, ControlIn, ControlOut, ControlType, In, Out, Recipient, TransferError,
    };
    use nusb::{DeviceInfo, Endpoint, ErrorKind, Interface, MaybeFuture};

    use super::UsbPipe;
    use crate::can_bus::VendorChannel;

    /// The number of the candleLight project (OpenMoko), which CANable,
    /// CANtact and the others use as well.
    const IDS: [(u16, u16); 1] = [(0x1D50, 0x606F)];
    const CONTROL_TIME: Duration = Duration::from_millis(500);
    const WRITE_TIME: Duration = Duration::from_millis(500);
    /// Transfers waiting for frames: a busy bus sends about 4 a millisecond,
    /// each frame is a transfer of its own.
    const WAITING: usize = 32;
    /// This many failed transfers in a row: nobody there any more.
    const FAILURES: u32 = 16;

    fn sticks() -> Vec<DeviceInfo> {
        let Ok(list) = nusb::list_devices().wait() else {
            return Vec::new();
        };
        list.filter(|d| IDS.contains(&(d.vendor_id(), d.product_id())))
            .collect()
    }

    fn label(d: &DeviceInfo) -> String {
        d.product_string()
            .filter(|p| !p.is_empty())
            .unwrap_or("candleLight")
            .to_string()
    }

    pub(crate) fn channels() -> Vec<VendorChannel> {
        let sticks = sticks();
        let several = sticks.len() > 1;
        let channel = |d: &DeviceInfo| {
            let serial = d.serial_number().unwrap_or("");
            let mut name = format!("CANable / candleLight · {}", label(d));
            if several && !serial.is_empty() {
                name += &format!(" ({serial})");
            }
            VendorChannel {
                label: name,
                spec: format!("gsusb:{serial}"),
            }
        };
        sticks.iter().map(channel).collect()
    }

    pub(crate) struct NusbPipe {
        interface: Interface,
        number: u16,
        input: Endpoint<Bulk, In>,
        output: Endpoint<Bulk, Out>,
        /// The buffer for sending, used again and again.
        spare: Option<Buffer>,
        failures: u32,
        gone: bool,
        name: String,
    }

    fn reason(error: &nusb::Error) -> String {
        match error.kind() {
            ErrorKind::Busy | ErrorKind::PermissionDenied => l(
                "Der CAN-Stick ist von einem anderen Programm belegt. Bitte dort trennen und noch einmal verbinden.",
                "Another program is using the CAN stick. Please disconnect it there and connect again.",
            )
            .into(),
            ErrorKind::Unsupported => l(
                "Windows benutzt für diesen CAN-Stick einen anderen Treiber als WinUSB. Im Geräte-Manager das Gerät deinstallieren (mit Treiber) und neu einstecken.",
                "Windows uses another driver than WinUSB for this CAN stick. Uninstall the device in the Device Manager (with its driver) and plug it in again.",
            )
            .into(),
            _ => format!(
                "{}{error}",
                l(
                    "Der CAN-Stick lässt sich nicht öffnen: ",
                    "The CAN stick cannot be opened: "
                )
            ),
        }
    }

    pub(crate) fn open(serial: &str) -> Result<NusbPipe, String> {
        let found = sticks()
            .into_iter()
            .find(|d| serial.is_empty() || d.serial_number() == Some(serial));
        let Some(info) = found else {
            return Err(l(
                "Kein CAN-Stick mit candleLight-Firmware (CANable, CANtact) am USB gefunden.",
                "No CAN stick with the candleLight firmware (CANable, CANtact) found on USB.",
            )
            .into());
        };
        let device = info.open().wait().map_err(|e| reason(&e))?;
        let interface = device.claim_interface(0).wait().map_err(|e| reason(&e))?;
        let (mut into, mut out) = (None, None);
        if let Some(d) = interface.descriptor() {
            for e in d.endpoints() {
                if e.address() & 0x80 != 0 {
                    into.get_or_insert(e.address());
                } else {
                    out.get_or_insert(e.address());
                }
            }
        }
        let mut input = interface
            .endpoint::<Bulk, In>(into.unwrap_or(0x81))
            .map_err(|e| reason(&e))?;
        let output = interface
            .endpoint::<Bulk, Out>(out.unwrap_or(0x02))
            .map_err(|e| reason(&e))?;
        // Room for the longest frame, in whole packets.
        let size = 128usize.next_multiple_of(input.max_packet_size().max(1));
        for _ in 0..WAITING {
            input.submit(Buffer::new(size));
        }
        Ok(NusbPipe {
            number: u16::from(interface.interface_number()),
            interface,
            input,
            output,
            spare: None,
            failures: 0,
            gone: false,
            name: label(&info),
        })
    }

    impl NusbPipe {
        fn failed(&mut self, error: TransferError) -> String {
            if error == TransferError::Disconnected {
                self.gone = true;
            }
            format!(
                "{}{error}",
                l(
                    "Der CAN-Stick nimmt den Befehl nicht an: ",
                    "The CAN stick does not take the command: "
                )
            )
        }
    }

    impl UsbPipe for NusbPipe {
        fn control_out(&mut self, request: u8, value: u16, data: &[u8]) -> Result<(), String> {
            let out = ControlOut {
                control_type: ControlType::Vendor,
                recipient: Recipient::Interface,
                request,
                value,
                index: self.number,
                data,
            };
            let done = self.interface.control_out(out, CONTROL_TIME).wait();
            done.map_err(|e| self.failed(e))
        }

        fn control_in(&mut self, request: u8, value: u16, length: u16) -> Result<Vec<u8>, String> {
            let question = ControlIn {
                control_type: ControlType::Vendor,
                recipient: Recipient::Interface,
                request,
                value,
                index: self.number,
                length,
            };
            let done = self.interface.control_in(question, CONTROL_TIME).wait();
            done.map_err(|e| self.failed(e))
        }

        fn write(&mut self, data: &[u8]) -> bool {
            if self.gone {
                return false;
            }
            let mut buffer = self.spare.take().unwrap_or_else(|| Buffer::new(128));
            buffer.clear();
            buffer.extend_from_slice(data);
            let done = self.output.transfer_blocking(buffer, WRITE_TIME);
            if done.status == Err(TransferError::Disconnected) {
                self.gone = true;
            }
            self.spare = Some(done.buffer);
            done.status.is_ok()
        }

        fn read(&mut self, timeout_ms: u64, take: &mut dyn FnMut(&[u8])) -> bool {
            if self.gone || self.input.pending() == 0 {
                return false;
            }
            let wait = Duration::from_millis(timeout_ms);
            let Some(done) = self.input.wait_next_complete(wait) else {
                return false;
            };
            match done.status {
                Ok(()) => {
                    self.failures = 0;
                    take(&done.buffer);
                }
                Err(TransferError::Disconnected) => self.gone = true,
                Err(_) => {
                    self.failures += 1;
                    self.gone = self.failures >= FAILURES;
                }
            }
            if self.gone {
                return false;
            }
            self.input.submit(done.buffer);
            true
        }

        fn name(&self) -> String {
            self.name.clone()
        }

        fn lost(&self) -> bool {
            self.gone
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The limits of the STM32F0 in a CANable: 48 MHz.
    const CANABLE: Limits = Limits {
        clock: 48_000_000,
        seg1: (1, 16),
        seg2: (1, 8),
        jump: 4,
        prescaler: (1, 1024, 1),
    };

    #[test]
    fn bit_timings_hit_the_rate_and_the_reading_point() {
        for rate in [
            1_000_000, 500_000, 250_000, 125_000, 100_000, 83_333, 33_333,
        ] {
            let [before, phase1, phase2, jump, prescaler] = CANABLE.timing(rate).unwrap();
            let quanta = 1 + before + phase1 + phase2;
            let real = 48_000_000.0 / f64::from(prescaler * quanta);
            assert!((real / f64::from(rate) - 1.0).abs() < 0.002, "{rate}");
            let point = f64::from(1 + before + phase1) / f64::from(quanta);
            assert!((0.72..=0.84).contains(&point), "{rate}: {point}");
            assert!((1..=4).contains(&jump));
            assert!((1..=16).contains(&(before + phase1)) && (1..=8).contains(&phase2));
        }
        // 48 MHz does not divide into this.
        assert_eq!(CANABLE.timing(1_900_000), None);
        assert_eq!(CANABLE.timing(0), None);
        // Nonsense from a stick is refused, not used.
        assert_eq!(Limits::from_words(0, &[1, 16, 1, 8, 4, 1, 1024, 1]), None);
        assert_eq!(Limits::from_words(1, &[9, 1, 1, 8, 4, 1, 1024, 1]), None);
    }
}
