//! The way over which `caruspex_cli mcp` asks the running app: a named pipe
//! on Windows, a Unix socket elsewhere. No network port, and only programs
//! of the same user on this computer get in.
//!
//! One [`Door`] serves one visitor at a time. Its thread sleeps in the
//! operating system until a visitor comes, a line arrives or somebody calls
//! a [`Waker`]; nothing is asked in a circle. If the rights of the door are
//! not exactly the wanted ones, it does not open: there is no second, weaker
//! way.
#![deny(unsafe_code)]
#![cfg(any(windows, unix))]

use std::path::PathBuf;
use std::time::Duration;

#[cfg(unix)]
#[path = "unix.rs"]
#[allow(unsafe_code)]
mod system;
#[cfg(windows)]
#[path = "windows.rs"]
#[allow(unsafe_code)]
mod system;

pub use system::{Channel, Door, Waker, visit};

/// The longest a visitor waits while the door serves somebody else.
const BUSY_WAIT: Duration = Duration::from_millis(1500);

/// What waiting on a [`Channel`] brought.
#[derive(Debug, PartialEq, Eq)]
pub enum Heard {
    /// A whole line, without its end.
    Line(Vec<u8>),
    /// Longer than allowed. The rest of it is still in the way, so the
    /// channel is of no more use.
    TooLong,
    /// The other side is gone.
    Gone,
    /// Somebody called the [`Waker`].
    Woken,
    /// Nothing came in the given time.
    Late,
}

/// Why a [`Door`] does not open.
#[derive(Debug)]
pub enum Closed {
    /// Another Caruspex of this user holds it.
    InUse,
    /// The way to the socket is longer than the system allows.
    PathTooLong(PathBuf),
    /// Others could get in, so nobody does.
    Rights(String),
    System(std::io::Error),
}

impl From<std::io::Error> for Closed {
    fn from(error: std::io::Error) -> Self {
        Self::System(error)
    }
}

/// Why a visit did not work.
#[derive(Debug)]
pub enum NoVisit {
    /// Nobody opened the door.
    Nobody,
    /// Another program is being served.
    Busy,
    /// Somebody opened it, but not a program of this user.
    Stranger,
    System(std::io::Error),
}

/// Where the door is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Windows: a part of the pipe's name, next to the user's id.
    #[cfg(windows)]
    name: String,
    /// The folder of the socket, for the socket alone.
    #[cfg(unix)]
    folder: PathBuf,
}

fn variable(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

impl Place {
    /// The place both programs know. A run with a profile folder of its own
    /// (`CARUSPEX_PROFILE_DIR`) has a door of its own, too.
    pub fn standard() -> Option<Self> {
        if let Some(profile) = variable("CARUSPEX_PROFILE_DIR") {
            return Some(Self::of_profile(&profile));
        }
        #[cfg(windows)]
        return Some(Self { name: "app".into() });
        #[cfg(unix)]
        {
            let runtime = variable("XDG_RUNTIME_DIR")
                .filter(|d| d.is_dir())
                .map(|d| d.join("caruspex-ai"));
            let data = || {
                let home = variable("HOME")?;
                Some(if cfg!(target_os = "macos") {
                    home.join("Library/Application Support/Caruspex/ai")
                } else {
                    variable("XDG_DATA_HOME")
                        .unwrap_or_else(|| home.join(".local/share"))
                        .join("Caruspex/ai")
                })
            };
            Some(Self {
                folder: runtime.or_else(data)?,
            })
        }
    }

    pub fn of_profile(profile: &std::path::Path) -> Self {
        #[cfg(windows)]
        {
            // FNV-1a: the same in both programs, whatever compiler built them.
            let hash = profile
                .to_string_lossy()
                .bytes()
                .fold(0xCBF2_9CE4_8422_2325_u64, |h, b| {
                    (h ^ u64::from(b)).wrapping_mul(0x100_0000_01B3)
                });
            Self {
                name: format!("profile-{hash:016x}"),
            }
        }
        #[cfg(unix)]
        Self {
            folder: profile.join("ai"),
        }
    }

    /// The folder that stays on the disk; `None` where nothing does.
    pub fn folder(&self) -> Option<&std::path::Path> {
        #[cfg(windows)]
        return None;
        #[cfg(unix)]
        Some(&self.folder)
    }
}

/// Collects bytes until a line is whole.
#[derive(Default)]
struct Lines {
    bytes: Vec<u8>,
    /// Up to here there is no end of a line.
    seen: usize,
}

impl Lines {
    fn add(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }
    fn next(&mut self, limit: usize) -> Option<Heard> {
        let end = self.bytes[self.seen..].iter().position(|&b| b == b'\n');
        let Some(end) = end.map(|e| e + self.seen) else {
            self.seen = self.bytes.len();
            return (self.seen > limit).then_some(Heard::TooLong);
        };
        if end > limit {
            return Some(Heard::TooLong);
        }
        let rest = self.bytes.split_off(end + 1);
        self.bytes.pop();
        self.seen = 0;
        Some(Heard::Line(std::mem::replace(&mut self.bytes, rest)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_come_whole_and_only_up_to_the_limit() {
        let mut lines = Lines::default();
        lines.add(b"on");
        assert_eq!(lines.next(5), None);
        lines.add(b"e\ntwo\nthree");
        assert_eq!(lines.next(5), Some(Heard::Line(b"one".to_vec())));
        assert_eq!(lines.next(5), Some(Heard::Line(b"two".to_vec())));
        assert_eq!(lines.next(5), None);
        lines.add(b"!");
        assert_eq!(lines.next(5), Some(Heard::TooLong));
        let mut lines = Lines::default();
        lines.add(b"123456\n");
        assert_eq!(lines.next(5), Some(Heard::TooLong));
    }
}
