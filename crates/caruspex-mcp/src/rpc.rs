//! JSON-RPC 2.0 the way MCP uses it over stdio: one message per line.

use std::io::{BufRead, Read, Write};
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

/// The longest line taken. The requests of this server are a few hundred
/// bytes; the rest is room for what a program adds in `_meta`.
const LINE_LIMIT: usize = 1 << 20;

pub const PARSE_ERROR: i32 = -32700;
pub const INVALID_REQUEST: i32 = -32600;
pub const METHOD_NOT_FOUND: i32 = -32601;
pub const INVALID_PARAMS: i32 = -32602;
pub const MISSING_CAPABILITY: i32 = -32021;
pub const UNSUPPORTED_VERSION: i32 = -32022;

#[derive(Debug, PartialEq)]
pub enum Line {
    Message(Value),
    /// Not JSON, or too long.
    Broken(&'static str),
    /// The program closed the input.
    End,
}

/// The next line that is not empty. The buffer is reused and never grows
/// beyond [`LINE_LIMIT`]; a longer line is read to its end and dropped.
pub fn read_line(input: &mut dyn BufRead, buffer: &mut Vec<u8>) -> Line {
    loop {
        buffer.clear();
        let mut part = Read::take(&mut *input, LINE_LIMIT as u64 + 1);
        match part.read_until(b'\n', buffer) {
            Ok(0) | Err(_) => return Line::End,
            Ok(_) => {}
        }
        if buffer.len() > LINE_LIMIT && buffer.last() != Some(&b'\n') {
            buffer.clear();
            buffer.shrink_to(8192);
            return if skip_line(input) {
                Line::Broken("The message is too long")
            } else {
                Line::End
            };
        }
        if buffer.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let message = serde_json::from_slice(buffer);
        // One long message must not keep its room for the rest of the day.
        buffer.clear();
        buffer.shrink_to(8192);
        return match message {
            Ok(message) => Line::Message(message),
            Err(_) => Line::Broken("Not valid JSON"),
        };
    }
}

/// Reads up to the next line break without keeping anything.
fn skip_line(input: &mut dyn BufRead) -> bool {
    loop {
        let (used, found) = match input.fill_buf() {
            Ok([]) | Err(_) => return false,
            Ok(data) => match data.iter().position(|&b| b == b'\n') {
                Some(at) => (at + 1, true),
                None => (data.len(), false),
            },
        };
        input.consume(used);
        if found {
            return true;
        }
    }
}

/// The one way to the standard output, shared by the two threads.
pub struct Out(Mutex<Box<dyn Write + Send>>);

impl Out {
    pub fn new(output: Box<dyn Write + Send>) -> Self {
        Self(Mutex::new(output))
    }

    /// Writes one message as one line. A closed pipe is no error here: the
    /// input ends with it, and that ends the server.
    pub fn send(&self, message: &Value) {
        let mut line = message.to_string();
        line.push('\n');
        let mut out = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = out.write_all(line.as_bytes());
        let _ = out.flush();
    }

    pub fn result(&self, id: &Value, result: &Value) {
        self.send(&json!({"jsonrpc": "2.0", "id": id, "result": result}));
    }

    pub fn error(&self, id: &Value, error: &RpcError) {
        let mut body = json!({"code": error.code, "message": error.message});
        if !error.data.is_null() {
            body["data"] = error.data.clone();
        }
        self.send(&json!({"jsonrpc": "2.0", "id": id, "error": body}));
    }
}

#[derive(Debug)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
    pub data: Value,
}

impl RpcError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: Value::Null,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_messages_and_long_ones_are_dropped() {
        let mut text = b"\n{\"a\":1}\r\n[[[\n".to_vec();
        text.extend(vec![b'x'; LINE_LIMIT + 100]);
        text.extend(b"\n{\"b\":2}\n");
        let mut input = std::io::BufReader::new(&text[..]);
        let mut buffer = Vec::new();
        let mut next = || read_line(&mut input, &mut buffer);
        assert_eq!(next(), Line::Message(json!({"a": 1})));
        assert_eq!(next(), Line::Broken("Not valid JSON"));
        assert_eq!(next(), Line::Broken("The message is too long"));
        assert_eq!(next(), Line::Message(json!({"b": 2})));
        assert_eq!(next(), Line::End);
    }

    /// Brackets without end must not use up the stack.
    #[test]
    fn deep_nesting_is_refused() {
        let text = "[".repeat(200_000);
        let mut input = std::io::BufReader::new(text.as_bytes());
        assert!(matches!(
            read_line(&mut input, &mut Vec::new()),
            Line::Broken(_)
        ));
    }
}
