//! Per-car, per-curve calibration configuration and observation store.
//!
//! Each curve of each car lives in `calibration/<car>/<curve>/` next to
//! `garage.json`:
//! - `curve.json`: curve configuration and opt-in switches (`collect`,
//!   `rawCapture`, both off by default).
//! - `observations.jsonl`: one JSON object per observation with stable id and
//!   `excluded` flag.
//! - `raw/`: raw drive samples, written only when `rawCapture` is on.

#[allow(dead_code)]
pub(crate) mod store;
