//! What a command of an adapter asks the car. An STN chip takes the message
//! together with its header ("STPX H:7E0, D:22F190") and several commands in
//! one line ("STP 21|STPBR 10400"), and on a K-line or over TP 2.0 a message
//! may stand in a frame. Whoever hides an answer has to see through that.

/// The words such a command consists of. Next to each other they can have as
/// many characters as a VIN.
const WORDS: [&str; 23] = [
    "STP", "STPX", "STPBR", "STPTO", "STPO", "STPC", "STPR", "STPRS", "STCSEGR", "STCSEGT",
    "STCSWM", "STCFCPA", "STCTOR", "STFAP", "STFPA", "STFAC", "STFCP", "ATSH", "ATCRA", "ATSP",
    "ATTP", "ATFCSH", "ATFCSD",
];

/// Whether a word of a text is a command and no part of a number.
pub(crate) fn is_command_word(word: &str) -> bool {
    let word = word.to_ascii_uppercase();
    WORDS.contains(&word.as_str())
        || ["STPX", "STPBR"]
            .iter()
            .any(|start| word.starts_with(start))
}

/// The parameters of an STPX without spaces, as letter and value; None for
/// any other command.
pub(crate) fn stpx(command: &str) -> Option<Vec<(char, &str)>> {
    let rest = command.strip_prefix("STPX")?;
    let mut out = Vec::new();
    for part in rest.split(',') {
        let (name, value) = part.split_once(':')?;
        let mut name = name.chars();
        out.push((name.next()?, value));
        if name.next().is_some() || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
    }
    Some(out)
}

/// The hex digits a command (without spaces, in capitals) sends to the car:
/// the data of an STPX, else the command itself.
pub(crate) fn sent(command: &str) -> String {
    let last = command.rsplit('|').next().unwrap_or(command);
    match stpx(last) {
        Some(parameters) => parameters
            .into_iter()
            .filter(|(name, _)| *name == 'D')
            .map(|(_, value)| value)
            .collect(),
        None => command.to_string(),
    }
}

/// The message in what was sent, as it is and without the frame around it:
/// that of the K-line, of TP 2.0 or of a single CAN frame. More than one,
/// because the digits alone do not say which it is.
pub(crate) fn messages(digits: &str) -> impl Iterator<Item = &str> {
    let byte = |at: usize| {
        digits
            .get(at..at + 2)
            .and_then(|b| u8::from_str_radix(b, 16).ok())
            .map(usize::from)
    };
    let behind = |head: usize, length: usize| {
        (length > 0)
            .then(|| digits.get(2 * head..2 * (head + length)))
            .flatten()
    };
    let len = digits.len() / 2;
    // "82 10 F1 1A 9B 38", or the length in a byte of its own.
    let kline = byte(0)
        .filter(|&format| format & 0x80 != 0 && len >= 5)
        .and_then(|format| match format & 0x3F {
            0 => behind(4, byte(6)?),
            length => behind(3, length),
        });
    // "10 00 02 1A 9B": counter, length, message.
    let tp20 = byte(2)
        .zip(byte(4))
        .filter(|&(high, low)| high == 0 && low + 3 <= len && low > 0)
        .and_then(|(_, low)| behind(3, low));
    // "03 22 F1 90 00 00 00 00"
    let frame = byte(0)
        .filter(|&length| length < 8 && len == 8)
        .and_then(|length| behind(1, length));
    [Some(digits), kline, tp20, frame].into_iter().flatten()
}

/// Only keeps the answer coming: an acknowledgement of TP 2.0 ("B5") or the
/// permission to go on of CAN ("30 00 00"). What comes then still belongs
/// to the request before.
pub(crate) fn goes_on(digits: &str) -> bool {
    (digits.len() == 2 && matches!(digits.as_bytes()[0], b'B' | b'9'))
        || (digits.starts_with("30") && matches!(digits.len(), 6 | 16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_is_found_in_every_frame() {
        for (command, message) in [
            ("22F190", "22F190"),
            ("STPXH:7E0,D:22F190,R:1", "22F190"),
            ("STPXD:22,D:F190", "22F190"),
            ("STP33|STPXH:7E0,D:22F190", "22F190"),
            ("STPXH:740,D:1000021A9B", "1A9B"),
            ("STPXH:7E0,D:0322F19000000000", "22F190"),
            ("8210F11A9B38", "1A9B"),
            ("8010F1021A9B38", "1A9B"),
        ] {
            let sent = sent(command);
            assert!(messages(&sent).any(|m| m == message), "{command}");
        }
        for command in ["ATZ", "STPX", "STPXH", "", "0", "8", "80"] {
            assert_eq!(messages(&sent(command)).next(), Some(command));
        }
        assert!(goes_on("B5") && goes_on("300000") && !goes_on("3E") && !goes_on("03"));
    }
}
