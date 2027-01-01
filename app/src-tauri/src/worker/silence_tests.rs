// A simulated car on 29-bit CAN whose engine answers no question of its own
// for a while after every request to all units, as measured on a Fiat Doblo
// (issue 427): 5.2 s or more, the body computer answers at once. The clock is set by
// the simulated car alone: every line to the adapter takes its time on it, so
// the tests do not depend on how fast the computer is.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use caruspex_link::Transport;
use caruspex_record::{CustomPid, USER_KEY_BASE};
use serde_json::Value;

use super::tests::Collect;
use super::*;

const BOOST: i32 = USER_KEY_BASE;
const OIL: i32 = USER_KEY_BASE + 1;
const BATTERY: i32 = USER_KEY_BASE + 2;
const ABSENT: i32 = USER_KEY_BASE + 3;
const UNKNOWN: i32 = USER_KEY_BASE + 4;
/// The engine does not know this one.
const UNKNOWN_ENGINE: i32 = USER_KEY_BASE + 5;
/// From here on more of the engine.
const MORE: i32 = USER_KEY_BASE + 10;
const RPM: i32 = 0x0C;

const ENGINE: &str = "DA10F1";
const ALL: &str = "DB33F1";

/// As measured on the real car.
const SILENCE: Duration = ms(5600);

/// How long the adapter takes for a setting, an answer and none.
#[derive(Clone, Copy)]
struct Pace(Duration, Duration, Duration);
const USB: Pace = Pace(ms(5), ms(40), ms(200));
/// Over Bluetooth with an old clone.
const SLOW: Pace = Pace(ms(100), ms(400), ms(800));

/// When a request went out, to which header and what.
type Sent = Arc<Mutex<Vec<(Instant, String, String)>>>;

struct Doblo {
    /// In milliseconds.
    silence: Arc<AtomicU64>,
    pace: Pace,
    header: String,
    /// The answers name their sender.
    senders: bool,
    asked_all: Option<Instant>,
    answer: Vec<u8>,
    sent: Sent,
}

impl Transport for Doblo {
    fn write(&mut self, data: &[u8]) -> bool {
        let line = String::from_utf8_lossy(data).trim().to_string();
        if let Some(header) = line.strip_prefix("ATSH") {
            self.header = header.trim().to_string();
        }
        let now = clock::now();
        let request = !line.starts_with("AT") && !line.starts_with("ST");
        if request {
            let sent = (now, self.header.clone(), line.clone());
            self.sent.lock().unwrap().push(sent);
        }
        let silent = self
            .asked_all
            .is_some_and(|t| now.duration_since(t) < ms(self.silence.load(Ordering::Relaxed)));
        let answer = match (self.header.as_str(), line.as_str()) {
            (_, "ATZ" | "ATI") => "ELM327 v2.3",
            (_, "ATDPN") => "7",
            (_, "ATDP") => "ISO 15765-4 (CAN 29/500)",
            (_, l) if l.starts_with("AT") => "OK",
            (_, l) if l.starts_with("ST") => "?",
            (ENGINE, _) if silent => "NO DATA",
            ("DA10F1", "2218E4") => "6218E43C",
            ("DA10F1", "2218E2") => "6218E250",
            ("DA10F1", l) if l.starts_with("2218F") => &format!("62{}50", &l[2..6]),
            ("DA40F1", "221004") => "6210047B",
            ("DA10F1" | "DA40F1" | "DA99F1", _) => "NO DATA",
            (_, "0100") => "4100983B0011",
            (_, "07") => "4700",
            (_, l) if l.starts_with("010C") => "410C0FA0",
            _ => "NO DATA",
        };
        match line.as_str() {
            "ATH1" => self.senders = true,
            "ATH0" | "ATZ" => self.senders = false,
            _ => {}
        }
        let data = request && answer != "NO DATA" && self.senders;
        let answer = if data {
            let unit = if self.header == "DA40F1" { "40" } else { "10" };
            format!("18DAF1{unit}{:02X}{answer}", answer.len() / 2)
        } else {
            answer.to_string()
        };
        let took = match answer.as_str() {
            "NO DATA" => self.pace.2,
            _ if request => self.pace.1,
            _ => self.pace.0,
        };
        clock::set(Some(now + took));
        if request && !self.header.starts_with("DA") {
            self.asked_all = Some(now);
        }
        self.answer = format!("{answer}\r\r>").into_bytes();
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.answer)
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "doblo".into()
    }
}

struct Car {
    worker: Worker,
    sink: Arc<Collect>,
    sent: Sent,
    silence: Arc<AtomicU64>,
}

impl Drop for Car {
    fn drop(&mut self) {
        clock::set(None);
    }
}

fn car(silence: Duration, pace: Pace) -> Car {
    clock::set(Some(Instant::now()));
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.elm.set_clock(clock::now);
    worker.apply_settings(AppSettings {
        watch_faults: true,
        ..AppSettings::default()
    });
    let pid = |key, unit: &str, request: &str| CustomPid {
        key,
        name: request.into(),
        request: request.into(),
        header: format!("18DA{unit}F1"),
        equation: "A".into(),
        ..CustomPid::default()
    };
    let mut pids = vec![
        pid(BOOST, "10", "2218E4"),
        pid(OIL, "10", "2218E2"),
        pid(BATTERY, "40", "221004"),
        pid(ABSENT, "99", "221234"),
        pid(UNKNOWN, "40", "221999"),
        pid(UNKNOWN_ENGINE, "10", "221998"),
    ];
    pids.extend((0..9).map(|i| pid(MORE + i, "10", &format!("2218F{i}"))));
    *worker.user_pids.lock().unwrap() = pids;
    let sent = Sent::default();
    let silence = Arc::new(AtomicU64::new(silence.as_millis() as u64));
    worker.handle(Job::OpenTransport {
        transport: Box::new(Doblo {
            silence: silence.clone(),
            pace,
            header: String::new(),
            senders: false,
            asked_all: None,
            answer: Vec::new(),
            sent: sent.clone(),
        }),
        protocol_order: "7".into(),
    });
    assert!(worker.elm.can_29bit());
    sink.take();
    sent.lock().unwrap().clear();
    Car {
        worker,
        sink,
        sent,
        silence,
    }
}

impl Car {
    fn measure(&mut self, pids: &[i32], custom: &[i32]) {
        self.worker.handle(Job::StartLive(pids.to_vec()));
        self.worker.handle(Job::StartCustomPoll(custom.to_vec()));
    }
    fn run(&mut self, time: Duration) -> Vec<Value> {
        Collect::live_rows(&self.run_events(time))
    }
    /// The values the page is told to take off the screen.
    fn missing(&mut self, time: Duration) -> Vec<Value> {
        let said = Collect::named(&self.run_events(time), "live_missing");
        let keys = said.iter().map(|e| e["keys"].as_array().unwrap().clone());
        keys.flatten().collect()
    }
    /// The loop as the worker thread runs it.
    fn run_events(&mut self, time: Duration) -> Vec<(String, Value)> {
        let end = clock::now() + time;
        while clock::now() < end {
            self.worker.run_due_timers();
            let next = match self.worker.next_deadline() {
                Some(clock::WorkerInstant::Real(t)) => t.min(end),
                _ => end,
            };
            clock::set(Some(next.max(clock::now())));
        }
        self.worker.send_waiting();
        self.sink.take()
    }
    /// When this went to that address since the last call of `forget_sent`.
    fn asked(&self, header: &str, request: &str) -> Vec<Instant> {
        let sent = self.sent.lock().unwrap();
        sent.iter()
            .filter(|(_, h, l)| h == header && l.starts_with(request))
            .map(|(t, _, _)| *t)
            .collect()
    }
    fn forget_sent(&self) {
        self.sent.lock().unwrap().clear();
    }
}

/// The longest time between two of these.
fn longest_gap(times: &[Instant]) -> Duration {
    let gaps = times.windows(2).map(|t| t[1] - t[0]);
    gaps.max().expect("asked twice")
}

/// How long after `from` the first of these came.
fn first_after(times: &[Instant], from: Instant) -> Duration {
    *times.iter().find(|&&t| t > from).expect("asked again") - from
}

fn of(rows: &[Value], key: i32) -> Vec<&Value> {
    rows.iter().filter(|r| r["pid"] == key).collect()
}

fn values(rows: &[Value], key: i32) -> usize {
    let empty = |r: &&&Value| r["text"].as_str().unwrap_or_default().is_empty();
    of(rows, key).iter().filter(empty).count()
}

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// With the time measured on the real car.
#[test]
fn values_of_an_engine_that_is_silent_for_five_seconds_come_when_chosen_alone() {
    let mut car = car(SILENCE, USB);
    // Chosen beside a standard value: a sentence instead of an empty line.
    car.measure(&[RPM], &[BOOST, OIL, BATTERY]);
    let rows = car.run(ms(4000));
    assert!(values(&rows, RPM) > 3, "{rows:?}");
    assert!(values(&rows, BATTERY) > 3, "{rows:?}");
    for key in [BOOST, OIL] {
        assert_eq!(values(&rows, key), 0);
        let said = of(&rows, key);
        assert!(!said.is_empty());
        let reason = said[0]["reason"].as_str().unwrap().to_lowercase();
        assert!(reason.contains("standard"), "{reason}");
    }
    // Alone they come, as soon as the engine speaks again.
    car.measure(&[], &[BOOST, OIL]);
    assert_eq!(values(&car.run(ms(5000)), BOOST), 0);
    let rows = car.run(ms(2500));
    assert!(values(&rows, BOOST) > 3, "{rows:?}");
    assert!(values(&rows, OIL) > 3);
}

#[test]
fn a_known_silent_unit_gets_one_question_and_is_then_left_alone() {
    let mut car = car(SILENCE, USB);
    car.measure(&[], &[BOOST, OIL]);
    assert!(values(&car.run(ms(8000)), BOOST) > 0);
    // The next requests to all: two looks for fault codes.
    car.forget_sent();
    let rows = car.run(ms(70_000));
    let looks = car.asked(ALL, "");
    assert_eq!(looks.len(), 2);
    assert_eq!(car.asked(ALL, "07"), looks);
    let asked = car.asked(ENGINE, "");
    for &look in &looks {
        let after: Vec<Duration> = asked
            .iter()
            .filter(|&&t| t > look)
            .map(|&t| t - look)
            .collect();
        assert!(after[0] < ms(500), "{:?}", after[0]);
        // Then it goes on as soon as the engine speaks again, not later.
        assert!(
            (SILENCE..silence::WINDOW + ms(200)).contains(&after[1]),
            "{:?}",
            after[1]
        );
    }
    // Nothing is shown for that one, every other brought a value.
    assert_eq!(values(&rows, BOOST), of(&rows, BOOST).len());
    assert_eq!(values(&rows, BOOST) + values(&rows, OIL), asked.len() - 2);
}

#[test]
fn the_look_for_new_faults_comes_as_punctually_as_ever() {
    // Beside an engine that is never silent, and beside this one.
    let gap = |silence| {
        let mut car = car(silence, USB);
        car.measure(&[], &[BOOST]);
        car.run(ms(8000));
        assert_eq!(car.worker.silence.silent(), !silence.is_zero());
        // Due in the middle of the silence, when nothing else is asked.
        car.worker.watch.every = ms(3000);
        car.run(ms(3000));
        car.forget_sent();
        car.run(ms(30_000));
        longest_gap(&car.asked(ALL, "07"))
    };
    let (ever, now) = (gap(Duration::ZERO), gap(SILENCE));
    assert!(ever >= ms(3000));
    // Within one interval of the live loop.
    assert!(now <= ever + ms(20), "{now:?} {ever:?}");
}

#[test]
fn a_silent_unit_does_not_slow_the_standard_values() {
    let mut car = car(SILENCE, USB);
    car.measure(&[RPM], &[BOOST, OIL]);
    car.run(ms(4000));
    car.forget_sent();
    let rows = car.run(ms(40_000));
    // It is asked now and then, not in every other round.
    let asked = car.asked(ENGINE, "2218E4");
    assert!((3..=4).contains(&asked.len()), "{}", asked.len());
    assert!(asked.windows(2).all(|t| t[1] - t[0] >= ms(10_000)));
    // The standard values fill the whole time in between.
    let standard = car.asked(ALL, "010C");
    for pair in asked.windows(2) {
        let between = standard.iter().filter(|&&t| pair[0] < t && t < pair[1]);
        assert!(between.count() > 100);
    }
    assert!(!of(&rows, BOOST).is_empty());
    // Once it was heard alone, the sentence says so for certain.
    let unsure = of(&rows, BOOST)[0]["reason"].clone();
    car.measure(&[], &[BOOST]);
    car.run(ms(8000));
    car.measure(&[RPM], &[BOOST]);
    let rows = car.run(ms(2000));
    let said = of(&rows, BOOST);
    assert!(!said.is_empty());
    assert_ne!(said.last().unwrap()["reason"], unsure);
}

/// Other cars: exactly the questions of before, in the order of before. Also
/// over a slow adapter, and when the unit stays silent about one value.
#[test]
fn a_unit_that_answers_is_asked_as_always() {
    for pace in [USB, SLOW] {
        let mut car = car(Duration::ZERO, pace);
        car.worker.watch.every = Duration::from_secs(3600);
        car.measure(&[RPM], &[BOOST, UNKNOWN, BATTERY]);
        car.run(ms(120_000));
        let sent = car.sent.lock().unwrap().clone();
        let sent: Vec<&str> = sent
            .iter()
            .map(|(_, _, l)| l.get(..4).unwrap_or(l))
            .collect();
        assert_eq!(sent[0], "07");
        let round = ["2218", "2219", "2210", "010C"];
        assert!(sent.len() > 40, "{}", sent.len());
        for (i, line) in sent[1..].iter().enumerate() {
            assert_eq!(*line, round[i % 4], "{i}");
        }
        assert!(!car.worker.silence.silent());
        let rows = Collect::live_rows(&car.sink.take());
        assert!(
            rows.iter()
                .all(|r| r["reason"].as_str().unwrap_or_default().is_empty())
        );
    }
}

/// The same without standard values, when the looks for fault codes are the
/// only requests to all.
#[test]
fn a_slow_adapter_makes_no_unit_a_silent_one() {
    let mut car = car(Duration::ZERO, SLOW);
    car.measure(&[], &[UNKNOWN, BATTERY]);
    car.run(ms(120_000));
    assert!(!car.worker.silence.silent());
    assert!(car.asked(ALL, "07").len() > 2);
    let (unknown, battery) = (car.asked("DA40F1", "2219"), car.asked("DA40F1", "2210"));
    assert_eq!(unknown.len(), battery.len());
    // The look, the way to the address and back, and one round.
    assert!(
        longest_gap(&battery) < ms(4000),
        "{:?}",
        longest_gap(&battery)
    );
}

/// It missed its first questions for another reason, such as the ignition:
/// that must not leave it waiting for good.
#[test]
fn a_unit_wrongly_taken_for_silent_is_asked_as_always_again() {
    let mut car = car(SILENCE, USB);
    car.measure(&[], &[BOOST]);
    car.run(ms(8000));
    assert!(car.worker.silence.silent());
    // From now on the engine answers at once. The next look shows it.
    car.silence.store(0, Ordering::Relaxed);
    car.run(ms(30_000));
    assert!(!car.worker.silence.silent());
    car.forget_sent();
    car.run(ms(40_000));
    let look = car.asked(ALL, "07")[0];
    let asked = car.asked(ENGINE, "");
    assert!(first_after(&asked, look) < ms(500));
    assert!(longest_gap(&asked) < ms(500), "{:?}", longest_gap(&asked));
}

/// "All values" takes off what the car does not deliver after two rounds.
/// The values of a silent engine it does deliver, when they are asked alone.
#[test]
fn values_of_a_silent_engine_stay_on_the_page_of_all_values() {
    for pace in [USB, SLOW] {
        for custom in [&[BOOST][..], &[BOOST, OIL, BATTERY]] {
            let mut car = car(SILENCE, pace);
            for pids in [&[RPM][..], &[], &[RPM]] {
                car.measure(pids, custom);
                let gone = car.missing(ms(70_000));
                assert!(gone.is_empty(), "{gone:?} {pids:?} {custom:?}");
            }
            assert!(car.worker.silence.silent());
            // No request to all just to find out: it would start the silence.
            assert!(car.asked(ALL, "0100").is_empty());
        }
    }
}

/// So many values of the engine over a slow adapter that it speaks again before
/// a round is over: the last one comes, that the first one does not says nothing.
#[test]
fn a_long_round_takes_no_value_of_a_silent_engine_off() {
    let mut car = car(SILENCE, SLOW);
    let mut custom = vec![BOOST];
    custom.extend((0..9).map(|i| MORE + i));
    car.measure(&[RPM], &custom);
    let events = car.run_events(ms(120_000));
    assert!(Collect::named(&events, "live_missing").is_empty());
    let rows = Collect::live_rows(&events);
    assert!(values(&rows, MORE + 8) > 3);
    assert_eq!(values(&rows, BOOST), 0);
}

#[test]
fn what_the_car_does_not_have_is_still_taken_off() {
    // One value the unit does not know, beside standard values and alone.
    for pids in [&[RPM][..], &[]] {
        let mut car = car(SILENCE, USB);
        car.measure(pids, &[UNKNOWN, BATTERY]);
        assert_eq!(car.missing(ms(4000)), [UNKNOWN]);
    }
    // One the silent engine does not know, once it speaks.
    let mut car = car(SILENCE, USB);
    car.measure(&[], &[BOOST, UNKNOWN_ENGINE]);
    assert!(car.missing(ms(5000)).is_empty());
    assert_eq!(car.missing(ms(60_000)), [UNKNOWN_ENGINE]);
    // Nobody at that address: beside standard values it looks like a silent
    // unit, alone it shows.
    car.measure(&[RPM], &[ABSENT]);
    assert!(car.missing(ms(60_000)).is_empty());
    car.measure(&[], &[ABSENT]);
    assert_eq!(car.missing(ms(60_000)), [ABSENT]);
}

/// Nobody at that address: read alone it says nothing about a silence.
#[test]
fn a_unit_that_is_not_there_is_no_silent_one() {
    let mut car = car(SILENCE, USB);
    car.measure(&[], &[ABSENT, BATTERY]);
    let rows = car.run(ms(10_000));
    assert!(of(&rows, ABSENT).is_empty(), "{rows:?}");
    assert!(values(&rows, BATTERY) > 5);
    car.measure(&[RPM], &[ABSENT, BATTERY]);
    let rows = car.run(ms(4000));
    assert!(of(&rows, ABSENT).is_empty(), "{rows:?}");
    // The next connection may be another car.
    assert!(car.worker.silence.known() > 0);
    car.worker.silence.forget();
    assert_eq!(car.worker.silence.known(), 0);
}
