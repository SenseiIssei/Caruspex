//! Chinese names of cars in a search query. A Golf is a 高尔夫 in China and
//! nothing in the catalog says so; the table for it is generated from Wikidata.

use crate::catalog::{brand_info, plain_character};
use crate::generated::names_zh::{CHARACTERS, NAMES};

/// A name of the table in the query.
struct Piece {
    start: usize,
    end: usize,
    /// What it stands for: a brand, or brand and model.
    targets: Vec<&'static str>,
}

/// What to search for instead of a query in Chinese, in Latin letters. Each
/// step holds queries that are equally likely; the next one is only for the
/// case that this one finds nothing. Empty when no name of the table is in it.
pub(crate) fn chinese(query: &str) -> Vec<Vec<String>> {
    if !query.chars().any(is_han) {
        return Vec::new();
    }
    let text = plain(query);
    let pieces = pieces(&text);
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
    let rest = without(&text, &pieces);

    // The longest name says the most: in 东风风行菱智 it is the last one.
    let model = pieces
        .iter()
        .map(|p| (p, fitting(p)))
        .filter(|(_, targets)| targets.iter().any(|t| brand_info(t).is_none()))
        .max_by_key(|(p, _)| (!p.names_brand(), p.end - p.start));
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

fn is_han(c: char) -> bool {
    ('\u{3400}'..='\u{9fff}').contains(&c)
}

/// Signs that are not part of a name: "阿尔法·罗密欧", "五菱 宏光".
fn is_gap(c: char) -> bool {
    c.is_whitespace() || "·・•･.-\u{2013}_\"'“”「」".contains(c)
}

/// The query with simplified characters in lower case, without the words for a
/// model year: "2018款" is 2018.
fn plain(query: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(query.len());
    for c in query.chars().flat_map(char::to_lowercase) {
        let c = match plain_character(c) {
            Some(plain) => char::from(plain).to_ascii_lowercase(),
            None if is_han(c) => simplified(c),
            None => c,
        };
        let after_year = out
            .iter()
            .rev()
            .find(|c| !c.is_whitespace())
            .is_some_and(char::is_ascii_digit);
        out.push(if matches!(c, '年' | '款') && after_year {
            ' '
        } else {
            c
        });
    }
    out
}

fn simplified(c: char) -> char {
    let mut pairs = CHARACTERS.chars();
    while let (Some(traditional), Some(simple)) = (pairs.next(), pairs.next()) {
        if traditional == c {
            return simple;
        }
    }
    c
}

/// The names in the text from left to right, the longest one at each place.
fn pieces(text: &[char]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let found = NAMES.iter().find_map(|(name, targets)| {
            let end = end_of(name, text, at)?;
            // One character is a car only alone: 汉 is a BYD, but also the
            // first half of 汉兰达 and of many words.
            let inside = |c: Option<&char>| c.copied().is_some_and(is_han);
            let before = out.last().is_none_or(|p| p.end != at) && at > 0;
            let part = name.chars().nth(1).is_none()
                && (inside(text.get(end)) || before && inside(text.get(at - 1)));
            (!part).then(|| Piece {
                start: at,
                end,
                targets: targets.split('|').collect(),
            })
        });
        match found {
            Some(piece) => {
                at = piece.end;
                out.push(piece);
            }
            None => at += 1,
        }
    }
    out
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

/// The text without the names, and without the Chinese nobody knows.
fn without(text: &[char], pieces: &[Piece]) -> String {
    let kept: String = text
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if is_han(c) || pieces.iter().any(|p| (p.start..p.end).contains(&i)) {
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
        chinese(query).into_iter().next().unwrap_or_default()
    }

    #[test]
    fn a_name_is_replaced_and_the_rest_stays() {
        assert_eq!(first("高尔夫 2015"), ["Volkswagen Golf 2015"]);
        assert_eq!(first("宝马X5"), ["BMW x5"]);
        assert!(chinese("golf 4").is_empty());
        assert!(chinese("汽车").is_empty());
    }

    /// The table is written for this module: no name it could not find, and
    /// nothing in it that the search does not know.
    #[test]
    fn every_name_is_found_and_leads_to_a_car() {
        let cars: std::collections::BTreeSet<String> = crate::catalog::all()
            .iter()
            .map(|g| format!("{} {}", g.brand, g.model))
            .collect();
        for (name, targets) in NAMES {
            let text: Vec<char> = name.chars().collect();
            assert_eq!(plain(name), text, "{name}");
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
        assert!(NAMES.is_sorted_by_key(|(name, _)| std::cmp::Reverse(name.chars().count())));
        assert_eq!(CHARACTERS.chars().count() % 2, 0);
    }
}
