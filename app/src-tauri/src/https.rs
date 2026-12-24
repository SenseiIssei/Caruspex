// The one place the app opens a connection to the internet from. ureq is
// built without a cryptography library (Cargo.toml) and would panic at the
// first https request that names none; the agent here brings ring along.
// clippy.toml keeps the shortcuts ureq::get and the like out of the app.
use std::sync::Arc;

use rustls::crypto::CryptoProvider;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

/// For one request or a few. Trusts Mozilla's root certificates, which are
/// built in; those of the system are not asked.
pub fn agent() -> Agent {
    agent_that_trusts(RootCerts::WebPki)
}

/// rustls marks ring as deprecated because it has no key exchange that would
/// hold against a quantum computer. The other choice, aws-lc-rs, is a large C
/// library in every build. What goes over these connections needs no secrecy
/// for decades, and a package is only taken with its own signature.
#[expect(deprecated)]
fn ring() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn agent_that_trusts(roots: RootCerts) -> Agent {
    let tls = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(ring())
        .root_certs(roots)
        .build();
    Agent::config_builder().tls_config(tls).build().new_agent()
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
    use rustls::{ServerConfig, ServerConnection, StreamOwned};
    use ureq::tls::Certificate;

    use super::*;

    // Made for these tests only: a root and a certificate for 127.0.0.1.
    const ROOT: &[u8] = include_bytes!("../tests/data/tls/root.der");
    const SERVER: &[u8] = include_bytes!("../tests/data/tls/server.der");
    const SERVER_KEY: &[u8] = include_bytes!("../tests/data/tls/server.key.der");

    /// An https server for one request. The thread returns whether the
    /// request arrived.
    fn server() -> (String, JoinHandle<bool>) {
        let config = ServerConfig::builder_with_provider(ring())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from(SERVER)],
                PrivatePkcs8KeyDer::from(SERVER_KEY).into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("https://{}/", listener.local_addr().unwrap());
        let thread = std::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            let session = ServerConnection::new(Arc::new(config)).unwrap();
            let mut stream = StreamOwned::new(session, socket);
            let mut request = Vec::new();
            let mut buffer = [0u8; 1024];
            while !request.ends_with(b"\r\n\r\n") {
                match stream.read(&mut buffer) {
                    Ok(n) if n > 0 => request.extend_from_slice(&buffer[..n]),
                    _ => return false,
                }
            }
            stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
                )
                .is_ok()
        });
        (url, thread)
    }

    #[test]
    fn a_whole_https_request_works() {
        let (url, server) = server();
        let root = Certificate::from_der(ROOT).to_owned();
        let mut answer = agent_that_trusts(RootCerts::from([root]))
            .get(&url)
            .call()
            .unwrap();
        assert_eq!(answer.body_mut().read_to_string().unwrap(), "hello");
        assert!(server.join().unwrap());
    }

    #[test]
    fn an_unknown_certificate_is_refused() {
        let (url, server) = server();
        let error = agent().get(&url).call().unwrap_err().to_string();
        assert!(error.contains("UnknownIssuer"), "{error}");
        assert!(!server.join().unwrap(), "nothing was asked");
    }
}
