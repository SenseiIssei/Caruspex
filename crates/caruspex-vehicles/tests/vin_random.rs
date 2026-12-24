//! `decode_vin` and `match_vin` take whatever a control unit answers or
//! somebody types. No text may make them panic.

use caruspex_vehicles::catalog::match_vin;
use caruspex_vehicles::vin::{decode_vin, vin_check_digit, wmi_table};
use std::sync::OnceLock;

const MODELS: &str = include_str!("../../../data/vin/models.csv");
const FRAMES: &str = include_str!("../../../data/vin/frames.csv");

const LETTERS: &[u8] = b"ABCDEFGHJKLMNPRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";
const VIN_CHARS: &[u8] = b"ABCDEFGHJKLMNPRSTUVWXYZ0123456789";

/// Not allowed in a VIN, more than one byte long, or longer in upper case.
const ODD: [&str; 20] = [
    "I", "O", "Q", "-", "*", " ", ";", "|", "[", "\0", "\n", "\t", "\u{7f}", "\u{fffd}", "ä", "ß",
    "ŉ", "ﬁ", "車", "🚗",
];

/// The same numbers in every run (xorshift), so a failure can be repeated.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % end as u64) as usize
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }

    fn fill(&mut self, text: &mut String, length: usize, from: &[u8]) {
        while text.len() < length {
            text.push(char::from(self.pick(from)));
        }
    }
}

/// The rows of a table, split into its columns.
fn rows(table: &'static str) -> Vec<Vec<&'static str>> {
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| line.split(';').collect())
        .collect()
}

fn models() -> &'static [Vec<&'static str>] {
    static ROWS: OnceLock<Vec<Vec<&str>>> = OnceLock::new();
    ROWS.get_or_init(|| rows(MODELS))
}

fn frames() -> &'static [Vec<&'static str>] {
    static ROWS: OnceLock<Vec<Vec<&str>>> = OnceLock::new();
    ROWS.get_or_init(|| rows(FRAMES))
}

/// 17 characters with a known maker code, every second one with a code of the
/// model table behind it.
fn vin(random: &mut Random) -> String {
    let row = &models()[random.below(models().len())];
    let of_row: Vec<&str> = row[0].split(' ').filter(|w| !w.is_empty()).collect();
    let mut text = if of_row.is_empty() || random.below(2) == 0 {
        let makers = wmi_table();
        makers[random.below(makers.len())].wmi.to_string()
    } else {
        random.pick(&of_row).to_string()
    };
    random.fill(&mut text, 3, VIN_CHARS);
    if random.below(2) == 0 {
        let at: usize = row[1].parse().expect("a position");
        random.fill(&mut text, at - 1, VIN_CHARS);
        let codes: Vec<&str> = row[2].split(' ').collect();
        let mut code = random.pick(&codes).bytes();
        while let Some(c) = code.next() {
            let one = match c {
                b'[' => {
                    let class: Vec<u8> = code.by_ref().take_while(|&c| c != b']').collect();
                    random.pick(&class)
                }
                b'#' => random.pick(DIGITS),
                b'@' => random.pick(LETTERS),
                b'?' => random.pick(VIN_CHARS),
                c => c,
            };
            text.push(char::from(one));
        }
    }
    // Real ones end in a serial number.
    random.fill(&mut text, 11, VIN_CHARS);
    random.fill(&mut text, 17, DIGITS);
    if random.below(2) == 0 {
        let digit = vin_check_digit(&text);
        text.replace_range(8..9, &digit.to_string());
    }
    text
}

/// Shorter, longer, with characters that do not belong there, frame numbers.
fn other(random: &mut Random) -> String {
    let mut text = vin(random);
    match random.below(5) {
        0 => text.truncate(random.below(17)),
        1 => {
            let length = 18 + random.below(60);
            random.fill(&mut text, length, VIN_CHARS);
        }
        // One of them in the place of a character, or in between.
        2 => {
            for _ in 0..=random.below(3) {
                let mut chars: Vec<String> = text.chars().map(String::from).collect();
                let at = random.below(chars.len());
                let odd = random.pick(&ODD);
                if random.below(2) == 0 {
                    chars[at] = odd.to_string();
                } else {
                    chars.insert(at, odd.to_string());
                }
                text = chars.concat();
            }
        }
        3 => {
            text = (0..random.below(24)).map(|_| random.pick(&ODD)).collect();
        }
        _ => {
            let codes: Vec<&str> = frames()[random.below(frames().len())][5]
                .split(' ')
                .collect();
            text = random.pick(&["", "DAA-", "-"]).to_string();
            text += random.pick(&codes);
            text += random.pick(&["", "-", "--", " - "]);
            let length = text.len() + random.below(9);
            random.fill(&mut text, length, DIGITS);
        }
    }
    text
}

/// 24,000 texts, shared out among eight threads.
#[test]
fn no_text_makes_the_decoder_panic() {
    let named: usize = std::thread::scope(|scope| {
        let threads: Vec<_> = (1..=8u64)
            .map(|seed| {
                scope.spawn(move || {
                    let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                    let mut named = 0;
                    for i in 0..3000 {
                        let text = if i % 2 == 0 {
                            vin(&mut random)
                        } else {
                            other(&mut random)
                        };
                        // The text of a failed look-up is what one needs.
                        let result = std::panic::catch_unwind(|| {
                            let found = match_vin(&decode_vin(&text, 2026));
                            found.generation.is_some() || !found.alternatives.is_empty()
                        });
                        named += usize::from(result.unwrap_or_else(|_| panic!("{text:?}")));
                    }
                    named
                })
            })
            .collect();
        threads
            .into_iter()
            .map(|t| t.join().expect("no panic"))
            .sum()
    });
    // The texts must reach the tables, not end at the first check.
    assert!(named > 4000, "only {named} name a model");
}
