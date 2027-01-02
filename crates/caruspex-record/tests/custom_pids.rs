// Custom values: the Torque CSV format, the equation evaluator, reading
// through the adapter (demo car and recorded answers of real cars) and the
// built-in packs (tests/test_custom_pids.cpp).
//
// The recorded answers of the Kona, the Leaf and the Zoe are test cases of
// OBDb (github.com/OBDb, tests/test_cases), taken from real cars; the
// expected numbers are the ones OBDb lists for them. So the packs are checked
// against an independent decoder, not against themselves. Like all OBDb data
// these test cases are under CC BY-SA 4.0 (data/obdb/LICENSE), not under the
// MIT licence of the code around them.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use caruspex_data::pids::{PidCategory, live_key, pid_categories, pid_category_name};
use caruspex_demo::{DemoOptions, DemoTransport};
use caruspex_i18n::{Language, set_language};
use caruspex_link::Elm327;
use caruspex_net::can_signals::{
    can_signal_text, decode_can_signal, parse_can_signal, parse_can_signals, parse_monitor_request,
};
use caruspex_protocols::Obd2;
use caruspex_record::{
    AddressBytes, CustomPid, CustomPidReader, EquationState, PACK_KEY_BASE, Sources,
    TorqueEquation, USER_KEY_BASE, UnitAnswer, ambiguities, built_in_packs, built_in_pid,
    car_packs_for, equation_sources, is_custom_key, listen_pack_cars, listen_packs_for,
    odometer_values, pack_category, pack_listens, pack_names, pack_names_cars, pack_pids,
    pack_title, pack_values_en, packs_for_model, parse_request_hex, parse_torque_csv, read_custom,
    values_by_unit, write_torque_csv,
};

use common::{
    DemoRig, InterceptTransport, ScriptCar, answer, approx, german, language, sent_commands,
};

fn eval(equation: &str, data: &[u8]) -> f64 {
    let eq = TorqueEquation::new(equation);
    assert!(eq.ok(), "{equation}: {}", eq.error());
    match eq.evaluate(data) {
        Ok(v) => v,
        Err(e) => panic!("{equation}: {e}"),
    }
}

fn parses(equation: &str) -> bool {
    TorqueEquation::new(equation).ok()
}

// Recorded by OBDb on a 2020 Kona Electric (test_cases/2020).
const KONA_0101: [&str; 9] = [
    "7EC103E620101FFF7E7",
    "7EC21FF490000000080",
    "7EC2200000DD9090908",
    "7EC23080908000007B4",
    "7EC2402B40100007E00",
    "7EC2500DB540000D915",
    "7EC260000525900004F",
    "7EC2757007B02130000",
    "7EC2800000000000BB8",
];
const KONA_0105: [&str; 7] = [
    "7EC102E620105003FFF",
    "7EC2190000000000000",
    "7EC220000077E000041",
    "7EC238C3E7800006407",
    "7EC244B03E032003137",
    "7EC254B0000B4B40000",
    "7EC260900000000AAAA",
];
// A 2013 Leaf (test_cases/2013 and 2015).
const LEAF_2101: [&str; 6] = [
    "7BB1029610100000012",
    "7BB210289FFFFFDE0FF",
    "7BB22FFFFFF0D5A2AF8",
    "7BB23968F381C038B00",
    "7BB24601D46000B9B35",
    "7BB2500081340800001",
];
const LEAF_2161: [&str; 2] = ["7BB100C6161140F1C9A", "7BB21FF1CA41C9A03FF"];
// A 2017 Zoe (test_cases/2017).
const ZOE_3203: [&str; 1] = ["7EC0562320302A2AAAA"];
const ZOE_3204: [&str; 1] = ["7EC056232047DEAAAAA"];

/// Reads a pack in English and returns name -> value of everything read.
fn read_pack(elm: &mut Elm327, pack: &str) -> (BTreeMap<String, f64>, Vec<String>) {
    set_language(Language::English);
    let pids = pack_pids(pack);
    let mut out = BTreeMap::new();
    let mut failures = Vec::new();
    {
        let mut reader = CustomPidReader::new(elm);
        let readings = reader.read_all(&pids);
        assert_eq!(readings.len(), pids.len());
        for (pid, reading) in pids.iter().zip(&readings) {
            if reading.ok {
                assert_eq!(reading.value.key, pid.key);
                assert_eq!(reading.value.name, pid.name);
                out.insert(pid.name.clone(), reading.value.value);
            } else {
                failures.push(format!("{}: {}", pid.name, reading.error));
            }
        }
    }
    set_language(Language::German);
    (out, failures)
}

// ---------------------------------------------------------------------------
// Equations
// ---------------------------------------------------------------------------

#[test]
fn equations_arithmetic_precedence_and_bytes() {
    let _lang = german();
    let d = [0x12, 0x34, 0xFF, 0x80, 0x7F, 0x00, 0x05];
    assert_eq!(eval("2+3*4", &d), 14.0);
    assert_eq!(eval("(2+3)*4", &d), 20.0);
    assert_eq!(eval("10-4-3", &d), 3.0);
    assert!(approx(eval("100/10/4", &d), 2.5));
    assert_eq!(eval("-A+5", &d), -f64::from(0x12) + 5.0);
    assert_eq!(eval("--3", &d), 3.0);
    assert_eq!(eval("2*-3", &d), -6.0);
    assert_eq!(eval("+4", &d), 4.0);
    assert_eq!(eval(" 1.5 * 2 ", &d), 3.0);
    assert_eq!(eval(".25*4", &d), 1.0);
    assert_eq!(eval("A", &d), f64::from(0x12));
    assert_eq!(eval("b", &d), f64::from(0x34)); // case does not matter
    assert_eq!(eval("G", &d), 5.0);
    assert_eq!(eval("(A*256)+B", &d), f64::from(0x1234));
    assert_eq!(
        eval("A*256+B/4", &d),
        f64::from(0x12) * 256.0 + f64::from(0x34) / 4.0
    );
}

#[test]
fn equations_byte_names_beyond_z() {
    let _lang = german();
    assert_eq!(TorqueEquation::byte_index("A"), Some(0));
    assert_eq!(TorqueEquation::byte_index("Z"), Some(25));
    assert_eq!(TorqueEquation::byte_index("AA"), Some(26));
    assert_eq!(TorqueEquation::byte_index("ab"), Some(27));
    assert_eq!(TorqueEquation::byte_index("AZ"), Some(51));
    assert_eq!(TorqueEquation::byte_index("BA"), Some(52));
    assert_eq!(TorqueEquation::byte_index("BV"), Some(73));
    assert_eq!(TorqueEquation::byte_index("ZZ"), Some(701));
    assert_eq!(TorqueEquation::byte_index("ABC"), None);
    assert_eq!(TorqueEquation::byte_index("A1"), None);
    assert_eq!(TorqueEquation::byte_index(""), None);

    let mut d = [0u8; 80];
    d[26] = 7;
    d[52] = 9;
    d[73] = 50;
    assert_eq!(eval("AA", &d), 7.0);
    assert_eq!(eval("ba", &d), 9.0);
    assert_eq!(eval("BV-40", &d), 10.0);
    assert_eq!(TorqueEquation::new("BV-40").bytes_needed(), 74);
    assert_eq!(TorqueEquation::new("A+C").bytes_needed(), 3);
    assert_eq!(TorqueEquation::new("12").bytes_needed(), 0);
}

#[test]
fn equations_shifts_as_the_ev_lists_write_them() {
    let _lang = german();
    let d = [0x01, 0x02, 0x03, 0x04, 0xF0];
    assert_eq!(eval("(A<8)+B", &d), f64::from(0x0102));
    assert!(approx(
        eval("((A<24)+(B<16)+(C<8)+D)/10", &d),
        f64::from(0x0102_0304) / 10.0
    ));
    assert_eq!(eval("E>4", &d), f64::from(0x0F));
    // Shifts bind weaker than + and -, as in C.
    assert_eq!(eval("A<8+B", &d), f64::from(1 << 10));
    assert_eq!(eval("(0-16)>2", &d), -4.0); // arithmetic right shift
    assert_eq!(eval("2.9<1", &d), 4.0); // the fraction is dropped first
    assert!(approx(eval("(E<24)<8", &d), 4026531840.0 * 256.0));
}

#[test]
fn equations_signed_and_the_integer_functions() {
    let _lang = german();
    let d = [0xFF, 0x80, 0x7F, 0x00, 0xFF, 0x38, 0x9C];
    assert_eq!(eval("Signed(A)", &d), -1.0);
    assert_eq!(eval("SIGNED(B)", &d), -128.0);
    assert_eq!(eval("signed(C)", &d), 127.0);
    assert_eq!(eval("SIGNED8(D)", &d), 0.0);
    // The current of the Hyundai/Kia BMS: signed high byte times 256 plus
    // the low byte.
    assert!(approx(eval("((Signed(A)*256)+G)/10", &d), -10.0));
    assert_eq!(eval("INT16(E:F)", &d), f64::from(0xFF38));
    assert_eq!(eval("SIGNED16(INT16(E:F))", &d), -200.0);
    assert_eq!(eval("SIGNED16(INT16(E,F))", &d), -200.0); // comma as separator too
    assert_eq!(eval("INT24(A:B:C)", &d), f64::from(0xFF807F));
    assert_eq!(
        eval("SIGNED24(INT24(A:B:C))", &d),
        f64::from(0xFF807F) - 16777216.0
    );
    assert!(approx(eval("INT32(A:B:C:D)", &d), 4286611200.0));
    assert!(approx(
        eval("SIGNED32(INT32(A:B:C:D))", &d),
        4286611200.0 - 4294967296.0
    ));
    assert_eq!(eval("MIN(A:C)", &d), f64::from(0x7F));
    assert_eq!(eval("MAX(A:C)", &d), f64::from(0xFF));
    assert_eq!(eval("ABS(0-5)", &d), 5.0);
    assert_eq!(eval("INT(7/2)", &d), 3.0);
    assert_eq!(eval("INT(0-7/2)", &d), -3.0);
}

#[test]
fn equations_bit_access() {
    let _lang = german();
    let d = [0x80, 0x01, 0x28];
    assert_eq!(eval("{A:7}", &d), 1.0);
    assert_eq!(eval("{A:6}", &d), 0.0);
    assert_eq!(eval("{b:0}", &d), 1.0);
    assert_eq!(eval("{C:3}+{C:5}", &d), 2.0);
    assert_eq!(eval("BIT(C:5)", &d), 1.0);
    assert_eq!(eval("BIT(C:4)", &d), 0.0);
    assert_eq!(eval("BIT((A<8)+B:15)", &d), 1.0);
    // Generalized brace bit-extract accepts expressions for both value and bit.
    assert_eq!(eval("{(A*256+B):15}", &d), 1.0);
    assert_eq!(eval("{(A*256+B):0}", &d), 1.0);
    assert_eq!(eval("{(A*256+B):1}", &d), 0.0);
    assert_eq!(eval("{1:0}", &[]), 1.0);
    assert_eq!(eval("{1:2}", &[]), 0.0);
    assert_eq!(eval("{C:B+4}", &d), 1.0); // B=1 -> bit 5 of 0x28 is 1
    assert_eq!(eval("{C:B+3}", &d), 0.0); // bit 4 of 0x28 is 0
}

#[test]
fn equations_errors_instead_of_crashes() {
    let _lang = german();
    for bad in [
        "",
        "   ",
        "A+",
        "(A",
        "A)",
        "A B",
        "2A",
        "foo(A)",
        "ABC",
        "1.2.3",
        "val{}",
        "val{000_Battery Current",
        "[]",
        "[0G]",
        "BARO(1)",
        "{A}",
        "{A:}",
        "{:1}",
        "{A:1",
        "MIN(A)",
        "SIGNED(A:B)",
        "A*/B",
        "#",
        "A=B",
        "INT16(A:B",
    ] {
        let eq = TorqueEquation::new(bad);
        assert!(!eq.ok(), "{bad}");
        assert!(!eq.error().is_empty(), "{bad}");
        let error = eq.evaluate(&[1, 2, 3]).unwrap_err();
        assert!(!error.is_empty(), "{bad}");
    }
    // Nesting deep enough to hurt a naive parser.
    assert!(!parses(&format!(
        "{}A{}",
        "(".repeat(5000),
        ")".repeat(5000)
    )));
    assert!(!parses(&format!("{}A", "-".repeat(5000))));
    assert!(parses(&format!("{}A{}", "(".repeat(20), ")".repeat(20))));

    let error = TorqueEquation::new("A/B").evaluate(&[5, 0]).unwrap_err();
    assert!(error.contains("null")); // German: "Division durch null."

    set_language(Language::English);
    let error = TorqueEquation::new("A/(B-B)")
        .evaluate(&[5, 3])
        .unwrap_err();
    assert_eq!(error, "Division by zero.");
    let error = TorqueEquation::new("((AA<8)+AB)/10")
        .evaluate(&[1, 2, 3])
        .unwrap_err();
    assert!(error.contains("AA"));
    assert!(error.contains("3 data bytes"));
    assert!(
        !TorqueEquation::new("A<70")
            .evaluate(&[1])
            .unwrap_err()
            .is_empty()
    );
    assert!(TorqueEquation::new("BIT(A:0-1)").evaluate(&[1]).is_err());
    assert!(TorqueEquation::new("{A:0-1}").evaluate(&[1]).is_err());
    assert!(TorqueEquation::new("{A:70}").evaluate(&[1]).is_err());
    assert!(
        TorqueEquation::new("10000000000*10000000000<1")
            .evaluate(&[])
            .is_err()
    );
    // val{...} parses, but has no value without the other values of a round.
    let named = TorqueEquation::new("val{x}");
    assert!(named.ok(), "{}", named.error());
    assert!(named.uses_references());
    assert!(named.evaluate(&[1]).is_err());
}

#[test]
fn equations_parse_once_evaluate_many_times() {
    let _lang = german();
    let eq = TorqueEquation::new("((Signed(K)*256)+L)/10");
    let copy = eq.clone(); // copies share the parsed form
    let mut d = [0u8; 12];
    let mut raw = -300;
    while raw <= 300 {
        let u = (raw & 0xFFFF) as u32;
        d[10] = (u >> 8) as u8;
        d[11] = (u & 0xFF) as u8;
        let value = copy.evaluate(&d).unwrap();
        assert!(approx(value, f64::from(raw) / 10.0));
        raw += 7;
    }
    assert_eq!(eq.text(), "((Signed(K)*256)+L)/10");
}

#[test]
fn equations_bitwise_and_or_and_power() {
    let _lang = german();
    let d = [0x5D, 0xF3, 0x07, 0x02];
    // Renault lists: (A&7), ((A>5)&7), masks of 32-bit values.
    assert_eq!(eval("(A&7)", &d), 5.0);
    assert_eq!(eval("((A>5)&7)", &d), 2.0);
    assert_eq!(eval("(A>5)&7", &d), 2.0);
    assert_eq!(eval("((B>6)&1023)*0.019", &d), 3.0 * 0.019);
    assert_eq!(
        eval("0.01*((A*16777216+B*65536+C*256+D)&268435455)", &d),
        0.01 * 234030850.0
    );
    assert_eq!(eval("A|2", &d), 95.0);
    assert_eq!(eval("A&B|1", &d), 81.0);
    // '&' binds looser than the shifts and than '+' and '*', as observed in Torque.
    assert_eq!(eval("A&3>1", &d), 1.0);
    assert_eq!(eval("1+2&2", &d), 2.0);
    assert_eq!(eval("6&3*2", &d), 6.0);
    // Operands are truncated toward zero, negative ones keep two's complement.
    assert_eq!(eval("(0-1)&255", &d), 255.0);
    assert_eq!(eval("7.9&3", &d), 3.0);
    assert_eq!(eval("(0-6)|3", &d), -5.0);

    // VW e-Up: ((A*(2^24))+(B*(2^16))+(C*(2^8))+D)
    assert_eq!(
        eval("((A*(2^24))+(B*(2^16))+(C*(2^8))+D)/549.3164", &d),
        f64::from(0x5DF3_0702) / 549.3164
    );
    assert_eq!(eval("2^10", &d), 1024.0);
    assert_eq!(eval("2^3^2", &d), 512.0); // right-associative
    // '^' binds loosest of all, as observed by trying equations in Torque,
    // and a leading minus belongs to the left operand.
    assert_eq!(eval("2*3^2", &d), 36.0);
    assert_eq!(eval("2^3*2", &d), 64.0);
    assert_eq!(eval("-2^2", &d), 4.0);
    assert_eq!(eval("4^-1", &d), 0.25);
    assert_eq!(eval("2^2&3", &d), 4.0); // '^' looser than '&'
    // A power that is not a real number is an error, not a NaN value.
    assert!(TorqueEquation::new("(-8)^0.5").evaluate(&d).is_err());
    assert!(!parses("2^"));
    assert!(!parses("A&"));
}

#[test]
fn equations_lookup_tables_as_torque_reads_them() {
    let _lang = german();
    // Numeric results.
    let table = "LOOKUP(A::1=0:4=1:6=2)";
    assert_eq!(eval(table, &[1]), 0.0);
    assert_eq!(eval(table, &[4]), 1.0);
    assert_eq!(eval(table, &[6]), 2.0);
    assert_eq!(eval(table, &[5]), 5.0); // no match, empty default: the input
    assert_eq!(eval("lookup(A:9:1=0)", &[3]), 9.0); // a default
    assert_eq!(eval("LOOKUP(A:A:50=1)", &[50]), 1.0);
    assert_eq!(eval("LOOKUP(A:A:50=1)", &[51]), 51.0); // default is the byte A
    assert_eq!(eval("LOOKUP(A:-2:7=-3)", &[7]), -3.0);
    assert_eq!(eval("LOOKUP(A:-2:7=-3)", &[8]), -2.0);
    // Ranges with '~', both ends included.
    let soc = "LOOKUP(A::-10~0=0:100~110=100)";
    assert_eq!(eval(soc, &[0]), 0.0);
    assert_eq!(eval(soc, &[105]), 100.0);
    assert_eq!(eval(soc, &[110]), 100.0);
    assert_eq!(eval(soc, &[50]), 50.0);
    assert_eq!(eval("LOOKUP(A*256+B:7:1~1000=1)", &[3, 232]), 1.0);
    assert_eq!(eval("LOOKUP(A*256+B:7:1~1000=1)", &[3, 233]), 7.0);
    // An exact key wins over a range that also covers it.
    assert_eq!(eval("LOOKUP(A::1~5=9:3=4)", &[3]), 4.0);
    // Expressions as input, also with ':' inside.
    assert_eq!(eval("LOOKUP(Bit(A:2)::0=10:1=20)", &[4]), 20.0);
    assert_eq!(eval("LOOKUP(Bit(A:2)::0=10:1=20)", &[0]), 10.0);
    assert_eq!(
        eval("LOOKUP(Bit(A:1)*2+Bit(A:0)::0=3:1=4:2=2:3=1)", &[3]),
        1.0
    );
    assert_eq!(eval("LOOKUP(A-(A>5)*32: :6=1:3=2)", &[6]), 1.0); // blank default
    // Text results: Torque shows the text and keeps the input as the number.
    assert_eq!(eval("LOOKUP(A::0='OFF':1='ON')", &[1]), 1.0);
    assert_eq!(eval("LOOKUP(A::0='OFF':1='ON')", &[0]), 0.0);
    assert_eq!(eval("LOOKUP(B:B:249='1':43='2')", &[0, 249]), 249.0);
    assert_eq!(eval("LOOKUP(A:'???':66='A00')", &[66]), 66.0);
    assert_eq!(eval("LOOKUP(A:'???':66='A00')", &[67]), 67.0);
    assert_eq!(eval("LOOKUP(A::0='OFF':1~1000='ON')+1", &[5]), 6.0);
    // Dynamic expression keys and range bounds.
    let dyn_range = "LOOKUP(A:1:(B*0.5)~(C+10)=0)";
    assert_eq!(eval(dyn_range, &[25, 40, 20]), 0.0); // 25 in 20..=30
    assert_eq!(eval(dyn_range, &[15, 40, 20]), 1.0); // below dynamic low bound
    assert_eq!(eval(dyn_range, &[35, 40, 20]), 1.0); // above dynamic high bound
    // Reversed dynamic bounds (low > high) are normalized.
    assert_eq!(eval("LOOKUP(A:0:C~B=1)", &[15, 10, 20]), 1.0);
    // Dynamic exact key still takes precedence over a range, even when a range collapses to low==high.
    assert_eq!(eval("LOOKUP(A:0:B~B=1:C=2)", &[5, 5, 5]), 2.0);
    assert_eq!(eval("LOOKUP(A:0:B~B=1:C=2)", &[5, 5, 9]), 1.0);
    // bytes_needed accounts for bytes referenced only inside LOOKUP keys/bounds.
    assert_eq!(TorqueEquation::new("LOOKUP(A:0:B~C=1)").bytes_needed(), 3);
    // Broken tables are refused.
    assert!(!parses("LOOKUP(A)"));
    assert!(!parses("LOOKUP(A::1)"));
    assert!(!parses("LOOKUP(A::1='ON)"));
    assert!(!parses("LOOKUP(A::foo=1)"));
    assert!(!parses("LOOKUP(A::=1)"));
    assert!(!parses("LOOKUP(A::1~=2)"));
    assert!(!parses("LOOKUP(A::1~2~3=4)"));
}

// ---------------------------------------------------------------------------
// Torque CSV
// ---------------------------------------------------------------------------

#[test]
fn torque_csv_header_quotes_comments() {
    let _lang = german();
    let text = "\u{FEFF}# My Kona values\r\n\
        Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\r\n\
        \r\n\
        \x20 # an indented comment\r\n\
        000_State of Charge BMS,SOC BMS,0x220101,e/2,0,100,%,7E4\r\n\
        \"Current, signed\",\"Batt \"\"A\"\"\",220101,((Signed(K)*256)+L)/10,-230,230,A,7e4\r\n\
        \"Two\nlines\",2L,2101,A,0,1,,\r\n\
        Odometer,Odo,22b002,INT24(g:h:i),0,16777215,km,7C6\r\n\
        Engine speed,RPM,010C,((A*256)+B)/4,0,8000,rpm,\r\n";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(pids.len(), 5);

    assert_eq!(pids[0].name, "000_State of Charge BMS");
    assert_eq!(pids[0].short_name, "SOC BMS");
    assert_eq!(pids[0].request, "220101");
    assert_eq!(pids[0].equation, "e/2");
    assert_eq!(pids[0].max_value, 100.0);
    assert_eq!(pids[0].unit, "%");
    assert_eq!(pids[0].header, "7E4");
    assert!(pids[0].response.is_empty());
    assert_eq!(pids[0].key, USER_KEY_BASE);
    assert_eq!(pids[0].category, PidCategory::Custom);
    assert!(pids[0].pack.is_empty());

    assert_eq!(pids[1].name, "Current, signed");
    assert_eq!(pids[1].short_name, "Batt \"A\"");
    assert_eq!(pids[1].min_value, -230.0);
    assert_eq!(pids[1].header, "7E4");
    assert_eq!(pids[1].key, USER_KEY_BASE + 1);

    assert_eq!(pids[2].name, "Two\nlines");
    assert!(pids[2].header.is_empty());
    assert_eq!(pids[3].request, "22B002");
    assert_eq!(pids[3].header, "7C6");
    assert_eq!(pids[4].request, "010C");
    assert!(is_custom_key(pids[4].key));
    assert!(!is_custom_key(live_key(0x0C, 3)));
}

#[test]
fn torque_csv_without_header_by_column_name_extra_columns() {
    let _lang = german();
    // Torque's order without a header line, Header column left out.
    let (pids, errors) = parse_torque_csv(
        "Oil,Oil,221001,A,0,100,%\nTemp,T,221002,A-40,-40,215,C,7E0\n",
        0x30_0000,
    );
    assert!(errors.is_empty());
    assert_eq!(pids.len(), 2);
    assert!(pids[0].header.is_empty());
    assert_eq!(pids[1].header, "7E0");
    assert_eq!(pids[1].key, 0x30_0001);

    // Columns in another order, an unknown column, our Response column.
    let (pids, errors) = parse_torque_csv(
        "Equation,Header,Name,Comment,ModeAndPID,Response,Units\n\
         H/2,79B,SOH LBC,ignored,2161,7BB,%\n\
         A,79B:7BB,Pair,,2101,,\n\
         A,79b/7bb,Pair 2,,2101,,\n\
         A,DA44F1,Wide,,22F190,,\n",
        USER_KEY_BASE,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(pids.len(), 4);
    assert_eq!(pids[0].name, "SOH LBC");
    assert_eq!(pids[0].short_name, "SOH LBC"); // falls back to the name
    assert_eq!(pids[0].request, "2161");
    assert_eq!(pids[0].header, "79B");
    assert_eq!(pids[0].response, "7BB");
    assert_eq!(pids[0].min_value, 0.0);
    assert_eq!(pids[1].header, "79B");
    assert_eq!(pids[1].response, "7BB");
    assert_eq!(pids[2].response, "7BB");
    assert_eq!(pids[3].header, "18DA44F1");
}

#[test]
fn torque_csv_bad_lines_are_skipped_and_named() {
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
        Good,G,220101,A,0,1,,7E4\n\
        ,NoName,220101,A,0,1,,7E4\n\
        Bad request,B,22ZZ,A,0,1,,7E4\n\
        Odd request,B,22010,A,0,1,,7E4\n\
        Bad equation,B,220101,A+*,0,1,,7E4\n\
        Bad min,B,220101,A,low,1,,7E4\n\
        Bad header,B,220101,A,0,1,,7E4X\n\
        ~Modifications by someone,List Credit,,,,,,\n\
        !_ABRP_Battery,B,,val{000_Battery Current},-230,230,A,\n\
        Reference,R,220101,val{000_Battery Current},0,1,,7E4\n\
        Constant,C,,19675,0,1,,\n\
        Bytes only,B2,,A,0,1,,\n\
        Only service,S,22,A,0,1,,7E4\n\
        Too long,L,2201010101010101,A,0,1,,7E4\n\
        Header too big,H,220101,A,0,1,,FFF\n\
        Good too,G2,2101,B,0,1,,\n";
    let _lang = language(Language::English);
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    // The two rows that refer to another value are kept, also the one
    // without a ModeAndPID; a row without a ModeAndPID that refers to none
    // is not.
    assert_eq!(pids.len(), 4);
    assert_eq!(pids[0].name, "Good");
    assert_eq!(pids[1].name, "!_ABRP_Battery");
    assert!(pids[1].request.is_empty());
    assert_eq!(pids[2].name, "Reference");
    assert_eq!(pids[3].name, "Good too");
    assert_eq!(pids[3].key, USER_KEY_BASE + 3); // keys stay dense
    // Line 9 ("~Modifications by someone") is a Torque comment, not an error.
    assert_eq!(errors.len(), 11);
    for line in (3..=8).chain(12..=16) {
        let prefix = format!("Line {line}: ");
        assert!(
            errors.iter().any(|e| e.starts_with(&prefix)),
            "{prefix} in {errors:?}"
        );
    }

    // A header line without the essential columns.
    let (pids, errors) = parse_torque_csv("Name,ModeAndPID,Units\nA,2101,%\n", USER_KEY_BASE);
    assert!(pids.is_empty());
    assert_eq!(errors.len(), 1);

    // Nothing at all.
    let (pids, errors) = parse_torque_csv("", USER_KEY_BASE);
    assert!(pids.is_empty() && errors.is_empty());
    let (pids, errors) = parse_torque_csv("# only a comment\n\n", USER_KEY_BASE);
    assert!(pids.is_empty() && errors.is_empty());
}

#[test]
fn torque_csv_obd_header_column_alias() {
    let _lang = language(Language::English);
    // Some Torque lists (GM Volt/Ampera, Hyundai/Kia) title the header
    // column "OBD Header".
    for title in ["OBD Header", "obd header", "OBD_Header", "\"OBD Header\""] {
        let text = format!(
            "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,{title}\n\
             SOC,SOC,2102,A,0,100,%,7E4\n\
             [FORD]Fuel Level,Fuel,2216C1,((A*256)+B)*(1/328),0,100,%,C410F1\n\
             Trans temp,TFT,2211BD,A,0,150,C,TCM\n"
        );
        let (pids, errors) = parse_torque_csv(&text, USER_KEY_BASE);
        assert!(errors.is_empty(), "{title}: {errors:?}");
        let headers: Vec<&str> = pids.iter().map(|p| p.header.as_str()).collect();
        assert_eq!(headers, vec!["7E4", "C410F1", "TCM"], "{title}");
    }
}

#[test]
fn torque_csv_tilde_lines_are_comments() {
    let _lang = language(Language::English);
    let text = "~Battery section\n\
        Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,OBD Header\n\
        SOC,SOC,2102,A,0,100,%,7E4\n\
        ~Removed SOC,SOC,2102,A,0,100,%,7E4\n\
        \t~ an indented comment\n\
        ~Modifications by someone,List Credit,,,,,,\n\
        \"~quoted name\",Q,2101,A,0,1,,7E4\n\
        Fuel,Fuel,2216C1,A,0,100,%,C410F1\n";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    let names: Vec<&str> = pids.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, vec!["SOC", "~quoted name", "Fuel"]);
    assert_eq!(pids[0].header, "7E4");
    assert_eq!(pids[2].header, "C410F1");

    // A name starting with '~' is written quoted, so it survives a round trip.
    let written = write_torque_csv(&pids);
    assert!(written.contains("\"~quoted name\""), "{written}");
    let (back, back_errors) = parse_torque_csv(&written, USER_KEY_BASE);
    assert!(back_errors.is_empty(), "{back_errors:?}");
    assert_eq!(back.len(), 3);
    assert_eq!(back[1].name, "~quoted name");

    // Only comments.
    let (pids, errors) = parse_torque_csv("~ only a comment\n\n", USER_KEY_BASE);
    assert!(pids.is_empty() && errors.is_empty());
}

/// Outside the diagnostic addresses the bytes would be a message of the
/// running car.
#[test]
fn a_list_only_asks_diagnostic_addresses() {
    let _lang = language(Language::English);
    let read = |header: &str| {
        parse_torque_csv(
            &format!("Name,ModeAndPID,Equation,Header\nValue,2101,A,{header}\n"),
            USER_KEY_BASE,
        )
    };
    for header in [
        "241", "258", "590", "600", "6F1", "7DF", "7E0", "7E7", "14DA10F1", "17FC007B", "DA10F1",
        "18DB33F1", "18FC0001", "1DD00001",
    ] {
        let (pids, errors) = read(header);
        assert_eq!(pids.len(), 1, "{header}: {errors:?}");
    }
    for header in [
        "0", "1A0", "240", "259", "58F", "591", "5FF", "7E8", "7FF", "18FEF100", "18EA00F9",
        "0CF00400", "1FFFFFFF",
    ] {
        let (pids, errors) = read(header);
        assert!(pids.is_empty(), "{header}");
        assert_eq!(errors.len(), 1, "{header}");
        assert!(
            errors[0].starts_with("Line 2: ") && errors[0].contains("diagnostic address"),
            "{}",
            errors[0]
        );
    }
}

/// A list can come from anybody: a line that writes, clears, unlocks or
/// controls is named and left out, the others stay.
#[test]
fn torque_csv_takes_only_requests_that_read() {
    let _lang = language(Language::English);
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
        Good,G,220101,A,0,1,,7E4\n\
        Clear,C,14FFFF,A,0,1,,7E0\n\
        Clear OBD,C,0400,A,0,1,,\n\
        Reset,R,1101,A,0,1,,7E0\n\
        Write,W,0x2E 01 01 00,A,0,1,,7E4\n\
        Unlock,U,2701,A,0,1,,7E0\n\
        Actuator,A,2F010103,A,0,1,,7E0\n\
        Routine,R,3101FF00,A,0,1,,7E0\n\
        Session,S,1003,A,0,1,,7E0\n\
        Present,P,3E00,A,0,1,,7E0\n\
        Good too,G2,2101,B,0,1,,\n";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    let names: Vec<&str> = pids.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Good", "Good too"]);
    let services = ["14", "04", "11", "2E", "27", "2F", "31", "10", "3E"];
    assert_eq!(errors.len(), services.len());
    for (i, (error, service)) in errors.iter().zip(services).enumerate() {
        let start = format!("Line {}: Not allowed: service {service} ", i + 3);
        assert!(error.starts_with(&start), "{error}");
    }
}

/// The same once more before sending, for definitions that never went through
/// the import: every service, at a unit and to all.
#[test]
fn only_requests_that_read_reach_the_car() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    for service in 0..=0xFF_u8 {
        for header in ["7E0", ""] {
            let request = format!("{service:02X}01");
            let pid = CustomPid {
                request: request.clone(),
                header: header.into(),
                equation: "A".into(),
                ..CustomPid::default()
            };
            rig.clear_sent();
            let result = CustomPidReader::new(&mut rig.elm).read(&pid);
            let sent = sent_commands(&rig.sent());
            let asked = sent.iter().any(|c| c.starts_with(&request));
            let reads = matches!(
                service,
                0x01 | 0x02
                    | 0x03
                    | 0x05
                    | 0x06
                    | 0x07
                    | 0x09
                    | 0x0A
                    | 0x12
                    | 0x13
                    | 0x17
                    | 0x18
                    | 0x19
                    | 0x1A
                    | 0x21
                    | 0x22
            );
            assert_eq!(asked, reads, "{request} at {header:?}");
            if !reads {
                assert!(sent.is_empty(), "{request}: {sent:?}");
                assert!(result.unwrap_err().starts_with("Nicht erlaubt"));
            }
        }
    }
}

/// An address such as 52E brings the service 2E along on the K-line.
#[test]
fn an_address_out_of_a_list_only_goes_out_on_can() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    let pid = CustomPid {
        request: "220101".into(),
        header: "52E".into(),
        equation: "A".into(),
        ..CustomPid::default()
    };
    rig.elm.send_by_hand("ATSP5", 1000).unwrap();
    rig.clear_sent();
    assert!(CustomPidReader::new(&mut rig.elm).read(&pid).is_err());
    let sent = sent_commands(&rig.sent());
    assert!(
        !sent
            .iter()
            .any(|c| c.contains("52E") || c.contains("220101")),
        "{sent:?}"
    );
}

/// The adapter has protocol 5 stored and is on 6. A reset by hand brings 5
/// back, and nothing for a unit on CAN may go out there.
#[test]
fn after_a_reset_by_hand_no_address_goes_out() {
    let _lang = language(Language::English);
    for (reset, stored) in [("ATZ", "5"), ("ATWS", "5"), ("ATD", "5"), ("ATZ", "A0")] {
        let sent = Arc::new(Mutex::new(Vec::<String>::new()));
        let seen = sent.clone();
        let mut protocol = stored.to_string();
        let transport = InterceptTransport::new(
            Box::new(DemoTransport::new(DemoOptions::default())),
            move |command| {
                seen.lock().unwrap().push(command.to_string());
                if let Some(chosen) = command.strip_prefix("ATSP") {
                    protocol = chosen.to_string();
                }
                Some(match command {
                    "ATZ" | "ATWS" | "ATD" => {
                        protocol = stored.to_string();
                        answer(&["ELM327 v1.5"])
                    }
                    "ATDPN" => answer(&[&protocol]),
                    "0100" => answer(&["41 00 BE 1F A8 13"]),
                    c if c.starts_with("AT") => answer(&["OK"]),
                    _ => answer(&["NO DATA"]),
                })
            },
        );
        let mut elm = Elm327::new();
        elm.connect(Box::new(transport), "6").expect("connects");
        let pid = CustomPid {
            request: "220101".into(),
            header: "52E".into(),
            equation: "A".into(),
            ..CustomPid::default()
        };
        let asked = |sent: &Mutex<Vec<String>>| {
            sent.lock()
                .unwrap()
                .iter()
                .any(|c| c.contains("52E") || c.contains("220101"))
        };
        // On CAN the same value is asked for.
        let _ = CustomPidReader::new(&mut elm).read(&pid);
        assert!(asked(&sent));

        elm.send_by_hand(reset, 1000).unwrap();
        sent.lock().unwrap().clear();
        let error = CustomPidReader::new(&mut elm).read(&pid).unwrap_err();
        assert!(!asked(&sent), "{reset}: {:?}", sent.lock().unwrap());
        assert!(error.contains("Please reconnect"), "{error}");
    }
}

#[test]
fn torque_csv_writing_and_reading_back() {
    let _lang = german();
    let mut pids = vec![
        CustomPid::default(),
        CustomPid::default(),
        CustomPid::default(),
    ];
    pids[0].name = "Plain".into();
    pids[0].short_name = "P".into();
    pids[0].request = "220101".into();
    pids[0].equation = "E/2".into();
    pids[0].min_value = 0.0;
    pids[0].max_value = 100.0;
    pids[0].unit = "%".into();
    pids[0].header = "7E4".into();
    pids[1].name = "With, comma and \"quotes\"".into();
    pids[1].short_name = " padded ".into();
    pids[1].request = "2101".into();
    pids[1].equation = "MIN(A:B)".into();
    pids[1].min_value = -0.25;
    pids[1].max_value = 1234.5;
    pids[1].unit = "\u{b0}C".into();
    pids[2].name = "#not a comment".into();
    pids[2].short_name = "N".into();
    pids[2].request = "2161".into();
    pids[2].equation = "H/2".into();
    pids[2].header = "79B".into();

    let mut text = write_torque_csv(&pids);
    assert!(
        text.starts_with("Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n")
    );
    let (back, errors) = parse_torque_csv(&text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(back.len(), 3);
    for (a, b) in back.iter().zip(&pids) {
        assert_eq!(a.name, b.name);
        assert_eq!(a.request, b.request);
        assert_eq!(a.equation, b.equation);
        assert_eq!(a.min_value, b.min_value);
        assert_eq!(a.max_value, b.max_value);
        assert_eq!(a.unit, b.unit);
        assert_eq!(a.header, b.header);
    }
    assert_eq!(back[1].short_name, "padded"); // cells are trimmed

    // The Response column appears only when needed.
    pids[2].response = "7BB".into();
    text = write_torque_csv(&pids);
    assert!(text.starts_with(
        "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header,Response\n"
    ));
    let (back, _) = parse_torque_csv(&text, USER_KEY_BASE);
    assert_eq!(back.len(), 3);
    assert_eq!(back[2].response, "7BB");
    assert!(back[0].response.is_empty());

    // A pack survives the round trip with every value.
    let all = built_in_packs();
    let (back, errors) = parse_torque_csv(&write_torque_csv(&all), USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(back.len(), all.len());
}

#[test]
fn request_hex() {
    assert_eq!(parse_request_hex("220101"), Some(vec![0x22, 0x01, 0x01]));
    assert_eq!(parse_request_hex("0x2101"), Some(vec![0x21, 0x01]));
    assert_eq!(parse_request_hex("22 f1 90").map(|b| b.len()), Some(3));
    assert_eq!(parse_request_hex(""), None);
    assert_eq!(parse_request_hex("221"), None);
    assert_eq!(parse_request_hex("22G101"), None);
    assert_eq!(parse_request_hex("2201010101010101"), None); // eight bytes
}

// ---------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------

#[test]
fn reading_the_demo_pack_from_the_demo_car() {
    let _lang = german();
    for headers in [false, true] {
        let mut rig = DemoRig::new(600.0);
        assert!(rig.connected);
        if headers {
            assert!(rig.elm.set_headers(true));
        }
        rig.clear_sent();

        let (v, failures) = read_pack(&mut rig.elm, "caruspex-demo");
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(v.len(), pack_pids("caruspex-demo").len());

        let oil = v["Oil level"];
        assert!((60.0..=80.0).contains(&oil));
        assert!(v["Oil temperature"] > 30.0);
        assert!(v["Oil temperature"] < 110.0);
        assert_eq!(v["Engine starts"], 1835.0);
        assert_eq!(v["Engine running (1 = yes)"], 1.0);
        // 2 456 000 s before the drive plus the run time: just over 682 h.
        assert!(v["Engine hours"] > 682.2);
        assert!(v["Engine hours"] < 682.5);
        assert!(v["Supply voltage (engine control unit)"] > 13.5);
        assert!(v["Supply voltage (engine control unit)"] < 14.5);
        assert!(v["Engine speed (OBD)"] > 600.0);
        // The odometer of the cluster (whole km) and the ABS (steps of 10 km).
        let cluster = v["Odometer (instrument cluster)"];
        assert!((48_213.0..48_300.0).contains(&cluster), "{cluster}");
        assert_eq!(cluster.fract(), 0.0);
        let abs = v["Odometer (ABS)"];
        assert_eq!(abs % 10.0, 0.0);
        assert!(cluster - abs >= 0.0 && cluster - abs < 10.0, "{abs}");

        // The engine was addressed once for all its values (one request for
        // the two values of 1010 too), and the default addressing is back.
        // Elm327 logs one line per command: "  > COMMAND   ->   answer".
        assert_eq!(rig.count("ATSH7E0"), 1);
        assert_eq!(rig.count("221010"), 1);
        assert!(rig.count("ATSH7DF") >= 1);

        let mut obd = Obd2::new(&mut rig.elm);
        assert!(obd.read_live(0x0D).is_some());
    }
}

#[test]
fn reading_single_values_and_failures() {
    let _lang = language(Language::English);
    let mut rig = DemoRig::new(600.0);
    assert!(rig.connected);

    let oil = CustomPid {
        name: "Oil".into(),
        request: "221002".into(),
        header: "7E0".into(),
        equation: "SIGNED16(INT16(A:B))/10".into(),
        key: USER_KEY_BASE + 5,
        min_value: -20.0,
        max_value: 150.0,
        unit: "\u{b0}C".into(),
        ..CustomPid::default()
    };
    let value = read_custom(&mut rig.elm, &oil).expect("oil temperature reads");
    assert_eq!(value.key, USER_KEY_BASE + 5);
    assert_eq!(value.category, PidCategory::Custom);
    assert_eq!(value.display_max, 150.0);
    assert_eq!(value.unit, "\u{b0}C");
    assert_eq!(value.ecu_source, "7E8");
    assert!(!value.ecu.is_empty());

    // Without a header: functional OBD addressing.
    let rpm = CustomPid {
        name: "RPM".into(),
        request: "010C".into(),
        equation: "((A*256)+B)/4".into(),
        ..CustomPid::default()
    };
    let value = read_custom(&mut rig.elm, &rpm).expect("rpm reads");
    assert!(value.value > 600.0);
    assert!(value.ecu_source.is_empty());

    {
        let mut reader = CustomPidReader::new(&mut rig.elm);
        // An identifier the engine does not know: the refusal comes through.
        let unknown = CustomPid {
            request: "22FFFF".into(),
            ..oil.clone()
        };
        let error = reader.read(&unknown).unwrap_err();
        assert!(error.contains("0x31"), "{error}");

        // A control unit that is not there.
        let nobody = CustomPid {
            header: "7A0".into(),
            ..oil.clone()
        };
        assert!(!reader.read(&nobody).unwrap_err().is_empty());

        // The answer is shorter than the equation needs.
        let short_answer = CustomPid {
            equation: "Z".into(),
            ..oil.clone()
        };
        let error = reader.read(&short_answer).unwrap_err();
        assert!(error.contains("byte Z"), "{error}");

        // A broken equation is reported without asking the car.
        let broken = CustomPid {
            equation: "A+".into(),
            ..oil.clone()
        };
        rig.sent.lock().unwrap().clear();
        assert!(!reader.read(&broken).unwrap_err().is_empty());
        assert!(rig.sent.lock().unwrap().is_empty());

        // A unit with a 29-bit address is asked too; here nobody answers.
        let wide = CustomPid {
            header: "18DA10F1".into(),
            ..oil.clone()
        };
        assert!(!reader.read(&wide).unwrap_err().is_empty());

        // And afterwards the oil temperature still reads.
        assert!(reader.read(&oil).is_ok());
        reader.restore_default();
    }
    set_language(Language::German);

    let mut obd = Obd2::new(&mut rig.elm);
    assert!(obd.read_live(0x0C).is_some());
}

/// Everything known for a car is asked, and no car has every unit.
#[test]
fn a_silent_unit_costs_one_value_and_not_every_one() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    let value = |header: &str, request: &str, session: u8| CustomPid {
        request: request.into(),
        header: header.into(),
        equation: "A".into(),
        session,
        ..CustomPid::default()
    };
    let pids = vec![
        value("7A0", "221001", 0),
        value("7E0", "22FFFF", 0),
        value("18DA10F1", "221001", 0),
        value("7A0", "221002", 0),
        value("7A0", "221003", 0),
        value("7E0", "221002", 0),
        value("7E1", "221002", 3),
        value("", "CAN132", 0),
    ];
    let units = values_by_unit(pids, rig.elm.can_29bit());
    let headers: Vec<(&str, usize)> = units
        .iter()
        .map(|u| (u[0].header.as_str(), u.len()))
        .collect();
    // The other address width late, listening last.
    assert_eq!(
        headers,
        [("7A0", 3), ("7E0", 2), ("7E1", 1), ("18DA10F1", 1), ("", 1)]
    );

    rig.sent.lock().unwrap().clear();
    let mut reader = CustomPidReader::new(&mut rig.elm);
    let (answer, readings) = reader.read_unit(&units[0]);
    assert_eq!(answer, UnitAnswer::Silent);
    assert_eq!(readings.len(), 3);
    assert!(readings.iter().all(|r| !r.ok && !r.error.is_empty()));
    let asked = sent_commands(&rig.sent.lock().unwrap());
    let count = |what: &str| asked.iter().filter(|c| *c == what).count();
    assert_eq!((count("221001"), count("3E00")), (1, 1), "{asked:?}");
    assert_eq!((count("221002"), count("221003")), (0, 0), "{asked:?}");

    // A refusal is an answer: the unit is there, its other values are read.
    let (answer, readings) = reader.read_unit(&units[1]);
    assert_eq!(answer, UnitAnswer::Answered);
    assert_eq!((readings[0].ok, readings[1].ok), (false, true));

    // The extended session is not opened for this.
    let (answer, readings) = reader.read_unit(&units[2]);
    assert_eq!(answer, UnitAnswer::NotAsked);
    assert!(!readings[0].error.is_empty());

    // The next plain reading asks a unit again that was silent before.
    drop(reader);
    rig.sent.lock().unwrap().clear();
    CustomPidReader::new(&mut rig.elm).read_all(&units[0]);
    let asked = sent_commands(&rig.sent.lock().unwrap());
    assert!(asked.iter().any(|c| c == "221003"), "{asked:?}");
}

#[test]
fn units_with_the_other_address_width_are_read_after_the_others() {
    let _lang = german();
    let value = |header: &str, response: &str, request: &str| CustomPid {
        name: format!("{header} {request}"),
        request: request.into(),
        header: header.into(),
        response: response.into(),
        equation: "A".into(),
        ..CustomPid::default()
    };
    // As in the packs of a Renault 5: most units have 29-bit addresses, some
    // 11 bit, and the car is connected with 11 bit.
    let pids = [
        value("18DADBF1", "18DAF1DB", "229001"),
        value("7E4", "7EC", "223203"),
        value("18DADAF1", "18DAF1DA", "229002"),
        value("18DADBF1", "18DAF1DB", "229003"),
    ];
    let mut car = ScriptCar::new();
    // The script cuts off three characters of the id.
    car.set_frames("DADBF1|229001", &["7EC0462900111AAAAAA"]);
    car.set_frames("7E4|223203", &["7EC0462320322AAAAAA"]);
    car.set_frames("DADAF1|229002", &["7EC0462900233AAAAAA"]);
    car.set_frames("DADBF1|229003", &["7EC0462900344AAAAAA"]);
    car.clear_sent();
    let readings = CustomPidReader::new(&mut car.elm).read_all(&pids);
    let values: Vec<f64> = readings.iter().map(|r| r.value.value).collect();
    assert!(readings.iter().all(|r| r.ok), "{readings:?}");
    assert_eq!(values, [17.0, 34.0, 51.0, 68.0]);
    // Over once and back once, and the connection is as it was.
    assert_eq!((car.count("ATTP7"), car.count("ATTP6")), (1, 1));
    assert_eq!(car.count("ATSHDADBF1"), 1);
    assert!(!car.elm.can_29bit());
}

#[test]
fn kona_electric_recorded_multi_frame_answers_decode_like_obdb() {
    let _lang = german();
    for headers in [false, true] {
        let mut car = ScriptCar::new();
        assert!(car.connected);
        if headers {
            assert!(car.elm.set_headers(true));
        }
        car.set_frames("7E4|220101", &KONA_0101);
        car.set_frames("7E4|220105", &KONA_0105);
        car.clear_sent();

        let (v, failures) = read_pack(&mut car.elm, "hyundai-kona-niro-ev");
        assert!(failures.is_empty(), "{failures:?}");

        let a = |name: &str, expected: f64| {
            assert!(
                approx(v[name], expected),
                "{name}: {} vs {expected}",
                v[name]
            );
        };
        a("State of charge (BMS)", 36.5);
        a("State of charge (display)", 37.5);
        a("State of health", 99.2);
        a("Minimum cell deterioration", 4.9);
        a("Battery current (positive = discharge)", 0.0);
        a("Battery voltage", 354.5);
        a("Battery power (positive = discharge)", 0.0);
        a("Available charge power", 0.0);
        a("Maximum cell voltage", 3.6);
        assert_eq!(v["Cell with the highest voltage"], 2.0);
        a("Minimum cell voltage", 3.6);
        assert_eq!(v["Cell with the lowest voltage"], 1.0);
        a("Cell voltage spread", 0.0);
        assert_eq!(v["Battery temperature maximum"], 9.0);
        assert_eq!(v["Battery temperature minimum"], 9.0);
        assert_eq!(v["Battery module 1 temperature"], 8.0);
        assert_eq!(v["Battery module 3 temperature"], 9.0);
        assert_eq!(v["Battery inlet temperature"], 7.0);
        assert_eq!(v["Battery heater temperature"], 7.0);
        a("12 V battery voltage", 12.6);
        assert_eq!(v["Charging (1 = yes)"], 1.0);
        assert_eq!(v["Fast charging plug connected (1 = yes)"], 0.0);
        assert_eq!(v["Main relay closed (1 = yes)"], 0.0);
        a("Total charge (current)", 5614.8);
        a("Total discharge (current)", 5557.3);
        a("Total energy charged", 2108.1);
        a("Total energy discharged", 2031.1);
        a("Operating time", 8061459.0 / 3600.0);
        assert_eq!(v["Isolation resistance"], 3000.0);

        // 33 values, two requests, one addressing of the BMS.
        assert_eq!(car.count("220101"), 1);
        assert_eq!(car.count("220105"), 1);
        assert_eq!(car.count("ATSH7E4"), 1);
        assert_eq!(car.count("ATCRA7EC"), 1);
        assert_eq!(car.count("ATSH7DF"), 1);
    }
}

#[test]
fn kona_electric_negative_current_and_power() {
    let _lang = german();
    // The same answer with 0xFF9C (-10.0 A) in K and L: charging. The first
    // frame holds 62 01 01 and A to C, the next ones seven bytes each, so K
    // and L open the third frame.
    let mut frames: Vec<String> = KONA_0101.iter().map(|s| s.to_string()).collect();
    frames[2].replace_range(5..9, "FF9C");
    let car = ScriptCar::new();
    assert!(car.connected);
    car.set_frames("7E4|220101", &frames);
    car.set_frames("7E4|220105", &KONA_0105);
    let mut car = car;
    let (v, _) = read_pack(&mut car.elm, "hyundai-kona-niro-ev");
    assert!(approx(v["Battery current (positive = discharge)"], -10.0));
    assert!(approx(
        v["Battery power (positive = discharge)"],
        -10.0 * 354.5 / 1000.0
    ));
}

#[test]
fn nissan_leaf_and_renault_zoe_recorded_answers_decode_like_obdb() {
    let _lang = german();
    {
        let mut car = ScriptCar::new();
        assert!(car.connected);
        car.set_frames("79B|2101", &LEAF_2101);
        car.set_frames("79B|2161", &LEAF_2161);
        car.clear_sent();
        let (v, _) = read_pack(&mut car.elm, "nissan-leaf-ze0-aze0");
        assert!(approx(v["State of charge (battery controller)"], 76.0629));
        assert!(approx(v["Battery capacity"], 52.9216));
        assert!(approx(v["Battery voltage"], 385.43));
        assert!(approx(v["State of health"], 73.22));
        // The battery controller answers on 7BB, not 79B + 8.
        assert_eq!(car.count("ATSH79B"), 1);
        assert_eq!(car.count("ATCRA7BB"), 1);
        assert_eq!(car.count("ATFCSH79B"), 1);
        // Group 04 was not recorded: NO DATA, the temperatures are missing.
        assert!(!v.contains_key("Battery temperature sensor 1"));
    }
    {
        let mut car = ScriptCar::new();
        assert!(car.connected);
        car.set_frames("7E4|223203", &ZOE_3203);
        car.set_frames("7E4|223204", &ZOE_3204);
        let (v, _) = read_pack(&mut car.elm, "renault-zoe-ph1");
        assert!(approx(v["Battery voltage"], 337.0));
        assert!(approx(v["Battery current"], -133.5));
    }
}

// ---------------------------------------------------------------------------
// Packs
// ---------------------------------------------------------------------------

#[test]
fn packs_by_model_odometers_and_english_names() {
    let _lang = german();
    assert_eq!(packs_for_model("Hyundai", "Kona"), ["hyundai-kona-niro-ev"]);
    assert_eq!(packs_for_model("Kia", "e-Niro"), ["hyundai-kona-niro-ev"]);
    assert_eq!(packs_for_model("Renault", "ZOE"), ["renault-zoe-ph1"]);
    assert_eq!(packs_for_model("Tesla", "Model 3"), ["tesla-model3-y"]);
    assert_eq!(packs_for_model("Hyundai", "Ioniq"), ["hyundai-ioniq-28"]);
    // Other cars with other control units, and one without a battery.
    for model in ["Ioniq 3", "Ioniq 5", "Ioniq 6", "Ioniq 9", "Tucson"] {
        assert!(packs_for_model("Hyundai", model).is_empty(), "{model}");
    }
    assert!(packs_for_model("Volkswagen", "Golf").is_empty());
    assert!(packs_for_model("Nissan", "Micra").is_empty());

    // The demo pack has two odometers (cluster and ABS), Tesla one; the
    // battery packs of the others have none.
    let demo = odometer_values("caruspex-demo");
    assert_eq!(demo.len(), 2);
    assert_eq!(demo[0].header, "720");
    assert_eq!(demo[1].header, "760");
    assert_eq!(demo[0].name, "Kilometerstand (Kombiinstrument)");
    assert_eq!(odometer_values("tesla-model3-y").len(), 1);
    assert!(odometer_values("renault-zoe-ph1").is_empty());
    assert!(odometer_values("nope").is_empty());

    // English short names find a value in any language.
    let kona = pack_values_en("hyundai-kona-niro-ev");
    assert_eq!(kona.len(), pack_pids("hyundai-kona-niro-ev").len());
    let soh = kona.iter().find(|v| v.short_en == "SOH").unwrap();
    assert_eq!(soh.pid.pack, "hyundai-kona-niro-ev");
    assert!(kona.iter().any(|v| v.short_en == "Cell V max"));
}

#[test]
fn built_in_packs_load_and_every_equation_parses() {
    let _lang = german();
    let names = pack_names();
    assert!(names.len() >= 5);
    assert_eq!(names[0], "caruspex-demo");
    assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len());
    for id in [
        "hyundai-kona-niro-ev",
        "hyundai-ioniq-28",
        "renault-zoe-ph1",
        "nissan-leaf-ze0-aze0",
    ] {
        assert!(names.contains(&id));
        assert_eq!(pack_category(id), PidCategory::HybridEv);
    }
    assert_eq!(pack_category("caruspex-demo"), PidCategory::Custom);
    assert!(pack_title("nope").is_empty());
    assert!(pack_pids("nope").is_empty());

    for lang in [Language::German, Language::English] {
        set_language(lang);
        let all = built_in_packs();
        assert!(all.len() >= 90);
        let mut keys = BTreeSet::new();
        let mut counted = 0;
        for n in &names {
            assert!(!pack_title(n).is_empty());
            let pack = pack_pids(n);
            assert!(!pack.is_empty());
            counted += pack.len();
            let mut seen = BTreeSet::new();
            for p in &pack {
                assert!(seen.insert(p.name.clone()), "{n}: {} twice", p.name);
            }
        }
        assert_eq!(counted, all.len());
        for p in &all {
            let what = format!("{}: {} = {}", p.pack, p.name, p.equation);
            if parse_monitor_request(&p.request).is_some() {
                // Listened for: a DBC signal, no addressing.
                assert!(parse_can_signals(&p.equation).is_ok(), "{what}");
                assert!(p.header.is_empty(), "{what}");
                assert!(p.response.is_empty(), "{what}");
            } else {
                let eq = TorqueEquation::new(&p.equation);
                assert!(eq.ok(), "{what}");
                assert!(eq.bytes_needed() <= 272, "{what}");
                let request = parse_request_hex(&p.request).expect(&what);
                assert!(request.len() >= 2, "{what}");
                assert!(eq.evaluate(&[0u8; 272]).is_ok(), "{what}");
            }
            assert!(keys.insert(p.key), "{what}");
            assert!(is_custom_key(p.key));
            assert!(p.key >= PACK_KEY_BASE);
            assert!(p.key < USER_KEY_BASE);
            assert!(!p.name.is_empty(), "{what}");
            assert!(!p.short_name.is_empty(), "{what}");
            assert!(!p.source.is_empty(), "{what}");
            assert!(p.min_value < p.max_value, "{what}");
            assert_eq!(p.category, pack_category(&p.pack), "{what}");
            for text in [&p.name, &p.short_name, &p.unit, &p.source] {
                assert!(!text.contains('\u{2014}'), "{what}"); // em dash
                assert!(!text.contains('\u{2013}'), "{what}"); // en dash
            }
        }
    }
    set_language(Language::German);
    assert_eq!(pack_pids("hyundai-kona-niro-ev")[0].name, "Ladestand (BMS)");
    set_language(Language::English);
    assert_eq!(
        pack_pids("hyundai-kona-niro-ev")[0].name,
        "State of charge (BMS)"
    );
}

// Our own packs that name their cars (tools/gen_pids.py, "#@ match:"): only
// offered for those, and rows that stand for many cells.
#[test]
fn packs_for_one_car_and_the_cells_of_its_battery() {
    let _lang = language(Language::English);
    let imiev = ["mitsubishi-i-miev"];
    assert_eq!(car_packs_for("Mitsubishi", "i-MiEV", 2012), imiev);
    assert_eq!(car_packs_for("Peugeot", "iOn", 2012), imiev);
    assert_eq!(car_packs_for("Citroën", "C-Zero", 2012), imiev);
    assert_eq!(car_packs_for("MG", "MG5", 2021), ["mg-mg5"]);
    assert!(car_packs_for("MG", "MG5", 2025).is_empty());
    assert_eq!(
        car_packs_for("Maxus", "eDeliver 3", 2021),
        ["maxus-edeliver-3-ncm"]
    );
    assert_eq!(
        car_packs_for("Maxus", "eDeliver 3", 2023),
        ["maxus-edeliver-3-lfp"]
    );
    assert!(car_packs_for("Toyota", "RAV4", 2019).is_empty());
    for (model, year) in [("Jimny", 2024), ("Jimny 5-door", 2025)] {
        let packs = car_packs_for("Suzuki", model, year);
        assert_eq!(packs, ["suzuki-jimny-automatic"], "{model}");
    }
    assert!(car_packs_for("Suzuki", "Jimny", 2019).is_empty());
    // The bytes esp32-jimny names, with the numbers of its warm engine.
    let jimny = pack_pids("suzuki-jimny-automatic");
    let mut summary = [0u8; 16];
    summary[..8].copy_from_slice(&[0x35, 0xD3, 0x0C, 0x46, 60, 0, 0, 122]);
    let mut gearbox = [0u8; 96];
    gearbox[82] = 3;
    for (name, want) in [
        ("Control unit voltage", 13.779),
        ("Engine speed", 785.5),
        ("Vehicle speed", 60.0),
        ("Coolant temperature", 82.0),
        ("Current gear", 3.0),
    ] {
        let pid = jimny.iter().find(|p| p.name == name).unwrap();
        let answer: &[u8] = if pid.request == "2105" {
            &gearbox
        } else {
            &summary
        };
        let value = TorqueEquation::new(&pid.equation).evaluate(answer);
        assert!(approx(value.unwrap(), want), "{name}");
        // The lever at R, P or N is no gear.
        let lever = pid.no_value.covers(8.0) && pid.no_value.covers(9.0);
        assert_eq!(lever, name == "Current gear");
    }
    assert!(pack_names_cars("mg-mg5") && !pack_names_cars("renault-zoe-ph1"));
    // MG: nothing may ask the body control unit, see data/pids/mg-mg5.csv.
    for id in ["mg-mg4", "mg-mg5"] {
        assert!(pack_pids(id).iter().all(|p| p.header != "740"), "{id}");
    }

    // Where the bytes of some cells and sensors lie, from OVMS.
    let pids = pack_pids("mitsubishi-i-miev");
    let named = |name: &str| pids.iter().find(|p| p.name == name).unwrap();
    for (cell, byte) in [(1, 0), (8, 14), (9, 24), (41, 120), (45, 144), (88, 270)] {
        let pid = named(&format!("Cell voltage {cell}"));
        assert_eq!(pid.short_name, format!("Cell {cell} V"));
        let mut answer = [0u8; 272];
        answer[byte..byte + 2].copy_from_slice(&320u16.to_be_bytes());
        let value = TorqueEquation::new(&pid.equation).evaluate(&answer);
        assert!(approx(value.unwrap(), 3.7), "{cell}: {}", pid.equation);
        // An empty place and an answer in millivolts are no voltage.
        for raw in [0u16, 3700] {
            answer[byte..byte + 2].copy_from_slice(&raw.to_be_bytes());
            let value = TorqueEquation::new(&pid.equation).evaluate(&answer);
            assert!(pid.no_value.covers(value.unwrap()), "{cell}: {raw}");
        }
    }
    for (sensor, byte) in [(1, 0), (33, 32), (34, 36), (66, 68)] {
        let mut answer = [0u8; 69];
        answer[byte] = 71;
        let pid = named(&format!("Cell temperature {sensor}"));
        let value = TorqueEquation::new(&pid.equation).evaluate(&answer);
        assert!(approx(value.unwrap(), 21.0), "{sensor}: {}", pid.equation);
    }
    // The torque of the MG5 is left out: one source divides it by ten, the
    // other does not.
    assert!(pack_pids("mg-mg5").iter().all(|p| p.request != "22B401"));
    // The key finds the same value again.
    for pid in pids.iter().chain(&pack_pids("mg-mg5")) {
        assert_eq!(built_in_pid(pid.key).as_ref(), Some(pid));
    }
    assert!(built_in_pid(PACK_KEY_BASE - 1).is_none());

    // Slots without a cell say 0 or FFFF.
    let mut car = ScriptCar::new();
    let mut payload = vec![0x62, 0xB1, 0x42, 0x0C, 0xE4, 0x00, 0x00, 0xFF, 0xFF];
    payload.resize(3 + 220, 0xFF);
    let mut frames = vec![format!("7C810DF{}", hex_text(&payload[..6]))];
    for (i, rest) in payload[6..].chunks(7).enumerate() {
        frames.push(format!("7C82{:X}{}", (i + 1) % 16, hex_text(rest)));
    }
    car.set_frames("748|22B142", &frames);
    let cells: Vec<_> = pack_pids("maxus-edeliver-3-lfp")
        .into_iter()
        .filter(|p| p.request == "22B142")
        .collect();
    assert_eq!(cells.len(), 110);
    let readings = CustomPidReader::new(&mut car.elm).read_all(&cells);
    assert!(readings[0].ok && approx(readings[0].value.value, 3.3));
    for r in &readings[1..] {
        assert!(!r.ok && r.no_value, "{r:?}");
    }
    assert_eq!(car.count("22B142"), 1, "one request for all cells");
}

/// Frames of a 130 byte answer to 21 21 at 7E0: "61 21" and the data.
fn suzuki_2121(data: &[u8]) -> Vec<String> {
    let mut payload = vec![0x61, 0x21];
    payload.extend_from_slice(data);
    let mut frames = vec![format!(
        "7E810{:02X}{}",
        payload.len(),
        hex_text(&payload[..6])
    )];
    for (i, rest) in payload[6..].chunks(7).enumerate() {
        frames.push(format!("7E82{:X}{}", (i + 1) % 16, hex_text(rest)));
    }
    frames
}

#[test]
fn an_answer_of_nothing_but_ff_is_no_value() {
    let _lang = german();
    let speed = CustomPid {
        name: "Cruise control speed".into(),
        request: "2121".into(),
        header: "7E0".into(),
        equation: "E".into(),
        unit: "km/h".into(),
        ..CustomPid::default()
    };
    let switch = CustomPid {
        name: "Cruise control on".into(),
        equation: "{A:0}".into(),
        ..speed.clone()
    };
    // Swift 2019, Jimny 2022, Splash 2014 (OBDb test cases): 128 bytes of FF.
    let mut car = ScriptCar::new();
    car.set_frames("7E0|2121", &suzuki_2121(&[0xFF; 128]));
    let readings = CustomPidReader::new(&mut car.elm).read_all(&[speed.clone(), switch.clone()]);
    for r in &readings {
        assert!(!r.ok && r.no_value, "{r:?}");
        assert_eq!(r.value.text, "kein Wert");
    }
    // SX4 2010: the same request with values, FF only in places.
    let mut sx4 = vec![0x01, 0x0F, 0x00, 0x6B, 0x51, 0x0B];
    sx4.resize(128, 0xFF);
    let mut car = ScriptCar::new();
    car.set_frames("7E0|2121", &suzuki_2121(&sx4));
    let readings = CustomPidReader::new(&mut car.elm).read_all(&[speed, switch]);
    assert!(
        readings[0].ok && approx(readings[0].value.value, 81.0),
        "{:?}",
        readings[0]
    );
    assert!(
        readings[1].ok && approx(readings[1].value.value, 1.0),
        "{:?}",
        readings[1]
    );
}

fn hex_text(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

#[test]
fn the_custom_category_has_a_name_and_a_place() {
    let _lang = language(Language::English);
    assert!(pid_categories().contains(&PidCategory::Custom));
    assert_eq!(
        pid_category_name(PidCategory::Custom),
        "Manufacturer and custom values"
    );
    set_language(Language::German);
    assert_eq!(
        pid_category_name(PidCategory::Custom),
        "Hersteller und eigene Werte"
    );
}

// The listening packs from opendbc (data/opendbc, tools/gen_opendbc.py):
// only broadcast values, offered for the cars they name, and the signals
// decode the way opendbc's DBC files describe them.
#[test]
fn opendbc_packs_listen_for_their_cars() {
    let _lang = german();
    let listening: Vec<&str> = pack_names()
        .into_iter()
        .filter(|n| pack_listens(n) && !["subaru-forester-2012", "tesla-model-s-x"].contains(n))
        .collect();
    assert!(listening.len() >= 12, "{listening:?}");
    for id in &listening {
        assert!(id.starts_with("opendbc-"));
        assert!(!listen_pack_cars(id).is_empty(), "{id} names no car");
        for p in pack_pids(id) {
            assert!(
                parse_monitor_request(&p.request).is_some(),
                "{id}: {}",
                p.request
            );
            assert!(p.header.is_empty());
            parse_can_signal(&p.equation).unwrap();
            assert!(p.source.contains("opendbc") && p.source.contains("MIT"));
        }
    }
    // The Tesla pack is offered to everyone.
    assert!(!pack_listens("tesla-model3-y"));
    assert!(listen_pack_cars("tesla-model3-y").is_empty());

    assert_eq!(listen_packs_for("Toyota", "RAV4", 2019), ["opendbc-toyota"]);
    assert_eq!(
        listen_packs_for("Volkswagen", "Golf", 2017),
        ["opendbc-vw-mqb"]
    );
    assert_eq!(
        listen_packs_for("Tesla", "Model S", 2015),
        ["tesla-model-s-x", "opendbc-tesla-s-x"]
    );
    assert_eq!(
        listen_packs_for("BYD", "Atto 3", 2023),
        ["opendbc-byd-atto3"]
    );
    // The Model X: the early years from tesla_can, the HW4 cars from the
    // party bus that opendbc shares with the Model 3 and Y.
    assert_eq!(
        listen_packs_for("Tesla", "Model X", 2016),
        ["tesla-model-s-x", "opendbc-tesla-s-x"]
    );
    assert_eq!(
        listen_packs_for("Tesla", "Model X", 2024),
        ["opendbc-tesla-model-x-hw4"]
    );
    assert!(listen_packs_for("Tesla", "Model 3", 2024).is_empty());
    assert_eq!(listen_packs_for("Kia", "K5", 0), ["opendbc-hyundai-kia"]);
    assert!(listen_packs_for("Volkswagen", "Golf", 2005).is_empty());
    assert!(listen_packs_for("Toyota", "Corolla", 2010).is_empty());
    // The general list for a car stays without them.
    assert!(packs_for_model("Toyota", "RAV4").is_empty());

    let value = |pack: &str, short_en: &str| {
        pack_values_en(pack)
            .into_iter()
            .find(|v| v.short_en == short_en)
            .unwrap_or_else(|| panic!("{pack}: no {short_en}"))
            .pid
    };
    let decode = |pid: &CustomPid, frame: &[u8]| {
        decode_can_signal(&parse_can_signal(&pid.equation).unwrap(), frame).unwrap()
    };
    // Toyota SPEED (0xB4): Motorola, 16 bits from bit 47, 0.01 km/h.
    let speed = value("opendbc-toyota", "Speed");
    assert_eq!(speed.request, "CAN0B4");
    assert!(approx(
        decode(&speed, &[0, 0, 0, 0, 0, 0x27, 0x10, 0]),
        100.0
    ));
    // Hyundai WHL_SPD11 (0x386): Intel, 14 bits from bit 0, 1/32 km/h.
    let wheel = value("opendbc-hyundai-kia", "Wheel FL");
    assert_eq!(wheel.request, "CAN386");
    assert!(approx(
        decode(&wheel, &[0x80, 0x0C, 0, 0, 0, 0, 0, 0]),
        100.0
    ));
    // GM ECMVehicleSpeed is in mph; the pack turns it into km/h.
    let gm = value("opendbc-gm", "Speed");
    assert_eq!(gm.unit, "km/h");
    assert!((decode(&gm, &[0x18, 0x46, 0, 0, 0, 0, 0, 0]) - 100.0).abs() < 0.01);
    // VW MQB coolant (Motor_07, 0x640): 0.75 per step from -48 °C.
    let coolant = value("opendbc-vw-mqb", "Coolant");
    assert_eq!(coolant.request, "CAN640");
    assert!(approx(decode(&coolant, &[0, 0, 0, 0xB4, 0, 0, 0, 0]), 87.0));
    // BYD Atto 3 WHEELSPEED_CLEAN (0x1F0): Intel, 16 bits from bit 0. 1450 steps
    // are 99.7 km/h; opendbc's own 0.1 would make 145 of them.
    let byd = value("opendbc-byd-atto3", "Speed");
    assert_eq!(byd.request, "CAN1F0");
    let speed = decode(&byd, &[0xAA, 0x05, 0, 0, 0, 0, 0, 0]);
    assert!(approx(speed, 99.6875), "{speed}");
    // Bit 62 of the wheel at the rear right is a flag and no speed.
    let wheel = value("opendbc-byd-atto3", "Wheel RR");
    let speed = decode(&wheel, &[0x19, 0, 0x16, 0, 0x19, 0, 0x15, 0x40]);
    assert!(speed < 2.0, "{speed}");
    // Its brake bit (DRIVE_STATE 0x242, bit 37) and steering angle (0x11F, signed).
    let brake = value("opendbc-byd-atto3", "Brake");
    assert_eq!(decode(&brake, &[0, 0, 0, 0, 0x20, 0, 0, 0]), 1.0);
    let steer = value("opendbc-byd-atto3", "Steering");
    assert!(approx(
        decode(&steer, &[0x18, 0xFC, 0, 0, 0, 0, 0, 0]),
        -100.0
    ));
    // Tesla Model S BODY_R1 (0x283): outside air in the last byte, 0.5 °C from -40.
    let outside = value("opendbc-tesla-s-x", "Outside");
    assert_eq!(outside.request, "CAN283");
    assert!(approx(decode(&outside, &[0, 0, 0, 0, 0, 0, 0, 0x78]), 20.0));
    // Model X HW4 DI_speed (0x257): 12 bits from bit 12, 0.08 km/h from -40.
    let x = value("opendbc-tesla-model-x-hw4", "Speed");
    assert_eq!(x.request, "CAN257");
    assert!(approx(decode(&x, &[0, 0x60, 0x6D, 0, 0, 0, 0, 0]), 100.0));
}

/// The Forester of 2012, whose frames were recorded at the OBD socket.
#[test]
fn the_forester_pack_listens_and_names_its_gears() {
    let _lang = german();
    let id = "subaru-forester-2012";
    assert!(pack_listens(id));
    assert_eq!(listen_packs_for("Subaru", "Forester", 2012), [id]);
    assert!(listen_packs_for("Subaru", "Forester", 2011).is_empty());
    assert!(listen_packs_for("Subaru", "Forester", 2013).is_empty());
    assert!(listen_packs_for("Subaru", "Legacy", 2012).is_empty());

    let values = pack_values_en(id);
    // The value and what it is called; None when the car has none to tell.
    let read = |short_en: &str, frame: [u8; 8]| {
        let pid = &values.iter().find(|v| v.short_en == short_en).unwrap().pid;
        let signals = parse_can_signals(&pid.equation).unwrap();
        let value = decode_can_signal(&signals[0], &frame).unwrap();
        (!pid.no_value.covers(value)).then(|| (value, can_signal_text(&pid.equation, value)))
    };
    // Changing from the first into the second gear: the first is still in.
    assert_eq!(
        read("Gear", [0, 0x21, 0, 0, 0, 0, 0, 0]),
        Some((1.0, Some("1")))
    );
    assert_eq!(
        read("Gear", [0, 0x88, 0, 0, 0, 0, 0, 0]),
        Some((8.0, Some("P")))
    );
    assert_eq!(
        read("Lever", [0, 0, 7, 0, 0, 0, 0, 0]),
        Some((7.0, Some("P")))
    );
    assert_eq!(
        read("Lever", [0, 0, 8, 0, 0, 0, 0, 0]),
        Some((8.0, Some("M")))
    );
    // The low half of the first byte are flags; left is positive.
    assert_eq!(
        read("Steering", [0xAE, 0x24, 0, 0, 0, 0, 0, 0]),
        Some((586.0, None))
    );
    assert_eq!(
        read("Steering", [0x8E, 0xDB, 0, 0, 0, 0, 0, 0]),
        Some((-584.0, None))
    );
    // Not turned since the engine was started.
    assert_eq!(read("Steering", [0x0C, 0x80, 0, 0, 0, 0, 0, 0]), None);
    assert_eq!(read("A/C", [0, 0, 0, 0, 0, 0, 0, 0x04]), Some((1.0, None)));
    assert_eq!(read("A/C", [0, 0, 0, 0, 0, 0, 0, 0xFB]), Some((0.0, None)));
    assert_eq!(
        read("Rear heat", [0, 0, 0, 0x01, 0, 0, 0, 0]),
        Some((1.0, None))
    );
    assert_eq!(
        read("Blower", [0, 0, 0, 0, 0, 0, 0x01, 0]),
        Some((1.0, None))
    );
}

/// The used car check and the battery page read our own packs by themselves,
/// so none of them may ask a unit that can set off the alarm of its car.
#[test]
fn no_built_in_pack_asks_a_unit_that_can_set_off_the_alarm() {
    use caruspex_data::dtc::brand_family;
    use caruspex_data::ecu_addresses::alarm_units;
    let mut mg = 0;
    for pack in caruspex_record::pack_names() {
        let units = alarm_units(&brand_family(&caruspex_record::pack_brand(pack)));
        mg += units.len();
        for pid in caruspex_record::pack_pids(pack) {
            assert!(!pid.asks_one_of(&units), "{pack} {}", pid.name);
        }
    }
    assert!(mg >= 2, "the packs of MG4 and MG5 are looked at");
}

/// A value asks a unit at its own address, or at the broadcast address when
/// only that unit's answer is taken.
#[test]
fn a_value_knows_the_unit_it_asks() {
    let units = caruspex_data::ecu_addresses::alarm_units("MG");
    let pid = |header: &str, response: &str| caruspex_record::CustomPid {
        header: header.to_string(),
        response: response.to_string(),
        ..Default::default()
    };
    assert!(pid("740", "").asks_one_of(&units));
    assert!(pid("740", "748").asks_one_of(&units));
    assert!(pid("7DF", "748").asks_one_of(&units));
    assert!(!pid("7DF", "7ED").asks_one_of(&units));
    assert!(!pid("7E5", "").asks_one_of(&units));
    assert!(!pid("", "").asks_one_of(&units));
    assert!(!pid("740", "748").asks_one_of(&[]));
}

#[test]
fn a_row_can_count_up_the_request() {
    let _lang = german();
    let pack = pack_values_en("mazda-6e");
    assert_eq!(pack.len(), 148);
    let request = |name: &str| {
        let v = pack.iter().find(|v| v.short_en == name).unwrap();
        (v.pid.request.clone(), v.pid.equation.clone())
    };
    for (name, id) in [
        ("Cell 1", "22F29F"),
        ("Cell 2", "22F2A0"),
        ("Cell 81", "22F2EF"),
        ("Cell 82", "22F3A9"),
        ("Cell 90", "22F3E1"),
        ("Cell 120", "22F3FF"),
    ] {
        assert_eq!(request(name), (id.into(), "INT16(A:B)/1000".into()));
    }
    assert_eq!(request("Mod 8 T").0, "22F1B7");
    assert_eq!(request("Mod 24 T").0, "22F2FF");
    // Every value the source has not tied to a place says so.
    assert_eq!(
        pack.iter()
            .filter(|v| v.name_en.ends_with("(unconfirmed)"))
            .count(),
        144
    );
}

#[test]
fn a_long_chain_of_operators_is_refused_instead_of_overflowing_the_stack() {
    // No parenthesis at all, but every operator adds a level to the tree
    // that evaluation walks down recursively.
    for op in ["+", "*", "<", "-", "/"] {
        let text = vec!["A"; 5000].join(op);
        let eq = TorqueEquation::new(&text);
        assert!(!eq.ok(), "{op}");
        assert!(eq.evaluate(&[1]).is_err(), "{op}");
    }
    // A long but sensible sum still works.
    let eq = TorqueEquation::new(&vec!["A"; 60].join("+"));
    assert!(eq.ok(), "{}", eq.error());
    assert_eq!(eq.evaluate(&[2]), Ok(120.0));
}

// ---------------------------------------------------------------------------
// Legacy 3-byte header reads (J1850 PWM/VPW, ISO 9141-2, KWP2000)
// ---------------------------------------------------------------------------

#[test]
fn torque_csv_accepts_legacy_three_byte_headers_and_keeps_can_shorthand() {
    let _lang = language(Language::English);
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header
        Ford Fuel Level,FLI,2216C1,A*100/255,0,100,%,C410F1
        Ford ABS VIN,ABSVIN,22F190,A,0,255,,c428f1
        GM VPW PCM,VPW,221192,A,0,255,,6C10F1
        KWP ECU,KWP,2101,A,0,255,,8110F1
        CAN 29-bit shorthand,CAN29,22F190,A,0,255,,DA10F1
";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(pids.len(), 5);
    assert_eq!(pids[0].header, "C410F1");
    assert_eq!(pids[1].header, "C428F1");
    assert_eq!(pids[2].header, "6C10F1");
    assert_eq!(pids[3].header, "8110F1");
    assert_eq!(pids[4].header, "18DA10F1");

    // Round-trip through write_torque_csv keeps the 6-digit legacy headers intact.
    let (back, back_errors) = parse_torque_csv(&write_torque_csv(&pids), USER_KEY_BASE);
    assert!(back_errors.is_empty(), "{back_errors:?}");
    assert_eq!(back.len(), pids.len());
    for (a, b) in back.iter().zip(&pids) {
        assert_eq!(a.header, b.header);
        assert_eq!(a.request, b.request);
    }

    // Unsafe 6-digit headers (first byte < 0x40 on K-line, or non-F1 tester) are rejected.
    for bad in ["0010F1", "3F10F1", "C41022", "686A10"] {
        let (bad_pids, bad_errors) = parse_torque_csv(
            &format!("Name,ModeAndPID,Equation,Header\nBad,2216C1,A,{bad}\n"),
            USER_KEY_BASE,
        );
        assert!(bad_pids.is_empty(), "{bad}");
        assert_eq!(bad_errors.len(), 1, "{bad}");
        assert!(
            bad_errors[0].contains("diagnostic address"),
            "{}",
            bad_errors[0]
        );
    }
}

fn connect_legacy_elm(
    protocol: &'static str,
    fail_atsh: bool,
) -> (Elm327, Arc<Mutex<Vec<String>>>) {
    let sent = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = sent.clone();
    let active_header = Arc::new(Mutex::new(String::from(match protocol {
        "1" => "616AF1",
        "4" | "5" => "C233F1",
        _ => "686AF1",
    })));
    let hdr = active_header.clone();
    let transport = InterceptTransport::new(
        Box::new(DemoTransport::new(DemoOptions::default())),
        move |command| {
            seen.lock().unwrap().push(command.to_string());
            if let Some(h) = command.strip_prefix("ATSH") {
                if fail_atsh && h == "C410F1" {
                    return Some(answer(&["?"]));
                }
                *hdr.lock().unwrap() = h.to_string();
                return Some(answer(&["OK"]));
            }
            Some(match command {
                "ATZ" => answer(&["ELM327 v1.5"]),
                "ATDPN" => answer(&[protocol]),
                "0100" => answer(&["41 00 BE 1F A8 13"]),
                "010C" => {
                    let cur = hdr.lock().unwrap().clone();
                    let expected = match protocol {
                        "1" => "616AF1",
                        "4" | "5" => "C233F1",
                        _ => "686AF1",
                    };
                    if cur == expected {
                        answer(&["41 0C 0F A0"])
                    } else {
                        answer(&["NO DATA"])
                    }
                }
                "2216C1" => {
                    let cur = hdr.lock().unwrap().clone();
                    if cur == "C410F1" {
                        answer(&["62 16 C1 80"])
                    } else {
                        answer(&["NO DATA"])
                    }
                }
                "22FFFF" => answer(&["7F 22 31"]),
                "2101" => {
                    let cur = hdr.lock().unwrap().clone();
                    if matches!(cur.as_str(), "8110F1" | "6C10F1" | "6810F1") {
                        answer(&["61 01 2A"])
                    } else {
                        answer(&["NO DATA"])
                    }
                }
                c if c.starts_with("AT") => answer(&["OK"]),
                _ => answer(&["NO DATA"]),
            })
        },
    );
    let mut elm = Elm327::new();
    elm.connect(Box::new(transport), protocol)
        .expect("connects");
    sent.lock().unwrap().clear();
    (elm, sent)
}

#[test]
fn j1850_pwm_mode22_read_and_restore_before_standard_obd() {
    let _lang = language(Language::English);
    let (mut elm, sent) = connect_legacy_elm("1", false);
    assert!(!elm.is_can());
    assert_eq!(elm.protocol_id(), '1');

    let fuel = CustomPid {
        name: "Ford Fuel Level".into(),
        request: "2216C1".into(),
        header: "C410F1".into(),
        equation: "A*100/255".into(),
        key: USER_KEY_BASE,
        unit: "%".into(),
        ..CustomPid::default()
    };

    let value = read_custom(&mut elm, &fuel).expect("Mode 22 on J1850 PWM reads");
    assert!((value.value - (128.0 * 100.0 / 255.0)).abs() < 0.01);
    assert_eq!(value.ecu_source, "C4F110");

    // Verify exact command sequence: ATSHC410F1 -> 2216C1 -> ATSH616AF1,
    // with zero CAN-only commands (ATCRA, ATCP, ATFCSH, ATFCSM, ATCAF).
    let cmds = sent.lock().unwrap().clone();
    assert_eq!(cmds, vec!["ATSHC410F1", "2216C1", "ATSH616AF1"]);

    // Subsequent standard Mode 01 OBD-II read succeeds because ATSH616AF1 was restored.
    let mut obd = Obd2::new(&mut elm);
    let rpm = obd.read_live(0x0C).expect("010C works after restore");
    assert!((rpm.value - 1000.0).abs() < 0.1);
}

#[test]
fn j1850_pwm_restores_default_header_on_error_and_adapter_refusal() {
    let _lang = language(Language::English);
    let (mut elm, sent) = connect_legacy_elm("1", false);

    let missing = CustomPid {
        name: "Unknown".into(),
        request: "22FFFF".into(),
        header: "C410F1".into(),
        equation: "A".into(),
        ..CustomPid::default()
    };
    let err = read_custom(&mut elm, &missing).unwrap_err();
    assert!(err.contains("0x31"), "{err}");
    assert_eq!(
        *sent.lock().unwrap(),
        vec!["ATSHC410F1", "22FFFF", "ATSH616AF1"]
    );

    // Adapter refusing ATSH still restores the default header.
    let (mut elm_refuse, sent_refuse) = connect_legacy_elm("1", true);
    let fuel = CustomPid {
        name: "Ford Fuel Level".into(),
        request: "2216C1".into(),
        header: "C410F1".into(),
        equation: "A".into(),
        ..CustomPid::default()
    };
    let err = read_custom(&mut elm_refuse, &fuel).unwrap_err();
    assert!(err.contains("ATSH"), "{err}");
    assert_eq!(
        *sent_refuse.lock().unwrap(),
        vec!["ATSHC410F1", "ATSH616AF1"]
    );

    // In read_all, mixing a legacy-header PID and an empty-header PID restores
    // ATSH616AF1 before sending 010C.
    sent.lock().unwrap().clear();
    let rpm = CustomPid {
        name: "RPM".into(),
        request: "010C".into(),
        equation: "((A*256)+B)/4".into(),
        ..CustomPid::default()
    };
    let readings = {
        let mut reader = CustomPidReader::new(&mut elm);
        reader.read_all(&[fuel, rpm])
    };
    assert!(readings[0].ok, "{}", readings[0].error);
    assert!(readings[1].ok, "{}", readings[1].error);
    let cmds = sent.lock().unwrap().clone();
    assert!(cmds.contains(&"ATSH616AF1".to_string()), "{cmds:?}");
}

#[test]
fn j1850_vpw_iso9141_and_kwp2000_restore_their_default_headers() {
    let _lang = language(Language::English);
    for (proto, header, default_hdr) in [
        ("2", "6C10F1", "686AF1"),
        ("3", "6810F1", "686AF1"),
        ("4", "8110F1", "C233F1"),
        ("5", "8110F1", "C233F1"),
    ] {
        let (mut elm, sent) = connect_legacy_elm(proto, false);
        let pid = CustomPid {
            name: "Legacy".into(),
            request: "2101".into(),
            header: header.into(),
            equation: "A".into(),
            ..CustomPid::default()
        };
        let value = read_custom(&mut elm, &pid).expect("reads on legacy protocol");
        assert_eq!(value.value, 42.0);
        assert_eq!(
            *sent.lock().unwrap(),
            vec![
                format!("ATSH{header}"),
                "2101".into(),
                format!("ATSH{default_hdr}"),
            ],
            "protocol {proto}"
        );
    }
}

#[test]
fn legacy_six_digit_header_is_rejected_on_can() {
    let _lang = language(Language::English);
    let mut rig = DemoRig::new(600.0);
    let fuel = CustomPid {
        name: "Ford Fuel Level".into(),
        request: "2216C1".into(),
        header: "C410F1".into(),
        equation: "A".into(),
        ..CustomPid::default()
    };
    rig.clear_sent();
    let err = read_custom(&mut rig.elm, &fuel).unwrap_err();
    assert!(err.contains("J1850"), "{err}");
    assert!(sent_commands(&rig.sent()).is_empty());
}

fn connect_legacy_elm_failing_restore(fail_restores: usize) -> (Elm327, Arc<Mutex<Vec<String>>>) {
    let sent = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = sent.clone();
    let active_header = Arc::new(Mutex::new(String::from("616AF1")));
    let hdr = active_header.clone();
    let failures = Arc::new(Mutex::new(fail_restores));
    let transport = InterceptTransport::new(
        Box::new(DemoTransport::new(DemoOptions::default())),
        move |command| {
            seen.lock().unwrap().push(command.to_string());
            if let Some(h) = command.strip_prefix("ATSH") {
                if h == "616AF1" {
                    let mut left = failures.lock().unwrap();
                    if *left > 0 {
                        *left -= 1;
                        return Some(answer(&["?"]));
                    }
                }
                *hdr.lock().unwrap() = h.to_string();
                return Some(answer(&["OK"]));
            }
            Some(match command {
                "ATZ" => answer(&["ELM327 v1.5"]),
                "ATDPN" => answer(&["1"]),
                "0100" => answer(&["41 00 BE 1F A8 13"]),
                "010C" => {
                    if *hdr.lock().unwrap() == "616AF1" {
                        answer(&["41 0C 0F A0"])
                    } else {
                        answer(&["NO DATA"])
                    }
                }
                "2216C1" => {
                    if *hdr.lock().unwrap() == "C410F1" {
                        answer(&["62 16 C1 80"])
                    } else {
                        answer(&["NO DATA"])
                    }
                }
                c if c.starts_with("AT") => answer(&["OK"]),
                _ => answer(&["NO DATA"]),
            })
        },
    );
    let mut elm = Elm327::new();
    elm.connect(Box::new(transport), "1").expect("connects");
    sent.lock().unwrap().clear();
    (elm, sent)
}

fn ford_fuel_level() -> CustomPid {
    CustomPid {
        name: "Ford Fuel Level".into(),
        request: "2216C1".into(),
        header: "C410F1".into(),
        equation: "A".into(),
        key: USER_KEY_BASE,
        ..CustomPid::default()
    }
}

#[test]
fn j1850_pwm_retries_a_failed_default_header_restore_once() {
    let _lang = language(Language::English);
    let (mut elm, sent) = connect_legacy_elm_failing_restore(1);
    let value = read_custom(&mut elm, &ford_fuel_level()).expect("reads");
    assert_eq!(value.value, 128.0);
    assert_eq!(
        *sent.lock().unwrap(),
        vec!["ATSHC410F1", "2216C1", "ATSH616AF1", "ATSH616AF1"]
    );
    assert!(!elm.legacy_restore_pending());
    let mut obd = Obd2::new(&mut elm);
    let rpm = obd
        .read_live(0x0C)
        .expect("010C works after the retried restore");
    assert!((rpm.value - 1000.0).abs() < 0.1);
}

#[test]
fn j1850_pwm_failed_default_header_restore_is_not_forgotten() {
    let _lang = language(Language::English);
    // Fails the restore and its retry, and the retry when the reader is dropped.
    let (mut elm, sent) = connect_legacy_elm_failing_restore(4);
    let fuel = ford_fuel_level();
    {
        let mut reader = CustomPidReader::new(&mut elm);
        assert!(reader.read(&fuel).is_ok());
        assert!(
            !reader.restore_default(),
            "two failed restores are reported"
        );
    }
    assert!(
        elm.legacy_restore_pending(),
        "the failed restore stays pending"
    );
    let restores = sent
        .lock()
        .unwrap()
        .iter()
        .filter(|c| *c == "ATSH616AF1")
        .count();
    assert_eq!(restores, 4);

    // The next standard request restores the default header first.
    sent.lock().unwrap().clear();
    let mut obd = Obd2::new(&mut elm);
    let rpm = obd
        .read_live(0x0C)
        .expect("010C after the deferred restore");
    assert!((rpm.value - 1000.0).abs() < 0.1);
    assert_eq!(sent.lock().unwrap()[0], "ATSH616AF1");
    assert!(!elm.legacy_restore_pending());
}

#[test]
fn legacy_header_allowlist_rejects_functional_and_wrong_protocol_headers() {
    let _lang = language(Language::English);

    // J1850 functional header A848F1 (payload byte 0 is not an OBD service)
    // must be rejected on import.
    let csv = concat!(
        "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n",
        "Bad J1850 Functional,BAD,2216C1,A,0,255,,A848F1\n",
    );
    let (pids, errors) = parse_torque_csv(csv, USER_KEY_BASE);
    assert!(pids.is_empty(), "A848F1 must not import");
    assert_eq!(errors.len(), 1);

    // Even if constructed directly, A848F1 is refused before sending on protocol 1.
    let (mut elm, sent) = connect_legacy_elm("1", false);
    let bad_pid = CustomPid {
        key: USER_KEY_BASE,
        name: "Bad".into(),
        request: "2216C1".into(),
        equation: "A".into(),
        header: "A848F1".into(),
        ..CustomPid::default()
    };
    assert!(read_custom(&mut elm, &bad_pid).is_err());
    assert!(sent.lock().unwrap().is_empty());

    // A J1850 PWM header (C410F1) must be refused on J1850 VPW (protocol 2)
    // and KWP2000 (protocol 4) before anything is sent.
    let (pwm_pids, _) = parse_torque_csv(
        "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\nFuel,F,2216C1,A,0,255,,C410F1\n",
        USER_KEY_BASE,
    );
    for proto in ["2", "4"] {
        let (mut elm, sent) = connect_legacy_elm(proto, false);
        let err = read_custom(&mut elm, &pwm_pids[0]).unwrap_err();
        assert!(err.contains("not allowed on the open protocol"), "{err}");
        assert!(sent.lock().unwrap().is_empty());
    }
}

// ---------------------------------------------------------------------------
// Torque symbolic headers (Auto, PCM/ECM, TCM, ABS)
// ---------------------------------------------------------------------------

#[test]
fn torque_csv_accepts_symbolic_headers_and_short_mode01_requests() {
    let _lang = language(Language::English);
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header
\
        Fuel,F,2216C1,A,0,100,%,Auto
\
        Engine,E,221624,A,0,100,,pcm
\
        Engine 2,E2,221685,A,0,100,,ECM
\
        Gearbox,G,2211BD,A,0,100,,TCM
\
        Brakes,B,223987,A,0,100,,abs
\
        Coolant from TCM,C,105,A-40,-40,215,C,TCM
";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    let headers: Vec<&str> = pids.iter().map(|p| p.header.as_str()).collect();
    assert_eq!(headers, vec!["", "PCM", "PCM", "TCM", "ABS", "TCM"]);
    assert_eq!(pids[5].request, "0105");

    // Saved custom PIDs reload with the same names and requests.
    let written = write_torque_csv(&pids);
    assert!(written.contains(",PCM\n"), "{written}");
    assert!(written.contains(",TCM\n"), "{written}");
    assert!(written.contains(",ABS\n"), "{written}");
    let (back, back_errors) = parse_torque_csv(&written, USER_KEY_BASE);
    assert!(back_errors.is_empty(), "{back_errors:?}");
    assert_eq!(back.len(), pids.len());
    for (a, b) in back.iter().zip(&pids) {
        assert_eq!(a.header, b.header);
        assert_eq!(a.request, b.request);
        assert_eq!(a.name, b.name);
    }

    // Other odd lengths stay refused, and a response id needs a real header.
    for bad in ["22010", "1", "2216C"] {
        let (bad_pids, bad_errors) = parse_torque_csv(
            &format!("Name,ModeAndPID,Equation,Header\nBad,{bad},A,Auto\n"),
            USER_KEY_BASE,
        );
        assert!(bad_pids.is_empty(), "{bad}");
        assert_eq!(bad_errors.len(), 1, "{bad}");
    }
    let (bad_pids, bad_errors) = parse_torque_csv(
        "Name,ModeAndPID,Equation,Header,Response\nBad,2216C1,A,PCM,7E8\n",
        USER_KEY_BASE,
    );
    assert!(bad_pids.is_empty());
    assert_eq!(bad_errors.len(), 1);
}

/// Answers manufacturer requests only at the matching physical header.
fn connect_symbolic_elm(protocol: &'static str) -> (Elm327, Arc<Mutex<Vec<String>>>) {
    let sent = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = sent.clone();
    let default = match protocol {
        "1" => "616AF1",
        "4" | "5" => "C233F1",
        _ => "686AF1",
    };
    let active_header = Arc::new(Mutex::new(String::from(default)));
    let hdr = active_header.clone();
    let transport = InterceptTransport::new(
        Box::new(DemoTransport::new(DemoOptions::default())),
        move |command| {
            seen.lock().unwrap().push(command.to_string());
            if let Some(h) = command.strip_prefix("ATSH") {
                *hdr.lock().unwrap() = h.to_string();
                return Some(answer(&["OK"]));
            }
            let cur = hdr.lock().unwrap().clone();
            let pcm = match protocol {
                "1" => "C410F1",
                "2" => "6C10F1",
                "3" => "686AF1",
                _ => "8110F1",
            };
            Some(match command {
                "ATZ" => answer(&["ELM327 v1.5"]),
                "ATDPN" => answer(&[protocol]),
                "0100" => answer(&["41 00 BE 1F A8 13"]),
                "010C" if cur == default => answer(&["41 0C 0F A0"]),
                "2216C1" if cur == pcm => answer(&["62 16 C1 80"]),
                "2211BD" if cur.ends_with("18F1") => answer(&["62 11 BD 01 00"]),
                "223987" if cur.ends_with("28F1") => answer(&["62 39 87 10 20 30 40"]),
                c if c.starts_with("AT") => answer(&["OK"]),
                _ => answer(&["NO DATA"]),
            })
        },
    );
    let mut elm = Elm327::new();
    elm.connect(Box::new(transport), protocol)
        .expect("connects");
    sent.lock().unwrap().clear();
    (elm, sent)
}

fn symbolic_pid(name: &str, request: &str, header: &str) -> CustomPid {
    CustomPid {
        name: name.into(),
        request: request.into(),
        header: header.into(),
        equation: "A".into(),
        ..CustomPid::default()
    }
}

#[test]
fn j1850_pwm_resolves_auto_and_named_units_and_restores_616af1() {
    let _lang = language(Language::English);
    for (header, request, expect) in [
        ("", "2216C1", "C410F1"),
        ("PCM", "2216C1", "C410F1"),
        ("TCM", "2211BD", "C418F1"),
        ("ABS", "223987", "C428F1"),
    ] {
        let (mut elm, sent) = connect_symbolic_elm("1");
        let pid = symbolic_pid("Ford", request, header);
        let value = read_custom(&mut elm, &pid)
            .unwrap_or_else(|e| panic!("header {header:?} request {request}: {e}"));
        assert!(value.value > 0.0);
        assert_eq!(
            *sent.lock().unwrap(),
            vec![
                format!("ATSH{expect}"),
                request.to_string(),
                "ATSH616AF1".to_string()
            ],
            "header {header:?}"
        );
    }

    // Mode 01 with the default header stays on the broadcast address.
    let (mut elm, sent) = connect_symbolic_elm("1");
    let rpm = symbolic_pid("RPM", "010C", "");
    let value = read_custom(&mut elm, &rpm).expect("010C reads");
    assert_eq!(value.value, 15.0); // equation A, answer 41 0C 0F A0
    assert_eq!(*sent.lock().unwrap(), vec!["010C"]);

    // One round: Auto Mode 22, TCM, ABS, then Mode 01 on the broadcast address.
    let (mut elm, sent) = connect_symbolic_elm("1");
    let list = [
        symbolic_pid("Fuel", "2216C1", ""),
        symbolic_pid("TFT", "2211BD", "TCM"),
        symbolic_pid("Wheel", "223987", "ABS"),
        symbolic_pid("RPM", "010C", ""),
    ];
    let readings = CustomPidReader::new(&mut elm).read_all(&list);
    for (r, p) in readings.iter().zip(&list) {
        assert!(r.ok, "{}: {}", p.name, r.error);
    }
    let cmds = sent.lock().unwrap().clone();
    assert_eq!(
        cmds,
        vec![
            // The adapter is on the broadcast address, so Mode 01 goes first.
            "010C",
            "ATSHC410F1",
            "2216C1",
            "ATSHC418F1",
            "2211BD",
            "ATSHC428F1",
            "223987",
            "ATSH616AF1",
        ]
    );

    // Grouped by unit, Auto Mode 22 is not put together with broadcast Mode 01.
    let units = values_by_unit(list.to_vec(), false);
    assert_eq!(units.len(), 4, "{units:?}");
}

#[test]
fn j1850_vpw_and_kline_resolve_named_units_and_restore_defaults() {
    let _lang = language(Language::English);
    for (proto, pcm, tcm, abs) in [
        ("2", "6C10F1", "6C18F1", "6C28F1"),
        ("3", "686AF1", "6818F1", "6828F1"),
        ("4", "8110F1", "8118F1", "8128F1"),
        ("5", "8110F1", "8118F1", "8128F1"),
    ] {
        for (header, request, expect) in [
            ("", "2216C1", pcm),
            ("PCM", "2216C1", pcm),
            ("TCM", "2211BD", tcm),
            ("ABS", "223987", abs),
        ] {
            let (mut elm, sent) = connect_symbolic_elm(proto);
            let pid = symbolic_pid("Named", request, header);
            let result = read_custom(&mut elm, &pid);
            let cmds = sent.lock().unwrap().clone();
            if expect == "686AF1" {
                // ISO 9141-2 engine: the default header, nothing to switch.
                assert!(result.is_ok(), "protocol {proto}: {result:?}");
                assert_eq!(cmds, vec![request], "protocol {proto} header {header:?}");
                continue;
            }
            assert!(
                result.is_ok(),
                "protocol {proto} header {header:?}: {result:?}"
            );
            assert_eq!(
                cmds,
                vec![
                    format!("ATSH{expect}"),
                    request.to_string(),
                    (if proto == "4" || proto == "5" {
                        "ATSHC233F1"
                    } else {
                        "ATSH686AF1"
                    })
                    .to_string()
                ],
                "protocol {proto} header {header:?}"
            );
        }
    }
}

#[test]
fn can_resolves_named_units_and_leaves_auto_alone() {
    let _lang = language(Language::English);
    let mut rig = DemoRig::new(600.0);
    for (header, expect) in [("PCM", "ATSH7E0"), ("TCM", "ATSH7E1"), ("ABS", "ATSH760")] {
        rig.clear_sent();
        let pid = symbolic_pid("Named", "2216C1", header);
        let _ = read_custom(&mut rig.elm, &pid);
        let cmds = sent_commands(&rig.sent());
        assert!(cmds.iter().any(|c| c == expect), "{header}: {cmds:?}");
        assert!(cmds.iter().any(|c| c == "ATSH7DF"), "{header}: {cmds:?}");
    }

    // Auto on CAN keeps the existing default addressing.
    rig.clear_sent();
    let auto = symbolic_pid("Auto", "2216C1", "");
    let _ = read_custom(&mut rig.elm, &auto);
    let cmds = sent_commands(&rig.sent());
    assert!(!cmds.iter().any(|c| c.starts_with("ATSH7E0")), "{cmds:?}");
}

#[test]
fn abs_of_a_torque_list_is_only_asked_at_760_on_a_ford() {
    let _lang = language(Language::English);
    let mut rig = DemoRig::new(600.0);
    let pid = symbolic_pid("Wheel", "223987", "ABS");
    for (family, asked) in [("FORD", true), ("", true), ("VAG", false)] {
        rig.clear_sent();
        let mut reader = CustomPidReader::new(&mut rig.elm);
        reader.set_brand_family(family);
        let readings = reader.read_all(std::slice::from_ref(&pid));
        drop(reader);
        let cmds = sent_commands(&rig.sent());
        assert_eq!(
            cmds.iter().any(|c| c == "ATSH760"),
            asked,
            "{family}: {cmds:?}"
        );
        assert_eq!(
            readings[0].error.contains("only right for Ford"),
            !asked,
            "{family}: {}",
            readings[0].error
        );
    }
}

#[test]
fn baro_and_references_to_other_values_are_computed_after_the_round() {
    let _lang = language(Language::English);
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
        Battery Current,BC,220101,A,0,255,A,7E4\n\
        Double Current,DC,,val{battery current}*2,0,500,A,\n\
        Speed Plus,SP,220102,A+[0D],0,500,,7E4\n\
        Boost,BO,220103,A-BARO(),-20,30,psi,7E4\n\
        Chained,CH,,val{Double Current}+[33],0,500,,\n\
        Missing,MI,,val{Nowhere}+1,0,1,,\n\
        Loop A,LA,,val{Loop B}+1,0,1,,\n\
        Loop B,LB,,val{Loop A}+1,0,1,,\n";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(pids.len(), 8);

    let mut car = ScriptCar::new();
    car.set_frames("7E4|220101", &["7EC0462010164"]);
    car.set_frames("7E4|220102", &["7EC046201020A"]);
    car.set_frames("7E4|220103", &["7EC046201031E"]);
    car.set_frames("7DF|010D", &["7E804410D3200"]);
    car.set_frames("7DF|0133", &["7E80441336400"]);
    let readings = CustomPidReader::new(&mut car.elm).read_all(&pids);
    let show = |i: usize| {
        format!(
            "{} ok={} value={} error={}",
            pids[i].name, readings[i].ok, readings[i].value.value, readings[i].error
        )
    };
    assert!(readings[0].ok, "{}", show(0));
    assert_eq!(readings[0].value.value, 100.0);
    assert!(readings[1].ok, "{}", show(1));
    assert_eq!(readings[1].value.value, 200.0);
    assert!(readings[2].ok, "{}", show(2));
    assert_eq!(readings[2].value.value, 60.0); // 10 + speed 50
    assert!(readings[3].ok, "{}", show(3));
    let baro = 100.0 * 0.145_037_737_7;
    assert!(approx(readings[3].value.value, 30.0 - baro), "{}", show(3));
    assert!(readings[4].ok, "{}", show(4));
    assert_eq!(readings[4].value.value, 300.0); // 200 + 100 kPa
    assert!(!readings[5].ok, "{}", show(5));
    assert!(readings[5].error.contains("Nowhere"), "{}", show(5));
    assert!(
        !readings[6].ok && !readings[7].ok,
        "{} / {}",
        show(6),
        show(7)
    );
    // Two values that refer to each other are a circle, not an unknown name.
    for i in [6, 7] {
        assert_eq!(
            readings[i].error,
            "The references form a circle.",
            "{}",
            show(i)
        );
    }
    assert_ne!(readings[5].error, "The references form a circle.");

    // Without PID 0133, BARO() gives the invalid marker.
    let mut car = ScriptCar::new();
    car.set_frames("7E4|220103", &["7EC046201031E"]);
    let readings = CustomPidReader::new(&mut car.elm).read_all(&pids[3..4]);
    assert!(!readings[0].ok);
    assert!(readings[0].invalid);
    assert!(readings[0].value.value.is_nan());
    assert_eq!(readings[0].value.text, "#");
}

// Canonical CAN answers to 0133: 7E8 03 41 33 <kPa>, padded by AA.
const BARO_99: &str = "7E803413363AAAAAAAA";
const BARO_85: &str = "7E803413355AAAAAAAA";

fn baro_pids() -> Vec<CustomPid> {
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
        Air pressure,AP,,BARO(),0,20,psi,\n\
        Boost,BO,220103,A-BARO(),-20,30,psi,7E4\n";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(pids.len(), 2);
    pids
}

#[test]
fn a_row_that_only_shows_baro_needs_no_mode_and_pid() {
    let _lang = language(Language::English);
    let pids = baro_pids();
    assert_eq!(pids[0].request, "");
    assert_eq!(pids[0].equation, "BARO()");
    // Saved lists are read again through the same parser.
    let (again, errors) = parse_torque_csv(&write_torque_csv(&pids), USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(again.len(), 2);

    // A formula without a request that reads data bytes is still refused.
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
        Byte,BY,,A+BARO(),0,20,psi,\n\
        Plain,PL,,A,0,20,,\n";
    let (refused, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(errors.len(), 2, "{errors:?}");
}

fn baro_car() -> ScriptCar {
    let car = ScriptCar::new();
    assert!(car.connected);
    car.set_frames("7E4|220103", &["7EC046201031E"]); // 30 psi
    car
}

/// One round with a new reader, as live polling does.
fn baro_round(car: &mut ScriptCar) -> Vec<caruspex_record::CustomReading> {
    CustomPidReader::new(&mut car.elm).read_all(&baro_pids())
}

fn assert_baro(readings: &[caruspex_record::CustomReading], kpa: f64) {
    let psi = kpa * 0.145_037_737_7;
    assert_eq!(readings.len(), 2);
    assert!(readings[0].ok, "{}", readings[0].error);
    assert!(
        approx(readings[0].value.value, psi),
        "{} instead of {psi}",
        readings[0].value.value
    );
    assert!(readings[1].ok, "{}", readings[1].error);
    assert!(
        approx(readings[1].value.value, 30.0 - psi),
        "{} instead of {}",
        readings[1].value.value,
        30.0 - psi
    );
}

fn assert_no_baro(readings: &[caruspex_record::CustomReading]) {
    assert_eq!(readings.len(), 2);
    for r in readings {
        assert!(!r.ok && r.invalid, "{r:?}");
        assert!(r.value.value.is_nan(), "{r:?}");
        assert_eq!(r.value.text, "#", "{r:?}");
    }
}

#[test]
fn baro_is_the_pressure_the_car_answers_to_0133() {
    let _lang = language(Language::English);
    for headers in [false, true] {
        let mut car = baro_car();
        car.elm.set_headers(headers);
        car.set_frames("7DF|0133", &[BARO_99]);
        car.clear_sent();
        assert_baro(&baro_round(&mut car), 99.0);
        assert_eq!(car.count("0133"), 1); // once for both formulas

        car.elm.set_headers(headers);
        car.set_frames("7DF|0133", &[BARO_85]);
        assert_baro(&baro_round(&mut car), 85.0);
    }
}

#[test]
fn baro_is_invalid_when_the_car_never_answers_0133() {
    let _lang = language(Language::English);
    let mut car = baro_car();
    // NO DATA, zero pressure, an answer without data, a negative answer and
    // the answer to another PID all give no pressure.
    let answers: [&[&str]; 6] = [
        &[],
        &["7E803413300AAAAAAAA"],
        &["7E8024133AAAAAAAAAA"],
        &["7E8037F0112AAAAAAAA"],
        &["7E803410D32AAAAAAAA"],
        &[],
    ];
    for answer in answers {
        if answer.is_empty() {
            car.remove_frames("7DF|0133");
        } else {
            car.set_frames("7DF|0133", answer);
        }
        assert_no_baro(&baro_round(&mut car));
    }

    // A car that reports its supported PIDs without 0133 is not asked.
    car.clear_sent();
    let readings = {
        let mut reader = CustomPidReader::new(&mut car.elm);
        reader.set_supported_pids(BTreeSet::from([0x0C, 0x0D]));
        reader.read_all(&baro_pids())
    };
    assert_no_baro(&readings);
    assert_eq!(car.count("0133"), 0);

    // The first real answer gives the pressure.
    car.set_frames("7DF|0133", &[BARO_99]);
    assert_baro(&baro_round(&mut car), 99.0);
}

#[test]
fn baro_keeps_the_last_answered_0133_for_the_whole_connection() {
    let _lang = language(Language::English);
    let mut car = baro_car();
    car.set_frames("7DF|0133", &[BARO_99]);
    assert_baro(&baro_round(&mut car), 99.0);

    car.remove_frames("7DF|0133");
    for _ in 0..5 {
        assert_baro(&baro_round(&mut car), 99.0);
    }
    for answer in [
        "7E803413300AAAAAAAA",
        "7E8024133AAAAAAAAAA",
        "7E8037F0112AAAAAAAA",
    ] {
        car.set_frames("7DF|0133", &[answer]);
        assert_baro(&baro_round(&mut car), 99.0);
    }

    // Borrowing the adapter for other units and giving it back continues the
    // same connection.
    car.remove_frames("7DF|0133");
    let port = car.elm.lend_transport().unwrap();
    car.elm.take_up_again(port).unwrap();
    assert_baro(&baro_round(&mut car), 99.0);

    car.set_frames("7DF|0133", &[BARO_85]);
    {
        let mut reader = CustomPidReader::new(&mut car.elm);
        assert_baro(&reader.read_all(&baro_pids()), 85.0);
    }
    car.remove_frames("7DF|0133");
    assert_baro(&baro_round(&mut car), 85.0);
}

#[test]
fn a_new_connection_starts_without_a_kept_barometric_pressure() {
    let _lang = language(Language::English);
    let mut car = baro_car();

    // Disconnect, then connect the same adapter again.
    car.set_frames("7DF|0133", &[BARO_99]);
    assert_baro(&baro_round(&mut car), 99.0);
    car.elm.disconnect();
    assert_eq!(car.elm.baro_kpa(), None);
    car.remove_frames("7DF|0133");
    let next = car.transport();
    car.elm.connect(next, "6").unwrap();
    assert_no_baro(&baro_round(&mut car));

    // Connect again without disconnecting before.
    car.set_frames("7DF|0133", &[BARO_85]);
    assert_baro(&baro_round(&mut car), 85.0);
    car.remove_frames("7DF|0133");
    let next = car.transport();
    car.elm.connect(next, "6").unwrap();
    assert_no_baro(&baro_round(&mut car));

    // Another adapter's connection shares nothing with this one.
    car.set_frames("7DF|0133", &[BARO_99]);
    assert_baro(&baro_round(&mut car), 99.0);
    let mut other = baro_car();
    assert_no_baro(&baro_round(&mut other));

    // A connection to a truck is a new connection too.
    let truck = car.transport();
    let _ = car.elm.connect_j1939(truck, &[]);
    assert_eq!(car.elm.baro_kpa(), None);

    car.remove_frames("7DF|0133");
    let next = car.transport();
    car.elm.connect(next, "6").unwrap();
    assert_no_baro(&baro_round(&mut car));
    car.set_frames("7DF|0133", &[BARO_85]);
    assert_baro(&baro_round(&mut car), 85.0);
}

/// A Mode 22 value without a header that needs the extended session is not
/// read: entering the session needs the address of one control unit, and a
/// value without a header names none. So it never reaches the session
/// request, which applies the broadcast order as well.
#[test]
fn session_value_without_header_is_not_read_without_an_address() {
    use caruspex_record::ExtendedSessions;
    let _lang = language(Language::English);
    let value = CustomPid {
        name: "Level".into(),
        request: "221001".into(),
        equation: "A".into(),
        session: 3,
        ..CustomPid::default()
    };
    let mut car = ScriptCar::new();
    assert!(car.connected);
    assert!(car.elm.set_headers(true));
    car.set_frames("7DF|1003", &["7E8025003", "7E9025003"]);
    car.set_frames("7DF|221001", &["7E90462100128", "7E80462100164"]);
    let mut sessions = ExtendedSessions::new();
    car.clear_sent();
    let readings = CustomPidReader::new(&mut car.elm)
        .read_all_with(std::slice::from_ref(&value), Some(&mut sessions));
    assert!(!readings[0].ok, "{readings:?}");
    assert_eq!(readings[0].error, "Invalid address.", "{readings:?}");
    assert_eq!(car.count("221001"), 0);
    assert_eq!(car.count("1003"), 0);
}

#[test]
fn lookup_dynamic_bounds_and_brace_bits_accept_cross_pid_references() {
    let _lang = language(Language::English);
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header
        RPM,RPM,220101,A*100,0,8000,rpm,7E4
        Oil Pressure,OP,220102,A,0,100,psi,7E4
        Status,ST,220103,A,0,255,,7E4
        Oil Warn,OW,,LOOKUP(val{Oil Pressure}:1:(val{RPM}*0.01)~80=0),0,1,,
        Status Bit 3,SB3,,{val{Status}:3},0,1,,
";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(pids.len(), 5);

    // Oil pressure 35 psi at 2500 RPM: range is 25..=80 -> 0 (OK); Status 0x08 -> bit 3 is 1.
    let mut car = ScriptCar::new();
    car.set_frames("7E4|220101", &["7EC0462010119"]); // 25 * 100 = 2500 RPM
    car.set_frames("7E4|220102", &["7EC0462010223"]); // 35 psi
    car.set_frames("7E4|220103", &["7EC0462010308"]); // 0x08
    let readings = CustomPidReader::new(&mut car.elm).read_all(&pids);
    assert!(readings[3].ok, "{}", readings[3].error);
    assert_eq!(readings[3].value.value, 0.0);
    assert!(readings[4].ok, "{}", readings[4].error);
    assert_eq!(readings[4].value.value, 1.0);

    // Oil pressure 20 psi at 2500 RPM: below dynamic lower bound 25 -> 1 (warning).
    let mut car = ScriptCar::new();
    car.set_frames("7E4|220101", &["7EC0462010119"]); // 2500 RPM
    car.set_frames("7E4|220102", &["7EC0462010214"]); // 20 psi
    car.set_frames("7E4|220103", &["7EC0462010304"]); // 0x04 -> bit 3 is 0
    let readings = CustomPidReader::new(&mut car.elm).read_all(&pids);
    assert!(readings[3].ok, "{}", readings[3].error);
    assert_eq!(readings[3].value.value, 1.0);
    assert!(readings[4].ok, "{}", readings[4].error);
    assert_eq!(readings[4].value.value, 0.0);
}

#[test]
fn stateful_averaging_and_delay_primitives() {
    let _lang = language(Language::English);
    let mut state = EquationState::new();

    // AVG(N:expr) and comma separator AVG(N, expr), case-insensitive
    let avg_colon = TorqueEquation::new("AVG(3:A)");
    let avg_comma = TorqueEquation::new("avg(3, A)");
    assert!(avg_colon.ok() && avg_colon.uses_state());
    assert!(avg_comma.ok() && avg_comma.uses_state());
    assert_eq!(
        avg_colon.evaluate_at(&[10], &mut state, 1, 0.0).unwrap(),
        10.0
    );
    assert_eq!(
        avg_colon.evaluate_at(&[20], &mut state, 1, 1.0).unwrap(),
        15.0
    );
    assert_eq!(
        avg_colon.evaluate_at(&[30], &mut state, 1, 2.0).unwrap(),
        20.0
    );
    assert_eq!(
        avg_colon.evaluate_at(&[60], &mut state, 1, 3.0).unwrap(),
        110.0 / 3.0
    );
    assert_eq!(
        avg_comma.evaluate_at(&[12], &mut state, 2, 0.0).unwrap(),
        12.0
    );
    assert_eq!(
        avg_comma.evaluate_at(&[24], &mut state, 2, 1.0).unwrap(),
        18.0
    );

    // RAVG(expr)
    let ravg = TorqueEquation::new("RAVG(A)");
    assert!(ravg.ok() && ravg.uses_state());
    assert_eq!(ravg.evaluate_at(&[10], &mut state, 3, 0.0).unwrap(), 10.0);
    assert_eq!(ravg.evaluate_at(&[20], &mut state, 3, 1.0).unwrap(), 15.0);
    assert_eq!(ravg.evaluate_at(&[30], &mut state, 3, 2.0).unwrap(), 20.0);
    assert_eq!(ravg.evaluate_at(&[60], &mut state, 3, 3.0).unwrap(), 30.0);

    // TAVG(seconds:expr)
    let tavg = TorqueEquation::new("TAVG(10:A)");
    assert!(tavg.ok() && tavg.uses_state());
    assert_eq!(tavg.evaluate_at(&[0], &mut state, 4, 0.0).unwrap(), 0.0);
    let v1 = tavg.evaluate_at(&[100], &mut state, 4, 10.0).unwrap();
    let expected_v1 = 100.0 * (1.0 - (-1.0_f64).exp());
    assert!(approx(v1, expected_v1), "v1={v1} expected={expected_v1}");
    let v2 = tavg.evaluate_at(&[100], &mut state, 4, 20.0).unwrap();
    let expected_v2 = expected_v1 + (1.0 - (-1.0_f64).exp()) * (100.0 - expected_v1);
    assert!(approx(v2, expected_v2), "v2={v2} expected={expected_v2}");

    // EWMAF(weight:expr)
    let ewmaf = TorqueEquation::new("EWMAF(0.25:A)");
    assert!(ewmaf.ok() && ewmaf.uses_state());
    assert_eq!(
        ewmaf.evaluate_at(&[100], &mut state, 5, 0.0).unwrap(),
        100.0
    );
    assert_eq!(
        ewmaf.evaluate_at(&[200], &mut state, 5, 1.0).unwrap(),
        125.0
    );
    assert_eq!(
        ewmaf.evaluate_at(&[200], &mut state, 5, 2.0).unwrap(),
        143.75
    );

    // RDLY(N:expr)
    let rdly = TorqueEquation::new("RDLY(2:A)");
    assert!(rdly.ok() && rdly.uses_state());
    assert_eq!(rdly.evaluate_at(&[10], &mut state, 6, 0.0).unwrap(), 10.0);
    assert_eq!(rdly.evaluate_at(&[20], &mut state, 6, 1.0).unwrap(), 10.0);
    assert_eq!(rdly.evaluate_at(&[30], &mut state, 6, 2.0).unwrap(), 10.0);
    assert_eq!(rdly.evaluate_at(&[40], &mut state, 6, 3.0).unwrap(), 20.0);
    assert_eq!(rdly.evaluate_at(&[50], &mut state, 6, 4.0).unwrap(), 30.0);

    // TDLY(seconds:expr)
    let tdly = TorqueEquation::new("TDLY(5:A)");
    assert!(tdly.ok() && tdly.uses_state());
    // 0 until 5 seconds of readings are stored, then the reading from 5
    // seconds ago (the newest one at or before now - 5 s).
    assert_eq!(tdly.evaluate_at(&[10], &mut state, 7, 100.0).unwrap(), 0.0);
    assert_eq!(tdly.evaluate_at(&[80], &mut state, 7, 102.0).unwrap(), 0.0);
    assert_eq!(tdly.evaluate_at(&[90], &mut state, 7, 104.9).unwrap(), 0.0);
    assert_eq!(tdly.evaluate_at(&[95], &mut state, 7, 105.0).unwrap(), 10.0);
    assert_eq!(tdly.evaluate_at(&[42], &mut state, 7, 106.0).unwrap(), 10.0);
    assert_eq!(tdly.evaluate_at(&[42], &mut state, 7, 107.0).unwrap(), 80.0);
    assert_eq!(tdly.evaluate_at(&[50], &mut state, 7, 110.0).unwrap(), 95.0);
    assert_eq!(tdly.evaluate_at(&[60], &mut state, 7, 111.0).unwrap(), 42.0);
    // Without state (a one-shot scan) there is no earlier reading: 0.
    assert_eq!(tdly.evaluate(&[10]).unwrap(), 0.0);
    // After a reset the delay starts again.
    state.reset_pid(7);
    assert_eq!(tdly.evaluate_at(&[70], &mut state, 7, 120.0).unwrap(), 0.0);
    assert_eq!(tdly.evaluate_at(&[71], &mut state, 7, 125.0).unwrap(), 70.0);
}

#[test]
fn stateful_time_integral_rate_tot_minmax_and_slew() {
    let _lang = language(Language::English);
    let mut state = EquationState::new();

    // TOT(0:expr) total seconds since reset
    let tot_all = TorqueEquation::new("TOT(0:A)");
    assert!(tot_all.ok() && tot_all.uses_state());
    assert_eq!(tot_all.evaluate_at(&[1], &mut state, 10, 0.0).unwrap(), 0.0);
    assert_eq!(tot_all.evaluate_at(&[1], &mut state, 10, 2.5).unwrap(), 2.5);
    assert_eq!(tot_all.evaluate_at(&[0], &mut state, 10, 5.0).unwrap(), 2.5);
    assert_eq!(tot_all.evaluate_at(&[1], &mut state, 10, 9.0).unwrap(), 6.5);

    // TOT(window:expr) trailing window
    let tot_win = TorqueEquation::new("TOT(10:A)");
    assert_eq!(tot_win.evaluate_at(&[1], &mut state, 11, 0.0).unwrap(), 0.0);
    assert_eq!(tot_win.evaluate_at(&[1], &mut state, 11, 4.0).unwrap(), 4.0);
    assert_eq!(tot_win.evaluate_at(&[0], &mut state, 11, 8.0).unwrap(), 4.0);
    // At t=12, cutoff is 2.0, so [0,4] contributes 2.0s; [8,12] active adds 4.0s => 6.0s.
    assert!(approx(
        tot_win.evaluate_at(&[1], &mut state, 11, 12.0).unwrap(),
        6.0
    ));
    // At t=25 with inactive signal, cutoff is 15.0 => 0.0s.
    assert_eq!(
        tot_win.evaluate_at(&[0], &mut state, 11, 25.0).unwrap(),
        0.0
    );

    // INTEGRAL(expr) trapezoidal
    let integ = TorqueEquation::new("INTEGRAL(A)");
    assert!(integ.ok() && integ.uses_state());
    assert_eq!(integ.evaluate_at(&[10], &mut state, 12, 0.0).unwrap(), 0.0);
    assert_eq!(integ.evaluate_at(&[20], &mut state, 12, 2.0).unwrap(), 30.0);
    assert_eq!(integ.evaluate_at(&[20], &mut state, 12, 5.0).unwrap(), 90.0);

    // RATE(expr) derivative per second
    let rate = TorqueEquation::new("RATE(A)");
    assert!(rate.ok() && rate.uses_state());
    assert_eq!(rate.evaluate_at(&[10], &mut state, 13, 0.0).unwrap(), 0.0);
    assert_eq!(rate.evaluate_at(&[20], &mut state, 13, 2.0).unwrap(), 5.0);
    assert_eq!(rate.evaluate_at(&[14], &mut state, 13, 5.0).unwrap(), -2.0);
    assert_eq!(rate.evaluate_at(&[99], &mut state, 13, 5.0).unwrap(), 0.0);

    // RMIN(expr) and RMIN(0:expr) session min
    let rmin = TorqueEquation::new("RMIN(A)");
    let rmin_zero = TorqueEquation::new("RMIN(0:A)");
    assert!(rmin.ok() && rmin.uses_state());
    assert!(rmin_zero.ok() && rmin_zero.uses_state());
    assert_eq!(rmin.evaluate_at(&[50], &mut state, 14, 0.0).unwrap(), 50.0);
    assert_eq!(rmin.evaluate_at(&[30], &mut state, 14, 1.0).unwrap(), 30.0);
    assert_eq!(rmin.evaluate_at(&[80], &mut state, 14, 2.0).unwrap(), 30.0);
    assert_eq!(
        rmin_zero.evaluate_at(&[40], &mut state, 15, 0.0).unwrap(),
        40.0
    );
    assert_eq!(
        rmin_zero.evaluate_at(&[15], &mut state, 15, 50.0).unwrap(),
        15.0
    );
    assert_eq!(
        rmin_zero.evaluate_at(&[60], &mut state, 15, 100.0).unwrap(),
        15.0
    );

    // RMIN(seconds:expr) trailing window min
    let rmin_win = TorqueEquation::new("RMIN(10:A)");
    assert_eq!(
        rmin_win.evaluate_at(&[20], &mut state, 16, 0.0).unwrap(),
        20.0
    );
    assert_eq!(
        rmin_win.evaluate_at(&[50], &mut state, 16, 5.0).unwrap(),
        20.0
    );
    assert_eq!(
        rmin_win.evaluate_at(&[40], &mut state, 16, 10.0).unwrap(),
        20.0
    );
    // At t=12, cutoff=2.0 -> (0.0, 20) drops out, leaving (5, 50), (10, 40), (12, 45).
    assert_eq!(
        rmin_win.evaluate_at(&[45], &mut state, 16, 12.0).unwrap(),
        40.0
    );

    // RMAX(expr), RMAX(0:expr), and RMAX(seconds:expr)
    let rmax = TorqueEquation::new("RMAX(A)");
    let rmax_win = TorqueEquation::new("RMAX(10, A)");
    assert!(rmax.ok() && rmax.uses_state());
    assert!(rmax_win.ok() && rmax_win.uses_state());
    assert_eq!(rmax.evaluate_at(&[20], &mut state, 17, 0.0).unwrap(), 20.0);
    assert_eq!(rmax.evaluate_at(&[90], &mut state, 17, 1.0).unwrap(), 90.0);
    assert_eq!(rmax.evaluate_at(&[40], &mut state, 17, 2.0).unwrap(), 90.0);
    assert_eq!(
        rmax_win.evaluate_at(&[90], &mut state, 18, 0.0).unwrap(),
        90.0
    );
    assert_eq!(
        rmax_win.evaluate_at(&[30], &mut state, 18, 6.0).unwrap(),
        90.0
    );
    // At t=12, cutoff=2.0 -> (0.0, 90) drops out, leaving (6, 30) and (12, 55).
    assert_eq!(
        rmax_win.evaluate_at(&[55], &mut state, 18, 12.0).unwrap(),
        55.0
    );

    // SLEW(max_per_sec:expr)
    let slew = TorqueEquation::new("SLEW(2:A)");
    assert!(slew.ok() && slew.uses_state());
    assert_eq!(slew.evaluate_at(&[50], &mut state, 19, 0.0).unwrap(), 50.0);
    assert_eq!(slew.evaluate_at(&[100], &mut state, 19, 3.0).unwrap(), 56.0);
    assert_eq!(slew.evaluate_at(&[0], &mut state, 19, 5.0).unwrap(), 52.0);
    // SLEW with max_per_sec <= 0 holds previous value
    let slew_hold = TorqueEquation::new("SLEW(0:A)");
    assert_eq!(
        slew_hold.evaluate_at(&[40], &mut state, 20, 0.0).unwrap(),
        40.0
    );
    assert_eq!(
        slew_hold.evaluate_at(&[90], &mut state, 20, 5.0).unwrap(),
        40.0
    );

    // Stateless fallback matches first-sample semantics
    assert_eq!(
        TorqueEquation::new("AVG(5:A)").evaluate(&[42]).unwrap(),
        42.0
    );
    assert_eq!(
        TorqueEquation::new("SLEW(1:A)").evaluate(&[42]).unwrap(),
        42.0
    );
    assert_eq!(
        TorqueEquation::new("INTEGRAL(A)").evaluate(&[42]).unwrap(),
        0.0
    );
    assert_eq!(TorqueEquation::new("RATE(A)").evaluate(&[42]).unwrap(), 0.0);
    assert_eq!(
        TorqueEquation::new("TOT(10:A)").evaluate(&[1]).unwrap(),
        0.0
    );
}

#[test]
fn stateful_reset_pid_and_reset_all_and_composed_equations() {
    let _lang = language(Language::English);
    let mut state = EquationState::new();

    // Composed: SLEW(0.5:TAVG(10:A)) and RMAX(10:A)-RMIN(10:A)
    let composed = TorqueEquation::new("SLEW(0.5:TAVG(10:A))");
    let spread = TorqueEquation::new("RMAX(10:A)-RMIN(10:A)");
    assert!(composed.ok() && spread.ok());

    assert_eq!(
        composed.evaluate_at(&[20], &mut state, 100, 0.0).unwrap(),
        20.0
    );
    // At t=10, TAVG moves from 20 toward 100 (~70.57), SLEW caps step to +5.0 => 25.0.
    assert_eq!(
        composed.evaluate_at(&[100], &mut state, 100, 10.0).unwrap(),
        25.0
    );

    assert_eq!(
        spread.evaluate_at(&[20], &mut state, 200, 0.0).unwrap(),
        0.0
    );
    assert_eq!(
        spread.evaluate_at(&[60], &mut state, 200, 4.0).unwrap(),
        40.0
    );

    // Kick only PID 100: its next reading jumps straight to 100, while PID 200 keeps its window.
    state.reset_pid(100);
    assert_eq!(
        composed.evaluate_at(&[100], &mut state, 100, 11.0).unwrap(),
        100.0
    );
    assert_eq!(
        spread.evaluate_at(&[50], &mut state, 200, 8.0).unwrap(),
        40.0
    );

    // reset_all clears every PID.
    state.reset_all();
    assert!(state.is_empty());
    assert_eq!(
        spread.evaluate_at(&[50], &mut state, 200, 9.0).unwrap(),
        0.0
    );
}

#[test]
fn stateful_custom_pid_reader_multi_round_and_hkmc_soul_avg_syntax() {
    let _lang = language(Language::English);
    let text = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header
        004_CALC Instant Remaining Kilometers,RemKm,220101,A,0,255,km,7E4
        Avg Rem Km,AvgKm,,AVG(5:val{004_CALC Instant Remaining Kilometers}),0,255,km,
        Avg Abs Rem Km,AvgAbs,,AVG(15:ABS(val{004_CALC Instant Remaining Kilometers})),0,255,km,
        Smoothed Fuel,SmFuel,220102,SLEW(1:A),0,100,%,7E4
        Trip Integral,TripInt,,INTEGRAL(val{004_CALC Instant Remaining Kilometers}),0,10000,,
";
    let (pids, errors) = parse_torque_csv(text, USER_KEY_BASE);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(pids.len(), 5);

    let mut car = ScriptCar::new();
    let mut state = EquationState::new();

    // Round 1 at t=0s: RemKm=10, Fuel=20
    car.set_frames("7E4|220101", &["7EC046201010A"]);
    car.set_frames("7E4|220102", &["7EC0462010214"]);
    let r1 = CustomPidReader::new(&mut car.elm).read_all_with_state_at(
        &pids,
        None,
        Some(&mut state),
        0.0,
    );
    assert!(r1.iter().all(|r| r.ok), "{r1:?}");
    assert_eq!(r1[1].value.value, 10.0); // AVG(5:val{...})
    assert_eq!(r1[2].value.value, 10.0); // AVG(15:ABS(val{...}))
    assert_eq!(r1[3].value.value, 20.0); // SLEW(1:A)
    assert_eq!(r1[4].value.value, 0.0); // INTEGRAL

    // Round 2 at t=2s: RemKm=30, Fuel=80 (SLEW caps +1/s * 2s = +2 => 22)
    car.set_frames("7E4|220101", &["7EC046201011E"]);
    car.set_frames("7E4|220102", &["7EC0462010250"]);
    let r2 = CustomPidReader::new(&mut car.elm).read_all_with_state_at(
        &pids,
        None,
        Some(&mut state),
        2.0,
    );
    assert!(r2.iter().all(|r| r.ok), "{r2:?}");
    assert_eq!(r2[1].value.value, 20.0); // avg(10, 30)
    assert_eq!(r2[2].value.value, 20.0);
    assert_eq!(r2[3].value.value, 22.0);
    assert_eq!(r2[4].value.value, 40.0); // 0.5 * (10 + 30) * 2

    // Kick only Smoothed Fuel (pids[3].key): jumps immediately to 80 while AVG and INTEGRAL keep history.
    state.reset_pid(pids[3].key);
    let r3 = CustomPidReader::new(&mut car.elm).read_all_with_state_at(
        &pids,
        None,
        Some(&mut state),
        4.0,
    );
    assert!(r3.iter().all(|r| r.ok), "{r3:?}");
    assert!(approx(r3[1].value.value, 70.0 / 3.0)); // avg(10, 30, 30)
    assert_eq!(r3[3].value.value, 80.0); // kicked!
    assert_eq!(r3[4].value.value, 100.0); // 40 + 0.5*(30+30)*2

    // reset_all wipes every PID back to scratch.
    state.reset_all();
    let r4 = CustomPidReader::new(&mut car.elm).read_all_with_state_at(
        &pids,
        None,
        Some(&mut state),
        6.0,
    );
    assert!(r4.iter().all(|r| r.ok), "{r4:?}");
    assert_eq!(r4[1].value.value, 30.0);
    assert_eq!(r4[3].value.value, 80.0);
    assert_eq!(r4[4].value.value, 0.0);
}

#[test]
fn lookup_dynamic_bounds_accept_stateful_functions() {
    let _lang = language(Language::English);
    // Returns 1 when A is at or above its 3-sample moving average, 0 when below.
    let eq = TorqueEquation::new("LOOKUP(A:0:AVG(3:A)~255=1)");
    assert!(eq.ok(), "{}", eq.error());
    assert!(eq.uses_state());
    let mut state = EquationState::new();
    let eval_at = |state: &mut EquationState, a: u8, t: f64| -> f64 {
        eq.evaluate_at(&[a], state, 42, t).unwrap()
    };
    assert_eq!(eval_at(&mut state, 10, 0.0), 1.0); // avg=10, 10 in 10..=255
    assert_eq!(eval_at(&mut state, 20, 1.0), 1.0); // avg=15, 20 in 15..=255
    assert_eq!(eval_at(&mut state, 12, 2.0), 0.0); // avg=14, 12 < 14 -> default 0
    state.reset_pid(42);
    assert_eq!(eval_at(&mut state, 12, 3.0), 1.0); // reset: avg=12, 12 in 12..=255
}

#[test]
fn time_windows_keep_every_sample_past_1024_samples() {
    let _lang = language(Language::English);
    let mut state = EquationState::new();
    let n: u32 = 3000;
    let bytes = |v: u32| [(v >> 8) as u8, (v & 0xFF) as u8];

    // RMIN/RMAX over a window that holds all samples. The extreme is the
    // oldest sample, which a fixed queue of 1024 entries would have dropped.
    let rmin = TorqueEquation::new("RMIN(100000:A*256+B)");
    let rmax = TorqueEquation::new("RMAX(100000:A*256+B)");
    // Rising values: every sample stays a candidate for the minimum.
    for i in 0..n {
        let t = f64::from(i) * 0.1;
        let got = rmin
            .evaluate_at(&bytes(10 + i), &mut state, 300, t)
            .unwrap();
        assert_eq!(got, 10.0, "sample {i}");
    }
    // Falling values: every sample stays a candidate for the maximum.
    for i in 0..n {
        let t = f64::from(i) * 0.1;
        let got = rmax
            .evaluate_at(&bytes(5000 - i), &mut state, 301, t)
            .unwrap();
        assert_eq!(got, 5000.0, "sample {i}");
    }
    // The oldest sample leaves the window: the next one becomes the extreme.
    let after = 100000.0 + 0.05; // cutoff 0.05: only the sample at t=0 left the window
    assert_eq!(
        rmin.evaluate_at(&bytes(9000), &mut state, 300, after)
            .unwrap(),
        11.0
    );
    assert_eq!(
        rmax.evaluate_at(&bytes(0), &mut state, 301, after).unwrap(),
        4999.0
    );

    // TOT over a window that holds all samples, always on: every interval
    // counts, also past 1024 samples.
    let tot = TorqueEquation::new("TOT(100000:A)");
    for i in 0..=n {
        let t = f64::from(i) * 0.1;
        let got = tot.evaluate_at(&[1], &mut state, 302, t).unwrap();
        assert!(approx(got, t), "sample {i}: {got} != {t}");
    }

    // TOT that switches on and off every sample, more than 1024 on-intervals
    // inside the window: the total stays close to the exact on-time.
    let mut exact = 0.0;
    let mut last = 0.0;
    for i in 0..=n {
        let t = f64::from(i) * 0.1;
        let on = i % 2 == 0;
        if i > 0 && on {
            exact += t - last;
        }
        last = t;
        let got = tot
            .evaluate_at(&[u8::from(on)], &mut state, 303, t)
            .unwrap();
        assert!((got - exact).abs() <= 0.2, "sample {i}: {got} != {exact}");
    }
}

// ---------------------------------------------------------------------------
// ATSP4 that ends up on ISO 9141-2 (ATDP says "ISO 9141-2")
// ---------------------------------------------------------------------------

/// Connects with protocol 4 selected, while ATDP names the given protocol.
/// Protocol 4 (ISO 14230-4, 5 baud init) shares its slow initiation with
/// ISO 9141-2, and the key bytes of the car decide which one the ELM327
/// speaks.
fn connect_protocol4_elm(atdp: &'static str) -> (Elm327, Arc<Mutex<Vec<String>>>) {
    let sent = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = sent.clone();
    let iso9141 = atdp.contains("9141");
    let default = if iso9141 { "686AF1" } else { "C233F1" };
    let active_header = Arc::new(Mutex::new(String::from(default)));
    let hdr = active_header.clone();
    let transport = InterceptTransport::new(
        Box::new(DemoTransport::new(DemoOptions::default())),
        move |command| {
            seen.lock().unwrap().push(command.to_string());
            if let Some(h) = command.strip_prefix("ATSH") {
                *hdr.lock().unwrap() = h.to_string();
                return Some(answer(&["OK"]));
            }
            let cur = hdr.lock().unwrap().clone();
            let pcm = if iso9141 { "686AF1" } else { "8110F1" };
            Some(match command {
                "ATZ" => answer(&["ELM327 v1.5"]),
                "ATDP" => answer(&[atdp]),
                "ATDPN" => answer(&["4"]),
                "0100" => answer(&["41 00 BE 3E B8 10"]),
                // Standard requests only answer under the functional header
                // of the protocol the car really speaks.
                "010C" | "0111" if cur == default => answer(&["41 0C 0F A0"]),
                "2216C1" if cur == pcm || (iso9141 && cur == "6810F1") => answer(&["62 16 C1 80"]),
                "2211BD" if cur.ends_with("18F1") => answer(&["62 11 BD 01 00"]),
                c if c.starts_with("AT") => answer(&["OK"]),
                _ => answer(&["NO DATA"]),
            })
        },
    );
    let mut elm = Elm327::new();
    elm.connect(Box::new(transport), "4").expect("connects");
    assert_eq!(elm.protocol_id(), '4');
    sent.lock().unwrap().clear();
    (elm, sent)
}

#[test]
fn protocol4_that_speaks_iso9141_restores_686af1() {
    let _lang = language(Language::English);
    let (mut elm, sent) = connect_protocol4_elm("ISO 9141-2");
    // Gearbox on ISO 9141-2: 6818F1, then back to the functional 686AF1.
    let pid = symbolic_pid("Gearbox", "2211BD", "TCM");
    let value = read_custom(&mut elm, &pid).expect("reads the gearbox");
    assert_eq!(value.value, 1.0);
    assert_eq!(
        *sent.lock().unwrap(),
        vec!["ATSH6818F1", "2211BD", "ATSH686AF1"]
    );

    // The next standard request still gets an answer.
    sent.lock().unwrap().clear();
    let mut obd = Obd2::new(&mut elm);
    let rpm = obd.read_live(0x0C).expect("010C after the restore");
    assert!((rpm.value - 1000.0).abs() < 0.1);
    assert_eq!(*sent.lock().unwrap(), vec!["010C"]);
}

#[test]
fn protocol4_that_speaks_iso9141_asks_the_engine_at_686af1() {
    let _lang = language(Language::English);
    for header in ["", "PCM"] {
        let (mut elm, sent) = connect_protocol4_elm("ISO 9141-2");
        let pid = symbolic_pid("Engine", "2216C1", header);
        let value = read_custom(&mut elm, &pid).expect("reads the engine");
        assert_eq!(value.value, 128.0);
        // 686AF1 is the default header of ISO 9141-2: nothing to switch.
        assert_eq!(*sent.lock().unwrap(), vec!["2216C1"], "header {header:?}");
    }
}

#[test]
fn protocol4_that_speaks_iso9141_uses_the_iso9141_allowlist() {
    let _lang = language(Language::English);
    // KWP2000 physical header: not an ISO 9141-2 address.
    let (mut elm, sent) = connect_protocol4_elm("ISO 9141-2");
    let kwp = symbolic_pid("KWP", "2216C1", "8110F1");
    let err = read_custom(&mut elm, &kwp).unwrap_err();
    assert!(err.contains("not allowed on the open protocol"), "{err}");
    assert!(sent.lock().unwrap().is_empty());

    // ISO 9141-2 physical header of the engine.
    let (mut elm, sent) = connect_protocol4_elm("ISO 9141-2");
    let iso = symbolic_pid("ISO", "2216C1", "6810F1");
    read_custom(&mut elm, &iso).expect("6810F1 is allowed on ISO 9141-2");
    assert_eq!(
        *sent.lock().unwrap(),
        vec!["ATSH6810F1", "2216C1", "ATSH686AF1"]
    );
}

#[test]
fn protocol4_that_speaks_kwp2000_keeps_the_kwp_headers() {
    let _lang = language(Language::English);
    let (mut elm, sent) = connect_protocol4_elm("ISO 14230-4 (KWP 5BAUD)");
    let pid = symbolic_pid("Engine", "2216C1", "PCM");
    let value = read_custom(&mut elm, &pid).expect("reads the engine");
    assert_eq!(value.value, 128.0);
    assert_eq!(
        *sent.lock().unwrap(),
        vec!["ATSH8110F1", "2216C1", "ATSHC233F1"]
    );
}

struct NoOtherValues;

impl caruspex_record::EquationValues for NoOtherValues {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, _name: &str) -> Option<caruspex_record::EquationValue> {
        None
    }
    fn by_pid(&self, _pid: &str) -> Option<caruspex_record::EquationValue> {
        None
    }
}

/// The number of `equation`, or `None` when a value it needs is missing, or
/// the reason when it gives no valid result.
fn interp(
    equation: &str,
    data: &[u8],
    tables: &caruspex_record::LookupTables,
) -> Result<Option<f64>, String> {
    let eq = TorqueEquation::new(equation);
    assert!(eq.ok(), "{equation}: {}", eq.error());
    match eq.value_with_tables(data, &NoOtherValues, None, 0, 0.0, tables) {
        Ok(v) => Ok(v.number()),
        Err(caruspex_record::EquationFault::Invalid(why)) => Err(why),
        Err(_) => Ok(None),
    }
}

fn interp_tables() -> caruspex_record::LookupTables {
    caruspex_record::LookupTables::from([
        (
            "fuel_level".to_string(),
            vec![[0.0, 0.0], [64.0, 40.0], [255.0, 100.0]],
        ),
        ("empty".to_string(), vec![]),
        ("one".to_string(), vec![[1.0, 1.0]]),
        ("same_x".to_string(), vec![[0.0, 0.0], [0.0, 5.0]]),
        (
            "infinite".to_string(),
            vec![[0.0, 0.0], [f64::INFINITY, 5.0]],
        ),
    ])
}

#[test]
fn interp_interpolates_between_the_points() {
    let _lang = german();
    let none = caruspex_record::LookupTables::new();
    let curve = "INTERP(A:0=0:64=40:255=100)";
    assert_eq!(interp(curve, &[0], &none), Ok(Some(0.0)));
    assert_eq!(interp(curve, &[64], &none), Ok(Some(40.0)));
    assert_eq!(interp(curve, &[255], &none), Ok(Some(100.0)));
    assert_eq!(interp(curve, &[32], &none), Ok(Some(20.0)));
    // 64..255: 40 + (160 - 64) * 60 / 191
    let v = interp(curve, &[160], &none).unwrap().unwrap();
    assert!(approx(v, 40.0 + 96.0 * 60.0 / 191.0), "{v}");
    // An expression as input, and INTERP inside a calculation.
    assert_eq!(
        interp("INTERP(A*2:0=0:100=50)+1", &[25], &none),
        Ok(Some(26.0))
    );
    assert_eq!(interp("interp(A:0=0:100=10)", &[50], &none), Ok(Some(5.0)));
    // Flat parts stay flat.
    assert_eq!(
        interp("INTERP(A:0=5:10=5:20=15)", &[7], &none),
        Ok(Some(5.0))
    );
}

#[test]
fn interp_holds_the_nearest_end_outside_the_table() {
    let _lang = german();
    let none = caruspex_record::LookupTables::new();
    let curve = "INTERP(A:10=1:20=3)";
    assert_eq!(interp(curve, &[0], &none), Ok(Some(1.0)));
    assert_eq!(interp(curve, &[200], &none), Ok(Some(3.0)));
    assert_eq!(
        interp("INTERP(A-100:10=1:20=3)", &[0], &none),
        Ok(Some(1.0))
    );
    // Identity tables clamp like every other table.
    assert_eq!(
        interp("INTERP(A+100:0=0:255=255)", &[200], &none),
        Ok(Some(255.0))
    );
    assert_eq!(
        interp("INTERP(A-100:0=0:255=255)", &[50], &none),
        Ok(Some(0.0))
    );
    assert_eq!(
        interp("INTERP(A*256+B-32768:0=0:255=255)", &[0, 0], &none),
        Ok(Some(0.0))
    );
    assert_eq!(
        interp("INTERP(A*256+B:0=0:255=255)", &[0xFF, 0xFF], &none),
        Ok(Some(255.0))
    );
    assert_eq!(
        interp("INTERP(A:0=0:255=255)", &[77], &none),
        Ok(Some(77.0))
    );
    assert_eq!(
        interp("INTERP(A*256+B:0=0:65535=65535)", &[0x12, 0x34], &none),
        Ok(Some(0x1234 as f64))
    );
}

#[test]
fn interp_takes_points_in_any_order_and_falling_values() {
    let _lang = german();
    let none = caruspex_record::LookupTables::new();
    // x descending.
    assert_eq!(
        interp("INTERP(A:255=100:64=40:0=0)", &[32], &none),
        Ok(Some(20.0))
    );
    assert_eq!(interp("INTERP(A:20=3:10=1)", &[15], &none), Ok(Some(2.0)));
    // y falling: an inverted sender, about 4.5 V empty to about 0.5 V full.
    let inverted = "INTERP(A/51:0.5=100:4.5=0)";
    assert_eq!(interp(inverted, &[51 * 4], &none), Ok(Some(12.5)));
    // 2.5 V is halfway: 50.
    let half = (2.5 * 51.0) as u8;
    let v = interp(inverted, &[half], &none).unwrap().unwrap();
    assert!((v - 50.0).abs() < 0.5, "{v}");
    assert_eq!(interp(inverted, &[0], &none), Ok(Some(100.0)));
    assert_eq!(interp(inverted, &[255], &none), Ok(Some(0.0)));
}

/// A root of a negative number is no number. Looked up in a table it ended
/// the whole program.
#[test]
fn interp_refuses_an_input_that_is_no_number() {
    let _lang = german();
    for curve in [
        "INTERP((0-A)^0.5:0=0:1=1)",
        "INTERP((0-A)^0.5:0=0:B=1)",
        "INTERP((0-A)^0.5:'fuel_level')",
    ] {
        let equation = TorqueEquation::new(curve);
        assert!(equation.ok(), "{curve}: {}", equation.error());
        let value =
            equation.value_with_tables(&[4, 9], &NoOtherValues, None, 0, 0.0, &interp_tables());
        assert!(value.is_err(), "{curve}: {value:?}");
    }
}

#[test]
fn interp_works_with_signed_and_fractional_values() {
    let _lang = german();
    let none = caruspex_record::LookupTables::new();
    assert_eq!(
        interp("INTERP(A-40:-40=-10:0=10)", &[20], &none),
        Ok(Some(0.0))
    );
    assert_eq!(
        interp("INTERP(A-40:-40=-10:0=10)", &[0], &none),
        Ok(Some(-10.0))
    );
    assert_eq!(
        interp("INTERP(A/10:0.5=1.25:2.5=5.25)", &[15], &none),
        Ok(Some(3.25))
    );
    let v = interp("INTERP(A:-32768=-1:32767=1)", &[0], &none)
        .unwrap()
        .unwrap();
    assert!(approx(v, 1.0 / 65535.0), "{v}");
}

#[test]
fn interp_of_a_missing_value_is_missing() {
    let _lang = german();
    let none = caruspex_record::LookupTables::new();
    assert_eq!(
        interp("INTERP(val{Nothing}:0=0:10=10)", &[], &none),
        Ok(None)
    );
    assert_eq!(
        interp("HAS(INTERP(val{Nothing}:0=0:10=10))", &[], &none),
        Ok(Some(0.0))
    );
    let tables = interp_tables();
    assert_eq!(
        interp("INTERP(val{Nothing}:'fuel_level')", &[], &tables),
        Ok(None)
    );
}

#[test]
fn interp_looks_up_named_tables_of_the_car() {
    let _lang = german();
    let tables = interp_tables();
    assert_eq!(
        interp("INTERP(A:'fuel_level')", &[32], &tables),
        Ok(Some(20.0))
    );
    assert_eq!(
        interp("INTERP(A:'fuel_level')", &[64], &tables),
        Ok(Some(40.0))
    );
    assert_eq!(
        interp("INTERP(A:'fuel_level')", &[255], &tables),
        Ok(Some(100.0))
    );
    // An empty named table passes the input through, unclamped.
    assert_eq!(
        interp("INTERP(A:'empty')", &[200], &tables),
        Ok(Some(200.0))
    );
    assert_eq!(
        interp("INTERP(A-250:'empty')", &[0], &tables),
        Ok(Some(-250.0))
    );
    // Without the tables of a car, and for a name the car does not have.
    let none = caruspex_record::LookupTables::new();
    let e = interp("INTERP(A:'fuel_level')", &[32], &none).unwrap_err();
    assert!(e.contains("fuel_level"), "{e}");
    let e = interp("INTERP(A:'other')", &[32], &tables).unwrap_err();
    assert!(e.contains("other"), "{e}");
    // Tables that are not valid.
    for name in ["one", "same_x", "infinite"] {
        let e = interp(&format!("INTERP(A:'{name}')"), &[32], &tables).unwrap_err();
        assert!(e.contains(name), "{name}: {e}");
    }
}

#[test]
fn interp_refuses_broken_tables() {
    let _lang = german();
    let none = caruspex_record::LookupTables::new();
    // Inline points need at least two, and a table.
    assert!(!parses("INTERP(A)"));
    assert!(!parses("INTERP(A:0=0)"));
    assert!(!parses("INTERP(A:0=0:1)"));
    assert!(!parses("INTERP(A:'')"));
    assert!(!parses("INTERP(A:'fuel_level':1=1)"));
    // Plain-number inline tables are checked and sorted once at parse time.
    assert!(!parses("INTERP(A:0=0:5=1:5=2)"));
    assert!(!parses("INTERP(A:5=2:0=0:5=1)"));
    // Dynamic inline points that end up with the same x are rejected on evaluation.
    assert!(interp("INTERP(A:0=0:(A+4)=1:5=2)", &[1], &none).is_err());
    // Named tables are sorted once when stored.
    let mut unsorted = caruspex_record::LookupTables::new();
    unsorted.insert("u".into(), vec![[255.0, 100.0], [0.0, 0.0], [64.0, 40.0]]);
    assert_eq!(
        unsorted.points("u"),
        Some(&[[0.0, 0.0], [64.0, 40.0], [255.0, 100.0]][..])
    );
    // A point that is not a finite number.
    assert!(interp("INTERP(A:0=0:5=(1/0))", &[1], &none).is_err());
    // LOOKUP is unchanged.
    assert_eq!(eval("LOOKUP(A::1=0:4=1)", &[4]), 1.0);
}

#[test]
fn interp_named_tables_reach_the_reader() {
    let _lang = german();
    let mut rig = DemoRig::new(600.0);
    let pid = CustomPid {
        name: "Fuel curve".to_string(),
        request: "010C".to_string(),
        equation: "INTERP(A*256+B:'fuel_level')".to_string(),
        ..CustomPid::default()
    };
    let without = {
        let mut reader = CustomPidReader::new(&mut rig.elm);
        reader.read(&pid).unwrap_err()
    };
    assert!(without.contains("fuel_level"), "{without}");
    let with = {
        let mut reader = CustomPidReader::new(&mut rig.elm);
        reader.set_lookup_tables(interp_tables());
        reader.read(&pid).expect("named table")
    };
    let raw = {
        let mut reader = CustomPidReader::new(&mut rig.elm);
        reader
            .read(&CustomPid {
                equation: "A*256+B".to_string(),
                ..pid.clone()
            })
            .expect("raw")
    };
    let tables = interp_tables();
    let points = tables.points("fuel_level").expect("sorted table");
    let x = raw.value;
    let want = if x <= points[0][0] {
        points[0][1]
    } else if x >= points[2][0] {
        points[2][1]
    } else if x <= points[1][0] {
        points[1][1] * x / points[1][0]
    } else {
        points[1][1]
            + (x - points[1][0]) * (points[2][1] - points[1][1]) / (points[2][0] - points[1][0])
    };
    assert!(approx(with.value, want), "{} {want}", with.value);
}

/// Two odometers at the same address, and formulas by address and by name.
const TWO_ODOMETERS: &str = "Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header\n\
    Cluster odometer,Cluster,221011,A,0,255,km,720\n\
    ABS odometer,ABS odo,221011,A,0,255,km,760\n\
    By address,BA,,[221011],0,255,km,\n\
    By name,BN,,val{ABS odo},0,255,km,\n";

fn odometer_car() -> ScriptCar {
    let car = ScriptCar::new();
    car.set_frames("720|221011", &["7280462101164"]); // 100
    car.set_frames("760|221011", &["7680462101132"]); // 50
    car
}

#[test]
fn a_reference_does_not_depend_on_the_order_of_the_round() {
    let _lang = language(Language::English);
    let (pids, _) = parse_torque_csv(TWO_ODOMETERS, USER_KEY_BASE);
    for round in [[0, 1, 2, 3], [1, 0, 2, 3], [3, 2, 1, 0]] {
        let round: Vec<CustomPid> = round.iter().map(|&i| pids[i].clone()).collect();
        let mut car = odometer_car();
        let readings = CustomPidReader::new(&mut car.elm).read_all(&round);
        let value = |name: &str| {
            let i = round.iter().position(|p| p.name == name).unwrap();
            assert!(readings[i].ok, "{name}: {}", readings[i].error);
            readings[i].value.value
        };
        assert_eq!((value("By address"), value("By name")), (100.0, 50.0));
    }
}

#[test]
fn what_the_saved_list_means_is_not_replaced_by_another_value() {
    let _lang = language(Language::English);
    let (pids, _) = parse_torque_csv(TWO_ODOMETERS, USER_KEY_BASE);
    let mut sources = Sources::default();
    assert_eq!(sources.of(&pids[2].equation, &pids), [&pids[0]]);
    let mut car = odometer_car();
    let mut reader = CustomPidReader::new(&mut car.elm);
    reader.set_sources(sources);
    // The cluster is not in this round.
    let readings = reader.read_all(&pids[1..3]);
    assert!(readings[0].ok);
    assert!(!readings[1].ok, "{}", readings[1].value.value);
}

#[test]
fn built_in_values_are_found_by_their_english_names_in_every_language() {
    let formula = |name: &str| CustomPid {
        name: "Mine".into(),
        key: USER_KEY_BASE,
        equation: format!("val{{{name}}}"),
        ..CustomPid::default()
    };
    let german = {
        let _lang = language(Language::German);
        pack_pids("caruspex-demo")
    };
    let named = pack_values_en("caruspex-demo");
    for lang in [Language::German, Language::French] {
        let _lang = language(lang);
        let pack = pack_pids("caruspex-demo");
        for v in &named {
            for name in [&v.name_en, &v.short_en] {
                let equation = formula(name).equation;
                let found = equation_sources(&equation, &pack);
                assert_eq!(found.len(), 1, "{lang:?} {name}");
                assert_eq!(found[0].key, v.pid.key, "{lang:?} {name}");
            }
        }
    }
    // The translated names work as well while that language is active.
    let _lang = language(Language::German);
    let equation = formula(&german[1].name).equation;
    assert_eq!(equation_sources(&equation, &german)[0].key, german[1].key);
}

#[test]
fn values_from_the_garage_are_found_through_others() {
    let value = |key: i32, name: &str, request: &str, equation: &str| CustomPid {
        key,
        name: name.into(),
        request: request.into(),
        equation: equation.into(),
        ..CustomPid::default()
    };
    let list = [
        value(1, "Rest", "", "val{Litres} / 2"),
        value(2, "Litres", "", "[221001] * Car{TankCapacity} / 100"),
        value(3, "Level", "221001", "A"),
        value(4, "Text", "221002", "if(A = 1, 'car{Note}', 'x')"),
        value(5, "Double", "", "val{Level} * 2"),
        value(6, "Loop", "", "val{Loop} + val{Rest}"),
    ];
    let sources = caruspex_record::Sources::default();
    assert_eq!(
        sources.from_garage(&list, |_| false, |_| false),
        [true, true, false, false, false, true]
    );
    assert_eq!(
        sources.from_garage(&list[2..5], |_| false, |_| false),
        [false; 3]
    );
    // Also behind RAW(), behind a PID that a chain delivers, and behind a
    // value with a chain of its own.
    let list = [
        value(1, "Raw", "", "RAW(val{Litres})"),
        value(2, "Litres", "", "car{TankCapacity}"),
        value(3, "Coolant", "", "[0105] + 1"),
        value(4, "Level", "221001", "A"),
        value(5, "Double", "", "RAW(val{Level}) * 2"),
        value(6, "Air", "", "[010F]"),
    ];
    assert_eq!(
        sources.from_garage(&list, |pid| pid == 0x05, |p| p.key == 4),
        [true, true, true, true, true, false]
    );
}

#[test]
fn only_different_values_make_a_reference_unclear() {
    let _lang = language(Language::English);
    let (pids, _) = parse_torque_csv(TWO_ODOMETERS, USER_KEY_BASE);
    let found = ambiguities(&pids[2].equation, &pids);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].reference, "[221011]");
    assert_eq!((found[0].used, &found[0].others), (0, &vec![1]));
    assert!(ambiguities(&pids[3].equation, &pids).is_empty());
    assert!(ambiguities("'[221011]'", &pids).is_empty());

    let first = CustomPid {
        name: "Oil".into(),
        request: "221001".into(),
        header: "7E0".into(),
        equation: "A".into(),
        unit: "%".into(),
        key: USER_KEY_BASE,
        ..CustomPid::default()
    };
    let unclear = |change: &dyn Fn(&mut CustomPid)| {
        let mut second = first.clone();
        second.name = "Other".into();
        second.key += 1;
        change(&mut second);
        !ambiguities("[221001]", &[first.clone(), second]).is_empty()
    };
    // The same value under another name, with another range or source.
    assert!(!unclear(&|_| {}));
    assert!(!unclear(&|p| p.response = "7E8".into()));
    assert!(!unclear(&|p| p.header = "7e0".into()));
    assert!(!unclear(&|p| p.request = "0221001".into()));
    assert!(!unclear(&|p| p.equation = " A ".into()));
    assert!(!unclear(&|p| {
        p.max_value = 9.0;
        p.source = "a list".into();
    }));
    assert!(unclear(&|p| p.response = "7E9".into()));
    assert!(unclear(&|p| p.header = "7E1".into()));
    assert!(unclear(&|p| p.header = String::new()));
    assert!(unclear(&|p| p.equation = "B".into()));
    assert!(unclear(&|p| p.unit = "V".into()));
    assert!(unclear(&|p| p.session = 3));
    assert!(unclear(&|p| p.no_value.from_above = Some(99.0)));
    assert!(unclear(&|p| p.address_bytes = Some(AddressBytes {
        target: 0x12,
        tester: 0xF1
    })));

    // A full name always wins over a short one, so that is clear. Two of the
    // same kind are not.
    let named = |name: &str, short: &str, equation: &str, key: i32| CustomPid {
        name: name.into(),
        short_name: short.into(),
        equation: equation.into(),
        key: USER_KEY_BASE + key,
        ..first.clone()
    };
    let list = [named("Water", "Oil", "B", 0), named("Oil", "O", "A", 1)];
    assert_eq!(equation_sources("val{Oil}", &list)[0].name, "Oil");
    assert!(ambiguities("val{Oil}", &list).is_empty());
    let list = [named("Oil ", "a", "B", 0), named("oil", "b", "A", 1)];
    assert_eq!(ambiguities("val{Oil}", &list)[0].reference, "val{Oil}");
}

#[test]
fn curve_hooks_note_input_only_for_named_inline_and_chain_owner() {
    use caruspex_record::{
        CurveSample, LookupTables, TorqueEquation, curve_owner, start_curve_samples,
        take_curve_samples,
    };
    struct NoValues;
    impl caruspex_record::EquationValues for NoValues {
        fn baro_psi(&self) -> Option<f64> {
            None
        }
        fn by_pid(&self, _: &str) -> Option<caruspex_record::EquationValue> {
            None
        }
        fn named(&self, _: &str) -> Option<caruspex_record::EquationValue> {
            None
        }
    }

    let tables = LookupTables::from([("fuel_level".to_string(), vec![[0.0, 0.0], [100.0, 50.0]])]);
    let eq_named = TorqueEquation::new("INTERP(A*100/255:'fuel_level')");
    let eq_inline = TorqueEquation::new("INTERP(A:0=0:100=50)");

    start_curve_samples();
    let out_named = eq_named
        .value_with_tables(&[255], &NoValues, None, 1001, 1.0, &tables)
        .unwrap();
    assert_eq!(out_named.number(), Some(50.0));
    {
        let _owner = curve_owner(0x2F);
        let out_inline = eq_inline
            .value_with_tables(&[80], &NoValues, None, -5, 1.0, &tables)
            .unwrap();
        assert_eq!(out_inline.number(), Some(40.0));
    }
    let samples = take_curve_samples();
    assert_eq!(
        samples,
        vec![
            CurveSample {
                name: "fuel_level".into(),
                x: 100.0,
                pid_key: 1001,
                owner: 1001,
            },
            CurveSample {
                name: String::new(),
                x: 80.0,
                pid_key: -5,
                owner: 0x2F,
            },
        ]
    );
}

/// Several control units answer a broadcast Mode 01 request, and the order
/// of their answers changes from one request to the next. A custom value
/// without a header takes the answer the standard reader takes: the
/// engine's (7E8), whatever the order. A value that names a header keeps
/// the first answer, as before.
#[test]
fn custom_value_without_header_takes_the_engines_answer_in_any_order() {
    let _lang = language(Language::English);
    // Engine 7E8: 60 km/h. Transmission 7E9: 40 km/h.
    let engine_first = ["7E803410D3C", "7E903410D28"];
    let transmission_first = ["7E903410D28", "7E803410D3C"];
    let speed = CustomPid {
        name: "Speed".into(),
        request: "010D".into(),
        equation: "A".into(),
        ..CustomPid::default()
    };
    let named = CustomPid {
        header: "7DF".into(),
        ..speed.clone()
    };

    let mut car = ScriptCar::new();
    assert!(car.connected);
    assert!(car.elm.set_headers(true));
    let mut custom = Vec::new();
    let mut standard = Vec::new();
    let mut with_header = Vec::new();
    for round in 0..4 {
        let frames: &[&str] = if round % 2 == 0 {
            &transmission_first
        } else {
            &engine_first
        };
        car.set_frames("7DF|010D", frames);
        custom.push(
            CustomPidReader::new(&mut car.elm)
                .read(&speed)
                .expect("custom speed reads")
                .value,
        );
        with_header.push(
            CustomPidReader::new(&mut car.elm)
                .read(&named)
                .expect("named speed reads")
                .value,
        );
        standard.push(
            Obd2::new(&mut car.elm)
                .read_live(0x0D)
                .expect("standard speed reads")
                .value,
        );
    }
    assert_eq!(standard, [60.0, 60.0, 60.0, 60.0]);
    assert_eq!(custom, standard);
    // The header 7DF names the broadcast address, so the first answer counts.
    assert_eq!(with_header, [40.0, 60.0, 40.0, 60.0]);
}

/// Without an engine answer, the control unit with the lowest address
/// counts, in any order, as for the standard reader. An answer of nothing
/// but FF counts only if no control unit says anything else, except a single
/// byte of FF from the engine, which is a real reading.
#[test]
fn custom_value_without_header_without_engine_or_with_ff() {
    let _lang = language(Language::English);
    let speed = CustomPid {
        name: "Speed".into(),
        request: "010D".into(),
        equation: "A".into(),
        ..CustomPid::default()
    };
    let mut car = ScriptCar::new();
    assert!(car.connected);
    assert!(car.elm.set_headers(true));

    // 7EA: 40 km/h, 7E9: 50 km/h, no engine.
    for frames in [
        ["7EA03410D28", "7E903410D32"],
        ["7E903410D32", "7EA03410D28"],
    ] {
        car.set_frames("7DF|010D", &frames);
        let value = CustomPidReader::new(&mut car.elm)
            .read(&speed)
            .expect("speed reads")
            .value;
        assert_eq!(value, 50.0);
    }

    // A single byte of FF from the engine is a real reading (here 255 km/h),
    // for both readers. The transmission reports 40 km/h.
    for frames in [
        ["7E803410DFF", "7E903410D28"],
        ["7E903410D28", "7E803410DFF"],
    ] {
        car.set_frames("7DF|010D", &frames);
        let value = CustomPidReader::new(&mut car.elm)
            .read(&speed)
            .expect("speed reads")
            .value;
        let standard = Obd2::new(&mut car.elm)
            .read_live(0x0D)
            .expect("standard speed reads")
            .value;
        assert_eq!(standard, 255.0);
        assert_eq!(value, 255.0);
    }

    // Without the engine, a single byte of FF from the transmission loses to
    // the answer of 7EA (40 km/h).
    for frames in [
        ["7E903410DFF", "7EA03410D28"],
        ["7EA03410D28", "7E903410DFF"],
    ] {
        car.set_frames("7DF|010D", &frames);
        let value = CustomPidReader::new(&mut car.elm)
            .read(&speed)
            .expect("speed reads")
            .value;
        let standard = Obd2::new(&mut car.elm)
            .read_live(0x0D)
            .expect("standard speed reads")
            .value;
        assert_eq!(standard, 40.0);
        assert_eq!(value, 40.0);
    }

    // Engine speed [010C] has two bytes. The engine answers FF FF when it
    // has no reading; the transmission reports 800 rpm.
    let rpm = CustomPid {
        name: "Engine speed".into(),
        request: "010C".into(),
        equation: "(A*256+B)/4".into(),
        ..CustomPid::default()
    };
    for frames in [
        ["7E804410CFFFF", "7E904410C0C80"],
        ["7E904410C0C80", "7E804410CFFFF"],
    ] {
        car.set_frames("7DF|010C", &frames);
        let value = CustomPidReader::new(&mut car.elm)
            .read(&rpm)
            .expect("engine speed reads")
            .value;
        let standard = Obd2::new(&mut car.elm)
            .read_live(0x0C)
            .expect("standard engine speed reads")
            .value;
        assert_eq!(standard, 800.0);
        assert_eq!(value, 800.0);
    }
}
