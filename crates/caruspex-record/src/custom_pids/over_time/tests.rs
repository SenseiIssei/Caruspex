//! Unit tests for the over-time store.

use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_store_path(label: &str) -> PathBuf {
    let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("caruspex_ots_{label}_{pid}_{n}.ots"))
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn approx(a: f64, b: f64, eps: f64) {
    assert!(
        (a - b).abs() <= eps,
        "expected {a} to be within {eps} of {b} (diff {})",
        (a - b).abs()
    );
}

#[test]
fn default_configs_match_design_sizes() {
    let inc = StoreConfig::default_increment("car-1", "distance", "v*dt");
    assert_eq!(inc.bucket_payload_bytes(), 104);
    assert_eq!(inc.raw_record_payload_bytes(), 24);
    assert_eq!(inc.estimated_data_bytes(), 735_200);
    assert!(inc.validate().is_ok());

    let lvl = StoreConfig::default_level("car-1", "speed", "[010D]");
    assert_eq!(lvl.bucket_payload_bytes(), 136);
    assert_eq!(lvl.raw_record_payload_bytes(), 24);
    assert_eq!(lvl.estimated_data_bytes(), 959_200);
    assert!(lvl.validate().is_ok());

    let mut lvl_no_higher = lvl.clone();
    lvl_no_higher.include_higher_moments = false;
    assert_eq!(lvl_no_higher.bucket_payload_bytes(), 120);

    let econ = StoreConfig::default_economy("car-1", "economy", "dist+fuel");
    assert_eq!(econ.bucket_payload_bytes(), 208);
    assert_eq!(econ.raw_record_payload_bytes(), 32);
    assert_eq!(econ.estimated_data_bytes(), 1_465_600);
    assert!(econ.validate().is_ok());
}

#[test]
fn tier_validation_enforces_49_7_day_limit() {
    let mut cfg = StoreConfig::default_increment("c", "t", "f");
    cfg.tiers[3].bucket_secs = MAX_BUCKET_SECS;
    assert!(cfg.validate().is_ok());

    cfg.tiers[3].bucket_secs = MAX_BUCKET_SECS + 1;
    assert!(cfg.validate().is_err());

    cfg.tiers[3].bucket_secs = 0;
    assert!(cfg.validate().is_err());
}

#[test]
fn file_roundtrip_all_three_store_kinds() {
    // Increment store round-trip
    let p_inc = temp_store_path("rt_inc");
    let _g1 = TempFileGuard(p_inc.clone());
    {
        let mut cfg = StoreConfig::default_increment("car-42", "trip_dist", "speed_kmh/3600");
        cfg.tiers = vec![
            TierConfig {
                bucket_secs: 1,
                ring_size: 120,
            },
            TierConfig {
                bucket_secs: 60,
                ring_size: 10,
            },
        ];
        let mut s = OverTimeStore::create(&p_inc, cfg).unwrap();
        for i in 0..70 {
            let from = 1_700_000_000.0 + i as f64;
            let to = from + 1.0;
            s.record_increment(from, to, 10.0 + (i % 5) as f64, Some(0.1), Some(0.05))
                .unwrap();
        }
        s.flush().unwrap();
    }
    {
        let mut s = OverTimeStore::open(&p_inc).unwrap();
        assert_eq!(s.header().car_id, "car-42");
        assert_eq!(s.header().target_name, "trip_dist");
        assert_eq!(s.header().fingerprint, "speed_kmh/3600");
        assert!(!s.header().fields.is_empty());

        let q = s
            .query_increment(1_700_000_000.0, 1_700_000_070.0, EdgePolicy::ExcludePartial)
            .unwrap();
        assert!(q.has_data());
        assert_eq!(q.count, 70);
        approx(q.covered_secs, 70.0, 1e-9);
        // 70 seconds = 14 full cycles of (10+11+12+13+14 = 60) = 840.0
        approx(q.sum, 840.0, 1e-9);
        approx(q.min_rate, 10.0, 1e-9);
        approx(q.max_rate, 14.0, 1e-9);
        approx(q.resolution_error, 70.0 * 0.5 * 0.1, 1e-9);
        approx(q.interpolation_error, 70.0 * 0.05, 1e-9);

        let raw = s.query_last_n_raw(5).unwrap();
        assert_eq!(raw.len(), 5);
        assert!(raw.iter().all(|r| r.is_valid()));
    }

    // Level store round-trip
    let p_lvl = temp_store_path("rt_lvl");
    let _g2 = TempFileGuard(p_lvl.clone());
    {
        let mut cfg = StoreConfig::default_level("car-42", "speed", "[010D]");
        cfg.tiers = vec![
            TierConfig {
                bucket_secs: 1,
                ring_size: 120,
            },
            TierConfig {
                bucket_secs: 60,
                ring_size: 10,
            },
        ];
        let mut s = OverTimeStore::create(&p_lvl, cfg).unwrap();
        for i in 0..=65 {
            let t = 1_700_000_000.0 + i as f64;
            let v = 20.0 + (i as f64) * 0.5;
            s.record_level(t, v, Some(1.0)).unwrap();
        }
        s.flush().unwrap();
    }
    {
        let mut s = OverTimeStore::open(&p_lvl).unwrap();
        let q = s
            .query_level(1_700_000_000.0, 1_700_000_066.0, EdgePolicy::ExcludePartial)
            .unwrap();
        assert!(q.has_data());
        assert_eq!(q.count, 66);
        approx(q.covered_secs, 65.0, 1e-9);
        // Linear ramp from 20.0 to 52.5 over 65 s -> integral = 65 * (20 + 52.5)/2 = 2356.25
        approx(q.integral, 2356.25, 1e-9);
        approx(q.time_weighted_mean().unwrap(), 36.25, 1e-9);
        approx(q.min, 20.0, 1e-9);
        approx(q.max, 52.5, 1e-9);
        approx(q.first, 20.0, 1e-9);
        approx(q.last, 52.5, 1e-9);
        approx(q.rate().unwrap(), 0.5, 1e-9);
    }

    // Economy store round-trip
    let p_econ = temp_store_path("rt_econ");
    let _g3 = TempFileGuard(p_econ.clone());
    {
        let mut cfg = StoreConfig::default_economy("car-42", "fuel_econ", "dist+fuel");
        cfg.tiers = vec![
            TierConfig {
                bucket_secs: 1,
                ring_size: 120,
            },
            TierConfig {
                bucket_secs: 60,
                ring_size: 10,
            },
        ];
        let mut s = OverTimeStore::create(&p_econ, cfg).unwrap();
        for i in 0..65 {
            let from = 1_700_000_000.0 + i as f64;
            let to = from + 1.0;
            let dist = 0.02; // km
            let fuel = 0.002; // L -> 10 km/L
            s.record_economy(
                from,
                to,
                dist,
                fuel,
                Some(0.001),
                Some(0.0),
                Some(0.0001),
                Some(0.0),
            )
            .unwrap();
        }
        s.flush().unwrap();
    }
    {
        let mut s = OverTimeStore::open(&p_econ).unwrap();
        let q = s
            .query_economy(1_700_000_000.0, 1_700_000_065.0, EdgePolicy::ExcludePartial)
            .unwrap();
        assert!(q.has_data());
        assert_eq!(q.count, 65);
        approx(q.covered_secs, 65.0, 1e-9);
        approx(q.dist_sum, 1.3, 1e-9);
        approx(q.fuel_sum, 0.13, 1e-9);
        approx(q.economy().unwrap(), 10.0, 1e-9);
        approx(q.min_economy, 10.0, 1e-9);
        approx(q.max_economy, 10.0, 1e-9);
        // cross_term = sum(d_rate * f_rate * dt) = 65 * 0.02 * 0.002 = 0.0026
        approx(q.cross_term, 0.0026, 1e-12);

        let raw = s
            .query_economy_raw(1_700_000_060.0, 1_700_000_065.0)
            .unwrap();
        assert_eq!(raw.len(), 6);
    }
}

#[test]
fn combine_exactness_coarse_equals_fine() {
    // Compare a 1-tier (1 s only) store against a multi-tier (1 s, 10 s, 60 s)
    // store fed identical readings over 120 seconds.
    let mut cfg_fine = StoreConfig::default_level("c", "speed", "f");
    cfg_fine.tiers = vec![TierConfig {
        bucket_secs: 1,
        ring_size: 200,
    }];
    let mut cfg_multi = StoreConfig::default_level("c", "speed", "f");
    cfg_multi.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 200,
        },
        TierConfig {
            bucket_secs: 10,
            ring_size: 20,
        },
        TierConfig {
            bucket_secs: 60,
            ring_size: 10,
        },
    ];

    let mut s_fine = OverTimeStore::in_memory(cfg_fine).unwrap();
    let mut s_multi = OverTimeStore::in_memory(cfg_multi).unwrap();

    // Base aligned to 60 s boundary
    let base = 1_700_000_040.0;
    for i in 0..120 {
        let t = base + i as f64 + 0.25;
        let v = 30.0 + ((i * 7) % 19) as f64;
        s_fine.record_level(t, v, Some(0.5)).unwrap();
        s_multi.record_level(t, v, Some(0.5)).unwrap();
    }
    // Add one reading after base + 120 so bucket [base+60, base+120) closes cleanly.
    s_fine.record_level(base + 121.0, 40.0, Some(0.5)).unwrap();
    s_multi.record_level(base + 121.0, 40.0, Some(0.5)).unwrap();

    let q_fine = s_fine
        .query_level(base, base + 120.0, EdgePolicy::ExcludePartial)
        .unwrap();
    let q_multi = s_multi
        .query_level(base, base + 120.0, EdgePolicy::ExcludePartial)
        .unwrap();

    assert_eq!(q_fine.count, q_multi.count);
    approx(q_fine.covered_secs, q_multi.covered_secs, 1e-9);
    approx(q_fine.sum, q_multi.sum, 1e-9);
    approx(q_fine.sum_sq, q_multi.sum_sq, 1e-6);
    approx(q_fine.sum_cube, q_multi.sum_cube, 1e-4);
    approx(q_fine.sum_fourth, q_multi.sum_fourth, 1e-2);
    approx(q_fine.integral, q_multi.integral, 1e-9);
    approx(q_fine.integral_sq, q_multi.integral_sq, 1e-6);
    approx(q_fine.min, q_multi.min, 1e-9);
    approx(q_fine.max, q_multi.max, 1e-9);
    assert_eq!(q_fine.min_time, q_multi.min_time);
    assert_eq!(q_fine.max_time, q_multi.max_time);
    approx(q_fine.first, q_multi.first, 1e-9);
    approx(q_fine.last, q_multi.last, 1e-9);
    assert_eq!(q_fine.first_time, q_multi.first_time);
    assert_eq!(q_fine.last_time, q_multi.last_time);
    approx(q_fine.resolution_error, q_multi.resolution_error, 1e-9);
    approx(
        q_fine.interpolation_error,
        q_multi.interpolation_error,
        1e-9,
    );
    approx(q_fine.longest_gap, q_multi.longest_gap, 1e-3);
}

#[test]
fn invalid_marker_propagation_and_zero_readings() {
    // 1. Unknown interpolation error propagates NaN (never 0)
    let mut cfg = StoreConfig::default_increment("c", "d", "f");
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 20,
        },
        TierConfig {
            bucket_secs: 10,
            ring_size: 5,
        },
    ];
    let mut s = OverTimeStore::in_memory(cfg).unwrap();
    // Valid error in second 1000, unknown error in second 1001
    s.record_increment(1000.0, 1001.0, 5.0, Some(0.1), Some(0.02))
        .unwrap();
    s.record_increment(1001.0, 1002.0, 0.0, None, None).unwrap();
    let q = s
        .query_increment(1000.0, 1002.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert!(q.has_data());
    approx(q.sum, 5.0, 1e-9);
    approx(q.covered_secs, 2.0, 1e-9);
    assert!(q.resolution_error.is_nan());
    assert!(q.interpolation_error.is_nan());

    // 2. Zero reading with covered time IS data (mean_rate == Some(0.0)),
    // while empty window has no data (mean_rate == None).
    let q_zero = s
        .query_increment(1001.0, 1002.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert!(q_zero.has_data());
    assert_eq!(q_zero.mean_rate(), Some(0.0));

    let q_empty = s
        .query_increment(5000.0, 5010.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert!(!q_empty.has_data());
    assert_eq!(q_empty.mean_rate(), None);

    // 3. Economy zero-fuel intervals never produce 0 or infinity for min/max economy
    let mut ecfg = StoreConfig::default_economy("c", "e", "f");
    ecfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 20,
        },
        TierConfig {
            bucket_secs: 10,
            ring_size: 5,
        },
    ];
    let mut es = OverTimeStore::in_memory(ecfg).unwrap();
    // Coasting with 0 fuel
    es.record_economy(
        2000.0,
        2001.0,
        0.02,
        0.0,
        Some(0.001),
        Some(0.0),
        Some(0.001),
        Some(0.0),
    )
    .unwrap();
    let q_coast = es
        .query_economy(2000.0, 2001.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert!(q_coast.has_data());
    assert_eq!(q_coast.economy(), None);
    assert!(q_coast.min_economy.is_nan());
    assert!(q_coast.max_economy.is_nan());
    assert_eq!(q_coast.min_economy_time, None);
    assert_eq!(q_coast.max_economy_time, None);

    // Combine coasting bucket with normal fuel bucket
    es.record_economy(
        2001.0,
        2002.0,
        0.03,
        0.003,
        Some(0.001),
        Some(0.0),
        Some(0.001),
        Some(0.0),
    )
    .unwrap();
    let q_both = es
        .query_economy(2000.0, 2002.0, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(q_both.min_economy, 10.0, 1e-9);
    approx(q_both.max_economy, 10.0, 1e-9);
    assert!(q_both.min_economy_time.is_some());
}

#[test]
fn sparse_gaps_and_1s_boundary_splitting() {
    let mut cfg = StoreConfig::default_level("c", "temp", "f");
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 50,
        },
        TierConfig {
            bucket_secs: 3600,
            ring_size: 10,
        },
    ];
    let mut s = OverTimeStore::in_memory(cfg).unwrap();

    // Interval crossing 3 integer second boundaries: [100.5, 103.5], linear 10 -> 40 (slope 10/s)
    s.record_level(100.5, 10.0, Some(0.2)).unwrap();
    s.record_level(103.5, 40.0, Some(0.2)).unwrap();

    // Check whole interval [100, 104): covered = 3.0 s, integral = 3.0 * (10+40)/2 = 75.0
    // Interpolation error bound = 0.5 * |40 - 10| * 3.0 = 45.0
    let q1 = s
        .query_level(100.0, 104.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert_eq!(q1.count, 2);
    approx(q1.covered_secs, 3.0, 1e-9);
    approx(q1.integral, 75.0, 1e-9);
    approx(q1.interpolation_error, 45.0, 1e-9);
    // Exact integral of (10 + 10t)^2 from 0 to 3 = [100t + 100t^2 + 100/3 t^3]_0^3 = 300 + 900 + 900 = 2100
    approx(q1.integral_sq, 2100.0, 1e-9);

    // Record a gap, then a second drive 10 hours later
    s.record_gap();
    let later = 100.0 + 36_000.0;
    s.record_level(later, 50.0, Some(0.2)).unwrap();
    s.record_level(later + 2.0, 50.0, Some(0.2)).unwrap();
    s.flush().unwrap();

    // Only 2 hourly buckets should exist (no gap buckets written)
    assert_eq!(s.tier_meta(1).unwrap().fill_count, 2);
    // Total covered time across 11 hours is only 3.0 + 2.0 = 5.0 s (gap is NOT covered!)
    let q_all = s
        .query_level(0.0, later + 10.0, EdgePolicy::IncludePartial)
        .unwrap();
    approx(q_all.covered_secs, 5.0, 1e-9);
    assert_eq!(q_all.count, 4);
}

#[test]
fn ring_wrap_and_binary_search() {
    let p = temp_store_path("wrap");
    let _g = TempFileGuard(p.clone());

    let mut cfg = StoreConfig::default_increment("c", "d", "f");
    cfg.raw_ring_size = 5;
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 4,
        },
        TierConfig {
            bucket_secs: 10,
            ring_size: 3,
        },
    ];
    cfg.write_buffer_limit = 3; // force frequent early flushes
    cfg.read_cache_1s_buckets = 2;

    let mut s = OverTimeStore::create(&p, cfg).unwrap();
    // Write 35 seconds (wraps raw ring 7x, 1 s ring 8x, 10 s ring wraps too)
    for i in 0..35 {
        let from = 1000.0 + i as f64;
        s.record_increment(from, from + 1.0, 1.0, Some(0.0), Some(0.0))
            .unwrap();
    }
    s.flush().unwrap();

    // Raw ring has only the newest 5 records (times 1031..=1035)
    assert_eq!(s.raw_meta().fill_count, 5);
    let raw = s.query_last_n_raw(10).unwrap();
    assert_eq!(raw.len(), 5);
    approx(raw[0].time, 1031.0, 1e-9);
    approx(raw[4].time, 1035.0, 1e-9);

    // 1 s ring holds newest 4 closed/in-progress slots; 10 s ring holds 3 slots (1010, 1020, 1030)
    assert_eq!(s.tier_meta(0).unwrap().fill_count, 4);
    assert_eq!(s.tier_meta(1).unwrap().fill_count, 3);

    // Reopen from disk and query across the wrapped rings
    let mut s2 = OverTimeStore::open(&p).unwrap();
    // Tier 0 (ring_size 4) holds 1031..1035, so [1030, 1040) straddles 1035 without
    // full 1 s coverage of 1030..1035: ExcludePartial returns [1010, 1030) = 20.0,
    // IncludePartial returns [1010, 1040) = 25.0 (all recorded data in [1030, 1035)).
    let q_excl = s2
        .query_increment(1010.0, 1035.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert!(q_excl.has_data());
    approx(q_excl.sum, 20.0, 1e-9);
    approx(q_excl.covered_secs, 20.0, 1e-9);

    let q_incl = s2
        .query_increment(1010.0, 1035.0, EdgePolicy::IncludePartial)
        .unwrap();
    assert!(q_incl.has_data());
    approx(q_incl.sum, 25.0, 1e-9);
    approx(q_incl.covered_secs, 25.0, 1e-9);
}

#[test]
fn torn_write_detection_and_meta_ab_recovery() {
    let p = temp_store_path("torn");
    let _g = TempFileGuard(p.clone());

    let mut cfg = StoreConfig::default_increment("c", "d", "f");
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 16,
        },
        TierConfig {
            bucket_secs: 10,
            ring_size: 8,
        },
    ];
    let (tier0_off, meta_off, meta_block_bytes);
    {
        let mut s = OverTimeStore::create(&p, cfg).unwrap();
        tier0_off = s.header().tier_ring_offset(0);
        meta_off = s.header().meta_offset;
        meta_block_bytes = s.header().meta_block_bytes as u64;
        for i in 0..5 {
            s.record_increment(
                1000.0 + i as f64,
                1001.0 + i as f64,
                2.0,
                Some(0.0),
                Some(0.0),
            )
            .unwrap();
        }
        s.flush().unwrap();
        // Second flush writes generation 3 into the alternate metadata slot so both A and B are valid.
        s.record_increment(1005.0, 1006.0, 2.0, Some(0.0), Some(0.0))
            .unwrap();
        s.flush().unwrap();
    }

    // 1. Corrupt metadata block B (simulating torn metadata write); open should fall back to block A.
    {
        let mut f = OpenOptions::new().read(true).write(true).open(&p).unwrap();
        f.seek(SeekFrom::Start(meta_off + meta_block_bytes + 4))
            .unwrap();
        f.write_all(&[0xFF, 0xAA, 0x55, 0x00]).unwrap();
    }
    {
        let s = OverTimeStore::open(&p).unwrap();
        assert!(s.tier_meta(0).unwrap().fill_count >= 5);
    }

    // 2. Corrupt payload byte inside tier 0 slot 0 (simulating torn bucket write).
    {
        let mut f = OpenOptions::new().read(true).write(true).open(&p).unwrap();
        f.seek(SeekFrom::Start(tier0_off + 12)).unwrap();
        f.write_all(&[0xDE, 0xAD]).unwrap();
    }
    {
        let mut s = OverTimeStore::open(&p).unwrap();
        let err = s
            .query_increment(1000.0, 1005.0, EdgePolicy::ExcludePartial)
            .unwrap_err();
        assert!(
            err.contains("torn write") || err.contains("checksum"),
            "unexpected error: {err}"
        );
    }
}

#[test]
fn edge_rule_never_splits_and_reports_covered_span() {
    // 1 s ring only holds 5 buckets, 60 s ring holds 10 buckets.
    let mut cfg = StoreConfig::default_increment("c", "d", "f");
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 5,
        },
        TierConfig {
            bucket_secs: 60,
            ring_size: 10,
        },
    ];
    cfg.raw_ring_size = 0;
    let mut s = OverTimeStore::in_memory(cfg).unwrap();

    // Fill 120 seconds: [600, 720). 1 s ring only retains the newest 5 s (715..720).
    for i in 0..120 {
        let from = 600.0 + i as f64;
        s.record_increment(from, from + 1.0, 1.0, Some(0.0), Some(0.0))
            .unwrap();
    }
    s.flush().unwrap();

    // Query [630, 718):
    // - Left edge [630, 660) falls inside 60 s bucket [600, 660), which has NO 1 s data left.
    // - Interior [660, 720) straddles right edge 718, and 1 s data DOES cover [715, 720),
    //   wait: [660, 720) has 1 s data only from 715..720, not from 660!
    // Let's query [630, 720) where right edge is aligned at 720:
    let q_excl = s
        .query_increment(630.0, 720.0, EdgePolicy::ExcludePartial)
        .unwrap();
    // [600, 660) excluded, [660, 720) included -> exact 60.0, covered_start = 660.0, covered_end = 720.0
    approx(q_excl.sum, 60.0, 1e-9);
    assert_eq!(q_excl.span.covered_start, Some(660.0));
    assert_eq!(q_excl.span.covered_end, Some(720.0));

    let q_incl = s
        .query_increment(630.0, 720.0, EdgePolicy::IncludePartial)
        .unwrap();
    // Whole [600, 660) + [660, 720) included (never split proportionally to 90!) -> 120.0
    approx(q_incl.sum, 120.0, 1e-9);
    assert_eq!(q_incl.span.covered_start, Some(600.0));
    assert_eq!(q_incl.span.covered_end, Some(720.0));
}

#[test]
fn pointer_sets_and_resets_never_wipe_store_data() {
    let mut cfg = StoreConfig::default_increment("c", "dist", "f");
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 100,
        },
        TierConfig {
            bucket_secs: 60,
            ring_size: 10,
        },
    ];
    let mut store = OverTimeStore::in_memory(cfg).unwrap();
    for i in 0..30 {
        store
            .record_increment(
                1000.0 + i as f64,
                1001.0 + i as f64,
                2.0,
                Some(0.0),
                Some(0.0),
            )
            .unwrap();
    }

    let mut ptrs = PointerTable::new();
    ptrs.set("trip", PointerSet::from_start(1000.0));
    ptrs.set("month", PointerSet::from_start(1000.0));
    ptrs.set("last_year", PointerSet::fixed_span(1000.0, 1010.0));

    // Reset only trip at t = 1020
    assert!(ptrs.reset_one("trip", 1020.0));
    let (ts, te) = ptrs.get("trip").unwrap().effective_bounds(1030.0);
    let q_trip = store
        .query_increment(ts, te, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(q_trip.sum, 20.0, 1e-9);

    // Month still sees all 30 s = 60.0
    let (ms, me) = ptrs.get("month").unwrap().effective_bounds(1030.0);
    let q_month = store
        .query_increment(ms, me, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(q_month.sum, 60.0, 1e-9);

    // Car reset moves all pointers, but historical non-anchored query still reads the store
    ptrs.reset_all(1030.0);
    assert_eq!(ptrs.get("month").unwrap().start_time, 1030.0);
    let q_hist = store
        .query_increment(1000.0, 1010.0, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(q_hist.sum, 20.0, 1e-9);
}

#[test]
fn write_buffer_scheduled_flush_and_read_cache() {
    let p = temp_store_path("flush_cache");
    let _g = TempFileGuard(p.clone());

    let mut cfg = StoreConfig::default_increment("c", "d", "f");
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: 50,
        },
        TierConfig {
            bucket_secs: 60,
            ring_size: 10,
        },
    ];
    cfg.flush_interval_secs = 10.0;
    cfg.write_buffer_limit = 500;
    cfg.read_cache_1s_buckets = 5;

    let mut s = OverTimeStore::create(&p, cfg).unwrap();
    // Record 5 seconds (under 10 s flush interval) -> buffered, not yet flushed
    for i in 0..5 {
        s.record_increment(
            1000.0 + i as f64,
            1001.0 + i as f64,
            1.0,
            Some(0.0),
            Some(0.0),
        )
        .unwrap();
    }
    assert!(s.buffered_count() > 0);
    assert_eq!(s.raw_meta().fill_count, 0);

    // Record up to t = 1012 (> 10 s after first record) -> triggers scheduled flush!
    for i in 5..12 {
        s.record_increment(
            1000.0 + i as f64,
            1001.0 + i as f64,
            1.0,
            Some(0.0),
            Some(0.0),
        )
        .unwrap();
    }
    assert!(s.raw_meta().fill_count > 0);
    // Read cache stays bounded at 5 buckets
    assert_eq!(s.read_cache_len(), 5);
}

fn edge_config(mut cfg: StoreConfig, raw: u32, seconds: u32) -> StoreConfig {
    cfg.raw_ring_size = raw;
    cfg.tiers = vec![
        TierConfig {
            bucket_secs: 1,
            ring_size: seconds,
        },
        TierConfig {
            bucket_secs: 10,
            ring_size: 100,
        },
    ];
    cfg
}

#[test]
fn raw_increment_edges_survive_overwritten_second_buckets() {
    let p = temp_store_path("raw-increment-edges");
    let _g = TempFileGuard(p.clone());
    let cfg = edge_config(StoreConfig::default_increment("c", "d", "f"), 100, 1);
    let mut s = OverTimeStore::create(&p, cfg).unwrap();
    // Two-second intervals: [100.25, 102.25), [102.25, 104.25), ...
    for i in 0..8 {
        let from = 100.25 + 2.0 * i as f64;
        s.record_increment(from, from + 2.0, 4.0, Some(0.0), Some(0.0))
            .unwrap();
    }
    s.flush().unwrap();
    let mut s = OverTimeStore::open(&p).unwrap();

    // Left edge contains [102.25, 104.25), [104.25, 106.25),
    // [106.25, 108.25), [108.25, 110.0): 3 * 2 + 1.75 = 7.75 s.
    // Right edge contains [110.0, 114.25): 4.25 s.
    let q = s
        .query_increment(102.0, 114.5, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(q.covered_secs, 12.0, 1e-9);
    approx(q.sum, 24.0, 1e-9);
    assert_eq!(q.span.covered_start, Some(102.25));
    assert_eq!(q.span.covered_end, Some(114.25));
    approx(q.resolution_error, 0.0, 1e-9);

    // The interval [100.25, 102.25) straddles the requested start.
    let incl = s
        .query_increment(101.0, 114.5, EdgePolicy::IncludePartial)
        .unwrap();
    // Include [100.25, 102.25), everything through [112.25, 114.25),
    // and [114.25, 116.25), which straddles the requested end.
    approx(incl.covered_secs, 16.0, 1e-9);
    approx(incl.sum, 32.0, 1e-9);
    assert_eq!(incl.span.covered_start, Some(100.25));
    assert_eq!(incl.span.covered_end, Some(116.25));
}

#[test]
fn raw_increment_edges_preserve_implicit_and_recorded_gaps() {
    let cfg = edge_config(StoreConfig::default_increment("c", "d", "f"), 100, 20);
    let mut s = OverTimeStore::in_memory(cfg).unwrap();
    s.record_increment(100.25, 101.75, 3.0, None, None).unwrap();
    s.flush().unwrap();
    s.record_increment(103.5, 104.75, 5.0, None, None).unwrap();
    s.record_gap();
    s.record_increment(106.25, 107.5, 2.5, Some(0.0), Some(0.0))
        .unwrap();

    let raw = s.query_raw(0.0, 200.0).unwrap();
    assert!(raw.iter().all(|r| r.has_gap_before()));

    let q = s
        .query_increment(100.0, 108.0, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(q.sum, 10.5, 1e-9);
    approx(q.covered_secs, 4.0, 1e-9);
    assert_eq!(q.span.covered_start, Some(100.25));
    assert_eq!(q.span.covered_end, Some(107.5));
    assert!(q.resolution_error.is_nan());

    let middle = s
        .query_increment(102.0, 105.0, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(middle.sum, 5.0, 1e-9);
    approx(middle.covered_secs, 1.25, 1e-9);

    let gap = s
        .query_increment(105.0, 106.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert!(!gap.has_data());
}

#[test]
fn raw_level_edges_interpolate_only_between_connected_readings() {
    let cfg = edge_config(StoreConfig::default_level("c", "temp", "f"), 100, 1);
    let mut s = OverTimeStore::in_memory(cfg).unwrap();
    s.record_level(100.25, 0.0, Some(0.0)).unwrap();
    s.record_level(101.25, 4.0, Some(0.0)).unwrap();
    s.record_level(103.75, 14.0, Some(0.0)).unwrap();
    s.record_gap();
    s.record_level(106.25, 20.0, Some(0.0)).unwrap();
    s.record_level(107.25, 20.0, Some(0.0)).unwrap();
    s.record_level(111.25, 20.0, Some(0.0)).unwrap();
    s.flush().unwrap();

    let q = s
        .query_level(101.0, 107.5, EdgePolicy::ExcludePartial)
        .unwrap();
    // [101.25, 103.75): linear from 4 to 14, integral 22.5.
    // [106.25, 107.25): 20.
    approx(q.covered_secs, 3.5, 1e-9);
    approx(q.integral, 42.5, 1e-9);
    assert_eq!(q.count, 4);
    assert_eq!(q.span.covered_start, Some(101.25));
    assert_eq!(q.span.covered_end, Some(107.25));

    // The internal boundary at 110 divides the last interval into
    // [107.25, 110.0) and the next query's part.
    let across = s
        .query_level(106.0, 111.5, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(across.covered_secs, 5.0, 1e-9);
    approx(across.integral, 100.0, 1e-9);
    assert_eq!(across.count, 3);
}

#[test]
fn raw_economy_edges_use_paired_records() {
    let cfg = edge_config(StoreConfig::default_economy("c", "fuel", "f"), 100, 1);
    let mut s = OverTimeStore::in_memory(cfg).unwrap();
    for i in 0..24 {
        let from = 100.0 + 0.5 * i as f64;
        s.record_economy(
            from,
            from + 0.5,
            5.0,
            1.0,
            Some(0.0),
            Some(0.0),
            Some(0.0),
            Some(0.0),
        )
        .unwrap();
    }
    let q = s
        .query_economy(100.25, 111.25, EdgePolicy::ExcludePartial)
        .unwrap();
    // Intervals start at half seconds: [100.5, 111.0).
    approx(q.covered_secs, 10.5, 1e-9);
    approx(q.dist_sum, 105.0, 1e-9);
    approx(q.fuel_sum, 21.0, 1e-9);
    assert_eq!(q.count, 21);
    approx(q.fuel_resolution_error, 0.0, 1e-9);
}

#[test]
fn window_edges_fall_back_from_raw_to_finer_tiers_then_policy() {
    let cfg = edge_config(StoreConfig::default_increment("c", "d", "f"), 3, 15);
    let mut s = OverTimeStore::in_memory(cfg).unwrap();
    // Half-second readings distinguish raw readings from 1 s buckets.
    for i in 0..60 {
        let from = 100.0 + 0.5 * i as f64;
        s.record_increment(from, from + 0.5, 1.0, Some(0.0), Some(0.0))
            .unwrap();
    }
    s.flush().unwrap();

    // 1 s buckets cover [115, 130); raw records end at 129, 129.5, 130.
    let fine = s
        .query_increment(115.5, 120.0, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(fine.sum, 8.0, 1e-9); // [116, 120)
    assert_eq!(fine.span.covered_start, Some(116.0));

    let raw = s
        .query_increment(129.0, 130.0, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(raw.sum, 2.0, 1e-9);

    let raw = s
        .query_increment(129.25, 130.0, EdgePolicy::ExcludePartial)
        .unwrap();
    approx(raw.sum, 1.0, 1e-9);
    assert_eq!(raw.span.covered_start, Some(129.5));

    let old_excl = s
        .query_increment(101.5, 110.0, EdgePolicy::ExcludePartial)
        .unwrap();
    assert!(!old_excl.has_data());
    let old_incl = s
        .query_increment(101.5, 110.0, EdgePolicy::IncludePartial)
        .unwrap();
    approx(old_incl.sum, 20.0, 1e-9);
    assert_eq!(old_incl.span.covered_start, Some(100.0));
}
