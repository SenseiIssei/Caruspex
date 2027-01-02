//! Fixed-layout bucket and raw record types, exact combine operations, and
//! little-endian serialization.

use super::HistogramConfig;

/// Invalid marker for `u32` millisecond offsets inside a bucket.
pub(crate) const INVALID_OFFSET: u32 = 0xFFFF_FFFF;

/// Canonical quiet NaN used as the invalid marker for `f64` bucket fields.
pub(crate) const INVALID_F64: f64 = f64::from_bits(0x7ff8_0000_0000_0000);

/// Raw record validity flag: bit 0 set when the reading is valid.
pub(crate) const RAW_FLAG_VALID: u32 = 0x0000_0001;

/// Raw record validity flag: bit 1 set when a gap/discontinuity preceded this reading.
pub(crate) const RAW_FLAG_GAP_BEFORE: u32 = 0x0000_0002;

/// Fixed payload size of a single-series raw record (excluding torn-write framing).
pub(crate) const RAW_RECORD_BYTES: usize = 24;

/// Fixed payload size of an economy raw record (excluding torn-write framing).
pub(crate) const ECONOMY_RAW_RECORD_BYTES: usize = 32;

/// Fixed payload size of an increment bucket without histogram: 13 slots of 8 bytes.
pub(crate) const INCREMENT_BUCKET_BASE_BYTES: usize = 104;

/// Fixed payload size of a level bucket without optional cubes/fourth/histogram: 15 slots.
pub(crate) const LEVEL_BUCKET_BASE_BYTES: usize = 120;

/// Fixed payload size of a level bucket with optional cubes and fourth powers: 17 slots.
pub(crate) const LEVEL_BUCKET_WITH_MOMENTS_BYTES: usize = 136;

/// Fixed payload size of an economy bucket without histogram: 26 slots of 8 bytes.
pub(crate) const ECONOMY_BUCKET_BASE_BYTES: usize = 208;

/// Returns `true` if `v` is valid (finite, not NaN).
#[inline]
pub(crate) fn is_valid_f64(v: f64) -> bool {
    v.is_finite()
}

/// Converts an absolute UTC time to a `u32` millisecond offset from `bucket_start`.
#[inline]
pub(crate) fn time_to_offset_ms(bucket_start: u32, time: f64) -> u32 {
    if !time.is_finite() {
        return INVALID_OFFSET;
    }
    let ms = ((time - bucket_start as f64) * 1000.0).round();
    if ms <= 0.0 {
        0
    } else if ms >= (INVALID_OFFSET - 1) as f64 {
        INVALID_OFFSET - 1
    } else {
        ms as u32
    }
}

/// Converts a `u32` millisecond offset back to an absolute UTC time in seconds.
#[inline]
pub(crate) fn offset_ms_to_time(bucket_start: u32, offset_ms: u32) -> Option<f64> {
    if offset_ms == INVALID_OFFSET {
        None
    } else {
        Some(bucket_start as f64 + offset_ms as f64 / 1000.0)
    }
}

/// Rebases a `u32` millisecond offset from `src_start` to `dst_start`.
#[inline]
pub(crate) fn rebase_offset_ms(src_start: u32, src_offset_ms: u32, dst_start: u32) -> u32 {
    if src_offset_ms == INVALID_OFFSET {
        return INVALID_OFFSET;
    }
    let delta_ms = (src_start as i64 - dst_start as i64) * 1000 + src_offset_ms as i64;
    if delta_ms <= 0 {
        0
    } else if delta_ms >= (INVALID_OFFSET - 1) as i64 {
        INVALID_OFFSET - 1
    } else {
        delta_ms as u32
    }
}

#[inline]
fn combine_min_f64_off(va: f64, ta: u32, vb: f64, tb: u32) -> (f64, u32) {
    match (va.is_finite(), vb.is_finite()) {
        (false, false) => (INVALID_F64, INVALID_OFFSET),
        (false, true) => (vb, tb),
        (true, false) => (va, ta),
        (true, true) => {
            if vb < va {
                (vb, tb)
            } else {
                (va, ta)
            }
        }
    }
}

#[inline]
fn combine_max_f64_off(va: f64, ta: u32, vb: f64, tb: u32) -> (f64, u32) {
    match (va.is_finite(), vb.is_finite()) {
        (false, false) => (INVALID_F64, INVALID_OFFSET),
        (false, true) => (vb, tb),
        (true, false) => (va, ta),
        (true, true) => {
            if vb > va {
                (vb, tb)
            } else {
                (va, ta)
            }
        }
    }
}

#[inline]
fn combine_min_abs(va: f64, ta: Option<f64>, vb: f64, tb: Option<f64>) -> (f64, Option<f64>) {
    match (va.is_finite(), vb.is_finite()) {
        (false, false) => (INVALID_F64, None),
        (false, true) => (vb, tb),
        (true, false) => (va, ta),
        (true, true) => {
            if vb < va {
                (vb, tb)
            } else {
                (va, ta)
            }
        }
    }
}

#[inline]
fn combine_max_abs(va: f64, ta: Option<f64>, vb: f64, tb: Option<f64>) -> (f64, Option<f64>) {
    match (va.is_finite(), vb.is_finite()) {
        (false, false) => (INVALID_F64, None),
        (false, true) => (vb, tb),
        (true, false) => (va, ta),
        (true, true) => {
            if vb > va {
                (vb, tb)
            } else {
                (va, ta)
            }
        }
    }
}

#[inline]
fn combine_error(a: f64, b: f64) -> f64 {
    if a.is_finite() && b.is_finite() {
        a + b
    } else {
        INVALID_F64
    }
}

#[inline]
fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn read_f64_le(buf: &[u8], off: usize) -> f64 {
    f64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

#[inline]
fn write_u32_le(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_f64_le(out: &mut Vec<u8>, v: f64) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// One raw record of a single-input (increment or level) store: 24 bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RawRecord {
    pub(crate) time: f64,
    pub(crate) value: f64,
    pub(crate) flags: u32,
}

impl RawRecord {
    pub(crate) fn to_bytes(self) -> [u8; RAW_RECORD_BYTES] {
        let mut out = [0u8; RAW_RECORD_BYTES];
        out[0..8].copy_from_slice(&self.time.to_le_bytes());
        out[8..16].copy_from_slice(&self.value.to_le_bytes());
        out[16..20].copy_from_slice(&self.flags.to_le_bytes());
        out[20..24].copy_from_slice(&0u32.to_le_bytes());
        out
    }

    pub(crate) fn from_bytes(buf: &[u8]) -> Result<Self, String> {
        if buf.len() < RAW_RECORD_BYTES {
            return Err("raw record buffer too short".to_string());
        }
        Ok(Self {
            time: read_f64_le(buf, 0),
            value: read_f64_le(buf, 8),
            flags: read_u32_le(buf, 16),
        })
    }

    pub(crate) fn is_valid(&self) -> bool {
        (self.flags & RAW_FLAG_VALID) != 0 && self.value.is_finite()
    }

    pub(crate) fn has_gap_before(&self) -> bool {
        (self.flags & RAW_FLAG_GAP_BEFORE) != 0
    }
}

/// One raw record of an economy store (paired distance and fuel): 32 bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EconomyRawRecord {
    pub(crate) time: f64,
    pub(crate) distance: f64,
    pub(crate) fuel: f64,
    pub(crate) flags: u32,
}

impl EconomyRawRecord {
    pub(crate) fn to_bytes(self) -> [u8; ECONOMY_RAW_RECORD_BYTES] {
        let mut out = [0u8; ECONOMY_RAW_RECORD_BYTES];
        out[0..8].copy_from_slice(&self.time.to_le_bytes());
        out[8..16].copy_from_slice(&self.distance.to_le_bytes());
        out[16..24].copy_from_slice(&self.fuel.to_le_bytes());
        out[24..28].copy_from_slice(&self.flags.to_le_bytes());
        out[28..32].copy_from_slice(&0u32.to_le_bytes());
        out
    }

    pub(crate) fn from_bytes(buf: &[u8]) -> Result<Self, String> {
        if buf.len() < ECONOMY_RAW_RECORD_BYTES {
            return Err("economy raw record buffer too short".to_string());
        }
        Ok(Self {
            time: read_f64_le(buf, 0),
            distance: read_f64_le(buf, 8),
            fuel: read_f64_le(buf, 16),
            flags: read_u32_le(buf, 24),
        })
    }

    pub(crate) fn is_valid(&self) -> bool {
        (self.flags & RAW_FLAG_VALID) != 0 && self.distance.is_finite() && self.fuel.is_finite()
    }

    pub(crate) fn has_gap_before(&self) -> bool {
        (self.flags & RAW_FLAG_GAP_BEFORE) != 0
    }
}

/// Fixed-layout increment series bucket: 13 slots (104 bytes) + optional histogram.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct IncrementBucket {
    pub(crate) start_time: u32,
    pub(crate) count: u32,
    pub(crate) covered_secs: f64,
    pub(crate) first_time_ms: u32,
    pub(crate) last_time_ms: u32,
    pub(crate) sum: f64,
    pub(crate) integral_rate_sq: f64,
    pub(crate) integral_rate_cube: f64,
    pub(crate) integral_rate_fourth: f64,
    pub(crate) min_rate: f64,
    pub(crate) max_rate: f64,
    pub(crate) min_rate_time_ms: u32,
    pub(crate) max_rate_time_ms: u32,
    pub(crate) resolution_error: f64,
    pub(crate) interpolation_error: f64,
    pub(crate) longest_gap: f64,
    pub(crate) histogram: Vec<f64>,
}

impl IncrementBucket {
    /// Creates an empty bucket positioned at `start_time` on the UTC grid.
    pub(crate) fn empty(start_time: u32, hist_bins: usize) -> Self {
        Self {
            start_time,
            count: 0,
            covered_secs: 0.0,
            first_time_ms: INVALID_OFFSET,
            last_time_ms: INVALID_OFFSET,
            sum: 0.0,
            integral_rate_sq: 0.0,
            integral_rate_cube: 0.0,
            integral_rate_fourth: 0.0,
            min_rate: INVALID_F64,
            max_rate: INVALID_F64,
            min_rate_time_ms: INVALID_OFFSET,
            max_rate_time_ms: INVALID_OFFSET,
            resolution_error: 0.0,
            interpolation_error: 0.0,
            longest_gap: 0.0,
            histogram: vec![0.0; hist_bins],
        }
    }

    pub(crate) fn is_data_bucket(&self) -> bool {
        self.count > 0 || self.covered_secs > 0.0
    }

    /// Adds one increment interval (or a sub-interval split at a 1 s boundary)
    /// into this bucket. `is_reading_end` is true only for the bucket holding
    /// the end timestamp of the raw reading so `count` is not double-counted.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn add_interval(
        &mut self,
        sub_dt: f64,
        sub_amount: f64,
        rate: f64,
        event_time: f64,
        is_reading_end: bool,
        sensor_step: Option<f64>,
        sub_interp_error: Option<f64>,
        hist_cfg: &HistogramConfig,
    ) {
        if sub_dt > 0.0 {
            let r2 = rate * rate;
            let r3 = r2 * rate;
            let r4 = r2 * r2;
            self.covered_secs += sub_dt;
            self.sum += sub_amount;
            self.integral_rate_sq += r2 * sub_dt;
            self.integral_rate_cube += r3 * sub_dt;
            self.integral_rate_fourth += r4 * sub_dt;

            let off = time_to_offset_ms(self.start_time, event_time);
            let (mn, mnt) = combine_min_f64_off(self.min_rate, self.min_rate_time_ms, rate, off);
            self.min_rate = mn;
            self.min_rate_time_ms = mnt;
            let (mx, mxt) = combine_max_f64_off(self.max_rate, self.max_rate_time_ms, rate, off);
            self.max_rate = mx;
            self.max_rate_time_ms = mxt;

            match sensor_step {
                Some(step) if step.is_finite() => {
                    self.resolution_error =
                        combine_error(self.resolution_error, 0.5 * step.abs() * sub_dt);
                }
                _ => self.resolution_error = INVALID_F64,
            }
            match sub_interp_error {
                Some(err) if err.is_finite() => {
                    self.interpolation_error = combine_error(self.interpolation_error, err.abs());
                }
                _ => self.interpolation_error = INVALID_F64,
            }

            if let Some(bin) = hist_cfg.bin_index(rate)
                && bin < self.histogram.len()
            {
                let add = match hist_cfg.mode {
                    super::HistogramMode::Seconds => sub_dt,
                    super::HistogramMode::Readings => {
                        if is_reading_end {
                            1.0
                        } else {
                            0.0
                        }
                    }
                    super::HistogramMode::None => 0.0,
                };
                self.histogram[bin] += add;
            }
        }

        if is_reading_end {
            let off = time_to_offset_ms(self.start_time, event_time);
            if self.last_time_ms != INVALID_OFFSET {
                let prev_t = self.start_time as f64 + self.last_time_ms as f64 / 1000.0;
                let gap = (event_time - prev_t).max(0.0);
                if gap > self.longest_gap {
                    self.longest_gap = gap;
                }
            }
            self.count = self.count.saturating_add(1);
            if self.first_time_ms == INVALID_OFFSET || off < self.first_time_ms {
                self.first_time_ms = off;
            }
            if self.last_time_ms == INVALID_OFFSET || off > self.last_time_ms {
                self.last_time_ms = off;
            }
        }
    }

    /// Combines a chronologically later (or same-start) child bucket into
    /// `self`, rebasing all millisecond offsets to `self.start_time`.
    pub(crate) fn combine_from(&mut self, child: &Self) {
        if !child.is_data_bucket() {
            return;
        }
        let c_first = rebase_offset_ms(child.start_time, child.first_time_ms, self.start_time);
        let c_last = rebase_offset_ms(child.start_time, child.last_time_ms, self.start_time);
        let c_min_t = rebase_offset_ms(child.start_time, child.min_rate_time_ms, self.start_time);
        let c_max_t = rebase_offset_ms(child.start_time, child.max_rate_time_ms, self.start_time);

        if !self.is_data_bucket() {
            self.count = child.count;
            self.covered_secs = child.covered_secs;
            self.first_time_ms = c_first;
            self.last_time_ms = c_last;
            self.sum = child.sum;
            self.integral_rate_sq = child.integral_rate_sq;
            self.integral_rate_cube = child.integral_rate_cube;
            self.integral_rate_fourth = child.integral_rate_fourth;
            self.min_rate = child.min_rate;
            self.max_rate = child.max_rate;
            self.min_rate_time_ms = c_min_t;
            self.max_rate_time_ms = c_max_t;
            self.resolution_error = child.resolution_error;
            self.interpolation_error = child.interpolation_error;
            self.longest_gap = child.longest_gap;
            for (dst, &src) in self.histogram.iter_mut().zip(&child.histogram) {
                *dst = src;
            }
            return;
        }

        if self.last_time_ms != INVALID_OFFSET && child.first_time_ms != INVALID_OFFSET {
            let t_prev = self.start_time as f64 + self.last_time_ms as f64 / 1000.0;
            let t_next = child.start_time as f64 + child.first_time_ms as f64 / 1000.0;
            let inter_gap = (t_next - t_prev).max(0.0);
            self.longest_gap = self.longest_gap.max(child.longest_gap).max(inter_gap);
        } else {
            self.longest_gap = self.longest_gap.max(child.longest_gap);
        }

        self.count = self.count.saturating_add(child.count);
        self.covered_secs += child.covered_secs;
        if self.first_time_ms == INVALID_OFFSET
            || (c_first != INVALID_OFFSET && c_first < self.first_time_ms)
        {
            self.first_time_ms = c_first;
        }
        if self.last_time_ms == INVALID_OFFSET
            || (c_last != INVALID_OFFSET && c_last > self.last_time_ms)
        {
            self.last_time_ms = c_last;
        }
        self.sum += child.sum;
        self.integral_rate_sq += child.integral_rate_sq;
        self.integral_rate_cube += child.integral_rate_cube;
        self.integral_rate_fourth += child.integral_rate_fourth;

        let (mn, mnt) = combine_min_f64_off(
            self.min_rate,
            self.min_rate_time_ms,
            child.min_rate,
            c_min_t,
        );
        self.min_rate = mn;
        self.min_rate_time_ms = mnt;
        let (mx, mxt) = combine_max_f64_off(
            self.max_rate,
            self.max_rate_time_ms,
            child.max_rate,
            c_max_t,
        );
        self.max_rate = mx;
        self.max_rate_time_ms = mxt;

        self.resolution_error = combine_error(self.resolution_error, child.resolution_error);
        self.interpolation_error =
            combine_error(self.interpolation_error, child.interpolation_error);

        for (dst, &src) in self.histogram.iter_mut().zip(&child.histogram) {
            *dst += src;
        }
    }

    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(INCREMENT_BUCKET_BASE_BYTES + self.histogram.len() * 8);
        write_u32_le(&mut out, self.start_time);
        write_u32_le(&mut out, self.count);
        write_f64_le(&mut out, self.covered_secs);
        write_u32_le(&mut out, self.first_time_ms);
        write_u32_le(&mut out, self.last_time_ms);
        write_f64_le(&mut out, self.sum);
        write_f64_le(&mut out, self.integral_rate_sq);
        write_f64_le(&mut out, self.integral_rate_cube);
        write_f64_le(&mut out, self.integral_rate_fourth);
        write_f64_le(&mut out, self.min_rate);
        write_f64_le(&mut out, self.max_rate);
        write_u32_le(&mut out, self.min_rate_time_ms);
        write_u32_le(&mut out, self.max_rate_time_ms);
        write_f64_le(&mut out, self.resolution_error);
        write_f64_le(&mut out, self.interpolation_error);
        write_f64_le(&mut out, self.longest_gap);
        for &b in &self.histogram {
            write_f64_le(&mut out, b);
        }
        out
    }

    pub(crate) fn from_bytes(buf: &[u8], hist_bins: usize) -> Result<Self, String> {
        let expected = INCREMENT_BUCKET_BASE_BYTES + hist_bins * 8;
        if buf.len() < expected {
            return Err(format!(
                "increment bucket buffer too short: {} < {}",
                buf.len(),
                expected
            ));
        }
        let mut histogram = Vec::with_capacity(hist_bins);
        for i in 0..hist_bins {
            histogram.push(read_f64_le(buf, INCREMENT_BUCKET_BASE_BYTES + i * 8));
        }
        Ok(Self {
            start_time: read_u32_le(buf, 0),
            count: read_u32_le(buf, 4),
            covered_secs: read_f64_le(buf, 8),
            first_time_ms: read_u32_le(buf, 16),
            last_time_ms: read_u32_le(buf, 20),
            sum: read_f64_le(buf, 24),
            integral_rate_sq: read_f64_le(buf, 32),
            integral_rate_cube: read_f64_le(buf, 40),
            integral_rate_fourth: read_f64_le(buf, 48),
            min_rate: read_f64_le(buf, 56),
            max_rate: read_f64_le(buf, 64),
            min_rate_time_ms: read_u32_le(buf, 72),
            max_rate_time_ms: read_u32_le(buf, 76),
            resolution_error: read_f64_le(buf, 80),
            interpolation_error: read_f64_le(buf, 88),
            longest_gap: read_f64_le(buf, 96),
            histogram,
        })
    }
}

/// Fixed-layout level series bucket: 15 base slots (120 bytes), 17 slots with
/// optional cubes and fourth powers (136 bytes), plus optional histogram.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LevelBucket {
    pub(crate) start_time: u32,
    pub(crate) count: u32,
    pub(crate) covered_secs: f64,
    pub(crate) sum: f64,
    pub(crate) sum_sq: f64,
    pub(crate) integral: f64,
    pub(crate) integral_sq: f64,
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) min_time_ms: u32,
    pub(crate) max_time_ms: u32,
    pub(crate) first: f64,
    pub(crate) last: f64,
    pub(crate) first_time_ms: u32,
    pub(crate) last_time_ms: u32,
    pub(crate) resolution_error: f64,
    pub(crate) interpolation_error: f64,
    pub(crate) longest_gap: f64,
    pub(crate) sum_cube: f64,
    pub(crate) sum_fourth: f64,
    pub(crate) histogram: Vec<f64>,
}

impl LevelBucket {
    pub(crate) fn empty(start_time: u32, hist_bins: usize) -> Self {
        Self {
            start_time,
            count: 0,
            covered_secs: 0.0,
            sum: 0.0,
            sum_sq: 0.0,
            integral: 0.0,
            integral_sq: 0.0,
            min: INVALID_F64,
            max: INVALID_F64,
            min_time_ms: INVALID_OFFSET,
            max_time_ms: INVALID_OFFSET,
            first: INVALID_F64,
            last: INVALID_F64,
            first_time_ms: INVALID_OFFSET,
            last_time_ms: INVALID_OFFSET,
            resolution_error: 0.0,
            interpolation_error: 0.0,
            longest_gap: 0.0,
            sum_cube: 0.0,
            sum_fourth: 0.0,
            histogram: vec![0.0; hist_bins],
        }
    }

    pub(crate) fn is_data_bucket(&self) -> bool {
        self.count > 0 || self.covered_secs > 0.0
    }

    /// Adds a single discrete reading `(time, value)` to this bucket.
    pub(crate) fn add_reading(&mut self, time: f64, value: f64, hist_cfg: &HistogramConfig) {
        let off = time_to_offset_ms(self.start_time, time);
        if self.last_time_ms != INVALID_OFFSET {
            let prev_t = self.start_time as f64 + self.last_time_ms as f64 / 1000.0;
            let gap = (time - prev_t).max(0.0);
            if gap > self.longest_gap {
                self.longest_gap = gap;
            }
        }
        let v2 = value * value;
        self.count = self.count.saturating_add(1);
        self.sum += value;
        self.sum_sq += v2;
        self.sum_cube += v2 * value;
        self.sum_fourth += v2 * v2;

        let (mn, mnt) = combine_min_f64_off(self.min, self.min_time_ms, value, off);
        self.min = mn;
        self.min_time_ms = mnt;
        let (mx, mxt) = combine_max_f64_off(self.max, self.max_time_ms, value, off);
        self.max = mx;
        self.max_time_ms = mxt;

        if self.first_time_ms == INVALID_OFFSET || off < self.first_time_ms {
            self.first = value;
            self.first_time_ms = off;
        }
        if self.last_time_ms == INVALID_OFFSET || off >= self.last_time_ms {
            self.last = value;
            self.last_time_ms = off;
        }

        if hist_cfg.mode == super::HistogramMode::Readings
            && let Some(bin) = hist_cfg.bin_index(value)
            && bin < self.histogram.len()
        {
            self.histogram[bin] += 1.0;
        }
    }

    /// Adds a linearly interpolated covered interval from value `a` to value `b`
    /// over duration `dt` inside this bucket.
    /// `full_abs_dv` is `|v1 - v0|` of the full reading-to-reading interval so
    /// that splitting across 1 s boundaries preserves the exact worst-case
    /// interpolation error bound `0.5 * |v1 - v0| * (t1 - t0)`.
    pub(crate) fn add_interval(
        &mut self,
        dt: f64,
        a: f64,
        b: f64,
        full_abs_dv: f64,
        sensor_step: Option<f64>,
        hist_cfg: &HistogramConfig,
    ) {
        if dt <= 0.0 {
            return;
        }
        self.covered_secs += dt;
        self.integral += 0.5 * (a + b) * dt;
        self.integral_sq += dt * (a * a + a * b + b * b) / 3.0;
        match sensor_step {
            Some(step) if step.is_finite() => {
                self.resolution_error = combine_error(self.resolution_error, 0.5 * step.abs() * dt);
            }
            _ => self.resolution_error = INVALID_F64,
        }
        self.interpolation_error = combine_error(self.interpolation_error, 0.5 * full_abs_dv * dt);

        if hist_cfg.mode == super::HistogramMode::Seconds {
            let mid = 0.5 * (a + b);
            if let Some(bin) = hist_cfg.bin_index(mid)
                && bin < self.histogram.len()
            {
                self.histogram[bin] += dt;
            }
        }
    }

    /// Combines a chronologically later (or same-start) child bucket into
    /// `self`, rebasing millisecond offsets to `self.start_time`.
    pub(crate) fn combine_from(&mut self, child: &Self) {
        if !child.is_data_bucket() {
            return;
        }
        let c_min_t = rebase_offset_ms(child.start_time, child.min_time_ms, self.start_time);
        let c_max_t = rebase_offset_ms(child.start_time, child.max_time_ms, self.start_time);
        let c_first_t = rebase_offset_ms(child.start_time, child.first_time_ms, self.start_time);
        let c_last_t = rebase_offset_ms(child.start_time, child.last_time_ms, self.start_time);

        if !self.is_data_bucket() {
            self.count = child.count;
            self.covered_secs = child.covered_secs;
            self.sum = child.sum;
            self.sum_sq = child.sum_sq;
            self.integral = child.integral;
            self.integral_sq = child.integral_sq;
            self.min = child.min;
            self.max = child.max;
            self.min_time_ms = c_min_t;
            self.max_time_ms = c_max_t;
            self.first = child.first;
            self.last = child.last;
            self.first_time_ms = c_first_t;
            self.last_time_ms = c_last_t;
            self.resolution_error = child.resolution_error;
            self.interpolation_error = child.interpolation_error;
            self.longest_gap = child.longest_gap;
            self.sum_cube = child.sum_cube;
            self.sum_fourth = child.sum_fourth;
            for (dst, &src) in self.histogram.iter_mut().zip(&child.histogram) {
                *dst = src;
            }
            return;
        }

        if self.last_time_ms != INVALID_OFFSET && child.first_time_ms != INVALID_OFFSET {
            let t_prev = self.start_time as f64 + self.last_time_ms as f64 / 1000.0;
            let t_next = child.start_time as f64 + child.first_time_ms as f64 / 1000.0;
            let inter_gap = (t_next - t_prev).max(0.0);
            self.longest_gap = self.longest_gap.max(child.longest_gap).max(inter_gap);
        } else {
            self.longest_gap = self.longest_gap.max(child.longest_gap);
        }

        self.count = self.count.saturating_add(child.count);
        self.covered_secs += child.covered_secs;
        self.sum += child.sum;
        self.sum_sq += child.sum_sq;
        self.integral += child.integral;
        self.integral_sq += child.integral_sq;
        self.sum_cube += child.sum_cube;
        self.sum_fourth += child.sum_fourth;

        let (mn, mnt) = combine_min_f64_off(self.min, self.min_time_ms, child.min, c_min_t);
        self.min = mn;
        self.min_time_ms = mnt;
        let (mx, mxt) = combine_max_f64_off(self.max, self.max_time_ms, child.max, c_max_t);
        self.max = mx;
        self.max_time_ms = mxt;

        if self.first_time_ms == INVALID_OFFSET && c_first_t != INVALID_OFFSET {
            self.first = child.first;
            self.first_time_ms = c_first_t;
        }
        if c_last_t != INVALID_OFFSET {
            self.last = child.last;
            self.last_time_ms = c_last_t;
        }

        self.resolution_error = combine_error(self.resolution_error, child.resolution_error);
        self.interpolation_error =
            combine_error(self.interpolation_error, child.interpolation_error);

        for (dst, &src) in self.histogram.iter_mut().zip(&child.histogram) {
            *dst += src;
        }
    }

    pub(crate) fn to_bytes(&self, include_higher_moments: bool) -> Vec<u8> {
        let base = if include_higher_moments {
            LEVEL_BUCKET_WITH_MOMENTS_BYTES
        } else {
            LEVEL_BUCKET_BASE_BYTES
        };
        let mut out = Vec::with_capacity(base + self.histogram.len() * 8);
        write_u32_le(&mut out, self.start_time);
        write_u32_le(&mut out, self.count);
        write_f64_le(&mut out, self.covered_secs);
        write_f64_le(&mut out, self.sum);
        write_f64_le(&mut out, self.sum_sq);
        write_f64_le(&mut out, self.integral);
        write_f64_le(&mut out, self.integral_sq);
        write_f64_le(&mut out, self.min);
        write_f64_le(&mut out, self.max);
        write_u32_le(&mut out, self.min_time_ms);
        write_u32_le(&mut out, self.max_time_ms);
        write_f64_le(&mut out, self.first);
        write_f64_le(&mut out, self.last);
        write_u32_le(&mut out, self.first_time_ms);
        write_u32_le(&mut out, self.last_time_ms);
        write_f64_le(&mut out, self.resolution_error);
        write_f64_le(&mut out, self.interpolation_error);
        write_f64_le(&mut out, self.longest_gap);
        if include_higher_moments {
            write_f64_le(&mut out, self.sum_cube);
            write_f64_le(&mut out, self.sum_fourth);
        }
        for &b in &self.histogram {
            write_f64_le(&mut out, b);
        }
        out
    }

    pub(crate) fn from_bytes(
        buf: &[u8],
        include_higher_moments: bool,
        hist_bins: usize,
    ) -> Result<Self, String> {
        let base = if include_higher_moments {
            LEVEL_BUCKET_WITH_MOMENTS_BYTES
        } else {
            LEVEL_BUCKET_BASE_BYTES
        };
        let expected = base + hist_bins * 8;
        if buf.len() < expected {
            return Err(format!(
                "level bucket buffer too short: {} < {}",
                buf.len(),
                expected
            ));
        }
        let (sum_cube, sum_fourth) = if include_higher_moments {
            (read_f64_le(buf, 120), read_f64_le(buf, 128))
        } else {
            (INVALID_F64, INVALID_F64)
        };
        let mut histogram = Vec::with_capacity(hist_bins);
        for i in 0..hist_bins {
            histogram.push(read_f64_le(buf, base + i * 8));
        }
        Ok(Self {
            start_time: read_u32_le(buf, 0),
            count: read_u32_le(buf, 4),
            covered_secs: read_f64_le(buf, 8),
            sum: read_f64_le(buf, 16),
            sum_sq: read_f64_le(buf, 24),
            integral: read_f64_le(buf, 32),
            integral_sq: read_f64_le(buf, 40),
            min: read_f64_le(buf, 48),
            max: read_f64_le(buf, 56),
            min_time_ms: read_u32_le(buf, 64),
            max_time_ms: read_u32_le(buf, 68),
            first: read_f64_le(buf, 72),
            last: read_f64_le(buf, 80),
            first_time_ms: read_u32_le(buf, 88),
            last_time_ms: read_u32_le(buf, 92),
            resolution_error: read_f64_le(buf, 96),
            interpolation_error: read_f64_le(buf, 104),
            longest_gap: read_f64_le(buf, 112),
            sum_cube,
            sum_fourth,
            histogram,
        })
    }
}

/// Fixed-layout economy bucket: 26 slots (208 bytes) + optional histogram.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EconomyBucket {
    // Shared (4 slots)
    pub(crate) start_time: u32,
    pub(crate) count: u32,
    pub(crate) covered_secs: f64,
    pub(crate) first_time_ms: u32,
    pub(crate) last_time_ms: u32,
    pub(crate) longest_gap: f64,
    // Distance (9 slots)
    pub(crate) dist_sum: f64,
    pub(crate) dist_integral_rate_sq: f64,
    pub(crate) dist_integral_rate_cube: f64,
    pub(crate) dist_integral_rate_fourth: f64,
    pub(crate) dist_min_rate: f64,
    pub(crate) dist_max_rate: f64,
    pub(crate) dist_min_rate_time_ms: u32,
    pub(crate) dist_max_rate_time_ms: u32,
    pub(crate) dist_resolution_error: f64,
    pub(crate) dist_interpolation_error: f64,
    // Fuel (9 slots)
    pub(crate) fuel_sum: f64,
    pub(crate) fuel_integral_rate_sq: f64,
    pub(crate) fuel_integral_rate_cube: f64,
    pub(crate) fuel_integral_rate_fourth: f64,
    pub(crate) fuel_min_rate: f64,
    pub(crate) fuel_max_rate: f64,
    pub(crate) fuel_min_rate_time_ms: u32,
    pub(crate) fuel_max_rate_time_ms: u32,
    pub(crate) fuel_resolution_error: f64,
    pub(crate) fuel_interpolation_error: f64,
    // Pair (4 slots)
    pub(crate) cross_term: f64,
    pub(crate) min_economy: f64,
    pub(crate) max_economy: f64,
    pub(crate) min_economy_time_ms: u32,
    pub(crate) max_economy_time_ms: u32,
    // Optional histogram
    pub(crate) histogram: Vec<f64>,
}

impl EconomyBucket {
    pub(crate) fn empty(start_time: u32, hist_bins: usize) -> Self {
        Self {
            start_time,
            count: 0,
            covered_secs: 0.0,
            first_time_ms: INVALID_OFFSET,
            last_time_ms: INVALID_OFFSET,
            longest_gap: 0.0,
            dist_sum: 0.0,
            dist_integral_rate_sq: 0.0,
            dist_integral_rate_cube: 0.0,
            dist_integral_rate_fourth: 0.0,
            dist_min_rate: INVALID_F64,
            dist_max_rate: INVALID_F64,
            dist_min_rate_time_ms: INVALID_OFFSET,
            dist_max_rate_time_ms: INVALID_OFFSET,
            dist_resolution_error: 0.0,
            dist_interpolation_error: 0.0,
            fuel_sum: 0.0,
            fuel_integral_rate_sq: 0.0,
            fuel_integral_rate_cube: 0.0,
            fuel_integral_rate_fourth: 0.0,
            fuel_min_rate: INVALID_F64,
            fuel_max_rate: INVALID_F64,
            fuel_min_rate_time_ms: INVALID_OFFSET,
            fuel_max_rate_time_ms: INVALID_OFFSET,
            fuel_resolution_error: 0.0,
            fuel_interpolation_error: 0.0,
            cross_term: 0.0,
            min_economy: INVALID_F64,
            max_economy: INVALID_F64,
            min_economy_time_ms: INVALID_OFFSET,
            max_economy_time_ms: INVALID_OFFSET,
            histogram: vec![0.0; hist_bins],
        }
    }

    pub(crate) fn is_data_bucket(&self) -> bool {
        self.count > 0 || self.covered_secs > 0.0
    }

    /// Adds one paired distance/fuel increment interval (or sub-interval).
    /// Intervals with zero fuel are skipped for min/max economy (never 0 or inf).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn add_interval(
        &mut self,
        sub_dt: f64,
        sub_dist: f64,
        sub_fuel: f64,
        dist_rate: f64,
        fuel_rate: f64,
        event_time: f64,
        is_reading_end: bool,
        dist_step: Option<f64>,
        sub_dist_interp_err: Option<f64>,
        fuel_step: Option<f64>,
        sub_fuel_interp_err: Option<f64>,
        hist_cfg: &HistogramConfig,
    ) {
        if sub_dt > 0.0 {
            let dr2 = dist_rate * dist_rate;
            let fr2 = fuel_rate * fuel_rate;
            self.covered_secs += sub_dt;
            self.dist_sum += sub_dist;
            self.dist_integral_rate_sq += dr2 * sub_dt;
            self.dist_integral_rate_cube += dr2 * dist_rate * sub_dt;
            self.dist_integral_rate_fourth += dr2 * dr2 * sub_dt;

            self.fuel_sum += sub_fuel;
            self.fuel_integral_rate_sq += fr2 * sub_dt;
            self.fuel_integral_rate_cube += fr2 * fuel_rate * sub_dt;
            self.fuel_integral_rate_fourth += fr2 * fr2 * sub_dt;

            self.cross_term += dist_rate * fuel_rate * sub_dt;

            let off = time_to_offset_ms(self.start_time, event_time);
            let (dmn, dmnt) = combine_min_f64_off(
                self.dist_min_rate,
                self.dist_min_rate_time_ms,
                dist_rate,
                off,
            );
            self.dist_min_rate = dmn;
            self.dist_min_rate_time_ms = dmnt;
            let (dmx, dmxt) = combine_max_f64_off(
                self.dist_max_rate,
                self.dist_max_rate_time_ms,
                dist_rate,
                off,
            );
            self.dist_max_rate = dmx;
            self.dist_max_rate_time_ms = dmxt;

            let (fmn, fmnt) = combine_min_f64_off(
                self.fuel_min_rate,
                self.fuel_min_rate_time_ms,
                fuel_rate,
                off,
            );
            self.fuel_min_rate = fmn;
            self.fuel_min_rate_time_ms = fmnt;
            let (fmx, fmxt) = combine_max_f64_off(
                self.fuel_max_rate,
                self.fuel_max_rate_time_ms,
                fuel_rate,
                off,
            );
            self.fuel_max_rate = fmx;
            self.fuel_max_rate_time_ms = fmxt;

            if sub_fuel > 0.0 {
                let econ = sub_dist / sub_fuel;
                if econ.is_finite() {
                    let (emn, emnt) =
                        combine_min_f64_off(self.min_economy, self.min_economy_time_ms, econ, off);
                    self.min_economy = emn;
                    self.min_economy_time_ms = emnt;
                    let (emx, emxt) =
                        combine_max_f64_off(self.max_economy, self.max_economy_time_ms, econ, off);
                    self.max_economy = emx;
                    self.max_economy_time_ms = emxt;
                }
            }

            match dist_step {
                Some(step) if step.is_finite() => {
                    self.dist_resolution_error =
                        combine_error(self.dist_resolution_error, 0.5 * step.abs() * sub_dt);
                }
                _ => self.dist_resolution_error = INVALID_F64,
            }
            match sub_dist_interp_err {
                Some(err) if err.is_finite() => {
                    self.dist_interpolation_error =
                        combine_error(self.dist_interpolation_error, err.abs());
                }
                _ => self.dist_interpolation_error = INVALID_F64,
            }
            match fuel_step {
                Some(step) if step.is_finite() => {
                    self.fuel_resolution_error =
                        combine_error(self.fuel_resolution_error, 0.5 * step.abs() * sub_dt);
                }
                _ => self.fuel_resolution_error = INVALID_F64,
            }
            match sub_fuel_interp_err {
                Some(err) if err.is_finite() => {
                    self.fuel_interpolation_error =
                        combine_error(self.fuel_interpolation_error, err.abs());
                }
                _ => self.fuel_interpolation_error = INVALID_F64,
            }

            if let Some(bin) = hist_cfg.bin_index(dist_rate)
                && bin < self.histogram.len()
            {
                let add = match hist_cfg.mode {
                    super::HistogramMode::Seconds => sub_dt,
                    super::HistogramMode::Readings => {
                        if is_reading_end {
                            1.0
                        } else {
                            0.0
                        }
                    }
                    super::HistogramMode::None => 0.0,
                };
                self.histogram[bin] += add;
            }
        }

        if is_reading_end {
            let off = time_to_offset_ms(self.start_time, event_time);
            if self.last_time_ms != INVALID_OFFSET {
                let prev_t = self.start_time as f64 + self.last_time_ms as f64 / 1000.0;
                let gap = (event_time - prev_t).max(0.0);
                if gap > self.longest_gap {
                    self.longest_gap = gap;
                }
            }
            self.count = self.count.saturating_add(1);
            if self.first_time_ms == INVALID_OFFSET || off < self.first_time_ms {
                self.first_time_ms = off;
            }
            if self.last_time_ms == INVALID_OFFSET || off > self.last_time_ms {
                self.last_time_ms = off;
            }
        }
    }

    /// Combines a chronologically later (or same-start) child bucket into `self`.
    pub(crate) fn combine_from(&mut self, child: &Self) {
        if !child.is_data_bucket() {
            return;
        }
        let c_first = rebase_offset_ms(child.start_time, child.first_time_ms, self.start_time);
        let c_last = rebase_offset_ms(child.start_time, child.last_time_ms, self.start_time);
        let c_dmin_t = rebase_offset_ms(
            child.start_time,
            child.dist_min_rate_time_ms,
            self.start_time,
        );
        let c_dmax_t = rebase_offset_ms(
            child.start_time,
            child.dist_max_rate_time_ms,
            self.start_time,
        );
        let c_fmin_t = rebase_offset_ms(
            child.start_time,
            child.fuel_min_rate_time_ms,
            self.start_time,
        );
        let c_fmax_t = rebase_offset_ms(
            child.start_time,
            child.fuel_max_rate_time_ms,
            self.start_time,
        );
        let c_emin_t =
            rebase_offset_ms(child.start_time, child.min_economy_time_ms, self.start_time);
        let c_emax_t =
            rebase_offset_ms(child.start_time, child.max_economy_time_ms, self.start_time);

        if !self.is_data_bucket() {
            self.count = child.count;
            self.covered_secs = child.covered_secs;
            self.first_time_ms = c_first;
            self.last_time_ms = c_last;
            self.longest_gap = child.longest_gap;
            self.dist_sum = child.dist_sum;
            self.dist_integral_rate_sq = child.dist_integral_rate_sq;
            self.dist_integral_rate_cube = child.dist_integral_rate_cube;
            self.dist_integral_rate_fourth = child.dist_integral_rate_fourth;
            self.dist_min_rate = child.dist_min_rate;
            self.dist_max_rate = child.dist_max_rate;
            self.dist_min_rate_time_ms = c_dmin_t;
            self.dist_max_rate_time_ms = c_dmax_t;
            self.dist_resolution_error = child.dist_resolution_error;
            self.dist_interpolation_error = child.dist_interpolation_error;
            self.fuel_sum = child.fuel_sum;
            self.fuel_integral_rate_sq = child.fuel_integral_rate_sq;
            self.fuel_integral_rate_cube = child.fuel_integral_rate_cube;
            self.fuel_integral_rate_fourth = child.fuel_integral_rate_fourth;
            self.fuel_min_rate = child.fuel_min_rate;
            self.fuel_max_rate = child.fuel_max_rate;
            self.fuel_min_rate_time_ms = c_fmin_t;
            self.fuel_max_rate_time_ms = c_fmax_t;
            self.fuel_resolution_error = child.fuel_resolution_error;
            self.fuel_interpolation_error = child.fuel_interpolation_error;
            self.cross_term = child.cross_term;
            self.min_economy = child.min_economy;
            self.max_economy = child.max_economy;
            self.min_economy_time_ms = c_emin_t;
            self.max_economy_time_ms = c_emax_t;
            for (dst, &src) in self.histogram.iter_mut().zip(&child.histogram) {
                *dst = src;
            }
            return;
        }

        if self.last_time_ms != INVALID_OFFSET && child.first_time_ms != INVALID_OFFSET {
            let t_prev = self.start_time as f64 + self.last_time_ms as f64 / 1000.0;
            let t_next = child.start_time as f64 + child.first_time_ms as f64 / 1000.0;
            let inter_gap = (t_next - t_prev).max(0.0);
            self.longest_gap = self.longest_gap.max(child.longest_gap).max(inter_gap);
        } else {
            self.longest_gap = self.longest_gap.max(child.longest_gap);
        }

        self.count = self.count.saturating_add(child.count);
        self.covered_secs += child.covered_secs;
        if self.first_time_ms == INVALID_OFFSET
            || (c_first != INVALID_OFFSET && c_first < self.first_time_ms)
        {
            self.first_time_ms = c_first;
        }
        if self.last_time_ms == INVALID_OFFSET
            || (c_last != INVALID_OFFSET && c_last > self.last_time_ms)
        {
            self.last_time_ms = c_last;
        }

        self.dist_sum += child.dist_sum;
        self.dist_integral_rate_sq += child.dist_integral_rate_sq;
        self.dist_integral_rate_cube += child.dist_integral_rate_cube;
        self.dist_integral_rate_fourth += child.dist_integral_rate_fourth;
        let (dmn, dmnt) = combine_min_f64_off(
            self.dist_min_rate,
            self.dist_min_rate_time_ms,
            child.dist_min_rate,
            c_dmin_t,
        );
        self.dist_min_rate = dmn;
        self.dist_min_rate_time_ms = dmnt;
        let (dmx, dmxt) = combine_max_f64_off(
            self.dist_max_rate,
            self.dist_max_rate_time_ms,
            child.dist_max_rate,
            c_dmax_t,
        );
        self.dist_max_rate = dmx;
        self.dist_max_rate_time_ms = dmxt;
        self.dist_resolution_error =
            combine_error(self.dist_resolution_error, child.dist_resolution_error);
        self.dist_interpolation_error = combine_error(
            self.dist_interpolation_error,
            child.dist_interpolation_error,
        );

        self.fuel_sum += child.fuel_sum;
        self.fuel_integral_rate_sq += child.fuel_integral_rate_sq;
        self.fuel_integral_rate_cube += child.fuel_integral_rate_cube;
        self.fuel_integral_rate_fourth += child.fuel_integral_rate_fourth;
        let (fmn, fmnt) = combine_min_f64_off(
            self.fuel_min_rate,
            self.fuel_min_rate_time_ms,
            child.fuel_min_rate,
            c_fmin_t,
        );
        self.fuel_min_rate = fmn;
        self.fuel_min_rate_time_ms = fmnt;
        let (fmx, fmxt) = combine_max_f64_off(
            self.fuel_max_rate,
            self.fuel_max_rate_time_ms,
            child.fuel_max_rate,
            c_fmax_t,
        );
        self.fuel_max_rate = fmx;
        self.fuel_max_rate_time_ms = fmxt;
        self.fuel_resolution_error =
            combine_error(self.fuel_resolution_error, child.fuel_resolution_error);
        self.fuel_interpolation_error = combine_error(
            self.fuel_interpolation_error,
            child.fuel_interpolation_error,
        );

        self.cross_term += child.cross_term;
        let (emn, emnt) = combine_min_f64_off(
            self.min_economy,
            self.min_economy_time_ms,
            child.min_economy,
            c_emin_t,
        );
        self.min_economy = emn;
        self.min_economy_time_ms = emnt;
        let (emx, emxt) = combine_max_f64_off(
            self.max_economy,
            self.max_economy_time_ms,
            child.max_economy,
            c_emax_t,
        );
        self.max_economy = emx;
        self.max_economy_time_ms = emxt;

        for (dst, &src) in self.histogram.iter_mut().zip(&child.histogram) {
            *dst += src;
        }
    }

    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(ECONOMY_BUCKET_BASE_BYTES + self.histogram.len() * 8);
        // Shared
        write_u32_le(&mut out, self.start_time);
        write_u32_le(&mut out, self.count);
        write_f64_le(&mut out, self.covered_secs);
        write_u32_le(&mut out, self.first_time_ms);
        write_u32_le(&mut out, self.last_time_ms);
        write_f64_le(&mut out, self.longest_gap);
        // Distance
        write_f64_le(&mut out, self.dist_sum);
        write_f64_le(&mut out, self.dist_integral_rate_sq);
        write_f64_le(&mut out, self.dist_integral_rate_cube);
        write_f64_le(&mut out, self.dist_integral_rate_fourth);
        write_f64_le(&mut out, self.dist_min_rate);
        write_f64_le(&mut out, self.dist_max_rate);
        write_u32_le(&mut out, self.dist_min_rate_time_ms);
        write_u32_le(&mut out, self.dist_max_rate_time_ms);
        write_f64_le(&mut out, self.dist_resolution_error);
        write_f64_le(&mut out, self.dist_interpolation_error);
        // Fuel
        write_f64_le(&mut out, self.fuel_sum);
        write_f64_le(&mut out, self.fuel_integral_rate_sq);
        write_f64_le(&mut out, self.fuel_integral_rate_cube);
        write_f64_le(&mut out, self.fuel_integral_rate_fourth);
        write_f64_le(&mut out, self.fuel_min_rate);
        write_f64_le(&mut out, self.fuel_max_rate);
        write_u32_le(&mut out, self.fuel_min_rate_time_ms);
        write_u32_le(&mut out, self.fuel_max_rate_time_ms);
        write_f64_le(&mut out, self.fuel_resolution_error);
        write_f64_le(&mut out, self.fuel_interpolation_error);
        // Pair
        write_f64_le(&mut out, self.cross_term);
        write_f64_le(&mut out, self.min_economy);
        write_f64_le(&mut out, self.max_economy);
        write_u32_le(&mut out, self.min_economy_time_ms);
        write_u32_le(&mut out, self.max_economy_time_ms);
        for &b in &self.histogram {
            write_f64_le(&mut out, b);
        }
        out
    }

    pub(crate) fn from_bytes(buf: &[u8], hist_bins: usize) -> Result<Self, String> {
        let expected = ECONOMY_BUCKET_BASE_BYTES + hist_bins * 8;
        if buf.len() < expected {
            return Err(format!(
                "economy bucket buffer too short: {} < {}",
                buf.len(),
                expected
            ));
        }
        let mut histogram = Vec::with_capacity(hist_bins);
        for i in 0..hist_bins {
            histogram.push(read_f64_le(buf, ECONOMY_BUCKET_BASE_BYTES + i * 8));
        }
        Ok(Self {
            start_time: read_u32_le(buf, 0),
            count: read_u32_le(buf, 4),
            covered_secs: read_f64_le(buf, 8),
            first_time_ms: read_u32_le(buf, 16),
            last_time_ms: read_u32_le(buf, 20),
            longest_gap: read_f64_le(buf, 24),
            dist_sum: read_f64_le(buf, 32),
            dist_integral_rate_sq: read_f64_le(buf, 40),
            dist_integral_rate_cube: read_f64_le(buf, 48),
            dist_integral_rate_fourth: read_f64_le(buf, 56),
            dist_min_rate: read_f64_le(buf, 64),
            dist_max_rate: read_f64_le(buf, 72),
            dist_min_rate_time_ms: read_u32_le(buf, 80),
            dist_max_rate_time_ms: read_u32_le(buf, 84),
            dist_resolution_error: read_f64_le(buf, 88),
            dist_interpolation_error: read_f64_le(buf, 96),
            fuel_sum: read_f64_le(buf, 104),
            fuel_integral_rate_sq: read_f64_le(buf, 112),
            fuel_integral_rate_cube: read_f64_le(buf, 120),
            fuel_integral_rate_fourth: read_f64_le(buf, 128),
            fuel_min_rate: read_f64_le(buf, 136),
            fuel_max_rate: read_f64_le(buf, 144),
            fuel_min_rate_time_ms: read_u32_le(buf, 152),
            fuel_max_rate_time_ms: read_u32_le(buf, 156),
            fuel_resolution_error: read_f64_le(buf, 160),
            fuel_interpolation_error: read_f64_le(buf, 168),
            cross_term: read_f64_le(buf, 176),
            min_economy: read_f64_le(buf, 184),
            max_economy: read_f64_le(buf, 192),
            min_economy_time_ms: read_u32_le(buf, 200),
            max_economy_time_ms: read_u32_le(buf, 204),
            histogram,
        })
    }
}

/// Combined query result for an increment series over an arbitrary span.
/// Uses absolute UTC `Option<f64>` timestamps so spans longer than 49.7 days
/// never overflow `u32` millisecond offsets.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct IncrementSummary {
    pub(crate) span: super::QuerySpan,
    pub(crate) count: u64,
    pub(crate) covered_secs: f64,
    pub(crate) first_time: Option<f64>,
    pub(crate) last_time: Option<f64>,
    pub(crate) sum: f64,
    pub(crate) integral_rate_sq: f64,
    pub(crate) integral_rate_cube: f64,
    pub(crate) integral_rate_fourth: f64,
    pub(crate) min_rate: f64,
    pub(crate) max_rate: f64,
    pub(crate) min_rate_time: Option<f64>,
    pub(crate) max_rate_time: Option<f64>,
    pub(crate) resolution_error: f64,
    pub(crate) interpolation_error: f64,
    pub(crate) longest_gap: f64,
    pub(crate) histogram: Vec<f64>,
    has_data: bool,
}

impl IncrementSummary {
    pub(crate) fn empty(requested_start: f64, requested_end: f64, hist_bins: usize) -> Self {
        Self {
            span: super::QuerySpan {
                requested_start,
                requested_end,
                covered_start: None,
                covered_end: None,
            },
            count: 0,
            covered_secs: 0.0,
            first_time: None,
            last_time: None,
            sum: 0.0,
            integral_rate_sq: 0.0,
            integral_rate_cube: 0.0,
            integral_rate_fourth: 0.0,
            min_rate: INVALID_F64,
            max_rate: INVALID_F64,
            min_rate_time: None,
            max_rate_time: None,
            resolution_error: INVALID_F64,
            interpolation_error: INVALID_F64,
            longest_gap: 0.0,
            histogram: vec![0.0; hist_bins],
            has_data: false,
        }
    }

    pub(crate) fn has_data(&self) -> bool {
        self.has_data
    }

    /// Time-weighted mean rate (`sum / covered_secs`). Returns `None` (invalid)
    /// when covered time is 0.
    pub(crate) fn mean_rate(&self) -> Option<f64> {
        if self.covered_secs > 0.0 {
            Some(self.sum / self.covered_secs)
        } else {
            None
        }
    }

    /// Accumulates a bucket in chronological order, updating `span`.
    pub(crate) fn push_bucket(&mut self, bucket: &IncrementBucket, bucket_secs: u32) {
        if !bucket.is_data_bucket() {
            return;
        }
        let b_start = bucket.start_time as f64;
        let b_end = (bucket.start_time as u64 + bucket_secs as u64) as f64;
        self.span.covered_start = Some(match self.span.covered_start {
            Some(s) => s.min(b_start),
            None => b_start,
        });
        self.span.covered_end = Some(match self.span.covered_end {
            Some(e) => e.max(b_end),
            None => b_end,
        });

        let b_first = offset_ms_to_time(bucket.start_time, bucket.first_time_ms);
        let b_last = offset_ms_to_time(bucket.start_time, bucket.last_time_ms);
        let b_min_t = offset_ms_to_time(bucket.start_time, bucket.min_rate_time_ms);
        let b_max_t = offset_ms_to_time(bucket.start_time, bucket.max_rate_time_ms);

        if !self.has_data {
            self.has_data = true;
            self.count = bucket.count as u64;
            self.covered_secs = bucket.covered_secs;
            self.first_time = b_first;
            self.last_time = b_last;
            self.sum = bucket.sum;
            self.integral_rate_sq = bucket.integral_rate_sq;
            self.integral_rate_cube = bucket.integral_rate_cube;
            self.integral_rate_fourth = bucket.integral_rate_fourth;
            self.min_rate = bucket.min_rate;
            self.max_rate = bucket.max_rate;
            self.min_rate_time = b_min_t;
            self.max_rate_time = b_max_t;
            self.resolution_error = bucket.resolution_error;
            self.interpolation_error = bucket.interpolation_error;
            self.longest_gap = bucket.longest_gap;
            for (dst, &src) in self.histogram.iter_mut().zip(&bucket.histogram) {
                *dst = src;
            }
            return;
        }

        if let (Some(prev), Some(next)) = (self.last_time, b_first) {
            self.longest_gap = self
                .longest_gap
                .max(bucket.longest_gap)
                .max((next - prev).max(0.0));
        } else {
            self.longest_gap = self.longest_gap.max(bucket.longest_gap);
        }

        self.count += bucket.count as u64;
        self.covered_secs += bucket.covered_secs;
        if self.first_time.is_none() {
            self.first_time = b_first;
        }
        if b_last.is_some() {
            self.last_time = b_last;
        }
        self.sum += bucket.sum;
        self.integral_rate_sq += bucket.integral_rate_sq;
        self.integral_rate_cube += bucket.integral_rate_cube;
        self.integral_rate_fourth += bucket.integral_rate_fourth;
        let (mn, mnt) =
            combine_min_abs(self.min_rate, self.min_rate_time, bucket.min_rate, b_min_t);
        self.min_rate = mn;
        self.min_rate_time = mnt;
        let (mx, mxt) =
            combine_max_abs(self.max_rate, self.max_rate_time, bucket.max_rate, b_max_t);
        self.max_rate = mx;
        self.max_rate_time = mxt;
        self.resolution_error = combine_error(self.resolution_error, bucket.resolution_error);
        self.interpolation_error =
            combine_error(self.interpolation_error, bucket.interpolation_error);
        for (dst, &src) in self.histogram.iter_mut().zip(&bucket.histogram) {
            *dst += src;
        }
    }
}

/// Combined query result for a level series over an arbitrary span.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LevelSummary {
    pub(crate) span: super::QuerySpan,
    pub(crate) count: u64,
    pub(crate) covered_secs: f64,
    pub(crate) sum: f64,
    pub(crate) sum_sq: f64,
    pub(crate) sum_cube: f64,
    pub(crate) sum_fourth: f64,
    pub(crate) integral: f64,
    pub(crate) integral_sq: f64,
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) min_time: Option<f64>,
    pub(crate) max_time: Option<f64>,
    pub(crate) first: f64,
    pub(crate) last: f64,
    pub(crate) first_time: Option<f64>,
    pub(crate) last_time: Option<f64>,
    pub(crate) resolution_error: f64,
    pub(crate) interpolation_error: f64,
    pub(crate) longest_gap: f64,
    pub(crate) histogram: Vec<f64>,
    has_data: bool,
}

impl LevelSummary {
    pub(crate) fn empty(requested_start: f64, requested_end: f64, hist_bins: usize) -> Self {
        Self {
            span: super::QuerySpan {
                requested_start,
                requested_end,
                covered_start: None,
                covered_end: None,
            },
            count: 0,
            covered_secs: 0.0,
            sum: 0.0,
            sum_sq: 0.0,
            sum_cube: 0.0,
            sum_fourth: 0.0,
            integral: 0.0,
            integral_sq: 0.0,
            min: INVALID_F64,
            max: INVALID_F64,
            min_time: None,
            max_time: None,
            first: INVALID_F64,
            last: INVALID_F64,
            first_time: None,
            last_time: None,
            resolution_error: INVALID_F64,
            interpolation_error: INVALID_F64,
            longest_gap: 0.0,
            histogram: vec![0.0; hist_bins],
            has_data: false,
        }
    }

    pub(crate) fn has_data(&self) -> bool {
        self.has_data
    }

    /// Time-weighted average (`integral / covered_secs`). Returns `None` when
    /// covered time is 0.
    pub(crate) fn time_weighted_mean(&self) -> Option<f64> {
        if self.covered_secs > 0.0 {
            Some(self.integral / self.covered_secs)
        } else {
            None
        }
    }

    /// Readings-weighted mean (`sum / count`). Returns `None` when count is 0.
    pub(crate) fn readings_mean(&self) -> Option<f64> {
        if self.count > 0 {
            Some(self.sum / self.count as f64)
        } else {
            None
        }
    }

    /// Windowed `RATE(x)`: `(last - first) / (last_time - first_time)`.
    pub(crate) fn rate(&self) -> Option<f64> {
        let (t0, t1) = (self.first_time?, self.last_time?);
        let dt = t1 - t0;
        if dt > 0.0 && self.first.is_finite() && self.last.is_finite() {
            Some((self.last - self.first) / dt)
        } else {
            None
        }
    }

    pub(crate) fn push_bucket(&mut self, bucket: &LevelBucket, bucket_secs: u32) {
        if !bucket.is_data_bucket() {
            return;
        }
        let b_start = bucket.start_time as f64;
        let b_end = (bucket.start_time as u64 + bucket_secs as u64) as f64;
        self.span.covered_start = Some(match self.span.covered_start {
            Some(s) => s.min(b_start),
            None => b_start,
        });
        self.span.covered_end = Some(match self.span.covered_end {
            Some(e) => e.max(b_end),
            None => b_end,
        });

        let b_min_t = offset_ms_to_time(bucket.start_time, bucket.min_time_ms);
        let b_max_t = offset_ms_to_time(bucket.start_time, bucket.max_time_ms);
        let b_first_t = offset_ms_to_time(bucket.start_time, bucket.first_time_ms);
        let b_last_t = offset_ms_to_time(bucket.start_time, bucket.last_time_ms);

        if !self.has_data {
            self.has_data = true;
            self.count = bucket.count as u64;
            self.covered_secs = bucket.covered_secs;
            self.sum = bucket.sum;
            self.sum_sq = bucket.sum_sq;
            self.sum_cube = bucket.sum_cube;
            self.sum_fourth = bucket.sum_fourth;
            self.integral = bucket.integral;
            self.integral_sq = bucket.integral_sq;
            self.min = bucket.min;
            self.max = bucket.max;
            self.min_time = b_min_t;
            self.max_time = b_max_t;
            self.first = bucket.first;
            self.last = bucket.last;
            self.first_time = b_first_t;
            self.last_time = b_last_t;
            self.resolution_error = bucket.resolution_error;
            self.interpolation_error = bucket.interpolation_error;
            self.longest_gap = bucket.longest_gap;
            for (dst, &src) in self.histogram.iter_mut().zip(&bucket.histogram) {
                *dst = src;
            }
            return;
        }

        if let (Some(prev), Some(next)) = (self.last_time, b_first_t) {
            self.longest_gap = self
                .longest_gap
                .max(bucket.longest_gap)
                .max((next - prev).max(0.0));
        } else {
            self.longest_gap = self.longest_gap.max(bucket.longest_gap);
        }

        self.count += bucket.count as u64;
        self.covered_secs += bucket.covered_secs;
        self.sum += bucket.sum;
        self.sum_sq += bucket.sum_sq;
        self.sum_cube = combine_error(self.sum_cube, bucket.sum_cube);
        self.sum_fourth = combine_error(self.sum_fourth, bucket.sum_fourth);
        self.integral += bucket.integral;
        self.integral_sq += bucket.integral_sq;

        let (mn, mnt) = combine_min_abs(self.min, self.min_time, bucket.min, b_min_t);
        self.min = mn;
        self.min_time = mnt;
        let (mx, mxt) = combine_max_abs(self.max, self.max_time, bucket.max, b_max_t);
        self.max = mx;
        self.max_time = mxt;

        if self.first_time.is_none() && b_first_t.is_some() {
            self.first = bucket.first;
            self.first_time = b_first_t;
        }
        if b_last_t.is_some() {
            self.last = bucket.last;
            self.last_time = b_last_t;
        }

        self.resolution_error = combine_error(self.resolution_error, bucket.resolution_error);
        self.interpolation_error =
            combine_error(self.interpolation_error, bucket.interpolation_error);
        for (dst, &src) in self.histogram.iter_mut().zip(&bucket.histogram) {
            *dst += src;
        }
    }
}

/// Combined query result for an economy store over an arbitrary span.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EconomySummary {
    pub(crate) span: super::QuerySpan,
    pub(crate) count: u64,
    pub(crate) covered_secs: f64,
    pub(crate) first_time: Option<f64>,
    pub(crate) last_time: Option<f64>,
    pub(crate) longest_gap: f64,
    pub(crate) dist_sum: f64,
    pub(crate) dist_integral_rate_sq: f64,
    pub(crate) dist_integral_rate_cube: f64,
    pub(crate) dist_integral_rate_fourth: f64,
    pub(crate) dist_min_rate: f64,
    pub(crate) dist_max_rate: f64,
    pub(crate) dist_min_rate_time: Option<f64>,
    pub(crate) dist_max_rate_time: Option<f64>,
    pub(crate) dist_resolution_error: f64,
    pub(crate) dist_interpolation_error: f64,
    pub(crate) fuel_sum: f64,
    pub(crate) fuel_integral_rate_sq: f64,
    pub(crate) fuel_integral_rate_cube: f64,
    pub(crate) fuel_integral_rate_fourth: f64,
    pub(crate) fuel_min_rate: f64,
    pub(crate) fuel_max_rate: f64,
    pub(crate) fuel_min_rate_time: Option<f64>,
    pub(crate) fuel_max_rate_time: Option<f64>,
    pub(crate) fuel_resolution_error: f64,
    pub(crate) fuel_interpolation_error: f64,
    pub(crate) cross_term: f64,
    pub(crate) min_economy: f64,
    pub(crate) max_economy: f64,
    pub(crate) min_economy_time: Option<f64>,
    pub(crate) max_economy_time: Option<f64>,
    pub(crate) histogram: Vec<f64>,
    has_data: bool,
}

impl EconomySummary {
    pub(crate) fn empty(requested_start: f64, requested_end: f64, hist_bins: usize) -> Self {
        Self {
            span: super::QuerySpan {
                requested_start,
                requested_end,
                covered_start: None,
                covered_end: None,
            },
            count: 0,
            covered_secs: 0.0,
            first_time: None,
            last_time: None,
            longest_gap: 0.0,
            dist_sum: 0.0,
            dist_integral_rate_sq: 0.0,
            dist_integral_rate_cube: 0.0,
            dist_integral_rate_fourth: 0.0,
            dist_min_rate: INVALID_F64,
            dist_max_rate: INVALID_F64,
            dist_min_rate_time: None,
            dist_max_rate_time: None,
            dist_resolution_error: INVALID_F64,
            dist_interpolation_error: INVALID_F64,
            fuel_sum: 0.0,
            fuel_integral_rate_sq: 0.0,
            fuel_integral_rate_cube: 0.0,
            fuel_integral_rate_fourth: 0.0,
            fuel_min_rate: INVALID_F64,
            fuel_max_rate: INVALID_F64,
            fuel_min_rate_time: None,
            fuel_max_rate_time: None,
            fuel_resolution_error: INVALID_F64,
            fuel_interpolation_error: INVALID_F64,
            cross_term: 0.0,
            min_economy: INVALID_F64,
            max_economy: INVALID_F64,
            min_economy_time: None,
            max_economy_time: None,
            histogram: vec![0.0; hist_bins],
            has_data: false,
        }
    }

    pub(crate) fn has_data(&self) -> bool {
        self.has_data
    }

    /// Overall economy (`dist_sum / fuel_sum`). Returns `None` when fuel is <= 0.
    pub(crate) fn economy(&self) -> Option<f64> {
        if self.has_data && self.fuel_sum > 0.0 {
            Some(self.dist_sum / self.fuel_sum)
        } else {
            None
        }
    }

    pub(crate) fn push_bucket(&mut self, bucket: &EconomyBucket, bucket_secs: u32) {
        if !bucket.is_data_bucket() {
            return;
        }
        let b_start = bucket.start_time as f64;
        let b_end = (bucket.start_time as u64 + bucket_secs as u64) as f64;
        self.span.covered_start = Some(match self.span.covered_start {
            Some(s) => s.min(b_start),
            None => b_start,
        });
        self.span.covered_end = Some(match self.span.covered_end {
            Some(e) => e.max(b_end),
            None => b_end,
        });

        let b_first = offset_ms_to_time(bucket.start_time, bucket.first_time_ms);
        let b_last = offset_ms_to_time(bucket.start_time, bucket.last_time_ms);
        let b_dmin_t = offset_ms_to_time(bucket.start_time, bucket.dist_min_rate_time_ms);
        let b_dmax_t = offset_ms_to_time(bucket.start_time, bucket.dist_max_rate_time_ms);
        let b_fmin_t = offset_ms_to_time(bucket.start_time, bucket.fuel_min_rate_time_ms);
        let b_fmax_t = offset_ms_to_time(bucket.start_time, bucket.fuel_max_rate_time_ms);
        let b_emin_t = offset_ms_to_time(bucket.start_time, bucket.min_economy_time_ms);
        let b_emax_t = offset_ms_to_time(bucket.start_time, bucket.max_economy_time_ms);

        if !self.has_data {
            self.has_data = true;
            self.count = bucket.count as u64;
            self.covered_secs = bucket.covered_secs;
            self.first_time = b_first;
            self.last_time = b_last;
            self.longest_gap = bucket.longest_gap;
            self.dist_sum = bucket.dist_sum;
            self.dist_integral_rate_sq = bucket.dist_integral_rate_sq;
            self.dist_integral_rate_cube = bucket.dist_integral_rate_cube;
            self.dist_integral_rate_fourth = bucket.dist_integral_rate_fourth;
            self.dist_min_rate = bucket.dist_min_rate;
            self.dist_max_rate = bucket.dist_max_rate;
            self.dist_min_rate_time = b_dmin_t;
            self.dist_max_rate_time = b_dmax_t;
            self.dist_resolution_error = bucket.dist_resolution_error;
            self.dist_interpolation_error = bucket.dist_interpolation_error;
            self.fuel_sum = bucket.fuel_sum;
            self.fuel_integral_rate_sq = bucket.fuel_integral_rate_sq;
            self.fuel_integral_rate_cube = bucket.fuel_integral_rate_cube;
            self.fuel_integral_rate_fourth = bucket.fuel_integral_rate_fourth;
            self.fuel_min_rate = bucket.fuel_min_rate;
            self.fuel_max_rate = bucket.fuel_max_rate;
            self.fuel_min_rate_time = b_fmin_t;
            self.fuel_max_rate_time = b_fmax_t;
            self.fuel_resolution_error = bucket.fuel_resolution_error;
            self.fuel_interpolation_error = bucket.fuel_interpolation_error;
            self.cross_term = bucket.cross_term;
            self.min_economy = bucket.min_economy;
            self.max_economy = bucket.max_economy;
            self.min_economy_time = b_emin_t;
            self.max_economy_time = b_emax_t;
            for (dst, &src) in self.histogram.iter_mut().zip(&bucket.histogram) {
                *dst = src;
            }
            return;
        }

        if let (Some(prev), Some(next)) = (self.last_time, b_first) {
            self.longest_gap = self
                .longest_gap
                .max(bucket.longest_gap)
                .max((next - prev).max(0.0));
        } else {
            self.longest_gap = self.longest_gap.max(bucket.longest_gap);
        }

        self.count += bucket.count as u64;
        self.covered_secs += bucket.covered_secs;
        if self.first_time.is_none() {
            self.first_time = b_first;
        }
        if b_last.is_some() {
            self.last_time = b_last;
        }

        self.dist_sum += bucket.dist_sum;
        self.dist_integral_rate_sq += bucket.dist_integral_rate_sq;
        self.dist_integral_rate_cube += bucket.dist_integral_rate_cube;
        self.dist_integral_rate_fourth += bucket.dist_integral_rate_fourth;
        let (dmn, dmnt) = combine_min_abs(
            self.dist_min_rate,
            self.dist_min_rate_time,
            bucket.dist_min_rate,
            b_dmin_t,
        );
        self.dist_min_rate = dmn;
        self.dist_min_rate_time = dmnt;
        let (dmx, dmxt) = combine_max_abs(
            self.dist_max_rate,
            self.dist_max_rate_time,
            bucket.dist_max_rate,
            b_dmax_t,
        );
        self.dist_max_rate = dmx;
        self.dist_max_rate_time = dmxt;
        self.dist_resolution_error =
            combine_error(self.dist_resolution_error, bucket.dist_resolution_error);
        self.dist_interpolation_error = combine_error(
            self.dist_interpolation_error,
            bucket.dist_interpolation_error,
        );

        self.fuel_sum += bucket.fuel_sum;
        self.fuel_integral_rate_sq += bucket.fuel_integral_rate_sq;
        self.fuel_integral_rate_cube += bucket.fuel_integral_rate_cube;
        self.fuel_integral_rate_fourth += bucket.fuel_integral_rate_fourth;
        let (fmn, fmnt) = combine_min_abs(
            self.fuel_min_rate,
            self.fuel_min_rate_time,
            bucket.fuel_min_rate,
            b_fmin_t,
        );
        self.fuel_min_rate = fmn;
        self.fuel_min_rate_time = fmnt;
        let (fmx, fmxt) = combine_max_abs(
            self.fuel_max_rate,
            self.fuel_max_rate_time,
            bucket.fuel_max_rate,
            b_fmax_t,
        );
        self.fuel_max_rate = fmx;
        self.fuel_max_rate_time = fmxt;
        self.fuel_resolution_error =
            combine_error(self.fuel_resolution_error, bucket.fuel_resolution_error);
        self.fuel_interpolation_error = combine_error(
            self.fuel_interpolation_error,
            bucket.fuel_interpolation_error,
        );

        self.cross_term += bucket.cross_term;
        let (emn, emnt) = combine_min_abs(
            self.min_economy,
            self.min_economy_time,
            bucket.min_economy,
            b_emin_t,
        );
        self.min_economy = emn;
        self.min_economy_time = emnt;
        let (emx, emxt) = combine_max_abs(
            self.max_economy,
            self.max_economy_time,
            bucket.max_economy,
            b_emax_t,
        );
        self.max_economy = emx;
        self.max_economy_time = emxt;

        for (dst, &src) in self.histogram.iter_mut().zip(&bucket.histogram) {
            *dst += src;
        }
    }
}
