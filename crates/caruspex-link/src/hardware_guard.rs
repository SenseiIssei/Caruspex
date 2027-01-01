//! One guard for every real port, cable or socket.
//!
//! While the demo clock is active, opening real hardware is refused here,
//! at the lowest point that opens it, so a caller that forgot its own check
//! still cannot open a real adapter.

use std::sync::atomic::{AtomicBool, Ordering};

static DEMO_CLOCK_BLOCKS_HARDWARE: AtomicBool = AtomicBool::new(false);

/// Called when the demo clock is installed or removed.
pub fn set_demo_clock_blocks_hardware(blocked: bool) {
    DEMO_CLOCK_BLOCKS_HARDWARE.store(blocked, Ordering::SeqCst);
}

/// Refuses to open real hardware while the demo clock is active.
pub fn reject_real_hardware() -> Result<(), String> {
    if DEMO_CLOCK_BLOCKS_HARDWARE.load(Ordering::SeqCst) {
        Err("--demo-clock cannot be used with real hardware".to_string())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_hardware_is_refused_only_while_the_demo_clock_blocks_it() {
        set_demo_clock_blocks_hardware(false);
        assert!(reject_real_hardware().is_ok());
        set_demo_clock_blocks_hardware(true);
        assert!(reject_real_hardware().is_err());
        set_demo_clock_blocks_hardware(false);
    }
}
