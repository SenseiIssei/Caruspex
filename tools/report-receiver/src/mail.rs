//! Hands a text to the mail server of the receiving domain, the way every
//! mail server does it: port 25, no login. So there is no password here that
//! could be stolen. Without TLS and a valid certificate nothing is sent.
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

const CONNECT: Duration = Duration::from_secs(10);
const ANSWER: Duration = Duration::from_secs(60);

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

    /// The whole mail. Of a report only its fingerprint gets into the head;
    /// the text is encoded, so nothing in it can end the mail or start a
    /// line of its own.
    fn message(&self, problem: &str, id: &str, date: &str, text: &str) -> String {
        let mut mail = format!(
            "From: Caruspex <{}>\r\nTo: <{}>\r\nSubject: Caruspex problem report [{problem}]\r\nDate: {date}\r\nMessage-ID: <{id}@{}>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n",
            self.from,
            self.to,
            self.domain()
        );
        let text = base64::engine::general_purpose::STANDARD.encode(text);
        for line in text.as_bytes().chunks(76) {
            mail.extend(line.iter().map(|b| char::from(*b)));
            mail.push_str("\r\n");
        }
        mail
    }

    pub fn send(&self, problem: &str, id: &str, date: &str, text: &str) -> Result<(), Failure> {
        let mail = self.message(problem, id, date, text);
        let mut last = Failure::Later("no mail server".into());
        for (host, port) in &self.servers {
            match self.hand_over(host, *port, &mail) {
                Err(Failure::Later(why)) => last = Failure::Later(format!("{host}: {why}")),
                done => return done,
            }
        }
        Err(last)
    }

    fn hand_over(&self, host: &str, port: u16, mail: &str) -> Result<(), Failure> {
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
        safe.write_all(mail.as_bytes())?;
        say(&mut safe, ".", 250)?;
        // It has the mail now; whatever comes after does not matter.
        let _ = say(&mut safe, "QUIT", 221);
        Ok(())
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

    #[test]
    fn a_mail_goes_out_encrypted() {
        let Some((mut mailer, cert, told)) = server("good", "250 got it\r\n") else {
            return;
        };
        mailer.tls = trusting(cert);
        let text = "error: Größe\n.\nBcc: x@example.org\n";
        assert_eq!(
            mailer.send("00ff", "id-1", "Thu, 1 Jan 2026 00:00:00 +0000", text),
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
            mailer.send("00ff", "id", "now", "secret"),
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
            mailer.send("00ff", "id", "now", "text"),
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
