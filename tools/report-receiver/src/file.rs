//! The file of a whole car check: a ZIP with a report and the raw log. It is
//! only looked at from the outside, never unpacked, and goes on as the
//! attachment of a mail.
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

/// What the app puts in (crates/caruspex-record/src/car_check.rs).
const NAMES: [&[u8]; 3] = [b"report.txt", b"report.json", b"raw-log.jsonl"];
/// The raw log ends at 6 MB in the app; all of it unpacked.
const MOST_UNPACKED: u64 = 16 * 1024 * 1024;

fn number(bytes: &[u8]) -> u64 {
    bytes.iter().rev().fold(0, |n, b| n << 8 | u64::from(*b))
}

/// Whether it is such a file and nothing else: these names, packed the way
/// the app does it, one after the other, and nothing before, between or after.
pub fn is_check(file: &mut File) -> bool {
    look(file).unwrap_or(false)
}

fn look(file: &mut File) -> io::Result<bool> {
    let length = file.seek(SeekFrom::End(0))?;
    let (mut at, mut unpacked, mut found) = (0, 0, Vec::new());
    // The files, each with a head of its own.
    for name in NAMES {
        let mut head = [0; 30];
        file.seek(SeekFrom::Start(at))?;
        file.read_exact(&mut head)?;
        let mut own = vec![0; name.len()];
        file.read_exact(&mut own)?;
        let fine = head.starts_with(b"PK\x03\x04")
            // No password and no size that comes later; packed or stored.
            && head[6..8] == [0, 0]
            && matches!(head[8..10], [0 | 8, 0])
            && number(&head[26..28]) == name.len() as u64
            && head[28..30] == [0, 0]
            && own == name;
        if !fine {
            return Ok(false);
        }
        found.push((at, head));
        unpacked += number(&head[22..26]);
        at += 30 + name.len() as u64 + number(&head[18..22]);
    }
    // The list at the end says the same about them.
    let list = at;
    file.seek(SeekFrom::Start(list))?;
    let mut rest = Vec::new();
    // Longer than it can be is as wrong as too short.
    file.take(512).read_to_end(&mut rest)?;
    let mut rest = rest.as_slice();
    for (name, (from, head)) in NAMES.iter().zip(&found) {
        let Some((entry, after)) = rest.split_at_checked(46 + name.len()) else {
            return Ok(false);
        };
        // At 38 are the rights of the file on the disk, which say nothing here.
        let same = entry.starts_with(b"PK\x01\x02")
            && entry[6..32] == head[4..30]
            && entry[32..38].iter().all(|b| *b == 0)
            && number(&entry[42..46]) == *from
            && entry[46..] == **name;
        if !same {
            return Ok(false);
        }
        rest = after;
    }
    let count = NAMES.len() as u64;
    Ok(rest.len() == 22
        && rest.starts_with(b"PK\x05\x06\0\0\0\0")
        && number(&rest[8..10]) == count
        && number(&rest[10..12]) == count
        && number(&rest[12..16]) == length - 22 - list
        && number(&rest[16..20]) == list
        && rest[20..] == [0, 0]
        && unpacked <= MOST_UNPACKED)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A file as the app makes it, its parts stored and not packed.
    pub fn check_file(names: &[&str], data: &[u8]) -> Vec<u8> {
        let size = |n: usize| u32::try_from(n).expect("small").to_le_bytes();
        let (mut out, mut list) = (Vec::new(), Vec::new());
        for name in names {
            let mut head = vec![20, 0, 0, 0, 0, 0, 0, 0, 0x21, 0, 1, 2, 3, 4];
            head.extend(size(data.len()));
            head.extend(size(data.len()));
            head.extend(&size(name.len())[..2]);
            head.extend([0, 0]);
            list.extend(b"PK\x01\x02\x14\x00");
            list.extend(&head);
            list.extend([0; 10]);
            list.extend(size(out.len()));
            list.extend(name.as_bytes());
            out.extend(b"PK\x03\x04");
            out.extend(head);
            out.extend(name.as_bytes());
            out.extend(data);
        }
        let (from, length) = (size(out.len()), size(list.len()));
        out.extend(list);
        out.extend(b"PK\x05\x06\0\0\0\0");
        out.extend(&size(names.len())[..2]);
        out.extend(&size(names.len())[..2]);
        out.extend(length);
        out.extend(from);
        out.extend([0, 0]);
        out
    }

    pub const REAL: [&str; 3] = ["report.txt", "report.json", "raw-log.jsonl"];

    fn takes(name: &str, bytes: &[u8]) -> bool {
        let path = std::env::temp_dir().join(format!("caruspex-zip-{name}-{}", std::process::id()));
        std::fs::write(&path, bytes).expect("write");
        let fine = is_check(&mut File::open(&path).expect("open"));
        let _ = std::fs::remove_file(path);
        fine
    }

    #[test]
    fn only_the_file_of_the_app() {
        let good = check_file(&REAL, b"text");
        assert!(takes("good", &good));
        for (name, bad) in [
            ("empty", Vec::new()),
            ("text", b"hello".to_vec()),
            ("start", b"PK\x03\x04".to_vec()),
            ("two", check_file(&REAL[..2], b"text")),
            (
                "program",
                check_file(&["report.txt", "report.json", "raw-log.exe"], b"text"),
            ),
            (
                "order",
                check_file(&["report.json", "report.txt", "raw-log.jsonl"], b"text"),
            ),
            (
                "four",
                check_file(
                    &["report.txt", "report.json", "raw-log.jsonl", "a.exe"],
                    b"text",
                ),
            ),
            ("after", [good.as_slice(), b"more"].concat()),
            ("before", [b"more", good.as_slice()].concat()),
            ("cut", good[..good.len() - 1].to_vec()),
        ] {
            assert!(!takes(name, &bad), "{name}");
        }
        // Every byte of the list matters, but for the program that made
        // it and the rights of the file.
        let list = good
            .windows(4)
            .position(|w| w == b"PK\x01\x02")
            .expect("list");
        let entries: Vec<usize> = (list..good.len())
            .filter(|at| good[*at..].starts_with(b"PK\x01\x02"))
            .collect();
        for at in list..good.len() {
            if entries
                .iter()
                .any(|e| [4, 5, 38, 39, 40, 41].contains(&at.wrapping_sub(*e)))
            {
                continue;
            }
            let mut other = good.clone();
            other[at] ^= 1;
            assert!(!takes("changed", &other), "{at}");
        }
        // Says it becomes huge.
        let mut huge = good.clone();
        huge[22 + 3] = 1;
        huge[list + 24 + 3] = 1;
        assert!(!takes("huge", &huge));
    }
}
