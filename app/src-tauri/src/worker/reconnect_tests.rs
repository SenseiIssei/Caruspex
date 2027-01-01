// A Wi-Fi adapter that goes away and comes back, played by the demo car
// behind a TCP port of this computer.
use std::io::Write;
use std::net::TcpListener;
use std::thread::JoinHandle;

use caruspex_link::socket_read::{nothing_yet, read_within};

use super::tests::{Collect, KeptCar, new_codes, quick_demo, wait_for};
use super::*;

const PATIENCE: Duration = Duration::from_secs(20);
/// More tries than fit into `PATIENCE`: a slow computer must not run out of
/// them before the adapter is back.
const ENOUGH_TRIES: [u64; 100] = [250; 100];

/// The adapter while it is in range.
struct Adapter {
    port: u16,
    away: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Adapter {
    /// `port` 0 takes any free one.
    fn in_range(port: u16) -> Self {
        Self::in_front_of(port, quick_demo)
    }

    /// The same in front of the car `plug` gives, asked per connection.
    fn in_front_of(port: u16, plug: impl Fn() -> Box<dyn Transport> + Send + 'static) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", port)).expect("port is free");
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let away = Arc::new(AtomicBool::new(false));
        let gone = away.clone();
        let thread = std::thread::spawn(move || {
            while !gone.load(Ordering::SeqCst) {
                let Ok((mut socket, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                };
                socket.set_nonblocking(false).unwrap();
                let mut car = plug();
                let mut buffer = [0u8; 256];
                while !gone.load(Ordering::SeqCst) {
                    match read_within(&mut socket, &mut buffer, 5) {
                        Ok(0) => break,
                        Ok(n) => {
                            car.write(&buffer[..n]);
                        }
                        Err(e) if nothing_yet(&e) => {}
                        Err(_) => break,
                    }
                    let answer = car.read(1);
                    if !answer.is_empty() && socket.write_all(&answer).is_err() {
                        break;
                    }
                }
            }
        });
        Self {
            port,
            away,
            thread: Some(thread),
        }
    }

    /// Out of range: the connection breaks and nobody listens any more.
    fn leaves(mut self) -> u16 {
        self.away.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
        self.port
    }
}

/// Connected and everything read: the last event of that is the end of
/// "busy", after the supported PIDs.
fn everything_read(sink: &Collect) -> bool {
    let until = Instant::now() + PATIENCE;
    while Instant::now() < until {
        let done = {
            let events = sink.0.lock().unwrap();
            let after = events.iter().position(|(e, _)| e == "supported_pids");
            after.is_some_and(|i| events[i..].iter().any(|(e, _)| e == "busy"))
        };
        if done {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

/// Waits for an event. If it never comes, the log tells what the tries met.
fn comes(sink: &Collect, name: &str) {
    if wait_for(sink, name, 1, PATIENCE) {
        return;
    }
    let events = sink.take();
    let seen: Vec<String> = events
        .iter()
        .filter(|(event, _)| event != "live_values")
        .map(|(event, payload)| match payload["line"].as_str() {
            Some(line) => line.to_string(),
            None => format!("[{event}] {payload}"),
        })
        .collect();
    let from = seen.len().saturating_sub(120);
    panic!("no \"{name}\", but:\n{}", seen[from..].join("\n"));
}

fn worker_with_pauses(pauses: &[u64]) -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.reconnect_pauses = pauses.to_vec();
    // The minute between the later tries, as short as the last pause.
    if let Some(&last) = pauses.last() {
        worker.reconnect_repeat_ms = last;
    }
    (worker, sink)
}

fn over_wifi(port: u16) -> Job {
    Job::OpenTcp {
        host: "127.0.0.1".into(),
        port: i32::from(port),
        protocol_order: "6".into(),
    }
}

#[test]
fn a_wifi_adapter_that_comes_back_is_connected_again() {
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(wait_for(&sink, "supported_pids", 1, PATIENCE));
    let first = sink.take();
    assert_eq!(Collect::named(&first, "connected")[0]["again"], false);

    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    let adapter = Adapter::in_range(port);
    comes(&sink, "supported_pids");
    let events = sink.take();
    let connected = Collect::named(&events, "connected");
    assert_eq!(connected.len(), 1, "{events:?}");
    assert_eq!(connected[0]["again"], true);
    // The way and the protocol are the ones from before.
    assert_eq!(connected[0]["route"]["device"], format!("127.0.0.1:{port}"));
    assert_eq!(connected[0]["route"]["protocol"], "6");
    // One loss, one message; the tries themselves are no failures.
    assert_eq!(Collect::named(&events, "closed").len(), 1);
    assert!(Collect::named(&events, "failed").is_empty());

    // Gone again right away: tried again from the first short pause.
    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    let events = sink.take();
    let closed = Collect::named(&events, "closed");
    assert_eq!(closed.len(), 1);
    assert!(closed[0]["lost"].as_str().unwrap().contains("Caruspex"));
    assert!(logged(&events, "Neuer Verbindungsversuch in 1 Sekunden.") == 1);
    let adapter = Adapter::in_range(port);
    comes(&sink, "connected");
    let events = sink.take();
    let connected = Collect::named(&events, "connected");
    assert_eq!(connected.len(), 1, "{events:?}");
    assert_eq!(connected[0]["again"], true);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

#[test]
fn an_adapter_that_stays_away_keeps_being_tried_every_minute() {
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[20, 40]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();
    adapter.leaves();
    let seen = wait_for_log(&sink, KEEPS_TRYING);
    std::thread::sleep(Duration::from_millis(300));
    let mut seen = seen;
    seen.extend(sink.take());
    // Only the loss itself is told, the tries go on.
    let closed = Collect::named(&seen, "closed");
    assert_eq!(closed.len(), 1, "{seen:?}");
    assert!(!closed[0]["lost"].as_str().unwrap().is_empty());
    assert!(Collect::named(&seen, "connected").is_empty());
    assert!(Collect::named(&seen, "failed").is_empty());
    assert!(Collect::named(&seen, "busy").is_empty(), "{seen:?}");
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn connecting_or_disconnecting_by_hand_ends_the_tries() {
    for by_hand in [
        Job::Close,
        Job::OpenTransport {
            transport: quick_demo(),
            protocol_order: "6".into(),
        },
    ] {
        let adapter = Adapter::in_range(0);
        let (mut worker, _sink) = worker_with_pauses(&[60_000]);
        worker.handle(over_wifi(adapter.port));
        assert!(worker.elm.connected());
        adapter.leaves();
        let until = Instant::now() + PATIENCE;
        while worker.elm.connected() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
            worker.handle(Job::StopVoltagePoll);
            worker.link_tick();
        }
        // Something harmless does not end them.
        worker.handle(Job::StopVoltagePoll);
        assert!(worker.reconnect.is_some() && worker.reconnect_timer.active);
        worker.handle(by_hand);
        assert!(worker.reconnect.is_none() && !worker.reconnect_timer.active);
    }
}

#[test]
fn a_try_makes_room_for_a_connection_by_hand() {
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[50]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(wait_for(&sink, "supported_pids", 1, PATIENCE));
    sink.take();
    let port = adapter.leaves();
    // Now something takes the connection and never says a word: the try
    // would wait many seconds for the adapter's name.
    let silent = TcpListener::bind(("127.0.0.1", port)).unwrap();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    let (_open, _) = silent.accept().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let started = Instant::now();
    handle.send(Job::OpenTransport {
        transport: quick_demo(),
        protocol_order: "6".into(),
    });
    assert!(wait_for(&sink, "connected", 1, PATIENCE));
    let took = started.elapsed();
    assert!(took < Duration::from_secs(3), "took {took:?}");
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected")[0]["again"], false);
    assert!(Collect::named(&events, "failed").is_empty(), "{events:?}");
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn a_panic_in_a_try_leaves_nothing_of_it_behind() {
    let (mut worker, sink) = worker_with_pauses(&[60_000]);
    let ran = worker.guarded(|worker| {
        // Where `reconnect_tick` stands while it opens the adapter.
        worker.reconnect_timer.start();
        *worker.trying.lock().unwrap() = true;
        worker.coming_back = true;
        worker.quiet = Some(None);
        worker.prefer_protocol = "6".into();
        panic!("a decoder bug on a malformed reply");
    });
    assert!(!ran);
    assert!(!worker.reconnect_timer.active);
    assert!(!*worker.trying.lock().unwrap());
    assert!(!worker.coming_back && worker.prefer_protocol.is_empty());
    sink.take();
    // The next failure is told again, not swallowed.
    worker.handle(over_wifi(1));
    let events = sink.take();
    assert_eq!(Collect::named(&events, "failed").len(), 1, "{events:?}");
}

/// Live values and the watch over a break: the page asks for the same values
/// again (state/liveRun.ts), and the watch goes on beside them.
#[test]
fn the_fault_watch_goes_on_with_the_live_values_after_a_break() {
    let clock = caruspex_demo::DemoClock::new(20.0);
    let car = KeptCar::new(&clock);
    let plugged = |car: &KeptCar| {
        let car = car.clone();
        move || Box::new(car.clone()) as Box<dyn Transport>
    };
    let values = || Job::StartLive(vec![0x0C, 0x0D]);
    // The live values that came in after the car was asked for its codes.
    let both_go_on = |sink: &Collect| {
        assert!(wait_for(sink, "live_values", 1, PATIENCE));
        sink.take();
        assert!(wait_for(sink, "live_values", 25, PATIENCE));
        let events = sink.take();
        let asked = Collect::named(&events, "log_line")
            .iter()
            .filter(|l| l["line"].as_str().is_some_and(|l| l.contains("> 07 ")))
            .count();
        assert!(asked > 0, "{events:?}");
        events
    };

    let adapter = Adapter::in_front_of(0, plugged(&car));
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    worker.apply_settings(AppSettings {
        watch_faults: true,
        ..AppSettings::default()
    });
    worker.watch.every = Duration::from_millis(100);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    handle.send(Job::ReadDetails);
    handle.send(Job::ClearFaults);
    handle.send(values());
    assert!(new_codes(&both_go_on(&sink)).is_empty());
    clock.advance(200.0);
    assert!(wait_for(&sink, "new_faults", 1, PATIENCE));
    assert_eq!(new_codes(&sink.take()), ["P0300"]);

    // The lean mixture comes back while the link is gone.
    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    let mut seen = sink.take();
    clock.advance(60.0);
    let adapter = Adapter::in_front_of(port, plugged(&car));
    comes(&sink, "connected");
    handle.send(values());
    handle.send(Job::ReadDetails);
    assert!(everything_read(&sink));
    assert!(wait_for(&sink, "live_values", 1, PATIENCE));
    seen.extend(sink.take());
    assert_eq!(Collect::named(&seen, "connected")[0]["again"], true);
    seen.extend(both_go_on(&sink));
    assert_eq!(new_codes(&seen), ["P0171"], "only the one from the gap");

    // And a later one is reported beside the known ones, once.
    car.answers_07(Some("7E8084703030001710442"));
    assert!(wait_for(&sink, "new_faults", 1, PATIENCE));
    let mut later = sink.take();
    later.extend(both_go_on(&sink));
    assert_eq!(new_codes(&later), ["P0442"]);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

// --- Tries every minute, a car that does not answer, and a car that stops answering ---

/// The demo car, with switches for an ignition that is off: the adapter
/// answers, the car says NO DATA to everything. And for one value the car
/// never supports (0142 on the 1999 Ford E-350, 0122 on the demo car),
/// which is NO DATA while the other values answer.
#[derive(Clone)]
struct SwitchedCar {
    car: Arc<Mutex<Box<dyn Transport>>>,
    ignition_off: Arc<AtomicBool>,
    without_0122: bool,
    pending: Vec<u8>,
}

impl SwitchedCar {
    fn new(ignition_off: &Arc<AtomicBool>, without_0122: bool) -> Self {
        Self {
            car: Arc::new(Mutex::new(quick_demo())),
            ignition_off: ignition_off.clone(),
            without_0122,
            pending: Vec::new(),
        }
    }
}

impl Transport for SwitchedCar {
    fn write(&mut self, data: &[u8]) -> bool {
        let command: Vec<u8> = data
            .iter()
            .copied()
            .filter(|b| !b.is_ascii_whitespace())
            .map(|b| b.to_ascii_uppercase())
            .collect();
        let obd = command.first().is_some_and(u8::is_ascii_digit);
        let unsupported = self.without_0122 && command == b"0122";
        if obd && (self.ignition_off.load(Ordering::SeqCst) || unsupported) {
            self.pending = b"NO DATA\r\r>".to_vec();
            return true;
        }
        self.car.lock().unwrap().write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if !self.pending.is_empty() {
            return std::mem::take(&mut self.pending);
        }
        self.car.lock().unwrap().read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.pending.clear();
        self.car.lock().unwrap().flush_input();
    }
    fn name(&self) -> String {
        "switched car".into()
    }
}

fn log_texts(events: &[(String, Value)]) -> Vec<String> {
    Collect::named(events, "log_line")
        .iter()
        .filter_map(|l| l["line"].as_str().map(str::to_string))
        .collect()
}

fn logged(events: &[(String, Value)], text: &str) -> usize {
    log_texts(events)
        .iter()
        .filter(|l| l.contains(text))
        .count()
}

/// Waits until the log holds `text`, and gives everything seen until then.
fn wait_for_log(sink: &Collect, text: &str) -> Vec<(String, Value)> {
    let until = Instant::now() + PATIENCE;
    let mut seen = Vec::new();
    while Instant::now() < until {
        seen.extend(sink.take());
        if logged(&seen, text) > 0 {
            return seen;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("not in the log: {text}\n{}", log_texts(&seen).join("\n"));
}

const KEEPS_TRYING: &str = "Caruspex versucht es weiter, alle";
const WAITS_FOR_CAR: &str = "Der Adapter ist da, aber das Auto antwortet nicht";
const CAR_QUIET: &str = "Das Auto antwortet nicht mehr";
const CAR_ANSWERS: &str = "Das Auto antwortet wieder";

#[test]
fn an_adapter_that_stays_away_is_tried_again_every_minute() {
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[20, 40]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();
    let port = adapter.leaves();
    let seen = wait_for_log(&sink, KEEPS_TRYING);
    // The loss is told once, the tries are no failures and no new loss.
    assert_eq!(Collect::named(&seen, "closed").len(), 1, "{seen:?}");
    assert!(Collect::named(&seen, "failed").is_empty());
    assert!(Collect::named(&seen, "busy").is_empty(), "{seen:?}");

    // Minutes later, past the tries with growing pauses, it comes back by itself.
    std::thread::sleep(Duration::from_millis(300));
    let adapter = Adapter::in_range(port);
    comes(&sink, "connected");
    let mut events = sink.take();
    std::thread::sleep(Duration::from_millis(200));
    events.extend(sink.take());
    let connected = Collect::named(&events, "connected");
    assert_eq!(connected.len(), 1, "{events:?}");
    assert_eq!(connected[0]["again"], true);
    // Said once, not with every try.
    let mut all = seen;
    all.extend(events);
    assert_eq!(logged(&all, KEEPS_TRYING), 1, "{:?}", log_texts(&all));
    assert_eq!(
        open_tries(&all),
        1,
        "repeated adapter-gone error should be logged once: {:?}",
        log_texts(&all)
    );
    assert!(Collect::named(&all, "closed").len() == 1);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

#[test]
fn the_tries_every_minute_end_when_somebody_disconnects_by_hand() {
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[20, 40]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();
    adapter.leaves();
    wait_for_log(&sink, KEEPS_TRYING);
    handle.send(Job::Close);
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    let stopped = sink.take();
    let rec = Collect::named(&stopped, "reconnecting");
    assert!(rec.iter().any(|e| e["active"] == false), "{stopped:?}");
    std::thread::sleep(Duration::from_millis(300));
    let events = sink.take();
    assert!(Collect::named(&events, "connected").is_empty());
    assert_eq!(logged(&events, "Verbindungsversuch"), 0);
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn an_adapter_that_is_back_without_the_car_is_asked_until_the_car_answers() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&[20, 40]);
    worker.ecu_wait_ms = 100;
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();

    // The adapter goes away, and the ignition is off when it is back.
    ignition_off.store(true, Ordering::SeqCst);
    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(port, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    let seen = wait_for_log(&sink, WAITS_FOR_CAR);
    assert!(Collect::named(&seen, "connected").is_empty(), "{seen:?}");

    // Past the tries with growing pauses: still waiting for the car.
    std::thread::sleep(Duration::from_millis(600));
    let mut seen = seen;
    seen.extend(sink.take());
    assert!(Collect::named(&seen, "connected").is_empty(), "{seen:?}");
    assert_eq!(Collect::named(&seen, "closed").len(), 1, "{seen:?}");
    assert_eq!(logged(&seen, WAITS_FOR_CAR), 1, "{:?}", log_texts(&seen));
    assert_eq!(logged(&seen, KEEPS_TRYING), 0, "{:?}", log_texts(&seen));

    ignition_off.store(false, Ordering::SeqCst);
    comes(&sink, "connected");
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected")[0]["again"], true);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// Live values over Wi-Fi from a car with the switches.
fn live_from_switched_car(
    ignition_off: &Arc<AtomicBool>,
    without_0122: bool,
) -> (Adapter, WorkerHandle, Arc<Collect>) {
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, without_0122)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    worker.car_quiet_after = Duration::from_millis(700);
    worker.quiet_probe_ms = PROBE_PAUSE.as_millis() as u64;
    worker.quiet_times.longest_ms = worker.quiet_probe_ms;
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    handle.send(Job::StartLive(vec![0x0C, 0x0D, 0x05, 0x22]));
    assert!(wait_for(&sink, "live_values", 3, PATIENCE));
    sink.take();
    (adapter, handle, sink)
}

#[test]
fn a_car_that_stops_answering_is_noticed_and_goes_on_when_it_answers_again() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let (adapter, handle, sink) = live_from_switched_car(&ignition_off, false);
    ignition_off.store(true, Ordering::SeqCst);
    let seen = wait_for_log(&sink, CAR_QUIET);
    // The link stayed up: nothing was closed, nothing is tried again.
    assert!(Collect::named(&seen, "closed").is_empty(), "{seen:?}");

    // While quiet: single probes, one value each, about every probe pause.
    sink.take();
    let from = Instant::now();
    std::thread::sleep(PROBE_PAUSE * 4 + PROBE_PAUSE / 2);
    let probes = requests(&sink.take());
    let seconds = from.elapsed().as_secs_f64();
    assert!(!probes.is_empty(), "no probe while quiet");
    assert!(
        probes.len() as f64 <= seconds / PROBE_PAUSE.as_secs_f64() + 1.0,
        "{} probes in {seconds:.1} s: {probes:?}",
        probes.len()
    );
    assert!(
        probes.iter().all(|p| p.len() == 4),
        "a probe asks one value: {probes:?}"
    );

    // The car answers again: full polling resumes at once, not after the
    // next probe pause.
    ignition_off.store(false, Ordering::SeqCst);
    let back = Instant::now();
    let seen = wait_for_log(&sink, CAR_ANSWERS);
    assert!(Collect::named(&seen, "closed").is_empty(), "{seen:?}");
    sink.take();
    assert!(wait_for(&sink, "live_values", 5, PATIENCE));
    let resumed = back.elapsed();
    assert!(
        resumed < PROBE_PAUSE * 3,
        "polling resumed only after {resumed:?}"
    );
    let rounds = requests(&sink.take());
    assert!(
        rounds.iter().any(|r| r.len() > 4),
        "normal rounds ask several values: {rounds:?}"
    );
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

#[test]
fn one_value_the_car_never_supports_does_not_make_it_quiet() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let (adapter, handle, sink) = live_from_switched_car(&ignition_off, true);
    let mut seen = Vec::new();
    let until = Instant::now() + Duration::from_millis(2500);
    while Instant::now() < until {
        seen.extend(sink.take());
        std::thread::sleep(Duration::from_millis(20));
    }
    // A value the car does not support is never asked (override chains
    // resolve requests only to supported PIDs), so it cannot make the car
    // look quiet.
    let asked = requests(&seen);
    assert!(!asked.is_empty(), "{:?}", log_texts(&seen));
    assert!(!asked.iter().any(|r| r.contains("22")), "{asked:?}");
    assert_eq!(logged(&seen, CAR_QUIET), 0, "{:?}", log_texts(&seen));
    assert!(Collect::named(&seen, "live_values").len() > 3);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// Shortened probe pause of the tests (5 seconds in the app).
const PROBE_PAUSE: Duration = Duration::from_millis(1000);

/// The requests of mode 01 in these events, as sent ("010C", "010C0D0522").
fn requests(events: &[(String, Value)]) -> Vec<String> {
    log_texts(events)
        .iter()
        .filter_map(|l| l.trim().strip_prefix("> 01"))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(|pids| format!("01{pids}"))
        .collect()
}

// --- The app in the background ---------------------------------------------

/// Tries to open the adapter, as the log shows them.
fn open_tries(events: &[(String, Value)]) -> usize {
    logged(events, "Keine Verbindung zu")
}

/// In the background the planned tries still run; only the repeat every
/// minute waits until the app is back on screen.
#[test]
fn in_the_background_the_planned_tries_still_run_and_the_repeat_waits_for_the_screen() {
    let adapter = Adapter::in_range(0);
    let (mut worker, sink) = worker_with_pauses(&[40, 40, 40]);
    worker.reconnect_repeat_ms = 60;
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();
    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    handle.send(Job::SetForeground(false));

    // The 3 planned tries run in the background, then it pauses; the repeated
    // adapter-gone error is logged only once.
    let mut seen = Vec::new();
    let until = Instant::now() + PATIENCE;
    while logged(&seen, "Neuer Verbindungsversuch") < 3 && Instant::now() < until {
        seen.extend(sink.take());
        std::thread::sleep(Duration::from_millis(10));
    }
    // The third try has to be over before the adapter is back, or it would
    // rightly connect. Windows takes two seconds to refuse a closed port.
    let refused = if cfg!(windows) { 3000 } else { 120 };
    std::thread::sleep(Duration::from_millis(refused));
    seen.extend(sink.take());
    assert_eq!(
        logged(&seen, "Neuer Verbindungsversuch"),
        3,
        "{:?}",
        log_texts(&seen)
    );
    assert_eq!(
        open_tries(&seen),
        1,
        "same error should be logged once: {:?}",
        log_texts(&seen)
    );

    // No every-minute repeat runs while still in the background.
    std::thread::sleep(Duration::from_millis(350));
    let quiet = sink.take();
    assert_eq!(open_tries(&quiet), 0, "{:?}", log_texts(&quiet));

    // The adapter is back, but the repeat still waits for the screen.
    let adapter = Adapter::in_range(port);
    std::thread::sleep(Duration::from_millis(300));
    let still = sink.take();
    assert!(Collect::named(&still, "connected").is_empty(), "{still:?}");
    assert_eq!(open_tries(&still), 0, "{:?}", log_texts(&still));

    handle.send(Job::SetForeground(true));
    comes(&sink, "connected");
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected")[0]["again"], true);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// An adapter that comes back during the planned tries reconnects even
/// while the app is in the background (e.g. navigation app in front).
#[test]
fn in_the_background_a_returning_adapter_reconnects_during_the_planned_tries() {
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[80, 80, 80, 80]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();
    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    handle.send(Job::SetForeground(false));
    std::thread::sleep(Duration::from_millis(120));
    let adapter = Adapter::in_range(port);
    comes(&sink, "connected");
    let events = sink.take();
    assert_eq!(Collect::named(&events, "connected")[0]["again"], true);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// Shortened quiet-car times of the tests.
fn short_quiet(worker: &mut Worker) {
    worker.car_quiet_after = Duration::from_millis(500);
    worker.quiet_probe_ms = 200;
    worker.quiet_times = reconnect::QuietTimes {
        ramp: Duration::from_millis(2000),
        longest_ms: 1000,
        stop_after: Duration::from_millis(4000),
    };
}

const STOPPED_QUIET: &str =
    "Die Verbindung wird geschlossen, damit Adapter und Telefon schlafen können";
const STOPPED_WAITING_FOR_CAR: &str = "Caruspex hört auf, weiter zu versuchen";

#[test]
fn a_quiet_car_in_the_background_is_asked_less_and_less_and_then_left_alone() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    short_quiet(&mut worker);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    handle.send(Job::StartLive(vec![0x0C, 0x0D, 0x05]));
    assert!(wait_for(&sink, "live_values", 3, PATIENCE));
    handle.send(Job::SetForeground(false));
    ignition_off.store(true, Ordering::SeqCst);
    wait_for_log(&sink, CAR_QUIET);

    // Early in the background: probes near the short pause.
    sink.take();
    std::thread::sleep(Duration::from_millis(1000));
    let early = requests(&sink.take()).len();
    // Later: fewer probes in the same time.
    std::thread::sleep(Duration::from_millis(1200));
    sink.take();
    std::thread::sleep(Duration::from_millis(1000));
    let later = requests(&sink.take()).len();
    assert!(early >= 2, "{early} probes early");
    assert!(later < early, "{later} probes later, {early} early");

    // After the cutoff the connection is closed, and nothing tries again.
    // The log line comes before "closed", which may already be among them.
    let mut seen = wait_for_log(&sink, STOPPED_QUIET);
    if Collect::named(&seen, "closed").is_empty() {
        assert!(wait_for(&sink, "closed", 1, PATIENCE));
    }
    std::thread::sleep(Duration::from_millis(800));
    seen.extend(sink.take());
    let closed = Collect::named(&seen, "closed");
    assert_eq!(closed.len(), 1, "{seen:?}");
    assert!(closed[0]["lost"].is_null(), "{closed:?}");
    assert!(Collect::named(&seen, "connected").is_empty());
    assert_eq!(logged(&seen, "Verbindungsversuch"), 0);

    // Back on the screen: still closed, until somebody connects.
    handle.send(Job::SetForeground(true));
    ignition_off.store(false, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(500));
    assert!(Collect::named(&sink.take(), "connected").is_empty());
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// A quiet car on screen also slows down, lets the screen turn off, and
/// closes the connection after the cutoff.
#[test]
fn a_quiet_car_in_the_foreground_slows_down_and_stops() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    short_quiet(&mut worker);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    handle.send(Job::StartLive(vec![0x0C, 0x0D, 0x05]));
    assert!(wait_for(&sink, "live_values", 3, PATIENCE));
    ignition_off.store(true, Ordering::SeqCst);
    wait_for_log(&sink, CAR_QUIET);

    // Early: probes near the short pause; later: fewer probes.
    sink.take();
    std::thread::sleep(Duration::from_millis(1000));
    let early = requests(&sink.take()).len();
    std::thread::sleep(Duration::from_millis(1200));
    sink.take();
    std::thread::sleep(Duration::from_millis(1000));
    let later = requests(&sink.take()).len();
    assert!(early >= 2, "{early} probes early");
    assert!(later < early, "{later} probes later, {early} early");

    // After the cutoff the connection is closed, without reconnect tries.
    let mut seen = wait_for_log(&sink, STOPPED_QUIET);
    if Collect::named(&seen, "closed").is_empty() {
        assert!(wait_for(&sink, "closed", 1, PATIENCE));
    }
    std::thread::sleep(Duration::from_millis(500));
    seen.extend(sink.take());
    let closed = Collect::named(&seen, "closed");
    assert_eq!(closed.len(), 1, "{seen:?}");
    assert!(closed[0]["lost"].is_null(), "{closed:?}");
    assert_eq!(logged(&seen, "Verbindungsversuch"), 0);
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// While the car is quiet the screen is allowed to turn off; when the car
/// answers again it counts as measuring again.
#[test]
fn measuring_stops_while_the_car_is_quiet_so_the_screen_can_sleep() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let (mut worker, _sink) = worker_with_pauses(&ENOUGH_TRIES);
    worker.handle(Job::OpenTransport {
        transport: Box::new(SwitchedCar::new(&ignition_off, false)),
        protocol_order: "6".into(),
    });
    worker.car_quiet_after = Duration::ZERO;
    worker.handle(Job::StartLive(vec![0x0C]));
    assert!(worker.measuring());
    worker.note_car_answers(1, true);
    assert!(worker.measuring());
    ignition_off.store(true, Ordering::SeqCst);
    worker.note_car_answers(0, true);
    assert!(worker.car_is_quiet());
    assert!(!worker.measuring(), "quiet car must let the screen sleep");
    ignition_off.store(false, Ordering::SeqCst);
    worker.note_car_answers(1, true);
    assert!(!worker.car_is_quiet());
    assert!(
        worker.measuring(),
        "answering again resumes keeping screen on"
    );
}

/// Reading a supported value first and then starting a measurement with only
/// unsupported values does not call the running car quiet.
#[test]
fn switching_to_unsupported_values_does_not_call_running_car_quiet() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, true)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    worker.car_quiet_after = Duration::from_millis(300);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));

    // First read engine speed (010C), which answers.
    handle.send(Job::StartLive(vec![0x0C]));
    assert!(wait_for(&sink, "live_values", 2, PATIENCE));
    handle.send(Job::StopLive);
    sink.take();

    // Now pick only a value the car does not support (0122).
    handle.send(Job::StartLive(vec![0x22]));
    std::thread::sleep(Duration::from_millis(900));
    let seen = sink.take();
    assert_eq!(logged(&seen, CAR_QUIET), 0, "{:?}", log_texts(&seen));
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// Even if a value answered earlier in the same measurement, asking 0100
/// once before calling the car quiet keeps a running car from counting as
/// quiet.
#[test]
fn a_car_that_still_answers_0100_is_not_called_quiet() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    worker.handle(Job::OpenTransport {
        transport: Box::new(SwitchedCar::new(&ignition_off, true)),
        protocol_order: "6".into(),
    });
    worker.car_quiet_after = Duration::ZERO;
    worker.handle(Job::StartLive(vec![0x22]));
    sink.take();
    worker.note_car_answers(1, true);
    worker.note_car_answers(0, true);
    assert!(!worker.car_is_quiet(), "0100 answered so car is not quiet");
    let seen = sink.take();
    assert_eq!(logged(&seen, CAR_QUIET), 0, "{:?}", log_texts(&seen));
    assert!(
        requests(&seen).iter().any(|r| r.starts_with("0100")),
        "0100 was not probed: {:?}",
        requests(&seen)
    );
}

/// While reconnecting to an adapter whose car does not answer, the pause
/// grows and the tries stop after the cutoff.
#[test]
fn waiting_for_a_quiet_car_during_reconnect_slows_down_and_stops() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&[40, 40, 40]);
    worker.ecu_wait_ms = 120;
    worker.quiet_times = reconnect::QuietTimes {
        ramp: Duration::from_millis(800),
        longest_ms: 600,
        stop_after: Duration::from_millis(1800),
    };
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();

    // Adapter drops and comes back with the ignition off.
    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    ignition_off.store(true, Ordering::SeqCst);
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(port, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    wait_for_log(&sink, "Der Adapter ist da, aber das Auto antwortet nicht");

    let mut seen = Vec::new();
    assert!(
        wait_for_log_quietly(&sink, STOPPED_WAITING_FOR_CAR, &mut seen),
        "reconnect did not stop waiting for quiet car:\n{}",
        log_texts(&seen).join("\n")
    );
    // After stopping, turning the ignition on does not reconnect by itself.
    sink.take();
    ignition_off.store(false, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(500));
    assert!(Collect::named(&sink.take(), "connected").is_empty());
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// The pause after the planned tries is its own, not read off the table.
#[test]
fn the_pause_after_the_planned_tries_is_the_repeat_pause() {
    let (mut worker, _sink) = worker_with_pauses(&reconnect::PAUSES_MS);
    worker.reconnect_repeat_ms = reconnect::REPEAT_MS;
    let planned = reconnect::PAUSES_MS.len();
    assert_eq!(worker.reconnect_pause(0), reconnect::PAUSES_MS[0]);
    assert_eq!(worker.reconnect_pause(planned), reconnect::REPEAT_MS);
    assert_eq!(worker.reconnect_pause(planned + 7), reconnect::REPEAT_MS);
    // Shortened in tests, also when the planned pauses are the production ones.
    worker.reconnect_repeat_ms = 40;
    assert_eq!(worker.reconnect_pause(planned), 40);
}

/// A manufacturer value of the extended session that fails is shown as
/// "unavailable". That row is no answer of the car: when the ignition goes
/// off, the car still counts as quiet, and in the background the
/// connection is closed after the cutoff.
#[test]
fn a_failed_extended_session_value_does_not_keep_the_car_awake() {
    let key = caruspex_record::obdb_packs()
        .iter()
        .flat_map(|p| caruspex_record::obdb_pack_pids(&p.id))
        .find(|p| p.session == 0x03 && p.request == "22114E" && p.header == "7E0")
        .expect("an OBDb soot mass value")
        .key;
    let ignition_off = Arc::new(AtomicBool::new(false));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    short_quiet(&mut worker);
    worker.apply_settings(AppSettings {
        pro_mode: true,
        ..AppSettings::default()
    });
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    handle.send(Job::StartCustomPoll(vec![key]));
    assert!(wait_for(&sink, "live_values", 2, PATIENCE));
    let read = Collect::live_rows(&sink.take());
    assert!(
        read.iter().any(|r| r["session"] == true),
        "the value is read in the session: {read:?}"
    );

    handle.send(Job::SetForeground(false));
    ignition_off.store(true, Ordering::SeqCst);
    let mut seen = wait_for_log(&sink, CAR_QUIET);
    // Shown as missing, with the reason, as before.
    let rows = Collect::live_rows(&seen);
    assert!(
        rows.iter().any(|r| r["text"] == "nicht verfügbar"),
        "{rows:?}"
    );

    if !wait_for_log_quietly(&sink, STOPPED_QUIET, &mut seen) {
        panic!(
            "the quiet car in the background was not left alone:\n{}",
            log_texts(&seen).join("\n")
        );
    }
    if Collect::named(&seen, "closed").is_empty() {
        assert!(wait_for(&sink, "closed", 1, PATIENCE));
    }
    seen.extend(sink.take());
    assert_eq!(Collect::named(&seen, "closed").len(), 1, "{seen:?}");
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// Like `wait_for_log`, but says whether it came instead of panicking, and
/// keeps what was seen.
fn wait_for_log_quietly(sink: &Collect, text: &str, seen: &mut Vec<(String, Value)>) -> bool {
    let until = Instant::now() + PATIENCE;
    while Instant::now() < until {
        seen.extend(sink.take());
        if logged(seen, text) > 0 {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

/// The measurement is stopped, the connection stays: a car that is quiet
/// in the background is still left alone after the cutoff.
#[test]
fn a_quiet_car_in_the_background_is_left_alone_also_without_the_measurement() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let switch = ignition_off.clone();
    let adapter = Adapter::in_front_of(0, move || {
        Box::new(SwitchedCar::new(&switch, false)) as Box<dyn Transport>
    });
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    short_quiet(&mut worker);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    handle.send(Job::StartLive(vec![0x0C, 0x0D, 0x05]));
    assert!(wait_for(&sink, "live_values", 3, PATIENCE));
    handle.send(Job::SetForeground(false));
    ignition_off.store(true, Ordering::SeqCst);
    wait_for_log(&sink, CAR_QUIET);
    handle.send(Job::StopLive);
    sink.take();

    let mut seen = Vec::new();
    assert!(
        wait_for_log_quietly(&sink, STOPPED_QUIET, &mut seen),
        "not closed after the cutoff:\n{}",
        log_texts(&seen).join("\n")
    );
    if Collect::named(&seen, "closed").is_empty() {
        assert!(wait_for(&sink, "closed", 1, PATIENCE));
    }
    seen.extend(sink.take());
    let closed = Collect::named(&seen, "closed");
    assert_eq!(closed.len(), 1, "{seen:?}");
    assert!(closed[0]["lost"].is_null(), "{closed:?}");
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// A loose plug that connects and drops again within 60 seconds keeps its
/// try count so the pauses grow instead of cycling every 2 seconds. The log
/// names the pause in full seconds; a clock here would also measure how
/// busy the computer is.
#[test]
fn a_loose_plug_keeps_its_try_count_within_a_minute() {
    let mut adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[900, 1900, 2900]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();

    for seconds in 1..=3 {
        let port = adapter.leaves();
        let mut seen = Vec::new();
        let planned = format!("Neuer Verbindungsversuch in {seconds} Sekunden.");
        assert!(
            wait_for_log_quietly(&sink, &planned, &mut seen),
            "drop {seconds}: {:?}",
            log_texts(&seen)
        );
        adapter = Adapter::in_range(port);
        comes(&sink, "connected");
        sink.take();
    }
    assert!(handle.shutdown(Duration::from_secs(5)));
    drop(adapter);
}

/// A scan over the cable is asked for while a try runs: it ends the tries, so
/// the page must not go on saying that Caruspex reconnects.
#[test]
fn a_try_cut_short_by_another_job_is_the_end_of_trying() {
    /// Takes the connection and never says a word.
    struct Mute;
    impl Transport for Mute {
        fn write(&mut self, _data: &[u8]) -> bool {
            true
        }
        fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
            Vec::new()
        }
        fn flush_input(&mut self) {}
        fn name(&self) -> String {
            "mute".into()
        }
    }
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[40, 40, 40]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();
    let port = adapter.leaves();
    let mute = Adapter::in_front_of(port, || Box::new(Mute) as Box<dyn Transport>);
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    // One of the tries now waits for the adapter's answer.
    std::thread::sleep(Duration::from_millis(600));
    handle.send(Job::ScanAllEcus {
        device: "no-such-port".into(),
        clear_attempts: 0,
    });
    assert!(wait_for(&sink, "scan_finished", 1, PATIENCE));
    let events = sink.take();
    let told = Collect::named(&events, "reconnecting");
    assert_eq!(told.last().map(|e| e["active"] == false), Some(true));
    assert!(handle.shutdown(Duration::from_secs(5)));
    mute.leaves();
}

#[test]
fn a_calculated_value_does_not_keep_a_quiet_car_awake() {
    let ignition_off = Arc::new(AtomicBool::new(false));
    let (mut worker, sink) = worker_with_pauses(&ENOUGH_TRIES);
    worker.handle(Job::OpenTransport {
        transport: Box::new(SwitchedCar::new(&ignition_off, false)),
        protocol_order: "6".into(),
    });
    worker.car_quiet_after = Duration::from_millis(200);
    worker.handle(Job::StartLive(vec![0x0C, 0x0D]));
    // The trip page reads one of these along on every trip.
    let economy = caruspex_record::BuiltInDerived::FuelEconomyTimeWindow;
    worker.handle(Job::StartCustomPoll(vec![economy.key()]));
    (0..6).for_each(|_| worker.poll_tick());
    assert!(!worker.car_is_quiet());
    ignition_off.store(true, Ordering::SeqCst);
    sink.take();
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until && !worker.car_is_quiet() {
        worker.poll_tick();
    }
    assert!(worker.car_is_quiet());
}
