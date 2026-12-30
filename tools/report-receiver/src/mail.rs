//! Hands a text to the mail server of the receiving domain, the way every
//! mail server does it: port 25, no login. So there is no password here that
//! could be stolen. Without TLS and a valid certificate nothing is sent.
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

const CONNECT: Duration = Duration::from_secs(10);
const ANSWER: Duration = Duration::from_secs(60);
/// Between the parts of a mail with a file. Base64 has neither _ nor a line
/// that starts with --, so it cannot be in one of them.
const BORDER: &str = "=_caruspex_part";

#[derive(Debug, PartialEq)]
pub enum Failure {
    /// The connection, the encryption or a "try again".
    Later(String),
    /// The server does not want this very mail.
    Refused(String),
}

impl From<io::Error> for Failure {
    fn from(e: io::Error) -> Self {
        Self::Later(e.to_string())
    }
}

/// One mail. `problem` and the number of the file come from this program,
/// never from a report.
pub struct Mail<'a> {
    pub problem: &'a str,
    pub id: &'a str,
    pub date: &'a str,
    pub text: &'a str,
    /// The file to attach and its number.
    pub file: Option<(&'a Path, &'a str)>,
}

pub struct Mailer {
    /// Host and port, tried in this order.
    pub servers: Vec<(String, u16)>,
    pub from: String,
    pub to: String,
    pub tls: Arc<ClientConfig>,
}

/// TLS with the usual root certificates.
pub fn tls(roots: RootCertStore) -> Arc<ClientConfig> {
    Arc::new(
        ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth(),
    )
}

pub fn usual_roots() -> RootCertStore {
    RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned())
}

impl Mailer {
    fn domain(&self) -> &str {
        self.from.rsplit('@').next().unwrap_or_default()
    }

    /// Writes the whole mail. Of a report only its fingerprint gets into the
    /// head; the text is encoded, so nothing in it can end the mail or start
    /// a line of its own. A file is read piece by piece.
    fn write(&self, out: &mut impl Write, mail: &Mail) -> io::Result<()> {
        let subject = match mail.file {
            Some((_, number)) => format!("Caruspex check of a whole car [{number}]"),
            None => format!("Caruspex problem report [{}]", mail.problem),
        };
        write!(
            out,
            "From: Caruspex <{}>\r\nTo: <{}>\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{}@{}>\r\nMIME-Version: 1.0\r\n",
            self.from,
            self.to,
            mail.date,
            mail.id,
            self.domain()
        )?;
        const TEXT: &str =
            "Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n";
        let Some((path, number)) = mail.file else {
            write!(out, "{TEXT}")?;
            return encode(&mut mail.text.as_bytes(), out);
        };
        write!(
            out,
            "Content-Type: multipart/mixed; boundary=\"{BORDER}\"\r\n\r\n--{BORDER}\r\n{TEXT}"
        )?;
        encode(&mut mail.text.as_bytes(), out)?;
        write!(
            out,
            "--{BORDER}\r\nContent-Type: application/zip\r\nContent-Disposition: attachment; filename=\"caruspex-check-{number}.zip\"\r\nContent-Transfer-Encoding: base64\r\n\r\n"
        )?;
        encode(&mut File::open(path)?, out)?;
        write!(out, "--{BORDER}--\r\n")
    }

    pub fn send(&self, mail: &Mail) -> Result<(), Failure> {
        let mut last = Failure::Later("no mail server".into());
        for (host, port) in &self.servers {
            match self.hand_over(host, *port, mail) {
                Err(Failure::Later(why)) => last = Failure::Later(format!("{host}: {why}")),
                done => return done,
            }
        }
        Err(last)
    }

    fn hand_over(&self, host: &str, port: u16, mail: &Mail) -> Result<(), Failure> {
        let mut plain = connect(host, port)?;
        expect(&mut plain, 220)?;
        say(&mut plain, &format!("EHLO {}", self.domain()), 250)?;
        // A server that does not offer it says so here.
        say(&mut plain, "STARTTLS", 220).map_err(|e| match e {
            Failure::Refused(why) | Failure::Later(why) => Failure::Later(format!("no TLS: {why}")),
        })?;
        let name = ServerName::try_from(host.to_string()).map_err(io::Error::other)?;
        let client = ClientConnection::new(self.tls.clone(), name).map_err(io::Error::other)?;
        let mut safe = StreamOwned::new(client, plain);
        say(&mut safe, &format!("EHLO {}", self.domain()), 250)?;
        say(&mut safe, &format!("MAIL FROM:<{}>", self.from), 250)?;
        say(&mut safe, &format!("RCPT TO:<{}>", self.to), 250)?;
        say(&mut safe, "DATA", 354)?;
        let mut out = BufWriter::new(&mut safe);
        self.write(&mut out, mail)?;
        out.flush()?;
        drop(out);
        say(&mut safe, ".", 250)?;
        // It has the mail now; whatever comes after does not matter.
        let _ = say(&mut safe, "QUIT", 221);
        Ok(())
    }
}

/// Base64 in lines of 76 characters.
fn encode(from: &mut impl Read, out: &mut impl Write) -> io::Result<()> {
    let mut bytes = Vec::with_capacity(57 * 72);
    loop {
        bytes.clear();
        from.by_ref().take(57 * 72).read_to_end(&mut bytes)?;
        if bytes.is_empty() {
            return Ok(());
        }
        for line in bytes.chunks(57) {
            let mut text = [0; 78];
            let end = base64::engine::general_purpose::STANDARD
                .encode_slice(line, &mut text)
                .map_err(io::Error::other)?;
            text[end..end + 2].copy_from_slice(b"\r\n");
            out.write_all(&text[..end + 2])?;
        }
    }
}

fn connect(host: &str, port: u16) -> io::Result<TcpStream> {
    let mut last = io::Error::other("the name has no address");
    for address in (host, port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, CONNECT) {
            Ok(stream) => {
                stream.set_read_timeout(Some(ANSWER))?;
                stream.set_write_timeout(Some(ANSWER))?;
                return Ok(stream);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn say(stream: &mut (impl Read + Write), line: &str, wanted: u16) -> Result<(), Failure> {
    stream.write_all(format!("{line}\r\n").as_bytes())?;
    stream.flush()?;
    expect(stream, wanted)
}

/// Reads an answer of one or more lines. Byte by byte: nothing that comes
/// before the encryption may be taken for something said after it.
fn expect(stream: &mut impl Read, wanted: u16) -> Result<(), Failure> {
    let mut line = Vec::new();
    for _ in 0..16 * 1024 {
        let mut byte = [0];
        stream.read_exact(&mut byte)?;
        if byte[0] != b'\n' {
            line.push(byte[0]);
            continue;
        }
        // "250-SIZE" goes on, "250 OK" is the last line.
        if line.get(3) == Some(&b'-') {
            line.clear();
            continue;
        }
        let text: String = String::from_utf8_lossy(&line)
            .chars()
            .filter(|c| !c.is_control())
            .take(200)
            .collect();
        let code: u16 = text.get(..3).and_then(|c| c.parse().ok()).unwrap_or(0);
        return match code {
            c if c == wanted => Ok(()),
            500..=599 => Err(Failure::Refused(text)),
            _ => Err(Failure::Later(text)),
        };
    }
    Err(Failure::Later("an endless answer".into()))
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::process::Command;
    use std::sync::mpsc;

    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    use rustls::{ServerConfig, ServerConnection};

    use super::*;

    /// A certificate for localhost, made for this run by openssl. None where
    /// there is no openssl; the CI on Linux has it.
    fn certificate(name: &str) -> Option<(CertificateDer<'static>, PrivateKeyDer<'static>)> {
        let dir = std::env::temp_dir().join(format!("caruspex-mail-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        let (key, cert) = (dir.join("key.pem"), dir.join("cert.pem"));
        let made = Command::new("openssl")
            .env("MSYS2_ARG_CONV_EXCL", "*")
            .args([
                "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2",
            ])
            .args([
                "-subj",
                "/CN=localhost",
                "-addext",
                "subjectAltName=DNS:localhost",
            ])
            .args(["-addext", "basicConstraints=critical,CA:FALSE"])
            .arg("-keyout")
            .arg(&key)
            .arg("-out")
            .arg(&cert)
            .output()
            .is_ok_and(|o| o.status.success());
        let found = made.then(|| {
            (
                CertificateDer::from_pem_file(&cert).expect("certificate"),
                PrivateKeyDer::from_pem_file(&key).expect("key"),
            )
        });
        let _ = std::fs::remove_dir_all(dir);
        assert!(
            found.is_some() || !cfg!(target_os = "linux"),
            "openssl is missing"
        );
        found
    }

    /// Answers until DATA is over and returns every line it got.
    fn talk(stream: &mut (impl Read + Write), data: &str) -> Vec<String> {
        let mut lines = Vec::new();
        let mut in_data = false;
        let mut reader = BufReader::new(stream);
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                return lines;
            }
            let line = line.trim_end().to_string();
            let answer = match line.split(' ').next().unwrap_or_default() {
                "." => {
                    in_data = false;
                    data
                }
                _ if in_data => "",
                "EHLO" => "250-localhost\r\n250-SIZE 1000\r\n250 STARTTLS\r\n",
                "DATA" => {
                    in_data = true;
                    "354 go on\r\n"
                }
                "STARTTLS" => "220 ready\r\n",
                "QUIT" => "221 bye\r\n",
                _ => "250 fine\r\n",
            };
            let _ = reader.get_mut().write_all(answer.as_bytes());
            let _ = reader.get_mut().flush();
            let stop = line == "STARTTLS" || line == "QUIT";
            lines.push(line);
            if stop {
                return lines;
            }
        }
    }

    /// A mail server on this computer; `data` is its answer to the mail.
    fn server(
        name: &str,
        data: &'static str,
    ) -> Option<(Mailer, CertificateDer<'static>, mpsc::Receiver<Vec<String>>)> {
        let (cert, key) = certificate(name)?;
        let config = Arc::new(
            ServerConfig::builder()
                .with_no_client_auth()
                .with_single_cert(vec![cert.clone()], key)
                .expect("server"),
        );
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let port = listener.local_addr().expect("port").port();
        let (tell, told) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut plain, _) = listener.accept().expect("client");
            plain.write_all(b"220 hello\r\n").expect("hello");
            talk(&mut plain, "");
            let safe = ServerConnection::new(config).expect("tls");
            let mut safe = StreamOwned::new(safe, plain);
            let _ = tell.send(talk(&mut safe, data));
        });
        let mailer = Mailer {
            servers: vec![("localhost".into(), port)],
            from: "report@send.example.org".into(),
            to: "to@example.org".into(),
            tls: tls(RootCertStore::empty()),
        };
        Some((mailer, cert, told))
    }

    fn trusting(cert: CertificateDer<'static>) -> Arc<ClientConfig> {
        let mut roots = RootCertStore::empty();
        roots.add(cert).expect("root");
        tls(roots)
    }

    fn mail(text: &str) -> Mail<'_> {
        Mail {
            problem: "00ff",
            id: "id",
            date: "now",
            text,
            file: None,
        }
    }

    #[test]
    fn a_file_goes_along() {
        let path = std::env::temp_dir().join(format!("caruspex-attached-{}", std::process::id()));
        let bytes: Vec<u8> = (0..100_000_u32).map(|n| (n * 7 % 251) as u8).collect();
        std::fs::write(&path, &bytes).expect("file");
        let mailer = Mailer {
            servers: Vec::new(),
            from: "report@send.example.org".into(),
            to: "to@example.org".into(),
            tls: tls(RootCertStore::empty()),
        };
        let mut out = Vec::new();
        let sent = mailer.write(
            &mut out,
            &Mail {
                file: Some((&path, "K7M4-2QX9")),
                ..mail("words\n")
            },
        );
        let _ = std::fs::remove_file(&path);
        sent.expect("written");
        let out = String::from_utf8(out).expect("only ASCII");
        assert!(out.lines().all(|l| l.len() <= 78 && !l.starts_with('.')));
        assert!(out.contains("\r\nSubject: Caruspex check of a whole car [K7M4-2QX9]\r\n"));
        let parts: Vec<&str> = out.split("--=_caruspex_part").collect();
        assert_eq!((parts.len(), parts[3]), (4, "--\r\n"));
        let read = |part: &str| {
            let (head, body) = part.split_once("\r\n\r\n").expect("a head");
            let body = body.replace("\r\n", "");
            let body = base64::engine::general_purpose::STANDARD.decode(body);
            (head.to_string(), body.expect("base64"))
        };
        assert_eq!(read(parts[1]).1, b"words\n");
        let (head, body) = read(parts[2]);
        assert!(
            head.contains("filename=\"caruspex-check-K7M4-2QX9.zip\""),
            "{head}"
        );
        assert!(body == bytes);
    }

    #[test]
    fn a_mail_goes_out_encrypted() {
        let Some((mut mailer, cert, told)) = server("good", "250 got it\r\n") else {
            return;
        };
        mailer.tls = trusting(cert);
        let text = "error: Größe\n.\nBcc: x@example.org\n";
        assert_eq!(
            mailer.send(&Mail {
                id: "id-1",
                date: "Thu, 1 Jan 2026 00:00:00 +0000",
                ..mail(text)
            }),
            Ok(())
        );
        let lines = told.recv().expect("lines");
        assert!(
            lines.contains(&"MAIL FROM:<report@send.example.org>".to_string()),
            "{lines:?}"
        );
        assert!(lines.contains(&"RCPT TO:<to@example.org>".to_string()));
        assert!(lines.contains(&"Subject: Caruspex problem report [00ff]".to_string()));
        assert!(!lines.iter().any(|l| l.starts_with("Bcc")));
        let blank = lines.iter().position(String::is_empty).expect("body");
        let dot = lines.iter().position(|l| l == ".").expect("end");
        let body = base64::engine::general_purpose::STANDARD.decode(lines[blank + 1..dot].concat());
        assert_eq!(body.expect("base64"), text.as_bytes());
    }

    #[test]
    fn an_unknown_certificate_gets_nothing() {
        let Some((mailer, _, told)) = server("unknown", "250 got it\r\n") else {
            return;
        };
        assert!(matches!(
            mailer.send(&mail("secret")),
            Err(Failure::Later(_))
        ));
        assert_eq!(told.recv().expect("lines"), Vec::<String>::new());
    }

    #[test]
    fn a_refused_mail() {
        let Some((mut mailer, cert, _told)) = server("refused", "554 spam\r\n") else {
            return;
        };
        mailer.tls = trusting(cert);
        assert_eq!(
            mailer.send(&mail("text")),
            Err(Failure::Refused("554 spam".into()))
        );
    }

    #[test]
    fn answers() {
        assert_eq!(expect(&mut &b"250-a\r\n250 b\r\n"[..], 250), Ok(()));
        assert!(matches!(
            expect(&mut &b"450 later\r\n"[..], 250),
            Err(Failure::Later(_))
        ));
        assert!(matches!(
            expect(&mut &b"250 cut"[..], 250),
            Err(Failure::Later(_))
        ));
        assert!(matches!(
            expect(&mut &[b'x'; 20_000][..], 250),
            Err(Failure::Later(_))
        ));
    }
}
