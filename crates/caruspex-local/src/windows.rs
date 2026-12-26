//! The named pipe. Every read, write and wait for a visitor is overlapped,
//! with an event of its own, so that a [`Waker`] or the time limit ends it.
//! An operation that was started is always waited for before its buffer goes.

use std::ffi::c_void;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use caruspex_j2534::pipe_access::{OnlyThisUser, access_of, only_this_user, user_sid};

use crate::{BUSY_WAIT, Closed, Heard, Lines, NoVisit, Place};

const PIPE_ACCESS_DUPLEX: u32 = 0x3;
const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x8;
/// SECURITY_IDENTIFICATION: the other side may see who we are, not act as us.
const SECURITY_IDENTIFICATION: u32 = 0x1_0000;

const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_PIPE_BUSY: i32 = 231;
const ERROR_PIPE_CONNECTED: i32 = 535;
const ERROR_IO_PENDING: i32 = 997;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const INFINITE: u32 = u32::MAX;

/// What the system keeps for each direction.
const BUFFER: u32 = 16 * 1024;

/// OVERLAPPED.
#[repr(C)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u64,
    event: *mut c_void,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(
        name: *const u16,
        open_mode: u32,
        pipe_mode: u32,
        max_instances: u32,
        out_buffer: u32,
        in_buffer: u32,
        default_timeout: u32,
        security: *const c_void,
    ) -> *mut c_void;
    fn ConnectNamedPipe(pipe: *mut c_void, overlapped: *mut Overlapped) -> i32;
    fn DisconnectNamedPipe(pipe: *mut c_void) -> i32;
    fn WaitNamedPipeW(name: *const u16, timeout: u32) -> i32;
    fn CreateEventW(
        security: *const c_void,
        manual: i32,
        raised: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn SetEvent(event: *mut c_void) -> i32;
    fn WaitForMultipleObjects(
        count: u32,
        handles: *const *mut c_void,
        all: i32,
        timeout: u32,
    ) -> u32;
    fn ReadFile(
        file: *mut c_void,
        buffer: *mut u8,
        size: u32,
        done: *mut u32,
        overlapped: *mut Overlapped,
    ) -> i32;
    fn WriteFile(
        file: *mut c_void,
        buffer: *const u8,
        size: u32,
        done: *mut u32,
        overlapped: *mut Overlapped,
    ) -> i32;
    fn CancelIoEx(file: *mut c_void, overlapped: *mut Overlapped) -> i32;
    fn GetOverlappedResult(
        file: *mut c_void,
        overlapped: *mut Overlapped,
        done: *mut u32,
        wait: i32,
    ) -> i32;
}

fn event(manual: bool) -> io::Result<OwnedHandle> {
    // SAFETY: no pointers that must be valid; the handle is new and ours.
    unsafe {
        let handle = CreateEventW(std::ptr::null(), i32::from(manual), 0, std::ptr::null());
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(OwnedHandle::from_raw_handle(handle))
    }
}

struct Alarm {
    event: OwnedHandle,
    stopped: AtomicBool,
}

/// Wakes the thread that waits at a door, from any other thread.
#[derive(Clone)]
pub struct Waker(Arc<Alarm>);

impl Waker {
    fn new() -> io::Result<Self> {
        Ok(Self(Arc::new(Alarm {
            event: event(false)?,
            stopped: AtomicBool::new(false),
        })))
    }
    /// The next or the running wait ends with [`Heard::Woken`].
    pub fn wake(&self) {
        // SAFETY: a valid event for as long as `self`.
        unsafe { SetEvent(self.0.event.as_raw_handle()) };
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

/// How an operation ended.
enum Ended {
    Done(u32),
    Gone,
    Woken,
    Late,
}

/// One end of the pipe.
pub struct Channel {
    pipe: OwnedHandle,
    ready: OwnedHandle,
    waker: Waker,
    lines: Lines,
}

impl Channel {
    fn new(pipe: OwnedHandle, waker: Waker) -> io::Result<Self> {
        Ok(Self {
            pipe,
            ready: event(true)?,
            waker,
            lines: Lines::default(),
        })
    }

    /// Starts an operation with `start` and waits for its end. `start` gets
    /// the pipe and the OVERLAPPED; whatever buffer it hands to Windows must
    /// live until this returns.
    fn run(
        &self,
        until: Option<Instant>,
        wakes: bool,
        start: impl FnOnce(*mut c_void, *mut Overlapped) -> i32,
    ) -> Ended {
        let pipe = self.pipe.as_raw_handle();
        let mut overlapped = Overlapped {
            internal: 0,
            internal_high: 0,
            offset: 0,
            event: self.ready.as_raw_handle(),
        };
        // One pointer for all, so that no new borrow ends the one Windows
        // still writes through.
        let overlapped = &raw mut overlapped;
        if start(pipe, overlapped) == 0 {
            match io::Error::last_os_error().raw_os_error() {
                Some(ERROR_IO_PENDING) => {}
                Some(ERROR_PIPE_CONNECTED) => return Ended::Done(0),
                _ => return Ended::Gone,
            }
        }
        let mut woken = false;
        let why = loop {
            let left = until.map_or(INFINITE, |u| {
                let left = u.saturating_duration_since(Instant::now()).as_millis();
                // One more, or the last fraction of a millisecond would spin.
                u32::try_from(left + 1).unwrap_or(INFINITE - 1)
            });
            let events = [
                self.ready.as_raw_handle(),
                self.waker.0.event.as_raw_handle(),
            ];
            // A write only listens for the end; what else woke it is told
            // to the next read.
            let count = if woken { 1 } else { 2 };
            // SAFETY: valid events for the length of the call.
            match unsafe { WaitForMultipleObjects(count, events.as_ptr(), 0, left) } {
                WAIT_OBJECT_0 => break None,
                1 if wakes || self.waker.stopped() => break Some(Ended::Woken),
                1 => woken = true,
                WAIT_TIMEOUT if until.is_some_and(|u| u > Instant::now()) => {}
                WAIT_TIMEOUT => break Some(Ended::Late),
                _ => break Some(Ended::Gone),
            }
            if woken && self.waker.stopped() {
                break Some(Ended::Woken);
            }
        };
        let mut done = 0;
        // SAFETY: the operation belongs to this OVERLAPPED. When it is still
        // open it is cancelled, and the last call waits until Windows has let
        // go of it and of the buffer.
        let finished = unsafe {
            if why.is_some() {
                CancelIoEx(pipe, overlapped);
            }
            GetOverlappedResult(pipe, overlapped, &mut done, 1) != 0
        };
        // It may have ended just before the cancel: then it counts, and the
        // call is kept for the next wait.
        if woken || (finished && matches!(why, Some(Ended::Woken))) {
            self.waker.wake();
        }
        match why {
            _ if finished => Ended::Done(done),
            None => Ended::Gone,
            Some(why) => why,
        }
    }

    /// [`Waker::stop`] was called.
    pub fn stopped(&self) -> bool {
        self.waker.stopped()
    }

    /// Waits for the next line of at most `limit` bytes. `None`: as long as
    /// it takes.
    pub fn read_line(&mut self, limit: usize, wait: Option<Duration>) -> Heard {
        let until = wait.map(|w| Instant::now() + w);
        loop {
            if let Some(heard) = self.lines.next(limit) {
                return heard;
            }
            if self.stopped() {
                return Heard::Woken;
            }
            let mut buffer = [0u8; 4096];
            let place = buffer.as_mut_ptr();
            // SAFETY: `buffer` outlives `run`, which waits for the end.
            let ended = self.run(until, true, |pipe, overlapped| unsafe {
                ReadFile(pipe, place, 4096, std::ptr::null_mut(), overlapped)
            });
            match ended {
                Ended::Done(n) => self.lines.add(&buffer[..n as usize]),
                Ended::Gone => return Heard::Gone,
                Ended::Woken => return Heard::Woken,
                Ended::Late => return Heard::Late,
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
            let size = u32::try_from(rest.len()).unwrap_or(u32::MAX);
            // SAFETY: `bytes` outlives `run`, which waits for the end.
            let ended = self.run(until, false, |pipe, overlapped| unsafe {
                WriteFile(pipe, rest.as_ptr(), size, std::ptr::null_mut(), overlapped)
            });
            match ended {
                Ended::Done(n) if n > 0 => rest = &rest[n as usize..],
                _ => return false,
            }
        }
        true
    }
}

fn pipe_name(place: &Place) -> io::Result<Vec<u16>> {
    let name = format!(r"\\.\pipe\caruspex-{}-{}", place.name, user_sid()?);
    Ok(name.encode_utf16().chain(Some(0)).collect())
}

/// The end that waits for visitors, one after the other. There is one
/// instance of the pipe, and it stays between two visitors, so nobody else
/// can take the name meanwhile.
pub struct Door {
    channel: Channel,
    /// Somebody may be connected from the wait before. A visitor that comes
    /// between the opening and the first wait must not be sent away.
    waited: bool,
}

impl Door {
    pub fn open(place: &Place) -> Result<Self, Closed> {
        let name = pipe_name(place)?;
        let access = OnlyThisUser::new()?;
        // SAFETY: a terminated name, and security attributes that live until
        // the end of this function.
        let handle = unsafe {
            CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_REJECT_REMOTE_CLIENTS,
                1,
                BUFFER,
                BUFFER,
                0,
                access.as_ptr(),
            )
        };
        if handle as isize == -1 {
            let error = io::Error::last_os_error();
            return Err(match error.raw_os_error() {
                Some(ERROR_ACCESS_DENIED | ERROR_PIPE_BUSY) => Closed::InUse,
                _ => Closed::System(error),
            });
        }
        // SAFETY: a new handle that belongs to nobody else.
        let pipe = unsafe { OwnedHandle::from_raw_handle(handle) };
        let is = access_of(pipe.as_handle())?;
        if is != only_this_user()? {
            return Err(Closed::Rights(is));
        }
        Ok(Self {
            channel: Channel::new(pipe, Waker::new()?)?,
            waited: false,
        })
    }

    pub fn waker(&self) -> Waker {
        self.channel.waker.clone()
    }

    /// Sleeps until a visitor comes; `None` when it was woken. The visitor
    /// before is sent away.
    pub fn wait(&mut self) -> Option<&mut Channel> {
        loop {
            self.hang_up();
            if self.channel.waker.stopped() {
                return None;
            }
            self.waited = true;
            // SAFETY: the OVERLAPPED is valid until `run` returns.
            let ended = self.channel.run(None, true, |pipe, overlapped| unsafe {
                ConnectNamedPipe(pipe, overlapped)
            });
            match ended {
                Ended::Done(_) => return Some(&mut self.channel),
                // Came and went before we looked.
                Ended::Gone | Ended::Late => {}
                Ended::Woken => {
                    // The pipe still listens. Somebody may come in before
                    // the next wait, which finds them; do not hang up on them.
                    self.waited = false;
                    return None;
                }
            }
        }
    }

    /// Ends the visit. What the visitor has not read yet is lost.
    pub fn hang_up(&mut self) {
        if std::mem::take(&mut self.waited) {
            // SAFETY: a valid pipe; nothing is running on it.
            unsafe { DisconnectNamedPipe(self.channel.pipe.as_raw_handle()) };
        }
        self.channel.lines = Lines::default();
    }
}

/// Goes to the door, if somebody of this user opened it.
pub fn visit(place: &Place) -> Result<Channel, NoVisit> {
    let name = pipe_name(place).map_err(NoVisit::System)?;
    let path = String::from_utf16_lossy(&name[..name.len() - 1]);
    let until = Instant::now() + BUSY_WAIT;
    let pipe = loop {
        // std only opens it: every read and write goes through `run`.
        let opened = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(FILE_FLAG_OVERLAPPED)
            .security_qos_flags(SECURITY_IDENTIFICATION)
            .open(&path);
        let error = match opened {
            Ok(file) => break OwnedHandle::from(file),
            Err(error) => error,
        };
        match error.raw_os_error() {
            Some(ERROR_FILE_NOT_FOUND) => return Err(NoVisit::Nobody),
            Some(ERROR_PIPE_BUSY) => {}
            // The pipe of another user, who took the name.
            Some(ERROR_ACCESS_DENIED) => return Err(NoVisit::Stranger),
            _ => return Err(NoVisit::System(error)),
        }
        let left = until.saturating_duration_since(Instant::now()).as_millis();
        // 0 would mean the default of the pipe.
        // SAFETY: a terminated name.
        if left == 0 || unsafe { WaitNamedPipeW(name.as_ptr(), left as u32) } == 0 {
            return Err(NoVisit::Busy);
        }
    };
    let is = access_of(pipe.as_handle()).map_err(NoVisit::System)?;
    if is != only_this_user().map_err(NoVisit::System)? {
        return Err(NoVisit::Stranger);
    }
    let waker = Waker::new().map_err(NoVisit::System)?;
    Channel::new(pipe, waker).map_err(NoVisit::System)
}
