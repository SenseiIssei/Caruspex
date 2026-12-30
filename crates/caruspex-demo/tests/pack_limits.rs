//! What a pack can write that would crash, hang or fill the memory. The
//! loader has to refuse it with a message, not the simulator with a panic.

use std::sync::Arc;

use caruspex_demo::pack::VehiclePack;
use caruspex_demo::{DemoClock, DemoOptions, DemoTransport};
use caruspex_link::Transport;

fn unit(extra: &str, signals: &str, top: &str) -> String {
    format!(
        r#"{{"format":1,"id":"x","protocol":"6","units":[{{"name":"E","request_header":"7E0","response_header":"7E8","functional":true{extra}}}],"signals":{{{signals}}}{top}}}"#
    )
}

fn refused(text: &str) -> String {
    match VehiclePack::from_json(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e,
    }
}

fn ask(pack: VehiclePack, commands: &[&str]) -> String {
    let clock = DemoClock::new(100.0);
    let mut options = DemoOptions::with_clock(&clock);
    options.pack = Some(Arc::new(pack));
    let mut adapter = DemoTransport::new(options);
    let mut out = String::new();
    for command in commands {
        adapter.write(format!("{command}\r").as_bytes());
        out += &String::from_utf8_lossy(&adapter.read(0));
    }
    out
}

#[test]
fn every_fault_code_has_the_shape_of_one() {
    for code in ["", "P1", "p0!00", "P0Ä0", "X0100"] {
        for part in [
            format!(r#","uds":{{"faults":[{{"code":"{code}"}}]}}"#),
            format!(r#","diagnostics":{{"faults":[{{"code":"{code}","before_clear":"stored"}}]}}"#),
            format!(
                r#","diagnostics":{{"freeze_frames":{{"pids":["02"],"frames":[{{"frame":0,"before_clear":{{"at_run_s":1,"code":"{code}"}}}}]}}}}"#
            ),
        ] {
            let error = refused(&unit(&part, "", ""));
            assert!(error.contains("is not a DTC"), "{error}");
        }
    }
}

#[test]
fn signals_that_multiply_are_refused() {
    let layers = |n: usize, width: usize| {
        let mut s: String = (0..n)
            .map(|i| {
                let args = vec![format!("\"s{}\"", i + 1); width].join(",");
                format!(r#""s{i}":{{"math":{{"op":"add","args":[{args}]}}}},"#)
            })
            .collect();
        s += &format!(r#""s{n}":1"#);
        unit("", &s, "")
    };
    assert!(VehiclePack::from_json(&layers(3, 10)).is_ok());
    let start = std::time::Instant::now();
    let error = refused(&layers(14, 40));
    assert!(error.contains("evaluations"), "{error}");
    assert!(start.elapsed().as_secs() < 2);
}

#[test]
fn a_diagnostics_value_cannot_be_its_own_clock() {
    let text = unit(
        r#","diagnostics":{"clock":"c","faults":[]}"#,
        r#""c":{"diag":{"unit":"E","metric":"time_since_clear"}}"#,
        "",
    );
    assert!(refused(&text).contains("cycle"));
}

#[test]
fn variants_are_checked_like_the_pack() {
    let variant = |signals: &str| {
        unit(
            "",
            r#""a":1,"b":{"hold":{"signal":"a","seconds":1}}"#,
            &format!(r#","variants":{{"v":{{"signals":{{{signals}}}}}}}"#),
        )
    };
    assert!(VehiclePack::from_json(&variant(r#""a":2"#)).is_ok());
    let error = refused(&variant(r#""a":{"hold":{"signal":"b","seconds":1}}"#));
    assert!(error.contains("cycle"), "{error}");
}

#[test]
fn a_misspelt_builtin_is_found_wherever_it_stands() {
    for signal in [
        r#"{"builtin":"nonsense"}"#,
        r#"{"math":{"op":"add","args":[{"builtin":"nonsense"},1]}}"#,
        r#"{"if":{"signal":"b","gt":1,"then":{"builtin":"nonsense"},"else":0}}"#,
    ] {
        let error = refused(&unit("", &format!(r#""a":{signal},"b":1"#), ""));
        assert!(error.contains("unknown builtin"), "{error}");
    }
}

fn truck(broadcasts: &str) -> String {
    format!(
        r#"{{"format":1,"id":"x","protocol":"A","j1939":{{"nodes":[{{"name":"N","address":"00","identity":"0000000000000001"}}],"broadcasts":[{broadcasts}]}}}}"#
    )
}

#[test]
fn a_bus_carries_only_so_much() {
    let one = r#"{"node":"N","pgn":"F004","period_ms":1,"reply":{"bytes":"0011223344556677"}}"#;
    assert!(VehiclePack::from_json(&truck(one)).is_ok());
    let error = refused(&truck(&vec![one; 50].join(",")));
    assert!(error.contains("frames per second"), "{error}");
    let error = refused(&truck(
        r#"{"node":"N","pgn":"F004","period_ms":18446744073709551615,"reply":{"bytes":"00"}}"#,
    ));
    assert!(error.contains("period_ms"), "{error}");
}

#[test]
fn the_lamp_counts_the_codes_of_the_diagnostics() {
    let text = unit(
        r#","diagnostics":{"faults":[{"code":"P0100","before_clear":"stored"}]},"mode01":{"supported":["01"],"values":{"01":{"bytes":"00070000"}}}"#,
        "",
        "",
    );
    let pack = VehiclePack::from_json(&text).expect("pack");
    let out = ask(pack, &["ATE0", "ATS0", "0101"]);
    assert!(out.contains("410181070000"), "{out}");
}

#[test]
fn nobody_answers_a_long_id_on_an_eleven_bit_bus() {
    let text = unit(r#","uds":{"dids":{"F190":{"text":"A"}}}"#, "", "");
    let pack = VehiclePack::from_json(&text).expect("pack");
    let mut options = DemoOptions::with_clock(&DemoClock::new(100.0));
    options.adapter = caruspex_demo::DemoAdapter::CloneV21;
    options.pack = Some(Arc::new(pack));
    let mut adapter = DemoTransport::new(options);
    let mut send = |command: &str| {
        adapter.write(format!("{command}\r").as_bytes());
        String::from_utf8_lossy(&adapter.read(0)).into_owned()
    };
    send("ATE0");
    send("ATSH7E0");
    assert!(send("22F190").contains("62"));
    let accepted = send("ATSH18DAF110").contains("OK");
    assert!(!accepted || send("22F190").contains("NO DATA"));
}

#[test]
fn a_pack_names_what_is_wrong_with_the_car() {
    assert!(VehiclePack::from_json(&unit("", "", r#","condition":["vacuum_leak"]"#)).is_ok());
    let error = refused(&unit("", "", r#","condition":["flat_tyre"]"#));
    assert!(error.contains("known are vacuum_leak"), "{error}");
}

#[test]
fn freeze_frames_name_known_signals_and_a_time() {
    let frame = |before: &str| {
        unit(
            &format!(
                r#","diagnostics":{{"freeze_frames":{{"pids":["02"],"frames":[{{"frame":0,"before_clear":{before}}}]}}}}"#
            ),
            r#""rpm":{"const":800}"#,
            "",
        )
    };
    let good = r#"{"at_run_s":1,"code":"P0171","set":{"rpm":900}}"#;
    assert!(VehiclePack::from_json(&frame(good)).is_ok());
    let error = refused(&frame(r#"{"at_run_s":1,"code":"P0171","set":{"rmp":900}}"#));
    assert!(error.contains("unknown signal \"rmp\""), "{error}");
    let error = refused(&frame(r#"{"code":"P0171"}"#));
    assert!(error.contains("before_clear needs at_run_s"), "{error}");
}

#[test]
fn an_event_also_removes_a_fault_of_the_diagnostics() {
    let diagnostics = r#","mode01":{"supported":["01"],"values":{"01":{"bytes":"00070000"}}},"diagnostics":{
        "faults":[{"code":"P0171","before_clear":"stored"},{"code":"P0300","before_clear":"stored"}],
        "freeze_frames":{"pids":["02"],"frames":[{"frame":0,"before_clear":{"at_run_s":1,"code":"P0171"}}]}}"#;
    let answers = |events: &str| {
        let text = unit(diagnostics, "", &format!(r#","events":[{events}]"#));
        ask(
            VehiclePack::from_json(&text).expect("pack"),
            &["ATE0", "ATS0", "ATSP6", "03", "0101", "020200"],
        )
    };
    let all = answers("");
    assert!(all.contains("430201710300"), "{all}");
    assert!(all.contains("410182"), "{all}");
    assert!(all.contains("4202000171"), "{all}");
    let fewer = answers(r#"{"at_s":1,"dtc":{"unit":"E","remove":"P0171"}}"#);
    assert!(fewer.contains("43010300"), "{fewer}");
    assert!(fewer.contains("410181"), "{fewer}");
    assert!(fewer.contains("4202000000"), "{fewer}");
}
