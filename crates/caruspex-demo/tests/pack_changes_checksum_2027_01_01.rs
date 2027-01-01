//! Temporary checksum check for the #642 example pack changes.
//! PACK_CHECK_DIR names the directory with the pack files to run.
use caruspex_demo::VehiclePack;
use caruspex_demo::pack::PackRuntime;
use std::sync::Arc;

fn mix(h: &mut u64, v: f64) {
    let bits = if v.is_nan() { 0x7ff8_0000_0000_0001 } else { v.to_bits() };
    *h ^= bits;
    *h = h.wrapping_mul(0x100000001b3);
}

fn load(path: &str, variant: Option<&str>, id: Option<&str>) -> VehiclePack {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut pack = VehiclePack::from_json(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
    if let Some(v) = variant {
        pack = pack.with_variant(v).unwrap_or_else(|e| panic!("variant {v}: {e}"));
    }
    if let Some(id) = id {
        pack.id = id.to_string();
    }
    pack
}

fn run(label: &str, pack: VehiclePack, seconds: f64, watch: &[&str]) {
    let step = pack.step_s;
    let pack = Arc::new(pack);
    let mut rt = PackRuntime::new(Arc::clone(&pack), 42, 0.0);
    let steps = (seconds / step).round() as i64;
    rt.advance_time(0.0);
    let mut hw = 0xcbf29ce484222325u64;
    let mut series: Vec<Vec<u64>> = vec![Vec::new(); watch.len()];
    for k in 0..=steps {
        let t = k as f64 * step;
        if k > 0 {
            rt.advance_time(t);
        }
        for (i, w) in watch.iter().enumerate() {
            let v = rt.signal(w, t);
            if !v.is_finite() && k == 0 {
                println!("  {label}: {w} not finite at t=0");
            }
            mix(&mut hw, v);
            series[i].push(if v.is_nan() { 0x7ff8_0000_0000_0001 } else { v.to_bits() });
        }
    }
    let dir = std::env::var("PACK_SERIES_DIR").unwrap_or_else(|_| std::env::temp_dir().display().to_string());
    let safe: String = label.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    let mut out = String::new();
    for (i, w) in watch.iter().enumerate() {
        out.push_str(w);
        for b in &series[i] {
            out.push_str(&format!(" {b:016x}"));
        }
        out.push('\n');
    }
    std::fs::write(format!("{dir}/{safe}.after.series"), out).expect("write series");
    println!("CHECKSUM {label} watch {hw:016x}");
}

#[test]
fn pack_changes_checksum() {
    let dir = std::env::var("PACK_CHECK_DIR").expect("PACK_CHECK_DIR");
    let rd_watch = [
        "tmp_shared_mode", "tmp_shared_phase", "tmp_trip_round_idx", "tmp_trip_seg", "speed", "tmp_drive_accel", "tmp_drive_distance_km", "gear", "rpm",
        "load", "map", "ambient", "coolant", "oil", "cat_temp", "iat", "maf", "stft", "ltft",
        "fuel_rate", "tmp_tank_litres_used", "tmp_tank_tank_l", "fuel_level", "battery", "run_time", "tmp_gear_engaged_ratio",
        "tmp_gear_since_shift", "tmp_thermal_coolant_state", "tmp_thermal_iat_state",
    ];
    // Watch entries may be "new=old"; the new name is read.
    let tank_watch = [
        "tmp_shared_phase", "tmp_tank_litres", "speed", "tmp_trip_drive_km", "tmp_trip_u_class_eff", "tmp_fill_fill_kind", "fuel_raw", "tmp_noise_sender_pct", "tmp_fuel_fuel_rate", "tmp_trip_n_legs", "tmp_trip_legs_left",
    ];
    let rd = format!("{dir}/random-drive-car.json");
    if std::path::Path::new(&rd).exists() {
        run("random-drive-car", load(&rd, None, None), 21600.0, &rd_watch);
    }
    let tv = format!("{dir}/tank-sim-random-van.json");
    if std::path::Path::new(&tv).exists() {
        run("tank-sim-random-van", load(&tv, None, None), 172800.0, &tank_watch);
        run("tank-sim-random-van low_noise variant", load(&tv, Some("low_noise"), None), 172800.0, &tank_watch);
        run("tank-sim-random-van low_noise variant as builtin id", load(&tv, Some("low_noise"), Some("tank-sim-random-van-low-noise")), 172800.0, &tank_watch);
    }
    let ln = format!("{dir}/tank-sim-random-van-low-noise.json");
    if std::path::Path::new(&ln).exists() {
        run("tank-sim-random-van-low-noise file", load(&ln, None, None), 172800.0, &tank_watch);
    }
}
