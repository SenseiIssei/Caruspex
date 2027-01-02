//! Pointer sets and resets for aggregates backed by an over-time store.
//!
//! A pointer set records the start time (and optional end time) of an
//! aggregate on the store's UTC time grid. Resetting one aggregate, a
//! selection of aggregates, or an entire car moves pointers and never erases
//! store buckets.

use std::collections::BTreeMap;

/// Position of one aggregate on a store's UTC time grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PointerSet {
    /// Start time in seconds since the Unix epoch (UTC).
    pub(crate) start_time: f64,
    /// Optional fixed end time in seconds since the Unix epoch (UTC).
    /// `None` means the aggregate ends at "now".
    pub(crate) end_time: Option<f64>,
}

impl PointerSet {
    /// Creates an open-ended aggregate starting at `start_time` and ending now.
    pub(crate) fn from_start(start_time: f64) -> Self {
        Self {
            start_time,
            end_time: None,
        }
    }

    /// Creates a fixed-span aggregate covering `[start_time, end_time]`.
    pub(crate) fn fixed_span(start_time: f64, end_time: f64) -> Self {
        Self {
            start_time,
            end_time: Some(end_time),
        }
    }

    /// Moves the start pointer to `now` and clears any fixed end pointer.
    pub(crate) fn reset_to(&mut self, now: f64) {
        self.start_time = now;
        self.end_time = None;
    }

    /// Returns the effective `(start, end)` bounds given the current UTC time.
    pub(crate) fn effective_bounds(&self, now: f64) -> (f64, f64) {
        (self.start_time, self.end_time.unwrap_or(now))
    }
}

/// Collection of named pointer sets (e.g., trip meters, calendar spans,
/// rolling aggregates) stored separately from the bucket rings.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PointerTable {
    entries: BTreeMap<String, PointerSet>,
}

impl PointerTable {
    pub(crate) fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    pub(crate) fn set(&mut self, id: impl Into<String>, pointers: PointerSet) {
        self.entries.insert(id.into(), pointers);
    }

    pub(crate) fn get(&self, id: &str) -> Option<&PointerSet> {
        self.entries.get(id)
    }

    pub(crate) fn remove(&mut self, id: &str) -> Option<PointerSet> {
        self.entries.remove(id)
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Resets a single aggregate's start pointer to `now`. Returns `true` if
    /// the aggregate existed. Never touches store buckets.
    pub(crate) fn reset_one(&mut self, id: &str, now: f64) -> bool {
        if let Some(p) = self.entries.get_mut(id) {
            p.reset_to(now);
            true
        } else {
            false
        }
    }

    /// Resets a selection of aggregates to `now`. Returns how many existed.
    pub(crate) fn reset_many<'a>(
        &mut self,
        ids: impl IntoIterator<Item = &'a str>,
        now: f64,
    ) -> usize {
        let mut count = 0;
        for id in ids {
            if self.reset_one(id, now) {
                count += 1;
            }
        }
        count
    }

    /// Car reset: moves every aggregate's start pointer to `now` without
    /// modifying any store file.
    pub(crate) fn reset_all(&mut self, now: f64) {
        for p in self.entries.values_mut() {
            p.reset_to(now);
        }
    }
}
