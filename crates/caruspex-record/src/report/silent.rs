//! Addresses nobody is at, in the history of a problem report.
//!
//! A scan of all control units sets the adapter to one address after the
//! other, with about ten lines for each. A hundred of them say no more than
//! the first two and the last two, and a report only fits into the address of
//! a GitHub issue while it is short.

/// So many addresses stay at the beginning and at the end of a row. Between
/// two units the adapter goes back to the address for all, which counts too.
const SHOWN: usize = 4;

/// What one line is for this.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role<'a> {
    /// The questions go to this address from now on.
    Address(&'a str),
    /// The adapter was set up, or the car was asked (true) and said nothing.
    Quiet(bool),
    /// Everything else: an answer, an error, a message, a step.
    Other,
}

fn role(line: &str) -> Role<'_> {
    let exchange = line.split_once(" > ").map(|(_, rest)| rest);
    let Some((command, answer)) = exchange.and_then(|e| e.split_once(" ->")) else {
        return Role::Other;
    };
    match (command.strip_prefix("ATSH"), answer.trim()) {
        (Some(address), "OK") => Role::Address(address),
        (_, "OK" | "?") => Role::Quiet(false),
        (_, "NO DATA" | "") => Role::Quiet(true),
        _ => Role::Other,
    }
}

/// The lines of a history with one line in place of a long row of addresses
/// where nobody answered.
pub(super) fn without_silent_addresses(lines: Vec<String>) -> Vec<String> {
    // Every address with the lines up to the next: where it begins, and
    // whether the car was asked there.
    let mut row: Vec<(usize, bool)> = Vec::new();
    let mut cuts = Vec::new();
    let end_row = |row: &mut Vec<(usize, bool)>, cuts: &mut Vec<(usize, usize)>| {
        if row.len() > 2 * SHOWN {
            let middle = &row[SHOWN..row.len() - SHOWN];
            if middle.iter().filter(|(_, asked)| *asked).count() > 1 {
                cuts.push((middle[0].0, row[row.len() - SHOWN].0));
            }
        }
        row.clear();
    };
    for (n, line) in lines.iter().enumerate() {
        match role(line) {
            Role::Address(_) => row.push((n, false)),
            Role::Quiet(asked) => {
                if let Some(last) = row.last_mut() {
                    last.1 |= asked;
                }
            }
            Role::Other => {
                // The address it belongs to is none of the silent ones.
                row.pop();
                end_row(&mut row, &mut cuts);
            }
        }
    }
    end_row(&mut row, &mut cuts);

    let mut out = Vec::with_capacity(lines.len());
    let mut from = 0;
    for (start, end) in cuts {
        out.extend_from_slice(&lines[from..start]);
        out.push(summary(&lines[start..end]));
        from = end;
    }
    out.extend_from_slice(&lines[from..]);
    out
}

/// "1729.27 ~ 20 addresses without an answer, 24A to 25D (200 lines)"
fn summary(lines: &[String]) -> String {
    let mut asked: Vec<&str> = Vec::new();
    let mut address = None;
    for line in lines {
        match role(line) {
            Role::Address(at) => address = Some(at),
            Role::Quiet(true) => asked.extend(address.take()),
            _ => {}
        }
    }
    let time = lines.last().and_then(|l| l.split(' ').next());
    format!(
        "{} ~ {} addresses without an answer, {} to {} ({} lines)",
        time.unwrap_or_default(),
        asked.len(),
        asked.first().unwrap_or(&"?"),
        asked.last().unwrap_or(&"?"),
        lines.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of the scan in issue 689, as its report has them.
    fn address(out: &mut Vec<String>, at: u32, answer: &str) {
        for line in [
            "ATST32 -> OK".to_string(),
            format!("ATSH{at:03X} -> OK"),
            format!("ATCRA{:03X} -> OK", at + 0x400),
            format!("ATFCSH{at:03X} -> ?"),
            "ATCAF1 -> OK".into(),
            format!("3E 00 -> {answer}"),
            "22 F1 87 -> NO DATA".into(),
            "ATFCSM0 -> ?".into(),
            "ATSH7DF -> OK".into(),
            "ATCRA -> OK".into(),
            "ATST64 -> OK".into(),
        ] {
            out.push(format!("{}.00 > {line}", out.len()));
        }
    }

    #[test]
    fn a_long_row_of_silent_addresses_is_one_line() {
        let mut lines = Vec::new();
        for at in 0x240..0x260 {
            let answer = match at {
                0x243 => "643037F3E12",
                0x250 => "CAN ERROR",
                _ => "NO DATA",
            };
            address(&mut lines, at, answer);
        }
        let all = lines.len();
        let out = without_silent_addresses(lines.clone());
        let sums: Vec<&String> = out.iter().filter(|l| l.contains(" ~ ")).collect();
        assert_eq!(sums.len(), 2, "{out:#?}");
        assert!(
            sums[0].ends_with("~ 8 addresses without an answer, 246 to 24D (92 lines)"),
            "{}",
            sums[0]
        );
        // What answered or failed is there with its address, the first and
        // the last silent ones as well, and every line is counted.
        for kept in [
            "ATSH243 -> OK",
            "3E 00 -> 643037F3E12",
            "ATSH250 -> OK",
            "3E 00 -> CAN ERROR",
            "ATSH240 -> OK",
            "ATSH244 -> OK",
            "ATSH24F -> OK",
            "ATSH25F -> OK",
        ] {
            assert!(out.iter().any(|l| l.ends_with(kept)), "{kept}");
        }
        let counted: usize = sums
            .iter()
            .filter_map(|l| {
                l.rsplit_once('(')?
                    .1
                    .strip_suffix(" lines)")?
                    .parse::<usize>()
                    .ok()
            })
            .sum();
        assert_eq!(out.len() - 2 + counted, all);
        assert_eq!(out.last(), lines.last());
    }

    #[test]
    fn a_short_row_and_other_lines_stay_as_they_are() {
        let mut lines = vec![
            "1.00 = scan control units".to_string(),
            "~ 191 lines left out".into(),
            "1.20 # No answer.".into(),
        ];
        for at in 0x240..0x244 {
            address(&mut lines, at, "NO DATA");
        }
        assert_eq!(without_silent_addresses(lines.clone()), lines);
        // Setting up alone asks nobody.
        let setup: Vec<String> = (0..40).map(|n| format!("{n}.00 > ATSH7E0 -> OK")).collect();
        assert_eq!(without_silent_addresses(setup.clone()), setup);
        assert!(without_silent_addresses(Vec::new()).is_empty());
    }
}
