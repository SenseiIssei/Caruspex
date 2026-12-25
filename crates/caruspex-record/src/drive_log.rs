//! The live values of a drive out of any file Caruspex writes: a recording of
//! the session, the CSV of the live values page or the CSV of
//! `caruspex_cli log`. The file is read line by line and every round of
//! values handed on at once, so an hour takes no more memory than a minute.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;

use caruspex_data::pids::english_pid_table;
use caruspex_i18n::l;

use crate::live_log::{LiveFrame, LiveReader, Rounds};
use crate::recording::{Lines, stream_recording};

/// Hands every round of values in the file to `take`. An error text when the
/// file cannot be read or is none of the three.
pub fn read_drive(path: &Path, take: impl FnMut(LiveFrame)) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|_| {
        format!(
            "{}{}",
            l(
                "Die Aufnahme lässt sich nicht öffnen: ",
                "Cannot open the recording: "
            ),
            path.display()
        )
    })?;
    read(BufReader::new(file), take)
}

fn read(source: impl BufRead, mut take: impl FnMut(LiveFrame)) -> Result<(), String> {
    let mut lines = Lines::new(source);
    let first = lines.peek()?;
    let first = first.strip_prefix("\u{feff}".as_bytes()).unwrap_or(first);
    if first.starts_with(b"time_s,utc") {
        return wide(&mut lines, take);
    }
    // The page translates its header, the four separators stay.
    if first.first() != Some(&b'{') && first.iter().filter(|&&c| c == b';').count() == 4 {
        return long(&mut lines, take);
    }
    let mut reader: Option<LiveReader> = None;
    stream_recording(&mut lines, |head, event| {
        reader
            .get_or_insert_with(|| LiveReader::new(&head.protocol_id))
            .event(&event, &mut take);
    })?;
    if let Some(reader) = reader {
        reader.finish(&mut take);
    }
    Ok(())
}

/// The CSV of the live values page: second, key, name, value, unit, one line
/// per reading.
fn long(lines: &mut Lines<impl BufRead>, mut take: impl FnMut(LiveFrame)) -> Result<(), String> {
    let mut rounds = Rounds::default();
    lines.next()?;
    while let Some((line, _)) = lines.next()? {
        let line = String::from_utf8_lossy(line);
        // From both ends: a name of the user's own may hold a semicolon.
        let mut front = line.splitn(3, ';');
        let (t, key) = (front.next(), front.next());
        let value = line.rsplit(';').nth(1);
        let (Some(t), Some(key), Some(value)) = (
            t.and_then(number),
            key.and_then(|k| k.get(2..))
                .and_then(|k| i32::from_str_radix(k, 16).ok()),
            value.and_then(number),
        ) else {
            continue;
        };
        if let Some(frame) = rounds.take(key, value, t) {
            take(frame);
        }
    }
    if let Some(frame) = rounds.frame() {
        take(frame);
    }
    Ok(())
}

/// The CSV of `caruspex_cli log`: a column per value, named in English, and
/// a line per round. Texts and empty cells carry no number.
fn wide(lines: &mut Lines<impl BufRead>, mut take: impl FnMut(LiveFrame)) -> Result<(), String> {
    let names: BTreeMap<String, i32> = english_pid_table()
        .iter()
        .map(|spec| {
            let name = if spec.unit.is_empty() {
                spec.name.to_string()
            } else {
                format!("{} ({})", spec.name, spec.unit)
            };
            (name, spec.pid)
        })
        .collect();
    let mut columns: Vec<Option<i32>> = Vec::new();
    if let Some((line, _)) = lines.next()? {
        cells(&String::from_utf8_lossy(line), |_, name| {
            columns.push(names.get(name).copied());
        });
    }
    while let Some((line, _)) = lines.next()? {
        let mut t = None;
        let mut values = BTreeMap::new();
        cells(&String::from_utf8_lossy(line), |i, cell| {
            if i == 0 {
                t = number(cell);
            } else if let (Some(Some(key)), Some(value)) = (columns.get(i), number(cell)) {
                values.insert(*key, value);
            }
        });
        if let Some(t) = t
            && !values.is_empty()
        {
            take(LiveFrame { t, values });
        }
    }
    Ok(())
}

fn number(text: &str) -> Option<f64> {
    text.trim().parse().ok().filter(|v: &f64| v.is_finite())
}

/// The cells of a CSV line, quotes taken off.
fn cells(line: &str, mut take: impl FnMut(usize, &str)) {
    let mut cell = String::new();
    let mut index = 0;
    let mut quoted = false;
    let mut chars = line.trim_end_matches('\r').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                take(index, &cell);
                cell.clear();
                index += 1;
            }
            c => cell.push(c),
        }
    }
    take(index, &cell);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(text: &str) -> Result<Vec<LiveFrame>, String> {
        let mut out = Vec::new();
        read(text.as_bytes(), |f| out.push(f)).map(|()| out)
    }

    #[test]
    fn the_csv_of_the_page_makes_a_frame_per_round() {
        let text = "Sekunde;PID;Messwert;Wert;Einheit\n\
            0.10;0X0C;Drehzahl;800.000;1/min\n\
            0.12;0X05;Kühlmittel;90.000;°C\n\
            0.13;0X20000001;Eigener; Wert;5.500;bar\n\
            broken line\n\
            0.50;0X0C;Drehzahl;900.000;1/min\n";
        let got = frames(text).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].t, 0.13);
        assert_eq!(
            got[0].values,
            BTreeMap::from([(0x0C, 800.0), (0x05, 90.0), (0x2000_0001, 5.5)])
        );
        assert_eq!(got[1].values[&0x0C], 900.0);
    }

    #[test]
    fn one_damaged_time_does_not_silence_the_rest() {
        // The coolant is read once, and its line is the damaged one.
        let text = "Sekunde;PID;Messwert;Wert;Einheit\n\
            0.10;0X0C;Drehzahl;800.000;1/min\n\
            99999999.12;0X05;Kühlmittel;90.000;°C\n\
            0.50;0X0C;Drehzahl;900.000;1/min\n\
            0.90;0X0C;Drehzahl;950.000;1/min\n";
        let got = frames(text).unwrap();
        let times: Vec<f64> = got.iter().map(|f| f.t).collect();
        assert_eq!(times, [0.1, 0.5, 0.9]);
    }

    #[test]
    fn the_csv_of_the_command_line_makes_a_frame_per_line() {
        let text = "time_s,utc,Engine speed (1/min),\"Un, known\",Coolant temperature (°C)\r\n\
            0.000,2026-12-23T10:00:00.000Z,800,\"a, \"\"b\"\"\",90\r\n\
            1.000,2026-12-23T10:00:01.000Z,,7,91\r\n";
        let got = frames(text).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].values, BTreeMap::from([(0x0C, 800.0), (0x05, 90.0)]));
        assert_eq!(got[1].values, BTreeMap::from([(0x05, 91.0)]));
    }

    #[test]
    fn a_streamed_recording_gives_the_frames_of_a_loaded_one() {
        let text = "{\"format\":\"caruspex-recording\",\"version\":1,\"protocolId\":\"6\"}\n\
            {\"t\":0.1,\"dir\":\"tx\",\"data\":\"010C0D\\r\"}\n\
            {\"t\":0.2,\"dir\":\"rx\",\"data\":\"410C1AF80D32\\r\\r>\"}\n\
            {\"t\":0.3,\"dir\":\"tx\",\"data\":\"010C\\r\"}\n\
            {\"t\":0.4,\"dir\":\"rx\",\"data\":\"410C0C80\\r\\r>\"}\n";
        let loaded = crate::live_frames(&crate::parse_recording(text).unwrap());
        assert_eq!(loaded.len(), 2);
        assert_eq!(frames(text).unwrap(), loaded);
    }

    #[test]
    fn other_files_are_refused_and_never_read_whole() {
        assert!(frames("").is_err());
        assert!(frames("hello\nworld\n").is_err());
        assert!(frames(&"x".repeat(3 << 20)).is_err());
    }
}
