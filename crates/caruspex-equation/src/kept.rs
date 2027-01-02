//! The state of the functions over time as text, to go on with it after the
//! connection or the app was closed.
//!
//! One line per slot: the node, a letter for the function, its numbers. Times
//! are ages in seconds at the moment of saving, because the clock of
//! [`EquationState`] starts anew with every start of the app.

use std::collections::VecDeque;
use std::fmt::Write as _;

use super::{EquationState, EquationValue, MAX_TIME_QUEUE, MAX_WINDOW_SAMPLES, SlotState};
use super::{MAX_TEXT, TotSegment};

/// The most timed samples of one function that are kept, the newest ones. At
/// ten readings a second that is over a quarter of an hour in about 200 KB.
const MAX_KEPT_SAMPLES: usize = 10_000;

fn numbers(out: &mut String, values: impl IntoIterator<Item = f64>) {
    for v in values {
        let _ = write!(out, " {v}");
    }
}

/// Timed samples, oldest first: age and value in turns.
fn timed(out: &mut String, samples: &VecDeque<(f64, f64)>, now: f64) {
    let skip = samples.len().saturating_sub(MAX_KEPT_SAMPLES);
    for &(t, v) in samples.iter().skip(skip) {
        let _ = write!(out, " {:.3} {v}", now - t);
    }
}

fn hex(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for b in text.bytes() {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn from_hex(text: &str) -> Option<String> {
    if text.len() > MAX_TEXT * 2 || !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    let bytes: Option<Vec<u8>> = (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect();
    String::from_utf8(bytes?).ok()
}

fn write_slot(out: &mut String, slot: &SlotState, now: f64) {
    match slot {
        SlotState::Avg(values) => {
            out.push('A');
            numbers(out, values.iter().copied());
        }
        SlotState::Ravg { mean, count } => {
            let _ = write!(out, "M {mean} {count}");
        }
        SlotState::Tavg { value, last_time } => {
            let _ = write!(out, "T {value} {:.3}", now - last_time);
        }
        SlotState::Ewmaf { value } => {
            let _ = write!(out, "E {value}");
        }
        SlotState::Rdly(values) => {
            out.push('R');
            numbers(out, values.iter().copied());
        }
        SlotState::Tdly {
            first_time,
            samples,
        } => {
            let _ = write!(out, "D {:.3}", now - first_time);
            timed(out, samples, now);
        }
        SlotState::Tot {
            total, segments, ..
        } => {
            let _ = write!(out, "O {total}");
            for s in segments {
                let _ = write!(out, " {:.3} {:.3} {:.3}", now - s.start, now - s.end, s.on);
            }
        }
        SlotState::Integral { acc, prev, .. } => {
            let _ = write!(out, "I {acc} {prev}");
        }
        SlotState::Rate { prev, last_time } => {
            let _ = write!(out, "V {prev} {:.3}", now - last_time);
        }
        SlotState::Rmin { best, samples } => {
            let _ = write!(out, "N {best}");
            timed(out, samples, now);
        }
        SlotState::Rmax { best, samples } => {
            let _ = write!(out, "X {best}");
            timed(out, samples, now);
        }
        SlotState::Slew { value, .. } => {
            let _ = write!(out, "S {value}");
        }
        SlotState::Tmed(samples) => {
            out.push('C');
            timed(out, samples, now);
        }
        SlotState::Kept(EquationValue::Number(n)) => {
            let _ = write!(out, "K {n}");
        }
        SlotState::Kept(value @ EquationValue::Text { text, number, .. }) => {
            let _ = write!(out, "L x{}", hex(text));
            numbers(out, *number);
            if value.is_label() {
                out.push_str(" label");
            }
        }
        SlotState::PackKeep { .. }
        | SlotState::PackFeedback { .. }
        | SlotState::PackState { .. }
        | SlotState::PackStateTime { .. }
        | SlotState::PackStatePrev { .. }
        | SlotState::PackStateEntered { .. } => {}
    }
}

/// `gap` are the seconds between saving and now. What counts time or moves
/// with it (TOT, INTEGRAL, SLEW) goes on as if there had been no break: the
/// car was not read, so nobody knows what the value was. Samples of a window
/// and TAVG grow older by the break.
fn read_slot(kind: &str, fields: &[&str], now: f64, gap: f64) -> Option<SlotState> {
    if kind == "L" {
        let (text, rest) = fields.split_first()?;
        let (number, from_label) = match rest {
            [] => (None, false),
            [n] => (Some(n.parse().ok().filter(|n: &f64| n.is_finite())?), false),
            [n, "label"] => (Some(n.parse().ok().filter(|n: &f64| n.is_finite())?), true),
            _ => return None,
        };
        return Some(SlotState::Kept(EquationValue::Text {
            text: from_hex(text.strip_prefix('x')?)?,
            number,
            from_label,
        }));
    }
    let v: Option<Vec<f64>> = fields
        .iter()
        .map(|f| f.parse().ok().filter(|n: &f64| n.is_finite()))
        .collect();
    let v = v?;
    let at = |age: f64| now - gap - age.max(0.0);
    let samples = |v: &[f64]| -> Option<VecDeque<(f64, f64)>> {
        (v.len().is_multiple_of(2) && v.len() <= 2 * MAX_KEPT_SAMPLES).then(|| {
            v.as_chunks::<2>()
                .0
                .iter()
                .map(|s| (at(s[0]), s[1]))
                .collect()
        })
    };
    let in_a_row = || (v.len() <= MAX_WINDOW_SAMPLES + 1).then(|| v.iter().copied().collect());
    Some(match (kind, v.as_slice()) {
        ("A", _) => SlotState::Avg(in_a_row()?),
        ("R", _) => SlotState::Rdly(in_a_row()?),
        ("M", &[mean, count]) => SlotState::Ravg {
            mean,
            count: count.max(0.0) as u64,
        },
        ("T", &[value, age]) => SlotState::Tavg {
            value,
            last_time: at(age),
        },
        ("E", &[value]) => SlotState::Ewmaf { value },
        ("D", [first, rest @ ..]) => SlotState::Tdly {
            first_time: at(*first),
            samples: samples(rest)?,
        },
        ("O", [total, rest @ ..]) => {
            if !rest.len().is_multiple_of(3) || rest.len() > 3 * MAX_TIME_QUEUE {
                return None;
            }
            SlotState::Tot {
                total: *total,
                last_time: now,
                segments: rest
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|s| TotSegment {
                        start: at(s[0]),
                        end: at(s[1]),
                        on: s[2],
                    })
                    .collect(),
            }
        }
        ("I", &[acc, prev]) => SlotState::Integral {
            acc,
            prev,
            last_time: now,
            // A real break (gap > 0) closes the open interval so nothing is
            // added across the break; a zero-gap reload continues seamlessly.
            open: gap <= 0.0,
        },
        ("V", &[prev, age]) => SlotState::Rate {
            prev,
            last_time: at(age),
        },
        ("N", [best, rest @ ..]) => SlotState::Rmin {
            best: *best,
            samples: samples(rest)?,
        },
        ("X", [best, rest @ ..]) => SlotState::Rmax {
            best: *best,
            samples: samples(rest)?,
        },
        ("S", &[value]) => SlotState::Slew {
            value,
            last_time: now,
        },
        ("C", rest) => SlotState::Tmed(samples(rest)?),
        ("K", &[value]) => SlotState::Kept(EquationValue::Number(value)),
        _ => return None,
    })
}

impl EquationState {
    /// What the functions over time of this PID hold at `now`, as text.
    /// `None` when they hold nothing.
    pub fn save(&self, pid_key: i32, now: f64) -> Option<String> {
        let mut nodes: Vec<usize> = self
            .slots
            .keys()
            .filter(|(key, _)| *key == pid_key)
            .map(|&(_, node)| node)
            .collect();
        nodes.sort_unstable();
        let mut out = String::new();
        for node in nodes {
            if !out.is_empty() {
                out.push('\n');
            }
            let _ = write!(out, "{node} ");
            write_slot(&mut out, &self.slots[&(pid_key, node)], now);
        }
        (!out.is_empty()).then_some(out)
    }

    /// Goes on with what [`Self::save`] wrote `gap` seconds ago for the same
    /// equation. Does nothing and says so when the text is damaged.
    pub fn restore(&mut self, pid_key: i32, text: &str, now: f64, gap: f64) -> bool {
        let gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
        let mut slots = Vec::new();
        for line in text.lines() {
            let mut fields = line.split(' ');
            let node = fields.next().and_then(|n| n.parse::<usize>().ok());
            let kind = fields.next().unwrap_or_default();
            let fields: Vec<&str> = fields.collect();
            let Some(slot) = node.zip(read_slot(kind, &fields, now, gap)) else {
                return false;
            };
            slots.push(slot);
        }
        if slots.is_empty() {
            return false;
        }
        self.reset_pid(pid_key);
        self.slots.extend(
            slots
                .into_iter()
                .map(|(node, slot)| ((pid_key, node), slot)),
        );
        true
    }
}
