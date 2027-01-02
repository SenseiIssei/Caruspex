//! Harness scripts and cost recording of `caruspex_cli log --demo-clock`.

#![cfg(feature = "demo-clock")]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Files {
    prefix: PathBuf,
    paths: Vec<PathBuf>,
}

impl Files {
    fn new(name: &str) -> Self {
        Self {
            prefix: std::env::temp_dir().join(format!(
                "caruspex-cli-demo-script-{}-{name}",
                std::process::id()
            )),
            paths: Vec::new(),
        }
    }

    fn path(&mut self, suffix: &str) -> String {
        let path = PathBuf::from(format!("{}-{suffix}", self.prefix.display()));
        if !self.paths.contains(&path) {
            self.paths.push(path.clone());
        }
        path.to_string_lossy().into_owned()
    }

    fn write(&mut self, suffix: &str, text: &str) -> String {
        let path = self.path(suffix);
        std::fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        for path in &self.paths {
            match std::fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => eprintln!("cannot remove {}: {e}", path.display()),
            }
        }
    }
}

#[derive(Debug)]
struct Run {
    out: String,
    err: String,
    code: i32,
}

impl Run {
    fn rows(&self) -> Vec<Vec<String>> {
        self.out
            .lines()
            .skip(1)
            .map(|l| {
                let cells: Vec<&str> = l.split(',').collect();
                std::iter::once(cells[0].to_string())
                    .chain(cells.iter().skip(2).map(|c| c.to_string()))
                    .collect()
            })
            .collect()
    }

    fn success(self) -> Self {
        assert_eq!(self.code, 0, "{self:#?}");
        self
    }
}

fn run(args: &[&str]) -> Run {
    let mut child = Command::new(env!("CARGO_BIN_EXE_caruspex_cli"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    let started = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if started.elapsed() > Duration::from_secs(30) {
            child.kill().unwrap();
            panic!("caruspex_cli did not end: {args:?}");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    Run {
        out: String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        err: String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n"),
        code: output.status.code().unwrap_or(-1),
    }
}

fn scripted(f: &mut Files, script: &str, extra: &[&str]) -> Run {
    let path = f.write("script.json", script);
    let mut args = vec![
        "log",
        "--demo-clock",
        "--demo-script",
        path.as_str(),
        "--seconds",
        "5",
        "--every",
        "1000",
    ];
    if !extra.contains(&"--demo-preset") {
        args.extend(["--demo-preset", "sequencing-only"]);
    }
    if !extra.contains(&"--demo-pack") && !extra.contains(&"--replay") {
        args.extend(["--demo-pack", "j1850-vpw"]);
    }
    args.extend_from_slice(extra);
    run(&args)
}

fn row(time: &str, values: &[&str]) -> Vec<String> {
    std::iter::once(time)
        .chain(values.iter().copied())
        .map(str::to_string)
        .collect()
}

#[test]
fn timed_script_commands_change_the_logged_values() {
    let mut f = Files::new("signals");
    let r = scripted(
        &mut f,
        r#"[{"set_signal": {"name": "rpm", "value": 1000}},
            {"at_s": 1.5, "set_signal": {"name": "rpm", "value": 2000}},
            {"at_s": 3, "set_signal": {"name": "rpm", "value": 3000}}]"#,
        &["--pids", "0C"],
    )
    .success();
    assert_eq!(
        r.rows(),
        vec![
            row("0.000", &["1000"]),
            row("1.000", &["1000"]),
            row("2.000", &["2000"]),
            row("3.000", &["3000"]),
            row("4.000", &["3000"]),
        ],
        "{r:#?}"
    );

    // Without a script the clock log is unchanged and asks for the same value.
    let plain = run(&[
        "log",
        "--demo-clock",
        "--demo-pack",
        "j1850-vpw",
        "--demo-preset",
        "sequencing-only",
        "--seconds",
        "2",
        "--pids",
        "0C",
    ])
    .success();
    assert_eq!(plain.rows().len(), 2);
}

#[test]
fn jump_skips_commands_and_fast_forward_runs_them() {
    let mut f = Files::new("moves");
    let r = scripted(
        &mut f,
        r#"{"set_signal": {"name": "rpm", "value": 1000}}
{"at_s": 0.5, "jump": 1.5}
{"at_s": 1, "set_signal": {"name": "rpm", "value": 4000}}
{"at_s": 2.5, "set_signal": {"name": "rpm", "value": 2500}}
{"at_s": 3, "fast_forward_to": 4}
"#,
        &["--pids", "0C"],
    )
    .success();
    let rows = r.rows();
    assert!(!rows.is_empty(), "{r:#?}");
    assert_eq!(rows[0], row("0.000", &["1000"]));
    assert!(rows.iter().all(|r| r[1] != "4000"), "{r:#?}");
    assert_eq!(rows.last().unwrap()[1], "2500", "{r:#?}");
}

#[test]
fn live_disconnect_and_cable_actions_pause_and_resume_logging() {
    let mut f = Files::new("connections");
    let recording = f.path("recording.jsonl");
    let r = scripted(
        &mut f,
        r#"[
          {"start_live": ["0C", "0D"]},
          {"at_s": 1, "stop_live": true},
          {"at_s": 2, "start_live": ["0C"]},
          {"at_s": 2.5, "disconnect": true},
          {"at_s": 3.5, "connect": true},
          {"at_s": 4.5, "cable_off": true},
          {"at_s": 5.5, "plug_in": true}
        ]"#,
        &["--seconds", "7", "--record", recording.as_str()],
    )
    .success();
    let rows = r.rows();
    let times: Vec<f64> = rows.iter().map(|r| r[0].parse().unwrap()).collect();
    assert_eq!(times, vec![0.0, 2.0, 4.0, 6.0], "{r:#?}");
    assert!(!rows[0][2].is_empty(), "{r:#?}");
    assert!(rows[1][2].is_empty(), "{r:#?}");
    assert!(!rows[2][1].is_empty(), "{r:#?}");
    let recorded = std::fs::read_to_string(&recording).unwrap();
    assert!(recorded.matches("010C").count() >= 4, "{recorded}");
}

#[test]
fn script_from_a_configuration_file_runs_and_replays_reject_vehicle_changes() {
    let mut f = Files::new("config");
    let script = f.write(
        "lines.jsonl",
        "{\"set_signal\": {\"name\": \"speed\", \"value\": 42}}\n",
    );
    let config = f.write(
        "config.json",
        &serde_json::json!({
            "vehicle": {"source": "j1850-vpw"},
            "preset": "sequencing-only",
            "script": script
        })
        .to_string(),
    );
    let r = run(&[
        "log",
        "--demo-clock",
        "--demo-config",
        &config,
        "--seconds",
        "1",
        "--pids",
        "0D",
    ])
    .success();
    assert_eq!(r.rows(), vec![row("0.000", &["42"])], "{r:#?}");

    let replay = scripted(
        &mut f,
        r#"[{"set_engine_off": true}]"#,
        &["--replay", "tests/data/demo.jsonl"],
    );
    assert_eq!(replay.code, 5, "{replay:#?}");
    assert!(
        replay.err.contains("rejected during playback"),
        "{replay:#?}"
    );
}

#[test]
fn window_only_and_invalid_scripts_are_rejected_before_logging() {
    let mut f = Files::new("reject");
    for script in [
        r#"[{"panel": true}]"#,
        r#"[{"at_s": 1, "open_panel": true}]"#,
        r#"[{"close_panel": true}]"#,
    ] {
        let r = scripted(&mut f, script, &[]);
        assert_eq!(r.code, 2, "{r:#?}");
        assert!(r.out.is_empty(), "{r:#?}");
        assert!(r.err.contains("controls the app window"), "{r:#?}");
        assert!(r.err.contains("caruspex_cli"), "{r:#?}");
    }
    let bad = scripted(&mut f, r#"[{"unknown": true}]"#, &[]);
    assert_eq!(bad.code, 2, "{bad:#?}");
    assert!(bad.err.contains("unknown key"), "{bad:#?}");

    let path = f.write("other.json", "[]");
    let other = run(&["read", "--demo-clock", "--demo-script", &path]);
    assert_eq!(other.code, 2, "{other:#?}");
    assert!(
        other.err.contains("only with the log command"),
        "{other:#?}"
    );

    let paused = scripted(&mut f, r#"[{"pause": true}]"#, &["--pids", "0C"]);
    assert_eq!(paused.code, 5, "{paused:#?}");
    assert!(paused.err.contains("paused the clock"), "{paused:#?}");
}

#[test]
fn records_costs_of_polling_as_a_reusable_profile() {
    let mut f = Files::new("costs");
    let costs = f.path("costs.json");
    let r = run(&[
        "log",
        "--demo-clock",
        "--demo-pack",
        "j1850-vpw",
        "--demo-preset",
        "measure",
        "--demo-rate",
        "max",
        "--demo-record-costs",
        &costs,
        "--seconds",
        "3",
        "--pids",
        "0C",
    ])
    .success();
    assert_eq!(r.rows().len(), 3, "{r:#?}");
    let text = std::fs::read_to_string(&costs).expect("costs written");
    let profile: serde_json::Value = serde_json::from_str(&text).unwrap();
    for key in [
        "decode_response_ns",
        "process_reading_ns",
        "process_poll_round_ns",
        "handle_timer_ns",
    ] {
        assert!(profile[key].is_u64(), "{text}");
    }

    run(&[
        "log",
        "--demo-clock",
        "--demo-pack",
        "j1850-vpw",
        "--demo-preset",
        "deterministic",
        "--demo-cost-profile",
        &costs,
        "--seconds",
        "1",
        "--pids",
        "0C",
    ])
    .success();

    let unused = f.path("unused.json");
    let rejected = run(&[
        "log",
        "--demo-clock",
        "--demo-preset",
        "sequencing-only",
        "--demo-record-costs",
        &unused,
        "--seconds",
        "1",
    ]);
    assert_eq!(rejected.code, 2, "{rejected:#?}");
    assert!(
        rejected.err.contains("needs real processing"),
        "{rejected:#?}"
    );
    assert!(!Path::new(&unused).exists());

    let conflict = run(&[
        "log",
        "--demo-clock",
        "--demo-preset",
        "measure",
        "--demo-cost-profile",
        &costs,
        "--demo-record-costs",
        &costs,
        "--seconds",
        "1",
    ]);
    assert_eq!(conflict.code, 2, "{conflict:#?}");
    assert!(conflict.err.contains("same file"), "{conflict:#?}");
}

#[test]
fn fast_forward_logs_every_poll_in_order_with_script_commands() {
    let mut f = Files::new("fast-forward");
    let events = r#",
        {"at_s": 2, "set_signal": {"name": "rpm", "value": 2000}},
        {"at_s": 3, "stop_live": true},
        {"at_s": 4, "start_live": ["0C"]},
        {"at_s": 4, "set_signal": {"name": "rpm", "value": 4000}},
        {"at_s": 5, "disconnect": true},
        {"at_s": 6, "connect": true},
        {"at_s": 7, "set_signal": {"name": "rpm", "value": 7000}}]"#;
    let initial = r#"[{"set_signal": {"name": "rpm", "value": 1000}}"#;
    let normal = scripted(
        &mut f,
        &(initial.to_string() + events),
        &["--pids", "0C", "--seconds", "9"],
    )
    .success();
    assert_eq!(
        normal.rows(),
        vec![
            row("0.000", &["1000"]),
            row("1.000", &["1000"]),
            row("2.000", &["2000"]),
            row("4.000", &["4000"]),
            row("6.000", &["4000"]),
            row("7.000", &["7000"]),
            row("8.000", &["7000"]),
        ],
        "{normal:#?}"
    );
    for fast in [
        r#""at_s": 0.5, "fast_forward_to": 7"#,
        r#""at_s": 1, "fast_forward_by": 6.5"#,
    ] {
        let script = format!("{initial}, {{{fast}}}{events}");
        let r = scripted(&mut f, &script, &["--pids", "0C", "--seconds", "9"]).success();
        assert_eq!(r.rows(), normal.rows(), "{script}\n{r:#?}");
    }
}

#[test]
fn fast_forward_at_the_start_logs_until_the_end_and_jump_still_skips() {
    let mut f = Files::new("fast-forward-start");
    for start in [
        r#"{"fast_forward_to": 8}"#,
        r#"{"at_s": 0, "fast_forward_to": 8}"#,
    ] {
        let script = format!(r#"[{{"set_signal": {{"name": "rpm", "value": 1000}}}}, {start}]"#);
        let r = scripted(&mut f, &script, &["--pids", "0C", "--seconds", "3"]).success();
        assert_eq!(
            r.rows(),
            vec![
                row("0.000", &["1000"]),
                row("1.000", &["1000"]),
                row("2.000", &["1000"]),
            ],
            "{script}\n{r:#?}"
        );
    }

    let r = scripted(
        &mut f,
        r#"[
          {"set_signal": {"name": "rpm", "value": 1000}},
          {"at_s": 0.5, "fast_forward_to": 6},
          {"at_s": 1.5, "jump": 3}
        ]"#,
        &["--pids", "0C", "--seconds", "7"],
    )
    .success();
    let plain_jump = scripted(
        &mut Files::new("jump-without-fast-forward"),
        r#"[
          {"set_signal": {"name": "rpm", "value": 1000}},
          {"at_s": 1.5, "jump": 3}
        ]"#,
        &["--pids", "0C", "--seconds", "7"],
    )
    .success();
    assert_eq!(r.rows(), plain_jump.rows(), "{r:#?}\n{plain_jump:#?}");
    for row in r.rows() {
        let t: f64 = row[0].parse().unwrap();
        assert!(!(t > 1.5 && t < 4.5), "{r:#?}");
    }
}
