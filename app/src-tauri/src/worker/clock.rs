// The time the live loop goes by. A test with a simulated car sets it, so
// that nothing in it depends on how fast the computer is. Under --demo-clock,
// the worker thread uses the shared DemoRunClock (u64 nanoseconds of run time).
use std::cell::{Cell, RefCell};
use std::ops::Add;
use std::time::{Duration, Instant};

use caruspex_demo::DemoRunClock;

#[cfg(test)]
thread_local! {
    static SET: Cell<Option<Instant>> = const { Cell::new(None) };
}

thread_local! {
    static DEMO_CLOCK: RefCell<Option<DemoRunClock>> = const { RefCell::new(None) };
    static POLL_ROUND_TIME: Cell<Option<f64>> = const { Cell::new(None) };
}

/// A worker-thread timestamp: either a real monotonic `Instant` or `u64`
/// nanoseconds of run time on the shared `DemoRunClock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum WorkerInstant {
    Real(Instant),
    Demo(u64),
}

impl WorkerInstant {
    pub(super) fn saturating_duration_since(self, earlier: WorkerInstant) -> Duration {
        match (self, earlier) {
            (WorkerInstant::Real(a), WorkerInstant::Real(b)) => a.saturating_duration_since(b),
            (WorkerInstant::Demo(a), WorkerInstant::Demo(b)) => {
                Duration::from_nanos(a.saturating_sub(b))
            }
            _ => Duration::ZERO,
        }
    }

    pub(super) fn elapsed(self) -> Duration {
        worker_now().saturating_duration_since(self)
    }

    pub(super) fn demo_ns(self) -> Option<u64> {
        match self {
            WorkerInstant::Demo(ns) => Some(ns),
            WorkerInstant::Real(_) => None,
        }
    }
}

impl Add<Duration> for WorkerInstant {
    type Output = WorkerInstant;

    fn add(self, rhs: Duration) -> WorkerInstant {
        match self {
            WorkerInstant::Real(t) => WorkerInstant::Real(t + rhs),
            WorkerInstant::Demo(ns) => {
                let add_ns = u64::try_from(rhs.as_nanos()).unwrap_or(u64::MAX);
                WorkerInstant::Demo(ns.saturating_add(add_ns))
            }
        }
    }
}

pub(super) fn now() -> Instant {
    #[cfg(test)]
    if let Some(time) = SET.get() {
        return time;
    }
    Instant::now()
}

pub(super) fn worker_now() -> WorkerInstant {
    DEMO_CLOCK.with(|slot| {
        if let Some(clock) = slot.borrow().as_ref() {
            WorkerInstant::Demo(clock.now_ns())
        } else {
            WorkerInstant::Real(now())
        }
    })
}

pub(super) fn set_demo_clock(clock: Option<DemoRunClock>) {
    DEMO_CLOCK.with(|slot| {
        *slot.borrow_mut() = clock;
    });
}

pub(super) fn set_poll_round_time(time: Option<f64>) {
    POLL_ROUND_TIME.set(time);
}

/// Stamp in seconds for readings, adapter voltage, and check durations.
/// Uses the collapsed poll-round timestamp if inside one, then the demo clock,
/// otherwise `app_seconds()`.
pub(super) fn sample_seconds() -> f64 {
    if let Some(t) = POLL_ROUND_TIME.get() {
        return t;
    }
    DEMO_CLOCK.with(|slot| {
        if let Some(clock) = slot.borrow().as_ref() {
            clock.sample_seconds()
        } else {
            super::app_seconds()
        }
    })
}

/// Stops the clock of this thread at a time, or lets it go again (`None`).
#[cfg(test)]
pub(super) fn set(time: Option<Instant>) {
    SET.set(time);
}

fn demo_sleep_ms(milliseconds: u64) {
    let clock = DEMO_CLOCK.with(|slot| slot.borrow().clone());
    if let Some(clock) = clock {
        clock.sleep_run_ms(milliseconds);
    }
}

pub(super) fn install_demo_sleep(on: bool) {
    if on {
        caruspex_link::timing::set_demo_sleep(Some(demo_sleep_ms));
    } else {
        caruspex_link::timing::set_demo_sleep(None);
    }
}
