//! The server from the outside: a program on one end of two pipes, the demo
//! car, a recording or an adapter that never answers on the other. Nothing
//! here has met a real car.

use std::io::{BufReader, Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use caruspex_demo::{DemoClock, DemoOptions, DemoTransport};
use caruspex_link::Transport;
use caruspex_mcp::{Adapter, Config, Hardware, NoHardware, Opened, serve};
use serde_json::{Value, json};

struct Input(Receiver<Vec<u8>>, Vec<u8>);

impl Read for Input {
    fn read(&mut self, to: &mut [u8]) -> std::io::Result<usize> {
        if self.1.is_empty() {
            match self.0.recv() {
                Ok(data) => self.1 = data,
                Err(_) => return Ok(0),
            }
        }
        let n = to.len().min(self.1.len());
        to[..n].copy_from_slice(&self.1[..n]);
        self.1.drain(..n);
        Ok(n)
    }
}

struct Output(Sender<Vec<u8>>);

impl Write for Output {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let _ = self.0.send(data.to_vec());
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// An AI program.
struct Program {
    to: Option<Sender<Vec<u8>>>,
    from: Receiver<Vec<u8>>,
    server: Option<JoinHandle<()>>,
    next: i64,
    /// `_meta` of every request, empty for the generation with a handshake.
    meta: Value,
}

const VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const ABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";

impl Program {
    fn start(config: Config, hardware: Box<dyn Hardware>) -> Self {
        let (to, input) = channel();
        let (output, from) = channel();
        let server = std::thread::spawn(move || {
            let mut input = BufReader::new(Input(input, Vec::new()));
            serve(&mut input, Box::new(Output(output)), config, hardware);
        });
        Self {
            to: Some(to),
            from,
            server: Some(server),
            next: 0,
            meta: Value::Null,
        }
    }

    /// The generation of 2026-07-28.
    fn modern(config: Config, abilities: Value) -> Self {
        let mut p = Self::start(config, Box::new(NoHardware));
        p.meta = json!({VERSION: "2026-07-28", ABILITIES: abilities});
        p
    }

    /// The generation with a handshake.
    fn legacy(config: Config, abilities: Value) -> Self {
        Self::legacy_with(config, abilities, Box::new(NoHardware))
    }

    fn legacy_with(config: Config, abilities: Value, hardware: Box<dyn Hardware>) -> Self {
        let mut p = Self::start(config, hardware);
        let hello = p.ask(
            "initialize",
            json!({"protocolVersion": "2025-11-25", "capabilities": abilities, "clientInfo": {"name": "test", "version": "1"}}),
        );
        assert_eq!(hello["result"]["protocolVersion"], "2025-11-25");
        p.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        p
    }

    fn raw(&self, text: &str) {
        let line = format!("{text}\n").into_bytes();
        self.to.as_ref().unwrap().send(line).unwrap();
    }

    fn send(&self, message: &Value) {
        self.raw(&message.to_string());
    }

    /// The next line of the server, which must be one JSON object.
    fn read(&self) -> Value {
        let line = self.from.recv_timeout(Duration::from_secs(60)).unwrap();
        assert_eq!(line.iter().filter(|&&b| b == b'\n').count(), 1);
        let message: Value = serde_json::from_slice(&line).unwrap();
        assert_eq!(message["jsonrpc"], "2.0");
        message
    }

    fn request(&mut self, method: &str, mut params: Value) -> i64 {
        self.next += 1;
        if !self.meta.is_null() {
            params["_meta"] = self.meta.clone();
        }
        self.send(&json!({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params}));
        self.next
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.request(method, params);
        let answer = self.read();
        assert_eq!(answer["id"], id);
        answer
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        let answer = self.ask("tools/call", json!({"name": tool, "arguments": arguments}));
        answer["result"].clone()
    }

    /// The structured answer of a call that worked. The text says the same.
    fn good(&mut self, tool: &str, arguments: Value) -> Value {
        let result = self.call(tool, arguments);
        assert_eq!(result["isError"], false, "{tool}: {result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        let same: Value = serde_json::from_str(text).unwrap();
        assert_eq!(same, result["structuredContent"]);
        same
    }

    /// The text of a call that must not work.
    fn bad(&mut self, tool: &str, arguments: Value) -> String {
        let result = self.call(tool, arguments);
        assert_eq!(result["isError"], true, "{tool}: {result}");
        result["content"][0]["text"].as_str().unwrap().to_string()
    }

    fn connect(&mut self, adapter: &str) -> Value {
        self.good("connect", json!({"adapter": adapter}))["connection"].clone()
    }

    /// Closes the input and waits for the end.
    fn end(mut self) {
        self.to = None;
        self.server.take().unwrap().join().unwrap();
        assert!(self.from.try_recv().is_err(), "an answer after the end");
    }
}

fn recordings() -> Config {
    Config {
        recordings: vec![
            [env!("CARGO_MANIFEST_DIR"), "../caruspex-cli/tests/data"]
                .iter()
                .collect(),
        ],
        ..Config::default()
    }
}

fn names(tools: &Value) -> Vec<&str> {
    let tools = tools.as_array().unwrap();
    tools.iter().map(|t| t["name"].as_str().unwrap()).collect()
}

// ---------------------------------------------------------------------------
// The protocol
// ---------------------------------------------------------------------------

#[test]
fn the_handshake_agrees_on_a_version() {
    for (asked, given) in [
        ("2025-11-25", "2025-11-25"),
        ("2025-06-18", "2025-06-18"),
        ("2024-11-05", "2024-11-05"),
        ("2025-03-26", "2024-11-05"),
        ("2030-01-01", "2025-11-25"),
    ] {
        let mut p = Program::start(Config::default(), Box::new(NoHardware));
        let r = p.ask("initialize", json!({"protocolVersion": asked}));
        assert_eq!(r["result"]["protocolVersion"], given);
        assert_eq!(r["result"]["serverInfo"]["name"], "caruspex");
        assert!(r["result"]["instructions"].is_string());
        assert_eq!(p.ask("ping", json!({}))["result"], json!({}));
        let tools = p.ask("tools/list", json!({}));
        assert!(tools["result"].get("resultType").is_none());
        p.end();
    }
}

#[test]
fn the_new_generation_needs_no_handshake() {
    let mut p = Program::modern(Config::default(), json!({}));
    let r = p.ask("server/discover", json!({}))["result"].clone();
    assert_eq!(r["resultType"], "complete");
    assert_eq!(r["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(r["cacheScope"], "public");
    let info = &r["_meta"]["io.modelcontextprotocol/serverInfo"];
    assert_eq!(info["version"], env!("CARGO_PKG_VERSION"));
    for list in ["tools/list", "prompts/list"] {
        let r = p.ask(list, json!({}))["result"].clone();
        assert!(r["ttlMs"].is_u64() && r["resultType"] == "complete");
    }
    // Gone in this generation.
    assert_eq!(p.ask("ping", json!({}))["error"]["code"], -32601);

    p.meta = json!({VERSION: "2099-01-01", ABILITIES: {}});
    let e = p.ask("tools/list", json!({}))["error"].clone();
    assert_eq!(e["code"], -32022);
    assert_eq!(e["data"]["requested"], "2099-01-01");
    p.meta = json!({VERSION: "2026-07-28"});
    assert_eq!(p.ask("tools/list", json!({}))["error"]["code"], -32602);
    p.meta = Value::Null;
    assert_eq!(p.ask("tools/list", json!({}))["error"]["code"], -32602);
    p.end();
}

#[test]
fn broken_input_gets_an_error_and_the_server_goes_on() {
    let mut p = Program::legacy(Config::default(), json!({}));
    for (line, code) in [
        ("{", -32700),
        ("\u{7f}\u{0}", -32700),
        ("[]", -32600),
        ("7", -32600),
        (r#"{"id":1,"method":"ping"}"#, -32600),
        (r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#, -32600),
        (r#"{"jsonrpc":"2.0","id":{},"method":"ping"}"#, -32600),
        (r#"{"jsonrpc":"2.0","id":5}"#, -32600),
        (r#"{"jsonrpc":"2.0","id":5,"method":"no/such"}"#, -32601),
        (r#"{"jsonrpc":"2.0","id":5,"method":"tools/call"}"#, -32602),
        (
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"send_raw"}}"#,
            -32602,
        ),
        (
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"connect","arguments":[1]}}"#,
            -32602,
        ),
        (
            r#"{"jsonrpc":"2.0","id":5,"method":"prompts/get","params":{"name":"x"}}"#,
            -32602,
        ),
        (
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/list","params":{"cursor":"x"}}"#,
            -32602,
        ),
    ] {
        p.raw(line);
        assert_eq!(p.read()["error"]["code"], code, "{line}");
    }
    // Neither of these gets an answer.
    p.raw(r#"{"jsonrpc":"2.0","method":"notifications/unknown"}"#);
    p.raw(r#"{"jsonrpc":"2.0","id":"caruspex-1","result":{"action":"accept"}}"#);
    p.raw("");
    assert_eq!(p.ask("ping", json!({}))["result"], json!({}));
    assert!(p.bad("connect", json!({})).contains("adapter"));
    assert!(p.bad("connect", json!({"adapter": 5})).contains("text"));
    assert!(
        p.bad("connect", json!({"adapter": "demo", "raw": "0100"}))
            .contains("Unknown")
    );
    p.end();
}

#[test]
fn prompts_are_filled_in() {
    let mut p = Program::legacy(Config::default(), json!({}));
    let list = p.ask("prompts/list", json!({}))["result"]["prompts"].clone();
    assert_eq!(names(&list), ["check_my_car", "explain_this_code"]);
    let r = p.ask(
        "prompts/get",
        json!({"name": "explain_this_code", "arguments": {"code": "P0301", "brand": "Audi"}}),
    );
    let text = r["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();
    assert!(text.contains("P0301 of the brand Audi"), "{text}");
    p.end();
}

// ---------------------------------------------------------------------------
// The tools
// ---------------------------------------------------------------------------

/// Every reading tool on one connection, and no whole VIN in any answer.
fn read_everything(p: &mut Program, adapter: &str, vin: &str) {
    let mut all = String::new();
    let c = p.connect(adapter);
    let mut answers = Vec::new();
    let car = p.good("identify_car", json!({"connection": c}));
    assert_eq!(car["known"], true);
    assert_eq!(car["vin"], format!("{}*******", &vin[..10]));
    answers.push(car);

    let faults = p.good(
        "read_fault_codes",
        json!({"connection": c, "freeze_frames": true}),
    );
    let codes = faults["codes"].as_array().unwrap();
    assert!(!codes.is_empty());
    assert_eq!(faults["count"], codes.len());
    for code in codes {
        assert!(code["meaning"].is_string() && code["urgency"].is_string());
    }
    answers.push(faults);

    let live = p.good("read_live_values", json!({"connection": c}));
    assert!(live["values"].as_array().unwrap().len() >= 5);
    answers.push(live);
    answers.push(p.good(
        "read_live_values",
        json!({"connection": c, "list_available": true}),
    ));
    let ready = p.good("check_readiness", json!({"connection": c}));
    assert!(!ready["tests"].as_array().unwrap().is_empty());
    answers.push(ready);

    let health = p.good("check_health", json!({"connection": c, "seconds": 3}));
    assert!(health["score"].is_i64(), "{health}");
    assert!(!health["what_to_do"]["steps"].as_array().unwrap().is_empty());
    answers.push(health);

    assert!(
        p.bad("get_control_unit", json!({"connection": c, "unit": "7E0"}))
            .contains("scan")
    );
    let scan = p.good("scan_control_units", json!({"connection": c}));
    let units = scan["units"].as_array().unwrap().clone();
    assert!(!units.is_empty(), "{scan}");
    answers.push(scan);
    for unit in units {
        answers.push(p.good(
            "get_control_unit",
            json!({"connection": c, "unit": unit["unit"]}),
        ));
    }
    p.good("disconnect", json!({"connection": c}));
    let gone = p.bad("read_fault_codes", json!({"connection": c}));
    assert!(gone.contains("Call connect"), "{gone}");

    for answer in answers {
        all.push_str(&answer.to_string());
    }
    assert!(!all.contains(vin), "the VIN left in full");
    // Short enough for a conversation.
    assert!(all.len() < 60_000, "{} bytes", all.len());
}

#[test]
fn every_reading_tool_works_on_the_demo_car() {
    let mut p = Program::legacy(Config::default(), json!({}));
    let tools = p.ask("tools/list", json!({}))["result"]["tools"].clone();
    assert_eq!(names(&tools).len(), 12);
    let list = p.good("list_adapters", json!({}));
    assert_eq!(list["adapters"][0]["id"], "demo");
    p.good(
        "explain_fault_code",
        json!({"code": "P0420", "brand": "VW"}),
    );
    p.good("find_vehicle", json!({"query": "golf 4"}));
    read_everything(&mut p, "demo", DemoTransport::vin());
    p.end();
}

/// A car with four cylinders has no second bank. That is no reason to send
/// anybody to the ignition key.
#[test]
fn values_the_car_does_not_offer_are_named() {
    let mut p = Program::legacy(Config::default(), json!({}));
    let c = p.connect("demo");
    let missing = json!(["Short-term fuel trim bank 2"]);
    let ask = |pids: Value| json!({"connection": c, "pids": pids});
    let some = p.good("read_live_values", ask(json!(["0C", "08"])));
    assert_eq!(some["not_offered_by_the_car"], missing);
    assert_eq!(some["values"].as_array().unwrap().len(), 1);
    let none = p.good("read_live_values", ask(json!(["08"])));
    assert_eq!(none["not_offered_by_the_car"], missing);
    assert_eq!(none["values"], json!([]));
    p.end();
}

/// What was read before the cable came out is not the whole car: no score,
/// and no list of codes that looks complete.
#[test]
fn half_an_answer_is_not_given_out() {
    let mut p = Program::legacy_with(Config::default(), json!({}), Box::new(Cars));
    for (adapter, tool, more) in [
        (
            "pulled at the component tests",
            "check_health",
            ("seconds", json!(3)),
        ),
        (
            "pulled at the freeze frames",
            "read_fault_codes",
            ("freeze_frames", json!(true)),
        ),
    ] {
        let c = p.connect(adapter);
        let mut arguments = json!({"connection": c});
        arguments[more.0] = more.1;
        let text = p.bad(tool, arguments);
        assert!(
            text.contains("is lost") && text.contains("connect"),
            "{text}"
        );
        let text = p.bad("identify_car", json!({"connection": c}));
        assert!(text.contains("does not exist"), "{text}");
    }
    p.end();
}

#[test]
fn a_page_behind_the_last_car_does_not_say_that_nothing_was_found() {
    let mut p = Program::legacy(Config::default(), json!({}));
    let ask = |offset: i32| json!({"query": "golf", "offset": offset});
    assert_eq!(p.good("find_vehicle", ask(0))["note"], Value::Null);
    let behind = p.good("find_vehicle", ask(9000));
    assert_eq!(behind["cars"], json!([]));
    let note = behind["note"].as_str().unwrap();
    assert!(!note.contains("Nothing found"), "{note}");
    p.end();
}

#[test]
fn a_recording_is_read_like_a_car() {
    let mut p = Program::modern(recordings(), json!({}));
    let list = p.good("list_adapters", json!({}));
    let ids: Vec<&str> = list["adapters"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|a| a["id"].as_str())
        .collect();
    assert!(ids.contains(&"recording:demo.jsonl"), "{ids:?}");
    let c = p.connect("recording:demo.jsonl");
    let faults = p.good("read_fault_codes", json!({"connection": c}));
    assert!(!faults["codes"].as_array().unwrap().is_empty());
    let car = p.good("identify_car", json!({"connection": c}));
    assert!(car["vin"].as_str().unwrap().ends_with("*******"));
    let c = p.connect("recording:demo-uds.jsonl");
    let scan = p.good("scan_control_units", json!({"connection": c}));
    assert!(scan["answered"].as_u64().unwrap() > 0, "{scan}");
    p.end();
}

/// People name recordings after the car.
#[test]
fn a_vin_in_the_name_of_a_recording_is_shortened_and_still_opens() {
    let folder = Folder::new("names");
    std::fs::create_dir_all(&folder.0).unwrap();
    let demo = recordings().recordings[0].join("demo.jsonl");
    std::fs::copy(demo, folder.0.join("wvwzzz1kz6w000001.jsonl")).unwrap();
    let config = Config {
        recordings: vec![folder.0.clone()],
        ..Config::default()
    };
    let mut p = Program::legacy(config, json!({}));
    let list = p.good("list_adapters", json!({})).to_string();
    assert!(!list.contains("000001"), "{list}");
    assert!(list.contains("recording:wvwzzz1kz6*******.jsonl"), "{list}");
    p.connect("recording:wvwzzz1kz6*******.jsonl");
    p.end();
}

#[test]
fn only_released_recordings_are_opened() {
    let mut p = Program::legacy(recordings(), json!({}));
    for name in [
        "nothing.jsonl",
        "../cli.rs",
        "..\\cli.rs",
        "/etc/passwd",
        "C:\\Windows\\win.ini",
        "",
    ] {
        let text = p.bad("connect", json!({"adapter": format!("recording:{name}")}));
        assert!(text.contains("no such recording"), "{name}: {text}");
    }
    p.end();
    let mut p = Program::legacy(Config::default(), json!({}));
    let text = p.bad("connect", json!({"adapter": "recording:demo.jsonl"}));
    assert!(text.contains("--allow-recordings"), "{text}");
    p.end();
}

#[test]
fn the_whole_vin_only_leaves_with_the_switch() {
    let config = Config {
        full_ids: true,
        ..Config::default()
    };
    let mut p = Program::legacy(config, json!({}));
    let c = p.connect("demo");
    let car = p.good("identify_car", json!({"connection": c}));
    assert_eq!(car["vin"], DemoTransport::vin());
    p.end();
}

// ---------------------------------------------------------------------------
// Clearing
// ---------------------------------------------------------------------------

/// A folder of its own under the build folder, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("mcp-{name}-{}", std::process::id()));
        Self(path)
    }
    fn files(&self) -> Vec<PathBuf> {
        let entries = std::fs::read_dir(&self.0).into_iter().flatten().flatten();
        entries.map(|e| e.path()).collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn clearing(folder: &Folder) -> Config {
    Config {
        clear_dir: Some(folder.0.clone()),
        // The pause after a no has a test of its own.
        ask_pause: Duration::ZERO,
        ..Config::default()
    }
}

fn count(p: &mut Program, c: &Value) -> u64 {
    p.good("read_fault_codes", json!({"connection": c}))["count"]
        .as_u64()
        .unwrap()
}

#[test]
fn without_the_switch_nothing_clears() {
    let mut p = Program::legacy(Config::default(), json!({"elicitation": {}}));
    let c = p.connect("demo");
    let answer = p.ask(
        "tools/call",
        json!({"name": "clear_fault_codes", "arguments": {"connection": c}}),
    );
    assert_eq!(answer["error"]["code"], -32602);
    p.end();
}

#[test]
fn a_program_that_cannot_ask_clears_nothing() {
    let folder = Folder::new("cannot-ask");
    // Only links, no forms.
    for abilities in [json!({}), json!({"elicitation": {"url": {}}})] {
        let mut p = Program::legacy(clearing(&folder), abilities.clone());
        let c = p.connect("demo");
        let before = count(&mut p, &c);
        let text = p.bad("clear_fault_codes", json!({"connection": c}));
        assert!(text.contains("nothing was cleared"), "{text}");
        assert_eq!(count(&mut p, &c), before);
        p.end();

        let mut p = Program::modern(clearing(&folder), abilities);
        let c = p.connect("demo");
        let answer = p.ask(
            "tools/call",
            json!({"name": "clear_fault_codes", "arguments": {"connection": c}}),
        );
        assert_eq!(answer["error"]["code"], -32021);
        assert_eq!(count(&mut p, &c), before);
        p.end();
    }
    assert!(folder.files().is_empty());
}

#[test]
fn without_a_backup_nothing_is_cleared() {
    let folder = Folder::new("no-backup");
    std::fs::create_dir_all(&folder.0).unwrap();
    // A file where the folder should be.
    let blocked = folder.0.join("taken");
    std::fs::write(&blocked, "").unwrap();
    let config = Config {
        clear_dir: Some(blocked),
        ..Config::default()
    };
    let mut p = Program::legacy(config, json!({"elicitation": {}}));
    let c = p.connect("demo");
    let before = count(&mut p, &c);
    // The answer is the refusal, no question comes first.
    let text = p.bad("clear_fault_codes", json!({"connection": c}));
    assert!(text.contains("could not be saved"), "{text}");
    assert_eq!(count(&mut p, &c), before);
    p.end();
}

/// The AI fills in the arguments, so none of them may count as a yes or pick
/// a single control unit.
#[test]
fn no_argument_of_the_ai_is_a_yes() {
    let folder = Folder::new("arguments");
    let mut p = Program::legacy(clearing(&folder), json!({"elicitation": {}}));
    let c = p.connect("demo");
    let before = count(&mut p, &c);
    for (name, value) in [
        ("confirm", json!(true)),
        ("clear", json!(true)),
        ("unit", json!("7E0")),
    ] {
        let mut arguments = json!({"connection": c});
        arguments[name] = value;
        p.bad("clear_fault_codes", arguments);
    }
    assert_eq!(count(&mut p, &c), before);
    assert!(folder.files().is_empty());
    p.end();
}

#[test]
fn the_old_way_asks_with_a_request() {
    let folder = Folder::new("legacy");
    let mut p = Program::legacy(clearing(&folder), json!({"elicitation": {}}));
    let c = p.connect("demo");
    let before = count(&mut p, &c);
    assert!(before > 0);
    for (answer, cleared) in [
        (json!({"action": "decline"}), false),
        (json!({"action": "cancel"}), false),
        (json!({"action": "accept"}), false),
        (
            json!({"action": "accept", "content": {"clear": false}}),
            false,
        ),
        (
            json!({"action": "accept", "content": {"clear": "true"}}),
            false,
        ),
        (
            json!({"action": "accept", "content": {"clear": true}}),
            true,
        ),
    ] {
        let id = p.request(
            "tools/call",
            json!({"name": "clear_fault_codes", "arguments": {"connection": c}}),
        );
        let question = p.read();
        assert_eq!(question["method"], "elicitation/create");
        let message = question["params"]["message"].as_str().unwrap();
        assert!(
            message.contains("P0") && message.contains("fault-codes-"),
            "{message}"
        );
        // Not an answer to this question.
        p.send(&json!({"jsonrpc": "2.0", "id": "caruspex-0", "result": {"action": "accept", "content": {"clear": true}}}));
        p.send(&json!({"jsonrpc": "2.0", "id": question["id"], "result": answer}));
        let result = p.read();
        assert_eq!(result["id"], id);
        assert_eq!(
            result["result"]["structuredContent"]["cleared"], cleared,
            "{result}"
        );
        let left = count(&mut p, &c);
        assert_eq!(left == before, !cleared, "{left} codes left");
    }
    p.end();
    // Every question saved the codes first, without the whole VIN.
    let files = folder.files();
    assert_eq!(files.len(), 6);
    let saved = std::fs::read_to_string(&files[0]).unwrap();
    assert!(saved.contains("\"code\": \"P0") && !saved.contains(DemoTransport::vin()));
}

#[test]
fn the_new_way_asks_in_the_answer() {
    let folder = Folder::new("modern");
    let mut p = Program::modern(clearing(&folder), json!({"elicitation": {"form": {}}}));
    let c = p.connect("demo");
    let before = count(&mut p, &c);
    let yes = json!({"confirm": {"action": "accept", "content": {"clear": true}}});
    let again = |state: &Value, connection: &Value| json!({"name": "clear_fault_codes", "arguments": {"connection": connection}, "requestState": state, "inputResponses": yes});

    // An answer without a question.
    let made_up = p.ask("tools/call", again(&json!("0123"), &c));
    assert_eq!(made_up["result"]["isError"], true);

    let first = p.call("clear_fault_codes", json!({"connection": c}));
    assert_eq!(first["resultType"], "input_required");
    let question = &first["inputRequests"]["confirm"];
    assert_eq!(question["method"], "elicitation/create");
    assert_eq!(question["params"]["mode"], "form");
    let state = first["requestState"].clone();
    // A wrong state uses the question up.
    let wrong = p.ask("tools/call", again(&json!("0123"), &c));
    assert_eq!(wrong["result"]["isError"], true);
    let late = p.ask("tools/call", again(&state, &c));
    assert_eq!(late["result"]["isError"], true);
    assert_eq!(count(&mut p, &c), before);

    // A question of another connection.
    let state = p.call("clear_fault_codes", json!({"connection": c}))["requestState"].clone();
    let c = p.connect("demo");
    let other = p.ask("tools/call", again(&state, &c));
    assert_eq!(other["result"]["isError"], true);
    assert_eq!(count(&mut p, &c), before);

    let state = p.call("clear_fault_codes", json!({"connection": c}))["requestState"].clone();
    let done = p.ask("tools/call", again(&state, &c));
    let done = &done["result"]["structuredContent"];
    assert_eq!(done["cleared"], true);
    assert!(!done["codes_before"].as_array().unwrap().is_empty());
    // The folder often names the person.
    assert!(!done["saved_as"].as_str().unwrap().contains(['/', '\\']));
    // Once only.
    let twice = p.ask("tools/call", again(&state, &c));
    assert_eq!(twice["result"]["isError"], true);
    p.end();
}

#[test]
fn a_recording_is_not_cleared() {
    let folder = Folder::new("recording");
    let config = Config {
        clear_dir: Some(folder.0.clone()),
        ..recordings()
    };
    let mut p = Program::legacy(config, json!({"elicitation": {}}));
    let c = p.connect("recording:demo.jsonl");
    let text = p.bad("clear_fault_codes", json!({"connection": c}));
    assert!(text.contains("recording"), "{text}");
    p.end();
}

// ---------------------------------------------------------------------------
// Time, cancelling and the end
// ---------------------------------------------------------------------------

/// What was written to the adapter.
type Sent = Arc<Mutex<Vec<u8>>>;

/// An adapter that never says a word.
struct Silent;

impl Transport for Silent {
    fn write(&mut self, _data: &[u8]) -> bool {
        true
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        std::thread::sleep(Duration::from_millis(timeout_ms.min(50)));
        Vec::new()
    }
    fn flush_input(&mut self) {}
    fn name(&self) -> String {
        "silent".into()
    }
}

/// The demo car, with everything that is sent to it written down.
struct Watched(DemoTransport, Sent);

impl Transport for Watched {
    fn write(&mut self, data: &[u8]) -> bool {
        self.1.lock().unwrap().extend(data);
        self.0.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.0.read(timeout_ms)
    }
    fn flush_input(&mut self) {
        self.0.flush_input();
    }
    fn name(&self) -> String {
        self.0.name()
    }
}

struct Bench(Sent);

impl Hardware for Bench {
    fn adapters(&mut self) -> Vec<Adapter> {
        Vec::new()
    }
    fn open(&mut self, id: &str, _no_can: bool) -> Result<Opened, String> {
        let transport: Box<dyn Transport> = if id == "silent" {
            Box::new(Silent)
        } else {
            Box::new(Watched(
                DemoTransport::new(caruspex_demo::DemoOptions::default()),
                self.0.clone(),
            ))
        };
        Ok(Opened {
            transport,
            protocol_order: "6".into(),
            network_vin: String::new(),
        })
    }
}

/// What a car says instead of what the demo car would.
#[derive(Clone, Copy)]
enum Says {
    Text(&'static str),
    Nothing,
    /// Nor the adapter: somebody pulled the cable.
    Gone,
}

type Rule = fn(&str, &mut bool) -> Option<Says>;

/// A real car, as far as the server can tell: the demo car at a moment that
/// stands still, with some of its answers changed. The rule gets the line and
/// a flag it may keep.
struct Patched {
    car: DemoTransport,
    rule: Rule,
    flag: bool,
    says: Option<Says>,
}

impl Transport for Patched {
    fn write(&mut self, data: &[u8]) -> bool {
        self.says = (self.rule)(std::str::from_utf8(data).unwrap(), &mut self.flag);
        self.says.is_some() || self.car.write(data)
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        match self.says {
            None => self.car.read(timeout_ms),
            Some(Says::Text(text)) => {
                self.says = Some(Says::Nothing);
                format!("{text}\r\r>").into_bytes()
            }
            Some(Says::Nothing | Says::Gone) => {
                std::thread::sleep(Duration::from_millis(timeout_ms.min(20)));
                Vec::new()
            }
        }
    }
    fn flush_input(&mut self) {
        self.car.flush_input();
    }
    fn lost(&mut self) -> bool {
        matches!(self.says, Some(Says::Gone))
    }
    fn name(&self) -> String {
        "patched".into()
    }
}

/// The car of the id "hangs" got the command to clear. Only one test uses it
/// that way.
static HANGING: AtomicBool = AtomicBool::new(false);

/// The cars of the tests that need a real one, by the id of the adapter.
struct Cars;

impl Hardware for Cars {
    fn adapters(&mut self) -> Vec<Adapter> {
        Vec::new()
    }
    fn open(&mut self, id: &str, _no_can: bool) -> Result<Opened, String> {
        let seconds = if id.starts_with("moving") { 60.0 } else { 1.0 };
        let rule: Rule = match id {
            "no speed answer" => {
                |line, _| line.starts_with("010D").then_some(Says::Text("NO DATA"))
            }
            // Found over 0100 first, but once connected it lists no values.
            "no speed at all" => |line, connected| {
                *connected |= line.starts_with("0902");
                (*connected && line.starts_with("0100")).then_some(Says::Text("NO DATA"))
            },
            // It lists no values and no readiness test, but it has a speed.
            "moving, lists nothing" => |line, headers| {
                if line.starts_with("ATH") {
                    *headers = line.starts_with("ATH1");
                }
                let answer = match (line.get(..4)?, *headers) {
                    ("0100", false) => "410000000000",
                    ("0100", true) => "7E806410000000000",
                    ("0101", false) => "410100000000",
                    ("0101", true) => "7E806410100000000",
                    _ => return None,
                };
                Some(Says::Text(answer))
            },
            "no frames" => |line, _| line.starts_with("0202").then_some(Says::Text("BUS ERROR")),
            // The bus is gone from the moment the command went out.
            "breaks" => |line, gone| {
                *gone |= line.trim_end() == "04" || line.starts_with("041");
                (*gone && !line.starts_with("AT")).then_some(Says::Text("BUS ERROR"))
            },
            "pulled at the component tests" => {
                |line, _| line.starts_with("06").then_some(Says::Gone)
            }
            "pulled at the freeze frames" => |line, _| line.starts_with("02").then_some(Says::Gone),
            "hangs" => |line, gone| {
                if line.trim_end() == "04" || line.starts_with("041") {
                    *gone = true;
                    HANGING.store(true, Ordering::SeqCst);
                }
                gone.then_some(Says::Nothing)
            },
            "MG" => |line, _| line.starts_with("0902").then_some(Says::Text("NO DATA")),
            _ => |_, _| None,
        };
        Ok(Opened {
            transport: Box::new(Patched {
                car: DemoTransport::new(DemoOptions::with_clock(&DemoClock::new(seconds))),
                rule,
                flag: false,
                says: None,
            }),
            protocol_order: "6".into(),
            network_vin: if id == "MG" { "LSJW74U99NZ000001" } else { "" }.into(),
        })
    }
}

/// Calls a tool the old way and answers the question that comes: what it
/// said, and the result.
fn with_answer(p: &mut Program, tool: &str, c: &Value, answer: Value) -> (String, Value) {
    let id = p.request(
        "tools/call",
        json!({"name": tool, "arguments": {"connection": c}}),
    );
    let question = p.read();
    assert_eq!(question["method"], "elicitation/create", "{question}");
    p.send(&json!({"jsonrpc": "2.0", "id": question["id"], "result": answer}));
    let result = p.read();
    assert_eq!(result["id"], id);
    let message = question["params"]["message"].as_str().unwrap();
    (message.to_string(), result["result"].clone())
}

fn yes() -> Value {
    json!({"action": "accept", "content": {"clear": true, "ready": true}})
}

fn said(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

#[test]
fn a_car_that_moves_or_hides_its_speed_is_not_cleared() {
    let folder = Folder::new("speed");
    let mut p = Program::legacy_with(
        clearing(&folder),
        json!({"elicitation": {}}),
        Box::new(Cars),
    );
    let c = p.connect("moving");
    let text = p.bad("clear_fault_codes", json!({"connection": c}));
    assert!(text.contains("is moving"), "{text}");
    let c = p.connect("moving, lists nothing");
    let text = p.bad("clear_fault_codes", json!({"connection": c}));
    assert!(text.contains("is moving"), "{text}");
    let ready = p.good("check_readiness", json!({"connection": c}));
    let note = ready["note"].as_str().unwrap();
    assert!(note.contains("no readiness tests"), "{ready}");
    let c = p.connect("no speed answer");
    let text = p.bad("clear_fault_codes", json!({"connection": c}));
    assert!(text.contains("could not be read"), "{text}");
    assert!(folder.files().is_empty());

    let c = p.connect("standing");
    let (message, result) = with_answer(&mut p, "clear_fault_codes", &c, yes());
    assert!(!message.contains("tell its speed"), "{message}");
    assert_eq!(result["structuredContent"]["cleared"], true, "{result}");
    // Nothing to check it with: the person is told.
    let c = p.connect("no speed at all");
    let (message, _) = with_answer(&mut p, "clear_fault_codes", &c, yes());
    assert!(message.contains("does not tell its speed"), "{message}");
    p.end();
}

#[test]
fn freeze_frames_that_cannot_be_read_are_named() {
    let folder = Folder::new("frames");
    let mut p = Program::legacy_with(
        clearing(&folder),
        json!({"elicitation": {}}),
        Box::new(Cars),
    );
    let c = p.connect("no frames");
    let no = json!({"action": "decline"});
    let (message, _) = with_answer(&mut p, "clear_fault_codes", &c, no);
    assert!(
        message.contains("freeze frames could not be read"),
        "{message}"
    );
    let saved = std::fs::read_to_string(&folder.files()[0]).unwrap();
    assert!(saved.contains("freeze_frames_error"), "{saved}");
    p.end();
}

fn is_uncertain(text: &str) {
    assert!(
        text.contains("not certain") && text.contains("fault-codes-"),
        "{text}"
    );
    assert!(!text.contains("othing was cleared"), "{text}");
}

/// Once the command is out, the car may have cleared whatever happens next.
#[test]
fn a_connection_lost_while_clearing_is_called_uncertain() {
    let folder = Folder::new("lost");
    let mut p = Program::legacy_with(
        clearing(&folder),
        json!({"elicitation": {}}),
        Box::new(Cars),
    );
    let c = p.connect("breaks");
    let (_, result) = with_answer(&mut p, "clear_fault_codes", &c, yes());
    assert_eq!(result["isError"], true, "{result}");
    is_uncertain(said(&result));
    p.end();
}

/// The time limit and a cancel, in one test because both watch `HANGING`.
#[test]
fn a_clearing_that_is_cut_off_is_called_uncertain() {
    let folder = Folder::new("cut-off");
    // The car would be silent for eight seconds, so the limit has to be
    // shorter. On a busy computer it may hit the steps before as well; then
    // it is tried again.
    let config = Config {
        call_limit: Duration::from_secs(4),
        ..clearing(&folder)
    };
    let mut p = Program::legacy_with(config, json!({"elicitation": {}}), Box::new(Cars));
    let ask = |p: &mut Program| {
        for _ in 0..9 {
            let c = p.call("connect", json!({"adapter": "hangs"}));
            let c = &c["structuredContent"]["connection"];
            if c.is_null() {
                continue;
            }
            let id = p.request(
                "tools/call",
                json!({"name": "clear_fault_codes", "arguments": {"connection": c}}),
            );
            let question = p.read();
            if question["method"] == "elicitation/create" {
                return (id, question["id"].clone());
            }
        }
        panic!("no question in nine tries");
    };
    let hangs = || {
        let start = Instant::now();
        while !HANGING.swap(false, Ordering::SeqCst) {
            assert!(start.elapsed() < Duration::from_secs(4), "not sent");
            std::thread::sleep(Duration::from_millis(5));
        }
    };

    let (id, question) = ask(&mut p);
    p.send(&json!({"jsonrpc": "2.0", "id": question, "result": yes()}));
    hangs();
    let result = p.read();
    assert_eq!(result["id"], id);
    is_uncertain(said(&result["result"]));

    // A call that was cancelled gets no answer: the next connection tells.
    let (id, question) = ask(&mut p);
    p.send(&json!({"jsonrpc": "2.0", "id": question, "result": yes()}));
    hangs();
    p.send(&json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": id}}));
    let next = p.good("connect", json!({"adapter": "demo"}));
    is_uncertain(next["note"].as_str().unwrap());
    p.end();
}

#[test]
fn a_no_holds_for_a_while_also_on_a_new_connection() {
    let folder = Folder::new("no");
    let config = Config {
        ask_pause: Duration::from_secs(600),
        ..clearing(&folder)
    };
    let mut p = Program::legacy(config, json!({"elicitation": {}}));
    let c = p.connect("demo");
    let no = json!({"action": "decline"});
    let (_, result) = with_answer(&mut p, "clear_fault_codes", &c, no);
    assert_eq!(result["structuredContent"]["cleared"], false);
    let c = p.connect("demo");
    let text = p.bad("clear_fault_codes", json!({"connection": c}));
    assert!(text.contains("said no"), "{text}");
    assert_eq!(folder.files().len(), 1);
    p.end();
}

#[test]
fn the_number_of_backups_has_an_end() {
    let folder = Folder::new("many");
    let mut p = Program::modern(clearing(&folder), json!({"elicitation": {}}));
    let c = p.connect("demo");
    for _ in 0..10 {
        let first = p.call("clear_fault_codes", json!({"connection": c}));
        assert_eq!(first["resultType"], "input_required", "{first}");
    }
    let text = p.bad("clear_fault_codes", json!({"connection": c}));
    assert!(text.contains("too often"), "{text}");
    assert_eq!(folder.files().len(), 10);
    p.end();
}

/// The word of the AI only counts where the program cannot ask.
#[test]
fn before_a_scan_that_can_set_off_the_alarm_the_person_is_asked() {
    let start = |abilities| {
        let config = Config {
            ask_pause: Duration::ZERO,
            ..Config::default()
        };
        Program::legacy_with(config, abilities, Box::new(Cars))
    };
    let mut p = start(json!({"elicitation": {}}));
    let c = p.connect("MG");
    let id = p.request(
        "tools/call",
        json!({"name": "scan_control_units", "arguments": {"connection": c, "alarm_confirmed": true}}),
    );
    let question = p.read();
    assert_eq!(question["method"], "elicitation/create", "{question}");
    let message = question["params"]["message"].as_str().unwrap();
    assert!(message.contains("alarm"), "{message}");
    p.send(&json!({"jsonrpc": "2.0", "id": question["id"], "result": {"action": "decline"}}));
    let result = p.read();
    assert_eq!(result["id"], id);
    assert!(said(&result["result"]).contains("Nothing was read"));
    let (_, result) = with_answer(&mut p, "scan_control_units", &c, yes());
    assert_eq!(result["isError"], false, "{result}");
    p.end();

    let mut p = start(json!({}));
    let c = p.connect("MG");
    let text = p.bad("scan_control_units", json!({"connection": c}));
    assert!(text.contains("alarm_confirmed"), "{text}");
    p.good(
        "scan_control_units",
        json!({"connection": c, "alarm_confirmed": true}),
    );
    p.end();
}

/// Between the yes and the clearing the call is neither waiting nor at work.
#[test]
fn a_cancel_right_after_the_yes_is_not_lost() {
    let folder = Folder::new("cancel");
    let mut p = Program::legacy(clearing(&folder), json!({"elicitation": {}}));
    for _ in 0..5 {
        let c = p.connect("demo");
        let id = p.request(
            "tools/call",
            json!({"name": "clear_fault_codes", "arguments": {"connection": c}}),
        );
        let question = p.read();
        p.send(&json!({"jsonrpc": "2.0", "id": question["id"], "result": yes()}));
        p.send(&json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": id}}));
    }
    // Every answer read so far belonged to its connect, none to a clearing.
    p.connect("demo");
    p.end();
}

#[test]
fn recordings_that_are_not_listed_are_counted_and_still_open() {
    let folder = Folder::new("many-recordings");
    std::fs::create_dir_all(&folder.0).unwrap();
    let demo = recordings().recordings[0].join("demo.jsonl");
    for number in 10..62 {
        std::fs::copy(&demo, folder.0.join(format!("r{number}.jsonl"))).unwrap();
    }
    let config = Config {
        recordings: vec![folder.0.clone()],
        ..Config::default()
    };
    let mut p = Program::legacy(config, json!({}));
    let list = p.good("list_adapters", json!({}));
    assert!(list["note"].as_str().unwrap().contains("2 more recordings"));
    assert!(!list.to_string().contains("r61.jsonl"));
    p.connect("recording:r61.jsonl");
    p.end();
}

fn bench(config: Config) -> (Program, Sent) {
    let sent = Sent::default();
    let p = Program::legacy_with(config, json!({}), Box::new(Bench(sent.clone())));
    (p, sent)
}

#[test]
fn a_cancelled_call_ends_at_once_and_is_not_answered() {
    let (mut p, _) = bench(Config::default());
    let start = Instant::now();
    let running = p.request(
        "tools/call",
        json!({"name": "connect", "arguments": {"adapter": "silent"}}),
    );
    let waiting = p.request(
        "tools/call",
        json!({"name": "connect", "arguments": {"adapter": "silent"}}),
    );
    std::thread::sleep(Duration::from_millis(300));
    for id in [waiting, running] {
        p.send(&json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": id}}));
    }
    // The next answer belongs to the next call.
    p.connect("car");
    assert!(start.elapsed() < Duration::from_secs(5));
    p.end();
}

#[test]
fn a_call_has_a_time_limit() {
    let (mut p, _) = bench(Config {
        call_limit: Duration::from_millis(300),
        ..Config::default()
    });
    let text = p.bad("connect", json!({"adapter": "silent"}));
    assert!(text.contains("too long"), "{text}");
    p.end();
}

#[test]
fn an_unused_connection_is_closed() {
    let (mut p, sent) = bench(Config {
        idle_limit: Duration::from_millis(200),
        ..Config::default()
    });
    let c = p.connect("car");
    std::thread::sleep(Duration::from_millis(800));
    assert!(sent.lock().unwrap().ends_with(b"ATPC\r"));
    let text = p.bad("read_live_values", json!({"connection": c}));
    assert!(text.contains("Call connect"), "{text}");
    p.end();
}

/// The program ends in the middle of a scan: the scan stops and the adapter
/// still gets its goodbye.
#[test]
fn the_end_disconnects() {
    let (mut p, sent) = bench(Config::default());
    let c = p.connect("car");
    p.request(
        "tools/call",
        json!({"name": "check_health", "arguments": {"connection": c, "seconds": 60}}),
    );
    std::thread::sleep(Duration::from_millis(300));
    let start = Instant::now();
    p.end();
    assert!(start.elapsed() < Duration::from_secs(3));
    assert!(sent.lock().unwrap().ends_with(b"ATPC\r"));
}

#[test]
fn too_many_calls_are_turned_away() {
    let (mut p, _) = bench(Config::default());
    let mut ids = Vec::new();
    for _ in 0..30 {
        ids.push(p.request(
            "tools/call",
            json!({"name": "connect", "arguments": {"adapter": "silent"}}),
        ));
    }
    let text = p.read()["result"]["content"][0]["text"].to_string();
    assert!(text.contains("Too many calls"), "{text}");
    p.to = None;
    p.server.take().unwrap().join().unwrap();
}

#[test]
fn progress_comes_only_when_asked_for_and_only_rises() {
    let mut p = Program::legacy(Config::default(), json!({}));
    let id = p.request(
        "tools/call",
        json!({"name": "connect", "arguments": {"adapter": "demo"}, "_meta": {"progressToken": "t"}}),
    );
    let mut last = 0;
    let connection = loop {
        let m = p.read();
        if m["id"] == id {
            break m["result"]["structuredContent"]["connection"].clone();
        }
        assert_eq!(m["params"]["progressToken"], "t");
        let now = m["params"]["progress"].as_i64().unwrap();
        assert!(now > last);
        last = now;
    };
    assert_eq!(last, 3);
    p.good("disconnect", json!({"connection": connection}));
    p.end();
}
