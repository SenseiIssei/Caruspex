//! The log file the user can switch on in the settings. With the raw log a
//! long drive writes megabytes, and it is appended to at every start, so it
//! has a limit: a full file becomes "name.previous.log", the one before that
//! goes, and at most twice [`MOST`] stay on the disk.

use std::fs::{File, OpenOptions};
use std::io::{Read, Result, Write};
use std::path::{Path, PathBuf};

use crate::texts::mw;

const MOST: u64 = 20 * 1024 * 1024;

pub struct LogFile {
    path: PathBuf,
    file: Option<File>,
    size: u64,
    most: u64,
}

const BEGIN: &str = "\n=== Caruspex, ";

/// Where the full file goes. A file of that name that is not an old log
/// belongs to the user and stays: then the next number.
fn previous(path: &Path) -> PathBuf {
    let named = |n: u32| {
        let mut end = String::from("previous");
        if n > 1 {
            end.push_str(&n.to_string());
        }
        if let Some(extension) = path.extension() {
            end.push('.');
            end.push_str(&extension.to_string_lossy());
        }
        path.with_extension(end)
    };
    let mut n = 1;
    while named(n).exists() && !is_a_log(&named(n)) {
        n += 1;
    }
    named(n)
}

fn is_a_log(path: &Path) -> bool {
    let mut begin = [0; BEGIN.len()];
    File::open(path)
        .and_then(|mut file| file.read_exact(&mut begin))
        .is_ok_and(|()| begin == *BEGIN.as_bytes())
}

impl LogFile {
    pub fn open(path: PathBuf) -> Result<Self> {
        Self::open_with(path, MOST)
    }

    fn open_with(path: PathBuf, most: u64) -> Result<Self> {
        let mut log = Self {
            path,
            file: None,
            size: 0,
            most,
        };
        log.begin()?;
        Ok(log)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn begin(&mut self) -> Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        self.size = file.metadata()?.len();
        // Everything as the car said it, so nobody posts it unawares.
        let header = format!(
            "{BEGIN}{} ===\n{}\n",
            jiff::ZonedDateTime::now().strftime("%d.%m.%Y %H:%M"),
            mw(
                "Diese Datei ist nur für dich: Sie enthält alles, auch die Fahrgestellnummer. Zum Weitergeben nimm \"Problem melden\" in der App.",
                "This file is for you only: it holds everything, also the VIN. To pass something on, use \"Report a problem\" in the app.",
            )
        );
        self.size += header.len() as u64;
        let _ = file.write_all(header.as_bytes());
        self.file = Some(file);
        Ok(())
    }

    /// One line with the time in front, like in the window.
    pub fn write(&mut self, line: &str) {
        if self.size >= self.most {
            // Closed first: Windows renames no open file.
            self.file = None;
            let moved = std::fs::rename(&self.path, previous(&self.path));
            if self.begin().is_err() {
                self.size = 0;
            }
            if moved.is_err() {
                // Somebody else holds it. Not again with every line.
                self.size = 0;
            }
        }
        let Some(file) = &mut self.file else {
            return;
        };
        let stamped = format!(
            "{}  {line}\n",
            jiff::ZonedDateTime::now().strftime("%H:%M:%S")
        );
        self.size += stamped.len() as u64;
        let _ = file.write_all(stamped.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_of_the_user_is_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("caruspex-log-user-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let theirs = dir.join("car.previous.log");
        std::fs::write(&theirs, "a list of my own").unwrap();
        let mut log = LogFile::open_with(dir.join("car.log"), 1024).unwrap();
        for n in 0..200 {
            log.write(&format!("line {n}"));
        }
        assert_eq!(
            std::fs::read_to_string(&theirs).unwrap(),
            "a list of my own"
        );
        assert!(is_a_log(&dir.join("car.previous2.log")));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3);
        drop(log);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn it_does_not_grow_without_end() {
        let dir = std::env::temp_dir().join(format!("caruspex-log-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("car.log");
        let mut log = LogFile::open_with(path.clone(), 4096).unwrap();
        for n in 0..1000 {
            log.write(&format!("line {n}"));
        }
        let text = |path: &Path| std::fs::read_to_string(path).unwrap();
        let (now, before) = (text(&path), text(&dir.join("car.previous.log")));
        assert!(now.len() < 4200 && before.len() < 4200);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        // Nothing is missing between the two, and both say what they are.
        assert!(now.ends_with("line 999\n"));
        let last = |text: &str| -> usize {
            let line = text.lines().last().unwrap();
            line.rsplit(' ').next().unwrap().parse().unwrap()
        };
        assert!(now.contains(&format!("line {}\n", last(&before) + 1)));
        for text in [&now, &before] {
            assert!(text.starts_with(BEGIN));
        }
        // The next start goes on with what is there.
        drop(log);
        let size = text(&path).len();
        let log = LogFile::open_with(path.clone(), 4096).unwrap();
        assert!(log.size > size as u64);
        drop(log);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
