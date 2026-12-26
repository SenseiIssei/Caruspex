//! The Unix socket, in a folder that only this user can enter. Everything
//! waits in `poll`, together with a small socket pair that a [`Waker`]
//! writes to.

use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::{BUSY_WAIT, Closed, Heard, Lines, NoVisit, Place};

/// The path of a socket on macOS, with the zero at its end; Linux has four
/// bytes more.
const PATH_BYTES: usize = 104;

/// The pause before the next try when the system is out of buffers.
const SHORT_OF_MEMORY: Duration = Duration::from_millis(5);

/// A busy system without room for the moment (macOS says so for `poll` and
/// for writing to a socket): nobody hung up, and the next try may work.
fn for_now(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::ENOBUFS | libc::ENOMEM | libc::EAGAIN)
    )
}

struct Alarm {
    bell: UnixStream,
    stopped: AtomicBool,
}

/// Wakes the thread that waits at a door, from any other thread.
#[derive(Clone)]
pub struct Waker(Arc<Alarm>);

impl Waker {
    fn new() -> io::Result<(Self, UnixStream)> {
        let (bell, ear) = UnixStream::pair()?;
        bell.set_nonblocking(true)?;
        ear.set_nonblocking(true)?;
        let alarm = Alarm {
            bell,
            stopped: AtomicBool::new(false),
        };
        Ok((Self(Arc::new(alarm)), ear))
    }
    /// The next or the running wait ends with [`Heard::Woken`].
    pub fn wake(&self) {
        // Full means that it rings already.
        let _ = (&self.0.bell).write(&[1]);
    }
    /// The same for good; a write that nobody takes ends, too.
    pub fn stop(&self) {
        self.0.stopped.store(true, Ordering::SeqCst);
        self.wake();
    }
    pub fn stopped(&self) -> bool {
        self.0.stopped.load(Ordering::SeqCst)
    }
}

enum Ended {
    Ready,
    Woken,
    Late,
}

struct Waiting {
    waker: Waker,
    ear: UnixStream,
}

impl Waiting {
    fn new() -> io::Result<Self> {
        let (waker, ear) = Waker::new()?;
        Ok(Self { waker, ear })
    }

    /// Until `fd` is ready for `events`. With `wakes` any call ends it,
    /// without only the last one.
    fn wait(&self, fd: RawFd, events: i16, until: Option<Instant>, wakes: bool) -> Ended {
        let mut heard = false;
        let ended = loop {
            if self.waker.stopped() {
                break Ended::Woken;
            }
            let left = until.map_or(-1, |u| {
                let left = u.saturating_duration_since(Instant::now()).as_millis();
                // One more, or the last fraction of a millisecond would spin.
                i32::try_from(left + 1).unwrap_or(i32::MAX)
            });
            let entry = |fd, events| libc::pollfd {
                fd,
                events,
                revents: 0,
            };
            let mut list = [
                entry(fd, events),
                // A negative one is skipped.
                entry(if heard { -1 } else { self.ear.as_raw_fd() }, libc::POLLIN),
            ];
            // SAFETY: two entries, valid for the length of the call.
            let count = unsafe { libc::poll(list.as_mut_ptr(), 2, left) };
            if count < 0 {
                match io::Error::last_os_error() {
                    e if e.kind() == ErrorKind::Interrupted => {}
                    e if for_now(&e) => std::thread::sleep(SHORT_OF_MEMORY),
                    _ => break Ended::Late,
                }
            }
            if count > 0 && list[0].revents != 0 {
                break Ended::Ready;
            }
            if count > 0 && list[1].revents != 0 {
                let mut calls = [0; 64];
                while matches!((&self.ear).read(&mut calls), Ok(n) if n == calls.len()) {}
                if wakes {
                    break Ended::Woken;
                }
                heard = true;
            }
            if until.is_some_and(|u| u <= Instant::now()) {
                break Ended::Late;
            }
        };
        if heard {
            // For the next read.
            self.waker.wake();
        }
        ended
    }
}

/// One end of the socket.
pub struct Channel {
    stream: UnixStream,
    waiting: Arc<Waiting>,
    lines: Lines,
}

impl Channel {
    fn new(stream: UnixStream, waiting: Arc<Waiting>) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        Ok(Self {
            stream,
            waiting,
            lines: Lines::default(),
        })
    }

    /// [`Waker::stop`] was called.
    pub fn stopped(&self) -> bool {
        self.waiting.waker.stopped()
    }

    /// Waits for the next line of at most `limit` bytes. `None`: as long as
    /// it takes.
    pub fn read_line(&mut self, limit: usize, wait: Option<Duration>) -> Heard {
        let until = wait.map(|w| Instant::now() + w);
        loop {
            if let Some(heard) = self.lines.next(limit) {
                return heard;
            }
            let fd = self.stream.as_raw_fd();
            match self.waiting.wait(fd, libc::POLLIN, until, true) {
                Ended::Ready => {}
                Ended::Woken => return Heard::Woken,
                Ended::Late => return Heard::Late,
            }
            let mut buffer = [0u8; 4096];
            match self.stream.read(&mut buffer) {
                Ok(0) => return Heard::Gone,
                Ok(n) => self.lines.add(&buffer[..n]),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                Err(_) => return Heard::Gone,
            }
        }
    }

    /// Writes a line. False when the other side is gone, does not take it in
    /// time, or [`Waker::stop`] was called.
    pub fn send(&mut self, line: &[u8], wait: Duration) -> bool {
        let until = Some(Instant::now() + wait);
        let mut bytes = Vec::with_capacity(line.len() + 1);
        bytes.extend_from_slice(line);
        bytes.push(b'\n');
        let mut rest = bytes.as_slice();
        while !rest.is_empty() {
            let fd = self.stream.as_raw_fd();
            if !matches!(
                self.waiting.wait(fd, libc::POLLOUT, until, false),
                Ended::Ready
            ) {
                return false;
            }
            match self.stream.write(rest) {
                Ok(n) if n > 0 => rest = &rest[n..],
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                Err(e) if for_now(&e) && until > Some(Instant::now()) => {
                    std::thread::sleep(SHORT_OF_MEMORY);
                }
                _ => return false,
            }
        }
        true
    }
}

fn own_user() -> u32 {
    // SAFETY: takes nothing and cannot fail.
    unsafe { libc::geteuid() }
}

/// The user at the other end.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn user_of(stream: &UnixStream) -> io::Result<u32> {
    let mut peer = libc::ucred {
        pid: 0,
        uid: u32::MAX,
        gid: 0,
    };
    let mut size = size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: a valid socket and a place of the size given.
    let error = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut peer).cast(),
            &mut size,
        )
    };
    if error != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(peer.uid)
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn user_of(stream: &UnixStream) -> io::Result<u32> {
    let (mut user, mut group) = (u32::MAX, 0);
    // SAFETY: a valid socket and two places for the ids.
    if unsafe { libc::getpeereid(stream.as_raw_fd(), &mut user, &mut group) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(user)
}

fn socket_path(place: &Place) -> PathBuf {
    place.folder.join("socket")
}

/// Ours, and closed to everybody else.
fn check(path: &Path, mode: u32) -> Result<(), Closed> {
    let is = std::fs::symlink_metadata(path)?;
    if is.uid() != own_user() || is.permissions().mode() & 0o777 != mode {
        return Err(Closed::Rights(format!(
            "{} {:o}",
            path.display(),
            is.permissions().mode() & 0o777
        )));
    }
    Ok(())
}

/// The end that waits for visitors, one after the other.
pub struct Door {
    listener: UnixListener,
    waiting: Arc<Waiting>,
    visitor: Option<Channel>,
    path: PathBuf,
}

impl Door {
    pub fn open(place: &Place) -> Result<Self, Closed> {
        let path = socket_path(place);
        if path.as_os_str().len() >= PATH_BYTES {
            return Err(Closed::PathTooLong(path));
        }
        if let Some(above) = place.folder.parent() {
            std::fs::create_dir_all(above)?;
        }
        match std::fs::DirBuilder::new().mode(0o700).create(&place.folder) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e.into()),
            _ => {}
        }
        if !std::fs::symlink_metadata(&place.folder)?.is_dir() {
            return Err(Closed::Rights(place.folder.display().to_string()));
        }
        check(&place.folder, 0o700)?;
        // Left over from a program that was killed. Only a socket goes, and
        // only when nobody answers there.
        match std::fs::symlink_metadata(&path) {
            Ok(old) if !old.file_type().is_socket() => {
                return Err(Closed::Rights(path.display().to_string()));
            }
            Ok(_) => match UnixStream::connect(&path) {
                Err(e) if e.kind() == ErrorKind::ConnectionRefused => std::fs::remove_file(&path)?,
                _ => return Err(Closed::InUse),
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        let listener = UnixListener::bind(&path)?;
        let door = Self {
            listener,
            waiting: Arc::new(Waiting::new()?),
            visitor: None,
            path,
        };
        std::fs::set_permissions(&door.path, std::fs::Permissions::from_mode(0o600))?;
        check(&door.path, 0o600)?;
        door.listener.set_nonblocking(true)?;
        Ok(door)
    }

    pub fn waker(&self) -> Waker {
        self.waiting.waker.clone()
    }

    /// Sleeps until a visitor comes; `None` when it was woken. The visitor
    /// before is sent away.
    pub fn wait(&mut self) -> Option<&mut Channel> {
        self.hang_up();
        loop {
            let fd = self.listener.as_raw_fd();
            match self.waiting.wait(fd, libc::POLLIN, None, true) {
                Ended::Ready => {}
                Ended::Woken => return None,
                // `poll` itself failed: not again at once.
                Ended::Late => std::thread::sleep(Duration::from_secs(1)),
            }
            let Ok((stream, _)) = self.listener.accept() else {
                // Out of files, or the visitor left again.
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            if user_of(&stream).ok() != Some(own_user()) {
                continue;
            }
            if let Ok(channel) = Channel::new(stream, self.waiting.clone()) {
                return Some(self.visitor.insert(channel));
            }
        }
    }

    /// Ends the visit.
    pub fn hang_up(&mut self) {
        self.visitor = None;
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        if let Some(folder) = self.path.parent() {
            let _ = std::fs::remove_dir(folder);
        }
    }
}

/// Goes to the door, if somebody of this user opened it.
pub fn visit(place: &Place) -> Result<Channel, NoVisit> {
    let path = socket_path(place);
    if path.as_os_str().len() >= PATH_BYTES {
        return Err(NoVisit::Nobody);
    }
    let until = Instant::now() + BUSY_WAIT;
    let stream = loop {
        match UnixStream::connect(&path) {
            Ok(stream) => break stream,
            // Nobody of this user can be behind a folder that is closed to
            // this user.
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::NotFound
                        | ErrorKind::ConnectionRefused
                        | ErrorKind::PermissionDenied
                ) =>
            {
                return Err(NoVisit::Nobody);
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock && Instant::now() < until => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Err(NoVisit::Busy),
            Err(e) => return Err(NoVisit::System(e)),
        }
    };
    if user_of(&stream).map_err(NoVisit::System)? != own_user() {
        return Err(NoVisit::Stranger);
    }
    let waiting = Waiting::new().map_err(NoVisit::System)?;
    Channel::new(stream, Arc::new(waiting)).map_err(NoVisit::System)
}
