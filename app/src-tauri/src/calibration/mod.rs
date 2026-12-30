//! Per-car, per-curve calibration configuration, observation store and
//! collectors (driving integrated-rate + settled stops, guided measured steps,
//! and direct reference points).

pub(crate) mod collector;
pub(crate) mod fit_store;
pub(crate) mod store;
pub(crate) mod table_change;
