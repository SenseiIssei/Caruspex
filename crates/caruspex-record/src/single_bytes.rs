//! KWP1281 through an adapter that takes one byte per command
//! ("STPX D:F0,R:1,T:1200" and "38"): what a unit says about itself lies
//! spread over dozens of answers, with the bytes of the blocks in between, and
//! the next command repeats every byte as its complement. No rule for whole
//! answers sees a VIN in that.

use crate::mask::VIN_LENGTH;
use crate::recording::{RecordedDirection, RecordedEvent, normalize_command};
use crate::share::{MASK, VIN_HIDDEN, immobiliser_id, plausible_vin, vin_char};
use crate::stn;

/// Where the two digits of a byte stand: event and place in it.
type Digits = [(usize, usize); 2];

struct Exchange {
    sent: (u8, Digits),
    answer: Option<(u8, Digits)>,
}

/// A private text: which exchanges answered its characters.
type Text = Vec<usize>;

/// All exchanges of single bytes; `None` where another command stood between
/// them, as before every unit.
pub(crate) struct SingleBytes(Vec<Option<Exchange>>);

/// The byte of a text that is nothing but one ("38 \r\r>").
fn only_byte(digits: &[(usize, usize, u8)]) -> Option<(u8, Digits)> {
    let [(e1, i1, high), (e2, i2, low)] = *digits else {
        return None;
    };
    let value = |c: u8| char::from(c).to_digit(16).map(|d| d as u8);
    Some((value(high)? << 4 | value(low)?, [(e1, i1), (e2, i2)]))
}

/// Everything but blanks and the prompt, with its place.
fn letters(event: usize, data: &[u8]) -> impl Iterator<Item = (usize, usize, u8)> {
    data.iter()
        .enumerate()
        .filter(|(_, c)| !c.is_ascii_whitespace() && **c != b'>')
        .map(move |(i, &c)| (event, i, c))
}

/// The byte such a command sends.
fn sent_byte(event: usize, data: &[u8]) -> Option<(u8, Digits)> {
    let command = normalize_command(data);
    let command = std::str::from_utf8(&command).ok()?;
    let parameters = stn::stpx(command)?;
    let mut data_of = parameters.iter().filter(|(name, _)| *name == 'D');
    if data_of.next()?.1.len() != 2 || data_of.next().is_some() {
        return None;
    }
    let from = data
        .windows(2)
        .position(|w| w.eq_ignore_ascii_case(b"D:"))?
        + 2;
    let digits: Vec<_> = letters(event, data)
        .filter(|&(_, i, _)| i >= from)
        .take(2)
        .collect();
    only_byte(&digits)
}

impl SingleBytes {
    pub(crate) fn of(events: &[RecordedEvent]) -> Self {
        let mut out: Vec<Option<Exchange>> = Vec::new();
        // What came since the last command; more than two are not one byte.
        let mut answer = Vec::new();
        for (n, e) in events.iter().enumerate() {
            match e.direction {
                RecordedDirection::Tx => {
                    if let Some(Some(last)) = out.last_mut() {
                        last.answer = only_byte(&answer);
                    }
                    answer.clear();
                    let sent = sent_byte(n, &e.data);
                    if sent.is_some() || matches!(out.last(), Some(Some(_))) {
                        out.push(sent.map(|sent| Exchange { sent, answer: None }));
                    }
                }
                RecordedDirection::Rx if matches!(out.last(), Some(Some(_))) => {
                    let room = 3usize.saturating_sub(answer.len());
                    answer.extend(letters(n, &e.data).take(room));
                }
                RecordedDirection::Rx | RecordedDirection::Note => {}
            }
        }
        if let Some(Some(last)) = out.last_mut() {
            last.answer = only_byte(&answer);
        }
        Self(out)
    }

    fn answer(&self, at: usize) -> Option<u8> {
        Some(self.0.get(at)?.as_ref()?.answer?.0)
    }

    /// The words of the units: characters a VIN may have, whatever of the
    /// blocks is between them. A length, a counter or an acknowledgement is
    /// no character; a space, another sign or the 00 in front of the coding
    /// ends a word.
    fn words(&self) -> Vec<(Vec<u8>, Text)> {
        let mut out = Vec::new();
        let (mut word, mut places) = (Vec::new(), Vec::new());
        for (at, exchange) in self.0.iter().enumerate() {
            let ends = match exchange {
                None => true,
                Some(_) => match self.answer(at) {
                    Some(b) if vin_char(b) => {
                        word.push(b);
                        places.push(at);
                        false
                    }
                    Some(b) => b == 0 || (0x20..0x7F).contains(&b),
                    None => false,
                },
            };
            if ends && !word.is_empty() {
                out.push((std::mem::take(&mut word), std::mem::take(&mut places)));
            }
        }
        out.push((word, places));
        out
    }

    /// The VINs at the start or the end of a word.
    pub(crate) fn vins(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (word, _) in self.words() {
            for text in [word.first_chunk::<VIN_LENGTH>(), word.last_chunk()] {
                let Some(text) = text else { continue };
                let vin = String::from_utf8_lossy(text).into_owned();
                let fits = plausible_vin(text) && text[13..].iter().all(u8::is_ascii_digit);
                if fits && !out.contains(&vin) {
                    out.push(vin);
                }
            }
        }
        out
    }

    /// Hides the end of these VINs and of the ids of the immobiliser, and the
    /// workshop code behind the coding. Gives back how many VINs and how many
    /// others there were.
    pub(crate) fn hide(&self, events: &mut [RecordedEvent], vins: &[String]) -> (usize, usize) {
        let (mut places, mut ids) = (0, 0);
        for (word, at) in self.words() {
            for (n, text) in word.windows(VIN_LENGTH).enumerate() {
                if vins.iter().any(|vin| vin.as_bytes() == text) {
                    self.blank(events, &at[n + VIN_LENGTH - VIN_HIDDEN..n + VIN_LENGTH]);
                    places += 1;
                }
            }
            for (n, text) in word.windows(14).enumerate() {
                if immobiliser_id(text) {
                    self.blank(events, &at[n + 14 - VIN_HIDDEN..n + 14]);
                    ids += 1;
                }
            }
        }
        // "08 0B F6 00 36 C0 18 BF 03": the coding and the workshop code.
        for at in 0..self.0.len() {
            let is = |n: usize, byte: u8| self.answer(at + n) == Some(byte);
            if is(0, 0x08) && is(2, 0xF6) && is(3, 0x00) && is(8, 0x03) {
                self.blank(events, &[at + 6, at + 7]);
                ids += 1;
            }
        }
        (places, ids)
    }

    /// '0' instead of these bytes, and what acknowledges it instead of the
    /// acknowledgement, so the file still replays.
    fn blank(&self, events: &mut [RecordedEvent], exchanges: &[usize]) {
        let mut write = |byte: u8, digits: Digits| {
            for ((event, i), c) in digits.into_iter().zip(format!("{byte:02X}").bytes()) {
                events[event].data[i] = c;
            }
        };
        for &at in exchanges {
            let Some((byte, digits)) = self.0[at].as_ref().and_then(|e| e.answer) else {
                continue;
            };
            write(MASK, digits);
            if let Some(Some(next)) = self.0.get(at + 1)
                && next.sent.0 == !byte
            {
                write(!MASK, next.sent.1);
            }
        }
    }
}
