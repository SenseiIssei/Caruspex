//! The last requests and answers for a problem report.
//!
//! [`Trace`] keeps the newest lines of the raw log while the program works,
//! [`Trace::clean`] turns them into lines that may leave the computer. That
//! works the other way round than hiding VINs: an answer stays only if it is
//! one that cannot hold a name or a number of the car (values, fault codes,
//! refusals), told apart by the request it belongs to and by its own first
//! bytes. Of every other answer only its first bytes, which repeat the
//! request, and its length remain. So a VIN needs no recognising, however it
//! is spread over frames, and neither does a serial number.

use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};

use super::silent::without_silent_addresses;
use super::text::{Known, clean_text, holds_known};
use crate::stn;

/// The lines kept, and their bytes in all.
const KEPT_LINES: usize = 300;
const KEPT_BYTES: usize = 32 * 1024;
/// How a connection began explains most of what goes wrong later, so its
/// first lines stay when the newer ones push the rest out.
const HEAD_LINES: usize = 60;
const HEAD_BYTES: usize = 6 * 1024;
/// Of what the newer lines push out, what the car answered stays: a scan ends
/// with a hundred addresses nobody is at, and the few units that did answer
/// came long before.
const ANSWER_LINES: usize = 160;
const ANSWER_BYTES: usize = 10 * 1024;
/// One exchange; a longer one is cut, and what is cut cannot be judged, so
/// its answer is hidden.
const LINE_BYTES: usize = 2 * 1024;
/// Live values ask the same again and again: up to so many lines in a row
/// are recognised as a round.
const LONGEST_ROUND: usize = 16;

/// What a line of the history is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A question to the car or the adapter, with the answer.
    Exchange,
    /// What the program wrote into the log.
    Message,
    /// What the program or the user began to do.
    Step,
    /// So many lines before this one came again, so many times.
    Again(u16, u32),
}

#[derive(Clone, Debug)]
struct Entry {
    /// Since the start of the program; of `Again` when it was last seen.
    ms: u32,
    kind: Kind,
    /// The same for lines that differ in their values only.
    key: u64,
    text: Box<str>,
}

/// A round that is being repeated, and how far it has come this time.
#[derive(Debug, Default)]
struct Round {
    keys: Vec<u64>,
    waiting: Vec<Entry>,
}

/// The newest exchanges with the car and the adapter as the raw log has them,
/// between them what the program said and did. Bounded, and a round that
/// comes again and again takes the room of one.
#[derive(Debug, Default)]
pub struct Trace {
    lines: VecDeque<Entry>,
    bytes: usize,
    /// Lines from before the connection, which do not go into `head`.
    earlier: usize,
    head: Vec<Entry>,
    head_bytes: usize,
    /// What the car answered between `head` and `lines`, and what was begun.
    answers: VecDeque<Entry>,
    answer_bytes: usize,
    /// The address the questions went to, until an answer needs it.
    address: Option<Entry>,
    /// Lines missing between `head` and `lines`.
    left_out: usize,
    round: Option<Round>,
}

impl Trace {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes a line of the log; anything but an exchange is left out.
    pub fn push(&mut self, line: &str) {
        if Line::of(line).is_some() {
            self.log(0, line);
        }
    }

    /// Takes any line of the log. `ms` since the start of the program.
    pub fn log(&mut self, ms: u32, line: &str) {
        let kind = match Line::of(line) {
            Some(_) => Kind::Exchange,
            None => Kind::Message,
        };
        self.add(ms, kind, line);
    }

    /// Something began: a job, a page, a button.
    pub fn step(&mut self, ms: u32, text: &str) {
        self.add(ms, Kind::Step, text);
    }

    /// A connection is being made: its first lines stay from now on.
    pub fn begin(&mut self) {
        self.end_round();
        self.earlier = self.lines.len();
        self.head.clear();
        self.head_bytes = 0;
        self.answers.clear();
        self.answer_bytes = 0;
        self.address = None;
        self.left_out = 0;
    }

    fn add(&mut self, ms: u32, kind: Kind, line: &str) {
        let mut end = line.len().min(LINE_BYTES);
        while !line.is_char_boundary(end) {
            end -= 1;
        }
        let entry = Entry {
            ms,
            kind,
            key: key(kind, &line[..end]),
            text: line[..end].into(),
        };
        if let Some(round) = &mut self.round {
            if round.keys[round.waiting.len()] == entry.key {
                round.waiting.push(entry);
                if round.waiting.len() == round.keys.len() {
                    round.waiting.clear();
                    if let Some(Entry {
                        ms: at,
                        kind: Kind::Again(_, times),
                        ..
                    }) = self.lines.back_mut()
                    {
                        *at = ms;
                        *times = times.saturating_add(1);
                    }
                }
                return;
            }
            self.end_round();
        }
        self.keep(entry);
        self.look_for_round();
    }

    /// Something else came: what was half a round are lines like any other.
    fn end_round(&mut self) {
        for entry in self.round.take().into_iter().flat_map(|r| r.waiting) {
            self.keep(entry);
        }
    }

    /// The same lines three times in a row: one stays, and how often.
    fn look_for_round(&mut self) {
        let n = self.lines.len();
        let same = |a: usize, b: usize| {
            let (a, b) = (&self.lines[a], &self.lines[b]);
            a.key == b.key && !matches!(a.kind, Kind::Again(..) | Kind::Step)
        };
        let Some(length) = (1..=LONGEST_ROUND.min(n / 3))
            .find(|&length| (n - 2 * length..n).all(|i| same(i, i - length)))
        else {
            return;
        };
        let last = self.lines[n - 1].ms;
        for entry in self.lines.drain(n - 2 * length..) {
            self.bytes -= entry.text.len();
        }
        self.earlier = self.earlier.min(self.lines.len());
        let keys = self.lines.iter().rev().take(length).rev();
        self.round = Some(Round {
            keys: keys.map(|e| e.key).collect(),
            waiting: Vec::new(),
        });
        self.lines.push_back(Entry {
            ms: last,
            kind: Kind::Again(length as u16, 2),
            key: 0,
            text: "".into(),
        });
    }

    fn keep(&mut self, entry: Entry) {
        self.bytes += entry.text.len();
        self.lines.push_back(entry);
        while self.lines.len() > KEPT_LINES || self.bytes > KEPT_BYTES {
            let Some(old) = self.lines.pop_front() else {
                break;
            };
            self.bytes -= old.text.len();
            let size = old.text.len();
            if self.earlier > 0 {
                self.earlier -= 1;
            } else if self.left_out == 0
                && self.head.len() < HEAD_LINES
                && self.head_bytes + size <= HEAD_BYTES
            {
                self.head_bytes += size;
                self.head.push(old);
            } else {
                self.leave_out(old);
            }
        }
    }

    /// A line goes, unless it tells something about the car.
    fn leave_out(&mut self, entry: Entry) {
        let told = match entry.kind {
            Kind::Step => true,
            Kind::Exchange => is_answer(&entry.text),
            _ => false,
        };
        if !told {
            self.left_out += 1;
            if entry.text.starts_with("  > ATSH") {
                self.address = Some(entry);
            }
            return;
        }
        if entry.kind == Kind::Exchange
            && let Some(address) = self.address.take()
        {
            self.left_out -= 1;
            self.keep_answer(address);
        }
        self.keep_answer(entry);
    }

    fn keep_answer(&mut self, entry: Entry) {
        self.answer_bytes += entry.text.len();
        self.answers.push_back(entry);
        while self.answers.len() > ANSWER_LINES || self.answer_bytes > ANSWER_BYTES {
            let Some(old) = self.answers.pop_front() else {
                break;
            };
            self.answer_bytes -= old.text.len();
            self.left_out += 1;
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Whether nothing was said to the car or the adapter.
    pub fn is_empty(&self) -> bool {
        let waiting = self.round.iter().flat_map(|r| &r.waiting);
        let kept = self.head.iter().chain(&self.answers).chain(&self.lines);
        let mut all = kept.chain(waiting);
        !all.any(|e| e.kind == Kind::Exchange)
    }

    /// The exchanges as they may be sent, oldest first.
    pub fn clean(&self, known: &Known<'_>) -> Vec<String> {
        let lines = self.cleaned(known);
        let exchanges = lines.into_iter().filter(|(e, _)| e.kind == Kind::Exchange);
        exchanges.map(|(_, line)| line).collect()
    }

    /// Everything as it may be sent, oldest first, every line with the
    /// seconds since the start of the program. `#` is a message of the
    /// program, `=` what began, `~` lines that came again or are left out;
    /// the rest are exchanges. Behind the line that counts what is left out
    /// come the answers of the car from that time, and a long row of addresses
    /// where nobody answered is one line.
    pub fn history(&self, known: &Known<'_>) -> Vec<String> {
        let most = self.head.len() + self.answers.len() + self.lines.len() + 1;
        let mut out = Vec::with_capacity(most);
        for (n, (entry, line)) in self.cleaned(known).into_iter().enumerate() {
            if n == self.head.len() && self.left_out > 0 {
                let lines = if self.left_out == 1 { "line" } else { "lines" };
                out.push(format!("~ {} {lines} left out", self.left_out));
            }
            let seconds = f64::from(entry.ms) / 1000.0;
            out.push(match entry.kind {
                Kind::Exchange => format!("{seconds:.2} {line}"),
                Kind::Message => format!("{seconds:.2} # {line}"),
                Kind::Step => format!("{seconds:.2} = {line}"),
                Kind::Again(1, times) => {
                    format!("{seconds:.2} ~ previous line repeated {times} times")
                }
                Kind::Again(lines, times) => {
                    format!("{seconds:.2} ~ previous {lines} lines repeated {times} times")
                }
            });
        }
        without_silent_addresses(out)
    }

    /// Every entry with its cleaned text, in order. One that cannot be read
    /// as what it looked like says so, so none is missing without a word.
    fn cleaned(&self, known: &Known<'_>) -> Vec<(&Entry, String)> {
        let mut asked: Option<Request> = None;
        let waiting = self.round.iter().flat_map(|r| &r.waiting);
        let gap = self.head.len()..=self.head.len() + self.answers.len();
        let mut out = Vec::with_capacity(gap.end() + self.lines.len());
        for (n, entry) in self
            .head
            .iter()
            .chain(&self.answers)
            .chain(&self.lines)
            .chain(waiting)
            .enumerate()
        {
            if gap.contains(&n) && self.left_out > 0 {
                // An answer behind a gap belongs to no question before it.
                asked = None;
            }
            let line = match entry.kind {
                Kind::Exchange => match clean_line(&entry.text, &mut asked) {
                    // Nothing the rules above let through should still be
                    // known. If something is, the whole line goes.
                    Some(line) if holds_known(&line, known) => HIDDEN_LINE.to_string(),
                    Some(line) => line,
                    None => HIDDEN_LINE.to_string(),
                },
                Kind::Message | Kind::Step => {
                    let lines = clean_text(&entry.text, known);
                    let lines: Vec<&str> = lines.lines().map(str::trim).collect();
                    lines.join(" / ")
                }
                Kind::Again(..) => String::new(),
            };
            out.push((entry, line));
        }
        out
    }
}

/// Whether the car answered this question, and the answer says more than that
/// it is there: the values of a drive (01) come all the time, and how a unit
/// calls itself (22 F1xx) is hidden in a report anyway.
fn is_answer(line: &str) -> bool {
    let Some(Line::Exchange(command, answer)) = Line::of(line) else {
        return false;
    };
    let asks = !["AT", "ST", "01", "22F1"]
        .iter()
        .any(|start| command.starts_with(start));
    asks && answer
        .split('|')
        .map(str::trim)
        .any(|part| part.len() >= 4 && part.bytes().all(|b| b.is_ascii_hexdigit() || b == b' '))
}

/// Lines with the same key say the same but for their values: the question,
/// and of the answer how long it is and how it begins.
fn key(kind: Kind, line: &str) -> u64 {
    let mut hash = DefaultHasher::new();
    match (kind, line.split_once("   ->   ")) {
        (Kind::Exchange, Some((command, answer))) => {
            command.hash(&mut hash);
            for part in answer.split('|') {
                part.trim().len().hash(&mut hash);
                // The service and what it repeats of the question; before
                // it on CAN the sender and the length.
                let mut digits = part.bytes().filter(|b| !b.is_ascii_whitespace());
                let start = match digits.clone().next() {
                    Some(b'7') => 7,
                    Some(b'1') => 12,
                    _ => 4,
                };
                digits.by_ref().take(start).for_each(|b| b.hash(&mut hash));
            }
        }
        (Kind::Message, _) => {
            for c in line.bytes().filter(|b| !b.is_ascii_digit()) {
                c.hash(&mut hash);
            }
        }
        // Answers and blocks of a K-line: kind and length. The rest are
        // values, and the counter of a block goes up every time.
        // Of a measuring block also the formulas: another group is another
        // answer, the same one read again is not.
        (Kind::Exchange, None) if line.contains("Block") => {
            line.get(..14).hash(&mut hash);
            let bytes = line.split_once(": ").map_or("", |(_, bytes)| bytes);
            for formula in bytes.split(' ').step_by(3) {
                formula.hash(&mut hash);
            }
        }
        (Kind::Exchange, None) if line.contains("<- ") => {
            (line.len(), line.get(..12)).hash(&mut hash);
        }
        _ => line.hash(&mut hash),
    }
    hash.finish()
}

const HIDDEN_LINE: &str = "[line hidden]";

/// The log as the window shows it. What is on screen gets selected, copied
/// and posted, so every line is cleaned on its way there: exchanges like
/// those of a report, everything else with [`clean_text`]. The names of
/// adapters stay, the user has to see which one is meant.
#[derive(Debug, Default)]
pub struct LogView {
    asked: Option<Request>,
    home: String,
}

impl LogView {
    pub fn new(home: String) -> Self {
        Self { asked: None, home }
    }

    /// The next line of the log, fit to be shown.
    pub fn line(&mut self, line: &str) -> String {
        match clean_line(line, &mut self.asked) {
            Some(exchange) => format!("  {exchange}"),
            None => clean_text(
                line,
                &Known {
                    home: &self.home,
                    ..Known::default()
                },
            ),
        }
    }
}

/// A line of the window ([`LogView`], with the time in front) on its way out
/// of the program. Only here everything in `known` is taken out as well: on
/// the screen the user has to read which adapter is meant.
pub fn clean_shown(line: &str, known: &Known<'_>) -> String {
    let time = |b: &[u8]| {
        b.iter().enumerate().all(|(i, c)| match i {
            2 | 5 => *c == b':',
            8 | 9 => *c == b' ',
            _ => c.is_ascii_digit(),
        })
    };
    let (stamp, rest) = match line.as_bytes().first_chunk::<10>() {
        Some(start) if time(start) => line.split_at(10),
        _ => ("", line),
    };
    let exchange = rest.strip_prefix("  ").is_some_and(|rest| {
        ["> ", "-> ", "<- ", "ELM -> ", "ELM <- ", "TP2 "]
            .iter()
            .any(|start| rest.starts_with(start))
    });
    let clean = match exchange {
        true if holds_known(rest, known) => format!("  {HIDDEN_LINE}"),
        true => rest.to_string(),
        false => clean_text(rest, known),
    };
    format!("{stamp}{clean}")
}

/// The kinds of lines the drivers write (elm327.rs, elm_can.rs, kwp1281.rs,
/// kwp2000.rs, vag_tp20.rs, bmw_kline.rs, tp20.rs).
enum Line<'a> {
    /// "  > 0902   ->   014 | 0:490201575657 | "
    Exchange(&'a str, &'a str),
    /// "   -> Block F6 (Zähler 03)", "   <- Block F6, 17 Bytes",
    /// "   <- Block E7, 6 Bytes: 01 12 F4 24 .. .."
    Block(bool, &'a str),
    /// "   -> 82 10 F1 1A 90 2D", "   fast init -> 81 12 F1 81 05"
    Sent(&'a str),
    /// "   <- 5A 90 57 56 57"
    Received(&'a str),
    /// "   ELM -> ATI", "   ELM <- ELM327 v1.5"
    Setup(bool, &'a str),
    /// "   TP2 -> 740 10 00 03 22 F1 90"
    Frame(bool, &'a str),
}

impl<'a> Line<'a> {
    fn of(line: &'a str) -> Option<Self> {
        if let Some(rest) = line.strip_prefix("  > ") {
            let (command, answer) = rest.split_once("   ->   ")?;
            return Some(Line::Exchange(command, answer));
        }
        let rest = line.strip_prefix("   ")?;
        let two_ways = |name: &str| {
            let rest = rest.strip_prefix(name)?;
            match rest.strip_prefix("-> ") {
                Some(rest) => Some((true, rest)),
                None => rest.strip_prefix("<- ").map(|rest| (false, rest)),
            }
        };
        if let Some((sent, rest)) = two_ways("ELM ") {
            return Some(Line::Setup(sent, rest));
        }
        if let Some((sent, rest)) = two_ways("TP2 ") {
            return Some(Line::Frame(sent, rest));
        }
        if let Some(rest) = rest.strip_prefix("fast init -> ") {
            return Some(Line::Sent(rest));
        }
        let (sent, rest) = two_ways("")?;
        Some(match rest.strip_prefix("Block ") {
            Some(block) => Line::Block(sent, block),
            None if sent => Line::Sent(rest),
            None => Line::Received(rest),
        })
    }
}

fn clean_line(line: &str, asked: &mut Option<Request>) -> Option<String> {
    let arrow = |sent: bool| if sent { "->" } else { "<-" };
    // push() cuts between characters, so up to three bytes earlier.
    let cut = line.len() + 3 >= LINE_BYTES;
    Some(match Line::of(line)? {
        Line::Exchange(command, answer) => {
            let answers: Vec<&str> = answer
                .split('|')
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect();
            format!("> {}", exchange(command, &answers, cut))
        }
        Line::Setup(true, command) => format!("ELM -> {}", adapter_command(command)),
        Line::Setup(false, answer) => format!("ELM <- {}", adapter_answer("ATI", answer)),
        Line::Block(sent, block) => {
            // "F6 (Zähler 03)" and "F6, 17 Bytes": only the numbers. Of a
            // measuring block the bytes as well; kwp1281.rs has left out
            // what is not a plain number.
            let (block, bytes) = block.split_once(": ").unwrap_or((block, ""));
            let kind: String = block.chars().take(2).collect();
            if !is_hex(&kind) || kind.len() != 2 {
                return None;
            }
            let length: String = block
                .chars()
                .skip_while(|c| *c != ',')
                .filter(char::is_ascii_digit)
                .take(3)
                .collect();
            match length.is_empty() {
                true => format!("{} block {kind}", arrow(sent)),
                false if !sent && kind == "E7" && is_reading(bytes) => {
                    format!("<- block E7, {length} bytes: {bytes}")
                }
                false => format!("{} block {kind}, {length} bytes", arrow(sent)),
            }
        }
        Line::Sent(text) => {
            let bytes = parse_bytes(text)?;
            let (target, payload) = unwrap_kwp(&bytes);
            let request = Request::of(payload);
            let head = match target {
                Some(target) => format!("-> to {target:02X}: "),
                None => "-> ".to_string(),
            };
            let out = match &request {
                Some(request) => format!("{head}{}", request.text()),
                None => format!("-> [{} bytes hidden]", bytes.len()),
            };
            *asked = request;
            out
        }
        Line::Received(text) => {
            let bytes = parse_bytes(text)?;
            format!("<- {}", received(&bytes, asked.as_ref(), cut))
        }
        Line::Frame(sent, text) => {
            // Raw frames: a message is spread over them, and the whole one
            // has a line of its own.
            let mut words = text.split_whitespace();
            let id = words.next().filter(|w| w.len() <= 3 && is_hex(w))?;
            format!("TP2 {} {id} [{} bytes hidden]", arrow(sent), words.count())
        }
    })
}

/// "01 12 F4 24 .. ..": up to four fields, each with its formula.
fn is_reading(text: &str) -> bool {
    let words: Vec<&str> = text.split(' ').collect();
    words.len() <= 12
        && words.len().is_multiple_of(3)
        && words.iter().enumerate().all(|(i, word)| {
            (word.len() == 2 && is_hex(word)) || (*word == ".." && !i.is_multiple_of(3))
        })
}

// --- Hex --------------------------------------------------------------------

fn is_hex(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn parse_bytes(text: &str) -> Option<Vec<u8>> {
    let digits = compact(text);
    (is_hex(&digits) && digits.len().is_multiple_of(2)).then(|| to_bytes(&digits))
}

fn compact(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// The bytes of a run of hex digits; an odd digit at the end is left out.
fn to_bytes(digits: &str) -> Vec<u8> {
    digits
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .filter_map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
        .collect()
}

fn spaced(bytes: &[u8]) -> String {
    let all: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
    all.join(" ")
}

// --- Requests ---------------------------------------------------------------

/// The PID of the mileage in mode 01.
const ODOMETER: u8 = 0xA6;

#[derive(Debug)]
struct Request {
    service: u8,
    /// What follows the service, as far as it only names what is asked for.
    ids: Vec<u8>,
    /// Bytes that are not shown.
    hidden: usize,
}

impl Request {
    fn of(payload: &[u8]) -> Option<Self> {
        let (&service, rest) = payload.split_first()?;
        // How many bytes after the service are a question and no data. The
        // services that write or unlock show at most what they are about.
        let shown = match service {
            0x01 | 0x02 | 0x05 | 0x06 | 0x09 => 6,
            0x03 | 0x04 | 0x07 | 0x0A => 1,
            0x10 | 0x11 | 0x1A | 0x21 | 0x27 | 0x3B | 0x3E | 0x81 | 0x82 => 1,
            0x14 | 0x18 | 0x19 => 4,
            0x12 | 0x13 | 0x17 => 3,
            0x22 => 6,
            0x2E..=0x30 => 2,
            0x31 => 3,
            _ => 0,
        };
        let shown = shown.min(rest.len());
        Some(Self {
            service,
            ids: rest[..shown].to_vec(),
            hidden: rest.len() - shown,
        })
    }

    fn text(&self) -> String {
        let mut bytes = vec![self.service];
        bytes.extend(&self.ids);
        match self.hidden {
            0 => spaced(&bytes),
            n => format!("{} [+{n} bytes]", spaced(&bytes)),
        }
    }

    /// The first bytes of a positive answer: the service and what it
    /// repeats of the request.
    fn expected(&self) -> Vec<Vec<u8>> {
        let reply = self.service.wrapping_add(0x40);
        match self.service {
            // Several values in one request: the answer starts with one.
            0x01 => self.ids.iter().map(|&id| vec![reply, id]).collect(),
            0x02 | 0x05 | 0x06 | 0x09 | 0x19 | 0x1A | 0x21 | 0x10 | 0x3E => {
                match self.ids.first() {
                    Some(&id) => vec![vec![reply, id]],
                    None => vec![vec![reply]],
                }
            }
            0x22 if self.ids.len() >= 2 => vec![vec![reply, self.ids[0], self.ids[1]]],
            _ => vec![vec![reply]],
        }
    }

    /// The answer cannot hold a name or a number of the car: values,
    /// fault codes, lists of what is supported. No to everything unknown.
    fn harmless(&self) -> bool {
        if self.hidden > 0 {
            return false;
        }
        match self.service {
            0x01 | 0x02 => !self.ids.is_empty() && !self.ids.contains(&ODOMETER),
            0x03 | 0x04 | 0x05 | 0x06 | 0x07 | 0x0A => true,
            // Which vehicle data there is, not the data.
            0x09 => self.ids == [0],
            0x10 | 0x11 | 0x14 | 0x3E | 0x81 | 0x82 => true,
            0x18 => true,
            // Counting and listing codes. The records behind a code may
            // hold the mileage and more.
            0x19 => matches!(self.ids.first(), Some(0x01 | 0x02 | 0x0A)),
            _ => false,
        }
    }

    /// Lists of codes are long in one piece on the K-line.
    fn longest(&self) -> usize {
        match self.service {
            0x18 | 0x19 => 260,
            _ => 8,
        }
    }
}

/// Whether some of the bytes read as text. Values and codes seldom do; if
/// they do, they go.
fn reads_as_text(bytes: &[u8]) -> bool {
    bytes
        .split(|b| !(b.is_ascii_uppercase() || b.is_ascii_digit()))
        .any(|run| run.len() >= 4)
}

// --- Answers of the adapter -------------------------------------------------

/// What an ELM327 says instead of data.
const STATES: [&str; 18] = [
    "NO DATA",
    "UNABLE TO CONNECT",
    "BUS INIT: OK",
    "BUS INIT: ...OK",
    "BUS INIT: ERROR",
    "BUS INIT: FB ERROR",
    "BUS INIT: ...ERROR",
    "BUS ERROR",
    "BUS BUSY",
    "CAN ERROR",
    "DATA ERROR",
    "FB ERROR",
    "LV RESET",
    "ACT ALERT",
    "BUFFER FULL",
    "STOPPED",
    "OK",
    "?",
];

/// The state a line reports, in the words of the list above and never in its
/// own: a clone may put anything behind them.
fn state(line: &str) -> Option<&'static str> {
    let line = line.trim().to_ascii_uppercase();
    if line.starts_with("SEARCHING") {
        return Some("SEARCHING...");
    }
    STATES.iter().copied().find(|s| match s.len() {
        // "OK" and "?" only on their own.
        1 | 2 => line == *s,
        _ => line.starts_with(s) || line.ends_with(&format!("<{s}")),
    })
}

/// A setting of the adapter. Its own numbers and names (AT@2, AT@3, STSN)
/// are not asked for by the program, and typed in by hand they are hidden.
fn adapter_command(command: &str) -> String {
    let command = compact(command);
    if command.contains('|') {
        let all: Vec<String> = command.split('|').map(adapter_command).collect();
        return all.join(" | ");
    }
    let plain = command.bytes().all(|b| b.is_ascii_alphanumeric());
    if (plain && command.len() <= 14 && !command.starts_with("STSN")) || command == "AT@1" {
        command
    } else {
        "[adapter command]".to_string()
    }
}

fn is_adapter_command(command: &str) -> bool {
    let c = compact(command);
    c.starts_with("AT") || c.starts_with("ST")
}

/// An STPX: its settings, and the digits it sends to the car. Behind other
/// commands of the same line it is the one that is answered.
fn sent_with_header(command: &str) -> Option<(String, String)> {
    let command = compact(command);
    let (before, last) = match command.rsplit_once('|') {
        Some((before, last)) => (format!("{} | ", adapter_command(before)), last),
        None => (String::new(), command.as_str()),
    };
    let parameters = stn::stpx(last)?;
    let mut shown = format!("{before}STPX");
    for (name, value) in parameters.iter().filter(|(name, _)| *name != 'D') {
        // A header has at most eight digits; more would be something else.
        if value.len() > 8 {
            return None;
        }
        shown.push_str(&format!(" {name}:{value}"));
    }
    Some((shown, stn::sent(last)))
}

/// The answer to a setting: what the adapter calls itself, its voltage and
/// protocol, or a state.
fn adapter_answer(command: &str, line: &str) -> String {
    if let Some(state) = state(line) {
        return state.to_string();
    }
    let says_itself = matches!(
        compact(command).as_str(),
        "ATZ" | "ATI" | "ATWS" | "ATD" | "AT@1" | "ATRV" | "ATDP" | "ATDPN" | "STI" | "STDI"
    );
    let printable = line.bytes().all(|b| (0x20..0x7F).contains(&b));
    // The key bytes of a K-line, "1:EF 2:8F": which protocol the unit has.
    let key_bytes = compact(command) == "ATKW"
        && line.len() <= 12
        && line
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || matches!(b, b':' | b' '));
    if key_bytes {
        return line.trim().to_string();
    }
    if says_itself && printable && line.len() <= 48 {
        clean_text(line, &Known::default())
    } else {
        format!("[{} characters hidden]", line.chars().count())
    }
}

// --- Answers of the car -----------------------------------------------------

/// An answer that comes in several frames.
struct Flow {
    /// The digits before the frame counter: the sender, or nothing.
    sender: String,
    next: u8,
}

/// Where the answer of one line starts, in digits, by the headers there are:
/// none, CAN with 11 and 29 bits, K-line and J1850, K-line with a length.
const STARTS: [usize; 5] = [0, 5, 10, 6, 8];

/// Whether whole bytes follow a CAN identifier of that many digits, and the
/// long kind is one diagnosis uses (18DAF110).
fn can_header(digits: &str, id: usize) -> bool {
    digits.len() > id
        && (digits.len() - id).is_multiple_of(2)
        && (id == 3 || digits.get(2..4) == Some("DA"))
}

/// Whether the digits before the answer are a header of that kind. Without
/// this look a byte of a late VIN answer could pass for the answer itself.
fn header_fits(digits: &str, at: usize) -> bool {
    let byte = |n: usize| {
        digits
            .get(n..n + 2)
            .and_then(|b| u8::from_str_radix(b, 16).ok())
            .unwrap_or(0)
    };
    // The digits after a CAN identifier are whole bytes, the first one the
    // length of the message.
    let frame = |id: usize| {
        let bytes = (digits.len() - id) / 2;
        can_header(digits, id) && (1..=7).contains(&byte(id)) && usize::from(byte(id)) < bytes
    };
    let kwp = byte(0) & 0x80 != 0 && byte(2) == 0xF1;
    match at {
        0 => digits.len().is_multiple_of(2),
        5 => frame(3),
        10 => frame(8),
        6 => {
            digits.len().is_multiple_of(2)
                && (kwp || digits.starts_with("486B") || digits.starts_with("416B"))
        }
        _ => digits.len().is_multiple_of(2) && kwp,
    }
}

struct Reader<'a> {
    request: &'a Request,
    expected: Vec<String>,
    flows: Vec<Flow>,
    /// The bytes that are shown, without headers.
    shown: Vec<u8>,
}

impl Reader<'_> {
    fn answers_at(&self, digits: &str, at: usize) -> bool {
        digits
            .get(at..)
            .is_some_and(|d| self.expected.iter().any(|e| d.starts_with(e.as_str())))
    }

    /// "7F 22 31": the unit refuses. Only these three bytes are taken.
    fn refusal(&self, digits: &str) -> Option<String> {
        let refused = format!("7F{:02X}", self.request.service);
        STARTS.iter().find_map(|&at| {
            let rest = digits.get(at..)?;
            // Nothing but a checksum or the filling of the frame after it.
            (rest.starts_with(&refused) && (6..=16).contains(&rest.len()))
                .then(|| digits[..at + 6].to_string())
        })
    }

    /// The line, if it belongs to the answer of a harmless request.
    fn harmless(&mut self, line: &str) -> Option<String> {
        // Without headers: "014", "0:4902...", "1:5A5A...".
        let (counter, digits) = match line.split_once(':') {
            Some((n, rest)) => (Some(u8::from_str_radix(n.trim(), 16).ok()?), compact(rest)),
            None => (None, compact(line)),
        };
        if !is_hex(&digits) {
            return None;
        }
        if let Some(n) = counter {
            if digits.len() > 14 {
                return None;
            }
            if n == 0 && self.answers_at(&digits, 0) {
                self.follow("", 1);
            } else if !self.follows("", n) {
                return None;
            }
            return self.show(format!("{n:X}:{digits}"), &digits);
        }
        if digits.len() == 3 {
            return Some(digits);
        }
        for header in [3, 8] {
            let Some(kind) = digits.as_bytes().get(header) else {
                continue;
            };
            if digits.len() > header + 16 || !can_header(&digits, header) {
                continue;
            }
            if *kind == b'1' && self.answers_at(&digits, header + 4) {
                let sender = digits[..header].to_string();
                self.follow(&sender, 1);
                return self.show(digits.clone(), &digits[header + 4..]);
            }
            let n = digits
                .get(header + 1..header + 2)
                .and_then(|n| u8::from_str_radix(n, 16).ok());
            if *kind == b'2'
                && let Some(n) = n
                && self.follows(&digits[..header], n)
            {
                return self.show(digits.clone(), &digits[header + 2..]);
            }
        }
        let at = STARTS.into_iter().find(|&at| {
            self.answers_at(&digits, at)
                && header_fits(&digits, at)
                && (digits.len() - at) / 2 <= self.request.longest()
        })?;
        self.show(digits.clone(), &digits[at..])
    }

    fn follow(&mut self, sender: &str, next: u8) {
        self.flows.retain(|f| f.sender != sender);
        self.flows.push(Flow {
            sender: sender.to_string(),
            next,
        });
    }

    /// The next frame of an answer whose first one was shown.
    fn follows(&mut self, sender: &str, n: u8) -> bool {
        let Some(flow) = self.flows.iter_mut().find(|f| f.sender == sender) else {
            return false;
        };
        if flow.next != n {
            return false;
        }
        flow.next = (flow.next + 1) % 16;
        true
    }

    fn show(&mut self, line: String, data: &str) -> Option<String> {
        // What was asked is no text, though "41 42" reads as "AB": the
        // voltage of most cars went with it.
        let begins = self.expected.iter().find(|e| data.starts_with(e.as_str()));
        let data = &data[begins.map_or(0, String::len)..];
        // Two answers in a row are two texts.
        if begins.is_some() {
            self.shown.push(0);
        }
        self.shown.extend(to_bytes(data));
        Some(line)
    }
}

/// One request through the adapter and the lines that came back.
fn exchange(command: &str, answers: &[&str], cut: bool) -> String {
    let with_header = sent_with_header(command);
    if with_header.is_none() && is_adapter_command(command) {
        let all: Vec<String> = answers.iter().map(|l| adapter_answer(command, l)).collect();
        return format!("{} -> {}", adapter_command(command), all.join(" | "));
    }
    let (shown, digits) = match with_header {
        Some((shown, digits)) => (format!("{shown}: "), digits),
        None => (String::new(), compact(command)),
    };
    let request = is_hex(&digits)
        .then(|| Request::of(&to_bytes(&digits)))
        .flatten();
    let Some(request) = request else {
        let states: Vec<&str> = answers.iter().filter_map(|l| state(l)).collect();
        return format!("[other command] -> {}", states.join(" | "));
    };
    let expected: Vec<String> = request
        .expected()
        .iter()
        .map(|e| spaced(e).replace(' ', ""))
        .collect();
    let mut reader = Reader {
        request: &request,
        expected,
        flows: Vec::new(),
        shown: Vec::new(),
    };
    let harmless = request.harmless() && !cut;
    // Decided for the whole exchange first: if what would be shown reads as
    // text, nothing of it is.
    let mut seen: Vec<Option<String>> = Vec::new();
    for line in answers {
        let shown = if let Some(state) = state(line) {
            Some(state.to_string())
        } else {
            let digits = compact(line);
            let refusal = is_hex(&digits).then(|| reader.refusal(&digits)).flatten();
            match refusal {
                Some(refusal) => Some(refusal),
                None if harmless => reader.harmless(line),
                None => None,
            }
        };
        seen.push(shown);
    }
    if reads_as_text(&reader.shown) {
        for (shown, line) in seen.iter_mut().zip(answers) {
            if state(line).is_none() {
                *shown = None;
            }
        }
    }
    let mut out: Vec<String> = Vec::new();
    let (mut lines, mut characters) = (0, 0);
    let mut begins = "";
    for (shown, line) in seen.into_iter().zip(answers) {
        match shown {
            Some(text) => out.push(text),
            None => {
                let digits = compact(line);
                if begins.is_empty() {
                    begins = reader
                        .expected
                        .iter()
                        .find(|e| digits.contains(e.as_str()))
                        .map_or("", String::as_str);
                }
                lines += 1;
                characters += digits.chars().count();
            }
        }
    }
    if lines > 0 {
        let begins = match begins {
            "" => String::new(),
            b => format!("{b}.., "),
        };
        out.push(format!(
            "[{begins}{lines} lines, {characters} characters hidden]"
        ));
    }
    if cut {
        out.push("...".to_string());
    }
    format!("{shown}{} -> {}", request.text(), out.join(" | "))
}

// --- K-line and TP 2.0 ------------------------------------------------------

/// The target and the message inside a KWP2000 frame ("82 10 F1 1A 90 2D":
/// format, target, source, message, checksum); anything else is taken as the
/// message itself. A wrong guess hides more, not less: what is shown has to
/// be a known service either way.
fn unwrap_kwp(bytes: &[u8]) -> (Option<u8>, &[u8]) {
    if bytes.len() >= 5 && bytes[0] & 0x80 != 0 {
        let length = usize::from(bytes[0] & 0x3F);
        let (from, length) = match length {
            0 => (4, usize::from(bytes[3])),
            n => (3, n),
        };
        if length > 0 && bytes.len() == from + length + 1 {
            return (Some(bytes[1]), &bytes[from..from + length]);
        }
    }
    (None, bytes)
}

/// A message of a unit on the K-line or over TP 2.0.
fn received(bytes: &[u8], asked: Option<&Request>, cut: bool) -> String {
    let hidden = format!("[{} bytes hidden]", bytes.len());
    let Some(request) = asked else {
        return hidden;
    };
    let (_, payload) = unwrap_kwp(bytes);
    if payload.len() == 3 && payload[0] == 0x7F && payload[1] == request.service {
        return spaced(payload);
    }
    let Some(begins) = request
        .expected()
        .into_iter()
        .find(|e| payload.starts_with(e))
    else {
        return hidden;
    };
    if request.harmless()
        && !cut
        && payload.len() <= request.longest()
        && !reads_as_text(&payload[begins.len()..])
    {
        return spaced(payload);
    }
    format!("[{} .., {} bytes hidden]", spaced(&begins), payload.len())
}
