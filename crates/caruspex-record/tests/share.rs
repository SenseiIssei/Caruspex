// "Mitschnitt teilen": the serial number of the VIN goes in every form the
// traffic carries it, the port name and the time of day go, and the shared
// file still replays.

mod common;

use caruspex_demo::{DemoClock, DemoOptions, DemoTransport};
use caruspex_i18n::Language;
use caruspex_link::Elm327;
use caruspex_protocols::Obd2;
use caruspex_record::{
    Known, RecordedDirection, RecordedEvent, Recording, RecordingMeta, RecordingTransport,
    ReplayPacing, ReplayTransport, VIN_HIDDEN, find_vins, load_recording, parse_recording,
    share_recording, share_recording_with,
};

use common::language;

const VIN: &str = "WVWZZZ1KZ6W123456";
const MASKED: &str = "WVWZZZ1KZ60000000";

fn event(t: f64, direction: RecordedDirection, data: &str) -> RecordedEvent {
    RecordedEvent {
        t,
        direction,
        data: data.as_bytes().to_vec(),
    }
}

/// One exchange per form a VIN answer takes.
fn every_form() -> Recording {
    use RecordedDirection::{Note, Rx, Tx};
    Recording {
        version: 1,
        created: "2026-11-17T08:15:42Z".into(),
        transport: "Bluetooth OBDLink CX (00:04:3E:12:34:56)".into(),
        adapter: "ELM327 v1.5".into(),
        events: vec![
            event(
                0.1,
                Note,
                "recording started in a running session, VIN WVWZZZ1KZ6W123456",
            ),
            // CAN, headers off, spaces off, the answer split over two reads
            // in the middle of a byte.
            event(0.2, Tx, "0902\r"),
            event(0.3, Rx, "014\r0:49020157565"),
            event(0.31, Rx, "7\r1:5A5A5A314B5A36\r2:57313233343536\r\r>"),
            // CAN, headers on, with spaces.
            event(0.4, Tx, "0902\r"),
            event(
                0.5,
                Rx,
                "7E8 10 14 49 02 01 57 56 57\r7E8 21 5A 5A 5A 31 4B 5A 36\r7E8 22 57 31 32 33 34 35 36\r\r>",
            ),
            // K-line, four bytes per line.
            event(0.6, Tx, "0902\r"),
            event(
                0.7,
                Rx,
                "49 02 01 00 00 00 57\r49 02 02 56 57 5A 5A\r49 02 03 5A 31 4B 5A\r49 02 04 36 57 31 32\r49 02 05 33 34 35 36\r\r>",
            ),
            // K-line with headers and a checksum byte at the end of each line.
            event(0.8, Tx, "0902\r"),
            event(
                0.9,
                Rx,
                "48 6B 10 49 02 01 00 00 00 57 E1\r48 6B 10 49 02 02 56 57 5A 5A E2\r48 6B 10 49 02 03 5A 31 4B 5A E3\r48 6B 10 49 02 04 36 57 31 32 E4\r48 6B 10 49 02 05 33 34 35 36 E5\r\r>",
            ),
            // UDS 22 F1 90, 29 bit headers without spaces.
            event(1.0, Tx, "22F190\r"),
            event(
                1.1,
                Rx,
                "18DAF1101014 62F190575657\r18DAF110215A5A5A314B5A36\r18DAF1102257313233343536\r\r>",
            ),
            event(1.2, Tx, "010C\r"),
            event(1.3, Rx, "410C1AF8\r\r>"),
        ],
        ..Recording::default()
    }
}

#[test]
fn the_vin_is_found_in_every_form() {
    assert_eq!(find_vins(&every_form()), vec![VIN.to_string()]);
}

#[test]
fn every_form_loses_the_serial_number() {
    let _lang = language(Language::English);
    let shared = share_recording(&every_form(), &[]);
    let text = String::from_utf8(shared.file.clone()).unwrap();
    for serial in ["313233343536", "31 32 33 34 35 36", "123456"] {
        assert!(!text.contains(serial), "{serial} in\n{text}");
    }
    // Maker, model and year stay readable.
    assert!(text.contains("5A5A5A314B5A36"));
    let again = parse_recording(&shared.file).unwrap();
    assert_eq!(again.events.len(), every_form().events.len());
    assert_eq!(find_vins(&again), vec![MASKED.to_string()]);
    // Five hex answers and the note.
    assert_eq!(shared.preview.vin_places, 6);
    assert_eq!(shared.preview.vins, vec![MASKED.to_string()]);
    // The Bluetooth address and the time of day are gone.
    assert!(!text.contains("00:04:3E"), "{text}");
    assert!(again.transport.is_empty());
    assert_eq!(again.created, "2026-11-17");
    assert!(shared.preview.transport_removed);
    // The other answers are untouched.
    assert!(text.contains("410C1AF8"));
    let kinds: Vec<&str> = shared
        .preview
        .requests
        .iter()
        .map(|(k, _)| k.as_str())
        .collect();
    assert!(
        kinds.contains(&"Vehicle data (VIN, software) (09)"),
        "{kinds:?}"
    );
    assert!(!shared.preview.sample.is_empty());
    assert_eq!(shared.preview.bytes, shared.file.len());
}

#[test]
fn a_known_vin_is_hidden_even_where_the_traffic_hides_it_well() {
    use RecordedDirection::{Rx, Tx};
    // Not in the answer to a request for the VIN, but the program knows it
    // from the session. In the greeting of the adapter all of it goes.
    let recording = Recording {
        version: 1,
        events: vec![
            event(0.1, Tx, "ATI\r"),
            event(0.2, Rx, "ELM327 v1.5 WVWZZZ1KZ6W123456\r\r>"),
            event(0.3, Tx, "ATDP\r"),
            event(0.4, Rx, "AUTO WVWZZZ1KZ6W123456\r\r>"),
        ],
        ..Recording::default()
    };
    let shared = share_recording(&recording, &[VIN]);
    let text = String::from_utf8(shared.file).unwrap();
    assert!(text.contains(MASKED), "{text}");
    assert!(!text.contains("123456"));
    assert_eq!(VIN_HIDDEN, 7);
}

#[test]
fn a_shared_demo_session_still_replays() {
    let _lang = language(Language::English);
    let path = std::env::temp_dir()
        .join("caruspex_rs_test_share_demo.jsonl")
        .to_string_lossy()
        .into_owned();
    let clock = DemoClock::new(600.0);
    {
        let mut elm = Elm327::new();
        let recorder = RecordingTransport::new(
            Box::new(DemoTransport::new(DemoOptions {
                clock: Some(clock.source()),
                latency_scale: 0.0,
                ..DemoOptions::default()
            })),
            &path,
            RecordingMeta::default(),
        );
        elm.connect(recorder, "6").expect("connect");
        assert!(elm.set_headers(true));
        assert_eq!(Obd2::new(&mut elm).read_vin(), DemoTransport::vin());
        elm.disconnect();
    }
    let recording = load_recording(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let shared = share_recording(&recording, &[]);
    let vin = DemoTransport::vin();
    let masked = format!("{}{}", &vin[..17 - VIN_HIDDEN], "0".repeat(VIN_HIDDEN));
    assert_eq!(shared.preview.vins, vec![masked.clone()]);

    let replay = ReplayTransport::from_recording(
        parse_recording(&shared.file).unwrap(),
        "shared",
        ReplayPacing::Fast,
    );
    let mut elm = Elm327::new();
    elm.connect(Box::new(replay), "6")
        .expect("the shared file replays");
    assert!(elm.set_headers(true));
    assert_eq!(Obd2::new(&mut elm).read_vin(), masked);
}

#[test]
fn a_long_recording_after_a_vin_answer_is_shared_quickly() {
    use RecordedDirection::{Rx, Tx};
    // Headers off, the VIN in indexed lines, then ordinary polling. A W at
    // the end of the first line starts a match that fails on the next line;
    // that failure must not be tried again over every short line after it.
    let mut events = vec![
        event(0.1, Tx, "0902\r"),
        event(
            0.2,
            Rx,
            "014\r0: 49 02 01 57 56 57\r1: 5A 5A 5A 31 4B 5A 36\r2: 57 31 32 33 34 35 36\r\r>",
        ),
    ];
    for i in 0..15 {
        let t = 1.0 + f64::from(i);
        events.push(event(t, Tx, "010C\r"));
        events.push(event(t + 0.05, Rx, "41 0C 1A F8\r\r>"));
    }
    let recording = Recording {
        version: 1,
        events,
        ..Recording::default()
    };
    let start = std::time::Instant::now();
    let shared = share_recording(&recording, &[]);
    let took = start.elapsed().as_secs_f64();
    assert_eq!(shared.preview.vins, vec![MASKED.to_string()]);
    assert_eq!(shared.preview.vin_places, 1);
    // Milliseconds of work; the old search took minutes here.
    assert!(took < 2.0, "{took:.1} s");
}

#[test]
fn a_vin_with_another_unit_answering_in_between_is_hidden() {
    use RecordedDirection::{Rx, Tx};
    // A functional 09 02: a second unit refuses between the frames of the
    // first, so a line that adds nothing to the VIN stands in the middle.
    let recording = Recording {
        version: 1,
        events: vec![
            event(0.1, Tx, "0902\r"),
            event(
                0.2,
                Rx,
                "7E8 10 14 49 02 01 57 56 57\r7E9 03 7F 09 11\r7E8 21 5A 5A 5A 31 4B 5A 36\r7E8 22 57 31 32 33 34 35 36\r\r>",
            ),
        ],
        ..Recording::default()
    };
    assert_eq!(find_vins(&recording), vec![VIN.to_string()]);
    let shared = share_recording(&recording, &[]);
    let text = String::from_utf8(shared.file).unwrap();
    assert!(!text.contains("31 32 33 34 35 36"), "{text}");
    assert!(text.contains("7E9 03 7F 09 11"), "{text}");
    assert_eq!(shared.preview.vin_places, 1);
}

/// Frames a car sends on its own, the VIN in pieces between others.
fn shared_text(events: Vec<RecordedEvent>, known: &[&str]) -> (String, usize, Vec<String>) {
    let recording = Recording {
        version: 1,
        events,
        ..Recording::default()
    };
    let found = find_vins(&recording);
    let shared = share_recording(&recording, known);
    let again = parse_recording(&shared.file).unwrap();
    let rx: Vec<u8> = again.events.iter().flat_map(|e| e.data.clone()).collect();
    let text = String::from_utf8(rx).unwrap().replace(' ', "");
    (text, shared.preview.vin_places, found)
}

#[test]
fn a_truck_vin_in_packets_loses_the_serial_number() {
    use RecordedDirection::{Rx, Tx};
    let start = "18ECFF00 20 12 00 03 FF EC FE 00\r";
    let packets = "18EBFF00 01 57 56 57 5A 5A 5A 31\r18FEF100 FF FF FF FF FF FF FF FF\r\
        18F00400 01 7D 7D 40 1F 00 F4 7D\r18FEEE00 5A FF FF FF FF FF FF FF\r\
        18FEE900 5A FF FF FF FF FF FF FF\r18FEEF00 5A FF FF FF FF FF FF FF\r\
        18FEF200 5A FF FF FF FF FF FF FF\r18EBFF00 02 4B 5A 36 57 31 32 33\r\
        18F00400 01 7D 7D 40 1F 00 F4 7D\r18EBFF00 03 34 35 36 2A FF FF FF\r";
    let elm_form = packets
        .replace("18EBFF00", "6 0EBFF 00")
        .replace("18F00400", "6 0F004 00");
    let elm_start = start.replace("18ECFF00", "7 0ECFF 00");
    let joined = |parts: [&str; 2]| parts.concat();
    for (rx, known, told) in [
        (joined([start, packets]), &[][..], true),
        (joined([start, packets]).replace(' ', ""), &[][..], true),
        (joined([&elm_start, &elm_form]), &[][..], true),
        // Listening began after the announcement.
        (packets.to_string(), &[][..], true),
        // And after the first packet; the session knows the VIN.
        (
            packets[packets.find('\r').unwrap()..].to_string(),
            &[VIN][..],
            false,
        ),
        // It stands in the middle of another message.
        (
            joined([&start.replace("EC FE", "CA FE"), packets]),
            &[][..],
            true,
        ),
    ] {
        let (text, places, found) =
            shared_text(vec![event(0.1, Tx, "ATMA\r"), event(0.2, Rx, &rx)], known);
        assert_eq!(found, if told { vec![VIN.to_string()] } else { vec![] });
        // The year stays, the plant and the number go.
        assert!(text.contains("024B5A3630303030"), "{text}");
        assert!(text.contains("033030302AFFFFFF"), "{text}");
        assert!(text.contains("017D7D401F00F47D"), "{text}");
        assert_eq!(places, 1);
    }
    // Packets of something else stay as they are.
    let other = joined([&start.replace("EC FE", "CA FE"), packets]).replace("5A 5A 5A", "5A 1F 5A");
    let (text, places, _) =
        shared_text(vec![event(0.1, Tx, "ATMA\r"), event(0.2, Rx, &other)], &[]);
    assert_eq!(
        (text, places),
        (format!("ATMA\r{}", other.replace(' ', "")), 0)
    );
}

#[test]
fn a_vin_in_the_frame_405_loses_the_serial_number() {
    use RecordedDirection::{Rx, Tx};
    let frames = "10 00 00 00 00 35 59 4A\r11 33 45 31 45 41 37 4B\r12 46 31 32 33 34 35 36\r";
    let with_id = frames.replace("\r1", "\r405 1").replacen("10", "405 10", 1);
    for (filter, rx) in [
        ("ATCRA405\r", frames),
        ("STFPA 0405,07FF\r", frames),
        ("ATMA\r", with_id.as_str()),
    ] {
        let events = vec![
            event(0.1, Tx, filter),
            event(0.2, Tx, "ATMA\r"),
            event(0.3, Rx, rx),
        ];
        let (text, places, found) = shared_text(events, &[]);
        assert_eq!(found, vec!["5YJ3E1EA7KF123456".to_string()]);
        // The plant (46) is the first of the seven.
        assert!(text.contains("1230303030303030"), "{text}");
        assert_eq!(places, 1);
    }
    // The same bytes of another frame are nobody's VIN.
    let events = vec![event(0.1, Tx, "ATCRA406\r"), event(0.3, Rx, frames)];
    let (text, places, found) = shared_text(events, &[]);
    assert_eq!(
        (text, places),
        (format!("ATCRA406\r{}", frames.replace(' ', "")), 0)
    );
    assert!(found.is_empty());
}

#[test]
fn a_vin_with_a_line_missing_goes_whole() {
    use RecordedDirection::{Rx, Tx};
    let answers = [
        // K-line, the third line is lost.
        (
            "0902\r",
            "49 02 01 00 00 00 57\r49 02 02 56 57 5A 5A\r49 02 04 36 57 31 32\r49 02 05 33 34 35 36\r\r>",
        ),
        (
            "0902\r",
            "486B1049020236575A5AE2\r486B1049020533343536E5\r\r>",
        ),
        // CAN, a frame is lost.
        (
            "0902\r",
            "7E8 10 14 49 02 01 57 56 57\r7E8 22 57 31 32 33 34 35 36\r\r>",
        ),
        ("0902\r", "014\r0:490201575657\r2:57313233343536\r\r>"),
        ("22F190\r", "18DAF110225731323334 3536\r\r>"),
    ];
    for (request, answer) in answers {
        let recording = Recording {
            version: 1,
            events: vec![
                event(0.1, Tx, request),
                event(0.2, Rx, answer),
                event(0.3, Tx, "010C\r"),
                event(0.4, Rx, "410C3132\r\r>"),
            ],
            ..Recording::default()
        };
        let shared = share_recording(&recording, &[]);
        let again = parse_recording(&shared.file).expect("still a recording");
        let after = String::from_utf8_lossy(&again.events[1].data).replace(' ', "");
        assert!(
            !after.contains("3334") && !after.contains("3536"),
            "{after}"
        );
        assert_eq!(after.len(), answer.replace(' ', "").len());
        assert_eq!(shared.preview.vin_places, 1);
        // Values are no VIN.
        assert_eq!(again.events[3].data, recording.events[3].data);
    }
    // "No data" stays as it was.
    let recording = Recording {
        version: 1,
        events: vec![event(0.1, Tx, "0902\r"), event(0.2, Rx, "NO DATA\r\r>")],
        ..Recording::default()
    };
    let shared = share_recording(&recording, &[]);
    assert_eq!(shared.preview.vin_places, 0);
}

/// The answers after sharing, one string per request.
fn answers_after(exchanges: &[(&str, &str)]) -> (Vec<String>, usize) {
    use RecordedDirection::{Rx, Tx};
    let mut events = Vec::new();
    for (request, answer) in exchanges {
        let t = 0.1 * events.len() as f64;
        events.push(event(t, Tx, &format!("{request}\r")));
        events.push(event(t + 0.05, Rx, &format!("{answer}\r\r>")));
    }
    let recording = Recording {
        version: 1,
        events,
        ..Recording::default()
    };
    let shared = share_recording(&recording, &[]);
    let again = parse_recording(&shared.file).expect("still a recording");
    let answers = again
        .events
        .iter()
        .filter(|e| e.direction == Rx)
        .map(|e| {
            String::from_utf8_lossy(&e.data)
                .trim_end_matches(['\r', '>'])
                .to_string()
        })
        .collect();
    (answers, shared.preview.ids_hidden)
}

#[test]
fn serial_numbers_and_workshop_codes_are_blanked() {
    let _lang = language(Language::English);
    let (after, hidden) = answers_after(&[
        // Serial number on CAN with headers: frames and lengths stay.
        (
            "22F18C",
            "7E8 10 0D 62 F1 8C 41 42 43\r7E8 21 31 32 33 34 35 36 37",
        ),
        // Workshop code, headers off.
        ("22F198", "009\r0:62F198010203\r1:040506"),
        // Fingerprint on a K-line.
        ("1A98", "5A98313233343536"),
        // The part number of a VW group unit stays, the workshop goes.
        ("1A9B", "5A9B384C30393036303138204D20303131300412D687"),
        ("2703", "67 03 A1 B2 C3 D4"),
    ]);
    assert_eq!(
        after,
        [
            "7E8 10 0D 62 F1 8C 30 30 30\r7E8 21 30 30 30 30 30 30 30",
            "009\r0:62F198303030\r1:303030",
            "5A98303030303030",
            "5A9B384C30393036303138204D203031313030303030",
            "67 03 30 30 30 30",
        ]
    );
    assert_eq!(hidden, 5);
}

#[test]
fn values_refusals_and_the_traffic_of_the_car_stay() {
    let _lang = language(Language::English);
    let same = [
        ("22F18C", "7E8 03 7F 22 31"),
        ("22F18C", "7F2231"),
        ("22F18C", "NO DATA"),
        ("22F187", "62F187384C30393036303138"),
        ("22F18C", "18DAF110037F2231"),
        ("2101", "6101313233343536"),
        ("ATMA", "7E8 03 41 0C 31 32\r3B3 31 32 33 34 35 36 37 38"),
        ("ATI", "ELM327 v1.5"),
        ("STDI", "OBDLink EX r1.0"),
        ("ATSP6", "OK"),
    ];
    let (after, hidden) = answers_after(&same);
    let before: Vec<&str> = same.iter().map(|(_, answer)| *answer).collect();
    assert_eq!(after, before);
    assert_eq!(hidden, 0);
}

#[test]
fn the_adapter_is_not_told_apart_from_another_one() {
    let _lang = language(Language::English);
    let (after, hidden) = answers_after(&[
        ("AT@2", "JAKOBS-ADAPTER"),
        ("STSN", "STSN\r112233445566"),
        ("ATI", "OBDII 11:22:33:44:55:66"),
    ]);
    let all = after.join("|");
    for secret in ["JAKOBS", "1122", "44:55"] {
        assert!(!all.contains(secret), "{all}");
    }
    assert!(all.contains("OBDII"), "{all}");
    assert_eq!(hidden, 3);
}

#[test]
fn a_truck_loses_its_serial_number() {
    let (after, _) = answers_after(&[(
        "00FEEC",
        "18ECFF0020120003FFECFE00\r18EBFF00015756575A5A5A31\r18EBFF00024B5A3657313233\r18EBFF00033435362AFFFFFF",
    )]);
    assert!(after[0].contains("18EBFF00015756575A5A5A31"), "{after:?}");
    for part in ["313233", "343536"] {
        assert!(!after[0].contains(part), "{after:?}");
    }
}

#[test]
fn a_vin_in_another_answer_is_found_too() {
    let (after, _) = answers_after(&[(
        "2101",
        "7E8 10 14 61 01 00 57 56 57\r7E8 21 5A 5A 5A 31 4B 5A 36\r7E8 22 57 31 32 33 34 35 36",
    )]);
    assert!(after[0].contains("5A 5A 5A 31 4B 5A 36"), "{after:?}");
    assert!(!after[0].contains("32 33 34"), "{after:?}");
}

#[test]
fn a_truck_message_does_not_keep_serial_number_and_adapter_name_in() {
    let _lang = language(Language::English);
    let (after, hidden) = answers_after(&[
        ("AT@2", "JAKOBS-ADAPTER"),
        (
            "ATMA",
            "18EBFF00015756575A5A5A31\r18EBFF00024B5A3657313233\r18EBFF00033435362AFFFFFF",
        ),
        ("22F18C", "62F18C41424331323334"),
        ("010C", "410C1AF8"),
    ]);
    assert_eq!(
        after,
        [
            "00000000000000",
            "18EBFF00015756575A5A5A31\r18EBFF00024B5A3630303030\r18EBFF00033030302AFFFFFF",
            "62F18C30303030303030",
            "410C1AF8",
        ]
    );
    assert_eq!(hidden, 2);
}

/// The same answers behind a request with its header, as an STN chip takes
/// it, and in the frames of TP 2.0 and of the K-line.
#[test]
fn a_request_with_its_header_hides_the_same() {
    let serial = "4142434431323334";
    for (request, answer) in [
        ("STPX H:7E0, D:22F18C, R:1", format!("62F18C{serial}")),
        ("STP 33|STPX H:7E0, D:22F18C", format!("62F18C{serial}")),
        ("STPX H:8217F1, D:1A98", format!("8AF1175A98{serial}00")),
        ("8217F11A9800", format!("8AF1175A98{serial}00")),
        (
            "STPX H:740, D:1000021A98",
            format!("3001000 0A5A98{serial}"),
        ),
    ] {
        let (lines, ids) = answers_after(&[(request, &answer)]);
        assert_eq!(ids, 1, "{request}");
        assert!(!lines.concat().contains("4142"), "{request}: {lines:?}");
    }
    // The rest of the answer comes after an acknowledgement.
    let (lines, _) = answers_after(&[
        ("STPX H:740, D:1000021A98", "300 20 00 0A 5A 98 41 42 43"),
        ("STPX H:740, D:B1", "300 11 44 31 32 33 34"),
        ("STPX H:740, D:1100022101", "300 12 00 03 61 01 41"),
    ]);
    let all = lines.concat().replace(' ', "");
    assert!(
        !all.contains("414243") && !all.contains("44313233"),
        "{all}"
    );
    assert!(all.contains("610141"), "{all}");
}

/// What the program wrote between the traffic is cleaned like its log, with
/// everything it knows.
#[test]
fn notes_lose_what_the_program_knows() {
    use RecordedDirection::Note;
    let recording = Recording {
        version: 1,
        events: vec![
            event(0.1, Note, "Connecting to Omas Stecker, STP 21|STPBR 10400"),
            event(0.2, Note, "   <- 5A 90 57 56 57 5A 5A 5A 31 4B"),
            event(0.3, Note, "   -> 82 10 F1 1A 90 2D"),
        ],
        ..Recording::default()
    };
    let known = Known {
        names: &["Omas Stecker"],
        ..Known::default()
    };
    let text = String::from_utf8(share_recording_with(&recording, &known).file).unwrap();
    assert!(!text.contains("Omas"), "{text}");
    assert!(!text.contains("5A 31 4B"), "{text}");
    for stays in ["STPBR 10400", "-> to 10: 1A 90"] {
        assert!(text.contains(stays), "{text}");
    }
}

/// The blocks of a KWP1281 unit as `StnKLine` reads them, one byte per
/// command: every byte of the unit is acknowledged with its complement, which
/// says the same once more. Between two blocks stands the short one that asks
/// for the next.
fn byte_by_byte(blocks: &[Vec<u8>]) -> Vec<RecordedEvent> {
    let mut events = Vec::new();
    let mut say = |sent: u8, answer: u8| {
        let t = events.len() as f64;
        let command = format!("STPX D:{sent:02X},R:1,T:1200\r");
        events.push(event(t, RecordedDirection::Tx, &command));
        let answer = format!("{answer:02X} \r\r>");
        events.push(event(t, RecordedDirection::Rx, &answer));
    };
    let mut counter = 1u8;
    for (n, data) in blocks.iter().enumerate() {
        let mut block = vec![data.len() as u8 + 3, counter, 0xF6];
        block.extend(data);
        block.push(0x03);
        // The adapter has read the very first byte itself.
        if n > 0 {
            say(0x03, block[0]);
        }
        for pair in block.windows(2) {
            say(!pair[0], pair[1]);
        }
        for byte in [0x03, counter.wrapping_add(1), 0x09] {
            say(byte, !byte);
        }
        counter = counter.wrapping_add(2);
    }
    events
}

#[test]
fn a_k_line_unit_read_byte_by_byte_keeps_nothing_private() {
    let blocks = |id: &str, vin: &str, shop: [u8; 2]| {
        byte_by_byte(&[
            b"8E0920932K  ".to_vec(),
            format!(" {}", &id[..11]).into_bytes(),
            format!("{} {}", &id[11..], &vin[..8]).into_bytes(),
            vin.as_bytes()[8..].to_vec(),
            vec![0x00, 0x36, 0xC0, shop[0], shop[1]],
        ])
    };
    let real = blocks("AUZ7Z0A1234567", VIN, [0x18, 0xBF]);
    let hidden = blocks("AUZ7Z0A0000000", MASKED, [0x30, 0x30]);
    let recording = Recording {
        events: real,
        ..Recording::default()
    };
    let shared = share_recording(&recording, &[]);
    let file = parse_recording(&shared.file).unwrap();
    let text = |events: &[RecordedEvent]| -> Vec<String> {
        events
            .iter()
            .map(|e| String::from_utf8_lossy(&e.data).into_owned())
            .collect()
    };
    let (is, should) = (text(&file.events), text(&hidden));
    assert_eq!(is.len(), should.len());
    for (n, (is, should)) in is.iter().zip(&should).enumerate() {
        assert_eq!(is, should, "event {n}");
    }
    assert_eq!(shared.preview.vins, [MASKED]);
}

#[test]
fn a_late_answer_on_the_k_line_is_blanked_too() {
    // "One moment please", and then the answer without another question.
    let (out, _) = answers_after(&[
        ("STPX D:8261F11A98EE,T:60", "83 F1 61 7F 1A 78 E6"),
        ("STM", "88 F1 61 5A 98 41 42 43 31 32 33 AA"),
        ("STPX D:8261F12101F6,T:60", "83 F1 61 61 01 41 F8"),
    ]);
    assert_eq!(out[0], "83 F1 61 7F 1A 78 E6");
    assert!(!out[1].contains("41 42 43"), "{out:?}");
    assert_eq!(out[2], "83 F1 61 61 01 41 F8");
}
