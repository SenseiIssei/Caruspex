//! One guard for every real port, cable or socket.
//!
//! While the demo clock is active, opening real hardware is refused here,
//! at the lowest point that opens it, so a caller that forgot its own check
//! still cannot open a real adapter.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

/// An app started with the demo clock: no thread of it opens anything.
static WHOLE_PROCESS: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// A worker with the demo clock runs on this thread. Tests run workers
    /// with and without it side by side in one process.
    static THIS_THREAD: Cell<bool> = const { Cell::new(false) };
}

/// Called once at the start of an app with the demo clock.
pub fn block_for_good() {
    WHOLE_PROCESS.store(true, Ordering::SeqCst);
}

/// Called by a worker with the demo clock for the thread it is on.
pub fn block_on_this_thread(on: bool) {
    THIS_THREAD.set(on);
}

/// Refuses to open real hardware while the demo clock is active.
pub fn reject_real_hardware() -> Result<(), String> {
    if WHOLE_PROCESS.load(Ordering::SeqCst) || THIS_THREAD.get() {
        Err("--demo-clock cannot be used with real hardware".to_string())
    } else {
        Ok(())
    }
}
