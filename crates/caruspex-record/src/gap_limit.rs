//! The gap limit of every integration: the distance and fuel totals, the
//! trip computer and a user's own `INTEGRAL(x)`.
//!
//! An interval between two readings counts only if it is not longer than the
//! gap limit. The limit follows the polling cycle: 3 times the median of the
//! recent intervals, at least [`MIN_GAP_LIMIT_SECS`] and at most
//! [`MAX_GAP_LIMIT_SECS`]. Intervals that did not count (gaps) are left out of
//! the median, so a pause does not raise the limit for the next one. A gap is
//! an interval longer than 30 s, or one that a gap event (a failed reading, a
//! disconnect, a pause) lies in. An interval above the current limit but not
//! above 30 s still enters the median, so a polling cycle slower than 5 s is
//! learned instead of being dropped forever.

use std::collections::VecDeque;

/// The shortest gap limit, in seconds: the fixed limit used before.
pub(crate) const MIN_GAP_LIMIT_SECS: f64 = 5.0;
/// The longest gap limit, in seconds.
pub(crate) const MAX_GAP_LIMIT_SECS: f64 = 30.0;
/// How many recent counted intervals the median is taken from.
const RECENT_INTERVALS: usize = 21;

/// The recent counted intervals of one integrated input.
#[derive(Clone, Debug, Default)]
pub(crate) struct GapLimit {
    recent: VecDeque<f64>,
}

impl GapLimit {
    /// The gap limit now, in seconds.
    pub(crate) fn limit(&self) -> f64 {
        if self.recent.is_empty() {
            return MIN_GAP_LIMIT_SECS;
        }
        let mut sorted: Vec<f64> = self.recent.iter().copied().collect();
        sorted.sort_by(f64::total_cmp);
        let median = sorted[sorted.len() / 2];
        (3.0 * median).clamp(MIN_GAP_LIMIT_SECS, MAX_GAP_LIMIT_SECS)
    }

    /// Whether an interval of `dt` seconds is within the limit.
    pub(crate) fn counts(&self, dt: f64) -> bool {
        dt <= self.limit()
    }

    /// Remembers an interval of `dt` seconds, unless it is a gap: longer than 30 s, or `broken` because a gap event lies in it.
    pub(crate) fn note(&mut self, dt: f64, broken: bool) {
        if broken || !(dt > 0.0 && dt.is_finite()) || dt > MAX_GAP_LIMIT_SECS {
            return;
        }
        if self.recent.len() == RECENT_INTERVALS {
            self.recent.pop_front();
        }
        self.recent.push_back(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_follows_the_median_between_5_and_30_seconds() {
        let mut g = GapLimit::default();
        assert_eq!(g.limit(), 5.0);
        for _ in 0..5 {
            g.note(0.2, false);
        }
        assert_eq!(g.limit(), 5.0, "fast cycle stays at the 5 s floor");
        g = GapLimit::default();
        for _ in 0..5 {
            g.note(3.0, false);
        }
        assert_eq!(g.limit(), 9.0);
        assert!(g.counts(6.0), "one missed reply at a 3 s cycle counts");
        assert!(!g.counts(9.5));
        g = GapLimit::default();
        for _ in 0..5 {
            g.note(12.0, false);
        }
        assert_eq!(g.limit(), 30.0, "capped at 30 s");
    }
}
