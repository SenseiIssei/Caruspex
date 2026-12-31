//! Network and raw CAN: BMW ENET (HSFZ), DoIP, SLCAN, GVRET, candleLight
//! (gs_usb), SocketCAN, J2534,
//! VAG TP 2.0 (also through an ELM327, [`ElmCanLink`]) and SAE J1939 on the
//! raw CAN interfaces.
//!
//! Every way to the car in this crate ends in something that answers like an
//! ELM327 ([`enet::EnetElm`], [`can_bus::CanElm`], [`kline_elm::KlineElm`]), so the rest of Caruspex
//! works through it unchanged.

// The FFI modules (SocketCAN, PCAN-Basic and Kvaser CANlib) allow unsafe
// for themselves; nothing else may use it. The J2534 calls are in
// caruspex-j2534.
#![deny(unsafe_code)]

pub mod bit_rate;
pub mod can_bus;
pub mod can_signals;
pub mod elm_can;
mod elm_front;
pub mod enet;
pub mod gs_usb;
pub mod gvret;
pub mod j1939_can;
#[cfg(windows)]
mod j2534;
pub mod kline_elm;
#[cfg(target_os = "linux")]
mod socketcan;
pub mod stn_bmw;
pub mod stn_kline;
mod text;
pub mod tp20;
#[cfg(windows)]
mod vendor_can;

pub use can_bus::{
    CanElm, CanFrame, CanLink, CanVendor, J2534Device, KLineKind, SerialOpener, SharedCanLink,
    SlcanLink, VendorChannel, can_vendor_channels, find_can_stick, j2534_devices, listens_first,
    open_can_interface, open_j2534, open_j2534_fd, open_j2534_kline, open_truck_interface,
    open_vendor_can, probe_slcan, set_j2534_bridge, socket_can_interfaces, try_can_interface,
    vendor_channels_in,
};
pub use can_signals::{
    CanCondition, CanSignal, decode_can_signal, parse_can_signal, parse_can_signals,
    parse_monitor_request,
};
pub use elm_can::ElmCanLink;
pub use enet::{
    DiagAnswer, DiagLink, DoipSession, EnetElm, Flavor, HsfzSession, NetStream, NetworkCar,
    discover_doip, discover_doip_at, discover_enet, discover_enet_at, open_enet, open_network_car,
};
pub use j1939_can::J1939Can;
pub use kline_elm::KlineElm;
pub use stn_bmw::StnBmwLine;
pub use stn_kline::StnKLine;
pub use tp20::Tp20;
