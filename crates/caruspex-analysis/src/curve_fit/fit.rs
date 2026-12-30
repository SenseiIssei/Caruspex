//! Unified, app-independent calibration curve solver and SVG chart renderer.
//!
//! Takes distilled observations (driving segments, settled stops, measured
//! steps, reference points) plus a curve configuration (including an explicit
//! trusted range parameter) and produces an `INTERP` lookup table, fit
//! diagnostics, reliability score, and optional SVG charts / convergence
//! animations. Has no dependency on the Tauri app, storage layer, or demo
//! simulator.

use std::fmt::Write as _;

use crate::curve_fit::observe::TrustedRange;
use crate::curve_fit::solver::{
    AdaptiveSolver, CurveEval, DriveFitResult, Point, ReliabilityScore, Segment, SolverConfig,
};

/// Monotonicity constraint for a calibrated curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Monotonic {
    Increasing,
    Decreasing,
    None,
}

/// Solver method to apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FitMethod {
    /// Pick the best method supported by the available observations.
    Auto,
    /// Two-point or weighted least-squares straight line from reference points.
    ReferenceLine,
    /// Use recorded reference points directly as `INTERP` knots.
    ReferencePoints,
    /// Chain measured step deltas into a curve.
    MeasuredSteps,
    /// Adaptive 2..=20 knot monotonic solver on integrated-rate driving data.
    IntegratedRate,
    /// Combine driving segments, settled stops, measured steps and reference points.
    Mixed,
}

impl FitMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::ReferenceLine => "reference_line",
            Self::ReferencePoints => "reference_points",
            Self::MeasuredSteps => "measured_steps",
            Self::IntegratedRate => "integrated_rate",
            Self::Mixed => "mixed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(Self::Auto),
            "reference_line" => Some(Self::ReferenceLine),
            "reference_points" => Some(Self::ReferencePoints),
            "measured_steps" => Some(Self::MeasuredSteps),
            "integrated_rate" => Some(Self::IntegratedRate),
            "mixed" => Some(Self::Mixed),
            _ => None,
        }
    }
}

/// Direct reference point `(x, y_obs, sigma)`.
#[derive(Debug, Clone, PartialEq)]
pub struct AnchorObs {
    pub x: f64,
    pub y_obs: f64,
    pub sigma: f64,
}

/// Measured step delta `(x_start, x_end, delta_obs, sigma)`.
#[derive(Debug, Clone, PartialEq)]
pub struct StepObs {
    pub x_start: f64,
    pub x_end: f64,
    pub delta_obs: f64,
    pub sigma: f64,
}

/// One distilled driving segment (blocks while moving >= 5 km/h).
#[derive(Debug, Clone)]
pub struct DrivingObs {
    pub id: String,
    pub starts_after_jump: bool,
    pub gap: f64,
    pub points: Vec<Point>,
}

/// One settled-stop observation stored alongside moving data.
#[derive(Debug, Clone, PartialEq)]
pub struct StopObs {
    pub drive: u64,
    pub x: f64,
    pub sd_x: f64,
    pub integral: Option<f64>,
}

/// Complete, pure-data input to `solve_curve`.
#[derive(Debug, Clone)]
pub struct FitInput {
    /// Trusted sensor range. Outside this range a same-unit curve passes
    /// through unchanged (`y = x`). Callers and tests may pass any range
    /// (for example `0..100` or `0..95`), or `None` for curves without a
    /// trusted-range restriction.
    pub trusted_range: Option<TrustedRange>,
    /// Physical limits of the input sensor, e.g. `Some((0.0, 100.0))` for a
    /// percentage sensor. Used to emit outer pass-through endpoints for `INTERP`
    /// when `same_unit` is true and `trusted_range` lies inside the limits.
    pub sensor_limits: Option<(f64, f64)>,
    /// True when input and output share the same unit (e.g. `%` to `%`), so
    /// identity pass-through applies outside `trusted_range`.
    pub same_unit: bool,
    /// True when the output unit is a percentage (`%`), e.g. fuel `% -> %` or
    /// battery `V -> %`. When true and `!same_unit`, integrated amounts (e.g. Ah)
    /// are converted to `%` of capacity instead of emitted as raw integrated units.
    pub output_is_percent: bool,
    /// Sign of the rate sensor: `-1` when positive rate consumes the level
    /// (e.g. fuel rate L/h), `+1` when positive rate increases the level
    /// (e.g. battery current A where positive charges).
    pub rate_direction: i8,
    pub monotonic: Monotonic,
    /// Optional known or initial capacity in the integrated unit (e.g. litres).
    pub capacity: Option<f64>,
    /// True when the capacity is fixed by the owner; false when the solver may
    /// estimate it.
    pub capacity_fixed: bool,
    pub method: FitMethod,
    pub anchors: Vec<AnchorObs>,
    pub steps: Vec<StepObs>,
    pub drives: Vec<DrivingObs>,
    pub stops: Vec<StopObs>,
}

impl Default for FitInput {
    fn default() -> Self {
        Self {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 95.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            output_is_percent: true,
            rate_direction: -1,
            monotonic: Monotonic::Increasing,
            capacity: None,
            capacity_fixed: false,
            method: FitMethod::Auto,
            anchors: Vec::new(),
            steps: Vec::new(),
            drives: Vec::new(),
            stops: Vec::new(),
        }
    }
}

/// One sampled point on the fitted curve for plotting.
#[derive(Debug, Clone, PartialEq)]
pub struct CurvePoint {
    pub x: f64,
    pub y: f64,
    pub sd_y: f64,
    pub visited: bool,
}

/// Result of fitting a calibration curve.
#[derive(Debug, Clone)]
pub struct FitResult {
    pub method_used: FitMethod,
    /// Sorted `(x, y)` points ready for Caruspex's `INTERP` lookup table.
    pub table: Vec<(f64, f64)>,
    /// Dense display grid with uncertainty and visited flags.
    pub curve_points: Vec<CurvePoint>,
    /// Coverage-gated reliability score (0..=100).
    pub reliability: ReliabilityScore,
    /// Full-tank / full-scale capacity estimated from the fit, if available.
    pub estimated_capacity: Option<f64>,
    /// 1-sigma uncertainty of `estimated_capacity`, if available.
    pub capacity_sd: Option<f64>,
    /// Non-empty when a fixed capacity disagrees noticeably with the data.
    pub capacity_disagreement: Option<String>,
    pub chi2_per_dof: Option<f64>,
    pub cov_scale: Option<f64>,
    pub rms: Option<f64>,
    pub visited: Vec<(f64, f64)>,
    pub trusted_range: Option<TrustedRange>,
    pub same_unit: bool,
    pub warnings: Vec<String>,
}

impl FitResult {
    /// Piecewise-linear evaluation matching Caruspex's `INTERP` (clamping at
    /// the table's outer points).
    pub fn eval(&self, x: f64) -> f64 {
        eval_piecewise(&self.table, x)
    }
}

/// One frame in a progressive drive-by-drive convergence sequence.
#[derive(Debug, Clone)]
pub struct ProgressiveFrame {
    pub step: usize,
    pub label: String,
    pub result: FitResult,
}

/// Options for pure-Rust SVG chart and convergence HTML rendering.
#[derive(Debug, Clone)]
pub struct ChartOptions {
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    pub width: u32,
    pub height: u32,
    /// Optional known true curve `(x, y)` overlaid in a distinct colour
    /// (for offline simulation / convergence checks).
    pub reference_curve: Option<Vec<(f64, f64)>>,
    /// If true, show the reference curve only on the final frame of an
    /// animation; if false, show it on every frame.
    pub reference_only_on_final: bool,
}

impl Default for ChartOptions {
    fn default() -> Self {
        Self {
            title: "Calibration curve".to_string(),
            x_label: "Sensor reading".to_string(),
            y_label: "Corrected value".to_string(),
            width: 640,
            height: 360,
            reference_curve: None,
            reference_only_on_final: true,
        }
    }
}

/// Piecewise-linear interpolation with clamping at the ends (matching `INTERP`).
pub fn eval_piecewise(table: &[(f64, f64)], x: f64) -> f64 {
    if table.is_empty() {
        return x;
    }
    if x <= table[0].0 {
        return table[0].1;
    }
    let last = table.len() - 1;
    if x >= table[last].0 {
        return table[last].1;
    }
    let mut lo = 0usize;
    let mut hi = last;
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if table[mid].0 <= x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (x0, y0) = table[lo];
    let (x1, y1) = table[hi];
    let dx = x1 - x0;
    if dx.abs() < 1e-12 {
        return y0;
    }
    y0 + (y1 - y0) * ((x - x0) / dx)
}

/// Return which methods are supported by the given input.
pub fn available_methods(input: &FitInput) -> Vec<FitMethod> {
    let mut out = Vec::new();
    let has_drives =
        input.drives.iter().any(|d| !d.points.is_empty()) || has_usable_stops(&input.stops);
    let has_steps = has_valid_steps(&input.steps);
    let has_connected_steps = steps_form_chain(&input.steps);
    let has_anchors = input.anchors.len() >= 2;
    if has_steps || (has_drives && !input.anchors.is_empty()) {
        out.push(FitMethod::Mixed);
    }
    if has_drives {
        out.push(FitMethod::IntegratedRate);
    }
    if has_connected_steps {
        out.push(FitMethod::MeasuredSteps);
    }
    if has_anchors {
        out.push(FitMethod::ReferenceLine);
        out.push(FitMethod::ReferencePoints);
    }
    out
}

/// Solve a calibration curve from distilled observations.
pub fn solve_curve(input: &FitInput) -> Result<FitResult, String> {
    let method = match input.method {
        FitMethod::Auto => choose_auto_method(input)?,
        m => m,
    };
    match method {
        FitMethod::ReferenceLine => solve_reference_line(input),
        FitMethod::ReferencePoints => solve_reference_points(input),
        FitMethod::MeasuredSteps => solve_measured_steps(input),
        FitMethod::IntegratedRate => solve_integrated_rate(input, false),
        FitMethod::Mixed => solve_integrated_rate(input, true),
        FitMethod::Auto => unreachable!(),
    }
}

/// Run the integrated-rate (or mixed) solver progressively one drive at a time
/// and return a frame after each drive for convergence inspection and animation.
pub fn solve_curve_progressive(input: &FitInput) -> Result<Vec<ProgressiveFrame>, String> {
    require_percent_basis(input)?;
    let segs = build_segments(input, input.method == FitMethod::Mixed)?;
    if segs.is_empty() {
        return Err("No driving or step segments available for progressive fit.".to_string());
    }
    let cfg = solver_config_for(input, &segs)?;
    let mut solver = AdaptiveSolver::new(cfg.clone());
    let mut frames = Vec::with_capacity(segs.len());
    for (idx, seg) in segs.into_iter().enumerate() {
        let label = if seg.id.is_empty() {
            format!("Drive {}", idx + 1)
        } else {
            seg.id.clone()
        };
        let drive_res = solver.add_segment_and_fit(seg);
        if drive_res.observed.is_none() {
            continue;
        }
        let fit = drive_result_to_fit(
            &drive_res,
            input,
            &cfg,
            if input.method == FitMethod::Mixed {
                FitMethod::Mixed
            } else {
                FitMethod::IntegratedRate
            },
        )?;
        frames.push(ProgressiveFrame {
            step: idx + 1,
            label,
            result: fit,
        });
    }
    Ok(frames)
}

fn choose_auto_method(input: &FitInput) -> Result<FitMethod, String> {
    let has_drives =
        input.drives.iter().any(|d| !d.points.is_empty()) || has_usable_stops(&input.stops);
    let has_steps = has_valid_steps(&input.steps);
    let has_connected_steps = steps_form_chain(&input.steps);
    let has_anchors = input.anchors.len() >= 2;
    if has_drives && (has_steps || !input.anchors.is_empty()) {
        Ok(FitMethod::Mixed)
    } else if has_drives {
        Ok(FitMethod::IntegratedRate)
    } else if has_connected_steps {
        Ok(FitMethod::MeasuredSteps)
    } else if has_steps {
        Ok(FitMethod::Mixed)
    } else if has_anchors {
        Ok(FitMethod::ReferenceLine)
    } else {
        Err("Not enough observations to calculate a curve. Collect driving data, measured steps, or at least two reference points first.".to_string())
    }
}

fn validate_anchors(anchors: &[AnchorObs]) -> Result<Vec<AnchorObs>, String> {
    if anchors.len() < 2 {
        return Err("At least two reference points are needed.".to_string());
    }
    for (i, a) in anchors.iter().enumerate() {
        if !a.x.is_finite() || !a.y_obs.is_finite() || !a.sigma.is_finite() {
            return Err(format!(
                "Reference point {} contains a non-finite number.",
                i + 1
            ));
        }
        if a.sigma < 0.0 {
            return Err(format!(
                "Reference point {} has a negative uncertainty.",
                i + 1
            ));
        }
    }
    let mut sorted = anchors.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
    for w in sorted.windows(2) {
        if (w[1].x - w[0].x).abs() < 1e-9 {
            return Err(format!(
                "Reference points must have distinct x values (duplicate at {}).",
                round3(w[0].x)
            ));
        }
    }
    Ok(sorted)
}

fn solve_reference_line(input: &FitInput) -> Result<FitResult, String> {
    let pts = validate_anchors(&input.anchors)?;
    let (slope, intercept, rms) = if pts.len() == 2 {
        let m = (pts[1].y_obs - pts[0].y_obs) / (pts[1].x - pts[0].x);
        let b = pts[0].y_obs - m * pts[0].x;
        (m, b, 0.0)
    } else {
        // Weighted least-squares straight line y = m*x + b.
        let mut sw = 0.0;
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut sxx = 0.0;
        let mut sxy = 0.0;
        for p in &pts {
            let w = if p.sigma > 1e-9 {
                1.0 / (p.sigma * p.sigma)
            } else {
                1.0
            };
            sw += w;
            sx += w * p.x;
            sy += w * p.y_obs;
            sxx += w * p.x * p.x;
            sxy += w * p.x * p.y_obs;
        }
        let denom = sw * sxx - sx * sx;
        if denom.abs() < 1e-12 {
            return Err("Reference points do not span a usable x range.".to_string());
        }
        let m = (sw * sxy - sx * sy) / denom;
        let b = (sy - m * sx) / sw;
        let sq: f64 = pts
            .iter()
            .map(|p| {
                let r = p.y_obs - (m * p.x + b);
                r * r
            })
            .sum();
        (m, b, (sq / pts.len() as f64).sqrt())
    };

    let x_lo = pts.first().unwrap().x;
    let x_hi = pts.last().unwrap().x;
    let mut table = vec![
        (round3(x_lo), round3(slope * x_lo + intercept)),
        (round3(x_hi), round3(slope * x_hi + intercept)),
    ];
    if input.same_unit {
        if is_capacity_share(input) {
            // Reference values are shares of the full capacity; the sensor
            // limits are empty (0 %) and full (100 %).
            table = with_outer_full_scale(table, input.sensor_limits);
        } else {
            table = with_outer_passthrough(table, input.trusted_range, input.sensor_limits);
        }
    }

    let (grid_lo, grid_hi) = input
        .sensor_limits
        .unwrap_or((table.first().unwrap().0, table.last().unwrap().0));
    let curve_points = sample_table_grid(&table, grid_lo, grid_hi, rms, &[(x_lo, x_hi)]);
    let base_score = if pts.len() == 2 {
        75.0
    } else {
        (90.0 / (1.0 + rms / 5.0)).clamp(10.0, 95.0)
    };
    let reliability = reference_reliability(
        &pts,
        input,
        base_score,
        if pts.len() > 2 { 1.0 } else { 0.5 },
    );
    Ok(FitResult {
        method_used: FitMethod::ReferenceLine,
        table,
        curve_points,
        reliability,
        estimated_capacity: None,
        capacity_sd: None,
        capacity_disagreement: None,
        chi2_per_dof: None,
        cov_scale: None,
        rms: Some(rms),
        visited: vec![(x_lo, x_hi)],
        trusted_range: input.trusted_range,
        same_unit: input.same_unit,
        warnings: Vec::new(),
    })
}

fn solve_reference_points(input: &FitInput) -> Result<FitResult, String> {
    let pts = validate_anchors(&input.anchors)?;
    let x_lo = pts.first().unwrap().x;
    let x_hi = pts.last().unwrap().x;
    let mut table: Vec<(f64, f64)> = pts.iter().map(|p| (round3(p.x), round3(p.y_obs))).collect();
    if input.same_unit {
        if is_capacity_share(input) {
            // Reference values are shares of the full capacity; the sensor
            // limits are empty (0 %) and full (100 %).
            table = with_outer_full_scale(table, input.sensor_limits);
        } else {
            table = with_outer_passthrough(table, input.trusted_range, input.sensor_limits);
        }
    }
    let (grid_lo, grid_hi) = input
        .sensor_limits
        .unwrap_or((table.first().unwrap().0, table.last().unwrap().0));
    let curve_points = sample_table_grid(&table, grid_lo, grid_hi, 0.0, &[(x_lo, x_hi)]);
    let base_score = if pts.len() >= 5 { 85.0 } else { 70.0 };
    let reliability = reference_reliability(&pts, input, base_score, 0.75);
    Ok(FitResult {
        method_used: FitMethod::ReferencePoints,
        table,
        curve_points,
        reliability,
        estimated_capacity: None,
        capacity_sd: None,
        capacity_disagreement: None,
        chi2_per_dof: None,
        cov_scale: None,
        rms: Some(0.0),
        visited: vec![(x_lo, x_hi)],
        trusted_range: input.trusted_range,
        same_unit: input.same_unit,
        warnings: Vec::new(),
    })
}

const STEP_NODE_TOL: f64 = 1e-4;

type StepEdge = (f64, f64, f64, f64);

fn extract_step_graph(steps: &[StepObs]) -> (Vec<f64>, Vec<StepEdge>) {
    let mut valid_steps: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut raw_knots: Vec<f64> = Vec::new();
    for s in steps {
        if !s.x_start.is_finite()
            || !s.x_end.is_finite()
            || !s.delta_obs.is_finite()
            || !s.sigma.is_finite()
            || (s.x_end - s.x_start).abs() < 1e-6
        {
            continue;
        }
        let (lo, hi, signed_delta) = if s.x_end > s.x_start {
            (s.x_start, s.x_end, s.delta_obs)
        } else {
            (s.x_end, s.x_start, -s.delta_obs)
        };
        let sigma = if s.sigma > 0.0 { s.sigma } else { 1.0 };
        valid_steps.push((lo, hi, signed_delta, sigma));
        raw_knots.push(lo);
        raw_knots.push(hi);
    }
    raw_knots.sort_by(|a, b| a.total_cmp(b));
    let mut knots: Vec<f64> = Vec::new();
    for x in raw_knots {
        if let Some(&last) = knots.last()
            && (x - last).abs() <= STEP_NODE_TOL
        {
            continue;
        }
        knots.push(x);
    }
    (knots, valid_steps)
}

fn is_step_graph_connected(knots: &[f64], valid_steps: &[StepEdge]) -> bool {
    let n = knots.len();
    if n < 2 || valid_steps.is_empty() {
        return false;
    }
    let find_knot = |x: f64| -> usize {
        knots
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (*a - x).abs().total_cmp(&(*b - x).abs()))
            .map(|(idx, _)| idx)
            .unwrap_or(0)
    };
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(lo, hi, _, _) in valid_steps {
        let u = find_knot(lo);
        let v = find_knot(hi);
        if u != v {
            adj[u].push(v);
            adj[v].push(u);
        }
    }
    let mut seen = vec![false; n];
    let mut stack = vec![0usize];
    seen[0] = true;
    let mut count = 1usize;
    while let Some(u) = stack.pop() {
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                count += 1;
                stack.push(v);
            }
        }
    }
    count == n
}

fn has_valid_steps(steps: &[StepObs]) -> bool {
    let (knots, valid) = extract_step_graph(steps);
    knots.len() >= 2 && !valid.is_empty()
}

fn steps_form_chain(steps: &[StepObs]) -> bool {
    let (knots, valid) = extract_step_graph(steps);
    is_step_graph_connected(&knots, &valid)
}

fn solve_measured_steps(input: &FitInput) -> Result<FitResult, String> {
    require_percent_basis(input)?;
    if input.steps.is_empty() {
        return Err("At least one measured step is needed.".to_string());
    }
    for (i, s) in input.steps.iter().enumerate() {
        if !s.x_start.is_finite()
            || !s.x_end.is_finite()
            || !s.delta_obs.is_finite()
            || !s.sigma.is_finite()
        {
            return Err(format!(
                "Measured step {} contains a non-finite number.",
                i + 1
            ));
        }
    }

    // MeasuredSteps chains connected step deltas end-to-start with no
    // smoothing prior and no invented values across uncovered gaps.
    // Separate or overlapping steps belong to the adaptive knot solver (Auto / Mixed).
    let (knots, valid_steps) = extract_step_graph(&input.steps);
    if knots.len() < 2 || valid_steps.is_empty() {
        return Err("Measured steps do not span two distinct sensor readings.".to_string());
    }
    if !is_step_graph_connected(&knots, &valid_steps) {
        return Err(
            "Not enough connected steps: measured steps must connect end-to-start to form a single chain. Use Auto or Mixed for separate or overlapping steps."
                .to_string(),
        );
    }
    let n = knots.len();
    let m = n - 1;
    let find_knot = |x: f64| -> usize {
        knots
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (*a - x).abs().total_cmp(&(*b - x).abs()))
            .map(|(idx, _)| idx)
            .unwrap_or(0)
    };
    // Solve node potentials G(knot_i) with G(knot_0) = 0 directly from the
    // connected difference equations G(hi) - G(lo) = signed_delta (zero smoothing).
    let mut a_mat = vec![0.0_f64; m * m];
    let mut rhs = vec![0.0_f64; m];
    for &(lo, hi, signed_delta, sigma) in &valid_steps {
        let u = find_knot(lo);
        let v = find_knot(hi);
        if u == v {
            continue;
        }
        let w = 1.0 / (sigma * sigma);
        if u > 0 {
            a_mat[(u - 1) * m + (u - 1)] += w;
            rhs[u - 1] -= w * signed_delta;
        }
        if v > 0 {
            a_mat[(v - 1) * m + (v - 1)] += w;
            rhs[v - 1] += w * signed_delta;
        }
        if u > 0 && v > 0 {
            a_mat[(u - 1) * m + (v - 1)] -= w;
            a_mat[(v - 1) * m + (u - 1)] -= w;
        }
    }
    let potentials = solve_linear_system(m, &mut a_mat, &mut rhs)
        .ok_or_else(|| "Not enough connected steps to solve a curve.".to_string())?;
    let mut dedup: Vec<(f64, f64)> = Vec::with_capacity(n);
    dedup.push((knots[0], 0.0));
    for (i, &val) in potentials.iter().enumerate() {
        dedup.push((knots[i + 1], val));
    }

    let x_lo = dedup.first().unwrap().0;
    let x_hi = dedup.last().unwrap().0;
    let total_delta = (dedup.last().unwrap().1 - dedup.first().unwrap().1).abs();
    if total_delta < 1e-9 {
        return Err("Measured steps have zero total change.".to_string());
    }

    let mut warnings = Vec::new();
    let mut estimated_capacity = None;
    let mut capacity_disagreement = None;

    let cumulative = |x: f64| eval_piecewise(&dedup, x.clamp(x_lo, x_hi));
    let native = |x: f64| native_corrected(x, x_lo, x_hi, &cumulative);
    let trusted = input.trusted_range;

    let mut table: Vec<(f64, f64)> = if is_capacity_share(input) {
        // The measured change over the observed readings, scaled to the full
        // sensor range with the average quantity per native unit over those
        // readings. Outside the observed readings the correction is zero.
        let (s_min, s_max) = input.sensor_limits.unwrap_or((0.0, 100.0));
        let full_volume = (dedup[n - 1].1 - dedup[0].1) * (s_max - s_min) / (x_hi - x_lo);
        if full_volume <= 0.0 || !full_volume.is_finite() {
            return Err("Measured steps do not give a positive full capacity.".to_string());
        }
        if let Some(cap) = input.capacity.filter(|c| *c > 0.0) {
            if input.capacity_fixed {
                let rel = ((full_volume - cap) / cap).abs();
                if rel > 0.15 {
                    capacity_disagreement = Some(format!(
                        "Steps imply about {:.1} while fixed capacity is {:.1}.",
                        full_volume, cap
                    ));
                }
            } else {
                estimated_capacity = Some(full_volume);
            }
        } else {
            estimated_capacity = Some(full_volume);
        }
        let base: Vec<(f64, f64)> = dedup.iter().map(|&(x, _)| (x, native(x))).collect();
        let base_full = finish_table(base.clone(), input, trusted);
        // A reference point gives the absolute level. Outside the observed
        // data it is compared with the line to the identity endpoint.
        let shift = input
            .anchors
            .first()
            .map(|a| a.y_obs - eval_piecewise(&base_full, a.x))
            .unwrap_or(0.0);
        let mut pts: Vec<(f64, f64)> = base
            .iter()
            .map(|&(x, y)| (round3(x), round3((y + shift).clamp(0.0, 100.0))))
            .collect();
        enforce_monotonicity(&mut pts, input.monotonic, &mut warnings);
        finish_table(pts, input, trusted)
    } else if is_diff_unit_percent(input) {
        if let Some((lo, hi)) = percent_endpoints(input)? {
            // Configured native empty and full readings define the percentage;
            // the integrated amount determines the shape over the observed data.
            let mapping = EndpointPercent::new(input, lo, hi, &native)?;
            let mut pts: Vec<(f64, f64)> = dedup
                .iter()
                .map(|&(x, _)| (round3(x), round3(mapping.eval(&native, x))))
                .collect();
            pts = mapping.add_endpoints(pts);
            enforce_monotonicity(&mut pts, input.monotonic, &mut warnings);
            mapping.warn(input, &[(x_lo, x_hi)], &mut warnings);
            pts
        } else {
            // Different input unit (e.g. V) mapped to % of capacity (e.g. battery SoC).
            let scale = resolve_percent_capacity(
                input,
                total_delta,
                &mut estimated_capacity,
                &mut capacity_disagreement,
            )?;
            let pct_at = |c: f64| 100.0 * c / scale;
            let a = input.anchors.first().ok_or(PERCENT_NEEDS_REFERENCE)?;
            warn_outside_reference(input, a.x, x_lo, x_hi, &mut warnings);
            let shift = a.y_obs - pct_at(cumulative(a.x));
            let mut pts: Vec<(f64, f64)> = dedup
                .iter()
                .map(|&(x, c)| (round3(x), round3((pct_at(c) + shift).clamp(0.0, 100.0))))
                .collect();
            enforce_monotonicity(&mut pts, input.monotonic, &mut warnings);
            pts
        }
    } else if input.same_unit {
        let (tmin, tmax) = input
            .trusted_range
            .map(|r| (r.min, r.max))
            .or(input.sensor_limits)
            .unwrap_or((x_lo, x_hi));
        let span = (tmax - tmin).max(1e-6);
        let implied = total_delta / ((x_hi - x_lo).max(1e-6) / span);
        let scale = if let Some(cap) = input.capacity.filter(|c| *c > 0.0) {
            if input.capacity_fixed {
                let rel = ((implied - cap) / cap).abs();
                if rel > 0.15 {
                    capacity_disagreement = Some(format!(
                        "Steps imply about {:.1} while fixed capacity is {:.1}.",
                        implied, cap
                    ));
                }
            } else {
                estimated_capacity = Some(implied);
            }
            cap
        } else {
            estimated_capacity = Some(implied);
            implied
        };

        // Without a reference point, anchor the low end to its own reading.
        let base_y = |c: f64| x_lo.clamp(tmin, tmax) + ((c - dedup[0].1) / scale) * span;
        let base: Vec<(f64, f64)> = dedup.iter().map(|&(x, c)| (x, base_y(c))).collect();
        let clamped: Vec<(f64, f64)> = base
            .iter()
            .map(|&(x, y)| (x, y.clamp(tmin, tmax)))
            .collect();
        let base_full = finish_table(clamped, input, trusted);
        let shift = input
            .anchors
            .first()
            .map(|a| a.y_obs - eval_piecewise(&base_full, a.x))
            .unwrap_or(0.0);
        let mut pts: Vec<(f64, f64)> = base
            .iter()
            .map(|&(x, y)| (round3(x), round3((y + shift).clamp(tmin, tmax))))
            .collect();
        enforce_monotonicity(&mut pts, input.monotonic, &mut warnings);
        finish_table(pts, input, trusted)
    } else {
        // Different output unit: anchor at first reference point or at the
        // lowest observed reading.
        let (anchor_x, anchor_y) = input
            .anchors
            .first()
            .map(|a| (a.x, a.y_obs))
            .unwrap_or((x_lo, 0.0));
        if !input.anchors.is_empty() {
            warn_outside_reference(input, anchor_x, x_lo, x_hi, &mut warnings);
        }
        let anchor_cum = cumulative(anchor_x);
        let mut pts: Vec<(f64, f64)> = dedup
            .iter()
            .map(|&(x, c)| (round3(x), round3(anchor_y + (c - anchor_cum))))
            .collect();
        enforce_monotonicity(&mut pts, input.monotonic, &mut warnings);
        if input.anchors.is_empty() {
            warnings.push(RELATIVE_PHYSICAL_WARNING.to_string());
        }
        pts
    };

    // Deduplicate any rounding collisions
    table.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9);
    let visited = merge_intervals(valid_steps.iter().map(|&(lo, hi, _, _)| (lo, hi)));
    let (grid_lo, grid_hi) = input
        .sensor_limits
        .unwrap_or((table.first().unwrap().0, table.last().unwrap().0));
    let curve_points = sample_table_grid(&table, grid_lo, grid_hi, 0.5, &visited);
    let visited_span: f64 = visited.iter().map(|(a, b)| (b - a).max(0.0)).sum();
    let cov = (visited_span / (grid_hi - grid_lo).max(1e-6)).clamp(0.0, 1.0);
    let score = (85.0 * cov).clamp(5.0, 90.0);
    let reliability = simple_reliability(score, cov, 0.5, 1);

    Ok(FitResult {
        method_used: FitMethod::MeasuredSteps,
        table,
        curve_points,
        reliability,
        estimated_capacity,
        capacity_sd: None,
        capacity_disagreement,
        chi2_per_dof: None,
        cov_scale: None,
        rms: None,
        visited,
        trusted_range: input.trusted_range,
        same_unit: input.same_unit,
        warnings,
    })
}

fn solve_linear_system(n: usize, a: &mut [f64], b: &mut [f64]) -> Option<Vec<f64>> {
    for col in 0..n {
        let mut pivot = col;
        let mut max_abs = a[col * n + col].abs();
        for row in (col + 1)..n {
            let v = a[row * n + col].abs();
            if v > max_abs {
                max_abs = v;
                pivot = row;
            }
        }
        if !max_abs.is_finite() || max_abs < 1e-18 {
            return None;
        }
        if pivot != col {
            for k in col..n {
                a.swap(col * n + k, pivot * n + k);
            }
            b.swap(col, pivot);
        }
        let diag = a[col * n + col];
        for row in (col + 1)..n {
            let factor = a[row * n + col] / diag;
            if factor == 0.0 {
                continue;
            }
            for k in col..n {
                a[row * n + k] -= factor * a[col * n + k];
            }
            b[row] -= factor * b[col];
        }
    }
    let mut x = vec![0.0_f64; n];
    for row in (0..n).rev() {
        let mut sum = b[row];
        for k in (row + 1)..n {
            sum -= a[row * n + k] * x[k];
        }
        let v = sum / a[row * n + row];
        if !v.is_finite() {
            return None;
        }
        x[row] = v;
    }
    Some(x)
}

fn merge_intervals(iter: impl IntoIterator<Item = (f64, f64)>) -> Vec<(f64, f64)> {
    let mut ivs: Vec<(f64, f64)> = iter
        .into_iter()
        .map(|(a, b)| if a <= b { (a, b) } else { (b, a) })
        .collect();
    ivs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (a, b) in ivs {
        if let Some(last) = merged.last_mut()
            && a <= last.1 + 1e-6
        {
            if b > last.1 {
                last.1 = b;
            }
            continue;
        }
        merged.push((a, b));
    }
    merged
}

fn estimate_input_span(input: &FitInput) -> f64 {
    if let Some(tr) = input.trusted_range
        && tr.min.is_finite()
        && tr.max.is_finite()
        && tr.max > tr.min
    {
        return tr.max - tr.min;
    }
    if let Some((lo, hi)) = input.sensor_limits
        && lo.is_finite()
        && hi.is_finite()
        && hi > lo
    {
        return hi - lo;
    }
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for d in &input.drives {
        for p in &d.points {
            if p.l.is_finite() {
                lo = lo.min(p.l);
                hi = hi.max(p.l);
            }
        }
    }
    for s in &input.steps {
        if s.x_start.is_finite() {
            lo = lo.min(s.x_start);
            hi = hi.max(s.x_start);
        }
        if s.x_end.is_finite() {
            lo = lo.min(s.x_end);
            hi = hi.max(s.x_end);
        }
    }
    for st in &input.stops {
        if st.x.is_finite() {
            lo = lo.min(st.x);
            hi = hi.max(st.x);
        }
    }
    for a in &input.anchors {
        if a.x.is_finite() {
            lo = lo.min(a.x);
            hi = hi.max(a.x);
        }
    }
    if hi > lo && lo.is_finite() && hi.is_finite() {
        hi - lo
    } else {
        100.0
    }
}

fn solver_config_for(input: &FitInput, segs: &[Segment]) -> Result<SolverConfig, String> {
    let mut cfg = SolverConfig::default();
    if let Some(tr) = input.trusted_range {
        if !tr.min.is_finite() || !tr.max.is_finite() || tr.max <= tr.min {
            return Err("Trusted range must have finite min < max.".to_string());
        }
        cfg.trusted_min = tr.min;
        cfg.trusted_max = tr.max;
    } else if let Some((lo, hi)) = input.sensor_limits {
        cfg.trusted_min = lo;
        cfg.trusted_max = hi;
    } else {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for seg in segs {
            for pt in &seg.points {
                if pt.l.is_finite() {
                    lo = lo.min(pt.l);
                    hi = hi.max(pt.l);
                }
            }
        }
        for a in &input.anchors {
            if a.x.is_finite() {
                lo = lo.min(a.x);
                hi = hi.max(a.x);
            }
        }
        if !lo.is_finite() || !hi.is_finite() || hi - lo <= 1e-6 {
            return Err("Observations do not span two distinct sensor readings.".to_string());
        }
        cfg.trusted_min = lo;
        cfg.trusted_max = hi;
    }

    let span = (cfg.trusted_max - cfg.trusted_min).max(1e-6);
    let scale = span / 100.0;
    cfg.min_subinterval_width = (3.5 * scale).max(1e-6);
    cfg.s_d2 = (0.05 * scale).max(1e-6);
    let is_pct_sensor = matches!(
        input.sensor_limits,
        Some((lo, hi)) if lo.abs() < 1e-9 && (hi - 100.0).abs() < 1e-9
    );
    if !is_pct_sensor {
        cfg.hi = f64::INFINITY;
        cfg.allclip = f64::NEG_INFINITY;
    }
    Ok(cfg)
}

fn rate_consumption_sign(input: &FitInput) -> f64 {
    // Solver models G(L) + f = const, so positive f means consumption (L falls).
    // rate_direction == -1 (e.g. fuel L/h): positive integral is consumption (+1).
    // rate_direction == +1 (e.g. battery A, + charges): positive integral raises L (-1).
    if input.rate_direction > 0 { -1.0 } else { 1.0 }
}

fn build_segments(input: &FitInput, include_steps: bool) -> Result<Vec<Segment>, String> {
    let sign = rate_consumption_sign(input);
    let span = estimate_input_span(input);
    let sd_floor = (0.005 * span).max(1e-4);
    let mut segs: Vec<Segment> = Vec::new();
    for d in &input.drives {
        if d.points.is_empty() {
            continue;
        }
        let points: Vec<Point> = d
            .points
            .iter()
            .map(|p| Point {
                l: p.l,
                f: p.f * sign,
                sd: p.sd.max(sd_floor),
            })
            .collect();
        segs.push(Segment {
            id: d.id.clone(),
            first: d.starts_after_jump,
            gap: d.gap * sign,
            points,
        });
    }
    if include_steps {
        for (i, s) in input.steps.iter().enumerate() {
            if !s.x_start.is_finite() || !s.x_end.is_finite() || !s.delta_obs.is_finite() {
                continue;
            }
            let sd = s.sigma.max(sd_floor);
            // In the driving convention, fuel is consumed as level falls:
            // f increases as l decreases. For a fill step (x_end > x_start,
            // delta_obs > 0), ordering high-to-low gives positive consumption.
            let (l_hi, l_lo, df) = if s.x_end >= s.x_start {
                (s.x_end, s.x_start, s.delta_obs.abs())
            } else {
                (s.x_start, s.x_end, s.delta_obs.abs())
            };
            if df > 1e-6 && (l_hi - l_lo) > 1e-6 {
                segs.push(Segment {
                    id: format!("step-{}", i + 1),
                    first: true,
                    gap: 0.0,
                    points: vec![
                        Point {
                            l: l_hi,
                            f: 0.0,
                            sd,
                        },
                        Point { l: l_lo, f: df, sd },
                    ],
                });
            }
        }
    }
    // Group settled stops that carry a cumulative integral by drive; two or
    // more stops on the same drive give a low-noise differential segment.
    let mut stops_by_drive: std::collections::BTreeMap<u64, Vec<&StopObs>> =
        std::collections::BTreeMap::new();
    for st in &input.stops {
        if let Some(integ) = st.integral
            && st.x.is_finite()
            && st.sd_x.is_finite()
            && integ.is_finite()
        {
            stops_by_drive.entry(st.drive).or_default().push(st);
        }
    }
    for (drive, mut list) in stops_by_drive {
        if list.len() < 2 {
            continue;
        }
        list.sort_by(|a, b| a.integral.unwrap().total_cmp(&b.integral.unwrap()));
        let f0 = list[0].integral.unwrap();
        let f_end = list[list.len() - 1].integral.unwrap();
        if (f_end - f0).abs() < 1e-6 {
            continue;
        }
        let points: Vec<Point> = list
            .iter()
            .map(|st| Point {
                l: st.x,
                f: (st.integral.unwrap() - f0) * sign,
                sd: st.sd_x.max(sd_floor * 0.5),
            })
            .collect();
        segs.push(Segment {
            id: format!("stops-drive-{}", drive),
            first: true,
            gap: 0.0,
            points,
        });
    }
    Ok(segs)
}

fn has_usable_stops(stops: &[StopObs]) -> bool {
    let mut counts: std::collections::BTreeMap<u64, usize> = std::collections::BTreeMap::new();
    for st in stops {
        if let Some(integ) = st.integral
            && st.x.is_finite()
            && st.sd_x.is_finite()
            && integ.is_finite()
        {
            let c = counts.entry(st.drive).or_insert(0);
            *c += 1;
            if *c >= 2 {
                return true;
            }
        }
    }
    false
}

fn solve_integrated_rate(input: &FitInput, mixed: bool) -> Result<FitResult, String> {
    require_percent_basis(input)?;
    let segs = build_segments(input, mixed)?;
    if segs.is_empty() {
        return Err("No driving segments with trusted points are available.".to_string());
    }
    let cfg = solver_config_for(input, &segs)?;
    let mut solver = AdaptiveSolver::new(cfg.clone());
    for seg in segs {
        solver.add_segment(seg);
    }
    if solver.segs.is_empty() {
        return Err(format!(
            "All driving readings fell outside the trusted range [{:.1}, {:.1}].",
            cfg.trusted_min, cfg.trusted_max
        ));
    }
    let drive_res = solver.fit();
    drive_result_to_fit(
        &drive_res,
        input,
        &cfg,
        if mixed {
            FitMethod::Mixed
        } else {
            FitMethod::IntegratedRate
        },
    )
}

fn drive_result_to_fit(
    drive_res: &DriveFitResult,
    input: &FitInput,
    cfg: &SolverConfig,
    method_used: FitMethod,
) -> Result<FitResult, String> {
    let curve = CurveEval::from_knots_q(drive_res.knots.clone(), drive_res.q.clone());
    let share = is_capacity_share(input);
    let diff_pct = is_diff_unit_percent(input);
    let (s_min, s_max) = input
        .sensor_limits
        .unwrap_or((cfg.trusted_min, cfg.trusted_max));
    let Some((obs_lo, obs_hi)) = drive_res.observed else {
        return Err("No driving readings fell inside the trusted range.".to_string());
    };
    let cumulative = |x: f64| curve.eval_g(x.clamp(obs_lo, obs_hi));
    let native = |x: f64| native_corrected(x, obs_lo, obs_hi, &cumulative);
    let g_lo = cumulative(obs_lo);
    let g_observed = cumulative(obs_hi) - g_lo;

    require_percent_basis(input)?;
    let mut warnings = Vec::new();
    let mut diff_pct_est_cap = None;
    let mut capacity_disagreement = None;

    let endpoint_pct = match percent_endpoints(input)? {
        Some((lo, hi)) => {
            if g_observed.abs() < 1e-9 || !g_observed.is_finite() {
                return Err(
                    "The data do not show a change between the configured empty and full sensor readings."
                        .to_string(),
                );
            }
            Some(EndpointPercent::new(input, lo, hi, &native)?)
        }
        None => None,
    };
    if let Some(mapping) = &endpoint_pct {
        mapping.warn(input, &drive_res.visited, &mut warnings);
    }
    let diff_pct_scale = if diff_pct && endpoint_pct.is_none() && g_observed > 0.0 {
        Some(resolve_percent_capacity(
            input,
            g_observed,
            &mut diff_pct_est_cap,
            &mut capacity_disagreement,
        )?)
    } else {
        None
    };
    let diff_pct_shift = if let (Some(scale), Some(a)) = (diff_pct_scale, input.anchors.first()) {
        a.y_obs - 100.0 * cumulative(a.x) / scale
    } else {
        0.0
    };
    let diff_phys_anchor = if !share && !diff_pct && !input.same_unit {
        if let Some(a) = input.anchors.first() {
            Some((cumulative(a.x), a.y_obs))
        } else {
            warnings.push(RELATIVE_PHYSICAL_WARNING.to_string());
            Some((g_lo, 0.0))
        }
    } else {
        None
    };

    let anchored =
        method_used == FitMethod::Mixed && !input.anchors.is_empty() && endpoint_pct.is_none();
    if !input.same_unit && endpoint_pct.is_none() {
        let used = if anchored {
            &input.anchors[..]
        } else {
            &input.anchors[..input.anchors.len().min(1)]
        };
        for a in used {
            if a.x.is_finite() && a.y_obs.is_finite() && a.sigma.is_finite() {
                warn_outside_reference(input, a.x, obs_lo, obs_hi, &mut warnings);
            }
        }
    }

    let eval_y = |x: f64| -> f64 {
        if input.same_unit {
            native(x)
        } else if let Some(mapping) = &endpoint_pct {
            mapping.eval(&native, x)
        } else if let Some(scale) = diff_pct_scale {
            (100.0 * cumulative(x) / scale + diff_pct_shift).clamp(0.0, 100.0)
        } else if let Some((g_anchor, y_anchor)) = diff_phys_anchor {
            y_anchor + (cumulative(x) - g_anchor)
        } else {
            cumulative(x) - g_lo
        }
    };

    let mut xs = vec![obs_lo];
    xs.extend(
        drive_res
            .knots
            .iter()
            .copied()
            .filter(|&k| k > obs_lo && k < obs_hi),
    );
    if obs_hi > obs_lo {
        xs.push(obs_hi);
    }
    let mut table: Vec<(f64, f64)> = xs.iter().map(|&k| (round3(k), round3(eval_y(k)))).collect();
    if table.len() > 2 {
        // Retain both observed ends if a nearby knot rounds to the same reading.
        let last = table.pop().unwrap();
        let first = table[0];
        table.retain(|p| (p.0 - first.0).abs() >= 1e-9 && (p.0 - last.0).abs() >= 1e-9);
        table.insert(0, first);
        table.push(last);
        table.dedup_by(|later, earlier| (later.0 - earlier.0).abs() < 1e-9);
    }

    let trusted = Some(TrustedRange {
        min: cfg.trusted_min,
        max: cfg.trusted_max,
    });
    if anchored {
        let before = finish_table(table.clone(), input, trusted);
        align_table_to_anchors(
            &mut table,
            &before,
            &input.anchors,
            share || diff_pct,
            input.monotonic,
            &mut warnings,
        );
    }
    if let Some(mapping) = &endpoint_pct {
        table = mapping.add_endpoints(table);
    }
    let table = finish_table(table, input, trusted);

    let (grid_lo, grid_hi) = input
        .sensor_limits
        .unwrap_or((cfg.trusted_min, cfg.trusted_max));
    let mut curve_points = Vec::new();
    let steps = 100usize;
    for i in 0..=steps {
        let x = grid_lo + (grid_hi - grid_lo) * (i as f64 / steps as f64);
        let y = eval_piecewise(&table, x);
        let sd_y = if (0.0..=100.0).contains(&x)
            && (grid_lo - 0.0).abs() < 1e-6
            && (grid_hi - 100.0).abs() < 1e-6
        {
            let idx = (x.round() as usize).min(drive_res.grid_corr_sd.len().saturating_sub(1));
            drive_res.grid_corr_sd[idx]
        } else {
            0.0
        };
        let visited = is_visited(&drive_res.visited, x);
        curve_points.push(CurvePoint {
            x: round3(x),
            y: round3(y),
            sd_y: round3(sd_y),
            visited,
        });
    }

    // Full-scale capacity from the average quantity per native unit over the
    // observed readings. This is the same scale as the identity outside the
    // observed data; the slope of an end segment is never continued.
    let observed_span = (obs_hi - obs_lo).max(1e-6);
    let full_span = (s_max - s_min).max(1e-6);
    let full_volume = g_observed * (full_span / observed_span);
    let est_cap = if share {
        (full_volume > 0.0).then_some(full_volume)
    } else if diff_pct {
        diff_pct_est_cap
    } else if g_observed > 0.0 {
        Some(full_volume)
    } else {
        None
    };
    let cap_sd = if drive_res.sd98 > 0.0 {
        if share && g_observed > 0.0 {
            Some(drive_res.sd98 * (full_volume / g_observed))
        } else if diff_pct {
            diff_pct_est_cap.map(|_| drive_res.sd98)
        } else {
            Some(drive_res.sd98 * (full_span / observed_span))
        }
    } else {
        None
    };

    if capacity_disagreement.is_none()
        && input.capacity_fixed
        && let (Some(fixed), Some(est)) = (input.capacity.filter(|c| *c > 0.0), est_cap)
        && drive_res.reliability.visited_fraction >= 0.5
    {
        let rel = ((est - fixed) / fixed).abs();
        if rel > 0.15 {
            capacity_disagreement = Some(format!(
                "Data implies capacity {:.1} vs fixed {:.1}.",
                est, fixed
            ));
        }
    }

    Ok(FitResult {
        method_used,
        table,
        curve_points,
        reliability: drive_res.reliability.clone(),
        estimated_capacity: est_cap.map(round3),
        capacity_sd: cap_sd.map(round3),
        capacity_disagreement,
        chi2_per_dof: Some(round3(drive_res.chi2_per_dof)),
        cov_scale: Some(round3(drive_res.cov_scale)),
        rms: Some(round3(drive_res.rms)),
        visited: drive_res.visited.clone(),
        trusted_range: Some(TrustedRange {
            min: cfg.trusted_min,
            max: cfg.trusted_max,
        }),
        same_unit: input.same_unit,
        warnings,
    })
}

/// True when the corrected output is a share of a full capacity in percent,
/// as for a fuel level: 012F is a percentage of the full tank, so remaining
/// fuel = 012F x tank size. Such a curve maps the raw sensor range to
/// 0..100 % of the full capacity, even when the fit only used a trusted range
/// inside it. Other curves (output in a physical unit) keep the identity
/// pass-through outside the trusted range.
fn is_capacity_share(input: &FitInput) -> bool {
    input.same_unit
        && input.output_is_percent
        && input.monotonic != Monotonic::Decreasing
        && matches!(input.sensor_limits, Some((lo, hi)) if lo.abs() < 1e-9 && (hi - 100.0).abs() < 1e-9)
}

fn is_diff_unit_percent(input: &FitInput) -> bool {
    !input.same_unit && input.output_is_percent
}

const PERCENT_NEEDS_REFERENCE: &str = "This curve needs a reference point or configured empty and full sensor readings to produce a % table; use Ah output, add a reference point, or set the trusted range to the empty and full readings.";

const RELATIVE_PHYSICAL_WARNING: &str = "No reference point yet: these values are relative to the lowest observed reading, which is set to 0, for example relative Ah. They are not absolute remaining amounts until a reference point is added.";

fn has_reference_and_capacity(input: &FitInput) -> bool {
    !input.anchors.is_empty() && input.capacity.is_some_and(|c| c > 0.0)
}

/// Configured native endpoints for a different-unit percentage curve.
/// The curve's trusted range, entered in the input sensor's unit, takes
/// precedence; otherwise explicit sensor limits are used. Neither is derived
/// from the observed readings. A reference point together with a capacity
/// keeps its existing mapping.
fn percent_endpoints(input: &FitInput) -> Result<Option<(f64, f64)>, String> {
    if !is_diff_unit_percent(input) || has_reference_and_capacity(input) {
        return Ok(None);
    }
    let range = input
        .trusted_range
        .map(|r| (r.min, r.max))
        .or(input.sensor_limits);
    if let Some((lo, hi)) = range
        && (!lo.is_finite() || !hi.is_finite() || lo >= hi)
    {
        return Err(
            "Empty and full sensor readings must be finite, with the minimum below the maximum."
                .to_string(),
        );
    }
    Ok(range)
}

struct EndpointPercent {
    lo: f64,
    hi: f64,
    at_lo: f64,
    delta: f64,
    decreasing: bool,
}

impl EndpointPercent {
    fn new(
        input: &FitInput,
        lo: f64,
        hi: f64,
        cumulative: &dyn Fn(f64) -> f64,
    ) -> Result<Self, String> {
        let at_lo = cumulative(lo);
        let delta = cumulative(hi) - at_lo;
        if !at_lo.is_finite() || !delta.is_finite() || delta.abs() < 1e-9 {
            return Err(
                "The data do not show a change between the configured empty and full sensor readings."
                    .to_string(),
            );
        }
        Ok(Self {
            lo,
            hi,
            at_lo,
            delta,
            decreasing: input.monotonic == Monotonic::Decreasing,
        })
    }

    fn eval(&self, cumulative: &dyn Fn(f64) -> f64, x: f64) -> f64 {
        if self.decreasing {
            if x <= self.lo {
                return 100.0;
            }
            if x >= self.hi {
                return 0.0;
            }
            (100.0 - 100.0 * (cumulative(x) - self.at_lo) / self.delta).clamp(0.0, 100.0)
        } else {
            if x <= self.lo {
                return 0.0;
            }
            if x >= self.hi {
                return 100.0;
            }
            (100.0 * (cumulative(x) - self.at_lo) / self.delta).clamp(0.0, 100.0)
        }
    }

    /// Connect the recorded data to the configured empty and full percentages.
    /// These endpoints come from the configuration, not from the fitted slope.
    fn add_endpoints(&self, mut table: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
        let (low, high) = if self.decreasing {
            (100.0, 0.0)
        } else {
            (0.0, 100.0)
        };
        for (x, y) in [(self.lo, low), (self.hi, high)] {
            let xr = round3(x);
            if let Some(pt) = table.iter_mut().find(|pt| (pt.0 - xr).abs() < 1e-9) {
                pt.1 = y;
            } else {
                table.push((xr, y));
            }
        }
        table.sort_by(|a, b| a.0.total_cmp(&b.0));
        table
    }

    fn warn(&self, input: &FitInput, visited: &[(f64, f64)], warnings: &mut Vec<String>) {
        let low = visited.iter().map(|v| v.0).fold(f64::INFINITY, f64::min);
        let high = visited
            .iter()
            .map(|v| v.1)
            .fold(f64::NEG_INFINITY, f64::max);
        if low > self.lo + 1e-6 || high < self.hi - 1e-6 {
            warnings.push(format!(
                "The recorded data do not reach both configured endpoints ({}, {}). The configured empty and full readings are used as uncorrected endpoints, connected by straight lines to the recorded data.",
                self.lo, self.hi
            ));
        }
        if !input.anchors.is_empty() {
            warnings.push(
                "No capacity configured: percentages use the configured empty and full sensor readings instead of the reference point."
                    .to_string(),
            );
        }
    }
}

/// A percentage curve converted from integrated amounts needs either a
/// reference point and a capacity, or configured empty and full readings.
fn require_percent_basis(input: &FitInput) -> Result<(), String> {
    if !is_diff_unit_percent(input) || percent_endpoints(input)?.is_some() {
        return Ok(());
    }
    let has_capacity = input.capacity.is_some_and(|c| c > 0.0);
    match (input.anchors.is_empty(), has_capacity) {
        (true, true) => Err(PERCENT_NEEDS_REFERENCE.to_string()),
        (true, false) => Err("This curve needs a reference point and a configured capacity, or configured empty and full sensor readings, to produce a % table; use Ah output, add a reference point and set the capacity, or set the trusted range to the empty and full readings.".to_string()),
        (false, false) => Err("This curve needs a configured capacity to produce a % table; use Ah output, set the capacity, or set the trusted range to the empty and full readings.".to_string()),
        (false, true) => Ok(()),
    }
}

fn resolve_percent_capacity(
    input: &FitInput,
    observed_span: f64,
    estimated_capacity: &mut Option<f64>,
    capacity_disagreement: &mut Option<String>,
) -> Result<f64, String> {
    require_percent_basis(input)?;
    let cap = input
        .capacity
        .filter(|c| *c > 0.0)
        .ok_or_else(|| "This curve needs a configured capacity to produce a % table; use Ah output or set the capacity.".to_string())?;
    if input.capacity_fixed {
        if observed_span > cap * 1.15 {
            *capacity_disagreement = Some(format!(
                "Data implies at least {:.1} while fixed capacity is {:.1}.",
                observed_span, cap
            ));
        }
        Ok(cap)
    } else if observed_span > cap {
        *estimated_capacity = Some(observed_span);
        Ok(observed_span)
    } else {
        Ok(cap)
    }
}

/// Outer endpoints `(0, 0)` and `(100, 100)` for a capacity-share curve whose
/// table does not reach the sensor limits yet.
fn with_outer_full_scale(
    mut table: Vec<(f64, f64)>,
    sensor_limits: Option<(f64, f64)>,
) -> Vec<(f64, f64)> {
    table.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some((s_min, s_max)) = sensor_limits else {
        return table;
    };
    if table.first().is_some_and(|p| p.0 > s_min + 1e-6) {
        table.insert(0, (round3(s_min), 0.0));
    }
    if table.last().is_some_and(|p| p.0 < s_max - 1e-6) {
        table.push((round3(s_max), 100.0));
    }
    table
}

/// Connect a same-unit table directly from its first and last points to the
/// identity at the ends of the defined range. With a trusted range, the
/// correction ends at the trusted ends and the reading passes through
/// unchanged from there to the sensor limits. Without one, the sensor limits
/// are the ends. The table passed in must start and end at observed readings.
pub fn with_outer_passthrough(
    mut table: Vec<(f64, f64)>,
    trusted: Option<TrustedRange>,
    sensor_limits: Option<(f64, f64)>,
) -> Vec<(f64, f64)> {
    table.sort_by(|a, b| a.0.total_cmp(&b.0));
    if table.is_empty() {
        return table;
    }
    let mut ranges = Vec::new();
    if let Some(tr) = trusted {
        ranges.push((tr.min, tr.max));
    }
    if let Some(limits) = sensor_limits {
        ranges.push(limits);
    }
    for (lo, hi) in ranges {
        if !lo.is_finite() || !hi.is_finite() || lo >= hi {
            continue;
        }
        if table.first().is_some_and(|p| p.0 > lo + 1e-6) {
            table.insert(0, (round3(lo), round3(lo)));
        }
        if table.last().is_some_and(|p| p.0 < hi - 1e-6) {
            table.push((round3(hi), round3(hi)));
        }
    }
    table
}

fn finish_table(
    mut table: Vec<(f64, f64)>,
    input: &FitInput,
    trusted: Option<TrustedRange>,
) -> Vec<(f64, f64)> {
    table.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9);
    if is_capacity_share(input) {
        with_outer_full_scale(table, input.sensor_limits)
    } else if input.same_unit {
        with_outer_passthrough(table, trusted, input.sensor_limits)
    } else {
        table
    }
}

/// Corrected reading in the sensor's native units. Inside the observed range
/// the fitted cumulative quantity is scaled so that the two observed ends
/// keep their own readings. Outside it the reading is unchanged.
fn native_corrected(x: f64, lo: f64, hi: f64, cumulative: &dyn Fn(f64) -> f64) -> f64 {
    if x <= lo || x >= hi {
        return x;
    }
    let g_lo = cumulative(lo);
    let delta = cumulative(hi) - g_lo;
    if delta.abs() < 1e-12 || !delta.is_finite() {
        return x;
    }
    lo + (hi - lo) * (cumulative(x) - g_lo) / delta
}

fn warn_outside_reference(input: &FitInput, x: f64, lo: f64, hi: f64, warnings: &mut Vec<String>) {
    if !input.same_unit && (x < lo - 1e-9 || x > hi + 1e-9) {
        warnings.push(format!(
            "The reference point at {} is outside the recorded data [{}, {}]. The curve was aligned using the nearest end of the recorded data.",
            round3(x),
            round3(lo),
            round3(hi)
        ));
    }
}

fn enforce_monotonicity(pts: &mut [(f64, f64)], mono: Monotonic, warnings: &mut Vec<String>) {
    match mono {
        Monotonic::Increasing => {
            for i in 1..pts.len() {
                if pts[i].1 < pts[i - 1].1 {
                    pts[i].1 = pts[i - 1].1;
                    if warnings.is_empty() {
                        warnings.push(
                            "Clamped a non-monotonic step to keep the curve increasing."
                                .to_string(),
                        );
                    }
                }
            }
        }
        Monotonic::Decreasing => {
            for i in 1..pts.len() {
                if pts[i].1 > pts[i - 1].1 {
                    pts[i].1 = pts[i - 1].1;
                    if warnings.is_empty() {
                        warnings.push(
                            "Clamped a non-monotonic step to keep the curve decreasing."
                                .to_string(),
                        );
                    }
                }
            }
        }
        Monotonic::None => {}
    }
}

fn is_visited(intervals: &[(f64, f64)], x: f64) -> bool {
    intervals
        .iter()
        .any(|&(lo, hi)| x >= lo - 1e-6 && x <= hi + 1e-6)
}

fn sample_table_grid(
    table: &[(f64, f64)],
    x_lo: f64,
    x_hi: f64,
    sd_y: f64,
    visited: &[(f64, f64)],
) -> Vec<CurvePoint> {
    let steps = 100usize;
    let span = (x_hi - x_lo).max(1e-6);
    (0..=steps)
        .map(|i| {
            let x = x_lo + span * (i as f64 / steps as f64);
            CurvePoint {
                x: round3(x),
                y: round3(eval_piecewise(table, x)),
                sd_y: round3(sd_y),
                visited: is_visited(visited, x),
            }
        })
        .collect()
}

fn reference_reliability(
    pts: &[AnchorObs],
    input: &FitInput,
    base_score: f64,
    repeat: f64,
) -> ReliabilityScore {
    let x_lo = pts.first().map(|p| p.x).unwrap_or(0.0);
    let x_hi = pts.last().map(|p| p.x).unwrap_or(x_lo);
    let domain = input
        .trusted_range
        .map(|r| (r.min, r.max))
        .or(input.sensor_limits);
    let (cov, bottom_gap, top_gap, largest_interior_gap) = match domain {
        Some((dom_lo, dom_hi)) if dom_hi > dom_lo + 1e-6 => {
            let span = dom_hi - dom_lo;
            let cov = ((x_hi - x_lo) / span).clamp(0.0, 1.0);
            let bg = ((x_lo - dom_lo).max(0.0) / span).clamp(0.0, 1.0);
            let tg = ((dom_hi - x_hi).max(0.0) / span).clamp(0.0, 1.0);
            let ig = pts
                .windows(2)
                .map(|w| (w[1].x - w[0].x).max(0.0) / span)
                .fold(0.0_f64, f64::max)
                .clamp(0.0, 1.0);
            (cov, bg, tg, ig)
        }
        _ => {
            let span = (x_hi - x_lo).max(1e-6);
            let ig = pts
                .windows(2)
                .map(|w| (w[1].x - w[0].x).max(0.0) / span)
                .fold(0.0_f64, f64::max)
                .clamp(0.0, 1.0);
            (1.0, 0.0, 0.0, ig)
        }
    };
    let score = (base_score * cov).clamp(0.0, 95.0);
    ReliabilityScore {
        score: round3(score),
        coverage_factor: round3(cov),
        precision_factor: 1.0,
        repeat_factor: repeat,
        visited_fraction: round3(cov),
        bottom_gap: round3(bottom_gap),
        top_gap: round3(top_gap),
        largest_interior_gap: round3(largest_interior_gap),
        uncertainty: 0.0,
        repeated_fraction: repeat,
        fill_chains: pts.len(),
    }
}

fn align_table_to_anchors(
    table: &mut Vec<(f64, f64)>,
    evaluation: &[(f64, f64)],
    anchors: &[AnchorObs],
    clamp_pct: bool,
    mono: Monotonic,
    warnings: &mut Vec<String>,
) {
    if table.is_empty() {
        return;
    }
    let valid: Vec<(f64, f64, f64)> = anchors
        .iter()
        .filter(|a| a.x.is_finite() && a.y_obs.is_finite() && a.sigma.is_finite())
        .map(|a| {
            let w = if a.sigma > 1e-6 {
                1.0 / (a.sigma * a.sigma)
            } else {
                1.0
            };
            (eval_piecewise(evaluation, a.x), a.y_obs, w)
        })
        .collect();
    if valid.is_empty() {
        return;
    }
    let mut sw = 0.0;
    let mut sy = 0.0;
    let mut so = 0.0;
    let mut syy = 0.0;
    let mut syo = 0.0;
    for &(y_cur, y_obs, w) in &valid {
        sw += w;
        sy += w * y_cur;
        so += w * y_obs;
        syy += w * y_cur * y_cur;
        syo += w * y_cur * y_obs;
    }
    let denom = sw * syy - sy * sy;
    let (scale, offset) = if valid.len() >= 2 && denom > 1e-9 {
        let a = (sw * syo - sy * so) / denom;
        let b = (so - a * sy) / sw;
        if a.is_finite() && b.is_finite() && a > 0.0 {
            (a, b)
        } else {
            (1.0, (so - sy) / sw)
        }
    } else {
        (1.0, (so - sy) / sw)
    };
    // Ensure interior anchor x-coordinates are present as knots so clamping
    // outer endpoints to [0, 100] does not pull interior anchor points away.
    let x_lo = table.first().unwrap().0;
    let x_hi = table.last().unwrap().0;
    let mut extra: Vec<(f64, f64)> = Vec::new();
    for a in anchors {
        if a.x.is_finite()
            && a.x > x_lo + 1e-6
            && a.x < x_hi - 1e-6
            && !table.iter().any(|p| (p.0 - a.x).abs() < 1e-6)
            && !extra.iter().any(|p| (p.0 - a.x).abs() < 1e-6)
        {
            extra.push((round3(a.x), eval_piecewise(table, a.x)));
        }
    }
    table.extend(extra);
    table.sort_by(|a, b| a.0.total_cmp(&b.0));
    for p in table.iter_mut() {
        let mut y = scale * p.1 + offset;
        if clamp_pct {
            y = y.clamp(0.0, 100.0);
        }
        p.1 = round3(y);
    }
    enforce_monotonicity(table, mono, warnings);
}

fn simple_reliability(score: f64, cov: f64, repeat: f64, chains: usize) -> ReliabilityScore {
    ReliabilityScore {
        score: round3(score),
        coverage_factor: cov,
        precision_factor: 1.0,
        repeat_factor: repeat,
        visited_fraction: cov,
        bottom_gap: 0.0,
        top_gap: 0.0,
        largest_interior_gap: 0.0,
        uncertainty: 0.0,
        repeated_fraction: repeat,
        fill_chains: chains,
    }
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// Render a standalone inline SVG containing both the calibration curve and
/// the deviation chart (using a -35%..+10% y axis for same-unit percentage
/// curves, with the note that values below 0 mean the gauge needle reads high).
pub fn render_svg_chart(result: &FitResult, opts: &ChartOptions) -> String {
    let w = opts.width.max(360) as f64;
    let h = opts.height.max(240) as f64;
    let total_h = h * 2.0 + 36.0;
    let pad_l = 56.0;
    let pad_r = 24.0;
    let pad_t = 34.0;
    let pad_b = 38.0;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;

    let x_min = result.curve_points.first().map(|p| p.x).unwrap_or(0.0);
    let x_max = result
        .curve_points
        .last()
        .map(|p| p.x)
        .unwrap_or(100.0)
        .max(x_min + 1e-6);
    let (y_min, y_max) = if result.same_unit {
        (x_min, x_max)
    } else {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for p in &result.curve_points {
            lo = lo.min(p.y);
            hi = hi.max(p.y);
        }
        if !lo.is_finite() || (hi - lo).abs() < 1e-6 {
            (0.0, 100.0)
        } else {
            (lo, hi)
        }
    };

    let map_x = |x: f64| pad_l + ((x - x_min) / (x_max - x_min)) * plot_w;
    let map_y1 = |y: f64| pad_t + plot_h - ((y - y_min) / (y_max - y_min).max(1e-6)) * plot_h;
    let dev_min = if result.same_unit { -35.0 } else { -20.0 };
    let dev_max = if result.same_unit { 10.0 } else { 20.0 };
    let y2_off = h + 24.0;
    let map_y2 = |d: f64| {
        let c = d.clamp(dev_min, dev_max);
        y2_off + pad_t + plot_h - ((c - dev_min) / (dev_max - dev_min)) * plot_h
    };

    let color = reliability_color(result.reliability.score);
    let mut svg = String::with_capacity(4096);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {total_h:.0}" width="{w:.0}" height="{total_h:.0}" style="background:#ffffff;font-family:sans-serif;font-size:11px">"##
    );
    let _ = writeln!(
        svg,
        r##"<text x="{pad_l}" y="20" font-weight="600" fill="#1f2937">{} (score {:.0}/100)</text>"##,
        escape_xml(&opts.title),
        result.reliability.score
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{pad_l}" y="{pad_t}" width="{plot_w}" height="{plot_h}" fill="#f9fafb" stroke="#d1d5db"/>"##
    );
    if result.same_unit {
        let _ = writeln!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#9ca3af" stroke-dasharray="4 4"/>"##,
            map_x(x_min),
            map_y1(y_min),
            map_x(x_max),
            map_y1(y_max)
        );
    }
    if let Some(ref_curve) = &opts.reference_curve
        && ref_curve.len() >= 2
    {
        let pts = polyline_points(ref_curve, &map_x, &map_y1);
        let _ = writeln!(
            svg,
            r##"<polyline fill="none" stroke="#2563eb" stroke-width="2" stroke-dasharray="6 3" points="{pts}"/>"##
        );
    }
    let curve_xy: Vec<(f64, f64)> = result.curve_points.iter().map(|p| (p.x, p.y)).collect();
    let pts1 = polyline_points(&curve_xy, &map_x, &map_y1);
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="{color}" stroke-width="2.5" points="{pts1}"/>"##
    );

    let _ = writeln!(
        svg,
        r##"<text x="{pad_l}" y="{:.1}" font-weight="600" fill="#1f2937">Deviation (below 0: gauge needle reads high)</text>"##,
        y2_off + 20.0
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{pad_l}" y="{:.1}" width="{plot_w}" height="{plot_h}" fill="#f9fafb" stroke="#d1d5db"/>"##,
        y2_off + pad_t
    );
    let zero_y = map_y2(0.0);
    let _ = writeln!(
        svg,
        r##"<line x1="{pad_l}" y1="{zero_y:.1}" x2="{:.1}" y2="{zero_y:.1}" stroke="#9ca3af" stroke-dasharray="4 4"/>"##,
        pad_l + plot_w
    );
    if let Some(ref_curve) = &opts.reference_curve
        && ref_curve.len() >= 2
    {
        let ref_dev: Vec<(f64, f64)> = ref_curve.iter().map(|&(x, y)| (x, y - x)).collect();
        let rpts = polyline_points(&ref_dev, &map_x, &map_y2);
        let _ = writeln!(
            svg,
            r##"<polyline fill="none" stroke="#2563eb" stroke-width="2" stroke-dasharray="6 3" points="{rpts}"/>"##
        );
    }
    let dev_xy: Vec<(f64, f64)> = result
        .curve_points
        .iter()
        .map(|p| (p.x, p.y - p.x))
        .collect();
    let pts2 = polyline_points(&dev_xy, &map_x, &map_y2);
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="{color}" stroke-width="2.5" points="{pts2}"/>"##
    );
    let _ = writeln!(svg, "</svg>");
    svg
}

pub fn render_convergence_html(frames: &[ProgressiveFrame], opts: &ChartOptions) -> String {
    let mut html = String::with_capacity(8192);
    let _ = writeln!(
        html,
        r##"<!doctype html><html><head><meta charset="utf-8">"##
    );
    let _ = writeln!(html, "<title>{}</title>", escape_xml(&opts.title));
    html.push_str(r##"<style>body{font-family:sans-serif;max-width:720px;margin:20px auto;padding:0 12px}.frame{display:none}.frame.active{display:block}.controls{display:flex;gap:10px;align-items:center;margin:12px 0}</style></head><body>
"##);
    let _ = writeln!(html, "<h2>{}</h2>", escape_xml(&opts.title));
    let _ = writeln!(
        html,
        r##"<div class="controls"><button id="play">Play</button><input id="scrub" type="range" min="0" max="{}" value="0"><span id="lbl"></span></div>"##,
        frames.len().saturating_sub(1)
    );
    let last_idx = frames.len().saturating_sub(1);
    for (i, frame) in frames.iter().enumerate() {
        let mut frame_opts = opts.clone();
        frame_opts.title = format!(
            "{} - {} ({}/{})",
            opts.title,
            frame.label,
            i + 1,
            frames.len()
        );
        if opts.reference_only_on_final && i != last_idx {
            frame_opts.reference_curve = None;
        }
        let cls = if i == 0 { "frame active" } else { "frame" };
        let _ = writeln!(html, r##"<div class="{cls}" data-step="{i}">"##);
        html.push_str(&render_svg_chart(&frame.result, &frame_opts));
        let _ = writeln!(html, "</div>");
    }
    html.push_str(r##"<script>const frames=[...document.querySelectorAll('.frame')];const scrub=document.getElementById('scrub');const lbl=document.getElementById('lbl');const play=document.getElementById('play');let idx=0,timer=null;function show(n){idx=Math.max(0,Math.min(frames.length-1,n));frames.forEach((f,i)=>f.classList.toggle('active',i===idx));scrub.value=idx;lbl.textContent=(idx+1)+' / '+frames.length;}scrub.oninput=()=>show(+scrub.value);play.onclick=()=>{if(timer){clearInterval(timer);timer=null;play.textContent='Play';}else{if(idx>=frames.length-1)show(0);play.textContent='Pause';timer=setInterval(()=>{if(idx>=frames.length-1){clearInterval(timer);timer=null;play.textContent='Play';}else show(idx+1);},450);}};show(0);</script></body></html>
"##);
    html
}

fn polyline_points(
    pts: &[(f64, f64)],
    map_x: &dyn Fn(f64) -> f64,
    map_y: &dyn Fn(f64) -> f64,
) -> String {
    let mut out = String::with_capacity(pts.len() * 14);
    for (i, &(x, y)) in pts.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{:.1},{:.1}", map_x(x), map_y(y));
    }
    out
}

fn reliability_color(score: f64) -> &'static str {
    if score >= 75.0 {
        "#16a34a"
    } else if score >= 45.0 {
        "#d97706"
    } else {
        "#dc2626"
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_point_reference_line_fits_temperature_sensor() {
        let input = FitInput {
            trusted_range: None,
            sensor_limits: None,
            same_unit: false,
            monotonic: Monotonic::Increasing,
            method: FitMethod::ReferenceLine,
            anchors: vec![
                AnchorObs {
                    x: 0.5,
                    y_obs: 0.0,
                    sigma: 0.1,
                },
                AnchorObs {
                    x: 4.5,
                    y_obs: 100.0,
                    sigma: 0.1,
                },
            ],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        assert_eq!(res.method_used, FitMethod::ReferenceLine);
        assert!((res.eval(2.5) - 50.0).abs() < 1e-6);
        assert!((res.eval(0.5) - 0.0).abs() < 1e-6);
        assert!((res.eval(4.5) - 100.0).abs() < 1e-6);
    }

    #[test]
    fn reference_line_refuses_duplicate_or_non_finite_points() {
        let dup = FitInput {
            method: FitMethod::ReferenceLine,
            anchors: vec![
                AnchorObs {
                    x: 1.0,
                    y_obs: 10.0,
                    sigma: 0.1,
                },
                AnchorObs {
                    x: 1.0,
                    y_obs: 20.0,
                    sigma: 0.1,
                },
            ],
            ..Default::default()
        };
        assert!(solve_curve(&dup).is_err());

        let nan = FitInput {
            method: FitMethod::ReferenceLine,
            anchors: vec![
                AnchorObs {
                    x: f64::NAN,
                    y_obs: 10.0,
                    sigma: 0.1,
                },
                AnchorObs {
                    x: 2.0,
                    y_obs: 20.0,
                    sigma: 0.1,
                },
            ],
            ..Default::default()
        };
        assert!(solve_curve(&nan).is_err());
    }

    #[test]
    fn measured_steps_chain_to_empty_and_full_capacity() {
        let input = FitInput {
            trusted_range: Some(TrustedRange {
                min: 5.0,
                max: 95.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            capacity: Some(100.0),
            capacity_fixed: true,
            method: FitMethod::MeasuredSteps,
            steps: vec![
                StepObs {
                    x_start: 10.0,
                    x_end: 50.0,
                    delta_obs: 30.0,
                    sigma: 0.5,
                },
                StepObs {
                    x_start: 50.0,
                    x_end: 90.0,
                    delta_obs: 50.0,
                    sigma: 0.5,
                },
            ],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        assert_eq!(res.table.first(), Some(&(0.0, 0.0)));
        assert_eq!(res.table.last(), Some(&(100.0, 100.0)));
        // Steps: 10..50 takes 30 L (0.75 L per %), 50..90 takes 50 L (1.25 L per %).
        // Outside the observed readings 10 and 90 the curve returns to identity.
        // The full capacity uses the average over all observed data: 80 L / 80 %.
        assert_eq!(res.table[1], (10.0, 10.0));
        assert_eq!(res.table[3], (90.0, 90.0));
        assert!(
            (res.eval(2.0) - 2.0).abs() < 1e-6,
            "eval(2)={}",
            res.eval(2.0)
        );
        assert!(
            (res.eval(98.0) - 98.0).abs() < 1e-6,
            "eval(98)={}",
            res.eval(98.0)
        );
    }

    #[test]
    fn integrated_rate_maps_the_sensor_range_to_empty_and_full_capacity() {
        // Synthetic nonlinear sender: true = (L/100)^2 * 100, tank 100 L.
        let true_pct = |l: f64| (l / 100.0).powi(2) * 100.0;
        let mut drives = Vec::new();
        for &(id, start_l, end_l) in &[
            ("d1", 92.0, 55.0),
            ("d2", 90.0, 40.0),
            ("d3", 70.0, 15.0),
            ("d4", 55.0, 5.0),
        ] {
            let mut pts = Vec::new();
            let f0 = true_pct(start_l);
            for k in 0..=12 {
                let l = start_l + (end_l - start_l) * (k as f64 / 12.0);
                let f = f0 - true_pct(l);
                pts.push(Point { l, f, sd: 0.5 });
            }
            drives.push(DrivingObs {
                id: id.to_string(),
                starts_after_jump: true,
                gap: 0.0,
                points: pts,
            });
        }

        // Default [0, 95] trusted range; recorded data end at 92 %. Above
        // that the curve follows the identity out to (100, 100).
        let res95 = solve_curve(&FitInput {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 95.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            method: FitMethod::IntegratedRate,
            drives: drives.clone(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(res95.table.first(), Some(&(0.0, 0.0)));
        assert_eq!(res95.table.last(), Some(&(100.0, 100.0)));
        assert!(
            (res95.eval(95.0) - 95.0).abs() < 1e-6,
            "eval(95)={}",
            res95.eval(95.0)
        );
        assert!(
            res95.eval(50.0) < 48.0,
            "eval(50)={} does not follow the fitted curve",
            res95.eval(50.0)
        );
        assert!(res95.eval(98.0) > res95.eval(95.0));
        assert!(res95.eval(98.0) < 100.0);
        assert!(
            (res95.estimated_capacity.unwrap() - 100.0).abs() < 8.0,
            "capacity {:?}",
            res95.estimated_capacity
        );
        assert!(res95.reliability.score > 40.0);

        // [0, 100] trusted range does not duplicate [0, 0] or [100, 100].
        let res100 = solve_curve(&FitInput {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 100.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            method: FitMethod::IntegratedRate,
            drives,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            res100
                .table
                .iter()
                .filter(|p| (p.0 - 100.0).abs() < 1e-6)
                .count(),
            1
        );
        assert_eq!(
            res100
                .table
                .iter()
                .filter(|p| (p.0 - 0.0).abs() < 1e-6)
                .count(),
            1
        );

        let svg = render_svg_chart(&res95, &ChartOptions::default());
        assert!(svg.contains("<svg") && svg.contains("Deviation") && !svg.contains(r#"\""#));
    }

    #[test]
    fn overlapping_fills_use_adaptive_solver_via_auto_and_reject_measured_steps() {
        // Linear 50 L tank with two separate overlapping fills of 20 L each:
        // 20 -> 60 % and 30 -> 70 %. Not a connected chain, so MeasuredSteps
        // is not offered and rejects explicitly, while Auto uses the adaptive
        // knot solver (Mixed) and recovers 50 L with 60 % -> 60 %.
        let base = FitInput {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 100.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            method: FitMethod::Auto,
            steps: vec![
                StepObs {
                    x_start: 20.0,
                    x_end: 60.0,
                    delta_obs: 20.0,
                    sigma: 0.5,
                },
                StepObs {
                    x_start: 30.0,
                    x_end: 70.0,
                    delta_obs: 20.0,
                    sigma: 0.5,
                },
            ],
            ..Default::default()
        };
        let methods = available_methods(&base);
        assert!(
            !methods.contains(&FitMethod::MeasuredSteps),
            "disconnected steps must not offer MeasuredSteps: {methods:?}"
        );
        assert!(methods.contains(&FitMethod::Mixed));

        let explicit = FitInput {
            method: FitMethod::MeasuredSteps,
            ..base.clone()
        };
        let err = solve_curve(&explicit).unwrap_err();
        assert!(
            err.to_lowercase().contains("not enough connected steps"),
            "unexpected error: {err}"
        );

        let res = solve_curve(&base).unwrap();
        assert_eq!(res.method_used, FitMethod::Mixed);
        let cap = res.estimated_capacity.expect("estimated capacity");
        assert!((cap - 50.0).abs() < 1.0, "expected ~50 L, got {cap}");
        assert!(
            (res.eval(60.0) - 60.0).abs() < 0.5,
            "eval(60)={}",
            res.eval(60.0)
        );
        assert_eq!(res.visited, vec![(20.0, 70.0)]);
    }

    #[test]
    fn disjoint_fills_leave_uncovered_range_unvisited_and_reject_measured_steps() {
        let base = FitInput {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 100.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            method: FitMethod::Auto,
            steps: vec![
                StepObs {
                    x_start: 10.0,
                    x_end: 30.0,
                    delta_obs: 10.0,
                    sigma: 0.5,
                },
                StepObs {
                    x_start: 60.0,
                    x_end: 80.0,
                    delta_obs: 10.0,
                    sigma: 0.5,
                },
            ],
            ..Default::default()
        };
        assert!(!available_methods(&base).contains(&FitMethod::MeasuredSteps));
        assert!(
            solve_curve(&FitInput {
                method: FitMethod::MeasuredSteps,
                ..base.clone()
            })
            .is_err()
        );
        let res = solve_curve(&base).unwrap();
        assert_eq!(res.method_used, FitMethod::Mixed);
        let cap = res.estimated_capacity.expect("estimated capacity");
        assert!((cap - 50.0).abs() < 1.0, "expected ~50 L, got {cap}");
        assert_eq!(res.visited, vec![(10.0, 30.0), (60.0, 80.0)]);
        assert!(
            (res.reliability.visited_fraction - 0.4).abs() < 1e-3,
            "cov={}",
            res.reliability.visited_fraction
        );
        // Uncovered gap (30..60) must be reported as unvisited.
        assert!(
            res.curve_points
                .iter()
                .filter(|p| p.x > 31.0 && p.x < 59.0)
                .all(|p| !p.visited)
        );
    }

    #[test]
    fn two_close_reference_points_have_low_coverage_and_score() {
        let input = FitInput {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 100.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            method: FitMethod::ReferenceLine,
            anchors: vec![
                AnchorObs {
                    x: 50.0,
                    y_obs: 48.0,
                    sigma: 0.5,
                },
                AnchorObs {
                    x: 52.0,
                    y_obs: 50.0,
                    sigma: 0.5,
                },
            ],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        assert!(
            (res.reliability.visited_fraction - 0.02).abs() < 1e-3,
            "cov={}",
            res.reliability.visited_fraction
        );
        assert!(
            res.reliability.score < 10.0,
            "score={}",
            res.reliability.score
        );
    }

    #[test]
    fn mixed_uses_reference_points_to_align_driving_curve() {
        let drives = vec![DrivingObs {
            id: "d1".into(),
            starts_after_jump: true,
            gap: 0.0,
            points: (0..=8)
                .map(|i| {
                    let l = 90.0 - i as f64 * 10.0;
                    let f = i as f64 * 5.0;
                    Point { l, f, sd: 0.5 }
                })
                .collect(),
        }];
        let input = FitInput {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 100.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            method: FitMethod::Mixed,
            drives,
            anchors: vec![
                AnchorObs {
                    x: 20.0,
                    y_obs: 10.0,
                    sigma: 0.2,
                },
                AnchorObs {
                    x: 80.0,
                    y_obs: 70.0,
                    sigma: 0.2,
                },
            ],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        assert!(
            (res.eval(20.0) - 10.0).abs() < 1.5,
            "eval(20)={}",
            res.eval(20.0)
        );
        assert!(
            (res.eval(80.0) - 70.0).abs() < 1.5,
            "eval(80)={}",
            res.eval(80.0)
        );
    }

    #[test]
    fn settled_stops_with_integrals_contribute_to_driving_fit() {
        let input = FitInput {
            trusted_range: Some(TrustedRange {
                min: 0.0,
                max: 100.0,
            }),
            sensor_limits: Some((0.0, 100.0)),
            same_unit: true,
            method: FitMethod::IntegratedRate,
            stops: vec![
                StopObs {
                    drive: 1,
                    x: 80.0,
                    sd_x: 0.3,
                    integral: Some(0.0),
                },
                StopObs {
                    drive: 1,
                    x: 50.0,
                    sd_x: 0.3,
                    integral: Some(15.0),
                },
                StopObs {
                    drive: 1,
                    x: 20.0,
                    sd_x: 0.3,
                    integral: Some(30.0),
                },
            ],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        let cap = res.estimated_capacity.expect("capacity from settled stops");
        assert!((cap - 50.0).abs() < 2.0, "cap={cap}");
    }

    #[test]
    fn battery_preset_driving_uses_voltage_range_percent_output_and_rate_direction() {
        let charge_pts: Vec<Point> = (0..=20)
            .map(|i| {
                let frac = i as f64 / 20.0;
                Point {
                    l: 11.8 + 0.8 * frac,
                    f: 80.0 * frac,
                    sd: 0.01,
                }
            })
            .collect();
        let discharge_pts: Vec<Point> = (0..=20)
            .map(|i| {
                let frac = i as f64 / 20.0;
                Point {
                    l: 12.6 - 1.0 * frac,
                    f: -100.0 * frac,
                    sd: 0.01,
                }
            })
            .collect();
        let input = FitInput {
            trusted_range: None,
            sensor_limits: None,
            same_unit: false,
            output_is_percent: true,
            rate_direction: 1,
            capacity: Some(100.0),
            method: FitMethod::Mixed,
            anchors: vec![AnchorObs {
                x: 12.6,
                y_obs: 100.0,
                sigma: 0.5,
            }],
            drives: vec![
                DrivingObs {
                    id: "charge".into(),
                    starts_after_jump: true,
                    gap: 0.0,
                    points: charge_pts,
                },
                DrivingObs {
                    id: "discharge".into(),
                    starts_after_jump: true,
                    gap: 0.0,
                    points: discharge_pts,
                },
            ],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        let x_first = res.table.first().unwrap().0;
        let x_last = res.table.last().unwrap().0;
        assert!(
            x_first >= 11.5 && x_last <= 12.7,
            "table should stay on battery voltage axis, got [{x_first}, {x_last}]"
        );
        let y_12_6 = eval_piecewise(&res.table, 12.6);
        let y_12_1 = eval_piecewise(&res.table, 12.1);
        let y_11_6 = eval_piecewise(&res.table, 11.6);
        assert!(
            (y_12_6 - 100.0).abs() < 2.0,
            "12.6 V should be ~100 %, got {y_12_6}"
        );
        assert!(
            (y_12_1 - 50.0).abs() < 4.0,
            "12.1 V should be ~50 %, got {y_12_1}"
        );
        assert!(y_11_6 < 5.0, "11.6 V should be ~0 %, got {y_11_6}");
    }

    #[test]
    fn battery_preset_measured_steps_scale_ah_to_percent() {
        let input = FitInput {
            trusted_range: None,
            sensor_limits: None,
            same_unit: false,
            output_is_percent: true,
            rate_direction: 1,
            capacity: Some(80.0),
            method: FitMethod::MeasuredSteps,
            anchors: vec![AnchorObs {
                x: 12.6,
                y_obs: 100.0,
                sigma: 0.5,
            }],
            steps: vec![StepObs {
                x_start: 12.0,
                x_end: 12.6,
                delta_obs: 40.0,
                sigma: 0.5,
            }],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        let y_lo = eval_piecewise(&res.table, 12.0);
        let y_hi = eval_piecewise(&res.table, 12.6);
        assert!(
            (y_lo - 50.0).abs() < 0.5,
            "12.0 V should be 50 %, got {y_lo}"
        );
        assert!(
            (y_hi - 100.0).abs() < 0.5,
            "12.6 V should be 100 %, got {y_hi}"
        );
    }

    #[test]
    fn non_percent_different_unit_driving_outputs_integrated_unit() {
        let pts: Vec<Point> = (0..=10)
            .map(|i| {
                let frac = i as f64 / 10.0;
                Point {
                    l: 12.6 - 1.0 * frac,
                    f: 60.0 * frac,
                    sd: 0.01,
                }
            })
            .collect();
        let input = FitInput {
            trusted_range: None,
            sensor_limits: None,
            same_unit: false,
            output_is_percent: false,
            rate_direction: -1,
            method: FitMethod::IntegratedRate,
            drives: vec![DrivingObs {
                id: "d1".into(),
                starts_after_jump: true,
                gap: 0.0,
                points: pts,
            }],
            ..Default::default()
        };
        let res = solve_curve(&input).unwrap();
        let y_lo = eval_piecewise(&res.table, 11.6);
        let y_hi = eval_piecewise(&res.table, 12.6);
        assert!(y_lo.abs() < 1.0, "y_lo={y_lo}");
        assert!((y_hi - 60.0).abs() < 2.0, "y_hi={y_hi}");
    }
    fn battery_unit_inputs() -> Vec<FitInput> {
        let mut out = Vec::new();
        for method in [
            FitMethod::MeasuredSteps,
            FitMethod::IntegratedRate,
            FitMethod::Mixed,
            FitMethod::Auto,
        ] {
            let mut input = FitInput {
                trusted_range: None,
                sensor_limits: None,
                same_unit: false,
                output_is_percent: false,
                rate_direction: -1,
                method,
                ..Default::default()
            };
            if method == FitMethod::MeasuredSteps {
                input.steps = vec![
                    StepObs {
                        x_start: 12.0,
                        x_end: 12.3,
                        delta_obs: 40.0,
                        sigma: 0.5,
                    },
                    StepObs {
                        x_start: 12.3,
                        x_end: 12.6,
                        delta_obs: 80.0,
                        sigma: 0.5,
                    },
                ];
            } else {
                input.drives = vec![DrivingObs {
                    id: "d1".into(),
                    starts_after_jump: true,
                    gap: 0.0,
                    points: (0..=10)
                        .map(|i| {
                            let frac = i as f64 / 10.0;
                            Point {
                                l: 12.6 - 0.6 * frac,
                                f: 120.0 * frac,
                                sd: 0.01,
                            }
                        })
                        .collect(),
                }];
            }
            out.push(input);
        }
        out
    }

    fn battery_reference(y_obs: f64) -> Vec<AnchorObs> {
        vec![AnchorObs {
            x: 12.6,
            y_obs,
            sigma: 0.5,
        }]
    }

    #[test]
    fn amp_hour_output_without_reference_keeps_relative_values_and_warns() {
        for input in battery_unit_inputs() {
            let res = solve_curve(&input).unwrap();
            let method = input.method;
            assert!(res.eval(12.0).abs() < 1.0, "{method:?}: {:?}", res.table);
            assert!(
                (res.eval(12.6) - 120.0).abs() < 3.0,
                "{method:?}: {:?}",
                res.table
            );
            if method == FitMethod::MeasuredSteps {
                assert_eq!(res.table, vec![(12.0, 0.0), (12.3, 40.0), (12.6, 120.0)]);
            }
            assert!(
                res.warnings.iter().any(|w| w == RELATIVE_PHYSICAL_WARNING),
                "{method:?}: {:?}",
                res.warnings
            );

            let with_capacity = solve_curve(&FitInput {
                capacity: Some(300.0),
                capacity_fixed: true,
                ..input.clone()
            })
            .unwrap();
            assert_eq!(res.table, with_capacity.table, "{method:?}");

            let anchored = solve_curve(&FitInput {
                anchors: battery_reference(200.0),
                ..input.clone()
            })
            .unwrap();
            assert!(
                (anchored.eval(12.6) - 200.0).abs() < 3.0,
                "{method:?}: {:?}",
                anchored.table
            );
            assert!(
                !anchored
                    .warnings
                    .iter()
                    .any(|w| w == RELATIVE_PHYSICAL_WARNING),
                "{method:?}: {:?}",
                anchored.warnings
            );

            if method != FitMethod::MeasuredSteps {
                let frames = solve_curve_progressive(&input).unwrap();
                assert!(!frames.is_empty());
                for frame in frames {
                    assert!(
                        frame
                            .result
                            .warnings
                            .iter()
                            .any(|w| w == RELATIVE_PHYSICAL_WARNING)
                    );
                }
            }
        }
    }

    #[test]
    fn amp_hour_output_reports_relative_values_and_monotonicity_clamping() {
        let mut input = battery_unit_inputs().remove(0);
        input.steps[1].delta_obs = -10.0;
        input.steps[0].delta_obs = 40.0;
        let res = solve_curve(&input).unwrap();
        assert!(res.warnings.iter().any(|w| w.contains("non-monotonic")));
        assert!(res.warnings.iter().any(|w| w == RELATIVE_PHYSICAL_WARNING));
    }

    #[test]
    fn percent_output_without_reference_is_refused() {
        for mut input in battery_unit_inputs() {
            input.output_is_percent = true;
            for capacity in [Some(300.0), Some(60.0)] {
                input.capacity = capacity;
                let err = solve_curve(&input).unwrap_err();
                assert_eq!(err, PERCENT_NEEDS_REFERENCE, "{:?}", input.method);
            }
            input.capacity = None;
            let err = solve_curve(&input).unwrap_err();
            assert!(err.contains("reference point"), "{err}");
            assert!(err.contains("Ah output"), "{err}");
            if input.method != FitMethod::MeasuredSteps {
                assert!(solve_curve_progressive(&input).is_err());
            }
        }
    }

    #[test]
    fn percent_output_without_capacity_is_refused() {
        for mut input in battery_unit_inputs() {
            input.output_is_percent = true;
            input.anchors = battery_reference(80.0);
            for capacity in [None, Some(0.0), Some(-10.0), Some(f64::NAN)] {
                input.capacity = capacity;
                let err = solve_curve(&input).unwrap_err();
                assert!(err.contains("configured capacity"), "{err}");
                assert!(err.contains("Ah output"), "{err}");
            }
        }
    }

    #[test]
    fn percent_output_with_reference_and_capacity_uses_both() {
        for mut input in battery_unit_inputs() {
            input.output_is_percent = true;
            input.capacity = Some(300.0);
            input.anchors = battery_reference(80.0);
            let res = solve_curve(&input).unwrap();
            let method = input.method;
            assert!(
                (res.eval(12.6) - 80.0).abs() < 1.0,
                "{method:?}: {:?}",
                res.table
            );
            assert!(
                (res.eval(12.0) - 40.0).abs() < 2.0,
                "{method:?}: {:?}",
                res.table
            );
            if method == FitMethod::MeasuredSteps {
                assert_eq!(res.table, vec![(12.0, 40.0), (12.3, 53.333), (12.6, 80.0)]);
            }
            assert!(res.warnings.is_empty(), "{method:?}: {:?}", res.warnings);
        }
    }
    #[test]
    fn percent_output_maps_configured_native_endpoints_without_reference_or_capacity() {
        for (offset, factor) in [(0.0, 1.0), (312.0, 1.0)] {
            for mut input in battery_unit_inputs() {
                input.output_is_percent = true;
                // Transform the voltage data into another native range.
                let tx =
                    |x: f64| offset + (x - 12.0) * factor + if offset == 0.0 { 12.0 } else { 0.0 };
                for st in &mut input.steps {
                    st.x_start = tx(st.x_start);
                    st.x_end = tx(st.x_end);
                }
                for d in &mut input.drives {
                    for pt in &mut d.points {
                        pt.l = tx(pt.l);
                    }
                }
                let lo = tx(12.0);
                let hi = tx(12.6);
                input.trusted_range = Some(TrustedRange { min: lo, max: hi });
                let res = solve_curve(&input).unwrap();
                let method = input.method;
                assert!(
                    (res.eval(lo) - 0.0).abs() < 0.01,
                    "{method:?}: {:?}",
                    res.table
                );
                assert!(
                    (res.eval(hi) - 100.0).abs() < 0.01,
                    "{method:?}: {:?}",
                    res.table
                );
                let mid = res.eval(tx(12.3));
                let expected = if method == FitMethod::MeasuredSteps {
                    100.0 / 3.0
                } else {
                    50.0
                };
                assert!(
                    (mid - expected).abs() < 2.0,
                    "{method:?}: mid={mid}, {:?}",
                    res.table
                );
                assert!(res.warnings.is_empty(), "{method:?}: {:?}", res.warnings);

                let mut with_capacity = input.clone();
                with_capacity.capacity = Some(300.0);
                assert_eq!(solve_curve(&with_capacity).unwrap().table, res.table);

                let mut limits = input.clone();
                limits.trusted_range = None;
                limits.sensor_limits = Some((lo, hi));
                let from_limits = solve_curve(&limits).unwrap();
                assert!((from_limits.eval(lo)).abs() < 0.01);
                assert!((from_limits.eval(hi) - 100.0).abs() < 0.01);

                let mut anchored = with_capacity.clone();
                anchored.anchors = vec![AnchorObs {
                    x: hi,
                    y_obs: 80.0,
                    sigma: 0.5,
                }];
                let prev = solve_curve(&anchored).unwrap();
                assert!(
                    (prev.eval(hi) - 80.0).abs() < 1.0,
                    "{method:?}: {:?}",
                    prev.table
                );

                if method != FitMethod::MeasuredSteps {
                    let frames = solve_curve_progressive(&input).unwrap();
                    assert!(!frames.is_empty());
                    for frame in frames {
                        assert!((frame.result.eval(lo)).abs() < 0.01);
                        assert!((frame.result.eval(hi) - 100.0).abs() < 0.01);
                    }
                }
            }
        }
    }

    #[test]
    fn percent_output_continues_to_configured_endpoints_beyond_recorded_data() {
        for mut input in battery_unit_inputs() {
            input.output_is_percent = true;
            input.trusted_range = Some(TrustedRange {
                min: 11.7,
                max: 12.9,
            });
            let res = solve_curve(&input).unwrap();
            let method = input.method;
            assert!((res.eval(11.7)).abs() < 0.01, "{method:?}: {:?}", res.table);
            assert!(
                (res.eval(12.9) - 100.0).abs() < 0.01,
                "{method:?}: {:?}",
                res.table
            );
            assert!(
                res.eval(12.0) > 5.0,
                "lowest observed reading must not become 0 %: {method:?}: {:?}",
                res.table
            );
            assert!(
                res.warnings
                    .iter()
                    .any(|w| w.contains("do not reach both configured endpoints")),
                "{method:?}: {:?}",
                res.warnings
            );

            input.anchors = battery_reference(80.0);
            let without_capacity = solve_curve(&input).unwrap();
            assert_eq!(without_capacity.table, res.table, "{method:?}");

            input.anchors.clear();
            input.trusted_range = Some(TrustedRange {
                min: 13.0,
                max: 12.0,
            });
            assert!(solve_curve(&input).is_err());
        }
    }

    fn middle_range_input(method: FitMethod) -> FitInput {
        let mut input = FitInput {
            trusted_range: Some(TrustedRange {
                min: 10.0,
                max: 90.0,
            }),
            sensor_limits: None,
            same_unit: true,
            output_is_percent: false,
            method,
            ..Default::default()
        };
        if method == FitMethod::MeasuredSteps {
            input.steps = vec![
                StepObs {
                    x_start: 20.0,
                    x_end: 50.0,
                    delta_obs: 10.0,
                    sigma: 0.5,
                },
                StepObs {
                    x_start: 50.0,
                    x_end: 80.0,
                    delta_obs: 50.0,
                    sigma: 0.5,
                },
            ];
        } else {
            let mut points = Vec::new();
            for k in 0..=12 {
                let l = 80.0 - 5.0 * k as f64;
                let level = if l <= 50.0 {
                    (l - 20.0) / 3.0
                } else {
                    10.0 + (l - 50.0) * 5.0 / 3.0
                };
                points.push(Point {
                    l,
                    f: 60.0 - level,
                    sd: 0.2,
                });
            }
            input.drives = vec![DrivingObs {
                id: "middle".into(),
                starts_after_jump: true,
                gap: 0.0,
                points,
            }];
        }
        input
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64, res: &FitResult) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual={actual}, expected={expected}, table={:?}",
            res.table
        );
    }

    #[test]
    fn same_unit_fit_keeps_observed_shape_and_anchors_to_defined_range() {
        for method in [
            FitMethod::MeasuredSteps,
            FitMethod::IntegratedRate,
            FitMethod::Mixed,
        ] {
            // Only a trusted range: its ends bound the corrected curve.
            let input = middle_range_input(method);
            let res = solve_curve(&input).unwrap();
            assert_eq!(res.table.first(), Some(&(10.0, 10.0)), "{method:?}");
            assert_eq!(res.table.last(), Some(&(90.0, 90.0)), "{method:?}");
            assert_eq!(res.table[1].0, 20.0, "{method:?}: {:?}", res.table);
            assert_eq!(
                res.table[res.table.len() - 2].0,
                80.0,
                "{method:?}: {:?}",
                res.table
            );
            assert_close(res.eval(20.0), 20.0, 0.01, &res);
            assert_close(res.eval(80.0), 80.0, 0.01, &res);
            assert!(
                res.eval(50.0) < 45.0,
                "{method:?}: fitted middle is missing: {:?}",
                res.table
            );
            assert_close(res.eval(15.0), (10.0 + res.eval(20.0)) / 2.0, 0.01, &res);
            assert_close(res.eval(85.0), (90.0 + res.eval(80.0)) / 2.0, 0.01, &res);

            // Capacity-share percentage: outer ends are the sensor limits.
            let share = FitInput {
                sensor_limits: Some((0.0, 100.0)),
                output_is_percent: true,
                ..input.clone()
            };
            let shared = solve_curve(&share).unwrap();
            assert_eq!(shared.table.first(), Some(&(0.0, 0.0)));
            assert_eq!(shared.table.last(), Some(&(100.0, 100.0)));
            assert!(!shared.table.iter().any(|p| p.0 == 10.0 || p.0 == 90.0));
            for cp in &shared.curve_points {
                assert_close(cp.y, shared.eval(cp.x), 0.01, &shared);
            }

            // A different trusted range outside the same data must not change
            // the fitted values inside the data.
            let wider = solve_curve(&FitInput {
                trusted_range: Some(TrustedRange {
                    min: 0.0,
                    max: 100.0,
                }),
                ..share.clone()
            })
            .unwrap();
            for x in [20.0, 35.0, 50.0, 65.0, 80.0] {
                assert_close(wider.eval(x), shared.eval(x), 1.0, &wider);
            }
        }

        // Reference-only fits keep their own values and run straight from the
        // outer references to identity, with either kind of defined range.
        for method in [FitMethod::ReferenceLine, FitMethod::ReferencePoints] {
            for (trusted, limits, lo, hi) in [
                (
                    Some(TrustedRange {
                        min: 10.0,
                        max: 90.0,
                    }),
                    None,
                    10.0,
                    90.0,
                ),
                (None, Some((0.0, 100.0)), 0.0, 100.0),
            ] {
                let input = FitInput {
                    trusted_range: trusted,
                    sensor_limits: limits,
                    same_unit: true,
                    output_is_percent: false,
                    method,
                    anchors: vec![
                        AnchorObs {
                            x: 20.0,
                            y_obs: 30.0,
                            sigma: 0.5,
                        },
                        AnchorObs {
                            x: 80.0,
                            y_obs: 60.0,
                            sigma: 0.5,
                        },
                    ],
                    ..Default::default()
                };
                let res = solve_curve(&input).unwrap();
                assert_eq!(
                    res.table,
                    vec![(lo, lo), (20.0, 30.0), (80.0, 60.0), (hi, hi)],
                    "{method:?}"
                );
            }
        }
    }

    #[test]
    fn reference_points_outside_observed_data_use_lines_to_identity_endpoints() {
        for method in [FitMethod::MeasuredSteps, FitMethod::Mixed] {
            let base = middle_range_input(method);
            let unanchored = solve_curve(&base).unwrap();
            assert_close(unanchored.eval(15.0), 15.0, 0.01, &unanchored);

            for (x, y) in [(15.0, 18.0), (85.0, 80.0)] {
                let input = FitInput {
                    anchors: vec![AnchorObs {
                        x,
                        y_obs: y,
                        sigma: 0.5,
                    }],
                    ..base.clone()
                };
                let res = solve_curve(&input).unwrap();
                let shift = y - unanchored.eval(x);
                for inside in [20.0, 50.0, 80.0] {
                    assert_close(
                        res.eval(inside),
                        unanchored.eval(inside) + shift,
                        0.01,
                        &res,
                    );
                }
                assert_eq!(res.table.first(), Some(&(10.0, 10.0)));
                assert_eq!(res.table.last(), Some(&(90.0, 90.0)));
                assert!(!res.table.iter().any(|p| p.0 == x), "{:?}", res.table);
                let low = res.eval(20.0);
                let high = res.eval(80.0);
                let expected = if x < 20.0 {
                    10.0 + (low - 10.0) * (x - 10.0) / 10.0
                } else {
                    high + (90.0 - high) * (x - 80.0) / 10.0
                };
                assert_close(res.eval(x), expected, 0.01, &res);

                let share = FitInput {
                    sensor_limits: Some((0.0, 100.0)),
                    output_is_percent: true,
                    ..input
                };
                let shared = solve_curve(&share).unwrap();
                let shared_base = solve_curve(&FitInput {
                    anchors: Vec::new(),
                    ..share.clone()
                })
                .unwrap();
                let shared_shift = y - shared_base.eval(x);
                assert_close(
                    shared.eval(50.0),
                    shared_base.eval(50.0) + shared_shift,
                    0.01,
                    &shared,
                );
            }
        }
    }

    #[test]
    fn different_unit_table_covers_only_observed_data() {
        for mut input in battery_unit_inputs() {
            input.trusted_range = Some(TrustedRange {
                min: 11.0,
                max: 14.0,
            });
            input.sensor_limits = Some((10.0, 16.0));
            let res = solve_curve(&input).unwrap();
            let method = input.method;
            assert_eq!(res.table.first().unwrap().0, 12.0, "{method:?}");
            assert_eq!(res.table.last().unwrap().0, 12.6, "{method:?}");
            assert_close(res.eval(12.0), 0.0, 0.01, &res);
            assert_close(res.eval(12.6), 120.0, 3.0, &res);

            let outside = FitInput {
                anchors: vec![AnchorObs {
                    x: 13.5,
                    y_obs: 200.0,
                    sigma: 0.5,
                }],
                ..input.clone()
            };
            let anchored = solve_curve(&outside).unwrap();
            assert_eq!(anchored.table.first().unwrap().0, 12.0, "{method:?}");
            assert_eq!(anchored.table.last().unwrap().0, 12.6, "{method:?}");
            assert_close(anchored.eval(12.6), 200.0, 0.01, &anchored);
            assert!(
                anchored
                    .warnings
                    .iter()
                    .any(|w| w.contains("outside the recorded data")),
                "{method:?}: {:?}",
                anchored.warnings
            );

            let percent = solve_curve(&FitInput {
                output_is_percent: true,
                capacity: Some(300.0),
                ..outside
            })
            .unwrap();
            assert_eq!(percent.table.first().unwrap().0, 12.0, "{method:?}");
            assert_eq!(percent.table.last().unwrap().0, 12.6, "{method:?}");

            if method == FitMethod::Mixed {
                let frames = solve_curve_progressive(&input).unwrap();
                for frame in frames {
                    assert_eq!(frame.result.table, res.table);
                }
            }
        }
    }
}
