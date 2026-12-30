//! What waits to be mailed, as files: nothing is lost when the program or
//! the mail server stops, and nothing grows without a limit.
//!
//! `mails/<time>-<number>-<problem>.txt` is a finished text, the same with
//! `-check.zip` the file of a whole car check. `problems/<problem>`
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
/// Files of a whole car check that wait at most, and that are taken in a day.
const MOST_FILES: usize = 20;
const FILES_PER_DAY: u32 = 40;
/// A number and its line end.
const NUMBER_LINE: u64 = 10;

/// Too much at the moment, or the disk does not take it.
#[derive(Debug, PartialEq)]
pub struct Busy;

#[derive(Default)]
struct Counts {
    hour: (u64, u32),
    day: (u64, u32),
    files: (u64, u32),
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

    fn take_file(&mut self, now: u64) -> bool {
        if self.files.0 != now / DAY {
            self.files = (now / DAY, 0);
        }
        let fine = self.files.1 < FILES_PER_DAY && self.take(now);
        self.files.1 += u32::from(fine);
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
    /// The file to attach, if it is one.
    pub fn file(&self) -> Option<(&Path, &str)> {
        let number = self.path.file_stem()?.to_str()?.get(13..22)?;
        (self.path.extension()? == "zip").then_some((&self.path, number))
    }

    pub fn text(&self) -> io::Result<String> {
        let Some((path, number)) = self.file() else {
            return fs::read_to_string(&self.path);
        };
        let size = fs::metadata(path)?.len().div_ceil(1024);
        Ok(format!(
            "number: {number}\nkind: check of the whole car\nsize: {size} KB\n\nThe file is from a stranger and was not opened here. In it: report.txt to read, report.json,\nand raw-log.jsonl to replay.\n"
        ))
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
        // Half files of a run that was stopped.
        for entry in fs::read_dir(dir.join("mails"))?.flatten() {
            if entry.path().extension().is_some_and(|e| e == "part") {
                let _ = fs::remove_file(entry.path());
            }
        }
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

    /// Keeps a file. `fill` writes it, and nothing of it stays if that fails
    /// or it is not one of the app.
    pub fn take_file(
        &self,
        number: &str,
        now: u64,
        fill: impl FnOnce(&mut fs::File) -> Result<(), u16>,
    ) -> Result<(), u16> {
        let path = self
            .dir
            .join("mails")
            .join(format!("{now:012}-{number}-check.zip"));
        let half = path.with_extension("part");
        let counts = self.lock();
        // The half ones count too, so the disk never holds more than this.
        let files = fs::read_dir(self.dir.join("mails"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().is_none_or(|x| x != "txt"))
            .count();
        if files >= MOST_FILES {
            return Err(503);
        }
        let mut file = fs::File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&half)
            .map_err(|e| {
                eprintln!("cannot write to the spool: {e}");
                503_u16
            })?;
        drop(counts);
        let kept = fill(&mut file).and_then(|()| {
            if !crate::file::is_check(&mut file) {
                return Err(422);
            }
            file.sync_all().map_err(|_| 503_u16)?;
            // Only a right file counts, so nobody uses the day up with rubbish.
            if !self.lock().take_file(now) {
                return Err(503);
            }
            fs::rename(&half, &path).map_err(|_| 503)
        });
        drop(file);
        if kept.is_err() {
            let _ = fs::remove_file(half);
        } else {
            let _counts = self.lock();
            self.news.notify_one();
        }
        kept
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
                matches!(path.extension()?.to_str()?, "txt" | "zip").then_some(Waiting {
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
    use crate::file::tests::{REAL, check_file};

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

    fn give(s: &Spool, number: &str, now: u64, bytes: &[u8]) -> Result<(), u16> {
        s.take_file(number, now, |file| file.write_all(bytes).map_err(|_| 503))
    }

    #[test]
    fn a_file_waits_like_a_text() {
        let s = spool("file");
        let good = check_file(&REAL, &[b'x'; 3000]);
        assert_eq!(give(&s, "AAAA-0000", NOW, &good), Ok(()));
        assert_eq!(give(&s, "AAAA-0001", NOW, b"PK\x03\x04 rubbish"), Err(422));
        assert_eq!(s.take_file("AAAA-0002", NOW, |_| Err(408)), Err(408));
        // Nothing half stays, also not from a run that was stopped.
        let files = || fs::read_dir(s.dir.join("mails")).unwrap().count();
        assert_eq!(files(), 1);
        fs::write(s.dir.join("mails").join("1-A-check.part"), "x").unwrap();
        let again = Spool::open(&s.dir).unwrap();
        assert_eq!(files(), 1);
        let waiting = again.waiting();
        let (path, number) = waiting[0].file().unwrap();
        assert_eq!((fs::read(path).unwrap(), number), (good, "AAAA-0000"));
        assert_eq!(waiting[0].problem, "check");
        let text = waiting[0].text().unwrap();
        assert!(
            text.contains("number: AAAA-0000\n") && text.contains("size: 10 KB\n"),
            "{text}"
        );
        assert_eq!(again.tidy(NOW + KEPT_FOR), None);
        assert_eq!(files(), 0);
    }

    #[test]
    fn files_are_limited_on_the_disk_and_in_a_day() {
        let s = spool("files");
        let good = check_file(&REAL, b"x");
        let mut taken = 0;
        // Past the limit of an hour, so only the ones for files count.
        for n in 0..60 {
            let now = NOW - NOW % DAY + n * HOUR / 4;
            match give(&s, &format!("AAAA-{n:04}"), now, &good) {
                Ok(()) => taken += 1,
                Err(e) => assert_eq!(e, 503),
            }
            if n == 30 {
                assert_eq!(taken, MOST_FILES);
                s.waiting().iter().for_each(Waiting::done);
            }
            if n == 52 {
                s.waiting().iter().for_each(Waiting::done);
            }
        }
        assert_eq!(taken, FILES_PER_DAY as usize);
        // Reports still come through.
        assert_eq!(s.take(&report(""), "BBBB-0000", NOW), Ok(()));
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
