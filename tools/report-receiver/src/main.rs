//! Takes the anonymous problem reports of Caruspex behind a web server and
//! hands them to the mail server of the receiving domain. It never sees or
//! writes an address of a sender, needs no password and sleeps when nothing
//! comes. README.md says how to run it.
#![forbid(unsafe_code)]

mod file;
mod http;
mod mail;
mod report;
mod spool;

use std::net::TcpListener;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use mail::{Failure, Mail, Mailer};
use report::Report;
use spool::Spool;

/// Connections that are served at the same time; further ones queue up.
const WORKERS: usize = 4;
const STACK: usize = 256 * 1024;
/// The pause after a mail that did not get out, doubled up to an hour.
const FIRST_PAUSE: Duration = Duration::from_secs(60);
const LONGEST_PAUSE: Duration = Duration::from_secs(3600);

#[derive(Debug, Default)]
struct Config {
    listen: String,
    spool: PathBuf,
    /// Empty: nothing is mailed, the reports only lie in the spool.
    servers: Vec<(String, u16)>,
    from: String,
    to: String,
}

impl Config {
    fn read(text: &str) -> Result<Self, String> {
        let mut config = Self::default();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or(format!("not key = value: {line}"))?;
            let value = value.trim();
            match key.trim() {
                "listen" => config.listen = value.into(),
                "spool" => config.spool = value.into(),
                "mail_server" => {
                    for server in value.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                        let (host, port) = server.split_once(':').unwrap_or((server, "25"));
                        let port = port.parse().map_err(|_| format!("no port: {server}"))?;
                        config.servers.push((host.into(), port));
                    }
                }
                "from" => config.from = address(value)?,
                "to" => config.to = address(value)?,
                other => return Err(format!("unknown key: {other}")),
            }
        }
        if config.listen.is_empty() || config.spool.as_os_str().is_empty() {
            return Err("listen and spool are needed".into());
        }
        if !config.servers.is_empty() && (config.from.is_empty() || config.to.is_empty()) {
            return Err("from and to are needed with mail_server".into());
        }
        Ok(config)
    }
}

fn address(value: &str) -> Result<String, String> {
    let fine = value.split('@').count() == 2
        && value.split('@').all(|p| !p.is_empty())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"@.-_+".contains(&b));
    fine.then(|| value.to_string())
        .ok_or(format!("no mail address: {value}"))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Like K7M4-2QX9: random, no letters that look like digits.
fn number() -> Option<String> {
    const LETTERS: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    let mut random = [0_u8; 8];
    rustls::crypto::ring::default_provider()
        .secure_random
        .fill(&mut random)
        .ok()?;
    let mut number: String = random
        .iter()
        .map(|b| char::from(LETTERS[usize::from(b % 32)]))
        .collect();
    number.insert(4, '-');
    Some(number)
}

/// Takes what a request brings and gives it a number, or the status to
/// answer with.
fn take(stream: &mut impl http::Source, spool: &Spool) -> Result<String, u16> {
    let request = http::read(stream)?;
    let number = number().ok_or(503_u16)?;
    if request.is_file {
        spool.take_file(&number, now(), |file| request.body_into(stream, file))?;
    } else {
        let report = Report::parse(&request.body(stream)?).ok_or(422_u16)?;
        spool
            .take(&report, &number, now())
            .map_err(|spool::Busy| 503_u16)?;
    }
    Ok(number)
}

fn serve(listener: &TcpListener, spool: &Spool) -> ! {
    loop {
        // The address of the other side is not even looked at.
        let Ok((mut stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(200));
            continue;
        };
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        let (status, body) = match take(&mut stream, spool) {
            Ok(number) => (200, format!(r#"{{"number":"{number}"}}"#)),
            Err(status) => (status, String::new()),
        };
        http::answer(&mut stream, status, &body);
        if status != 200 {
            http::let_finish(stream);
        }
    }
}

enum Left {
    Nothing,
    /// Mails the server refuses; the others got out.
    Refused,
    /// The mail server cannot be reached or wants to be asked later.
    Everything,
}

/// Mails what waits.
fn empty(spool: &Spool, mailer: &Mailer) -> Left {
    let mut left = Left::Nothing;
    for waiting in spool.waiting() {
        let Ok(text) = waiting.text() else { continue };
        let date = jiff::fmt::rfc2822::DateTimePrinter::new()
            .timestamp_to_string(&jiff::Timestamp::now())
            .unwrap_or_default();
        let id = format!("{}-{}", now(), number().unwrap_or_default());
        match mailer.send(&Mail {
            problem: &waiting.problem,
            id: &id,
            date: &date,
            text: &text,
            file: waiting.file(),
        }) {
            Ok(()) => waiting.done(),
            Err(Failure::Refused(why)) => {
                eprintln!("a mail was refused: {why}");
                left = Left::Refused;
            }
            Err(Failure::Later(why)) => {
                eprintln!("mail does not get out: {why}");
                return Left::Everything;
            }
        }
    }
    left
}

fn post(spool: &Spool, mailer: Option<&Mailer>) -> ! {
    let mut pause = FIRST_PAUSE;
    let mut not_before = 0;
    loop {
        let tidy = spool.tidy(now());
        let mut again = None;
        if let Some(mailer) = mailer {
            // A new report does not shorten the pause after a failure.
            if now() >= not_before {
                match empty(spool, mailer) {
                    Left::Everything => {
                        not_before = now() + pause.as_secs();
                        pause = (pause * 2).min(LONGEST_PAUSE);
                    }
                    Left::Refused => again = Some(LONGEST_PAUSE),
                    Left::Nothing => pause = FIRST_PAUSE,
                }
            }
            if not_before > now() {
                again = Some(Duration::from_secs(not_before - now()));
            }
        }
        spool.sleep(match (tidy, again) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        });
    }
}

fn run() -> Result<(), String> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: caruspex-report-receiver <config file>")?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let config = Config::read(&text)?;
    let spool = Arc::new(Spool::open(&config.spool).map_err(|e| format!("spool: {e}"))?);
    let listener = Arc::new(TcpListener::bind(&config.listen).map_err(|e| format!("listen: {e}"))?);
    let threads = |n: usize| {
        std::thread::Builder::new()
            .name(format!("worker-{n}"))
            .stack_size(STACK)
    };
    for n in 0..WORKERS {
        let (listener, spool) = (listener.clone(), spool.clone());
        threads(n)
            .spawn(move || serve(&listener, &spool))
            .map_err(|e| e.to_string())?;
    }
    let mailer = (!config.servers.is_empty()).then(|| Mailer {
        servers: config.servers,
        from: config.from,
        to: config.to,
        tls: mail::tls(mail::usual_roots()),
    });
    eprintln!(
        "ready, {}",
        if mailer.is_some() {
            "with mail"
        } else {
            "keeping reports only"
        }
    );
    post(&spool, mailer.as_ref())
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("{e}");
    }
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    use super::*;

    #[test]
    fn config() {
        let example = include_str!("../config.example");
        let config = Config::read(example).expect("the example");
        assert_eq!(config.servers[0], ("mx.example.org".into(), 25));
        for bad in [
            "",
            "listen = a",
            "what = 1",
            "listen",
            "listen = a\nspool = b\nmail_server = c",
            "from = a@b\r x",
            "to = a <a@b>",
            "to = a@b@c",
        ] {
            assert!(Config::read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn numbers_the_app_understands() {
        let n = number().expect("random");
        assert_eq!(n.len(), 9);
        assert!(
            n.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
        );
        assert_ne!(Some(n), number());
    }

    #[test]
    fn a_report_over_the_network() {
        let dir = std::env::temp_dir().join(format!("caruspex-receiver-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let spool = Arc::new(Spool::open(&dir).expect("spool"));
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let address = listener.local_addr().expect("address");
        let served = spool.clone();
        std::thread::spawn(move || serve(&listener, &served));
        let send = |kind: &str, body: &[u8]| {
            let mut stream = TcpStream::connect(address).expect("connect");
            write!(
                stream,
                "POST / HTTP/1.1\r\nContent-Type: application/{kind}\r\nContent-Length: {}\r\n\r\n",
                body.len()
            )
            .expect("write");
            stream.write_all(body).expect("write");
            let mut answer = String::new();
            stream.read_to_string(&mut answer).expect("read");
            answer
        };
        let ask = |body: &str| send("json", body.as_bytes());
        let good = ask(r#"{"format":"caruspex-report","version":1,"kind":"test","app":"1"}"#);
        assert!(
            good.starts_with("HTTP/1.1 200 ") && good.contains(r#"{"number":""#),
            "{good}"
        );
        assert!(ask("{}").starts_with("HTTP/1.1 422 "));
        // The answer arrives although not everything was read.
        assert!(ask(&"x".repeat(100_000)).starts_with("HTTP/1.1 413 "));
        let waiting = spool.waiting();
        assert_eq!(waiting.len(), 1);
        let text = waiting[0].text().expect("text");
        assert!(!text.contains("127.0.0.1"), "{text}");
        waiting[0].done();

        let zip = file::tests::check_file(&file::tests::REAL, &[b'x'; 200_000]);
        let answer = send("zip", &zip);
        assert!(answer.starts_with("HTTP/1.1 200 "), "{answer}");
        assert!(send("zip", b"PK\x03\x04").starts_with("HTTP/1.1 422 "));
        let waiting = spool.waiting();
        assert_eq!(waiting.len(), 1);
        let (path, number) = waiting[0].file().expect("a file");
        assert!(answer.contains(number), "{answer}");
        assert!(std::fs::read(path).expect("read") == zip);
    }
}
