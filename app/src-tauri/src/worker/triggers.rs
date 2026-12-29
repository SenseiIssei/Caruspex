//! Trigger primitives: lifecycle events of the connection and the session.
//!
//! The worker raises a small event at each lifecycle point that already
//! reports to the interface (connected, closed, recording, live measurement,
//! foreground). Raising only appends to a queue; nothing runs inline, so the
//! polling tick is not held up. TripEnded is derived from these events, and
//! registered actions run on a background thread outside the tick.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use caruspex_record::active_recording;

/// Where a connection comes from. Demo and replay runs are marked so that an
/// action can keep them apart from a real vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Vehicle,
    Demo,
    Replay,
}

impl Source {
    /// The source of a connection route ("demo", "replay", or a real link).
    pub(crate) fn of_route(kind: &str) -> Self {
        match kind {
            "demo" => Source::Demo,
            "replay" => Source::Replay,
            _ => Source::Vehicle,
        }
    }
}

/// What happened at a lifecycle point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    AppStart,
    /// A connection is up. `again`: a lost connection came back by itself.
    Connected {
        again: bool,
    },
    ClosedByUser,
    QuietCarClose,
    /// The link was lost. `reconnect_planned`: the worker will try to get it back.
    LostLink {
        reconnect_planned: bool,
    },
    PanicRecovery,
    RecordingStart,
    RecordingStop,
    LiveStart,
    LiveStop,
    Foreground {
        on: bool,
    },
}

impl Kind {
    #[cfg(test)]
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Kind::AppStart => "appStart",
            Kind::Connected { .. } => "connected",
            Kind::ClosedByUser => "closedByUser",
            Kind::QuietCarClose => "quietCarClose",
            Kind::LostLink { .. } => "lostLink",
            Kind::PanicRecovery => "panicRecovery",
            Kind::RecordingStart => "recordingStart",
            Kind::RecordingStop => "recordingStop",
            Kind::LiveStart => "liveStart",
            Kind::LiveStop => "liveStop",
            Kind::Foreground { .. } => "foreground",
        }
    }
}

/// One raised event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub(crate) seq: u64,
    /// The id of the car in the garage. Empty while it is not known, which is
    /// usual right after connecting, before the VIN is read.
    pub(crate) car: String,
    pub(crate) source: Source,
    pub(crate) kind: Kind,
    /// Milliseconds since the worker started.
    pub(crate) at_ms: u64,
}

/// The queue of raised events, and the last state of the points that can
/// report the same state twice, so that each change is raised once.
#[derive(Debug, Default)]
pub(crate) struct Triggers {
    queue: VecDeque<Event>,
    seq: u64,
    recording: bool,
    /// Every event raised, for the tests.
    #[cfg(test)]
    history: Vec<Event>,
    live: bool,
    foreground: Option<bool>,
    connected: bool,
}

impl Triggers {
    /// Appends an event and returns it.
    pub(crate) fn raise(&mut self, kind: Kind, car: &str, source: Source, at_ms: u64) -> Event {
        self.seq += 1;
        match kind {
            Kind::Connected { .. } => self.connected = true,
            Kind::ClosedByUser
            | Kind::QuietCarClose
            | Kind::LostLink { .. }
            | Kind::PanicRecovery => self.connected = false,
            Kind::RecordingStart => self.recording = true,
            Kind::RecordingStop => self.recording = false,
            Kind::LiveStart => self.live = true,
            Kind::LiveStop => self.live = false,
            Kind::Foreground { on } => self.foreground = Some(on),
            Kind::AppStart => {}
        }
        let event = Event {
            seq: self.seq,
            car: car.to_string(),
            source,
            kind,
            at_ms,
        };
        self.queue.push_back(event.clone());
        #[cfg(test)]
        self.history.push(event.clone());
        event
    }

    /// Recording started or stopped: raised only when the state changes.
    pub(crate) fn recording_changed(
        &mut self,
        active: bool,
        car: &str,
        source: Source,
        at_ms: u64,
    ) -> Option<Event> {
        if active == self.recording {
            return None;
        }
        let kind = if active {
            Kind::RecordingStart
        } else {
            Kind::RecordingStop
        };
        Some(self.raise(kind, car, source, at_ms))
    }

    /// Live measurement started or stopped: raised only when the state changes.
    pub(crate) fn live_changed(
        &mut self,
        running: bool,
        car: &str,
        source: Source,
        at_ms: u64,
    ) -> Option<Event> {
        if running == self.live {
            return None;
        }
        let kind = if running {
            Kind::LiveStart
        } else {
            Kind::LiveStop
        };
        Some(self.raise(kind, car, source, at_ms))
    }

    /// Foreground changed: raised only when the state changes.
    pub(crate) fn foreground_changed(
        &mut self,
        on: bool,
        car: &str,
        source: Source,
        at_ms: u64,
    ) -> Option<Event> {
        if self.foreground == Some(on) {
            return None;
        }
        Some(self.raise(Kind::Foreground { on }, car, source, at_ms))
    }

    /// A close is raised only while a connection is up, so a second "closed"
    /// for the same connection does not raise it again.
    pub(crate) fn close(
        &mut self,
        kind: Kind,
        car: &str,
        source: Source,
        at_ms: u64,
    ) -> Option<Event> {
        if !self.connected {
            return None;
        }
        Some(self.raise(kind, car, source, at_ms))
    }

    #[cfg(test)]
    pub(crate) fn is_connected(&self) -> bool {
        self.connected
    }

    fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Takes every queued event, oldest first.
    pub(crate) fn drain(&mut self) -> Vec<Event> {
        self.queue.drain(..).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_queued_in_order_with_sequence_numbers() {
        let mut t = Triggers::default();
        t.raise(Kind::AppStart, "", Source::Vehicle, 0);
        t.raise(Kind::Connected { again: false }, "VIN1", Source::Vehicle, 5);
        let events = t.drain();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].seq, 1);
        assert_eq!(events[1].seq, 2);
        assert_eq!(events[1].car, "VIN1");
        assert_eq!(events[1].kind, Kind::Connected { again: false });
    }

    #[test]
    fn recording_live_and_foreground_raise_once_per_change() {
        let mut t = Triggers::default();
        assert!(t.recording_changed(true, "c", Source::Vehicle, 1).is_some());
        assert!(t.recording_changed(true, "c", Source::Vehicle, 2).is_none());
        assert!(
            t.recording_changed(false, "c", Source::Vehicle, 3)
                .is_some()
        );
        assert!(
            t.recording_changed(false, "c", Source::Vehicle, 4)
                .is_none()
        );
        assert!(t.live_changed(true, "c", Source::Vehicle, 5).is_some());
        assert!(t.live_changed(true, "c", Source::Vehicle, 6).is_none());
        assert!(t.live_changed(false, "c", Source::Vehicle, 7).is_some());
        assert!(
            t.foreground_changed(false, "c", Source::Vehicle, 8)
                .is_some()
        );
        assert!(
            t.foreground_changed(false, "c", Source::Vehicle, 9)
                .is_none()
        );
        assert!(
            t.foreground_changed(true, "c", Source::Vehicle, 10)
                .is_some()
        );
        let names: Vec<&str> = t.drain().iter().map(|e| e.kind.name()).collect();
        assert_eq!(
            names,
            [
                "recordingStart",
                "recordingStop",
                "liveStart",
                "liveStop",
                "foreground",
                "foreground"
            ]
        );
    }

    #[test]
    fn a_close_is_raised_once_per_connection() {
        let mut t = Triggers::default();
        assert!(
            t.close(Kind::ClosedByUser, "c", Source::Vehicle, 1)
                .is_none()
        );
        t.raise(Kind::Connected { again: false }, "c", Source::Vehicle, 2);
        assert!(
            t.close(Kind::QuietCarClose, "c", Source::Vehicle, 3)
                .is_some()
        );
        assert!(
            t.close(Kind::ClosedByUser, "c", Source::Vehicle, 4)
                .is_none()
        );
        assert!(!t.is_connected());
        let names: Vec<&str> = t.drain().iter().map(|e| e.kind.name()).collect();
        assert_eq!(names, ["connected", "quietCarClose"]);
    }

    #[test]
    fn demo_and_replay_routes_are_marked() {
        assert_eq!(Source::of_route("demo"), Source::Demo);
        assert_eq!(Source::of_route("replay"), Source::Replay);
        assert_eq!(Source::of_route("serial"), Source::Vehicle);
        assert_eq!(Source::of_route("ble"), Source::Vehicle);
    }
}

impl super::Worker {
    /// Milliseconds since the app started.
    pub(super) fn trigger_now() -> u64 {
        (super::app_seconds() * 1000.0) as u64
    }

    /// The car an event is about, by its id in the garage, under which the
    /// calibration keeps its curves, and where the connection comes from.
    pub(super) fn trigger_car(&self) -> (String, Source) {
        (self.own.car.clone(), Source::of_route(&self.route.kind))
    }

    /// Raises a lifecycle event. Only appends to the queue.
    pub(super) fn raise_trigger(&mut self, kind: Kind) {
        let (car, source) = self.trigger_car();
        self.triggers.raise(kind, &car, source, Self::trigger_now());
    }

    /// Raises the end of a connection, once per connection.
    pub(super) fn raise_close(&mut self, kind: Kind) {
        let (car, source) = self.trigger_car();
        self.triggers.close(kind, &car, source, Self::trigger_now());
    }

    /// Recording and live measurement can start or stop on many paths (a
    /// job, a lost link, a scan that ends the measurement). Checked after
    /// each job and timer round, and raised only when the state changed.
    pub(super) fn sync_triggers(&mut self) {
        let recording = active_recording(&self.elm).is_some();
        let live = self.poll_timer.active;
        if recording == self.triggers.recording && live == self.triggers.live {
            return;
        }
        let (car, source) = self.trigger_car();
        let now = Self::trigger_now();
        self.triggers
            .recording_changed(recording, &car, source, now);
        self.triggers.live_changed(live, &car, source, now);
    }

    #[cfg(test)]
    pub(super) fn raised_triggers(&mut self) -> Vec<Event> {
        self.sync_triggers();
        std::mem::take(&mut self.triggers.history)
    }

    #[cfg(test)]
    pub(super) fn ended_trips(&mut self) -> Vec<TripEnded> {
        self.derive_trips();
        std::mem::take(&mut self.ended_for_test)
    }
}

#[cfg(test)]
mod worker_tests {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};

    use super::super::tests::Collect;
    use super::super::{Job, Worker};
    use super::*;
    use crate::settings::AppSettings;

    fn names(events: &[Event]) -> Vec<&'static str> {
        events.iter().map(|e| e.kind.name()).collect()
    }

    fn demo() -> Worker {
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings::default());
        worker.handle(Job::OpenDemo);
        worker
    }

    #[test]
    fn connecting_the_demo_raises_connected_once_and_marks_it_demo() {
        let mut worker = demo();
        let events = worker.raised_triggers();
        assert_eq!(names(&events), ["connected"], "{events:?}");
        assert_eq!(events[0].source, Source::Demo);
        assert_eq!(events[0].kind, Kind::Connected { again: false });
        // Nothing changed since: no second event.
        assert!(worker.raised_triggers().is_empty());
    }

    #[test]
    fn a_close_by_hand_raises_closed_by_user_once() {
        let mut worker = demo();
        worker.raised_triggers();
        worker.handle(Job::Close);
        worker.handle(Job::Close);
        assert_eq!(names(&worker.raised_triggers()), ["closedByUser"]);
    }

    #[test]
    fn live_measurement_and_recording_raise_start_and_stop_once() {
        let mut worker = demo();
        worker.raised_triggers();
        worker.handle(Job::StartLive(vec![0x0C, 0x0D]));
        worker.handle(Job::StartLive(vec![0x0C]));
        assert_eq!(names(&worker.raised_triggers()), ["liveStart"]);
        let path = std::env::temp_dir().join(format!(
            "caruspex-triggers-recording-{}.jsonl",
            std::process::id()
        ));
        worker.handle(Job::StartRecording(path.to_string_lossy().into_owned()));
        worker.handle(Job::StartRecording(path.to_string_lossy().into_owned()));
        assert_eq!(names(&worker.raised_triggers()), ["recordingStart"]);
        worker.handle(Job::StopRecording);
        worker.handle(Job::StopLive);
        worker.handle(Job::StopLive);
        let mut got = names(&worker.raised_triggers());
        got.sort();
        assert_eq!(got, ["liveStop", "recordingStop"]);
        std::fs::remove_file(&path).expect("recording file");
    }

    #[test]
    fn foreground_changes_raise_once_per_change() {
        let mut worker = demo();
        worker.raised_triggers();
        worker.handle(Job::SetForeground(false));
        worker.handle(Job::SetForeground(false));
        worker.handle(Job::SetForeground(true));
        let events = worker.raised_triggers();
        assert_eq!(
            events.iter().map(|e| e.kind.clone()).collect::<Vec<_>>(),
            [
                Kind::Foreground { on: false },
                Kind::Foreground { on: true }
            ]
        );
    }

    #[test]
    fn a_lost_link_says_whether_a_reconnect_is_planned() {
        let mut worker = demo();
        worker.raised_triggers();
        worker.lose_link("gone");
        let events = worker.raised_triggers();
        assert_eq!(names(&events), ["lostLink"], "{events:?}");
        assert!(matches!(events[0].kind, Kind::LostLink { .. }));
    }

    #[test]
    fn a_quiet_car_close_is_told_apart_from_a_close_by_hand() {
        let mut worker = demo();
        worker.raised_triggers();
        worker.car_quiet.quiet_started =
            Some(Instant::now() - worker.quiet_times.stop_after - Duration::from_secs(1));
        assert!(worker.stop_quiet_car());
        assert_eq!(names(&worker.raised_triggers()), ["quietCarClose"]);
    }

    #[test]
    fn a_panic_raises_panic_recovery_once() {
        let mut worker = demo();
        worker.raised_triggers();
        assert!(!worker.guarded(|_| panic!("test panic")));
        assert_eq!(names(&worker.raised_triggers()), ["panicRecovery"]);
        assert!(!worker.guarded(|_| panic!("test panic")));
        assert!(worker.raised_triggers().is_empty());
    }
}

/// Default grace time after a lost link that will be retried: 180 s.
pub(crate) const DEFAULT_GRACE_MS: u64 = 180_000;

/// A derived TripEnded event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TripEnded {
    pub(crate) car: String,
    pub(crate) trip: u64,
    pub(crate) source: Source,
    /// Why the trip ended: the lifecycle event that ended it, or "graceExpired".
    pub(crate) reason: &'static str,
    pub(crate) at_ms: u64,
}

#[derive(Clone, Debug)]
struct Trip {
    /// Empty until the car is known.
    car: String,
    source: Source,
    trip: u64,
    /// When the trip was paused by a lost link with a planned reconnect.
    paused_at: Option<u64>,
}

/// Derives trips from the lifecycle events.
#[derive(Debug)]
pub(crate) struct Trips {
    grace_ms: u64,
    current: Option<Trip>,
    next_trip: u64,
    ended: Vec<TripEnded>,
}

impl Default for Trips {
    fn default() -> Self {
        Self {
            grace_ms: DEFAULT_GRACE_MS,
            current: None,
            next_trip: 1,
            ended: Vec::new(),
        }
    }
}

impl Trips {
    pub(crate) fn set_grace_ms(&mut self, ms: u64) {
        self.grace_ms = ms;
    }

    #[cfg(test)]
    pub(crate) fn grace_ms(&self) -> u64 {
        self.grace_ms
    }

    fn start(&mut self, car: &str, source: Source) {
        self.current = Some(Trip {
            car: car.to_string(),
            source,
            trip: self.next_trip,
            paused_at: None,
        });
        self.next_trip += 1;
    }

    fn end(&mut self, reason: &'static str, at_ms: u64) {
        if let Some(trip) = self.current.take() {
            self.ended.push(TripEnded {
                car: trip.car,
                trip: trip.trip,
                source: trip.source,
                reason,
                at_ms,
            });
        }
    }

    /// Whether the running trip has yet to hear that this is its car.
    fn needs_car(&self, car: &str) -> bool {
        !car.is_empty()
            && self
                .current
                .as_ref()
                .is_some_and(|t| t.paused_at.is_none() && t.car != car)
    }

    /// The car of the connection is known now. It rarely is when the trip
    /// starts: the VIN is read after connecting, and the interface names the
    /// car after that. A trip that ran under another car ends here.
    pub(crate) fn car_known(&mut self, car: &str, at_ms: u64) {
        if !self.needs_car(car) {
            return;
        }
        let Some(trip) = self.current.as_mut() else {
            return;
        };
        if trip.car.is_empty() {
            trip.car = car.to_string();
            return;
        }
        let source = trip.source;
        self.end("otherCar", at_ms);
        self.start(car, source);
    }

    /// Ends a paused trip whose grace time ran out before `at_ms`.
    fn expire(&mut self, at_ms: u64) {
        let expired = self
            .current
            .as_ref()
            .and_then(|t| t.paused_at)
            .is_some_and(|paused| at_ms.saturating_sub(paused) >= self.grace_ms);
        if expired {
            let paused = self
                .current
                .as_ref()
                .and_then(|t| t.paused_at)
                .unwrap_or(at_ms);
            self.end("graceExpired", paused + self.grace_ms);
        }
    }

    /// Feeds one lifecycle event.
    pub(crate) fn on_event(&mut self, event: &Event) {
        self.expire(event.at_ms);
        match &event.kind {
            Kind::Connected { .. } => {
                let same = self.current.as_ref().is_some_and(|t| {
                    // Not known yet counts as the same car: `car_known` ends
                    // the trip if it turns out to be another one.
                    t.paused_at.is_some()
                        && (t.car == event.car || t.car.is_empty() || event.car.is_empty())
                        && t.source == event.source
                });
                if same {
                    if let Some(trip) = self.current.as_mut() {
                        trip.paused_at = None;
                    }
                } else {
                    // Another car, or a new connection while a trip runs: the
                    // trip that was open ends, and a new one starts.
                    self.end("connected", event.at_ms);
                    self.start(&event.car, event.source);
                }
            }
            Kind::LostLink {
                reconnect_planned: true,
            } => {
                if let Some(trip) = self.current.as_mut()
                    && trip.paused_at.is_none()
                {
                    trip.paused_at = Some(event.at_ms);
                }
            }
            Kind::LostLink {
                reconnect_planned: false,
            } => self.end("lostLink", event.at_ms),
            Kind::ClosedByUser => self.end("closedByUser", event.at_ms),
            Kind::QuietCarClose => self.end("quietCarClose", event.at_ms),
            Kind::PanicRecovery => self.end("panicRecovery", event.at_ms),
            _ => {}
        }
    }

    /// Time passed: ends a paused trip whose grace time is over.
    pub(crate) fn on_time(&mut self, at_ms: u64) {
        self.expire(at_ms);
    }

    /// Milliseconds until the paused trip's grace time ends, if one is paused.
    pub(crate) fn grace_left_ms(&self, at_ms: u64) -> Option<u64> {
        let paused = self.current.as_ref()?.paused_at?;
        Some((paused + self.grace_ms).saturating_sub(at_ms))
    }

    fn has_ended(&self) -> bool {
        !self.ended.is_empty()
    }

    pub(crate) fn take_ended(&mut self) -> Vec<TripEnded> {
        std::mem::take(&mut self.ended)
    }
}

impl super::Worker {
    /// Hands the queued lifecycle events to the trip derivation, and the
    /// trips that ended to the actions. Runs after every job and timer round,
    /// so it ends at once when nothing happened.
    pub(super) fn derive_trips(&mut self) {
        if self.triggers.is_empty()
            && !self.trips.has_ended()
            && !self.trips.needs_car(&self.own.car)
        {
            return;
        }
        let mut start = false;
        for event in self.triggers.drain() {
            // What the last run did not get to.
            start |= event.kind == Kind::AppStart;
            self.trips.on_event(&event);
        }
        self.trips.car_known(&self.own.car, Self::trigger_now());
        let ended = self.trips.take_ended();
        #[cfg(test)]
        self.ended_for_test.extend(ended.iter().cloned());
        if self.runner.queue(&ended) || start {
            self.runner.start();
        }
    }

    /// Closing the app ends the trip as well. Its work is only noted down:
    /// the next start does it, so that closing does not wait for it.
    pub(super) fn end_trip_at_exit(&mut self) {
        for event in self.triggers.drain() {
            self.trips.on_event(&event);
        }
        self.trips.end("appClosed", Self::trigger_now());
        let ended = self.trips.take_ended();
        self.runner.queue(&ended);
    }

    /// When the grace time of a paused trip ends, for the deadline loop.
    pub(super) fn trip_grace_deadline(&self) -> Option<Instant> {
        let left = self.trips.grace_left_ms(Self::trigger_now())?;
        Some(Instant::now() + Duration::from_millis(left))
    }
}

#[cfg(test)]
mod trip_tests {
    use super::super::tests::Collect;
    use super::super::{Job, Worker};
    use super::*;
    use crate::settings::AppSettings;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    fn ev(kind: Kind, car: &str, at_ms: u64) -> Event {
        Event {
            seq: 0,
            car: car.into(),
            source: Source::Vehicle,
            kind,
            at_ms,
        }
    }

    fn reasons(ended: &[TripEnded]) -> Vec<&'static str> {
        ended.iter().map(|e| e.reason).collect()
    }

    #[test]
    fn grace_defaults_to_180_seconds_and_is_configurable() {
        let mut trips = Trips::default();
        assert_eq!(trips.grace_ms(), 180_000);
        trips.set_grace_ms(5_000);
        assert_eq!(trips.grace_ms(), 5_000);
    }

    #[test]
    fn drop_and_reconnect_of_the_same_car_continues_the_trip() {
        let mut trips = Trips::default();
        trips.on_event(&ev(Kind::Connected { again: false }, "van", 0));
        trips.on_event(&ev(
            Kind::LostLink {
                reconnect_planned: true,
            },
            "van",
            1_000,
        ));
        assert!(trips.take_ended().is_empty());
        trips.on_event(&ev(Kind::Connected { again: true }, "van", 60_000));
        trips.on_time(1_000 + 180_000);
        assert!(trips.take_ended().is_empty());
        trips.on_event(&ev(Kind::ClosedByUser, "van", 200_000));
        let ended = trips.take_ended();
        assert_eq!(reasons(&ended), ["closedByUser"]);
        assert_eq!(ended[0].trip, 1);
    }

    #[test]
    fn drop_and_give_up_ends_the_trip_when_the_grace_time_runs_out() {
        let mut trips = Trips::default();
        trips.on_event(&ev(Kind::Connected { again: false }, "van", 0));
        trips.on_event(&ev(
            Kind::LostLink {
                reconnect_planned: true,
            },
            "van",
            1_000,
        ));
        trips.on_time(1_000 + 179_999);
        assert!(trips.take_ended().is_empty());
        trips.on_time(1_000 + 180_000);
        let ended = trips.take_ended();
        assert_eq!(reasons(&ended), ["graceExpired"]);
        assert_eq!(ended[0].at_ms, 181_000);
        // A later reconnect starts a new trip instead of continuing.
        trips.on_event(&ev(Kind::Connected { again: true }, "van", 200_000));
        trips.on_event(&ev(Kind::ClosedByUser, "van", 210_000));
        let ended = trips.take_ended();
        assert_eq!(ended[0].trip, 2);
    }

    #[test]
    fn a_lost_link_without_a_planned_reconnect_ends_the_trip_at_once() {
        let mut trips = Trips::default();
        trips.on_event(&ev(Kind::Connected { again: false }, "van", 0));
        trips.on_event(&ev(
            Kind::LostLink {
                reconnect_planned: false,
            },
            "van",
            10,
        ));
        assert_eq!(reasons(&trips.take_ended()), ["lostLink"]);
    }

    #[test]
    fn user_close_quiet_car_close_and_panic_end_the_trip() {
        for (kind, reason) in [
            (Kind::ClosedByUser, "closedByUser"),
            (Kind::QuietCarClose, "quietCarClose"),
            (Kind::PanicRecovery, "panicRecovery"),
        ] {
            let mut trips = Trips::default();
            trips.on_event(&ev(Kind::Connected { again: false }, "van", 0));
            trips.on_event(&ev(kind, "van", 5));
            let ended = trips.take_ended();
            assert_eq!(reasons(&ended), [reason]);
            assert_eq!((ended[0].car.as_str(), ended[0].trip), ("van", 1));
        }
    }

    #[test]
    fn another_car_reconnecting_ends_the_paused_trip() {
        let mut trips = Trips::default();
        trips.on_event(&ev(Kind::Connected { again: false }, "van", 0));
        trips.on_event(&ev(
            Kind::LostLink {
                reconnect_planned: true,
            },
            "van",
            1_000,
        ));
        trips.on_event(&ev(Kind::Connected { again: false }, "acura", 2_000));
        let ended = trips.take_ended();
        assert_eq!(reasons(&ended), ["connected"]);
        assert_eq!(ended[0].car, "van");
        trips.on_event(&ev(Kind::ClosedByUser, "acura", 3_000));
        let ended = trips.take_ended();
        assert_eq!(ended[0].car, "acura");
        assert_eq!(ended[0].trip, 2);
    }

    #[test]
    fn a_trip_takes_its_car_as_soon_as_it_is_known() {
        let mut trips = Trips::default();
        trips.on_event(&ev(Kind::Connected { again: false }, "", 0));
        trips.car_known("", 1);
        trips.car_known("van", 2);
        trips.car_known("van", 3);
        assert!(trips.take_ended().is_empty());
        // The link is lost and comes back; the car is named again later.
        trips.on_event(&ev(
            Kind::LostLink {
                reconnect_planned: true,
            },
            "van",
            1_000,
        ));
        trips.on_event(&ev(Kind::Connected { again: true }, "", 2_000));
        trips.car_known("van", 2_500);
        assert!(trips.take_ended().is_empty());
        trips.on_event(&ev(Kind::ClosedByUser, "van", 3_000));
        let ended = trips.take_ended();
        assert_eq!(reasons(&ended), ["closedByUser"]);
        assert_eq!((ended[0].car.as_str(), ended[0].trip), ("van", 1));
    }

    #[test]
    fn a_trip_that_turns_out_to_be_another_car_is_split() {
        let mut trips = Trips::default();
        trips.on_event(&ev(Kind::Connected { again: false }, "van", 0));
        trips.on_event(&ev(
            Kind::LostLink {
                reconnect_planned: true,
            },
            "van",
            1_000,
        ));
        trips.on_event(&ev(Kind::Connected { again: false }, "", 2_000));
        trips.car_known("acura", 2_500);
        trips.on_event(&ev(Kind::ClosedByUser, "acura", 3_000));
        let ended = trips.take_ended();
        assert_eq!(reasons(&ended), ["otherCar", "closedByUser"]);
        assert_eq!(ended[0].car, "van");
        assert_eq!(ended[1].car, "acura");
    }

    fn demo() -> Worker {
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings::default());
        worker.handle(Job::OpenDemo);
        worker
    }

    #[test]
    fn the_worker_ends_the_trip_on_a_close_by_hand_and_on_a_quiet_car_close() {
        let mut worker = demo();
        assert!(worker.ended_trips().is_empty());
        worker.handle(Job::Close);
        let ended = worker.ended_trips();
        assert_eq!(reasons(&ended), ["closedByUser"]);
        assert_eq!(ended[0].source, Source::Demo);

        let mut worker = demo();
        worker.car_quiet.quiet_started = Some(
            std::time::Instant::now()
                - worker.quiet_times.stop_after
                - std::time::Duration::from_secs(1),
        );
        assert!(worker.stop_quiet_car());
        assert_eq!(reasons(&worker.ended_trips()), ["quietCarClose"]);
    }

    #[test]
    fn the_worker_pauses_the_trip_on_a_lost_link_with_a_planned_reconnect() {
        let mut worker = demo();
        worker.lose_link("gone");
        let ended = worker.ended_trips();
        // Whether this demo loss plans a reconnect decides pause or end.
        let raised = worker.raised_triggers();
        let planned = raised.iter().find_map(|e| match e.kind {
            Kind::LostLink { reconnect_planned } => Some(reconnect_planned),
            _ => None,
        });
        match planned {
            Some(true) => {
                assert!(ended.is_empty(), "{ended:?}");
                assert!(worker.trip_grace_deadline().is_some());
            }
            Some(false) => assert_eq!(reasons(&ended), ["lostLink"]),
            None => panic!("no lost link event: {raised:?}"),
        }
    }
}

/// An action registered in code that follows a trip. It gets the calibration
/// folder next to `garage.json`.
#[derive(Debug)]
pub(crate) struct RegisteredAction {
    pub(crate) name: &'static str,
    /// Whether there is anything to do after this trip. Asked once, when the
    /// trip ends; for a car without such work nothing is written.
    pub(crate) wanted: fn(&TripEnded, &Path) -> bool,
    /// Does it for this car, on a background thread, never in the polling
    /// tick. After an error it is tried again at the next trip or start.
    pub(crate) run: fn(&str, &Path) -> Result<(), String>,
}

static REGISTERED: [RegisteredAction; 1] = [RegisteredAction {
    name: "calibration_fit",
    wanted: crate::calibration::fit_store::wants_fit,
    run: crate::calibration::fit_store::on_trip_ended,
}];

/// Work that is still to be done for a car.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct PendingItem {
    id: u64,
    action: String,
    car: String,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct PendingFile {
    pending: Vec<PendingItem>,
}

fn pending_path(folder: &Path) -> PathBuf {
    folder.join("triggers-pending.json")
}

/// What the last run left. A damaged file is kept as a copy, as the garage
/// does it, and the list starts empty: the next trip asks for the work again.
/// An error means the file is there and must not be written over.
fn read_pending(path: &Path) -> Result<Vec<PendingItem>, String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    match serde_json::from_slice::<PendingFile>(&bytes) {
        Ok(file) => Ok(file.pending),
        Err(_) => {
            crate::garage::keep_damaged(path).map_err(|e| e.to_string())?;
            Ok(Vec::new())
        }
    }
}

fn save_pending(folder: &Path, pending: &[PendingItem]) {
    let path = pending_path(folder);
    let file = PendingFile {
        pending: pending.to_vec(),
    };
    let saved = serde_json::to_vec_pretty(&file)
        .map_err(|e| e.to_string())
        .and_then(|text| crate::settings::write_atomically(&path, &text));
    if let Err(error) = saved {
        eprintln!("{}: {error}", path.display());
    }
}

/// What the worker and the background thread share. The file is only read
/// once and written when the list changes.
#[derive(Debug, Default)]
struct Work {
    /// None until the file was read.
    pending: Option<Vec<PendingItem>>,
    /// A thread is at it.
    running: bool,
}

impl Work {
    fn pending(&mut self, folder: &Path) -> Option<&mut Vec<PendingItem>> {
        if self.pending.is_none() {
            match read_pending(&pending_path(folder)) {
                Ok(pending) => self.pending = Some(pending),
                Err(error) => eprintln!("{}: {error}", pending_path(folder).display()),
            }
        }
        self.pending.as_mut()
    }
}

fn lock(work: &Mutex<Work>) -> MutexGuard<'_, Work> {
    work.lock().unwrap_or_else(|e| e.into_inner())
}

/// Notes down what is to be done after a trip and does it on a background
/// thread.
#[derive(Debug)]
pub(crate) struct Runner {
    folder: Option<PathBuf>,
    actions: &'static [RegisteredAction],
    work: Arc<Mutex<Work>>,
}

impl Default for Runner {
    fn default() -> Self {
        Self {
            folder: None,
            actions: &REGISTERED,
            work: Arc::default(),
        }
    }
}

impl Runner {
    /// `folder` is the calibration folder next to `garage.json`.
    pub(crate) fn keep_in(&mut self, folder: Option<PathBuf>) {
        self.folder = folder;
    }

    /// Notes down the work after these trips. True when there is any.
    fn queue(&self, ended: &[TripEnded]) -> bool {
        let Some(folder) = self.folder.as_deref() else {
            return false;
        };
        let new: Vec<(&str, &str)> = ended
            .iter()
            .flat_map(|trip| self.actions.iter().map(move |action| (trip, action)))
            .filter(|(trip, action)| (action.wanted)(trip, folder))
            .map(|(trip, action)| (action.name, trip.car.as_str()))
            .collect();
        if new.is_empty() {
            return false;
        }
        let mut work = lock(&self.work);
        let Some(pending) = work.pending(folder) else {
            return false;
        };
        for (action, car) in new {
            // Once per car is enough, it takes in all trips until now. The
            // number is a new one, so that a thread that is still busy with
            // the older one does not take this one off the list.
            let id = pending.iter().map(|p| p.id).max().unwrap_or(0) + 1;
            pending.retain(|p| p.action != action || p.car != car);
            pending.push(PendingItem {
                id,
                action: action.to_string(),
                car: car.to_string(),
            });
        }
        save_pending(folder, pending);
        true
    }

    /// Starts on what is noted down, unless a thread is at it already: that
    /// one also takes what was added since.
    fn start(&self) {
        let Some(folder) = self.folder.clone() else {
            return;
        };
        {
            let mut work = lock(&self.work);
            if work.running || work.pending(&folder).is_none_or(|p| p.is_empty()) {
                return;
            }
            work.running = true;
        }
        let actions = self.actions;
        let work = self.work.clone();
        let started = std::thread::Builder::new()
            .name("caruspex-trip-end".into())
            .spawn(move || run_pending(&folder, actions, &work));
        if started.is_err() {
            lock(&self.work).running = false;
        }
    }
}

/// Does everything on the list once. What fails stays on it.
fn run_pending(folder: &Path, actions: &[RegisteredAction], work: &Mutex<Work>) {
    let mut tried = Vec::new();
    loop {
        let next = {
            let mut work = lock(work);
            let next = work
                .pending
                .iter()
                .flatten()
                .find(|item| !tried.contains(&item.id))
                .cloned();
            // Under the same lock as `start`, so nothing is left waiting.
            work.running = next.is_some();
            next
        };
        let Some(item) = next else { return };
        tried.push(item.id);
        let done = match actions.iter().find(|a| a.name == item.action) {
            Some(action) => std::panic::catch_unwind(|| (action.run)(&item.car, folder))
                .unwrap_or_else(|_| Err("it panicked".into())),
            // Not registered in this version: kept for a version that has it.
            None => Err("not known in this version".into()),
        };
        if let Err(error) = done {
            eprintln!("{} after a trip failed: {error}", item.action);
            continue;
        }
        if let Some(pending) = lock(work).pending.as_mut() {
            pending.retain(|p| p.id != item.id);
            save_pending(folder, pending);
        }
    }
}

#[cfg(test)]
mod runner_tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::super::tests::Collect;
    use super::super::{Job, OwnValues, Worker};
    use super::*;
    use crate::calibration::store::{
        CurveConfig, Observation, ObservationKind, SensorRef, append_observations, curve_dir,
        save_curve,
    };
    use crate::garage::{self, damaged_copy};
    use crate::settings::AppSettings;

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("caruspex-triggers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        dir
    }

    fn count_run(car: &str, folder: &Path) -> Result<(), String> {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join("ran.txt"))
            .and_then(|mut f| writeln!(f, "{car}"))
            .map_err(|e| e.to_string())
    }

    fn runs(dir: &Path) -> Vec<String> {
        std::fs::read_to_string(dir.join("ran.txt"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    static COUNT: [RegisteredAction; 1] = [RegisteredAction {
        name: "count",
        wanted: |trip, _| trip.car != "no-work",
        run: count_run,
    }];

    static FAILING: [RegisteredAction; 1] = [RegisteredAction {
        name: "count",
        wanted: |_, _| true,
        run: |_, _| Err("test failure".into()),
    }];

    fn trip(car: &str) -> TripEnded {
        TripEnded {
            car: car.into(),
            trip: 1,
            source: Source::Vehicle,
            reason: "closedByUser",
            at_ms: 1,
        }
    }

    fn runner(dir: &Path, actions: &'static [RegisteredAction]) -> Runner {
        Runner {
            folder: Some(dir.to_path_buf()),
            actions,
            work: Arc::default(),
        }
    }

    fn run(r: &Runner) {
        run_pending(r.folder.as_deref().expect("folder"), r.actions, &r.work);
    }

    fn stored(dir: &Path) -> Vec<PendingItem> {
        read_pending(&pending_path(dir)).expect("pending file")
    }

    fn wait_for(what: &str, done: impl Fn() -> bool) {
        let until = Instant::now() + Duration::from_secs(20);
        while !done() {
            assert!(Instant::now() < until, "{what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn work_is_done_once_and_leaves_the_list() {
        let dir = folder("once");
        let r = runner(&dir, &COUNT);
        assert!(r.queue(&[trip("van")]));
        assert_eq!(stored(&dir).len(), 1);
        run(&r);
        run(&r);
        assert_eq!(runs(&dir), ["van"]);
        assert!(stored(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_trip_without_work_writes_no_file() {
        let dir = folder("no-work");
        let r = runner(&dir, &COUNT);
        assert!(!r.queue(&[trip("no-work")]));
        assert!(!pending_path(&dir).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_was_left_is_done_at_the_next_start() {
        let dir = folder("resume");
        // The app stopped before the action ran.
        runner(&dir, &COUNT).queue(&[trip("van")]);
        let next = runner(&dir, &COUNT);
        next.start();
        wait_for("the work of the last run", || stored(&dir).is_empty());
        assert_eq!(runs(&dir), ["van"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn many_trips_of_a_car_are_one_piece_of_work() {
        let dir = folder("many");
        let r = runner(&dir, &FAILING);
        for _ in 0..50 {
            r.queue(&[trip("van"), trip("acura")]);
        }
        let left = stored(&dir);
        assert_eq!(left.len(), 2);
        // A trip that ends while the thread works on the car is not lost.
        let busy = left[0].id;
        r.queue(&[trip(&left[0].car)]);
        assert!(stored(&dir).iter().all(|p| p.id != busy));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_fails_stays_on_the_list_and_holds_up_nothing_else() {
        fn only_van(car: &str, folder: &Path) -> Result<(), String> {
            match car {
                "van" => count_run(car, folder),
                "panics" => panic!("test panic"),
                _ => Err("test failure".into()),
            }
        }
        static ONLY_VAN: [RegisteredAction; 1] = [RegisteredAction {
            name: "count",
            wanted: |_, _| true,
            run: only_van,
        }];
        let dir = folder("failed");
        let r = runner(&dir, &ONLY_VAN);
        r.queue(&[trip("acura"), trip("panics"), trip("van")]);
        run(&r);
        assert_eq!(runs(&dir), ["van"]);
        let left: Vec<String> = stored(&dir).into_iter().map(|p| p.car).collect();
        assert_eq!(left, ["acura", "panics"]);
        // An action this version does not have stays as well.
        run(&runner(&dir, &[]));
        assert_eq!(stored(&dir).len(), 2);
        let next = runner(&dir, &COUNT);
        next.start();
        wait_for("the rest", || stored(&dir).is_empty());
        assert_eq!(runs(&dir), ["van", "acura", "panics"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_file_is_kept_as_a_copy_and_the_work_goes_on() {
        let dir = folder("damaged");
        let path = pending_path(&dir);
        std::fs::write(&path, "{ not json").expect("write");
        let r = runner(&dir, &COUNT);
        assert!(r.queue(&[trip("van")]));
        assert_eq!(
            std::fs::read_to_string(damaged_copy(&path)).expect("copy"),
            "{ not json"
        );
        run(&r);
        assert_eq!(runs(&dir), ["van"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_not_written_over() {
        let dir = folder("unreadable");
        // A folder in its place cannot be read as a file on any system.
        std::fs::create_dir(pending_path(&dir)).expect("folder");
        let r = runner(&dir, &COUNT);
        assert!(!r.queue(&[trip("van")]));
        r.start();
        assert!(pending_path(&dir).is_dir());
        assert!(runs(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A worker whose connection counts as a real car. The demo stands in
    /// for the adapter; its own trip ends here and leaves no work.
    fn connected(data: &Path) -> Worker {
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink, Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings::default());
        worker.keep_calibration_next_to(Some(super::super::writes::folder(
            &data.join("garage.json"),
        )));
        worker.handle(Job::OpenDemo);
        worker.route.kind = "serial".into();
        worker.raise_trigger(Kind::Connected { again: false });
        worker.derive_trips();
        worker.ended_for_test.clear();
        worker
    }

    fn name_car(worker: &mut Worker, car: &str) {
        worker.handle(Job::SetOwnValues(OwnValues {
            car: car.into(),
            ..OwnValues::default()
        }));
    }

    /// A garage with one car and a curve with two reference points.
    fn garage_with_curve(data: &Path, fit: bool) -> (PathBuf, String) {
        let path = data.join("garage.json");
        let (cars, _) = garage::parse(r#"{"cars":[{"id":"VAN1","name":"Van"}]}"#);
        garage::save(&path, &cars).expect("garage");
        let car = cars[0].id.clone();
        let base = crate::calibration::store::folder(&path);
        let config = CurveConfig {
            name: "fuel_level".into(),
            x: SensorRef {
                request: "012F".into(),
                name: "Fuel".into(),
                unit: "%".into(),
                ..SensorRef::default()
            },
            output_unit: "%".into(),
            monotonic: "increasing".into(),
            fit,
            ..CurveConfig::default()
        };
        save_curve(&base, &car, config).expect("curve");
        let anchor = |id: &str, x: f64, y_obs: f64| Observation {
            id: id.into(),
            excluded: false,
            kind: ObservationKind::Anchor {
                x,
                y_obs,
                sigma: 1.0,
                x_unit: "%".into(),
                y_unit: "%".into(),
            },
        };
        append_observations(
            &base,
            &car,
            "fuel_level",
            &[anchor("a", 10.0, 5.0), anchor("b", 90.0, 85.0)],
        )
        .expect("observations");
        (base, car)
    }

    #[test]
    fn the_curve_is_calculated_when_the_trip_of_the_worker_ends() {
        let dir = folder("worker-fit");
        let (base, car) = garage_with_curve(&dir, true);
        let proposal = curve_dir(&base, &car, "fuel_level").join("proposal.json");

        let mut worker = connected(&dir);
        // The car is named only after connecting, as in the app.
        name_car(&mut worker, &car);
        assert!(!proposal.exists());
        worker.handle(Job::Close);
        let ended = worker.ended_trips();
        assert_eq!(ended.len(), 1, "{ended:?}");
        assert_eq!(
            (ended[0].car.as_str(), ended[0].source),
            (car.as_str(), Source::Vehicle)
        );
        wait_for("the curve after the trip", || proposal.exists());
        wait_for("the work leaves the list", || stored(&base).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_trip_ended_by_closing_the_app_is_calculated_at_the_next_start() {
        let dir = folder("worker-exit");
        let (base, car) = garage_with_curve(&dir, true);
        let proposal = curve_dir(&base, &car, "fuel_level").join("proposal.json");

        let mut worker = connected(&dir);
        name_car(&mut worker, &car);
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(Job::Shutdown).expect("send");
        worker.run(rx);
        assert_eq!(stored(&base).len(), 1);
        assert!(!proposal.exists());

        let sink = Arc::new(Collect::default());
        let mut next = Worker::new(sink, Arc::new(AtomicBool::new(false)));
        next.keep_calibration_next_to(Some(super::super::writes::folder(&dir.join("garage.json"))));
        next.raise_trigger(Kind::AppStart);
        next.derive_trips();
        wait_for("the curve of the last run", || proposal.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_car_without_an_automatic_curve_and_the_demo_leave_no_file() {
        let dir = folder("worker-quiet");
        let (base, car) = garage_with_curve(&dir, false);
        let mut worker = connected(&dir);
        name_car(&mut worker, &car);
        worker.handle(Job::Close);
        assert_eq!(worker.ended_trips().len(), 1);
        assert!(!pending_path(&base).exists());

        let (base, car) = garage_with_curve(&dir, true);
        worker.handle(Job::OpenDemo);
        name_car(&mut worker, &car);
        worker.handle(Job::Close);
        assert_eq!(worker.ended_trips()[0].source, Source::Demo);
        assert!(!pending_path(&base).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn work_that_fails_is_not_tried_again_with_every_round() {
        static TRIES: AtomicUsize = AtomicUsize::new(0);
        static COUNT_TRIES: [RegisteredAction; 1] = [RegisteredAction {
            name: "count",
            wanted: |_, _| true,
            run: |_, _| {
                TRIES.fetch_add(1, Ordering::SeqCst);
                Err("test failure".into())
            },
        }];
        let dir = folder("worker-fails");
        let (_, car) = garage_with_curve(&dir, false);
        let mut worker = connected(&dir);
        worker.runner.actions = &COUNT_TRIES;
        name_car(&mut worker, &car);
        worker.handle(Job::Close);
        wait_for("the first try", || !lock(&worker.runner.work).running);
        for _ in 0..100 {
            worker.sync_triggers();
            worker.derive_trips();
        }
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(TRIES.load(Ordering::SeqCst), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
