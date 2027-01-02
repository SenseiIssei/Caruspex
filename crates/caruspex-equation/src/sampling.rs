//! Deterministic keyed pseudo-random sampling for demo pack formulas.
//!
//! All distributions support optional output limits via direct truncated
//! inverse-CDF sampling (or exact piecewise-interval selection for curved
//! `RANDOM`), with zero redraw loops and bounded iteration counts.

use crate::{CurveKind, evaluate_curve};

/// One SplitMix64 step, matching `caruspex-demo`'s RNG mixer.
pub fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Deterministic value in [0, 1) keyed by a stream seed and counter.
pub fn unit_at(seed: u64, counter: u64) -> f64 {
    let mut state = seed ^ counter.wrapping_mul(0xD1B5_4A32_D192_ED03);
    splitmix64(&mut state);
    (splitmix64(&mut state) >> 11) as f64 / (1u64 << 53) as f64
}

/// Deterministic per-call draw stream keyed by `(seed, counter, call_index)`.
#[derive(Clone, Debug)]
pub struct DrawStream {
    state: u64,
}

impl DrawStream {
    pub fn new(seed: u64, counter: u64, call_index: usize) -> Self {
        let mut s = seed ^ counter.wrapping_mul(0xD1B5_4A32_D192_ED03);
        let mixed = splitmix64(&mut s);
        let mut s2 = mixed ^ (call_index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let state = splitmix64(&mut s2);
        Self { state }
    }

    pub fn next_u64(&mut self) -> u64 {
        splitmix64(&mut self.state)
    }

    /// Uniform in strictly open (0, 1), avoiding 0.0 and 1.0 endpoints for
    /// inverse-CDF calls.
    pub fn next_open01(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
}

/// Base distribution for `RANDOM`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandomKind {
    Uniform,
    Normal,
}

impl RandomKind {
    fn cdf(self, x: f64) -> f64 {
        match self {
            RandomKind::Uniform => x.clamp(0.0, 1.0),
            RandomKind::Normal => normal_cdf(x),
        }
    }

    fn inv_cdf(self, p: f64) -> f64 {
        match self {
            RandomKind::Uniform => p.clamp(0.0, 1.0),
            RandomKind::Normal => normal_inv_cdf(p),
        }
    }
}

/// Optional inclusive output limits `low~high`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limits {
    pub low: Option<f64>,
    pub high: Option<f64>,
}

impl Limits {
    pub fn is_valid(self) -> bool {
        if let Some(a) = self.low
            && !a.is_finite()
        {
            return false;
        }
        if let Some(b) = self.high
            && !b.is_finite()
        {
            return false;
        }
        if let (Some(a), Some(b)) = (self.low, self.high)
            && a > b
        {
            return false;
        }
        true
    }

    pub fn contains(self, y: f64) -> bool {
        if let Some(a) = self.low
            && y < a
        {
            return false;
        }
        if let Some(b) = self.high
            && y > b
        {
            return false;
        }
        true
    }

    fn clamp(self, mut y: f64) -> f64 {
        if let Some(a) = self.low {
            y = y.max(a);
        }
        if let Some(b) = self.high {
            y = y.min(b);
        }
        y
    }
}

/// Sampling failure: invalid parameter or zero probability mass within limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleError {
    InvalidParameter,
    ZeroMass,
}

// ---------------------------------------------------------------------------
// Normal CDF, survival function (upper tail), and inverse CDF.
// ---------------------------------------------------------------------------

/// Complementary error function erfc(x) for x >= 0.
/// Uses the positive erf power series for x < 2 and Laplace's continued
/// fraction for x >= 2 so both central and far-tail values stay accurate.
fn erfc_pos(x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x.is_infinite() {
        return 0.0;
    }
    let x2 = x * x;
    let inv_sqrt_pi = std::f64::consts::FRAC_2_SQRT_PI * 0.5;
    if x < 2.0 {
        let mut term = 1.0;
        let mut sum = 1.0;
        let two_x2 = 2.0 * x2;
        for n in 1..=200 {
            term *= two_x2 / (2 * n + 1) as f64;
            sum += term;
            if term <= sum * 1e-16 {
                break;
            }
        }
        let erf = std::f64::consts::FRAC_2_SQRT_PI * x * (-x2).exp() * sum;
        (1.0 - erf).clamp(0.0, 1.0)
    } else {
        // Laplace continued fraction for erfc(x):
        // erfc(x) = (exp(-x^2) / sqrt(pi)) * 1 / (x + (1/2)/(x + (2/2)/(x + ...)))
        const TINY: f64 = 1e-300;
        let mut c = 1.0 / TINY;
        let mut d = 1.0 / x;
        let mut h = d;
        for n in 1..=300 {
            let a = (n as f64) * 0.5;
            d = x + a * d;
            if d.abs() < TINY {
                d = TINY;
            }
            c = x + a / c;
            if c.abs() < TINY {
                c = TINY;
            }
            d = 1.0 / d;
            let del = d * c;
            h *= del;
            if (del - 1.0).abs() <= 1e-15 {
                break;
            }
        }
        (inv_sqrt_pi * (-x2).exp() * h).clamp(0.0, 1.0)
    }
}

/// Standard normal survival function P(Z > z) = 1 - Phi(z), computed from the
/// upper tail directly when z >= 0 so far-tail probabilities do not cancel.
pub fn normal_sf(z: f64) -> f64 {
    if z.is_infinite() {
        return if z.is_sign_positive() { 0.0 } else { 1.0 };
    }
    if z == 0.0 {
        return 0.5;
    }
    if z > 0.0 {
        0.5 * erfc_pos(z * std::f64::consts::FRAC_1_SQRT_2)
    } else {
        1.0 - 0.5 * erfc_pos(-z * std::f64::consts::FRAC_1_SQRT_2)
    }
}

/// Standard normal CDF Phi(z).
pub fn normal_cdf(z: f64) -> f64 {
    if z.is_infinite() {
        return if z.is_sign_positive() { 1.0 } else { 0.0 };
    }
    if z == 0.0 {
        return 0.5;
    }
    if z > 0.0 {
        1.0 - 0.5 * erfc_pos(z * std::f64::consts::FRAC_1_SQRT_2)
    } else {
        0.5 * erfc_pos(-z * std::f64::consts::FRAC_1_SQRT_2)
    }
}

/// Standard normal inverse CDF `Phi^-1(p)` for `p in (0, 1)` (Acklam's
/// rational approximation followed by one Newton step).
pub fn normal_inv_cdf(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239e0,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838e0,
        -2.549_732_539_343_734e0,
        4.374_664_141_464_968e0,
        2.938_163_982_698_783e0,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996e0,
        3.754_408_661_907_416e0,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    let p = p.clamp(1e-300, 1.0 - 1e-16);
    let mut x = if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };

    // One Newton refinement step when pdf is safely non-zero.
    let pdf = (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt();
    if pdf > 1e-300 {
        let err = normal_cdf(x) - p;
        x -= err / pdf;
    }
    x
}

// ---------------------------------------------------------------------------
// Distribution samplers
// ---------------------------------------------------------------------------

/// Sample from `RANDOM(kind, curve, limits)`.
///
/// When a curve is provided, `limits` applies to the output after the curve via
/// direct piecewise-interval selection over every curve segment (including flat
/// outer regions) with zero redraw loops.
pub fn sample_random(
    stream: &mut DrawStream,
    kind: RandomKind,
    curve: Option<(&[[f64; 2]], CurveKind)>,
    limits: Limits,
) -> Result<f64, SampleError> {
    if !limits.is_valid() {
        return Err(SampleError::InvalidParameter);
    }

    let Some((points, curve_kind)) = curve else {
        let x_a = limits.low.unwrap_or(f64::NEG_INFINITY);
        let x_b = limits.high.unwrap_or(f64::INFINITY);
        if kind == RandomKind::Normal && x_a >= 0.0 {
            let sf_a = normal_sf(x_a);
            let sf_b = normal_sf(x_b);
            let mass = sf_a - sf_b;
            if !(mass > 0.0 && mass.is_finite()) {
                return Err(SampleError::ZeroMass);
            }
            let sf_u = (sf_a - stream.next_open01() * mass).clamp(sf_b, sf_a);
            let x = -normal_inv_cdf(sf_u);
            return Ok(limits.clamp(x));
        }
        let p_low = limits.low.map_or(0.0, |a| kind.cdf(a));
        let p_high = limits.high.map_or(1.0, |b| kind.cdf(b));
        let mass = p_high - p_low;
        if !(mass > 0.0 && mass.is_finite()) {
            return Err(SampleError::ZeroMass);
        }
        let u = (p_low + stream.next_open01() * mass).clamp(p_low, p_high);
        let x = kind.inv_cdf(u);
        return Ok(limits.clamp(x));
    };

    if points.is_empty() {
        return sample_random(stream, kind, None, limits);
    }

    // Collect eligible input pieces, using the upper tail for positive normal
    // intervals so far-tail masses do not suffer cancellation.
    struct Piece {
        p_a: f64,
        p_b: f64,
        mass: f64,
        upper_tail: bool,
        x_a: f64,
        x_b: f64,
        const_y: Option<f64>,
    }

    let mut pieces: Vec<Piece> = Vec::with_capacity(points.len() + 1);
    let mut push_piece = |x_a: f64, x_b: f64, const_y: Option<f64>| {
        let (p_a, p_b, mass, upper_tail) = if kind == RandomKind::Normal && x_a >= 0.0 {
            let sf_a = normal_sf(x_a);
            let sf_b = normal_sf(x_b);
            (sf_a, sf_b, sf_a - sf_b, true)
        } else {
            let a = kind.cdf(x_a);
            let b = kind.cdf(x_b);
            (a, b, b - a, false)
        };
        if mass > 0.0 && mass.is_finite() {
            pieces.push(Piece {
                p_a,
                p_b,
                mass,
                upper_tail,
                x_a,
                x_b,
                const_y,
            });
        }
    };

    // Left flat outer region: (-inf, points[0][0]] -> y = points[0][1]
    if limits.contains(points[0][1]) {
        push_piece(f64::NEG_INFINITY, points[0][0], Some(points[0][1]));
    }

    // Interior segments
    for w in points.windows(2) {
        let [x0, y0] = w[0];
        let [x1, y1] = w[1];
        match curve_kind {
            CurveKind::Step => {
                if limits.contains(y0) {
                    push_piece(x0, x1, Some(y0));
                }
            }
            CurveKind::Linear => {
                if (y1 - y0).abs() == 0.0 {
                    if limits.contains(y0) {
                        push_piece(x0, x1, Some(y0));
                    }
                } else {
                    let slope = (y1 - y0) / (x1 - x0);
                    let mut a = x0;
                    let mut b = x1;
                    if let Some(lo) = limits.low {
                        let x_lo = x0 + (lo - y0) / slope;
                        if slope > 0.0 {
                            a = a.max(x_lo);
                        } else {
                            b = b.min(x_lo);
                        }
                    }
                    if let Some(hi) = limits.high {
                        let x_hi = x0 + (hi - y0) / slope;
                        if slope > 0.0 {
                            b = b.min(x_hi);
                        } else {
                            a = a.max(x_hi);
                        }
                    }
                    if a < b {
                        push_piece(a, b, None);
                    }
                }
            }
        }
    }

    // Right flat outer region: [points[last][0], +inf) -> y = points[last][1]
    let last = points[points.len() - 1];
    if limits.contains(last[1]) {
        push_piece(last[0], f64::INFINITY, Some(last[1]));
    }

    let total_mass: f64 = pieces.iter().map(|p| p.mass).sum();
    if !(total_mass > 0.0 && total_mass.is_finite()) {
        return Err(SampleError::ZeroMass);
    }

    let target = stream.next_open01() * total_mass;
    let mut cum = 0.0;
    let mut chosen = &pieces[pieces.len() - 1];
    let mut local_offset = 0.0;
    for piece in &pieces {
        let w = piece.mass;
        if cum + w >= target {
            chosen = piece;
            local_offset = target - cum;
            break;
        }
        cum += w;
    }

    if let Some(y) = chosen.const_y {
        return Ok(limits.clamp(y));
    }

    let x = if chosen.upper_tail {
        let sf_u = (chosen.p_a - local_offset).clamp(chosen.p_b, chosen.p_a);
        (-normal_inv_cdf(sf_u)).clamp(chosen.x_a, chosen.x_b)
    } else {
        let u = (chosen.p_a + local_offset).clamp(chosen.p_a, chosen.p_b);
        kind.inv_cdf(u).clamp(chosen.x_a, chosen.x_b)
    };
    let y = evaluate_curve(x, points, curve_kind);
    Ok(limits.clamp(y))
}

// ---------------------------------------------------------------------------
// Special functions: ln_gamma, regularized incomplete gamma P/Q,
// regularized incomplete beta I_x(a, b), normal CDF and inverse CDF.
// ---------------------------------------------------------------------------

/// Lanczos approximation for `ln(Gamma(x))` for `x > 0`.
fn ln_gamma(x: f64) -> f64 {
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    let z = x - 1.0;
    let mut sum = COEFFS[0];
    for (i, &c) in COEFFS.iter().enumerate().skip(1) {
        sum += c / (z + i as f64);
    }
    let t = z + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + sum.ln()
}

/// Regularized lower incomplete gamma `P(a, x)` for `a > 0, x >= 0`.
fn gamma_p(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x < a + 1.0 {
        gamma_p_series(a, x)
    } else {
        (1.0 - gamma_q_cf(a, x)).clamp(0.0, 1.0)
    }
}

/// Regularized upper incomplete gamma `Q(a, x) = 1 - P(a, x)` for `a > 0, x >= 0`.
fn gamma_q(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x < a + 1.0 {
        (1.0 - gamma_p_series(a, x)).clamp(0.0, 1.0)
    } else {
        gamma_q_cf(a, x)
    }
}

fn gamma_p_series(a: f64, x: f64) -> f64 {
    const EPS: f64 = 1e-14;
    let gln = ln_gamma(a);
    let mut ap = a;
    let mut term = 1.0 / a;
    let mut sum = term;
    loop {
        ap += 1.0;
        term *= x / ap;
        sum += term;
        if term.abs() <= sum.abs() * EPS || !term.is_finite() || !sum.is_finite() {
            break;
        }
    }
    let log_val = a * x.ln() - x - gln;
    (sum * log_val.exp()).clamp(0.0, 1.0)
}

fn gamma_q_cf(a: f64, x: f64) -> f64 {
    const EPS: f64 = 1e-14;
    const TINY: f64 = 1e-300;
    let gln = ln_gamma(a);
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = if b.abs() < TINY { 1.0 / TINY } else { 1.0 / b };
    let mut h = d;
    let mut i = 1usize;
    loop {
        let an = -(i as f64) * (i as f64 - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < TINY {
            d = TINY;
        }
        c = b + an / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() <= EPS || !h.is_finite() {
            break;
        }
        i += 1;
    }
    let log_val = a * x.ln() - x - gln;
    (log_val.exp() * h).clamp(0.0, 1.0)
}

/// Regularized incomplete beta function `I_x(a, b)` for `a > 0, b > 0, 0 <= x <= 1`.
fn reg_inc_beta(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let log_bt = ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln();
    let bt = log_bt.exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        (bt * beta_cf(a, b, x) / a).clamp(0.0, 1.0)
    } else {
        (1.0 - bt * beta_cf(b, a, 1.0 - x) / b).clamp(0.0, 1.0)
    }
}

fn beta_cf(a: f64, b: f64, x: f64) -> f64 {
    const EPS: f64 = 1e-14;
    const TINY: f64 = 1e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    let mut m = 1usize;
    loop {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        let aa = mf * (b - mf) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        h *= d * c;

        let aa = -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() <= EPS || !h.is_finite() {
            break;
        }
        m += 1;
    }
    h
}

fn poisson_cdf(k: u64, mean: f64) -> f64 {
    gamma_q(k as f64 + 1.0, mean)
}

/// Sample from `POISSON(mean)` with optional output `limits`.
pub fn sample_poisson(
    stream: &mut DrawStream,
    mean: f64,
    limits: Limits,
) -> Result<f64, SampleError> {
    if !mean.is_finite() || !(0.0..=1_000_000.0).contains(&mean) || !limits.is_valid() {
        return Err(SampleError::InvalidParameter);
    }

    let k_min: u64 = match limits.low {
        None => 0,
        Some(a) if a <= 0.0 => 0,
        Some(a) if a.ceil() > u64::MAX as f64 => return Err(SampleError::ZeroMass),
        Some(a) => a.ceil() as u64,
    };
    let k_max: Option<u64> = match limits.high {
        None => None,
        Some(b) if b < 0.0 => return Err(SampleError::ZeroMass),
        Some(b) if b.floor() >= u64::MAX as f64 => None,
        Some(b) => Some(b.floor() as u64),
    };
    if let Some(km) = k_max
        && k_min > km
    {
        return Err(SampleError::ZeroMass);
    }

    if mean == 0.0 {
        return if k_min == 0 {
            Ok(0.0)
        } else {
            Err(SampleError::ZeroMass)
        };
    }

    let p_low = if k_min == 0 {
        0.0
    } else {
        poisson_cdf(k_min - 1, mean)
    };
    let p_high = match k_max {
        None => 1.0,
        Some(km) => poisson_cdf(km, mean),
    };
    let mass = p_high - p_low;
    if !(mass > 0.0 && mass.is_finite()) {
        return Err(SampleError::ZeroMass);
    }

    let target = (p_low + stream.next_open01() * mass).clamp(p_low, p_high);

    let mut lo = k_min;
    let mut hi = match k_max {
        Some(km) => km,
        None => {
            let mut h = (mean + 10.0 * mean.sqrt() + 20.0)
                .ceil()
                .max(lo as f64 + 1.0) as u64;
            while poisson_cdf(h, mean) < target && h < u64::MAX / 2 {
                h = h.saturating_mul(2);
            }
            h
        }
    };

    for _ in 0..64 {
        if lo >= hi {
            break;
        }
        let mid = lo + (hi - lo) / 2;
        if poisson_cdf(mid, mean) < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo as f64)
}

fn binomial_cdf(k: u64, n: u64, p: f64) -> f64 {
    if k >= n {
        return 1.0;
    }
    reg_inc_beta((n - k) as f64, (k + 1) as f64, 1.0 - p)
}

/// Sample from `BINOMIAL(n, p)` with optional output `limits`.
pub fn sample_binomial(
    stream: &mut DrawStream,
    n_f: f64,
    p: f64,
    limits: Limits,
) -> Result<f64, SampleError> {
    if !n_f.is_finite()
        || n_f < 0.0
        || n_f.fract() != 0.0
        || n_f > 1_000_000.0
        || !p.is_finite()
        || !(0.0..=1.0).contains(&p)
        || !limits.is_valid()
    {
        return Err(SampleError::InvalidParameter);
    }
    let n = n_f as u64;

    let k_min: u64 = match limits.low {
        None => 0,
        Some(a) if a <= 0.0 => 0,
        Some(a) if a.ceil() > n as f64 => return Err(SampleError::ZeroMass),
        Some(a) => a.ceil() as u64,
    };
    let k_max: u64 = match limits.high {
        None => n,
        Some(b) if b < 0.0 => return Err(SampleError::ZeroMass),
        Some(b) if b.floor() >= n as f64 => n,
        Some(b) => b.floor() as u64,
    };
    if k_min > k_max {
        return Err(SampleError::ZeroMass);
    }

    if p == 0.0 {
        return if k_min == 0 {
            Ok(0.0)
        } else {
            Err(SampleError::ZeroMass)
        };
    }
    if p == 1.0 {
        return if k_max >= n {
            Ok(n as f64)
        } else {
            Err(SampleError::ZeroMass)
        };
    }

    let p_low = if k_min == 0 {
        0.0
    } else {
        binomial_cdf(k_min - 1, n, p)
    };
    let p_high = binomial_cdf(k_max, n, p);
    let mass = p_high - p_low;
    if !(mass > 0.0 && mass.is_finite()) {
        return Err(SampleError::ZeroMass);
    }

    let target = (p_low + stream.next_open01() * mass).clamp(p_low, p_high);

    let mut lo = k_min;
    let mut hi = k_max;
    for _ in 0..64 {
        if lo >= hi {
            break;
        }
        let mid = lo + (hi - lo) / 2;
        if binomial_cdf(mid, n, p) < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo as f64)
}

/// Sample from `GAMMA(shape, scale)` with optional output `limits`.
pub fn sample_gamma(
    stream: &mut DrawStream,
    shape: f64,
    scale: f64,
    limits: Limits,
) -> Result<f64, SampleError> {
    if !shape.is_finite()
        || shape <= 0.0
        || !scale.is_finite()
        || scale <= 0.0
        || !limits.is_valid()
    {
        return Err(SampleError::InvalidParameter);
    }

    let low = limits.low.unwrap_or(0.0).max(0.0);
    if let Some(hi) = limits.high
        && hi <= low
    {
        return Err(SampleError::ZeroMass);
    }

    let z_low = low / scale;
    let p_low = if z_low <= 0.0 {
        0.0
    } else {
        gamma_p(shape, z_low)
    };
    let p_high = match limits.high {
        None => 1.0,
        Some(hi) => gamma_p(shape, hi / scale),
    };
    let mass = p_high - p_low;
    if !(mass > 0.0 && mass.is_finite()) {
        return Err(SampleError::ZeroMass);
    }

    let target = (p_low + stream.next_open01() * mass).clamp(p_low, p_high);

    let mut lo = z_low;
    let mut hi = match limits.high {
        Some(h) => h / scale,
        None => {
            let mut h = (shape + 10.0 * shape.sqrt() + 20.0).max(lo + 1.0);
            for _ in 0..64 {
                if gamma_p(shape, h) >= target {
                    break;
                }
                h *= 2.0;
            }
            h
        }
    };

    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if mid == lo || mid == hi {
            break;
        }
        if gamma_p(shape, mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }

    let x = 0.5 * (lo + hi) * scale;
    Ok(limits.clamp(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_cdf_and_inverse_roundtrip() {
        for &p in &[
            1e-6,
            1e-3,
            0.01,
            0.1,
            0.25,
            0.5,
            0.75,
            0.9,
            0.99,
            1.0 - 1e-6,
        ] {
            let z = normal_inv_cdf(p);
            let p2 = normal_cdf(z);
            assert!((p - p2).abs() < 1e-9, "p={p}, z={z}, p2={p2}");
        }
    }

    #[test]
    fn random_uniform_and_normal_respect_limits_and_moments() {
        let n = 4000;
        let mut sum = 0.0;
        for i in 0..n {
            let mut s = DrawStream::new(42, i, 0);
            let v = sample_random(
                &mut s,
                RandomKind::Uniform,
                None,
                Limits {
                    low: Some(0.2),
                    high: Some(0.8),
                },
            )
            .unwrap();
            assert!((0.2..=0.8).contains(&v));
            sum += v;
        }
        let mean = sum / n as f64;
        assert!((mean - 0.5).abs() < 0.02, "mean={mean}");

        // Normal truncated to [0, 1]
        let mut sum_n = 0.0;
        for i in 0..n {
            let mut s = DrawStream::new(99, i, 0);
            let v = sample_random(
                &mut s,
                RandomKind::Normal,
                None,
                Limits {
                    low: Some(0.0),
                    high: Some(1.0),
                },
            )
            .unwrap();
            assert!((0.0..=1.0).contains(&v));
            sum_n += v;
        }
        let mean_n = sum_n / n as f64;
        // E[Z | 0 <= Z <= 1] = (phi(0) - phi(1)) / (Phi(1) - Phi(0)) ~ 0.45986
        assert!((mean_n - 0.46).abs() < 0.03, "mean_n={mean_n}");

        // Zero mass for uniform outside [0, 1]
        let mut s = DrawStream::new(1, 0, 0);
        assert_eq!(
            sample_random(
                &mut s,
                RandomKind::Uniform,
                None,
                Limits {
                    low: Some(2.0),
                    high: Some(3.0),
                },
            ),
            Err(SampleError::ZeroMass)
        );
    }

    #[test]
    fn random_step_curve_with_limits_matches_exact_conditional_weights() {
        // Step curve: [0, 0.7] -> 0 (mass 0.7), (0.7, 0.9] -> 1 (mass 0.2), (0.9, 1] -> 2 (mass 0.1)
        let pts = [[0.0, 0.0], [0.7, 1.0], [0.9, 2.0]];
        let n = 6000;
        let mut c1 = 0;
        let mut c2 = 0;
        for i in 0..n {
            let mut s = DrawStream::new(7, i, 0);
            let v = sample_random(
                &mut s,
                RandomKind::Uniform,
                Some((&pts, CurveKind::Step)),
                Limits {
                    low: Some(1.0),
                    high: Some(2.0),
                },
            )
            .unwrap();
            if v == 1.0 {
                c1 += 1;
            } else if v == 2.0 {
                c2 += 1;
            } else {
                panic!("unexpected value {v}");
            }
        }
        // Conditional P(1 | in [1,2]) = 0.2 / 0.3 = 2/3
        let frac1 = c1 as f64 / (c1 + c2) as f64;
        assert!((frac1 - 2.0 / 3.0).abs() < 0.03, "frac1={frac1}");

        // Zero mass when limits miss all step outputs
        let mut s = DrawStream::new(7, 0, 0);
        assert_eq!(
            sample_random(
                &mut s,
                RandomKind::Uniform,
                Some((&pts, CurveKind::Step)),
                Limits {
                    low: Some(3.0),
                    high: Some(4.0),
                },
            ),
            Err(SampleError::ZeroMass)
        );
    }

    #[test]
    fn random_normal_with_linear_curve_includes_flat_outer_regions() {
        // Curve [0=10, 1=20]: x <= 0 maps to 10 (mass 0.5), x >= 1 maps to 20 (mass ~0.1587)
        let pts = [[0.0, 10.0], [1.0, 20.0]];
        let n = 4000;
        let mut count_10 = 0;
        for i in 0..n {
            let mut s = DrawStream::new(123, i, 0);
            let v = sample_random(
                &mut s,
                RandomKind::Normal,
                Some((&pts, CurveKind::Linear)),
                Limits {
                    low: Some(10.0),
                    high: Some(15.0),
                },
            )
            .unwrap();
            assert!((10.0..=15.0).contains(&v));
            if v == 10.0 {
                count_10 += 1;
            }
        }
        // P(x <= 0) = 0.5; P(0 < x <= 0.5) = Phi(0.5) - 0.5 ~ 0.1915; conditional ~ 0.723
        let frac_10 = count_10 as f64 / n as f64;
        assert!((frac_10 - 0.723).abs() < 0.03, "frac_10={frac_10}");
    }

    #[test]
    fn random_normal_far_tail_limits_sample_without_cancellation() {
        for i in 0..200 {
            let mut s = DrawStream::new(55, i, 0);
            let hi = sample_random(
                &mut s,
                RandomKind::Normal,
                None,
                Limits {
                    low: Some(9.0),
                    high: Some(10.0),
                },
            )
            .expect("far upper tail");
            assert!((9.0..=10.0).contains(&hi), "hi={hi}");

            let lo = sample_random(
                &mut s,
                RandomKind::Normal,
                None,
                Limits {
                    low: Some(-10.0),
                    high: Some(-9.0),
                },
            )
            .expect("far lower tail");
            assert!((-10.0..=-9.0).contains(&lo), "lo={lo}");
        }
    }

    #[test]
    fn poisson_moments_and_truncation() {
        let n = 4000;
        let mut sum = 0.0;
        for i in 0..n {
            let mut s = DrawStream::new(55, i, 0);
            sum += sample_poisson(&mut s, 4.5, Limits::default()).unwrap();
        }
        let mean = sum / n as f64;
        assert!((mean - 4.5).abs() < 0.15, "mean={mean}");

        for i in 0..500 {
            let mut s = DrawStream::new(55, i, 1);
            let v = sample_poisson(
                &mut s,
                4.5,
                Limits {
                    low: Some(2.0),
                    high: Some(6.0),
                },
            )
            .unwrap();
            assert!((2.0..=6.0).contains(&v) && v.fract() == 0.0);
        }

        let mut s = DrawStream::new(1, 0, 0);
        assert_eq!(
            sample_poisson(&mut s, -1.0, Limits::default()),
            Err(SampleError::InvalidParameter)
        );
        assert_eq!(
            sample_poisson(
                &mut s,
                0.0,
                Limits {
                    low: Some(1.0),
                    high: Some(2.0),
                },
            ),
            Err(SampleError::ZeroMass)
        );
    }

    #[test]
    fn binomial_moments_and_truncation() {
        let n_draws = 4000;
        let mut sum = 0.0;
        for i in 0..n_draws {
            let mut s = DrawStream::new(77, i, 0);
            sum += sample_binomial(&mut s, 20.0, 0.3, Limits::default()).unwrap();
        }
        let mean = sum / n_draws as f64;
        assert!((mean - 6.0).abs() < 0.15, "mean={mean}");

        for i in 0..500 {
            let mut s = DrawStream::new(77, i, 1);
            let v = sample_binomial(
                &mut s,
                20.0,
                0.3,
                Limits {
                    low: Some(4.0),
                    high: Some(8.0),
                },
            )
            .unwrap();
            assert!((4.0..=8.0).contains(&v) && v.fract() == 0.0);
        }

        let mut s = DrawStream::new(1, 0, 0);
        assert_eq!(
            sample_binomial(&mut s, 3.5, 0.5, Limits::default()),
            Err(SampleError::InvalidParameter)
        );
        assert_eq!(
            sample_binomial(
                &mut s,
                5.0,
                0.5,
                Limits {
                    low: Some(6.0),
                    high: Some(10.0),
                },
            ),
            Err(SampleError::ZeroMass)
        );
    }

    #[test]
    fn gamma_moments_and_truncation() {
        let n_draws = 4000;
        let mut sum = 0.0;
        for i in 0..n_draws {
            let mut s = DrawStream::new(88, i, 0);
            sum += sample_gamma(&mut s, 2.5, 3.0, Limits::default()).unwrap();
        }
        let mean = sum / n_draws as f64;
        assert!((mean - 7.5).abs() < 0.3, "mean={mean}");

        for i in 0..500 {
            let mut s = DrawStream::new(88, i, 1);
            let v = sample_gamma(
                &mut s,
                2.5,
                3.0,
                Limits {
                    low: Some(5.0),
                    high: Some(10.0),
                },
            )
            .unwrap();
            assert!((5.0..=10.0).contains(&v));
        }

        let mut s = DrawStream::new(1, 0, 0);
        assert_eq!(
            sample_gamma(&mut s, 0.0, 1.0, Limits::default()),
            Err(SampleError::InvalidParameter)
        );
        assert_eq!(
            sample_gamma(
                &mut s,
                2.0,
                1.0,
                Limits {
                    low: Some(-5.0),
                    high: Some(-1.0),
                },
            ),
            Err(SampleError::ZeroMass)
        );
    }

    #[test]
    fn large_poisson_gamma_and_binomial_cdfs_converge() {
        let cases = [
            (poisson_cdf(1_000, 1_000.0), 0.508409367168506),
            (poisson_cdf(10_000, 10_000.0), 0.5026595812190077),
            (poisson_cdf(100_000, 100_000.0), 0.5008410430993401),
            (poisson_cdf(1_000_000, 1_000_000.0), 0.5002659614862837),
            (gamma_p(10_000.0, 10_000.0), 0.5013298083399552),
            (gamma_p(50_000.0, 50_000.0), 0.5005947081047933),
            (gamma_p(100_000.0, 100_000.0), 0.5004205221103651),
            (binomial_cdf(500, 1_000, 0.5), 0.5126125090891801),
            (binomial_cdf(50_000, 100_000, 0.5), 0.5012615631070979),
            (binomial_cdf(500_000, 1_000_000, 0.5), 0.5003989421806672),
        ];
        for (actual, expected) in cases {
            assert!(
                (actual - expected).abs() < 1e-6,
                "CDF {actual} differs from {expected}"
            );
        }
    }
}
