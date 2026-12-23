//! Reading from a socket with a time limit.
//!
//! The limit of the standard library (SO_RCVTIMEO) is not safe on Windows:
//! when it runs out just as something comes in, the read can end with
//! WSA_IO_PENDING (997) instead of a timeout. The read is then still open and
//! may write into the buffer later, and the healthy connection looked broken.
//! Here Windows waits for data first and reads without a limit afterwards.

use std::io::{self, ErrorKind, Read};
use std::net::{SocketAddr, TcpStream, UdpSocket};

/// Waits up to `timeout_ms` for data and reads it. When none came, the error
/// is one of [`nothing_yet`].
pub fn read_within(
    stream: &mut TcpStream,
    buffer: &mut [u8],
    timeout_ms: u64,
) -> io::Result<usize> {
    wait(&*stream, timeout_ms)?;
    ready(stream.read(buffer))
}

/// As [`read_within`], for one datagram.
pub fn receive_within(
    socket: &UdpSocket,
    buffer: &mut [u8],
    timeout_ms: u64,
) -> io::Result<(usize, SocketAddr)> {
    wait(socket, timeout_ms)?;
    ready(socket.recv_from(buffer))
}

/// Nothing there right now, as opposed to a connection that is gone.
pub fn nothing_yet(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
    )
}

/// After the wait a read has no limit of its own: a timeout is the verdict of
/// the system that the other side is gone (keepalive).
#[cfg(windows)]
fn ready<T>(result: io::Result<T>) -> io::Result<T> {
    result.map_err(|e| match e.kind() {
        ErrorKind::TimedOut => ErrorKind::ConnectionAborted.into(),
        _ => e,
    })
}

#[cfg(not(windows))]
fn ready<T>(result: io::Result<T>) -> io::Result<T> {
    result
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn wait(socket: &impl std::os::windows::io::AsRawSocket, timeout_ms: u64) -> io::Result<()> {
    use windows_sys::Win32::Networking::WinSock::{POLLRDNORM, WSAPOLLFD, WSAPoll};
    let mut entry = WSAPOLLFD {
        fd: socket.as_raw_socket() as _,
        events: POLLRDNORM,
        revents: 0,
    };
    let limit = i32::try_from(timeout_ms.max(1)).unwrap_or(i32::MAX);
    // SAFETY: one entry that lives until the call returns, and the caller
    // holds the socket open meanwhile.
    match unsafe { WSAPoll(&mut entry, 1, limit) } {
        0 => Err(ErrorKind::TimedOut.into()),
        n if n < 0 => Err(io::Error::last_os_error()),
        // Data, or the end of the connection: the read tells which.
        _ => Ok(()),
    }
}

/// Elsewhere the limit of the system is fine; the read itself waits.
#[cfg(not(windows))]
fn wait(socket: &impl std::os::fd::AsFd, timeout_ms: u64) -> io::Result<()> {
    // A zero limit would mean "wait forever" to the socket.
    let limit = std::time::Duration::from_millis(timeout_ms.max(1));
    socket2::SockRef::from(socket).set_read_timeout(Some(limit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    fn pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let here = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        (here, listener.accept().unwrap().0)
    }

    #[test]
    fn silence_data_and_the_end_are_told_apart() {
        let (mut here, mut there) = pair();
        let mut buffer = [0u8; 16];
        let started = Instant::now();
        let error = read_within(&mut here, &mut buffer, 50).unwrap_err();
        assert!(nothing_yet(&error), "{error:?}");
        assert!(started.elapsed() >= Duration::from_millis(30));

        there.write_all(b"OK\r\r>").unwrap();
        let started = Instant::now();
        assert_eq!(read_within(&mut here, &mut buffer, 5000).unwrap(), 5);
        assert!(started.elapsed() < Duration::from_secs(4), "no full wait");
        assert_eq!(&buffer[..5], b"OK\r\r>");

        drop(there);
        assert_eq!(read_within(&mut here, &mut buffer, 5000).unwrap(), 0);
    }

    #[test]
    fn a_datagram_comes_with_its_sender() {
        let here = UdpSocket::bind("127.0.0.1:0").unwrap();
        let there = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut buffer = [0u8; 16];
        let error = receive_within(&here, &mut buffer, 10).unwrap_err();
        assert!(nothing_yet(&error), "{error:?}");
        there.send_to(b"ident", here.local_addr().unwrap()).unwrap();
        let (got, from) = receive_within(&here, &mut buffer, 5000).unwrap();
        assert_eq!(&buffer[..got], b"ident");
        assert_eq!(from, there.local_addr().unwrap());
    }

    /// The limit that loses data must never be set on Windows.
    #[cfg(windows)]
    #[test]
    fn windows_reads_without_a_limit_of_the_socket() {
        let (mut here, _there) = pair();
        assert!(read_within(&mut here, &mut [0u8; 4], 5).is_err());
        assert_eq!(here.read_timeout().unwrap(), None);
    }

    #[test]
    fn a_broken_connection_is_not_silence() {
        for kind in [ErrorKind::ConnectionReset, ErrorKind::ConnectionAborted] {
            assert!(!nothing_yet(&kind.into()), "{kind:?}");
        }
    }
}
