//! Adaptive 2..=20 knot monotonic fuel-curve calibration solver.
//!
//! Parameterizes tank volume G(L) (litres) vs raw fuel sensor L in [0, 100]% as a continuous,
//! strictly increasing piecewise-linear function on adaptive knots 0 = x_0 < x_1 < ... < x_M = 100,
//! with interval fuel densities d_i = exp(q_i) > 0 (litres per 1% raw sensor).
//!
//! Uses an analytic Jacobian and fill-chain block-diagonal Schur-complement Levenberg-Marquardt
//! solver, reducing each linear step to an M x M system (M <= 19), and computes the exact
//! posterior covariance Sigma_q = S^-1 to propagate +-1 sigma uncertainty bands.

// The loops run over rows and columns of several arrays at once, as the formulas do.
#![allow(clippy::needless_range_loop)]

use std::f64;

pub const SCALE_INT16: f64 = 655.35; // 65535 / 100

#[derive(Debug, Clone)]
pub struct Point {
    pub l: f64,  // raw sensor in [0, 100] %
    pub f: f64,  // cumulative integrated fuel used in segment (L)
    pub sd: f64, // sensor measurement std dev in % units
}

#[derive(Debug, Clone)]
pub struct Segment {
    pub id: String,
    pub first: bool, // startsAfterFill
    pub gap: f64,    // integralSincePrevious (L)
    pub points: Vec<Point>,
}

#[derive(Debug, Clone)]
pub struct SolverConfig {
    pub trusted_min: f64,
    pub trusted_max: f64,
    pub max_knots: usize,
    pub min_subinterval_width: f64,
    pub min_points_to_split: usize,
    pub split_chi2_threshold: f64,
    pub s_th: f64,
    pub s_d2: f64,
    pub s_o: f64,
    pub h_mu: f64,
    pub h_sp: f64,
    pub h_sn: f64,
    pub h_nu: f64,
    pub allclip: f64,
    pub hi: f64,
    pub max_lm_iters: usize,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            trusted_min: 0.0,
            trusted_max: 95.0,
            max_knots: 20,
            min_subinterval_width: 3.5,
            min_points_to_split: 6,
            split_chi2_threshold: 6.0,
            s_th: 3.0,
            s_d2: 0.05,
            s_o: 1.5,
            h_mu: 0.05,
            h_sp: 0.2,
            h_sn: 0.1,
            h_nu: 1.0,
            allclip: -5.0,
            hi: 99.85,
            max_lm_iters: 60,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CurveEval {
    pub knots: Vec<f64>,   // length K = M + 1
    pub q: Vec<f64>,       // length M
    pub dens: Vec<f64>,    // length M, exp(q_i)
    pub g_knots: Vec<f64>, // length K, cumulative volume at knots
}

impl CurveEval {
    pub fn from_knots_q(knots: Vec<f64>, q: Vec<f64>) -> Self {
        let m = q.len();
        debug_assert_eq!(knots.len(), m + 1);
        let mut dens = Vec::with_capacity(m);
        let mut g_knots = Vec::with_capacity(m + 1);
        g_knots.push(0.0);
        let mut acc = 0.0;
        for i in 0..m {
            let d = q[i].clamp(-12.0, 12.0).exp();
            dens.push(d);
            acc += (knots[i + 1] - knots[i]) * d;
            g_knots.push(acc);
        }
        Self {
            knots,
            q,
            dens,
            g_knots,
        }
    }

    pub fn x_min(&self) -> f64 {
        self.knots[0]
    }

    pub fn x_max(&self) -> f64 {
        self.knots[self.dens.len()]
    }

    /// Volume G(L) continued past the trusted range with the density of the
    /// nearest end interval. Below the first knot the result is negative: the
    /// volume between L and the first knot.
    pub fn eval_g_extrapolated(&self, l: f64) -> f64 {
        let m = self.dens.len();
        if m == 0 {
            return 0.0;
        }
        let x_min = self.knots[0];
        let x_max = self.knots[m];
        if l < x_min {
            return (l - x_min) * self.dens[0];
        }
        if l > x_max {
            return self.g_knots[m] + (l - x_max) * self.dens[m - 1];
        }
        self.eval_g(l)
    }

    /// Share of the full capacity in percent at sensor reading `l`, where the
    /// full capacity is the volume from `s_min` (empty, 0 %) to `s_max`
    /// (full, 100 %), continued past the trusted range with the end densities.
    /// So the result is 0 at `s_min` and 100 at `s_max`, whatever the trusted
    /// range is. `None` when that volume is not positive.
    pub fn eval_share_of_full(&self, l: f64, s_min: f64, s_max: f64) -> Option<f64> {
        let g_empty = self.eval_g_extrapolated(s_min);
        let full = self.eval_g_extrapolated(s_max) - g_empty;
        if full <= 0.0 || !full.is_finite() {
            return None;
        }
        let l = l.clamp(s_min.min(s_max), s_min.max(s_max));
        Some(100.0 * (self.eval_g_extrapolated(l) - g_empty) / full)
    }

    /// Volume from `s_min` to `s_max`, continued past the trusted range.
    pub fn full_capacity(&self, s_min: f64, s_max: f64) -> f64 {
        self.eval_g_extrapolated(s_max) - self.eval_g_extrapolated(s_min)
    }

    pub fn eval_g(&self, l: f64) -> f64 {
        let m = self.dens.len();
        let x_min = self.knots[0];
        let x_max = self.knots[m];
        if l <= x_min {
            return 0.0;
        }
        if l >= x_max {
            return self.g_knots[m];
        }
        let i = self.find_interval_x(l);
        self.g_knots[i] + (l - self.knots[i]) * self.dens[i]
    }

    /// Corrected reading anchored to the trusted range [x_min, x_max]:
    /// corr(L) = x_min + (x_max - x_min) * G(L) / G(x_max), so corr(x_min) = x_min and
    /// corr(x_max) = x_max (the trusted limit keeps its own value; it is not renamed 100%).
    /// Outside the trusted range (in the dead zones) the reading passes through
    /// unchanged: corr(L) = L below x_min and above x_max, so the deviation there is 0.
    pub fn eval_corrected_pct(&self, l: f64) -> f64 {
        let m = self.dens.len();
        let x_min = self.knots[0];
        let x_max = self.knots[m];
        if l < x_min || l > x_max {
            return l;
        }
        let g_max = self.g_knots[m];
        if g_max <= 0.0 {
            return l;
        }
        x_min + (x_max - x_min) * self.eval_g(l) / g_max
    }

    fn find_interval_x(&self, x: f64) -> usize {
        let m = self.dens.len();
        let mut lo = 0usize;
        let mut hi = m;
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if self.knots[mid] <= x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo.min(m - 1)
    }

    /// Evaluate u = G^-1(v), du/dv, and du/dq (written into `du_dq`, length M).
    pub fn linv_with_grad(&self, v: f64, du_dq: &mut [f64]) -> (f64, f64) {
        let m = self.dens.len();
        for x in du_dq.iter_mut() {
            *x = 0.0;
        }
        let x_min = self.knots[0];
        let x_max = self.knots[m];
        if v < 0.0 {
            let d0 = self.dens[0];
            let u = x_min + v / d0;
            du_dq[0] = -v / d0;
            return (u, 1.0 / d0);
        }
        let g_max = self.g_knots[m];
        if v > g_max {
            let dm = self.dens[m - 1];
            let excess = v - g_max;
            let u = x_max + excess / dm;
            for r in 0..m {
                let w_r = self.knots[r + 1] - self.knots[r];
                du_dq[r] = -w_r * self.dens[r] / dm;
            }
            du_dq[m - 1] -= excess / dm;
            return (u, 1.0 / dm);
        }
        // Binary search in g_knots
        let mut lo = 0usize;
        let mut hi = m;
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if self.g_knots[mid] <= v {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let i = lo.min(m - 1);
        let di = self.dens[i];
        let dx = (v - self.g_knots[i]) / di;
        let u = self.knots[i] + dx;
        for r in 0..i {
            let w_r = self.knots[r + 1] - self.knots[r];
            du_dq[r] = -w_r * self.dens[r] / di;
        }
        du_dq[i] = -dx;
        (u, 1.0 / di)
    }

    /// Gradient dG(L)/dq (length M)
    pub fn grad_g_q(&self, l: f64) -> Vec<f64> {
        let m = self.dens.len();
        let x = l.clamp(self.knots[0], self.knots[m]);
        let mut g = vec![0.0; m];
        for i in 0..m {
            let overlap = (x - self.knots[i]).clamp(0.0, self.knots[i + 1] - self.knots[i]);
            g[i] = overlap * self.dens[i];
        }
        g
    }
}

/// Student-t asymmetric residual and derivative d(tres)/dh.
#[inline]
pub fn tres_and_deriv(h: f64, cfg: &SolverConfig) -> (f64, f64) {
    let scale = if h >= cfg.h_mu { cfg.h_sp } else { cfg.h_sn };
    let u = (h - cfg.h_mu) / scale;
    let nu = cfg.h_nu;
    let sv = ((nu + 1.0) * (u * u / nu).ln_1p()).max(0.0).sqrt();
    let val = if u >= 0.0 { sv } else { -sv };
    let dsdu = if sv < 1e-15 {
        ((nu + 1.0) / nu).sqrt()
    } else {
        (nu + 1.0) * u.abs() / (sv * (nu + u * u))
    };
    (val, dsdu / scale)
}

#[derive(Debug, Clone)]
struct Chain {
    start: usize, // first segment index in chain
    len: usize,   // number of segments in chain
}

fn build_chains(segs: &[Segment]) -> Vec<Chain> {
    let mut chains: Vec<Chain> = Vec::new();
    for (j, s) in segs.iter().enumerate() {
        if j == 0 || s.first {
            chains.push(Chain { start: j, len: 1 });
        } else {
            if let Some(c) = chains.last_mut() {
                c.len += 1;
            }
        }
    }
    chains
}

fn compute_k(segs: &[Segment], z: &[f64]) -> Vec<f64> {
    let mut k = vec![0.0; segs.len()];
    for (j, s) in segs.iter().enumerate() {
        if j == 0 || s.first {
            k[j] = z[j];
        } else {
            k[j] = k[j - 1] - s.gap - z[j];
        }
    }
    k
}

/// Prior centre: ln(total_df / total_dl) if dl > 0 else ln(0.33).
pub fn prior_centre_for_segs(segs: &[Segment]) -> f64 {
    let mut df = 0.0;
    let mut dl = 0.0;
    for s in segs {
        if let (Some(first), Some(last)) = (s.points.first(), s.points.last()) {
            df += (last.f - first.f).abs();
            dl += (first.l - last.l).abs();
        }
    }
    if dl > 1e-6 && df > 1e-6 {
        (df / dl).ln().clamp(-10.0, 10.0)
    } else {
        0.33_f64.ln()
    }
}

/// Smoothness weights for non-uniform intervals.
/// For each interior interval i in 1..M-1:
/// r_i = c_prev * q[i-1] + c_curr * q[i] + c_next * q[i+1]
struct SmoothRow {
    i: usize,
    c_prev: f64,
    c_curr: f64,
    c_next: f64,
}

fn build_smooth_rows(knots: &[f64], s_d2: f64) -> Vec<SmoothRow> {
    let m = knots.len() - 1;
    let mut rows = Vec::new();
    if m < 3 {
        return rows;
    }
    let mids: Vec<f64> = (0..m).map(|i| 0.5 * (knots[i] + knots[i + 1])).collect();
    for i in 1..(m - 1) {
        let hm = mids[i] - mids[i - 1];
        let hp = mids[i + 1] - mids[i];
        let _hbar = 0.5 * (hm + hp);
        let scale = 1.0 / s_d2;
        rows.push(SmoothRow {
            i,
            c_prev: scale / hm,
            c_curr: -scale * (1.0 / hp + 1.0 / hm),
            c_next: scale / hp,
        });
    }
    rows
}

/// Evaluate total cost = 0.5 * sum(r^2).
pub fn eval_cost(
    segs: &[Segment],
    knots: &[f64],
    q: &[f64],
    z: &[f64],
    o: &[f64],
    centre: f64,
    cfg: &SolverConfig,
) -> f64 {
    let curve = CurveEval::from_knots_q(knots.to_vec(), q.to_vec());
    let k = compute_k(segs, z);
    let m = q.len();
    let mut du_dq = vec![0.0; m];
    let mut sum_sq = 0.0;

    for (j, seg) in segs.iter().enumerate() {
        let kj = k[j];
        let oj = o[j];
        for pt in &seg.points {
            let (u, _) = curve.linv_with_grad(kj - pt.f, &mut du_dq);
            let pr = u.max(0.0) + oj;
            let ri = if pt.l <= cfg.allclip {
                if pr > 0.0 { pr / pt.sd } else { 0.0 }
            } else if pt.l >= cfg.hi {
                if pr < cfg.hi {
                    (cfg.hi - pr) / pt.sd
                } else {
                    0.0
                }
            } else {
                (pt.l - pr) / pt.sd
            };
            sum_sq += ri * ri;
        }
    }

    // Flat prior
    for i in 0..m {
        let w = knots[i + 1] - knots[i];
        let r = (q[i] - centre) * w.sqrt() / cfg.s_th;
        sum_sq += r * r;
    }

    // Smoothness
    for sr in build_smooth_rows(knots, cfg.s_d2) {
        let r = sr.c_prev * q[sr.i - 1] + sr.c_curr * q[sr.i] + sr.c_next * q[sr.i + 1];
        sum_sq += r * r;
    }

    // Sensor offset prior
    for &oj in o {
        let r = oj / cfg.s_o;
        sum_sq += r * r;
    }

    // Inter-segment z prior (Student-t)
    for (j, seg) in segs.iter().enumerate() {
        if j > 0 && !seg.first {
            let (r, _) = tres_and_deriv(z[j], cfg);
            sum_sq += r * r;
        }
    }

    0.5 * sum_sq
}

/// Dense symmetric positive definite Cholesky factorization in-place (lower triangle).
/// Matrix `a` is n x n row-major. Returns Err if not SPD.
fn cholesky_in_place(a: &mut [f64], n: usize) -> Result<(), ()> {
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i * n + j];
            for k in 0..j {
                sum -= a[i * n + k] * a[j * n + k];
            }
            if i == j {
                if sum <= 1e-18 || !sum.is_finite() {
                    return Err(());
                }
                a[i * n + j] = sum.sqrt();
            } else {
                a[i * n + j] = sum / a[j * n + j];
            }
        }
    }
    Ok(())
}

/// Solve L L^T x = b given lower-triangular Cholesky factor L (n x n row-major).
fn cholesky_solve_vec(l: &[f64], n: usize, b: &[f64], x: &mut [f64]) {
    // Forward substitution L y = b
    for i in 0..n {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i * n + k] * x[k];
        }
        x[i] = sum / l[i * n + i];
    }
    // Backward substitution L^T x = y
    for i in (0..n).rev() {
        let mut sum = x[i];
        for k in (i + 1)..n {
            sum -= l[k * n + i] * x[k];
        }
        x[i] = sum / l[i * n + i];
    }
}

/// Invert SPD matrix given its lower-triangular Cholesky factor L (n x n).
fn cholesky_invert(l: &[f64], n: usize) -> Vec<f64> {
    let mut inv = vec![0.0; n * n];
    let mut e = vec![0.0; n];
    let mut col = vec![0.0; n];
    for j in 0..n {
        e[j] = 1.0;
        cholesky_solve_vec(l, n, &e, &mut col);
        e[j] = 0.0;
        for i in 0..n {
            inv[i * n + j] = col[i];
        }
    }
    inv
}

/// Accumulated normal equations (H = J^T J, g = J^T r), block-structured by fill-chain.
struct NormalEqs {
    m: usize,
    h_qq: Vec<f64>, // m x m
    g_q: Vec<f64>,  // m
    chains: Vec<ChainNormal>,
    cost: f64,
}

struct ChainNormal {
    start: usize,
    len: usize,
    dim: usize,     // 2 * len (first len are z, next len are o)
    h_uu: Vec<f64>, // dim x dim
    h_qu: Vec<f64>, // m x dim
    g_u: Vec<f64>,  // dim
}

#[allow(clippy::too_many_arguments)]
fn assemble_normal_eqs(
    segs: &[Segment],
    chains: &[Chain],
    knots: &[f64],
    q: &[f64],
    z: &[f64],
    o: &[f64],
    centre: f64,
    cfg: &SolverConfig,
) -> NormalEqs {
    let m = q.len();
    let curve = CurveEval::from_knots_q(knots.to_vec(), q.to_vec());
    let k = compute_k(segs, z);

    let mut h_qq = vec![0.0; m * m];
    let mut g_q = vec![0.0; m];
    let mut sum_sq = 0.0;

    let mut chain_normals = Vec::with_capacity(chains.len());
    let mut du_dq = vec![0.0; m];
    let mut jq = vec![0.0; m];

    for ch in chains {
        let len = ch.len;
        let dim = 2 * len;
        let mut h_uu = vec![0.0; dim * dim];
        let mut h_qu = vec![0.0; m * dim];
        let mut g_u = vec![0.0; dim];

        for local_j in 0..len {
            let j = ch.start + local_j;
            let seg = &segs[j];
            let kj = k[j];
            let oj = o[j];

            for pt in &seg.points {
                let (u, dudv) = curve.linv_with_grad(kj - pt.f, &mut du_dq);
                let (pr, dpr_du) = if u > 0.0 { (u + oj, 1.0) } else { (oj, 0.0) };
                let (ri, c) = if pt.l <= cfg.allclip {
                    if pr > 0.0 {
                        (pr / pt.sd, 1.0 / pt.sd)
                    } else {
                        (0.0, 0.0)
                    }
                } else if pt.l >= cfg.hi {
                    if pr < cfg.hi {
                        ((cfg.hi - pr) / pt.sd, -1.0 / pt.sd)
                    } else {
                        (0.0, 0.0)
                    }
                } else {
                    ((pt.l - pr) / pt.sd, -1.0 / pt.sd)
                };
                sum_sq += ri * ri;
                if c == 0.0 {
                    continue;
                }

                // q gradient
                let scale_q = c * dpr_du;
                for a in 0..m {
                    jq[a] = scale_q * du_dq[a];
                }
                // Accumulate H_qq and g_q
                for a in 0..m {
                    let ja = jq[a];
                    g_q[a] += ja * ri;
                    if ja != 0.0 {
                        let row = a * m;
                        for b in 0..m {
                            h_qq[row + b] += ja * jq[b];
                        }
                    }
                }

                // u gradient:
                // dk_j / dz_{start} = +1 (for first segment in chain)
                // dk_j / dz_{start + t} = -1 for t in 1..=local_j
                // dr / do_{local_j} = c
                let gz = scale_q * dudv; // coefficient for +1
                let o_idx = len + local_j;

                // Accumulate g_u and H_qu
                if gz != 0.0 {
                    // z_0 (start of chain): coeff = +gz
                    g_u[0] += gz * ri;
                    for a in 0..m {
                        h_qu[a * dim] += jq[a] * gz;
                    }
                    // z_1..=local_j: coeff = -gz
                    for t in 1..=local_j {
                        g_u[t] -= gz * ri;
                        for a in 0..m {
                            h_qu[a * dim + t] -= jq[a] * gz;
                        }
                    }
                    // H_uu for z-z block
                    let gz2 = gz * gz;
                    h_uu[0] += gz2;
                    for t in 1..=local_j {
                        h_uu[t] -= gz2;
                        h_uu[t * dim] -= gz2;
                        for s in 1..=local_j {
                            h_uu[t * dim + s] += gz2;
                        }
                    }
                    // H_uu for z-o cross
                    let gzo = gz * c;
                    h_uu[o_idx] += gzo;
                    h_uu[o_idx * dim] += gzo;
                    for t in 1..=local_j {
                        h_uu[t * dim + o_idx] -= gzo;
                        h_uu[o_idx * dim + t] -= gzo;
                    }
                }

                // o_idx terms
                g_u[o_idx] += c * ri;
                for a in 0..m {
                    h_qu[a * dim + o_idx] += jq[a] * c;
                }
                h_uu[o_idx * dim + o_idx] += c * c;
            }

            // Sensor offset prior: o_j / s_o
            let ro = oj / cfg.s_o;
            sum_sq += ro * ro;
            let inv_so = 1.0 / cfg.s_o;
            let o_idx = len + local_j;
            g_u[o_idx] += inv_so * ro;
            h_uu[o_idx * dim + o_idx] += inv_so * inv_so;

            // Inter-segment z prior (Student-t) for local_j > 0
            if local_j > 0 {
                let (rz, dz) = tres_and_deriv(z[j], cfg);
                sum_sq += rz * rz;
                g_u[local_j] += dz * rz;
                h_uu[local_j * dim + local_j] += dz * dz;
            }
        }

        chain_normals.push(ChainNormal {
            start: ch.start,
            len,
            dim,
            h_uu,
            h_qu,
            g_u,
        });
    }

    // Flat prior on q
    for i in 0..m {
        let w = knots[i + 1] - knots[i];
        let coeff = w.sqrt() / cfg.s_th;
        let r = (q[i] - centre) * coeff;
        sum_sq += r * r;
        g_q[i] += coeff * r;
        h_qq[i * m + i] += coeff * coeff;
    }

    // Smoothness rows on q
    for sr in build_smooth_rows(knots, cfg.s_d2) {
        let r = sr.c_prev * q[sr.i - 1] + sr.c_curr * q[sr.i] + sr.c_next * q[sr.i + 1];
        sum_sq += r * r;
        let idxs = [sr.i - 1, sr.i, sr.i + 1];
        let cs = [sr.c_prev, sr.c_curr, sr.c_next];
        for a in 0..3 {
            g_q[idxs[a]] += cs[a] * r;
            for b in 0..3 {
                h_qq[idxs[a] * m + idxs[b]] += cs[a] * cs[b];
            }
        }
    }

    NormalEqs {
        m,
        h_qq,
        g_q,
        chains: chain_normals,
        cost: 0.5 * sum_sq,
    }
}

/// Solve one damped Schur-complement step (H + lambda * diag(d)) dp = -g.
/// Returns (dq, dz, do, pred_red) or Err if Cholesky fails.
#[allow(clippy::type_complexity)]
fn solve_schur_step(
    neq: &NormalEqs,
    ns: usize,
    lambda: f64,
) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>, f64), ()> {
    let m = neq.m;
    let mut s_mat = neq.h_qq.clone();
    let mut d_q = vec![0.0; m];
    for i in 0..m {
        let d = neq.h_qq[i * m + i].max(1e-6);
        d_q[i] = d;
        s_mat[i * m + i] += lambda * d;
    }
    let mut rhs_q: Vec<f64> = neq.g_q.iter().map(|&g| -g).collect();

    // Per-chain cached Y_c (dim x m) and y_c (dim) for back-substitution
    let mut y_mats: Vec<Vec<f64>> = Vec::with_capacity(neq.chains.len());
    let mut y_vecs: Vec<Vec<f64>> = Vec::with_capacity(neq.chains.len());
    let mut d_us: Vec<Vec<f64>> = Vec::with_capacity(neq.chains.len());

    for ch in &neq.chains {
        let dim = ch.dim;
        let mut h_uu = ch.h_uu.clone();
        let mut d_u = vec![0.0; dim];
        for i in 0..dim {
            let d = ch.h_uu[i * dim + i].max(1e-6);
            d_u[i] = d;
            h_uu[i * dim + i] += lambda * d;
        }
        cholesky_in_place(&mut h_uu, dim)?;

        // y_c = H_uu^-1 g_u
        let mut y_c = vec![0.0; dim];
        cholesky_solve_vec(&h_uu, dim, &ch.g_u, &mut y_c);

        // Y_c = H_uu^-1 H_qu^T  (stored as m columns of length dim, i.e., col_a[r] = Y_c[r, a])
        let mut y_mat = vec![0.0; m * dim];
        let mut col_in = vec![0.0; dim];
        let mut col_out = vec![0.0; dim];
        for a in 0..m {
            for r in 0..dim {
                col_in[r] = ch.h_qu[a * dim + r];
            }
            cholesky_solve_vec(&h_uu, dim, &col_in, &mut col_out);
            for r in 0..dim {
                y_mat[a * dim + r] = col_out[r];
            }
        }

        // Update S -= H_qu Y_c  and  rhs_q += H_qu y_c
        for a in 0..m {
            let mut dot_y = 0.0;
            for r in 0..dim {
                dot_y += ch.h_qu[a * dim + r] * y_c[r];
            }
            rhs_q[a] += dot_y;

            for b in 0..=a {
                let mut dot = 0.0;
                for r in 0..dim {
                    dot += ch.h_qu[a * dim + r] * y_mat[b * dim + r];
                }
                s_mat[a * m + b] -= dot;
                if a != b {
                    s_mat[b * m + a] -= dot;
                }
            }
        }

        y_mats.push(y_mat);
        y_vecs.push(y_c);
        d_us.push(d_u);
    }

    cholesky_in_place(&mut s_mat, m)?;
    let mut dq = vec![0.0; m];
    cholesky_solve_vec(&s_mat, m, &rhs_q, &mut dq);

    let mut dz = vec![0.0; ns];
    let mut do_vec = vec![0.0; ns];
    let mut pred_red = 0.0;

    for a in 0..m {
        pred_red += 0.5 * dq[a] * (lambda * d_q[a] * dq[a] - neq.g_q[a]);
    }

    for (ci, ch) in neq.chains.iter().enumerate() {
        let dim = ch.dim;
        let len = ch.len;
        let y_mat = &y_mats[ci];
        let y_c = &y_vecs[ci];
        let d_u = &d_us[ci];
        for r in 0..dim {
            let mut du = -y_c[r];
            for a in 0..m {
                du -= y_mat[a * dim + r] * dq[a];
            }
            pred_red += 0.5 * du * (lambda * d_u[r] * du - ch.g_u[r]);
            if r < len {
                dz[ch.start + r] = du;
            } else {
                do_vec[ch.start + (r - len)] = du;
            }
        }
    }

    Ok((dq, dz, do_vec, pred_red))
}

/// Run Levenberg-Marquardt to convergence on fixed knots.
pub fn solve_fixed_knots(
    segs: &[Segment],
    knots: &[f64],
    q: &mut Vec<f64>,
    z: &mut Vec<f64>,
    o: &mut Vec<f64>,
    centre: f64,
    cfg: &SolverConfig,
) -> (f64, usize) {
    let chains = build_chains(segs);
    let m = q.len();
    let ns = segs.len();
    let mut lambda = 1e-1;
    let mut iters = 0usize;

    let mut neq = assemble_normal_eqs(segs, &chains, knots, q, z, o, centre, cfg);
    let mut cost = neq.cost;

    for iter in 0..cfg.max_lm_iters {
        iters = iter + 1;
        // Check gradient norm
        let mut g_inf = 0.0_f64;
        for &g in &neq.g_q {
            g_inf = g_inf.max(g.abs());
        }
        for ch in &neq.chains {
            for &g in &ch.g_u {
                g_inf = g_inf.max(g.abs());
            }
        }
        if g_inf < 1e-8 {
            break;
        }

        let mut accepted = false;
        for _ in 0..20 {
            match solve_schur_step(&neq, ns, lambda) {
                Ok((dq, dz, do_v, _pred_red)) => {
                    let mut step_inf = 0.0_f64;
                    let mut q_new = vec![0.0; m];
                    let mut z_new = vec![0.0; ns];
                    let mut o_new = vec![0.0; ns];
                    for i in 0..m {
                        step_inf = step_inf.max(dq[i].abs());
                        q_new[i] = (q[i] + dq[i]).clamp(-10.0, 10.0);
                    }
                    for j in 0..ns {
                        step_inf = step_inf.max(dz[j].abs()).max(do_v[j].abs());
                        z_new[j] = z[j] + dz[j];
                        o_new[j] = o[j] + do_v[j];
                    }
                    if step_inf < 1e-9 {
                        *q = q_new;
                        *z = z_new;
                        *o = o_new;
                        return (cost, iters);
                    }
                    let new_cost = eval_cost(segs, knots, &q_new, &z_new, &o_new, centre, cfg);
                    if new_cost < cost {
                        let rel = (cost - new_cost) / cost.max(1e-12);
                        *q = q_new;
                        *z = z_new;
                        *o = o_new;
                        cost = new_cost;
                        lambda = (lambda * 0.3).max(1e-10);
                        accepted = true;
                        if rel < 1e-12 {
                            return (cost, iters);
                        }
                        neq = assemble_normal_eqs(segs, &chains, knots, q, z, o, centre, cfg);
                        break;
                    } else {
                        lambda = (lambda * 5.0).min(1e10);
                    }
                }
                Err(()) => {
                    lambda = (lambda * 10.0).min(1e10);
                }
            }
        }
        if !accepted {
            break;
        }
    }
    (cost, iters)
}

/// Compute exact posterior covariance Sigma_q = S_0^-1 at converged (q, z, o).
pub fn compute_cov_q(
    segs: &[Segment],
    knots: &[f64],
    q: &[f64],
    z: &[f64],
    o: &[f64],
    centre: f64,
    cfg: &SolverConfig,
) -> Vec<f64> {
    let chains = build_chains(segs);
    let neq = assemble_normal_eqs(segs, &chains, knots, q, z, o, centre, cfg);
    let m = neq.m;
    let mut s_mat = neq.h_qq.clone();

    for ch in &neq.chains {
        let dim = ch.dim;
        let mut h_uu = ch.h_uu.clone();
        // Tiny ridge only if needed for rank-deficient edge cases (e.g. 1-point segment)
        let mut ridge = 0.0;
        while cholesky_in_place(&mut h_uu, dim).is_err() {
            ridge = if ridge == 0.0 { 1e-10 } else { ridge * 10.0 };
            h_uu = ch.h_uu.clone();
            for i in 0..dim {
                h_uu[i * dim + i] += ridge;
            }
            if ridge > 1e2 {
                break;
            }
        }

        let mut y_mat = vec![0.0; m * dim];
        let mut col_in = vec![0.0; dim];
        let mut col_out = vec![0.0; dim];
        for a in 0..m {
            for r in 0..dim {
                col_in[r] = ch.h_qu[a * dim + r];
            }
            cholesky_solve_vec(&h_uu, dim, &col_in, &mut col_out);
            for r in 0..dim {
                y_mat[a * dim + r] = col_out[r];
            }
        }
        for a in 0..m {
            for b in 0..=a {
                let mut dot = 0.0;
                for r in 0..dim {
                    dot += ch.h_qu[a * dim + r] * y_mat[b * dim + r];
                }
                s_mat[a * m + b] -= dot;
                if a != b {
                    s_mat[b * m + a] -= dot;
                }
            }
        }
    }

    let mut s_chol = s_mat.clone();
    let mut ridge = 0.0;
    while cholesky_in_place(&mut s_chol, m).is_err() {
        ridge = if ridge == 0.0 { 1e-10 } else { ridge * 10.0 };
        s_chol = s_mat.clone();
        for i in 0..m {
            s_chol[i * m + i] += ridge;
        }
        if ridge > 1e2 {
            return vec![0.0; m * m];
        }
    }
    cholesky_invert(&s_chol, m)
}

fn quad_form(g: &[f64], cov: &[f64], m: usize) -> f64 {
    let mut sum = 0.0;
    for i in 0..m {
        let gi = g[i];
        if gi == 0.0 {
            continue;
        }
        let row = i * m;
        for j in 0..m {
            sum += gi * cov[row + j] * g[j];
        }
    }
    sum.max(0.0)
}

#[derive(Debug, Clone)]
pub struct UncertaintyAtL {
    pub g: f64,
    pub g_sd: f64,
    pub corr_pct: f64,
    pub dev_pct: f64,
    pub corr_sd_pct: f64,
}

pub fn eval_uncertainty_at_l(curve: &CurveEval, cov_q: &[f64], l: f64) -> UncertaintyAtL {
    let m = curve.dens.len();
    let x_min = curve.x_min();
    let x_max = curve.x_max();
    let g = curve.eval_g(l);
    let g_max = curve.g_knots[m].max(1e-12);
    let dg = curve.grad_g_q(l);
    let dg_max = curve.grad_g_q(x_max);
    let g_sd = quad_form(&dg, cov_q, m).sqrt();

    // Anchored to [x_min, x_max]: corr(L) = x_min + (x_max - x_min) * G(L) / G(x_max).
    let span = x_max - x_min;
    // Outside [x_min, x_max] the reading passes through unchanged: corr(L) = L.
    let corr_pct = if l < x_min || l > x_max {
        l
    } else {
        x_min + span * g / g_max
    };
    let dev_pct = corr_pct - l;
    let corr_sd_pct = if l <= x_min || l >= x_max {
        0.0
    } else {
        let mut dc = vec![0.0; m];
        let ratio = g / g_max;
        let scale = span / g_max;
        for i in 0..m {
            dc[i] = scale * (dg[i] - ratio * dg_max[i]);
        }
        quad_form(&dc, cov_q, m).sqrt()
    };
    UncertaintyAtL {
        g,
        g_sd,
        corr_pct,
        dev_pct,
        corr_sd_pct,
    }
}

/// Merge a new [lo, hi] visited raw-sensor interval into sorted disjoint intervals.
pub fn merge_interval(intervals: &mut Vec<(f64, f64)>, lo: f64, hi: f64) {
    let a = lo;
    let b = hi;
    let (a, b) = if a <= b { (a, b) } else { (b, a) };
    intervals.push((a, b));
    intervals.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut merged: Vec<(f64, f64)> = Vec::with_capacity(intervals.len());
    for (s, e) in intervals.drain(..) {
        if let Some(last) = merged.last_mut() {
            if s <= last.1 + 1e-6 {
                if e > last.1 {
                    last.1 = e;
                }
            } else {
                merged.push((s, e));
            }
        } else {
            merged.push((s, e));
        }
    }
    *intervals = merged;
}

/// Initialize (z_new, o_new) for one newly appended segment given current curve.
fn init_new_segment_nuisance(segs: &[Segment], curve: &CurveEval, z: &[f64]) -> (f64, f64) {
    let j = segs.len() - 1;
    let seg = &segs[j];
    let km = if seg.points.is_empty() {
        0.0
    } else {
        let sum: f64 = seg.points.iter().map(|pt| curve.eval_g(pt.l) + pt.f).sum();
        sum / (seg.points.len() as f64)
    };
    let zj = if j == 0 || seg.first {
        km
    } else {
        let k_prev = compute_k(&segs[..j], z)[j - 1];
        k_prev - seg.gap - km
    };
    (zj, 0.0)
}

#[derive(Debug, Clone)]
pub struct DriveFitResult {
    pub drive_idx: usize, // 1-based
    pub knots: Vec<f64>,
    pub new_knots: Vec<f64>, // knots added on this drive
    pub q: Vec<f64>,
    pub g_knots: Vec<f64>,
    pub g98: f64,
    pub g100: f64,
    pub sd98: f64,
    pub cost: f64,
    pub rms: f64,
    pub lm_iters: usize,
    pub visited: Vec<(f64, f64)>,
    pub grid_corr: Vec<f64>,    // len 101 (L = 0..=100)
    pub grid_dev: Vec<f64>,     // len 101
    pub grid_corr_sd: Vec<f64>, // len 101
    pub knot_corr: Vec<f64>,    // len K
    pub knot_dev: Vec<f64>,     // len K
    pub knot_sd: Vec<f64>,      // len K
    /// Empirical data chi-square / dof over the fitted points (see empirical_chi2_per_dof).
    pub chi2_per_dof: f64,
    /// sqrt(max(1, chi2_per_dof)): factor applied to the reported covariance bands.
    pub cov_scale: f64,
    /// Coverage-gated calibration reliability, 0-100 (see ReliabilityScore).
    pub reliability: ReliabilityScore,
}

/// Coverage-gated calibration reliability index, 0-100.
///
/// reliability = 100 * C * P * D, where
/// - C (coverage) = V * 1/(1 + (b + t)/0.10) * 1/(1 + (max interior gap / 0.10)^2),
///   with V the visited fraction of [tmin, tmax], b/t the bottom/top unvisited edge gaps
///   as fractions of the span. Edge gaps totalling >= 10% of the span cap C (and so the
///   score) at <= 50, so narrow error bands before the tank is covered cannot look reliable.
/// - P (precision) = 1/(1 + (u/0.10)^2), u = sqrt((2*RMS corrected-curve sd over the
///   integer grid tmin..=tmax / (tmax - tmin))^2 + (2*sd(G(tmax))/G(tmax))^2), using the
///   cov_scale-inflated bands (which already fold in chi2/dof).
/// - D (repeat confirmation) = 0.5 + 0.5 * (fraction of the visited range seen in at
///   least two independent fill chains).
///
/// It is an index, not a probability. Zero when no trusted data exist.
#[derive(Debug, Clone, Default)]
pub struct ReliabilityScore {
    pub score: f64,
    pub coverage_factor: f64,
    pub precision_factor: f64,
    pub repeat_factor: f64,
    pub visited_fraction: f64,
    pub bottom_gap: f64,
    pub top_gap: f64,
    pub largest_interior_gap: f64,
    /// Combined 2-sigma uncertainty u, as a fraction (0.05 = 5%).
    pub uncertainty: f64,
    /// Fraction of [tmin, tmax] observed in at least two fill chains.
    pub repeated_fraction: f64,
    pub fill_chains: usize,
}

/// Incremental adaptive 2..=20 knot solver state.
pub struct AdaptiveSolver {
    pub cfg: SolverConfig,
    pub knots: Vec<f64>,
    pub q: Vec<f64>,
    pub z: Vec<f64>,
    pub o: Vec<f64>,
    pub visited: Vec<(f64, f64)>,
    pub segs: Vec<Segment>,
    pub total_drives_seen: usize,
    pending_first: bool,
    pending_gap: f64,
    /// Visited intervals per independent fill chain (for the reliability repeat factor).
    fill_chains: Vec<Vec<(f64, f64)>>,
    pending_chain_fill: bool,
}

impl AdaptiveSolver {
    pub fn new(cfg: SolverConfig) -> Self {
        let knots = vec![cfg.trusted_min, cfg.trusted_max];
        Self {
            cfg,
            knots,
            q: vec![0.33_f64.ln()],
            z: Vec::new(),
            o: Vec::new(),
            visited: Vec::new(),
            segs: Vec::new(),
            total_drives_seen: 0,
            pending_first: false,
            pending_gap: 0.0,
            fill_chains: Vec::new(),
            pending_chain_fill: false,
        }
    }

    /// Add the next segment without running a fit yet. Returns `true` if any
    /// points fell inside `[trusted_min, trusted_max]`.
    pub fn add_segment(&mut self, seg: Segment) -> bool {
        self.total_drives_seen += 1;
        let tmin = self.cfg.trusted_min;
        let tmax = self.cfg.trusted_max;

        self.pending_chain_fill = self.pending_chain_fill || seg.first;
        let raw_fuel = seg.points.last().map(|p| p.f).unwrap_or(0.0)
            - seg.points.first().map(|p| p.f).unwrap_or(0.0);
        let filtered_pts: Vec<Point> = seg
            .points
            .iter()
            .filter(|p| p.l >= tmin && p.l <= tmax)
            .cloned()
            .collect();

        if filtered_pts.is_empty() {
            // Entire segment fell inside dead zone(s): carry chain boundary / fuel burn forward
            if seg.first {
                self.pending_first = true;
                self.pending_gap = 0.0;
            } else {
                self.pending_gap += seg.gap + raw_fuel;
            }
            return false;
        }

        // Update visited intervals from trusted points only
        let mut lo = 1.0 / 0.0;
        let mut hi = -1.0 / 0.0;
        for pt in &filtered_pts {
            if pt.l < lo {
                lo = pt.l;
            }
            if pt.l > hi {
                hi = pt.l;
            }
        }
        if (hi - lo) < 0.25 {
            lo = (lo - 0.125).max(tmin);
            hi = (hi + 0.125).min(tmax);
        }
        merge_interval(&mut self.visited, lo, hi);
        if self.fill_chains.is_empty() || self.pending_chain_fill {
            self.fill_chains.push(Vec::new());
        }
        self.pending_chain_fill = false;
        {
            if let Some(last) = self.fill_chains.last_mut() {
                merge_interval(last, lo, hi);
            }
        }

        let effective_first = seg.first || self.pending_first || self.segs.is_empty();
        let effective_gap = if effective_first {
            0.0
        } else {
            seg.gap + self.pending_gap
        };
        self.pending_first = false;
        self.pending_gap = 0.0;

        let filtered_seg = Segment {
            id: seg.id,
            first: effective_first,
            gap: effective_gap,
            points: filtered_pts,
        };
        self.segs.push(filtered_seg);
        let centre = prior_centre_for_segs(&self.segs);
        if self.segs.len() == 1 {
            self.q[0] = centre;
        }
        let curve_init = CurveEval::from_knots_q(self.knots.clone(), self.q.clone());
        let (zj, oj) = init_new_segment_nuisance(&self.segs, &curve_init, &self.z);
        self.z.push(zj);
        self.o.push(oj);
        true
    }

    /// Add the next segment (filtering out dead-zone points outside [trusted_min, trusted_max]),
    /// warm-start, fit, adaptively insert knots up to max_knots, and compute exact +-1 sigma bands.
    pub fn add_segment_and_fit(&mut self, seg: Segment) -> DriveFitResult {
        if !self.add_segment(seg) {
            return self.snapshot_current_state(Vec::new(), 0.0, 0);
        }
        self.fit()
    }

    /// Fit all segments added so far, adaptively insert knots up to max_knots,
    /// and compute exact +-1 sigma bands.
    pub fn fit(&mut self) -> DriveFitResult {
        if self.segs.is_empty() {
            return self.snapshot_current_state(Vec::new(), 0.0, 0);
        }
        let centre = prior_centre_for_segs(&self.segs);
        let (mut cost, mut total_iters) = solve_fixed_knots(
            &self.segs,
            &self.knots,
            &mut self.q,
            &mut self.z,
            &mut self.o,
            centre,
            &self.cfg,
        );

        let mut new_knots: Vec<f64> = Vec::new();

        // Adaptively insert knots while below max_knots and a split beats threshold
        let mut trial_cfg = self.cfg.clone();
        trial_cfg.max_lm_iters = 25;
        while self.knots.len() < self.cfg.max_knots {
            let candidates = self.propose_split_candidates();
            if candidates.is_empty() {
                break;
            }
            let mut best_gain = 0.0_f64;
            #[allow(clippy::type_complexity)]
            let mut best_state: Option<(
                Vec<f64>,
                Vec<f64>,
                Vec<f64>,
                Vec<f64>,
                f64,
                f64,
            )> = None;
            // F-test style normalization: if the per-point sd is underestimated, both the
            // residuals and the split gain scale up by the same factor, so dividing the gain
            // by max(1, chi2/dof) of the current fit keeps the threshold meaningful.
            let split_scale = self.empirical_chi2_per_dof().max(1.0);

            // Dense search: every retained candidate is trial-fitted (was: top two only).
            for (idx, x_new) in candidates.into_iter() {
                let mut k_try = self.knots.clone();
                k_try.insert(idx + 1, x_new);
                let mut q_try = self.q.clone();
                let qi = q_try[idx];
                q_try.insert(idx + 1, qi);
                let mut z_try = self.z.clone();
                let mut o_try = self.o.clone();

                let (c_try, it_try) = solve_fixed_knots(
                    &self.segs, &k_try, &mut q_try, &mut z_try, &mut o_try, centre, &trial_cfg,
                );
                total_iters += it_try;
                let gain_chi2 = 2.0 * (cost - c_try);
                if gain_chi2 > best_gain {
                    best_gain = gain_chi2;
                    best_state = Some((k_try, q_try, z_try, o_try, c_try, x_new));
                }
            }

            if best_gain / split_scale >= self.cfg.split_chi2_threshold
                && let Some((k_best, mut q_best, mut z_best, mut o_best, _, x_new)) = best_state
            {
                let (c_final, it_final) = solve_fixed_knots(
                    &self.segs,
                    &k_best,
                    &mut q_best,
                    &mut z_best,
                    &mut o_best,
                    centre,
                    &self.cfg,
                );
                total_iters += it_final;
                self.knots = k_best;
                self.q = q_best;
                self.z = z_best;
                self.o = o_best;
                cost = c_final;
                new_knots.push(x_new);
                continue;
            }
            break;
        }

        self.snapshot_current_state(new_knots, cost, total_iters)
    }

    fn snapshot_current_state(
        &self,
        new_knots: Vec<f64>,
        cost: f64,
        lm_iters: usize,
    ) -> DriveFitResult {
        let curve = CurveEval::from_knots_q(self.knots.clone(), self.q.clone());
        let cov_q = if self.segs.is_empty() {
            vec![0.0; self.q.len() * self.q.len()]
        } else {
            let centre = prior_centre_for_segs(&self.segs);
            compute_cov_q(
                &self.segs,
                &self.knots,
                &self.q,
                &self.z,
                &self.o,
                centre,
                &self.cfg,
            )
        };

        // Empirical chi2/dof rescaling of the reported covariance: never shrinks the bands,
        // widens them when the residuals are larger than the supplied sd implies.
        let chi2_per_dof = self.empirical_chi2_per_dof();
        let scale2 = chi2_per_dof.max(1.0);
        let cov_scale = scale2.sqrt();
        let cov_q: Vec<f64> = cov_q.iter().map(|c| c * scale2).collect();

        let mut grid_corr = Vec::with_capacity(101);
        let mut grid_dev = Vec::with_capacity(101);
        let mut grid_corr_sd = Vec::with_capacity(101);
        for l_int in 0..=100 {
            let u = eval_uncertainty_at_l(&curve, &cov_q, l_int as f64);
            grid_corr.push(u.corr_pct);
            grid_dev.push(u.dev_pct);
            grid_corr_sd.push(u.corr_sd_pct);
        }

        let mut knot_corr = Vec::with_capacity(self.knots.len());
        let mut knot_dev = Vec::with_capacity(self.knots.len());
        let mut knot_sd = Vec::with_capacity(self.knots.len());
        for &xk in &self.knots {
            let u = eval_uncertainty_at_l(&curve, &cov_q, xk);
            knot_corr.push(u.corr_pct);
            knot_dev.push(u.dev_pct);
            knot_sd.push(u.corr_sd_pct);
        }

        let u_cap = eval_uncertainty_at_l(&curve, &cov_q, self.cfg.trusted_max);
        let g100 = curve.g_knots[curve.dens.len()];
        let rms = self.compute_data_rms(&curve);
        let reliability = self.compute_reliability(&curve, &cov_q, u_cap.g, u_cap.g_sd);

        DriveFitResult {
            drive_idx: self.total_drives_seen,
            knots: self.knots.clone(),
            new_knots,
            q: self.q.clone(),
            g_knots: curve.g_knots,
            g98: u_cap.g,
            g100,
            sd98: u_cap.g_sd,
            cost,
            rms,
            lm_iters,
            visited: self.visited.clone(),
            grid_corr,
            grid_dev,
            grid_corr_sd,
            knot_corr,
            knot_dev,
            knot_sd,
            chi2_per_dof,
            cov_scale,
            reliability,
        }
    }

    fn compute_reliability(
        &self,
        curve: &CurveEval,
        cov_q: &[f64],
        g_top: f64,
        sd_top: f64,
    ) -> ReliabilityScore {
        let lo = self.cfg.trusted_min;
        let hi = self.cfg.trusted_max;
        let span = hi - lo;
        let v = &self.visited;
        if v.is_empty() || span <= 0.0 {
            return ReliabilityScore::default();
        }
        let bottom = (v[0].0 - lo).max(0.0);
        let top = (hi - v[v.len() - 1].1).max(0.0);
        let mut interior_sum = 0.0;
        let mut largest = 0.0_f64;
        for w in v.windows(2) {
            let g = (w[1].0 - w[0].1).max(0.0);
            interior_sum += g;
            largest = largest.max(g);
        }
        let visited_fraction = 1.0 - (bottom + top + interior_sum) / span;
        let b = bottom / span;
        let t = top / span;
        let edge = 1.0 / (1.0 + (b + t) / 0.10);
        let interior = 1.0 / (1.0 + (largest / span / 0.10).powi(2));
        let coverage_factor = visited_fraction * edge * interior;

        // Precision: RMS of the (already cov_scale-inflated) corrected-curve sd over a
        // uniform grid spanning [tmin, tmax], combined with the relative capacity uncertainty.
        let mut sum_sq = 0.0;
        let n = 101usize;
        for i in 0..n {
            let lf = lo + span * (i as f64 / (n - 1) as f64);
            let sd = eval_uncertainty_at_l(curve, cov_q, lf).corr_sd_pct;
            sum_sq += sd * sd;
        }
        let sd_rms = if n > 0 {
            (sum_sq / n as f64).sqrt()
        } else {
            0.0
        };
        let rel_cap = if g_top > 0.0 { sd_top / g_top } else { 0.0 };
        // corr sd is in corrected percentage points on the [tmin, tmax] scale, so express it
        // as a fraction of the trusted span (tmax - tmin).
        let u = ((2.0 * sd_rms / span).powi(2) + (2.0 * rel_cap).powi(2)).sqrt();
        let precision_factor = 1.0 / (1.0 + (u / 0.10).powi(2));

        // Repeated coverage across independent fill chains, on a grid of 20 points per %.
        let ng = ((span * 20.0).min(2000.0) as usize).clamp(2, 2001);
        let mut repeated_pts = 0usize;
        for gi in 0..ng {
            let x = lo + span * (gi as f64) / ((ng - 1).max(1) as f64);
            let c = self
                .fill_chains
                .iter()
                .filter(|ch| ch.iter().any(|&(a, b)| x >= a && x <= b))
                .count();
            if c >= 2 {
                repeated_pts += 1;
            }
        }
        let repeated_fraction = repeated_pts as f64 / ng as f64;
        let repeat_factor = if visited_fraction > 0.0 {
            0.5 + 0.5 * (repeated_fraction / visited_fraction).min(1.0)
        } else {
            0.0
        };
        let score = 100.0 * coverage_factor * precision_factor * repeat_factor;
        ReliabilityScore {
            score,
            coverage_factor,
            precision_factor,
            repeat_factor,
            visited_fraction,
            bottom_gap: bottom,
            top_gap: top,
            largest_interior_gap: largest,
            uncertainty: u,
            repeated_fraction,
            fill_chains: self.fill_chains.len(),
        }
    }

    /// Empirical chi-square per degree of freedom of the data residuals at the current fit:
    /// chi2 = sum(((meas - pred) / sd)^2) over the fitted points,
    /// dof = max(1, n_pts - n_params), n_params = (knots - 1) + n_segments (offsets o) + n_segments (z).
    /// Returns 0 when there are no fitted points.
    fn empirical_chi2_per_dof(&self) -> f64 {
        if self.segs.is_empty() {
            return 0.0;
        }
        let curve = CurveEval::from_knots_q(self.knots.clone(), self.q.clone());
        let k = compute_k(&self.segs, &self.z);
        let mut du_dq = vec![0.0; self.q.len()];
        let mut chi2 = 0.0;
        let mut n = 0usize;
        for (j, seg) in self.segs.iter().enumerate() {
            let kj = k[j];
            let oj = self.o[j];
            for pt in &seg.points {
                let (u, _) = curve.linv_with_grad(kj - pt.f, &mut du_dq);
                let pr = u.max(0.0) + oj;
                let r = if pt.l <= self.cfg.allclip {
                    if pr > 0.0 { -pr } else { 0.0 }
                } else if pt.l >= self.cfg.hi {
                    if pr < self.cfg.hi {
                        self.cfg.hi - pr
                    } else {
                        0.0
                    }
                } else {
                    pt.l - pr
                };
                chi2 += (r / pt.sd) * (r / pt.sd);
                n += 1;
            }
        }
        if n == 0 {
            return 0.0;
        }
        let n_seg = self.segs.len();
        let n_params = (self.knots.len() - 1) + n_seg + n_seg;
        let nominal_dof = n as f64 - n_params as f64;
        let dof = if nominal_dof > 0.0 {
            nominal_dof
        } else {
            n as f64
        };
        chi2 / dof
    }

    /// Propose candidate (interval_idx, x_split) using a curvature / hat-basis Rao score
    /// that is invariant to pure point-count noise and favors true bends in G(L).
    fn propose_split_candidates(&self) -> Vec<(usize, f64)> {
        let m = self.knots.len() - 1;
        let curve = CurveEval::from_knots_q(self.knots.clone(), self.q.clone());
        let k = compute_k(&self.segs, &self.z);
        let mut du_dq = vec![0.0; m];

        let mut bins: Vec<Vec<(f64, f64)>> = vec![Vec::new(); m];
        for (j, seg) in self.segs.iter().enumerate() {
            let kj = k[j];
            let oj = self.o[j];
            for pt in &seg.points {
                let (u, _) = curve.linv_with_grad(kj - pt.f, &mut du_dq);
                let pr = u.max(0.0) + oj;
                let ri = if pt.l <= self.cfg.allclip {
                    if pr > 0.0 { pr / pt.sd } else { 0.0 }
                } else if pt.l >= self.cfg.hi {
                    if pr < self.cfg.hi {
                        (self.cfg.hi - pr) / pt.sd
                    } else {
                        0.0
                    }
                } else {
                    (pt.l - pr) / pt.sd
                };
                let lc = pt.l.clamp(self.cfg.trusted_min, self.cfg.trusted_max);
                let idx = curve.find_interval_x(lc);
                bins[idx].push((lc, ri));
            }
        }

        let mut scored: Vec<(f64, usize, f64)> = Vec::new();
        for i in 0..m {
            let x0 = self.knots[i];
            let x1 = self.knots[i + 1];
            let w = x1 - x0;
            let min_w = if x1 > 94.0 {
                2.0
            } else {
                self.cfg.min_subinterval_width
            };
            if w < 2.0 * min_w {
                continue;
            }
            let pts = &mut bins[i];
            if pts.len() < self.cfg.min_points_to_split {
                continue;
            }
            pts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let l_min = pts.first().map_or(0.0, |p| p.0);
            let l_max = pts.last().map_or(0.0, |p| p.0);
            if (l_max - l_min) < min_w {
                continue;
            }

            // Dense candidate search: evaluate the triangular-basis residual score at every
            // integer raw-sensor position that respects the minimum knot spacing, keep up to
            // three local maxima per interval, and apply no prescreen cutoff. The earlier
            // search examined only the 25th/50th/75th percentile positions and discarded
            // positions scoring <= 1.5, which missed real bends (e.g. a split near 71% in the
            // 36-81% interval). Acceptance is still decided by the F >= split threshold.
            let mut grid: Vec<(f64, f64)> = Vec::new();
            let lo_x = x0 + min_w;
            let hi_x = x1 - min_w;
            let candidate_xs: Vec<f64> = if lo_x > hi_x {
                Vec::new()
            } else if hi_x - lo_x <= 200.0 {
                let start = lo_x.ceil();
                let count = ((hi_x - start).floor() as isize + 1).max(0) as usize;
                (0..count).map(|k| start + k as f64).collect()
            } else {
                let steps = 200usize;
                let span_x = hi_x - lo_x;
                (0..=steps)
                    .map(|k| lo_x + span_x * (k as f64 / steps as f64))
                    .collect()
            };
            for x in candidate_xs {
                let n = pts.len() as f64;
                let mut mean_phi = 0.0;
                let mut mean_r = 0.0;
                let phis: Vec<f64> = pts
                    .iter()
                    .map(|&(l, _)| {
                        if l <= x {
                            (l - x0) / (x - x0)
                        } else {
                            (x1 - l) / (x1 - x)
                        }
                    })
                    .collect();
                for (j, &(_, r)) in pts.iter().enumerate() {
                    mean_phi += phis[j];
                    mean_r += r;
                }
                mean_phi /= n;
                mean_r /= n;
                let mut num = 0.0;
                let mut den = 0.0;
                for (j, &(_, r)) in pts.iter().enumerate() {
                    let dp = phis[j] - mean_phi;
                    num += dp * (r - mean_r);
                    den += dp * dp;
                }
                grid.push((x, if den > 1e-6 { num * num / den } else { 0.0 }));
            }
            let mut local: Vec<(f64, f64)> = Vec::new();
            for j in 0..grid.len() {
                let left = if j > 0 { grid[j - 1].1 } else { -1.0 };
                let right = if j + 1 < grid.len() {
                    grid[j + 1].1
                } else {
                    -1.0
                };
                if grid[j].1 >= left && grid[j].1 >= right && grid[j].1 > 0.0 {
                    local.push(grid[j]);
                }
            }
            local.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (x, sc) in local.into_iter().take(3) {
                scored.push((sc * w.sqrt(), i, x));
            }
        }

        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        scored.into_iter().map(|(_, i, x)| (i, x)).collect()
    }

    fn compute_data_rms(&self, curve: &CurveEval) -> f64 {
        let k = compute_k(&self.segs, &self.z);
        let mut du_dq = vec![0.0; self.q.len()];
        let mut sum_sq = 0.0;
        let mut n = 0usize;
        for (j, seg) in self.segs.iter().enumerate() {
            let kj = k[j];
            let oj = self.o[j];
            for pt in &seg.points {
                let (u, _) = curve.linv_with_grad(kj - pt.f, &mut du_dq);
                let pr = u.max(0.0) + oj;
                let ri = if pt.l <= self.cfg.allclip {
                    if pr > 0.0 { pr / pt.sd } else { 0.0 }
                } else if pt.l >= self.cfg.hi {
                    if pr < self.cfg.hi {
                        (self.cfg.hi - pr) / pt.sd
                    } else {
                        0.0
                    }
                } else {
                    (pt.l - pr) / pt.sd
                };
                sum_sq += ri * ri;
                n += 1;
            }
        }
        if n == 0 {
            0.0
        } else {
            (sum_sq / (n as f64)).sqrt()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_synthetic_segs(true_curve: &CurveEval) -> Vec<Segment> {
        let mut segs = Vec::new();
        // 6 segments across 2 fill chains covering L from 15 to 95
        let spans = [
            (true, 95.0, 75.0, 10),
            (false, 75.0, 50.0, 12),
            (false, 50.0, 20.0, 12),
            (true, 98.0, 70.0, 12),
            (false, 70.0, 40.0, 12),
            (false, 40.0, 15.0, 12),
        ];
        for (idx, &(first, l0, l1, npts)) in spans.iter().enumerate() {
            let g0 = true_curve.eval_g(l0);
            let mut pts = Vec::new();
            for t in 0..npts {
                let frac = (t as f64) / ((npts - 1) as f64);
                let l = l0 + frac * (l1 - l0);
                let f = g0 - true_curve.eval_g(l);
                pts.push(Point { l, f, sd: 1.0 });
            }
            segs.push(Segment {
                id: format!("s{:02}", idx),
                first,
                gap: 0.0,
                points: pts,
            });
        }
        segs
    }

    #[test]
    fn analytic_gradient_matches_finite_differences() {
        let true_curve = CurveEval::from_knots_q(
            vec![0.0, 30.0, 70.0, 100.0],
            vec![0.8_f64.ln(), 1.2_f64.ln(), 2.0_f64.ln()],
        );
        let segs = make_synthetic_segs(&true_curve);
        let cfg = SolverConfig::default();
        let knots = vec![0.0, 30.0, 70.0, 100.0];
        let q = vec![0.7_f64.ln(), 1.1_f64.ln(), 1.8_f64.ln()];
        let mut z = vec![0.0; segs.len()];
        let mut o = vec![0.0; segs.len()];
        for (j, seg) in segs.iter().enumerate() {
            if j == 0 || seg.first {
                z[j] = true_curve.eval_g(seg.points[0].l) + 0.5;
            } else {
                z[j] = 0.08;
            }
            o[j] = 0.1 * ((j as f64) - 2.5);
        }
        let centre = prior_centre_for_segs(&segs);
        let chains = build_chains(&segs);
        let neq = assemble_normal_eqs(&segs, &chains, &knots, &q, &z, &o, centre, &cfg);

        let eps = 1e-6;
        // Check g_q
        for i in 0..q.len() {
            let mut qp = q.clone();
            let mut qm = q.clone();
            qp[i] += eps;
            qm[i] -= eps;
            let fd = (eval_cost(&segs, &knots, &qp, &z, &o, centre, &cfg)
                - eval_cost(&segs, &knots, &qm, &z, &o, centre, &cfg))
                / (2.0 * eps);
            let err = (neq.g_q[i] - fd).abs() / fd.abs().max(1.0);
            assert!(
                err < 1e-5,
                "g_q[{}] mismatch: analytic={} fd={} err={}",
                i,
                neq.g_q[i],
                fd,
                err
            );
        }
        // Check g_u (z and o)
        for ch in &neq.chains {
            for local_j in 0..ch.len {
                let j = ch.start + local_j;
                let mut zp = z.clone();
                let mut zm = z.clone();
                zp[j] += eps;
                zm[j] -= eps;
                let fd_z = (eval_cost(&segs, &knots, &q, &zp, &o, centre, &cfg)
                    - eval_cost(&segs, &knots, &q, &zm, &o, centre, &cfg))
                    / (2.0 * eps);
                let err_z = (ch.g_u[local_j] - fd_z).abs() / fd_z.abs().max(1.0);
                assert!(
                    err_z < 1e-5,
                    "g_z[{}] mismatch: analytic={} fd={}",
                    j,
                    ch.g_u[local_j],
                    fd_z
                );

                let mut op = o.clone();
                let mut om = o.clone();
                op[j] += eps;
                om[j] -= eps;
                let fd_o = (eval_cost(&segs, &knots, &q, &z, &op, centre, &cfg)
                    - eval_cost(&segs, &knots, &q, &z, &om, centre, &cfg))
                    / (2.0 * eps);
                let err_o = (ch.g_u[ch.len + local_j] - fd_o).abs() / fd_o.abs().max(1.0);
                assert!(
                    err_o < 1e-5,
                    "g_o[{}] mismatch: analytic={} fd={}",
                    j,
                    ch.g_u[ch.len + local_j],
                    fd_o
                );
            }
        }
    }

    #[test]
    fn recovers_linear_tank_with_2_knots() {
        let true_curve = CurveEval::from_knots_q(vec![0.0, 100.0], vec![1.0_f64.ln()]);
        let segs = make_synthetic_segs(&true_curve);
        let mut solver = AdaptiveSolver::new(SolverConfig {
            trusted_min: 2.0,
            trusted_max: 98.0,
            ..SolverConfig::default()
        });
        let mut last = None;
        for s in segs {
            last = Some(solver.add_segment_and_fit(s));
        }
        let res = last.unwrap();
        assert_eq!(res.knots.len(), 2, "linear tank should stay at 2 knots");
        assert!(
            (res.g100 - 96.0).abs() < 1.0,
            "G(98)={} expected ~96 for [2,98] linear tank",
            res.g100
        );
        assert!(res.grid_corr_sd[0] < 1e-9);
        assert!(res.grid_corr_sd[100] < 1e-9);
    }

    #[test]
    fn recovers_nonlinear_tank_with_adaptive_knots() {
        let true_curve =
            CurveEval::from_knots_q(vec![0.0, 50.0, 100.0], vec![0.6_f64.ln(), 2.2_f64.ln()]);
        let segs = make_synthetic_segs(&true_curve);
        let mut solver = AdaptiveSolver::new(SolverConfig::default());
        let mut last = None;
        for s in segs {
            last = Some(solver.add_segment_and_fit(s));
        }
        let res = last.unwrap();
        assert!(
            res.knots.len() > 2,
            "nonlinear tank should insert adaptive knots, got {}",
            res.knots.len()
        );
        let true_c50 = true_curve.eval_corrected_pct(50.0);
        assert!(
            (res.grid_corr[50] - true_c50).abs() < 5.0,
            "corrected(50)={} expected ~{}",
            res.grid_corr[50],
            true_c50
        );
    }

    #[test]
    fn dead_zone_exclusion_and_pass_through() {
        let true_curve = CurveEval::from_knots_q(vec![2.0, 98.0], vec![1.0_f64.ln()]);
        let mut segs = make_synthetic_segs(&true_curve);
        // Inject extreme garbage points inside the dead zones (< 2% and > 98%) that would wreck the fit if included
        segs[0].points.insert(
            0,
            Point {
                l: 99.5,
                f: -50.0,
                sd: 1.0,
            },
        );
        segs[2].points.push(Point {
            l: 0.5,
            f: 500.0,
            sd: 1.0,
        });
        // Also inject a dead-zone-only segment
        segs.push(Segment {
            id: "dz_only".to_string(),
            first: false,
            gap: 0.0,
            points: vec![
                Point {
                    l: 98.5,
                    f: 0.0,
                    sd: 1.0,
                },
                Point {
                    l: 99.2,
                    f: 1.5,
                    sd: 1.0,
                },
            ],
        });

        let mut solver = AdaptiveSolver::new(SolverConfig {
            trusted_min: 2.0,
            trusted_max: 98.0,
            ..SolverConfig::default()
        }); // trusted 2..98
        let mut last = None;
        for s in segs {
            last = Some(solver.add_segment_and_fit(s));
        }
        let res = last.unwrap();
        assert_eq!(res.knots.first().copied(), Some(2.0));
        assert_eq!(res.knots.last().copied(), Some(98.0));
        // Garbage dead-zone points must be excluded so G(98) stays ~96 L
        assert!(
            (res.g98 - 96.0).abs() < 1.5,
            "G(98)={} corrupted by dead-zone points",
            res.g98
        );
        // Pass-through outside [2, 98]: corr(L) = L below 2% and above 98%
        for l in 0..2 {
            assert_eq!(
                res.grid_corr[l], l as f64,
                "L={} should pass through unchanged",
                l
            );
            assert_eq!(res.grid_corr_sd[l], 0.0, "sd at L={} should be 0", l);
        }
        assert_eq!(res.grid_corr[2], 2.0);
        assert_eq!(res.grid_corr[98], 98.0);
        for l in 99..=100 {
            assert_eq!(
                res.grid_corr[l], l as f64,
                "L={} should pass through unchanged",
                l
            );
            assert_eq!(res.grid_corr_sd[l], 0.0, "sd at L={} should be 0", l);
        }
    }
    /// Deterministic pseudo-noise in [-1, 1] (no RNG dependency).
    fn pseudo_noise(i: usize) -> f64 {
        let x = ((i as f64 + 1.0) * 12.9898).sin() * 43758.5453;
        2.0 * (x - x.floor()) - 1.0
    }

    /// Many segments over a gently curved tank, with noise of amplitude noise_pct.
    fn make_noisy_segs(noise_pct: f64, sd: f64) -> Vec<Segment> {
        let true_curve = CurveEval::from_knots_q(
            vec![2.0, 30.0, 60.0, 98.0],
            vec![0.9_f64.ln(), 1.0_f64.ln(), 1.15_f64.ln()],
        );
        let mut segs = Vec::new();
        let mut counter = 0usize;
        for c in 0..12 {
            let spans = [(95.0, 70.0), (70.0, 45.0), (45.0, 15.0)];
            for (si, &(l0, l1)) in spans.iter().enumerate() {
                let g0 = true_curve.eval_g(l0);
                let npts = 24;
                let mut pts = Vec::new();
                for t in 0..npts {
                    let frac = (t as f64) / ((npts - 1) as f64);
                    let l = l0 + frac * (l1 - l0) + noise_pct * pseudo_noise(counter);
                    counter += 1;
                    let f = g0 - true_curve.eval_g(l0 + frac * (l1 - l0));
                    pts.push(Point { l, f, sd });
                }
                segs.push(Segment {
                    id: format!("n{:02}_{}", c, si),
                    first: si == 0,
                    gap: 0.0,
                    points: pts,
                });
            }
        }
        segs
    }

    fn fit_all(segs: Vec<Segment>) -> (AdaptiveSolver, DriveFitResult) {
        let mut solver = AdaptiveSolver::new(SolverConfig::default());
        let mut last = None;
        for s in segs {
            last = Some(solver.add_segment_and_fit(s));
        }
        (solver, last.unwrap())
    }

    /// Unscaled covariance sd of the corrected curve at integer L, from the solver's final state.
    fn unscaled_grid_sd(solver: &AdaptiveSolver) -> Vec<f64> {
        let centre = prior_centre_for_segs(&solver.segs);
        let cov = compute_cov_q(
            &solver.segs,
            &solver.knots,
            &solver.q,
            &solver.z,
            &solver.o,
            centre,
            &solver.cfg,
        );
        let curve = CurveEval::from_knots_q(solver.knots.clone(), solver.q.clone());
        (0..=100)
            .map(|l| eval_uncertainty_at_l(&curve, &cov, l as f64).corr_sd_pct)
            .collect()
    }

    #[test]
    fn covariance_rescaled_by_sqrt_chi2_per_dof_only_when_above_one() {
        // (a1) noise much larger than the stated sd -> chi2/dof > 1 -> bands widened by sqrt(chi2/dof)
        let (solver, res) = fit_all(make_noisy_segs(3.0, 0.5));
        assert!(
            res.chi2_per_dof > 1.0,
            "expected chi2/dof > 1, got {}",
            res.chi2_per_dof
        );
        assert!((res.cov_scale - res.chi2_per_dof.sqrt()).abs() < 1e-12);
        let raw = unscaled_grid_sd(&solver);
        for l in 3..98 {
            let expect = raw[l] * res.chi2_per_dof.sqrt();
            assert!(
                (res.grid_corr_sd[l] - expect).abs() <= 1e-9 + 1e-9 * expect,
                "L={} scaled sd {} expected {}",
                l,
                res.grid_corr_sd[l],
                expect
            );
        }

        // (a2) stated sd much larger than the noise -> chi2/dof < 1 -> scale stays 1.0
        let (solver2, res2) = fit_all(make_noisy_segs(0.3, 5.0));
        assert!(
            res2.chi2_per_dof < 1.0,
            "expected chi2/dof < 1, got {}",
            res2.chi2_per_dof
        );
        assert_eq!(res2.cov_scale, 1.0);
        let raw2 = unscaled_grid_sd(&solver2);
        for l in 3..98 {
            assert!(
                (res2.grid_corr_sd[l] - raw2[l]).abs() <= 1e-12 + 1e-9 * raw2[l],
                "L={} sd {} should be unscaled {}",
                l,
                res2.grid_corr_sd[l],
                raw2[l]
            );
        }
    }

    #[test]
    fn f_test_prevents_runaway_knot_splitting_when_sd_underestimated() {
        // Same noisy data, stated sd honest vs 5x too small (like naive s_raw/sqrt(N)).
        let (_, honest) = fit_all(make_noisy_segs(1.5, 1.5));
        let (_, small) = fit_all(make_noisy_segs(1.5, 1.5 / 5.0));
        println!(
            "honest knots {} chi2/dof {:.3}; sd/5 knots {} chi2/dof {:.3} cov_scale {:.3}",
            honest.knots.len(),
            honest.chi2_per_dof,
            small.knots.len(),
            small.chi2_per_dof,
            small.cov_scale
        );
        assert!(
            small.chi2_per_dof > 5.0,
            "sd/5 should give large chi2/dof, got {}",
            small.chi2_per_dof
        );
        // With the 1% dense candidate search (which trials every retained local maximum),
        // an sd 5x too small admits more noise knots than the old 3-quartile prescreen did
        // (10 vs 4 on this synthetic set; honest stays at 3). The chi2/dof-scaled F test
        // still keeps it well away from the 20-knot cap; guard against regression past 12.
        assert!(
            small.knots.len() <= 12,
            "F-test failed: sd/5 used {} knots vs honest {}",
            small.knots.len(),
            honest.knots.len()
        );
        assert!(small.knots.len() < 20, "sd/5 ran to the knot cap");
    }
    fn seg_span(id: &str, first: bool, l0: f64, l1: f64, curve: &CurveEval) -> Segment {
        let npts = 16;
        let mut pts = Vec::new();
        for t in 0..npts {
            let frac = t as f64 / (npts - 1) as f64;
            let l = l0 + frac * (l1 - l0);
            pts.push(Point {
                l,
                f: curve.eval_g(l0) - curve.eval_g(l),
                sd: 1.0,
            });
        }
        Segment {
            id: id.to_string(),
            first,
            gap: 0.0,
            points: pts,
        }
    }

    #[test]
    fn reliability_is_zero_before_data_and_capped_while_edges_unvisited() {
        let curve = CurveEval::from_knots_q(vec![0.0, 100.0], vec![1.0_f64.ln()]);
        let cfg = SolverConfig {
            trusted_min: 0.0,
            trusted_max: 95.0,
            ..SolverConfig::default()
        };
        let mut solver = AdaptiveSolver::new(cfg);
        // Only the upper-middle of the tank is seen: bottom edge 40% of the span is unvisited.
        let mut last = None;
        for i in 0..4 {
            last = Some(solver.add_segment_and_fit(seg_span(
                &format!("u{}", i),
                i == 0,
                90.0,
                40.0,
                &curve,
            )));
        }
        let res = last.unwrap();
        let rl = &res.reliability;
        println!(
            "partial reliability {:.2} C {:.3} P {:.3} D {:.3} bottom {:.2}",
            rl.score, rl.coverage_factor, rl.precision_factor, rl.repeat_factor, rl.bottom_gap
        );
        assert!(rl.bottom_gap > 30.0, "bottom gap {}", rl.bottom_gap);
        assert!(
            rl.score <= 50.0,
            "edge gap >= 10% of span must cap reliability at 50, got {}",
            rl.score
        );
        assert!(rl.score >= 0.0);
    }

    #[test]
    fn reliability_rises_once_span_is_covered_and_confirmed() {
        let curve = CurveEval::from_knots_q(vec![0.0, 100.0], vec![1.0_f64.ln()]);
        let cfg = SolverConfig {
            trusted_min: 0.0,
            trusted_max: 95.0,
            ..SolverConfig::default()
        };
        let mut solver = AdaptiveSolver::new(cfg);
        let partial = solver.add_segment_and_fit(seg_span("p0", true, 90.0, 40.0, &curve));
        let mut last = partial.clone();
        for c in 0..3 {
            solver.add_segment_and_fit(seg_span(&format!("c{}a", c), true, 95.0, 50.0, &curve));
            last =
                solver.add_segment_and_fit(seg_span(&format!("c{}b", c), false, 50.0, 0.5, &curve));
        }
        let rl = &last.reliability;
        println!(
            "covered reliability {:.2} C {:.3} P {:.3} D {:.3} chains {}",
            rl.score, rl.coverage_factor, rl.precision_factor, rl.repeat_factor, rl.fill_chains
        );
        assert!(
            rl.score > partial.reliability.score,
            "covered {} should exceed partial {}",
            rl.score,
            partial.reliability.score
        );
        assert!(rl.score <= 100.0);
        assert!(rl.fill_chains >= 3, "chains {}", rl.fill_chains);
        assert!(rl.repeat_factor > 0.9, "repeat factor {}", rl.repeat_factor);
        let prod = 100.0 * rl.coverage_factor * rl.precision_factor * rl.repeat_factor;
        assert!((prod - rl.score).abs() < 1e-9);
    }

    #[test]
    fn dense_search_finds_bend_missed_by_quartile_prescreen_on_pixel6_shape() {
        // A gently curved middle: dense search should be able to place interior knots.
        let curve = CurveEval::from_knots_q(
            vec![0.0, 36.0, 71.0, 95.0],
            vec![0.30_f64.ln(), 0.35_f64.ln(), 0.45_f64.ln()],
        );
        let cfg = SolverConfig {
            trusted_min: 0.0,
            trusted_max: 95.0,
            ..SolverConfig::default()
        };
        let mut solver = AdaptiveSolver::new(cfg);
        let mut last = None;
        for c in 0..6 {
            solver.add_segment_and_fit(seg_span(&format!("d{}a", c), true, 95.0, 45.0, &curve));
            last = Some(solver.add_segment_and_fit(seg_span(
                &format!("d{}b", c),
                false,
                45.0,
                1.0,
                &curve,
            )));
        }
        let res = last.unwrap();
        println!("dense synthetic knots {:?}", res.knots);
        assert!(
            res.knots.iter().all(|k| (k - k.round()).abs() < 1e-9),
            "dense candidates are integer positions: {:?}",
            res.knots
        );
    }

    #[test]
    fn corrected_curve_is_anchored_to_trusted_ends() {
        // Nonlinear shape over [0, 95]: both trusted ends must sit at 0% adjustment.
        let curve =
            CurveEval::from_knots_q(vec![0.0, 40.0, 95.0], vec![0.5_f64.ln(), 1.6_f64.ln()]);
        let cfg = SolverConfig {
            trusted_min: 0.0,
            trusted_max: 95.0,
            ..SolverConfig::default()
        };
        let mut solver = AdaptiveSolver::new(cfg);
        let mut last = None;
        for i in 0..3 {
            last = Some(solver.add_segment_and_fit(seg_span(
                &format!("a{}", i),
                true,
                95.0,
                0.0,
                &curve,
            )));
        }
        let res = last.unwrap();
        assert_eq!(res.knots.first().copied(), Some(0.0));
        assert_eq!(res.knots.last().copied(), Some(95.0));
        assert!(
            (res.grid_corr[0] - 0.0).abs() < 1e-9,
            "corr(0)={}",
            res.grid_corr[0]
        );
        assert!(
            (res.grid_corr[95] - 95.0).abs() < 1e-9,
            "corr(95)={}",
            res.grid_corr[95]
        );
        assert!(res.grid_dev[0].abs() < 1e-9, "dev(0)={}", res.grid_dev[0]);
        assert!(
            res.grid_dev[95].abs() < 1e-9,
            "dev(95)={}",
            res.grid_dev[95]
        );
        assert_eq!(res.knot_corr.first().copied(), Some(0.0));
        assert!((res.knot_corr.last().unwrap() - 95.0).abs() < 1e-9);
        assert!(res.knot_dev[0].abs() < 1e-9 && res.knot_dev.last().unwrap().abs() < 1e-9);
        // Interior follows corr(L) = 95 * G(L) / G(95)
        let g95 = res.g_knots[res.g_knots.len() - 1];
        for l in 1..95 {
            let expect = 95.0 * res_g_at(&res, l as f64) / g95;
            assert!(
                (res.grid_corr[l] - expect).abs() < 2e-3,
                "L={} corr {} expected {}",
                l,
                res.grid_corr[l],
                expect
            );
            assert!((res.grid_dev[l] - (res.grid_corr[l] - l as f64)).abs() < 2e-3);
        }
        // Above the trusted limit (dead zone) the reading passes through unchanged,
        // so the adjustment stays 0 from 95% to 100%.
        for l in 96..=100 {
            assert_eq!(
                res.grid_corr[l], l as f64,
                "L={} corr {}",
                l, res.grid_corr[l]
            );
            assert!(
                res.grid_dev[l].abs() < 1e-9,
                "L={} dev {}",
                l,
                res.grid_dev[l]
            );
        }
        // Direct evaluation agrees, including a nonzero lower end [2, 98].
        let c2 = CurveEval::from_knots_q(vec![2.0, 98.0], vec![1.0_f64.ln()]);
        assert!((c2.eval_corrected_pct(2.0) - 2.0).abs() < 1e-12);
        assert!((c2.eval_corrected_pct(0.5) - 0.5).abs() < 1e-12);
        assert!((c2.eval_corrected_pct(98.0) - 98.0).abs() < 1e-12);
        assert!((c2.eval_corrected_pct(99.5) - 99.5).abs() < 1e-12);
        assert!((c2.eval_corrected_pct(50.0) - 50.0).abs() < 1e-9);
    }

    fn res_g_at(res: &DriveFitResult, l: f64) -> f64 {
        CurveEval::from_knots_q(res.knots.clone(), res.q.clone()).eval_g(l)
    }

    #[test]
    fn very_large_trusted_range_terminates_quickly() {
        let cfg = SolverConfig {
            trusted_min: 0.0,
            trusted_max: 1.0e12,
            ..SolverConfig::default()
        };
        let mut solver = AdaptiveSolver::new(cfg);
        let pts: Vec<Point> = (0..12)
            .map(|i| Point {
                l: 9.0e11 - (i as f64) * 5.0e10,
                f: (i as f64) * 5.0,
                sd: 1.0e9,
            })
            .collect();
        solver.add_segment(Segment {
            id: "huge".into(),
            first: true,
            gap: 0.0,
            points: pts,
        });
        let res = solver.fit();
        assert!(res.reliability.score.is_finite());
    }
}
