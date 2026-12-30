//! Cuts out of free text (error messages, crash reports, what the user
//! typed) whatever could name a car or a person. The one place for this: the
//! crash report and the problem report both go through [`clean_text`].
//!
//! The rules look at the original text and mark what has to go, so none of
//! them can break up something another one would have found. They would
//! rather take a harmless number than leave a serial number.

use std::ops::Range;

use crate::stn::is_command_word;

/// What a marked place is replaced with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Keep,
    Vin,
    Hex,
    Home,
    Address,
    Removed,
}

impl Mark {
    fn text(self) -> &'static str {
        match self {
            Mark::Keep => "",
            Mark::Vin => "<VIN>",
            Mark::Hex => "<hex>",
            Mark::Home => "~",
            Mark::Address => "<address>",
            Mark::Removed => "<removed>",
        }
    }
}

/// What the program knows about this car and this computer. It is taken out
/// wherever it appears, also where no general rule would recognise it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Known<'a> {
    /// VINs of the connected car and of the garage.
    pub vins: &'a [&'a str],
    /// Port, Bluetooth and network names, addresses, number plates, names of
    /// cars, notes, the name of the user.
    pub names: &'a [&'a str],
    /// The home folder.
    pub home: &'a str,
}

/// Numbers with six and more digits that say nothing about anybody.
const BAUD_RATES: [&str; 8] = [
    "115200", "128000", "230400", "250000", "256000", "460800", "500000", "921600",
];

struct Text {
    chars: Vec<char>,
    marks: Vec<Mark>,
}

impl Text {
    fn mark(&mut self, range: Range<usize>, mark: Mark) {
        for m in &mut self.marks[range] {
            if *m == Mark::Keep {
                *m = mark;
            }
        }
    }

    fn word(&self, range: &Range<usize>) -> String {
        self.chars[range.clone()].iter().collect()
    }

    /// Runs of characters `inside` accepts.
    fn runs(&self, inside: impl Fn(char) -> bool) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let mut start = None;
        for (i, &c) in self.chars.iter().enumerate() {
            match (inside(c), start) {
                (true, None) => start = Some(i),
                (false, Some(from)) => {
                    out.push(from..i);
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(from) = start {
            out.push(from..self.chars.len());
        }
        out
    }

    fn finish(self) -> String {
        let mut out = String::with_capacity(self.chars.len());
        let mut last = Mark::Keep;
        for (&c, &mark) in self.chars.iter().zip(&self.marks) {
            if mark == Mark::Keep {
                out.push(c);
            } else if mark != last {
                out.push_str(mark.text());
            }
            last = mark;
        }
        out
    }
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn vin_char(c: char) -> bool {
    (c.is_ascii_uppercase() && !matches!(c, 'I' | 'O' | 'Q')) || c.is_ascii_digit()
}

fn digits(word: &str) -> usize {
    word.chars().filter(char::is_ascii_digit).count()
}

/// Finds `target` in `have` (character with its place in the text), where at
/// most `gap` other characters stand between two of them.
fn find_spread(have: &[(usize, char)], target: &[char], gap: usize) -> Vec<Range<usize>> {
    have.windows(target.len())
        .filter(|w| {
            w.iter().zip(target).all(|(h, t)| h.1 == *t)
                && w.windows(2).all(|p| p[1].0 - p[0].0 <= gap + 1)
        })
        .map(|w| w[0].0..w[w.len() - 1].0 + 1)
        .collect()
}

/// The serial number of a VIN the program knows, as text and as hex digits,
/// with whatever stands between the characters.
fn mark_known_vin(text: &mut Text, vin: &str) {
    let vin: Vec<char> = vin
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if vin.len() != 17 {
        // The number of an old car, from before 1981.
        mark_name(text, &vin.iter().collect::<String>(), Mark::Vin);
        return;
    }
    let have: Vec<(usize, char)> = text
        .chars
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_ascii_alphanumeric())
        .map(|(i, c)| (i, c.to_ascii_uppercase()))
        .collect();
    for part in vin[9..].windows(5) {
        for found in find_spread(&have, part, 4) {
            text.mark(found, Mark::Vin);
        }
    }
    let hex: Vec<char> = vin[9..]
        .iter()
        .flat_map(|&c| format!("{:02X}", c as u32).chars().collect::<Vec<_>>())
        .collect();
    // Four characters of the serial number; between two of them there may be
    // the header of the next frame.
    for part in hex.windows(8).step_by(2) {
        for found in find_spread(&have, part, 16) {
            text.mark(found, Mark::Hex);
        }
    }
}

/// A name the program knows, whatever the case, as a word of its own.
fn mark_name(text: &mut Text, name: &str, mark: Mark) {
    let name: Vec<char> = name.trim().chars().map(lower).collect();
    if name.len() < 3 {
        return;
    }
    let mut i = 0;
    while i + name.len() <= text.chars.len() {
        let end = i + name.len();
        let same = text.chars[i..end]
            .iter()
            .zip(&name)
            .all(|(&a, &b)| lower(a) == b);
        let edge = |outside: Option<&char>, inside: char| {
            !(inside.is_alphanumeric() && outside.is_some_and(|c| c.is_alphanumeric()))
        };
        if same
            && edge(i.checked_sub(1).and_then(|p| text.chars.get(p)), name[0])
            && edge(text.chars.get(end), name[name.len() - 1])
        {
            text.mark(i..end, mark);
            i = end;
        } else {
            i += 1;
        }
    }
}

/// The folder of a user, also of another one: C:\Users\name, /home/name.
fn mark_user_folders(text: &mut Text) {
    let slash = |c: char| c == '\\' || c == '/';
    let mut i = 0;
    while i < text.chars.len() {
        let before = i == 0 || !text.chars[i - 1].is_alphanumeric();
        let folder = ["users", "home", "documents and settings"]
            .iter()
            .find(|f| {
                before
                    && f.chars()
                        .enumerate()
                        .all(|(k, c)| text.chars.get(i + k).is_some_and(|&x| lower(x) == c))
            });
        let Some(folder) = folder else {
            i += 1;
            continue;
        };
        let mut at = i + folder.chars().count();
        if !(i > 0 && slash(text.chars[i - 1]) && text.chars.get(at).is_some_and(|&c| slash(c))) {
            i += 1;
            continue;
        }
        while text.chars.get(at).is_some_and(|&c| slash(c)) {
            at += 1;
        }
        // A name may have spaces in it, so it ends at the next slash of the
        // line; without one it is the rest of the line.
        let end = text.chars[at..]
            .iter()
            .position(|&c| slash(c) || matches!(c, '\n' | '"' | '\''))
            .map_or(text.chars.len(), |n| at + n);
        text.mark(at..end, Mark::Home);
        i = end.max(i + 1);
    }
}

/// Folders right under a drive that name nobody: those of the system, of the
/// build in a call chain ("D:\a"), and those [`mark_user_folders`] sees to.
const PLAIN_FOLDERS: [&str; 8] = [
    "users",
    "documents and settings",
    "program files",
    "program files (x86)",
    "programdata",
    "windows",
    "rustc",
    "a",
];

/// Folders and files outside the home folder: "D:\Smith Ltd\golf.rec",
/// "\\NAS-Smith\cars", "/media/smith/STICK". Drive and kind of file stay.
fn mark_other_folders(text: &mut Text) {
    let slash = |c: char| c == '\\' || c == '/';
    let mut i = 0;
    while i < text.chars.len() {
        let Some(from) = path_outside(&text.chars, i) else {
            i += 1;
            continue;
        };
        let to = text.chars[from..]
            .iter()
            .position(|c| matches!(c, '\n' | '"' | ':' | '<' | '>' | '|' | '*' | '?'))
            .map_or(text.chars.len(), |n| from + n);
        let path = &text.chars[from..to];
        let name = path.iter().rposition(|&c| slash(c)).map_or(0, |n| n + 1);
        // Names have spaces in them, so without an ending nobody knows where
        // one is over: then everything goes.
        let end = (name..path.len())
            .find(|&dot| {
                let ending = &path[dot + 1..];
                let length = ending
                    .iter()
                    .position(|c| !c.is_ascii_alphanumeric())
                    .unwrap_or(ending.len());
                path[dot] == '.' && (1..=6).contains(&length) && ending[0].is_ascii_alphabetic()
            })
            .unwrap_or(path.len());
        text.mark(from..from + end, Mark::Removed);
        i = to.max(i + 1);
    }
}

/// Where the first folder begins that may name somebody, if a path outside
/// the home folder begins at `at`.
fn path_outside(chars: &[char], at: usize) -> Option<usize> {
    let slash = |i: usize| chars.get(i).is_some_and(|&c| c == '\\' || c == '/');
    let begins = |from: usize, word: &str| {
        word.chars()
            .enumerate()
            .all(|(k, c)| chars.get(from + k).is_some_and(|&x| lower(x) == c))
    };
    let before = at.checked_sub(1).map(|p| chars[p]);
    if before.is_some_and(char::is_alphanumeric) {
        return None;
    }
    if chars[at].is_ascii_alphabetic() && chars.get(at + 1) == Some(&':') && slash(at + 2) {
        let mut from = at + 3;
        while slash(from) {
            from += 1;
        }
        let plain = PLAIN_FOLDERS
            .iter()
            .any(|f| begins(from, f) && slash(from + f.chars().count()));
        return (!plain).then_some(from);
    }
    if chars[at] == '\\' && chars.get(at + 1) == Some(&'\\') {
        // Not "\\?\D:\", which is a drive like any other, nor a drive with
        // its slashes doubled.
        let alone = before.is_none_or(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '('));
        let named = alone && chars.get(at + 2).is_some_and(|c| c.is_alphanumeric());
        return named.then_some(at + 2);
    }
    [
        "/run/media/",
        "/media/",
        "/mnt/",
        "/volumes/",
        "/srv/",
        "/storage/",
    ]
    .iter()
    .find(|root| begins(at, root))
    .map(|root| at + root.len())
}

/// Mail, web, network and Bluetooth addresses, one word at a time.
fn mark_addresses(text: &mut Text) {
    for word in text.runs(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '(' | ')' | ',')) {
        let w = text.word(&word).to_lowercase();
        let bare = w.trim_matches(|c: char| matches!(c, '.' | ':' | ';' | '[' | ']' | '<' | '>'));
        let mail = bare
            .split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && b.contains('.'));
        let hex_groups = |sep: char| {
            let groups: Vec<&str> = bare.split(sep).collect();
            groups
                .iter()
                .all(|g| g.len() <= 12 && g.chars().all(|c| c.is_ascii_hexdigit()))
                .then_some(groups.len())
        };
        // fe80::1, 00:04:3e:12:34:56 and 00-04-3e-12-34-56, a UUID.
        let hex = bare.split(['%', '/']).next().is_some_and(|host| {
            host.matches(':').count() >= 2
                && host.chars().any(|c| c.is_ascii_hexdigit())
                && host.chars().all(|c| c.is_ascii_hexdigit() || c == ':')
        }) || hex_groups('-').is_some_and(|n| n >= 5);
        let four = {
            let host = bare.split([':', '/']).next().unwrap_or("");
            let host = host.trim_start_matches(|c: char| !c.is_ascii_digit());
            let parts: Vec<&str> = host.split('.').collect();
            parts.len() == 4 && parts.iter().all(|p| p.parse::<u8>().is_ok())
        };
        let host = bare.split([':', '/']).next().unwrap_or("");
        let local = [".local", ".lan", ".box", ".home", ".internal"]
            .iter()
            .any(|end| host.ends_with(end));
        if mail || hex || four || local || bare.contains("://") {
            text.mark(word, Mark::Address);
        }
    }
}

/// Single words: VINs, serial numbers, long hex numbers.
fn mark_words(text: &mut Text, words: &[Range<usize>]) {
    for range in words {
        let word = text.word(range);
        let len = word.len();
        let count = digits(&word);
        let letters = len - count;
        let hex = |s: &str| s.chars().all(|c| c.is_ascii_hexdigit());
        // "h0123456789abcdef" is how a call chain numbers a function.
        let hash = len == 17 && word.strip_prefix('h').is_some_and(hex);
        let mark = if len == 17 && !hash && count > 0 && letters > 0 && !is_command_word(&word) {
            Mark::Vin
        } else if hash || (len >= 8 && hex(&word)) {
            Mark::Hex
        } else if BAUD_RATES.contains(&word.as_str())
            // Error numbers of Windows say what went wrong, not where.
            || (len == 10 && word.starts_with("0x80"))
        {
            continue;
        } else if count >= 6 || (len >= 12 && count >= 4) {
            Mark::Removed
        } else {
            continue;
        };
        text.mark(range.clone(), mark);
    }
    // A VIN written in groups: "WVW ZZZ 1K Z 6W 123456".
    for from in 0..words.len() {
        let mut whole = String::new();
        for to in from..words.len() {
            let word = text.word(&words[to]);
            // Nobody writes a VIN with a colon in it; a command for the
            // adapter does: "STPX H:740,D:2101".
            let apart = to > from
                && (words[to].start - words[to - 1].end != 1
                    || matches!(text.chars[words[to - 1].end], ':' | ',' | '|'));
            if apart || is_command_word(&word) {
                break;
            }
            whole.push_str(&word);
            if whole.len() >= 17 {
                let count = digits(&whole);
                if whole.len() == 17
                    && whole.chars().all(vin_char)
                    && count >= 4
                    && whole.len() - count >= 3
                {
                    text.mark(words[from].start..words[to].end, Mark::Vin);
                }
                break;
            }
        }
    }
}

/// "SN12345", "WSC 06325": numbers too short to stand out, but the word
/// before them says that they are the one of a device or a workshop.
fn mark_labelled(text: &mut Text, words: &[Range<usize>]) {
    const LABELS: [&str; 4] = ["sn", "wsc", "serial", "seriennummer"];
    const SLOW_RATES: [&str; 5] = ["9600", "10400", "19200", "38400", "57600"];
    for (n, range) in words.iter().enumerate() {
        let word = text.word(range).to_lowercase();
        let number = |w: &str| w.len() >= 4 && w.bytes().all(|b| b.is_ascii_digit());
        if LABELS
            .iter()
            .any(|l| word.strip_prefix(l).is_some_and(number))
        {
            text.mark(range.clone(), Mark::Removed);
        }
        let Some(next) = words.get(n + 1) else {
            break;
        };
        let gap = &text.chars[range.end..next.start];
        let value = text.word(next);
        if LABELS.contains(&word.as_str())
            && gap.len() <= 3
            && !gap.contains(&'\n')
            && digits(&value) >= 4
            && !SLOW_RATES.contains(&value.as_str())
            && !BAUD_RATES.contains(&value.as_str())
        {
            text.mark(next.clone(), Mark::Removed);
        }
    }
}

/// Bytes one after another, in the ways a program prints them: "49 02 01",
/// "0x49, 0x02, 0x01", "[73, 2, 1, 87, 86]", "\x57\x56\x57", "'W', 'V', 'W'".
fn mark_bytes(text: &mut Text, words: &[Range<usize>]) {
    type Rule = (fn(&str) -> bool, usize, bool);
    fn is_hex(s: &str) -> bool {
        s.chars().all(|c| c.is_ascii_hexdigit())
    }
    let rules: [Rule; 5] = [
        // Two digits, but not "10.15.07": a dot makes it a version.
        (
            |w| {
                let w = w.to_ascii_lowercase();
                let bare = w.strip_prefix("0x").or(w.strip_prefix('x'));
                match bare {
                    Some(b) => (1..=2).contains(&b.len()) && is_hex(b),
                    None => w.len() == 2 && is_hex(&w),
                }
            },
            3,
            false,
        ),
        (|w| w.len() == 2 && is_hex(w), 5, true),
        (|w| w.len() <= 3 && w.parse::<u8>().is_ok(), 5, true),
        (|w| w.len() == 1, 5, true),
        (|w| w.len() == 4 && is_hex(w), 3, false),
    ];
    for (fits, least, dots) in rules {
        let mut from = 0;
        while from < words.len() {
            let mut to = from;
            while to < words.len()
                && fits(&text.word(&words[to]))
                && (to == from || {
                    let gap = &text.chars[words[to - 1].end..words[to].start];
                    // "24.04 x86_64" is a system with its version.
                    let processor = *gap == ['_']
                        && text.word(&words[to - 1]) == "x86"
                        && text.word(&words[to]) == "64";
                    gap.len() <= 4 && (dots || !gap.contains(&'.')) && !processor
                })
            {
                to += 1;
            }
            if to - from >= least {
                text.mark(words[from].start..words[to - 1].end, Mark::Hex);
            }
            from = to.max(from + 1);
        }
    }
}

/// "48.13743": four and more decimals are a place on the map or a measured
/// value, and the message says as much without it.
fn mark_places(text: &mut Text, words: &[Range<usize>]) {
    for pair in words.windows(2) {
        let number = |r: &Range<usize>| text.chars[r.clone()].iter().all(char::is_ascii_digit);
        if pair[1].start - pair[0].end == 1
            && matches!(text.chars[pair[0].end], '.' | ',')
            && number(&pair[0])
            && number(&pair[1])
            && pair[0].len() <= 3
            && pair[1].len() >= 4
            // Not the end of a version, "10.0.26100".
            && (pair[0].start == 0 || text.chars[pair[0].start - 1] != '.')
        {
            text.mark(pair[0].start..pair[1].end, Mark::Removed);
        }
    }
}

impl Text {
    fn new(text: &str) -> Self {
        // Characters nobody sees could hide what stands around them.
        let chars: Vec<char> = text
            .chars()
            .filter(|&c| {
                (!c.is_control() || c == '\n' || c == '\t')
                    && !matches!(c, '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}'
                        | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
            })
            .collect();
        Self {
            marks: vec![Mark::Keep; chars.len()],
            chars,
        }
    }

    /// What an earlier pass has put in stays as it is, also when a car is
    /// called "hex".
    fn mark_replaced(&mut self) {
        for mark in [Mark::Vin, Mark::Hex, Mark::Address, Mark::Removed] {
            let sign: Vec<char> = mark.text().chars().collect();
            for at in 0..self.chars.len() {
                if self.chars[at..].starts_with(&sign) {
                    self.mark(at..at + sign.len(), mark);
                }
            }
        }
    }

    fn mark_known(&mut self, known: &Known<'_>) {
        if known.home.len() > 3 {
            mark_name(self, known.home, Mark::Home);
            // Call chains may show the other kind of slash.
            mark_name(self, &known.home.replace('\\', "/"), Mark::Home);
            let user = known.home.rsplit(['\\', '/']).next().unwrap_or("");
            mark_name(self, user, Mark::Home);
        }
        for vin in known.vins {
            mark_known_vin(self, vin);
        }
        for name in known.names {
            mark_name(self, name, Mark::Removed);
        }
    }
}

/// Whether something of `known` stands in the text.
pub fn holds_known(text: &str, known: &Known<'_>) -> bool {
    let mut text = Text::new(text);
    text.mark_known(known);
    text.marks.iter().any(|&m| m != Mark::Keep)
}

/// Which characters of one line [`clean_text`] takes out. For a text without
/// control characters, which it drops, so the places would not fit.
pub(crate) fn private_places(line: &str, known: &Known<'_>) -> Vec<bool> {
    let marked = marked(line, known);
    if marked.chars.len() != line.chars().count() {
        return vec![true; line.chars().count()];
    }
    marked.marks.iter().map(|&m| m != Mark::Keep).collect()
}

/// The text without VINs, serial numbers, bytes of the traffic, addresses,
/// folders of users and everything in `known`.
pub fn clean_text(text: &str, known: &Known<'_>) -> String {
    let mut text = clean_once(text, known);
    // With a word gone, what is left can look like an address or a name that
    // it was not before. Every pass leaves less, so this ends.
    loop {
        let again = clean_once(&text, known);
        if again == text {
            return text;
        }
        text = again;
    }
}

fn clean_once(text: &str, known: &Known<'_>) -> String {
    marked(text, known).finish()
}

fn marked(text: &str, known: &Known<'_>) -> Text {
    let mut text = Text::new(text);
    text.mark_replaced();
    let words = text.runs(|c| c.is_ascii_alphanumeric());
    text.mark_known(known);
    mark_user_folders(&mut text);
    mark_other_folders(&mut text);
    mark_addresses(&mut text);
    mark_words(&mut text, &words);
    mark_labelled(&mut text, &words);
    mark_bytes(&mut text, &words);
    mark_places(&mut text, &words);
    text
}
