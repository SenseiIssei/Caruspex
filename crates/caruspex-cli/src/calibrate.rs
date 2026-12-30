//! Offline calibration solver CLI subcommand.
//!
//! Runs the pure-Rust solver (`caruspex_analysis::curve_fit::fit`) directly on
//! exported calibration JSON or JSONL files without the app or simulator.
//! Reports the fitted `INTERP` lookup table, quality/reliability score, and
//! can render SVG charts and progressive HTML+SVG convergence animations with
//! an optional reference (true) curve overlay.

use std::fs;
use std::path::Path;

use caruspex_analysis::curve_fit::fit::{
    AnchorObs, ChartOptions, DrivingObs, FitInput, FitMethod, FitResult, Monotonic, StepObs,
    render_convergence_html, render_svg_chart, solve_curve, solve_curve_progressive,
};
use caruspex_analysis::curve_fit::observe::TrustedRange;
use caruspex_analysis::curve_fit::solver::Point;
use serde_json::{Value, json};

use crate::out::{say, say_err};

const HELP: &str = r#"Usage: caruspex_cli calibrate <export.json|export.jsonl> [options]

Options:
  --json                  Output fitted table and diagnostics as JSON
  --method <name>         auto | reference_line | reference_points | measured_steps | integrated_rate | mixed
  --trusted-min <value>   Override trusted range lower bound (e.g. 0)
  --trusted-max <value>   Override trusted range upper bound (e.g. 95 or 100)
  --chart <file.svg>      Write SVG curve and deviation chart
  --animate <file.html>   Write interactive HTML+SVG progressive convergence animation
  --reference <file.json> Reference true curve ([[x,y], ...] or {"table": [[x,y], ...]})
  --reference-all-frames  Show reference curve on every animation frame (default: final only)
  --help                  Show this message
"#;

#[derive(Default)]
struct CalArgs {
    input: String,
    as_json: bool,
    method: Option<FitMethod>,
    trusted_min: Option<f64>,
    trusted_max: Option<f64>,
    chart_out: Option<String>,
    animate_out: Option<String>,
    reference_path: Option<String>,
    reference_all_frames: bool,
    help: bool,
}

fn parse_args(args: &[String]) -> Result<CalArgs, String> {
    let mut out = CalArgs::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                out.help = true;
                return Ok(out);
            }
            "--json" => out.as_json = true,
            "--reference-all-frames" => out.reference_all_frames = true,
            "--method" => {
                i += 1;
                let v = args.get(i).ok_or("--method needs a value")?;
                out.method = Some(
                    FitMethod::parse(v)
                        .ok_or_else(|| format!("Unknown calibration method: {v}"))?,
                );
            }
            "--trusted-min" => {
                i += 1;
                let v = args.get(i).ok_or("--trusted-min needs a number")?;
                out.trusted_min = Some(
                    v.parse::<f64>()
                        .map_err(|_| format!("Invalid --trusted-min number: {v}"))?,
                );
            }
            "--trusted-max" => {
                i += 1;
                let v = args.get(i).ok_or("--trusted-max needs a number")?;
                out.trusted_max = Some(
                    v.parse::<f64>()
                        .map_err(|_| format!("Invalid --trusted-max number: {v}"))?,
                );
            }
            "--chart" => {
                i += 1;
                let v = args.get(i).ok_or("--chart needs a file path")?;
                out.chart_out = Some(v.clone());
            }
            "--animate" => {
                i += 1;
                let v = args.get(i).ok_or("--animate needs a file path")?;
                out.animate_out = Some(v.clone());
            }
            "--reference" => {
                i += 1;
                let v = args.get(i).ok_or("--reference needs a file path")?;
                out.reference_path = Some(v.clone());
            }
            flag if flag.starts_with('-') => {
                return Err(format!("Unknown calibrate option: {flag}"));
            }
            pos => {
                if out.input.is_empty() {
                    out.input = pos.to_string();
                } else {
                    return Err(format!("Unexpected extra argument: {pos}"));
                }
            }
        }
        i += 1;
    }
    if out.input.is_empty() {
        return Err("calibrate needs an exported JSON or JSONL file path.".to_string());
    }
    Ok(out)
}

pub(crate) fn command(args: &[String]) -> i32 {
    let parsed = match parse_args(args) {
        Ok(p) => p,
        Err(e) => {
            say_err(&format!("{e}\n\n{HELP}"));
            return 1;
        }
    };
    if parsed.help {
        say(HELP);
        return 0;
    }
    match run(&parsed) {
        Ok(code) => code,
        Err(e) => {
            say_err(&format!("{e}\n"));
            1
        }
    }
}

fn run(args: &CalArgs) -> Result<i32, String> {
    let text =
        fs::read_to_string(&args.input).map_err(|e| format!("Cannot read {}: {e}", args.input))?;
    let (title, mut input) = parse_export(&text)?;

    if let Some(m) = args.method {
        input.method = m;
    }
    if args.trusted_min.is_some() || args.trusted_max.is_some() {
        let base = input.trusted_range.unwrap_or(TrustedRange {
            min: 0.0,
            max: 100.0,
        });
        input.trusted_range = Some(TrustedRange {
            min: args.trusted_min.unwrap_or(base.min),
            max: args.trusted_max.unwrap_or(base.max),
        });
    }

    let reference_curve = match &args.reference_path {
        Some(p) => Some(load_reference_curve(Path::new(p))?),
        None => None,
    };

    let result = solve_curve(&input)?;

    if let Some(chart_path) = &args.chart_out {
        let opts = ChartOptions {
            title: title.clone(),
            reference_curve: reference_curve.clone(),
            reference_only_on_final: false,
            ..Default::default()
        };
        let svg = render_svg_chart(&result, &opts);
        fs::write(chart_path, svg).map_err(|e| format!("Cannot write chart {chart_path}: {e}"))?;
    }

    if let Some(anim_path) = &args.animate_out {
        let frames = solve_curve_progressive(&input)?;
        let opts = ChartOptions {
            title: title.clone(),
            reference_curve: reference_curve.clone(),
            reference_only_on_final: !args.reference_all_frames,
            ..Default::default()
        };
        let html = render_convergence_html(&frames, &opts);
        fs::write(anim_path, html)
            .map_err(|e| format!("Cannot write animation {anim_path}: {e}"))?;
    }

    if args.as_json {
        say(&format!("{}\n", result_to_json(&title, &result)));
    } else {
        say(&format_human(&title, &result));
    }
    Ok(0)
}

/// Parse PR 1's exported JSON or JSONL into a `FitInput`.
pub(crate) fn parse_export(text: &str) -> Result<(String, FitInput), String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("Export file is empty.".to_string());
    }
    let mut curve_val: Option<Value> = None;
    let mut obs_vals: Vec<Value> = Vec::new();

    if let Ok(root) = serde_json::from_str::<Value>(trimmed)
        && let Some(obj) = root.as_object()
    {
        if let Some(c) = obj.get("curve") {
            curve_val = Some(c.clone());
        }
        if let Some(arr) = obj.get("observations").and_then(Value::as_array) {
            obs_vals = arr.clone();
        } else if obj.contains_key("type") {
            obs_vals.push(root);
        }
    } else {
        // JSONL: each non-empty line is either {"curve": ...} or an observation object.
        for (idx, line) in trimmed.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let val: Value = serde_json::from_str(line)
                .map_err(|e| format!("Invalid JSON on line {}: {e}", idx + 1))?;
            if let Some(c) = val.get("curve") {
                curve_val = Some(c.clone());
            } else {
                obs_vals.push(val);
            }
        }
    }

    let mut input = FitInput::default();
    let mut title = "Calibration curve".to_string();

    if let Some(c) = curve_val {
        if let Some(name) = c.get("name").and_then(Value::as_str)
            && !name.is_empty()
        {
            title = name.to_string();
        }
        let x_unit = c
            .get("x")
            .and_then(|x| x.get("unit"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let out_unit = c.get("outputUnit").and_then(Value::as_str).unwrap_or("");
        input.same_unit = x_unit.is_empty() || out_unit.is_empty() || x_unit == out_unit;
        input.output_is_percent =
            out_unit.trim() == "%" || (out_unit.is_empty() && input.same_unit);
        input.rate_direction = c
            .get("rate")
            .and_then(|r| r.get("direction"))
            .and_then(Value::as_i64)
            .map(|d| if d > 0 { 1 } else { -1 })
            .unwrap_or(-1);
        input.sensor_limits = if x_unit == "%" || (x_unit.is_empty() && input.same_unit) {
            Some((0.0, 100.0))
        } else {
            None
        };
        if let Some(tr) = c.get("trustedRange") {
            if let Some(arr) = tr.as_array()
                && arr.len() == 2
                && let (Some(min), Some(max)) = (arr[0].as_f64(), arr[1].as_f64())
            {
                input.trusted_range = Some(TrustedRange { min, max });
            } else if let (Some(min), Some(max)) = (
                tr.get("min").and_then(Value::as_f64),
                tr.get("max").and_then(Value::as_f64),
            ) {
                input.trusted_range = Some(TrustedRange { min, max });
            }
        } else if !input.same_unit {
            input.trusted_range = None;
        }
        if let Some(cap) = c.get("capacity") {
            input.capacity = cap.get("value").and_then(Value::as_f64);
            input.capacity_fixed = cap.get("fixed").and_then(Value::as_bool).unwrap_or(false);
        }
        input.monotonic = match c.get("monotonic").and_then(Value::as_str) {
            Some("decreasing") => Monotonic::Decreasing,
            Some("none") => Monotonic::None,
            _ => Monotonic::Increasing,
        };
    }

    for obs in obs_vals {
        if obs
            .get("excluded")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        let kind = obs.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "anchor" => {
                if let (Some(x), Some(y_obs)) = (
                    obs.get("x").and_then(Value::as_f64),
                    obs.get("yObs").and_then(Value::as_f64),
                ) {
                    let sigma = obs.get("sigma").and_then(Value::as_f64).unwrap_or(0.5);
                    input.anchors.push(AnchorObs { x, y_obs, sigma });
                }
            }
            "step" => {
                if let (Some(x_start), Some(x_end), Some(delta_obs)) = (
                    obs.get("xStart").and_then(Value::as_f64),
                    obs.get("xEnd").and_then(Value::as_f64),
                    obs.get("deltaObs").and_then(Value::as_f64),
                ) {
                    let sigma = obs.get("sigma").and_then(Value::as_f64).unwrap_or(0.5);
                    input.steps.push(StepObs {
                        x_start,
                        x_end,
                        delta_obs,
                        sigma,
                    });
                }
            }
            "driving_snippet" => {
                let id = obs
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let starts_after_jump = obs
                    .get("startsAfterJump")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let gap = obs.get("gap").and_then(Value::as_f64).unwrap_or(0.0);
                let mut points = Vec::new();
                if let Some(arr) = obs.get("points").and_then(Value::as_array) {
                    for pt in arr {
                        if let (Some(l), Some(f)) = (
                            pt.get("x").and_then(Value::as_f64),
                            pt.get("integral").and_then(Value::as_f64),
                        ) {
                            let sd = pt
                                .get("sdX")
                                .and_then(Value::as_f64)
                                .unwrap_or(0.5)
                                .max(0.5);
                            points.push(Point { l, f, sd });
                        }
                    }
                }
                if !points.is_empty() {
                    input.drives.push(DrivingObs {
                        id,
                        starts_after_jump,
                        gap,
                        points,
                    });
                }
            }
            _ => {}
        }
    }

    Ok((title, input))
}

fn load_reference_curve(path: &Path) -> Result<Vec<(f64, f64)>, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("Cannot read reference curve {}: {e}", path.display()))?;
    let val: Value =
        serde_json::from_str(&text).map_err(|e| format!("Invalid reference curve JSON: {e}"))?;
    let arr = val
        .as_array()
        .or_else(|| val.get("table").and_then(Value::as_array))
        .ok_or(r#"Reference curve JSON must be [[x, y], ...] or {"table": [[x, y], ...]}."#)?;
    let mut pts = Vec::with_capacity(arr.len());
    for pair in arr {
        let items = pair
            .as_array()
            .ok_or("Each reference curve point must be [x, y].")?;
        if items.len() != 2 {
            return Err("Each reference curve point must have 2 numbers.".to_string());
        }
        let x = items[0].as_f64().ok_or("Reference x must be a number.")?;
        let y = items[1].as_f64().ok_or("Reference y must be a number.")?;
        pts.push((x, y));
    }
    Ok(pts)
}

fn result_to_json(title: &str, r: &FitResult) -> String {
    let table: Vec<[f64; 2]> = r.table.iter().map(|&(x, y)| [x, y]).collect();
    let v = json!({
        "curve": title,
        "method": r.method_used.as_str(),
        "reliability": r.reliability.score,
        "coverageFactor": r.reliability.coverage_factor,
        "precisionFactor": r.reliability.precision_factor,
        "repeatFactor": r.reliability.repeat_factor,
        "visitedFraction": r.reliability.visited_fraction,
        "estimatedCapacity": r.estimated_capacity,
        "capacitySd": r.capacity_sd,
        "capacityDisagreement": r.capacity_disagreement,
        "chi2PerDof": r.chi2_per_dof,
        "rms": r.rms,
        "table": table,
        "warnings": r.warnings,
    });
    serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".to_string())
}

fn format_human(title: &str, r: &FitResult) -> String {
    let mut out = String::new();
    out.push_str(&format!("Curve      : {title}\n"));
    out.push_str(&format!("Method     : {}\n", r.method_used.as_str()));
    out.push_str(&format!("Quality    : {:.1} / 100\n", r.reliability.score));
    if let Some(cap) = r.estimated_capacity {
        out.push_str(&format!("Capacity   : {cap:.2}\n"));
    }
    if let Some(chi2) = r.chi2_per_dof {
        out.push_str(&format!("chi2/dof   : {chi2:.3}\n"));
    }
    out.push_str(&format!("Knots ({})  :\n", r.table.len()));
    for &(x, y) in &r.table {
        out.push_str(&format!("  {x:>7.2} -> {y:>7.2}\n"));
    }
    if let Some(d) = &r.capacity_disagreement {
        out.push_str(&format!("Warning    : {d}\n"));
    }
    for w in &r.warnings {
        out.push_str(&format!("Warning    : {w}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_and_jsonl_exports_and_solves_with_custom_trusted_range() {
        let export_json = r#"{
            "curve": {
                "name": "fuel_level",
                "x": { "unit": "%" },
                "outputUnit": "%",
                "trustedRange": { "min": 0, "max": 95 },
                "monotonic": "increasing"
            },
            "observations": [
                { "id": "a1", "excluded": false, "type": "anchor", "x": 10.0, "yObs": 8.0, "sigma": 0.5 },
                { "id": "a2", "excluded": false, "type": "anchor", "x": 90.0, "yObs": 88.0, "sigma": 0.5 },
                { "id": "a3", "excluded": true,  "type": "anchor", "x": 50.0, "yObs": 0.0,  "sigma": 0.5 }
            ]
        }"#;
        let (title, mut input) = parse_export(export_json).unwrap();
        assert_eq!(title, "fuel_level");
        assert_eq!(input.anchors.len(), 2);
        let res = solve_curve(&input).unwrap();
        assert_eq!(res.table.last(), Some(&(100.0, 100.0)));

        // Override trusted range to 0..100
        input.trusted_range = Some(TrustedRange {
            min: 0.0,
            max: 100.0,
        });
        let res100 = solve_curve(&input).unwrap();
        assert!(res100.reliability.score > 0.0);

        // JSONL form
        let export_jsonl = concat!(
            r#"{"curve":{"name":"temp","x":{"unit":"V"},"outputUnit":"C"}}"#,
            "
",
            r#"{"id":"1","type":"anchor","x":1.0,"yObs":20.0,"sigma":0.2}"#,
            "
",
            r#"{"id":"2","type":"anchor","x":4.0,"yObs":80.0,"sigma":0.2}"#,
            "
"
        );
        let (t2, in2) = parse_export(export_jsonl).unwrap();
        assert_eq!(t2, "temp");
        assert!(!in2.same_unit);
        let r2 = solve_curve(&in2).unwrap();
        assert!((r2.eval(2.5) - 50.0).abs() < 1e-6);
    }

    #[test]
    fn parses_export_trusted_range_as_two_element_array() {
        let export_json = r#"{
            "curve": {
                "name": "fuel_level",
                "x": { "unit": "%" },
                "outputUnit": "%",
                "trustedRange": [0, 95]
            },
            "observations": [
                { "type": "anchor", "x": 10.0, "y": 12.0, "sigma": 0.5 },
                { "type": "anchor", "x": 90.0, "y": 92.0, "sigma": 0.5 }
            ]
        }"#;
        let (_, input) = parse_export(export_json).unwrap();
        assert_eq!(
            input.trusted_range,
            Some(TrustedRange {
                min: 0.0,
                max: 95.0
            })
        );
    }
    #[test]
    fn amp_hour_export_needs_no_capacity_and_prints_relative_warning() {
        let export = r#"{
            "curve": {
                "name": "battery_charge",
                "x": { "unit": "V" },
                "outputUnit": "Ah",
                "rate": { "direction": 1 }
            },
            "observations": [
                { "type": "step", "xStart": 12.0, "xEnd": 12.6, "deltaObs": 120.0, "sigma": 0.5 }
            ]
        }"#;
        let (title, mut input) = parse_export(export).unwrap();
        assert!(!input.same_unit);
        assert!(!input.output_is_percent);
        assert_eq!(input.capacity, None);
        let res = solve_curve(&input).unwrap();
        assert_eq!(res.table, vec![(12.0, 0.0), (12.6, 120.0)]);
        let human = format_human(&title, &res);
        assert!(
            human.contains("relative to the lowest observed reading"),
            "{human}"
        );
        assert!(result_to_json(&title, &res).contains("relative to the lowest observed reading"));

        input.output_is_percent = true;
        input.capacity = Some(300.0);
        assert!(
            solve_curve(&input)
                .unwrap_err()
                .contains("needs a reference point")
        );

        let with_range = export.replace(
            r#""outputUnit": "Ah""#,
            r#""outputUnit": "%", "trustedRange": [12.0, 12.6]"#,
        );
        let (_, endpoint_input) = parse_export(&with_range).unwrap();
        assert_eq!(endpoint_input.capacity, None);
        let endpoint_res = solve_curve(&endpoint_input).unwrap();
        assert_eq!(endpoint_res.table, vec![(12.0, 0.0), (12.6, 100.0)]);
    }
}
