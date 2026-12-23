//! Service 09, InfoType 17: from the frames on the bus to the values. The
//! numbers are the recorded 2020 Ford E-350 of github.com/Anush-aj/obfcm
//! (MIT); the frames around them are made here, after ISO 15765-2.

mod common;

use std::collections::BTreeSet;

use caruspex_link::Elm327;
use caruspex_protocols::{LifetimeValues, Obd2};
use common::*;

const LISTS_17: [&str; 1] = ["49 00 55 40 02 00"];
const LISTS_17_HEADERS: [&str; 1] = ["7E8 06 49 00 55 40 02 00"];

fn near(value: Option<f64>, expected: f64) {
    let value = value.expect("a value");
    assert!((value - expected).abs() < 1e-6, "{value} != {expected}");
}

fn is_the_ford(v: &LifetimeValues) {
    near(v.distance_km.recent, 1251.2);
    near(v.distance_km.lifetime, 1252.3);
    near(v.fuel_litres.recent, 292.58);
    near(v.fuel_litres.lifetime, 293.10);
    near(v.consumption(), 100.0 * 293.10 / 1252.3);
}

fn ford() -> (Elm327, Script) {
    script_rig_with("6", |s| {
        s.set("0900", reply(&LISTS_17, &LISTS_17_HEADERS));
        s.set(
            "0917",
            reply(
                &[
                    "013",
                    "0:491701000030",
                    "1:E0000030EB0000",
                    "2:724A0000727E00",
                ],
                &[
                    "7E8 10 13 49 17 01 00 00 30",
                    "7E8 21 E0 00 00 30 EB 00 00",
                    "7E8 22 72 4A 00 00 72 7E 00",
                ],
            ),
        );
    })
}

#[test]
fn the_ford_with_and_without_headers() {
    for headers in [false, true] {
        let (mut elm, _script) = ford();
        assert!(!headers || elm.set_headers(true));
        let v = Obd2::new(&mut elm).read_lifetime(&BTreeSet::new(), true);
        is_the_ford(&v);
        assert_eq!(v.ecu_source, if headers { "7E8" } else { "" });
        assert_eq!(v.engine_hours, None);
        assert_eq!(v.raw.len(), 1);
        assert_eq!((v.raw[0].info_type, v.raw[0].data.len()), (0x17, 17));
    }
}

#[test]
fn a_car_that_does_not_list_the_type_is_not_asked() {
    let (mut elm, script) = script_rig_with("6", |s| {
        s.set(
            "0900",
            reply(&["49 00 55 40 00 00"], &["7E8 06 49 00 55 40 00 00"]),
        );
    });
    let v = Obd2::new(&mut elm).read_lifetime(&BTreeSet::new(), true);
    assert_eq!(v, LifetimeValues::default());
    assert!(!v.has_values());
    let sent = script.lock().unwrap().obd_sent.clone();
    assert!(sent.iter().all(|c| !c.starts_with("091")), "{sent:?}");
}

#[test]
fn without_the_raw_answers_only_type_17_is_asked() {
    let (mut elm, script) = script_rig_with("6", |s| {
        // 16, 17, 18, 19 and 1A.
        s.set(
            "0900",
            reply(&["49 00 55 40 07 C0"], &["7E8 06 49 00 55 40 07 C0"]),
        );
        for t in ["0916", "0917", "0918", "0919", "091A"] {
            s.set(t, reply(&["NO DATA"], &["NO DATA"]));
        }
    });
    let asked = |raw: bool, elm: &mut Elm327| {
        script.lock().unwrap().obd_sent.clear();
        Obd2::new(elm).read_lifetime(&BTreeSet::new(), raw);
        let sent = script.lock().unwrap().obd_sent.clone();
        let mut types: Vec<String> = sent.into_iter().filter(|c| c.starts_with("091")).collect();
        types.dedup();
        types
    };
    assert_eq!(asked(false, &mut elm), ["0917"]);
    assert_eq!(
        asked(true, &mut elm),
        ["0916", "0917", "0918", "0919", "091A"]
    );
}

/// OBD on UDS: the identifier F817 stands for InfoType 17, without the number
/// of items. No free recording shows such an answer, the frames follow the
/// way the other InfoTypes move there.
#[test]
fn over_uds_the_same_values() {
    let mut car = scripted_uds_car();
    car.replies.insert(
        "22F800".into(),
        vec![reply(
            &["62 F8 00 55 40 02 00"],
            &["7E8 07 62 F8 00 55 40 02 00"],
        )],
    );
    car.replies.insert(
        "22F817".into(),
        vec![reply(
            &[
                "013",
                "0:62F817000030",
                "1:E0000030EB0000",
                "2:724A0000727E00",
            ],
            &[
                "7E8 10 13 62 F8 17 00 00 30",
                "7E8 21 E0 00 00 30 EB 00 00",
                "7E8 22 72 4A 00 00 72 7E 00",
            ],
        )],
    );
    let mut elm = Elm327::new();
    elm.connect(Box::new(car), "6").expect("connects");
    assert!(elm.obd_on_uds());
    let v = Obd2::new(&mut elm).read_lifetime(&BTreeSet::new(), false);
    is_the_ford(&v);
    assert!(v.raw.is_empty());
}
