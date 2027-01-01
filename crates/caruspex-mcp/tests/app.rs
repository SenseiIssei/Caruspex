//! The way over the running app: an app of one thread that owns the demo
//! car on one side, the server or a bare program on the other. What the real
//! app does around it is tested in `app/src-tauri`.

use std::io::{BufReader, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use caruspex_demo::{DemoOptions, DemoTransport};
use caruspex_link::Elm327;
use caruspex_mcp::local::{Channel, Door, Heard, Place, Waker, visit};
use caruspex_mcp::{Ask, Config, Leads, Lender, Loan, NoHardware, Over, lend, serve};
use serde_json::{Value, json};

const SOON: Duration = Duration::from_secs(10);

/// What the app does with a question.
type Work = Box<dyn FnMut(Ask) + Send>;

struct TestApp {
    work: Work,
    over: Sender<Over>,
}

impl Lender for TestApp {
    fn start(&mut self, ask: Ask) {
        (self.work)(ask);
    }
    fn over(&mut self, how: Over) {
        let _ = self.over.send(how);
    }
}

struct App {
    dir: PathBuf,
    waker: Waker,
    thread: Option<JoinHandle<()>>,
    over: Receiver<Over>,
}

impl App {
    fn start(name: &str, limit: Duration, work: Work) -> Self {
        let dir = std::env::temp_dir().join(format!("crx-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let door = Door::open(&Place::of_profile(&dir)).unwrap();
        let waker = door.waker();
        let (sender, over) = channel();
        let mut app = TestApp { work, over: sender };
        let thread = std::thread::spawn(move || lend(door, "9.9.9", limit, &mut app));
        Self {
            dir,
            waker,
            thread: Some(thread),
            over,
        }
    }

    /// With the demo car, as the worker of the app does it.
    fn with_demo(name: &str) -> Self {
        let mut elm = Elm327::new();
        elm.connect(demo(), "6").unwrap();
        elm.set_headers(true);
        let mut loan = None;
        let work = move |ask: Ask| {
            let stop = ask.stop();
            let loan = loan.get_or_insert_with(|| {
                Loan::new(&mut elm, Leads::ToTheDemo, "", None, false, &stop).unwrap()
            });
            ask.answer(loan.answer(&mut elm, &ask, None));
        };
        Self::start(name, SOON, Box::new(work))
    }

    fn place(&self) -> Place {
        Place::of_profile(&self.dir)
    }

    fn visit(&self) -> Channel {
        visit(&self.place()).unwrap()
    }

    /// A program that says hello.
    fn hello(&self) -> Channel {
        let mut channel = self.visit();
        assert!(channel.send(br#"{"caruspex":1,"program":"Test"}"#, SOON));
        assert_eq!(line(&mut channel).unwrap()["app"], "9.9.9");
        channel
    }

    /// A program that says hello and then `question`.
    ///
    /// The app hangs up when no question comes for three seconds. A busy
    /// computer may hold the test up for longer than that, so it calls again.
    fn ask(&self, question: &str) -> Channel {
        for _ in 0..3 {
            let mut channel = self.hello();
            if channel.send(question.as_bytes(), SOON) {
                return channel;
            }
        }
        panic!("the app hung up three times");
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.waker.stop();
        self.thread.take().unwrap().join().unwrap();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn demo() -> Box<DemoTransport> {
    Box::new(DemoTransport::new(DemoOptions {
        latency_scale: 0.0,
        ..DemoOptions::default()
    }))
}

fn line(channel: &mut Channel) -> Option<Value> {
    match channel.read_line(1 << 20, Some(SOON)) {
        Heard::Line(line) => Some(serde_json::from_slice(&line).unwrap()),
        _ => None,
    }
}

#[derive(Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

impl Write for Written {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Runs the calls one after the other through a server of its own, and
/// returns the results. "$" stands for the connection.
fn through_the_server(config: Config, adapter: &str, calls: &[(&str, Value)]) -> Vec<Value> {
    struct Slow {
        next: Vec<u8>,
        make: Box<dyn FnMut() -> Option<Vec<u8>>>,
    }
    impl std::io::Read for Slow {
        fn read(&mut self, to: &mut [u8]) -> std::io::Result<usize> {
            if self.next.is_empty() {
                self.next = (self.make)().unwrap_or_default();
            }
            let n = to.len().min(self.next.len());
            to[..n].copy_from_slice(&self.next[..n]);
            self.next.drain(..n);
            Ok(n)
        }
    }
    let out = Written::default();
    let answers = {
        let out = out.clone();
        move || -> Vec<Value> {
            let bytes = out.0.lock().unwrap().clone();
            let lines = bytes.split(|b| *b == b'\n').filter(|l| !l.is_empty());
            lines.map(|l| serde_json::from_slice(l).unwrap()).collect()
        }
    };
    let mut todo = vec![("connect".to_string(), json!({"adapter": adapter}))];
    todo.extend(calls.iter().map(|(t, a)| (t.to_string(), a.clone())));
    let count = todo.len();
    let mut at = 0;
    let read = answers.clone();
    let make = move || {
        // The next one only when the one before has its answer.
        let until = std::time::Instant::now() + Duration::from_secs(60);
        while read().len() < at && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        let id = at;
        at += 1;
        if id == 0 {
            return Some(
                json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "Test"}}}),
            );
        }
        let (tool, mut arguments) = todo.get(id - 1)?.clone();
        if id > 1 {
            arguments["connection"] =
                read()[1]["result"]["structuredContent"]["connection"].clone();
        }
        Some(
            json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}),
        )
    };
    let mut make = make;
    let mut input = BufReader::new(Slow {
        next: Vec::new(),
        make: Box::new(move || make().map(|m| format!("{m}\n").into_bytes())),
    });
    serve(&mut input, Box::new(out), config, Box::new(NoHardware));
    let answers = answers();
    assert_eq!(answers.len(), count + 1);
    answers[1..].iter().map(|a| a["result"].clone()).collect()
}

/// One description of the tools for both ways, so the answers must be the
/// same, too.
#[test]
fn the_app_answers_like_an_adapter_of_its_own() {
    let app = App::with_demo("same");
    let calls = [
        ("identify_car", json!({})),
        ("read_fault_codes", json!({"freeze_frames": true})),
        ("read_live_values", json!({"list_available": true})),
        ("check_readiness", json!({})),
        ("scan_control_units", json!({})),
        ("get_control_unit", json!({"unit": "7E0"})),
    ];
    let config = Config {
        app: Some(app.place()),
        // Has no say over the app.
        full_ids: false,
        ..Config::default()
    };
    let own = through_the_server(config.clone(), "demo", &calls);
    let lent = through_the_server(config, "app", &calls);
    let mut first = [own[0].clone(), lent[0].clone()];
    for answer in &mut first {
        let value = &mut answer["structuredContent"];
        assert!(value["connection"].take().as_str().unwrap().len() > 20);
        assert_eq!(value["source"], "demo car, not a real one");
        assert!(value.get("alarm").is_none());
        answer["content"].take();
    }
    assert_eq!(first[0], first[1]);
    for (i, (tool, _)) in calls.iter().enumerate() {
        assert_eq!(own[i + 1]["isError"], false, "{tool}: {}", own[i + 1]);
        let mut both = [own[i + 1].clone(), lent[i + 1].clone()];
        if *tool == "check_readiness" {
            // The demo car finishes the tests of a drive as its engine runs,
            // and the two engines did not start together.
            for answer in &mut both {
                answer["content"].take();
                let tests = answer["structuredContent"]["tests"].as_array_mut();
                for test in tests.unwrap() {
                    assert!(test["this_drive"].take().is_string());
                }
            }
        }
        assert_eq!(both[0], both[1], "{tool}");
    }
    let health = [("check_health", json!({"seconds": 3}))];
    let config = Config {
        app: Some(app.place()),
        ..Config::default()
    };
    let checked = through_the_server(config, "app", &health)[1].clone();
    assert!(
        checked["structuredContent"]["score"].is_number(),
        "{checked}"
    );
}

#[test]
fn full_ids_and_allow_clear_do_not_reach_the_app() {
    let app = App::with_demo("ids");
    let config = Config {
        app: Some(app.place()),
        full_ids: true,
        clear_dir: Some(app.dir.join("codes")),
        ..Config::default()
    };
    let answers = through_the_server(
        config,
        "app",
        &[
            ("identify_car", json!({})),
            ("scan_control_units", json!({})),
            ("clear_fault_codes", json!({})),
            ("read_fault_codes", json!({})),
            ("list_adapters", json!({})),
            ("disconnect", json!({})),
        ],
    );
    let vin = answers[1]["structuredContent"]["vin"].as_str().unwrap();
    assert!(vin.ends_with("******"), "{vin}");
    assert!(
        !answers[2].to_string().contains("\"serial"),
        "{}",
        answers[2]
    );
    assert_eq!(answers[3]["isError"], true);
    let why = answers[3]["content"][0]["text"].as_str().unwrap();
    assert!(why.contains("in the app"), "{why}");
    assert!(answers[4]["structuredContent"]["count"].as_u64().unwrap() > 0);
    let list = &answers[5];
    assert_eq!(list["isError"], true, "it takes no connection: {list}");
    assert_eq!(answers[6]["structuredContent"]["disconnected"], true);
    assert!(!app.dir.join("codes").exists());
}

#[test]
fn an_app_that_lends_nothing_is_not_listed() {
    let nowhere = Place::of_profile(&std::env::temp_dir().join("crx-mcp-nowhere"));
    let config = Config {
        app: Some(nowhere),
        ..Config::default()
    };
    let answers = through_the_server(config, "app", &[]);
    let why = answers[0]["content"][0]["text"].as_str().unwrap();
    assert!(why.contains("switch it on in the settings"), "{why}");
}

#[test]
fn only_known_names_and_values_reach_the_app() {
    let started = Arc::new(Mutex::new(0));
    let count = started.clone();
    let app = App::start(
        "names",
        SOON,
        Box::new(move |ask| {
            *count.lock().unwrap() += 1;
            ask.answer(Ok(json!({})));
        }),
    );
    for (question, says) in [
        (
            r#"{"tool":"clear_fault_codes","arguments":{"connection":"x"}}"#,
            "does not do",
        ),
        (
            r#"{"tool":"disconnect","arguments":{"connection":"x"}}"#,
            "does not do",
        ),
        (
            r#"{"tool":"send_raw","arguments":{"command":"04"}}"#,
            "does not do",
        ),
        (
            r#"{"tool":"explain_fault_code","arguments":{"code":"P0301"}}"#,
            "does not do",
        ),
        (r#"{"arguments":{}}"#, "does not do"),
        (r#"{"tool":"read_fault_codes"}"#, "object"),
        (r#"{"tool":"read_fault_codes","arguments":{}}"#, "missing"),
        (
            r#"{"tool":"read_fault_codes","arguments":{"connection":"x","raw":"04"}}"#,
            "Unknown",
        ),
        (
            r#"{"tool":"check_health","arguments":{"connection":"x","seconds":3600}}"#,
            "3 to 60",
        ),
    ] {
        let answer = line(&mut app.ask(question)).unwrap();
        let why = answer["failed"].as_str().unwrap();
        assert!(why.contains(says), "{question}: {why}");
    }
    // Broken or endless: the way is closed without a word, and the next
    // visitor is served. The app hangs up in the middle of the endless one,
    // so whether it could be sent to its end says nothing.
    for question in ["{", "[]", "\u{0}", &"x".repeat(70_000)] {
        let mut channel = app.hello();
        channel.send(question.as_bytes(), SOON);
        assert_eq!(line(&mut channel), None);
    }
    assert_eq!(*started.lock().unwrap(), 0);
    let mut good = app.ask(r#"{"tool":"identify_car","arguments":{"connection":"x"}}"#);
    assert!(line(&mut good).unwrap()["done"].is_object());
    assert_eq!(app.over.recv_timeout(SOON), Ok(Over::Answered));
}

#[test]
fn another_version_gets_the_number_and_nothing_else() {
    let app = App::with_demo("version");
    let mut channel = app.visit();
    assert!(channel.send(br#"{"caruspex":2}"#, SOON));
    assert_eq!(line(&mut channel).unwrap()["caruspex"], 1);
    channel.send(br#"{"tool":"connect","arguments":{"adapter":"app"}}"#, SOON);
    assert_eq!(line(&mut channel), None);
}

/// The answer stays out; whoever has the adapter sees the flag.
fn silent(name: &str, limit: Duration) -> (App, Receiver<Ask>) {
    let (sender, asked) = channel();
    let work = move |ask| drop(sender.send(ask));
    (App::start(name, limit, Box::new(work)), asked)
}

const IDENTIFY: &str = r#"{"tool":"identify_car","arguments":{"connection":"x"}}"#;

fn raised(ask: &Ask) -> bool {
    let until = std::time::Instant::now() + SOON;
    let stop = ask.stop();
    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
        if std::time::Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

#[test]
fn a_program_that_leaves_ends_its_call() {
    let (app, asked) = silent("leaves", SOON);
    let channel = app.ask(IDENTIFY);
    let ask = asked.recv_timeout(SOON).unwrap();
    assert_eq!(
        (ask.tool.as_str(), ask.program.as_str()),
        ("identify_car", "Test")
    );
    drop(channel);
    assert!(raised(&ask));
    assert_eq!(app.over.recv_timeout(SOON), Ok(Over::Stopped));
    // Its answer comes too late and must not go to the next one.
    let mut next = app.ask(IDENTIFY);
    ask.answer(Ok(json!({"of": "the first"})));
    drop(ask);
    asked
        .recv_timeout(SOON)
        .unwrap()
        .answer(Ok(json!({"of": "the second"})));
    assert_eq!(line(&mut next).unwrap()["done"]["of"], "the second");
}

#[test]
fn switching_off_ends_the_call_and_the_way() {
    let (app, asked) = silent("off", SOON);
    let mut channel = app.ask(IDENTIFY);
    let ask = asked.recv_timeout(SOON).unwrap();
    app.waker.stop();
    assert!(raised(&ask));
    assert_eq!(line(&mut channel), None);
}

#[test]
fn a_call_has_an_end() {
    let (app, asked) = silent("limit", Duration::from_millis(200));
    let mut channel = app.ask(IDENTIFY);
    let ask = asked.recv_timeout(SOON).unwrap();
    let answer = line(&mut channel).unwrap();
    assert!(answer["failed"].as_str().unwrap().contains("too long"));
    assert!(raised(&ask));
}

/// A question that is thrown away, as after a panic, still has an answer.
#[test]
fn a_lost_question_is_answered() {
    let (app, asked) = silent("lost", SOON);
    let mut channel = app.ask(IDENTIFY);
    drop(asked.recv_timeout(SOON).unwrap());
    assert!(line(&mut channel).unwrap()["failed"].is_string());
    assert_eq!(app.over.recv_timeout(SOON), Ok(Over::Failed));
}

#[test]
fn a_second_program_waits_and_is_turned_away() {
    let (app, asked) = silent("second", SOON);
    let _first = app.ask(IDENTIFY);
    let ask = asked.recv_timeout(SOON).unwrap();
    let second = through_the_server(
        Config {
            app: Some(app.place()),
            ..Config::default()
        },
        "app",
        &[],
    );
    let why = second[0]["content"][0]["text"].as_str().unwrap();
    // Windows knows that the pipe is taken, a socket just does not answer.
    assert!(
        why.contains("Another AI program") || why.contains("does not answer"),
        "{why}"
    );
    drop(ask);
}

/// The connection in the app changed: nothing is read from the wrong car.
#[test]
fn an_old_connection_is_refused() {
    let app = App::with_demo("old");
    let answer = line(&mut app.ask(IDENTIFY)).unwrap();
    assert!(
        answer["failed"]
            .as_str()
            .unwrap()
            .contains("another connection")
    );
}
