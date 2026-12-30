//! BMW ENET (HSFZ): frames, the identification answer, the session with
//! acknowledgement, alive check and response pending, and the ELM327 front
//! end end to end with an ELM327 dialogue on top of a scripted car.
//! Frame layout after EdiabasLib (EdInterfaceEnet); the byte examples are
//! worked out by hand from it and from ISO 14229 / SAE J1979.

mod common;

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use caruspex_link::{Elm327, HeaderFormat, Transport, split_messages};
use caruspex_net::enet::{
    DiagAnswer, DiagLink, DoipSession, EnetElm, Flavor, HsfzSession, NetStream, doip, hsfz,
};
use caruspex_protocols::extended_request;
use common::MiniElm;

const VIN: &str = "WBA4J1C50KBM12345";

fn vin_answer(prefix: &[u8]) -> Vec<u8> {
    let mut out = prefix.to_vec();
    out.extend_from_slice(VIN.as_bytes());
    out
}

type Respond = Box<dyn FnMut(&hsfz::Frame) -> Vec<hsfz::Frame> + Send>;

#[derive(Default)]
struct CarSide {
    respond: Option<Respond>,
    sent: Vec<hsfz::Frame>,
    dead: bool,
    parser: hsfz::Parser,
    inbound: VecDeque<u8>,
}

/// The car's side of the TCP connection: every diagnostic frame the session
/// sends is handed to respond, whose frames are queued for receive.
#[derive(Clone, Default)]
struct FakeCarStream(Arc<Mutex<CarSide>>);

impl NetStream for FakeCarStream {
    fn send(&mut self, data: &[u8]) -> bool {
        let mut guard = self.0.lock().unwrap();
        let CarSide {
            respond,
            sent,
            dead,
            parser,
            inbound,
        } = &mut *guard;
        if *dead {
            return false;
        }
        parser.feed(data);
        for f in parser.by_ref() {
            sent.push(f.clone());
            if let Some(respond) = respond.as_mut() {
                for out in respond(&f) {
                    inbound.extend(hsfz::encode(out.control, &out.payload));
                }
            }
        }
        true
    }

    fn receive(&mut self, buffer: &mut [u8], _timeout_ms: u64) -> Option<usize> {
        let mut side = self.0.lock().unwrap();
        if side.inbound.is_empty() {
            return if side.dead { None } else { Some(0) };
        }
        // Hand out small pieces, as TCP may.
        let n = buffer.len().min(5).min(side.inbound.len());
        for slot in buffer.iter_mut().take(n) {
            *slot = side.inbound.pop_front().unwrap();
        }
        Some(n)
    }
}

fn ack(request: &hsfz::Frame) -> hsfz::Frame {
    hsfz::Frame {
        control: hsfz::ACK,
        payload: request.payload.clone(),
    }
}

fn answer(source: u8, uds: &[u8]) -> hsfz::Frame {
    let mut payload = vec![source, hsfz::TESTER];
    payload.extend_from_slice(uds);
    hsfz::Frame {
        control: hsfz::DIAGNOSTIC,
        payload,
    }
}

fn frame(control: u8, payload: &[u8]) -> hsfz::Frame {
    hsfz::Frame {
        control,
        payload: payload.to_vec(),
    }
}

/// Every request the scripted car was asked: unit and bytes.
type Asked = Arc<Mutex<Vec<(u16, Vec<u8>)>>>;

/// A scripted BMW behind DiagLink: answers by unit and request bytes.
struct FakeBmw {
    replies: HashMap<(u16, Vec<u8>), Vec<u8>>,
    asked: Asked,
}

impl DiagLink for FakeBmw {
    fn request(
        &mut self,
        target: u16,
        data: &[u8],
        _timeout_ms: u64,
    ) -> Result<Vec<DiagAnswer>, String> {
        self.asked.lock().unwrap().push((target, data.to_vec()));
        match self.replies.get(&(target, data.to_vec())) {
            Some(reply) => Ok(vec![DiagAnswer {
                source: target,
                data: reply.clone(),
            }]),
            None => Err("no answer".into()),
        }
    }
}

fn scripted_bmw() -> FakeBmw {
    let dme = u16::from(hsfz::ENGINE);
    let mut replies = HashMap::new();
    replies.insert(
        (dme, vec![0x01, 0x00]),
        vec![0x41, 0x00, 0xBE, 0x3F, 0xA8, 0x13],
    );
    replies.insert((dme, vec![0x01, 0x42]), vec![0x41, 0x42, 0x31, 0x9C]); // 12.7 V
    replies.insert((dme, vec![0x03]), vec![0x43, 0x01, 0x01, 0x71]); // P0171
    replies.insert((dme, vec![0x09, 0x02]), vin_answer(&[0x49, 0x02, 0x01])); // 20 bytes
    replies.insert((dme, vec![0x3E, 0x00]), vec![0x7E, 0x00]);
    replies.insert(
        (dme, vec![0x22, 0xF1, 0x90]),
        vin_answer(&[0x62, 0xF1, 0x90]),
    );
    replies.insert(
        (dme, vec![0x19, 0x02, 0xFF]),
        vec![0x59, 0x02, 0xFF, 0x48, 0x0A, 0x10, 0x2F],
    );
    replies.insert((0x29, vec![0x3E, 0x00]), vec![0x7E, 0x00]);
    replies.insert((0x29, vec![0x19, 0x02, 0xFF]), vec![0x59, 0x02, 0xFF]);
    FakeBmw {
        replies,
        asked: Arc::default(),
    }
}

#[test]
fn hsfz_frames_encode_cut_from_a_stream_refuse_nonsense() {
    let encoded = hsfz::encode(hsfz::DIAGNOSTIC, &[0xF4, 0x12, 0x22, 0xF1, 0x90]);
    assert_eq!(
        encoded,
        [
            0x00, 0x00, 0x00, 0x05, 0x00, 0x01, 0xF4, 0x12, 0x22, 0xF1, 0x90
        ]
    );
    assert_eq!(hsfz::encode(hsfz::IDENT, &[]), [0, 0, 0, 0, 0, 0x11]);

    let mut parser = hsfz::Parser::new();
    parser.feed(&encoded[..4]);
    assert!(parser.next().is_none());
    parser.feed(&encoded[4..]);
    parser.feed(&hsfz::encode(hsfz::ALIVE_CHECK, &[]));
    let f = parser.next().unwrap();
    assert_eq!(f.control, hsfz::DIAGNOSTIC);
    assert_eq!(f.payload, [0xF4, 0x12, 0x22, 0xF1, 0x90]);
    let f = parser.next().unwrap();
    assert_eq!(f.control, hsfz::ALIVE_CHECK);
    assert!(f.payload.is_empty());
    assert!(parser.next().is_none());

    let mut bad = hsfz::Parser::new();
    bad.feed(&[0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x01]);
    assert!(bad.next().is_none());
    assert!(bad.broken());
}

#[test]
fn hsfz_vehicle_identification_answer() {
    let mut d = hsfz::encode(hsfz::IDENT, &[]);
    let text = format!("DIAGADR10BMWMAC001A37AABBCCBMWVIN{VIN}");
    d.extend_from_slice(text.as_bytes());
    d[3] = text.len() as u8;
    let ident = hsfz::parse_ident(&d).unwrap();
    assert_eq!(ident.diag_address, Some(0x10));
    assert_eq!(ident.mac, "001A37AABBCC");
    assert_eq!(ident.vin, VIN);

    // Short answers without the VIN still count, other datagrams do not.
    let ident = hsfz::parse_ident(&d[..44]).unwrap();
    assert!(ident.vin.is_empty());
    assert!(hsfz::parse_ident(&[b'x'; 60]).is_none());
}

#[test]
fn hsfz_session_acknowledgement_alive_check_pending_and_refusals() {
    let car = FakeCarStream::default();
    let pending_rounds = Arc::new(AtomicUsize::new(0));
    let nacks = Arc::new(AtomicUsize::new(0));
    {
        let pending_rounds = pending_rounds.clone();
        let nacks = nacks.clone();
        car.0.lock().unwrap().respond = Some(Box::new(move |input: &hsfz::Frame| {
            if input.control != hsfz::DIAGNOSTIC {
                return Vec::new();
            }
            let uds = &input.payload[2..];
            let target = input.payload[1];
            if uds == [0x3E, 0x00] {
                // Alive check before the answer, and a frame for another tester.
                return vec![
                    ack(input),
                    frame(hsfz::ALIVE_CHECK, &[]),
                    frame(hsfz::DIAGNOSTIC, &[0x12, 0xF1, 0x7E, 0x00]),
                    answer(target, &[0x7E, 0x00]),
                ];
            }
            if uds == [0x22, 0xF1, 0x87] {
                pending_rounds.fetch_add(1, Ordering::SeqCst);
                return vec![
                    ack(input),
                    answer(target, &[0x7F, 0x22, 0x78]),
                    answer(target, &[0x7F, 0x22, 0x78]),
                    answer(target, &[0x62, 0xF1, 0x87, 0x41]),
                ];
            }
            if uds == [0x22, 0xF1, 0x97] {
                if nacks.fetch_add(1, Ordering::SeqCst) == 0 {
                    return vec![frame(hsfz::NACK, &[])];
                }
                return vec![ack(input), answer(target, &[0x62, 0xF1, 0x97, 0x42])];
            }
            if uds == [0x01, 0x00] && target == hsfz::FUNCTIONAL {
                return vec![
                    ack(input),
                    answer(0x12, &[0x41, 0x00, 0xBE]),
                    answer(0x18, &[0x41, 0x00, 0x80]),
                ];
            }
            if target == 0x55 {
                return vec![frame(0x41, &[])]; // gateway: unknown target
            }
            vec![ack(input)] // acknowledged, never answered
        }));
    }
    let mut session = HsfzSession::new(Box::new(car.clone()));

    let answers = session.request(0x12, &[0x3E, 0x00], 500).unwrap();
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].source, 0x12);
    assert_eq!(answers[0].data, [0x7E, 0x00]);
    {
        let side = car.0.lock().unwrap();
        // The alive check was answered: control 13, payload 00 F4.
        assert!(
            side.sent
                .iter()
                .any(|f| f.control == hsfz::ALIVE_REPLY && f.payload == [0x00, 0xF4])
        );
        // The request itself: tester F4, target 12.
        assert_eq!(side.sent[0].payload, [0xF4, 0x12, 0x3E, 0x00]);
    }

    let answers = session.request(0x12, &[0x22, 0xF1, 0x87], 500).unwrap();
    assert_eq!(answers[0].data, [0x62, 0xF1, 0x87, 0x41]);
    assert_eq!(pending_rounds.load(Ordering::SeqCst), 1);

    let answers = session.request(0x29, &[0x22, 0xF1, 0x97], 500).unwrap();
    assert_eq!(answers[0].source, 0x29);
    assert_eq!(nacks.load(Ordering::SeqCst), 2);

    let answers = session
        .request(u16::from(hsfz::FUNCTIONAL), &[0x01, 0x00], 500)
        .unwrap();
    assert_eq!(answers.len(), 2);

    let error = session.request(0x40, &[0x22, 0xF1, 0x90], 100).unwrap_err();
    assert!(!error.is_empty());

    let error = session
        .request(0x55, &[0x22, 0xF1, 0x90], 5000)
        .unwrap_err();
    assert!(error.contains("0x41"), "{error}");

    // The gateway asks while nobody reads anything: the look at the idle
    // connection answers, and a late answer does not pile up.
    {
        let mut side = car.0.lock().unwrap();
        side.sent.clear();
        let late = answer(0x12, &[0x62, 0xF1, 0x87, 0x41]);
        side.inbound
            .extend(hsfz::encode(late.control, &late.payload));
        side.inbound.extend(hsfz::encode(hsfz::ALIVE_CHECK, &[]));
    }
    assert!(!session.lost());
    {
        let side = car.0.lock().unwrap();
        assert_eq!(side.sent, [frame(hsfz::ALIVE_REPLY, &[0x00, 0xF4])]);
    }

    car.0.lock().unwrap().dead = true;
    assert!(session.request(0x12, &[0x3E, 0x00], 100).is_err());
    assert!(session.request(0x12, &[0x3E, 0x00], 100).is_err());
    assert!(session.closed());
}

/// The C++ test runs Elm327, Obd2 and Uds on top; here the same dialogue
/// goes through the stand-in in tests/common.
#[test]
fn enet_front_end_elm_dialogue_obd_and_bmw_units_over_a_scripted_car() {
    for headers in [false, true] {
        let link = scripted_bmw();
        let asked = link.asked.clone();
        let mut elm = MiniElm::new(EnetElm::new(Box::new(link), "ENET test", Flavor::Bmw));
        assert_eq!(
            elm.connect("6").unwrap(),
            "ISO 15765-4 (CAN 11/500)",
            "headers {headers}"
        );
        if headers {
            assert!(elm.set_headers(true));
        }

        let faults = elm.read_faults();
        assert_eq!(faults.len(), 1, "headers {headers}");
        assert_eq!(faults[0].1, "P0171");
        assert_eq!(elm.read_vin(), VIN, "headers {headers}");

        // BMW units through the raw frames of the front end (6F1, 6xx).
        let mut present = 0;
        for unit in [0x12u8, 0x18, 0x29, 0x40, 0x60] {
            assert!(elm.address_extended(0x6F1, 0x600 | u32::from(unit)));
            if elm.extended_request(unit, 0xF1, &[0x3E, 0x00], 600) != Some(vec![0x7E, 0x00]) {
                elm.restore_default();
                continue;
            }
            present += 1;
            let dtcs = elm
                .extended_request(unit, 0xF1, &[0x19, 0x02, 0xFF], 1500)
                .unwrap();
            assert_eq!(&dtcs[..3], [0x59, 0x02, 0xFF]);
            let codes: Vec<String> = dtcs[3..]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2]))
                .collect();
            if unit == 0x12 {
                let vin = elm
                    .extended_request(unit, 0xF1, &[0x22, 0xF1, 0x90], 1500)
                    .unwrap();
                assert_eq!(&vin[3..], VIN.as_bytes(), "headers {headers}");
                assert_eq!(codes, ["480A10"]);
            }
            if unit == 0x29 {
                assert!(codes.is_empty());
            }
            elm.restore_default();
        }
        assert_eq!(present, 2, "headers {headers}");

        // Normal OBD works again after the scan.
        assert_eq!(elm.read_vin(), VIN);
        // The engine unit stands in for the adapter's voltage pin.
        assert_eq!(
            elm.send("ATRV", 2000).first().map(String::as_str),
            Some("12.7V")
        );
        assert!(!asked.lock().unwrap().is_empty());
    }
}

/// The lines of one answer of the front end.
fn lines_of(elm: &mut EnetElm, command: &str) -> Vec<String> {
    elm.write(format!("{command}\r").as_bytes());
    String::from_utf8(elm.read(100))
        .unwrap()
        .split(['\r', '>'])
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

#[test]
fn enet_front_end_shows_long_answers_whole() {
    // A line number that starts over after 9 instead of F looks like a lost
    // line from the eleventh line on (70 bytes); more than 4095 bytes do not
    // fit in the three digits and twelve bits of the usual length.
    for length in [69, 70, 180, 4095, 4096, 5000] {
        let mut payload = vec![0x62, 0xF1, 0x90];
        payload.extend((3..length).map(|i| (i / 7 + i % 7) as u8));
        let dme = u16::from(hsfz::ENGINE);
        let link = || {
            let mut link = scripted_bmw();
            link.replies
                .insert((dme, vec![0x22, 0xF1, 0x90]), payload.clone());
            Box::new(EnetElm::new(Box::new(link), "ENET test", Flavor::Bmw))
        };
        let mut elm = link();
        lines_of(&mut elm, "ATE0");
        lines_of(&mut elm, "ATSH7E0");
        for (headers, format) in [("ATH0", HeaderFormat::None), ("ATH1", HeaderFormat::Can11)] {
            lines_of(&mut elm, headers);
            let messages = split_messages(&lines_of(&mut elm, "22F190"), format);
            assert_eq!(messages.len(), 1, "{length} {headers}");
            assert!(messages[0].complete, "{length} {headers}");
            assert!(messages[0].bytes == payload, "{length} {headers}");
        }

        // The same over the raw frames of the BMW units (6F1).
        let mut elm = Elm327::new();
        elm.connect(link(), "6").expect("connects");
        for command in ["ATSH6F1", "ATCRA612", "ATCAF0"] {
            assert_eq!(elm.send(command, 500).lines, ["OK"], "{command}");
        }
        let reply = extended_request(&mut elm, hsfz::ENGINE, 0xF1, &[0x22, 0xF1, 0x90], 1000);
        assert_eq!(reply.error, "", "{length}");
        assert!(reply.payload == payload, "{length}");
    }
}

#[test]
fn enet_front_end_answers_like_an_elm327() {
    let mut elm = EnetElm::new(Box::new(scripted_bmw()), "ENET test", Flavor::Bmw);
    assert_eq!(elm.name(), "ENET test");
    elm.write(b"ATZ\r");
    assert_eq!(elm.read(100), b"ATZ\rELM327 v2.1\r\r>");
    elm.write(b"ATE0\r");
    assert_eq!(elm.read(100), b"ATE0\rOK\r\r>");
    elm.write(b"0100\r");
    assert_eq!(elm.read(100), b"41 00 BE 3F A8 13\r\r>");
    elm.write(b"0902\r");
    assert_eq!(
        String::from_utf8(elm.read(100)).unwrap(),
        "014\r0: 49 02 01 57 42 41\r1: 34 4A 31 43 35 30 4B\r2: 42 4D 31 32 33 34 35\r\r>"
    );
    elm.write(b"ATSHFFFF\r");
    assert_eq!(elm.read(100), b"?\r\r>");
    elm.write(b"0100\r");
    elm.flush_input();
    assert!(elm.read(100).is_empty());
}

// ---------------------------------------------------------------------------
// DoIP (ISO 13400-2)

type DoipRespond = Box<dyn FnMut(u16, &[u8]) -> Vec<doip::Message> + Send>;

struct VehicleSide {
    routing_code: u8,
    sent: Vec<doip::Message>,
    respond: Option<DoipRespond>,
    parser: doip::Parser,
    inbound: VecDeque<u8>,
}

#[derive(Clone)]
struct FakeDoipVehicle(Arc<Mutex<VehicleSide>>);

impl FakeDoipVehicle {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(VehicleSide {
            routing_code: 0x10,
            sent: Vec::new(),
            respond: None,
            parser: doip::Parser::new(),
            inbound: VecDeque::new(),
        })))
    }
}

fn message(payload_type: u16, payload: &[u8]) -> doip::Message {
    doip::Message {
        payload_type,
        payload: payload.to_vec(),
    }
}

impl NetStream for FakeDoipVehicle {
    fn send(&mut self, data: &[u8]) -> bool {
        let mut guard = self.0.lock().unwrap();
        let VehicleSide {
            routing_code,
            sent,
            respond,
            parser,
            inbound,
        } = &mut *guard;
        parser.feed(data);
        for m in parser.by_ref() {
            sent.push(m.clone());
            let mut out = Vec::new();
            let p = &m.payload;
            if m.payload_type == doip::ROUTING_ACTIVATION_REQUEST {
                out.push(message(
                    doip::ROUTING_ACTIVATION_RESPONSE,
                    &[p[0], p[1], 0x10, 0x10, *routing_code, 0, 0, 0, 0],
                ));
                out.push(message(doip::ALIVE_CHECK_REQUEST, &[]));
            } else if m.payload_type == doip::DIAGNOSTIC_MESSAGE
                && let Some(respond) = respond.as_mut()
            {
                let target = u16::from_be_bytes([p[2], p[3]]);
                out.push(message(
                    doip::DIAGNOSTIC_ACK,
                    &[p[2], p[3], p[0], p[1], 0x00],
                ));
                out.extend(respond(target, &p[4..]));
            }
            for o in out {
                inbound.extend(doip::encode(o.payload_type, &o.payload));
            }
        }
        true
    }

    fn receive(&mut self, buffer: &mut [u8], _timeout_ms: u64) -> Option<usize> {
        let mut side = self.0.lock().unwrap();
        let n = buffer.len().min(7).min(side.inbound.len());
        for slot in buffer.iter_mut().take(n) {
            *slot = side.inbound.pop_front().unwrap();
        }
        Some(n)
    }
}

fn diag(source: u16, uds: &[u8]) -> doip::Message {
    let mut p = source.to_be_bytes().to_vec();
    p.extend_from_slice(&doip::TESTER.to_be_bytes());
    p.extend_from_slice(uds);
    message(doip::DIAGNOSTIC_MESSAGE, &p)
}

/// A newer car behind DoIP: engine 0x1001, gearbox 0x1002; the engine only
/// speaks OBD on UDS when classic is false.
struct FakeDoipCar {
    classic: bool,
}

impl DiagLink for FakeDoipCar {
    fn request(
        &mut self,
        target: u16,
        data: &[u8],
        _timeout_ms: u64,
    ) -> Result<Vec<DiagAnswer>, String> {
        let mut answers = Vec::new();
        let functional = target == doip::OBD_FUNCTIONAL;
        let mut answer = |source: u16, d: Vec<u8>| {
            if functional || target == source {
                answers.push(DiagAnswer { source, data: d });
            }
        };
        if self.classic {
            if data == [0x01, 0x00] {
                answer(0x1001, vec![0x41, 0x00, 0xBE, 0x3F, 0xA8, 0x13]);
                answer(0x1002, vec![0x41, 0x00, 0x80, 0x00, 0x00, 0x01]);
            }
            if data == [0x03] {
                answer(0x1001, vec![0x43, 0x01, 0x04, 0x20]);
            }
            if data == [0x09, 0x02] {
                answer(0x1001, vin_answer(&[0x49, 0x02, 0x01]));
            }
            if data == [0x01, 0x42] {
                answer(0x1001, vec![0x41, 0x42, 0x31, 0x9C]);
            }
        } else {
            if data[0] == 0x01 {
                answer(0x1001, vec![0x7F, 0x01, 0x11]);
            }
            if data == [0x22, 0xF4, 0x00] {
                answer(0x1001, vec![0x62, 0xF4, 0x00, 0xBE, 0x3F, 0xA8, 0x13]);
            }
            if data == [0x22, 0xF8, 0x02] {
                answer(0x1001, vin_answer(&[0x62, 0xF8, 0x02]));
            }
        }
        if answers.is_empty() {
            Err("no answer".into())
        } else {
            Ok(answers)
        }
    }
}

#[test]
fn doip_frames_and_the_vehicle_announcement() {
    let f = doip::encode(
        doip::DIAGNOSTIC_MESSAGE,
        &[0x0E, 0x80, 0x10, 0x01, 0x3E, 0x00],
    );
    assert_eq!(
        f,
        [
            0x02, 0xFD, 0x80, 0x01, 0, 0, 0, 6, 0x0E, 0x80, 0x10, 0x01, 0x3E, 0x00
        ]
    );
    assert_eq!(
        doip::encode_with_version(doip::VEHICLE_IDENT_REQUEST, &[], 0xFF),
        [0xFF, 0x00, 0x00, 0x01, 0, 0, 0, 0]
    );

    let mut parser = doip::Parser::new();
    parser.feed(&f[..5]);
    assert!(parser.next().is_none());
    parser.feed(&f[5..]);
    let m = parser.next().unwrap();
    assert_eq!(m.payload_type, doip::DIAGNOSTIC_MESSAGE);
    assert_eq!(m.payload.len(), 6);

    let mut bad = doip::Parser::new();
    bad.feed(&[0x02, 0x02, 0x80, 0x01, 0, 0, 0, 0]);
    assert!(bad.next().is_none());
    assert!(bad.broken());

    let mut announcement = VIN.as_bytes().to_vec();
    announcement.extend_from_slice(&[0x10, 0x10, 1, 2, 3, 4, 5, 6, 1, 2, 3, 4, 5, 6, 0x00]);
    let e = doip::parse_announcement(&announcement).unwrap();
    assert_eq!(e.vin, VIN);
    assert_eq!(e.logical_address, Some(0x1010));
    assert!(doip::parse_announcement(&[0; 10]).is_none());
}

#[test]
fn doip_session_routing_acknowledgement_alive_check_functional_and_refusals() {
    let car = FakeDoipVehicle::new();
    car.0.lock().unwrap().respond = Some(Box::new(|target, uds| {
        if target == 0x1001 && uds == [0x22, 0xF1, 0x90] {
            return vec![
                diag(0x1001, &[0x7F, 0x22, 0x78]),
                diag(0x1001, &vin_answer(&[0x62, 0xF1, 0x90])),
            ];
        }
        if target == doip::OBD_FUNCTIONAL && uds == [0x01, 0x00] {
            return vec![
                diag(0x1001, &[0x41, 0x00, 0xBE]),
                diag(0x1002, &[0x41, 0x00, 0x80]),
            ];
        }
        if target == 0x2000 {
            return vec![message(
                doip::DIAGNOSTIC_NACK,
                &[0x20, 0x00, 0x0E, 0x80, 0x03],
            )];
        }
        Vec::new()
    }));
    let mut session = DoipSession::new(Box::new(car.clone()));
    session.activate().unwrap();
    {
        let side = car.0.lock().unwrap();
        assert_eq!(side.sent[0].payload_type, doip::ROUTING_ACTIVATION_REQUEST);
        assert_eq!(side.sent[0].payload[0], 0x0E);
    }

    let answers = session.request(0x1001, &[0x22, 0xF1, 0x90], 500).unwrap();
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].data[0], 0x62);
    // The alive check after the routing answer was answered with our address.
    assert!(
        car.0
            .lock()
            .unwrap()
            .sent
            .iter()
            .any(|m| m.payload_type == doip::ALIVE_CHECK_RESPONSE && m.payload == [0x0E, 0x80])
    );

    let answers = session
        .request(doip::OBD_FUNCTIONAL, &[0x01, 0x00], 500)
        .unwrap();
    assert_eq!(answers.len(), 2);

    let error = session.request(0x2000, &[0x3E, 0x00], 500).unwrap_err();
    assert!(error.contains("0x03"), "{error}");
    assert!(session.request(0x3000, &[0x3E, 0x00], 100).is_err());

    // The alive check of an idle connection is answered by the look at it.
    {
        let mut side = car.0.lock().unwrap();
        side.sent.clear();
        side.inbound
            .extend(doip::encode(doip::ALIVE_CHECK_REQUEST, &[]));
    }
    assert!(!session.lost());
    assert_eq!(
        car.0.lock().unwrap().sent,
        [message(doip::ALIVE_CHECK_RESPONSE, &[0x0E, 0x80])]
    );

    // Routing denied (0x06: unsupported activation type).
    let denying = FakeDoipVehicle::new();
    denying.0.lock().unwrap().routing_code = 0x06;
    let mut refused = DoipSession::new(Box::new(denying));
    let error = refused.activate().unwrap_err();
    assert!(error.contains("0x06"), "{error}");
}

#[test]
fn doip_front_end_obd_through_the_functional_address_also_on_uds() {
    for classic in [true, false] {
        let car = FakeDoipCar { classic };
        let mut elm = MiniElm::new(EnetElm::new(Box::new(car), "DoIP test", Flavor::Doip));
        elm.connect("6").unwrap();
        assert_eq!(elm.obd_on_uds, !classic);
        assert!(elm.set_headers(true));
        assert_eq!(elm.read_vin(), VIN, "classic {classic}");
        if classic {
            let faults = elm.read_faults();
            assert_eq!(faults.len(), 1);
            assert_eq!(faults[0].1, "P0420");
            assert_eq!(faults[0].0, "7E8");
            assert_eq!(
                elm.send("ATRV", 2000).first().map(String::as_str),
                Some("12.7V")
            );
        }
    }
}

/// A Polestar behind DoIP: OBD comes from the engine unit 0x1001, twelve
/// other units each answer for themselves, with their address in the answer.
struct UnitsBehindDoip(Arc<Mutex<Vec<u16>>>);

impl DiagLink for UnitsBehindDoip {
    fn request(
        &mut self,
        target: u16,
        data: &[u8],
        _timeout_ms: u64,
    ) -> Result<Vec<DiagAnswer>, String> {
        self.0.lock().unwrap().push(target);
        let [high, low] = target.to_be_bytes();
        let (source, data) = match (target, data) {
            (doip::OBD_FUNCTIONAL, [0x01, 0x00]) => {
                (0x1001, vec![0x41, 0x00, 0xBE, 0x3F, 0xA8, 0x13])
            }
            (0x1630..=0x163B, [0x22, 0x48, 0x01]) => (target, vec![0x62, 0x48, 0x01, high, low]),
            // 263 bytes, more than 16 lines of an adapter.
            (0x1635, [0x22, 0xF0, 0x01]) => {
                let mut cells = vec![0x62, 0xF0, 0x01];
                cells.extend((0..260).map(|i| (i % 251) as u8));
                (target, cells)
            }
            _ => return Err("no answer".into()),
        };
        Ok(vec![DiagAnswer { source, data }])
    }
}

#[test]
fn a_29_bit_id_names_its_unit_behind_doip() {
    use caruspex_data::ecu_addresses::EcuDefinition;
    use caruspex_link::Elm327;
    use caruspex_protocols::Uds;

    let asked = Arc::new(Mutex::new(Vec::new()));
    let car = UnitsBehindDoip(asked.clone());
    let mut elm = Elm327::new();
    elm.connect(
        Box::new(EnetElm::new(Box::new(car), "DoIP test", Flavor::Doip)),
        "6",
    )
    .unwrap();
    let unit = |address: u32| EcuDefinition {
        request: 7 << 26 | 0x0E80 << 13 | address,
        response: 7 << 26 | address << 13 | 0x0E80,
        extended29: true,
        extended_address: -1,
        ..Default::default()
    };
    assert_eq!(unit(0x1635).request, 0x1DD0_1635);
    assert_eq!(unit(0x1635).response, 0x1EC6_AE80);

    for headers in [false, true] {
        assert!(elm.set_headers(headers));
        let mut uds = Uds::with_both_widths(&mut elm);
        // More units than there are places for OBD answers.
        for address in 0x1630..=0x163B {
            uds.select(&unit(address)).unwrap();
            let answer = &uds.request(&[0x22, 0x48, 0x01], 2000).unwrap()[2..];
            assert_eq!(answer, (address as u16).to_be_bytes(), "{address:X}");
        }
        uds.select(&unit(0x1635)).unwrap();
        let cells = &uds.request(&[0x22, 0xF0, 0x01], 2000).unwrap()[2..];
        assert_eq!(cells.len(), 260);
        assert_eq!(cells[259], (259 % 251) as u8);
        // Another maker's id names no unit here.
        let count = asked.lock().unwrap().len();
        let foreign = EcuDefinition {
            request: 0x18DA_10F1,
            response: 0x18DA_F110,
            ..unit(0)
        };
        uds.select(&foreign).unwrap();
        assert!(uds.request(&[0x22, 0x48, 0x01], 2000).is_err());
        assert_eq!(asked.lock().unwrap().len(), count);
        drop(uds);
        // OBD works as before.
        assert!(elm.request("0100", 0x01, 2000).ok(), "headers {headers}");
        assert_eq!(
            asked.lock().unwrap().last(),
            Some(&doip::OBD_FUNCTIONAL),
            "headers {headers}"
        );
    }
}

#[test]
fn network_car_without_a_car_says_why() {
    // Nothing listens on this address (TEST-NET-1, RFC 5737): both tries fail.
    let error = caruspex_net::open_network_car("192.0.2.1x").err().unwrap();
    assert!(error.contains('\n'));
    assert!(error.contains("192.0.2.1x"));
}

// ---------------------------------------------------------------------------
// A car without OBD behind the gateway (issue 117)

/// A BMW i4 as issue 117 describes it: the gateway takes the requests, but
/// nothing answers OBD (no DME at 12), while other units answer UDS.
fn electric_bmw(unit: u8) -> FakeBmw {
    let mut replies = HashMap::new();
    replies.insert((u16::from(unit), vec![0x3E, 0x00]), vec![0x7E, 0x00]);
    replies.insert(
        (u16::from(unit), vec![0x19, 0x02, 0xFF]),
        vec![0x59, 0x02, 0xFF, 0x48, 0x0A, 0x10, 0x2F],
    );
    FakeBmw {
        replies,
        asked: Arc::default(),
    }
}

#[test]
fn a_car_without_obd_is_still_reached_over_enet() {
    use caruspex_data::ecu_addresses::ecu_definitions;
    use caruspex_link::Elm327;
    use caruspex_protocols::scan_ecus;

    let list = ecu_definitions("BMW");
    let unit = list[0].extended_address as u8;
    let link = electric_bmw(unit);
    let asked = link.asked.clone();
    let mut elm = Elm327::new();
    elm.connect(
        Box::new(EnetElm::new(Box::new(link), "ENET test", Flavor::Bmw)),
        "6",
    )
    .expect("connected without OBD");
    assert!(elm.without_obd());
    assert!(elm.is_can());
    assert!(
        elm.protocol_text().ends_with(" OBD"),
        "{}",
        elm.protocol_text()
    );
    // OBD was asked of the DME and nothing else.
    assert!(
        asked
            .lock()
            .unwrap()
            .iter()
            .all(|(target, _)| *target == u16::from(hsfz::ENGINE))
    );

    let found = scan_ecus(&mut elm, &list[..1], None, None);
    assert!(found[0].present, "{:?}", found[0].note);
    assert!(found[0].dtcs_read);
    assert_eq!(found[0].dtcs.len(), 1);
}

#[test]
fn a_car_that_answers_obd_over_enet_connects_as_before() {
    use caruspex_link::Elm327;

    let mut elm = Elm327::new();
    elm.connect(
        Box::new(EnetElm::new(
            Box::new(scripted_bmw()),
            "ENET test",
            Flavor::Bmw,
        )),
        "6",
    )
    .expect("connected");
    assert!(!elm.without_obd());
    assert_eq!(elm.protocol_text(), "ISO 15765-4 (CAN 11/500)");
}

#[test]
fn an_adapter_on_the_obd_socket_still_needs_an_obd_answer() {
    use caruspex_link::Elm327;

    // The same silent front end, but as a plain adapter: no contact.
    struct Plain(EnetElm);
    impl Transport for Plain {
        fn write(&mut self, data: &[u8]) -> bool {
            self.0.write(data)
        }
        fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
            self.0.read(timeout_ms)
        }
        fn flush_input(&mut self) {
            self.0.flush_input()
        }
        fn name(&self) -> String {
            self.0.name()
        }
    }
    let silent = EnetElm::new(Box::new(electric_bmw(0x40)), "ELM", Flavor::Bmw);
    let mut elm = Elm327::new();
    let error = elm
        .connect(Box::new(Plain(silent)), "6")
        .expect_err("no OBD");
    assert!(error.contains("OBD"), "{error}");
    assert!(!elm.connected() && !elm.without_obd());
}

// ---------------------------------------------------------------------------
// Survey over the functional address, waits, a reset connection (issue 117)

/// Every request: unit, bytes and the wait it was given.
type Timed = Arc<Mutex<Vec<(u16, Vec<u8>, u64)>>>;

/// An i4 as measured in issue 117: no OBD, the units answer UDS and a 22
/// F18C to the functional address DF, absent units stay silent.
struct SurveyBmw {
    units: Vec<u8>,
    asked: Timed,
}

impl DiagLink for SurveyBmw {
    fn request(
        &mut self,
        target: u16,
        data: &[u8],
        timeout_ms: u64,
    ) -> Result<Vec<DiagAnswer>, String> {
        self.asked
            .lock()
            .unwrap()
            .push((target, data.to_vec(), timeout_ms));
        let serial = |unit: u8| {
            let mut d = vec![0x62, 0xF1, 0x8C];
            d.extend_from_slice(format!("SERIAL{unit:02X}").as_bytes());
            DiagAnswer {
                source: u16::from(unit),
                data: d,
            }
        };
        if target == u16::from(hsfz::FUNCTIONAL) {
            return if data == [0x22, 0xF1, 0x8C] {
                Ok(self.units.iter().map(|&u| serial(u)).collect())
            } else {
                Err("no answer".into())
            };
        }
        let Some(&unit) = self.units.iter().find(|&&u| u16::from(u) == target) else {
            return Err("no answer".into());
        };
        Ok(vec![DiagAnswer {
            source: target,
            data: match data {
                [0x3E, 0x00] => vec![0x7E, 0x00],
                [0x22, 0xF1, 0x8C] => serial(unit).data,
                [0x19, 0x02, 0xFF] => vec![0x59, 0x02, 0xFF, 0x48, 0x0A, 0x10, 0x2F],
                [sid, ..] => vec![0x7F, *sid, 0x31],
                [] => return Err("empty".into()),
            },
        }])
    }
}

fn connected_i4(units: &[u8]) -> (caruspex_link::Elm327, Timed) {
    let link = SurveyBmw {
        units: units.to_vec(),
        asked: Arc::default(),
    };
    let asked = link.asked.clone();
    let mut elm = caruspex_link::Elm327::new();
    elm.connect(
        Box::new(EnetElm::new(Box::new(link), "ENET test", Flavor::Bmw)),
        "6",
    )
    .expect("connected without OBD");
    assert!(elm.without_obd() && elm.network_car());
    (elm, asked)
}

#[test]
fn the_functional_survey_finds_every_unit_that_answers() {
    // Some of the 28 addresses that answered on the i4.
    let units = [0x01u8, 0x07, 0x10, 0x21, 0x40, 0x60, 0x76];
    let (mut elm, asked) = connected_i4(&units);
    for headers in [false, true] {
        elm.set_headers(headers);
        assert_eq!(
            caruspex_protocols::bmw_survey(&mut elm),
            units,
            "headers {headers}"
        );
        assert_eq!(elm.headers_on(), headers, "headers put back");
    }
    // One request to DF each time, with the full wait for all the answers.
    let functional: Vec<u64> = asked
        .lock()
        .unwrap()
        .iter()
        .filter(|(t, _, _)| *t == u16::from(hsfz::FUNCTIONAL))
        .map(|(_, _, wait)| *wait)
        .collect();
    assert_eq!(functional, [1500, 1500]);
    // Afterwards a single unit is reached as before.
    let found = caruspex_protocols::scan_ecus(&mut elm, &bmw_units(&[0x21]), None, None);
    assert!(found[0].present && found[0].dtcs_read);
}

fn bmw_units(addresses: &[u8]) -> Vec<caruspex_data::ecu_addresses::EcuDefinition> {
    addresses
        .iter()
        .map(|&a| {
            caruspex_data::ecu_addresses::ecu_from_ids(0x6F1, 0x600 | u32::from(a), false, "unit")
        })
        .collect()
}

#[test]
fn a_missing_unit_costs_short_waits_and_present_ones_the_long_one_for_faults() {
    let (mut elm, asked) = connected_i4(&[0x07]);
    asked.lock().unwrap().clear();
    let found = caruspex_protocols::scan_ecus(&mut elm, &bmw_units(&[0x12, 0x07]), None, None);
    assert!(!found[0].present && found[1].present);
    let asked = asked.lock().unwrap();
    let to = |unit: u16| -> Vec<(Vec<u8>, u64)> {
        asked
            .iter()
            .filter(|(t, _, _)| *t == unit)
            .map(|(_, d, w)| (d.clone(), *w))
            .collect()
    };
    // The DME of a combustion BMW is not on the i4: 3E twice (once more
    // after the silence) and the identification once, 300 ms each.
    assert_eq!(
        to(0x12),
        [
            (vec![0x3E, 0x00], 300),
            (vec![0x3E, 0x00], 300),
            (vec![0x22, 0xF1, 0x87], 300),
        ]
    );
    // The SME: short for the identification, the full wait for the faults.
    let sme = to(0x07);
    assert!(sme.contains(&(vec![0x3E, 0x00], 300)));
    assert!(sme.contains(&(vec![0x22, 0xF1, 0x8C], 300)));
    assert!(sme.contains(&(vec![0x19, 0x02, 0xFF], 1500)));
}

/// Issue 117, on the i4: five units of the BMW list are not there and the
/// survey does not hear them. After the survey such a unit gets the
/// identification once (300 ms) instead of 3E twice and the identification
/// (900 ms); a unit the survey heard is read without the presence check.
#[test]
fn after_the_survey_a_missing_unit_costs_one_short_wait() {
    let (mut elm, asked) = connected_i4(&[0x07, 0x40]);
    let surveyed = caruspex_protocols::bmw_survey(&mut elm);
    assert_eq!(surveyed, [0x07, 0x40]);
    asked.lock().unwrap().clear();
    let found = caruspex_protocols::scan_ecus_after_survey(
        &mut elm,
        &bmw_units(&[0x12, 0x07, 0x18]),
        &surveyed,
        None,
        None,
    );
    assert!(!found[0].present && found[1].present && !found[2].present);
    assert!(found[1].dtcs_read);
    let asked = asked.lock().unwrap();
    let to = |unit: u16| -> Vec<(Vec<u8>, u64)> {
        asked
            .iter()
            .filter(|(t, _, _)| *t == unit)
            .map(|(_, d, w)| (d.clone(), *w))
            .collect()
    };
    for missing in [0x12, 0x18] {
        assert_eq!(
            to(missing),
            [(vec![0x22, 0xF1, 0x87], 300)],
            "{missing:02X}"
        );
    }
    let sme = to(0x07);
    assert!(
        !sme.iter().any(|(d, _)| d[0] == 0x3E),
        "no 3E for a heard unit"
    );
    assert!(sme.contains(&(vec![0x19, 0x02, 0xFF], 1500)));

    // Without a survey nothing changes.
    drop(asked);
    let found =
        caruspex_protocols::scan_ecus_after_survey(&mut elm, &bmw_units(&[0x12]), &[], None, None);
    assert!(!found[0].present);
}

#[test]
fn a_reset_connection_says_that_another_program_is_connected() {
    struct ResetStream;
    impl NetStream for ResetStream {
        fn send(&mut self, _data: &[u8]) -> bool {
            true
        }
        fn receive(&mut self, _buffer: &mut [u8], _timeout_ms: u64) -> Option<usize> {
            None
        }
        fn was_reset(&self) -> bool {
            true
        }
    }
    let mut session = HsfzSession::new(Box::new(ResetStream));
    assert!(
        session.lost_reason().is_none(),
        "nothing known before it is lost"
    );
    let error = session.request(0x07, &[0x3E, 0x00], 300).unwrap_err();
    assert!(error.contains("ENET"), "{error}");
    assert!(session.lost());
    assert_eq!(session.lost_reason().as_deref(), Some(error.as_str()));

    // A car that only closes the connection gets no such guess.
    let quiet = FakeCarStream::default();
    quiet.0.lock().unwrap().dead = true;
    let mut closed = HsfzSession::new(Box::new(quiet));
    assert!(closed.request(0x07, &[0x3E, 0x00], 300).is_err());
    assert!(closed.lost() && closed.lost_reason().is_none());
}

#[test]
fn the_probe_does_not_take_the_network_front_end_for_a_clone() {
    let (mut elm, _) = connected_i4(&[0x07]);
    let report = caruspex_link::probe_adapter(&mut elm);
    assert!(report.reachable);
    assert!(report.checks.is_empty(), "no command checks");
    let verdict =
        caruspex_i18n::with_language(caruspex_i18n::Language::English, || report.verdict.get());
    assert!(verdict.starts_with("No adapter"), "{}", verdict);
}

// ---------------------------------------------------------------------------
// Late answers

/// What the car sends back for one telegram: delay in ms and the bytes.
type Later = Box<dyn FnMut(&[u8]) -> Vec<(u64, Vec<u8>)> + Send>;

/// The car's side of the connection on a clock: every telegram the session
/// sends goes to respond whole, its answers come out at their time.
struct Clocked {
    respond: Later,
    queue: VecDeque<(Instant, Vec<u8>)>,
}

impl NetStream for Clocked {
    fn send(&mut self, data: &[u8]) -> bool {
        let now = Instant::now();
        for (delay, bytes) in (self.respond)(data) {
            self.queue
                .push_back((now + Duration::from_millis(delay), bytes));
        }
        self.queue.make_contiguous().sort_by_key(|(at, _)| *at);
        true
    }

    fn receive(&mut self, buffer: &mut [u8], timeout_ms: u64) -> Option<usize> {
        let limit = Instant::now() + Duration::from_millis(timeout_ms);
        match self.queue.front() {
            Some((at, _)) if *at <= limit => {
                std::thread::sleep(at.saturating_duration_since(Instant::now()));
                let (_, bytes) = self.queue.pop_front()?;
                buffer[..bytes.len()].copy_from_slice(&bytes);
                Some(bytes.len())
            }
            _ => {
                std::thread::sleep(limit.saturating_duration_since(Instant::now()));
                Some(0)
            }
        }
    }
}

/// A slow unit: 22 F18C takes 400 ms, 22 F190 150 ms; every answer ends
/// with the number of the request it belongs to.
fn slow_unit() -> impl FnMut(&[u8]) -> Option<(u64, Vec<u8>)> {
    let mut count = 0u8;
    move |uds: &[u8]| {
        count += 1;
        let delay = match uds {
            [0x22, 0xF1, 0x8C] => 400,
            [0x22, 0xF1, 0x90] => 150,
            _ => return None,
        };
        Some((delay, vec![0x62, uds[1], uds[2], count]))
    }
}

/// Runs the slow unit's script: no answer may be taken for that of another
/// request, nor for that of the same request asked before.
fn late_answers_stay_with_their_request(session: &mut dyn DiagLink, unit: u16) {
    assert!(session.request(unit, &[0x22, 0xF1, 0x8C], 300).is_err());
    // The F18C answer comes in while this request waits for its own.
    let answers = session.request(unit, &[0x22, 0xF1, 0x90], 300).unwrap();
    assert_eq!(answers[0].data, [0x62, 0xF1, 0x90, 2]);

    // A late answer already waiting when the same request is asked again.
    assert!(session.request(unit, &[0x22, 0xF1, 0x8C], 300).is_err());
    std::thread::sleep(Duration::from_millis(200));
    let answers = session.request(unit, &[0x22, 0xF1, 0x8C], 1000).unwrap();
    assert_eq!(answers[0].data, [0x62, 0xF1, 0x8C, 4]);
}

#[test]
fn a_late_answer_is_not_taken_for_the_next_request() {
    let mut unit = slow_unit();
    let hsfz_car = Clocked {
        respond: Box::new(move |data: &[u8]| {
            if data.len() < 8 || data[5] != hsfz::DIAGNOSTIC {
                return Vec::new();
            }
            let p = &data[6..];
            let mut out = vec![(0, hsfz::encode(hsfz::ACK, p))];
            if let Some((delay, uds)) = unit(&p[2..]) {
                let mut answer = vec![p[1], p[0]];
                answer.extend_from_slice(&uds);
                out.push((delay, hsfz::encode(hsfz::DIAGNOSTIC, &answer)));
            }
            out
        }),
        queue: VecDeque::new(),
    };
    late_answers_stay_with_their_request(&mut HsfzSession::new(Box::new(hsfz_car)), 0x12);

    let mut unit = slow_unit();
    let doip_car = Clocked {
        respond: Box::new(move |data: &[u8]| {
            if data.len() < 12 || data[2..4] != doip::DIAGNOSTIC_MESSAGE.to_be_bytes() {
                return Vec::new();
            }
            let p = &data[8..];
            let mut out = Vec::new();
            if let Some((delay, uds)) = unit(&p[4..]) {
                let mut answer = vec![p[2], p[3], p[0], p[1]];
                answer.extend_from_slice(&uds);
                out.push((delay, doip::encode(doip::DIAGNOSTIC_MESSAGE, &answer)));
            }
            out
        }),
        queue: VecDeque::new(),
    };
    late_answers_stay_with_their_request(&mut DoipSession::new(Box::new(doip_car)), 0x1001);
}

/// The gearbox has no faults and says so at once. The engine first asks for
/// more time; its faults must not get lost.
#[test]
fn a_unit_that_needs_longer_is_waited_for_after_the_answer_of_another() {
    /// Hands out one message per look, the last one after a pause.
    struct Slow {
        messages: VecDeque<Vec<u8>>,
        pause: Duration,
    }
    impl NetStream for Slow {
        fn send(&mut self, _data: &[u8]) -> bool {
            true
        }
        fn receive(&mut self, buffer: &mut [u8], timeout_ms: u64) -> Option<usize> {
            if timeout_ms == 0 {
                return Some(0);
            }
            if self.messages.len() == 1 && !self.pause.is_zero() {
                let step = self.pause.min(Duration::from_millis(timeout_ms));
                std::thread::sleep(step);
                self.pause -= step;
                return Some(0);
            }
            let Some(message) = self.messages.pop_front() else {
                std::thread::sleep(Duration::from_millis(timeout_ms));
                return Some(0);
            };
            buffer[..message.len()].copy_from_slice(&message);
            Some(message.len())
        }
    }
    let faults = [0x43, 0x01, 0x04, 0x20];
    let hsfz_line = |source, uds: &[u8]| {
        let f = answer(source, uds);
        hsfz::encode(f.control, &f.payload)
    };
    let doip_line = |source, uds: &[u8]| {
        let m = diag(source, uds);
        doip::encode(m.payload_type, &m.payload)
    };
    let slow = |messages: [Vec<u8>; 3]| {
        Box::new(Slow {
            messages: messages.into(),
            pause: Duration::from_millis(400),
        })
    };
    let mut bmw = HsfzSession::new(slow([
        hsfz_line(0x12, &[0x7F, 0x03, 0x78]),
        hsfz_line(0x18, &[0x43, 0x00]),
        hsfz_line(0x12, &faults),
    ]));
    let mut other = DoipSession::new(slow([
        doip_line(0x1001, &[0x7F, 0x03, 0x78]),
        doip_line(0x1002, &[0x43, 0x00]),
        doip_line(0x1001, &faults),
    ]));
    for answers in [
        bmw.request(u16::from(hsfz::FUNCTIONAL), &[0x03], 500),
        other.request(doip::OBD_FUNCTIONAL, &[0x03], 500),
    ] {
        let answers = answers.expect("answers");
        assert_eq!(answers.len(), 2);
        assert_eq!(answers[1].data, faults);
    }
}
