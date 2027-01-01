//! Small timing helpers.

use std::cell::Cell;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

thread_local! {
    /// When set, `sleep_ms` on this thread follows the demo clock.
    static DEMO_SLEEP: std::cell::RefCell<Option<fn(u64)>> = const { std::cell::RefCell::new(None) };
    /// Microseconds of a simulated clock on this thread, or None: while a
    /// simulator runs here, the short pauses of the protocol code move its
    /// clock instead of the thread, so a slow machine cannot make a
    /// simulated control unit see a reply as late.
    // It is const already; on Android (emulated thread locals) clippy
    // still asks for it.
    #[allow(clippy::missing_const_for_thread_local)]
    static VIRTUAL_US: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Switches this thread to a simulated clock starting at zero (true) or back
/// to real time (false).
pub fn use_virtual_clock(on: bool) {
    VIRTUAL_US.with(|c| c.set(on.then_some(0)));
}

/// The simulated clock of this thread, if one is in use.
pub fn virtual_now_us() -> Option<u64> {
    VIRTUAL_US.with(Cell::get)
}

/// Moves the simulated clock of this thread forward; no effect in real time.
pub(crate) fn advance_virtual_us(us: u64) {
    VIRTUAL_US.with(|c| {
        if let Some(now) = c.get() {
            c.set(Some(now + us));
        }
    });
}

fn start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// Milliseconds of the simulated clock of this thread, or [`now_ms`] in real
/// time: how long something took whose pauses may be simulated.
pub fn clock_ms() -> u64 {
    virtual_now_us().map_or_else(now_ms, |us| us / 1000)
}

/// Milliseconds since an arbitrary starting point, monotonically increasing.
pub fn now_ms() -> u64 {
    start().elapsed().as_millis() as u64
}

/// Microseconds on the clock [`sleep_ms`] waits on: the simulated one while
/// it is in use on this thread, otherwise the real one.
pub fn clock_us() -> u64 {
    virtual_now_us().unwrap_or_else(|| start().elapsed().as_micros() as u64)
}

/// For a read whose link is gone: waits whatever is left of `timeout_ms`
/// since `started`. A dead port or socket answers at once, and the callers
/// read in a loop until their deadline, so without this they would spin a
/// core for the whole wait (on every live request while a cable is pulled).
pub(crate) fn wait_out(started: Instant, timeout_ms: u64) {
    let left = Duration::from_millis(timeout_ms).saturating_sub(started.elapsed());
    if !left.is_zero() {
        std::thread::sleep(left);
    }
}

/// Waits until `millis` have gone since `started` ([`now_ms`]), and not at
/// all when they have: the pace of a series that is read round after round.
/// A car is slower than that by itself, but a recording answers at once, and
/// every round would only be one more copy of the same values.
pub fn pace(started: u64, millis: u64) {
    let left = (started + millis).saturating_sub(now_ms());
    if left > 0 {
        sleep_ms(left);
    }
}

/// Routes `sleep_ms` on this thread through the demo clock, or clears that.
pub fn set_demo_sleep(hook: Option<fn(u64)>) {
    DEMO_SLEEP.with(|slot| *slot.borrow_mut() = hook);
}

pub fn sleep_ms(milliseconds: u64) {
    let hook = DEMO_SLEEP.with(|slot| *slot.borrow());
    if let Some(hook) = hook {
        hook(milliseconds);
        return;
    }
    if virtual_now_us().is_some() {
        advance_virtual_us(milliseconds * 1000);
        return;
    }
    std::thread::sleep(Duration::from_millis(milliseconds));
}

/// Waits until a fixed point in time instead of for a duration.
///
/// Operating systems like to sleep a few milliseconds too long. The 5-baud
/// wake-up address strings ten bits together, so the overshoot adds up. With a
/// fixed target per bit the error stays the same for every bit instead of
/// accumulating.
pub fn sleep_until_ms(deadline: u64) {
    loop {
        let now = now_ms();
        if now >= deadline {
            return;
        }
        let remaining = deadline - now;
        // Busy-wait for the last bit, otherwise we oversleep the deadline.
        if remaining > 3 {
            std::thread::sleep(Duration::from_millis(remaining - 2));
        } else {
            std::thread::yield_now();
        }
    }
}
