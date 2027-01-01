//! Chinese, Japanese and Korean names of cars in a search query. A Golf is a
//! 高尔夫 in China, a ゴルフ in Japan and a 골프 in Korea, and nothing in the
//! catalog says so; the tables for it are generated from Wikidata.

use crate::catalog::{brand_info, plain_character};
use crate::generated::names::{CHARACTERS, CHINESE, JAPANESE, KOREAN};

#[derive(Clone, Copy, PartialEq)]
enum Language {
    Chinese,
    Japanese,
    Korean,
}

/// A name of the table in the query.
struct Piece {
    start: usize,
    end: usize,
    /// What it stands for: a brand, or brand and model.
    targets: Vec<&'static str>,
}

/// What to search for instead of a query in one of the three languages, in
/// Latin letters. Each step holds queries that are equally likely; the next
/// one is only for the case that this one finds nothing. Empty when no name of
/// the tables is in it.
pub(crate) fn readings(query: &str) -> Vec<Vec<String>> {
    let has = |script| query.chars().any(|c| script_of(c) == Some(script));
    // Japanese writes 日産 without kana, so it is the second guess.
    let languages: &[Language] = if has(Script::Kana) {
        &[Language::Japanese]
    } else if has(Script::Hangul) {
        &[Language::Korean]
    } else if has(Script::Han) {
        &[Language::Chinese, Language::Japanese]
    } else {
        &[]
    };
    for &language in languages {
        let text = plain(query, language);
        let pieces = pieces(&text, language);
        if !pieces.is_empty() {
            return steps(&text, &pieces, language);
        }
    }
    Vec::new()
}

fn steps(text: &[char], pieces: &[Piece], language: Language) -> Vec<Vec<String>> {
    let brands: Vec<&Piece> = pieces.iter().filter(|p| p.names_brand()).collect();
    // What a name can mean beside the brands in the query: 丰田海狮 is a Toyota
    // and not the BYD of that name. 一汽大众 is a maker and its brand, either
    // can be the one of the catalog.
    let fitting = |piece: &Piece| -> Vec<&'static str> {
        let others = brands.iter().filter(|p| p.start != piece.start);
        let said: Vec<&str> = others.flat_map(|p| p.brands()).collect();
        let targets = piece.targets.iter().copied();
        targets
            .filter(|t| said.is_empty() || said.contains(&brand_of(t)))
            .collect()
    };
    let rest = without(text, pieces);

    // The longest name says the most: in 东风风行菱智 it is the last one. Between
    // words the first one is the car, and what follows is its trim level.
    let model = pieces
        .iter()
        .map(|p| (p, fitting(p)))
        .filter(|(_, targets)| targets.iter().any(|t| brand_info(t).is_none()))
        .max_by_key(|(p, _)| {
            let rank = match language {
                Language::Chinese => p.end - p.start,
                Language::Japanese | Language::Korean => text.len() - p.start,
            };
            (!p.names_brand(), rank)
        });
    let mut steps = Vec::new();
    if let Some((_, targets)) = model {
        steps.push(with(&targets, &rest));
        // "途观L" is a Tiguan, whatever the catalog knows of an L.
        let year: String = rest
            .split_whitespace()
            .filter(|w| w.len() == 4 && w.bytes().all(|c| c.is_ascii_digit()))
            .collect::<Vec<_>>()
            .join(" ");
        if year != rest {
            steps.push(with(&targets, &year));
        }
    } else {
        // The maker stands before its brand, so the last one comes first.
        for brand in brands.iter().rev() {
            steps.push(with(&brand.targets, &rest));
        }
    }
    steps
}

impl Piece {
    fn brands(&self) -> impl Iterator<Item = &'static str> {
        let whole = |t: &&str| brand_info(t).is_some();
        self.targets.iter().copied().filter(whole)
    }

    fn names_brand(&self) -> bool {
        self.brands().next().is_some()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Script {
    Han,
    Kana,
    Hangul,
}

fn script_of(c: char) -> Option<Script> {
    match c {
        '\u{3400}'..='\u{9fff}' => Some(Script::Han),
        '\u{3041}'..='\u{3096}' | 'ゝ' | 'ゞ' | 'ァ'..='ヺ' | 'ー'..='ヾ' => {
            Some(Script::Kana)
        }
        '\u{ac00}'..='\u{d7af}' => Some(Script::Hangul),
        _ => None,
    }
}

/// Signs that are not part of a name: "阿尔法·罗密欧", "五菱 宏光".
fn is_gap(c: char) -> bool {
    c.is_whitespace() || "·・•･.-\u{2013}_=\"'“”「」".contains(c)
}

/// The query in lower case and in the one spelling of the tables: simplified
/// characters for Chinese, katakana with バ for ヴァ for Japanese. Without the
/// words for a model year: "2018款" is 2018.
fn plain(query: &str, language: Language) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(query.len());
    let mut after_vu = false;
    for c in query.chars().flat_map(char::to_lowercase) {
        let c = match plain_character(c) {
            Some(plain) => char::from(plain).to_ascii_lowercase(),
            None if language == Language::Chinese => simplified(c),
            None if language == Language::Japanese => katakana(c),
            None => c,
        };
        let vowel = "ァィェォ".chars().position(|small| small == c);
        if let Some(syllable) = vowel
            .filter(|_| after_vu)
            .and_then(|i| "バビベボ".chars().nth(i))
        {
            out.pop();
            out.push(syllable);
            after_vu = false;
            continue;
        }
        after_vu = c == 'ヴ';
        let after_year = out
            .iter()
            .rev()
            .find(|c| !c.is_whitespace())
            .is_some_and(char::is_ascii_digit);
        out.push(match c {
            'ヴ' => 'ブ',
            '年' | '款' | '년' if after_year => ' ',
            _ => c,
        });
    }
    out
}

/// Hiragana as katakana.
fn katakana(c: char) -> char {
    match c {
        '\u{3041}'..='\u{3096}' | 'ゝ' | 'ゞ' => char::from_u32(c as u32 + 0x60).unwrap_or(c),
        _ => c,
    }
}

fn simplified(c: char) -> char {
    if script_of(c) != Some(Script::Han) {
        return c;
    }
    let mut pairs = CHARACTERS.chars();
    while let (Some(traditional), Some(simple)) = (pairs.next(), pairs.next()) {
        if traditional == c {
            return simple;
        }
    }
    c
}

/// Every name of a table with what it stands for.
fn names(language: Language) -> impl Iterator<Item = (&'static str, &'static str)> {
    let table = match language {
        Language::Chinese => CHINESE,
        Language::Japanese => JAPANESE,
        Language::Korean => KOREAN,
    };
    table.lines().flat_map(|line| {
        let (targets, names) = line.split_once('\t').unwrap_or((line, ""));
        names.split('\t').map(move |name| (name, targets))
    })
}

/// The names in the text from left to right, the longest one at each place.
fn pieces(text: &[char], language: Language) -> Vec<Piece> {
    // Start, end and targets, and whether the name is a short one.
    let mut found: Vec<(usize, usize, &'static str, bool)> = Vec::new();
    for (name, targets) in names(language) {
        let mut letters = name.chars();
        let Some(first) = letters.next() else {
            continue;
        };
        for at in (0..text.len()).filter(|&at| text[at] == first) {
            if let Some(end) = end_of(name, text, at) {
                let longest = if language == Language::Chinese { 1 } else { 2 };
                let short = letters.clone().nth(longest - 1).is_none();
                found.push((at, end, targets, short));
            }
        }
    }
    found.sort_by_key(|&(start, end, ..)| (start, std::cmp::Reverse(end)));

    let script = |at: usize| text.get(at).copied().and_then(script_of);
    let one_word = |at: usize| at > 0 && script(at).is_some() && script(at - 1) == script(at);
    let mut out: Vec<Piece> = Vec::new();
    for &(start, end, targets, short) in &found {
        let free = out.last().map_or(0, |p| p.end);
        if start < free {
            continue;
        }
        let end = end + ending(&text[end..], language);
        // A short name is a car only as a word of its own: 汉 is a BYD, but
        // also the first half of 汉兰达 and of many words, and a ミニバン is no
        // Mini. In Japanese and Korean the next name may follow directly.
        let next = language != Language::Chinese && found.iter().any(|f| f.0 == end);
        if short && (one_word(end) && !next || start != free && one_word(start)) {
            continue;
        }
        out.push(Piece {
            start,
            end,
            targets: targets.split('|').collect(),
        });
    }
    out
}

/// Length of the word for a car or its maker behind a name: "기아차", "日産自動車".
fn ending(text: &[char], language: Language) -> usize {
    let words: &[&str] = match language {
        Language::Chinese => &[],
        Language::Japanese => &["自動車"],
        Language::Korean => &["자동차", "차"],
    };
    words
        .iter()
        .map(|word| (word, word.chars().count()))
        .find(|(word, len)| word.chars().eq(text.iter().copied().take(*len)))
        .map_or(0, |(_, len)| len)
}

/// Where the name ends that starts at this place of the text.
fn end_of(name: &str, text: &[char], start: usize) -> Option<usize> {
    let mut at = start;
    let mut last = ' ';
    for c in name.chars() {
        while last != ' ' && text.get(at).copied().is_some_and(is_gap) {
            at += 1;
        }
        if text.get(at) != Some(&c) {
            return None;
        }
        last = c;
        at += 1;
    }
    // Not in the middle of a word or number: "a级" is not in "cla级".
    let one_word = |a: Option<&char>, b: Option<&char>| {
        a.zip(b).is_some_and(|(a, b)| {
            a.is_ascii_digit() && b.is_ascii_digit()
                || a.is_ascii_alphabetic() && b.is_ascii_alphabetic()
        })
    };
    let before = start.checked_sub(1).and_then(|i| text.get(i));
    (!one_word(before, text.get(start)) && !one_word(Some(&last), text.get(at))).then_some(at)
}

/// The text without the names, and without the words nobody knows.
fn without(text: &[char], pieces: &[Piece]) -> String {
    let kept: String = text
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if script_of(c).is_some() || pieces.iter().any(|p| (p.start..p.end).contains(&i)) {
                ' '
            } else {
                c
            }
        })
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn with(targets: &[&str], rest: &str) -> Vec<String> {
    targets.iter().map(|t| format!("{t} {rest}")).collect()
}

/// The brand at the start of a brand and model: "Great Wall Haval".
fn brand_of(target: &'static str) -> &'static str {
    target
        .match_indices(' ')
        .rev()
        .map(|(i, _)| &target[..i])
        .find(|brand| brand_info(brand).is_some())
        .unwrap_or(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(query: &str) -> Vec<String> {
        readings(query).into_iter().next().unwrap_or_default()
    }

    #[test]
    fn a_name_is_replaced_and_the_rest_stays() {
        assert_eq!(first("高尔夫 2015"), ["Volkswagen Golf 2015"]);
        assert_eq!(first("宝马X5"), ["BMW x5"]);
        assert_eq!(first("プリウス 2010年式"), ["Toyota Prius 2010"]);
        assert_eq!(first("2018년형 쏘나타"), ["Hyundai Sonata 2018"]);
        assert!(readings("golf 4").is_empty());
        assert!(readings("汽车").is_empty());
        assert!(readings("クルマ").is_empty());
        assert!(readings("자동차").is_empty());
    }

    #[test]
    fn every_spelling_of_a_japanese_name_is_the_same() {
        assert_eq!(first("ぷりうす"), first("プリウス"));
        assert_eq!(first("ヴェゼル"), first("ベゼル"));
        assert_eq!(first("ヴィッツ"), first("ビッツ"));
        assert_eq!(first("いすゞ"), ["Isuzu "]);
        assert_eq!(first("日産"), ["Nissan "]);
    }

    #[test]
    fn a_short_name_counts_only_as_a_word() {
        assert!(readings("ミニバン").is_empty());
        assert_eq!(first("기아차 모닝"), ["Kia Picanto "]);
        assert_eq!(first("기아모닝"), ["Kia Picanto "]);
        assert!(readings("모닝콜").is_empty());
    }

    /// The tables are written for this module: no name it could not find, and
    /// nothing in them that the search does not know.
    #[test]
    fn every_name_is_found_and_leads_to_a_car() {
        let cars: std::collections::BTreeSet<String> = crate::catalog::all()
            .iter()
            .map(|g| format!("{} {}", g.brand, g.model))
            .collect();
        for language in [Language::Chinese, Language::Japanese, Language::Korean] {
            for (name, targets) in names(language) {
                let text: Vec<char> = name.chars().collect();
                assert_eq!(plain(name, language), text, "{name}");
                assert_eq!(end_of(name, &text, 0), Some(text.len()), "{name}");
                for target in targets.split('|') {
                    // A brand, a model, or a series: "Great Wall Haval".
                    let car = cars.range(target.to_string()..).next();
                    assert!(
                        brand_info(target).is_some()
                            || brand_info(brand_of(target)).is_some()
                                && car.is_some_and(|car| car.starts_with(target)),
                        "{name}: {target}"
                    );
                }
            }
        }
        assert_eq!(CHARACTERS.chars().count() % 2, 0);
    }
}
