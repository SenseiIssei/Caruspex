//! Calibration data collection: turns raw samples of a drive into summarized
//! integrated-rate observations and settled stops, and checks when a manual
//! reading has settled.
//!
//! The collector keeps the speed floor and the slosh rejection free of
//! vehicle-specific constants: every threshold is measured from the
//! vehicle's own samples.
//!
//! - Speed floor: moving observations use only samples at or above
//!   [`SPEED_FLOOR_KMH`], so stopped samples never enter a moving block. No
//!   GPS is used.
//! - Longitudinal slosh: a sample where the longitudinal acceleration
//!   exceeds `T_auto`, and the next `K_auto` samples, are left out.
//!   `T_auto` is the smallest braking strength whose median shift at the end
//!   of the braking burst exceeds the quiet scatter `sigma_q`; `K_auto` is
//!   the lag at which the signed correlation between the acceleration and
//!   the later deviation crosses zero.
//! - Slosh from any other cause (cornering, bumps, steady-speed slosh): a
//!   moving sample whose reading differs from its local median (a window of
//!   [`LOCAL_HALF_S`] seconds each side) by more than
//!   [`EXCURSION_MULTIPLE`] * `sigma_q` is left out.
//! - Settled stops: stored alongside moving observations as their own type.
//!   For each stop where speed reaches 0, the first [`STOP_DISCARD_S`]
//!   seconds are discarded; at least [`STOP_MIN_S`] seconds and
//!   [`STOP_MIN_SAMPLES`] samples must remain, with a rise no larger than 5%
//!   of the sensor span and detrended scatter no larger than 2% of the span.
//!
//! Each moving block of [`BLOCK_SAMPLES`] kept samples becomes one point that
//! carries the pieces a later noise calculation needs: the within-block
//! detrended scatter `s_raw`, the sample count `n`, the robust scatter, the
//! lag-1 correlation, the spread of sub-block medians, the range, the lowest
//! speed and the largest acceleration. Times are seconds since the start of
//! the drive.

/// Samples below this speed (km/h) are not used for moving blocks.
pub const SPEED_FLOOR_KMH: f64 = 5.0;
/// Speed at or below this (km/h) counts as stopped for settled-stop detection.
pub const STOP_SPEED_MAX_KMH: f64 = 0.5;
/// Seconds discarded after speed reaches 0 before keeping a settled stop.
pub const STOP_DISCARD_S: f64 = 20.0;
/// Minimum seconds kept after the discard window for a settled stop.
pub const STOP_MIN_S: f64 = 10.0;
/// Minimum samples kept after the discard window for a settled stop.
pub const STOP_MIN_SAMPLES: usize = 5;
/// Maximum rise during a settled stop, as a fraction of sensor span.
pub const STOP_MAX_RISE_FRAC: f64 = 0.05;
/// Maximum detrended scatter during a settled stop, as a fraction of span.
pub const STOP_MAX_SCATTER_FRAC: f64 = 0.02;
/// Half width of the local-median window, seconds.
pub const LOCAL_HALF_S: f64 = 15.0;
/// Excursion gate, in multiples of `sigma_q`.
pub const EXCURSION_MULTIPLE: f64 = 3.0;
/// Kept samples per moving block.
pub const BLOCK_SAMPLES: usize = 30;
/// Default trusted range for a fuel sender preset, percent of its span.
pub const DEFAULT_FUEL_TRUSTED_MIN: f64 = 0.0;
pub const DEFAULT_FUEL_TRUSTED_MAX: f64 = 95.0;

const QUIET_A: f64 = 0.3;
const QUIET_LOOKBACK_S: f64 = 10.0;
const MAX_STEP_S: f64 = 3.0;
const FROZEN_RUN: usize = 60;
const PRE_S: f64 = 10.0;
const SD_FLOOR_FRAC: f64 = 0.005;
const MEDIAN_FACTOR: f64 = 1.25;
const MIN_RUN_S: f64 = 60.0;
const MAX_LAG: usize = 300;

/// One raw sample of a drive. Times are seconds since the drive started.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriveSample {
    pub t_s: f64,
    /// Primary sensor reading (x axis of the curve), in its native unit.
    pub x: f64,
    /// Vehicle speed, km/h. NaN when unknown.
    pub speed_kmh: f64,
    /// Integrated rate since the drive started, in the curve's integrated unit.
    /// NaN when unknown.
    pub integral: f64,
}

/// Parameters of the slosh rejection, measured from the vehicle's samples.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SloshParameters {
    /// Quiet scatter of the reading, in the unit of x.
    pub sigma_q: Option<f64>,
    /// Braking strength that starts a longitudinal slosh window, m/s^2.
    pub t_auto: Option<f64>,
    /// Length of that window after the trigger sample, in samples.
    pub k_auto: Option<usize>,
}

/// Trusted range of the primary sensor, in the unit of x.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrustedRange {
    pub min: f64,
    pub max: f64,
}

impl TrustedRange {
    pub fn contains(&self, x: f64) -> bool {
        x.is_finite() && x >= self.min && x <= self.max
    }

    pub fn span(&self) -> f64 {
        (self.max - self.min).abs()
    }
}

/// One block point of a moving integrated-rate observation.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockPoint {
    /// Median sample time of the block, seconds since the drive started.
    pub t_s: f64,
    /// Median x reading of the block, in native x units.
    pub x: f64,
    /// Integrated amount since the first block of the snippet.
    pub integral: f64,
    /// Noise estimate of the block median, in native x units.
    pub sd_x: f64,
    pub n: usize,
    /// Time from the first to the last sample of the block, seconds.
    pub dt_s: f64,
    pub s_raw: f64,
    pub mad: f64,
    pub r1: Option<f64>,
    pub s_sub: f64,
    pub range: f64,
    pub v_min: f64,
    pub a_max: f64,
}

/// One integrated-rate moving observation (a snippet between jumps/fills).
#[derive(Debug, Clone, PartialEq)]
pub struct Snippet {
    /// Drive number within this collection, starting at 1.
    pub drive: usize,
    pub starts_after_jump: bool,
    /// Integrated amount between the end of the previous snippet and the start
    /// of this one (0 after a jump or for the first snippet).
    pub gap: f64,
    /// Seconds from the first to the last raw sample of the snippet.
    pub duration_s: f64,
    pub n_trusted: usize,
    pub points: Vec<BlockPoint>,
}

/// One settled-stop observation stored alongside moving blocks.
#[derive(Debug, Clone, PartialEq)]
pub struct SettledStop {
    /// Drive number within this collection, starting at 1.
    pub drive: usize,
    /// Median sample time of the settled window, seconds since drive start.
    pub t_s: f64,
    /// Median x reading during the settled window.
    pub x: f64,
    /// Noise estimate of the median x reading.
    pub sd_x: f64,
    /// Median integrated amount at the settled stop (NaN if unknown).
    pub integral: f64,
    pub n: usize,
    /// Duration of the kept settled window, seconds.
    pub duration_s: f64,
    pub s_raw: f64,
    pub mad: f64,
    pub range: f64,
}

/// Result of distilling a set of drives.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Collection {
    pub snippets: Vec<Snippet>,
    pub settled_stops: Vec<SettledStop>,
    pub slosh: SloshParameters,
    /// Integrated autocorrelation time of the kept samples, in samples.
    pub tau_int: f64,
}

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

fn pearson(x: &[f64], y: &[f64]) -> Option<f64> {
    let n = x.len();
    if n < 3 || y.len() != n {
        return None;
    }
    let mx = x.iter().sum::<f64>() / n as f64;
    let my = y.iter().sum::<f64>() / n as f64;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for (&xi, &yi) in x.iter().zip(y) {
        let dx = xi - mx;
        let dy = yi - my;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    let den = (sxx * syy).sqrt();
    if den > 1e-12 { Some(sxy / den) } else { None }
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

struct Drive {
    t: Vec<f64>,
    x: Vec<f64>,
    v: Vec<f64>,
    f: Vec<f64>,
    a: Vec<f64>,
    frozen: Vec<bool>,
}

impl Drive {
    fn new(samples: &[DriveSample]) -> Self {
        let mut s: Vec<DriveSample> = samples
            .iter()
            .copied()
            .filter(|r| r.t_s.is_finite() && r.x.is_finite())
            .collect();
        s.sort_by(|a, b| a.t_s.total_cmp(&b.t_s));
        let n = s.len();
        let t: Vec<f64> = s.iter().map(|r| r.t_s).collect();
        let x: Vec<f64> = s.iter().map(|r| r.x).collect();
        let v: Vec<f64> = s.iter().map(|r| r.speed_kmh).collect();
        let f: Vec<f64> = s.iter().map(|r| r.integral).collect();

        // Central-difference longitudinal acceleration, m/s^2.
        let mut a = vec![f64::NAN; n];
        for i in 1..n.saturating_sub(1) {
            if v[i - 1].is_finite()
                && v[i + 1].is_finite()
                && t[i + 1] - t[i] <= MAX_STEP_S
                && t[i] - t[i - 1] <= MAX_STEP_S
                && t[i + 1] > t[i - 1]
            {
                a[i] = (v[i + 1] - v[i - 1]) / 3.6 / (t[i + 1] - t[i - 1]);
            }
        }

        // Frozen runs: FROZEN_RUN or more identical consecutive x values.
        let mut frozen = vec![false; n];
        let mut i = 0;
        while i < n {
            let mut j = i + 1;
            while j < n && x[j] == x[i] {
                j += 1;
            }
            if j - i >= FROZEN_RUN {
                frozen[i..j].fill(true);
            }
            i = j;
        }

        Self {
            t,
            x,
            v,
            f,
            a,
            frozen,
        }
    }

    fn len(&self) -> usize {
        self.t.len()
    }

    fn moving(&self, i: usize) -> bool {
        !self.frozen[i] && self.v[i].is_finite() && self.v[i] >= SPEED_FLOOR_KMH
    }

    /// Reading minus median of moving samples within LOCAL_HALF_S each side.
    fn local_dev(&self) -> Vec<f64> {
        let n = self.len();
        let mut dev = vec![f64::NAN; n];
        let (mut lo, mut hi) = (0usize, 0usize);
        let mut buf = Vec::new();
        for (i, off) in dev.iter_mut().enumerate() {
            if !self.moving(i) {
                continue;
            }
            let ti = self.t[i];
            while lo < n && self.t[lo] < ti - LOCAL_HALF_S {
                lo += 1;
            }
            while hi < n && self.t[hi] <= ti + LOCAL_HALF_S {
                hi += 1;
            }
            buf.clear();
            for j in lo..hi {
                if self.moving(j) {
                    buf.push(self.x[j]);
                }
            }
            if buf.len() >= 5 {
                *off = self.x[i] - median(&buf);
            }
        }
        dev
    }
}

/// Estimates the slosh parameters from a vehicle's drives.
pub fn estimate_slosh(raw_drives: &[Vec<DriveSample>]) -> SloshParameters {
    let drives: Vec<Drive> = raw_drives.iter().map(|s| Drive::new(s)).collect();
    let locals: Vec<Vec<f64>> = drives.iter().map(Drive::local_dev).collect();

    // Quiet scatter sigma_q: 1.4826 MAD of local deviation during steady-speed driving.
    let mut quiet = Vec::new();
    for (d, dev) in drives.iter().zip(&locals) {
        let mut lo = 0usize;
        for (i, off) in dev.iter().enumerate() {
            if !(d.moving(i) && off.is_finite()) {
                continue;
            }
            let ti = d.t[i];
            while lo < i && d.t[lo] < ti - QUIET_LOOKBACK_S {
                lo += 1;
            }
            let steady = (lo..=i).all(|j| !d.a[j].is_finite() || d.a[j].abs() <= QUIET_A);
            if steady {
                quiet.push(*off);
            }
        }
    }
    if quiet.len() < 30 {
        return SloshParameters::default();
    }
    let m = median(&quiet);
    let sigma_q = 1.4826 * median(&quiet.iter().map(|x| (x - m).abs()).collect::<Vec<_>>());
    if !(sigma_q.is_finite() && sigma_q > 0.0) {
        return SloshParameters::default();
    }

    // T_auto: braking bursts binned by mean |a|; smallest bin whose median
    // shift exceeds sigma_q (and stays above in the next bin).
    let mut bursts: Vec<(f64, f64)> = Vec::new();
    for d in &drives {
        let n = d.len();
        let mut i = 0;
        while i < n {
            if !(d.a[i].is_finite() && d.a[i] < -0.2) {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < n
                && d.a[j].is_finite()
                && d.a[j] < -0.2
                && (j == i || d.t[j] - d.t[j - 1] <= MAX_STEP_S)
            {
                j += 1;
            }
            let dur = d.t[j - 1] - d.t[i];
            if dur >= 1.5 && d.v[i] >= SPEED_FLOOR_KMH {
                let mut pre = Vec::new();
                let mut k = i;
                while k > 0 && d.t[i] - d.t[k - 1] <= PRE_S {
                    k -= 1;
                    if d.moving(k) {
                        pre.push(d.x[k]);
                    }
                }
                let end = (j + 1).min(n);
                let post: Vec<f64> = (j.saturating_sub(2)..end)
                    .filter(|&k| !d.frozen[k])
                    .map(|k| d.x[k])
                    .collect();
                if pre.len() >= 3 && !post.is_empty() {
                    let mean_a = (i..j).map(|k| -d.a[k]).sum::<f64>() / (j - i) as f64;
                    let shift = median(&post) - median(&pre);
                    if shift.is_finite() {
                        bursts.push((mean_a, shift));
                    }
                }
            }
            i = j;
        }
    }
    let mut curve: Vec<(f64, f64)> = Vec::new();
    let mut lo = 0.2;
    while lo < 2.5 {
        let hi = lo + 0.1;
        let vals: Vec<f64> = bursts
            .iter()
            .filter(|(a, _)| *a >= lo && *a < hi)
            .map(|(_, s)| *s)
            .collect();
        if vals.len() >= 8 {
            curve.push((lo + 0.05, median(&vals).abs()));
        }
        lo = hi;
    }
    let mut t_auto = None;
    for (i, (c, s)) in curve.iter().enumerate() {
        if *s > sigma_q
            && curve[i..(i + 2).min(curve.len())]
                .iter()
                .all(|(_, mm)| *mm > sigma_q)
        {
            t_auto = Some(*c);
            break;
        }
    }

    // K_auto: first lag at or after the peak where the signed correlation
    // corr(a(t), dev(t + lag)) is zero or negative.
    let mut corr = Vec::new();
    for lag in 0..=30 {
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for (d, dev) in drives.iter().zip(&locals) {
            for i in 0..d.len() {
                if !(d.a[i].is_finite() && d.v[i] >= SPEED_FLOOR_KMH) {
                    continue;
                }
                let tt = d.t[i] + lag as f64;
                let j = d.t.partition_point(|&x| x < tt);
                let mut best: Option<usize> = None;
                for c in [j.wrapping_sub(1), j] {
                    if c < d.len()
                        && (d.t[c] - tt).abs() <= 0.6
                        && best.is_none_or(|b| (d.t[c] - tt).abs() < (d.t[b] - tt).abs())
                    {
                        best = Some(c);
                    }
                }
                if let Some(c) = best
                    && dev[c].is_finite()
                {
                    xs.push(d.a[i]);
                    ys.push(dev[c]);
                }
            }
        }
        corr.push(pearson(&xs, &ys).unwrap_or(0.0));
    }
    let peak = (0..corr.len())
        .max_by(|&x, &y| corr[x].abs().total_cmp(&corr[y].abs()))
        .unwrap_or(0);
    let k_auto = (peak..corr.len()).find(|&l| corr[l] <= 0.0);
    SloshParameters {
        sigma_q: Some(sigma_q),
        t_auto,
        k_auto,
    }
}

fn kept_mask(d: &Drive, dev: &[f64], p: &SloshParameters) -> Vec<bool> {
    let n = d.len();
    let mut bad_long = vec![false; n];
    if let (Some(t_auto), Some(k_auto)) = (p.t_auto, p.k_auto) {
        for i in 0..n {
            if d.a[i].is_finite() && d.a[i].abs() > t_auto {
                let end = (i + k_auto + 1).min(n);
                bad_long[i..end].fill(true);
            }
        }
    }
    (0..n)
        .map(|i| {
            let exc = p
                .sigma_q
                .is_some_and(|s| dev[i].is_finite() && dev[i].abs() > EXCURSION_MULTIPLE * s);
            d.moving(i) && !bad_long[i] && !exc
        })
        .collect()
}

fn tau_int(drives: &[(Drive, Vec<bool>)]) -> f64 {
    let mut num = vec![0.0; MAX_LAG + 1];
    let mut cnt = vec![0.0; MAX_LAG + 1];
    for (d, kept) in drives {
        let idx: Vec<usize> = (0..d.len()).filter(|&i| kept[i]).collect();
        let mut a = 0;
        while a < idx.len() {
            let mut b = a;
            while b + 1 < idx.len()
                && idx[b + 1] == idx[b] + 1
                && d.t[idx[b + 1]] - d.t[idx[b]] <= MAX_STEP_S
            {
                b += 1;
            }
            let run = &idx[a..=b];
            a = b + 1;
            if run.len() < 4 || d.t[run[run.len() - 1]] - d.t[run[0]] < MIN_RUN_S {
                continue;
            }
            let t: Vec<f64> = run.iter().map(|&i| d.t[i]).collect();
            let x: Vec<f64> = run.iter().map(|&i| d.x[i]).collect();
            let e = detrend(&t, &x);
            for k in 0..=MAX_LAG {
                if e.len() > k {
                    num[k] += (0..e.len() - k).map(|i| e[i + k] * e[i]).sum::<f64>();
                    cnt[k] += (e.len() - k) as f64;
                }
            }
        }
    }
    if cnt[0] == 0.0 || num[0] <= 0.0 {
        return 0.5;
    }
    let mut tau = 0.5;
    for k in 1..=MAX_LAG {
        if cnt[k] == 0.0 {
            break;
        }
        let rho = (num[k] / cnt[k]) / (num[0] / cnt[0]);
        if rho <= 0.0 {
            break;
        }
        tau += rho;
    }
    tau
}

fn sensor_span(drives: &[(Drive, Vec<bool>)], trusted: Option<TrustedRange>) -> f64 {
    if let Some(tr) = trusted
        && tr.span() > 0.0
    {
        return tr.span();
    }
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for (d, _) in drives {
        for &x in &d.x {
            if x.is_finite() {
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
    }
    if hi > lo && (hi - lo).is_finite() {
        hi - lo
    } else {
        100.0
    }
}

fn block_point(d: &Drive, idx: &[usize], tau: f64, sd_floor: f64) -> BlockPoint {
    let t: Vec<f64> = idx.iter().map(|&i| d.t[i]).collect();
    let x: Vec<f64> = idx.iter().map(|&i| d.x[i]).collect();
    let n = idx.len();
    let e = detrend(&t, &x);
    let s_raw = std_dev(&e, 2);
    let n_eff = (n as f64 / (2.0 * tau)).max(1.0);
    let sd = sd_floor.max(MEDIAN_FACTOR * s_raw / n_eff.sqrt());
    let me = median(&e);
    let mad = median(&e.iter().map(|v| (v - me).abs()).collect::<Vec<_>>());
    let r1 = if n > 3 {
        pearson(&e[1..], &e[..n - 1]).map(|r| (r * 1000.0).round() / 1000.0)
    } else {
        None
    };
    let mut sub = Vec::new();
    let chunk = n.div_ceil(3);
    for part in x.chunks(chunk.max(1)) {
        sub.push(median(part));
    }
    let mut a_max: f64 = 0.0;
    for w in idx.windows(2) {
        let dt = d.t[w[1]] - d.t[w[0]];
        if dt > 0.0 && d.v[w[1]].is_finite() && d.v[w[0]].is_finite() {
            a_max = a_max.max(((d.v[w[1]] - d.v[w[0]]) / 3.6 / dt).abs());
        }
    }
    let integrals: Vec<f64> = idx.iter().map(|&i| d.f[i]).collect();
    BlockPoint {
        t_s: median(&t),
        x: median(&x),
        integral: median(&integrals),
        sd_x: sd,
        n,
        dt_s: t[n - 1] - t[0],
        s_raw,
        mad,
        r1,
        s_sub: std_dev(&sub, 1),
        range: x.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - x.iter().copied().fold(f64::INFINITY, f64::min),
        v_min: idx.iter().map(|&i| d.v[i]).fold(f64::INFINITY, f64::min),
        a_max,
    }
}

/// Extracts settled-stop observations from one drive.
///
/// For each contiguous run where speed is at or below [`STOP_SPEED_MAX_KMH`],
/// discards the first [`STOP_DISCARD_S`] seconds, requires at least
/// [`STOP_MIN_S`] seconds and [`STOP_MIN_SAMPLES`] trusted non-frozen samples
/// remaining, and rejects stops with a rise over [`STOP_MAX_RISE_FRAC`] of
/// `span` or detrended scatter over [`STOP_MAX_SCATTER_FRAC`] of `span`.
fn settled_stops_of_drive(
    drive_num: usize,
    d: &Drive,
    trusted: Option<TrustedRange>,
    span: f64,
    sd_floor: f64,
) -> Vec<SettledStop> {
    let n = d.len();
    let max_rise = STOP_MAX_RISE_FRAC * span;
    let max_scatter = STOP_MAX_SCATTER_FRAC * span;
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        if !(d.v[i].is_finite() && d.v[i] <= STOP_SPEED_MAX_KMH) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < n
            && d.v[j].is_finite()
            && d.v[j] <= STOP_SPEED_MAX_KMH
            && d.t[j] - d.t[j - 1] <= MAX_STEP_S * 3.0
        {
            j += 1;
        }
        let stop_start = d.t[i];
        let keep_from = stop_start + STOP_DISCARD_S;
        let kept: Vec<usize> = (i..j)
            .filter(|&k| {
                d.t[k] >= keep_from && !d.frozen[k] && trusted.is_none_or(|tr| tr.contains(d.x[k]))
            })
            .collect();
        i = j;
        if kept.len() < STOP_MIN_SAMPLES {
            continue;
        }
        let duration_s = d.t[*kept.last().unwrap()] - d.t[kept[0]];
        if duration_s < STOP_MIN_S {
            continue;
        }
        let ts: Vec<f64> = kept.iter().map(|&k| d.t[k]).collect();
        let xs: Vec<f64> = kept.iter().map(|&k| d.x[k]).collect();
        let rise = xs[xs.len() - 1] - xs[0];
        if rise > max_rise {
            continue;
        }
        let e = detrend(&ts, &xs);
        let s_raw = std_dev(&e, 2);
        if s_raw > max_scatter {
            continue;
        }
        let me = median(&e);
        let mad = median(&e.iter().map(|v| (v - me).abs()).collect::<Vec<_>>());
        let range = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - xs.iter().copied().fold(f64::INFINITY, f64::min);
        let integrals: Vec<f64> = kept.iter().map(|&k| d.f[k]).collect();
        let sd = sd_floor.max(MEDIAN_FACTOR * s_raw / (kept.len() as f64).sqrt());
        out.push(SettledStop {
            drive: drive_num,
            t_s: median(&ts),
            x: median(&xs),
            sd_x: sd,
            integral: median(&integrals),
            n: kept.len(),
            duration_s,
            s_raw,
            mad,
            range,
        });
    }
    out
}

/// Distills the drives of one curve into moving integrated-rate observations
/// and settled-stop observations.
///
/// Readings outside `trusted` (when configured) are left out. A moving snippet
/// ends at the end of a drive and at a jump (such as a fill); a jump is a rise
/// of the block reading that is large compared with the block noise and stays.
pub fn collect(drives: &[Vec<DriveSample>], trusted: Option<TrustedRange>) -> Collection {
    let slosh = estimate_slosh(drives);
    let built: Vec<(Drive, Vec<bool>)> = drives
        .iter()
        .map(|s| {
            let d = Drive::new(s);
            let dev = d.local_dev();
            let kept = kept_mask(&d, &dev, &slosh);
            (d, kept)
        })
        .collect();
    let tau = tau_int(&built);
    let span = sensor_span(&built, trusted);
    let sd_floor = (SD_FLOOR_FRAC * span).max(1e-6);

    let mut settled_stops = Vec::new();
    for (di, (d, _)) in built.iter().enumerate() {
        settled_stops.extend(settled_stops_of_drive(di + 1, d, trusted, span, sd_floor));
    }

    struct Piece {
        drive: usize,
        points: Vec<BlockPoint>,
        start_t: f64,
        end_t: f64,
    }
    let mut pieces: Vec<Piece> = Vec::new();
    for (di, (d, kept)) in built.iter().enumerate() {
        let idx: Vec<usize> = (0..d.len())
            .filter(|&i| kept[i] && trusted.is_none_or(|tr| tr.contains(d.x[i])))
            .collect();
        if idx.len() < 2 * BLOCK_SAMPLES {
            continue;
        }
        let full = idx.len() / BLOCK_SAMPLES;
        let mut points = Vec::new();
        for b in 0..full {
            let block = if b + 1 == full {
                &idx[b * BLOCK_SAMPLES..]
            } else {
                &idx[b * BLOCK_SAMPLES..(b + 1) * BLOCK_SAMPLES]
            };
            let p = block_point(d, block, tau, sd_floor);
            if p.integral.is_finite() && p.x.is_finite() {
                points.push(p);
            }
        }
        if points.len() < 2 {
            continue;
        }
        pieces.push(Piece {
            drive: di + 1,
            points,
            start_t: d.t[idx[0]],
            end_t: d.t[idx[idx.len() - 1]],
        });
    }

    let mut diffs = Vec::new();
    for p in &pieces {
        for w in p.points.windows(2) {
            diffs.push(w[1].x - w[0].x);
        }
    }
    let md = median(&diffs);
    let noise = if diffs.is_empty() {
        0.01 * span
    } else {
        (1.4826 * median(&diffs.iter().map(|x| (x - md).abs()).collect::<Vec<_>>()))
            .max(0.001 * span)
    };
    let jump_rise = (5.0 * noise).max(0.03 * span);

    let mut snippets = Vec::new();
    let mut prev_tail: Option<f64> = None;
    for piece in pieces {
        let pts = piece.points;
        let mut cuts = vec![0usize];
        for k in 1..pts.len() {
            let rise = pts[k].x - pts[k - 1].x;
            let stays = pts[k..]
                .iter()
                .take(3)
                .all(|p| p.x - pts[k - 1].x >= jump_rise * 0.5);
            if rise >= jump_rise && stays {
                cuts.push(k);
            }
        }
        cuts.push(pts.len());
        for (c, w) in cuts.windows(2).enumerate() {
            let part = &pts[w[0]..w[1]];
            if part.len() < 2 {
                continue;
            }
            let head = median(
                &part[..2.min(part.len())]
                    .iter()
                    .map(|p| p.x)
                    .collect::<Vec<_>>(),
            );
            let f0 = part[0].integral;
            let (starts_after_jump, gap) = if c > 0 {
                (true, 0.0)
            } else {
                match prev_tail {
                    None => (true, 0.0),
                    Some(tail) if head - tail >= jump_rise * 0.5 => (true, 0.0),
                    Some(_) => (false, 0.0),
                }
            };
            let mut points = part.to_vec();
            for p in &mut points {
                p.integral -= f0;
            }
            prev_tail = Some(median(
                &points[points.len().saturating_sub(2)..]
                    .iter()
                    .map(|p| p.x)
                    .collect::<Vec<_>>(),
            ));
            snippets.push(Snippet {
                drive: piece.drive,
                starts_after_jump,
                gap,
                duration_s: piece.end_t - piece.start_t,
                n_trusted: points.iter().map(|p| p.n).sum(),
                points,
            });
        }
    }
    Collection {
        snippets,
        settled_stops,
        slosh,
        tau_int: tau,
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

    fn synthetic_drive(x_start: f64, seconds: usize, noise: f64) -> Vec<DriveSample> {
        let mut out = Vec::new();
        for s in 0..seconds {
            let t = s as f64;
            let speed = if s < 5 || s + 5 >= seconds { 0.0 } else { 60.0 };
            let integral = t * 0.005;
            let jitter = if s % 2 == 0 { noise } else { -noise };
            out.push(DriveSample {
                t_s: t,
                x: x_start - integral * 2.0 + jitter,
                speed_kmh: speed,
                integral,
            });
        }
        out
    }

    #[test]
    fn moving_blocks_skip_stopped_samples_and_respect_trusted_range() {
        let mut samples = synthetic_drive(95.5, 250, 0.2);
        for s in samples.iter_mut().take(30) {
            s.x = 98.0;
        }
        // Stopped samples at the start sit at 99% (above trusted max 95%).
        for s in samples.iter_mut().take(5) {
            s.x = 50.0;
        }
        let trusted = Some(TrustedRange {
            min: 0.0,
            max: 95.0,
        });
        let res = collect(&[samples], trusted);
        assert!(!res.snippets.is_empty());
        for sn in &res.snippets {
            for p in &sn.points {
                assert!(p.v_min >= SPEED_FLOOR_KMH);
                assert!(p.x >= 0.0 && p.x <= 95.0);
                assert!(p.n >= BLOCK_SAMPLES);
            }
        }
    }

    #[test]
    fn works_without_trusted_range_for_arbitrary_sensor_units() {
        // Battery voltage falling from 13.2 V to 12.2 V while discharging Ah.
        let mut samples = Vec::new();
        for s in 0..120 {
            let t = s as f64;
            let ah = t * 0.02;
            let jitter = if s % 2 == 0 { 0.01 } else { -0.01 };
            samples.push(DriveSample {
                t_s: t,
                x: 13.2 - ah * 0.4 + jitter,
                speed_kmh: 50.0,
                integral: ah,
            });
        }
        let res = collect(&[samples], None);
        assert_eq!(res.snippets.len(), 1);
        let pts = &res.snippets[0].points;
        assert!(pts.len() >= 2);
        assert!(pts[0].x > pts.last().unwrap().x);
    }

    #[test]
    fn splits_snippet_at_sustained_jump() {
        let mut samples = synthetic_drive(60.0, 200, 0.1);
        for s in samples.iter_mut().skip(100) {
            s.x += 25.0;
        }
        let res = collect(
            &[samples],
            Some(TrustedRange {
                min: 0.0,
                max: 95.0,
            }),
        );
        assert_eq!(res.snippets.len(), 2);
        assert!(res.snippets[1].starts_after_jump);
    }

    #[test]
    fn settled_stop_discards_first_20s_and_keeps_quiet_tail() {
        let mut samples = Vec::new();
        // 40 seconds stopped: first 20 s sloshing wildly, next 20 s quiet at 62%.
        for s in 0..40 {
            let x = if s < 20 {
                62.0 + if s % 2 == 0 { 8.0 } else { -8.0 }
            } else {
                62.0 + if s % 2 == 0 { 0.2 } else { -0.2 }
            };
            samples.push(DriveSample {
                t_s: s as f64,
                x,
                speed_kmh: 0.0,
                integral: 1.5,
            });
        }
        let res = collect(
            &[samples],
            Some(TrustedRange {
                min: 0.0,
                max: 95.0,
            }),
        );
        assert_eq!(res.settled_stops.len(), 1);
        let st = &res.settled_stops[0];
        assert!((st.x - 62.0).abs() < 0.5);
        assert!((st.integral - 1.5).abs() < 1e-6);
        assert!(st.n >= STOP_MIN_SAMPLES);
        assert!(st.duration_s >= STOP_MIN_S);
    }

    #[test]
    fn settled_stop_rejects_short_rising_and_noisy_stops() {
        // Too short (25 s total -> only 5 s after 20 s discard).
        let short: Vec<DriveSample> = (0..25)
            .map(|s| DriveSample {
                t_s: s as f64,
                x: 50.0,
                speed_kmh: 0.0,
                integral: 0.0,
            })
            .collect();
        // Rising by 8% during the settled window (> 5%).
        let rising: Vec<DriveSample> = (0..40)
            .map(|s| DriveSample {
                t_s: s as f64,
                x: if s < 20 {
                    50.0
                } else {
                    50.0 + (s - 20) as f64 * 0.45
                },
                speed_kmh: 0.0,
                integral: 0.0,
            })
            .collect();
        // Noisy scatter > 2%.
        let noisy: Vec<DriveSample> = (0..40)
            .map(|s| DriveSample {
                t_s: s as f64,
                x: 50.0 + if s % 2 == 0 { 4.0 } else { -4.0 },
                speed_kmh: 0.0,
                integral: 0.0,
            })
            .collect();
        let tr = Some(TrustedRange {
            min: 0.0,
            max: 100.0,
        });
        assert!(collect(&[short], tr).settled_stops.is_empty());
        assert!(collect(&[rising], tr).settled_stops.is_empty());
        assert!(collect(&[noisy], tr).settled_stops.is_empty());
    }

    #[test]
    fn check_steady_reports_remaining_noisy_and_settled() {
        let too_short: Vec<(f64, f64)> = (0..4).map(|s| (s as f64, 50.0)).collect();
        let r0 = check_steady(&too_short, 5.0, 5, 0.5);
        assert!(!r0.steady);
        assert!((r0.remaining_s - 2.0).abs() < 1e-6);

        let noisy: Vec<(f64, f64)> = (0..8)
            .map(|s| (s as f64, if s % 2 == 0 { 52.0 } else { 48.0 }))
            .collect();
        let r1 = check_steady(&noisy, 5.0, 5, 0.5);
        assert!(!r1.steady);

        let quiet: Vec<(f64, f64)> = (0..8)
            .map(|s| (s as f64, 50.0 + if s % 2 == 0 { 0.1 } else { -0.1 }))
            .collect();
        let r2 = check_steady(&quiet, 5.0, 5, 0.5);
        assert!(r2.steady);
        assert_eq!(r2.remaining_s, 0.0);
        assert!((r2.median_x.unwrap() - 50.0).abs() < 0.2);
    }
}
