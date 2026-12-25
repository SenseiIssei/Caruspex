//! The file that keeps the old value of one write, and what became of it.
//!
//! One small text file per write in a folder of its own. It is on the disk,
//! read back and compared before anything is sent. For the way back it is a
//! foreign file: somebody may have changed it or copied it from another car,
//! so [`WriteRecord::parse`] takes nothing on trust.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use caruspex_i18n::l;
use caruspex_link::writes::WriteId;

/// What is known about a write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteState {
    /// About to be sent. A file left in this state means that the program or
    /// the connection ended there: the control unit has to be asked.
    Writing,
    /// Read back, the control unit holds the new value.
    Done,
    /// Refused by the control unit, never sent, or a later connection found
    /// the old value.
    NotWritten,
    /// The control unit holds neither the old nor the new value.
    Different,
    /// It could not be read back yet, or the old value is still there and
    /// the unit may be working on it.
    Unknown,
    /// A later write put the old value back.
    PutBack,
}

const STATES: [(WriteState, &str); 6] = [
    (WriteState::Writing, "writing"),
    (WriteState::Done, "done"),
    (WriteState::NotWritten, "not-written"),
    (WriteState::Different, "different"),
    (WriteState::Unknown, "unknown"),
    (WriteState::PutBack, "put-back"),
];

impl WriteState {
    pub fn key(self) -> &'static str {
        STATES
            .iter()
            .find(|(state, _)| *state == self)
            .map_or("unknown", |(_, key)| key)
    }

    /// The control unit has to be read before anything else.
    pub fn open(self) -> bool {
        matches!(self, WriteState::Writing | WriteState::Unknown)
    }
}

/// One write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteRecord {
    /// Seconds since 1970, also the name of the file.
    pub time: u64,
    pub write: WriteId,
    pub vin: String,
    /// The part number the control unit gave.
    pub part_number: String,
    pub before: [u8; 4],
    pub target: [u8; 4],
    /// What was read afterwards.
    pub after: Option<[u8; 4]>,
    /// The fault codes of the control unit before and after.
    pub faults_before: Vec<String>,
    pub faults_after: Vec<String>,
    pub state: WriteState,
    /// The negative response code, when the control unit refused.
    pub refused: Option<u8>,
    /// The write whose old value this one puts back.
    pub undoes: Option<u64>,
    /// The program version.
    pub version: String,
}

/// No file of ours is longer.
const MAX_BYTES: u64 = 4096;
const FIRST_LINE: &str = "caruspex-write 1";

/// FNV-1a, 64 bit: finds a damaged file. It is no protection against
/// somebody who changes one on purpose; the checks in [`super::prepare_undo`] are.
fn checksum(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn hex(value: [u8; 4]) -> String {
    format!("{:08X}", u32::from_be_bytes(value))
}

fn from_hex(text: &str) -> Option<[u8; 4]> {
    (text.len() == 8 && text.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(text, 16).ok())
        .flatten()
        .map(u32::to_be_bytes)
}

/// One line of the file: nothing a control unit says may start a new one.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| (' '..='~').contains(c))
        .take(64)
        .collect::<String>()
        .trim()
        .to_string()
}

fn codes(text: &str) -> Option<Vec<String>> {
    let list: Vec<String> = text.split_whitespace().map(str::to_string).collect();
    (list.len() <= 64
        && list
            .iter()
            .all(|c| c.len() <= 12 && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')))
    .then_some(list)
}

impl WriteRecord {
    pub fn serialise(&self) -> String {
        let mut text = format!("{FIRST_LINE}\n");
        let mut line = |name: &str, value: &str| {
            text.push_str(name);
            text.push('=');
            text.push_str(&plain_long(value));
            text.push('\n');
        };
        // Every value is one line of printable ASCII.
        line("time", &self.time.to_string());
        line("write", self.write.entry().key);
        line("vin", &plain(&self.vin));
        line("part", &plain(&self.part_number));
        line("before", &hex(self.before));
        line("target", &hex(self.target));
        line("after", &self.after.map(hex).unwrap_or_default());
        line("faults-before", &self.faults_before.join(" "));
        line("faults-after", &self.faults_after.join(" "));
        line("state", self.state.key());
        line(
            "refused",
            &self.refused.map(|c| c.to_string()).unwrap_or_default(),
        );
        line(
            "undoes",
            &self.undoes.map(|n| n.to_string()).unwrap_or_default(),
        );
        line("version", &plain(&self.version));
        let sum = checksum(&text);
        text.push_str(&format!("sum={sum:016X}\n"));
        text
    }

    /// `None` for anything that is not exactly such a file.
    pub fn parse(text: &str) -> Option<WriteRecord> {
        let body = text.strip_suffix('\n')?;
        let (body, sum) = body.rsplit_once('\n')?;
        let sum = u64::from_str_radix(sum.strip_prefix("sum=")?, 16).ok()?;
        if checksum(&format!("{body}\n")) != sum {
            return None;
        }
        let mut lines = body.split('\n');
        if lines.next()? != FIRST_LINE {
            return None;
        }
        let mut next = |name: &str| lines.next()?.strip_prefix(name)?.strip_prefix('=');
        let record = WriteRecord {
            time: next("time")?.parse().ok()?,
            write: WriteId::from_key(next("write")?)?,
            vin: next("vin")?.to_string(),
            part_number: next("part")?.to_string(),
            before: from_hex(next("before")?)?,
            target: from_hex(next("target")?)?,
            after: match next("after")? {
                "" => None,
                value => Some(from_hex(value)?),
            },
            faults_before: codes(next("faults-before")?)?,
            faults_after: codes(next("faults-after")?)?,
            state: {
                let key = next("state")?;
                STATES.iter().find(|(_, k)| *k == key)?.0
            },
            refused: match next("refused")? {
                "" => None,
                code => Some(code.parse().ok()?),
            },
            undoes: match next("undoes")? {
                "" => None,
                number => Some(number.parse().ok()?),
            },
            version: next("version")?.to_string(),
        };
        lines.next().is_none().then_some(record)
    }
}

fn plain_long(text: &str) -> String {
    text.chars().filter(|c| (' '..='~').contains(c)).collect()
}

/// Where the records are kept.
#[derive(Clone, Debug)]
pub struct RecordFolder(PathBuf);

/// Whether a file name is one of ours, for "Delete all data".
pub fn is_record_file(name: &str) -> bool {
    name.strip_prefix("write-")
        .and_then(|rest| {
            rest.strip_suffix(".txt")
                .or_else(|| rest.strip_suffix(".tmp"))
        })
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
}

impl RecordFolder {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        RecordFolder(folder.into())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    fn file(&self, time: u64) -> PathBuf {
        self.0.join(format!("write-{time}.txt"))
    }

    /// A number for a new record that no file has yet.
    pub(super) fn free_number(&self, now: u64) -> u64 {
        (now..).find(|n| !self.file(*n).exists()).unwrap_or(now)
    }

    /// Puts the record on the disk and makes sure that it is there: written
    /// beside the old one, handed to the disk, renamed, opened again and
    /// compared.
    pub fn save(&self, record: &WriteRecord) -> Result<(), String> {
        let failed = |reason: String| {
            format!(
                "{} {reason}",
                l(
                    "Die Sicherung ließ sich nicht speichern.",
                    "The backup could not be saved."
                )
            )
        };
        let text = record.serialise();
        let file = self.file(record.time);
        let beside = file.with_extension("tmp");
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(&self.0)?;
            let mut out = std::fs::File::create(&beside)?;
            out.write_all(text.as_bytes())?;
            out.sync_all()?;
            drop(out);
            std::fs::rename(&beside, &file)?;
            // There the new name is on the disk only with the folder.
            #[cfg(unix)]
            std::fs::File::open(&self.0)?.sync_all()?;
            Ok(())
        };
        write().map_err(|e| failed(e.to_string()))?;
        if self.load(record.time).as_ref() == Some(record) {
            Ok(())
        } else {
            Err(failed(
                l(
                    "Beim Nachlesen stand etwas anderes darin.",
                    "It read differently afterwards.",
                )
                .to_string(),
            ))
        }
    }

    /// One record, `None` when it is missing or damaged.
    pub fn load(&self, time: u64) -> Option<WriteRecord> {
        let file = self.file(time);
        if std::fs::metadata(&file).ok()?.len() > MAX_BYTES {
            return None;
        }
        WriteRecord::parse(&std::fs::read_to_string(file).ok()?).filter(|r| r.time == time)
    }

    /// Whether the end of any write is not known, whatever the car. A file
    /// that cannot be read counts as well.
    pub fn any_open(&self) -> bool {
        self.records()
            .any(|record| record.is_none_or(|r| r.state.open()))
    }

    /// Every file of ours, `None` for one that cannot be read.
    fn records(&self) -> impl Iterator<Item = Option<WriteRecord>> + '_ {
        std::fs::read_dir(&self.0)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name();
                let name = name.to_str()?;
                let number = name.strip_prefix("write-")?.strip_suffix(".txt")?;
                is_record_file(name).then(|| number.parse().ok().and_then(|n| self.load(n)))
            })
    }

    /// Every record of a car, the newest first, and how many files could not
    /// be read.
    pub fn list(&self, vin: &str) -> (Vec<WriteRecord>, usize) {
        let mut damaged = 0;
        let mut out: Vec<WriteRecord> = Vec::new();
        for record in self.records() {
            match record {
                Some(record) if record.vin == vin => out.push(record),
                Some(_) => {}
                None => damaged += 1,
            }
        }
        out.sort_by_key(|r| std::cmp::Reverse(r.time));
        (out, damaged)
    }
}
