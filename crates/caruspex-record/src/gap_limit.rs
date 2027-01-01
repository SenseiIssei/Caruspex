//! The gap limit of every integration: the distance and fuel totals, the
//! trip computer and a user's own `INTEGRAL(x)`.
//!
//! An interval between two readings counts only if it is not longer than the
//! gap limit. The limit follows the polling cycle, the usual time between two
//! readings of the same input: 3 times the cycle, at least
//! [`MIN_GAP_LIMIT_SECS`] and at most [`MAX_GAP_LIMIT_SECS`]. The cycle is the
//! configured one, stretched when a round takes longer (see the worker).
//!
//! The same as [`crates/caruspex-analysis/src/gap_limit.rs`]: the two crates do not depend on each
//! other, so the rule stands in both and they belong together.

/// The shortest gap limit, in seconds: the fixed limit used before.
pub const MIN_GAP_LIMIT_SECS: f64 = 5.0;
/// The longest gap limit, in seconds.
pub const MAX_GAP_LIMIT_SECS: f64 = 30.0;

/// The gap limit for a polling cycle of `cycle_secs` seconds.
pub fn gap_limit_for_cycle(cycle_secs: f64) -> f64 {
    if !(cycle_secs > 0.0 && cycle_secs.is_finite()) {
        return MIN_GAP_LIMIT_SECS;
    }
    (3.0 * cycle_secs).clamp(MIN_GAP_LIMIT_SECS, MAX_GAP_LIMIT_SECS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_is_3_cycles_between_5_and_30_seconds() {
        assert_eq!(
            gap_limit_for_cycle(0.2),
            5.0,
            "fast cycle stays at the 5 s floor"
        );
        assert_eq!(gap_limit_for_cycle(6.0), 18.0);
        assert_eq!(gap_limit_for_cycle(10.0), 30.0);
        assert_eq!(gap_limit_for_cycle(15.0), 30.0, "capped at 30 s");
        assert_eq!(gap_limit_for_cycle(0.0), 5.0);
    }
}
