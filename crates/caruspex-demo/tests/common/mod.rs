//! Shared golden-transcript harness for demo adapter equivalence tests.
//!
//! Each golden file is a JSON list of named sections. Each section contains
//! deterministic steps (set the hand-moved clock, send an ELM327/STN/J1939
//! command or monitor-stop, and compare the byte-exact wire response).
//!
//! Later pack-parity stages import this module and replay selected sections
//! against a pack-backed `DemoTransport` to prove byte-for-byte parity with
//! the built-in adapters.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use caruspex_demo::{DemoClock, DemoOptions, DemoTransport};
use caruspex_link::Transport;
use serde::{Deserialize, Serialize};

/// One wire exchange in a golden transcript.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct GoldenStep {
    /// If set, move the `DemoClock` to this time (seconds since ignition on)
    /// before sending the command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) at_s: Option<f64>,
    /// Command text sent to the adapter, followed by `\r`.
    /// When `monitor` is true, all buffered frames are read and then a lone
    /// `\r` is sent to stop monitoring and consume `STOPPED\r\r>`.
    pub(crate) send: String,
    /// True for commands that enter monitor mode (`ATMA` or J1939 requests).
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) monitor: bool,
    /// Exact wire response (UTF-8) expected from the adapter.
    pub(crate) expect: String,
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// A named group of sequential steps so pack tests can verify subsets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct GoldenSection {
    pub(crate) name: String,
    pub(crate) steps: Vec<GoldenStep>,
}

/// A complete golden transcript file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct GoldenTranscript {
    pub(crate) description: String,
    pub(crate) sections: Vec<GoldenSection>,
}

/// Drives a `DemoTransport` with a hand-moved `DemoClock` and zero latency.
pub(crate) struct GoldenRig {
    pub(crate) clock: DemoClock,
    pub(crate) demo: DemoTransport,
}

impl GoldenRig {
    pub(crate) fn new(start_s: f64, configure: impl FnOnce(&mut DemoOptions)) -> Self {
        let clock = DemoClock::new(start_s);
        let mut options = DemoOptions::with_clock(&clock);
        configure(&mut options);
        let mut demo = DemoTransport::new(options);
        demo.flush_input(); // discard power-on greeting
        Self { clock, demo }
    }

    /// Send one command and read until the `>` prompt.
    pub(crate) fn ask(&mut self, command: &str) -> String {
        assert!(self.demo.write(format!("{command}\r").as_bytes()));
        let mut out = Vec::new();
        for _ in 0..40 {
            if out.contains(&b'>') {
                break;
            }
            out.extend(self.demo.read(50));
        }
        String::from_utf8(out).expect("adapter output is UTF-8")
    }

    /// Send a monitor-entering command (e.g. `ATMA` or a J1939 request),
    /// drain all immediately ready frames, then stop monitoring with `\r`.
    pub(crate) fn ask_monitor(&mut self, command: &str) -> String {
        assert!(self.demo.write(format!("{command}\r").as_bytes()));
        let mut out = Vec::new();
        loop {
            let chunk = self.demo.read(10);
            if chunk.is_empty() {
                break;
            }
            out.extend(chunk);
        }
        assert!(self.demo.write(b"\r"));
        for _ in 0..40 {
            if out.ends_with(b">") {
                break;
            }
            out.extend(self.demo.read(50));
        }
        String::from_utf8(out).expect("monitor output is UTF-8")
    }

    /// Execute one step and return the raw response.
    pub(crate) fn run_step(&mut self, step: &GoldenStep) -> String {
        if let Some(t) = step.at_s {
            self.clock.set(t);
        }
        if step.monitor {
            self.ask_monitor(&step.send)
        } else {
            self.ask(&step.send)
        }
    }
}

pub(crate) fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/golden")
        .join(name)
}

pub(crate) fn load_golden(name: &str) -> GoldenTranscript {
    let path = golden_path(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read golden {}: {e}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("failed to parse golden {}: {e}", path.display()))
}

pub(crate) fn save_golden(name: &str, transcript: &GoldenTranscript) {
    let path = golden_path(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create golden dir");
    }
    let json = serde_json::to_string_pretty(transcript).expect("serialize golden") + "\n";
    std::fs::write(&path, json).expect("write golden");
}

/// Replay selected sections (or all sections when `only` is `None`) against
/// `rig` and assert byte-exact equality on every step.
pub(crate) fn assert_matches_golden(
    rig: &mut GoldenRig,
    transcript: &GoldenTranscript,
    only: Option<&[&str]>,
) {
    let mut matched_sections = 0usize;
    for section in &transcript.sections {
        if let Some(filter) = only
            && !filter.contains(&section.name.as_str())
        {
            continue;
        }
        matched_sections += 1;
        for (idx, step) in section.steps.iter().enumerate() {
            let actual = rig.run_step(step);
            assert_eq!(
                actual, step.expect,
                "golden mismatch in section '{}' step {} (at_s={:?}, send='{}')",
                section.name, idx, step.at_s, step.send
            );
        }
    }
    if let Some(filter) = only {
        assert_eq!(
            matched_sections,
            filter.len(),
            "not all requested golden sections were found"
        );
    }
}

/// Build a step with an explicit clock time.
pub(crate) fn at(t: f64, send: &str) -> GoldenStep {
    GoldenStep {
        at_s: Some(t),
        send: send.to_string(),
        monitor: false,
        expect: String::new(),
    }
}

/// Build a step at the current clock time.
pub(crate) fn cmd(send: &str) -> GoldenStep {
    GoldenStep {
        at_s: None,
        send: send.to_string(),
        monitor: false,
        expect: String::new(),
    }
}

/// Build a monitor-entering step at an explicit clock time.
pub(crate) fn mon_at(t: f64, send: &str) -> GoldenStep {
    GoldenStep {
        at_s: Some(t),
        send: send.to_string(),
        monitor: true,
        expect: String::new(),
    }
}

/// Build a monitor-entering step at the current clock time.
pub(crate) fn mon(send: &str) -> GoldenStep {
    GoldenStep {
        at_s: None,
        send: send.to_string(),
        monitor: true,
        expect: String::new(),
    }
}
