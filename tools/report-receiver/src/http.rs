//! One request per connection, just enough HTTP for a proxy in front.
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

pub const MOST_BODY: usize = 64 * 1024;
const MOST_HEAD: usize = 8 * 1024;
const TIME: Duration = Duration::from_secs(10);

/// Reads a report. Err: the status to answer with, 0 for no answer at all.
pub fn read(stream: &mut impl Source) -> Result<Vec<u8>, u16> {
    let end = Instant::now() + TIME;
    let mut data = Vec::with_capacity(4096);
    let body_at = loop {
        if let Some(at) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
        if data.len() > MOST_HEAD {
            return Err(431);
        }
        more(stream, &mut data, 1024, end)?;
    };
    let head = std::str::from_utf8(&data[..body_at]).map_err(|_| 400_u16)?;
    let length = check(head)?;
    if length > MOST_BODY {
        return Err(413);
    }
    data.drain(..body_at);
    while data.len() < length {
        let missing = length - data.len();
        more(stream, &mut data, missing.min(16 * 1024), end)?;
    }
    data.truncate(length);
    Ok(data)
}

/// The length of the body, if the head is one of a report.
fn check(head: &str) -> Result<usize, u16> {
    let mut lines = head.split("\r\n");
    if !lines.next().is_some_and(|l| l.starts_with("POST ")) {
        return Err(405);
    }
    let (mut length, mut json) = (None, false);
    for (name, value) in lines.filter_map(|l| l.split_once(':')) {
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "content-length" if length.is_none() && value.bytes().all(|b| b.is_ascii_digit()) => {
                length = Some(value.parse().map_err(|_| 413_u16)?);
            }
            // Two lengths or another way to say it: not from our proxy.
            "content-length" | "transfer-encoding" => return Err(400),
            "content-type" => {
                let kind = value.split(';').next().unwrap_or_default().trim();
                json = kind.eq_ignore_ascii_case("application/json");
            }
            _ => {}
        }
    }
    if !json {
        return Err(415);
    }
    length.filter(|&l| l > 0).ok_or(411)
}

fn more(
    stream: &mut impl Source,
    data: &mut Vec<u8>,
    most: usize,
    end: Instant,
) -> Result<(), u16> {
    let left = end.saturating_duration_since(Instant::now());
    if left.is_zero() || stream.wait_at_most(left).is_err() {
        return Err(408);
    }
    let have = data.len();
    data.resize(have + most, 0);
    let got = stream.read(&mut data[have..]).map_err(|_| 408_u16)?;
    data.truncate(have + got);
    if got == 0 { Err(0) } else { Ok(()) }
}

pub trait Source: Read {
    fn wait_at_most(&self, time: Duration) -> io::Result<()>;
}

impl Source for TcpStream {
    fn wait_at_most(&self, time: Duration) -> io::Result<()> {
        self.set_read_timeout(Some(time))
    }
}

pub fn answer(stream: &mut impl Write, status: u16, body: &str) {
    if status == 0 {
        return;
    }
    let _ = stream.write_all(
        format!(
            "HTTP/1.1 {status} \r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .as_bytes(),
    );
}

/// Reads the rest of a request that was refused half read, a moment and an
/// amount at most: closing before that would destroy the answer on its way.
pub fn let_finish(mut stream: TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let end = Instant::now() + Duration::from_secs(2);
    let mut rest = [0; 4096];
    for _ in 0..64 {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero()
            || stream.set_read_timeout(Some(left)).is_err()
            || !stream.read(&mut rest).is_ok_and(|n| n > 0)
        {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives the bytes in small pieces, as a network does.
    struct Pieces(Vec<u8>);

    impl Read for Pieces {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = buf.len().min(7).min(self.0.len());
            buf[..n].copy_from_slice(&self.0[..n]);
            self.0.drain(..n);
            Ok(n)
        }
    }

    impl Source for Pieces {
        fn wait_at_most(&self, _: Duration) -> io::Result<()> {
            Ok(())
        }
    }

    fn ask(head: &str, body: &str) -> Result<Vec<u8>, u16> {
        read(&mut Pieces(format!("{head}\r\n\r\n{body}").into_bytes()))
    }

    #[test]
    fn requests() {
        let json = "POST /x HTTP/1.1\r\nHost: a\r\nContent-Type: application/json; charset=utf-8";
        assert_eq!(
            ask(&format!("{json}\r\ncontent-length: 2"), "{}"),
            Ok(b"{}".to_vec())
        );
        assert_eq!(
            ask(&format!("{json}\r\nContent-Length: 2"), "{}more"),
            Ok(b"{}".to_vec())
        );
        for (status, head) in [
            (405, "GET / HTTP/1.1".to_string()),
            (411, json.to_string()),
            (411, format!("{json}\r\nContent-Length: 0")),
            (413, format!("{json}\r\nContent-Length: 65537")),
            (
                413,
                format!("{json}\r\nContent-Length: 99999999999999999999999"),
            ),
            (400, format!("{json}\r\nContent-Length: -2")),
            (
                400,
                format!("{json}\r\nContent-Length: 2\r\nContent-Length: 3"),
            ),
            (400, format!("{json}\r\nTransfer-Encoding: chunked")),
            (
                415,
                "POST / HTTP/1.1\r\nContent-Type: text/plain\r\nContent-Length: 2".to_string(),
            ),
            (
                431,
                format!("POST / HTTP/1.1\r\nX: {}", "x".repeat(MOST_HEAD)),
            ),
        ] {
            assert_eq!(ask(&head, "{}"), Err(status), "{head:.120}");
        }
        // Closed too early.
        assert_eq!(ask(&format!("{json}\r\nContent-Length: 20"), "{}"), Err(0));
    }
}
