//! Traditional Chinese for Taiwan and Hong Kong, made from the simplified
//! texts while building, so nobody translates twice and the program only
//! carries the result. Part of the build scripts of this crate and of the app;
//! app/scripts/gen-i18n.mjs does the same for the interface.

use std::path::Path;

/// The pairs of translations/zh-Hant.txt, sorted by the simplified side.
pub(crate) struct Words(Vec<(String, String)>);

impl Words {
    pub(crate) fn read(translations: &Path) -> Self {
        let file = translations.join("zh-Hant.txt");
        let text =
            std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let mut words: Vec<(String, String)> = text
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| {
                let (from, to) = line
                    .split_once('\t')
                    .unwrap_or_else(|| panic!("zh-Hant.txt: no tab in {line:?}"));
                assert!(!from.is_empty() && !to.is_empty(), "zh-Hant.txt: {line:?}");
                (from.to_string(), to.to_string())
            })
            .collect();
        words.sort();
        for pair in words.windows(2) {
            assert!(pair[0].0 != pair[1].0, "zh-Hant.txt: {} twice", pair[0].0);
        }
        Self(words)
    }

    /// The longest entry wins at every place, so a word beats its characters.
    /// An entry "=..." is for a text that has nothing else in it.
    pub(crate) fn convert(&self, text: &str) -> String {
        let whole = format!("={text}");
        if let Ok(at) = self.0.binary_search_by(|(from, _)| from.cmp(&whole)) {
            return self.0[at].1.clone();
        }
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(first) = rest.chars().next() {
            let (head, tail) = rest.split_at(first.len_utf8());
            let start = self.0.partition_point(|(from, _)| from.as_str() < head);
            let longest = self.0[start..]
                .iter()
                .take_while(|(from, _)| from.starts_with(first))
                .filter(|(from, _)| rest.starts_with(from.as_str()))
                .max_by_key(|(from, _)| from.len());
            rest = match longest {
                Some((from, to)) => {
                    out += to;
                    &rest[from.len()..]
                }
                None => {
                    out += head;
                    tail
                }
            };
        }
        out
    }
}
