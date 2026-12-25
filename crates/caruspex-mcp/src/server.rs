//! The server itself: reads requests, answers the cheap ones at once and
//! hands the tools to a second thread, which owns the car.
//!
//! Two generations of the protocol are spoken. In the one of 2026-07-28
//! every request says by itself which version and abilities the program
//! has; the older ones agree on that once, with `initialize`. The difference
//! matters in one place: how the person is asked before clearing.

use std::io::{BufRead, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use caruspex_i18n::{Language, with_language};
use serde_json::{Map, Value, json};

use crate::Config;
use crate::clean::{Private, from_car};
use crate::clear::uncertain;
use crate::rpc::{
    INVALID_PARAMS, INVALID_REQUEST, Line, METHOD_NOT_FOUND, MISSING_CAPABILITY, Out, PARSE_ERROR,
    RpcError, UNSUPPORTED_VERSION, read_line,
};
use crate::session::{Call, Outcome, Reply, Session};
use crate::sources::Hardware;
use crate::{lookup, prompts, tools};

/// The generation without a handshake.
const MODERN: &str = "2026-07-28";
/// The versions with `initialize`, newest first. 2025-03-26 is not among
/// them: it asks for several messages in one line.
const LEGACY: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];

/// Tool calls that may wait for the car.
const QUEUE: usize = 16;
/// How long the end waits for the adapter's goodbye.
const GOODBYE: Duration = Duration::from_secs(5);
/// The name of the one question this server asks.
const QUESTION: &str = "confirm";
/// How long a program may keep the lists. They never change while the server
/// runs.
const LIST_TTL_MS: u64 = 3_600_000;

const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";
const META_CLIENT: &str = "io.modelcontextprotocol/clientInfo";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";

fn server_info() -> Value {
    json!({
        "name": "caruspex",
        "title": "Caruspex",
        "version": env!("CARGO_PKG_VERSION"),
        "websiteUrl": "https://github.com/SenseiIssei/Caruspex"
    })
}

fn capabilities() -> Value {
    json!({"tools": {}, "prompts": {}})
}

/// What a program calls itself, for the person at the app.
fn program(info: &Value) -> String {
    let name = info["title"].as_str().or(info["name"].as_str());
    from_car(name.unwrap_or_default())
}

/// Whether the program shows a form to the person. An empty object means
/// forms, too.
fn can_ask(capabilities: &Value) -> bool {
    capabilities["elicitation"]
        .as_object()
        .is_some_and(|e| e.is_empty() || e.contains_key("form"))
}

/// A tool call on its way to the car.
struct Job {
    id: Value,
    tool: String,
    arguments: Map<String, Value>,
    modern: bool,
    can_ask: bool,
    progress_token: Option<Value>,
    /// The name the AI program gives itself.
    program: String,
    reply: Option<Reply>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    Cancelled,
    TooLong,
}

/// What both threads know about the work.
#[derive(Default)]
struct State {
    /// Calls that wait. One that is cancelled leaves the list and is skipped.
    waiting: Vec<Value>,
    /// The call the worker has taken, from its first step to its answer, and
    /// whether it was cancelled. Between two steps nothing else knows it.
    current: Option<(Value, bool)>,
    /// The step at work, with a number so that a late clock cannot hit the
    /// next one.
    running: Option<(Value, u64)>,
    stop: Option<Stop>,
    /// The question of ours that is open: its id and the call it is for.
    question: Option<(String, Value)>,
    ending: bool,
}

struct Shared {
    state: Mutex<State>,
    /// Ends a running command of the driver; see `Elm327::set_interrupt`.
    interrupt: Arc<AtomicBool>,
    out: Out,
}

impl State {
    fn cancelled(&self) -> bool {
        matches!(self.current, Some((_, true)))
    }
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn interrupted(&self) -> bool {
        self.interrupt.load(Ordering::Relaxed)
    }

    /// Ends the call with this number, unless it is over already.
    fn stop(&self, number: u64, why: Stop) {
        let mut state = self.state();
        if state.running.as_ref().is_some_and(|(_, n)| *n == number) && state.stop.is_none() {
            state.stop = Some(why);
            self.interrupt.store(true, Ordering::Relaxed);
        }
    }
}

/// Runs the server until the input ends. Answers go to `output`, one JSON
/// object per line, and nothing else does.
pub fn serve(
    input: &mut dyn BufRead,
    output: Box<dyn Write + Send>,
    config: Config,
    hardware: Box<dyn Hardware>,
) {
    let shared = Arc::new(Shared {
        state: Mutex::default(),
        interrupt: Arc::default(),
        out: Out::new(output),
    });
    let (jobs, work) = sync_channel::<Job>(QUEUE);
    let (answers, answered) = channel::<Option<Value>>();
    let (gone, ended) = channel::<()>();
    let clearing = config.clear_dir.is_some();
    let worker = {
        let shared = shared.clone();
        std::thread::Builder::new()
            .name("caruspex-mcp-car".into())
            .spawn(move || {
                with_language(Language::English, || {
                    let session = Session::new(config, hardware, shared.interrupt.clone());
                    Worker {
                        shared,
                        session,
                        answered,
                        count: 0,
                    }
                    .run(&work);
                });
                drop(gone);
            })
    };
    if worker.is_err() {
        return;
    }

    let mut front = Front {
        shared: shared.clone(),
        jobs,
        answers,
        tools: tools::list(clearing),
        legacy: None,
        program: String::new(),
    };
    let mut buffer = Vec::new();
    with_language(Language::English, || {
        loop {
            match read_line(input, &mut buffer) {
                Line::Message(message) => front.message(message),
                Line::Broken(why) => shared
                    .out
                    .error(&Value::Null, &RpcError::new(PARSE_ERROR, why)),
                Line::End => break,
            }
        }
    });

    // The program is gone: stop what runs, close the adapter, and leave even
    // if a driver hangs.
    {
        let mut state = shared.state();
        state.ending = true;
        state.waiting.clear();
        shared.interrupt.store(true, Ordering::Relaxed);
    }
    let _ = front.answers.send(None);
    drop(front);
    let _ = ended.recv_timeout(GOODBYE);
}

/// The thread that reads.
struct Front {
    shared: Arc<Shared>,
    jobs: SyncSender<Job>,
    /// The person's answers to a question sent the old way, `None` to wake
    /// the worker up.
    answers: Sender<Option<Value>>,
    tools: Vec<Value>,
    /// Set by `initialize`: the abilities of the program.
    legacy: Option<Value>,
    /// And its name.
    program: String,
}

/// What a request says about the program that sent it.
struct Client {
    modern: bool,
    can_ask: bool,
}

impl Front {
    fn message(&mut self, message: Value) {
        let invalid = |id: &Value, why: &str| {
            self.shared
                .out
                .error(id, &RpcError::new(INVALID_REQUEST, why));
        };
        let Value::Object(mut message) = message else {
            return invalid(&Value::Null, "A message is one JSON object");
        };
        let id = message.remove("id");
        let good_id = id.clone().filter(|id| id.is_string() || id.is_number());
        if message.get("jsonrpc") != Some(&json!("2.0")) {
            return invalid(&good_id.unwrap_or_default(), "jsonrpc must be 2.0");
        }
        let params = message.remove("params").unwrap_or_default();
        match (message.get("method").and_then(Value::as_str), id) {
            (Some(method), None) => self.notification(method, &params),
            (Some(method), Some(_)) => {
                let Some(id) = good_id else {
                    return invalid(&Value::Null, "id must be a text or a number");
                };
                match self.request(&id, method, params) {
                    Ok(Some(result)) => self.shared.out.result(&id, &result),
                    Ok(None) => {}
                    Err(error) => self.shared.out.error(&id, &error),
                }
            }
            (None, Some(id)) if message.contains_key("result") || message.contains_key("error") => {
                self.answer(&id, message.remove("result").unwrap_or_default());
            }
            _ => invalid(&good_id.unwrap_or_default(), "method is missing"),
        }
    }

    /// An answer to a question of ours. Everything else is thrown away, so
    /// nothing piles up.
    fn answer(&self, id: &Value, result: Value) {
        let mut state = self.shared.state();
        if state
            .question
            .take_if(|(open, _)| Some(open.as_str()) == id.as_str())
            .is_some()
        {
            let _ = self.answers.send(Some(result));
        }
    }

    fn notification(&self, method: &str, params: &Value) {
        if method != "notifications/cancelled" {
            return;
        }
        let id = &params["requestId"];
        let mut state = self.shared.state();
        state.waiting.retain(|waiting| waiting != id);
        if let Some((current, cancelled)) = &mut state.current
            && current == id
        {
            *cancelled = true;
        }
        if state.question.take_if(|(_, call)| call == id).is_some() {
            let _ = self.answers.send(None);
        }
        let running = state
            .running
            .as_ref()
            .filter(|(running, _)| running == id)
            .map(|(_, number)| *number);
        drop(state);
        if let Some(number) = running {
            self.shared.stop(number, Stop::Cancelled);
        }
    }

    /// Which generation a request belongs to.
    fn client(&self, params: &Value) -> Result<Client, RpcError> {
        let meta = &params["_meta"];
        if let Some(version) = meta.get(META_VERSION) {
            if version != MODERN {
                return Err(RpcError {
                    code: UNSUPPORTED_VERSION,
                    message: "Unsupported protocol version".into(),
                    data: json!({"supported": [MODERN], "requested": version}),
                });
            }
            let Some(abilities) = meta.get(META_CAPABILITIES).filter(|c| c.is_object()) else {
                return Err(RpcError::new(
                    INVALID_PARAMS,
                    format!("_meta must carry {META_CAPABILITIES}"),
                ));
            };
            return Ok(Client {
                modern: true,
                can_ask: can_ask(abilities),
            });
        }
        match &self.legacy {
            Some(abilities) => Ok(Client {
                modern: false,
                can_ask: can_ask(abilities),
            }),
            None => Err(RpcError::new(
                INVALID_PARAMS,
                format!("_meta must carry {META_VERSION}, or start with initialize"),
            )),
        }
    }

    /// The result to send now, or `None` when the worker answers.
    fn request(
        &mut self,
        id: &Value,
        method: &str,
        params: Value,
    ) -> Result<Option<Value>, RpcError> {
        match method {
            "initialize" => return Ok(Some(self.initialize(&params))),
            // Older programs send it at any time, also before the handshake.
            "ping" if params["_meta"].get(META_VERSION).is_none() => return Ok(Some(json!({}))),
            _ => {}
        }
        let client = self.client(&params)?;
        if params.get("cursor").is_some_and(|c| !c.is_null()) {
            return Err(RpcError::new(INVALID_PARAMS, "There are no further pages"));
        }
        let (result, listed) = match method {
            "server/discover" if client.modern => (
                json!({
                    "supportedVersions": [MODERN],
                    "capabilities": capabilities(),
                    "instructions": tools::INSTRUCTIONS,
                }),
                true,
            ),
            "tools/list" => (json!({"tools": self.tools}), true),
            "prompts/list" => (json!({"prompts": prompts::list()}), true),
            "prompts/get" => {
                let name = params["name"].as_str().unwrap_or_default();
                let empty = Map::new();
                let arguments = params["arguments"].as_object().unwrap_or(&empty);
                let messages = prompts::get(name, arguments)
                    .map_err(|why| RpcError::new(INVALID_PARAMS, why))?;
                (json!({"messages": messages}), false)
            }
            "tools/call" => match self.call(id, params, &client)? {
                Some(result) => (result, false),
                None => return Ok(None),
            },
            _ => return Err(RpcError::new(METHOD_NOT_FOUND, "Method not found")),
        };
        Ok(Some(dress(result, client.modern, listed)))
    }

    fn initialize(&mut self, params: &Value) -> Value {
        let asked = params["protocolVersion"].as_str().unwrap_or_default();
        let version = LEGACY
            .into_iter()
            .find(|v| *v == asked)
            // The one version in between is answered with the one before it,
            // anything newer with our newest.
            .unwrap_or(if asked == "2025-03-26" {
                LEGACY[2]
            } else {
                LEGACY[0]
            });
        self.legacy = Some(params["capabilities"].clone());
        self.program = program(&params["clientInfo"]);
        json!({
            "protocolVersion": version,
            "capabilities": capabilities(),
            "serverInfo": server_info(),
            "instructions": tools::INSTRUCTIONS,
        })
    }

    fn call(
        &self,
        id: &Value,
        mut params: Value,
        client: &Client,
    ) -> Result<Option<Value>, RpcError> {
        let name = params["name"].as_str().unwrap_or_default().to_string();
        let Some(tool) = self.tools.iter().find(|t| t["name"] == name.as_str()) else {
            return Err(RpcError::new(INVALID_PARAMS, "Unknown tool"));
        };
        let arguments = match params["arguments"].take() {
            Value::Object(arguments) => arguments,
            Value::Null => Map::new(),
            _ => {
                return Err(RpcError::new(INVALID_PARAMS, "arguments must be an object"));
            }
        };
        let private = Private::default();
        if let Err(why) = tools::check(&tool["inputSchema"], &arguments) {
            return Ok(Some(failed(&private, &why)));
        }
        let text = |key: &str| arguments.get(key).and_then(Value::as_str).unwrap_or("");
        let number = |key: &str| arguments.get(key).and_then(Value::as_u64).unwrap_or(0);
        // These two only look something up and do not wait behind a scan.
        match name.as_str() {
            "explain_fault_code" => {
                return Ok(Some(
                    match lookup::explain(text("code"), text("brand").trim()) {
                        Ok(value) => done(&private, value),
                        Err(why) => failed(&private, &why),
                    },
                ));
            }
            "find_vehicle" => {
                let year = i32::try_from(number("year")).unwrap_or(0);
                let offset = usize::try_from(number("offset")).unwrap_or(0);
                return Ok(Some(done(
                    &private,
                    lookup::find_vehicle(text("query"), year, offset),
                )));
            }
            _ => {}
        }
        // The answer to a question comes with a repeated call.
        let reply = params["requestState"].as_str().map(|state| {
            let answer = &params["inputResponses"][QUESTION];
            reply(state, answer)
        });
        let token = &params["_meta"]["progressToken"];
        let job = Job {
            id: id.clone(),
            tool: name,
            arguments,
            modern: client.modern,
            can_ask: client.can_ask,
            program: match params["_meta"].get(META_CLIENT) {
                Some(info) => program(info),
                None => self.program.clone(),
            },
            progress_token: (token.is_string() || token.is_number()).then(|| token.clone()),
            reply: reply.filter(|_| client.modern),
        };
        self.shared.state().waiting.push(id.clone());
        if self.jobs.try_send(job).is_err() {
            self.shared.state().waiting.retain(|waiting| waiting != id);
            return Ok(Some(failed(
                &private,
                "Too many calls are waiting. Wait for their answers first.",
            )));
        }
        Ok(None)
    }
}

/// The person's answer as a program sends it, the new and the old way.
fn reply(state: &str, answer: &Value) -> Reply {
    Reply {
        state: state.to_string(),
        action: answer["action"].as_str().unwrap_or("cancel").to_string(),
        content: answer["content"].clone(),
    }
}

/// Adds what the new generation wants in every result.
fn dress(mut result: Value, modern: bool, listed: bool) -> Value {
    if modern {
        if result.get("resultType").is_none() {
            result["resultType"] = "complete".into();
        }
        result["_meta"] = json!({META_SERVER: server_info()});
        if listed {
            result["ttlMs"] = LIST_TTL_MS.into();
            result["cacheScope"] = "public".into();
        }
    }
    result
}

fn done(private: &Private, value: Value) -> Value {
    let value = private.value(value);
    json!({
        "content": [{"type": "text", "text": value.to_string()}],
        "structuredContent": value,
        "isError": false,
    })
}

fn failed(private: &Private, why: &str) -> Value {
    json!({
        "content": [{"type": "text", "text": private.text(why.trim())}],
        "isError": true,
    })
}

/// The thread that owns the car.
struct Worker {
    shared: Arc<Shared>,
    session: Session,
    answered: Receiver<Option<Value>>,
    count: u64,
}

/// How one step of a call ended.
enum Step {
    Outcome(Outcome),
    Stopped(Stop),
    /// The input is closed, nobody waits for an answer.
    Ending,
}

impl Worker {
    fn run(&mut self, work: &Receiver<Job>) {
        loop {
            let job = if self.session.link.is_some() {
                match work.recv_timeout(self.session.config.idle_limit) {
                    Ok(job) => job,
                    Err(RecvTimeoutError::Timeout) => {
                        self.session.close();
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            } else {
                match work.recv() {
                    Ok(job) => job,
                    Err(_) => break,
                }
            };
            self.job(job);
        }
        self.session.close();
    }

    fn job(&mut self, job: Job) {
        // Cancelled while it waited, or the end came first.
        {
            let mut state = self.shared.state();
            let Some(at) = state.waiting.iter().position(|id| *id == job.id) else {
                return;
            };
            state.waiting.remove(at);
            state.current = Some((job.id.clone(), false));
        }
        self.steps(job);
        self.shared.state().current = None;
    }

    fn steps(&mut self, mut job: Job) {
        loop {
            let outcome = match self.step(&job) {
                Step::Outcome(outcome) => outcome,
                Step::Ending | Step::Stopped(Stop::Cancelled) => return,
                Step::Stopped(Stop::TooLong) => {
                    let mut why = "This took too long and was stopped. The connection is closed; call connect again.".to_string();
                    if let Some(file) = self.session.uncertain.take() {
                        why = format!("{why} {}", uncertain(&file));
                    }
                    return self.finish(&job, failed(&self.session.private, &why));
                }
            };
            let result = match outcome {
                Outcome::Done(value) => done(&self.session.private, value),
                Outcome::Failed(why) => failed(&self.session.private, &why),
                Outcome::CannotAsk if job.modern => {
                    return self.shared.out.error(
                        &job.id,
                        &RpcError {
                            code: MISSING_CAPABILITY,
                            message: "Clearing needs a program that can ask the person (elicitation). Nothing was cleared.".into(),
                            data: json!({"requiredCapabilities": {"elicitation": {}}}),
                        },
                    );
                }
                Outcome::CannotAsk => failed(
                    &self.session.private,
                    "This program cannot show the person the question that comes before clearing, so nothing was cleared. The Caruspex app and caruspex_cli clear can do it.",
                ),
                Outcome::Ask {
                    message,
                    schema,
                    state,
                } => {
                    let question = json!({
                        "method": "elicitation/create",
                        "params": {"mode": "form", "message": message, "requestedSchema": schema},
                    });
                    if job.modern {
                        json!({
                            "resultType": "input_required",
                            "inputRequests": {QUESTION: question},
                            "requestState": state,
                        })
                    } else {
                        let Some(answer) = self.ask(&job.id, question) else {
                            return;
                        };
                        job.reply = Some(reply(&state, &answer));
                        continue;
                    }
                }
            };
            return self.finish(&job, result);
        }
    }

    fn finish(&self, job: &Job, result: Value) {
        self.shared
            .out
            .result(&job.id, &dress(result, job.modern, false));
    }

    /// Runs the tool once, under the clock.
    fn step(&mut self, job: &Job) -> Step {
        self.count += 1;
        let number = self.count;
        {
            let mut state = self.shared.state();
            if state.ending {
                return Step::Ending;
            }
            // Cancelled between two steps, a yes just given included.
            if state.cancelled() {
                return Step::Stopped(Stop::Cancelled);
            }
            state.running = Some((job.id.clone(), number));
            state.stop = None;
            self.shared.interrupt.store(false, Ordering::Relaxed);
        }
        // The clock lives as long as the call and sleeps all the time.
        let (over, clock) = channel::<()>();
        let limit = self.session.config.call_limit;
        let shared = self.shared.clone();
        let _ = std::thread::Builder::new()
            .name("caruspex-mcp-clock".into())
            .spawn(move || {
                if clock.recv_timeout(limit) == Err(RecvTimeoutError::Timeout) {
                    shared.stop(number, Stop::TooLong);
                }
            });

        let shared = &self.shared;
        let mut last = 0;
        let mut progress = |step: usize, steps: usize, text: &str| {
            let Some(token) = &job.progress_token else {
                return;
            };
            // Only ever upwards, and nothing after a cancel.
            if shared.interrupted() || step < last {
                return;
            }
            last = step + 1;
            shared.out.send(&json!({
                "jsonrpc": "2.0",
                "method": "notifications/progress",
                "params": {"progressToken": token, "progress": last, "total": steps, "message": text},
            }));
        };
        let mut call = Call {
            arguments: &job.arguments,
            can_ask: job.can_ask,
            reply: job.reply.as_ref(),
            progress: &mut progress,
        };
        let session = &mut self.session;
        session.program.clone_from(&job.program);
        // A bug in one tool must not take the others along.
        let outcome = catch_unwind(AssertUnwindSafe(|| session.run(&job.tool, &mut call)));
        drop(over);
        self.end(outcome)
    }

    /// Decides whether the outcome goes out or the step was cut off.
    fn end(&mut self, outcome: std::thread::Result<Outcome>) -> Step {
        let settled = std::mem::take(&mut self.session.settled);
        let (stop, ending) = {
            let mut state = self.shared.state();
            state.running = None;
            (state.stop.take(), state.ending)
        };
        if ending {
            return Step::Ending;
        }
        if let Some(stop) = stop {
            // Cut off in the middle, the adapter may be set up for some
            // unit: a new connection starts from a known state.
            self.session.close();
            return Step::Stopped(stop);
        }
        match outcome {
            Ok(outcome) => {
                if settled {
                    self.session.uncertain = None;
                }
                Step::Outcome(outcome)
            }
            Err(_) => {
                self.session.close();
                let mut why = "Caruspex ran into an error of its own. The connection is closed; call connect again.".to_string();
                if let Some(file) = self.session.uncertain.take() {
                    why = format!("{why} {}", uncertain(&file));
                }
                Step::Outcome(Outcome::Failed(why))
            }
        }
    }

    /// Asks the person the old way, with a request of our own, and waits.
    /// `None` when the call was cancelled or the program is gone; no answer
    /// in time counts as a no.
    fn ask(&mut self, call: &Value, question: Value) -> Option<Value> {
        self.count += 1;
        let number = self.count;
        let id = format!("caruspex-{number}");
        {
            let mut state = self.shared.state();
            if state.ending || state.cancelled() {
                return None;
            }
            // A yes that came just after the time was up belongs to the
            // question before and must not count for this one. Answers are
            // sent under the same lock, so none slips through.
            while self.answered.try_recv().is_ok() {}
            state.question = Some((id.clone(), call.clone()));
        }
        let mut message = question;
        message["jsonrpc"] = "2.0".into();
        message["id"] = id.into();
        self.shared.out.send(&message);
        let answer = self
            .answered
            .recv_timeout(self.session.config.answer_limit)
            .unwrap_or_else(|_| Some(json!({"action": "cancel"})));
        self.shared.state().question = None;
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::NoHardware;

    /// The clearing is over, but a cancel or the time limit comes before its
    /// answer is out: somebody still has to say something about it.
    #[test]
    fn a_finished_clearing_is_not_forgotten_when_its_answer_is() {
        let shared = Arc::new(Shared {
            state: Mutex::default(),
            interrupt: Arc::default(),
            out: Out::new(Box::new(std::io::sink())),
        });
        let session = Session::new(
            Config::default(),
            Box::new(NoHardware),
            shared.interrupt.clone(),
        );
        let mut worker = Worker {
            shared,
            session,
            answered: channel().1,
            count: 0,
        };
        for stop in [Some(Stop::Cancelled), Some(Stop::TooLong), None] {
            worker.session.uncertain = Some("backup.json".into());
            worker.session.settled = true;
            worker.shared.state().stop = stop;
            let step = worker.end(Ok(Outcome::Done(json!({"cleared": true}))));
            assert_eq!(matches!(step, Step::Outcome(_)), stop.is_none());
            assert_eq!(worker.session.uncertain.is_some(), stop.is_some());
        }
        // Another tool in between does not make it certain.
        worker.session.uncertain = Some("backup.json".into());
        worker.end(Ok(Outcome::Done(json!({}))));
        assert!(worker.session.uncertain.is_some());
    }
}
