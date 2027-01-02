//! Steady-reading check for manual calibration capture (measured steps and
// reference points).

/// Result of checking whether a manual reading has settled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteadyStatus {
    pub steady: bool,
    /// Seconds still needed in the quiet window (0 when steady).
    pub remaining_s: f64,
    pub median_x: Option<f64>,
    pub sd_x: Option<f64>,
    pub n: usize,
}

fn median(values: &[f64]) -> f64 {
    let mut v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        0.5 * (v[n / 2 - 1] + v[n / 2])
    }
}

fn std_dev(values: &[f64], ddof: usize) -> f64 {
    let n = values.len();
    if n <= ddof {
        return 0.0;
    }
    let mean = values.iter().sum::<f64>() / n as f64;
    let ss: f64 = values.iter().map(|x| (x - mean).powi(2)).sum();
    (ss / (n - ddof) as f64).sqrt()
}

fn detrend(t: &[f64], y: &[f64]) -> Vec<f64> {
    let n = t.len();
    if n < 3 {
        let mean = y.iter().sum::<f64>() / n.max(1) as f64;
        return y.iter().map(|v| v - mean).collect();
    }
    let mt = t.iter().sum::<f64>() / n as f64;
    let my = y.iter().sum::<f64>() / n as f64;
    let num: f64 = t
        .iter()
        .zip(y)
        .map(|(&ti, &yi)| (ti - mt) * (yi - my))
        .sum();
    let den: f64 = t.iter().map(|&ti| (ti - mt).powi(2)).sum();
    let slope = if den > 1e-12 { num / den } else { 0.0 };
    t.iter()
        .zip(y)
        .map(|(&ti, &yi)| yi - (my + slope * (ti - mt)))
        .collect()
}

/// Checks whether a series of `(t_s, x)` samples has settled over a quiet
/// trailing window of `window_s` seconds.
pub fn check_steady(
    samples: &[(f64, f64)],
    window_s: f64,
    min_samples: usize,
    max_scatter: f64,
) -> SteadyStatus {
    let valid: Vec<(f64, f64)> = samples
        .iter()
        .copied()
        .filter(|(t, x)| t.is_finite() && x.is_finite())
        .collect();
    let Some(&(t_last, _)) = valid.last() else {
        return SteadyStatus {
            steady: false,
            remaining_s: window_s.max(0.0),
            median_x: None,
            sd_x: None,
            n: 0,
        };
    };
    // The last sample before the window belongs to it: readings do not come
    // on the second, and without it the window would never be full. One from
    // before a pause does not count.
    let cutoff = t_last - window_s;
    let first = valid.partition_point(|&(t, _)| t < cutoff);
    let first = match first.checked_sub(1) {
        Some(before) if cutoff - valid[before].0 <= window_s => before,
        _ => first,
    };
    let window = &valid[first..];
    let n = window.len();
    let ts: Vec<f64> = window.iter().map(|&(t, _)| t).collect();
    let xs: Vec<f64> = window.iter().map(|&(_, x)| x).collect();
    let med = median(&xs);
    let elapsed = ts.last().copied().unwrap_or(t_last) - ts.first().copied().unwrap_or(t_last);
    if elapsed + 1e-6 < window_s || n < min_samples {
        let rem = (window_s - elapsed).max(0.0);
        return SteadyStatus {
            steady: false,
            remaining_s: rem,
            median_x: med.is_finite().then_some(med),
            sd_x: None,
            n,
        };
    }
    let e = detrend(&ts, &xs);
    let s_raw = std_dev(&e, 2);
    let min_x = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let range = max_x - min_x;
    let quiet = s_raw <= max_scatter && range <= max_scatter * 3.0;
    let sd = (s_raw / (n as f64).sqrt()).max(1e-6);
    SteadyStatus {
        steady: quiet,
        remaining_s: if quiet { 0.0 } else { window_s.max(0.0) },
        median_x: med.is_finite().then_some(med),
        sd_x: Some(sd),
        n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_settles_at_uneven_times() {
        // About one a second, never exactly.
        let at = |i: usize| i as f64 * 1.07 + if i.is_multiple_of(2) { 0.0 } else { 0.13 };
        let samples: Vec<(f64, f64)> = (0..10).map(|i| (at(i), 40.0)).collect();
        assert!(!check_steady(&samples[..4], 5.0, 5, 1.0).steady);
        for n in 7..=10 {
            let status = check_steady(&samples[..n], 5.0, 5, 1.0);
            assert!(status.steady, "{n}: {status:?}");
        }
        // The same value from before a pause says nothing.
        let mut paused = vec![(0.0, 40.0)];
        paused.extend((0..5).map(|i| (60.0 + i as f64 * 0.9, 40.0)));
        assert!(!check_steady(&paused, 5.0, 5, 1.0).steady);
        // A value that moved within the window is not settled.
        let mut moved = samples.clone();
        moved[9].1 = 48.0;
        assert!(!check_steady(&moved, 5.0, 5, 1.0).steady);
    }
}
