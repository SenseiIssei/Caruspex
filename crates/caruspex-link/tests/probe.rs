//! The adapter probe against the fake demo adapter in all its variants
//! (tests/test_probe.cpp).

mod common;

use caruspex_i18n::{Language, languages, with_language};
use caruspex_link::adapter_probe::{
    AdapterReport, BilingualText, parse_version_level, probe_adapter, version_text,
};
use common::{DemoAdapter, DemoRig, FakeAdapter, InterceptTransport, answer};

fn english(text: &BilingualText) -> String {
    with_language(Language::English, || text.get())
}

fn german(text: &BilingualText) -> String {
    with_language(Language::German, || text.get())
}

#[test]
fn adapter_probe_v1_5_clone() {
    let mut rig = DemoRig::new(DemoAdapter::CloneV15, true, 0.0);
    assert!(rig.connected, "{}", rig.error);
    rig.sent.lock().unwrap().clear();
    let report = probe_adapter(&mut rig.elm);

    assert!(report.reachable);
    assert_eq!(report.version_text, "ELM327 v1.5");
    assert_eq!(report.claimed_level, 150);
    assert!(!report.claimed_version_exists);
    assert_eq!(report.description, "OBDII to RS232 Interpreter");
    assert!(!report.is_stn);
    assert!(!report.accepts_unknown_commands);
    assert!(report.has_voltage);
    assert!((report.voltage - 14.1).abs() <= 0.2);
    assert_eq!(report.behaves_like_level, 140);
    assert_eq!(report.round_trip_samples, 5);
    assert!(report.response_count_hint);
    assert!(english(&report.verdict).contains("Probably a clone"));
    assert!(english(&report.verdict).contains("v1.4"));
    assert!(german(&report.verdict).contains("Nachbau"));
    assert!(!report.facts.is_empty());

    // Nothing that writes to the adapter's memory went out.
    for line in rig.sent.lock().unwrap().iter() {
        assert!(!line.contains("> ATPP0"), "{line}");
        assert!(!line.contains("SV"), "{line}");
        assert!(!line.contains("> AT@3"), "{line}");
        assert!(!line.contains("> ATSD"), "{line}");
        assert!(!line.contains("> STSBR"), "{line}");
        assert!(!line.contains("> ATZ"), "{line}");
    }
}

#[test]
fn adapter_probe_genuine_v1_4b_behaviour() {
    let mut rig = DemoRig::new(DemoAdapter::GenuineV14b, true, 0.0);
    assert!(rig.connected);
    let report = probe_adapter(&mut rig.elm);
    assert_eq!(report.claimed_level, 142);
    assert!(report.claimed_version_exists);
    assert_eq!(report.behaves_like_level, 142);
    assert!(english(&report.verdict).contains("matches a genuine ELM327 v1.4b"));
    assert!(english(&report.verdict).contains("cannot be told apart"));
    assert!(german(&report.verdict).contains("echten ELM327 v1.4b"));
}

#[test]
fn adapter_probe_clone_that_claims_v2_1() {
    let mut rig = DemoRig::new(DemoAdapter::CloneV21, true, 0.0);
    assert!(rig.connected);
    let report = probe_adapter(&mut rig.elm);
    assert_eq!(report.claimed_level, 210);
    assert_eq!(report.behaves_like_level, 140);
    assert!(english(&report.verdict).contains("claims v2.1 but behaves like v1.4"));
    assert!(german(&report.verdict).contains("als v2.1 ausgibt"));
}

#[test]
fn adapter_probe_clone_that_says_ok_to_everything() {
    let mut rig = DemoRig::new(DemoAdapter::CloneOkToAll, true, 0.0);
    assert!(rig.connected);
    let report = probe_adapter(&mut rig.elm);
    assert!(report.accepts_unknown_commands);
    assert!(english(&report.verdict).contains("cannot be tested reliably"));
}

#[test]
fn adapter_probe_stn_chip() {
    let mut rig = DemoRig::new(DemoAdapter::ObdLinkStn, true, 0.0);
    assert!(rig.connected);
    let report = probe_adapter(&mut rig.elm);
    assert!(report.is_stn);
    assert!(report.stn_id.starts_with("STN"));
    assert_eq!(report.stn_device, "OBDLink SX r4.2");
    assert!(english(&report.verdict).contains("STN chip"));
    assert!(report.speed_tips.len() >= 2);
}

#[test]
fn adapter_probe_measures_the_demos_answer_delay() {
    let mut rig = DemoRig::new(DemoAdapter::CloneV15, true, 1.0);
    assert!(rig.connected);
    let report = probe_adapter(&mut rig.elm);
    assert_eq!(report.round_trip_samples, 5);
    assert!(report.round_trip_ms >= 5.0);
    assert!(report.response_count_hint);
}

#[test]
fn adapter_probe_measures_with_the_headers_on() {
    let mut rig = DemoRig::new(DemoAdapter::CloneV15, true, 1.0);
    assert!(rig.connected);
    assert!(rig.elm.set_headers(true));
    let report = probe_adapter(&mut rig.elm);
    assert_eq!(report.round_trip_samples, 5);
    assert!(report.round_trip_ms >= 5.0);
    assert!(report.response_count_hint);
}

#[test]
fn elm327_version_strings() {
    assert_eq!(parse_version_level("ELM327 v1.5"), 150);
    assert_eq!(parse_version_level("ELM327 v1.4b"), 142);
    assert_eq!(parse_version_level("ELM327 v2.1"), 210);
    assert_eq!(parse_version_level("ELM327 1.3a"), 131);
    assert_eq!(parse_version_level("OBDII"), 0);
    assert_eq!(version_text(142), "v1.4b");
    assert_eq!(version_text(200), "v2.0");
}

#[test]
fn a_silent_adapter_cannot_be_tested() {
    let mut elm = caruspex_link::Elm327::new();
    let report = probe_adapter(&mut elm);
    assert!(!report.reachable);
    assert!(english(&report.verdict).contains("does not answer"));
}

/// The adapter of issue 463 (ELM327 v1.5 over Bluetooth LE) with the answers
/// from the report. The page showed 0 ms: connecting switches the headers on,
/// and the test read the answers as if they were off.
#[test]
fn a_clone_that_answers_with_headers_gets_a_time() {
    let mut headers = false;
    let adapter = InterceptTransport::new(
        Box::new(FakeAdapter::new(DemoAdapter::CloneV15, false, 0.0)),
        move |command| {
            headers |= command == "ATH1";
            if !matches!(command, "0100" | "01001") {
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            Some(answer(&[if headers {
                "7E8064100FE3EB813"
            } else {
                "4100FE3EB813"
            }]))
        },
    );
    let mut elm = caruspex_link::Elm327::new();
    elm.connect(Box::new(adapter), "6").unwrap();
    assert!(elm.set_headers(true));
    let report = probe_adapter(&mut elm);
    assert_eq!(report.round_trip_samples, 5);
    assert!(report.round_trip_ms >= 20.0, "{}", report.round_trip_ms);
    assert!(report.round_trip_with_hint_ms >= 20.0);
}

/// Issue 463: on a Chinese phone the page was English. Every sentence of
/// every kind of adapter has a translation, with its values put in.
#[test]
fn every_language_has_the_whole_report() {
    fn texts(report: &AdapterReport) -> Vec<String> {
        let purposes = report.checks.iter().map(|c| &c.purpose);
        let mut all = vec![report.verdict.get()];
        all.extend(
            (report.facts.iter())
                .chain(&report.speed_tips)
                .chain(purposes)
                .map(BilingualText::get),
        );
        all
    }
    for adapter in [
        DemoAdapter::CloneV15,
        DemoAdapter::GenuineV14b,
        DemoAdapter::CloneV21,
        DemoAdapter::CloneOkToAll,
        DemoAdapter::ObdLinkStn,
    ] {
        let mut rig = DemoRig::new(adapter, true, 0.0);
        let report = probe_adapter(&mut rig.elm);
        let english = with_language(Language::English, || texts(&report));
        for info in languages().iter().filter(|i| i.complete) {
            let shown = with_language(info.id, || texts(&report));
            for (text, en) in shown.iter().zip(&english) {
                assert!(!text.contains('%'), "{}: {text}", info.code);
                assert!(
                    info.id == Language::English || text != en,
                    "{}: {en}",
                    info.code
                );
            }
        }
    }
}
