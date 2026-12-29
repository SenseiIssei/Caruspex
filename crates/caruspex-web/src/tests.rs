use super::*;

use caruspex_demo::{DemoClock, DemoOptions, DemoTransport};
use caruspex_link::{Elm327, Transport};
use caruspex_protocols::obd2::Obd2;

/// Sends a command the way the page does (with CR) and reads until the prompt.
fn exchange(port: &mut dyn Transport, cmd: &str) -> String {
    let mut line = cmd.as_bytes().to_vec();
    line.push(b'\r');
    assert!(port.write(&line));
    let mut reply = Vec::new();
    for _ in 0..200 {
        reply.extend(port.read(50));
        if reply.contains(&b'>') {
            break;
        }
    }
    String::from_utf8_lossy(&reply).into_owned()
}

/// Runs one operation to the end, like the loop in app.js.
fn run(session: &mut Session, port: &mut dyn Transport, op: Op) -> Vec<&'static str> {
    session.begin(op);
    let mut sent = Vec::new();
    while let Some((cmd, _)) = session.next_command() {
        sent.push(cmd);
        let reply = exchange(port, cmd);
        session.feed(&reply);
    }
    sent
}

fn codes(session: &Session, kind: Kind) -> Vec<String> {
    let mut c: Vec<String> = session
        .faults()
        .iter()
        .filter(|f| f.kind == kind)
        .map(|f| f.code.clone())
        .collect();
    c.sort();
    c
}

#[test]
fn reads_and_clears_the_demo_car() {
    let clock = DemoClock::new(300.0);
    let mut port = DemoTransport::new(DemoOptions::with_clock(&clock));
    let mut s = Session::new();

    run(&mut s, &mut port, Op::Connect);
    assert_eq!(s.failure(), None, "{}", s.result_json());
    assert!(s.version().contains("ELM327"), "{}", s.version());
    assert_eq!(s.protocol(), '6');

    run(&mut s, &mut port, Op::ReadFaults);
    assert_eq!(s.failure(), None);
    assert_eq!(codes(&s, Kind::Stored), ["P0171", "P0420"]);
    assert_eq!(codes(&s, Kind::Pending), ["P0300"]);
    assert!(s.faults().iter().all(|f| f.ecu == "7E8"));
    let engine = s
        .ecus()
        .iter()
        .find(|e| e.ecu == "7E8")
        .expect("engine status");
    assert!(engine.mil);
    assert_eq!(engine.count, 2);

    run(&mut s, &mut port, Op::Clear);
    assert_eq!(s.cleared(), Some(true), "{}", s.result_json());
    assert!(codes(&s, Kind::Stored).is_empty());
    assert!(codes(&s, Kind::Pending).is_empty());
    // Permanent codes stay until the monitors pass again (mode 0A).
    assert_eq!(codes(&s, Kind::Permanent), ["P0171", "P0420"]);
    assert!(!s.ecus().iter().any(|e| e.mil));

    let json = s.result_json();
    assert!(
        json.starts_with("{\"op\":\"clear\",\"error\":\"\""),
        "{json}"
    );
    assert!(json.contains("\"cleared\":true"), "{json}");
}

/// The same demo car through the app's own driver: both must see the same
/// codes from the same control units.
#[test]
fn agrees_with_the_core_on_the_demo_car() {
    let clock = DemoClock::new(300.0);
    let options = DemoOptions::with_clock(&clock);

    let mut elm = Elm327::new();
    elm.connect(Box::new(DemoTransport::new(options.clone())), "6")
        .expect("connects");
    elm.set_headers(true);
    let core = Obd2::new(&mut elm).read_faults().expect("faults");
    let mut core_codes: Vec<(String, String)> = core
        .iter()
        .map(|f| (f.code.clone(), f.ecu_source.clone()))
        .collect();
    core_codes.sort();

    let mut port = DemoTransport::new(options);
    let mut s = Session::new();
    run(&mut s, &mut port, Op::Connect);
    run(&mut s, &mut port, Op::ReadFaults);
    let mut web: Vec<(String, String)> = s
        .faults()
        .iter()
        .map(|f| (f.code.clone(), f.ecu.clone()))
        .collect();
    web.sort();
    assert!(!core_codes.is_empty());
    assert_eq!(web, core_codes);
}

#[test]
fn only_the_fixed_commands_are_sent() {
    let clock = DemoClock::new(300.0);
    let mut port = DemoTransport::new(DemoOptions::with_clock(&clock));
    let mut s = Session::new();
    let mut all = run(&mut s, &mut port, Op::Connect);
    all.extend(run(&mut s, &mut port, Op::ReadFaults));
    all.extend(run(&mut s, &mut port, Op::Clear));
    let allowed = [
        "ATZ", "ATE0", "ATL0", "ATS1", "ATH1", "ATSP0", "0100", "ATDPN", "ATRV", "03", "07", "0A",
        "0101", "04",
    ];
    assert!(all.iter().all(|c| allowed.contains(c)), "{all:?}");
    // 04 only when clearing was asked for.
    assert_eq!(all.iter().filter(|c| **c == "04").count(), 1);
}

#[test]
fn ignition_off_is_told_apart_from_no_adapter() {
    let mut s = Session::new();
    s.begin(Op::Connect);
    assert_eq!(s.next_command(), Some(("ATZ", 2500)));
    s.feed("");
    assert_eq!(s.failure(), Some(Failure::NoAdapter));
    assert_eq!(s.next_command(), None);

    s.begin(Op::Connect);
    s.next_command();
    s.feed("ATZ\r\r\rELM327 v1.5\r\r>");
    for _ in SETTINGS {
        s.next_command();
        s.feed("OK\r\r>");
    }
    assert_eq!(s.next_command().map(|c| c.0), Some("0100"));
    s.feed("SEARCHING...\rUNABLE TO CONNECT\r\r>");
    assert_eq!(s.failure(), Some(Failure::NoCar));
    assert!(s.result_json().contains("\"error\":\"no_car\""));
}

fn read_with(protocol: &str, stored: &str, status: &str) -> Session {
    let mut s = Session::new();
    s.begin(Op::Connect);
    while let Some((cmd, _)) = s.next_command() {
        s.feed(match cmd {
            "ATZ" => "ELM327 v2.1\r>",
            "0100" => "SEARCHING...\r48 6B 10 41 00 BE 3F A8 13 00\r>",
            "ATDPN" => protocol,
            "ATRV" => "12.4V\r>",
            _ => "OK\r>",
        });
    }
    s.begin(Op::ReadFaults);
    while let Some((cmd, _)) = s.next_command() {
        s.feed(match cmd {
            "03" => stored,
            "0101" => status,
            _ => "NO DATA\r>",
        });
    }
    s
}

#[test]
fn k_line_frames_have_no_count_and_a_checksum() {
    // ISO 9141-2: three codes per frame, a second frame for the fourth.
    let s = read_with(
        "A3\r>",
        "48 6B 10 43 01 33 04 20 03 01 7E\r48 6B 10 43 01 71 00 00 00 00 12\r>",
        "48 6B 10 41 01 84 07 65 00 AB\r>",
    );
    assert_eq!(s.failure(), None);
    assert_eq!(
        codes(&s, Kind::Stored),
        ["P0133", "P0171", "P0301", "P0420"]
    );
    assert!(s.faults().iter().all(|f| f.ecu == "10"));
    assert_eq!(unit_of("10"), 1);
    assert_eq!(
        s.ecus(),
        [EcuStatus {
            ecu: "10".into(),
            mil: true,
            count: 4
        }]
    );
}

#[test]
fn can_29_bit_and_multi_frame_answers() {
    // Five codes do not fit one CAN frame: a first frame (12 bytes in all)
    // and one consecutive frame; the padding after the 12th byte is dropped.
    let s = read_with(
        "A7\r>",
        "18DAF110 10 0C 43 05 01 33 04 20\r18DAF110 21 03 01 01 71 C1 23 AA\r>",
        "18DAF110 06 41 01 85 07 65 00\r>",
    );
    assert_eq!(s.protocol(), '7');
    assert_eq!(
        codes(&s, Kind::Stored),
        ["P0133", "P0171", "P0301", "P0420", "U0123"]
    );
    assert_eq!(unit_of("18DAF110"), 1);
    assert_eq!(s.ecus()[0].count, 5);
}

#[test]
fn can_without_spaces_and_two_control_units() {
    let s = read_with(
        "A6\r>",
        "7E8044301042000\r7E90443010700\r>",
        "7E80641018107650000\r>",
    );
    let mut all: Vec<(String, String)> = s
        .faults()
        .iter()
        .map(|f| (f.ecu.clone(), f.code.clone()))
        .collect();
    all.sort();
    assert_eq!(
        all,
        [
            ("7E8".to_string(), "P0420".to_string()),
            ("7E9".to_string(), "P0700".to_string())
        ]
    );
}

#[test]
fn a_bus_error_is_not_an_empty_memory() {
    let s = read_with("A6\r>", "CAN ERROR\r>", "NO DATA\r>");
    assert_eq!(s.failure(), Some(Failure::Bus));
    assert!(s.faults().is_empty());
}

/// A connected session (CAN) in which every command gets `reply`.
fn all_answer(op: Op, reply: &str) -> Session {
    let mut s = read_with("A6\r>", "7E8 02 43 00\r>", "7E8 06 41 01 00 07 65 00\r>");
    assert_eq!(s.failure(), None);
    s.begin(op);
    while s.next_command().is_some() {
        s.feed(reply);
    }
    s
}

#[test]
fn silence_is_not_an_empty_memory() {
    for op in [Op::ReadFaults, Op::Clear] {
        // The adapter was pulled out or its radio link broke.
        let s = all_answer(op, "");
        assert_eq!(s.failure(), Some(Failure::NoAdapter), "{op:?}");
        assert_ne!(s.cleared(), Some(true), "{op:?}");
        // The ignition was switched off: the adapter is there, the car not.
        let s = all_answer(op, "NO DATA\r\r>");
        assert_eq!(s.failure(), Some(Failure::NoCar), "{op:?}");
        assert_ne!(s.cleared(), Some(true), "{op:?}");
    }
    // Old cars without faults say nothing to 03, but they answer 0101.
    let s = read_with("A3\r>", "NO DATA\r>", "48 6B 10 41 01 00 07 65 00 AB\r>");
    assert_eq!(s.failure(), None);
    assert!(s.faults().is_empty());
}

/// The car answers, but the question for the stored codes got nothing: the
/// page said "No faults stored".
#[test]
fn unread_stored_codes_are_not_an_empty_memory() {
    let two = "7E8 06 41 01 82 07 65 00\r>";
    let none = "7E8 06 41 01 00 07 65 00\r>";
    for (stored, status) in [
        ("NO DATA\r>", two),
        ("STOPPED\r>", two),
        ("7E8 03 7F 03 11\r>", two),
        ("7E8 03 7F 03 22\r>", none),
        ("NO DATA\r>", "7E8 03 7F 01 12\r>"),
    ] {
        let s = read_with("A6\r>", stored, status);
        assert_eq!(s.failure(), Some(Failure::Bus), "{stored:?} {status:?}");
    }
    // Silent, but it counts no stored codes; and one of two that answers.
    for stored in ["NO DATA\r>", "7E8 02 43 00\r7E9 03 7F 03 11\r>"] {
        assert_eq!(read_with("A6\r>", stored, none).failure(), None);
    }
}

/// The engine clears, the gearbox refuses and keeps its code: the page said
/// that the fault memory was cleared.
#[test]
fn a_refusal_is_not_cleared() {
    let clear = |answer: &str, left: &str| {
        let mut s = read_with("A6\r>", "7E8 02 43 00\r>", "7E8 06 41 01 00 07 65 00\r>");
        s.begin(Op::Clear);
        while let Some((cmd, _)) = s.next_command() {
            s.feed(match cmd {
                "04" => answer,
                "03" => left,
                "0101" => "7E8 06 41 01 00 07 65 00\r>",
                _ => "NO DATA\r>",
            });
        }
        s.cleared()
    };
    let refused = "7E8 01 44\r7E9 03 7F 04 22\r>";
    let left = "7E8 02 43 00\r7E9 04 43 01 07 00\r>";
    assert_eq!(clear(refused, left), Some(false));
    assert_eq!(clear(refused, "7E8 02 43 00\r7E9 02 43 00\r>"), Some(true));
    // "Not yet" and then done; a code that came back at once.
    assert_eq!(clear("7E8 03 7F 04 78\r7E8 01 44\r>", left), Some(true));
}

#[test]
fn a_long_answer_with_a_lost_frame_is_no_answer() {
    // Seven codes in three frames; the second one or the last one got lost.
    for stored in [
        "7E8 10 10 43 07 01 33 04 20\r7E8 22 01 07 00 AA AA AA AA\r>",
        "7E8 10 10 43 07 01 33 04 20\r7E8 21 03 01 01 71 03 02 03\r>",
        // The first one, or it arrived with noise in it; the same with an
        // answer of one line.
        "7E8 21 03 01 01 71 03 02 03\r7E8 22 03 07 00 AA AA AA AA\r>",
        "7E8 10 1~ 43 07 01 33 04 20\r7E8 21 03 01 01 71 03 02 03\r>",
        "7E8 04 43 01 0~ 33\r7E9 02 43 00\r>",
    ] {
        let s = read_with("A6\r>", stored, "7E8 06 41 01 87 07 65 00\r>");
        assert_eq!(s.failure(), Some(Failure::Bus), "{stored:?}");
    }
    // A frame that came twice does no harm.
    let s = read_with(
        "A6\r>",
        "7E8 10 10 43 07 01 33 04 20\r7E8 21 03 01 01 71 03 02 03\r\
         7E8 21 03 01 01 71 03 02 03\r7E8 22 03 07 00 AA AA AA AA\r>",
        "7E8 06 41 01 87 07 65 00\r>",
    );
    assert_eq!(s.failure(), None);
    assert_eq!(
        codes(&s, Kind::Stored),
        [
            "P0133", "P0171", "P0301", "P0302", "P0303", "P0420", "P0700"
        ]
    );
}

#[test]
fn decode_matches_the_database() {
    for (a, b) in [
        (0x01, 0x33),
        (0x04, 0x20),
        (0x41, 0x23),
        (0x81, 0x00),
        (0xC1, 0x23),
        (0xFF, 0xFF),
    ] {
        assert_eq!(
            decode_dtc(a, b),
            caruspex_data::dtc::decode_dtc(i32::from(a), i32::from(b))
        );
    }
    assert_eq!(decode_dtc(0, 0), "");
}

#[test]
fn json_numbers_and_escapes() {
    let mut j = Json::default();
    j.num(0);
    j.raw(",");
    j.num(4_294_967_295);
    j.raw(",");
    j.str("a\"b\\c\n");
    assert_eq!(j.0, "0,4294967295,\"a\\\"b\\\\c \"");
}

/// The page's demo car answers like the app's demo car, byte for byte.
#[test]
fn the_page_demo_car_answers_like_the_app_demo_car() {
    let clock = DemoClock::new(300.0);
    let mut port = DemoTransport::new(DemoOptions::with_clock(&clock));
    let mut car = demo::DemoCar::new();
    let commands = [
        "ATZ", "ATE0", "ATL0", "ATS1", "ATH1", "ATSP0", "0100", "ATDPN", "ATRV", "03", "07", "0A",
        "0101", "04", "03", "07", "0A", "0101", "0100", "ATRV",
    ];
    for cmd in commands {
        let app = exchange(&mut port, cmd);
        let page = car.answer(&(cmd.to_string() + "\r"));
        // The app's adapter prints its banner once when the port opens.
        let app = app.strip_prefix("ELM327 v1.5\r\r>").unwrap_or(&app);
        assert_eq!(page, app, "{cmd}");
    }
}

/// The whole round on the page's demo car: connect, read, clear, read again.
#[test]
fn the_page_demo_car_gives_the_same_results() {
    let clock = DemoClock::new(300.0);
    let mut port = DemoTransport::new(DemoOptions::with_clock(&clock));
    let mut app = Session::new();
    let mut page = Session::new();
    let mut car = demo::DemoCar::new();
    for op in [Op::Connect, Op::ReadFaults, Op::Clear, Op::ReadFaults] {
        run(&mut app, &mut port, op);
        page.begin(op);
        while let Some((cmd, _)) = page.next_command() {
            let reply = car.answer(cmd);
            page.feed(&reply);
        }
        assert_eq!(page.result_json(), app.result_json(), "{op:?}");
    }
    assert_eq!(page.failure(), None);
    assert_eq!(codes(&page, Kind::Permanent), ["P0171", "P0420"]);
    assert!(codes(&page, Kind::Stored).is_empty());
}

#[test]
fn the_page_demo_car_does_not_know_other_commands() {
    let mut car = demo::DemoCar::new();
    assert_eq!(car.answer("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(car.answer("ATMA"), "?\r\r>");
    assert_eq!(car.answer("2E F1 90 00"), "?\r\r>");
}
