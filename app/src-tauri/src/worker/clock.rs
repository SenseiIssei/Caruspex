// The time the live loop goes by. A test with a simulated car sets it, so
// that nothing in it depends on how fast the computer is.
#[cfg(test)]
use std::cell::Cell;
use std::time::Instant;

#[cfg(test)]
thread_local! {
    static SET: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(super) fn now() -> Instant {
    #[cfg(test)]
    if let Some(time) = SET.get() {
        return time;
    }
    Instant::now()
}

/// Stops the clock of this thread at a time, or lets it go again (`None`).
#[cfg(test)]
pub(super) fn set(time: Option<Instant>) {
    SET.set(time);
}
