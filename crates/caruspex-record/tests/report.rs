// The problem report may leave the computer, so these tests look for what
// must not be in it: the VIN in every form the traffic carries it, serial
// numbers, the immobiliser id, folders, addresses, names. And they look
// that what helps to find the problem is still there.

use caruspex_record::{
    Known, LogView, ProblemReport, REPORT_BYTES, Trace, clean_shown, clean_text, holds_known,
};
use proptest::prelude::*;

const VIN: &str = "WVWZZZ1KZ6W123456";

fn plain(text: &str) -> String {
    clean_text(text, &Known::default())
}

/// The lines as they would be sent, without the program knowing the VIN.
fn trace(lines: &[&str]) -> Vec<String> {
    let mut trace = Trace::new();
    for line in lines {
        trace.push(line);
    }
    trace.clean(&Known::default())
}

fn squeezed(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// Whether the serial number of `vin` is in the text: its six characters as
/// text, or three of them one after another as hex, whatever stands between.
fn leaks(text: &str, vin: &str) -> bool {
    let text = squeezed(text);
    let tail = &vin[11..];
    text.contains(tail)
        || tail
            .as_bytes()
            .windows(3)
            .any(|part| text.contains(&hex(part)))
}

// --- Forms of an answer with a VIN ------------------------------------------

/// ISO-TP frames of a message, each after `header`.
fn frames(header: &str, message: &[u8], spaces: bool) -> Vec<String> {
    let mut out = Vec::new();
    let line = |bytes: Vec<u8>| match spaces {
        true => {
            let all: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
            format!("{header} {}", all.join(" "))
        }
        false => format!("{header}{}", hex(&bytes)),
    };
    if message.len() <= 7 {
        let mut one = vec![message.len() as u8];
        one.extend(message);
        return vec![line(one)];
    }
    let mut first = vec![0x10 | (message.len() >> 8) as u8, message.len() as u8];
    first.extend(&message[..6]);
    out.push(line(first));
    for (i, part) in message[6..].chunks(7).enumerate() {
        let mut next = vec![0x20 | ((i + 1) % 16) as u8];
        next.extend(part);
        out.push(line(next));
    }
    out
}

/// The same without headers: "014", "0:490201575657", "1:5A5A...".
fn numbered(message: &[u8]) -> Vec<String> {
    let mut out = vec![format!("{:03X}", message.len())];
    out.push(format!("0:{}", hex(&message[..6])));
    for (i, part) in message[6..].chunks(7).enumerate() {
        out.push(format!("{:X}:{}", (i + 1) % 16, hex(part)));
    }
    out
}

/// Four bytes per line, as K-line and J1850 answer 09 02.
fn legacy(vin: &str, header: &str, checksum: bool) -> Vec<String> {
    let mut padded = vec![0u8; 3];
    padded.extend(vin.as_bytes());
    padded
        .chunks(4)
        .enumerate()
        .map(|(i, part)| {
            let end = if checksum { "E1" } else { "" };
            format!("{header}4902{:02X}{}{end}", i + 1, hex(part))
        })
        .collect()
}

fn answer(start: &[u8], vin: &str) -> Vec<u8> {
    let mut out = start.to_vec();
    out.extend(vin.as_bytes());
    out
}

/// Every form of an answer with the VIN: request and lines.
fn forms(vin: &str) -> Vec<(&'static str, Vec<String>)> {
    let obd = answer(&[0x49, 0x02, 0x01], vin);
    let uds = answer(&[0x62, 0xF1, 0x90], vin);
    let kwp = answer(&[0x5A, 0x90], vin);
    let one = |bytes: &[u8]| vec![hex(bytes)];
    vec![
        ("0902", frames("7E8", &obd, true)),
        ("0902", frames("7E8", &obd, false)),
        ("0902", frames("18DAF110", &obd, false)),
        ("0902", numbered(&obd)),
        ("0902", legacy(vin, "", false)),
        ("0902", legacy(vin, "486B10", true)),
        ("22F190", frames("7E8", &uds, true)),
        ("22F190", frames("18DAF110", &uds, false)),
        ("22F190", numbered(&uds)),
        ("22F190", one(&uds)),
        ("1A90", one(&kwp)),
        ("1A90", vec![format!("8010F113{}E1", hex(&kwp))]),
        ("2101", one(&answer(&[0x61, 0x01], vin))),
        // A second unit in between.
        ("0902", {
            let mut all = frames("7E8", &obd, true);
            let other = frames("7E9", &obd, true);
            for (i, line) in other.into_iter().enumerate() {
                all.insert(2 * i + 1, line);
            }
            all
        }),
        // Truck: the VIN message over the transport protocol.
        ("18EAFFF9ECFE00", frames("18EBFF00", &obd, true)),
    ]
}

fn exchange(request: &str, lines: &[String]) -> String {
    let mut line = format!("  > {request}   ->   ");
    for l in lines {
        line.push_str(l);
        line.push_str(" | ");
    }
    line
}

/// Requests with harmless answers a late VIN answer may land behind.
const HARMLESS: [&str; 9] = [
    "0100", "010C", "010C0D2", "03", "07", "190209", "1902FF", "3E00", "1003",
];

#[test]
fn the_vin_goes_in_every_form() {
    for (request, lines) in forms(VIN) {
        let out = trace(&[&exchange(request, &lines)]);
        assert_eq!(out.len(), 1);
        assert!(!leaks(&out[0], VIN), "{request}: {out:?}");
        assert!(out[0].contains("hidden"), "{out:?}");
        // The first eleven characters would be allowed, but not one is left.
        assert!(!squeezed(&out[0]).contains("575657"), "{out:?}");
    }
}

#[test]
fn a_late_vin_answer_goes_as_well() {
    // The unit was slow: the answer to 09 02 comes behind the next request.
    for (_, lines) in forms(VIN) {
        for request in HARMLESS {
            let all = trace(&[&exchange(request, &lines)]);
            assert!(!leaks(&all[0], VIN), "{request}: {all:?}");
            // Only the end of it.
            for from in 1..lines.len() {
                let out = trace(&[&exchange(request, &lines[from..])]);
                assert!(!leaks(&out[0], VIN), "{request}: {out:?}");
            }
        }
    }
}

#[test]
fn a_vin_behind_the_right_first_frame_goes() {
    // The frames of two answers mixed up under one sender.
    let mut lines = frames("7E8", &[0x59, 0x02, 0xFF, 1, 2, 3, 4, 5, 6, 7, 8, 9], true);
    lines.truncate(1);
    lines.extend(
        frames("7E8", &answer(&[0x49, 0x02, 0x01], VIN), true)
            .into_iter()
            .skip(1),
    );
    let out = trace(&[&exchange("1902FF", &lines)]);
    assert!(!leaks(&out[0], VIN), "{out:?}");
}

#[test]
fn kline_and_tp20_messages_lose_the_vin() {
    let spaced = |bytes: &[u8]| {
        let all: Vec<String> = bytes.iter().map(|b| format!("{b:02X} ")).collect();
        all.concat()
    };
    let kwp = spaced(&answer(&[0x5A, 0x90], VIN));
    let coded = spaced(&answer(&[0x5A, 0x9B, 0x31, 0x4B, 0x30], VIN));
    let mut ds2 = vec![0x80, 0x17, 0xA0];
    ds2.extend(VIN.as_bytes());
    let ds2 = spaced(&ds2);
    let out = trace(&[
        "   fast init -> 81 10 F1 81 03",
        "   <- C1 EF 8F ",
        "   -> 82 10 F1 1A 90 2D",
        &format!("   <- {kwp}"),
        "   -> 1A 9B ",
        &format!("   <- {coded}"),
        "   -> 80 04 00 84",
        &format!("   <- {ds2}"),
        "   -> 18 02 FF 00 ",
        // Late: belongs to 1A 90.
        &format!("   <- {kwp}"),
        "   <- 58 01 45 31 60 ",
        "   -> 1A 86 ",
        "   <- 7F 1A 12 ",
        "   TP2 -> 740 10 00 02 1A 90",
        "   TP2 <- 300 2A 57 56 57 5A 5A 5A 31",
        "   TP2 <- 300 1B 36 57 31 32 33 34 35",
    ]);
    let all = out.join("\n");
    assert!(!leaks(&all, VIN), "{all}");
    assert_eq!(
        out,
        [
            "-> to 10: 81",
            "<- C1 EF 8F",
            "-> to 10: 1A 90",
            "<- [5A 90 .., 19 bytes hidden]",
            "-> 1A 9B",
            "<- [5A 9B .., 22 bytes hidden]",
            "-> 80 [+3 bytes]",
            "<- [20 bytes hidden]",
            "-> 18 02 FF 00",
            "<- [19 bytes hidden]",
            "<- 58 01 45 31 60",
            "-> 1A 86",
            "<- 7F 1A 12",
            "TP2 -> 740 [5 bytes hidden]",
            "TP2 <- 300 [8 bytes hidden]",
            "TP2 <- 300 [8 bytes hidden]",
        ]
    );
}

#[test]
fn kwp1281_blocks_show_kind_and_length_only() {
    assert_eq!(
        trace(&[
            "   -> Block 00 (Zähler 03)",
            "   <- Block F6, 17 Bytes",
            "   <- Block F6, WAUZZZ8Z01N000417",
        ]),
        [
            "-> block 00",
            "<- block F6, 17 bytes",
            "<- block F6, 801 bytes"
        ]
    );
}

#[test]
fn the_number_of_a_value_is_no_text() {
    // "41 42 36 4C" reads as "AB6L" and is 13.9 V.
    for (line, shown) in [
        ("7E8044142364CAAAAAA", "01 42 -> 7E8044142364CAAAAAA"),
        ("4142364C", "01 42 -> 4142364C"),
    ] {
        let out = trace(&[&exchange("0142", &[line.to_string()])]);
        assert!(out[0].ends_with(shown), "{out:?}");
    }
    // Four letters after it still go.
    let out = trace(&[&exchange("0100", &["41005741555A".into()])]);
    assert!(out[0].contains("hidden"), "{out:?}");
}

#[test]
fn the_bytes_of_a_measuring_block_stay() {
    for (line, shown) in [
        (
            "   <- Block E7, 6 Bytes: 01 12 F4 24 .. ..",
            "<- block E7, 6 bytes: 01 12 F4 24 .. ..",
        ),
        ("   <- Block E7, 12 octets", "<- block E7, 12 bytes"),
        // Only in the shape the driver writes, and only of this block.
        (
            "   <- Block E7, 17 Bytes: WAUZZZ8Z01N000417",
            "<- block E7, 17 bytes",
        ),
        ("   <- Block E7, 3 Bytes: .. 12 F4", "<- block E7, 3 bytes"),
        (
            "   <- Block E7, 15 Bytes: 01 12 F4 01 12 F4 01 12 F4 01 12 F4 01 12 F4",
            "<- block E7, 15 bytes",
        ),
        ("   <- Block F6, 3 Bytes: 57 41 55", "<- block F6, 3 bytes"),
    ] {
        assert_eq!(trace(&[line]), [shown]);
    }
}

#[test]
fn different_measuring_blocks_are_not_the_same_line_again() {
    let ask = "   -> Block 29 (Zähler 0A)";
    let block = |fields: &str| format!("   <- Block E7, 6 Bytes: {fields}");
    let (two, three) = (block("01 12 F4 02 27 FE"), block("01 12 F3 12 1E FA"));
    let six = block("06 83 64 1A 28 75");
    // Three groups one after another all stay.
    let out = trace(&[ask, &two, ask, &three, ask, &six]);
    assert_eq!(out.len(), 6, "{out:?}");
    // The same group read on and on is one, whatever its values are.
    let faster = block("01 31 FD 02 20 F9");
    let out = trace(&[ask, &two, ask, &faster, ask, &two, ask, &faster]);
    assert_eq!(out.len(), 2, "{out:?}");
}

#[test]
fn values_codes_and_refusals_stay() {
    for (line, shown) in [
        (
            "  > 0100   ->   7E8 06 41 00 BE 3F A8 13 | 7E9 06 41 00 80 00 00 01 | ",
            "> 01 00 -> 7E8064100BE3FA813 | 7E906410080000001",
        ),
        ("  > 010C1   ->   410C1AF8 | ", "> 01 0C -> 410C1AF8"),
        (
            "  > 010C   ->   48 6B 10 41 0C 1A F8 D3 | ",
            "> 01 0C -> 486B10410C1AF8D3",
        ),
        (
            "  > 03   ->   48 6B 10 43 01 33 01 71 00 00 E1 | ",
            "> 03 -> 486B1043013301710000E1",
        ),
        (
            "  > 1902FF   ->   7E8 10 0B 59 02 FF 12 34 56 | 7E8 21 08 9A BC DE 28 00 00 | ",
            "> 19 02 FF -> 7E8100B5902FF123456 | 7E821089ABCDE280000",
        ),
        (
            "  > 1902FF   ->   00B | 0:5902FF123456 | 1:089ABCDE280000 | ",
            "> 19 02 FF -> 00B | 0:5902FF123456 | 1:089ABCDE280000",
        ),
        (
            "  > 22F190   ->   7E8 03 7F 22 31 00 00 00 00 | ",
            "> 22 F1 90 -> 7E8037F2231",
        ),
        (
            "  > 0100   ->   SEARCHING... | UNABLE TO CONNECT | ",
            "> 01 00 -> SEARCHING... | UNABLE TO CONNECT",
        ),
        ("  > 0100   ->   ", "> 01 00 -> "),
        ("  > ATZ   ->   ELM327 v1.5 | ", "> ATZ -> ELM327 v1.5"),
        // The adapter said nothing.
        ("  > ATZ   ->   ", "> ATZ -> "),
        ("  > ATSP6   ->   OK | ", "> ATSP6 -> OK"),
        ("   ELM <- STN2120 v5.6.5", "ELM <- STN2120 v5.6.5"),
    ] {
        assert_eq!(trace(&[line]), [shown]);
    }
}

#[test]
fn serial_numbers_and_the_mileage_go() {
    let out = trace(&[
        // ECU serial number, hardware and calibration, a snapshot, mileage,
        // the immobiliser id, security access and a write.
        "  > 22F18C   ->   7E8 10 0D 62 F1 8C 30 30 31 | 7E8 21 32 33 34 35 36 37 38 | ",
        "  > 0904   ->   7E8 10 13 49 04 01 33 37 38 | 7E8 21 30 35 2D 33 41 42 43 | ",
        "  > 1904123456FF   ->   7E8 07 59 04 12 34 56 08 01 | ",
        "  > 01A6   ->   41A600012345 | ",
        "  > 2181   ->   618156575A375A3041303030303431 37 | ",
        "  > 2701   ->   6701DEADBEEF | ",
        "  > 2EF1905756575A5A5A314B5A3657313233343536   ->   6EF190 | ",
        "  > STSN   ->   112233445566 | ",
        "  > AT@2   ->   JAKOBS KABEL | ",
        "  > AT@3JAKOBSKABEL1   ->   OK | ",
        "  > ATI   ->   OBDII 00:04:3E:12:34:56 | ",
        "  > Hallo Welt   ->   ? | ",
    ]);
    assert_eq!(
        out,
        [
            "> 22 F1 8C -> [62F18C.., 2 lines, 38 characters hidden]",
            "> 09 04 -> [4904.., 2 lines, 38 characters hidden]",
            "> 19 04 12 34 56 [+1 bytes] -> [5904.., 1 lines, 19 characters hidden]",
            "> 01 A6 -> [41A6.., 1 lines, 12 characters hidden]",
            "> 21 81 -> [6181.., 1 lines, 32 characters hidden]",
            "> 27 01 -> [67.., 1 lines, 12 characters hidden]",
            "> 2E F1 90 [+17 bytes] -> [6E.., 1 lines, 6 characters hidden]",
            "> [adapter command] -> [12 characters hidden]",
            "> [adapter command] -> [12 characters hidden]",
            "> [adapter command] -> OK",
            "> ATI -> OBDII <address>",
            "> [other command] -> ?",
        ]
    );
}

#[test]
fn a_known_vin_or_name_takes_the_whole_line() {
    let mut trace = Trace::new();
    trace.push("  > 1902FF   ->   59 02 FF 12 34 56 | ");
    trace.push("  > ATI   ->   Garage Meier | ");
    let known = Known {
        vins: &["WVWZZZ1KZ6W123456"],
        names: &["garage meier"],
        ..Known::default()
    };
    let out = trace.clean(&known);
    assert_eq!(out[1], "[line hidden]");
    assert!(!holds_known(&out[0], &known) || out[0] == "[line hidden]");
}

#[test]
fn only_exchanges_are_kept_and_not_many() {
    let mut trace = Trace::new();
    trace.push("Verbinde mit Bluetooth OBDII von Jakob ...");
    trace.push("  Versuche Protokoll 6 (CAN) ...");
    assert!(trace.is_empty());
    for i in 0..10_000 {
        trace.push(&format!("  > 010C   ->   410C{i:04X} | "));
    }
    trace.push(&format!("  > 0902   ->   {} | ", "4902".repeat(10_000)));
    let out = trace.clean(&Known::default());
    assert!(out.len() <= 300, "{}", out.len());
    assert!(out.iter().map(String::len).sum::<usize>() <= 40 * 1024);
    assert!(out.last().unwrap().contains("hidden"));
    trace.clear();
    assert!(trace.is_empty());
}

// --- The log window ---------------------------------------------------------

#[test]
fn the_log_window_never_shows_a_vin() {
    let mut log = LogView::default();
    for (request, lines) in forms(VIN) {
        let shown = log.line(&exchange(request, &lines));
        assert!(!leaks(&shown, VIN), "{request}: {shown}");
        // Late, behind another request.
        for request in HARMLESS {
            let shown = log.line(&exchange(request, &lines));
            assert!(!leaks(&shown, VIN), "{request}: {shown}");
        }
    }
    let kwp: Vec<String> = answer(&[0x5A, 0x90], VIN)
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect();
    for line in [
        "   -> 82 10 F1 1A 90 2D".to_string(),
        format!("   <- {}", kwp.join(" ")),
        format!("   TP2 <- 300 {}", kwp[2..10].join(" ")),
        format!("VIN: {VIN}"),
        "Immobiliser AUZ7Z0A0000417".to_string(),
    ] {
        let shown = log.line(&line);
        assert!(!leaks(&shown, VIN), "{shown}");
        assert!(!shown.contains("0000417"), "{shown}");
    }
}

#[test]
fn the_log_window_stays_readable() {
    let mut log = LogView::new(r"C:\Users\someone".to_string());
    for (line, shown) in [
        ("  > 010C   ->   410C1AF8 | ", "  > 01 0C -> 410C1AF8"),
        ("  > 0902   ->   NO DATA | ", "  > 09 02 -> NO DATA"),
        ("  > ATZ   ->   ELM327 v1.5 | ", "  > ATZ -> ELM327 v1.5"),
        ("   -> 18 02 FF 00 ", "  -> 18 02 FF 00"),
        ("   <- 58 01 45 31 60 ", "  <- 58 01 45 31 60"),
        (
            "Verbinde mit OBDII über Bluetooth ...",
            "Verbinde mit OBDII über Bluetooth ...",
        ),
        (
            "  Versuche Protokoll 6 (ISO 15765-4 CAN (11 bit, 500 kbaud)) ...",
            "  Versuche Protokoll 6 (ISO 15765-4 CAN (11 bit, 500 kbaud)) ...",
        ),
        (
            "Kein Kontakt.\n  - Zündung an?",
            "Kein Kontakt.\n  - Zündung an?",
        ),
        (
            r"Log goes to C:\Users\someone\car.log",
            r"Log goes to ~\car.log",
        ),
    ] {
        assert_eq!(log.line(line), shown);
    }
}

#[test]
fn a_copy_of_the_window_names_no_adapter() {
    let known = Known {
        names: &["OBDII von Jakob"],
        ..Known::default()
    };
    for (line, copied) in [
        (
            "09:14:05    > 01 0C -> 410C1AF8",
            "09:14:05    > 01 0C -> 410C1AF8",
        ),
        (
            "09:14:05  Verbinde mit OBDII von Jakob ...",
            "09:14:05  Verbinde mit <removed> ...",
        ),
        (
            "09:14:05    > ATI -> OBDII von Jakob",
            "09:14:05    [line hidden]",
        ),
        ("Verbunden", "Verbunden"),
    ] {
        assert_eq!(clean_shown(line, &known), copied);
    }
}

// --- Text -------------------------------------------------------------------

#[test]
fn text_loses_the_vin_however_it_is_written() {
    for text in [
        "VIN WVWZZZ1KZ6W123456 not decoded",
        "VINWVWZZZ1KZ6W123456",
        "vin=wvwzzz1kz6w123456;",
        "WVWZZZ1KZ6W123456_2026.jsonl",
        "WVW ZZZ 1K Z 6W 123456",
        "WVWZZZ-1KZ-6W-123456",
        "FIN: W V W Z Z Z 1 K Z 6 W 1 2 3 4 5 6",
        "reply 49 02 01 57 56 57 5A 5A 5A 31 4B 5A 36 57 31 32 33 34 35 36",
        "reply 490201575657 5A5A5A314B5A36 57313233343536",
        "bytes [73, 2, 1, 87, 86, 87, 90, 90, 90, 49, 75, 90, 54, 87, 49, 50, 51, 52, 53, 54]",
        "bytes [0x57, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36]",
        r"\x57\x31\x32\x33\x34\x35\x36",
        "['W', '1', '2', '3', '4', '5', '6']",
        "57:31:32:33:34:35:36",
        "5731 3233 3435 3600",
        "WVW\u{200B}ZZZ1KZ6W\u{200B}123456",
        "57.31.32.33.34.35.36",
    ] {
        let clean = plain(text);
        assert!(!leaks(&clean, VIN), "{text}: {clean}");
        let digits: String = clean.chars().filter(char::is_ascii_digit).collect();
        assert!(!digits.contains("495051"), "{text}: {clean}");
        assert!(!digits.contains("1234"), "{text}: {clean}");
    }
}

#[test]
fn a_known_vin_goes_in_pieces_too() {
    let known = Known {
        vins: &[VIN],
        ..Known::default()
    };
    for text in [
        "serial 23456",
        "12345",
        "1.2.3.4.5.6",
        "W1234 56",
        "3132 33.34",
        "7E8 22 31 32 / 7E8 23 33 34 35 36",
    ] {
        let clean = clean_text(text, &known);
        assert!(holds_known(text, &known), "{text}");
        assert!(!holds_known(&clean, &known), "{text}: {clean}");
    }
    // An old car's number is shorter.
    let old = Known {
        vins: &["118 402 7"],
        ..Known::default()
    };
    assert_eq!(clean_text("car 1184027 failed", &old), "car <VIN> failed");
}

#[test]
fn text_loses_ids_folders_and_addresses() {
    let gone = |text: &str, secret: &str| {
        let clean = plain(text);
        assert!(!clean.contains(secret), "{text}: {clean}");
        clean
    };
    gone("AUZ7Z0A0000417 in unit 17", "0000417");
    gone("serial number 00012345678", "12345");
    gone("Ident VWZ7Z0-B1234567", "1234567");
    assert_eq!(
        gone(r"C:\Users\Max Muster\AppData\x.json: denied", "Muster"),
        r"C:\Users\~\AppData\x.json: denied"
    );
    gone(r"C:\\Users\\Max\\Desktop", "Max");
    gone("/home/max/car.jsonl", "max");
    gone("/Users/max", "max");
    gone("COM5: 192.168.0.10:35000 refused", "192.168");
    gone("http://meier.example/obd?x=1", "meier");
    gone("BLE 00:04:3E:12:34:56 gone", "3E:12");
    gone("BLE 00-04-3E-AB-CD-EF gone", "AB-CD");
    gone("fe80::204:3eff:fe12:3456%eth0", "fe12");
    gone("peripheral 6B29FC40-CA47-1067-B31D-00DD010662DA", "CA47");
    gone("mail max@example.org please", "max");
    gone("wican.local:3333", "wican");
    gone("at 48.13743, 11.57549", "13743");
    gone("call 0171 2345678", "2345678");
}

#[test]
fn the_hash_of_a_function_is_no_vin() {
    assert_eq!(
        plain("worker::run::h0123456789abcdef"),
        "worker::run::<hex>"
    );
}

#[test]
fn text_loses_what_the_program_knows() {
    let known = Known {
        names: &[
            "OBDLink von Jakob",
            "M-AB 123",
            "Mein Audi",
            "a2",
            "HomeNet",
        ],
        home: r"C:\Users\someone",
        ..Known::default()
    };
    let text =
        "obdlink VON jakob lost, m-ab 123, Mein Audi, homenet, C:/Users/someone/x, someone, A2";
    assert_eq!(
        clean_text(text, &known),
        "<removed> lost, <removed>, <removed>, <removed>, ~/x, ~, A2"
    );
    // Only whole words.
    assert_eq!(clean_text("HomeNetwork", &known), "HomeNetwork");
}

#[test]
fn useful_text_stays() {
    for text in [
        "index out of bounds: the len is 3 but the index is 5",
        "at 0x1f in core",
        "COM5, 38400 baud, protocol 6",
        "Trying 115200 baud, then 500000",
        "Keine Antwort des Adapters auf 'ATZ'. Falsche Baudrate, oder Kabel/Bluetooth weg?",
        "WebView2 error 0x800700AA on Windows 10.0.26100",
        "P0301 and U0100 in unit 01, service 22 F1",
        "app/src-tauri/src/worker.rs:512:5",
        "Caruspex 0.31.0 on macOS 26.1.2",
        "std::panicking::begin_panic",
        "worker::run::<hex>",
        "Мотор не отвечает, 接続できません",
        "",
    ] {
        assert_eq!(plain(text), text);
    }
}

/// The lines of app/src/state/testReport.ts: names, addresses and codes of
/// control units have to come through whole.
#[test]
fn a_test_report_stays_as_it_is() {
    let text = "The right car: yes
Engine light off, as in the car: no
Recognising the car: done, 2 s
Fault memory and readiness: done, 3 s
Every control unit: stopped, 41 s
Faults in the engine memory: 3
Readiness tests: 8, open: 2
Control units that answered: 4
- Motor (0x7E0): faults read
- Getriebe (0x7E1): faults read
- ABS/ESP 9.3 (760): faults not readable
- Блок управления (18DA10F1): faults read
Not asked because of the alarm: Alarm, Türen
Fault codes: P0171, P0300, C0035, B0001-1A, U0100, 17965";
    // The one exception: a 29 bit address looks like a serial number.
    assert_eq!(plain(text), text.replace("18DA10F1", "<hex>"));
}

// --- The report -------------------------------------------------------------

fn full_report() -> ProblemReport {
    let mut lines = Trace::new();
    for (request, answer) in forms(VIN) {
        lines.push(&exchange(request, &answer));
    }
    lines.push("  > 0100   ->   NO DATA | ");
    ProblemReport {
        kind: "connect".into(),
        app: "0.31.0".into(),
        system: "android 14 (API 34) aarch64".into(),
        bluetooth: "not allowed, on".into(),
        services: "fff0 (fff1 notify, 6e400002-b5a3-f393-e0a9-e50e24dcca9e write)".into(),
        language: "de".into(),
        page: "connect".into(),
        error: format!("Car {VIN} did not answer at 192.168.0.10"),
        words: "Ich wollte \"Fehler lesen\"\nund nichts kam".into(),
        link: "tcp".into(),
        connected: "yes".into(),
        found: "3 of 17 control units, 2 with codes; 12 codes".into(),
        adapter: "ELM327 v1.5".into(),
        protocol: "ISO 15765-4 (CAN 11/500)".into(),
        brand: "Volkswagen".into(),
        model: "Golf V".into(),
        year: 2006,
        vin: VIN.into(),
        recognised: "yes, confidence 90".into(),
        running: "read vehicle data, 43.1 s".into(),
        waits: "read all: car for 43 s".into(),
        values: 41,
        units: 3,
        no_raw_log: true,
        details: String::new(),
        trace: lines.clean(&Known::default()),
        contact: String::new(),
    }
}

#[test]
fn the_report_is_json_and_names_the_problem() {
    let body = full_report().body(&Known::default());
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json["format"], "caruspex-report");
    assert_eq!(json["connected"], "yes");
    assert_eq!(
        json["found"],
        "3 of 17 control units, 2 with codes; 12 codes"
    );
    assert_eq!(json["version"], 2);
    // Maker, model and year, nothing behind.
    assert_eq!(json["vin"], format!("{}*******", &VIN[..10]));
    assert_eq!(json["running"], "read vehicle data, 43.1 s");
    assert_eq!(json["waits"], "read all: car for 43 s");
    assert_eq!(
        (json["values"].as_i64(), json["units"].as_i64()),
        (Some(41), Some(3))
    );
    assert_eq!(json["rawLog"], "off");
    assert_eq!(json["app"], "0.31.0");
    assert_eq!(json["system"], "android 14 (API 34) aarch64");
    assert_eq!(json["bluetooth"], "not allowed, on");
    assert_eq!(
        json["services"],
        "fff0 (fff1 notify, 6e400002-b5a3-f393-e0a9-e50e24dcca9e write)"
    );
    assert_eq!(json["error"], "Car <VIN> did not answer at <address>");
    assert_eq!(json["words"], "Ich wollte \"Fehler lesen\"\nund nichts kam");
    assert_eq!(json["protocol"], "ISO 15765-4 (CAN 11/500)");
    assert_eq!(json["model"], "Golf V");
    assert_eq!(json["year"], 2006);
    assert_eq!(json["trace"][15], "> 01 00 -> NO DATA");
    assert!(json.get("contact").is_none() && json.get("details").is_none());
    assert!(!leaks(&body, VIN), "{body}");
}

#[test]
fn the_version_of_a_system_is_no_address() {
    for system in [
        "windows 10.0.26300 x86_64",
        "android 14 (API 34) aarch64",
        "android 8.1.0 (API 27) arm",
        "ios 26.1.0 aarch64",
        "macos 15.7.2 aarch64",
        "macos 13.7.8 x86_64",
        "linux ubuntu 24.04 x86_64",
        "linux debian 13 x86_64",
        "linux arch x86_64",
    ] {
        assert_eq!(clean_text(system, &Known::default()), system);
    }
}

#[test]
fn a_long_text_without_spaces_is_cut_and_not_lost() {
    let error = |text: String| {
        let report = ProblemReport {
            error: text,
            ..Default::default()
        };
        let body = report.body(&Known::default());
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        json["error"].as_str().unwrap_or_default().to_string()
    };
    let long = "点火".repeat(5000);
    assert_eq!(error(long.clone()).chars().count(), 2003);
    assert_eq!(error(format!("Error: {long}")).chars().count(), 2003);
    let plain = "{\"a\":\"b\"},".repeat(1000);
    assert_eq!(error(plain.clone()).chars().count(), 2003);
    // The cut goes through a VIN: nothing of it stays, wherever it is and
    // however it is written. The long number before it goes as a whole, so
    // the end of the text would still be in the report.
    let bytes: Vec<String> = VIN.bytes().map(|b| b.to_string()).collect();
    let forms = [
        VIN.to_string(),
        // Half of this one is what no other rule recognises.
        format!("{}-{}-{}", &VIN[..3], &VIN[3..11], &VIN[11..]),
        hex(VIN.as_bytes()),
        format!("[{}]", bytes.join(",")),
    ];
    for form in forms {
        for kept in 0..=form.len() {
            let before = "1".repeat(4000 - 2 - kept);
            let text = error(format!("{before};;{form}{long}"));
            assert!(!leaks(&text, VIN), "{kept}: {text}");
            for part in [&VIN[11..14], &VIN[14..], &bytes[11..14].join(",")] {
                assert!(!text.contains(part), "{kept}: {text}");
            }
        }
    }
}

#[test]
fn a_mail_address_goes_only_from_its_own_field() {
    let mut report = full_report();
    report.words = "answer to max@example.org".into();
    report.contact = " max@example.org ".into();
    let body = report.body(&Known::default());
    assert_eq!(body.matches("max@example.org").count(), 1, "{body}");
    assert!(body.contains("\"contact\": \"max@example.org\""), "{body}");
    for wrong in ["max", "a b@c.de", "@c.de", "a@b@c.de", "a@c"] {
        report.contact = wrong.into();
        assert!(
            !report.body(&Known::default()).contains("contact"),
            "{wrong}"
        );
    }
}

#[test]
fn the_report_keeps_its_size_and_the_newest_exchanges() {
    let mut report = full_report();
    report.error = "\"\\ü".repeat(50_000);
    report.words = "漢字 ".repeat(50_000);
    report.details = "\\\\ \"漢\"\n".repeat(50_000);
    report.trace = (0..20_000)
        .map(|i| format!("> 01 0C -> NO DATA {i}"))
        .collect();
    let body = report.body(&Known::default());
    assert!(body.len() <= REPORT_BYTES, "{}", body.len());
    serde_json::from_str::<serde_json::Value>(&body).unwrap();
    // One line that alone is too much does not take the rest with it.
    report.trace = vec!["x".repeat(2 * REPORT_BYTES)];
    let body = report.body(&Known::default());
    assert!(body.len() <= REPORT_BYTES && body.contains("Golf V"));
    let mut report = full_report();
    report.trace = (0..20_000).map(|i| format!("line {i}")).collect();
    let body = report.body(&Known::default());
    // The start of the connection stays as well, the middle goes.
    assert!(body.contains("line 19999\"") && body.contains("\"line 1\""));
    assert!(body.contains(" lines left out") && !body.contains("\"line 9999\""));
}

#[test]
fn a_cut_leaves_no_half_vin() {
    for before in 1_970..2_010 {
        let mut report = full_report();
        report.words = format!("{} {VIN}", "a".repeat(before));
        let body = report.body(&Known::default());
        assert!(!body.contains("WVWZZZ1KZ6W1"), "{before}");
    }
}

#[test]
fn what_is_left_of_a_text_is_cleaned_too() {
    // Found by the test with any text below.
    for text in ["aA@A'aßA漢A A.ß 漢漢", "=@aäA A:A\nA#.AA"] {
        let once = plain(text);
        assert_eq!(plain(&once), once, "{text}");
        assert!(!once.contains('@'), "{once}");
    }
    // A name like one of the signs that stand for something else.
    let known = Known {
        names: &["hex", "removed"],
        ..Known::default()
    };
    assert_eq!(clean_text("Hex 49 02 01 57", &known), "<removed> <hex>");
}

// --- Any VIN, any text ------------------------------------------------------

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn no_vin_in_any_form(vin in "[A-HJ-NPR-Z]{3}[A-HJ-NPR-Z0-9]{8}[A-HJ-NPR-Z0-9]{2}[0-9]{4}") {
        for (request, lines) in forms(&vin) {
            for request in HARMLESS.iter().chain([&request]) {
                for from in 0..lines.len() {
                    let out = trace(&[&exchange(request, &lines[from..])]);
                    prop_assert!(!leaks(&out[0], &vin), "{} {:?}", request, out);
                }
            }
        }
        let clean = plain(&format!("car {vin}, {}", hex(vin.as_bytes())));
        // A VIN that starts like a command of the adapter goes with the
        // command, see below.
        prop_assert!(
            ["car <VIN>, <hex>", "car <removed>, <hex>"].contains(&clean.as_str()),
            "{clean}"
        );
        prop_assert!(!leaks(&clean, &vin), "{clean}");
    }
}

#[test]
fn a_vin_that_starts_like_an_adapter_command_is_removed_too() {
    let vin = "STPXJP0RRAR0J0000";
    let clean = plain(&format!("car {vin}, {}", hex(vin.as_bytes())));
    assert_eq!(clean, "car <removed>, <hex>");
}

proptest! {
    #[test]
    fn any_lines_are_cleaned_without_a_panic(
        lines in prop::collection::vec("(  > |   -> |   <- |   ELM <- |   TP2 -> |   <- Block )?[ -~]{0,20}(   ->   )?[0-9A-F: |]{0,60}[ -~äß漢]{0,10}", 0..20),
    ) {
        let mut trace = Trace::new();
        for line in &lines {
            trace.push(line);
        }
        let known = Known { vins: &[VIN], names: &["漢字x"], home: "/home/someone" };
        let trace = trace.clean(&known);
        let report = ProblemReport { trace, details: lines.join("\n"), ..Default::default() };
        let body = report.body(&known);
        prop_assert!(serde_json::from_str::<serde_json::Value>(&body).is_ok());
    }

    #[test]
    fn cleaning_twice_changes_nothing(text in "[ -~äß漢\n]{0,200}") {
        let once = plain(&text);
        prop_assert_eq!(plain(&once), once);
    }
}

// --- The history ------------------------------------------------------------

#[test]
fn the_history_has_times_messages_and_steps() {
    let mut trace = Trace::new();
    trace.step(1_000, "page: connect");
    trace.log(1_200, "Trying COM5 ...");
    trace.log(1_250, "  > ATZ   ->   ELM327 v1.5 | ");
    trace.log(2_000, &format!("The car {VIN} answers\nin two lines"));
    trace.log(2_340, "   -> 1A 86 ");
    let known = Known {
        vins: &[VIN],
        ..Known::default()
    };
    assert_eq!(
        trace.history(&known),
        [
            "1.00 = page: connect",
            "1.20 # Trying COM5 ...",
            "1.25 > ATZ -> ELM327 v1.5",
            "2.00 # The car <VIN> answers / in two lines",
            "2.34 -> 1A 86",
        ]
    );
    // The exchanges alone, as before.
    assert_eq!(trace.clean(&known), ["> ATZ -> ELM327 v1.5", "-> 1A 86"]);
}

#[test]
fn rounds_that_come_again_take_the_room_of_one() {
    let mut trace = Trace::new();
    trace.log(0, "  > 0100   ->   4100BE3FA813 | ");
    for n in 0..500u32 {
        trace.log(1_000 + n * 100, &format!("  > 010C   ->   410C{n:04X} | "));
        trace.log(
            1_050 + n * 100,
            &format!("  > 010D   ->   410D{:02X} | ", n % 90),
        );
    }
    // Half a round, then something else.
    trace.log(60_000, "  > 010C   ->   410C0000 | ");
    trace.log(60_100, "  > 03   ->   NO DATA | ");
    assert_eq!(
        trace.history(&Known::default()),
        [
            "0.00 > 01 00 -> 4100BE3FA813",
            "1.00 > 01 0C -> 410C0000",
            "1.05 > 01 0D -> 410D00",
            "50.95 ~ previous 2 lines repeated 499 times",
            "60.00 > 01 0C -> 410C0000",
            "60.10 > 03 -> NO DATA",
        ]
    );
}

#[test]
fn another_answer_ends_a_round() {
    let mut trace = Trace::new();
    for n in 0..9 {
        let answer = if n == 6 { "NO DATA" } else { "410C0FA0" };
        trace.log(n * 1_000, &format!("  > 010C   ->   {answer} | "));
    }
    let lines = trace.history(&Known::default());
    assert_eq!(lines[1], "5.00 ~ previous line repeated 5 times");
    assert_eq!(lines[2], "6.00 > 01 0C -> NO DATA");
    assert_eq!(lines.len(), 5, "{lines:?}");
}

#[test]
fn the_start_of_a_connection_stays_and_the_memory_is_bounded() {
    let mut trace = Trace::new();
    for n in 0..50 {
        trace.log(n, &format!("  > 22{n:04X}   ->   NO DATA | "));
    }
    trace.begin();
    trace.step(1_000, "connect (serial)");
    trace.log(1_001, "  > ATZ   ->   ELM327 v1.5 | ");
    for n in 0..5_000u32 {
        trace.log(2_000 + n, &format!("  > 22{n:04X}   ->   NO DATA | "));
    }
    let lines = trace.history(&Known::default());
    assert_eq!(lines[0], "1.00 = connect (serial)");
    assert_eq!(lines[1], "1.00 > ATZ -> ELM327 v1.5");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("~ ") && l.ends_with(" lines left out"))
    );
    assert!(lines.len() <= 361, "{}", lines.len());
    assert!(lines.last().unwrap().contains("> 22 13 87"), "{lines:?}");
}

/// Issue 692: a scan of a Combo ended with a hundred silent addresses, and the
/// report had lost the three units that did answer.
#[test]
fn the_units_that_answered_stay_when_silent_ones_follow() {
    let mut trace = Trace::new();
    trace.begin();
    let mut ms = 0;
    let mut log = |trace: &mut Trace, line: &str| {
        ms += 60;
        trace.log(ms, line);
    };
    for n in 0..100 {
        log(
            &mut trace,
            &format!("  > ATSH{:03X}   ->   OK | ", 0x600 + n),
        );
    }
    trace.step(6_000, "scan control units");
    log(&mut trace, "  > ATSH6AD   ->   OK | ");
    log(&mut trace, "  > 3E00   ->   68D027E00 | ");
    log(&mut trace, "  > 22F187   ->   68D037F2231 | ");
    log(&mut trace, "  > 1902FF   ->   68D037F1911 | ");
    for n in 0..500 {
        log(
            &mut trace,
            &format!("  > ATSH{:03X}   ->   OK | ", 0x700 + n),
        );
        log(&mut trace, "  > 3E00   ->   NO DATA | ");
    }
    let lines = trace.history(&Known::default());
    let gap = lines.iter().position(|l| l.starts_with("~ ")).unwrap();
    assert_eq!(gap, 60);
    let kept: Vec<&str> = lines[gap + 1..gap + 5]
        .iter()
        .map(|l| l.split_once(' ').unwrap().1)
        .collect();
    assert_eq!(
        kept,
        [
            "= scan control units",
            "> ATSH6AD -> OK",
            "> 3E 00 -> 68D027E00",
            "> 19 02 FF -> 68D037F1911",
        ]
    );
    // What is missing is counted, and the newest lines are all there.
    assert_eq!(lines[gap], format!("~ {} lines left out", 1_105 - 364));
    assert!(lines.last().unwrap().ends_with("> 3E 00 -> NO DATA"));
    // And the silent ones among them are one line.
    let silent = lines.last_chunk::<9>().unwrap();
    assert!(
        silent[0].ends_with(" ~ 142 addresses without an answer, 862 to 8EF (284 lines)"),
        "{silent:?}"
    );

    // Another connection starts afresh.
    trace.begin();
    for _ in 0..400 {
        trace.log(ms, "  > ATI   ->   ELM327 v1.5 | ");
        trace.log(ms, "  > ATRV   ->   12.4V | ");
        trace.step(ms, "page: start");
    }
    let lines = trace.history(&Known::default());
    assert!(!lines.iter().any(|l| l.contains("7F1911")), "{lines:?}");
}

/// However many units answer, the room stays the same, and a VIN is hidden
/// there like anywhere else.
#[test]
fn the_kept_answers_are_bounded_and_cleaned() {
    let mut trace = Trace::new();
    for n in 0..3_000u32 {
        trace.log(n, &format!("  > ATSH{:03X}   ->   OK | ", n % 0x700));
        let answer = format!("  > 19{n:04X}   ->   7E8037F19{:02X} | ", n % 256);
        trace.log(n, &answer);
        trace.log(
            n,
            &format!("  > 1A90   ->   5A90{} | ", hex(VIN.as_bytes())),
        );
    }
    let lines = trace.history(&Known::default());
    assert!(lines.len() <= 60 + 1 + 160 + 300, "{}", lines.len());
    let text = lines.join("\n");
    assert!(
        !text.contains(&hex(VIN.as_bytes())) && text.contains("hidden"),
        "{text}"
    );
}

#[test]
fn one_line_left_out_is_a_line() {
    let mut trace = Trace::new();
    for n in 0..361 {
        trace.log(n, &format!("  > 22{n:04X}   ->   NO DATA | "));
    }
    let lines = trace.history(&Known::default());
    assert_eq!(lines[60], "~ 1 line left out");
    assert_eq!(lines.len(), 361);
}

#[test]
fn a_report_that_is_too_long_keeps_how_it_began() {
    let mut report = full_report();
    report.trace = (0..2_000)
        .map(|n| format!("{n}.00 > 22 F1 90 -> {}", "0".repeat(60)))
        .collect();
    let body = report.body(&Known::default());
    assert!(body.len() <= REPORT_BYTES, "{}", body.len());
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    let trace = json["trace"].as_array().unwrap();
    assert!(trace[0].as_str().unwrap().starts_with("0.00 "));
    assert!(
        trace
            .last()
            .unwrap()
            .as_str()
            .unwrap()
            .starts_with("1999.00 ")
    );
    let gaps: Vec<&str> = trace
        .iter()
        .filter_map(|l| l.as_str()?.strip_prefix("~ "))
        .collect();
    let [gap] = gaps[..] else { panic!("{gaps:?}") };
    let left_out: usize = gap
        .strip_suffix(" lines left out")
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(left_out + trace.len() - 1, 2_000);
}

/// A folder is often called like a customer or its owner, and not only the
/// one of the user.
#[test]
fn folders_outside_the_home_folder_go() {
    for (text, clean) in [
        (
            r"D:\Cars\Smith Ltd\golf.rec: damaged",
            r"D:\<removed>.rec: damaged",
        ),
        (
            r"Saved: D:\Smith\my log.txt now",
            r"Saved: D:\<removed>.txt now",
        ),
        ("E:/Smith/golf.rec", "E:/<removed>.rec"),
        (r"D:\golf of smith", r"D:\<removed>"),
        (
            r"\\NAS-Smith\cars\golf.glb: not found",
            r"\\<removed>.glb: not found",
        ),
        (
            r"\\?\D:\Smith\golf.glb: not found",
            r"\\?\D:\<removed>.glb: not found",
        ),
        (
            "/media/smith/STICK/golf.rec: damaged",
            "/media/<removed>.rec: damaged",
        ),
        ("/run/media/smith/a.rec", "/run/media/<removed>.rec"),
        (
            "/Volumes/Smith's disk/golf.rec: damaged",
            "/Volumes/<removed>.rec: damaged",
        ),
    ] {
        assert_eq!(plain(text), clean, "{text}");
        assert_eq!(plain(clean), clean, "twice: {text}");
    }
    // What a call chain says about the program stays.
    for text in [
        r"at D:\a\Caruspex\Caruspex\crates\caruspex-link\src\elm327.rs:12:5",
        r"at C:\Program Files\Caruspex\caruspex.exe",
        r"at C:\Windows\System32\ntdll.dll",
        r"C:\\Program Files (x86)\\Caruspex\\caruspex.exe",
        "at /rustc/library/core/src/option.rs:1:2",
        "app/src/media/player.ts:3",
        "engine/mnt/other",
        "Baud: 38400, A:B",
    ] {
        assert_eq!(plain(text), text);
    }
}

/// Five digits are too few to stand out, but the word before them tells.
#[test]
fn short_numbers_of_a_device_or_a_workshop_go() {
    for (text, clean) in [
        ("ELM327 v1.5 SN12345", "ELM327 v1.5 <removed>"),
        ("OpenPort 2.0 SN TA12345", "OpenPort 2.0 SN <removed>"),
        ("Coding 00141 WSC 06325", "Coding 00141 WSC <removed>"),
        ("Seriennummer: 4711", "Seriennummer: <removed>"),
    ] {
        assert_eq!(plain(text), clean);
        assert_eq!(plain(clean), clean);
    }
    for text in [
        "connect (serial) 38400",
        "serial, 9600 baud",
        "STN1110 v4.2",
    ] {
        assert_eq!(plain(text), text);
    }
    let sent = trace(&["  > ATI   ->   ELM327 v1.5 SN12345 | "]);
    assert_eq!(sent, ["> ATI -> ELM327 v1.5 <removed>"]);
}

/// Commands of an STN chip are no VIN written in groups, and the log says
/// what they asked.
#[test]
fn commands_of_an_stn_chip_are_not_taken_for_a_vin() {
    let text = |t: &str| clean_text(t, &Known::default());
    for line in [
        "STP 21|STPBR 10400|STPTO 300",
        "STP 53 STPBR 500000 OK",
        "STPX H:740,D:1000021A9B,R:1",
        "Umgeschaltet mit STPX D:2101,R:1,T:55",
    ] {
        let clean = text(line);
        assert!(!clean.contains("<VIN>"), "{line}: {clean}");
        assert!(clean.contains("STP"), "{line}: {clean}");
    }
    // A VIN in groups still goes.
    assert!(text("WVW ZZZ 1K Z 6W 123456").starts_with("<VIN>"));

    let mut view = LogView::default();
    for (line, shown) in [
        (
            "  > STP 21|STPBR 10400   ->   OK | OK | ",
            "  > STP21 | STPBR10400 -> OK | OK",
        ),
        (
            "  > STPX H:8210F1, D:1800FF00, T:300, R:1   ->   5800 | ",
            "  > STPX H:8210F1 T:300 R:1: 18 00 FF 00 -> 5800",
        ),
        (
            "  > STPX H:8217F1, D:1A9B   ->   NO DATA | ",
            "  > STPX H:8217F1: 1A 9B -> NO DATA",
        ),
        (
            "  > STPX H:7E0, D:22F190   ->   7F2278 | ",
            "  > STPX H:7E0: 22 F1 90 -> 7F2278",
        ),
        ("  > ATKW   ->   1:EF 2:8F | ", "  > ATKW -> 1:EF 2:8F"),
    ] {
        assert_eq!(view.line(line), shown);
    }
    // The answer stays hidden where it names the car.
    let vin: String = "WVWZZZ1KZ6W123456"
        .bytes()
        .map(|b| format!("{b:02X}"))
        .collect();
    let line = view.line(&format!("  > STPX H:7E0, D:22F190   ->   62F190{vin} | "));
    assert!(line.contains("hidden"), "{line}");
    assert!(!line.contains("3132"), "{line}");
}

#[test]
fn the_k_line_through_an_obdlink_keeps_nothing_private() {
    // "AUZ7Z0A1234567" and a VIN, as `StnKLine` writes them into the log.
    let id = "41 55 5A 37 5A 30 41 31 32 33 34 35 36 37";
    let vin = "57 56 57 5A 5A 5A 31 4B 5A 36 57 31 32 33 34 35 36";
    let mut view = caruspex_record::LogView::new(String::new());
    for line in [
        format!("   K 8261F11A9BF0 <- 92 F1 61 5A 9B {id} 00"),
        format!("   K <- 92 F1 61 5A 9B {id} 00"),
        format!("   K 8261F11A90E5 <- 93 F1 61 5A 90 {vin} 00"),
        format!("   K <- 93 F1 61 5A 90 {vin} 00"),
    ] {
        let shown = view.line(&line);
        println!("{shown}");
        assert!(!shown.contains("31 32 33"), "{shown}");
    }
    for line in ["   STN ATKW <- 1:6B 2:8F", "   STN STP 22 <- OK"] {
        println!("{}", view.line(line));
    }
}
