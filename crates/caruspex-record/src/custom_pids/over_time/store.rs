//! High-level `OverTimeStore` managing the write buffer, scheduled and
//! early flushes, RAM read cache, sparse tier rollups, and edge-rule queries.

use std::collections::BTreeMap;
use std::path::Path;

use super::buckets::{
    EconomyBucket, EconomyRawRecord, EconomySummary, IncrementBucket, IncrementSummary,
    LevelBucket, LevelSummary, RAW_FLAG_GAP_BEFORE, RAW_FLAG_VALID, RawRecord,
};
use super::format::{MetaSnapshot, RingMeta, StoreFile, StoreHeader};
use super::{
    DEFAULT_FLUSH_INTERVAL_SECS, DEFAULT_READ_CACHE_1S_BUCKETS, DEFAULT_WRITE_BUFFER_LIMIT,
    StoreConfig, StoreKind,
};

/// How a query handles an edge bucket that straddles `start` or `end` when no
/// finer tier covers that edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EdgePolicy {
    /// Leave out the straddling edge bucket.
    ExcludePartial,
    /// Include the whole straddling edge bucket (never split proportionally).
    IncludePartial,
}

/// Requested and actually covered span of a query result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct QuerySpan {
    pub(crate) requested_start: f64,
    pub(crate) requested_end: f64,
    pub(crate) covered_start: Option<f64>,
    pub(crate) covered_end: Option<f64>,
}

#[derive(Debug, Clone)]
enum BucketData {
    Increment(IncrementBucket),
    Level(LevelBucket),
    Economy(EconomyBucket),
}

impl BucketData {
    fn empty(kind: StoreKind, start_time: u32, hist_bins: usize) -> Self {
        match kind {
            StoreKind::Increment => Self::Increment(IncrementBucket::empty(start_time, hist_bins)),
            StoreKind::Level => Self::Level(LevelBucket::empty(start_time, hist_bins)),
            StoreKind::Economy => Self::Economy(EconomyBucket::empty(start_time, hist_bins)),
        }
    }

    fn start_time(&self) -> u32 {
        match self {
            Self::Increment(b) => b.start_time,
            Self::Level(b) => b.start_time,
            Self::Economy(b) => b.start_time,
        }
    }

    fn is_data_bucket(&self) -> bool {
        match self {
            Self::Increment(b) => b.is_data_bucket(),
            Self::Level(b) => b.is_data_bucket(),
            Self::Economy(b) => b.is_data_bucket(),
        }
    }

    fn combine_from(&mut self, child: &Self) {
        match (self, child) {
            (Self::Increment(dst), Self::Increment(src)) => dst.combine_from(src),
            (Self::Level(dst), Self::Level(src)) => dst.combine_from(src),
            (Self::Economy(dst), Self::Economy(src)) => dst.combine_from(src),
            _ => unreachable!("mismatched bucket kinds in store"),
        }
    }

    fn to_bytes(&self, include_higher_moments: bool) -> Vec<u8> {
        match self {
            Self::Increment(b) => b.to_bytes(),
            Self::Level(b) => b.to_bytes(include_higher_moments),
            Self::Economy(b) => b.to_bytes(),
        }
    }

    fn from_bytes(
        kind: StoreKind,
        buf: &[u8],
        include_higher_moments: bool,
        hist_bins: usize,
    ) -> Result<Self, String> {
        match kind {
            StoreKind::Increment => Ok(Self::Increment(IncrementBucket::from_bytes(
                buf, hist_bins,
            )?)),
            StoreKind::Level => Ok(Self::Level(LevelBucket::from_bytes(
                buf,
                include_higher_moments,
                hist_bins,
            )?)),
            StoreKind::Economy => Ok(Self::Economy(EconomyBucket::from_bytes(buf, hist_bins)?)),
        }
    }
}

#[derive(Debug)]
enum StorageBackend {
    File(StoreFile),
    Memory {
        raw_slots: Vec<Option<Vec<u8>>>,
        tier_slots: Vec<Vec<Option<Vec<u8>>>>,
    },
}

#[derive(Debug)]
struct TierWriteBuffer {
    /// Buckets that closed since the last flush (ascending `start_time`).
    closed_pending: Vec<BucketData>,
    /// Currently filling newest bucket for this tier.
    in_progress: Option<BucketData>,
    /// If `in_progress` has already been written to a disk slot on a previous
    /// flush, this holds that physical slot index so the next flush overwrites
    /// it in place instead of advancing the ring.
    in_progress_disk_slot: Option<u32>,
    /// Whether `in_progress` has been modified since the last flush.
    in_progress_dirty: bool,
}

impl TierWriteBuffer {
    fn new() -> Self {
        Self {
            closed_pending: Vec::new(),
            in_progress: None,
            in_progress_disk_slot: None,
            in_progress_dirty: false,
        }
    }
}

/// Disk-backed (or in-memory) circular-buffer over-time store.
#[derive(Debug)]
pub(crate) struct OverTimeStore {
    header: StoreHeader,
    meta: MetaSnapshot,
    backend: StorageBackend,
    pending_raw: Vec<Vec<u8>>,
    tier_buffers: Vec<TierWriteBuffer>,
    /// RAM read cache of recent 1 s buckets keyed by `start_time`.
    read_cache_1s: BTreeMap<u32, BucketData>,
    read_cache_1s_cap: usize,
    flush_interval_secs: f64,
    write_buffer_limit: usize,
    last_flush_time: Option<f64>,
    /// Previous level reading for linear interpolation, cleared on gap/open.
    last_level_sample: Option<(f64, f64)>,
    /// Whether the next raw record should carry `RAW_FLAG_GAP_BEFORE`.
    gap_before_next: bool,
    query_bounds: (f64, f64),
    last_increment_end: Option<f64>,
}

impl OverTimeStore {
    /// Creates a new plain-file store at `path`.
    pub(crate) fn create(path: impl AsRef<Path>, config: StoreConfig) -> Result<Self, String> {
        let header = StoreHeader::from_config(&config)?;
        let (file, meta) = StoreFile::create(path.as_ref(), header.clone())?;
        let tier_count = header.tiers.len();
        Ok(Self {
            header,
            meta,
            backend: StorageBackend::File(file),
            pending_raw: Vec::new(),
            tier_buffers: (0..tier_count).map(|_| TierWriteBuffer::new()).collect(),
            read_cache_1s: BTreeMap::new(),
            read_cache_1s_cap: config.read_cache_1s_buckets,
            flush_interval_secs: config.flush_interval_secs,
            write_buffer_limit: config.write_buffer_limit,
            last_flush_time: None,
            last_level_sample: None,
            gap_before_next: true,
            query_bounds: (0.0, 0.0),
            last_increment_end: None,
        })
    }

    /// Opens an existing plain-file store at `path` without loading whole rings.
    pub(crate) fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let (file, meta) = StoreFile::open(path.as_ref())?;
        let header = file.header().clone();
        let tier_count = header.tiers.len();
        let mut store = Self {
            header,
            meta,
            backend: StorageBackend::File(file),
            pending_raw: Vec::new(),
            tier_buffers: (0..tier_count).map(|_| TierWriteBuffer::new()).collect(),
            read_cache_1s: BTreeMap::new(),
            read_cache_1s_cap: DEFAULT_READ_CACHE_1S_BUCKETS,
            flush_interval_secs: DEFAULT_FLUSH_INTERVAL_SECS,
            write_buffer_limit: DEFAULT_WRITE_BUFFER_LIMIT,
            last_flush_time: None,
            last_level_sample: None,
            gap_before_next: true,
            query_bounds: (0.0, 0.0),
            last_increment_end: None,
        };
        store.restore_newest_in_progress()?;
        if store.header.kind != StoreKind::Level && store.retained_raw_len() > 0 {
            let last = store.retained_raw_len() - 1;
            store.last_increment_end = Some(store.raw_point(last)?.time);
        }
        Ok(store)
    }

    /// Creates an in-memory store with the exact same layout and ring rules
    /// (used when disk collection is disabled).
    pub(crate) fn in_memory(config: StoreConfig) -> Result<Self, String> {
        let header = StoreHeader::from_config(&config)?;
        let meta = MetaSnapshot::empty(&header);
        let raw_slots = vec![None; header.raw_ring_size as usize];
        let tier_slots = header
            .tiers
            .iter()
            .map(|t| vec![None; t.ring_size as usize])
            .collect();
        let tier_count = header.tiers.len();
        Ok(Self {
            header,
            meta,
            backend: StorageBackend::Memory {
                raw_slots,
                tier_slots,
            },
            pending_raw: Vec::new(),
            tier_buffers: (0..tier_count).map(|_| TierWriteBuffer::new()).collect(),
            read_cache_1s: BTreeMap::new(),
            read_cache_1s_cap: config.read_cache_1s_buckets,
            flush_interval_secs: config.flush_interval_secs,
            write_buffer_limit: config.write_buffer_limit,
            last_flush_time: None,
            last_level_sample: None,
            gap_before_next: true,
            query_bounds: (0.0, 0.0),
            last_increment_end: None,
        })
    }

    /// Configures runtime flush and cache policy after opening an existing file.
    pub(crate) fn set_runtime_policy(
        &mut self,
        flush_interval_secs: f64,
        write_buffer_limit: usize,
        read_cache_1s_buckets: usize,
    ) -> Result<(), String> {
        if !flush_interval_secs.is_finite() || flush_interval_secs <= 0.0 {
            return Err("flush_interval_secs must be finite and > 0".to_string());
        }
        if write_buffer_limit == 0 {
            return Err("write_buffer_limit must be >= 1".to_string());
        }
        self.flush_interval_secs = flush_interval_secs;
        self.write_buffer_limit = write_buffer_limit;
        self.read_cache_1s_cap = read_cache_1s_buckets;
        while self.read_cache_1s.len() > self.read_cache_1s_cap {
            self.read_cache_1s.pop_first();
        }
        Ok(())
    }

    pub(crate) fn header(&self) -> &StoreHeader {
        &self.header
    }

    pub(crate) fn raw_meta(&self) -> RingMeta {
        self.meta.raw_meta
    }

    pub(crate) fn tier_meta(&self, tier_idx: usize) -> Option<RingMeta> {
        self.meta.tier_metas.get(tier_idx).copied()
    }

    /// Number of unflushed records (raw + closed buckets) currently in the write buffer.
    pub(crate) fn buffered_count(&self) -> usize {
        let closed: usize = self
            .tier_buffers
            .iter()
            .map(|tb| tb.closed_pending.len())
            .sum();
        self.pending_raw.len() + closed
    }

    /// Number of 1 s buckets currently held in the RAM read cache.
    pub(crate) fn read_cache_len(&self) -> usize {
        self.read_cache_1s.len()
    }

    /// Marks a disconnect or dropout so the next reading does not interpolate
    /// across the gap.
    pub(crate) fn record_gap(&mut self) {
        self.last_level_sample = None;
        self.gap_before_next = true;
    }

    /// Records one increment interval `[from, to]` with `amount` into an
    /// increment series store. Splits cleanly across 1 s boundaries if needed.
    pub(crate) fn record_increment(
        &mut self,
        from: f64,
        to: f64,
        amount: f64,
        sensor_step: Option<f64>,
        interp_error: Option<f64>,
    ) -> Result<(), String> {
        if self.header.kind != StoreKind::Increment {
            return Err("record_increment called on non-increment store".to_string());
        }
        if !from.is_finite() || !to.is_finite() || !amount.is_finite() || from < 0.0 || to < from {
            return Err("invalid increment reading inputs".to_string());
        }
        let dt = to - from;
        let discontinuous = self
            .last_increment_end
            .is_some_and(|previous| previous != from);
        let flags = RAW_FLAG_VALID
            | if self.gap_before_next || discontinuous {
                RAW_FLAG_GAP_BEFORE
            } else {
                0
            };
        self.gap_before_next = false;
        self.last_increment_end = Some(to);

        let raw = RawRecord {
            time: to,
            value: amount,
            flags,
        };
        self.pending_raw.push(raw.to_bytes().to_vec());

        if dt == 0.0 {
            let sec = to.floor() as u32;
            self.ensure_1s_bucket(sec)?;
            let hist_cfg = self.header.histogram.clone();
            if let Some(BucketData::Increment(b)) = self.tier_buffers[0].in_progress.as_mut() {
                b.add_interval(
                    0.0,
                    0.0,
                    0.0,
                    to,
                    true,
                    sensor_step,
                    interp_error,
                    &hist_cfg,
                );
                self.tier_buffers[0].in_progress_dirty = true;
            }
        } else {
            let rate = amount / dt;
            let hist_cfg = self.header.histogram.clone();
            let mut cur = from;
            while cur < to {
                let sec = cur.floor() as u32;
                let next_boundary = (sec as u64 + 1) as f64;
                let seg_end = to.min(next_boundary);
                let sub_dt = seg_end - cur;
                let is_end = seg_end >= to;
                let frac = sub_dt / dt;
                let sub_amount = rate * sub_dt;
                let sub_err = interp_error.map(|e| e * frac);

                self.ensure_1s_bucket(sec)?;
                if let Some(BucketData::Increment(b)) = self.tier_buffers[0].in_progress.as_mut() {
                    b.add_interval(
                        sub_dt,
                        sub_amount,
                        rate,
                        seg_end,
                        is_end,
                        sensor_step,
                        sub_err,
                        &hist_cfg,
                    );
                    self.tier_buffers[0].in_progress_dirty = true;
                }
                cur = seg_end;
            }
        }

        self.maybe_auto_flush(to)
    }

    /// Records one instantaneous reading `(time, value)` into a level series
    /// store. Interpolates linearly from the previous reading when no gap
    /// occurred, splitting across 1 s boundaries by the trapezoidal rule.
    pub(crate) fn record_level(
        &mut self,
        time: f64,
        value: f64,
        sensor_step: Option<f64>,
    ) -> Result<(), String> {
        if self.header.kind != StoreKind::Level {
            return Err("record_level called on non-level store".to_string());
        }
        if !time.is_finite() || !value.is_finite() || time < 0.0 {
            return Err("invalid level reading inputs".to_string());
        }

        let flags = RAW_FLAG_VALID
            | if self.gap_before_next {
                RAW_FLAG_GAP_BEFORE
            } else {
                0
            };
        self.gap_before_next = false;

        let raw = RawRecord { time, value, flags };
        self.pending_raw.push(raw.to_bytes().to_vec());

        let hist_cfg = self.header.histogram.clone();

        if let Some((prev_t, prev_v)) = self.last_level_sample
            && time > prev_t
        {
            let total_dt = time - prev_t;
            let dv = value - prev_v;
            let full_abs_dv = dv.abs();
            let mut cur = prev_t;
            while cur < time {
                let sec = cur.floor() as u32;
                let next_boundary = (sec as u64 + 1) as f64;
                let seg_end = time.min(next_boundary);
                let sub_dt = seg_end - cur;
                let a = prev_v + dv * ((cur - prev_t) / total_dt);
                let b = prev_v + dv * ((seg_end - prev_t) / total_dt);

                self.ensure_1s_bucket(sec)?;
                if let Some(BucketData::Level(bucket)) = self.tier_buffers[0].in_progress.as_mut() {
                    bucket.add_interval(sub_dt, a, b, full_abs_dv, sensor_step, &hist_cfg);
                    self.tier_buffers[0].in_progress_dirty = true;
                }
                cur = seg_end;
            }
        }

        let sec = time.floor() as u32;
        self.ensure_1s_bucket(sec)?;
        if let Some(BucketData::Level(bucket)) = self.tier_buffers[0].in_progress.as_mut() {
            bucket.add_reading(time, value, &hist_cfg);
            self.tier_buffers[0].in_progress_dirty = true;
        }
        self.last_level_sample = Some((time, value));

        self.maybe_auto_flush(time)
    }

    /// Records one paired distance and fuel increment over `[from, to]` into
    /// an economy store.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_economy(
        &mut self,
        from: f64,
        to: f64,
        distance: f64,
        fuel: f64,
        dist_step: Option<f64>,
        dist_interp_err: Option<f64>,
        fuel_step: Option<f64>,
        fuel_interp_err: Option<f64>,
    ) -> Result<(), String> {
        if self.header.kind != StoreKind::Economy {
            return Err("record_economy called on non-economy store".to_string());
        }
        if !from.is_finite()
            || !to.is_finite()
            || !distance.is_finite()
            || !fuel.is_finite()
            || from < 0.0
            || to < from
        {
            return Err("invalid economy reading inputs".to_string());
        }

        let dt = to - from;
        let discontinuous = self
            .last_increment_end
            .is_some_and(|previous| previous != from);
        let flags = RAW_FLAG_VALID
            | if self.gap_before_next || discontinuous {
                RAW_FLAG_GAP_BEFORE
            } else {
                0
            };
        self.gap_before_next = false;
        self.last_increment_end = Some(to);

        let raw = EconomyRawRecord {
            time: to,
            distance,
            fuel,
            flags,
        };
        self.pending_raw.push(raw.to_bytes().to_vec());

        if dt == 0.0 {
            let sec = to.floor() as u32;
            self.ensure_1s_bucket(sec)?;
            let hist_cfg = self.header.histogram.clone();
            if let Some(BucketData::Economy(b)) = self.tier_buffers[0].in_progress.as_mut() {
                b.add_interval(
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    to,
                    true,
                    dist_step,
                    dist_interp_err,
                    fuel_step,
                    fuel_interp_err,
                    &hist_cfg,
                );
                self.tier_buffers[0].in_progress_dirty = true;
            }
        } else {
            let dist_rate = distance / dt;
            let fuel_rate = fuel / dt;
            let hist_cfg = self.header.histogram.clone();
            let mut cur = from;
            while cur < to {
                let sec = cur.floor() as u32;
                let next_boundary = (sec as u64 + 1) as f64;
                let seg_end = to.min(next_boundary);
                let sub_dt = seg_end - cur;
                let is_end = seg_end >= to;
                let frac = sub_dt / dt;
                let sub_dist = dist_rate * sub_dt;
                let sub_fuel = fuel_rate * sub_dt;
                let sub_d_err = dist_interp_err.map(|e| e * frac);
                let sub_f_err = fuel_interp_err.map(|e| e * frac);

                self.ensure_1s_bucket(sec)?;
                if let Some(BucketData::Economy(b)) = self.tier_buffers[0].in_progress.as_mut() {
                    b.add_interval(
                        sub_dt, sub_dist, sub_fuel, dist_rate, fuel_rate, seg_end, is_end,
                        dist_step, sub_d_err, fuel_step, sub_f_err, &hist_cfg,
                    );
                    self.tier_buffers[0].in_progress_dirty = true;
                }
                cur = seg_end;
            }
        }

        self.maybe_auto_flush(to)
    }

    /// Flushes all pending raw records, closed buckets, and dirty in-progress
    /// buckets to the backing store, updating ring metadata atomically via the
    /// double-buffered A/B metadata blocks.
    pub(crate) fn flush(&mut self) -> Result<(), String> {
        let mut any_write = false;

        // 1. Write pending raw records.
        let pending_raw = std::mem::take(&mut self.pending_raw);
        for payload in pending_raw {
            if self.header.raw_ring_size == 0 {
                continue;
            }
            let slot = self.meta.raw_meta.push_slot();
            let seq = self.alloc_seq();
            self.write_raw_slot(slot, seq, &payload)?;
            any_write = true;
        }

        // 2. Write closed buckets and overwrite/write in-progress bucket per tier.
        let include_higher = self.header.include_higher_moments;
        for tier_idx in 0..self.tier_buffers.len() {
            let closed = std::mem::take(&mut self.tier_buffers[tier_idx].closed_pending);
            for bucket in closed {
                if !bucket.is_data_bucket() {
                    continue;
                }
                let payload = bucket.to_bytes(include_higher);
                let slot = self.meta.tier_metas[tier_idx].push_slot();
                let seq = self.alloc_seq();
                self.write_bucket_slot(tier_idx, slot, seq, &payload)?;
                if tier_idx == 0 {
                    self.cache_1s_slot(slot, bucket);
                }
                any_write = true;
            }

            let dirty = self.tier_buffers[tier_idx].in_progress_dirty;
            if dirty
                && let Some(ref b) = self.tier_buffers[tier_idx].in_progress
                && b.is_data_bucket()
            {
                let payload = b.to_bytes(include_higher);
                let slot = match self.tier_buffers[tier_idx].in_progress_disk_slot {
                    Some(existing) => existing,
                    None => {
                        let s = self.meta.tier_metas[tier_idx].push_slot();
                        self.tier_buffers[tier_idx].in_progress_disk_slot = Some(s);
                        s
                    }
                };
                let seq = self.alloc_seq();
                self.write_bucket_slot(tier_idx, slot, seq, &payload)?;
                if tier_idx == 0
                    && let Some(ref b) = self.tier_buffers[0].in_progress
                {
                    let b_clone = b.clone();
                    self.cache_1s_slot(slot, b_clone);
                }
                self.tier_buffers[tier_idx].in_progress_dirty = false;
                any_write = true;
            }
        }

        if any_write && let StorageBackend::File(ref mut f) = self.backend {
            f.commit_meta(&mut self.meta)?;
        }
        Ok(())
    }

    /// Queries an increment store over `[start, end]` using the edge rule.
    pub(crate) fn query_increment(
        &mut self,
        start: f64,
        end: f64,
        edge: EdgePolicy,
    ) -> Result<IncrementSummary, String> {
        if self.header.kind != StoreKind::Increment {
            return Err("query_increment called on non-increment store".to_string());
        }
        let hist_bins = self.header.histogram.bin_count();
        let mut summary = IncrementSummary::empty(start, end, hist_bins);
        if end < start {
            return Ok(summary);
        }
        let selected = self.select_buckets(start, end, edge)?;
        for item in selected {
            if let BucketData::Increment(b) = &item.data
                && b.is_data_bucket()
            {
                let previous = summary.span;
                summary.push_bucket(b, 0);
                item.restore_span(previous, &mut summary.span);
            }
        }
        Ok(summary)
    }

    /// Queries a level store over `[start, end]` using the edge rule.
    pub(crate) fn query_level(
        &mut self,
        start: f64,
        end: f64,
        edge: EdgePolicy,
    ) -> Result<LevelSummary, String> {
        if self.header.kind != StoreKind::Level {
            return Err("query_level called on non-level store".to_string());
        }
        let hist_bins = self.header.histogram.bin_count();
        let mut summary = LevelSummary::empty(start, end, hist_bins);
        if end < start {
            return Ok(summary);
        }
        let selected = self.select_buckets(start, end, edge)?;
        for item in selected {
            if let BucketData::Level(b) = &item.data
                && b.is_data_bucket()
            {
                let previous = summary.span;
                summary.push_bucket(b, 0);
                item.restore_span(previous, &mut summary.span);
            }
        }
        Ok(summary)
    }

    /// Queries an economy store over `[start, end]` using the edge rule.
    pub(crate) fn query_economy(
        &mut self,
        start: f64,
        end: f64,
        edge: EdgePolicy,
    ) -> Result<EconomySummary, String> {
        if self.header.kind != StoreKind::Economy {
            return Err("query_economy called on non-economy store".to_string());
        }
        let hist_bins = self.header.histogram.bin_count();
        let mut summary = EconomySummary::empty(start, end, hist_bins);
        if end < start {
            return Ok(summary);
        }
        let selected = self.select_buckets(start, end, edge)?;
        for item in selected {
            if let BucketData::Economy(b) = &item.data
                && b.is_data_bucket()
            {
                let previous = summary.span;
                summary.push_bucket(b, 0);
                item.restore_span(previous, &mut summary.span);
            }
        }
        Ok(summary)
    }

    /// Reads raw records in `[start, end]` for an increment or level store
    /// (combining on-disk raw ring and unflushed write buffer).
    pub(crate) fn query_raw(&mut self, start: f64, end: f64) -> Result<Vec<RawRecord>, String> {
        if self.header.kind == StoreKind::Economy {
            return Err("use query_economy_raw for economy stores".to_string());
        }
        let all = self.read_all_raw_payloads()?;
        let mut out = Vec::new();
        for buf in all {
            let rec = RawRecord::from_bytes(&buf)?;
            if rec.time >= start && rec.time <= end {
                out.push(rec);
            }
        }
        Ok(out)
    }

    /// Reads the newest `n` raw records for an increment or level store
    /// (supporting `AVG(n:x)` and `RDLY(n:x)`).
    pub(crate) fn query_last_n_raw(&mut self, n: usize) -> Result<Vec<RawRecord>, String> {
        if self.header.kind == StoreKind::Economy {
            return Err("use query_economy_raw for economy stores".to_string());
        }
        if n == 0 {
            return Ok(Vec::new());
        }
        let all = self.read_all_raw_payloads()?;
        let start_idx = all.len().saturating_sub(n);
        let mut out = Vec::with_capacity(all.len() - start_idx);
        for buf in &all[start_idx..] {
            out.push(RawRecord::from_bytes(buf)?);
        }
        Ok(out)
    }

    /// Reads raw records in `[start, end]` for an economy store.
    pub(crate) fn query_economy_raw(
        &mut self,
        start: f64,
        end: f64,
    ) -> Result<Vec<EconomyRawRecord>, String> {
        if self.header.kind != StoreKind::Economy {
            return Err("query_economy_raw called on non-economy store".to_string());
        }
        let all = self.read_all_raw_payloads()?;
        let mut out = Vec::new();
        for buf in all {
            let rec = EconomyRawRecord::from_bytes(&buf)?;
            if rec.time >= start && rec.time <= end {
                out.push(rec);
            }
        }
        Ok(out)
    }

    // ---- Internal helpers ----

    fn alloc_seq(&mut self) -> u64 {
        let s = self.meta.next_seq.max(1);
        self.meta.next_seq = s.saturating_add(1);
        s
    }

    fn maybe_auto_flush(&mut self, now: f64) -> Result<(), String> {
        let should_flush = match self.last_flush_time {
            None => {
                self.last_flush_time = Some(now);
                self.buffered_count() >= self.write_buffer_limit
            }
            Some(prev) => {
                (now - prev) >= self.flush_interval_secs
                    || self.buffered_count() >= self.write_buffer_limit
            }
        };
        if should_flush {
            self.flush()?;
            self.last_flush_time = Some(now);
        }
        Ok(())
    }

    fn restore_newest_in_progress(&mut self) -> Result<(), String> {
        for tier_idx in 0..self.header.tiers.len() {
            let tm = self.meta.tier_metas[tier_idx];
            if tm.fill_count > 0 {
                let newest_slot = tm.newest_index;
                let bucket = self.read_bucket_from_storage(tier_idx, newest_slot)?;
                self.tier_buffers[tier_idx].in_progress = Some(bucket);
                self.tier_buffers[tier_idx].in_progress_disk_slot = Some(newest_slot);
                self.tier_buffers[tier_idx].in_progress_dirty = false;
            }
        }
        Ok(())
    }

    fn ensure_1s_bucket(&mut self, sec: u32) -> Result<(), String> {
        let hist_bins = self.header.histogram.bin_count();
        let kind = self.header.kind;

        if let Some(b) = self.tier_buffers[0].in_progress.as_ref()
            && sec < b.start_time()
        {
            return Err(format!(
                "non-monotonic timestamp: second {sec} precedes current 1 s bucket {}",
                b.start_time()
            ));
        }

        let need_rotate = match self.tier_buffers[0].in_progress.as_ref() {
            None => true,
            Some(b) => sec > b.start_time(),
        };

        if need_rotate {
            if let Some(old_1s) = self.tier_buffers[0].in_progress.take() {
                let disk_slot = self.tier_buffers[0].in_progress_disk_slot.take();
                let was_dirty = self.tier_buffers[0].in_progress_dirty;
                self.tier_buffers[0].in_progress_dirty = false;

                if old_1s.is_data_bucket() {
                    // Roll the closed 1 s bucket directly into every coarser tier.
                    self.rollup_1s_to_coarser_tiers(&old_1s)?;
                    match disk_slot {
                        None => self.tier_buffers[0].closed_pending.push(old_1s),
                        Some(slot) if was_dirty => {
                            let payload = old_1s.to_bytes(self.header.include_higher_moments);
                            let seq = self.alloc_seq();
                            self.write_bucket_slot(0, slot, seq, &payload)?;
                            self.cache_1s_slot(slot, old_1s);
                        }
                        Some(_) => {}
                    }
                }
            }
            self.tier_buffers[0].in_progress = Some(BucketData::empty(kind, sec, hist_bins));
            self.tier_buffers[0].in_progress_disk_slot = None;
            self.tier_buffers[0].in_progress_dirty = false;
        }
        Ok(())
    }

    /// Combines a closing 1 s bucket directly into every coarser tier `1..T`.
    fn rollup_1s_to_coarser_tiers(&mut self, closed_1s: &BucketData) -> Result<(), String> {
        let kind = self.header.kind;
        let hist_bins = self.header.histogram.bin_count();
        let sec = closed_1s.start_time();

        for tier_idx in 1..self.header.tiers.len() {
            let bucket_secs = self.header.tiers[tier_idx].bucket_secs;
            let coarse_start = (sec / bucket_secs) * bucket_secs;

            let need_rotate = match self.tier_buffers[tier_idx].in_progress.as_ref() {
                None => true,
                Some(b) => coarse_start > b.start_time(),
            };

            if need_rotate {
                if let Some(old_coarse) = self.tier_buffers[tier_idx].in_progress.take() {
                    let disk_slot = self.tier_buffers[tier_idx].in_progress_disk_slot.take();
                    let was_dirty = self.tier_buffers[tier_idx].in_progress_dirty;
                    self.tier_buffers[tier_idx].in_progress_dirty = false;

                    if old_coarse.is_data_bucket() {
                        match disk_slot {
                            None => self.tier_buffers[tier_idx].closed_pending.push(old_coarse),
                            Some(slot) if was_dirty => {
                                let payload =
                                    old_coarse.to_bytes(self.header.include_higher_moments);
                                let seq = self.alloc_seq();
                                self.write_bucket_slot(tier_idx, slot, seq, &payload)?;
                            }
                            Some(_) => {}
                        }
                    }
                }
                self.tier_buffers[tier_idx].in_progress =
                    Some(BucketData::empty(kind, coarse_start, hist_bins));
                self.tier_buffers[tier_idx].in_progress_disk_slot = None;
                self.tier_buffers[tier_idx].in_progress_dirty = false;
            }

            if let Some(ref mut cur) = self.tier_buffers[tier_idx].in_progress {
                cur.combine_from(closed_1s);
                self.tier_buffers[tier_idx].in_progress_dirty = true;
            }
        }
        Ok(())
    }

    fn cache_1s_slot(&mut self, slot: u32, bucket: BucketData) {
        if self.read_cache_1s_cap == 0 {
            return;
        }
        self.read_cache_1s.insert(slot, bucket);
        while self.read_cache_1s.len() > self.read_cache_1s_cap {
            self.read_cache_1s.pop_first();
        }
    }

    fn write_raw_slot(&mut self, slot: u32, seq: u64, payload: &[u8]) -> Result<(), String> {
        match &mut self.backend {
            StorageBackend::File(f) => f.write_raw_slot(slot, seq, payload),
            StorageBackend::Memory { raw_slots, .. } => {
                raw_slots[slot as usize] = Some(payload.to_vec());
                Ok(())
            }
        }
    }

    fn read_raw_slot(&mut self, slot: u32) -> Result<Vec<u8>, String> {
        match &mut self.backend {
            StorageBackend::File(f) => f.read_raw_slot(slot),
            StorageBackend::Memory { raw_slots, .. } => raw_slots[slot as usize]
                .clone()
                .ok_or_else(|| format!("empty memory raw slot {slot}")),
        }
    }

    fn write_bucket_slot(
        &mut self,
        tier_idx: usize,
        slot: u32,
        seq: u64,
        payload: &[u8],
    ) -> Result<(), String> {
        match &mut self.backend {
            StorageBackend::File(f) => f.write_bucket_slot(tier_idx, slot, seq, payload),
            StorageBackend::Memory { tier_slots, .. } => {
                tier_slots[tier_idx][slot as usize] = Some(payload.to_vec());
                Ok(())
            }
        }
    }

    fn read_bucket_from_storage(
        &mut self,
        tier_idx: usize,
        slot: u32,
    ) -> Result<BucketData, String> {
        let payload = match &mut self.backend {
            StorageBackend::File(f) => f.read_bucket_slot(tier_idx, slot)?,
            StorageBackend::Memory { tier_slots, .. } => tier_slots[tier_idx][slot as usize]
                .clone()
                .ok_or_else(|| format!("empty memory bucket slot {slot} in tier {tier_idx}"))?,
        };
        BucketData::from_bytes(
            self.header.kind,
            &payload,
            self.header.include_higher_moments,
            self.header.histogram.bin_count(),
        )
    }

    fn read_all_raw_payloads(&mut self) -> Result<Vec<Vec<u8>>, String> {
        let rm = self.meta.raw_meta;
        let mut out = Vec::with_capacity(rm.fill_count as usize + self.pending_raw.len());
        for pos in 0..rm.fill_count {
            if let Some(phys) = rm.physical_index(pos) {
                out.push(self.read_raw_slot(phys)?);
            }
        }
        out.extend(self.pending_raw.iter().cloned());
        Ok(out)
    }

    /// Returns the logical count of buckets available in `tier_idx` (on-disk
    /// non-shadowed + closed_pending + in_progress).
    fn tier_logical_len(&self, tier_idx: usize) -> usize {
        let tm = self.meta.tier_metas[tier_idx];
        let tb = &self.tier_buffers[tier_idx];
        let disk_count = if tb.in_progress_disk_slot.is_some() && tm.fill_count > 0 {
            (tm.fill_count - 1) as usize
        } else {
            tm.fill_count as usize
        };
        let in_prog = usize::from(tb.in_progress.as_ref().is_some_and(|b| b.is_data_bucket()));
        disk_count + tb.closed_pending.len() + in_prog
    }

    /// Reads the bucket at logical index `pos` (0 = oldest) in `tier_idx`,
    /// consulting the RAM write buffer and 1 s read cache before seeking disk.
    fn read_tier_logical(&mut self, tier_idx: usize, pos: usize) -> Result<BucketData, String> {
        let tm = self.meta.tier_metas[tier_idx];
        let disk_count =
            if self.tier_buffers[tier_idx].in_progress_disk_slot.is_some() && tm.fill_count > 0 {
                (tm.fill_count - 1) as usize
            } else {
                tm.fill_count as usize
            };

        if pos < disk_count {
            let phys = tm
                .physical_index(pos as u32)
                .ok_or_else(|| format!("invalid logical pos {pos} in tier {tier_idx}"))?;
            if tier_idx == 0
                && let Some(cached) = self.read_cache_1s.get(&phys)
            {
                return Ok(cached.clone());
            }
            let bucket = self.read_bucket_from_storage(tier_idx, phys)?;
            if tier_idx == 0 {
                self.cache_1s_slot(phys, bucket.clone());
            }
            return Ok(bucket);
        }

        let rem = pos - disk_count;
        let closed_len = self.tier_buffers[tier_idx].closed_pending.len();
        if rem < closed_len {
            return Ok(self.tier_buffers[tier_idx].closed_pending[rem].clone());
        }

        let mut in_prog = self.tier_buffers[tier_idx]
            .in_progress
            .clone()
            .ok_or_else(|| format!("missing in-progress bucket at pos {pos} in tier {tier_idx}"))?;

        // For coarser tiers, include tier 0's live in-progress 1 s bucket if it
        // belongs to this coarse bucket.
        if tier_idx > 0
            && let Some(ref live_1s) = self.tier_buffers[0].in_progress
            && live_1s.is_data_bucket()
        {
            let b_secs = self.header.tiers[tier_idx].bucket_secs;
            let live_coarse = (live_1s.start_time() / b_secs) * b_secs;
            if live_coarse == in_prog.start_time() {
                in_prog.combine_from(live_1s);
            }
        }
        Ok(in_prog)
    }

    /// Binary searches `tier_idx` for the first logical index with
    /// `start_time >= target_start`.
    fn lower_bound_tier(&mut self, tier_idx: usize, target_start: u32) -> Result<usize, String> {
        let len = self.tier_logical_len(tier_idx);
        let mut lo = 0usize;
        let mut hi = len;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let b = self.read_tier_logical(tier_idx, mid)?;
            if b.start_time() < target_start {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        Ok(lo)
    }

    /// Reads all buckets in `tier_idx` whose time span `[b.start, b.start + bucket_secs)`
    /// overlaps `[q_start, q_end]` (for `q_start < q_end`, or containing `q_start` if equal).
    fn read_overlapping_in_tier(
        &mut self,
        tier_idx: usize,
        q_start: f64,
        q_end: f64,
    ) -> Result<Vec<BucketData>, String> {
        let len = self.tier_logical_len(tier_idx);
        if len == 0 {
            return Ok(Vec::new());
        }
        let b_secs = self.header.tiers[tier_idx].bucket_secs;
        let min_start = if q_start <= 0.0 {
            0u32
        } else {
            let s = q_start.floor() as u64;
            ((s / b_secs as u64) * b_secs as u64).min(u32::MAX as u64) as u32
        };

        let start_idx = self.lower_bound_tier(tier_idx, min_start)?;
        let mut out = Vec::new();
        for pos in start_idx..len {
            let b = self.read_tier_logical(tier_idx, pos)?;
            let b_start = b.start_time() as f64;
            if q_start < q_end {
                if b_start >= q_end {
                    break;
                }
                if b_start + b_secs as f64 > q_start {
                    out.push(b);
                }
            } else {
                if b_start > q_end {
                    break;
                }
                if b_start + b_secs as f64 >= q_start {
                    out.push(b);
                }
            }
        }
        Ok(out)
    }

    /// Returns the oldest `start_time` available in `tier_idx`, if any.
    fn oldest_start_in_tier(&mut self, tier_idx: usize) -> Result<Option<u32>, String> {
        if self.tier_logical_len(tier_idx) == 0 {
            return Ok(None);
        }
        Ok(Some(self.read_tier_logical(tier_idx, 0)?.start_time()))
    }

    /// Selects non-overlapping buckets covering `[q_start, q_end]` in
    /// chronological order, using coarser tiers for complete interior buckets
    /// and finer tiers at straddling edges (never splitting a bucket).
    fn select_buckets(
        &mut self,
        q_start: f64,
        q_end: f64,
        edge: EdgePolicy,
    ) -> Result<Vec<Selected>, String> {
        let top_tier = self.header.tiers.len() - 1;
        let mut out = Vec::new();
        self.query_bounds = (q_start, q_end);
        self.select_buckets_tier(top_tier, q_start, q_end, edge, &mut out)?;
        Ok(out)
    }

    fn select_buckets_tier(
        &mut self,
        tier_idx: usize,
        q_start: f64,
        q_end: f64,
        edge: EdgePolicy,
        out: &mut Vec<Selected>,
    ) -> Result<(), String> {
        if q_end < q_start {
            return Ok(());
        }
        let b_secs = self.header.tiers[tier_idx].bucket_secs;
        let buckets = self.read_overlapping_in_tier(tier_idx, q_start, q_end)?;
        if buckets.is_empty() {
            if tier_idx > 0 {
                return self.select_buckets_tier(tier_idx - 1, q_start, q_end, edge, out);
            }
            return Ok(());
        }

        let first_start = buckets[0].start_time() as f64;
        if tier_idx > 0 && first_start > q_start {
            self.select_buckets_tier(tier_idx - 1, q_start, first_start, edge, out)?;
        }

        for b in &buckets {
            let b_start = b.start_time() as f64;
            let b_end = b_start + b_secs as f64;
            if b_start >= q_start && b_end <= q_end {
                out.push(Selected::stored(b.clone(), b_secs));
            } else {
                let lo = q_start.max(b_start);
                let hi = q_end.min(b_end);
                self.resolve_edge(tier_idx, lo, hi, edge, b, out)?;
            }
        }

        let last_end = buckets[buckets.len() - 1].start_time() as f64 + b_secs as f64;
        if tier_idx > 0 && last_end < q_end {
            self.select_buckets_tier(tier_idx - 1, last_end, q_end, edge, out)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct Selected {
    data: BucketData,
    from: f64,
    to: f64,
}

impl Selected {
    fn restore_span(&self, mut previous: QuerySpan, span: &mut QuerySpan) {
        previous.covered_start = Some(match previous.covered_start {
            Some(v) => v.min(self.from),
            None => self.from,
        });
        previous.covered_end = Some(match previous.covered_end {
            Some(v) => v.max(self.to),
            None => self.to,
        });
        *span = previous;
    }

    fn stored(data: BucketData, secs: u32) -> Self {
        let from = data.start_time() as f64;
        Self {
            data,
            from,
            to: from + secs as f64,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct RawPoint {
    time: f64,
    value: f64,
    fuel: f64,
    flags: u32,
}

impl RawPoint {
    fn gap(&self) -> bool {
        (self.flags & RAW_FLAG_GAP_BEFORE) != 0
    }
}

fn bucket_coverage(b: &BucketData) -> (f64, u32) {
    match b {
        BucketData::Increment(b) => (b.covered_secs, b.count),
        BucketData::Level(b) => (b.covered_secs, b.count),
        BucketData::Economy(b) => (b.covered_secs, b.count),
    }
}

fn overlap(a: f64, b: f64, c: f64, d: f64) -> f64 {
    (b.min(d) - a.max(c)).max(0.0)
}

impl OverTimeStore {
    fn retained_raw_len(&self) -> usize {
        (self.meta.raw_meta.fill_count as usize + self.pending_raw.len())
            .min(self.header.raw_ring_size as usize)
    }

    fn raw_all_retained(&self) -> bool {
        self.header.raw_ring_size > 0
            && self.meta.raw_meta.fill_count as usize + self.pending_raw.len()
                < self.header.raw_ring_size as usize
    }

    fn raw_point(&mut self, idx: usize) -> Result<RawPoint, String> {
        let disk = self.meta.raw_meta.fill_count as usize;
        let total = disk + self.pending_raw.len();
        let actual = idx + total - self.retained_raw_len();
        let owned;
        let bytes: &[u8] = if actual < disk {
            let phys = self
                .meta
                .raw_meta
                .physical_index(actual as u32)
                .ok_or_else(|| format!("invalid raw index {actual}"))?;
            owned = self.read_raw_slot(phys)?;
            &owned
        } else {
            &self.pending_raw[actual - disk]
        };
        if self.header.kind == StoreKind::Economy {
            let r = EconomyRawRecord::from_bytes(bytes)?;
            Ok(RawPoint {
                time: r.time,
                value: r.distance,
                fuel: r.fuel,
                flags: r.flags,
            })
        } else {
            let r = RawRecord::from_bytes(bytes)?;
            Ok(RawPoint {
                time: r.time,
                value: r.value,
                fuel: 0.0,
                flags: r.flags,
            })
        }
    }

    fn raw_lower_bound(&mut self, time: f64) -> Result<usize, String> {
        let mut lo = 0;
        let mut hi = self.retained_raw_len();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.raw_point(mid)?.time < time {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        Ok(lo)
    }

    /// Finds the bucket of one tier that contains `time`.
    fn tier_bucket_at(&mut self, tier: usize, time: f64) -> Result<Option<BucketData>, String> {
        let len = self.tier_logical_len(tier);
        let secs = self.header.tiers[tier].bucket_secs as u64;
        let aligned = ((time.floor().max(0.0) as u64 / secs) * secs) as u32;
        let idx = self.lower_bound_tier(tier, aligned)?;
        if idx < len {
            let b = self.read_tier_logical(tier, idx)?;
            if b.start_time() == aligned {
                return Ok(Some(b));
            }
        }
        Ok(None)
    }

    /// Start of an increment interval when the preceding raw record gives it.
    fn direct_increment_start(&mut self, idx: usize) -> Result<Option<f64>, String> {
        let cur = self.raw_point(idx)?;
        if idx > 0 && !cur.gap() {
            Ok(Some(self.raw_point(idx - 1)?.time))
        } else {
            Ok(None)
        }
    }

    fn unknown_lower(&mut self, idx: usize) -> Result<Option<f64>, String> {
        if idx > 0 {
            Ok(Some(self.raw_point(idx - 1)?.time))
        } else if self.raw_all_retained() {
            Ok(Some(0.0))
        } else {
            Ok(None)
        }
    }

    /// Recovers the start of an increment that follows a gap from the covered
    /// time of stored buckets, using the finest tier retained for each period.
    /// Returns None when it cannot be determined.
    fn recover_increment_start(&mut self, idx: usize) -> Result<Option<f64>, String> {
        self.recover_increment_start_inner(idx, &mut Vec::new())
    }

    fn recover_increment_start_inner(
        &mut self,
        idx: usize,
        active: &mut Vec<usize>,
    ) -> Result<Option<f64>, String> {
        if active.contains(&idx) || active.len() >= 32 {
            return Ok(None);
        }
        active.push(idx);
        let result = self.recover_increment_start_walk(idx, active);
        active.pop();
        result
    }

    fn recover_increment_start_walk(
        &mut self,
        idx: usize,
        active: &mut Vec<usize>,
    ) -> Result<Option<f64>, String> {
        let cur = self.raw_point(idx)?;
        let Some(lower) = self.unknown_lower(idx)? else {
            return Ok(None);
        };
        let to = cur.time;
        let oldest = self.raw_point(0)?.time;
        let mut end = to;
        const EPS: f64 = 1e-9;
        while end > lower {
            let mut source = None;
            for tier in 0..self.header.tiers.len() {
                let secs = self.header.tiers[tier].bucket_secs as f64;
                let mut start = (end / secs).floor() * secs;
                if start >= end {
                    start -= secs;
                }
                if start < 0.0 {
                    continue;
                }
                if let Some(b) = self.tier_bucket_at(tier, start)? {
                    source = Some((start, start + secs, bucket_coverage(&b).0));
                    break;
                }
                let n = self.tier_logical_len(tier);
                let complete = n < self.header.tiers[tier].ring_size as usize;
                let oldest_bucket = self.oldest_start_in_tier(tier)?;
                if complete || oldest_bucket.is_some_and(|o| (o as f64) <= start) {
                    source = Some((start, start + secs, 0.0));
                    break;
                }
            }
            let Some((sec_f, bucket_end, covered)) = source else {
                return Ok(None);
            };
            if covered == 0.0 {
                return Ok(Some(end));
            }
            if !self.raw_all_retained() && sec_f < oldest {
                return Ok(None);
            }
            let mut known = 0.0;
            let len = self.retained_raw_len();
            let mut j = self.raw_lower_bound(sec_f)?;
            while j < len {
                let p = self.raw_point(j)?;
                if j != idx {
                    if let Some(start) = self.direct_increment_start(j)? {
                        if start >= bucket_end {
                            break;
                        }
                        known += overlap(start, p.time, sec_f, bucket_end);
                    } else {
                        match self.unknown_lower(j)? {
                            Some(l) if l >= bucket_end => break,
                            Some(l) => {
                                if overlap(l, p.time, sec_f, bucket_end) > 0.0 {
                                    match self.recover_increment_start_inner(j, active)? {
                                        Some(start) => {
                                            known += overlap(start, p.time, sec_f, bucket_end);
                                        }
                                        None => return Ok(None),
                                    }
                                }
                            }
                            None => {
                                if j < idx && p.time > sec_f {
                                    return Ok(None);
                                }
                            }
                        }
                    }
                }
                if p.time >= bucket_end {
                    break;
                }
                j += 1;
            }
            let own = covered - known;
            if own < -1e-7 {
                return Ok(None);
            }
            if own <= EPS {
                return Ok(Some(end));
            }
            let candidate = end - own;
            let boundary = sec_f.max(lower);
            if candidate < boundary - 1e-7 {
                return Ok(None);
            }
            if candidate <= boundary + EPS {
                if boundary <= lower {
                    return Ok(Some(lower));
                }
                end = sec_f;
            } else {
                return Ok(Some(candidate));
            }
        }
        Ok(Some(lower.min(to)))
    }

    /// Reconstructs one window edge from raw readings. Returns None when the
    /// raw ring does not cover the whole edge.
    fn raw_edge(
        &mut self,
        lo: f64,
        hi: f64,
        edge: EdgePolicy,
    ) -> Result<Option<Vec<Selected>>, String> {
        let len = self.retained_raw_len();
        if len == 0 || hi <= lo || (lo < 0.0 && !self.raw_all_retained()) {
            return Ok(None);
        }
        let oldest = self.raw_point(0)?;
        if !self.raw_all_retained() && lo < oldest.time {
            return Ok(None);
        }
        let (q_start, q_end) = self.query_bounds;
        let lo_internal = lo != q_start;
        let hi_internal = hi != q_end;
        let kind = self.header.kind;
        let hist = self.header.histogram.clone();

        let first = self.raw_lower_bound(lo.max(0.0))?;
        let mut built: BTreeMap<u32, Selected> = BTreeMap::new();

        let mut idx = first;
        while idx < len {
            let p = self.raw_point(idx)?;
            if (p.flags & RAW_FLAG_VALID) == 0 {
                return Ok(None);
            }
            let prev = if idx > 0 {
                Some(self.raw_point(idx - 1)?)
            } else {
                None
            };

            // Interval ending at this reading, if it is connected to earlier data.
            let interval_start: Option<f64> = match kind {
                StoreKind::Level => match prev {
                    Some(prev) if !p.gap() && p.time > prev.time => Some(prev.time),
                    _ => None,
                },
                StoreKind::Increment | StoreKind::Economy => {
                    match self.direct_increment_start(idx)? {
                        Some(s) => Some(s),
                        None => {
                            // Skip intervals that cannot contribute to this edge.
                            if p.time < lo
                                || (idx > 0 && prev.is_some_and(|v| v.time >= hi))
                                || (p.time > hi
                                    && !hi_internal
                                    && edge == EdgePolicy::ExcludePartial)
                            {
                                None
                            } else {
                                match self.recover_increment_start(idx)? {
                                    Some(s) => Some(s),
                                    None => return Ok(None),
                                }
                            }
                        }
                    }
                }
            };

            let mut take_reading = false;
            if kind == StoreKind::Level {
                take_reading = p.time >= lo && p.time < hi;
            }

            if let Some(from) = interval_start
                && p.time > from
            {
                let mut a = from;
                let mut b = p.time;
                let mut outside = false;
                if lo_internal {
                    if b <= lo {
                        outside = true;
                    } else {
                        a = a.max(lo);
                    }
                }
                if hi_internal {
                    if a >= hi {
                        outside = true;
                    } else {
                        b = b.min(hi);
                    }
                }
                let overlaps = !outside && a < hi && b > lo;
                let selected =
                    overlaps && ((a >= lo && b <= hi) || edge == EdgePolicy::IncludePartial);
                if selected {
                    let full_dt = p.time - from;
                    let ends_here = b == p.time;
                    let mut cur = a;
                    while cur < b {
                        let sec = cur.floor() as u32;
                        let seg_end = b.min(sec as f64 + 1.0);
                        let dt = seg_end - cur;
                        let last_piece = seg_end >= b && ends_here;
                        let entry = built.entry(sec).or_insert_with(|| Selected {
                            data: BucketData::empty(kind, sec, hist.bin_count()),
                            from: cur,
                            to: seg_end,
                        });
                        entry.from = entry.from.min(cur);
                        entry.to = entry.to.max(seg_end);
                        match &mut entry.data {
                            BucketData::Level(bucket) => {
                                let v0 = prev.map(|x| x.value).unwrap_or(p.value);
                                let va = v0 + (p.value - v0) * ((cur - from) / full_dt);
                                let vb = v0 + (p.value - v0) * ((seg_end - from) / full_dt);
                                bucket.add_interval(
                                    dt,
                                    va,
                                    vb,
                                    (p.value - v0).abs(),
                                    Some(0.0),
                                    &hist,
                                );
                            }
                            BucketData::Increment(bucket) => {
                                let rate = p.value / full_dt;
                                bucket.add_interval(
                                    dt,
                                    rate * dt,
                                    rate,
                                    seg_end,
                                    last_piece,
                                    Some(0.0),
                                    Some(0.0),
                                    &hist,
                                );
                            }
                            BucketData::Economy(bucket) => {
                                let dr = p.value / full_dt;
                                let fr = p.fuel / full_dt;
                                bucket.add_interval(
                                    dt,
                                    dr * dt,
                                    fr * dt,
                                    dr,
                                    fr,
                                    seg_end,
                                    last_piece,
                                    Some(0.0),
                                    Some(0.0),
                                    Some(0.0),
                                    Some(0.0),
                                    &hist,
                                );
                            }
                        }
                        cur = seg_end;
                    }
                }
            } else if kind != StoreKind::Level
                && interval_start == Some(p.time)
                && p.time >= lo
                && p.time < hi
            {
                take_reading = true;
            }

            if take_reading {
                let sec = p.time.floor() as u32;
                let entry = built.entry(sec).or_insert_with(|| Selected {
                    data: BucketData::empty(kind, sec, hist.bin_count()),
                    from: p.time,
                    to: p.time,
                });
                entry.from = entry.from.min(p.time);
                entry.to = entry.to.max(p.time);
                match &mut entry.data {
                    BucketData::Level(b) => b.add_reading(p.time, p.value, &hist),
                    BucketData::Increment(b) => {
                        b.add_interval(0.0, 0.0, 0.0, p.time, true, None, None, &hist);
                    }
                    BucketData::Economy(b) => {
                        b.add_interval(
                            0.0, 0.0, 0.0, 0.0, 0.0, p.time, true, None, None, None, None, &hist,
                        );
                    }
                }
            }

            if p.time > hi {
                break;
            }
            idx += 1;
        }

        // Raw records do not store sensor steps or supplied increment error
        // bounds. Take exact bounds from a stored bucket when the edge holds
        // all of it; otherwise the stored bound of that bucket is an upper bound.
        let mut used: Vec<(usize, u32)> = Vec::new();
        let mut out = Vec::with_capacity(built.len());
        for (sec, mut item) in built {
            if bucket_coverage(&item.data).0 > 0.0 {
                let mut source = None;
                for tier in 0..self.header.tiers.len() {
                    if let Some(b) = self.tier_bucket_at(tier, sec as f64)? {
                        source = Some((tier, b));
                        break;
                    }
                }
                let errors = match source {
                    Some((tier, src)) => {
                        let key = (tier, src.start_time());
                        if used.contains(&key) && tier != 0 {
                            // The same coarser bucket already supplied the upper bound.
                            [0.0; 4]
                        } else {
                            used.push(key);
                            error_values(&src)
                        }
                    }
                    None => [super::INVALID_F64; 4],
                };
                match &mut item.data {
                    BucketData::Increment(b) => {
                        b.resolution_error = errors[0];
                        b.interpolation_error = errors[1];
                    }
                    BucketData::Level(b) => {
                        b.resolution_error = errors[0];
                    }
                    BucketData::Economy(b) => {
                        b.dist_resolution_error = errors[0];
                        b.dist_interpolation_error = errors[1];
                        b.fuel_resolution_error = errors[2];
                        b.fuel_interpolation_error = errors[3];
                    }
                }
            }
            out.push(item);
        }
        Ok(Some(out))
    }

    fn resolve_edge(
        &mut self,
        tier_idx: usize,
        lo: f64,
        hi: f64,
        edge: EdgePolicy,
        bucket: &BucketData,
        out: &mut Vec<Selected>,
    ) -> Result<(), String> {
        if let Some(raw) = self.raw_edge(lo, hi, edge)? {
            out.extend(raw);
            return Ok(());
        }
        for finer in (0..tier_idx).rev() {
            if let Some(oldest) = self.oldest_start_in_tier(finer)?
                && (oldest as f64) <= lo
            {
                return self.select_buckets_tier(finer, lo, hi, edge, out);
            }
        }
        let b_start = bucket.start_time() as f64;
        let secs = self.header.tiers[tier_idx].bucket_secs;
        let b_end = b_start + secs as f64;
        let crosses_internal = (lo != self.query_bounds.0 && b_start < lo)
            || (hi != self.query_bounds.1 && b_end > hi);
        if edge == EdgePolicy::IncludePartial && !crosses_internal {
            out.push(Selected::stored(bucket.clone(), secs));
        }
        Ok(())
    }
}

fn error_values(b: &BucketData) -> [f64; 4] {
    match b {
        BucketData::Increment(b) => [b.resolution_error, b.interpolation_error, 0.0, 0.0],
        BucketData::Level(b) => [b.resolution_error, b.interpolation_error, 0.0, 0.0],
        BucketData::Economy(b) => [
            b.dist_resolution_error,
            b.dist_interpolation_error,
            b.fuel_resolution_error,
            b.fuel_interpolation_error,
        ],
    }
}
