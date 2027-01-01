//! Golden-output tests for the built-in demo car and truck.
//!
//! Run with `UPDATE_GOLDEN=1 cargo test -p caruspex-demo --test golden` to
//! regenerate the committed transcripts after an intentional change.

mod common;

use caruspex_demo::{DemoAdapter, DemoVehicle};
use common::{
    GoldenRig, GoldenSection, GoldenTranscript, assert_matches_golden, at, cmd, load_golden, mon,
    mon_at, save_golden,
};

fn update_mode() -> bool {
    std::env::var("UPDATE_GOLDEN").is_ok_and(|v| v == "1")
}

fn verify_or_update(
    file: &str,
    description: &str,
    sections: Vec<GoldenSection>,
    mut make_rig: impl FnMut() -> GoldenRig,
) {
    if update_mode() {
        let mut rig = make_rig();
        let mut recorded = Vec::with_capacity(sections.len());
        for mut section in sections {
            for step in &mut section.steps {
                step.expect = rig.run_step(step);
            }
            recorded.push(section);
        }
        save_golden(
            file,
            &GoldenTranscript {
                description: description.to_string(),
                sections: recorded,
            },
        );
    }
    let transcript = load_golden(file);
    let mut rig = make_rig();
    assert_matches_golden(&mut rig, &transcript, None);
}

#[test]
fn golden_builtin_car_obd() {
    let all_pids: &[&str] = &[
        "01", "03", "04", "05", "06", "07", "0B", "0C", "0D", "0E", "0F", "10", "11", "13", "14",
        "15", "1C", "1F", "21", "23", "2E", "2F", "30", "31", "33", "3C", "41", "42", "43", "44",
        "45", "46", "47", "49", "4A", "4C", "4D", "4E", "51", "5A", "5C", "5E", "61", "62", "63",
        "67", "7F", "8E", "9D", "9E", "A4", "A6",
    ];

    let mut mode01_steps = Vec::new();
    // Cover off (1.0), crank (4.5), idle (20.0), accelerate (55.0), cruise (70.0),
    // brake (125.0), stand (140.0), motorway (690.0), parked (1060.0).
    for &t in &[1.0, 4.5, 20.0, 55.0, 70.0, 125.0, 140.0, 690.0, 1060.0] {
        mode01_steps.push(at(t, "ATRV"));
        for pid in all_pids {
            mode01_steps.push(cmd(&format!("01{pid}")));
        }
        // Multi-PID CAN requests
        mode01_steps.push(cmd("010C0D05"));
        mode01_steps.push(cmd("0104050B0C0D0F"));
    }

    let mut diag_steps = vec![
        // Before clear at t=600.0
        at(600.0, "03"),
        cmd("07"),
        cmd("0A"),
        cmd("0101"),
        cmd("0141"),
        cmd("0121"),
        cmd("0130"),
        cmd("0131"),
        cmd("014D"),
        cmd("014E"),
        // Mode 02 freeze frames 0 and 1
        cmd("020000"),
        cmd("020200"),
        cmd("020300"),
        cmd("020400"),
        cmd("020500"),
        cmd("020600"),
        cmd("020700"),
        cmd("020B00"),
        cmd("020C00"),
        cmd("020D00"),
        cmd("020E00"),
        cmd("020F00"),
        cmd("021000"),
        cmd("021100"),
        cmd("020201"),
        cmd("020C01"),
        // Mode 06 before clear
        cmd("0600"),
        cmd("0620"),
        cmd("0640"),
        cmd("06A0"),
        cmd("0601"),
        cmd("0602"),
        cmd("0621"),
        cmd("063C"),
        cmd("0641"),
        cmd("06A1"),
        cmd("06A2"),
        cmd("06A3"),
        cmd("06A4"),
        cmd("06A5"),
        // Clear with Mode 04 at t=600.0
        cmd("04"),
    ];

    // Check immediately after clear and across every readiness & fault threshold:
    // heater=90s, P0300=180s, P0171 pending=240s, O2=300s, catalyst & P0420 pending=420s,
    // EGR=540s, P0171 stored=600s, P0420 stored=900s.
    for &t in &[
        600.0, 695.0, 785.0, 845.0, 905.0, 1025.0, 1145.0, 1205.0, 1505.0,
    ] {
        diag_steps.push(at(t, "03"));
        diag_steps.push(cmd("07"));
        diag_steps.push(cmd("0A"));
        diag_steps.push(cmd("0101"));
        diag_steps.push(cmd("0141"));
        diag_steps.push(cmd("0121"));
        diag_steps.push(cmd("0130"));
        diag_steps.push(cmd("0131"));
        diag_steps.push(cmd("014D"));
        diag_steps.push(cmd("014E"));
        diag_steps.push(cmd("020200"));
        diag_steps.push(cmd("020C00"));
        diag_steps.push(cmd("0601"));
        diag_steps.push(cmd("0621"));
        diag_steps.push(cmd("0641"));
        diag_steps.push(cmd("06A4"));
        diag_steps.push(cmd("0917"));
    }

    let sections = vec![
        GoldenSection {
            name: "setup".into(),
            steps: vec![
                cmd("ATE0"),
                cmd("ATL0"),
                cmd("ATSP6"),
                cmd("ATH1"),
                cmd("ATDP"),
                cmd("ATDPN"),
            ],
        },
        GoldenSection {
            name: "mode01_masks".into(),
            steps: vec![
                at(20.0, "0100"),
                cmd("0120"),
                cmd("0140"),
                cmd("0160"),
                cmd("0180"),
                cmd("01A0"),
            ],
        },
        GoldenSection {
            name: "mode01_all_phases".into(),
            steps: mode01_steps,
        },
        GoldenSection {
            name: "mode09".into(),
            steps: vec![
                at(300.0, "0900"),
                cmd("0902"),
                cmd("0904"),
                cmd("0906"),
                cmd("0908"),
                cmd("090A"),
                cmd("0917"),
                // Physical to engine 7E0
                cmd("ATSH7E0"),
                cmd("0900"),
                cmd("0902"),
                cmd("0904"),
                cmd("0906"),
                cmd("0908"),
                cmd("090A"),
                cmd("0917"),
                // Physical to gearbox 7E1
                cmd("ATSH7E1"),
                cmd("0900"),
                cmd("0904"),
                cmd("0906"),
                cmd("090A"),
                // Back to functional
                cmd("ATSH7DF"),
            ],
        },
        GoldenSection {
            name: "diagnostics_lifecycle".into(),
            steps: diag_steps,
        },
    ];

    verify_or_update(
        "car-obd.json",
        "Built-in demo car OBD-II modes 01, 02, 03, 04, 06, 07, 09, 0A and ATRV across drive phases and clear/readiness/fault lifecycle",
        sections,
        || GoldenRig::new(1.0, |_| {}),
    );
}

#[test]
fn golden_builtin_car_uds_and_buses() {
    let sections = vec![
        GoldenSection {
            name: "setup".into(),
            steps: vec![cmd("ATE0"), cmd("ATL0"), cmd("ATSP6"), cmd("ATH1")],
        },
        GoldenSection {
            name: "uds_engine".into(),
            steps: vec![
                at(1.0, "ATSH7E0"),
                cmd("3E00"),
                cmd("3E80"),
                cmd("3E01"),
                cmd("2701"),
                cmd("22F1"),
                cmd("22FFFF"),
                cmd("22F187"),
                cmd("22F189"),
                cmd("22F191"),
                cmd("22F197"),
                cmd("22F18C"),
                cmd("22F190"),
                // Dynamic DIDs with engine off
                cmd("221001"),
                cmd("221002"),
                cmd("221003"),
                cmd("221004"),
                cmd("221010"),
                // Dynamic DIDs with engine running
                at(300.0, "221001"),
                cmd("221002"),
                cmd("221003"),
                cmd("221004"),
                cmd("221010"),
                // Extended-session DIDs rejected in default session
                cmd("22114E"),
                cmd("221156"),
                // Enter extended session
                cmd("1003"),
                cmd("22114E"),
                cmd("221156"),
                // S3 timeout (>5s) drops back to default session
                at(306.0, "22114E"),
                // Enter extended, then explicitly leave with 1001
                cmd("1003"),
                cmd("22114E"),
                cmd("1001"),
                cmd("22114E"),
                // Engine UDS faults and clear
                cmd("190208"),
                cmd("14FFFF"),
                cmd("14FFFFFF"),
                cmd("190208"),
            ],
        },
        GoldenSection {
            name: "uds_other_high_bus_units".into(),
            steps: vec![
                // Gearbox 7E1
                at(300.0, "ATSH7E1"),
                cmd("22F187"),
                cmd("22F189"),
                cmd("22F191"),
                cmd("22F197"),
                cmd("22F18C"),
                cmd("190208"),
                // ABS 760 (includes NRC 78 response pending on 190208 and odometer 1011)
                cmd("ATSH760"),
                cmd("22F187"),
                cmd("22F190"),
                cmd("221011"),
                cmd("190208"),
                cmd("14FFFFFF"),
                cmd("190208"),
                // Airbag 737
                cmd("ATSH737"),
                cmd("22F187"),
                cmd("221011"),
                cmd("190208"),
                // Instrument cluster 720 (odometer 1011)
                cmd("ATSH720"),
                cmd("22F187"),
                cmd("221011"),
                cmd("190208"),
                // Climate 744
                cmd("ATSH744"),
                cmd("22F187"),
                cmd("22F193"),
                cmd("22F195"),
                cmd("190208"),
                cmd("14FFFFFF"),
                cmd("190208"),
            ],
        },
        GoldenSection {
            name: "bus_switches".into(),
            steps: vec![
                // Switch to MS-CAN
                at(300.0, "STP53"),
                cmd("ATDP"),
                // HS-CAN engine should not answer on MS-CAN
                cmd("ATSH7E0"),
                cmd("22F187"),
                // MS-CAN body control unit 726 answers
                cmd("ATSH726"),
                cmd("22F187"),
                cmd("22F197"),
                cmd("190208"),
                cmd("14FFFFFF"),
                cmd("190208"),
                // Switch to SW-CAN
                cmd("STP63"),
                cmd("ATDP"),
                cmd("ATSH726"),
                cmd("22F187"),
                cmd("ATSH241"),
                cmd("22F187"),
                cmd("22F197"),
                cmd("190208"),
                // Switch back to HS-CAN
                cmd("STP33"),
                cmd("ATDP"),
                cmd("ATSH7E0"),
                cmd("22F187"),
            ],
        },
        GoldenSection {
            name: "extended_addressing".into(),
            steps: vec![
                at(300.0, "ATCAF0"),
                // BMW engine target 12: oil temp 22 44 02
                cmd("ATSH6F1"),
                cmd("1203224402"),
                // BMW cluster target 60: speed 22 D1 07, odometer 22 D1 0D (multi-frame), outside temp 22 D1 12
                cmd("600322D107"),
                cmd("600322D10D"),
                cmd("6030000000000000"),
                cmd("600322D112"),
                // Toyota tire unit 750 target 2A: 21 30 (multi-frame)
                cmd("ATSH750"),
                cmd("2A022130"),
                cmd("2A30000000000000"),
                cmd("ATCAF1"),
            ],
        },
    ];

    verify_or_update(
        "car-uds.json",
        "Built-in demo car UDS sessions, DIDs, DTCs, HS/MS/SW-CAN bus routing, and raw extended addressing",
        sections,
        || {
            GoldenRig::new(1.0, |o| {
                o.adapter = DemoAdapter::ObdLinkMxPlus;
            })
        },
    );
}

#[test]
fn golden_builtin_truck_j1939() {
    let sections = vec![
        GoldenSection {
            name: "setup".into(),
            steps: vec![
                cmd("ATE0"),
                cmd("ATL0"),
                cmd("ATSPA"),
                cmd("ATH1"),
                cmd("ATCAF0"),
                cmd("ATDP"),
            ],
        },
        GoldenSection {
            name: "broadcasts".into(),
            steps: vec![mon_at(10.0, "ATMA")],
        },
        GoldenSection {
            name: "requests_and_clears".into(),
            steps: vec![
                // Global request PGN (DA=FF, SA=F9, priority 6 -> 18 EA FF F9)
                at(20.0, "ATCP18"),
                cmd("ATSHEAFFFA"),
                // Request DM1 (FECA), Component ID (FEEB), Vehicle ID (FEEC),
                // Engine Hours (FEE5), Vehicle Distance (FEE0), DM2 (FECB), DM21 (C100)
                mon("CAFE00"),
                mon("EBFE00"),
                mon("ECFE00"),
                mon("E5FE00"),
                mon("E0FE00"),
                mon("CBFE00"),
                mon("00C100"),
                // Direct request to engine (DA=00)
                cmd("ATSHEA00FA"),
                mon("EBFE00"),
                // Clear active/previously-active faults via DM11 (FED3) and DM3 (FECC)
                cmd("ATSHEAFFFA"),
                mon("D3FE00"),
                mon("CCFE00"),
                // Wrong bit rate -> CAN ERROR
                cmd("STPBR500000"),
                cmd("EBFE00"),
            ],
        },
    ];

    verify_or_update(
        "truck-j1939.json",
        "Built-in demo truck SAE J1939 broadcasts, PGN requests, DM11/DM3 clears, and bit-rate check",
        sections,
        || {
            GoldenRig::new(10.0, |o| {
                o.adapter = DemoAdapter::ObdLinkStn;
                o.vehicle = DemoVehicle::Truck;
            })
        },
    );
}
