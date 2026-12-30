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
fn a_european_number_is_not_taken_for_a_north_american_one() {
    // One European number in eleven has a matching digit at position 9 by
    // chance. "ZZZ" says that the place is only filled up.
    let _g = lock();
    let v = decode_vin("WAUZZZ8E17A123456", 2026);
    let digit = vin_check_digit("WAUZZZ8E07A123456");
    let v2 = decode_vin(&format!("WAUZZZ8E{digit}7A123456"), 2026);
    assert!(v2.check_digit_ok);
    for note in v.notes.iter().chain(&v2.notes) {
        assert!(
            !note.contains("North America") && !note.contains("Nordamerika"),
            "{note}"
        );
    }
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

    // Renault and Dacia: 5 at position 10 is not 2005. In the Finnish register
    // it is the year of 147 of 52,735 cars built from 2005 on.
    for vin in ["UU1DJF00550123456", "VF1RFA00550123456"] {
        assert_eq!(decode_vin(vin, 2026).model_year, 0, "{vin}");
    }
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
        ("WF0EXXGCBEFY12345", 2015, true),
        // The same outside Europe, the Falcon with AAA at 4 to 6. A Ranger
        // from the same plant has the year at position 10.
        ("6FPAAAJGSW8A12345", 2008, true),
        ("JC0AAASGWB4A12345", 2004, true),
        ("AFAXXXMJ2XCA12345", 2012, false),
        ("MNAUXXMAWUJA12345", 2018, false),
        ("MNBJXXARJBDA12345", 2013, false),
        ("MNAUMAF50HW123456", 2017, false),
        // Ford's plant in Turkey: neither position is the year reliably.
        ("NM0GKXTP6GKG12345", 0, false),
        ("NM0EXXTTREKG12345", 0, false),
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
        ("W0L0AHL48A2123456", 2010, true),
        ("VXKUPHNKSN4123456", 2022, true),
        ("VXEYCBMFC12123456", 0, false),
        ("TMAH281AANJ123456", 2022, true),
        ("U5YPH81ACLL123456", 2020, true),
        ("WBA8E51000K123456", 0, false),
        ("WMWXM5107E3123456", 2014, true),
        // Honda: the cycle in which the model was built, also where the check
        // digit matches by chance; the HR-V for Europe comes from Mexico.
        ("SHSRE5870GU000009", 2016, true),
        ("JHMGK3850HX000009", 2017, true),
        ("SHHFK6860JU000002", 2018, true),
        ("JHMRW2840KX000002", 2019, true),
        ("3HGRU1850GM000001", 2016, true),
        ("JHMCC75500C000001", 0, false),
        // Chevrolet from Korea, no check digit.
        ("KL1MF48D9BC100007", 2011, true),
        // Mazda for Europe: only 2001 to 2009, and only if it was built then.
        ("3MZBM646611123456", 0, false),
        ("3MDDJ6HK611123456", 0, false),
        ("JMZDK6W7A11123456", 0, false),
        ("JMZGG128261123456", 2006, true),
        // Fiat: none behind a type number, except in the Ducato from 2024 on.
        ("ZFA27000064123456", 0, false),
        ("ZFA25000002R12345", 0, false),
        ("ZFA250000R2R12345", 2024, true),
        // Jeep Renegade for Europe.
        ("1C4BU0000HP000000", 2017, true),
        // Mitsubishi, Subaru, Rover.
        ("JMBXDGG2WHZ000001", 2017, true),
        ("JMBXTGL3WMZ000001", 0, false),
        ("JF1GP3LC5FG000001", 2015, true),
        ("SARRDWBGMAD000001", 0, false),
        ("SARRDWBGM1D000001", 2001, true),
        // Land Rover had letters of its own until 1995, the old Jaguars none.
        ("SALLPAMJ3VA000001", 1997, true),
        ("SALLDHAB7FA000001", 0, false),
        ("SALLDWBP7FA000001", 2015, true),
        ("SAJJHALD3BJ000001", 0, false),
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

// That a letter at position 7 means 2010 or later holds for light vehicles only.
#[test]
fn heavy_trucks_do_not_follow_the_position_7_rule() {
    let _g = lock();
    for (start, year) in [("2FUJA6CKX7L", 2007), ("2FZHAZASXXA", 1999)] {
        let v = decode_vin(&with_check_digit(&format!("{start}123456")), 2026);
        assert_eq!(
            (v.model_year, v.model_year_certain),
            (year, true),
            "{start}"
        );
    }
    // The old Mercedes from South Africa name their series as those from
    // Germany do.
    assert_eq!(decode_vin("ADB1240226F123456", 2026).model_code, "124");
}

// Counted in the register of New Zealand: position 10 is always 0 with Maruti
// and the older UD trucks, and a letter that is no year with Nissan of Spain,
// Thailand and India.
#[test]
fn nissan_and_ud_write_a_year_only_in_some_plants() {
    let _g = lock();
    for (vin, year) in [
        ("JNBMK211A0AA12345", 0),
        ("JNCMK25E07A123456", 2007),
        ("VSKCTND40U0123456", 0),
        ("MNTCB2D23A0012345", 0),
        ("7A7222BD2V5123456", 0),
        ("MBHZF63S00G123456", 0),
        ("VWASHTF2475123456", 2007),
    ] {
        assert_eq!(decode_vin(vin, 2026).model_year, year, "{vin}");
    }
}

// Cars built for Japan have a frame number instead of a VIN.
#[test]
fn a_frame_number_from_japan_names_the_model() {
    let _g = lock();
    let found = |number: &str| {
        let v = decode_vin(number, 2026);
        assert!(v.valid && v.problems.is_empty(), "{number}");
        assert_eq!(v.country, "Japan");
        assert!(v.model_years.is_empty() && !v.check_digit_applies);
        let m = catalog::match_vin(&v);
        let names: Vec<String> = m
            .generation
            .into_iter()
            .chain(m.alternatives)
            .map(|g| format!("{} {} {}", g.brand, g.model, g.generation))
            .collect();
        (v, names)
    };
    let (v, names) = found("NZE121-1234567");
    assert_eq!(
        (v.brand.as_str(), v.model_code.as_str()),
        ("Toyota", "NZE121")
    );
    assert_eq!(v.serial, "1234567");
    assert_eq!(names, ["Toyota Corolla E120"]);
    assert_eq!(found("he12012345").1, ["Nissan Note E12"]);
    assert_eq!(found("CL9-1234567").1, ["Honda Accord VII"]);
    // Two makers used the same code for different cars.
    let (v, names) = found("ZE1-012345");
    assert_eq!(v.brand_candidates, ["Nissan", "Honda"]);
    assert_eq!(names, ["Nissan Leaf ZE1", "Honda Insight ZE1"]);
    // Sister models of two makers.
    let (v, _) = found("VM20-012345");
    assert!(v.brand.is_empty());
    assert_eq!(v.brand_candidates, ["Nissan", "Mitsubishi"]);
    assert_eq!(found("DE3FS-123456").1, ["Mazda 2 DE"]);
    assert_eq!(found("BP5-123456").1, ["Subaru Legacy BL"]);
    // A code no register shows is no frame number.
    assert!(!decode_vin("ZZZ99-1234567", 2026).valid);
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
    assert_eq!(brand_of("KLA"), "Daewoo|Chevrolet");
    assert_eq!(brand_of("5YJ"), "Tesla");
    assert_eq!(brand_of("XP7"), "Tesla");
    assert_eq!(brand_of("LPS"), "Polestar");
    assert_eq!(brand_of("LGX"), "BYD|Fang Cheng Bao");
    assert_eq!(brand_of("HJN"), "NIO");
    assert_eq!(brand_of("KMT"), "Genesis");
    assert_eq!(brand_of("7PD"), "Rivian");
    assert_eq!(brand_of("50E"), "Lucid");
    assert_eq!(brand_of("RLL"), "VinFast");
    assert_eq!(brand_of("LSJ"), "MG|Roewe|IM|Rising");
    assert_eq!(brand_of("VSS"), "SEAT|Cupra");
    // Two character entries catch the rest of a range.
    assert_eq!(brand_of("JTD"), "Toyota");
    assert_eq!(brand_of("JTH"), "Lexus");
    assert_eq!(brand_of("JN1"), "Nissan|Infiniti");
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

    // Still built: W is 2028 or 1998, and there is no last year for it.
    let next = catalog::match_vin(&decode_vin("WVWZZZCDZWW123456", 2027));
    assert_eq!(next.generation.unwrap().generation, "VIII");
    assert_eq!(next.year, 2028);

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
    let m = catalog::match_vin(&decode_vin("VF7ZZZZZZAA000001", 2026));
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

// The list shows the catalog's name, so it also says which other name was meant.
#[test]
fn a_hit_says_which_other_name_the_search_asked_for() {
    use caruspex_vehicles::catalog::asked_name;
    let _g = lock();
    for (query, want) in [
        ("tourneo", "Tourneo"),
        ("Ford Tourneo Custom", "Tourneo Custom"),
        ("tourneo connect 2015", "Tourneo Connect"),
        ("police interceptor sedan", "Police Interceptor Sedan"),
        ("Police Interceptor 2005", "Police Interceptor"),
        // Found under the name the list shows.
        ("ford transit custom", ""),
        ("golf 4", ""),
    ] {
        let hit = search_catalog(query, 1)[0];
        assert_eq!(asked_name(hit, query), want, "{query}: {}", hit.model);
    }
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
        ("ford tourneo 1997", "Ford Transit Mk3 (1986 to 2000)"),
        ("police interceptor sedan", "Ford Taurus VI (2010 to 2019)"),
        (
            "police interceptor utility 2022",
            "Ford Explorer VI (since 2020)",
        ),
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
        (
            "renault sandero stepway 2010",
            "Renault Sandero I (2007 to 2019)",
        ),
        ("renault logan 2008", "Renault Logan I (2005 to 2015)"),
        ("chevrolet npr 2012", "Chevrolet N-Series II (since 2007)"),
        ("toyota aygo 2018", "Toyota Aygo AB40 (2014 to 2022)"),
        ("toyota aygo x", "Toyota Aygo X AB70 (since 2022)"),
        ("citroen c5 2010", "Citroën C5 II (2008 to 2017)"),
        (
            "porsche 718 cayman",
            "Porsche 718 Cayman 982c (2016 to 2025)",
        ),
        (
            "mitsubishi eclipse cross 2020",
            "Mitsubishi Eclipse Cross GK (since 2017)",
        ),
        ("hyundai ioniq 2019", "Hyundai Ioniq AE (2016 to 2022)"),
        ("opel zafira 2010", "Opel Zafira B (2005 to 2014)"),
        ("uaz patriot", "UAZ Patriot I (since 2005)"),
        ("gazelle next", "GAZ Gazelle Next I (since 2013)"),
        ("wolga 31105", "Volga GAZ-3110 I (1997 to 2009)"),
        ("moskvich 412", "Moskvich 412 I (1967 to 1976)"),
        ("zaz tavria", "ZAZ 1102 Tavria I (1987 to 2007)"),
        ("iran khodro samand", "Iran Khodro Samand I (2001 to 2022)"),
        ("ikco dena", "Iran Khodro Dena I (since 2015)"),
        ("samsung sm5 2003", "Renault Samsung SM5 I (1998 to 2005)"),
        (
            "volkswagen constellation",
            "Volkswagen Constellation I (since 2005)",
        ),
        ("vw delivery 2020", "Volkswagen Delivery II (since 2018)"),
        ("jmc boarding 2010", "JMC Baodian I (1993 to 2020)"),
        ("jmc vigus work", "JMC Yuhu I (since 2012)"),
        (
            "joyear x3 2021",
            "Dongfeng Forthing Jingyi X3 I (2014 to 2022)",
        ),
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
        ("LW433B1A0P0000001", "Li Auto"),
        ("LFZ63AL55RD000001", "Leapmotor"),
        ("SC6GM1CA5PE000001", "INEOS"),
        ("YSMYKEAE5PB000001", "Polestar"),
        ("LSH14J7C5PA000001", "Maxus"),
    ];
    for (vin, brand) in cases {
        let v = decode_vin(vin, 2026);
        assert_eq!(v.brand, brand, "{vin}");
        assert!(!catalog::models(brand).is_empty(), "{vin}");
    }
    // A code shared by several brands of one group lists all of them.
    for (vin, brands) in [
        ("LVVDB21B5SC000001", &["Jaecoo", "Chery"][..]),
        ("LDP95H961PE000001", &["Voyah", "Dongfeng"]),
        ("LJ1EEAUU6P0000001", &["NIO", "JAC"]),
        ("LM8F7G1A5PA000001", &["Aito", "Seres"]),
        ("LFPH4ACP5P1000001", &["Hongqi", "Mazda"]),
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
        ("JAL", "Isuzu|Chevrolet|Hino"),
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
        ("2C1", "Chevrolet|Geo"),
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
        ("1Y1", "Chevrolet|Geo"),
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
        ("2C4", "Chrysler|Dodge|Volkswagen|Lancia"),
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
        ("JG1", "Chevrolet|Geo"),
        ("JG7", "Suzuki"),
        ("JGC", "Suzuki|Geo"),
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
    // Nobody types the whole name of these.
    assert_eq!(first("vw golf 7").generation, "VII");
    assert_eq!(first("VW Polo 2005").model, "Polo");
    assert_eq!(first("chevy tahoe").model, "Tahoe");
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
        ("2FU", "Freightliner"),
        ("2FZ", "Sterling"),
        ("5KJ", "Western Star"),
        ("3BH", "Freightliner|Western Star"),
        ("WD1", "Dodge|Freightliner|Mercedes-Benz"),
        ("WEB", "Mercedes-Benz"),
        ("LB1", "Mercedes-Benz"),
        ("KPD", "SsangYong|Mercedes-Benz"),
        ("JNB", "UD Trucks"),
        ("JNE", "UD Trucks"),
        ("VNV", "Nissan"),
        ("MNT", "Nissan"),
        ("MDH", "Nissan|Datsun"),
        ("MBH", "Suzuki|Nissan"),
        ("MMA", "Mitsubishi"),
        ("LGB", "Nissan|Infiniti|Venucia"),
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

#[test]
fn a_scooter_with_a_digit_at_position_7_is_not_thirty_years_old() {
    // The digit there says nothing about the year of a motorcycle, and the
    // registers have only the later one of the two.
    let years = |vin: &str| decode_vin(vin, 2026).model_years;
    assert_eq!(years("ZKH0H11C6DV000002"), [2013, 1983]);
    assert_eq!(years("ZAPC446B1A4000003"), [2010, 1980]);
    assert_eq!(years("ME3FAP200NV000001"), [2022, 1992]);
    assert_eq!(years("X8JMH0365FU000001"), [2015, 1985]);
    assert_eq!(years("ZD4KPA000J0000001"), [2018, 1988]);
    assert_eq!(years("ZGUKYB010R0000001"), [2024, 1994]);
    // A Lada from Ukraine: the plant started in 2000.
    assert_eq!(years("Y6L210740A0000001"), [2010]);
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
    // The red plug all makers share came with Euro 5, not before.
    assert!(text.contains("roten 6-poligen Stecker"), "{text}");
    assert!(!catalog::diagnosis_text(old, 2018).contains("roten 6-poligen"));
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

/// Model of the pick, or the models that stay open.
fn models_of(vin: &str) -> (String, bool) {
    let m = catalog::match_vin(&decode_vin(vin, 2026));
    match m.generation {
        Some(g) => (format!("{} {} {}", g.brand, g.model, g.generation), false),
        None if m.narrowed => {
            let l: Vec<_> = m.alternatives.iter().map(|g| g.model).collect();
            (l.join("|"), true)
        }
        None => (String::new(), false),
    }
}

#[test]
fn ford_and_nissan_for_north_america_name_the_model() {
    let _g = lock();
    for (vin, want) in [
        ("1FTFW1E50MKA00001", "Ford F-150 XIV"),
        ("1FT6W1EV0NWA00001", "Ford F-150 Lightning I"),
        ("1FT8W2BT0GEA00001", "Ford F-250 Super Duty II"),
        ("1FMCU9G90EUA00001", "Ford Escape III"),
        ("3FA6P0H70DRA00001", "Ford Fusion II"),
        ("1FA6P8CF0PF100001", "Ford Mustang S550"),
        ("3FMTK3SU0MMA00001", "Ford Mustang Mach-E I"),
        ("2LMDJ8JK0CBL00001", "Lincoln MKX I"),
        ("2LMPJ8LP0JBL00001", "Lincoln MKX II"),
        ("4M2CN8B70AKJ00001", "Mercury Mariner I"),
        ("1N4AL3AP0FC100001", "Nissan Altima L33"),
        ("1N4AZ0CP0DC400001", "Nissan Leaf ZE0"),
        ("JN8AZ08W03W200001", "Nissan Murano Z50"),
        ("5N1AT2MV0LC700001", "Nissan Rogue T32"),
        ("5N1DL0MN0KC500001", "Infiniti QX60 L50"),
        ("JNKCA31A01T000001", "Infiniti I30 A33"),
        ("JNRDR09Y02W200001", "Infiniti QX4 R50"),
    ] {
        let vin = with_check_digit(vin);
        assert_eq!(models_of(&vin), (want.to_string(), false), "{vin}");
    }
    // The code of the Taurus was that of the Five Hundred before.
    let taurus = |vin: &str| models_of(&with_check_digit(vin)).0;
    assert_eq!(taurus("1FAHP24W08G100001"), "Ford Taurus V");
    assert_eq!(taurus("1FAFP24105G100001"), "Ford Five Hundred I");
    // The same code for the MKC and, from 2020, the Corsair.
    assert_eq!(taurus("5LMCJ1C90HUL00001"), "Lincoln MKC I");
    assert_eq!(taurus("5LMCJ1C90LUL00001"), "Lincoln Corsair I");
    // A code nobody counted: nothing is claimed.
    let m = catalog::match_vin(&decode_vin(&with_check_digit("5LMCZ9Z90HUL00001"), 2026));
    assert!(m.generation.is_none() && !m.narrowed);
}

#[test]
fn nissan_for_europe_writes_the_generation_into_the_vin() {
    let _g = lock();
    for (vin, want) in [
        ("SJNFAAJ10U1234567", "Nissan Qashqai J10"),
        ("SJNFBNJ11U1234567", "Nissan Qashqai J11"),
        ("SJNFAAZE1U0012345", "Nissan Leaf ZE1"),
        ("SJNFAAF15U1234567", "Nissan Juke F15"),
        ("JN1TBNT32U0012345", "Nissan X-Trail T32"),
        ("JN1T33TA5U0012345", "Nissan X-Trail T33"),
        ("VNVK14G0012345678", "Nissan Micra K14"),
        ("MDHFBUK13U0012345", "Nissan Micra K13"),
        ("VSKCVND40U0012345", "Nissan Navara D40"),
        ("VSKHAAME0U0012345", "Nissan NV200 M20"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
}

#[test]
fn psa_names_the_model_or_the_few_that_share_the_code() {
    let _g = lock();
    for (vin, want) in [
        ("VF3CCHMZ6ET000001", "Peugeot 208 I"),
        ("VF3CUHNZTFY000001", "Peugeot 2008 I"),
        ("VR3UPHNKXLT000001", "Peugeot 208 II"),
        ("VF32AKFWA44000001", "Peugeot 206 I"),
        ("VF7SXHMZ6JT000001", "Citroën C3 III"),
        ("VF7SA5FS0BW000001", "DS DS 3 I"),
        ("VR1URHNKKL1000001", "DS DS 3 Crossback I"),
        ("VF7PNCFB489000001", "Citroën C1 I"),
        ("VXKUPHNKKL4000001", "Opel Corsa F"),
        ("VXKUSHNKKM1000001", "Opel Mokka B"),
        ("VF7SHHMZ0CT000001", "Citroën C3 Picasso I"),
        ("VF3DDHMZ6EJ000001", "Peugeot 301 I"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    assert_eq!(
        models_of("VF3MRHNYHHS000001"),
        ("3008|5008".to_string(), true)
    );
    // A code used again: the year decides. The digit of an old car is none.
    assert_eq!(models_of("VF38ERHRH81000001").0, "406|508");
    assert_eq!(models_of("VF38ERHRHBL000001").0, "Peugeot 508 I");
    let v = decode_vin("VF38ERHRH81000001", 2026);
    assert!(v.model_years.is_empty() && !v.notes.is_empty());
    // Codes that stood for another car before: a car without a year in its VIN
    // is offered both, a letter from 2010 on settles it.
    for (vin, want) in [
        ("VF34B5FT000000001", "308|405"),
        ("VF34EHRH000000001", "308|405"),
        ("VF33ANFU000000001", "307|309"),
        ("VF33CNFU000000001", "307|309"),
        ("VF37HRHY000000001", "306|Partner"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), true), "{vin}");
    }
    assert_eq!(models_of("VF34B5FT0BS000001").0, "Peugeot 308 I");
    // The first Jumpy had the letters of the C4 of today under the older VF7.
    assert_eq!(models_of("VF7BDRHZ000000001").0, "Citroën Jumpy I");
    assert_eq!(models_of("VR7BAHNS0ME000001").0, "Citroën C4 III");
    assert_eq!(models_of("VF7KFRHC0CS000001").0, "DS DS 5 I");
    // The Citroën and the DS of one code: the brand stays with the car.
    let m = catalog::match_vin(&decode_vin("VF7NXRHE8CY000001", 2026));
    assert_eq!(m.brand, "DS");
}

#[test]
fn a_european_ford_has_year_and_model_elsewhere() {
    let _g = lock();
    // Positions 7 to 10 are plant and model, 11 is the year.
    let v = decode_vin("WF0DXXGAKDFA12345", 2026);
    assert_eq!((v.year_code, v.model_year), ('F', 2015));
    for (vin, want) in [
        ("WF0DXXGAKDFA12345", "Ford Fiesta Mk6"),
        ("WF0AXXWPMAFA12345", "Ford Kuga II"),
        ("WF02XXERK2MA12345", "Ford Puma II"),
        ("WF01XXERK1JA12345", "Ford EcoSport B515"),
        ("WF02XXERK1SA12345", "Ford Puma II"),
        ("WF0FXXGBBFVA12345", "Ford Mondeo Mk2"),
        ("WF0FXXGBBFMA12345", "Ford Sierra I"),
        ("WF0TK3SU0MMA12345", "Ford Mustang Mach-E I"),
        ("WF0HXXTTGHHA12345", "Ford Transit Mk8"),
        ("WF03XXTTGHLA12345", "Ford Transit Custom I"),
        ("WF0RXXTTPU5A12345", "Ford Transit Connect I"),
        ("WF0AXXGCBMDA12345", "Ford Focus Mk3"),
        ("WF0FXXGBBFSA12345", "Ford Mondeo Mk1"),
        ("WF0FXXGCAFLA12345", "Ford Orion I"),
        ("WF0AXXGCAFVA12345", "Ford Escort Mk6"),
        ("MAJPXXMTKTKA12345", "Ford Ka+ III"),
        ("SFAEXXBDVEYB12345", "Ford Transit Mk6"),
        ("WF0AXXTACWKB12345", "Ford Transit Courier I"),
        ("MPBCMFF60NX123456", "Ford Ranger P703"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // Position 4 is open: the Transit and the Transit Custom are both offered.
    assert_eq!(
        models_of("WF0AXXTTGHKA12345"),
        ("Transit|Transit Custom".to_string(), true)
    );
    // The Transit Connect III keeps its year at position 10.
    assert_eq!(decode_vin("WF0EXXSK1PR123456", 2026).model_year, 2023);
    // A code no register shows: nothing is claimed.
    let m = catalog::match_vin(&decode_vin("WF0AXXQQQQSA12345", 2026));
    assert!(m.generation.is_none() && !m.narrowed);
    // The Focus RS for the USA follows the American layout.
    let us = with_check_digit("WF0DP3TH0H4100001");
    assert_eq!(decode_vin(&us, 2026).model_year, 2017);
    assert_eq!(models_of(&us).0, "Ford Focus Mk3");
}

#[test]
fn a_bmw_key_used_twice_offers_both_series() {
    let _g = lock();
    // Cars for Europe carry no year, so both stay possible.
    for (key, want) in [
        ("AE4", ["3er", "8er"]),
        ("EA7", ["6er", "6er"]),
        ("FE8", ["7er", "X5"]),
        ("FH8", ["7er", "X6"]),
    ] {
        let vin = format!("WBA{key}1000A000001");
        let m = catalog::match_vin(&decode_vin(&vin, 2026));
        let mut models: Vec<_> = m.alternatives.iter().map(|g| g.model).collect();
        models.sort_unstable();
        assert_eq!(models, want, "{vin}");
        assert!(m.generation.is_none(), "{vin}");
    }
    // An old key ends with its series: the E30 was built until 1994.
    let new = decode_vin("WBAAE4C00LA000001", 2026);
    assert_eq!(new.model_year, 2020);
    assert_eq!(
        catalog::match_vin(&new).generation.unwrap().generation,
        "G15"
    );
    // Motorcycles read alike at positions 4 to 7 and are no cars.
    for wmi in ["WB1", "WB3", "WB4"] {
        let vin = format!("{wmi}41DU010S000001");
        assert_eq!(decode_vin(&vin, 2026).brand_candidates, ["BMW"], "{vin}");
        assert_eq!(models_of(&vin).0, "", "{vin}");
    }
    let brands = |vin: &str| decode_vin(vin, 2026).brand_candidates;
    assert_eq!(brands("SLATV4C00RU000001"), ["Rolls-Royce"]);
    assert_eq!(brands("X4XKS494X00000001"), ["BMW"]);
}

#[test]
fn a_honda_shows_its_year_and_its_motorcycles_are_no_cars() {
    let _g = lock();
    let years = |vin: &str| {
        let v = decode_vin(vin, 2026);
        (v.model_years, v.model_year_certain)
    };
    assert_eq!(years("SHHFK28809U000001"), (vec![2009], true));
    assert_eq!(years("3HGGK5850GM000001"), (vec![2016], true));
    assert_eq!(years("NLAFC6640HW000001"), (vec![2017], true));
    // Europe until about 1998: no year.
    assert_eq!(years("SHHCE77300U000001"), (vec![], false));
    // From Japan the letters stand for two years, the model decides.
    assert_eq!(years("JHMGR3860MX000001"), (vec![2021], true));
    let year = |vin: &str| catalog::match_vin(&decode_vin(vin, 2026)).year;
    assert_eq!(year("JHMGR3860MX000001"), 2021);
    assert_eq!(year("JHMEG8640PS000001"), 1993);
    // NC1 is the NSX of the car plant and an NC750 of the motorcycle plant.
    assert_eq!(models_of("19UNC1B09JY000001").0, "Acura NSX NC1");
    let bike = catalog::match_vin(&decode_vin("JH2NC1000JK000001", 2026));
    assert!(bike.generation.is_none_or(|g| g.model != "NSX"));
}

/// Made up numbers after the patterns of each maker.
#[test]
fn one_table_names_the_models_of_all_makers() {
    let _g = lock();
    for (vin, want) in [
        ("WBA11DW0509A00001", "BMW 5er G30"),
        ("WBA41HD0X0FA00001", "BMW i4 G26"),
        // The register has 11AV under the type approval of the Gran Coupe and
        // 11AT under that of coupe and convertible.
        ("WBA11AV0X0FA00001", "BMW 4er Gran Coupé G26"),
        ("WBA11AT0X0FA00001", "BMW 4er G22"),
        ("WMW21BS0X02A00001", "Mini Countryman F60"),
        // Built in China: an iX3 of its own, no X3.
        ("WBY7X4100N0000001", "BMW iX3 G08"),
        ("WBY41DU010S000001", "BMW iX3 G08"),
        ("WBY42DU010S000001", "BMW iX3 G08"),
        ("SCAXZ8C00KU000001", "Rolls-Royce Dawn I"),
        ("SCA666D00HU000001", "Rolls-Royce Dawn I"),
        // Mercedes: letters as in the USA, and digits that position 7 divides.
        ("W1NKM8HB4PF000001", "Mercedes-Benz GLC X254"),
        ("W1KMJ4HB5RF000001", "Mercedes-Benz CLE C236"),
        ("W1KMK4HB5RF000001", "Mercedes-Benz CLE C236"),
        ("W1KFJ4HB5TF000001", "Mercedes-Benz CLA C178"),
        ("W1KFM4HB5TF000001", "Mercedes-Benz CLA C178"),
        ("W1N2M4HB5TF000001", "Mercedes-Benz GLC Electric I"),
        ("W1N2476871J000001", "Mercedes-Benz GLB X247"),
        ("WDC2049021F000001", "Mercedes-Benz GLK X204"),
        ("WDD2040021A100005", "Mercedes-Benz C-Klasse W204"),
        ("HESXR1C4XPS000001", "Smart #1 HX11"),
        ("W0L000051T5123456", "Opel Astra F"),
        ("W0LPE6EC4B1000001", "Opel Astra J"),
        // Honda: positions 4 to 6, the same code with another plant or year.
        ("SHHFK28809U000001", "Honda Civic VIII"),
        ("SHHFK2760EU000001", "Honda Civic IX"),
        ("SHSRE58507U000001", "Honda CR-V III"),
        ("SHSRE5870DU000001", "Honda CR-V IV"),
        ("JHMCL95805C000001", "Honda Accord VII"),
        ("JH4CL96805C000001", "Acura TSX I"),
        ("JHMGK5850GX000001", "Honda Jazz GK"),
        // Longer codes than those of the Adam, Zafira Tourer, Corsa and Vectra.
        ("W0L0MFF19Y5000001", "Opel Astra F"),
        ("W0L0MAP08C6000001", "Opel Adam I"),
        ("W0VPD5E10J8000001", "Opel Astra J"),
        ("W0VPD9E10J1000001", "Opel Zafira Tourer C"),
        ("W0L0SBF25Y4000001", "Opel Combo B"),
        ("W0L0SBF08Y4000001", "Opel Corsa B"),
        ("W0L0ZCF4841000001", "Opel Signum C"),
        ("W0L0ZCF6941000001", "Opel Vectra C"),
        ("1G0R86E40CU100001", "Opel Ampera I"),
        ("VF15RBF0A50000001", "Renault Clio IV"),
        ("VYSP0100000000001", "Renault 5 E-Tech I"),
        ("UU15SDAG550000001", "Dacia Sandero II"),
        ("KNAFC81BGR6000001", "Kia EV3 SV1"),
        // A Kia of a Hyundai plant and a Hyundai of a Kia plant.
        ("TMAEHB1CP9J000001", "Kia Venga YN"),
        ("U5YZU81BABL000001", "Hyundai ix35 LM"),
        ("NLHBM81CGMZ000001", "Hyundai Bayon BC3"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    for (vin, want) in [
        ("UU1DJF00550000001", "Jogger|Sandero"),
        ("UU1DJF01550000001", "Bigster|Duster"),
        ("VF1RHN00X70000001", "Austral|Espace|Rafale"),
        // Renault builds the Colt.
        ("VF1RJA00565000001", "Clio|Colt"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), true), "{vin}");
    }
    for (vin, want) in [
        ("SHSRE5870GU000009", "Honda CR-V IV"),
        ("SHSRE587070000009", "Honda CR-V III"),
        ("3MZBM646611123456", "Mazda 3 BM"),
        ("JMZNB18P201123456", "Mazda MX-5 NB"),
        // The Mazda 2 DY for Europe reads like an MX-5 at positions 4 and 5.
        ("JMZNB1WPJN1123456", "Mazda 2 DY"),
        ("SB1K93BE00E000001", "Toyota Corolla E210"),
        ("JF1ZN6L70H1000001", "Toyota GT86 ZN6"),
        ("3C4PFABB0CT000001", "Fiat Freemont I"),
        ("ZFA31200003000001", "Fiat Panda III"),
        ("ZAR94000007000001", "Alfa Romeo Giulietta 940"),
        ("KL1MF48D9BC100007", "Chevrolet Spark M300"),
        ("SALVA2BG8KH000001", "Land Rover Range Rover Evoque L538"),
        ("SALGA2EF1NA000001", "Land Rover Range Rover L405"),
        ("LSJW74090LZ000001", "MG ZS II"),
        ("TSMLYE21S00000001", "Suzuki Vitara LY"),
        ("JMBXDGG2WHZ000001", "Mitsubishi Outlander GF"),
        ("YS3FB45S041000001", "Saab 9-3 II"),
        // Position 10 and 11, year and plant, tell the cars of BYD apart.
        ("LGXCE4CB5N2000001", "BYD Atto 3 I"),
        ("L1NNSGHA0S0000001", "Xpeng G6 I"),
        ("KL3CD26RJ9B000001", "Holden Captiva CG"),
        ("3G0AXXEV5KL000001", "Holden Equinox EQ"),
        ("MMU147DK0EH000001", "Holden Colorado RG"),
        ("2CKDL63F076000001", "Pontiac Torrent I"),
        ("1B3EL46R05N000001", "Dodge Stratus II"),
        ("JTFHX02P100000001", "Toyota Hiace H200"),
        ("ZFA32300000000001", "Fiat Linea I"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // The maker code says Dodge and Subaru, the model does not.
    for (vin, brand) in [
        ("3C4PFABB0CT000001", "Fiat"),
        ("JF1ZN6L70H1000001", "Toyota"),
        ("KL1MF48D9BC100007", "Chevrolet"),
        ("3G0AXXEV5KL000001", "Holden"),
        // Has the maker code of Maxus.
        ("LSFJM11C0SA000001", "MG"),
    ] {
        assert_eq!(decode_vin(vin, 2026).brand, brand, "{vin}");
    }
    // Volvo: only where the check digit fits, per model year.
    let volvo = with_check_digit("YV4EH0KA0S1000001");
    assert_eq!(models_of(&volvo), ("Volvo EX90 I".to_string(), false));
}

/// Made up numbers after patterns counted in the registers of Ukraine, New
/// Zealand, Finland and the Netherlands.
#[test]
fn the_table_names_makers_the_registers_of_other_countries_count() {
    let _g = lock();
    for (vin, want) in [
        ("KPTG0B1FS9P000001", "SsangYong Rexton Y200"),
        ("KPBGA2AE1KP000001", "SsangYong Rexton Y400"),
        ("XWB4A11BD8A000001", "Daewoo Matiz (Uzbekistan) M150"),
        ("KMHCF31FPTU000001", "Hyundai Sonata Y3"),
        ("KMHCF35G01U000001", "Hyundai Accent LC"),
        ("KMHEU41MPCA000001", "Hyundai Sonata YF"),
        ("Z94CT41CAER000001", "Hyundai Accent IV"),
        ("KNADB2222T6000001", "Kia Avella I"),
        ("ZLA84000001000001", "Lancia Y I"),
        ("ZLA83500001000001", "Lancia Dedra I"),
        ("ZHWGE11T06L000001", "Lamborghini Gallardo I"),
        ("SDLDC4B00T0000001", "TVR Chimaera I"),
        ("SDLBA0400T0000001", "TVR Chimaera I"),
        ("SCFAD01A06G000001", "Aston Martin DB9 I"),
        ("SCCLMDTU0BH000001", "Lotus Evora I"),
        ("LNNBBDAT1RD000001", "Chery Tiggo 7 I"),
        ("LGWEF6A57MH000001", "Great Wall Haval H6 III"),
        ("JMB0NK9801J000001", "Mitsubishi Pajero Sport K90"),
    ] {
        assert_eq!(models_of(vin).0, want, "{vin}");
    }
    // The code stands for several models: all of them are offered.
    for (vin, want) in [
        ("PL1C97SRR1B000001", "Arena|Wira|Satria"),
        ("LVVDB21B1RD000001", "Tiggo 4|Tiggo 7|5"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), true), "{vin}");
    }
}

/// Made up numbers for models the catalog did not have before.
#[test]
fn the_table_names_the_models_new_in_the_catalog() {
    let _g = lock();
    for (vin, want) in [
        ("XWB4A11BDEA000001", "Daewoo Matiz (Uzbekistan) M150"),
        ("XWB5V31BDGA000001", "Chevrolet Lacetti (Uzbekistan) I"),
        ("LB37624S0BL000001", "Geely MK I"),
        ("LLV2A3A20CA000001", "Lifan 620 I"),
        ("LGWEF2A677B000001", "Great Wall Pegasus I"),
        ("JHMRC1840EC000001", "Honda Odyssey RC1 International"),
        ("JN1BAUJ31U0000001", "Nissan Teana J31"),
        ("MNTBBUC12U0000001", "Nissan Tiida C12"),
        ("JN1BAUY12U0000001", "Nissan Wingroad Y12"),
        ("JN1BAAN10U0000001", "Nissan Cherry N10"),
        ("JN1BAAY10U0000001", "Nissan Sunny Y10"),
        ("LFPH3ACC0B1000001", "FAW Bestune B50 I"),
        ("HGXB13A00PA000001", "Wuling Rongguang EV I"),
        ("YCMAXAEA300000001", "Mazda 121 Fiesta"),
        ("MM0UNY0W100000001", "Mazda B-Serie UN"),
        ("MM0UNY0W400000001", "Mazda BT-50 UN"),
        ("6FPAAAJGLW4K00001", "Ford Fairlane (Australia) I"),
        ("Z8T4DRFJVDM000001", "Peugeot 408 (China, Russia) I"),
        ("YV2N3A1C0MA000001", "Volvo Trucks NL I"),
        ("YV2B4B1A0XA000001", "Volvo Trucks NH I"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // The register counts several models behind the same code.
    for (vin, want) in [
        ("XWB4A11BD5A000001", "Matiz (Uzbekistan)|Matiz"),
        ("LGXC16DF0AL000001", "F3|G3"),
        ("LGWCA21709B000001", "Sailor|SoCool"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), true), "{vin}");
    }
}

/// Ram went on building the fourth generation as the 1500 Classic beside the
/// fifth one: the cab and drive code tells them apart, not the year.
#[test]
fn a_ram_1500_classic_is_not_the_new_one() {
    let _g = lock();
    for (vin, want) in [
        ("1C6RR7LT0HS000001", "Ram 1500 IV"),
        ("1C6RR7LT0KS000001", "Ram 1500 IV"),
        ("1C6RR6LT0MS000001", "Ram 1500 IV"),
        ("3C6JR6DT0KG000001", "Ram 1500 IV"),
        ("3C6RR7KT0MG000001", "Ram 1500 IV"),
        ("1C6RR7LT0PS000001", "Ram 1500 IV"),
        ("1C6RR6LT0RS000001", "Ram 1500 IV"),
        ("1C6SRFFT0KN000001", "Ram 1500 V"),
        ("1C6RREFT0MN000001", "Ram 1500 V"),
    ] {
        assert_eq!(models_of(&with_check_digit(vin)).0, want, "{vin}");
    }
    // Other codes that held for some model years only.
    for (vin, want) in [
        ("1G6DW52P0SR000001", "Cadillac Fleetwood II"),
        ("1G3HC52K0VH000001", "Oldsmobile Regency I"),
        ("1FMEU15H0TL000001", "Ford Bronco V"),
        ("1FMFU15L0VL000001", "Ford Expedition U43"),
    ] {
        assert_eq!(models_of(&with_check_digit(vin)).0, want, "{vin}");
    }
}

/// GM keeps its letters from one generation to the next, so the model year
/// decides, except where two generations were built side by side.
#[test]
fn gm_trucks_take_the_generation_of_their_year() {
    let _g = lock();
    for (vin, want) in [
        ("1GCEK19T0YE000001", "Chevrolet Silverado GMT800"),
        ("1GCHK29U06E000001", "Chevrolet Silverado GMT800"),
        ("2GCEK13M071000001", "Chevrolet Silverado GMT900"),
        ("1GCHK23K08F000001", "Chevrolet Silverado GMT900"),
        ("3GCUKREC0FG000001", "Chevrolet Silverado K2XX"),
        ("1GCUYDED0LZ000001", "Chevrolet Silverado T1XX"),
        // The old body went on as the Classic, told by the engine letter.
        ("2GCEK13Z071000001", "Chevrolet Silverado GMT800"),
        // The heavy one changed a year after the light one.
        ("3GCUKREC0EG000001", "Chevrolet Silverado K2XX"),
        ("1GC1KXC80EF000001", "Chevrolet Silverado GMT900"),
        ("1GCUYDED0KZ000001", "Chevrolet Silverado T1XX"),
        ("1GC1KTEY0KF000001", "Chevrolet Silverado K2XX"),
        ("2GTEK13M071000001", "GMC Sierra GMT900"),
        ("1GNSKBKC0FR000001", "Chevrolet Tahoe K2XX"),
        ("3GNFK16307G000001", "Chevrolet Suburban GMT900"),
    ] {
        assert_eq!(
            models_of(&with_check_digit(vin)),
            (want.to_string(), false),
            "{vin}"
        );
    }
}

/// Renaults from Colombia, Brazil, Argentina and Russia (issue 485), and the
/// first Mégane, Scénic and Logan from Europe.
#[test]
fn renaults_of_all_plants_are_named() {
    let _g = lock();
    for vin in [
        "9FBZZZZZ0AM000001",
        "8A1ZZZZZ08L000001",
        "93YZZZZZ0KJ000001",
    ] {
        let m = catalog::match_vin(&decode_vin(vin, 2026));
        assert_eq!(m.brand, "Renault", "{vin}");
        assert!(m.generation.is_none(), "{vin}");
    }
    for (vin, want) in [
        // The first nine characters and the year of the car in issue 485.
        ("9FBBSRALSAM000001", "Renault Sandero I"),
        ("9FBHSRA90KM000001", "Renault Duster I"),
        ("9FBLSRAH09M000001", "Renault Logan I"),
        ("93YRBB000NJ000001", "Renault Kwid I"),
        ("93Y9SR5A0KJ000001", "Renault Oroch I"),
        ("93YBB01106J000001", "Renault Clio II"),
        ("8A1BB8H107L000001", "Renault Clio II"),
        ("X7LLSRB1000000001", "Renault Logan I"),
        ("X7LBSRB1000000001", "Renault Sandero I"),
        ("X7LHSRH8000000001", "Renault Duster I"),
        ("X7L4SRAV000000001", "Renault Logan II"),
        ("UU1LSDAH000000001", "Dacia Logan I"),
        ("UU14SDA4000000001", "Dacia Logan II"),
        ("VF1LA0B0000000001", "Renault Mégane I"),
        ("VF1JA0B0000000001", "Renault Scénic I"),
        ("VF1B5610000000001", "Renault Laguna I"),
        ("VF1L5310000000001", "Renault 19 I"),
        ("1GT401EL0RU000001", "GMC Sierra EV I"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // Sold as Logan in Europe and as Symbol in South America.
    assert_eq!(
        models_of("9FB4SR9V0NM000001"),
        ("Logan|Symbol".to_string(), true)
    );
    // The register calls the saloon from Brazil Clio, others call it Symbol.
    assert_eq!(
        models_of("93YLB01106J000001"),
        ("Clio|Symbol".to_string(), true)
    );
}

/// Cars from Brazil, Argentina and Chile, and Chevrolets from Korea with the
/// letters of the export markets (none of them is a Cruze).
#[test]
fn cars_of_south_america_are_named() {
    let _g = lock();
    for (vin, want) in [
        ("9BWAB45U0GT000001", "Volkswagen Gol G5 to G8"),
        ("9BWDB45U0GT000001", "Volkswagen Voyage II"),
        ("9BWKB45U0GP000001", "Volkswagen Saveiro G5 and later"),
        ("9BWCH6CH0NP000001", "Volkswagen Taigo I"),
        ("9BGKS48U0JG000001", "Chevrolet Onix I"),
        ("9BGKT69V0JG000001", "Chevrolet Prisma II"),
        ("9BGSE19N0YC000001", "Chevrolet Corsa B"),
        ("8AGSE19N05R000001", "Chevrolet Classic (South America) I"),
        ("8AGSB08N05R000001", "Chevrolet Corsa B"),
        ("8GGTFRC10YA000001", "Chevrolet LUV TF"),
        ("9BD195A40H0000001", "Fiat Uno 327"),
        ("9BFZB55N0H8000001", "Ford EcoSport B515"),
        ("8AFAR23L0HJ000001", "Ford Ranger T6"),
        ("94DBCAN10KB000001", "Nissan Versa N17"),
        ("988611450HK000001", "Jeep Renegade BU"),
        ("9BR53ZEC058000001", "Toyota Corolla E120"),
        ("8AJFB8CD0K1000001", "Toyota Hilux AN120"),
        ("93HGH8870KZ000001", "Honda WR-V I"),
        ("8AD2AN6A06G000001", "Peugeot 206 (South America) I"),
        ("KL1JM5CE0EB000001", "Chevrolet Sonic T300"),
        ("KL1JJ5260AK000001", "Chevrolet Optra J200"),
        ("KL1JJ7C50JB000001", "Chevrolet Tracker (South America) II"),
        ("KL1CM6CD0CC000001", "Chevrolet Spark M300"),
        ("KL1MM6A00EC000001", "Chevrolet Spark M200 Export"),
        ("KL1PJ9DY0EK000001", "Chevrolet Orlando J309"),
        ("KL1PJ5C50CK000001", "Chevrolet Cruze J300"),
        ("KL1JF69E0AK000001", "Chevrolet Cruze J300"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // One code, sold by Fiat and by Ram.
    for (vin, want) in [
        ("9BD578950G0000001", "Strada|700"),
        ("988226400NK000001", "1000|Toro"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), true), "{vin}");
    }
}

/// Cars built in China, India, Thailand, Japan, Korea, Indonesia and Mexico for
/// markets outside of Europe.
#[test]
fn cars_of_asia_and_mexico_are_named() {
    let _g = lock();
    for (vin, want) in [
        ("LSGSA52M0DY000001", "Chevrolet Sail II"),
        ("LSGHD52H0KD000001", "Chevrolet Sail III"),
        ("LZWCCAGA0E6000001", "Chevrolet N300 I"),
        ("MA6CD6CD0JT000001", "Chevrolet Beat M300"),
        ("LSJW74U90LZ000001", "MG ZS II"),
        ("LSJZ14U60KS000001", "MG MG3 I"),
        ("MALA851C0HM000001", "Hyundai i10 IA"),
        ("MALB251C0NM000001", "Hyundai i10 AC3"),
        ("MF3PB81D0RJ000001", "Hyundai Creta SU2"),
        ("KNCSJX76AK7000001", "Kia Bongo PU"),
        ("3KPA24AB0KE000001", "Kia Rio YB"),
        ("MZBFC812BMN000001", "Kia Sonet QY"),
        ("MMBJJKL10JH000001", "Mitsubishi L200 KL"),
        ("3N6BD33B0JK000001", "Nissan Navara D23"),
        ("3N1EB31S0XK000001", "Nissan Tsuru B13"),
        ("3N8CP5HE0JL000001", "Nissan Kicks P15"),
        ("MA3WB52S0JA000001", "Suzuki Baleno EW"),
        ("MBHZC63S0NG000001", "Suzuki Swift AZ"),
        ("MA3FC31S0CA000001", "Suzuki Alto GF"),
        ("TSMYD21S0HM000001", "Suzuki Vitara LY"),
        ("MR2B29F30J1000001", "Toyota Yaris XP150"),
        ("JTMZD8EV0HJ000001", "Toyota RAV4 XA40"),
        ("LS4ASJ2E0JJ000001", "Changan CX70 I"),
        ("KNMC4C2H07P000001", "Renault Samsung SM3 I"),
        ("KNMA4C2B02P000001", "Renault Samsung SM5 I"),
        ("KNMAT2MT0GP000001", "Nissan Rogue T32"),
        ("LVZZU3P90NA000001", "DFSK Fengon 500 I"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // Cars for export keep a digit at position 7 after 2010. An old car with a
    // digit there stays an old one.
    assert_eq!(decode_vin("3N6BD33A5HK000001", 2026).model_year, 2017);
    assert_eq!(decode_vin("3KPA24AB0KE000001", 2026).model_year, 2019);
    assert_eq!(decode_vin("1FMDU34X8PU000001", 2026).model_year, 1993);
    assert_eq!(
        decode_vin(&with_check_digit("1N6HD16S0SC000001"), 2026).model_year,
        1995
    );
    // The catalog knows too few cars of Saipa to take the only one for it.
    assert_eq!(models_of("NAS000000P0000001").0, "");
    // One code for several models: all of them are offered. Rows that are not
    // sure are left out: the FJ Cruiser shares its code with the 4Runner.
    for vin in [
        "LVVDB11B0KD000001",
        "LSJA24U60LS000001",
        "LZWADAGA0LB000001",
    ] {
        assert!(models_of(vin).1, "{vin}");
    }
    assert_ne!(models_of("JTEBU4JR0E5000001").0, "Toyota 4Runner N280");
}

/// The American Kicks is the worldwide one and stands in the list once. The
/// Indian one is another car.
#[test]
fn the_nissan_kicks_is_listed_once() {
    let _g = lock();
    let kicks: Vec<_> = catalog::all()
        .iter()
        .filter(|g| (g.brand, g.model) == ("Nissan", "Kicks"))
        .collect();
    let names: Vec<&str> = kicks.iter().map(|g| g.generation).collect();
    assert_eq!(names, ["P15", "P16", "D15"]);
    // Sold in the USA with its recalls there.
    for g in &kicks[..2] {
        assert!(g.us_market && !g.sold_elsewhere, "{}", g.generation);
        assert!(
            !caruspex_vehicles::recalls::recalls_for(g, 2025).is_empty(),
            "{}",
            g.generation
        );
    }
    for (vin, want) in [
        ("3N1CP5CU0KL000001", "Nissan Kicks P15"),
        ("3N8AP6CA0SL000001", "Nissan Kicks P16"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
}

/// Cars from plants in North America for other markets: a digit at position 7
/// although they were built after 2010.
#[test]
fn export_cars_from_north_america_are_not_30_years_too_old() {
    let _g = lock();
    for (vin, year, model) in [
        ("1HGCR3600EA000001", 2014, "Honda Accord IX"),
        ("19XFB2550DE000001", 2013, "Honda Civic IX"),
        ("5FNYF4850BB000001", 2011, ""),
        ("3VVHP65N0JM000001", 2018, "Volkswagen Tiguan II"),
        ("3VWBB49M0DM000001", 2013, "Volkswagen Bora (Mexico) IV"),
        ("3N6PD23S0DK000001", 2013, ""),
        ("3N6AD33U0HK000001", 2017, "Nissan Navara D23"),
        ("56KMTA000K3000001", 2019, ""),
    ] {
        let vin = with_check_digit(vin);
        assert_eq!(decode_vin(&vin, 2026).model_years, [year], "{vin}");
        if !model.is_empty() {
            assert_eq!(models_of(&vin).0, model, "{vin}");
        }
    }
    // The same makers before 2001, and a digit as the year.
    for (vin, year) in [
        ("1HGCG5640YA000001", 2000),
        ("1HGCD5630TA000001", 1996),
        ("5FNRL1860YB000001", 2000),
        ("3VWSA29M0XM000001", 1999),
        ("3VWCC21C0YM000001", 2000),
        ("1HGCP26878A000001", 2008),
    ] {
        let vin = with_check_digit(vin);
        assert_eq!(decode_vin(&vin, 2026).model_years, [year], "{vin}");
    }
    // A trailer: the rule for position 7 is one for cars.
    let trailer = decode_vin(&with_check_digit("573FM3620G3000001"), 2026);
    assert_eq!(trailer.model_years, [2016, 1986]);
    // A quad: the only Polaris in the catalog is no guess for it.
    let quad = with_check_digit("4XASXE950FB000001");
    assert_eq!(models_of(&quad).0, "");
    for (vin, want) in [
        ("LEFADDE10P0000001", "JMC Yuhu I"),
        ("JMYXTGK00KZ000001", "Mitsubishi Eclipse Cross GK"),
        ("JTDBT923001000001", "Toyota Yaris XP90"),
    ] {
        assert_eq!(models_of(vin).0, want, "{vin}");
    }
}

/// Codes that stayed over several generations, or went to another model.
#[test]
fn a_code_kept_for_years_does_not_name_the_wrong_car() {
    let _g = lock();
    for (vin, want) in [
        ("1G2HX52K0T4000001", "Pontiac Bonneville 1992"),
        ("1G2HX54K014000001", "Pontiac Bonneville IX"),
        ("1G6KS52Y0TU000001", "Cadillac Seville IV"),
        ("1G6KS54Y01U000001", "Cadillac Seville V"),
        ("1G4CW52K0S1000001", "Buick Park Avenue I"),
        ("1G4CW52K0X4000001", "Buick Park Avenue II"),
        (
            "1HTKJPVK0PH000001",
            "Chevrolet Silverado 4500HD to 6500HD I",
        ),
        // The heavy duty trucks of 2027 keep T1XX.
        ("1GC4KNEY0VF000001", "Chevrolet Silverado T1XX"),
        ("1GT4UNEY0VF000001", "GMC Sierra T1XX"),
        // The electric Silverado is another truck.
        ("1GC10ZED0SU000001", "Chevrolet Silverado EV I"),
        ("1GC403ED0TU000001", "Chevrolet Silverado EV I"),
        ("4S2CK58V0S4000001", "Isuzu Rodeo I"),
        ("4S2CK58W0Y4000001", "Isuzu Rodeo UE"),
        ("1GCCS1440WK000001", "Chevrolet S-10 II"),
        ("1GCDT196058000001", "Chevrolet Colorado I"),
        ("1FTNX21L03E000001", "Ford F-250 Super Duty I"),
        ("1FT7W2BT0CE000001", "Ford F-250 Super Duty II"),
        ("1FT7W2BT0JE000001", "Ford F-250 Super Duty III"),
        ("1Y1SK5280YZ000001", "Chevrolet Prizm I"),
        ("KL1TD52605B000001", "Chevrolet Kalos T200"),
        ("KL1TD56608B000001", "Chevrolet Aveo T250"),
        ("JN1HJ01P0NT000001", "Nissan Maxima J30"),
        ("WVWMP7AN0HE000001", "Volkswagen Passat CC I"),
        // The seventh character of a Volvo is its body.
        ("YV140MEK0G2000001", "Volvo V60 I"),
        ("YV4940BZ0D1000001", "Volvo XC70 II"),
        ("7JRL12TL0RG000001", "Volvo S60 III"),
    ] {
        assert_eq!(
            models_of(&with_check_digit(vin)),
            (want.to_string(), false),
            "{vin}"
        );
    }
}

/// The only model the catalog has for a year says nothing where the maker
/// built many others.
#[test]
fn a_lone_catalog_entry_is_no_match_for_a_motorcycle_or_a_truck() {
    let _g = lock();
    for vin in [
        "SMTDAD740D0000001",
        "1HD1KB410DB000001",
        "1HTMMMML0PH000001",
        "UCYS0150000000001",
        "1XPBD49X0PD000001",
        "1G4GJ1170HP000001",
    ] {
        let m = catalog::match_vin(&decode_vin(vin, 2026));
        assert!(m.generation.is_none(), "{vin}");
        assert!(
            !m.alternatives
                .iter()
                .any(|g| g.model == "Acclaim" || g.model == "Dolomite"),
            "{vin}"
        );
    }
    // VF9 is shared by small makers, trailers among them. Positions 12 to 14
    // name Bugatti.
    assert_eq!(decode_vin("VF9SP3V34PM795001", 2026).brand, "Bugatti");
    assert_eq!(decode_vin("VF9SFS27000123001", 2026).brand, "");
}

#[test]
fn a_volvo_from_south_carolina_is_not_from_the_nineties() {
    let _g = lock();
    let v = decode_vin("7JRZSH7V0RG000001", 2026);
    assert_eq!(v.model_years, [2024]);
}

/// New models counted in the registers of Spain and Finland.
#[test]
fn the_table_names_the_new_models_of_2025_and_2026() {
    let _g = lock();
    for (vin, want) in [
        ("UA8D70FZ0S0000001", "Ebro S700 I"),
        ("LVUGTBCD0S0000001", "Omoda C7 I"),
        ("LFZ73AJ50S0000001", "Leapmotor T03 I"),
        ("VXFVJYHV0S0000001", "Fiat Scudo III"),
        ("VF1RFK000S0000001", "Renault Kangoo III"),
        ("VYF9AZ2C0R0000001", "Fiat Topolino I"),
        ("YAREDYHT000000001", "Toyota Proace City I"),
        ("YARVJYHV000000001", "Toyota Proace II"),
        ("XTA210430L0000001", "Lada 2104 Klassik"),
        ("VNVNFK000S0000001", "Nissan Townstar I"),
        ("KPT00A000S0000001", "SsangYong Torres J100"),
        ("2V4RW3D10AR000001", "Volkswagen Routan I"),
        ("W1A45339010000001", "Smart Fortwo 453"),
        ("WAUZZZG80T0000001", "Audi Q7 G8"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // One code, several models: all of them are offered.
    for (vin, want) in [
        ("LVUGTBHD0S0000001", "5|J7"),
        ("LNNBDDEH0S0000001", "9|J8"),
        ("LGXCF4CD0T0000001", "Atto 3|Sealion 7"),
        ("LGXCE4CB5P2000001", "Atto 3|Seal U"),
        ("LZYTMGCW0S1000001", "U12|U13"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), true), "{vin}");
    }
}

#[test]
fn a_volvo_for_europe_names_its_model_at_positions_4_and_5() {
    let _g = lock();
    for (vin, want) in [
        ("YV1XZ16K1S2000001", "Volvo XC40 I"),
        ("YV1UZ25V0K1000001", "Volvo XC60 II"),
        ("LYVUZ25V0N1000001", "Volvo XC60 II"),
        ("YV1BW84F0C1000001", "Volvo V70 III"),
        // Two series each: the year decides.
        ("YV1LS5502V2000001", "Volvo 850 I"),
        ("YV1LS5502W2000001", "Volvo S70 I"),
        ("YV1LW5502T2000001", "Volvo 850 I"),
        ("YV1LW5502X2000001", "Volvo V70 I"),
        // The same two letters: a Volvo and a Polestar.
        ("YV1VS1550X2000001", "Volvo S40 I"),
        ("LPSVSEDEEML000001", "Polestar Polestar 2 I"),
        ("YSMVSEDE0PL000001", "Polestar Polestar 2 I"),
        // Built in the Netherlands.
        ("XLBKC1550PC000001", "Volvo 440 I"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // 70 stands for the 740 and the 760.
    assert_eq!(
        models_of("YV1704850G1000001"),
        ("740|760".to_string(), true)
    );
    // MV was the V40 until 2019. In North America the letters mean something
    // else from 2010 on, which only counts with a check digit that fits.
    assert_eq!(models_of("YV1MV3600E2000001").0, "Volvo V40 II");
    assert_eq!(models_of("YV1MV36K0S2000001").0, "");
}

#[test]
fn trucks_of_volvo_and_daf_name_their_model() {
    let _g = lock();
    assert_eq!(models_of("YV2RT40A0KB000001").0, "Volvo Trucks FH FH4");
    assert_eq!(models_of("YV5RT40A0PA000001").0, "Volvo Trucks FH FH5");
    // FM and FMX carry the same letters.
    assert_eq!(models_of("YV2XG30G0HA000001"), ("FM|FMX".to_string(), true));
    // A DAF carries no year, and its letters stand further back.
    let daf = decode_vin("XLRTEH4300G000001", 2026);
    assert_eq!((daf.brand.as_str(), daf.model_year), ("DAF", 0));
    assert_eq!(models_of("XLRTEH4300G000001").0, "DAF XF Euro 6");
    assert_eq!(
        models_of("XLRTEF5300G000001"),
        ("XF|XG|XD".to_string(), true)
    );
}

/// Names are found however they are typed: without the accents they have in
/// the catalog, with accents as characters of their own, in wide letters, and
/// in the scripts of the languages the app speaks.
#[test]
fn search_reads_every_script() {
    let _guard = lock();
    for (query, want) in [
        ("tofas sahin", "Tofaş Şahin"),
        ("TOFAŞ DOĞAN", "Tofaş Doğan"),
        ("fiat doblo", "Fiat Dobl\u{f2}"),
        ("zuk", "Żuk "),
        ("s\u{30c}koda octavia", "Škoda Octavia"),
        ("İVECO DAİLY", "Iveco Daily"),
        ("ＢＭＷ　Ｘ５", "BMW X5"),
        ("Лада Нива", "Lada Niva"),
        ("ВАЗ 2107", "Lada 2107"),
        ("УАЗ Патриот", "UAZ Patriot"),
        ("Москвич 412", "Moskvich 412"),
        ("БМВ Х5", "BMW X5"),
        ("Ситроен С4", "Citroën C4"),
        ("ЗАЗ Таврия", "ZAZ 1102 Tavria"),
        ("газель", "GAZ Gazelle"),
        ("Тойота Королла", "Toyota Corolla"),
        ("Шкода Октавия", "Škoda Octavia"),
        ("Фольксваген Гольф", "Volkswagen Golf"),
        ("мерседес-бенц w203", "Mercedes-Benz C-Klasse"),
        ("宝马X5", "BMW X5"),
        ("大众汽车 golf", "Volkswagen Golf"),
        ("トヨタ プリウス", "Toyota "),
        ("현대 i30", "Hyundai i30"),
        ("مرسيدس w203", "Mercedes-Benz C-Klasse"),
        ("بي إم دبليو x٥", "BMW X5"),
        ("टोयोटा corolla", "Toyota Corolla"),
    ] {
        let found = catalog::search(query, 5);
        let first = found
            .first()
            .map(|g| format!("{} {}", g.brand, g.model))
            .unwrap_or_default();
        assert!(first.starts_with(want), "{query}: {first:?}");
    }
    // Nothing but signs nobody knows is no car.
    for query in ["…", "汽车", "½", "\u{301}"] {
        assert!(catalog::search(query, 5).is_empty(), "{query}");
    }
}

/// Models as they are written in China, Hong Kong and Taiwan.
#[test]
fn search_knows_chinese_names_of_models() {
    let _guard = lock();
    for (query, want) in [
        ("高尔夫", "Volkswagen Golf"),
        ("高爾夫", "Volkswagen Golf"),
        ("大众高尔夫", "Volkswagen Golf"),
        ("福斯 高爾夫 2015", "Volkswagen Golf"),
        ("一汽大众速腾", "Volkswagen Jetta"),
        ("2018款朗逸", "Volkswagen Lavida"),
        ("途观L", "Volkswagen Tiguan"),
        ("比亚迪秦", "BYD Qin"),
        ("比亞迪 漢", "BYD Han"),
        ("2022款 汉", "BYD Han"),
        ("比亚迪海豚", "BYD Dolphin"),
        ("元PLUS", "BYD Atto 3"),
        ("汉兰达", "Toyota Highlander"),
        ("漢蘭達", "Toyota Highlander"),
        ("广汽丰田凯美瑞", "Toyota Camry"),
        ("宏光MINI EV", "Wuling Hongguang Mini EV"),
        ("五菱宏光ＭＩＮＩＥＶ", "Wuling Hongguang Mini EV"),
        ("哈弗H6", "Great Wall Haval H6"),
        ("长城哈弗 H6", "Great Wall Haval H6"),
        ("奔腾B70", "FAW Bestune B70"),
        ("理想L9", "Li Auto L9"),
        ("问界M7", "Aito M7"),
        ("奔驰E级", "Mercedes-Benz E-Klasse"),
        ("宝马5系", "BMW 5er"),
        ("福特野马", "Ford Mustang"),
        ("华晨宝马X3", "BMW X3"),
        ("日产逍客", "Nissan Qashqai"),
        ("奇瑞瑞虎8", "Chery Tiggo 8"),
        ("別克君威", "Buick Regal"),
        ("本田雅閣", "Honda Accord"),
        ("一汽奔腾B70", "FAW Bestune B70"),
        ("大众捷达", "Volkswagen Jetta"),
        // Not the BYD Sealion, which has the same name.
        ("丰田海狮", "Toyota "),
    ] {
        let found = catalog::search(query, 5);
        let first = found
            .first()
            .map(|g| format!("{} {}", g.brand, g.model))
            .unwrap_or_default();
        assert!(first.starts_with(want), "{query}: {first:?}");
    }
    // The generation still counts behind a Chinese name.
    let fourth = catalog::search("golf 4", 1)[0];
    assert!(std::ptr::eq(catalog::search("高尔夫4", 1)[0], fourth));
    // One name, two cars: both are in the list, none twice.
    let found = catalog::search("野马", 5);
    for brand in ["Ford", "Yema"] {
        assert!(found.iter().any(|g| g.brand == brand), "{brand}");
    }
    let mut seen = std::collections::BTreeSet::new();
    let twice = |g: &&&_| !seen.insert(std::ptr::from_ref(**g));
    assert_eq!(found.iter().filter(twice).count(), 0);
}

/// The D22 pickup is called Terrano in Chile and came from Mexico there.
#[test]
fn the_pickup_named_terrano_is_known() {
    let _guard = lock();
    let found = catalog::search("nissan terrano pickup", 5)[0];
    assert_eq!(
        (
            found.model,
            found.generation,
            found.year_from,
            found.year_to
        ),
        ("Terrano Pickup", "D22", 1998, 2014)
    );
    for vin in ["3N6DD23T0CK000001", "3N6PD23Y0DK000001"] {
        assert_eq!(models_of(vin).0, "Nissan Terrano Pickup D22", "{vin}");
    }
    // The SUV of that name keeps its place.
    assert_eq!(
        catalog::search("nissan terrano 2000", 5)[0].generation,
        "R20"
    );
}

/// The Dongfeng 007 is the eπ 007 for export, one car and not two.
#[test]
fn the_dongfeng_007_is_listed_once() {
    let _guard = lock();
    for query in ["dongfeng 007", "dongfeng eπ 007", "dongfeng epi 007"] {
        let found = catalog::search(query, 5);
        assert_eq!(found.len(), 1, "{query}");
        assert_eq!(found[0].model, "007");
    }
}

/// Morris and AC are brands of their own: their names lead to their cars and
/// not to the Austin and the Shelby as well.
#[test]
fn names_of_british_brands_lead_to_their_own_cars() {
    let _guard = lock();
    for (query, brand) in [("morris marina", "Morris"), ("ac cobra", "AC")] {
        let found = catalog::search(query, 5);
        assert_eq!(found.len(), 1, "{query}");
        assert_eq!(found[0].brand, brand, "{query}");
    }
    for (query, brand) in [("austin marina", "Austin"), ("shelby cobra", "Shelby")] {
        assert_eq!(catalog::search(query, 5)[0].brand, brand, "{query}");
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
/// Ukraine asked for Euro 4 from 2014 on. Before that nobody documents the
/// socket of these cars, except where the engine met the class earlier.
#[test]
fn ukrainian_cars_promise_the_socket_only_where_it_is_documented() {
    for (brand, model, year, assumed) in [
        ("Bogdan", "2110", 2010, true),
        ("Bogdan", "2110", 2014, false),
        ("Bogdan", "2310", 2012, true),
        ("ZAZ", "Sens", 2010, true),
        ("ZAZ", "Sens", 2015, false),
        ("ZAZ", "Lanos", 2005, true),
        ("ZAZ", "Lanos", 2009, false),
        ("ZAZ", "Vida", 2012, false),
        ("ZAZ", "Forza", 2011, false),
    ] {
        let car = catalog::find_generation(brand, model, year).unwrap();
        assert_eq!(
            catalog::socket_assumed(car, year),
            assumed,
            "{brand} {model} {year}"
        );
    }
}

/// A note on early model years needs a year from which the socket is certain.
/// Cars of markets without a documented date are assumed all the time, cars
/// older than the duty only have what their maker built in.
#[test]
fn a_socket_is_certain_only_from_the_documented_year() {
    let _guard = lock();
    let find = |brand, model, year| catalog::find_generation(brand, model, year).unwrap();
    // Built with Euro 3 engines since 2008.
    let nexia = find("Chevrolet", "Nexia", 2005);
    assert!(catalog::socket_assumed(nexia, 2005));
    assert!(!catalog::socket_assumed(nexia, 2010));
    // Chile and Colombia: no date found.
    for (model, year) in [("Combo", 2010), ("Alto", 2002), ("Grand Vitara", 2012)] {
        let car = find("Chevrolet", model, year);
        assert!(catalog::socket_assumed(car, year), "{model}");
        assert!(car.note.de.is_empty(), "{model}");
    }
    // USA: from model year 1996 on, for small makers too.
    for (brand, model) in [("Eagle", "Summit"), ("Geo", "Tracker")] {
        let car = find(brand, model, 1996);
        assert_eq!(catalog::connector_for(car, 1995), Connector::Other);
        assert_eq!(catalog::connector_for(car, 1996), Connector::Obd2);
        assert!(!catalog::socket_assumed(car, 1996), "{brand} {model}");
    }
    let avanti = find("Avanti", "Avanti", 2002);
    assert_eq!(catalog::support_for(avanti, 2002, 0), ObdSupport::Full);
    assert!(avanti.note.de.is_empty());
}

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
fn an_old_porsche_is_not_taken_for_a_new_one() {
    let _g = lock();
    // The same keys at positions 7 and 8 came back after 30 years. The plant
    // and the characters behind it tell the cars apart.
    for (vin, want, year) in [
        ("WP0ZZZ92ZEN400001", "Porsche 924 I", 1984),
        ("WP0ZZZ92ZES840001", "Porsche 928 I", 1984),
        ("WP0ZZZ95ZGN140001", "Porsche 944 I", 1986),
        ("WP0ZZZ91ZES100001", "Porsche 911 G-Modell", 1984),
        ("WP0ZZZ99ZTS310001", "Porsche 911 993", 1996),
        ("WP0ZZZ99ZTS210001", "Porsche 911 992", 2026),
        ("WP0ZZZ96ZNS800001", "Porsche 968 I", 1992),
        ("WP0ZZZ96ZNS400001", "Porsche 911 964", 1992),
        ("WP0ZZZ98Z8U720001", "Porsche Boxster 987", 2008),
        ("WP0ZZZ98Z8U750001", "Porsche Cayman 987c", 2008),
        ("WP1ZZZ92ZEL400001", "Porsche Cayenne 92A", 2014),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
        assert_eq!(decode_vin(vin, 2026).model_year, year, "{vin}");
    }
    // Many papers have the letter O instead of the zero.
    let typed = decode_vin("WPOZZZ99ZTS310001", 2026);
    assert!(typed.valid, "{:?}", typed.problems);
    assert_eq!(typed.vin, "WP0ZZZ99ZTS310001");
    // Any other O is still pointed out.
    assert!(!decode_vin("WPOZZZ99ZTS31OOO1", 2026).valid);
}

#[test]
fn a_subaru_that_another_maker_built_is_a_subaru() {
    let _g = lock();
    for (vin, want) in [
        ("JDAM300F001000001", "Subaru Justy IV"),
        ("TSMNHY21S00500001", "Subaru Justy III"),
        ("JF1BC5LJ3SB000001", "Subaru Legacy BC"),
        ("JF1BCBBE0TG000001", "Subaru Uncharted I"),
        ("JF1AC4AY0AB000001", "Subaru Leone III"),
        ("JF1AGDHC0TG000001", "Subaru E-Outback I"),
        ("JF1GRFKH3AG000001", "Subaru Impreza WRX GR"),
    ] {
        assert_eq!(models_of(vin), (want.to_string(), false), "{vin}");
    }
    // The Sirion has the same numbers but for the last letter of its type.
    assert_eq!(decode_vin("JDAM301S001000001", 2026).brand, "");
    // The Trezia and the Verso-S cannot be told apart.
    let twins = decode_vin("JTDKC3C3001000001", 2026);
    assert_eq!(twins.brand, "");
    assert_eq!(twins.brand_candidates.len(), 2);
    assert_eq!(
        models_of("JTDKC3C3001000001"),
        ("Verso-S|Trezia".to_string(), true)
    );
    // Before 1995 position 10 mostly holds something else.
    assert_eq!(decode_vin("JF1GC5LJ3PB000001", 2026).model_year, 0);
}

#[test]
fn isuzu_writes_the_type_into_the_vin() {
    let _g = lock();
    assert_eq!(models_of("MPATFS85JFT000001").0, "Isuzu D-Max II");
    assert_eq!(models_of("MPATFS86J8T000001").0, "Isuzu D-Max I");
    assert_eq!(models_of("MPATFS40JLT000001").0, "Isuzu D-Max III");
    // 87 stands for the second until 2020 and for the third after that.
    assert_eq!(models_of("MPATFS87JKT000001").0, "Isuzu D-Max II");
    assert_eq!(models_of("MPATFS87JPT000001").0, "Isuzu D-Max III");
    assert_eq!(models_of("MPAUCS85GHT000001").0, "Isuzu MU-X RF");
    // Trucks: position 10 is no model year, but it is in those for the USA.
    assert_eq!(decode_vin("JAANLR85HF7100001", 2026).model_year, 0);
    assert_eq!(decode_vin("JALFRR90HF7000001", 2026).model_year, 0);
    assert_eq!(
        decode_vin(&with_check_digit("JALB4B14027000001"), 2026).model_year,
        2002
    );
}

#[test]
fn mg_saab_mazda_and_the_young_makers_name_their_models() {
    let _g = lock();
    for (vin, want) in [
        ("SDPRDWBZ88D000001", "MG TF I"),
        ("YS3AL35L5R7000001", "Saab 900 I"),
        ("YS3DD35B5V2000001", "Saab 900 II"),
        ("YS3DD35B5X2000001", "Saab 9-3 I"),
        ("YS3FB49S431000001", "Saab 9-3 II"),
        ("LVRHDAEDXMN000001", "Mazda CX-30 EV (China) DM"),
        ("JM7GG34F761000001", "Mazda 6 GG"),
        ("SFZRE11B3B3000001", "Tesla Roadster I"),
    ] {
        assert_eq!(models_of(vin).0, want, "{vin}");
    }
    assert_eq!(decode_vin("JM7GG34F761000001", 2026).model_year, 2006);
    // A Metro of the eighties has no year at position 10.
    let metro = decode_vin("SAXXFWNA1AD000001", 2026);
    assert_eq!(metro.model_year, 0);
    assert!(metro.brand_candidates.iter().any(|b| b == "MG"));
    // Tesla exists since 2008, so the letter stands for one year only.
    assert_eq!(decode_vin("LRW3E7EK0NC000001", 2026).model_years, [2022]);
    for (start, want) in [
        ("7FCTGAAA0PN000001", "Rivian R1T I"),
        ("7PDSGABA0PN000001", "Rivian R1S I"),
    ] {
        assert_eq!(models_of(&with_check_digit(start)).0, want);
    }
}

#[test]
fn a_tesla_names_its_generation() {
    let _g = lock();
    for (vin, want) in [
        // Position 10 up to P the first Model 3, from R on the Highland.
        ("LRW3F7FA0PC000001", "Tesla Model 3 I"),
        ("LRW3F7FA0RC000001", "Tesla Model 3 Highland"),
        // Position 8 tells the Model S and X of 2021 apart.
        ("5YJSA7E20MF000001", "Tesla Model S I"),
        ("5YJSA7E50MF000001", "Tesla Model S 2021"),
        ("7SAXCDE50PF000001", "Tesla Model X 2021"),
        ("XP7YGCES0RB000001", "Tesla Model Y I"),
        ("XP7YGCES0TB000001", "Tesla Model Y Juniper"),
        ("LRWYGCFJ0SC000001", "Tesla Model Y Juniper"),
        // The change came in the middle of model year 2025.
        ("XP7YGCES0SB000001", "Model Y|Model Y"),
        // The long one has the same characters as the normal one.
        ("LRWYHCEK0TC000001", "Model Y|Model Y L"),
    ] {
        assert_eq!(models_of(vin).0, want, "{vin}");
    }
}

#[test]
fn trucks_of_isuzu_and_cars_of_austin_rover_name_their_model() {
    let _g = lock();
    assert_eq!(models_of("JAANPR66PV7100001").0, "Isuzu Elf V");
    assert_eq!(models_of("JAANLR85EE7100001").0, "Isuzu Elf VI");
    assert_eq!(models_of("JALFRR34L77000001").0, "Isuzu Forward V");
    assert_eq!(models_of("SAXXFWND7AB100001").0, "MG Metro I");
    // Austin and MG have the same number.
    assert_eq!(models_of("SAXXFYWD7AB100001").0, "Metro|Metro");
}

#[test]
fn the_factories_of_stellantis_that_started_late_have_one_year_only() {
    let _g = lock();
    // A digit at position 7 does not mean "before 2010" in these.
    assert_eq!(decode_vin("1C4BU0000HP000000", 2026).model_years, [2017]);
    assert_eq!(decode_vin("VYENJ5E40T5000001", 2026).model_years, [2026]);
    assert_eq!(models_of("VYENJ5E40T5000001").0, "Jeep Compass III");
    assert_eq!(models_of("VYCUPHNE5S4000001").0, "Lancia Ypsilon IV");
}

#[test]
fn cars_of_another_maker_do_not_get_the_codes_of_the_badge() {
    for (brand, model, generation, other) in [
        // The own Justy, Rex, Stella, Pleo and Sambar before, the others after.
        ("Subaru", "Justy", "KAD", false),
        ("Subaru", "Justy", "III", true),
        ("Subaru", "Justy (Japan)", "M900", true),
        ("Subaru", "Rex", "III", false),
        ("Subaru", "Rex", "IV", true),
        ("Subaru", "Pleo", "I", false),
        ("Subaru", "Pleo Plus", "LA300", true),
        ("Subaru", "Leone", "III", false),
        ("Subaru", "Leone Van", "Y10", true),
        ("Mazda", "Carol", "KPDA", false),
        ("Mazda", "Carol", "HB25/35", true),
        ("Mazda", "Titan", "WH/SY", false),
        ("Mazda", "Titan", "VII", true),
        ("Mazda", "BT-50", "UN", false),
        ("Mazda", "BT-50", "TF", true),
        ("Mazda", "121", "DB", false),
        ("Mazda", "121", "Fiesta", true),
        // The first Mighty is a Mitsubishi Canter.
        ("Hyundai", "Mighty", "F24", true),
        ("Hyundai", "Mighty", "WT1", false),
        ("MG", "Comet EV", "I", true),
        ("MG", "Hector Tomahawk", "I", true),
        ("Dodge", "Attitude (Mexico)", "III (A10)", true),
        ("Dodge", "Journey", "I", false),
        ("Dodge", "Journey (Mexico)", "II", true),
        ("Chrysler", "Ypsilon", "I", true),
        ("Chrysler", "Crossfire", "I", true),
        ("Lancia", "Delta", "III", false),
        ("Lancia", "Thema", "II", true),
        ("Ram", "700", "II", true),
        ("Ram", "1500", "V", false),
        // The Vauxhall from Australia, the Bedford from Isuzu.
        ("Vauxhall", "Monaro", "I", true),
        ("Vauxhall", "VXR8", "I", true),
        ("Holden", "Monaro", "V2/VZ", false),
        ("Bedford", "Midi", "I", true),
        // Own and foreign generations under one name.
        ("Honda", "Crossroad", "LJ", true),
        ("Honda", "Crossroad", "RT1", false),
        ("Honda", "Jazz (Japan)", "UCS69", true),
        ("Honda", "Jazz", "GD", false),
        ("Ford", "Ka", "II", true),
        ("Ford", "Ka (South America)", "II", false),
        ("Ford", "Galaxy", "I", true),
        ("Ford", "Galaxy", "II", false),
        ("Nissan", "Atlas", "H43", true),
        ("Nissan", "Atlas", "F24", false),
        ("Toyota", "Supra", "A80", false),
        ("Toyota", "Supra", "A90", true),
        // Named by the sources of the family's own list, so they keep it.
        ("Acura", "ZDX", "II", false),
        ("Honda", "Prologue", "I", false),
        ("Toyota", "GR86", "ZN8", false),
        ("Dodge", "Hornet", "I", false),
        ("Ram", "ProMaster City", "I", false),
        ("Infiniti", "Q30", "H15", false),
    ] {
        let g = catalog::all()
            .iter()
            .find(|g| g.brand == brand && g.model == model && g.generation == generation)
            .unwrap_or_else(|| panic!("{brand} {model} {generation} is not in the catalog"));
        assert_eq!(
            catalog::code_brand(g),
            if other { "" } else { brand },
            "{brand} {model} {generation}"
        );
    }
    // Volvo's estates and the C40 are models of their own now, still Volvos.
    for model in ["V60", "V50", "V90", "XC70", "C40"] {
        let g = catalog::generations("Volvo", model)[0];
        assert_eq!(catalog::code_brand(g), "Volvo", "{model}");
    }
}

#[test]
fn versions_are_found_under_their_model() {
    // Names of data/search_names.csv: the VIN of an RS 6 says A6 as well.
    for (query, model, generation) in [
        ("RS6", "A6", "C5"),
        ("audi rs 6 2009", "A6", "C6"),
        ("golf 5 gti", "Golf", "V"),
        ("rs4 b7", "A4", "B7"),
        ("octavia rs 2021", "Octavia", "IV"),
        ("beetle cabrio 2013", "Beetle", "II"),
        ("beetle convertible 2005", "New Beetle Cabriolet", "I"),
    ] {
        let g = catalog::search(query, 5)[0];
        assert_eq!((g.model, g.generation), (model, generation), "{query}");
    }
    let all: Vec<_> = catalog::search("rs6", 4)
        .iter()
        .map(|g| g.generation)
        .collect();
    assert_eq!(all, ["C5", "C6", "C7", "C8"]);
}
