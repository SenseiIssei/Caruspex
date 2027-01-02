//! The polling cycle the gap limit follows (#681).
//!
//! The polling cycle is the usual time between two readings of the same
//! input. The configured cycle is what the schedule gives: the interval
//! between two ticks times the ticks until the same input is asked again.
//! The effective cycle is the median of the last 5 rounds, but not below the
//! configured cycle. Until 3 rounds are known, it is the configured cycle.
//! Every round counts for the median, also a long one: one long pause does
//! not move the median, a car that is slow all the time does, also when it
//! got slow after fast rounds, and the median shrinks again when the rounds
//! get faster. The time spent waiting on requests that got no answer is not
//! part of a round; replies and refusals count.
//!
//! The gap limit is 3 times the effective cycle, at least 5 s and at most
//! 30 s.

use std::collections::VecDeque;

use super::Worker;
use crate::texts::{args, w};

/// How many recent rounds the effective cycle looks at.
const RECENT_ROUNDS: usize = 5;

/// Rounds needed before the median is used. Before that, the configured
/// cycle is the effective cycle.
const MIN_ROUNDS: usize = 3;

/// What the worker knows about the rounds so far.
#[derive(Clone, Debug, Default)]
pub(super) struct PollCycle {
    /// The answered time of the last [`RECENT_ROUNDS`] rounds, in seconds.
    recent_rounds: VecDeque<f64>,
    /// The configured cycle the rounds belong to. Another schedule starts
    /// the rounds again.
    schedule: Option<Schedule>,
    /// A round is being measured: when it began, and the answered and
    /// unanswered wait of the adapter then.
    open: Option<OpenRound>,
    /// The input whose next ask ends the round.
    reference: Option<i32>,
    /// Standard inputs asked since the round began, for a list that moves on
    /// by more than one input per tick.
    asked_standard: usize,
    /// Custom rounds since the round began.
    custom_rounds: usize,
    /// The log said once in this connection that the limit rose above 5 s.
    told: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Schedule {
    configured: f64,
    standard: usize,
    custom: bool,
}

#[derive(Clone, Copy, Debug)]
struct OpenRound {
    started: f64,
    timeout_before: f64,
}

/// One finished round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RoundEnd {
    /// The time the round took without the waits for no answer, in seconds.
    pub answered: f64,
    /// The gap limit before this round.
    pub limit_before: f64,
    /// The gap limit after this round.
    pub limit_after: f64,
}

impl PollCycle {
    /// The effective cycle for a configured cycle of `configured` seconds:
    /// the median of the last rounds, but not below the configured cycle.
    /// Until [`MIN_ROUNDS`] rounds are known, the configured cycle.
    pub(super) fn effective(&self, configured: f64) -> f64 {
        if self.recent_rounds.len() < MIN_ROUNDS {
            return configured;
        }
        let mut rounds: Vec<f64> = self.recent_rounds.iter().copied().collect();
        rounds.sort_by(f64::total_cmp);
        let n = rounds.len();
        let median = if n % 2 == 1 {
            rounds[n / 2]
        } else {
            (rounds[n / 2 - 1] + rounds[n / 2]) / 2.0
        };
        median.max(configured)
    }

    fn limit(&self, configured: f64) -> f64 {
        caruspex_record::gap_limit::gap_limit_for_cycle(self.effective(configured))
    }

    /// A new connection: the log may say once more that the limit rose.
    pub(super) fn new_connection(&mut self) {
        self.told = false;
    }

    /// Whether the log has said in this connection that the limit rose.
    pub(super) fn told(&self) -> bool {
        self.told
    }

    pub(super) fn set_told(&mut self) {
        self.told = true;
    }

    /// Notes the schedule. A changed schedule forgets the rounds and the
    /// round being measured.
    pub(super) fn note_schedule(&mut self, configured: f64, standard: usize, custom: bool) {
        let schedule = Schedule {
            configured,
            standard,
            custom,
        };
        if self.schedule != Some(schedule) {
            self.schedule = Some(schedule);
            self.recent_rounds.clear();
            self.forget_round();
        }
    }

    fn forget_round(&mut self) {
        self.open = None;
        self.reference = None;
        self.asked_standard = 0;
        self.custom_rounds = 0;
    }

    /// A standard input was asked. `reference`: this ask is of the input that
    /// ends the round. `count`: how many standard inputs the tick asked.
    /// Returns the round that ended with this ask.
    pub(super) fn note_standard(
        &mut self,
        now: f64,
        waits: (f64, f64),
        reference: Option<i32>,
        asks_reference: bool,
        count: usize,
        list_len: usize,
    ) -> Option<RoundEnd> {
        let mut ended = None;
        if self.open.is_some() {
            self.asked_standard += count;
            let same = reference.is_some() && reference == self.reference;
            if (same && asks_reference) || (!same && self.asked_standard >= list_len.max(1)) {
                ended = self.finish(now, waits);
            }
        }
        if self.open.is_none() {
            self.start(now, waits, reference);
        }
        ended
    }

    /// A round of the manufacturer and own values, when only those are read.
    pub(super) fn note_custom_only(&mut self, now: f64, waits: (f64, f64)) -> Option<RoundEnd> {
        let mut ended = None;
        if self.open.is_some() {
            self.custom_rounds += 1;
            ended = self.finish(now, waits);
        }
        if self.open.is_none() {
            self.start(now, waits, None);
        }
        ended
    }

    /// A custom round beside the standard inputs.
    pub(super) fn note_custom(&mut self) {
        self.custom_rounds += 1;
    }

    fn start(&mut self, now: f64, waits: (f64, f64), reference: Option<i32>) {
        self.open = Some(OpenRound {
            started: now,
            timeout_before: waits.1,
        });
        self.reference = reference;
        self.asked_standard = 0;
        self.custom_rounds = 0;
    }

    fn finish(&mut self, now: f64, waits: (f64, f64)) -> Option<RoundEnd> {
        let open = self.open.take()?;
        let elapsed = now - open.started;
        let timeouts = (waits.1 - open.timeout_before).max(0.0);
        let answered = (elapsed - timeouts).max(0.0);
        if !(answered.is_finite() && elapsed >= 0.0) {
            return None;
        }
        let configured = self.schedule.map_or(0.0, |s| s.configured);
        let limit_before = self.limit(configured);
        // Every round counts, also a long one, so that the median follows a
        // car that gets slow. One long pause among the last rounds does not
        // move the median.
        if self.recent_rounds.len() == RECENT_ROUNDS {
            self.recent_rounds.pop_front();
        }
        self.recent_rounds.push_back(answered);
        let limit_after = self.limit(configured);
        Some(RoundEnd {
            answered,
            limit_before,
            limit_after,
        })
    }
}

/// The configured cycle in seconds: the interval between ticks times the
/// ticks until the same input is asked again.
pub(super) fn configured_cycle(
    interval_ms: u64,
    standard: usize,
    per_tick: usize,
    custom: bool,
) -> f64 {
    let standard_ticks = if standard == 0 {
        0
    } else {
        standard.div_ceil(per_tick.max(1))
    };
    let ticks = match (standard_ticks, custom) {
        (0, _) => 1,
        (s, false) => s,
        (s, true) => 2 * s,
    };
    ticks as f64 * interval_ms as f64 / 1000.0
}

impl Worker {
    /// The adapter's waits so far: answered requests and unanswered ones, in seconds.
    fn cycle_waits(&self) -> (f64, f64) {
        self.elm.car_wait_seconds()
    }

    fn cycle_custom_polled(&mut self) -> bool {
        !self.without_silent_units(self.polled_custom()).is_empty()
    }

    /// Notes the schedule before a round is measured. Returns the configured cycle.
    fn cycle_schedule(&mut self) -> f64 {
        let standard = self.poll_pids.len();
        let custom = self.cycle_custom_polled();
        let per_tick = if self.elm.stn_batch() { 24 } else { 6 };
        let configured = configured_cycle(self.poll_interval(), standard, per_tick, custom);
        self.poll_cycle.note_schedule(configured, standard, custom);
        configured
    }

    /// A tick asked these standard inputs.
    pub(super) fn note_cycle_standard(&mut self, pids: &[i32]) {
        let configured = self.cycle_schedule();
        let reference = self.poll_pids.first().copied();
        let asks_reference = reference.is_some_and(|r| pids.contains(&r));
        let now = super::clock::sample_seconds();
        let waits = self.cycle_waits();
        let list_len = self.poll_pids.len();
        if let Some(end) = self.poll_cycle.note_standard(
            now,
            waits,
            reference,
            asks_reference,
            pids.len(),
            list_len,
        ) {
            self.cycle_round_ended(end, configured);
        }
        self.apply_gap_limit(configured);
    }

    /// A tick read the manufacturer and own values.
    pub(super) fn note_cycle_custom(&mut self) {
        let configured = self.cycle_schedule();
        if self.poll_pids.is_empty() {
            let now = super::clock::sample_seconds();
            let waits = self.cycle_waits();
            if let Some(end) = self.poll_cycle.note_custom_only(now, waits) {
                self.cycle_round_ended(end, configured);
            }
        } else {
            self.poll_cycle.note_custom();
        }
        self.apply_gap_limit(configured);
    }

    /// Logs once per connection when the gap limit rises above 5 s.
    fn cycle_round_ended(&mut self, end: super::poll_cycle::RoundEnd, configured: f64) {
        let floor = caruspex_record::gap_limit::MIN_GAP_LIMIT_SECS;
        if end.limit_after > floor && end.limit_after > end.limit_before && !self.poll_cycle.told()
        {
            self.poll_cycle.set_told();
            let tenths = |v: f64| (v * 10.0).round() / 10.0;
            self.log(args(
                &w(
                    "Die Abfrage ist schneller eingestellt, als das Auto liefern kann: eine Runde dauerte %1 s, eingestellt sind %2 s.",
                    "The polling cycle is set faster than the car can deliver: a round took %1 s, the setting gives %2 s.",
                ),
                &[&tenths(end.answered), &tenths(configured)],
            ));
        }
    }

    /// Gives the gap limit of the effective cycle to every hold and integration.
    fn apply_gap_limit(&mut self, configured: f64) {
        let effective = self.poll_cycle.effective(configured);
        let limit = caruspex_record::gap_limit::gap_limit_for_cycle(effective);
        // Only when it changed. A new integrator or a reset starts at 5 s
        // again, so each one is also checked for the limit it has.
        if self.applied_gap_limit == Some((effective, limit))
            && self.fuel_totals.integrator.gap_limit() == limit
            && self.equation_state.gap_limit() == limit
            && self.calibration.borrow().gap_limit() == limit
        {
            return;
        }
        self.applied_gap_limit = Some((effective, limit));
        self.fuel_totals.integrator.set_gap_limit(limit);
        self.equation_state.set_gap_limit(limit);
        self.calibration.borrow_mut().set_gap_limit(limit);
        self.sink.polling_cycle(effective);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_record::gap_limit::gap_limit_for_cycle;

    /// Rounds of these answered lengths, one after the other.
    fn rounds(c: &mut PollCycle, lengths: &[f64]) {
        let mut now = 0.0;
        c.note_standard(now, (now, 0.0), Some(0x0D), true, 2, 2);
        for &len in lengths {
            now += len;
            c.note_standard(now, (now, 0.0), Some(0x0D), true, 2, 2);
        }
    }

    #[test]
    fn configured_cycle_counts_the_ticks_until_the_same_input_is_asked_again() {
        assert_eq!(configured_cycle(200, 4, 6, false), 0.2);
        assert_eq!(configured_cycle(6000, 3, 6, false), 6.0);
        assert_eq!(
            gap_limit_for_cycle(configured_cycle(6000, 3, 6, false)),
            18.0
        );
        assert_eq!(configured_cycle(200, 20, 6, false), 0.8);
        assert_eq!(configured_cycle(200, 20, 6, true), 1.6);
        assert_eq!(configured_cycle(200, 0, 6, true), 0.2);
    }

    #[test]
    fn the_effective_cycle_is_the_median_of_the_last_rounds_and_never_below_the_configured() {
        let mut c = PollCycle::default();
        c.note_schedule(0.2, 2, false);
        rounds(&mut c, &[3.0, 3.0]);
        assert_eq!(
            c.effective(0.2),
            0.2,
            "until 3 rounds, the configured cycle"
        );
        rounds(&mut c, &[3.0]);
        assert!((c.effective(0.2) - 3.0).abs() < 1e-9);
        assert_eq!(gap_limit_for_cycle(c.effective(0.2)), 9.0);
        // Rounds faster than the configured cycle do not lower it.
        let mut c = PollCycle::default();
        c.note_schedule(1.0, 2, false);
        rounds(&mut c, &[0.3, 0.3, 0.3, 0.3]);
        assert_eq!(c.effective(1.0), 1.0);
    }

    #[test]
    fn a_pause_stays_out_and_the_median_shrinks_again() {
        let mut c = PollCycle::default();
        c.note_schedule(0.02, 1, false);
        rounds(&mut c, &[0.3, 0.3, 0.3, 0.3, 0.3]);
        assert!((c.effective(0.02) - 0.3).abs() < 1e-9);
        // One pause of 20 s among the last 5 rounds does not move the median.
        rounds(&mut c, &[20.0]);
        assert!((c.effective(0.02) - 0.3).abs() < 1e-9);
        assert_eq!(gap_limit_for_cycle(c.effective(0.02)), 5.0);
        // Slow rounds raise the median, faster ones lower it again.
        rounds(&mut c, &[3.0, 3.0, 3.0]);
        assert!((c.effective(0.02) - 3.0).abs() < 1e-9);
        rounds(&mut c, &[0.3, 0.3, 0.3]);
        assert!((c.effective(0.02) - 0.3).abs() < 1e-9);
    }

    #[test]
    fn a_timeout_does_not_stretch() {
        let mut c = PollCycle::default();
        c.note_schedule(0.2, 2, false);
        let mut now = 0.0;
        let mut answered = 0.0;
        let mut timeout = 0.0;
        c.note_standard(now, (answered, timeout), Some(0x0D), true, 2, 2);
        for _ in 0..3 {
            now += 4.0;
            answered += 0.15;
            timeout += 3.85;
            let end = c
                .note_standard(now, (answered, timeout), Some(0x0D), true, 2, 2)
                .unwrap();
            assert!((end.answered - 0.15).abs() < 1e-9, "{end:?}");
        }
        assert_eq!(c.effective(0.2), 0.2);
    }

    #[test]
    fn a_car_that_gets_slow_raises_the_limit() {
        let mut c = PollCycle::default();
        c.note_schedule(0.02, 1, false);
        rounds(&mut c, &[0.3, 0.3, 0.3, 0.3, 0.3]);
        assert_eq!(gap_limit_for_cycle(c.effective(0.02)), 5.0);
        // Five rounds of 6 s after five of 0.3 s: the limit reaches 18 s.
        rounds(&mut c, &[6.0, 6.0]);
        assert_eq!(gap_limit_for_cycle(c.effective(0.02)), 5.0);
        rounds(&mut c, &[6.0]);
        assert!((c.effective(0.02) - 6.0).abs() < 1e-9);
        assert_eq!(gap_limit_for_cycle(c.effective(0.02)), 18.0);
        rounds(&mut c, &[6.0, 6.0]);
        assert_eq!(gap_limit_for_cycle(c.effective(0.02)), 18.0);
    }
}
