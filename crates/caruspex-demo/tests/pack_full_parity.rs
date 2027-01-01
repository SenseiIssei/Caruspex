//! Full pack versions of the built-in demo car and truck
//! (`packs/demo-car.json`, `packs/demo-truck.json`), checked byte for byte
//! against the recorded transcripts:
//! the committed golden transcripts, and recorded runs for the test-hook
//! variants (no gearbox, refused extended session, odometer mismatch, tool on
//! F9), the writable service unit and the adapter commands. Both the default
//! demo transport and the explicitly chosen pack are checked.
//!
//! Run with `UPDATE_GOLDEN=1 cargo test -p caruspex-demo --test
//! pack_full_parity` to record the runs anew after an intentional change.

mod common;

use std::sync::Arc;

use caruspex_demo::service::WriteTrouble;
use caruspex_demo::{DemoAdapter, DemoService, DemoVehicle, VehiclePack};
use caruspex_link::Transport;
use common::{GoldenRig, GoldenStep, assert_matches_golden, at, cmd, load_golden, mon, mon_at};

fn builtin_pack(id: &str) -> Arc<VehiclePack> {
    let item = caruspex_demo::pack::builtin_packs()
        .iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| panic!("shipped pack {id} is registered"));
    Arc::new(VehiclePack::from_json(item.json).unwrap_or_else(|e| panic!("{id}: {e}")))
}

/// Test case, command or checked state, and the recorded response.
type Observation = (String, String, String);

thread_local! {
    static RECORDED: std::cell::RefCell<Option<Recorder>> = const { std::cell::RefCell::new(None) };
}

struct Recorder {
    scope: String,
    entries: Vec<Observation>,
    index: usize,
}

struct RecordScope;

const RECORDED_FILE: &str = "default-variants-and-adapter.json";

type Recordings = std::collections::BTreeMap<String, Vec<Observation>>;

fn update_mode() -> bool {
    std::env::var("UPDATE_GOLDEN").is_ok_and(|v| v == "1")
}

/// The tests of this file run side by side and share the recordings.
static FILE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// One line per observation, so a change shows up in a diff.
fn save_recording(scope: &str, entries: Vec<Observation>) {
    let _one_at_a_time = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = common::golden_path(RECORDED_FILE);
    let text = std::fs::read_to_string(&path).expect("read the recordings");
    let mut all: Recordings = serde_json::from_str(&text).expect("parse the recordings");
    all.insert(scope.to_string(), entries);
    let scopes: Vec<String> = all
        .iter()
        .map(|(name, entries)| {
            let lines: Vec<String> = entries
                .iter()
                .map(|(a, b, c)| {
                    let quote = |s: &String| serde_json::to_string(s).expect("text");
                    format!("    [{}, {}, {}]", quote(a), quote(b), quote(c))
                })
                .collect();
            format!("  {name:?}: [\n{}\n  ]", lines.join(",\n"))
        })
        .collect();
    std::fs::write(&path, format!("{{\n{}\n}}\n", scopes.join(",\n"))).expect("write");
}

impl RecordScope {
    fn new(scope: &str) -> Self {
        let entries = {
            let _one_at_a_time = FILE.lock().unwrap_or_else(|e| e.into_inner());
            let path = common::golden_path(RECORDED_FILE);
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
            let mut map: Recordings = serde_json::from_str(&text)
                .unwrap_or_else(|e| panic!("failed to parse {}: {e}", path.display()));
            map.remove(scope)
                .unwrap_or_else(|| panic!("recorded transcript {scope} is missing"))
        };
        RECORDED.with(|r| {
            *r.borrow_mut() = Some(Recorder {
                scope: scope.to_string(),
                entries,
                index: 0,
            })
        });
        RecordScope
    }
}

impl Drop for RecordScope {
    fn drop(&mut self) {
        let rec = RECORDED
            .with(|r| r.borrow_mut().take())
            .expect("recording scope");
        if std::thread::panicking() {
            return;
        }
        assert_eq!(
            rec.index,
            rec.entries.len(),
            "{}: not every recorded observation was checked",
            rec.scope
        );
        if update_mode() {
            save_recording(&rec.scope, rec.entries);
        }
    }
}

/// Checks both transports against the recorded transcript.
fn check_recorded(label: &str, send: &str, a: String, b: String) {
    RECORDED.with(|r| {
        let mut r = r.borrow_mut();
        let rec = r.as_mut().expect("recording scope");
        if update_mode() {
            // Commands may have been added or left out.
            rec.entries.truncate(rec.index);
            rec.entries
                .push((label.to_string(), send.to_string(), a.clone()));
        }
        let expected = rec.entries.get(rec.index).unwrap_or_else(|| {
            panic!("{}: no recorded observation for {label} {send}", rec.scope)
        });
        assert_eq!(
            (expected.0.as_str(), expected.1.as_str()),
            (label, send),
            "{}: observation {} is out of order",
            rec.scope,
            rec.index + 1
        );
        assert_eq!(
            a,
            expected.2,
            "{label}: observation {} differs from the recorded built-in (send='{send}')",
            rec.index + 1
        );
        assert_eq!(
            b,
            expected.2,
            "{label}: observation {} of the pack differs from the recorded built-in (send='{send}')",
            rec.index + 1
        );
        rec.index += 1;
    assert_eq!(
        a, b,
        "{label}: default and explicit pack differ (send='{send}')"
    );
    });
}

/// Runs two rigs and asserts byte-exact equality of every answer with the
/// recorded transcript.
fn assert_same_wire(
    label: &str,
    builtin: &mut GoldenRig,
    pack: &mut GoldenRig,
    steps: &[GoldenStep],
) {
    for step in steps {
        let a = builtin.run_step(step);
        let b = pack.run_step(step);
        check_recorded(label, &step.send, a, b);
    }
}

fn golden_steps(file: &str) -> Vec<GoldenStep> {
    load_golden(file)
        .sections
        .into_iter()
        .flat_map(|s| s.steps)
        .collect()
}

#[test]
fn full_car_pack_matches_builtin_car_golden_transcripts() {
    let pack = builtin_pack("demo-car");
    let obd = load_golden("car-obd.json");
    let mut rig = GoldenRig::new(1.0, |o| o.pack = Some(pack.clone()));
    assert_matches_golden(&mut rig, &obd, None);

    let uds = load_golden("car-uds.json");
    let mut rig = GoldenRig::new(1.0, |o| {
        o.adapter = DemoAdapter::ObdLinkMxPlus;
        o.pack = Some(pack.clone());
    });
    assert_matches_golden(&mut rig, &uds, None);
}

#[test]
fn full_truck_pack_matches_builtin_truck_golden_transcript() {
    let pack = builtin_pack("demo-truck");
    let golden = load_golden("truck-j1939.json");
    let mut rig = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.pack = Some(pack);
    });
    assert_matches_golden(&mut rig, &golden, None);
}

#[test]
fn car_pack_variants_match_builtin_no_gearbox_and_refused_extended_session() {
    let _recorded = RecordScope::new("car-variants");
    let pack = builtin_pack("demo-car");
    let mut steps = golden_steps("car-obd.json");
    steps.extend(golden_steps("car-uds.json"));
    // Physical requests to the gearbox, which the no_gearbox variant removes.
    steps.extend([
        cmd("ATSH7E1"),
        cmd("0100"),
        cmd("0904"),
        cmd("22F187"),
        cmd("ATSH7DF"),
        cmd("0100"),
        cmd("ATSH7E0"),
        cmd("1003"),
        cmd("22114E"),
        cmd("1001"),
    ]);
    for (gearbox, refuse) in [(false, false), (true, true), (false, true)] {
        let mut builtin = GoldenRig::new(1.0, |o| {
            o.adapter = DemoAdapter::ObdLinkMxPlus;
            o.transmission_ecu = gearbox;
            o.refuse_extended_session = refuse;
        });
        let mut packed = GoldenRig::new(1.0, |o| {
            o.adapter = DemoAdapter::ObdLinkMxPlus;
            o.pack = Some(pack.clone());
            o.transmission_ecu = gearbox;
            o.refuse_extended_session = refuse;
        });
        assert_same_wire(
            &format!("gearbox={gearbox} refuse_extended={refuse}"),
            &mut builtin,
            &mut packed,
            &steps,
        );
        assert_eq!(packed.demo.pack_error(), None);
    }
}

fn truck_setup() -> Vec<GoldenStep> {
    vec![
        cmd("ATE0"),
        cmd("ATL0"),
        cmd("ATSPA"),
        cmd("ATH1"),
        cmd("ATCAF0"),
        cmd("ATDP"),
    ]
}

#[test]
fn truck_pack_odometer_mismatch_matches_builtin() {
    let _recorded = RecordScope::new("truck-odometer-mismatch");
    let pack = builtin_pack("demo-truck");
    let mut steps = truck_setup();
    steps.extend([
        at(20.0, "ATCP18"),
        cmd("ATSHEAFFFA"),
        mon("E0FE00"),
        mon("C1FE00"),
        cmd("ATSHEA17FA"),
        mon("E0FE00"),
        cmd("ATSHEAEEFA"),
        mon("C1FE00"),
        cmd("ATSHEA00FA"),
        mon("C1FE00"),
        mon_at(600.0, "ATMA"),
    ]);
    let mut builtin = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.vehicle = DemoVehicle::Truck;
        o.truck_odometer_mismatch = true;
    });
    let mut packed = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.pack = Some(pack);
        o.truck_odometer_mismatch = true;
    });
    assert_same_wire("odometer_mismatch", &mut builtin, &mut packed, &steps);
}

/// One J1939 frame as (time ms, id, data), for frame-for-frame comparison.
type Frame = (u64, u32, Vec<u8>);

fn frames(list: Vec<caruspex_demo::truck::TimedFrame>) -> Vec<Frame> {
    list.into_iter().map(|f| (f.at_ms, f.id, f.data)).collect()
}

/// Request PGN frame: priority 6, PF EA, destination `da`, source `sa`.
fn request_id(da: u8, sa: u8) -> u32 {
    0x1800_0000 | (0xEA << 16) | (u32::from(da) << 8) | u32::from(sa)
}

#[test]
fn truck_pack_tool_on_f9_matches_builtin_truck_sim_frame_for_frame() {
    // The built-in truck gets its competing tool on F9 only through
    // TruckSim::with_tool_on_f9, which DemoTransport does not offer, so the
    // built-in TruckSim is driven directly and compared frame for frame
    // with the pack runtime of the tool_on_f9 variant.
    use caruspex_demo::pack::PackRuntime;
    use caruspex_demo::truck::TruckSim;

    let pack = builtin_pack("demo-truck");
    let variant = Arc::new(pack.with_variant("tool_on_f9").expect("tool_on_f9 variant"));
    let seed = variant.default_seed();
    let seed = match seed {
        caruspex_demo::pack::SeedChoice::Fixed(seed) => seed,
        other => panic!("demo-truck seed is fixed, got {other:?}"),
    };
    // TruckSim starts its engine 2 s after ignition on.
    let mut builtin = TruckSim::new().with_tool_on_f9();
    let mut packed = PackRuntime::new(variant, seed, 2.0);
    let mut plain = TruckSim::new();

    // Broadcasts, including the address claims after power on and the tool
    // claim at 230 ms.
    let mut saw_tool_claim = false;
    let mut from = 0u64;
    while from < 20_000 {
        let to = from + 250;
        let a = frames(builtin.broadcasts(from, to));
        let b = frames(packed.j1939_broadcasts(from, to));
        assert_eq!(a, b, "broadcasts in ({from}, {to}]");
        saw_tool_claim |= a.iter().any(|f| f.1 == 0x18EE_FFF9);
        from = to;
    }
    assert!(saw_tool_claim, "the built-in tool claims F9 at 230 ms");

    // Tester frames: claims from F9, requests (global and direct), TP.CM,
    // clears, and a claim from another source.
    let name_high = vec![0xFF; 8];
    let name_low = vec![0x00; 8];
    let steps: Vec<(u64, u32, Vec<u8>)> = vec![
        (10_000, 0x18EE_FFF9, name_high.clone()),
        (10_100, 0x18EE_FFF9, name_low.clone()),
        (10_200, 0x18EE_FFFA, name_high.clone()),
        (10_300, request_id(0xFF, 0xF9), vec![0x00, 0xEE, 0x00]),
        (10_400, request_id(0xF9, 0xF9), vec![0x00, 0xEE, 0x00]),
        (10_500, request_id(0xFF, 0xFA), vec![0x00, 0xEE, 0x00]),
        (11_000, request_id(0xFF, 0xF9), vec![0xEC, 0xFE, 0x00]),
        (12_000, request_id(0x00, 0xF9), vec![0xEC, 0xFE, 0x00]),
        (13_000, request_id(0xFF, 0xF9), vec![0xCA, 0xFE, 0x00]),
        (14_000, request_id(0xFF, 0xF9), vec![0xEB, 0xFE, 0x00]),
        (15_000, request_id(0xFF, 0xF9), vec![0xE0, 0xFE, 0x00]),
        (16_000, request_id(0xFF, 0xF9), vec![0xC1, 0xFE, 0x00]),
        (17_000, request_id(0x17, 0xF9), vec![0xE0, 0xFE, 0x00]),
        (18_000, request_id(0xFF, 0xF9), vec![0xD3, 0xFE, 0x00]),
        (19_000, request_id(0xFF, 0xF9), vec![0xCC, 0xFE, 0x00]),
        (20_000, request_id(0xFF, 0xF9), vec![0xCA, 0xFE, 0x00]),
        (21_000, 0x18EE_FFF9, name_high.clone()),
        (22_000, request_id(0xFF, 0xF9), vec![0x00, 0xEE, 0x00]),
    ];
    let mut differed_from_plain = false;
    for (i, (at, id, data)) in steps.iter().enumerate() {
        let a = frames(builtin.on_frame(*id, data, *at));
        let b = frames(packed.j1939_on_frame(*id, data, *at));
        assert_eq!(
            a,
            b,
            "tool_on_f9 step {} at {at} ms id {id:08X} data {data:02X?}",
            i + 1
        );
        let p = frames(plain.on_frame(*id, data, *at));
        differed_from_plain |= p != a;
    }
    assert!(
        differed_from_plain,
        "the script exercises the competing tool"
    );
}

#[test]
fn car_pack_service_unit_matches_builtin_service_unit() {
    let _recorded = RecordScope::new("car-service");
    let pack = builtin_pack("demo-car");
    let troubles = [
        WriteTrouble::None,
        WriteTrouble::Refuses,
        WriteTrouble::WrittenWithoutAnswer,
        WriteTrouble::LostRequest,
        WriteTrouble::StoresAnother,
        WriteTrouble::LeavesAFault,
        WriteTrouble::WritesLate,
        WriteTrouble::CableOffAfter,
    ];
    for trouble in troubles {
        let svc_builtin = DemoService::default();
        let svc_pack = DemoService::default();
        let mut builtin = GoldenRig::new(30.0, |o| o.service = svc_builtin.clone());
        let mut packed = GoldenRig::new(30.0, |o| {
            o.pack = Some(pack.clone());
            o.service = svc_pack.clone();
        });
        let setup = [
            cmd("ATE0"),
            cmd("ATL0"),
            cmd("ATH1"),
            cmd("ATSP6"),
            cmd("ATSH690"),
            cmd("22F187"),
            cmd("22FD10"),
            cmd("3E00"),
            cmd("3E80"),
            cmd("1902FF"),
            cmd("221234"),
            cmd("2E1234"),
            cmd("2701"),
            cmd("2EFD1001"),
        ];
        let label = format!("service {trouble:?}");
        assert_same_wire(&label, &mut builtin, &mut packed, &setup);
        svc_builtin.set_trouble(trouble);
        svc_pack.set_trouble(trouble);
        let writes = [
            cmd("2EFD1011223344"),
            cmd("22FD10"),
            cmd("1902FF"),
            cmd("0100"),
        ];
        if trouble == WriteTrouble::CableOffAfter {
            // The write takes the cable off, so the next write fails on both.
            assert_same_wire(&label, &mut builtin, &mut packed, &writes[..1]);
            let a = builtin.demo.write(b"22FD10\r");
            let b = packed.demo.write(b"22FD10\r");
            assert!(!a && !b, "{label}: cable off on both ({a}, {b})");
            check_recorded(
                &label,
                "write after cable off",
                a.to_string(),
                b.to_string(),
            );
            continue;
        }
        assert_same_wire(&label, &mut builtin, &mut packed, &writes);
        check_recorded(
            &label,
            "stored value",
            format!("{:?}", svc_builtin.value()),
            format!("{:?}", svc_pack.value()),
        );
        check_recorded(
            &label,
            "writes",
            format!("{:?}", svc_builtin.writes()),
            format!("{:?}", svc_pack.writes()),
        );
        if trouble == WriteTrouble::WritesLate {
            svc_builtin.finish_write();
            svc_pack.finish_write();
            assert_same_wire(&label, &mut builtin, &mut packed, &[cmd("22FD10")]);
            check_recorded(
                &label,
                "late value",
                format!("{:?}", svc_builtin.value()),
                format!("{:?}", svc_pack.value()),
            );
        }
    }

    // Engine off and fixed voltage switches of the service handle.
    let svc_builtin = DemoService::default();
    let svc_pack = DemoService::default();
    let mut builtin = GoldenRig::new(30.0, |o| o.service = svc_builtin.clone());
    let mut packed = GoldenRig::new(30.0, |o| {
        o.pack = Some(pack.clone());
        o.service = svc_pack.clone();
    });
    let mut steps = vec![cmd("ATE0"), cmd("ATL0"), cmd("ATH1"), cmd("ATSP6")];
    let reads = ["010C", "010D", "0105", "0142", "ATRV", "011F"];
    for r in reads {
        steps.push(cmd(r));
    }
    assert_same_wire("service switches", &mut builtin, &mut packed, &steps);
    for (off, volts) in [
        (true, None),
        (true, Some(11.4)),
        (false, Some(11.4)),
        (false, None),
    ] {
        svc_builtin.set_engine_off(off);
        svc_pack.set_engine_off(off);
        svc_builtin.set_volts(volts);
        svc_pack.set_volts(volts);
        let steps: Vec<GoldenStep> = reads.iter().map(|r| cmd(r)).collect();
        assert_same_wire(
            &format!("engine_off={off} volts={volts:?}"),
            &mut builtin,
            &mut packed,
            &steps,
        );
    }
}

#[test]
fn default_car_adapter_commands_match_recorded_builtin() {
    let _recorded = RecordScope::new("car-adapter-commands");
    let pack = builtin_pack("demo-car");
    for adapter in [
        DemoAdapter::CloneV15,
        DemoAdapter::GenuineV14b,
        DemoAdapter::ObdLinkMxPlus,
    ] {
        let mut builtin = GoldenRig::new(30.0, |o| o.adapter = adapter);
        let mut packed = GoldenRig::new(30.0, |o| {
            o.adapter = adapter;
            o.pack = Some(pack.clone());
        });
        let commands = [
            "ATE0",
            "ATBD",
            "0100",
            "ATBD",
            "ATH1",
            "ATCRA7E9",
            "0100",
            "0902",
            "ATCRA7E8",
            "0100",
            "ATCRA700",
            "0100",
            "ATAR",
            "ATCF7E9",
            "ATCM7FF",
            "0100",
            "ATAR",
            "01001",
            "ATD1",
            "010C",
            "ATD0",
            "ATS0",
            "0902",
            "ATS1",
            "ATCAF0",
            "02010C",
            "ATBD",
            "ATCAF1",
            "ATSH760",
            "0100",
            "03",
            "0902",
            "2701",
            "ATSH737",
            "04",
            "ATSH720",
            "010C",
            "ATSH744",
            "22F187",
            "0100",
            "ATSH7DF",
            "0100",
            "ATSH18DA10F1",
            "ATSH7DF",
            "ATDP",
            "ATDPN",
            "ATRV",
            "ATCRA7E9",
            "ATD",
            "0100",
            "ATSP3",
            "0100",
            "ATSP4",
            "0100",
            "ATSP5",
            "0100",
            "ATSP8",
            "0100",
            "ATSP7",
            "0100",
            "ATSP6",
            "010C",
            "ATBD",
            "010C0D050B0F1120",
        ];
        let steps: Vec<GoldenStep> = commands.iter().map(|c| cmd(c)).collect();
        assert_same_wire(
            &format!("adapter {adapter:?}"),
            &mut builtin,
            &mut packed,
            &steps,
        );
    }
}

#[test]
fn default_truck_matches_recorded_builtin_and_keeps_its_identity() {
    let _recorded = RecordScope::new("truck-default");
    let mut truck = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.vehicle = DemoVehicle::Truck;
    });
    let mut same = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.vehicle = DemoVehicle::Truck;
    });
    let mut steps = truck_setup();
    steps.extend([
        cmd("ATCP18"),
        cmd("ATSHEAFFFA"),
        mon("E0FE00"),
        mon("C1FE00"),
        cmd("ATBD"),
        cmd("ATSHEA17FA"),
        mon("E0FE00"),
        mon_at(60.0, "ATMA"),
        cmd("ATRV"),
        cmd("ATSP6"),
        cmd("0100"),
    ]);
    assert_same_wire("default truck", &mut truck, &mut same, &steps);
    assert!(!truck.demo.is_demo_car());
    check_recorded("default truck", "name", truck.demo.name(), same.demo.name());
}
