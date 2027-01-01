//! Connecting and talking through scripted adapters: the Elm327 parts of
//! tests/test_protocol.cpp, test_settings.cpp, test_obd_on_uds.cpp,
//! test_can_signals.cpp and the timing cases of test_recording.cpp.

mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use caruspex_i18n::Language;
use caruspex_link::{AdaptiveTiming, Elm327, ElmStatus, StnBus, Transport};
use common::*;

type Log = Arc<Mutex<Vec<String>>>;

fn connect(transport: impl Transport + 'static, order: &str) -> Elm327 {
    let mut elm = Elm327::new();
    elm.connect(Box::new(transport), order).expect("connects");
    elm
}

// --- test_protocol.cpp ------------------------------------------------------

#[test]
fn oxygen_sensor_test_and_k_line_monitoring_answers_come_through() {
    // The Elm327 half of "Oxygen sensor test and K-line monitoring are
    // decoded"; the values themselves are Obd2's job.
    let mut elm = connect(FaultTransport::default(), "6");
    let o2 = elm.request("050101", 0x05, 6000);
    assert_eq!(o2.messages, [vec![0x01, 0x01, 0x8C]]);
    let monitor = elm.request("0601", 0x06, 6000);
    assert_eq!(
        monitor.messages,
        [vec![0x01, 0x01, 0x00, 0x96, 0x00, 0x50, 0x00, 0xC8]]
    );
}

#[test]
fn core_texts_follow_the_active_language() {
    // The Elm327 half of the C++ case: connecting works in both languages and
    // the driver's own texts switch with the language.
    {
        let _german = language(Language::German);
        let mut elm = connect(FaultTransport::default(), "6");
        let faults = elm.request("03", 0x03, 6000);
        assert_eq!(faults.messages, [vec![0x05, 0x07, 0x00, 0x00, 0x00, 0x00]]);
        elm.disconnect();
        assert_eq!(elm.protocol_text(), "unbekannt");
        assert_eq!(elm.send("ATI", 100).message, "Kein Adapter verbunden.");
    }
    let _english = language(Language::English);
    let mut elm = connect(FaultTransport::default(), "6");
    assert_eq!(
        elm.request("07", 0x07, 6000).messages,
        [vec![0x01, 0x21, 0, 0, 0, 0]]
    );
    let none = elm.request("0902", 0x09, 6000);
    assert!(none.message.contains("does not support"));
    elm.disconnect();
    assert_eq!(elm.protocol_text(), "unknown");
}

// --- test_settings.cpp --------------------------------------------------------

struct Fixture {
    elm: Elm327,
    silent: Arc<AtomicBool>,
    lines: Log,
}

impl Fixture {
    fn new() -> Self {
        let transport = SettingsTransport::default();
        let silent = transport.silent.clone();
        let mut elm = Elm327::new();
        let lines = capture_log(&mut elm);
        elm.connect(Box::new(transport), "6").expect("connects");
        Self { elm, silent, lines }
    }

    /// How many lines show the raw communication.
    fn raw_lines(&self) -> usize {
        self.lines
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.starts_with("  > "))
            .count()
    }
}

#[test]
fn the_raw_log_can_really_be_switched_off() {
    let mut f = Fixture::new();

    f.elm.set_verbose(true);
    f.lines.lock().unwrap().clear();
    f.elm.request("0105", 0x01, 6000);
    let with_log = f.raw_lines();
    assert!(with_log > 0);

    f.elm.set_verbose(false);
    f.lines.lock().unwrap().clear();
    f.elm.request("0105", 0x01, 6000);
    assert_eq!(f.raw_lines(), 0);

    // And on again, so the setting works in both directions.
    f.elm.set_verbose(true);
    f.lines.lock().unwrap().clear();
    f.elm.request("0105", 0x01, 6000);
    assert_eq!(f.raw_lines(), with_log);
}

#[test]
fn the_timeout_factor_stretches_the_waiting_time() {
    let mut f = Fixture::new();
    f.silent.store(true, Ordering::SeqCst); // from now on nothing comes back

    let mut measure = |scale: f64, timeout_ms: u64| {
        f.elm.set_timeout_scale(scale);
        let start = Instant::now();
        f.elm.send("0105", timeout_ms);
        start.elapsed().as_millis()
    };

    // A quarter of 800 ms is 200 ms, double is 1600 ms. The bounds are
    // deliberately wide so the test does not fail for no reason on a busy
    // machine.
    let quarter = measure(0.25, 800);
    let doubled = measure(2.0, 800);

    assert!(quarter < 600);
    assert!(doubled > 1200);
    assert!(doubled > quarter * 2);
}

#[test]
fn a_nonsensical_factor_is_caught() {
    let mut f = Fixture::new();
    f.silent.store(true, Ordering::SeqCst);

    // Zero or negative would push every timeout to zero and make every
    // request fail immediately. set_timeout_scale catches that.
    f.elm.set_timeout_scale(0.0);
    let start = Instant::now();
    let r = f.elm.send("0105", 300);
    assert!(start.elapsed().as_millis() >= 250);
    assert_eq!(r.status, ElmStatus::AdapterError);
}

// --- test_obd_on_uds.cpp ------------------------------------------------------

#[test]
fn obd_on_uds_detected_at_connect_classic_results_from_uds_answers() {
    // The C++ case reads through Obd2; here the same answers are checked one
    // level lower, in the classic form Obd2 receives.
    for headers in [false, true] {
        let car = scripted_uds_car();
        let sent = car.sent.clone();
        let mut elm = connect(car, "6");
        assert!(elm.obd_on_uds(), "headers {headers}");
        if headers {
            assert!(elm.set_headers(true));
        }
        let source = if headers { "7E8" } else { "" };

        let supported = elm.request("0100", 0x01, 6000);
        assert_eq!(supported.messages, [vec![0x00, 0xBE, 0x3F, 0xA8, 0x13]]);
        assert_eq!(supported.sources, [source]);

        let rpm = elm.request("010C", 0x01, 6000);
        assert_eq!(rpm.messages, [vec![0x0C, 0x0C, 0x80]]); // 0x0C80 / 4 = 800
        // After one "busy" answer.
        let coolant = elm.request("0105", 0x01, 6000);
        assert_eq!(coolant.messages, [vec![0x05, 0x7B]]); // 0x7B - 40 = 83
        assert_eq!(UdsOnlyCar::count(&sent, "22F405"), 2);

        // Service 09 gets its count byte back.
        let vin = elm.request("0902", 0x09, 6000);
        assert_eq!(vin.messages.len(), 1);
        assert_eq!(vin.messages[0][..2], [0x02, 0x01]);
        assert_eq!(
            String::from_utf8(vin.messages[0][2..].to_vec()).unwrap(),
            "WAUZZZ8V5LA012345"
        );

        // Confirmed: P0171 and P0420, count first as on CAN.
        let stored = elm.request("03", 0x03, 6000);
        assert_eq!(stored.messages, [vec![2, 0x01, 0x71, 0x04, 0x20]]);
        let pending = elm.request("07", 0x07, 6000);
        assert_eq!(pending.messages, [vec![0]]);
        let permanent = elm.request("0A", 0x0A, 6000);
        assert_eq!(permanent.messages, [vec![1, 0x03, 0x00]]); // P0300

        let cleared = elm.request("04", 0x04, 6000);
        assert!(cleared.ok());
        assert_eq!(UdsOnlyCar::count(&sent, "14FFFF33"), 1);
        // No classic service was sent after the connection was made.
        assert_eq!(UdsOnlyCar::count(&sent, "0300"), 0);
        assert_eq!(UdsOnlyCar::count(&sent, "03"), 0);
    }
}

#[test]
fn obd_on_uds_freeze_frames_and_test_results_say_no_data() {
    let mut elm = connect(scripted_uds_car(), "6");
    assert_eq!(elm.request("020C00", 0x02, 6000).status, ElmStatus::NoData);
    assert_eq!(elm.request("0600", 0x06, 6000).status, ElmStatus::NoData);
}

#[test]
fn a_classic_car_stays_classic() {
    // The UDS probe only runs when 0100 fails.
    let mut car = UdsOnlyCar::default();
    car.replies.insert("0100".into(), Vec::new());
    let sent = car.sent.clone();
    let mut elm = Elm327::new();
    // Refuses 0100, no UDS answer either.
    assert!(elm.connect(Box::new(car), "6").is_err());
    assert!(UdsOnlyCar::count(&sent, "22F400") >= 1);
    assert!(!elm.obd_on_uds());
}

// --- test_can_signals.cpp -----------------------------------------------------

#[test]
fn a_car_without_obd_answers_but_with_bus_traffic_is_connected_for_listening() {
    // The Elm327 half; the signals and the Tesla pack belong to other crates.
    let _english = language(Language::English);
    for headers in [false, true] {
        let mut elm = connect(tesla(), "6");
        assert!(elm.listen_only(), "headers {headers}");
        assert!(elm.protocol_text().contains("listen only"));
        if headers {
            assert!(elm.set_headers(true));
        }
        let frames = elm.capture_frames(0x332, 300, 10);
        assert!(frames.len() >= 2);
        assert_eq!(frames[0].len(), 6);
        assert_eq!(frames[0], [0x09, 0x20, 0xF8, 0x07, 0x00, 0x00]);

        let vin_parts = elm.capture_frames(0x405, 300, 10);
        assert_eq!(vin_parts[0][0], 0x10);
    }
}

#[test]
fn an_stn_chip_listens_with_stma_and_captures_one_id_with_a_pass_filter() {
    let mut bus = tesla();
    bus.stn = true;
    let sent = bus.sent.clone();
    let mut elm = connect(bus, "6");
    assert!(elm.listen_only());
    assert!(elm.is_stn());
    assert!(elm.stn_batch());
    // A listen-only connection offers no bus switching.
    assert!(elm.stn_extra_buses().is_empty());

    // Four frames asked: the chip stops by itself after them.
    let frames = elm.capture_frames(0x332, 300, 4);
    assert_eq!(frames.len(), 4);
    assert_eq!(frames[0], [0x09, 0x20, 0xF8, 0x07, 0x00, 0x00]);
    assert_eq!(frames[1], [0x00, 0x00, 0x82, 0x78, 0x00, 0x00]);
    let vin_parts = elm.capture_frames(0x405, 300, 3);
    assert_eq!(vin_parts.len(), 3);
    assert_eq!(vin_parts[2][0], 0x12);

    let sent = sent.lock().unwrap().clone();
    assert!(sent.contains(&"STMA12".to_string()), "{sent:?}");
    assert!(sent.contains(&"STFPA0332,07FF".to_string()), "{sent:?}");
    assert!(sent.contains(&"STM4".to_string()), "{sent:?}");
    assert!(!sent.iter().any(|c| c == "ATMA"), "{sent:?}");
    // Afterwards everything is back to the automatic filters.
    assert_eq!(sent[sent.len() - 2..], ["ATCAF1", "ATAR"]);
}

#[test]
fn bus_switching_needs_a_chip_with_the_transceivers() {
    let mut elm = connect(FakeAdapter::new(DemoAdapter::ObdLinkStn, true, 0.0), "6");
    assert!(elm.is_stn());
    // The OBDLink SX (STN1130) has only the high speed CAN.
    assert!(elm.stn_extra_buses().is_empty());
    assert!(elm.switch_stn_bus(StnBus::MediumSpeed).is_err());
    assert_eq!(elm.stn_bus(), StnBus::HighSpeed);
    // Without an STN chip there is nothing to switch at all.
    let mut clone = connect(FakeAdapter::new(DemoAdapter::CloneV15, true, 0.0), "6");
    assert!(clone.switch_stn_bus(StnBus::SingleWire).is_err());
    assert!(!clone.stn_batch());
}

// --- test_recording.cpp ([timing]) --------------------------------------------

fn connect_with(mode: AdaptiveTiming, adapter: DemoAdapter, rule: Option<Rule>) -> (Elm327, Log) {
    let mut elm = Elm327::new();
    elm.set_verbose(true);
    let log = capture_log(&mut elm);
    elm.set_adaptive_timing(mode);
    let mut t: Box<dyn Transport> = Box::new(FakeAdapter::new(adapter, true, 0.0));
    if let Some(rule) = rule {
        t = Box::new(InterceptTransport::new(t, rule));
    }
    elm.connect(t, "6").expect("connects");
    (elm, log)
}

fn sent_of(log: &Log) -> Vec<String> {
    sent_commands(&log.lock().unwrap())
}

#[test]
fn adaptive_timing_standard_stays_with_atat1() {
    let (elm, log) = connect_with(AdaptiveTiming::Standard, DemoAdapter::CloneV15, None);
    assert_eq!(elm.adaptive_timing_level(), 1);
    assert!(!sent_of(&log).iter().any(|c| c == "ATAT2"));
}

#[test]
fn adaptive_timing_aggressive_is_accepted() {
    let (elm, log) = connect_with(AdaptiveTiming::Aggressive, DemoAdapter::CloneV15, None);
    assert_eq!(elm.adaptive_timing_level(), 2);
    let sent = sent_of(&log);
    // ATAT2 only after the protocol was found.
    let at2 = sent.iter().position(|c| c == "ATAT2").expect("ATAT2 sent");
    let sp = sent.iter().rposition(|c| c == "ATSP6").expect("ATSP6 sent");
    assert!(at2 > sp);
}

#[test]
fn adaptive_timing_refused_atat2_falls_back_to_atat1() {
    let _english = language(Language::English);
    let rule: Rule = Box::new(|c: &str| (c == "ATAT2").then(|| b"?\r\r>".to_vec()));
    let (mut elm, log) = connect_with(
        AdaptiveTiming::Aggressive,
        DemoAdapter::CloneV15,
        Some(rule),
    );
    assert_eq!(elm.adaptive_timing_level(), 1);
    assert_eq!(sent_of(&log).last().map(String::as_str), Some("ATAT1"));
    assert!(
        log.lock()
            .unwrap()
            .iter()
            .any(|l| l.contains("ATAT2 refused"))
    );
    // The session works as before.
    assert!(elm.request("0100", 0x01, 6000).ok());
}

#[test]
fn adaptive_timing_missing_answers_under_atat2_fall_back_to_atat1() {
    let mut aggressive = false;
    let rule: Rule = Box::new(move |c: &str| {
        if c == "ATAT2" {
            aggressive = true;
        }
        if c == "ATAT1" {
            aggressive = false;
        }
        (aggressive && c == "0100").then(|| b"NO DATA\r\r>".to_vec())
    });
    let (elm, log) = connect_with(
        AdaptiveTiming::Aggressive,
        DemoAdapter::CloneV15,
        Some(rule),
    );
    assert_eq!(elm.adaptive_timing_level(), 1);
    assert_eq!(sent_of(&log).last().map(String::as_str), Some("ATAT1"));
}

#[test]
fn adaptive_timing_auto_uses_atat2_only_on_stn_chips() {
    let (clone, _) = connect_with(AdaptiveTiming::Auto, DemoAdapter::CloneV15, None);
    assert_eq!(clone.adaptive_timing_level(), 1);
    assert!(!clone.is_stn());
    let (stn, _) = connect_with(AdaptiveTiming::Auto, DemoAdapter::ObdLinkStn, None);
    assert!(stn.is_stn());
    assert_eq!(stn.adaptive_timing_level(), 2);
}

#[test]
fn adaptive_timing_adapter_without_adaptive_timing() {
    let rule: Rule = Box::new(|c: &str| c.starts_with("ATAT").then(|| b"?\r\r>".to_vec()));
    let (elm, log) = connect_with(
        AdaptiveTiming::Aggressive,
        DemoAdapter::CloneV15,
        Some(rule),
    );
    assert_eq!(elm.adaptive_timing_level(), 0);
    assert!(!sent_of(&log).iter().any(|c| c == "ATAT2"));
}

#[test]
fn stn_chips_are_detected_during_connect() {
    for (adapter, stn) in [
        (DemoAdapter::ObdLinkStn, true),
        (DemoAdapter::CloneV15, false),
        (DemoAdapter::CloneOkToAll, false),
        (DemoAdapter::GenuineV14b, false),
    ] {
        let mut elm = connect(FakeAdapter::new(adapter, true, 0.0), "6");
        assert_eq!(elm.is_stn(), stn, "{adapter:?}");
        if stn {
            assert_eq!(elm.stn_id(), "STN1130 v5.6.19");
        } else {
            assert!(elm.stn_id().is_empty());
        }
        elm.disconnect();
        assert!(!elm.is_stn());
        assert_eq!(elm.adaptive_timing_level(), 0);
    }
}

// --- Driver details without a C++ case of their own ---------------------------

#[test]
fn the_fake_demo_adapter_connects_with_echo_and_greeting() {
    let mut elm = connect(FakeAdapter::new(DemoAdapter::GenuineV14b, true, 0.0), "6");
    assert!(elm.connected());
    assert_eq!(elm.version(), "ELM327 v1.4b");
    assert_eq!(elm.protocol_text(), "ISO 15765-4 (CAN 11/500)");
    assert_eq!(elm.protocol_id(), '6');
    assert!(elm.is_can());
    // Both control units answer; with headers their addresses come along.
    assert_eq!(elm.request("0100", 0x01, 6000).messages.len(), 2);
    assert!(elm.set_headers(true));
    let r = elm.request("0100", 0x01, 6000);
    assert_eq!(r.sources, ["7E8", "7E9"]);
    // Headers typed by hand are tracked too.
    elm.send("ATH0", 1000);
    assert!(!elm.headers_on());
    // Monitoring a silent bus stops cleanly and leaves the adapter usable.
    assert!(elm.monitor_lines(100, 5).is_empty());
    assert!(elm.request("0100", 0x01, 6000).ok());
}

#[test]
fn a_failed_connect_leaves_a_trace_for_the_assistant() {
    // The adapter answers, the car does not: the K-line init fails.
    let rule = |c: &str| (c == "0100").then(|| b"BUS INIT: ...ERROR\r\r>".to_vec());
    let t = InterceptTransport::new(
        Box::new(FakeAdapter::new(DemoAdapter::CloneV15, true, 0.0)),
        rule,
    );
    let mut elm = Elm327::new();
    assert!(elm.connect(Box::new(t), "3").is_err());
    elm.disconnect();
    let trace = elm.connect_trace();
    assert!(trace.adapter_answered);
    assert_eq!(trace.adapter_id, "ELM327 v1.5");
    assert_eq!(trace.protocols_tried, "3");
    assert_eq!(trace.bus_error, "BUS INIT: ...ERROR");

    // A good connect starts a fresh trace.
    let elm = connect(FakeAdapter::new(DemoAdapter::GenuineV14b, true, 0.0), "6");
    let trace = elm.connect_trace();
    assert_eq!(trace.protocols_tried, "6");
    assert!(trace.bus_error.is_empty());
}

/// An OBD-Diag AGV4000B v1.3 as issue 137 shows it: no ATSP and no ATS0,
/// the first request makes it search the protocol itself.
fn agv4000b(on_can: bool, sent: Log) -> impl Transport {
    let rule = move |c: &str| {
        sent.lock().unwrap().push(c.to_string());
        let line = match c {
            "ATZ" => "OBD-Diag AGV4000B v1.3",
            "ATE0" | "ATL0" | "ATH0" | "ATST64" => "OK",
            "ATDP" if on_can => "ISO 15765-4, CAN (11/500)",
            "ATCRA" => "? WRONG HEXCHAR COUNT",
            "0100" if on_can => "41 00 98 3B A0 11",
            c if c.starts_with("AT") || c.starts_with("ST") => "? UNKNOWN COMMAND",
            _ => "UNABLE TO CONNECT",
        };
        Some(answer(&[line]))
    };
    InterceptTransport::new(Box::new(SettingsTransport::default()), rule)
}

#[test]
fn an_adapter_that_picks_the_protocol_itself_is_asked_what_it_picked() {
    let _english = language(Language::English);
    // K-line first: 0100 is answered while protocol 5 would be tried.
    for order in ["54312678", "678915432", "5"] {
        let elm = connect(agv4000b(true, Log::default()), order);
        assert_eq!(elm.protocol_id(), '6', "{order}");
        assert!(elm.is_can());
        assert_eq!(elm.protocol_text(), "ISO 15765-4, CAN (11/500)");
    }
}

#[test]
fn an_adapter_that_picks_the_protocol_itself_searches_once() {
    let _english = language(Language::English);
    let sent = Log::default();
    let mut elm = Elm327::new();
    assert!(
        elm.connect(Box::new(agv4000b(false, sent.clone())), "54312678")
            .is_err()
    );
    let sent = sent.lock().unwrap();
    let count = |command: &str| sent.iter().filter(|c| *c == command).count();
    // Two tries. The services on UDS only after the second one, since a
    // single lost answer says nothing about the car.
    assert_eq!(count("0100"), 2);
    assert_eq!(count("22F400"), 1);
    // Without ATSP there is no CAN to listen to.
    assert_eq!(count("ATMA"), 0);
    assert_eq!(elm.connect_trace().protocols_tried, "54312678");
}

#[test]
fn wrapping_the_transport_keeps_the_session() {
    let mut elm = connect(FaultTransport::default(), "6");
    let seen: Log = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    elm.wrap_transport(move |inner| {
        let wrapped = InterceptTransport::new(inner, move |c: &str| {
            sink.lock().unwrap().push(c.to_string());
            None
        });
        Some(Box::new(wrapped))
    });
    assert!(elm.connected());
    assert!(elm.request("03", 0x03, 6000).ok());
    assert!(seen.lock().unwrap().iter().any(|c| c == "03"));
    elm.wrap_transport(|_| None);
    assert!(!elm.connected());
}

// --- A car that must never be asked over CAN ---------------------------------

/// What would reach a CAN bus: the choice of a CAN protocol, automatic
/// search, the user protocols of J1939 and TP 2.0, and listening.
fn leads_to_can(command: &str) -> bool {
    let chosen = command
        .strip_prefix("ATSP")
        .or_else(|| command.strip_prefix("ATTP"));
    chosen.is_some_and(|p| !matches!(p, "1" | "2" | "3" | "4" | "5"))
        || command.starts_with("STP")
        || command.starts_with("ATMA")
        || command.starts_with("22")
}

/// An ELM327 in a car that stays silent on every protocol.
fn silent_car(sent: Log) -> impl Transport {
    let rule = move |c: &str| {
        sent.lock().unwrap().push(c.to_string());
        Some(answer(&[match c {
            "ATZ" => "ELM327 v1.5",
            c if c.starts_with("AT") => "OK",
            c if c.starts_with("ST") => "?",
            _ => "UNABLE TO CONNECT",
        }]))
    };
    InterceptTransport::new(Box::new(SettingsTransport::default()), rule)
}

#[test]
fn a_car_kept_off_can_is_only_asked_on_the_k_line_and_j1850() {
    let _english = language(Language::English);
    for order in ["54312678", "678915432", "6543789", "6", ""] {
        let sent = Log::default();
        let mut elm = Elm327::new();
        elm.set_can_allowed(false);
        assert!(
            elm.connect(Box::new(silent_car(sent.clone())), order)
                .is_err()
        );
        let sent = sent.lock().unwrap();
        let bad: Vec<_> = sent.iter().filter(|c| leads_to_can(c)).collect();
        assert!(bad.is_empty(), "{order}: {bad:?}");
        assert!(!elm.is_can());
    }
}

#[test]
fn an_adapter_that_picks_the_protocol_itself_is_not_used_for_it() {
    let _english = language(Language::English);
    let sent = Log::default();
    let mut elm = Elm327::new();
    elm.set_can_allowed(false);
    let error = elm
        .connect(Box::new(agv4000b(true, sent.clone())), "54312")
        .unwrap_err();
    assert!(error.contains("searches the protocol by itself"), "{error}");
    // The first request would start its search.
    assert!(!sent.lock().unwrap().iter().any(|c| c == "0100"));
    // The next car may use CAN again.
    elm.set_can_allowed(true);
    elm.connect(Box::new(agv4000b(true, Log::default())), "54312678")
        .expect("connects");
    assert!(elm.is_can());
}

#[test]
fn j1939_is_refused_for_it_before_anything_is_sent() {
    let sent = Log::default();
    let mut elm = Elm327::new();
    elm.set_can_allowed(false);
    assert!(
        elm.connect_j1939(Box::new(silent_car(sent.clone())), &[250, 500])
            .is_err()
    );
    assert!(sent.lock().unwrap().is_empty());
}

// --- what a failed connect says about the car and the adapter ---------------

/// An ELM327 whose way to the phone goes away once the protocol search is
/// over: every command is answered, but the listening for bus traffic (ATMA)
/// ends with the link lost and no prompt.
struct LostWhileListening {
    pending: Vec<u8>,
    lost: bool,
}

impl Transport for LostWhileListening {
    fn write(&mut self, data: &[u8]) -> bool {
        let cmd = normalize(data);
        if cmd.starts_with("ATMA") {
            self.lost = true;
            self.pending.clear();
            return true;
        }
        self.pending = answer(&[match cmd.as_str() {
            "ATZ" => "ELM327 v1.5",
            c if c.starts_with("AT") => "OK",
            c if c.starts_with("ST") => "?",
            _ => "NO DATA",
        }]);
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.pending)
    }
    fn flush_input(&mut self) {
        self.pending.clear();
    }
    fn name(&self) -> String {
        "lost while listening".into()
    }
    fn lost(&mut self) -> bool {
        self.lost
    }
}

#[test]
fn a_silent_car_is_noted_as_the_car_not_answering() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let mut elm = Elm327::new();
    assert!(elm.connect(Box::new(silent_car(sent)), "54312678").is_err());
    // The note stays after the failed attempt let go of the port.
    elm.disconnect();
    let trace = elm.connect_trace();
    assert!(trace.adapter_answered);
    assert!(trace.car_did_not_answer);
}

#[test]
fn an_adapter_without_voltage_at_its_plug_is_probably_not_in_a_car() {
    // What an OBDLink EX said on a table, and what others may say.
    for (volts, expected) in [
        ("0.0V", true),
        ("12.4V", false),
        ("?", false),
        ("OK", false),
    ] {
        let rule = move |c: &str| match c {
            "ATRV" => Some(format!("{volts}\r\r>").into_bytes()),
            "0100" => Some(b"BUS INIT: FB ERROR\r\r>".to_vec()),
            _ => None,
        };
        let t = InterceptTransport::new(
            Box::new(FakeAdapter::new(DemoAdapter::GenuineV14b, true, 0.0)),
            rule,
        );
        let mut elm = Elm327::new();
        elm.set_timeout_scale(0.01);
        let error = caruspex_i18n::with_language(caruspex_i18n::Language::English, || {
            elm.connect(Box::new(t), "5").unwrap_err()
        });
        assert_eq!(error.contains("no voltage"), expected, "{volts}: {error}");
        assert!(error.contains("No contact"), "{error}");
        assert_eq!(elm.connect_trace().bus_error, "BUS INIT: FB ERROR");
    }
}

#[test]
fn an_adapter_that_never_answers_is_not_noted_as_the_car() {
    let rule = |_c: &str| Some(Vec::new());
    let t = InterceptTransport::new(
        Box::new(FakeAdapter::new(DemoAdapter::CloneV15, true, 0.0)),
        rule,
    );
    let mut elm = Elm327::new();
    elm.set_timeout_scale(0.01);
    assert!(elm.connect(Box::new(t), "6").is_err());
    let trace = elm.connect_trace();
    assert!(!trace.adapter_answered);
    assert!(!trace.car_did_not_answer);
}

#[test]
fn a_link_lost_while_listening_is_not_noted_as_the_car() {
    let mut elm = Elm327::new();
    elm.set_timeout_scale(0.01);
    let t = LostWhileListening {
        pending: Vec::new(),
        lost: false,
    };
    assert!(elm.connect(Box::new(t), "6").is_err());
    let trace = elm.connect_trace();
    assert!(trace.adapter_answered);
    assert!(!trace.car_did_not_answer);
}

#[test]
fn a_good_connect_is_not_noted_as_the_car_not_answering() {
    let elm = connect(FakeAdapter::new(DemoAdapter::GenuineV14b, true, 0.0), "6");
    assert!(!elm.connect_trace().car_did_not_answer);
}

// --- an adapter that says nothing -------------------------------------------

/// Answers the reset, leaves the next `missed` commands without a byte and
/// answers the rest. Notes what it was sent.
struct FallsSilent {
    sent: Log,
    missed: usize,
    pending: Vec<u8>,
}

impl FallsSilent {
    fn new(missed: usize) -> (Self, Log) {
        let sent = Log::default();
        let adapter = Self {
            sent: sent.clone(),
            missed,
            pending: Vec::new(),
        };
        (adapter, sent)
    }
}

impl Transport for FallsSilent {
    fn write(&mut self, data: &[u8]) -> bool {
        let cmd = normalize(data);
        if cmd.is_empty() {
            return true;
        }
        self.sent.lock().unwrap().push(cmd.clone());
        self.pending = match cmd.as_str() {
            "ATZ" => answer(&["ELM327 v1.5"]),
            _ if self.missed > 0 => {
                self.missed -= 1;
                Vec::new()
            }
            c if c.starts_with("AT") => answer(&["OK"]),
            "0100" => answer(&["41 00 BE 1F A8 13"]),
            _ => answer(&["?"]),
        };
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::mem::take(&mut self.pending)
    }
    fn flush_input(&mut self) {
        self.pending.clear();
    }
    fn name(&self) -> String {
        "falls silent".into()
    }
}

#[test]
fn an_adapter_that_falls_silent_after_the_reset_is_given_up_soon() {
    let (adapter, sent) = FallsSilent::new(usize::MAX);
    let mut elm = Elm327::new();
    elm.set_timeout_scale(0.01);
    assert!(elm.connect(Box::new(adapter), "54312678").is_err());
    assert_eq!(*sent.lock().unwrap(), ["ATZ", "ATE0", "ATI", "ATI"]);
    assert!(!elm.connect_trace().car_did_not_answer);
}

#[test]
fn an_adapter_that_misses_one_setting_still_connects() {
    let (adapter, _) = FallsSilent::new(1);
    let mut elm = Elm327::new();
    elm.set_timeout_scale(0.01);
    assert!(elm.connect(Box::new(adapter), "6").is_ok());
}

// --- a KKL cable where an adapter is expected (issue 605) --------------------

/// A KKL cable: whatever is sent comes back, and nothing else. `damage`
/// changes the echo, as a line does that is too slow for the baud rate.
struct KklCable {
    sent: Log,
    pending: Vec<u8>,
    damage: fn(&mut Vec<u8>),
}

impl KklCable {
    fn new(damage: fn(&mut Vec<u8>)) -> (Self, Log) {
        let sent = Log::default();
        let cable = Self {
            sent: sent.clone(),
            pending: Vec::new(),
            damage,
        };
        (cable, sent)
    }
}

impl Transport for KklCable {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = normalize(data);
        if !command.is_empty() {
            self.sent.lock().unwrap().push(command);
        }
        self.pending = data.to_vec();
        (self.damage)(&mut self.pending);
        true
    }
    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        if self.pending.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(timeout_ms.min(1)));
        }
        std::mem::take(&mut self.pending)
    }
    fn flush_input(&mut self) {
        self.pending.clear();
    }
    fn name(&self) -> String {
        "KKL cable".into()
    }
    fn has_baud_rate(&self) -> bool {
        true
    }
}

#[test]
fn a_kkl_cable_that_only_echoes_is_no_adapter() {
    let _english = language(Language::English);
    let (cable, sent) = KklCable::new(|_| {});
    let mut elm = Elm327::new();
    elm.set_timeout_scale(0.01);
    let error = elm.connect(Box::new(cable), "54312678").unwrap_err();
    // No search through the protocols: that took minutes.
    assert_eq!(*sent.lock().unwrap(), ["ATZ", "ATI"]);
    assert!(error.contains("KKL cable"), "{error}");
    let trace = elm.connect_trace();
    assert!(trace.only_echo);
    assert!(!trace.adapter_answered);
    assert!(!trace.car_did_not_answer);
}

#[test]
fn a_kkl_cable_with_a_damaged_echo_is_no_adapter_either() {
    let (cable, sent) = KklCable::new(|echo| {
        if let Some(first) = echo.first_mut() {
            *first ^= 0x02;
        }
    });
    let mut elm = Elm327::new();
    elm.set_timeout_scale(0.01);
    assert!(elm.connect(Box::new(cable), "54312678").is_err());
    assert_eq!(*sent.lock().unwrap(), ["ATZ", "ATI"]);
    // Not proven to be the echo, so the next baud rate gets its try.
    assert!(!elm.connect_trace().only_echo);
    assert!(!elm.connect_trace().adapter_answered);
}

#[test]
fn a_truck_connection_over_a_kkl_cable_ends_as_soon() {
    let (cable, sent) = KklCable::new(|_| {});
    let mut elm = Elm327::new();
    elm.set_timeout_scale(0.01);
    assert!(elm.connect_j1939(Box::new(cable), &[250, 500]).is_err());
    assert_eq!(*sent.lock().unwrap(), ["ATZ", "ATI"]);
    assert!(elm.connect_trace().only_echo);
}

#[test]
fn an_adapter_whose_reset_brings_only_the_echo_still_connects() {
    // The banner got lost, the prompt came: that is an ELM327.
    let rule = |c: &str| (c == "ATZ").then(|| b"ATZ\r\r>".to_vec());
    let t = InterceptTransport::new(
        Box::new(FakeAdapter::new(DemoAdapter::GenuineV14b, true, 0.0)),
        rule,
    );
    let mut elm = Elm327::new();
    assert!(elm.connect(Box::new(t), "6").is_ok());
    assert!(!elm.connect_trace().only_echo);
}

// --- A Ford F-150 of 2017 behind a Bluetooth LE adapter (issue 527) ---------

/// Answers a script, each answer in pieces with a pause before every one.
struct Slow {
    script: fn(&str) -> (Vec<&'static str>, u64),
    pieces: std::collections::VecDeque<Vec<u8>>,
    pause_ms: u64,
}

impl Slow {
    fn new(script: fn(&str) -> (Vec<&'static str>, u64)) -> Self {
        Slow {
            script,
            pieces: Default::default(),
            pause_ms: 0,
        }
    }
}

impl Transport for Slow {
    fn write(&mut self, data: &[u8]) -> bool {
        let command = String::from_utf8_lossy(data).trim().replace(' ', "");
        let (lines, pause_ms) = (self.script)(&command);
        self.pause_ms = pause_ms;
        self.pieces = lines
            .iter()
            .map(|l| format!("{l}\r").into_bytes())
            .collect();
        self.pieces.push_back(b"\r>".to_vec());
        true
    }
    fn read(&mut self, _timeout_ms: u64) -> Vec<u8> {
        std::thread::sleep(std::time::Duration::from_millis(self.pause_ms));
        self.pieces.pop_front().unwrap_or_default()
    }
    fn flush_input(&mut self) {
        self.pieces.clear();
    }
    fn name(&self) -> String {
        "slow".into()
    }
}

/// The car answers the classic services and also the identifiers F4xx.
fn f150(command: &str) -> (Vec<&'static str>, u64) {
    match command {
        "0100" => (vec!["4100BFBEA893", "NO DATA"], 0),
        "22F400" => (vec!["62F400BFBEA893"], 0),
        "1902FF" => (vec!["7E8 03 59 02 FF"; 20], 40),
        "ATZ" => (vec!["ELM327 v1.4b"], 0),
        c if c.starts_with("AT") => (vec!["OK"], 0),
        _ => (vec!["NO DATA"], 0),
    }
}

#[test]
fn an_answer_with_no_data_below_it_counts() {
    let mut elm = connect(Slow::new(f150), "6");
    assert!(!elm.obd_on_uds());
    let answer = elm.request("0100", 0x01, 6000);
    assert!(answer.ok());
    assert_eq!(answer.messages, [vec![0x00, 0xBF, 0xBE, 0xA8, 0x93]]);
    // Alone it still means that nobody answered.
    assert_eq!(elm.request("0105", 0x01, 6000).status, ElmStatus::NoData);
}

#[test]
fn one_lost_answer_does_not_make_a_car_speak_only_uds() {
    static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn wakes_up(command: &str) -> (Vec<&'static str>, u64) {
        if command == "0100" {
            let first = ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
            let line = if first { "NO DATA" } else { "4100BFBEA893" };
            return (vec![line], 0);
        }
        f150(command)
    }
    assert!(!connect(Slow::new(wakes_up), "6").obd_on_uds());

    // Silent twice: then the car has only the new services.
    fn only_uds(command: &str) -> (Vec<&'static str>, u64) {
        match command {
            "0100" => (vec!["NO DATA"], 0),
            _ => f150(command),
        }
    }
    assert!(connect(Slow::new(only_uds), "6").obd_on_uds());
}

#[test]
fn a_long_answer_is_read_to_its_end() {
    let mut elm = connect(Slow::new(f150), "6");
    // 20 lines at 40 ms take 800 ms, much longer than the 200 ms to wait.
    let answer = elm.send("1902FF", 200);
    assert_eq!(answer.lines.len(), 20);
    assert_eq!(elm.send("ATRV", 200).lines, ["OK"]);
}
