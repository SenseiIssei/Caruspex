// A Toyota 4Runner of 2003 or 2004: even an attempt over CAN can upset its
// stability control, so no way through the worker may lead there.
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use caruspex_link::Transport;
use serde_json::Value;

use super::tests::Collect;
use super::{Job, Worker};
use crate::rows::ConnectRoute;
use crate::settings::AppSettings;

type Log = Arc<Mutex<Vec<String>>>;

/// The car on protocol 3 behind an ELM327 clone that forgets the chosen
/// protocol with every reset. A fault it has never goes away.
struct FourRunner {
    sent: Log,
    protocol: char,
    faulty: bool,
    reply: Vec<u8>,
}

impl FourRunner {
    fn with_log(faulty: bool) -> (Box<dyn Transport>, Log) {
        let sent = Log::default();
        let car = Self {
            sent: sent.clone(),
            protocol: '0',
            faulty,
            reply: Vec::new(),
        };
        (Box::new(car), sent)
    }
}

impl Transport for FourRunner {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = String::from_utf8_lossy(data).trim().replace(' ', "");
        if !command.is_empty() {
            // What goes to the car, with the protocol it goes out on.
            self.sent
                .lock()
                .unwrap()
                .push(if command.starts_with("AT") {
                    command.clone()
                } else {
                    format!("{}:{command}", self.protocol)
                });
        }
        let there = self.protocol == '3';
        let line = match command.as_str() {
            "ATZ" => {
                self.protocol = '0';
                "ELM327 v1.5"
            }
            "ATDP" => "ISO 9141-2",
            c if c.starts_with("ATSP") => {
                self.protocol = c.chars().last().unwrap_or('0');
                "OK"
            }
            c if c.starts_with("AT") => "OK",
            c if c.starts_with("ST") => "?",
            "0100" if there => "4100983BA011",
            "0101" if there && self.faulty => "410181076504",
            "0101" if there => "410100076504",
            "03" if there && self.faulty => "43030100000000",
            "03" if there => "43000000000000",
            // JTEBU14R030000001, four characters a line.
            "0902" if there => {
                "4902010000004A\r49020254454255\r49020331345230\r49020433303030\r49020530303031"
            }
            _ => "NO DATA",
        };
        self.reply = format!("{line}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.reply)
    }
    fn flush_input(&mut self) {
        self.reply.clear();
    }
    fn name(&self) -> String {
        "4Runner".into()
    }
}

fn worker() -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    (worker, sink)
}

/// Everything that was asked on a protocol other than 1 to 5, or that chose
/// one ("0" searches by itself, over CAN too).
fn over_can(sent: &Log) -> Vec<String> {
    sent.lock()
        .unwrap()
        .iter()
        .filter(|c| {
            let protocol = c.strip_prefix("ATSP").or_else(|| {
                let (protocol, rest) = c.split_once(':')?;
                // Commands to the chip itself do not reach the car.
                (!rest.starts_with("ST")).then_some(protocol)
            });
            protocol.is_some_and(|p| !matches!(p, "1" | "2" | "3" | "4" | "5"))
        })
        .cloned()
        .collect()
}

#[test]
fn clearing_again_after_a_reset_stays_on_the_k_line() {
    let (mut worker, sink) = worker();
    let (car, sent) = FourRunner::with_log(true);
    worker.handle(Job::OpenTransport {
        transport: car,
        protocol_order: "54312".into(),
    });
    assert_eq!(Collect::named(&sink.take(), "connected").len(), 1);
    worker.handle(Job::BruteForceClear(3));
    let sent_all = sent.lock().unwrap().clone();
    assert_eq!(sent_all.iter().filter(|c| *c == "ATZ").count(), 2);
    assert_eq!(over_can(&sent), Vec::<String>::new());
}

#[test]
fn after_its_vin_the_way_back_leaves_can_out() {
    let (mut worker, sink) = worker();
    let (car, _sent) = FourRunner::with_log(false);
    // Nothing known about the car yet: the usual order.
    worker.handle(Job::OpenTransport {
        transport: car,
        protocol_order: "54312678".into(),
    });
    sink.take();
    worker.route = ConnectRoute {
        kind: "tcp".into(),
        device: "192.168.0.10:35000".into(),
        ..ConnectRoute::default()
    };
    let plan = worker.way_back().expect("Wi-Fi comes back by itself");
    assert_eq!(plan.protocol_order, "54312678");
    assert_eq!(worker.read_car_vin(), "JTEBU14R030000001");
    let plan = worker.way_back().expect("Wi-Fi comes back by itself");
    assert_eq!(plan.protocol_order, "54312");
}

/// A fault makes the worker ask for the VIN while connecting, for the brand
/// texts, so this car is known from then on.
#[test]
fn with_a_fault_the_way_back_leaves_can_out_at_once() {
    let (mut worker, sink) = worker();
    let (car, _sent) = FourRunner::with_log(true);
    worker.handle(Job::OpenTransport {
        transport: car,
        protocol_order: "54312678".into(),
    });
    sink.take();
    worker.route = ConnectRoute {
        kind: "tcp".into(),
        device: "192.168.0.10:35000".into(),
        ..ConnectRoute::default()
    };
    let plan = worker.way_back().expect("Wi-Fi comes back by itself");
    assert_eq!(plan.protocol_order, "54312");
}

#[test]
fn a_can_interface_is_refused_with_the_reason() {
    let (mut worker, sink) = worker();
    worker.handle(Job::RefuseCan);
    let events = sink.take();
    let failed: Vec<Value> = Collect::named(&events, "failed");
    assert_eq!(failed.len(), 1);
    assert!(failed[0]["error"].as_str().unwrap().contains("4Runner"));
}
