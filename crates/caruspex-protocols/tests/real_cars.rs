//! Measuring blocks recorded on real cars, decoded through the same public
//! functions the app uses. These are regression cases for the formulas, not
//! simulated answers: every payload below came out of a unit in the car.
//!
//! No VIN or registration is part of these cases.

mod common;

use caruspex_protocols::kwp1281::decode_measurement;
use common::approx;

/// Payload of a 0xE7 block: four fields of formula, value A, value B.
fn fields(payload: &[u8]) -> Vec<caruspex_protocols::kwp1281::MeasuringValue> {
    payload
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&[formula, a, b]| decode_measurement(formula, a, b))
        .collect()
}

#[test]
fn audi_tt_8n_me7_engine_blocks_decode() {
    // Audi TT 8N, 2003, 1.8T BAM, ME7.5 8N0906018CB, KKL at 10400 baud,
    // engine running, KWP1281 0xE7 blocks.
    let _lang = common::german();

    // Group 001: idle, 78 degrees coolant, adaptation -3.9 %.
    let v = fields(&[0x01, 0xC8, 0x40, 0x05, 0x0A, 0xB2, 0x14, 0x64, 0x7B]);
    assert!(approx(v[0].value, 0.2 * 200.0 * 64.0)); // 2560 rpm
    assert_eq!(v[0].unit, "1/min");
    assert!(approx(v[1].value, 78.0));
    assert_eq!(v[1].unit, "Grad C");
    assert!(approx(v[2].value, 100.0 * (123.0 - 128.0) / 128.0));
    assert_eq!(v[2].unit, "%");

    // Group 005: 2480 rpm, 13.5 % ratio, 48 km/h, bit pattern 5.
    let v = fields(&[
        0x01, 0xC8, 0x3E, 0x21, 0x85, 0x12, 0x07, 0x64, 0x30, 0x25, 0x00, 0x05,
    ]);
    assert_eq!(v.len(), 4);
    assert!(v.iter().all(|m| m.valid));
    assert!(approx(v[0].value, 2480.0));
    assert!(approx(v[1].value, 100.0 * 18.0 / 133.0));
    assert_eq!(v[1].unit, "%");
    assert!(approx(v[2].value, 48.0));
    assert_eq!(v[2].unit, "km/h");
    assert!(approx(v[3].value, 5.0));

    // Group 115: boost specified and actual, 1010 and 1030 mbar.
    let v = fields(&[
        0x01, 0xC8, 0x2F, 0x21, 0x85, 0x12, 0x12, 0xFA, 0x65, 0x12, 0xFA, 0x67,
    ]);
    assert_eq!(v.len(), 4);
    assert!(approx(v[0].value, 1880.0));
    assert!(approx(v[2].value, 0.04 * 250.0 * 101.0));
    assert_eq!(v[2].unit, "mbar");
    assert!(approx(v[3].value, 0.04 * 250.0 * 103.0));
    assert_eq!(v[3].unit, "mbar");
}

#[test]
fn audi_tt_8n_mk60_abs_wheel_speeds_decode() {
    // Audi TT 8N, MK60 ABS 8N0907379H, KWP2000 at header address 0x28,
    // group 001 after the 0x10 0x89 session, car parked: four wheel speeds.
    let _lang = common::german();
    let v = fields(&[
        0x07, 0x64, 0x06, 0x07, 0x64, 0x06, 0x07, 0x64, 0x05, 0x07, 0x64, 0x06,
    ]);
    assert_eq!(v.len(), 4);
    assert!(v.iter().all(|m| m.valid));
    assert_eq!(v[0].unit, "km/h");
    let speeds: Vec<f64> = v.iter().map(|m| m.value).collect();
    assert_eq!(speeds, [6.0, 6.0, 5.0, 6.0]);
}
