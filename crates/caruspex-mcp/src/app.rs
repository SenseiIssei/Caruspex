//! The connection of the running app, lent to this server. An adapter serves
//! one program only; while the app is connected, and only while the person
//! has switched it on there, the server asks the app and the app reads.
//!
//! Over the way between the two (`caruspex-local`) goes one line of JSON for
//! each question and answer. The app takes a name out of [`TOOLS`] and
//! arguments that pass the same check as in the server, nothing else, and it
//! shortens VIN and serial numbers before an answer leaves it. None of the
//! tools changes anything: clearing does not exist here.
//!
//! [`lend`] is the end in the app, [`borrow`] the one in the server.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use caruspex_i18n::{Language, with_language};
use caruspex_link::Elm327;
use caruspex_local::{Channel, Door, Heard, NoVisit, Place, Waker, visit};
use caruspex_protocols::{LiveValue, Obd2};
use caruspex_vehicles::catalog::{self, VehicleGeneration};
use serde_json::{Map, Value, json};

use crate::clean::{Private, from_car};
use crate::read::{Car, Reading, alarm_question, connected, read, value_row};
use crate::session::{Call, random_id};
use crate::tools;
use crate::units::Scan;

/// The id of the app in `list_adapters`.
pub(crate) const APP: &str = "app";

/// Raised with every change that the other side must know about.
const VERSION: u64 = 1;
/// What goes over it.
const TOOLS: [&str; 8] = [
    "connect",
    "identify_car",
    "read_fault_codes",
    "read_live_values",
    "check_readiness",
    "scan_control_units",
    "get_control_unit",
    "check_health",
];

const GREETING_BYTES: usize = 1024;
const QUESTION_BYTES: usize = 64 * 1024;
const ANSWER_BYTES: usize = 256 * 1024;
/// How long either side waits for a line that needs no car.
const LINE: Duration = Duration::from_secs(3);
/// Between two calls the car and the person come first.
const PAUSE: Duration = Duration::from_millis(250);
const PER_MINUTE: usize = 30;
const MINUTE: Duration = Duration::from_secs(60);

/// What the person at the app reads about a call that is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    Answered,
    /// Nothing was read, or it did not work.
    Failed,
    /// The person needed the adapter, the AI gave up, or it took too long.
    Stopped,
}

/// The app around [`lend`].
pub trait Lender {
    /// Hands the question on to whoever owns the adapter, and returns at
    /// once.
    fn start(&mut self, ask: Ask);
    /// The call started last is over.
    fn over(&mut self, how: Over);
}

/// One question of the AI.
pub struct Ask {
    pub tool: String,
    /// The name the AI program gives itself. Nobody checked it.
    pub program: String,
    connection: String,
    arguments: Map<String, Value>,
    back: Arc<Back>,
}

struct Back {
    state: Mutex<Answering>,
    stop: Arc<AtomicBool>,
    waker: Waker,
}

#[derive(Default)]
struct Answering {
    progress: Option<(usize, usize, String)>,
    answer: Option<Result<Value, String>>,
}

impl Back {
    fn state(&self) -> MutexGuard<'_, Answering> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Ask {
    /// Goes up when the answer is not wanted any more. Whoever needs the
    /// adapter raises it, too.
    pub fn stop(&self) -> Arc<AtomicBool> {
        self.back.stop.clone()
    }

    /// The first answer counts.
    pub fn answer(&self, answer: Result<Value, String>) {
        self.back.state().answer.get_or_insert(answer);
        self.back.waker.wake();
    }
}

impl Drop for Ask {
    /// Thrown away, or lost in a panic: the AI still gets an answer.
    fn drop(&mut self) {
        self.answer(Err("The app could not do this.".into()));
    }
}

/// Serves one AI program after the other until the waker of the door is
/// stopped. The thread sleeps in the operating system all the time.
pub fn lend(mut door: Door, app_version: &str, call_limit: Duration, lender: &mut dyn Lender) {
    let waker = door.waker();
    let mut pace = Pace::default();
    let list = tools::list(false);
    while !waker.stopped() {
        let Some(channel) = door.wait() else {
            continue;
        };
        let Some(answer) = serve(
            channel,
            &waker,
            app_version,
            call_limit,
            &list,
            &mut pace,
            lender,
        ) else {
            continue;
        };
        let mut line = answer.to_string();
        if line.len() > ANSWER_BYTES {
            line = json!({"failed": "The answer is too long."}).to_string();
        }
        if channel.send(line.as_bytes(), LINE) {
            // Hanging up would throw away what was not fetched yet.
            let until = Instant::now() + LINE;
            while matches!(
                channel.read_line(GREETING_BYTES, Some(LINE)),
                Heard::Woken | Heard::Line(_)
            ) && !waker.stopped()
                && Instant::now() < until
            {}
        }
    }
}

/// When the last calls were.
#[derive(Default)]
struct Pace {
    started: VecDeque<Instant>,
    ended: Option<Instant>,
}

impl Pace {
    /// Seconds until the next call, if there were too many.
    fn too_many(&mut self, now: Instant) -> Option<u64> {
        while self.started.front().is_some_and(|t| now - *t >= MINUTE) {
            self.started.pop_front();
        }
        if self.started.len() < PER_MINUTE {
            self.started.push_back(now);
            return None;
        }
        let first = self.started.front()?;
        Some((MINUTE - (now - *first)).as_secs() + 1)
    }
}

/// The JSON object of the next line.
fn object(channel: &mut Channel, limit: usize) -> Option<Map<String, Value>> {
    loop {
        match channel.read_line(limit, Some(LINE)) {
            Heard::Line(line) => return serde_json::from_slice(&line).ok(),
            // A late word about the call before.
            Heard::Woken if !channel.stopped() => {}
            _ => return None,
        }
    }
}

/// One visit; `None` when nobody waits for an answer.
fn serve(
    channel: &mut Channel,
    waker: &Waker,
    app_version: &str,
    call_limit: Duration,
    list: &[Value],
    pace: &mut Pace,
    lender: &mut dyn Lender,
) -> Option<Value> {
    let failed = |why: &str| Some(json!({"failed": why}));
    let greeting = object(channel, GREETING_BYTES)?;
    let program = from_car(
        greeting
            .get("program")
            .and_then(Value::as_str)
            .unwrap_or(""),
    );
    // The number goes back in every case: the other side says which of the
    // two programs is too old.
    let hello = json!({"caruspex": VERSION, "app": app_version}).to_string();
    if !channel.send(hello.as_bytes(), LINE) || greeting.get("caruspex") != Some(&json!(VERSION)) {
        return None;
    }

    let mut question = object(channel, QUESTION_BYTES)?;
    let tool = question
        .get("tool")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if !TOOLS.contains(&tool.as_str()) {
        return failed("The app does not do this.");
    }
    let Some(Value::Object(arguments)) = question.remove("arguments") else {
        return failed("arguments must be an object");
    };
    if let Err(why) = check(list, &tool, &arguments) {
        return failed(&why);
    }
    if let Some(seconds) = pace.too_many(Instant::now()) {
        return failed(&format!(
            "The app was asked too often. Try again in {seconds} seconds."
        ));
    }
    while let Some(left) = pace
        .ended
        .and_then(|ended| PAUSE.checked_sub(ended.elapsed()))
        .filter(|left| !left.is_zero())
    {
        match channel.read_line(GREETING_BYTES, Some(left)) {
            Heard::Late => break,
            Heard::Woken if !waker.stopped() => {}
            _ => return None,
        }
    }

    let back = Arc::new(Back {
        state: Mutex::default(),
        stop: Arc::default(),
        waker: waker.clone(),
    });
    lender.start(Ask {
        tool,
        program,
        connection: arguments
            .get("connection")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        arguments,
        back: back.clone(),
    });
    let until = Instant::now() + call_limit;
    let (how, answer) = loop {
        let (progress, answer) = {
            let mut state = back.state();
            (state.progress.take(), state.answer.take())
        };
        if let Some(answer) = answer {
            // Raised by the person in the app: the text says so.
            let stopped = back.stop.load(Ordering::Relaxed);
            break match answer {
                _ if stopped => (
                    Over::Stopped,
                    failed(
                        "The person is using the adapter in the app, so this was stopped. Try again later, or ask the person.",
                    ),
                ),
                Ok(value) => (Over::Answered, Some(json!({"done": value}))),
                Err(why) => (Over::Failed, failed(&why)),
            };
        }
        if let Some((step, steps, text)) = progress
            && !channel.send(
                json!({"progress": [step, steps, text]})
                    .to_string()
                    .as_bytes(),
                LINE,
            )
        {
            break (Over::Stopped, None);
        }
        let left = until.saturating_duration_since(Instant::now());
        match channel.read_line(GREETING_BYTES, Some(left)) {
            Heard::Woken if !waker.stopped() => {}
            Heard::Late => {
                break (Over::Stopped, failed("This took too long and was stopped."));
            }
            // Gone, switched off, or something that does not belong here.
            _ => break (Over::Stopped, None),
        }
    };
    back.stop.store(true, Ordering::Relaxed);
    pace.ended = Some(Instant::now());
    lender.over(how);
    answer
}

fn check(list: &[Value], tool: &str, arguments: &Map<String, Value>) -> Result<(), String> {
    let known = list
        .iter()
        .find(|t| t["name"] == tool)
        .ok_or("The app does not do this.")?;
    tools::check(&known["inputSchema"], arguments)
}

/// Where the connection of the app leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leads {
    ToACar,
    ToTheDemo,
    ToARecording,
}

/// What the AI knows about one connection of the app: its own scan and its
/// own look at the car. Nothing of what the pages of the app show changes.
pub struct Loan {
    id: String,
    leads: Leads,
    car: Car,
    scan: Option<Scan>,
    private: Private,
}

impl Loan {
    /// `vin` is what the app has read. Without one the car is asked, unless
    /// the adapter is busy (`quiet`). `picked` is the model the person chose
    /// for a car that tells none. `None` when that was cut short.
    pub fn new(
        elm: &mut Elm327,
        leads: Leads,
        vin: &str,
        picked: Option<&'static VehicleGeneration>,
        quiet: bool,
        stop: &AtomicBool,
    ) -> Option<Self> {
        let mut vin = vin.trim().to_string();
        if vin.is_empty() && !quiet && !elm.without_obd() {
            vin = with_language(Language::English, || Obd2::new(elm).read_vin());
            if stop.load(Ordering::Relaxed) {
                return None;
            }
        }
        // Its texts are made here, and the app runs in the language of the person.
        let car = with_language(Language::English, || match picked {
            Some(model) if vin.is_empty() => Car::picked(model),
            _ => Car::from_vin(vin),
        });
        let mut private = Private::new(false);
        private.set_car(&car.vin, &car.info);
        Some(Self {
            id: random_id(),
            leads,
            car,
            scan: None,
            private,
        })
    }

    /// The adapter is on CAN, and this car must never be asked over it.
    pub fn never_over_can(&self, elm: &Elm327) -> bool {
        self.leads == Leads::ToACar && elm.is_can() && catalog::vin_never_over_can(&self.car.vin)
    }

    /// The car was not identified, because the adapter was busy.
    pub fn unknown(&self) -> bool {
        self.car.vin.is_empty()
    }

    /// Carries the question out. `measured` holds the values the app reads
    /// by itself right now; with it nothing goes to the adapter.
    pub fn answer(
        &mut self,
        elm: &mut Elm327,
        ask: &Ask,
        measured: Option<&[LiveValue]>,
    ) -> Result<Value, String> {
        let answer = with_language(Language::English, || self.work(elm, ask, measured));
        match answer {
            Ok(value) => Ok(self.private.value(value)),
            Err(why) => Err(self.private.text(&why)),
        }
    }

    fn work(
        &mut self,
        elm: &mut Elm327,
        ask: &Ask,
        measured: Option<&[LiveValue]>,
    ) -> Result<Value, String> {
        let real = self.leads == Leads::ToACar;
        let alarm = alarm_question(real, elm, &self.car);
        if ask.tool == "connect" {
            let source = match self.leads {
                Leads::ToACar => "car",
                Leads::ToTheDemo => crate::read::DEMO_SOURCE,
                Leads::ToARecording => "recording",
            };
            let mut answer = connected(&self.id, source, elm, &self.car);
            answer["alarm"] = json!(alarm);
            return Ok(answer);
        }
        if ask.connection != self.id {
            return Err(
                "The app has another connection by now. Call connect with the adapter app again."
                    .into(),
            );
        }
        let mut progress = |step: usize, steps: usize, text: &str| {
            ask.back.state().progress = Some((step, steps, text.to_string()));
            ask.back.waker.wake();
        };
        let mut call = Call {
            arguments: &ask.arguments,
            can_ask: false,
            reply: None,
            progress: &mut progress,
        };
        let asks_the_car = !matches!(ask.tool.as_str(), "identify_car" | "get_control_unit")
            && call
                .number("offset")
                .is_none_or(|o| o == 0 || ask.tool != "scan_control_units");
        if let (true, Some(values)) = (asks_the_car, measured) {
            if ask.tool == "read_live_values" && !call.yes("list_available") && !values.is_empty() {
                return Ok(json!({
                    "values": values.iter().map(value_row).collect::<Vec<_>>(),
                    "note": "The app is measuring right now. These are the values it reads itself; others are not possible until the person stops the measurement. Those without a pid are values of the maker or written by the person.",
                }));
            }
            // The battery page measures no values of the car, and a
            // measurement that has just begun has none yet.
            if values.is_empty() {
                return Err("The app is measuring or recording right now, and that comes first. It has no live values to pass on at the moment; everything works once the person has stopped it.".into());
            }
            return Err("The app is measuring or recording right now, and that comes first. read_live_values shows the values it reads itself; everything else works once the person has stopped it.".into());
        }
        if ask.tool == "scan_control_units"
            && asks_the_car
            && !call.yes("alarm_confirmed")
            && let Some(notice) = alarm
        {
            return Err(format!("Nothing was read yet. {notice}"));
        }
        let stop = ask.stop();
        let mut on = Reading {
            elm,
            car: &self.car,
            scan: &mut self.scan,
            full_ids: false,
            stopped: &|| stop.load(Ordering::Relaxed),
        };
        read(&ask.tool, &mut on, &mut call)
    }
}

/// The connection of the app, as the server remembers it.
pub(crate) struct Borrowed {
    pub id: String,
    /// What to ask the person before the units are read.
    pub alarm: Option<String>,
}

/// Whether the app lends its connection right now, and if it cannot, why.
pub(crate) fn there(place: &Place, program: &str) -> Result<bool, String> {
    match visit(place) {
        Ok(mut channel) => greet(&mut channel, program).map(|()| true),
        Err(NoVisit::Nobody) => Ok(false),
        // It is there, and somebody else is being served.
        Err(NoVisit::Busy) => Ok(true),
        Err(other) => Err(why_not(&other)),
    }
}

fn why_not(why: &NoVisit) -> String {
    match why {
        NoVisit::Nobody => "The app does not lend its connection. The person can switch it on in the settings of Caruspex, until the app is closed.".into(),
        NoVisit::Busy => "Another AI program is asking the app right now. Try again in a moment.".into(),
        NoVisit::Stranger => "Another user of this computer runs something under the name of the app. Nothing was sent to it.".into(),
        NoVisit::System(error) => format!("The app cannot be reached: {error}"),
    }
}

fn greet(channel: &mut Channel, program: &str) -> Result<(), String> {
    let hello = json!({"caruspex": VERSION, "program": program}).to_string();
    if !channel.send(hello.as_bytes(), LINE) {
        return Err("The app does not answer.".into());
    }
    let answer = object(channel, GREETING_BYTES).ok_or("The app does not answer.")?;
    match answer.get("caruspex").and_then(Value::as_u64) {
        Some(VERSION) => Ok(()),
        Some(newer) if newer > VERSION => {
            Err("caruspex_cli is older than the app. The person has to update caruspex_cli.".into())
        }
        _ => Err(
            "The Caruspex app is older than caruspex_cli. The person has to update the app.".into(),
        ),
    }
}

/// Asks the app. The way is opened for each question, so nobody holds it in
/// between, and closed when `stopped` says so, which ends the work there.
pub(crate) fn borrow(
    place: &Place,
    program: &str,
    tool: &str,
    arguments: &Map<String, Value>,
    stopped: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(usize, usize, &str),
) -> Result<Value, String> {
    let mut channel = visit(place).map_err(|e| why_not(&e))?;
    greet(&mut channel, program)?;
    let question = json!({"tool": tool, "arguments": arguments}).to_string();
    if !channel.send(question.as_bytes(), LINE) {
        return Err("The app does not answer.".into());
    }
    loop {
        // As long as the driver waits for an adapter before it looks again.
        let line = match channel.read_line(ANSWER_BYTES, Some(Duration::from_millis(120))) {
            Heard::Line(line) => line,
            Heard::Late | Heard::Woken if !stopped() => continue,
            Heard::Late | Heard::Woken => return Err("Stopped.".into()),
            Heard::Gone => {
                return Err(
                    "The app has closed the way: the person switched it off, or closed Caruspex."
                        .into(),
                );
            }
            Heard::TooLong => return Err("The answer of the app is too long.".into()),
        };
        let mut answer: Value =
            serde_json::from_slice(&line).map_err(|_| "The app sent something unreadable.")?;
        if let Some(done) = answer.get_mut("done") {
            return Ok(done.take());
        }
        if let Some(why) = answer["failed"].as_str() {
            return Err(why.to_string());
        }
        let step = &answer["progress"];
        let number = |i: usize| step[i].as_u64().and_then(|n| usize::try_from(n).ok());
        if let (Some(at), Some(of), Some(text)) = (number(0), number(1), step[2].as_str()) {
            progress(at, of, text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_over_it_only_reads() {
        let list = tools::list(true);
        for name in TOOLS {
            let tool = list.iter().find(|t| t["name"] == name).unwrap();
            assert_ne!(tool["annotations"]["destructiveHint"], true, "{name}");
        }
        assert!(!TOOLS.contains(&"clear_fault_codes"));
        assert!(!TOOLS.contains(&"disconnect"));
    }

    #[test]
    fn thirty_calls_a_minute_are_the_end() {
        let mut pace = Pace::default();
        let start = Instant::now();
        for i in 0..PER_MINUTE as u64 {
            assert_eq!(pace.too_many(start + Duration::from_secs(i)), None);
        }
        assert_eq!(pace.too_many(start + Duration::from_secs(40)), Some(21));
        assert_eq!(pace.too_many(start + MINUTE), None);
        assert!(pace.too_many(start + MINUTE).is_some());
    }
}
