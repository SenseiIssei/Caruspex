//! iPhone and iPad: adapters with classic Bluetooth that Apple calls
//! accessories. iOS shows an app only those whose protocol its Info.plist
//! names (`UISupportedExternalAccessoryProtocols`). The project names none,
//! it comes in when the app is signed (docs/ios.md); without one nothing
//! here finds or opens anything.
//!
//! The streams of a session belong to the run loop of one thread. That
//! thread sleeps until the adapter sends something or [`Socket`] has
//! something to send, so a waiting connection costs nothing.
#![allow(unsafe_code)]

use std::io;
use std::ptr::{self, NonNull};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_core_foundation::{
    CFRetained, CFRunLoop, CFRunLoopSource, CFRunLoopSourceContext, kCFRunLoopDefaultMode,
};
use objc2_external_accessory::{EAAccessory, EAAccessoryManager, EASession};
use objc2_foundation::{
    NSArray, NSBundle, NSDefaultRunLoopMode, NSInputStream, NSOutputStream, NSRunLoop, NSStream,
    NSStreamDelegate, NSStreamEvent, NSStreamStatus, NSString, ns_string,
};

use crate::ble_profile::obd_adapter_name_score;
use crate::bluetooth::BleDevice;
use crate::bt_classic::RfcommSocket;

/// Starts the id of an accessory in the device list, its name follows. The
/// number iOS gives it changes with every connection.
pub(crate) const ID: &str = "accessory:";

/// How long a paired adapter may take to show up when connecting.
const APPEAR_TIMEOUT: Duration = Duration::from_secs(5);
/// How long the two streams may take to open.
const OPEN_TIMEOUT: Duration = Duration::from_secs(10);
/// Everything arrives as an event. This is only how long one that got lost
/// would go unnoticed, while nothing waits to be sent and while something does.
const IDLE_SECONDS: f64 = 2.0;
const SENDING_SECONDS: f64 = 0.02;
/// What waits for the next read at most, as in [`crate::tcp`].
const WAITING_LIMIT: usize = 64 * 1024;

/// The protocols this app may use, from its Info.plist.
fn protocols() -> Vec<Retained<NSString>> {
    let key = ns_string!("UISupportedExternalAccessoryProtocols");
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(key)
        .and_then(|value| value.downcast::<NSArray>().ok())
        .map(|list| {
            list.iter()
                .filter_map(|name| name.downcast::<NSString>().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether this build of the app may talk to accessories at all.
pub fn allowed() -> bool {
    autoreleasepool(|_| !protocols().is_empty())
}

/// The connected accessories the app may use, each with the protocol.
fn connected() -> Vec<(Retained<EAAccessory>, Retained<NSString>)> {
    let ours = protocols();
    if ours.is_empty() {
        return Vec::new();
    }
    // SAFETY: plain getters without conditions.
    let accessories =
        unsafe { EAAccessoryManager::sharedAccessoryManager().connectedAccessories() };
    accessories
        .iter()
        .filter_map(|accessory| {
            // SAFETY: as above.
            let offered = unsafe { accessory.protocolStrings() };
            let protocol = ours
                .iter()
                .find(|own| offered.iter().any(|o| o.isEqualToString(own)))?
                .clone();
            Some((accessory, protocol))
        })
        .collect()
}

fn name_of(accessory: &EAAccessory) -> String {
    // SAFETY: a plain getter.
    unsafe { accessory.name() }.to_string().trim().to_string()
}

/// The accessories for the device list. An adapter that was just switched on
/// may need a moment, so an empty list is asked for again until `milliseconds`
/// are over.
pub(crate) fn devices(milliseconds: u64) -> Vec<BleDevice> {
    if !allowed() {
        return Vec::new();
    }
    let deadline = Instant::now() + Duration::from_millis(milliseconds);
    loop {
        let found: Vec<BleDevice> = autoreleasepool(|_| {
            connected()
                .iter()
                .map(|(accessory, _)| {
                    let name = name_of(accessory);
                    BleDevice {
                        id: format!("{ID}{name}"),
                        // Only adapters speak the protocol, whatever the name.
                        score: obd_adapter_name_score(&name).max(3),
                        name,
                        classic: true,
                        ..BleDevice::default()
                    }
                })
                .collect()
        });
        let left = deadline.saturating_duration_since(Instant::now());
        if !found.is_empty() || left.is_zero() {
            return found;
        }
        std::thread::sleep(left.min(Duration::from_millis(500)));
    }
}

#[derive(Default)]
struct State {
    input: Vec<u8>,
    output: Vec<u8>,
    /// The connection is gone.
    closed: bool,
    /// The socket is gone, the thread ends.
    stop: bool,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Says that the connection is gone, however the thread ends.
struct HangUp(Arc<Shared>);

impl Drop for HangUp {
    fn drop(&mut self) {
        self.0.state().closed = true;
        self.0.changed.notify_all();
    }
}

/// Wakes the run loop of the thread.
struct Bell {
    run_loop: CFRetained<CFRunLoop>,
    source: CFRetained<CFRunLoopSource>,
}

// SAFETY: Apple allows signalling a source and waking a run loop from any
// thread, and nothing else is done with the two.
unsafe impl Send for Bell {}

impl Bell {
    /// For the run loop of this thread.
    fn hang() -> Option<Self> {
        unsafe extern "C-unwind" fn nothing(_info: *mut std::ffi::c_void) {}
        let mut context = CFRunLoopSourceContext {
            version: 0,
            info: ptr::null_mut(),
            retain: None,
            release: None,
            copyDescription: None,
            equal: None,
            hash: None,
            schedule: None,
            cancel: None,
            perform: Some(nothing),
        };
        // SAFETY: the context is valid and copied, `nothing` ignores `info`.
        let source = unsafe { CFRunLoopSource::new(None, 0, &mut context) }?;
        let run_loop = CFRunLoop::current()?;
        // SAFETY: a constant of the system.
        run_loop.add_source(Some(&source), unsafe { kCFRunLoopDefaultMode });
        Some(Self { run_loop, source })
    }

    fn ring(&self) {
        self.source.signal();
        self.run_loop.wake_up();
    }
}

impl Drop for Bell {
    fn drop(&mut self) {
        self.source.invalidate();
    }
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and there is no Drop.
    #[unsafe(super(NSObject))]
    #[name = "CaruspexAccessoryEvents"]
    /// Streams only report to a delegate. All it does is end the wait.
    struct Events;

    unsafe impl NSObjectProtocol for Events {}

    unsafe impl NSStreamDelegate for Events {
        #[unsafe(method(stream:handleEvent:))]
        fn stream_handle_event(&self, _stream: &NSStream, _event: NSStreamEvent) {
            if let Some(run_loop) = CFRunLoop::current() {
                run_loop.stop();
            }
        }
    }
);

impl Events {
    fn new() -> Retained<Self> {
        // SAFETY: init of NSObject.
        unsafe { msg_send![Self::alloc(), init] }
    }
}

/// An open session with its two streams on the run loop of this thread.
struct Session {
    accessory: Retained<EAAccessory>,
    input: Retained<NSInputStream>,
    output: Retained<NSOutputStream>,
    // The streams do not keep it alive.
    _events: Retained<Events>,
    _session: Retained<EASession>,
}

impl Session {
    fn open(accessory: Retained<EAAccessory>, protocol: &NSString) -> Option<Self> {
        // SAFETY: the accessory is connected and offers the protocol; nil,
        // when somebody else holds it, is None here.
        let session = unsafe {
            EASession::initWithAccessory_forProtocol(EASession::alloc(), &accessory, protocol)
        }?;
        // SAFETY: plain getters.
        let (input, output) = unsafe { (session.inputStream()?, session.outputStream()?) };
        let events = Events::new();
        for stream in [&**input, &**output] {
            // SAFETY: the delegate lives as long as the streams (Drop below),
            // and everything stays on this thread.
            unsafe {
                stream.setDelegate(Some(ProtocolObject::from_ref(&*events)));
                stream
                    .scheduleInRunLoop_forMode(&NSRunLoop::currentRunLoop(), NSDefaultRunLoopMode);
            }
            stream.open();
        }
        Some(Self {
            accessory,
            input,
            output,
            _events: events,
            _session: session,
        })
    }

    fn is_open(&self) -> bool {
        [&**self.input, &**self.output].iter().all(|stream| {
            matches!(
                stream.streamStatus(),
                NSStreamStatus::Open | NSStreamStatus::Reading | NSStreamStatus::Writing
            )
        })
    }

    fn is_gone(&self) -> bool {
        // SAFETY: a plain getter.
        let there = unsafe { self.accessory.isConnected() };
        !there
            || [&**self.input, &**self.output].iter().any(|stream| {
                matches!(
                    stream.streamStatus(),
                    NSStreamStatus::AtEnd | NSStreamStatus::Closed | NSStreamStatus::Error
                )
            })
    }

    /// Takes what has arrived. False when the stream has ended.
    fn receive(&self, shared: &Shared) -> bool {
        let mut buffer = [0u8; 1024];
        while self.input.hasBytesAvailable() {
            // SAFETY: the buffer is as long as it says.
            let n = unsafe {
                self.input
                    .read_maxLength(NonNull::from(&mut buffer).cast(), buffer.len())
            };
            let Ok(n @ 1..) = usize::try_from(n) else {
                return false;
            };
            let mut state = shared.state();
            let room = WAITING_LIMIT.saturating_sub(state.input.len());
            state.input.extend_from_slice(&buffer[..n.min(room)]);
            drop(state);
            shared.changed.notify_all();
        }
        true
    }

    /// Sends what waits, as far as the stream takes it. False when it broke.
    fn send(&self, shared: &Shared) -> bool {
        while self.output.hasSpaceAvailable() {
            let mut state = shared.state();
            let Some(first) = NonNull::new(state.output.as_mut_ptr()) else {
                return true;
            };
            if state.output.is_empty() {
                return true;
            }
            // SAFETY: the bytes stay where they are while the lock is held.
            let n = unsafe { self.output.write_maxLength(first, state.output.len()) };
            let Ok(n) = usize::try_from(n) else {
                return false;
            };
            if n == 0 {
                return true;
            }
            let n = n.min(state.output.len());
            state.output.drain(..n);
        }
        true
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        for stream in [&**self.input, &**self.output] {
            stream.close();
            // SAFETY: the same run loop as in `open`, on the same thread.
            unsafe {
                stream.setDelegate(None);
                stream
                    .removeFromRunLoop_forMode(&NSRunLoop::currentRunLoop(), NSDefaultRunLoopMode);
            }
        }
    }
}

/// Sleeps until an event, the bell, or `seconds` are over.
fn wait(seconds: f64) {
    // SAFETY: a constant of the system.
    CFRunLoop::run_in_mode(unsafe { kCFRunLoopDefaultMode }, seconds, true);
}

fn open_session(name: &str) -> Result<Session, String> {
    let deadline = Instant::now() + APPEAR_TIMEOUT;
    let (accessory, protocol) = loop {
        let found = connected().into_iter().find(|(a, _)| name_of(a) == name);
        if let Some(found) = found {
            break found;
        }
        if Instant::now() >= deadline {
            return Err(String::new());
        }
        std::thread::sleep(Duration::from_millis(250));
    };
    let session = Session::open(accessory, &protocol).ok_or("EASession")?;
    let deadline = Instant::now() + OPEN_TIMEOUT;
    while !session.is_open() {
        if session.is_gone() || Instant::now() >= deadline {
            return Err("NSStream".to_string());
        }
        wait(0.25);
    }
    Ok(session)
}

/// The thread of a connection: opens it, says how that went, and then
/// carries the bytes both ways until one side ends it.
fn carry(name: &str, shared: &Arc<Shared>, ready: &Sender<Result<Bell, String>>) {
    let _hang_up = HangUp(shared.clone());
    let session = match autoreleasepool(|_| open_session(name)) {
        Ok(session) => session,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let Some(bell) = Bell::hang() else {
        let _ = ready.send(Err("CFRunLoop".to_string()));
        return;
    };
    if ready.send(Ok(bell)).is_err() {
        return;
    }
    loop {
        let alive = autoreleasepool(|_| {
            session.receive(shared) && session.send(shared) && !session.is_gone()
        });
        let (stop, sending) = {
            let state = shared.state();
            (state.stop, !state.output.is_empty())
        };
        if !alive || stop {
            return;
        }
        autoreleasepool(|_| {
            wait(if sending {
                SENDING_SECONDS
            } else {
                IDLE_SECONDS
            })
        });
    }
}

/// An open connection to an accessory.
pub struct Socket {
    shared: Arc<Shared>,
    bell: Bell,
    thread: Option<JoinHandle<()>>,
}

/// Connects to the accessory with this name. An empty error means that no
/// such accessory is connected to the phone.
pub(crate) fn connect(name: &str) -> Result<Socket, String> {
    let shared = Arc::new(Shared::default());
    let (ready, opened) = channel();
    let thread = std::thread::Builder::new()
        .name("caruspex-accessory".into())
        .spawn({
            let (name, shared) = (name.to_string(), shared.clone());
            move || carry(&name, &shared, &ready)
        })
        .map_err(|e| e.to_string())?;
    let bell = opened.recv().map_err(|e| e.to_string())??;
    Ok(Socket {
        shared,
        bell,
        thread: Some(thread),
    })
}

impl RfcommSocket for Socket {
    fn send(&mut self, data: &[u8]) -> io::Result<usize> {
        let mut state = self.shared.state();
        if state.closed {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        state.output.extend_from_slice(data);
        drop(state);
        self.bell.ring();
        Ok(data.len())
    }

    fn receive(&mut self, out: &mut Vec<u8>, timeout_ms: u64) -> io::Result<usize> {
        let (mut state, _) = self
            .shared
            .changed
            .wait_timeout_while(
                self.shared.state(),
                Duration::from_millis(timeout_ms),
                |state| state.input.is_empty() && !state.closed,
            )
            .unwrap_or_else(PoisonError::into_inner);
        let n = state.input.len();
        if n == 0 && state.closed {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        out.append(&mut state.input);
        Ok(n)
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        self.shared.state().stop = true;
        self.bell.ring();
        // The next connection needs the session to be closed.
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
