// The whole way: a program asks, the switch hands it on, the worker of the
// app reads over its own connection to the demo car.
use std::path::PathBuf;
use std::time::Instant;

use caruspex_demo::{DemoOptions, DemoTransport};
use caruspex_mcp::local::{Channel, Heard, visit};
use caruspex_record::{CustomPid, USER_KEY_BASE};
use serde_json::{Value, json};

use super::*;
use crate::settings::AppSettings;
use crate::worker::tests::{BlankVin, Collect, wait_for};
use crate::worker::{Job, spawn_with_user_pids};

const SOON: Duration = Duration::from_secs(30);

struct Window {
    dir: PathBuf,
    sink: Arc<Collect>,
    worker: WorkerHandle,
    share: Share,
}

impl Window {
    fn open(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("crx-share-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sink = Arc::new(Collect::default());
        let own = CustomPid {
            key: USER_KEY_BASE,
            name: "Oil level".into(),
            header: "7E0".into(),
            request: "221001".into(),
            equation: "A*100/255".into(),
            unit: "%".into(),
            ..CustomPid::default()
        };
        let worker = spawn_with_user_pids(
            sink.clone(),
            AppSettings::default(),
            None,
            Arc::new(Mutex::new(vec![own])),
            None,
        );
        let share = Share::new(worker.clone(), Box::new(|_| ()));
        Self {
            dir,
            sink,
            worker,
            share,
        }
    }

    /// Switched on and connected.
    fn with_car(name: &str, latency_scale: f64) -> Self {
        let window = Self::open(name);
        window.share.switch_on(Some(window.place())).unwrap();
        window.connect(latency_scale);
        window
    }

    fn connect(&self, latency_scale: f64) {
        self.sink.take();
        self.worker.send(Job::OpenTransport {
            transport: Box::new(DemoTransport::new(DemoOptions {
                latency_scale,
                engine_start_seconds: 0.0,
                ..DemoOptions::default()
            })),
            protocol_order: "6".into(),
        });
        assert!(wait_for(&self.sink, "faults", 1, SOON));
        // The job that connects is over, not only its last event.
        while self.ask("connect", json!({"adapter": "app"})).is_err() {
            std::thread::sleep(Duration::from_millis(20));
        }
        self.sink.take();
    }

    fn place(&self) -> Place {
        Place::of_profile(&self.dir)
    }

    fn start(&self, tool: &str, arguments: Value) -> Channel {
        let mut channel = visit(&self.place()).unwrap();
        assert!(channel.send(br#"{"caruspex":1,"program":"Test"}"#, SOON));
        assert_eq!(line(&mut channel).unwrap()["caruspex"], 1);
        let question = json!({"tool": tool, "arguments": arguments}).to_string();
        assert!(channel.send(question.as_bytes(), SOON));
        channel
    }

    fn ask(&self, tool: &str, arguments: Value) -> Result<Value, String> {
        end(&mut self.start(tool, arguments)).expect("an answer")
    }

    fn id(&self) -> Value {
        self.ask("connect", json!({"adapter": "app"})).unwrap()["connection"].take()
    }

    fn states(&self) -> Vec<(String, &'static str)> {
        let calls = self.share.state().calls;
        calls.iter().map(|c| (c.tool.clone(), c.state)).collect()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.share.switch_off();
        self.worker.shutdown(Duration::from_secs(5));
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn line(channel: &mut Channel) -> Option<Value> {
    match channel.read_line(1 << 20, Some(SOON)) {
        Heard::Line(line) => Some(serde_json::from_slice(&line).unwrap()),
        _ => None,
    }
}

/// The answer behind the progress.
fn end(channel: &mut Channel) -> Option<Result<Value, String>> {
    loop {
        let mut answer = line(channel)?;
        if let Some(done) = answer.get_mut("done") {
            return Some(Ok(done.take()));
        }
        if let Some(why) = answer.get("failed") {
            return Some(Err(why.as_str().unwrap().to_string()));
        }
    }
}

#[test]
fn off_there_is_nothing_and_a_second_window_is_told() {
    let window = Window::open("off");
    let place = window.place();
    assert!(!window.share.state().on);
    assert!(visit(&place).is_err());

    window.share.switch_on(Some(window.place())).unwrap();
    assert!(window.share.state().on);
    // Twice is once.
    window.share.switch_on(Some(window.place())).unwrap();
    let why = window.ask("identify_car", json!({"connection": "x"}));
    assert!(why.unwrap_err().contains("No car is connected"));

    let second = Share::new(window.worker.clone(), Box::new(|_| ()));
    assert!(second.switch_on(Some(window.place())).is_err());
    assert!(!second.state().on);

    window.share.switch_off();
    assert!(!window.share.state().on);
    assert!(visit(&place).is_err());
    window.share.switch_on(Some(window.place())).unwrap();
    assert!(visit(&place).is_ok());
}

/// The pages show what the person asked for, so an AI that reads must not
/// send them anything.
#[test]
fn the_ai_reads_and_the_pages_do_not_notice() {
    let window = Window::with_car("reads", 0.0);
    let id = window.id();
    let car = window
        .ask("identify_car", json!({"connection": id}))
        .unwrap();
    assert!(car["vin"].as_str().unwrap().ends_with("******"), "{car}");
    let codes = window
        .ask("read_fault_codes", json!({"connection": id}))
        .unwrap();
    assert!(codes["count"].as_u64().unwrap() > 0, "{codes}");
    let live = window
        .ask(
            "read_live_values",
            json!({"connection": id, "pids": ["0C"]}),
        )
        .unwrap();
    assert_eq!(live["values"].as_array().unwrap().len(), 1, "{live}");
    let events = window.sink.take();
    let noticed = events.iter().find(|(name, _)| name != "log_line");
    assert!(noticed.is_none(), "{noticed:?}");
    let states = window.states();
    assert_eq!(states[0], ("read_live_values".into(), "answered"));

    window.share.forget();
    assert_eq!(window.share.state(), AiState::default());
}

#[test]
fn only_the_last_calls_are_kept() {
    let window = Window::with_car("last", 0.0);
    for _ in 0..CALLS + 3 {
        let _ = window.ask("identify_car", json!({"connection": "old"}));
    }
    let states = window.states();
    assert_eq!(states.len(), CALLS);
    assert!(states.iter().all(|s| s.1 == "failed"), "{states:?}");
}

#[test]
fn a_click_of_the_person_ends_the_reading() {
    // Slow like a real adapter, so the scan is under way.
    let window = Window::with_car("click", 1.0);
    let id = window.id();
    let mut scan = window.start(
        "scan_control_units",
        json!({"connection": id, "alarm_confirmed": true}),
    );
    assert!(line(&mut scan).unwrap()["progress"].is_array());
    let clicked = Instant::now();
    window.worker.send(Job::ReadFaults);
    let why = end(&mut scan).unwrap().unwrap_err();
    assert!(why.contains("person"), "{why}");
    assert!(wait_for(&window.sink, "faults", 1, SOON));
    assert!(clicked.elapsed() < Duration::from_secs(10));
    let events = window.sink.take();
    let rows = &Collect::named(&events, "faults")[0]["rows"];
    assert!(!rows.as_array().unwrap().is_empty());
    assert_eq!(window.states()[0].1, "stopped");
}

/// The window tells the worker things by itself as well, such as every time
/// it is minimized. The AI reads on.
#[test]
fn what_needs_no_adapter_lets_the_ai_read_on() {
    let window = Window::with_car("minimized", 1.0);
    let id = window.id();
    let mut scan = window.start(
        "scan_control_units",
        json!({"connection": id, "alarm_confirmed": true}),
    );
    assert!(line(&mut scan).unwrap()["progress"].is_array());
    window.worker.send(Job::SetForeground(false));
    window.worker.send(Job::GarageSnapshot { cars: Vec::new() });
    window.worker.send(Job::SetForeground(true));
    let found = end(&mut scan).unwrap().unwrap();
    assert!(found["answered"].as_u64().unwrap() > 0, "{found}");
    assert_eq!(window.states()[0].1, "answered");
}

#[test]
fn during_a_measurement_only_its_own_values_go_out() {
    let window = Window::with_car("live", 0.0);
    let id = window.id();
    window.worker.send(Job::StartLive(vec![0x0C, 0x0D]));
    assert!(wait_for(&window.sink, "live_values", 3, SOON));
    let live = window.ask("read_live_values", json!({"connection": id}));
    let live = live.unwrap();
    assert_eq!(live["values"].as_array().unwrap().len(), 2, "{live}");
    let codes = window.ask("read_fault_codes", json!({"connection": id}));
    assert!(codes.unwrap_err().contains("measuring"));
    // It goes on as if nobody had asked.
    window.sink.take();
    assert!(wait_for(&window.sink, "live_values", 2, SOON));
    // The values of the run before are old.
    window.sink.take();
    window.worker.send(Job::StartLive(vec![0x05]));
    assert!(wait_for(&window.sink, "live_state", 1, SOON));
    window.sink.take();
    assert!(wait_for(&window.sink, "live_values", 1, SOON));
    let live = window.ask("read_live_values", json!({"connection": id}));
    assert_eq!(live.unwrap()["values"].as_array().unwrap().len(), 1);
    window.worker.send(Job::StopLive);
    let codes = window.ask("read_fault_codes", json!({"connection": id}));
    assert!(codes.is_ok(), "{codes:?}");
}

/// The battery page measures too, but no values of the car. Then the AI must
/// not be sent back to the tool it has just called.
#[test]
fn while_the_battery_is_measured_there_is_nothing_to_read() {
    let window = Window::with_car("battery", 0.0);
    let id = window.id();
    window.worker.send(Job::StartVoltagePoll(200));
    for tool in ["read_live_values", "read_fault_codes"] {
        let why = window.ask(tool, json!({"connection": id})).unwrap_err();
        assert!(why.contains("measuring"), "{why}");
        assert!(!why.contains("read_live_values"), "{why}");
    }
    window.worker.send(Job::StopVoltagePoll);
    let live = window.ask("read_live_values", json!({"connection": id}));
    assert!(live.is_ok(), "{live:?}");
}

/// What the page shows beyond the standard values, too.
#[test]
fn during_a_measurement_the_values_of_the_maker_are_there_as_well() {
    let window = Window::with_car("own", 0.0);
    let id = window.id();
    window.worker.send(Job::StartLive(vec![0x0C]));
    window
        .worker
        .send(Job::StartCustomPoll(vec![USER_KEY_BASE]));
    let from = Instant::now();
    let values = loop {
        let live = window.ask("read_live_values", json!({"connection": id}));
        let values = live.unwrap_or_default()["values"].take();
        if values.as_array().is_some_and(|v| v.len() == 2) {
            break values;
        }
        assert!(from.elapsed() < SOON, "{values}");
    };
    let own = values.as_array().unwrap().iter();
    let own = own.clone().find(|v| v["name"] == "Oil level").unwrap();
    assert_eq!((&own["unit"], own.get("pid")), (&json!("%"), None));
    assert!(own["value"].is_number(), "{own}");
}

/// No VIN, 29 bit, and the person said in the app which car it is.
#[test]
fn a_car_without_a_vin_is_the_one_the_person_picked() {
    let window = Window::open("picked");
    window.share.switch_on(Some(window.place())).unwrap();
    window.worker.send(Job::OpenTransport {
        transport: Box::new(BlankVin::default()),
        protocol_order: "7".into(),
    });
    assert!(wait_for(&window.sink, "status", 1, SOON));
    while window.ask("connect", json!({"adapter": "app"})).is_err() {
        std::thread::sleep(Duration::from_millis(20));
    }
    let id = window.id();
    let car = window.ask("identify_car", json!({"connection": id}));
    assert_eq!(car.unwrap()["known"], false);
    let found = window.ask("scan_control_units", json!({"connection": id}));
    let found = found.unwrap();
    // It answers OBD and is in the sweep too, and is asked once.
    let engine = |u: &&Value| u["unit"] == "18DA10F1";
    let units = found["units"].as_array().unwrap();
    assert_eq!(units.iter().filter(engine).count(), 1, "{found}");

    window.worker.send(Job::PickedModel {
        vin: String::new(),
        model: "Fiat|Doblò|II".into(),
    });
    let old = window.ask("identify_car", json!({"connection": id}));
    assert!(old.unwrap_err().contains("another connection"));
    let id = window.id();
    let car = window
        .ask("identify_car", json!({"connection": id}))
        .unwrap();
    assert_eq!(car["brand"], "Fiat", "{car}");
    assert!(car["note"].as_str().unwrap().contains("person chose"));
}

#[test]
fn another_connection_needs_another_look() {
    let window = Window::with_car("again", 0.0);
    let id = window.id();
    window.connect(0.0);
    let old = window.ask("read_fault_codes", json!({"connection": id}));
    assert!(old.unwrap_err().contains("another connection"));
    let id = window.id();
    window.worker.send(Job::Close);
    assert!(wait_for(&window.sink, "closed", 1, SOON));
    let gone = window.ask("read_fault_codes", json!({"connection": id}));
    assert!(gone.is_err(), "{gone:?}");
}

#[test]
fn switching_off_ends_what_runs() {
    let window = Window::with_car("ends", 1.0);
    let id = window.id();
    let mut scan = window.start(
        "scan_control_units",
        json!({"connection": id, "alarm_confirmed": true}),
    );
    assert!(line(&mut scan).unwrap()["progress"].is_array());
    let from = Instant::now();
    window.share.switch_off();
    assert!(from.elapsed() < Duration::from_secs(2));
    assert_eq!(end(&mut scan), None);
    assert_eq!(window.states()[0].1, "stopped");
    // The worker is free again and the adapter is set up as before.
    window.worker.send(Job::ReadFaults);
    assert!(wait_for(&window.sink, "faults", 1, SOON));
}
