//! Live values as CSV, line by line, for scripts and long drives. Every line
//! is written as soon as it is read and nothing is collected, so the memory
//! stays the same after a minute and after a day, and a stop with Ctrl+C
//! loses nothing.

use std::fmt::Write as _;
use std::io::Write;
use std::time::{Duration, Instant};

use caruspex_data::pids::{default_live_pids, find_pid};
use caruspex_link::Elm327;
use caruspex_protocols::{LiveValue, Obd2};

use crate::out::say_err;

/// Without a single answer for this long the log ends: the ignition is off
/// or the adapter is gone.
const SILENCE: Duration = Duration::from_secs(60);

/// Which values to log.
#[derive(Debug, PartialEq)]
pub(crate) enum LogPids {
    /// The usual live values, as far as the car lists them.
    Usual,
    /// Everything the car lists.
    All,
    /// `--pids 0C,0D`, in this order.
    These(Vec<i32>),
}

/// `--pids`: hex numbers of mode 01, or `all`.
pub(crate) fn parse_log_pids(text: &str) -> Result<LogPids, String> {
    if text.is_empty() {
        return Ok(LogPids::Usual);
    }
    if text.eq_ignore_ascii_case("all") {
        return Ok(LogPids::All);
    }
    let mut pids = Vec::new();
    for part in text.split(',') {
        let part = part.trim();
        let digits = part
            .strip_prefix("0x")
            .or_else(|| part.strip_prefix("0X"))
            .unwrap_or(part);
        let pid = u8::from_str_radix(digits, 16)
            .ok()
            .map(i32::from)
            .filter(|&pid| find_pid(pid).is_some())
            .ok_or_else(|| format!("Not a mode 01 value: {part} (hex, for example 0C,0D,05)"))?;
        if !pids.contains(&pid) {
            pids.push(pid);
        }
    }
    Ok(LogPids::These(pids))
}

/// One CSV cell: quoted when it has to be.
pub(super) fn push_text(line: &mut String, text: &str) {
    if text.contains([',', '"', '\n', '\r']) {
        line.push('"');
        for c in text.chars() {
            if c == '"' {
                line.push('"');
            }
            line.push(c);
        }
        line.push('"');
    } else {
        line.push_str(text);
    }
}

fn push_header(line: &mut String, pids: &[i32]) {
    line.push_str("time_s,utc");
    for spec in pids.iter().filter_map(|&pid| find_pid(pid)) {
        line.push(',');
        if spec.unit.is_empty() {
            push_text(line, spec.name);
        } else {
            push_text(line, &format!("{} ({})", spec.name, spec.unit));
        }
    }
    line.push('\n');
}

/// The cells after the two time columns; a value the car did not give this
/// time stays empty.
fn push_values(line: &mut String, pids: &[i32], values: &[LiveValue]) {
    for &pid in pids {
        line.push(',');
        let Some(v) = values.iter().find(|v| v.pid == pid) else {
            continue;
        };
        if v.text.is_empty() {
            // Four decimals are finer than any mode 01 value; + 0.0 turns
            // a negative zero into a plain one.
            let _ = write!(line, "{}", (v.value * 1e4).round() / 1e4 + 0.0);
        } else {
            push_text(line, &v.text);
        }
    }
    line.push('\n');
}

/// Reads until `seconds` are over (`None`: until stopped) and writes one line
/// every `every`. A round that takes longer skips the missed ones.
pub(crate) fn log(
    elm: &mut Elm327,
    out: &mut dyn Write,
    wanted: &LogPids,
    seconds: Option<i32>,
    every: Duration,
) -> i32 {
    let mut obd = Obd2::new(elm);
    let mut harness = crate::demo_script::take();
    if let Some(h) = harness.as_mut()
        && let Err(error) = h.start(&mut obd)
    {
        say_err(&format!("{error}\n"));
        return 5;
    }
    let supported = if harness.as_ref().is_some_and(|h| h.is_disconnected()) {
        Default::default()
    } else {
        obd.supported_pids()
    };
    let listed = |pid: &i32| supported.is_empty() || supported.contains(pid);
    let mut pids: Vec<i32> = match wanted {
        LogPids::Usual => default_live_pids().iter().copied().filter(listed).collect(),
        LogPids::All => supported
            .iter()
            .copied()
            .filter(|&pid| find_pid(pid).is_some())
            .collect(),
        LogPids::These(list) => {
            for pid in list.iter().filter(|pid| !listed(pid)) {
                say_err(&format!("The car does not offer {pid:02X}, left out.\n"));
            }
            list.iter().copied().filter(listed).collect()
        }
    };
    if let Some(h) = harness.as_ref() {
        let requested = h.script_live_pids();
        if !requested.is_empty() && matches!(wanted, LogPids::Usual) {
            // Without --pids, the values named by the script define the columns.
            pids = requested.iter().copied().filter(listed).collect();
        }
    }
    if pids.is_empty() {
        say_err("The car offers none of these values.\n");
        return 4;
    }
    if let Some(h) = harness.as_ref() {
        for &pid in h.script_live_pids() {
            if !pids.contains(&pid) {
                say_err(&format!(
                    "demo script: start_live requests {pid:02X}, which is not a column of this log\n"
                ));
                return 2;
            }
        }
    }

    if let Some(clock) = crate::demo_clock::cli_clock() {
        if let Some(h) = harness.as_mut() {
            let result = log_on_demo_clock(&mut obd, out, &pids, seconds, every, &clock, Some(h));
            if result == 0
                && let Err(error) = h.finish()
            {
                say_err(&format!("{error}\n"));
                return 5;
            }
            return result;
        }
        return log_on_demo_clock(&mut obd, out, &pids, seconds, every, &clock, None);
    }

    let mut line = String::new();
    push_header(&mut line, &pids);
    let start = Instant::now();
    let end = seconds.map(|s| Duration::from_secs(s.max(0) as u64));
    let mut answered = start;
    let mut next = Duration::ZERO;
    loop {
        if let Err(error) = out.write_all(line.as_bytes()) {
            // The reader of the pipe has seen enough, for example `head`.
            if error.kind() == std::io::ErrorKind::BrokenPipe {
                return 0;
            }
            say_err(&format!("Writing failed: {error}\n"));
            return 5;
        }
        let wait = next.saturating_sub(start.elapsed());
        if end.is_some_and(|end| start.elapsed() + wait >= end) {
            return 0;
        }
        std::thread::sleep(wait);

        // The sleep can last longer than asked.
        let at = start.elapsed();
        if end.is_some_and(|end| at >= end) {
            return 0;
        }
        let clock = jiff::Timestamp::now();
        let values = obd.read_live_values(&pids);
        if !values.is_empty() {
            answered = Instant::now();
        } else if obd.elm().lost_reason().is_some() {
            return 5; // main prints the reason
        } else if answered.elapsed() >= SILENCE {
            say_err("No answer from the car for a minute, the log ends here.\n");
            return 5;
        }
        line.clear();
        let _ = write!(line, "{:.3},{clock:.3}", at.as_secs_f64());
        push_values(&mut line, &pids, &values);

        next += every;
        if next < start.elapsed() {
            next = start.elapsed();
        }
    }
}

/// `log` on the demo clock: lines are paced, `--seconds` and the silence
/// timeout are counted in run time, so the rate and idle setting decide how
/// long the log takes on the wall clock.
fn log_on_demo_clock(
    obd: &mut Obd2<'_>,
    out: &mut dyn Write,
    pids: &[i32],
    seconds: Option<i32>,
    every: Duration,
    clock: &caruspex_demo::DemoRunClock,
    mut harness: Option<&mut crate::demo_script::CliHarness>,
) -> i32 {
    let mut line = String::new();
    push_header(&mut line, pids);
    let every_ns = every.as_nanos().min(u128::from(u64::MAX)) as u64;
    let end_ns = seconds.map(|s| (s.max(0) as u64).saturating_mul(1_000_000_000));
    let silence_ns = SILENCE.as_secs() * 1_000_000_000;
    let mut answered_ns = clock.now_ns();
    let mut next_ns = 0u64;
    loop {
        if let Err(error) = out.write_all(line.as_bytes()) {
            if error.kind() == std::io::ErrorKind::BrokenPipe {
                return 0;
            }
            say_err(&format!("Writing failed: {error}\n"));
            return 5;
        }
        if end_ns.is_some_and(|end| next_ns >= end) {
            return finish_scripted_log(obd, harness.as_deref_mut(), end_ns);
        }
        let waited = match harness.as_deref_mut() {
            Some(h) => {
                h.next_poll_ns = next_ns;
                h.wait_until(obd, next_ns)
            }
            None => crate::demo_clock::wait_until_run_ns(clock, next_ns),
        };
        if let Err(error) = waited {
            say_err(&format!("{error}\n"));
            return 5;
        }
        let at_ns = clock.now_ns();
        if end_ns.is_some_and(|end| at_ns >= end) {
            return 0;
        }
        if harness.as_ref().is_some_and(|h| !h.can_poll()) {
            // The script stopped live values, disconnected, or pulled the cable.
            line.clear();
            answered_ns = clock.now_ns();
            next_ns = next_ns.saturating_add(every_ns);
            if next_ns < clock.now_ns() {
                next_ns = clock.now_ns();
            }
            continue;
        }
        let stamp = jiff::Timestamp::from_second(clock.calendar_unix_secs());
        let values = match harness.as_ref().and_then(|h| h.active_pids.as_deref()) {
            Some(active) => obd.read_live_values(active),
            None => obd.read_live_values(pids),
        };
        if !values.is_empty() {
            answered_ns = clock.now_ns();
        } else if obd.elm().lost_reason().is_some() {
            return 5;
        } else if clock.now_ns().saturating_sub(answered_ns) >= silence_ns {
            say_err("No answer from the car for a minute, the log ends here.\n");
            return 5;
        }
        if let Some(h) = harness.as_deref_mut() {
            h.next_poll_ns = next_ns.saturating_add(every_ns);
            if let Err(error) = h.start_processing() {
                say_err(&format!("{error}\n"));
                return 5;
            }
        }
        line.clear();
        let at_s = at_ns as f64 / 1e9;
        match stamp {
            Ok(t) => {
                let _ = write!(line, "{at_s:.3},{t:.3}");
            }
            Err(_) => {
                let _ = write!(line, "{at_s:.3},");
            }
        }
        push_values(&mut line, pids, &values);
        if let Some(h) = harness.as_deref_mut()
            && let Err(error) = h.finish_processing()
        {
            say_err(&format!("{error}\n"));
            return 5;
        }

        next_ns = next_ns.saturating_add(every_ns);
        if next_ns < clock.now_ns() {
            next_ns = clock.now_ns();
        }
    }
}

/// Runs script commands that fall between the last poll and the end of the log.
fn finish_scripted_log(
    obd: &mut Obd2<'_>,
    harness: Option<&mut crate::demo_script::CliHarness>,
    end_ns: Option<u64>,
) -> i32 {
    if let (Some(h), Some(end)) = (harness, end_ns)
        && h.has_script()
        && let Err(error) = h.wait_until(obd, end)
    {
        say_err(&format!("{error}\n"));
        return 5;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pids_are_hex_known_and_unique() {
        assert_eq!(parse_log_pids(""), Ok(LogPids::Usual));
        assert_eq!(parse_log_pids("ALL"), Ok(LogPids::All));
        assert_eq!(
            parse_log_pids("0C, 0x0d,0C,5"),
            Ok(LogPids::These(vec![0x0C, 0x0D, 0x05]))
        );
        for bad in ["zz", "0C,", "1FF", "00"] {
            assert!(parse_log_pids(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn cells_are_quoted_only_when_needed() {
        let mut line = String::new();
        push_text(&mut line, "plain");
        line.push(',');
        push_text(&mut line, "a, \"b\"");
        assert_eq!(line, "plain,\"a, \"\"b\"\"\"");
    }

    #[test]
    fn a_missing_value_leaves_its_cell_empty() {
        let mut line = String::new();
        push_values(&mut line, &[0x0C, 0x0D], &[]);
        assert_eq!(line, ",,\n");
    }
}
