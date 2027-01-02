//! Tests for the fault code database: decoding, generic and brand meanings,
//! severity, plain-language help and both languages.

use std::collections::HashSet;

use caruspex_i18n::{Language, languages, translate_core};

use super::*;
use crate::ecu_addresses::EcuKind;
use crate::test_support::{english, german, with};

/// No long dashes anywhere in user-visible text, only the plain " - ".
fn has_long_dash(text: &str) -> bool {
    text.contains('\u{2014}') || text.contains('\u{2013}')
}

#[test]
fn trouble_code_bytes_decode_to_the_five_character_form() {
    assert_eq!(decode_dtc(0x01, 0x71), "P0171");
    assert_eq!(decode_dtc(0x0A, 0x80), "P0A80");
    assert_eq!(decode_dtc(0x11, 0x28), "P1128");
    assert_eq!(decode_dtc(0x40, 0x35), "C0035");
    assert_eq!(decode_dtc(0x80, 0x01), "B0001");
    assert_eq!(decode_dtc(0xC1, 0x21), "U0121");
    assert!(decode_dtc(0x00, 0x00).is_empty());
    // From the parser tests.
    assert_eq!(decode_dtc(0x01, 0x33), "P0133");
    assert_eq!(decode_dtc(0x43, 0x21), "C0321");
    assert_eq!(decode_dtc(0x81, 0x23), "B0123");
    assert_eq!(decode_dtc(0xC1, 0x00), "U0100");
    assert_eq!(decode_dtc(0x05, 0x07), "P0507");
}

#[test]
fn generic_codes_have_meaning_area_severity_and_help() {
    let _lang = german();
    let misfire = lookup_dtc("P0301", "");
    assert!(misfire.known);
    assert!(!misfire.manufacturer_specific);
    assert!(misfire.family.is_empty());
    assert!(misfire.text.contains("Zylinder 1"));
    assert_eq!(misfire.system, DtcSystem::Ignition);
    assert!(misfire.has_details);
    assert!(misfire.causes.len() >= 3);
    assert!(!misfire.checks.is_empty());
    assert!(misfire.advice.contains("Katalysator"));
    assert!(!misfire.system_name.is_empty());

    let cat = lookup_dtc("P0420", "");
    assert_eq!(cat.system, DtcSystem::Exhaust);
    assert_eq!(cat.cost_class, CostClass::Expensive);
    assert_eq!(cost_class_label(cat.cost_class), "teuer");

    assert_eq!(lookup_dtc("U0100", "").system, DtcSystem::Network);
    assert_eq!(lookup_dtc("C0035", "").system, DtcSystem::Brakes);
    assert_eq!(lookup_dtc("B0001", "").system, DtcSystem::Airbag);
    assert_eq!(
        lookup_dtc("P2463", "").system,
        DtcSystem::DieselAftertreatment
    );
    assert!(lookup_dtc("P20EE", "").known);
    assert_eq!(lookup_dtc("P0A80", "").system, DtcSystem::Hybrid);
    assert!(lookup_dtc("P3425", "").known);

    // Input is tolerant about case and spaces.
    assert_eq!(lookup_dtc(" p0301 ", "").code, "P0301");
    assert!(lookup_dtc(" p0301 ", "").known);
}

#[test]
fn code_families_count_in_decimal_like_the_standard() {
    let _lang = german();
    // Cylinder 10 is P0210 and P0310, not P020A or P030A.
    assert!(lookup_dtc("P0210", "").text.contains("Zylinder 10"));
    assert!(lookup_dtc("P0310", "").text.contains("Zylinder 10"));
    // P020A and P030A exist, but with a meaning of their own (cylinder 1
    // injection timing, ignition A control signal), not cylinder 10.
    assert!(!lookup_dtc("P020A", "").text.contains("Zylinder 10"));
    assert!(!lookup_dtc("P030A", "").text.contains("Zylinder 10"));
    // Bank 1 sensor 2 runs from P0136 to P0141.
    assert!(lookup_dtc("P0140", "").text.contains("Bank 1, Sonde 2"));
    // P0736 is reverse, P0775 a pressure control solenoid.
    assert!(lookup_dtc("P0736", "").text.contains("Rückwärtsgang"));
    assert!(lookup_dtc("P0775", "").text.contains("Druckregelventil B"));
    // ABS loses communication as U0121, its invalid data is U0415.
    assert!(lookup_dtc("U0415", "").text.contains("ABS"));
    // Ignition coil L sits at the end of the P23xx block.
    assert!(lookup_dtc("P2335", "").text.contains("Zündspule L"));
}

#[test]
fn severity_follows_the_risk_of_driving_on() {
    let _lang = german();
    // Whether the check engine light flashes is not known to us, so a
    // misfire is at least High.
    assert!(lookup_dtc("P0300", "").severity >= Severity::High);
    for cyl in 1..=12 {
        let code = format!("P03{}{cyl}", if cyl < 10 { "0" } else { "" });
        assert!(lookup_dtc(&code, "").severity >= Severity::High, "{code}");
    }
    assert_eq!(lookup_dtc("P0420", "").severity, Severity::Medium);
    assert_eq!(lookup_dtc("P0171", "").severity, Severity::Medium);
    assert_eq!(lookup_dtc("P0442", "").severity, Severity::Low);
    assert_eq!(lookup_dtc("P0456", "").severity, Severity::Low);
    assert_eq!(lookup_dtc("P0128", "").severity, Severity::Low);
    assert_eq!(lookup_dtc("P0217", "").severity, Severity::Critical);
    assert_eq!(lookup_dtc("P0524", "").severity, Severity::Critical);
    assert_eq!(lookup_dtc("P0AA6", "").severity, Severity::Critical);
    assert_eq!(lookup_dtc("C0035", "").severity, Severity::High);
    assert_eq!(lookup_dtc("B0001", "").severity, Severity::High);
    assert_eq!(lookup_dtc("U0121", "").severity, Severity::High);
    assert_eq!(lookup_dtc("U0184", "").severity, Severity::Low);
    assert_eq!(lookup_dtc("P1000", "Ford").severity, Severity::Info);
}

#[test]
fn brand_families_are_found_from_plain_brand_names() {
    let _lang = german();
    assert_eq!(brand_family("Audi"), "VAG");
    assert_eq!(brand_family("Škoda"), "VAG");
    assert_eq!(brand_family("SKODA"), "VAG");
    assert_eq!(brand_family("VW Nutzfahrzeuge"), "VAG");
    assert_eq!(brand_family("Mercedes-Benz"), "MERCEDES");
    assert_eq!(brand_family("mercedes benz"), "MERCEDES");
    assert_eq!(brand_family("Lexus"), "TOYOTA");
    assert_eq!(brand_family("Kia"), "HYUNDAI");
    assert_eq!(brand_family("Citroën"), "PSA");
    assert_eq!(brand_family("Mini Cooper"), "BMW");
    assert_eq!(brand_family("Opel"), "OPEL");
    assert_eq!(brand_family("Bedford"), "OPEL");
    assert_eq!(brand_family("PSA"), "PSA");
    assert_eq!(brand_family("MG"), "MG");
    assert_eq!(brand_family("MG Motor"), "MG");
    assert_eq!(brand_family("Tesla"), "TESLA");
    assert!(brand_family("Lada").is_empty());
    // Lynk & Co has no source that ties it to Volvo or Geely.
    assert!(brand_family("Lynk & Co").is_empty());
    assert!(brand_family("").is_empty());
    assert_eq!(brand_family_label("HYUNDAI"), "Hyundai/Kia");
    // Several brands behind one maker code (VF1, ZFB).
    let brands = |list: &[&str]| list.iter().map(|b| b.to_string()).collect::<Vec<_>>();
    assert_eq!(
        brand_for_codes("", &brands(&["Renault", "Dacia", "Alpine"])),
        "Renault"
    );
    assert_eq!(
        brand_for_codes("Dacia", &brands(&["Renault", "Dacia"])),
        "Dacia"
    );
    // The maker codes of Great Wall (LGW) and Chery (LVV).
    let gwm = brands(&["Great Wall", "ORA"]);
    assert_eq!(brand_family(brand_for_codes("", &gwm)), "GWM");
    let chery = brands(&["Chery", "Omoda", "Jaecoo"]);
    assert_eq!(brand_family(brand_for_codes("", &chery)), "CHERY");
    // More maker codes of Chery (LNN, LVT, HJR) and the ones of BYD (LC0, LGX).
    for (family, codes) in [
        (
            "CHERY",
            &["Chery", "Omoda", "Jaecoo", "Jetour", "Luxeed"][..],
        ),
        ("CHERY", &["Chery", "Jetour", "Exeed"]),
        ("CHERY", &["Jetour", "Chery"]),
        ("BYD", &["BYD", "Denza", "Fang Cheng Bao", "Yangwang"]),
        ("BYD", &["BYD", "Fang Cheng Bao"]),
    ] {
        assert_eq!(brand_family(brand_for_codes("", &brands(codes))), family);
    }
    // GM: four brands, one table.
    let gm = brands(&["Chevrolet", "GMC", "Buick", "Cadillac"]);
    assert_eq!(brand_family(brand_for_codes("", &gm)), "GM");
    assert_eq!(brand_for_codes("", &brands(&["Chevrolet", "Unknown"])), "");
    assert_eq!(brand_for_codes("", &brands(&["Fiat", "Ram"])), "");
    assert_eq!(brand_for_codes("", &brands(&["Rover", "Austin"])), "");
    assert_eq!(brand_for_codes("", &[]), "");
    assert!(brand_families().len() >= 15);
}

#[test]
fn the_same_p1_code_means_different_things_per_brand() {
    let _lang = german();
    let vag = lookup_dtc("P1128", "Volkswagen");
    let honda = lookup_dtc("P1128", "Honda");
    let toyota = lookup_dtc("P1128", "Toyota");
    let generic = lookup_dtc("P1128", "");

    assert!(vag.known);
    assert_eq!(vag.family, "VAG");
    assert!(vag.manufacturer_specific);
    assert!(vag.text.contains("mager"));
    assert!(honda.known);
    assert_eq!(honda.family, "HONDA");
    assert!(honda.text.contains("Saugrohrdruck"));
    assert!(toyota.known);
    assert!(toyota.text.contains("Drosselklappe"));
    assert!(toyota.throttle_related);

    assert_ne!(vag.text, honda.text);
    assert_ne!(honda.text, toyota.text);
    // Without a brand the code is honestly unknown.
    assert!(!generic.known);
    assert!(generic.manufacturer_specific);
    assert_ne!(generic.text, vag.text);

    assert_eq!(describe_dtc_for_brand("P1128", "Honda"), honda.text);
}

#[test]
fn brand_tables_never_hide_the_generic_meaning() {
    let _lang = german();
    let info = lookup_dtc("P0301", "Ford");
    assert!(info.known);
    assert!(info.family.is_empty());
    assert_eq!(info.text, lookup_dtc("P0301", "").text);
}

#[test]
fn mazda_only_takes_over_the_ford_codes_it_really_shares() {
    let _lang = german();
    assert!(lookup_dtc("P1000", "Mazda").known);
    assert!(lookup_dtc("P1400", "Ford").known);
    assert!(!lookup_dtc("P1400", "Mazda").known);
}

#[test]
fn unknown_codes_fall_back_to_their_group() {
    let _lang = german();
    let renault = lookup_dtc("P1999", "Renault");
    assert!(!renault.known);
    assert!(renault.manufacturer_specific);
    assert!(renault.text.contains("herstellerspezifisch, Renault/Dacia"));
    assert!(renault.text.contains("nicht frei veröffentlicht"));
    assert!(!renault.advice.is_empty());

    let gearbox = lookup_dtc("P09FE", "");
    assert!(!gearbox.known);
    assert_eq!(gearbox.system, DtcSystem::Transmission);
    assert!(gearbox.text.contains("Getriebe"));

    // An unknown airbag code still gets the airbag help.
    let airbag = lookup_dtc("B00FE", "");
    assert!(!airbag.known);
    assert_eq!(airbag.system, DtcSystem::Airbag);
    assert!(airbag.has_details);
    assert_eq!(airbag.severity, Severity::High);

    let lost_comm = lookup_dtc("U02FE", "");
    assert!(!lost_comm.known);
    assert_eq!(lost_comm.system, DtcSystem::Network);
    assert!(lost_comm.has_details);

    assert_eq!(lookup_dtc("XYZ", "").text, "unbekannter Code");
    assert!(!lookup_dtc("P4000", "").known);
    assert_eq!(lookup_dtc("12345", "").text, "unbekannter Code");
}

#[test]
fn the_old_lookups_keep_working() {
    let _lang = german();
    assert!(dtc_descriptions().len() > 1000);
    // describe_dtc without a brand still knows the VAG codes.
    assert!(describe_dtc("P1559").contains("Drosselklappe"));
    assert!(describe_dtc("P0171").contains("mager"));
    assert!(is_throttle_dtc("P0507"));
    assert!(is_throttle_dtc("P1559"));
    assert!(is_throttle_dtc("P2135"));
    assert!(!is_throttle_dtc("P0301"));
    assert!(dtc_texts().contains_key("P0300"));
    assert!(dtc_throttle_codes().contains("P2101"));
}

#[test]
fn the_fault_database_knows_the_important_codes() {
    let _lang = german();
    assert!(dtc_descriptions().len() > 300);
    assert!(!describe_dtc("P0301").is_empty());
    assert!(!describe_dtc("P1559").is_empty());
    assert!(!describe_dtc("U0121").is_empty());
    // Unknown codes fall back to the group meaning instead of staying empty.
    assert!(!describe_dtc("P0999").is_empty());
    assert!(is_throttle_dtc("P0507"));
    assert!(!is_throttle_dtc("P0301"));
}

#[test]
fn the_lexicon_lists_generic_and_brand_codes() {
    let _lang = german();
    let all = dtc_lexicon();
    let brands: usize = brand_families().iter().map(|f| dtc_count(f)).sum();
    assert_eq!(all.len(), dtc_count("") + brands);
    assert!(dtc_count("") > 1300);

    let mut generic_found = false;
    let mut vag_found = false;
    let mut honda_found = false;
    for e in &all {
        assert!(!e.text.is_empty());
        assert!(!e.family_label.is_empty());
        if e.code == "P0301" && e.family.is_empty() {
            generic_found = true;
        }
        if e.code == "P1559" && e.family == "VAG" {
            vag_found = true;
        }
        if e.code == "P1128" && e.family == "HONDA" {
            honda_found = true;
        }
    }
    assert!(generic_found);
    assert!(vag_found);
    assert!(honda_found);
}

#[test]
fn common_codes_come_with_plain_language_help() {
    let _lang = german();
    let with_details = dtc_lexicon()
        .iter()
        .filter(|e| e.family.is_empty() && lookup_dtc(&e.code, "").has_details)
        .count();
    assert!(with_details >= 250);

    for code in [
        "P0171", "P0420", "P0442", "P0101", "P0128", "P0016", "P0401", "P2463", "P0380", "P20EE",
        "P0562", "U0100", "C0035", "B0001", "P0299",
    ] {
        let info = lookup_dtc(code, "");
        assert!(info.has_details, "{code}");
        assert!(!info.advice.is_empty(), "{code}");
        assert!(!info.causes.is_empty(), "{code}");
        assert!(!info.checks.is_empty(), "{code}");
    }
}

#[test]
fn fault_texts_follow_the_active_language() {
    let lang = german();
    assert!(lookup_dtc("P0217", "").text.contains("überhitzt"));
    lang.set(Language::English);
    let cat = lookup_dtc("P0420", "");
    assert!(cat.text.contains("Catalyst"));
    assert!(cat.advice.contains("emissions test"));
    assert_eq!(cost_class_label(cat.cost_class), "expensive");
    assert_eq!(
        cat.system_name,
        "Exhaust: oxygen sensors and catalytic converter"
    );
    assert!(
        lookup_dtc("P1999", "Renault")
            .text
            .contains("manufacturer-specific, Renault/Dacia")
    );
    assert!(describe_dtc_for_brand("P1128", "Honda").contains("MAP sensor"));
    assert_eq!(severity_label_of("P0300"), "High");
    assert_eq!(brand_family_label(""), "SAE/ISO (all brands)");
    // Back in German the same lookups read German again.
    lang.set(Language::German);
    assert!(lookup_dtc("P0420", "").text.contains("Katalysator"));
    assert!(describe_dtc("P0171").contains("mager"));
}

fn severity_label_of(code: &str) -> &'static str {
    crate::severity::severity_label(lookup_dtc(code, "").severity)
}

#[test]
fn english_texts_for_the_data_tables() {
    let _lang = english();
    assert!(describe_dtc("P0171").contains("lean"));
}

#[test]
fn no_long_dashes_and_no_empty_texts_in_either_language() {
    for lang in [Language::German, Language::English] {
        let _guard = with(lang);
        let mut seen = HashSet::new();
        for e in dtc_lexicon() {
            let what = format!("{} {}", e.code, e.family);
            assert!(!has_long_dash(&e.text), "{what}");
            if !seen.insert(format!("{}{}", e.code, e.family)) {
                continue;
            }
            let info = lookup_dtc(&e.code, &e.family);
            assert!(!info.advice.is_empty(), "{what}");
            assert!(!has_long_dash(&info.advice), "{what}");
            for line in &info.causes {
                assert!(!has_long_dash(line), "{what}");
            }
            for line in &info.checks {
                assert!(!has_long_dash(line), "{what}");
            }
        }
    }
}

#[test]
fn every_catalog_translates_the_core_texts() {
    let guard = english();
    let english_text = lookup_dtc("P0171", "").text;
    assert!(!english_text.is_empty());
    for info in languages().iter().filter(|i| i.complete) {
        if info.id == Language::English {
            continue;
        }
        guard.set(info.id);
        let text = lookup_dtc("P0171", "").text;
        assert!(!text.is_empty(), "{}", info.code);
        assert_ne!(text, english_text, "{}", info.code);
        assert_ne!(l("Motor", "Engine"), "Engine", "{}", info.code);
    }
    // Unknown texts fall back to English, never to nothing.
    assert_eq!(
        translate_core(Language::French, "no such text here"),
        "no such text here"
    );
}

#[test]
fn the_generated_tables_are_sorted_and_free_of_duplicates() {
    // The lookup is a binary search, so a table out of order would lose codes.
    let mut tables: Vec<(&str, &[Record])> = vec![
        ("P", tables::generic_powertrain()),
        ("C", tables::generic_chassis()),
        ("B", tables::generic_body()),
        ("U", tables::generic_network()),
    ];
    for f in tables::families() {
        tables.push((f.key, f.records));
    }
    tables.push(("BMW numbers", tables::bmw_numbers()));
    for (name, table) in tables {
        for pair in table.windows(2) {
            assert!(
                pair[0].code < pair[1].code,
                "{name}: {} before {}",
                pair[0].code,
                pair[1].code
            );
        }
        for r in table {
            assert!(r.detail == NO_DETAIL || (r.detail as usize) < tables::details().len());
        }
    }
}

#[test]
fn composed_codes_read_like_written_ones() {
    let lang = german();
    // Part with a letter, then the fault type.
    let hv = lookup_dtc("P0ABC", "");
    assert!(hv.known);
    assert_eq!(hv.system, DtcSystem::Hybrid);
    assert!(hv.text.starts_with("Hybridbatterie"), "{}", hv.text);
    assert!(
        hv.text.contains(" A ") && hv.text.ends_with(" - Spannung im Stromkreis zu niedrig"),
        "{}",
        hv.text
    );
    // Lost communication leads with the fault type.
    let comm = lookup_dtc("U0201", "");
    assert!(comm.known);
    assert!(comm.text.starts_with("Keine Verbindung: "), "{}", comm.text);
    assert!(comm.has_details);
    lang.set(Language::English);
    assert_eq!(
        lookup_dtc("P0ABC", "").text,
        "Hybrid/EV battery pack voltage sense A - circuit voltage too low"
    );
    assert_eq!(
        lookup_dtc("U0201", "").text,
        "Lost communication: Door control module C"
    );
    // Two arguments, bank and sensor.
    assert_eq!(
        lookup_dtc("P2082", "").text,
        "Exhaust gas temperature sensor bank 2 sensor 1 - implausible signal"
    );
    // Every other language translates the phrases instead of falling back to English.
    for info in languages().iter().filter(|i| i.complete) {
        if matches!(info.id, Language::English | Language::German) {
            continue;
        }
        lang.set(info.id);
        let text = lookup_dtc("U0201", "").text;
        assert!(
            !text.contains("Lost communication"),
            "{}: {text}",
            info.code
        );
        assert!(
            !lookup_dtc("P0ABC", "").text.contains("circuit low"),
            "{}",
            info.code
        );
    }
}

#[test]
fn every_composed_text_is_complete_in_every_language() {
    let lang = english();
    for info in languages().iter().filter(|i| i.complete) {
        lang.set(info.id);
        for letter in SYSTEM_LETTERS {
            for r in generic_for(letter) {
                let text = r.text();
                assert!(!text.is_empty(), "{} {}", info.code, r.code);
                assert!(!text.contains('%'), "{} {}: {text}", info.code, r.code);
                assert!(!has_long_dash(&text), "{} {}: {text}", info.code, r.code);
            }
        }
    }
}

#[test]
fn the_hybrid_network_body_and_chassis_blocks_are_filled() {
    let count = |letter: char, lo: i32, hi: i32| {
        generic_for(letter)
            .iter()
            .filter(|r| (lo..=hi).contains(&code_number(r.code)))
            .count()
    };
    assert!(
        count('P', 0x0A00, 0x0FFF) > 400,
        "hybrid and electric P0A00 to P0FFF"
    );
    assert!(count('P', 0x2A00, 0x2FFF) > 100, "P2A00 to P2FFF");
    assert!(count('U', 0x0000, 0x0FFF) > 200, "network U0");
    assert!(count('U', 0x3000, 0x3FFF) > 15, "network U3");
    assert!(count('C', 0x0000, 0x0FFF) > 100, "chassis C0");
    assert!(count('B', 0x0000, 0x0FFF) > 15, "body B0");
}

#[test]
fn unknown_codes_take_the_area_of_their_neighbours() {
    let _lang = german();
    // P013x is oxygen sensor bank 1 sensor 1 throughout; a code the table
    // does not list still names the exhaust area.
    let rule = find_rule("P013F").expect("rule");
    assert_eq!(rule.system, DtcSystem::Exhaust);
    assert_eq!(rule.hi - rule.lo, 0xF);
    // Wider ranges still answer where no block rule exists.
    let u06 = lookup_dtc("U06FE", "");
    assert!(!u06.known);
    assert_eq!(u06.system, DtcSystem::Network);
    assert!(u06.text.contains("Sensor oder Steller"), "{}", u06.text);
    assert!(u06.has_details);
    let hv = lookup_dtc("U3FFE", "");
    assert_eq!(hv.system, DtcSystem::Hybrid);
    assert_eq!(hv.severity, Severity::High);
    let power = lookup_dtc("U34FE", "");
    assert!(power.text.contains("Versorgung"), "{}", power.text);
    // Manufacturer ranges keep the wide group rules only.
    let maker = find_rule("P113F").expect("rule");
    assert!(maker.hi - maker.lo > 0xF);
    // Every code of every letter finds some group.
    for letter in SYSTEM_LETTERS {
        for second in 0..4 {
            for n in (0..0x1000).step_by(0x37) {
                let code = format!("{letter}{second}{n:03X}");
                assert!(find_rule(&code).is_some(), "{code}");
            }
        }
    }
}

#[test]
fn single_source_codes_say_so_in_every_language() {
    let lang = german();
    // Two sources agree on P0ABC: no note.
    let confirmed = lookup_dtc("P0ABC", "");
    assert!(!confirmed.single_source);
    assert_eq!(confirmed.source_note(), "");
    // Only obdex defines U0177 (lost communication with restraints sensor H).
    let single = lookup_dtc("U0177", "");
    assert!(single.known && single.single_source);
    assert_eq!(single.source_note(), "Bedeutung aus einer Quelle");
    assert!(single.text.contains(" H"), "{}", single.text);
    lang.set(Language::English);
    assert_eq!(
        lookup_dtc("U0177", "").source_note(),
        "Meaning from one source"
    );
    for info in languages().iter().filter(|i| i.complete) {
        if matches!(info.id, Language::English | Language::German) {
            continue;
        }
        lang.set(info.id);
        let note = lookup_dtc("U0177", "").source_note();
        assert!(
            !note.is_empty() && note != "Meaning from one source",
            "{}",
            info.code
        );
    }
    // Written-out codes and unknown codes carry no note.
    assert_eq!(lookup_dtc("P0300", "").source_note(), "");
    assert_eq!(lookup_dtc("P09FE", "").source_note(), "");
    // The lexicon carries the flag too.
    let lexicon = dtc_lexicon();
    assert!(lexicon.iter().any(|e| e.code == "U0177" && e.single_source));
    assert!(
        lexicon
            .iter()
            .any(|e| e.code == "P0ABC" && !e.single_source)
    );
}

#[test]
fn both_tiers_fill_every_sae_block() {
    let (mut confirmed, mut single) = (0, 0);
    for letter in SYSTEM_LETTERS {
        for r in generic_for(letter) {
            if r.single_source {
                single += 1;
            } else {
                confirmed += 1;
            }
        }
    }
    assert!(confirmed > 3000, "{confirmed}");
    assert!(single > 5000, "{single}");
    assert!(dtc_count("") > 9000);
}

#[test]
fn generic_codes_from_phrases_read_in_the_chosen_language() {
    // The interface of the app carries no fault code texts; this table is
    // their only source, so a code put together from phrases (B0003) and a
    // written out one (P0420) must come translated from here.
    let lang = english();
    let composed_en = lookup_dtc("B0003", "").text;
    let written_en = lookup_dtc("P0420", "").text;
    assert!(!composed_en.contains('%'), "{composed_en}");
    for code in ["fr", "hi", "ja"] {
        lang.set(caruspex_i18n::language_from_code(code));
        let composed = lookup_dtc("B0003", "").text;
        assert_ne!(composed, composed_en, "{code}");
        assert!(!composed.contains('%'), "{code}: {composed}");
        assert_ne!(lookup_dtc("P0420", "").text, written_en, "{code}");
    }
}

#[test]
fn porsche_and_jaguar_land_rover_have_their_own_codes() {
    let _lang = english();
    assert_eq!(brand_family("Porsche"), "PORSCHE");
    for brand in ["Jaguar", "Land Rover", "land-rover", "Range Rover"] {
        assert_eq!(brand_family(brand), "JLR", "{brand}");
    }
    let battery = lookup_dtc("P1D6C", "Porsche");
    assert_eq!(battery.text, "Battery sensor - fault");
    assert!(!battery.single_source);
    let brake = lookup_dtc("C2007", "Land Rover");
    assert_eq!(brake.text, "Right park brake motor");
    assert_eq!(brake.system, DtcSystem::Brakes);
    // One bulletin only, and nothing is taken over from or given to VAG.
    assert!(lookup_dtc("P1767", "Porsche").single_source);
    assert!(!lookup_dtc("P1767", "Audi").known);
    assert!(!lookup_dtc("B1042", "Porsche").known);
    assert!(lookup_dtc("B1042", "Audi").known);
    // Both have C1198, each with the meaning of its own bulletin.
    assert_eq!(lookup_dtc("C1198", "Audi").text, "Low beam");
    assert_eq!(
        lookup_dtc("C1198", "Porsche").text,
        "Low beam temperature sensor"
    );
}

#[test]
fn codes_of_the_seventh_import() {
    let _lang = english();
    // Every diagnosis in the workshop leaves these two, so they are no fault.
    for code in ["U17A0", "C140D"] {
        let info = lookup_dtc(code, "Porsche");
        assert_eq!(info.severity, crate::severity::Severity::Info, "{code}");
        assert!(
            info.text.contains("normal after a workshop diagnosis"),
            "{code}"
        );
    }
    assert!(!lookup_dtc("B184C", "Porsche").single_source);
    let overheated = lookup_dtc("P17F0", "Porsche");
    assert_eq!(overheated.text, "Transmission - over temperature");
    assert_eq!(overheated.system, DtcSystem::Transmission);
    // Porsche's gearbox numbers are not those of the VAG family.
    assert!(!lookup_dtc("P18D0", "Audi").known);
    // Filed under fuel before.
    let pump = lookup_dtc("P173B", "Subaru");
    assert_eq!(pump.system, DtcSystem::Transmission);
    assert_eq!(lookup_dtc("P1C7E", "Subaru").system, DtcSystem::Hybrid);
    let welded = lookup_dtc("P101B", "Mitsubishi");
    assert_eq!(
        welded.text,
        "DC quick charging contactor positive - welded (documented for: i-MiEV 2016)"
    );
    let lost = lookup_dtc("U215B", "Mitsubishi");
    assert_eq!(
        lost.text,
        "Lost communication: Power distribution module (IPDM) \
         (documented for: Outlander PHEV 2023-2025)"
    );
    assert_eq!(
        lookup_dtc("P1701", "Saab").text,
        "Neutral control, neutral condition"
    );
    assert_eq!(brand_family("BYD"), "BYD");
    assert_eq!(brand_family("Maxus"), "MAXUS");
}

/// A bulletin on the Polestar 2 (10249196) names P1A60, so its text has to
/// come up for the car it was written for.
#[test]
fn a_polestar_gets_the_texts_of_the_volvo_family() {
    let _lang = english();
    assert_eq!(brand_family("Polestar"), "VOLVO");
    assert_eq!(brand_family_label("VOLVO"), "Volvo/Polestar");
    let polestar = lookup_dtc("P1A60", "Polestar");
    assert!(polestar.known);
    assert_eq!(polestar.text, lookup_dtc("P1A60", "Volvo").text);
    // An open maker code (LYV) finds the same family.
    let either = ["Volvo".to_string(), "Polestar".to_string()];
    assert_eq!(brand_for_codes("", &either), "Volvo");
}

#[test]
fn suzuki_saab_and_isuzu_have_their_own_codes() {
    let _lang = english();
    assert_eq!(brand_family("Suzuki"), "SUZUKI");
    assert_eq!(brand_family("SAAB"), "SAAB");
    assert_eq!(brand_family("Isuzu"), "ISUZU");
    let airbag = lookup_dtc("B1378", "Suzuki");
    assert_eq!(
        airbag.text,
        "Driver side airbag circuit resistance - too high \
         (documented for: Forenza 2005-2006, Reno 2005-2006)"
    );
    assert!(airbag.single_source);
    // Two bulletins, but one text filed twice: one source.
    assert!(lookup_dtc("P1340", "Isuzu").single_source);
    // Nothing is taken over from GM.
    assert!(lookup_dtc("P1000", "Chevrolet").known);
    assert!(!lookup_dtc("P1000", "Isuzu").known);
    assert!(!lookup_dtc("P1000", "Saab").known);
}

#[test]
fn saab_keeps_its_own_meaning_of_a_gm_code() {
    let _lang = english();
    let gm = lookup_dtc("P1391", "Chevrolet");
    assert_eq!(gm.text, "Rough road sensor - implausible signal");
    let saab = lookup_dtc("P1391", "Saab");
    assert_eq!(saab.text, "Misfire endangers the catalyst with low fuel");
    // All documents of GM are one source; a bulletin that says the same
    // confirms a code.
    assert!(gm.single_source && saab.single_source);
    assert!(!lookup_dtc("P1811", "Chevrolet").single_source);
    // Nothing of GM holds for Opel.
    assert!(!lookup_dtc("P1391", "Opel").known);
}

#[test]
fn truck_makers_do_not_get_the_codes_of_the_car_brand() {
    for brand in ["Volvo Trucks", "Renault Trucks"] {
        assert_eq!(brand_family(brand), "", "{brand}");
    }
    assert_eq!(brand_family("Volvo"), "VOLVO");
    assert_eq!(brand_family("Renault"), "RENAULT");
    // Trucks here means the pickups of Ram.
    assert_eq!(brand_family("Ram Trucks"), "CHRYSLER");
    // VF6 stands on trucks and on vans of Renault: the VIN alone decides
    // for neither.
    let both = ["Renault Trucks".to_string(), "Renault".to_string()];
    assert_eq!(brand_for_codes("", &both), "");
}

#[test]
fn manufacturer_codes_from_bulletins_are_composed_and_tiered() {
    let lang = english();
    // The US brands of the former FCA have their own family now.
    for brand in ["Jeep", "Dodge", "Chrysler", "RAM", "Ram Trucks"] {
        assert_eq!(brand_family(brand), "CHRYSLER", "{brand}");
    }
    // Two bulletins from different months: no note.
    let fiat = lookup_dtc("P1046", "Fiat");
    assert!(fiat.known && fiat.manufacturer_specific);
    assert_eq!(fiat.family, "FIAT");
    assert!(!fiat.single_source);
    assert_eq!(
        fiat.text,
        "Cylinder 1 oil supply solenoid valve (variable valve lift) - overcurrent"
    );
    assert_eq!(fiat.system, DtcSystem::ValveTiming);
    assert!(fiat.has_details);
    // The same code means nothing known on a brand without that bulletin.
    assert!(!lookup_dtc("P1046", "Renault").known);
    // Lost communication and invalid data lead with the fault type.
    assert_eq!(
        lookup_dtc("U1424", "Jeep").text,
        "Invalid data received: Engine torque signal"
    );
    // One bulletin only: the note says so.
    let single = lookup_dtc("C1140", "Mercedes-Benz");
    assert!(single.known && single.single_source);
    assert_eq!(single.source_note(), "Meaning from one source");
    // No source found at all: the note says that instead.
    let open = lookup_dtc("P1102", "Volkswagen");
    assert!(open.known && open.unconfirmed && !open.single_source);
    assert_eq!(open.source_note(), "Unconfirmed: no source found");
    let marked = dtc_lexicon().iter().filter(|e| e.unconfirmed).count();
    assert_eq!(marked, 119);
    // Read again in the sources on 2026-12-28.
    for (code, brand, text) in [
        ("P1726", "Nissan", "Electronic throttle control"),
        (
            "P1278",
            "Nissan",
            "Response of the air-fuel ratio sensor, bank 1 - from rich to lean",
        ),
        ("U2500", "Mazda", "Front camera - error signal received"),
        ("P1023", "Porsche", "Fuel pressure"),
    ] {
        assert_eq!(lookup_dtc(code, brand).text, text, "{code} {brand}");
    }
    // The same bulletin filed twice under two numbers is one source.
    assert!(lookup_dtc("C10D0", "Jeep").single_source);
    assert!(!lookup_dtc("B2A16", "Subaru").single_source);
    // Found in Ford's own list (NHTSA PE13-003): a source now, and still a
    // code of the throttle, although its text is put together from phrases.
    let ford = lookup_dtc("P1120", "Ford");
    assert!(ford.known && ford.single_source && !ford.unconfirmed);
    assert!(ford.throttle_related);
    lang.set(Language::German);
    assert_eq!(
        lookup_dtc("P1046", "Alfa Romeo").text,
        "Ölversorgungs-Magnetventil Zylinder 1 (variabler Ventilhub) - Überstrom"
    );
    // Every language has the phrases, none falls back to English.
    for info in languages().iter().filter(|i| i.complete) {
        if matches!(info.id, Language::English | Language::German) {
            continue;
        }
        lang.set(info.id);
        let text = lookup_dtc("P1046", "Fiat").text;
        assert!(!text.contains("overcurrent"), "{}: {text}", info.code);
        assert!(!text.contains('%'), "{}: {text}", info.code);
        for f in tables::families() {
            for r in f.records.iter().chain(own_numbers(f.key)) {
                let t = r.text();
                assert!(
                    !t.is_empty() && !t.contains('%'),
                    "{} {} {}",
                    info.code,
                    f.key,
                    r.code
                );
                assert!(!has_long_dash(&t), "{} {}: {t}", info.code, r.code);
            }
        }
    }
    // The lexicon lists the composed brand codes with their tier.
    let lexicon = dtc_lexicon();
    assert!(
        lexicon
            .iter()
            .any(|e| e.code == "C1140" && e.family == "MERCEDES" && e.single_source)
    );
    assert!(
        lexicon
            .iter()
            .any(|e| e.code == "P1D73" && e.family == "CHRYSLER" && !e.single_source)
    );
    assert!(dtc_count("CHRYSLER") > 200);
    assert!(dtc_count("FIAT") > 40);
}

/// Newer BMW and Mini units report a six digit number. Its meaning comes from
/// the table of its own, for the BMW family only.
#[test]
fn bmw_numbers_have_their_own_table() {
    let lang = german();
    let info = lookup_dtc("102001", "BMW");
    assert!(info.known);
    assert_eq!(info.family, "BMW");
    assert!(info.manufacturer_specific);
    assert!(!info.single_source, "three bulletins");
    assert!(info.text.contains("Luftmasse"), "{}", info.text);
    assert_eq!(info.system_name, dtc_system_name(info.system));
    assert!(!info.causes.is_empty());
    // Lower case and spaces as typed by a person.
    assert_eq!(lookup_dtc(" 0317f1 ", "BMW").code, "0317F1");
    assert!(lookup_dtc("0317F1", "BMW").single_source);

    // One that no source names says so and is not called invalid. The next
    // step is the workshop software.
    let unknown = lookup_dtc("480A10", "BMW");
    assert!(!unknown.known);
    assert!(unknown.text.contains("nicht frei"), "{}", unknown.text);
    assert!(unknown.checks.last().unwrap().contains("nachschlagen"));
    // Other brands do not use these numbers.
    for brand in ["VAG", "TOYOTA", ""] {
        assert!(!lookup_dtc("102001", brand).known, "{brand}");
    }

    let listed = dtc_lexicon();
    let numbers = listed.iter().filter(|e| e.code.len() == 6).count();
    assert!(numbers >= 399, "{numbers}");
    assert!(
        listed
            .iter()
            .filter(|e| e.code.len() == 6)
            .all(|e| e.family == "BMW")
    );
    assert!(dtc_count("BMW") >= numbers);

    lang.set(Language::English);
    let info = lookup_dtc("102001", "BMW");
    assert!(info.text.contains("Air mass"), "{}", info.text);
}

/// What the sources do not say has to stay open: one text for the Volvo
/// temperature sensors, no second source where there is only one.
#[test]
fn corrected_and_open_codes_say_what_is_documented() {
    let _lang = english();
    for code in ["P1A60", "P1A6F", "P1A7A"] {
        let info = lookup_dtc(code, "VOLVO");
        assert!(
            info.text.contains("which one is not documented"),
            "{code} {}",
            info.text
        );
        assert!(info.single_source, "{code}");
    }
    // No bank, because the bulletin names none.
    let vag = lookup_dtc("P1411", "VAG");
    assert!(vag.known && !vag.text.contains("bank"), "{}", vag.text);
    assert!(
        lookup_dtc("P1443", "TOYOTA")
            .text
            .contains("AIR system control valve")
    );
    assert!(lookup_dtc("P1B0F", "OPEL").known);
}

/// Bulletins and UDS tools write the failure type behind the code, and BMW's
/// numbers with 0x in front.
#[test]
fn codes_with_a_failure_byte_or_0x_are_found() {
    let _lang = english();
    let plain = lookup_dtc("P1127", "TOYOTA");
    for code in ["P1127-13", "p1127:1A", "P112749", "P1127 00"] {
        let info = lookup_dtc(code, "TOYOTA");
        assert_eq!(
            (info.code, info.text),
            (plain.code.clone(), plain.text.clone())
        );
    }
    for code in ["P1127-1", "P1127-GG", "P11271", "P1127-1234"] {
        assert!(!lookup_dtc(code, "TOYOTA").known, "{code}");
    }
    assert_eq!(
        lookup_dtc("0x102001", "BMW").text,
        lookup_dtc("102001", "BMW").text
    );
}

/// Where a code means something else on another model line, the text keeps
/// its own meaning and names the other one in brackets, in the lookup and in
/// the lexicon alike.
#[test]
fn codes_that_depend_on_the_model_line_say_so() {
    let _lang = english();
    let porsche = lookup_dtc("P17D0", "Porsche");
    assert!(
        porsche.text.starts_with("Excessive clutch 2 slippage ("),
        "{}",
        porsche.text
    );
    assert!(porsche.text.contains("Panamera 970"), "{}", porsche.text);
    assert!(porsche.single_source);
    let gm = lookup_dtc("P1400", "Pontiac");
    assert!(
        gm.text.contains("sub throttle position sensor"),
        "{}",
        gm.text
    );
    // The note belongs to the family: Ford's P1400 has none.
    assert!(!lookup_dtc("P1400", "Ford").text.contains("Prizm"));
    let lexicon = dtc_lexicon();
    let entry = lexicon
        .iter()
        .find(|e| e.family == "NISSAN" && e.code == "C258E")
        .unwrap();
    assert!(entry.text.contains("QX60"), "{}", entry.text);
}

/// Rows the brand checks of 2026-12 found wrong, read again in their sources.
#[test]
fn corrected_rows_say_what_their_sources_say() {
    let _lang = english();
    for (code, brand, text) in [
        (
            "P183E",
            "Chevrolet",
            "Transmission internal mode switch 2 reports an invalid position",
        ),
        (
            "P1334",
            "Saab",
            "Combustion detection signal (ion current), cylinders 3 and 4 - no signal",
        ),
        (
            "P1623",
            "Saab",
            "Lost communication: Transmission control module",
        ),
        ("P1625", "Saab", "Lost communication: ABS control module"),
        (
            "2223A8",
            "BMW",
            "Inverter in the electric machine electronics - internal fault",
        ),
        (
            "135B11",
            "BMW",
            "Valvetronic servomotor 2, phase V - open circuit",
        ),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.text.starts_with(text), "{brand} {code}: {}", info.text);
    }
    // The area decides which help is shown and where to look on the car.
    for (code, brand, system) in [
        ("P1441", "Nissan", DtcSystem::Evap),
        ("P1B01", "Nissan", DtcSystem::Hybrid),
        ("P1B68", "Infiniti", DtcSystem::Hybrid),
        ("P1C70", "Ram", DtcSystem::DieselAftertreatment),
        ("P112C", "Jeep", DtcSystem::Exhaust),
    ] {
        assert_eq!(lookup_dtc(code, brand).system, system, "{brand} {code}");
    }
}

/// Meanings the checks per brand found wrong in their second round, one or
/// more for every family: the part, the side or the kind of fault was another.
#[test]
fn corrected_meanings_of_all_brands() {
    let _lang = english();
    for (code, brand, text) in [
        (
            "B1994",
            "Ford",
            "Driver side airbag circuit resistance - too high",
        ),
        (
            "B1998",
            "Ford",
            "Passenger side airbag circuit resistance - too high",
        ),
        (
            "P1211",
            "Ford",
            "Injector control pressure - control deviation",
        ),
        ("B1A56", "Jaguar", "Telephone antenna"),
        (
            "C1417",
            "Alfa Romeo",
            "Adaptive cruise control sensor misaligned horizontally",
        ),
        (
            "C1418",
            "Jeep",
            "Adaptive cruise control sensor misaligned vertically",
        ),
        (
            "U1281",
            "Honda",
            "Lost communication: Body control module (MICU)",
        ),
        ("C1611", "Acura", "Rear wheel steering actuator left"),
        ("C1621", "Honda", "Rear wheel steering actuator right"),
        ("P1120", "Hyundai", "Fuel inlet metering valve - fault"),
        ("P1327", "Kia", "Engine piston noise detected"),
        ("C2005", "Mazda", "Right park brake actuator"),
        ("C2006", "Mazda", "Left park brake actuator"),
        (
            "B1963",
            "Mercedes-Benz",
            "Soft top bow 1 actuator motor right",
        ),
        (
            "U118A",
            "Mercedes-Benz",
            "Lost communication: Left headlamp leveling control module",
        ),
        (
            "P1F6E",
            "Toyota",
            "Fuel cell air pressure regulating valve - stuck",
        ),
        ("P3004", "Lexus", "High voltage system - fault"),
        ("B12C2", "Volkswagen", "Left brake lamp"),
        ("U1013", "Audi", "Control unit - not coded"),
        ("U1014", "Audi", "Control unit - incorrectly coded"),
        ("P1386", "Volkswagen", "Control unit - faulty"),
        ("P1B02", "Porsche", "12 volt battery monitoring"),
        (
            "B1538",
            "Volvo",
            "High voltage battery disconnect line from the airbag control unit",
        ),
        (
            "P1512",
            "Chevrolet",
            "Throttle position sensor minimum position - not learned",
        ),
        (
            "P1411",
            "GMC",
            "EGR cooler bypass valve - control circuit voltage too low",
        ),
        (
            "P1135",
            "Saab",
            "HO2S heater bank 1 sensor 1 - circuit voltage too low",
        ),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.text.starts_with(text), "{brand} {code}: {}", info.text);
    }
    // One number, two meanings: the text names the cars it is read for.
    for (code, brand, note) in [
        ("P3005", "Mercedes-Benz", "OM642"),
        ("U1412", "Fiat", "Tonale"),
        ("C1850", "Honda", "Ridgeline"),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.text.contains(note), "{brand} {code}: {}", info.text);
    }
}

/// Codes of BMW, the Volkswagen group and Porsche that had no meaning before,
/// one of each kind of wording, read in the bulletin the row names.
#[test]
fn new_codes_of_bmw_vag_and_porsche() {
    let _lang = english();
    for (code, brand, text) in [
        (
            "B1042",
            "Audi",
            "Seat belt buckle switch, driver side, second row",
        ),
        ("B18E3", "Audi", "Speaker channel 5"),
        (
            "B114E",
            "Audi",
            "Tiptronic downshift button on the steering wheel",
        ),
        (
            "B1272",
            "Audi",
            "Connection between antenna amplifier 1 and antenna",
        ),
        ("U1406", "Audi", "Quiescent current too high"),
        ("U14D9", "Volkswagen", "Gateway - message missing"),
        ("C1198", "Porsche", "Low beam temperature sensor"),
        (
            "C129A",
            "Porsche",
            "Front power electronics initialisation failure",
        ),
        (
            "U12B6",
            "Porsche",
            "Lost communication: All wheel drive control module",
        ),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.known, "{brand} {code}");
        assert!(info.text.starts_with(text), "{brand} {code}: {}", info.text);
    }
    for (number, text) in [
        ("805981", "High beam headlight - defective"),
        ("930A5B", "Door airbag sensor front left - open circuit"),
        (
            "8031A8",
            "Rear side right ultrasonic sensor - software fault",
        ),
        (
            "035BC7",
            "Left side panel rear light module on the body CAN",
        ),
    ] {
        let info = lookup_dtc(number, "BMW");
        assert!(info.text.starts_with(text), "BMW {number}: {}", info.text);
    }
}

/// Codes of GM that had no meaning before, read in the OBD document or the
/// bulletin the row names. None of them reaches Opel.
#[test]
fn new_codes_of_gm() {
    let _lang = english();
    for (code, text) in [
        (
            "P1A9D",
            "Starter/generator inverter phase U temperature sensor - circuit voltage too high",
        ),
        (
            "P1A85",
            "Starter/generator control module coolant level sensor 4 - circuit voltage too low",
        ),
        (
            "U1844",
            "Lost communication: Hybrid/EV powertrain control module",
        ),
        ("B3009", "Engine hood switch - signal too high"),
        ("P312B", "Fuel rail pressure sensor bank 2 - internal fault"),
        (
            "P1808",
            "Transmission fluid pressure position switch - stuck off",
        ),
    ] {
        let info = lookup_dtc(code, "Chevrolet");
        assert!(info.known, "{code}");
        assert!(info.text.starts_with(text), "{code}: {}", info.text);
        assert!(!lookup_dtc(code, "Opel").known, "{code} reached Opel");
    }
}

#[test]
fn new_codes_of_hyundai_volvo_and_subaru() {
    let _lang = english();
    for (code, brand, text) in [
        ("C1290", "Kia", "Electric power steering torque sensor"),
        (
            "P1E0C",
            "Hyundai",
            "On-board charger input relay - stuck closed",
        ),
        (
            "B1487",
            "Kia",
            "Passenger airbag, stage 2 - short to ground",
        ),
        ("U14D5", "Volvo", "Front camera calibration"),
        (
            "C2922",
            "Subaru",
            "Front left damper control acceleration sensor - circuit voltage too high",
        ),
        (
            "P1C46",
            "Subaru",
            "Hybrid battery cell block voltages uneven",
        ),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.known, "{brand} {code}");
        assert!(info.text.starts_with(text), "{brand} {code}: {}", info.text);
    }
}

#[test]
fn new_codes_of_mercedes_toyota_and_chrysler() {
    let _lang = english();
    for (code, brand, text) in [
        (
            "P13BB",
            "Mercedes-Benz",
            "Diesel injector zero quantity calibration",
        ),
        (
            "P2F1D",
            "Mercedes-Benz",
            "Turbocharger control unit switched off improperly",
        ),
        ("P11EC", "Lexus", "Bank 1 air-fuel ratio imbalance"),
        ("C1252", "Toyota", "Brake booster pump motor runs too long"),
        (
            "C15C2",
            "Jeep",
            "Damping valve solenoid front left (compression stage)",
        ),
        ("P1731", "Dodge", "Incorrect gear engaged"),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.known, "{brand} {code}");
        assert!(info.text.starts_with(text), "{brand} {code}: {}", info.text);
    }
}

#[test]
fn new_codes_of_honda_mazda_and_ford() {
    let _lang = english();
    for (code, brand, text) in [
        ("C1861", "Acura", "Vehicle spin detected"),
        ("C1644", "Honda", "Air suspension height sensor front left"),
        ("B1B5A", "Mazda", "Right rear side parking sensor"),
        ("P1C12", "Mazda", "Fuel tank pressure sensor - stuck"),
        (
            "P1212",
            "Ford",
            "Injection control pressure lower than requested",
        ),
        ("P1105", "Lincoln", "Upper generator - fault"),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.known, "{brand} {code}");
        assert!(info.text.starts_with(text), "{brand} {code}: {}", info.text);
    }
}

#[test]
fn new_codes_of_nissan_jaguar_and_fiat() {
    let _lang = english();
    for (code, brand, text) in [
        ("B1018", "Nissan", "Occupant classification system"),
        (
            "P3102",
            "Infiniti",
            "High voltage battery not registered in the car",
        ),
        ("P1B48", "Jaguar", "High voltage battery voltage deviation"),
        ("B1064", "Land Rover", "Seat motor"),
        ("B23AE", "Fiat", "Power inverter module"),
        (
            "U11F6",
            "Fiat",
            "Lost communication: Telematic control module",
        ),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(info.known, "{brand} {code}");
        assert!(info.text.starts_with(text), "{brand} {code}: {}", info.text);
    }
}

/// Where the sources name only some cars of a family, the text says which.
#[test]
fn codes_name_the_cars_they_are_documented_for() {
    let _lang = english();
    let text = |code: &str, brand: &str| lookup_dtc(code, brand).text;
    assert_eq!(
        text("P1382", "Suzuki"),
        "Wheel speed sensor - fault (documented for: Verona 2005)"
    );
    // Runs of codes, first, middle and last, and nothing outside of them.
    for code in ["B1527", "B1556", "B1558"] {
        assert!(
            text(code, "Mitsubishi")
                .ends_with("(documented for: Mirage 2014-2015, Outlander Sport 2013-2015)"),
            "{code}"
        );
    }
    assert!(!text("P1400", "Mitsubishi").contains("documented for"));
    assert!(!text("P0301", "Suzuki").contains("documented for"));
    // A note about another meaning names its cars itself.
    assert!(
        lookup_dtc("C2210", "Jeep")
            .text
            .contains("Jeep Renegade 2015 to 2017")
    );
    assert!(!lookup_dtc("C2210", "Jeep").text.contains("documented for"));
    // The lexicon says the same.
    let entry = dtc_lexicon()
        .into_iter()
        .find(|e| e.family == "SUZUKI" && e.code == "P1382");
    assert_eq!(entry.unwrap().text, text("P1382", "Suzuki"));
}

/// The i-MiEV and the Outlander PHEV use some numbers for different faults.
#[test]
fn mitsubishi_codes_name_their_car() {
    let _lang = english();
    for (code, text) in [
        (
            "P1A43",
            "Measuring circuit of the high voltage battery current sensor - fault \
             (so on the i-MiEV 2012, on the Outlander PHEV 2023 it means: \
             Gear lever position sensor 7, circuit high)",
        ),
        (
            "P1A5D",
            "Cell voltage in battery module 12 - too low (documented for: i-MiEV 2012)",
        ),
        (
            "P1A3F",
            "Gear lever position sensor 5 - circuit voltage too high (documented for: Outlander PHEV 2023)",
        ),
        (
            "P1D07",
            "On-board charger output voltage - overvoltage (documented for: i-MiEV 2012-2013)",
        ),
        (
            "B1435",
            "Activation of the left side airbag - open circuit \
             (documented for: Mirage 2014-2018, Mirage G4 2017-2018)",
        ),
        (
            "B1433",
            "Left side airbag circuit - short to battery \
             (documented for: Mirage 2014-2018, Mirage G4 2017-2018)",
        ),
        (
            "U2112",
            "Lost communication: EBA control unit (the maker's abbreviation) \
             (documented for: Outlander PHEV 2025)",
        ),
    ] {
        let info = lookup_dtc(code, "Mitsubishi");
        assert_eq!(info.text, text, "{code}");
        assert!(info.single_source, "{code}");
    }
    // Two bulletins about different cars.
    assert!(!lookup_dtc("U2140", "Mitsubishi").single_source);
}

/// Toyota, Lexus, GM and Maserati use the first numbers from B0100 on for
/// airbags. The generic table called them camera washers, so a fault of the
/// airbag looked harmless.
#[test]
fn airbag_codes_never_sound_harmless() {
    let _lang = english();
    for brand in ["", "Audi", "Chevrolet", "BMW"] {
        for number in (0x0100..=0x014F).filter(|n| !matches!(n, 0x0125 | 0x0126)) {
            let code = format!("B{number:04X}");
            let info = lookup_dtc(&code, brand);
            let what = format!("{brand} {code}: {}", info.text);
            assert_eq!(info.system, DtcSystem::Airbag, "{what}");
            assert_eq!(info.severity, Severity::High, "{what}");
            assert!(info.advice.contains("airbag"), "{what}");
            assert!(!info.text.contains("washer"), "{what}");
            if number != 0x0140 {
                assert!(!info.known, "{what}");
                assert!(
                    info.text.contains("may concern the airbag system"),
                    "{what}"
                );
            }
        }
    }
    for code in ["B0111", "B0116"] {
        for brand in ["Toyota", "Lexus"] {
            let info = lookup_dtc(code, brand);
            assert_eq!(info.text, "Side airbag deployment loop - open circuit");
            assert_eq!(info.system, DtcSystem::Airbag);
        }
    }
    // Belts and airbags outside that block.
    for code in ["B0140", "B0152", "B0154", "B0164", "B0200"] {
        let info = lookup_dtc(code, "");
        assert!(info.known, "{code}");
        assert_eq!(info.severity, Severity::High, "{code}");
        assert_eq!(info.system, DtcSystem::Airbag, "{code}");
    }
    // Cameras in bulletins of Jeep and GM.
    for code in ["B0125", "B0126"] {
        let info = lookup_dtc(code, "");
        assert!(info.known, "{code}");
        assert_eq!(info.system, DtcSystem::Body, "{code}");
        assert!(!info.has_details, "{code}");
    }
}

/// Maserati has its own list. Two of its codes differ from Chrysler, and two
/// from the general meaning.
#[test]
fn maserati_has_its_own_codes() {
    let _lang = english();
    assert_eq!(brand_family("Maserati"), "MASERATI");
    for (code, text, system) in [
        (
            "B0100",
            "Airbag control unit internal fault",
            DtcSystem::Airbag,
        ),
        (
            "B0114",
            "Left curtain airbag circuit - resistance too high",
            DtcSystem::Airbag,
        ),
        (
            "B0115",
            "Right curtain airbag circuit - resistance too high",
            DtcSystem::Airbag,
        ),
        (
            "P2A18",
            "Limited slip differential pressure - too high",
            DtcSystem::Transmission,
        ),
        (
            "C10D0",
            "Electric parking brake control unit",
            DtcSystem::Brakes,
        ),
        (
            "P13D1",
            "Ion current module fuse bank 1 - blown",
            DtcSystem::Ignition,
        ),
    ] {
        let info = lookup_dtc(code, "Maserati");
        assert!(info.known && info.single_source, "{code}");
        assert_eq!(info.text, text);
        assert_eq!(info.system, system, "{code}");
    }
    assert_eq!(lookup_dtc("B0114", "Maserati").severity, Severity::High);
    assert!(!lookup_dtc("C2212", "Maserati").single_source);
    // Other makes keep their meaning.
    assert_ne!(
        lookup_dtc("C10D0", "Jeep").text,
        lookup_dtc("C10D0", "Maserati").text
    );
    assert!(!lookup_dtc("P2A18", "").text.contains("differential"));
}

#[test]
fn the_sister_brands_of_mazda_and_chrysler_find_their_codes() {
    for brand in ["Autozam", "Eunos", "Efini", "Sao Penza"] {
        assert_eq!(brand_family(brand), "MAZDA", "{brand}");
    }
    for brand in ["Plymouth", "Eagle", "DeSoto"] {
        assert_eq!(brand_family(brand), "CHRYSLER", "{brand}");
    }
}

#[test]
fn no_code_promises_that_brakes_steering_or_airbags_work() {
    let lang = german();
    // Brakes, steering, ABS filed under the chassis, a C code nobody knows.
    for code in ["P0555", "C0051", "C0001", "C1ABC"] {
        let info = lookup_dtc(code, "");
        assert_eq!(info.severity, Severity::Medium, "{code}");
        assert!(info.advice.starts_with("Vorsichtig fahren"), "{code}");
        assert!(info.advice.ends_with("nicht weiterfahren."), "{code}");
    }
    // The stricter sentence stays, with the signs behind it.
    let high = lookup_dtc("C0044", "").advice;
    assert!(high.starts_with("Nur noch behutsam"), "{high}");
    assert!(high.ends_with(brake_stop_signs()), "{high}");
    assert!(
        lookup_dtc("P0550", "")
            .advice
            .starts_with("Kann warten, solange")
    );
    // Codes with a text of their own: a wheel sensor and the ABS unit.
    for code in ["C0035", "C0110"] {
        let advice = lookup_dtc(code, "").advice;
        assert!(
            advice.contains("funktioniert meist weiter"),
            "{code}: {advice}"
        );
        assert!(advice.ends_with("nicht weiterfahren."), "{code}: {advice}");
    }

    lang.set(Language::English);
    for e in dtc_lexicon() {
        let info = lookup_dtc(&e.code, &e.family);
        if info.has_details || matches!(info.severity, Severity::Info | Severity::Critical) {
            continue;
        }
        let what = format!("{} {}", e.code, e.family);
        if is_brakes_or_steering(info.system) {
            assert!(info.advice.ends_with(brake_stop_signs()), "{what}");
        } else if info.system == DtcSystem::Airbag && info.severity != Severity::Low {
            assert!(info.advice.contains("may not work in a crash"), "{what}");
        }
    }
}

#[test]
fn safety_advice_is_for_brakes_steering_and_airbags_only() {
    let _lang = german();
    let advice = |system, severity, soon| safety_advice(system, severity, soon);
    for system in [DtcSystem::Brakes, DtcSystem::Steering, DtcSystem::Chassis] {
        let soon = advice(system, Severity::High, true).unwrap();
        let later = advice(system, Severity::Medium, false).unwrap();
        assert!(soon.starts_with("Vorsichtig fahren"), "{soon}");
        assert!(later.starts_with("Kann warten, solange"), "{later}");
        assert!(soon.ends_with(brake_stop_signs()) && later.ends_with(brake_stop_signs()));
        // "Do not drive on" and "not a fault" say it already.
        assert_eq!(advice(system, Severity::Critical, true), None);
        assert_eq!(advice(system, Severity::Info, false), None);
    }
    let airbag = advice(DtcSystem::Airbag, Severity::High, true).unwrap();
    assert!(airbag.contains("Unfall"), "{airbag}");
    assert_eq!(advice(DtcSystem::Airbag, Severity::Medium, false), None);
    assert_eq!(advice(DtcSystem::Exhaust, Severity::High, true), None);
}

#[test]
fn misfires_say_when_to_stop_everywhere() {
    let _lang = german();
    for code in ["P0300", "P0301", "P0312", "P0314", "P0316"] {
        let info = lookup_dtc(code, "");
        let advice = driving_advice(&info, true).unwrap();
        assert!(advice.contains("bald anhalten"), "{code}: {advice}");
        assert_eq!(advice, info.advice, "{code}");
    }
    for code in ["P0299", "P0315", "P0317", "P0171", "P0420"] {
        assert_eq!(driving_advice(&lookup_dtc(code, ""), true), None, "{code}");
    }
    let brakes = driving_advice(&lookup_dtc("C0051", ""), true).unwrap();
    assert!(brakes.starts_with("Vorsichtig fahren"), "{brakes}");
}

/// Codes whose area or help came from one word of the name: a hydraulic
/// release of the ABS is no gearbox, "high voltage" of an oxygen sensor is no
/// high voltage system, a crash shut-off is no immobiliser. The last column is
/// a code with the right help, or empty where only the area is known.
#[test]
fn a_word_in_the_name_does_not_decide_the_area() {
    let _lang = english();
    for (code, brand, system, same_help) in [
        ("C0012", "", DtcSystem::Chassis, ""),
        ("C001E", "", DtcSystem::Chassis, ""),
        ("C0840", "", DtcSystem::Chassis, ""),
        ("P01F3", "", DtcSystem::Exhaust, "P01F2"),
        ("P081F", "", DtcSystem::Transmission, ""),
        ("P2583", "", DtcSystem::Chassis, "P056A"),
        ("P25C4", "", DtcSystem::Brakes, ""),
        ("P287B", "", DtcSystem::Transmission, ""),
        ("P2ADF", "", DtcSystem::AirIntake, "P2279"),
        ("P2B7F", "", DtcSystem::Turbo, ""),
        ("P2B8A", "", DtcSystem::Exhaust, "P2B89"),
        ("P2CF9", "", DtcSystem::Charging, ""),
        ("P2CFC", "", DtcSystem::Climate, "P2E80"),
        ("P2E87", "", DtcSystem::Hybrid, "P0D56"),
        ("U3002", "", DtcSystem::EngineControl, ""),
        ("U3033", "", DtcSystem::EngineControl, ""),
        ("U3036", "", DtcSystem::EngineControl, ""),
        ("U350C", "", DtcSystem::EngineControl, ""),
        ("U3510", "", DtcSystem::EngineControl, ""),
        ("U05A4", "", DtcSystem::Network, "U0401"),
        ("U3559", "", DtcSystem::Hybrid, "U3570"),
        ("P1609", "Volkswagen", DtcSystem::EngineControl, ""),
        ("P1322", "Volkswagen", DtcSystem::Ignition, "P032A"),
        ("P1337", "Chrysler", DtcSystem::Ignition, "P0301"),
        ("U1400", "Chrysler", DtcSystem::Network, "U0401"),
        ("P1400", "Toyota", DtcSystem::Egr, "P0400"),
        ("P1450", "Toyota", DtcSystem::Evap, ""),
        ("C1B56", "Nissan", DtcSystem::Chassis, ""),
        ("P1126", "Chevrolet", DtcSystem::Cooling, "P0117"),
    ] {
        let info = lookup_dtc(code, brand);
        assert_eq!(info.system, system, "{brand} {code}");
        if same_help.is_empty() {
            assert!(info.from_kind, "{brand} {code}: {:?}", info.causes);
        } else {
            let same = lookup_dtc(same_help, "");
            assert!(!same.causes.is_empty(), "{same_help}");
            assert_eq!(info.causes, same.causes, "{brand} {code}");
        }
    }
}

/// A search and replace once left control characters where the letter, the
/// cylinder or the bank belongs. All other texts are checked by i18n_rust.py.
#[test]
fn translated_codes_keep_their_numbers() {
    let guard = english();
    for info in languages().iter().filter(|i| i.complete) {
        guard.set(info.id);
        for (code, parts) in [
            ("P0131", "1"),
            ("P0137", "1 2"),
            ("P0212", "12"),
            ("P0351", "A 1"),
            ("P0352", "B 2"),
            ("P2300", "A 1"),
        ] {
            let text = lookup_dtc(code, "").text;
            assert!(!text.contains(char::is_control), "{} {code}", info.code);
            for part in parts.split(' ') {
                assert!(text.contains(part), "{} {code}: {text}", info.code);
            }
        }
    }
}

/// Whoever reads a fault wants to know what it can be, on any car. Only what
/// is no fault has no causes.
#[test]
fn every_described_code_says_what_it_can_be() {
    let _lang = german();
    for entry in dtc_lexicon() {
        let info = lookup_dtc(&entry.code, &entry.family);
        assert_eq!(
            info.causes.is_empty(),
            info.severity == Severity::Info && !info.has_details,
            "{} {}",
            entry.family,
            entry.code
        );
        assert!(!(info.from_kind && info.has_details), "{}", entry.code);
    }
}

#[test]
fn a_code_without_a_meaning_still_says_where_and_what_it_can_be() {
    let _lang = german();
    for (code, brand) in [
        ("P3101", "Audi"),
        ("B2FFF", ""),
        ("C1FFF", "Ford"),
        ("U1FFF", "Fiat"),
        ("FFFFF1", "BMW"),
        ("0x2A82", "BMW"),
    ] {
        let info = lookup_dtc(code, brand);
        assert!(!info.known, "{code}");
        assert!(info.causes.len() > 1 && !info.advice.is_empty(), "{code}");
        assert!(
            !info.text.contains("kein Klartext"),
            "{code}: {}",
            info.text
        );
    }
}

/// The failure type names the kind of fault better than the group does.
#[test]
fn the_failure_type_decides_the_causes() {
    let _lang = german();
    let open = lookup_dtc("P1FFF-13", "Audi");
    let missing = lookup_dtc("P1FFF-87", "Audi");
    assert_eq!(
        (open.code.as_str(), missing.code.as_str()),
        ("P1FFF", "P1FFF")
    );
    assert!(open.causes[0].contains("Kabel gebrochen"));
    assert!(missing.causes[0].contains("andere Steuergerät"));
}

/// The numbers an Audi A4 B7 reported on 2026-12-30.
#[test]
fn five_digit_numbers_belong_to_their_unit() {
    let _lang = german();
    let vag = |code: &str, address| lookup_fault(code, "Audi", FaultUnit::vag(address));
    let key = vag("00955", 0x46);
    assert!(key.known && key.text.contains(" 1:"), "{}", key.text);
    assert_eq!(key.system, DtcSystem::Body);
    let sensor = vag("00493-004", 0x03);
    assert_eq!(sensor.code, "00493");
    assert_eq!(sensor.system, DtcSystem::Brakes);
    assert!(sensor.known && sensor.unconfirmed);
    // The same number elsewhere is not the sensor of the brakes.
    assert!(!vag("00493", 0x08).known);
    // From 16384 on they are converted codes.
    assert_eq!(vag("16486", 0x01).code, "P0102");
    for (code, address) in [("00532", 0x17), ("01826", 0x03), ("09999", 0x56)] {
        let info = vag(code, address);
        assert!(info.causes.len() > 1, "{code}");
        assert_ne!(info.system, DtcSystem::Unknown, "{code}");
    }
    // The voltage is about the supply.
    assert!(vag("00532", 0x17).causes[0].contains("Batterie"));
}

#[test]
fn a_diesel_has_no_spark_plugs() {
    for language in [Language::German, Language::English, Language::Japanese] {
        with_language(language, || {
            let unit = FaultUnit::default();
            let petrol = lookup_dtc("P0301", "");
            let diesel = for_diesel(petrol.clone(), "P0301", "", unit);
            assert_eq!(diesel.causes.len(), petrol.causes.len() - 2);
            assert!(!diesel.checks.is_empty() && diesel.checks.len() < petrol.checks.len());
            let other = lookup_dtc("P0401", "");
            assert_eq!(
                for_diesel(other.clone(), "P0401", "", unit).causes,
                other.causes
            );
        });
    }
}

#[test]
fn the_unit_places_a_code_without_a_meaning() {
    let _lang = german();
    let in_unit = |kind| FaultUnit {
        kind,
        ..FaultUnit::default()
    };
    let airbag = lookup_fault("B1FFF", "Ford", in_unit(EcuKind::Airbag));
    assert_eq!(airbag.system, DtcSystem::Airbag);
    // Hands off, and have it looked up: nothing to do yourself.
    assert_eq!(airbag.checks.len(), 2);
    // A silent bus stays one, and a known code keeps its area.
    let lost = lookup_fault("U1FFF", "Ford", in_unit(EcuKind::Airbag));
    assert_eq!(lost.system, DtcSystem::Network);
    let known = lookup_fault("P0301", "Ford", in_unit(EcuKind::Gearbox));
    assert_eq!(known.system, DtcSystem::Ignition);
}

#[test]
fn a_code_without_a_meaning_says_what_is_known() {
    let _lang = german();
    let in_unit = |kind| FaultUnit {
        kind,
        ..FaultUnit::default()
    };
    let text = |code: &str, brand: &str, unit| lookup_fault(code, brand, unit).text;
    // The unit, the kind of failure, and that the rest is not known.
    assert_eq!(
        text("C1F12-64", "Renault", in_unit(EcuKind::Brakes)),
        "Steuergerät Bremsen und ABS meldet: Signal unplausibel - genaue Bedeutung nicht frei veröffentlicht"
    );
    // No subtype, a reserved one and one of the maker say nothing.
    for byte in ["00", "B2", "F4"] {
        assert_eq!(
            text(&format!("B1B2F-{byte}"), "Ford", in_unit(EcuKind::Doors)),
            "Steuergerät Türen meldet einen Fehler - genaue Bedeutung nicht frei veröffentlicht"
        );
    }
    // Without the unit the range and the maker are left, without brackets in brackets.
    let psa = text("C1F12-13", "Peugeot", FaultUnit::default());
    assert!(psa.contains("Lenkung: Unterbrechung (herstellerspezifisch, PSA"));
    assert_eq!(psa.matches('(').count(), 1, "{psa}");
    // The numbers of BMW and of older VWs name the unit too.
    for (code, brand, unit) in [
        ("4F8AB1", "BMW", in_unit(EcuKind::Gearbox)),
        ("01999", "VW", FaultUnit::vag(0x02)),
    ] {
        let info = lookup_fault(code, brand, unit);
        assert!(!info.known);
        assert!(
            info.text.starts_with("Steuergerät Getriebe meldet"),
            "{}",
            info.text
        );
        assert!(info.text.contains("nicht frei veröffentlicht"));
    }
    // A code with a meaning keeps its text.
    assert_eq!(
        text("P0301-00", "Ford", in_unit(EcuKind::Engine)),
        lookup_dtc("P0301", "Ford").text
    );
}

#[test]
fn a_makers_number_does_not_pretend_to_know_its_area() {
    let _lang = german();
    // Ford has no published P1F code, so nobody knows that this is the hybrid drive.
    let ford = lookup_dtc("P1F2A", "Ford");
    assert!(!ford.known);
    assert_eq!(ford.severity, Severity::Medium);
    assert_ne!(ford.system, DtcSystem::Hybrid);
    assert!(!ford.text.contains("Elektroantrieb:"));
    // In P17 every maker we know numbers its gearbox.
    let gearbox = lookup_dtc("P17FE", "Renault");
    assert_eq!(gearbox.system, DtcSystem::Transmission);
    assert!(
        gearbox.text.starts_with("Vermutlich Getriebe"),
        "{}",
        gearbox.text
    );
}

#[test]
fn checks_of_an_unknown_code_need_no_known_part() {
    let _lang = german();
    for code in ["P1F2A", "P1F2A-13", "B1B2F-62", "C1F12-1C", "U1F0A-87"] {
        let info = lookup_dtc(code, "Ford");
        assert!(!info.known, "{code}");
        assert!(info.checks.len() > 1, "{code}");
        assert!(
            info.checks.last().unwrap().contains("nachschlagen"),
            "{code}"
        );
        assert!(
            !info.checks.iter().any(|c| c.contains("am Bauteil")),
            "{code}"
        );
    }
    // A known code needs no look-up.
    let known = lookup_dtc("P0301", "Ford");
    assert!(!known.checks.iter().any(|c| c.contains("nachschlagen")));
}
