//! Disk-backed circular-buffer over-time store for windowed formula functions,
//! recent fuel economy values and the trip computer.
//!
//! Each store is a plain little-endian file with a fixed binary layout (no
//! memory mapping), holding a raw ring and one or more rollup tiers. Buckets
//! are sparse (written only when data exists), aligned to UTC, and carry
//! covered time and exact combinable statistics.

pub(crate) mod buckets;
pub(crate) mod format;
pub(crate) mod pointers;
pub(crate) mod store;

#[cfg(test)]
mod tests;

pub(crate) use buckets::{
    EconomyBucket, EconomyRawRecord, EconomySummary, INVALID_F64, INVALID_OFFSET, IncrementBucket,
    IncrementSummary, LevelBucket, LevelSummary, RAW_FLAG_GAP_BEFORE, RAW_FLAG_VALID, RawRecord,
};
pub(crate) use format::{
    FIELD_TYPE_F64, FIELD_TYPE_U32, FieldDescriptor, RingMeta, STORE_FORMAT_VERSION, STORE_MAGIC,
    StoreHeader,
};
pub(crate) use pointers::{PointerSet, PointerTable};
pub(crate) use store::{EdgePolicy, OverTimeStore, QuerySpan};

/// Maximum bucket length in seconds: must stay strictly under 49.71 days so
/// that millisecond offsets from the bucket start fit in `u32` without
/// colliding with [`INVALID_OFFSET`] (`0xFFFF_FFFF`).
pub(crate) const MAX_BUCKET_SECS: u32 = 4_294_967;

/// Default flush interval in seconds (suggested default).
pub(crate) const DEFAULT_FLUSH_INTERVAL_SECS: f64 = 20.0;

/// Default RAM read-cache capacity in 1 s buckets (5 minutes).
pub(crate) const DEFAULT_READ_CACHE_1S_BUCKETS: usize = 300;

/// Default write-buffer limit in buffered records before triggering an early flush.
pub(crate) const DEFAULT_WRITE_BUFFER_LIMIT: usize = 1024;

/// Store series kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum StoreKind {
    Increment = 0,
    Level = 1,
    Economy = 2,
}

impl StoreKind {
    pub(crate) fn from_u8(v: u8) -> Result<Self, String> {
        match v {
            0 => Ok(Self::Increment),
            1 => Ok(Self::Level),
            2 => Ok(Self::Economy),
            _ => Err(format!("unknown over-time store kind: {v}")),
        }
    }
}

/// Configuration of one rollup tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TierConfig {
    /// Bucket length in whole seconds. Must be >= 1 and <= [`MAX_BUCKET_SECS`].
    pub(crate) bucket_secs: u32,
    /// Number of bucket slots in this tier's ring. Must be >= 1.
    pub(crate) ring_size: u32,
}

impl TierConfig {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.bucket_secs == 0 {
            return Err("tier bucket_secs must be >= 1".to_string());
        }
        if self.bucket_secs > MAX_BUCKET_SECS {
            return Err(format!(
                "tier bucket_secs {} exceeds maximum {} (49.7 days)",
                self.bucket_secs, MAX_BUCKET_SECS
            ));
        }
        if self.ring_size == 0 {
            return Err("tier ring_size must be >= 1".to_string());
        }
        Ok(())
    }
}

/// How optional histogram bins accumulate values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum HistogramMode {
    None = 0,
    Seconds = 1,
    Readings = 2,
}

impl HistogramMode {
    pub(crate) fn from_u8(v: u8) -> Result<Self, String> {
        match v {
            0 => Ok(Self::None),
            1 => Ok(Self::Seconds),
            2 => Ok(Self::Readings),
            _ => Err(format!("unknown histogram mode: {v}")),
        }
    }
}

/// Optional fixed-bin histogram layout stored in the file header.
///
/// When `mode` is not `None` and `bin_edges` has `k` sorted interior cutoffs,
/// each bucket stores `k + 1` `f64` bins covering
/// `(-inf, e_0), [e_0, e_1), ..., [e_{k-1}, +inf)`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HistogramConfig {
    pub(crate) mode: HistogramMode,
    pub(crate) bin_edges: Vec<f64>,
}

impl HistogramConfig {
    pub(crate) fn none() -> Self {
        Self {
            mode: HistogramMode::None,
            bin_edges: Vec::new(),
        }
    }

    pub(crate) fn bin_count(&self) -> usize {
        if self.mode == HistogramMode::None {
            0
        } else {
            self.bin_edges.len() + 1
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.mode == HistogramMode::None {
            if !self.bin_edges.is_empty() {
                return Err("histogram bin_edges must be empty when mode is None".to_string());
            }
            return Ok(());
        }
        for (i, &e) in self.bin_edges.iter().enumerate() {
            if !e.is_finite() {
                return Err(format!("histogram bin edge {i} is not finite"));
            }
            if i > 0 && e <= self.bin_edges[i - 1] {
                return Err("histogram bin edges must be strictly increasing".to_string());
            }
        }
        Ok(())
    }

    /// Returns the bin index for a value, or `None` if histogram is disabled or
    /// the value is NaN.
    pub(crate) fn bin_index(&self, value: f64) -> Option<usize> {
        if self.mode == HistogramMode::None || value.is_nan() {
            return None;
        }
        let mut idx = 0;
        for &edge in &self.bin_edges {
            if value < edge {
                return Some(idx);
            }
            idx += 1;
        }
        Some(idx)
    }
}

/// Complete configuration for creating a new over-time store.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StoreConfig {
    pub(crate) kind: StoreKind,
    /// Base step in whole seconds (1 s in the standard design).
    pub(crate) base_step_secs: u32,
    /// Number of slots in the raw ring.
    pub(crate) raw_ring_size: u32,
    /// Rollup tiers, ordered from finest (starting with `base_step_secs`, 1 s)
    /// to coarsest.
    pub(crate) tiers: Vec<TierConfig>,
    /// Whether level-series buckets include optional sums of cubes and fourth
    /// powers. Ignored for increment and economy stores (which always include
    /// rate cubed and fourth integrals).
    pub(crate) include_higher_moments: bool,
    /// Optional histogram configuration.
    pub(crate) histogram: HistogramConfig,
    /// Back-pointer to the Garage car ID (stored in header as a safety net).
    pub(crate) car_id: String,
    /// Named target value recorded by this store.
    pub(crate) target_name: String,
    /// Informational fingerprint of the target definition (formula text, unit).
    pub(crate) fingerprint: String,
    /// Scheduled flush interval in seconds.
    pub(crate) flush_interval_secs: f64,
    /// Early flush threshold in buffered records.
    pub(crate) write_buffer_limit: usize,
    /// Maximum number of on-disk 1 s buckets cached in RAM.
    pub(crate) read_cache_1s_buckets: usize,
}

impl StoreConfig {
    /// Suggested default tiers: 1 s (300), 1 min (1500), 1 h (800), 4 h (4400).
    pub(crate) fn default_tiers() -> Vec<TierConfig> {
        vec![
            TierConfig {
                bucket_secs: 1,
                ring_size: 300,
            },
            TierConfig {
                bucket_secs: 60,
                ring_size: 1_500,
            },
            TierConfig {
                bucket_secs: 3_600,
                ring_size: 800,
            },
            TierConfig {
                bucket_secs: 14_400,
                ring_size: 4_400,
            },
        ]
    }

    /// Predefined suggested default increment series store (104 B/bucket,
    /// 735,200 data bytes excluding header and torn-write framing).
    pub(crate) fn default_increment(
        car_id: impl Into<String>,
        target_name: impl Into<String>,
        fingerprint: impl Into<String>,
    ) -> Self {
        Self {
            kind: StoreKind::Increment,
            base_step_secs: 1,
            raw_ring_size: 300,
            tiers: Self::default_tiers(),
            include_higher_moments: true,
            histogram: HistogramConfig::none(),
            car_id: car_id.into(),
            target_name: target_name.into(),
            fingerprint: fingerprint.into(),
            flush_interval_secs: DEFAULT_FLUSH_INTERVAL_SECS,
            write_buffer_limit: DEFAULT_WRITE_BUFFER_LIMIT,
            read_cache_1s_buckets: DEFAULT_READ_CACHE_1S_BUCKETS,
        }
    }

    /// Predefined suggested default level series store (136 B/bucket with
    /// cubes and fourth powers, 959,200 data bytes excluding header and
    /// torn-write framing).
    pub(crate) fn default_level(
        car_id: impl Into<String>,
        target_name: impl Into<String>,
        fingerprint: impl Into<String>,
    ) -> Self {
        Self {
            kind: StoreKind::Level,
            base_step_secs: 1,
            raw_ring_size: 300,
            tiers: Self::default_tiers(),
            include_higher_moments: true,
            histogram: HistogramConfig::none(),
            car_id: car_id.into(),
            target_name: target_name.into(),
            fingerprint: fingerprint.into(),
            flush_interval_secs: DEFAULT_FLUSH_INTERVAL_SECS,
            write_buffer_limit: DEFAULT_WRITE_BUFFER_LIMIT,
            read_cache_1s_buckets: DEFAULT_READ_CACHE_1S_BUCKETS,
        }
    }

    /// Predefined suggested default economy store (208 B/bucket, 1,465,600
    /// data bytes excluding header and torn-write framing).
    pub(crate) fn default_economy(
        car_id: impl Into<String>,
        target_name: impl Into<String>,
        fingerprint: impl Into<String>,
    ) -> Self {
        Self {
            kind: StoreKind::Economy,
            base_step_secs: 1,
            raw_ring_size: 300,
            tiers: Self::default_tiers(),
            include_higher_moments: true,
            histogram: HistogramConfig::none(),
            car_id: car_id.into(),
            target_name: target_name.into(),
            fingerprint: fingerprint.into(),
            flush_interval_secs: DEFAULT_FLUSH_INTERVAL_SECS,
            write_buffer_limit: DEFAULT_WRITE_BUFFER_LIMIT,
            read_cache_1s_buckets: DEFAULT_READ_CACHE_1S_BUCKETS,
        }
    }

    /// Payload size in bytes of one bucket of this configuration (excluding
    /// torn-write framing).
    pub(crate) fn bucket_payload_bytes(&self) -> usize {
        let base = match self.kind {
            StoreKind::Increment => buckets::INCREMENT_BUCKET_BASE_BYTES,
            StoreKind::Level => {
                if self.include_higher_moments {
                    buckets::LEVEL_BUCKET_WITH_MOMENTS_BYTES
                } else {
                    buckets::LEVEL_BUCKET_BASE_BYTES
                }
            }
            StoreKind::Economy => buckets::ECONOMY_BUCKET_BASE_BYTES,
        };
        base + self.histogram.bin_count() * 8
    }

    /// Payload size in bytes of one raw record (excluding torn-write framing).
    pub(crate) fn raw_record_payload_bytes(&self) -> usize {
        match self.kind {
            StoreKind::Increment | StoreKind::Level => buckets::RAW_RECORD_BYTES,
            StoreKind::Economy => buckets::ECONOMY_RAW_RECORD_BYTES,
        }
    }

    /// Total payload bytes of all rings (raw + tiers), excluding header and
    /// torn-write framing. Matches the size table in the design document.
    pub(crate) fn estimated_data_bytes(&self) -> u64 {
        let raw_bytes = self.raw_ring_size as u64 * self.raw_record_payload_bytes() as u64;
        let bucket_size = self.bucket_payload_bytes() as u64;
        let tier_bytes: u64 = self
            .tiers
            .iter()
            .map(|t| t.ring_size as u64 * bucket_size)
            .sum();
        raw_bytes + tier_bytes
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.base_step_secs != 1 {
            return Err(format!(
                "base_step_secs must be 1, got {}",
                self.base_step_secs
            ));
        }
        if self.tiers.is_empty() {
            return Err("store must have at least one tier (the 1 s tier)".to_string());
        }
        if self.tiers[0].bucket_secs != self.base_step_secs {
            return Err(format!(
                "first tier bucket_secs ({}) must equal base_step_secs ({})",
                self.tiers[0].bucket_secs, self.base_step_secs
            ));
        }
        for (i, t) in self.tiers.iter().enumerate() {
            t.validate()?;
            if i > 0 && t.bucket_secs <= self.tiers[i - 1].bucket_secs {
                return Err(
                    "tiers must be ordered with strictly increasing bucket_secs".to_string()
                );
            }
        }
        self.histogram.validate()?;
        if !self.flush_interval_secs.is_finite() || self.flush_interval_secs <= 0.0 {
            return Err("flush_interval_secs must be finite and > 0".to_string());
        }
        if self.write_buffer_limit == 0 {
            return Err("write_buffer_limit must be >= 1".to_string());
        }
        Ok(())
    }
}
