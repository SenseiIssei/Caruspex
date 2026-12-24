//! Wi-Fi adapters that live at another address than most. Whoever leaves the
//! usual address in place need not know theirs: the ones whose network the
//! computer has joined are tried as well.
//!
//! Only addresses in a network of this computer are tried, so nothing goes to
//! strangers behind the router. The sources stand in docs/code-sources.md.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// What nearly every ELM327 with Wi-Fi uses, and what the page suggests.
pub const USUAL: (Ipv4Addr, u16) = (Ipv4Addr::new(192, 168, 0, 10), 35000);

/// The others, the text dialogue of an ELM327 before raw CAN.
const OTHERS: [(Ipv4Addr, u16); 6] = [
    // Copies of the usual one in another network.
    (Ipv4Addr::new(192, 168, 1, 10), 35000),
    // Copies built on an ESP chip.
    (Ipv4Addr::new(192, 168, 4, 1), 35000),
    // Macchina A0 and other boards with ESP32RET: ELM327 here, GVRET on 23.
    (Ipv4Addr::new(192, 168, 4, 1), 1000),
    // OBDX Pro, and GVRET.
    (Ipv4Addr::new(192, 168, 4, 1), 23),
    // WiCAN: ELM327 or SLCAN, as it is set up.
    (Ipv4Addr::new(192, 168, 80, 1), 3333),
    // The first OBDLink WiFi.
    (Ipv4Addr::new(169, 254, 1, 10), 23),
];

/// The addresses to try for what was typed in, in this order. Anything but
/// the usual address is meant as it stands.
pub fn addresses_to_try(host: &str, port: u16) -> Vec<(String, u16)> {
    in_order(host, port, in_own_network)
}

fn in_order(host: &str, port: u16, near: impl Fn(Ipv4Addr) -> bool) -> Vec<(String, u16)> {
    let typed = (host.to_string(), port);
    if host.parse() != Ok(USUAL.0) || port != USUAL.1 {
        return vec![typed];
    }
    let mut list: Vec<(String, u16)> = OTHERS
        .iter()
        .filter(|(address, _)| near(*address))
        .map(|(address, port)| (address.to_string(), *port))
        .collect();
    // Out of reach it only costs the time limit, so it comes last then.
    let at = if near(USUAL.0) { 0 } else { list.len() };
    list.insert(at, typed);
    list
}

/// Whether this computer has an address in the network of `target`. Choosing
/// a peer for a UDP socket only asks the system for the way, it sends nothing.
fn in_own_network(target: Ipv4Addr) -> bool {
    let own = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|socket| {
            socket.connect((target, 9))?;
            socket.local_addr()
        })
        .map(|address| address.ip());
    matches!(own, Ok(IpAddr::V4(own)) if same_network(own, target))
}

fn same_network(own: Ipv4Addr, target: Ipv4Addr) -> bool {
    // Automatic addresses share one large network, the rest are small ones.
    let bytes = if target.is_link_local() { 2 } else { 3 };
    own != target && own.octets()[..bytes] == target.octets()[..bytes]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(host: &str, port: u16, net: [u8; 3]) -> Vec<String> {
        in_order(host, port, |a| a.octets()[..3] == net)
            .into_iter()
            .map(|(host, port)| format!("{host}:{port}"))
            .collect()
    }

    #[test]
    fn known_adapters_are_tried_only_in_the_network_joined() {
        // In the usual network: just that one.
        assert_eq!(
            list("192.168.0.10", 35000, [192, 168, 0]),
            ["192.168.0.10:35000"]
        );
        // On the Wi-Fi of an ESP32 board those come first.
        assert_eq!(
            list("192.168.0.10", 35000, [192, 168, 4]),
            [
                "192.168.4.1:35000",
                "192.168.4.1:1000",
                "192.168.4.1:23",
                "192.168.0.10:35000"
            ]
        );
        assert_eq!(
            list("192.168.0.10", 35000, [192, 168, 80]),
            ["192.168.80.1:3333", "192.168.0.10:35000"]
        );
        // Some other network: nobody there is asked.
        assert_eq!(
            list("192.168.0.10", 35000, [10, 0, 0]),
            ["192.168.0.10:35000"]
        );
    }

    #[test]
    fn an_address_typed_in_is_meant_as_it_stands() {
        assert_eq!(
            list("192.168.4.1", 35000, [192, 168, 4]),
            ["192.168.4.1:35000"]
        );
        assert_eq!(list("192.168.0.10", 23, [192, 168, 4]), ["192.168.0.10:23"]);
        assert_eq!(
            list("adapter.local", 35000, [192, 168, 4]),
            ["adapter.local:35000"]
        );
    }

    #[test]
    fn networks_are_told_apart() {
        let ip = Ipv4Addr::new;
        assert!(same_network(ip(192, 168, 4, 2), ip(192, 168, 4, 1)));
        assert!(!same_network(ip(192, 168, 5, 2), ip(192, 168, 4, 1)));
        assert!(same_network(ip(169, 254, 77, 3), ip(169, 254, 1, 10)));
        // The address is this computer itself.
        assert!(!same_network(ip(192, 168, 4, 1), ip(192, 168, 4, 1)));
    }
}
