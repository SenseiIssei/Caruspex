//! SAE J1939 end to end: the demo truck behind the demo ELM327 in protocol
//! A, through the real Elm327 driver and the J1939 session.

use std::sync::{Arc, Mutex};

use caruspex_demo::{DemoAdapter, DemoClock, DemoOptions, DemoTransport, DemoVehicle};
use caruspex_link::{Elm327, ElmStatus, FrameLink, LogFn};
use caruspex_protocols::j1939::params::{J1939_KEY_BASE, Reading};
use caruspex_protocols::j1939::{AckKind, J1939Session, SpnConversion};

struct Truck {
    clock: DemoClock,
    elm: Elm327,
    session: J1939Session,
    log: Arc<Mutex<Vec<String>>>,
}

fn truck_with(adapter: DemoAdapter, rates: &[u32]) -> Result<Truck, String> {
    let clock = DemoClock::new(600.0);
    let options = DemoOptions {
        adapter,
        clock: Some(clock.source()),
        latency_scale: 0.0,
        vehicle: DemoVehicle::Truck,
        ..DemoOptions::default()
    };
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    let make_log = move || -> LogFn {
        let sink = sink.clone();
        Box::new(move |line: &str| sink.lock().unwrap().push(line.to_string()))
    };
    let mut elm = Elm327::new();
    elm.set_log(make_log());
    let kbit = elm.connect_j1939(Box::new(DemoTransport::new(options)), rates)?;
    assert_eq!(kbit, 250);
    let mut session = J1939Session::new();
    session.set_waits(300, 700);
    session.set_log(make_log());
    Ok(Truck {
        clock,
        elm,
        session,
        log,
    })
}

fn truck() -> Truck {
    truck_with(DemoAdapter::CloneV15, &[250]).expect("connects")
}

/// A truck takes frames only over their own way: a line for a car is not
/// checked by its list.
#[test]
fn a_line_for_a_car_does_not_go_to_a_truck() {
    let mut t = truck();
    t.log.lock().unwrap().clear();
    for line in [
        "F000FFFFFFFFFFFF",
        "0100",
        "0322F19000000000",
        "STPX H:18DA00F9, D:0100",
    ] {
        assert_eq!(t.elm.send(line, 100).status, ElmStatus::Negative, "{line}");
    }
    let log = t.log.lock().unwrap().join("\n");
    assert!(!log.contains("F000FF") && !log.contains("STPX"), "{log}");
    assert_eq!(t.elm.send("ATRV", 1000).status, ElmStatus::Ok);
}

#[test]
fn connects_by_listening_and_finds_the_rate() {
    let t = truck();
    assert_eq!(t.elm.j1939_kbit(), 250);
    assert!(t.elm.protocol_text().contains("J1939"));
    // 500 first: nothing to hear there, then 250.
    let t = truck_with(DemoAdapter::GenuineV14b, &[500, 250]).expect("connects");
    assert_eq!(t.elm.j1939_kbit(), 250);
    assert_eq!(t.elm.connect_trace().protocols_tried, "BA");
    // Only 500: the truck is not heard.
    let error = truck_with(DemoAdapter::CloneV15, &[500])
        .err()
        .expect("fails");
    assert!(error.contains("J1939"), "{error}");
}

#[test]
fn an_obdlink_takes_500_kbit_with_its_own_command() {
    // STPBR on an STN chip; the demo truck stays at 250, so nothing is heard
    // at 500, but the command must be accepted on the way.
    let error = truck_with(DemoAdapter::ObdLinkEx, &[500])
        .err()
        .expect("fails");
    assert!(error.contains("9"), "{error}");
}

#[test]
fn units_values_and_active_faults_by_listening() {
    let mut t = truck();
    let frames = t.session.listen(&mut t.elm, 400).unwrap();
    assert!(frames > 20, "{frames}");
    let units: Vec<u8> = t.session.units().iter().map(|u| u.address).collect();
    assert_eq!(units, vec![0x00, 0x03, 0x0B, 0x17, 0xEE]);

    let values = t.session.values();
    let get = |spn: u32| {
        values
            .iter()
            .find(|v| v.spn == spn)
            .unwrap_or_else(|| panic!("SPN {spn}"))
            .reading
    };
    assert!(matches!(get(190), Reading::Value(rpm) if (500.0..2000.0).contains(&rpm)));
    // Ten minutes after the start the engine is nearly warm.
    assert_eq!(get(110), Reading::Value(80.0));
    assert!(matches!(get(96), Reading::Value(v) if (v - 62.0).abs() < 0.5));
    assert!(matches!(get(168), Reading::Value(v) if (v - 28.0).abs() < 0.01));
    assert!(matches!(get(171), Reading::Value(v) if (v - 12.5).abs() < 0.05));
    // The sensor of the active fault says "error".
    assert_eq!(get(105), Reading::Error);

    let active = t.session.active_faults(&mut t.elm).unwrap();
    let engine = active
        .iter()
        .find(|u| u.address == 0x00)
        .expect("engine DM1");
    assert!(engine.lamps.mil.on() && engine.lamps.amber_warning.on());
    assert!(!engine.lamps.red_stop.on());
    let codes: Vec<(u32, u8, Option<u8>)> = engine
        .dtcs
        .iter()
        .map(|d| (d.spn, d.fmi, d.occurrences))
        .collect();
    assert_eq!(codes, vec![(105, 3, Some(7)), (111, 17, Some(2))]);
    assert!(
        engine
            .dtcs
            .iter()
            .all(|d| d.conversion == SpnConversion::V4)
    );
    // The other units send a DM1 without faults.
    assert_eq!(active.len(), 5);
    assert!(
        active
            .iter()
            .filter(|u| u.address != 0)
            .all(|u| u.dtcs.is_empty())
    );
}

#[test]
fn requests_previous_faults_identification_and_counters() {
    let mut t = truck();
    t.session.listen(&mut t.elm, 300).unwrap();
    let previous = t.session.previous_faults(&mut t.elm).unwrap();
    let find = |a: u8| previous.iter().find(|u| u.address == a).expect("DM2");
    assert_eq!(find(0x00).dtcs[0].spn, 1761);
    assert_eq!(find(0x00).dtcs[0].fmi, 18);
    assert_eq!(find(0x0B).dtcs[0].spn, 904);
    assert!(find(0x03).dtcs.is_empty());
    // The tester claimed F9 before asking.
    assert_eq!(t.session.address(), (0xF9, true));

    // VIN straight from the engine: RTS, CTS, three packets, end of message.
    let vin = t.session.read_vin(&mut t.elm).unwrap();
    assert_eq!(vin.as_deref(), Some(DemoTransport::truck_vin()));

    let components = t.session.component_ids(&mut t.elm).unwrap();
    assert_eq!(components.len(), 5);
    let engine = &components.iter().find(|(a, _)| *a == 0).unwrap().1;
    assert_eq!(engine.make, "CARUSPEX");
    assert_eq!(engine.model, "CX-D13");
    let software = t.session.software_ids(&mut t.elm).unwrap();
    let engine_sw = &software.iter().find(|(a, _)| *a == 0).unwrap().1;
    assert_eq!(
        engine_sw,
        &vec!["ECM 4.2.1".to_string(), "BOOT 1.07".to_string()]
    );

    t.session.read_counters(&mut t.elm).unwrap();
    let hours = t
        .session
        .values()
        .into_iter()
        .find(|v| v.spn == 247)
        .expect("engine hours");
    assert!(matches!(hours.reading, Reading::Value(h) if (h - 12_345.77).abs() < 0.1));
    assert_eq!(
        caruspex_protocols::j1939::find_param(247).unwrap().key(),
        J1939_KEY_BASE + 247
    );

    // Engine, cluster and tachograph each keep the VIN.
    let vins = t.session.read_vins(&mut t.elm).unwrap();
    assert_eq!(
        vins.iter().map(|(a, _)| *a).collect::<Vec<_>>(),
        vec![0x00, 0x17, 0xEE]
    );
    assert!(vins.iter().all(|(_, v)| v == DemoTransport::truck_vin()));

    // Idle hours, both odometers and DM21 on request.
    t.session.read_usage(&mut t.elm).unwrap();
    let values = t.session.values();
    let from = |spn: u32, source: u8| {
        values
            .iter()
            .find(|v| v.spn == spn && v.source == source)
            .map(|v| v.reading)
            .unwrap_or_else(|| panic!("SPN {spn} from {source:02X}"))
    };
    assert!(matches!(from(235, 0x00), Reading::Value(h) if (h - 3_950.25).abs() < 0.01));
    assert!(matches!(from(245, 0x17), Reading::Value(km) if km > 512_000.0));
    assert!(matches!(from(917, 0xEE), Reading::Value(km) if km > 512_000.0));
    assert_eq!(from(3294, 0x00), Reading::Value(8_412.0));
    assert_eq!(from(3296, 0x00), Reading::Value(9_870.0));
}

#[test]
fn clearing_active_then_previous_faults() {
    let mut t = truck();
    let cleared = t.session.clear_active(&mut t.elm).unwrap();
    assert_eq!(cleared.acks.len(), 5);
    assert!(cleared.acks.iter().all(|(_, k)| *k == AckKind::Positive));
    assert!(cleared.confirmed());
    t.clock.advance(2.0);
    let active = t.session.active_faults(&mut t.elm).unwrap();
    assert!(
        active
            .iter()
            .all(|u| u.dtcs.is_empty() && !u.lamps.any_on())
    );
    let previous = t.session.previous_faults(&mut t.elm).unwrap();
    let engine: Vec<u32> = previous
        .iter()
        .find(|u| u.address == 0)
        .unwrap()
        .dtcs
        .iter()
        .map(|d| d.spn)
        .collect();
    assert_eq!(engine, vec![1761, 105, 111]);
    assert!(t.session.clear_previous(&mut t.elm).unwrap().confirmed());
    let previous = t.session.previous_faults(&mut t.elm).unwrap();
    assert!(previous.iter().all(|u| u.dtcs.is_empty()));
    assert!(t.log.lock().unwrap().iter().any(|l| l.contains("DM11")));
}

#[test]
fn the_link_names_itself() {
    let t = truck();
    assert!(FrameLink::name(&t.elm).contains("J1939"));
}

/// A bus that answers every exchange with the frames a script gives it for
/// that call, addressed to the tester that sent the frame.
struct ScriptedBus {
    calls: usize,
    tester: u8,
    script: fn(usize, u8) -> Vec<caruspex_link::BusFrame>,
}

impl FrameLink for ScriptedBus {
    fn exchange(
        &mut self,
        send: Option<&caruspex_link::BusFrame>,
        _listen_ms: u64,
        seen: &mut dyn FnMut(&caruspex_link::BusFrame) -> bool,
    ) -> Result<(), String> {
        if let Some(frame) = send {
            self.tester = frame.id as u8;
        }
        let frames = (self.script)(self.calls, self.tester);
        self.calls += 1;
        for frame in frames {
            if seen(&frame) {
                break;
            }
        }
        Ok(())
    }
    fn name(&self) -> String {
        "scripted".into()
    }
}

/// The engine (address 00) to the tester: a transport frame of the VIN group.
fn from_engine(pgn: u32, tester: u8, data: &[u8]) -> caruspex_link::BusFrame {
    caruspex_link::BusFrame {
        id: (7 << 26) | (pgn << 8) | (u32::from(tester) << 8),
        data: data.to_vec(),
    }
}

#[test]
fn a_sender_that_starts_its_transfer_over_does_not_break_the_cts() {
    // The engine announces 2 packets, then, while the tester waits for them,
    // announces the same group again with 5 packets and sends 3 of them.
    // The tester then misses packet 4 of an answer it thinks has only 2.
    fn script(call: usize, tester: u8) -> Vec<caruspex_link::BusFrame> {
        let rts = |packets: u8, size: u8| {
            from_engine(
                0xEC00,
                tester,
                &[0x10, size, 0, packets, 0xFF, 0xEC, 0xFE, 0x00],
            )
        };
        let dt = |n: u8| {
            from_engine(
                0xEB00,
                tester,
                &[n, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37],
            )
        };
        match call {
            // The address claim, then the request.
            0 => Vec::new(),
            1 => vec![rts(2, 0x0E)],
            2 => vec![rts(5, 0x23), dt(1), dt(2), dt(3)],
            _ => Vec::new(),
        }
    }
    let mut bus = ScriptedBus {
        calls: 0,
        tester: 0,
        script,
    };
    let mut session = J1939Session::new();
    session.set_waits(10, 10);
    // No panic, no CTS for 255 packets: the transfer is given up.
    let _ = session.read_vin(&mut bus);
    assert!(bus.calls < 40, "{}", bus.calls);
}

/// A frame of the unit at `source` to everybody (or to `to`).
fn from_unit(source: u8, pgn: u32, to: u8, data: &[u8]) -> caruspex_link::BusFrame {
    let low = if pgn & 0xFF00 < 0xF000 {
        u32::from(to) << 8
    } else {
        0
    };
    caruspex_link::BusFrame {
        id: (6 << 26) | (pgn << 8) | low | u32::from(source),
        data: data.to_vec(),
    }
}

const DM1: u32 = 0xFECA;
const DM2: u32 = 0xFECB;

/// Three faults, 14 bytes in two packets: SPN 110, 100 and 190, FMI 0.
const LONG_LIST: [u8; 14] = [0x04, 0xFF, 110, 0, 0, 1, 100, 0, 0, 1, 190, 0, 0, 1];

/// The long list of the engine: the announcement and both packets.
fn long_list(pgn: u32) -> [caruspex_link::BusFrame; 3] {
    let p = pgn.to_le_bytes();
    let packet = |n: usize| {
        let mut data = vec![n as u8];
        data.extend_from_slice(&LONG_LIST[(n - 1) * 7..n * 7]);
        from_unit(0, 0xEB00, 0xFF, &data)
    };
    [
        from_unit(0, 0xEC00, 0xFF, &[32, 14, 0, 2, 0xFF, p[0], p[1], p[2]]),
        packet(1),
        packet(2),
    ]
}

/// The gearbox has no faults.
fn gearbox(pgn: u32) -> caruspex_link::BusFrame {
    from_unit(3, pgn, 0xFF, &[0, 0xFF, 0, 0, 0, 0, 0xFF, 0xFF])
}

fn scripted_session(
    script: fn(usize, u8) -> Vec<caruspex_link::BusFrame>,
) -> (J1939Session, ScriptedBus) {
    let mut session = J1939Session::new();
    session.set_waits(10, 10);
    let bus = ScriptedBus {
        calls: 0,
        tester: 0,
        script,
    };
    (session, bus)
}

fn spns(units: &[caruspex_protocols::j1939::UnitFaults], address: u8) -> Vec<u32> {
    let unit = units.iter().find(|u| u.address == address);
    let unit = unit.unwrap_or_else(|| panic!("nothing from {address:02X}"));
    unit.dtcs.iter().map(|d| d.spn).collect()
}

/// A long list takes seconds on the bus. The gearbox without faults must not
/// speak for an engine whose list is still on its way.
#[test]
fn a_long_list_of_active_faults_is_heard_to_its_end() {
    // Cut at every place, also with the announcement before the listening.
    for cut in 0..3 {
        let script: fn(usize, u8) -> Vec<caruspex_link::BusFrame> = match cut {
            0 => |call, _| match call {
                0 => [&[gearbox(DM1)][..], &long_list(DM1)[..1]].concat(),
                1 => long_list(DM1)[1..].to_vec(),
                _ => Vec::new(),
            },
            1 => |call, _| match call {
                0 => [&[gearbox(DM1)][..], &long_list(DM1)[..2]].concat(),
                1 => long_list(DM1)[2..].to_vec(),
                _ => Vec::new(),
            },
            _ => |call, _| match call {
                0 => [&long_list(DM1)[2..], &[gearbox(DM1)][..]].concat(),
                1 => long_list(DM1).to_vec(),
                _ => Vec::new(),
            },
        };
        let (mut session, mut bus) = scripted_session(script);
        let active = session.active_faults(&mut bus).expect("read");
        assert_eq!(spns(&active, 0), [110, 100, 190], "cut {cut}");
        assert!(spns(&active, 3).is_empty());
    }
}

#[test]
fn a_long_list_of_previous_faults_is_heard_to_its_end() {
    let (mut session, mut bus) = scripted_session(|call, _| match call {
        // The address claim comes first.
        1 => [&[gearbox(DM2)][..], &long_list(DM2)[..2]].concat(),
        2 => long_list(DM2)[2..].to_vec(),
        _ => Vec::new(),
    });
    let previous = session.previous_faults(&mut bus).expect("read");
    assert_eq!(spns(&previous, 0), [110, 100, 190]);
}

#[test]
fn a_list_that_never_ends_is_no_empty_one() {
    let (mut session, mut bus) = scripted_session(|call, _| match call {
        0 => [&[gearbox(DM1)][..], &long_list(DM1)[..2]].concat(),
        _ => Vec::new(),
    });
    let error = session.active_faults(&mut bus).expect_err("cut");
    assert!(error.contains("(00)"), "{error}");
    let (mut session, mut bus) = scripted_session(|call, _| match call {
        1 => [&[gearbox(DM2)][..], &long_list(DM2)[..2]].concat(),
        _ => Vec::new(),
    });
    assert!(session.previous_faults(&mut bus).is_err());
    assert!(bus.calls < 20, "{}", bus.calls);
}

/// The engine sends its answer in packets to the tester alone, and the
/// gearbox answers in between.
#[test]
fn an_answer_during_the_transfer_of_another_unit_is_kept() {
    let (mut session, mut bus) = scripted_session(|call, tester| {
        let p = DM2.to_le_bytes();
        match call {
            1 => vec![from_unit(
                0,
                0xEC00,
                tester,
                &[16, 14, 0, 2, 0xFF, p[0], p[1], p[2]],
            )],
            2 => {
                let mut frames = vec![from_unit(
                    3,
                    DM2,
                    0xFF,
                    &[4, 0xFF, 177, 0, 0, 1, 0xFF, 0xFF],
                )];
                for n in 1..=2usize {
                    let mut data = vec![n as u8];
                    data.extend_from_slice(&LONG_LIST[(n - 1) * 7..n * 7]);
                    frames.push(from_unit(0, 0xEB00, tester, &data));
                }
                frames
            }
            _ => Vec::new(),
        }
    });
    let previous = session.previous_faults(&mut bus).expect("read");
    assert_eq!(spns(&previous, 0), [110, 100, 190]);
    assert_eq!(spns(&previous, 3), [177]);
}
