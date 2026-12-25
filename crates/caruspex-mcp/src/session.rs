//! The connection to the car and the tools that use it. All of it lives on
//! one thread, one call after the other.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use caruspex_link::Elm327;
use caruspex_protocols::Obd2;
use caruspex_vehicles::catalog;
use serde_json::{Map, Value, json};

use crate::Config;
use crate::app::{APP, Borrowed, borrow, there};
use crate::clean::{Private, file_name, from_car};
use crate::clear::{Pending, uncertain};
use crate::read::{Car, DEMO_SOURCE, Reading, connected, needs_obd, read};
use crate::sources::{
    DEMO, Hardware, RECORDING, RECORDINGS_SHOWN, open_demo, open_recording, recordings,
};
use crate::units::Scan;

/// How a tool ended.
#[derive(Debug)]
pub enum Outcome {
    Done(Value),
    /// The tool could not do it; the text says why and what to do.
    Failed(String),
    /// The person has to answer first; `state` belongs to the question.
    Ask {
        message: String,
        schema: Value,
        state: String,
    },
    /// The AI program cannot show a question, and without one this tool does
    /// nothing.
    CannotAsk,
}

/// The answer of the person to an [`Outcome::Ask`].
#[derive(Clone, Debug)]
pub struct Reply {
    pub state: String,
    /// "accept", "decline" or "cancel"
    pub action: String,
    pub content: Value,
}

/// One call with what the program around it can do.
pub struct Call<'a> {
    pub arguments: &'a Map<String, Value>,
    /// The program shows questions to the person.
    pub can_ask: bool,
    pub reply: Option<&'a Reply>,
    /// Tells the program how far the tool is: step, all steps, text.
    pub progress: &'a mut dyn FnMut(usize, usize, &str),
}

impl Call<'_> {
    pub fn text(&self, key: &str) -> &str {
        self.arguments
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
    }
    pub fn yes(&self, key: &str) -> bool {
        self.arguments.get(key) == Some(&Value::Bool(true))
    }
    pub fn number(&self, key: &str) -> Option<usize> {
        let n = self.arguments.get(key)?.as_u64()?;
        usize::try_from(n).ok()
    }
}

/// An open connection.
pub struct Link {
    pub id: String,
    pub elm: Elm327,
    pub car: Car,
    /// A real car, not the demo car or a recording.
    pub real: bool,
    pub recording: bool,
    pub scan: Option<Scan>,
}

pub struct Session {
    pub config: Config,
    hardware: Box<dyn Hardware>,
    /// Ends a running command of the driver.
    interrupt: Arc<AtomicBool>,
    pub link: Option<Link>,
    /// The connection of the running app; never together with `link`.
    pub app: Option<Borrowed>,
    /// The name the AI program gave itself, for the person at the app.
    pub program: String,
    pub pending: Option<Pending>,
    /// The open question about the alarm.
    pub alarm: Option<AlarmQuestion>,
    /// When the person last said no to clearing, and to the scan. It belongs
    /// to the server, a new connection does not make it forgotten.
    pub refused_clearing: Option<Instant>,
    pub refused_scan: Option<Instant>,
    /// Backups written so far.
    pub backups: usize,
    /// The command to clear went out and how it ended is not known yet: the
    /// name of the backup.
    pub uncertain: Option<String>,
    /// The answer of this tool says how the clearing ended. `uncertain` still
    /// stays until it goes out: a cancel or the time limit can throw it away.
    pub settled: bool,
    pub private: Private,
}

/// "Is the car unlocked?", asked before a scan that can set off the alarm.
pub struct AlarmQuestion {
    pub state: String,
    pub connection: String,
    pub asked: Instant,
}

impl Session {
    pub fn new(config: Config, hardware: Box<dyn Hardware>, interrupt: Arc<AtomicBool>) -> Self {
        let private = Private::new(config.full_ids);
        Self {
            config,
            hardware,
            interrupt,
            link: None,
            app: None,
            program: String::new(),
            pending: None,
            alarm: None,
            refused_clearing: None,
            refused_scan: None,
            backups: 0,
            uncertain: None,
            settled: false,
            private,
        }
    }

    /// Up when the call was cancelled, took too long, or the server ends.
    pub fn interrupt(&self) -> Arc<AtomicBool> {
        self.interrupt.clone()
    }

    /// Closes the protocol in the adapter and lets go of the port.
    pub fn close(&mut self) {
        if let Some(mut link) = self.link.take() {
            // A raised flag would keep the goodbye to the adapter from being
            // sent.
            let raised = self.interrupt.swap(false, Ordering::Relaxed);
            link.elm.disconnect();
            if raised {
                self.interrupt.store(true, Ordering::Relaxed);
            }
        }
        self.app = None;
        self.pending = None;
        self.alarm = None;
        self.private = Private::new(self.config.full_ids);
    }

    pub fn run(&mut self, tool: &str, call: &mut Call) -> Outcome {
        let done = match tool {
            "list_adapters" => Ok(self.list_adapters()),
            "connect" => self.connect(call),
            "disconnect" => self.disconnect(call),
            "scan_control_units" => return self.scan(call),
            "clear_fault_codes" => return self.clear(call),
            _ => self.read(tool, call),
        };
        match done {
            Ok(value) => Outcome::Done(value),
            Err(text) => Outcome::Failed(self.with_loss(text)),
        }
    }

    /// Why the person is not asked again right now, if they said no before.
    pub fn rest(&self, refused: Option<Instant>) -> Option<String> {
        let left = self.config.ask_pause.checked_sub(refused?.elapsed())?;
        (left > Duration::ZERO).then(|| {
            format!(
                "The person said no to this a short time ago, so nothing was done and nobody was asked again. If the person wants it after all, it works again in {} minutes.",
                left.as_secs() / 60 + 1
            )
        })
    }

    /// Adds why the way to the adapter is gone, if it is, and closes it.
    pub fn with_loss(&mut self, text: String) -> String {
        let Some(link) = &mut self.link else {
            return text;
        };
        if !link.elm.link_lost() {
            return text;
        }
        let reason = link.elm.lost_reason().unwrap_or_default();
        self.close();
        format!("{text} The connection to the adapter is lost. {reason} Call connect again.")
    }

    fn list_adapters(&mut self) -> Value {
        let row = |id: &str, name: &str, likely: bool| json!({"id": id, "name": from_car(name), "likely": likely});
        let mut list: Vec<Value> = self
            .hardware
            .adapters()
            .iter()
            .map(|a| row(&a.id, &a.name, a.likely))
            .collect();
        let found = list.iter().any(|a| a["likely"] == true);
        list.push(row(DEMO, "Built-in demo car, not a real one", false));
        let known = recordings(&self.config.recordings);
        let hidden = known.len().saturating_sub(RECORDINGS_SHOWN);
        for (name, _) in known.into_iter().take(RECORDINGS_SHOWN) {
            let name = if self.private.full_ids {
                name
            } else {
                file_name(&name)
            };
            list.push(row(
                &format!("{RECORDING}{name}"),
                "Recording of an earlier session",
                false,
            ));
        }
        let mut note = String::new();
        let app = match &self.config.app {
            Some(place) => there(place, &self.program),
            None => Ok(false),
        };
        let lent = matches!(app, Ok(true));
        if lent {
            let name = "The running Caruspex app, which lends its connection for reading";
            list.insert(0, row(APP, name, true));
        } else if let Err(why) = &app {
            note.push_str(&format!("The Caruspex app is running, but: {why} "));
        }
        if !found && !lent {
            note.push_str("No adapter was recognised. A Bluetooth adapter must be paired in the system first and then appears as a serial port; Bluetooth LE adapters only work in the Caruspex app. A Wi-Fi adapter is not searched, only listed with its address.");
        }
        if hidden > 0 {
            note.push_str(&format!(" {hidden} more recordings are not listed; they open by their name, recording:NAME.jsonl."));
        }
        json!({
            "adapters": list,
            "connected": self.link.is_some() || self.app.is_some(),
            "note": note.trim(),
        })
    }

    fn connect(&mut self, call: &mut Call) -> Result<Value, String> {
        let adapter = call.text("adapter").to_string();
        let no_can = self.config.no_can || call.yes("without_can");
        self.close();
        if adapter == APP {
            return self.connect_app(call);
        }
        (call.progress)(0, 3, "Opening the adapter");
        let opened = if adapter == DEMO {
            open_demo()
        } else if let Some(name) = adapter.strip_prefix(RECORDING) {
            open_recording(&self.config.recordings, name)?
        } else {
            self.hardware.open(&adapter, no_can)?
        };
        let recording = adapter.starts_with(RECORDING);
        let real = !recording && adapter != DEMO;

        let mut elm = Elm327::new();
        elm.set_interrupt(self.interrupt.clone());
        elm.set_can_allowed(!no_can);
        (call.progress)(1, 3, "Looking for the car");
        if let Err(error) = elm.connect(opened.transport, &opened.protocol_order) {
            let reason = elm.lost_reason().unwrap_or_default();
            elm.disconnect();
            return Err(format!("{error} {reason}").trim().to_string());
        }
        // On CAN several units may answer; with headers every fault keeps
        // the unit it came from.
        if elm.is_can() {
            elm.set_headers(true);
        }
        (call.progress)(2, 3, "Reading the VIN");
        let mut vin = String::new();
        if !elm.without_obd() {
            vin = Obd2::new(&mut elm).read_vin();
        }
        if vin.is_empty() {
            vin = opened.network_vin;
        }
        if elm.is_can() && real && catalog::vin_never_over_can(&vin) {
            elm.disconnect();
            return Err(format!(
                "{} The connection is closed. Connect again with without_can true.",
                catalog::never_over_can_text()
            ));
        }
        let car = Car::from_vin(vin);
        self.private.set_car(&car.vin, &car.info);
        let link = Link {
            id: random_id(),
            elm,
            car,
            real,
            recording,
            scan: None,
        };
        let source = if link.real {
            "car"
        } else if recording {
            "recording"
        } else {
            DEMO_SOURCE
        };
        let answer = connected(&link.id, source, &link.elm, &link.car);
        self.link = Some(link);
        Ok(self.with_uncertain(answer))
    }

    /// The connection the app has already. `without_can` has no say here:
    /// the app is connected, and what it must not do it does not.
    fn connect_app(&mut self, call: &mut Call) -> Result<Value, String> {
        let arguments = json!({"adapter": APP});
        let mut answer = self.ask_app(
            "connect",
            arguments.as_object().unwrap_or(&Map::new()),
            call,
        )?;
        let alarm = answer["alarm"].take();
        self.app = Some(Borrowed {
            id: answer["connection"].as_str().unwrap_or_default().into(),
            alarm: alarm.as_str().map(Into::into),
        });
        Ok(self.with_uncertain(answer))
    }

    fn ask_app(
        &mut self,
        tool: &str,
        arguments: &Map<String, Value>,
        call: &mut Call,
    ) -> Result<Value, String> {
        let place = self
            .config
            .app
            .as_ref()
            .ok_or("There is no adapter app. Call list_adapters.")?;
        let interrupt = self.interrupt.clone();
        borrow(
            place,
            &self.program,
            tool,
            arguments,
            &|| interrupt.load(Ordering::Relaxed),
            call.progress,
        )
    }

    /// Whether the call is about the connection of the app.
    pub fn over_app(&self, call: &Call) -> bool {
        self.app
            .as_ref()
            .is_some_and(|app| app.id == call.text("connection"))
    }

    fn with_uncertain(&mut self, mut answer: Value) -> Value {
        // A call that was cut off gets no answer, so this is the first chance
        // to say it.
        self.settled = self.uncertain.is_some();
        if let Some(file) = &self.uncertain {
            let note = answer["note"].as_str().unwrap_or_default();
            answer["note"] = format!("{} {note}", uncertain(file)).trim().into();
        }
        answer
    }

    fn disconnect(&mut self, call: &Call) -> Result<Value, String> {
        if self.over_app(call) {
            self.close();
            return Ok(json!({
                "disconnected": true,
                "note": "The app keeps its connection to the car.",
            }));
        }
        self.link(call)?;
        self.close();
        Ok(json!({"disconnected": true}))
    }

    /// A tool that only reads, over the open connection.
    pub fn read(&mut self, tool: &str, call: &mut Call) -> Result<Value, String> {
        if self.over_app(call) {
            let mut arguments = call.arguments.clone();
            if tool == "scan_control_units" {
                // Session::scan has asked the person, or taken the word of
                // the AI for it.
                arguments.insert("alarm_confirmed".into(), true.into());
            }
            return self.ask_app(tool, &arguments, call);
        }
        let interrupt = self.interrupt();
        let full_ids = self.config.full_ids;
        let link = self.link(call)?;
        let mut on = Reading {
            elm: &mut link.elm,
            car: &link.car,
            scan: &mut link.scan,
            full_ids,
            stopped: &|| interrupt.load(Ordering::Relaxed),
        };
        read(tool, &mut on, call)
    }

    /// The open connection, when the call names it.
    pub fn link(&mut self, call: &Call) -> Result<&mut Link, String> {
        match &mut self.link {
            Some(link) if link.id == call.text("connection") => Ok(link),
            _ => Err(
                "This connection does not exist (any more). Call connect and use the id it returns."
                    .into(),
            ),
        }
    }

    /// The same for a tool that needs OBD.
    pub fn obd(&mut self, call: &Call) -> Result<&mut Link, String> {
        let link = self.link(call)?;
        needs_obd(&link.elm)?;
        Ok(link)
    }
}

/// An id nobody can guess: SipHash with the random keys the system gave the
/// standard library.
pub fn random_id() -> String {
    use std::hash::{BuildHasher, Hasher, RandomState};
    let half = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", half(), half())
}
