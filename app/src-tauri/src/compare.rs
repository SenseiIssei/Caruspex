//! Saved drives: one over time, or two next to each other. Reads the files
//! and hands the page a few points per value. Works on files only and never
//! reaches the car.

use std::collections::BTreeSet;
use std::path::Path;

use caruspex_analysis::drive_trace::DriveTraces;
use caruspex_analysis::trip_compare::{Axis, Difference, Drive, compare};
use caruspex_data::pids::{PidValueSpec, find_pid};
use caruspex_i18n::l;
use caruspex_record::read_drive;
use serde_json::{Value, json};

/// Counters and levels that are different on every drive: time since the
/// start, kilometres, warm-ups, minutes with the lamp on, fuel level,
/// odometer.
const RUNS_ON: [i32; 9] = [0x1F, 0x21, 0x2F, 0x30, 0x31, 0x4D, 0x4E, 0x7F, 0xA6];

/// The value behind a live key, if it is a number.
fn measured(key: i32) -> Option<&'static PidValueSpec> {
    if !(0..0x1_0000).contains(&key) {
        return None;
    }
    let value = find_pid(key & 0xFF)?.values.iter().find(|v| v.key == key)?;
    value.text.is_none().then_some(value)
}

/// The same, if a mean over a drive makes sense for it.
fn comparable(key: i32) -> Option<&'static PidValueSpec> {
    measured(key).filter(|_| !RUNS_ON.contains(&(key & 0xFF)))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn axis_of(name: &str) -> Axis {
    match name {
        "speed" => Axis::RoadSpeed,
        "load" => Axis::Load,
        _ => Axis::EngineSpeed,
    }
}

fn load(path: &str, axis: Axis) -> Result<(Drive, Value), String> {
    let path = Path::new(path);
    let mut drive = Drive::new(axis);
    let mut times: Option<(f64, f64)> = None;
    read_drive(path, |frame| {
        drive.add(&frame.values);
        times = Some((times.map_or(frame.t, |(from, _)| from), frame.t));
    })?;
    let file = file_name(path);
    if drive.rounds == 0 {
        let text = l(
            "Darin stehen keine Live-Werte, die sich so ausrichten lassen.",
            "It holds no live values that can be lined up this way.",
        );
        return Err(format!("{file}: {text}"));
    }
    let (from, to) = times.unwrap_or_default();
    let info = json!({ "file": file, "seconds": (to - from).max(0.0), "rounds": drive.rounds });
    Ok((drive, info))
}

fn row(d: &Difference) -> Option<Value> {
    let spec = comparable(d.key)?;
    let points: Vec<Value> = d
        .points
        .iter()
        .map(|p| json!({ "at": p.at, "a": p.a, "b": p.b }))
        .collect();
    Some(json!({
        "key": d.key,
        "name": spec.name,
        "unit": spec.unit,
        "a": d.a,
        "b": d.b,
        "clear": d.clear,
        "leastSpan": (spec.display_max - spec.display_min).abs() / 20.0,
        "points": points,
    }))
}

pub fn compare_json(a: &str, b: &str, axis: &str) -> Result<Value, String> {
    let axis = axis_of(axis);
    let (drive_a, info_a) = load(a, axis)?;
    let (drive_b, info_b) = load(b, axis)?;
    let found = compare(&drive_a, &drive_b, |key| {
        // One hundredth of the scale of the gauge.
        comparable(key).map_or(0.0, |v| (v.display_max - v.display_min).abs() / 100.0)
    });
    let values: Vec<Value> = found.iter().filter_map(row).collect();
    Ok(json!({ "a": info_a, "b": info_b, "values": values }))
}

/// One drive over time, `from` and `to` in seconds since its start. Values
/// of the user's own packs have no name behind their number and are only
/// counted.
pub fn view_json(path: &str, from: Option<f64>, to: Option<f64>) -> Result<Value, String> {
    let path = Path::new(path);
    let from = from.filter(|v| v.is_finite()).unwrap_or(0.0).max(0.0);
    let to = to.filter(|v| v.is_finite()).unwrap_or(f64::INFINITY);
    let mut drive = DriveTraces::new(from, to);
    let mut unnamed = BTreeSet::new();
    read_drive(path, |frame| {
        let mut numbers = Vec::with_capacity(frame.values.len());
        for (&key, &value) in &frame.values {
            if key >= 0x1_0000 {
                unnamed.insert(key);
            } else if measured(key).is_some() {
                numbers.push((key, value));
            }
        }
        drive.add(frame.t, numbers);
    })?;
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    let values: Vec<Value> = drive
        .traces
        .iter()
        .filter_map(|(&key, trace)| {
            let spec = measured(key)?;
            let points = trace.points();
            Some(json!({
                "key": key,
                "name": spec.name,
                "unit": spec.unit,
                "displayMin": spec.display_min,
                "displayMax": spec.display_max,
                "low": trace.low.1,
                "lowAt": round(trace.low.0),
                "mean": trace.mean(),
                "high": trace.high.1,
                "highAt": round(trace.high.0),
                "times": points.iter().map(|p| round(p.0)).collect::<Vec<_>>(),
                "values": points.iter().map(|p| round(p.1)).collect::<Vec<_>>(),
            }))
        })
        .collect();
    let seconds = drive.seconds();
    Ok(json!({
        "file": file_name(path),
        "seconds": seconds,
        "rounds": drive.rounds,
        "from": from.min(seconds),
        "to": to.min(seconds),
        "unnamed": unnamed.len(),
        "values": values,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    // A drive as the recorder writes it: engine speed, coolant and the
    // long-term trim, which unmetered air raises most at idle.
    fn recording(name: &str, unmetered: f64) -> std::path::PathBuf {
        let mut text = String::from(
            "{\"format\":\"caruspex-recording\",\"version\":1,\"protocolId\":\"6\"}\n",
        );
        for i in 0..400 {
            let t = f64::from(i);
            let rpm = 800 + i * 37 % 3000;
            let trim = 1.5 + unmetered * 800.0 / f64::from(rpm) + f64::from(i % 3) - 1.0;
            let raw = (trim * 1.28 + 128.0).round() as u8;
            let coolant = 130 + i % 3;
            let _ = write!(
                text,
                "{{\"t\":{t:.1},\"dir\":\"tx\",\"data\":\"010C05071F\\r\"}}\n\
                 {{\"t\":{:.1},\"dir\":\"rx\",\"data\":\"410C{:04X}05{coolant:02X}07{raw:02X}1F{i:04X}\\r\\r>\"}}\n",
                t + 0.1,
                rpm * 4
            );
        }
        let path = std::env::temp_dir().join(format!("caruspex-{}-{name}", std::process::id()));
        std::fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn unmetered_air_between_two_recordings_is_what_comes_out() {
        let a = recording("compare-a.jsonl", 0.0);
        let b = recording("compare-b.jsonl", 14.0);
        let names = (a.to_str().unwrap(), b.to_str().unwrap());
        let got = compare_json(names.0, names.1, "rpm");
        let same = compare_json(names.0, names.0, "rpm");
        let load = compare_json(names.0, names.1, "load");
        let _ = (std::fs::remove_file(&a), std::fs::remove_file(&b));

        let got = got.unwrap();
        assert_eq!(got["a"]["rounds"], 400);
        let values = got["values"].as_array().unwrap();
        // The seconds since the start are not among them.
        let keys: Vec<i64> = values.iter().map(|v| v["key"].as_i64().unwrap()).collect();
        assert_eq!(keys, [0x07, 0x05], "{values:?}");
        assert_eq!(values[0]["clear"], true);
        assert_eq!(values[1]["clear"], false);
        let gap = |p: &Value| p["b"].as_f64().unwrap() - p["a"].as_f64().unwrap();
        let points = values[0]["points"].as_array().unwrap();
        assert!(gap(&points[0]) > 2.0 * gap(points.last().unwrap()));

        let same = same.unwrap();
        assert!(
            same["values"]
                .as_array()
                .unwrap()
                .iter()
                .all(|v| v["clear"] == false)
        );
        // No load in the files: said so, with the name of the file.
        assert!(load.unwrap_err().contains("compare-a.jsonl"));
    }

    #[test]
    fn one_drive_is_shown_over_time_and_in_parts() {
        let path = recording("view", 0.0);
        let file = path.to_str().unwrap();
        let all = view_json(file, None, None).unwrap();
        let values = all["values"].as_array().unwrap();
        let of = |key: i32| values.iter().find(|v| v["key"] == key).unwrap();
        let rpm = of(0x0C);
        assert!(all["seconds"].as_f64().unwrap() > 390.0);
        assert_eq!(all["unnamed"], 0);
        assert_eq!(
            rpm["times"].as_array().unwrap().len(),
            rpm["values"].as_array().unwrap().len()
        );
        assert!(rpm["high"].as_f64().unwrap() > 3000.0);
        // The time since the start is no use in a comparison, but it is here.
        assert!(of(0x1F)["high"].as_f64().unwrap() > 390.0);

        let part = view_json(file, Some(100.0), Some(120.0)).unwrap();
        assert_eq!(part["seconds"], all["seconds"]);
        for value in part["values"].as_array().unwrap() {
            for t in value["times"].as_array().unwrap() {
                assert!((100.0..=120.0).contains(&t.as_f64().unwrap()));
            }
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_file_without_live_values_has_nothing_to_draw() {
        let path = std::env::temp_dir().join(format!("caruspex-{}-none.csv", std::process::id()));
        std::fs::write(&path, "Sekunden;PID;Messwert;Wert;Einheit\n").unwrap();
        let empty = view_json(path.to_str().unwrap(), None, None).unwrap();
        assert_eq!(empty["values"], json!([]));
        assert_eq!(empty["seconds"], 0.0);
        std::fs::remove_file(&path).unwrap();
    }
}
