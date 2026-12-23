//! What waits to be mailed, as files: nothing is lost when the program or
//! the mail server stops, and nothing grows without a limit.
//!
//! `mails/<time>-<number>-<problem>.txt` is a finished text. `problems/<problem>`
//! says that this problem was mailed within the last day; it holds the time
//! and the numbers of the same reports that came after it. They are sent as
//! one mail when the day is over.
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::report::Report;

const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;
/// Texts that are written in an hour and in a day, whoever sends them.
const PER_HOUR: u32 = 30;
const PER_DAY: u32 = 200;
/// Texts that wait at most, and for how long.
const MOST_WAITING: usize = 300;
const KEPT_FOR: u64 = 30 * DAY;
/// Same reports counted for a problem in a day.
const MOST_SAME: u64 = 2000;
/// A number and its line end.
const NUMBER_LINE: u64 = 10;

/// Too much at the moment, or the disk does not take it.
#[derive(Debug, PartialEq)]
pub struct Busy;

#[derive(Default)]
struct Counts {
    hour: (u64, u32),
    day: (u64, u32),
}

impl Counts {
    fn take(&mut self, now: u64) -> bool {
        for (slot, length) in [(&mut self.hour, HOUR), (&mut self.day, DAY)] {
            if slot.0 != now / length {
                *slot = (now / length, 0);
            }
        }
        let fine = self.hour.1 < PER_HOUR && self.day.1 < PER_DAY;
        if fine {
            self.hour.1 += 1;
            self.day.1 += 1;
        }
        fine
    }
}

pub struct Spool {
    dir: PathBuf,
    counts: Mutex<Counts>,
    news: Condvar,
}

/// A text that waits.
pub struct Waiting {
    path: PathBuf,
    since: u64,
    pub problem: String,
}

impl Waiting {
    pub fn text(&self) -> io::Result<String> {
        fs::read_to_string(&self.path)
    }

    pub fn done(&self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Written under another name first, so a half written file is never read.
fn write(path: &Path, text: &str) -> io::Result<()> {
    let half = path.with_extension("part");
    let mut file = fs::File::create(&half)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(half, path)
}

impl Spool {
    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir.join("mails"))?;
        fs::create_dir_all(dir.join("problems"))?;
        Ok(Self {
            dir: dir.to_path_buf(),
            counts: Mutex::default(),
            news: Condvar::new(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn problem(&self, problem: &str) -> PathBuf {
        self.dir.join("problems").join(problem)
    }

    /// Keeps the report, or counts it if the same came today already.
    pub fn take(&self, report: &Report, number: &str, now: u64) -> Result<(), Busy> {
        let problem = report.fingerprint();
        let file = self.problem(&problem);
        let mut counts = self.lock();
        let known = file.exists();
        if known && !report.is_personal() {
            let size = fs::metadata(&file).map_err(|_| Busy)?.len();
            if size > MOST_SAME * NUMBER_LINE {
                return Err(Busy);
            }
            let mut file = fs::OpenOptions::new().append(true).open(file);
            return match &mut file {
                Ok(file) => writeln!(file, "{number}").map_err(|_| Busy),
                Err(_) => Err(Busy),
            };
        }
        if self.waiting().len() >= MOST_WAITING || !counts.take(now) {
            return Err(Busy);
        }
        self.put(&report.text(number), number, &problem, now)?;
        if !known {
            write(&file, &format!("{now}\n")).map_err(|_| Busy)?;
        }
        drop(counts);
        self.news.notify_one();
        Ok(())
    }

    fn put(&self, text: &str, number: &str, problem: &str, now: u64) -> Result<(), Busy> {
        let name = format!("{now:012}-{number}-{problem}.txt");
        write(&self.dir.join("mails").join(name), text).map_err(|e| {
            eprintln!("cannot write to the spool: {e}");
            Busy
        })
    }

    /// What waits, oldest first.
    pub fn waiting(&self) -> Vec<Waiting> {
        let mut found: Vec<Waiting> = fs::read_dir(self.dir.join("mails"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let name = path.file_stem()?.to_str()?;
                let since = name.split('-').next()?.parse().ok()?;
                let problem = name.rsplit('-').next()?.to_string();
                (path.extension()? == "txt").then_some(Waiting {
                    path,
                    since,
                    problem,
                })
            })
            .collect();
        found.sort_by(|a, b| a.path.cmp(&b.path));
        found
    }

    /// Ends the problems whose day is over and drops what is too old.
    /// Returns how long nothing of this is to be done, None: for ever.
    pub fn tidy(&self, now: u64) -> Option<Duration> {
        let _counts = self.lock();
        let mut next: Option<u64> = None;
        let mut due = |at: u64| next = Some(next.map_or(at, |n| n.min(at)));
        for entry in fs::read_dir(self.dir.join("problems"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            let text = fs::read_to_string(&path).unwrap_or_default();
            let mut lines = text.lines();
            let since: u64 = lines.next().and_then(|l| l.parse().ok()).unwrap_or(0);
            if now < since + DAY {
                due(since + DAY);
                continue;
            }
            let numbers: Vec<&str> = lines.collect();
            let problem = entry.file_name().to_string_lossy().into_owned();
            if let Some(first) = numbers.first() {
                let text = format!(
                    "The same problem was reported {} more times within a day.\nproblem: {problem}\nnumbers: {}\n",
                    numbers.len(),
                    numbers.join(" ")
                );
                if self.put(&text, first, &problem, now).is_err() {
                    due(now + HOUR);
                    continue;
                }
            }
            let _ = fs::remove_file(path);
        }
        for old in self.waiting() {
            if now >= old.since + KEPT_FOR {
                old.done();
            } else {
                due(old.since + KEPT_FOR);
            }
        }
        next.map(|at| Duration::from_secs(at.saturating_sub(now)))
    }

    /// Sleeps until a report comes or the time is over.
    pub fn sleep(&self, most: Option<Duration>) {
        let counts = self.lock();
        match most {
            Some(most) => drop(self.news.wait_timeout(counts, most)),
            None => drop(self.news.wait(counts)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_800_000_000;

    fn spool(name: &str) -> Spool {
        let dir =
            std::env::temp_dir().join(format!("caruspex-spool-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Spool::open(&dir).expect("a folder")
    }

    fn report(more: &str) -> Report {
        let json = format!(
            r#"{{"format":"caruspex-report","version":1,"kind":"connect","app":"0.31.0"{more}}}"#
        );
        Report::parse(json.as_bytes()).expect("a report")
    }

    #[test]
    fn the_same_problem_becomes_one_mail_with_a_count() {
        let s = spool("same");
        for n in 0..5 {
            assert_eq!(s.take(&report(""), &format!("AAAA-000{n}"), NOW), Ok(()));
        }
        assert_eq!(s.waiting().len(), 1);
        // Somebody wrote something: that is never only counted.
        assert_eq!(
            s.take(&report(r#","words":"It stops""#), "BBBB-0000", NOW + 1),
            Ok(())
        );
        assert_eq!(s.waiting().len(), 2);
        assert_eq!(s.tidy(NOW + 10), Some(Duration::from_secs(DAY - 10)));
        assert_eq!(s.waiting().len(), 2);
        s.tidy(NOW + DAY);
        let mails = s.waiting();
        let last = mails[2].text().unwrap();
        assert!(
            last.contains("4 more times") && last.contains("AAAA-0004"),
            "{last}"
        );
        // The next one is a new problem again.
        assert_eq!(s.take(&report(""), "CCCC-0000", NOW + DAY), Ok(()));
        assert_eq!(s.waiting().len(), 4);
    }

    #[test]
    fn limits() {
        let s = spool("limits");
        let send = |n: u32, now: u64| {
            s.take(
                &report(&format!(r#","error":"{}""#, "x".repeat(n as usize))),
                "AAAA-0000",
                now,
            )
        };
        for n in 0..PER_HOUR {
            assert_eq!(send(n, NOW), Ok(()), "{n}");
        }
        assert_eq!(send(99, NOW), Err(Busy));
        // The same again costs no mail and is still counted.
        assert_eq!(send(0, NOW), Ok(()));
        assert_eq!(send(99, NOW + HOUR), Ok(()));
    }

    #[test]
    fn nothing_stays_for_ever() {
        let s = spool("old");
        s.take(&report(""), "AAAA-0000", NOW).unwrap();
        s.tidy(NOW + KEPT_FOR - 1);
        assert_eq!(s.waiting().len(), 1);
        assert_eq!(s.tidy(NOW + KEPT_FOR), None);
        assert!(s.waiting().is_empty());
    }

    #[test]
    fn a_restart_loses_nothing() {
        let s = spool("restart");
        s.take(&report(""), "AAAA-0000", NOW).unwrap();
        let again = Spool::open(&s.dir).unwrap();
        assert_eq!(again.waiting()[0].problem, report("").fingerprint());
        again.take(&report(""), "AAAA-0001", NOW + 5).unwrap();
        assert_eq!(again.waiting().len(), 1);
    }
}
