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
    if let Some(clock) = crate::demo_clock::cli_clock() {
        let every_ns = every.as_nanos().min(u128::from(u64::MAX)) as u64;
        let mut state = DemoLog {
            out,
            wanted,
            answered_ns: clock.now_ns(),
            clock,
            pids: None,
            every_ns,
            end_ns: seconds.map(|s| (s.max(0) as u64).saturating_mul(1_000_000_000)),
            next_ns: 0,
            line: String::new(),
            exit: None,
            fast_polled: false,
            last_fast_poll: None,
        };
        if let Some(h) = harness.as_mut() {
            let started = {
                let mut polls = crate::demo_script::PollContext {
                    logger: Some(&mut state),
                };
                h.start(&mut obd, &mut polls)
            };
            if let Err(error) = started {
                if let Some(code) = state.exit {
                    return code;
                }
                say_err(&format!("{error}\n"));
                return 5;
            }
        }
        if let Err(code) = state.initialize(&mut obd, harness.as_ref()) {
            return code;
        }
        let result = state.run(&mut obd, harness.as_mut());
        if result == 0
            && let Some(h) = harness.as_ref()
            && let Err(error) = h.finish()
        {
            say_err(&format!("{error}\n"));
            return 5;
        }
        return result;
    }

    if let Some(h) = harness.as_mut()
        && let Err(error) = h.start(&mut obd, &mut crate::demo_script::PollContext::default())
    {
        say_err(&format!("{error}\n"));
        return 5;
    }
    let pids = match choose_pids(&mut obd, harness.as_ref(), wanted) {
        Ok(pids) => pids,
        Err(code) => return code,
    };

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

fn choose_pids(
    obd: &mut Obd2<'_>,
    harness: Option<&crate::demo_script::CliHarness>,
    wanted: &LogPids,
) -> Result<Vec<i32>, i32> {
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
    if let Some(h) = harness {
        let requested = h.script_live_pids();
        if !requested.is_empty() && matches!(wanted, LogPids::Usual) {
            // Without --pids, the values named by the script define the columns.
            pids = requested.iter().copied().filter(listed).collect();
        }
    }
    if pids.is_empty() {
        say_err("The car offers none of these values.\n");
        return Err(4);
    }
    if let Some(h) = harness {
        for &pid in h.script_live_pids() {
            if !pids.contains(&pid) {
                say_err(&format!(
                    "demo script: start_live requests {pid:02X}, which is not a column of this log\n"
                ));
                return Err(2);
            }
        }
    }

    Ok(pids)
}

/// `log` on the demo clock: lines are paced, `--seconds` and the silence
/// timeout are counted in run time, so the rate and idle setting decide how
/// long the log takes on the wall clock.
struct DemoLog<'a> {
    out: &'a mut dyn Write,
    wanted: &'a LogPids,
    clock: caruspex_demo::DemoRunClock,
    pids: Option<Vec<i32>>,
    every_ns: u64,
    end_ns: Option<u64>,
    answered_ns: u64,
    next_ns: u64,
    line: String,
    exit: Option<i32>,
    fast_polled: bool,
    last_fast_poll: Option<u64>,
}

impl DemoLog<'_> {
    fn initialize(
        &mut self,
        obd: &mut Obd2<'_>,
        harness: Option<&crate::demo_script::CliHarness>,
    ) -> Result<(), i32> {
        if self.pids.is_none() {
            let pids = choose_pids(obd, harness, self.wanted)?;
            push_header(&mut self.line, &pids);
            self.pids = Some(pids);
            self.answered_ns = self.clock.now_ns();
        }
        Ok(())
    }

    fn write_line(&mut self) -> Result<(), i32> {
        if let Err(error) = self.out.write_all(self.line.as_bytes()) {
            if error.kind() == std::io::ErrorKind::BrokenPipe {
                return Err(0);
            }
            say_err(&format!("Writing failed: {error}\n"));
            return Err(5);
        }
        self.line.clear();
        Ok(())
    }

    fn advance_schedule(&mut self) {
        self.next_ns = self.next_ns.saturating_add(self.every_ns);
        if self.next_ns < self.clock.now_ns() {
            self.next_ns = self.clock.now_ns();
        }
    }

    fn poll_at(
        &mut self,
        obd: &mut Obd2<'_>,
        mut harness: Option<&mut crate::demo_script::CliHarness>,
        at_ns: u64,
    ) -> Result<(), i32> {
        let clock = self.clock.clone();
        let silence_ns = SILENCE.as_secs() * 1_000_000_000;
        if harness.as_ref().is_some_and(|h| !h.can_poll()) {
            // The script stopped live values, disconnected, or pulled the cable.
            self.line.clear();
            self.answered_ns = clock.now_ns();
            self.advance_schedule();
            return Ok(());
        }
        let stamp = jiff::Timestamp::from_second(clock.calendar_unix_secs());
        let values = match harness.as_ref().and_then(|h| h.active_pids.as_deref()) {
            Some(active) => obd.read_live_values(active),
            None => obd.read_live_values(self.pids.as_deref().ok_or(5)?),
        };
        if !values.is_empty() {
            self.answered_ns = clock.now_ns();
        } else if obd.elm().lost_reason().is_some() {
            return Err(5);
        } else if clock.now_ns().saturating_sub(self.answered_ns) >= silence_ns {
            say_err("No answer from the car for a minute, the log ends here.\n");
            return Err(5);
        }
        if let Some(h) = harness.as_deref_mut() {
            h.next_poll_ns = self.next_ns.saturating_add(self.every_ns);
            if let Err(error) = h.start_processing() {
                say_err(&format!("{error}\n"));
                return Err(5);
            }
        }
        self.line.clear();
        let at_s = at_ns as f64 / 1e9;
        match stamp {
            Ok(t) => {
                let _ = write!(self.line, "{at_s:.3},{t:.3}");
            }
            Err(_) => {
                let _ = write!(self.line, "{at_s:.3},");
            }
        }
        push_values(&mut self.line, self.pids.as_deref().ok_or(5)?, &values);
        if let Some(h) = harness.as_deref_mut()
            && let Err(error) = h.finish_processing()
        {
            say_err(&format!("{error}\n"));
            return Err(5);
        }

        self.advance_schedule();
        Ok(())
    }

    fn run(
        &mut self,
        obd: &mut Obd2<'_>,
        mut harness: Option<&mut crate::demo_script::CliHarness>,
    ) -> i32 {
        self.fast_polled = false;
        loop {
            if let Err(code) = self.write_line() {
                return code;
            }
            if self.end_ns.is_some_and(|end| self.next_ns >= end) {
                let end = self.end_ns;
                return self.finish_scripted_log(obd, harness, end);
            }
            if let Some(h) = harness.as_deref_mut() {
                h.next_poll_ns = self.next_ns;
                let next = self.next_ns;
                let waited = {
                    let mut polls = crate::demo_script::PollContext {
                        logger: Some(&mut *self),
                    };
                    h.wait_until(obd, next, &mut polls)
                };
                if let Some(code) = self.exit {
                    return code;
                }
                if let Err(error) = waited {
                    say_err(&format!("{error}\n"));
                    return 5;
                }
            } else if let Err(error) =
                crate::demo_clock::wait_until_run_ns(&self.clock, self.next_ns)
            {
                say_err(&format!("{error}\n"));
                return 5;
            }
            let at_ns = self.clock.now_ns();
            if self.end_ns.is_some_and(|end| at_ns >= end) {
                return 0;
            }
            if std::mem::take(&mut self.fast_polled) && at_ns < self.next_ns {
                continue;
            }
            if let Err(code) = self.poll_at(obd, harness.as_deref_mut(), at_ns) {
                return code;
            }
        }
    }

    /// Runs script commands that fall between the last poll and the end of the log.
    fn finish_scripted_log(
        &mut self,
        obd: &mut Obd2<'_>,
        harness: Option<&mut crate::demo_script::CliHarness>,
        end_ns: Option<u64>,
    ) -> i32 {
        if let (Some(h), Some(end)) = (harness, end_ns)
            && h.has_script()
        {
            let result = {
                let mut polls = crate::demo_script::PollContext {
                    logger: Some(&mut *self),
                };
                h.wait_until(obd, end, &mut polls)
            };
            if let Some(code) = self.exit {
                return code;
            }
            if let Err(error) = result {
                say_err(&format!("{error}\n"));
                return 5;
            }
        }
        0
    }

    fn stop(&mut self, code: i32) -> String {
        self.exit = Some(code);
        format!("log stopped with exit code {code}")
    }
}

impl crate::demo_script::LogPolls for DemoLog<'_> {
    fn prepare(
        &mut self,
        obd: &mut Obd2<'_>,
        harness: &crate::demo_script::CliHarness,
    ) -> Result<(), String> {
        match self.initialize(obd, Some(harness)) {
            Ok(()) => Ok(()),
            Err(code) => Err(self.stop(code)),
        }
    }

    fn next_poll(&self) -> Option<u64> {
        let now = self.clock.now_ns();
        if self
            .end_ns
            .is_some_and(|end| self.next_ns >= end || now >= end)
        {
            return None;
        }
        // Without an interval the log polls without waiting; in a fast
        // forward it polls once at each run time the clock stops at.
        if self.every_ns == 0 && self.last_fast_poll == Some(now) {
            return None;
        }
        Some(self.next_ns)
    }

    fn poll(
        &mut self,
        obd: &mut Obd2<'_>,
        harness: &mut crate::demo_script::CliHarness,
    ) -> Result<(), String> {
        let result = (|| {
            self.write_line()?;
            let at_ns = self.clock.now_ns();
            self.poll_at(obd, Some(&mut *harness), at_ns)?;
            self.write_line()
        })();
        if let Err(code) = result {
            return Err(self.stop(code));
        }
        harness.next_poll_ns = self.next_ns;
        self.fast_polled = true;
        self.last_fast_poll = Some(self.clock.now_ns());
        Ok(())
    }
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
