//! `dtc`: look up a trouble code offline, in 20 languages.
//!
//! ```text
//! dtc P0420                      meaning, urgency, causes, checks, cost
//! dtc --lang fr P0420 P0171      in another language (else LANG, else English)
//! dtc --json P0420               the same as JSON
//! dtc --export DIR               the open database: DIR/<lang>.json for every language
//! ```
//!
//! Only the generic codes of SAE J2012 / ISO 15031-6, which mean the same on
//! every car, with the project's own texts. Manufacturer codes stay out of
//! the export: their meanings differ per brand and some come from sources
//! that are fine for the app but not for a public database.

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use caruspex_data::dtc::{
    CostClass, DtcInfo, DtcSystem, causes_note_text, cost_class_hint, cost_class_label,
    dtc_lexicon, lookup_dtc, source_note_text,
};
use caruspex_data::severity::{Severity, severity_label};
use caruspex_i18n::{Language, language_from_code, languages, set_language};

const USAGE: &str = "\
dtc: look up an OBD-II trouble code offline

  dtc CODE...                 meaning, urgency, causes, checks, cost
  dtc --lang CODE CODE...     language: de en es fr pt it nl pl cs ru uk tr ar he zh
                              zh-Hant ja ko hi id
  dtc --json CODE...          as JSON
  dtc --export DIR            write DIR/<lang>.json with every generic code, all languages

Generic SAE J2012 / ISO 15031-6 codes only. A manufacturer code (P1xxx and
others) gets the meaning of its group, since it differs per brand.";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let json = take_flag(&mut args, "--json");
    let lang = take_value(&mut args, "--lang");
    if let Some(dir) = take_value(&mut args, "--export") {
        return match export(&dir) {
            Ok(count) => {
                println!(
                    "{count} codes in {} languages written to {dir}",
                    languages().len()
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("dtc: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let code = lang
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_else(|| "en".into());
    set_language(language_from_code(&code));

    let mut out = String::new();
    let mut failed = false;
    if json {
        out.push('[');
    }
    for (i, raw) in args.iter().enumerate() {
        let info = lookup_dtc(raw, "");
        if !is_code(&info.code) {
            eprintln!("dtc: '{raw}' is not a trouble code (like P0420, C0035, B0001, U0100)");
            failed = true;
            continue;
        }
        if json {
            if i > 0 && out.len() > 1 {
                out.push(',');
            }
            entry_json(&mut out, &info);
        } else {
            entry_text(&mut out, &info);
        }
    }
    if json {
        out.push_str("]\n");
    }
    let _ = std::io::stdout().write_all(out.as_bytes());
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Same rule as the database: P, C, B or U, then 0 to 3, then three hex digits.
fn is_code(code: &str) -> bool {
    let b = code.as_bytes();
    b.len() == 5
        && matches!(b[0], b'P' | b'C' | b'B' | b'U')
        && (b'0'..=b'3').contains(&b[1])
        && b[2..].iter().all(u8::is_ascii_hexdigit)
}

fn take_flag(args: &mut Vec<String>, flag: &str) -> bool {
    let before = args.len();
    args.retain(|a| a != flag);
    args.len() != before
}

fn take_value(args: &mut Vec<String>, flag: &str) -> Option<String> {
    let i = args.iter().position(|a| a == flag)?;
    args.remove(i);
    (i < args.len()).then(|| args.remove(i))
}

fn entry_text(out: &mut String, info: &DtcInfo) {
    let _ = writeln!(out, "{}  {}", info.code, info.text);
    if !info.source_note().is_empty() {
        let _ = writeln!(out, "    ({})", info.source_note());
    }
    let _ = writeln!(out, "    {}: {}", sys_word(), info.system_name);
    let _ = writeln!(out, "    {}: {}", sev_word(), severity_label(info.severity));
    let _ = writeln!(out, "    {}", info.advice);
    for (title, list) in [(causes_word(), &info.causes), (checks_word(), &info.checks)] {
        if !list.is_empty() {
            let _ = writeln!(out, "    {title}:");
            for item in list {
                let _ = writeln!(out, "      - {item}");
            }
        }
    }
    if info.from_kind {
        let _ = writeln!(out, "    ({})", info.causes_note());
    }
    let hint = cost_class_hint(info.cost_class);
    if !hint.is_empty() {
        let _ = writeln!(out, "    {hint}");
    }
    out.push('\n');
}

fn core_label(en: &'static str) -> &'static str {
    match caruspex_i18n::language() {
        Language::German => german(en),
        other => caruspex_i18n::translate_core(other, en),
    }
}
fn sys_word() -> &'static str {
    core_label("Area")
}
fn sev_word() -> &'static str {
    core_label("Urgency")
}
fn causes_word() -> &'static str {
    core_label("Common causes")
}
/// The core catalog has no word for this one; the pages have it in all
/// languages (docs/site/dtc/strings.json), the command line in two.
fn checks_word() -> &'static str {
    if caruspex_i18n::language() == Language::German {
        "Selbst nachsehen"
    } else {
        "Check it yourself"
    }
}

fn severity_number(s: Severity) -> u8 {
    match s {
        Severity::Info => 0,
        Severity::Low => 1,
        Severity::Medium => 2,
        Severity::High => 3,
        Severity::Critical => 4,
    }
}

fn cost_number(c: CostClass) -> u8 {
    match c {
        CostClass::Unknown => 0,
        CostClass::Cheap => 1,
        CostClass::Medium => 2,
        CostClass::Expensive => 3,
    }
}

fn system_key(s: DtcSystem) -> String {
    format!("{s:?}")
}

fn push_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_list(out: &mut String, items: &[String]) {
    out.push('[');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_str(out, item);
    }
    out.push(']');
}

fn entry_json(out: &mut String, info: &DtcInfo) {
    out.push_str("{\"code\":");
    push_str(out, &info.code);
    out.push_str(",\"text\":");
    push_str(out, &info.text);
    let _ = write!(
        out,
        ",\"known\":{},\"singleSource\":{},\"unconfirmed\":{},\"severity\":{},\"severityLabel\":",
        info.known,
        info.single_source,
        info.unconfirmed,
        severity_number(info.severity)
    );
    push_str(out, severity_label(info.severity));
    out.push_str(",\"system\":");
    push_str(out, &system_key(info.system));
    out.push_str(",\"systemName\":");
    push_str(out, &info.system_name);
    out.push_str(",\"advice\":");
    push_str(out, &info.advice);
    out.push_str(",\"causes\":");
    push_list(out, &info.causes);
    out.push_str(",\"causesNote\":");
    push_str(out, info.causes_note());
    out.push_str(",\"checks\":");
    push_list(out, &info.checks);
    let _ = write!(
        out,
        ",\"cost\":{},\"costLabel\":",
        cost_number(info.cost_class)
    );
    push_str(out, cost_class_label(info.cost_class));
    out.push_str(",\"costHint\":");
    push_str(out, cost_class_hint(info.cost_class));
    out.push('}');
}

/// English keys of the core catalog the pages and the web app reuse. Only
/// words the catalog translates in every language; the others are in
/// docs/site/dtc/strings.json.
const CORE_LABELS: [&str; 7] = [
    "stored",
    "intermittent",
    "permanent",
    "Engine",
    "Gearbox",
    "No faults stored.",
    "Battery voltage",
];

/// German is the source language of the core and has no catalog.
fn german(en: &str) -> &'static str {
    match en {
        "Common causes" => "Häufige Ursachen",
        "Can I keep driving?" => "Darf ich weiterfahren?",
        "Urgency" => "Dringlichkeit",
        "Area" => "Bereich",
        "stored" => "gespeichert",
        "intermittent" => "sporadisch",
        "permanent" => "dauerhaft",
        "Engine" => "Motor",
        "Gearbox" => "Getriebe",
        "No faults stored." => "Keine Fehler gespeichert.",
        "Clear faults" => "Fehler löschen",
        "Disconnect" => "Trennen",
        "Battery voltage" => "Batteriespannung",
        _ => "",
    }
}

/// Every generic code that the database knows exactly, sorted. Codes in a
/// manufacturer range never get in, even if a generic table lists them.
fn generic_codes() -> Vec<String> {
    let mut codes: Vec<String> = caruspex_i18n::with_language(Language::English, || {
        dtc_lexicon()
            .into_iter()
            .filter(|e| e.family.is_empty())
            .map(|e| e.code)
            .collect()
    });
    codes.sort();
    codes.dedup();
    codes.retain(|c| !lookup_dtc(c, "").manufacturer_specific);
    codes
}

/// The open database: one file per language. Strings that repeat (advice,
/// causes, checks, area names) go into a table once and the codes point at
/// them, which keeps a language at a fraction of the plain size.
fn export(dir: &str) -> Result<usize, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    let codes = generic_codes();
    for info in languages() {
        let mut table: Vec<String> = Vec::new();
        let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut intern = |s: &str| -> usize {
            if let Some(&i) = index.get(s) {
                return i;
            }
            table.push(s.to_string());
            index.insert(s.to_string(), table.len() - 1);
            table.len() - 1
        };
        let mut rows = String::new();
        caruspex_i18n::with_language(info.id, || {
            for (n, code) in codes.iter().enumerate() {
                let d = lookup_dtc(code, "");
                if n > 0 {
                    rows.push_str(",\n");
                }
                // [code, text, severity, area, advice, [causes], [checks], cost, flags]
                // flags: 1 = meaning from one source, 4 = causes by the kind of
                // fault (2 is set by docs/site/dtc_build.py)
                rows.push('[');
                push_str(&mut rows, &d.code);
                rows.push(',');
                push_str(&mut rows, &d.text);
                let area = intern(&d.system_name);
                let advice = intern(&d.advice);
                let _ = write!(rows, ",{},{area},{advice},[", severity_number(d.severity));
                let causes: Vec<String> = d.causes.iter().map(|c| intern(c).to_string()).collect();
                rows.push_str(&causes.join(","));
                rows.push_str("],[");
                let checks: Vec<String> = d.checks.iter().map(|c| intern(c).to_string()).collect();
                rows.push_str(&checks.join(","));
                let _ = write!(
                    rows,
                    "],{},{}]",
                    cost_number(d.cost_class),
                    u8::from(d.single_source) | u8::from(d.from_kind) << 2
                );
            }
        });
        let mut out = String::with_capacity(rows.len() + 64 * 1024);
        out.push_str("{\"format\":1,\"lang\":");
        push_str(&mut out, info.code);
        out.push_str(",\"license\":\"MIT\",\"source\":\"https://github.com/SenseiIssei/Caruspex\"");
        caruspex_i18n::with_language(info.id, || {
            out.push_str(",\"severity\":[");
            for (i, s) in [
                Severity::Info,
                Severity::Low,
                Severity::Medium,
                Severity::High,
                Severity::Critical,
            ]
            .into_iter()
            .enumerate()
            {
                if i > 0 {
                    out.push(',');
                }
                push_str(&mut out, severity_label(s));
            }
            out.push_str("],\"cost\":[");
            for (i, c) in [
                CostClass::Unknown,
                CostClass::Cheap,
                CostClass::Medium,
                CostClass::Expensive,
            ]
            .into_iter()
            .enumerate()
            {
                if i > 0 {
                    out.push(',');
                }
                push_str(&mut out, cost_class_hint(c));
            }
            out.push_str("],\"causesNote\":");
            push_str(&mut out, causes_note_text());
            out.push_str(",\"oneSource\":");
            push_str(&mut out, source_note_text());
            // Words of the frame that the core catalog already translates.
            out.push_str(",\"labels\":{");
            for (i, en) in CORE_LABELS.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                push_str(&mut out, en);
                out.push(':');
                let text = match info.id {
                    Language::German => german(en),
                    other => caruspex_i18n::translate_core(other, en),
                };
                push_str(&mut out, text);
            }
            out.push('}');
        });
        out.push_str(",\"strings\":");
        push_list(&mut out, &table);
        out.push_str(",\"codes\":[\n");
        out.push_str(&rows);
        out.push_str("\n]}\n");
        let path = std::path::Path::new(dir).join(format!("{}.json", info.code));
        std::fs::write(&path, out).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(codes.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_holds_only_generic_codes() {
        let codes = generic_codes();
        assert!(codes.len() > 5000, "{}", codes.len());
        assert!(codes.iter().any(|c| c == "P0420"));
        assert!(!codes.iter().any(|c| c.starts_with("P1")));
        assert!(codes.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn json_escapes() {
        let mut s = String::new();
        push_str(&mut s, "a\"b\\c\nd\u{1}");
        assert_eq!(s, "\"a\\\"b\\\\c\\nd\\u0001\"");
    }
}
