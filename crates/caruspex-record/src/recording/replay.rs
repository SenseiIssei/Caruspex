//! Replay: a transport that answers each command with what was recorded.

use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use caruspex_i18n::l;
use caruspex_link::Transport;
use caruspex_link::timing::{now_ms, sleep_ms};

use super::{
    RecordedDirection, Recording, RecordingInfo, describe_recording, file_name_of, is_at_or_st,
    load_recording, normalize_command, protocol_digit, same_request,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReplayPacing {
    /// Every answer is there at once.
    #[default]
    Fast,
    /// Answers arrive with the recorded delays.
    RealTime,
}

/// The longest recorded wait for an answer that real-time pacing keeps.
/// Longer is a damaged time stamp (1e300, or infinity from 1e400), and the
/// wait in milliseconds would not fit the clock.
const MAX_ANSWER_DELAY_S: f64 = 60.0;

/// Virtual clock interface for `--demo-clock` recording playback.
pub trait ReplayClock: Send + Sync {
    fn now_ns(&self) -> u64;
    fn is_paused(&self) -> bool;
    /// Waits (or skips immediately in fast mode) until `target_ns` is reached.
    /// Returns `false` if cancelled (for example on disconnect).
    fn wait_until_ns(&self, target_ns: u64, cancel: &AtomicBool) -> bool;
    fn hold_computation(&self);
    fn finish_computation(&self);
}

fn recorded_t_to_ns(t: f64) -> u64 {
    if !t.is_finite() || t <= 0.0 {
        return 0;
    }
    let ns = (t * 1_000_000_000.0).round();
    if !ns.is_finite() || ns < 0.0 || ns >= 18_446_744_073_709_551_616.0 {
        u64::MAX
    } else {
        ns as u64
    }
}

struct Chunk {
    /// Seconds after the command, 0 to [`MAX_ANSWER_DELAY_S`] (legacy mode).
    offset: f64,
    data: Vec<u8>,
}

struct Exchange {
    /// Normalised.
    command: Vec<u8>,
    /// When the full answer becomes available (last chunk's `t_ns`, or command
    /// `t_ns` if the answer is empty).
    available_at_ns: u64,
    answer: Vec<Chunk>,
}

struct Pending {
    ready_at_ms: u64,
    data: Vec<u8>,
}

/// Plays a recording back in place of a real adapter. On every write it looks
/// for the next recorded command that matches (see [`normalize_command`]),
/// first from the current position a bounded number of steps forward, then
/// from the start of the recording. The second search is what lets a live
/// display poll longer than it did while recording: the recorded polls simply
/// repeat. A command that was never recorded gets the answer an ELM327 would
/// give to something it cannot serve: "?" for AT and ST commands and "NO
/// DATA" for requests. Three AT commands are answered the way any ELM327
/// would, since a recording started in a running session does not contain
/// them: ATZ, ATWS and ATI give the recorded adapter identification, and ATSP
/// / ATTP give "OK". If the recorded protocol is known, a request after an
/// unrecorded ATSP for a different protocol gets "UNABLE TO CONNECT", so
/// `Elm327::connect` steps on to the recorded protocol as it would on the car.
pub struct ReplayTransport {
    recording: Recording,
    display_name: String,
    pacing: ReplayPacing,
    open: bool,
    error: String,
    adapter_id: String,
    protocol_id: String,
    exchanges: Vec<Exchange>,
    position: usize,
    pending: VecDeque<Pending>,
    wrong_protocol: bool,
    matched: i32,
    unmatched: i32,
    wrapped: i32,
    duration_ns: u64,
    virtual_clock: Option<Arc<dyn ReplayClock>>,
    virtual_cancel: Arc<AtomicBool>,
    virtual_pending: VecDeque<(u64, Vec<u8>)>,
}

impl ReplayTransport {
    /// How far forward from the current position a command is looked for
    /// before the search starts over at the beginning.
    pub(crate) const SEARCH_WINDOW: usize = 64;

    fn empty(recording: Recording, display_name: String, pacing: ReplayPacing) -> Self {
        Self {
            recording,
            display_name,
            pacing,
            open: false,
            error: String::new(),
            adapter_id: String::new(),
            protocol_id: String::new(),
            exchanges: Vec::new(),
            position: 0,
            pending: VecDeque::new(),
            wrong_protocol: false,
            matched: 0,
            unmatched: 0,
            wrapped: 0,
            duration_ns: 0,
            virtual_clock: None,
            virtual_cancel: Arc::new(AtomicBool::new(false)),
            virtual_pending: VecDeque::new(),
        }
    }

    /// Loads the file; check `is_open()` and `error()` afterwards.
    pub fn new(path: &str, pacing: ReplayPacing) -> Self {
        let mut replay = Self::empty(Recording::default(), file_name_of(path), pacing);
        match load_recording(path) {
            Ok(recording) => {
                replay.recording = recording;
                replay.open = true;
                replay.build();
            }
            Err(error) => replay.error = error,
        }
        replay
    }

    /// Loads a recording driven by a shared `--demo-clock` virtual clock.
    pub fn with_virtual_clock(
        path: &str,
        clock: Arc<dyn ReplayClock>,
        cancel: Arc<AtomicBool>,
    ) -> Self {
        let mut replay = Self::new(path, ReplayPacing::Fast);
        replay.virtual_clock = Some(clock);
        replay.virtual_cancel = cancel;
        replay
    }

    /// Builds a recording transport from an in-memory `Recording` driven by a
    /// shared virtual clock (used by tests).
    pub fn from_recording_with_virtual_clock(
        recording: Recording,
        display_name: String,
        clock: Arc<dyn ReplayClock>,
        cancel: Arc<AtomicBool>,
    ) -> Self {
        let mut replay = Self::empty(recording, display_name, ReplayPacing::Fast);
        replay.open = true;
        replay.virtual_clock = Some(clock);
        replay.virtual_cancel = cancel;
        replay.build();
        replay
    }

    pub fn duration_ns(&self) -> u64 {
        self.duration_ns
    }

    /// 1-based pass number at the current virtual clock time (always 1 when
    /// duration is 0).
    pub fn pass(&self) -> u64 {
        let Some(vc) = &self.virtual_clock else {
            return (self.wrapped.max(0) as u64) + 1;
        };
        if self.duration_ns == 0 {
            return 1;
        }
        vc.now_ns() / self.duration_ns + 1
    }

    /// Earliest scheduled recorded answer strictly after `now_ns`. Returns
    /// `None` if the recording has zero duration or no recorded answers.
    pub fn next_event_after(&self, now_ns: u64) -> Option<u64> {
        if self.duration_ns == 0 || self.exchanges.is_empty() {
            return None;
        }
        let pass = now_ns / self.duration_ns;
        let pos = now_ns % self.duration_ns;
        let pass_start = pass.checked_mul(self.duration_ns)?;

        let mut in_pass: Option<u64> = None;
        let mut earliest_any: Option<u64> = None;
        for ex in &self.exchanges {
            if ex.answer.is_empty() {
                continue;
            }
            earliest_any = Some(match earliest_any {
                Some(cur) => cur.min(ex.available_at_ns),
                None => ex.available_at_ns,
            });
            if ex.available_at_ns > pos {
                in_pass = Some(match in_pass {
                    Some(cur) => cur.min(ex.available_at_ns),
                    None => ex.available_at_ns,
                });
            }
        }
        if let Some(t) = in_pass {
            return pass_start.checked_add(t);
        }
        let next_pass_start = (pass.checked_add(1)?).checked_mul(self.duration_ns)?;
        next_pass_start.checked_add(earliest_any?)
    }

    pub fn prepare_reconnect(&mut self) {
        self.virtual_pending.clear();
        self.pending.clear();
        self.wrong_protocol = false;
    }

    /// Plays a recording already in memory. `display_name` shows up in `name()`.
    pub fn from_recording(
        recording: Recording,
        display_name: impl Into<String>,
        pacing: ReplayPacing,
    ) -> Self {
        let mut replay = Self::empty(recording, display_name.into(), pacing);
        replay.open = true;
        replay.build();
        replay
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn error(&self) -> &str {
        &self.error
    }
    pub fn recording(&self) -> &Recording {
        &self.recording
    }
    pub fn info(&self) -> RecordingInfo {
        describe_recording(&self.recording)
    }
    /// The protocol order to hand to `Elm327::connect` for this recording:
    /// the recorded protocol if known, otherwise `fallback`.
    pub fn protocol_order(&self, fallback: &str) -> String {
        if self.protocol_id.is_empty() {
            fallback.to_string()
        } else {
            self.protocol_id.clone()
        }
    }

    /// Statistics, mainly for tests and the log.
    pub fn matched(&self) -> i32 {
        self.matched
    }
    pub fn unmatched(&self) -> i32 {
        self.unmatched
    }
    pub fn wrapped(&self) -> i32 {
        self.wrapped
    }

    fn build(&mut self) {
        self.exchanges.clear();
        self.duration_ns = 0;
        let mut sent_at = 0.0f64;
        for e in &self.recording.events {
            match e.direction {
                RecordedDirection::Tx => {
                    let t_ns = recorded_t_to_ns(e.t);
                    if t_ns > self.duration_ns {
                        self.duration_ns = t_ns;
                    }
                    self.exchanges.push(Exchange {
                        command: normalize_command(&e.data),
                        available_at_ns: t_ns,
                        answer: Vec::new(),
                    });
                    sent_at = e.t;
                }
                RecordedDirection::Rx => {
                    let t_ns = recorded_t_to_ns(e.t);
                    if t_ns > self.duration_ns {
                        self.duration_ns = t_ns;
                    }
                    // Whatever arrived before the first command (a greeting)
                    // has no command to belong to and is left out.
                    if let Some(last) = self.exchanges.last_mut() {
                        let offset = e.t - sent_at;
                        last.answer.push(Chunk {
                            offset: if offset.is_nan() {
                                0.0
                            } else {
                                offset.clamp(0.0, MAX_ANSWER_DELAY_S)
                            },
                            data: e.data.clone(),
                        });
                        if t_ns > last.available_at_ns || last.answer.len() == 1 {
                            last.available_at_ns = t_ns;
                        }
                    }
                }
                RecordedDirection::Note => {}
            }
        }
        let info = describe_recording(&self.recording);
        self.adapter_id = info.adapter;
        self.protocol_id = info.protocol_id;
        self.position = 0;
    }

    fn find(&mut self, command: &[u8]) -> Option<usize> {
        let count = self.exchanges.len();
        let window_end = count.min(self.position + Self::SEARCH_WINDOW);
        let fits = |recorded: &[u8]| same_request(recorded, command);
        // Forward from where the replay stands, a bounded distance.
        for i in self.position..window_end {
            if fits(&self.exchanges[i].command) {
                self.position = i + 1;
                return Some(i);
            }
        }
        // From the start: polls that run longer than the recording repeat.
        for i in 0..self.position.min(count) {
            if fits(&self.exchanges[i].command) {
                self.wrapped += 1;
                self.position = i + 1;
                return Some(i);
            }
        }
        // Last resort: further ahead than the window reaches.
        for i in window_end..count {
            if fits(&self.exchanges[i].command) {
                self.position = i + 1;
                return Some(i);
            }
        }
        None
    }

    fn fallback_answer(&self, command: &[u8]) -> Vec<u8> {
        let end: &[u8] = b"\r\r>";
        let with_end = |head: &[u8]| [head, end].concat();
        if command.is_empty() {
            return b">".to_vec();
        }
        if command == b"ATZ" || command == b"ATWS" {
            return if self.adapter_id.is_empty() {
                with_end(b"?")
            } else {
                [b"\r\r", self.adapter_id.as_bytes(), end].concat()
            };
        }
        if command == b"ATI" {
            return if self.adapter_id.is_empty() {
                with_end(b"?")
            } else {
                with_end(self.adapter_id.as_bytes())
            };
        }
        if protocol_digit(command) != 0 {
            return with_end(b"OK");
        }
        if is_at_or_st(command) {
            return with_end(b"?");
        }
        if self.wrong_protocol {
            return with_end(b"UNABLE TO CONNECT");
        }
        with_end(b"NO DATA")
    }
}

impl Transport for ReplayTransport {
    fn write(&mut self, data: &[u8]) -> bool {
        if !self.open {
            return false;
        }
        let command = normalize_command(data);
        if let Some(vc) = self.virtual_clock.clone() {
            vc.hold_computation();
            let now_ns = vc.now_ns();
            let refused = self.wrong_protocol && !command.is_empty() && !is_at_or_st(&command);
            let matching: Vec<usize> = if refused {
                Vec::new()
            } else {
                self.exchanges
                    .iter()
                    .enumerate()
                    .filter(|(_, ex)| same_request(&ex.command, &command))
                    .map(|(i, _)| i)
                    .collect()
            };

            let digit = protocol_digit(&command);
            if digit != 0 {
                self.wrong_protocol = matching.is_empty()
                    && !self.protocol_id.is_empty()
                    && digit != b'A'
                    && digit != b'0'
                    && self.protocol_id.as_bytes() != [digit];
            }

            if matching.is_empty() {
                self.unmatched += 1;
                let answer = self.fallback_answer(&command);
                self.virtual_pending.push_back((now_ns, answer));
                vc.finish_computation();
                return true;
            }

            self.matched += 1;
            let (chosen_idx, deliver_ns) = match now_ns.checked_div(self.duration_ns) {
                // Zero duration: all recorded answers are available from t = 0.
                None => (*matching.last().unwrap(), now_ns),
                Some(pass) => {
                    let pos = now_ns % self.duration_ns;
                    // Latest recorded answer whose time has been reached in this pass
                    // (ties keep file order, so >= picks the latest in file order).
                    let mut latest_in_pass: Option<(u64, usize)> = None;
                    for &idx in &matching {
                        let av = self.exchanges[idx].available_at_ns;
                        if av <= pos && latest_in_pass.is_none_or(|(best_t, _)| av >= best_t) {
                            latest_in_pass = Some((av, idx));
                        }
                    }
                    if let Some((_, idx)) = latest_in_pass {
                        (idx, now_ns)
                    } else if pass > 0 {
                        // New pass: until a command gets an answer in this pass, its
                        // latest available answer from the previous pass stays available.
                        let mut latest_prev: Option<(u64, usize)> = None;
                        for &idx in &matching {
                            let av = self.exchanges[idx].available_at_ns;
                            if latest_prev.is_none_or(|(best_t, _)| av >= best_t) {
                                latest_prev = Some((av, idx));
                            }
                        }
                        (latest_prev.unwrap().1, now_ns)
                    } else {
                        // Pass 0, before the first answer for this command: wait for
                        // the earliest recorded answer.
                        let mut first: Option<(u64, usize)> = None;
                        for &idx in &matching {
                            let av = self.exchanges[idx].available_at_ns;
                            if first.is_none_or(|(best_t, _)| av < best_t) {
                                first = Some((av, idx));
                            }
                        }
                        let (target_ns, idx) = first.unwrap();
                        (idx, target_ns)
                    }
                }
            };

            let mut combined = Vec::new();
            for chunk in &self.exchanges[chosen_idx].answer {
                combined.extend_from_slice(&chunk.data);
            }
            if !combined.is_empty() {
                self.virtual_pending.push_back((deliver_ns, combined));
            }
            vc.finish_computation();
            return true;
        }
        let now = now_ms();
        // While a wrong protocol is selected, requests do not reach any
        // recorded answer, so they do not move the position either.
        let refused = self.wrong_protocol && !command.is_empty() && !is_at_or_st(&command);
        let index = if refused { None } else { self.find(&command) };

        let digit = protocol_digit(&command);
        if digit != 0 {
            // Only an unrecorded protocol switch needs the bookkeeping: a
            // recorded one comes with its recorded consequences.
            self.wrong_protocol = index.is_none()
                && !self.protocol_id.is_empty()
                && digit != b'A'
                && digit != b'0'
                && self.protocol_id.as_bytes() != [digit];
        }

        let Some(index) = index else {
            self.unmatched += 1;
            let answer = self.fallback_answer(&command);
            self.pending.push_back(Pending {
                ready_at_ms: now,
                data: answer,
            });
            return true;
        };
        self.matched += 1;
        for chunk in &self.exchanges[index].answer {
            let delay = if self.pacing == ReplayPacing::RealTime {
                (chunk.offset * 1000.0) as u64
            } else {
                0
            };
            self.pending.push_back(Pending {
                ready_at_ms: now.saturating_add(delay),
                data: chunk.data.clone(),
            });
        }
        true
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if let Some(vc) = self.virtual_clock.clone() {
            let Some((ready_at_ns, data)) = self.virtual_pending.pop_front() else {
                return Vec::new();
            };
            if ready_at_ns > vc.now_ns() {
                // Driver read timeout does not end this wait; disconnecting
                // cancels via virtual_cancel.
                if !vc.wait_until_ns(ready_at_ns, &self.virtual_cancel) {
                    self.virtual_pending.clear();
                    return Vec::new();
                }
            }
            let mut result = data;
            let now = vc.now_ns();
            while self.virtual_pending.front().is_some_and(|(t, _)| *t <= now) {
                if let Some((_, more)) = self.virtual_pending.pop_front() {
                    result.extend_from_slice(&more);
                }
            }
            return result;
        }
        let deadline = now_ms() + timeout_ms;
        loop {
            let mut result = Vec::new();
            let now = now_ms();
            while self.pending.front().is_some_and(|p| p.ready_at_ms <= now) {
                if let Some(p) = self.pending.pop_front() {
                    result.extend(p.data);
                }
            }
            if !result.is_empty() {
                return result;
            }
            if now >= deadline {
                return Vec::new();
            }
            // Like a quiet serial port: wait until something is due or the
            // timeout is over.
            let mut wake = deadline;
            if let Some(p) = self.pending.front()
                && p.ready_at_ms < wake
            {
                wake = p.ready_at_ms;
            }
            sleep_ms(wake - now);
        }
    }

    fn flush_input(&mut self) {
        // Elm327 flushes right before every command; whatever is still queued
        // belongs to the previous one.
        self.pending.clear();
        self.virtual_pending.clear();
    }

    fn name(&self) -> String {
        format!("{}{}", l("Aufnahme: ", "Recording: "), self.display_name)
    }

    fn count_hint_allowed(&self) -> bool {
        false
    }

    /// As the recorded way: a car without OBD over ENET replays as one.
    fn reaches_units_without_obd(&self) -> bool {
        self.recording.network
    }
}

/// Shared handle to a `ReplayTransport` that survives disconnects in a
/// `--demo-clock` instance.
#[derive(Clone)]
pub struct SharedReplayTransport(Arc<Mutex<ReplayTransport>>);

impl SharedReplayTransport {
    pub fn new(transport: ReplayTransport) -> Self {
        Self(Arc::new(Mutex::new(transport)))
    }

    pub fn is_open(&self) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).is_open()
    }

    pub fn error(&self) -> String {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .error()
            .to_string()
    }

    pub fn info(&self) -> RecordingInfo {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).info()
    }

    pub fn protocol_order(&self, fallback: &str) -> String {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .protocol_order(fallback)
    }

    pub fn duration_ns(&self) -> u64 {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .duration_ns()
    }

    pub fn pass(&self) -> u64 {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).pass()
    }

    pub fn next_event_after(&self, now_ns: u64) -> Option<u64> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .next_event_after(now_ns)
    }

    pub fn prepare_reconnect(&self) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .prepare_reconnect();
    }
}

impl Transport for SharedReplayTransport {
    fn write(&mut self, data: &[u8]) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).write(data)
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        let wait_step = {
            let mut inner = self.0.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(vc) = inner.virtual_clock.clone() {
                let Some((ready_at_ns, data)) = inner.virtual_pending.pop_front() else {
                    return Vec::new();
                };
                let cancel = inner.virtual_cancel.clone();
                Some((vc, cancel, ready_at_ns, data))
            } else {
                return inner.read(timeout_ms);
            }
        };
        let (vc, cancel, ready_at_ns, mut result) = wait_step.unwrap();
        if ready_at_ns > vc.now_ns() && !vc.wait_until_ns(ready_at_ns, &cancel) {
            let mut inner = self.0.lock().unwrap_or_else(|e| e.into_inner());
            inner.virtual_pending.clear();
            return Vec::new();
        }
        let now = vc.now_ns();
        let mut inner = self.0.lock().unwrap_or_else(|e| e.into_inner());
        while inner
            .virtual_pending
            .front()
            .is_some_and(|(t, _)| *t <= now)
        {
            if let Some((_, more)) = inner.virtual_pending.pop_front() {
                result.extend_from_slice(&more);
            }
        }
        result
    }

    fn flush_input(&mut self) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .flush_input();
    }

    fn name(&self) -> String {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).name()
    }

    fn count_hint_allowed(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .count_hint_allowed()
    }

    fn reaches_units_without_obd(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .reaches_units_without_obd()
    }
}

#[cfg(test)]
mod virtual_clock_tests {
    use std::sync::atomic::Ordering;

    use super::*;
    use crate::recording::RecordedEvent;

    struct FakeClock {
        now: std::sync::atomic::AtomicU64,
        paused: AtomicBool,
    }

    impl FakeClock {
        fn new(ns: u64) -> Arc<Self> {
            Arc::new(Self {
                now: std::sync::atomic::AtomicU64::new(ns),
                paused: AtomicBool::new(false),
            })
        }
        fn set(&self, ns: u64) {
            self.now.store(ns, Ordering::SeqCst);
        }
    }

    impl ReplayClock for FakeClock {
        fn now_ns(&self) -> u64 {
            self.now.load(Ordering::SeqCst)
        }
        fn is_paused(&self) -> bool {
            self.paused.load(Ordering::SeqCst)
        }
        fn wait_until_ns(&self, target_ns: u64, cancel: &AtomicBool) -> bool {
            if cancel.load(Ordering::SeqCst) {
                return false;
            }
            self.now.store(target_ns, Ordering::SeqCst);
            true
        }
        fn hold_computation(&self) {}
        fn finish_computation(&self) {}
    }

    fn sample_recording() -> Recording {
        Recording {
            events: vec![
                RecordedEvent {
                    t: 0.0,
                    direction: RecordedDirection::Tx,
                    data: b"010C\r".to_vec(),
                },
                RecordedEvent {
                    t: 0.5,
                    direction: RecordedDirection::Rx,
                    data: b"41 0C 0B B8\r\r>".to_vec(),
                },
                RecordedEvent {
                    t: 1.5,
                    direction: RecordedDirection::Tx,
                    data: b"010C\r".to_vec(),
                },
                RecordedEvent {
                    t: 2.0,
                    direction: RecordedDirection::Rx,
                    data: b"41 0C 17 70\r\r>".to_vec(),
                },
            ],
            ..Recording::default()
        }
    }

    #[test]
    fn timeline_picks_latest_available_and_waits_before_first() {
        let clock = FakeClock::new(250_000_000); // 0.25 s
        let cancel = Arc::new(AtomicBool::new(false));
        let mut rt = ReplayTransport::from_recording_with_virtual_clock(
            sample_recording(),
            "test.jsonl".into(),
            clock.clone(),
            cancel,
        );
        assert_eq!(rt.duration_ns(), 2_000_000_000);
        assert_eq!(rt.pass(), 1);

        // Request at 0.25 s: waits until first answer at 0.5 s; second answer not available yet.
        assert!(rt.write(b"010C\r"));
        let ans = rt.read(1); // small driver timeout does not end wait
        assert_eq!(ans, b"41 0C 0B B8\r\r>");
        assert_eq!(clock.now_ns(), 500_000_000);

        // Request at 1.0 s: still gets first answer.
        clock.set(1_000_000_000);
        assert!(rt.write(b"010C\r"));
        assert_eq!(rt.read(1), b"41 0C 0B B8\r\r>");

        // Request at 2.0 s (start of pass 2, pos = 0): keeps latest answer from pass 1!
        clock.set(2_000_000_000);
        assert_eq!(rt.pass(), 2);
        assert!(rt.write(b"010C\r"));
        assert_eq!(rt.read(1), b"41 0C 17 70\r\r>");

        // Unrecorded command receives fallback.
        assert!(rt.write(b"0199\r"));
        assert_eq!(rt.read(1), b"NO DATA\r\r>");
    }

    #[test]
    fn zero_duration_recording_available_at_zero_and_no_infinite_events() {
        let rec = Recording {
            events: vec![
                RecordedEvent {
                    t: -1.0,
                    direction: RecordedDirection::Tx,
                    data: b"010D\r".to_vec(),
                },
                RecordedEvent {
                    t: 0.0,
                    direction: RecordedDirection::Rx,
                    data: b"41 0D 32\r\r>".to_vec(),
                },
            ],
            ..Recording::default()
        };
        let clock = FakeClock::new(0);
        let cancel = Arc::new(AtomicBool::new(false));
        let mut rt = ReplayTransport::from_recording_with_virtual_clock(
            rec,
            "zero.jsonl".into(),
            clock,
            cancel,
        );
        assert_eq!(rt.duration_ns(), 0);
        assert_eq!(rt.pass(), 1);
        assert_eq!(rt.next_event_after(0), None);
        assert!(rt.write(b"010D\r"));
        assert_eq!(rt.read(1), b"41 0D 32\r\r>");
    }

    #[test]
    fn disconnect_cancels_wait_before_first_answer() {
        let clock = FakeClock::new(0);
        let cancel = Arc::new(AtomicBool::new(true));
        let mut rt = ReplayTransport::from_recording_with_virtual_clock(
            sample_recording(),
            "cancel.jsonl".into(),
            clock,
            cancel,
        );
        assert!(rt.write(b"010C\r"));
        assert!(rt.read(100).is_empty());
    }

    #[test]
    fn multi_chunk_negative_t_ties_and_long_interval() {
        let rec = Recording {
            events: vec![
                RecordedEvent {
                    t: -2.0,
                    direction: RecordedDirection::Tx,
                    data: b"010C\r".to_vec(),
                },
                RecordedEvent {
                    t: -1.0,
                    direction: RecordedDirection::Rx,
                    data: b"41 0C 00 10\r\r>".to_vec(),
                },
                // Same timestamp tie: file order puts second answer later.
                RecordedEvent {
                    t: 0.0,
                    direction: RecordedDirection::Tx,
                    data: b"010C\r".to_vec(),
                },
                RecordedEvent {
                    t: 0.0,
                    direction: RecordedDirection::Rx,
                    data: b"41 0C 00 20\r\r>".to_vec(),
                },
                // Multi-chunk answer past 60 s (no 60 s cap).
                RecordedEvent {
                    t: 10.0,
                    direction: RecordedDirection::Tx,
                    data: b"010D\r".to_vec(),
                },
                RecordedEvent {
                    t: 90.0,
                    direction: RecordedDirection::Rx,
                    data: b"41 0D ".to_vec(),
                },
                RecordedEvent {
                    t: 120.0,
                    direction: RecordedDirection::Rx,
                    data: b"40\r\r>".to_vec(),
                },
            ],
            ..Recording::default()
        };
        let clock = FakeClock::new(0);
        let cancel = Arc::new(AtomicBool::new(false));
        let mut rt = ReplayTransport::from_recording_with_virtual_clock(
            rec,
            "multi.jsonl".into(),
            clock.clone(),
            cancel,
        );
        assert_eq!(rt.duration_ns(), 120_000_000_000);
        // At t = 0: tie at t = 0 picks the later one in file order.
        assert!(rt.write(b"010C\r"));
        assert_eq!(rt.read(1), b"41 0C 00 20\r\r>");
        // Multi-chunk answer is not available at 90 s; waits until 120 s.
        clock.set(90_000_000_000);
        assert!(rt.write(b"010D\r"));
        assert_eq!(rt.read(1), b"41 0D 40\r\r>");
        assert_eq!(clock.now_ns(), 120_000_000_000);
    }
}

#[cfg(test)]
mod virtual_clock_timeline_tests {
    use std::sync::atomic::Ordering;

    use super::*;
    use crate::recording::RecordedEvent;

    struct SetClock(std::sync::atomic::AtomicU64);

    impl ReplayClock for SetClock {
        fn now_ns(&self) -> u64 {
            self.0.load(Ordering::SeqCst)
        }
        fn is_paused(&self) -> bool {
            false
        }
        fn wait_until_ns(&self, target_ns: u64, cancel: &AtomicBool) -> bool {
            if cancel.load(Ordering::SeqCst) {
                return false;
            }
            self.0.store(target_ns, Ordering::SeqCst);
            true
        }
        fn hold_computation(&self) {}
        fn finish_computation(&self) {}
    }

    fn ev(t: f64, direction: RecordedDirection, data: &[u8]) -> RecordedEvent {
        RecordedEvent {
            t,
            direction,
            data: data.to_vec(),
        }
    }

    fn ask(rt: &mut ReplayTransport, command: &[u8]) -> Vec<u8> {
        assert!(rt.write(command));
        rt.read(1)
    }

    /// Command at 0 s answered at 0.5 s, answered again at 2 s; duration 2 s.
    fn timeline() -> (Arc<SetClock>, ReplayTransport) {
        use RecordedDirection::{Rx, Tx};
        let rec = Recording {
            events: vec![
                ev(0.0, Tx, b"010C\r"),
                ev(0.5, Rx, b"41 0C 0B B8\r\r>"),
                ev(1.5, Tx, b"010C\r"),
                ev(2.0, Rx, b"41 0C 17 70\r\r>"),
            ],
            ..Recording::default()
        };
        let clock = Arc::new(SetClock(std::sync::atomic::AtomicU64::new(0)));
        let rt = ReplayTransport::from_recording_with_virtual_clock(
            rec,
            "timeline.jsonl".into(),
            clock.clone(),
            Arc::new(AtomicBool::new(false)),
        );
        (clock, rt)
    }

    const FIRST: &[u8] = b"41 0C 0B B8\r\r>";
    const SECOND: &[u8] = b"41 0C 17 70\r\r>";

    #[test]
    fn requests_get_the_latest_answer_reached_on_the_timeline() {
        let (clock, mut rt) = timeline();
        assert_eq!(rt.duration_ns(), 2_000_000_000);

        // Before the first answer: the request waits until 0.5 s.
        clock.0.store(250_000_000, Ordering::SeqCst);
        assert_eq!(ask(&mut rt, b"010C\r"), FIRST);
        assert_eq!(clock.now_ns(), 500_000_000);

        for (at_ns, expected) in [
            (500_000_000, FIRST),
            (1_000_000_000, FIRST),
            (1_999_999_999, FIRST),
            // Start of pass 2: the latest answer of pass 1 stays available.
            (2_000_000_000, SECOND),
            (2_400_000_000, SECOND),
            (2_500_000_000, FIRST),
            (3_999_999_999, FIRST),
            (4_000_000_000, SECOND),
        ] {
            clock.0.store(at_ns, Ordering::SeqCst);
            assert_eq!(ask(&mut rt, b"010C\r"), expected, "at {at_ns} ns");
            assert_eq!(clock.now_ns(), at_ns, "no wait at {at_ns} ns");
        }
        assert_eq!(rt.pass(), 3);
    }

    #[test]
    fn after_a_jump_the_next_request_gets_the_latest_answer_at_arrival() {
        let (clock, mut rt) = timeline();
        clock.0.store(600_000_000, Ordering::SeqCst);
        assert_eq!(ask(&mut rt, b"010C\r"), FIRST);
        // Jump to 2.3 s (pass 2, before its first answer): previous pass answer.
        clock.0.store(2_300_000_000, Ordering::SeqCst);
        assert_eq!(ask(&mut rt, b"010C\r"), SECOND);
        // Jump to 3.0 s: the first answer of pass 2 is the latest reached.
        clock.0.store(3_000_000_000, Ordering::SeqCst);
        assert_eq!(ask(&mut rt, b"010C\r"), FIRST);
        assert_eq!(clock.now_ns(), 3_000_000_000);
    }

    #[test]
    fn a_recorded_command_without_an_answer_gets_nothing_and_does_not_wait() {
        use RecordedDirection::{Rx, Tx};
        let rec = Recording {
            events: vec![
                ev(0.0, Tx, b"010C\r"),
                ev(0.2, Rx, b"41 0C 0B B8\r\r>"),
                ev(1.0, Tx, b"010D\r"),
            ],
            ..Recording::default()
        };
        let clock = Arc::new(SetClock(std::sync::atomic::AtomicU64::new(0)));
        let mut rt = ReplayTransport::from_recording_with_virtual_clock(
            rec,
            "no-answer.jsonl".into(),
            clock.clone(),
            Arc::new(AtomicBool::new(false)),
        );
        assert_eq!(ask(&mut rt, b"010D\r"), b"");
        assert_eq!(clock.now_ns(), 0);
    }
}
