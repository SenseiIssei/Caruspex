//! `caruspex_cli mcp`: the MCP server of `caruspex-mcp` on the standard
//! input and output, with the adapters of this computer.

use std::io::BufReader;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::path::PathBuf;

use caruspex_link::elm327::PROTOCOL_ORDER_KLINE_FIRST;
use caruspex_link::{TcpTransport, Transport, enumerate_ports};
use caruspex_mcp::{Adapter, Config, Hardware, Opened, serve};
use caruspex_net::{
    can_vendor_channels, j2534_devices, open_can_interface, open_network_car, socket_can_interfaces,
};

use crate::args::USAGE;
use crate::out::{say, say_err};
use crate::{find_baud, open_serial};

/// The options, or `None` for the usage text. What the server may do is only
/// ever decided here, never by the AI.
fn parse(arguments: &[String]) -> Result<Option<Config>, String> {
    let mut config = Config::default();
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let mut folder = || {
            rest.next()
                .filter(|text| !text.is_empty() && !text.starts_with("--"))
                .map(PathBuf::from)
                .ok_or(format!("{argument} needs a folder"))
        };
        match argument.as_str() {
            "--full-ids" => config.full_ids = true,
            "--no-can" => config.no_can = true,
            "--allow-clear" => {
                let folder = folder()?;
                // Said now, and not when the codes are about to be cleared.
                std::fs::create_dir_all(&folder)
                    .map_err(|e| format!("Cannot use the folder {}: {e}", folder.display()))?;
                config.clear_dir = Some(folder);
            }
            "--allow-recordings" => {
                let folder = folder()?;
                if !folder.exists() {
                    return Err(format!("There is no {}", folder.display()));
                }
                config.recordings.push(folder);
            }
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("Unknown option for mcp: {argument}")),
        }
    }
    Ok(Some(config))
}

/// Until the AI program closes the input. The standard output carries the
/// protocol and nothing else, so complaints go to the standard error.
pub fn run(arguments: &[String]) -> i32 {
    let config = match parse(arguments) {
        Ok(Some(config)) => config,
        Ok(None) => {
            say(USAGE);
            return 0;
        }
        Err(error) => {
            say_err(&format!("{error}\n"));
            return 1;
        }
    };
    serve(
        &mut BufReader::new(std::io::stdin()),
        Box::new(std::io::stdout()),
        config,
        Box::new(Computer),
    );
    0
}

struct Computer;

const SERIAL: &str = "serial:";
const SLCAN: &str = "slcan:";
const WIFI: &str = "wifi:";
const J2534: &str = "j2534:";
const CAN: &str = "can:";
const NETWORK: &str = "network";

impl Hardware for Computer {
    fn adapters(&mut self) -> Vec<Adapter> {
        let row = |id: String, name: String, likely: bool| Adapter { id, name, likely };
        let mut list: Vec<Adapter> = enumerate_ports()
            .into_iter()
            .map(|p| {
                let name = if p.chip_guess.is_empty() || p.description.contains(&p.chip_guess) {
                    p.description
                } else {
                    format!("{}, {}", p.description, p.chip_guess)
                };
                row(format!("{SERIAL}{}", p.device), name, p.likely_adapter)
            })
            .collect();
        for d in j2534_devices().into_iter().filter(|d| d.usable) {
            let name = format!("{}, driver installed", d.name);
            list.push(row(format!("{J2534}{}", d.name), name, false));
        }
        for c in can_vendor_channels() {
            list.push(row(format!("{CAN}{}", c.spec), c.label, false));
        }
        for name in socket_can_interfaces() {
            let id = format!("{CAN}socketcan:{name}");
            list.push(row(id, format!("SocketCAN {name}"), false));
        }
        list.push(row(
            NETWORK.into(),
            "A car on the network cable (BMW ENET or DoIP), searched when connecting".into(),
            false,
        ));
        list
    }

    fn open(&mut self, id: &str, no_can: bool) -> Result<Opened, String> {
        let over_can = [SLCAN, J2534, CAN].iter().any(|kind| id.starts_with(kind)) || id == NETWORK;
        if over_can && no_can {
            return Err("This way leads over CAN, which is switched off for this car.".into());
        }
        let opened = |transport: Box<dyn Transport>, order: &str| Opened {
            transport,
            protocol_order: order.into(),
            network_vin: String::new(),
        };
        // The order is what the other commands use: behind a CAN interface
        // only CAN, behind ENET and DoIP always 11 bit and 500 kbit/s.
        let can =
            |spec: &str| open_can_interface(spec, &open_serial).map(|t| opened(Box::new(t), "67"));
        if let Some(address) = id.strip_prefix(WIFI) {
            let address = wifi_address(address)?;
            let mut t = TcpTransport::new();
            t.open(&address.ip().to_string(), address.port())?;
            return Ok(opened(Box::new(t), PROTOCOL_ORDER_KLINE_FIRST));
        }
        if id == NETWORK {
            let car = open_network_car("auto")?;
            return Ok(Opened {
                network_vin: car.vin,
                ..opened(Box::new(car.transport), "6")
            });
        }
        // Everything else has to be there. A driver is a library that gets
        // loaded, so no path from outside comes near this.
        let unknown = || format!("There is no adapter {id} on this computer. Call list_adapters.");
        if let Some(name) = id.strip_prefix(J2534) {
            let device = j2534_devices()
                .into_iter()
                .find(|d| d.usable && d.name == name)
                .ok_or_else(unknown)?;
            return can(&format!("{J2534}{}", device.library));
        }
        if let Some(spec) = id.strip_prefix(CAN) {
            let known = can_vendor_channels().iter().any(|c| c.spec == spec)
                || spec
                    .strip_prefix("socketcan:")
                    .is_some_and(|name| socket_can_interfaces().iter().any(|n| n == name));
            return if known { can(spec) } else { Err(unknown()) };
        }
        let port = id
            .strip_prefix(SERIAL)
            .or_else(|| id.strip_prefix(SLCAN))
            .filter(|port| enumerate_ports().iter().any(|p| p.device == *port))
            .ok_or_else(unknown)?;
        if id.starts_with(SLCAN) {
            return can(id);
        }
        let baud = find_baud(port).unwrap_or(38400);
        open_serial(port, baud.unsigned_abs()).map(|t| opened(t, PROTOCOL_ORDER_KLINE_FIRST))
    }
}

/// "192.168.0.10" or "192.168.0.10:35000". Only an address on the own
/// network: the AI must not be able to reach out to the internet with this.
fn wifi_address(text: &str) -> Result<SocketAddrV4, String> {
    let address = text
        .parse::<SocketAddrV4>()
        .or_else(|_| {
            text.parse::<Ipv4Addr>()
                .map(|ip| SocketAddrV4::new(ip, 35000))
        })
        .map_err(|_| "A Wi-Fi adapter is given as wifi:192.168.0.10:35000.".to_string())?;
    let ip = address.ip();
    if ip.is_private() || ip.is_loopback() || ip.is_link_local() {
        Ok(address)
    } else {
        Err("Only addresses on the own network can be opened.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(list: &[&str]) -> Result<Option<Config>, String> {
        parse(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn nothing_is_released_by_default() {
        let c = config(&[]).unwrap().unwrap();
        assert!(!c.full_ids && !c.no_can && c.clear_dir.is_none() && c.recordings.is_empty());
        let c = config(&["--full-ids", "--no-can"]).unwrap().unwrap();
        assert!(c.full_ids && c.no_can);
        assert!(config(&["--help"]).unwrap().is_none());
    }

    #[test]
    fn a_wrong_option_is_said() {
        for bad in [
            &["--allow-clear"][..],
            &["--allow-clear", "--full-ids"],
            &["--allow-recordings", "no/such/folder"],
            &["--demo"],
            &["clear"],
        ] {
            assert!(config(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn wifi_stays_on_the_own_network() {
        assert_eq!(wifi_address("192.168.0.10").unwrap().port(), 35000);
        assert_eq!(wifi_address("127.0.0.1:35001").unwrap().port(), 35001);
        for bad in ["8.8.8.8:35000", "example.com:35000", "", "192.168.0.10:x"] {
            assert!(wifi_address(bad).is_err(), "{bad}");
        }
    }

    /// Only what the search finds is opened, a path to a driver never.
    #[test]
    fn unknown_adapters_and_can_without_can_are_refused() {
        for id in [
            "",
            "serial:/no/such/port",
            "j2534:C:\\evil.dll",
            "can:j2534:C:\\evil.dll",
            "can:socketcan:nothing0",
            "slcan:nothing",
        ] {
            let error = Computer.open(id, false).err().unwrap();
            assert!(error.contains("no adapter"), "{id}: {error}");
        }
        for id in ["network", "slcan:COM3", "can:pcan:USB1"] {
            let error = Computer.open(id, true).err().unwrap();
            assert!(error.contains("CAN"), "{id}: {error}");
        }
    }
}
