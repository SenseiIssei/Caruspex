//! Joins translations/source/core_*.json (id, de, en) with
//! translations/<code>/core_*.json (id -> text) into one catalog per language,
//! keyed by the English text. The same files the Qt version used; nothing is
//! translated twice.
//!
//! The English texts are written once, sorted, to OUT_DIR/core_en.bin, and
//! each catalog to OUT_DIR/core_<code>.bin with only the translations in the
//! same order (an empty one where a translation is missing). Every text is
//! ended by a zero byte and every file packed with deflate. The program
//! carries the packed files and unpacks only the English texts and the
//! catalog of the language in use, the first time a text of it is asked for
//! (see `catalog` in lib.rs). OUT_DIR/catalogs.rs lists them.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

mod traditional;

const CODES: [&str; 18] = [
    "es", "fr", "pt", "it", "nl", "pl", "cs", "ru", "uk", "tr", "ar", "zh", "zh-Hant", "ja", "ko",
    "hi", "id", "he",
];

fn json_files(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with(prefix) && name.ends_with(".json")
        })
        .collect();
    out.sort();
    out
}

/// Writes `texts` to OUT_DIR/core_<code>.bin, each ended by a zero byte and
/// all packed together, and returns the `Packed` literal for catalogs.rs.
fn pack<'a>(out_dir: &Path, code: &str, texts: impl Iterator<Item = &'a str>) -> String {
    let mut raw = Vec::new();
    for text in texts {
        assert!(
            !text.contains('\0'),
            "{code}: a text with a zero byte: {text}"
        );
        raw.extend_from_slice(text.as_bytes());
        raw.push(0);
    }
    let name = format!("core_{code}.bin");
    let packed = miniz_oxide::deflate::compress_to_vec(&raw, 10);
    fs::write(out_dir.join(&name), packed).unwrap();
    format!(
        "Packed {{ len: {}, bytes: include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{name}\")) }}",
        raw.len()
    )
}

/// Arabic and Hebrew run from right to left and would turn "12 °C" into
/// "C° 12". Isolating marks (U+2066, U+2069) around the degrees and their
/// number or placeholder keep them in order. The web interface does the same
/// with its texts, see degreesInOrder in app/scripts/gen-i18n.mjs.
fn degrees_in_order(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 6);
    let mut rest = text;
    while let Some(at) = rest
        .match_indices('°')
        .map(|(at, _)| at)
        .find(|&at| rest[at + '°'.len_utf8()..].starts_with(['C', 'F']))
    {
        let end = at + "°C".len();
        let before = rest[..at].strip_suffix(' ').unwrap_or(&rest[..at]);
        // The number starts with a digit or as a placeholder, not with the
        // comma of the sentence before it.
        let tail = before.trim_end_matches(|c: char| c.is_ascii_digit() || "%.,".contains(c));
        let number = before[tail.len()..].trim_start_matches(['.', ',']);
        let start = if number.is_empty() {
            at
        } else {
            // A minus belongs to the number, the hyphen of a word does not.
            let ahead = &before[..before.len() - number.len()];
            ahead
                .strip_suffix('-')
                .filter(|word| !word.ends_with(char::is_alphanumeric))
                .unwrap_or(ahead)
                .len()
        };
        out += &rest[..start];
        out.push('\u{2066}');
        out += &rest[start..end];
        out.push('\u{2069}');
        rest = &rest[end..];
    }
    out + rest
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../translations");
    println!("cargo:rerun-if-changed={}", root.display());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let mut en_by_id: BTreeMap<String, String> = BTreeMap::new();
    for file in json_files(&root.join("source"), "core_") {
        let items: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        for item in items.as_array().expect("source file is a list") {
            let id = item["id"].as_str().unwrap().to_string();
            let en = item["en"].as_str().unwrap_or("").to_string();
            if !en.is_empty() {
                en_by_id.insert(id, en);
            }
        }
    }

    // Sorted, so the files are the same on every build and alike texts stand
    // next to each other, which packs better.
    let english: BTreeSet<&str> = en_by_id.values().map(String::as_str).collect();
    // lib.rs numbers the texts in 16 bits and keeps one number for "none".
    assert!(english.len() < usize::from(u16::MAX), "too many texts");
    let mut list = format!(
        "const TEXTS: usize = {};\nstatic ENGLISH: Packed = {};\nstatic PACKED: [(&str, Packed); {}] = [\n",
        english.len(),
        pack(&out_dir, "en", english.iter().copied()),
        CODES.len()
    );
    let words = traditional::Words::read(&root);
    for code in CODES {
        // Traditional Chinese has no files of its own.
        let folder = if code == "zh-Hant" { "zh" } else { code };
        let mut map: BTreeMap<&str, String> = BTreeMap::new();
        for file in json_files(&root.join(folder), "core_") {
            let texts: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
            for (id, text) in texts.as_object().expect("language file is an object") {
                if let (Some(en), Some(text)) = (en_by_id.get(id), text.as_str())
                    && !text.is_empty()
                {
                    let text = match code {
                        "ar" | "he" => degrees_in_order(text),
                        "zh-Hant" => words.convert(text),
                        _ => text.to_string(),
                    };
                    map.insert(en.as_str(), text);
                }
            }
        }
        let texts = english
            .iter()
            .map(|en| map.get(en).map(String::as_str).unwrap_or(""));
        list += &format!("    (\"{code}\", {}),\n", pack(&out_dir, code, texts));
    }
    list += "];\n";
    fs::write(out_dir.join("catalogs.rs"), list).unwrap();
}
