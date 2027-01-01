//! Ways to the adapter (serial, TCP, Bluetooth LE, classic Bluetooth) and
//! the ELM327 driver.
//!
//! The two traits here are shared by every crate that talks to a car:
//! [`Transport`] carries the text dialogue with an ELM327 (or anything that
//! emulates one, like the ENET and CAN front ends and the demo car), and
//! [`ByteStream`] carries single bytes on a K-line for KWP1281 and KWP2000.
//!
//! No `unsafe` except in [`bt_classic`], which talks to the system's
//! Bluetooth sockets, in `accessory`, its counterpart on an iPhone, and one
//! call in [`socket_read`].
#![deny(unsafe_code)]

#[cfg(all(target_os = "ios", feature = "bt-classic"))]
pub mod accessory;
pub mod adapter_probe;
#[cfg(feature = "ble")]
pub mod ble;
pub mod ble_gatt;
pub mod ble_profile;
pub mod bluetooth;
#[cfg(feature = "bt-classic")]
pub mod bt_classic;
pub mod elm327;
pub mod guard;
pub mod hardware_guard;
pub mod introduction;
pub mod kkl_cable;
pub mod kline_port;
pub mod kline_stream;
pub mod kline_timed;
#[cfg(target_os = "ios")]
mod no_serial;
pub mod serial;
pub mod socket_read;
pub mod tcp;
pub mod timing;
pub mod transport;
pub mod wifi_known;
pub mod writes;

pub use adapter_probe::{AdapterReport, BilingualText, CommandCheck, probe_adapter};
pub use elm327::{
    AdaptiveTiming, ConnectTrace, Elm327, ElmMessage, ElmResult, ElmStatus, Groups, HandSwitch,
    HeaderFormat, QUIET_UNITS, SECOND_PAIR_RATES, StnBus, decode_messages, header_format_for,
    hex_to_bytes, protocol_name, reply_lines, split_batch_answer, split_messages, stn_buses,
};
pub use kkl_cable::{CableFacts, ChipFamily};
pub use kline_port::{BreakReport, BreakStep, KLinePort};
pub use kline_stream::KLineStream;
pub use kline_timed::{RawKLine, SerialLine, TimedKLine, WakeStrategy, WakeTrace, WakeVerdict};
pub use serial::{PortInfo, Serial, SerialTransport, enumerate_ports};
pub use tcp::TcpTransport;
pub use transport::{
    BusFrame, ByteStream, FrameLink, IsoTpBatch, IsoTpRequest, LineParity, LogFn, MessageLink,
    ObdSource, Transport,
};
