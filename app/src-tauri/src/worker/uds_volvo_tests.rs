//! The scan of a Volvo: a newer one with its units at 1DD0xxxx, and one of
//! 2012 with body units on the second pair of the socket.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use caruspex_link::timing::use_virtual_clock;
use caruspex_link::{StnBus, Transport};
use serde_json::Value;

use super::tests::Collect;
use super::{Job, Worker};
use crate::settings::AppSettings;

/// An adapter and the units behind it, each with its bus and request id.
struct Car {
    units: Vec<(StnBus, u32)>,
    /// STN2232 as in the OBDLink EX, else a plain ELM327.
    obdlink: bool,
    /// Whether messages of the car itself are heard on pins 3 and 11.
    talks: bool,
    bus: StnBus,
    header: u32,
    priority: u32,
    senders: bool,
    monitoring: bool,
    typed: String,
    out: Vec<u8>,
    /// Every request that went out.
    sent: Arc<Mutex<Vec<(StnBus, u32)>>>,
}

impl Car {
    fn command(&mut self, line: &str) {
        let line = line.replace(' ', "");
        let hex = |text: &str| u32::from_str_radix(text, 16).unwrap_or(0);
        let answer = match line.as_str() {
            "ATZ" | "ATI" => "ELM327 v1.4b".to_string(),
            "STI" if self.obdlink => "STN2232 v5.12.4".into(),
            "ATDPN" => "6".into(),
            "ATDP" => "ISO 15765-4 (CAN 11/500)".into(),
            "STPBRR" => "125000".into(),
            l if self.obdlink && (l.starts_with("STM") || l == "ATMA") => {
                self.monitoring = true;
                if self.bus == StnBus::MediumSpeed && self.talks {
                    let message = "3 10 8 00 11 22 33 44 55 66 77\r";
                    self.out.extend(message.repeat(4).bytes());
                }
                return;
            }
            l if l.starts_with("ST") => {
                match l {
                    "STP53" | "STP54" => self.bus = StnBus::MediumSpeed,
                    l if l.starts_with("STP3") => self.bus = StnBus::HighSpeed,
                    _ => {}
                }
                if self.obdlink { "OK" } else { "?" }.into()
            }
            l if l.starts_with("AT") => {
                if let Some(header) = l.strip_prefix("ATSH") {
                    self.header = hex(header);
                } else if let Some(priority) = l.strip_prefix("ATCP") {
                    self.priority = hex(priority);
                } else if l.starts_with("ATH") {
                    self.senders = l == "ATH1";
                }
                "OK".into()
            }
            l => self.request(l),
        };
        self.out.extend(format!("{answer}\r\r>").bytes());
    }

    fn request(&mut self, line: &str) -> String {
        let wide = self.header > 0x7FF;
        let id = match self.header {
            0 => 0x7DF,
            h if wide && h <= 0xFF_FFFF => self.priority << 24 | h,
            h => h,
        };
        self.sent.lock().unwrap().push((self.bus, id));
        let answers = match id {
            0x7DF if self.bus == StnBus::HighSpeed => line.starts_with("0100"),
            _ => self.units.contains(&(self.bus, id)),
        };
        let data = match line {
            l if l.starts_with("0100") => "4100983B8019",
            l if l.starts_with("3E00") => "7E00",
            l if l.starts_with("1902") => "5902FF",
            _ => "7F2231",
        };
        if !answers {
            return "NO DATA".into();
        }
        let response = match id {
            0x7DF => 0x7E8,
            id if wide => 0x1C00_0E80 | (id & 0x1FFF) << 13,
            id => id + 8,
        };
        if self.senders {
            format!("{response:03X}{:02X}{data}", data.len() / 2)
        } else {
            data.into()
        }
    }
}

impl Transport for Car {
    fn write(&mut self, data: &[u8]) -> bool {
        for &byte in data {
            if std::mem::take(&mut self.monitoring) {
                self.out.extend(b"\r>");
            } else if byte == b'\r' {
                let line = std::mem::take(&mut self.typed);
                self.command(&line);
            } else {
                self.typed.push(byte as char);
            }
        }
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.out)
    }
    fn flush_input(&mut self) {
        self.out.clear();
    }
    fn name(&self) -> String {
        "volvo".into()
    }
}

/// What a scan found, what it said at the end and every request.
struct Scan {
    found: Vec<(String, u32)>,
    end: Value,
    sent: Vec<(StnBus, u32)>,
}

fn scan(obdlink: bool, talks: bool, units: &[(StnBus, u32)], own: &str, family: &str) -> Scan {
    use_virtual_clock(true);
    let sent = Arc::default();
    let car = Car {
        units: units.to_vec(),
        obdlink,
        talks,
        bus: StnBus::HighSpeed,
        header: 0,
        priority: 0x18,
        senders: false,
        monitoring: false,
        typed: String::new(),
        out: Vec::new(),
        sent: Arc::clone(&sent),
    };
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.handle(Job::OpenTransport {
        transport: Box::new(car),
        protocol_order: "6".into(),
    });
    worker.car_family = Some(own.into());
    sink.take();
    sent.lock().unwrap().clear();
    worker.handle(Job::ScanUds(family.into()));
    let events = sink.take();
    let found = Collect::named(&events, "uds_ecu_result")
        .iter()
        .map(|e| {
            let row = &e["row"];
            let bus = row["bus"].as_str().unwrap().to_string();
            (bus, row["request"].as_u64().unwrap() as u32)
        })
        .collect();
    let end = Collect::named(&events, "uds_scan_finished")[0].clone();
    assert_eq!(worker.elm.stn_bus(), StnBus::HighSpeed);
    use_virtual_clock(false);
    let sent = sent.lock().unwrap().clone();
    Scan { found, end, sent }
}

use StnBus::{HighSpeed as HS, MediumSpeed as MS};

#[test]
fn a_newer_volvo_gives_all_its_units() {
    let units = [
        (HS, 0x7E0),
        (HS, 0x1DD0_1A01),
        (HS, 0x1DD0_1C01),
        (HS, 0x1DD0_1A12),
        (HS, 0x1DD0_1A14),
    ];
    let ids = |scan: &Scan| scan.found.iter().map(|(_, id)| *id).collect::<Vec<u32>>();
    // The list: the airbag and the door come with the first answer.
    for own in ["VOLVO", ""] {
        let list = scan(false, false, &units, own, "VOLVO");
        let found = ids(&list);
        assert_eq!(found.len(), 4, "{found:X?}");
        assert!(found.contains(&0x1DD0_1C01) && found.contains(&0x1DD0_1A12));
        assert_eq!(list.end["otherBus"], "");
    }
    // The search over all addresses also what has no name yet.
    for (own, family) in [("VOLVO", ""), ("", "VOLVO*")] {
        let all = scan(true, true, &units, own, family);
        assert_eq!(all.found.len(), units.len(), "{:X?}", all.found);
        assert!(ids(&all).contains(&0x1DD0_1A14));
        // Never the camera computer, never the network cable on pins 3 and 11,
        // and the unknown 11-bit addresses not at all.
        assert!(
            all.sent
                .iter()
                .all(|(bus, id)| *bus == HS && *id != 0x1DD0_1301)
        );
        assert!(all.sent.iter().all(|(_, id)| *id != 0x701));
    }
}

#[test]
fn a_volvo_of_2012_goes_on_at_the_second_pair() {
    let units = [
        (HS, 0x7E0),
        (HS, 0x726),
        (MS, 0x720),
        (MS, 0x733),
        (MS, 0x731),
    ];
    let on_ms = |scan: &Scan| {
        let there = scan.found.iter().filter(|(bus, _)| bus == "ms");
        there.map(|(_, id)| *id).collect::<Vec<u32>>()
    };
    let list = scan(true, true, &units, "VOLVO", "VOLVO");
    assert_eq!(on_ms(&list), [0x720, 0x733]);
    assert_eq!(list.end["present"], 4);
    assert_eq!(
        on_ms(&scan(true, true, &units, "VOLVO", "")),
        [0x720, 0x733, 0x731]
    );
    // Nobody is heard there: nothing is sent.
    let quiet = scan(true, false, &units, "VOLVO", "VOLVO");
    assert!(quiet.sent.iter().all(|(bus, _)| *bus == HS));
    // Another adapter says so, and only for such a car.
    let plain = scan(false, false, &units, "VOLVO", "VOLVO");
    assert!(plain.end["otherBus"].as_str().unwrap().contains("OBDLink"));
    let engine_only = scan(false, false, &units[..1], "VOLVO", "VOLVO");
    assert_eq!(engine_only.end["otherBus"], "");
    let toyota = scan(true, true, &units, "TOYOTA", "TOYOTA");
    assert!(toyota.sent.iter().all(|(bus, _)| *bus == HS));
}
