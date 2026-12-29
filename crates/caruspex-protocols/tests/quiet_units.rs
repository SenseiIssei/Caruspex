//! A unit that is silent for some seconds after a request to all units, as
//! measured on the engine of a Fiat Doblo (issue 427). A simulated one.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use caruspex_data::ecu_addresses::{EcuDefinition, ecu_from_ids};
use caruspex_link::timing::{sleep_ms, use_virtual_clock, virtual_now_us};
use caruspex_link::{Elm327, Transport};
use caruspex_protocols::{ask_quiet_units_again, scan_ecus};

/// The simulated clock for `Elm327::since_broadcast`.
fn simulated_now() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now) + Duration::from_micros(virtual_now_us().unwrap_or(0))
}

struct Quiet {
    protocol: &'static str,
    header: String,
    answer: Vec<u8>,
    all_asked: Option<u64>,
}

impl Transport for Quiet {
    fn write(&mut self, data: &[u8]) -> bool {
        let now = virtual_now_us().unwrap_or(0);
        let line = String::from_utf8_lossy(data).trim().to_string();
        let answer = if let Some(header) = line.strip_prefix("ATSH") {
            self.header = header.to_string();
            "OK".to_string()
        } else if line.starts_with("AT") {
            match line.as_str() {
                "ATZ" | "ATI" => "ELM327 v2.3",
                "ATDPN" => self.protocol,
                _ => "OK",
            }
            .to_string()
        } else if matches!(self.header.as_str(), "" | "DB33F1" | "7DF") {
            self.all_asked = Some(now);
            "4100983B0011".to_string()
        } else {
            let quiet = self.all_asked.is_some_and(|at| now < at + 5_200_000);
            match (self.header.as_str(), line.get(..2)) {
                ("DA10F1" | "7E0", Some(_)) if quiet => "NO DATA".to_string(),
                ("DA10F1" | "7E0", Some("3E")) => "7E00".to_string(),
                ("DA10F1" | "7E0", Some(service)) => format!("7F{service}31"),
                _ => "NO DATA".to_string(),
            }
        };
        if answer == "NO DATA" {
            sleep_ms(200);
        }
        self.answer = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.answer)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "quiet".into()
    }
}

/// Whether the engine is found, and how long it all took in ms.
fn scan(wide: bool, expected: bool, stopped: bool) -> (bool, u64) {
    use_virtual_clock(true);
    let mut elm = Elm327::new();
    elm.set_clock(simulated_now);
    let protocol = if wide { "7" } else { "6" };
    let car = Quiet {
        protocol,
        header: String::new(),
        answer: Vec::new(),
        all_asked: None,
    };
    elm.connect(Box::new(car), protocol).expect("connects");
    let engine: EcuDefinition = if wide {
        ecu_from_ids(0x18DA_10F1, 0x18DA_F110, true, "Engine")
    } else {
        ecu_from_ids(0x7E0, 0x7E8, false, "Engine")
    };
    let mut units = scan_ecus(&mut elm, &[engine], None, None);
    assert!(!units[0].present);
    ask_quiet_units_again(&mut elm, &mut units, &|_| expected, &[], &|| stopped);
    let took = virtual_now_us().unwrap() / 1000;
    use_virtual_clock(false);
    (units[0].present, took)
}

#[test]
fn an_expected_unit_is_found_after_its_silence() {
    let (found, took) = scan(true, true, false);
    assert!(found);
    assert!((5200..8000).contains(&took), "{took}");
}

/// Nothing is known of such a silence with 11 bit addresses, and a unit
/// nobody expects may simply not be there: neither costs a wait.
#[test]
fn there_is_no_wait_where_nothing_speaks_for_it() {
    for (wide, expected) in [(false, true), (true, false)] {
        let (found, took) = scan(wide, expected, false);
        assert!(!found);
        assert!(took < 4000, "{wide} {expected}: {took}");
    }
}

#[test]
fn stopping_ends_the_wait() {
    let (found, took) = scan(true, true, true);
    assert!(!found);
    assert!(took < 4000, "{took}");
}
