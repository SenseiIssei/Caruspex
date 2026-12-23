//! Two saved drives next to each other: reads both files and hands the page
//! the values they share. Works on files only and never reaches the car.

use std::path::Path;

use caruspex_analysis::trip_compare::{Axis, Difference, Drive, compare};
use caruspex_data::pids::{PidValueSpec, find_pid};
use caruspex_i18n::l;
use caruspex_record::read_drive;
use serde_json::{Value, json};

/// Counters and levels that are different on every drive: time since the
/// start, kilometres, warm-ups, minutes with the lamp on, fuel level,
/// odometer.
const RUNS_ON: [i32; 9] = [0x1F, 0x21, 0x2F, 0x30, 0x31, 0x4D, 0x4E, 0x7F, 0xA6];

/// The value behind a live key, if a mean over a drive makes sense for it.
fn comparable(key: i32) -> Option<&'static PidValueSpec> {
    let pid = key & 0xFF;
    if !(0..0x1_0000).contains(&key) || RUNS_ON.contains(&pid) {
        return None;
    }
    let value = find_pid(pid)?.values.iter().find(|v| v.key == key)?;
    value.text.is_none().then_some(value)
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
    let file = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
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
}
