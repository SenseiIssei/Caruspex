// Texts the backend writes itself. German and English stand in the code next
// to each other like the L(de, en) of the core; every other language comes
// from the interface catalog that build.rs makes from translations/, looked
// up by Qt context and German source the way tr() did.
use std::collections::HashMap;
use std::sync::Mutex;

use caruspex_i18n::{Language, language, language_info, translate_core_owned};

// ui_catalog(code): the texts of one language as JSON, {"context|german": text},
// compressed; empty for a language without any.
include!(concat!(env!("OUT_DIR"), "/ui_catalog.rs"));

/// The texts of the language in use. Only one language is ever unpacked;
/// after a switch the next one takes its place.
static CATALOG: Mutex<Option<(Language, HashMap<String, String>)>> = Mutex::new(None);

fn unpack(packed: &[u8]) -> HashMap<String, String> {
    miniz_oxide::inflate::decompress_to_vec(packed)
        .ok()
        .and_then(|json| serde_json::from_slice(&json).ok())
        .unwrap_or_default()
}

fn from_catalog(language: Language, key: &str) -> Option<String> {
    let mut catalog = CATALOG.lock().unwrap_or_else(|e| e.into_inner());
    if catalog.as_ref().is_none_or(|(l, _)| *l != language) {
        *catalog = Some((language, unpack(ui_catalog(language_info(language).code))));
    }
    catalog.as_ref()?.1.get(key).cloned()
}

/// The text in the active language.
pub(crate) fn tr(context: &str, de: &str, en: &str) -> String {
    match language() {
        Language::German => de.to_string(),
        Language::English => en.to_string(),
        other => from_catalog(other, &format!("{context}|{de}"))
            .unwrap_or_else(|| translate_core_owned(other, en)),
    }
}

/// A text of the worker (Qt context caruspex::Worker).
pub fn w(de: &str, en: &str) -> String {
    tr("caruspex::Worker", de, en)
}

/// A text of the main window (Qt context caruspex::MainWindow).
pub(crate) fn mw(de: &str, en: &str) -> String {
    tr("caruspex::MainWindow", de, en)
}

/// A text of the command line (Qt context main).
pub(crate) fn main_text(de: &str, en: &str) -> String {
    tr("main", de, en)
}

/// Fills %1 to %9 like QString::arg, in one pass, so an inserted text that
/// itself contains "%2" is left alone.
pub(crate) fn args(text: &str, values: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%'
            && let Some(&d) = chars.peek()
            && let Some(n) = d.to_digit(10)
            && n >= 1
            && (n as usize) <= values.len()
        {
            chars.next();
            out.push_str(&values[n as usize - 1].to_string());
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_i18n::with_language;

    #[test]
    fn placeholders_in_one_pass() {
        assert_eq!(args("%1 und %2", &[&"a%2", &7]), "a%2 und 7");
        assert_eq!(args("100%", &[&1]), "100%");
        assert_eq!(args("%3", &[&1]), "%3");
    }

    #[test]
    fn every_catalog_unpacks() {
        for info in caruspex_i18n::languages().iter().filter(|i| i.complete) {
            let code = info.code;
            let none = matches!(info.id, Language::German | Language::English);
            assert_eq!(unpack(ui_catalog(code)).is_empty(), none, "{code}");
        }
        assert!(unpack(ui_catalog("xx")).is_empty());
    }

    #[test]
    fn languages() {
        let de = "Fehlerspeicher gelöscht.";
        let en = "Fault memory cleared.";
        assert_eq!(with_language(Language::German, || w(de, en)), de);
        assert_eq!(with_language(Language::English, || w(de, en)), en);
        let fr = with_language(Language::French, || w(de, en));
        assert!(!fr.is_empty());
        assert_ne!(fr, de);
        // Unknown texts fall back to English.
        assert_eq!(with_language(Language::French, || w("xyz", "abc")), "abc");
    }
}
