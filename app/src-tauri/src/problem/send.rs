// One report over HTTPS to the receiver, one connection per report, closed
// right after. The address is part of the program; there is no key, no
// cookie and no redirect to anywhere else. What the receiver answers is
// foreign input: a few bytes are read and only a short number is taken.
use serde_json::Value;

/// Where reports go. Empty: there is no receiver, and the interface does not
/// offer to send anything.
const RECEIVER: &str = "https://report.senseiissei.dev/caruspex";

/// For tests only: a receiver on this very computer.
const TEST_URL_ENV: &str = "CARUSPEX_REPORT_URL";

/// The most that is read of an answer.
const ANSWER_BYTES: u64 = 4 * 1024;

/// What became of a report.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Outcome {
    /// Taken, with the number the receiver gave it.
    Taken(String),
    /// The receiver does not want this one; it would not want it later.
    Refused,
    /// There is no receiver any more.
    Gone,
    /// The server answers but takes nothing at the moment: try again another
    /// time.
    Busy,
    /// No internet, or something else answered: try again another time.
    Later,
}

/// The address of the receiver, None if there is none.
pub(crate) fn receiver() -> Option<String> {
    receiver_or(std::env::var(TEST_URL_ENV).ok())
}

/// The test receiver if it is on this computer, else the fixed address.
fn receiver_or(test: Option<String>) -> Option<String> {
    test.filter(|url| on_this_computer(url))
        .or_else(|| (!RECEIVER.is_empty()).then(|| RECEIVER.to_string()))
}

fn on_this_computer(url: &str) -> bool {
    url.strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.split('/').next())
        .is_some_and(|port| port.parse::<u16>().is_ok())
}

/// The number in an answer like {"number":"K7M4-2QX9"}.
fn number(answer: &str) -> Option<String> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let number = answer["number"].as_str()?;
    let fine = (4..=16).contains(&number.len())
        && number
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
    fine.then(|| number.to_string())
}

fn outcome(status: u16, answer: &str) -> Outcome {
    match status {
        // Without a number it was not the receiver that answered.
        200 | 201 => number(answer).map_or(Outcome::Later, Outcome::Taken),
        410 => Outcome::Gone,
        400 | 413 | 415 | 422 => Outcome::Refused,
        429 | 500..=599 => Outcome::Busy,
        _ => Outcome::Later,
    }
}

/// What goes out: its kind, the bytes and how many seconds it may take.
struct Parcel<'a> {
    kind: &'static str,
    body: &'a [u8],
    seconds: u64,
}

fn deliver(url: &str, parcel: &Parcel<'_>) -> Outcome {
    post(url, parcel).map_or(Outcome::Later, |(status, answer)| outcome(status, &answer))
}

/// Sends one report. Blocks for up to 20 seconds.
pub(crate) fn send(url: &str, body: &str) -> Outcome {
    let parcel = Parcel {
        kind: "application/json",
        body: body.as_bytes(),
        seconds: 20,
    };
    deliver(url, &parcel)
}

/// Sends the file of a check of the whole car, a ZIP file. Over a slow
/// connection of a phone that takes a while.
pub(crate) fn send_file(url: &str, file: &[u8]) -> Outcome {
    let parcel = Parcel {
        kind: "application/zip",
        body: file,
        seconds: 120,
    };
    deliver(url, &parcel)
}

/// The status and the start of the answer, None without a connection.
#[cfg(not(target_os = "ios"))]
fn post(url: &str, parcel: &Parcel<'_>) -> Option<(u16, String)> {
    use std::io::Read;
    use std::time::Duration;

    let response = crate::https::agent()
        .post(url)
        .header("Content-Type", parcel.kind)
        .header("User-Agent", "Caruspex")
        .header("Connection", "close")
        .config()
        .https_only(!on_this_computer(url))
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_global(Some(Duration::from_secs(parcel.seconds)))
        .build()
        .send(parcel.body)
        .ok()?;
    let status = response.status().as_u16();
    let mut answer = Vec::new();
    response
        .into_body()
        .into_reader()
        .take(ANSWER_BYTES)
        .read_to_end(&mut answer)
        .ok()?;
    Some((status, String::from_utf8_lossy(&answer).into_owned()))
}

/// iOS sends with the system's own URLSession, so the app brings no
/// encryption along (docs/ios.md).
#[cfg(target_os = "ios")]
fn post(url: &str, parcel: &Parcel<'_>) -> Option<(u16, String)> {
    let Parcel {
        kind,
        body,
        seconds,
    } = *parcel;
    super::url_session::post(url, kind, body, seconds, ANSWER_BYTES as usize)
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    use super::*;

    /// A receiver for one request: gives `answer`, returns what came.
    fn once(answer: &'static str) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/r", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut got = Vec::new();
            let mut buffer = [0u8; 4096];
            loop {
                let n = stream.read(&mut buffer).unwrap_or(0);
                got.extend_from_slice(&buffer[..n]);
                let text = String::from_utf8_lossy(&got).into_owned();
                let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    let length = head
                        .lines()
                        .filter_map(|l| l.split_once(':'))
                        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                        .and_then(|(_, v)| v.trim().parse::<usize>().ok());
                    body.len() >= length.unwrap_or(0)
                });
                if n == 0 || whole {
                    break;
                }
            }
            let _ = stream.write_all(answer.as_bytes());
            let _ = tx.send(String::from_utf8_lossy(&got).into_owned());
        });
        (url, rx)
    }

    // With an address the app sends something for the first time. Then the
    // privacy page and Apple's privacy file must say so (docs/problem-reports.md).
    #[test]
    fn an_address_needs_the_privacy_texts() {
        if RECEIVER.is_empty() {
            return;
        }
        assert_eq!(
            RECEIVER, "https://report.senseiissei.dev/caruspex",
            "reports go to the project's own server and nowhere else: whoever changes the \
             address changes who gets the data of the users, see docs/problem-reports.md"
        );
        let read = |path: &str| {
            std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
        };
        // Who runs the server, where it stands and how long things stay, in every language.
        let pages = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/site/content");
        // The address of the responsible person, line by line as on the German page.
        let german = read("../../docs/site/content/de/privacy.md");
        let address: Vec<&str> = german.lines().filter(|l| l.ends_with("<br>")).collect();
        assert_eq!(address.len(), 4);
        let mut languages = 0;
        for folder in std::fs::read_dir(pages).unwrap() {
            let file = folder.unwrap().path().join("privacy.md");
            let page = std::fs::read_to_string(&file).unwrap();
            for word in ["dev@senseiissei.dev", "IONOS SE", "30", "180", "IP"] {
                let said = page
                    .lines()
                    .any(|line| line.contains("IONOS SE") && line.contains(word));
                assert!(said, "{word} is missing in {}", file.display());
            }
            let lines: Vec<&str> = page.lines().filter(|l| l.ends_with("<br>")).collect();
            assert_eq!(lines, address, "the address in {}", file.display());
            languages += 1;
        }
        assert_eq!(languages, 18);
        let apple = read("gen/apple/caruspex-app_iOS/PrivacyInfo.xcprivacy");
        for kind in ["CrashData", "OtherDiagnosticData"] {
            let name = format!("<string>NSPrivacyCollectedDataType{kind}</string>");
            assert!(apple.contains(&name), "{kind} is missing");
        }
        assert!(!apple.contains("<true/>"), "nothing is linked or tracked");
    }

    #[test]
    fn sends_the_text_as_it_is() {
        let (url, got) = once(
            "HTTP/1.1 200 OK\r\nContent-Length: 22\r\nConnection: close\r\n\r\n{\"number\":\"K7M4-2QX9\"}",
        );
        let body = "{\n  \"format\": \"caruspex-report\",\n  \"error\": \"Zündung 点火\"\n}";
        assert_eq!(send(&url, body), Outcome::Taken("K7M4-2QX9".into()));
        let request = got.recv().unwrap();
        let (head, sent) = request.split_once("\r\n\r\n").unwrap();
        assert_eq!(sent, body);
        // Nothing in the header tells one installation from another.
        assert!(head.starts_with("POST /r HTTP/1.1\r\n"), "{head}");
        for line in head.lines().skip(1) {
            let name = line.split(':').next().unwrap().to_ascii_lowercase();
            assert!(
                [
                    "host",
                    "content-type",
                    "content-length",
                    "user-agent",
                    "connection",
                    "accept",
                    "accept-encoding"
                ]
                .contains(&name.as_str()),
                "{line}"
            );
        }
        assert!(head.contains("Caruspex\r\n") && !head.contains("Caruspex/"));
    }

    #[test]
    fn a_file_goes_out_as_one() {
        let (url, got) = once(
            "HTTP/1.1 200 OK\r\nContent-Length: 22\r\nConnection: close\r\n\r\n{\"number\":\"K7M4-2QX9\"}",
        );
        let file = caruspex_record::zip(&[("a.txt", b"hello")]);
        assert_eq!(send_file(&url, &file), Outcome::Taken("K7M4-2QX9".into()));
        let request = got.recv().unwrap().to_ascii_lowercase();
        assert!(request.contains("content-type: application/zip\r\n"));
        assert!(request.contains(&format!("content-length: {}\r\n", file.len())));
    }

    #[test]
    fn follows_no_redirect() {
        let (elsewhere, got) = once("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
        let answer = format!(
            "HTTP/1.1 307 Temporary Redirect\r\nLocation: {elsewhere}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let (url, _) = once(Box::leak(answer.into_boxed_str()));
        assert_eq!(send(&url, "{}"), Outcome::Later);
        assert!(got.try_recv().is_err());
    }

    #[test]
    fn nobody_there() {
        let port = {
            let free = TcpListener::bind("127.0.0.1:0").unwrap();
            free.local_addr().unwrap().port()
        };
        assert_eq!(
            send(&format!("http://127.0.0.1:{port}/"), "{}"),
            Outcome::Later
        );
    }

    #[test]
    fn answers() {
        let number = |n: &str| outcome(200, &format!("{{\"number\":\"{n}\"}}"));
        assert_eq!(number("AB12"), Outcome::Taken("AB12".into()));
        for wrong in [
            "",
            "abc1",
            "AB1",
            "<b>AB12</b>",
            "ABCDEFGHIJKLMNOPQ",
            "AB 12",
        ] {
            assert_eq!(number(wrong), Outcome::Later, "{wrong}");
        }
        assert_eq!(outcome(200, "<html>Log in to this Wi-Fi"), Outcome::Later);
        assert_eq!(outcome(410, ""), Outcome::Gone);
        assert_eq!(outcome(413, ""), Outcome::Refused);
        assert_eq!(outcome(429, ""), Outcome::Busy);
        assert_eq!(outcome(503, ""), Outcome::Busy);
        assert_eq!(outcome(302, ""), Outcome::Later);
    }

    #[test]
    fn a_test_receiver_is_on_this_computer() {
        let here = "http://127.0.0.1:8099/report";
        assert!(on_this_computer(here));
        assert_eq!(receiver_or(Some(here.into())).as_deref(), Some(here));
        let fixed = receiver_or(None);
        for other in [
            "http://127.0.0.1.evil.example/",
            "http://127.0.0.1:80@evil.example/",
            "http://127.0.0.1:80.evil.example/",
            "http://localhost.evil.example/",
            "https://127.0.0.1:80@evil.example/",
            "https://evil.example/",
            "http://192.168.0.10:8099/",
            "",
        ] {
            assert!(!on_this_computer(other), "{other}");
            assert_eq!(receiver_or(Some(other.into())), fixed, "{other}");
        }
    }
}
