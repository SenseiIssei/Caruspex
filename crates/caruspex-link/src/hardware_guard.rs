//! One guard for every real port, cable or socket.
//!
//! While the demo clock is active, opening real hardware is refused here,
//! at the lowest point that opens it, so a caller that forgot its own check
//! still cannot open a real adapter.

use std::sync::atomic::{AtomicUsize, Ordering};

static DEMO_CLOCK_WORKERS: AtomicUsize = AtomicUsize::new(0);

/// Called when a worker installs the demo clock.
pub fn demo_clock_hardware_block_started() {
    DEMO_CLOCK_WORKERS.fetch_add(1, Ordering::SeqCst);
}

/// Called when a worker with the demo clock is dropped.
pub fn demo_clock_hardware_block_ended() {
    let _ = DEMO_CLOCK_WORKERS.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
        Some(n.saturating_sub(1))
    });
}

/// Refuses to open real hardware while any demo clock is active.
pub fn reject_real_hardware() -> Result<(), String> {
    if DEMO_CLOCK_WORKERS.load(Ordering::SeqCst) > 0 {
        Err("--demo-clock cannot be used with real hardware".to_string())
    } else {
        Ok(())
    }
}
