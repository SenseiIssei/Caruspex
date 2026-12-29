//! Trigger primitives: lifecycle events of the connection and the session.
//!
//! The worker raises a small event at each lifecycle point that already
//! reports to the interface (connected, closed, recording, live measurement,
//! foreground). Raising only appends to a queue; nothing runs inline, so the
//! polling tick is not held up. TripEnded is derived from these events, and
//! registered actions run on a background thread outside the tick.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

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

    pub(crate) fn name(self) -> &'static str {
        match self {
            Source::Vehicle => "vehicle",
            Source::Demo => "demo",
            Source::Replay => "replay",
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
    /// The car: the car named for the vehicle's stored values (the id of the
    /// car in the garage), else the VIN that was read. Empty when neither is
    /// known, which is usual right after connecting, before the VIN is read.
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
        assert_eq!(Source::Demo.name(), "demo");
    }
}

impl super::Worker {
    /// Milliseconds since the app started.
    pub(super) fn trigger_now() -> u64 {
        (super::app_seconds() * 1000.0) as u64
    }

    /// The car an event is about: the car named for its stored values, else
    /// the VIN that was read (as the lookup tables are resolved), and where
    /// the connection comes from.
    pub(super) fn trigger_car(&self) -> (String, Source) {
        let car = if !self.own.car.is_empty() {
            self.own.car.clone()
        } else {
            self.car_vin.clone()
        };
        (car, Source::of_route(&self.route.kind))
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
        let path = std::path::Path::new("/home/dlang/git/caruspex/.build-tmp")
            .join(format!("triggers-recording-{}.jsonl", std::process::id()));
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

impl TripEnded {
    /// The key (car, trip, kind) an action records when it completed.
    pub(crate) fn key(&self) -> String {
        format!(
            "{}|{}|tripEnded|{}",
            self.source.name(),
            self.car,
            self.trip
        )
    }
}

#[derive(Clone, Debug)]
struct Trip {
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

    /// Continues the trip numbers after those of earlier runs, so that a key
    /// (car, trip, kind) of this run is not one an earlier run completed.
    pub(crate) fn continue_numbering(&mut self, next: u64) {
        self.next_trip = self.next_trip.max(next);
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

    /// Ends a paused trip whose grace time ran out before \`at_ms\`.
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
                    t.paused_at.is_some() && t.car == event.car && t.source == event.source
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

    pub(crate) fn take_ended(&mut self) -> Vec<TripEnded> {
        std::mem::take(&mut self.ended)
    }
}

impl super::Worker {
    /// Hands the queued lifecycle events to the trip derivation.
    pub(super) fn derive_trips(&mut self) {
        if let Some(next) = self.runner.next_trip() {
            self.trips.continue_numbering(next);
        }
        for event in self.triggers.drain() {
            if event.kind == Kind::AppStart {
                self.resume_trigger_actions();
            }
            self.trips.on_event(&event);
        }
        let ended = self.trips.take_ended();
        #[cfg(test)]
        self.ended_for_test.extend(ended.iter().cloned());
        for trip in &ended {
            self.runner.note_trip(trip.trip);
        }
        self.runner.queue(&ended, registered_actions());
        self.start_trigger_actions();
    }

    /// App start: unfinished trip actions from the last run are run again.
    fn resume_trigger_actions(&mut self) {
        self.start_trigger_actions();
    }

    fn start_trigger_actions(&mut self) {
        let Some(folder) = self.runner.folder.clone() else {
            return;
        };
        let lock = self.runner.lock.clone();
        let running = self.runner.running.clone();
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let pending = match pending_for_change(&pending_path(&folder)) {
            Some(file) => file
                .pending
                .iter()
                .any(|item| !file.completed.contains(&item.key)),
            None => false,
        };
        if !pending || running.load(Ordering::SeqCst) {
            return;
        }
        running.store(true, Ordering::SeqCst);
        drop(_guard);
        let actions = self.runner.actions();
        std::thread::spawn(move || run_in_background(&folder, &lock, &running, actions));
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
            assert_eq!(ended[0].key(), "vehicle|van|tripEnded|1");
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

/// An action registered in code. It runs on a background thread, never in
/// the polling tick, and gets the folder where trigger state is kept.
pub(crate) type ActionFn = fn(&TripEnded, Option<&Path>) -> Result<(), String>;

#[derive(Debug)]
pub(crate) struct RegisteredAction {
    pub(crate) name: &'static str,
    pub(crate) run: ActionFn,
}

/// Actions registered in code. The calibration pass of a later change
/// registers here; until then no action is registered, so nothing is queued.
static REGISTERED: [RegisteredAction; 1] = [RegisteredAction {
    name: "calibration_fit",
    run: crate::calibration::fit_store::on_trip_ended,
}];

pub(crate) fn registered_actions() -> &'static [RegisteredAction] {
    &REGISTERED
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct PendingItem {
    key: String,
    action: String,
    car: String,
    trip: u64,
    source: String,
    reason: String,
    at_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct PendingFile {
    pending: Vec<PendingItem>,
    completed: Vec<String>,
    /// The trip number the next trip gets at least, over all runs.
    next_trip: u64,
}

/// The pending file, or why it cannot be used.
enum PendingRead {
    Read(PendingFile),
    /// Damaged: a copy is kept as triggers-pending.json.damaged, and the file
    /// is not written over, so that no completed key is lost and no action
    /// runs twice. The user moves the damaged file away to start over.
    Damaged,
    /// There, but not to be opened right now: nothing is written over it.
    Unreadable,
}

fn pending_path(folder: &Path) -> PathBuf {
    folder.join("triggers-pending.json")
}

/// Keeps a copy of a damaged file next to it, as the settings and the
/// garage do, and says so on the error output.
fn keep_damaged_file(path: &Path, error: &str) {
    match crate::garage::keep_damaged(path) {
        Ok(()) => eprintln!(
            "{}: {error}; a copy is kept at {}",
            path.display(),
            crate::garage::damaged_copy(path).display()
        ),
        Err(e) => eprintln!(
            "{}: {error}; the damaged file could not be copied: {e}",
            path.display()
        ),
    }
}

/// Writes \`text\` to a temporary file and renames it over \`path\`.
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_pending(path: &Path) -> PendingRead {
    match std::fs::read(path) {
        Ok(bytes) => match serde_json::from_slice::<PendingFile>(&bytes) {
            Ok(file) => PendingRead::Read(file),
            Err(error) => {
                keep_damaged_file(path, &error.to_string());
                PendingRead::Damaged
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            PendingRead::Read(PendingFile::default())
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            PendingRead::Unreadable
        }
    }
}

/// The pending file for a change. A missing file is empty. None: the file
/// is damaged or cannot be read, and must not be written over.
fn pending_for_change(path: &Path) -> Option<PendingFile> {
    match read_pending(path) {
        PendingRead::Read(file) => Some(file),
        PendingRead::Damaged | PendingRead::Unreadable => None,
    }
}

fn save_pending(path: &Path, file: &PendingFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(file).map_err(|e| e.to_string())?;
    write_atomic(path, &text)
}

fn source_named(name: &str) -> Source {
    match name {
        "demo" => Source::Demo,
        "replay" => Source::Replay,
        "vehicle" => Source::Vehicle,
        other => {
            eprintln!("trigger: unknown source {other:?}, taken as vehicle");
            Source::Vehicle
        }
    }
}

/// Runs pending actions one after another. Each finished key is recorded,
/// so a repeated event or a restart does not run it again. `lock` keeps the
/// worker from changing the file between a read and the write after it; it
/// is not held while an action runs.
/// Returns true when it stopped early: the file cannot be used, an action
/// failed or is not registered, or the result could not be recorded.
fn run_pending(folder: &Path, actions: &[RegisteredAction], lock: &Mutex<()>) -> bool {
    let path = pending_path(folder);
    loop {
        let item = {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let Some(mut file) = pending_for_change(&path) else {
                return true;
            };
            let next = file
                .pending
                .iter()
                .find(|item| !file.completed.contains(&item.key))
                .cloned();
            let Some(next) = next else {
                // Drop pending entries that were already completed.
                let before = file.pending.len();
                file.pending
                    .retain(|item| !file.completed.contains(&item.key));
                if file.pending.len() != before
                    && let Err(error) = save_pending(&path, &file)
                {
                    eprintln!("trigger: pending work not saved: {error}");
                    return true;
                }
                return false;
            };
            next
        };
        let ended = TripEnded {
            car: item.car.clone(),
            trip: item.trip,
            source: source_named(&item.source),
            reason: "pending",
            at_ms: item.at_ms,
        };
        let result = match actions.iter().find(|a| a.name == item.action) {
            Some(action) => (action.run)(&ended, Some(folder)),
            // Not registered in this version: kept for a version that has it.
            None => Err(format!("no action named {} is registered", item.action)),
        };
        if let Err(error) = result {
            // Leave it pending for the next start.
            eprintln!(
                "trigger: action {} for {} failed: {error}",
                item.action, item.key
            );
            return true;
        }
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut file) = pending_for_change(&path) else {
            return true;
        };
        if !file.completed.contains(&item.key) {
            file.completed.push(item.key.clone());
        }
        file.pending.retain(|p| p.key != item.key);
        if let Err(error) = save_pending(&path, &file) {
            eprintln!("trigger: completed action not recorded: {error}");
            return true;
        }
    }
}

/// The background thread: runs pending actions, and stops only when no
/// runnable work is left. It checks that under the lock the worker queues
/// and starts under, so work queued while it ends is not left waiting.
fn run_in_background(
    folder: &Path,
    lock: &Mutex<()>,
    running: &AtomicBool,
    actions: &[RegisteredAction],
) {
    loop {
        let failed = run_pending(folder, actions, lock);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        // After a failure or an action that is not registered, the work
        // stays pending for the next start; running it again now would spin.
        let more = !failed
            && pending_for_change(&pending_path(folder)).is_some_and(|file| {
                file.pending
                    .iter()
                    .any(|item| !file.completed.contains(&item.key))
            });
        if !more {
            running.store(false, Ordering::SeqCst);
            return;
        }
    }
}

/// Queues TripEnded actions and runs them on a background thread.
#[derive(Debug)]
pub(crate) struct Runner {
    folder: Option<PathBuf>,
    running: Arc<AtomicBool>,
    /// Held while the pending file is read and written.
    lock: Arc<Mutex<()>>,
}

impl Default for Runner {
    fn default() -> Self {
        Self {
            folder: None,
            running: Arc::new(AtomicBool::new(false)),
            lock: Arc::new(Mutex::new(())),
        }
    }
}

impl Runner {
    pub(crate) fn keep_in(&mut self, folder: Option<PathBuf>) {
        self.folder = folder;
    }

    fn actions(&self) -> &'static [RegisteredAction] {
        registered_actions()
    }

    /// The trip number the next trip gets at least, from the pending file.
    /// None without a folder or when the file cannot be used.
    fn next_trip(&self) -> Option<u64> {
        let folder = self.folder.as_deref()?;
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let file = pending_for_change(&pending_path(folder))?;
        let mut next = file.next_trip;
        for item in &file.pending {
            next = next.max(item.trip + 1);
        }
        Some(next)
    }

    /// Records that trip `trip` was used, even when no action runs for it,
    /// so that the next run numbers its trips after it.
    fn note_trip(&self, trip: u64) {
        let Some(folder) = self.folder.as_deref() else {
            return;
        };
        let path = pending_path(folder);
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut file) = pending_for_change(&path) else {
            eprintln!(
                "trigger: {} not changed, the trip number is not recorded",
                path.display()
            );
            return;
        };
        if file.next_trip > trip {
            return;
        }
        file.next_trip = trip + 1;
        if let Err(error) = save_pending(&path, &file) {
            eprintln!("trigger: trip number not saved: {error}");
        }
    }

    /// Queues the actions of ended trips, keyed (source, car, trip, kind, action).
    fn queue(&self, ended: &[TripEnded], actions: &[RegisteredAction]) {
        let Some(folder) = self.folder.as_deref() else {
            return;
        };
        if actions.is_empty() || ended.is_empty() {
            return;
        }
        let path = pending_path(folder);
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut file) = pending_for_change(&path) else {
            eprintln!(
                "trigger: {} not changed, the work is not queued",
                path.display()
            );
            return;
        };
        for trip in ended {
            file.next_trip = file.next_trip.max(trip.trip + 1);
            let number = trip.trip;
            for action in actions {
                let key = format!("{}|{}", trip.key(), action.name);
                if file.completed.contains(&key) || file.pending.iter().any(|p| p.key == key) {
                    continue;
                }
                file.pending.push(PendingItem {
                    key,
                    action: action.name.to_string(),
                    car: trip.car.clone(),
                    trip: number,
                    source: trip.source.name().to_string(),
                    reason: trip.reason.to_string(),
                    at_ms: trip.at_ms,
                });
            }
        }
        if let Err(error) = save_pending(&path, &file) {
            eprintln!("trigger: pending work not saved: {error}");
        }
    }
}

#[cfg(test)]
mod runner_tests {
    use super::*;

    fn saved_pending(path: &Path) -> PendingFile {
        match read_pending(path) {
            PendingRead::Read(file) => file,
            PendingRead::Damaged => panic!("{} is damaged", path.display()),
            PendingRead::Unreadable => panic!("{} cannot be read", path.display()),
        }
    }

    fn count_run(_ended: &TripEnded, folder: Option<&Path>) -> Result<(), String> {
        let folder = folder.expect("folder");
        let marker = folder.join("ran.txt");
        let mut text = match std::fs::read_to_string(&marker) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.to_string()),
        };
        text.push_str("ran\n");
        std::fs::write(&marker, text).map_err(|e| e.to_string())
    }

    fn runs(dir: &Path) -> usize {
        match std::fs::read_to_string(dir.join("ran.txt")) {
            Ok(text) => text.lines().count(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
            Err(e) => panic!("ran.txt: {e}"),
        }
    }

    fn trip(n: u64) -> TripEnded {
        TripEnded {
            car: "van".into(),
            trip: n,
            source: Source::Vehicle,
            reason: "closedByUser",
            at_ms: 1,
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir = PathBuf::from("/home/dlang/git/caruspex/.build-tmp")
            .join(format!("triggers-runner-{name}-{}", std::process::id()));
        if let Err(e) = std::fs::remove_dir_all(&dir)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            panic!("removing {}: {e}", dir.display());
        }
        std::fs::create_dir_all(&dir).expect("folder");
        dir
    }

    #[test]
    fn pending_work_runs_once_and_a_repeat_does_not_run_again() {
        let dir = folder("once");
        let actions = [RegisteredAction {
            name: "count",
            run: count_run,
        }];
        let mut runner = Runner::default();
        runner.keep_in(Some(dir.clone()));
        runner.queue(&[trip(1)], &actions);
        run_pending(&dir, &actions, &Mutex::new(()));
        assert_eq!(runs(&dir), 1);
        assert!(dir.join("ran.txt").exists());
        let saved = saved_pending(&dir.join("triggers-pending.json"));
        assert!(saved.pending.is_empty());
        assert_eq!(saved.completed, ["vehicle|van|tripEnded|1|count"]);

        runner.queue(&[trip(1)], &actions);
        run_pending(&dir, &actions, &Mutex::new(()));
        assert_eq!(runs(&dir), 1);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn unfinished_work_is_finished_when_the_app_starts_again() {
        let dir = folder("resume");
        let actions = [RegisteredAction {
            name: "count",
            run: count_run,
        }];
        let mut runner = Runner::default();
        runner.keep_in(Some(dir.clone()));
        runner.queue(&[trip(7)], &actions);
        // The app stopped before the action ran.
        let saved = saved_pending(&dir.join("triggers-pending.json"));
        assert_eq!(saved.pending.len(), 1);
        assert_eq!(runs(&dir), 0);
        run_pending(&dir, &actions, &Mutex::new(()));
        assert_eq!(runs(&dir), 1);
        let saved = saved_pending(&dir.join("triggers-pending.json"));
        assert!(saved.pending.is_empty());
        assert_eq!(saved.completed.len(), 1);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn results_are_written_by_temporary_file_and_rename() {
        let dir = folder("atomic");
        let path = dir.join("triggers-pending.json");
        save_pending(&path, &PendingFile::default()).expect("save");
        assert!(path.exists());
        assert!(!dir.join("triggers-pending.tmp").exists());
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;
    use crate::garage::damaged_copy;

    fn folder(name: &str) -> PathBuf {
        let dir = PathBuf::from("/home/dlang/git/caruspex/.build-tmp")
            .join(format!("triggers-review-{name}-{}", std::process::id()));
        if let Err(e) = std::fs::remove_dir_all(&dir)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            panic!("removing {}: {e}", dir.display());
        }
        std::fs::create_dir_all(&dir).expect("folder");
        dir
    }

    fn saved(dir: &Path) -> PendingFile {
        match read_pending(&pending_path(dir)) {
            PendingRead::Read(file) => file,
            PendingRead::Damaged => panic!("pending file damaged"),
            PendingRead::Unreadable => panic!("pending file unreadable"),
        }
    }

    fn count_run(_ended: &TripEnded, folder: Option<&Path>) -> Result<(), String> {
        let marker = folder.expect("folder").join("ran.txt");
        let mut text = match std::fs::read_to_string(&marker) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.to_string()),
        };
        text.push_str("ran\n");
        std::fs::write(&marker, text).map_err(|e| e.to_string())
    }

    fn failing_run(_ended: &TripEnded, _folder: Option<&Path>) -> Result<(), String> {
        Err("test failure".into())
    }

    fn runs(dir: &Path) -> usize {
        match std::fs::read_to_string(dir.join("ran.txt")) {
            Ok(text) => text.lines().count(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
            Err(e) => panic!("ran.txt: {e}"),
        }
    }

    static COUNT: [RegisteredAction; 1] = [RegisteredAction {
        name: "count",
        run: count_run,
    }];

    fn trip(n: u64) -> TripEnded {
        TripEnded {
            car: "van".into(),
            trip: n,
            source: Source::Vehicle,
            reason: "closedByUser",
            at_ms: 1,
        }
    }

    fn runner(dir: &Path) -> Runner {
        let mut runner = Runner::default();
        runner.keep_in(Some(dir.to_path_buf()));
        runner
    }

    #[test]
    fn a_damaged_pending_file_is_kept_and_not_written_over() {
        let dir = folder("damaged-pending");
        let path = pending_path(&dir);
        std::fs::write(&path, "{ not json").expect("write");
        runner(&dir).queue(&[trip(1)], &COUNT);
        assert_eq!(
            std::fs::read_to_string(&path).expect("pending"),
            "{ not json"
        );
        assert_eq!(
            std::fs::read_to_string(damaged_copy(&path)).expect("damaged copy"),
            "{ not json"
        );
        assert!(run_pending(&dir, &COUNT, &Mutex::new(())));
        assert_eq!(runs(&dir), 0);
        assert_eq!(
            std::fs::read_to_string(&path).expect("pending"),
            "{ not json"
        );
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
    #[test]
    fn a_pending_file_that_cannot_be_written_is_reported_and_nothing_runs() {
        use std::os::unix::fs::PermissionsExt;
        let dir = folder("unwritable");
        let r = runner(&dir);
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).expect("chmod");
        let probe = dir.join("probe");
        if std::fs::write(&probe, "x").is_ok() {
            // Running as root: permissions do not stop writing.
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("chmod");
            std::fs::remove_dir_all(&dir).expect("cleanup");
            return;
        }
        r.queue(&[trip(1)], &COUNT);
        assert!(!pending_path(&dir).exists());
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
    #[test]
    fn a_failed_action_and_an_unknown_action_stay_pending() {
        let dir = folder("failed");
        let r = runner(&dir);
        let failing = [RegisteredAction {
            name: "count",
            run: failing_run,
        }];
        r.queue(&[trip(1)], &failing);
        assert!(run_pending(&dir, &failing, &Mutex::new(())));
        assert_eq!(saved(&dir).pending.len(), 1);
        assert!(saved(&dir).completed.is_empty());
        // No action named count is registered now: still pending.
        assert!(run_pending(&dir, &[], &Mutex::new(())));
        assert_eq!(saved(&dir).pending.len(), 1);
        assert!(!run_pending(&dir, &COUNT, &Mutex::new(())));
        assert_eq!(runs(&dir), 1);
        assert!(saved(&dir).pending.is_empty());
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
    #[test]
    fn trip_numbers_continue_after_earlier_runs() {
        let dir = folder("numbering");
        let r = runner(&dir);
        r.queue(&[trip(1)], &COUNT);
        assert!(!run_pending(&dir, &COUNT, &Mutex::new(())));
        assert_eq!(saved(&dir).next_trip, 2);
        // A new run starts numbering after the trips of the earlier run.
        let mut trips = Trips::default();
        trips.continue_numbering(r.next_trip().expect("next trip"));
        let connected = Event {
            seq: 1,
            car: "van".into(),
            source: Source::Vehicle,
            kind: Kind::Connected { again: false },
            at_ms: 0,
        };
        trips.on_event(&connected);
        trips.on_event(&Event {
            kind: Kind::ClosedByUser,
            ..connected
        });
        let ended = trips.take_ended();
        assert_eq!(ended[0].trip, 2);
        r.queue(&ended, &COUNT);
        assert!(!run_pending(&dir, &COUNT, &Mutex::new(())));
        assert_eq!(runs(&dir), 2);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}
