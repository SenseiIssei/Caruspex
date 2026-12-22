// A Wi-Fi adapter that goes away and comes back, played by the demo car
// behind a TCP port of this computer.
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use super::tests::{Collect, quick_demo, wait_for};
use super::*;

const PATIENCE: Duration = Duration::from_secs(20);

/// The adapter while it is in range.
struct Adapter {
    port: u16,
    away: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Adapter {
    /// `port` 0 takes any free one.
    fn in_range(port: u16) -> Self {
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
                socket
                    .set_read_timeout(Some(Duration::from_millis(5)))
                    .unwrap();
                let mut car = quick_demo();
                let mut buffer = [0u8; 256];
                while !gone.load(Ordering::SeqCst) {
                    match socket.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(n) => {
                            car.write(&buffer[..n]);
                        }
                        Err(e)
                            if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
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

fn worker_with_pauses(pauses: &[u64]) -> (Worker, Arc<Collect>) {
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.apply_settings(AppSettings::default());
    worker.reconnect_pauses = pauses.to_vec();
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
    let (worker, sink) = worker_with_pauses(&[50, 50, 1500, 1500, 1500]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(wait_for(&sink, "supported_pids", 1, PATIENCE));
    let first = sink.take();
    assert_eq!(Collect::named(&first, "connected")[0]["again"], false);

    let port = adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    let adapter = Adapter::in_range(port);
    assert!(wait_for(&sink, "supported_pids", 1, PATIENCE));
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

    // Gone again right away: this link is not worth another round.
    adapter.leaves();
    assert!(wait_for(&sink, "closed", 1, PATIENCE));
    std::thread::sleep(Duration::from_millis(300));
    let events = sink.take();
    let closed = Collect::named(&events, "closed");
    assert_eq!(closed.len(), 1);
    assert!(!closed[0]["lost"].as_str().unwrap().contains("Caruspex"));
    assert!(handle.shutdown(Duration::from_secs(5)));
}

#[test]
fn an_adapter_that_stays_away_is_given_up() {
    let adapter = Adapter::in_range(0);
    let (worker, sink) = worker_with_pauses(&[20, 40]);
    let handle = start(worker);
    handle.send(over_wifi(adapter.port));
    assert!(everything_read(&sink));
    sink.take();
    adapter.leaves();
    // The loss, and the end of the tries.
    assert!(wait_for(&sink, "closed", 2, PATIENCE));
    std::thread::sleep(Duration::from_millis(200));
    let events = sink.take();
    let closed = Collect::named(&events, "closed");
    assert_eq!(closed.len(), 2);
    assert!(
        closed
            .iter()
            .all(|c| !c["lost"].as_str().unwrap().is_empty())
    );
    assert!(Collect::named(&events, "connected").is_empty());
    assert!(Collect::named(&events, "failed").is_empty());
    assert!(Collect::named(&events, "busy").is_empty(), "{events:?}");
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
