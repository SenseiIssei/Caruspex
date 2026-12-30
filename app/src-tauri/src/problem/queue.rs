// The reports on this device: the ones released for sending that wait for
// the internet, and the numbers of the ones that were sent ("My reports").
// One small folder, bounded in every direction; nothing gets into it that
// was not cleaned and released before.
use std::fs;
use std::io;
use std::path::PathBuf;

use caruspex_record::REPORT_BYTES;
use serde::{Deserialize, Serialize};

/// Reports that wait, and for how long.
const WAITING: usize = 10;
const DAYS: u64 = 30;
/// Numbers of sent reports that are kept.
const SENT: usize = 50;
const SENT_FILE: &str = "sent.json";
/// A file that is being written.
const PART: &str = "part";
const AUTOMATIC: &str = "-auto.json";

/// A report that waits. `id` is its file name.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Waiting {
    pub id: String,
    /// Seconds since 1970.
    pub when: u64,
    pub automatic: bool,
}

/// A report the receiver took.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Sent {
    pub number: String,
    pub when: u64,
    /// The first line of the error, to tell them apart.
    pub title: String,
}

pub(crate) struct Queue {
    pub dir: PathBuf,
}

/// "1798034400-2-auto.json" to when it was put there; None for any other file.
fn when_of(name: &str) -> Option<u64> {
    let (when, rest) = name.strip_suffix(".json")?.split_once('-')?;
    let rest = rest.strip_suffix("-auto").unwrap_or(rest);
    rest.parse::<u32>().ok()?;
    when.parse().ok()
}

/// Whether a file of this name in the folder is one of the queue.
pub(crate) fn is_ours(name: &str) -> bool {
    when_of(name).is_some() || name == SENT_FILE || name == PART || super::check::is_ours(name)
}

impl Queue {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// The names of the waiting reports, oldest first.
    fn names(&self) -> Vec<(u64, String)> {
        let mut names: Vec<(u64, String)> = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter_map(|name| Some((when_of(&name)?, name)))
            .collect();
        names.sort();
        names
    }

    /// Puts a released report into the queue and returns its id. The oldest
    /// one makes room when it is full; the same report waits only once.
    pub(crate) fn put(&self, body: &str, automatic: bool, now: u64) -> io::Result<String> {
        if body.len() > REPORT_BYTES {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let waiting = self.waiting(now);
        if let Some(same) = waiting
            .iter()
            .find(|w| self.read(&w.id).as_deref() == Some(body))
        {
            return Ok(same.id.clone());
        }
        for old in waiting.iter().rev().skip(WAITING - 1) {
            self.remove(&old.id);
        }
        fs::create_dir_all(&self.dir)?;
        let end = if automatic { AUTOMATIC } else { ".json" };
        let id = (1..1000)
            .map(|n| format!("{now}-{n}{end}"))
            .find(|id| !self.dir.join(id).exists())
            .ok_or(io::ErrorKind::AlreadyExists)?;
        self.write(&id, body)?;
        Ok(id)
    }

    /// The whole file or none: a half one would be sent as it is.
    fn write(&self, name: &str, text: &str) -> io::Result<()> {
        let part = self.dir.join(PART);
        fs::write(&part, text)?;
        fs::rename(&part, self.dir.join(name))
    }

    /// What waits, oldest first. Reports past their time go here.
    pub(crate) fn waiting(&self, now: u64) -> Vec<Waiting> {
        let mut waiting = Vec::new();
        for (when, id) in self.names() {
            // Also one from the future: the clock was wrong, and it would
            // never get old.
            if now.abs_diff(when) > DAYS * 24 * 60 * 60 {
                self.remove(&id);
                continue;
            }
            let automatic = id.ends_with(AUTOMATIC);
            waiting.push(Waiting {
                id,
                when,
                automatic,
            });
        }
        waiting
    }

    /// The text of a waiting report. A damaged file is thrown away.
    pub(crate) fn read(&self, id: &str) -> Option<String> {
        when_of(id)?;
        let path = self.dir.join(id);
        let small = fs::metadata(&path).ok()?.len() <= REPORT_BYTES as u64;
        let text = small
            .then(|| fs::read_to_string(&path).ok())
            .flatten()
            .filter(|text| {
                serde_json::from_str::<serde_json::Value>(text)
                    .is_ok_and(|v| v["format"] == "caruspex-report")
            });
        if text.is_none() {
            self.remove(id);
        }
        text
    }

    /// Takes a report out of the queue. Only names the queue gave.
    pub(crate) fn remove(&self, id: &str) {
        if when_of(id).is_some() {
            let _ = fs::remove_file(self.dir.join(id));
        }
    }

    /// Everything that waits, or only what was released by the setting for
    /// automatic reports.
    pub(crate) fn clear(&self, only_automatic: bool) {
        for (_, id) in self.names() {
            if !only_automatic || id.ends_with(AUTOMATIC) {
                self.remove(&id);
            }
        }
    }

    /// The sent reports, newest first.
    pub(crate) fn sent(&self) -> Vec<Sent> {
        fs::read_to_string(self.dir.join(SENT_FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub(crate) fn add_sent(&self, number: String, title: String, now: u64) {
        let mut sent = self.sent();
        sent.insert(
            0,
            Sent {
                number,
                when: now,
                title,
            },
        );
        sent.truncate(SENT);
        if let Ok(text) = serde_json::to_string(&sent) {
            let _ = fs::create_dir_all(&self.dir);
            let _ = self.write(SENT_FILE, &text);
        }
    }

    pub(crate) fn forget_sent(&self) {
        let _ = fs::remove_file(self.dir.join(SENT_FILE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 24 * 60 * 60;
    const NOW: u64 = 1_798_000_000;

    fn queue(name: &str) -> Queue {
        let dir =
            std::env::temp_dir().join(format!("caruspex-problem-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Queue::new(dir)
    }

    fn body(text: &str) -> String {
        format!(r#"{{"format":"caruspex-report","error":"{text}"}}"#)
    }

    #[test]
    fn keeps_the_newest_ten() {
        let q = queue("ten");
        for n in 0..13 {
            q.put(&body(&n.to_string()), false, NOW + n).unwrap();
        }
        let waiting = q.waiting(NOW + 20);
        assert_eq!(waiting.len(), 10);
        assert_eq!(q.read(&waiting[0].id).unwrap(), body("3"));
        assert_eq!(q.read(&waiting[9].id).unwrap(), body("12"));
    }

    #[test]
    fn the_same_report_waits_once() {
        let q = queue("same");
        let first = q.put(&body("a"), true, NOW).unwrap();
        assert_eq!(q.put(&body("a"), true, NOW + 5).unwrap(), first);
        assert_ne!(q.put(&body("b"), true, NOW).unwrap(), first);
        assert_eq!(q.waiting(NOW).len(), 2);
    }

    #[test]
    fn old_ones_go() {
        let q = queue("old");
        q.put(&body("a"), false, NOW).unwrap();
        assert_eq!(q.waiting(NOW + 30 * DAY).len(), 1);
        assert_eq!(q.waiting(NOW + 30 * DAY + 1).len(), 0);
        // A clock that was far ahead must not keep a report for ever.
        q.put(&body("a"), false, NOW + 400 * DAY).unwrap();
        assert_eq!(q.waiting(NOW).len(), 0);
    }

    #[test]
    fn damaged_and_foreign_files() {
        let q = queue("damaged");
        let id = q.put(&body("a"), false, NOW).unwrap();
        fs::write(q.dir.join(&id), "{\"format\":").unwrap();
        fs::write(q.dir.join("notes.txt"), "mine").unwrap();
        assert_eq!(q.read(&id), None);
        assert!(q.waiting(NOW).is_empty());
        assert!(q.put(&"x".repeat(REPORT_BYTES + 1), false, NOW).is_err());
        // Names that the queue did not give do nothing.
        q.remove("notes.txt");
        q.remove("../notes.txt");
        q.clear(false);
        assert!(q.dir.join("notes.txt").exists());
        assert_eq!(q.read("../1-1.json"), None);
    }

    #[test]
    fn switching_off_takes_only_the_automatic_ones() {
        let q = queue("auto");
        q.put(&body("a"), true, NOW).unwrap();
        let mine = q.put(&body("b"), false, NOW).unwrap();
        q.clear(true);
        let left = q.waiting(NOW);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, mine);
        assert!(!left[0].automatic);
    }

    #[test]
    fn remembers_fifty_numbers() {
        let q = queue("sent");
        assert!(q.sent().is_empty());
        for n in 0..60 {
            q.add_sent(format!("N{n}"), "No answer".into(), NOW + n);
        }
        let sent = q.sent();
        assert_eq!(sent.len(), 50);
        assert_eq!(sent[0].number, "N59");
        // The list is no report.
        assert!(q.waiting(NOW).is_empty());
        q.forget_sent();
        assert!(q.sent().is_empty());
        fs::write(q.dir.join(SENT_FILE), "broken").unwrap();
        assert!(q.sent().is_empty());
    }
}
