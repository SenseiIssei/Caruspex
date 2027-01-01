// Which of the polled values the car does not deliver. A page that shows
// every value of a car takes these off the screen and out of the round: on a
// slow line each of them costs time that the others need.
use std::collections::{HashMap, HashSet};
use std::time::Duration;

use caruspex_link::ElmStatus;
use serde_json::json;

use super::Worker;
use super::clock::{self, WorkerInstant};

/// Not there twice in a row. Once may be a lost answer.
const ENOUGH: u8 = 2;
/// For a car without the standard diagnosis there is no question it always
/// answers: any value this recent says that it is awake.
const AWAKE: Duration = Duration::from_secs(30);

#[derive(Default)]
pub(super) struct Missed {
    counts: HashMap<i32, u8>,
    /// Already said since the measurement started.
    told: HashSet<i32>,
    last_value: Option<WorkerInstant>,
}

impl Missed {
    /// A page asks anew, also for what was missing before.
    pub(super) fn start_over(&mut self) {
        self.told.clear();
    }
}

impl Worker {
    /// After a tick of the live loop: each value asked for and whether it
    /// came. A standard value goes by its PID, a manufacturer or own one by
    /// its key.
    pub(super) fn note_missed(&mut self, asked: &[(i32, bool)]) {
        if self.interrupted() || self.elm.known_lost() || self.elm.silent() {
            return;
        }
        let missed = &mut self.car_quiet.missed;
        let mut due = Vec::new();
        for &(key, came) in asked {
            if came {
                missed.last_value = Some(clock::worker_now());
                missed.counts.remove(&key);
                missed.told.remove(&key);
                continue;
            }
            let count = missed.counts.entry(key).or_default();
            *count = count.saturating_add(1);
            if *count >= ENOUGH && !missed.told.contains(&key) {
                due.push(key);
            }
        }
        if due.is_empty() {
            return;
        }
        // With the ignition off nothing answers, and that says nothing about
        // what the car has.
        let awake = asked.iter().any(|(_, came)| *came)
            || if self.elm.without_obd() || self.elm.listen_only() {
                missed.last_value.is_some_and(|at| at.elapsed() < AWAKE)
            } else {
                self.elm.request("0100", 0x01, 2_000).ok()
            };
        let (gone, unclear): (Vec<i32>, Vec<i32>) = due
            .into_iter()
            .partition(|&key| awake && self.car_lacks(key));
        let missed = &mut self.car_quiet.missed;
        for key in &unclear {
            missed.counts.remove(key);
        }
        if !gone.is_empty() {
            missed.told.extend(&gone);
            self.emit("live_missing", json!({ "keys": gone }));
        }
    }

    /// Asks once more for a standard value, now with an eye on why it does
    /// not come: a disturbed line is no answer about the car. A manufacturer
    /// value was asked alone already.
    fn car_lacks(&mut self, key: i32) -> bool {
        key > 0xFF
            || matches!(
                self.elm
                    .request(&format!("01{key:02X}"), 0x01, 2_000)
                    .status,
                ElmStatus::NoData | ElmStatus::Negative
            )
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use caruspex_link::Transport;
    use serde_json::Value;

    use super::super::tests::Collect;
    use super::super::{Job, Worker};
    use crate::settings::AppSettings;

    /// A car on the K-line with engine speed and coolant. The line fails
    /// with every question for the air mass; it refuses every other value,
    /// and answers nothing with the ignition off.
    struct FewValues {
        off: Arc<AtomicBool>,
        answer: Vec<u8>,
    }

    impl Transport for FewValues {
        fn write(&mut self, data: &[u8]) -> bool {
            let line = String::from_utf8_lossy(data).trim().to_string();
            let answer = match line.as_str() {
                "ATZ" | "ATI" => "ELM327 v1.5".to_string(),
                "ATRV" => "12.4V".to_string(),
                "ATDPN" => "4".to_string(),
                "ATDP" => "ISO 14230-4 (KWP 5BAUD)".to_string(),
                l if l.starts_with("AT") => "OK".to_string(),
                _ if self.off.load(Ordering::SeqCst) => "NO DATA".to_string(),
                "0100" => "410000000000".to_string(),
                "010C" => "410C0C80".to_string(),
                "0105" => "410548".to_string(),
                "0110" => "BUS ERROR".to_string(),
                l if l.len() == 4 && l.starts_with("01") => "7F0112".to_string(),
                _ => "NO DATA".to_string(),
            };
            self.answer = format!("{answer}\r\r>").into_bytes();
            true
        }
        fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
            std::mem::take(&mut self.answer)
        }
        fn flush_input(&mut self) {}
        fn name(&self) -> String {
            "few values".into()
        }
    }

    fn car() -> (Worker, Arc<Collect>, Arc<AtomicBool>) {
        let off = Arc::new(AtomicBool::new(false));
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings::default());
        worker.handle(Job::OpenTransport {
            transport: Box::new(FewValues {
                off: off.clone(),
                answer: Vec::new(),
            }),
            protocol_order: "4".into(),
        });
        sink.take();
        (worker, sink, off)
    }

    fn missing(sink: &Collect) -> Vec<Value> {
        Collect::named(&sink.take(), "live_missing")
            .iter()
            .map(|e| e["keys"].clone())
            .collect()
    }

    #[test]
    fn a_value_the_car_refuses_twice_is_said_once() {
        let (mut worker, sink, _) = car();
        worker.handle(Job::StartLive(vec![0x0C, 0x2F, 0x05, 0x42]));
        worker.poll_tick();
        assert!(missing(&sink).is_empty());
        worker.poll_tick();
        assert_eq!(missing(&sink), [serde_json::json!([0x2F, 0x42])]);
        worker.poll_tick();
        worker.poll_tick();
        assert!(missing(&sink).is_empty());
        // Asked for again by hand: the first refusal is enough.
        worker.handle(Job::StartLive(vec![0x2F, 0x0C]));
        worker.poll_tick();
        assert_eq!(missing(&sink), [serde_json::json!([0x2F])]);
    }

    /// Issue 485: a Renault of 2010 refuses 0142, and the start page showed
    /// no voltage although the adapter measures one.
    #[test]
    fn a_car_without_its_voltage_gets_the_one_of_the_adapter() {
        let (mut worker, sink, _) = car();
        let told = |worker: &mut Worker, pids: Vec<i32>| {
            worker.handle(Job::StartLive(pids));
            sink.take();
            worker.poll_tick();
            worker.poll_tick();
            Collect::named(&sink.take(), "adapter_voltage")
        };
        assert!(told(&mut worker, vec![0x0C, 0x05]).is_empty());
        // Once in five seconds, not in every round.
        let events = told(&mut worker, vec![0x0C, 0x42]);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["volts"], 12.4);
    }

    #[test]
    fn a_disturbed_line_says_nothing_about_the_car() {
        let (mut worker, sink, _) = car();
        worker.handle(Job::StartLive(vec![0x0C, 0x10]));
        for _ in 0..6 {
            worker.poll_tick();
        }
        assert!(missing(&sink).is_empty());
    }

    #[test]
    fn a_round_without_any_value_counts_only_while_the_car_is_awake() {
        let (mut worker, sink, off) = car();
        off.store(true, Ordering::SeqCst);
        worker.handle(Job::StartLive(vec![0x0C, 0x2F]));
        for _ in 0..5 {
            worker.poll_tick();
        }
        assert!(missing(&sink).is_empty());
        off.store(false, Ordering::SeqCst);
        worker.handle(Job::StartLive(vec![0x2F, 0x42]));
        for _ in 0..3 {
            worker.poll_tick();
        }
        let said: Vec<Value> = missing(&sink)
            .iter()
            .flat_map(|keys| keys.as_array().unwrap().clone())
            .collect();
        assert_eq!(said, [0x2F, 0x42]);
    }

    #[test]
    fn a_manufacturer_value_the_car_does_not_have_is_said_by_its_key() {
        let (mut worker, sink, _) = car();

        let key = caruspex_record::built_in_packs()[0].key;
        worker.handle(Job::StartLive(vec![0x0C]));
        worker.handle(Job::StartCustomPoll(vec![key]));
        for _ in 0..6 {
            worker.poll_tick();
        }
        assert_eq!(missing(&sink), [serde_json::json!([key])]);
    }
}
