// An older Audi behind an OBDLink that does all three: OBD, raw frames for
// TP 2.0 and the K-line. The engine answers over TP 2.0 only, the cluster on
// the K-line only, at 10400 baud and at another address than it is woken at,
// as an Audi A4 B7 of 2007 does.
use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use caruspex_link::Transport;
use caruspex_link::timing::{clock_ms, sleep_ms, use_virtual_clock};
use caruspex_net::{CanFrame, CanLink};
use serde_json::Value;

use super::tests::{Collect, Tp20Engine};
use super::{ADAPTER_DEVICE, Job, Worker};
use crate::rows::{KnownUnit, UdsScan};
use crate::settings::AppSettings;

struct Car {
    stn: bool,
    /// The engine speaks UDS.
    uds: bool,
    /// The car has CAN, else only the K-line.
    can: bool,
    commands: Vec<String>,
    typed: String,
    out: VecDeque<u8>,
    header: String,
    /// The adapter shows who answers (ATH1).
    senders: bool,
    raw: bool,
    monitoring: bool,
    tp20: Tp20Engine,
    baud: u32,
    wake: u8,
    awake: bool,
}

impl Default for Car {
    fn default() -> Self {
        Self {
            stn: true,
            uds: false,
            can: true,
            commands: Vec::new(),
            typed: String::new(),
            out: VecDeque::new(),
            header: String::new(),
            senders: false,
            raw: false,
            monitoring: false,
            tp20: Tp20Engine::default(),
            baud: 0,
            wake: 0,
            awake: false,
        }
    }
}

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

fn hex_of(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X} ")).collect()
}

impl Car {
    fn say(&mut self, text: &str) {
        self.out.extend(text.bytes());
        self.out.extend(b"\r\r>");
    }

    /// The cluster, a KWP2000 unit that listens at 61.
    fn cluster(request: &[u8]) -> Option<Vec<u8>> {
        let data: Vec<u8> = match (request.get(1)?, request.get(3)?) {
            (0x61, 0x10) => vec![0x50, 0x89],
            (0x61, 0x1A) => [&[0x5A, 0x9B][..], b"8E0920932K  0200"].concat(),
            (0x61, 0x18) => vec![0x58, 0x01, 0x02, 0x9C, 0xA0],
            (0x61, 0x21) => vec![0x61, 0x01, 0x01, 0xC8, 0x14],
            (0x61, service) => vec![service + 0x40],
            _ => return None,
        };
        let mut out = vec![0x80 | data.len() as u8, 0xF1, 0x61];
        out.extend(data);
        out.push(out.iter().fold(0u8, |sum, b| sum.wrapping_add(*b)));
        Some(out)
    }

    fn run(&mut self, command: &str) {
        self.commands.push(command.to_string());
        if command.starts_with("ST") && !self.stn {
            return self.say("?");
        }
        if let Some(sent) = command.strip_prefix("STPX D:") {
            let request = bytes_of(sent.split(',').next().unwrap());
            let answer = Self::cluster(&request).filter(|_| self.awake);
            let text = answer.map_or("NO DATA".to_string(), |a| hex_of(&a));
            return self.say(&text);
        }
        if let Some(address) = command.strip_prefix("ATIIA") {
            self.wake = u8::from_str_radix(address, 16).unwrap();
        } else if let Some(baud) = command.strip_prefix("STPBR ") {
            self.baud = baud.parse().unwrap();
        } else if let Some(header) = command.strip_prefix("ATSH") {
            self.header = header.to_string();
        }
        match command {
            "ATZ" => {
                self.raw = false;
                self.awake = false;
                self.senders = false;
                self.header.clear();
                self.say("ELM327 v1.4b");
            }
            "ATH1" | "ATH0" => {
                self.senders = command == "ATH1";
                self.say("OK");
            }
            "ATSPB" => {
                self.raw = true;
                self.say("OK");
            }
            "STI" => self.say("STN2232 v5.12.4"),
            "ATDPN" => self.say(if self.can { "6" } else { "3" }),
            "ATDP" if self.can => self.say("ISO 15765-4 (CAN 11/500)"),
            "ATDP" => self.say("ISO 9141-2"),
            "ATSI" => {
                self.awake = self.wake == 0x97 && self.baud == 10400;
                if self.awake {
                    self.say("BUS INIT: OK");
                } else {
                    // Only a unit at another rate makes it end early.
                    sleep_ms(if self.wake == 0x97 { 2300 } else { 2620 });
                    self.say("BUS INIT: ...ERROR");
                }
            }
            "ATKW" => self.say("1:6B 2:8F"),
            "STM" => self.monitoring = true,
            _ if command.starts_with("AT") || command.starts_with("ST") => self.say("OK"),
            _ if self.raw => {
                let id = u32::from_str_radix(&self.header, 16).unwrap();
                self.tp20.send(&CanFrame {
                    id,
                    extended: false,
                    data: bytes_of(command),
                });
                let mut text = String::new();
                while let Some(f) = self.tp20.receive(0) {
                    text += &format!("{:03X} {} {}\r", f.id, f.data.len(), hex_of(&f.data));
                }
                self.say(&text);
            }
            _ => self.obd(command),
        }
    }

    fn obd(&mut self, command: &str) {
        let to_all = matches!(self.header.as_str(), "" | "7DF");
        let answer = match command {
            "0100" if to_all && self.senders && self.can => "7E8064100983B8019",
            "0100" if to_all && self.senders => "486B104100983B801952",
            "0100" if to_all => "4100983B8019",
            // An invented VIN: Audi A4, model year 2007.
            "0902" if to_all && self.senders && self.can => {
                "7E81014490201574155\r7E8215A5A5A38455A37\r7E82241303030303031"
            }
            "3E00" if self.uds && self.header == "7E0" && self.senders => "7E8027E00",
            "3E00" if self.uds && self.header == "7E0" => "7E00",
            _ => {
                sleep_ms(200);
                "NO DATA"
            }
        };
        self.say(answer);
    }
}

#[derive(Clone, Default)]
struct ObdLink(Arc<Mutex<Car>>);

impl Transport for ObdLink {
    fn write(&mut self, data: &[u8]) -> bool {
        let mut car = self.0.lock().unwrap();
        for &byte in data {
            if std::mem::take(&mut car.monitoring) {
                car.out.extend(b"\r>");
            } else if byte == b'\r' {
                let command = std::mem::take(&mut car.typed);
                let command = if command.starts_with("ST") {
                    command.trim().to_string()
                } else {
                    command.replace(' ', "")
                };
                if command.is_empty() {
                    car.out.push_back(b'>');
                } else {
                    car.run(&command);
                }
            } else {
                car.typed.push(byte as char);
            }
        }
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        let got: Vec<u8> = self.0.lock().unwrap().out.drain(..).collect();
        if got.is_empty() {
            // The drivers wait by the real clock.
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        got
    }
    fn flush_input(&mut self) {
        self.0.lock().unwrap().out.clear();
    }
    fn name(&self) -> String {
        "OBDLink".into()
    }
}

struct Garage {
    worker: Worker,
    sink: Arc<Collect>,
    link: ObdLink,
}

impl Garage {
    fn with(car: Car) -> Self {
        use_virtual_clock(true);
        let protocol = if car.can { "6" } else { "3" };
        let link = ObdLink(Arc::new(Mutex::new(car)));
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings::default());
        worker.handle(Job::OpenTransport {
            transport: Box::new(link.clone()),
            protocol_order: protocol.into(),
        });
        Self { worker, sink, link }
    }

    /// The events of a job, what the adapter was told and how long it took.
    fn after(&mut self, job: Job) -> (Vec<(String, Value)>, Vec<String>, u64) {
        self.sink.take();
        self.link.0.lock().unwrap().commands.clear();
        let from = clock_ms();
        self.worker.handle(job);
        let took = clock_ms() - from;
        let told = std::mem::take(&mut self.link.0.lock().unwrap().commands);
        (self.sink.take(), told, took)
    }

    /// OBD goes on as before.
    fn obd_works(&mut self) {
        assert!(self.worker.lent.is_none());
        assert!(self.worker.elm.connected() && self.worker.obd_ready);
        let answer = self.worker.elm.send("0100", 1000);
        assert!(
            answer.lines.iter().any(|l| l.contains("4100")),
            "{answer:?}"
        );
    }
}

impl Drop for Garage {
    fn drop(&mut self) {
        use_virtual_clock(false);
    }
}

fn units(events: &[(String, Value)]) -> Vec<(u64, String)> {
    Collect::named(events, "uds_ecu_result")
        .iter()
        .map(|e| {
            let row = &e["row"];
            let bus = row["bus"].as_str().unwrap().to_string();
            (row["response"].as_u64().unwrap() - 0x200, bus)
        })
        .collect()
}

fn uds_headers(told: &[String]) -> usize {
    told.iter()
        .filter(|c| c.starts_with("ATSH7") && *c != "ATSH7DF" && *c != "ATSH740")
        .count()
}

fn both() -> Vec<(u64, String)> {
    vec![(0x01, "tp20".into()), (0x17, "kline".into())]
}

#[test]
fn a_car_without_uds_is_not_asked_for_it() {
    let mut garage = Garage::with(Car::default());
    let (events, told, _) = garage.after(Job::ScanUds("VAG".into()));
    assert_eq!(units(&events), both());
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["present"], 2, "{finished}");
    assert_eq!(finished["left"], "uds");
    // The engine was asked, once.
    assert_eq!(uds_headers(&told), 1, "{told:?}");
    let row = &Collect::named(&events, "uds_ecu_result")[1]["row"];
    assert_eq!(row["baud"], 10400);
    garage.obd_works();
}

#[test]
fn a_full_search_asks_every_address() {
    let mut garage = Garage::with(Car::default());
    let scan = UdsScan {
        family: "VAG".into(),
        known: known(),
        full: true,
    };
    let (events, told, _) = garage.after(Job::ScanUds(scan));
    assert_eq!(units(&events), both());
    assert!(uds_headers(&told) > 20, "{}", uds_headers(&told));
    assert_eq!(
        Collect::named(&events, "uds_scan_finished")[0]["left"],
        "",
        "nothing was left out"
    );
}

#[test]
fn an_engine_with_uds_keeps_the_usual_order() {
    let mut garage = Garage::with(Car {
        uds: true,
        ..Car::default()
    });
    let (events, told, _) = garage.after(Job::ScanUds("VAG".into()));
    assert!(uds_headers(&told) > 20, "{told:?}");
    assert_eq!(Collect::named(&events, "uds_scan_finished")[0]["left"], "");
    let first = &Collect::named(&events, "uds_ecu_result")[0]["row"];
    assert_eq!(first["request"], 0x7E0);
}

fn unit(address: u32, bus: &str, baud: u32) -> KnownUnit {
    KnownUnit {
        request: if bus == "kline" { address } else { 0x200 },
        response: 0x200 + address,
        bus: bus.into(),
        baud,
    }
}

fn known() -> Vec<KnownUnit> {
    vec![unit(0x01, "tp20", 0), unit(0x17, "kline", 10400)]
}

#[test]
fn the_units_of_earlier_searches_are_enough() {
    let mut garage = Garage::with(Car::default());
    let (_, _, all) = garage.after(Job::ScanUds("VAG".into()));
    let scan = UdsScan {
        family: "VAG".into(),
        known: known(),
        full: false,
    };
    let (events, told, quick) = garage.after(Job::ScanUds(scan));
    assert_eq!(units(&events), both());
    assert_eq!(
        Collect::named(&events, "uds_scan_finished")[0]["left"],
        "known"
    );
    // Only the cluster is woken, at its own rate straight away.
    let woken: Vec<&String> = told.iter().filter(|c| c.starts_with("ATIIA")).collect();
    assert_eq!(woken, ["ATIIA97"]);
    assert!(!told.contains(&"STPBR 9600".to_string()), "{told:?}");
    assert!(quick * 4 < all, "{quick} ms after {all} ms");
    garage.obd_works();
}

#[test]
fn known_units_that_are_gone_lead_to_a_whole_search() {
    let mut garage = Garage::with(Car::default());
    let scan = UdsScan {
        family: "VAG".into(),
        // Another car, and numbers that belong to no unit of the list.
        known: vec![
            unit(0x46, "kline", 9600),
            unit(0x02, "tp20", 0),
            unit(0x77, "kline", 1),
            KnownUnit::default(),
        ],
        full: false,
    };
    let (events, told, _) = garage.after(Job::ScanUds(scan));
    assert_eq!(units(&events), both());
    assert_eq!(
        Collect::named(&events, "uds_scan_finished")[0]["left"],
        "uds"
    );
    assert!(!told.contains(&"ATIIAF7".to_string()));
}

#[test]
fn the_brand_is_read_when_the_page_does_not_know_it_yet() {
    let mut garage = Garage::with(Car::default());
    assert_eq!(garage.worker.car_family, None);
    let (events, told, _) = garage.after(Job::ScanUds("auto".into()));
    assert_eq!(
        garage.worker.car_family.as_deref(),
        Some("VAG"),
        "{told:?} {events:?}"
    );
    let started = &Collect::named(&events, "uds_scan_started")[0];
    assert_eq!(started["generic"], false, "{started}");
    assert_eq!(units(&events), both());
    assert_eq!(uds_headers(&told), 1);
}

#[test]
fn a_car_without_can_is_searched_on_the_k_line() {
    let mut garage = Garage::with(Car {
        can: false,
        ..Car::default()
    });
    let (events, told, _) = garage.after(Job::ScanUds("VAG".into()));
    assert_eq!(units(&events), [(0x17, "kline".to_string())]);
    assert!(!told.iter().any(|c| c == "ATSPB"), "no CAN on this car");
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["present"], 1, "{finished}");
    garage.obd_works();

    // An ELM327 has no way to it: the same words as before.
    let mut garage = Garage::with(Car {
        can: false,
        stn: false,
        ..Car::default()
    });
    let (events, _, _) = garage.after(Job::ScanUds("VAG".into()));
    let finished = &Collect::named(&events, "uds_scan_finished")[0];
    assert_eq!(finished["impossible"], true, "{finished}");
}

#[test]
fn the_pages_for_older_cars_go_through_the_adapter() {
    let mut garage = Garage::with(Car::default());
    let open = |address| Job::OpenKkl {
        device: ADAPTER_DEVICE.into(),
        ecu_address: address,
    };
    let (events, _, _) = garage.after(open(0x17));
    let connected = Collect::named(&events, "kkl_connected");
    assert_eq!(connected.last().unwrap()["connected"], true, "{events:?}");
    assert!(garage.worker.lent.is_some());

    // A measuring block is read, nothing is set or tested.
    garage.after(Job::WatchGroup(1));
    garage.sink.take();
    garage.worker.basic_setting_tick();
    let events = garage.sink.take();
    let values = Collect::named(&events, "basic_setting_values");
    assert_eq!(values.len(), 1, "{events:?}");
    assert_eq!(values[0]["watch"], true);
    garage.after(Job::StopBasicSetting);
    for job in [Job::StartBasicSetting(60), Job::ActuatorTest] {
        let (events, told, _) = garage.after(job);
        assert_eq!(Collect::named(&events, "kkl_message")[0]["isError"], true);
        assert_eq!(told, [""; 0], "nothing went to the car");
    }

    // What the window tells in between leaves the session alone.
    garage.after(Job::SyncCalibration);
    garage.after(Job::CustomPidsRemoved);
    assert!(garage.worker.lent.is_some());
    garage.after(Job::StopLive);
    garage.worker.link_tick();
    garage.worker.kkl_keep_alive_tick();
    assert!(garage.worker.kkl_connected());

    // OBD wants the adapter: the session ends, OBD goes on.
    let (events, _, _) = garage.after(Job::ReadFaults);
    assert_eq!(
        Collect::named(&events, "kkl_connected")[0]["connected"],
        false
    );
    assert!(Collect::named(&events, "closed").is_empty());
    garage.obd_works();

    // The engine, over TP 2.0, and the end of it by the button.
    let (events, _, _) = garage.after(open(0x01));
    assert_eq!(
        Collect::named(&events, "kkl_protocol")[0]["protocolName"],
        "KWP2000 (TP 2.0)"
    );
    garage.after(Job::CloseKkl);
    garage.obd_works();

    // A unit that is not there gives the adapter back as well.
    let (events, _, _) = garage.after(open(0x56));
    assert_eq!(
        Collect::named(&events, "kkl_connected").last().unwrap()["connected"],
        false
    );
    garage.obd_works();
}

#[test]
fn the_search_of_the_k_line_page_goes_through_the_adapter() {
    let mut garage = Garage::with(Car {
        tp20: Tp20Engine::with_faults(),
        ..Car::default()
    });
    let (events, told, _) = garage.after(Job::ScanAllEcus {
        device: ADAPTER_DEVICE.into(),
        // The page has no such button there, and this is the lock behind it.
        clear_attempts: 3,
    });
    // The page "Functions" takes the units as found through this adapter.
    assert_eq!(Collect::named(&events, "scan_started")[0]["adapter"], true);
    let rows = Collect::named(&events, "scan_ecu_result");
    let there: Vec<&Value> = rows
        .iter()
        .map(|r| &r["row"])
        .filter(|r| r["present"] == true)
        .collect();
    assert_eq!(there.len(), 2, "{rows:?}");
    assert_eq!(there[0]["address"], 0x01);
    assert_eq!(there[1]["address"], 0x17);
    // Every unit has one row, the silent ones only after both ways.
    assert_eq!(rows.len(), 11);
    let finished = &Collect::named(&events, "scan_finished")[0];
    assert_eq!(finished["present"], 2);
    assert_eq!(finished["withFaults"], 2);
    assert_eq!(finished["error"], "");
    assert!(Collect::named(&events, "clear_progress").is_empty());
    assert!(!told.iter().any(|c| c.contains("8461F114")));
    garage.obd_works();
}

#[test]
fn disconnecting_ends_a_session_on_the_adapter() {
    let mut garage = Garage::with(Car::default());
    garage.after(Job::OpenKkl {
        device: ADAPTER_DEVICE.into(),
        ecu_address: 0x17,
    });
    assert!(garage.worker.lent.is_some());
    let (events, _, _) = garage.after(Job::Close);
    assert_eq!(Collect::named(&events, "closed").len(), 1);
    assert!(garage.worker.lent.is_none() && garage.worker.kwp.is_none());
    assert!(!garage.worker.elm.connected());
}

#[test]
fn another_brand_is_not_asked() {
    let mut garage = Garage::with(Car::default());
    garage.worker.car_family = Some("FORD".into());
    let (events, told, _) = garage.after(Job::ScanAllEcus {
        device: ADAPTER_DEVICE.into(),
        clear_attempts: 0,
    });
    assert_ne!(Collect::named(&events, "scan_finished")[0]["error"], "");
    assert_eq!(told, [""; 0]);
    garage.obd_works();
}
