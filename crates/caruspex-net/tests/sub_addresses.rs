//! Toyota's units behind 750: they share the request and the answer id and are
//! told apart by a sub-address in front of every frame, theirs as well as the
//! tester's (ISO 15765-2, mixed addressing). A bus with three of them, one of
//! which speaks KWP2000 like the units of the older cars. The frames of E9 are
//! those recorded in etnga-obd (messages/0x750.md, CC BY 4.0), the rest is made
//! up after the same pattern.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use caruspex_data::ecu_addresses::{ecu_from_ids, ecu_scan_list};
use caruspex_link::{Elm327, Transport};
use caruspex_net::can_bus::{CanElm, CanFrame, CanLink};
use caruspex_protocols::uds::{DEFAULT_UDS_TIMEOUT_MS, Uds, UdsEcu, scan_ecus};

type Sent = Arc<Mutex<Vec<(u32, Vec<u8>)>>>;

#[derive(Default)]
struct Bus {
    queue: VecDeque<Vec<u8>>,
    /// The consecutive frames that wait for the flow control of this unit.
    held: Vec<Vec<u8>>,
    sent: Sent,
}

/// 16 characters, filled up with zeros.
fn number(text: &str) -> Vec<u8> {
    let mut out = text.as_bytes().to_vec();
    out.resize(16, 0);
    out
}

fn answer(unit: u8, request: &[u8]) -> Option<Vec<u8>> {
    let refuse = |code: u8| Some(vec![0x7F, request[0], code]);
    match (unit, request) {
        (0xE9 | 0x40, [0x3E, 0x00]) => Some(vec![0x7E, 0x00]),
        (0x40, [0x22, 0xF1, 0x81]) => {
            let mut out = vec![0x62, 0xF1, 0x81, 0x02];
            out.extend(number("8922100001"));
            out.extend(number("8922200002"));
            Some(out)
        }
        // Two faults: more than one frame.
        (0x40, [0x19, 0x02, 0xFF]) => Some(vec![
            0x59, 0x02, 0xFF, 0x92, 0x23, 0x12, 0x2F, 0xC1, 0x31, 0x87, 0x08,
        ]),
        (0xE9, [0x19, 0x02, 0xFF]) => Some(vec![0x59, 0x02, 0xFF]),
        (0x5F, [0x1A, 0x88, 0x01]) => {
            let mut out = vec![0x5A, 0x88, 0x01];
            out.extend(number("8911100003"));
            Some(out)
        }
        (0x5F, _) => refuse(0x11),
        (0xE9 | 0x40, _) => refuse(0x31),
        _ => None,
    }
}

impl CanLink for Bus {
    fn send(&mut self, frame: &CanFrame) -> bool {
        let d = &frame.data;
        self.sent.lock().unwrap().push((frame.id, d.clone()));
        if frame.id == 0x7DF {
            self.queue
                .push_back(vec![0x06, 0x41, 0x00, 0x98, 0x3B, 0x80, 0x13, 0x00]);
        }
        if frame.id != 0x750 {
            return true;
        }
        let unit = d[0];
        if d[1] >> 4 == 3 {
            // Flow control only counts with the byte of the unit in front.
            if self.held.first().is_some_and(|f| f[0] == unit) {
                self.queue.extend(self.held.drain(..));
            }
            return true;
        }
        let Some(payload) = answer(unit, &d[2..2 + usize::from(d[1])]) else {
            return true;
        };
        if payload.len() <= 6 {
            let mut out = vec![unit, payload.len() as u8];
            out.extend(&payload);
            out.resize(8, 0);
            self.queue.push_back(out);
            return true;
        }
        let mut first = vec![unit, 0x10, payload.len() as u8];
        first.extend(&payload[..5]);
        self.queue.push_back(first);
        self.held.clear();
        for (n, part) in payload[5..].chunks(6).enumerate() {
            let mut out = vec![unit, 0x21 + n as u8];
            out.extend(part);
            out.resize(8, 0);
            self.held.push(out);
        }
        true
    }

    fn receive(&mut self, _timeout_ms: u64) -> Option<CanFrame> {
        let data = self.queue.pop_front()?;
        Some(CanFrame {
            id: if data[0] == 0x06 { 0x7E8 } else { 0x758 },
            extended: false,
            data,
        })
    }

    fn name(&self) -> String {
        "units behind 750".into()
    }
}

/// The front end without its batch: every unit is asked on its own, with the
/// commands an ELM327 gets.
struct OneByOne(CanElm);

impl Transport for OneByOne {
    fn write(&mut self, data: &[u8]) -> bool {
        self.0.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.0.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.0.flush_input()
    }
    fn name(&self) -> String {
        self.0.name()
    }
}

fn car(raw_can: bool) -> (Elm327, Sent) {
    let bus = Bus::default();
    let sent = bus.sent.clone();
    let front = CanElm::new(Box::new(bus), "bus", 500000);
    let mut elm = Elm327::new();
    let transport: Box<dyn Transport> = if raw_can {
        Box::new(front)
    } else {
        Box::new(OneByOne(front))
    };
    elm.connect(transport, "6").expect("connects");
    (elm, sent)
}

#[test]
fn a_scan_of_a_toyota_reads_the_units_behind_750() {
    for raw_can in [true, false] {
        let (mut elm, _) = car(raw_can);
        let list = ecu_scan_list("TOYOTA");
        let found: Vec<UdsEcu> = (scan_ecus(&mut elm, &list, None, None).into_iter())
            .filter(|e| e.present)
            .collect();
        let unit = |request: u32| {
            (found.iter().find(|e| e.definition.ids().0 == request))
                .unwrap_or_else(|| panic!("{request:X} missing, raw CAN {raw_can}"))
        };
        assert_eq!(found.len(), 3, "raw CAN {raw_can}");

        let body = unit(0x40750);
        assert_eq!(body.info.software_version, "8922100001, 8922200002");
        let codes: Vec<(&str, u8)> = (body.dtcs.iter())
            .map(|d| (d.code.as_str(), d.failure_type))
            .collect();
        // SAE codes, not the six digits of BMW.
        assert_eq!(codes, [("B1223", 0x12), ("U0131", 0x87)]);

        let power = unit(0xE9750);
        assert!(power.dtcs_read && power.dtcs.is_empty());

        // KWP2000: it is there and tells its number, its faults stay closed.
        let gateway = unit(0x5F750);
        assert_eq!(gateway.info.software_version, "8911100003");
        assert!(!gateway.dtcs_read && !gateway.note.is_empty());
    }
}

#[test]
fn a_clear_goes_to_the_one_unit_it_is_meant_for() {
    let (mut elm, sent) = car(false);
    let unit = ecu_from_ids(0x40750, 0x40758, false, "Main body");
    let mut uds = Uds::new(&mut elm);
    uds.select(&unit).expect("selected");
    sent.lock().unwrap().clear();
    // This one refuses it; what counts is where it went.
    assert!(uds.clear_dtcs().is_err());
    assert_eq!(
        *sent.lock().unwrap(),
        [(0x750, vec![0x40, 0x04, 0x14, 0xFF, 0xFF, 0xFF, 0, 0])]
    );
    assert!(
        uds.request(&[0x3E, 0x00], DEFAULT_UDS_TIMEOUT_MS).is_ok(),
        "still the same unit"
    );
}
