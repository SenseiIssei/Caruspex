//! `caruspex_cli mcp` as an AI program starts it: the standard output is the
//! protocol and nothing else, and the program ends with its input.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

fn mcp(arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_caruspex_cli"))
        .arg("mcp")
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Closed at the end of this line, which is what ends the server.
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn the_standard_output_is_only_the_protocol() {
    let lines = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}}).to_string(),
        "no json".into(),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "explain_fault_code", "arguments": {"code": "P0420"}}}).to_string(),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}).to_string(),
    ];
    let out = mcp(&[], &(lines.join("\n") + "\n"));
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    let answers: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(answers.len(), 4);
    assert_eq!(answers[0]["result"]["serverInfo"]["name"], "caruspex");
    assert_eq!(answers[1]["error"]["code"], -32700);
    assert_eq!(answers[2]["result"]["isError"], false);
    let tools = answers[3]["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().all(|t| t["name"] != "clear_fault_codes"));
}

#[test]
fn a_wrong_start_is_said_on_the_standard_error() {
    for arguments in [
        &["--demo"][..],
        &["--allow-clear"],
        &["--allow-recordings", "no/such"],
    ] {
        let out = mcp(arguments, "");
        assert_eq!(out.status.code(), Some(1), "{arguments:?}");
        assert!(out.stdout.is_empty() && !out.stderr.is_empty());
    }
}
