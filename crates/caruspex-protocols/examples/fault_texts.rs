//! How well Caruspex explains fault codes, counted for every brand family.
//!
//!     cargo run --release -p caruspex-protocols --example fault_texts
//!     cargo run --release -p caruspex-protocols --example fault_texts -- unknown de
//!     cargo run --release -p caruspex-protocols --example fault_texts -- sample FORD 12 de
//!
//! Without arguments: a table of the known codes (part, causes, checks) and
//! one of the codes without a published meaning (area, kind of failure, next
//! step). `unknown` prints what stands on the screen for one such code of
//! every kind, `sample` known codes of a family, spread evenly over its list.

use caruspex_data::dtc::part::part_of;
use caruspex_data::dtc::{
    DtcInfo, DtcSystem, FaultUnit, brand_families, brand_family_label, dtc_lexicon, lookup_fault,
};
use caruspex_data::ecu_addresses::EcuKind;
use caruspex_data::failure_types::failure_type_text;
use caruspex_data::severity::severity_label;
use caruspex_i18n::{language_from_code, set_language};
use caruspex_protocols::j1939;

fn unit(kind: EcuKind) -> FaultUnit {
    FaultUnit {
        kind,
        ..FaultUnit::default()
    }
}

/// Counted in whole percent, a dash where there is nothing to count.
fn percent(part: usize, whole: usize) -> String {
    (part * 100)
        .checked_div(whole)
        .map_or_else(|| "-".into(), |p| format!("{p}%"))
}

fn known_codes() {
    println!("| Family | Known codes | Name a part | Causes | of its own | Checks |");
    println!("|---|---:|---:|---:|---:|---:|");
    let lexicon = dtc_lexicon();
    let families = std::iter::once("").chain(brand_families().iter().map(String::as_str));
    let mut all = [0_usize; 5];
    for family in families {
        let mut row = [0_usize; 5];
        for entry in lexicon.iter().filter(|e| e.family == family) {
            let info = lookup_fault(&entry.code, family, FaultUnit::default());
            row[0] += 1;
            row[1] += usize::from(part_of(&info).is_some());
            row[2] += usize::from(!info.causes.is_empty());
            row[3] += usize::from(info.has_details);
            row[4] += usize::from(!info.checks.is_empty());
        }
        print_row(&brand_family_label(family), &row);
        for (sum, n) in all.iter_mut().zip(row) {
            *sum += n;
        }
    }
    print_row("All", &all);
}

fn print_row(label: &str, row: &[usize; 5]) {
    let share = |i: usize| percent(row[i], row[0]);
    println!(
        "| {label} | {} | {} | {} | {} | {} |",
        row[0],
        share(1),
        share(2),
        share(3),
        share(4)
    );
}

/// The kinds of units whose codes the scan shows, and two failure types a
/// unit sends often: a short circuit and a missing message.
const UNITS: [EcuKind; 8] = [
    EcuKind::Engine,
    EcuKind::Gearbox,
    EcuKind::Brakes,
    EcuKind::Airbag,
    EcuKind::Steering,
    EcuKind::Body,
    EcuKind::Climate,
    EcuKind::Battery,
];

fn unknown_codes() {
    println!();
    println!(
        "| Family | Codes without a meaning | Area | Names the unit | Names the failure type | Next step |"
    );
    println!("|---|---:|---:|---:|---:|---:|");
    let failure = failure_type_text(0x11);
    for family in brand_families() {
        let mut row = [0_usize; 5];
        for letter in ['P', 'C', 'B', 'U'] {
            for number in 0..0x4000_u32 {
                let code = format!("{letter}{number:04X}");
                let at = number as usize % UNITS.len();
                let info = lookup_fault(&format!("{code}-11"), family, unit(UNITS[at]));
                if info.known {
                    continue;
                }
                let plain = lookup_fault(&code, family, FaultUnit::default());
                row[0] += 1;
                row[1] += usize::from(info.system != DtcSystem::Unknown);
                row[2] += usize::from(info.text != plain.text);
                row[3] += usize::from(info.text.contains(&failure));
                row[4] += usize::from(!info.checks.is_empty());
            }
        }
        print_row(&brand_family_label(family), &row);
    }
}

fn show(title: &str, info: &DtcInfo) {
    println!("{title}");
    println!("    {}", info.text);
    println!(
        "    [{}] [{}]{}",
        severity_label(info.severity),
        info.system_name,
        part_of_any(info).map_or_else(String::new, |p| format!(" [{p}]"))
    );
    println!("    {}", info.advice);
    println!("    ? {}", info.causes.join(" | "));
    println!("    > {}", info.checks.join(" | "));
    for note in [info.source_note(), info.causes_note()] {
        if !note.is_empty() {
            println!("    ({note})");
        }
    }
}

/// The part is found in the English words, its name is shown in the language.
fn part_of_any(info: &DtcInfo) -> Option<String> {
    use caruspex_i18n::{Language, with_language};
    let family = info.family.clone();
    let english = with_language(Language::English, || {
        lookup_fault(&info.code, &family, FaultUnit::default())
    });
    part_of(&english).map(|p| p.label())
}

fn screens() {
    let cases = [
        (
            "Ford airbag, UDS",
            "B1B2F-13",
            "Ford",
            unit(EcuKind::Airbag),
        ),
        ("Ford engine, OBD", "P1F2A", "Ford", FaultUnit::default()),
        (
            "Renault brakes, UDS",
            "C1F12-64",
            "Renault",
            unit(EcuKind::Brakes),
        ),
        (
            "Renault unit not known",
            "B1A33-00",
            "Renault",
            FaultUnit::default(),
        ),
        (
            "Opel silent unit, UDS",
            "U1F0A-87",
            "Opel",
            unit(EcuKind::Body),
        ),
        (
            "Peugeot battery, UDS",
            "P1F55-98",
            "Peugeot",
            unit(EcuKind::Battery),
        ),
        ("Generic number", "P2FA1", "", FaultUnit::default()),
        ("Saab body", "B3987-02", "Saab", unit(EcuKind::Body)),
        (
            "Chevrolet gearbox",
            "P1F99-4B",
            "Chevrolet",
            unit(EcuKind::Gearbox),
        ),
        ("VW comfort unit, old", "01999", "VW", FaultUnit::vag(0x46)),
        ("VW heater, old", "01999", "VW", FaultUnit::vag(0x18)),
        (
            "VW unit not known, old",
            "01999",
            "VW",
            FaultUnit::default(),
        ),
        ("BMW gearbox", "4F8AB1", "BMW", unit(EcuKind::Gearbox)),
        ("BMW unit not known", "4F8AB1", "BMW", FaultUnit::default()),
        ("BMW E series", "2FFA", "BMW", unit(EcuKind::Engine)),
        (
            "Reserved failure type",
            "B1B2F-B2",
            "Ford",
            unit(EcuKind::Doors),
        ),
    ];
    for (title, code, brand, unit) in cases {
        show(
            &format!("{title}: {code}"),
            &lookup_fault(code, brand, unit),
        );
    }
    for (spn, fmi) in [(110, 0), (520_300, 5), (4_999, 31)] {
        println!(
            "Truck: SPN {spn} FMI {fmi}\n    {}",
            j1939::describe(spn, fmi)
        );
    }
}

fn sample(family: &str, count: usize) {
    let codes: Vec<_> = dtc_lexicon()
        .into_iter()
        .filter(|e| e.family == family)
        .collect();
    let step = (codes.len() / count.max(1)).max(1);
    for entry in codes.iter().step_by(step).take(count) {
        let info = lookup_fault(&entry.code, family, FaultUnit::default());
        show(&format!("{} {}", entry.family, entry.code), &info);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let speak = |code: &str| {
        set_language(language_from_code(code));
    };
    match arg(0) {
        "unknown" => {
            speak(arg(1));
            screens();
        }
        "sample" => {
            speak(arg(3));
            sample(arg(1), arg(2).parse().unwrap_or(12));
        }
        _ => {
            speak("en");
            known_codes();
            unknown_codes();
        }
    }
}
