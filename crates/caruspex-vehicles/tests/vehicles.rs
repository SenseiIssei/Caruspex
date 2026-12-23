//! Tests for the VIN decoder and the vehicle catalog (port of tests/test_vehicles.cpp).
//!
//! The active language is process wide, so every test takes the lock and
//! starts in German, like the C++ tests do.

use caruspex_i18n::{Language, set_language};
use caruspex_vehicles::catalog::{
    self, BodyType, Connector, ObdSupport, PT_DIESEL, PT_ELECTRIC, PT_PETROL, SocketLocation,
    VehicleGeneration, body_name, connector_name, location_text, location_text_for,
    powertrain_text, search_catalog, support_name,
};
use caruspex_vehicles::vehicles::BusKind;
use caruspex_vehicles::vin::{
    VinModelCodeRule, decode_vin, find_wmi, vin_base_year, vin_check_digit, vin_country,
    vin_region, wmi_table,
};
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard};

static LANGUAGE_LOCK: Mutex<()> = Mutex::new(());

fn lock() -> MutexGuard<'static, ()> {
    let guard = LANGUAGE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_language(Language::German);
    guard
}

/// Writes the correct check digit into position 9, for building North
/// American test VINs.
fn with_check_digit(vin: &str) -> String {
    let mut bytes = vin.as_bytes().to_vec();
    bytes[8] = b'0';
    let digit = vin_check_digit(std::str::from_utf8(&bytes).unwrap());
    bytes[8] = digit as u8;
    String::from_utf8(bytes).unwrap()
}

fn has_long_dash(text: &str) -> bool {
    text.contains('\u{2014}')
}

#[test]
fn the_classic_vin_passes_the_check_digit() {
    let _g = lock();
    assert_eq!(vin_check_digit("1M8GDM9AXKP042788"), 'X');

    let v = decode_vin("1M8GDM9AXKP042788", 2026);
    assert!(v.valid);
    assert!(v.problems.is_empty());
    assert_eq!(v.wmi, "1M8");
    assert_eq!(v.manufacturer, "Motor Coach Industries");
    assert!(v.north_america);
    assert!(v.check_digit_applies);
    assert!(v.check_digit_ok);
    assert_eq!(v.expected_check_digit, 'X');
    // Digit at position 7: first cycle, K = 1989.
    assert_eq!(v.model_year, 1989);
    assert_eq!(v.model_years.len(), 1);
    assert!(v.model_year_certain);
    assert_eq!(v.plant, 'P');
    assert_eq!(v.serial, "042788");
}

#[test]
fn a_wrong_check_digit_is_reported() {
    let _g = lock();
    let v = decode_vin("1M8GDM9A1KP042788", 2026);
    assert!(v.check_digit_applies);
    assert!(!v.check_digit_ok);
    assert!(!v.problems.is_empty());
}

#[test]
fn input_is_normalised_and_checked() {
    let _g = lock();
    let spaced = decode_vin(" wvw zzz-1jz2w123456 ", 2026);
    assert_eq!(spaced.vin, "WVWZZZ1JZ2W123456");
    assert!(spaced.valid);

    let ioq = decode_vin("WVWZZZ1JZ2W12345O", 2026);
    assert!(!ioq.valid);
    assert!(!ioq.problems.is_empty());

    let short_vin = decode_vin("WVWZZZ1JZ2W", 2026);
    assert!(!short_vin.valid);
    assert!(!short_vin.problems.is_empty());
    // The maker is still known from the first three characters.
    assert_eq!(short_vin.brand, "Volkswagen");

    assert!(!decode_vin("", 2026).valid);
}

#[test]
fn north_american_model_years_follow_position_7() {
    let _g = lock();
    // Letter at position 7: second cycle, A = 2010.
    let second = decode_vin(&with_check_digit("1G1ZB5ST0AF000001"), 2026);
    assert!(second.check_digit_ok);
    assert_eq!(second.model_year, 2010);
    assert!(second.model_year_certain);
    assert_eq!(second.brand, "Chevrolet");

    // Digit at position 7: first cycle, A = 1980.
    let first = decode_vin(&with_check_digit("1G1ZB5200AF000001"), 2026);
    assert_eq!(first.model_year, 1980);

    // Y is 2000 in the first cycle and 2030 in the second.
    assert_eq!(vin_base_year('Y'), 2000);
    assert_eq!(vin_base_year('1'), 2001);
    assert_eq!(vin_base_year('9'), 2009);
    assert_eq!(vin_base_year('0'), 0);
    assert_eq!(vin_base_year('U'), 0);
}

#[test]
fn european_model_years_keep_the_alternative() {
    let _g = lock();
    // Golf IV: 2 is 2002, 2032 would be in the future.
    let golf4 = decode_vin("WVWZZZ1JZ2W123456", 2026);
    assert_eq!(golf4.model_years, vec![2002]);
    assert!(golf4.model_year_certain);
    assert!(!golf4.check_digit_applies);
    assert_eq!(golf4.country, "Deutschland");

    // M is 1991 or 2021, the newer one first.
    let golf8 = decode_vin("WVWZZZCDZMW123456", 2026);
    assert_eq!(golf8.model_years, vec![2021, 1991]);
    assert!(!golf8.model_year_certain);

    // Position 10 = 0 carries no year.
    let no_year = decode_vin("WBAAA11000C123456", 2026);
    assert!(no_year.model_years.is_empty());
    assert_eq!(no_year.model_year, 0);
}

/// Year and certainty of each number; 0 where the VIN holds no year.
#[test]
fn a_year_is_read_where_the_maker_writes_it() {
    let _g = lock();
    for (vin, year, certain) in [
        // Renault and Dacia: 5 at position 10 is not 2005. In the Finnish
        // register it is the year of 147 of 52,735 cars built from 2005 on.
        ("UU1DJF00550123456", 0, false),
        ("VF1RFA00550123456", 0, false),
        ("VYSP01005S1234567", 0, false),
        // Ford of Europe: position 11, F = 2015; position 10 is the plant's.
        ("WF0EXXGCBEFY12345", 2015, false),
        // Peugeot: a digit there belongs to the model, a letter is the year.
        ("VF38BRHRJ81234567", 0, false),
        ("VF3LBBHZHGS123456", 2016, false),
        // Mercedes for Europe: 1 and 2 at position 10 are the steering side,
        // also where the check digit happens to match.
        ("WDD2040021A100005", 0, false),
        ("WDD2050142A100006", 0, false),
        ("W1N2477471J000001", 0, false),
        ("W1KAF4GB3PR000001", 2023, true),
        ("W1KAF4GB3WR000001", 0, false),
        // Opel: an Astra F of 1996, a Corsa from Spain, cars of today.
        ("W0L000051T5123456", 1996, true),
        ("VSX000078S4123456", 1995, true),
        ("W0L0AHL48A2123456", 2010, false),
        ("VXKUPHNKSN4123456", 2022, true),
        ("VXEYCBMFC12123456", 0, false),
        ("TMAH281AANJ123456", 2022, true),
        ("U5YPH81ACLL123456", 2020, true),
        ("WBA8E51000K123456", 0, false),
        ("WMWXM5107E3123456", 2014, true),
    ] {
        let v = decode_vin(vin, 2026);
        assert_eq!(
            (v.model_year, v.model_year_certain),
            (year, certain),
            "{vin}"
        );
    }
    // No year from a check digit that matches by chance, with any serial number.
    for serial in 100_000..100_200 {
        for start in ["WDD20400X1A", "W1N24774X1J", "UU1DJF00X5V"] {
            let vin = with_check_digit(&format!("{start}{serial}"));
            let v = decode_vin(&vin, 2026);
            assert!(v.check_digit_ok && v.model_years.is_empty(), "{vin}");
        }
    }
}

#[test]
fn wmi_lookups_cover_old_and_new_makers() {
    let _g = lock();
    let brand_of = |wmi: &str| find_wmi(wmi).map(|e| e.brands).unwrap_or("");
    assert_eq!(brand_of("WAU"), "Audi");
    assert_eq!(brand_of("TMB"), "Škoda");
    assert_eq!(brand_of("WBA"), "BMW");
    assert_eq!(brand_of("YS3"), "Saab");
    assert_eq!(brand_of("SAR"), "Rover|MG");
    assert_eq!(brand_of("1G2"), "Pontiac");
    assert_eq!(brand_of("1G3"), "Oldsmobile");
    assert_eq!(brand_of("1G8"), "Saturn");
    assert_eq!(brand_of("1ME"), "Mercury");
    assert_eq!(brand_of("1P3"), "Plymouth");
    assert_eq!(brand_of("5GR"), "Hummer");
    assert_eq!(brand_of("ZLA"), "Lancia");
    assert_eq!(brand_of("XTA"), "Lada");
    assert_eq!(brand_of("KLA"), "Daewoo");
    assert_eq!(brand_of("5YJ"), "Tesla");
    assert_eq!(brand_of("XP7"), "Tesla");
    assert_eq!(brand_of("LPS"), "Polestar");
    assert_eq!(brand_of("LGX"), "BYD");
    assert_eq!(brand_of("HJN"), "NIO");
    assert_eq!(brand_of("KMT"), "Genesis");
    assert_eq!(brand_of("7PD"), "Rivian");
    assert_eq!(brand_of("50E"), "Lucid");
    assert_eq!(brand_of("RLL"), "VinFast");
    assert_eq!(brand_of("LSJ"), "MG");
    assert_eq!(brand_of("VSS"), "SEAT|Cupra");
    // Two character entries catch the rest of a range.
    assert_eq!(brand_of("JTD"), "Toyota");
    assert_eq!(brand_of("JTH"), "Lexus");
    assert_eq!(brand_of("JN1"), "Nissan");
    assert!(find_wmi("QQQ").is_none());

    assert!(wmi_table().len() > 250);
}

#[test]
fn countries_come_from_the_first_two_characters() {
    let _g = lock();
    set_language(Language::English);
    assert_eq!(vin_country("WVW"), "Germany");
    assert_eq!(vin_country("VF1"), "France");
    assert_eq!(vin_country("ZFA"), "Italy");
    assert_eq!(vin_country("SAJ"), "United Kingdom");
    assert_eq!(vin_country("JTD"), "Japan");
    assert_eq!(vin_country("KMH"), "South Korea");
    assert_eq!(vin_country("LSJ"), "China");
    assert_eq!(vin_country("TMB"), "Czech Republic");
    assert_eq!(vin_country("YV1"), "Sweden");
    assert_eq!(vin_country("3VW"), "Mexico");
    assert_eq!(vin_country("9BW"), "Brazil");
    assert_eq!(vin_region("1G1"), "North America");
    assert_eq!(vin_region("7SA"), "North America");
    assert_eq!(vin_region("7AT"), "Oceania");
    assert_eq!(vin_region("WVW"), "Europe");
    // A plant country that differs from the code range.
    assert_eq!(decode_vin("XP7YGCEK0PB000001", 2026).country, "Germany");
    set_language(Language::German);
    assert_eq!(vin_country("WVW"), "Deutschland");
}

#[test]
fn vag_model_codes_find_the_generation() {
    let _g = lock();
    let a2 = decode_vin("WAUZZZ8ZZ1N012345", 2026);
    assert_eq!(a2.brand, "Audi");
    assert_eq!(a2.model_code, "8Z");
    assert_eq!(a2.model_code_rule, VinModelCodeRule::Vag78);
    let m = catalog::match_vin(&a2);
    assert_eq!(m.generation.unwrap().model, "A2");
    assert_eq!(m.year, 2001);
    assert!(m.confidence >= 85);

    let golf4 = catalog::match_vin(&decode_vin("WVWZZZ1JZ2W123456", 2026));
    let g = golf4.generation.unwrap();
    assert_eq!(g.model, "Golf");
    assert_eq!(g.generation, "IV");
    // The Bora shares the code 1J.
    assert!(!golf4.alternatives.is_empty());

    let golf5 = catalog::match_vin(&decode_vin("WVWZZZ1KZ6W123456", 2026));
    assert_eq!(golf5.generation.unwrap().generation, "V");

    // T = 2026 or 1996. The code 1H only fits 1996, so that year wins.
    let golf3 = catalog::match_vin(&decode_vin("WVWZZZ1HZTW123456", 2026));
    assert_eq!(golf3.generation.unwrap().generation, "III");
    assert_eq!(golf3.year, 1996);

    let golf8 = catalog::match_vin(&decode_vin("WVWZZZCDZMW123456", 2026));
    assert_eq!(golf8.generation.unwrap().generation, "VIII");
    assert_eq!(golf8.year, 2021);

    let octavia = catalog::match_vin(&decode_vin("TMBZZZ1ZZ8B123456", 2026));
    let o = octavia.generation.unwrap();
    assert_eq!(o.model, "Octavia");
    assert_eq!(o.generation, "II");
}

#[test]
fn mercedes_model_series_come_from_positions_4_to_6() {
    let _g = lock();
    let w203 = decode_vin("WDB2030461A123456", 2026);
    assert_eq!(w203.model_code, "203");
    assert_eq!(w203.model_code_rule, VinModelCodeRule::Mercedes456);
    // European Mercedes VINs carry no model year.
    assert!(w203.model_years.is_empty());
    // The CLC kept the series 203 and the VIN has no year to part them: both
    // are offered, the C-Class first, and the start page asks.
    let m = catalog::match_vin(&w203);
    assert_eq!(m.generation.unwrap().generation, "W203");
    assert_eq!(m.alternatives.len(), 1);
    assert_eq!(m.alternatives[0].model, "CLC");
    assert_eq!(m.confidence, 55);
    // A series of one model is certain enough without asking.
    let w211 = catalog::match_vin(&decode_vin("WDB2110061A123456", 2026));
    assert_eq!(w211.generation.unwrap().generation, "W211");
    assert!(w211.alternatives.is_empty());
    assert!(w211.confidence >= 70);

    let w204 = catalog::match_vin(&decode_vin("WDD2040081A123456", 2026));
    assert_eq!(w204.generation.unwrap().generation, "W204");

    // Coupes, convertibles and the Arocs have a series of their own.
    for (vin, model, generation) in [
        ("WDD2073021F000001", "E-Klasse", "W212"),
        ("WDD2383141F000001", "E-Klasse", "W213"),
        ("WDC2923231A000001", "M-Klasse", "W166"),
        // Its check digit matches by chance. Position 10 is still the side
        // of the steering wheel, not the year 2001 of the first M-Class.
        ("WDC2923241A000001", "M-Klasse", "W166"),
        ("W1K2363141F000001", "CLE", "C236"),
        ("WDD2173821A000001", "S-Klasse", "W222"),
        ("W1N5403421F000001", "GLC Electric", "I"),
        ("W1K1783461N000001", "CLA", "C178"),
        ("WDB9642301L000001", "Arocs", "Arocs"),
    ] {
        let g = catalog::match_vin(&decode_vin(vin, 2026))
            .generation
            .unwrap();
        assert_eq!((g.model, g.generation), (model, generation), "{vin}");
    }
    // Both generations of the Actros share 963.
    let actros = catalog::match_vin(&decode_vin("W1T9634031C000001", 2026));
    assert_eq!(actros.generation.unwrap().model, "Actros");
}

#[test]
fn tesla_writes_the_model_into_position_4() {
    let _g = lock();
    let v = decode_vin(&with_check_digit("5YJ3E1EA0LF000001"), 2026);
    assert!(v.check_digit_ok);
    assert_eq!(v.model_code, "3");
    assert_eq!(v.model_year, 2020);
    let m = catalog::match_vin(&v);
    assert_eq!(m.generation.unwrap().model, "Model 3");
}

#[test]
fn without_a_model_code_the_brand_is_still_known() {
    let _g = lock();
    let m = catalog::match_vin(&decode_vin("VF7AAAAAAAA000001", 2026));
    assert!(m.confidence <= 30);
    assert!(!m.reason.is_empty());

    let unknown = catalog::match_vin(&decode_vin("QQQ", 2026));
    assert!(unknown.generation.is_none());
    assert_eq!(unknown.confidence, 0);
}

#[test]
fn the_catalog_is_large_and_consistent() {
    let _g = lock();
    assert!(catalog::size() >= 1000);
    for g in catalog::all() {
        let name = catalog::display_name(g);
        assert!(!g.brand.is_empty(), "{name}");
        assert!(!g.model.is_empty(), "{name}");
        assert!(g.year_from >= 1930, "{name}");
        assert!(g.year_to == 0 || g.year_to >= g.year_from, "{name}");
        assert!(catalog::brand_info(g.brand).is_some(), "{name}");
        assert!(!has_long_dash(g.note.de), "{name}");
        assert!(!has_long_dash(g.note.en), "{name}");
        // An OBD-II socket (or a motorcycle plug with its adapter cable) at
        // some point means there is a protocol order; trucks speak J1939.
        let obd = g.body != BodyType::Truck
            && [Connector::Obd2, Connector::Moto]
                .iter()
                .any(|c| g.connector == *c || g.late_connector == *c);
        assert_eq!(obd, !g.protocol_order.is_empty(), "{name}");
    }

    let brands = catalog::brands();
    assert!(brands.len() >= 80);
    for b in [
        "Volkswagen",
        "Saab",
        "Pontiac",
        "Tesla",
        "BYD",
        "Lada",
        "Polestar",
        "Genesis",
        "Cupra",
        "VinFast",
        "Rover",
        "Hummer",
    ] {
        assert!(brands.iter().any(|x| x == b), "{b}");
    }
    let audi = catalog::models("Audi");
    assert!(audi.iter().any(|x| x == "A2"));

    let golfs = catalog::generations("Volkswagen", "Golf");
    assert!(golfs.len() >= 8);
    assert_eq!(golfs[0].generation, "I");
}

#[test]
fn generations_are_found_by_year() {
    let _g = lock();
    let gen_of = |b: &str, m: &str, y: i32| catalog::find_generation(b, m, y).unwrap().generation;
    assert_eq!(gen_of("Volkswagen", "Golf", 2002), "IV");
    assert_eq!(gen_of("BMW", "3er", 2001), "E46");
    assert_eq!(gen_of("Mercedes-Benz", "C-Klasse", 2005), "W203");
    // Case and accents do not matter; in change-over years the newer one wins.
    assert_eq!(gen_of("skoda", "octavia", 2008), "II");
    // Without a year: the newest.
    assert_eq!(gen_of("Volkswagen", "Golf", 0), "VIII");
    assert!(catalog::find_generation("Volkswagen", "Gibtsnicht", 2002).is_none());
}

#[test]
fn the_search_is_tolerant() {
    let _g = lock();
    let first = |q: &str| {
        search_catalog(q, 5)
            .first()
            .map(|g| catalog::display_name(g))
            .unwrap_or_default()
    };
    set_language(Language::English);
    assert_eq!(first("golf 4"), "Volkswagen Golf IV (1997 to 2006)");
    assert_eq!(first("Golf IV"), "Volkswagen Golf IV (1997 to 2006)");
    assert_eq!(first("golf4"), "Volkswagen Golf IV (1997 to 2006)");
    assert_eq!(first("a2"), "Audi A2 8Z (2000 to 2005)");
    assert_eq!(first("e46"), "BMW 3er E46 (1998 to 2006)");
    assert_eq!(first("w203"), "Mercedes-Benz C-Klasse W203 (2000 to 2007)");
    assert_eq!(first("octavia 2008"), "Škoda Octavia II (2004 to 2013)");
    assert_eq!(first("model 3"), "Tesla Model 3 I (2017 to 2023)");
    assert!(first("peugeot 2008").starts_with("Peugeot 2008"));
    assert_eq!(first("citroen c3 2010"), "Citroën C3 II (2009 to 2016)");
    assert_eq!(first("mx5 nb"), "Mazda MX-5 NB (1998 to 2005)");
    assert!(search_catalog("xyzzy", 20).is_empty());
    assert!(search_catalog("", 20).is_empty());
    set_language(Language::German);
    assert_eq!(first("golf 4"), "Volkswagen Golf IV (1997 bis 2006)");
}

// Common cars under the names their owners and the registers use
// (data/popularity.csv counts them, tools/coverage.py --selftest checks the counting).
#[test]
fn common_cars_are_found_under_their_usual_names() {
    let _g = lock();
    set_language(Language::English);
    for (query, want) in [
        ("iveco daily 2018", "Iveco Daily VI (2014 to 2019)"),
        ("iveco daily 2023", "Iveco Daily VII (since 2019)"),
        ("man tge", "MAN TGE I (since 2017)"),
        (
            "ford tourneo custom 2018",
            "Ford Transit Custom I (2012 to 2023)",
        ),
        ("ford tourneo 2008", "Ford Transit Mk7 (2006 to 2014)"),
        ("hyundai i800", "Hyundai H-1 TQ (2007 to 2021)"),
        ("isuzu grafter", "Isuzu Grafter N35 (since 2009)"),
        ("fuso canter 2020", "Mitsubishi Canter III (since 2012)"),
        ("mercedes clc", "Mercedes-Benz CLC CL203 (2008 to 2011)"),
        ("suzuki sx4 2010", "Suzuki SX4 EY (2006 to 2014)"),
        ("suzuki sx4 2018", "Suzuki SX4 S-Cross JY (2013 to 2021)"),
        ("subaru justy 2009", "Subaru Justy IV (2007 to 2011)"),
        ("fiat ducato 1992", "Fiat Ducato I (1982 to 1994)"),
        ("audi a6 allroad 2015", "Audi A6 C7 (2011 to 2018)"),
        ("kia ceed 2010", "Kia Cee'd ED (2006 to 2012)"),
        ("toyota aygo 2018", "Toyota Aygo AB40 (2014 to 2022)"),
        ("toyota aygo x", "Toyota Aygo X AB70 (since 2022)"),
        ("citroen c5 2010", "Citroën C5 II (2008 to 2017)"),
        ("porsche 718 cayman", "Porsche 718 Cayman 982c (since 2016)"),
        (
            "mitsubishi eclipse cross 2020",
            "Mitsubishi Eclipse Cross GK (since 2017)",
        ),
        ("hyundai ioniq 2019", "Hyundai Ioniq AE (2016 to 2022)"),
        ("opel zafira 2010", "Opel Zafira B (2005 to 2014)"),
    ] {
        let found = search_catalog(query, 5);
        let first = found.first().map(|g| catalog::display_name(g));
        assert_eq!(first.as_deref(), Some(want), "{query}");
    }
    set_language(Language::German);
}

#[test]
fn diagnosis_is_described_honestly() {
    let _g = lock();
    let find = |b: &str, m: &str, y: i32| -> &'static VehicleGeneration {
        catalog::find_generation(b, m, y).unwrap()
    };

    let golf2 = find("Volkswagen", "Golf", 1985);
    assert_eq!(catalog::support_for(golf2, 1985, 0), ObdSupport::None);
    assert_eq!(catalog::support_for(golf2, 1991, 0), ObdSupport::Kkl);
    assert!(catalog::protocol_order_for(golf2, 1985).is_empty());
    // "Not known" and "nothing to read out" are told apart.
    let ended = |year_to| {
        let car = VehicleGeneration { year_to, ..*golf2 };
        catalog::diagnosis_text(&car, 1970)
    };
    assert!(ended(1991).contains("bekannt"));
    assert!(!ended(1976).contains("bekannt"));

    let golf3 = find("Volkswagen", "Golf", 1993);
    assert_eq!(catalog::connector_for(golf3, 1993), Connector::Vag2x2);
    assert_eq!(catalog::connector_for(golf3, 1997), Connector::Obd2);
    assert_eq!(catalog::support_for(golf3, 1993, 0), ObdSupport::Kkl);

    let golf4 = find("Volkswagen", "Golf", 1999);
    assert_eq!(catalog::support_for(golf4, 1999, 0), ObdSupport::Partial);
    assert!(catalog::kkl_possible(golf4, 1999));
    assert_eq!(catalog::support_for(golf4, 2003, 0), ObdSupport::Full);
    assert_eq!(
        catalog::support_for(golf4, 2002, PT_DIESEL),
        ObdSupport::Partial
    );
    assert_eq!(golf4.location, SocketLocation::CentreConsole);

    let a2 = find("Audi", "A2", 2002);
    assert_eq!(catalog::support_for(a2, 2002, 0), ObdSupport::Full);
    assert_eq!(catalog::protocol_order_for(a2, 2002), "5436789");
    assert_eq!(a2.bus, BusKind::KLine);
    assert!(!catalog::diagnosis_text(a2, 2002).is_empty());

    let e36 = find("BMW", "3er", 1995);
    assert_eq!(catalog::support_for(e36, 1995, 0), ObdSupport::Manufacturer);
    assert_eq!(e36.location, SocketLocation::EngineBay);

    // E series on the K-line: the BMW page; the E90 only until D-CAN came.
    assert!(catalog::bmw_kline_possible(e36, 1995));
    let e46 = find("BMW", "3er", 2003);
    assert!(catalog::bmw_kline_possible(e46, 2003));
    assert!(catalog::diagnosis_text(e46, 2003).contains("K+DCAN"));
    let e90 = find("BMW", "3er", 2006);
    assert_eq!(e90.generation, "E90");
    assert!(catalog::bmw_kline_possible(e90, 2006));
    assert!(!catalog::bmw_kline_possible(e90, 2010));
    let f30 = find("BMW", "3er", 2015);
    assert!(!catalog::bmw_kline_possible(f30, 2015));
    assert!(!catalog::bmw_kline_possible(golf4, 1999));

    let f150 = find("Ford", "F-150", 1998);
    assert!(f150.us_market);
    assert_eq!(f150.bus, BusKind::Pwm);
    assert_eq!(catalog::support_for(f150, 1998, 0), ObdSupport::Full);

    let leaf = find("Nissan", "Leaf", 2015);
    assert_eq!(catalog::support_for(leaf, 2015, 0), ObdSupport::Partial);

    let model3 = find("Tesla", "Model 3", 2022);
    assert_eq!(
        catalog::support_for(model3, 2022, 0),
        ObdSupport::Manufacturer
    );
    assert_eq!(model3.location, SocketLocation::RearConsole);
    assert_eq!(
        catalog::location_for(model3, 2022),
        SocketLocation::RearConsole
    );
    assert_eq!(
        catalog::location_for(golf4, 2003),
        SocketLocation::CentreConsole
    );
}

#[test]
fn the_sketch_spot_follows_the_record_and_the_round_plugs() {
    for g in catalog::all() {
        let year = g.year_from;
        let spot = catalog::location_for(g, year);
        if g.location != SocketLocation::Unknown {
            assert_eq!(spot, g.location, "{} {}", g.brand, g.model);
        } else if matches!(
            catalog::connector_for(g, year),
            Connector::Bmw20 | Connector::Mb38
        ) {
            assert_eq!(spot, SocketLocation::EngineBay, "{} {}", g.brand, g.model);
        } else {
            assert_eq!(spot, SocketLocation::Unknown, "{} {}", g.brand, g.model);
        }
    }
}

#[test]
fn enum_texts_exist_in_both_languages() {
    let _g = lock();
    for lang in [Language::German, Language::English] {
        set_language(lang);
        for b in BodyType::ALL {
            assert!(!body_name(b).is_empty());
        }
        for c in Connector::ALL {
            assert!(!connector_name(c).is_empty());
            assert!(!has_long_dash(connector_name(c)));
        }
        for s in SocketLocation::ALL {
            assert!(!location_text(s).is_empty());
            assert!(!has_long_dash(location_text(s)));
        }
        for s in ObdSupport::ALL {
            assert!(!support_name(s).is_empty());
        }
    }
    set_language(Language::German);
    assert_eq!(powertrain_text(PT_PETROL | PT_DIESEL), "Benzin, Diesel");
    assert_eq!(body_name(BodyType::Estate), "Kombi");
    set_language(Language::English);
    assert_eq!(powertrain_text(PT_ELECTRIC), "Electric");
    set_language(Language::German);

    // Every diagnosis text of the catalog is free of long dashes.
    for g in catalog::all() {
        assert!(!has_long_dash(&catalog::diagnosis_text(g, 0)));
        assert!(!location_text_for(g, 0).is_empty());
    }
}

#[test]
fn new_brands_are_recognised_from_the_vin_and_found_in_the_catalog() {
    let _g = lock();
    // WMI after the Wikibooks list; the rest of each VIN is made up.
    let cases = [
        ("HXMAA1234R0000001", "Xiaomi"),
        ("L1NSPGHB5PA000001", "Xpeng"),
        ("LJ1EEAUU6P0000001", "NIO"),
        ("LW433B1A0P0000001", "Li Auto"),
        ("LFZ63AL55RD000001", "Leapmotor"),
        ("LM8F7G1A5PA000001", "Aito"),
        ("SC6GM1CA5PE000001", "INEOS"),
        ("YSMYKEAE5PB000001", "Polestar"),
        ("LSH14J7C5PA000001", "Maxus"),
        ("LFPH4ACP5P1000001", "Hongqi"),
    ];
    for (vin, brand) in cases {
        let v = decode_vin(vin, 2026);
        assert_eq!(v.brand, brand, "{vin}");
        assert!(!catalog::models(brand).is_empty(), "{vin}");
    }
    // A code shared by several brands of one group lists all of them.
    for (vin, brands) in [
        ("LVVDB21B5PD000001", &["Jaecoo"][..]),
        ("LDP95H961PE000001", &["Voyah", "Dongfeng"]),
        ("LS6A3E0A5PB000001", &["Avatr", "Deepal"]),
    ] {
        let v = decode_vin(vin, 2026);
        for brand in brands {
            assert!(v.brand_candidates.iter().any(|b| b == brand), "{vin}");
            assert!(!catalog::models(brand).is_empty(), "{vin}");
        }
    }
}

// Every code of the second round (2026-12-22), one row each: vPIC DecodeWMI,
// the last seven from the Wikibooks list.
#[test]
#[rustfmt::skip]
fn the_codes_of_the_second_round_name_their_brand() {
    let _g = lock();
    let codes = [
        ("WV3", "Volkswagen"),
        ("WB5", "BMW"),
        ("5UM", "BMW"),
        ("WMZ", "Mini"),
        ("W1X", "Mercedes-Benz"),
        ("W1Y", "Mercedes-Benz"),
        ("W1Z", "Mercedes-Benz"),
        ("WD3", "Mercedes-Benz"),
        ("WDA", "Mercedes-Benz"),
        ("WDZ", "Mercedes-Benz"),
        ("8BN", "Mercedes-Benz"),
        ("WD4", "Mercedes-Benz|Freightliner"),
        ("WDP", "Freightliner"),
        ("WDR", "Freightliner"),
        ("WDY", "Freightliner"),
        ("WD0", "Dodge"),
        ("WD8", "Dodge"),
        ("WDX", "Dodge"),
        ("WD2", "Dodge|Freightliner"),
        ("WD5", "Dodge|Freightliner"),
        ("W04", "Buick"),
        ("W06", "Cadillac|Opel"),
        ("W08", "Saturn|Opel"),
        ("ZN6", "Maserati"),
        ("ZFB", "Fiat|Ram"),
        ("7JD", "Volvo"),
        ("7SY", "Polestar"),
        ("5S3", "Saab"),
        ("JT6", "Lexus"),
        ("JT8", "Lexus"),
        ("JH1", "Honda"),
        ("JC1", "Fiat|Mazda"),
        ("JB3", "Dodge"),
        ("JF3", "Subaru"),
        ("JF4", "Saab"),
        ("1HF", "Honda"),
        ("LPR", "Yamaha"),
        ("MH3", "Yamaha"),
        ("RKR", "Yamaha"),
        ("ML5", "Kawasaki"),
        ("ML0", "Ducati"),
        ("JAL", "Isuzu|Chevrolet"),
        ("KL5", "Suzuki"),
        ("LRB", "Buick|Cadillac"),
        ("ML3", "Mitsubishi"),
        ("1GA", "Chevrolet"),
        ("1GG", "Isuzu"),
        ("1GH", "Oldsmobile|Holden"),
        ("1GJ", "GMC"),
        ("1G5", "GMC|Pontiac"),
        ("1G7", "Pontiac"),
        ("4KB", "Chevrolet"),
        ("4KL", "Isuzu"),
        ("54D", "Isuzu|Chevrolet|GMC"),
        ("1HA", "Chevrolet|International"),
        ("2GA", "Chevrolet"),
        ("2GB", "Chevrolet"),
        ("2GC", "Chevrolet"),
        ("2GD", "GMC"),
        ("2GE", "Cadillac"),
        ("2GH", "GMC"),
        ("2GJ", "GMC"),
        ("2GT", "GMC"),
        ("2G0", "GMC"),
        ("2G3", "Oldsmobile"),
        ("2G5", "Chevrolet"),
        ("2G6", "Cadillac"),
        ("2G7", "Pontiac"),
        ("2G8", "Chevrolet"),
        ("2C1", "Chevrolet"),
        ("2CK", "Pontiac|GMC"),
        ("2CT", "GMC"),
        ("3GB", "Chevrolet"),
        ("3GC", "Chevrolet"),
        ("3GD", "GMC|Saab"),
        ("3GG", "Cadillac"),
        ("3GK", "GMC"),
        ("3GM", "Chevrolet"),
        ("3GP", "Honda"),
        ("3GT", "GMC"),
        ("3GY", "Cadillac"),
        ("3G3", "Oldsmobile"),
        ("3G4", "Buick"),
        ("3G5", "Buick"),
        ("1Y1", "Chevrolet"),
        ("6G3", "Chevrolet"),
        ("KL2", "Pontiac"),
        ("1F6", "Ford"),
        ("3AL", "Freightliner"),
        ("4UZ", "Freightliner"),
        ("3FN", "Ford"),
        ("3FR", "Ford"),
        ("2LN", "Lincoln"),
        ("3LN", "Lincoln"),
        ("1ZW", "Mercury"),
        ("2MH", "Mercury"),
        ("2MR", "Mercury"),
        ("3ME", "Mercury"),
        ("1C6", "Ram|Dodge|Jeep"),
        ("1A4", "Chrysler"),
        ("1A8", "Chrysler"),
        ("4C3", "Chrysler"),
        ("1B6", "Dodge"),
        ("1B8", "Dodge"),
        ("4B3", "Dodge"),
        ("1D8", "Dodge"),
        ("2J4", "Jeep"),
        ("2B5", "Dodge"),
        ("2B6", "Dodge"),
        ("2B7", "Dodge"),
        ("2B8", "Dodge"),
        ("2D7", "Dodge"),
        ("2D4", "Dodge"),
        ("2D8", "Dodge"),
        ("2V4", "Volkswagen"),
        ("2V8", "Volkswagen"),
        ("2C4", "Chrysler|Dodge|Volkswagen"),
        ("2A8", "Chrysler"),
        ("2C8", "Chrysler"),
        ("3A4", "Chrysler"),
        ("3A8", "Chrysler"),
        ("3C8", "Chrysler"),
        ("3C6", "Ram|Dodge"),
        ("3C7", "Ram|Dodge"),
        ("3B6", "Dodge"),
        ("3B7", "Dodge"),
        ("3D3", "Dodge"),
        ("3D4", "Dodge"),
        ("3D6", "Dodge|Ram"),
        ("2HJ", "Honda"),
        ("2HH", "Acura"),
        ("2HU", "Acura"),
        ("3CZ", "Honda"),
        ("3DH", "Honda"),
        ("3HD", "Honda|Acura"),
        ("5FP", "Honda"),
        ("5J7", "Honda"),
        ("5KB", "Honda"),
        ("4S6", "Honda"),
        ("19V", "Acura"),
        ("5FR", "Acura"),
        ("5FS", "Acura"),
        ("5KC", "Acura"),
        ("4W5", "Acura"),
        ("4TA", "Toyota"),
        ("5TE", "Toyota"),
        ("7SV", "Toyota"),
        ("3TY", "Toyota"),
        ("3MY", "Toyota|Scion"),
        ("5BZ", "Nissan"),
        ("4N2", "Nissan"),
        ("5N3", "Infiniti"),
        ("3N6", "Nissan|Chevrolet"),
        ("3N8", "Nissan"),
        ("1Z7", "Mitsubishi"),
        ("4S2", "Isuzu"),
        ("4NU", "Isuzu"),
        ("5Z6", "Suzuki"),
        ("5NT", "Hyundai"),
        ("7YA", "Hyundai|Kia"),
        ("3KM", "Hyundai|Kia"),
        ("7FC", "Rivian"),
        ("7UU", "Lucid"),
        ("2S2", "Suzuki"),
        ("JG1", "Chevrolet"),
        ("JG7", "Suzuki"),
        ("JGC", "Suzuki"),
        ("JS4", "Suzuki"),
        ("VSA", "Mercedes-Benz"),
        ("WMX", "Mercedes-Benz"),
        ("MBR", "Mercedes-Benz"),
        ("HES", "Smart"),
        ("MNA", "Ford"),
        ("988", "Jeep|Ram|Fiat"),
        ("MCA", "Fiat|Jeep"),
    ];
    for (wmi, brands) in codes {
        let v = decode_vin(wmi, 2026);
        assert_eq!(v.brand_candidates.join("|"), brands, "{wmi}");
        for brand in brands.split('|') {
            assert!(!catalog::models(brand).is_empty(), "{wmi} {brand}");
        }
        let entries = wmi_table().iter().filter(|e| e.wmi == wmi).count();
        assert_eq!(entries, 1, "{wmi}");
    }
}

// Patterns from NHTSA vPIC and the NHTSA complaints; serial numbers made up.
#[test]
fn position_4_tells_the_brands_of_a_shared_code_apart() {
    let _g = lock();
    for (vin, brand) in [
        ("1C4RJFAG0DC000001", "Jeep"),
        ("1C4RDHAG0DC000001", "Dodge"),
        ("1C6HJTAG0LL000001", "Jeep"),
        ("1C6RR7FT0GS000001", "Ram"),
        ("2C3CDXBG0HH000001", "Dodge"),
        ("2C3CCAAG0HH000001", "Chrysler"),
        ("5N1AL0MM0EC000001", "Infiniti"),
        ("5N1AT2MV0HC000001", "Nissan"),
        ("5XYZU3LB0EG000001", "Hyundai"),
        ("5XYKT3A60EG000001", "Kia"),
        ("JTMABABA0PA000001", "Subaru"),
        ("JTMBGAHC0TA000001", "Subaru"),
        ("JTMABACA0PA000001", "Toyota"),
        ("JTMRFREV0GJ000001", "Toyota"),
    ] {
        assert_eq!(
            decode_vin(&with_check_digit(vin), 2026).brand,
            brand,
            "{vin}"
        );
    }
    // Without a North American number the code stays open.
    assert_eq!(decode_vin("KNMAZZZZZZZ000001", 2026).brand, "");
}

#[test]
fn position_7_dates_cars_only() {
    let _g = lock();
    let years = |vin: &str| decode_vin(&with_check_digit(vin), 2026).model_years;
    // A Harley and a Kenworth of 2013 with a digit at position 7.
    assert_eq!(years("1HD1KB410DB000001"), [2013, 1983]);
    assert_eq!(years("1XKAD49X0DJ000001"), [2013, 1983]);
    // A car keeps the rule, also a letter there before 2010 (no 2031).
    assert_eq!(years("1FMCU0GD0HUA00001"), [2017]);
    assert_eq!(years("1HGCM826034000001"), [2003]);
    assert_eq!(years("3C8FY4BB01T000001"), [2001]);
    // The Tesla Roadster has a digit there in 2008 and in 2010.
    assert_eq!(years("5YJRE11B081000001"), [2008]);
    assert_eq!(years("5YJRE1A10A1000001"), [2010]);
}

// RDW "type" of the approvals (Europe) and NHTSA complaints (US codes).
#[test]
fn model_codes_name_the_right_generation() {
    let _g = lock();
    for (vin, model, generation) in [
        ("WVWZZZ3CZFE000001", "Passat", "B8"),
        ("WVWZZZ3CZ7E000001", "Passat", "B6"),
        ("WVWZZZCJZSE000001", "Passat", "B9"),
        ("WVWZZZ1KZAW000001", "Golf", "VI"),
        ("WVGZZZCTZSW000001", "Tiguan", "III"),
        ("WVWZZZEDZRE000001", "ID.7", "I"),
        ("WAUZZZF20KN000001", "A6", "C8"),
        ("WAUZZZGY0MA000001", "A3", "8Y"),
        ("WAUZZZB85HA000001", "A4", "B9"),
        ("TMBZZZNY0NF000001", "Enyaq", "I"),
        ("TMBZZZ3T0JF000001", "Superb", "III"),
        // Most of the Octavia III and Superb III carry NE and NP, not the
        // 5E and 3V of the type approval.
        ("TMBJJ7NE8H0000001", "Octavia", "III"),
        ("TMBAG7NE0L0000001", "Octavia", "III"),
        ("TMBJJ7NP8H0000001", "Superb", "III"),
        ("TMBEFF653Y0000001", "Felicia", "6U"),
        ("WVWZZZ80ZNW000001", "Polo", "II"),
        ("WP1ZZZ92ZDLA00001", "Cayenne", "92A"),
        ("WP1ZZZXAZSL000001", "Macan Electric", "XAB"),
        ("WP0ZZZYAZSL000001", "Panamera", "972"),
    ] {
        let g = catalog::match_vin(&decode_vin(vin, 2026))
            .generation
            .unwrap();
        assert_eq!((g.model, g.generation), (model, generation), "{vin}");
    }
    for (vin, model, generation) in [
        ("3VWDP7AJ0DM000001", "Jetta", "VI"),
        ("WVWHD7AJ0DW000001", "Golf", "VI"),
        ("WVWMP7AN0DE000001", "Passat CC", "I"),
        ("WVGAV7AX0DW000001", "Tiguan", "I"),
        ("WVGEP9BP0DD000001", "Touareg", "II"),
        ("WAUFFAFL0DN000001", "A4", "B8"),
        ("WAUFGAFC0DN000001", "A6", "C7"),
        ("WA1LFAFP0DA000001", "Q5", "8R"),
        ("WP1AA2A20DLA00001", "Cayenne", "92A"),
        ("WP1AA2AY0KDA00001", "Cayenne", "9Y0"),
        ("WP1AB2A50FLB00001", "Macan", "95B"),
        ("WP0AB2A90DS100001", "911", "991"),
        ("WP0AA2A70DL000001", "Panamera", "970"),
        ("5YJRE1A10A1000001", "Roadster", "I"),
        ("7G2CEHED0RA000001", "Cybertruck", "I"),
        ("7G2TBEEB0SN000001", "Semi", "I"),
        ("5YJAJEEU0TA000001", "Cybercab", "I"),
        // Land Rover and Jaguar by position 4 (NHTSA vPIC).
        ("SADHA2B10K1000001", "I-Pace", "X590"),
        ("SADCA2B10H1000001", "F-Pace", "X761"),
        ("SADFA2B10K1000001", "E-Pace", "X540"),
        ("SALAA2B10BA000001", "Discovery", "4"),
        ("SALAA2B106A000001", "Discovery", "3"),
        ("SALCA2B10KA000001", "Discovery Sport", "L550"),
        ("SALEA2B10LA000001", "Defender", "L663"),
        ("SALFA2B10BA000001", "Freelander", "L359"),
        ("SALGA2B10HA000001", "Range Rover", "L405"),
        ("SALKA2B10PA000001", "Range Rover", "L460"),
        ("SALMA2B108A000001", "Range Rover", "L322"),
        ("SALRA2B10KA000001", "Discovery", "5"),
        ("SALSA2B109A000001", "Range Rover Sport", "L320"),
        ("SALWA2B10KA000001", "Range Rover Sport", "L494"),
        ("SALVA2B10GA000001", "Range Rover Evoque", "L538"),
        ("SALZA2B10MA000001", "Range Rover Evoque", "L551"),
        ("SALYA2B10KA000001", "Range Rover Velar", "L560"),
    ] {
        let v = decode_vin(&with_check_digit(vin), 2026);
        let g = catalog::match_vin(&v).generation.unwrap();
        assert_eq!((g.model, g.generation), (model, generation), "{vin}");
    }
}

#[test]
fn a_year_outside_the_listed_generation_takes_the_one_of_that_year() {
    let _g = lock();
    // 5E is listed for the Octavia III (to 2020) only.
    let m = catalog::match_vin(&decode_vin("TMBZZZ5E0PA000001", 2026));
    assert_eq!(m.year, 2023);
    let g = m.generation.unwrap();
    assert_eq!((g.model, g.generation), ("Octavia", "IV"));
    assert_eq!(m.confidence, 55);
}

#[test]
fn names_people_type_are_found() {
    let _g = lock();
    let first = |q: &str| search_catalog(q, 5)[0];
    assert_eq!(first("vauxhall astra").brand, "Opel");
    assert_eq!(first("vauxhall corsa 2015").model, "Corsa");
    let e = first("corsa-e");
    assert!(
        e.aliases.contains("Corsa-e") || e.generation == "F",
        "{}",
        catalog::display_name(e)
    );
    assert_eq!(first("corsa e").generation, "E");
    // The parts of a code or a name also stand in the names of rare cars.
    for (query, brand, generation) in [
        ("1J", "Volkswagen", "IV"),
        ("a1 2011", "Audi", "8X"),
        ("8L", "Audi", "8L"),
        ("500x 2015", "Fiat", "I"),
        ("230E", "Mercedes-Benz", "W124"),
        ("3 series 2008", "BMW", "E90"),
        ("1 Series 2015", "BMW", "F20"),
        ("2008 2014", "Peugeot", "I"),
        ("acura mdx 2003", "Acura", "I"),
        // Built under another brand elsewhere, with the first brand as a name.
        ("opel zafira", "Opel", "A"),
        ("hyundai i10", "Hyundai", "PA"),
        ("kia sorento", "Kia", "BL"),
        ("samurai", "Suzuki", "SJ410"),
        // The name of the model itself comes before the same name on a sister.
        ("x-trail 2014", "Nissan", "T32"),
        ("fiat ducato", "Fiat", "I"),
        ("toyota hiace 2015", "Toyota", "H200"),
        ("e-tron 2019", "Audi", "GE"),
    ] {
        let g = first(query);
        assert_eq!((g.brand, g.generation), (brand, generation), "{query}");
    }
}

#[test]
fn every_catalog_brand_can_be_recognised_from_the_vin() {
    let _g = lock();
    let mut known: BTreeSet<&str> = BTreeSet::new();
    for e in wmi_table() {
        known.extend(e.brands.split('|'));
    }
    // Makers without a known code: older than the VIN, or too small for one in
    // the open lists. Their cars are chosen by hand.
    let by_hand: BTreeSet<&str> = include_str!("fixtures/brands_without_wmi.txt")
        .lines()
        .collect();
    let brands = catalog::brands();
    for brand in &by_hand {
        assert!(
            brands.iter().any(|b| b == brand),
            "{brand}: not in the catalog"
        );
    }
    for brand in brands {
        assert_ne!(
            known.contains(brand.as_str()),
            by_hand.contains(brand.as_str()),
            "{brand}"
        );
        // Every generation has sensible years.
        for model in catalog::models(&brand) {
            for g in catalog::generations(&brand, &model) {
                assert!(g.year_from >= 1900);
                assert!(g.year_to == 0 || g.year_to >= g.year_from);
            }
        }
    }
}

// Factories outside Europe, Japan and the USA; many build for several makers.
#[test]
fn maker_codes_from_the_rest_of_the_world() {
    let _g = lock();
    for (wmi, brands) in [
        ("PM2", "Perodua"),
        ("JHD", "Hino"),
        ("5PV", "Hino"),
        ("JD1", "Daihatsu"),
        ("MHK", "Daihatsu|Toyota"),
        ("MHF", "Toyota"),
        ("LVG", "Toyota"),
        ("KN2", "Asia Motors"),
        ("KPB", "SsangYong"),
        ("KMJ", "Hyundai"),
        ("KLY", "Daewoo|Chevrolet"),
        ("XWB", "Daewoo|Ravon|Chevrolet"),
        ("Y6D", "ZAZ|Daewoo|Chevrolet|Lada|Opel|Chery|Kia"),
        ("LVA", "Foton"),
        ("LMG", "GAC|Dodge"),
        ("LS4", "Changan"),
        ("LXW", "Ford"),
        ("99L", "BYD"),
        ("LVT", "Chery|Jetour|Exeed"),
        ("LZZ", "Sinotruk"),
        ("ZPY", "DR"),
        ("J81", "Geo|Chevrolet"),
        ("1AC", "AMC"),
        ("JE3", "Eagle"),
        ("NL1", "Togg"),
        ("VLG", "Aixam|Mega|Minauto"),
        ("XTH", "GAZ|Volga"),
        ("UA8", "Ebro"),
        ("Y6U", "Škoda|Volkswagen|SEAT"),
        ("SJA", "Bentley"),
        ("WU1", "Audi"),
        ("WV4", "Volkswagen"),
        ("WV5", "Volkswagen"),
        ("HVW", "Volkswagen"),
        ("LSV", "Volkswagen|Škoda|Audi"),
        ("LFV", "Volkswagen|Audi|Jetta"),
        ("JLF", "Fuso"),
        // Peugeot built on in the works of Talbot.
        ("SDB", "Peugeot|Talbot"),
        ("VSC", "Peugeot|Talbot"),
        ("VF4", "Talbot"),
        ("VS8", "Peugeot"),
        ("NLN", "Karsan|Peugeot"),
        // Scooters: no car of the brand is offered.
        ("VGA", "Peugeot Motocycles"),
    ] {
        let v = decode_vin(wmi, 2026);
        assert_eq!(v.brand_candidates.join("|"), brands, "{wmi}");
        // One brand is named, several are only offered.
        assert_eq!(v.brand.is_empty(), brands.contains('|'), "{wmi}");
        assert_eq!(wmi_table().iter().filter(|e| e.wmi == wmi).count(), 1);
    }
}

// data/obd_sockets.csv: the exact spot for the common generations.
#[test]
fn common_generations_know_the_exact_socket_spot() {
    use caruspex_vehicles::catalog::{SocketSpot, socket_text_for, spot_text};
    let _g = lock();
    let spotted = catalog::all()
        .iter()
        .filter(|g| g.spot != SocketSpot::Unknown && g.body != BodyType::Motorcycle)
        .count();
    assert!(spotted >= 200, "{spotted}");
    for spot in SocketSpot::ALL {
        if spot != SocketSpot::Unknown {
            assert!(!spot_text(spot).is_empty());
        }
    }
    let golf7 = catalog::find_generation("Volkswagen", "Golf", 2015).unwrap();
    assert_eq!(golf7.spot, SocketSpot::DashLeftOfColumn);
    assert_eq!(golf7.location, SocketLocation::UnderDashLeft);
    assert!(!golf7.spot_cover);
    let e90 = catalog::find_generation("BMW", "3er", 2008).unwrap();
    assert_eq!(e90.spot, SocketSpot::FootwellLeft);
    assert!(e90.spot_cover);
    let text = socket_text_for(e90, 2008);
    assert!(
        text.contains("Fahrerfußraum") && text.contains("Abdeckung"),
        "{text}"
    );
    let c3 = catalog::find_generation("Citroën", "C3", 2012).unwrap();
    assert_eq!(c3.spot.location(), SocketLocation::FuseBox);
}

// Motorcycles: Euro 5 decides whether standard OBD is to be expected.
#[test]
fn a_motorcycle_plant_of_several_brands_names_none() {
    // vPIC: MD2 is Bajaj Auto (KTM, Husqvarna, Bajaj), VBK is KTM AG (KTM,
    // Husqvarna, Husaberg, GasGas).
    for (vin, maker, brands) in [
        (
            "MD2JUJ40000000001",
            "Bajaj Auto",
            ["KTM", "Husqvarna", "Bajaj"],
        ),
        ("VBKUPV40000000001", "KTM", ["KTM", "Husqvarna", "GasGas"]),
    ] {
        let v = decode_vin(vin, 0);
        assert_eq!(v.manufacturer, maker, "{vin}");
        assert_eq!(v.brand, "", "{vin}");
        assert_eq!(v.brand_candidates, brands, "{vin}");
        assert!(catalog::match_vin(&v).generation.is_none(), "{vin}");
    }
    assert_eq!(decode_vin("MLHNC5100N0000001", 0).brand, "Honda");
}

#[test]
fn motorcycles_come_with_their_plug_and_cable() {
    use caruspex_vehicles::moto;
    let _g = lock();
    let found = search_catalog("mt-07", 5);
    let mt07 = found.iter().find(|g| g.brand == "Yamaha").expect("MT-07");
    assert_eq!(mt07.body, BodyType::Motorcycle);
    assert!(moto::is_motorcycle(mt07));
    let new = catalog::find_generation("Yamaha", "MT-07", 2022).unwrap();
    assert_eq!(catalog::support_for(new, 2022, 0), ObdSupport::Full);
    let old = catalog::find_generation("Yamaha", "MT-07", 2018).unwrap();
    assert_eq!(catalog::support_for(old, 2018, 0), ObdSupport::Partial);
    let text = catalog::diagnosis_text(new, 2022);
    assert!(text.contains("Euro 5") && text.contains("Yamaha"), "{text}");
    assert_eq!(catalog::connector_for(new, 2022), Connector::Moto);
    assert_eq!(new.location, SocketLocation::UnderSeat);
    assert!(!new.protocol_order.is_empty());
    assert!(moto::plug_text("Harley-Davidson").contains("Deutsch"));
    assert!(!moto::plug_text("Unbekannt").is_empty());
    assert_eq!(body_name(BodyType::Motorcycle), "Motorrad");
    let vin = decode_vin("JYARM331000000000", 2026);
    assert_eq!(vin.brand, "Yamaha");
}

// data/engines: codes from Wikipedia and the targets that follow.
#[test]
fn engine_codes_give_target_values() {
    use caruspex_vehicles::engines::{
        COOLANT_HOT, COOLANT_HOT_MAP, EngineFuel, codes_text, engine_codes, engine_rows,
        engines_for, targets_for,
    };
    let _g = lock();
    assert!(engine_rows().len() >= 40);
    for row in engine_rows() {
        assert!(row.source.starts_with("https://"), "{}", row.source);
    }
    let golf7 = catalog::find_generation("Volkswagen", "Golf", 2015).unwrap();
    let codes = engine_codes(golf7);
    assert!(codes.contains(&("CJZA", EngineFuel::Petrol)));
    assert!(codes.contains(&("CRLB", EngineFuel::Diesel)));
    let (diesel, list) = targets_for(golf7, Some(EngineFuel::Diesel)).unwrap();
    assert_eq!(diesel.coolant_hot, COOLANT_HOT);
    assert!(diesel.idle_min < diesel.idle_max);
    assert!(
        list.iter()
            .all(|c| codes.contains(&(*c, EngineFuel::Diesel)))
    );
    // Petrol and diesel idle differently: without the fuel no common target.
    assert!(targets_for(golf7, None).is_none());
    // The E90's N52 has a map-controlled thermostat, the other petrol
    // engines do not; the diesels agree.
    let e90 = catalog::find_generation("BMW", "3er", 2008).unwrap();
    assert!(engines_for(e90).unwrap().petrol.contains(&"N52B30"));
    assert!(targets_for(e90, Some(EngineFuel::Petrol)).is_none());
    let (d, _) = targets_for(e90, Some(EngineFuel::Diesel)).unwrap();
    assert_eq!(d.coolant_hot, COOLANT_HOT);
    const { assert!(COOLANT_HOT_MAP > COOLANT_HOT) };
    assert_eq!(codes_text(&["A", "B", "C", "D", "E", "F"]), "A B C D +2");
    // A generation without a row has no codes.
    let golf2 = catalog::find_generation("Volkswagen", "Golf", 1985).unwrap();
    assert!(engine_codes(golf2).is_empty());
}

#[test]
fn trucks_speak_j1939_and_vans_stay_cars() {
    let _g = lock();
    set_language(Language::English);
    let brand_of = |wmi: &str| find_wmi(wmi).map(|e| e.brands).unwrap_or("");
    for (wmi, brand) in [
        ("WMA", "MAN"),
        ("YS2", "Scania"),
        ("YV2", "Volvo Trucks"),
        ("4V4", "Volvo Trucks"),
        ("XLR", "DAF"),
        ("W1T", "Mercedes-Benz"),
        ("ZCF", "Iveco"),
        ("VF6", "Renault Trucks|Renault"),
        ("1FU", "Freightliner"),
        ("3AK", "Freightliner"),
        ("1XK", "Kenworth"),
        ("1XP", "Peterbilt"),
        ("1HS", "International"),
        ("1M1", "Mack"),
    ] {
        assert_eq!(brand_of(wmi), brand, "{wmi}");
        for b in brand.split('|') {
            assert!(catalog::brand_info(b).is_some(), "{b}");
        }
    }
    let trucks: Vec<_> = catalog::all()
        .iter()
        .filter(|g| g.body == BodyType::Truck)
        .collect();
    assert!(trucks.len() >= 20);
    // Old trucks and those without a documented socket claim no J1939.
    let hino = |m: &str, y: i32| catalog::find_generation("Hino", m, y).unwrap();
    assert_eq!(
        catalog::support_for(hino("500", 1970), 0, 0),
        ObdSupport::None
    );
    for (g, year) in [(hino("500", 1970), 1970), (hino("600", 2010), 2010)] {
        assert!(!caruspex_vehicles::truck::speaks_j1939(g, year));
        assert!(!catalog::diagnosis_text(g, year).contains("J1939:"));
    }
    assert!(caruspex_vehicles::truck::speaks_j1939(
        hino("600", 2015),
        2015
    ));
    let documented = |c| matches!(c, Connector::J1939 | Connector::Obd2);
    for g in trucks
        .iter()
        .filter(|g| documented(catalog::connector_for(g, 0)))
    {
        assert!(caruspex_vehicles::truck::speaks_j1939(g, 0));
        assert!(g.protocol_order.is_empty());
        assert!(catalog::diagnosis_text(g, 0).contains("J1939"));
    }
    let actros = catalog::find_generation("Mercedes-Benz", "Actros", 2015).unwrap();
    assert_eq!(actros.generation, "MP4");
    assert!(catalog::diagnosis_text(actros, 2015).contains("24 V"));
    let kenworth = catalog::find_generation("Kenworth", "T680", 2020).unwrap();
    assert_eq!(catalog::connector_for(kenworth, 2020), Connector::J1939);
    assert_eq!(catalog::support_for(kenworth, 2020, 0), ObdSupport::Full);
    assert!(catalog::diagnosis_text(kenworth, 2020).contains("9-pin"));
    assert!(catalog::location_text_for(kenworth, 2020).contains("cab"));
    // Vans are cars for diagnosis: OBD-II with a protocol order.
    for (brand, model, year) in [
        ("Mercedes-Benz", "Sprinter", 2015),
        ("Ford", "Transit", 2015),
        ("Volkswagen", "Crafter", 2018),
    ] {
        let van = catalog::find_generation(brand, model, year).unwrap();
        assert_eq!(van.body, BodyType::Van, "{model}");
        assert!(!van.protocol_order.is_empty(), "{model}");
        assert!(!caruspex_vehicles::truck::speaks_j1939(van, year));
    }
    assert_eq!(body_name(BodyType::Truck), "Truck");
    set_language(Language::German);
}

#[test]
fn a_4runner_of_2003_or_2004_is_never_asked_over_can() {
    let _g = lock();
    let g = catalog::find_generation("Toyota", "4Runner", 2003).unwrap();
    assert_eq!(g.generation, "N210");
    let over_can = |order: &str| order.chars().any(|c| ('6'..='9').contains(&c));
    // The year not known (0) counts as one of them.
    for year in [0, 2002, 2003, 2004] {
        assert_eq!(catalog::protocol_order_for(g, year), "543", "{year}");
        assert!(catalog::diagnosis_text(g, year.max(2003)).contains("VSC"));
    }
    for year in [2005, 2009] {
        assert!(over_can(&catalog::protocol_order_for(g, year)), "{year}");
        assert!(!catalog::diagnosis_text(g, year).contains("VSC"));
    }
    // No other car of the catalog loses a protocol.
    let kept_off: Vec<&str> = catalog::all()
        .iter()
        .filter(|g| catalog::never_over_can(g, 0))
        .map(|g| g.model)
        .collect();
    assert_eq!(kept_off, ["4Runner"]);
}

#[test]
fn the_vin_of_a_4runner_of_2003_or_2004_is_known() {
    // Every kind vPIC knows, with made up serial numbers.
    for kind in [
        "JTEBU14R", "JTEZU14R", "JTEBT14R", "JTEZT14R", "JTEBU17R", "JTEZU17R", "JTEBT17R",
        "JTEZT17R",
    ] {
        for (year, never) in [('3', true), ('4', true), ('5', false), ('9', false)] {
            let vin = format!("{kind}0{year}0000001");
            assert_eq!(catalog::vin_never_over_can(&vin), never, "{vin}");
        }
    }
    assert!(catalog::vin_never_over_can(" jtebu14r030000001 "));
    for other in [
        "",
        "JTEBU14R",
        "JTEBU11F030000001", // FJ Cruiser
        "JTJBT20X030000001", // Lexus GX 470
        "JT3HN86R030000001", // the 4Runner before
        "JTEBU5JR040000001", // the one after
        "WVWZZZ1JZ3W000001",
    ] {
        assert!(!catalog::vin_never_over_can(other), "{other}");
    }
}

/// Cars sold outside Europe and North America (data/vehicles/world_*.csv):
/// found by name, but never before the car of the same name sold here.
#[test]
fn cars_sold_elsewhere_are_found_after_those_sold_here() {
    let _guard = lock();
    let first = |q: &str| {
        let g = catalog::search(q, 5)[0];
        format!("{} {} {}", g.brand, g.model, g.generation)
    };
    for (query, want) in [
        ("toyota alphard 2010", "Toyota Alphard AH20"),
        ("toyota avanza 2015", "Toyota Avanza F650"),
        ("toyota aqua 2015", "Toyota Aqua NHP10"),
        ("toyota hiace 2015", "Toyota Hiace H200"),
        ("daihatsu tanto 2015", "Daihatsu Tanto LA600"),
        ("hilux surf 2005", "Toyota 4Runner N210"),
        ("toyota crown 2005", "Toyota Crown S180"),
        // The Yaris Cross of Asia is another car and began later.
        ("toyota yaris cross 2024", "Toyota Yaris Cross XP210"),
        ("toyota yaris cross", "Toyota Yaris Cross XP210"),
        ("toyota yaris 2015", "Toyota Yaris XP130"),
    ] {
        assert_eq!(first(query), want, "{query}");
    }
    for (query, want) in [
        ("volkswagen gol 2010", "Volkswagen Gol G5 to G8"),
        ("tvr griffith", "TVR Griffith"),
    ] {
        assert!(first(query).starts_with(want), "{query}: {}", first(query));
    }
    // One of the same name that is another car stands under its country.
    let taunus = catalog::find_generation("Ford", "Taunus (Turkey)", 1990).unwrap();
    assert!(taunus.sold_elsewhere);
    // Older than the rest of the catalog, but sold here.
    let old = catalog::find_generation("Volkswagen", "Schwimmwagen", 1943).unwrap();
    assert!(!old.sold_elsewhere);
    assert_eq!(catalog::support_for(old, 1943, 0), ObdSupport::None);
    let yaris = catalog::find_generation("Toyota", "Yaris Cross", 2025).unwrap();
    assert_eq!(yaris.generation, "XP210");
    // Nothing else fits: then the one sold elsewhere.
    let hilux = catalog::find_generation("Toyota", "Hilux", 1970).unwrap();
    assert_eq!(hilux.generation, "N10");
    assert!(hilux.sold_elsewhere);
}

/// What nobody documents is not promised: a Crown of 2005 has a socket, but
/// Japan only asked for the standard readout from October 2008.
#[test]
fn an_assumed_socket_promises_no_full_diagnosis() {
    let _guard = lock();
    let crown = catalog::find_generation("Toyota", "Crown", 2004).unwrap();
    assert!(catalog::socket_assumed(crown, 2004));
    assert_eq!(catalog::support_for(crown, 2004, 0), ObdSupport::Partial);
    let text = catalog::diagnosis_text(crown, 2004);
    assert!(text.contains("nicht belegt"), "{text}");
    assert!(!text.contains("EU: Benziner"), "{text}");
    // Assumed only until a rule came: the years after it are certain.
    let mut later = crown.clone();
    later.assumed_until = 2006;
    assert_eq!(catalog::support_for(&later, 2005, 0), ObdSupport::Partial);
    assert_eq!(catalog::support_for(&later, 2006, 0), ObdSupport::Full);
    // Before 1987 there is nothing to read at all.
    let hijet = catalog::find_generation("Daihatsu", "Hijet", 1975).unwrap();
    assert_eq!(catalog::support_for(hijet, 1975, 0), ObdSupport::None);
    // A documented one stays a full one.
    let yaris = catalog::find_generation("Toyota", "Yaris", 2015).unwrap();
    assert_eq!(catalog::support_for(yaris, 2015, 0), ObdSupport::Full);
}

#[test]
fn cars_of_another_maker_do_not_get_the_codes_of_the_badge() {
    for (brand, model, year, other) in [
        // The own Justy, Rex, Stella, Pleo and Sambar before, the others after.
        ("Subaru", "Justy", 1984, false),
        ("Subaru", "Justy", 2003, true),
        ("Subaru", "Justy (Japan)", 2016, true),
        ("Subaru", "Rex", 1986, false),
        ("Subaru", "Rex", 2022, true),
        ("Subaru", "Stella", 2006, false),
        ("Subaru", "Stella", 2011, true),
        ("Subaru", "Pleo", 1998, false),
        ("Subaru", "Pleo Plus", 2012, true),
        ("Subaru", "Sambar", 1999, false),
        ("Subaru", "Sambar Van", 2022, true),
        ("Subaru", "Leone", 1984, false),
        ("Subaru", "Leone Van", 1994, true),
        ("Subaru", "Impreza", 2011, false),
        ("Mazda", "Carol", 1962, false),
        ("Mazda", "Carol", 2009, true),
        ("Mazda", "Flair Wagon", 2017, true),
        ("Mazda", "Familia", 1973, false),
        ("Mazda", "Familia Van", 2018, true),
        ("Mazda", "Titan", 2000, false),
        ("Mazda", "Titan", 2007, true),
        ("Suzuki", "Carol", 2009, false),
        ("MG", "Comet EV", 2023, true),
        ("MG", "ZS", 2019, false),
        ("Dodge", "Attitude (Mexico)", 2015, true),
        ("Dodge", "Journey", 2008, false),
        ("Dodge", "Journey (Mexico)", 2022, true),
        ("Dodge", "Neon", 2000, false),
        ("Dodge", "Neon (Mexico)", 2017, true),
        ("Chrysler", "Ypsilon", 2011, true),
        ("Chrysler", "Delta", 2011, true),
        ("Lancia", "Delta", 2008, false),
        ("Ram", "700", 2020, true),
        ("Ram", "1500", 2019, false),
        ("Plymouth", "Neon", 1994, false),
    ] {
        let found = catalog::built_by_another(brand, model, year);
        assert_eq!(found, other, "{brand} {model} {year}");
    }
    let brand_of =
        |model, year| catalog::code_brand(catalog::find_generation("Subaru", model, year).unwrap());
    assert_eq!(brand_of("Trezia", 2012), "");
    assert_eq!(brand_of("Justy", 1990), "Subaru");
}
