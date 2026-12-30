//! One request per connection, just enough HTTP for a proxy in front.
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

pub const MOST_BODY: usize = 64 * 1024;
/// The file of a whole car check. The app makes it far smaller.
pub const MOST_FILE: usize = 2 * 1024 * 1024;
const MOST_HEAD: usize = 8 * 1024;
const TIME: Duration = Duration::from_secs(10);
/// The proxy has the whole file before it passes it on.
const FILE_TIME: Duration = Duration::from_secs(30);
const PIECE: usize = 16 * 1024;

/// What a request brings, with the start of it that came with the head.
pub struct Request {
    pub is_file: bool,
    length: usize,
    start: Vec<u8>,
    end: Instant,
}

/// Reads the head. Err: the status to answer with, 0 for no answer at all.
pub fn read(stream: &mut impl Source) -> Result<Request, u16> {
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
    let (length, is_file) = check(head)?;
    if length > if is_file { MOST_FILE } else { MOST_BODY } {
        return Err(413);
    }
    data.drain(..body_at);
    data.truncate(length);
    Ok(Request {
        is_file,
        length,
        start: data,
        end: if is_file {
            end + (FILE_TIME - TIME)
        } else {
            end
        },
    })
}

impl Request {
    /// The body, for a report.
    pub fn body(self, stream: &mut impl Source) -> Result<Vec<u8>, u16> {
        let mut data = self.start;
        while data.len() < self.length {
            let missing = self.length - data.len();
            more(stream, &mut data, missing.min(PIECE), self.end)?;
        }
        Ok(data)
    }

    /// The body piece by piece into `out`, for a file.
    pub fn body_into(self, stream: &mut impl Source, out: &mut impl Write) -> Result<(), u16> {
        let mut piece = self.start;
        let mut missing = self.length;
        loop {
            // A disk that is full: the app comes again later.
            out.write_all(&piece).map_err(|_| 503_u16)?;
            missing -= piece.len();
            if missing == 0 {
                return Ok(());
            }
            piece.clear();
            more(stream, &mut piece, missing.min(PIECE), self.end)?;
        }
    }
}

/// The length of the body and whether it is a file, if the head is right.
fn check(head: &str) -> Result<(usize, bool), u16> {
    let mut lines = head.split("\r\n");
    if !lines.next().is_some_and(|l| l.starts_with("POST ")) {
        return Err(405);
    }
    let (mut length, mut is_file) = (None, None);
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
                is_file = match kind.to_ascii_lowercase().as_str() {
                    "application/json" => Some(false),
                    "application/zip" => Some(true),
                    _ => None,
                };
            }
            _ => {}
        }
    }
    let is_file = is_file.ok_or(415_u16)?;
    let length = length.filter(|&l| l > 0).ok_or(411_u16)?;
    Ok((length, is_file))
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
        let mut stream = Pieces(format!("{head}\r\n\r\n{body}").into_bytes());
        read(&mut stream)?.body(&mut stream)
    }

    #[test]
    fn a_file_goes_through_in_pieces() {
        let head = |length: usize| {
            format!("POST / HTTP/1.1\r\nContent-Type: application/zip\r\nContent-Length: {length}")
        };
        let body = "0123456789".repeat(9000);
        let mut stream = Pieces(format!("{}\r\n\r\n{body}more", head(body.len())).into_bytes());
        let request = read(&mut stream).unwrap_or_else(|e| panic!("{e}"));
        assert!(request.is_file);
        let mut out = Vec::new();
        assert_eq!(request.body_into(&mut stream, &mut out), Ok(()));
        assert!(out == body.as_bytes());
        assert_eq!(ask(&head(MOST_FILE + 1), "x"), Err(413));
        // Closed too early.
        let mut stream = Pieces(format!("{}\r\n\r\n{body}", head(100_000)).into_bytes());
        let request = read(&mut stream).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(request.body_into(&mut stream, &mut Vec::new()), Err(0));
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
