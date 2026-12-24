//! `caruspex_cli mcp`: the MCP server of `caruspex-mcp` on the standard
//! input and output, with the adapters of this computer.

use std::io::BufReader;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::path::PathBuf;

use caruspex_link::elm327::PROTOCOL_ORDER_KLINE_FIRST;
use caruspex_link::{TcpTransport, Transport, enumerate_ports};
use caruspex_mcp::{Adapter, Config, Hardware, Opened, serve};
use caruspex_net::{
    VendorChannel, can_vendor_channels, j2534_devices, open_can_interface, open_network_car,
    socket_can_interfaces,
};

use crate::args::USAGE;
use crate::out::{say, say_err};
use crate::{find_baud, open_serial};

/// Where nearly every Wi-Fi adapter answers. Without `--wifi` this is the
/// only address: with a free choice an AI could feel its way through the
/// network and send bytes to devices that are no adapters.
const USUAL_WIFI: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(192, 168, 0, 10), WIFI_PORT);
const WIFI_PORT: u16 = 35000;

/// The options, or `None` for the usage text. What the server may do is only
/// ever decided here, never by the AI.
fn parse(arguments: &[String]) -> Result<Option<(Config, Computer)>, String> {
    let mut config = Config::default();
    let mut wifi = Vec::new();
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let mut value = |what: &str| {
            rest.next()
                .filter(|text| !text.is_empty() && !text.starts_with("--"))
                .ok_or(format!("{argument} needs {what}"))
        };
        match argument.as_str() {
            "--full-ids" => config.full_ids = true,
            "--no-can" => config.no_can = true,
            "--allow-clear" => {
                let folder = PathBuf::from(value("a folder")?);
                // Said now, and not when the codes are about to be cleared.
                std::fs::create_dir_all(&folder)
                    .map_err(|e| format!("Cannot use the folder {}: {e}", folder.display()))?;
                config.clear_dir = Some(folder);
            }
            "--allow-recordings" => {
                let folder = PathBuf::from(value("a folder")?);
                if !folder.exists() {
                    return Err(format!("There is no {}", folder.display()));
                }
                config.recordings.push(folder);
            }
            "--wifi" => {
                let address = wifi_address(value("an address")?)?;
                if !wifi.contains(&address) {
                    wifi.push(address);
                }
            }
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("Unknown option for mcp: {argument}")),
        }
    }
    if wifi.is_empty() {
        wifi.push(USUAL_WIFI);
    }
    Ok(Some((
        config,
        Computer {
            wifi,
            sticks: Vec::new(),
        },
    )))
}

/// Until the AI program closes the input. The standard output carries the
/// protocol and nothing else, so complaints go to the standard error.
pub fn run(arguments: &[String]) -> i32 {
    let (config, computer) = match parse(arguments) {
        Ok(Some(start)) => start,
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
        Box::new(computer),
    );
    0
}

struct Computer {
    /// The Wi-Fi adapters that may be opened.
    wifi: Vec<SocketAddrV4>,
    /// The candleLight sticks seen so far, as [`open_can_interface`] wants
    /// them. That text holds the serial number, which is not for the AI, so
    /// it gets the place in this list, and that never changes.
    sticks: Vec<String>,
}

impl Computer {
    /// The id for the AI, the name without a serial number, and the text to
    /// open it with.
    fn channel(&mut self, c: VendorChannel) -> (String, String, String) {
        let Some(serial) = c.spec.strip_prefix(GSUSB) else {
            return (format!("{CAN}{}", c.spec), c.label, c.spec);
        };
        let name = match serial {
            "" => c.label,
            _ => c.label.replace(&format!(" ({serial})"), ""),
        };
        let known = self.sticks.iter().position(|s| *s == c.spec);
        let at = known.unwrap_or_else(|| {
            self.sticks.push(c.spec.clone());
            self.sticks.len() - 1
        });
        (format!("{CAN}{GSUSB}{}", at + 1), name, c.spec)
    }
}

const SERIAL: &str = "serial:";
const SLCAN: &str = "slcan:";
const WIFI: &str = "wifi:";
const J2534: &str = "j2534:";
const CAN: &str = "can:";
const GSUSB: &str = "gsusb:";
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
            let (id, name, _) = self.channel(c);
            list.push(row(id, name, false));
        }
        for name in socket_can_interfaces() {
            let id = format!("{CAN}socketcan:{name}");
            list.push(row(id, format!("SocketCAN {name}"), false));
        }
        for address in &self.wifi {
            let name = "Wi-Fi adapter at this address, not looked for yet".into();
            list.push(row(format!("{WIFI}{address}"), name, false));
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
        if let Some(text) = id.strip_prefix(WIFI) {
            let address = wifi_address(text)
                .ok()
                .filter(|address| self.wifi.contains(address))
                .ok_or("This Wi-Fi address was not released. list_adapters shows the ones that were; the person can start the server with --wifi ADDRESS:PORT.")?;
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
        if id.starts_with(CAN) {
            for c in can_vendor_channels() {
                let (known, _, spec) = self.channel(c);
                if known == id {
                    return can(&spec);
                }
            }
            for name in socket_can_interfaces() {
                let spec = format!("socketcan:{name}");
                if id.strip_prefix(CAN) == Some(&spec) {
                    return can(&spec);
                }
            }
            return Err(unknown());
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

/// "192.168.0.10" or "192.168.0.10:35000", only on the own network.
fn wifi_address(text: &str) -> Result<SocketAddrV4, String> {
    let address = text
        .parse::<SocketAddrV4>()
        .or_else(|_| {
            text.parse::<Ipv4Addr>()
                .map(|ip| SocketAddrV4::new(ip, WIFI_PORT))
        })
        .map_err(|_| "A Wi-Fi adapter is given as 192.168.0.10:35000.".to_string())?;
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

    fn start(list: &[&str]) -> Result<Option<(Config, Computer)>, String> {
        parse(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    fn config(list: &[&str]) -> Result<Option<Config>, String> {
        Ok(start(list)?.map(|(config, _)| config))
    }

    fn computer(list: &[&str]) -> Computer {
        start(list).unwrap().unwrap().1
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
            &["--wifi"],
            &["--wifi", "8.8.8.8"],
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

    /// Whether something answers there is not even tried, so nothing about
    /// the network can be learned from the answers.
    #[test]
    fn only_a_released_wifi_address_is_opened() {
        let listed = |c: &mut Computer| -> Vec<String> {
            let ids = c.adapters().into_iter().map(|a| a.id);
            ids.filter(|id| id.starts_with(WIFI)).collect()
        };
        let mut usual = computer(&[]);
        assert_eq!(listed(&mut usual), ["wifi:192.168.0.10:35000"]);
        // A port that is open, to be sure that nobody knocks.
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let open = door.local_addr().unwrap();
        for id in [
            format!("wifi:{open}"),
            "wifi:192.168.0.10:80".into(),
            "wifi:192.168.0.1".into(),
            // The app tries this one by itself, the server never does.
            "wifi:192.168.4.1".into(),
            "wifi:".into(),
        ] {
            let error = usual.open(&id, false).err().unwrap();
            assert!(error.contains("not released"), "{id}: {error}");
        }
        let mut own = computer(&["--wifi", &open.to_string()]);
        assert_eq!(listed(&mut own), [format!("wifi:{open}")]);
        assert!(own.open(&format!("wifi:{open}"), false).is_ok());
        assert!(own.open("wifi:192.168.0.10:35000", false).is_err());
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
            "stick:nothing",
            "net:192.168.4.1:23",
            "can:net:192.168.4.1:23",
            "can:slcan:COM3",
            "can:stick:COM3",
            "can:gsusb:",
            "can:gsusb:99",
        ] {
            let error = computer(&[]).open(id, false).err().unwrap();
            assert!(error.contains("no adapter"), "{id}: {error}");
        }
        for id in ["network", "slcan:COM3", "can:pcan:USB1"] {
            let error = computer(&[]).open(id, true).err().unwrap();
            assert!(error.contains("CAN"), "{id}: {error}");
        }
    }

    #[test]
    fn a_can_stick_is_listed_without_its_serial_number() {
        let mut c = computer(&[]);
        let stick = |serial: &str| VendorChannel {
            label: format!("CANable / candleLight ({serial})"),
            spec: format!("gsusb:{serial}"),
        };
        let (id, name, spec) = c.channel(stick("00AB12"));
        assert_eq!(id, "can:gsusb:1");
        assert_eq!(name, "CANable / candleLight");
        assert_eq!(spec, "gsusb:00AB12");
        assert_eq!(c.channel(stick("00CD34")).0, "can:gsusb:2");
        // The first one was pulled and is back: still the same stick.
        assert_eq!(c.channel(stick("00AB12")).0, "can:gsusb:1");
        let other = VendorChannel {
            label: "PCAN".into(),
            spec: "pcan:USB1".into(),
        };
        assert_eq!(c.channel(other).0, "can:pcan:USB1");
    }
}
