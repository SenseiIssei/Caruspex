//! Deterministic event scheduler and optional scheduling debug log for
//! `--demo-clock` runs.
//!
//! Orders events by `(time_ns, order)` so ties are always broken in a fixed
//! sequence.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkerTimerKind {
    Poll,
    BasicSetting,
    Voltage,
    KklKeepAlive,
    Link,
    Reconnect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventSource {
    WorkerTimer(WorkerTimerKind),
    JobDeadline,
    Simulator,
    Harness,
    ScheduledDelivery,
}

impl EventSource {
    pub fn default_reason(self) -> &'static str {
        match self {
            Self::WorkerTimer(WorkerTimerKind::Poll) => "worker poll timer",
            Self::WorkerTimer(WorkerTimerKind::BasicSetting) => "worker basic setting timer",
            Self::WorkerTimer(WorkerTimerKind::Voltage) => "worker voltage timer",
            Self::WorkerTimer(WorkerTimerKind::KklKeepAlive) => "worker KKL keep-alive timer",
            Self::WorkerTimer(WorkerTimerKind::Link) => "worker link timer",
            Self::WorkerTimer(WorkerTimerKind::Reconnect) => "worker reconnect timer",
            Self::JobDeadline => "job deadline",
            Self::Simulator => "simulator event",
            Self::Harness => "harness event",
            Self::ScheduledDelivery => "scheduled delivery",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScheduledEvent {
    pub time_ns: u64,
    pub order: u64,
    pub source: EventSource,
}

/// Kind of run-time movement recorded by the scheduling debug log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockMoveKind {
    NormalProgression,
    CatchUp,
    IdleSkip,
    FastForward,
    Jump,
    RateMax,
}

impl ClockMoveKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NormalProgression => "normal_progression",
            Self::CatchUp => "catch_up",
            Self::IdleSkip => "idle_skip",
            Self::FastForward => "fast_forward",
            Self::Jump => "jump",
            Self::RateMax => "rate_max",
        }
    }
}

/// One entry in the simulator scheduling debug log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScheduleLogEntry {
    Scheduled {
        at_ns: u64,
        due_ns: u64,
        order: u64,
        source: EventSource,
        reason: String,
    },
    Popped {
        at_ns: u64,
        due_ns: u64,
        order: u64,
        source: EventSource,
        reason: String,
    },
    Cancelled {
        at_ns: u64,
        due_ns: u64,
        order: u64,
        source: EventSource,
        reason: String,
    },
    ClockMove {
        kind: ClockMoveKind,
        from_ns: u64,
        to_ns: u64,
        reason: String,
    },
    Empty {
        at_ns: u64,
        reason: String,
    },
    NoProgress {
        at_ns: u64,
        reason: String,
    },
}

fn fmt_ns(ns: u64) -> String {
    format!("{:.6}s", ns as f64 / 1_000_000_000.0)
}

impl fmt::Display for ScheduleLogEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scheduled {
                at_ns,
                due_ns,
                order,
                source,
                reason,
            } => write!(
                f,
                "[demo-sched] schedule source={source:?} order={order} due={} at={} reason={reason:?}",
                fmt_ns(*due_ns),
                fmt_ns(*at_ns),
            ),
            Self::Popped {
                at_ns,
                due_ns,
                order,
                source,
                reason,
            } => write!(
                f,
                "[demo-sched] pop source={source:?} order={order} due={} at={} reason={reason:?}",
                fmt_ns(*due_ns),
                fmt_ns(*at_ns),
            ),
            Self::Cancelled {
                at_ns,
                due_ns,
                order,
                source,
                reason,
            } => write!(
                f,
                "[demo-sched] cancel source={source:?} order={order} due={} at={} reason={reason:?}",
                fmt_ns(*due_ns),
                fmt_ns(*at_ns),
            ),
            Self::ClockMove {
                kind,
                from_ns,
                to_ns,
                reason,
            } => write!(
                f,
                "[demo-sched] move kind={} from={} to={} reason={reason:?}",
                kind.as_str(),
                fmt_ns(*from_ns),
                fmt_ns(*to_ns),
            ),
            Self::Empty { at_ns, reason } => write!(
                f,
                "[demo-sched] empty at={} reason={reason:?}",
                fmt_ns(*at_ns),
            ),
            Self::NoProgress { at_ns, reason } => write!(
                f,
                "[demo-sched] no_progress at={} reason={reason:?}",
                fmt_ns(*at_ns),
            ),
        }
    }
}

struct ScheduleLogInner {
    enabled: AtomicBool,
    emit_stderr: AtomicBool,
    entries: Mutex<Vec<ScheduleLogEntry>>,
}

/// Shared simulator scheduling debug log. Off by default with a single
/// atomic check on the fast path.
#[derive(Clone)]
pub struct ScheduleLog(Arc<ScheduleLogInner>);

impl Default for ScheduleLog {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for ScheduleLog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScheduleLog")
            .field("enabled", &self.is_enabled())
            .finish()
    }
}

impl ScheduleLog {
    pub fn new() -> Self {
        Self(Arc::new(ScheduleLogInner {
            enabled: AtomicBool::new(false),
            emit_stderr: AtomicBool::new(true),
            entries: Mutex::new(Vec::new()),
        }))
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.0.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.0.enabled.load(Ordering::Relaxed)
    }

    pub fn set_emit_stderr(&self, emit: bool) {
        self.0.emit_stderr.store(emit, Ordering::Relaxed);
    }

    pub fn record(&self, entry: ScheduleLogEntry) {
        if !self.is_enabled() {
            return;
        }
        if self.0.emit_stderr.load(Ordering::Relaxed) {
            eprintln!("{entry}");
        }
        self.0
            .entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(entry);
    }

    pub fn entries(&self) -> Vec<ScheduleLogEntry> {
        self.0
            .entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn clear(&self) {
        self.0
            .entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    pub fn format_all(&self) -> String {
        let entries = self.entries();
        let mut out = String::new();
        for e in &entries {
            out.push_str(&e.to_string());
            out.push('\n');
        }
        out
    }
}

#[derive(Default, Debug)]
pub struct DemoScheduler {
    next_order: u64,
    queue: BTreeSet<ScheduledEvent>,
    reasons: BTreeMap<u64, String>,
    log: Option<ScheduleLog>,
}

impl DemoScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn attach_log(&mut self, log: ScheduleLog) {
        self.log = Some(log);
    }

    fn log_enabled(&self) -> bool {
        self.log.as_ref().is_some_and(ScheduleLog::is_enabled)
    }

    pub fn schedule(&mut self, time_ns: u64, source: EventSource) -> u64 {
        self.schedule_with_reason(time_ns, source, source.default_reason())
    }

    pub fn schedule_with_reason(
        &mut self,
        time_ns: u64,
        source: EventSource,
        reason: impl Into<String>,
    ) -> u64 {
        self.schedule_at_with_reason(0, time_ns, source, reason)
    }

    pub fn schedule_at_with_reason(
        &mut self,
        at_ns: u64,
        time_ns: u64,
        source: EventSource,
        reason: impl Into<String>,
    ) -> u64 {
        let order = self.next_order;
        self.next_order = self.next_order.wrapping_add(1);
        self.queue.insert(ScheduledEvent {
            time_ns,
            order,
            source,
        });
        if let Some(log) = &self.log
            && log.is_enabled()
        {
            let r = reason.into();
            self.reasons.insert(order, r.clone());
            log.record(ScheduleLogEntry::Scheduled {
                at_ns,
                due_ns: time_ns,
                order,
                source,
                reason: r,
            });
        }
        order
    }

    /// Replaces any existing scheduled event for `source` with `time_ns`.
    pub fn replace_source(&mut self, time_ns: u64, source: EventSource) -> u64 {
        self.replace_source_with_reason(time_ns, source, source.default_reason())
    }

    pub fn replace_source_with_reason(
        &mut self,
        time_ns: u64,
        source: EventSource,
        reason: impl Into<String>,
    ) -> u64 {
        self.cancel_source_with_reason(source, "replaced by newer schedule");
        self.schedule_with_reason(time_ns, source, reason)
    }

    pub fn cancel(&mut self, order: u64) {
        self.cancel_with_reason(order, "cancelled");
    }

    pub fn cancel_with_reason(&mut self, order: u64, reason: impl Into<String>) {
        let mut removed = Vec::new();
        self.queue.retain(|e| {
            if e.order == order {
                removed.push(*e);
                false
            } else {
                true
            }
        });
        let stored = self.reasons.remove(&order);
        if let Some(log) = &self.log
            && log.is_enabled()
            && !removed.is_empty()
        {
            let r = reason.into();
            let detail = match stored {
                Some(prev) => format!("{r} ({prev})"),
                None => r,
            };
            for e in removed {
                log.record(ScheduleLogEntry::Cancelled {
                    at_ns: 0,
                    due_ns: e.time_ns,
                    order: e.order,
                    source: e.source,
                    reason: detail.clone(),
                });
            }
        }
    }

    pub fn cancel_source(&mut self, source: EventSource) {
        self.cancel_source_with_reason(source, "cancelled by source");
    }

    pub fn cancel_source_with_reason(&mut self, source: EventSource, reason: impl Into<String>) {
        let mut removed = Vec::new();
        self.queue.retain(|e| {
            if e.source == source {
                removed.push(*e);
                false
            } else {
                true
            }
        });
        if self.log_enabled() && !removed.is_empty() {
            let r = reason.into();
            if let Some(log) = &self.log {
                for e in removed {
                    let stored = self.reasons.remove(&e.order);
                    let detail = match stored {
                        Some(prev) => format!("{r} ({prev})"),
                        None => r.clone(),
                    };
                    log.record(ScheduleLogEntry::Cancelled {
                        at_ns: 0,
                        due_ns: e.time_ns,
                        order: e.order,
                        source: e.source,
                        reason: detail,
                    });
                }
            }
        } else {
            for e in removed {
                self.reasons.remove(&e.order);
            }
        }
    }

    pub fn next_event(&self) -> Option<ScheduledEvent> {
        self.queue.iter().next().copied()
    }

    pub fn next_time_ns(&self) -> Option<u64> {
        self.queue.iter().next().map(|e| e.time_ns)
    }

    /// Pops the earliest event whose `time_ns <= now_ns`.
    pub fn pop_due(&mut self, now_ns: u64) -> Option<ScheduledEvent> {
        let Some(&first) = self.queue.iter().next() else {
            if let Some(log) = &self.log
                && log.is_enabled()
            {
                log.record(ScheduleLogEntry::Empty {
                    at_ns: now_ns,
                    reason: "pop_due called on empty scheduler".to_string(),
                });
            }
            return None;
        };
        if first.time_ns <= now_ns {
            self.queue.remove(&first);
            let stored = self.reasons.remove(&first.order);
            if let Some(log) = &self.log
                && log.is_enabled()
            {
                log.record(ScheduleLogEntry::Popped {
                    at_ns: now_ns,
                    due_ns: first.time_ns,
                    order: first.order,
                    source: first.source,
                    reason: stored.unwrap_or_else(|| first.source.default_reason().to_string()),
                });
            }
            Some(first)
        } else {
            None
        }
    }

    /// Pops the earliest event regardless of time (for idle skip / step).
    pub fn pop_next(&mut self) -> Option<ScheduledEvent> {
        let Some(&first) = self.queue.iter().next() else {
            if let Some(log) = &self.log
                && log.is_enabled()
            {
                log.record(ScheduleLogEntry::Empty {
                    at_ns: 0,
                    reason: "pop_next called on empty scheduler".to_string(),
                });
            }
            return None;
        };
        self.queue.remove(&first);
        let stored = self.reasons.remove(&first.order);
        if let Some(log) = &self.log
            && log.is_enabled()
        {
            log.record(ScheduleLogEntry::Popped {
                at_ns: first.time_ns,
                due_ns: first.time_ns,
                order: first.order,
                source: first.source,
                reason: stored.unwrap_or_else(|| first.source.default_reason().to_string()),
            });
        }
        Some(first)
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn clear(&mut self) {
        if self.log_enabled() {
            let drained: Vec<_> = self.queue.iter().copied().collect();
            self.queue.clear();
            if let Some(log) = &self.log {
                for e in drained {
                    let stored = self.reasons.remove(&e.order);
                    let detail = match stored {
                        Some(prev) => format!("scheduler cleared ({prev})"),
                        None => "scheduler cleared".to_string(),
                    };
                    log.record(ScheduleLogEntry::Cancelled {
                        at_ns: 0,
                        due_ns: e.time_ns,
                        order: e.order,
                        source: e.source,
                        reason: detail,
                    });
                }
            }
        } else {
            self.queue.clear();
            self.reasons.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_by_time_then_insertion_order() {
        let mut s = DemoScheduler::new();
        s.schedule(200, EventSource::WorkerTimer(WorkerTimerKind::Link));
        s.schedule(100, EventSource::Simulator);
        s.schedule(100, EventSource::WorkerTimer(WorkerTimerKind::Poll));
        s.schedule(100, EventSource::Harness);

        assert_eq!(s.pop_due(100).unwrap().source, EventSource::Simulator);
        assert_eq!(
            s.pop_due(100).unwrap().source,
            EventSource::WorkerTimer(WorkerTimerKind::Poll)
        );
        assert_eq!(s.pop_due(100).unwrap().source, EventSource::Harness);
        assert!(s.pop_due(100).is_none());
        assert_eq!(
            s.pop_due(200).unwrap().source,
            EventSource::WorkerTimer(WorkerTimerKind::Link)
        );
    }

    #[test]
    fn replace_source_updates_deadline() {
        let mut s = DemoScheduler::new();
        s.replace_source(500, EventSource::WorkerTimer(WorkerTimerKind::Poll));
        s.replace_source(250, EventSource::WorkerTimer(WorkerTimerKind::Poll));
        assert_eq!(s.next_time_ns(), Some(250));
        let e = s.pop_next().unwrap();
        assert_eq!(e.time_ns, 250);
        assert!(s.is_empty());
    }

    #[test]
    fn scheduling_log_is_off_by_default_and_records_lifecycle_when_enabled() {
        let log = ScheduleLog::new();
        log.set_emit_stderr(false);
        assert!(!log.is_enabled());

        let mut s = DemoScheduler::new();
        s.attach_log(log.clone());
        s.schedule_with_reason(100, EventSource::Simulator, "off-by-default");
        assert!(log.entries().is_empty());

        log.set_enabled(true);
        let order = s.schedule_with_reason(200, EventSource::Harness, "script step");
        s.cancel_with_reason(order, "skipped by jump");
        let _ = s.pop_due(100);
        let _ = s.pop_due(200); // empty now

        let entries = log.entries();
        assert!(matches!(
            &entries[0],
            ScheduleLogEntry::Scheduled { due_ns: 200, reason, .. } if reason == "script step"
        ));
        assert!(matches!(
            &entries[1],
            ScheduleLogEntry::Cancelled { due_ns: 200, reason, .. } if reason.contains("skipped by jump")
        ));
        assert!(matches!(
            &entries[2],
            ScheduleLogEntry::Popped { due_ns: 100, .. }
        ));
        assert!(matches!(
            &entries[3],
            ScheduleLogEntry::Empty { at_ns: 200, .. }
        ));
    }
}
