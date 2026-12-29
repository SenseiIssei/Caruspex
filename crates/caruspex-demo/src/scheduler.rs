//! Deterministic event scheduler for `--demo-clock` runs.
//!
//! Orders events by `(time_ns, order)` so ties are always broken in a fixed
//! sequence.

use std::collections::BTreeSet;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScheduledEvent {
    pub time_ns: u64,
    pub order: u64,
    pub source: EventSource,
}

#[derive(Default, Debug)]
pub struct DemoScheduler {
    next_order: u64,
    queue: BTreeSet<ScheduledEvent>,
}

impl DemoScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn schedule(&mut self, time_ns: u64, source: EventSource) -> u64 {
        let order = self.next_order;
        self.next_order = self.next_order.wrapping_add(1);
        self.queue.insert(ScheduledEvent {
            time_ns,
            order,
            source,
        });
        order
    }

    /// Replaces any existing scheduled event for `source` with `time_ns`.
    pub fn replace_source(&mut self, time_ns: u64, source: EventSource) -> u64 {
        self.cancel_source(source);
        self.schedule(time_ns, source)
    }

    pub fn cancel(&mut self, order: u64) {
        self.queue.retain(|e| e.order != order);
    }

    pub fn cancel_source(&mut self, source: EventSource) {
        self.queue.retain(|e| e.source != source);
    }

    pub fn next_event(&self) -> Option<ScheduledEvent> {
        self.queue.iter().next().copied()
    }

    pub fn next_time_ns(&self) -> Option<u64> {
        self.queue.iter().next().map(|e| e.time_ns)
    }

    /// Pops the earliest event whose `time_ns <= now_ns`.
    pub fn pop_due(&mut self, now_ns: u64) -> Option<ScheduledEvent> {
        let first = *self.queue.iter().next()?;
        if first.time_ns <= now_ns {
            self.queue.remove(&first);
            Some(first)
        } else {
            None
        }
    }

    /// Pops the earliest event regardless of time (for idle skip / step).
    pub fn pop_next(&mut self) -> Option<ScheduledEvent> {
        let first = *self.queue.iter().next()?;
        self.queue.remove(&first);
        Some(first)
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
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
}
