//! Local test server for Caruspex Web: serves the built site and puts the
//! demo car of `caruspex-demo` (a simulated ELM327 with a car behind it)
//! behind `POST /emu`, so the page can be tested end to end without a car.
//!
//! ```text
//! cargo run --release -p caruspex-web --example emu_server -- target/docs-site 8765
//! ```
//!
//! Then open http://127.0.0.1:8765/web/index.html?emu=1 . The page sends
//! every command it would write to the serial port as the body of a POST
//! and gets back what the adapter prints up to its prompt. `POST /emu/reset`
//! puts a fresh demo car behind the adapter (faults stored again).
//!
//! Only for tests: it listens on 127.0.0.1, serves files below the given
//! folder and nothing else, one request at a time.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};

use caruspex_demo::{DemoClock, DemoOptions, DemoTransport};
use caruspex_link::Transport;

fn demo() -> DemoTransport {
    // Five minutes after ignition on: engine warm, faults stored. The clock
    // stands still, so every run sees the same car; the adapter delays are
    // simulated like a real clone over USB.
    let clock = DemoClock::new(300.0);
    let mut options = DemoOptions::with_clock(&clock);
    options.latency_scale = 1.0;
    DemoTransport::new(options)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().unwrap_or_else(|| "target/docs-site".into()));
    let port: u16 = args.next().and_then(|p| p.parse().ok()).unwrap_or(8765);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("port is free");
    println!(
        "serving {} on http://127.0.0.1:{port}/ (demo car at /emu)",
        root.display()
    );
    let mut car = demo();
    for stream in listener.incoming().flatten() {
        if let Err(e) = handle(stream, &root, &mut car) {
            eprintln!("request failed: {e}");
        }
    }
}

fn handle(stream: TcpStream, root: &Path, car: &mut DemoTransport) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let mut length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; length.min(4096)];
    reader.read_exact(&mut body)?;
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let path = target.split('?').next().unwrap_or("/");
    let mut out = stream;
    match (method, path) {
        ("POST", "/emu/reset") => {
            *car = demo();
            respond(&mut out, 200, "text/plain", b"ok")
        }
        ("POST", "/emu") => {
            car.write(&body);
            let mut reply = Vec::new();
            for _ in 0..400 {
                reply.extend(car.read(25));
                if reply.contains(&b'>') {
                    break;
                }
            }
            respond(&mut out, 200, "text/plain; charset=utf-8", &reply)
        }
        ("GET", _) => match file(root, path) {
            Some((bytes, kind)) => respond(&mut out, 200, kind, &bytes),
            None => respond(&mut out, 404, "text/plain", b"not found"),
        },
        _ => respond(&mut out, 405, "text/plain", b"no"),
    }
}

fn file(root: &Path, path: &str) -> Option<(Vec<u8>, &'static str)> {
    let rel = Path::new(path.trim_start_matches('/'));
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let mut full = root.join(rel);
    if full.is_dir() {
        full = full.join("index.html");
    }
    let kind = match full.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "xml" => "application/xml",
        _ => "application/octet-stream",
    };
    Some((std::fs::read(full).ok()?, kind))
}

fn respond(out: &mut TcpStream, status: u16, kind: &str, body: &[u8]) -> std::io::Result<()> {
    let reason = if status == 200 { "OK" } else { "Error" };
    write!(
        out,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    out.write_all(body)
}
