// Texts the backend writes itself. German and English stand in the code next
// to each other like the L(de, en) of the core; every other language comes
// from the interface catalog that build.rs makes from translations/, looked
// up by Qt context and German source the way tr() did.
use std::collections::HashMap;
use std::sync::Mutex;

use caruspex_i18n::{Language, language, language_info, translate_core_owned};

// ui_catalog(code): the texts of one language as JSON, {"context|german": text}.
include!(concat!(env!("OUT_DIR"), "/ui_catalog.rs"));

/// The texts of the language in use. Only one language is ever unpacked;
/// after a switch the next one takes its place.
static CATALOG: Mutex<Option<(Language, HashMap<String, String>)>> = Mutex::new(None);

fn from_catalog(language: Language, key: &str) -> Option<String> {
    let mut catalog = CATALOG.lock().unwrap_or_else(|e| e.into_inner());
    if catalog.as_ref().is_none_or(|(l, _)| *l != language) {
        let texts = serde_json::from_str(ui_catalog(language_info(language).code));
        *catalog = Some((language, texts.unwrap_or_default()));
    }
    catalog.as_ref()?.1.get(key).cloned()
}

/// The text in the active language.
pub fn tr(context: &str, de: &str, en: &str) -> String {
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
pub fn mw(de: &str, en: &str) -> String {
    tr("caruspex::MainWindow", de, en)
}

/// A text of the command line (Qt context main).
pub fn main_text(de: &str, en: &str) -> String {
    tr("main", de, en)
}

/// Fills %1 to %9 like QString::arg, in one pass, so an inserted text that
/// itself contains "%2" is left alone.
pub fn args(text: &str, values: &[&dyn std::fmt::Display]) -> String {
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
