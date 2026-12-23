// The report reads the raw log of the drivers. Their lines are written in
// other crates, so this runs a real session with the demo car through it:
// if the format of the log changes, the exchanges must not silently be gone.

mod common;

use caruspex_demo::DemoTransport;
use caruspex_i18n::Language;
use caruspex_protocols::Obd2;
use caruspex_record::{Known, Trace, holds_known};

use common::{DemoRig, language};

#[test]
fn a_session_with_the_demo_car_keeps_its_exchanges_without_the_vin() {
    let _lang = language(Language::English);
    let mut rig = DemoRig::new(0.0);
    assert!(rig.connected);
    let vin = DemoTransport::vin();
    assert_eq!(Obd2::new(&mut rig.elm).read_vin(), vin);
    rig.elm.send("0100", 1000);
    rig.elm.send("03", 1000);
    rig.elm.send("22F190", 1000);

    let mut trace = Trace::new();
    for line in rig.sent() {
        trace.push(&line);
    }
    let out = trace.clean(&Known::default());
    let all = out.join("\n");
    let known = Known {
        vins: &[vin],
        ..Known::default()
    };
    assert!(!holds_known(&all, &known), "{all}");
    for start in [
        "> ATZ -> ELM327",
        "> 01 00 -> ",
        "> 03 -> ",
        "> 09 02 -> [4902",
    ] {
        assert!(
            out.iter().any(|l| l.starts_with(start)),
            "{start} is missing:\n{all}"
        );
    }
    // The answers to harmless requests are there in full.
    let values = out.iter().find(|l| l.starts_with("> 01 00 -> ")).unwrap();
    assert!(
        values.contains("4100") && !values.contains("hidden"),
        "{values}"
    );
}
