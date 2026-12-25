//! "An AI may read along": while the person has switched it on, a program
//! like Claude Desktop can use the connection of this window through
//! `caruspex_cli mcp` (docs/mcp.md), only to read. Off from the start, never
//! saved, over when the program closes.
//!
//! Off means that there is nothing: no thread, no pipe, no socket. On, one
//! thread sleeps in the operating system until somebody comes.
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use caruspex_i18n::l;
use caruspex_mcp::local::{Closed, Door, Place, Waker};
use caruspex_mcp::{Ask, Lender, Over, lend};
use serde::Serialize;

use crate::texts::args;
use crate::worker::WorkerHandle;

/// Calls the person can look back at.
const CALLS: usize = 20;
/// The longest one call may keep the adapter, as with an adapter of the
/// server's own.
const CALL_LIMIT: Duration = Duration::from_secs(240);
/// Reading and writing JSON is all this thread does.
const STACK: usize = 256 * 1024;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AiCall {
    /// Milliseconds since 1970.
    time: i64,
    /// The name the program gives itself.
    program: String,
    tool: String,
    /// "running", "answered", "failed" or "stopped"
    state: &'static str,
}

/// What the interface shows; the event "ai_along" and the answer of both
/// commands.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct AiState {
    pub on: bool,
    /// The newest first.
    pub calls: VecDeque<AiCall>,
}

type Tell = Box<dyn Fn(&AiState) + Send + Sync>;

struct Shown {
    state: Mutex<AiState>,
    tell: Tell,
}

impl Shown {
    fn change(&self, change: impl FnOnce(&mut AiState)) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut state);
        (self.tell)(&state);
    }
}

pub struct Share {
    worker: WorkerHandle,
    running: Mutex<Option<(Waker, JoinHandle<()>)>>,
    shown: Arc<Shown>,
}

struct App {
    worker: WorkerHandle,
    shown: Arc<Shown>,
}

impl Lender for App {
    fn start(&mut self, ask: Ask) {
        self.shown.change(|state| {
            state.calls.truncate(CALLS - 1);
            state.calls.push_front(AiCall {
                time: jiff::Timestamp::now().as_millisecond(),
                program: ask.program.clone(),
                tool: ask.tool.clone(),
                state: "running",
            });
        });
        self.worker.ask_for_ai(ask);
    }

    fn over(&mut self, how: Over) {
        self.shown.change(|state| {
            if let Some(call) = state.calls.front_mut() {
                call.state = match how {
                    Over::Answered => "answered",
                    Over::Failed => "failed",
                    Over::Stopped => "stopped",
                };
            }
        });
    }
}

impl Share {
    pub fn new(worker: WorkerHandle, tell: Tell) -> Self {
        Self {
            worker,
            running: Mutex::new(None),
            shown: Arc::new(Shown {
                state: Mutex::default(),
                tell,
            }),
        }
    }

    fn running(&self) -> MutexGuard<'_, Option<(Waker, JoinHandle<()>)>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn state(&self) -> AiState {
        let state = self.shown.state.lock();
        state.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Opens the door, or says why it stays closed.
    pub fn switch_on(&self, place: Option<Place>) -> Result<(), String> {
        let mut running = self.running();
        if running.as_ref().is_some_and(|(_, t)| !t.is_finished()) {
            return Ok(());
        }
        let door = place
            .ok_or(Closed::System(std::io::ErrorKind::NotFound.into()))
            .and_then(|place| Door::open(&place))
            .map_err(|why| reason(&why))?;
        let waker = door.waker();
        let mut app = App {
            worker: self.worker.clone(),
            shown: self.shown.clone(),
        };
        let thread = std::thread::Builder::new()
            .name("caruspex-ai".into())
            .stack_size(STACK)
            .spawn(move || lend(door, env!("CARGO_PKG_VERSION"), CALL_LIMIT, &mut app))
            .map_err(|e| reason(&Closed::System(e)))?;
        *running = Some((waker, thread));
        self.worker.lend_to_ai(true);
        self.shown.change(|state| state.on = true);
        Ok(())
    }

    /// Closes it. A call that runs ends after the request in flight.
    pub fn switch_off(&self) {
        let Some((waker, thread)) = self.running().take() else {
            return;
        };
        waker.stop();
        self.worker.lend_to_ai(false);
        // It only has to wake up; then the door is free for the next time.
        let _ = thread.join();
        self.shown.change(|state| state.on = false);
    }

    /// "Delete all data": off, and the calls are forgotten.
    pub fn forget(&self) {
        self.switch_off();
        self.shown.change(|state| state.calls.clear());
    }
}

fn reason(why: &Closed) -> String {
    match why {
        Closed::InUse => l(
            "Ein anderes Caruspex-Fenster von dir lässt schon eine KI mitlesen. Schalte es dort aus.",
            "Another Caruspex window of yours already lets an AI read along. Switch it off there.",
        )
        .to_string(),
        Closed::PathTooLong(path) => args(
            l(
                "Der Pfad %1 ist länger, als das Betriebssystem erlaubt.",
                "The path %1 is longer than the operating system allows.",
            ),
            &[&path.display()],
        ),
        Closed::Rights(what) => args(
            l(
                "Andere Benutzer dieses Computers könnten mitlesen, deshalb bleibt es aus. Zugriffsrechte: %1",
                "Other users of this computer could read along, so it stays off. Access rights: %1",
            ),
            &[what],
        ),
        Closed::System(error) => args(
            l(
                "Das ließ sich nicht einschalten: %1",
                "This could not be switched on: %1",
            ),
            &[error],
        ),
    }
}

#[cfg(test)]
#[path = "share_tests.rs"]
mod tests;
